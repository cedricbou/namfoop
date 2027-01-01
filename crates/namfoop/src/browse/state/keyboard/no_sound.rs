//! **Sans aucun modèle ni aucune IR** : toute touche répond sans paniquer, dans chaque espace, et
//! l'écran se dessine. Les listes y sont vides ou réduites à une ligne, ce que les contextes de
//! l'oracle, bâtis sur des sons, n'atteignent pas.

use super::super::{IrChoice, State};
use super::all_keys;
use crate::browse::ui::{render, Status};
use crate::tui::{screen_text, Key};

/// Une installation neuve, et les touches qui mènent à chaque départ.
fn opened(path: &[Key]) -> State {
    let mut s = State::new(Vec::new(), Vec::new());
    for k in path {
        s.on_key(*k);
    }
    s
}

fn screen(s: &State, width: u16) -> String {
    screen_text(width, 25, |f| render(s, &Status::default(), f))
}

/// Le catalogue s'ouvre sur `nam`, puis `ir` : Entrée pose le bloc et ouvre son sélecteur.
const PICK_MODEL: [Key; 3] = [Key::Char('2'), Key::Char('a'), Key::Enter];
const PICK_IR: [Key; 4] = [Key::Char('2'), Key::Char('a'), Key::Down, Key::Enter];

#[test]
fn every_key_answers_without_any_sound() {
    let starts: [&[Key]; 7] = [
        &[],
        &[Key::Tab],
        &[Key::Tab, Key::Tab],
        &[Key::Char('2')],
        &[Key::Char('3')],
        &PICK_MODEL,
        &PICK_IR,
    ];
    let keys = all_keys();
    for start in starts {
        for (_, first) in &keys {
            let mut s = opened(start);
            s.on_key(*first);
            s.listen();
            screen(&s, 80);
            screen(&s, 160);
            for (_, second) in &keys {
                let mut s = opened(start);
                s.on_key(*first);
                s.on_key(*second);
                s.listen();
                assert!(s.model.is_none() && s.ir == IrChoice::None, "rien à choisir : {first:?} {second:?}");
            }
        }
    }
}

#[test]
fn the_screen_says_how_to_import_the_first_sounds() {
    for (path, missing) in [
        (&[][..], "Aucun modèle"),
        (&[Key::Tab][..], "Aucune IR"),
        (&PICK_MODEL[..], "Aucun modèle"),
        (&PICK_IR[..], "Aucune IR"),
    ] {
        for width in [80, 160] {
            let t = screen(&opened(path), width);
            let line = format!("{missing} · q quitter, puis namfoop import <zip>");
            assert!(t.contains(&line), "{line} en {width} colonnes :\n{t}");
        }
    }
    let mut s = opened(&[]);
    let t = screen(&s, 80);
    assert!(t.contains("son direct (DI, sans modèle)  ◀ écouté"), "la basse joue :\n{t}");
    s.on_key(Key::Down);
    s.listen();
    assert_eq!(s.message.text(), Some("son direct de la basse"), "aucune IR à proposer");
}

#[test]
fn a_library_with_sounds_does_not_talk_about_import() {
    for path in [&[][..], &[Key::Tab][..]] {
        let mut s = super::super::tests::sample();
        for k in path {
            s.on_key(*k);
        }
        assert!(!screen(&s, 160).contains("namfoop import"));
    }
}
