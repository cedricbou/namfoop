//! Rendu de l'espace **Bibliothèque** : listes, panneau Spectre, éditeur, vumètres du bas.
//! Le rendu de l'espace **Chaîne** est dans `chain.rs`.

use super::super::state::tests::sample;
use super::*;
use crate::tui::Key;

fn screen(s: &State) -> String {
    crate::tui::screen_text(120, 24, |f| render(s, &Status::default(), f))
}

#[test]
fn models_tab_shows_ids_badges_and_current() {
    let mut s = sample();
    s.on_key(Key::Down); // ligne « son direct »
    s.on_key(Key::Down);
    s.on_key(Key::Enter);
    let t = screen(&s);
    assert!(t.contains("m002") && t.contains("IR requise") && t.contains("IR incluse"), "{t}");
    assert!(t.contains("◀ écouté") && t.contains("Powerhouse 410"), "{t}");
    assert!(t.contains("1 Bibliothèque   2 Chaîne   3 Set"), "les espaces :\n{t}");
    assert!(t.contains("BANC D'ESSAI") && t.contains("sans effets, la chaîne n'est pas touchée"), "{t}");
    assert!(t.contains("♪ banc : basse › 800D Modern › IR Powerhouse 410"), "ligne d'écoute :\n{t}");
    assert!(t.contains("son direct (DI, sans modèle)"), "{t}");
}

#[test]
fn ir_tab_marks_recommended_and_blend() {
    let mut s = sample();
    s.on_key(Key::Down); // ligne « son direct »
    s.on_key(Key::Down);
    s.on_key(Key::Enter);
    s.on_key(Key::Tab);
    s.on_key(Key::Down);
    s.on_key(Key::Down);
    s.on_key(Key::Char(' '));
    let t = screen(&s);
    assert!(t.contains("aucune IR") && t.contains("★"), "{t}");
    assert!(t.contains("[mélange 0 dB]"), "zéro ne porte pas de signe :\n{t}");
    s.on_key(Key::Tab);
    let t = screen(&s);
    assert!(t.contains("alignement automatique : oui") && t.contains("p polarité"), "{t}");
}

#[test]
fn ir_rows_show_spark_and_tags() {
    let mut s = sample();
    s.irs[0].profile = Some(library::profile::Described {
        profile: std::sync::Arc::new(dsp::profile::IrProfile {
            bands_db: vec![0.0; 28],
            low_cut_hz: 40.0,
            high_cut_hz: 5000.0,
        }),
        spark: "▅▆▇▆▅▄▃▃▂▂▁▁".into(),
        tags: vec!["sub +4".into(), "sombre".into()],
        grain: None,
    });
    s.on_key(Key::Tab);
    let t = screen(&s);
    assert!(t.contains("▅▆▇▆▅▄▃▃▂▂▁▁  sub +4, sombre"), "{t}");
}

fn with_profiles(s: &mut State) {
    for (k, it) in s.irs.iter_mut().enumerate() {
        let tilt = k as f32 * 3.0;
        it.profile = Some(library::profile::Described {
            profile: std::sync::Arc::new(dsp::profile::IrProfile {
                bands_db: dsp::profile::band_centers()
                    .iter()
                    .map(|f| {
                        if *f > 2000.0 {
                            -6.0 - tilt
                        } else if *f < 80.0 {
                            tilt
                        } else {
                            0.0
                        }
                    })
                    .collect(),
                low_cut_hz: 40.0,
                high_cut_hz: 6000.0,
            }),
            spark: "▅▆▇▆▅▄▃▃▂▂▁▁".into(),
            tags: vec![],
            grain: None,
        });
    }
}

/// Le panneau **Bandes** : d'office sous la courbe du Spectre sur un écran large, où il ne
/// coûte aucune ligne de liste ; sous la liste et seulement après `z` sur un écran étroit.
#[test]
fn the_bands_panel_shows_the_seven_zones_and_follows_z() {
    use super::super::state::tests::with_model_profiles;
    let mut s = sample();
    with_model_profiles(&mut s);
    s.model = Some(1);
    s.ir = IrChoice::Item(2);
    let shot = |s: &State, w: u16| crate::tui::screen_text(w, 30, |f| render(s, &Status::default(), f));

    s.width = 160;
    let t = shot(&s, 160);
    assert!(t.contains("Bandes — ce que la chaîne fait à ta basse"), "{t}");
    assert!(t.contains("sub") && t.contains("air"), "les sept zones sont nommées : {t}");
    assert!(t.contains("   0 ┼"), "la ligne du neutre : {t}");
    assert!(t.contains("Spectre"), "la courbe reste : {t}");

    // écran étroit : il prendrait des lignes de liste, donc il attend `z`
    s.width = 110;
    assert!(!shot(&s, 110).contains("Bandes"), "masqué par défaut sous 128 colonnes");
    s.on_key(Key::Char('z'));
    let t = shot(&s, 110);
    assert!(t.contains("Bandes"), "z l'affiche : {t}");
    assert!(t.contains("800D Modern"), "la liste reste lisible : {t}");

    // une référence épinglée : les colonnes deviennent un écart, le titre le dit
    s.width = 160;
    s.ref_model = Some(0);
    let t = shot(&s, 160);
    assert!(t.contains("vs ◆"), "{t}");
}

#[test]
fn spectrum_panel_with_reference_on_wide_terminals() {
    let mut s = sample();
    with_profiles(&mut s);
    s.on_key(Key::Down);
    s.on_key(Key::Down);
    s.on_key(Key::Enter); // 800D
    s.on_key(Key::Tab);
    s.on_key(Key::Down); // IR 2 (conseillée)
    s.on_key(Key::Down); // IR 0
    s.on_key(Key::Char('c'));
    s.on_key(Key::Up); // IR 2 sous le curseur
    let wide = crate::tui::screen_text(160, 30, |f| render(&s, &Status::default(), f));
    assert!(wide.contains("Spectre") && wide.contains("◆"), "{wide}");
    assert!(wide.contains("◆ 121 Lower - Cap") && wide.contains("Powerhouse 410"), "légende : {wide}");
    assert!(wide.contains("Powerhouse 410 vs ◆ 121 Lower - Cap"), "{wide}");
    assert!(wide.contains("sub +6") && wide.contains("air -6"), "{wide}");
    assert!(wide.contains("c réf.") && wide.contains("h aide"), "barre d'aide : {wide}");
    // terminal étroit : pas de panneau
    let narrow = crate::tui::screen_text(110, 30, |f| render(&s, &Status::default(), f));
    assert!(!narrow.contains("Spectre"), "{narrow}");
    // A/B : l'en-tête le signale
    s.on_key(Key::Char('r'));
    let t = crate::tui::screen_text(160, 30, |f| render(&s, &Status::default(), f));
    assert!(t.contains(" B ◆ 121 Lower - Cap ") && t.contains("◀ écoutée (B)"), "{t}");
    s.on_key(Key::Char('b'));
    let t = crate::tui::screen_text(160, 30, |f| render(&s, &Status::default(), f));
    assert!(t.contains(" IR COUPÉE — b ") && t.contains("(IR coupée)"), "ligne d'écoute :\n{t}");
}

#[test]
fn input_meter_shows_calibration_mark_and_model_level() {
    let mut s = sample();
    s.on_key(Key::Down);
    s.on_key(Key::Down);
    s.on_key(Key::Enter); // un modèle en écoute
    let st =
        Status { in_peak: dsp::db_to_gain(-9.0), in_mark: Some(-8.5), trim_db: -21.5, ..Default::default() };
    let t = crate::tui::screen_text(140, 24, |f| render(&s, &st, f));
    assert!(t.contains("┃") && t.contains("→ modèle −30 dB"), "{t}");
}

/// **L'instrument joué** (`docs/design/instruments.md` § 7) : à droite de l'en-tête quand il y
/// tient, sinon en tête de la ligne d'état — jamais perdu, jamais deux fois. Sans calibration, il
/// s'écrit en capitales, suivi de `NON CALIBRÉE` (`docs/design/regles-interface.md` § 7).
#[test]
fn the_played_instrument_is_always_on_screen_once() {
    let s = sample();
    let st = Status {
        instrument: Some(("2 Fretless · itwo · non calibrée".into(), false)),
        ..Default::default()
    };
    for w in [80, 160] {
        let t = crate::tui::screen_text(w, 25, |f| render(&s, &st, f));
        assert_eq!(t.matches("2 FRETLESS · ITWO · NON CALIBRÉE").count(), 1, "{w} colonnes :\n{t}");
    }
    let wide = crate::tui::screen_text(160, 25, |f| render(&s, &st, f));
    assert!(wide.lines().next().unwrap().contains("2 FRETLESS"), "en-tête :\n{wide}");
}

/// Le préchargement de la banque se voit tant qu'il reste des places, et disparaît ensuite.
#[test]
fn the_bank_preloading_shows_until_it_is_done() {
    let s = sample();
    let during = Status { bank: Some((1, 3)), ..Default::default() };
    let t = crate::tui::screen_text(140, 24, |f| render(&s, &during, f));
    assert!(t.contains("banque 1/3"), "{t}");
    let done = Status { bank: Some((3, 3)), ..Default::default() };
    let t = crate::tui::screen_text(140, 24, |f| render(&s, &done, f));
    assert!(!t.contains("banque 3/3"), "{t}");
}

#[test]
fn models_tab_spectrum_and_model_ab() {
    let mut s = sample();
    for (k, m) in s.models.iter_mut().enumerate() {
        m.profile = Some(library::profile::Described {
            profile: std::sync::Arc::new(dsp::profile::IrProfile {
                bands_db: dsp::profile::band_centers()
                    .iter()
                    .map(|f| if *f < 80.0 { k as f32 * 3.0 } else { 0.0 })
                    .collect(),
                low_cut_hz: 40.0,
                high_cut_hz: 6000.0,
            }),
            spark: "▅▆▇▆▅▄▃▃▂▂▁▁".into(),
            tags: vec!["grave +3".into()],
            grain: Some(if k == 0 { "saturé 18 %".into() } else { "clair · casse à +9 dB".into() }),
        });
    }
    s.on_key(Key::Down); // B7K
    s.on_key(Key::Char('c'));
    s.on_key(Key::Down); // 800D
    s.on_key(Key::Enter);
    let t = crate::tui::screen_text(170, 30, |f| render(&s, &Status::default(), f));
    assert!(t.contains("A/B modèles") && t.contains(" A 800D Modern ") && t.contains("B ◆ B7K Ultra"), "{t}");
    assert!(t.contains("clair · casse à +9 dB") && t.contains("Spectre"), "{t}");
    assert!(t.contains("grain : clair · casse à +9 dB") && t.contains("◆ saturé 18 %"), "{t}");
    assert!(t.contains("800D Modern vs ◆ B7K Ultra") && t.contains("sub +3"), "{t}");
    s.on_key(Key::Char('r'));
    let t = crate::tui::screen_text(170, 30, |f| render(&s, &Status::default(), f));
    assert!(t.contains("◀ écouté (B)") && t.contains("A (r pour revenir)"), "{t}");
    // éditeur : grain mesuré affiché sur le champ Entrée
    s.on_key(Key::Char('r'));
    s.editor_grain = Some("crunch 4 %".into());
    s.editor =
        Some(super::super::state::Editor { model: 1, field: 1, draft: Default::default(), typing: None });
    let t = crate::tui::screen_text(170, 30, |f| render(&s, &Status::default(), f));
    assert!(t.contains("grain : crunch 4 %"), "{t}");
}

#[test]
fn editor_panel_shows_fields_and_file_values() {
    let mut s = sample();
    for m in s.models.iter_mut() {
        let file = super::super::state::ModelMeta { gear_type: "amp".into(), ..Default::default() };
        let mut eff = file.clone();
        eff.gear_type = "amp_cab".into();
        m.meta = Some(Box::new((eff, file)));
    }
    s.on_key(Key::Down); // ligne « son direct »
    s.on_key(Key::Char('e'));
    let t = screen(&s);
    assert!(t.contains("Modifier m001") && t.contains("◀ amp_cab ▶"), "{t}");
    assert!(t.contains("baffle inclus : pas d'IR") && t.contains("(fichier : amp)"), "{t}");
    assert!(t.contains("s enregistrer"), "{t}");
    s.on_key(Key::Esc);
    assert!(screen(&s).contains("✎"), "modèle corrigé marqué");
}

#[test]
fn long_lists_scroll_with_the_cursor() {
    assert_eq!(window(100, 0, 10), 0..10);
    assert_eq!(window(100, 50, 10), 45..55);
    assert_eq!(window(100, 99, 10), 90..100);
    assert_eq!(window(5, 3, 10), 0..5);
}

/// La fenêtre de `q` quand la chaîne est vide alors que le banc joue un son (§ 9) : elle le dit et
/// propose les trois issues.
#[test]
fn the_quit_window_signals_an_empty_chain() {
    let mut s = sample();
    s.mark_start();
    s.on_key(Key::Down);
    s.on_key(Key::Down);
    s.listen(); // 800D Modern + IR conseillée, chaîne vide
    s.on_key(Key::Char('q'));
    let t = screen(&s);
    assert!(t.contains("Quitter ?"), "{t}");
    assert!(t.contains("Tu écoutes au banc 800D Modern › Powerhouse 410"), "{t}");
    assert!(t.contains("ne le jouera pas"), "{t}");
    assert!(t.contains("▶ Mettre le son du banc dans la chaîne et rester   Entrée"), "proposée :\n{t}");
    assert!(t.contains("Quitter quand même") && t.contains("Rester"), "{t}");
    assert!(
        t.contains("Entrée mettre dans la chaîne et rester") && t.contains("Q quitter quand même"),
        "aide :\n{t}"
    );
    // avec un mélange pas enregistré en plus, il est listé dessous
    s.on_key(Key::Esc);
    s.on_key(Key::Tab);
    s.on_key(Key::Down);
    s.on_key(Key::Char(' '));
    s.on_key(Key::Char('q'));
    let t = screen(&s);
    assert!(t.contains("Quitter ?") && t.contains("Ceci n'est pas enregistré :"), "{t}");
    assert!(t.contains("mélange d'IR"), "{t}");
}

/// Le seuil du panneau Spectre : **128 colonnes** (police 10×20 sur l'écran 1280×800 du Pi).
/// À 128, la liste et le panneau restent lisibles côte à côte — pas plus tronqués qu'à 130.
#[test]
fn the_spectrum_panel_appears_from_128_columns() {
    assert_eq!(SPECTRUM_MIN_WIDTH, 128);
    let mut s = sample();
    with_profiles(&mut s);
    s.on_key(Key::Tab); // onglet IR
    s.on_key(Key::Down);
    s.listen();
    let at = |w: u16| crate::tui::screen_text(w, 40, |f| render(&s, &Status::default(), f));
    let (t127, t128, t130) = (at(127), at(128), at(130));
    assert!(!t127.contains("Spectre"), "127 colonnes : pas de panneau\n{t127}");
    for (w, t) in [(128, &t128), (130, &t130)] {
        assert!(t.contains("Spectre (dB, IR telle qu'écoutée)"), "{w} :\n{t}");
        // les libellés de la liste et les repères du graphique tiennent
        assert!(t.contains("121 Lower - Cap") && t.contains("Powerhouse 410"), "{w} :\n{t}");
        assert!(t.contains("[1970 Fender]"), "le pack reste lisible en {w} :\n{t}");
        assert!(t.contains("16k") && t.contains("-24"), "les axes en {w} :\n{t}");
        assert!(t.contains("◀ écoutée"), "{w} :\n{t}");
    }
    // la liste n'est pas plus tronquée à 128 qu'à 130 : mêmes colonnes utiles
    let cut = |t: &str| t.lines().filter(|l| l.contains("i001")).count();
    assert_eq!(cut(&t128), cut(&t130), "la ligne de l'IR reste visible");
}

/// La bande de battue (§ 11) : les mesures, le compte à rebours, les deux tailles d'écran.
mod beat;
mod chain;
mod chain_said;
mod foot;
/// Les états de l'en-tête : la source du tempo, le clic, l'instrument joué.
mod header;
/// La ligne de mesures : les indicateurs de part et d'autre de leur seuil, et sur 80 colonnes.
mod measures;
mod prompt;
/// Ce que la scène répond : l'éclat, le signe gardé, la ligne du bas.
mod said;
mod set;

/// **L'en-tête dit si la source d'horloge lit ou s'est arrêtée** : `⏵` et `⏸`,
/// les signes de la bande de battue (`docs/design/set.md` § 11). Sans set à l'écran, c'est la
/// seule chose qui le montre — et un clavier qui n'envoie que des tops n'affiche rien, parce
/// qu'il n'y a alors pas de transport à montrer.
#[test]
fn the_header_shows_whether_the_clock_source_is_playing() {
    use midi_io::Event;

    // des tops seuls : le tempo vient de l'horloge, et rien ne parle de transport
    let mut s = sample();
    let step = 60_000_000 / 120 / engine::tempo::TICKS_PER_BEAT as u64;
    let mut at = 0;
    let feed = |s: &mut State, at: &mut u64, beats: u32, seq0: u64| {
        for k in 0..beats * engine::tempo::TICKS_PER_BEAT {
            *at += step;
            s.on_midi(Event::ClockTick, *at, seq0 + k as u64 + 1);
        }
    };
    feed(&mut s, &mut at, 3, 0);
    let t = screen(&s);
    // le temps 1 est à confirmer : on s'est raccroché au milieu d'un flux, c'est attendu ici
    assert!(t.contains("♩ 120  TEMPS À CONFIRMER "), "le tempo vient de l'horloge\n{t}");
    assert!(!t.contains('⏵') && !t.contains('⏸'), "aucun transport reçu : rien à montrer\n{t}");

    // la source lance sa lecture : l'en-tête le dit
    s.on_midi(Event::ClockStart, at + 1, 72);
    feed(&mut s, &mut at, 3, 72);
    let t = screen(&s);
    assert!(t.contains('⏵'), "la lecture est lancée\n{t}");

    // elle l'arrête : l'en-tête le dit aussi, et le silence qui suit ne l'efface pas
    s.on_midi(Event::ClockStop, at + 1, 144);
    let t = screen(&s);
    assert!(t.contains('⏸'), "l'arrêt est annoncé\n{t}");
    assert!(!t.contains('⏵'), "et plus de lecture\n{t}");
}

/// **Une position dans le morceau se voit, même sans set ouvert** : la bande de battue, qui
/// montrerait le saut, n'est alors pas à l'écran. En **temps**, parce qu'une double-croche vaut le
/// quart d'une noire quelle que soit la mesure — qu'une horloge nue ne donne pas.
#[test]
fn a_song_position_is_announced_without_a_set() {
    let mut s = sample();
    s.on_midi(midi_io::Event::SongPosition(16), 1000, 0);
    assert_eq!(s.message.text(), Some("position reçue : temps 5"), "{:?}", s.message);
}

/// La palette ne change que les couleurs : même texte, et en couleurs exactes plus aucune couleur
/// de base, sauf celles qui ne sont pas des accents (texte courant, fond d'une fenêtre, héritée).
#[test]
fn exact_palette_changes_colors_only() {
    use crate::theme::{with_palette, Palette};
    let mut lib = sample();
    lib.on_key(Key::Down);
    lib.on_key(Key::Down);
    let mut chain = sample();
    chain.on_key(Key::Char('2'));
    let mut set = sample();
    set.on_key(Key::Char('3'));
    for s in [&lib, &chain, &set] {
        let draw = |f: &mut ratatui::Frame| render(s, &Status::default(), f);
        let text = |p| with_palette(p, || crate::tui::screen_text(160, 50, draw));
        assert_eq!(text(Palette::Ansi), text(Palette::Exact));
        let ansi = with_palette(Palette::Ansi, || crate::tui::screen_colors(160, 50, draw));
        assert!(ansi.iter().all(|c| !c.starts_with("Rgb")), "{ansi:?}");
        let exact = with_palette(Palette::Exact, || crate::tui::screen_colors(160, 50, draw));
        let neutral = ["Reset", "Gray", "Black"];
        let base: Vec<_> =
            exact.iter().filter(|c| !c.starts_with("Rgb") && !neutral.contains(&c.as_str())).collect();
        assert!(base.is_empty(), "couleurs de base restées : {base:?}");
        assert!(exact.iter().any(|c| c.starts_with("Rgb")), "{exact:?}");
    }
    // les gradations de la Bibliothèque (grain, vumètres) sont magenta : plus de vert du Set
    let lib_colors = with_palette(Palette::Exact, || {
        crate::tui::screen_colors(160, 50, |f| render(&lib, &Status::default(), f))
    });
    assert!(!lib_colors.contains("Rgb(0, 230, 118)"), "{lib_colors:?}");
    assert!(lib_colors.contains("Rgb(255, 0, 127)"), "{lib_colors:?}");
}
