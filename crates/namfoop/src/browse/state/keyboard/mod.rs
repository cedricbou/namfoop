//! **L'oracle du clavier** : pour chaque **(contexte × touche)**, ce qui se passe *réellement*.
//!
//! Pourquoi ce fichier existe. Trois bugs de clavier ont été diagnostiqués par
//! lecture de code et corrigés à la main, parce qu'aucun test ne disait **qui consomme une touche
//! et ce qu'elle change**. `on_key` est une cascade de 14 couches sur 9 fichiers : la lire ne suffit
//! pas à savoir ce qu'elle fait. Cet oracle le **mesure**, et fige le résultat dans
//! `keyboard.ref.txt` : toute évolution du clavier devient un **diff lisible** au lieu d'une
//! surprise.
//!
//! Régénérer la référence, après avoir lu le diff et l'avoir voulu :
//!
//! ```sh
//! NAMFOOP_UPDATE_KEYBOARD=1 cargo test -p namfoop --bin namfoop keyboard
//! ```
//!
//! **Les deux pièges** de ce genre de test, payés cher ailleurs
//! (voir « Pièges » dans `crates/namfoop/CLAUDE.md`) :
//! - chaque touche part d'un **état neuf** : sinon la deuxième hérite de la première et la table
//!   ne mesure plus une touche mais une séquence ;
//! - on ne regarde **jamais l'écran** : ratatui n'écrit que les cellules modifiées. L'empreinte
//!   des champs d'état est la source de vérité.

use super::{Action, State};
use crate::tui::Key;

pub(in crate::browse::state) mod contexts;
/// Le clavier et l'écran sans aucun modèle ni aucune IR.
mod no_sound;
/// Chaque écran rendu en texte, pour les maquettes (`scripts/ecrans.sh`).
mod screens;
/// Les règles de ce que l'écran répond, mesurées sur la scène.
mod signals;
use super::tests::sample;
use contexts::{contexts, Ctx};

/// Là où la référence est rangée : à côté du code qu'elle décrit.
const REF: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/src/browse/state/keyboard.ref.txt");
/// **Toutes les touches que `browse` peut recevoir** : les 14 nommées de `tui::Key`, puis les 38
/// caractères liés quelque part dans `browse`. La liste des caractères est écrite à la main : un
/// caractère qu'on lierait sans l'ajouter ici échapperait à l'oracle, donc l'ajouter fait partie
/// du geste « je lie une touche ».
pub(in crate::browse::state) fn all_keys() -> Vec<(String, Key)> {
    let mut v: Vec<(String, Key)> = [
        ("↑", Key::Up),
        ("↓", Key::Down),
        ("←", Key::Left),
        ("→", Key::Right),
        ("Maj+←", Key::ShiftLeft),
        ("Maj+→", Key::ShiftRight),
        ("PgUp", Key::PageUp),
        ("PgDn", Key::PageDown),
        ("Entrée", Key::Enter),
        ("Tab", Key::Tab),
        ("Maj+Tab", Key::BackTab),
        ("Échap", Key::Esc),
        ("Retour", Key::Backspace),
        // Fin / Début : les sections du prompteur, réglables comme les touches de morceau
        ("Fin", Key::End),
        ("Début", Key::Home),
    ]
    .iter()
    .map(|(n, k)| (n.to_string(), *k))
    .collect();
    // Les caractères sont **dérivés de la table** : l'union de ce que déclare chaque contexte,
    // touches réglables résolues. Écrite à la main, cette liste serait une copie de plus, et un
    // caractère lié sans y être ajouté échapperait à l'oracle — c'est ce que la jointure « agit
    // ⇒ déclaré » refuse, mais seulement sur ce que l'oracle mesure.
    let st = sample();
    let mut chars: Vec<char> = Context::ALL
        .iter()
        .flat_map(|c| bindings(*c).iter().flat_map(|b| b.keys.iter()))
        .filter_map(|spec| match spec.resolve(st.song_keys, st.prompt_keys, st.play_key, st.tuner_key) {
            Key::Char(c) => Some(c),
            _ => None,
        })
        // `é` n'est lié nulle part : il est là comme **témoin**, pour qu'une lettre inconnue montre
        // ce que fait le clavier d'une touche qui ne veut rien dire.
        .chain(['é'])
        .collect();
    chars.sort_unstable();
    chars.dedup();
    // l'espace est un caractère comme un autre pour le clavier, mais `' '` ne se lit pas dans
    // une table : il porte son nom
    v.extend(
        chars
            .into_iter()
            .map(|c| (if c == ' ' { "Espace".to_string() } else { format!("'{c}'") }, Key::Char(c))),
    );
    v
}

/// L'**empreinte** d'un état : tout ce qu'une touche peut changer et qui se voit. On n'y met que du
/// `Debug` : c'est stable, et ça évite d'écrire un comparateur par champ.
pub(in crate::browse::state) fn fingerprint(s: &State) -> Vec<(&'static str, String)> {
    vec![
        ("espace", format!("{:?}", s.space)),
        ("onglet", format!("{:?}", s.tab)),
        ("curseur", s.cursor().to_string()),
        ("filtre", format!("{:?}/{}", s.filtering, s.filter)),
        ("nom", format!("{:?}", s.naming)),
        ("éditeur", s.editor.is_some().to_string()),
        ("banque", s.bank.is_some().to_string()),
        ("sélecteur", s.picker.is_some().to_string()),
        ("send", s.send.is_some().to_string()),
        ("pose", s.place.is_some().to_string()),
        ("catalogue", s.fx.catalog.is_some().to_string()),
        ("fenêtre L", s.set_picker.is_some().to_string()),
        ("quitter?", s.confirm_quit.to_string()),
        ("réponse", s.question_cursor.map(|i| i.to_string()).unwrap_or_default()),
        ("bascule?", s.confirm_switch.to_string()),
        // la question se ferme sans phrase : sans elle, ses réponses paraîtraient inertes
        ("revenir?", s.ask_revert.to_string()),
        ("aide", s.help.to_string()),
        // les surfaces au-dessus du jeu : sans elles, le retour au jeu paraîtrait inerte
        ("outils", s.tools.is_some().to_string()),
        ("accordeur", s.tuner.is_some().to_string()),
        ("modèle", format!("{:?}", s.model)),
        ("ir", format!("{:?}", s.ir)),
        ("réf", format!("{:?}/{:?}", s.reference, s.ref_model)),
        ("écoute réf", s.listen_ref.to_string()),
        ("bypass", s.bypass.to_string()),
        ("toml", s.show_toml.to_string()),
        ("bandes", format!("{:?}", s.bands)),
        ("vumètres", s.show_meters.to_string()),
        // « sans effets » et l'écoute isolée ne se disent plus : sans eux, `r` et `o` paraîtraient
        // inertes, alors que le bandeau et le titre du sélecteur changent
        ("sans effets", s.fx.bypass_all.to_string()),
        ("bloc seul", s.picker.as_ref().is_some_and(|p| p.iso).to_string()),
        ("écoute de l'actuel", s.picker.as_ref().is_some_and(|p| p.ab).to_string()),
        ("curseur chaîne", format!("{:?}", s.fx.cursor)),
        ("focus chaîne", format!("{:?}", s.fx.focus)),
        ("chaîne", format!("{:?}", s.fx.chain)),
        ("mélange", format!("{:?}", s.blend)),
        ("preset", format!("{:?}", s.preset)),
        ("set", format!("{:?}", s.set.as_ref().map(|x| (x.at, x.cursor, x.expanded.clone())))),
        // **la battue et la position dans le texte** : sans elles, `Espace` et `Fin` / `Début`
        // paraîtraient ne faire que parler, alors qu'elles déplacent ce qu'on lit et ce qu'on bat
        ("battue", format!("{:?}", s.set.as_ref().map(|x| (x.beat, x.prompt_section, x.prompt_line)))),
        // la set list elle-même : sans elle, `a`, `r`, `X`, `x`, `{ }`, `, .` paraîtraient inertes
        ("set list", format!("{:?}", s.set.as_ref().map(|x| x.spec.songs.clone()))),
        // l'édition : ce qu'on vise, le texte en train d'être tapé (sinon une lettre tapée dans un
        // titre serait mesurée « inerte »), la place dans la liste des presets, la confirmation
        (
            "édition",
            format!(
                "{:?}",
                s.set_edit.as_ref().map(|e| (
                    e.aim,
                    e.typing.as_ref().map(|t| (t.field, t.text.clone(), t.fresh)),
                    e.picking.as_ref().map(|p| (p.at, p.cursor, p.is_new)),
                    e.confirm_remove,
                ))
            ),
        ),
        ("tempo entendu", format!("{:.1}", s.heard_tempo_bpm())),
        ("clic", s.metronome.to_string()),
    ]
}

/// Joue **une** touche sur un contexte neuf, et rend ce qu'il faut en dire : l'action, ce que
/// l'écran répond — le texte de la ligne, puis `[ton → cible]` quand la réponse en porte
/// (ADR 0015) —, et les champs qui ont changé. `None` quand rien n'a bougé du tout — la touche est
/// **inerte** dans ce contexte, ce que la table résume en une ligne plutôt que d'en lister des
/// dizaines. Un éclat seul est une réponse : la touche n'est pas inerte.
fn probe(ctx: &Ctx, key: Key) -> Option<String> {
    let mut s = (ctx.build)();
    assert!((ctx.check)(&s), "contexte « {} » pas dans l'état attendu", ctx.name);
    let before = fingerprint(&s);
    let had = s.message.clone();
    let action = s.on_key(key);
    let after = fingerprint(&s);
    let mut bits = Vec::new();
    if action != Action::None {
        bits.push(format!("→ {}", short_action(&action)));
    }
    if s.message != had {
        bits.push(s.message.told().unwrap_or_else(|| "(message effacé)".into()));
    }
    for ((name, a), (_, b)) in before.iter().zip(after.iter()) {
        if a != b {
            bits.push(format!("{name}: {} → {}", cut(a), cut(b)));
        }
    }
    (!bits.is_empty()).then(|| bits.join("   "))
}

/// **La touche fait-elle autre chose que répondre ?** Un message ou un éclat seul est un
/// **refus** : une touche possédée qui ne change rien répond (ADR 0015), et la table n'a pas à
/// déclarer un refus. Une **action** ou un **champ d'état changé**, en revanche, c'est un geste : il doit être
/// annoncé, sinon on agit sur un écran qu'on ne regarde pas.
fn acts(ctx: &Ctx, key: Key) -> bool {
    let mut s = (ctx.build)();
    let before = fingerprint(&s);
    let action = s.on_key(key);
    action != Action::None || fingerprint(&s) != before
}

/// Le nom de l'action, sans son contenu : la table dit **qu'une** chaîne est demandée, pas laquelle
/// (le contenu est déjà couvert par les tests de chaque fonctionnalité).
fn short_action(a: &Action) -> &'static str {
    match a {
        Action::None => "None",
        Action::Play { .. } => "Play",
        Action::SaveBlend(_) => "SaveBlend",
        Action::SavePreset(_) => "SavePreset",
        Action::SaveAllThenQuit => "SaveAllThenQuit",
        Action::SaveMeta(_) => "SaveMeta",
        Action::MeasureGrain { .. } => "MeasureGrain",
        Action::ListSets => "ListSets",
        Action::OpenSet(_) => "OpenSet",
        Action::SetChanged => "SetChanged",
        Action::SaveSet(_) => "SaveSet",
        Action::EditPrompt(_) => "EditPrompt",
        Action::Relaunch(_) => "Relaunch",
        Action::Quit => "Quit",
    }
}

/// Une valeur longue (la chaîne en blocs, surtout) se résume : la table doit rester lisible.
fn cut(s: &str) -> String {
    if s.chars().count() <= 60 {
        return s.to_string();
    }
    let head: String = s.chars().take(57).collect();
    format!("{head}…")
}

/// La table entière, telle qu'elle est figée dans `keyboard.ref.txt`.
fn table() -> String {
    let keys = all_keys();
    let mut out = String::from(
        "# L'ORACLE DU CLAVIER de `browse` — ce que chaque touche fait VRAIMENT, par contexte.\n\
         #\n\
         # Engendré par `browse::state::keyboard`. Ne pas éditer à la main : lire le diff, le\n\
         # vouloir, puis NAMFOOP_UPDATE_KEYBOARD=1 cargo test -p namfoop --bin namfoop keyboard\n\
         #\n\
         # « inertes » = les touches qui ne changent RIEN dans ce contexte : ni action, ni message,\n\
         # ni le moindre champ d'état. Une touche annoncée par la barre du bas qui apparaît là est\n\
         # un mensonge : la jointure avec la table la refuse.\n\
         #\n\
         # Ce que l'écran répond : « le texte de la ligne », puis [ton → cible] quand la réponse\n\
         # en porte (ADR 0015). [ton → cible] seul : un éclat sur la cible, sans texte.\n",
    );
    for ctx in contexts() {
        out.push_str(&format!("\n## {}\n", ctx.name));
        let mut idle = Vec::new();
        for (name, key) in &keys {
            match probe(&ctx, *key) {
                Some(what) => out.push_str(&format!("  {name:<8} {what}\n")),
                None => idle.push(name.as_str()),
            }
        }
        out.push_str(&format!("  inertes : {}\n", idle.join(" ")));
    }
    out
}

/// **Le test** : la table mesurée doit être celle de la référence.
#[test]
fn the_keyboard_does_exactly_what_the_reference_says() {
    let now = table();
    if std::env::var_os("NAMFOOP_UPDATE_KEYBOARD").is_some() {
        std::fs::write(REF, &now).expect("écriture de la référence");
        return;
    }
    let want = std::fs::read_to_string(REF).unwrap_or_default();
    if want == now {
        return;
    }
    // Un diff **par (contexte, touche)**, jamais par ligne : une touche ajoutée décale tout le
    // reste, et un diff de lignes noie alors les quatre vrais changements dans trois cents faux.
    let (a, b) = (parse(&want), parse(&now));
    let mut diff = Vec::new();
    for (ctx, keys) in &a {
        match b.get(ctx) {
            None => diff.push(format!("  contexte DISPARU : {ctx}")),
            Some(other) => {
                for (k, was) in keys {
                    let now = other.get(k).map(String::as_str).unwrap_or("(touche absente)");
                    if now != was {
                        diff.push(format!("  [{ctx}] {k}\n      avant : {was}\n      après : {now}"));
                    }
                }
            }
        }
    }
    for ctx in b.keys() {
        if !a.contains_key(ctx) {
            diff.push(format!("  contexte NOUVEAU : {ctx}"));
        }
    }
    assert!(!diff.is_empty(), "les tables diffèrent mais aucun (contexte, touche) ne change");
    panic!(
        "le clavier ne fait plus ce que dit {REF} — {} changement(s) :\n{}\n\n\
         Si c'est voulu : NAMFOOP_UPDATE_KEYBOARD=1 cargo test -p namfoop --bin namfoop keyboard",
        diff.len(),
        diff.join("\n")
    );
}

/// Relire une table en `contexte -> touche -> ce qu'elle fait`, pour comparer **ce qui compte** et
/// non des numéros de ligne. Les touches inertes y entrent explicitement : « cette touche ne fait
/// rien ici » est une information, et c'est même celle qu'on vient chercher le plus souvent.
fn parse(table: &str) -> std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>> {
    let mut out: std::collections::BTreeMap<String, std::collections::BTreeMap<String, String>> =
        Default::default();
    let mut ctx = String::new();
    for l in table.lines() {
        if let Some(name) = l.strip_prefix("## ") {
            ctx = name.to_string();
            out.entry(ctx.clone()).or_default();
        } else if let Some(idle) = l.strip_prefix("  inertes : ") {
            let e = out.entry(ctx.clone()).or_default();
            for k in idle.split_whitespace() {
                e.insert(k.to_string(), "(inerte)".into());
            }
        } else if let Some(row) = l.strip_prefix("  ") {
            if let Some((k, what)) = row.split_once(char::is_whitespace) {
                out.entry(ctx.clone()).or_default().insert(k.to_string(), what.trim().to_string());
            }
        }
    }
    out
}

// ====================================================================================== JOINTURE
// Ce qui suit lie la **table** (`bindings/`, ce qu'on annonce) à l'**oracle** (ci-dessus, ce qui
// agit vraiment). C'est cette jointure qui rend la divergence impossible plutôt qu'improbable : une touche
// annoncée sans rien derrière, ou un contexte qui déclare une touche qu'il ne consomme pas, fait
// échouer le test.

use super::bindings::{bindings, KeySpec};
use super::context::Context;

/// Un contexte de l'oracle, mais désigné par son `Context` : la jointure a besoin des deux bouts.
fn context_cases() -> Vec<(Context, Ctx)> {
    let mut v = Vec::new();
    for ctx in contexts() {
        let s = (ctx.build)();
        v.push((s.context(), ctx));
    }
    v
}

/// **Tous les contextes sont mesurés.** En oublier un, c'est ne pas le vérifier — ni par la table,
/// ni par les deux jointures. Le `match` de `bindings` étant exhaustif, un `Context` sans cas
/// d'oracle est déclaré, annoncé à l'écran, et mesuré par rien.
#[test]
fn every_context_is_measured_by_the_oracle() {
    let mesures: Vec<Context> = context_cases().into_iter().map(|(c, _)| c).collect();
    let manquants: Vec<&Context> = Context::ALL.iter().filter(|c| !mesures.contains(c)).collect();
    assert!(
        manquants.is_empty(),
        "contextes déclarés mais hors de l'oracle : {manquants:?}\n         (en ajouter un cas dans `contexts()`, atteint **en jouant des touches**)"
    );
}

/// **`State::context()` dit bien où l'on est.** Sans ça, toute la jointure parlerait d'un autre
/// contexte que celui qu'on mesure — et personne ne le verrait.
#[test]
fn every_measured_context_is_named_correctly() {
    let want = [
        ("bibliothèque · onglet Modèles", Context::Models),
        ("bibliothèque · onglet IR", Context::Irs),
        ("bibliothèque · onglet Mélange", Context::Blend),
        ("bibliothèque · saisie du filtre", Context::Filtering),
        ("chaîne · vide", Context::Chain),
        ("chaîne · trois blocs", Context::Chain),
        ("chaîne · un set actif (les espaces sont indépendants)", Context::Chain),
        ("chaîne · réglages d'un effet", Context::Params),
        ("chaîne · catalogue de blocs", Context::Catalog),
        ("bibliothèque · fenêtre « mettre dans la chaîne »", Context::Send),
        ("chaîne · mode pose", Context::Place),
        ("set · aucun set actif", Context::Set),
        ("set · un set joué", Context::Set),
        ("set · en édition (e)", Context::SetEdit),
        ("set · édition · saisie (r)", Context::SetEditTyping),
        ("set · édition · liste des presets (Entrée)", Context::SetEditPicking),
        ("set · édition · retirer un morceau (X)", Context::SetEditRemove),
        ("set · fenêtre L (choisir le set)", Context::SetPicker),
        ("banque de presets (P)", Context::Bank),
        ("chaîne · sélecteur sur place (Entrée sur un nam)", Context::Picker),
        ("éditeur d'un modèle (e)", Context::Editor),
        ("confirmation « non enregistré » (bascule de preset)", Context::ConfirmSwitch),
        ("saisie du nom (S)", Context::Naming),
        ("confirmation « quitter » (q)", Context::ConfirmQuit),
        ("aide (h)", Context::Help),
        ("scène verrouillée (run --set)", Context::Stage),
        ("scène · fenêtre « quitter la scène » (q)", Context::StageQuit),
        ("confirmation « quitter » · chaîne vide, le banc joue (q)", Context::ConfirmQuitEmpty),
        ("éditeur d'un modèle · saisie d'un champ (Entrée sur Marque)", Context::EditorTyping),
        ("chaîne · sélecteur sur place · saisie du filtre (/)", Context::PickerFiltering),
        ("chaîne · sortie d'un parallèle (◇)", Context::ChainMerge),
        ("outils · 4 tenu au pied", Context::Tools),
        ("outils · liste « espace ▸ » (4 tenu puis ①)", Context::ToolsList),
        ("outils · « tempo · clic » (4 tenu puis ②)", Context::ToolsTempo),
        ("accordeur · dans le Set (u)", Context::Tuner),
        ("outils · « preset ▸ » (4 tenu puis ③)", Context::ToolsPreset),
        ("question « revenir au preset enregistré » (d)", Context::AskRevert),
    ];
    for (ctx, case) in context_cases() {
        let expected = want
            .iter()
            .find(|(name, _)| *name == case.name)
            .unwrap_or_else(|| panic!("contexte « {} » absent de la liste de ce test", case.name))
            .1;
        assert_eq!(ctx, expected, "contexte « {} »", case.name);
    }
}

/// **Une question, c'est exactement ce que l'écran pose.** Un contexte de `Context::QUESTIONS`
/// dessine une Question, et un écran qui en pose une est dans cette liste : sans quoi une question
/// ajoutée perdrait les réponses que la liste lui donne, au clavier comme au pied.
#[test]
fn a_question_is_exactly_what_asks() {
    for (ctx, case) in context_cases() {
        let asks = (case.build)().asked().is_some();
        assert_eq!(ctx.is_question(), asks, "contexte « {} » ({ctx:?})", case.name);
    }
    for q in Context::QUESTIONS {
        assert!(context_cases().iter().any(|(c, _)| c == q), "{q:?} : aucun cas de l'oracle ne le pose");
    }
}

/// **Tout ce qui est déclaré est possédé.** C'est LA jointure : une touche annoncée que personne
/// ne consomme — un `PgDn/PgUp son` affiché sans rien derrière — fait échouer ce test.
///
/// Le prédicat n'est pas « ça change quelque chose » mais « un étage l'a prise », et c'est ce que
/// `State::unhandled` mesure. La différence compte : `↑` en haut d'une liste ne change
/// rien, mais la liste la **possède** bel et bien — la refuser ici obligerait chaque contexte à
/// démarrer dans une position choisie, ce qui ne mesurerait plus le clavier mais le curseur.
#[test]
fn everything_declared_is_actually_owned() {
    let mut orphans = Vec::new();
    for (ctx, case) in context_cases() {
        for b in bindings(ctx) {
            for spec in b.keys {
                let mut s = (case.build)();
                let key = spec.resolve(s.song_keys, s.prompt_keys, s.play_key, s.tuner_key);
                s.unhandled = None;
                s.on_key(key);
                if s.unhandled.is_some() {
                    orphans.push(format!("  [{}] {:?} (annoncée « {} »)", case.name, key, b.label));
                }
            }
        }
    }
    assert!(orphans.is_empty(), "touches ANNONCÉES que personne ne possède :\n{}", orphans.join("\n"));
}

/// **Tout ce qui agit est déclaré** : l'autre moitié de la jointure. Une touche qui change l'état
/// ou qui parle sans que la barre du bas ni l'aide `h` ne la nomment, c'est agir sur un écran qu'on
/// ne regarde pas — trois des cinq divergences d'origine étaient de cette forme (`k` actif dans la
/// Bibliothèque sans y être dit, `?` jamais annoncé, `3` traité et annoncé nulle part).
///
/// Le prédicat est celui de la table : `probe` rend `Some` quand la touche fait **quelque chose**.
/// La liste d'exceptions **est** le contrat : une ligne par décision relue. Un refus volontaire y
/// entre explicitement ; une fuite n'y entre pas.
#[test]
fn everything_that_acts_is_declared() {
    // **L'étage pédale**, pour les écrans qui ne sont **pas** des espaces : les fenêtres (une
    // touche de pédale les referme puis agit), le panneau des réglages, l'édition d'un set, la
    // scène. Les six contextes d'espace, eux, déclarent les étages **par construction**
    // (`bindings::space`), et `every_space_declares_the_tiers` le vérifie : ils ne sont donc pas
    // exemptés ici, et une touche de pédale qui agirait dans un espace sans y être déclarée
    // ferait échouer ce test.
    const PEDAL: &[Key] = &[
        Key::Char('1'),
        Key::Char('2'),
        Key::Char('3'),
        Key::Char('q'),
        Key::Char('Q'),
        Key::Char('h'),
        Key::Char('?'),
        Key::Char('*'),
        Key::Char('k'),
        // l'accordeur (`[tuner] key`, `u` par défaut) : la touche réglable de l'étage
        Key::Char('u'),
        // le retour au jeu (ADR 0014) : il referme toute fenêtre avec sa réponse sûre
        Key::Char('j'),
    ];
    // **Les contextes qui répondent à TOUTE touche par construction**, chacun pour une raison que
    // sa table déclare en une ligne plutôt qu'en cinquante.
    let answers_everything = |ctx: Context| match ctx {
        // une saisie de texte prend toutes les lettres : c'est la règle « les lettres vont au
        // filtre / au nom », sans quoi une lettre commune serait volée au texte
        Context::Filtering
        | Context::Naming
        | Context::PickerFiltering
        | Context::SetEditTyping
        | Context::EditorTyping => true,
        // l'aide se referme sur n'importe quelle touche ; une question garde l'état sur
        // n'importe quelle touche (« rester »). Les deux sont des murs, et le disent.
        Context::Help => true,
        c => c.is_question(),
    };
    // un espace déclare ses étages : il n'a pas droit à l'exemption
    let a_space = |ctx: Context| {
        matches!(
            ctx,
            Context::Models
                | Context::Irs
                | Context::Blend
                | Context::Chain
                | Context::ChainMerge
                | Context::Set
        )
    };
    let mut leaks = Vec::new();
    for (ctx, case) in context_cases() {
        if answers_everything(ctx) {
            continue;
        }
        let s = (case.build)();
        let declared: Vec<Key> = bindings(ctx)
            .iter()
            .flat_map(|b| {
                b.keys.iter().map(|spec| spec.resolve(s.song_keys, s.prompt_keys, s.play_key, s.tuner_key))
            })
            .collect();
        for (name, key) in all_keys() {
            if declared.contains(&key) || (PEDAL.contains(&key) && !a_space(ctx)) {
                continue;
            }
            if acts(&case, key) {
                let what = probe(&case, key).unwrap_or_default();
                leaks.push(format!("  [{ctx:?}] {name:<8} {what}"));
            }
        }
    }
    assert!(leaks.is_empty(), "touches qui AGISSENT sans être déclarées :\n{}", leaks.join("\n"));
}

/// **Aucune touche déclarée deux fois** dans le même contexte : sinon l'aide la montre deux fois,
/// et surtout on ne sait plus laquelle des deux explications est la bonne.
#[test]
fn no_key_is_declared_twice_in_a_context() {
    for ctx in Context::ALL {
        let mut seen: Vec<KeySpec> = Vec::new();
        for b in bindings(*ctx) {
            for spec in b.keys {
                assert!(!seen.contains(spec), "{ctx:?} déclare {spec:?} deux fois");
                seen.push(*spec);
            }
        }
    }
}

/// **La scène est incluse dans l'espace Set.** `run --set` garde une **liste blanche** et non une
/// liste de refus : une liste de refus échoue *ouvert*, et une touche ajoutée au Set demain
/// arriverait sur scène. Ce test vérifie l'autre moitié : la scène ne promet rien que l'espace Set
/// ne sache faire.
#[test]
fn the_stage_is_included_in_the_set_space() {
    let set: Vec<KeySpec> = bindings(Context::Set).iter().flat_map(|b| b.keys.iter().copied()).collect();
    for b in bindings(Context::Stage) {
        for spec in b.keys {
            assert!(
                set.contains(spec),
                "la scène annonce {spec:?} (« {} ») que l'espace Set ne déclare pas",
                b.label
            );
        }
    }
}
