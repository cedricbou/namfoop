//! Abstraction audio : le moteur fournit un callback, le backend (ALSA direct ou carte simulée)
//! s'occupe de la carte. Même code DSP partout, pour tout tester de tous les côtés.
//!
//! Le nombre de canaux est celui de la carte (iTwo : 2/2, Soundcraft MTK : 14/12...).

#[cfg(test)]
#[global_allocator]
static ALLOC: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

pub mod alsa;
mod command;
mod error;
pub mod rt;
mod session;
pub mod sim;

pub use error::{Error, Result};
use std::sync::atomic::{AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;

/// Accès aux buffers d'un cycle audio. Canaux numérotés à partir de 0.
pub trait Io {
    fn frames(&self) -> usize;
    fn n_in(&self) -> usize;
    fn n_out(&self) -> usize;
    fn input(&self, c: usize) -> &[f32];
    fn output(&mut self, c: usize) -> &mut [f32];
    /// Une entrée et une sortie en même temps (DI, mesure de latence...).
    fn in_out(&mut self, i: usize, o: usize) -> (&[f32], &mut [f32]);
    /// Met toutes les sorties à zéro.
    fn silence(&mut self) {
        for c in 0..self.n_out() {
            self.output(c).fill(0.0);
        }
    }
}

/// Buffers désentrelacés possédés (ALSA, carte simulée, tests).
pub struct VecIo<'a> {
    pub ins: &'a [Vec<f32>],
    pub outs: &'a mut [Vec<f32>],
    pub frames: usize,
}

impl Io for VecIo<'_> {
    fn frames(&self) -> usize {
        self.frames
    }
    fn n_in(&self) -> usize {
        self.ins.len()
    }
    fn n_out(&self) -> usize {
        self.outs.len()
    }
    fn input(&self, c: usize) -> &[f32] {
        &self.ins[c][..self.frames]
    }
    fn output(&mut self, c: usize) -> &mut [f32] {
        &mut self.outs[c][..self.frames]
    }
    fn in_out(&mut self, i: usize, o: usize) -> (&[f32], &mut [f32]) {
        (&self.ins[i][..self.frames], &mut self.outs[o][..self.frames])
    }
}

/// Callback temps réel. Interdit : allocation, lock, I/O.
pub trait Processor: Send + 'static {
    fn process(&mut self, io: &mut dyn Io);
}

impl<F> Processor for F
where
    F: FnMut(&mut dyn Io) + Send + 'static,
{
    fn process(&mut self, io: &mut dyn Io) {
        self(io)
    }
}

/// Backend audio (l'aide de la CLI est dans le binaire, `BackendArg`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// ALSA direct : latence minimale et stable, accès exclusif à la carte
    Alsa,
    /// Carte simulée (basse synthétique sur l'entrée 1) : tests et démo sans matériel
    Sim,
}

/// Réglages audio effectifs (CLI > config > défaut).
#[derive(Clone, Debug)]
pub struct Settings {
    pub backend: Kind,
    pub device: Option<String>,
    /// Device ALSA de capture, s'il diffère de `device` (ALSA seulement).
    pub capture_device: Option<String>,
    /// Contrôles mixer ALSA (nom, valeur) réglés à l'ouverture (ALSA seulement), ex.
    /// (« Capture », « 80% ») : voir `alsa::mixer::parse_value`.
    pub mixer: Vec<(String, String)>,
    /// Cœur sur lequel épingler le thread audio.
    pub cpu: Option<usize>,
    pub buffer: u32,
    pub periods: u32,
    pub rate: u32,
}

impl Default for Settings {
    /// Valeurs par défaut de la CLI quand ni option ni config ne disent rien.
    fn default() -> Self {
        Settings {
            backend: Kind::Alsa,
            device: None,
            capture_device: None,
            mixer: Vec::new(),
            cpu: None,
            buffer: 64,
            periods: 3,
            rate: 48000,
        }
    }
}

/// Pourquoi la carte ne joue pas.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum CardLoss {
    /// Le système ne la voit plus.
    Unplugged = 1,
    /// Elle est encore branchée, mais ne livre ou ne prend plus aucune période.
    Blocked = 2,
}

impl CardLoss {
    fn from_u8(v: u8) -> Option<Self> {
        [Self::Unplugged, Self::Blocked].into_iter().find(|l| *l as u8 == v)
    }
}

/// S'accorde avec « carte son » : « débranchée », « bloquée ».
impl std::fmt::Display for CardLoss {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_str(match self {
            Self::Unplugged => "débranchée",
            Self::Blocked => "bloquée",
        })
    }
}

/// Infos partagées entre le thread audio et le reste de l'appli.
#[derive(Default)]
pub struct Stats {
    pub xruns: AtomicU64,
    /// Un [`CardLoss`], ou 0 quand la carte joue (voir [`Stats::card_loss`]).
    loss: AtomicU8,
    /// Le premier [`CardLoss`] depuis l'ouverture, ou 0 (voir [`Stats::was_lost`]).
    first_loss: AtomicU8,
}

impl Stats {
    pub fn xruns(&self) -> u64 {
        self.xruns.load(Ordering::Relaxed)
    }

    /// La carte ne joue pas, et namfoop attend de la rouvrir : débranchée ou bloquée. Le flux
    /// continue sur du silence et redevient sonore tout seul quand elle revient.
    pub fn card_gone(&self) -> bool {
        self.card_loss().is_some()
    }

    /// Pourquoi la carte ne joue pas ; `None` quand elle joue. Une carte bloquée qui disparaît
    /// pendant l'attente devient débranchée.
    pub fn card_loss(&self) -> Option<CardLoss> {
        CardLoss::from_u8(self.loss.load(Ordering::Relaxed))
    }

    /// La première perte de la carte depuis l'ouverture, **même si elle est revenue**. Ce qu'on a
    /// mesuré entre-temps contient du silence : une mesure ne conclut rien dans ce cas.
    pub fn was_lost(&self) -> Option<CardLoss> {
        CardLoss::from_u8(self.first_loss.load(Ordering::Relaxed))
    }

    /// Note la perte, et rend la précédente si la carte manquait déjà.
    pub(crate) fn lose(&self, why: CardLoss) -> Option<CardLoss> {
        let _ = self.first_loss.compare_exchange(0, why as u8, Ordering::Relaxed, Ordering::Relaxed);
        CardLoss::from_u8(self.loss.swap(why as u8, Ordering::Relaxed))
    }

    /// Une carte bloquée n'est plus là. Sans effet si elle joue de nouveau.
    pub(crate) fn blocked_card_left(&self) {
        let (blocked, unplugged) = (CardLoss::Blocked as u8, CardLoss::Unplugged as u8);
        let _ = self.loss.compare_exchange(blocked, unplugged, Ordering::Relaxed, Ordering::Relaxed);
    }

    pub(crate) fn card_back(&self) {
        self.loss.store(0, Ordering::Relaxed);
    }
}

/// Flux audio en cours ; l'arrêt se fait au drop.
pub trait Stream {
    fn sample_rate(&self) -> u32;
    fn buffer_size(&self) -> u32;
    fn n_in(&self) -> usize;
    fn n_out(&self) -> usize;
    fn description(&self) -> String;
    fn stats(&self) -> &Arc<Stats>;
}

/// Démarre un flux. `quiet` : pas de log d'info (assistant plein écran).
pub fn start_with(cfg: &Settings, processor: impl Processor, quiet: bool) -> Result<Box<dyn Stream>> {
    if cfg.capture_device.is_some() && cfg.backend != Kind::Alsa {
        log::warn!("device de capture séparé ignoré : ALSA seulement");
    }
    if !cfg.mixer.is_empty() && cfg.backend != Kind::Alsa {
        log::warn!("contrôles mixer du profil ignorés : ALSA seulement (régler la carte avec alsamixer)");
    }
    let stream: Box<dyn Stream> = match cfg.backend {
        Kind::Alsa => Box::new(alsa::AlsaStream::start(cfg, processor)?),
        Kind::Sim => Box::new(sim::SimStream::start(cfg, processor)?),
    };
    // Stabilisation : les premiers callbacks sont à froid. Les xruns comptés ensuite sont ceux
    // du régime établi.
    std::thread::sleep(std::time::Duration::from_millis(500));
    stream.stats().xruns.store(0, Ordering::Relaxed);
    if !quiet {
        log::info!(
            "{} : {} Hz, buffer {} frames ({:.2} ms), {} entrée(s) / {} sortie(s)",
            stream.description(),
            stream.sample_rate(),
            stream.buffer_size(),
            stream.buffer_size() as f64 * 1000.0 / stream.sample_rate() as f64,
            stream.n_in(),
            stream.n_out(),
        );
    }
    Ok(stream)
}

pub fn start(cfg: &Settings, processor: impl Processor) -> Result<Box<dyn Stream>> {
    start_with(cfg, processor, false)
}
