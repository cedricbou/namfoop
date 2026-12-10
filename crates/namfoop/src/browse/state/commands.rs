//! **L'oracle des commandes** (`docs/design/pilotage-au-pied.md` § 15, ADR 0014) : pour chaque
//! surface, chaque commande avec sa touche, son geste au pied et son chemin par les outils, tiré de
//! la déclaration (`bindings/`) et figé dans `commands.ref.txt`, avec ce que l'écran **répond** au
//! geste — le texte de la ligne, le ton et la cible (ADR 0015) —, mesuré en le jouant. Toute
//! évolution devient un diff qu'on relit, comme pour l'oracle du clavier.
//!
//! Régénérer la référence, après avoir lu le diff et l'avoir voulu :
//!
//! ```sh
//! NAMFOOP_UPDATE_COMMANDS=1 cargo test -p namfoop --bin namfoop commands
//! ```
//!
//! Les règles du § 15 sont des tests, chacun vérifié aussi sur une déclaration fautive écrite à la
//! main : une règle qui ne sait pas échouer ne protège de rien.

use super::bindings::foot::{command_in, foot_bindings, Foot, FootCommand, FootGesture as G, Kbd};
use super::bindings::{bindings, KeySpec, PEDAL};
use super::context::Context;
use super::keyboard::contexts::contexts;
use super::keyboard::{all_keys, fingerprint};
use super::tests::sample;
use super::tools::{is_game, Entry};
use super::{Action, State};
use crate::question::Choice;
use crate::tui::Key;

/// Là où la référence est rangée : à côté de celle du clavier.
const REF: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/browse/state/commands.ref.txt");

/// Les huit gestes d'un pédalier à quatre switchs, dans l'ordre de la barre.
pub(in crate::browse::state) const GESTURES: [G; 8] =
    [G::Tap(0), G::Hold(0), G::Tap(1), G::Hold(1), G::Tap(2), G::Hold(2), G::Tap(3), G::Hold(3)];

/// Toutes les entrées des outils, `browse` et scène confondus.
const ENTRIES: [Entry; 5] = [Entry::Space, Entry::TempoClick, Entry::Preset, Entry::Instrument, Entry::Set];

/// Le nom d'un geste, comme la barre des switchs l'écrit.
pub(in crate::browse::state) fn gesture_name(g: G) -> String {
    match g {
        G::Tap(i) => ["①", "②", "③", "④"][i].to_string(),
        G::Hold(i) => format!("{} tenu", i + 1),
    }
}

/// Le nom d'une touche, celui de l'oracle du clavier.
fn key_name(spec: KeySpec) -> String {
    let s = sample();
    let key = spec.resolve(s.song_keys, s.prompt_keys, s.play_key, s.tuner_key);
    all_keys().into_iter().find(|(_, k)| *k == key).map(|(n, _)| n).unwrap_or_else(|| format!("{key:?}"))
}

/// **Quand le geste part** (§ 3) : un appui bref sur un switch qui porte un maintien attend le
/// relâcher, sauf le tap tempo, daté de l'appui.
fn when(ctx: Context, g: G, c: FootCommand) -> &'static str {
    match g {
        G::Hold(_) => "au maintien",
        G::Tap(_) if c == FootCommand::TapTempo => "daté à l'appui",
        G::Tap(i) if foot_bindings(ctx).iter().any(|f| f.gesture == G::Hold(i)) => "au relâcher",
        G::Tap(_) => "à l'appui",
    }
}

/// Le chemin par les outils d'une touche du jeu, s'il y en a un. Les onglets de la Bibliothèque
/// (`Tab`, `←` `→`) sont les lignes de « espace ▸ » ; ailleurs, ces touches font autre chose.
fn by_tools(ctx: Context, spec: &KeySpec) -> Option<Entry> {
    let library = matches!(ctx, Context::Models | Context::Irs | Context::Blend);
    let tab = [Key::Tab, Key::BackTab, Key::Left, Key::Right].map(KeySpec::Fixed);
    if library && tab.contains(spec) {
        return Some(Entry::Space);
    }
    ENTRIES.into_iter().find(|e| e.keys().contains(spec))
}

/// Le chemin d'une touche sans geste : par les outils, ou au clavier seul.
fn path(ctx: Context, spec: &KeySpec) -> String {
    match by_tools(ctx, spec) {
        Some(e) => format!("outils › {}", e.label()),
        None => "clavier seul".into(),
    }
}

/// **Joue un geste au pied** sur `s` : l'appui, le maintien s'il y en a un, le relâcher. `witness`
/// vit le même temps sans le geste, pour que seul le geste fasse la différence. Rend vrai si une
/// action en sort.
pub(in crate::browse::state) fn play_gesture(s: &mut State, witness: &mut State, g: G) -> bool {
    use midi_io::Event;
    const MS: u64 = 1000;
    let (sw, held) = match g {
        G::Tap(i) => (i, false),
        G::Hold(i) => (i, true),
    };
    let cc = 105 + sw as u8;
    let mut acted = s.on_midi(Event::Control { cc, value: 127 }, 1_000 * MS, 0) != Action::None;
    if held {
        acted |= s.tick(1_650) != witness.tick(1_650);
    }
    let up = if held { 1_700 } else { 1_100 };
    acted |= s.on_midi(Event::Control { cc, value: 0 }, up * MS, 0) != Action::None;
    acted
}

/// **Ce que l'écran répond au geste** (ADR 0015), mesuré sur le dernier contexte de l'oracle du
/// clavier qui porte cette surface — le plus garni : un set joué plutôt qu'aucun set. Le texte de
/// la ligne, puis `[ton → cible]` quand la réponse en porte ; `rien` quand l'écran ne dit rien de
/// plus.
fn answer(ctx: Context, g: G) -> String {
    let case = contexts()
        .into_iter()
        .rfind(|c| (c.build)().context() == ctx)
        .unwrap_or_else(|| panic!("{ctx:?} : aucun contexte de l'oracle du clavier"));
    let (mut s, mut witness) = ((case.build)(), (case.build)());
    let had = s.message.clone();
    play_gesture(&mut s, &mut witness, g);
    if s.message == had {
        return "rien".into();
    }
    s.message.told().unwrap_or_else(|| "(message effacé)".into())
}

/// La table entière, telle qu'elle est figée dans `commands.ref.txt`.
fn table() -> String {
    let mut out = String::from(
        "# L'ORACLE DES COMMANDES de `browse` — chaque commande, sa touche, son geste au pied, son\n\
         # chemin par les outils, surface par surface (docs/design/pilotage-au-pied.md § 15).\n\
         #\n\
         # Engendré par `browse::state::commands`. Ne pas éditer à la main : lire le diff, le\n\
         # vouloir, puis NAMFOOP_UPDATE_COMMANDS=1 cargo test -p namfoop --bin namfoop commands\n\
         #\n\
         # « au pied » : geste, commande, quand elle part, la même chose au clavier, et ce que\n\
         # l'écran répond — « le texte de la ligne », [ton → cible] (ADR 0015), ou rien —, mesuré\n\
         # sur le dernier contexte de l'oracle du clavier qui porte la surface.\n\
         # « sans geste » (surfaces du jeu) : les touches sans geste direct, avec leur chemin par\n\
         # les outils ou « clavier seul ». Cette liste-là raccourcit, elle ne s'allonge pas.\n",
    );
    for ctx in Context::ALL {
        out.push_str(&format!("\n## {ctx:?}\n"));
        let feet = foot_bindings(*ctx);
        for f in feet {
            let kbd = match f.kbd {
                Kbd::Keys(ks) => ks.iter().map(|k| key_name(*k)).collect::<Vec<_>>().join(" "),
                Kbd::FootOnly(why) => format!("au pied seul : {why}"),
            };
            out.push_str(&format!(
                "  {:<8} {} · {} · clavier : {kbd} · répond : {}\n",
                gesture_name(f.gesture),
                f.command.words(),
                when(*ctx, f.gesture, f.command),
                answer(*ctx, f.gesture)
            ));
        }
        if !is_game(*ctx) {
            continue;
        }
        let at_foot: Vec<KeySpec> = feet
            .iter()
            .filter_map(|f| match f.kbd {
                Kbd::Keys(ks) => Some(ks),
                Kbd::FootOnly(_) => None,
            })
            .flatten()
            .copied()
            .collect();
        for b in bindings(*ctx).iter().filter(|b| !b.keys.is_empty()) {
            if b.keys.iter().any(|k| at_foot.contains(k)) {
                continue;
            }
            // une ligne de la table peut grouper des touches aux chemins différents (`S / P`)
            let paths: Vec<String> = b.keys.iter().map(|k| path(*ctx, k)).collect();
            let path = if paths.iter().all(|p| *p == paths[0]) {
                paths[0].clone()
            } else {
                b.keys
                    .iter()
                    .zip(&paths)
                    .map(|(k, p)| format!("{} {p}", key_name(*k)))
                    .collect::<Vec<_>>()
                    .join(", ")
            };
            out.push_str(&format!("  {:<8} {} · sans geste · {path}\n", b.label, b.what));
        }
    }
    out
}

/// **Le test** : la table tirée de la déclaration doit être celle de la référence.
#[test]
fn the_commands_are_exactly_what_the_reference_says() {
    let now = table();
    if std::env::var_os("NAMFOOP_UPDATE_COMMANDS").is_some() {
        std::fs::write(REF, &now).expect("écriture de la référence");
        return;
    }
    let want = std::fs::read_to_string(REF).unwrap_or_default();
    if want == now {
        return;
    }
    // un diff par (surface, commande), jamais par ligne : une commande ajoutée décale le reste
    let rows = |t: &str| -> std::collections::BTreeSet<String> {
        let mut ctx = String::new();
        let mut out = std::collections::BTreeSet::new();
        for l in t.lines() {
            if let Some(c) = l.strip_prefix("## ") {
                ctx = c.to_string();
            } else if let Some(r) = l.strip_prefix("  ") {
                out.insert(format!("[{ctx}] {r}"));
            }
        }
        out
    };
    let (a, b) = (rows(&want), rows(&now));
    let gone: Vec<&String> = a.difference(&b).collect();
    let new: Vec<&String> = b.difference(&a).collect();
    panic!(
        "les commandes ne sont plus celles de {REF} :\n  avant :\n    {}\n  après :\n    {}\n\n\
         Si c'est voulu : NAMFOOP_UPDATE_COMMANDS=1 cargo test -p namfoop --bin namfoop commands",
        gone.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n    "),
        new.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("\n    "),
    );
}

// ---------------------------------------------------------------------------- les règles du § 15

type Table = fn(Context) -> &'static [Foot];

/// **Règle 1** : toute commande au pied a une touche **déclarée** sur sa surface, ou se dit « au
/// pied seul » avec sa raison. Les touches de la pédale (`*`, `k`, `u`, `j`…) sont possédées
/// partout hors saisie (ADR 0009) : elles comptent comme déclarées.
fn rule_keys(table: Table) -> Vec<String> {
    let pedal: Vec<KeySpec> = PEDAL.iter().flat_map(|b| b.keys.iter().copied()).collect();
    let mut bad = Vec::new();
    for ctx in Context::ALL {
        let declared: Vec<KeySpec> = bindings(*ctx).iter().flat_map(|b| b.keys.iter().copied()).collect();
        for f in table(*ctx) {
            match f.kbd {
                Kbd::FootOnly(why) if why.trim().is_empty() => {
                    bad.push(format!("{ctx:?} {:?} : au pied seul, sans raison", f.gesture))
                }
                Kbd::FootOnly(_) => {}
                Kbd::Keys([]) => bad.push(format!("{ctx:?} {:?} : aucune touche", f.gesture)),
                Kbd::Keys(ks) => {
                    for k in ks {
                        if !declared.contains(k) && !pedal.contains(k) {
                            bad.push(format!(
                                "{ctx:?} {:?} : {} n'est pas déclarée ici",
                                f.gesture,
                                key_name(*k)
                            ));
                        }
                    }
                }
            }
        }
    }
    bad
}

/// **Règle 3** : 3 tenu, ④ et 4 tenu font la même chose dans tous les espaces au jeu, et ③ n'y
/// joue jamais autre chose que le son 3 ; dans une liste des outils, ③ choisit et ④ sort ; dans
/// une Question, ④ est la réponse sûre.
fn rule_same_everywhere(table: Table) -> Vec<String> {
    let cmd = |ctx: Context, g: G| table(ctx).iter().find(|f| f.gesture == g).map(|f| f.command);
    let mut bad = Vec::new();
    let game: Vec<Context> = Context::ALL.iter().copied().filter(|c| is_game(*c)).collect();
    for g in [G::Hold(2), G::Tap(3), G::Hold(3)] {
        let first = cmd(game[0], g);
        for ctx in &game {
            if cmd(*ctx, g) != first {
                bad.push(format!(
                    "{ctx:?} : {} fait {:?}, ailleurs {first:?}",
                    gesture_name(g),
                    cmd(*ctx, g)
                ));
            }
        }
    }
    for ctx in &game {
        if !matches!(cmd(*ctx, G::Tap(2)), None | Some(FootCommand::PlaySound(2))) {
            bad.push(format!("{ctx:?} : ③ fait {:?}", cmd(*ctx, G::Tap(2))));
        }
    }
    if cmd(Context::ToolsList, G::Tap(2)) != Some(FootCommand::ListChoose) {
        bad.push("dans une liste des outils, ③ ne choisit pas".into());
    }
    if cmd(Context::ToolsList, G::Tap(3)) != Some(FootCommand::ListBack) {
        bad.push("dans une liste des outils, ④ ne sort pas".into());
    }
    for ctx in Context::ALL {
        let answers = table(*ctx).iter().any(|f| matches!(f.command, FootCommand::Answer(_)));
        if answers && cmd(*ctx, G::Tap(3)) != Some(FootCommand::Answer(Choice::Safe)) {
            bad.push(format!("{ctx:?} : ④ n'est pas la réponse sûre"));
        }
    }
    bad
}

/// **Règle 4** : 4 tenu n'est lié qu'à « outils » depuis le jeu, à « page suivante » dans la couche
/// d'outils, et à « retour au jeu » partout ailleurs.
fn rule_hold_four(table: Table) -> Vec<String> {
    let mut bad = Vec::new();
    for ctx in Context::ALL {
        let c = table(*ctx).iter().find(|f| f.gesture == G::Hold(3)).map(|f| f.command);
        let ok = match ctx {
            Context::Tools => c == Some(FootCommand::ToolsCycle),
            x if is_game(*x) => c == Some(FootCommand::OpenTools),
            _ => c == Some(FootCommand::ReturnToGame),
        };
        if !ok {
            bad.push(format!("{ctx:?} : 4 tenu donne {c:?}"));
        }
    }
    bad
}

#[test]
fn regle_1_toute_commande_au_pied_a_sa_touche_ou_sa_raison() {
    assert_eq!(rule_keys(foot_bindings), Vec::<String>::new());
    fn faulty(ctx: Context) -> &'static [Foot] {
        const BAD: &[Foot] = &[Foot {
            gesture: G::Tap(0),
            command: FootCommand::LinePrev,
            kbd: Kbd::Keys(&[KeySpec::Fixed(Key::Char('é'))]),
            what: "",
        }];
        if ctx == Context::Models {
            BAD
        } else {
            foot_bindings(ctx)
        }
    }
    assert_eq!(rule_keys(faulty).len(), 1, "une touche que la surface ne déclare pas");
}

#[test]
fn regle_3_les_memes_gestes_font_la_meme_chose() {
    assert_eq!(rule_same_everywhere(foot_bindings), Vec::<String>::new());
    fn faulty(ctx: Context) -> &'static [Foot] {
        const BAD: &[Foot] = &[
            Foot { gesture: G::Tap(3), command: FootCommand::ExitTools, kbd: Kbd::FootOnly("x"), what: "" },
            Foot { gesture: G::Hold(3), command: FootCommand::OpenTools, kbd: Kbd::FootOnly("x"), what: "" },
        ];
        if ctx == Context::Irs {
            BAD
        } else {
            foot_bindings(ctx)
        }
    }
    assert!(!rule_same_everywhere(faulty).is_empty(), "④ qui change dans un seul espace");
}

#[test]
fn regle_4_quatre_tenu_ramene_toujours_quelque_part() {
    assert_eq!(rule_hold_four(foot_bindings), Vec::<String>::new());
    fn faulty(ctx: Context) -> &'static [Foot] {
        const BAD: &[Foot] =
            &[Foot { gesture: G::Hold(3), command: FootCommand::Tuner, kbd: Kbd::FootOnly("x"), what: "" }];
        if ctx == Context::Bank {
            BAD
        } else {
            foot_bindings(ctx)
        }
    }
    assert_eq!(rule_hold_four(faulty).len(), 1, "4 tenu qui ouvre l'accordeur depuis une fenêtre");
}

/// **Règle 5, la jointure** : un geste que la surface ne déclare pas ne change rien — ni action,
/// ni le moindre champ d'état (un message qui explique le refus est permis). Mesuré sur chaque
/// contexte de l'oracle du clavier, chacun reconstruit à neuf pour chaque geste.
fn rule_joint(table: Table) -> Vec<String> {
    // déclaré : dans la table de la surface, ou, à l'accordeur, un son du jeu dessous
    let declared = |here: Context, under: Context, g: G| {
        table(here).iter().any(|f| f.gesture == g)
            || (here == Context::Tuner && command_in(here, under, g).is_some())
    };
    let mut bad = Vec::new();
    for ctx in contexts() {
        let probe = (ctx.build)();
        let (here, under) = (probe.context(), probe.game_context());
        for g in GESTURES {
            if declared(here, under, g) {
                continue;
            }
            // tenir un switch qui ne porte pas de maintien, c'est le frapper : sa frappe part à
            // l'appui, et c'est elle qu'on a déclarée
            if let G::Hold(i) = g {
                if declared(here, under, G::Tap(i)) {
                    continue;
                }
            }
            // le témoin vit le même temps, sans le geste : seul le geste fait la différence
            let mut s = (ctx.build)();
            let mut witness = (ctx.build)();
            let acted = play_gesture(&mut s, &mut witness, g);
            let diff: Vec<String> = fingerprint(&s)
                .into_iter()
                .zip(fingerprint(&witness))
                .filter(|(a, b)| a != b)
                .map(|(a, b)| format!("{}: {} → {}", a.0, b.1, a.1))
                .collect();
            if acted || !diff.is_empty() {
                bad.push(format!(
                    "{} : {} agit sans être déclaré {}",
                    ctx.name,
                    gesture_name(g),
                    diff.join(" ; ")
                ));
            }
        }
    }
    bad
}

#[test]
fn regle_5_un_geste_non_declare_ne_fait_rien() {
    let bad = rule_joint(foot_bindings);
    assert!(bad.is_empty(), "{}", bad.join("\n"));
    // une déclaration qui oublie ② dans l'espace Set : la mesure voit qu'il joue quand même
    fn faulty(ctx: Context) -> &'static [Foot] {
        const BAD: &[Foot] = &[Foot {
            gesture: G::Hold(3),
            command: FootCommand::OpenTools,
            kbd: Kbd::FootOnly("x"),
            what: "",
        }];
        if ctx == Context::Set {
            BAD
        } else {
            foot_bindings(ctx)
        }
    }
    assert!(rule_joint(faulty).iter().any(|b| b.contains("②")), "{:?}", rule_joint(faulty));
}
