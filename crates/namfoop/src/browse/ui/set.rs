//! **La vue scène** (§ 6 de `docs/design/set.md`) : la set list à gauche, le cadre du
//! morceau à droite, tous deux sur toute la hauteur — la hauteur sert à **voir venir**, la largeur
//! au texte du prompteur (son contenu est l'US 6a, sa bande de battue l'US 6b).
//!
//! Trois largeurs (§ 6) : au-delà de 100 colonnes la set list fait 44 colonnes ; en dessous elle
//! se réduit à 30 ; sous 70 elle disparaît au profit d'une seule ligne au-dessus du cadre, qui
//! prend alors toute la largeur. Sur scène, un écran étroit ne doit pas cacher ce qu'on joue — et
//! **la grille passe avant la set list** : quand la plus large ligne de mesures du morceau ne
//! tient pas à côté d'elle, la set list passe à 30 colonnes, puis seulement se replie (§ 4 de
//! `docs/design/prompteur.md`). Réduite, elle garde le précédent, le suivant et le morceau visé.
//!
//! Le prompteur lui-même est dessiné par `ui/prompt.rs`.
//!
//! **L'édition** (`e`, § 8) remplace les deux colonnes par **une** table pleine largeur :
//! on y voit les PC, les tempos, les sons et leurs volumes de **tous** les morceaux à la fois,
//! parce que bâtir une set list, c'est comparer des lignes entre elles. Le prompteur est masqué.

use crate::notice::{self, Target};
use crate::theme;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Block, Borders, Clear, Paragraph};
use ratatui::Frame;

use super::super::state::bindings;
use super::super::state::set::edit::Edit;
use super::super::state::set::ActiveSet;
use super::super::state::State;
use super::beat::band_lines;
use super::prompt::{grid_width, prompt_lines};

/// En dessous, la set list se réduit (§ 6).
const WIDE: u16 = 100;
/// En dessous, elle disparaît au profit d'une ligne compacte.
const NARROW: u16 = 70;
const LIST_WIDE: u16 = 44;
const LIST_NARROW: u16 = 30;

pub fn render(s: &State, f: &mut Frame, area: Rect) {
    let Some(set) = s.set.as_ref() else {
        let lines = vec![
            Line::raw(""),
            Line::styled("   Aucun set actif.", Style::new().fg(theme::text())),
            Line::raw(""),
            Line::styled("   L : choisir un set de concert.", Style::new().fg(theme::dim())),
            Line::styled(
                "   Un set liste les morceaux d'un concert et leurs sons (guide, § 11).",
                Style::new().fg(theme::dim()),
            ),
        ];
        f.render_widget(Paragraph::new(lines).block(frame_block(" ♪ Set ")), area);
        return;
    };
    // l'édition prend toute la largeur : c'est un autre écran, pas une décoration (§ 8)
    if let Some(edit) = s.set_edit.as_ref() {
        render_edit(set, edit, f, area);
        return;
    }
    match list_width(s, set, area) {
        None => {
            // trop étroit pour deux colonnes : une ligne dit l'essentiel, le cadre prend le reste
            let [line, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(3)]).areas(area);
            f.render_widget(Paragraph::new(compact_line(s, set)), line);
            render_song(s, set, f, rest);
        }
        Some(list_w) => {
            let [left, right] =
                Layout::horizontal([Constraint::Length(list_w), Constraint::Min(20)]).areas(area);
            render_list(s, set, f, left);
            render_song(s, set, f, right);
        }
    }
}

/// La largeur de la set list, ou `None` quand elle se replie en une ligne : sous 70 colonnes, ou
/// quand la grille du morceau joué ne tiendrait pas même à côté d'une liste réduite (§ 4 de
/// `prompteur.md`). Entre les deux, elle se **réduit** à 30 colonnes plutôt que de se replier :
/// repliée, elle ne montre plus ni le morceau précédent ni celui qu'on vise avec ↑↓.
fn list_width(s: &State, set: &ActiveSet, area: Rect) -> Option<u16> {
    if area.width < NARROW {
        return None;
    }
    let grid = set.at.and_then(|at| s.prompt_of(at.0)).and_then(|l| l.prompt()).map(grid_width).unwrap_or(0);
    // la colonne du prompteur perd ses deux bordures et un espace de chaque côté
    let fits = |list_w: u16| grid + 4 <= area.width.saturating_sub(list_w) as usize;
    let widest = if area.width >= WIDE { LIST_WIDE } else { LIST_NARROW };
    [widest, LIST_NARROW].into_iter().find(|w| fits(*w))
}

/// `2/6 Le Phare ● Fuzz Face → 3 Néon` : ce que montre un terminal trop étroit pour la set list.
fn compact_line(s: &State, set: &ActiveSet) -> Line<'static> {
    let Some(at) = set.at else {
        return Line::styled(" aucun son joué — Entrée joue le morceau visé", Style::new().fg(theme::text()));
    };
    let songs = set.spec.songs.len();
    let title = set.spec.songs.get(at.0).map(|x| x.label()).unwrap_or("?");
    let sound = sound_name(set, at);
    let next = set
        .step(true)
        .map(|n| {
            if n.0 == at.0 {
                format!(" → {}", sound_name(set, n))
            } else {
                format!(" → {} {}", n.0 + 1, set.spec.songs[n.0].label())
            }
        })
        .unwrap_or_else(|| " → fin du set".into());
    // sans set list, c'est cette ligne qui porte le morceau, le curseur et le son joué
    let mut on_song = vec![Target::Song(at.0)];
    if set.cursor == at.0 {
        on_song.push(Target::Cursor);
    }
    let on_sound = Target::Sound(at.0, at.1);
    Line::from(vec![
        Span::styled(
            format!(" {}/{songs} {title} ", at.0 + 1,),
            said(s, &on_song, Style::new().add_modifier(Modifier::BOLD)),
        ),
        Span::styled(
            format!("{} {sound}", notice::ui::mark(&s.message, on_sound).unwrap_or("●")),
            said(s, &[on_sound], Style::new().fg(theme::set())),
        ),
        Span::styled(next, Style::new().fg(theme::dim())),
    ])
}

/// Le style d'un élément de la set list que des messages peuvent viser : l'éclat allumé sur lui,
/// le signe qu'il garde, sinon `rest` — tout vient de `notice::ui`.
fn said(s: &State, targets: &[Target], rest: Style) -> Style {
    notice::ui::style(&s.message, s.now(), targets, rest)
}

/// Le nom du preset d'un son, tel que la bibliothèque le connaît.
fn sound_name(set: &ActiveSet, at: (usize, usize)) -> String {
    set.sound_name(at)
}

fn frame_block(title: &str) -> Block<'_> {
    Block::default()
        .borders(Borders::ALL)
        .title(title.to_string())
        .border_style(Style::new().fg(theme::dim()))
}

/// La **colonne set list** : une ligne par morceau, l'essentiel seulement. Le morceau joué porte
/// `▶` et **déplie ses sons** ; la fenêtre commence **un morceau avant** celui qu'on joue, pour
/// que tout le reste de la hauteur montre ce qui vient (§ 6).
fn render_list(s: &State, set: &ActiveSet, f: &mut Frame, area: Rect) {
    let w = area.width.saturating_sub(4) as usize;
    let mut lines: Vec<Line> = Vec::new();
    let playing = set.at.map(|(i, _)| i);
    let untitled = set.spec.songs.len() == 1 && set.spec.songs[0].title.is_none();
    // un set sans titres : la colonne liste directement les sons (§ 6)
    let from = if untitled { 0 } else { playing.unwrap_or(set.cursor).saturating_sub(1) };
    for (i, song) in set.spec.songs.iter().enumerate().skip(from) {
        if !untitled {
            lines.push(song_line(s, set, i, song, w, playing == Some(i)));
        }
        let aimed = s.aim.is_some_and(|a| a.song == i);
        let open = playing == Some(i) || set.is_expanded(i) || untitled || aimed;
        if open {
            for (k, sound) in song.sounds.iter().enumerate() {
                let here = set.at == Some((i, k));
                let missing = set.slot((i, k)).is_none();
                // un son refusé ou qui n'a pas chargé garde son signe à la place du rond
                let on_sound = Target::Sound(i, k);
                let kept = notice::ui::mark(&s.message, on_sound);
                let mark = kept.unwrap_or(if here { "●" } else { "○" });
                let detail = if set.is_expanded(i) {
                    let vol = if sound.volume_db != 0.0 {
                        format!(" {}", crate::num::db_signed(sound.volume_db, 1))
                    } else {
                        String::new()
                    };
                    format!("    CC69:{k}{vol}")
                } else {
                    String::new()
                };
                // le morceau visé : ses sons sous le switch qui les jouerait (① ② ③)
                if aimed && !here {
                    let n = kept.unwrap_or(["①", "②", "③"].get(k).copied().unwrap_or("·"));
                    let text = format!("      {n} {}", clip(&sound.preset, w));
                    let rest = if missing { Style::new().fg(theme::warn()) } else { theme::aimed() };
                    lines.push(Line::styled(text, said(s, &[on_sound], rest)));
                    continue;
                }
                let text = format!("      {mark} {}{detail}", clip(&sound.preset, w));
                let rest = match (here, missing) {
                    (_, true) => Style::new().fg(theme::warn()),
                    (true, _) => {
                        Style::new().fg(theme::on_accent()).bg(theme::set()).add_modifier(Modifier::BOLD)
                    }
                    _ => Style::new().fg(theme::text()),
                };
                lines.push(Line::styled(text, said(s, &[on_sound], rest)));
            }
            if set.is_expanded(i) {
                let pc = song.pc.map(|p| format!("PC {p}")).unwrap_or_else(|| "sans PC".into());
                let prompt = match song.prompt.as_deref() {
                    Some(_) => " · prompteur",
                    None => "",
                };
                lines.push(Line::styled(format!("      {pc}{prompt}"), Style::new().fg(theme::dim())));
            }
        }
    }
    // ce qui déborde : on le dit, plutôt que de le couper en silence
    let room = area.height.saturating_sub(2) as usize;
    if lines.len() > room {
        let hidden = lines.len() + 1 - room;
        lines.truncate(room.saturating_sub(1));
        lines.push(Line::styled(format!("   … {hidden} lignes plus bas"), Style::new().fg(theme::dim())));
    }
    let place = match set.at {
        Some((i, _)) => format!(" · {}/{}", i + 1, set.spec.songs.len()),
        None => String::new(),
    };
    let title = format!(" ♪ {}{place} ", clip(&set_title(set), area.width.saturating_sub(8) as usize));
    f.render_widget(Paragraph::new(lines).block(frame_block(&title)), area);
}

fn set_title(set: &ActiveSet) -> String {
    if set.spec.name.trim().is_empty() {
        set.stem.clone()
    } else {
        set.spec.name.clone()
    }
}

/// Une ligne de morceau : n°, titre, tempo (`♩---` s'il suit les presets), la mesure si elle n'est
/// pas 4/4, `≡` s'il a un prompteur.
fn song_line(
    s: &State,
    set: &ActiveSet,
    i: usize,
    song: &library::set::Song,
    w: usize,
    playing: bool,
) -> Line<'static> {
    let tempo = match song.tempo_bpm {
        Some(b) => format!("♩{b:.0}"),
        None => "♩---".into(),
    };
    let time = match song.time_sig() {
        t if t == library::set::TimeSig::COMMON => String::new(),
        t => format!(" {t}"),
    };
    let prompt = if song.prompt.is_some() { " ≡" } else { "" };
    let aimed_foot = s.aim.is_some_and(|a| a.song == i);
    let mark = if playing {
        "▶"
    } else if aimed_foot {
        "→"
    } else {
        " "
    };
    let title_w = w.saturating_sub(16);
    let text = format!(
        " {mark} {} {:<title_w$} {tempo:>5}{time}{prompt}",
        i + 1,
        clip(song.label(), title_w),
        title_w = title_w
    );
    let aimed = s.space == super::super::state::space::Space::Set && set.cursor == i;
    let rest = match (playing, aimed) {
        (true, _) => Style::new().fg(theme::set()).add_modifier(Modifier::BOLD),
        _ if aimed_foot => theme::aimed(),
        (_, true) => Style::new().fg(theme::on_accent()).bg(theme::dim()),
        _ => Style::new().fg(theme::text()),
    };
    // la ligne est un morceau, et le curseur quand il y est
    let mut targets = vec![Target::Song(i)];
    if set.cursor == i {
        targets.push(Target::Cursor);
    }
    Line::styled(text, said(s, &targets, rest))
}

/// Le **cadre du morceau** : ce qu'on joue, ce que fera le prochain appui, la place du prompteur,
/// puis **le morceau suivant**. Le texte du prompteur est l'US 6a, la bande de battue l'US 6b.
fn render_song(s: &State, set: &ActiveSet, f: &mut Frame, area: Rect) {
    if let Some(a) = s.aim {
        return render_aim(s, set, a.song, f, area);
    }
    let Some(at) = set.at else {
        let lines = vec![
            Line::raw(""),
            Line::styled("   ↑↓ viser un morceau, Entrée le jouer.", Style::new().fg(theme::text())),
            Line::styled("   PgDn / PgUp : son suivant / précédent.", Style::new().fg(theme::dim())),
        ];
        f.render_widget(Paragraph::new(lines).block(frame_block(" aucun son joué ")), area);
        return;
    };
    let songs = set.spec.songs.len();
    let sounds = set.spec.songs.get(at.0).map(|x| x.sounds.len()).unwrap_or(0);
    // **ce que fera `PgDn`** : le son suivant, et son morceau quand il en change — le nom d'un preset
    // seul ne dit pas quel morceau va partir. Si la place manque, c'est le preset qui se coupe.
    let next = set.step(true).map(|n| (n.0 != at.0, n));
    // un set sans titres (le show à sons) n'a pas de morceau à nommer : on ne met pas de titre
    // fantôme à la place (§ 2, § 6)
    let untitled = songs == 1 && set.spec.songs[0].title.is_none();
    // la tonalité suit le nom du morceau, quand son prompteur la donne (§ 4 de `prompteur.md`)
    let key = s
        .prompt_of(at.0)
        .and_then(|l| l.prompt())
        .and_then(|p| p.key.as_deref())
        .map(|k| format!("{k} · "))
        .unwrap_or_default();
    let who = if untitled {
        String::new()
    } else {
        format!("{} · {} · {key}", at.0 + 1, set.spec.songs.get(at.0).map(|x| x.label()).unwrap_or("?"))
    };
    let head = format!(" {who}son {}/{sounds} {} · PgDn : ", at.1 + 1, sound_name(set, at));
    let (song, preset) = match next {
        Some((true, n)) => {
            let title = set.spec.songs.get(n.0).map(|x| x.label()).unwrap_or("?");
            (format!("{} · {title} ● ", n.0 + 1), sound_name(set, n))
        }
        Some((false, n)) => (String::new(), sound_name(set, n)),
        None => (String::new(), "fin du set".into()),
    };
    let room = (area.width as usize).saturating_sub(4 + head.chars().count() + song.chars().count() + 1);
    let title = format!("{head}{song}{} ", clip(&preset, room.max(4)));
    let mut lines: Vec<Line> = Vec::new();
    // **la bande de battue** (§ 11), en tête de la colonne : c'est elle qu'on regarde en jouant
    let w = area.width.saturating_sub(4) as usize;
    lines.extend(band_lines(s, w));
    lines.push(Line::raw(""));
    // le texte du morceau (§ 10) : ce qui reste de hauteur lui revient, moins la place du
    // morceau suivant (4 lignes) qu'on garde pour voir venir
    let room = (area.height as usize).saturating_sub(8);
    lines.extend(prompt_lines(s, set, at, area.width.saturating_sub(4) as usize, room));
    // le morceau suivant, pour voir venir (§ 6)
    let next = next_song_lines(s, set, at, false);
    if !next.is_empty() {
        lines.push(Line::raw(""));
        lines.extend(next);
    }
    f.render_widget(
        Paragraph::new(lines).block(frame_block(&clip(&title, area.width.saturating_sub(4) as usize))),
        area,
    );
}

/// **Le morceau visé au pied** (`pilotage-au-pied.md` § 5) à la place du prompteur : son titre, le
/// son que chaque switch jouerait, et ce qui joue — rien n'a encore changé à l'oreille.
fn render_aim(s: &State, set: &ActiveSet, song: usize, f: &mut Frame, area: Rect) {
    let Some(sp) = set.spec.songs.get(song) else { return };
    let name = |k: usize| set.slot((song, k)).and_then(|p| s.presets.get(p)).map(|p| p.name.clone());
    let switches: Vec<String> = ["①", "②", "③"]
        .iter()
        .enumerate()
        .map(|(k, n)| format!("{n} {}", name(k).unwrap_or_else(|| "—".into())))
        .collect();
    let title = format!(" → {} {}   {}   ④ annuler ", song + 1, sp.label(), switches.join(" · "));
    let tempo = sp.tempo_bpm.map(|b| format!("   ♩{b:.0}")).unwrap_or_default();
    let mut lines =
        vec![Line::styled(format!(" {} {}{tempo}", song + 1, sp.label()), theme::aimed()), Line::raw("")];
    for (k, n) in ["①", "②", "③"].iter().enumerate() {
        if let Some(p) = name(k) {
            lines.push(Line::styled(format!("    {n} {p}"), theme::aimed()));
        }
    }
    lines.push(Line::raw(""));
    let playing = match set.at {
        Some(at) => format!(
            " tu joues : {} · {}",
            set.spec.songs.get(at.0).map(|x| x.label()).unwrap_or("?"),
            sound_name(set, at)
        ),
        None => " tu ne joues encore rien".into(),
    };
    lines.push(Line::styled(playing, Style::new().fg(theme::set())));
    f.render_widget(
        Paragraph::new(lines).block(frame_block(&clip(&title, area.width.saturating_sub(4) as usize))),
        area,
    );
}

/// **Le morceau suivant** : son titre et ses sons — et, sous l'accordeur (`with_cue`), ses
/// premières lignes, dont une cue de scénette garde son jaune (`docs/design/accordeur.md` § 4).
/// Vide en fin de set.
fn next_song_lines(s: &State, set: &ActiveSet, at: (usize, usize), with_cue: bool) -> Vec<Line<'static>> {
    let n = at.0 + 1;
    let Some(song) = set.spec.songs.get(n) else { return Vec::new() };
    let mut lines = vec![Line::styled(
        format!(
            " ── ensuite (→) : {} · {}  {}",
            n + 1,
            song.label(),
            song.tempo_bpm.map(|b| format!("♩{b:.0}")).unwrap_or_default()
        ),
        Style::new().fg(theme::dim()),
    )];
    for sound in &song.sounds {
        lines.push(Line::styled(format!("     {}", sound.preset), Style::new().fg(theme::dim())));
    }
    if with_cue {
        use crate::browse::state::set::prompt::Loaded;
        if let Some(Loaded::Ok(p)) = s.prompt_of(n) {
            let first = p
                .sections
                .iter()
                .flat_map(|sec| sec.lines.iter())
                .filter(|l| l.cue || !l.text.trim().is_empty())
                .take(2);
            for l in first {
                lines.push(if l.cue {
                    Line::styled(format!("    › {}", l.text), Style::new().fg(theme::cue()))
                } else {
                    Line::styled(format!("    {}", l.text), Style::new().fg(theme::dim()))
                });
            }
        }
    }
    lines
}

/// **Où va l'accordeur** dans l'espace Set : la colonne du prompteur, la set list restant à
/// gauche ; `None` quand il n'y a pas de colonne (pas de set, édition du set) — il prend alors
/// une fenêtre. Le même découpage que [`render`].
pub(super) fn tuner_column(s: &State, area: Rect) -> Option<(Rect, Vec<Line<'static>>)> {
    let set = s.set.as_ref()?;
    if s.set_edit.is_some() {
        return None;
    }
    let below = set.at.map(|at| next_song_lines(s, set, at, true)).unwrap_or_default();
    let Some(list_w) = list_width(s, set, area) else {
        let [_, rest] = Layout::vertical([Constraint::Length(1), Constraint::Min(3)]).areas(area);
        return Some((rest, below));
    };
    let [_, right] = Layout::horizontal([Constraint::Length(list_w), Constraint::Min(20)]).areas(area);
    Some((right, below))
}

/// Tronque à `w` caractères, en comptant des caractères et non des octets.
pub(super) fn clip(s: &str, w: usize) -> String {
    if s.chars().count() <= w {
        return s.to_string();
    }
    s.chars().take(w.saturating_sub(1)).collect::<String>() + "…"
}

// ------------------------------------------------------------- l'édition (`e`, § 8)

/// La table d'édition, **pleine largeur** : PC, tempo, sons et volumes de **tous** les morceaux
/// (§ 8). Le prompteur est masqué — on ne lit pas un texte pendant qu'on bâtit une set list, et
/// c'est cette largeur-là qui permet de voir les sons d'un morceau sur une ligne.
fn render_edit(set: &ActiveSet, edit: &Edit, f: &mut Frame, area: Rect) {
    let w = area.width.saturating_sub(2) as usize;
    let untitled = set.spec.songs.len() == 1 && set.spec.songs[0].title.is_none();
    let title_w = if untitled { 0 } else { (w / 5).clamp(10, 24) };
    let mut lines: Vec<Line> = Vec::new();
    if set.spec.songs.is_empty() {
        lines.push(Line::raw(""));
        lines
            .push(Line::styled("   Set vide : a ajoute un premier morceau.", Style::new().fg(theme::edit())));
    }
    for (i, song) in set.spec.songs.iter().enumerate() {
        lines.push(edit_row(set, edit, i, song, title_w, untitled));
    }
    // le rappel des touches, groupé comme l'écran : ce qui agit sur le morceau, puis sur le son.
    // Le texte vient de la table : la barre du bas, l'aide `h` et ces deux lignes ne
    // peuvent pas se contredire.
    let room = area.height as usize;
    if lines.len() + 4 <= room {
        lines.push(Line::raw(""));
        for part in [bindings::set_edit::SONG, bindings::set_edit::SOUND] {
            let text: Vec<&str> = part.iter().map(|b| b.bar).filter(|b| !b.is_empty()).collect();
            // coupé à la largeur, avec son « … » : un rappel tronqué au milieu d'un mot ferait
            // croire à une touche qui n'existe pas (l'aide `h` donne la liste entière)
            let text = clip(&format!("   {}", text.join("   ")), w);
            lines.push(Line::styled(text, Style::new().fg(theme::dim())));
        }
    }
    let songs = set.spec.songs.len();
    let sounds: usize = set.spec.songs.iter().map(|x| x.sounds.len()).sum();
    let dirty = if set.unsaved() { "  ● non enregistré (S)" } else { "" };
    let title = format!(
        " ✎ ÉDITION — {} · {songs} morceau{} · {sounds} son{}{dirty} ",
        set_title(set),
        if songs > 1 { "x" } else { "" },
        if sounds > 1 { "s" } else { "" },
    );
    f.render_widget(
        Paragraph::new(lines).block(Block::bordered().border_style(Style::new().fg(theme::edit())).title(
            Span::styled(clip(&title, w), Style::new().fg(theme::edit()).add_modifier(Modifier::BOLD)),
        )),
        area,
    );
}

/// Une ligne de la table : `▶ 2  Le Phare   PC 12  ♩ 92  ≡  [Fuzz] +0,5 dB · Néon`.
///
/// Trois marques, et elles ne disent pas la même chose : `▶` le son **joué** (ce qu'on entend),
/// le fond jaune ce qui est **visé** (ce que la prochaine touche changera), et `●` du titre le
/// fait que rien n'est encore écrit.
fn edit_row(
    set: &ActiveSet,
    edit: &Edit,
    i: usize,
    song: &library::set::Song,
    title_w: usize,
    untitled: bool,
) -> Line<'static> {
    let aimed_song = edit.aim.song() == i;
    let aimed_sound = if aimed_song { edit.aim.sound() } else { None };
    let playing = set.at.map(|(j, _)| j) == Some(i);
    let mut spans = vec![Span::styled(
        format!(" {} ", if playing { "▶" } else { " " }),
        Style::new().fg(theme::set()).add_modifier(Modifier::BOLD),
    )];
    // la tête du morceau : n°, titre, PC, tempo, prompteur. Visée (et pas au niveau d'un son) :
    // elle est en vidéo inverse, parce que c'est elle que `r`, `T`, `p`, `X` changent
    let head = if untitled {
        String::new()
    } else {
        format!("{:>2}  {:<title_w$} ", i + 1, clip(song.label(), title_w), title_w = title_w)
    };
    spans.push(Span::styled(
        head,
        match (aimed_song && aimed_sound.is_none(), playing) {
            (true, _) => Style::new().fg(theme::on_accent()).bg(theme::edit()).add_modifier(Modifier::BOLD),
            (_, true) => Style::new().add_modifier(Modifier::BOLD),
            _ => Style::new(),
        },
    ));
    // le PC : sans lui, le morceau n'est pas joignable au pied (§ 7), donc son absence est jaune
    spans.push(match song.pc {
        Some(pc) => Span::styled(format!("PC {pc:<3} "), Style::new().fg(theme::value())),
        None => Span::styled("PC —   ", Style::new().fg(theme::warn())),
    });
    spans.push(match song.tempo_bpm {
        Some(b) => Span::styled(format!("♩{b:<4.0}"), Style::new().fg(theme::value())),
        // `♩---` : le morceau suit le tempo de ses presets (§ 8), ce n'est pas un trou
        None => Span::styled("♩--- ", Style::new().fg(theme::dim())),
    });
    spans.push(Span::styled(if song.prompt.is_some() { "≡ " } else { "  " }, Style::new().fg(theme::dim())));
    if song.sounds.is_empty() {
        spans.push(Span::styled("(aucun son : + pour en ajouter)", Style::new().fg(theme::edit())));
        return Line::from(spans);
    }
    for (k, sound) in song.sounds.iter().enumerate() {
        if k > 0 {
            spans.push(Span::styled(" · ", Style::new().fg(theme::dim())));
        }
        let here = set.at == Some((i, k));
        let missing = set.slot((i, k)).is_none();
        let name = if sound.preset.is_empty() { "(à choisir)".to_string() } else { sound.preset.clone() };
        // le son **joué** est entre crochets : la couleur le dit déjà, mais pas sur une capture
        // d'écran ni pour un œil qui la distingue mal — et c'est l'information la plus importante
        let name = if here { format!("[{name}]") } else { name };
        spans.push(Span::styled(
            name,
            match (aimed_sound == Some(k), here, missing) {
                (true, _, _) => {
                    Style::new().fg(theme::on_accent()).bg(theme::edit()).add_modifier(Modifier::BOLD)
                }
                (_, _, true) => Style::new().fg(theme::error()),
                (_, true, _) => Style::new().fg(theme::set()).add_modifier(Modifier::BOLD),
                _ => Style::new().fg(theme::text()),
            },
        ));
        if sound.volume_db != 0.0 {
            spans.push(Span::styled(
                format!(" {}", crate::num::db_signed(sound.volume_db, 1)),
                Style::new().fg(theme::dim()),
            ));
        }
    }
    Line::from(spans)
}

/// La **saisie** d'un titre, d'un tempo ou d'un PC : une petite fenêtre jaune, parce qu'elle prend
/// le clavier entier et que cela doit se voir.
pub(super) fn render_typing(s: &State, f: &mut Frame, area: Rect) {
    let Some(t) = s.set_edit.as_ref().and_then(|e| e.typing.as_ref()) else { return };
    let lines = vec![
        Line::from(vec![
            Span::styled(format!(" {} : ", t.field.label()), Style::new().fg(theme::text())),
            Span::styled(t.text.clone(), Style::new().add_modifier(Modifier::BOLD)),
            Span::styled("▏", Style::new().fg(theme::set())),
        ]),
        Line::raw(""),
        Line::styled(" Entrée valider · Échap annuler", Style::new().fg(theme::dim())),
    ];
    window(f, area, " ✎ saisie ", lines, 54);
}

/// La **liste des presets** de `+` et d'`Entrée` : `↑↓` **essaie** (on l'entend), Échap rend le son
/// qu'on jouait. C'est le patron du sélecteur de la Chaîne (§ 5 de `browse-espaces.md`).
pub(super) fn render_picking(s: &State, f: &mut Frame, area: Rect) {
    let Some(p) = s.set_edit.as_ref().and_then(|e| e.picking.as_ref()) else { return };
    let room = (area.height.saturating_sub(6) as usize).max(3);
    let from = p.cursor.saturating_sub(room.saturating_sub(1));
    let mut lines: Vec<Line> = Vec::new();
    for (i, preset) in s.presets.iter().enumerate().skip(from).take(room) {
        let on = i == p.cursor;
        lines.push(Line::from(vec![
            Span::styled(
                format!(" {} {:<24}", if on { "▶" } else { " " }, clip(&preset.name, 24)),
                if on {
                    Style::new().fg(theme::on_accent()).bg(theme::edit()).add_modifier(Modifier::BOLD)
                } else {
                    Style::new()
                },
            ),
            Span::styled(
                format!("  {}", preset.broken.clone().unwrap_or_default()),
                Style::new().fg(theme::error()),
            ),
        ]));
    }
    if s.presets.len() > room {
        lines.push(Line::styled(
            format!("   … {} presets de plus", s.presets.len() - room),
            Style::new().fg(theme::dim()),
        ));
    }
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        " ↑↓ essayer (on l'entend) · Entrée garder · Échap annuler",
        Style::new().fg(theme::dim()),
    ));
    let what = if p.is_new { "ajouter un son" } else { "remplacer le preset du son" };
    window(f, area, &format!(" {what} — morceau {} ", p.at.0 + 1), lines, 60);
}

/// Une fenêtre jaune centrée, de la largeur du texte.
fn window(f: &mut Frame, area: Rect, title: &str, lines: Vec<Line<'static>>, min_w: u16) {
    let w = (lines.iter().map(|l| l.width()).max().unwrap_or(0) as u16 + 4).max(min_w).min(area.width);
    let h = (lines.len() as u16 + 2).min(area.height);
    let win = Rect {
        x: area.x + (area.width.saturating_sub(w)) / 2,
        y: area.y + (area.height.saturating_sub(h)) / 2,
        width: w,
        height: h,
    };
    f.render_widget(Clear, win);
    f.render_widget(
        Paragraph::new(lines).block(
            Block::bordered()
                .border_style(Style::new().fg(theme::edit()))
                .title(Span::styled(
                    title.to_string(),
                    Style::new().fg(theme::edit()).add_modifier(Modifier::BOLD),
                ))
                .style(Style::new().bg(theme::popup_bg())),
        ),
        win,
    );
}
