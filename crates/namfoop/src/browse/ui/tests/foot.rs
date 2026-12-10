//! **Le pédalier à l'écran** (`docs/design/pilotage-au-pied.md` § 4 et § 5) : la barre des switchs,
//! qui ne remplace celle du clavier qu'une fois un switch reçu, et le morceau visé, qui clignote
//! pendant que ce qui joue reste à sa place.

use super::set::{concert, shot, staged};
use midi_io::Event;

const MS: u64 = 1000;

/// Les deux lignes de la barre des switchs : la frappe, puis le maintien.
fn bar(screen: &str) -> (String, String) {
    let lines: Vec<&str> = screen.lines().collect();
    (lines[lines.len() - 2].to_string(), lines[lines.len() - 1].to_string())
}

/// La cellule où commence `what` dans une ligne.
fn column(line: &str, what: &str) -> usize {
    let at = line.find(what).unwrap_or_else(|| panic!("« {what} » manque : {line}"));
    line[..at].chars().count()
}

#[test]
fn la_barre_des_switchs_remplace_celle_du_clavier_au_premier_switch() {
    let mut s = staged(concert(), Some((1, 0)));
    let t = shot(&s, 120, 30);
    assert!(t.contains("PgDn/PgUp son") && !t.contains("① fuzz"), "barre du clavier :\n{t}");
    s.on_midi(Event::Control { cc: 108, value: 127 }, 0, 0);
    s.on_midi(Event::Control { cc: 108, value: 0 }, 100 * MS, 0);
    let t = shot(&s, 120, 30);
    // quatre colonnes, une par switch : la frappe au-dessus, le maintien dessous
    let (taps, holds) = bar(&t);
    let pairs = [
        ("① fuzz", "tenu ◀ morceau"),
        ("② clean", "tenu morceau ▶"),
        ("③ —", "tenu accordeur"),
        ("④ ♩ tap", "tenu outils"),
    ];
    for (i, (tap, hold)) in pairs.iter().enumerate() {
        assert_eq!(column(&taps, tap), 1 + i * (119 / 4), "le switch {} à sa colonne :\n{t}", i + 1);
        assert_eq!(column(&holds, hold), column(&taps, tap) + 2, "son maintien dessous :\n{t}");
    }
    assert!(!t.contains("PgDn/PgUp son"), "la barre du clavier a laissé la place :\n{t}");
}

#[test]
fn le_morceau_vise_clignote_et_ce_qui_joue_reste_a_sa_place() {
    let mut s = staged(concert(), Some((1, 0)));
    s.on_midi(Event::Control { cc: 106, value: 127 }, 0, 0);
    s.tick(700);
    let t = shot(&s, 120, 30);
    assert!(t.contains("→ 3 Néon"), "l'en-tête :\n{t}");
    // `▶` suit le curseur, sur le morceau visé ; le morceau joué reste vert, son son garde ♪
    assert!(t.contains("▶ 3 Néon ") && t.contains("  2 Le Phare"), "le curseur sur le morceau visé :\n{t}");
    assert!(t.contains("♪ fuzz"), "ce qui sonne garde son ♪ :\n{t}");
    assert!(t.contains("① drive"), "le son que ① jouerait :\n{t}");
    // le coin du cadre affiche le morceau visé ; le cadre garde le morceau joué
    let frame = t.lines().find(|l| l.contains("┌─ 2 Le Phare")).expect("le cadre du morceau joué");
    assert!(frame.contains("▶ 3 Néon"), "{frame}");
    let (taps, _) = bar(&t);
    assert!(taps.contains("① drive") && taps.contains("④ ✕ annuler"), "la barre :\n{t}");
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
    let (taps, holds) = bar(&t);
    assert_eq!(column(&holds, "tenu page suivante"), column(&taps, "④ ✕ sortir") + 2, "la barre :\n{t}");
    assert!(!holds[..holds.find("tenu").unwrap()].contains('①'), "① n'a pas de maintien ici :\n{t}");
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
    let (taps, holds) = bar(&t);
    assert_eq!(column(&holds, "tenu rendre le son"), column(&taps, "③ —") + 2, "3 tenu rend le son :\n{t}");
    assert!(taps.contains("④ rendre le son"), "{t}");
    assert!(taps.contains("① fuzz"), "{t}");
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
