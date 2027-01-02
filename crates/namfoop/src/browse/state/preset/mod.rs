//! Les **presets** dans `browse` : `S` enregistre la chaîne, `P` ouvre la **banque** (la
//! chercher, la réouvrir), `n` repart d'une **chaîne vierge**, `t` déplie le TOML, et
//! l'en-tête dit si quelque chose n'est pas enregistré.
//!
//! La conversion chaîne ⇄ preset est **ici**, pure et testée : la chaîne éditée porte des **index**
//! de la bibliothèque, le fichier porte des **chemins relatifs** et l'identifiant court en filet
//! (`dsp::preset`). L'écriture et la lecture des fichiers, elles, restent dans `browse/mod.rs`.

use std::path::PathBuf;

use dsp::preset::{PresetBlock, PresetBranch, PresetFile, PresetMode, PresetSpec};

use super::chain::{VOLUME_MAX_DB, VOLUME_MIN_DB};

use super::chain::says::Says;
use super::chain::{self, Block, Leaf};
use super::*;
use crate::notice::{Target, Tone};

/// Le preset dont la chaîne vient : son nom et son fichier.
#[derive(Clone, Debug, PartialEq)]
pub struct PresetRef {
    pub name: String,
    pub path: PathBuf,
}

/// Ce qui doit remplacer la chaîne en cours : un preset de la banque, ou une **chaîne vierge**
/// (`n`). Les deux passent par la même fenêtre « la chaîne n'est pas enregistrée ».
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pending {
    Preset(usize),
    New,
}

/// Un preset de la banque, sa chaîne déjà résolue (la bascule ne lit donc aucun fichier).
#[derive(Clone, Debug)]
pub struct PresetItem {
    pub id: String,
    pub name: String,
    pub path: PathBuf,
    /// La chaîne du preset, sons résolus. `None` : un son manque (la raison est dans `broken`).
    pub chain: Option<chain::Chain>,
    pub broken: Option<String>,
}

/// La fenêtre de la banque (`P`).
#[derive(Clone, Debug, Default)]
pub struct Bank {
    pub cursor: usize,
    pub filter: String,
    pub filtering: bool,
}

impl State {
    /// La banque, telle que la bibliothèque la donne (appelé par `browse/mod.rs` au lancement et
    /// après chaque enregistrement) : chaque preset est converti tout de suite, pour que charger
    /// ne coûte plus que la reconstruction de la chaîne.
    pub fn adopt_presets(&mut self, found: Vec<(String, String, PathBuf, PresetSpec)>) {
        self.presets = found
            .into_iter()
            .map(|(id, name, path, spec)| match self.chain_of(&spec) {
                Ok(chain) => PresetItem { id, name, path, chain: Some(chain), broken: None },
                Err(why) => PresetItem { id, name, path, chain: None, broken: Some(why) },
            })
            .collect();
        self.presets.sort_by_key(|p| p.name.to_lowercase());
    }

    /// Les presets visibles dans la banque (filtre par mots, comme les listes).
    pub fn bank_rows(&self) -> Vec<usize> {
        let words: Vec<String> = self
            .bank
            .as_ref()
            .map(|b| b.filter.to_lowercase().split_whitespace().map(String::from).collect())
            .unwrap_or_default();
        (0..self.presets.len())
            .filter(|&i| {
                let hay = format!("{} {}", self.presets[i].id, self.presets[i].name).to_lowercase();
                words.iter().all(|w| hay.contains(w))
            })
            .collect()
    }

    pub fn bank_cursor(&self) -> usize {
        let n = self.bank_rows().len();
        self.bank.as_ref().map_or(0, |b| b.cursor).min(n.saturating_sub(1))
    }

    /// La chaîne en une ligne, pour la banque (`nam·800D › ir·410 › reverb`).
    pub fn preset_line(&self, i: usize) -> String {
        match (&self.presets[i].chain, &self.presets[i].broken) {
            (Some(c), _) => self.chain_line(c),
            (None, Some(why)) => why.clone(),
            _ => String::new(),
        }
    }

    /// La place du preset courant dans la banque (pour `PgDn` / `PgUp` et l'en-tête).
    pub fn preset_index(&self) -> Option<usize> {
        let p = self.preset.as_ref()?;
        self.presets.iter().position(|x| x.path == p.path)
    }

    /// **Preset suivant / précédent** (`PgDn` / `PgUp`) : le geste du pédalier. L'ordre est
    /// celui de la banque, et on **boucle** du dernier au premier. Si la chaîne n'est pas
    /// enregistrée, on demande une fois (`switch_to`).
    pub(super) fn step_preset(&mut self, down: bool) -> Action {
        // ATTENTION : un set actif ne change RIEN ici. Les espaces sont indépendants —
        // choisir un espace, c'est travailler sur ce qu'il représente —, donc la Chaîne parcourt
        // toujours la banque. Le set se joue dans SON espace (`step_set`) et sur scène.
        let n = self.presets.len();
        if n == 0 {
            self.message.say(Tone::Warn, Target::Line, &Says::NoPresets, self.now);
            return Action::None;
        }
        let next = match self.preset_index() {
            Some(i) if down => (i + 1) % n,
            Some(i) => (i + n - 1) % n,
            // jamais chargé : on entre dans la banque par le bout qui va dans le sens
            None if down => 0,
            None => n - 1,
        };
        if n == 1 && self.preset_index() == Some(next) && !self.rescued() {
            // un seul preset : son nom s'allume, rien ne change ; en secours, on le retente
            self.message.flash(Tone::Bump, self.here(Target::Preset), self.now);
            return Action::None;
        }
        self.switch_to(next)
    }

    /// **Une page de presets** en arrière ou en avant (Début / Fin, 1 tenu / 2 tenu dans la
    /// Chaîne) : on entend l'arrivée, rien en route. La banque boucle par les bouts.
    pub(super) fn page_preset(&mut self, down: bool) -> Action {
        let n = self.presets.len();
        if n == 0 {
            self.message.say(Tone::Warn, Target::Line, &Says::NoPresets, self.now);
            return Action::None;
        }
        let next = super::lists::page_target(self.preset_index(), n, down);
        if self.preset_index() == Some(next) && !self.rescued() {
            self.message.flash(Tone::Bump, self.here(Target::Preset), self.now);
            return Action::None;
        }
        self.switch_to(next)
    }

    /// Ce que l'en-tête de la Bibliothèque affiche à droite : le preset courant et s'il est à jour.
    pub fn preset_label(&self) -> (String, bool) {
        let saved = self.unsaved().is_empty();
        // le volume du preset, quand il n'est pas au neutre : c'est un réglage qu'on ne voit nulle
        // part ailleurs dans la Bibliothèque
        let volume = match self.fx.chain.volume_db {
            0.0 => String::new(),
            v => format!(" · volume {}", crate::num::db_signed(v, 0)),
        };
        match &self.preset {
            // la place dans la banque : le repère du pédalier
            Some(p) => {
                let place = match (self.preset_index(), self.presets.len()) {
                    (Some(i), n) if n > 1 => format!(" {}/{n}", i + 1),
                    _ => String::new(),
                };
                (format!("preset{place} : {}{volume}", p.name), saved)
            }
            None if saved && volume.is_empty() => (String::new(), true),
            None if saved => (format!("chaîne{volume}"), true),
            None => (format!("chaîne non enregistrée{volume}"), false),
        }
    }

    /// **Ce que l'en-tête de la Chaîne dit du preset** (`regles-interface.md` § 14) : son nom, ou
    /// `Sans nom` ; sa place dans la banque (`2/7`) quand elle en a plusieurs ; et s'il a des réglages
    /// non enregistrés (`●`). Les brouillons des autres presets et le set n'y comptent pas : ils ont
    /// leur signe dans la banque et dans l'espace Set.
    pub fn preset_header(&self) -> (String, Option<String>, bool) {
        match &self.preset {
            Some(p) => {
                let place = match (self.preset_index(), self.presets.len()) {
                    (Some(i), n) if n > 1 => Some(format!("{}/{n}", i + 1)),
                    _ => None,
                };
                (p.name.clone(), place, self.has_draft_current())
            }
            None => ("Sans nom".into(), None, self.unnamed_chain_unsaved()),
        }
    }

    /// Le nom proposé par `S` : celui du preset courant, sinon ce que la chaîne contient.
    pub fn default_preset_name(&self) -> String {
        if let Some(p) = &self.preset {
            return p.name.clone();
        }
        let first = self.fx.chain.leaves().find_map(|l| match l {
            Leaf::Nam { model: Some(m), .. } => Some(self.models[*m].label.clone()),
            _ => None,
        });
        let n = self.fx.chain.count();
        let blocs = if n > 1 { "blocs" } else { "bloc" };
        match first {
            Some(m) => format!("{m} + {n} {blocs}"),
            None => format!("chaîne de {n} {blocs}"),
        }
    }

    /// `,` / `.` : le **volume du preset**, appliqué après l'alignement de niveau sur le DI — donc
    /// le seul gain du preset que cet alignement n'annule pas. Il s'enregistre avec la
    /// chaîne, et sert à équilibrer les presets entre eux ; le master de la config, lui, reste le
    /// volume de la scène.
    pub(super) fn adjust_volume(&mut self, step: f32) -> Action {
        let now = self.fx.chain.volume_db;
        let next = (now + step).clamp(VOLUME_MIN_DB, VOLUME_MAX_DB);
        // la valeur, dans le coin du synoptique, s'allume ; en butée, sans changer
        let tone = if next == now { Tone::Bump } else { Tone::Info };
        self.message.flash(tone, Target::Volume, self.now);
        if next == now {
            return Action::None;
        }
        self.fx.chain.volume_db = next;
        // aucune chaîne à redemander : le volume est **vivant**, la boucle d'affichage pose la
        // valeur dans la case et la chaîne qui joue la lit au bloc suivant
        Action::None
    }

    /// La chaîne éditée, en preset : chemins relatifs et identifiants de la bibliothèque.
    pub fn to_preset(&self, name: &str) -> PresetSpec {
        self.spec_of(&self.fx.chain, name)
    }

    /// Une chaîne, en preset (celle d'un brouillon, pour « Enregistrer tout »).
    pub fn spec_of(&self, c: &chain::Chain, name: &str) -> PresetSpec {
        PresetSpec {
            name: name.to_string(),
            volume_db: c.volume_db,
            tempo_bpm: c.tempo_bpm,
            blocks: c.blocks.iter().filter_map(|b| self.preset_block(b)).collect(),
            base: PathBuf::new(),
        }
    }

    /// Un bloc en bloc de preset ; `None` pour un bloc encore vide (`nam·(à choisir)`).
    fn preset_block(&self, b: &Block) -> Option<PresetBlock> {
        match b {
            Block::Leaf(l) => self.preset_leaf(l),
            Block::Split(s) => Some(PresetBlock::Split {
                mode: match s.mode {
                    chain::Mode::Copy => PresetMode::Copy,
                    chain::Mode::Bands => PresetMode::Bands,
                },
                freqs: s.freqs.clone(),
                branches: s
                    .branches
                    .iter()
                    .map(|br| PresetBranch {
                        name: br.name.clone(),
                        gain_db: br.gain_db,
                        invert: br.invert,
                        mute: br.mute,
                        // le solo ne s'enregistre jamais (ADR 0006)
                        blocks: br.blocks.iter().filter_map(|l| self.preset_leaf(l)).collect(),
                    })
                    .collect(),
            }),
        }
    }

    fn preset_leaf(&self, l: &Leaf) -> Option<PresetBlock> {
        let file = |it: &Item| PresetFile::new(it.rel.clone(), Some(it.id.clone()));
        match l {
            Leaf::Fx(slot) => Some(PresetBlock::Fx { on: slot.on, fx: slot.spec.clone() }),
            Leaf::Nam { model, on } => {
                model.map(|m| PresetBlock::Nam { on: *on, model: file(&self.models[m]) })
            }
            Leaf::Ir { ir, on } => match ir {
                IrChoice::Item(i) => Some(PresetBlock::Ir { on: *on, ir: file(&self.irs[*i]) }),
                // le mélange en cours : son fichier, une fois enregistré (`s` dans l'onglet Mélange)
                IrChoice::Blend => self.blend_file.as_ref().map(|(rel, id)| PresetBlock::Ir {
                    on: *on,
                    ir: PresetFile::new(rel.clone(), Some(id.clone())),
                }),
                IrChoice::None => None,
            },
        }
    }

    /// Un preset en chaîne éditable : les chemins relatifs redeviennent des index de la
    /// bibliothèque. `Err` nomme le premier son introuvable (le preset reste listé, grisé).
    fn chain_of(&self, spec: &PresetSpec) -> Result<chain::Chain, String> {
        let mut blocks = Vec::new();
        for b in &spec.blocks {
            blocks.push(match b {
                PresetBlock::Split { mode, freqs, branches } => {
                    let mut out = Vec::new();
                    for br in branches {
                        let mut leaves = Vec::new();
                        for l in &br.blocks {
                            leaves.push(self.leaf_of(l)?);
                        }
                        out.push(chain::Branch {
                            name: br.name.clone(),
                            gain_db: br.gain_db,
                            invert: br.invert,
                            mute: br.mute,
                            solo: false,
                            blocks: leaves,
                        });
                    }
                    Block::Split(chain::Split {
                        mode: match mode {
                            PresetMode::Copy => chain::Mode::Copy,
                            PresetMode::Bands => chain::Mode::Bands,
                        },
                        freqs: freqs.clone(),
                        branches: out,
                    })
                }
                l => Block::Leaf(self.leaf_of(l)?),
            });
        }
        Ok(chain::Chain {
            blocks,
            volume_db: spec.volume_db.clamp(VOLUME_MIN_DB, VOLUME_MAX_DB),
            tempo_bpm: dsp::tempo::clamp_bpm(spec.tempo_bpm),
        })
    }

    fn leaf_of(&self, b: &PresetBlock) -> Result<Leaf, String> {
        // le chemin relatif d'abord, l'identifiant court en filet (le fichier a pu bouger)
        let find = |list: &[Item], f: &PresetFile, what: &str| -> Result<usize, String> {
            let rel = f.file.to_string_lossy().replace('\\', "/");
            list.iter()
                .position(|it| it.rel == rel)
                .or_else(|| f.id.as_deref().and_then(|id| list.iter().position(|it| it.id == id)))
                .ok_or_else(|| format!("{what} introuvable : {rel}"))
        };
        match b {
            PresetBlock::Fx { on, fx } => Ok(Leaf::Fx(super::fx::FxSlot { spec: fx.clone(), on: *on })),
            PresetBlock::Nam { on, model } => {
                Ok(Leaf::Nam { model: Some(find(&self.models, model, "modèle")?), on: *on })
            }
            PresetBlock::Ir { on, ir } => {
                Ok(Leaf::Ir { ir: IrChoice::Item(find(&self.irs, ir, "IR")?), on: *on })
            }
            PresetBlock::Split { .. } => Err("un parallèle dans une branche : refusé".into()),
        }
    }

    /// Le TOML du preset tel qu'il serait écrit (`t` le déplie).
    pub fn preset_toml(&self) -> Result<String, String> {
        let name = self.preset.as_ref().map(|p| p.name.clone()).unwrap_or_else(|| self.default_preset_name());
        toml::to_string_pretty(&self.to_preset(&name)).map_err(|e| e.to_string())
    }

    /// Le mélange en cours vient d'être écrit : un preset peut maintenant le citer par son fichier.
    pub fn set_blend_file(&mut self, rel: String, id: String) {
        self.blend_file = Some((rel, id));
    }

    /// **La cible d'un message du preset, là où l'on est** : le nom du preset et la ligne de la
    /// chaîne vide ne sont dessinés que dans la Chaîne. Ailleurs, c'est le nom de l'espace dans
    /// l'en-tête qui s'allume ; sur scène, le bandeau `SCÈNE`.
    pub(super) fn here(&self, target: Target) -> Target {
        match (self.locked, self.space) {
            (true, _) => Target::Mode,
            (false, super::space::Space::Chain) => target,
            (false, space) => space.target(),
        }
    }

    /// Ce que l'écran dit d'un enregistrement de preset : son nom dans l'en-tête s'allume, et la
    /// ligne dit ce qui s'est passé.
    pub fn preset_said(&mut self, tone: Tone, says: &Says) {
        self.message.say(tone, self.here(Target::Preset), says, self.now);
    }

    /// Les fichiers qui ne se sont pas lus au lancement : l'écran s'ouvre quand même, et les nomme.
    pub fn opened_with(&mut self, unreadable: Vec<String>) {
        if !unreadable.is_empty() {
            let says = Says::Unreadable { names: unreadable };
            self.message.say(Tone::Error, Target::Screen, &says, self.now);
        }
    }

    /// Un brouillon que « Enregistrer tout » n'a pas pu écrire : la ligne le nomme, et l'éclat
    /// se pose sur le nom du preset s'il est celui qu'on joue, sur le tour de l'écran sinon.
    pub fn draft_not_saved(&mut self, path: &std::path::Path, name: &str) {
        let current = self.preset.as_ref().is_some_and(|p| p.path == path);
        let target = if current { self.here(Target::Preset) } else { Target::Screen };
        self.message.say(Tone::Error, target, &Says::DraftNotSaved { name: name.to_string() }, self.now);
    }

    /// Le preset vient d'être écrit : il devient la référence du « non enregistré ».
    pub fn mark_preset_saved(&mut self, name: String, path: PathBuf) {
        self.drafts.remove(&path);
        self.preset = Some(PresetRef { name, path });
        self.naming_preset = false;
        self.mark_start();
    }

    /// Installe la chaîne d'un preset chargé : elle devient la chaîne éditée **et** la référence.
    pub fn load_preset(&mut self, i: usize) -> Action {
        let Some(item) = self.presets.get(i) else { return Action::None };
        let Some(chain) = item.chain.clone() else {
            log::warn!(
                "preset {} illisible : {}",
                item.path.display(),
                item.broken.as_deref().unwrap_or("raison inconnue")
            );
            // sa ligne dans la banque quand elle est ouverte ; sinon rien ne le désigne à l'écran
            let target = if self.bank.is_some() { Target::Row(i) } else { Target::Screen };
            let says = Says::PresetUnreadable { name: item.name.clone() };
            self.message.say(Tone::Error, target, &says, self.now);
            return Action::None;
        };
        let path = item.path.clone();
        let name = item.name.clone();
        // le preset qu'on quitte garde ses réglages (§ 9), et celui qu'on retrouve les siens
        self.stash_draft();
        let saved = chain;
        let chain = self.drafts.remove(&path).unwrap_or_else(|| saved.clone());
        // le preset donne son tempo à l'arbitre : il annule un tap, mais pas une horloge
        // verrouillée, qui est plus forte (ADR 0008)
        self.tempo.preset(chain.tempo_bpm);
        self.fx.chain = chain;
        self.fx.cursor = if self.fx.chain.is_empty() { chain::Cursor::Empty } else { chain::Cursor::Top(0) };
        self.fx.focus = super::fx::FxFocus::Chain;
        self.picker = None;
        self.bank = None;
        self.preset = Some(PresetRef { name: name.clone(), path });
        self.mark_start();
        // la référence du « non enregistré » est le preset **tel qu'enregistré** : un brouillon
        // retrouvé reste un brouillon (●)
        self.start_fx = saved;
        // charger un preset mène à la Chaîne — sauf **depuis la vue scène**, où jouer un son du
        // set ne doit pas quitter l'écran de concert (§ 6)
        if self.space != super::space::Space::Set {
            self.space = super::space::Space::Chain;
        }
        // le nom du preset change dans l'en-tête et s'allume ; `●` y dit un brouillon retrouvé.
        // Dans l'espace Set et sur scène, c'est le son du set qui s'allume (`play_set`).
        if self.space == super::space::Space::Chain && !self.locked {
            self.message.flash(Tone::Info, Target::Preset, self.now);
        }
        self.play()
    }

    /// Range la chaîne de travail du preset courant dans les brouillons s'il diffère de ce qui est
    /// enregistré, l'en retire sinon : ramener un réglage à sa valeur efface le brouillon (§ 9).
    fn stash_draft(&mut self) {
        if self.locked {
            return; // sur scène, rien ne s'édite : jamais de brouillon
        }
        let Some(p) = self.preset.as_ref() else { return };
        if self.fx.chain != self.start_fx {
            self.drafts.insert(p.path.clone(), self.fx.chain.clone());
        } else {
            self.drafts.remove(&p.path);
        }
    }

    /// Le preset courant a-t-il des réglages non enregistrés ?
    pub fn has_draft_current(&self) -> bool {
        self.preset.is_some() && self.fx.chain != self.start_fx
    }

    /// Le preset `i` de la banque a-t-il un brouillon (●) ? Le courant se compare, les autres se
    /// cherchent dans les brouillons.
    pub fn has_draft(&self, i: usize) -> bool {
        let Some(item) = self.presets.get(i) else { return false };
        if self.preset.as_ref().is_some_and(|p| p.path == item.path) {
            return self.has_draft_current();
        }
        self.drafts.contains_key(&item.path)
    }

    /// Les presets qui ont un brouillon, par nom, le courant compris : ce que « Quitter ? » liste
    /// et ce qu'« Enregistrer tout » écrit.
    pub fn drafted(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        if let (true, Some(p)) = (self.has_draft_current(), self.preset.as_ref()) {
            v.push(p.name.clone());
        }
        v.extend(
            self.drafts
                .keys()
                .filter_map(|path| self.presets.iter().find(|p| &p.path == path))
                .map(|p| p.name.clone()),
        );
        v
    }

    /// Ce qu'« Enregistrer tout » écrit : chaque preset qui a un brouillon, le courant compris,
    /// avec son fichier.
    pub fn draft_specs(&self) -> Vec<(PathBuf, PresetSpec)> {
        let name_of = |path: &PathBuf| self.presets.iter().find(|p| &p.path == path).map(|p| p.name.clone());
        let mut out: Vec<(PathBuf, PresetSpec)> = self
            .drafts
            .iter()
            .filter_map(|(path, c)| Some((path.clone(), self.spec_of(c, &name_of(path)?))))
            .collect();
        if let (true, Some(p)) = (self.has_draft_current(), self.preset.as_ref()) {
            out.push((p.path.clone(), self.to_preset(&p.name)));
        }
        out
    }

    /// Les brouillons viennent d'être écrits : plus rien n'est « non enregistré » parmi les presets.
    pub fn drafts_saved(&mut self) {
        self.drafts.clear();
        if self.preset.is_some() {
            self.start_fx = self.fx.chain.clone();
        }
    }

    /// Une chaîne **sans nom** a changé : rien ne la garde si on la quitte.
    pub fn unnamed_chain_unsaved(&self) -> bool {
        self.preset.is_none() && !self.fx.chain.is_empty() && self.fx.chain != self.start_fx
    }

    /// La saisie du nom de la chaîne sans nom, avant de quitter.
    pub fn name_chain_then_quit(&mut self) {
        self.save_preset();
    }

    /// **`d` : revenir au preset tel qu'enregistré** — une Question, la sûre gardant les réglages.
    pub(super) fn ask_revert_preset(&mut self) -> Action {
        match self.preset.as_ref() {
            // rien à défaire : le nom du preset, ou `Sans nom`, s'allume
            None => self.message.flash(Tone::Bump, self.here(Target::Preset), self.now),
            Some(_) if !self.has_draft_current() => {
                self.message.flash(Tone::Bump, self.here(Target::Preset), self.now)
            }
            Some(_) => {
                self.ask_revert = true;
                self.message.clear();
            }
        }
        Action::None
    }

    /// La réponse à « Revenir à … ? » : `back` revient au preset enregistré, sinon on garde.
    pub(super) fn answer_revert(&mut self, back: bool) -> Action {
        self.ask_revert = false;
        let Some(i) = self.preset_index() else { return Action::None };
        // garder ses réglages : la question se ferme, rien d'autre
        if !back {
            return Action::None;
        }
        let Some(saved) = self.presets[i].chain.clone() else { return Action::None };
        self.tempo.preset(saved.tempo_bpm);
        self.fx.chain = saved.clone();
        self.start_fx = saved;
        self.fx.cursor = if self.fx.chain.is_empty() { chain::Cursor::Empty } else { chain::Cursor::Top(0) };
        self.fx.focus = super::fx::FxFocus::Chain;
        self.drafts.remove(&self.presets[i].path.clone());
        self.message.flash(Tone::Info, self.here(Target::Preset), self.now);
        self.play()
    }

    /// `S` : enregistrer. Avec un nom déjà connu, on écrit ; sinon on le demande.
    pub(super) fn save_preset(&mut self) -> Action {
        if self.fx.chain.is_empty() {
            self.message.flash(Tone::Bump, self.here(Target::Empty), self.now);
            return Action::None;
        }
        // un mélange en cours doit d'abord être enregistré pour qu'un preset puisse le citer
        let blend = self.fx.chain.find(|l| matches!(l, Leaf::Ir { ir: IrChoice::Blend, .. }));
        if let (Some(at), None) = (blend, self.blend_file.as_ref()) {
            self.message.say(Tone::Warn, at.target(), &Says::BlendNotSaved, self.now);
            return Action::None;
        }
        self.naming_preset = true;
        self.naming = Some(self.default_preset_name());
        Action::None
    }

    /// Touches de la fenêtre de la banque (`P`). `None` : elle est fermée.
    pub(super) fn bank_key(&mut self, key: Key) -> Option<Action> {
        self.bank.as_ref()?;
        let rows = self.bank_rows();
        let cur = self.bank_cursor();
        if self.bank.as_ref().is_some_and(|b| b.filtering) {
            let b = self.bank.as_mut().expect("ouverte");
            match key {
                Key::Enter => b.filtering = false,
                Key::Esc => {
                    b.filtering = false;
                    b.filter.clear();
                    b.cursor = 0;
                }
                Key::Backspace => {
                    b.filter.pop();
                    b.cursor = 0;
                }
                Key::Char(c) => {
                    b.filter.push(c);
                    b.cursor = 0;
                }
                Key::Up | Key::Down => {
                    b.filtering = false;
                    return self.bank_key(key);
                }
                _ => {}
            }
            return Some(Action::None);
        }
        match key {
            Key::Down | Key::PageDown => {
                let b = self.bank.as_mut().expect("ouverte");
                b.cursor = (cur + 1).min(rows.len().saturating_sub(1));
            }
            Key::Up | Key::PageUp => self.bank.as_mut().expect("ouverte").cursor = cur.saturating_sub(1),
            Key::Char('/') => self.bank.as_mut().expect("ouverte").filtering = true,
            Key::Enter => {
                let Some(&i) = rows.get(cur) else {
                    // rien à charger : la ligne de la banque vide, ou le filtre qui a tout caché
                    let target = if self.presets.is_empty() { Target::Empty } else { Target::Filter };
                    self.message.flash(Tone::Bump, target, self.now);
                    return Some(Action::None);
                };
                return Some(self.switch_to(i));
            }
            Key::Esc | Key::Char('P') => {
                self.bank = None;
                self.message.clear();
            }
            // `n` : repartir d'une chaîne vierge ; la banque se referme
            Key::Char('n') => return Some(self.new_chain_or_confirm()),
            _ => {}
        }
        Some(Action::None)
    }

    /// Charger un preset, en demandant **une fois** si la chaîne n'est pas enregistrée.
    pub(super) fn switch_to(&mut self, i: usize) -> Action {
        self.replace_chain(Pending::Preset(i))
    }

    /// **`n` : repartir d'une chaîne vierge**, en demandant une fois si la chaîne n'est pas
    /// enregistrée. C'est le seul moyen de bâtir une chaîne neuve sans vider celle d'un preset (et
    /// sans risquer de réenregistrer par-dessus lui).
    pub(super) fn new_chain_or_confirm(&mut self) -> Action {
        if self.fx.chain.is_empty() && self.preset.is_none() {
            self.message.flash(Tone::Bump, self.here(Target::Empty), self.now);
            return Action::None;
        }
        self.replace_chain(Pending::New)
    }

    /// Mettre `what` à la place de la chaîne en cours : tout de suite s'il n'y a rien à perdre,
    /// après la fenêtre « la chaîne n'est pas enregistrée » sinon.
    fn replace_chain(&mut self, what: Pending) -> Action {
        // un preset garde ses réglages dans son brouillon (§ 9) : changer de son ne demande rien.
        // Seule une chaîne **sans nom** serait perdue — c'est elle seule qui fait demander.
        if self.preset.is_some() || self.fx.chain == self.start_fx || self.fx.chain.is_empty() {
            return self.apply_pending(what);
        }
        self.pending_switch = Some(what);
        self.confirm_switch = true;
        self.bank = None;
        self.message.clear();
        Action::None
    }

    /// Installe ce qui attendait : la chaîne du preset, ou une chaîne vierge.
    ///
    /// C'est le **seul** passage de tout changement de son (clavier, banque, set, MIDI) : la basse
    /// coupée y revient (`tuner.rs`, « jamais muet au début d'un titre »).
    pub fn apply_pending(&mut self, what: Pending) -> Action {
        let action = match what {
            Pending::Preset(i) => self.load_preset(i),
            Pending::New => self.new_chain(),
        };
        // en secours, le même son redemandé se retente ; un preset illisible ne demande rien
        if action != Action::None {
            self.sound_chosen();
        }
        // le son rendu a son bandeau : rien à en dire
        self.sound_changed();
        action
    }

    /// La chaîne devient **vide** et plus aucun preset n'est courant (le preset quitté garde son
    /// brouillon) : `S` proposera donc un nom
    /// neuf, et l'en-tête n'affiche plus de preset. La basse passe en son direct le temps qu'on
    /// ajoute le premier bloc.
    fn new_chain(&mut self) -> Action {
        self.stash_draft();
        self.fx.chain = chain::Chain::default();
        self.tempo.preset(self.fx.chain.tempo_bpm);
        self.fx.cursor = chain::Cursor::Empty;
        self.fx.focus = super::fx::FxFocus::Chain;
        self.fx.catalog = None;
        self.picker = None;
        self.bank = None;
        self.preset = None;
        self.mark_start();
        self.space = super::space::Space::Chain;
        // l'écran vide le dit, avec la touche qui le remplit
        self.play()
    }

    /// Touche reçue pendant la fenêtre « la chaîne n'est pas enregistrée » d'une bascule.
    pub(super) fn confirm_switch_key(&mut self, key: Key) -> Action {
        match key {
            // enregistrer d'abord : la bascule attend l'écriture (`mod.rs` la reprend)
            Key::Char('S') => {
                self.confirm_switch = false;
                self.save_preset()
            }
            Key::Enter => {
                self.confirm_switch = false;
                match self.pending_switch.take() {
                    Some(what) => self.apply_pending(what),
                    None => Action::None,
                }
            }
            // garder la chaîne : la question se ferme, rien d'autre
            _ => {
                self.confirm_switch = false;
                self.pending_switch = None;
                Action::None
            }
        }
    }
}

#[cfg(test)]
mod tests;
