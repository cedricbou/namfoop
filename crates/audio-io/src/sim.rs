//! Carte simulée : tient le rythme du temps réel dans un thread, sans matériel.
//! Entrée 1 = basse synthétique (une note pincée par seconde, crête ~ -12 dBFS), entrée 2 = bruit
//! faible (~ -60 dBFS), autres entrées silencieuses. Les sorties sont jetées.
//! Device : "NxM" (N entrées, M sorties), défaut "2x2".
//!
//! **Câble arraché** : "NxM,arrache=BLOCS" débranche la carte au bout de BLOCS périodes, pour
//! toujours ; "NxM,arrache=BLOCS:ESSAIS" la fait revenir après ESSAIS réouvertures refusées, puis
//! l'arrache de nouveau au bout d'autant de périodes, et ainsi de suite.
//!
//! **Carte bloquée** : "NxM,bloque=BLOCS" et "NxM,bloque=BLOCS:ESSAIS", de même, mais la carte reste
//! branchée : chaque lecture échoue (`EIO`) jusqu'à ce qu'on la rouvre.

use crate::error::{bail, Result};
use std::sync::atomic::Ordering;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::session::{Card, Session, Shape};
use crate::{rt, Processor, Settings, Stats, Stream};

pub struct SimStream {
    session: Session,
    shape: Shape,
}

/// La carte arrachée ou bloquée en cours de route (voir l'en-tête du module).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Breakdown {
    /// Ce que rendent les lectures, puis les réouvertures refusées.
    errno: i32,
    /// Périodes jouées avant la panne.
    after: u64,
    /// Réouvertures refusées avant que la carte ne revienne. `None` : elle ne revient jamais.
    refused: Option<u32>,
}

fn parse_breakdown(device: Option<&str>) -> Result<Option<Breakdown>> {
    let Some((_, option)) = device.and_then(|d| d.split_once(',')) else { return Ok(None) };
    let (errno, v) = match option.trim().split_once('=') {
        Some(("arrache", v)) => (libc::ENODEV, v),
        Some(("bloque", v)) => (libc::EIO, v),
        _ => {
            bail!("device simulé : option « {option} » inconnue (arrache= ou bloque=, BLOCS ou BLOCS:ESSAIS)")
        }
    };
    let (after, refused) = match v.split_once(':') {
        Some((a, r)) => (a, Some(r.parse()?)),
        None => (v, None),
    };
    Ok(Some(Breakdown { errno, after: after.parse()?, refused }))
}

pub fn parse_device(device: Option<&str>) -> Result<(usize, usize)> {
    let d = device.unwrap_or("2x2");
    let d = d.strip_prefix("sim:").unwrap_or(d);
    let d = d.split_once(',').map_or(d, |(channels, _)| channels);
    let Some((a, b)) = d.split_once('x') else {
        bail!("device simulé « {d} » : format NxM attendu (ex: 2x2)")
    };
    let (n, m): (usize, usize) = (a.trim().parse()?, b.trim().parse()?);
    if n == 0 || m == 0 || n > 64 || m > 64 {
        bail!("device simulé : 1 à 64 entrées / sorties");
    }
    Ok((n, m))
}

/// Générateur déterministe des entrées simulées.
pub struct SimSignal {
    rate: f32,
    t: u64,
    seed: u32,
}

impl SimSignal {
    pub fn new(rate: u32) -> Self {
        Self { rate: rate as f32, t: 0, seed: 0x2545_f491 }
    }

    pub fn fill(&mut self, ins: &mut [Vec<f32>], frames: usize) {
        for k in 0..frames {
            let t = (self.t + k as u64) as f32 / self.rate;
            let note_t = t.fract(); // une note par seconde
            let env = (-note_t * 4.0).exp();
            let f = 55.0;
            let w = 2.0 * std::f32::consts::PI * f * note_t;
            let bass = 0.25 * env * (w.sin() + 0.5 * (2.0 * w).sin() + 0.25 * (3.0 * w).sin());
            self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
            let noise = ((self.seed >> 8) as f32 / (1u32 << 24) as f32 - 0.5) * 0.002;
            for (c, ch) in ins.iter_mut().enumerate() {
                ch[k] = match c {
                    0 => bass,
                    1 => noise,
                    _ => 0.0,
                };
            }
        }
        self.t += frames as u64;
    }
}

struct SimCard {
    signal: SimSignal,
    dt: Duration,
    next: Instant,
    /// Les retards du traitement, comptés ici et non rendus comme des xruns : il n'y a pas de flux
    /// à redémarrer.
    stats: Arc<Stats>,
    /// Périodes restantes avant la panne, et ce que rendent alors les lectures.
    left: Option<(u64, i32)>,
}

impl SimCard {
    fn new(shape: Shape, stats: Arc<Stats>, breakdown: Option<Breakdown>) -> Self {
        Self {
            signal: SimSignal::new(shape.rate),
            dt: Duration::from_secs_f64(shape.period as f64 / shape.rate as f64),
            next: Instant::now(),
            stats,
            left: breakdown.map(|b| (b.after, b.errno)),
        }
    }
}

impl Card for SimCard {
    fn start(&mut self) -> alsa::Result<()> {
        self.next = Instant::now();
        Ok(())
    }

    fn read(&mut self, ins: &mut [Vec<f32>]) -> alsa::Result<()> {
        match &mut self.left {
            Some((0, errno)) => return Err(alsa::Error::new("carte simulée en panne", *errno)),
            Some((left, _)) => *left -= 1,
            None => {}
        }
        let n = ins[0].len();
        self.signal.fill(ins, n);
        Ok(())
    }

    /// Jette la période et attend l'heure de la suivante.
    fn write(&mut self, _outs: &[Vec<f32>]) -> alsa::Result<()> {
        self.next += self.dt;
        let now = Instant::now();
        if now > self.next + self.dt {
            self.stats.xruns.fetch_add(1, Ordering::Relaxed); // traitement trop lent
            self.next = now;
        } else if self.next > now {
            std::thread::sleep(self.next - now);
        }
        Ok(())
    }
}

impl SimStream {
    pub fn start(cfg: &Settings, processor: impl Processor) -> Result<Self> {
        let (n_in, n_out) = parse_device(cfg.device.as_deref())?;
        let breakdown = parse_breakdown(cfg.device.as_deref())?;
        let period = cfg.buffer.max(1) as usize;
        let buffer = period * cfg.periods as usize;
        let shape = Shape { rate: cfg.rate, period, buffer, n_in, n_out };
        let stats = Arc::new(Stats::default());
        let cpu = cfg.cpu;
        let setup = move || {
            rt::disable_denormals();
            rt::setup_audio_thread(cpu);
        };
        let card = SimCard::new(shape, stats.clone(), breakdown);
        let (again, mut refused) = (stats.clone(), 0);
        let reopen = move || {
            if let Some(b) = breakdown.filter(|b| b.refused.is_none_or(|n| refused < n)) {
                refused += 1;
                return Err(alsa::Error::new("ouverture de la carte simulée", b.errno).into());
            }
            refused = 0;
            Ok(SimCard::new(shape, again.clone(), breakdown))
        };
        let session = Session::start("namfoop-sim", card, shape, stats, setup, processor, reopen)?;
        Ok(Self { session, shape })
    }
}

impl Stream for SimStream {
    fn sample_rate(&self) -> u32 {
        self.shape.rate
    }
    fn buffer_size(&self) -> u32 {
        self.shape.period as u32
    }
    fn n_in(&self) -> usize {
        self.shape.n_in
    }
    fn n_out(&self) -> usize {
        self.shape.n_out
    }
    fn description(&self) -> String {
        format!("carte simulée {}x{}", self.shape.n_in, self.shape.n_out)
    }
    fn stats(&self) -> &Arc<Stats> {
        self.session.stats()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_parsing() {
        assert_eq!(parse_device(None).unwrap(), (2, 2));
        assert_eq!(parse_device(Some("14x12")).unwrap(), (14, 12));
        assert_eq!(parse_device(Some("sim:4x6")).unwrap(), (4, 6));
        assert!(parse_device(Some("hw:iTwo")).is_err());
        assert!(parse_device(Some("0x2")).is_err());
        assert_eq!(parse_device(Some("4x6,arrache=300:2")).unwrap(), (4, 6));
        let breakdown = |d| parse_breakdown(Some(d));
        let gone = |refused| Some(Breakdown { errno: libc::ENODEV, after: 300, refused });
        assert_eq!(breakdown("4x6").unwrap(), None);
        assert_eq!(breakdown("4x6,arrache=300").unwrap(), gone(None));
        assert_eq!(breakdown("4x6,arrache=300:2").unwrap(), gone(Some(2)));
        let stuck = Breakdown { errno: libc::EIO, after: 300, refused: Some(2) };
        assert_eq!(breakdown("4x6,bloque=300:2").unwrap(), Some(stuck));
        assert!(breakdown("4x6,arrache=").is_err() && breakdown("4x6,autre=1").is_err());
    }

    #[test]
    fn signal_levels() {
        let mut s = SimSignal::new(48000);
        let mut ins = vec![vec![0f32; 48000]; 3];
        s.fill(&mut ins, 48000);
        let peak = |v: &[f32]| v.iter().fold(0.0f32, |a, x| a.max(x.abs()));
        let db = |x: f32| 20.0 * x.log10();
        assert!((-16.0..-6.0).contains(&db(peak(&ins[0]))), "basse {}", db(peak(&ins[0])));
        assert!(db(peak(&ins[1])) < -50.0);
        assert_eq!(peak(&ins[2]), 0.0);
    }
}
