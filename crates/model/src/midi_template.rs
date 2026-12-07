//! **Les gabarits MIDI** : les numéros d'un pédalier connu (son, tap, accordeur, switchs), à poser d'un coup
//! sur un canal. Gabarits livrés : `profiles/midi/*.toml` du dépôt (inclus dans le binaire) ; ceux
//! de l'utilisateur, dans `midi-templates/` à côté de la config, priment à identifiant égal (nom du
//! fichier sans `.toml`). Un canal n'enregistre pas son gabarit : « personnalisé » se déduit en
//! comparant ses numéros.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Error, Result};

/// Un gabarit : son nom et les numéros qu'il **nomme** — les CC directs (son, tap, accordeur), les
/// switchs d'un pédalier en Momentary, ou les deux. Poser un gabarit change ce qu'il nomme et rien
/// d'autre.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiTemplate {
    pub name: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_sound: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_tap: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_tuner: Option<u8>,
    /// Le nombre de switchs du pédalier : namfoop en lit quatre.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub switches: Option<u8>,
    /// Les CC des switchs, 127 à l'appui et 0 au relâcher.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_switch: Option<[u8; 4]>,
    /// D'où viennent les numéros : un manuel, un ADR, ou ce qui reste à vérifier.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub source: String,
}

impl MidiTemplate {
    /// Les numéros nommés, avec ce qu'ils appellent : de quoi vérifier, montrer et comparer.
    pub fn named(&self) -> Vec<(&'static str, u8)> {
        let mut v: Vec<(&'static str, u8)> =
            [("son", self.cc_sound), ("tap", self.cc_tap), ("accordeur", self.cc_tuner)]
                .into_iter()
                .filter_map(|(w, c)| c.map(|c| (w, c)))
                .collect();
        if let Some(sw) = self.cc_switch {
            v.extend(sw.iter().map(|c| ("switch", *c)));
        }
        v
    }
}

const BUILTIN: &[(&str, &str)] = &[
    ("fractal", include_str!("../../../profiles/midi/fractal.toml")),
    ("helix", include_str!("../../../profiles/midi/helix.toml")),
    ("quad-cortex", include_str!("../../../profiles/midi/quad-cortex.toml")),
    ("ampero-control", include_str!("../../../profiles/midi/ampero-control.toml")),
];

/// Le dossier des gabarits de l'utilisateur : `midi-templates/` à côté du fichier de config.
pub fn user_dir(config_path: &Path) -> PathBuf {
    config_path.parent().unwrap_or(Path::new(".")).join("midi-templates")
}

fn parse(id: &str, text: &str, path: &Path) -> Result<MidiTemplate> {
    let t: MidiTemplate =
        toml::from_str(text).map_err(|source| Error::Parse { path: path.into(), source })?;
    let named = t.named();
    if named.is_empty() {
        return Err(Error::Msg(format!(
            "gabarit MIDI « {id} » : aucun numéro (cc_sound, cc_tap, cc_tuner, cc_switch)"
        )));
    }
    for (what, v) in &named {
        if !(1..=127).contains(v) {
            return Err(Error::Msg(format!("gabarit MIDI « {id} » : {what} = {v}, attendu 1 à 127")));
        }
    }
    if named.iter().enumerate().any(|(i, (_, v))| named[..i].iter().any(|(_, w)| w == v)) {
        return Err(Error::Msg(format!("gabarit MIDI « {id} » : deux gestes sur le même CC")));
    }
    if t.switches.is_some_and(|n| n != 4) {
        return Err(Error::Msg(format!(
            "gabarit MIDI « {id} » : namfoop lit quatre switchs, pas {:?}",
            t.switches
        )));
    }
    if t.switches.is_some() != t.cc_switch.is_some() {
        return Err(Error::Msg(format!("gabarit MIDI « {id} » : switches et cc_switch vont ensemble")));
    }
    Ok(t)
}

/// Tous les gabarits, livrés puis ceux de `user` (qui priment), dans l'ordre de leur nom.
pub fn all(user: Option<&Path>) -> Result<Vec<(String, MidiTemplate)>> {
    let mut out: std::collections::BTreeMap<String, MidiTemplate> = BUILTIN
        .iter()
        .map(|(id, text)| Ok((id.to_string(), parse(id, text, &PathBuf::from(format!("{id}.toml")))?)))
        .collect::<Result<_>>()?;
    if let Some(dir) = user.filter(|d| d.is_dir()) {
        let mut files: Vec<PathBuf> = std::fs::read_dir(dir)?
            .filter_map(|e| e.ok().map(|e| e.path()))
            .filter(|p| p.extension().is_some_and(|x| x == "toml"))
            .collect();
        files.sort();
        for p in files {
            let id = p.file_stem().unwrap_or_default().to_string_lossy().to_string();
            let text =
                std::fs::read_to_string(&p).map_err(|source| Error::Read { path: p.clone(), source })?;
            out.insert(id.clone(), parse(&id, &text, &p)?);
        }
    }
    let mut v: Vec<(String, MidiTemplate)> = out.into_iter().collect();
    v.sort_by_key(|a| a.1.name.to_lowercase());
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les gabarits livrés se lisent, et le Fractal est exactement le défaut de namfoop (ADR 0011).
    #[test]
    fn les_gabarits_livres_se_lisent_et_fractal_est_le_defaut() {
        let all = all(None).expect("gabarits livrés");
        let names: Vec<&str> = all.iter().map(|(_, t)| t.name.as_str()).collect();
        assert_eq!(names, ["Ampero Control", "Fractal", "Helix", "Quad Cortex"]);
        let d = crate::Midi::default();
        let fractal = &all.iter().find(|(id, _)| id == "fractal").expect("fractal").1;
        assert_eq!(
            (fractal.cc_sound, fractal.cc_tap, fractal.cc_tuner),
            (Some(d.cc_sound), Some(d.cc_tap), Some(d.cc_tuner))
        );
        // l'Ampero Control ne nomme que ses switchs : les CC 105 à 108 de namfoop (ADR 0014)
        let ampero = &all.iter().find(|(id, _)| id == "ampero-control").expect("ampero").1;
        assert_eq!((ampero.switches, ampero.cc_switch), (Some(4), Some(d.cc_switch)));
        assert_eq!(ampero.cc_sound, None);
        assert!(
            all.iter().all(|(_, t)| !t.source.is_empty()),
            "chaque gabarit dit d'où viennent ses numéros"
        );
    }

    #[test]
    fn un_gabarit_de_l_utilisateur_prime_et_un_gabarit_faux_est_refuse() {
        let dir = std::env::temp_dir().join(format!("namfoop-gabarits-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("helix.toml"),
            "name = \"Helix\"\ncc_sound = 69\ncc_tap = 64\ncc_tuner = 70\n",
        )
        .unwrap();
        let all = all(Some(&dir)).unwrap();
        assert_eq!(all.iter().find(|(id, _)| id == "helix").unwrap().1.cc_tuner, Some(70), "le mien prime");
        std::fs::write(dir.join("faux.toml"), "name = \"Faux\"\ncc_sound = 14\ncc_tap = 14\ncc_tuner = 15\n")
            .unwrap();
        assert!(super::all(Some(&dir)).is_err(), "deux gestes sur le même CC");
        std::fs::write(
            dir.join("faux.toml"),
            "name = \"Faux\"\ncc_tap = 14\ncc_switch = [14, 2, 3, 4]\nswitches = 4\n",
        )
        .unwrap();
        assert!(super::all(Some(&dir)).is_err(), "un switch sur le CC du tap");
        std::fs::write(dir.join("faux.toml"), "name = \"Vide\"\n").unwrap();
        assert!(super::all(Some(&dir)).is_err(), "aucun numéro");
        std::fs::remove_dir_all(&dir).ok();
    }
}
