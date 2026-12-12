//! **Les états de l'en-tête** (`docs/design/regles-interface.md` § 7) : le tempo et ce qui
//! l'entoure, l'instrument joué. Le normal se tait ou reste gris ; ce qui sort du normal passe en
//! aplat ambre.

use engine::tempo::{TempoSource, Transport};
use ratatui::style::Style;
use ratatui::text::Span;

use super::{State, Status};
use crate::notice::{self, Target};
use crate::theme;

/// **Le tempo entendu**, puis ce qui compte autour de lui : le transport de la source, la source
/// elle-même, le clic.
///
/// La source ne se lit **que si elle compte** : rien quand le tempo vient du preset ou du
/// morceau, `tap` ou `MIDI` sinon. Une horloge perdue passe en aplat ambre : le son ne suit plus
/// le groupe. `engine` nomme toutes les sources (`TempoSource::label`, que lisent `run` et la
/// trace) ; c'est le dessin qui choisit d'en taire une.
///
/// Le tempo est la cible de l'éclat d'un tap, `clic` celle du clic allumé, éteint ou sans sortie
/// (`notice::ui`) : éteint, `clic` reste le temps de son éclat, puis s'efface.
pub(super) fn tempo(s: &State) -> Vec<Span<'static>> {
    let grey = Style::new().fg(theme::dim());
    let src = s.tempo_source();
    let said = |target: Target, rest: Style| notice::ui::style(&s.message, s.now(), &[target], rest);
    let mut spans = vec![Span::styled(
        format!(
            "♩ {:.0}{}",
            s.heard_tempo_bpm(),
            // **l'état du transport**, quand la source en envoie un : c'est lui qui dit si le temps 1
            // est tenu par la source ou s'il reste à taper, et sans set à l'écran rien d'autre ne le
            // montre. Les mêmes signes que la bande de battue (`docs/design/set.md` § 11).
            match s.transport() {
                Some(Transport::Playing) => " ⏵",
                Some(Transport::Stopped) => " ⏸",
                None => "",
            }
        ),
        said(Target::Tempo, Style::new()),
    )];
    // Une horloge nue ne dit pas lequel de ses 24 tops porte le temps : entré au milieu d'un
    // flux, on l'a deviné. C'est à l'oreille indiscernable d'un tempo faux : un état hors du
    // normal, en aplat ambre, qui prend la place de `MIDI` — il n'existe qu'avec l'horloge.
    let unconfirmed = src == TempoSource::MidiClock && !s.clock_phase_confirmed();
    match src {
        TempoSource::Preset => {}
        TempoSource::Tap => spans.push(Span::styled(" tap", grey)),
        TempoSource::MidiClock if unconfirmed => {
            spans.push(Span::raw(" "));
            spans.push(Span::styled(" TEMPS À CONFIRMER ", theme::out_of_normal(theme::warn())));
        }
        TempoSource::MidiClock => spans.push(Span::styled(" MIDI", grey)),
        TempoSource::ClockLost => {
            spans.push(Span::raw(" "));
            spans.push(Span::styled(" HORLOGE PERDUE ", theme::out_of_normal(theme::warn())));
        }
    }
    // `! clic` quand aucune sortie ne le reçoit, le temps que la ligne le dit
    let mark = notice::ui::mark(&s.message, Target::Click);
    if s.metronome || mark.is_some() || s.message.lit(Target::Click, s.now()).is_some() {
        let text = match mark {
            Some(m) => format!("{m} clic"),
            None => "clic".into(),
        };
        spans.push(Span::raw(" "));
        spans.push(Span::styled(text, said(Target::Click, grey)));
    }
    spans
}

/// **L'instrument joué** : son nom en gris quand il est calibré — l'état normal, que le gris dit
/// sans mot —, en capitales suivi de `NON CALIBRÉE` dans un aplat ambre sinon. Un aplat vert à
/// côté du bandeau de l'espace dirait deux choses avec la même forme.
pub(super) fn instrument_badge(st: &Status) -> Option<Span<'static>> {
    let (text, calibrated) = st.instrument.as_ref()?;
    Some(if *calibrated {
        Span::styled(text.trim_end_matches(" · calibrée").to_string(), Style::new().fg(theme::dim()))
    } else {
        let name = text.trim_end_matches(" · non calibrée").to_uppercase();
        Span::styled(format!(" {name} · NON CALIBRÉE "), theme::out_of_normal(theme::warn()))
    })
}
