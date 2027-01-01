//! **Les fichiers de la bibliothèque qui ne se lisent pas** : chacun est nommé, aucun n'empêche le
//! reste de servir.

use std::collections::BTreeSet;
use std::sync::Mutex;

use crate::{Kind, Library};

/// Un fichier laissé de côté.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unreadable {
    /// Ce que l'écran montre : le nom du preset ou du set, sinon celui du fichier.
    pub name: String,
    /// Le message complet, avec le chemin et la raison.
    pub why: String,
}

/// Les presets, sets, mélanges, instruments et corrections illisibles de la bibliothèque.
pub fn unreadable(lib: &Library) -> Vec<Unreadable> {
    let mut out: Vec<Unreadable> = lib
        .entries
        .iter()
        .filter_map(|e| {
            let why = match e.kind {
                Kind::Preset => lib.preset(&e.path).err()?.to_string(),
                Kind::Set => lib.set(&e.path).err()?.to_string(),
                Kind::Cab => dsp::blend::BlendSpec::load(&e.path).err()?.to_string(),
                Kind::Model | Kind::Ir => return None,
            };
            Some(Unreadable { name: e.stem.clone(), why })
        })
        .collect();
    out.extend(crate::instrument::damaged(&lib.root));
    if let Err(e) = crate::overrides::Overrides::load(&lib.root) {
        out.push(Unreadable {
            name: crate::overrides::FILE.into(),
            why: format!("{e:#} : corrections ignorées"),
        });
    }
    out
}

/// Écrit `text` au journal, une seule fois par session : les mêmes fichiers sont relus plusieurs
/// fois pendant un lancement.
pub fn warn_once(text: &str) {
    static SAID: Mutex<BTreeSet<String>> = Mutex::new(BTreeSet::new());
    let mut said = SAID.lock().unwrap_or_else(|e| e.into_inner());
    if said.insert(text.to_string()) {
        log::warn!("{text}");
    }
}
