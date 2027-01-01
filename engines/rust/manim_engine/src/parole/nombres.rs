//! Nombres français non signés et mesures. Le signe appartient à la formule.
//! Aucune conversion en flottant : les zéros mesurés restent audibles.

const PETITS: [&str; 20] = [
    "zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze",
    "douze", "treize", "quatorze", "quinze", "seize", "dix-sept", "dix-huit", "dix-neuf",
];

/// « cent » et « vingt » s'accordent devant un nom (millions), jamais devant mille.
fn groupe(n: usize, devant_mille: bool) -> String {
    let (c, r) = (n / 100, n % 100);
    if c > 0 {
        let mut s = if c == 1 {
            "cent".into()
        } else {
            format!("{} cent", PETITS[c])
        };
        if r != 0 {
            s.push(' ');
            s.push_str(&groupe(r, devant_mille));
        } else if c > 1 && !devant_mille {
            s.push('s');
        }
        return s;
    }
    if r < 20 {
        return PETITS[r].into();
    }
    let (d, reste) = match r {
        20..=29 => ("vingt", r - 20),
        30..=39 => ("trente", r - 30),
        40..=49 => ("quarante", r - 40),
        50..=59 => ("cinquante", r - 50),
        60..=79 => ("soixante", r - 60),
        _ => ("quatre-vingt", r - 80),
    };
    match reste {
        0 if r == 80 && !devant_mille => "quatre-vingts".into(),
        0 => d.into(),
        1 | 11 if r < 80 => format!("{d} et {}", PETITS[reste]),
        _ => format!("{d}-{}", PETITS[reste]),
    }
}

fn entier(mut n: u64) -> String {
    if n == 0 {
        return "zéro".into();
    }
    let mut groupes = Vec::new();
    for nom in ["", "mille", "million", "milliard", "billion", "billiard"] {
        if n == 0 {
            break;
        }
        let v = (n % 1000) as usize;
        n /= 1000;
        if v == 0 {
            continue;
        }
        groupes.push(match nom {
            "" => groupe(v, false),
            "mille" if v == 1 => "mille".into(),
            "mille" => format!("{} mille", groupe(v, true)),
            _ if v == 1 => format!("un {nom}"),
            _ => format!("{} {nom}s", groupe(v, false)),
        });
    }
    groupes.reverse();
    groupes.join(" ")
}

/// Six groupes de trois chiffres. Pas de troncature en cas de dépassement.
fn parties(s: &str) -> Option<(u64, &str)> {
    let s = s.trim();
    let valide = |x: &str| (1..=18).contains(&x.len()) && x.bytes().all(|c| c.is_ascii_digit());
    let (n, decimales) = match s.split_once("{,}").or_else(|| s.split_once([',', '.'])) {
        Some((n, d)) if valide(d) => (n, d),
        Some(_) => return None,
        None => (s, ""),
    };
    if !valide(n) {
        return None;
    }
    Some((n.parse().ok()?, decimales))
}

fn prononce(n: u64, decimales: &str, feminin: bool) -> String {
    let mut s = entier(n);
    if feminin && s.ends_with("un") {
        s.push('e');
    }
    if !decimales.is_empty() {
        s.push_str(" virgule ");
        // « trois virgule quatorze », mais « zéro virgule zéro trois ».
        if decimales.len() <= 3 && !decimales.starts_with('0') {
            let valeur = decimales
                .bytes()
                .fold(0, |v, c| 10 * v + usize::from(c - b'0'));
            s.push_str(&groupe(valeur, false));
        } else {
            for (i, c) in decimales.bytes().enumerate() {
                if i > 0 {
                    s.push(' ');
                }
                s.push_str(PETITS[usize::from(c - b'0')]);
            }
        }
    }
    s
}

pub(super) fn dire(s: &str) -> Option<String> {
    let (n, d) = parties(s)?;
    Some(prononce(n, d, false))
}

fn feminin(symbole: &str) -> bool {
    matches!(symbole, "h" | "min" | "s" | "ms" | "t")
}

/// Nom de l'unité seule, accordée avec la quantité. Les symboles respectent la casse.
pub(super) fn unite(symbole: &str, nombre: &str, puissance: u8) -> Option<String> {
    let (n, _) = parties(nombre)?;
    let nom = match symbole {
        "nm" => "nanomètre",
        "µm" | "μm" => "micromètre",
        "mm" => "millimètre",
        "cm" => "centimètre",
        "dm" => "décimètre",
        "m" => "mètre",
        "dam" => "décamètre",
        "hm" => "hectomètre",
        "km" => "kilomètre",
        "ha" => "hectare",
        "mg" => "milligramme",
        "g" => "gramme",
        "kg" => "kilogramme",
        "t" => "tonne",
        "mL" | "ml" => "millilitre",
        "cL" | "cl" => "centilitre",
        "dL" | "dl" => "décilitre",
        "L" | "l" => "litre",
        "ms" => "milliseconde",
        "s" => "seconde",
        "min" => "minute",
        "h" => "heure",
        "°" => "degré",
        "rad" => "radian",
        "%" | "\\%" if puissance == 1 => return Some("pour cent".into()),
        "‰" if puissance == 1 => return Some("pour mille".into()),
        _ => return None,
    };
    let pluriel = if n >= 2 { "s" } else { "" };
    let mut s = format!("{nom}{pluriel}");
    if puissance != 1 {
        s.push_str(match puissance {
            2 if feminin(symbole) => " carrée",
            2 => " carré",
            3 => " cube",
            _ => return None,
        });
        s.push_str(pluriel);
    }
    Some(s)
}

/// Mesure complète, en particulier « une heure » et « deux millions de mètres ».
pub(super) fn mesure(symbole: &str, nombre: &str, puissance: u8) -> Option<String> {
    let nom = unite(symbole, nombre, puissance)?;
    let (n, d) = parties(nombre)?;
    let valeur = prononce(n, d, feminin(symbole));
    if n != 0 && n.is_multiple_of(1_000_000) && d.is_empty() && !nom.starts_with("pour ") {
        let lien = if nom.starts_with('h') { "d’" } else { "de " };
        Some(format!("{valeur} {lien}{nom}"))
    } else {
        Some(format!("{valeur} {nom}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cardinaux() {
        for (n, attendu) in [
            ("0", "zéro"),
            ("21", "vingt et un"),
            ("70", "soixante-dix"),
            ("71", "soixante et onze"),
            ("80", "quatre-vingts"),
            ("81", "quatre-vingt-un"),
            ("91", "quatre-vingt-onze"),
            ("200", "deux cents"),
            ("280", "deux cent quatre-vingts"),
            ("1000", "mille"),
            ("2026", "deux mille vingt-six"),
            ("80000", "quatre-vingt mille"),
            ("200001", "deux cent mille un"),
            ("80000000", "quatre-vingts millions"),
            ("1200000000", "un milliard deux cents millions"),
            ("100000000000000001", "cent billiards un"),
        ] {
            assert_eq!(dire(n).as_deref(), Some(attendu), "{n}");
        }
    }

    #[test]
    fn decimales() {
        for (n, attendu) in [
            ("0,03", "zéro virgule zéro trois"),
            ("27{,}3", "vingt-sept virgule trois"),
            ("85.8", "quatre-vingt-cinq virgule huit"),
            ("3,14", "trois virgule quatorze"),
            ("1,0200", "un virgule zéro deux zéro zéro"),
        ] {
            assert_eq!(dire(n).as_deref(), Some(attendu), "{n}");
        }
    }

    #[test]
    fn accords() {
        for (u, n, p, attendu) in [
            ("mm", "27,3", 1, "vingt-sept virgule trois millimètres"),
            ("min", "21", 1, "vingt et une minutes"),
            ("h", "1", 1, "une heure"),
            ("m", "1,5", 2, "un virgule cinq mètre carré"),
            ("cm", "2", 3, "deux centimètres cubes"),
            ("s", "4", 2, "quatre secondes carrées"),
            ("%", "50", 1, "cinquante pour cent"),
            ("°", "60", 1, "soixante degrés"),
            ("m", "2000000", 1, "deux millions de mètres"),
        ] {
            assert_eq!(mesure(u, n, p).as_deref(), Some(attendu), "{u}");
        }
    }

    #[test]
    fn refuse_les_entrees_non_prises_en_charge() {
        for s in [
            "",
            "+42",
            "-1",
            ".7",
            "1,",
            "2.5,3",
            "0,1e4",
            "12a",
            "1000000000000000000",
        ] {
            assert!(dire(s).is_none(), "{s}");
        }
        assert!(unite("x", "2", 1).is_none());
        assert!(unite("km", "2", 4).is_none());
        assert!(unite("%", "2", 2).is_none());
    }
}
