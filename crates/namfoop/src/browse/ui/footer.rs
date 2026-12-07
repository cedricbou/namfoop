//! La **barre du bas** : les touches de l'écran où l'on est, dans l'ordre où l'on en a besoin.
//!
//! Son texte **n'est pas écrit ici** : il vient du champ `bar` de la table (`state/bindings/`),
//! seule déclaration des touches. Ce fichier ne garde que ce qui est vraiment **dynamique** — un
//! verbe qui change, une case qui n'apparaît que parfois, la tête de navigation de la Chaîne qui
//! dépend de l'endroit du curseur.
//!
//! Avant, la barre était une cascade de littéraux **parallèle** à celle de `on_key` : rien ne les
//! reliait, et cinq divergences y vivaient (`S` annoncé mais mort dans la banque, `3` traité mais
//! annoncé nulle part, `k` actif dans la Bibliothèque sans y être dit, `?` jamais annoncé, `L`
//! promis « comme ailleurs » mais mort hors de l'espace Set).

use super::*;
use crate::browse::state::bindings::{bindings, Binding};
use crate::browse::state::context::Context;

/// Les touches à afficher, assemblées depuis la table du contexte où l'on est.
pub(super) fn keys(s: &State, _lib: bool) -> String {
    let ctx = s.context();
    let mut parts = head(s, ctx);
    parts.extend(
        bindings(ctx).iter().filter(|b| !b.bar.is_empty() && shown(s, ctx, b)).map(|b| b.bar.to_string()),
    );
    parts.join("   ")
}

/// Ce qui ne peut pas être figé dans la table : un verbe qui change, la tête de navigation de la
/// Chaîne. Garder ces trois cas en code vaut mieux que de rendre la table paramétrable.
fn head(s: &State, ctx: Context) -> Vec<String> {
    match ctx {
        // le sélecteur : le mot d'Échap dépend de ce qu'on a ajouté ou remplacé (§ 5)
        Context::Picker => {
            let esc = if s.picker.as_ref().is_some_and(|p| p.is_new) {
                "Échap ne rien ajouter"
            } else {
                "Échap revenir à l'ancien"
            };
            vec![esc.to_string()]
        }
        // la Chaîne : la tête dit **où l'on est** dans le synoptique, donc elle suit le curseur
        Context::Chain => vec![fx::chain_head(s)],
        _ => Vec::new(),
    }
}

/// Les quelques segments conditionnels : la case « avec son IR » n'existe que pour un modèle qui
/// en a une.
fn shown(s: &State, ctx: Context, b: &Binding) -> bool {
    match ctx {
        Context::Send if b.label == "Espace" => s.send.as_ref().is_some_and(|x| x.with_ir),
        _ => true,
    }
}

/// **La barre des switchs** (`docs/design/pilotage-au-pied.md` § 4) : dès qu'un switch a été reçu
/// dans la session, la barre dit ce que font les quatre switchs, appui bref et maintien, sur la
/// surface où l'on est. Elle se calcule depuis la liaison du contexte : un switch sans commande
/// montre `—`. `None` : pas de pédalier entendu, ou rien au pied ici — la barre du clavier reste.
pub(super) fn switches(s: &State) -> Option<String> {
    use crate::browse::state::bindings::foot::{command_in, foot_bindings, FootGesture as G};
    let ctx = s.context();
    // une fenêtre restée au clavier garde la barre de ses touches (`window_suffix` y ajoute 4 tenu)
    if !s.pedal.seen || !pedal_surface(ctx) || foot_bindings(ctx).is_empty() {
        return None;
    }
    let segs: Vec<String> = (0..crate::browse::state::pedal::SWITCHES)
        .map(|i| {
            let under = s.game_context();
            let tap = command_in(ctx, under, G::Tap(i)).and_then(|c| foot_text(s, c));
            let held = command_in(ctx, under, G::Hold(i)).and_then(|c| foot_text(s, c));
            let mut seg = format!("{} {}", windows::foot_label(G::Tap(i)), tap.as_deref().unwrap_or("—"));
            if let Some(h) = held {
                seg.push_str(&format!(" · tenu : {h}"));
            }
            seg
        })
        .collect();
    Some(segs.join("   "))
}

/// Ce qu'une commande au pied ferait **maintenant**, en quelques mots. `None` : rien.
fn foot_text(s: &State, c: crate::browse::state::bindings::foot::FootCommand) -> Option<String> {
    use crate::browse::state::bindings::foot::FootCommand as C;
    let set = s.set.as_ref();
    match c {
        C::PlaySound(k) => {
            let set = set?;
            let song = s.aim.map(|a| a.song).or(set.at.map(|a| a.0)).unwrap_or(set.cursor);
            let preset = set.slot((song, k)).and_then(|p| s.presets.get(p)).map(|p| p.name.clone())?;
            Some(match s.aim {
                Some(_) => format!("→ {} · {preset}", crate::midi_rules::title(&set.spec, song)),
                None => format!("son {} · {preset}", k + 1),
            })
        }
        C::PresetPrev => Some("◀ preset".into()),
        C::PresetNext => Some("preset ▶".into()),
        C::PresetPagePrev | C::LinePagePrev => Some("page ◀".into()),
        C::PresetPageNext | C::LinePageNext => Some("page ▶".into()),
        C::LinePrev => Some("▲ ligne".into()),
        C::LineNext => Some("▼ ligne".into()),
        C::AimPrev => set.map(|_| "◀ morceau".into()),
        C::AimNext => set.map(|_| "morceau ▶".into()),
        C::TapTempo if s.aim.is_some() => Some("✕ annuler".into()),
        C::TapTempo => Some("♩ tap tempo".into()),
        C::Tuner => Some("accordeur".into()),
        C::RestoreSound => Some("rendre le son".into()),
        C::Click => Some(if s.metronome { "clic : éteindre" } else { "clic : allumer" }.into()),
        C::OpenTools => Some("outils".into()),
        C::ToolEntry(i) => {
            let page = s.tools.as_ref()?.page;
            s.tool_pages().get(page)?.get(i).map(|e| e.label().to_string())
        }
        C::ToolsPrev => (s.tools.as_ref()?.page > 0).then(|| "page ◀".into()),
        C::ToolsNext => (s.tools.as_ref()?.page + 1 < s.tool_pages().len()).then(|| "page ▶".into()),
        C::ToolsCycle => {
            Some(if s.tool_pages().len() > 1 { "page suivante" } else { "retour au jeu" }.into())
        }
        C::ExitTools => Some("✕ sortir".into()),
        C::ListPrev => Some("▲ ligne".into()),
        C::ListNext => Some("▼ ligne".into()),
        C::ListChoose => Some("choisir".into()),
        C::ListBack => Some("outils".into()),
        C::ReturnToGame => Some("retour au jeu".into()),
        C::SavePreset => Some("enregistrer".into()),
        C::RevertPreset => Some("revenir à l'enregistré".into()),
        C::Answer(c) => Some(
            match c {
                crate::question::Choice::Prev => "▲ réponse",
                crate::question::Choice::Next => "▼ réponse",
                crate::question::Choice::Validate => "valider",
                crate::question::Choice::Safe => "la réponse sûre",
            }
            .into(),
        ),
    }
}

/// Dans une fenêtre restée au clavier, un pédalier entendu : la barre des touches gagne le seul
/// geste qui y vaut, 4 tenu (`pilotage-au-pied.md` § 10).
pub(super) fn window_suffix(s: &State) -> &'static str {
    if s.pedal.seen && !pedal_surface(s.context()) {
        "   4 tenu : retour au jeu"
    } else {
        ""
    }
}

/// Les surfaces qui se pilotent au pied, dont la barre montre les switchs : le jeu, la couche
/// d'outils, l'accordeur. Les fenêtres restées au clavier gardent la barre de leurs touches.
fn pedal_surface(ctx: Context) -> bool {
    crate::browse::state::tools::is_game(ctx)
        || matches!(
            ctx,
            Context::Tools
                | Context::ToolsList
                | Context::ToolsTempo
                | Context::ToolsPreset
                | Context::Tuner
                | Context::StageQuit
                | Context::ConfirmQuit
                | Context::ConfirmQuitEmpty
                | Context::SetEditRemove
                | Context::ConfirmSwitch
                | Context::AskRevert
        )
}
