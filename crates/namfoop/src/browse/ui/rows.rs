//! Une ligne de modèle, une ligne d'IR : le même dessin dans les listes de la Bibliothèque et dans
//! le sélecteur de la Chaîne (§ 5 de `docs/design/browse-espaces.md`). Seules la **marque** de la
//! colonne de gauche et la **queue** (ce qui suit le nom) changent d'un endroit à l'autre.

use super::*;
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Largeur d'une colonne de noms : le plus long, borné.
pub(super) fn label_width(labels: impl Iterator<Item = usize>, max: usize) -> usize {
    labels.max().unwrap_or(0).min(max)
}

/// La bibliothèque n'a aucun modèle (`nam`) ou aucune IR : ce qui manque, et l'action qui le
/// remplit (`regles-interface.md` § 6). `q` en fait partie : la bibliothèque se lit à l'ouverture.
/// `action` : le style de l'action, qui s'allume dans le sélecteur.
///
/// Sans modèle **ni** IR, les sons sont peut-être ailleurs : deux lignes de plus disent comment
/// choisir un autre dossier, et lequel a été lu. Le chemin se replie dans `width` colonnes au lieu
/// d'être coupé, et vient en dernier : si long soit-il, il ne chasse pas la consigne.
pub(super) fn no_sound(s: &State, nam: bool, action: Style, width: usize) -> Vec<Line<'static>> {
    let missing = if nam { "   Aucun modèle · " } else { "   Aucune IR · " };
    let mut lines = vec![Line::from(vec![
        Span::raw(missing),
        Span::styled("q quitter, puis namfoop import <zip>", action),
    ])];
    let Some(dir) = s.library.as_ref().filter(|_| s.models.is_empty() && s.irs.is_empty()) else {
        return lines;
    };
    let dim = Style::new().fg(theme::dim());
    lines.push(Line::from(vec![
        Span::raw("   Sons ailleurs · "),
        Span::styled("namfoop browse --library <dossier>", dim),
    ]));
    const READ: &str = "   Dossier lu · ";
    let margin = READ.width();
    for (i, part) in fold(&dir.display().to_string(), width.saturating_sub(margin)).into_iter().enumerate() {
        let head = if i == 0 { READ.to_string() } else { " ".repeat(margin) };
        lines.push(Line::from(vec![Span::raw(head), Span::raw(part)]));
    }
    lines
}

/// Le texte en morceaux d'au plus `width` colonnes, sans rien en perdre.
fn fold(text: &str, width: usize) -> Vec<String> {
    let mut parts = vec![String::new()];
    let mut used = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if used + w > width && used > 0 {
            parts.push(String::new());
            used = 0;
        }
        parts.last_mut().expect("jamais vide").push(c);
        used += w;
    }
    parts
}

/// Ligne d'un modèle : identifiant, badge IR, marque, nom, queue, mini-spectre, grain, étiquettes,
/// type de capture et pack.
pub(super) fn model_line(
    s: &State,
    idx: usize,
    on_cursor: bool,
    mark: Span<'static>,
    label_w: usize,
    tail: Vec<Span<'static>>,
) -> Line<'static> {
    let m = &s.models[idx];
    let mut spans = vec![
        cursor_span(on_cursor),
        Span::styled(format!("{:<6}", m.id), Style::new().fg(theme::dim())),
        badge(m.needs),
        mark,
        Span::raw(format!("{:<w$}", m.label, w = label_w)),
    ];
    spans.extend(tail);
    if let Some(d) = &m.profile {
        spans.push(Span::styled(format!("  {}", d.spark), Style::new().fg(theme::curve())));
        if let Some(g) = &d.grain {
            spans.push(Span::styled(format!("  {g}"), grain_style(g, s)));
        }
        spans.push(Span::raw(format!("  {}", d.tags.join(", "))));
    }
    spans.push(Span::styled(format!("  {}  [{}]", m.detail, m.pack), Style::new().fg(theme::dim())));
    Line::from(spans)
}

/// Ligne d'une IR (ou d'un mélange enregistré) : identifiant, marque, nom, queue, mini-spectre,
/// étiquettes, pack, et sa part du mélange en cours s'il y en a une.
pub(super) fn ir_line(
    s: &State,
    idx: usize,
    on_cursor: bool,
    mark: Span<'static>,
    label_w: usize,
    tail: Vec<Span<'static>>,
) -> Line<'static> {
    let it = &s.irs[idx];
    let mut spans = vec![
        cursor_span(on_cursor),
        Span::styled(format!("{:<6}", it.id), Style::new().fg(theme::dim())),
        mark,
        Span::raw(format!("{:<w$}", it.label, w = label_w)),
    ];
    spans.extend(tail);
    if let Some(d) = &it.profile {
        spans.push(Span::styled(format!("  {}", d.spark), Style::new().fg(theme::curve())));
        spans.push(Span::raw(format!("  {}", d.tags.join(", "))));
    }
    spans.push(Span::styled(format!("  [{}]", it.pack), Style::new().fg(theme::dim())));
    if let Some(p) = s.blend.iter().find(|p| p.ir == idx) {
        spans.push(Span::styled(
            format!(
                "  [mélange {}{}]",
                crate::num::db_signed(p.gain_db, 0),
                if p.invert { " ø" } else { "" }
            ),
            Style::new().fg(theme::blend()),
        ));
    }
    Line::from(spans)
}
