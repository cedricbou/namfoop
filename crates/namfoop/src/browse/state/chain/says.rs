//! **Ce que la Chaîne dit** — l'édition des blocs, les presets et la banque : le catalogue de ses
//! messages (`docs/design/regles-interface.md` § 14). Une entrée par message, avec ses paramètres ;
//! la phrase s'écrit ici et nulle part ailleurs. La plupart des gestes de la Chaîne ne disent rien :
//! ils allument ce qui a changé ([`Reply::Flash`]). Seuls un retrait, un refus, un enregistrement et
//! une erreur gardent une ligne.
//!
//! `NoPresets` vaut pour tout écran qui propose les presets de la banque : il n'existe qu'ici.

use crate::notice::{cells, fit, Message, Target, Tone, LINE_CELLS};

/// Un message de la Chaîne.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// Un effet retiré, par son nom : `Chorus retiré`.
    FxRemoved { kind: String },
    /// Le modèle d'un bloc `nam` retiré : `Modèle retiré`.
    ModelRemoved,
    /// Le baffle d'un bloc `ir` retiré : `IR retirée`.
    IrRemoved,
    /// Une branche retirée, comptée de un : `Branche 2 retirée`.
    BranchRemoved { branch: usize },
    /// Le parallèle défait, une branche remise en série : `Parallèle défait`.
    SplitUndone,
    /// Un parallèle demandé dans un parallèle : `! Un seul niveau de parallèle`.
    OneSplitLevel,
    /// Une branche de plus que le maximum : `! 4 branches au maximum`.
    MaxBranches { max: usize },
    /// La banque est vide : `! Aucun preset enregistré`.
    NoPresets,
    /// Un preset qui ne se lit pas : `✕ Chill verse illisible · détail dans le journal`.
    PresetUnreadable { name: String },
    /// À l'ouverture, ce qui ne s'est pas lu, nommé s'il n'y en a qu'un :
    /// `✕ 3 fichiers illisibles · voir le journal`.
    Unreadable { names: Vec<String> },
    /// `✓ Preset enregistré`.
    PresetSaved,
    /// `✕ Preset non enregistré · détail dans le journal`.
    PresetNotSaved,
    /// Un brouillon que « Enregistrer tout » n'a pas écrit, nommé parce que ce n'est pas forcément
    /// le preset joué : `✕ Chill verse non enregistré · détail dans le journal`.
    DraftNotSaved { name: String },
    /// La chaîne cite le mélange d'IR en cours, qui n'a pas de fichier : `! Mélange d'IR non enregistré`.
    BlendNotSaved,
}

/// La place du glyphe du ton et de son espace, en tête de ligne.
const GLYPH: usize = 2;

/// `text` avec une capitale initiale : la casse d'un message (§ 6).
fn capital(text: &str) -> String {
    let mut c = text.chars();
    c.next().map(|first| first.to_uppercase().chain(c).collect()).unwrap_or_default()
}

impl Message for Says {
    fn words(&self) -> String {
        let room = |fixed: &str| LINE_CELLS - GLYPH - cells(fixed);
        match self {
            Says::FxRemoved { kind } => format!("{} retiré", fit(&capital(kind), room(" retiré"))),
            Says::ModelRemoved => "Modèle retiré".into(),
            Says::IrRemoved => "IR retirée".into(),
            Says::BranchRemoved { branch } => format!("Branche {branch} retirée"),
            Says::SplitUndone => "Parallèle défait".into(),
            Says::OneSplitLevel => "Un seul niveau de parallèle".into(),
            Says::MaxBranches { max } => format!("{max} branches au maximum"),
            Says::NoPresets => "Aucun preset enregistré".into(),
            Says::Unreadable { names } if names.len() != 1 => {
                format!("{} fichiers illisibles · voir le journal", names.len())
            }
            Says::Unreadable { names } => Says::PresetUnreadable { name: names[0].clone() }.words(),
            Says::PresetUnreadable { name } => {
                let tail = " illisible · détail dans le journal";
                format!("{}{tail}", fit(name, room(tail)))
            }
            Says::PresetSaved => "Preset enregistré".into(),
            Says::PresetNotSaved => "Preset non enregistré · détail dans le journal".into(),
            // le nom d'abord : le détail cède quand il ne tient pas avec lui
            Says::DraftNotSaved { name } => {
                let tail = " non enregistré · détail dans le journal";
                match cells(name) <= room(tail) {
                    true => format!("{name}{tail}"),
                    false => format!("{} non enregistré", fit(name, room(" non enregistré"))),
                }
            }
            Says::BlendNotSaved => "Mélange d'IR non enregistré".into(),
        }
    }
}

/// **Ce que l'écran répond à un geste de la Chaîne** : rien, un éclat sur ce qui a changé ou sur ce
/// qui explique le refus, ou un éclat et une ligne. L'édition rend sa réponse au lieu de l'écrire :
/// celui qui l'appelle décide s'il la dit (un bloc retiré parce qu'on renonce au sélecteur ne dit
/// rien).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    Quiet,
    Flash(Tone, Target),
    Say(Tone, Target, Says),
}

impl super::super::State {
    /// Dit la réponse d'un geste de la Chaîne.
    pub(in crate::browse::state) fn reply(&mut self, r: Reply) {
        match r {
            Reply::Quiet => {}
            Reply::Flash(tone, target) => self.message.flash(tone, target, self.now),
            Reply::Say(tone, target, says) => self.message.say(tone, target, &says, self.now),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browse::state::keyboard::all_keys;
    use crate::notice::{faults, line_text};

    /// Le ton de chaque entrée, avec des noms courts puis trop longs. Le `match` est exhaustif :
    /// une entrée ajoutée au catalogue ne compile pas sans passer par ce test.
    fn samples() -> Vec<(Tone, Says)> {
        let long = "Ampeg SVT Classic de 1974 repiqué au ruban en studio".to_string();
        let of = |entry: &Says| match entry {
            Says::FxRemoved { .. } => vec![
                (Tone::Info, Says::FxRemoved { kind: "chorus".into() }),
                (Tone::Info, Says::FxRemoved { kind: long.clone() }),
            ],
            Says::ModelRemoved => vec![(Tone::Info, Says::ModelRemoved)],
            Says::IrRemoved => vec![(Tone::Info, Says::IrRemoved)],
            Says::BranchRemoved { .. } => vec![(Tone::Info, Says::BranchRemoved { branch: 4 })],
            Says::SplitUndone => vec![(Tone::Info, Says::SplitUndone)],
            Says::OneSplitLevel => vec![(Tone::Warn, Says::OneSplitLevel)],
            Says::MaxBranches { .. } => vec![(Tone::Warn, Says::MaxBranches { max: 4 })],
            Says::NoPresets => vec![(Tone::Warn, Says::NoPresets)],
            Says::PresetUnreadable { .. } => vec![
                (Tone::Error, Says::PresetUnreadable { name: "Chill verse".into() }),
                (Tone::Error, Says::PresetUnreadable { name: long.clone() }),
            ],
            Says::Unreadable { .. } => vec![
                (Tone::Error, Says::Unreadable { names: vec![long.clone()] }),
                (Tone::Error, Says::Unreadable { names: vec![String::new(); 12] }),
            ],
            Says::PresetSaved => vec![(Tone::Done, Says::PresetSaved)],
            Says::PresetNotSaved => vec![(Tone::Error, Says::PresetNotSaved)],
            Says::DraftNotSaved { .. } => vec![
                (Tone::Error, Says::DraftNotSaved { name: "Chill verse".into() }),
                (Tone::Error, Says::DraftNotSaved { name: long.clone() }),
            ],
            Says::BlendNotSaved => vec![(Tone::Warn, Says::BlendNotSaved)],
        };
        [
            Says::FxRemoved { kind: String::new() },
            Says::ModelRemoved,
            Says::IrRemoved,
            Says::BranchRemoved { branch: 0 },
            Says::SplitUndone,
            Says::OneSplitLevel,
            Says::MaxBranches { max: 0 },
            Says::NoPresets,
            Says::PresetUnreadable { name: String::new() },
            Says::Unreadable { names: vec![] },
            Says::PresetSaved,
            Says::PresetNotSaved,
            Says::DraftNotSaved { name: String::new() },
            Says::BlendNotSaved,
        ]
        .iter()
        .flat_map(of)
        .collect()
    }

    #[test]
    fn the_chain_says_what_the_rules_show() {
        let say = |tone, entry: Says| line_text(tone, &entry);
        assert_eq!(say(Tone::Info, Says::FxRemoved { kind: "chorus".into() }), "Chorus retiré");
        assert_eq!(say(Tone::Info, Says::BranchRemoved { branch: 2 }), "Branche 2 retirée");
        assert_eq!(say(Tone::Info, Says::SplitUndone), "Parallèle défait");
        assert_eq!(say(Tone::Warn, Says::OneSplitLevel), "! Un seul niveau de parallèle");
        assert_eq!(say(Tone::Warn, Says::MaxBranches { max: 4 }), "! 4 branches au maximum");
        assert_eq!(say(Tone::Warn, Says::NoPresets), "! Aucun preset enregistré");
        assert_eq!(
            say(Tone::Error, Says::PresetUnreadable { name: "Chill verse".into() }),
            "✕ Chill verse illisible · détail dans le journal"
        );
        assert_eq!(
            say(Tone::Error, Says::Unreadable { names: vec!["bb-735a".into()] }),
            "✕ bb-735a illisible · détail dans le journal"
        );
        assert_eq!(
            say(Tone::Error, Says::Unreadable { names: vec!["a".into(), "b".into()] }),
            "✕ 2 fichiers illisibles · voir le journal"
        );
        assert_eq!(say(Tone::Done, Says::PresetSaved), "✓ Preset enregistré");
        assert_eq!(
            say(Tone::Error, Says::PresetNotSaved),
            "✕ Preset non enregistré · détail dans le journal"
        );
        assert_eq!(say(Tone::Warn, Says::BlendNotSaved), "! Mélange d'IR non enregistré");
        assert_eq!(
            say(Tone::Error, Says::DraftNotSaved { name: "Fuzz".into() }),
            "✕ Fuzz non enregistré · détail dans le journal"
        );
        assert_eq!(
            say(Tone::Error, Says::DraftNotSaved { name: "Chill verse".into() }),
            "✕ Chill verse non enregistré"
        );
    }

    /// **Le catalogue tient les règles d'écriture** : budget, glyphes, ponctuation, aucune touche
    /// citée, avec des noms courts comme trop longs.
    #[test]
    fn every_entry_follows_the_writing_rules() {
        let keys: Vec<String> =
            all_keys().into_iter().map(|(name, _)| name.trim_matches('\'').to_string()).collect();
        for (tone, entry) in samples() {
            assert_eq!(faults(tone, &entry, &keys), Vec::<String>::new(), "{entry:?}");
        }
    }
}
