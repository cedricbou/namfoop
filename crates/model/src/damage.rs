//! Un fichier **abîmé** — ce que laisse une coupure de courant pendant une écriture — se distingue
//! d'un fichier **faux**, une faute écrite à la main. Le premier n'arrête pas namfoop : il est nommé
//! et laissé de côté ; le second est refusé, avec la ligne à corriger.

use serde::de::DeserializeOwned;

/// Pourquoi un fichier TOML ne se lit pas.
#[derive(Debug)]
pub enum Fault {
    /// Vide, plein de zéros, pas du texte, ou arrêté en cours de route.
    Damaged(&'static str),
    /// Du texte entier, qui contient une faute.
    Invalid(toml::de::Error),
}

/// Lit un TOML en séparant l'abîmé du faux. Un fichier coupé juste après une ligne complète, sans
/// qu'il lui manque une clé obligatoire, est du TOML valable : rien ici ne peut le voir.
pub fn parse<T: DeserializeOwned>(data: &[u8]) -> Result<T, Fault> {
    if data.iter().all(u8::is_ascii_whitespace) {
        return Err(Fault::Damaged("fichier vide"));
    }
    if data.contains(&0) {
        return Err(Fault::Damaged("contenu effacé (octets nuls)"));
    }
    let Ok(text) = std::str::from_utf8(data) else {
        return Err(Fault::Damaged("ce n'est pas du texte"));
    };
    toml::from_str(text).map_err(|e| match cut(text, &e) {
        true => Fault::Damaged("fichier incomplet"),
        false => Fault::Invalid(e),
    })
}

/// L'erreur vient-elle de la fin du fichier ? Une écriture interrompue laisse une dernière ligne
/// sans fin de ligne, et l'erreur s'y trouve, ou une dernière table à laquelle il manque une clé.
fn cut(text: &str, e: &toml::de::Error) -> bool {
    let last_line = text.trim_end().rfind('\n').map_or(0, |i| i + 1);
    let at_end = e.span().is_some_and(|s| s.end > last_line);
    (!text.ends_with('\n') && at_end) || e.message().starts_with("missing field")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Config;

    const FULL: &str = include_str!("../tests/config-full.toml");

    /// Où qu'on coupe une config, elle se lit ou elle est reconnue abîmée : jamais « fausse », ce
    /// qui empêcherait namfoop de démarrer.
    #[test]
    fn une_config_coupee_n_importe_ou_n_est_jamais_prise_pour_une_faute() {
        let mut damaged = 0;
        for n in 0..FULL.len() {
            match parse::<Config>(&FULL.as_bytes()[..n]) {
                Ok(_) => {}
                Err(Fault::Damaged(_)) => damaged += 1,
                Err(Fault::Invalid(e)) => panic!("coupée à {n} : {e}\n{:?}", &FULL.as_bytes()[..n]),
            }
        }
        assert!(damaged > FULL.len() / 4, "{damaged} coupures reconnues");
    }

    #[test]
    fn vide_zeros_et_binaire_sont_abimes_une_faute_a_la_main_non() {
        for data in [&b""[..], b" \n\n", &[0; 64], b"trim_db = -3.0\n\0\0\0", &[0xff, 0xfe, 0x41]] {
            assert!(matches!(parse::<Config>(data), Err(Fault::Damaged(_))), "{data:?}");
        }
        for text in ["trim_db = = 3\nlimiter = true\n", "trim_db = \"fort\"\n", "trim_db = -3,5\n"] {
            assert!(matches!(parse::<Config>(text.as_bytes()), Err(Fault::Invalid(_))), "{text}");
        }
    }
}
