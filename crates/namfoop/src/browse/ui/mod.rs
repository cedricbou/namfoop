//! Rendu du navigateur (ratatui). Lecture seule de l'état.

use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};
use ratatui::Frame;

use super::state::preset::Pending;
use super::state::space::Space;
use super::state::{AbState, Editor, Field, IrChoice, IrRow, ModelRow, State, Tab, FIELDS};
use crate::theme;
use crate::tui::{meter_marked, meter_width};
use library::recommend::NeedsIr;

mod bands;
/// La bande de battue (§ 11) : les temps de la mesure, et ce qui vient.
mod beat;
mod editor;
mod footer;
mod fx;
mod picker;
mod prompt;
mod rows;
mod set;
mod spectrum;
pub mod synoptic;
/// L'accordeur, la basse coupée et le gris derrière.
mod tuner;
mod windows;

use editor::*;
use spectrum::render_spectrum;
pub use spectrum::SPECTRUM_MIN_WIDTH;

/// Mesures affichées en bas (fournies par la boucle).
#[derive(Default, Clone)]
pub struct Status {
    pub in_peak: f32,
    pub out_peak: f32,
    pub load: f32,
    /// Crête attendue à l'entrée de la carte d'après la calibration (repère sur `in`).
    pub in_mark: Option<f32>,
    /// Trim de calibration (dB) : sert à afficher ce que reçoit le modèle.
    pub trim_db: f32,
    /// Réduction de gain du limiteur (dB).
    pub limiter: f32,
    pub xruns: u64,
    pub loading: bool,
    /// Où en est le préchargement de la banque de presets (places prêtes, places en tout) :
    /// affiché tant qu'il reste des places à bâtir.
    pub bank: Option<(usize, usize)>,
    pub device: String,
    /// L'instrument joué, sa carte et son état (`docs/design/instruments.md` § 7), et s'il est
    /// calibré : à droite de l'en-tête quand il y tient, sinon en tête de la ligne d'état.
    pub instrument: Option<(String, bool)>,
}

/// Le badge de l'instrument joué : aplat vert s'il est calibré, jaune sinon, texte à l'encre.
fn instrument_badge(st: &Status) -> Option<Span<'static>> {
    let (text, calibrated) = st.instrument.as_ref()?;
    let bg = if *calibrated { theme::ok() } else { theme::warn() };
    Some(Span::styled(format!(" {text} "), Style::new().fg(theme::on_accent()).bg(bg)))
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

pub fn render(s: &State, st: &Status, f: &mut Frame) {
    let lib = s.space == Space::Library;
    // l'en-tête : les espaces, puis les onglets de la Bibliothèque (ou l'A/B de la Chaîne),
    // puis le filtre — qui n'a de sens que dans la Bibliothèque
    let [spaces, tabs, filter, body, now, foot] = Layout::vertical([
        Constraint::Length(1),
        Constraint::Length(1),
        // le filtre n'a de sens que dans la Bibliothèque, mais la **saisie d'un nom** (mélange ou
        // preset) doit se voir depuis n'importe quel espace
        Constraint::Length(u16::from(lib || s.naming.is_some())),
        Constraint::Min(5),
        Constraint::Length(4),
        Constraint::Length(2),
    ])
    .areas(f.area());

    let n = s.fx.len();
    let space_span = |on: bool, text: String, color: Color| {
        Span::styled(
            format!(" {text} "),
            if on {
                Style::new().fg(theme::on_accent()).bg(color).add_modifier(Modifier::BOLD)
            } else {
                Style::new().fg(theme::text())
            },
        )
    };
    // à droite, l'état d'enregistrement du preset — ou, dans la vue scène, celui du **set**
    // (§ 6). Rien ne peut encore le modifier : l'édition est l'US 4.
    let (what, up_to_date) = match (s.space, s.set.as_ref()) {
        (Space::Set, Some(set)) => (format!("set : {}.set.toml", set.stem), true),
        _ => s.preset_label(),
    };
    // `run --set` (§ 9) : on ne montre pas trois espaces qu'on ne peut pas ouvrir. Le cadenas
    // dit en un regard qu'on est en concert et que rien ne s'édite.
    let mut head = if s.locked {
        vec![
            Span::styled(" namfoop run  ", Style::new().add_modifier(Modifier::BOLD)),
            Span::styled(
                format!(" 🔒 SET  {} ", set_title(s)),
                Style::new().fg(theme::on_accent()).bg(theme::set()).add_modifier(Modifier::BOLD),
            ),
        ]
    } else {
        vec![
            Span::styled(" namfoop browse  ", Style::new().add_modifier(Modifier::BOLD)),
            space_span(lib, "1 Bibliothèque".into(), theme::library()),
            Span::raw(" "),
            space_span(
                s.space == Space::Chain,
                format!("2 Chaîne ● {n} bloc{}", if n > 1 { "s" } else { "" }),
                theme::chain(),
            ),
            Span::raw(" "),
            // la basse coupée sur un écran étroit : le bandeau a besoin de la place du nom du set,
            // que le titre de la set list porte déjà
            space_span(
                s.space == Space::Set,
                if tuner::banner(s).is_some() && spaces.width < 120 { "3 Set".into() } else { set_badge(s) },
                theme::set(),
            ),
        ]
    };
    // le morceau **visé au pied** (`pilotage-au-pied.md` § 5) : en aplat ambre, il clignote
    if let (Some(a), Some(set)) = (s.aim, s.set.as_ref()) {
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
    let banner = tuner::banner(s).map(|b| {
        head.push(Span::raw("  "));
        let x = Line::from(head.clone()).width() as u16;
        head.push(b.clone());
        (x, b)
    });
    // le tempo et **d'où il vient** (ADR 0008) : sans la source, on ne saurait pas pourquoi le
    // delay ne suit pas ce qu'on croit avoir réglé
    {
        use engine::tempo::TempoSource;
        let src = s.tempo_source();
        head.push(Span::raw("  "));
        head.push(Span::styled(
            format!(
                "♩ {:.0}{} ({}{}){}",
                s.heard_tempo_bpm(),
                // **l'état du transport**, quand la source en envoie un : c'est lui qui dit si le
                // temps 1 est tenu par la source ou s'il reste à taper, et sans set à l'écran
                // rien d'autre ne le montre. Les mêmes signes que la bande de battue
                // (`docs/design/set.md` § 11), pour qu'un seul vocabulaire serve aux deux.
                //
                // **Avant** la parenthèse, et non après : « horloge perdue » pousse déjà
                // l'en-tête au-delà de 80 colonnes, où le dernier champ se fait couper.
                match s.transport() {
                    Some(engine::tempo::Transport::Playing) => " ⏵",
                    Some(engine::tempo::Transport::Stopped) => " ⏸",
                    None => "",
                },
                src.label(),
                // Une horloge nue ne dit pas lequel de ses 24 tops porte le temps : entré au
                // milieu d'un flux, on l'a deviné. Le dire, parce que c'est à l'oreille
                // indiscernable d'un tempo faux, et que la réponse est de taper `*`.
                if src == TempoSource::MidiClock && !s.clock_phase_confirmed() {
                    ", temps à confirmer : *"
                } else {
                    ""
                },
                if s.metronome { " ·clic" } else { "" }
            ),
            match src {
                // une horloge perdue doit sauter aux yeux : le son ne suit plus le groupe
                TempoSource::ClockLost => Style::new().fg(theme::warn()).add_modifier(Modifier::BOLD),
                TempoSource::MidiClock => Style::new().fg(theme::ok()),
                TempoSource::Tap => Style::new().fg(theme::value()),
                TempoSource::Preset => Style::new().fg(theme::dim()),
            },
        ));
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
    // l'instrument joué, en aplat : vert calibré, jaune sinon (§ 7). Il ne prend la place que si
    // tout l'en-tête tient ; sinon il passe en tête de la ligne d'état, qui a la largeur.
    let width = |v: &[Span]| v.iter().map(|sp| sp.content.chars().count()).sum::<usize>();
    let mut instrument_in_head = false;
    if let Some(badge) = instrument_badge(st) {
        if width(&head) + width(&right_spans) + badge.content.chars().count() + 3 <= spaces.width as usize {
            right_spans.push(Span::raw("  "));
            right_spans.push(badge);
            instrument_in_head = true;
        }
    }
    if !right_spans.is_empty() {
        let pad = (spaces.width as usize).saturating_sub(width(&head) + width(&right_spans) + 1);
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
    let tab_line = if s.space == Space::Set {
        // la vue scène n'a pas d'onglets : la maquette met les deux cadres juste sous l'en-tête
        Line::raw("")
    } else if lib {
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
    } else if s.fx.bypass_all {
        Line::from(Span::styled(
            " SANS EFFETS — r ",
            Style::new().fg(theme::on_accent()).bg(theme::warn()).add_modifier(Modifier::BOLD),
        ))
    } else {
        Line::from(Span::styled("  r : avec / sans effets", Style::new().fg(theme::dim())))
    };
    f.render_widget(Paragraph::new(tab_line), tabs);

    if lib || s.naming.is_some() {
        let filter_line = if let Some(name) = &s.naming {
            Line::from(vec![
                Span::styled(
                    if s.naming_preset { " nom du preset : " } else { " nom du mélange : " },
                    Style::new().fg(theme::edit()),
                ),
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
                        let mut spans = vec![
                            cursor_span(i == cur),
                            Span::raw("       son direct (DI, sans modèle)"),
                            Span::styled("  pour écouter une IR seule", Style::new().fg(theme::dim())),
                        ];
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
        }
        Tab::Blend => {
            if s.blend.is_empty() {
                lines.push(Line::raw("   Mélange vide. Onglet IR : espace sur une IR pour l'ajouter."));
            }
            for (i, p) in s.blend.iter().enumerate() {
                let it = &s.irs[p.ir];
                lines.push(Line::from(vec![
                    cursor_span(i == cur),
                    Span::styled(format!("{:+5.0} dB ", p.gain_db), Style::new().fg(theme::blend())),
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
    } else if body.width >= SPECTRUM_MIN_WIDTH {
        let [list, spectrum] =
            Layout::horizontal([Constraint::Percentage(58), Constraint::Percentage(42)]).areas(body);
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

    let mut meters = vec![Span::raw(" in ")];
    meters.extend(meter_marked(st.in_peak, 12, st.in_mark, accent(s)));
    if let Some(m) = s.model {
        // ce que reçoit le modèle : carte + trim + entrée propre (+ essai dans l'éditeur)
        let model_db = s.saved_meta(m).input_db + s.input_offset();
        let text = if st.in_peak > 1e-6 {
            format!(" → modèle {:.0} dB", dsp::gain_to_db(st.in_peak) + st.trim_db + model_db)
        } else {
            " → modèle  -inf".to_string()
        };
        meters.push(Span::styled(text, Style::new().fg(theme::dim())));
    }
    meters.push(Span::raw("   out "));
    meters.extend(meter_width(st.out_peak, 12, accent(s)));
    meters.push(Span::raw(if st.limiter > 0.05 {
        format!("   lim -{:.1} dB", st.limiter)
    } else {
        "   lim    -   ".to_string()
    }));
    meters.push(Span::raw(format!("   dsp {:>4.0} %  xruns {}", st.load * 100.0, st.xruns)));
    if st.loading {
        meters.push(Span::styled("  chargement…", Style::new().fg(theme::warn())));
    }
    // préchargement de la banque : visible seulement tant qu'il reste des places
    if let Some((done, total)) = st.bank.filter(|(d, t)| d < t) {
        meters.push(Span::styled(format!("  banque {done}/{total}"), Style::new().fg(theme::dim())));
    }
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
        // § 6 : morceau › son › la chaîne en une ligne, et le volume du morceau s'il y en a un
        let where_ = match (s.set.as_ref(), s.set.as_ref().and_then(|x| x.at)) {
            (Some(set), Some(at)) => format!("{} › ", set.label(at)),
            _ => String::new(),
        };
        let volume = match s.fx.chain.volume_db {
            0.0 => String::new(),
            v => format!("   volume {v:+.1} dB"),
        };
        (
            Line::from(vec![
                Span::styled(" ♪ set : ", Style::new().fg(theme::set()).add_modifier(Modifier::BOLD)),
                Span::raw(format!("{where_}basse › {}", s.chain_text())),
            ]),
            // la **mesure** à côté du tempo (§ 11) : celle de la mesure en cours, donc celle de
            // la section quand le morceau module
            Line::from(Span::styled(
                format!(
                    "   ♩ {:.0} ({})  {}{volume}",
                    s.heard_tempo_bpm(),
                    s.tempo_source().label(),
                    s.band_time_sig()
                ),
                Style::new().fg(theme::dim()),
            )),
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
        (
            Line::from(vec![
                Span::styled(" ♪ chaîne : ", Style::new().fg(theme::chain()).add_modifier(Modifier::BOLD)),
                Span::raw(format!("basse › {}", s.chain_text())),
            ]),
            Line::from(Span::styled(
                trial_line(s).unwrap_or_default(),
                Style::new().fg(if s.picker.as_ref().is_some_and(|p| p.ab) {
                    theme::ok()
                } else {
                    theme::trial()
                }),
            )),
        )
    };
    let heard_cut = heard.clone();
    f.render_widget(
        Paragraph::new(vec![
            heard,
            second,
            Line::from(meters),
            match (&s.message, instrument_in_head) {
                (None, false) if st.instrument.is_some() => Line::from(vec![
                    Span::raw(" "),
                    instrument_badge(st).unwrap_or_default(),
                    Span::styled(format!(" {}", st.device), Style::new().fg(theme::warn())),
                ]),
                _ => Line::from(Span::styled(
                    s.message.clone().unwrap_or_else(|| format!(" {}", st.device)),
                    Style::new().fg(theme::warn()),
                )),
            },
        ]),
        now,
    );

    // un pédalier entendu : la barre dit ce que font ses switchs, à la place des touches — à
    // l'accordage aussi, où ④ et les sons rendent le son
    let keys = if let Some(sw) = footer::switches(s) {
        sw
    } else if s.bass_cut() {
        // pendant l'accordage, la barre dit d'abord comment rendre le son (§ 9)
        let u = s.tuner_key.label();
        if s.space == Space::Set {
            format!("{u} rendre le son   →/← morceau (rend le son)   PgDn/PgUp son (rend le son)   q quitter")
        } else {
            let usual = footer::keys(s, lib).replace(&format!("{u} accordeur   "), "");
            format!("{u} rendre le son   {usual}")
        }
    } else {
        format!("{}{}", footer::keys(s, lib), footer::window_suffix(s))
    };
    f.render_widget(Paragraph::new(help_bar(&keys, foot.width)), foot);

    if s.confirm_quit {
        windows::render_confirm_quit(s, body, f);
    }
    if s.send.is_some() {
        windows::render_send(s, body, f);
    }
    if s.bank.is_some() {
        windows::render_bank(s, f.area(), f);
    }
    if s.confirm_switch {
        windows::render_confirm_switch(s, body, f);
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
        } else if e.confirm_remove {
            set::render_confirm_remove(s, f, body);
        }
    }
    // **la basse coupée** (`docs/design/accordeur.md` § 7) : tout l'écran passe en gris, puis
    // l'accordeur, le bandeau et la ligne d'écoute se dessinent par-dessus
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
    // l'aide passe par-dessus tout (y compris le catalogue et le sélecteur)
    if s.help {
        windows::render_help(s, f.area(), f);
    }
}

/// La barre d'aide, sur les **deux lignes** du bas. Elle est coupée **aux séparateurs de touches**
/// (trois espaces) et non au milieu d'un mot, et quand le terminal est trop étroit les touches du
/// milieu sautent (remplacées par `…`) : les **touches de sortie** restent toujours lisibles.
/// L'overlay `h` donne le détail.
///
/// Ce qui est protégé est **le défaut**, et il est le même partout : les trois derniers segments,
/// que les étages de `state/bindings/` placent en fin de table (`h aide`, l'autre espace,
/// `q quitter`). Le jour où un écran devra en protéger d'autres — l'édition d'un set aimerait
/// garder `Échap sortir` —, c'est **sa table** qui le dira, par un champ sur `Binding` ; cette
/// fonction comptera alors les segments marqués au lieu d'en compter trois. Tant que personne ne
/// le demande, il n'y a rien à écrire : le défaut suffit.
fn help_bar(keys: &str, width: u16) -> Vec<Line<'static>> {
    /// Les segments de sortie, jamais coupés.
    const SORTIES: usize = 3;
    let w = (width as usize).max(24) - 1;
    let grey = Style::new().fg(theme::dim());
    let seg: Vec<&str> = keys.split("   ").filter(|p| !p.is_empty()).collect();
    let cut = seg.len().saturating_sub(SORTIES);
    // range les segments sur deux lignes au plus ; `None` : ça ne tient pas
    let lay = |parts: &[&str]| -> Option<Vec<String>> {
        let mut lines: Vec<String> = vec![String::new()];
        for p in parts {
            let n = p.chars().count();
            let line = lines.last_mut().expect("une ligne");
            if line.is_empty() {
                if n + 1 > w {
                    return None;
                }
                *line = format!(" {p}");
            } else if line.chars().count() + 3 + n <= w {
                *line = format!("{line}   {p}");
            } else {
                if lines.len() == 2 || n + 1 > w {
                    return None;
                }
                lines.push(format!(" {p}"));
            }
        }
        Some(lines)
    };
    for n in (0..=cut).rev() {
        let mut parts: Vec<&str> = seg[..n].to_vec();
        if n < cut {
            parts.push("…");
        }
        parts.extend_from_slice(&seg[cut..]);
        if let Some(lines) = lay(&parts) {
            return lines.into_iter().map(|l| Line::styled(l, grey)).collect();
        }
    }
    // terminal minuscule : on coupe net
    vec![Line::styled(format!(" {}", keys.chars().take(w).collect::<String>()), grey)]
}

/// Pendant un essai du sélecteur : ce qu'on entend n'est pas encore gardé (§ 5).
fn trial_line(s: &State) -> Option<String> {
    let p = s.picker.as_ref()?;
    if !p.trying() {
        return None;
    }
    Some(if p.ab {
        "   tu réentends l'actuel : c pour revenir à l'essai".into()
    } else {
        "   à l'essai : rien n'est gardé tant que tu ne valides pas (Entrée) · c pour réentendre l'actuel"
            .into()
    })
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
