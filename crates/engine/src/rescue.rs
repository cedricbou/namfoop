//! **Le son de secours** : quand la chaîne demande plus de calcul que la machine n'en a, la basse
//! passe en direct au lieu de craquer sans fin, jusqu'à ce qu'une autre chaîne soit installée.
//!
//! - **Détecter** ([`Watch`]) : la part de périodes plus longues que leur durée **et** la charge
//!   moyenne, sur la dernière demi-seconde d'horloge ([`WINDOW_SECS`]). La part voit un dépassement léger et
//!   continu ; la moyenne écarte une chaîne irrégulière (une période lourde sur deux) que la file de
//!   sortie absorbe. Un gel du système n'allonge qu'une période. Les périodes où deux chaînes tournent
//!   (fondu, queue de preset) ne comptent pas contre la nouvelle.
//!   Une chaîne irrégulière peut craquer sans fin sous cette moyenne : [`Crackles`] compte alors les
//!   craquements eux-mêmes, et ne retient que ceux d'une chaîne lourde, sans répit pendant
//!   [`CRACKLING_SECS`] secondes.
//!   Une période qui traîne avec une queue, elle, l'abrège bien avant ([`Overload`]) : le nouveau son
//!   passe avant la fin de l'ancien.
//! - **Agir** ([`Rescue::process`]), dans le fil audio et sans attendre le contrôle : un fondu de
//!   [`DOWN_MS`] vers la voie directe (`EngineConfig::direct` : volume, master et limiteur, sans
//!   aucun bloc), puis la chaîne n'est plus appelée. Elle reste en place, jamais libérée ici.
//! - **Sortir** : seule une chaîne nouvelle réarme, par un fondu de [`UP_MS`]. Redemander le même son en
//!   installe une autre (`bank::Bank::switch`), qui retombe en secours si elle dépasse encore.
//!
//! La voie directe reçoit l'entrée **après** la basse coupée (`cut.rs`) : coupée, elle le reste.
//! Aucune allocation, aucun verrou.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use dsp::swap::SwapChain;
use dsp::{Chain, Stage};

/// Le temps sur lequel on juge la chaîne (s) : celui que le bassiste entend craquer, donc une période
/// trop longue y compte pour ce qu'elle a pris, pas pour ce qu'elle joue.
pub const WINDOW_SECS: f32 = 0.5;
/// Le fondu vers la basse en direct (ms) : court, la chaîne trop lourde tourne encore.
pub const DOWN_MS: f32 = 5.0;
/// Le fondu vers la chaîne nouvelle (ms).
pub const UP_MS: f32 = 20.0;

/// Part de périodes trop longues à partir de laquelle la chaîne est trop lourde.
const LONG_SHARE: f32 = 0.4;
/// Charge moyenne en dessous de laquelle la file de sortie absorbe les périodes trop longues. Un
/// peu sous 1 : la carte et le système prennent aussi leur part de la période.
const MEAN_LOAD: f32 = 0.97;
/// Ce qu'une seule période peut peser dans la moyenne : un gel de 100 ms n'y vaut pas 75 périodes.
const LOAD_CAP: f32 = 2.0;
/// La fenêtre glisse par tranches, sans dépendre de la taille de bloc ni rien allouer.
const SLICES: usize = 10;

/// Périodes d'affilée trop longues avant de dire la machine dépassée. Un gel du système n'en allonge
/// qu'une ; à quatre, la file de sortie n'est pas encore vide quand le dépassement est léger.
const OVERLOADED_AFTER: u32 = 4;

/// Distingue une chaîne trop lourde d'une période isolée trop longue.
#[derive(Default)]
struct Overload {
    run: u32,
}

impl Overload {
    /// `load` : part de la période passée à la traiter. Vrai tant que la machine est dépassée.
    fn update(&mut self, load: f32) -> bool {
        self.run = if load > 1.0 { self.run.saturating_add(1) } else { 0 };
        self.run >= OVERLOADED_AFTER
    }
}

#[derive(Clone, Copy, Default)]
struct Slice {
    secs: f32,
    periods: u32,
    long: u32,
    load: f32,
}

impl Slice {
    /// Compte une période : une trop longue dure ce qu'elle a pris, pas ce qu'elle joue.
    fn add(&mut self, load: f32, secs: f32) {
        self.secs += secs * load.max(1.0);
        self.periods += 1;
        self.long += (load > 1.0) as u32;
        self.load += load.min(LOAD_CAP);
    }
}

/// La charge de la dernière demi-seconde.
#[derive(Default)]
struct Watch {
    slices: [Slice; SLICES],
    at: usize,
    full: usize,
}

impl Watch {
    /// Compte une période (`load` : part de sa durée `secs` passée à la traiter). Vrai quand la
    /// fenêtre, pleine, dit la chaîne trop lourde.
    fn push(&mut self, load: f32, secs: f32) -> bool {
        let s = &mut self.slices[self.at];
        s.add(load, secs);
        if s.secs < WINDOW_SECS / SLICES as f32 {
            return false;
        }
        self.full = (self.full + 1).min(SLICES);
        let heavy = self.full == SLICES && self.too_heavy();
        self.at = (self.at + 1) % SLICES;
        self.slices[self.at] = Slice::default();
        heavy
    }

    fn too_heavy(&self) -> bool {
        let (mut periods, mut long, mut load) = (0, 0, 0.0);
        for s in &self.slices {
            periods += s.periods;
            long += s.long;
            load += s.load;
        }
        let n = periods.max(1) as f32;
        long as f32 >= LONG_SHARE * n && load >= MEAN_LOAD * n
    }
}

/// Craquements par seconde à partir desquels une seconde est mauvaise. Un son qui en fait moins se
/// joue encore : mieux vaut l'entendre craquer que le perdre.
const CRACKLES_PER_SEC: u64 = 3;
/// Secondes mauvaises d'affilée avant de céder : une rafale du système ou de la carte est passée.
const CRACKLING_SECS: u32 = 3;
/// Charge moyenne en dessous de laquelle la chaîne n'est pas la cause des craquements.
const CRACKLING_LOAD: f32 = 0.7;

/// Distingue une chaîne lourde qui craque sans répit d'une perturbation passagère.
#[derive(Default)]
struct Crackles {
    second: Slice,
    count: u64,
    run: u32,
}

impl Crackles {
    /// Compte une période et les craquements survenus depuis la précédente. Vrai quand la chaîne est
    /// à remplacer.
    fn push(&mut self, load: f32, secs: f32, crackles: u64) -> bool {
        self.second.add(load, secs);
        self.count += crackles;
        if self.second.secs < 1.0 {
            return false;
        }
        let heavy = self.second.load >= CRACKLING_LOAD * self.second.periods as f32;
        self.run = if heavy && self.count >= CRACKLES_PER_SEC { self.run + 1 } else { 0 };
        (self.second, self.count) = (Slice::default(), 0);
        self.run >= CRACKLING_SECS
    }
}

/// La chaîne échangeable, doublée de la voie directe.
pub(crate) struct Rescue {
    overload: Overload,
    watch: Watch,
    crackles: Crackles,
    /// Le compteur de craquements de la carte à la période précédente.
    xruns: u64,
    /// Deux chaînes ont tourné pendant cette période (fondu, queue).
    two: bool,
    /// Volume, master et limiteur de la session, sans aucun bloc.
    direct: Chain,
    dry: Vec<f32>,
    /// En secours : la chaîne ne joue plus, ou s'éteint.
    on: bool,
    /// Part de la chaîne dans la sortie : 1 quand elle joue seule, 0 quand elle ne tourne plus.
    wet: f32,
    down: f32,
    up: f32,
    /// L'état publié : lu par l'écran et par la banque.
    flag: Arc<AtomicBool>,
}

impl Rescue {
    /// Hors temps réel. `direct` : la voie directe, préparée pour `max_block`.
    pub(crate) fn new(direct: Chain, sample_rate: u32, max_block: usize, flag: Arc<AtomicBool>) -> Self {
        let step = |ms: f32| 1.0 / (ms * 1e-3 * sample_rate.max(1) as f32);
        Self {
            overload: Overload::default(),
            watch: Watch::default(),
            crackles: Crackles::default(),
            xruns: 0,
            two: false,
            direct,
            dry: vec![0.0; max_block.max(1)],
            on: false,
            wet: 1.0,
            down: step(DOWN_MS),
            up: step(UP_MS),
            flag,
        }
    }

    /// Traite la basse sur place, par la chaîne ou en direct. Temps réel.
    pub(crate) fn process(&mut self, swap: &mut SwapChain, buf: &mut [f32]) {
        for chunk in buf.chunks_mut(self.dry.len()) {
            self.process_chunk(swap, chunk);
        }
    }

    fn process_chunk(&mut self, swap: &mut SwapChain, buf: &mut [f32]) {
        if self.on && self.wet == 0.0 && swap.skip_to_next() {
            self.set(false);
        }
        if !self.on && self.wet == 1.0 {
            return self.run(swap, buf);
        }
        let n = buf.len();
        self.dry[..n].copy_from_slice(buf);
        self.direct.process(&mut self.dry[..n]);
        if self.on && self.wet == 0.0 {
            return buf.copy_from_slice(&self.dry[..n]);
        }
        self.run(swap, buf);
        let mut wet = self.wet;
        for (x, d) in buf.iter_mut().zip(&self.dry[..n]) {
            wet = if self.on { (wet - self.down).max(0.0) } else { (wet + self.up).min(1.0) };
            *x = wet * *x + (1.0 - wet) * *d;
        }
        self.wet = wet;
        // une chaîne nouvelle est entrée pendant l'extinction de la chaîne trop lourde ; un grand
        // bloc contient son fondu entier, et n'en laisse voir que la queue
        if self.on && self.two {
            self.set(false);
        }
    }

    /// Fait tourner la chaîne échangeable, et retient si elles étaient deux.
    fn run(&mut self, swap: &mut SwapChain, buf: &mut [f32]) {
        let two = |s: &SwapChain| s.fading() || s.tailing();
        let before = two(swap);
        swap.process(buf);
        self.two |= before || two(swap);
    }

    /// Après chaque période : sa charge, sa durée (s) et le compteur de craquements de la carte.
    /// Temps réel.
    pub(crate) fn observe(&mut self, swap: &mut SwapChain, load: f32, secs: f32, xruns: u64) {
        let crackles = xruns.saturating_sub(self.xruns);
        self.xruns = xruns;
        if self.overload.update(load) {
            swap.cut_tail();
        }
        if std::mem::take(&mut self.two) {
            self.forget();
        } else if !self.on {
            let (over, crackling) = (self.watch.push(load, secs), self.crackles.push(load, secs, crackles));
            if over || crackling {
                // la voie directe repart du volume du moment
                self.direct.reset();
                self.set(true);
            }
        }
    }

    fn forget(&mut self) {
        self.watch = Watch::default();
        self.crackles = Crackles::default();
    }

    fn set(&mut self, on: bool) {
        self.on = on;
        self.forget();
        self.flag.store(on, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use dsp::gain::Gain;
    use dsp::swap::{swap_pair, SwapHandle};

    /// Une période de 64 échantillons à 48 kHz (s).
    const PERIOD: f32 = 64.0 / 48000.0;

    /// Au bout de combien de secondes la suite de charges déclenche, sur dix secondes de son.
    fn triggers(load: impl Fn(usize) -> f32) -> Option<f32> {
        let mut w = Watch::default();
        let mut secs = 0.0;
        (0..7500)
            .find(|i| {
                secs += PERIOD * load(*i).max(1.0);
                w.push(load(*i), PERIOD)
            })
            .map(|_| secs)
    }

    #[test]
    fn a_steady_overload_triggers_in_half_a_second() {
        for load in [1.07, 1.25, 3.0] {
            let at = triggers(|_| load).expect("déclenché");
            assert!((0.45..0.6).contains(&at), "charge {load} : {at} s");
        }
        // une période qui passe de justesse ne remet rien à zéro
        assert!(triggers(|i| if i % 2 == 0 { 0.98 } else { 1.02 }).is_some());
        assert!(triggers(|i| if i % 4 == 0 { 0.9 } else { 1.2 }).is_some());
    }

    #[test]
    fn isolated_trouble_does_not_trigger() {
        assert_eq!(triggers(|_| 0.99), None, "lourde, mais elle passe");
        assert_eq!(triggers(|i| if i < 20 { 5.0 } else { 0.4 }), None, "craquements au démarrage");
        assert_eq!(triggers(|i| if i == 1000 { 400.0 } else { 0.5 }), None, "un gel du système");
        assert_eq!(triggers(|i| if i % 100 == 0 { 3.0 } else { 0.6 }), None, "craquements dispersés");
        assert_eq!(triggers(|i| if i % 2 == 0 { 1.1 } else { 0.5 }), None, "la file absorbe");
    }

    /// Au bout de combien de secondes ces craquements, comptés seconde par seconde, font céder une
    /// chaîne de cette charge.
    fn gives_way(load: f32, per_sec: &[u64]) -> Option<usize> {
        let mut c = Crackles::default();
        for (s, n) in per_sec.iter().enumerate() {
            for i in 0..(1.0 / PERIOD) as usize + 1 {
                if c.push(load, PERIOD, if i == 9 { *n } else { 0 }) {
                    return Some(s + 1);
                }
            }
        }
        None
    }

    /// Relevés d'un Core i3 à 64 × 3 : trois modèles à 80 % de charge craquent sans fin, sans jamais
    /// atteindre la charge moyenne qui fait céder en une demi-seconde.
    #[test]
    fn a_heavy_chain_that_keeps_crackling_gives_way() {
        assert_eq!(gives_way(0.8, &[4, 0, 1, 5, 6, 13, 19, 6, 1]), Some(6));
        assert_eq!(triggers(|i| if i % 5 == 0 { 1.1 } else { 0.8 }), None);
    }

    #[test]
    fn passing_crackles_do_not_give_way() {
        let usual = [2, 0, 0, 0, 1, 0, 1, 0, 0, 0, 0, 1, 3, 0, 2, 2, 2, 2];
        assert_eq!(gives_way(0.8, &usual), None, "des craquements dispersés");
        assert_eq!(gives_way(0.8, &[0, 40, 12, 0, 0, 30, 9, 0]), None, "des rafales de deux secondes");
        assert_eq!(gives_way(0.64, &[30; 20]), None, "la chaîne n'est pas en cause");
    }

    /// Le compteur de la carte n'est pas remis à zéro : changer de son repart de sa valeur, et ce qui
    /// a craqué à deux chaînes ne compte pas.
    #[test]
    fn only_the_crackles_of_this_sound_count() {
        let (mut r, mut swap, _handle) = rescue();
        let mut xruns = 0;
        let mut go = |r: &mut Rescue, seconds: f32, two: bool, every: usize| {
            for i in 0..(seconds / PERIOD) as usize {
                xruns += (i % every == 0) as u64;
                r.two = two;
                r.observe(&mut swap, 0.8, PERIOD, xruns);
            }
        };
        go(&mut r, 2.5, false, 50);
        go(&mut r, 0.5, true, 50);
        go(&mut r, 2.5, false, 50);
        go(&mut r, 0.1, true, 50);
        go(&mut r, 5.0, false, 100_000);
        assert!(!r.on);
        go(&mut r, 3.1, false, 50);
        assert!(r.on);
    }

    /// Un gel isolé, ou une charge lourde qui tient dans la période, n'est pas un dépassement.
    #[test]
    fn only_consecutive_long_periods_are_an_overload() {
        let mut o = Overload::default();
        assert!([40.0, 0.5, 1.5, 1.5, 1.5, 0.9, 1.0, 1.0, 1.0, 1.0].iter().all(|l| !o.update(*l)));
        let seen: Vec<bool> = [1.3, 1.3, 1.3, 1.3, 1.3, 0.6].iter().map(|l| o.update(*l)).collect();
        assert_eq!(seen, [false, false, false, true, true, false]);
    }

    fn gain(db: f32) -> Chain {
        let mut c = Chain::new();
        c.push(Gain::db(db, "g"));
        c
    }

    fn rescue() -> (Rescue, SwapChain, SwapHandle) {
        let (swap, handle) = swap_pair(gain(-20.0), 48000, 64, 20.0, 0.0);
        (Rescue::new(Chain::new(), 48000, 64, Arc::default()), swap, handle)
    }

    fn overload(r: &mut Rescue, swap: &mut SwapChain, seconds: f32, two: bool) {
        for _ in 0..(seconds / (1.5 * PERIOD)) as usize {
            r.two = two;
            r.observe(swap, 1.5, PERIOD, 0);
        }
    }

    fn play(r: &mut Rescue, swap: &mut SwapChain, blocks: usize) -> Vec<f32> {
        let mut out = vec![1.0f32; 64 * blocks];
        out.chunks_mut(64).for_each(|b| r.process(swap, b));
        out
    }

    /// Tant que deux chaînes tournent, rien ne se compte contre la nouvelle.
    #[test]
    fn two_chains_at_once_do_not_trigger() {
        let (mut r, mut swap, _handle) = rescue();
        overload(&mut r, &mut swap, 0.4, false);
        overload(&mut r, &mut swap, 1.0, true);
        overload(&mut r, &mut swap, 0.4, false);
        assert!(!r.on);
        overload(&mut r, &mut swap, 0.2, false);
        assert!(r.on);
    }

    /// De la chaîne à la basse en direct, puis au son suivant : jamais de saut, et la chaîne trop
    /// lourde est rendue.
    #[test]
    fn it_fades_to_the_bass_then_to_the_next_sound() {
        let (mut r, mut swap, mut handle) = rescue();
        let mut out = play(&mut r, &mut swap, 4);
        assert!(out.iter().all(|x| (x - 0.1).abs() < 1e-6), "la chaîne seule");
        overload(&mut r, &mut swap, 0.6, false);
        assert!(r.flag.load(Ordering::Relaxed));
        out.extend(play(&mut r, &mut swap, 10));
        assert_eq!(out.last(), Some(&1.0), "la basse en direct");
        overload(&mut r, &mut swap, 2.0, false);
        out.extend(play(&mut r, &mut swap, 10));
        assert_eq!(out.last(), Some(&1.0), "elle y reste");
        assert!(handle.send(gain(-6.0)).is_ok());
        out.extend(play(&mut r, &mut swap, 20));
        assert!(!r.flag.load(Ordering::Relaxed));
        assert!((out.last().unwrap() - dsp::db_to_gain(-6.0)).abs() < 1e-6, "le son suivant");
        assert!(handle.reclaim().is_some(), "la chaîne trop lourde est rendue");
        let jump = out.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jump < 0.005, "saut de {jump}");
    }

    /// Même si son fondu tient tout entier dans un grand bloc.
    #[test]
    fn a_sound_sent_during_the_fade_down_is_heard_with_large_blocks() {
        let (mut swap, mut handle) = swap_pair(gain(-20.0), 48000, 1024, 20.0, 500.0);
        let mut r = Rescue::new(Chain::new(), 48000, 1024, Arc::default());
        overload(&mut r, &mut swap, 0.6, false);
        assert!(r.on && handle.send(gain(-6.0)).is_ok());
        let mut out = vec![1.0f32; 1024 * 4];
        out.chunks_mut(1024).for_each(|b| r.process(&mut swap, b));
        assert!(!r.on);
        assert!((out.last().unwrap() - dsp::db_to_gain(-6.0)).abs() < 1e-6);
    }

    /// Un son demandé pendant l'extinction entre quand même.
    #[test]
    fn a_sound_sent_during_the_fade_down_is_heard() {
        let (mut r, mut swap, mut handle) = rescue();
        overload(&mut r, &mut swap, 0.6, false);
        play(&mut r, &mut swap, 1);
        assert!(handle.send(gain(-6.0)).is_ok());
        let out = play(&mut r, &mut swap, 40);
        assert!(!r.on);
        assert!((out.last().unwrap() - dsp::db_to_gain(-6.0)).abs() < 1e-6);
    }
}
