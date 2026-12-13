//! **L'espace Chaîne** : le synoptique (l'éditeur), les réglages d'un élément, et la **sortie d'un
//! parallèle** (le `◇`), où la barre garde sa forme et grise ce qui ne s'y fait pas.
//!
//! La barre de la Chaîne a **deux lignes fixes** (`regles-interface.md` § 14) : celle du bloc, puis
//! celle du parallèle et du preset. Une entrée qui ne vaut pas pour l'élément visé passe en gris, à
//! sa place ; les règles du gris sont ici, avec la déclaration.

use super::{bind, k, n, Binding, Key, ARROWS, ENTER, UP_DOWN};
use crate::browse::state::chain::Spot;
use crate::browse::state::State;

/// Ce que vise le curseur du synoptique.
fn spot(s: &State) -> Spot {
    s.fx.chain.spot(s.fx.cursor)
}

/// `[ ] déplacer` : ni la chaîne vide, ni la sortie, ni l'en-tête d'une branche ne se déplacent.
fn no_move(s: &State) -> bool {
    matches!(spot(s), Spot::Empty | Spot::Merge | Spot::Header)
}

/// `x retirer` : rien à retirer sur une chaîne vide ni sur la sortie.
fn no_remove(s: &State) -> bool {
    matches!(spot(s), Spot::Empty | Spot::Merge)
}

/// `b couper` : ni la sortie, ni le `◆` ne se coupent.
fn no_cut(s: &State) -> bool {
    matches!(spot(s), Spot::Empty | Spot::Merge | Spot::Split)
}

/// `s parallèle` : seul un bloc de la série se met en parallèle (un seul niveau).
fn no_split(s: &State) -> bool {
    spot(s) != Spot::Block
}

/// `+ branche` : dans un parallèle seulement.
fn no_branch(s: &State) -> bool {
    !matches!(spot(s), Spot::Split | Spot::Header | Spot::BranchBlock)
}

/// `m muet` : sur une branche, son en-tête ou l'un de ses blocs.
fn no_mute(s: &State) -> bool {
    !matches!(spot(s), Spot::Header | Spot::BranchBlock)
}

/// Une entrée fixée à la ligne `row` de la barre, grise quand `off` le dit.
const fn at(row: u8, off: Option<fn(&State) -> bool>, b: Binding) -> Binding {
    Binding { row: Some(row), off, ..b }
}

pub(super) const PARAMS: &[Binding] = &[
    bind!(UP_DOWN, "↑↓", "choisir le réglage", "↑↓ réglage"),
    bind!(
        &[n(Key::Left), n(Key::Right), n(Key::ShiftLeft), n(Key::ShiftRight)],
        "←→",
        "changer la valeur (Maj : pas fin)",
        "←→ valeur   Maj+←→ fin"
    ),
    // La **liste blanche** du panneau : il refuse ce qui **édite** la chaîne et laisse
    // passer ce qui **écoute** ou **montre** — c'est ce qu'on fait en réglant un paramètre.
    bind!(&[k(','), k('.')], ", / .", "volume du preset (1 dB)", ", . volume"),
    bind!(&[k('r')], "r", "avec ou sans les effets, pour comparer en réglant", "r sans effets"),
    bind!(&[k('v')], "v", "montrer ou masquer les vumètres", ""),
    bind!(
        &[n(Key::Enter), n(Key::Esc)],
        "Entrée / Échap",
        "revenir à la chaîne — rien ne s'édite depuis les réglages",
        "Échap chaîne"
    ),
    bind!(
        &[n(Key::PageDown), n(Key::PageUp)],
        "PgDn / PgUp",
        "preset suivant / précédent — le geste du pédalier referme les réglages",
        ""
    ),
    bind!(
        &[n(Key::Home), n(Key::End)],
        "Début / Fin",
        "une page de presets en arrière / en avant — referme les réglages",
        ""
    ),
    bind!(&[k('S'), k('P')], "S / P", "enregistrer la chaîne en preset · ouvrir la banque", ""),
    bind!(
        &[],
        "division",
        "un effet de temps au tempo (1/8., 1/4…) : « time » passe alors entre parenthèses",
        ""
    ),
    bind!(
        &[],
        "aligné sur le DI",
        "un gain que l'alignement sur le DI annule : il ne change pas la sortie, seulement la \
         saturation de ce qui le suit",
        ""
    ),
];

/// Les touches de la Chaîne, sur un bloc comme sur la sortie d'un parallèle. `←→↑↓ aller` et
/// `Entrée régler` ouvrent la première ligne de la barre : le verbe d'`Entrée` suit le curseur
/// (`ui/footer.rs`).
pub(super) const CHAIN: &[Binding] = &[
    bind!(ARROWS, "←→ ↑↓", "se déplacer : séries et branches", ""),
    bind!(ENTER, "Entrée", "réglages · sur un nam ou un ir : choisir dans la bibliothèque", ""),
    bind!(&[n(Key::Tab), n(Key::BackTab)], "Tab", "réglages de l'élément sous le curseur", ""),
    at(
        0,
        None,
        bind!(
            &[k('a'), k('i')],
            "a / i",
            "ajouter un bloc après / avant le curseur (catalogue)",
            "a ajouter"
        ),
    ),
    at(
        0,
        Some(no_move),
        bind!(
            &[k('['), k(']'), k('{'), k('}')],
            "[ ] / { }",
            "déplacer dans la chaîne · changer de branche",
            "[ ] déplacer"
        ),
    ),
    at(
        0,
        Some(no_remove),
        bind!(
            &[k('x'), n(Key::Backspace)],
            "x",
            "retirer le bloc, la branche, ou défaire le parallèle",
            "x retirer"
        ),
    ),
    at(0, Some(no_cut), bind!(&[k('b')], "b", "couper ou remettre le bloc", "b couper")),
    at(1, Some(no_split), bind!(&[k('s')], "s", "mettre le bloc en parallèle", "s parallèle")),
    at(1, Some(no_branch), bind!(&[k('+'), k('=')], "+", "une branche de plus", "+ branche")),
    at(1, Some(no_mute), bind!(&[k('m')], "m", "rendre la branche muette", "m muet")),
    bind!(&[k('o'), k('p')], "o / p", "solo · polarité de la branche", ""),
    bind!(&[], "◇", "la sortie du parallèle : a y ajoute après lui (↑ : le ◆)", ""),
    at(
        1,
        None,
        bind!(
            &[k(','), k('.')],
            ", / .",
            "volume du preset (1 dB) : après l'alignement, donc il compte",
            ", . volume"
        ),
    ),
    at(1, None, bind!(&[k('r')], "r", "écouter avec ou sans les effets", "r sans effets")),
    bind!(&[k('v')], "v", "montrer ou masquer les vumètres", ""),
    at(
        1,
        None,
        bind!(
            &[n(Key::PageDown), n(Key::PageUp)],
            "PgDn / PgUp",
            "preset suivant / précédent (la banque en boucle)",
            "PgDn/PgUp preset"
        ),
    ),
    bind!(
        &[n(Key::Home), n(Key::End)],
        "Début / Fin",
        "une page de presets en arrière / en avant (la banque en boucle)",
        ""
    ),
    bind!(&[k('t')], "t", "déplier le TOML du preset", ""),
];

/// Les étages que la Chaîne redit : la banque et l'enregistrement finissent la seconde ligne ; une
/// chaîne vierge, le tap, le clic et l'accordeur se lisent dans l'aide.
pub(super) const OVERRIDES: &[Binding] = &[
    at(
        1,
        None,
        bind!(
            &[k('S'), k('P')],
            "S / P",
            "enregistrer la chaîne en preset · ouvrir la banque",
            "P banque   S enregistrer"
        ),
    ),
    bind!(&[k('n')], "n", "nouvelle chaîne vierge (le preset courant garde ses réglages)", ""),
    bind!(&[k('*')], "*", "tap tempo : deux frappes suffisent · modifie le preset, comme tout réglage", ""),
    bind!(&[k('k')], "k", "clic du métronome, dans les sorties in-ear seulement · éteint au démarrage", ""),
    bind!(
        &[super::KeySpec::Tuner],
        "u",
        "accordeur : coupe la basse (traitée et DI, micro et clic continuent), puis rend le son",
        ""
    ),
];
