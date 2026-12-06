//! **La Question** (`docs/design/pilotage-au-pied.md` § 8) : la seule forme de ce que namfoop
//! demande. Un titre qui pose la question, une ou deux lignes de contexte, deux ou trois réponses
//! en verbes ; la **réponse sûre est toujours la première**, sous `Échap` et ④ ; la réponse
//! proposée est surlignée, sous `Entrée` et ③.
//!
//! Ce module ne garde que la **forme** et ce que fait une touche ou un switch : qui pose la
//! question et ce que fait chaque réponse restent chez l'appelant (`browse`, la préparation d'une
//! session). Il ne connaît aucun rendu ; le dessin est dans [`ui`].

use crate::tui::Key;

pub mod ui;

/// Une réponse : un verbe, sa lettre au clavier s'il en a une, et si elle **écrit** quelque chose
/// de durable — au pied, une réponse n'écrit jamais rien (§ 8).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reply {
    pub verb: String,
    pub letter: Option<char>,
    pub writes: bool,
}

impl Reply {
    pub fn new(verb: impl Into<String>, letter: Option<char>) -> Self {
        Self { verb: verb.into(), letter, writes: false }
    }

    /// Une réponse qui écrit (un fichier, un réglage) : au clavier seulement.
    pub fn writing(mut self) -> Self {
        self.writes = true;
        self
    }
}

/// Une question posée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Question {
    pub title: String,
    /// Le contexte, une ligne par élément.
    pub lines: Vec<String>,
    /// Les réponses ; la première est la **sûre**.
    pub replies: Vec<Reply>,
    /// La réponse proposée, surlignée à l'ouverture.
    pub proposed: usize,
}

/// L'indice de la réponse sûre.
pub const SAFE: usize = 0;

/// Ce qu'on peut faire d'une question au pied : la même chose qu'au clavier, sans les lettres.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Prev,
    Next,
    Validate,
    Safe,
}

/// Ce qu'une touche ou un switch fait à la question.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pick {
    /// La réponse surlignée change.
    Moved(usize),
    /// Cette réponse est donnée.
    Answer(usize),
    /// Une réponse qui écrit, validée au pied : refusée, la lettre au clavier la donne.
    WritesAtKeyboard,
    /// Rien : la question attend, elle n'expire jamais.
    Nothing,
}

impl Question {
    fn moved(&self, cursor: usize, down: bool) -> Pick {
        let last = self.replies.len().saturating_sub(1);
        Pick::Moved(if down { (cursor + 1).min(last) } else { cursor.saturating_sub(1) })
    }

    /// Une touche : ↑ ↓ choisissent, `Entrée` valide la réponse surlignée, `Échap` donne la sûre,
    /// la lettre d'une réponse la donne directement.
    pub fn on_key(&self, cursor: usize, key: Key) -> Pick {
        match key {
            Key::Up => self.moved(cursor, false),
            Key::Down => self.moved(cursor, true),
            Key::Enter => Pick::Answer(cursor),
            Key::Esc => Pick::Answer(SAFE),
            Key::Char(c) => match self.replies.iter().position(|r| r.letter == Some(c)) {
                Some(i) => Pick::Answer(i),
                None => Pick::Nothing,
            },
            _ => Pick::Nothing,
        }
    }

    /// Une intention au pied (① ② choisissent, ③ valide, ④ la sûre, dans la liaison du pédalier) :
    /// valider une réponse qui écrit est refusé.
    pub fn on_foot(&self, cursor: usize, c: Choice) -> Pick {
        match c {
            Choice::Prev => self.moved(cursor, false),
            Choice::Next => self.moved(cursor, true),
            Choice::Validate if self.replies.get(cursor).is_some_and(|r| r.writes) => Pick::WritesAtKeyboard,
            Choice::Validate => Pick::Answer(cursor),
            Choice::Safe => Pick::Answer(SAFE),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quit() -> Question {
        Question {
            title: "Quitter ?".into(),
            lines: vec![],
            replies: vec![
                Reply::new("Rester", None),
                Reply::new("Enregistrer puis quitter", Some('S')).writing(),
                Reply::new("Quitter sans enregistrer", Some('Q')),
            ],
            proposed: 0,
        }
    }

    #[test]
    fn au_clavier_fleches_entree_echap_et_lettres() {
        let q = quit();
        assert_eq!(q.on_key(0, Key::Down), Pick::Moved(1));
        assert_eq!(q.on_key(2, Key::Down), Pick::Moved(2), "sans boucler");
        assert_eq!(q.on_key(0, Key::Up), Pick::Moved(0));
        assert_eq!(q.on_key(1, Key::Enter), Pick::Answer(1));
        assert_eq!(q.on_key(2, Key::Esc), Pick::Answer(SAFE));
        assert_eq!(q.on_key(0, Key::Char('Q')), Pick::Answer(2));
        assert_eq!(q.on_key(0, Key::Char('x')), Pick::Nothing, "une autre touche : la question attend");
    }

    #[test]
    fn au_pied_rien_ne_s_ecrit() {
        let q = quit();
        assert_eq!(q.on_foot(0, Choice::Next), Pick::Moved(1));
        assert_eq!(q.on_foot(1, Choice::Validate), Pick::WritesAtKeyboard);
        assert_eq!(q.on_foot(2, Choice::Validate), Pick::Answer(2));
        assert_eq!(q.on_foot(2, Choice::Safe), Pick::Answer(SAFE));
    }
}
