//! Erreurs de lecture des fichiers. Messages vus par l'utilisateur.

use std::path::PathBuf;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("lecture {}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("config invalide {}", path.display())]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
    /// Ce que laisse une coupure de courant ([`crate::damage`]).
    #[error("{} abîmé : {why}", path.display())]
    Damaged { path: PathBuf, why: &'static str },
    #[error("profil de carte inconnu « {id} » (connus : {known} ; les tiens dans {})", dir.display())]
    UnknownProfile { id: String, known: String, dir: PathBuf },
    /// Un fichier lisible mais faux (un gabarit MIDI dont deux gestes partagent un CC…).
    #[error("{0}")]
    Msg(String),
    #[error(transparent)]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Serialize(#[from] toml::ser::Error),
}

/// Lit un fichier TOML ; un fichier abîmé est [`Error::Damaged`], une faute [`Error::Parse`].
pub(crate) fn read<T: serde::de::DeserializeOwned>(path: &std::path::Path) -> Result<T> {
    use crate::damage::{parse, Fault};
    let data = std::fs::read(path).map_err(|source| Error::Read { path: path.into(), source })?;
    parse(&data).map_err(|f| match f {
        Fault::Damaged(why) => Error::Damaged { path: path.into(), why },
        Fault::Invalid(source) => Error::Parse { path: path.into(), source },
    })
}

pub type Result<T, E = Error> = std::result::Result<T, E>;
