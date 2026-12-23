//! Nombres, unités (`siunitx`) et chimie (`mhchem`).

use super::*;

/// `12345.67` → `12\,345{,}67` ; `3e-4` → `3\times10^{-4}`.
pub fn nombre(x: &str) -> String {
    let x = x.trim().replace("{,}", ",");
    let (m, e) = x.split_once(['e', 'E']).map_or((x.as_str(), None), |(m, e)| (m, Some(e.trim())));
    if !m.chars().all(|c| c.is_ascii_digit() || " .,+-~".contains(c)) || e.is_some_and(|e| e.trim_start_matches(['+', '-']).parse::<u32>().is_err()) {
        return x.clone(); // une variable ou un calcul : tel quel
    }
    let m: String = m.chars().filter(|c| !c.is_whitespace() && *c != '~').collect();
    let (signe, m) = m.strip_prefix(['-', '+']).map_or(("", m.as_str()), |r| (&m[..1], r));
    let (ent, dec) = m.split_once(['.', ',']).unwrap_or((m, ""));
    let paquets = |s: &str, droite: bool| {
        if s.len() < 5 {
            return s.to_string();
        }
        let t = if droite { (3 - s.len() % 3) % 3 } else { 0 };
        s.char_indices().fold(String::new(), |mut o, (i, c)| {
            if i > 0 && (i + t) % 3 == 0 {
                o.push_str("\\,");
            }
            o.push(c);
            o
        })
    };
    let mut o = format!("{signe}{}", paquets(ent, true));
    if !dec.is_empty() {
        o.push_str(if ent.is_empty() { "0{,}" } else { "{,}" });
        o.push_str(&paquets(dec, false));
    }
    match e {
        Some(e) if o.is_empty() || o == "-" => format!("{o}10^{{{}}}", e.trim_start_matches('+')),
        Some(e) => format!("{o}\\times10^{{{}}}", e.trim_start_matches('+')),
        None => o,
    }
}

pub(super) fn avec_unite(x: &str, u: &str) -> String {
    let t = u.trim();
    // Les degrés d'un angle touchent leur nombre.
    let espace = if matches!(t, "\\degree" | "\\arcminute" | "\\arcsecond") { "" } else { "\\," };
    format!("{}{espace}{}", nombre(x), unite(u))
}

pub(super) const UNITES: &[(&str, &str)] = &[
    ("metre", "m"), ("meter", "m"), ("gram", "g"), ("second", "s"), ("minute", "min"), ("hour", "h"), ("day", "j"), ("litre", "L"), ("liter", "L"),
    ("newton", "N"), ("joule", "J"), ("watt", "W"), ("volt", "V"), ("ampere", "A"), ("ohm", "\\Omega"), ("kelvin", "K"), ("hertz", "Hz"), ("pascal", "Pa"),
    ("mole", "mol"), ("coulomb", "C"), ("farad", "F"), ("henry", "H"), ("tesla", "T"), ("weber", "Wb"), ("radian", "rad"), ("bar", "bar"), ("tonne", "t"),
    ("hectare", "ha"), ("electronvolt", "eV"), ("percent", "\\%"), ("degreeCelsius", "{}^\\circ C"), ("celsius", "{}^\\circ C"), ("degree", "^\\circ"),
    ("arcminute", "'"), ("arcsecond", "''"), ("euro", "\\text{€}"), ("dirham", "DH"),
    ("kg", "kg"), ("km", "km"), ("cm", "cm"), ("mm", "mm"), ("m", "m"), ("s", "s"), ("g", "g"), ("kmh", "km/h"),
];
pub(super) const PREFIXES: &[(&str, &str)] = &[
    ("kilo", "k"), ("hecto", "h"), ("deca", "da"), ("deci", "d"), ("centi", "c"), ("milli", "m"), ("micro", "\\mu "), ("nano", "n"), ("pico", "p"), ("mega", "M"), ("giga", "G"), ("tera", "T"),
];

/// `\kilo\metre\per\hour\squared` ou `km.h^{-2}` : une unité en lettres droites.
pub(super) fn unite(u: &str) -> String {
    let u = u.trim();
    if !u.contains('\\') {
        let mut o = String::new();
        let mut p = 0;
        for c in u.chars() {
            match c {
                '{' => p += 1,
                '}' => p -= 1,
                _ => {}
            }
            o.push_str(&match c {
                '.' | ' ' | '~' | '*' if p == 0 => "{\\cdot}".to_string(),
                '°' => "{}^\\circ ".to_string(),
                '%' => "\\%".to_string(),
                c => c.to_string(),
            });
        }
        return format!("\\mathrm{{{o}}}");
    }
    let (mut l, mut i): (Vec<(String, i32)>, usize) = (Vec::new(), 0);
    let (mut prefixe, mut par, mut avant) = (String::new(), false, 1i32);
    while i < u.len() {
        let Some(n) = commande(u, i) else {
            i += u[i..].chars().next().map_or(1, char::len_utf8);
            continue;
        };
        i += 1 + n.len();
        match n {
            "per" => par = true,
            "square" => avant = 2,
            "cubic" => avant = 3,
            "squared" | "cubed" | "tothe" => {
                let e = if n == "tothe" { arg(u, i).map(|(x, f)| { i = f; x.trim().parse().unwrap_or(1) }).unwrap_or(1) } else { 2 + i32::from(n == "cubed") };
                if let Some(d) = l.last_mut() {
                    d.1 *= e;
                }
            }
            _ => {
                if let Some((_, p)) = PREFIXES.iter().find(|x| x.0 == n) {
                    prefixe = (*p).to_string();
                } else {
                    let s = UNITES.iter().find(|x| x.0 == n).map_or(n, |x| x.1);
                    l.push((format!("{prefixe}{s}"), if par { -avant } else { avant }));
                    (prefixe, par, avant) = (String::new(), false, 1);
                }
            }
        }
    }
    let o: Vec<String> = l.iter().map(|(s, e)| if *e == 1 { s.clone() } else { format!("{s}^{{{e}}}") }).collect();
    format!("\\mathrm{{{}}}", o.join("{\\cdot}"))
}

/// Formules chimiques courantes de `mhchem` : `H2O`, `SO4^2-`, `2H2 + O2 -> 2H2O`.
pub(super) fn chimie(x: &str) -> String {
    let c: Vec<char> = x.trim().chars().collect();
    let (mut o, mut i, mut apres) = (String::from("\\mathrm{"), 0, false);
    while i < c.len() {
        let suite: String = c[i..].iter().take(3).collect();
        if let Some((n, t)) = [("<=>", "\\rightleftharpoons"), ("<->", "\\leftrightarrow"), ("->", "\\longrightarrow"), ("<-", "\\longleftarrow")].iter().find(|(m, _)| suite.starts_with(m)).map(|(m, t)| (m.len(), t)) {
            o.push_str(&format!("\\;{t}\\;"));
            (i, apres) = (i + n, false);
            continue;
        }
        match c[i] {
            d if d.is_ascii_digit() && apres => {
                let n = c[i..].iter().take_while(|d| d.is_ascii_digit()).count();
                o.push_str(&format!("_{{{}}}", c[i..i + n].iter().collect::<String>()));
                i += n;
                continue;
            }
            '^' => {
                let brut: String = c[i + 1..].iter().take_while(|d| d.is_ascii_digit() || "+-{}".contains(**d)).collect();
                o.push_str(&format!("^{{{}}}", brut.replace(['{', '}'], "")));
                i += 1 + brut.chars().count();
                continue;
            }
            '+' | '-' if apres && c.get(i + 1).is_none_or(|d| d.is_whitespace()) && !c.get(i.wrapping_sub(1)).is_some_and(|d| d.is_whitespace()) => o.push_str(&format!("^{{{}}}", c[i])),
            ' ' => {}
            d => o.push(d),
        }
        apres = c[i].is_alphabetic() || ")]}".contains(c[i]);
        i += 1;
    }
    o.push('}');
    o
}

/* ── Systèmes ───────────────────────────────────────────────────────────── */
