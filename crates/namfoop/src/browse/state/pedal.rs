//! **Le détecteur de gestes du pédalier** ([ADR 0014](../../../../../docs/adr/0014-commandes-gestes-liaisons.md)) :
//! des appuis et des relâchers datés entrent, des gestes datés sortent — l'**appui bref** et le
//! **maintien** d'un switch. Il ne connaît **aucune commande** : ce qu'un geste déclenche se lit
//! dans la déclaration de la surface ([`super::midi::foot`]).
//!
//! Une seule chose lui vient de la liaison : savoir si le switch **porte un maintien** sur la
//! surface où l'on est. S'il n'en porte pas, l'appui bref part à l'appui ; s'il en porte un, on ne
//! sait qu'au relâcher que ce n'était pas un maintien, et l'appui bref part alors — **daté de
//! l'appui**, ce que le tap tempo lira.
//!
//! Machine pure, horloge fournie : la même ligne de temps (µs) que [`super::State::tick`].

/// La durée d'un **maintien** : un switch tenu au moins aussi longtemps n'est plus un appui bref.
/// Un réglage de namfoop, le même pour tout pédalier (ADR 0014) ; à confirmer sur l'Ampero.
pub const HOLD_MS: u64 = 600;
const HOLD_US: u64 = HOLD_MS * 1000;

/// Le nombre de switchs que namfoop écoute (`cc_switch`).
pub const SWITCHES: usize = 4;

/// Ce qu'un switch a produit. `switch` compte de 0 : ① est le switch 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gesture {
    /// L'appui bref, daté de l'**appui** (µs), même quand il part au relâcher.
    Tap { switch: usize, at_us: u64 },
    /// Le maintien : le switch est resté enfoncé [`HOLD_MS`].
    Hold { switch: usize },
}

/// Un switch enfoncé : depuis quand, et si son geste est déjà parti.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Press {
    at_us: u64,
    done: bool,
}

/// L'état des switchs, et si un switch a été reçu dans la session.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Pedal {
    down: [Option<Press>; SWITCHES],
    /// Un switch a été reçu : un pédalier en Momentary est là, et la barre du bas montre ses
    /// switchs jusqu'à la fin de la session. Rien ne s'enregistre.
    pub seen: bool,
}

impl Pedal {
    /// Le switch vient d'être enfoncé. `holds` : il porte un maintien sur la surface courante.
    pub fn press(&mut self, switch: usize, at_us: u64, holds: bool) -> Option<Gesture> {
        self.seen = true;
        let slot = self.down.get_mut(switch)?;
        *slot = Some(Press { at_us, done: !holds });
        (!holds).then_some(Gesture::Tap { switch, at_us })
    }

    /// Le switch vient d'être relâché. Un relâcher sans appui (un pédalier branché switch
    /// enfoncé) ne produit rien.
    pub fn release(&mut self, switch: usize, at_us: u64) -> Option<Gesture> {
        self.seen = true;
        let p = self.down.get_mut(switch)?.take()?;
        if p.done {
            None
        } else if at_us >= p.at_us + HOLD_US {
            // la boucle n'a pas encore vu passer l'échéance : c'est quand même un maintien
            Some(Gesture::Hold { switch })
        } else {
            Some(Gesture::Tap { switch, at_us: p.at_us })
        }
    }

    /// Le temps passe : le premier switch tenu depuis [`HOLD_MS`] donne son maintien, une fois.
    pub fn tick(&mut self, now_us: u64) -> Option<Gesture> {
        let (switch, p) = self.down.iter_mut().enumerate().find_map(|(i, p)| {
            p.as_mut().filter(|p| !p.done && now_us >= p.at_us + HOLD_US).map(|p| (i, p))
        })?;
        p.done = true;
        Some(Gesture::Hold { switch })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const MS: u64 = 1000;

    #[test]
    fn un_appui_bref_part_au_relacher_date_de_l_appui() {
        let mut p = Pedal::default();
        assert_eq!(p.press(0, 1_000 * MS, true), None);
        assert_eq!(p.tick(1_500 * MS), None);
        assert_eq!(p.release(0, 1_599 * MS), Some(Gesture::Tap { switch: 0, at_us: 1_000 * MS }));
    }

    #[test]
    fn a_599_ms_c_est_un_appui_bref_a_600_un_maintien() {
        let mut p = Pedal::default();
        p.press(1, 0, true);
        assert_eq!(p.release(1, 599 * MS), Some(Gesture::Tap { switch: 1, at_us: 0 }));
        p.press(1, 0, true);
        assert_eq!(p.release(1, 600 * MS), Some(Gesture::Hold { switch: 1 }));
    }

    #[test]
    fn le_maintien_part_sans_attendre_le_relacher_et_une_seule_fois() {
        let mut p = Pedal::default();
        p.press(1, 0, true);
        assert_eq!(p.tick(599 * MS), None);
        assert_eq!(p.tick(600 * MS), Some(Gesture::Hold { switch: 1 }));
        assert_eq!(p.tick(2_000 * MS), None);
        assert_eq!(p.release(1, 2_100 * MS), None, "le relâcher d'un maintien ne fait rien");
    }

    #[test]
    fn sans_maintien_l_appui_bref_part_a_l_appui() {
        let mut p = Pedal::default();
        assert_eq!(p.press(3, 42, false), Some(Gesture::Tap { switch: 3, at_us: 42 }));
        assert_eq!(p.tick(10_000 * MS), None);
        assert_eq!(p.release(3, 10_000 * MS), None);
    }

    #[test]
    fn deux_switchs_meles_et_un_relacher_sans_appui() {
        let mut p = Pedal::default();
        assert!(!p.seen);
        assert_eq!(p.release(2, 0), None, "relâcher sans appui : rien");
        assert!(p.seen, "mais un pédalier est là");
        p.press(0, 0, true);
        p.press(1, 100 * MS, true);
        assert_eq!(p.release(0, 200 * MS), Some(Gesture::Tap { switch: 0, at_us: 0 }));
        assert_eq!(p.tick(700 * MS), Some(Gesture::Hold { switch: 1 }));
        assert_eq!(p.press(9, 0, true), None, "un switch hors des quatre est ignoré");
    }
}
