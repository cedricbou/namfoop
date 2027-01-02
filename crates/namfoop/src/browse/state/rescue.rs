//! **Le son de secours** vu de l'écran : le moteur a passé la basse en direct parce que le son joué
//! est trop lourd pour la machine (`engine::Engine::rescued`). L'écran le dit tant que ça dure — la
//! ligne de mesures par son aplat, la ligne de message par [`Says::TooHeavy`] —, et un son
//! **redemandé** est alors rejoué au lieu d'être tenu pour déjà installé.

use super::State;
use crate::notice::{Message, Target, Tone};

/// Le son de secours, et le son redemandé pendant qu'il joue.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rescue {
    on: bool,
    /// Un son vient d'être choisi pendant le secours : à rejouer même si c'est le même.
    again: bool,
}

/// Ce que l'écran dit pendant le secours.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Says {
    /// `✕ Trop lourd · basse en direct · changer de son`.
    TooHeavy,
}

impl Message for Says {
    fn words(&self) -> String {
        match self {
            Says::TooHeavy => "Trop lourd · basse en direct · changer de son",
        }
        .into()
    }
}

impl State {
    /// **Le son de secours joue-t-il ?** La boucle le dit à chaque tour. Le passage en secours
    /// s'annonce par un éclat ; sa ligne, elle, dure autant que lui, sans dépendre du geste suivant.
    pub fn set_rescued(&mut self, on: bool) {
        if on && !self.rescue.on {
            self.message.flash(Tone::Error, Target::Line, self.now);
        }
        if !on {
            self.rescue.again = false;
        }
        self.rescue.on = on;
    }

    pub fn rescued(&self) -> bool {
        self.rescue.on
    }

    /// Un son vient d'être **choisi** : en secours, il se rejoue même si c'est celui qu'on quitte.
    pub(super) fn sound_chosen(&mut self) {
        self.rescue.again |= self.rescue.on;
    }

    /// La demande qui part doit-elle rejouer un son identique au dernier ? Vrai une fois par choix.
    pub fn take_again(&mut self) -> bool {
        std::mem::take(&mut self.rescue.again)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::browse::state::keyboard::all_keys;
    use crate::browse::state::preset::Pending;
    use crate::browse::state::tests::sample;
    use crate::browse::state::Action;
    use crate::notice::{faults, FLASH_MS};
    use crate::tui::Key;

    #[test]
    fn the_message_follows_the_writing_rules() {
        let keys: Vec<String> =
            all_keys().into_iter().map(|(name, _)| name.trim_matches('\'').to_string()).collect();
        assert_eq!(faults(Tone::Error, &Says::TooHeavy, &keys), Vec::<String>::new());
    }

    /// L'éclat n'arrive qu'une fois, au passage en secours ; la fin du secours se tait.
    #[test]
    fn going_to_the_rescue_flashes_once() {
        let mut s = sample();
        s.set_rescued(true);
        assert_eq!(s.message.lit(Target::Line, s.now()), Some(Tone::Error));
        s.tick(FLASH_MS);
        s.set_rescued(true);
        assert_eq!(s.message.lit(Target::Line, s.now()), None, "pas un éclat par tour");
        s.set_rescued(false);
        assert!(!s.rescued() && s.message.text().is_none());
    }

    /// Redemander un son ne le rejoue que pendant le secours, et une fois par geste.
    #[test]
    fn only_a_sound_chosen_during_the_rescue_is_played_again() {
        let mut s = sample();
        let choose = |s: &mut State| {
            let action = s.apply_pending(Pending::New);
            assert!(matches!(action, Action::Play { .. }));
        };
        choose(&mut s);
        assert!(!s.take_again(), "hors du secours, le même son n'est pas rebâti");
        s.set_rescued(true);
        assert!(!s.take_again(), "rien n'est réessayé tout seul");
        choose(&mut s);
        assert!(s.take_again());
        assert!(!s.take_again());
        assert_eq!(s.apply_pending(Pending::Preset(usize::MAX)), Action::None);
        assert!(!s.take_again(), "un preset qui ne se charge pas ne demande rien");
        choose(&mut s);
        s.set_rescued(false);
        assert!(!s.take_again(), "oublié avec le secours");
    }

    /// Dans la Bibliothèque, changer de ligne choisit un son ; buter au bout de la liste, non.
    #[test]
    fn bumping_the_end_of_the_list_tries_nothing_again() {
        let mut s = sample();
        s.on_key(Key::Char('1'));
        s.set_rescued(true);
        s.on_key(Key::Up);
        assert!(!s.take_again());
        s.on_key(Key::Down);
        assert!(s.take_again());
    }
}
