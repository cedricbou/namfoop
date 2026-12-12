//! La **barre du bas** : les touches de l'écran où l'on est, dans l'ordre où l'on en a besoin.
//!
//! Son texte **n'est pas écrit ici** : il vient du champ `bar` de la table (`state/bindings/`),
//! seule déclaration des touches. Ce fichier ne garde que ce qui est vraiment **dynamique** — un
//! verbe qui change, une case qui n'apparaît que parfois, la tête de navigation de la Chaîne qui
//! dépend de l'endroit du curseur. Une barre écrite à côté de la table diverge de `on_key` : une
//! touche annoncée mais morte, une touche traitée mais annoncée nulle part.
//!
//! Sa **mise en page** n'est pas ici non plus : ce fichier rend des données — les entrées et les
//! sorties d'une barre de touches, ou ce que font les quatre switchs — et `crate::bar` les range,
//! comme pour tout écran.

use super::*;
use crate::bar::{Entry, Switch};
use crate::browse::state::bindings::{bindings, Binding};
use crate::browse::state::context::Context;
use crate::notice::Target;

/// Ce qui sépare deux entrées dans un segment de la table ou dans une tête de barre.
const GAP: &str = "   ";

/// **La barre des touches** du contexte où l'on est, assemblée depuis sa table : les entrées, puis
/// les sorties (l'aide, les autres espaces, quitter), que la barre pose à droite.
///
/// Chaque entrée porte le style que l'état lui donne : grise quand sa table dit qu'elle ne vaut pas
/// ici ([`Binding::off`]), allumée quand un message la vise par sa touche (`Target::Key`).
pub(super) fn keys(s: &State) -> (Vec<Entry>, Vec<Entry>) {
    let ctx = s.context();
    let split =
        |text: &str| text.split(GAP).filter(|e| !e.is_empty()).map(str::to_string).collect::<Vec<_>>();
    let mut entries: Vec<Entry> = head(s, ctx).iter().flat_map(|h| split(h)).map(Entry::new).collect();
    let mut exits = Vec::new();
    for b in bindings(ctx).iter().filter(|b| !b.bar.is_empty() && shown(s, ctx, b)) {
        let rest = if b.off.is_some_and(|off| off(s)) { theme::bar_off() } else { crate::bar::rest() };
        let targets: Vec<Target> = b
            .keys
            .iter()
            .map(|k| Target::Key(k.resolve(s.song_keys, s.prompt_keys, s.play_key, s.tuner_key)))
            .collect();
        let look = crate::notice::ui::style(&s.message, s.now(), &targets, rest);
        let made = split(b.bar).into_iter().map(|text| Entry { text, look, row: b.row });
        if b.is_exit() { &mut exits } else { &mut entries }.extend(made);
    }
    // dans une fenêtre restée au clavier, un pédalier entendu : le seul geste qui y vaut
    entries.extend(window_suffix(s).map(Entry::new));
    (entries, exits)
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
/// rend `None`. `None` pour le tout : pas de pédalier entendu, ou rien au pied ici — la barre du
/// clavier reste.
pub(super) fn switches(s: &State) -> Option<[Switch; crate::browse::state::pedal::SWITCHES]> {
    use crate::browse::state::bindings::foot::{command_in, foot_bindings, FootGesture as G};
    let ctx = s.context();
    // une fenêtre restée au clavier garde la barre de ses touches (`window_suffix` y ajoute 4 tenu)
    if !s.pedal.seen || !pedal_surface(ctx) || foot_bindings(ctx).is_empty() {
        return None;
    }
    let under = s.game_context();
    let text = |g: G| command_in(ctx, under, g).and_then(|c| foot_text(s, c));
    Some(std::array::from_fn(|i| {
        let tap = text(G::Tap(i));
        // un morceau visé : ses sons sous ① ② ③, en ambre (`regles-interface.md` § 8)
        let aimed = s.aim.is_some() && tap.is_some() && i < 3;
        let rest = match (&tap, aimed) {
            (None, _) => Style::new().fg(theme::dim()),
            (_, true) => theme::aimed(),
            _ => Style::new(),
        };
        // la case du switch est la cible d'un switch sans son sur le morceau visé
        let look = crate::notice::ui::style(&s.message, s.now(), &[crate::notice::Target::Switch(i)], rest);
        Switch { tap, hold: text(G::Hold(i)), look: Some(look) }
    }))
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
            // le nom du son suffit : le morceau visé se lit en ambre dans la set list
            Some(preset)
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
        C::TapTempo => Some("♩ tap".into()),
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
fn window_suffix(s: &State) -> Option<&'static str> {
    (s.pedal.seen && !pedal_surface(s.context())).then_some("4 tenu : retour au jeu")
}

/// Les surfaces qui se pilotent au pied, dont la barre montre les switchs : le jeu, la couche
/// d'outils, l'accordeur. Les fenêtres restées au clavier gardent la barre de leurs touches.
fn pedal_surface(ctx: Context) -> bool {
    crate::browse::state::tools::is_game(ctx)
        || ctx.is_question()
        || matches!(
            ctx,
            Context::Tools | Context::ToolsList | Context::ToolsTempo | Context::ToolsPreset | Context::Tuner
        )
}
