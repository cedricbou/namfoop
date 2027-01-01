//! **La couche d'outils** et **le retour au jeu** (`docs/design/pilotage-au-pied.md` § 1, § 6,
//! § 10) : ce qui n'a pas de switch, derrière 4 tenu, en pages de trois entrées ; et un geste qui
//! ramène au jeu de partout — 4 tenu au pied, `j` au clavier.
//!
//! La couche ne coupe jamais le son et n'expire jamais. Une entrée s'exécute et la couche reste ;
//! on en sort par ④ (ou `Échap`). Certaines entrées ouvrent une **liste** (« espace ▸ ») qui se
//! parcourt comme les morceaux : ① ② visent, ③ choisit, ④ revient aux outils.

use super::context::Context;
use super::space::Space;
use super::{Action, State, Tab};
use crate::tui::Key;

/// Une entrée de la couche d'outils.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// Changer d'espace, ou d'onglet de la Bibliothèque.
    Space,
    /// Taper le tempo, allumer le clic.
    TempoClick,
    /// Enregistrer le preset, revenir à l'enregistré.
    Preset,
    /// Changer d'instrument.
    Instrument,
    /// Choisir le set.
    Set,
}

impl Entry {
    /// Le nom de l'entrée, sous son switch.
    pub fn label(self) -> &'static str {
        match self {
            Entry::Space => "espace ▸",
            Entry::TempoClick => "tempo · clic ▸",
            Entry::Preset => "preset ▸",
            Entry::Instrument => "instrument ▸",
            Entry::Set => "set ▸",
        }
    }

    /// **Les touches qui font la même chose au clavier** : l'oracle des commandes en tire le
    /// chemin par les outils des commandes du jeu (`commands.ref.txt`). Vide : au pied seul.
    #[allow(dead_code, reason = "lu par l'oracle des commandes, dans commands.rs")]
    pub fn keys(self) -> &'static [super::bindings::KeySpec] {
        use super::bindings::KeySpec::Fixed as F;
        match self {
            // les onglets de la Bibliothèque aussi : l'oracle les ajoute là où ils en sont
            Entry::Space => &[F(Key::Char('1')), F(Key::Char('2')), F(Key::Char('3'))],
            Entry::TempoClick => &[F(Key::Char('*')), F(Key::Char('k'))],
            Entry::Preset => &[F(Key::Char('S')), F(Key::Char('d'))],
            // le CC de l'instrument ou les outils : changer d'instrument relance la session, un
            // geste qu'on ne fait pas par mégarde au clavier
            Entry::Instrument => &[],
            Entry::Set => &[F(Key::Char('L'))],
        }
    }

    /// Ce qu'on y trouve, en une parenthèse.
    pub fn hint(self) -> &'static str {
        match self {
            Entry::Space => "Modèles, IR, Mélange, Chaîne, Set",
            Entry::TempoClick => "taper le tempo, clic allumé / éteint",
            Entry::Preset => "enregistrer, revenir à l'enregistré",
            Entry::Instrument => "changer d'instrument",
            Entry::Set => "choisir le set",
        }
    }
}

/// Les pages de `browse` : trois entrées au plus par page, deux pages au plus (§ 6).
const BROWSE: &[&[Entry]] =
    &[&[Entry::Space, Entry::TempoClick, Entry::Preset], &[Entry::Instrument, Entry::Set]];
/// La scène n'édite rien : ni espace, ni preset.
const STAGE: &[&[Entry]] = &[&[Entry::TempoClick, Entry::Instrument, Entry::Set]];

/// Les lignes de « espace ▸ » : l'espace, l'onglet de la Bibliothèque, ce que l'écran écrit.
pub const SPACES: [(Space, Tab, &str); 5] = [
    (Space::Library, Tab::Models, "1 Bibliothèque › Modèles"),
    (Space::Library, Tab::Irs, "1 Bibliothèque › IR"),
    (Space::Library, Tab::Blend, "1 Bibliothèque › Mélange"),
    (Space::Chain, Tab::Models, "2 Chaîne"),
    (Space::Set, Tab::Models, "3 Set"),
];

/// Ce qu'une liste des outils parcourt.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ListKind {
    /// Les espaces et les onglets de la Bibliothèque ([`SPACES`]).
    Space,
    /// Mes instruments ; changer demande ③ deux fois dans les 5 s.
    Instrument,
    /// Mes sets ; ③ ouvre le set choisi sur son premier morceau.
    Set,
}

/// Une liste ouverte depuis la couche : ce qu'elle parcourt, et sa ligne visée.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ToolList {
    pub kind: ListKind,
    pub at: usize,
    /// Les sets (identifiant, nom), que la boucle donne en réponse à `ListSets`.
    pub sets: Vec<(String, String)>,
}

impl ToolList {
    fn new(kind: ListKind, at: usize) -> ToolList {
        ToolList { kind, at, sets: Vec::new() }
    }
}

/// La couche ouverte : sa page, et la liste ouverte depuis elle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tools {
    pub page: usize,
    /// La liste ouverte et sa ligne visée. `None` : les entrées de la page.
    pub list: Option<ToolList>,
    /// « tempo · clic » est ouvert : ① ② tapent, ③ le clic, ④ ramène au jeu.
    pub tempo: bool,
    /// « preset ▸ » est ouvert : ① enregistrer, ② revenir à l'enregistré, ④ revenir aux outils.
    pub preset: bool,
}

impl Tools {
    /// Le contexte de la couche : ses entrées, une liste, ou « tempo · clic ».
    pub fn context(&self) -> Context {
        if self.list.is_some() {
            Context::ToolsList
        } else if self.tempo {
            Context::ToolsTempo
        } else if self.preset {
            Context::ToolsPreset
        } else {
            Context::Tools
        }
    }
}

/// Les contextes **du jeu** : là où l'on joue, où le retour au jeu s'arrête.
pub fn is_game(ctx: Context) -> bool {
    matches!(
        ctx,
        Context::Set
            | Context::Stage
            | Context::Chain
            | Context::ChainMerge
            | Context::Models
            | Context::Irs
            | Context::Blend
    )
}

impl State {
    /// Les pages de la couche, selon qu'on est dans `browse` ou sur scène.
    pub fn tool_pages(&self) -> &'static [&'static [Entry]] {
        if self.locked {
            STAGE
        } else {
            BROWSE
        }
    }

    /// **4 tenu depuis le jeu** : la couche s'ouvre sur sa page 1. Le son ne change pas.
    pub(super) fn open_tools(&mut self) -> Action {
        self.forget_aim(false);
        self.tools = Some(Tools::default());
        self.message.legacy("outils : le son ne change pas".into());
        Action::None
    }

    /// ① ② ③ dans la couche : l'entrée sous ce switch, sur la page courante.
    pub(super) fn tools_entry(&mut self, i: usize) -> Action {
        let Some(t) = self.tools.as_ref() else { return Action::None };
        let Some(e) = self.tool_pages().get(t.page).and_then(|p| p.get(i)).copied() else {
            return Action::None;
        };
        match e {
            Entry::Space => {
                let here = SPACES
                    .iter()
                    .position(|(sp, tab, _)| *sp == self.space && (*sp != Space::Library || *tab == self.tab))
                    .unwrap_or(0);
                self.open_tool_list(ListKind::Space, here);
                self.message.clear();
            }
            Entry::TempoClick => {
                if let Some(t) = self.tools.as_mut() {
                    t.tempo = true;
                }
                self.message.legacy(format!("♩ {:.0} · ① ② tapent, ③ le clic", self.heard_tempo_bpm()));
            }
            // les autres entrées arrivent avec leurs stories ; d'ici là, l'entrée le dit et
            // renvoie à la touche qui fait déjà la chose
            Entry::Preset => {
                if let Some(t) = self.tools.as_mut() {
                    t.preset = true;
                }
                self.message.clear();
            }
            Entry::Instrument => {
                if self.instrument.list.is_empty() {
                    self.message.legacy("aucun instrument : namfoop instrument en déclare un".into());
                } else {
                    let now = self.instrument.now;
                    let here = self.instrument.list.iter().position(|(n, _)| Some(*n) == now).unwrap_or(0);
                    self.open_tool_list(ListKind::Instrument, here);
                    self.message.clear();
                }
            }
            // la liste des sets est demandée à la boucle, qui seule voit la bibliothèque
            Entry::Set => {
                self.open_tool_list(ListKind::Set, 0);
                self.message.clear();
                return Action::ListSets;
            }
        }
        Action::None
    }

    fn open_tool_list(&mut self, kind: ListKind, at: usize) {
        if let Some(t) = self.tools.as_mut() {
            t.list = Some(ToolList::new(kind, at));
        }
    }

    /// Les sets trouvés par la boucle, dans « set ▸ » s'il est ouvert : le set joué d'abord visé.
    pub(super) fn adopt_tool_sets(&mut self, sets: &[(String, String)]) {
        let here = self.set.as_ref().map(|s| s.id.clone());
        let Some(l) = self.tools.as_mut().and_then(|t| t.list.as_mut()).filter(|l| l.kind == ListKind::Set)
        else {
            return;
        };
        l.sets = sets.to_vec();
        l.at = here.and_then(|id| l.sets.iter().position(|(x, _)| *x == id)).unwrap_or(0);
    }

    /// Les lignes de la liste ouverte, telles que l'écran les écrit.
    pub fn tool_list_rows(&self) -> Vec<String> {
        let Some(l) = self.tools.as_ref().and_then(|t| t.list.as_ref()) else { return Vec::new() };
        match l.kind {
            ListKind::Space => SPACES.iter().map(|(_, _, label)| label.to_string()).collect(),
            ListKind::Instrument => {
                self.instrument
                    .list
                    .iter()
                    .map(|(n, label)| {
                        if self.instrument.now == Some(*n) {
                            format!("{label} (joué)")
                        } else {
                            label.clone()
                        }
                    })
                    .collect()
            }
            ListKind::Set => l.sets.iter().map(|(_, name)| name.clone()).collect(),
        }
    }

    /// 1 tenu / 2 tenu dans la couche : la page d'avant ou d'après, sans boucler.
    pub(super) fn tools_page(&mut self, down: bool) -> Action {
        let n = self.tool_pages().len();
        if let Some(t) = self.tools.as_mut() {
            let to = if down { t.page + 1 } else { t.page.wrapping_sub(1) };
            if to < n {
                t.page = to;
            }
            self.message.legacy(format!("outils {}/{n}", t.page + 1));
        }
        Action::None
    }

    /// 4 tenu dans la couche : la page suivante, en boucle ; sur une couche d'une seule page, le
    /// retour au jeu.
    pub(super) fn tools_cycle(&mut self) -> Action {
        let n = self.tool_pages().len();
        if n <= 1 {
            return self.return_to_game();
        }
        if let Some(t) = self.tools.as_mut() {
            t.page = (t.page + 1) % n;
            self.message.legacy(format!("outils {}/{n}", t.page + 1));
        }
        Action::None
    }

    /// ④ dans la couche : on en sort, le son n'a pas changé.
    pub(super) fn exit_tools(&mut self) -> Action {
        self.tools = None;
        self.message.legacy(self.playing_line());
        Action::None
    }

    /// ① ② dans une liste des outils : la ligne d'avant ou d'après, en boucle. Rien ne change.
    pub(super) fn tools_list_step(&mut self, down: bool) -> Action {
        let n = self.tool_list_rows().len();
        if let Some(l) = self.tools.as_mut().and_then(|t| t.list.as_mut()).filter(|_| n > 0) {
            l.at = if down { (l.at + 1) % n } else { (l.at + n - 1) % n };
        }
        Action::None
    }

    /// ③ dans une liste : choisir la ligne visée. La liste se referme, la couche reste — sauf
    /// « instrument ▸ », qui reste ouverte entre les deux ③.
    pub(super) fn tools_list_choose(&mut self) -> Action {
        let Some(l) = self.tools.as_ref().and_then(|t| t.list.clone()) else { return Action::None };
        match l.kind {
            ListKind::Space => {}
            ListKind::Instrument => {
                let Some((n, _)) = self.instrument.list.get(l.at).cloned() else { return Action::None };
                return self.propose_instrument(n, self.now, "③ encore (5 s) · ④ non");
            }
            ListKind::Set => {
                // une liste encore vide (la boucle n'a pas répondu) ne choisit rien
                let Some((id, _)) = l.sets.get(l.at).cloned() else { return Action::None };
                if let Some(t) = self.tools.as_mut() {
                    t.list = None;
                }
                // le set s'ouvre là où il se joue ; son premier son joue (`OpenSet`)
                if !self.locked && self.space != Space::Set {
                    self.space = Space::Set;
                    self.filtering = false;
                    self.pending = None;
                    self.fx_due = None;
                }
                return Action::OpenSet(id);
            }
        }
        if let Some(t) = self.tools.as_mut() {
            t.list = None;
        }
        let (space, tab, label) = SPACES[l.at];
        let action = if space == Space::Library && self.tab != tab {
            self.tab = tab;
            self.filter.clear();
            self.pending = None;
            if self.space == Space::Library {
                Action::None
            } else {
                self.go_to(space)
            }
        } else if self.space != space {
            self.go_to(space)
        } else {
            Action::None
        };
        self.message.legacy(format!("espace : {}", &label[2..]));
        action
    }

    /// ④ dans une liste ou dans « preset ▸ » : retour aux entrées de la couche.
    pub(super) fn tools_list_back(&mut self) -> Action {
        self.instrument.forget();
        if let Some(t) = self.tools.as_mut() {
            t.list = None;
            t.preset = false;
        }
        self.message.clear();
        Action::None
    }

    /// **Outils › preset › enregistrer** : le preset courant, sous son nom — au pied, on ne tape
    /// pas de nom. Une chaîne sans nom se nomme au clavier.
    pub(super) fn tools_save_preset(&mut self) -> Action {
        let Some(name) = self.preset.as_ref().map(|p| p.name.clone()) else {
            self.message.legacy("cette chaîne n'a pas encore de nom : S au clavier".into());
            return Action::None;
        };
        if !self.has_draft_current() {
            self.message.legacy(format!("« {name} » est déjà tel qu'enregistré"));
            return Action::None;
        }
        Action::SavePreset(name)
    }

    /// **Le retour au jeu** : tout se referme avec sa réponse sûre — celle d'`Échap`, dans chaque
    /// fenêtre —, et la visée est oubliée. L'écran ne dit rien : le jeu se voit de nouveau
    /// (`regles-interface.md` § 8) ; une visée oubliée allume le curseur revenu sur le morceau
    /// joué. Le son ne change pas, sauf pour revenir à ce qu'il était (un essai du sélecteur
    /// annulé, par exemple) : c'est l'action rendue.
    pub fn return_to_game(&mut self) -> Action {
        let aimed = self.aim.is_some();
        // déjà au jeu, rien d'ouvert ni de visé : le geste est sans effet, le curseur s'allume
        let idle = is_game(self.context()) && !self.help && self.tools.is_none() && !aimed;
        let last = self.close_surfaces();
        self.message.clear();
        self.forget_aim(aimed);
        if idle {
            self.message.flash(crate::notice::Tone::Bump, crate::notice::Target::Cursor, self.now);
        }
        last
    }

    /// **Referme toutes les surfaces au-dessus du jeu** (`pilotage-au-pied.md` § 2) : la couche
    /// d'outils, l'aide, puis chaque fenêtre avec sa réponse sûre — celle d'`Échap` —, et
    /// l'accordeur, dont `Échap` rend le son. Sert au retour au jeu, et à l'ouverture de
    /// l'accordeur, qui ne s'ouvre qu'au-dessus du jeu. Rend la dernière action qu'une fenêtre a
    /// demandée en se refermant (un essai du sélecteur annulé rejoue l'ancien son).
    pub(super) fn close_surfaces(&mut self) -> Action {
        self.tools = None;
        self.help = false;
        let mut last = Action::None;
        // chaque `Échap` remonte d'un niveau ; huit suffisent largement (l'éditeur et sa saisie
        // en font deux), et la borne garde d'une boucle si une fenêtre ne se refermait pas
        for _ in 0..8 {
            if is_game(self.context()) {
                break;
            }
            let a = self.on_key(Key::Esc);
            if a != Action::None {
                last = a;
            }
        }
        last
    }

    /// Ce qui joue, en une ligne : la phrase du retour au jeu.
    pub fn playing_line(&self) -> String {
        if let Some((set, at)) = self.set.as_ref().and_then(|s| s.at.map(|at| (s, at))) {
            let title = crate::midi_rules::title(&set.spec, at.0);
            let sound = set.spec.songs.get(at.0).and_then(|s| s.sounds.get(at.1)).map(|s| s.preset.as_str());
            return format!("tu joues {} {title} · {}", at.0 + 1, sound.unwrap_or("?"));
        }
        match (self.space, self.preset.as_ref()) {
            (Space::Library, _) => "tu écoutes le banc d'essai".into(),
            (_, Some(p)) => format!("tu joues {}", p.name),
            _ => "tu joues la chaîne".into(),
        }
    }

    /// **Le clavier dans la couche d'outils** : `Échap` en sort (ou revient aux entrées depuis une
    /// liste), `j` ramène au jeu, et dans une liste ↑ ↓ visent, `Entrée` choisit. Une modale :
    /// rien ne retombe derrière elle — les touches de la pédale la referment d'abord, plus haut.
    pub(super) fn tools_key(&mut self, key: Key) -> Action {
        let in_list = self.tools.as_ref().is_some_and(|t| t.list.is_some());
        let in_tempo = self.tools.as_ref().is_some_and(|t| t.tempo);
        let in_preset = self.tools.as_ref().is_some_and(|t| t.preset);
        match key {
            Key::Esc if in_preset => self.tools_list_back(),
            Key::Char('S') if in_preset => self.save_preset(),
            Key::Char('d') if in_preset => self.ask_revert_preset(),
            Key::Char('j') => self.return_to_game(),
            // « tempo · clic » : `Échap` ramène au jeu, comme ④
            Key::Esc if in_tempo => self.return_to_game(),
            Key::Esc if in_list => self.tools_list_back(),
            Key::Esc => self.exit_tools(),
            Key::Up if in_list => self.tools_list_step(false),
            Key::Down if in_list => self.tools_list_step(true),
            Key::Enter if in_list => self.tools_list_choose(),
            _ => {
                self.message.legacy("outils : ④ ou Échap pour sortir, j pour revenir au jeu".into());
                Action::None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::midi::tests::scene;
    use super::super::tests::sample;
    use super::*;
    use midi_io::Event;

    const MS: u64 = 1000;

    /// Un switch frappé à `t` ms (0 à `t + 100`).
    fn tap(s: &mut State, cc: u8, t: u64) -> Action {
        s.on_midi(Event::Control { cc, value: 127 }, t * MS, 0);
        s.on_midi(Event::Control { cc, value: 0 }, (t + 100) * MS, 0)
    }

    /// Un switch tenu à `t` ms : le maintien part au tour de boucle de `t + 650`.
    fn hold(s: &mut State, cc: u8, t: u64) -> Action {
        s.on_midi(Event::Control { cc, value: 127 }, t * MS, 0);
        let a = s.tick(t + 650);
        s.on_midi(Event::Control { cc, value: 0 }, (t + 700) * MS, 0);
        a
    }

    fn msg(s: &State) -> String {
        s.message.text().unwrap_or_default().to_string()
    }

    #[test]
    fn quatre_tenu_ouvre_les_outils_et_espace_change_d_espace() {
        let mut s = sample();
        hold(&mut s, 108, 0);
        assert_eq!(s.tools, Some(Tools { page: 0, list: None, tempo: false, preset: false }));
        assert_eq!(s.context(), Context::Tools);
        tap(&mut s, 105, 1_000); // ① espace ▸
        assert_eq!(
            s.tools.as_ref().and_then(|t| t.list.as_ref()).map(|l| l.at),
            Some(0),
            "la liste s'ouvre sur l'onglet courant"
        );
        for t in [2_000, 3_000, 4_000] {
            tap(&mut s, 106, t); // ② : IR, Mélange, Chaîne
        }
        assert_eq!(s.space, Space::Library, "viser ne change rien");
        tap(&mut s, 107, 5_000); // ③ choisit
        assert_eq!((s.space, msg(&s).as_str()), (Space::Chain, "espace : Chaîne"));
        assert_eq!(s.context(), Context::Tools, "la couche reste");
        tap(&mut s, 108, 6_000); // ④ sort
        assert_eq!(s.tools, None);
        assert_eq!(msg(&s), "tu joues la chaîne");
    }

    #[test]
    fn les_pages_tournent_et_la_scene_n_en_a_qu_une() {
        let mut s = sample();
        hold(&mut s, 108, 0);
        hold(&mut s, 108, 1_000);
        assert_eq!(s.tools.as_ref().map(|t| t.page), Some(1), "4 tenu : la page suivante");
        hold(&mut s, 108, 2_000);
        assert_eq!(s.tools.as_ref().map(|t| t.page), Some(0), "en boucle");
        hold(&mut s, 106, 3_000);
        assert_eq!(s.tools.as_ref().map(|t| t.page), Some(1), "2 tenu : la page d'après");
        hold(&mut s, 105, 4_000);
        assert_eq!(s.tools.as_ref().map(|t| t.page), Some(0), "1 tenu : la page d'avant");
        let mut stage = scene();
        stage.locked = true;
        hold(&mut stage, 108, 0);
        assert_eq!(stage.context(), Context::Tools);
        hold(&mut stage, 108, 2_000);
        assert_eq!(stage.tools, None, "une seule page : 4 tenu ramène au jeu");
        assert_eq!(msg(&stage), "", "le retour au jeu ne dit rien : le jeu se voit");
    }

    #[test]
    fn sur_scene_une_touche_de_la_pedale_ne_change_pas_d_espace() {
        let mut s = scene();
        s.locked = true;
        hold(&mut s, 108, 0);
        s.on_key(Key::Char('1'));
        assert_eq!((s.tools.clone(), s.space), (None, Space::Set));
    }

    #[test]
    fn quatre_tenu_et_j_ramenent_au_jeu_de_partout() {
        let mut s = sample();
        s.on_key(Key::Char('P')); // la banque
        tap(&mut s, 105, 0);
        assert_eq!(msg(&s), "cette fenêtre se ferme au clavier, ou 4 tenu");
        hold(&mut s, 108, 1_000);
        assert!(s.bank.is_none(), "la fenêtre est refermée");
        assert_eq!(msg(&s), "", "le retour au jeu ne dit rien : le jeu se voit");
        // une saisie : les switchs se taisent, 4 tenu la referme
        s.on_key(Key::Char('/'));
        assert_eq!(s.context(), Context::Filtering);
        tap(&mut s, 105, 2_000);
        assert_eq!(s.context(), Context::Filtering);
        hold(&mut s, 108, 3_000);
        assert!(is_game(s.context()), "{:?}", s.context());
        // `j` depuis une liste des outils
        hold(&mut s, 108, 4_000);
        tap(&mut s, 105, 5_000);
        assert_eq!(s.context(), Context::ToolsList);
        s.on_key(Key::Char('j'));
        assert_eq!(s.tools, None);
    }

    /// L'action d'un switch frappé, qu'elle parte à l'appui ou au relâcher.
    fn tap_action(s: &mut State, cc: u8, t: u64) -> Action {
        let a = s.on_midi(Event::Control { cc, value: 127 }, t * MS, 0);
        let b = s.on_midi(Event::Control { cc, value: 0 }, (t + 100) * MS, 0);
        if a == Action::None {
            b
        } else {
            a
        }
    }

    /// **Outils › instrument ▸** : celui qui joue est marqué ; ③ propose, ③ encore dans les 5 s
    /// relance la session ; ④ oublie la proposition.
    #[test]
    fn instrument_trois_deux_fois_dans_les_cinq_secondes() {
        use super::super::midi::instrument::{Instruments, Relaunch};
        let mut s = scene();
        s.locked = true;
        let mut mine = Instruments::default();
        mine.list = vec![(1, "1 BB 735A".into()), (2, "2 Fretless".into())];
        mine.now = Some(1);
        s.instrument = mine;
        hold(&mut s, 108, 0);
        tap(&mut s, 106, 1_000); // ② instrument ▸ (la scène : tempo · clic, instrument, set)
        assert_eq!(s.context(), Context::ToolsList);
        assert_eq!(s.tool_list_rows(), ["1 BB 735A (joué)", "2 Fretless"]);
        tap(&mut s, 106, 2_000); // ② vise Fretless
        assert_eq!(tap_action(&mut s, 107, 3_000), Action::None, "③ : une proposition, le son ne change pas");
        assert_eq!(msg(&s), "Passer à 2 Fretless ? ③ encore (5 s) · ④ non");
        tap(&mut s, 108, 4_000); // ④ non
        assert_eq!(s.context(), Context::Tools);
        tap(&mut s, 106, 5_000);
        tap(&mut s, 106, 6_000);
        assert_eq!(tap_action(&mut s, 107, 7_000), Action::None, "④ a oublié : ③ propose de nouveau");
        assert_eq!(
            tap_action(&mut s, 107, 8_000),
            Action::Relaunch(Relaunch { number: 2, recalibrate: false }),
            "③ encore : la relance"
        );
    }

    /// Carte absente, « instrument ▸ » refuse comme le CC : ③, puis ③ encore, ne relancent rien.
    #[test]
    fn instrument_sans_carte_ne_relance_pas() {
        use super::super::midi::instrument::Instruments;
        let mut s = scene();
        let mut mine = Instruments::default();
        mine.list = vec![(1, "1 BB 735A".into()), (2, "2 Fretless".into())];
        mine.now = Some(1);
        s.instrument = mine;
        s.locked = true;
        hold(&mut s, 108, 0);
        tap(&mut s, 106, 1_000);
        tap(&mut s, 106, 2_000);
        assert_eq!(tap_action(&mut s, 107, 3_000), Action::None);
        s.set_card_gone(true);
        for t in [4_000, 5_000] {
            assert_eq!(tap_action(&mut s, 107, t), Action::None);
            assert_eq!(msg(&s), "! Carte son sans réponse · instrument gardé");
        }
    }

    /// **Outils › set ▸** : la liste vient de la boucle ; ③ ouvre le set visé, sur scène aussi.
    #[test]
    fn set_trois_ouvre_le_set_choisi() {
        use super::super::set::screen::Entry as E;
        let mut s = scene();
        s.locked = true;
        hold(&mut s, 108, 0);
        assert_eq!(tap_action(&mut s, 107, 1_000), Action::ListSets, "③ set ▸ demande les sets");
        assert_eq!(tap_action(&mut s, 107, 1_500), Action::None, "liste encore vide : ③ ne choisit rien");
        let set = |id: &str, name: &str| E::Set {
            id: id.into(),
            stem: id.into(),
            name: name.into(),
            songs: 1,
            sounds: 1,
            rel: String::new(),
        };
        s.adopt_sets(vec![set("a", "Concert"), set("b", "Répète")]);
        assert_eq!(s.tool_list_rows(), ["Concert", "Répète"]);
        tap(&mut s, 106, 2_000);
        assert_eq!(tap_action(&mut s, 107, 3_000), Action::OpenSet("b".into()));
        assert_eq!(s.context(), Context::Tools, "la couche reste");
    }

    #[test]
    fn un_program_change_referme_les_outils_et_agit() {
        let mut s = scene();
        hold(&mut s, 108, 0);
        assert!(s.tools.is_some());
        s.on_midi(Event::ProgramChange(4), 1_000 * MS, 0);
        assert_eq!(s.tools, None);
    }
}
