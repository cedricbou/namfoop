//! Le dessin d'une [`Question`] : une fenêtre centrée, le titre, le contexte, puis les réponses,
//! chacune avec ses touches à droite — `Échap` et ④ sous la sûre, `Entrée` et ③ sous la
//! surlignée, sa lettre (`pilotage-au-pied.md` § 8).

use super::{Question, SAFE};
use crate::theme;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Clear, Paragraph};
use ratatui::Frame;

/// Dessine la question au milieu de `area`, la réponse `cursor` surlignée.
pub fn render(q: &Question, cursor: usize, area: Rect, f: &mut Frame) {
    let keys = |i: usize| -> (String, String) {
        let mut k: Vec<String> = Vec::new();
        let mut p: Vec<&str> = Vec::new();
        if i == cursor {
            k.push("Entrée".into());
            p.push("③");
        }
        if i == SAFE {
            k.push("Échap".into());
            p.push("④");
        }
        if let Some(c) = q.replies[i].letter {
            k.push(c.to_string());
        }
        (k.join(" · "), p.join(" · "))
    };
    let verb_w = q.replies.iter().map(|r| r.verb.chars().count()).max().unwrap_or(0);
    let mut lines: Vec<Line> = q.lines.iter().map(|l| Line::raw(format!(" {l}"))).collect();
    if !lines.is_empty() {
        lines.push(Line::raw(""));
    }
    for (i, r) in q.replies.iter().enumerate() {
        let on = i == cursor;
        let (k, p) = keys(i);
        let style = if on {
            Style::new().fg(theme::on_accent()).bg(theme::warn()).add_modifier(Modifier::BOLD)
        } else {
            Style::new().fg(theme::text())
        };
        lines.push(Line::from(vec![
            Span::styled(format!(" {} {:<verb_w$} ", if on { "▶" } else { " " }, r.verb), style),
            Span::styled(format!("  {k:<16}"), Style::new().fg(theme::key()).add_modifier(Modifier::BOLD)),
            Span::styled(format!(" {p}"), Style::new().fg(theme::dim())),
        ]));
    }
    let w = (lines.iter().map(|l| l.width()).max().unwrap_or(0) as u16 + 4)
        .max(q.title.chars().count() as u16 + 6)
        .min(area.width);
    let h = (lines.len() as u16 + 2).min(area.height);
    let win = Rect {
        x: area.x + (area.width.saturating_sub(w)) / 2,
        y: area.y + (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, win);
    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .title(Span::styled(
                    format!(" {} ", q.title),
                    Style::new().fg(theme::warn()).add_modifier(Modifier::BOLD),
                ))
                .style(Style::new().bg(theme::popup_bg())),
        ),
        win,
    );
}
