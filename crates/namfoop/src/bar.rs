//! **La mise en page de la barre du bas** (`docs/design/regles-interface.md` § 3), la même pour
//! tous les écrans plein écran : un écran apporte ses entrées, la barre les range.
//!
//! Deux barres. Celle des **touches** ([`keys`]) pose les sorties (l'aide, quitter) à droite de
//! la première ligne, où on les retrouve d'un écran à l'autre, et retire des entrées plutôt que
//! d'en couper une ; ses entrées coulent d'une ligne à l'autre, ou gardent chacune la sienne.
//! Celle du **pédalier** ([`switches`]) a quatre colonnes, une par switch : la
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

/// **Une entrée de la barre des touches** (« touche verbe »), telle que l'écran la donne.
///
/// `look` : son style, que l'écran calcule — au repos ([`rest`]), éteinte parce qu'elle ne vaut
/// pas ici ([`theme::bar_off`]), ou allumée par un éclat (`notice::ui::style`). `row` : la ligne
/// où elle est **fixée** (0 la première, 1 la seconde) ; sans ligne, elle suit la précédente.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub text: String,
    pub look: Style,
    pub row: Option<u8>,
}

impl Entry {
    /// Une entrée au repos, sans ligne fixée.
    pub fn new(text: impl Into<String>) -> Self {
        Self { text: text.into(), look: rest(), row: None }
    }
}

/// Le style de la barre au repos.
pub fn rest() -> Style {
    Style::new().fg(theme::dim())
}

/// Ce qu'une ligne de la barre porte : une entrée, désignée par sa place, ou [`MORE`].
#[derive(Clone, Copy, Debug, PartialEq)]
enum Part {
    Entry(usize),
    More,
}

/// **La barre des touches** : les `entries` à gauche, sur une ligne ou deux, et les `exits`
/// (l'aide, quitter) **à droite de la première**, quelle que soit la largeur.
///
/// Deux mises en page. Sans ligne fixée, les entrées **coulent** de la première ligne à la
/// seconde. Dès qu'une entrée a sa ligne (`Entry::row`), chaque entrée reste sur la sienne : la
/// barre garde sa forme quand le curseur bouge, et ce qui ne vaut pas ici passe en gris au lieu de
/// disparaître.
///
/// Quand la place manque, les **dernières** entrées sont retirées — d'une ligne fixée, les
/// siennes —, jamais une entrée coupée ni une sortie : la table d'un écran va du geste principal
/// aux sorties, donc ce qui part est ce dont on a le moins besoin, et [`MORE`] dit qu'il en reste
/// dans l'aide. La deuxième ligne n'est rendue que si elle porte quelque chose.
pub fn keys(entries: &[Entry], exits: &[Entry], width: u16) -> Vec<Line<'static>> {
    let room = (width as usize).saturating_sub(2 * MARGIN);
    let exit_parts: Vec<Part> = (0..exits.len()).map(Part::Entry).collect();
    let exits_w = span_width(exits, &exit_parts);
    let first = if exits.is_empty() { room } else { room.saturating_sub(exits_w + cells(GAP)) };
    let ids: Vec<usize> = (0..entries.len()).filter(|i| !entries[*i].text.is_empty()).collect();
    let [one, two] = if ids.iter().any(|i| entries[*i].row.is_some()) {
        let mut rows = [Vec::new(), Vec::new()];
        let mut at = 0;
        for i in ids {
            at = entries[i].row.map_or(at, |r| usize::from(r).min(1));
            rows[at].push(i);
        }
        [fit(entries, &rows[0], first), fit(entries, &rows[1], room)]
    } else {
        // de toutes les entrées à aucune : la première mise en page qui tient gagne
        (0..=ids.len())
            .rev()
            .find_map(|kept| lay(entries, &prefix(&ids, kept), first, room))
            .unwrap_or_default()
    };

    let mut top = vec![Span::raw(" ".repeat(MARGIN))];
    top.extend(spans(entries, &one));
    if !exits.is_empty() {
        top.push(Span::raw(" ".repeat(room.saturating_sub(span_width(entries, &one) + exits_w))));
        top.extend(spans(exits, &exit_parts));
    }
    let mut lines = vec![Line::from(top)];
    if !two.is_empty() {
        let mut bottom = vec![Span::raw(" ".repeat(MARGIN))];
        bottom.extend(spans(entries, &two));
        lines.push(Line::from(bottom));
    }
    lines
}

/// Les `kept` premières entrées de `ids`, suivies de [`MORE`] s'il en manque.
fn prefix(ids: &[usize], kept: usize) -> Vec<Part> {
    let mut parts: Vec<Part> = ids[..kept].iter().map(|i| Part::Entry(*i)).collect();
    if kept < ids.len() {
        parts.push(Part::More);
    }
    parts
}

/// La largeur d'une partie, en cellules.
fn part_width(entries: &[Entry], part: Part) -> usize {
    match part {
        Part::Entry(i) => cells(&entries[i].text),
        Part::More => cells(MORE),
    }
}

/// La largeur d'une ligne de parties, séparées par [`GAP`].
fn span_width(entries: &[Entry], parts: &[Part]) -> usize {
    let gaps = parts.len().saturating_sub(1) * cells(GAP);
    parts.iter().map(|p| part_width(entries, *p)).sum::<usize>() + gaps
}

/// Une ligne de parties, chacune dans son style, séparées par [`GAP`].
fn spans(entries: &[Entry], parts: &[Part]) -> Vec<Span<'static>> {
    let mut out = Vec::new();
    for (n, part) in parts.iter().enumerate() {
        if n > 0 {
            out.push(Span::raw(GAP));
        }
        out.push(match part {
            Part::Entry(i) => Span::styled(entries[*i].text.clone(), entries[*i].look),
            Part::More => Span::styled(MORE, rest()),
        });
    }
    out
}

/// Une ligne fixée : le plus long début de `ids` qui tient dans `room`, suivi de [`MORE`] s'il en
/// manque. Rien si même `…` ne tient pas.
fn fit(entries: &[Entry], ids: &[usize], room: usize) -> Vec<Part> {
    (0..=ids.len())
        .rev()
        .map(|kept| prefix(ids, kept))
        .find(|parts| span_width(entries, parts) <= room)
        .unwrap_or_default()
}

/// Range des parties sur deux lignes de `first` puis `second` cellules, sans en couper aucune ni
/// en changer l'ordre. `None` : elles ne tiennent pas.
fn lay(entries: &[Entry], parts: &[Part], first: usize, second: usize) -> Option<[Vec<Part>; 2]> {
    let mut lines = [Vec::new(), Vec::new()];
    let rooms = [first, second];
    let mut at = 0;
    for part in parts {
        loop {
            let line = &mut lines[at];
            line.push(*part);
            if span_width(entries, line) <= rooms[at] {
                break;
            }
            line.pop();
            at += 1;
            if at == lines.len() {
                return None;
            }
        }
    }
    Some(lines)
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

    fn entries(texts: &[&str]) -> Vec<Entry> {
        texts.iter().map(|t| Entry::new(*t)).collect()
    }

    fn bar(entries_: &[&str], exits: &[&str], width: u16) -> Vec<Line<'static>> {
        keys(&entries(entries_), &entries(exits), width)
    }

    /// L'édition du set : deux lignes fixées, celle des morceaux et celle des sons.
    fn two_rows() -> Vec<Entry> {
        let row = |texts: &[&str], r: u8| {
            texts.iter().map(move |t| Entry { row: Some(r), ..Entry::new(*t) }).collect::<Vec<_>>()
        };
        let mut v = row(&["a ajouter", "r renommer", "T tempo", "p PC", "[ ] déplacer", "X retirer"], 0);
        v.extend(row(
            &["←→ son", "+ ajouter", "Entrée remplacer", ", . volume", "{ } déplacer", "x retirer"],
            1,
        ));
        v
    }

    /// Des lignes fixées ne coulent pas : chaque entrée reste sur la sienne, même quand la
    /// première aurait la place de prendre le début de la seconde.
    #[test]
    fn fixed_rows_do_not_flow() {
        let t = text(&keys(&two_rows(), &entries(&EXITS), 111));
        assert_eq!(t.len(), 2, "{t:?}");
        assert!(
            t[0].starts_with(" a ajouter   r renommer   T tempo   p PC   [ ] déplacer   X retirer   "),
            "{t:?}"
        );
        assert!(t[0].ends_with("h aide   q quitter"), "{t:?}");
        assert_eq!(t[1], " ←→ son   + ajouter   Entrée remplacer   , . volume   { } déplacer   x retirer");
        // une entrée sans ligne suit la précédente
        let mut v = two_rows();
        v.push(Entry::new("4 tenu : retour au jeu"));
        let t = text(&keys(&v, &entries(&EXITS), 140));
        assert!(t[1].ends_with("x retirer   4 tenu : retour au jeu"), "{t:?}");
    }

    /// À l'étroit, une ligne fixée perd ses dernières entrées sans prendre celles de l'autre.
    #[test]
    fn a_fixed_row_loses_its_own_last_entries() {
        let t = text(&keys(&two_rows(), &entries(&EXITS), 60));
        assert_eq!(t[0], " a ajouter   r renommer   T tempo   …    h aide   q quitter");
        assert_eq!(t[1], " ←→ son   + ajouter   Entrée remplacer   , . volume   …");
        for l in &t {
            assert!(cells(l) < 60, "{t:?}");
        }
    }

    /// Chaque entrée garde le style que l'écran lui donne : au repos, grise, allumée — les
    /// sorties comme les autres.
    #[test]
    fn each_entry_keeps_its_look() {
        let lit = Style::new().bg(theme::flash_plain());
        let mut v = two_rows();
        v[6].look = theme::bar_off();
        let exits = vec![Entry::new("h aide"), Entry { look: lit, ..Entry::new("q quitter") }];
        let lines = keys(&v, &exits, 111);
        let look = |text: &str| {
            lines.iter().flat_map(|l| l.spans.iter()).find(|s| s.content == text).map(|s| s.style)
        };
        assert_eq!(look("a ajouter"), Some(rest()));
        assert_eq!(look("←→ son"), Some(theme::bar_off()));
        assert_eq!(look("h aide"), Some(rest()));
        assert_eq!(look("q quitter"), Some(lit));
    }

    #[test]
    fn exits_sit_at_the_right_of_the_first_line() {
        let t = text(&bar(&ENTRIES, &EXITS, 111));
        assert_eq!(t.len(), 1, "tout tient sur une ligne : {t:?}");
        assert_eq!(cells(&t[0]), 110, "jusqu'à la marge de droite : {t:?}");
        assert!(
            t[0].starts_with(" PgDn/PgUp son   ↑↓ morceau   Espace battue   * tap   k clic   u accordeur ")
        );
        assert!(t[0].ends_with("   h aide   q quitter"), "{t:?}");
    }

    #[test]
    fn entries_flow_onto_a_second_line_and_exits_stay_on_the_first() {
        let t = text(&bar(&ENTRIES, &EXITS, 60));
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
            let t = text(&bar(&ENTRIES, &EXITS, width));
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
        assert_eq!(text(&bar(&ENTRIES, &EXITS, 30)), ["           h aide   q quitter", " PgDn/PgUp son   …"]);
    }

    #[test]
    fn a_bar_without_exits_uses_the_whole_line() {
        let t = text(&bar(&["↑↓ choisir", "Entrée valider", "Échap annuler"], &[], 80));
        assert_eq!(t, [" ↑↓ choisir   Entrée valider   Échap annuler"]);
        assert_eq!(text(&bar(&[], &[], 80)), [" "]);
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
