//! **La boucle audio**, commune à la carte ALSA et à la carte simulée : lire une période, appeler
//! le [`Processor`], écrire une période, et se remettre de ce qui arrive à la carte.
//!
//! Trois pannes, deux réponses :
//! - un **xrun** : la carte est là, on redémarre ses flux ([`Card::start`]) sans la rouvrir ;
//! - une carte **débranchée** ([`is_gone`]) : son descripteur est mort pour de bon, même si la même
//!   carte revient sous le même nom. Il faut la rouvrir, ce qui prend des appels système longs : un
//!   fil ordinaire s'en charge ([`reopen_loop`]), jamais le fil audio ;
//! - une carte **bloquée** : encore branchée, elle échoue à chaque reprise. Au bout de
//!   [`BLOCKED_AFTER`] sans période jouée, elle est rouverte par le même chemin.
//!
//! Une machine **trop lente** n'est pas une carte bloquée : la période est lue, et son écriture
//! arrive trop tard (`EPIPE`). Rouvrir la carte n'y changerait rien ([`Stall`]).
//!
//! **Limite** : une lecture, une écriture ou une fermeture bloquée dans le noyau ne s'interrompt pas
//! de l'extérieur. Le blocage ne se constate, et l'arrêt n'aboutit, qu'une fois l'appel revenu.
//!
//! En attendant la carte, le fil audio **continue d'appeler le `Processor`** au rythme de la
//! période, sur du silence et vers nulle part : changer de son, précharger la banque ou tenir le
//! tempo passent par lui, et rien de tout cela ne doit se bloquer parce qu'un câble est parti.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::error::{Context, Result};
use crate::{CardLoss, Processor, Stats, VecIo};

/// Attente avant chaque essai de réouverture d'une carte débranchée ou bloquée.
pub(crate) const REOPEN_EVERY: Duration = Duration::from_millis(500);
/// Reprises d'affilée sans aucune période lue au-delà desquelles on le logue et on espace les
/// essais, au lieu de boucler en silence des centaines de fois par seconde. Une période lue puis
/// rendue trop tard n'en est pas une.
const STUCK_AFTER: u32 = 8;
/// Attente entre deux reprises au-delà de [`STUCK_AFTER`].
const STUCK_PAUSE: Duration = Duration::from_millis(100);
/// Temps sans aucune période jouée, depuis la première erreur, au bout duquel une carte encore
/// branchée est dite bloquée.
pub(crate) const BLOCKED_AFTER: Duration = Duration::from_secs(1);

/// Une carte ouverte. Une erreur [`is_gone`] dit qu'elle a été débranchée, toute autre un xrun, ou
/// un blocage si elle dure.
pub(crate) trait Card: Send + 'static {
    /// Démarre les flux, ou les redémarre après un xrun.
    fn start(&mut self) -> alsa::Result<()>;
    /// Lit une période complète. Une erreur la perd en entier.
    fn read(&mut self, ins: &mut [Vec<f32>]) -> alsa::Result<()>;
    /// Écrit une période complète.
    fn write(&mut self, outs: &[Vec<f32>]) -> alsa::Result<()>;
}

/// Ce que le [`Processor`] a vu au démarrage, et qu'une carte rouverte doit retrouver.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Shape {
    pub rate: u32,
    pub period: usize,
    /// Taille totale du buffer de sortie (frames) : avec la période, elle fixe la latence.
    pub buffer: usize,
    pub n_in: usize,
    pub n_out: usize,
}

/// La carte n'est plus là : inutile de redémarrer ses flux.
pub(crate) fn is_gone(e: &alsa::Error) -> bool {
    e.errno() == libc::ENODEV
}

/// Depuis quand la carte ne donne plus signe de vie. L'horloge n'est lue que sur une erreur : une
/// période jouée ne coûte rien de plus.
#[derive(Default)]
struct Stall {
    since: Option<Instant>,
}

impl Stall {
    /// Retient une erreur ; vrai si la carte est bloquée. `alive` : elle avait livré sa période, et
    /// c'est le traitement qui l'a rendue trop tard.
    fn is_blocked(&mut self, alive: bool) -> bool {
        if alive {
            self.since = None;
            return false;
        }
        self.since.get_or_insert_with(Instant::now).elapsed() >= BLOCKED_AFTER
    }
}

/// Les deux fils d'un flux ; l'arrêt se fait au drop, carte branchée ou non. Il interrompt
/// l'attente entre deux essais de réouverture, mais attend la fin d'un essai en cours.
pub(crate) struct Session {
    running: Arc<AtomicBool>,
    stats: Arc<Stats>,
    audio: Option<JoinHandle<()>>,
    reopener: Option<JoinHandle<()>>,
}

impl Session {
    /// Démarre la carte dans un fil nommé `name`, que `setup` règle d'abord (priorité, cœur).
    /// `reopen` rouvre la carte débranchée ou bloquée, hors du fil audio ; ce qu'il possède est
    /// libéré à l'arrêt, une fois la carte fermée.
    pub fn start<C: Card>(
        name: &str,
        card: C,
        shape: Shape,
        stats: Arc<Stats>,
        setup: impl FnOnce() + Send + 'static,
        mut processor: impl Processor,
        reopen: impl FnMut() -> Result<C> + Send + 'static,
    ) -> Result<Self> {
        let (dead_tx, dead_rx) = channel();
        let (back_tx, back_rx) = channel();
        let running = Arc::new(AtomicBool::new(true));
        // créé d'ici, et non par le fil audio, dont il hériterait la priorité temps réel
        let seen = stats.clone();
        let reopener = std::thread::Builder::new()
            .name("namfoop-carte".into())
            .spawn(move || reopen_loop(dead_rx, back_tx, &seen, reopen))?;
        let mut session =
            Self { running: running.clone(), stats: stats.clone(), audio: None, reopener: Some(reopener) };
        let (ready_tx, ready_rx) = channel();
        session.audio = Some(std::thread::Builder::new().name(name.into()).spawn(move || {
            setup();
            let spare = Spare { back: back_rx, dead: dead_tx };
            audio_loop(card, shape, &mut processor, &running, &stats, &spare, ready_tx);
        })?);
        ready_rx.recv().context("thread audio mort au démarrage")??;
        Ok(session)
    }

    pub fn stats(&self) -> &Arc<Stats> {
        &self.stats
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        self.running.store(false, Ordering::Relaxed);
        // le fil audio d'abord : il ferme la carte, et sa fin libère le fil de réouverture
        for t in [self.audio.take(), self.reopener.take()].into_iter().flatten() {
            let _ = t.join();
        }
    }
}

/// Le côté audio de la réouverture : la carte morte part par `dead`, la neuve revient par `back`.
/// L'ordre des champs compte : une carte rouverte trop tard se ferme avant que le fil de
/// réouverture ne se termine.
struct Spare<C> {
    back: Receiver<C>,
    dead: Sender<C>,
}

/// Ferme chaque carte morte reçue, puis la rouvre : un essai toutes les [`REOPEN_EVERY`], jusqu'à
/// ce qu'il réussisse ou que le flux s'arrête, ce qui interrompt l'attente.
fn reopen_loop<C: Card>(
    dead: Receiver<C>,
    back: Sender<C>,
    stats: &Stats,
    mut reopen: impl FnMut() -> Result<C>,
) {
    while let Ok(card) = dead.recv() {
        drop(card);
        let mut said = String::new();
        loop {
            match dead.recv_timeout(REOPEN_EVERY) {
                Err(RecvTimeoutError::Timeout) => {}
                _ => return,
            }
            match reopen() {
                Ok(card) => {
                    if back.send(card).is_err() {
                        return;
                    }
                    break;
                }
                // la même raison ne se redit pas à chaque essai
                Err(e) => {
                    if e.alsa().is_some_and(|a| matches!(a.errno(), libc::ENODEV | libc::ENOENT)) {
                        stats.blocked_card_left();
                    }
                    let why = match std::error::Error::source(&e) {
                        Some(cause) => format!("{e} : {cause}"),
                        None => e.to_string(),
                    };
                    if why != said {
                        log::info!("carte son pas encore rouverte ({why})");
                        said = why;
                    }
                }
            }
        }
    }
}

/// Hors du traitement d'une période, rien n'est joué : les logs et les attentes y sont permis.
fn audio_loop<C: Card>(
    mut card: C,
    shape: Shape,
    processor: &mut impl Processor,
    running: &AtomicBool,
    stats: &Stats,
    spare: &Spare<C>,
    ready: Sender<Result<()>>,
) {
    let n = shape.period;
    let mut ins = vec![vec![0f32; n]; shape.n_in];
    let mut outs = vec![vec![0f32; n]; shape.n_out];
    if let Err(e) = card.start() {
        let _ = ready.send(Err(e.into()));
        return;
    }
    let _ = ready.send(Ok(()));

    // reprises d'affilée sans période jouée
    let mut failed = 0;
    let mut stall = Stall::default();
    while running.load(Ordering::Relaxed) {
        let mut heard = false;
        let played = card.read(&mut ins).and_then(|()| {
            heard = true;
            processor.process(&mut VecIo { ins: &ins, outs: &mut outs, frames: n });
            card.write(&outs)
        });
        let Err(err) = played else {
            if failed >= STUCK_AFTER {
                log::warn!("la carte est repartie après {failed} reprises");
            }
            failed = 0;
            stall = Stall::default();
            welcome_back(stats);
            continue;
        };
        let alive = heard && err.errno() == libc::EPIPE;
        if alive {
            welcome_back(stats);
            // une machine trop lente n'est pas une carte qui ne repart pas : une pause ralentirait
            // encore le son qu'on veut quitter. La lecture suivante attend une période : le fil dort
            failed = 0;
        }
        let blocked = stall.is_blocked(alive);
        let lost = if is_gone(&err) {
            CardLoss::Unplugged
        } else if blocked {
            CardLoss::Blocked
        } else {
            if stats.card_gone() {
                // rouverte et pas encore entendue : entre deux reprises, le `Processor` tourne
                fill_silence(&mut ins);
                let mut silence = VecIo { ins: &ins, outs: &mut outs, frames: n };
                let until = Instant::now() + STUCK_PAUSE;
                let waited = run_on_silence(shape, processor, running, &mut silence, || {
                    (Instant::now() >= until).then_some(())
                });
                if waited.is_none() {
                    return;
                }
            }
            match recover(&mut card, stats, &mut failed, err) {
                Recovery::Present => continue,
                Recovery::Gone => CardLoss::Unplugged,
            }
        };
        if stats.lose(lost) != Some(lost) {
            match lost {
                CardLoss::Unplugged => {
                    log::error!("carte son débranchée : le son reviendra quand elle sera rebranchée")
                }
                CardLoss::Blocked => log::error!(
                    "carte son bloquée ({err}) : aucune période jouée depuis {} ms, on la rouvre",
                    BLOCKED_AFTER.as_millis()
                ),
            }
        }
        fill_silence(&mut ins);
        let silence = VecIo { ins: &ins, outs: &mut outs, frames: n };
        match wait_for_card(card, shape, processor, running, spare, silence) {
            Some(c) => card = c,
            None => return,
        }
        failed = 0;
        stall = Stall::default();
    }
}

/// La carte perdue livre de nouveau ses périodes.
fn welcome_back(stats: &Stats) {
    if stats.card_gone() {
        stats.card_back();
        log::warn!("carte son revenue, le son reprend");
    }
}

fn fill_silence(ins: &mut [Vec<f32>]) {
    for ch in ins {
        ch.fill(0.0);
    }
}

#[derive(PartialEq, Eq)]
enum Recovery {
    /// La carte est encore là : les flux sont repartis, ou on réessaiera au tour suivant.
    Present,
    Gone,
}

/// Reprise après un xrun. Une carte qu'on vient d'arracher se fait parfois passer pour un xrun :
/// c'est alors le redémarrage qui dit qu'elle n'est plus là. Une carte rouverte et pas encore
/// entendue a déjà attendu : ses échecs ne se loguent pas à chaque cycle, et ne sont pas des
/// craquements.
fn recover(card: &mut impl Card, stats: &Stats, failed: &mut u32, err: alsa::Error) -> Recovery {
    *failed += 1;
    let on_trial = stats.card_gone();
    if *failed == STUCK_AFTER && !on_trial {
        log::error!(
            "la carte ne repart pas après un xrun ({err}) : {STUCK_AFTER} reprises sans son, \
             nouvel essai toutes les {} ms",
            STUCK_PAUSE.as_millis()
        );
    }
    if *failed >= STUCK_AFTER && !on_trial {
        std::thread::sleep(STUCK_PAUSE);
    }
    let restarted = card.start();
    if restarted.as_ref().is_err_and(is_gone) {
        return Recovery::Gone;
    }
    if on_trial {
        return Recovery::Present;
    }
    stats.xruns.fetch_add(1, Ordering::Relaxed);
    if let Err(e) = restarted {
        log::error!("récupération xrun impossible : {e} (après {err})");
        std::thread::sleep(Duration::from_millis(100));
    }
    Recovery::Present
}

/// Confie la carte morte ou bloquée au fil de réouverture et fait tourner le `Processor` sur du
/// silence jusqu'à ce qu'une carte rouverte démarre. `None` : le flux s'arrête.
fn wait_for_card<C: Card>(
    dead: C,
    shape: Shape,
    processor: &mut impl Processor,
    running: &AtomicBool,
    spare: &Spare<C>,
    mut silence: VecIo,
) -> Option<C> {
    let _ = spare.dead.send(dead);
    run_on_silence(shape, processor, running, &mut silence, || {
        let mut card = spare.back.try_recv().ok()?;
        match card.start() {
            Ok(()) => Some(card),
            // repartie aussitôt, ou pas encore prête : on la rouvre
            Err(e) => {
                log::debug!("carte rouverte mais pas démarrée : {e}");
                let _ = spare.dead.send(card);
                None
            }
        }
    })
}

/// Fait tourner le `Processor` sur du silence, au rythme de la période, jusqu'à ce que `done` rende
/// quelque chose. `None` : le flux s'arrête.
///
/// Aucune carte ne cadence ce fil, de priorité temps réel : il dort au moins un quart de période
/// par tour, même si le traitement est trop lent. Sans ce repos, il confisquerait son cœur et le
/// noyau le tuerait (`RLIMIT_RTTIME`).
fn run_on_silence<T>(
    shape: Shape,
    processor: &mut impl Processor,
    running: &AtomicBool,
    silence: &mut VecIo,
    mut done: impl FnMut() -> Option<T>,
) -> Option<T> {
    let period = Duration::from_secs_f64(shape.period as f64 / shape.rate as f64);
    let mut next = Instant::now();
    while running.load(Ordering::Relaxed) {
        if let Some(t) = done() {
            return Some(t);
        }
        processor.process(silence);
        next += period;
        let now = Instant::now();
        next = next.max(now + period / 4);
        std::thread::sleep(next - now);
    }
    None
}

#[cfg(test)]
mod tests;
