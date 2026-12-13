//! Espace **Chaîne** : le **synoptique** de la chaîne (l'éditeur, `ui::synoptic`), les **réglages** de
//! l'élément sous le curseur — ou son contenu et le sélecteur pour un bloc `nam` / `ir`
//! (`ui::picker`) —, le TOML du preset que `t` déplie, et la fenêtre du **catalogue** quand on
//! ajoute un bloc (`a` / `i`). Plages, unités et aides viennent de `ParamInfo`.

use crate::theme;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph, Wrap};
use ratatui::Frame;

use super::super::state::chain::{Leaf, Spot};
use super::super::state::fx::FxFocus;
use super::super::state::State;
use super::{cursor_span, synoptic};
use crate::notice::{self, Target};
use crate::tui::Key;

const BAR: usize = 20;

pub fn render_fx(s: &State, f: &mut Frame, area: Rect) {
    // le sélecteur prend toute la hauteur qui reste sous le synoptique (4 lignes de liste au
    // moins, § 7) ; sinon, les réglages, et le TOML du preset quand `t` le déplie
    let toml = if s.show_toml { 8 } else { 0 };
    let [chain, params, below] = if s.picker.is_some() {
        let syn = synoptic::height(s).min(area.height / 2).max(3) + 2;
        Layout::vertical([Constraint::Length(syn), Constraint::Min(7), Constraint::Length(0)]).areas(area)
    } else {
        Layout::vertical([Constraint::Min(6), Constraint::Length(9), Constraint::Length(toml)]).areas(area)
    };

    // --- le synoptique, qui est l'éditeur ---
    let syn = synoptic::build(s);
    let inner = chain.width.saturating_sub(2) as usize;
    let scroll = syn.scroll_for(inner);
    let mut lines = syn.lines(inner, scroll);
    if s.fx.chain.is_empty() {
        // l'écran vide dit ce qui manque, et l'action qui le remplit (§ 6)
        let empty = notice::ui::style(&s.message, s.now(), &[Target::Empty], Style::new().fg(theme::dim()));
        let row = lines.pop().unwrap_or_default();
        lines = vec![
            Line::raw(""),
            Line::from(vec![Span::raw("   Chaîne vide · "), Span::styled("a ajouter un bloc", empty)]),
            Line::raw(""),
            row,
        ];
    }
    if scroll > 0 {
        lines.push(Line::styled(
            format!(" ← {scroll} colonnes à gauche (terminal étroit)"),
            Style::new().fg(theme::dim()),
        ));
    }
    let head = match &s.place {
        // mode pose : le cadre dit ce qu'on place (§ 4)
        Some(p) => format!("Chaîne · où poser {} ?", p.label),
        None => synoptic::title(&s.fx.chain),
    };
    // on arrive ici depuis l'espace Set (`2`) : modifier ce son, c'est modifier son preset, donc
    // **tous** les morceaux du set qui s'en servent. `S` enregistre partout (§ 8).
    let head = match s.set_preset_note() {
        Some(note) if s.place.is_none() => format!("{head} · {note}"),
        _ => head,
    };
    let mut corner = vec![Span::raw(" ")];
    corner.extend(synoptic::corner(s));
    corner.push(Span::raw(" "));
    let block = Block::bordered()
        .title(title(&head, s.fx.focus == FxFocus::Chain))
        .title(Line::from(corner).right_aligned());
    f.render_widget(Paragraph::new(lines).block(block), chain);

    // --- le panneau du bas : le sélecteur, le contenu du bloc, ou les réglages ---
    render_panel(s, f, params);
    if s.show_toml && s.picker.is_none() {
        render_toml(s, f, below);
    }

    // --- la fenêtre du catalogue, par-dessus tout l'écran : **toujours** dessinée quand elle est
    // ouverte, quel que soit le panneau du bas — un `return` plus haut la ferait disparaître sur
    // un bloc nam / ir
    if s.fx.catalog.is_some() {
        render_catalog(s, f.area(), f);
    }
}

/// Le titre d'un panneau : son nom, puis ses comptes en gris (`parallèle · 2 branches sur 4`).
fn title(text: &str, active: bool) -> Line<'static> {
    let (name, counts) = match text.split_once(" · ") {
        Some((name, rest)) => (name.to_string(), format!(" · {rest}")),
        None => (text.to_string(), String::new()),
    };
    if name.is_empty() {
        return Line::raw("");
    }
    let style = if active {
        Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)
    } else {
        Style::new().fg(theme::text())
    };
    Line::from(vec![
        Span::styled(format!(" {name}"), style),
        Span::styled(format!("{counts} "), Style::new().fg(theme::dim())),
    ])
}

/// Barre de position d'un réglage dans sa plage.
fn bar(frac: f32) -> String {
    let n = (frac.clamp(0.0, 1.0) * BAR as f32).round() as usize;
    format!("{}{}", "█".repeat(n), "·".repeat(BAR - n))
}

/// Le panneau sous le synoptique : le sélecteur sur place (§ 5), le contenu entier du bloc `nam` /
/// `ir` sous le curseur, ou les réglages de l'effet.
fn render_panel(s: &State, f: &mut Frame, params: Rect) {
    if s.picker.is_some() {
        // le panneau Spectre à droite de la liste, si le terminal est assez large (§ 5)
        let (list, spectrum) = if params.width >= super::SPECTRUM_MIN_WIDTH {
            let [a, b] =
                Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).areas(params);
            (a, Some(b))
        } else {
            (params, None)
        };
        let inner = list.height.saturating_sub(3) as usize; // bordures + ligne de filtre
        let lines = super::picker::picker_lines(s, inner);
        f.render_widget(
            Paragraph::new(lines).block(
                Block::bordered()
                    .border_style(Style::new().fg(theme::edit()))
                    .title(super::picker::picker_title(s)),
            ),
            list,
        );
        if let Some(area) = spectrum {
            super::spectrum::render_picker_spectrum(s, f, area);
        }
        return;
    }

    // --- le contenu du bloc `nam` / `ir` sous le curseur, ou les réglages de l'effet ---
    if let Some(lines) = super::picker::block_info(s) {
        f.render_widget(
            Paragraph::new(lines).block(Block::bordered().title(title(&s.fields_title(), false))),
            params,
        );
        return;
    }
    let fields = s.fields();
    let focus = s.fx.focus == FxFocus::Params;
    let mut lines: Vec<Line> = Vec::new();
    for (k, field) in fields.iter().enumerate() {
        let on = focus && k == s.fx.param;
        let (value, frac) = s.field_value(*field);
        // la valeur du réglage visé est la cible de ce qu'on y change
        let targets: &[Target] = if on { &[Target::Value] } else { &[] };
        let mut row = vec![
            cursor_span(on),
            Span::raw(format!("{:<10}", field.name())),
            Span::styled(bar(frac), Style::new().fg(if on { theme::gauge_on() } else { theme::gauge_off() })),
            Span::raw(" "),
            Span::styled(
                format!("{value:>9}"),
                notice::ui::style(&s.message, s.now(), targets, Style::new()),
            ),
        ];
        // un `gain` que l'alignement sur le DI annule : un état, à côté de sa valeur (§ 14)
        if s.gain_cancelled_by_alignment() {
            row.push(Span::styled("  ! aligné sur le DI", Style::new().fg(theme::warn())));
        }
        lines.push(Line::from(row));
    }
    // la ligne grise qui explique le réglage visé
    if let Some(field) = fields.get(s.fx.param) {
        lines.push(Line::styled(format!("   {}", s.field_help(*field)), Style::new().fg(theme::dim())));
    }
    f.render_widget(
        Paragraph::new(lines).block(Block::bordered().title(title(&s.fields_title(), focus))),
        params,
    );
}

/// Le TOML du preset, que `t` déplie sous les réglages.
fn render_toml(s: &State, f: &mut Frame, area: Rect) {
    let text = match s.preset_toml() {
        Ok(t) => t,
        Err(e) => format!("# {e}"),
    };
    f.render_widget(
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .block(Block::bordered().title(title("Preset · TOML", false))),
        area,
    );
}

/// **La fenêtre du catalogue** : titrée du geste et du lieu (`Ajouter après chorus`), le filtre, une
/// ligne par bloc avec sa description (§ 14).
fn render_catalog(s: &State, body: Rect, f: &mut Frame) {
    let Some(c) = s.fx.catalog.as_ref() else { return };
    let visible = c.visible();
    let filter = notice::ui::style(&s.message, s.now(), &[Target::Filter], Style::new().fg(theme::dim()));
    let mut lines = vec![Line::from(vec![
        Span::styled(" filtre ", filter),
        Span::styled(format!("{}▏", c.filter), Style::new().fg(theme::typed())),
    ])];
    // la liste défile si le terminal est petit : l'entrée choisie reste visible
    let cur = c.cursor.min(visible.len().saturating_sub(1));
    let shown = super::window(visible.len(), cur, (body.height as usize).saturating_sub(4).max(1));
    let rest = visible.len() - shown.end;
    for i in shown {
        let e = &visible[i];
        let on = i == cur;
        lines.push(Line::from(vec![
            cursor_span(on),
            Span::styled(
                format!("{:<10}", e.kind),
                if on { Style::new().fg(theme::on_accent()).bg(theme::key()) } else { Style::new() },
            ),
            Span::styled(format!(" {}", e.help), Style::new().fg(theme::dim())),
        ]));
    }
    if rest > 0 {
        lines.push(Line::styled(format!("   … {rest} de plus"), Style::new().fg(theme::dim())));
    }
    let head = catalog_title(s, c.before);
    let w = (lines.iter().map(|l| l.width()).max().unwrap_or(40).max(head.chars().count() + 2) as u16 + 4)
        .min(body.width);
    let h = (lines.len() as u16 + 2).min(body.height);
    let area = Rect {
        x: body.x + (body.width.saturating_sub(w)) / 2,
        y: body.y + (body.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, area);
    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .border_style(Style::new().fg(theme::key()))
                .title(title(&head, true))
                .style(Style::new().bg(theme::popup_bg())),
        ),
        area,
    );
}

/// Le titre du catalogue : le geste et le lieu, d'après ce que vise le curseur.
fn catalog_title(s: &State, before: bool) -> String {
    let cur = s.fx.cursor;
    let side = if before { "avant" } else { "après" };
    match s.fx.chain.spot(cur) {
        Spot::Empty => "Ajouter un bloc".into(),
        Spot::Block | Spot::BranchBlock => match s.fx.chain.leaf(cur) {
            Some(l) => format!("Ajouter {side} {}", s.leaf_label(l)),
            None => "Ajouter un bloc".into(),
        },
        Spot::Split => format!("Ajouter {side} le parallèle"),
        Spot::Merge if before => "Ajouter à la fin de la branche 1".into(),
        Spot::Merge => "Ajouter après le parallèle".into(),
        Spot::Header => format!("Ajouter en tête de la branche {}", cur.branch().unwrap_or(0) + 1),
    }
}

/// **La tête de la barre de la Chaîne** : se déplacer, puis régler — ou choisir, sur un modèle ou
/// une IR. C'est la seule partie de la barre dont le texte dépend du curseur ; chaque entrée dit si
/// elle vaut ici (`false` : grise, à sa place) et la touche qui la désigne pour un éclat.
pub fn chain_head(s: &State) -> [(&'static str, bool, Key); 2] {
    let spot = s.fx.chain.spot(s.fx.cursor);
    let pick = matches!(s.fx.chain.leaf(s.fx.cursor), Some(Leaf::Nam { .. } | Leaf::Ir { .. }));
    [
        ("←→↑↓ aller", spot != Spot::Empty, Key::Up),
        (
            if pick { "Entrée choisir" } else { "Entrée régler" },
            !matches!(spot, Spot::Empty | Spot::Merge),
            Key::Enter,
        ),
    ]
}
