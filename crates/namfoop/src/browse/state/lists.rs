//! Les listes des onglets Modèles et IR : filtre par mots, lignes affichées, et les IR conseillées
//! pour le modèle en cours d'abord.

use library::recommend::NeedsIr;

use super::{IrRow, Item, ModelRow, State};

fn matches(item: &Item, words: &[String]) -> bool {
    let hay = format!("{} {} {}", item.id, item.label, item.pack).to_lowercase();
    words.iter().all(|w| hay.contains(w))
}

impl State {
    fn words(&self) -> Vec<String> {
        self.filter.to_lowercase().split_whitespace().map(String::from).collect()
    }

    /// Modèles visibles (index dans `models`).
    pub fn model_rows(&self) -> Vec<usize> {
        let w = self.words();
        (0..self.models.len()).filter(|&i| matches(&self.models[i], &w)).collect()
    }

    /// Lignes de l'onglet Modèles : « son direct (DI) » (sans filtre), puis les modèles visibles.
    pub fn model_list(&self) -> Vec<ModelRow> {
        let mut rows = Vec::new();
        if self.filter.trim().is_empty() {
            rows.push(ModelRow::Direct);
        }
        rows.extend(self.model_rows().into_iter().map(ModelRow::Model));
        rows
    }

    /// Modèle sous le curseur de l'onglet Modèles (aucun sur la ligne « son direct »).
    pub fn model_at_cursor(&self) -> Option<usize> {
        match self.model_list().get(self.cursor()) {
            Some(ModelRow::Model(m)) => Some(*m),
            _ => None,
        }
    }

    /// Lignes de l'onglet IR : « aucune IR », les conseillées pour le modèle courant, puis le reste.
    pub fn ir_rows(&self) -> Vec<IrRow> {
        let w = self.words();
        let rec: Vec<usize> = self
            .model
            .filter(|&m| self.models[m].needs != NeedsIr::No)
            .map(|m| self.models[m].recommended.iter().copied().take(5).collect())
            .unwrap_or_default();
        let mut rows = Vec::new();
        if w.is_empty() {
            rows.push(IrRow::NoIr);
        }
        rows.extend(
            rec.iter()
                .filter(|&&i| matches(&self.irs[i], &w))
                .map(|&index| IrRow::Ir { index, recommended: true }),
        );
        rows.extend(
            (0..self.irs.len())
                .filter(|i| !rec.contains(i) && matches(&self.irs[*i], &w))
                .map(|index| IrRow::Ir { index, recommended: false }),
        );
        rows
    }
}

/// **Une page** de liste : ce que PgUp / PgDn sautent dans la Bibliothèque, et 1 tenu / 2 tenu
/// au pied, dans la Bibliothèque comme dans la banque de la Chaîne.
pub const PAGE: usize = 10;

/// La ligne où arrive un saut de page depuis `at` dans une liste de `n` lignes : une page plus
/// loin, arrêtée au bout ; depuis le bout, l'autre bout — **la liste boucle** sans sauter ses
/// dernières lignes. Hors de la liste (`None`), on y entre par le bout qui va dans le sens.
pub(super) fn page_target(at: Option<usize>, n: usize, down: bool) -> usize {
    let last = n.saturating_sub(1);
    match at {
        None if down => 0,
        None => last,
        Some(i) if down && i >= last => 0,
        Some(i) if down => (i + PAGE).min(last),
        Some(0) => last,
        Some(i) => i.saturating_sub(PAGE),
    }
}

impl State {
    /// **① ② dans la Bibliothèque**, et PgUp / PgDn au clavier : la ligne d'avant ou d'après,
    /// entendue après le délai d'écoute, comme ↑ ↓ — mais la liste boucle. `page` : 1 tenu /
    /// 2 tenu, Début / Fin au clavier, une page.
    pub(super) fn foot_line(&mut self, down: bool, page: bool) -> super::Action {
        let n = self.row_count();
        if n == 0 {
            self.message = Some("rien ne correspond au filtre : / au clavier pour le changer".into());
            return super::Action::None;
        }
        let at = self.cursor();
        let to = if page {
            page_target(Some(at), n, down)
        } else if down {
            (at + 1) % n
        } else {
            (at + n - 1) % n
        };
        let back = self.tuner.is_some();
        self.set_cursor(to);
        let back = if back { " · son rendu" } else { "" };
        let filter = match self.filter.trim() {
            "" => String::new(),
            f => format!(" · filtre « {f} »"),
        };
        self.message = Some(format!("{}/{n}{filter}{back}", to + 1));
        super::Action::None
    }
}

#[cfg(test)]
mod page_tests {
    use super::page_target;

    #[test]
    fn une_page_s_arrete_au_bout_puis_boucle() {
        assert_eq!(page_target(Some(3), 25, true), 13);
        assert_eq!(page_target(Some(20), 25, true), 24, "arrêtée au bout");
        assert_eq!(page_target(Some(24), 25, true), 0, "du bout, l'autre bout");
        assert_eq!(page_target(Some(4), 25, false), 0);
        assert_eq!(page_target(Some(0), 25, false), 24);
        assert_eq!(page_target(None, 25, true), 0);
        assert_eq!(page_target(None, 25, false), 24);
    }
}
