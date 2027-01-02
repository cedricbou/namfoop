//! Session audio de namfoop : ouvre la carte (`audio-io`), route la basse dans une chaîne
//! échangeable à chaud (`dsp::swap`) et publie les vumètres. Seule crate qui démarre un flux.
//! Voir `CLAUDE.md` de la crate.

pub mod bank;
pub mod cut;
mod error;
pub mod meters;
pub mod metronome;
pub mod raw;
mod rescue;
pub mod router;
pub mod rt;
pub mod tempo;

#[cfg(all(test, debug_assertions))]
#[global_allocator]
static TEST_ALLOC: assert_no_alloc::AllocDisabler = assert_no_alloc::AllocDisabler;

pub use error::{Error, Result};
pub use meters::{Meters, MetersSnapshot};
pub use router::{OutputRoute, Routing, Source};

use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::Instant;

pub use audio_io::CardLoss;
use audio_io::{Io, Processor, Stats, Stream};
use dsp::swap::{SwapChain, SwapHandle};
use meters::fetch_max;
use router::Router;

/// Taille max de bloc pour laquelle une chaîne est préparée : les tampons de ses étages sont
/// alloués pour elle, et un bloc plus grand est découpé en interne — jamais alloué en temps réel.
/// C'est donc un **plafond de préallocation** et non une taille attendue : les buffers d'une carte
/// vont de 16 à 512. Toute session la prend comme [`EngineConfig::max_block`], si bien qu'une
/// chaîne préparée pour l'une convient à toutes.
pub const MAX_BLOCK: usize = 1024;

/// Réglages d'une session.
#[derive(Clone)]
pub struct EngineConfig {
    pub audio: audio_io::Settings,
    pub routing: Routing,
    /// Taille max de bloc pour laquelle la chaîne est préparée (au-delà : découpage interne).
    pub max_block: usize,
    /// Durée du fondu entre deux chaînes (ms).
    pub fade_ms: f32,
    /// **Queue de preset** : durée maximale pendant laquelle la chaîne qu'on quitte finit de
    /// sonner (réverbe, delay) pendant que la nouvelle attaque. 0 : pas de queue (la chaîne quittée
    /// n'est gardée que le temps de son fondu de sortie). Elle coûte une deuxième chaîne de DSP
    /// tant qu'elle sonne, et s'arrête d'elle-même dès qu'elle est éteinte.
    pub trails_ms: f32,
    /// Pas de log d'info au démarrage de la carte (écrans plein écran).
    pub quiet: bool,
    /// Compteur de réduction du limiteur : le même `Arc` doit être donné à la chaîne
    /// (`dsp::chain::LimiterSpec::meter`) pour que `meters().limiter_db` le lise.
    pub limiter_meter: Arc<AtomicU32>,
    /// Tap d'entrée : capacité (échantillons) d'une file où le callback copie l'entrée basse
    /// brute, à vider hors temps réel ([`Engine::take_input_tap`]). `None` : pas de tap.
    pub input_tap: Option<usize>,
    /// **Clic du métronome** (ADR 0008) : ajouté aux sorties qui portent `click = true`. `None` :
    /// pas de métronome du tout. Même sans `None`, aucune sortie ne le reçoit sans l'avoir
    /// demandé, et il reste muet tant que son gain est à zéro.
    pub metronome: Option<metronome::MetronomeConfig>,
    /// **La voie directe** du son de secours (`rescue.rs`) : ce que la basse traverse quand la
    /// chaîne est trop lourde pour la machine. Sans blocs : le volume, le master et le limiteur de
    /// la session. Par défaut, l'entrée telle quelle, **sans limiteur** : toute session qui joue un
    /// son la remplit.
    pub direct: dsp::block::ChainSpec,
}

/// Tap d'entrée côté audio : bloc entier écrit ou bloc compté perdu (jamais d'attente).
struct Tap {
    tx: rtrb::Producer<f32>,
    lost: Arc<AtomicU64>,
}

/// Callback temps réel : routeur + chaîne échangeable + mesures. Aucune allocation.
struct Callback {
    router: Router,
    swap: SwapChain,
    /// La basse en direct quand la chaîne est trop lourde.
    rescue: rescue::Rescue,
    /// La sortie traitée s'éteint une fois la queue jouée, quand la basse est coupée.
    gate: cut::OutputGate,
    meters: Arc<Meters>,
    frame_secs: f32,
    tap: Option<Tap>,
    /// Le compteur de craquements de la carte, connu une fois qu'elle est ouverte.
    stats: Arc<OnceLock<Arc<Stats>>>,
    /// Flush-to-zero déjà activé dans le thread du backend.
    ftz: bool,
}

impl Callback {
    fn process(&mut self, io: &mut dyn Io) {
        if !self.ftz {
            rt::flush_denormals();
            self.ftz = true;
        }
        let t0 = Instant::now();
        if let Some(tap) = &mut self.tap {
            let bass = self.router.bass();
            if bass < io.n_in() {
                let src = io.input(bass);
                match tap.tx.write_chunk_uninit(src.len()) {
                    Ok(chunk) => {
                        chunk.fill_from_iter(src.iter().copied());
                    }
                    Err(_) => {
                        tap.lost.fetch_add(src.len() as u64, Ordering::Relaxed);
                    }
                }
            }
        }
        let (swap, rescue, gate) = (&mut self.swap, &mut self.rescue, &mut self.gate);
        let st = self.router.process(io, |buf| {
            rescue.process(swap, buf);
            gate.process(buf);
        });
        let m = &self.meters;
        if st.in_clips > 0 {
            m.in_clips.fetch_add(st.in_clips, Ordering::Relaxed);
        }
        if st.out_clips > 0 {
            m.out_clips.fetch_add(st.out_clips, Ordering::Relaxed);
        }
        fetch_max(&m.in_peak, st.in_peak);
        fetch_max(&m.out_peak, st.out_peak);
        // part du temps disponible (durée du buffer) passée dans le DSP
        let period = io.frames().max(1) as f32 * self.frame_secs;
        let load = t0.elapsed().as_secs_f32() / period;
        fetch_max(&m.load, load);
        m.load_hist.record(load);
        // trop lourde : la queue de l'ancien son s'abrège, puis la basse passe en direct
        let xruns = self.stats.get().map_or(0, |s| s.xruns());
        self.rescue.observe(&mut self.swap, load, period, xruns);
    }
}

impl Processor for Callback {
    fn process(&mut self, io: &mut dyn Io) {
        Callback::process(self, io)
    }
}

/// Côté contrôle du tap d'entrée.
struct TapRx {
    rx: Option<rtrb::Consumer<f32>>,
    lost: Arc<AtomicU64>,
}

/// Prépare le callback (hors temps réel).
fn callback(
    cfg: &EngineConfig,
    initial: dsp::Chain,
    meters: Arc<Meters>,
    bass_cut: &cut::BassCut,
    rescued: &Arc<AtomicBool>,
) -> Result<(Callback, SwapHandle, Option<TapRx>)> {
    let router = Router::with_metronome(&cfg.routing, cfg.max_block, cfg.metronome.clone(), cfg.audio.rate)?
        .with_cut(bass_cut.clone(), cfg.audio.rate);
    let gate = cut::OutputGate::new(bass_cut.clone(), cfg.audio.rate, cfg.trails_ms);
    let (swap, handle) =
        dsp::swap::swap_pair(initial, cfg.audio.rate, cfg.max_block, cfg.fade_ms, cfg.trails_ms);
    let direct = match cfg.direct.build(cfg.audio.rate, cfg.max_block) {
        Ok(c) => c,
        Err(e) => error::bail!("voie directe : {e}"),
    };
    let rescue = rescue::Rescue::new(direct, cfg.audio.rate, cfg.max_block, rescued.clone());
    let (tap, tap_rx) = match cfg.input_tap {
        Some(capacity) => {
            let (tx, rx) = rtrb::RingBuffer::new(capacity);
            let lost = Arc::new(AtomicU64::new(0));
            (Some(Tap { tx, lost: lost.clone() }), Some(TapRx { rx: Some(rx), lost }))
        }
        None => (None, None),
    };
    let cb = Callback {
        router,
        swap,
        rescue,
        gate,
        meters,
        frame_secs: 1.0 / cfg.audio.rate as f32,
        tap,
        stats: Arc::default(),
        ftz: false,
    };
    Ok((cb, handle, tap_rx))
}

/// Envoi de chaînes depuis un autre thread (thread de construction de `browse`).
pub struct ChainSender {
    handle: SwapHandle,
    /// Bloc et fréquence réels de la carte, pour le préchauffage.
    block: usize,
    rate: u32,
    rescued: Arc<AtomicBool>,
}

impl ChainSender {
    /// La chaîne en place ne joue plus : elle est trop lourde ([`Engine::rescued`]).
    pub fn rescued(&self) -> bool {
        self.rescued.load(Ordering::Relaxed)
    }

    /// Préchauffe la chaîne puis la fait entrer par fondu ; la rend, sans l'avoir préchauffée, si
    /// une autre attend encore d'être prise.
    pub fn send(&mut self, mut chain: dsp::Chain) -> std::result::Result<(), dsp::Chain> {
        if !self.handle.idle() {
            return Err(chain);
        }
        rt::prewarm(&mut chain, self.block, self.rate);
        self.handle.send(chain)
    }

    /// Comme [`ChainSender::send`] pour une chaîne **déjà préchauffée** (banque préchargée) :
    /// le préchauffage coûte 27 à 53 ms, inutile de le repayer à chaque bascule.
    pub fn send_warm(&mut self, chain: dsp::Chain) -> std::result::Result<(), dsp::Chain> {
        if !self.handle.idle() {
            return Err(chain);
        }
        self.handle.send(chain)
    }

    /// Reprend une chaîne rendue par le thread audio au lieu de la libérer (banque préchargée).
    pub fn reclaim(&mut self) -> Option<dsp::Chain> {
        self.handle.reclaim()
    }

    /// Fréquence réelle de la carte.
    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Taille de bloc réelle de la carte (préchauffage).
    pub fn block(&self) -> usize {
        self.block
    }

    /// Libère (hors temps réel) les chaînes retirées par le thread audio.
    pub fn collect(&mut self) -> usize {
        self.handle.collect()
    }

    /// Plus aucune chaîne en attente côté audio.
    pub fn idle(&self) -> bool {
        self.handle.idle()
    }
}

/// Session en cours ; la carte est rendue au drop.
pub struct Engine {
    stream: Box<dyn Stream>,
    sender: Option<ChainSender>,
    meters: Arc<Meters>,
    description: String,
    tap: Option<TapRx>,
    bass_cut: cut::BassCut,
    rescued: Arc<AtomicBool>,
}

impl Engine {
    /// Ouvre la carte, vérifie le routage contre ses canaux, et démarre avec `initial`
    /// (préparée pour `cfg.audio.rate` et `cfg.max_block`). La fréquence réelle de la carte
    /// ([`Engine::sample_rate`]) est à vérifier par l'appelant : la carte peut en imposer une
    /// autre, et une chaîne vide (calibration) s'en accommode.
    pub fn start(cfg: EngineConfig, mut initial: dsp::Chain) -> Result<Engine> {
        rt::prepare_process(cfg.audio.cpu);
        rt::prewarm(&mut initial, cfg.audio.buffer as usize, cfg.audio.rate);
        let meters = Arc::new(Meters { limiter: cfg.limiter_meter.clone(), ..Default::default() });
        let bass_cut = cut::BassCut::new();
        let rescued = Arc::new(AtomicBool::new(false));
        let (cb, handle, tap) = callback(&cfg, initial, meters.clone(), &bass_cut, &rescued)?;
        let stats = cb.stats.clone();
        let check = Router::new(&cfg.routing, cfg.max_block)?; // validé une fois la carte ouverte
        let description = check.describe();
        let stream = audio_io::start_with(&cfg.audio, cb, cfg.quiet)?;
        check.validate(stream.n_in(), stream.n_out())?;
        let _ = stats.set(stream.stats().clone());
        let sender = ChainSender {
            handle,
            block: stream.buffer_size() as usize,
            rate: stream.sample_rate(),
            rescued: rescued.clone(),
        };
        Ok(Engine { stream, sender: Some(sender), meters, description, tap, bass_cut, rescued })
    }

    /// Change de chaîne par fondu ; rend la chaîne si une autre attend encore d'être prise (ou
    /// si l'envoi a été confié à un autre thread par [`Engine::take_chain_sender`]).
    /// Les chaînes retirées sont libérées ici, hors temps réel.
    pub fn send_chain(&mut self, chain: dsp::Chain) -> std::result::Result<(), dsp::Chain> {
        match &mut self.sender {
            Some(s) => s.send(chain),
            None => Err(chain),
        }
    }

    /// Plus aucune chaîne en attente côté audio.
    pub fn idle(&self) -> bool {
        self.sender.as_ref().is_none_or(ChainSender::idle)
    }

    /// Confie l'envoi des chaînes à un autre thread (une seule fois).
    pub fn take_chain_sender(&mut self) -> Option<ChainSender> {
        self.sender.take()
    }

    /// **La basse coupée** (accordeur, `cut.rs`) : la case que le contrôle écrit. Coupée, la basse
    /// ne sort plus ni traitée ni en DI ; le micro et le clic continuent. Au démarrage : jouée.
    pub fn bass_cut(&self) -> cut::BassCut {
        self.bass_cut.clone()
    }

    /// File du tap d'entrée (une seule fois), si `input_tap` était demandé.
    pub fn take_input_tap(&mut self) -> Option<rtrb::Consumer<f32>> {
        self.tap.as_mut()?.rx.take()
    }

    /// Échantillons du tap perdus parce que la file était pleine (lecture trop lente).
    pub fn tap_lost(&self) -> u64 {
        self.tap.as_ref().map_or(0, |t| t.lost.load(Ordering::Relaxed))
    }

    /// Lit les mesures et remet les crêtes à zéro.
    pub fn meters(&self) -> MetersSnapshot {
        self.meters.take()
    }

    /// Répartition de la charge des callbacks depuis le dernier `clear_load_history`.
    pub fn load_summary(&self) -> meters::LoadSummary {
        self.meters.load_hist.summary()
    }

    /// Oublie la charge mesurée jusqu'ici (callbacks à froid du démarrage).
    pub fn clear_load_history(&self) {
        self.meters.load_hist.clear();
    }

    pub fn xruns(&self) -> u64 {
        self.stream.stats().xruns()
    }

    /// **Le son de secours joue** : la chaîne est trop lourde pour la machine, la basse passe en
    /// direct jusqu'à ce qu'une autre chaîne soit installée.
    pub fn rescued(&self) -> bool {
        self.rescued.load(Ordering::Relaxed)
    }

    /// La carte ne joue pas, débranchée ou bloquée : la session continue sur du silence — changer de chaîne marche
    /// toujours — et le son revient de lui-même quand la carte revient.
    pub fn card_gone(&self) -> bool {
        self.stream.stats().card_gone()
    }

    /// Pourquoi la carte ne joue pas ; `None` quand elle joue.
    pub fn card_loss(&self) -> Option<CardLoss> {
        self.stream.stats().card_loss()
    }

    /// La première perte de la carte depuis le démarrage, même si elle est revenue : ce qui a été
    /// enregistré entre-temps est troué de silence.
    pub fn was_lost(&self) -> Option<CardLoss> {
        self.stream.stats().was_lost()
    }

    pub fn sample_rate(&self) -> u32 {
        self.stream.sample_rate()
    }

    pub fn n_in(&self) -> usize {
        self.stream.n_in()
    }

    pub fn n_out(&self) -> usize {
        self.stream.n_out()
    }

    /// Routage, pour les logs (la carte est décrite par `audio-io` au démarrage).
    pub fn describe(&self) -> &str {
        &self.description
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use audio_io::VecIo;

    fn example(name: &str) -> std::path::PathBuf {
        std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../nam-sys/vendor/NeuralAmpModelerCore/example_models")
            .join(name)
    }

    fn config() -> EngineConfig {
        EngineConfig {
            audio: audio_io::Settings {
                backend: audio_io::Kind::Sim,
                device: Some("2x2".into()),
                ..Default::default()
            },
            routing: Routing::default(),
            max_block: MAX_BLOCK,
            fade_ms: 20.0,
            trails_ms: 0.0,
            quiet: true,
            limiter_meter: Arc::default(),
            input_tap: None,
            metronome: None,
            direct: Default::default(),
        }
    }

    fn spec() -> dsp::chain::AmpSpec {
        dsp::chain::AmpSpec { model: Some(example("wavenet.nam")), master_db: -3.0, ..Default::default() }
    }

    /// En régime établi, le chemin Engine (routeur + SwapChain) sonne exactement comme la chaîne nue.
    #[test]
    fn engine_path_equals_bare_chain() {
        let cfg = config();
        let input: Vec<f32> = (0..48000)
            .map(|i| {
                let t = i as f32 / 48000.0;
                0.4 * (-t * 3.0).exp() * (2.0 * std::f32::consts::PI * 55.0 * t).sin()
            })
            .collect();
        let mut bare = spec().build(48000, cfg.max_block).unwrap();
        let (mut cb, _handle, _) = callback(
            &cfg,
            spec().build(48000, cfg.max_block).unwrap(),
            Arc::default(),
            &cut::BassCut::new(),
            &Arc::default(),
        )
        .unwrap();
        for block in input.chunks(64) {
            let mut want = block.to_vec();
            bare.process(&mut want);
            let ins = vec![block.to_vec(), vec![0.0; block.len()]];
            let mut outs = vec![vec![0.0; block.len()]; 2];
            cb.process(&mut VecIo { ins: &ins, outs: &mut outs, frames: block.len() });
            assert_eq!(outs[0], want);
            assert_eq!(outs[1], want);
        }
    }

    #[test]
    #[cfg(debug_assertions)]
    fn callback_does_not_allocate() {
        let mut cfg = config();
        cfg.input_tap = Some(64); // plus petit que le bloc : perte comptée, sans allocation
        let flag = cut::BassCut::new();
        let (mut cb, _handle, tap) = callback(
            &cfg,
            spec().build(48000, cfg.max_block).unwrap(),
            Arc::default(),
            &flag,
            &Arc::default(),
        )
        .unwrap();
        let ins = vec![vec![0.1f32; 256]; 2];
        let mut outs = vec![vec![0.0f32; 256]; 2];
        assert_no_alloc::assert_no_alloc(|| {
            cb.process(&mut VecIo { ins: &ins, outs: &mut outs, frames: 256 });
        });
        // la basse coupée, en rampe puis éteinte : toujours sans allocation
        flag.set(true);
        assert_no_alloc::assert_no_alloc(|| {
            for _ in 0..10 {
                cb.process(&mut VecIo { ins: &ins, outs: &mut outs, frames: 256 });
            }
        });
        assert_eq!(tap.unwrap().lost.load(Ordering::Relaxed), 256 * 11);
    }

    /// Un étage qui occupe le processeur `ms` par bloc : une chaîne trop lourde.
    struct Burn(f32);
    impl dsp::Stage for Burn {
        fn process(&mut self, buf: &mut [f32]) {
            let t = Instant::now();
            while t.elapsed().as_secs_f32() * 1e3 < self.0 {
                std::hint::spin_loop();
            }
            buf.fill(0.5);
        }
        fn reset(&mut self) {}
        fn name(&self) -> &str {
            "lent"
        }
    }

    fn burn() -> dsp::Chain {
        let mut c = dsp::Chain::new();
        c.push(Burn(2.0)); // pour une période de 1,33 ms
        c
    }

    /// **Un son trop lourd passe en basse directe**, avec le volume et le limiteur de la session et
    /// sans rien allouer ; la basse coupée le reste ; un son léger rejoue, et le même son
    /// redemandé retente puis retombe.
    #[test]
    fn a_chain_too_heavy_gives_way_to_the_direct_bass() {
        let mut cfg = config();
        cfg.direct = dsp::block::ChainSpec {
            volume: dsp::chain::Volume::Db(-6.0),
            limiter: Some(Default::default()),
            ..Default::default()
        };
        let (flag, rescued) = (cut::BassCut::new(), Arc::new(AtomicBool::new(false)));
        let (mut cb, mut h, _) = callback(&cfg, burn(), Arc::default(), &flag, &rescued).unwrap();
        let on = || rescued.load(Ordering::Relaxed);
        let ins = vec![vec![0.2f32; 64]; 2];
        let mut outs = vec![vec![0.0f32; 64]; 2];
        let mut run = |cb: &mut Callback, blocks: usize| {
            let mut go = || {
                for _ in 0..blocks {
                    cb.process(&mut VecIo { ins: &ins, outs: &mut outs, frames: 64 });
                }
            };
            #[cfg(debug_assertions)]
            assert_no_alloc::assert_no_alloc(&mut go);
            #[cfg(not(debug_assertions))]
            go();
            outs[0][63]
        };
        let direct = 0.2 * dsp::db_to_gain(-6.0);

        // loin du seuil, que les tests de `rescue.rs` vérifient sans horloge : une machine chargée
        // allonge ces périodes
        run(&mut cb, 30);
        assert!(!on(), "pas tout de suite");
        let out = run(&mut cb, 400);
        assert!(on() && (out - direct).abs() < 1e-6, "la basse en direct : {out}");
        flag.set(true);
        assert_eq!(run(&mut cb, 40), 0.0, "coupée, elle le reste");
        flag.set(false);
        run(&mut cb, 40);

        let mut light = dsp::Chain::new();
        light.push(dsp::gain::Gain::db(-12.0, "g"));
        assert!(h.send(light).is_ok());
        let out = run(&mut cb, 100);
        assert!(!on() && (out - 0.2 * dsp::db_to_gain(-12.0)).abs() < 1e-6, "le son léger : {out}");

        for _ in 0..2 {
            assert!(h.send(burn()).is_ok());
            run(&mut cb, 30);
            assert!(!on(), "il retente");
            let out = run(&mut cb, 400);
            assert!(on() && (out - direct).abs() < 1e-6, "et retombe : {out}");
        }
    }

    /// Un étage qui tient dans la période, sauf une fois sur vingt.
    struct Uneven(u32);
    impl dsp::Stage for Uneven {
        fn process(&mut self, buf: &mut [f32]) {
            self.0 += 1;
            Burn(if self.0.is_multiple_of(20) { 5.0 } else { 1.0 }).process(buf);
        }
        fn reset(&mut self) {}
        fn name(&self) -> &str {
            "irrégulier"
        }
    }

    /// Les craquements comptés par la carte arrivent jusqu'au son de secours : ici, trop peu de
    /// périodes sont trop longues pour que la charge suffise à le déclencher.
    #[test]
    fn a_session_that_keeps_crackling_gives_way() {
        let mut chain = dsp::Chain::new();
        chain.push(Uneven(0));
        let mut cfg = config();
        cfg.audio.buffer = 64; // 1,33 ms
        let engine = Engine::start(cfg, chain).unwrap();
        let t = Instant::now();
        while !engine.rescued() && t.elapsed().as_secs() < 10 {
            std::thread::sleep(std::time::Duration::from_millis(50));
        }
        assert!(engine.rescued(), "{} craquements, et la chaîne joue encore", engine.xruns());
    }

    /// Le tap rend l'entrée basse brute, bloc par bloc.
    #[test]
    fn input_tap_copies_bass_input() {
        let mut cfg = config();
        cfg.routing.bass_in = 2;
        cfg.input_tap = Some(1000);
        let (mut cb, _h, tap) =
            callback(&cfg, dsp::Chain::new(), Arc::default(), &cut::BassCut::new(), &Arc::default()).unwrap();
        let mut rx = tap.unwrap().rx.unwrap();
        let ins = vec![vec![0.1f32; 64], (0..64).map(|i| i as f32 / 64.0).collect()];
        let mut outs = vec![vec![0.0f32; 64]; 2];
        cb.process(&mut VecIo { ins: &ins, outs: &mut outs, frames: 64 });
        let got: Vec<f32> = std::iter::from_fn(|| rx.pop().ok()).collect();
        assert_eq!(got, ins[1]);
    }

    /// **La basse coupée** (accordeur) : traitée et DI à zéro après la coupure, la réverbe finit
    /// de sonner, le micro continue, et ni la coupure ni le retour ne sautent.
    #[test]
    fn bass_cut_silences_processed_and_di_but_not_the_mic() {
        use std::str::FromStr;
        let mut cfg = config();
        cfg.trails_ms = 500.0;
        cfg.routing = Routing {
            bass_in: 1,
            mic_in: Some(2),
            outputs: vec![
                OutputRoute { channel: 1, source: Source::Processed, click: false },
                OutputRoute { channel: 2, source: Source::Di, click: false },
                OutputRoute { channel: 3, source: Source::Mic, click: false },
            ],
        };
        let reverb = dsp::chain::AmpSpec {
            post: vec![dsp::fx::FxSpec::from_str("reverb:mix=100,decay=2").unwrap()],
            ..Default::default()
        };
        let flag = cut::BassCut::new();
        let (mut cb, _h, _) = callback(
            &cfg,
            reverb.build(48000, cfg.max_block).unwrap(),
            Arc::default(),
            &flag,
            &Arc::default(),
        )
        .unwrap();
        let block = 64;
        let mut outs_all: Vec<Vec<f32>> = vec![Vec::new(); 3];
        let run = |cb: &mut Callback, outs_all: &mut Vec<Vec<f32>>, blocks: usize, offset: usize| {
            for b in 0..blocks {
                let t0 = (offset + b) * block;
                let bass: Vec<f32> = (t0..t0 + block).map(|i| 0.3 * (i as f32 * 0.0144).sin()).collect();
                let mic = vec![0.2f32; block];
                let ins = vec![bass, mic];
                let mut outs = vec![vec![0.0f32; block]; 3];
                cb.process(&mut VecIo { ins: &ins, outs: &mut outs, frames: block });
                for (all, o) in outs_all.iter_mut().zip(&outs) {
                    all.extend_from_slice(o);
                }
            }
        };
        run(&mut cb, &mut outs_all, 150, 0); // 200 ms de jeu
        flag.set(true);
        run(&mut cb, &mut outs_all, 750, 150); // 1 s coupée
        let cut_at = 150 * block;
        let ms = |n: usize| n * 48;
        let (processed, di, mic) = (&outs_all[0], &outs_all[1], &outs_all[2]);
        // la DI s'éteint en 20 ms
        assert!(di[cut_at + ms(21)..].iter().all(|x| *x == 0.0), "DI coupée");
        // la réverbe finit de sonner : la sortie traitée vit encore 100 ms après la coupure
        let rms = |s: &[f32]| (s.iter().map(|x| x * x).sum::<f32>() / s.len() as f32).sqrt();
        assert!(rms(&processed[cut_at + ms(100)..cut_at + ms(150)]) > 1e-3, "la queue sonne");
        // puis le silence, une fois la queue jouée (20 ms + 500 ms + 20 ms)
        assert!(processed[cut_at + ms(545)..].iter().all(|x| *x == 0.0), "sortie traitée coupée");
        // le micro n'est jamais touché
        assert!(mic.iter().all(|x| *x == 0.2), "le micro continue");
        // aucun saut d'échantillon : à 0,3 × sin(0,0144 n), l'écart entre deux échantillons voisins
        // ne dépasse jamais 0,0044 ; une coupure sèche en ferait jusqu'à 0,3
        let jump = |s: &[f32]| s.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        assert!(jump(di) < 0.005, "DI : saut de {}", jump(di));
        // le retour
        flag.set(false);
        for o in outs_all.iter_mut() {
            o.clear();
        }
        run(&mut cb, &mut outs_all, 150, 900);
        let di = &outs_all[1];
        assert!(jump(di) < 0.005, "retour DI : saut de {}", jump(di));
        assert!(di[ms(21)..].iter().any(|x| x.abs() > 0.29), "la DI est rendue");
        assert!(rms(&outs_all[0][ms(60)..]) > 1e-3, "la basse traitée est rendue");
    }

    /// Un changement de chaîne pendant la coupure : la nouvelle chaîne entre muette.
    #[test]
    fn a_chain_swapped_while_cut_stays_silent() {
        let cfg = config();
        let flag = cut::BassCut::new();
        let (mut cb, mut h, _) =
            callback(&cfg, dsp::Chain::new(), Arc::default(), &flag, &Arc::default()).unwrap();
        flag.set(true);
        let ins = vec![vec![0.3f32; 64]; 2];
        for i in 0..100 {
            if i == 20 {
                let mut c = dsp::Chain::new();
                c.push(dsp::gain::Gain::db(6.0, "g"));
                assert!(h.send(c).is_ok());
            }
            let mut outs = vec![vec![0.0f32; 64]; 2];
            cb.process(&mut VecIo { ins: &ins, outs: &mut outs, frames: 64 });
            // la rampe d'entrée dure 20 ms, soit 15 blocs de 64
            if i > 15 {
                assert!(outs[0].iter().all(|x| *x == 0.0), "bloc {i} : la nouvelle chaîne entre muette");
            }
        }
    }

    /// Carte simulée : démarrage, deux chaînes successives, vumètres non nuls, arrêt.
    ///
    /// **Les xruns ne sont pas exigés nuls dans l'absolu** : la carte simulée en compte un dès que
    /// son thread a une période de retard, ce qui mesure la machine — un runner partagé décroche —
    /// et non le code. Le 0 xrun strict reste vérifié sur le matériel
    /// (`scripts/test-backends.sh`), où il a un sens.
    ///
    /// Le test prend donc une **référence** sans rien échanger, et trois règles le tiennent :
    /// 1. la référence dure **exactement aussi longtemps** que la phase d'échange, sinon une
    ///    machine qui lâche une période par seconde montre 0 au repos et 1 pendant les échanges,
    ///    et le test l'impute au code ;
    /// 2. référence propre, **un** décrochage est toléré : `send_chain` préchauffe la chaîne
    ///    (0,25 s de bruit puis 0,5 s de silence, `rt::prewarm`), donc la phase d'échange charge
    ///    vraiment le processeur et pousse un flux limite au-delà du bord. Un vrai défaut, lui,
    ///    décroche à **chaque** échange, donc au moins deux fois ici ;
    /// 3. référence sale, le test **le dit et ne conclut pas**. La phase d'échange travaille
    ///    strictement plus, donc sous charge elle décroche proportionnellement plus, et aucun seuil
    ///    ne distingue alors « échanger coûte du processeur » de « échanger a un défaut ».
    #[test]
    fn sim_session_swaps_chains() {
        /// Ce qu'une étape d'échange laisse passer de temps (ms) : la même attente sert à la
        /// référence, pour que les deux fenêtres soient comparables.
        const STEP_MS: u64 = 400;
        let chains: [f32; 2] = [-6.0, -12.0];

        let mut engine = Engine::start(config(), dsp::Chain::new()).unwrap();
        assert_eq!((engine.n_in(), engine.n_out(), engine.sample_rate()), (2, 2, 48000));
        engine.meters();
        // référence : le flux tourne aussi longtemps que **toute** la phase d'échange
        std::thread::sleep(std::time::Duration::from_millis(STEP_MS * chains.len() as u64));
        let idle_xruns = engine.xruns();
        for db in chains {
            let mut c = dsp::Chain::new();
            c.push(dsp::gain::Gain::db(db, "test"));
            let mut c = Some(c);
            while let Some(chain) = c.take() {
                if let Err(back) = engine.send_chain(chain) {
                    c = Some(back);
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
            assert!(engine.idle(), "chaîne prise par le thread audio");
            engine.meters(); // le fondu (puissance constante) peut dépasser : mesure après
            std::thread::sleep(std::time::Duration::from_millis(300));
            let m = engine.meters();
            assert!(m.in_peak > 0.01 && m.out_peak > 0.0, "vumètres : {m:?}");
            let ratio = m.out_peak / m.in_peak;
            assert!((ratio - dsp::db_to_gain(db)).abs() < 1e-3, "gain {db} dB appliqué : {m:?}");
        }
        let swapping = engine.xruns() - idle_xruns;
        if idle_xruns > 0 {
            // la machine décroche déjà sans qu'on échange : rien à conclure
            eprintln!(
                "machine chargée : {idle_xruns} xrun(s) sur une fenêtre de repos de même durée, \
                 {swapping} pendant les échanges — le test ne conclut pas là-dessus"
            );
        } else {
            // un décrochage isolé mesure la machine ; deux, sur deux échanges, mesurent le code
            assert!(
                swapping <= 1,
                "échanger une chaîne fait décrocher le flux : {swapping} xrun(s) pendant {} \
                 échanges, contre 0 sur une fenêtre de repos de même durée",
                chains.len()
            );
            if swapping > 0 {
                eprintln!("1 xrun pendant les échanges, 0 au repos : toléré");
            }
        }
        drop(engine);
    }

    /// **Carte arrachée, ou bloquée, en jouant**, deux fois : pendant qu'elle manque, la session prend encore
    /// une chaîne ; revenue, c'est elle qu'on entend, sans rien redemander ; et l'arrêt pendant
    /// l'absence ne se bloque pas.
    #[test]
    fn a_lost_card_comes_back_with_the_same_sound() {
        lost_card_comes_back("arrache", CardLoss::Unplugged);
        lost_card_comes_back("bloque", CardLoss::Blocked);
    }

    fn lost_card_comes_back(trouble: &str, why: CardLoss) {
        let wait = |what: &str, engine: &Engine, gone: bool| {
            let start = Instant::now();
            while engine.card_gone() != gone {
                assert!(start.elapsed().as_secs() < 20, "attendu en vain : {what}");
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
        };
        let mut cfg = config();
        // 750 périodes de 64 échantillons : une seconde de jeu, soit une note de la basse simulée
        cfg.audio.device = Some(format!("2x2,{trouble}=750:1"));
        let mut engine = Engine::start(cfg, dsp::Chain::new()).unwrap();
        wait("la carte perdue", &engine, true);
        let mut c = dsp::Chain::new();
        c.push(dsp::gain::Gain::db(-6.0, "test"));
        assert!(engine.send_chain(c).is_ok());
        std::thread::sleep(std::time::Duration::from_millis(200));
        assert!(engine.idle(), "la chaîne est prise pendant l'absence");
        assert_eq!(engine.card_loss(), Some(why));
        engine.meters();
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert_eq!(engine.meters().in_peak, 0.0, "rien n'arrive d'une carte absente");

        for round in 0..2 {
            wait("la carte revenue", &engine, false);
            std::thread::sleep(std::time::Duration::from_millis(300));
            let m = engine.meters();
            assert!(m.in_peak > 0.01, "retour {round} : {m:?}");
            let ratio = m.out_peak / m.in_peak;
            assert!((ratio - dsp::db_to_gain(-6.0)).abs() < 1e-3, "retour {round} : le même son, {m:?}");
            wait("la carte perdue de nouveau", &engine, true);
        }
        let start = Instant::now();
        drop(engine);
        assert!(start.elapsed().as_millis() < 500, "l'arrêt attend la carte");
    }

    #[test]
    fn rejects_routing_beyond_card() {
        let mut cfg = config();
        cfg.routing.bass_in = 3;
        let err = Engine::start(cfg, dsp::Chain::new()).err().expect("refusé").to_string();
        assert!(err.contains("entrée 3 inexistante"), "{err}");
    }
}
