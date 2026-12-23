//! Systèmes d'équations alignés (`systeme`).

use super::*;

pub(super) const RELATIONS: [&str; 9] = ["\\leqslant", "\\geqslant", "\\leq", "\\geq", "\\neq", "\\le", "\\ge", "=", "<"];

pub(super) fn relation(s: &str) -> Option<(usize, &'static str)> {
    let mut p = 0;
    for (i, c) in s.char_indices() {
        match c {
            '{' => p += 1,
            '}' => p -= 1,
            _ if p == 0 => {
                if c == '>' {
                    return Some((i, ">"));
                }
                if let Some(r) = RELATIONS.iter().find(|r| s[i..].starts_with(**r)) {
                    return Some((i, r));
                }
            }
            _ => {}
        }
    }
    None
}

/// Termes d'un membre, chacun avec son signe : `2x-3y` → `("", "2x"), ("-", "3y")`.
pub(super) fn termes(s: &str) -> Vec<(&str, &str)> {
    let (mut r, mut p, mut d, mut signe) = (Vec::new(), 0, 0, "");
    for (i, c) in s.char_indices() {
        match c {
            '{' | '(' | '[' => p += 1,
            '}' | ')' | ']' => p -= 1,
            '+' | '-' if p == 0 && !s[..i].trim_end().ends_with(['^', '_']) => {
                if !s[d..i].trim().is_empty() {
                    r.push((signe, s[d..i].trim()));
                }
                signe = &s[i..=i];
                d = i + 1;
            }
            _ => {}
        }
    }
    if !s[d..].trim().is_empty() {
        r.push((signe, s[d..].trim()));
    }
    r
}

/// `\systeme{2x+y=5, x-3z=1}` : les inconnues s'alignent en colonnes, comme avec le paquet `systeme`.
pub(super) fn systeme(x: &str) -> String {
    let lignes: Vec<&str> = decoupe(x, "\\\\").into_iter().flat_map(|l| decoupe(l, ",")).map(str::trim).filter(|l| !l.is_empty()).collect();
    let simple = || {
        let l: Vec<String> = lignes.iter().map(|l| relation(l).map_or_else(|| (*l).to_string(), |(i, _)| format!("{}&{}", &l[..i], &l[i..]))).collect();
        format!("\\left\\{{\\begin{{aligned}}{}\\end{{aligned}}\\right.", l.join("\\\\"))
    };
    let mut inconnues: Vec<&str> = Vec::new();
    let mut tout = Vec::new();
    for l in &lignes {
        let Some((i, r)) = relation(l) else { return simple() };
        let t = termes(&l[..i]);
        let mut ligne = Vec::new();
        for (s, t) in t {
            // Un terme linéaire finit par son inconnue, avec un indice au besoin.
            let base = t.rfind('_').filter(|k| *k > 0).unwrap_or(t.len());
            let Some(k) = t[..base].char_indices().next_back().filter(|(_, c)| c.is_ascii_alphabetic()).map(|(k, _)| k) else { return simple() };
            let v = &t[k..];
            if t[..k].contains("\\") && t[..k].rfind('\\').is_some_and(|b| t[b + 1..k].bytes().all(|c| c.is_ascii_alphabetic())) || ligne.iter().any(|(_, _, w)| *w == v) {
                return simple(); // `\sin x`, `\alpha`, ou deux fois la même inconnue
            }
            if !inconnues.contains(&v) {
                inconnues.push(v);
            }
            ligne.push((s, t, v));
        }
        tout.push((ligne, r, l[i + r.len()..].trim()));
    }
    if inconnues.len() < 2 || lignes.len() < 2 {
        return simple();
    }
    inconnues.sort_unstable();
    let l: Vec<String> = tout
        .iter()
        .map(|(ligne, r, d)| {
            let mut premier = true;
            let mut o: Vec<String> = Vec::new();
            for (c, v) in inconnues.iter().enumerate() {
                let terme = ligne.iter().find(|x| x.2 == *v);
                let (s, t) = terme.map_or(("", ""), |x| (x.0, x.1));
                let s = if premier && s == "+" { "" } else { s };
                if c == 0 {
                    o.push(format!("{s}{t}"));
                } else {
                    o.push(if premier || t.is_empty() { String::new() } else { format!("{{}}{}{{}}", if s.is_empty() { "+" } else { s }) });
                    o.push(if premier { format!("{s}{t}") } else { t.to_string() });
                }
                premier &= terme.is_none();
            }
            format!("{} & {{}}{r}{{}} & {d}", o.join(" & "))
        })
        .collect();
    format!("\\left\\{{\\begin{{alignedat}}{{{}}}{}\\end{{alignedat}}\\right.", inconnues.len() + 1, l.join("\\\\"))
}

/* ── Divisions posées, à la française ───────────────────────────────────── */
