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
    /// Dans la Chaîne : le preset d'avant / d'après, entendu tout de suite ; une page de presets.
    PresetPrev,
    PresetNext,
    PresetPagePrev,
    PresetPageNext,
    /// Dans la Bibliothèque : la ligne d'avant / d'après, entendue après le délai d'écoute ; une
    /// page de lignes.
    LinePrev,
    LineNext,
    LinePagePrev,
    LinePageNext,
    /// Le tap tempo, daté de l'appui (§ 7) ; pendant une visée, il l'oublie ; à l'accordeur, il
    /// rend le son.
    TapTempo,
    /// L'accordeur : couper la basse (§ 7) ; déjà ouvert, rendre le son.
    Tuner,
    /// Dans « tempo · clic » : allumer ou éteindre le clic.
    Click,
    /// À l'accordeur : rendre le son, sans rien changer d'autre.
    RestoreSound,
    /// Ouvrir la couche d'outils (§ 6).
    OpenTools,
    /// L'entrée n (0 = la première) de la page des outils.
    ToolEntry(usize),
    /// La page des outils d'avant / d'après, sans boucler.
    ToolsPrev,
    ToolsNext,
    /// La page suivante en boucle ; sur une couche d'une page, le retour au jeu.
    ToolsCycle,
    /// Sortir des outils.
    ExitTools,
    /// Dans une liste des outils : la ligne d'avant / d'après, la choisir, revenir aux outils.
    ListPrev,
    ListNext,
    ListChoose,
    ListBack,
    /// Le retour au jeu : tout se referme avec sa réponse sûre (§ 1, règle 1).
    ReturnToGame,
    /// Outils › preset : enregistrer le preset courant sous son nom ; revenir à l'enregistré.
    SavePreset,
    RevertPreset,
    /// Pendant une Question (§ 8) : la réponse d'avant / d'après, valider la surlignée, la sûre.
    Answer(crate::question::Choice),
}

/// **Le même geste au clavier** : ses touches, ou la raison pour laquelle il n'en a pas. C'est ce
/// que l'oracle des commandes (`commands.ref.txt`) lit pour vérifier qu'une commande ne vit pas au
/// pied seul sans le dire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kbd {
    /// Les touches qui font la même chose sur cette surface.
    Keys(&'static [KeySpec]),
    /// Au pied seul, et pourquoi.
    FootOnly(&'static str),
}

/// Une liaison : un geste, sa commande, sa touche, l'explication longue (aide `h`).
#[derive(Clone, Copy, Debug)]
pub struct Foot {
    pub gesture: FootGesture,
    pub command: FootCommand,
    #[allow(dead_code, reason = "lu par l'oracle des commandes, dans commands.rs")]
    pub kbd: Kbd,
    pub what: &'static str,
}

const fn foot(gesture: FootGesture, command: FootCommand, kbd: Kbd, what: &'static str) -> Foot {
    Foot { gesture, command, kbd, what }
}

use super::{k, n, KeySpec};
use crate::tui::Key;
use FootCommand as C;
use FootGesture as G;

const fn keys(k: &'static [KeySpec]) -> Kbd {
    Kbd::Keys(k)
}

const UP: Kbd = keys(&[n(Key::Up)]);
const DOWN: Kbd = keys(&[n(Key::Down)]);
const ENTER: Kbd = keys(&[n(Key::Enter)]);
const ESC: Kbd = keys(&[n(Key::Esc)]);
const TAP: Kbd = keys(&[k('*')]);
const TUNER_KEY: Kbd = keys(&[KeySpec::Tuner]);
const BACK_TO_GAME: Kbd = keys(&[k('j')]);
const TOOLS_KEYS: Kbd = Kbd::FootOnly("au clavier, chaque entrée des outils a déjà sa touche");
const SOUND_K: Kbd =
    Kbd::FootOnly("le clavier joue le son voisin (PgUp PgDn) ou le morceau visé sur son son 1 (Entrée)");

/// Les gestes **du jeu**, les mêmes partout : 3 tenu l'accordeur, ④ le tap, 4 tenu les outils.
const fn tuner_hold() -> Foot {
    foot(G::Hold(2), C::Tuner, TUNER_KEY, "l'accordeur : coupe la basse (④ rend le son)")
}
const fn tools_hold() -> Foot {
    foot(G::Hold(3), C::OpenTools, TOOLS_KEYS, "les outils : ce qui n'a pas de switch")
}

/// L'espace Set et la scène : ① ② ③ les sons, 1 et 2 tenus visent (§ 4 et § 5).
const SET: &[Foot] = &[
    foot(G::Tap(0), C::PlaySound(0), SOUND_K, "son 1 du morceau joué (du morceau visé pendant la visée)"),
    foot(G::Tap(1), C::PlaySound(1), SOUND_K, "son 2 du morceau joué (du morceau visé pendant la visée)"),
    foot(G::Tap(2), C::PlaySound(2), SOUND_K, "son 3 du morceau joué (du morceau visé pendant la visée)"),
    foot(G::Hold(0), C::AimPrev, UP, "viser le morceau précédent — rien ne change à l'oreille"),
    foot(G::Hold(1), C::AimNext, DOWN, "viser le morceau suivant — rien ne change à l'oreille"),
    foot(
        G::Tap(3),
        C::TapTempo,
        TAP,
        "tap tempo · pendant la visée, l'oublier · à l'accordeur, rendre le son",
    ),
    tuner_hold(),
    tools_hold(),
];

/// La Chaîne, la banque de presets : ① ② le preset voisin, leurs maintiens une page ; ③ libre ;
/// 3 tenu, ④ et 4 tenu comme partout au jeu (§ 4).
const CHAIN: &[Foot] = &[
    foot(G::Tap(0), C::PresetPrev, keys(&[n(Key::PageUp)]), "le preset d'avant, entendu tout de suite"),
    foot(G::Tap(1), C::PresetNext, keys(&[n(Key::PageDown)]), "le preset d'après, entendu tout de suite"),
    foot(G::Hold(0), C::PresetPagePrev, keys(&[n(Key::Home)]), "une page de presets en arrière"),
    foot(G::Hold(1), C::PresetPageNext, keys(&[n(Key::End)]), "une page de presets en avant"),
    foot(G::Tap(3), C::TapTempo, TAP, "tap tempo · à l'accordeur, rendre le son"),
    tuner_hold(),
    tools_hold(),
];

/// La Bibliothèque : ① ② la ligne voisine, entendue après le délai d'écoute, leurs maintiens une
/// page ; ③ libre (« mettre dans la chaîne » reste au clavier) ; le reste comme partout au jeu.
const LIBRARY: &[Foot] = &[
    foot(
        G::Tap(0),
        C::LinePrev,
        keys(&[n(Key::PageUp), n(Key::Up)]),
        "la ligne d'avant, entendue après le délai d'écoute",
    ),
    foot(
        G::Tap(1),
        C::LineNext,
        keys(&[n(Key::PageDown), n(Key::Down)]),
        "la ligne d'après, entendue après le délai d'écoute",
    ),
    foot(G::Hold(0), C::LinePagePrev, keys(&[n(Key::Home)]), "une page de lignes en arrière"),
    foot(G::Hold(1), C::LinePageNext, keys(&[n(Key::End)]), "une page de lignes en avant"),
    foot(G::Tap(3), C::TapTempo, TAP, "tap tempo · à l'accordeur, rendre le son"),
    tuner_hold(),
    tools_hold(),
];

/// « tempo · clic » (§ 6) : ① ② tapent, ③ le clic, ④ ramène au jeu.
const TEMPO: &[Foot] = &[
    foot(G::Tap(0), C::TapTempo, TAP, "taper le tempo"),
    foot(G::Tap(1), C::TapTempo, TAP, "taper le tempo"),
    foot(G::Tap(2), C::Click, keys(&[k('k')]), "allumer ou éteindre le clic"),
    foot(G::Tap(3), C::ReturnToGame, ESC, "retour au jeu"),
    foot(G::Hold(3), C::ReturnToGame, BACK_TO_GAME, "retour au jeu"),
];

/// La couche d'outils : trois entrées par page, ④ sort (§ 6).
const TOOLS: &[Foot] = &[
    foot(G::Tap(0), C::ToolEntry(0), TOOLS_KEYS, "la première entrée de la page"),
    foot(G::Tap(1), C::ToolEntry(1), TOOLS_KEYS, "la deuxième entrée de la page"),
    foot(G::Tap(2), C::ToolEntry(2), TOOLS_KEYS, "la troisième entrée de la page"),
    foot(G::Tap(3), C::ExitTools, ESC, "sortir des outils : le son n'a pas changé"),
    foot(
        G::Hold(0),
        C::ToolsPrev,
        Kbd::FootOnly("au clavier, la couche n'a pas de pages"),
        "la page d'avant",
    ),
    foot(
        G::Hold(1),
        C::ToolsNext,
        Kbd::FootOnly("au clavier, la couche n'a pas de pages"),
        "la page d'après",
    ),
    foot(
        G::Hold(3),
        C::ToolsCycle,
        Kbd::FootOnly("au clavier, la couche n'a pas de pages"),
        "la page suivante, en boucle (une seule page : retour au jeu)",
    ),
];

/// Une liste des outils : ① ② visent, ③ choisit, ④ revient aux outils (§ 6).
const LIST: &[Foot] = &[
    foot(G::Tap(0), C::ListPrev, UP, "la ligne d'avant — rien ne change"),
    foot(G::Tap(1), C::ListNext, DOWN, "la ligne d'après — rien ne change"),
    foot(G::Tap(2), C::ListChoose, ENTER, "choisir la ligne visée"),
    foot(G::Tap(3), C::ListBack, ESC, "revenir aux outils"),
    foot(G::Hold(3), C::ReturnToGame, BACK_TO_GAME, "retour au jeu"),
];

/// « preset ▸ » (§ 6) : ① enregistrer, ② revenir à l'enregistré (une Question), ④ revenir aux
/// outils.
const PRESET: &[Foot] = &[
    foot(G::Tap(0), C::SavePreset, keys(&[k('S')]), "enregistrer le preset sous son nom"),
    foot(G::Tap(1), C::RevertPreset, keys(&[k('d')]), "revenir au preset tel qu'enregistré (une question)"),
    foot(G::Tap(3), C::ListBack, ESC, "revenir aux outils"),
    foot(G::Hold(3), C::ReturnToGame, BACK_TO_GAME, "retour au jeu"),
];

/// **L'accordeur** (§ 7) : ④ et 3 tenu rendent le son, 4 tenu ramène au jeu (le son revient).
/// Les autres gestes sont ceux du jeu dessous, s'ils jouent ([`command_in`]).
const TUNER: &[Foot] = &[
    foot(G::Tap(3), C::RestoreSound, ESC, "rendre le son"),
    foot(G::Hold(2), C::RestoreSound, TUNER_KEY, "rendre le son"),
    foot(G::Hold(3), C::ReturnToGame, BACK_TO_GAME, "retour au jeu : le son revient"),
];

/// **Une Question** (§ 8) : ① ② choisissent, ③ valide, ④ la réponse sûre ; 4 tenu donne la sûre
/// puis ramène au jeu. Les switchs répondent : ils ne jouent aucun son.
const QUESTION: &[Foot] = &[
    foot(G::Tap(0), C::Answer(crate::question::Choice::Prev), UP, "la réponse d'avant"),
    foot(G::Tap(1), C::Answer(crate::question::Choice::Next), DOWN, "la réponse d'après"),
    foot(G::Tap(2), C::Answer(crate::question::Choice::Validate), ENTER, "valider la réponse surlignée"),
    foot(G::Tap(3), C::Answer(crate::question::Choice::Safe), ESC, "la réponse sûre"),
    foot(G::Hold(3), C::ReturnToGame, BACK_TO_GAME, "la réponse sûre, puis retour au jeu"),
];

/// Toute autre surface — une fenêtre, un panneau : un seul geste, le retour au jeu (§ 10). Les
/// autres switchs disent que la fenêtre se ferme au clavier.
const WINDOW: &[Foot] = &[foot(
    G::Hold(3),
    C::ReturnToGame,
    BACK_TO_GAME,
    "retour au jeu : la fenêtre se referme sans rien changer",
)];

/// **Une saisie** : comme une fenêtre, mais `j` y est une lettre — seul 4 tenu la referme.
const TYPING: &[Foot] = &[foot(
    G::Hold(3),
    C::ReturnToGame,
    Kbd::FootOnly("pendant une saisie, j est une lettre"),
    "retour au jeu : la saisie se referme sans rien changer",
)];

/// Les liaisons au pied d'un contexte. Toute surface en a au moins une : 4 tenu.
pub fn foot_bindings(ctx: Context) -> &'static [Foot] {
    match ctx {
        Context::Set | Context::Stage => SET,
        Context::Chain | Context::ChainMerge => CHAIN,
        Context::Models | Context::Irs | Context::Blend => LIBRARY,
        Context::Tools => TOOLS,
        Context::ToolsList => LIST,
        Context::ToolsTempo => TEMPO,
        Context::ToolsPreset => PRESET,
        Context::Tuner => TUNER,
        Context::StageQuit
        | Context::ConfirmQuit
        | Context::ConfirmQuitEmpty
        | Context::ConfirmSwitch
        | Context::AskRevert
        | Context::SetEditRemove => QUESTION,
        Context::Naming
        | Context::Filtering
        | Context::PickerFiltering
        | Context::Catalog
        | Context::EditorTyping
        | Context::SetEditTyping => TYPING,
        _ => WINDOW,
    }
}

/// Ce que fait l'appui bref d'un switch à **toute** Question — celles de `browse` comme celle de la
/// préparation d'une session, qui n'a pas de contexte de `browse` : la même liaison, lue ici.
pub fn question_choice(switch: usize) -> Option<crate::question::Choice> {
    QUESTION.iter().find(|f| f.gesture == G::Tap(switch)).and_then(|f| match f.command {
        C::Answer(c) => Some(c),
        _ => None,
    })
}

/// La commande d'un geste dans ce contexte.
pub fn command(ctx: Context, g: FootGesture) -> Option<FootCommand> {
    foot_bindings(ctx).iter().find(|f| f.gesture == g).map(|f| f.command)
}

/// **La commande d'un geste sur la surface où l'on est**, `under` étant le jeu qu'elle recouvre :
/// celle de la surface, et à l'accordeur, à défaut, celle du jeu dessous — pour les seules
/// commandes qui jouent un son, une ligne ou un preset (qui rendent le son), ou visent un morceau
/// (viser ne change rien).
pub fn command_in(ctx: Context, under: Context, g: FootGesture) -> Option<FootCommand> {
    command(ctx, g).or_else(|| {
        (ctx == Context::Tuner).then(|| command(under, g)).flatten().filter(|c| {
            matches!(
                c,
                C::PlaySound(_)
                    | C::AimPrev
                    | C::AimNext
                    | C::PresetPrev
                    | C::PresetNext
                    | C::PresetPagePrev
                    | C::PresetPageNext
                    | C::LinePrev
                    | C::LineNext
                    | C::LinePagePrev
                    | C::LinePageNext
            )
        })
    })
}

impl FootCommand {
    /// La commande en quelques mots, hors de tout état : ce que l'écran MIDI dit d'un switch reçu.
    pub fn words(self) -> String {
        match self {
            C::PlaySound(k) => format!("son {}", k + 1),
            C::AimPrev => "viser le morceau précédent".into(),
            C::AimNext => "viser le morceau suivant".into(),
            C::PresetPrev => "preset précédent".into(),
            C::PresetNext => "preset suivant".into(),
            C::PresetPagePrev | C::LinePagePrev => "page précédente".into(),
            C::PresetPageNext | C::LinePageNext => "page suivante".into(),
            C::LinePrev => "ligne précédente".into(),
            C::LineNext => "ligne suivante".into(),
            C::TapTempo => "tap tempo".into(),
            C::Tuner => "accordeur".into(),
            C::Click => "clic".into(),
            C::RestoreSound => "rendre le son".into(),
            C::OpenTools => "outils".into(),
            C::ToolEntry(i) => format!("entrée {} des outils", i + 1),
            C::ToolsPrev => "page d'outils précédente".into(),
            C::ToolsNext => "page d'outils suivante".into(),
            C::ToolsCycle => "page d'outils suivante, en boucle".into(),
            C::ExitTools => "sortir des outils".into(),
            C::ListPrev => "ligne précédente".into(),
            C::ListNext => "ligne suivante".into(),
            C::ListChoose => "choisir".into(),
            C::ListBack => "revenir aux outils".into(),
            C::ReturnToGame => "retour au jeu".into(),
            C::SavePreset => "enregistrer le preset".into(),
            C::RevertPreset => "revenir au preset enregistré".into(),
            C::Answer(crate::question::Choice::Prev) => "réponse précédente".into(),
            C::Answer(crate::question::Choice::Next) => "réponse suivante".into(),
            C::Answer(crate::question::Choice::Validate) => "valider la réponse surlignée".into(),
            C::Answer(crate::question::Choice::Safe) => "la réponse sûre".into(),
        }
    }
}

/// **Ce qu'un geste fait dans l'espace Set et sur scène**, la surface de référence d'un pédalier :
/// l'écran MIDI le dit d'un switch reçu (`switch 4 tenu → outils`), sans session ni état.
pub fn set_meaning(g: FootGesture) -> Option<String> {
    command(Context::Set, g).map(FootCommand::words)
}

/// Le switch porte-t-il un maintien dans l'espace Set ? Le détecteur de l'écran MIDI en a besoin.
pub fn set_holds(switch: usize) -> bool {
    command(Context::Set, G::Hold(switch)).is_some()
}

/// Le switch porte-t-il un maintien sur la surface où l'on est (voir [`command_in`]) ?
pub fn holds_in(ctx: Context, under: Context, switch: usize) -> bool {
    command_in(ctx, under, G::Hold(switch)).is_some()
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
