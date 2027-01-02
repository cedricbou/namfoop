//! **Le son de secours** : quand la chaîne demande plus de calcul que la machine n'en a, la basse
//! passe en direct au lieu de craquer sans fin, jusqu'à ce qu'une autre chaîne soit installée.
//!
//! - **Détecter** ([`Watch`]) : la part de périodes plus longues que leur durée **et** la charge
//!   moyenne, sur la dernière demi-seconde d'horloge ([`WINDOW_SECS`]). La part voit un dépassement léger et
//!   continu ; la moyenne écarte une chaîne irrégulière (une période lourde sur deux) que la file de
//!   sortie absorbe. Un gel du système n'allonge qu'une période. Les périodes où deux chaînes tournent
//!   (fondu, queue de preset) ne comptent pas contre la nouvelle.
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

#[derive(Clone, Copy, Default)]
struct Slice {
    secs: f32,
    periods: u32,
    long: u32,
    load: f32,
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
        s.secs += secs * load.max(1.0);
        s.periods += 1;
        s.long += (load > 1.0) as u32;
        s.load += load.min(LOAD_CAP);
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

/// La chaîne échangeable, doublée de la voie directe.
pub(crate) struct Rescue {
    watch: Watch,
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
            watch: Watch::default(),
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
            return swap.process(buf);
        }
        let dry = &mut self.dry[..buf.len()];
        dry.copy_from_slice(buf);
        self.direct.process(dry);
        if self.on && self.wet == 0.0 {
            return buf.copy_from_slice(dry);
        }
        swap.process(buf);
        let mut wet = self.wet;
        for (x, d) in buf.iter_mut().zip(dry.iter()) {
            wet = if self.on { (wet - self.down).max(0.0) } else { (wet + self.up).min(1.0) };
            *x = wet * *x + (1.0 - wet) * *d;
        }
        self.wet = wet;
        // une chaîne nouvelle est entrée pendant l'extinction de la chaîne trop lourde
        if self.on && swap.fading() {
            self.set(false);
        }
    }

    /// Après chaque période : sa charge et sa durée ; `two` : deux chaînes y ont tourné. Temps réel.
    pub(crate) fn observe(&mut self, load: f32, secs: f32, two: bool) {
        if two {
            self.watch = Watch::default();
        } else if !self.on && self.watch.push(load, secs) {
            // la voie directe repart du volume du moment
            self.direct.reset();
            self.set(true);
        }
    }

    fn set(&mut self, on: bool) {
        self.on = on;
        self.watch = Watch::default();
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

    fn gain(db: f32) -> Chain {
        let mut c = Chain::new();
        c.push(Gain::db(db, "g"));
        c
    }

    fn rescue() -> (Rescue, SwapChain, SwapHandle) {
        let (swap, handle) = swap_pair(gain(-20.0), 48000, 64, 20.0, 0.0);
        (Rescue::new(Chain::new(), 48000, 64, Arc::default()), swap, handle)
    }

    fn overload(r: &mut Rescue, seconds: f32, two: bool) {
        for _ in 0..(seconds / (1.5 * PERIOD)) as usize {
            r.observe(1.5, PERIOD, two);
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
        let (mut r, ..) = rescue();
        overload(&mut r, 0.4, false);
        overload(&mut r, 1.0, true);
        overload(&mut r, 0.4, false);
        assert!(!r.on);
        overload(&mut r, 0.2, false);
        assert!(r.on);
    }

    /// De la chaîne à la basse en direct, puis au son suivant : jamais de saut, et la chaîne trop
    /// lourde est rendue.
    #[test]
    fn it_fades_to_the_bass_then_to_the_next_sound() {
        let (mut r, mut swap, mut handle) = rescue();
        let mut out = play(&mut r, &mut swap, 4);
        assert!(out.iter().all(|x| (x - 0.1).abs() < 1e-6), "la chaîne seule");
        overload(&mut r, 0.6, false);
        assert!(r.flag.load(Ordering::Relaxed));
        out.extend(play(&mut r, &mut swap, 10));
        assert_eq!(out.last(), Some(&1.0), "la basse en direct");
        overload(&mut r, 2.0, false);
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

    /// Un son demandé pendant l'extinction entre quand même.
    #[test]
    fn a_sound_sent_during_the_fade_down_is_heard() {
        let (mut r, mut swap, mut handle) = rescue();
        overload(&mut r, 0.6, false);
        play(&mut r, &mut swap, 1);
        assert!(handle.send(gain(-6.0)).is_ok());
        let out = play(&mut r, &mut swap, 40);
        assert!(!r.on);
        assert!((out.last().unwrap() - dsp::db_to_gain(-6.0)).abs() < 1e-6);
    }
}
