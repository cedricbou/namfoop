//! Les **fenêtres** de `browse`, dessinées par-dessus l'écran : « Mettre « … » dans la chaîne »
//! (Entrée dans la Bibliothèque, § 4 de `browse-espaces.md`), la banque, les outils, l'aide. Les
//! questions ont leur forme à elles (`crate::question`) ; le catalogue est dans `ui/fx.rs`.

use super::*;
use crate::browse::state::bindings::bindings;
use crate::browse::state::context::Context;
use crate::notice::Target;

/// Fenêtre « Mettre « … » dans la chaîne » (§ 4) : un `remplacer` par bloc du bon type, `ajouter`
/// en dernier, et la case « avec son IR ». Elle se dessine par-dessus la liste.
pub(super) fn render_send(s: &State, body: Rect, f: &mut Frame) {
    let Some(send) = s.send.as_ref() else { return };
    let mut lines = Vec::new();
    let cur = send.cursor.min(send.opts.len() - 1);
    for (i, opt) in send.opts.iter().enumerate() {
        lines.push(Line::from(vec![
            cursor_span(i == cur),
            Span::styled(
                s.send_option_text(*opt),
                if i == cur { Style::new().add_modifier(Modifier::BOLD) } else { Style::new() },
            ),
        ]));
    }
    if let Some(text) = s.send_ir_text() {
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::styled(
                format!("  [{}] ", if send.checked { "x" } else { " " }),
                Style::new().fg(theme::key()),
            ),
            Span::raw(text),
        ]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        format!("  Entrée valider{} · Échap annuler", if send.with_ir { " · Espace cocher" } else { "" }),
        Style::new().fg(theme::dim()),
    ));
    let title = format!(" Mettre « {} » dans la chaîne ", send.what);
    let w = (lines.iter().map(|l| l.width()).max().unwrap_or(0).max(title.chars().count()) as u16 + 4)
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
                .title(Span::styled(title, Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)))
                .style(Style::new().bg(theme::popup_bg())),
        ),
        area,
    );
}

/// Une ligne de l'aide : les touches, puis ce qu'elles font.
fn key_line(keys: &str, what: &str) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!(" {keys:<14}"), Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)),
        Span::raw(what.to_string()),
    ])
}

/// **La couche d'outils** (`pilotage-au-pied.md` § 6) : les entrées de la page sous leur switch,
/// ou la liste ouverte, la ligne visée surlignée. Le son ne change pas, et la fenêtre le dit.
pub(super) fn render_tools(s: &State, f: &mut Frame, area: Rect) {
    use crate::browse::state::tools::ListKind;
    let Some(t) = s.tools.as_ref() else { return };
    let pages = s.tool_pages();
    let blue = Style::new().fg(theme::tools());
    let mut lines: Vec<Line> = Vec::new();
    let title = match &t.list {
        None if t.preset => {
            let name = s.preset.as_ref().map(|p| p.name.clone()).unwrap_or_else(|| "chaîne sans nom".into());
            let state = if s.has_draft_current() { "● tes réglages" } else { "tel qu'enregistré" };
            lines.push(Line::styled(format!("   {name} · {state}"), blue.add_modifier(Modifier::BOLD)));
            lines.push(Line::raw(""));
            lines.push(Line::styled("   ① enregistrer", blue));
            lines.push(Line::styled("   ② revenir à l'enregistré", blue));
            lines.push(Line::styled("   ④ outils", blue));
            " OUTILS · preset ".to_string()
        }
        None if t.tempo => {
            let clic = if s.metronome { "allumé" } else { "éteint" };
            lines.push(Line::styled(
                format!("   ♩ {:.0} ({})", s.heard_tempo_bpm(), s.tempo_source().label()),
                blue.add_modifier(Modifier::BOLD),
            ));
            lines.push(Line::raw(""));
            lines.push(Line::styled("   ① ② taper le tempo", blue));
            lines.push(Line::styled(format!("   ③ clic {clic}"), blue));
            lines.push(Line::styled("   ④ retour au jeu", blue));
            " OUTILS · tempo · clic ".to_string()
        }
        Some(l) => {
            let rows = s.tool_list_rows();
            if rows.is_empty() {
                lines.push(Line::styled("   aucun set dans la bibliothèque", Style::new().fg(theme::dim())));
            }
            for (i, label) in rows.iter().enumerate() {
                let on = i == l.at;
                lines.push(Line::styled(
                    format!(" {} {label}", if on { "▶" } else { " " }),
                    if on {
                        Style::new().fg(theme::on_accent()).bg(theme::tools()).add_modifier(Modifier::BOLD)
                    } else {
                        Style::new().fg(theme::text())
                    },
                ));
            }
            lines.push(Line::raw(""));
            lines.push(Line::styled(" ① ② viser · ③ choisir · ④ outils · 4 tenu : retour au jeu", blue));
            match l.kind {
                ListKind::Space => " OUTILS · espace ",
                ListKind::Instrument => " OUTILS · instrument ",
                ListKind::Set => " OUTILS · set ",
            }
            .to_string()
        }
        None => {
            let entries = pages.get(t.page).copied().unwrap_or(&[]);
            for (i, e) in entries.iter().enumerate() {
                lines.push(Line::from(vec![
                    Span::styled(
                        format!("   {} {}", ["①", "②", "③"][i], e.label()),
                        blue.add_modifier(Modifier::BOLD),
                    ),
                    Span::styled(format!(" ({})", e.hint()), Style::new().fg(theme::dim())),
                ]));
            }
            let more = if pages.len() > 1 { "page suivante, en boucle" } else { "retour au jeu" };
            lines.push(Line::styled(format!("   ④ ✕ sortir   · tenu : {more}"), blue));
            lines.push(Line::raw(""));
            lines.push(Line::styled(" le son ne change pas", Style::new().fg(theme::dim())));
            format!(" OUTILS · page {}/{} ", t.page + 1, pages.len())
        }
    };
    let h = (lines.len() as u16 + 2).min(area.height);
    let w = 76.min(area.width);
    let win = Rect {
        x: area.x + (area.width.saturating_sub(w)) / 2,
        y: area.y + (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, win);
    f.render_widget(Paragraph::new(lines).block(Block::bordered().title(title).border_style(blue)), win);
}

/// Le titre et les touches de l'écran où l'on est (`h`, § 11 de `browse-espaces.md`).
/// **`L` : choisir le set** (§ 7 de `docs/design/set.md`). `aucun set` rend la banque entière,
/// `＋ nouveau set…` en crée un vide (la suite du geste est l'US 4).
pub(super) fn render_set_picker(s: &State, f: &mut Frame, area: Rect) {
    let Some(p) = s.set_picker.as_ref() else { return };
    let rows: Vec<(String, String)> = p.sets.iter().map(|e| e.columns()).collect();
    let left = rows.iter().map(|(a, _)| a.chars().count()).max().unwrap_or(10).min(34);
    let mut lines: Vec<Line> = Vec::new();
    for (i, (a, b)) in rows.iter().enumerate() {
        let on = i == p.cursor;
        lines.push(Line::from(vec![
            Span::styled(
                format!(" {} {:<left$}  ", if on { "▶" } else { " " }, a, left = left),
                if on {
                    Style::new().fg(theme::on_accent()).bg(theme::set()).add_modifier(Modifier::BOLD)
                } else {
                    Style::new()
                },
            ),
            Span::styled(b.clone(), Style::new().fg(theme::dim())),
        ]));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled("  ↑↓ choisir · Entrée activer · Échap fermer", Style::new().fg(theme::dim())));
    let h = (lines.len() as u16 + 2).min(area.height);
    let w = (left as u16 + 56).min(area.width);
    let win = Rect {
        x: area.x + (area.width.saturating_sub(w)) / 2,
        y: area.y + (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, win);
    f.render_widget(
        Paragraph::new(lines)
            .block(Block::bordered().title(" Choisir le set ").border_style(Style::new().fg(theme::set()))),
        win,
    );
}

/// Le titre et les touches de l'écran où l'on est (`h`, § 11 de `browse-espaces.md`).
///
/// **Dérivée de la table** : écrites ici une par une, les paires (touche, explication) seraient une
/// copie du dispatch que rien ne vérifie. Ne reste ici que ce que la table ne peut pas porter : le
/// **titre** et les **notes** en gris.
fn help_lines(s: &State) -> (String, Vec<Line<'static>>) {
    // l'aide s'ouvre AU-DESSUS d'un contexte : c'est celui du dessous qu'elle explique
    let ctx = s.context_under_help();
    let mut v: Vec<Line<'static>> = bindings(ctx).iter().map(|b| key_line(b.label, b.what)).collect();
    // l'alignement sur le DI n'est pas une touche, mais c'est la question qu'on se pose devant un
    // gain qui ne fait rien : l'étage grisé en bout de synoptique
    if matches!(ctx, Context::Chain | Context::ChainMerge) && s.level_match {
        v.push(key_line(
            "niveau DI",
            "volume aligné sur le DI : l'étage grisé annule les blocs gain (reste la saturation)",
        ));
    }
    // le pédalier : ses gestes, sous les touches, avec leur numéro de switch (ADR 0014) — une fois
    // qu'un pédalier a parlé : sans lui, ces lignes ne servent à rien et poussent les touches
    let feet = crate::browse::state::bindings::foot::foot_bindings(ctx);
    if s.pedal.seen && !feet.is_empty() {
        v.push(Line::raw(""));
        v.push(Line::styled("au pied", Style::new().fg(theme::dim())));
        v.extend(feet.iter().map(|f| key_line(foot_label(f.gesture), f.what)));
    }
    let notes = help_notes(s, ctx);
    if !notes.is_empty() {
        v.push(Line::raw(""));
        for n in notes {
            v.push(Line::styled(n, Style::new().fg(theme::dim())));
        }
    }
    (help_title(s, ctx), v)
}

/// Le nom d'un geste au pied tel que l'écran l'écrit : ① pour un appui bref, « 1 tenu » pour un
/// maintien.
fn foot_label(g: crate::browse::state::bindings::foot::FootGesture) -> &'static str {
    use crate::browse::state::bindings::foot::FootGesture as G;
    const TAP: [&str; 4] = ["①", "②", "③", "④"];
    const HOLD: [&str; 4] = ["1 tenu", "2 tenu", "3 tenu", "4 tenu"];
    match g {
        G::Tap(i) => TAP.get(i).copied().unwrap_or("?"),
        G::Hold(i) => HOLD.get(i).copied().unwrap_or("?"),
    }
}

/// Le titre de l'overlay : il dit **où l'on est**, ce que la liste de touches ne dit pas.
fn help_title(s: &State, ctx: Context) -> String {
    match ctx {
        Context::Stage | Context::StageQuit => "La scène".into(),
        Context::Help => "Aide".into(),
        Context::ConfirmQuit | Context::ConfirmQuitEmpty => "Quitter ?".into(),
        Context::ConfirmSwitch => "La chaîne sans nom n'est pas enregistrée".into(),
        Context::AskRevert => "Revenir au preset enregistré ?".into(),
        Context::Tools => "Outils".into(),
        Context::ToolsList => "Outils · espace".into(),
        Context::ToolsTempo => "Outils · tempo · clic".into(),
        Context::ToolsPreset => "Outils · preset".into(),
        Context::Tuner => "Accordeur · la basse est coupée".into(),
        Context::Send => "Mettre le son du banc dans la chaîne".into(),
        Context::Place => "Où poser le bloc".into(),
        Context::Editor | Context::EditorTyping => "Modifier et calibrer le modèle (e)".into(),
        Context::Bank => "Banque de presets".into(),
        Context::Catalog => "Catalogue des blocs".into(),
        Context::Picker | Context::PickerFiltering => {
            let quoi = if s.picker.as_ref().is_some_and(|p| p.nam) { "le modèle" } else { "l'IR" };
            format!("Chaîne · choisir {quoi} d'un bloc")
        }
        Context::SetPicker => "Choisir le set".into(),
        Context::Set => "Set — la vue scène".into(),
        Context::SetEdit | Context::SetEditTyping | Context::SetEditPicking | Context::SetEditRemove => {
            format!("✎ Éditer le set — {}", s.set.as_ref().map(|x| x.stem.as_str()).unwrap_or(""))
        }
        Context::ChainMerge => "Chaîne · sortie du parallèle (◇)".into(),
        Context::Params => "Chaîne · réglages".into(),
        Context::Chain => "Chaîne · le synoptique est l'éditeur".into(),
        Context::Naming | Context::Filtering | Context::Models | Context::Irs | Context::Blend => {
            let tab = match s.tab {
                Tab::Models => "Modèles",
                Tab::Irs => "IR",
                Tab::Blend => "Mélange",
            };
            format!("Bibliothèque · {tab} (banc d'essai)")
        }
    }
}

/// Les notes en gris : ce qu'il faut savoir et qui n'est pas une touche.
fn help_notes(s: &State, ctx: Context) -> Vec<String> {
    match ctx {
        Context::Stage | Context::StageQuit => vec![
            "  Rien ne s'édite ici : pas de preset, pas de bibliothèque, pas de choix de set.".into(),
            "  Pour régler quelque chose, quitte et ouvre `namfoop browse`.".into(),
        ],
        Context::Bank => {
            vec![" Les presets vivent dans library/presets/ ; un son manquant est signalé en rouge.".into()]
        }
        Context::Picker | Context::PickerFiltering => {
            vec![" Tant que tu n'as pas validé, la chaîne n'est pas modifiée.".into()]
        }
        Context::ChainMerge => {
            vec![" Les branches se somment ici. Ses réglages propres (niveau, mix) viendront.".into()]
        }
        Context::SetPicker if s.set.is_none() => {
            vec![" Aucun set actif : la banque entière répond à PgDn / PgUp, en boucle.".into()]
        }
        _ => {
            let _ = s;
            Vec::new()
        }
    }
}

/// L'overlay d'aide (`h`) : les touches de l'écran où l'on est, par-dessus tout l'écran.
pub(super) fn render_help(s: &State, area: Rect, f: &mut Frame) {
    let (what, mut lines) = help_lines(s);
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        " h ou n'importe quelle touche : fermer cette aide",
        Style::new().fg(theme::dim()),
    ));
    let title = format!(" Aide · {what} ");
    let w = (lines.iter().map(|l| l.width()).max().unwrap_or(40).max(title.chars().count()) as u16 + 4)
        .min(area.width);
    let h = (lines.len() as u16 + 2).min(area.height);
    let at = Rect {
        x: area.x + (area.width.saturating_sub(w)) / 2,
        y: area.y + (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, at);
    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .border_style(Style::new().fg(theme::key()))
                .title(Span::styled(title, Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)))
                .style(Style::new().bg(theme::popup_bg())),
        ),
        at,
    );
}

/// La **banque** de presets (`P`) : fenêtre `Presets` et leur nombre, le filtre quand on filtre,
/// une ligne par preset avec sa chaîne. `♪` marque le preset qui joue, `●` un preset aux réglages
/// non enregistrés, `✕` un preset illisible (§ 14). La ligne d'un preset est la cible de ses messages.
pub(super) fn render_bank(s: &State, area: Rect, f: &mut Frame) {
    let Some(bank) = s.bank.as_ref() else { return };
    let rows = s.bank_rows();
    let cur = s.bank_cursor();
    let said = |targets: &[Target], rest: Style| crate::notice::ui::style(&s.message, s.now(), targets, rest);
    let mut lines = Vec::new();
    if bank.filtering || !bank.filter.is_empty() {
        lines.push(Line::from(vec![
            Span::styled(" filtre ", said(&[Target::Filter], Style::new().fg(theme::dim()))),
            Span::styled(
                format!("{}{}", bank.filter, if bank.filtering { "▏" } else { "" }),
                Style::new().fg(theme::typed()),
            ),
        ]));
    }
    if s.presets.is_empty() {
        // un écran vide dit ce qui manque, et l'action qui le remplit (§ 6)
        let empty = said(&[Target::Empty], Style::new().fg(theme::dim()));
        lines.push(Line::from(vec![Span::raw("   Aucun preset · "), Span::styled("S enregistrer", empty)]));
    }
    let name_w = rows.iter().map(|&i| s.presets[i].name.chars().count()).max().unwrap_or(0).min(32);
    let shown = window(rows.len(), cur, (area.height as usize).saturating_sub(5).max(1));
    let rest = rows.len() - shown.end;
    for k in shown {
        let i = rows[k];
        let p = &s.presets[i];
        let broken = p.chain.is_none() || crate::notice::ui::mark(&s.message, Target::Row(i)) == Some("✕");
        let playing = s.preset.as_ref().is_some_and(|r| r.path == p.path);
        let rest_style = if k == cur {
            Style::new().fg(theme::on_accent()).bg(theme::key())
        } else if playing {
            Style::new().fg(theme::ok()).add_modifier(Modifier::BOLD)
        } else {
            Style::new()
        };
        lines.push(Line::from(vec![
            cursor_span(k == cur),
            Span::styled(
                if playing { "♪ " } else { "  " },
                Style::new().fg(theme::ok()).add_modifier(Modifier::BOLD),
            ),
            Span::styled(format!("{:<w$}", p.name, w = name_w), said(&[Target::Row(i)], rest_style)),
            Span::styled(
                match (broken, s.has_draft(i)) {
                    (true, _) => " ✕ ",
                    (false, true) => " ● ",
                    _ => "   ",
                },
                Style::new().fg(if broken { theme::error() } else { theme::warn() }),
            ),
            Span::styled(s.preset_line(i), Style::new().fg(theme::dim())),
        ]));
    }
    if rest > 0 {
        lines.push(Line::styled(format!("   … {rest} de plus"), Style::new().fg(theme::dim())));
    }
    let title = Line::from(vec![
        Span::styled(" Presets", Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)),
        Span::styled(format!(" · {} ", s.presets.len()), Style::new().fg(theme::dim())),
    ]);
    let w =
        (lines.iter().map(|l| l.width()).max().unwrap_or(40).max(title.width()) as u16 + 4).min(area.width);
    let h = (lines.len() as u16 + 2).min(area.height);
    let at = Rect {
        x: area.x + (area.width.saturating_sub(w)) / 2,
        y: area.y + (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, at);
    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .border_style(Style::new().fg(theme::key()))
                .title(title)
                .style(Style::new().bg(theme::popup_bg())),
        ),
        at,
    );
}
