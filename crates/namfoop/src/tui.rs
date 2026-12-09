//! Briques communes des écrans plein écran (`setup`, `browse`) : touches, session terminal,
//! vumètre. La barre du bas est dans `crate::bar`, l'écriture des nombres dans `crate::num`.

use crate::theme;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::style::Style;
use ratatui::text::Span;
use std::time::Duration;

/// Touches, indépendantes de crossterm (les machines à états restent testables sans terminal).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Key {
    Up,
    Down,
    Left,
    Right,
    /// Maj + ← / → (réglage fin).
    ShiftLeft,
    ShiftRight,
    PageUp,
    PageDown,
    /// Fin / Début : les sections du prompteur (§ 10 du mode Set).
    End,
    Home,
    Enter,
    Tab,
    /// Maj+Tab.
    BackTab,
    Esc,
    Backspace,
    Char(char),
}

impl Key {
    /// Une touche désignée **par son nom**, pour les touches réglables de la config (§ 9 du mode
    /// Set) : les noms de crossterm, sans tenir compte de la casse — `Right`, `Left`, `Space`,
    /// `End`, `Home`, `PageDown`… Un caractère seul se donne tel quel (`k`, `*`).
    pub fn from_name(name: &str) -> Option<Key> {
        let n = name.trim();
        Some(match n.to_ascii_lowercase().as_str() {
            "up" => Key::Up,
            "down" => Key::Down,
            "left" => Key::Left,
            "right" => Key::Right,
            "pageup" | "pgup" => Key::PageUp,
            "pagedown" | "pgdn" => Key::PageDown,
            "end" | "fin" => Key::End,
            "home" | "début" | "debut" => Key::Home,
            "enter" | "return" => Key::Enter,
            "tab" => Key::Tab,
            "backtab" => Key::BackTab,
            "esc" | "escape" => Key::Esc,
            "backspace" => Key::Backspace,
            "space" => Key::Char(' '),
            _ => {
                let mut it = n.chars();
                match (it.next(), it.next()) {
                    (Some(c), None) => Key::Char(c),
                    _ => return None,
                }
            }
        })
    }
}

impl Key {
    /// Comment on l'écrit dans un message : le caractère lui-même, sinon le nom de la touche.
    pub fn label(self) -> String {
        match self {
            Key::Char(' ') => "Espace".into(),
            Key::Char(c) => c.to_string(),
            Key::PageDown => "PgDn".into(),
            Key::PageUp => "PgUp".into(),
            Key::End => "Fin".into(),
            Key::Home => "Début".into(),
            Key::Enter => "Entrée".into(),
            Key::Esc => "Échap".into(),
            other => format!("{other:?}"),
        }
    }
}

pub fn map_key(code: KeyCode) -> Option<Key> {
    Some(match code {
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::End => Key::End,
        KeyCode::Home => Key::Home,
        KeyCode::Enter => Key::Enter,
        KeyCode::Tab => Key::Tab,
        KeyCode::BackTab => Key::BackTab,
        KeyCode::Esc => Key::Esc,
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Char(c) => Key::Char(c),
        _ => return None,
    })
}

/// Attend une touche pendant au plus `timeout` (pour rafraîchir l'écran entre deux).
pub fn poll_key(timeout: Duration) -> std::io::Result<Option<Key>> {
    if !event::poll(timeout)? {
        return Ok(None);
    }
    match event::read()? {
        Event::Key(k) if k.kind == KeyEventKind::Press => {
            let shift = k.modifiers.contains(event::KeyModifiers::SHIFT);
            Ok(match (map_key(k.code), shift) {
                (Some(Key::Left), true) => Some(Key::ShiftLeft),
                (Some(Key::Right), true) => Some(Key::ShiftRight),
                (key, _) => key,
            })
        }
        _ => Ok(None),
    }
}

/// Redirige stderr vers /dev/null (PipeWire / ALSA écrivent parfois directement sur stderr, ce qui
/// casserait l'affichage plein écran).
struct StderrSilencer(Option<i32>);

impl StderrSilencer {
    fn new() -> Self {
        unsafe {
            let saved = libc::dup(2);
            let null = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY);
            if saved < 0 || null < 0 {
                return Self(None);
            }
            libc::dup2(null, 2);
            libc::close(null);
            Self(Some(saved))
        }
    }
}

impl Drop for StderrSilencer {
    fn drop(&mut self) {
        if let Some(fd) = self.0 {
            unsafe {
                libc::dup2(fd, 2);
                libc::close(fd);
            }
        }
    }
}

/// Session plein écran : logs coupés, stderr redirigé, terminal en mode ratatui.
/// Tout est restauré au drop (et par ratatui en cas de panic).
pub struct Session {
    pub terminal: ratatui::DefaultTerminal,
    _silencer: StderrSilencer,
    level: log::LevelFilter,
}

impl Session {
    pub fn start() -> anyhow::Result<Self> {
        use std::io::IsTerminal;
        if !std::io::stdout().is_terminal() {
            anyhow::bail!("cette commande a besoin d'un terminal interactif");
        }
        let level = log::max_level();
        log::set_max_level(log::LevelFilter::Off);
        let silencer = StderrSilencer::new();
        let terminal = ratatui::try_init()?;
        Ok(Self { terminal, _silencer: silencer, level })
    }
}

impl Drop for Session {
    fn drop(&mut self) {
        ratatui::restore();
        log::set_max_level(self.level);
    }
}

pub const BAR: usize = 24;

fn db(x: f32) -> f32 {
    20.0 * x.max(1e-9).log10()
}

/// Barre de niveau -60..0 dBFS hors des espaces (`setup`, `run`) : blanche, jaune (> -12), rouge (> -3).
pub fn meter(level: f32) -> Vec<Span<'static>> {
    meter_width(level, BAR, theme::Accent::Neutral)
}

/// Position (0..width) d'un niveau en dB sur une barre -60..0 dBFS.
pub fn meter_pos(db: f32, width: usize) -> usize {
    ((((db + 60.0) / 60.0).clamp(0.0, 1.0) * width as f32).round() as usize).min(width.saturating_sub(1))
}

/// Barre de niveau avec un repère `┃` à `mark_db` (crête attendue d'après la calibration).
pub fn meter_marked(
    level: f32,
    width: usize,
    mark_db: Option<f32>,
    accent: theme::Accent,
) -> Vec<Span<'static>> {
    let mut spans = meter_width(level, width, accent);
    let Some(mark) = mark_db else { return spans };
    let pos = meter_pos(mark, width);
    // recompose la barre caractère par caractère (plein / vide), repère inséré
    let filled = spans[0].content.chars().count();
    let (fill_style, empty_style) = (spans[0].style, spans[1].style);
    let text = spans.pop().expect("texte");
    let mut out: Vec<Span<'static>> = Vec::new();
    let push = |out: &mut Vec<Span<'static>>, c: char, st: Style| match out.last_mut() {
        Some(last) if last.style == st => last.content.to_mut().push(c),
        _ => out.push(Span::styled(c.to_string(), st)),
    };
    for k in 0..width {
        if k == pos {
            push(&mut out, '┃', Style::new().fg(theme::meter_mark()));
        } else if k < filled {
            push(&mut out, '█', fill_style);
        } else {
            push(&mut out, '░', empty_style);
        }
    }
    out.push(text);
    out
}

/// Le niveau (dBFS) au-delà duquel une entrée ou une sortie **sature** : la barre et la valeur
/// passent au rouge, et c'est leur seule marque (`docs/design/regles-interface.md` § 7).
pub const SATURATION_DB: f32 = -3.0;

/// Barre de niveau dans la couleur de `accent`, suivie de sa valeur en décibels ; jaune et rouge,
/// les alarmes, en sortent. Saturée, la valeur est rouge comme la barre.
pub fn meter_width(level: f32, width: usize, accent: theme::Accent) -> Vec<Span<'static>> {
    let d = db(level);
    let filled = (((d + 60.0) / 60.0).clamp(0.0, 1.0) * width as f32).round() as usize;
    let saturated = d > SATURATION_DB;
    let style = if saturated {
        Style::new().fg(theme::meter_clip())
    } else if d > -12.0 {
        Style::new().fg(theme::meter_warn())
    } else {
        theme::grade(accent, theme::Step::Mid)
    };
    // la valeur garde sa largeur d'un niveau à l'autre : ce qui la suit ne bouge pas
    let text = format!(" {:>9}", crate::num::db(if level <= 1e-6 { f32::NEG_INFINITY } else { d }, 1));
    vec![
        Span::styled("█".repeat(filled), style),
        Span::styled("░".repeat(width - filled), Style::new().fg(theme::meter_track())),
        if saturated { Span::styled(text, Style::new().fg(theme::meter_clip())) } else { Span::raw(text) },
    ]
}

/// Contenu texte d'un écran rendu (tests avec `TestBackend`).
#[cfg(test)]
pub fn screen_text(width: u16, height: u16, draw: impl FnOnce(&mut ratatui::Frame)) -> String {
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
    t.draw(draw).unwrap();
    let buf = t.backend().buffer().clone();
    let mut out = String::new();
    for y in 0..buf.area.height {
        for x in 0..buf.area.width {
            out.push_str(buf[(x, y)].symbol());
        }
        out.push('\n');
    }
    out
}

/// Les couleurs (avant-plan et fond) de toutes les cellules d'un écran dessiné : ce que vérifient
/// les tests de la palette.
#[cfg(test)]
pub fn screen_colors(
    width: u16,
    height: u16,
    draw: impl FnOnce(&mut ratatui::Frame),
) -> std::collections::BTreeSet<String> {
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(width, height)).unwrap();
    t.draw(draw).unwrap();
    let buf = t.backend().buffer().clone();
    buf.content.iter().flat_map(|c| [format!("{:?}", c.fg), format!("{:?}", c.bg)]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une touche de modification seule (Maj, Ctrl, Alt) n'est pas une touche pour les écrans :
    /// elle ne peut donc pas fermer une fenêtre de confirmation.
    #[test]
    fn modifier_keys_alone_are_ignored() {
        use ratatui::crossterm::event::ModifierKeyCode;
        for m in [
            ModifierKeyCode::LeftShift,
            ModifierKeyCode::RightShift,
            ModifierKeyCode::LeftControl,
            ModifierKeyCode::LeftAlt,
            ModifierKeyCode::LeftSuper,
        ] {
            assert_eq!(map_key(KeyCode::Modifier(m)), None, "{m:?}");
        }
        // Maj + une lettre, elle, arrive bien en majuscule (Q de la confirmation)
        assert_eq!(map_key(KeyCode::Char('Q')), Some(Key::Char('Q')));
    }

    #[test]
    fn meter_colors_and_width() {
        let spans = meter(1.0);
        assert_eq!(spans[0].content.chars().count(), BAR);
        assert_eq!(spans[0].style.fg, Some(theme::meter_clip()));
        assert_eq!(meter(0.01)[0].style.fg, theme::grade(theme::Accent::Neutral, theme::Step::Mid).fg);
    }

    /// Un niveau s'écrit comme tout nombre de l'écran, et garde sa largeur ; saturé, sa valeur
    /// est rouge comme sa barre, sans autre marque.
    #[test]
    fn a_level_is_written_like_any_number_and_turns_red_with_its_bar() {
        let text = |level: f32| meter(level)[2].content.to_string();
        assert_eq!(text(dsp::db_to_gain(-17.3)), "  −17,3 dB");
        assert_eq!(text(dsp::db_to_gain(-3.5)), "   −3,5 dB");
        assert_eq!(text(0.0), "   −inf dB", "sans signal");
        assert_eq!(text(1.0), "    0,0 dB");
        for (db, red) in [(-17.3, false), (-3.5, false), (-2.5, true), (-0.1, true)] {
            let spans = meter(dsp::db_to_gain(db));
            let clip = Some(theme::meter_clip());
            assert_eq!(spans[0].style.fg == clip, red, "{db} dB : la barre");
            assert_eq!(spans[2].style.fg == clip, red, "{db} dB : la valeur");
            assert!(!spans[2].content.contains('['), "{db} dB : aucune autre marque");
        }
    }

    #[test]
    fn calibration_mark() {
        assert_eq!(meter_pos(-8.5, 12), 10);
        assert_eq!(meter_pos(-8.5, 24), 21);
        assert_eq!(meter_pos(0.0, 12), 11, "jamais hors de la barre");
        let bar: String = meter_marked(0.1, 12, Some(-8.5), theme::Accent::Neutral)
            .iter()
            .map(|s| s.content.to_string())
            .collect();
        // -20 dBFS : 8 cases pleines, repère en 10e position
        assert!(bar.starts_with("████████░░┃░"), "{bar}");
        assert_eq!(meter_marked(0.1, 12, None, theme::Accent::Neutral).len(), 3);
    }
}
