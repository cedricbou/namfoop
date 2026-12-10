//! **Les états de l'en-tête** (`docs/design/regles-interface.md` § 7) : la source du tempo ne se
//! lit que si elle compte, une horloge perdue et un instrument sans calibration passent en aplat
//! ambre, le clic se lit quand il est allumé.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use ratatui::Terminal;

use super::super::{render, Status};
use crate::browse::state::tests::sample;
use crate::browse::state::State;
use crate::theme;
use crate::tui::Key;
use midi_io::Event;

fn draw(s: &State, st: &Status, width: u16) -> Buffer {
    let mut t = Terminal::new(TestBackend::new(width, 25)).unwrap();
    t.draw(|f| render(s, st, f)).unwrap();
    t.backend().buffer().clone()
}

/// La première ligne de l'écran.
fn head(buf: &Buffer) -> String {
    (0..buf.area.width).map(|x| buf[(x, 0)].symbol()).collect()
}

/// Les couleurs (texte, fond) de la cellule de l'en-tête où commence `what`.
fn colors(buf: &Buffer, what: &str) -> (Color, Color) {
    let t = head(buf);
    let at = t.find(what).unwrap_or_else(|| panic!("« {what} » manque : {t}"));
    let cell = &buf[(t[..at].chars().count() as u16, 0)];
    (cell.fg, cell.bg)
}

/// Une horloge MIDI à 120 BPM pendant `beats` temps ; rend l'instant du dernier top (µs).
fn clock(s: &mut State, beats: u32) -> u64 {
    let step = 60_000_000 / 120 / engine::tempo::TICKS_PER_BEAT as u64;
    let mut at = 0;
    for k in 0..beats * engine::tempo::TICKS_PER_BEAT {
        at += step;
        s.on_midi(Event::ClockTick, at, k as u64 + 1);
    }
    at
}

#[test]
fn the_tempo_source_reads_only_when_it_matters() {
    // le tempo du preset : rien après le tempo
    let s = sample();
    let t = head(&draw(&s, &Status::default(), 120));
    assert!(t.contains("♩ 120  "), "{t}");
    for word in ["preset", "tap", "MIDI", "(", "clic"] {
        assert!(!t.contains(word), "« {word} » n'a rien à dire ici : {t}");
    }

    // deux frappes : le tempo vient du tap, et ça se lit en gris
    let mut s = sample();
    s.on_midi(Event::Control { cc: 14, value: 127 }, 0, 0);
    s.on_midi(Event::Control { cc: 14, value: 127 }, 400_000, 0);
    let buf = draw(&s, &Status::default(), 120);
    assert!(head(&buf).contains("♩ 150 tap  "), "{}", head(&buf));
    assert_eq!(colors(&buf, "tap"), (theme::dim(), theme::inherit()));

    // une horloge lancée par la source : `MIDI`
    let mut s = sample();
    s.on_midi(Event::ClockStart, 0, 0);
    clock(&mut s, 3);
    let buf = draw(&s, &Status::default(), 120);
    assert!(head(&buf).contains("♩ 120 ⏵ MIDI"), "{}", head(&buf));
    assert_eq!(colors(&buf, "MIDI"), (theme::dim(), theme::inherit()));
}

/// **Une horloge dont le temps 1 n'est pas sûr** — rejointe au milieu d'un flux — passe en aplat
/// ambre à la place de `MIDI`, sans touche citée ; et elle tient à 80 colonnes, dans `browse` comme
/// sur scène (`regles-interface.md` § 7).
#[test]
fn an_unconfirmed_downbeat_is_an_amber_flat_that_fits_80_columns() {
    use super::set::{concert, staged};
    let mut browse = staged(concert(), Some((1, 0)));
    browse.metronome_routed = true;
    browse.metronome = true;
    let mut stage = staged(concert(), Some((1, 0)));
    stage.locked = true;
    stage.metronome = true;
    for s in [&mut browse, &mut stage] {
        clock(s, 3);
        assert!(!s.clock_phase_confirmed());
        for w in [80, 120] {
            let buf = draw(s, &Status::default(), w);
            let t = head(&buf);
            assert!(t.contains("♩ 120  TEMPS À CONFIRMER  clic"), "{w} colonnes : {t}");
            assert_eq!(colors(&buf, " TEMPS À CONFIRMER "), (theme::on_accent(), theme::warn()));
            assert!(!t.contains("MIDI") && !t.contains('*'), "{w} colonnes : {t}");
        }
    }
}

/// Une horloge qui se tait : le tempo est gardé, et l'état passe en aplat ambre, en capitales.
#[test]
fn a_lost_clock_is_an_amber_flat() {
    let mut s = sample();
    let at = clock(&mut s, 3);
    s.tick(at / 1000 + 600);
    for w in [80, 120] {
        let buf = draw(&s, &Status::default(), w);
        assert!(head(&buf).contains("♩ 120  HORLOGE PERDUE "), "{w} colonnes : {}", head(&buf));
        assert_eq!(colors(&buf, " HORLOGE PERDUE "), (theme::on_accent(), theme::warn()), "{w} colonnes");
        assert!(!head(&buf).contains("horloge perdue"), "{w} colonnes : {}", head(&buf));
    }
}

#[test]
fn the_click_reads_after_the_tempo_when_it_is_on() {
    let mut s = sample();
    s.metronome_routed = true;
    assert!(!head(&draw(&s, &Status::default(), 120)).contains("clic"));
    s.on_key(Key::Char('k'));
    // l'éclat passé, `clic` reste en gris
    s.tick(crate::notice::FLASH_MS);
    let buf = draw(&s, &Status::default(), 120);
    assert!(head(&buf).contains("♩ 120 clic  "), "{}", head(&buf));
    assert_eq!(colors(&buf, "clic"), (theme::dim(), theme::inherit()));
    s.on_key(Key::Char('k'));
    s.tick(2 * crate::notice::FLASH_MS);
    assert!(!head(&draw(&s, &Status::default(), 120)).contains("clic"));
}

/// L'instrument joué : en gris quand il est calibré, sans le mot — le gris dit le normal ; son
/// nom en capitales et `NON CALIBRÉE` dans un aplat ambre sinon.
#[test]
fn the_instrument_is_grey_when_calibrated_and_an_amber_flat_otherwise() {
    let s = sample();
    let calibrated =
        Status { instrument: Some(("1 BB 735A · itwo · calibrée".into(), true)), ..Default::default() };
    let buf = draw(&s, &calibrated, 160);
    assert!(head(&buf).trim_end().ends_with("  1 BB 735A · itwo"), "{}", head(&buf));
    assert_eq!(colors(&buf, "1 BB 735A"), (theme::dim(), theme::inherit()));

    let not = Status {
        instrument: Some(("2 Fretless · itwo · non calibrée".into(), false)),
        ..Default::default()
    };
    let buf = draw(&s, &not, 160);
    assert!(head(&buf).contains("  2 FRETLESS · ITWO · NON CALIBRÉE "), "{}", head(&buf));
    assert_eq!(colors(&buf, " 2 FRETLESS"), (theme::on_accent(), theme::warn()));

    // hors carte, sans mesure : le nom de la carte simulée reste, l'état aussi
    let sim = Status {
        instrument: Some(("1 BB 735A · carte simulée · non calibrée".into(), false)),
        ..Default::default()
    };
    let t = head(&draw(&s, &sim, 160));
    assert!(t.contains(" 1 BB 735A · CARTE SIMULÉE · NON CALIBRÉE "), "{t}");
}
