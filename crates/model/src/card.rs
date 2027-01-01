//! Profils de carte : ce qui change d'une carte son à l'autre (device, buffer et périodes validés,
//! entrées de l'instrument et du micro, rôle de chaque sortie, contrôles mixer à régler à
//! l'ouverture, latence mesurée), en TOML. `namfoop setup` écrit tout ce qui tient à la carte
//! dans son profil : régler une seconde carte ne touche pas à la première.
//! Profils livrés : `profiles/*.toml` du dépôt (inclus dans le binaire) ; ceux de l'utilisateur,
//! dans `~/.config/namfoop/profiles/`, priment à identifiant égal (nom du fichier sans `.toml`).

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::routing::OutputRoute;

/// Un contrôle mixer ALSA réglé à l'ouverture de la carte (ex. gain du préampli d'un HAT).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MixerSetting {
    /// Nom du contrôle (`amixer -c <carte> scontrols`), ex. « Capture ».
    pub control: String,
    /// « 80% », « -6dB », « on » / « off », un entier brut ou le nom d'un choix.
    pub value: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct CardProfile {
    /// Nom lisible.
    pub name: String,
    /// Nom ALSA de la carte (`/proc/asound/<id>`) ou partie du nom : sert à la reconnaître.
    #[serde(rename = "match")]
    pub match_name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buffer: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub periods: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<u32>,
    /// Device ALSA de capture, s'il diffère de `device`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture_device: Option<String>,
    /// Entrée de la basse (à partir de 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bass_in: Option<usize>,
    /// Entrée du micro (à partir de 1).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub mic_in: Option<usize>,
    /// Rôle de chaque sortie, et celles qui reçoivent le clic. Vide : un profil livré, ou écrit
    /// avant que les sorties n'y soient rangées.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub outputs: Vec<OutputRoute>,
    /// Latence aller-retour mesurée avec ces réglages (ms), pour mémoire et pour les tests.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub measured_latency_ms: Option<f32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub mixer: Vec<MixerSetting>,
}

/// Profils livrés avec namfoop : (identifiant, texte TOML).
const BUILTIN: &[(&str, &str)] = &[("itwo", include_str!("../../../profiles/itwo.toml"))];

/// Dossier des profils de l'utilisateur : `profiles/` à côté du fichier de config.
pub fn user_dir(config_path: &Path) -> PathBuf {
    config_path.parent().unwrap_or(Path::new(".")).join("profiles")
}

impl CardProfile {
    pub fn parse(id: &str, text: &str) -> Result<Self> {
        toml::from_str(text)
            .map_err(|source| Error::Parse { path: PathBuf::from(format!("{id}.toml")), source })
    }

    pub fn load(path: &Path) -> Result<Self> {
        crate::error::read(path)
    }

    /// Le texte du fichier. L'écriture sûre est dans `library::save`.
    pub fn to_text(&self) -> Result<String> {
        Ok(format!(
            "# Profil de carte namfoop (écrit par `namfoop setup`, modifiable à la main)\n{}",
            toml::to_string_pretty(self)?
        ))
    }

    /// La carte `card` (identifiant ou nom ALSA) est-elle celle de ce profil ?
    pub fn matches(&self, card: &str) -> bool {
        !self.match_name.is_empty() && card.to_lowercase().contains(&self.match_name.to_lowercase())
    }
}

/// Tous les profils connus, triés par identifiant : ceux de `user` (s'il est donné) priment sur
/// les profils livrés. Une faute dans un fichier est une erreur (pour ne pas l'ignorer en silence) ;
/// un fichier abîmé est laissé de côté, et [`damaged`] le nomme.
pub fn all_profiles(user: Option<&Path>) -> Result<Vec<(String, CardProfile)>> {
    let mut out: std::collections::BTreeMap<String, CardProfile> = BUILTIN
        .iter()
        .map(|(id, text)| Ok((id.to_string(), CardProfile::parse(id, text)?)))
        .collect::<Result<_>>()?;
    if let Some(dir) = user.filter(|d| d.is_dir()) {
        for p in files(dir)? {
            let id = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
            match CardProfile::load(&p) {
                Ok(profile) => drop(out.insert(id, profile)),
                Err(Error::Damaged { .. }) => {}
                Err(e) => return Err(e),
            }
        }
    }
    Ok(out.into_iter().collect())
}

fn files(dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.extension().is_some_and(|x| x == "toml"))
        .collect();
    files.sort();
    Ok(files)
}

/// Les profils abîmés de `dir`, que [`all_profiles`] laisse de côté : leur chemin et ce qu'il faut
/// en dire.
pub fn damaged(dir: &Path) -> Vec<(PathBuf, String)> {
    let broken = |p: PathBuf| match CardProfile::load(&p) {
        Err(e @ Error::Damaged { .. }) => Some((p, e.to_string())),
        _ => None,
    };
    files(dir).unwrap_or_default().into_iter().filter_map(broken).collect()
}

/// Le profil `id`, ou une erreur qui liste les profils connus (et le dossier de l'utilisateur).
pub fn find(profiles: &[(String, CardProfile)], id: &str, dir: &Path) -> Result<CardProfile> {
    profiles.iter().find(|(i, _)| i == id).map(|(_, p)| p.clone()).ok_or_else(|| {
        let known: Vec<&str> = profiles.iter().map(|(i, _)| i.as_str()).collect();
        Error::UnknownProfile { id: id.into(), known: known.join(", "), dir: dir.into() }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builtin_profiles_parse() {
        let all = all_profiles(None).unwrap();
        let itwo = find(&all, "itwo", Path::new("/x")).unwrap();
        assert_eq!(itwo.device.as_deref(), Some("hw:iTwo"));
        assert_eq!((itwo.buffer, itwo.periods, itwo.bass_in), (Some(48), Some(3), Some(1)));
        assert!(
            itwo.matches("PreSonus AudioBox iTwo Pro") && itwo.matches("hw:iTwo") && !itwo.matches("hw:MTK")
        );
    }

    /// Un profil porte le routage de sa carte, et un profil d'avant (sans sorties) se relit.
    #[test]
    fn a_profile_keeps_its_routing_and_an_older_one_still_reads() {
        use crate::routing::Source;
        let p = CardProfile {
            name: "Soundcraft Signature 12 MTK".into(),
            match_name: "MTK".into(),
            device: Some("hw:MTK".into()),
            bass_in: Some(1),
            mic_in: Some(2),
            outputs: vec![
                OutputRoute { channel: 1, source: Source::Processed, click: false },
                OutputRoute { channel: 2, source: Source::Processed, click: true },
                OutputRoute { channel: 6, source: Source::Di, click: false },
            ],
            ..Default::default()
        };
        let text = toml::to_string_pretty(&p).unwrap();
        assert_eq!(CardProfile::parse("mtk", &text).unwrap(), p, "{text}");
        let old =
            "name = \"MTK\"\nmatch = \"MTK\"\ndevice = \"hw:MTK\"\nbuffer = 48\nperiods = 3\nbass_in = 1\n";
        let p = CardProfile::parse("mtk", old).unwrap();
        assert_eq!((p.bass_in, p.mic_in, p.outputs.len()), (Some(1), None, 0));
    }

    #[test]
    fn user_profiles_override_builtin_and_unknown_is_explained() {
        let d = std::env::temp_dir().join(format!("namfoop-profiles-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        let mut p = CardProfile {
            name: "Mon iTwo".into(),
            match_name: "iTwo".into(),
            buffer: Some(64),
            ..Default::default()
        };
        p.mixer.push(MixerSetting { control: "Capture".into(), value: "80%".into() });
        std::fs::create_dir_all(&d).unwrap();
        std::fs::write(d.join("itwo.toml"), p.to_text().unwrap()).unwrap();
        let all = all_profiles(Some(&d)).unwrap();
        assert_eq!(find(&all, "itwo", &d).unwrap(), p, "relu à l'identique, et prime sur le profil livré");
        let err = find(&all, "hat", &d).unwrap_err().to_string();
        assert!(err.contains("« hat »") && err.contains("itwo"), "{err}");
        assert!(damaged(&d).is_empty());

        // un profil abîmé est laissé de côté et nommé ; les autres restent, une faute est refusée
        std::fs::write(d.join("mtk.toml"), "name = \"MT").unwrap();
        std::fs::write(d.join("vide.toml"), "").unwrap();
        let ids: Vec<String> = all_profiles(Some(&d)).unwrap().into_iter().map(|(id, _)| id).collect();
        assert_eq!(ids, ["itwo"]);
        let names = damaged(&d);
        assert_eq!(names.len(), 2);
        assert!(names[0].1.contains("mtk.toml") && names[1].1.contains("vide.toml"), "{names:?}");
        std::fs::write(d.join("mtk.toml"), "name = = 1\nmatch = \"MTK\"\n").unwrap();
        assert!(all_profiles(Some(&d)).is_err());
        let _ = std::fs::remove_dir_all(&d);
    }
}
