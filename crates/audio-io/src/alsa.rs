//! Backend ALSA direct, latence fixe = (periods + 1) × période + conversion de la carte.
//! Si PipeWire tient la carte, son profil est passé à « off » le temps de la session.
//!
//! **Démarrage et reprise après un xrun** : les deux flux ne sont **pas** liés (`snd_pcm_link`).
//! La capture part d'abord ; le playback, amorcé de `periods − 1` périodes de silence, part juste
//! après la **première période lue**, qui est écrite aussitôt : il porte alors ses `periods`
//! périodes, comme si les deux flux étaient partis ensemble. Sur l'iTwo (snd-usb-audio), un groupe
//! lié démarre bien la première fois mais **ne repart jamais** après un xrun : la capture ne livre
//! plus sa première période, le playback se vide, et l'xrun recommence à chaque reprise (mesuré,
//! voir `crates/audio-io/CLAUDE.md`). Le même chemin sert donc au démarrage et à chaque reprise.
//! Partir l'un après l'autre laisse, selon la machine, un retard dans la file de sortie :
//! [`backlog`] le résorbe dans les premiers dixièmes de seconde.

mod backlog;
pub mod format;
pub mod mixer;

use crate::error::{bail, Context, Error, Result};
use alsa::pcm::{Access, HwParams, State, PCM};
use alsa::{Direction, ValueOr};
use backlog::Backlog;
use format::SampleFormat;
use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::session::{Card, Session, Shape};
use crate::{command, rt, Processor, Settings, Stats, Stream};

/// Les cartes ALSA vues et la marche à suivre : le message d'une carte qui manque.
/// `again` : la carte était nommée (relancer `setup`) et non absente de la config (le lancer).
fn no_card_message(what: &str, cards: &[(String, String)], again: bool) -> String {
    let seen = if cards.is_empty() {
        "aucune carte son ALSA visible".to_string()
    } else {
        let list: Vec<String> = cards.iter().map(|(id, name)| format!("{id} ({name})")).collect();
        format!("cartes vues : {}", list.join(", "))
    };
    let setup = if again { "relancer" } else { "lancer" };
    format!(
        "{what}\n  {seen}\n  {setup} « namfoop setup », ou nommer la carte : --device hw:<id>\
         \n  sans carte : --backend sim --device 4x6"
    )
}

/// Carte nommée mais introuvable : débranchée, ou nom ALSA changé (à distinguer d'`EBUSY`,
/// qui est une carte présente et tenue par une autre application).
fn is_absent(e: &Error) -> bool {
    e.alsa().is_some_and(|a| a.errno() == libc::ENODEV || a.errno() == libc::ENOENT)
}

pub struct AlsaStream {
    session: Session,
    shape: Shape,
    device: String,
    capture_device: String,
}

struct Pcms {
    capture: PCM,
    playback: PCM,
    rate: u32,
    period: usize,
    playback_frames: usize,
    ch_in: usize,
    ch_out: usize,
    fmt_in: SampleFormat,
    fmt_out: SampleFormat,
}

/// Nombre de canaux à ouvrir : celui de la carte pour un device `hw:` (fixe en général),
/// 2 pour un device qui accepte n'importe quoi (`plughw:`, `default`).
fn channels(hwp: &HwParams) -> Result<u32> {
    let (min, max) = (hwp.get_channels_min()?, hwp.get_channels_max()?);
    Ok(if max <= 64 { max } else { min.max(2) })
}

/// Premier format de `SampleFormat::PREFERENCE` accepté par la carte.
fn negotiate(hwp: &HwParams) -> Result<SampleFormat> {
    let Some(f) = SampleFormat::PREFERENCE.into_iter().find(|f| hwp.test_format(f.alsa()).is_ok()) else {
        bail!("aucun format supporté par la carte (essayés : S32_LE, S24_3LE, S24_LE, S16_LE)")
    };
    hwp.set_format(f.alsa())?;
    Ok(f)
}

struct Setup {
    rate: u32,
    period: usize,
    buffer: usize,
    channels: usize,
    format: SampleFormat,
}

fn setup(pcm: &PCM, rate: u32, period: u32, periods: u32) -> Result<Setup> {
    let hwp = HwParams::any(pcm)?;
    hwp.set_access(Access::RWInterleaved)?;
    let format = negotiate(&hwp)?;
    let ch = channels(&hwp)?;
    hwp.set_channels(ch)?;
    hwp.set_rate(rate, ValueOr::Nearest)?;
    hwp.set_period_size(period as alsa::pcm::Frames, ValueOr::Nearest)?;
    hwp.set_periods(periods, ValueOr::Nearest)?;
    pcm.hw_params(&hwp)?;
    let hwp = pcm.hw_params_current()?;
    let got_rate = hwp.get_rate()?;
    let got_period = hwp.get_period_size()? as usize;
    let got_buffer = hwp.get_buffer_size()? as usize;

    let swp = pcm.sw_params_current()?;
    swp.set_avail_min(got_period as alsa::pcm::Frames)?;
    // jamais de démarrage automatique : voir l'en-tête du module
    swp.set_start_threshold(i32::MAX as alsa::pcm::Frames)?;
    pcm.sw_params(&swp)?;
    Ok(Setup { rate: got_rate, period: got_period, buffer: got_buffer, channels: ch as usize, format })
}

/// Nombre de canaux d'un device dans une direction, sans le démarrer.
/// `Ok(0)` si la direction n'existe pas (ex. HDMI : pas d'entrée).
pub fn probe_channels(device: &str, capture: bool) -> std::result::Result<usize, ProbeError> {
    let dir = if capture { Direction::Capture } else { Direction::Playback };
    let pcm = match PCM::new(device, dir, true) {
        Ok(p) => p,
        Err(e) if e.errno() == libc::EBUSY => return Err(ProbeError::Busy),
        Err(e) if e.errno() == libc::ENOENT => return Ok(0),
        Err(e) => return Err(ProbeError::Other(e.to_string())),
    };
    let hwp = HwParams::any(&pcm).map_err(|e| ProbeError::Other(e.to_string()))?;
    channels(&hwp).map(|c| c as usize).map_err(|e| ProbeError::Other(e.to_string()))
}

#[derive(Debug, Clone, PartialEq)]
pub enum ProbeError {
    /// Tenu par une autre application (souvent PipeWire, libéré à l'ouverture par namfoop).
    Busy,
    Other(String),
}

/// Canaux d'une carte USB d'après /proc (lisible même quand PipeWire tient la carte).
pub fn proc_usb_channels(device: &str) -> Option<(usize, usize)> {
    let idx = alsa_card_index(device)?;
    let text = std::fs::read_to_string(format!("/proc/asound/card{idx}/stream0")).ok()?;
    let grab = |section: &str| -> Option<usize> {
        let rest = &text[text.find(section)?..];
        let line = rest.lines().find(|l| l.trim_start().starts_with("Channels:"))?;
        line.split(':').nth(1)?.trim().parse().ok()
    };
    Some((grab("Capture:").unwrap_or(0), grab("Playback:").unwrap_or(0)))
}

/// Cartes ALSA du système : (device "hw:<id>", nom lisible).
pub fn cards() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for card in alsa::card::Iter::new().flatten() {
        let id = std::fs::read_to_string(format!("/proc/asound/card{}/id", card.get_index()))
            .map(|s| s.trim().to_string())
            .unwrap_or_else(|_| card.get_index().to_string());
        let name = card.get_name().unwrap_or_else(|_| id.clone());
        out.push((format!("hw:{id}"), name));
    }
    out
}

fn open(device: &str, capture_device: &str, cfg: &Settings) -> Result<Pcms> {
    let playback = PCM::new(device, Direction::Playback, false)?;
    let capture = PCM::new(capture_device, Direction::Capture, false)?;
    let p = setup(&playback, cfg.rate, cfg.buffer, cfg.periods)?;
    // côté capture, un buffer plus grand n'ajoute pas de latence et absorbe les à-coups
    let c = setup(&capture, cfg.rate, cfg.buffer, cfg.periods.max(4))?;
    let (rate_p, period_p, rate_c, period_c) = (p.rate, p.period, c.rate, c.period);
    log::info!("format ALSA : capture {}, lecture {}", c.format.name(), p.format.name());
    if rate_p != rate_c || period_p != period_c {
        bail!("capture/playback incompatibles : {rate_c}/{period_c} vs {rate_p}/{period_p}");
    }
    if rate_p != cfg.rate || period_p != cfg.buffer as usize {
        log::warn!("ALSA a imposé {rate_p} Hz / période {period_p} (demandé {} / {})", cfg.rate, cfg.buffer);
    }
    if capture_device != device {
        log::warn!(
            "capture ({capture_device}) et lecture ({device}) sur deux cartes : horloges distinctes, dérive possible"
        );
    }
    Ok(Pcms {
        capture,
        playback,
        rate: rate_c,
        period: period_p,
        playback_frames: p.buffer,
        ch_in: c.channels,
        ch_out: p.channels,
        fmt_in: c.format,
        fmt_out: p.format,
    })
}

/// Prépare les deux flux, amorce le playback de `periods − 1` périodes de silence et démarre la
/// **capture** seule : le playback part à la première période lue ([`start_playback`]).
fn prime_and_start(p: &Pcms, io: &alsa::pcm::IO<u8>, silence: &[u8]) -> alsa::Result<()> {
    p.playback.prepare()?;
    if p.capture.state() != State::Prepared {
        p.capture.prepare()?;
    }
    let mut left = p.playback_frames.saturating_sub(p.period).max(p.period);
    while left > 0 {
        let n = left.min(p.period);
        left -= io.writei(&silence[..n * p.ch_out * p.fmt_out.bytes()])?;
    }
    p.capture.start()
}

/// Démarre le playback amorcé par [`prime_and_start`], juste avant d'y écrire la première période.
fn start_playback(p: &Pcms) -> alsa::Result<()> {
    if p.playback.state() == State::Prepared {
        p.playback.start()?;
    }
    Ok(())
}

impl Pcms {
    fn shape(&self) -> Shape {
        Shape {
            rate: self.rate,
            period: self.period,
            buffer: self.playback_frames,
            n_in: self.ch_in,
            n_out: self.ch_out,
        }
    }
}

/// Les deux flux d'une carte ouverte, et leurs tampons d'octets entrelacés.
struct AlsaCard {
    pcms: Pcms,
    raw_in: Vec<u8>,
    raw_out: Vec<u8>,
    silence: Vec<u8>,
    /// Les flux ont déjà démarré : les redémarrer commence par les arrêter.
    started: bool,
    /// Le playback attend la première période lue (voir l'en-tête du module).
    playback_waiting: bool,
    /// Retard de la file de sortie, à résorber après chaque démarrage.
    backlog: Backlog,
    /// Une période raccourcie par [`backlog::shorten`].
    shortened: Vec<Vec<f32>>,
}

impl AlsaCard {
    fn new(pcms: Pcms) -> Self {
        let bytes_in = pcms.period * pcms.ch_in * pcms.fmt_in.bytes();
        let bytes_out = pcms.period * pcms.ch_out * pcms.fmt_out.bytes();
        Self {
            raw_in: vec![0; bytes_in],
            raw_out: vec![0; bytes_out],
            silence: vec![0; bytes_out],
            started: false,
            playback_waiting: true,
            backlog: Backlog::new(pcms.period),
            shortened: vec![vec![0.0; pcms.period]; pcms.ch_out],
            pcms,
        }
    }
}

impl Card for AlsaCard {
    fn start(&mut self) -> alsa::Result<()> {
        let p = &self.pcms;
        if self.started {
            let _ = p.capture.drop();
            let _ = p.playback.drop();
            if self.backlog.restart(Instant::now()) {
                log::warn!(
                    "craquements en série : la sortie garde une file plus longue, la latence peut \
                     monter de 2 ms jusqu'au prochain lancement"
                );
            }
        }
        self.started = true;
        self.playback_waiting = true;
        prime_and_start(p, &p.playback.io_bytes(), &self.silence)
    }

    fn read(&mut self, ins: &mut [Vec<f32>]) -> alsa::Result<()> {
        let p = &self.pcms;
        let frame = p.ch_in * p.fmt_in.bytes();
        let io = p.capture.io_bytes();
        let mut got = 0;
        while got < p.period {
            got += io.readi(&mut self.raw_in[got * frame..])?;
        }
        if self.playback_waiting {
            start_playback(p)?;
            self.playback_waiting = false;
        }
        p.fmt_in.decode(&self.raw_in, ins, p.period);
        Ok(())
    }

    fn write(&mut self, outs: &[Vec<f32>]) -> alsa::Result<()> {
        let p = &self.pcms;
        let frame = p.ch_out * p.fmt_out.bytes();
        let cut = self.backlog.take();
        let frames = if cut == 0 {
            p.fmt_out.encode(outs, &mut self.raw_out, p.period);
            p.period
        } else {
            let frames = backlog::shorten(outs, &mut self.shortened, cut);
            p.fmt_out.encode(&self.shortened, &mut self.raw_out, frames);
            frames
        };
        let io = p.playback.io_bytes();
        let mut done = 0;
        while done < frames {
            done += io.writei(&self.raw_out[done * frame..frames * frame])?;
        }
        if !self.backlog.is_settled() {
            let (_, delay) = p.playback.avail_delay()?;
            self.backlog.observe(delay - p.playback_frames as i64);
        }
        Ok(())
    }
}

impl Drop for AlsaCard {
    fn drop(&mut self) {
        let _ = self.pcms.playback.drop();
        let _ = self.pcms.capture.drop();
    }
}

/// Rouvre une carte débranchée ou bloquée, par son nom : elle doit retrouver la forme qu'elle avait, celle
/// pour laquelle le routage a été vérifié. PipeWire a pu la reprendre en la voyant revenir.
fn reopen(
    device: &str,
    capture_device: &str,
    cfg: &Settings,
    shape: Shape,
    pw: &mut Vec<PipewireRelease>,
) -> Result<AlsaCard> {
    let pcms = match open(device, capture_device, cfg) {
        Err(e) if is_busy(&e) => {
            PipewireRelease::acquire_all(device, capture_device, pw)?;
            return Err(e).context(format!("{device} occupé par une autre application"));
        }
        r => r?,
    };
    if pcms.shape() != shape {
        bail!("{device} revient avec d'autres réglages : {:?} au lieu de {shape:?}", pcms.shape());
    }
    // une carte qui a perdu son alimentation a oublié ses réglages
    apply_mixer(device, capture_device, cfg);
    Ok(AlsaCard::new(pcms))
}

fn apply_mixer(device: &str, capture_device: &str, cfg: &Settings) {
    mixer::apply(device, &cfg.mixer);
    if capture_device != device {
        mixer::apply(capture_device, &cfg.mixer);
    }
}

impl AlsaStream {
    pub fn start(cfg: &Settings, processor: impl Processor) -> Result<Self> {
        let Some(device) = cfg.device.clone() else {
            bail!("{}", no_card_message("aucune carte son configurée", &cards(), false));
        };
        let capture_device = cfg.capture_device.clone().unwrap_or_else(|| device.clone());
        apply_mixer(&device, &capture_device, cfg);
        let mut pw = Vec::new();
        let pcms = match open(&device, &capture_device, cfg) {
            Ok(p) => p,
            Err(e) if is_busy(&e) => {
                PipewireRelease::acquire_all(&device, &capture_device, &mut pw)
                    .with_context(|| format!("{device} occupé par une autre application"))?;
                if pw.is_empty() {
                    return Err(e).context(format!("{device} occupé par une autre application"));
                }
                std::thread::sleep(Duration::from_millis(500));
                open(&device, &capture_device, cfg).with_context(|| format!("ouverture de {device}"))?
            }
            Err(e) if is_absent(&e) => {
                let what = match &cfg.capture_device {
                    Some(c) if *c != device => format!("cartes « {device} » / « {c} » absentes"),
                    _ => format!("carte « {device} » absente : pas branchée, ou son nom ALSA a changé"),
                };
                return Err(e).context(no_card_message(&what, &cards(), true));
            }
            Err(e) => return Err(e).with_context(|| format!("ouverture de {device}")),
        };
        let shape = pcms.shape();
        let cpu = cfg.cpu;
        let setup = move || {
            match rt::promote_current_thread(80) {
                Some(p) if p >= 80 => log::info!("thread audio en SCHED_FIFO {p}"),
                Some(p) => log::warn!(
                    "thread audio en SCHED_FIFO {p} seulement (rtkit) : pics de charge mesurés jusqu'à ×5 ; \
                     installer realtime-privileges et s'ajouter au groupe realtime (voir le guide, « Temps réel »)"
                ),
                None => log::warn!(
                    "pas de priorité temps réel : installer realtime-privileges et ajouter l'utilisateur au groupe realtime"
                ),
            }
            rt::disable_denormals();
            rt::setup_audio_thread(cpu);
        };
        // `pw` vit avec la réouverture : le profil PipeWire est rendu une fois la carte fermée
        let (d, c, settings) = (device.clone(), capture_device.clone(), cfg.clone());
        let again = move || reopen(&d, &c, &settings, shape, &mut pw);
        let session = Session::start(
            "namfoop-audio",
            AlsaCard::new(pcms),
            shape,
            Arc::default(),
            setup,
            processor,
            again,
        )?;
        Ok(Self { session, shape, device, capture_device })
    }
}

impl Stream for AlsaStream {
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
        if self.capture_device == self.device {
            format!("ALSA « {} »", self.device)
        } else {
            format!("ALSA « {} » (capture « {} »)", self.device, self.capture_device)
        }
    }
    fn stats(&self) -> &Arc<Stats> {
        self.session.stats()
    }
}

fn is_busy(e: &Error) -> bool {
    e.alsa().is_some_and(|a| a.errno() == libc::EBUSY)
}

/// Libère la carte tenue par PipeWire (profil « off ») et restaure le profil au drop.
struct PipewireRelease {
    card: String,
    profile: String,
}

impl PipewireRelease {
    /// Libère les cartes des deux devices et garde dans `held` de quoi rendre leur profil. Une
    /// carte déjà dans `held`, reprise par PipeWire après un rebranchement, garde le profil
    /// d'origine. Un `pactl` qui ne répond pas arrête tout : inutile de l'attendre à chaque appel.
    fn acquire_all(device: &str, capture_device: &str, held: &mut Vec<Self>) -> Result<()> {
        let second = (capture_device != device).then_some(capture_device);
        for d in std::iter::once(device).chain(second) {
            let Some((card, profile)) = Self::holder(d)? else { continue };
            if held.iter().any(|h| h.card == card) {
                log::info!("PipeWire a repris la carte : profil -> off");
                set_profile(&card, "off")?;
            } else {
                log::info!("PipeWire tient la carte : profil « {profile} » -> off pendant la session");
                let done = set_profile(&card, "off");
                // sans réponse à temps, le profil a pu changer : on le rendra aussi
                if !matches!(done, Ok(false)) {
                    held.push(Self::hold(card, profile));
                }
                done?;
            }
        }
        Ok(())
    }

    /// La carte PipeWire de ce device et son profil actif.
    /// Sans `pactl`, il n'y en a pas ; l'erreur est celle d'un `pactl` qui ne répond pas.
    fn holder(device: &str) -> Result<Option<(String, String)>> {
        let Some(index) = alsa_card_index(device) else { return Ok(None) };
        let out = match pactl(&["list", "cards"]) {
            Ok((_, out)) => out,
            Err(e) if is_timeout(&e) => return Err(e),
            Err(_) => return Ok(None),
        };
        let text = String::from_utf8_lossy(&out);
        let (mut name, mut found, mut profile) = (None, None, None);
        for line in text.lines().map(str::trim) {
            if let Some(n) = line.strip_prefix("Name: ") {
                if found.is_some() {
                    break;
                }
                name = Some(n.to_string());
            } else if line == format!("alsa.card = \"{index}\"") {
                found = name.clone();
            } else if found.is_some() {
                if let Some(p) = line.strip_prefix("Active Profile: ") {
                    profile = Some(p.to_string());
                }
            }
        }
        Ok(found.zip(profile))
    }

    /// De quoi rendre le profil à la fin de la session, panic compris.
    fn hold(card: String, profile: String) -> Self {
        // panic = abort : les Drop ne tournent pas, on restaure aussi depuis le hook
        let (c, pr) = (card.clone(), profile.clone());
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(move |info| {
            restore_profile(&c, &pr);
            prev(info);
        }));
        Self { card, profile }
    }
}

/// Temps laissé à chaque appel de `pactl`, qui répond d'ordinaire en quelques millisecondes.
const PACTL_LIMIT: Duration = Duration::from_secs(2);

fn pactl(args: &[&str]) -> Result<(bool, Vec<u8>)> {
    command::run("pactl", args, PACTL_LIMIT).map_err(|e| match e.kind() {
        std::io::ErrorKind::TimedOut => Error::Context {
            context: format!("PipeWire ne répond pas (pactl, {} s)", PACTL_LIMIT.as_secs()),
            source: Box::new(e),
        },
        _ => e.into(),
    })
}

fn is_timeout(e: &Error) -> bool {
    matches!(e, Error::Context { .. })
}

fn set_profile(card: &str, profile: &str) -> Result<bool> {
    Ok(pactl(&["set-card-profile", card, profile])?.0)
}

fn restore_profile(card: &str, profile: &str) {
    log::info!("restauration du profil PipeWire « {profile} »");
    if !matches!(set_profile(card, profile), Ok(true)) {
        log::warn!("profil PipeWire non rendu : pactl set-card-profile {card} {profile}");
    }
}

impl Drop for PipewireRelease {
    fn drop(&mut self) {
        restore_profile(&self.card, &self.profile);
    }
}

/// "hw:iTwo", "hw:0", "hw:CARD=iTwo,DEV=0", "plughw:1,0" -> index de carte.
pub fn alsa_card_index(device: &str) -> Option<u32> {
    let rest = device.split_once(':')?.1;
    let id = rest.strip_prefix("CARD=").unwrap_or(rest);
    let id = id.split(',').next()?;
    if let Ok(i) = id.parse() {
        return Some(i);
    }
    let link = std::fs::read_link(format!("/proc/asound/{id}")).ok()?;
    link.to_str()?.strip_prefix("card")?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une carte qui manque nomme les cartes vues et la marche à suivre : c'est tout ce que
    /// l'utilisateur a pour s'en sortir, puisque namfoop ne choisit aucune carte à sa place.
    #[test]
    fn a_missing_card_lists_what_is_there_and_what_to_do() {
        let cards = vec![("hw:PCH".to_string(), "HDA Intel PCH".to_string())];
        let m = no_card_message("aucune carte son configurée", &cards, false);
        assert!(m.contains("hw:PCH (HDA Intel PCH)"), "{m}");
        assert!(m.contains("lancer « namfoop setup »") && !m.contains("relancer"), "{m}");
        assert!(m.contains("--device hw:<id>") && m.contains("--backend sim --device 4x6"), "{m}");
        let m = no_card_message("carte « hw:iTwo » absente", &cards, true);
        assert!(m.contains("relancer « namfoop setup »"), "{m}");
        let m = no_card_message("aucune carte son configurée", &[], false);
        assert!(m.contains("aucune carte son ALSA visible"), "{m}");
    }
}
