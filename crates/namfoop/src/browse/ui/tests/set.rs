//! **La vue scène** (§ 6 de `docs/design/set.md`) à plusieurs tailles de terminal : les deux
//! colonnes, la fenêtre de la set list, le set sans titres, la ligne compacte. Ce qui compte ici
//! n'est pas le pixel mais **ce qu'on doit pouvoir lire sur scène** : le morceau joué, le son
//! joué, et ce que fera le prochain appui.

use super::super::super::state::set::ActiveSet;
use super::super::super::state::space::Space;
use super::super::super::state::tests::with_chain;
use super::super::super::state::State;
use super::super::render;
use super::super::Status;
use crate::tui::Key;
use dsp::preset::PresetSpec;
use library::set::{SetSpec, Song, Sound};

pub(super) fn shot(s: &State, w: u16, h: u16) -> String {
    crate::tui::screen_text(w, h, |f| render(s, &Status::default(), f))
}

/// Un set de concert : six morceaux, dont celui qu'on joue a deux sons.
pub(super) fn concert() -> SetSpec {
    let sound = |p: &str, v: f32| Sound { preset: p.into(), volume_db: v };
    let song = |title: &str, pc: u8, bpm: f32, time: Option<&str>, sounds: Vec<Sound>| Song {
        title: Some(title.into()),
        pc: Some(pc),
        tempo_bpm: Some(bpm),
        time: time.map(str::to_string),
        prompt: None,
        sounds,
    };
    SetSpec {
        name: "Groupe 1 · Live Mairie".into(),
        songs: vec![
            song("Ouverture", 1, 96.0, None, vec![sound("fuzz", 0.0)]),
            song("Le Phare", 2, 124.0, None, vec![sound("fuzz", 0.0), sound("clean", -1.5)]),
            song("Néon", 3, 100.0, None, vec![sound("drive", 0.0)]),
            song("Marée basse", 4, 82.0, Some("6/8"), vec![sound("clean", 0.0), sound("drive", 2.0)]),
            song("Sur le fil", 5, 117.0, None, vec![sound("fuzz", 0.0)]),
            song("Rappel", 6, 110.0, None, vec![sound("clean", 0.0)]),
        ],
        ..Default::default()
    }
}

/// Un état dans l'espace Set, jouant le son `at` du set donné.
pub(super) fn staged(spec: SetSpec, at: Option<(usize, usize)>) -> State {
    let mut s = with_chain(vec![]);
    let preset = |name: &str| {
        let spec = PresetSpec { name: name.into(), tempo_bpm: 100.0, ..Default::default() };
        (name.to_string(), name.to_string(), format!("/x/{name}.preset.toml").into(), spec)
    };
    s.adopt_presets(vec![preset("fuzz"), preset("clean"), preset("drive")]);
    let find = |q: &str| s.presets.iter().position(|p| p.name == q);
    s.set = Some(ActiveSet::new("s1".into(), "groupe-1".into(), spec, &find));
    s.mark_start();
    s.on_key(Key::Char('3'));
    if let Some(at) = at {
        s.play_set_sound(at);
    }
    s
}

/// **Deux colonnes** sur un écran large : la set list à gauche, le cadre du morceau à droite, et
/// tout ce qui doit se lire sur scène.
#[test]
fn the_scene_view_shows_the_song_the_sound_and_what_comes_next() {
    let s = staged(concert(), Some((1, 0)));
    let out = shot(&s, 160, 30);
    // l'en-tête : les trois espaces, le set actif
    assert!(out.contains("3 Set Groupe 1 · Live Mairie"), "{out}");
    // la set list, titrée `Set` : le morceau joué porte ▶ (le curseur y est) et déplie ses sons
    assert!(out.contains("┌ Set ─"), "{out}");
    assert!(out.contains("▶ 2 Le Phare"), "{out}");
    assert!(out.contains("♪ fuzz"), "le son qui sonne : {out}");
    assert!(out.contains("       clean"), "l'autre son du morceau, sans signe : {out}");
    assert!(!out.contains('≡') && !out.contains('○'), "plus de signe « a un prompteur » : {out}");
    // la fenêtre commence UN morceau avant celui qu'on joue (§ 6)
    assert!(out.contains("1 Ouverture"), "{out}");
    // le tempo du morceau et la mesure quand elle n'est pas 4/4
    assert!(out.contains("♩124"), "{out}");
    assert!(out.contains("6/8"), "la mesure de Marée basse : {out}");
    // 4/4 ne s'affiche PAS dans la set list : c'est la mesure par défaut, la dire serait du bruit
    // (la colonne de droite montre bien 4/4 : c'est la mesure du morceau joué, pas du bruit)
    let ouverture: String = out
        .lines()
        .find(|l| l.contains("Ouverture"))
        .expect("la ligne du 1er morceau")
        .chars()
        .take(44)
        .collect();
    assert!(!ouverture.contains("4/4"), "{ouverture}");
    // le cadre : en titre le morceau et le son joués, dans le coin ce qui vient ensuite
    let frame = out.lines().find(|l| l.contains("┌─ 2 Le Phare")).expect("le titre du cadre");
    assert!(frame.contains("2 Le Phare · fuzz 1/2"), "{frame}");
    assert!(frame.trim_end().ends_with("→ clean ┐"), "même morceau : le son suivant {frame}");
    // plus de bloc « ensuite » en bas du cadre
    assert!(!out.contains("ensuite"), "{out}");
    // la ligne d'écoute : ♪, le morceau et le son, puis le chemin du signal
    assert!(out.contains("♪ Le Phare · fuzz   basse › "), "{out}");
    // et la barre d'aide est celle de l'espace Set
    assert!(out.contains("↑↓ Entrée jouer un morceau"), "{out}");
    // le son suivant est dans un AUTRE morceau : son numéro, son titre, puis son son
    let s = staged(concert(), Some((1, 1)));
    let out = shot(&s, 160, 30);
    assert!(out.contains("→ 3 Néon · drive ┐"), "{out}");
    // à l'étroit, le titre du morceau joué reste entier
    let out = shot(&s, 80, 30);
    let title = out.lines().find(|l| l.contains("┌─ 2 Le Phare · clean 2/2")).expect("le titre du cadre");
    assert!(!title.contains('…'), "{title}");
}

/// Au **dernier son du set**, le coin du cadre reste vide : on ne laisse pas croire qu'un appui
/// de plus jouerait quelque chose.
#[test]
fn the_last_sound_announces_nothing() {
    let s = staged(concert(), Some((5, 0)));
    let out = shot(&s, 160, 30);
    let title = out.lines().find(|l| l.contains("┌─ 6 Rappel")).expect("le titre du cadre");
    assert!(!title.contains('→') && title.trim_end().ends_with("─┐"), "{title}");
}

/// **Un set sans titres** (le show à trois sons) : la colonne de gauche liste directement les
/// sons (§ 6).
#[test]
fn an_untitled_set_lists_its_sounds_directly() {
    let spec = SetSpec {
        name: "Trio acoustique".into(),
        songs: vec![Song {
            pc: Some(1),
            sounds: vec![
                Sound { preset: "fuzz".into(), volume_db: 0.0 },
                Sound { preset: "clean".into(), volume_db: 0.0 },
                Sound { preset: "drive".into(), volume_db: 0.0 },
            ],
            ..Default::default()
        }],
        ..Default::default()
    };
    let s = staged(spec, Some((0, 1)));
    let out = shot(&s, 120, 24);
    assert!(out.contains("Trio acoustique"), "{out}");
    assert!(out.contains("       fuzz") && out.contains("♪ clean") && out.contains("       drive"), "{out}");
    assert!(!out.contains("(sans titre)"), "pas de titre fantôme : {out}");
    // le cadre dit le son et sa place, sans numéro de morceau
    assert!(out.contains("┌─ clean 2/3 "), "{out}");
}

/// **Terminal étroit** : sous 70 colonnes, la set list disparaît au profit d'une ligne qui dit
/// l'essentiel, et le cadre prend toute la largeur (§ 6).
#[test]
fn a_narrow_terminal_keeps_what_matters() {
    let s = staged(concert(), Some((1, 0)));
    let out = shot(&s, 64, 24);
    assert!(out.contains("2/6 Le Phare"), "la ligne compacte : {out}");
    assert!(out.contains("♪ fuzz"), "{out}");
    assert!(out.contains("→ clean"), "ce qui vient : {out}");
    assert!(!out.contains("Ouverture"), "la set list a bien disparu : {out}");

    // entre 70 et 100 colonnes, la set list revient, réduite
    let out = shot(&s, 80, 24);
    assert!(out.contains("Le Phare"), "{out}");
    assert!(out.contains("Ouverture"), "la set list est là : {out}");

    // et le plus petit terminal supporté ne panique pas
    for (w, h) in [(60, 25), (80, 25), (110, 33), (160, 50)] {
        let out = shot(&s, w, h);
        assert!(out.contains("Le Phare"), "{w}×{h} : {out}");
    }
}

/// **`i`** déplie le détail du morceau visé : son Program Change, et la valeur du CC de son de
/// chaque son avec son volume propre (§ 6 ; `regles-interface.md` § 8).
#[test]
fn the_detail_key_shows_pc_and_cc_values() {
    let mut s = staged(concert(), Some((1, 0)));
    // viser le quatrième morceau, celui qui a un volume propre, et déplier. Le curseur part du
    // morceau joué (le deuxième) : deux descentes.
    s.on_key(Key::Down);
    s.on_key(Key::Down);
    assert_eq!(s.set.as_ref().unwrap().cursor, 3, "Marée basse visé");
    let out = shot(&s, 160, 36);
    let cc = s.midi.cc_sound;
    assert!(!out.contains(&format!("CC{cc} 1")), "replié, aucun détail : {out}");
    s.on_key(Key::Char('i'));
    let out = shot(&s, 160, 36);
    assert!(out.contains(&format!("CC{cc} 0")) && out.contains(&format!("CC{cc} 1")), "{out}");
    assert!(out.contains("+2,0 dB"), "le volume propre du son : {out}");
    assert!(out.contains("PC 4"), "{out}");
    // et `i` replie
    s.on_key(Key::Char('i'));
    assert!(!shot(&s, 160, 36).contains(&format!("CC{cc} 1")));
}

/// **Sans set**, l'espace 3 ne laisse pas l'utilisateur devant un écran vide : il dit quoi faire.
#[test]
fn without_a_set_the_space_says_what_to_do() {
    let mut s = with_chain(vec![]);
    s.on_key(Key::Char('3'));
    assert_eq!(s.space, Space::Set);
    let out = shot(&s, 120, 24);
    assert!(out.contains("Aucun set actif"), "{out}");
    assert!(out.contains("L : choisir un set"), "{out}");
}

/// **`L`** : la fenêtre de choix du set, avec `aucun set` et `＋ nouveau set…` (§ 7).
#[test]
fn the_set_picker_lists_sets_and_the_two_special_rows() {
    use crate::browse::state::set::screen::Entry;
    let mut s = staged(concert(), Some((0, 0)));
    s.on_key(Key::Char('L'));
    s.adopt_sets(vec![
        Entry::Set {
            id: "s1".into(),
            stem: "groupe-1".into(),
            name: "Groupe 1 · Live Mairie".into(),
            songs: 6,
            sounds: 9,
            rel: "sets/groupe-1.set.toml".into(),
        },
        Entry::Set {
            id: "s2".into(),
            stem: "trio".into(),
            name: "Trio acoustique".into(),
            songs: 1,
            sounds: 3,
            rel: "sets/trio.set.toml".into(),
        },
    ]);
    let out = shot(&s, 120, 24);
    assert!(out.contains("Choisir le set"), "{out}");
    assert!(out.contains("Groupe 1 · Live Mairie"), "{out}");
    assert!(out.contains("6 morceaux · 9 sons · sets/groupe-1.set.toml"), "{out}");
    assert!(out.contains("— morceaux · 3 sons"), "le show à sons ne compte pas de morceaux : {out}");
    assert!(out.contains("aucun set"), "{out}");
    assert!(out.contains("nouveau set"), "{out}");
    assert!(out.contains("Entrée activer"), "{out}");
}

/// **`run --set` : la scène verrouillée** (§ 9). L'en-tête porte le bandeau `SCÈNE`, le nom du
/// set et la place du morceau joué au lieu des trois espaces — on ne montre pas des espaces qu'on
/// ne peut pas ouvrir —, sans commande, cadenas ni emoji ; le tempo est à droite. La barre du bas
/// ne propose que l'essentiel (`regles-interface.md` § 8), le reste se lit dans l'aide.
#[test]
fn the_locked_stage_shows_its_banner_and_only_its_own_keys() {
    let mut s = staged(concert(), Some((1, 0)));
    s.locked = true;
    let out = shot(&s, 130, 24);
    let head = out.lines().next().unwrap_or_default();
    assert!(head.starts_with(" SCÈNE  Groupe 1 · Live Mairie  2/6"), "{head}");
    assert!(head.trim_end().ends_with("♩ 124"), "le tempo à droite : {head}");
    assert!(!out.contains("namfoop run"), "{out}");
    assert!(!out.contains("🔒"), "aucun emoji : {out}");
    assert!(!out.contains("1 Bibliothèque"), "aucun espace proposé : {out}");
    assert!(!out.contains("2 Chaîne"), "{out}");
    // la vue scène, elle, est entière
    assert!(out.contains("▶ 2 Le Phare") && out.contains("♪ fuzz"), "{out}");
    // la barre du bas : ni L, ni les espaces
    // « PgDn » apparaît aussi dans le cadre du morceau : la barre est la DERNIÈRE de ces lignes
    // la barre tient sur les DEUX dernières lignes
    let lines: Vec<&str> = out.lines().collect();
    let at = lines.iter().rposition(|l| l.contains("PgDn")).expect("la barre du bas");
    let bar = lines[at..].join(" ");
    for entry in ["PgDn/PgUp son", "↑↓ morceau", "Espace battue", "* tap", "k clic", "u accordeur"] {
        assert!(bar.contains(entry), "« {entry} » : {bar}");
    }
    assert!(bar.contains("h aide") && bar.contains("q quitter"), "{bar}");
    assert!(!bar.contains("i détail") && !bar.contains("section"), "dans l'aide seulement : {bar}");
    assert!(!bar.contains("L sets"), "{bar}");
    assert!(!bar.contains("espaces"), "{bar}");

    // une touche refusée ne dit aucune phrase : c'est le bandeau qui s'allume (`said.rs`)
    s.message.clear();
    s.on_key(Key::Char('S'));
    let out = shot(&s, 130, 24);
    assert!(!out.contains("rien ne s'édite"), "{out}");
    assert_eq!(s.message.text(), None);
}

/// Sur scène, `q` ouvre une fenêtre qui ne propose **pas** d'enregistrer : il n'y a rien à
/// enregistrer, et une question à trois branches devant un public est une question de trop.
#[test]
fn leaving_the_locked_stage_asks_a_simple_question() {
    let mut s = staged(concert(), Some((0, 0)));
    s.locked = true;
    s.on_key(Key::Char('q'));
    let out = shot(&s, 130, 24);
    assert!(out.contains("Quitter la scène ?"), "{out}");
    assert!(out.contains("Le set joue."), "{out}");
    assert!(out.contains("quitter la scène") && out.contains("rester"), "{out}");
    assert!(!out.contains("enregistrer"), "rien à enregistrer sur scène : {out}");
}

/// L'aide `h` de la scène dit aussi **ce qu'on ne peut pas faire**, et où aller pour le faire :
/// sinon l'utilisateur cherche la touche qui manque au lieu de jouer.
#[test]
fn the_locked_help_says_where_to_go_to_edit() {
    let mut s = staged(concert(), Some((0, 0)));
    s.locked = true;
    s.on_key(Key::Char('h'));
    let out = shot(&s, 130, 30);
    assert!(out.contains("La scène") && !out.contains("run --set"), "ni cadenas ni commande : {out}");
    assert!(out.contains("Rien ne s'édite ici"), "{out}");
    assert!(out.contains("namfoop browse"), "{out}");
}

// ----------------------------------------------- l'édition (`e`, § 8)

/// Le même état, en édition, le son `at` joué et visé.
fn edited(at: (usize, usize)) -> State {
    let mut s = staged(concert(), Some(at));
    s.on_key(Key::Char('e'));
    s
}

/// **La table pleine largeur** (§ 8) : PC, tempo, sons et volumes de **tous** les morceaux à la
/// fois — c'est ce qui permet de comparer les lignes entre elles. Le prompteur disparaît : on ne
/// lit pas un texte pendant qu'on bâtit une set list.
#[test]
fn the_edition_table_shows_every_song_on_the_whole_width() {
    let s = edited((1, 0));
    let out = shot(&s, 160, 50);
    assert!(out.contains("✎ ÉDITION"), "{out}");
    assert!(out.contains("6 morceaux · 8 sons"), "{out}");
    // les six morceaux, pas seulement celui qu'on joue
    for title in ["Ouverture", "Le Phare", "Néon", "Marée basse", "Sur le fil", "Rappel"] {
        assert!(out.contains(title), "{title} manque : {out}");
    }
    // le PC et le tempo de chaque morceau, les sons et leurs volumes propres
    assert!(out.contains("PC 2") && out.contains("♩124"), "{out}");
    assert!(out.contains("fuzz") && out.contains("clean"), "{out}");
    // le son joué est entre crochets : la couleur ne suffit pas à le dire
    assert!(out.contains("[fuzz]"), "{out}");
    assert!(out.contains("−1,5 dB"), "le volume propre d'un son : {out}");
    assert!(out.contains("+2,0 dB"), "{out}");
    // le rappel des touches, groupé comme l'écran (morceau, puis son) — il vient de la table
    assert!(out.contains("a ajouter") && out.contains("[ ] déplacer"), "{out}");
    assert!(out.contains("Entrée remplacer") && out.contains(", . volume"), "{out}");
    // le prompteur n'est plus là
    assert!(!out.contains("prompteur"), "{out}");
    // rien n'est modifié : pas de ●
    assert!(!out.contains("● non enregistré"), "{out}");
}

/// Sur un **écran de scène étroit** (80×25), la table reste lisible : elle garde ses colonnes et
/// coupe les titres, plutôt que de cacher des morceaux.
#[test]
fn the_edition_table_still_fits_a_narrow_terminal() {
    let mut s = edited((1, 0));
    let out = shot(&s, 80, 25);
    assert!(out.contains("✎ ÉDITION"), "{out}");
    assert!(out.contains("Le Phare") && out.contains("Rappel"), "{out}");
    assert!(out.contains("PC 6"), "{out}");
    // une modification allume le ● : il dit que le fichier n'a pas encore la vérité
    s.on_key(Key::Char('.'));
    let out = shot(&s, 80, 25);
    assert!(out.contains("● non enregistré"), "{out}");
    assert!(out.contains("+0,5 dB"), "{out}");
}

/// Les **trois fenêtres** de l'édition : la saisie, la liste des presets, la confirmation de `X`.
/// Chacune dit ce que valident et annulent ses deux touches.
#[test]
fn the_three_edition_windows_say_what_they_do() {
    // une saisie (`r` renomme), pré-remplie
    let mut s = edited((1, 0));
    s.on_key(Key::Char('r'));
    let out = shot(&s, 120, 30);
    assert!(out.contains("✎ saisie") && out.contains("titre"), "{out}");
    assert!(out.contains("Le Phare"), "la valeur actuelle est proposée : {out}");
    assert!(out.contains("Entrée valider") && out.contains("Échap annuler"), "{out}");

    // la liste des presets (`Entrée` remplace) : ↑↓ y **essaient**
    let mut s = edited((1, 0));
    s.on_key(Key::Enter);
    let out = shot(&s, 120, 30);
    assert!(out.contains("remplacer le preset du son"), "{out}");
    assert!(out.contains("↑↓ essayer (on l'entend)"), "{out}");
    assert!(out.contains("Entrée garder"), "{out}");

    // la confirmation de `X` : elle nomme le morceau qu'on va perdre
    let mut s = edited((1, 0));
    s.on_key(Key::Char('X'));
    let out = shot(&s, 120, 30);
    assert!(out.contains("Retirer « Le Phare » du set ?"), "{out}");
    assert!(out.contains("X confirmer"), "{out}");
}

/// Un set **tout juste créé** (`L` › « ＋ nouveau set… ») : la table dit quoi faire au lieu de
/// montrer un cadre vide, et la saisie du nom est ouverte.
#[test]
fn a_brand_new_set_asks_for_its_name_then_shows_an_empty_table() {
    let mut s = staged(concert(), Some((0, 0)));
    s.new_set();
    let out = shot(&s, 120, 30);
    assert!(out.contains("nom du set"), "{out}");
    s.on_key(Key::Char('T'));
    s.on_key(Key::Enter);
    let out = shot(&s, 120, 30);
    assert!(out.contains("✎ ÉDITION — T"), "{out}");
    assert!(out.contains("0 morceau"), "{out}");
    assert!(out.contains("a ajoute un premier morceau"), "{out}");
}

// ------------------------------------------------- le prompteur (§ 10)

/// Le texte de « Le Phare » : trois sections, des accords, une cue, et deux sections liées à un son.
const CHO: &str = "{title: Le Phare}\n{tempo: 124}\n{time: 4/4}\n\
    {start_of_verse: Couplet 1}\n{x_namfoop_sound: fuzz}\n{x_namfoop_bars: 8}\n\
    [Am]Le phare tourne [F]encore\nEt la mer se tait\n{end_of_verse}\n\
    {start_of_chorus: Refrain}\n{x_namfoop_sound: clean}\n{x_namfoop_bars: 16}\n{time: 6/8}\n\
    {comment: monte le son}\n[G]Tout casse\n{end_of_chorus}\n\
    {start_of_verse: Couplet 2}\n{x_namfoop_sound: fuzz}\nAu loin\n{end_of_verse}\n";

/// Le même état, le prompteur du morceau joué lu.
fn with_prompt(at: (usize, usize)) -> State {
    use crate::browse::state::set::prompt::Loaded;
    let mut spec = concert();
    spec.base = std::path::PathBuf::from("/x/sets");
    spec.songs[1].prompt = Some(std::path::PathBuf::from("prompts/le-phare.cho"));
    let mut s = staged(spec, None);
    s.adopt_prompts(vec![(
        std::path::PathBuf::from("/x/sets/prompts/le-phare.cho"),
        Loaded::Ok(library::prompt::Prompt::parse(CHO)),
    )]);
    s.play_set_sound(at);
    s
}

/// **Le texte à côté du son** : sections étiquetées, accords au-dessus des paroles, cue en jaune,
/// et la section liée au son joué est celle qui est marquée.
#[test]
fn the_prompter_shows_the_text_of_the_song_being_played() {
    // le son 1 est « fuzz » : la section qui lui est liée est le Couplet 1
    let s = with_prompt((1, 0));
    let out = shot(&s, 160, 40);
    assert!(out.contains("▶ COUPLET 1"), "la section courante est marquée : {out}");
    assert!(out.contains("8 mes."), "sa durée en mesures : {out}");
    assert!(out.contains("→ fuzz"), "le son auquel elle est liée : {out}");
    assert!(out.contains("Am"), "les accords : {out}");
    assert!(out.contains("Le phare tourne encore"), "les paroles, sans leurs accords : {out}");
    assert!(out.contains("monte le son"), "la cue du refrain : {out}");
    assert!(out.contains("REFRAIN") && out.contains("COUPLET 2"), "les sections suivantes : {out}");
    // la mesure ne se dit que là où elle CHANGE : 6/8 au refrain, rien aux couplets
    assert!(out.contains("6/8"), "{out}");

    // sur le son « clean », c'est le refrain qui est marqué — sans que rien ne soit retapé
    let s = with_prompt((1, 1));
    let out = shot(&s, 160, 40);
    assert!(out.contains("▶ REFRAIN"), "{out}");
    assert!(!out.contains("▶ COUPLET 1"), "{out}");
}

/// Sur un **écran de scène étroit** (80×25), le prompteur garde ses sections et ses paroles : les
/// accords repassent dans le texte s'ils ne tiennent pas au-dessus.
#[test]
fn the_prompter_fits_a_narrow_terminal() {
    let s = with_prompt((1, 0));
    let out = shot(&s, 80, 25);
    assert!(out.contains("▶ COUPLET 1"), "{out}");
    assert!(out.contains("Le phare tourne") || out.contains("[Am]Le phare"), "{out}");
}

/// **Un morceau sans prompteur** ne laisse pas un cadre vide : il dit `Pas de prompteur`, sans la
/// touche qui l'écrit — la barre et l'aide la donnent —, sur scène comme dans l'espace Set.
#[test]
fn a_song_without_a_prompt_says_so() {
    let mut s = staged(concert(), Some((0, 0)));
    for locked in [false, true] {
        s.locked = locked;
        let out = shot(&s, 120, 24);
        assert!(out.contains("Pas de prompteur"), "{out}");
        assert!(!out.contains("ton éditeur") && !out.contains(".cho"), "aucune consigne : {out}");
    }
}

/// Un prompteur **illisible** le dit dans le cadre, en jaune, et le concert continue : jamais
/// d'erreur bloquante (§ 10).
#[test]
fn an_unreadable_prompt_is_said_in_the_frame() {
    use crate::browse::state::set::prompt::Loaded;
    let mut spec = concert();
    spec.base = std::path::PathBuf::from("/x/sets");
    spec.songs[1].prompt = Some(std::path::PathBuf::from("prompts/le-phare.cho"));
    let mut s = staged(spec, None);
    s.adopt_prompts(vec![(
        std::path::PathBuf::from("/x/sets/prompts/le-phare.cho"),
        Loaded::Failed("prompteur /x/sets/prompts/le-phare.cho : No such file".into()),
    )]);
    s.play_set_sound((1, 0));
    let out = shot(&s, 120, 24);
    assert!(out.contains("No such file"), "{out}");
    assert!(out.contains("▶ 2 Le Phare"), "le reste de l'écran est intact : {out}");
}

/// La barre du bas de l'espace Set annonce les touches du prompteur et `t` ; celle de la scène
/// les laisse à l'aide (`regles-interface.md` § 8), et `t` n'y existe pas.
#[test]
fn the_prompt_keys_are_announced() {
    let s = with_prompt((1, 0));
    let out = shot(&s, 160, 24);
    // la barre tient sur les DEUX dernières lignes
    let lines: Vec<&str> = out.lines().collect();
    let at = lines.iter().rposition(|l| l.contains("PgDn")).expect("la barre du bas");
    let bar = lines[at..].join(" ");
    assert!(bar.contains("Fin/Début section"), "{bar}");
    assert!(bar.contains("t prompteur"), "{bar}");
    let mut s = with_prompt((1, 0));
    s.locked = true;
    let out = shot(&s, 160, 24);
    // la barre tient sur les DEUX dernières lignes
    let lines: Vec<&str> = out.lines().collect();
    let at = lines.iter().rposition(|l| l.contains("PgDn")).expect("la barre du bas");
    let bar = lines[at..].join(" ");
    assert!(!bar.contains("Fin/Début section"), "dans l'aide seulement : {bar}");
    assert!(!bar.contains("t prompteur"), "rien ne s'édite sur scène : {bar}");
}

// ------------------------------------------------------------------ l'accordeur

fn reading(midi: i32, cents: f32) -> Option<dsp::pitch::Reading> {
    Some(dsp::pitch::Reading { freq_hz: 0.0, midi, cents, clarity: 1.0 })
}

/// **Sur scène, l'accordeur prend la colonne du prompteur** (`docs/design/accordeur.md` § 4) : la
/// set list reste à gauche, le morceau suivant sous l'accordeur, le bandeau dans l'en-tête.
#[test]
fn the_tuner_takes_the_prompter_column_on_stage() {
    for (w, h) in [(80, 25), (160, 50)] {
        let mut s = staged(concert(), Some((1, 0)));
        s.on_key(Key::Char('u'));
        s.tuner_reading(reading(39, 7.0)); // E♭2, +7 cents
        let out = shot(&s, w, h);
        assert!(out.contains("BASSE COUPÉE"), "{w}×{h} : le bandeau\n{out}");
        assert!(out.contains("ACCORDEUR"), "{w}×{h}\n{out}");
        assert!(out.contains("▶ 2 Le Phare"), "{w}×{h} : la set list reste\n{out}");
        assert!(out.contains("ensuite (→) : 3 · Néon"), "{w}×{h} : le morceau suivant\n{out}");
        assert!(out.contains("+7 cents") && out.contains("▼ descends"), "{w}×{h}\n{out}");
        assert!(out.contains("octave 2"), "{w}×{h} : la note en grand\n{out}");
        assert!(out.contains("basse coupée · ni traitée ni en DI"), "{w}×{h} : l'écoute\n{out}");
        assert!(out.contains("u/Échap rendre le son"), "{w}×{h} : la barre\n{out}");
    }
}

/// Ailleurs, une fenêtre centrée ; juste à ±3 cents, et `joue une corde` sans lecture.
#[test]
fn the_tuner_is_a_window_in_the_chain() {
    let mut s = with_chain(vec![]);
    s.on_key(Key::Char('u'));
    let out = shot(&s, 100, 30);
    assert!(out.contains("ACCORDEUR") && out.contains("joue une corde"), "{out}");
    s.tuner_reading(reading(28, -2.0));
    let out = shot(&s, 100, 30);
    assert!(out.contains("✓ juste") && out.contains("−2 cents"), "{out}");
    // un terminal bas : la note sur une ligne
    let out = shot(&s, 80, 16);
    assert!(out.contains("E1"), "{out}");
    // le son rendu : le bandeau vert, plus d'accordeur
    s.on_key(Key::Char('u'));
    let out = shot(&s, 100, 30);
    assert!(out.contains("SON RENDU") && !out.contains("ACCORDEUR"), "{out}");
}

/// **Seul l'accordeur s'allume** (§ 7) : avec la basse coupée, aucune cellule ne garde une couleur
/// d'espace — ni le vert de la scène, ni le cyan de la Chaîne, ni le magenta de la Bibliothèque.
#[test]
fn behind_the_tuner_everything_is_grey() {
    use crate::theme;
    use ratatui::style::Color;
    let colors = |s: &State| -> Vec<Color> {
        let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(160, 50)).unwrap();
        t.draw(|f| render(s, &Status::default(), f)).unwrap();
        t.backend().buffer().content.iter().flat_map(|c| [c.fg, c.bg]).collect()
    };
    theme::with_palette(theme::Palette::Exact, || {
        let mut s = staged(concert(), Some((1, 0)));
        assert!(colors(&s).contains(&theme::set()), "sans coupure, la scène est verte");
        s.on_key(Key::Char('u'));
        let c = colors(&s);
        for (name, accent) in
            [("Set", theme::set()), ("Chaîne", theme::chain()), ("Bibliothèque", theme::library())]
        {
            assert!(!c.contains(&accent), "une cellule garde la couleur de l'espace {name}");
        }
        assert!(c.contains(&theme::cut()), "le violet de la basse coupée");
    });
}

/// **Jamais muet au début d'un titre** (§ 1, règle 3) : changer de son ou de morceau rend le son,
/// et c'est le bandeau qui le dit, la ligne reste vide — sur scène comme dans l'espace Set ; une
/// touche qui ne change rien au son le laisse coupé.
#[test]
fn changing_sound_or_song_gives_the_sound_back() {
    for locked in [false, true] {
        let gestures: [(&str, Key); 4] =
            [("PgDn", Key::PageDown), ("PgUp", Key::PageUp), ("→", Key::Right), ("←", Key::Left)];
        for (what, key) in gestures {
            let mut s = staged(concert(), Some((1, 1)));
            s.locked = locked;
            s.on_key(Key::Char('u'));
            assert!(s.bass_cut());
            s.on_key(key);
            assert!(!s.bass_cut(), "{what} (verrou {locked}) rend le son");
            assert!(s.sound_back(), "{what} : le bandeau « son rendu »");
            assert_eq!(s.message.text(), None, "{what} : la ligne ne redit pas le bandeau");
        }
        // `Entrée` sur un morceau visé
        let mut s = staged(concert(), Some((1, 0)));
        s.locked = locked;
        s.on_key(Key::Char('u'));
        s.on_key(Key::Down);
        assert!(s.bass_cut(), "viser n'est pas jouer : la basse reste coupée");
        s.on_key(Key::Enter);
        assert!(!s.bass_cut(), "Entrée joue le morceau, et rend le son");
        // une touche qui ne change pas le son
        let mut s = staged(concert(), Some((1, 0)));
        s.locked = locked;
        s.on_key(Key::Char('u'));
        s.on_key(Key::Char('i'));
        s.on_key(Key::Char('k'));
        assert!(s.bass_cut(), "i et k ne rendent pas le son");
    }
}
