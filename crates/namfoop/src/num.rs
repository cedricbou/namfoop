//! **L'écriture des nombres à l'écran** (`docs/design/regles-interface.md` § 6) : virgule
//! décimale, vrai signe moins, unité séparée par une espace — `−17,3 dB`, `86 %`, `+7 cents`.
//!
//! Un écran passe par ici pour tout nombre qu'il affiche avec son unité : c'est ce qui fait qu'un
//! décibel s'écrit de la même façon dans l'en-tête, sur la ligne de mesures et dans un panneau.
//! Ce qui s'écrit dans un fichier TOML et la sortie des sous-commandes en ligne gardent le point
//! et le tiret : un fichier se relit, une sortie se découpe par un script.

/// Le signe moins typographique (U+2212), de la largeur d'un chiffre : `−3` et `+3` s'alignent.
pub const MINUS: char = '−';

/// Un nombre à `decimals` décimales : virgule, vrai signe moins, et **jamais de zéro négatif** —
/// `-0.04` à une décimale s'écrit `0,0`. L'arrondi est celui de l'affichage : `−17,26` donne
/// `−17,3`. Un niveau sans signal (`f32::NEG_INFINITY`) s'écrit `−inf`.
pub fn fixed(x: impl Into<f64>, decimals: usize) -> String {
    let s = format!("{:.decimals$}", x.into());
    let s = match s.strip_prefix('-') {
        Some(rest) if is_zero(rest) => rest.to_string(),
        Some(rest) => format!("{MINUS}{rest}"),
        None => s,
    };
    s.replace('.', ",")
}

/// Le même avec son signe, pour un écart ou un gain : `+1,5`, `−1,5`. Zéro n'en porte pas.
pub fn signed(x: impl Into<f64>, decimals: usize) -> String {
    let s = fixed(x, decimals);
    if s.starts_with(MINUS) || is_zero(&s) {
        s
    } else {
        format!("+{s}")
    }
}

/// Le nombre de décimales qu'il faut pour écrire `x` sans zéro inutile, deux au plus : un gain
/// réglé au dixième s'écrit `−3 dB` ou `+2,5 dB`, jamais `−3,0 dB`.
pub fn decimals(x: f32) -> usize {
    let written = format!("{x:.2}");
    let kept = written.trim_end_matches('0');
    kept.len() - kept.find('.').map_or(kept.len(), |dot| dot + 1)
}

/// Un nombre déjà écrit ne contient-il que des zéros ?
fn is_zero(written: &str) -> bool {
    written.chars().all(|c| matches!(c, '0' | '.' | ','))
}

/// Un nombre et son unité, séparés par une espace : `unit(0.4, 1, "s")` donne `0,4 s`.
pub fn unit(x: impl Into<f64>, decimals: usize, unit: &str) -> String {
    format!("{} {unit}", fixed(x, decimals))
}

/// **La valeur d'un réglage d'effet**, avec son unité : `−50 dB`, `1,5 s`, `4:1` collé, et pour
/// une division son nom de note (`1/8.`) plutôt que son indice. `dsp` donne la valeur et l'unité,
/// l'écran les écrit ici ; la ligne de commande garde le point (`delay:time=1.5`).
pub fn param(u: dsp::fx::Unit, v: f32) -> String {
    use dsp::fx::Unit;
    match u {
        Unit::Division => dsp::tempo::label_at(v).to_string(),
        Unit::Ratio => format!("{}:1", fixed(v, decimals(v))),
        u => unit(v, decimals(v), u.symbol()),
    }
}

/// Un niveau en décibels : `−17,3 dB`.
pub fn db(x: f32, decimals: usize) -> String {
    unit(x, decimals, "dB")
}

/// Un gain ou un écart en décibels, avec son signe : `+1,5 dB`, `−3 dB`, `0 dB`.
pub fn db_signed(x: f32, decimals: usize) -> String {
    format!("{} dB", signed(x, decimals))
}

/// Un pourcentage entier, `x` étant déjà en pour cent : `86 %`.
pub fn percent(x: f32) -> String {
    unit(x.round(), 0, "%")
}

/// Un écart de justesse, au cent près : `+7 cents`, `−25 cents`. Juste, il s'écrit `±0 cents`
/// (`docs/design/accordeur.md`) : l'accordeur montre qu'il mesure, et que l'écart est nul.
pub fn cents(x: f32) -> String {
    match signed(x.round(), 0).as_str() {
        "0" => "±0 cents".into(),
        s => format!("{s} cents"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// **Les réglages d'un effet s'écrivent comme les autres nombres** : virgule, vrai signe moins,
    /// unité après une espace ; le ratio collé, la division par son nom de note.
    #[test]
    fn an_effect_setting_is_written_the_french_way() {
        use dsp::fx::Unit;
        assert_eq!(param(Unit::Db, -50.0), "−50 dB");
        assert_eq!(param(Unit::Ms, 7.0), "7 ms");
        assert_eq!(param(Unit::Hz, 200.0), "200 Hz");
        assert_eq!(param(Unit::Ratio, 4.0), "4:1");
        assert_eq!(param(Unit::Ratio, 2.5), "2,5:1");
        assert_eq!(param(Unit::Percent, 50.0), "50 %");
        assert_eq!(param(Unit::Q, 0.7), "0,7 Q");
        assert_eq!(param(Unit::Seconds, 1.5), "1,5 s");
        assert_eq!(param(Unit::DbOct, 12.0), "12 dB/oct");
        assert_eq!(param(Unit::Division, dsp::tempo::index_of("1/8.").unwrap()), "1/8.");
        assert_eq!(param(Unit::Division, 0.0), "libre");
    }

    #[test]
    fn a_number_has_a_comma_a_true_minus_and_its_unit_after_a_space() {
        assert_eq!(db(-17.3, 1), "−17,3 dB");
        assert_eq!(db(-38.0, 0), "−38 dB");
        assert_eq!(percent(86.0), "86 %");
        assert_eq!(unit(0.4, 1, "s"), "0,4 s");
        assert_eq!(unit(124.5, 1, "BPM"), "124,5 BPM");
        assert!(!db(-17.3, 1).contains('-') && !db(-17.3, 1).contains('.'), "ni tiret ni point");
    }

    #[test]
    fn zero_is_written_without_a_sign() {
        assert_eq!(db(0.0, 0), "0 dB");
        assert_eq!(db(0.0, 1), "0,0 dB");
        assert_eq!(percent(0.0), "0 %");
        assert_eq!(db_signed(0.0, 1), "0,0 dB", "zéro ne porte pas de signe, même là où un gain en porte");
        assert_eq!(db_signed(0.0, 0), "0 dB");
    }

    #[test]
    fn a_negative_zero_is_never_shown() {
        assert_eq!(fixed(-0.0, 1), "0,0");
        assert_eq!(fixed(-0.04, 1), "0,0", "−0,04 arrondi à une décimale");
        assert_eq!(db(-0.04, 1), "0,0 dB");
        assert_eq!(db_signed(-0.4, 0), "0 dB");
        assert_eq!(percent(-0.2), "0 %");
        assert_eq!(fixed(-0.06, 1), "−0,1", "au-delà de l'arrondi, le signe revient");
    }

    #[test]
    fn rounding_is_the_one_of_the_display() {
        assert_eq!(db(-17.26, 1), "−17,3 dB");
        assert_eq!(db(-17.24, 1), "−17,2 dB");
        assert_eq!(db(-30.6, 0), "−31 dB");
        assert_eq!(percent(85.6), "86 %");
        assert_eq!(percent(79.4), "79 %");
        assert_eq!(percent(79.5), "80 %", "la moitié monte : c'est aussi la règle du seuil de charge");
    }

    #[test]
    fn a_gain_carries_its_sign() {
        assert_eq!(db_signed(1.5, 1), "+1,5 dB");
        assert_eq!(db_signed(-1.5, 1), "−1,5 dB");
        assert_eq!(db_signed(3.0, 0), "+3 dB");
        assert_eq!(signed(-17.5, 1), "−17,5");
    }

    #[test]
    fn cents_are_written_with_their_sign() {
        assert_eq!(cents(7.2), "+7 cents");
        assert_eq!(cents(-25.4), "−25 cents");
        assert_eq!(cents(0.3), "±0 cents");
        assert_eq!(cents(-0.3), "±0 cents");
    }

    #[test]
    fn a_setting_is_written_without_useless_decimals() {
        assert_eq!(decimals(-3.0), 0);
        assert_eq!(decimals(2.5), 1);
        assert_eq!(decimals(-0.25), 2);
        assert_eq!(decimals(150.0), 0);
        assert_eq!(db_signed(-3.0, decimals(-3.0)), "−3 dB");
        assert_eq!(db_signed(2.5, decimals(2.5)), "+2,5 dB");
    }

    #[test]
    fn silence_has_no_number() {
        assert_eq!(db(f32::NEG_INFINITY, 1), "−inf dB");
    }
}
