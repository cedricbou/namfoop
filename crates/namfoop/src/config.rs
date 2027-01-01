//! Config de l'ordinateur : les types et le fichier TOML sont dans la crate `model` ; ici, la
//! glue propre au binaire.

pub use model::{AudioConfig, Config, LevelMode, LoadedConfig};

use library::Unreadable;

/// La config et les profils de carte abîmés : namfoop démarre sans eux, et le dit. Rien avec
/// `--no-config`, qui ne lit aucun des deux.
pub fn damaged(conf: &LoadedConfig) -> Vec<Unreadable> {
    if conf.ignored {
        return vec![];
    }
    let name = |p: &std::path::Path| p.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let config = conf.damaged.iter().map(|why| Unreadable {
        name: name(&conf.path),
        why: format!(
            "config {why} ; réglages par défaut. Le prochain enregistrement gardera ce fichier à côté (.abime)"
        ),
    });
    let cards =
        model::card::damaged(&model::card::user_dir(&conf.path)).into_iter().map(|(p, why)| Unreadable {
            name: name(&p),
            why: format!(
                "profil de carte {why} ; laissé de côté, `namfoop setup` règle cette carte de nouveau"
            ),
        });
    config.chain(cards).collect()
}

#[cfg(test)]
mod tests {
    /// La cible par défaut du fichier est celle du DSP (convention NAM).
    #[test]
    fn default_target_matches_dsp() {
        assert_eq!(model::config::DEFAULT_TARGET_DB, dsp::nam::TARGET_LOUDNESS_DB);
        assert_eq!(super::Config::default().target_db, dsp::nam::TARGET_LOUDNESS_DB);
    }
}
