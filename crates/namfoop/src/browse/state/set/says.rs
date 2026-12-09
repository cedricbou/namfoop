//! **Ce que la scène dit** : le catalogue de ses messages (`docs/design/regles-interface.md` § 8
//! et § 9). Une entrée par message, avec ses paramètres : le code nomme l'entrée et donne les
//! valeurs, la phrase s'écrit ici et nulle part ailleurs. Le ton et la cible se donnent à
//! `Notice::say`, qui ajoute le glyphe du ton.
//!
//! Un nom de son trop long est coupé pour que la ligne tienne dans son budget
//! ([`LINE_CELLS`]) ; les règles d'écriture (budget, glyphes, ponctuation, aucune touche citée)
//! sont vérifiées sur chaque entrée par le test de ce fichier.

use crate::notice::{cells, fit, Message, LINE_CELLS};

/// Un message de la scène.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Says {
    /// Le preset de ce son ne figure pas dans la bibliothèque : `! SVT clair introuvable`.
    SoundMissing { sound: String },
    /// Ce son ne s'est pas chargé : `✕ SVT clair non chargé · Muff fuzz gardé`. `kept` : le son
    /// qui sonne encore, quand on le connaît.
    SoundNotLoaded { sound: String, kept: Option<String> },
}

/// La place du glyphe du ton et de son espace, en tête de ligne.
const GLYPH: usize = 2;

impl Message for Says {
    fn words(&self) -> String {
        let room = |fixed: &str| LINE_CELLS - GLYPH - cells(fixed);
        match self {
            Says::SoundMissing { sound } => format!("{} introuvable", fit(sound, room(" introuvable"))),
            Says::SoundNotLoaded { sound, kept: None } => {
                format!("{} non chargé", fit(sound, room(" non chargé")))
            }
            Says::SoundNotLoaded { sound, kept: Some(kept) } => {
                // deux noms pour une ligne : chacun sa moitié, et ce que l'un laisse va à l'autre
                let room = room(" non chargé ·  gardé");
                let half = room / 2;
                let for_sound = room - cells(kept).min(half);
                let for_kept = room - cells(sound).min(for_sound);
                format!("{} non chargé · {} gardé", fit(sound, for_sound), fit(kept, for_kept))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browse::state::keyboard::all_keys;
    use crate::notice::{faults, line_text, Tone};

    /// Le ton de chaque entrée, et des paramètres courts puis trop longs. Le `match` est
    /// exhaustif : une entrée ajoutée au catalogue ne compile pas sans passer par ce test.
    fn samples() -> Vec<(Tone, Says)> {
        let long = "Ampeg SVT Classic de 1974 repiqué au ruban".to_string();
        let both = |tone: Tone, make: &dyn Fn(String, String) -> Says| {
            vec![
                (tone, make("SVT clair".into(), "Muff fuzz".into())),
                (tone, make(long.clone(), "Muff fuzz".into())),
                (tone, make("SVT clair".into(), long.clone())),
                (tone, make(long.clone(), long.clone())),
            ]
        };
        let of = |entry: &Says| match entry {
            Says::SoundMissing { .. } => both(Tone::Warn, &|sound, _| Says::SoundMissing { sound }),
            Says::SoundNotLoaded { kept: None, .. } => {
                both(Tone::Error, &|sound, _| Says::SoundNotLoaded { sound, kept: None })
            }
            Says::SoundNotLoaded { kept: Some(_), .. } => {
                both(Tone::Error, &|sound, kept| Says::SoundNotLoaded { sound, kept: Some(kept) })
            }
        };
        [
            Says::SoundMissing { sound: String::new() },
            Says::SoundNotLoaded { sound: String::new(), kept: None },
            Says::SoundNotLoaded { sound: String::new(), kept: Some(String::new()) },
        ]
        .iter()
        .flat_map(of)
        .collect()
    }

    /// Les noms des touches de l'écran, tels qu'un message pourrait les citer.
    fn key_names() -> Vec<String> {
        all_keys().into_iter().map(|(name, _)| name.trim_matches('\'').to_string()).collect()
    }

    #[test]
    fn the_stage_says_what_the_rules_show() {
        let say = |tone, entry: Says| line_text(tone, &entry);
        assert_eq!(
            say(Tone::Warn, Says::SoundMissing { sound: "SVT clair".into() }),
            "! SVT clair introuvable"
        );
        assert_eq!(
            say(
                Tone::Error,
                Says::SoundNotLoaded { sound: "SVT clair".into(), kept: Some("Muff fuzz".into()) }
            ),
            "✕ SVT clair non chargé · Muff fuzz gardé"
        );
        assert_eq!(
            say(Tone::Error, Says::SoundNotLoaded { sound: "SVT clair".into(), kept: None }),
            "✕ SVT clair non chargé"
        );
    }

    /// **Le catalogue tient les règles d'écriture** : le budget de la ligne en cellules, les
    /// glyphes du vocabulaire, aucun emoji, pas de point final, aucune touche citée — avec des
    /// noms courts comme avec des noms trop longs, qui sont coupés.
    #[test]
    fn every_entry_follows_the_writing_rules() {
        let keys = key_names();
        for (tone, entry) in samples() {
            assert_eq!(faults(tone, &entry, &keys), Vec::<String>::new(), "{entry:?}");
        }
    }

    /// Un nom trop long cède, l'autre reste entier quand il est court.
    #[test]
    fn a_long_name_gives_way_to_a_short_one() {
        let long = "Ampeg SVT Classic de 1974 repiqué au ruban".to_string();
        let line = line_text(
            Tone::Error,
            &Says::SoundNotLoaded { sound: long.clone(), kept: Some("Muff fuzz".into()) },
        );
        assert_eq!(cells(&line), LINE_CELLS, "{line}");
        assert!(line.ends_with("· Muff fuzz gardé"), "{line}");
        let line =
            line_text(Tone::Error, &Says::SoundNotLoaded { sound: "SVT clair".into(), kept: Some(long) });
        assert_eq!(cells(&line), LINE_CELLS, "{line}");
        assert!(line.starts_with("✕ SVT clair non chargé · "), "{line}");
    }

    /// **Aucun message ne cite une touche**, et la règle sait échouer : une entrée fautive écrite
    /// à la main, qui dit la touche au lieu du résultat, est refusée.
    #[test]
    fn no_entry_names_a_key() {
        struct Faulty;
        impl Message for Faulty {
            fn words(&self) -> String {
                "Son introuvable · PgDn passe au suivant".into()
            }
        }
        let bad = faults(Tone::Warn, &Faulty, &key_names());
        assert!(bad.iter().any(|b| b.contains("cite la touche « PgDn »")), "{bad:?}");
    }
}
