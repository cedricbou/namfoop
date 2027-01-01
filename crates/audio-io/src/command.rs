//! Lancer une commande du système **sans jamais l'attendre indéfiniment** : un `pactl` dont le
//! serveur ne répond pas ne doit retenir ni le démarrage, ni une réouverture, ni l'arrêt.

use std::io::{Error, ErrorKind, Read, Result};
use std::os::fd::AsRawFd;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};

/// Lance la commande et rend si elle a réussi, avec ce qu'elle a écrit sur sa sortie standard (sa
/// sortie d'erreur est jetée). Passé `limit`, elle est tuée et récupérée : `ErrorKind::TimedOut`.
pub(crate) fn run(program: &str, args: &[&str], limit: Duration) -> Result<(bool, Vec<u8>)> {
    let deadline = Instant::now() + limit;
    let mut child = Command::new(program)
        .args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let result = finish(&mut child, deadline);
    if result.is_err() {
        let _ = child.kill();
        let _ = child.wait();
    }
    result
}

/// Vide la sortie jusqu'à sa fermeture, puis attend la fin : dans l'autre ordre, un tuyau plein
/// bloquerait la commande.
fn finish(child: &mut Child, deadline: Instant) -> Result<(bool, Vec<u8>)> {
    let mut out = Vec::new();
    let mut pipe = child.stdout.take().expect("sortie redirigée");
    let mut buf = [0u8; 4096];
    loop {
        let left = deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err(ErrorKind::TimedOut.into());
        }
        let mut fd = libc::pollfd { fd: pipe.as_raw_fd(), events: libc::POLLIN, revents: 0 };
        // SAFETY : un seul descripteur, ouvert pendant tout l'appel
        match unsafe { libc::poll(&mut fd, 1, left.as_millis() as i32 + 1) } {
            0 => continue,
            n if n < 0 => {
                let e = Error::last_os_error();
                if e.kind() != ErrorKind::Interrupted {
                    return Err(e);
                }
            }
            _ => match pipe.read(&mut buf)? {
                0 => break,
                n => out.extend_from_slice(&buf[..n]),
            },
        }
    }
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok((status.success(), out));
        }
        if Instant::now() >= deadline {
            return Err(ErrorKind::TimedOut.into());
        }
        std::thread::sleep(Duration::from_millis(5));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Large devant ce que met une commande qui répond, même sur une machine chargée.
    const LONG: Duration = Duration::from_secs(20);

    fn sh(script: &str, limit: Duration) -> Result<(bool, Vec<u8>)> {
        run("sh", &["-c", script], limit)
    }

    #[test]
    fn a_command_gives_its_result_and_its_whole_output() {
        assert_eq!(sh("echo bonjour", LONG).unwrap(), (true, b"bonjour\n".to_vec()));
        assert!(!sh("exit 3", LONG).unwrap().0);
        // bien plus qu'un tuyau n'en contient
        assert_eq!(sh("head -c 1000000 /dev/zero", LONG).unwrap().1.len(), 1_000_000);
        assert_eq!(run("namfoop-commande-absente", &[], LONG).unwrap_err().kind(), ErrorKind::NotFound);
    }

    /// Une commande qui ne répond pas est tuée au délai, et récupérée : ni processus qui traîne, ni
    /// zombie. Qu'elle garde sa sortie ouverte ou qu'elle l'ait fermée.
    #[test]
    fn a_command_that_hangs_is_killed_and_reaped() {
        let file = std::env::temp_dir().join(format!("namfoop-commande-{}", std::process::id()));
        for close in ["", "exec >&-; "] {
            let start = Instant::now();
            let script = format!("echo $$ > '{}'; {close}exec sleep 60", file.display());
            let e = sh(&script, Duration::from_secs(1)).unwrap_err();
            assert_eq!(e.kind(), ErrorKind::TimedOut);
            assert!(start.elapsed() < LONG, "attendu {:?}", start.elapsed());
            let pid = std::fs::read_to_string(&file).unwrap();
            assert!(!std::path::Path::new("/proc").join(pid.trim()).exists(), "{pid} est resté");
        }
        let _ = std::fs::remove_file(&file);
    }
}
