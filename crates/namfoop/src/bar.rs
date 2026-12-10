//! **La mise en page de la barre du bas** (`docs/design/regles-interface.md` § 3), la même pour
//! tous les écrans plein écran : un écran apporte ses entrées, la barre les range.
//!
//! Deux barres. Celle des **touches** ([`keys`]) pose les sorties (l'aide, quitter) à droite de
//! la première ligne, où on les retrouve d'un écran à l'autre, et retire des entrées plutôt que
//! d'en couper une. Celle du **pédalier** ([`switches`]) a quatre colonnes, une par switch : la
//! frappe sur la première ligne, le maintien dessous.
//!
//! Tout se compte en cellules de terminal, pas en caractères. Ce module ne sait rien de l'écran
//! qui l'appelle : ni ses touches, ni ses commandes.

use crate::theme;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};

/// La marge, à gauche comme à droite.
const MARGIN: usize = 1;
/// Ce qui sépare deux entrées d'une même ligne.
const GAP: &str = "   ";
/// Ce qui remplace les entrées retirées : le reste se lit dans l'aide.
const MORE: &str = "…";
/// Les switchs, dans l'ordre du pédalier.
const GLYPHS: [&str; 4] = ["①", "②", "③", "④"];
/// Un switch sans commande.
const NOTHING: &str = "—";
/// Ce qui précède le maintien, sur la deuxième ligne.
const HELD: &str = "  tenu ";

/// La largeur d'un texte, en cellules.
fn cells(text: &str) -> usize {
    Span::raw(text).width()
}

/// **La barre des touches** : les `entries` (« touche verbe ») à gauche, sur une ligne ou deux,
/// et les `exits` (l'aide, quitter) **à droite de la première**, quelle que soit la largeur.
///
/// Quand la place manque, les **dernières** entrées sont retirées, jamais une entrée coupée ni
/// une sortie : la table d'un écran va du geste principal aux sorties, donc ce qui part est ce
/// dont on a le moins besoin, et [`MORE`] dit qu'il en reste dans l'aide. La deuxième ligne n'est
/// rendue que si elle porte quelque chose.
pub fn keys<A: AsRef<str>, B: AsRef<str>>(entries: &[A], exits: &[B], width: u16) -> Vec<Line<'static>> {
    let room = (width as usize).saturating_sub(2 * MARGIN);
    let exits = exits.iter().map(AsRef::as_ref).collect::<Vec<_>>().join(GAP);
    let first = if exits.is_empty() { room } else { room.saturating_sub(cells(&exits) + cells(GAP)) };
    let entries: Vec<&str> = entries.iter().map(AsRef::as_ref).filter(|e| !e.is_empty()).collect();
    // de toutes les entrées à aucune : la première mise en page qui tient gagne
    let (one, two) = (0..=entries.len())
        .rev()
        .find_map(|kept| {
            let mut parts = entries[..kept].to_vec();
            if kept < entries.len() {
                parts.push(MORE);
            }
            lay(&parts, first, room)
        })
        .unwrap_or_default();

    let grey = Style::new().fg(theme::dim());
    let mut top = vec![Span::raw(" ".repeat(MARGIN)), Span::styled(one.clone(), grey)];
    if !exits.is_empty() {
        top.push(Span::raw(" ".repeat(room.saturating_sub(cells(&one) + cells(&exits)))));
        top.push(Span::styled(exits, grey));
    }
    let mut lines = vec![Line::from(top)];
    if !two.is_empty() {
        lines.push(Line::from(vec![Span::raw(" ".repeat(MARGIN)), Span::styled(two, grey)]));
    }
    lines
}

/// Range des entrées sur deux lignes de `first` puis `second` cellules, sans en couper aucune ni
/// en changer l'ordre. `None` : elles ne tiennent pas.
fn lay(parts: &[&str], first: usize, second: usize) -> Option<(String, String)> {
    let mut lines = [String::new(), String::new()];
    let rooms = [first, second];
    let mut at = 0;
    for part in parts {
        loop {
            let line = &mut lines[at];
            let needed = cells(line) + if line.is_empty() { 0 } else { cells(GAP) } + cells(part);
            if needed <= rooms[at] {
                if !line.is_empty() {
                    line.push_str(GAP);
                }
                line.push_str(part);
                break;
            }
            at += 1;
            if at == lines.len() {
                return None;
            }
        }
    }
    let [one, two] = lines;
    Some((one, two))
}

/// Ce que fait un switch du pédalier, à la frappe et au maintien. `None` : rien. `look` : le style
/// de sa frappe, quand l'écran en donne un (un éclat, le morceau visé) ; sinon celui de la barre.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Switch {
    pub tap: Option<String>,
    pub hold: Option<String>,
    pub look: Option<Style>,
}

/// **La barre du pédalier** : quatre colonnes de même largeur, une par switch. La frappe sur la
/// première ligne, après le signe du switch ; le maintien dessous, précédé de « tenu ». Un switch
/// sans commande à la frappe montre `—`, sans maintien il laisse sa deuxième ligne vide.
///
/// Une colonne ne déborde jamais sur sa voisine : un texte trop long pour elle finit par `…`.
/// C'est la place du switch qui se retrouve d'un regard, pas la fin de son libellé.
pub fn switches(switches: &[Switch; 4], width: u16) -> Vec<Line<'static>> {
    let column = (width as usize).saturating_sub(MARGIN) / switches.len();
    let grey = Style::new().fg(theme::dim());
    let mut top = vec![Span::raw(" ".repeat(MARGIN))];
    let mut bottom = top.clone();
    for (glyph, switch) in GLYPHS.iter().zip(switches) {
        // une cellule au moins sépare deux colonnes
        let room = column.saturating_sub(1);
        let (text, style) = match &switch.tap {
            Some(tap) => (clip(tap, room.saturating_sub(cells(glyph) + 1)), Style::new()),
            None => (NOTHING.to_string(), grey),
        };
        let style = switch.look.unwrap_or(style);
        let used = cells(glyph) + 1 + cells(&text);
        top.push(Span::styled(*glyph, Style::new().add_modifier(Modifier::BOLD)));
        top.push(Span::styled(format!(" {text}"), style));
        top.push(Span::raw(" ".repeat(column.saturating_sub(used))));
        match &switch.hold {
            Some(hold) => {
                let text = clip(hold, room.saturating_sub(cells(HELD)));
                let used = cells(HELD) + cells(&text);
                bottom.push(Span::styled(HELD, Style::new().fg(theme::faint())));
                bottom.push(Span::styled(text, grey));
                bottom.push(Span::raw(" ".repeat(column.saturating_sub(used))));
            }
            None => bottom.push(Span::raw(" ".repeat(column))),
        }
    }
    vec![Line::from(top), Line::from(bottom)]
}

/// Un texte ramené à `room` cellules : entier s'il y tient, sinon coupé et fini par `…`.
fn clip(text: &str, room: usize) -> String {
    if cells(text) <= room {
        return text.to_string();
    }
    let mut out = String::new();
    for c in text.chars() {
        if cells(&out) + cells(c.encode_utf8(&mut [0; 4])) + cells(MORE) > room {
            break;
        }
        out.push(c);
    }
    format!("{}{MORE}", out.trim_end())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(lines: &[Line]) -> Vec<String> {
        lines.iter().map(|l| l.spans.iter().map(|s| s.content.as_ref()).collect()).collect()
    }

    const ENTRIES: [&str; 6] =
        ["PgDn/PgUp son", "↑↓ morceau", "Espace battue", "* tap", "k clic", "u accordeur"];
    const EXITS: [&str; 2] = ["h aide", "q quitter"];

    #[test]
    fn exits_sit_at_the_right_of_the_first_line() {
        let t = text(&keys(&ENTRIES, &EXITS, 111));
        assert_eq!(t.len(), 1, "tout tient sur une ligne : {t:?}");
        assert_eq!(cells(&t[0]), 110, "jusqu'à la marge de droite : {t:?}");
        assert!(
            t[0].starts_with(" PgDn/PgUp son   ↑↓ morceau   Espace battue   * tap   k clic   u accordeur ")
        );
        assert!(t[0].ends_with("   h aide   q quitter"), "{t:?}");
    }

    #[test]
    fn entries_flow_onto_a_second_line_and_exits_stay_on_the_first() {
        let t = text(&keys(&ENTRIES, &EXITS, 60));
        assert_eq!(t.len(), 2, "{t:?}");
        assert!(t[0].ends_with("h aide   q quitter") && cells(&t[0]) == 59, "{t:?}");
        assert_eq!(t[0].trim_end_matches("h aide   q quitter").trim_end(), " PgDn/PgUp son   ↑↓ morceau");
        assert_eq!(t[1], " Espace battue   * tap   k clic   u accordeur");
    }

    /// Quand la place manque, ce sont des entrées qui partent — les dernières, entières — et
    /// jamais les sorties, ni un morceau d'entrée.
    #[test]
    fn entries_are_removed_whole_and_exits_never_are() {
        for width in (20..=111).rev() {
            let t = text(&keys(&ENTRIES, &EXITS, width));
            assert!(t.len() <= 2, "{width} : deux lignes au plus : {t:?}");
            assert!(t[0].ends_with("h aide   q quitter"), "{width} : les sorties à droite : {t:?}");
            assert_eq!(cells(&t[0]), width as usize - 1, "{width} : à la marge de droite : {t:?}");
            let shown: Vec<&str> = t
                .iter()
                .flat_map(|l| l.trim_end_matches("h aide   q quitter").split(GAP))
                .map(str::trim)
                .filter(|p| !p.is_empty())
                .collect();
            let kept = shown.iter().filter(|p| **p != MORE).count();
            assert_eq!(shown[..kept], ENTRIES[..kept], "{width} : entières et dans l'ordre : {t:?}");
            assert_eq!(shown.len() > kept, kept < ENTRIES.len(), "{width} : `…` dit qu'il en manque : {t:?}");
            for l in &t {
                assert!(cells(l) < width as usize, "{width} : rien ne dépasse : {t:?}");
            }
        }
        // 30 colonnes : la première ligne n'a plus de place que pour les sorties
        assert_eq!(
            text(&keys(&ENTRIES, &EXITS, 30)),
            ["           h aide   q quitter", " PgDn/PgUp son   …"]
        );
    }

    #[test]
    fn a_bar_without_exits_uses_the_whole_line() {
        let t = text(&keys(&["↑↓ choisir", "Entrée valider", "Échap annuler"], &[] as &[&str], 80));
        assert_eq!(t, [" ↑↓ choisir   Entrée valider   Échap annuler"]);
        let none: [&str; 0] = [];
        assert_eq!(text(&keys(&none, &none, 80)), [" "]);
    }

    fn switch(tap: Option<&str>, hold: Option<&str>) -> Switch {
        Switch { tap: tap.map(str::to_string), hold: hold.map(str::to_string), look: None }
    }

    fn pedal() -> [Switch; 4] {
        [
            switch(Some("son 1 · SVT clair"), Some("◀ morceau")),
            switch(Some("son 2 · Muff fuzz"), Some("morceau ▶")),
            switch(None, Some("accordeur")),
            switch(Some("♩ tap tempo"), None),
        ]
    }

    #[test]
    fn the_pedal_bar_has_four_columns_tap_above_hold_below() {
        let t = text(&switches(&pedal(), 111));
        assert_eq!(t.len(), 2);
        let column = 110 / 4;
        for (line, starts) in [
            (&t[0], ["① son 1", "② son 2", "③ —", "④ ♩ tap tempo"]),
            (&t[1], ["  tenu ◀", "  tenu m", "  tenu a", ""]),
        ] {
            let cells: Vec<char> = line.chars().collect();
            for (i, start) in starts.iter().enumerate() {
                let at = MARGIN + i * column;
                let got: String = cells[at..at + start.chars().count()].iter().collect();
                assert_eq!(&got, start, "colonne {} à la cellule {at} : {line:?}", i + 1);
            }
        }
        assert_eq!(
            t[0].trim_end(),
            " ① son 1 · SVT clair        ② son 2 · Muff fuzz        ③ —                        ④ ♩ tap tempo"
        );
        assert_eq!(
            t[1].trim_end(),
            "   tenu ◀ morceau             tenu morceau ▶             tenu accordeur"
        );
    }

    #[test]
    fn a_switch_without_a_command_shows_a_dash_and_no_hold() {
        let t = text(&switches(
            &[switch(None, None), switch(None, None), switch(None, None), switch(None, None)],
            80,
        ));
        assert_eq!(t[0].trim_end(), " ① —                ② —                ③ —                ④ —");
        assert_eq!(t[1].trim(), "", "aucun maintien : la deuxième ligne reste vide");
    }

    /// Sur 80 colonnes une colonne fait 19 cellules : un libellé trop long y finit par `…`, et la
    /// colonne suivante commence quand même à sa place.
    #[test]
    fn a_column_never_spills_into_the_next() {
        let t = text(&switches(&pedal(), 80));
        let column = 79 / 4;
        for line in &t {
            let cells: Vec<char> = line.chars().collect();
            assert_eq!(cells.len(), MARGIN + 4 * column, "{line:?}");
            for i in 1..4 {
                assert_eq!(cells[MARGIN + i * column - 1], ' ', "une cellule sépare les colonnes : {line:?}");
            }
        }
        assert!(t[0].starts_with(" ① son 1 · SVT cla… ② son 2 · Muff fu… ③ —"), "{t:?}");
        assert_eq!(clip("son 1 · SVT clair", 17), "son 1 · SVT clair");
        assert_eq!(clip("son 1 · SVT clair", 10), "son 1 · S…");
    }
}
