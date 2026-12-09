//! **Les règles de ce que l'écran répond** (ADR 0015, `docs/design/regles-interface.md` § 12),
//! mesurées sur l'écran repris — la scène — en jouant chaque touche et chaque geste au pied :
//!
//! 1. une touche possédée qui ne change rien répond par l'éclat « sans effet », et lui seul ;
//! 2. un refus ou une erreur a un ton et une cible, et une erreur ne vise jamais la ligne du bas.
//!
//! Chaque règle est aussi jouée sur un cas fautif écrit à la main : une règle qui ne sait pas
//! échouer ne protège de rien. La troisième règle de l'ADR — aucun message ne cite une touche —
//! porte sur le catalogue, et se vérifie à côté de lui (`set/says.rs`).

use super::super::commands::{gesture_name, play_gesture, GESTURES};
use super::super::context::Context;
use super::super::midi::tests::scene;
use super::contexts::contexts;
use super::{all_keys, fingerprint};
use crate::browse::state::{Action, State};
use crate::notice::{Target, Tone};
use crate::tui::Key;

/// Ce que l'écran a répondu à un geste.
struct Reply {
    /// La touche ou le geste, par son nom dans les oracles.
    what: String,
    /// Une action en est sortie, ou un champ d'état a changé.
    acted: bool,
    /// Le texte de la ligne du bas.
    text: Option<String>,
    /// Le ton et la cible de la réponse ; `None` : rien, ou un message sans ton.
    answer: Option<(Tone, Target)>,
}

fn reply(what: String, acted: bool, s: &State) -> Reply {
    Reply { what, acted, text: s.message.text().map(str::to_string), answer: s.message.answer() }
}

/// La scène de l'oracle du clavier : un set de deux morceaux, le premier son joué.
fn stage() -> State {
    let case = contexts().into_iter().find(|c| (c.build)().context() == Context::Stage).expect("la scène");
    (case.build)()
}

/// La même scène de concert, dont un preset manque : le son 2 du morceau joué est introuvable.
fn stage_with_a_missing_sound() -> State {
    let mut s = scene();
    s.locked = true;
    let names: Vec<String> = s.presets.iter().map(|p| p.name.clone()).collect();
    let set = s.set.as_mut().expect("un set");
    set.resync(|q| names.iter().position(|n| n == q).filter(|_| q != "Punk chorus"));
    s
}

/// Chaque touche, jouée par `play` sur une scène neuve.
fn key_replies(build: fn() -> State, play: &dyn Fn(&mut State, Key) -> Action) -> Vec<Reply> {
    all_keys()
        .into_iter()
        .map(|(name, key)| {
            let mut s = build();
            let before = fingerprint(&s);
            let acted = play(&mut s, key) != Action::None || fingerprint(&s) != before;
            reply(name, acted, &s)
        })
        .collect()
}

/// Chaque geste du pédalier, joué sur une scène neuve.
fn foot_replies(build: fn() -> State) -> Vec<Reply> {
    GESTURES
        .into_iter()
        .map(|g| {
            let (mut s, mut witness) = (build(), build());
            let acted = play_gesture(&mut s, &mut witness, g) || fingerprint(&s) != fingerprint(&witness);
            reply(gesture_name(g), acted, &s)
        })
        .collect()
}

/// **Les gestes de la scène qui disent encore une phrase sans ton** alors qu'ils ne changent rien
/// de ce que l'oracle mesure : le prompteur (`Fin`, `Début`), le tempo (`*`, ④), le clic (`k`),
/// le retour au jeu (`j`), l'accordeur (`u`, 3 tenu), les outils (4 tenu), le switch sans son (③).
/// La liste ne fait que raccourcir : en retirer un nom quand son geste passe à un ton.
const STILL_LEGACY: &[&str] = &["Fin", "Début", "'*'", "'j'", "'k'", "'u'", "③", "3 tenu", "4 tenu"];

/// **Règle 1** : ne rien changer et répondre « sans effet » vont ensemble. Une touche qui ne
/// change rien et se tait, ou répond d'un autre ton, est fautive ; une touche qui change quelque
/// chose et répond « sans effet » aussi.
fn rule_bump(replies: &[Reply], still_legacy: &[&str]) -> Vec<String> {
    let mut bad = Vec::new();
    for r in replies {
        let bump = matches!(r.answer, Some((Tone::Bump, _)));
        let legacy = r.text.is_some() && r.answer.is_none();
        let listed = still_legacy.contains(&r.what.as_str());
        if listed && (r.acted || !legacy) {
            bad.push(format!("{} : ne dit pas de phrase sans ton, à retirer de la liste", r.what));
        } else if r.acted && bump {
            bad.push(format!("{} : change quelque chose et répond « sans effet »", r.what));
        } else if !r.acted && !bump && !listed {
            let got = match (&r.answer, &r.text) {
                (Some((tone, _)), _) => format!("répond « {} »", tone.name()),
                (None, Some(text)) => format!("dit « {text} » sans ton"),
                (None, None) => "se tait".into(),
            };
            bad.push(format!("{} : ne change rien et {got}", r.what));
        }
    }
    bad
}

/// **Règle 2** : un refus ou une erreur a un ton et une cible. Une ligne qui s'ouvre par `!` ou
/// `✕` sans ton est fautive ; une erreur qui vise la ligne du bas aussi — sans rien à désigner,
/// elle vise le tour de l'écran.
fn rule_target(replies: &[Reply]) -> Vec<String> {
    let mut bad = Vec::new();
    for r in replies {
        let refusal = r.text.as_deref().is_some_and(|t| t.starts_with("! ") || t.starts_with("✕ "));
        match r.answer {
            None if refusal => bad.push(format!("{} : un refus sans ton ni cible", r.what)),
            Some((Tone::Error, Target::Line)) => {
                bad.push(format!("{} : une erreur vise la ligne du bas", r.what))
            }
            Some((Tone::Warn | Tone::Error, _)) if !refusal => {
                bad.push(format!("{} : un refus sans son signe sur la ligne", r.what))
            }
            _ => {}
        }
    }
    bad
}

/// Tout ce que la scène répond : ses touches et ses gestes, puis les refus et les erreurs.
fn everything_the_stage_answers() -> Vec<Reply> {
    let mut all = key_replies(stage, &|s, k| s.on_key(k));
    all.extend(foot_replies(stage));
    all.extend(foot_replies(stage_with_a_missing_sound));
    // un son qui ne se charge pas : la boucle le dit quand le thread de construction échoue
    let mut s = stage();
    s.sound_installed();
    s.on_key(Key::PageDown);
    assert!(s.sound_not_loaded(), "la scène prend l'échec d'un chargement");
    all.push(reply("son qui ne se charge pas".into(), false, &s));
    all
}

#[test]
fn regle_1_ne_rien_changer_repond_sans_effet() {
    let mut replies = key_replies(stage, &|s, k| s.on_key(k));
    replies.extend(foot_replies(stage));
    assert_eq!(rule_bump(&replies, STILL_LEGACY), Vec::<String>::new());
    // les butées et les touches hors de la liste blanche sont bien de cette famille
    let bumps = |what: &str| replies.iter().find(|r| r.what == what).and_then(|r| r.answer);
    assert_eq!(bumps("PgUp"), Some((Tone::Bump, Target::Cursor)), "début du set");
    assert_eq!(bumps("←"), Some((Tone::Bump, Target::Cursor)), "premier morceau");
    assert_eq!(bumps("↑"), Some((Tone::Bump, Target::Cursor)), "haut de la set list");
    assert_eq!(bumps("1 tenu"), Some((Tone::Bump, Target::Cursor)), "viser avant le premier morceau");
    assert_eq!(bumps("'S'"), Some((Tone::Bump, Target::Mode)), "une touche d'édition");
    assert_eq!(bumps("'é'"), Some((Tone::Bump, Target::Mode)), "une touche qui n'existe pas");

    // fautif : une butée avalée sans rien répondre
    let silent = key_replies(stage, &|s, k| if k == Key::PageUp { Action::None } else { s.on_key(k) });
    assert_eq!(rule_bump(&silent, STILL_LEGACY), ["PgUp : ne change rien et se tait"]);
    // fautif : une butée qui répond du ton d'un changement
    let wrong = key_replies(stage, &|s, k| {
        if k == Key::Up {
            s.message.flash(Tone::Info, Target::Cursor, 0);
            return Action::None;
        }
        s.on_key(k)
    });
    assert_eq!(rule_bump(&wrong, STILL_LEGACY), ["↑ : ne change rien et répond « info »"]);
    // fautif : « sans effet » sur une touche qui change de son
    let lying = key_replies(stage, &|s, k| {
        let a = s.on_key(k);
        if k == Key::PageDown {
            s.message.flash(Tone::Bump, Target::Cursor, 0);
        }
        a
    });
    assert_eq!(rule_bump(&lying, STILL_LEGACY), ["PgDn : change quelque chose et répond « sans effet »"]);
    // fautif, écrit à la main : une phrase sans ton, hors de la liste de celles qui restent
    let chatty =
        [Reply { what: "PgUp".into(), acted: false, text: Some("début du set".into()), answer: None }];
    assert_eq!(rule_bump(&chatty, STILL_LEGACY), ["PgUp : ne change rien et dit « début du set » sans ton"]);
    // et la liste ne garde pas un geste qui a pris un ton
    assert_eq!(
        rule_bump(&replies, &["PgUp"]).first().map(String::as_str),
        Some("PgUp : ne dit pas de phrase sans ton, à retirer de la liste")
    );
}

#[test]
fn regle_2_un_refus_ou_une_erreur_a_une_cible() {
    let replies = everything_the_stage_answers();
    assert_eq!(rule_target(&replies), Vec::<String>::new());
    // la règle n'est pas vide : la scène refuse et échoue bien, chaque fois sur un son
    let said = |tone: Tone| replies.iter().find(|r| r.answer.is_some_and(|(t, _)| t == tone));
    let warn = said(Tone::Warn).expect("un refus");
    assert_eq!(warn.text.as_deref(), Some("! Punk chorus introuvable"));
    assert_eq!(warn.answer, Some((Tone::Warn, Target::Sound(0, 1))));
    let error = said(Tone::Error).expect("une erreur");
    assert_eq!(error.text.as_deref(), Some("✕ Chill verse non chargé · Punk chorus gardé"));
    assert_eq!(error.answer, Some((Tone::Error, Target::Sound(0, 1))));

    // fautifs, écrits à la main
    let hand = |text: &str, answer| Reply { what: "x".into(), acted: false, text: Some(text.into()), answer };
    assert_eq!(rule_target(&[hand("! SVT clair introuvable", None)]), ["x : un refus sans ton ni cible"]);
    assert_eq!(
        rule_target(&[hand("✕ SVT clair non chargé", Some((Tone::Error, Target::Line)))]),
        ["x : une erreur vise la ligne du bas"]
    );
    assert_eq!(
        rule_target(&[hand("SVT clair introuvable", Some((Tone::Warn, Target::Sound(0, 1))))]),
        ["x : un refus sans son signe sur la ligne"]
    );
}
