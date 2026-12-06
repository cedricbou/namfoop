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
    assert!(t.contains("③ —") && t.contains("④ —"), "{t}");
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
