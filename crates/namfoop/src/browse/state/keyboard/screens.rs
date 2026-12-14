//! **Chaque écran de `browse`, rendu en texte** : un fichier par contexte de l'oracle, pour partir
//! de l'écran réel quand on dessine sa maquette (`docs/design/regles-interface.md` § 10, étape 1).
//!
//! Les écrans sont exactement ceux que l'oracle parcourt (`contexts()`) : un contexte ajouté à
//! l'oracle est rendu ici sans rien écrire de plus. Le rendu se fait sans carte son ni
//! bibliothèque, sur les états de test, avec une ligne de mesures plausible.
//!
//! Ignoré par défaut : `scripts/ecrans.sh` le lance. Il n'échoue que si un contexte ne s'ouvre
//! pas ou ne se dessine pas. Les couleurs ne sont pas dans le texte.

use super::contexts::contexts;
use crate::browse::ui::{render, Status};

/// Largeur et hauteur par défaut : celles des maquettes.
const WIDTH: u16 = 111;
const HEIGHT: u16 = 30;

/// Le nom de fichier d'un contexte : minuscules, sans accent, un tiret entre les mots
/// (`chaîne vide` donne `chaine-vide`).
fn file_name(name: &str) -> String {
    let plain: String = name
        .chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c if c.is_ascii_alphanumeric() => c,
            _ => ' ',
        })
        .collect();
    plain.split_whitespace().collect::<Vec<_>>().join("-")
}

/// Un écran qui joue : des niveaux, une charge habituelle, rien de sorti du normal.
fn playing() -> Status {
    Status {
        // des crêtes linéaires : environ −17 dB à l'entrée, −18 dB à la sortie
        in_peak: 0.14,
        out_peak: 0.12,
        load: 0.15,
        load_peak: 0.2,
        device: "sim".into(),
        ..Default::default()
    }
}

/// Un nombre lu dans une variable d'environnement, ou sa valeur par défaut.
fn size(var: &str, default: u16) -> u16 {
    std::env::var(var).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

#[test]
#[ignore = "rend les écrans dans des fichiers : scripts/ecrans.sh"]
fn render_every_screen() {
    let dir = std::env::var_os("NAMFOOP_SCREENS_DIR")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir().join("namfoop-ecrans"));
    let (w, h) = (size("NAMFOOP_SCREENS_WIDTH", WIDTH), size("NAMFOOP_SCREENS_HEIGHT", HEIGHT));
    std::fs::create_dir_all(&dir).expect("dossier des écrans");
    let status = playing();
    let mut seen = std::collections::BTreeSet::new();
    for ctx in contexts() {
        let s = (ctx.build)();
        assert!((ctx.check)(&s), "le contexte « {} » ne s'ouvre pas", ctx.name);
        let name = file_name(ctx.name);
        assert!(seen.insert(name.clone()), "deux contextes donnent le fichier {name}.txt");
        let text = crate::tui::screen_text(w, h, |f| render(&s, &status, f));
        let screen: String = text.lines().map(|l| format!("{}\n", l.trim_end())).collect();
        std::fs::write(dir.join(format!("{name}.txt")), format!("# {}\n{screen}", ctx.name))
            .expect("écrire l'écran");
    }
    println!("{} écrans en {w} × {h} dans {}", seen.len(), dir.display());
}

#[test]
fn a_context_name_becomes_a_plain_file_name() {
    assert_eq!(file_name("chaîne vide"), "chaine-vide");
    assert_eq!(file_name("bibliothèque · onglet Modèles"), "bibliotheque-onglet-modeles");
    assert_eq!(file_name("banque de presets (P)"), "banque-de-presets-p");
}
