//! Les **fenêtres** de `browse`, dessinées par-dessus l'écran : « Modifications non enregistrées »
//! (`q`, § 8 de `browse-chaine.md`) et « Mettre « … » dans la chaîne » (Entrée dans la
//! Bibliothèque, § 4 de `browse-espaces.md`). La fenêtre du catalogue est dans `ui/fx.rs`.

use super::super::state::preset::Pending;
use super::*;
use crate::browse::state::bindings::bindings;
use crate::browse::state::context::Context;

/// Fenêtre « Modifications non enregistrées » (`q`) : dit ce qui serait perdu, et n'offre qu'un
/// geste volontaire pour quitter (`Q` majuscule). Elle se dessine en dernier, par-dessus l'onglet.
pub(super) fn render_confirm_quit(s: &State, body: Rect, f: &mut Frame) {
    // la scène (§ 9) : rien ne s'enregistre ici, donc la question est simple — mais elle est posée,
    // parce que couper le son d'un concert sur une touche serait pire
    if s.locked {
        let lines = vec![
            Line::raw("  Le set joue."),
            Line::raw(""),
            Line::from(vec![
                Span::styled("  Q", Style::new().fg(theme::danger()).add_modifier(Modifier::BOLD)),
                Span::raw("       quitter la scène"),
            ]),
            Line::from(vec![
                Span::styled("  Échap", Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)),
                Span::raw("   rester (par défaut)"),
            ]),
        ];
        let w = (lines.iter().map(|l| l.width()).max().unwrap_or(0) as u16 + 4).min(body.width);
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
                    .title(Span::styled(
                        " Quitter la scène ? ",
                        Style::new().fg(theme::warn()).add_modifier(Modifier::BOLD),
                    ))
                    .style(Style::new().bg(theme::popup_bg())),
            ),
            area,
        );
        return;
    }
    let empty = s.empty_chain_warning();
    let mut lines = Vec::new();
    // chaîne vide alors que le banc joue un son : on le signale toujours (§ 9)
    if let Some(what) = &empty {
        lines.push(Line::from(Span::styled(
            format!("Tu écoutes au banc {what}, mais ce son n'est"),
            Style::new().fg(theme::warn()),
        )));
        lines.push(Line::from(Span::styled(
            "pas dans la chaîne : la commande affichée en quittant ne le jouera pas.",
            Style::new().fg(theme::warn()),
        )));
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::styled("  Entrée", Style::new().fg(theme::ok()).add_modifier(Modifier::BOLD)),
            Span::raw("  le mettre dans la chaîne et rester (2 pour la voir)"),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  Q", Style::new().fg(theme::danger()).add_modifier(Modifier::BOLD)),
            Span::raw("       quitter quand même"),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  Échap", Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)),
            Span::raw("   rester (par défaut)"),
        ]));
    }
    let unsaved = s.unsaved();
    if !unsaved.is_empty() {
        if empty.is_some() {
            lines.push(Line::raw(""));
        }
        lines.push(Line::from(Span::styled(
            "Ceci n'est pas enregistré :",
            Style::new().add_modifier(Modifier::BOLD),
        )));
        for what in unsaved {
            lines.push(Line::from(Span::styled(format!("  • {what}"), Style::new().fg(theme::warn()))));
        }
    }
    if empty.is_none() {
        lines.push(Line::raw(""));
        lines.push(Line::from(vec![
            Span::styled("  Q", Style::new().fg(theme::danger()).add_modifier(Modifier::BOLD)),
            Span::raw("     quitter sans enregistrer"),
        ]));
        lines.push(Line::from(vec![
            Span::styled("  Échap", Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)),
            Span::raw(" ou toute autre touche : rester (par défaut)"),
        ]));
    }

    let w = lines.iter().map(|l| l.width()).max().unwrap_or(0) as u16 + 4;
    let w = w.min(body.width);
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
                .title(Span::styled(
                    if empty.is_some() {
                        " La chaîne est vide "
                    } else {
                        " Modifications non enregistrées "
                    },
                    Style::new().fg(theme::warn()).add_modifier(Modifier::BOLD),
                ))
                .style(Style::new().bg(theme::popup_bg())),
        ),
        area,
    );
}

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
    use crate::browse::state::tools::SPACES;
    let Some(t) = s.tools.as_ref() else { return };
    let pages = s.tool_pages();
    let blue = Style::new().fg(theme::tools());
    let mut lines: Vec<Line> = Vec::new();
    let title = match t.list {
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
        Some(cur) => {
            for (i, (_, _, label)) in SPACES.iter().enumerate() {
                let on = i == cur;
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
            " OUTILS · espace ".to_string()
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
pub(super) fn foot_label(g: crate::browse::state::bindings::foot::FootGesture) -> &'static str {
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
        Context::Stage | Context::StageQuit => "🔒 run --set — la scène".into(),
        Context::Help => "Aide".into(),
        Context::ConfirmQuit | Context::ConfirmQuitEmpty => "Quitter ?".into(),
        Context::ConfirmSwitch => "Modifications non enregistrées".into(),
        Context::Tools => "Outils".into(),
        Context::ToolsList => "Outils · espace".into(),
        Context::ToolsTempo => "Outils · tempo · clic".into(),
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

/// La **banque** de presets (`P`) : la liste, le filtre `/`, et la chaîne de chacun en une
/// ligne. Un preset dont un son manque est grisé, avec la raison à la place de sa chaîne.
pub(super) fn render_bank(s: &State, area: Rect, f: &mut Frame) {
    let Some(bank) = s.bank.as_ref() else { return };
    let rows = s.bank_rows();
    let cur = s.bank_cursor();
    let mut lines = vec![if bank.filtering || !bank.filter.is_empty() {
        Line::from(vec![
            Span::styled(" filtre : ", Style::new().fg(theme::key())),
            Span::raw(format!("{}{}", bank.filter, if bank.filtering { "█" } else { "" })),
        ])
    } else {
        Line::styled(" / pour filtrer", Style::new().fg(theme::dim()))
    }];
    if rows.is_empty() {
        lines.push(Line::styled(
            if s.presets.is_empty() {
                "   aucun preset : S enregistre la chaîne dans library/presets/"
            } else {
                "   rien ne correspond au filtre"
            },
            Style::new().fg(theme::dim()),
        ));
    }
    let name_w = rows.iter().map(|&i| s.presets[i].name.chars().count()).max().unwrap_or(0).min(32);
    let shown = window(rows.len(), cur, (area.height as usize).saturating_sub(7).max(1));
    let rest = rows.len() - shown.end;
    for k in shown {
        let i = rows[k];
        let p = &s.presets[i];
        let broken = p.chain.is_none();
        let courant = s.preset.as_ref().is_some_and(|r| r.path == p.path);
        lines.push(Line::from(vec![
            cursor_span(k == cur),
            Span::styled(format!("{:<6}", p.id), Style::new().fg(theme::dim())),
            Span::styled(
                format!("{:<w$}", p.name, w = name_w),
                if broken {
                    Style::new().fg(theme::dim())
                } else if courant {
                    Style::new().fg(theme::ok()).add_modifier(Modifier::BOLD)
                } else {
                    Style::new()
                },
            ),
            Span::styled(
                format!("  {}", s.preset_line(i)),
                if broken { Style::new().fg(theme::error()) } else { Style::new().fg(theme::dim()) },
            ),
            Span::styled(if courant { "  ◀ en place" } else { "" }, Style::new().fg(theme::ok())),
        ]));
    }
    if rest > 0 {
        lines.push(Line::styled(format!("   … {rest} de plus"), Style::new().fg(theme::dim())));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        "  ↑↓ choisir · Entrée charger · / filtrer · Échap fermer · S enregistrer la chaîne",
        Style::new().fg(theme::dim()),
    ));
    let title = " Banque de presets ";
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

/// « La chaîne n'est pas enregistrée » : demandé **une fois** avant de charger un autre preset ou
/// de repartir d'une chaîne vierge (`n`).
pub(super) fn render_confirm_switch(s: &State, body: Rect, f: &mut Frame) {
    let what = match s.pending_switch {
        Some(Pending::New) => "Repartir d'une chaîne vierge remplacerait la chaîne en cours.".to_string(),
        Some(Pending::Preset(i)) => format!(
            "Charger « {} » remplacerait la chaîne en cours.",
            s.presets.get(i).map(|p| p.name.as_str()).unwrap_or_default()
        ),
        None => String::new(),
    };
    let mut lines = vec![Line::from(Span::styled(what, Style::new().fg(theme::warn())))];
    for what in s.unsaved() {
        lines.push(Line::from(Span::styled(format!("  • {what}"), Style::new().fg(theme::warn()))));
    }
    lines.push(Line::raw(""));
    let go = if s.pending_switch == Some(Pending::New) { "repartir" } else { "charger" };
    for (k, t) in [
        ("  S", format!("      enregistrer la chaîne, puis {go}")),
        ("  Entrée", format!(" {go} quand même")),
        ("  Échap", "  rester (par défaut)".to_string()),
    ] {
        lines.push(Line::from(vec![
            Span::styled(k, Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)),
            Span::raw(t),
        ]));
    }
    let w = (lines.iter().map(|l| l.width()).max().unwrap_or(0) as u16 + 4).min(body.width);
    let h = (lines.len() as u16 + 2).min(body.height);
    let at = Rect {
        x: body.x + (body.width.saturating_sub(w)) / 2,
        y: body.y + (body.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, at);
    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(Span::styled(
                    " La chaîne n'est pas enregistrée ",
                    Style::new().fg(theme::warn()).add_modifier(Modifier::BOLD),
                ))
                .style(Style::new().bg(theme::popup_bg())),
        ),
        at,
    );
}
