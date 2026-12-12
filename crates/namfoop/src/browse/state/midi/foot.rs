//! **Le pédalier à quatre switchs** (`docs/design/pilotage-au-pied.md` § 3 à § 5, ADR 0014) : un
//! CC de switch entre, le détecteur ([`super::super::pedal`]) en tire un geste, la liaison du
//! contexte ([`super::super::bindings::foot`]) en fait une commande, et la commande agit ici.
//!
//! **Le morceau visé** (§ 5) se vise, puis se joue, comme `↑` `↓` puis `Entrée` au clavier :
//! 1 tenu et 2 tenu visent sans rien changer à l'oreille, ① ② ③ jouent alors le son choisi du
//! morceau visé. ④, [`AIM_FORGET_MS`] sans geste, ou un son qui change par ailleurs (Ableton, le
//! clavier) l'oublient.

use super::super::bindings::foot::{self, FootCommand, FootGesture};
use super::super::context::Context;
use super::super::pedal::Gesture;
use super::super::set::At;
use super::super::{Action, State};
use crate::notice::{Target, Tone};

/// Sans geste pendant ce délai, le morceau visé est oublié : rien n'a changé.
pub const AIM_FORGET_MS: u64 = 6_000;

/// Un morceau visé au pied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Aim {
    /// Le morceau visé.
    pub song: usize,
    /// Le dernier geste (ms) : c'est de lui que part le délai d'oubli.
    last_ms: u64,
    /// Le son joué quand on a visé : s'il change sans le pied, la visée n'a plus de sens.
    from: Option<At>,
}

impl State {
    /// **Un CC de switch** : 64 ou plus est l'appui, moins le relâcher.
    pub(super) fn midi_switch(&mut self, switch: usize, value: u8, at_us: u64) -> Action {
        let ctx = self.context();
        let gesture = if value >= 64 {
            self.pedal.press(switch, at_us, foot::holds_in(ctx, self.game_context(), switch))
        } else {
            self.pedal.release(switch, at_us)
        };
        match gesture {
            Some(g) => self.on_gesture(g, at_us / 1000),
            None => Action::None,
        }
    }

    /// Le temps passe : un switch tenu donne son maintien, une visée trop vieille s'oublie.
    pub(in super::super) fn foot_tick(&mut self, now_ms: u64) -> Option<Action> {
        if let Some(a) = self.aim {
            let moved = self.set.as_ref().map(|s| s.at) != Some(a.from);
            if moved {
                self.forget_aim(false);
            } else if now_ms >= a.last_ms + AIM_FORGET_MS {
                self.forget_aim(true);
            }
        }
        let g = self.pedal.tick(now_ms * 1000)?;
        Some(self.on_gesture(g, now_ms))
    }

    fn on_gesture(&mut self, g: Gesture, now_ms: u64) -> Action {
        // un geste arrive : comme une touche, il efface la ligne d'un refus (ADR 0015)
        self.message.gesture();
        let ctx = self.context();
        // l'instant du geste : celui de l'**appui** pour une frappe, même partie au relâcher —
        // c'est ce qui garde le tap tempo juste (ADR 0014)
        let at_ms = match g {
            Gesture::Tap { at_us, .. } => at_us / 1000,
            Gesture::Hold { .. } => now_ms,
        };
        let key = match g {
            Gesture::Tap { switch, .. } => FootGesture::Tap(switch),
            Gesture::Hold { switch } => FootGesture::Hold(switch),
        };
        let command = foot::command_in(ctx, self.game_context(), key);
        // pendant une saisie, on est au clavier : seul le retour au jeu passe
        if self.typing() && command != Some(FootCommand::ReturnToGame) {
            return Action::None;
        }
        if command.is_none() {
            if matches!(
                ctx,
                Context::Chain | Context::ChainMerge | Context::Models | Context::Irs | Context::Blend
            ) {
                self.message.legacy("③ n'a rien à faire ici".into());
            } else if ctx == Context::Tuner {
                self.message.legacy("l'accordeur coupe la basse : ④ rend le son".into());
            } else if !matches!(
                ctx,
                Context::Tools
                    | Context::ToolsList
                    | Context::ToolsTempo
                    | Context::ToolsPreset
                    | Context::Set
                    | Context::Stage
            ) {
                self.message.legacy("cette fenêtre se ferme au clavier, ou 4 tenu".into());
            }
            return Action::None;
        }
        match command {
            Some(FootCommand::PlaySound(k)) => self.foot_play(k),
            Some(FootCommand::AimPrev) => self.aim_step(false, now_ms),
            Some(FootCommand::AimNext) => self.aim_step(true, now_ms),
            Some(FootCommand::PresetPrev) => self.step_preset(false),
            Some(FootCommand::PresetNext) => self.step_preset(true),
            Some(FootCommand::PresetPagePrev) => self.page_preset(false),
            Some(FootCommand::PresetPageNext) => self.page_preset(true),
            Some(FootCommand::LinePrev) => self.foot_line(false, false),
            Some(FootCommand::LineNext) => self.foot_line(true, false),
            Some(FootCommand::LinePagePrev) => self.foot_line(false, true),
            Some(FootCommand::LinePageNext) => self.foot_line(true, true),
            Some(FootCommand::TapTempo) => self.foot_tap(at_ms),
            Some(FootCommand::Tuner) => {
                let a = self.open_tuner();
                self.message.legacy("accordeur · basse coupée".into());
                a
            }
            Some(FootCommand::RestoreSound) => {
                self.restore_sound();
                self.message.legacy("son rendu".into());
                Action::None
            }
            Some(FootCommand::Click) => self.toggle_metronome(),
            Some(FootCommand::Answer(c)) => self.question_foot(c),
            Some(FootCommand::SavePreset) => self.tools_save_preset(),
            Some(FootCommand::RevertPreset) => self.ask_revert_preset(),
            Some(FootCommand::OpenTools) => self.open_tools(),
            Some(FootCommand::ToolEntry(i)) => self.tools_entry(i),
            Some(FootCommand::ToolsPrev) => self.tools_page(false),
            Some(FootCommand::ToolsNext) => self.tools_page(true),
            Some(FootCommand::ToolsCycle) => self.tools_cycle(),
            Some(FootCommand::ExitTools) => self.exit_tools(),
            Some(FootCommand::ListPrev) => self.tools_list_step(false),
            Some(FootCommand::ListNext) => self.tools_list_step(true),
            Some(FootCommand::ListChoose) => self.tools_list_choose(),
            Some(FootCommand::ListBack) => self.tools_list_back(),
            Some(FootCommand::ReturnToGame) => self.return_to_game(),
            None => Action::None,
        }
    }

    /// **④ au jeu** : le tap tempo, daté de l'appui. Pendant une visée, ④ l'oublie
    /// (`pilotage-au-pied.md` § 5 et § 7). À l'accordeur, ④ est une autre surface : il rend le son.
    fn foot_tap(&mut self, at_ms: u64) -> Action {
        if self.aim.is_some() {
            self.forget_aim(true);
            return Action::None;
        }
        self.tap_tempo_at(at_ms)
    }

    /// **Le son k du morceau joué**, ou du morceau visé : tout de suite, sur ce son-là.
    fn foot_play(&mut self, k: usize) -> Action {
        let Some(set) = self.set.as_ref() else {
            self.message.legacy("aucun set ouvert : L en choisit un".into());
            return Action::None;
        };
        let song = self.aim.map(|a| a.song).or(set.at.map(|a| a.0)).unwrap_or(set.cursor);
        let count = set.spec.songs.get(song).map_or(0, |s| s.sounds.len());
        if k >= count {
            // le switch n'a pas de son ici : sa case de la barre s'allume, sans texte
            self.message.flash(Tone::Bump, Target::Switch(k), self.now);
            return Action::None;
        }
        self.aim = None;
        self.play_set_sound((song, k))
    }

    /// **Viser** le morceau d'avant ou d'après : chaque maintien avance d'un pas, le son ne change
    /// pas. Le Set ne boucle pas : au bout, on le dit et la visée reste où elle est.
    fn aim_step(&mut self, down: bool, now_ms: u64) -> Action {
        let Some(set) = self.set.as_mut() else {
            self.message.legacy("aucun set ouvert : L en choisit un".into());
            return Action::None;
        };
        let from = self.aim.map(|a| a.song).or(set.at.map(|a| a.0)).unwrap_or(set.cursor);
        let to = if down { from + 1 } else { from.wrapping_sub(1) };
        if to >= set.spec.songs.len() {
            if let Some(a) = self.aim.as_mut() {
                a.last_ms = now_ms;
            }
            self.message.flash(Tone::Bump, Target::Cursor, self.now);
            return Action::None;
        }
        set.cursor = to;
        self.aim = Some(Aim { song: to, last_ms: now_ms, from: set.at });
        // viser se voit : le curseur se déplace, le morceau visé passe en ambre
        self.message.clear();
        Action::None
    }

    /// Oublie le morceau visé ; le curseur revient au morceau joué. `say` : l'éclat sur le curseur
    /// revenu (④ et le délai) ; un son changé par ailleurs a déjà répondu lui-même.
    pub(in super::super) fn forget_aim(&mut self, say: bool) {
        if self.aim.take().is_none() {
            return;
        }
        let Some(set) = self.set.as_mut() else { return };
        if let Some((song, _)) = set.at {
            set.cursor = song;
        }
        if say {
            self.message.flash(Tone::Info, Target::Cursor, self.now);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::space::Space;
    use super::super::tests::{at, scene};
    use super::*;
    use midi_io::Event;

    const MS: u64 = 1000;

    /// Un switch frappé : 127 à `t` ms, 0 à `t + 100` ms.
    fn tap(s: &mut State, cc: u8, t: u64) -> Action {
        s.on_midi(Event::Control { cc, value: 127 }, t * MS, 0);
        s.on_midi(Event::Control { cc, value: 0 }, (t + 100) * MS, 0)
    }

    /// Un switch tenu : 127 à `t` ms, le tour de boucle à `t + 650`, 0 à `t + 700`.
    fn hold(s: &mut State, cc: u8, t: u64) {
        s.on_midi(Event::Control { cc, value: 127 }, t * MS, 0);
        s.tick(t + 650);
        s.on_midi(Event::Control { cc, value: 0 }, (t + 700) * MS, 0);
    }

    fn msg(s: &State) -> String {
        s.message.text().unwrap_or_default().to_string()
    }

    /// Ce que l'écran vient de répondre : son ton et sa cible.
    fn answer(s: &State) -> Option<(Tone, Target)> {
        s.message.answer()
    }

    #[test]
    fn les_switchs_jouent_les_sons_du_morceau_joue_au_relacher() {
        let mut s = scene();
        assert!(!s.pedal.seen);
        assert_eq!(s.on_midi(Event::Control { cc: 106, value: 127 }, 0, 0), Action::None, "rien à l'appui");
        assert!(s.pedal.seen, "un pédalier est là");
        assert!(matches!(s.on_midi(Event::Control { cc: 106, value: 0 }, 100 * MS, 0), Action::Play { .. }));
        assert_eq!(at(&s), Some((0, 1)));
        assert_eq!(tap(&mut s, 107, 1_000), Action::None);
        assert_eq!(
            (msg(&s).as_str(), answer(&s)),
            ("", Some((Tone::Bump, Target::Switch(2)))),
            "sa case s'allume"
        );
        assert_eq!(at(&s), Some((0, 1)), "le son n'a pas changé");
    }

    #[test]
    fn deux_tenu_vise_sans_rien_changer_puis_un_son_joue_le_morceau_vise() {
        let mut s = scene();
        hold(&mut s, 106, 0);
        assert_eq!(s.aim.map(|a| a.song), Some(1));
        assert_eq!((msg(&s).as_str(), answer(&s)), ("", None), "viser se voit : rien à dire");
        assert_eq!(at(&s), Some((0, 0)), "rien ne change à l'oreille");
        assert_eq!(s.set.as_ref().map(|x| x.cursor), Some(1), "la set list montre le morceau visé");
        assert!(matches!(tap(&mut s, 106, 1_000), Action::Play { .. }));
        assert_eq!(at(&s), Some((1, 1)), "le son 2 du morceau visé, tout de suite");
        assert_eq!(s.aim, None);
    }

    #[test]
    fn la_visee_s_oublie_par_quatre_ou_apres_six_secondes() {
        let mut s = scene();
        hold(&mut s, 106, 0);
        tap(&mut s, 108, 1_000);
        assert_eq!((s.aim, answer(&s)), (None, Some((Tone::Info, Target::Cursor))));
        assert_eq!(s.set.as_ref().map(|x| x.cursor), Some(0), "le curseur revient au morceau joué");
        assert_eq!(s.tempo_source(), engine::tempo::TempoSource::Preset, "④ n'a pas tapé");
        hold(&mut s, 106, 2_000); // le maintien part au tour de boucle de 2 650 ms
        s.tick(2_650 + AIM_FORGET_MS - 1);
        assert!(s.aim.is_some());
        s.tick(2_650 + AIM_FORGET_MS);
        assert_eq!((s.aim, answer(&s)), (None, Some((Tone::Info, Target::Cursor))));
        assert_eq!(at(&s), Some((0, 0)));
    }

    #[test]
    fn le_set_ne_boucle_pas_et_un_program_change_oublie_la_visee() {
        let mut s = scene();
        hold(&mut s, 105, 0);
        assert_eq!((s.aim, answer(&s)), (None, Some((Tone::Bump, Target::Cursor))), "le début du set");
        hold(&mut s, 106, 1_000);
        hold(&mut s, 106, 2_000);
        assert_eq!(answer(&s), Some((Tone::Bump, Target::Cursor)), "la fin du set");
        assert_eq!(s.aim.map(|a| a.song), Some(1), "la visée reste où elle est");
        s.on_midi(Event::ProgramChange(2), 3_000 * MS, 0);
        assert_eq!(s.aim, None, "un automatisme passe toujours");
    }

    /// Dans la Chaîne, ① ② chargent le preset voisin et 1 tenu / 2 tenu une page : la banque
    /// boucle par les bouts.
    #[test]
    fn dans_la_chaine_un_et_deux_parcourent_les_presets() {
        let mut s = scene();
        s.space = Space::Chain;
        let first = s.preset_index();
        assert!(matches!(tap(&mut s, 106, 0), Action::Play { .. }), "② : le preset d'après, entendu");
        assert_ne!(s.preset_index(), first);
        tap(&mut s, 105, 1_000);
        assert_eq!(s.preset_index(), first, "① : le preset d'avant");
        hold(&mut s, 106, 2_000);
        assert_eq!(s.preset_index(), Some(s.presets.len() - 1), "2 tenu : une page, arrêtée au bout");
        hold(&mut s, 106, 3_000);
        assert_eq!(s.preset_index(), Some(0), "du bout, la banque boucle");
        assert_eq!(at(&s), Some((0, 0)), "le set n'a pas bougé : les espaces sont indépendants");
    }

    /// Dans la Bibliothèque, ① ② passent à la ligne voisine — entendue après le délai d'écoute,
    /// en boucle —, 1 tenu / 2 tenu sautent une page, et le filtre tapé au clavier reste actif.
    #[test]
    fn dans_la_bibliotheque_un_et_deux_parcourent_les_lignes() {
        let mut s = super::super::super::tests::sample();
        assert_eq!(s.space, Space::Library);
        let n = s.row_count();
        assert!(n > 1);
        assert_eq!(tap(&mut s, 106, 0), Action::None, "② : rien tout de suite");
        assert_eq!((s.cursor(), s.pending.is_some()), (1, true), "la ligne d'après, écoute en attente");
        assert_eq!(msg(&s), format!("2/{n}"));
        tap(&mut s, 105, 1_000);
        tap(&mut s, 105, 2_000);
        assert_eq!(s.cursor(), n - 1, "① depuis la première : la dernière, la liste boucle");
        hold(&mut s, 105, 3_000);
        assert_eq!(s.cursor(), (n - 1).saturating_sub(super::super::super::lists::PAGE), "1 tenu : une page");
        // le filtre du clavier : le pied parcourt la liste filtrée, et le message le rappelle
        s.filter = "zzz-rien".into();
        tap(&mut s, 106, 4_000);
        assert_eq!(msg(&s), "rien ne correspond au filtre : / au clavier pour le changer");
    }

    /// À l'accordeur, ① dans la Chaîne charge le preset d'avant, et le son revient avec lui.
    #[test]
    fn a_l_accordeur_un_preset_rend_le_son() {
        let mut s = scene();
        s.space = Space::Chain;
        s.on_key(crate::tui::Key::Char('u'));
        assert_eq!(s.context(), Context::Tuner);
        let first = s.preset_index();
        tap(&mut s, 106, 0);
        assert_ne!(s.preset_index(), first);
        assert!(s.tuner.is_none() && msg(&s).ends_with("· son rendu"), "{}", msg(&s));
        // dans la Bibliothèque, une ligne aussi
        let mut s = super::super::super::tests::sample();
        s.on_key(crate::tui::Key::Char('u'));
        assert_eq!(s.context(), Context::Tuner);
        tap(&mut s, 106, 1_000);
        assert!(s.tuner.is_none() && msg(&s).ends_with("· son rendu"), "{}", msg(&s));
    }

    /// ④ tape le tempo, **daté de l'appui** : les relâchers irréguliers ne le faussent pas.
    #[test]
    fn quatre_tape_le_tempo_date_de_l_appui() {
        let mut s = scene();
        s.on_midi(Event::Control { cc: 108, value: 127 }, 0, 0);
        s.on_midi(Event::Control { cc: 108, value: 0 }, 300 * MS, 0);
        assert_eq!(answer(&s), Some((Tone::Info, Target::Tempo)), "une frappe : le tempo s'allume");
        s.on_midi(Event::Control { cc: 108, value: 127 }, 500 * MS, 0);
        s.on_midi(Event::Control { cc: 108, value: 0 }, 550 * MS, 0);
        assert_eq!(s.tempo_source(), engine::tempo::TempoSource::Tap);
        assert!((s.heard_tempo_bpm() - 120.0).abs() < 0.2, "{} BPM", s.heard_tempo_bpm());
    }

    /// 3 tenu coupe la basse ; ④ la rend ; un son la rend aussi, et joue.
    #[test]
    fn trois_tenu_ouvre_l_accordeur_et_quatre_ou_un_son_le_referment() {
        let mut s = scene();
        hold(&mut s, 107, 0);
        assert!(s.bass_cut());
        assert_eq!(msg(&s), "accordeur · basse coupée");
        tap(&mut s, 108, 1_000);
        assert!(!s.bass_cut() && msg(&s) == "son rendu");
        hold(&mut s, 107, 2_000);
        assert!(matches!(tap(&mut s, 106, 3_000), Action::Play { .. }));
        assert!(!s.bass_cut(), "un son rend le son, et joue");
    }

    /// « tempo · clic » : ① ② tapent (à l'appui, sans maintien à attendre), ③ le clic, ④ le jeu.
    #[test]
    fn tempo_clic_dans_les_outils() {
        let mut s = scene();
        s.metronome_routed = true;
        hold(&mut s, 108, 0);
        tap(&mut s, 106, 1_000); // ② tempo · clic ▸
        assert_eq!(s.context(), Context::ToolsTempo);
        s.on_midi(Event::Control { cc: 105, value: 127 }, 2_000 * MS, 0);
        s.on_midi(Event::Control { cc: 106, value: 127 }, 2_500 * MS, 0);
        assert_eq!(s.tempo_source(), engine::tempo::TempoSource::Tap, "① puis ② : deux frappes");
        s.on_midi(Event::Control { cc: 105, value: 0 }, 2_600 * MS, 0);
        s.on_midi(Event::Control { cc: 106, value: 0 }, 2_600 * MS, 0);
        tap(&mut s, 107, 3_000);
        assert!(s.metronome, "③ allume le clic");
        tap(&mut s, 108, 4_000);
        assert_eq!(s.tools, None, "④ ramène au jeu");
    }

    /// À l'accordeur, 4 tenu ramène au jeu et rend le son : les outils ne s'ouvrent pas sous lui.
    /// 3 tenu rend aussi le son ; viser un morceau ne le rend pas.
    #[test]
    fn a_l_accordeur_quatre_tenu_ramene_au_jeu_et_viser_ne_rend_pas_le_son() {
        let mut s = scene();
        hold(&mut s, 107, 0);
        assert_eq!(s.context(), Context::Tuner);
        hold(&mut s, 106, 1_000);
        assert!(s.bass_cut() && s.aim.is_some(), "viser ne rend pas le son");
        hold(&mut s, 108, 2_000);
        assert!(!s.bass_cut() && s.tools.is_none(), "4 tenu : retour au jeu, pas les outils");
        hold(&mut s, 107, 3_000);
        hold(&mut s, 107, 4_000);
        assert!(!s.bass_cut(), "3 tenu rend le son");
    }

    /// Ouvrir l'accordeur referme d'abord ce qui est ouvert : rien ne reste caché sous lui.
    #[test]
    fn ouvrir_l_accordeur_referme_les_outils_et_les_fenetres() {
        let mut s = scene();
        hold(&mut s, 108, 0);
        assert!(s.tools.is_some());
        s.on_midi(Event::Control { cc: 15, value: 127 }, 1_000 * MS, 0);
        assert_eq!(
            (s.tools.clone(), s.context()),
            (None, Context::Tuner),
            "Ableton : les outils se referment"
        );
        s.on_key(crate::tui::Key::Char('u'));
        s.on_key(crate::tui::Key::Char('L'));
        assert!(s.set_picker.is_some(), "hors accordage, L ouvre les sets");
        s.on_key(crate::tui::Key::Char('u'));
        assert!(s.set_picker.is_none() && s.context() == Context::Tuner, "u referme la fenêtre, puis coupe");
        s.on_key(crate::tui::Key::Char('L'));
        assert!(s.set_picker.is_none(), "à l'accordeur, L est refusé");
        assert_eq!(msg(&s), "l'accordeur coupe la basse : u ou Échap rend le son");
    }

    /// Une Question se répond au pied : ① ② choisissent, ③ valide, ④ la sûre ; les switchs ne
    /// jouent aucun son pendant ce temps.
    #[test]
    fn une_question_se_repond_au_pied() {
        let mut s = scene();
        s.locked = true;
        s.on_key(crate::tui::Key::Char('q'));
        assert_eq!(s.context(), Context::StageQuit);
        assert_eq!(tap(&mut s, 108, 0), Action::None, "④ : rester");
        assert!(!s.confirm_quit && at(&s) == Some((0, 0)));
        s.on_key(crate::tui::Key::Char('q'));
        tap(&mut s, 106, 1_000); // ② : « Quitter la scène »
        assert_eq!(at(&s), Some((0, 0)), "② n'a pas joué de son");
        // une Question ne porte aucun maintien : ③ part à l'appui
        assert_eq!(
            s.on_midi(Event::Control { cc: 107, value: 127 }, 2_000 * MS, 0),
            Action::Quit,
            "③ valide"
        );
    }

    /// Au pied, une réponse n'écrit jamais rien : « Enregistrer puis quitter » se refuse.
    #[test]
    fn au_pied_une_reponse_qui_ecrit_se_refuse() {
        let mut s = scene();
        s.on_key(crate::tui::Key::Char('2'));
        s.on_key(crate::tui::Key::Char('x')); // la chaîne change : il y a à perdre
        s.on_key(crate::tui::Key::Char('q'));
        assert_eq!(s.context(), Context::ConfirmQuit);
        tap(&mut s, 106, 0); // ② : « Enregistrer puis quitter »
        assert_eq!(tap(&mut s, 107, 1_000), Action::None);
        assert_eq!(msg(&s), "au pied, rien ne s'écrit : S au clavier");
        assert!(s.confirm_quit, "la question attend toujours");
    }

    /// Un Program Change referme la question avec sa réponse sûre, puis agit.
    #[test]
    fn un_program_change_referme_la_question() {
        let mut s = scene();
        s.locked = true;
        s.on_key(crate::tui::Key::Char('q'));
        s.on_midi(Event::ProgramChange(4), 0, 0);
        assert!(!s.confirm_quit);
    }
}
