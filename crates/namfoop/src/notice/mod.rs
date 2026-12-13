//! **Ce que l'écran dit** (`docs/design/regles-interface.md` § 4, ADR 0015) : le message courant
//! d'un écran plein écran, et le **seul passage** pour l'écrire. Les écrans de jeu (`browse`),
//! l'écran MIDI et la configuration portent un [`Notice`] dans leur état ; ses champs sont privés,
//! si bien qu'un message ne s'écrit, ne s'efface et ne se lit que par les entrées de ce module.
//!
//! Un message a un **ton** ([`Tone`]) et une **cible** ([`Target`]), tous deux obligatoires. Il
//! s'annonce par un **éclat** bref sur sa cible, puis par la ligne du bas :
//!
//! - [`Notice::say`] : l'éclat **et** la ligne, pour ce qui vient d'arriver et ne se voit pas ;
//! - [`Notice::flash`] : l'éclat **seul**, pour un geste sans effet ou un changement qu'un signal
//!   montre déjà.
//!
//! Le silence est l'absence d'appel. Les durées sont des constantes d'ici ([`FLASH_MS`],
//! [`LINE_MS`], [`ERROR_MIN_MS`]) ; l'instant vient de l'horloge fournie à l'état de l'écran,
//! jamais de l'horloge système : l'écran appelle [`Notice::expire`] à chaque tour et
//! [`Notice::gesture`] à l'entrée de chaque geste.
//!
//! Ce module ne garde que le message : qui parle et où chaque cible se dessine restent chez
//! l'écran. Il ne connaît aucun rendu, pour que la logique des écrans reste sans dessin ; le
//! style d'un éclat est dans [`ui`], le seul endroit qui le calcule.
//!
//! [`Notice::legacy`] est l'entrée des messages qui n'ont ni ton, ni cible, ni durée. Ses appels
//! sont **comptés par zone** dans `legacy.txt`, à côté de ce fichier, et `scripts/check-arch.sh`
//! refuse qu'un compte augmente.

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

/// Le dessin : le style d'une cible, la ligne du bas, le tour de l'écran.
pub mod ui;

/// L'éclat : un aplat tenu ce temps-là sur la cible, puis retiré net (ms). À juger sur le Pi.
pub const FLASH_MS: u64 = 350;
/// La ligne d'une information ou d'un fait : elle s'efface seule (ms).
pub const LINE_MS: u64 = 2_000;
/// La ligne d'une erreur tient au moins ce temps-là, puis jusqu'au geste suivant (ms).
pub const ERROR_MIN_MS: u64 = 4_000;
/// Entre les deux éclats du tour de l'écran, pour une erreur sans cible (ms).
pub const FLASH_GAP_MS: u64 = 150;
/// Le budget de la ligne de message, en cellules de terminal (§ 3).
pub const LINE_CELLS: usize = 48;

/// **Le ton** d'un message : il décide du glyphe, de la couleur, de la durée et de l'éclat.
/// « Coupé » n'en est pas un : c'est un état de l'écran, pas un message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    /// Sans effet : le geste est compris mais ne change rien. Un éclat, jamais de ligne.
    Bump,
    /// Quelque chose vient de changer.
    Info,
    /// Un effet durable a réussi. La scène n'enregistre rien : elle ne le dit pas.
    Done,
    /// Le geste est refusé, ou quelque chose attend.
    Warn,
    /// Quelque chose a échoué.
    Error,
}

impl Tone {
    /// Le glyphe qui ouvre la ligne, et que la cible garde tant que la ligne est là (§ 5).
    pub fn glyph(self) -> Option<&'static str> {
        match self {
            Tone::Bump | Tone::Info => None,
            Tone::Done => Some("✓"),
            Tone::Warn => Some("!"),
            Tone::Error => Some("✕"),
        }
    }

    /// Le nom du ton, tel que les oracles l'écrivent.
    #[cfg(test)]
    pub fn name(self) -> &'static str {
        match self {
            Tone::Bump => "sans effet",
            Tone::Info => "info",
            Tone::Done => "fait",
            Tone::Warn => "attention",
            Tone::Error => "erreur",
        }
    }
}

/// **La cible** d'un message : l'élément de l'écran qu'il concerne, où l'éclat se pose. La liste
/// est **fermée** : chaque écran repris y ajoute les siennes, et chacune doit être dessinée par au
/// moins un écran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    /// Le curseur : la ligne où l'on est.
    Cursor,
    /// La ligne du bas, pour un message qui n'a rien à désigner à l'écran.
    Line,
    /// Le tour de l'écran, pour une erreur qui n'a rien à désigner : il s'allume deux fois.
    Screen,
    /// Le bandeau de mode (`SCÈNE`).
    Mode,
    /// Un son d'un set : le morceau, puis le son, comptés de zéro.
    Sound(usize, usize),
    /// Un morceau d'un set, compté de zéro.
    Song(usize),
    /// Le tempo de l'en-tête, et la source qui le suit.
    Tempo,
    /// `clic` après le tempo, dans l'en-tête.
    Click,
    /// Le signe de la battue, `⏵` ou `⏸`, dans la bande de battue.
    Beat,
    /// Le titre de la section en cours, dans le prompteur.
    Section,
    /// La case d'un switch dans la barre du pédalier, comptée de zéro.
    Switch(usize),
    /// L'entrée de la barre des touches qui porte cette touche : `q quitter` pour `q`. Elle se
    /// désigne par sa touche, comme la table la déclare, jamais par son texte.
    Key(crate::tui::Key),
    /// Le nom d'un espace dans l'en-tête, compté de zéro : `1 Bibliothèque` est le 0.
    Space(usize),
    /// Un bloc de la série de la Chaîne, compté de zéro : un effet, un modèle, une IR, ou le `◆`
    /// d'un parallèle.
    Block(usize),
    /// Un bloc d'une branche : le rang du parallèle dans la série, la branche, le bloc.
    BranchBlock(usize, usize, usize),
    /// L'en-tête d'une branche, son étiquette et son gain : le rang du parallèle, la branche.
    Branch(usize, usize),
    /// Un parallèle entier, au rang donné : son `◆` et l'en-tête de chacune de ses branches.
    Split(usize),
    /// La valeur du réglage visé, dans le panneau des réglages.
    Value,
    /// Le volume du preset, dans le coin du synoptique.
    Volume,
    /// Le nom du preset dans l'en-tête, ou `Sans nom`.
    Preset,
    /// Le filtre de la fenêtre de liste ouverte : le catalogue, le sélecteur, la banque.
    Filter,
    /// La ligne d'un écran vide, qui dit ce qui manque et l'action qui le remplit.
    Empty,
    /// Le titre de la fenêtre ouverte.
    Title,
    /// Une ligne de la fenêtre de liste ouverte, comptée de zéro dans la liste entière.
    Row(usize),
}

impl Target {
    /// Le nom de la cible, tel que les oracles l'écrivent (morceaux et sons comptés de un).
    #[cfg(test)]
    pub fn name(self) -> String {
        match self {
            Target::Cursor => "curseur".into(),
            Target::Line => "ligne".into(),
            Target::Screen => "écran".into(),
            Target::Mode => "bandeau".into(),
            Target::Sound(song, sound) => format!("morceau {} · son {}", song + 1, sound + 1),
            Target::Song(song) => format!("morceau {}", song + 1),
            Target::Tempo => "tempo".into(),
            Target::Click => "clic".into(),
            Target::Beat => "battue".into(),
            Target::Section => "section".into(),
            Target::Switch(n) => format!("switch {}", n + 1),
            Target::Key(crate::tui::Key::Char(c)) => format!("barre {c}"),
            Target::Key(key) => format!("barre {key:?}"),
            Target::Space(n) => format!("espace {}", n + 1),
            Target::Block(n) => format!("bloc {}", n + 1),
            Target::BranchBlock(top, b, j) => {
                format!("bloc {} · branche {} · bloc {}", top + 1, b + 1, j + 1)
            }
            Target::Branch(top, b) => format!("bloc {} · branche {}", top + 1, b + 1),
            Target::Split(n) => format!("parallèle {}", n + 1),
            Target::Value => "valeur".into(),
            Target::Volume => "volume".into(),
            Target::Preset => "preset".into(),
            Target::Filter => "filtre".into(),
            Target::Empty => "écran vide".into(),
            Target::Title => "titre".into(),
            Target::Row(n) => format!("ligne {}", n + 1),
        }
    }
}

/// **Une entrée d'un catalogue de messages** : un nom et ses paramètres, rangés dans le catalogue
/// de son écran (§ 9). [`Notice::say`] reçoit l'entrée, jamais une phrase assemblée au vol.
pub trait Message {
    /// Les mots du message, sans le glyphe du ton : la ligne l'ajoute.
    fn words(&self) -> String;
}

/// La ligne telle qu'elle s'affiche : le glyphe du ton, puis les mots.
pub fn line_text(tone: Tone, message: &dyn Message) -> String {
    match tone.glyph() {
        Some(g) => format!("{g} {}", message.words()),
        None => message.words(),
    }
}

/// La largeur d'un texte, en cellules de terminal.
pub fn cells(text: &str) -> usize {
    text.width()
}

/// `text` tenu dans `max` cellules : entier s'il tient, sinon coupé et terminé par `…`.
pub fn fit(text: &str, max: usize) -> String {
    if cells(text) <= max {
        return text.to_string();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if used + w + 1 > max {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push('…');
    out
}

/// L'éclat en cours : son ton, sa cible, l'instant où il s'est allumé.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Flash {
    tone: Tone,
    target: Target,
    at: u64,
    /// L'éclat annonce une ligne : elle arrive en aplat avec lui.
    with_line: bool,
}

impl Flash {
    /// Combien de temps cet éclat occupe l'écran : deux fois pour une erreur sans cible.
    fn span(&self) -> u64 {
        if self.twice() {
            2 * FLASH_MS + FLASH_GAP_MS
        } else {
            FLASH_MS
        }
    }

    fn twice(&self) -> bool {
        self.tone == Tone::Error && self.target == Target::Screen
    }

    /// Allumé à cet instant ?
    fn on(&self, now: u64) -> bool {
        let since = now.saturating_sub(self.at);
        since < FLASH_MS || (self.twice() && (FLASH_MS + FLASH_GAP_MS..self.span()).contains(&since))
    }
}

/// Ce qu'une ligne doit à son ton : sa cible, son instant, et si elle tient encore son minimum.
#[derive(Clone, Copy, PartialEq, Eq)]
struct Said {
    tone: Tone,
    target: Target,
    at: u64,
    /// Une erreur qui n'a pas tenu [`ERROR_MIN_MS`] : rien ne l'efface, sauf un refus ou une
    /// erreur plus récents.
    held: bool,
}

/// La ligne du bas : son texte, et ce qu'elle doit à son ton (`None` : dite par `legacy`).
#[derive(Clone, PartialEq, Eq)]
struct Row {
    text: String,
    said: Option<Said>,
}

/// Le message courant d'un écran : l'éclat en cours et la ligne du bas.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Notice {
    row: Option<Row>,
    flash: Option<Flash>,
}

impl Notice {
    /// **Dit** `message` : l'éclat sur `target` dans la couleur de `tone`, et la ligne du bas, qui
    /// dure ce que son ton décide. Le ton « sans effet » n'a jamais de ligne : il ne garde que
    /// l'éclat.
    pub fn say(&mut self, tone: Tone, target: Target, message: &dyn Message, now: u64) {
        if tone == Tone::Bump {
            return self.flash(tone, target, now);
        }
        let stronger = matches!(tone, Tone::Warn | Tone::Error);
        if self.held() && !stronger {
            // une information ne recouvre pas une erreur qui n'a pas tenu son minimum
            self.flash = Some(Flash { tone, target, at: now, with_line: false });
            return;
        }
        self.flash = Some(Flash { tone, target, at: now, with_line: true });
        self.row = Some(Row {
            text: line_text(tone, message),
            said: Some(Said { tone, target, at: now, held: tone == Tone::Error }),
        });
    }

    /// **L'éclat seul** sur `target`, sans texte : un geste sans effet, ou un changement que
    /// l'écran montre déjà. La ligne se vide, sauf une erreur qui n'a pas tenu son minimum.
    pub fn flash(&mut self, tone: Tone, target: Target, now: u64) {
        self.flash = Some(Flash { tone, target, at: now, with_line: false });
        if !self.held() {
            self.row = None;
        }
    }

    /// Dit `text` sans ton, sans cible et sans durée : il remplace le message courant, sauf une
    /// erreur qui n'a pas tenu son minimum.
    pub fn legacy(&mut self, text: String) {
        if self.held() {
            return;
        }
        self.flash = None;
        self.row = Some(Row { text, said: None });
    }

    /// Efface le message courant, sauf une erreur qui n'a pas tenu son minimum.
    pub fn clear(&mut self) {
        if self.held() {
            return;
        }
        self.flash = None;
        self.row = None;
    }

    /// **Un geste arrive** (une touche, un geste au pied) : la ligne d'un refus s'efface, et celle
    /// d'une erreur aussi une fois son minimum tenu. Les autres lignes ne dépendent pas du geste.
    pub fn gesture(&mut self) {
        let goes = self
            .row
            .as_ref()
            .and_then(|r| r.said)
            .is_some_and(|s| s.tone == Tone::Warn || (s.tone == Tone::Error && !s.held));
        if goes {
            self.row = None;
        }
    }

    /// **Le temps passe** : l'éclat se retire, la ligne d'une information ou d'un fait s'efface
    /// après [`LINE_MS`], une erreur a tenu son minimum après [`ERROR_MIN_MS`].
    pub fn expire(&mut self, now: u64) {
        if self.flash.is_some_and(|f| now.saturating_sub(f.at) >= f.span()) {
            self.flash = None;
        }
        let Some(said) = self.row.as_mut().and_then(|r| r.said.as_mut()) else { return };
        let since = now.saturating_sub(said.at);
        match said.tone {
            Tone::Info | Tone::Done if since >= LINE_MS => self.row = None,
            Tone::Error if since >= ERROR_MIN_MS => said.held = false,
            _ => {}
        }
    }

    /// Une erreur tient-elle encore son minimum ?
    fn held(&self) -> bool {
        self.row.as_ref().and_then(|r| r.said).is_some_and(|s| s.held)
    }

    /// Le texte de la ligne du bas, pour les oracles et les tests ; `None` quand elle est vide.
    pub fn text(&self) -> Option<&str> {
        self.row.as_ref().map(|r| r.text.as_str())
    }

    /// La ligne du bas pour le dessin : son texte et son ton (`None` : dite par `legacy`).
    pub fn line(&self) -> Option<(&str, Option<Tone>)> {
        self.row.as_ref().map(|r| (r.text.as_str(), r.said.map(|s| s.tone)))
    }

    /// **L'éclat est-il allumé sur `target`** à cet instant, et dans quel ton ? Une ligne qui
    /// arrive est allumée avec l'éclat qui l'annonce, quelle que soit sa cible.
    pub fn lit(&self, target: Target, now: u64) -> Option<Tone> {
        let f = self.flash.filter(|f| f.on(now))?;
        (f.target == target || (target == Target::Line && f.with_line)).then_some(f.tone)
    }

    /// **`target` garde-t-elle un signe** (`!` ou `✕`) ? Oui tant que la ligne du refus ou de
    /// l'erreur qui la vise est là.
    pub fn marked(&self, target: Target) -> Option<Tone> {
        let said = self.row.as_ref().and_then(|r| r.said)?;
        (said.target == target && matches!(said.tone, Tone::Warn | Tone::Error)).then_some(said.tone)
    }

    /// Le ton et la cible de ce que l'écran vient de répondre, pour les oracles : ceux de l'éclat,
    /// sinon ceux de la ligne. `None` : rien, ou un message dit par `legacy`.
    #[cfg(test)]
    pub fn answer(&self) -> Option<(Tone, Target)> {
        self.flash
            .map(|f| (f.tone, f.target))
            .or_else(|| self.row.as_ref().and_then(|r| r.said).map(|s| (s.tone, s.target)))
    }

    /// Ce que l'écran vient de répondre, tel que les oracles l'écrivent : `« texte »` pour une
    /// ligne, `[ton → cible]` pour un ton et sa cible, les deux pour un message complet. `None` :
    /// l'écran ne dit rien.
    #[cfg(test)]
    pub fn told(&self) -> Option<String> {
        let text = self.text().map(|t| format!("« {t} »"));
        let tone = self.answer().map(|(tone, target)| format!("[{} → {}]", tone.name(), target.name()));
        match (text, tone) {
            (Some(a), Some(b)) => Some(format!("{a} {b}")),
            (a, b) => a.or(b),
        }
    }
}

/// Le message se montre comme son texte (`Some("…")` ou `None`) : c'est ce qu'un test en échec
/// affiche.
impl std::fmt::Debug for Notice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.text().fmt(f)
    }
}

/// **Les règles d'écriture d'une ligne de message**, pour le test du catalogue de chaque écran :
/// le budget en cellules (§ 3), les glyphes du vocabulaire seulement et aucun emoji (§ 5), pas de
/// point final ni de ponctuation qui explique (§ 6), aucune touche citée (§ 1, principe 6). `keys`
/// sont les noms des touches et des gestes de l'écran. Rend ce qui ne va pas, vide si tout va.
#[cfg(test)]
pub fn faults(tone: Tone, message: &dyn Message, keys: &[String]) -> Vec<String> {
    /// Les signaux du § 5 qui peuvent entrer dans une phrase, et les signes des nombres (§ 6).
    const SIGNS: &str = "▶♪●✓!✕◆◇★›→·①②③④⏵⏸▲▼…'’-−+,%/«»";
    let line = line_text(tone, message);
    let mut bad = Vec::new();
    if cells(&line) > LINE_CELLS {
        bad.push(format!("« {line} » : {} cellules pour {LINE_CELLS}", cells(&line)));
    }
    if line.trim_end().ends_with('.') {
        bad.push(format!("« {line} » : point final"));
    }
    for c in line.chars() {
        if c as u32 >= 0x1F000 || c == '\u{FE0F}' {
            bad.push(format!("« {line} » : emoji « {c} »"));
        } else if !(c.is_alphanumeric() || c == ' ' || SIGNS.contains(c)) {
            bad.push(format!("« {line} » : « {c} » hors du vocabulaire"));
        }
    }
    // une touche citée est un mot entier du message : « S », « Entrée », « ④ »
    let pedal = ["①", "②", "③", "④"].map(String::from);
    for word in line.split(|c: char| c.is_whitespace() || c == '·') {
        if keys.iter().chain(&pedal).any(|k| k == word) {
            bad.push(format!("« {line} » : cite la touche « {word} »"));
        }
    }
    bad
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un message d'essai : ses mots, tels quels.
    struct Words(&'static str);
    impl Message for Words {
        fn words(&self) -> String {
            self.0.to_string()
        }
    }

    const SOUND: Target = Target::Sound(0, 1);

    #[test]
    fn a_notice_says_nothing_until_written() {
        assert_eq!(Notice::default().text(), None);
        assert_eq!(Notice::default().answer(), None);
        assert_eq!(Notice::default().told(), None);
    }

    #[test]
    fn the_last_message_replaces_the_one_before() {
        let mut n = Notice::default();
        n.legacy("fin du set".into());
        n.legacy("début du set".into());
        assert_eq!(n.text(), Some("début du set"));
    }

    #[test]
    fn clearing_leaves_nothing_to_read() {
        let mut n = Notice::default();
        n.legacy("fin du set".into());
        n.clear();
        assert_eq!(n.text(), None);
        assert_eq!(n, Notice::default());
        n.flash(Tone::Bump, Target::Cursor, 0);
        n.clear();
        assert_eq!(n, Notice::default(), "l'éclat s'efface aussi");
    }

    #[test]
    fn a_failing_test_shows_the_text() {
        let mut n = Notice::default();
        assert_eq!(format!("{n:?}"), "None");
        n.legacy("fin du set".into());
        assert_eq!(format!("{n:?}"), "Some(\"fin du set\")");
    }

    /// Un message complet : l'éclat sur la cible et sur la ligne, puis la ligne seule, avec le
    /// glyphe de son ton ; la cible garde son signe tant que la ligne est là.
    #[test]
    fn saying_lights_the_target_then_leaves_the_line() {
        let mut n = Notice::default();
        n.say(Tone::Warn, SOUND, &Words("SVT clair introuvable"), 1_000);
        assert_eq!(n.text(), Some("! SVT clair introuvable"));
        assert_eq!(n.line(), Some(("! SVT clair introuvable", Some(Tone::Warn))));
        assert_eq!(n.lit(SOUND, 1_000), Some(Tone::Warn));
        assert_eq!(n.lit(Target::Line, 1_000), Some(Tone::Warn), "la ligne arrive en aplat");
        assert_eq!(n.lit(Target::Cursor, 1_000), None, "une autre cible reste éteinte");
        assert_eq!(n.lit(SOUND, 1_000 + FLASH_MS - 1), Some(Tone::Warn));
        assert_eq!(n.lit(SOUND, 1_000 + FLASH_MS), None, "retiré net");
        assert_eq!(n.lit(Target::Line, 1_000 + FLASH_MS), None);
        assert_eq!(n.marked(SOUND), Some(Tone::Warn), "le son garde son « ! »");
        assert_eq!(n.marked(Target::Sound(0, 0)), None);
        assert_eq!(n.told().as_deref(), Some("« ! SVT clair introuvable » [attention → morceau 1 · son 2]"));
    }

    /// L'éclat seul : pas de ligne, pas de signe gardé, et la ligne d'avant se vide.
    #[test]
    fn a_flash_alone_leaves_the_line_empty() {
        let mut n = Notice::default();
        n.legacy("tempo 120 BPM".into());
        n.flash(Tone::Bump, Target::Cursor, 0);
        assert_eq!(n.text(), None);
        assert_eq!(n.lit(Target::Cursor, 100), Some(Tone::Bump));
        assert_eq!(n.lit(Target::Line, 100), None, "aucune ligne n'arrive");
        assert_eq!(n.marked(Target::Cursor), None);
        assert_eq!(n.told().as_deref(), Some("[sans effet → curseur]"));
        // le ton « sans effet » n'a jamais de ligne, même dit avec des mots
        n.say(Tone::Bump, Target::Mode, &Words("rien"), 0);
        assert_eq!(n.text(), None);
        assert_eq!(n.answer(), Some((Tone::Bump, Target::Mode)));
    }

    /// Les durées : une information et un fait s'effacent seuls à [`LINE_MS`].
    #[test]
    fn an_info_line_goes_away_after_two_seconds() {
        for tone in [Tone::Info, Tone::Done] {
            let mut n = Notice::default();
            n.say(tone, Target::Line, &Words("Néon retiré du set"), 500);
            n.expire(500 + LINE_MS - 1);
            assert!(n.text().is_some(), "{tone:?} : encore là avant 2 s");
            n.gesture();
            assert!(n.text().is_some(), "{tone:?} : un geste ne l'efface pas");
            n.expire(500 + LINE_MS);
            assert_eq!(n.text(), None, "{tone:?} : effacée à 2 s");
        }
        assert_eq!(LINE_MS, 2_000);
    }

    /// Un refus reste jusqu'au geste suivant, sans limite de temps.
    #[test]
    fn a_warning_stays_until_the_next_gesture() {
        let mut n = Notice::default();
        n.say(Tone::Warn, SOUND, &Words("SVT clair introuvable"), 0);
        n.expire(60_000);
        assert!(n.text().is_some(), "le temps ne l'efface pas");
        assert_eq!(n.marked(SOUND), Some(Tone::Warn));
        n.gesture();
        assert_eq!(n.text(), None);
        assert_eq!(n.marked(SOUND), None, "le signe part avec la ligne");
    }

    /// Une erreur tient [`ERROR_MIN_MS`] au moins : ni un geste, ni un effacement, ni une
    /// information, ni un message sans ton ne l'emportent avant ; ensuite, le geste suivant.
    #[test]
    fn an_error_survives_a_gesture_before_four_seconds() {
        let mut n = Notice::default();
        n.say(Tone::Error, SOUND, &Words("SVT clair non chargé"), 1_000);
        n.expire(1_000 + ERROR_MIN_MS - 1);
        n.gesture();
        n.clear();
        n.legacy("tempo 120 BPM".into());
        n.flash(Tone::Bump, Target::Cursor, 2_000);
        n.say(Tone::Info, Target::Song(1), &Words("Battue lancée"), 2_000);
        assert_eq!(n.text(), Some("✕ SVT clair non chargé"), "rien ne l'a effacée avant 4 s");
        assert_eq!(n.marked(SOUND), Some(Tone::Error), "le son garde son « ✕ »");
        assert_eq!(n.lit(Target::Song(1), 2_000), Some(Tone::Info), "l'information allume sa cible");
        assert_eq!(n.lit(Target::Line, 2_000), None, "sans faire arriver de ligne");
        n.expire(1_000 + ERROR_MIN_MS);
        assert!(n.text().is_some(), "à 4 s elle attend encore un geste");
        n.gesture();
        assert_eq!(n.text(), None, "après 4 s, le geste suivant l'efface");
        assert_eq!(ERROR_MIN_MS, 4_000);
    }

    /// Un refus ou une erreur plus récents remplacent une erreur, même avant son minimum.
    #[test]
    fn a_newer_refusal_replaces_a_held_error() {
        let mut n = Notice::default();
        n.say(Tone::Error, SOUND, &Words("SVT clair non chargé"), 0);
        n.say(Tone::Warn, Target::Sound(0, 0), &Words("Muff fuzz introuvable"), 100);
        assert_eq!(n.text(), Some("! Muff fuzz introuvable"));
        assert_eq!(n.marked(SOUND), None);
    }

    /// Une erreur sans cible allume le tour de l'écran deux fois.
    #[test]
    fn an_error_without_a_target_lights_the_screen_twice() {
        let mut n = Notice::default();
        n.say(Tone::Error, Target::Screen, &Words("Son non chargé"), 0);
        assert_eq!(n.lit(Target::Screen, 0), Some(Tone::Error));
        assert_eq!(n.lit(Target::Screen, FLASH_MS), None, "entre les deux");
        assert_eq!(n.lit(Target::Screen, FLASH_MS + FLASH_GAP_MS), Some(Tone::Error), "la seconde fois");
        n.expire(2 * FLASH_MS + FLASH_GAP_MS - 1);
        assert_eq!(n.lit(Target::Screen, 2 * FLASH_MS + FLASH_GAP_MS - 1), Some(Tone::Error));
        n.expire(2 * FLASH_MS + FLASH_GAP_MS);
        assert_eq!(n.lit(Target::Screen, 2 * FLASH_MS + FLASH_GAP_MS), None);
        // un refus sur le tour de l'écran ne s'allume qu'une fois
        n.say(Tone::Warn, Target::Screen, &Words("PC 7 hors du set"), 10_000);
        assert_eq!(n.lit(Target::Screen, 10_000 + FLASH_MS + FLASH_GAP_MS), None);
    }

    /// L'éclat dure [`FLASH_MS`], et l'horloge fournie le retire.
    #[test]
    fn the_flash_is_withdrawn_by_the_clock() {
        let mut n = Notice::default();
        n.flash(Tone::Info, SOUND, 5_000);
        n.expire(5_000 + FLASH_MS - 1);
        assert_eq!(n.answer(), Some((Tone::Info, SOUND)));
        n.expire(5_000 + FLASH_MS);
        assert_eq!(n, Notice::default(), "plus rien à l'écran");
        assert_eq!(FLASH_MS, 350);
    }

    #[test]
    fn a_text_is_cut_to_its_budget_in_cells() {
        assert_eq!(fit("SVT clair", 9), "SVT clair");
        assert_eq!(fit("SVT clair", 8), "SVT cla…");
        assert_eq!(cells(&fit("Marée basse en été", 10)), 10);
        // un caractère large compte deux cellules
        assert_eq!(cells("低音"), 4);
        assert_eq!(fit("低音低音", 5), "低音…");
    }

    /// Les règles d'écriture savent échouer : chacune sur une ligne fautive écrite à la main.
    #[test]
    fn the_writing_rules_catch_each_fault() {
        let keys: Vec<String> = ["S", "Entrée", "PgDn"].map(String::from).to_vec();
        let ok = |tone, words| faults(tone, &Words(words), &keys);
        assert_eq!(ok(Tone::Warn, "SVT clair introuvable"), Vec::<String>::new());
        assert_eq!(ok(Tone::Error, "SVT clair non chargé · Muff fuzz gardé"), Vec::<String>::new());
        assert_eq!(ok(Tone::Done, "Néon retiré du set"), Vec::<String>::new());
        let one = |tone, words: &'static str, what: &str| {
            let bad = ok(tone, words);
            assert!(bad.iter().any(|b| b.contains(what)), "« {words} » : {what} attendu, {bad:?}");
        };
        one(Tone::Warn, "Le preset de ce son ne figure pas dans la bibliothèque", "cellules");
        one(Tone::Warn, "SVT clair introuvable.", "point final");
        one(Tone::Warn, "Rien ne s'édite ici 🔒", "emoji");
        one(Tone::Warn, "Chargement impossible : fichier absent", "hors du vocabulaire");
        one(Tone::Warn, "Rien à régler (preset)", "hors du vocabulaire");
        one(Tone::Warn, "Chaîne sans nom · S enregistre", "cite la touche « S »");
        one(Tone::Warn, "Entrée joue le morceau", "cite la touche « Entrée »");
        one(Tone::Warn, "Sans son · ④ annule", "cite la touche « ④ »");
    }
}
