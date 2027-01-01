//! **Ce qui s'écrit dans la bibliothèque** : la correction d'un modèle
//! (`library/overrides.toml`), un preset (`library/presets/`), un mélange d'IR (`library/cabs/`).
//!
//! Trois écritures, et chacune a la même forme : écrire, le **dire** à l'écran, puis remettre
//! l'index et la banque d'accord avec le disque. Une écriture qui échoue laisse l'état tel quel et
//! le message l'explique — on ne quitte jamais sur un enregistrement raté.

use std::collections::HashMap;
use std::path::PathBuf;

use anyhow::Result;

use super::{Ctx, Flow};
use crate::browse::state::chain::says::Says;
use crate::browse::state::{BlendPart, ModelMeta, State};
use crate::notice::Tone;
use library::overrides::{ModelOverride, Overrides};
use library::{content_hash, Kind, Library};

/// **`a` dans l'éditeur `e`** : les corrections de modèles, puis l'index et les profils relus.
pub(super) fn save_meta(ctx: &mut Ctx, edits: &[(usize, ModelMeta)]) -> Result<Flow> {
    if let Err(e) = write_meta(ctx.library, ctx.st, edits) {
        ctx.st.message.legacy(format!("enregistrement impossible : {e:#}"));
        return Ok(Flow::Go);
    }
    let lib = Library::scan(ctx.library);
    let by_rel: HashMap<String, usize> =
        ctx.st.irs.iter().enumerate().map(|(i, x)| (x.rel.clone(), i)).collect();
    for (i, _) in edits {
        if let Some(e) = lib.by_path(&ctx.st.models[*i].path) {
            let profile = ctx.st.models[*i].profile.take();
            ctx.st.models[*i] = crate::browse::model_item(&lib, e, ctx.conf.default_ir.as_deref(), &by_rel);
            ctx.st.models[*i].profile = profile;
        }
    }
    // l'entrée ou l'IR ont pu changer : profils remesurés (le reste vient du cache)
    let mp = library::model_profile::ModelProfiles::load(&lib, ctx.conf, ctx.signal, ctx.profiles, |_| {});
    for m in ctx.st.models.iter_mut() {
        m.profile = mp.by_rel.get(&m.rel).cloned();
    }
    // la chaîne relit la correction enregistrée
    *ctx.last_req = None;
    if ctx.st.model.is_some_and(|m| edits.iter().any(|(i, _)| *i == m)) {
        *ctx.first = crate::browse::state::Action::Play { model: ctx.st.model, ir: ctx.st.ir };
    }
    Ok(Flow::Go)
}

/// **`S`** : le preset, puis la banque qui le contient, et ce qui attendait l'écriture — quitter
/// (`q` › `S`) ou basculer vers une autre chaîne.
pub(super) fn save_preset(ctx: &mut Ctx, name: &str) -> Result<Flow> {
    let lib = Library::scan(ctx.library);
    let file = lib.preset_path(name);
    match library::save::preset(&ctx.st.to_preset(name), &file) {
        Ok(()) => {
            log::info!("preset « {name} » enregistré : {}", file.display());
            ctx.st.mark_preset_saved(name.to_string(), file);
            // le nom du preset s'allume en vert et perd son `●`
            ctx.st.preset_said(Tone::Done, &Says::PresetSaved);
            // la banque contient le nouveau preset : à précharger de nouveau
            let presets = scan_presets(ctx.library);
            ctx.st.adopt_presets(presets);
            ctx.rebuild_bank();
            // `S` depuis la fenêtre de `q` : on quitte maintenant que c'est écrit
            if std::mem::take(&mut ctx.st.quit_after_save) {
                return Ok(Flow::Quit);
            }
            // une bascule attendait l'enregistrement (preset ou chaîne vierge)
            if let Some(what) = ctx.st.pending_switch.take() {
                *ctx.first = ctx.st.apply_pending(what);
            }
        }
        Err(e) => {
            log::error!("preset « {name} » non enregistré dans {} : {e:#}", file.display());
            ctx.st.preset_said(Tone::Error, &Says::PresetNotSaved);
            ctx.st.quit_after_save = false;
            ctx.st.pending_switch = None;
        }
    }
    Ok(Flow::Go)
}

/// **« Quitter ? » › « Enregistrer tout » (`S`)** : chaque preset qui a un brouillon, le courant
/// compris, puis le set s'il a changé, puis on quitte. Une écriture qui échoue arrête tout et le
/// dit : on ne quitte jamais sur un enregistrement raté. Une chaîne **sans nom** ne s'écrit pas
/// sans un nom : la saisie s'ouvre, et l'on quitte une fois qu'elle est écrite.
pub(super) fn save_all_then_quit(ctx: &mut Ctx) -> Result<Flow> {
    for (path, spec) in ctx.st.draft_specs() {
        if let Err(e) = library::save::preset(&spec, &path) {
            log::error!("preset « {} » non enregistré dans {} : {e:#}", spec.name, path.display());
            // la ligne nomme le preset : ce n'est pas forcément celui qu'on joue
            ctx.st.draft_not_saved(&path, &spec.name);
            return Ok(Flow::Go);
        }
    }
    ctx.st.drafts_saved();
    let stem = ctx.st.set.as_ref().filter(|s| s.unsaved()).map(|s| s.stem.clone());
    if let Some(stem) = stem {
        super::set::save(ctx, &stem)?;
        if ctx.st.set.as_ref().is_some_and(|s| s.unsaved()) {
            return Ok(Flow::Go); // le message de `set::save` dit pourquoi
        }
    }
    if ctx.st.unnamed_chain_unsaved() {
        let presets = scan_presets(ctx.library);
        ctx.st.adopt_presets(presets);
        ctx.st.quit_after_save = true;
        ctx.st.name_chain_then_quit();
        return Ok(Flow::Go);
    }
    Ok(Flow::Quit)
}

/// **`s` dans l'onglet Mélange** : le `.cab.toml`, et l'identifiant que la ligne de commande
/// finale pourra citer — tant que c'est encore ce mélange qu'on écoute.
pub(super) fn save_blend(ctx: &mut Ctx, name: &str) -> Result<Flow> {
    let file = ctx.library.join("cabs").join(format!("{}.cab.toml", name.replace(['/', '\\'], "-")));
    library::save::blend(&blend_spec(name, ctx.st, false), &file)?;
    let lib = Library::scan(ctx.library);
    let id = lib.by_path(&file).map(|e| e.id.clone()).unwrap_or_default();
    let rel = lib.relative(&file);
    ctx.st.message.legacy(format!("mélange sauvé : {id} {name} ({})", file.display()));
    ctx.st.set_blend_file(rel, id.clone());
    *ctx.saved = Some((id, ctx.st.blend.clone(), ctx.st.align));
    ctx.st.mark_blend_saved();
    Ok(Flow::Go)
}

/// Les métadonnées éditées (les **différences** avec le fichier) dans `library/overrides.toml`.
fn write_meta(library: &std::path::Path, st: &State, edits: &[(usize, ModelMeta)]) -> Result<()> {
    let mut ov = Overrides::load(library)?;
    for (i, draft) in edits {
        let item = &st.models[*i];
        let file = item.meta.as_ref().map(|b| b.1.clone()).unwrap_or_default();
        let diff = |a: &String, b: &String| (a != b).then(|| a.clone());
        let o = ModelOverride {
            file: Some(item.rel.clone()),
            gear_type: diff(&draft.gear_type, &file.gear_type),
            gear_make: diff(&draft.make, &file.make),
            name: diff(&draft.name, &file.name),
            input_db: (draft.input_db != 0.0).then_some(draft.input_db),
            ir: draft.ir.map(|x| st.irs[x].rel.clone()),
            note: Some("namfoop browse".into()),
            ..Default::default()
        };
        ov.set(&content_hash(&item.path)?, o);
    }
    Ok(ov.save(library)?)
}

/// Le mélange tel qu'on l'enregistre — chemins **relatifs** à la bibliothèque — ou tel qu'on
/// l'**écoute** (`absolute`), dans le fichier temporaire que la chaîne cite.
pub(super) fn blend_spec(name: &str, s: &State, absolute: bool) -> dsp::blend::BlendSpec {
    dsp::blend::BlendSpec {
        name: name.to_string(),
        align: s.align,
        max_ms: None,
        parts: s
            .blend
            .iter()
            .map(|p: &BlendPart| dsp::blend::BlendPart {
                file: if absolute { s.irs[p.ir].path.clone() } else { PathBuf::from(&s.irs[p.ir].rel) },
                gain_db: p.gain_db,
                invert: p.invert,
            })
            .collect(),
        base: PathBuf::new(),
    }
}

/// La banque : les presets de `library/presets/`, chargés pour que la bascule ne lise plus de
/// fichier. Un preset illisible n'y est pas : il est nommé au journal, et à l'écran à l'ouverture.
pub(in crate::browse) fn scan_presets(
    library: &std::path::Path,
) -> Vec<(String, String, PathBuf, dsp::preset::PresetSpec)> {
    let lib = Library::scan(library);
    let mut out = Vec::new();
    for e in lib.of_kind(Kind::Preset) {
        match lib.preset(&e.path) {
            Ok(spec) => out.push((e.id.clone(), e.stem.clone(), e.path.clone(), spec)),
            Err(err) => library::warn_once(&err.to_string()),
        }
    }
    out
}
