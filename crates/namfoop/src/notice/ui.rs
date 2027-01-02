//! **Le dessin de ce que l'écran dit** : le style d'un élément visé par un message, le signe
//! qu'il garde, la ligne du bas et le tour de l'écran (`docs/design/regles-interface.md` § 4).
//!
//! C'est le **seul** endroit où un ton devient une couleur : un écran dit quel élément il dessine
//! ([`Target`]) et avec quel style au repos, et [`style`] rend le style à poser. Aucun écran ne
//! calcule un éclat lui-même. Le terminal ne fond pas : l'éclat est un aplat tenu, puis retiré.

use super::{Notice, Target, Tone};
use crate::theme;
use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::Frame;

/// La couleur d'un ton : la seule table, et ses teintes sont celles du thème.
fn color(tone: Tone) -> Color {
    match tone {
        Tone::Bump | Tone::Info => theme::flash_plain(),
        Tone::Done => theme::ok(),
        Tone::Warn => theme::warn(),
        Tone::Error => theme::error(),
    }
}

/// **Le style d'un élément de l'écran** que des messages peuvent viser. `targets` : ce que cet
/// élément est (une ligne de la set list est un morceau, et le curseur quand il y est) ; `rest` :
/// son style au repos. L'éclat allumé sur l'une de ces cibles donne l'aplat de son ton ; sinon le
/// signe gardé (`!`, `✕`) donne la couleur de son ton ; sinon `rest`.
pub fn style(n: &Notice, now: u64, targets: &[Target], rest: Style) -> Style {
    if let Some(tone) = targets.iter().find_map(|t| n.lit(*t, now)) {
        return theme::flash(color(tone));
    }
    match targets.iter().find_map(|t| n.marked(*t)) {
        Some(tone) => theme::toned(color(tone)),
        None => rest,
    }
}

/// Le signe que `target` garde tant que la ligne qui la vise est là : `!` ou `✕`.
pub fn mark(n: &Notice, target: Target) -> Option<&'static str> {
    n.marked(target).and_then(Tone::glyph)
}

/// **La ligne du bas** : elle arrive en aplat avec l'éclat, puis reste dans la couleur de son ton.
/// Un message sans ton (`legacy`) garde la forme qu'il a toujours eue. `None` : la ligne est vide.
pub fn line(n: &Notice, now: u64) -> Option<Line<'static>> {
    let (text, tone) = n.line()?;
    Some(Line::from(match tone {
        None => Span::styled(text.to_string(), Style::new().fg(theme::warn())),
        Some(tone) => {
            Span::styled(format!(" {text} "), style(n, now, &[Target::Line], theme::toned(color(tone))))
        }
    }))
}

/// **La ligne d'un état qui dure**, quand aucun message n'occupe la ligne du bas : la même forme
/// que [`line()`], sans durée. C'est l'écran qui sait quand l'état finit.
pub fn lasting(n: &Notice, now: u64, tone: Tone, message: &dyn super::Message) -> Line<'static> {
    let rest = theme::toned(color(tone));
    let text = super::line_text(tone, message);
    Line::from(Span::styled(format!(" {text} "), style(n, now, &[Target::Line], rest)))
}

/// **Le tour de l'écran**, la cible d'une erreur qui n'a rien à désigner : ses cellules passent en
/// aplat le temps de l'éclat, ce qui s'y lit reste lisible. À dessiner après tout le reste.
pub fn frame(n: &Notice, now: u64, f: &mut Frame) {
    let Some(tone) = n.lit(Target::Screen, now) else { return };
    let (area, lit) = (f.area(), theme::flash(color(tone)));
    if area.is_empty() {
        return;
    }
    let (right, bottom) = (area.right() - 1, area.bottom() - 1);
    let edge = (area.left()..=right)
        .flat_map(|x| [(x, area.top()), (x, bottom)])
        .chain((area.top()..=bottom).flat_map(|y| [(area.left(), y), (right, y)]));
    let buf = f.buffer_mut();
    for at in edge {
        if let Some(cell) = buf.cell_mut(at) {
            cell.set_style(lit);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::notice::{Message, FLASH_MS};
    use ratatui::style::Modifier;

    struct Words(&'static str);
    impl Message for Words {
        fn words(&self) -> String {
            self.0.to_string()
        }
    }

    const SOUND: Target = Target::Sound(0, 1);

    /// Une cible allumée prend l'aplat de son ton, puis garde la couleur de son signe, puis
    /// retrouve son style au repos — dans les deux palettes.
    #[test]
    fn a_target_is_flat_then_marked_then_at_rest() {
        for palette in [theme::Palette::Ansi, theme::Palette::Exact] {
            theme::with_palette(palette, || {
                let rest = Style::new().fg(theme::text());
                let mut n = Notice::default();
                assert_eq!(style(&n, 0, &[SOUND], rest), rest);
                n.say(Tone::Warn, SOUND, &Words("SVT clair introuvable"), 0);
                let lit = style(&n, 0, &[SOUND], rest);
                assert_eq!(lit.bg, Some(theme::warn()), "l'aplat ambre");
                assert_eq!(lit.fg, Some(theme::on_accent()));
                let kept = style(&n, FLASH_MS, &[SOUND], rest);
                assert_eq!((kept.fg, kept.bg), (Some(theme::warn()), None), "le signe gardé, sans aplat");
                assert_eq!(mark(&n, SOUND), Some("!"));
                assert_eq!(style(&n, 0, &[Target::Sound(0, 0)], rest), rest, "un autre son ne bouge pas");
                n.gesture();
                assert_eq!(style(&n, FLASH_MS, &[SOUND], rest), rest);
                assert_eq!(mark(&n, SOUND), None);
            });
        }
    }

    /// Chaque ton a sa couleur, prise au thème : blanc pour « sans effet » et l'information, vert
    /// pour un fait, ambre pour un refus, rouge pour une erreur.
    #[test]
    fn each_tone_flashes_in_its_colour() {
        let want = [
            (Tone::Bump, theme::flash_plain()),
            (Tone::Info, theme::flash_plain()),
            (Tone::Done, theme::ok()),
            (Tone::Warn, theme::warn()),
            (Tone::Error, theme::error()),
        ];
        for (tone, colour) in want {
            let mut n = Notice::default();
            n.flash(tone, Target::Cursor, 0);
            let lit = style(&n, 0, &[Target::Song(3), Target::Cursor], Style::new());
            assert_eq!(lit.bg, Some(colour), "{tone:?}");
            assert!(lit.add_modifier.contains(Modifier::BOLD));
        }
    }

    /// La ligne arrive en aplat, puis reste dans sa couleur ; un message sans ton ne change pas.
    #[test]
    fn the_line_arrives_flat_then_keeps_its_colour() {
        let mut n = Notice::default();
        assert!(line(&n, 0).is_none());
        n.say(Tone::Error, SOUND, &Words("SVT clair non chargé"), 0);
        let arriving = line(&n, 0).expect("une ligne");
        assert_eq!(arriving.spans[0].content, " ✕ SVT clair non chargé ");
        assert_eq!(arriving.spans[0].style.bg, Some(theme::error()));
        let after = line(&n, FLASH_MS).expect("une ligne");
        assert_eq!((after.spans[0].style.fg, after.spans[0].style.bg), (Some(theme::error()), None));
        let mut old = Notice::default();
        old.legacy("fin du set".into());
        let l = line(&old, 0).expect("une ligne");
        assert_eq!(l.spans[0].content, "fin du set");
        assert_eq!(l.spans[0].style, Style::new().fg(theme::warn()));
    }
}
