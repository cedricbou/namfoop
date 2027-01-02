//! Rendu du navigateur (ratatui). Lecture seule de l'état.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};
use ratatui::Frame;

use super::state::space::Space;
use super::state::{AbState, Editor, Field, IrChoice, IrRow, ModelRow, State, Tab, FIELDS};
use crate::theme;
use library::recommend::NeedsIr;

mod bands;
/// La bande de battue (§ 11) : les temps de la mesure, et ce qui vient.
mod beat;
mod editor;
mod footer;
mod fx;
/// Les états de l'en-tête : le tempo et sa source, le clic, l'instrument joué.
mod header;
/// La ligne de mesures : les niveaux, et les indicateurs qui passent en aplat hors du normal.
mod measures;
pub use measures::Held;
mod picker;
mod prompt;
mod rows;
mod set;
mod spectrum;
pub mod synoptic;
/// L'accordeur, la basse coupée et le gris derrière.
mod tuner;
mod windows;

use crate::browse::state::rescue::Says::TooHeavy;
use crate::notice::Tone;
use editor::*;
use header::instrument_badge;
use spectrum::render_spectrum;
pub use spectrum::SPECTRUM_MIN_WIDTH;

/// Mesures affichées en bas (fournies par la boucle).
#[derive(Default, Clone)]
pub struct Status {
    pub in_peak: f32,
    pub out_peak: f32,
    /// Charge habituelle (1,0 = 100 %) : la médiane des blocs de la dernière seconde.
    pub load: f32,
    /// Pointe de charge : le bloc le plus lourd, tenu une demi-seconde (`measures::Held`).
    pub load_peak: f32,
    /// Crête attendue à l'entrée de la carte d'après la calibration (repère sur `in`).
    pub in_mark: Option<f32>,
    /// Trim de calibration (dB) : sert à afficher ce que reçoit le modèle.
    pub trim_db: f32,
    /// Réduction de gain du limiteur (dB).
    pub limiter: f32,
    pub xruns: u64,
    /// La carte est débranchée ou bloquée : rien ne s'entend tant qu'elle n'est pas revenue.
    pub card_gone: bool,
    /// Elle est bloquée, et non débranchée : ne se lit qu'avec `card_gone`.
    pub card_blocked: bool,
    pub loading: bool,
    /// Où en est le préchargement de la banque de presets (places prêtes, places en tout) :
    /// affiché tant qu'il reste des places à bâtir.
    pub bank: Option<(usize, usize)>,
    pub device: String,
    /// L'instrument joué, sa carte et son état (`docs/design/instruments.md` § 7), et s'il est
    /// calibré : à droite de l'en-tête quand il y tient, sinon en tête de la ligne d'état.
    pub instrument: Option<(String, bool)>,
}

pub(super) fn cursor_span(on: bool) -> Span<'static> {
    if on {
        Span::styled(" ▶ ", Style::new().fg(theme::key()).add_modifier(Modifier::BOLD))
    } else {
        Span::raw("   ")
    }
}

fn badge(needs: NeedsIr) -> Span<'static> {
    match needs {
        NeedsIr::No => Span::styled(" IR incluse ", Style::new().fg(theme::dim())),
        NeedsIr::Yes => Span::styled(" IR requise ", Style::new().fg(theme::warn())),
        NeedsIr::Maybe => Span::styled(" IR ?      ", Style::new().fg(theme::dim())),
    }
}

/// Indicateur A/B permanent (en-tête de la Bibliothèque) : quel modèle, quelle IR on entend au
/// banc d'essai.
fn ab_badge(s: &State) -> Vec<Span<'static>> {
    let on = |t: String, bg: Color| {
        Span::styled(t, Style::new().fg(theme::on_accent()).bg(bg).add_modifier(Modifier::BOLD))
    };
    let off = |t: String| Span::styled(t, Style::new().fg(theme::dim()));
    let name = |i: usize| s.irs[i].label.chars().take(24).collect::<String>();
    let mname = |i: usize| s.models[i].label.chars().take(28).collect::<String>();
    if let (Some(rm), false) = (s.ref_model, s.bypass) {
        let mut v = vec![Span::styled("A/B modèles ", Style::new().add_modifier(Modifier::BOLD))];
        let a = s.model.map_or("son direct".to_string(), mname);
        let b = format!("◆ {}", mname(rm));
        match s.ab_state() {
            AbState::Same => v.push(Span::styled(
                format!("{b} = modèle en cours : choisis-en un autre"),
                Style::new().fg(theme::warn()),
            )),
            AbState::B => v.extend([
                off(format!("A {a}  ")),
                on(format!(" B {b} "), theme::reference_b()),
                off("  (r)".into()),
            ]),
            _ => v.extend([on(format!(" A {a} "), theme::chain()), off(format!("  B {b}  (r)"))]),
        }
        return v;
    }
    let mut v = vec![Span::styled("A/B ", Style::new().add_modifier(Modifier::BOLD))];
    match s.ab_state() {
        AbState::NoReference => {
            v.push(off("c : épingler un modèle ou une IR de référence · b : avec/sans IR".into()))
        }
        AbState::Same => v.push(Span::styled(
            format!("◆ {} = IR en cours : choisis-en une autre", name(s.reference.expect("épinglée"))),
            Style::new().fg(theme::warn()),
        )),
        AbState::Bypass => v.push(on(" IR COUPÉE — b ".into(), theme::clip())),
        st => {
            let a = match s.ir {
                IrChoice::Item(i) => name(i),
                IrChoice::Blend => "mélange".into(),
                IrChoice::None => "aucune IR".into(),
            };
            let b = format!("◆ {}", name(s.reference.expect("épinglée")));
            if st == AbState::A {
                v.extend([on(format!(" A {a} "), theme::chain()), off(format!("  B {b}  (r)"))]);
            } else {
                v.extend([
                    off(format!("A {a}  ")),
                    on(format!(" B {b} "), theme::reference_b()),
                    off("  (r)".into()),
                ]);
            }
        }
    }
    v
}

/// La couleur des gradations de l'espace où l'on est (`theme::grade`).
fn accent(s: &State) -> theme::Accent {
    match s.space {
        Space::Library => theme::Accent::Library,
        Space::Chain => theme::Accent::Chain,
        Space::Set => theme::Accent::Set,
    }
}

/// Couleur du grain, dans la rampe de l'espace : clair, crunch, saturé.
fn grain_style(g: &str, s: &State) -> Style {
    let step = if g.starts_with("clair") {
        theme::Step::Low
    } else if g.starts_with("crunch") {
        theme::Step::Mid
    } else {
        theme::Step::High
    };
    theme::grade(accent(s), step)
}

/// Ce que le **banc** joue : `◀ écouté` (un modèle) / `◀ écoutée` (une IR), § 3.
fn playing() -> Span<'static> {
    Span::styled("  ◀ écouté", Style::new().fg(theme::library()).add_modifier(Modifier::BOLD))
}

fn playing_ir() -> Span<'static> {
    Span::styled("  ◀ écoutée", Style::new().fg(theme::library()).add_modifier(Modifier::BOLD))
}

/// Le cadre de la Bibliothèque, avec le bandeau du banc d'essai (§ 2).
fn bench_block() -> Block<'static> {
    Block::bordered().border_style(Style::new().fg(theme::library())).title(Span::styled(
        " ♪ BANC D'ESSAI · basse › modèle › IR · sans effets, la chaîne n'est pas touchée ",
        Style::new().fg(theme::library()).add_modifier(Modifier::BOLD),
    ))
}

/// Fenêtre de `height` lignes autour du curseur.
pub(super) fn window(len: usize, cursor: usize, height: usize) -> std::ops::Range<usize> {
    if len <= height {
        return 0..len;
    }
    let start = cursor.saturating_sub(height / 2).min(len - height);
    start..start + height
}

/// La place d'une liste, et celle du panneau Spectre à sa droite si l'écran est assez large (§ 5).
fn beside_spectrum(area: Rect) -> (Rect, Option<Rect>) {
    if area.width < SPECTRUM_MIN_WIDTH {
        return (area, None);
    }
    let [list, spectrum] =
        Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).areas(area);
    (list, Some(spectrum))
}

pub fn render(s: &State, st: &Status, f: &mut Frame) {
    let lib = s.space == Space::Library;
    let chain = s.space == Space::Chain;
    // la saisie du nom d'un mélange s'écrit sous l'en-tête ; celle du nom d'un preset a sa fenêtre
    let naming_line = s.naming.is_some() && !s.naming_preset;
    // l'en-tête : les espaces, puis les onglets de la Bibliothèque, puis le filtre — qui n'a de sens
    // que dans la Bibliothèque. La Chaîne n'a pas de ligne de rappel sous l'en-tête (§ 14), ni de
    // seconde ligne d'écoute.
    let [spaces, tabs, filter, body, now, foot] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(u16::from(!chain)),
        Constraint::Length(u16::from(lib || naming_line)),
        Constraint::Min(5),
        Constraint::Length(if chain { 3 } else { 4 }),
        Constraint::Length(2),
    ])
    .areas(f.area());
    // le nom d'un espace : en aplat de sa couleur quand on y est ; il s'allume quand on le redemande
    let space_span = |space: Space, text: String, color: Color| {
        let rest = if s.space == space {
            Style::new().fg(theme::on_accent()).bg(color).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(theme::text())
        };
        Span::styled(
            format!(" {text} "),
            crate::notice::ui::style(&s.message, s.now(), &[space.target()], rest),
        )
    };
    // à droite, l'état d'enregistrement du preset — ou, dans l'espace Set, celui du **set**
    // (§ 6). La scène ne le montre pas : rien n'y est enregistré (`regles-interface.md` § 8).
    let (what, up_to_date) = match (s.locked, s.space, s.set.as_ref()) {
        (true, _, _) => (String::new(), true),
        // la Chaîne dit son preset à gauche, après les espaces
        (_, Space::Chain, _) => (String::new(), true),
        (_, Space::Set, Some(set)) => (format!("set : {}.set.toml", set.stem), true),
        _ => s.preset_label(),
    };
    let tempo = header::tempo(s);
    let tempo_w: usize = tempo.iter().map(|sp| sp.content.chars().count()).sum();
    // `run --set` (§ 9) : on ne montre pas trois espaces qu'on ne peut pas ouvrir. Le bandeau
    // `SCÈNE` dit en un regard qu'on est en concert ; il s'allume quand une touche est refusée.
    // Puis le nom du set et la place du morceau joué ; l'instrument et le tempo vont à droite.
    let mut head = if s.locked {
        let place = s.set.as_ref().and_then(|set| set.at.map(|at| (at.0 + 1, set.spec.songs.len())));
        let mut v = vec![
            Span::styled(
                " SCÈNE ",
                crate::notice::ui::style(
                    &s.message,
                    s.now(),
                    &[crate::notice::Target::Mode],
                    Style::new().fg(theme::on_accent()).bg(theme::set()).add_modifier(Modifier::BOLD),
                ),
            ),
            Span::styled(format!(" {}", set_title(s)), Style::new().add_modifier(Modifier::BOLD)),
        ];
        if let Some((n, of)) = place {
            v.push(Span::styled(format!("  {n}/{of}"), Style::new().fg(theme::dim())));
        }
        v
    } else {
        let badge = |short: bool| {
            space_span(Space::Set, if short { "3 Set".into() } else { set_badge(s) }, theme::set())
        };
        let mut v = vec![
            Span::styled(" namfoop browse  ", Style::new().add_modifier(Modifier::BOLD)),
            space_span(Space::Library, "1 Bibliothèque".into(), theme::library()),
            Span::raw(" "),
            space_span(Space::Chain, "2 Chaîne".into(), theme::chain()),
            Span::raw(" "),
            badge(tuner::banner(s).is_some() && spaces.width < 120),
        ];
        // à l'étroit, le nom du set cède dans son badge avant que le tempo et ses états ne soient
        // coupés — comme devant le bandeau de la basse coupée : le titre de la set list le porte.
        // Le nom du programme, lui, cède de toute façon (plus bas).
        let program = v[0].width();
        if Line::from(v.clone()).width() - program + 2 + tempo_w > spaces.width as usize {
            v[5] = badge(true);
        }
        if chain {
            // le nom du preset cède avant le tempo, qui ne cède jamais : il garde ce qui reste une
            // fois le nom du programme parti (plus bas), et six cellules au moins
            let fixed = Line::from(header::preset(s, 0)).width();
            let used = Line::from(v.clone()).width() - program + fixed + 2 + tempo_w + 1;
            let room = (spaces.width as usize).saturating_sub(used).max(6);
            v.extend(header::preset(s, room));
        }
        v
    };
    // le morceau **visé au pied** (`pilotage-au-pied.md` § 5) : en aplat ambre. Sur scène, le
    // coin du cadre du morceau le montre (`regles-interface.md` § 8).
    if let (Some(a), Some(set), false) = (s.aim, s.set.as_ref(), s.locked) {
        head.push(Span::raw("  "));
        head.push(Span::styled(
            format!(" → {} {} ", a.song + 1, crate::midi_rules::title(&set.spec, a.song)),
            theme::aimed(),
        ));
    }
    // la couche d'outils ouverte : l'en-tête le dit, en bleu outils (`pilotage-au-pied.md` § 6)
    if let Some(t) = s.tools.as_ref() {
        head.push(Span::raw("  "));
        head.push(Span::styled(
            format!(" OUTILS {}/{} ", t.page + 1, s.tool_pages().len()),
            Style::new().fg(theme::on_accent()).bg(theme::tools()).add_modifier(Modifier::BOLD),
        ));
    }
    // la basse coupée, ou le son qui vient d'être rendu : après le nom du set, avant le tempo
    let mut banner = tuner::banner(s).map(|b| {
        head.push(Span::raw("  "));
        let x = Line::from(head.clone()).width() as u16;
        head.push(b.clone());
        (x, b)
    });
    // le tempo entendu, sa source quand elle compte (ADR 0008), le clic : à la suite dans
    // `browse`, à droite sur scène
    if !s.locked {
        head.push(Span::raw("  "));
        head.extend(tempo.clone());
    }
    // à l'étroit, le nom du programme cède sa place : l'en-tête se coupe à droite, et c'est là
    // que se lisent le tempo et une horloge perdue
    if !s.locked && Line::from(head.clone()).width() > spaces.width as usize {
        let title = head.remove(0).width() as u16;
        banner = banner.map(|(x, b)| (x.saturating_sub(title), b));
    }
    let mut right_spans: Vec<Span<'static>> = Vec::new();
    if !what.is_empty() {
        let right =
            if up_to_date { format!("{what} ✓") } else { format!("{what} ● non enregistré (S)") };
        right_spans.push(Span::styled(
            right,
            if up_to_date { Style::new().fg(theme::ok()) } else { Style::new().fg(theme::warn()) },
        ));
    }
    // sur scène, le tempo ferme la ligne à droite ; il ne cède jamais
    let tail: Vec<Span<'static>> = if s.locked { tempo } else { Vec::new() };
    // l'instrument joué : gris calibré, en aplat ambre sinon (`header::instrument_badge`). Il ne
    // prend la place que si tout l'en-tête tient ; sinon il passe en tête de la ligne d'état, qui a
    // la largeur.
    let width = |v: &[Span]| v.iter().map(|sp| sp.content.chars().count()).sum::<usize>();
    let mut instrument_in_head = false;
    if let Some(badge) = instrument_badge(st) {
        // deux cellules avant lui, deux après le tempo, une de marge
        let need = width(&head) + width(&right_spans) + width(&tail) + badge.content.chars().count() + 5;
        if need <= spaces.width as usize {
            if !right_spans.is_empty() {
                right_spans.push(Span::raw("  "));
            }
            right_spans.push(badge);
            instrument_in_head = true;
        }
    }
    if !tail.is_empty() {
        if !right_spans.is_empty() {
            right_spans.push(Span::raw("   "));
        }
        right_spans.extend(tail);
    }
    if !right_spans.is_empty() {
        // deux cellules au moins : le tempo ne se colle pas à ce qui suit, même à l'étroit
        let pad = (spaces.width as usize).saturating_sub(width(&head) + width(&right_spans) + 1).max(2);
        head.push(Span::raw(" ".repeat(pad)));
        head.extend(right_spans);
    }
    f.render_widget(Paragraph::new(Line::from(head)), spaces);

    // les onglets de la Bibliothèque, et l'indicateur A/B à leur droite
    let tab = |t: Tab, label: String| {
        let style = if s.tab == t {
            Style::new().fg(theme::library()).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(theme::text())
        };
        Span::styled(format!("  {label}"), style)
    };
    let tab_line = if lib {
        Line::from(
            vec![
                tab(Tab::Models, format!("Modèles ({})", s.models.len())),
                tab(Tab::Irs, format!("IR ({})", s.irs.len())),
                tab(Tab::Blend, format!("Mélange ({})", s.blend.len())),
                Span::raw("    "),
            ]
            .into_iter()
            .chain(ab_badge(s))
            .collect::<Vec<_>>(),
        )
    } else {
        // la vue scène n'a pas d'onglets : la maquette met les deux cadres juste sous l'en-tête
        Line::raw("")
    };
    f.render_widget(Paragraph::new(tab_line), tabs);

    if lib || naming_line {
        let filter_line = if let (Some(name), true) = (&s.naming, naming_line) {
            Line::from(vec![
                Span::styled(" nom du mélange : ", Style::new().fg(theme::edit())),
                Span::raw(format!("{name}█")),
            ])
        } else if s.filtering || !s.filter.is_empty() {
            Line::from(vec![
                Span::styled(" filtre : ", Style::new().fg(theme::key())),
                Span::raw(format!("{}{}", s.filter, if s.filtering { "█" } else { "" })),
            ])
        } else {
            Line::from(Span::styled(" / pour filtrer", Style::new().fg(theme::dim())))
        };
        f.render_widget(Paragraph::new(filter_line), filter);
    }

    let height = body.height.saturating_sub(2) as usize;
    let (list, spectrum) = beside_spectrum(body);
    let width = list.width.saturating_sub(2) as usize;
    let cur = s.cursor();
    let mut lines: Vec<Line> = Vec::new();
    match s.tab {
        _ if !lib => {}
        Tab::Models => {
            let rows = s.model_list();
            let label_w = rows::label_width(
                rows.iter().filter_map(|r| match r {
                    ModelRow::Model(m) => Some(s.models[*m].label.chars().count()),
                    ModelRow::Direct => None,
                }),
                36,
            );
            for i in window(rows.len(), cur, height) {
                let idx = match rows[i] {
                    ModelRow::Direct => {
                        let mut spans =
                            vec![cursor_span(i == cur), Span::raw("       son direct (DI, sans modèle)")];
                        if !s.irs.is_empty() {
                            spans.push(Span::styled(
                                "  pour écouter une IR seule",
                                Style::new().fg(theme::dim()),
                            ));
                        }
                        if s.model.is_none() {
                            spans.push(playing());
                        }
                        lines.push(Line::from(spans));
                        continue;
                    }
                    ModelRow::Model(m) => m,
                };
                let m = &s.models[idx];
                let mark = if s.ref_model == Some(idx) {
                    Span::styled("◆", Style::new().fg(theme::reference_b()).add_modifier(Modifier::BOLD))
                } else if s.used_by_chain(true, idx) {
                    // rappel : la chaîne utilise ce modèle (§ 3) ; le curseur n'y touche pas
                    Span::styled("●", Style::new().fg(theme::ok()))
                } else if m.corrected() {
                    Span::styled("✎", Style::new().fg(theme::corrected()))
                } else {
                    Span::raw(" ")
                };
                let (chosen, refd) = (s.model == Some(idx), s.ref_model == Some(idx));
                let mut tail = Vec::new();
                match (s.ref_model.is_some(), s.listen_ref) {
                    (true, true) if refd => {
                        tail.push(playing());
                        tail.push(Span::styled(" (B)", Style::new().fg(theme::reference_b())));
                    }
                    (true, true) if chosen => {
                        tail.push(Span::styled("  A (r pour revenir)", Style::new().fg(theme::dim())))
                    }
                    (true, false) if chosen && !refd => {
                        tail.push(playing());
                        tail.push(Span::styled(" (A)", Style::new().fg(theme::chain())));
                    }
                    _ if chosen => tail.push(playing()),
                    _ => {}
                }
                lines.push(rows::model_line(s, idx, i == cur, mark, label_w, tail));
            }
            if s.models.is_empty() {
                lines.push(Line::raw(""));
                lines.extend(rows::no_sound(s, true, Style::new().fg(theme::dim()), width));
            }
        }
        Tab::Irs => {
            let rows = s.ir_rows();
            // noms alignés pour que les mini-spectres forment une colonne
            let label_w = rows::label_width(
                rows.iter().filter_map(|r| match r {
                    IrRow::Ir { index, .. } => Some(s.irs[*index].label.chars().count()),
                    IrRow::NoIr => None,
                }),
                40,
            );
            for i in window(rows.len(), cur, height) {
                match rows[i] {
                    IrRow::NoIr => {
                        let mut spans = vec![cursor_span(i == cur), Span::raw("       aucune IR")];
                        if s.effective_ir() == IrChoice::None && s.ir == IrChoice::None {
                            spans.push(playing_ir());
                        }
                        lines.push(Line::from(spans));
                    }
                    IrRow::Ir { index, recommended } => {
                        let in_blend = s.blend.iter().any(|p| p.ir == index);
                        let mark = if s.reference == Some(index) {
                            Span::styled(
                                " ◆ ",
                                Style::new().fg(theme::reference_b()).add_modifier(Modifier::BOLD),
                            )
                        } else if s.used_by_chain(false, index) {
                            Span::styled(" ● ", Style::new().fg(theme::ok()))
                        } else if recommended {
                            Span::styled(" ★ ", Style::new().fg(theme::recommended()))
                        } else if in_blend {
                            Span::styled(" ● ", Style::new().fg(theme::blend()))
                        } else {
                            Span::raw("   ")
                        };
                        let (chosen, refd) = (s.ir == IrChoice::Item(index), s.reference == Some(index));
                        // marques A/B propres aux IR (pas pendant un A/B de modèles)
                        let ab = if s.ref_model.is_some() && !s.bypass {
                            AbState::NoReference
                        } else {
                            s.ab_state()
                        };
                        let mut tail = Vec::new();
                        match ab {
                            AbState::Bypass if chosen => tail.push(Span::styled(
                                "  ◀ choisie, IR coupée (b)",
                                Style::new().fg(theme::clip()).add_modifier(Modifier::BOLD),
                            )),
                            AbState::B if refd => {
                                tail.push(playing_ir());
                                tail.push(Span::styled(" (B)", Style::new().fg(theme::reference_b())));
                            }
                            AbState::B if chosen => {
                                tail.push(Span::styled("  A (r pour revenir)", Style::new().fg(theme::dim())))
                            }
                            AbState::A if chosen => {
                                tail.push(playing_ir());
                                tail.push(Span::styled(" (A)", Style::new().fg(theme::chain())));
                            }
                            _ if chosen => tail.push(playing_ir()),
                            _ => {}
                        }
                        lines.push(rows::ir_line(s, index, i == cur, mark, label_w, tail));
                    }
                }
            }
            if s.irs.is_empty() {
                lines.push(Line::raw(""));
                lines.extend(rows::no_sound(s, false, Style::new().fg(theme::dim()), width));
            }
        }
        Tab::Blend => {
            if s.blend.is_empty() {
                lines.push(Line::raw("   Mélange vide. Onglet IR : espace sur une IR pour l'ajouter."));
            }
            for (i, p) in s.blend.iter().enumerate() {
                let it = &s.irs[p.ir];
                lines.push(Line::from(vec![
                    cursor_span(i == cur),
                    Span::styled(
                        format!("{:>8} ", crate::num::db_signed(p.gain_db, 0)),
                        Style::new().fg(theme::blend()),
                    ),
                    Span::raw(if p.invert { "ø " } else { "  " }),
                    Span::raw(it.label.clone()),
                    Span::styled(format!("  [{}]", it.pack), Style::new().fg(theme::dim())),
                ]));
            }
            lines.push(Line::raw(""));
            lines.push(Line::raw(format!(
                "   alignement automatique : {}",
                if s.align { "oui" } else { "non" }
            )));
        }
    }
    if let Some(ed) = &s.editor {
        render_editor(s, ed, f, body);
    } else if s.space == Space::Set {
        set::render(s, f, body);
    } else if !lib {
        fx::render_fx(s, f, body);
    } else if let Some(spectrum) = spectrum {
        f.render_widget(Paragraph::new(lines).block(bench_block()), list);
        render_spectrum(s, f, spectrum);
    } else {
        // écran étroit : pas de colonne de droite, le panneau Bandes (z) prend des lignes à la
        // liste — et seulement s'il en reste assez pour lire la liste
        let room = body.height >= bands::HEIGHT + 4;
        if s.show_bands() && room {
            let [list, panel] =
                Layout::vertical([Constraint::Min(4), Constraint::Length(bands::HEIGHT)]).areas(body);
            f.render_widget(Paragraph::new(lines).block(bench_block()), list);
            bands::render(s, f, panel);
        } else {
            f.render_widget(Paragraph::new(lines).block(bench_block()), body);
        }
    }

    // ce que reçoit le modèle écouté : carte + trim + entrée propre (+ essai dans l'éditeur). La
    // scène ne le montre pas : on n'y règle rien.
    let to_model_db =
        s.model.filter(|_| !s.locked).map(|m| st.trim_db + s.saved_meta(m).input_db + s.input_offset());
    let meters = measures::line(
        st,
        &measures::View { accent: accent(s), to_model_db, rescued: s.rescued() },
        now.width,
    );
    // la ligne d'écoute : on sait toujours ce qu'on entend (§ 2, règle 2)
    let (heard, second) = if s.bass_cut() {
        // l'écoute dit la coupure, en violet : c'est la première chose qu'on vérifie
        (
            Line::styled(
                " ♪ basse coupée · ni traitée ni en DI · micro et clic continuent",
                Style::new().fg(theme::cut()).add_modifier(Modifier::BOLD),
            ),
            Line::raw(""),
        )
    } else if s.space == Space::Set {
        // la vue de jeu (`regles-interface.md` § 8) : `♪` le morceau et le son, puis le chemin du
        // signal sans les réglages des blocs. Le tempo est dans l'en-tête, le volume du morceau
        // dans le détail déplié.
        let what = match (s.set.as_ref(), s.set.as_ref().and_then(|x| x.at)) {
            (Some(set), Some(at)) => {
                let title = set.spec.songs.get(at.0).and_then(|x| x.title.clone());
                let sound = set.sound_name(at);
                match title {
                    Some(t) => format!(" ♪ {t} · {sound} "),
                    None => format!(" ♪ {sound} "),
                }
            }
            _ => " ♪ ".into(),
        };
        (
            Line::from(vec![
                Span::styled(what, Style::new().fg(theme::set()).add_modifier(Modifier::BOLD)),
                Span::styled(format!("  basse › {}", s.chain_names()), Style::new().fg(theme::dim())),
            ]),
            Line::raw(""),
        )
    } else if lib {
        (
            Line::from(vec![
                Span::styled(" ♪ banc : ", Style::new().fg(theme::library()).add_modifier(Modifier::BOLD)),
                Span::raw(s.heard_bench()),
            ]),
            Line::from(Span::styled(
                format!("   chaîne (non écoutée) : {}", s.chain_text()),
                Style::new().fg(theme::dim()),
            )),
        )
    } else {
        // la ligne d'écoute (§ 3) : `♪` le preset, puis le chemin du signal
        let (name, _, _) = s.preset_header();
        (
            Line::from(vec![
                Span::styled(
                    format!(" ♪ {name}"),
                    Style::new().fg(theme::chain()).add_modifier(Modifier::BOLD),
                ),
                Span::styled(format!("   basse › {}", s.chain_text()), Style::new().fg(theme::dim())),
            ]),
            Line::raw(""),
        )
    };
    let heard_cut = heard.clone();
    let listening = if chain { vec![heard] } else { vec![heard, second] };
    f.render_widget(
        Paragraph::new(
            listening
                .into_iter()
                .chain([
                    meters,
                    match (s.message.text(), instrument_in_head) {
                        // le son de secours se dit tant qu'il dure. Un message à durée passe devant ;
                        // un message sans durée le cacherait pour de bon. Sans carte, rien ne sonne.
                        _ if s.rescued()
                            && !st.card_gone
                            && !matches!(s.message.line(), Some((_, Some(_)))) =>
                        {
                            crate::notice::ui::lasting(&s.message, s.now(), Tone::Error, &TooHeavy)
                        }
                        (None, false) if st.instrument.is_some() => Line::from(vec![
                            Span::raw(" "),
                            instrument_badge(st).unwrap_or_default(),
                            Span::styled(format!(" {}", st.device), Style::new().fg(theme::warn())),
                        ]),
                        // la ligne de message : son éclat et sa couleur viennent de `notice::ui`
                        _ => crate::notice::ui::line(&s.message, s.now()).unwrap_or_else(|| {
                            Line::from(Span::styled(
                                format!(" {}", st.device),
                                Style::new().fg(theme::warn()),
                            ))
                        }),
                    },
                ])
                .collect::<Vec<_>>(),
        ),
        now,
    );

    // la barre de la surface où l'on est : ses touches, tirées de sa table — l'accordeur compris —,
    // ou ses switchs une fois un pédalier entendu. La mise en page est celle de tous les écrans.
    let bar = match footer::switches(s) {
        Some(switches) => crate::bar::switches(&switches, foot.width),
        None => {
            let (entries, exits) = footer::keys(s);
            crate::bar::keys(&entries, &exits, foot.width)
        }
    };
    f.render_widget(Paragraph::new(bar), foot);

    // **La pile des surfaces se dessine dans son ordre** (ADR 0014) : le jeu, puis l'accordeur,
    // puis les fenêtres et les questions, puis l'aide. La basse coupée (`docs/design/accordeur.md`
    // § 7) : l'écran du jeu passe en gris, puis l'accordeur, le bandeau et la ligne d'écoute se
    // dessinent par-dessus ; une question ouverte au-dessus de l'accordeur (« Quitter ? ») se
    // dessine ensuite, en couleur, au-dessus de lui.
    if s.bass_cut() {
        tuner::grey_out(f.buffer_mut());
        match (s.space == Space::Set && s.editor.is_none()).then(|| set::tuner_column(s, body)).flatten() {
            Some((area, below)) => tuner::render_column(s, f, area, below),
            None => tuner::render_window(s, f, body),
        }
        f.render_widget(Paragraph::new(heard_cut), Rect { height: 1, ..now });
    }
    if let Some((x, b)) = banner {
        let w = Line::from(b.clone()).width() as u16;
        let r = Rect { x: spaces.x + x, width: w.min(spaces.width.saturating_sub(x)), height: 1, ..spaces };
        f.render_widget(Paragraph::new(Line::from(b)), r);
    }
    // les questions (`crate::question`) : une seule forme, un seul dessin
    if let Some((_, q)) = s.asked() {
        crate::question::ui::render(&q, s.question_cursor(), body, f);
    }
    if s.send.is_some() {
        windows::render_send(s, body, f);
    }
    if s.bank.is_some() {
        windows::render_bank(s, f.area(), f);
    }
    // la saisie du nom d'un preset : une fenêtre, comme les saisies du Set (§ 14)
    if let (Some(name), true) = (s.naming.as_ref(), s.naming_preset) {
        let line =
            Line::from(vec![Span::raw(format!(" {name}")), Span::styled("▏", Style::new().fg(theme::ok()))]);
        set::window(f, body, " Nom du preset ", vec![line], 48);
    }
    if s.set_picker.is_some() {
        windows::render_set_picker(s, f, f.area());
    }
    if s.tools.is_some() {
        windows::render_tools(s, f, body);
    }
    // les trois fenêtres de l'édition d'un set (§ 8) : saisie, liste des presets, confirmation
    if let Some(e) = s.set_edit.as_ref() {
        if e.typing.is_some() {
            set::render_typing(s, f, body);
        } else if e.picking.is_some() {
            set::render_picking(s, f, body);
        }
    }
    // l'aide passe par-dessus tout (y compris le catalogue et le sélecteur)
    if s.help {
        windows::render_help(s, f.area(), f);
    }
    // une erreur qui n'a rien à désigner allume le tour de l'écran
    crate::notice::ui::frame(&s.message, s.now(), f);
}

#[cfg(test)]
mod tests;

/// Ce que l'onglet `3 Set` affiche : le nom du set actif, ou rien quand il n'y en a pas (§ 6).
fn set_badge(s: &State) -> String {
    match s.set.as_ref() {
        Some(_) => format!("3 Set {}", set_title(s)),
        None => "3 Set".into(),
    }
}

/// Le nom du set tel qu'on l'affiche : son titre, ou le nom de son fichier s'il n'en a pas (le show
/// à trois sons bricolé sur place n'a pas de titre, et il doit quand même se reconnaître).
fn set_title(s: &State) -> String {
    match s.set.as_ref() {
        Some(set) if !set.spec.name.trim().is_empty() => set.spec.name.clone(),
        Some(set) => set.stem.clone(),
        None => String::new(),
    }
}
