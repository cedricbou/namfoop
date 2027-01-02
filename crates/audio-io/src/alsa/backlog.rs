//! Ramène la file de sortie à la taille du buffer, une fois les flux partis.
//!
//! La capture et le playback partent l'un après l'autre (voir [`super`]) : selon la machine, le
//! pilote USB garde alors plus de frames en attente que le buffer n'en contient, et ce retard dure
//! autant que le flux. Deux flux liés n'en ont pas. [`Backlog`] lit ce retard après chaque écriture
//! et le fait retirer par petits morceaux, fondus dans la période ([`shorten`]).
//!
//! Le retard lu avance par trames USB : sa moyenne **sous-estime** le retard réel de quelques
//! frames, sans le dépasser. D'où la boucle — retirer, relire — plutôt qu'un seul retrait calculé.
//!
//! **Ce retard est aussi une marge** : le retirer rapproche des craquements. Si des xruns
//! s'enchaînent sur une file raccourcie ([`Backlog::restart`]), on la laisse longue.
//!
//! **Les seuils ne sont calés que sur l'iTwo**, et vérifiés sur une seule autre carte, la Signature 12 MTK. Le retard lu est une estimation du pilote : pour une
//! carte qui en annoncerait un faux, le retrait total est plafonné ([`MAX_PERIODS`], [`MAX_FRAMES`]).

use std::time::{Duration, Instant};

/// Frames retirées d'une période au plus. Les retards mesurés en sont des multiples.
const STEP: usize = 16;
/// Retard moyen en dessous duquel on ne commence pas : une demi-milliseconde. Une machine lente n'en
/// a guère plus de 14 frames, et c'est sa marge contre les craquements.
const WORTH_IT: i64 = 24;
/// La file est à sa taille tant que le retard moyen ne dépasse pas la période divisée par ce nombre :
/// la lecture d'une file sans retard monte avec la période. Sur l'iTwo, elle vaut -2 à 64 frames et
/// 4 à 128 ; avec 16 frames de trop, 4 et 12.
const DONE_DIV: usize = 24;
/// Plafond du retrait total après un démarrage : autant de périodes, et jamais plus que
/// [`MAX_FRAMES`]. Il couvre, à 6 frames près, tout retard mesuré et laisse au moins une période
/// en file dès trois périodes ; à deux, seul le repli sur une série de xruns protège.
const MAX_PERIODS: usize = 2;
const MAX_FRAMES: usize = 128;
/// Périodes ignorées après le démarrage ou un retrait, le temps que le pilote se stabilise.
const SETTLE: u32 = 6;
/// Périodes d'une lecture : un multiple de trois, le cycle du retard lu à 64 et 128 frames.
const WINDOW: u32 = 6;
/// Lectures basses d'affilée avant de conclure. Un réveil tardif en fausse une, toujours vers le
/// bas : une seule lecture haute suffit donc à prouver qu'il reste du retard.
const LOW_READS: u32 = 12;
/// Autant de xruns sur une file raccourcie, chacun à moins de [`SERIES_GAP`] du précédent, font une
/// série : la machine a besoin de la marge.
const SERIES: u32 = 3;
const SERIES_GAP: Duration = Duration::from_secs(10);

/// Suivi du retard, du démarrage des flux jusqu'à ce qu'il soit résorbé.
pub struct Backlog {
    period: usize,
    settled: bool,
    /// Un premier retrait a eu lieu : on va jusqu'au bout.
    trimming: bool,
    /// Périodes encore à ignorer, puis périodes lues et leur somme.
    skip: u32,
    read: u32,
    sum: i64,
    low: u32,
    /// Frames décidées et pas encore retirées.
    left: usize,
    /// Frames que le plafond permet encore de retirer.
    budget: usize,
    /// Xruns d'affilée sur une file raccourcie, et l'instant du dernier.
    series: u32,
    last: Option<Instant>,
}

impl Backlog {
    /// Les flux viennent de démarrer.
    pub fn new(period: usize) -> Self {
        Self {
            period,
            settled: false,
            trimming: false,
            skip: SETTLE,
            read: 0,
            sum: 0,
            low: 0,
            left: 0,
            budget: (MAX_PERIODS * period).min(MAX_FRAMES),
            series: 0,
            last: None,
        }
    }

    /// Les flux redémarrent après un xrun. Vrai si la série vient d'être constatée : la file garde
    /// son retard jusqu'à la réouverture de la carte. Un démarrage qui n'a rien joué ne compte pas.
    pub fn restart(&mut self, now: Instant) -> bool {
        let (mut series, mut last) = (self.series, self.last);
        if self.trimming {
            let close = last.is_some_and(|t| now.duration_since(t) < SERIES_GAP);
            series = if close { series + 1 } else { 1 };
            last = Some(now);
        }
        let keep = series >= SERIES;
        *self = Self { settled: keep, series, last, ..Self::new(self.period) };
        keep && last == Some(now)
    }

    /// Plus rien à lire ni à retirer jusqu'au prochain démarrage.
    pub fn is_settled(&self) -> bool {
        self.settled
    }

    /// Frames à retirer de la période qu'on va écrire.
    pub fn take(&mut self) -> usize {
        let n = self.left.min(STEP).min(self.period / 2);
        self.left -= n;
        n
    }

    /// Après l'écriture d'une période : `excess` est la file de sortie moins la taille du buffer.
    pub fn observe(&mut self, excess: i64) {
        if self.settled || self.left > 0 {
            return;
        }
        if self.skip > 0 {
            self.skip -= 1;
            return;
        }
        self.sum += excess;
        self.read += 1;
        if self.read < WINDOW {
            return;
        }
        let mean = self.sum / i64::from(WINDOW);
        (self.sum, self.read) = (0, 0);
        let enough = if self.trimming { (self.period / DONE_DIV) as i64 } else { WORTH_IT };
        if mean <= enough {
            self.low += 1;
            self.settled = self.low == LOW_READS;
            return;
        }
        self.low = 0;
        self.trimming = true;
        self.left = ((mean as usize / STEP).max(1) * STEP).min(self.budget);
        self.budget -= self.left;
        self.settled = self.left == 0;
        self.skip = SETTLE;
    }
}

/// Copie `from` dans `to` avec `cut` frames de moins, sans saut : on glisse, sur toute la période, du
/// son à sa place vers le même son en avance de `cut`. Rend le nombre de frames à écrire.
pub fn shorten(from: &[Vec<f32>], to: &mut [Vec<f32>], cut: usize) -> usize {
    let mut frames = 0;
    for (src, dst) in from.iter().zip(to) {
        frames = src.len() - cut;
        let step = 1.0 / frames as f32;
        for (i, out) in dst[..frames].iter_mut().enumerate() {
            let w = (i + 1) as f32 * step;
            *out = src[i] * (1.0 - w) + src[i + cut] * w;
        }
    }
    frames
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Fait tourner un flux parti avec `real` frames de retard ; `bias` est l'écart de la lecture
    /// pour la période k. Rend le retard qui reste et la période où tout s'est arrêté.
    fn run(real: i64, period: usize, bias: impl Fn(u32) -> i64) -> (i64, u32) {
        let (mut b, mut real) = (Backlog::new(period), real);
        for k in 0..2000 {
            if b.is_settled() {
                return (real, k);
            }
            let n = b.take();
            assert!(n <= period / 2);
            real -= n as i64;
            b.observe(real + bias(k));
        }
        panic!("jamais stabilisé");
    }

    /// Les retards mesurés sur l'iTwo, à 48, 64, 96 et 128, avec la lecture qui oscille.
    #[test]
    fn a_measured_backlog_is_fully_removed() {
        for (real, period, bias) in
            [(96, 48, [0, 0, 0]), (80, 64, [-32, -16, 12]), (96, 96, [0, 0, 0]), (112, 128, [-20, -4, 12])]
        {
            let (left, after) = run(real, period, |k| bias[k as usize % 3]);
            assert_eq!(left, 0, "{real} à {period}");
            assert!(after < 200, "{after} périodes");
        }
    }

    /// À 128, une file sans retard se lit au-dessus de zéro : il ne faut pas la raccourcir encore.
    #[test]
    fn nothing_more_than_the_backlog_is_removed() {
        assert_eq!(run(112, 128, |_| 4).0, 0);
        assert_eq!(run(80, 64, |k| [6, -16, 4][k as usize % 3]).0, 0);
    }

    /// Un pilote qui annonce toujours le même retard, quoi qu'on retire : la vraie file garde une
    /// période, et le suivi s'arrête.
    #[test]
    fn a_false_reading_cannot_drain_the_queue() {
        for (period, periods) in [(48, 3), (64, 3), (128, 3), (256, 2)] {
            let (mut b, mut queue) = (Backlog::new(period), period * periods);
            for _ in 0..2000 {
                queue -= b.take();
                b.observe(500);
            }
            assert!(b.is_settled());
            assert!(queue >= period, "{queue} frames restantes à {period} × {periods}");
        }
    }

    #[test]
    fn a_small_backlog_is_kept_as_margin() {
        assert_eq!(run(14, 64, |_| 0).0, 14);
        assert_eq!(run(0, 64, |_| -4).0, 0);
    }

    /// Des réveils tardifs font lire une file plus courte : ils ne doivent pas arrêter le retrait à mi-chemin.
    #[test]
    fn low_readings_do_not_stop_the_removal() {
        assert_eq!(run(96, 48, |k| if k % 20 < 7 { -90 } else { 0 }).0, 0);
    }

    /// Un démarrage suivi du retrait complet, puis un xrun à `at` secondes.
    fn trim_then_xrun(b: &mut Backlog, t0: Instant, at: u64) -> bool {
        let mut real = 96;
        while !b.is_settled() {
            real -= b.take() as i64;
            b.observe(real);
        }
        b.restart(t0 + Duration::from_secs(at))
    }

    #[test]
    fn a_series_of_xruns_keeps_the_long_queue() {
        let (mut b, t0) = (Backlog::new(48), Instant::now());
        assert!(!trim_then_xrun(&mut b, t0, 1));
        assert!(!trim_then_xrun(&mut b, t0, 3));
        assert!(trim_then_xrun(&mut b, t0, 5));
        assert!(b.is_settled() && b.take() == 0);
        // les suivants n'y reviennent pas, et ne le redisent pas
        assert!(!b.restart(t0 + Duration::from_secs(100)));
        assert!(b.is_settled());
    }

    #[test]
    fn isolated_xruns_keep_the_short_queue() {
        let (mut b, t0) = (Backlog::new(48), Instant::now());
        for at in [0, 20, 40, 60, 80] {
            assert!(!trim_then_xrun(&mut b, t0, at));
            assert!(!b.is_settled());
        }
        // une carte qui ne repart pas n'a rien raccourci : elle ne fait pas une série
        for ms in 0..50 {
            assert!(!b.restart(t0 + Duration::from_millis(81_000 + ms)));
        }
        assert!(!b.is_settled());
    }

    /// Le raccord ne fait pas plus de pente que le son lui-même n'en demande : pas de clic.
    #[test]
    fn a_shortened_period_joins_both_neighbours() {
        let tone = |i: usize| (i as f32 * 0.02).sin();
        let from = vec![(0..64).map(tone).collect::<Vec<_>>()];
        let mut to = vec![vec![0.0; 64]];
        let n = shorten(&from, &mut to, 16);
        assert_eq!(n, 48);
        let mut all = vec![tone(0) - 0.02];
        all.extend_from_slice(&to[0][..n]);
        all.push(tone(64));
        let steepest = all.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(steepest < 0.03, "{steepest}");
    }
}
