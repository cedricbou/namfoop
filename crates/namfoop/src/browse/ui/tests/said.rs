//! **Ce que l'écran répond, là où l'on regarde** (`docs/design/regles-interface.md` § 4 et § 8,
//! ADR 0015) : l'éclat sur le son, le morceau, le curseur ou le bandeau, le signe gardé, et la
//! ligne du bas. Les couleurs se lisent dans le tampon : le texte seul ne dit pas un aplat.

use super::super::super::state::State;
use super::super::render;
use super::super::Status;
use super::set::{concert, staged};
use crate::browse::state::set::prompt::Loaded;
use library::prompt::Prompt;

/// Un prompteur en grille, à sections.
const GRID_PHARE: &str = include_str!("../../../../../library/src/fixtures/le-phare-grille.cho");
use crate::notice::{Target, Tone, ERROR_MIN_MS, FLASH_MS};
use crate::theme;
use crate::tui::Key;
use ratatui::buffer::Buffer;
use ratatui::style::Color;

fn draw(s: &State, w: u16, h: u16) -> Buffer {
    let mut t = ratatui::Terminal::new(ratatui::backend::TestBackend::new(w, h)).unwrap();
    t.draw(|f| render(s, &Status::default(), f)).unwrap();
    t.backend().buffer().clone()
}

fn row(buf: &Buffer, y: u16) -> String {
    (0..buf.area.width).map(|x| buf[(x, y)].symbol()).collect()
}

/// Le fond de la première cellule de `needle`, cherché ligne par ligne. Les textes cherchés ne
/// suivent aucun caractère large : l'indice du caractère est celui de la cellule.
fn bg_of(buf: &Buffer, needle: &str) -> Color {
    for y in 0..buf.area.height {
        let line = row(buf, y);
        if let Some(at) = line.find(needle) {
            let x = line[..at].chars().count() as u16;
            return buf[(x, y)].bg;
        }
    }
    panic!(
        "« {needle} » n'est pas à l'écran :\n{}",
        (0..buf.area.height).map(|y| row(buf, y) + "\n").collect::<String>()
    );
}

/// La ligne du son `k` du morceau joué, « Le Phare » : sous la ligne de son morceau.
fn sound_row(buf: &Buffer, k: u16) -> String {
    // la ligne de la set list, pas le titre du cadre, qui nomme aussi le morceau joué
    let song = (0..buf.area.height)
        .find(|y| row(buf, *y).starts_with('│') && row(buf, *y).contains("2 Le Phare"))
        .expect("le morceau joué");
    row(buf, song + 1 + k)
}

/// La ligne de message : la dernière au-dessus des deux lignes de la barre.
fn message_line(buf: &Buffer) -> String {
    row(buf, buf.area.height - 3).trim().to_string()
}

/// La scène : le concert de six morceaux, « Le Phare » joué sur son premier son.
fn stage() -> State {
    let mut s = staged(concert(), Some((1, 0)));
    s.locked = true;
    s.message.clear();
    s
}

/// La même, dont le second son du morceau joué n'a pas de preset dans la bibliothèque.
fn stage_with_a_missing_sound() -> State {
    let mut spec = concert();
    spec.songs[1].sounds[1].preset = "SVT clair".into();
    let mut s = staged(spec, Some((1, 0)));
    s.locked = true;
    s.message.clear();
    s
}

/// Le temps passe d'un tiers de seconde : l'éclat se retire.
fn after_the_flash(s: &mut State) {
    let now = s.now();
    s.tick(now + FLASH_MS);
}

/// Changer de son : le son qui sonne s'allume un instant, et la ligne du bas reste vide.
#[test]
fn changing_sound_lights_the_sound_and_says_nothing() {
    let mut s = stage();
    s.on_key(Key::PageDown);
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, "♪ clean"), theme::flash_plain(), "le son qui sonne, en aplat blanc");
    assert_eq!(message_line(&buf), "", "aucun texte");
    after_the_flash(&mut s);
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, "♪ clean"), theme::set(), "puis son aplat vert de son joué");
}

/// Changer de morceau : c'est la ligne du morceau joué qui s'allume.
#[test]
fn changing_song_lights_the_song() {
    let mut s = stage();
    s.on_key(Key::Right);
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, "▶ 3 Néon"), theme::flash_plain());
    assert_eq!(message_line(&buf), "");
    after_the_flash(&mut s);
    assert_eq!(bg_of(&draw(&s, 130, 24), "▶ 3 Néon"), theme::inherit(), "retiré net");
}

/// Buter au bout du set : le curseur s'allume un instant, sans phrase.
#[test]
fn the_end_of_the_set_lights_the_cursor() {
    let mut s = staged(concert(), Some((5, 0)));
    s.locked = true;
    for key in [Key::PageDown, Key::Right, Key::Down] {
        s.message.clear();
        s.on_key(key);
        let buf = draw(&s, 130, 24);
        assert_eq!(bg_of(&buf, "▶ 6 Rappel"), theme::flash_plain(), "{key:?}");
        assert_eq!(message_line(&buf), "", "{key:?} : aucun texte");
        assert_eq!(s.set.as_ref().unwrap().at, Some((5, 0)), "{key:?} : rien n'a changé");
    }
}

/// Une touche qui n'existe pas sur scène : le bandeau `SCÈNE` s'allume, sans phrase, puis
/// retrouve son aplat vert.
#[test]
fn a_refused_key_lights_the_stage_banner() {
    let mut s = stage();
    assert_eq!(bg_of(&draw(&s, 130, 24), " SCÈNE "), theme::set(), "au repos, en aplat vert");
    s.on_key(Key::Char('S'));
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, " SCÈNE "), theme::flash_plain(), "allumé en blanc");
    assert_eq!(message_line(&buf), "", "aucun texte");
    assert!(s.naming.is_none(), "et rien ne s'est ouvert");
    after_the_flash(&mut s);
    assert_eq!(bg_of(&draw(&s, 130, 24), " SCÈNE "), theme::set());
}

/// Un son dont le preset manque : il s'allume en ambre et garde son « ! », la ligne le dit
/// jusqu'au geste suivant.
#[test]
fn a_missing_sound_is_amber_and_keeps_its_mark() {
    let mut s = stage_with_a_missing_sound();
    assert!(sound_row(&draw(&s, 130, 24), 1).contains("       SVT clair"), "au repos, un son comme un autre");
    s.play_set_sound((1, 1));
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, "! SVT clair  "), theme::warn(), "le son, en aplat ambre");
    assert_eq!(message_line(&buf), "! SVT clair introuvable");
    assert_eq!(bg_of(&buf, "! SVT clair introuvable"), theme::warn(), "la ligne arrive en aplat");
    assert!(sound_row(&buf, 0).contains("♪ fuzz"), "le son joué n'a pas changé");
    after_the_flash(&mut s);
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, "! SVT clair  "), theme::inherit(), "l'aplat se retire");
    assert!(sound_row(&buf, 1).contains("! SVT clair"), "le son garde son « ! »");
    assert_eq!(message_line(&buf), "! SVT clair introuvable", "et la ligne reste");
    // le geste suivant efface la ligne et le signe
    s.on_key(Key::Char('i'));
    let buf = draw(&s, 130, 24);
    assert!(sound_row(&buf, 1).contains("       SVT clair"), "{}", sound_row(&buf, 1));
    assert_eq!(message_line(&buf), "");
}

/// Un son qui ne se charge pas : il s'allume en rouge et garde son « ✕ » ; la ligne dit ce qui a
/// échoué et ce qui sonne encore, quatre secondes au moins.
#[test]
fn a_sound_that_does_not_load_is_red_and_keeps_its_mark() {
    let mut s = stage();
    s.sound_installed();
    s.on_key(Key::PageDown);
    assert!(s.sound_not_loaded());
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, "✕ clean"), theme::error(), "le son, en aplat rouge");
    assert_eq!(message_line(&buf), "✕ clean non chargé · fuzz gardé");
    // un geste avant quatre secondes ne l'efface pas
    s.tick(ERROR_MIN_MS - 1);
    s.on_key(Key::Char('i'));
    let buf = draw(&s, 130, 24);
    assert_eq!(message_line(&buf), "✕ clean non chargé · fuzz gardé");
    assert_eq!(bg_of(&buf, "✕ clean"), theme::inherit(), "sans aplat, mais toujours marqué");
    // après, le geste suivant l'efface
    s.tick(ERROR_MIN_MS);
    s.on_key(Key::Char('i'));
    let buf = draw(&s, 130, 24);
    assert_eq!(message_line(&buf), "");
    assert!(sound_row(&buf, 1).contains("♪ clean"), "{}", sound_row(&buf, 1));
}

/// Les cibles de la liste fermée, chacune par un exemple que la scène porte. Le `match` est
/// exhaustif : une cible ajoutée ne compile pas sans entrer ici.
fn declared() -> Vec<Target> {
    let all = vec![
        Target::Cursor,
        Target::Line,
        Target::Screen,
        Target::Mode,
        Target::Sound(1, 0),
        Target::Song(1),
        Target::Tempo,
        Target::Click,
        Target::Beat,
        Target::Section,
        Target::Switch(2),
        Target::Key(Key::Char('q')),
        Target::Space(1),
        Target::Block(0),
        Target::BranchBlock(1, 1, 0),
        Target::Branch(1, 1),
        Target::Split(1),
        Target::Value,
        Target::Volume,
        Target::Preset,
        Target::Filter,
        Target::Empty,
        Target::Title,
        Target::Row(0),
    ];
    for t in &all {
        match t {
            Target::Cursor
            | Target::Line
            | Target::Screen
            | Target::Mode
            | Target::Sound(..)
            | Target::Song(_)
            | Target::Tempo
            | Target::Click
            | Target::Beat
            | Target::Section
            | Target::Switch(_)
            | Target::Key(_)
            | Target::Space(_)
            | Target::Block(_)
            | Target::BranchBlock(..)
            | Target::Branch(..)
            | Target::Split(_)
            | Target::Value
            | Target::Volume
            | Target::Preset
            | Target::Filter
            | Target::Empty
            | Target::Title
            | Target::Row(_) => {}
        }
    }
    all
}

/// La scène telle qu'une cible s'y montre : un prompteur pour la section, un pédalier entendu
/// pour la case d'un switch, l'espace Set de `browse` pour le nom d'un espace dans l'en-tête.
fn stage_for(target: Target) -> State {
    match target {
        Target::Section => {
            let mut spec = concert();
            spec.base = std::path::PathBuf::from("/x/sets");
            spec.songs[1].prompt = Some("prompts/le-phare.cho".into());
            let mut s = staged(spec, Some((1, 0)));
            s.adopt_prompts(vec![(
                std::path::PathBuf::from("/x/sets/prompts/le-phare.cho"),
                Loaded::Ok(Prompt::parse(GRID_PHARE)),
            )]);
            s.locked = true;
            s.message.clear();
            s
        }
        Target::Switch(_) => {
            let mut s = stage();
            s.pedal.seen = true;
            s
        }
        Target::Space(_) => {
            let mut s = stage();
            s.locked = false;
            s
        }
        Target::Block(_)
        | Target::BranchBlock(..)
        | Target::Branch(..)
        | Target::Split(_)
        | Target::Value
        | Target::Volume
        | Target::Preset
        | Target::Filter
        | Target::Empty
        | Target::Title
        | Target::Row(_) => super::chain_said::chain_for(target),
        _ => stage(),
    }
}

/// Les cibles qu'aucune cellule de l'écran ne montre allumée : un message qui les viserait ne
/// s'annoncerait nulle part.
fn unlit(build: fn(Target) -> State, targets: &[Target], w: u16, h: u16) -> Vec<Target> {
    let amber = |buf: &Buffer| buf.content.iter().filter(|c| c.bg == theme::warn()).count();
    targets
        .iter()
        .copied()
        .filter(|target| {
            let mut s = build(*target);
            let rest = amber(&draw(&s, w, h));
            match target {
                // la ligne du bas ne s'allume qu'avec une ligne à faire arriver
                Target::Line => {
                    let said =
                        crate::browse::state::set::says::Says::SoundMissing { sound: "SVT clair".into() };
                    s.message.say(Tone::Warn, *target, &said, s.now());
                }
                _ => s.message.flash(Tone::Warn, *target, s.now()),
            }
            amber(&draw(&s, w, h)) == rest
        })
        .collect()
}

/// **Chaque cible déclarée est allumée par au moins un écran**, comme une touche annoncée doit
/// avoir un propriétaire : sur l'écran large comme sur l'écran étroit, où la set list se replie.
#[test]
fn every_declared_target_is_lit_by_the_stage() {
    for (w, h) in [(130, 24), (60, 24)] {
        assert_eq!(unlit(stage_for, &declared(), w, h), Vec::<Target>::new(), "{w} colonnes");
    }
    // fautif : un son que l'écran ne porte pas ne s'allume nulle part
    assert_eq!(unlit(stage_for, &[Target::Sound(7, 7), Target::Song(1)], 130, 24), [Target::Sound(7, 7)]);
}

/// Le tour de l'écran : toutes les cellules du bord, et seulement elles.
#[test]
fn the_screen_target_lights_the_edge_of_the_screen() {
    let mut s = stage();
    s.message.flash(Tone::Error, Target::Screen, s.now());
    let buf = draw(&s, 80, 24);
    for (x, y) in [(0, 0), (79, 0), (0, 23), (79, 23), (40, 0), (0, 12), (79, 12), (40, 23)] {
        assert_eq!(buf[(x, y)].bg, theme::error(), "({x}, {y})");
    }
    assert_ne!(buf[(40, 12)].bg, theme::error(), "l'intérieur n'est pas touché");
}

/// L'espace Set répond comme la scène : la même vue de jeu, les mêmes éclats.
#[test]
fn the_set_space_answers_like_the_stage() {
    let mut s = staged(concert(), Some((5, 0)));
    s.message.clear();
    s.on_key(Key::PageDown);
    let buf = draw(&s, 130, 24);
    assert_eq!(message_line(&buf), "", "aucune phrase");
    assert_eq!(bg_of(&buf, "▶ 6 Rappel"), theme::flash_plain(), "le curseur s'allume");
    after_the_flash(&mut s);
    s.on_key(Key::PageUp);
    let buf = draw(&s, 130, 24);
    assert_eq!(message_line(&buf), "");
    assert_eq!(bg_of(&buf, "♪ fuzz"), theme::flash_plain(), "le son qui sonne s'allume");
}

/// Le tempo, le clic et la battue : l'éclat sur leur signal, sans phrase ; un clic sans sortie
/// garde `! clic` dans l'en-tête, et la ligne le dit jusqu'au geste suivant.
#[test]
fn tap_click_and_beat_light_their_signal() {
    let mut s = stage();
    s.on_key(Key::Char('*'));
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, "♩ "), theme::flash_plain(), "le tempo s'allume");
    assert_eq!(message_line(&buf), "");
    after_the_flash(&mut s);
    s.metronome_routed = true;
    s.on_key(Key::Char('k'));
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, "clic"), theme::flash_plain(), "clic paraît, allumé");
    assert_eq!(message_line(&buf), "");
    after_the_flash(&mut s);
    s.on_key(Key::Char('k'));
    assert_eq!(bg_of(&draw(&s, 130, 24), "clic"), theme::flash_plain(), "éteint : le temps de l'éclat");
    after_the_flash(&mut s);
    assert!(!row(&draw(&s, 130, 24), 0).contains("clic"), "puis s'efface");
    s.metronome_routed = false;
    s.on_key(Key::Char('k'));
    let buf = draw(&s, 130, 24);
    assert_eq!(message_line(&buf), "! Aucune sortie pour le clic");
    assert_eq!(bg_of(&buf, "! clic"), theme::warn(), "le clic, en aplat ambre");
    after_the_flash(&mut s);
    s.on_key(Key::Char(' '));
    let buf = draw(&s, 130, 24);
    assert_eq!(bg_of(&buf, "⏵"), theme::flash_plain(), "la battue part : ⏵ s'allume");
    assert_eq!(message_line(&buf), "", "le geste suivant efface le refus du clic");
}

/// **Dans les trois espaces, un geste sans effet allume ce qui le débloque** : `Échap` sans rien
/// à fermer allume `q quitter` dans la barre, la touche de l'espace où l'on est déjà allume son nom
/// dans l'en-tête. La ligne du bas reste vide, et l'éclat se retire.
#[test]
fn escape_and_the_current_space_light_what_answers_them() {
    let mut s = staged(concert(), Some((1, 0)));
    for (key, badge) in [('1', " 1 Bibliothèque "), ('2', " 2 Chaîne"), ('3', " 3 Set")] {
        s.on_key(Key::Char(key));
        after_the_flash(&mut s);
        let rest = draw(&s, 130, 24);
        let (bar_rest, badge_rest) = (bg_of(&rest, "q quitter"), bg_of(&rest, badge));

        s.on_key(Key::Esc);
        let buf = draw(&s, 130, 24);
        assert_eq!(bg_of(&buf, "q quitter"), theme::flash_plain(), "{key} : Échap allume `q quitter`");
        assert_eq!(message_line(&buf), "", "{key} : sans phrase");
        after_the_flash(&mut s);
        assert_eq!(bg_of(&draw(&s, 130, 24), "q quitter"), bar_rest, "{key} : l'éclat se retire");

        s.on_key(Key::Char(key));
        let buf = draw(&s, 130, 24);
        assert_eq!(bg_of(&buf, badge), theme::flash_plain(), "{key} : l'espace où l'on est s'allume");
        assert_eq!(message_line(&buf), "", "{key} : sans phrase");
        after_the_flash(&mut s);
        assert_eq!(bg_of(&draw(&s, 130, 24), badge), badge_rest, "{key} : l'éclat se retire");
    }
}
