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

/// La couche ouverte : sa page, et la liste ouverte depuis elle.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tools {
    pub page: usize,
    /// La liste ouverte (« espace ▸ ») et sa ligne visée. `None` : les entrées de la page.
    pub list: Option<usize>,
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
        self.message = Some("outils : le son ne change pas".into());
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
                if let Some(t) = self.tools.as_mut() {
                    t.list = Some(here);
                }
                self.message = None;
            }
            Entry::TempoClick => {
                if let Some(t) = self.tools.as_mut() {
                    t.tempo = true;
                }
                self.message = Some(format!("♩ {:.0} · ① ② tapent, ③ le clic", self.heard_tempo_bpm()));
            }
            // les autres entrées arrivent avec leurs stories ; d'ici là, l'entrée le dit et
            // renvoie à la touche qui fait déjà la chose
            Entry::Preset => {
                if let Some(t) = self.tools.as_mut() {
                    t.preset = true;
                }
                self.message = None;
            }
            Entry::Instrument => self.message = Some("instrument : pas encore dans les outils".into()),
            Entry::Set => self.message = Some("set : pas encore au pied — au clavier, L".into()),
        }
        Action::None
    }

    /// 1 tenu / 2 tenu dans la couche : la page d'avant ou d'après, sans boucler.
    pub(super) fn tools_page(&mut self, down: bool) -> Action {
        let n = self.tool_pages().len();
        if let Some(t) = self.tools.as_mut() {
            let to = if down { t.page + 1 } else { t.page.wrapping_sub(1) };
            if to < n {
                t.page = to;
            }
            self.message = Some(format!("outils {}/{n}", t.page + 1));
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
            self.message = Some(format!("outils {}/{n}", t.page + 1));
        }
        Action::None
    }

    /// ④ dans la couche : on en sort, le son n'a pas changé.
    pub(super) fn exit_tools(&mut self) -> Action {
        self.tools = None;
        self.message = Some(self.playing_line());
        Action::None
    }

    /// ① ② dans une liste des outils : la ligne d'avant ou d'après, en boucle. Rien ne change.
    pub(super) fn tools_list_step(&mut self, down: bool) -> Action {
        if let Some(i) = self.tools.as_mut().and_then(|t| t.list.as_mut()) {
            let n = SPACES.len();
            *i = if down { (*i + 1) % n } else { (*i + n - 1) % n };
        }
        Action::None
    }

    /// ③ dans une liste : choisir la ligne visée. La liste se referme, la couche reste.
    pub(super) fn tools_list_choose(&mut self) -> Action {
        let Some(i) = self.tools.as_mut().and_then(|t| t.list.take()) else { return Action::None };
        let (space, tab, label) = SPACES[i];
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
        self.message = Some(format!("espace : {}", &label[2..]));
        action
    }

    /// ④ dans une liste ou dans « preset ▸ » : retour aux entrées de la couche.
    pub(super) fn tools_list_back(&mut self) -> Action {
        if let Some(t) = self.tools.as_mut() {
            t.list = None;
            t.preset = false;
        }
        self.message = None;
        Action::None
    }

    /// **Outils › preset › enregistrer** : le preset courant, sous son nom — au pied, on ne tape
    /// pas de nom. Une chaîne sans nom se nomme au clavier.
    pub(super) fn tools_save_preset(&mut self) -> Action {
        let Some(name) = self.preset.as_ref().map(|p| p.name.clone()) else {
            self.message = Some("cette chaîne n'a pas encore de nom : S au clavier".into());
            return Action::None;
        };
        if !self.has_draft_current() {
            self.message = Some(format!("« {name} » est déjà tel qu'enregistré"));
            return Action::None;
        }
        Action::SavePreset(name)
    }

    /// **Le retour au jeu** : tout se referme avec sa réponse sûre — celle d'`Échap`, dans chaque
    /// fenêtre —, la visée est oubliée, et l'écran dit ce qui joue. Le son ne change pas, sauf
    /// pour revenir à ce qu'il était (un essai du sélecteur annulé, par exemple) : c'est l'action
    /// rendue.
    pub fn return_to_game(&mut self) -> Action {
        self.forget_aim(false);
        let last = self.close_surfaces();
        self.message = Some(self.playing_line());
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
                self.message = Some("outils : ④ ou Échap pour sortir, j pour revenir au jeu".into());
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
        s.message.clone().unwrap_or_default()
    }

    #[test]
    fn quatre_tenu_ouvre_les_outils_et_espace_change_d_espace() {
        let mut s = sample();
        hold(&mut s, 108, 0);
        assert_eq!(s.tools, Some(Tools { page: 0, list: None, tempo: false, preset: false }));
        assert_eq!(s.context(), Context::Tools);
        tap(&mut s, 105, 1_000); // ① espace ▸
        assert_eq!(s.tools.as_ref().and_then(|t| t.list), Some(0), "la liste s'ouvre sur l'onglet courant");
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
        assert_eq!(msg(&stage), "tu joues 1 Le Phare · Chill verse");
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
        assert_eq!(msg(&s), "tu écoutes le banc d'essai");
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

    #[test]
    fn un_program_change_referme_les_outils_et_agit() {
        let mut s = scene();
        hold(&mut s, 108, 0);
        assert!(s.tools.is_some());
        s.on_midi(Event::ProgramChange(4), 1_000 * MS, 0);
        assert_eq!(s.tools, None);
    }
}
