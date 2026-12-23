//! Divisions posées : entiers (`xlop`) et polynômes (`polynom`).

use super::*;

/// À gauche les restes, à droite le diviseur puis le quotient sous son filet ; le trait vertical
/// se compose ligne par ligne, sur toute la hauteur.
pub(super) fn potence(gauche: &[String], diviseur: &str, quotient: &str) -> String {
    const BARRE: &str = "\\;\\smash{\\rule[-.62em]{.045em}{1.72em}}\\;\\,";
    let l: Vec<String> = gauche
        .iter()
        .enumerate()
        .map(|(i, g)| match i {
            0 => format!("{g}&{BARRE}{diviseur}"),
            1 => format!("{g}&{BARRE}\\overline{{\\,{quotient}\\,}}"),
            _ => format!("{g}&{BARRE}"),
        })
        .collect();
    format!("\\begin{{alignedat}}{{14}}{}\\end{{alignedat}}", l.join("\\\\"))
}

/// `\opdiv{745}{6}` : les restes successifs à gauche, le quotient sous le diviseur.
pub(super) fn division_entiers(a: &str, b: &str) -> Option<String> {
    let (n, d): (u64, u64) = (a.trim().parse().ok()?, b.trim().parse().ok()?);
    if d == 0 {
        return None;
    }
    let ch = n.to_string();
    let (mut r, mut l, mut commence) = (0u64, vec![ch.clone()], false);
    for (i, c) in ch.bytes().enumerate() {
        r = r * 10 + u64::from(c - b'0');
        if r < d && !commence {
            continue;
        }
        if commence {
            // On abaisse un chiffre : le reste précédent le prend à sa droite.
            *l.last_mut()? = decale(&r.to_string(), i + 1, ch.len());
        }
        commence = true;
        r %= d;
        l.push(decale(&r.to_string(), i + 1, ch.len()));
    }
    if !commence {
        l.push(decale(&r.to_string(), ch.len(), ch.len()));
    }
    Some(potence(&l, b.trim(), &(n / d).to_string()))
}
/// Cale à droite un nombre pour que son dernier chiffre tombe sous le rang `fin` des `n` chiffres.
pub(super) fn decale(x: &str, fin: usize, n: usize) -> String {
    if fin < n { format!("{x}\\phantom{{{}}}", "0".repeat(n - fin)) } else { x.to_string() }
}

pub(super) fn pgcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs().max(1) } else { pgcd(b, a % b) }
}
#[derive(Clone, Copy, PartialEq)]
pub(super) struct Frac(pub(super) i128, pub(super) i128);
impl Frac {
    fn new(a: i128, b: i128) -> Self {
        let g = pgcd(a, b) * b.signum();
        Self(a / g, b / g)
    }
    fn moins_fois(self, q: Self, d: Self) -> Option<Self> {
        let (n, m) = (q.0.checked_mul(d.0)?, q.1.checked_mul(d.1)?);
        Some(Self::new(self.0.checked_mul(m)?.checked_sub(n.checked_mul(self.1)?)?, self.1.checked_mul(m)?))
    }
}

/// Polynôme à coefficients entiers ou fractionnaires, du degré 0 au plus haut ; sa variable.
pub(super) fn polynome(s: &str) -> Option<(Vec<Frac>, char)> {
    let mut var = None;
    let mut p = vec![Frac(0, 1); 1];
    for (signe, t) in termes(s) {
        let (c, d) = match t.find(|c: char| c.is_ascii_alphabetic()) {
            None => (t, 0),
            Some(k) if !t[..k].contains('\\') => {
                let v = t[k..].chars().next()?;
                if *var.get_or_insert(v) != v {
                    return None;
                }
                let e = t[k + 1..].trim();
                (t[..k].trim(), if e.is_empty() { 1 } else { e.strip_prefix('^')?.trim_matches(['{', '}', ' ']).parse::<usize>().ok()? })
            }
            Some(_) => return None,
        };
        if d > 12 {
            return None;
        }
        let (a, b) = c.split_once('/').unwrap_or((c, "1"));
        let n: i128 = if a.is_empty() { 1 } else { a.trim().parse().ok()? };
        let m: i128 = b.trim().parse().ok().filter(|m| *m != 0)?;
        let f = Frac::new(if signe == "-" { -n } else { n }, m);
        if p.len() <= d {
            p.resize(d + 1, Frac(0, 1));
        }
        p[d] = Frac::new(p[d].0 * f.1 + f.0 * p[d].1, p[d].1 * f.1);
    }
    while p.len() > 1 && p.last() == Some(&Frac(0, 1)) {
        p.pop();
    }
    Some((p, var.unwrap_or('x')))
}

pub(super) fn terme(c: Frac, d: usize, v: char, tete: bool) -> String {
    let s = if c.0 < 0 { "-" } else if tete { "" } else { "+" };
    let n = c.0.abs();
    let k = if c.1 == 1 { if n == 1 && d > 0 { String::new() } else { n.to_string() } } else { format!("\\tfrac{{{n}}}{{{}}}", c.1) };
    let x = match d {
        0 => String::new(),
        1 => v.to_string(),
        _ => format!("{v}^{{{d}}}"),
    };
    if tete { format!("{s}{k}{x}") } else { format!("{{}}{s}{k}{x}") }
}
pub(super) fn ecrit(p: &[Frac], v: char) -> String {
    let l: Vec<String> = p.iter().enumerate().rev().filter(|(_, c)| c.0 != 0).enumerate().map(|(i, (d, c))| terme(*c, d, v, i == 0)).collect();
    if l.is_empty() { "0".into() } else { l.concat() }
}

/// `\polylongdiv{x^3-2x+1}{x-1}` : la division euclidienne, posée et calculée, un degré par colonne.
pub(super) fn division_polynomes(a: &str, b: &str) -> Option<String> {
    let ((mut r, v), (d, w)) = (polynome(a)?, polynome(b)?);
    if d == [Frac(0, 1)] || (v != w && r.len() > 1 && d.len() > 1) {
        return None;
    }
    let v = if d.len() > 1 { w } else { v };
    let n = r.len();
    // Une ligne : les coefficients d'un polynôme (et ses parenthèses s'il est retranché), rangés par degré.
    let ligne = |p: &[Frac], bas: usize, moins: bool| {
        let haut = p.iter().rposition(|c| c.0 != 0).unwrap_or(0);
        let c: Vec<String> = (0..n)
            .rev()
            .map(|k| {
                let c = p.get(k).copied().unwrap_or(Frac(0, 1));
                let t = if k > haut || (c.0 == 0 && !(haut == 0 && k == 0 && p.iter().all(|c| c.0 == 0))) { String::new() } else { terme(c, k, v, k == haut) };
                match (moins, k == haut, k == bas) {
                    (true, true, true) => format!("-({t})"),
                    (true, true, false) => format!("-({t}"),
                    (true, false, true) => format!("{t})"),
                    _ => t,
                }
            })
            .collect();
        c.join("&")
    };
    let mut l = vec![ligne(&r, 0, false)];
    let mut q = vec![Frac(0, 1); n.saturating_sub(d.len()) + 1];
    let tete = *d.last()?;
    while r.len() >= d.len() && r != [Frac(0, 1)] {
        let k = r.len() - d.len();
        let c = r[r.len() - 1];
        let c = Frac::new(c.0.checked_mul(tete.1)?, c.1.checked_mul(tete.0)?);
        q[k] = c;
        let mut m = vec![Frac(0, 1); k];
        for x in &d {
            m.push(Frac(0, 1).moins_fois(Frac(-c.0, c.1), *x)?);
        }
        let bas = m.iter().position(|c| c.0 != 0).unwrap_or(0);
        l.push(ligne(&m, bas, true));
        for (j, x) in d.iter().enumerate() {
            r[k + j] = r[k + j].moins_fois(c, *x)?;
        }
        while r.len() > 1 && r.last() == Some(&Frac(0, 1)) {
            r.pop();
        }
        l.push(ligne(&r, 0, false));
    }
    let gauche: Vec<String> = l.iter().map(|l| l.replace('&', "&&")).collect();
    Some(potence(&gauche, &ecrit(&d, v), &ecrit(&q, v)))
}
