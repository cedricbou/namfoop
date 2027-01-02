//! **La ligne de mesures** (`docs/design/regles-interface.md` § 7), la même dans les trois espaces
//! et sur scène : à gauche les niveaux d'entrée et de sortie, barre et décibels ; à droite les
//! indicateurs — limiteur, charge, craquements.
//!
//! Une mesure reste affichée avec sa valeur quand tout va bien, le nom en gris : c'est le nombre
//! qui permet de régler. Ce qui change quand elle sort du normal, c'est sa **forme** : le nom en
//! capitales et la valeur dans un aplat de couleur. Un niveau qui sature n'a pas d'autre marque
//! que sa barre et sa valeur rouges (`crate::tui::meter_width`).
//!
//! Les indicateurs sont des **données** ([`INDICATORS`]) : un nom, ce que `Status` mesure, un
//! seuil, une couleur. Le dessin est le même pour tous.

use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};

use super::Status;
use crate::tui::{meter_marked, meter_width};
use crate::{num, theme};

/// La réduction de gain (dB) au-delà de laquelle le limiteur travaille : en dessous, c'est le
/// bruit de la mesure.
pub(super) const LIMITER_DB: f32 = 0.05;
/// La charge (%) à partir de laquelle un craquement devient probable : le traitement d'un bloc
/// occupe alors l'essentiel du temps dont il dispose.
pub(super) const LOAD_PERCENT: f32 = 80.0;
/// Le nombre de craquements à partir duquel on le dit : le premier.
pub(super) const XRUNS: f32 = 1.0;

/// Le temps (ms) qu'une crête reste affichée avant de retomber : assez pour lire un nombre, et
/// pour que des pointes rapprochées donnent un aplat stable plutôt qu'un clignotement.
pub const HOLD_MS: u64 = 500;

/// **Le maintien d'une mesure qui retombe** — la pointe de charge, la réduction du limiteur : la valeur la
/// plus haute tient [`HOLD_MS`], puis retombe par paliers. Une mesure plus haute s'affiche tout de
/// suite et relance le délai. L'instant est fourni par l'appelant : rien ici ne lit l'horloge.
#[derive(Clone, Copy, Debug, Default)]
pub struct Held {
    value: f32,
    peak_at_ms: u64,
}

impl Held {
    /// Rend la valeur à afficher pour `measured`, lu à `now_ms`. `decay` est ce qu'il reste de la
    /// valeur à chaque appel une fois le maintien passé (0,9 : elle perd un dixième par tour).
    pub fn update(&mut self, measured: f32, now_ms: u64, decay: f32) -> f32 {
        if measured >= self.value {
            self.value = measured;
            self.peak_at_ms = now_ms;
        } else if now_ms.saturating_sub(self.peak_at_ms) >= HOLD_MS {
            self.value = measured.max(self.value * decay);
        }
        self.value
    }
}

/// Où une mesure sort du normal.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Limit {
    /// Au-delà du seuil, lui exclu.
    Above(f32),
    /// À partir du seuil, lui compris.
    From(f32),
}

impl Limit {
    fn passed(self, value: f32) -> bool {
        match self {
            Limit::Above(limit) => value > limit,
            Limit::From(limit) => value >= limit,
        }
    }
}

/// Un indicateur de la ligne de mesures.
pub(super) struct Indicator {
    /// Son nom, en toutes lettres : en gris au repos, en capitales dans l'aplat.
    pub name: &'static str,
    /// Ce que `Status` mesure, dans l'unité où on le lit : la valeur au repos.
    pub read: fn(&Status) -> f32,
    /// Ce qui se compare au seuil, et s'écrit dans l'aplat hors du normal. La même mesure que
    /// `read`, sauf pour la charge : au repos son coût habituel, hors du normal sa pointe.
    pub peak: fn(&Status) -> f32,
    /// Où la mesure sort du normal.
    pub limit: Limit,
    /// Comment la valeur s'écrit.
    pub write: fn(f32) -> String,
    /// La place gardée à la valeur au repos, en cellules : la ligne ne bouge pas quand la charge
    /// passe de 9 à 10 %.
    pub room: usize,
    /// La couleur de l'aplat, hors du normal.
    pub alarm: fn() -> Color,
}

/// Les indicateurs, dans l'ordre où on les lit.
pub(super) const INDICATORS: [Indicator; 3] = [
    Indicator {
        name: "limiteur",
        read: |st| st.limiter,
        peak: |st| st.limiter,
        limit: Limit::Above(LIMITER_DB),
        // au repos il ne réduit rien : `0 dB`, sans décimale ; au travail, de combien il réduit
        write: |db| if db > LIMITER_DB { num::db(-db, 1) } else { num::db(0.0, 0) },
        room: 4,
        alarm: theme::clip,
    },
    Indicator {
        name: "charge",
        // au repos, ce que la chaîne coûte d'habitude : le nombre qui sert à régler. Les pointes
        // d'un bloc isolé (la fréquence du processeur qui baisse entre deux blocs) ne le font pas
        // monter ; elles allument l'aplat quand l'une d'elles approche du craquement. Arrondies
        // comme on les lit : ce qui s'affiche `80 %` est hors du normal
        read: |st| (st.load * 100.0).round(),
        peak: |st| (st.load_peak * 100.0).round(),
        limit: Limit::From(LOAD_PERCENT),
        write: num::percent,
        room: 4,
        alarm: theme::warn,
    },
    Indicator {
        name: "craquements",
        read: |st| st.xruns as f32,
        peak: |st| st.xruns as f32,
        limit: Limit::From(XRUNS),
        write: |n| format!("{n:.0}"),
        room: 1,
        alarm: theme::error,
    },
];

/// Les indicateurs qui cèdent leur place **au repos** quand la ligne est trop étroite, le premier
/// d'abord : `craquements 0` et `limiteur 0 dB` ne portent alors aucun nombre à lire, la charge
/// si. Hors du normal, un indicateur ne cède jamais.
const YIELDS: [&str; 3] = ["craquements", "limiteur", "charge"];

/// La largeur d'une barre de niveau quand la place ne manque pas ; celle sous laquelle elle ne
/// descend pas tant qu'un indicateur au repos peut céder ; et la dernière, quand il ne reste que
/// des indicateurs hors du normal — plus courte, une barre ne dit plus rien.
const BAR: usize = 12;
const BAR_MIN: usize = 6;
const BAR_LAST: usize = 3;
/// Ce qui sépare deux indicateurs, et les niveaux des indicateurs.
const GAP: &str = "   ";

impl Indicator {
    fn out_of_normal(&self, st: &Status) -> bool {
        self.limit.passed((self.peak)(st))
    }

    /// Au repos : le nom en gris, la valeur en clair. Hors du normal : le tout en capitales dans
    /// l'aplat de son alarme.
    fn spans(&self, st: &Status) -> Vec<Span<'static>> {
        if self.out_of_normal(st) {
            let value = (self.write)((self.peak)(st));
            let text = format!(" {} {value} ", self.name.to_uppercase());
            vec![Span::raw(GAP), Span::styled(text, theme::out_of_normal((self.alarm)()))]
        } else {
            let value = (self.write)((self.read)(st));
            vec![
                Span::raw(GAP),
                Span::styled(format!("{} ", self.name), Style::new().fg(theme::dim())),
                Span::raw(format!("{value:>room$}", room = self.room)),
            ]
        }
    }
}

/// Ce que l'écran ajoute aux mesures pour dessiner la ligne.
pub(super) struct View {
    /// La couleur de l'espace, celle du corps des barres.
    pub accent: theme::Accent,
    /// Le gain (dB) entre l'entrée de la carte et le modèle écouté — trim de calibration, entrée
    /// propre au modèle, essai de l'éditeur : la ligne montre alors ce que reçoit le modèle.
    /// `None` : pas de modèle écouté, ou la scène, qui ne le montre pas.
    pub to_model_db: Option<f32>,
    /// Le son joué est trop lourd pour la machine : la basse passe en direct.
    pub rescued: bool,
}

/// Ce que la partie gauche de la ligne montre, du plus complet à ce qui reste quand tout a cédé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Levels {
    /// Les deux niveaux avec leurs barres, et ce que reçoit le modèle.
    WithModel,
    /// Les deux niveaux avec leurs barres.
    Bars,
    /// Les décibels des deux niveaux, sans barre.
    Values,
    /// Les décibels de l'entrée seule : c'est elle qui dit une saturation.
    Input,
    /// Rien : toute la place est aux indicateurs hors du normal.
    Nothing,
}

impl Levels {
    fn has_bars(self) -> bool {
        matches!(self, Levels::WithModel | Levels::Bars)
    }
}

/// Les niveaux, à gauche : `in`, sa barre et ses décibels, ce que reçoit le modèle, `out`. Carte
/// débranchée ou bloquée, il n'y a aucun niveau à lire : l'aplat prend leur place, et ne cède jamais.
fn levels(st: &Status, view: &View, shape: Levels, bar: usize) -> Vec<Span<'static>> {
    let mut spans = Vec::new();
    if st.card_gone {
        let name = if st.card_blocked { " CARTE BLOQUÉE " } else { " CARTE DÉBRANCHÉE " };
        spans.push(Span::raw(" "));
        spans.push(Span::styled(name, theme::out_of_normal(theme::error())));
        if shape == Levels::WithModel {
            spans.push(Span::styled("  le son reviendra avec elle", Style::new().fg(theme::dim())));
        }
        return spans;
    }
    // le son joué est trop lourd : l'aplat passe devant les niveaux, et ne cède jamais
    if view.rescued {
        spans.push(Span::raw(" "));
        spans.push(Span::styled(" SON DE SECOURS ", theme::out_of_normal(theme::error())));
    }
    if shape == Levels::Nothing {
        return spans;
    }
    spans.push(Span::raw(" in "));
    spans.extend(meter_marked(st.in_peak, bar, st.in_mark, view.accent));
    if let Some(gain) = view.to_model_db.filter(|_| shape == Levels::WithModel) {
        // sans signal, rien n'arrive au modèle non plus
        let db = if st.in_peak > 1e-6 { dsp::gain_to_db(st.in_peak) + gain } else { f32::NEG_INFINITY };
        spans.push(Span::styled(format!(" → modèle {}", num::db(db, 0)), Style::new().fg(theme::dim())));
    }
    if shape == Levels::Input {
        return spans;
    }
    spans.push(Span::raw("   out "));
    spans.extend(meter_width(st.out_peak, bar, view.accent));
    if st.loading {
        spans.push(Span::styled("  chargement…", Style::new().fg(theme::warn())));
    }
    // préchargement de la banque : visible seulement tant qu'il reste des places
    if let Some((done, total)) = st.bank.filter(|(d, t)| d < t) {
        spans.push(Span::styled(format!("  banque {done}/{total}"), Style::new().fg(theme::dim())));
    }
    spans
}

fn width(spans: &[Span]) -> usize {
    spans.iter().map(Span::width).sum()
}

/// **La ligne de mesures**, sur `width_cells` cellules : les niveaux à gauche, les indicateurs
/// alignés à droite, une cellule de marge.
///
/// Elle ne coupe rien : quand la place manque, **quelque chose cède**, dans cet ordre — ce que
/// reçoit le modèle, la largeur des barres (jusqu'à [`BAR_MIN`]), les indicateurs **au repos**
/// ([`YIELDS`]), puis les barres (jusqu'à [`BAR_LAST`], puis plus de barre), le niveau de sortie
/// et celui d'entrée. Un indicateur hors du normal ne cède jamais : c'est pour lui que le reste
/// s'efface. Sur 80 colonnes, les niveaux gardent barres et décibels tant que deux indicateurs au
/// plus sortent du normal.
pub(super) fn line(st: &Status, view: &View, width_cells: u16) -> Line<'static> {
    let room = (width_cells as usize).saturating_sub(1);
    let at_rest: Vec<&str> = YIELDS
        .iter()
        .copied()
        .filter(|name| INDICATORS.iter().any(|i| i.name == *name && !i.out_of_normal(st)))
        .collect();
    let right = |yielded: usize| -> Vec<Span<'static>> {
        INDICATORS
            .iter()
            .filter(|i| !at_rest[..yielded].contains(&i.name))
            .flat_map(|i| i.spans(st))
            .collect()
    };
    // ce qui cède, du moins au plus : la forme des niveaux, et combien d'indicateurs au repos
    let all = at_rest.len();
    let mut steps = std::iter::once((Levels::WithModel, 0, BAR_MIN))
        .chain((0..=all).map(|yielded| (Levels::Bars, yielded, BAR_MIN)))
        .chain(
            [(Levels::Bars, BAR_LAST), (Levels::Values, 0), (Levels::Input, 0), (Levels::Nothing, 0)]
                .map(|(shape, shortest)| (shape, all, shortest)),
        );
    let (shape, yielded, bar) = steps
        .find_map(|(shape, yielded, shortest)| {
            let left = room.checked_sub(width(&levels(st, view, shape, 0)) + width(&right(yielded)))?;
            let bar = if shape.has_bars() { (left / 2).min(BAR) } else { 0 };
            (bar >= shortest).then_some((shape, yielded, bar))
        })
        // un terminal minuscule : les indicateurs hors du normal seuls, et l'écran coupe le reste
        .unwrap_or((Levels::Nothing, all, 0));

    let mut spans = levels(st, view, shape, bar);
    let right = right(yielded);
    spans.push(Span::raw(" ".repeat(room.saturating_sub(width(&spans) + width(&right)))));
    spans.extend(right);
    Line::from(spans)
}
