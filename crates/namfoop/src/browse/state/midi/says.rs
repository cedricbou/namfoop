//! **Ce que le changement d'instrument dit** quand la carte manque : le catalogue de ces messages
//! (`docs/design/regles-interface.md` § 9), sur le modèle de celui de la vue de jeu
//! (`set/says.rs`). Chacun dit ce qui reste vrai ; pourquoi la carte ne joue pas se lit sur la
//! ligne de mesures.

use crate::notice::Message;

/// Un message du geste de l'instrument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// Un autre instrument, refusé faute de carte.
    InstrumentKept,
    /// Le recalibrage de l'instrument joué, refusé faute de carte.
    CalibrationKept,
}

impl Message for Says {
    fn words(&self) -> String {
        match self {
            Says::InstrumentKept => "Carte son sans réponse · instrument gardé",
            Says::CalibrationKept => "Carte son sans réponse · calibration gardée",
        }
        .into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browse::state::keyboard::all_keys;
    use crate::notice::{faults, Tone};

    /// Le catalogue tient les règles d'écriture : budget, glyphes, ponctuation, aucune touche.
    #[test]
    fn every_entry_follows_the_writing_rules() {
        let keys: Vec<String> =
            all_keys().into_iter().map(|(name, _)| name.trim_matches('\'').to_string()).collect();
        for entry in [Says::InstrumentKept, Says::CalibrationKept] {
            assert_eq!(faults(Tone::Warn, &entry, &keys), Vec::<String>::new(), "{entry:?}");
        }
    }
}
