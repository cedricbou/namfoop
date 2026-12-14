//! Rendu de l'espace **Chaîne** : synoptique, réglages, ligne de commande, catalogue, en-tête des
//! espaces, sélecteur sur place et fenêtre « mettre dans la chaîne ».

use super::super::*;
use super::screen;
use crate::browse::state::tests::sample;
use crate::tui::Key;

/// La Chaîne : le synoptique titré d'un nom et de ses comptes, les réglages du bloc sous le curseur
/// titrés de son nom seul, et aucune ligne de commande à l'écran (§ 14).
#[test]
fn fx_tab_shows_the_synoptic_and_the_params() {
    use crate::browse::state::chain::{Block, Cursor, Leaf};
    use crate::browse::state::tests::{fx_block, with_chain};
    let mut s = with_chain(vec![
        fx_block("gate:threshold=-50"),
        Block::Leaf(Leaf::Nam { model: Some(1), on: true }),
        Block::Leaf(Leaf::Ir { ir: crate::browse::state::IrChoice::Item(2), on: true }),
        fx_block("delay:time=250"),
    ]);
    s.show_meters = false;
    s.fx.cursor = Cursor::Top(3); // le delay
    s.on_key(Key::Enter); // ses réglages
    for w in [100, 130] {
        let t = crate::tui::screen_text(w, 30, |f| render(&s, &Status::default(), f));
        assert!(t.contains(" 2 Chaîne   3 Set   Sans nom ●"), "sans compte, puis le preset :\n{t}");
        assert!(
            t.contains("IN ─ gate −50 ─ nam·800D Modern ─ ir·Powerhouse 410 ─ delay ─ OUT"),
            "{w} :\n{t}"
        );
        assert!(t.contains("┌ Chaîne · 4 blocs · 1 NAM ─"), "{w} :\n{t}");
        assert!(t.contains("volume 0 dB ┐"), "le volume dans le coin :\n{t}");
        assert!(t.contains("♪ Sans nom   basse › gate −50 › nam·800D Modern"), "ligne d'écoute :\n{t}");
        // les réglages du delay, générés depuis sa table de paramètres
        assert!(t.contains("┌ delay ─") && t.contains("feedback") && t.contains("250"), "{w} :\n{t}");
        assert!(!t.contains("écho"), "la description va dans le catalogue et l'aide :\n{t}");
        assert!(t.contains("temps entre deux"), "{w} :\n{t}");
        assert!(!t.contains("--pre"), "plus de ligne de commande à l'écran :\n{t}");
        assert!(t.contains("↑↓ réglage") && t.contains("Échap chaîne"), "{w} :\n{t}");
    }
    s.on_key(Key::Char('r'));
    let t = crate::tui::screen_text(100, 30, |f| render(&s, &Status::default(), f));
    assert!(t.contains("3 Set   SANS EFFETS   Sans nom"), "le bandeau suit les espaces :\n{t}");
    assert!(
        t.contains("♪ Sans nom   basse › nam·800D Modern › ir·Powerhouse 410"),
        "sans effets, la ligne d'écoute ne montre que l'ampli :\n{t}"
    );
}

/// Un parallèle : le synoptique le dessine, et le niveau DI et le volume restent dans le coin du
/// cadre au lieu de sortir de l'écran au bout de la chaîne.
#[test]
fn a_chain_with_a_parallel_keeps_the_volume_in_the_corner() {
    use crate::browse::state::chain::{Block, Branch, Leaf, Mode, Split};
    use crate::browse::state::tests::{fx_block, with_chain};
    let mut s = with_chain(vec![
        fx_block("gate:threshold=-60"),
        Block::Split(Split {
            mode: Mode::Bands,
            freqs: vec![150.0],
            branches: vec![
                Branch { gain_db: -2.0, ..Default::default() },
                Branch::with(vec![Leaf::Nam { model: Some(0), on: true }]),
            ],
        }),
    ]);
    s.show_meters = false;
    s.set_chain_meters(dsp::meter::ChainMeters { level_db: Some(5.6), ..Default::default() });
    let t = crate::tui::screen_text(111, 30, |f| render(&s, &Status::default(), f));
    assert!(t.contains("┌ Chaîne · 2 blocs · 1 NAM ─"), "{t}");
    assert!(t.contains("DI +5,6 dB · volume 0 dB ┐"), "{t}");
    assert!(t.contains("─┬─ ◇ ─ OUT"), "la chaîne finit par OUT :\n{t}");
    assert!(!t.contains("niveau DI"), "plus dans la chaîne :\n{t}");
    assert!(t.contains("♪ Sans nom   basse › gate −60 › ◆[ direct | nam·B7K Ultra ]"), "{t}");
}

/// La fenêtre du catalogue (`a`) : titre, filtre, entrées (`nam`, `ir` et les effets).
#[test]
fn the_catalog_window_filters_as_you_type() {
    use crate::browse::state::tests::{fx_block, with_chain};
    let mut s = with_chain(vec![fx_block("gate:threshold=-60")]);
    s.show_meters = false;
    s.on_key(Key::Char('a'));
    let t = screen(&s);
    assert!(t.contains("Ajouter après gate −60"), "le geste et le lieu :\n{t}");
    assert!(t.contains("nam") && t.contains("modèle NAM") && t.contains("reverb"), "{t}");
    assert!(t.contains("Entrée ajouter") && t.contains("Échap annuler"), "la barre :\n{t}");
    // le filtre : les noms qui commencent par le filtre d'abord
    for c in "rev".chars() {
        s.on_key(Key::Char(c));
    }
    let t = screen(&s);
    assert!(t.contains("filtre rev"), "{t}");
    assert!(t.contains("reverb"), "{t}");
    assert!(!t.contains("modèle NAM"), "le nam ne passe pas le filtre :\n{t}");
    // `i` ajoute avant le curseur
    s.on_key(Key::Esc);
    s.on_key(Key::Char('i'));
    assert!(screen(&s).contains("Ajouter avant gate −60"), "{}", screen(&s));
}

/// L'en-tête : les espaces, sans compte ; et la bascule `r`.
#[test]
fn the_header_shows_the_spaces_without_counts() {
    let mut s = sample();
    let t = screen(&s);
    assert!(t.contains("1 Bibliothèque   2 Chaîne   3 Set"), "{t}");
    assert!(t.contains("Entrée mettre dans la chaîne") && t.contains("2 Chaîne"), "aide :\n{t}");
    // → ne mène plus à la Chaîne : il s'arrête au Mélange
    for _ in 0..3 {
        s.on_key(Key::Right);
    }
    let t = screen(&s);
    assert!(t.contains("Mélange (0)") && t.contains("→ ne va pas plus loin : 2 pour la Chaîne"), "{t}");
    // `2` : la Chaîne, et `r` coupe les effets à l'écoute
    s.on_key(Key::Char('2'));
    s.on_key(Key::Char('a'));
    for c in "reverb".chars() {
        s.on_key(Key::Char(c));
    }
    s.on_key(Key::Enter); // ajoute la réverbe
    let t = screen(&s);
    assert!(t.contains("Chaîne · 1 bloc · 0 NAM"), "le compte est dans le titre du synoptique :\n{t}");
    assert!(t.contains("♪ Sans nom   basse › reverb"), "{t}");
    s.on_key(Key::Char('r'));
    let t = screen(&s);
    assert!(t.contains("SANS EFFETS") && t.contains("♪ Sans nom   basse › (vide)"), "{t}");
}

/// Fenêtre « Modifications non enregistrées » (`q`) : elle dit ce qui serait perdu, n'offre que
/// `Q` pour quitter, et la barre d'aide le répète.
#[test]
fn unsaved_changes_window_lists_what_would_be_lost() {
    let mut s = sample();
    s.mark_start();
    // un mélange d'IR en cours et un effet ajouté : deux choses à perdre
    s.on_key(Key::Tab);
    s.on_key(Key::Down);
    s.on_key(Key::Char(' '));
    s.on_key(Key::Char('2'));
    assert_eq!(s.space, crate::browse::state::space::Space::Chain);
    s.on_key(Key::Char('a')); // catalogue
    for c in "gate".chars() {
        s.on_key(Key::Char(c));
    }
    s.on_key(Key::Enter); // ajoute le gate
    assert_eq!(s.on_key(Key::Char('q')), crate::browse::state::Action::None);
    assert!(s.confirm_quit);
    let t = screen(&s);
    assert!(t.contains("Quitter ?"), "{t}");
    assert!(t.contains("Ceci n'est pas enregistré :"), "{t}");
    assert!(t.contains("chaîne : "), "{t}");
    assert!(t.contains("mélange d'IR") && t.contains("1 IR"), "{t}");
    assert!(t.contains("▶ Rester") && t.contains("Entrée · Échap"), "la réponse sûre, surlignée :\n{t}");
    assert!(
        t.contains("Enregistrer tout (1) puis quitter   S") && t.contains("Quitter sans enregistrer"),
        "{t}"
    );
    assert!(t.contains("Q quitter sans enregistrer") && t.contains("↑↓ choisir"), "la barre :\n{t}");
    // la fenêtre refermée, l'écran redevient celui de l'onglet
    s.on_key(Key::Esc);
    let t = screen(&s);
    assert!(!t.contains("Quitter ?"), "{t}");
    assert!(t.contains("on reste : rien n'est perdu"), "{t}");
}

/// Les quatre formes de la spécification (§ 2 et § 9), dessinées par le synoptique : chaîne simple,
/// crossover à 2 bandes, copie à 3 branches, bandes à 4. On vérifie l'alignement des colonnes et
/// les étiquettes, pas les couleurs (les tests de `synoptic` s'en chargent).
#[test]
fn the_synoptic_draws_the_four_shapes_with_aligned_columns() {
    use crate::browse::state::chain::{Block, Branch, Leaf, Mode, Split};
    use crate::browse::state::tests::{branch, fx, fx_block, with_chain};
    use crate::browse::ui::synoptic;

    let nam = |m: usize| Leaf::Nam { model: Some(m), on: true };
    let ir = |i: usize| Leaf::Ir { ir: crate::browse::state::IrChoice::Item(i), on: true };
    let bands =
        |freqs: Vec<f32>, branches: Vec<Branch>| Block::Split(Split { mode: Mode::Bands, freqs, branches });
    let copy = |branches: Vec<Branch>| Block::Split(Split { mode: Mode::Copy, freqs: vec![], branches });
    let draw = |blocks: Vec<Block>| -> Vec<String> {
        let mut s = with_chain(blocks);
        s.show_meters = false;
        s.fx.cursor = crate::browse::state::chain::Cursor::Empty; // pas de curseur sur ces captures
        synoptic::build(&s).lines(400, 0).iter().map(|l| l.to_string()).collect()
    };

    // 1. chaîne simple
    let lines = draw(vec![fx_block("gate:threshold=-60"), Block::Leaf(nam(0)), Block::Leaf(ir(0))]);
    assert_eq!(lines.len(), 1);
    assert_eq!(lines[0].trim_end(), "IN ─ gate −60 ─ nam·B7K Ultra ─ ir·121 Lower - Cap ─ OUT");

    // 2. crossover : deux bandes, grave = son direct (l'exemple de la spécification)
    let lines = draw(vec![
        fx_block("gate:threshold=-60"),
        bands(
            vec![150.0],
            vec![Branch { gain_db: -2.0, ..Default::default() }, Branch::with(vec![nam(0), ir(0)])],
        ),
        fx_block("peak"),
        fx_block("reverb"),
    ]);
    assert_eq!(lines.len(), 2);
    assert!(lines[0].starts_with("IN ─ gate −60 ─ ◆─┬─ < 150 Hz ─ son direct"), "{}", lines[0]);
    // la sortie du parallèle (`◇`) se dessine entre les branches et ce qui suit
    assert!(lines[0].contains("−2 dB ─┬─ ◇ ─ peak ─ reverb ─ OUT"), "{}", lines[0]);
    assert!(lines[1].contains("└─ > 150 Hz ─ nam·B7K Ultra ─ ir·121 Lower - Cap ─"), "{}", lines[1]);
    assert!(lines[1].contains("0 dB ─┘"), "{}", lines[1]);
    // les gains sont alignés à droite, dans la même colonne
    let col = |l: &str, pat: &str| l.find(pat).map(|b| l[..b].chars().count());
    assert_eq!(col(&lines[0], "−2 dB"), col(&lines[1], " 0 dB"), "gains alignés à droite");

    // 3. copie à 3 branches (Hysteria) : noms de branches, gains, remplissage
    let lines = draw(vec![
        fx_block("hpf:freq=30"),
        fx_block("comp:ratio=4"),
        copy(vec![
            branch("propre", 0.0, vec![fx("lpf:freq=250"), fx("comp:ratio=8")]),
            branch("fuzz", -3.0, vec![nam(0), ir(0), fx("hpf:freq=150")]),
            branch("ampli", -4.0, vec![nam(1), fx("peak")]),
        ]),
        fx_block("gate:threshold=-50"),
    ]);
    assert_eq!(lines.len(), 3);
    assert!(lines[0].contains("◆─┬─ propre ─ lpf 250 ─ comp 8:1"), "{}", lines[0]);
    assert!(lines[1].contains("├─ fuzz   ─ nam·B7K Ultra ─"), "{}", lines[1]);
    assert!(lines[2].contains("└─ ampli  ─ nam·800D Modern ─ peak"), "{}", lines[2]);
    assert!(lines[0].contains("0 dB ─┬─ ◇ ─ gate −50 ─ OUT"), "{}", lines[0]);
    assert!(lines[1].contains("−3 dB ─┤"), "{}", lines[1]);
    assert!(lines[2].contains("−4 dB ─┘"), "{}", lines[2]);
    for (a, b, ra, rb) in [('┬', '├', 0, 1), ('├', '└', 1, 2)] {
        assert_eq!(
            lines[ra].chars().position(|c| c == a),
            lines[rb].chars().position(|c| c == b),
            "entrée alignée : {a} / {b}"
        );
    }

    // 4. bandes à 4 : étiquettes de bande, une ligne par branche
    let lines = draw(vec![
        fx_block("comp:ratio=4"),
        bands(
            vec![100.0, 400.0, 1600.0],
            vec![
                Branch::default(),
                Branch::with(vec![nam(0)]),
                Branch { gain_db: -3.0, ..Branch::with(vec![nam(1)]) },
                Branch { gain_db: -6.0, ..Branch::with(vec![fx("chorus")]) },
            ],
        ),
        fx_block("delay"),
    ]);
    assert_eq!(lines.len(), 4);
    assert!(lines[0].contains("◆─┬─ < 100 Hz    ─ son direct"), "{}", lines[0]);
    assert!(lines[1].contains("├─ 100–400 Hz  ─ nam·B7K Ultra"), "{}", lines[1]);
    assert!(lines[2].contains("├─ 400–1,6 kHz ─ nam·800D Modern"), "{}", lines[2]);
    assert!(lines[3].contains("└─ > 1,6 kHz   ─ chorus"), "{}", lines[3]);
    assert!(lines[3].contains("−6 dB ─┘"), "{}", lines[3]);
}

/// Branche muette, branche hors solo, bloc coupé : assombris (et le bloc coupé est barré).
#[test]
fn muted_soloed_and_bypassed_are_dimmed() {
    use crate::browse::state::chain::{Block, Branch, Cursor, Mode, Split};
    use crate::browse::state::tests::{fx, with_chain};
    use crate::browse::ui::synoptic;
    use ratatui::style::Modifier;

    let off = |spec: &str| {
        let mut l = fx(spec);
        l.set_on(false);
        l
    };
    let mut s = with_chain(vec![
        Block::Leaf(off("gate:threshold=-60")),
        Block::Split(Split {
            mode: Mode::Copy,
            freqs: vec![],
            branches: vec![
                Branch { solo: true, ..Branch::with(vec![fx("lpf:freq=250")]) },
                Branch { gain_db: -3.0, invert: true, ..Branch::with(vec![fx("chorus")]) },
                Branch { mute: true, ..Branch::with(vec![fx("peak")]) },
            ],
        }),
    ]);
    s.show_meters = false;
    s.fx.cursor = Cursor::Empty;
    let syn = synoptic::build(&s);
    let lines = syn.lines(400, 0);
    let text: Vec<String> = lines.iter().map(|l| l.to_string()).collect();
    // l'en-tête d'une branche porte `muet`, `solo` ou `phase` quand ils sont mis
    assert!(text[1].contains("B2 phase") && text[1].contains("−3 dB"), "{}", text[1]);
    assert!(text[2].contains("B3 muet"), "{}", text[2]);
    assert!(text[0].contains("B1 solo"), "{}", text[0]);
    // le bloc coupé est barré
    let crossed = lines[0]
        .spans
        .iter()
        .find(|sp| sp.content.contains("gate"))
        .expect("le gate est là")
        .style
        .add_modifier
        .contains(Modifier::CROSSED_OUT);
    assert!(crossed, "le bloc coupé est barré");
    // la branche hors solo et la branche muette sont assombries
    let dim_of = |row: usize, pat: &str| {
        lines[row].spans.iter().find(|sp| sp.content.contains(pat)).map(|sp| sp.style.fg)
    };
    assert_eq!(dim_of(1, "chorus"), Some(Some(theme::dim())), "hors solo : assombri");
    assert_eq!(dim_of(2, "peak"), Some(Some(theme::dim())), "muette : assombrie");
    assert_ne!(dim_of(0, "lpf 250"), Some(Some(theme::dim())), "la branche en solo reste claire");
}

/// Terminal étroit : défilement horizontal qui garde le bloc choisi visible, sans retour à la ligne.
#[test]
fn a_narrow_terminal_scrolls_horizontally_to_keep_the_cursor_visible() {
    use crate::browse::state::chain::Cursor;
    use crate::browse::state::tests::{fx_block, with_chain};
    use crate::browse::ui::synoptic;
    let mut s = with_chain((0..12).map(|i| fx_block(&format!("lpf:freq={}", 100 + i * 100))).collect());
    s.show_meters = false;
    let last = s.fx.chain.blocks.len() - 1;
    s.fx.cursor = Cursor::Top(last);
    let syn = synoptic::build(&s);
    assert!(syn.width() > 40, "la chaîne dépasse largement 40 colonnes : {}", syn.width());
    assert_eq!(syn.scroll_for(400), 0, "assez large : pas de défilement");
    let scroll = syn.scroll_for(40);
    assert!(scroll > 0, "trop étroit : il faut défiler");
    let line = syn.lines(40, scroll)[0].to_string();
    assert!(line.chars().count() <= 40, "pas de retour à la ligne : {}", line.chars().count());
    assert!(line.contains("lpf 1200"), "le bloc choisi reste visible : [{line}]");
    // le premier bloc, lui, reste visible sans défilement
    s.fx.cursor = Cursor::Top(0);
    let syn = synoptic::build(&s);
    assert_eq!(syn.scroll_for(40), 0, "curseur au début : pas de défilement");
    assert!(syn.lines(40, 0)[0].to_string().contains("lpf 100"));
}

/// Le panneau sous le synoptique montre le **contenu entier** du bloc `nam` / `ir` sous le curseur
/// (nom complet, pack, identifiant, badge), et dit qu'Entrée change de modèle (§ 5).
#[test]
fn the_panel_shows_the_whole_content_of_a_nam_or_ir_block() {
    use crate::browse::state::chain::{Block, Cursor, Leaf};
    use crate::browse::state::tests::with_chain;
    let mut s = with_chain(vec![
        Block::Leaf(Leaf::Nam { model: Some(1), on: true }),
        Block::Leaf(Leaf::Ir { ir: crate::browse::state::IrChoice::Item(2), on: true }),
    ]);
    s.show_meters = false;
    s.fx.cursor = Cursor::Top(0);
    let t = screen(&s);
    assert!(t.contains("┌ nam ─"), "titre du panneau :\n{t}");
    assert!(t.contains("800D Modern") && t.contains("[MESA 800D]") && t.contains("m002"), "{t}");
    assert!(t.contains("IR requise"), "{t}");
    assert!(!t.contains("Entrée :"), "pas de consigne dans le corps :\n{t}");
    assert!(t.contains("Entrée choisir"), "la barre dit le verbe :\n{t}");
    s.fx.cursor = Cursor::Top(1);
    let t = screen(&s);
    assert!(t.contains("┌ ir ─") && t.contains("Powerhouse 410") && t.contains("i003"), "{t}");
}

/// Le sélecteur s'ouvre **dans ce panneau** (cadre jaune), le synoptique reste visible au-dessus ;
/// il tient en 80×25 et montre `♪` sur ce qu'on entend, `B` sur l'actuel (§ 14).
#[test]
fn the_picker_opens_under_the_synoptic_and_fits_a_small_terminal() {
    use crate::browse::state::chain::{Block, Cursor, Leaf};
    use crate::browse::state::tests::{fx_block, with_chain};
    let mut s = with_chain(vec![
        fx_block("gate:threshold=-50"),
        Block::Leaf(Leaf::Nam { model: Some(1), on: true }),
        Block::Leaf(Leaf::Ir { ir: crate::browse::state::IrChoice::Item(2), on: true }),
    ]);
    s.fx.cursor = Cursor::Top(1);
    s.on_key(Key::Enter); // ouvre le sélecteur
    s.on_key(Key::Down); // essai du modèle suivant
    for (w, h) in [(80, 25), (110, 33)] {
        let t = crate::tui::screen_text(w, h, |f| render(&s, &Status::default(), f));
        // le synoptique est toujours là, le sélecteur dessous
        assert!(t.contains("IN ─ gate −50 ─"), "{w}×{h} :\n{t}");
        assert!(t.contains("┌ Modèle ─"), "{w}×{h} :\n{t}");
        let row = |name: &str| t.lines().find(|l| l.contains(name) && l.contains("m00")).unwrap_or("");
        assert!(row("800D Modern").contains("  B"), "l'actuel porte B :\n{t}");
        assert!(row("Angel_v2").contains("♪"), "l'essai, qu'on entend, porte ♪ :\n{t}");
        assert!(!t.contains("à l'essai"), "plus de ligne d'aide sous l'écoute :\n{t}");
        assert!(t.contains("↑↓ essayer") && t.contains("Échap annuler"), "{t}");
        let rows = t.lines().filter(|l| l.contains("m00")).count();
        assert_eq!(rows, 3, "les trois modèles sont visibles en {w}×{h} :\n{t}");
    }
    // le synoptique montre l'essai, pas l'ancien modèle
    let t = screen(&s);
    assert!(t.contains("nam·Angel_v2") && !t.contains("nam·800D"), "le synoptique montre l'essai :\n{t}");
    // écoute isolée : le titre le dit, et le reste du synoptique s'assombrit
    s.on_key(Key::Char('o'));
    let t = screen(&s);
    assert!(t.contains("BLOC SEUL"), "{t}");
    let syn = crate::browse::ui::synoptic::build(&s);
    let line = &syn.lines(400, 0)[1];
    let fg = |pat: &str| line.spans.iter().find(|sp| sp.content.contains(pat)).map(|sp| sp.style.fg);
    assert_eq!(fg("gate −50"), Some(Some(theme::dim())), "le reste est assombri");
    assert_ne!(fg("ir·Powerhouse"), Some(Some(theme::dim())), "le baffle voisin reste clair");
}

/// La fenêtre « Mettre « … » dans la chaîne » (§ 4) : les lignes `remplacer`, `ajouter`, la case
/// « avec son IR » ; puis le mode pose, qui dit ce qu'on place.
#[test]
fn the_send_window_and_the_place_mode() {
    use crate::browse::state::chain::{Block, Leaf};
    use crate::browse::state::tests::{fx_block, with_chain};
    let mut s =
        with_chain(vec![fx_block("gate:threshold=-60"), Block::Leaf(Leaf::Nam { model: Some(0), on: true })]);
    s.space = crate::browse::state::space::Space::Library;
    s.on_key(Key::Down);
    s.on_key(Key::Down);
    s.listen(); // 800D Modern + IR conseillée
    s.on_key(Key::Enter);
    for (w, h) in [(80, 25), (160, 50)] {
        let t = crate::tui::screen_text(w, h, |f| render(&s, &Status::default(), f));
        assert!(t.contains("Mettre « 800D Modern » dans la chaîne"), "{w}×{h} :\n{t}");
        assert!(t.contains("remplacer  nam·B7K Ultra (B7K Ultra)"), "{w}×{h} :\n{t}");
        assert!(t.contains("ajouter un bloc nam…"), "{w}×{h} :\n{t}");
        assert!(t.contains("[x] avec son IR (Powerhouse 410)"), "{w}×{h} :\n{t}");
        assert!(t.contains("Entrée valider") && t.contains("Espace cocher"), "{w}×{h} :\n{t}");
        assert!(t.contains("↑↓ choisir") && t.contains("Échap annuler"), "aide :\n{t}");
    }
    // la case se décoche
    s.on_key(Key::Char(' '));
    let t = screen(&s);
    assert!(t.contains("[ ] avec son IR"), "{t}");
    // « ajouter » : le mode pose, dans la Chaîne
    s.on_key(Key::Down);
    s.on_key(Key::Enter);
    let t = screen(&s);
    assert!(t.contains("Chaîne · où poser nam·800D Modern ?"), "{t}");
    assert!(t.contains("Entrée poser après le curseur"), "aide :\n{t}");
    assert!(t.contains("Échap annuler, retour à la Bibliothèque"), "aide :\n{t}");
}

/// Le panneau Spectre du sélecteur (§ 5) : la courbe de la ligne sous le curseur, l'**actuel** en
/// référence (`●`), les écarts par zone et la ligne grain. Absent sur un terminal étroit.
#[test]
fn the_picker_shows_the_spectrum_panel_on_a_wide_terminal() {
    use crate::browse::state::chain::{Block, Cursor, Leaf};
    use crate::browse::state::tests::with_chain;
    let mut s = with_chain(vec![Block::Leaf(Leaf::Nam { model: Some(0), on: true })]);
    for (k, m) in s.models.iter_mut().enumerate() {
        m.profile = Some(library::profile::Described {
            profile: std::sync::Arc::new(dsp::profile::IrProfile {
                bands_db: dsp::profile::band_centers()
                    .iter()
                    .map(|f| if *f > 1000.0 { -3.0 * k as f32 } else { 0.0 })
                    .collect(),
                low_cut_hz: 40.0,
                high_cut_hz: 6000.0,
            }),
            spark: "▅▆▇▆▅▄▃▃▂▂▁▁".into(),
            tags: vec![],
            grain: Some(format!("crunch {k} %")),
        });
    }
    s.fx.cursor = Cursor::Top(0);
    s.on_key(Key::Enter);
    s.on_key(Key::Down); // essai du modèle 1
    let wide = crate::tui::screen_text(160, 40, |f| render(&s, &Status::default(), f));
    assert!(wide.contains("Spectre (dB, IR telle qu'écoutée)"), "{wide}");
    assert!(wide.contains("● B7K Ultra"), "l'actuel est la référence :\n{wide}");
    assert!(wide.contains("800D Modern vs ● B7K Ultra"), "les écarts par zone :\n{wide}");
    assert!(wide.contains("grain : crunch 1 %") && wide.contains("● crunch 0 %"), "{wide}");
    // terminal étroit : pas de panneau, la liste prend toute la largeur
    let narrow = crate::tui::screen_text(110, 33, |f| render(&s, &Status::default(), f));
    assert!(!narrow.contains("Spectre"), "{narrow}");
    let row = |t: &str, name: &str| {
        t.lines().find(|l| l.contains(name) && l.contains("m00")).unwrap_or("").to_string()
    };
    assert!(row(&narrow, "B7K Ultra").contains("  B"), "l'actuel porte B :\n{narrow}");
    assert!(row(&narrow, "800D Modern").contains("♪"), "l'essai porte ♪ :\n{narrow}");
    // `c` : ♪ passe sur l'actuel
    s.on_key(Key::Char('c'));
    let t = crate::tui::screen_text(110, 33, |f| render(&s, &Status::default(), f));
    assert!(row(&t, "B7K Ultra").contains("♪"), "{t}");
    assert!(!row(&t, "800D Modern").contains("♪"), "{t}");
}

/// La fenêtre du catalogue se dessine **toujours** quand elle est ouverte, quel que soit le bloc
/// sous le curseur — un `return` la sautait sur un bloc `nam` / `ir` et `a` semblait ne rien faire
///.
#[test]
fn the_catalog_window_is_drawn_whatever_the_block_under_the_cursor() {
    use crate::browse::state::chain::{Block, Cursor, Leaf};
    use crate::browse::state::tests::{fx_block, with_chain};
    let chain = vec![
        Block::Leaf(Leaf::Nam { model: Some(0), on: true }),
        Block::Leaf(Leaf::Ir { ir: crate::browse::state::IrChoice::Item(2), on: true }),
        fx_block("reverb"),
    ];
    for (cursor, quoi) in [
        (Cursor::Top(0), "un bloc nam"),
        (Cursor::Top(1), "un bloc ir"),
        (Cursor::Top(2), "un effet"),
        (Cursor::Empty, "une chaîne vide"),
    ] {
        let mut s = with_chain(if cursor == Cursor::Empty { Vec::new() } else { chain.clone() });
        s.fx.cursor = cursor;
        s.on_key(Key::Char('a'));
        assert!(s.fx.catalog.is_some(), "{quoi} : le catalogue est ouvert");
        for (w, h) in [(80, 25), (120, 30), (190, 50)] {
            let t = crate::tui::screen_text(w, h, |f| render(&s, &Status::default(), f));
            assert!(t.contains("┌ Ajouter "), "{quoi}, {w}×{h} : la fenêtre manque\n{t}");
            assert!(t.contains("modèle NAM") && t.contains("reverb"), "{quoi}, {w}×{h} :\n{t}");
        }
        // Échap la referme
        s.on_key(Key::Esc);
        let t = screen(&s);
        assert!(!t.contains("┌ Ajouter "), "{quoi} : refermée\n{t}");
    }
}

/// La barre permanente du bas rappelle **toujours** comment sortir : `h` (l'aide) et `q`
/// (quitter) ; les autres espaces se lisent dans l'en-tête. Dans la Chaîne, ses deux lignes gardent
/// leur forme, et le verbe d'`Entrée` suit le curseur. Plus aucun trou dans les textes.
#[test]
fn the_permanent_help_bar_always_says_how_to_get_out() {
    use crate::browse::state::chain::{Block, Branch, Cursor, Leaf, Mode, Split};
    use crate::browse::state::tests::{fx, fx_block, with_chain};
    let chain = vec![
        Block::Leaf(Leaf::Nam { model: Some(0), on: true }),
        Block::Leaf(Leaf::Ir { ir: crate::browse::state::IrChoice::Item(2), on: true }),
        fx_block("reverb"),
        Block::Split(Split {
            mode: Mode::Copy,
            freqs: vec![],
            branches: vec![Branch::with(vec![fx("peak")]), Branch::default()],
        }),
    ];
    let spots = [
        (Cursor::Top(0), "bloc nam", "Entrée choisir"),
        (Cursor::Top(1), "bloc ir", "Entrée choisir"),
        (Cursor::Top(2), "effet", "Entrée régler"),
        (Cursor::Top(3), "parallèle", "Entrée régler"),
        (Cursor::Header { top: 3, b: 0 }, "en-tête de branche", "Entrée régler"),
        (Cursor::Block { top: 3, b: 0, j: 0 }, "bloc de branche", "Entrée régler"),
    ];
    for (cursor, quoi, attendu) in spots {
        let mut s = with_chain(chain.clone());
        s.fx.cursor = cursor;
        for w in [80, 120, 190] {
            let t = crate::tui::screen_text(w, 30, |f| render(&s, &Status::default(), f));
            let mut der: Vec<&str> = t.lines().rev().take(3).collect();
            der.reverse();
            let bas: String = der.join(" ");
            assert!(bas.contains(attendu), "{quoi} en {w} colonnes : {bas}");
            // les touches de sortie sont là à toutes les largeurs
            for touche in ["h aide", "q quitter"] {
                assert!(bas.contains(touche), "{quoi} en {w} colonnes, « {touche} » manque : {bas}");
            }
            // dès qu'il y a la place, tout y est ; sinon la fin d'une ligne part, marquée d'un `…`
            let complet = bas.contains("b couper") && bas.contains("S enregistrer");
            if w > 110 {
                assert!(complet, "{quoi} en {w} colonnes : {bas}");
            } else {
                assert!(
                    complet || bas.contains('…'),
                    "{quoi} en {w} colonnes : la coupe est signalée : {bas}"
                );
            }
            assert!(!t.contains("essai                o"), "plus de trou dans les textes :\n{t}");
        }
    }
    // chaîne vide, et les trois écrans de la Bibliothèque
    let mut s = with_chain(Vec::new());
    s.fx.cursor = Cursor::Empty;
    let t = screen(&s);
    let mut der: Vec<&str> = t.lines().rev().take(3).collect();
    der.reverse();
    let bas: String = der.join(" ");
    assert!(bas.contains("a ajouter") && bas.contains("q quitter"), "{bas}");
    let mut lib = sample();
    for onglet in ["Modèles", "IR", "Mélange"] {
        let t = screen(&lib);
        let mut der: Vec<&str> = t.lines().rev().take(3).collect();
        der.reverse();
        let bas: String = der.join(" ");
        assert!(
            bas.contains("h aide") && bas.contains("2 Chaîne") && bas.contains("q quitter"),
            "{onglet} : {bas}"
        );
        lib.on_key(Key::Tab);
    }
}

/// **Les sorties sont à droite de la première ligne de la barre**, dans les trois espaces et sur
/// scène, quelle que soit la largeur : on les retrouve au même endroit d'un écran à l'autre. À
/// l'étroit, ce sont des entrées qui partent, entières.
#[test]
fn the_exits_are_always_at_the_right_of_the_bar() {
    use super::set::{concert, staged};
    let first_bar_line = |s: &State, w: u16| {
        let t = crate::tui::screen_text(w, 30, |f| render(s, &Status::default(), f));
        t.lines().rev().nth(1).expect("la barre a deux lignes").trim_end().to_string()
    };
    let spaces = [
        ('1', "h aide   2 Chaîne 3 Set   q quitter"),
        ('2', "h aide   q quitter"),
        ('3', "h aide   1 2 espaces   q quitter"),
    ];
    for w in [80, 100, 120, 190] {
        for (key, exits) in spaces {
            let mut s = staged(concert(), Some((1, 0)));
            s.on_key(Key::Char(key));
            let bar = first_bar_line(&s, w);
            assert!(bar.ends_with(exits), "espace {key} en {w} colonnes : {bar}");
            assert_eq!(bar.chars().count(), w as usize - 1, "espace {key} en {w} colonnes : {bar}");
        }
        let mut stage = staged(concert(), Some((1, 0)));
        stage.locked = true;
        let bar = first_bar_line(&stage, w);
        assert!(bar.starts_with(" PgDn/PgUp son   ↑↓ morceau"), "la scène en {w} colonnes : {bar}");
        assert!(bar.ends_with("   h aide   q quitter"), "la scène en {w} colonnes : {bar}");
        assert_eq!(bar.chars().count(), w as usize - 1, "la scène en {w} colonnes : {bar}");
    }
    // la scène sur 120 colonnes : tout tient sur une ligne, la deuxième reste vide
    let mut stage = staged(concert(), Some((1, 0)));
    stage.locked = true;
    let t = crate::tui::screen_text(120, 30, |f| render(&stage, &Status::default(), f));
    let bar = t.lines().rev().nth(1).unwrap();
    assert!(
        bar.starts_with(" PgDn/PgUp son   ↑↓ morceau   Espace battue   * tap   k clic   u accordeur   ")
            && bar.ends_with("   h aide   q quitter "),
        "{bar}"
    );
    assert_eq!(t.lines().last().unwrap().trim(), "");
}

/// L'overlay `h` : contextuel, il se referme à n'importe quelle touche, et `h` pendant une saisie
/// s'écrit dans le filtre.
#[test]
fn the_help_overlay_is_contextual() {
    use crate::browse::state::chain::{Block, Cursor, Leaf};
    use crate::browse::state::tests::with_chain;
    // Bibliothèque
    let mut s = sample();
    s.on_key(Key::Char('h'));
    let t = screen(&s);
    assert!(t.contains("Aide · Bibliothèque · Modèles"), "{t}");
    assert!(t.contains("écouter au banc d'essai") && t.contains("mettre le son du banc"), "{t}");
    assert!(t.contains("fermer cette aide"), "{t}");
    s.on_key(Key::Char('h'));
    assert!(!screen(&s).contains("fermer cette aide"), "h referme");
    // n'importe quelle touche referme, et elle n'agit pas
    s.on_key(Key::Char('h'));
    s.on_key(Key::Char('2'));
    assert!(!s.help && s.space == crate::browse::state::space::Space::Library, "la touche referme sans agir");
    // pendant une saisie, h s'écrit
    s.on_key(Key::Char('/'));
    s.on_key(Key::Char('h'));
    assert!(!s.help && s.filter == "h", "filtre : {:?}", s.filter);
    s.on_key(Key::Esc);
    // Chaîne, puis sélecteur
    let mut s = with_chain(vec![Block::Leaf(Leaf::Nam { model: Some(0), on: true })]);
    s.fx.cursor = Cursor::Top(0);
    s.on_key(Key::Char('h'));
    let t = screen(&s);
    assert!(t.contains("Aide · Chaîne · le synoptique est l'éditeur"), "{t}");
    assert!(t.contains("rendre la branche muette") && t.contains("vumètres"), "{t}");
    s.on_key(Key::Esc);
    s.on_key(Key::Enter); // sélecteur
    s.on_key(Key::Char('h'));
    let t = crate::tui::screen_text(100, 30, |f| render(&s, &Status::default(), f));
    assert!(t.contains("Aide · Chaîne · choisir le modèle d'un bloc"), "{t}");
    assert!(t.contains("essayer dans la chaîne") && t.contains("comparer l'actuel"), "{t}");
    assert!(t.contains("la chaîne n'est pas modifiée"), "{t}");
    s.on_key(Key::Esc);
    // catalogue
    s.on_key(Key::Esc);
    s.on_key(Key::Char('a'));
    s.on_key(Key::Char('h')); // dans le catalogue, h filtre (saisie)
    assert!(!s.help, "le catalogue filtre à la frappe");
    s.on_key(Key::Esc);
}

/// La sortie d'un parallèle à l'écran : le `◇` est dessiné, le curseur s'y voit, le panneau
/// dit ce qu'elle somme, et la barre garde sa forme en grisant ce qui ne s'y fait pas.
#[test]
fn the_output_of_a_parallel_is_visible_and_explained() {
    use crate::browse::state::chain::{Block, Branch, Cursor, Mode, Split};
    use crate::browse::state::tests::{fx, fx_block, with_chain};
    let mut s = with_chain(vec![
        fx_block("hpf:freq=30"),
        Block::Split(Split {
            mode: Mode::Bands,
            freqs: vec![150.0],
            branches: vec![Branch { gain_db: -2.0, ..Default::default() }, Branch::with(vec![fx("peak")])],
        }),
    ]);
    s.show_meters = false;
    s.fx.cursor = Cursor::Merge(1);
    for (w, h) in [(80, 25), (128, 40)] {
        let t = crate::tui::screen_text(w, h, |f| render(&s, &Status::default(), f));
        assert!(t.contains("─ ◇ ─ OUT"), "{w}×{h} : la sortie est dessinée\n{t}");
        assert!(t.contains("sortie du parallèle · 2 branches"), "{w}×{h} :\n{t}");
        assert!(t.contains("◇ somme · bandes"), "{w}×{h} :\n{t}");
        assert!(t.contains("< 150 Hz −2 dB") && t.contains("> 150 Hz 0 dB"), "les gains :\n{t}");
        let mut der: Vec<&str> = t.lines().rev().take(3).collect();
        der.reverse();
        let bas = der.join(" ");
        assert!(bas.contains("a ajouter"), "{bas}");
        assert!(bas.contains("h aide") && bas.contains("q quitter"), "{bas}");
    }
    // l'aide `h` a sa section
    s.on_key(Key::Char('h'));
    let t = crate::tui::screen_text(100, 30, |f| render(&s, &Status::default(), f));
    assert!(t.contains("Aide · Chaîne · sortie du parallèle (◇)"), "{t}");
    assert!(t.contains("a y ajoute après lui"), "{t}");
    s.on_key(Key::Esc);
    // le curseur s'y voit (fond cyan sur le ◇)
    let syn = crate::browse::ui::synoptic::build(&s);
    let line = &syn.lines(400, 0)[0];
    let sur = line.spans.iter().find(|sp| sp.content.contains('◇')).expect("le ◇ est là");
    assert_eq!(sur.style.bg, Some(theme::key()), "le curseur est dessus");
}

/// Les presets à l'écran : l'indicateur de l'en-tête, la banque (`P`), la fenêtre de
/// bascule, et le TOML replié puis déplié (`t`).
#[test]
fn presets_on_screen() {
    use crate::browse::state::chain::{Block, Cursor, Leaf};
    use crate::browse::state::tests::{fx_block, with_chain};
    let mut s = with_chain(vec![Block::Leaf(Leaf::Nam { model: Some(1), on: true }), fx_block("reverb")]);
    s.show_meters = false;
    s.fx.cursor = Cursor::Top(0);
    s.mark_start();
    // aucun preset : l'en-tête dit `Sans nom`, sans `●`
    let t = screen(&s);
    assert!(t.contains("3 Set   Sans nom  "), "{t}");
    // la chaîne change : `●` le signale
    s.on_key(Key::Char('x'));
    let t = screen(&s);
    assert!(t.contains("Sans nom ●"), "{t}");
    // `S` demande le nom, dans une fenêtre
    s.on_key(Key::Char('S'));
    let t = screen(&s);
    assert!(t.contains("Nom du preset"), "{t}");
    s.on_key(Key::Esc);
    // un preset en place : son nom, sans `●`
    s.mark_preset_saved("Chill verse".into(), "/x/Chill verse.preset.toml".into());
    let t = screen(&s);
    assert!(t.contains("3 Set   Chill verse  "), "{t}");
    // la banque
    let spec = s.to_preset("Chill verse");
    let autre = {
        let o = with_chain(vec![fx_block("chorus")]);
        o.to_preset("Punk chorus")
    };
    s.adopt_presets(vec![
        ("p3k8".into(), "Chill verse".into(), "/x/Chill verse.preset.toml".into(), spec),
        ("p9zz".into(), "Punk chorus".into(), "/x/Punk chorus.preset.toml".into(), autre),
    ]);
    s.on_key(Key::Char('P'));
    for (w, h) in [(80, 25), (160, 50)] {
        let t = crate::tui::screen_text(w, h, |f| render(&s, &Status::default(), f));
        assert!(t.contains("┌ Presets · 2 "), "{w}×{h} :\n{t}");
        assert!(t.contains("♪ Chill verse"), "le preset qui joue porte ♪ :\n{t}");
        assert!(t.contains("Punk chorus"), "{w}×{h} :\n{t}");
        assert!(t.contains("Entrée charger") && t.contains("/ filtrer"), "{w}×{h} :\n{t}");
    }
    // un preset modifié : la banque charge l'autre sans rien demander, et marque le premier ●
    s.on_key(Key::Esc);
    s.on_key(Key::Char('b'));
    s.on_key(Key::Char('P'));
    s.on_key(Key::Down);
    s.on_key(Key::Enter);
    assert!(!s.confirm_switch && s.preset.as_ref().is_some_and(|p| p.name == "Punk chorus"));
    s.on_key(Key::Char('P'));
    let t = screen(&s);
    assert!(t.contains("Chill verse ●"), "le brouillon se voit dans la banque :\n{t}");
    s.on_key(Key::Esc);
    // on repart vraiment : chaîne vide, plus de preset en en-tête, et la barre invite à ajouter
    s.mark_start();
    s.on_key(Key::Char('n'));
    let t = screen(&s);
    assert!(t.contains("3 Set   Sans nom"), "le preset est détaché :\n{t}");
    assert!(t.contains("Chaîne vide · a ajouter un bloc"), "l'écran vide invite à bâtir :\n{t}");
    // on remet la chaîne et le preset en place pour la suite du test, puis on la change de nouveau
    s.on_key(Key::Char('P'));
    s.on_key(Key::Enter);
    s.fx.chain.volume_db = 1.0; // un réglage (« Chill verse » retrouve son brouillon, puis change)
                                // `t` : le TOML déplié
    s.on_key(Key::Char('t'));
    let t = crate::tui::screen_text(100, 40, |f| render(&s, &Status::default(), f));
    assert!(t.contains("Preset · TOML"), "{t}");
    assert!(t.contains("kind = \"nam\"") || t.contains("kind = \"fx\""), "{t}");
    // la fenêtre de `q` propose d'enregistrer d'abord
    s.on_key(Key::Char('t'));
    s.on_key(Key::Char('q'));
    let t = screen(&s);
    assert!(t.contains("S enregistrer tout puis quitter"), "aide :\n{t}");
}

/// **Les réglages d'un effet s'écrivent à la française**, comme la maquette de la Chaîne les
/// montre : virgule, vrai signe moins, ratio collé (`regles-interface.md` § 6).
#[test]
fn effect_settings_are_written_the_french_way() {
    use crate::browse::state::chain::Cursor;
    use crate::browse::state::tests::{fx_block, with_chain};
    let mut s =
        with_chain(vec![fx_block("chorus"), fx_block("gate:threshold=-50"), fx_block("comp:ratio=4")]);
    s.show_meters = false;
    let panel = |s: &State| crate::tui::screen_text(111, 33, |f| render(s, &Status::default(), f));
    s.fx.cursor = Cursor::Top(0);
    let t = panel(&s);
    for v in ["0,8 Hz", "2 ms", "7 ms", "200 Hz", "50 %"] {
        assert!(t.contains(v), "chorus : « {v} » manque\n{t}");
    }
    assert!(!t.contains("0.8 Hz"), "{t}");
    s.fx.cursor = Cursor::Top(1);
    let t = panel(&s);
    assert!(t.contains("−50 dB") && t.contains("−80 dB") && !t.contains("-50 dB"), "gate :\n{t}");
    assert!(t.contains("gate −50"), "l'étiquette du synoptique aussi :\n{t}");
    s.fx.cursor = Cursor::Top(2);
    let t = panel(&s);
    assert!(t.contains("4:1"), "comp : le ratio collé\n{t}");
}
