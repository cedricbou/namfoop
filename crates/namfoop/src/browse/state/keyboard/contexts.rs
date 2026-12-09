//! **Les contextes que l'oracle mesure** : chacun un état de départ nommé, **atteint en jouant
//! des touches** (ou des gestes au pied) depuis un état connu. Séparés de la mesure pour que l'ajout
//! d'un contexte ne touche qu'ici.

use super::super::space::Space;
use super::super::tests::{fx_block, sample, with_chain};
use super::super::{chain, State};
use crate::tui::Key;
use library::set::{SetSpec, Song, Sound};

/// Un **contexte** : un état de départ nommé, reconstruit à neuf pour chaque touche.
///
/// `check` n'est pas une politesse : il garantit que le contexte est **réellement** ouvert. Sans
/// lui, un changement d'enchaînement ferait silencieusement mesurer un autre contexte, et la table
/// mentirait sans que rien n'échoue.
pub(in crate::browse::state) struct Ctx {
    pub name: &'static str,
    pub build: fn() -> State,
    pub check: fn(&State) -> bool,
}

/// Les contextes sont **atteints en jouant des touches** depuis un état connu, jamais fabriqués en
/// écrivant dans les champs : un contexte inatteignable n'a pas à être mesuré.
pub(in crate::browse::state) fn contexts() -> Vec<Ctx> {
    vec![
        Ctx {
            name: "bibliothèque · onglet Modèles",
            build: sample,
            check: |s| s.space == Space::Library && s.tab == super::super::Tab::Models,
        },
        Ctx {
            name: "bibliothèque · onglet IR",
            build: || {
                let mut s = sample();
                s.on_key(Key::Tab);
                s
            },
            check: |s| s.tab == super::super::Tab::Irs,
        },
        Ctx {
            name: "bibliothèque · onglet Mélange",
            build: || {
                let mut s = sample();
                s.on_key(Key::Tab);
                s.on_key(Key::Tab);
                s
            },
            check: |s| s.tab == super::super::Tab::Blend,
        },
        Ctx {
            name: "bibliothèque · saisie du filtre",
            build: || {
                let mut s = sample();
                s.on_key(Key::Char('/'));
                s
            },
            check: |s| s.filtering,
        },
        Ctx {
            name: "chaîne · vide",
            build: || with_chain(vec![]),
            check: |s| s.space == Space::Chain && s.fx.chain.is_empty(),
        },
        Ctx {
            name: "chaîne · trois blocs",
            build: chain_of_three,
            check: |s| s.space == Space::Chain && s.fx.chain.blocks.len() == 3,
        },
        Ctx {
            // le contexte qui fige l'indépendance des espaces : un set actif ne change **rien**
            // au clavier de la Chaîne
            name: "chaîne · un set actif (les espaces sont indépendants)",
            build: || {
                let mut s = staged_set();
                s.play_set_sound((0, 0));
                s.on_key(Key::Char('2'));
                s.message.clear();
                s
            },
            check: |s| s.space == Space::Chain && s.set.is_some(),
        },
        Ctx {
            name: "chaîne · réglages d'un effet",
            build: || {
                let mut s = chain_of_three();
                // → → : le long de la chaîne jusqu'à l'effet, puis Entrée ouvre ses réglages
                s.on_key(Key::Right);
                s.on_key(Key::Right);
                s.on_key(Key::Enter);
                s
            },
            check: |s| matches!(s.fx.focus, super::super::fx::FxFocus::Params),
        },
        Ctx {
            name: "chaîne · catalogue de blocs",
            build: || {
                let mut s = chain_of_three();
                s.on_key(Key::Char('a'));
                s
            },
            check: |s| s.fx.catalog.is_some(),
        },
        Ctx {
            name: "bibliothèque · fenêtre « mettre dans la chaîne »",
            build: bench_sent,
            check: |s| s.send.is_some(),
        },
        Ctx {
            name: "chaîne · mode pose",
            build: || {
                // la fenêtre « mettre dans la chaîne » : la chaîne a un bloc nam, donc le premier
                // choix est « remplacer ». On descend jusqu'à « ajouter », qui mène au mode pose.
                let mut s = bench_sent();
                while !matches!(
                    s.send.as_ref().map(|x| x.option()),
                    Some(super::super::send::SendOpt::Add) | None
                ) {
                    s.on_key(Key::Down);
                }
                s.on_key(Key::Enter);
                s
            },
            check: |s| s.place.is_some(),
        },
        Ctx {
            name: "set · aucun set actif",
            build: || {
                let mut s = sample();
                s.on_key(Key::Char('3'));
                s
            },
            check: |s| s.space == Space::Set && s.set.is_none(),
        },
        Ctx {
            name: "set · un set joué",
            build: || {
                let mut s = staged_set();
                s.play_set_sound((0, 0));
                s.message.clear();
                s
            },
            check: |s| s.space == Space::Set && s.set.as_ref().is_some_and(|x| x.at.is_some()),
        },
        Ctx {
            name: "set · en édition (e)",
            build: || {
                let mut s = staged_set();
                s.play_set_sound((0, 0));
                s.on_key(Key::Char('e'));
                s.message.clear();
                s
            },
            check: |s| s.set_edit.is_some(),
        },
        Ctx {
            name: "set · édition · saisie (r)",
            build: || {
                let mut s = staged_set();
                s.play_set_sound((0, 0));
                s.on_key(Key::Char('e'));
                s.on_key(Key::Char('r')); // renommer : la saisie prend TOUT le clavier
                s.message.clear();
                s
            },
            check: |s| s.set_edit.as_ref().is_some_and(|e| e.typing.is_some()),
        },
        Ctx {
            name: "set · édition · liste des presets (Entrée)",
            build: || {
                let mut s = staged_set();
                s.play_set_sound((0, 0));
                s.on_key(Key::Char('e'));
                s.on_key(Key::Right); // viser un son, puis Entrée ouvre la liste
                s.on_key(Key::Enter);
                s.message.clear();
                s
            },
            check: |s| s.set_edit.as_ref().is_some_and(|e| e.picking.is_some()),
        },
        Ctx {
            name: "set · édition · retirer un morceau (X)",
            build: || {
                let mut s = staged_set();
                s.play_set_sound((0, 0));
                s.on_key(Key::Char('e'));
                s.on_key(Key::Char('X'));
                s.message.clear();
                s
            },
            check: |s| s.set_edit.as_ref().is_some_and(|e| e.confirm_remove),
        },
        Ctx {
            name: "set · fenêtre L (choisir le set)",
            build: || {
                let mut s = staged_set();
                s.on_key(Key::Char('L'));
                s
            },
            check: |s| s.set_picker.is_some(),
        },
        Ctx {
            name: "banque de presets (P)",
            build: || {
                let mut s = with_presets();
                s.on_key(Key::Char('P'));
                s
            },
            check: |s| s.bank.is_some(),
        },
        Ctx {
            name: "chaîne · sélecteur sur place (Entrée sur un nam)",
            build: || {
                let mut s = chain_of_three();
                s.on_key(Key::Enter); // le curseur est sur le bloc nam
                s
            },
            check: |s| s.picker.is_some(),
        },
        Ctx {
            name: "éditeur d'un modèle (e)",
            build: || {
                let mut s = sample();
                s.on_key(Key::Down); // la première ligne est « son direct » : pas un modèle
                s.on_key(Key::Char('e'));
                s
            },
            check: |s| s.editor.is_some(),
        },
        Ctx {
            name: "confirmation « non enregistré » (bascule de preset)",
            build: || {
                let mut s = with_presets();
                s.on_key(Key::Char('b')); // une édition : la chaîne n'est plus enregistrée
                s.on_key(Key::Char('P'));
                s.on_key(Key::Enter);
                s
            },
            check: |s| s.confirm_switch,
        },
        Ctx {
            name: "saisie du nom (S)",
            build: || {
                let mut s = chain_of_three();
                s.on_key(Key::Char('S'));
                s
            },
            check: |s| s.naming.is_some(),
        },
        Ctx {
            name: "confirmation « quitter » (q)",
            build: || {
                let mut s = chain_of_three();
                s.on_key(Key::Char('b')); // sans rien de non enregistré, `q` quitte sans demander
                s.on_key(Key::Char('q'));
                s
            },
            check: |s| s.confirm_quit,
        },
        Ctx {
            name: "aide (h)",
            build: || {
                let mut s = sample();
                s.on_key(Key::Char('h'));
                s
            },
            check: |s| s.help,
        },
        Ctx {
            name: "scène verrouillée (run --set)",
            build: || {
                let mut s = staged_set();
                s.locked = true;
                s.play_set_sound((0, 0));
                s.message.clear();
                s
            },
            check: |s| s.locked,
        },
        Ctx {
            name: "scène · fenêtre « quitter la scène » (q)",
            build: || {
                let mut s = staged_set();
                s.locked = true;
                s.play_set_sound((0, 0));
                s.on_key(Key::Char('q'));
                s.message.clear();
                s
            },
            check: |s| s.locked && s.confirm_quit,
        },
        Ctx {
            name: "confirmation « quitter » · chaîne vide, le banc joue (q)",
            build: || {
                let mut s = sample();
                s.on_key(Key::Down);
                s.tick(10_000); // l'écoute différée part : le banc joue, la chaîne est restée vide
                s.on_key(Key::Char('q'));
                s.message.clear();
                s
            },
            check: |s| s.confirm_quit && s.empty_chain_warning().is_some(),
        },
        Ctx {
            name: "éditeur d'un modèle · saisie d'un champ (Entrée sur Marque)",
            build: || {
                let mut s = sample();
                s.on_key(Key::Down);
                s.on_key(Key::Char('e'));
                for _ in 0..3 {
                    s.on_key(Key::Down); // Type -> Entrée -> IR -> Marque
                }
                s.on_key(Key::Enter);
                s.message.clear();
                s
            },
            check: |s| s.editor.as_ref().is_some_and(|e| e.typing.is_some()),
        },
        Ctx {
            name: "chaîne · sélecteur sur place · saisie du filtre (/)",
            build: || {
                let mut s = chain_of_three();
                s.on_key(Key::Enter); // le sélecteur sur le bloc nam
                s.on_key(Key::Char('/'));
                s.message.clear();
                s
            },
            check: |s| s.picker.as_ref().is_some_and(|p| p.filtering),
        },
        Ctx {
            name: "chaîne · sortie d'un parallèle (◇)",
            build: || {
                let mut s = chain_of_three();
                s.on_key(Key::Char('s')); // le nam et son ir partent en parallèle de bandes
                s.on_key(Key::Right);
                s.on_key(Key::Right); // dernier bloc de la branche -> la sortie ◇
                s.message.clear();
                s
            },
            check: |s| matches!(s.fx.cursor, chain::Cursor::Merge(_)),
        },
        // la couche d'outils ne s'ouvre qu'au pied : on la joue au pied, 4 tenu (CC 108 tenu)
        Ctx {
            name: "outils · 4 tenu au pied",
            build: || {
                let mut s = sample();
                s.on_midi(midi_io::Event::Control { cc: 108, value: 127 }, 0, 0);
                s.tick(700);
                s.on_midi(midi_io::Event::Control { cc: 108, value: 0 }, 750_000, 0);
                s.message.clear();
                s
            },
            check: |s| s.tools.as_ref().is_some_and(|t| t.list.is_none()),
        },
        Ctx {
            name: "outils · liste « espace ▸ » (4 tenu puis ①)",
            build: || {
                let mut s = sample();
                s.on_midi(midi_io::Event::Control { cc: 108, value: 127 }, 0, 0);
                s.tick(700);
                s.on_midi(midi_io::Event::Control { cc: 108, value: 0 }, 750_000, 0);
                s.on_midi(midi_io::Event::Control { cc: 105, value: 127 }, 1_000_000, 0);
                s.on_midi(midi_io::Event::Control { cc: 105, value: 0 }, 1_100_000, 0);
                s.message.clear();
                s
            },
            check: |s| s.tools.as_ref().is_some_and(|t| t.list.is_some()),
        },
        Ctx {
            name: "outils · « tempo · clic » (4 tenu puis ②)",
            build: || {
                let mut s = sample();
                s.on_midi(midi_io::Event::Control { cc: 108, value: 127 }, 0, 0);
                s.tick(700);
                s.on_midi(midi_io::Event::Control { cc: 108, value: 0 }, 750_000, 0);
                s.on_midi(midi_io::Event::Control { cc: 106, value: 127 }, 1_000_000, 0);
                s.on_midi(midi_io::Event::Control { cc: 106, value: 0 }, 1_100_000, 0);
                s.message.clear();
                s
            },
            check: |s| s.tools.as_ref().is_some_and(|t| t.tempo),
        },
        Ctx {
            name: "outils · « preset ▸ » (4 tenu puis ③)",
            build: || {
                let mut s = sample();
                s.on_midi(midi_io::Event::Control { cc: 108, value: 127 }, 0, 0);
                s.tick(700);
                s.on_midi(midi_io::Event::Control { cc: 108, value: 0 }, 750_000, 0);
                s.on_midi(midi_io::Event::Control { cc: 107, value: 127 }, 1_000_000, 0);
                s.on_midi(midi_io::Event::Control { cc: 107, value: 0 }, 1_100_000, 0);
                s.message.clear();
                s
            },
            check: |s| s.tools.as_ref().is_some_and(|t| t.preset),
        },
        Ctx {
            name: "question « revenir au preset enregistré » (d)",
            build: || {
                let mut s = staged_set();
                s.play_set_sound((0, 0));
                s.on_key(Key::Char('2'));
                s.fx.chain.volume_db = 2.0; // le preset joué a des réglages
                s.on_key(Key::Char('d'));
                s.message.clear();
                s
            },
            check: |s| s.ask_revert,
        },
        Ctx {
            name: "accordeur · dans le Set (u)",
            build: || {
                let mut s = staged_set();
                s.on_key(Key::Char('u'));
                s.message.clear();
                s
            },
            check: |s| s.bass_cut() && s.space == Space::Set,
        },
    ]
}

/// Une chaîne de trois blocs : un NAM, une IR, un effet réglable.
fn chain_of_three() -> State {
    let mut s = with_chain(vec![
        chain::Block::Leaf(chain::Leaf::Nam { model: Some(1), on: true }),
        chain::Block::Leaf(chain::Leaf::Ir { ir: super::super::IrChoice::Item(2), on: true }),
        fx_block("reverb"),
    ]);
    s.mark_start();
    s
}

/// Le banc d'essai sur un modèle, dans la Bibliothèque, chaîne non vide : `Entrée` y ouvre la
/// fenêtre « mettre dans la chaîne ».
fn bench_sent() -> State {
    let mut s = chain_of_three();
    s.on_key(Key::Char('1'));
    s.on_key(Key::Down); // la première ligne est « son direct » : descendre sur un modèle
    s.tick(10_000); // l'écoute différée part, sinon `Entrée` l'applique d'abord
    s.on_key(Key::Enter);
    s
}

/// La même chaîne, avec deux presets dans la banque.
fn with_presets() -> State {
    let mut s = chain_of_three();
    let spec = |name: &str| {
        let t = with_chain(vec![chain::Block::Leaf(chain::Leaf::Nam { model: Some(0), on: true })]);
        t.to_preset(name)
    };
    s.adopt_presets(vec![
        ("p1".into(), "Punk chorus".into(), "/x/a.preset.toml".into(), spec("Punk chorus")),
        ("p2".into(), "Chill verse".into(), "/x/b.preset.toml".into(), spec("Chill verse")),
    ]);
    s
}

/// Un set de deux morceaux, dans l'espace Set.
fn staged_set() -> State {
    let mut s = with_presets();
    let sound = |p: &str| Sound { preset: p.into(), volume_db: 0.0 };
    let spec = SetSpec {
        name: "Concert".into(),
        songs: vec![
            Song {
                title: Some("A".into()),
                sounds: vec![sound("Punk chorus"), sound("Chill verse")],
                ..Default::default()
            },
            Song { title: Some("B".into()), sounds: vec![sound("Chill verse")], ..Default::default() },
        ],
        ..Default::default()
    };
    let names: Vec<String> = s.presets.iter().map(|p| p.name.clone()).collect();
    let find = |q: &str| names.iter().position(|n| n == q);
    s.set = Some(super::super::set::ActiveSet::new("s".into(), "concert".into(), spec, &find));
    s.on_key(Key::Char('3'));
    s.message.clear();
    s
}
