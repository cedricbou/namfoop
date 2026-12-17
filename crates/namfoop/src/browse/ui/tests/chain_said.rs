//! **Ce que la Chaîne répond, là où l'on regarde** (`docs/design/regles-interface.md` § 14) : un
//! geste d'édition allume ce qui a changé, un geste sans effet ce qui l'explique — le `◆`, une entrée
//! grise de la barre, la ligne d'un écran vide —, et seuls un retrait, un refus et un enregistrement
//! gardent une ligne. Les couleurs se lisent dans le tampon.

use super::super::super::state::chain::{Block, Cursor, Leaf, Mode, Split};
use super::super::super::state::tests::{branch, fx, fx_block, with_chain};
use super::super::super::state::State;
use super::super::render;
use super::super::Status;
use crate::notice::{Target, FLASH_MS};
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

fn text(buf: &Buffer) -> String {
    (0..buf.area.height).map(|y| row(buf, y) + "\n").collect()
}

/// Le fond de la première cellule de `needle`, cherché ligne par ligne.
fn bg_of(buf: &Buffer, needle: &str) -> Color {
    for y in 0..buf.area.height {
        let line = row(buf, y);
        if let Some(at) = line.find(needle) {
            let x = line[..at].chars().count() as u16;
            return buf[(x, y)].bg;
        }
    }
    panic!("« {needle} » n'est pas à l'écran :\n{}", text(buf));
}

/// La ligne de message : la dernière au-dessus des deux lignes de la barre.
fn message_line(buf: &Buffer) -> String {
    row(buf, buf.area.height - 3).trim().to_string()
}

/// Une chaîne courte, qui tient à 60 colonnes : un gain, puis un parallèle en copie dont la seconde
/// branche porte un passe-bas.
fn short_chain() -> State {
    let mut s = with_chain(vec![
        fx_block("gain"),
        Block::Split(Split {
            mode: Mode::Copy,
            freqs: vec![],
            branches: vec![branch("a", 0.0, vec![]), branch("b", 0.0, vec![fx("lpf")])],
        }),
    ]);
    s.show_meters = false;
    s.mark_start();
    s.message.clear();
    s
}

/// La Chaîne telle qu'une de ses cibles s'y montre : les réglages pour la valeur, le catalogue pour
/// le filtre, le sélecteur pour son titre, la banque pour une ligne, la chaîne vide pour sa ligne.
pub(super) fn chain_for(target: Target) -> State {
    let mut s = match target {
        Target::Empty => with_chain(Vec::new()),
        Target::Title => {
            let mut s = with_chain(vec![Block::Leaf(Leaf::Nam { model: Some(1), on: true })]);
            s.on_key(Key::Enter);
            s
        }
        _ => short_chain(),
    };
    match target {
        Target::Value => drop(s.on_key(Key::Enter)),
        Target::Filter => drop(s.on_key(Key::Char('a'))),
        Target::Row(_) => {
            let spec = s.to_preset("Ampli");
            s.adopt_presets(vec![("p1".into(), "Ampli".into(), "/x/a.preset.toml".into(), spec)]);
            s.on_key(Key::Char('P'));
        }
        _ => {}
    }
    s.message.clear();
    s
}

fn after_the_flash(s: &mut State) {
    let now = s.now();
    s.tick(now + FLASH_MS);
}

/// Retirer un bloc : il disparaît, la ligne le nomme deux secondes. Le seul geste d'édition qui
/// garde un texte : ce qui est retiré ne peut pas s'allumer.
#[test]
fn removing_a_block_says_it_on_the_line() {
    let mut s = short_chain();
    s.on_key(Key::Char('x'));
    let buf = draw(&s, 111, 30);
    assert_eq!(message_line(&buf), "Gain retiré");
    assert!(!text(&buf).contains("gain ─"), "{}", text(&buf));
}

/// Couper un bloc : il passe en barré gris et s'allume un instant, sans texte.
#[test]
fn cutting_a_block_lights_it_without_a_word() {
    let mut s = short_chain();
    s.on_key(Key::Char('b'));
    let buf = draw(&s, 111, 30);
    assert_eq!(bg_of(&buf, "gain"), theme::flash_plain(), "le bloc s'allume");
    assert_eq!(message_line(&buf), "");
    after_the_flash(&mut s);
    assert_eq!(bg_of(&draw(&s, 111, 30), "gain"), theme::key(), "puis le curseur revient");
}

/// Une touche de branche hors d'un parallèle : `+ branche`, gris dans la barre, s'allume.
#[test]
fn a_branch_key_outside_a_parallel_lights_its_grey_entry() {
    let mut s = short_chain();
    assert_eq!(bg_of(&draw(&s, 111, 30), "+ branche"), theme::inherit(), "au repos");
    s.on_key(Key::Char('+'));
    let buf = draw(&s, 111, 30);
    assert_eq!(bg_of(&buf, "+ branche"), theme::flash_plain());
    assert_eq!(message_line(&buf), "");
    assert_eq!(s.fx.chain.split_at(1).map(|x| x.branches.len()), Some(2), "rien n'a changé");
}

/// Rendre une branche muette : son en-tête s'allume et porte `muet`.
#[test]
fn muting_a_branch_lights_its_header_and_names_it() {
    let mut s = short_chain();
    s.fx.cursor = Cursor::Header { top: 1, b: 1 };
    s.on_key(Key::Char('m'));
    let buf = draw(&s, 111, 30);
    assert_eq!(bg_of(&buf, "b muet"), theme::flash_plain());
    assert_eq!(message_line(&buf), "");
}

/// Un parallèle dans un parallèle : le curseur s'allume en ambre et garde `!`, la ligne le dit
/// jusqu'au geste suivant.
#[test]
fn a_parallel_inside_a_parallel_is_refused_on_the_cursor() {
    let mut s = short_chain();
    s.fx.cursor = Cursor::Block { top: 1, b: 1, j: 0 };
    s.on_key(Key::Char('s'));
    let buf = draw(&s, 111, 30);
    assert_eq!(message_line(&buf), "! Un seul niveau de parallèle");
    assert_eq!(bg_of(&buf, "! lpf"), theme::warn(), "le curseur, en aplat ambre");
    after_the_flash(&mut s);
    assert!(text(&draw(&s, 111, 30)).contains("! lpf"), "il garde son « ! »");
}

/// Le volume du preset : la valeur s'allume dans le coin du synoptique ; en butée, sans changer.
#[test]
fn the_preset_volume_lights_its_value_in_the_corner() {
    let mut s = short_chain();
    s.on_key(Key::Char('.'));
    let buf = draw(&s, 111, 30);
    assert_eq!(bg_of(&buf, "volume +1 dB"), theme::flash_plain());
    assert_eq!(message_line(&buf), "");
    s.fx.chain.volume_db = crate::browse::state::chain::VOLUME_MAX_DB;
    s.on_key(Key::Char('.'));
    assert_eq!(bg_of(&draw(&s, 111, 30), "volume +12 dB"), theme::flash_plain(), "en butée");
}

/// Une touche d'édition dans les réglages : `Échap chaîne` s'allume dans la barre.
#[test]
fn an_edit_key_in_the_settings_lights_the_way_back() {
    let mut s = short_chain();
    let blocks = s.fx.chain.count();
    s.on_key(Key::Enter);
    s.on_key(Key::Char('x'));
    let buf = draw(&s, 111, 30);
    assert_eq!(bg_of(&buf, "Échap chaîne"), theme::flash_plain());
    assert_eq!(s.fx.chain.count(), blocks, "rien n'est retiré");
}

/// La barre de la Chaîne garde ses deux lignes quel que soit l'endroit visé : sur le `◆`, `b couper`
/// et `s parallèle` passent en gris à leur place.
#[test]
fn the_bar_keeps_its_two_lines_and_greys_what_does_not_apply() {
    let mut s = short_chain();
    let on_block = draw(&s, 111, 30);
    s.fx.cursor = Cursor::Top(1);
    let on_split = draw(&s, 111, 30);
    let bar = |buf: &Buffer| [row(buf, 28), row(buf, 29)];
    assert_eq!(bar(&on_block), bar(&on_split), "la même barre, au caractère près");
    let grey = |buf: &Buffer, needle: &str| {
        let y = (28..30).find(|y| row(buf, *y).contains(needle)).expect(needle);
        let x = row(buf, y)[..row(buf, y).find(needle).unwrap()].chars().count() as u16;
        let off = theme::bar_off();
        (buf[(x, y)].fg, buf[(x, y)].modifier) == (off.fg.unwrap(), off.add_modifier)
    };
    assert!(grey(&on_split, "b couper"), "gris sur le ◆");
    assert!(!grey(&on_block, "b couper"), "en clair sur un bloc");
    assert!(grey(&on_split, "s parallèle"));
}

/// **Un pas fin se rejoue toujours** : un réglage d'effet n'est pas vivant, il reconstruit la
/// chaîne (ADR 0007). Ce qui a changé se juge sur la chaîne, pas sur l'arrondi affiché.
#[test]
fn a_fine_step_is_always_replayed() {
    let mut s = with_chain(vec![fx_block("chorus")]);
    s.on_key(Key::Enter);
    s.listen();
    assert_eq!(s.listen(), crate::browse::state::Action::None, "rien en attente");
    let before = s.fx.chain.clone();
    s.on_key(Key::ShiftRight);
    assert_ne!(s.fx.chain, before, "la valeur a changé");
    assert!(matches!(s.listen(), crate::browse::state::Action::Play { .. }), "la chaîne se rejoue");
    assert_eq!(s.message.told().as_deref(), Some("[info → valeur]"));
}

/// **Hors de la Chaîne, un geste sans effet sur le preset allume l'espace où l'on est** : le nom du
/// preset et la ligne de la chaîne vide n'y sont pas dessinés.
#[test]
fn outside_the_chain_a_preset_gesture_lights_the_space() {
    let mut s = with_chain(Vec::new());
    s.on_key(Key::Char('1'));
    s.message.clear();
    s.on_key(Key::Char('S'));
    assert_eq!(s.message.told().as_deref(), Some("[sans effet → espace 1]"));
    let buf = draw(&s, 111, 30);
    assert_eq!(bg_of(&buf, " 1 Bibliothèque "), theme::flash_plain(), "visible à l'écran");
}

/// **Un refus sur un bloc de branche ne décale pas la colonne des gains** : la largeur se calcule
/// sur l'étiquette dessinée, `!` compris.
#[test]
fn a_refused_branch_block_keeps_the_gains_aligned() {
    let mut s = short_chain();
    s.fx.cursor = Cursor::Block { top: 1, b: 1, j: 0 };
    s.on_key(Key::Char('s'));
    let text = text(&draw(&s, 111, 30));
    let rows: Vec<&str> = text.lines().filter(|l| l.contains("0 dB ─")).collect();
    assert_eq!(rows.len(), 2, "{text}");
    let col = |l: &str, c: char| l.chars().collect::<Vec<_>>().iter().rposition(|x| *x == c);
    assert_eq!(col(rows[0], '┬'), col(rows[1], '┘'), "la sortie du parallèle reste alignée :\n{text}");
}

/// **Un nom de preset long cède avant le tempo** : le tempo ne cède jamais.
#[test]
fn a_long_preset_name_gives_way_to_the_tempo() {
    let mut s = short_chain();
    s.mark_preset_saved(
        "Un preset au nom vraiment très long pour un en-tête".into(),
        "/x/l.preset.toml".into(),
    );
    let buf = draw(&s, 90, 30);
    assert!(row(&buf, 0).contains("♩ 120"), "{}", row(&buf, 0));
    assert!(row(&buf, 0).contains('…'), "le nom est coupé : {}", row(&buf, 0));
}

/// **La banque vide le dit**, et Entrée y allume cette ligne.
#[test]
fn an_empty_bank_says_so_and_enter_lights_it() {
    let mut s = short_chain();
    s.on_key(Key::Char('P'));
    s.on_key(Key::Enter);
    let buf = draw(&s, 111, 30);
    assert!(text(&buf).contains("Aucun preset · S enregistrer"), "{}", text(&buf));
    assert_eq!(bg_of(&buf, "S enregistrer"), theme::flash_plain());
}
