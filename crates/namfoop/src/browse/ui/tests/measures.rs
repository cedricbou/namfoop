//! **La ligne de mesures** (`docs/design/regles-interface.md` § 7) : chaque indicateur de part et
//! d'autre de son seuil, la saturation, ce qui cède sur 80 colonnes, et la même ligne dans les
//! trois espaces et sur scène.

use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Color;
use ratatui::widgets::Paragraph;
use ratatui::Terminal;

use super::super::measures::{line, Held, View, HOLD_MS, INDICATORS, LIMITER_DB, LOAD_PERCENT};
use super::super::{render, Status};
use super::set::{concert, staged};
use crate::browse::state::tests::sample;
use crate::theme;
use crate::tui::Key;

const VIEW: View = View { accent: theme::Accent::Set, to_model_db: None, rescued: false };

/// Des mesures ordinaires : la basse joue, rien ne sort du normal.
fn playing() -> Status {
    Status {
        in_peak: dsp::db_to_gain(-17.3),
        out_peak: dsp::db_to_gain(-18.5),
        load: 0.15,
        load_peak: 0.42,
        ..Default::default()
    }
}

fn draw(st: &Status, view: &View, width: u16) -> Buffer {
    let mut t = Terminal::new(TestBackend::new(width, 1)).unwrap();
    t.draw(|f| f.render_widget(Paragraph::new(line(st, view, width)), f.area())).unwrap();
    t.backend().buffer().clone()
}

fn text(buf: &Buffer) -> String {
    (0..buf.area.width).map(|x| buf[(x, 0)].symbol()).collect()
}

/// Les couleurs (texte, fond) de la cellule où commence `what`.
fn colors(buf: &Buffer, what: &str) -> (Color, Color) {
    let t = text(buf);
    let at = t.find(what).unwrap_or_else(|| panic!("« {what} » manque : {t}"));
    let cell = &buf[(t[..at].chars().count() as u16, 0)];
    (cell.fg, cell.bg)
}

#[test]
fn at_rest_the_three_indicators_read_in_grey_at_the_right_of_the_levels() {
    let buf = draw(&playing(), &VIEW, 111);
    let t = text(&buf);
    assert_eq!(
        t.trim_end(),
        " in █████████░░░  −17,3 dB   out ████████░░░░  −18,5 dB            \
         limiteur 0 dB   charge 15 %   craquements 0"
    );
    assert_eq!(t.trim_end().chars().count(), 110, "alignés à droite, une cellule de marge : {t}");
    for i in &INDICATORS {
        assert_eq!(colors(&buf, i.name), (theme::dim(), theme::inherit()), "{} : le nom en gris", i.name);
    }
    for value in ["0 dB", "15 %"] {
        assert_eq!(colors(&buf, value), (theme::inherit(), theme::inherit()), "{value} : la valeur en clair");
    }
}

/// Les trois seuils, de part et d'autre : en dessous le nom en gris, à partir du seuil le nom en
/// capitales et la valeur dans l'aplat de l'alarme.
#[test]
fn each_indicator_turns_into_a_flat_when_it_leaves_the_normal() {
    let flat = |alarm: Color| (theme::on_accent(), alarm);
    let rest = (theme::dim(), theme::inherit());

    // le limiteur : au-delà de 0,05 dB de réduction
    let at = |limiter: f32| draw(&Status { limiter, ..playing() }, &VIEW, 111);
    assert_eq!(colors(&at(0.0), "limiteur 0 dB"), rest);
    assert_eq!(colors(&at(LIMITER_DB), "limiteur 0 dB"), rest, "au seuil, il ne travaille pas encore");
    assert_eq!(colors(&at(0.06), " LIMITEUR −0,1 dB "), flat(theme::clip()));
    assert_eq!(colors(&at(2.3), " LIMITEUR −2,3 dB "), flat(theme::clip()));
    assert!(!text(&at(2.3)).contains("limiteur"), "{}", text(&at(2.3)));

    // la charge : quand sa pointe atteint 80 %, telle qu'on la lit ; l'aplat écrit la pointe
    assert_eq!(LOAD_PERCENT, 80.0);
    let at = |load_peak: f32| draw(&Status { load_peak, ..playing() }, &VIEW, 111);
    assert_eq!(colors(&at(0.79), "charge 15 %"), rest);
    assert_eq!(colors(&at(0.80), " CHARGE 80 % "), flat(theme::warn()));
    assert_eq!(colors(&at(0.86), " CHARGE 86 % "), flat(theme::warn()));
    assert_eq!(colors(&at(1.04), " CHARGE 104 % "), flat(theme::warn()));

    // les craquements : dès le premier
    let at = |xruns: u64| draw(&Status { xruns, ..playing() }, &VIEW, 111);
    assert_eq!(colors(&at(0), "craquements 0"), rest);
    assert_eq!(colors(&at(1), " CRAQUEMENTS 1 "), flat(theme::error()));
    assert_eq!(colors(&at(3), " CRAQUEMENTS 3 "), flat(theme::error()));

    // les trois à la fois, comme la maquette les écrit
    let buf = draw(&Status { limiter: 2.3, load_peak: 0.86, xruns: 3, ..playing() }, &VIEW, 111);
    assert!(
        text(&buf).ends_with("    LIMITEUR −2,3 dB     CHARGE 86 %     CRAQUEMENTS 3  "),
        "{}",
        text(&buf)
    );
}

/// Une entrée qui sature : sa barre et sa valeur sont rouges, et rien d'autre ne le marque.
#[test]
fn a_saturated_input_shows_by_its_red_bar_and_value_alone() {
    let red = theme::meter_clip();
    let buf = draw(&Status { in_peak: dsp::db_to_gain(-0.1), ..playing() }, &VIEW, 111);
    let t = text(&buf);
    assert!(t.starts_with(" in ████████████   −0,1 dB   out "), "{t}");
    assert_eq!(colors(&buf, "████").0, red, "la barre");
    assert_eq!(colors(&buf, "−0,1 dB").0, red, "la valeur");
    assert!(!t.contains("CLIP") && !t.contains('['), "aucune autre marque : {t}");
    // la sortie, elle, ne sature pas : sa valeur reste en clair
    assert_eq!(colors(&buf, "−18,5 dB").0, theme::inherit());
    // en dessous de la saturation, la valeur de l'entrée aussi
    let buf = draw(&playing(), &VIEW, 111);
    assert_eq!(colors(&buf, "−17,3 dB").0, theme::inherit());
}

/// Ce que reçoit le modèle écouté se lit après l'entrée ; sans signal, rien ne lui arrive.
#[test]
fn what_the_model_receives_follows_the_input() {
    let view = View { accent: theme::Accent::Library, to_model_db: Some(-21.5), rescued: false };
    let t = text(&draw(&Status { in_peak: dsp::db_to_gain(-9.0), ..Default::default() }, &view, 140));
    assert!(t.contains("−9,0 dB → modèle −30 dB   out "), "{t}");
    let t = text(&draw(&Status::default(), &view, 140));
    assert!(t.contains("−inf dB → modèle −inf dB   out "), "{t}");
}

/// **Sur 80 colonnes la ligne tient** : rien n'est coupé, quelque chose cède. Ce que reçoit le
/// modèle d'abord, puis la largeur des barres, puis les indicateurs au repos — jamais les décibels
/// des niveaux, ni un indicateur hors du normal.
#[test]
fn on_80_columns_the_line_fits_and_what_leaves_the_normal_never_yields() {
    let view = View { accent: theme::Accent::Chain, to_model_db: Some(-21.5), rescued: false };
    let fits = |st: &Status| {
        let whole: String = line(st, &view, 80).spans.iter().map(|s| s.content.as_ref()).collect();
        let shown = text(&draw(st, &view, 80));
        assert_eq!(shown.trim_end(), whole.trim_end(), "rien n'est coupé");
        assert!(whole.chars().count() <= 79, "une cellule de marge : {whole}");
        assert!(shown.contains("−17,3 dB") && shown.contains("−18,5 dB"), "les niveaux restent : {shown}");
        shown
    };

    // au repos : le modèle et `craquements 0` cèdent, les barres raccourcissent
    let t = fits(&playing());
    assert_eq!(
        t.trim_end(),
        " in ██████░░░  −17,3 dB   out ██████░░░  −18,5 dB   limiteur 0 dB   charge 15 %"
    );

    // un craquement : il se lit, et c'est `limiteur 0 dB` qui lui laisse la place
    let t = fits(&Status { xruns: 3, ..playing() });
    assert!(t.trim_end().ends_with("   charge 15 %    CRAQUEMENTS 3"), "{t}");
    assert!(!t.contains("limiteur"), "{t}");

    // le limiteur travaille : il se lit, à la place de `craquements 0`
    let t = fits(&Status { limiter: 2.3, ..playing() });
    assert!(t.trim_end().ends_with("    LIMITEUR −2,3 dB    charge 15 %"), "{t}");

    // deux indicateurs hors du normal : les niveaux gardent leurs barres et leurs décibels
    let t = fits(&Status { limiter: 2.3, xruns: 3, ..playing() });
    assert!(t.trim_end().ends_with("    LIMITEUR −2,3 dB     CRAQUEMENTS 3"), "{t}");
    assert!(t.starts_with(" in ███░  −17,3 dB   out ███░  −18,5 dB "), "des barres courtes : {t}");
    assert!(!t.contains("charge"), "{t}");
}

/// **Tout sort du normal à la fois, sur 80 colonnes** : les trois aplats se lisent en entier, et
/// ce sont les niveaux qui s'effacent — les barres, puis la sortie. L'entrée garde ses décibels :
/// c'est elle qui dit une saturation.
#[test]
fn when_everything_leaves_the_normal_the_levels_make_room() {
    let st = Status { limiter: 12.3, load_peak: 1.04, xruns: 123, ..playing() };
    let t = text(&draw(&st, &VIEW, 80));
    assert_eq!(
        t.trim_end(),
        " in   −17,3 dB          LIMITEUR −12,3 dB     CHARGE 104 %     CRAQUEMENTS 123"
    );
    // dès que la place revient, la sortie puis les barres reviennent
    let t = text(&draw(&st, &VIEW, 92));
    assert!(t.starts_with(" in   −17,3 dB   out   −18,5 dB "), "{t}");
    let t = text(&draw(&st, &VIEW, 100));
    assert!(t.starts_with(" in ███░  −17,3 dB   out ███░  −18,5 dB "), "{t}");
    let t = text(&draw(&st, &VIEW, 120));
    assert!(t.starts_with(" in ██████") && t.contains(" out ██████"), "{t}");
    assert!(t.ends_with(" LIMITEUR −12,3 dB     CHARGE 104 %     CRAQUEMENTS 123  "), "{t}");
}

/// **La carte débranchée**, ou bloquée, se lit à la place des niveaux, qui n'ont plus rien à mesurer, dans les
/// trois espaces et sur scène ; rien ne la fait céder, même sur 80 colonnes.
#[test]
fn an_unplugged_card_takes_the_place_of_the_levels() {
    let st = Status { card_gone: true, ..playing() };
    let buf = draw(&st, &VIEW, 111);
    assert_eq!(colors(&buf, " CARTE DÉBRANCHÉE "), (theme::on_accent(), theme::error()));
    let t = text(&buf);
    assert!(t.contains("  le son reviendra avec elle") && !t.contains(" in ") && !t.contains("out"), "{t}");

    let blocked = Status { card_blocked: true, ..st.clone() };
    for width in [80, 111] {
        let buf = draw(&blocked, &VIEW, width);
        assert_eq!(colors(&buf, " CARTE BLOQUÉE "), (theme::on_accent(), theme::error()));
        assert!(!text(&buf).contains("DÉBRANCHÉE"), "{}", text(&buf));
    }

    let all = Status { limiter: 12.3, load_peak: 1.04, xruns: 123, ..st.clone() };
    let t = text(&draw(&all, &VIEW, 80));
    assert!(t.starts_with("  CARTE DÉBRANCHÉE ") && t.contains(" CRAQUEMENTS 123 "), "{t}");

    let mut s = sample();
    for key in ['1', '2', '3'] {
        s.on_key(Key::Char(key));
        let t = crate::tui::screen_text(80, 25, |f| render(&s, &st, f));
        assert!(t.contains(" CARTE DÉBRANCHÉE "), "espace {key} :\n{t}");
    }
    let mut stage = staged(concert(), Some((1, 0)));
    stage.locked = true;
    let t = crate::tui::screen_text(80, 25, |f| render(&stage, &st, f));
    assert!(t.contains(" CARTE DÉBRANCHÉE "), "la scène :\n{t}");
}

/// **Le son de secours** : l'aplat rouge devant les niveaux, qui restent à lire, dans les trois
/// espaces et sur scène ; rien ne le fait céder, même sur 80 colonnes. La ligne de message dit quoi
/// faire tant que ça dure, et tout s'éteint avec lui.
#[test]
fn the_rescue_sound_shows_until_it_ends() {
    let (st, view) = (playing(), View { rescued: true, ..VIEW });
    let buf = draw(&st, &view, 111);
    assert_eq!(colors(&buf, " SON DE SECOURS "), (theme::on_accent(), theme::error()));
    assert!(text(&buf).contains(" in ") && text(&buf).contains(" out "), "{}", text(&buf));
    let all = Status { limiter: 12.3, load_peak: 1.04, xruns: 123, ..st.clone() };
    let t = text(&draw(&all, &view, 80));
    assert!(t.contains(" SON DE SECOURS ") && t.contains(" CRAQUEMENTS 123 "), "{t}");

    let line = "✕ Trop lourd · basse en direct · changer de son";
    let mut stage = staged(concert(), Some((1, 0)));
    stage.locked = true;
    let spaces = ['1', '2', '3'].map(|key| {
        let mut s = sample();
        s.on_key(Key::Char(key));
        s
    });
    for mut s in spaces.into_iter().chain([stage]) {
        s.message.clear();
        s.set_rescued(true);
        let now = s.now();
        s.tick(now + 60_000);
        let t = crate::tui::screen_text(80, 25, |f| render(&s, &st, f));
        assert!(t.contains(" SON DE SECOURS ") && t.contains(line), "{:?} :\n{t}", s.space);
        if s.space == crate::browse::state::space::Space::Library {
            s.on_key(Key::Char('r'));
            assert!(matches!(s.message.line(), Some((_, None))), "l'A/B répond sans durée");
            let t = crate::tui::screen_text(80, 25, |f| render(&s, &st, f));
            assert!(t.contains(line), "un message sans durée ne cache pas la consigne :\n{t}");
        }
        let gone = Status { card_gone: true, ..playing() };
        let t = crate::tui::screen_text(80, 25, |f| render(&s, &gone, f));
        assert!(t.contains("CARTE DÉBRANCHÉE") && !t.contains(line), "sans carte :\n{t}");
        s.message.clear();
        s.set_rescued(false);
        let t = crate::tui::screen_text(80, 25, |f| render(&s, &playing(), f));
        assert!(!t.contains("SECOURS") && !t.contains(line), "{:?} :\n{t}", s.space);
    }
}

/// À mesure que l'écran s'élargit, tout revient : les trois indicateurs, les barres entières,
/// puis ce que reçoit le modèle.
#[test]
fn everything_comes_back_as_the_screen_widens() {
    let view = View { accent: theme::Accent::Chain, to_model_db: Some(-21.5), rescued: false };
    let at = |w: u16| text(&draw(&playing(), &view, w));
    for w in 80..=160 {
        let t = at(w);
        assert!(t.contains("charge 15 %"), "{w} : la charge, le nombre qui sert à régler : {t}");
        assert_eq!(t.trim_end().chars().count(), w as usize - 1, "{w} : aligné à droite : {t}");
    }
    let t = at(100);
    assert!(t.contains("limiteur 0 dB   charge 15 %   craquements 0") && !t.contains("modèle"), "{t}");
    let t = at(120);
    assert!(t.contains("→ modèle −39 dB") && t.contains("████████░░░░"), "{t}");
    assert!(t.ends_with("limiteur 0 dB   charge 15 %   craquements 0 "), "{t}");
}

/// La même ligne dans les trois espaces et sur scène ; la scène ne montre pas ce que reçoit le
/// modèle.
#[test]
fn the_same_line_in_the_three_spaces_and_on_stage() {
    let st = Status { limiter: 2.3, trim_db: -21.5, ..playing() };
    let shot = |s: &crate::browse::state::State| crate::tui::screen_text(140, 30, |f| render(s, &st, f));
    let expected = " LIMITEUR −2,3 dB    charge 15 %   craquements 0";

    let mut s = sample();
    s.on_key(Key::Down);
    s.on_key(Key::Down);
    s.on_key(Key::Enter); // un modèle écouté au banc
    for (space, key) in [("Bibliothèque", '1'), ("Chaîne", '2'), ("Set", '3')] {
        s.on_key(Key::Char(key));
        let t = shot(&s);
        assert!(t.contains(expected), "{space} :\n{t}");
        assert!(t.contains("→ modèle −"), "{space} : ce que reçoit le modèle :\n{t}");
        for old in ["lim ", "dsp ", "xruns"] {
            assert!(!t.contains(old), "{space} : « {old} » est resté :\n{t}");
        }
    }

    let mut stage = staged(concert(), Some((1, 0)));
    stage.model = s.model;
    let t = shot(&stage);
    assert!(t.contains("→ modèle −"), "l'espace Set le montre :\n{t}");
    stage.locked = true;
    let t = shot(&stage);
    assert!(t.contains(expected), "la scène :\n{t}");
    assert!(!t.contains("modèle"), "la scène ne montre pas ce que reçoit le modèle :\n{t}");
}

/// **Au repos, la charge dit ce que la chaîne coûte d'habitude**, pas sa pointe : des blocs isolés
/// à 70 % (la fréquence du processeur qui baisse entre deux blocs) laissent lire `charge 24 %`.
/// Une pointe qui approche du craquement allume l'aplat, et c'est elle qu'il écrit.
#[test]
fn at_rest_the_load_is_the_usual_cost_and_the_flat_tells_the_peak() {
    let at = |load_peak: f32| text(&draw(&Status { load: 0.24, load_peak, ..playing() }, &VIEW, 111));
    let t = at(0.70);
    assert!(t.contains("charge 24 %") && !t.contains("70"), "{t}");
    let t = at(0.92);
    assert!(t.contains(" CHARGE 92 % ") && !t.contains("24 %"), "{t}");
}

/// Une pointe de charge reste lisible : elle tient une demi-seconde à sa valeur, puis retombe.
#[test]
fn a_peak_is_held_then_falls() {
    let mut held = Held::default();
    assert_eq!(held.update(1.0, 0, 0.9), 1.0);
    // la mesure est retombée, l'affichage tient
    assert_eq!(held.update(0.2, 30, 0.9), 1.0);
    assert_eq!(held.update(0.2, HOLD_MS - 1, 0.9), 1.0);
    // le maintien passé, elle retombe par paliers, jamais sous la mesure
    assert!((held.update(0.2, HOLD_MS, 0.9) - 0.9).abs() < 1e-6);
    assert!((held.update(0.2, HOLD_MS + 30, 0.9) - 0.81).abs() < 1e-6);
    let mut last = 1.0;
    for k in 2..200 {
        last = held.update(0.2, HOLD_MS + 30 * k, 0.9);
    }
    assert!((last - 0.2).abs() < 1e-6, "elle s'arrête à la mesure : {last}");
}

/// Des pointes rapprochées donnent un aplat stable : chaque pointe relance le maintien, et une
/// mesure plus haute s'affiche tout de suite.
#[test]
fn close_peaks_do_not_flicker_and_a_higher_one_shows_at_once() {
    let mut held = Held::default();
    let mut st = playing();
    for (k, now) in (0..40).map(|k| (k, 30 * k as u64)) {
        // une pointe à 100 % tous les 300 ms, 20 % le reste du temps
        let measured = if k % 10 == 0 { 1.0 } else { 0.2 };
        st.load = held.update(measured, now, 0.9);
        let charge = INDICATORS.iter().find(|i| i.name == "charge").expect("la charge");
        assert!((charge.read)(&st) >= LOAD_PERCENT, "à {now} ms l'aplat s'éteindrait : {}", st.load);
    }
    let mut held = Held::default();
    held.update(0.5, 0, 0.9);
    assert_eq!(held.update(0.9, 10, 0.9), 0.9);
}
