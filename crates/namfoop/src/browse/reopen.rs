//! **Attendre la carte après une relance** : la session s'est fermée pour changer d'instrument, et
//! la carte est partie entre-temps. Quitter laisserait le bassiste au terminal, sans clavier sur
//! scène : cet écran attend, réessaie d'ouvrir la carte, et la session reprend dès qu'elle revient.
//!
//! Au premier lancement, une carte qui ne s'ouvre pas reste une erreur.

use std::time::{Duration, Instant};

use anyhow::Result;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;
use ratatui::Frame;

use crate::cli_midi::MidiIn;
use crate::tui::{self, Key};
use crate::{browse, theme};

/// Entre deux essais d'ouverture.
const RETRY_EVERY: Duration = Duration::from_millis(500);

/// Ouvre par `open`, et attend la carte à l'écran si elle manque. `None` : on a demandé à quitter.
/// `who` : l'instrument de la session qui s'ouvre.
pub fn open<T>(
    who: Option<&str>,
    midi: &mut Option<MidiIn>,
    mut open: impl FnMut() -> Result<T>,
) -> Result<Option<T>> {
    let first = match open() {
        Ok(opened) => return Ok(Some(opened)),
        Err(e) => e,
    };
    browse::trace(&format!("carte=attendue ({first:#})"));
    let mut session = tui::Session::start()?;
    let opened = wait(first, open, || {
        session.terminal.draw(|f| screen(f, who))?;
        let until = Instant::now() + RETRY_EVERY;
        while let Some(left) = until.checked_duration_since(Instant::now()) {
            // les gestes faits pendant l'attente ne se rejouent pas d'un bloc au retour
            while midi.as_mut().and_then(MidiIn::try_pop).is_some() {}
            if matches!(tui::poll_key(left.min(Duration::from_millis(50)))?, Some(Key::Char('q' | 'Q'))) {
                return Ok(true);
            }
        }
        Ok(false)
    })?;
    drop(session);
    Ok(match opened {
        Ok(opened) => Some(opened),
        Err(e) => {
            eprintln!("carte son non rouverte : {e:#}");
            None
        }
    })
}

/// Réessaie `open` après chaque `pause`, jusqu'à ce qu'il réussisse. `pause` rend `true` quand on
/// demande à quitter : on rend alors la dernière erreur, `last` avant le premier essai.
fn wait<T>(
    mut last: anyhow::Error,
    mut open: impl FnMut() -> Result<T>,
    mut pause: impl FnMut() -> Result<bool>,
) -> Result<Result<T>> {
    loop {
        if pause()? {
            return Ok(Err(last));
        }
        match open() {
            Ok(opened) => return Ok(Ok(opened)),
            Err(e) => last = e,
        }
    }
}

/// L'écran de l'attente.
fn screen(f: &mut Frame, who: Option<&str>) {
    let bold = Style::new().add_modifier(Modifier::BOLD);
    let title = who.map_or(" namfoop".to_string(), |w| format!(" namfoop · {w}"));
    let lines = vec![
        Line::from(Span::styled(title, bold)),
        Line::raw(""),
        Line::from(vec![
            Span::raw("  "),
            Span::styled(" CARTE SANS RÉPONSE ", theme::out_of_normal(theme::error())),
        ]),
        Line::raw(""),
        Line::raw("  Le son reprend dès que la carte revient, au même endroit."),
        Line::raw(""),
        Line::from(vec![
            Span::styled("  q", Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)),
            Span::raw(" quitter"),
        ]),
    ];
    f.render_widget(Paragraph::new(lines), f.area());
}

#[cfg(test)]
mod tests {
    use super::*;
    use anyhow::bail;

    /// La carte manque, puis revient : on a attendu entre deux essais, et la session s'ouvre.
    #[test]
    fn the_card_is_retried_until_it_comes_back() {
        let (mut tries, mut pauses) = (0, 0);
        let opened = wait(
            anyhow::anyhow!("absente"),
            || {
                tries += 1;
                if tries < 4 {
                    bail!("absente");
                }
                Ok("ouverte")
            },
            || {
                pauses += 1;
                Ok(false)
            },
        );
        assert_eq!(opened.unwrap().unwrap(), "ouverte");
        assert_eq!((tries, pauses), (4, 4), "une attente avant chaque essai : pas de boucle active");
    }

    /// Quitter n'attend pas la carte, et rend la raison du dernier refus.
    #[test]
    fn leaving_does_not_wait_for_the_card() {
        let mut pauses = 0;
        let opened: Result<()> = wait(
            anyhow::anyhow!("absente"),
            || bail!("occupée"),
            || {
                pauses += 1;
                Ok(pauses == 2)
            },
        )
        .unwrap();
        assert_eq!(opened.unwrap_err().to_string(), "occupée");
    }

    #[test]
    fn the_screen_says_what_is_awaited_and_how_to_leave() {
        let text = tui::screen_text(80, 25, |f| screen(f, Some("2 Fretless")));
        for part in ["2 Fretless", "CARTE SANS RÉPONSE", "dès que la carte revient", "q quitter"] {
            assert!(text.contains(part), "{part} :\n{text}");
        }
    }
}
