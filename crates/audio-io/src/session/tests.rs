//! La boucle audio devant une carte qui flanche : un scénario par période, sans matériel. La carte
//! rejoue ce que rend ALSA (`ENODEV`, `EPIPE`, `EIO`), en lecture comme en écriture.

use std::sync::atomic::AtomicU32;
use std::sync::Mutex;

use super::*;
use crate::error::Error;

const SHAPE: Shape = Shape { rate: 48000, period: 48, buffer: 144, n_in: 1, n_out: 1 };
/// Large devant la réouverture : une machine chargée n'échoue pas, un blocage si.
const LONG: Duration = Duration::from_secs(10);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Trouble {
    Read(i32),
    Write(i32),
    /// Un xrun en lecture, dont le redémarrage découvre que la carte est partie.
    XrunThenGone,
    /// Chaque lecture, ou chaque écriture, échoue : redémarrer les flux n'y change rien.
    ReadStuck(i32),
    WriteStuck(i32),
    /// Autant de lectures d'affilée échouent, puis la carte repart.
    ReadBurst(i32, u32),
}

/// Ce que les cartes successives ont vécu.
#[derive(Default)]
struct Log {
    /// Ouvertes et pas encore fermées.
    open: AtomicU32,
    /// Essais de réouverture, réussis ou non.
    tries: Mutex<Vec<Instant>>,
    starts: AtomicU32,
    written: AtomicU32,
}

struct FakeCard {
    log: Arc<Log>,
    /// La panne, et au bout de combien de périodes.
    trouble: Option<(u32, Trouble)>,
    gone: bool,
}

impl FakeCard {
    fn new(log: &Arc<Log>, trouble: Option<(u32, Trouble)>) -> Self {
        assert_eq!(log.open.fetch_add(1, Ordering::SeqCst), 0, "l'ancienne carte se ferme d'abord");
        Self { log: log.clone(), trouble, gone: false }
    }

    fn fail(&mut self, errno: i32) -> alsa::Result<()> {
        self.gone = errno == libc::ENODEV;
        self.trouble = None;
        Err(alsa::Error::new("carte d'essai", errno))
    }

    fn check(&self) -> alsa::Result<()> {
        // un descripteur mort le reste
        if self.gone {
            Err(alsa::Error::new("carte d'essai", libc::ENODEV))
        } else {
            Ok(())
        }
    }
}

impl Drop for FakeCard {
    fn drop(&mut self) {
        self.log.open.fetch_sub(1, Ordering::SeqCst);
    }
}

impl Card for FakeCard {
    fn start(&mut self) -> alsa::Result<()> {
        self.log.starts.fetch_add(1, Ordering::SeqCst);
        self.check()
    }

    fn read(&mut self, ins: &mut [Vec<f32>]) -> alsa::Result<()> {
        self.check()?;
        std::thread::sleep(Duration::from_millis(1));
        match &mut self.trouble {
            Some((0, Trouble::Read(errno))) => {
                let errno = *errno;
                return self.fail(errno);
            }
            Some((0, Trouble::XrunThenGone)) => {
                let xrun = self.fail(libc::EPIPE);
                self.gone = true;
                return xrun;
            }
            Some((0, Trouble::ReadStuck(errno))) => return Err(alsa::Error::new("carte d'essai", *errno)),
            Some((0, Trouble::ReadBurst(errno, left))) => {
                let errno = *errno;
                *left -= 1;
                if *left == 0 {
                    self.trouble = None;
                }
                return Err(alsa::Error::new("carte d'essai", errno));
            }
            Some((0, Trouble::Write(_) | Trouble::WriteStuck(_))) | None => {}
            Some((left, _)) => *left -= 1,
        }
        ins[0].fill(1.0);
        Ok(())
    }

    fn write(&mut self, _outs: &[Vec<f32>]) -> alsa::Result<()> {
        self.check()?;
        if let Some((0, Trouble::Write(errno))) = self.trouble {
            return self.fail(errno);
        }
        if let Some((0, Trouble::WriteStuck(errno))) = self.trouble {
            return Err(alsa::Error::new("carte d'essai", errno));
        }
        self.log.written.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }
}

/// Une session dont les cartes ont, dans l'ordre, ces pannes ; `refused` réouvertures échouent
/// avant chaque retour. Rend aussi le nombre de périodes silencieuses que le `Processor` a vues.
fn session(troubles: &[(u32, Trouble)], refused: u32) -> (Session, Arc<Log>, Arc<AtomicU32>) {
    let log = Arc::new(Log::default());
    let mut troubles = Vec::from(troubles).into_iter();
    let first = FakeCard::new(&log, troubles.next());
    let (l, mut left) = (log.clone(), refused);
    let reopen = move || {
        l.tries.lock().unwrap().push(Instant::now());
        assert_eq!(l.open.load(Ordering::SeqCst), 0, "la carte morte est fermée avant de rouvrir");
        if left > 0 {
            left -= 1;
            return Err(Error::from(alsa::Error::new("carte absente", libc::ENODEV)));
        }
        left = refused;
        Ok(FakeCard::new(&l, troubles.next()))
    };
    let silent = Arc::new(AtomicU32::new(0));
    let s = silent.clone();
    let processor = move |io: &mut dyn crate::Io| {
        if io.input(0).iter().all(|x| *x == 0.0) {
            s.fetch_add(1, Ordering::SeqCst);
        }
    };
    let session =
        Session::start("essai", first, SHAPE, Arc::default(), || {}, processor, reopen).expect("démarre");
    (session, log, silent)
}

fn until(what: &str, mut done: impl FnMut() -> bool) {
    let start = Instant::now();
    while !done() {
        assert!(start.elapsed() < LONG, "attendu en vain : {what}");
        std::thread::sleep(Duration::from_millis(2));
    }
}

/// Arrête la session ; échoue au lieu de bloquer le banc de tests si l'arrêt ne vient pas.
fn stop(session: Session) -> Duration {
    let start = Instant::now();
    let (tx, rx) = channel();
    std::thread::spawn(move || {
        drop(session);
        let _ = tx.send(());
    });
    rx.recv_timeout(LONG).expect("l'arrêt se bloque");
    start.elapsed()
}

/// Arrachée en lecture, en écriture, ou sous l'apparence d'un xrun : la carte est rouverte et le
/// son repart. Elle n'est pas un craquement.
#[test]
fn an_unplugged_card_is_reopened_and_plays_again() {
    for trouble in [Trouble::Read(libc::ENODEV), Trouble::Write(libc::ENODEV), Trouble::XrunThenGone] {
        let (session, log, silent) = session(&[(5, trouble)], 0);
        until("la carte partie", || session.stats().card_gone());
        let before = log.written.load(Ordering::SeqCst);
        until("le processeur tourne sur du silence", || silent.load(Ordering::SeqCst) > 10);
        until("la carte revenue", || !session.stats().card_gone());
        until("le son repart", || log.written.load(Ordering::SeqCst) > before + 10);
        assert_eq!(
            session.stats().was_lost(),
            Some(CardLoss::Unplugged),
            "{trouble:?} : le départ reste connu"
        );
        assert_eq!(session.stats().xruns(), 0, "{trouble:?}");
        assert_eq!(log.tries.lock().unwrap().len(), 1, "{trouble:?}");
        stop(session);
        assert_eq!(log.open.load(Ordering::SeqCst), 0, "{trouble:?} : la carte est rendue");
    }
}

/// Un xrun ordinaire redémarre les flux de la même carte, sans la rouvrir.
#[test]
fn an_xrun_restarts_the_same_card() {
    for trouble in [Trouble::Read(libc::EPIPE), Trouble::Write(libc::EPIPE)] {
        let (session, log, silent) = session(&[(5, trouble)], 0);
        until("le son repart", || log.written.load(Ordering::SeqCst) > 20);
        assert_eq!(session.stats().xruns(), 1, "{trouble:?}");
        assert_eq!(log.starts.load(Ordering::SeqCst), 2, "{trouble:?}");
        assert_eq!(session.stats().was_lost(), None);
        assert!(!session.stats().card_gone() && log.tries.lock().unwrap().is_empty(), "{trouble:?}");
        assert_eq!(silent.load(Ordering::SeqCst), 0, "{trouble:?}");
        stop(session);
    }
}

/// La réouverture échoue, réessaie sans boucle active, réussit ; et un second arrachement se
/// répare comme le premier.
#[test]
fn reopening_retries_at_a_pace_and_survives_a_second_unplug() {
    let gone = (5, Trouble::Read(libc::ENODEV));
    let (session, log, _) = session(&[gone, gone], 2);
    until("deux retours", || log.tries.lock().unwrap().len() == 6 && !session.stats().card_gone());
    for pair in log.tries.lock().unwrap().windows(2) {
        assert!(pair[1] - pair[0] >= REOPEN_EVERY, "essais trop rapprochés");
    }
    stop(session);
    assert_eq!(log.open.load(Ordering::SeqCst), 0);
}

/// Quitter pendant que la carte manque n'attend ni son retour ni l'essai suivant.
#[test]
fn stopping_while_the_card_is_gone_does_not_wait_for_it() {
    let (session, log, _) = session(&[(5, Trouble::Read(libc::ENODEV))], u32::MAX);
    until("un essai refusé", || !log.tries.lock().unwrap().is_empty());
    let took = stop(session);
    assert!(took < REOPEN_EVERY, "arrêt en {took:?}");
    assert_eq!(log.open.load(Ordering::SeqCst), 0);
}

/// **Un traitement plus lent que la période** pendant que la carte manque : le fil audio, de
/// priorité temps réel sur scène, dort quand même à chaque tour. Le test mesure ce repos, qu'une
/// machine chargée ne peut qu'allonger.
#[test]
fn a_slow_processor_still_lets_the_audio_thread_sleep() {
    let period = Duration::from_secs_f64(SHAPE.period as f64 / SHAPE.rate as f64);
    let log = Arc::new(Log::default());
    let card = FakeCard::new(&log, Some((5, Trouble::Read(libc::ENODEV))));
    let rests = Arc::new(Mutex::new(Vec::new()));
    let (r, mut last) = (rests.clone(), None::<Instant>);
    let processor = move |io: &mut dyn crate::Io| {
        if io.input(0).iter().any(|x| *x != 0.0) {
            return;
        }
        r.lock().unwrap().extend(last.map(|end| end.elapsed()));
        std::thread::sleep(period * 3 / 2);
        last = Some(Instant::now());
    };
    let reopen = || Err::<FakeCard, _>(Error::Msg("carte absente".into()));
    let session = Session::start("essai", card, SHAPE, Arc::default(), || {}, processor, reopen).unwrap();
    until("des tours sans carte", || rests.lock().unwrap().len() > 50);
    stop(session);
    let shortest = *rests.lock().unwrap().iter().min().unwrap();
    assert!(shortest >= period / 4, "repos le plus court : {shortest:?}");
}

/// Quitter pendant un essai de réouverture en cours attend la fin de cet essai, et rend la carte
/// qu'il vient d'ouvrir.
#[test]
fn stopping_during_a_slow_reopening_closes_the_late_card() {
    let log = Arc::new(Log::default());
    let card = FakeCard::new(&log, Some((5, Trouble::Read(libc::ENODEV))));
    let (trying_tx, trying) = channel();
    let l = log.clone();
    let reopen = move || {
        let _ = trying_tx.send(());
        std::thread::sleep(Duration::from_millis(300));
        Ok(FakeCard::new(&l, None))
    };
    let silent = |_: &mut dyn crate::Io| {};
    let session = Session::start("essai", card, SHAPE, Arc::default(), || {}, silent, reopen).unwrap();
    trying.recv_timeout(LONG).expect("un essai");
    stop(session);
    assert_eq!(log.open.load(Ordering::SeqCst), 0);
}

/// **Une carte bloquée**, encore branchée : chaque lecture échoue, ou chaque écriture pour une autre
/// raison qu'un retard. Elle est rouverte, et le son repart.
#[test]
fn a_stuck_card_is_reopened_and_plays_again() {
    for trouble in
        [Trouble::ReadStuck(libc::EIO), Trouble::ReadStuck(libc::EPIPE), Trouble::WriteStuck(libc::EIO)]
    {
        let (session, log, silent) = session(&[(5, trouble)], 0);
        let start = Instant::now();
        until("la carte bloquée", || session.stats().card_gone());
        assert!(start.elapsed() >= BLOCKED_AFTER, "{trouble:?} : trop tôt, {:?}", start.elapsed());
        assert_eq!(session.stats().card_loss(), Some(CardLoss::Blocked), "{trouble:?}");
        let before = log.written.load(Ordering::SeqCst);
        until("le processeur tourne sur du silence", || silent.load(Ordering::SeqCst) > 10);
        until("la carte revenue", || !session.stats().card_gone());
        until("le son repart", || log.written.load(Ordering::SeqCst) > before + 10);
        assert_eq!(
            session.stats().was_lost(),
            Some(CardLoss::Blocked),
            "{trouble:?} : le blocage reste connu"
        );
        assert_eq!(log.tries.lock().unwrap().len(), 1, "{trouble:?}");
        stop(session);
        assert_eq!(log.open.load(Ordering::SeqCst), 0, "{trouble:?} : la carte est rendue");
    }
}

/// **Une courte rafale** : la carte repart d'elle-même, et n'est ni rouverte ni dite perdue.
#[test]
fn a_short_burst_never_reopens_the_card() {
    for errno in [libc::EPIPE, libc::EIO] {
        let (session, log, _) = session(&[(5, Trouble::ReadBurst(errno, STUCK_AFTER + 2))], 0);
        until("le son repart", || log.written.load(Ordering::SeqCst) > 20);
        assert_eq!(session.stats().was_lost(), None);
        assert_eq!(session.stats().xruns(), u64::from(STUCK_AFTER + 2));
        assert!(log.tries.lock().unwrap().is_empty());
        stop(session);
    }
}

/// **Un traitement trop lent** : chaque période est lue, et chaque écriture arrive trop tard. La
/// carte n'y est pour rien : elle n'est pas rouverte même si cela dure, et les reprises ne s'espacent
/// pas, sinon le son trop lourd mettrait des minutes à finir.
#[test]
fn a_processor_too_slow_never_reopens_the_card() {
    let (session, log, _) = session(&[(5, Trouble::WriteStuck(libc::EPIPE))], 0);
    let start = Instant::now();
    until("deux fois le délai de blocage", || start.elapsed() > BLOCKED_AFTER * 2);
    assert_eq!(session.stats().was_lost(), None);
    assert!(log.tries.lock().unwrap().is_empty());
    // avec une pause à chaque reprise, il y en aurait dix par seconde
    let paused = u64::from(STUCK_AFTER) + (start.elapsed().as_millis() / STUCK_PAUSE.as_millis()) as u64;
    let xruns = session.stats().xruns();
    assert!(xruns > paused * 3, "{xruns} reprises : le son avance au ralenti");
    stop(session);
}

/// Rouverte et encore bloquée : elle est réessayée au même rythme, sans boucle active, pendant que
/// le `Processor` tourne ; l'écran ne la dit pas revenue entre-temps. Puis elle joue.
#[test]
fn a_card_still_stuck_after_reopening_is_retried_at_the_same_pace() {
    let stuck = (0, Trouble::ReadStuck(libc::EIO));
    let (session, log, silent) = session(&[(5, Trouble::ReadStuck(libc::EIO)), stuck, stuck], 0);
    until("la carte bloquée", || session.stats().card_gone());
    let xruns = session.stats().xruns();
    let (starts, seen) = (log.starts.load(Ordering::SeqCst), silent.load(Ordering::SeqCst));
    until("la troisième réouverture", || {
        let n = log.tries.lock().unwrap().len();
        assert!(n == 3 || session.stats().card_loss() == Some(CardLoss::Blocked));
        n == 3
    });
    for pair in log.tries.lock().unwrap().windows(2) {
        assert!(pair[1] - pair[0] >= BLOCKED_AFTER + REOPEN_EVERY, "essais trop rapprochés");
    }
    // deux cartes à l'essai, chacune redémarrée au plus une fois par pause
    let most = 2 * (2 + (BLOCKED_AFTER.as_millis() / STUCK_PAUSE.as_millis()) as u32);
    let restarts = log.starts.load(Ordering::SeqCst) - starts;
    assert!(restarts <= most, "{restarts} redémarrages");
    assert_eq!(session.stats().xruns(), xruns, "une carte perdue ne craque pas");
    assert!(silent.load(Ordering::SeqCst) > seen + 100, "le processeur tourne pendant les essais");
    until("le son repart", || !session.stats().card_gone());
    stop(session);
    assert_eq!(log.open.load(Ordering::SeqCst), 0);
}

/// Quitter n'attend ni le verdict de blocage, ni la réouverture, ni la fin d'un nouvel essai.
#[test]
fn stopping_while_the_card_is_stuck_does_not_wait() {
    let stuck = (5, Trouble::ReadStuck(libc::EIO));
    let (on_first, log, _) = session(&[stuck], 0);
    until("des reprises sans son", || on_first.stats().xruns() > u64::from(STUCK_AFTER));
    assert!(!on_first.stats().card_gone());
    let took = stop(on_first);
    assert!(took < REOPEN_EVERY, "avant le verdict : {took:?}");
    assert_eq!(log.open.load(Ordering::SeqCst), 0);

    let (waiting, log, _) = session(&[stuck], 0);
    until("la carte bloquée", || waiting.stats().card_gone());
    let took = stop(waiting);
    assert!(took < REOPEN_EVERY, "pendant l'attente : {took:?}");
    assert_eq!(log.open.load(Ordering::SeqCst), 0);

    let (on_trial, log, _) = session(&[stuck, (0, stuck.1)], 0);
    until("la carte à l'essai", || log.tries.lock().unwrap().len() == 1);
    std::thread::sleep(STUCK_PAUSE);
    let took = stop(on_trial);
    assert!(took < REOPEN_EVERY, "pendant l'essai : {took:?}");
    assert_eq!(log.open.load(Ordering::SeqCst), 0);
}

/// Débrancher une carte bloquée : la réouverture ne la trouve plus, et la raison change.
#[test]
fn a_stuck_card_then_unplugged_is_said_unplugged() {
    let (session, _, _) = session(&[(5, Trouble::ReadStuck(libc::EIO))], 1);
    until("la carte bloquée", || session.stats().card_loss() == Some(CardLoss::Blocked));
    until("la carte partie", || session.stats().card_loss() == Some(CardLoss::Unplugged));
    until("le son repart", || !session.stats().card_gone());
    assert_eq!(session.stats().was_lost(), Some(CardLoss::Blocked), "la première raison");
    stop(session);
}
