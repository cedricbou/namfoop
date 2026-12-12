//! Les **trois espaces** de `browse` (§ 2 de `docs/design/browse-espaces.md`) : la **Bibliothèque**
//! (onglets Modèles, IR, Mélange), où l'on entend le **banc d'essai** `basse › modèle › IR` sans
//! aucun effet, la **Chaîne**, où l'on entend la chaîne éditée, et le **Set** (la vue scène,
//! `docs/design/set.md`). `1`, `2` et `3` changent d'espace, Tab et → / ← restent dans la
//! Bibliothèque.
//!
//! Trois règles tiennent tout : parcourir n'écrit jamais dans la chaîne, on sait toujours ce qu'on
//! écoute, et on ne quitte pas la chaîne pour remplir un bloc (§ 5, `picker`).

use super::chain::{Block, Leaf};
use super::*;

/// Où l'on travaille, et donc ce qu'on entend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Space {
    /// Modèles, IR, Mélange : on entend le banc d'essai.
    Library,
    /// Le synoptique et ses réglages : on entend la chaîne.
    Chain,
    /// **La vue scène** (§ 6 du mode Set) : la set list et le prompteur. On y entend la
    /// chaîne, comme dans l'espace Chaîne — un son du set *est* un preset.
    Set,
}

impl Space {
    /// Le nom de l'espace dans l'en-tête, comme cible d'un message.
    pub fn target(self) -> crate::notice::Target {
        crate::notice::Target::Space(match self {
            Space::Library => 0,
            Space::Chain => 1,
            Space::Set => 2,
        })
    }
}

/// Les trois onglets de la Bibliothèque, dans l'ordre.
pub const TABS: [Tab; 3] = [Tab::Models, Tab::Irs, Tab::Blend];

impl State {
    /// Change d'espace (`1` / `2` / `3`) : l'écoute suit, avec le fondu habituel. L'espace où l'on
    /// est déjà : sans effet, son nom s'allume dans l'en-tête.
    pub(super) fn go_to(&mut self, space: Space) -> Action {
        if self.space == space {
            self.message.flash(crate::notice::Tone::Bump, space.target(), self.now);
            return Action::None;
        }
        self.space = space;
        if space == Space::Set {
            // le curseur vise d'emblée le morceau joué : on arrive sur scène, pas en haut de liste
            if let Some(s) = self.set.as_mut() {
                s.cursor = s.at.map(|(i, _)| i).unwrap_or(0);
            }
        }
        self.filtering = false;
        self.pending = None;
        self.fx_due = None;
        self.message.clear();
        self.play()
    }

    /// Onglet voisin de la Bibliothèque (`dir` ±1) ; `wrap` : du dernier au premier (Tab).
    /// Les flèches ne mènent plus à la Chaîne (§ 2).
    pub(super) fn switch_tab(&mut self, dir: isize, wrap: bool) {
        let i = TABS.iter().position(|t| *t == self.tab).unwrap_or(0) as isize + dir;
        let n = TABS.len() as isize;
        let next = if wrap {
            i.rem_euclid(n)
        } else if (0..n).contains(&i) {
            i
        } else {
            if i >= n {
                self.message.legacy("→ ne va pas plus loin : 2 pour la Chaîne".into());
            }
            return;
        };
        self.tab = TABS[next as usize];
        self.filter.clear();
        self.pending = None;
    }

    /// Le banc d'essai au lancement : si la chaîne de départ contient un bloc `nam` (et un `ir`),
    /// c'est ce modèle et cette IR qu'on entend d'abord (§ 2).
    pub fn start_bench_from_chain(&mut self) {
        if let Some(Leaf::Nam { model: Some(m), .. }) =
            self.fx.chain.first(true).and_then(|c| self.fx.chain.leaf(c))
        {
            self.model = Some(*m);
            self.cursor[0] =
                self.model_list().iter().position(|r| *r == ModelRow::Model(*m)).unwrap_or(self.cursor[0]);
        }
        if let Some(Leaf::Ir { ir, .. }) = self.fx.chain.first(false).and_then(|c| self.fx.chain.leaf(c)) {
            self.ir = *ir;
        }
    }

    /// Ce que le **banc** fait entendre, en clair : `basse › modèle › IR` (A/B compris).
    pub fn heard_bench(&self) -> String {
        let mut p = vec!["basse".to_string()];
        let m = self.effective_model();
        p.push(match m {
            Some(m) => self.models[m].label.clone(),
            None => "(son direct)".into(),
        });
        if m.is_some_and(|m| self.models[m].needs == NeedsIr::No) {
            p.push("(baffle inclus)".into());
        } else if self.bypass {
            p.push("(IR coupée)".into());
        } else {
            match self.effective_ir() {
                IrChoice::Item(i) => p.push(format!("IR {}", self.irs[i].label)),
                IrChoice::Blend => p.push(format!("mélange de {} IR", self.blend.len())),
                IrChoice::None => {}
            }
        }
        p.join(" › ")
    }

    /// La **chaîne** en une ligne (essai du sélecteur compris) : les blocs audibles, un parallèle
    /// entre `◆[ … | … ]`. `(vide)` quand il n'y a rien.
    pub fn chain_text(&self) -> String {
        self.chain_line(&self.shown_chain())
    }

    /// La chaîne écoutée en une ligne **sans les réglages des blocs** (`comp`, et non `comp 4:1`) :
    /// la ligne d'écoute de la vue de jeu, où l'on ne règle rien (`regles-interface.md` § 8).
    pub fn chain_names(&self) -> String {
        self.chain_line_by(&self.shown_chain(), true)
    }

    /// Une chaîne en une ligne (la chaîne écoutée, ou celle d'un preset de la banque).
    pub fn chain_line(&self, c: &chain::Chain) -> String {
        self.chain_line_by(c, false)
    }

    /// Une chaîne en une ligne ; `bare` : les effets par leur seul nom.
    fn chain_line_by(&self, c: &chain::Chain, bare: bool) -> String {
        let audible = |l: &Leaf| l.on() && !(self.fx.bypass_all && matches!(l, Leaf::Fx(_)));
        let label = |l: &Leaf| match l {
            Leaf::Fx(s) if bare => s.spec.kind().to_string(),
            _ => self.leaf_label(l),
        };
        let parts: Vec<String> = c
            .blocks
            .iter()
            .filter_map(|b| match b {
                Block::Leaf(l) => audible(l).then(|| label(l)),
                Block::Split(s) => {
                    let branches: Vec<String> = s
                        .branches
                        .iter()
                        .map(|br| {
                            let v: Vec<String> = br.blocks.iter().filter(|l| audible(l)).map(label).collect();
                            if v.is_empty() {
                                "direct".to_string()
                            } else {
                                v.join(" › ")
                            }
                        })
                        .collect();
                    Some(format!("◆[ {} ]", branches.join(" | ")))
                }
            })
            .collect();
        if parts.is_empty() {
            "(vide)".into()
        } else {
            parts.join(" › ")
        }
    }

    /// Un modèle (ou une IR) de la bibliothèque est-il utilisé par la chaîne ? La liste le marque
    /// d'un `●` vert : c'est un rappel, le curseur n'y touche pas (§ 3).
    pub fn used_by_chain(&self, nam: bool, index: usize) -> bool {
        self.fx.chain.leaves().any(|l| match l {
            Leaf::Nam { model, .. } => nam && *model == Some(index),
            Leaf::Ir { ir, .. } => !nam && *ir == IrChoice::Item(index),
            Leaf::Fx(_) => false,
        })
    }
}

#[cfg(test)]
mod tests;
