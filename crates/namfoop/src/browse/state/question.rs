//! **Les questions de `browse`** (`docs/design/pilotage-au-pied.md` § 8) : « Quitter ? », sa
//! variante quand la chaîne est vide, « Quitter la scène ? » et « Retirer « … » du set ? ». Elles
//! ont toutes la forme unique de [`crate::question`] : les mêmes touches, les mêmes switchs, le
//! même dessin.
//!
//! Le **sujet** de la question reste l'état qui l'ouvre (`confirm_quit`, la confirmation du retrait
//! dans l'édition d'un set) ; une réponse est rejouée comme la touche que la fenêtre traitait, si
//! bien que ce que fait chaque réponse n'a pas changé d'endroit.

use super::{Action, State};
use crate::question::{Pick, Question, Reply};
use crate::tui::Key;

/// Quelle question est posée.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ask {
    Quit,
    /// « Quitter ? » alors que la chaîne est vide et que le banc joue un son.
    QuitEmpty,
    StageQuit,
    RemoveSong,
}

impl State {
    /// La question posée, s'il y en a une.
    pub fn asked(&self) -> Option<(Ask, Question)> {
        if self.confirm_quit && self.locked {
            return Some((
                Ask::StageQuit,
                Question {
                    title: "Quitter la scène ?".into(),
                    lines: vec!["Le set joue.".into()],
                    replies: vec![Reply::new("Rester", None), Reply::new("Quitter la scène", Some('Q'))],
                    proposed: 0,
                },
            ));
        }
        if self.confirm_quit {
            let unsaved = self.unsaved();
            let mut lines: Vec<String> = Vec::new();
            let empty = self.empty_chain_warning();
            if let Some(what) = &empty {
                lines.push(format!("Tu écoutes au banc {what}, mais ce son n'est pas dans la chaîne :"));
                lines.push("la commande affichée en quittant ne le jouera pas.".into());
            }
            if !unsaved.is_empty() {
                lines.push("Ceci n'est pas enregistré :".into());
                lines.extend(unsaved.iter().map(|u| format!("  ● {u}")));
            }
            return Some(if empty.is_some() {
                (
                    Ask::QuitEmpty,
                    Question {
                        title: "Quitter ?".into(),
                        lines,
                        replies: vec![
                            Reply::new("Rester", None),
                            Reply::new("Mettre le son du banc dans la chaîne et rester", None),
                            Reply::new("Quitter quand même", Some('Q')),
                        ],
                        proposed: 1,
                    },
                )
            } else {
                let mut replies = vec![Reply::new("Rester", None)];
                if !self.fx.chain.is_empty() {
                    replies.push(Reply::new("Enregistrer puis quitter", Some('S')).writing());
                }
                replies.push(Reply::new("Quitter sans enregistrer", Some('Q')));
                (Ask::Quit, Question { title: "Quitter ?".into(), lines, replies, proposed: 0 })
            });
        }
        let e = self.set_edit.as_ref().filter(|e| e.confirm_remove)?;
        let who = self
            .set
            .as_ref()
            .and_then(|x| x.spec.songs.get(e.aim.song()))
            .map(|x| x.label().to_string())
            .unwrap_or_default();
        Some((
            Ask::RemoveSong,
            Question {
                title: format!("Retirer « {who} » du set ?"),
                lines: Vec::new(),
                replies: vec![
                    Reply::new("Garder", None),
                    Reply::new(format!("Retirer « {who} »"), Some('X')),
                ],
                proposed: 0,
            },
        ))
    }

    /// La réponse surlignée.
    pub fn question_cursor(&self) -> usize {
        self.question_cursor.or_else(|| self.asked().map(|(_, q)| q.proposed)).unwrap_or(0)
    }

    /// Une touche pendant une question.
    pub(super) fn question_key(&mut self, key: Key) -> Action {
        let Some((_, q)) = self.asked() else { return Action::None };
        // toute autre touche donne la réponse sûre, comme ces fenêtres l'ont toujours fait : au
        // clavier, la forme unique ne change que ↑ ↓, qui choisissent
        let pick = match q.on_key(self.question_cursor(), key) {
            Pick::Nothing => Pick::Answer(crate::question::SAFE),
            p => p,
        };
        self.question_pick(pick)
    }

    /// Une intention au pied pendant une question.
    pub(super) fn question_foot(&mut self, c: crate::question::Choice) -> Action {
        let Some((_, q)) = self.asked() else { return Action::None };
        let pick = q.on_foot(self.question_cursor(), c);
        self.question_pick(pick)
    }

    /// Un automatisme passe toujours (§ 1, règle 4) : la question se referme avec sa réponse sûre.
    pub(super) fn dismiss_question(&mut self) {
        if self.asked().is_some() {
            self.question_pick(Pick::Answer(crate::question::SAFE));
        }
    }

    fn question_pick(&mut self, pick: Pick) -> Action {
        let Some((ask, q)) = self.asked() else { return Action::None };
        match pick {
            Pick::Moved(i) => {
                self.question_cursor = Some(i);
                Action::None
            }
            Pick::Nothing => Action::None,
            Pick::WritesAtKeyboard => {
                let letter = q.replies[self.question_cursor()].letter.map(String::from).unwrap_or_default();
                self.message = Some(format!("au pied, rien ne s'écrit : {letter} au clavier"));
                Action::None
            }
            Pick::Answer(i) => {
                self.question_cursor = None;
                // la touche que la fenêtre traitait pour cette réponse
                let letter = q.replies.get(i).and_then(|r| r.letter);
                let key = match (ask, i) {
                    (_, 0) => Key::Esc,
                    (Ask::QuitEmpty, 1) => Key::Enter,
                    _ => letter.map_or(Key::Esc, Key::Char),
                };
                match ask {
                    Ask::Quit | Ask::QuitEmpty => self.confirm_quit_key(key),
                    Ask::StageQuit => self.locked_key(key),
                    Ask::RemoveSong => self.set_remove_key(key),
                }
            }
        }
    }
}
