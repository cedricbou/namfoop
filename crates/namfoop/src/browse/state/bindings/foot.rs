//! **Les commandes au pied** de chaque surface ([ADR 0014](../../../../../../docs/adr/0014-commandes-gestes-liaisons.md)) :
//! le geste d'un switch, la commande qu'il déclenche, et l'explication de l'aide. C'est la liaison
//! du pédalier à quatre switchs ; celle du clavier est la table des touches, à côté.
//!
//! La logique ne lit **jamais** un numéro de switch : elle reçoit une [`FootCommand`]. Le
//! détecteur de gestes ([`crate::browse::state::pedal`]) ne connaît, lui, que la question « ce
//! switch porte-t-il un maintien ici ? », à laquelle [`holds`] répond depuis cette table.
//!
//! Les numéros de switch comptent de 0 : ① est `Tap(0)`, « 1 tenu » est `Hold(0)`.

use super::super::context::Context;

/// Un geste de switch, sans sa date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootGesture {
    /// L'appui bref.
    Tap(usize),
    /// Le maintien.
    Hold(usize),
}

/// Ce que le bassiste fait au pied. Le vocabulaire est fermé : la table du § 13 de
/// `docs/design/pilotage-au-pied.md`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FootCommand {
    /// Jouer le son n (0 = le premier) du morceau joué — du morceau **visé**, s'il y en a un.
    PlaySound(usize),
    /// Viser le morceau précédent / suivant : rien ne change à l'oreille.
    AimPrev,
    AimNext,
    /// Oublier le morceau visé : rien n'a changé.
    ForgetAim,
}

/// Une liaison : un geste, sa commande, l'explication longue (aide `h`).
#[derive(Clone, Copy, Debug)]
pub struct Foot {
    pub gesture: FootGesture,
    pub command: FootCommand,
    pub what: &'static str,
}

const fn foot(gesture: FootGesture, command: FootCommand, what: &'static str) -> Foot {
    Foot { gesture, command, what }
}

use FootCommand as C;
use FootGesture as G;

/// L'espace Set et la scène : ① ② ③ les sons, 1 et 2 tenus visent (§ 4 et § 5).
const SET: &[Foot] = &[
    foot(G::Tap(0), C::PlaySound(0), "son 1 du morceau joué (du morceau visé pendant la visée)"),
    foot(G::Tap(1), C::PlaySound(1), "son 2 du morceau joué (du morceau visé pendant la visée)"),
    foot(G::Tap(2), C::PlaySound(2), "son 3 du morceau joué (du morceau visé pendant la visée)"),
    foot(G::Hold(0), C::AimPrev, "viser le morceau précédent — rien ne change à l'oreille"),
    foot(G::Hold(1), C::AimNext, "viser le morceau suivant — rien ne change à l'oreille"),
    foot(G::Tap(3), C::ForgetAim, "pendant la visée : l'oublier, rien ne change"),
];

/// Les liaisons au pied d'un contexte. Vide : le pédalier n'y fait rien encore.
pub fn foot_bindings(ctx: Context) -> &'static [Foot] {
    match ctx {
        Context::Set | Context::Stage => SET,
        _ => &[],
    }
}

/// La commande d'un geste dans ce contexte.
pub fn command(ctx: Context, g: FootGesture) -> Option<FootCommand> {
    foot_bindings(ctx).iter().find(|f| f.gesture == g).map(|f| f.command)
}

/// Le switch porte-t-il un maintien dans ce contexte ? S'il n'en porte pas, son appui bref part à
/// l'appui ; sinon, au relâcher (ADR 0014).
pub fn holds(ctx: Context, switch: usize) -> bool {
    foot_bindings(ctx).iter().any(|f| f.gesture == G::Hold(switch))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un geste n'a qu'une commande par contexte : sans quoi laquelle part serait un pari.
    #[test]
    fn un_geste_une_commande() {
        for ctx in Context::ALL {
            let t = foot_bindings(*ctx);
            for (i, f) in t.iter().enumerate() {
                assert!(
                    !t[..i].iter().any(|o| o.gesture == f.gesture),
                    "{ctx:?} : {:?} lié deux fois",
                    f.gesture
                );
            }
        }
    }
}
