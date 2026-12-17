//! Le panneau sous le synoptique quand le curseur est sur un bloc `nam` / `ir` : son **contenu en
//! entier** (ce que l'étiquette tronquée du synoptique ne peut pas montrer), et le **sélecteur**
//! une fois Entrée tapée (§ 5 de `docs/design/browse-espaces.md`).

use super::rows;
use super::*;
use crate::browse::state::chain::{Leaf, Mode, Spot};
use crate::notice::Target;

/// Le contenu du bloc `nam` / `ir` sous le curseur, en entier — ou, sur la **sortie** d'un
/// parallèle, ce qu'elle somme. `None` : il y a des réglages à montrer à la place.
pub(super) fn block_info(s: &State) -> Option<Vec<Line<'static>>> {
    let dim = Style::new().fg(theme::dim());
    let amp = theme::amp();
    if s.fx.chain.spot(s.fx.cursor) == Spot::Merge {
        let sp = s.fx.chain.split_at(s.fx.cursor.top())?;
        let gains: Vec<String> = (0..sp.branches.len())
            .map(|k| format!("{} {}", sp.branch_label(k), sp.branches[k].gain_text()))
            .collect();
        return Some(vec![
            Line::from(vec![
                Span::styled(" ◇ ", Style::new().fg(theme::split())),
                Span::styled(
                    format!("somme · {}", if sp.mode == Mode::Bands { "bandes" } else { "copie" }),
                    dim,
                ),
            ]),
            Line::styled(format!(" {}", gains.join("  ·  ")), theme::branch()),
        ]);
    }
    match s.fx.chain.leaf(s.fx.cursor)? {
        Leaf::Nam { model, .. } => {
            let mut lines = Vec::new();
            match model {
                Some(m) => {
                    let it = &s.models[*m];
                    lines.push(Line::from(vec![
                        Span::styled(format!(" {}", it.label), amp),
                        Span::styled(format!("   [{}]", it.pack), dim),
                    ]));
                    let mut second =
                        vec![Span::styled(format!(" {}", it.id), dim), Span::raw("  "), badge(it.needs)];
                    if let Some(d) = &it.profile {
                        second.push(Span::styled(format!(" {}", d.spark), Style::new().fg(theme::curve())));
                        if let Some(g) = &d.grain {
                            second.push(Span::styled(format!("  {g}"), grain_style(g, s)));
                        }
                    }
                    second.push(Span::styled(format!("  {}", it.detail), dim));
                    lines.push(Line::from(second));
                }
                None => lines.push(Line::styled(" Aucun modèle", dim)),
            }
            Some(lines)
        }
        Leaf::Ir { ir, .. } => {
            let mut lines = Vec::new();
            match ir {
                IrChoice::Item(i) => {
                    let it = &s.irs[*i];
                    lines.push(Line::from(vec![
                        Span::styled(format!(" {}", it.label), amp),
                        Span::styled(format!("   [{}]", it.pack), dim),
                    ]));
                    let mut second = vec![Span::styled(format!(" {}", it.id), dim)];
                    if let Some(d) = &it.profile {
                        second.push(Span::styled(format!("  {}", d.spark), Style::new().fg(theme::curve())));
                        second.push(Span::raw(format!("  {}", d.tags.join(", "))));
                    }
                    lines.push(Line::from(second));
                }
                IrChoice::Blend => lines.push(Line::from(Span::styled(
                    format!(" mélange de {} IR (onglet Mélange)", s.blend.len()),
                    amp,
                ))),
                IrChoice::None => lines.push(Line::styled(" Aucune IR", dim)),
            }
            Some(lines)
        }
        Leaf::Fx(_) => None,
    }
}

/// **Le titre du sélecteur** : `Modèle` ou `IR`, la branche, et `BLOC SEUL` pendant l'écoute isolée.
/// Il est la cible d'une touche que le sélecteur ne prend pas.
pub(super) fn picker_title(s: &State) -> Line<'static> {
    let (what, branch) = s.pick_title();
    let edit = Style::new().fg(theme::edit());
    let lit =
        crate::notice::ui::style(&s.message, s.now(), &[Target::Title], edit.add_modifier(Modifier::BOLD));
    let mut spans = vec![Span::raw(" "), Span::styled(what, lit), Span::styled(branch, edit), Span::raw(" ")];
    if s.picker.as_ref().is_some_and(|p| p.iso) {
        spans.push(Span::styled(
            " BLOC SEUL ",
            Style::new().fg(theme::on_accent()).bg(theme::edit()).add_modifier(Modifier::BOLD),
        ));
        spans.push(Span::raw(" "));
    }
    Line::from(spans)
}

/// Les lignes du sélecteur : le filtre quand on filtre, puis la liste (même dessin que dans la
/// Bibliothèque), avec `♪` sur ce qu'on entend et `B` en aplat sur l'actuel (§ 14).
pub(super) fn picker_lines(s: &State, height: usize) -> Vec<Line<'static>> {
    let Some(p) = s.picker.as_ref() else { return Vec::new() };
    let list = s.pick_rows();
    let cur = s.pick_cursor();
    let mut lines = Vec::new();
    if p.filtering || !p.filter.is_empty() {
        let filter =
            crate::notice::ui::style(&s.message, s.now(), &[Target::Filter], Style::new().fg(theme::dim()));
        lines.push(Line::from(vec![
            Span::styled(" filtre ", filter),
            Span::styled(
                format!("{}{}", p.filter, if p.filtering { "▏" } else { "" }),
                Style::new().fg(theme::typed()),
            ),
        ]));
    }
    if list.is_empty() && p.filter.is_empty() {
        let empty =
            crate::notice::ui::style(&s.message, s.now(), &[Target::Empty], Style::new().fg(theme::dim()));
        lines.push(Line::styled(if p.nam { "   Aucun modèle" } else { "   Aucune IR" }, empty));
        return lines;
    }
    let label_w = rows::label_width(
        list.iter().map(|r| {
            let it = if p.nam { &s.models[r.index] } else { &s.irs[r.index] };
            it.label.chars().count()
        }),
        36,
    );
    let shown = window(list.len(), cur, height.max(1));
    let rest = list.len() - shown.end;
    for i in shown {
        let row = list[i];
        let mut tail = Vec::new();
        if p.heard() == Some(row.index) {
            tail.push(Span::styled("  ♪", Style::new().fg(theme::ok()).add_modifier(Modifier::BOLD)));
        }
        if p.current == Some(row.index) {
            tail.push(Span::raw("  "));
            tail.push(Span::styled(
                "B",
                Style::new().fg(theme::on_accent()).bg(theme::reference_b()).add_modifier(Modifier::BOLD),
            ));
        }
        lines.push(if p.nam {
            let mark = if s.models[row.index].corrected() {
                Span::styled("✎", Style::new().fg(theme::corrected()))
            } else {
                Span::raw(" ")
            };
            rows::model_line(s, row.index, i == cur, mark, label_w, tail)
        } else {
            let mark = if row.recommended {
                Span::styled(" ★ ", Style::new().fg(theme::recommended()))
            } else if row.blend {
                Span::styled(" ≡ ", Style::new().fg(theme::blend()))
            } else {
                Span::raw("   ")
            };
            rows::ir_line(s, row.index, i == cur, mark, label_w, tail)
        });
    }
    if rest > 0 {
        lines.push(Line::styled(format!("   … {rest} de plus"), Style::new().fg(theme::dim())));
    }
    lines
}
