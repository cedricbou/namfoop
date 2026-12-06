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
            self.pedal.press(switch, at_us, foot::holds(ctx, switch))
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
        let ctx = self.context();
        let key = match g {
            Gesture::Tap { switch, .. } => FootGesture::Tap(switch),
            Gesture::Hold { switch } => FootGesture::Hold(switch),
        };
        let command = foot::command(ctx, key);
        // pendant une saisie, on est au clavier : seul le retour au jeu passe
        if self.typing() && command != Some(FootCommand::ReturnToGame) {
            return Action::None;
        }
        if command.is_none() {
            if matches!(
                ctx,
                Context::Chain | Context::ChainMerge | Context::Models | Context::Irs | Context::Blend
            ) {
                self.message = Some("le pédalier joue dans l'espace Set (3) · 4 tenu : les outils".into());
            } else if !matches!(ctx, Context::Tools | Context::ToolsList | Context::Set | Context::Stage) {
                self.message = Some("cette fenêtre se ferme au clavier, ou 4 tenu".into());
            }
            return Action::None;
        }
        match command {
            Some(FootCommand::PlaySound(k)) => self.foot_play(k),
            Some(FootCommand::AimPrev) => self.aim_step(false, now_ms),
            Some(FootCommand::AimNext) => self.aim_step(true, now_ms),
            Some(FootCommand::ForgetAim) => {
                self.forget_aim(true);
                Action::None
            }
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

    /// **Le son k du morceau joué**, ou du morceau visé : tout de suite, sur ce son-là.
    fn foot_play(&mut self, k: usize) -> Action {
        let Some(set) = self.set.as_ref() else {
            self.message = Some("aucun set ouvert : L en choisit un".into());
            return Action::None;
        };
        let song = self.aim.map(|a| a.song).or(set.at.map(|a| a.0)).unwrap_or(set.cursor);
        let count = set.spec.songs.get(song).map_or(0, |s| s.sounds.len());
        if k >= count {
            let title = crate::midi_rules::title(&set.spec, song);
            self.message = Some(format!("« {title} » n'a pas de son {}", k + 1));
            return Action::None;
        }
        self.aim = None;
        self.play_set_sound((song, k))
    }

    /// **Viser** le morceau d'avant ou d'après : chaque maintien avance d'un pas, le son ne change
    /// pas. Le Set ne boucle pas : au bout, on le dit et la visée reste où elle est.
    fn aim_step(&mut self, down: bool, now_ms: u64) -> Action {
        let Some(set) = self.set.as_mut() else {
            self.message = Some("aucun set ouvert : L en choisit un".into());
            return Action::None;
        };
        let from = self.aim.map(|a| a.song).or(set.at.map(|a| a.0)).unwrap_or(set.cursor);
        let to = if down { from + 1 } else { from.wrapping_sub(1) };
        if to >= set.spec.songs.len() {
            if let Some(a) = self.aim.as_mut() {
                a.last_ms = now_ms;
            }
            self.message = Some(if down { "fin du set" } else { "début du set" }.into());
            return Action::None;
        }
        set.cursor = to;
        let title = crate::midi_rules::title(&set.spec, to);
        self.aim = Some(Aim { song: to, last_ms: now_ms, from: set.at });
        self.message = Some(format!("→ {} {title}", to + 1));
        Action::None
    }

    /// Oublie le morceau visé ; le curseur revient au morceau joué. `say` : le dire (④ et le
    /// délai) ; un son changé par ailleurs l'a déjà dit lui-même.
    pub(in super::super) fn forget_aim(&mut self, say: bool) {
        if self.aim.take().is_none() {
            return;
        }
        let Some(set) = self.set.as_mut() else { return };
        if let Some((song, _)) = set.at {
            set.cursor = song;
        }
        if say {
            self.message = Some(match set.at {
                Some((song, _)) => {
                    format!("tu joues toujours {} {}", song + 1, crate::midi_rules::title(&set.spec, song))
                }
                None => "rien n'a changé".into(),
            });
        }
    }
}
