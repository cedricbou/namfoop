//! **Ce que la scène répond** (`docs/design/regles-interface.md` § 8, ADR 0015), mesuré dans
//! l'état : le ton et la cible de chaque réponse, la ligne du bas, et ce que le temps et le geste
//! suivant en font. Le dessin est vérifié dans `ui/tests/said.rs`.

use crate::browse::state::midi::tests::scene;
use crate::browse::state::{Action, State};
use crate::notice::{Target, Tone, ERROR_MIN_MS, FLASH_MS};
use crate::tui::Key;
use midi_io::Event;

const MS: u64 = 1000;

/// La scène de `run --set` : « Le Phare » (deux sons) puis « Marée basse » (deux sons), le premier
/// son joué.
fn stage() -> State {
    let mut s = scene();
    s.locked = true;
    s
}

fn at(s: &State) -> Option<(usize, usize)> {
    s.set.as_ref().and_then(|x| x.at)
}

/// Un switch frappé : appui puis relâcher, cent millisecondes après.
fn foot(s: &mut State, switch: u8, t: u64) -> Action {
    s.on_midi(Event::Control { cc: 105 + switch, value: 127 }, t * MS, 0);
    s.on_midi(Event::Control { cc: 105 + switch, value: 0 }, (t + 100) * MS, 0)
}

/// Le preset « Punk chorus » disparaît de la bibliothèque : ses sons deviennent introuvables.
fn lose_punk_chorus(s: &mut State) {
    let names: Vec<String> = s.presets.iter().map(|p| p.name.clone()).collect();
    let set = s.set.as_mut().expect("un set");
    set.resync(|q| names.iter().position(|n| n == q).filter(|_| q != "Punk chorus"));
}

/// Changer de son, de morceau, jouer le morceau visé : une information, sur le son ou sur le
/// morceau, et la ligne du bas reste vide.
#[test]
fn a_change_is_shown_where_it_happens_and_the_line_stays_empty() {
    let mut s = stage();
    let said = |s: &mut State, key: Key| {
        assert!(matches!(s.on_key(key), Action::Play { .. }), "{key:?}");
        assert_eq!(s.message.text(), None, "{key:?} : aucun texte");
        s.message.answer()
    };
    assert_eq!(said(&mut s, Key::PageDown), Some((Tone::Info, Target::Sound(0, 1))), "son suivant");
    assert_eq!(said(&mut s, Key::PageUp), Some((Tone::Info, Target::Sound(0, 0))), "son précédent");
    assert_eq!(said(&mut s, Key::Right), Some((Tone::Info, Target::Song(1))), "morceau suivant");
    assert_eq!(said(&mut s, Key::Left), Some((Tone::Info, Target::Song(0))), "morceau précédent");
    s.on_key(Key::Down);
    assert_eq!(said(&mut s, Key::Enter), Some((Tone::Info, Target::Song(1))), "le morceau visé, joué");
    // le son voisin reste « le son », même quand il ouvre le morceau suivant
    s.on_key(Key::Left);
    s.on_key(Key::PageDown);
    assert_eq!(said(&mut s, Key::PageDown), Some((Tone::Info, Target::Sound(1, 0))));
    // l'éclat se retire avec l'horloge fournie
    assert_eq!(s.message.lit(Target::Sound(1, 0), s.now()), Some(Tone::Info));
    s.tick(FLASH_MS);
    assert_eq!(s.message.answer(), None);
}

/// Au pied et par le MIDI, la même réponse : le son dans le même morceau, le morceau quand il
/// change.
#[test]
fn the_foot_and_midi_answer_the_same_way() {
    let mut s = stage();
    assert!(matches!(foot(&mut s, 1, 0), Action::Play { .. }));
    assert_eq!(s.message.answer(), Some((Tone::Info, Target::Sound(0, 1))), "② : le son 2");
    assert_eq!(s.message.text(), None);
    // un Program Change appelle un morceau : c'est lui qui s'allume
    s.on_midi(Event::ProgramChange(4), 1_000 * MS, 0);
    assert!(matches!(s.tick(1_100), Action::Play { .. }));
    assert_eq!(at(&s), Some((1, 0)));
    assert_eq!(s.message.answer(), Some((Tone::Info, Target::Song(1))));
    assert_eq!(s.message.text(), None);
}

/// Au bout du set, rien ne change et le curseur s'allume, sans texte — au clavier comme au pied.
#[test]
fn the_ends_of_the_set_light_the_cursor() {
    let mut s = stage();
    for key in [Key::PageUp, Key::Left, Key::Up] {
        s.message.clear();
        assert_eq!(s.on_key(key), Action::None);
        assert_eq!(s.message.answer(), Some((Tone::Bump, Target::Cursor)), "{key:?}");
        assert_eq!(s.message.text(), None, "{key:?}");
        assert_eq!(at(&s), Some((0, 0)), "{key:?}");
    }
    // 1 tenu vise le morceau d'avant : il n'y en a pas
    s.message.clear();
    s.on_midi(Event::Control { cc: 105, value: 127 }, 5_000 * MS, 0);
    s.tick(5_650);
    assert_eq!(s.message.answer(), Some((Tone::Bump, Target::Cursor)), "1 tenu");
    assert_eq!(s.message.text(), None);
    assert_eq!(s.aim, None, "et rien n'est visé");
    // l'autre bout
    s.on_midi(Event::Control { cc: 105, value: 0 }, 5_700 * MS, 0);
    s.play_set_sound((1, 1));
    for key in [Key::PageDown, Key::Right, Key::Down] {
        s.message.clear();
        s.on_key(key);
        assert_eq!(s.message.answer(), Some((Tone::Bump, Target::Cursor)), "{key:?}");
        assert_eq!(at(&s), Some((1, 1)), "{key:?}");
    }
}

/// Un son dont le preset manque : le refus vise le son, la ligne le nomme, rien ne change à
/// l'oreille — et la ligne s'en va au geste suivant, touche ou switch.
#[test]
fn a_missing_sound_is_refused_on_the_sound_until_the_next_gesture() {
    let mut s = stage();
    lose_punk_chorus(&mut s);
    assert_eq!(foot(&mut s, 1, 0), Action::None, "② : le son 2 n'a plus de preset");
    assert_eq!(s.message.text(), Some("! Punk chorus introuvable"));
    assert_eq!(s.message.answer(), Some((Tone::Warn, Target::Sound(0, 1))));
    assert_eq!(s.message.marked(Target::Sound(0, 1)), Some(Tone::Warn), "le son garde son « ! »");
    assert_eq!(at(&s), Some((0, 0)), "le son joué n'a pas bougé");
    // le temps ne l'efface pas
    s.tick(60_000);
    assert_eq!(s.message.text(), Some("! Punk chorus introuvable"));
    // une touche, même refusée, est le geste suivant
    s.on_key(Key::Char('S'));
    assert_eq!(s.message.text(), None);
    assert_eq!(s.message.marked(Target::Sound(0, 1)), None);
    // un switch aussi
    foot(&mut s, 1, 61_000);
    assert_eq!(s.message.text(), Some("! Punk chorus introuvable"));
    foot(&mut s, 2, 62_000);
    assert_ne!(s.message.text(), Some("! Punk chorus introuvable"), "③ a effacé le refus");
}

/// Un son qui ne se charge pas : l'erreur vise le son, la ligne dit ce qui sonne encore, et elle
/// tient quatre secondes quoi qu'il arrive.
#[test]
fn a_sound_that_does_not_load_holds_its_line_four_seconds() {
    let mut s = stage();
    s.sound_installed();
    s.on_key(Key::PageDown);
    assert!(s.sound_not_loaded());
    assert_eq!(s.message.text(), Some("✕ Punk chorus non chargé · Chill verse gardé"));
    assert_eq!(s.message.answer(), Some((Tone::Error, Target::Sound(0, 1))));
    // avant quatre secondes : ni une touche refusée, ni un tap, ni un changement de son
    s.tick(ERROR_MIN_MS - 1);
    for key in [Key::Char('S'), Key::Char('*'), Key::PageUp] {
        s.on_key(key);
        assert_eq!(s.message.text(), Some("✕ Punk chorus non chargé · Chill verse gardé"), "{key:?}");
    }
    assert_eq!(s.message.marked(Target::Sound(0, 1)), Some(Tone::Error), "le son garde son « ✕ »");
    // après : elle attend le geste suivant, puis s'efface
    s.tick(ERROR_MIN_MS);
    assert!(s.message.text().is_some(), "le temps seul ne l'efface pas");
    s.on_key(Key::Char('S'));
    assert_eq!(s.message.text(), None);
}

/// Sans rien d'installé avant, la ligne ne prétend pas qu'un autre son est gardé.
#[test]
fn an_error_names_the_kept_sound_only_when_it_knows_it() {
    let mut s = stage();
    assert!(s.sound_not_loaded());
    assert_eq!(s.message.text(), Some("✕ Chill verse non chargé"));
}

/// Un preset illisible ne charge rien : la scène le dit comme un chargement impossible, la
/// position avance quand même, et le geste suivant passe au son d'après.
#[test]
fn an_unreadable_preset_is_an_error_and_blocks_nobody() {
    let mut s = stage();
    s.sound_installed();
    let punk = s.presets.iter().position(|p| p.name == "Punk chorus").expect("le preset");
    s.presets[punk].chain = None;
    s.presets[punk].broken = Some("modèle absent".into());
    s.on_key(Key::PageDown);
    assert_eq!(s.message.text(), Some("✕ Punk chorus non chargé · Chill verse gardé"));
    assert_eq!(s.message.answer(), Some((Tone::Error, Target::Sound(0, 1))));
    assert_eq!(at(&s), Some((0, 1)), "la position est sur le son qui n'a pas chargé");
    s.tick(ERROR_MIN_MS);
    s.on_key(Key::PageDown);
    assert_eq!(at(&s), Some((1, 0)), "le geste suivant repart de là");
}

/// Hors de la scène, rien ne change : l'espace Set garde ses phrases, et un chargement
/// impossible reste à la boucle.
#[test]
fn outside_the_stage_the_set_space_keeps_its_sentences() {
    let mut s = scene();
    s.on_key(Key::PageUp);
    assert_eq!(s.message.text(), Some("début du set"));
    assert_eq!(s.message.answer(), None, "ni ton ni cible");
    s.on_key(Key::Left);
    assert_eq!(s.message.text(), Some("premier morceau"));
    s.on_key(Key::Up);
    assert_eq!(s.message.text(), Some("premier morceau"), "↑ en haut de la liste ne dit rien");
    s.on_key(Key::PageDown);
    assert_eq!(s.message.text(), Some("1/2 · Le Phare · son 2/2"));
    lose_punk_chorus(&mut s);
    s.play_set_sound((1, 0));
    assert_eq!(s.message.text(), Some("ce son n'est pas jouable (preset introuvable)"));
    assert!(!s.sound_not_loaded(), "hors de la scène, la boucle garde son message");
    assert_eq!(s.message.text(), Some("ce son n'est pas jouable (preset introuvable)"));
}
