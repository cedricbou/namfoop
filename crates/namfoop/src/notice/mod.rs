//! **Ce que l'écran dit** (`docs/design/regles-interface.md`) : le message courant d'un écran plein
//! écran, et le **seul passage** pour l'écrire. Les écrans de jeu (`browse`), l'écran MIDI et la
//! configuration portent un [`Notice`] dans leur état ; ses champs sont privés, si bien qu'un
//! message ne s'écrit, ne s'efface et ne se lit que par les entrées de ce module.
//!
//! Ce module ne garde que le message : qui parle, quand, et où la ligne se dessine restent chez
//! l'écran. Il ne connaît aucun rendu, pour que la logique des écrans reste sans dessin.
//!
//! [`Notice::legacy`] est l'entrée des messages qui n'ont ni ton, ni cible, ni durée. Ses appels
//! sont **comptés par zone** dans `legacy.txt`, à côté de ce fichier, et `scripts/check-arch.sh`
//! refuse qu'un compte augmente.

/// Le message courant d'un écran : rien, ou un texte qui reste jusqu'au suivant ou jusqu'à ce
/// qu'on l'efface.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Notice {
    text: Option<String>,
}

impl Notice {
    /// Dit `text` sans ton, sans cible et sans durée : il remplace le message courant.
    pub fn legacy(&mut self, text: String) {
        self.text = Some(text);
    }

    /// Efface le message courant.
    pub fn clear(&mut self) {
        self.text = None;
    }

    /// Le texte du message courant, pour le dessin, les oracles et les tests ; `None` quand
    /// l'écran ne dit rien.
    pub fn text(&self) -> Option<&str> {
        self.text.as_deref()
    }
}

/// Le message se montre comme son texte (`Some("…")` ou `None`) : c'est ce qu'un test en échec
/// affiche.
impl std::fmt::Debug for Notice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.text.fmt(f)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_notice_says_nothing_until_written() {
        assert_eq!(Notice::default().text(), None);
    }

    #[test]
    fn the_last_message_replaces_the_one_before() {
        let mut n = Notice::default();
        n.legacy("fin du set".into());
        n.legacy("début du set".into());
        assert_eq!(n.text(), Some("début du set"));
    }

    #[test]
    fn clearing_leaves_nothing_to_read() {
        let mut n = Notice::default();
        n.legacy("fin du set".into());
        n.clear();
        assert_eq!(n.text(), None);
        assert_eq!(n, Notice::default());
    }

    #[test]
    fn a_failing_test_shows_the_text() {
        let mut n = Notice::default();
        assert_eq!(format!("{n:?}"), "None");
        n.legacy("fin du set".into());
        assert_eq!(format!("{n:?}"), "Some(\"fin du set\")");
    }
}
