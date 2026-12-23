//! Tableaux : `array`, `tabular`, filets, colonnes, environnements d'`amsmath`.

use super::*;

pub(super) fn environnement(s: &str, i: usize) -> Option<(String, usize)> {
    let (nom, mut j) = arg(s, i)?;
    if !ENVIRONNEMENTS.contains(&nom) {
        return None;
    }
    // Fin de cet environnement, en sautant ceux du même nom qu'il contient.
    let (ouvre, ferme) = (format!("\\begin{{{nom}}}"), format!("\\end{{{nom}}}"));
    let (mut p, mut k) = (1, j);
    let fin = loop {
        let f = s[k..].find(&ferme)? + k;
        p += s[k..f].matches(&ouvre).count();
        p -= 1;
        k = f + ferme.len();
        if p == 0 {
            break f;
        }
    };
    let env = |n: &str, c: &str| Some((format!("\\begin{{{n}}}{c}\\end{{{n}}}"), k));
    match nom {
        "array" => {
            let (pos, a) = opt(s, j);
            let (spec, a) = arg(s, a)?;
            let (net, corps) = (colonnes(spec), &s[a..fin]);
            let neuf = lignes_de_tableau(corps, net.chars().filter(|c| c.is_alphabetic()).count());
            if net == spec.replace(' ', "") && neuf == corps {
                return None;
            }
            Some((format!("\\begin{{array}}{}{{{net}}}{neuf}\\end{{array}}", pos.map(|p| format!("[{p}]")).unwrap_or_default()), k))
        }
        "tabular" => {
            j = opt(s, j).1;
            let (spec, a) = arg(s, j)?;
            let net = colonnes(spec);
            let corps = lignes_de_tableau(&s[a..fin], net.chars().filter(|c| c.is_alphabetic()).count());
            env("array", &format!("{{{net}}}{}", cellules(&corps, |_, x| texte(x))))
        }
        "cases*" | "dcases*" => env(nom.trim_end_matches('*'), &cellules(&s[j..fin], |c, x| if c == 1 { texte(x) } else { x.to_string() })),
        "multline" | "multline*" => env("gathered", &s[j..fin]),
        "flalign" | "flalign*" => env("aligned", s[j..fin].trim().trim_end_matches('&')),
        _ => {
            // eqnarray : `a &=& b` devient `a &= b`.
            let l: Vec<String> = decoupe(&s[j..fin], "\\\\").iter().map(|l| decoupe(l, "&").iter().enumerate().map(|(c, x)| if c == 1 { format!("&{x}") } else { (*x).to_string() }).collect()).collect();
            env("aligned", &l.join("\\\\"))
        }
    }
}

/// Cellule de texte ; vide ou déjà réduite à un filet, elle ne change pas.
pub(super) fn texte(x: &str) -> String {
    let t = x.trim();
    let (mut tete, mut reste) = (String::new(), t);
    while let Some((f, r)) = ["\\hline", "\\hdashline"].iter().find_map(|f| reste.strip_prefix(f).map(|r| (f, r))) {
        tete.push_str(f);
        tete.push(' ');
        reste = r.trim_start();
    }
    if reste.is_empty() { tete } else { format!("{tete}\\text{{{reste}}}") }
}

pub(super) fn cellules(corps: &str, f: impl Fn(usize, &str) -> String) -> String {
    decoupe(corps, "\\\\")
        .iter()
        .map(|l| {
            // `\\[4pt]` : l'espacement appartient à la ligne précédente.
            let (o, d) = opt(l, 0);
            let tete = o.filter(|o| o.ends_with("pt") || o.ends_with("em") || o.ends_with("mm") || o.ends_with("ex")).map(|o| format!("[{o}]"));
            let l = if tete.is_some() { &l[d..] } else { l };
            format!("{}{}", tete.unwrap_or_default(), decoupe(l, "&").iter().enumerate().map(|(c, x)| f(c, x)).collect::<Vec<_>>().join(" & "))
        })
        .collect::<Vec<_>>()
        .join("\\\\")
}

/// Colonnes d'un tableau réduites à `l c r | :` : `*{3}{c}` se développe, `p{3cm}` devient `l`.
pub(super) fn colonnes(spec: &str) -> String {
    let (b, mut r, mut i) = (spec.as_bytes(), String::new(), 0);
    while i < b.len() {
        match b[i] {
            c @ (b'l' | b'c' | b'r' | b'|' | b':') => r.push(char::from(c)),
            b'S' => r.push('r'),
            b'X' | b'L' => r.push('l'),
            b'C' => r.push('c'),
            b'*' => {
                if let Some((n, f)) = arg(spec, i + 1)
                    && let Some((x, f)) = arg(spec, f)
                {
                    r.push_str(&colonnes(x).repeat(n.trim().parse::<usize>().unwrap_or(1).min(40)));
                    i = f;
                    continue;
                }
            }
            c @ (b'p' | b'm' | b'b' | b'@' | b'!' | b'>' | b'<') => {
                if b"pmb".contains(&c) {
                    r.push('l');
                }
                if let Some((_, f)) = arg(spec, i + 1) {
                    i = f;
                    continue;
                }
            }
            _ => {}
        }
        i += 1;
    }
    r
}

/// Filets de `booktabs`, `\cline`, `\multicolumn` : ce que KaTeX sait dessiner s'en approche au mieux.
pub(super) fn lignes_de_tableau(corps: &str, n: usize) -> String {
    let mut out = String::with_capacity(corps.len());
    let mut i = 0;
    while let Some(k) = corps[i..].find('\\').map(|k| k + i) {
        out.push_str(&corps[i..k]);
        let Some(c) = commande(corps, k) else {
            let fin = k + 1 + corps[k + 1..].chars().next().map_or(0, char::len_utf8);
            out.push_str(&corps[k..fin]);
            i = fin;
            continue;
        };
        let a = k + 1 + c.len();
        let fini = match c {
            "toprule" | "midrule" | "bottomrule" => Some(("\\hline ".to_string(), opt(corps, a).1)),
            "cline" | "cmidrule" | "cdashline" => arg(corps, opt(corps, a).1).map(|(x, f)| {
                let entier = x.trim().split_once('-').is_some_and(|(d, e)| d.trim() == "1" && e.trim().parse() == Ok(n));
                (String::from(match (entier, c) { (true, "cdashline") => "\\hdashline ", (true, _) => "\\hline ", _ => "" }), f)
            }),
            "multicolumn" => (|| {
                let (k, f) = arg(corps, a)?;
                let (_, f) = arg(corps, f)?;
                let (x, f) = arg(corps, f)?;
                Some((format!("{x}{}", " & ".repeat(k.trim().parse::<usize>().ok()?.clamp(1, 40) - 1)), f))
            })(),
            _ => None,
        };
        let (t, f) = fini.unwrap_or_else(|| (corps[k..a].to_string(), a));
        out.push_str(&t);
        i = f;
    }
    out.push_str(&corps[i..]);
    out
}

/* ── Nombres et unités ──────────────────────────────────────────────────── */
