//! Configuration persistante de l'instrument : `~/.config/namfoop/config.toml`
//! (ou `$XDG_CONFIG_HOME/namfoop/`). Écrite par `namfoop calibrate`, lue par `run` et `render`.

use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

use crate::error::{Error, Result};
use crate::routing::Routing;

/// Cible de loudness par défaut du mode `normalize` (dB) : convention NAM, égale à
/// `dsp::nam::TARGET_LOUDNESS_DB` (vérifié par un test du binaire).
pub const DEFAULT_TARGET_DB: f64 = -18.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LevelMode {
    /// Volume traité aligné sur le volume de la basse en direct (nécessite `calibrate`)
    Match,
    /// Loudness du modèle ramenée à `target_db` (convention NAM)
    Normalize,
    /// Sortie brute du modèle
    Raw,
}

/// Backend audio enregistré dans [audio] (converti en `audio_io::Kind` par le binaire).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum BackendKind {
    Alsa,
    Sim,
}

/// Lecture à la main plutôt que par `derive` : une config écrite avant le retrait de JACK
/// (ADR 0010) porte `backend = "jack"`, et le message par défaut de serde (« unknown variant »)
/// ne dirait pas quoi mettre à la place.
impl<'de> Deserialize<'de> for BackendKind {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Self, D::Error> {
        match String::deserialize(d)?.as_str() {
            "alsa" => Ok(BackendKind::Alsa),
            "sim" => Ok(BackendKind::Sim),
            "jack" => Err(serde::de::Error::custom(
                "le backend « jack » n'existe plus : mettre backend = \"alsa\" dans [audio] \
                 (ou relancer « namfoop setup »)",
            )),
            other => Err(serde::de::Error::custom(format!("backend « {other} » inconnu : alsa ou sim"))),
        }
    }
}

/// Réglages audio enregistrés par `namfoop setup` (tous optionnels).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AudioConfig {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub backend: Option<BackendKind>,
    /// Profil de carte (`profiles/<id>.toml`) ; absent : reconnu d'après les cartes branchées.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub profile: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device: Option<String>,
    /// Device ALSA de capture s'il diffère de `device`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub capture_device: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub buffer: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub periods: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate: Option<u32>,
    /// Cœur dédié au thread audio (ALSA).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cpu: Option<usize>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    /// Gain d'entrée global (dB) avant le modèle, propre à la basse et au gain de la carte.
    pub trim_db: f32,
    /// Mode de volume de sortie.
    pub level: LevelMode,
    /// Cible pour `level = "normalize"` (dB).
    pub target_db: f64,
    /// Limiteur de sortie (seuil -1 dBFS).
    pub limiter: bool,
    /// Enregistrement DI de calibration (relatif au dossier de config si non absolu).
    pub calibration_wav: PathBuf,
    /// Crête robuste visée à l'entrée des modèles lors de `calibrate` (dBFS).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub calibration_target_dbfs: Option<f32>,
    /// IR préférée (identifiant, chemin ou mots-clés) : conseillée en premier, utilisée par `-i auto`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_ir: Option<String>,
    /// Dossier de la bibliothèque (relatif au dossier de config si non absolu). Absent : `./library`
    /// s'il existe, sinon le dossier de données (`data_dir`).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub library: Option<PathBuf>,
    /// Carte et backend (écrit par `setup`).
    pub audio: AudioConfig,
    /// Affectation des entrées / sorties (écrit par `setup`).
    pub routing: Routing,
    /// Réglages du **métronome** (ADR 0008). Absent : les valeurs par défaut, et rien n'est écrit —
    /// une config d'une version précédente se réécrit à l'octet près. Déclaré **après** `routing` :
    /// en TOML, une table ne peut pas précéder les valeurs qui la suivent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub metronome: Option<Metronome>,
    /// Réglages du **mode Set** (§ 9 de `docs/design/set.md`). Absent : les valeurs par défaut, et
    /// rien n'est écrit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub set: Option<Set>,
    /// Entrée **MIDI** (ADR 0011, ADR 0012) : appareils, canaux, numéros. Absent : tous les
    /// appareils sont écoutés avec les numéros par défaut, et rien n'est écrit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub midi: Option<Midi>,
    /// Réglages de l'**accordeur** (`docs/design/accordeur.md` § 10). Absent : les valeurs par
    /// défaut, et rien n'est écrit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tuner: Option<Tuner>,
}

/// L'**accordeur** : le La de référence et la touche qui coupe la basse pour s'accorder.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Tuner {
    /// Le La de référence (Hz), de 415 à 466. Défaut 440.
    pub a4: f32,
    /// La touche qui coupe la basse et affiche l'accordeur, puis rend le son (défaut `u`). Nom
    /// crossterm, comme les touches de `[set]` : pour coller à un pédalier qui tape des touches.
    pub key: String,
}

impl Default for Tuner {
    fn default() -> Self {
        Self { a4: 440.0, key: "u".into() }
    }
}

/// L'entrée **MIDI** : le port imposé s'il y en a un (écrit par `namfoop setup`), le canal, et
/// les numéros de message, dont les défauts sont ceux de l'[ADR 0011].
///
/// [ADR 0011]: ../../docs/adr/0011-midi-conventions-fractal.md
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Midi {
    /// Le **seul** port à écouter : morceau de nom de port (« MC6 »), adresse du séquenceur
    /// (« 28:0 », qui change d'un branchement à l'autre) ou `sim:<chemin>` pour le port simulé.
    /// Absent : tous les appareils, y compris ceux branchés en cours de route.
    #[serde(rename = "in", skip_serializing_if = "Option::is_none")]
    pub input: Option<String>,
    /// Vrai : aucune écoute MIDI, comme `--no-midi`. Un pédalier qui fait des siennes se coupe
    /// ainsi sans débrancher de câble.
    pub off: bool,
    /// Le **canal** écouté, de 1 à 16 comme sur un pédalier. Absent : **tous** les canaux, ce
    /// qui fait marcher un pédalier sur son canal d'usine sans réglage. Fixé, un Program Change ou
    /// un CC arrivé sur un autre canal est ignoré ; l'horloge, `Start` et `Stop`, qui n'ont pas de
    /// canal, passent toujours. Un canal hors bornes est refusé à la lecture de la config.
    #[serde(skip_serializing_if = "Option::is_none", deserialize_with = "channel_1_to_16")]
    pub channel: Option<u8>,
    /// Le CC qui choisit le **son du morceau joué** (scene chez Fractal). Défaut 34 : le numéro
    /// que le monde Fractal utilise de fait, et que les gabarits des pédaliers tiers répètent.
    pub cc_sound: u8,
    /// Le CC du **tap tempo** (défaut 14, le tap Fractal) : il agit comme la touche `*`.
    pub cc_tap: u8,
    /// Le CC de l'**accordeur** (défaut 15, celui de l'Axe-Fx II) : 64 ou plus coupe la basse et
    /// affiche l'accordeur, moins de 64 rend le son. Ce n'est pas une bascule.
    pub cc_tuner: u8,
    /// Le CC du **morceau précédent** du set (défaut 103) : 64 ou plus joue le morceau d'avant,
    /// sur son premier son, comme `←` ; 0-63 est ignoré, si bien qu'un bouton qui envoie 127 puis
    /// 0 ne change de morceau qu'une fois. La plage 102-119 est libre dans la norme MIDI.
    #[serde(default = "default_prev_song")]
    pub cc_prev_song: u8,
    /// Le CC du **morceau suivant** (défaut 104), comme `→`.
    #[serde(default = "default_next_song")]
    pub cc_next_song: u8,
    /// Le CC de l'**instrument** (défaut 102) : la valeur n désigne l'instrument de numéro n+1
    /// (la forme du CC des sons). Un geste propose, le même geste dans les 5 secondes confirme :
    /// namfoop se relance alors avec cet instrument et sa calibration.
    #[serde(default = "default_instrument")]
    pub cc_instrument: u8,
    /// Les CC des **quatre switchs** d'un pédalier en mode Momentary (défaut 105 à 108,
    /// [ADR 0014]) : 64 ou plus à l'appui, moins de 64 au relâcher. namfoop en tire l'appui bref
    /// et le maintien. Écrit seulement s'il change du défaut : une config d'avant se relit et se
    /// réécrit à l'identique.
    ///
    /// [ADR 0014]: ../../docs/adr/0014-commandes-gestes-liaisons.md
    #[serde(default = "default_switch", skip_serializing_if = "is_default_switch")]
    pub cc_switch: [u8; 4],
    /// Écouter l'**horloge** MIDI (Beat Clock, `Start` / `Stop`) ? Faux : le tempo ne vient plus
    /// que du preset et du tap. Une horloge bruyante en jam est un risque, pas un service
    /// (ADR 0008).
    pub clock: bool,
    /// **Les canaux réglés**, chacun avec ses numéros (ADR 0012) : seuls ces canaux sont écoutés.
    /// Vide : tous les canaux (ou le seul `channel`), avec les numéros ci-dessus.
    #[serde(skip_serializing_if = "Vec::is_empty", deserialize_with = "distinct_channels")]
    pub channels: Vec<MidiChannel>,
    /// Un morceau du nom de l'appareil dont l'**horloge et le transport** comptent (ADR 0012).
    /// Absent : le premier qui bat, tant qu'il bat.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clock_from: Option<String>,
    /// Les appareils **décochés**, par un morceau de leur nom : namfoop les ignore en entier.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub ignore: Vec<String>,
    /// Les gestes **coupés** pour tous les canaux (ceux d'un canal réglé sont dans le sien) : un
    /// message qui les demande est ignoré, et le dit.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub muted: Vec<Gesture>,
}

/// Un **geste** MIDI : ce qu'un message demande à namfoop.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gesture {
    /// Le morceau (avec un set) ou le preset : un Program Change.
    Pc,
    /// Le son du morceau joué.
    Sound,
    /// Le tap tempo.
    Tap,
    /// L'accordeur.
    Tuner,
    /// Le morceau précédent du set.
    #[serde(rename = "prev_song")]
    PrevSong,
    /// Le morceau suivant du set.
    #[serde(rename = "next_song")]
    NextSong,
    /// Changer d'instrument (ou le recalibrer), en deux gestes.
    Instrument,
    /// Les quatre switchs d'un pédalier en Momentary (`cc_switch`, ADR 0014).
    Switches,
}

/// Un canal réglé et ses numéros. Un numéro absent reprend celui de `[midi]`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MidiChannel {
    /// Le canal, de 1 à 16.
    #[serde(deserialize_with = "one_channel")]
    pub channel: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_sound: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_tap: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_tuner: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_prev_song: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_next_song: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_instrument: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cc_switch: Option<[u8; 4]>,
    /// Les gestes coupés sur ce canal.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub muted: Vec<Gesture>,
}

impl Default for Midi {
    /// Les numéros de l'ADR 0011 : le défaut est ce qui évite de configurer.
    fn default() -> Self {
        Self {
            input: None,
            off: false,
            channel: None,
            cc_sound: 34,
            cc_tap: 14,
            cc_tuner: 15,
            cc_prev_song: default_prev_song(),
            cc_next_song: default_next_song(),
            cc_instrument: default_instrument(),
            cc_switch: default_switch(),
            clock: true,
            channels: Vec::new(),
            clock_from: None,
            ignore: Vec::new(),
            muted: Vec::new(),
        }
    }
}

fn default_prev_song() -> u8 {
    103
}

fn default_next_song() -> u8 {
    104
}

fn default_instrument() -> u8 {
    102
}

/// Les CC des switchs : la suite de 102-104 dans la plage que la norme MIDI laisse libre (ADR 0014).
pub fn default_switch() -> [u8; 4] {
    [105, 106, 107, 108]
}

fn is_default_switch(v: &[u8; 4]) -> bool {
    *v == default_switch()
}

/// `[midi] channel` : un canal de 1 à 16, refusé avec une phrase lisible sinon. Le canal 0 du câble
/// n'existe pas pour l'utilisateur : un pédalier les numérote de 1 à 16.
fn channel_1_to_16<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<Option<u8>, D::Error> {
    one_channel(d).map(Some)
}

fn one_channel<'de, D: serde::Deserializer<'de>>(d: D) -> std::result::Result<u8, D::Error> {
    let n = i64::deserialize(d)?;
    match u8::try_from(n) {
        Ok(c) if (1..=16).contains(&c) => Ok(c),
        _ => Err(serde::de::Error::custom(format!("[midi] channel = {n} : un canal MIDI va de 1 à 16"))),
    }
}

/// `[[midi.channels]]` : un canal ne se règle qu'une fois, sans quoi lequel compte serait un pari.
fn distinct_channels<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> std::result::Result<Vec<MidiChannel>, D::Error> {
    let v = Vec::<MidiChannel>::deserialize(d)?;
    for (i, c) in v.iter().enumerate() {
        if v[..i].iter().any(|o| o.channel == c.channel) {
            return Err(serde::de::Error::custom(format!(
                "[[midi.channels]] : le canal {} est réglé deux fois",
                c.channel
            )));
        }
    }
    Ok(v)
}

/// Le **mode Set** : les touches de scène, réglables pour coller au pédalier qu'on a sous le pied
/// (§ 9). Les noms sont ceux de crossterm (`Right`, `Left`, `Space`, `End`, `Home`, `F5`…).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Set {
    /// **Le set du moment** : identifiant court du dernier set activé. `browse` le rouvre d'une
    /// session à l'autre (§ 4), et `run --set` sans argument le prendra (§ 9, US 5) — c'est ce que
    /// lancera le service de scène du Pi. Absent : aucun set.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default: Option<String>,
    /// Morceau suivant (défaut `Right`).
    pub next_song: String,
    /// Morceau précédent (défaut `Left`).
    pub prev_song: String,
    /// **Section suivante du prompteur** (défaut `End`) : le § 10 veut suivre son texte au pied,
    /// sans toucher au son qu'on joue.
    pub prompt_next: String,
    /// Section précédente du prompteur (défaut `Home`).
    pub prompt_prev: String,
    /// **La battue** (défaut `Space`) : le § 11 la lance et l'arrête au pied, et l'appui est le 1
    /// de la mesure en cours.
    pub prompt_play: String,
}

impl Default for Set {
    fn default() -> Self {
        Self {
            default: None,
            next_song: "Right".into(),
            prev_song: "Left".into(),
            prompt_next: "End".into(),
            prompt_prev: "Home".into(),
            prompt_play: "Space".into(),
        }
    }
}

/// Le **clic** du métronome : son niveau et sa mesure. Le routage, lui, est par sortie
/// ([`crate::routing::OutputRoute::click`]), et le clic est **éteint** tant qu'on ne l'allume pas :
/// c'est une aide d'écoute, pas un son, donc il ne vit pas dans un preset.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Metronome {
    /// Niveau du clic (dBFS) dans les sorties qui le reçoivent.
    pub level_db: f32,
    /// Temps par mesure : le **premier** est accentué (plus aigu). 1 : aucun accent.
    pub beats_per_bar: u32,
    /// Le **son** du clic. Le Quad Cortex a le même réglage, pour la même raison : ce qui passe
    /// dans un retour de basse ne se choisit qu'à l'oreille.
    pub sound: ClickSound,
}

/// Les sons de clic. `bois` par défaut : attaque instantanée et décroissance courte, ce qui
/// **perce** un mix de basse là où un bip tonal se noie.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClickSound {
    /// **Bloc de bois** : deux partiels inharmoniques, attaque instantanée, extinction en ~25 ms.
    /// Percussif et tenant sa hauteur, donc l'accent s'entend.
    #[default]
    Bois,
    /// **Tic sec** : une salve de bruit filtrée de quelques millisecondes. Le plus percussif, le
    /// moins musical — il ne porte pas de hauteur, seul le filtre change à l'accent.
    Tic,
    /// **Bip** : sinus de 25 ms à enveloppe douce. Le plus doux, et le moins percussif — son
    /// attaque de 12,6 ms est ce qui le fait disparaître dans un retour de basse.
    Bip,
}

impl ClickSound {
    pub fn name(self) -> &'static str {
        match self {
            ClickSound::Bois => "bois",
            ClickSound::Tic => "tic",
            ClickSound::Bip => "bip",
        }
    }
}

impl Default for Metronome {
    fn default() -> Self {
        Self { level_db: -18.0, beats_per_bar: 4, sound: ClickSound::default() }
    }
}

impl Default for Config {
    fn default() -> Self {
        Self {
            trim_db: 0.0,
            level: LevelMode::Normalize,
            target_db: DEFAULT_TARGET_DB,
            limiter: true,
            calibration_wav: PathBuf::from("calibration.wav"),
            calibration_target_dbfs: None,
            default_ir: None,
            library: None,
            audio: AudioConfig::default(),
            routing: Routing::default(),
            metronome: None,
            set: None,
            midi: None,
            tuner: None,
        }
    }
}

/// Config chargée + son chemin (pour les fichiers relatifs comme l'enregistrement de calibration).
#[derive(Clone, Debug)]
pub struct LoadedConfig {
    pub config: Config,
    pub path: PathBuf,
    /// `--no-config` : réglages par défaut, rien n'est lu (ni écrit par `setup`/`calibrate`).
    pub ignored: bool,
    /// La config est abîmée : ce sont les réglages par défaut, et voici ce qu'il faut en dire.
    pub damaged: Option<String>,
}

impl LoadedConfig {
    /// Une config abîmée n'empêche pas de démarrer ([`LoadedConfig::damaged`]) ; une faute écrite à
    /// la main reste une erreur, qui dit où la corriger.
    pub fn load(path: Option<PathBuf>, ignore: bool) -> Result<Self> {
        let path = path.unwrap_or_else(default_path);
        let (config, damaged) = match if ignore { Ok(Config::default()) } else { Config::load(&path) } {
            Ok(c) => (c, None),
            Err(e @ Error::Damaged { .. }) => (Config::default(), Some(e.to_string())),
            Err(e) => return Err(e),
        };
        Ok(Self { config, path, ignored: ignore, damaged })
    }
}

impl std::ops::Deref for LoadedConfig {
    type Target = Config;
    fn deref(&self) -> &Config {
        &self.config
    }
}

pub fn dir() -> PathBuf {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("namfoop")
}

/// Dossier des données de l'utilisateur : `$XDG_DATA_HOME/namfoop`, sinon `~/.local/share/namfoop`.
/// La bibliothèque y vit par défaut (`library/`).
pub fn data_dir() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".local/share")))
        .unwrap_or_else(|| PathBuf::from("."))
        .join("namfoop")
}

pub fn default_path() -> PathBuf {
    dir().join("config.toml")
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        if !path.exists() {
            return Ok(Self::default());
        }
        crate::error::read(path)
    }

    /// Le texte du fichier. L'écriture sûre est dans `library::save`.
    pub fn to_text(&self) -> Result<String> {
        let body = toml::to_string_pretty(self)?;
        Ok(format!(
            "# namfoop — réglages de l'instrument (écrit par `namfoop calibrate`, modifiable à la main)\n\
             # level : \"match\" (volume = basse en direct), \"normalize\" (target_db), \"raw\"\n\
             # [audio] et [routing] : carte et affectation des entrées / sorties (`namfoop setup`)\n{body}"
        ))
    }

    /// Chemin absolu de l'enregistrement de calibration (un chemin relatif l'est au dossier
    /// de la config).
    /// La clé `library`, rendue absolue par rapport au dossier de la config.
    pub fn library_path(&self, config_path: &Path) -> Option<PathBuf> {
        let dir = self.library.as_ref()?;
        Some(if dir.is_absolute() {
            dir.clone()
        } else {
            config_path.parent().unwrap_or(Path::new(".")).join(dir)
        })
    }

    pub fn calibration_path(&self, config_path: &Path) -> PathBuf {
        if self.calibration_wav.is_absolute() {
            self.calibration_wav.clone()
        } else {
            config_path.parent().unwrap_or(Path::new(".")).join(&self.calibration_wav)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `[[midi.channels]]`, `clock_from`, `ignore` : lus, réécrits, et une config qui n'en a pas
    /// se relit sans eux ; un canal réglé deux fois ou hors bornes est refusé.
    /// Les CC des switchs : 105-108 sans rien écrire, réglables dans `[midi]` et par canal, et
    /// jamais écrits tant qu'ils valent le défaut (une config d'avant se réécrit à l'identique).
    #[test]
    fn les_cc_des_switchs_se_lisent_et_ne_s_ecrivent_que_changes() {
        let m = toml::from_str::<Config>("[midi]\n").unwrap().midi.unwrap();
        assert_eq!(m.cc_switch, [105, 106, 107, 108]);
        assert!(!toml::to_string(&m).unwrap().contains("cc_switch"));
        let texte = "[midi]\ncc_switch = [20, 21, 22, 23]\n\n[[midi.channels]]\nchannel = 2\ncc_switch = [1, 2, 3, 4]\n";
        let m = toml::from_str::<Config>(texte).unwrap().midi.unwrap();
        assert_eq!(m.cc_switch, [20, 21, 22, 23]);
        assert_eq!(m.channels[0].cc_switch, Some([1, 2, 3, 4]));
        assert!(toml::to_string(&m).unwrap().contains("cc_switch = [20, 21, 22, 23]"));
    }

    #[test]
    fn les_canaux_l_horloge_et_les_appareils_decoches_se_lisent() {
        let texte = "[midi]\nclock_from = \"MC6\"\nignore = [\"Digital Piano\"]\n\n\
                     [[midi.channels]]\nchannel = 5\ncc_sound = 20\n\n[[midi.channels]]\nchannel = 1\nmuted = [\"tap\"]\n";
        let m = toml::from_str::<Config>(texte).unwrap().midi.unwrap();
        assert_eq!(m.clock_from.as_deref(), Some("MC6"));
        assert_eq!(m.ignore, ["Digital Piano"]);
        assert_eq!(
            m.channels,
            [
                MidiChannel {
                    channel: 5,
                    cc_sound: Some(20),
                    cc_tap: None,
                    cc_tuner: None,
                    cc_prev_song: None,
                    cc_next_song: None,
                    cc_instrument: None,
                    cc_switch: None,
                    muted: Vec::new()
                },
                MidiChannel {
                    channel: 1,
                    cc_sound: None,
                    cc_tap: None,
                    cc_tuner: None,
                    cc_prev_song: None,
                    cc_next_song: None,
                    cc_instrument: None,
                    cc_switch: None,
                    muted: vec![Gesture::Tap]
                },
            ]
        );
        let relu = toml::from_str::<Config>(
            &toml::to_string(&Config { midi: Some(m.clone()), ..Default::default() }).unwrap(),
        )
        .unwrap()
        .midi
        .unwrap();
        assert_eq!(relu, m, "l'aller-retour garde tout");
        let deux = "[midi]\n[[midi.channels]]\nchannel = 5\n[[midi.channels]]\nchannel = 5\n";
        assert!(toml::from_str::<Config>(deux).unwrap_err().to_string().contains("deux fois"));
        let hors = "[midi]\n[[midi.channels]]\nchannel = 17\n";
        assert!(toml::from_str::<Config>(hors).unwrap_err().to_string().contains("de 1 à 16"));
        assert!(!toml::to_string(&Midi::default()).unwrap().contains("channels"), "vide : non écrit");
    }

    /// `[midi] channel` : absent, tous les canaux ; 1 à 16, gardé et réécrit ; hors bornes, refusé
    /// avec une phrase qui dit pourquoi. Une config sans la clé se relit et se réécrit sans elle.
    #[test]
    fn le_canal_midi_se_lit_et_se_refuse_hors_bornes() {
        let lire = |s: &str| toml::from_str::<Config>(s);
        assert_eq!(lire("[midi]\ncc_sound = 20\n").unwrap().midi.unwrap().channel, None, "absent : tous");
        assert_eq!(lire("[midi]\nchannel = 5\n").unwrap().midi.unwrap().channel, Some(5));
        assert_eq!(lire("[midi]\nchannel = 16\n").unwrap().midi.unwrap().channel, Some(16));
        for faux in ["0", "17", "-1", "300"] {
            let e = lire(&format!("[midi]\nchannel = {faux}\n")).expect_err(faux).to_string();
            assert!(e.contains("de 1 à 16"), "{faux} -> {e}");
        }
        let texte = toml::to_string(&Midi { channel: Some(5), ..Default::default() }).unwrap();
        assert!(texte.contains("channel = 5"), "{texte}");
        assert!(!toml::to_string(&Midi::default()).unwrap().contains("channel"), "absent : non écrit");
    }

    #[test]
    fn roundtrip_and_partial_file() {
        let p = std::env::temp_dir().join(format!("namfoop-cfg-{}.toml", std::process::id()));
        let c = Config { trim_db: -17.5, level: LevelMode::Match, ..Default::default() };
        std::fs::write(&p, c.to_text().unwrap()).unwrap();
        let back = Config::load(&p).unwrap();
        assert_eq!(back.trim_db, -17.5);
        assert_eq!(back.level, LevelMode::Match);
        std::fs::write(&p, "trim_db = -3.0\n").unwrap(); // clés manquantes -> défauts
        let partial = Config::load(&p).unwrap();
        assert_eq!(partial.trim_db, -3.0);
        assert!(partial.limiter);
        let _ = std::fs::remove_file(p);
    }

    #[test]
    fn audio_and_routing_roundtrip() {
        use crate::routing::{OutputRoute, Source};
        let p = std::env::temp_dir().join(format!("namfoop-cfg-audio-{}.toml", std::process::id()));
        let mut c = Config::default();
        c.audio.backend = Some(BackendKind::Alsa);
        c.audio.device = Some("hw:iTwo".into());
        c.audio.buffer = Some(48);
        c.routing.bass_in = 1;
        c.routing.mic_in = Some(2);
        c.routing.outputs = vec![
            OutputRoute { channel: 1, source: Source::Processed, click: false },
            OutputRoute { channel: 2, source: Source::Di, click: false },
        ];
        std::fs::write(&p, c.to_text().unwrap()).unwrap();
        let text = std::fs::read_to_string(&p).unwrap();
        assert!(text.contains("[audio]") && text.contains("[routing]"), "{text}");
        let back = Config::load(&p).unwrap();
        assert_eq!(back.audio, c.audio);
        assert_eq!(back.routing, c.routing);
        let _ = std::fs::remove_file(p);
    }

    /// Une config écrite avant le retrait de JACK dit quoi mettre à la place, au lieu de planter
    /// sur « unknown variant ». Le message est dans la CAUSE : `Error::Parse` ne porte que le
    /// chemin, et c'est la chaîne des causes que le binaire affiche (anyhow).
    #[test]
    fn a_retired_backend_says_what_to_put_instead() {
        let p = std::env::temp_dir().join(format!("namfoop-cfg-jack-{}.toml", std::process::id()));
        let cause = |e: &crate::Error| {
            let mut s = e.to_string();
            let mut src = std::error::Error::source(e);
            while let Some(e) = src {
                s.push_str(&format!(" / {e}"));
                src = e.source();
            }
            s
        };
        std::fs::write(&p, "[audio]\nbackend = \"jack\"\n").unwrap();
        let err = cause(&Config::load(&p).unwrap_err());
        assert!(err.contains("n'existe plus") && err.contains("alsa"), "{err}");
        std::fs::write(&p, "[audio]\nbackend = \"pulse\"\n").unwrap();
        let err = cause(&Config::load(&p).unwrap_err());
        assert!(err.contains("inconnu") && err.contains("alsa ou sim"), "{err}");
        let _ = std::fs::remove_file(p);
    }

    /// Une config abîmée laisse démarrer avec les réglages par défaut, en la nommant ; une faute
    /// écrite à la main est refusée, et `--no-config` ne lit rien.
    #[test]
    fn une_config_abimee_laisse_demarrer_et_se_nomme() {
        let p = std::env::temp_dir().join(format!("namfoop-cfg-abimee-{}.toml", std::process::id()));
        for data in [&b""[..], b"trim_db = -3.0\nlevel = \"ma", &[0; 32], &[0xff, 0xfe]] {
            std::fs::write(&p, data).unwrap();
            let conf = LoadedConfig::load(Some(p.clone()), false).unwrap();
            let why = conf.damaged.as_deref().expect("dite abîmée");
            assert!(why.contains("namfoop-cfg-abimee"), "{why}");
            assert_eq!(conf.config.trim_db, Config::default().trim_db);
            assert_eq!(std::fs::read(&p).unwrap(), data, "lire ne touche pas au fichier");
        }
        assert!(LoadedConfig::load(Some(p.clone()), true).unwrap().damaged.is_none());
        std::fs::write(&p, "trim_db = = 3\nlimiter = true\n").unwrap();
        assert!(LoadedConfig::load(Some(p.clone()), false).is_err());
        let _ = std::fs::remove_file(p);
    }
}
