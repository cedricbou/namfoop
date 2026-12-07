//! La ligne « Pédalier » (`docs/design/pilotage-au-pied.md` § 12) : un switch reçu se traduit en
//! geste puis en commande, un switch en Single se repère, et ses quatre CC se règlent d'un coup.

use super::tests::{cc, new, typed};
use super::*;

fn last_effect(s: &State) -> String {
    s.log.back().map(|l| format!("{} {}", l.message, l.effect)).unwrap_or_default()
}

/// `CC 108 = 127`, puis le temps qui passe : `switch 4 tenu → outils`, par le détecteur et la
/// liaison du Set de `browse` ; un appui bref part au relâcher.
#[test]
fn un_switch_se_traduit_en_geste_puis_en_commande() {
    let mut s = new();
    s.on_midi("Ampero", &cc(108, 127, 1), 0);
    s.pedal_tick(300);
    assert!(s.log.is_empty(), "ni appui bref ni maintien encore");
    s.pedal_tick(650);
    assert_eq!(last_effect(&s), "CC 108 switch 4 tenu → outils");
    s.on_midi("Ampero", &cc(108, 0, 1), 700);
    assert_eq!(s.log.len(), 1, "le relâcher d'un maintien ne dit rien de plus");
    s.on_midi("Ampero", &cc(105, 127, 1), 1_000);
    s.on_midi("Ampero", &cc(105, 0, 1), 1_100);
    assert_eq!(last_effect(&s), "CC 105 switch 1 → son 1");
    assert!(s.last.contains_key(&Row::Gesture(None, Gesture::Switches)), "la ligne s'allume");
    assert!(s.stuck.is_empty());
}

/// Un switch en Single n'envoie rien au relâcher : un second appui, ou une seconde sans relâcher,
/// le trahit ; le relâcher efface l'alerte.
#[test]
fn un_appui_sans_relacher_dit_de_passer_en_momentary() {
    let mut s = new();
    s.on_midi("Ampero", &cc(106, 127, 1), 0);
    s.on_midi("Ampero", &cc(106, 127, 1), 300);
    assert!(s.stuck.contains(&None), "deux appuis sans relâcher");
    s.on_midi("Ampero", &cc(106, 0, 1), 400);
    assert!(s.stuck.is_empty());
    s.on_midi("Ampero", &cc(107, 127, 1), 1_000);
    s.pedal_tick(1_900);
    assert!(s.stuck.is_empty(), "moins d'une seconde : un maintien, peut-être");
    s.pedal_tick(2_000);
    assert!(s.stuck.contains(&None), "une seconde sans relâcher");
}

/// Régler la ligne : le CC du switch 1, les trois autres le suivent ; un CC déjà pris par un
/// autre geste, ou un switch 4 au-delà de 127, est refusé.
#[test]
fn les_quatre_switchs_se_reglent_d_un_coup() {
    let mut s = new();
    s.cursor = Row::Gesture(None, Gesture::Switches);
    s.on_key(Key::Enter);
    typed(&mut s, "125");
    s.on_key(Key::Enter);
    assert!(super::tests::input(&s).err.as_deref().is_some_and(|e| e.contains("124 au plus")));
    s.on_key(Key::Backspace);
    s.on_key(Key::Backspace);
    s.on_key(Key::Backspace);
    typed(&mut s, "12");
    s.on_key(Key::Enter);
    assert_eq!(
        super::tests::input(&s).err.as_deref(),
        Some("CC 14 appelle déjà le tap tempo : un bouton, un geste")
    );
    s.on_key(Key::Backspace);
    s.on_key(Key::Backspace);
    typed(&mut s, "20");
    s.on_key(Key::Enter);
    assert!(s.modal.is_none());
    assert_eq!(s.numbers(None).cc_switch, [20, 21, 22, 23]);
    assert_eq!(switches_text(s.numbers(None).cc_switch), "CC 20 à 23");
}
