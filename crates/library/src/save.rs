//! **L'écriture sûre** : le seul endroit du projet qui enregistre ce que l'utilisateur a réglé.
//! Après une coupure de courant, on retrouve l'ancien fichier ou le nouveau, jamais un mélange ; et
//! quand une de ces fonctions rend la main, le fichier est sur le disque — on peut l'annoncer.
//!
//! `model` et `dsp` mettent leurs formats en texte (`to_text`) sans toucher au disque : les écrire
//! passe par ici ([`config`], [`card`], [`preset`], [`blend`]). Rien ne vérifie mécaniquement
//! qu'aucun `std::fs::write` ne sert ailleurs à un fichier de l'utilisateur.
//!
//! **Jamais dans le fil audio** : chaque écriture attend le disque, parfois longtemps sur une carte
//! SD.

use std::io::Write;
use std::path::{Path, PathBuf};

use serde::de::DeserializeOwned;

use crate::error::{Context, Result};

/// Suffixe d'un fichier en cours d'écriture : renommé une fois complet, ignoré sinon. Il ne finit
/// pas en `.toml` : aucune lecture de dossier ne le prend pour un preset ou un profil.
pub const TMP_SUFFIX: &str = ".namfoop-tmp";
/// Suffixe de la copie gardée d'un fichier abîmé qu'un enregistrement remplace.
pub const KEPT_SUFFIX: &str = ".abime";

/// La config de l'ordinateur.
pub fn config(c: &model::Config, path: &Path) -> Result<()> {
    replace::<model::Config>(path, &c.to_text()?)
}

/// Un profil de carte.
pub fn card(p: &model::CardProfile, path: &Path) -> Result<()> {
    replace::<model::CardProfile>(path, &p.to_text()?)
}

/// Un preset.
pub fn preset(p: &dsp::preset::PresetSpec, path: &Path) -> Result<()> {
    replace::<dsp::preset::PresetSpec>(path, &p.to_text()?)
}

/// Un mélange d'IR.
pub fn blend(b: &dsp::blend::BlendSpec, path: &Path) -> Result<()> {
    replace::<dsp::blend::BlendSpec>(path, &b.to_text()?)
}

/// Un enregistrement de calibration.
pub fn recording(path: &Path, samples: &[f32], rate: u32) -> Result<()> {
    let data = dsp::wav::encode_mono(samples, rate)?;
    write(path, &data).with_context(|| format!("écriture de {}", path.display()))
}

/// Un texte neuf (le squelette d'un prompteur).
pub fn text(path: &Path, text: &str) -> Result<()> {
    write(path, text.as_bytes()).with_context(|| format!("écriture de {}", path.display()))
}

/// Copie un fichier, et attend qu'il soit sur le disque.
pub fn copy(from: &Path, to: &Path) -> Result<()> {
    create_parent(to)
        .and_then(|_| copy_atomic(from, to))
        .and_then(|_| sync_dir(to.parent()))
        .with_context(|| format!("copie de {} vers {}", from.display(), to.display()))
}

/// Remplace un TOML de l'utilisateur, en créant son dossier. Si le fichier en place ne se lit pas
/// comme un `T`, son contenu est d'abord gardé à côté (`<nom>.abime`) : ce qui en reste se répare
/// peut-être à la main. Un fichier protégé en écriture est refusé.
pub fn replace<T: DeserializeOwned>(path: &Path, text: &str) -> Result<()> {
    let keep = || -> std::io::Result<()> {
        let old = match std::fs::read(path) {
            Ok(old) => old,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
            Err(e) => return Err(e),
        };
        // le renommage passerait outre la protection du fichier : on la respecte
        std::fs::OpenOptions::new().write(true).open(path)?;
        if old.trim_ascii().is_empty() || model::damage::parse::<T>(&old).is_ok() {
            return Ok(());
        }
        let kept = free_name(path);
        write_atomic(&kept, &old)?;
        log::warn!("{} ne se lisait pas : son contenu est gardé dans {}", path.display(), kept.display());
        Ok(())
    };
    keep()
        .and_then(|_| write(path, text.as_bytes()))
        .with_context(|| format!("écriture de {}", path.display()))
}

/// `<nom>.abime`, puis `<nom>.2.abime`… : une copie gardée n'en remplace jamais une autre.
fn free_name(path: &Path) -> PathBuf {
    let named = |n: u32| match n {
        1 => with_suffix(path, KEPT_SUFFIX),
        _ => with_suffix(path, &format!(".{n}{KEPT_SUFFIX}")),
    };
    (1..).map(named).find(|p| !p.exists()).expect("un nom libre")
}

/// Crée le dossier s'il manque, puis [`write_atomic`].
pub(crate) fn write(path: &Path, data: &[u8]) -> std::io::Result<()> {
    create_parent(path)?;
    write_atomic(path, data)
}

/// Écrit un fichier pour de bon : sous un nom temporaire, vidé sur le disque, puis renommé, et le
/// dossier vidé à son tour. Un fichier interrompu ne remplace jamais l'ancien. Un lien symbolique
/// est suivi, et le fichier garde ses droits.
pub fn write_atomic(path: &Path, data: &[u8]) -> std::io::Result<()> {
    let path = &target(path);
    put(path, |f| f.write_all(data))?;
    sync_dir(path.parent())
}

/// Copie un fichier pour de bon, comme [`write_atomic`]. Le dossier n'est pas vidé : l'appelant
/// le fait une fois pour tous ses fichiers.
pub fn copy_atomic(from: &Path, to: &Path) -> std::io::Result<()> {
    let mut src = std::fs::File::open(from)?;
    put(&target(to), |f| std::io::copy(&mut src, f).map(drop))
}

fn put(path: &Path, fill: impl FnOnce(&mut std::fs::File) -> std::io::Result<()>) -> std::io::Result<()> {
    let tmp = with_suffix(path, TMP_SUFFIX);
    let done = (|| {
        let mut f = std::fs::File::create(&tmp)?;
        if let Ok(old) = std::fs::metadata(path) {
            // au mieux : une clé FAT n'a ni droits ni propriétaire
            use std::os::unix::fs::MetadataExt;
            let _ = std::os::unix::fs::fchown(&f, Some(old.uid()), Some(old.gid()));
            let _ = f.set_permissions(old.permissions());
        }
        fill(&mut f)?;
        f.sync_all()?;
        step("contenu vidé");
        std::fs::rename(&tmp, path)?;
        step("renommé");
        Ok(())
    })();
    if done.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    done
}

/// Le fichier que `path` désigne : un lien symbolique est suivi (une config rangée ailleurs et
/// liée) ; le renommage remplacerait le lien. Un lien cassé désigne le fichier à créer.
fn target(path: &Path) -> PathBuf {
    if !path.is_symlink() {
        return path.to_path_buf();
    }
    std::fs::canonicalize(path).unwrap_or_else(|_| match std::fs::read_link(path) {
        Ok(to) => path.parent().unwrap_or(Path::new("")).join(to),
        Err(_) => path.to_path_buf(),
    })
}

fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut s = path.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

/// Crée le dossier de `path`, et inscrit sur le disque chaque dossier neuf : sans cela, une coupure
/// emporterait le fichier avec son dossier.
fn create_parent(path: &Path) -> std::io::Result<()> {
    let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) else { return Ok(()) };
    let missing: Vec<&Path> =
        dir.ancestors().take_while(|d| !d.as_os_str().is_empty() && !d.exists()).collect();
    std::fs::create_dir_all(dir)?;
    for d in missing {
        sync_dir(d.parent())?;
    }
    Ok(())
}

/// Vide un dossier sur le disque (ses entrées : créations, renommages, suppressions).
pub fn sync_dir(dir: Option<&Path>) -> std::io::Result<()> {
    let Some(d) = dir else { return Ok(()) };
    let d = if d.as_os_str().is_empty() { Path::new(".") } else { d };
    std::fs::File::open(d)?.sync_all()?;
    step("dossier vidé");
    Ok(())
}

/// Une étape faite : les tests en vérifient l'ordre, qui est le contrat de ce module.
fn step(_what: &'static str) {
    #[cfg(test)]
    tests::STEPS.with_borrow_mut(|s| s.push(_what));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::instrument::Instrument;
    use crate::set::SetSpec;
    use dsp::preset::PresetSpec;
    use std::cell::RefCell;
    use std::os::unix::fs::{MetadataExt, PermissionsExt};

    thread_local! {
        pub static STEPS: RefCell<Vec<&'static str>> = const { RefCell::new(Vec::new()) };
    }

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("namfoop-save-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn names(d: &Path) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }

    fn instrument(name: &str) -> Instrument {
        crate::instrument::create(&[], name)
    }

    fn named_preset() -> PresetSpec {
        PresetSpec { name: "Chill".into(), ..Default::default() }
    }

    type Save = Box<dyn Fn(&Path)>;

    /// Chaque enregistrement de l'utilisateur, avec un fichier d'avant qui se lit.
    fn saves() -> Vec<(&'static str, &'static str, Save)> {
        vec![
            ("config.toml", "trim_db = -1.0\n", Box::new(|p| config(&Default::default(), p).unwrap())),
            ("itwo.toml", "name = \"x\"\n", Box::new(|p| card(&Default::default(), p).unwrap())),
            ("A.preset.toml", "name = \"A\"\n", Box::new(|p| preset(&named_preset(), p).unwrap())),
            (
                "A.cab.toml",
                "name = \"A\"\n[[ir]]\nfile = \"a.wav\"\n",
                Box::new(|p| blend(&toml::from_str("name = \"B\"\nir = []\n").unwrap(), p).unwrap()),
            ),
            (
                "A.set.toml",
                "name = \"A\"\n",
                Box::new(|p| SetSpec { name: "B".into(), ..Default::default() }.save(p).unwrap()),
            ),
            (
                "instruments/bb.toml",
                "name = \"bb\"\nnumber = 2\n",
                Box::new(|p| {
                    let root = p.parent().unwrap().parent().unwrap();
                    crate::instrument::save(root, &instrument("bb")).unwrap();
                }),
            ),
            (
                "overrides.toml",
                "[model]\n",
                Box::new(|p| crate::overrides::Overrides::default().save(p.parent().unwrap()).unwrap()),
            ),
            ("bb.itwo.wav", "RIFF", Box::new(|p| recording(p, &[0.5; 8], 48000).unwrap())),
        ]
    }

    /// L'ancien fichier n'est jamais retouché : il reste entier sous la poignée ouverte avant
    /// l'enregistrement. Le nouveau est sur le disque avant le renommage, et le dossier avant que
    /// la fonction ne rende la main.
    #[test]
    fn every_save_replaces_the_file_whole_and_waits_for_the_disk() {
        use std::io::Read;
        let d = dir("whole");
        for (name, before, save) in saves() {
            let p = d.join(name);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, before).unwrap();
            let mut old = std::fs::File::open(&p).unwrap();
            STEPS.take();
            save(&p);
            let mut text = String::new();
            old.read_to_string(&mut text).unwrap();
            assert_eq!(text, before, "{name} : l'ancien fichier a été retouché en place");
            assert_ne!(std::fs::read(&p).unwrap(), before.as_bytes(), "{name} : le nouveau est en place");
            assert_eq!(STEPS.take(), ["contenu vidé", "renommé", "dossier vidé"], "{name}");
            assert!(
                !names(p.parent().unwrap()).iter().any(|n| n.contains(TMP_SUFFIX) || n.contains(KEPT_SUFFIX)),
                "{name}"
            );
        }
        let _ = std::fs::remove_dir_all(d);
    }

    /// Un dossier neuf est inscrit dans le sien : une coupure ne l'emporte pas avec le fichier.
    #[test]
    fn a_new_folder_survives_too() {
        let d = dir("folder");
        STEPS.take();
        preset(&named_preset(), &d.join("library/presets/A.preset.toml")).unwrap();
        assert_eq!(STEPS.take(), ["dossier vidé", "dossier vidé", "contenu vidé", "renommé", "dossier vidé"]);
        let _ = std::fs::remove_dir_all(d);
    }

    /// Une écriture qui échoue laisse l'ancien fichier, sans reste ; un reste d'une coupure n'est
    /// pris ni pour un preset ni pour un instrument, et l'enregistrement suivant l'emporte.
    #[test]
    fn a_failed_or_cut_write_leaves_the_old_file() {
        let d = dir("failed");
        let p = d.join("presets/A.preset.toml");
        preset(&named_preset(), &p).unwrap();
        let before = std::fs::read(&p).unwrap();
        let fill = |f: &mut std::fs::File| {
            f.write_all(b"name = ")?;
            Err(std::io::Error::other("disque plein"))
        };
        assert!(put(&p, fill).is_err());
        assert_eq!(std::fs::read(&p).unwrap(), before);
        assert_eq!(names(&d.join("presets")), ["A.preset.toml"]);

        std::fs::write(with_suffix(&p, TMP_SUFFIX), "name = ").unwrap();
        let bb = crate::instrument::save(&d, &instrument("bb")).unwrap();
        std::fs::write(with_suffix(&bb, TMP_SUFFIX), "name = ").unwrap();
        assert_eq!(crate::Library::scan(&d).entries.len(), 1);
        assert_eq!(crate::instrument::load_all(&d).unwrap().len(), 1);
        preset(&named_preset(), &p).unwrap();
        assert_eq!(names(&d.join("presets")), ["A.preset.toml"]);
        let _ = std::fs::remove_dir_all(d);
    }

    /// Un lien reste un lien, les droits restent, et un fichier protégé est refusé.
    #[test]
    fn links_and_permissions_are_kept() {
        let d = dir("links");
        let (real, link) = (d.join("dotfiles/config.toml"), d.join("config.toml"));
        config(&Default::default(), &real).unwrap();
        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o600)).unwrap();
        std::os::unix::fs::symlink("dotfiles/config.toml", &link).unwrap();
        config(&model::Config { trim_db: -7.0, ..Default::default() }, &link).unwrap();
        assert!(link.is_symlink());
        assert_eq!(model::Config::load(&real).unwrap().trim_db, -7.0);
        assert_eq!(std::fs::metadata(&real).unwrap().mode() & 0o777, 0o600);
        // un lien vers un fichier pas encore créé le crée
        std::fs::remove_file(&real).unwrap();
        config(&Default::default(), &link).unwrap();
        assert!(link.is_symlink() && real.is_file());

        std::fs::set_permissions(&real, std::fs::Permissions::from_mode(0o444)).unwrap();
        // root passe outre les droits : rien à vérifier alors
        if std::fs::OpenOptions::new().write(true).open(&real).is_err() {
            assert!(config(&model::Config { trim_db: -9.0, ..Default::default() }, &link).is_err());
            assert_eq!(model::Config::load(&real).unwrap().trim_db, 0.0);
        }
        let _ = std::fs::remove_dir_all(d);
    }

    /// Enregistrer par-dessus un fichier abîmé garde son contenu à côté, à chaque fois ; un
    /// fichier vide n'a rien à garder, et la copie ne part pas dans la valise.
    #[test]
    fn a_damaged_file_is_kept_aside() {
        let d = dir("kept");
        let p = d.join("presets/A.preset.toml");
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        for broken in [&b"name = \"Chi"[..], &[0xff, 0xfe], &[0; 8], b""] {
            std::fs::write(&p, broken).unwrap();
            preset(&named_preset(), &p).unwrap();
            assert_eq!(PresetSpec::load(&p).unwrap().name, "Chill");
        }
        assert_eq!(
            names(&d.join("presets")),
            ["A.preset.toml", "A.preset.toml.2.abime", "A.preset.toml.3.abime", "A.preset.toml.abime"]
        );
        assert_eq!(std::fs::read(d.join("presets/A.preset.toml.abime")).unwrap(), b"name = \"Chi");
        assert_eq!(crate::exchange::list_files(&d).unwrap(), ["presets/A.preset.toml"]);
        let _ = std::fs::remove_dir_all(d);
    }
}
