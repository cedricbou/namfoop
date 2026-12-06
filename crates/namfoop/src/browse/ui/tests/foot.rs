//! **Le pédalier à l'écran** (`docs/design/pilotage-au-pied.md` § 4 et § 5) : la barre des switchs,
//! qui ne remplace celle du clavier qu'une fois un switch reçu, et le morceau visé, qui clignote
//! pendant que ce qui joue reste à sa place.

use super::set::{concert, shot, staged};
use midi_io::Event;

const MS: u64 = 1000;

#[test]
fn la_barre_des_switchs_remplace_celle_du_clavier_au_premier_switch() {
    let mut s = staged(concert(), Some((1, 0)));
    let t = shot(&s, 120, 30);
    assert!(t.contains("PgDn/PgUp son") && !t.contains("① son 1"), "barre du clavier :\n{t}");
    s.on_midi(Event::Control { cc: 108, value: 127 }, 0, 0);
    s.on_midi(Event::Control { cc: 108, value: 0 }, 100 * MS, 0);
    let t = shot(&s, 120, 30);
    assert!(t.contains("① son 1 · fuzz · tenu : ◀ morceau"), "{t}");
    assert!(t.contains("② son 2 · clean · tenu : morceau ▶"), "{t}");
    assert!(t.contains("③ — · tenu : accordeur") && t.contains("④ ♩ tap tempo · tenu : outils"), "{t}");
    assert!(!t.contains("PgDn/PgUp son"), "la barre du clavier a laissé la place :\n{t}");
}

#[test]
fn le_morceau_vise_clignote_et_ce_qui_joue_reste_a_sa_place() {
    let mut s = staged(concert(), Some((1, 0)));
    s.on_midi(Event::Control { cc: 106, value: 127 }, 0, 0);
    s.tick(700);
    let t = shot(&s, 120, 30);
    assert!(t.contains("→ 3 Néon"), "l'en-tête et la colonne :\n{t}");
    assert!(t.contains("▶ 2 Le Phare"), "le morceau joué garde son ▶ :\n{t}");
    assert!(t.contains("① drive"), "le son que ① jouerait :\n{t}");
    assert!(t.contains("tu joues : Le Phare · fuzz"), "{t}");
    assert!(t.contains("① → Néon · drive") && t.contains("④ ✕ annuler"), "la barre :\n{t}");
}

#[test]
fn la_couche_d_outils_montre_ses_entrees_sous_leur_switch() {
    let mut s = staged(concert(), Some((1, 0)));
    s.on_midi(Event::Control { cc: 108, value: 127 }, 0, 0);
    s.tick(700);
    let t = shot(&s, 120, 30);
    assert!(t.contains("OUTILS · page 1/2") && t.contains("OUTILS 1/2"), "la fenêtre et l'en-tête :\n{t}");
    assert!(t.contains("① espace ▸") && t.contains("② tempo · clic ▸") && t.contains("③ preset ▸"), "{t}");
    assert!(t.contains("le son ne change pas"), "{t}");
    assert!(t.contains("④ ✕ sortir · tenu : page suivante"), "la barre des switchs :\n{t}");
    s.on_midi(Event::Control { cc: 105, value: 127 }, 1_000 * MS, 0);
    s.on_midi(Event::Control { cc: 105, value: 0 }, 1_100 * MS, 0);
    let t = shot(&s, 120, 30);
    assert!(t.contains("▶ 3 Set") && t.contains("2 Chaîne"), "la liste, sur l'espace courant :\n{t}");
    assert!(t.contains("③ choisir"), "{t}");
}

#[test]
fn a_l_accordage_la_barre_dit_encore_ce_que_font_les_switchs() {
    let mut s = staged(concert(), Some((1, 0)));
    s.on_midi(Event::Control { cc: 107, value: 127 }, 0, 0);
    s.tick(700);
    s.on_midi(Event::Control { cc: 107, value: 0 }, 750 * MS, 0);
    assert!(s.bass_cut());
    let t = shot(&s, 120, 30);
    assert!(t.contains("④ rendre le son") && t.contains("tenu : rendre le son"), "{t}");
    assert!(t.contains("① son 1 · fuzz"), "{t}");
}

/// La pile des surfaces se dessine dans son ordre : « Quitter la scène ? », ouverte à l'accordeur,
/// passe **au-dessus** de lui, au lieu de disparaître grisée dessous.
#[test]
fn la_question_de_sortie_passe_au_dessus_de_l_accordeur() {
    use crate::tui::Key;
    let mut s = staged(concert(), Some((1, 0)));
    s.locked = true;
    s.on_key(Key::Char('u'));
    s.on_key(Key::Char('q'));
    assert!(s.bass_cut() && s.confirm_quit, "la basse reste coupée pendant la question");
    let t = shot(&s, 120, 30);
    assert!(t.contains("Q quitter la scène"), "la question est là :\n{t}");
    // et elle n'est pas grisée : la ligne de son titre garde une autre couleur que le gris
    let mut term = ratatui::Terminal::new(ratatui::backend::TestBackend::new(120, 30)).unwrap();
    term.draw(|f| super::super::render(&s, &super::super::Status::default(), f)).unwrap();
    let buf = term.backend().buffer();
    let row = (0..30u16)
        .find(|y| {
            (0..120u16).map(|x| buf[(x, *y)].symbol()).collect::<String>().contains("Quitter la scène ?")
        })
        .expect("la ligne du titre");
    let grey = crate::theme::dim();
    assert!((0..120u16).any(|x| buf[(x, row)].fg != grey), "la question est grisée sous l'accordeur");
}
