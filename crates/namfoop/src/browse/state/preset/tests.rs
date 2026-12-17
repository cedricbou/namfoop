//! Les presets dans `browse` : conversion chaîne ⇄ preset (aller-retour), indicateur
//! d'enregistrement, banque (`P`), `S`, et la bascule qui demande une fois.

use super::super::chain::{Block, Branch, Cursor, Leaf, Mode, Split};
use super::super::tests::{branch, fx, fx_block, sample, with_chain};
use super::super::*;
use super::Pending;
use crate::tui::Key;
use dsp::preset::{PresetBlock, PresetSpec};

fn nam(m: usize) -> Leaf {
    Leaf::Nam { model: Some(m), on: true }
}

fn ir(i: usize) -> Leaf {
    Leaf::Ir { ir: IrChoice::Item(i), on: true }
}

/// Une chaîne complète, en preset, puis relue : **la même chaîne**. Les sons sont cités par
/// chemin relatif et identifiant, le solo n'est pas enregistré.
#[test]
fn a_chain_survives_a_round_trip_through_a_preset() {
    let mut s = with_chain(vec![
        fx_block("gate:threshold=-55"),
        Block::Leaf(nam(1)),
        Block::Leaf(ir(2)),
        Block::Split(Split {
            mode: Mode::Bands,
            freqs: vec![150.0],
            branches: vec![
                Branch { gain_db: -2.0, solo: true, ..Default::default() },
                branch("ampli", 0.0, vec![nam(0), fx("peak:gain=3")]),
            ],
        }),
    ]);
    // un bloc coupé garde son état
    if let Some(l) = s.fx.chain.leaf_mut(Cursor::Top(0)) {
        l.set_on(false);
    }
    let spec = s.to_preset("Chill verse");
    assert_eq!(spec.name, "Chill verse");
    assert_eq!(spec.blocks.len(), 4);
    match &spec.blocks[1] {
        PresetBlock::Nam { on, model } => {
            assert!(on);
            assert_eq!(model.file.to_string_lossy(), s.models[1].rel);
            assert_eq!(model.id.as_deref(), Some(s.models[1].id.as_str()), "l'identifiant en filet");
        }
        b => panic!("attendu un modèle : {b:?}"),
    }
    assert!(matches!(&spec.blocks[0], PresetBlock::Fx { on: false, .. }), "le bloc coupé");
    let text = toml::to_string_pretty(&spec).expect("TOML");
    assert!(!text.contains("solo"), "le solo ne s'enregistre jamais :\n{text}");

    // relu : la même chaîne (le solo est reparti, c'est une aide d'écoute)
    s.adopt_presets(vec![("p1".into(), "Chill verse".into(), "/x/Chill verse.preset.toml".into(), spec)]);
    let back = s.presets[0].chain.clone().expect("chaîne");
    let mut attendu = s.fx.chain.clone();
    if let Some(sp) = attendu.split_at_mut(3) {
        sp.branches[0].solo = false;
    }
    assert_eq!(back, attendu);
    assert_eq!(s.preset_line(0), s.chain_line(&back), "la banque montre la chaîne en une ligne");
}

/// `,` / `.` règlent le **volume du preset** : il s'enregistre avec la chaîne, il compte
/// comme une modification, il est borné, et il se lit dans la chaîne écoutée — contrairement à un
/// bloc `gain`, que l'alignement sur le DI annule.
///
/// Il ne demande **aucune** chaîne au thread de construction : c'est un réglage **vivant**,
/// que la boucle d'affichage pose dans la case que la chaîne qui joue relit à chaque bloc.
#[test]
fn the_preset_volume_is_adjusted_saved_and_bounded() {
    let mut s = with_chain(vec![Block::Leaf(nam(1)), Block::Leaf(ir(2))]);
    s.mark_start();
    assert!(s.unsaved().is_empty(), "rien de changé au départ");

    // `.` monte, `,` baisse, d'un dB — sans rien rebâtir
    assert_eq!(s.on_key(Key::Char('.')), Action::None, "aucune chaîne redemandée");
    assert_eq!(s.fx.chain.volume_db, 1.0);
    assert_eq!(s.plan().volume_db, 1.0, "mais la chaîne écoutée le porte : la case suivra");
    s.on_key(Key::Char('.'));
    s.on_key(Key::Char(','));
    assert_eq!(s.fx.chain.volume_db, 1.0);
    assert!(!s.unsaved().is_empty(), "le volume compte comme une modification");
    assert!(s.preset_label().0.contains("volume +1 dB"), "{}", s.preset_label().0);

    // enregistré puis relu : le volume revient
    let spec = s.to_preset("Couplet");
    assert_eq!(spec.volume_db, 1.0);
    s.adopt_presets(vec![("p1".into(), "Couplet".into(), "/x/Couplet.preset.toml".into(), spec)]);
    assert_eq!(s.presets[0].chain.as_ref().expect("chaîne").volume_db, 1.0);

    // borné : on ne remplace pas le master de la scène
    for _ in 0..60 {
        s.on_key(Key::Char(','));
    }
    assert_eq!(s.fx.chain.volume_db, chain::VOLUME_MIN_DB);
    assert_eq!(
        s.message.told().unwrap_or_default(),
        "[sans effet → volume]",
        "en butée : la valeur s'allume sans changer"
    );
    for _ in 0..60 {
        s.on_key(Key::Char('.'));
    }
    assert_eq!(s.fx.chain.volume_db, chain::VOLUME_MAX_DB);

    // le banc d'essai n'a pas de volume propre : il n'est pas un preset
    s.space = space::Space::Library;
    assert_eq!(s.plan().volume_db, 0.0);
    s.space = space::Space::Chain;
    assert_eq!(s.plan().volume_db, chain::VOLUME_MAX_DB, "la chaîne éditée, elle, le porte");

    // et depuis la Bibliothèque, `,` et `.` ne touchent à rien (le Mélange s'en sert déjà pour +/-)
    s.space = space::Space::Library;
    s.on_key(Key::Char(','));
    assert_eq!(s.fx.chain.volume_db, chain::VOLUME_MAX_DB);
}

/// Un son que la bibliothèque n'a plus : le preset reste listé, la raison remplace sa chaîne, et
/// le charger refuse en le disant.
#[test]
fn a_preset_whose_sound_is_missing_says_so() {
    let mut s = sample();
    let spec = PresetSpec {
        name: "Perdu".into(),
        blocks: vec![PresetBlock::Nam {
            on: true,
            model: dsp::preset::PresetFile::new("nam/ailleurs/X.nam", Some("zzzz".into())),
        }],
        base: Default::default(),
        ..Default::default()
    };
    s.adopt_presets(vec![("p1".into(), "Perdu".into(), "/x/Perdu.preset.toml".into(), spec)]);
    assert!(s.presets[0].chain.is_none());
    assert!(s.preset_line(0).contains("modèle introuvable"), "{}", s.preset_line(0));
    assert_eq!(s.load_preset(0), Action::None);
    assert_eq!(
        s.message.told().unwrap_or_default(),
        "« ✕ Perdu illisible · détail dans le journal » [erreur → écran]"
    );
    // l'identifiant sert de filet quand le chemin a bougé
    let spec = PresetSpec {
        name: "Bougé".into(),
        blocks: vec![PresetBlock::Nam {
            on: true,
            model: dsp::preset::PresetFile::new("nam/ailleurs/X.nam", Some(s.models[2].id.clone())),
        }],
        base: Default::default(),
        ..Default::default()
    };
    s.adopt_presets(vec![("p2".into(), "Bougé".into(), "/x/B.preset.toml".into(), spec)]);
    let c = s.presets[0].chain.clone().expect("retrouvé par identifiant");
    assert_eq!(c.leaves().count(), 1);
    assert!(matches!(c.leaves().next(), Some(Leaf::Nam { model: Some(2), .. })));
}

/// `S` : le nom est proposé puis enregistré ; l'indicateur suit l'état (comparaison d'états).
#[test]
fn s_asks_for_a_name_and_the_header_follows() {
    let mut s = with_chain(vec![Block::Leaf(nam(1)), Block::Leaf(ir(2))]);
    s.mark_start();
    assert_eq!(s.preset_label(), (String::new(), true), "rien à signaler au départ");
    // une chaîne modifiée sans preset : l'en-tête le dit
    s.on_key(Key::Char('a'));
    for c in "gate".chars() {
        s.on_key(Key::Char(c));
    }
    s.on_key(Key::Enter);
    assert_eq!(s.preset_label(), ("chaîne non enregistrée".into(), false));
    // `S` propose un nom tiré de la chaîne
    s.on_key(Key::Char('S'));
    assert!(s.naming_preset);
    assert_eq!(s.naming.as_deref(), Some("800D Modern + 3 blocs"));
    // Entrée demande l'écriture ; la boucle la fait puis marque l'état
    let a = s.on_key(Key::Enter);
    assert_eq!(a, Action::SavePreset("800D Modern + 3 blocs".into()));
    s.mark_preset_saved("800D Modern + 3 blocs".into(), "/x/p.preset.toml".into());
    assert_eq!(s.preset_label(), ("preset : 800D Modern + 3 blocs".into(), true));
    assert!(s.unsaved().is_empty(), "le preset est la nouvelle référence : {:?}", s.unsaved());
    // la toucher de nouveau rallume l'indicateur
    s.on_key(Key::Char('x'));
    assert_eq!(s.preset_label(), ("preset : 800D Modern + 3 blocs".into(), false));
    // Échap pendant la saisie n'enregistre rien
    s.on_key(Key::Char('S'));
    s.on_key(Key::Esc);
    assert!(s.naming.is_none() && !s.naming_preset);
    // chaîne vide : rien à enregistrer
    let mut vide = with_chain(Vec::new());
    vide.on_key(Key::Char('S'));
    assert!(vide.naming.is_none());
    assert_eq!(vide.message.told().as_deref(), Some("[sans effet → écran vide]"));
}

/// `P` : la banque, son filtre, et le chargement — qui demande **une fois** si la chaîne en cours
/// n'est pas enregistrée.
#[test]
fn the_bank_loads_a_preset_and_asks_once_if_needed() {
    let mut s = with_chain(vec![Block::Leaf(nam(0))]);
    s.mark_start();
    let two = |name: &str, m: usize| {
        let t = with_chain(vec![Block::Leaf(nam(m)), fx_block("reverb")]);
        t.to_preset(name)
    };
    s.adopt_presets(vec![
        ("p1".into(), "Punk chorus".into(), "/x/a.preset.toml".into(), two("Punk chorus", 1)),
        ("p2".into(), "Chill verse".into(), "/x/b.preset.toml".into(), two("Chill verse", 2)),
    ]);
    assert_eq!(s.presets.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Chill verse", "Punk chorus"]);
    // `P` ouvre, `/` filtre, ↑↓ choisit
    s.on_key(Key::Char('P'));
    assert!(s.bank.is_some());
    s.on_key(Key::Char('/'));
    for c in "punk".chars() {
        s.on_key(Key::Char(c));
    }
    assert_eq!(s.bank_rows(), vec![1]);
    s.on_key(Key::Enter); // sort du filtre
                          // la chaîne est intacte : le chargement est immédiat
    assert!(matches!(s.on_key(Key::Enter), Action::Play { .. }));
    assert!(s.bank.is_none());
    assert_eq!(s.preset.as_ref().map(|p| p.name.clone()), Some("Punk chorus".into()));
    assert_eq!(s.chain_text(), "nam·800D Modern › reverb");
    assert_eq!(s.space, space::Space::Chain, "on arrive dans la Chaîne");
    assert!(s.unsaved().is_empty(), "le preset chargé est la référence");

    // preset modifié : la banque charge sans rien demander, et le marque ●
    s.fx.chain.volume_db = 2.0;
    s.on_key(Key::Char('P'));
    s.on_key(Key::Up);
    assert!(matches!(s.on_key(Key::Enter), Action::Play { .. }), "rien ne demande");
    assert_eq!(s.preset.as_ref().map(|p| p.name.clone()), Some("Chill verse".into()));
    assert!(s.has_draft(1), "« Punk chorus » garde ses réglages");

    // une chaîne **sans nom** modifiée : là, on demande une fois
    let mut s = with_chain(vec![Block::Leaf(nam(0))]);
    s.mark_start();
    s.adopt_presets(vec![(
        "p1".into(),
        "Punk chorus".into(),
        "/x/a.preset.toml".into(),
        two("Punk chorus", 1),
    )]);
    s.fx.chain.volume_db = 2.0;
    s.on_key(Key::Char('P'));
    s.on_key(Key::Enter);
    assert!(s.confirm_switch && s.pending_switch.is_some(), "la question s'ouvre");
    s.on_key(Key::Esc);
    assert!(!s.confirm_switch && s.pending_switch.is_none());
    assert_eq!(s.message.told().unwrap_or_default(), "", "garder la chaîne ne dit rien");
    // la réponse surlignée est la sûre : Entrée garde la chaîne
    s.on_key(Key::Char('P'));
    s.on_key(Key::Enter);
    assert!(s.confirm_switch);
    assert_eq!(s.on_key(Key::Enter), Action::None);
    assert!(!s.confirm_switch && s.preset.is_none(), "la chaîne est gardée");
    // « Charger », la troisième réponse : ↓ ↓ puis Entrée
    s.on_key(Key::Char('P'));
    s.on_key(Key::Enter);
    s.on_key(Key::Down);
    s.on_key(Key::Down);
    assert!(matches!(s.on_key(Key::Enter), Action::Play { .. }));
    assert_eq!(s.preset.as_ref().map(|p| p.name.clone()), Some("Punk chorus".into()));
    // `S` : enregistrer d'abord, la bascule attend l'écriture
    let mut s = with_chain(vec![Block::Leaf(nam(0))]);
    s.mark_start();
    s.adopt_presets(vec![(
        "p1".into(),
        "Punk chorus".into(),
        "/x/a.preset.toml".into(),
        two("Punk chorus", 1),
    )]);
    s.fx.chain.volume_db = 2.0;
    s.on_key(Key::Char('P'));
    s.on_key(Key::Enter);
    assert!(s.confirm_switch);
    s.on_key(Key::Char('S'));
    assert!(!s.confirm_switch && s.naming_preset && s.pending_switch.is_some());
}

/// « Quitter ? » › `S` : enregistrer tout (les presets qui ont des réglages, le set, une chaîne
/// sans nom qu'on nommera), puis quitter.
#[test]
fn the_quit_window_can_save_first() {
    let mut s = with_chain(vec![Block::Leaf(nam(0)), fx_block("reverb")]);
    s.mark_start();
    s.on_key(Key::Char('x')); // la chaîne change, sans devenir vide
    assert_eq!(s.on_key(Key::Char('q')), Action::None);
    assert!(s.confirm_quit);
    assert_eq!(s.on_key(Key::Char('S')), Action::SaveAllThenQuit, "enregistrer tout, puis quitter");
    assert!(!s.confirm_quit && s.unnamed_chain_unsaved(), "la chaîne sans nom se nommera avant");
    // chaîne vide : `S` ne promet rien
    let mut vide = with_chain(Vec::new());
    vide.blend = vec![BlendPart { ir: 0, gain_db: 0.0, invert: false }];
    vide.on_key(Key::Char('q'));
    assert!(vide.confirm_quit);
    vide.on_key(Key::Char('S'));
    assert!(!vide.quit_after_save, "rien à enregistrer : on reste");
}

/// `t` déplie le TOML, et ce TOML est bien celui du preset.
#[test]
fn t_unfolds_the_preset_toml() {
    let mut s = with_chain(vec![Block::Leaf(nam(1)), fx_block("reverb")]);
    assert!(!s.show_toml);
    s.on_key(Key::Char('t'));
    assert!(s.show_toml);
    let toml = s.preset_toml().expect("TOML");
    assert!(toml.contains("kind = \"nam\"") && toml.contains("type = \"reverb\""), "{toml}");
    assert!(toml.contains(&s.models[1].rel), "{toml}");
    s.on_key(Key::Char('t'));
    assert!(!s.show_toml);
}

/// `PgDn` / `PgUp` : preset suivant / précédent, dans l'ordre de la banque et **en boucle** —
/// le geste du pédalier. Dans la Bibliothèque, ces touches défilent les listes.
#[test]
fn page_keys_step_through_the_bank() {
    let mut s = with_chain(vec![Block::Leaf(nam(0))]);
    s.mark_start();
    // aucun preset : on le dit
    s.on_key(Key::PageDown);
    assert_eq!(s.message.told().unwrap_or_default(), "« ! Aucun preset enregistré » [attention → ligne]");

    let p = |name: &str, m: usize| with_chain(vec![Block::Leaf(nam(m))]).to_preset(name);
    s.adopt_presets(vec![
        ("p1".into(), "Ampli".into(), "/x/a.preset.toml".into(), p("Ampli", 0)),
        ("p2".into(), "Fuzz".into(), "/x/f.preset.toml".into(), p("Fuzz", 1)),
        ("p3".into(), "Zen".into(), "/x/z.preset.toml".into(), p("Zen", 2)),
    ]);
    // jamais chargé : PgDn entre par le premier, PgUp par le dernier
    assert!(matches!(s.on_key(Key::PageDown), Action::Play { .. }));
    assert_eq!(s.preset.as_ref().unwrap().name, "Ampli");
    assert_eq!(s.preset_label(), ("preset 1/3 : Ampli".into(), true), "la place est dans l'en-tête");
    // on avance, et on boucle du dernier au premier
    for attendu in ["Fuzz", "Zen", "Ampli"] {
        assert!(matches!(s.on_key(Key::PageDown), Action::Play { .. }));
        assert_eq!(s.preset.as_ref().unwrap().name, attendu);
    }
    assert_eq!(s.message.told().unwrap_or_default(), "[info → preset]", "le nom du preset s'allume");
    // et on recule, en bouclant dans l'autre sens
    for attendu in ["Zen", "Fuzz", "Ampli"] {
        s.on_key(Key::PageUp);
        assert_eq!(s.preset.as_ref().unwrap().name, attendu);
    }
    // la chaîne en cours est bien celle du preset
    assert_eq!(s.chain_text(), "nam·B7K Ultra");

    // preset modifié : la bascule ne demande rien, le brouillon reste sur « Ampli » (§ 9)
    s.fx.chain.volume_db = 2.0;
    assert!(matches!(s.on_key(Key::PageDown), Action::Play { .. }));
    assert!(!s.confirm_switch && s.preset.as_ref().unwrap().name == "Fuzz");
    assert!(s.has_draft(0) && !s.has_draft(1));
    s.on_key(Key::PageUp);
    assert_eq!(s.fx.chain.volume_db, 2.0, "les réglages de « Ampli » sont retrouvés");
    s.fx.chain.volume_db = 0.0; // ramener le réglage efface le brouillon
    s.on_key(Key::PageDown);
    assert!(!s.has_draft(0), "comparaison d'états, pas un drapeau");

    // un seul preset : on le dit plutôt que de recharger le même
    let mut un = with_chain(vec![Block::Leaf(nam(0))]);
    un.mark_start();
    un.adopt_presets(vec![("p1".into(), "Seul".into(), "/x/s.preset.toml".into(), p("Seul", 0))]);
    un.on_key(Key::PageDown);
    assert_eq!(un.preset.as_ref().unwrap().name, "Seul");
    un.mark_start();
    un.on_key(Key::PageDown);
    assert_eq!(un.message.told().as_deref(), Some("[sans effet → preset]"));

    // dans la Bibliothèque, PgDn défile la liste et ne touche pas au preset
    let mut lib = sample();
    lib.adopt_presets(vec![("p1".into(), "Seul".into(), "/x/s.preset.toml".into(), p("Seul", 0))]);
    let avant = lib.cursor();
    lib.on_key(Key::PageDown);
    assert!(lib.cursor() > avant, "la liste défile");
    assert!(lib.preset.is_none(), "aucun preset chargé depuis la Bibliothèque");
}

/// `n` : une **chaîne vierge**, détachée du preset courant. C'est le seul moyen de bâtir une
/// chaîne neuve sans vider celle d'un preset — et donc sans risquer de réenregistrer par-dessus lui.
#[test]
fn n_starts_a_blank_chain_detached_from_the_preset() {
    let p = |name: &str, m: usize| with_chain(vec![Block::Leaf(nam(m))]).to_preset(name);
    let mut s = with_chain(vec![Block::Leaf(nam(0)), fx_block("reverb")]);
    s.mark_start();
    s.adopt_presets(vec![
        ("p1".into(), "Ampli".into(), "/x/a.preset.toml".into(), p("Ampli", 0)),
        ("p2".into(), "Fuzz".into(), "/x/f.preset.toml".into(), p("Fuzz", 1)),
    ]);
    // un preset chargé : la chaîne est la sienne, et `S` reprendrait son nom
    s.on_key(Key::PageDown);
    assert_eq!(s.preset.as_ref().unwrap().name, "Ampli");
    assert_eq!(s.default_preset_name(), "Ampli");

    // `n` : rien à perdre (le preset est la référence), donc tout de suite
    assert!(matches!(s.on_key(Key::Char('n')), Action::Play { .. }), "la chaîne vide s'installe");
    assert!(s.fx.chain.is_empty(), "chaîne vierge");
    assert_eq!(s.fx.cursor, Cursor::Empty);
    assert!(s.preset.is_none(), "détaché du preset : plus de preset courant");
    assert_eq!(s.preset_label(), (String::new(), true), "l'en-tête n'annonce ni preset ni alerte");
    assert!(s.unsaved().is_empty(), "la chaîne vide est la nouvelle référence");
    assert_eq!(s.space, space::Space::Chain, "on arrive dans la Chaîne pour la bâtir");
    // `S` ne réenregistre pas « Ampli » : la chaîne est vide, il n'y a rien à écrire
    s.on_key(Key::Char('S'));
    assert_eq!(s.message.told().unwrap_or_default(), "[sans effet → écran vide]");
    assert!(s.naming.is_none());
    // déjà vierge et sans preset : `n` ne refait rien, la ligne de l'écran vide s'allume
    s.on_key(Key::Char('n'));
    assert_eq!(s.message.told().unwrap_or_default(), "[sans effet → écran vide]");

    // un bloc ajouté : `S` propose un nom neuf, pas celui de l'ancien preset (et au singulier)
    s.fx.chain = chain::Chain { blocks: vec![Block::Leaf(nam(1))], volume_db: 0.0, ..Default::default() };
    s.fx.cursor = Cursor::Top(0);
    assert_eq!(s.default_preset_name(), "800D Modern + 1 bloc");
    // `PgDn` après un `n` repart du premier preset de la banque
    s.mark_start();
    s.on_key(Key::PageDown);
    assert_eq!(s.preset.as_ref().unwrap().name, "Ampli");
}

/// `n` sur une chaîne non enregistrée demande **une fois**, comme une bascule de preset :
/// Échap reste, Entrée repart quand même, `S` enregistre d'abord et la chaîne vierge attend
/// l'écriture (reprise dans `browse/mod.rs`).
#[test]
fn n_asks_once_when_the_chain_is_not_saved() {
    let mut s = with_chain(vec![Block::Leaf(nam(0)), fx_block("reverb")]);
    s.mark_start();
    s.on_key(Key::Char('x')); // la chaîne change
    assert!(!s.unsaved().is_empty());

    // Échap : on reste, la chaîne est intacte
    s.on_key(Key::Char('n'));
    assert!(s.confirm_switch && s.pending_switch == Some(Pending::New), "{:?}", s.pending_switch);
    s.on_key(Key::Esc);
    assert!(!s.confirm_switch && s.pending_switch.is_none());
    assert!(!s.fx.chain.is_empty(), "rien n'est perdu");

    // repartir d'une chaîne vierge : la troisième réponse
    s.on_key(Key::Char('n'));
    assert!(s.confirm_switch);
    s.on_key(Key::Down);
    s.on_key(Key::Down);
    assert!(matches!(s.on_key(Key::Enter), Action::Play { .. }));
    assert!(s.fx.chain.is_empty());

    // `S` : enregistrer d'abord, la chaîne vierge attend l'écriture
    let mut s = with_chain(vec![Block::Leaf(nam(0)), fx_block("reverb")]);
    s.mark_start();
    s.on_key(Key::Char('x'));
    s.on_key(Key::Char('n'));
    s.on_key(Key::Char('S'));
    assert!(!s.confirm_switch && s.naming_preset);
    assert_eq!(s.pending_switch, Some(Pending::New), "la chaîne vierge attend l'écriture");
    // et c'est bien elle qui s'installe quand `browse` reprend l'attente
    let what = s.pending_switch.take().expect("en attente");
    s.naming = None;
    s.mark_preset_saved("Avant".into(), "/x/avant.preset.toml".into());
    assert!(matches!(s.apply_pending(what), Action::Play { .. }));
    assert!(s.fx.chain.is_empty() && s.preset.is_none());
}

/// `n` marche aussi depuis la fenêtre de la banque (`P`), qu'elle referme.
#[test]
fn n_works_from_the_bank_window() {
    let mut s = with_chain(vec![Block::Leaf(nam(0))]);
    s.mark_start();
    s.adopt_presets(vec![(
        "p1".into(),
        "Ampli".into(),
        "/x/a.preset.toml".into(),
        with_chain(vec![Block::Leaf(nam(0))]).to_preset("Ampli"),
    )]);
    s.on_key(Key::Char('P'));
    assert!(s.bank.is_some());
    assert!(matches!(s.on_key(Key::Char('n')), Action::Play { .. }));
    assert!(s.bank.is_none(), "la banque se referme");
    assert!(s.fx.chain.is_empty() && s.preset.is_none());
}

/// **Chaque preset porte son tempo** (ADR 0008) : le charger le donne, et un tempo tapé puis non
/// enregistré est perdu à la bascule, comme tout autre réglage. C'est le `Tap Mode = PRESET` du
/// marché, et la décision de l'utilisateur.
#[test]
fn each_preset_brings_its_own_tempo_and_a_tap_stays_in_its_draft() {
    let mut s = sample();
    let preset = |name: &str, bpm: f32| {
        let spec = PresetSpec {
            name: name.into(),
            tempo_bpm: bpm,
            blocks: vec![PresetBlock::Fx { on: true, fx: "delay:division=1/8.".parse().expect("delay") }],
            ..Default::default()
        };
        (name.to_lowercase(), name.to_string(), format!("/x/{name}.preset.toml").into(), spec)
    };
    s.adopt_presets(vec![preset("Couplet", 92.0), preset("Refrain", 128.0)]);

    s.load_preset(0);
    assert_eq!(s.heard_tempo_bpm(), 92.0, "le tempo enregistré dans le preset");
    assert_eq!(s.tempo_source(), engine::tempo::TempoSource::Preset);
    assert!(s.unsaved().is_empty(), "charger un preset ne le modifie pas : {:?}", s.unsaved());

    // on tape 104 BPM : le preset est marqué modifié
    let step = (60_000.0f32 / 104.0).round() as u64;
    s.tick(1000);
    s.on_key(Key::Char('*'));
    s.tick(1000 + step);
    s.on_key(Key::Char('*'));
    assert!((s.heard_tempo_bpm() - 104.0).abs() < 0.3, "{} BPM", s.heard_tempo_bpm());
    assert!(!s.unsaved().is_empty(), "le tap modifie le preset");

    // bascule vers le preset suivant : son tempo, et le tap est oublié
    s.load_preset(1);
    assert_eq!(s.heard_tempo_bpm(), 128.0, "le tempo du preset suivant");
    assert_eq!(s.tempo_source(), engine::tempo::TempoSource::Preset);

    // revenir au premier : 104 — le tap est un réglage, gardé dans son brouillon (§ 9)
    s.load_preset(0);
    assert_eq!(s.heard_tempo_bpm(), 104.0, "le tap non enregistré est retrouvé");
    assert!(s.has_draft(0));

    // enregistrer, en revanche, le garde : le preset converti porte le tempo courant
    s.fx.chain.tempo_bpm = 104.0;
    assert_eq!(s.to_preset("Couplet").tempo_bpm, 104.0);
}

/// **`d` : revenir au preset enregistré**, une Question dont la réponse sûre garde les réglages.
#[test]
fn d_asks_before_going_back_to_the_saved_preset() {
    let mut s = with_chain(vec![Block::Leaf(nam(0))]);
    s.mark_start();
    let p = |name: &str, m: usize| with_chain(vec![Block::Leaf(nam(m))]).to_preset(name);
    s.adopt_presets(vec![("p1".into(), "Ampli".into(), "/x/a.preset.toml".into(), p("Ampli", 0))]);
    s.on_key(Key::Char('d'));
    assert_eq!(s.message.told().unwrap_or_default(), "[sans effet → preset]", "`Sans nom` s'allume");
    s.load_preset(0);
    s.on_key(Key::Char('d'));
    assert!(!s.ask_revert, "rien à défaire : pas de question");
    s.fx.chain.volume_db = 3.0;
    s.on_key(Key::Char('d'));
    assert!(s.ask_revert);
    assert_eq!(s.on_key(Key::Esc), Action::None, "la réponse sûre garde");
    assert_eq!(s.fx.chain.volume_db, 3.0);
    s.on_key(Key::Char('d'));
    assert!(matches!(s.on_key(Key::Char('R')), Action::Play { .. }), "R revient à l'enregistré");
    assert_eq!(s.fx.chain.volume_db, 0.0);
    assert!(!s.has_draft(0) && s.unsaved().is_empty());
}

/// **Outils › preset** : ① enregistre le preset sous son nom (au pied, on ne tape pas de nom), ②
/// pose la question du retour ; une chaîne sans nom se nomme au clavier.
#[test]
fn the_preset_tools_save_under_the_name_and_ask_to_go_back() {
    use midi_io::Event;
    let tap = |s: &mut State, cc: u8, t: u64| {
        s.on_midi(Event::Control { cc, value: 127 }, t * 1000, 0);
        s.on_midi(Event::Control { cc, value: 0 }, (t + 100) * 1000, 0)
    };
    let mut s = with_chain(vec![Block::Leaf(nam(0))]);
    s.mark_start();
    let p = |name: &str, m: usize| with_chain(vec![Block::Leaf(nam(m))]).to_preset(name);
    s.adopt_presets(vec![("p1".into(), "Ampli".into(), "/x/a.preset.toml".into(), p("Ampli", 0))]);
    s.load_preset(0);
    s.fx.chain.volume_db = 3.0;
    s.on_midi(Event::Control { cc: 108, value: 127 }, 0, 0);
    s.tick(700);
    s.on_midi(Event::Control { cc: 108, value: 0 }, 750_000, 0);
    tap(&mut s, 107, 1_000); // ③ preset ▸
    assert_eq!(s.context(), context::Context::ToolsPreset);
    // « preset ▸ » ne porte pas de maintien sur ① : il part à l'appui
    let a = s.on_midi(Event::Control { cc: 105, value: 127 }, 2_000_000, 0);
    assert_eq!(a, Action::SavePreset("Ampli".into()), "① enregistre sous son nom");
    s.on_midi(Event::Control { cc: 105, value: 0 }, 2_100_000, 0);
    tap(&mut s, 106, 3_000); // ②
    assert!(s.ask_revert, "② pose la question");
}

/// **« Enregistrer tout » qui échoue sur un autre preset le nomme**, et l'éclat va au tour de
/// l'écran : le nom en-tête est celui du preset joué, qui n'a pas échoué.
#[test]
fn a_draft_that_is_not_saved_is_named() {
    let mut s = with_chain(vec![Block::Leaf(nam(0))]);
    s.mark_preset_saved("Ampli".into(), "/x/a.preset.toml".into());
    s.draft_not_saved(std::path::Path::new("/x/f.preset.toml"), "Fuzz");
    assert_eq!(
        s.message.told().as_deref(),
        Some("« ✕ Fuzz non enregistré · détail dans le journal » [erreur → écran]")
    );
    s.draft_not_saved(std::path::Path::new("/x/a.preset.toml"), "Ampli");
    assert_eq!(
        s.message.told().as_deref(),
        Some("« ✕ Ampli non enregistré · détail dans le journal » [erreur → preset]")
    );
}
