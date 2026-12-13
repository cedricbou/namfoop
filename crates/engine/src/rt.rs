//! Réglages temps réel du processus, appliqués une fois par `Engine::start` et `raw::start` :
//! mémoire verrouillée, avertissement sur le gouverneur CPU, préchauffage des chaînes ; et
//! [`background_thread`], la place d'un thread de fond (construction des chaînes, mesures) à côté
//! du thread audio. Hors temps réel ; jamais d'échec (un avertissement clair à la place).

use std::sync::Once;

static PROCESS: Once = Once::new();

/// Mémoire verrouillée et gouverneur : une seule fois par processus.
pub fn prepare_process(cpu: Option<usize>) {
    PROCESS.call_once(|| {
        if flush_supported() {
            log::info!("dénormalisés : flush-to-zero actif");
        } else {
            log::info!("dénormalisés : flush-to-zero non pris en charge sur cette architecture");
        }
        lock_memory();
        check_governor(cpu);
    });
}

/// Le processeur sait-il ramener les dénormalisés à zéro ?
pub const fn flush_supported() -> bool {
    cfg!(any(target_arch = "x86_64", target_arch = "aarch64"))
}

/// Active le flush-to-zero dans le thread courant (réglage par thread : à appeler dans le thread
/// qui calcule). Quand un son s'éteint (queue d'IR, de delay, filtre après la dernière note), les
/// échantillons passent sous ~1e-38, en format dénormalisé : chaque opération y coûte des dizaines
/// de fois plus, la charge grimpe pendant les silences. FTZ + DAZ (x86_64, MXCSR bits 15 et 6) ou
/// FZ (aarch64, FPCR bit 24) les remplacent par zéro, inaudible. Une instruction : sans allocation,
/// utilisable dans le callback.
#[inline]
pub fn flush_denormals() {
    #[cfg(target_arch = "x86_64")]
    unsafe {
        let mut csr: u32 = 0;
        std::arch::asm!("stmxcsr [{}]", in(reg) &mut csr, options(nostack));
        csr |= 0x8040; // FTZ (bit 15) | DAZ (bit 6)
        std::arch::asm!("ldmxcsr [{}]", in(reg) &csr, options(nostack, readonly));
    }
    #[cfg(target_arch = "aarch64")]
    unsafe {
        let mut fpcr: u64;
        std::arch::asm!("mrs {}, fpcr", out(reg) fpcr);
        fpcr |= 1 << 24; // FZ
        std::arch::asm!("msr fpcr, {}", in(reg) fpcr);
    }
}

/// `mlockall` seulement si la limite `RLIMIT_MEMLOCK` est illimitée : avec une limite finie,
/// `MCL_FUTURE` ferait échouer des allocations plus tard (au changement de chaîne).
pub fn should_lock(limit: libc::rlim_t) -> bool {
    limit == libc::RLIM_INFINITY
}

fn lock_memory() {
    let mut lim = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
    if unsafe { libc::getrlimit(libc::RLIMIT_MEMLOCK, &mut lim) } != 0 {
        return;
    }
    if !should_lock(lim.rlim_cur) {
        log::warn!(
            "mémoire non verrouillée (limite memlock {} Kio) : un défaut de page peut faire un pic ; \
             autoriser « memlock unlimited » (voir le guide, « Temps réel »)",
            lim.rlim_cur / 1024
        );
        return;
    }
    if unsafe { libc::mlockall(libc::MCL_CURRENT | libc::MCL_FUTURE) } == 0 {
        log::info!("mémoire verrouillée (mlockall)");
    } else {
        log::warn!("mlockall refusé : {}", std::io::Error::last_os_error());
    }
}

/// Gouverneurs qui laissent la fréquence descendre entre deux buffers.
pub fn slow_governor(g: &str) -> bool {
    g.trim() != "performance"
}

fn check_governor(cpu: Option<usize>) {
    let path = |c: usize| format!("/sys/devices/system/cpu/cpu{c}/cpufreq/scaling_governor");
    let cpus: Vec<usize> = match cpu {
        Some(c) => vec![c],
        None => (0..std::thread::available_parallelism().map_or(1, |n| n.get())).collect(),
    };
    let slow: Vec<String> = cpus
        .iter()
        .filter_map(|c| std::fs::read_to_string(path(*c)).ok())
        .filter(|g| slow_governor(g))
        .map(|g| g.trim().to_string())
        .collect();
    if let Some(g) = slow.first() {
        log::warn!(
            "gouverneur CPU « {g} » : la fréquence baisse entre deux buffers, d'où des pics de charge ; \
             pour jouer : sudo cpupower frequency-set -g performance"
        );
    }
}

/// Le `nice` d'un thread de fond. Assez haut pour que l'écran, les interruptions USB différées
/// (`ksoftirqd`, ordonnancement ordinaire) et le reste du système passent devant lui ; pas au
/// plafond, ni `SCHED_IDLE` : un programme gourmand à côté l'affamerait, et un son demandé
/// n'arriverait jamais.
pub const BACKGROUND_NICE: i32 = 10;

/// Ce que [`background_thread`] a obtenu, pour le journal ou la trace.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Background {
    /// Cœurs permis au thread (`None` : pas d'épinglage, il va où le système le met).
    pub cpus: Option<Vec<usize>>,
    /// Le `nice` posé (`None` : refusé).
    pub nice: Option<i32>,
}

impl std::fmt::Display for Background {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.cpus {
            Some(c) => {
                let list: Vec<String> = c.iter().map(usize::to_string).collect();
                write!(f, "cœurs={}", list.join(","))?
            }
            None => write!(f, "cœurs=tous")?,
        }
        match self.nice {
            Some(n) => write!(f, " nice={n}"),
            None => write!(f, " nice=refusé"),
        }
    }
}

/// Place le thread **appelant**, un thread de fond (construction et préchargement des chaînes,
/// mesures), là où il gêne le moins le thread audio :
///
/// - **priorité basse** ([`BACKGROUND_NICE`]) ;
/// - avec un cœur audio (`--cpu`), **hors de ce cœur et de ses jumeaux hyperthread** : deux fils
///   d'un même cœur physique se partagent ses unités de calcul, et l'ordonnanceur n'en sait rien.
///   Mesuré sur un Core i3 à 1,7 GHz (2 cœurs, 4 fils) : la construction sur le jumeau du cœur
///   audio porte sa charge de 25 % à 38-40 %, à travail égal. Sans jumeau (Pi 5), seul le cœur
///   audio est écarté ; s'il ne reste aucun cœur, le thread n'est pas épinglé.
///
/// À appeler au début du thread, une fois. Ne touche jamais au thread audio.
pub fn background_thread(audio_cpu: Option<usize>) -> Background {
    let tid = unsafe { libc::gettid() };
    // `setpriority` sur un tid ne vaut que pour ce thread (Linux) ; monter son nice est toujours
    // permis
    let nice = (unsafe { libc::setpriority(libc::PRIO_PROCESS, tid as libc::id_t, BACKGROUND_NICE) } == 0)
        .then_some(BACKGROUND_NICE);
    let cpus = audio_cpu.and_then(|audio| {
        let siblings = std::fs::read_to_string(format!(
            "/sys/devices/system/cpu/cpu{audio}/topology/thread_siblings_list"
        ))
        .ok()
        .and_then(|s| parse_cpu_list(&s))
        .unwrap_or_else(|| vec![audio]);
        let cpus = background_cpus(&allowed_cpus()?, &siblings, audio)?;
        pin_to(&cpus).then_some(cpus)
    });
    let got = Background { cpus, nice };
    log::info!("thread de fond : {got}");
    got
}

/// Les cœurs d'un thread de fond : ceux qu'on lui permet déjà (`taskset`, `isolcpus`, cgroups),
/// moins le cœur audio et ses jumeaux. `None` s'il n'en reste aucun.
pub fn background_cpus(allowed: &[usize], siblings: &[usize], audio: usize) -> Option<Vec<usize>> {
    let out: Vec<usize> =
        allowed.iter().copied().filter(|c| *c != audio && !siblings.contains(c)).collect();
    (!out.is_empty()).then_some(out)
}

/// Lit une liste de cœurs au format du noyau (`0-1`, `2,3`, `0-3,8`). `None` si elle est illisible.
pub fn parse_cpu_list(s: &str) -> Option<Vec<usize>> {
    let mut out = Vec::new();
    for part in s.trim().split(',').filter(|p| !p.is_empty()) {
        match part.split_once('-') {
            Some((a, b)) => {
                let (a, b): (usize, usize) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
                if b < a {
                    return None;
                }
                out.extend(a..=b);
            }
            None => out.push(part.trim().parse().ok()?),
        }
    }
    (!out.is_empty()).then_some(out)
}

/// Les cœurs que le thread appelant a le droit d'utiliser.
fn allowed_cpus() -> Option<Vec<usize>> {
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        if libc::sched_getaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &mut set) != 0 {
            return None;
        }
        let n = libc::CPU_SETSIZE as usize;
        Some((0..n).filter(|c| libc::CPU_ISSET(*c, &set)).collect())
    }
}

/// Épingle le thread appelant sur ces cœurs.
fn pin_to(cpus: &[usize]) -> bool {
    unsafe {
        let mut set: libc::cpu_set_t = std::mem::zeroed();
        for c in cpus {
            libc::CPU_SET(*c, &mut set);
        }
        libc::sched_setaffinity(0, std::mem::size_of::<libc::cpu_set_t>(), &set) == 0
    }
}

/// Fait jouer la chaîne hors temps réel au bloc réel avant sa mise en route : le premier passage
/// (pages, caches, allocations internes du C++ NAM) ne tombe pas sur le thread audio. Bruit
/// à -30 dBFS puis silence assez long pour que l'IR (≤ 200 ms) et le limiteur se vident.
pub fn prewarm(chain: &mut dsp::Chain, block: usize, sample_rate: u32) {
    if chain.is_empty() {
        return;
    }
    let block = block.max(1);
    let (noise, silence) = (sample_rate as usize / 4, sample_rate as usize / 2);
    let mut seed: u32 = 0x1234_5678;
    let mut buf = vec![0.0f32; block];
    let mut done = 0;
    while done < noise + silence {
        for x in buf.iter_mut() {
            *x = if done < noise {
                seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                ((seed >> 8) as f32 / (1u32 << 24) as f32 - 0.5) * 0.06
            } else {
                0.0
            };
        }
        chain.process(&mut buf);
        done += block;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dans un thread neuf : un dénormalisé existe avant, plus après.
    #[test]
    fn flush_to_zero_in_a_fresh_thread() {
        if !flush_supported() {
            return;
        }
        let (before, after) = std::thread::spawn(|| {
            let x = || std::hint::black_box(f32::MIN_POSITIVE) * std::hint::black_box(0.5);
            let before = x();
            flush_denormals();
            (before, x())
        })
        .join()
        .unwrap();
        assert!(before != 0.0 && before.is_subnormal(), "avant : {before:e}");
        assert_eq!(after, 0.0, "après");
    }

    #[test]
    fn decisions() {
        assert!(should_lock(libc::RLIM_INFINITY));
        assert!(!should_lock(8 * 1024 * 1024));
        assert!(
            slow_governor("powersave\n") && slow_governor("schedutil") && !slow_governor("performance\n")
        );
    }

    /// Les listes de cœurs du noyau, et ce qui ne s'y lit pas.
    #[test]
    fn cpu_lists() {
        assert_eq!(parse_cpu_list("2-3\n"), Some(vec![2, 3]));
        assert_eq!(parse_cpu_list("0,2"), Some(vec![0, 2]));
        assert_eq!(parse_cpu_list("0-1,4,6-7"), Some(vec![0, 1, 4, 6, 7]));
        assert_eq!(parse_cpu_list("3"), Some(vec![3]));
        assert_eq!(parse_cpu_list(""), None);
        assert_eq!(parse_cpu_list("3-1"), None);
        assert_eq!(parse_cpu_list("a"), None);
    }

    /// Le thread de fond quitte le cœur audio **et son jumeau** ; sans jumeau, le seul cœur
    /// audio ; et il n'est pas épinglé du tout s'il ne lui reste rien.
    #[test]
    fn background_avoids_the_audio_core_and_its_twin() {
        // Core i3, 2 cœurs / 4 fils, jumeaux 0-1 et 2-3, audio sur le 3
        assert_eq!(background_cpus(&[0, 1, 2, 3], &[2, 3], 3), Some(vec![0, 1]));
        // Pi 5 : 4 cœurs sans hyperthreading
        assert_eq!(background_cpus(&[0, 1, 2, 3], &[3], 3), Some(vec![0, 1, 2]));
        // `taskset` ou `isolcpus` ont déjà retiré des cœurs : on part de ce qui est permis
        assert_eq!(background_cpus(&[0, 1, 2], &[3], 3), Some(vec![0, 1, 2]));
        // un seul cœur physique : rien à écarter sans tout écarter
        assert_eq!(background_cpus(&[0, 1], &[0, 1], 1), None);
        assert_eq!(background_cpus(&[0], &[0], 0), None);
    }

    /// Dans un thread neuf : le nice est posé, le thread évite le cœur audio et ses jumeaux, et
    /// les autres threads du processus n'en sont pas touchés.
    #[test]
    fn background_thread_moves_only_itself() {
        let n = std::thread::available_parallelism().map_or(1, |n| n.get());
        let before = allowed_cpus();
        let got = std::thread::spawn(move || {
            let got = background_thread(Some(n - 1));
            (got, allowed_cpus())
        })
        .join()
        .unwrap();
        let (got, inside) = got;
        assert_eq!(got.nice, Some(BACKGROUND_NICE), "monter son nice est toujours permis");
        if let Some(c) = &got.cpus {
            assert!(!c.contains(&(n - 1)), "le cœur audio est écarté : {got}");
            assert_eq!(inside.as_ref(), Some(c), "et le thread y est bien");
        }
        assert_eq!(allowed_cpus(), before, "le thread appelant n'a pas bougé");
        // sans cœur audio, pas d'épinglage
        let free = std::thread::spawn(|| background_thread(None)).join().unwrap();
        assert_eq!(free.cpus, None);
    }

    /// Après le préchauffage, la chaîne sonne comme une chaîne neuve (à la queue près).
    #[test]
    fn prewarmed_chain_sounds_like_a_fresh_one() {
        let model = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../nam-sys/vendor/NeuralAmpModelerCore/example_models/wavenet.nam");
        let spec = dsp::chain::AmpSpec { model: Some(model), ..Default::default() };
        let mut fresh = spec.build(48000, crate::MAX_BLOCK).unwrap();
        let mut warm = spec.build(48000, crate::MAX_BLOCK).unwrap();
        prewarm(&mut warm, 48, 48000);
        let signal: Vec<f32> = (0..48000)
            .map(|i| 0.3 * (2.0 * std::f32::consts::PI * 55.0 * i as f32 / 48000.0).sin())
            .collect();
        let (mut a, mut b) = (signal.clone(), signal);
        for (x, y) in a.chunks_mut(48).zip(b.chunks_mut(48)) {
            fresh.process(x);
            warm.process(y);
        }
        let err = a.iter().zip(&b).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
        let peak = a.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(err < 1e-3 * peak, "écart {err} pour une crête {peak}");
    }
}
