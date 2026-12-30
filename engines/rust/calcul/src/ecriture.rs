//! Écrire une expression : en LaTeX pour l'élève, en texte relisible par le calcul, et dans le langage des figures.
use crate::expr::*;
use crate::nombre::{Ent, Q};
use E::*;

/// Termes dans l'ordre où on les écrit : les plus grandes puissances d'abord, et 1 − x plutôt que −x + 1.
fn ordonne(l: &[E]) -> Vec<E> {
    // Une constante s'écrit nombre d'abord : 3 + √5.
    let mut t: Vec<E> = if l.iter().all(E::constante) { l.to_vec() } else { l.iter().rev().cloned().collect() };
    // Plusieurs lettres : par degré, puis dans l'ordre alphabétique, comme x² − xy + y².
    let mut noms: Vec<_> = l.iter().flat_map(E::variables).collect(); noms.sort(); noms.dedup();
    let degre = |e: &E| -> Option<Vec<Q>> { let mut d = vec![Q::ent(0); noms.len()]; for f in e.facteurs() { let (b, k) = f.base_exposant(); if let V(s) = &b { d[noms.binary_search(s).ok()?] = k.rationnel()?.clone(); } else if !f.constante() { return None; } } Some(d) };
    if noms.len() > 1 && t.iter().all(|e| degre(e).is_some()) { t.sort_by_cached_key(|e| { let d = degre(e).unwrap_or_default(); std::cmp::Reverse((d.iter().fold(Q::ent(0), |s, x| s.plus(x)), d)) }); } if moins_devant(&t[0]) && let Some(i) = t.iter().position(|x| !moins_devant(x)) && (t.len() == 2 || !t[0].a(&|e| matches!(e, V(_)))) { let x = t.remove(i); t.insert(0, x); }
    t
}
fn moins_devant(e: &E) -> bool { match e.coef().0 { N(q) => q.negatif(), R(x) => x < 0.0, _ => false } }
/// Dénominateur commun à tous les termes d'une constante : (3 + √5)/2.
fn sur_commun(l: &[E]) -> Option<(E, Q)> { let d = l[0].coef().0.rationnel()?.d.clone(); if d.est_un() || !l.iter().all(|t| t.constante() && t.coef().0.rationnel().is_some_and(|q| q.d == d)) { return None; } let d = Q { n: d, d: Ent::from(1) }; Some((somme(l.iter().map(|t| fois(&N(d.clone()), t)).collect()), d)) }
/// Numérateur et dénominateur, pour l'écriture en fraction.
fn etages(e: &E) -> (Vec<E>, Vec<E>) {
    let (mut a, mut b) = (vec![], vec![]);
    for f in e.facteurs() { match &f {
        N(q) if !q.est_entier() => { let x = Q { n: q.n.clone(), d: Ent::from(1) }; if !x.est_un() { a.push(N(x)); } b.push(N(Q { n: q.d.clone(), d: Ent::from(1) })); }
        Pui(p) if moins_devant(&p.1) && (p.0 != Exp || p.1.numerique()) => b.push(puissance(&p.0, &oppose(&p.1))),
        _ => a.push(f) } }
    (a, b)
}
pub fn decimal(x: f64, chiffres: usize) -> String {
    if x.is_nan() { return "?".into(); } if x.is_infinite() { return if x > 0.0 { "inf".into() } else { "-inf".into() }; } if x == 0.0 { return "0".into(); }
    let e = x.abs().log10().floor() as i32;
    if !(-5..15).contains(&e) { let s = format!("{:.*e}", chiffres - 1, x); let (m, p) = s.split_once('e').unwrap(); return format!("{}*10^({p})", taille(m)); }
    taille(&format!("{:.*}", (chiffres as i32 - 1 - e).max(0) as usize, x))
}
fn taille(s: &str) -> String { let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { s }; if s == "-0" { "0".into() } else { s.into() } }
fn reel_latex(x: f64) -> String { let d = decimal(x, 6); if let Some((m, p)) = d.split_once("*10^(") { return format!("{} \\times 10^{{{}}}", m.replace('.', "{,}"), p.trim_end_matches(')')); } d.replace("-inf", "-\\infty").replace("inf", "+\\infty").replace('.', "{,}") }
fn milliers(q: &Ent) -> String { let s = q.to_string(); let (g, c) = s.strip_prefix('-').map_or(("", &*s), |c| ("-", c)); if c.len() < 5 { return s; } let mut r = String::new(); for (i, x) in c.chars().enumerate() { if i > 0 && (c.len() - i) % 3 == 0 { r.push_str("\\,"); } r.push(x); } format!("{g}{r}") }
fn nom_latex(f: Nom) -> &'static str { match f { Nom::Sin => "\\sin", Nom::Cos => "\\cos", Nom::Tan => "\\tan", Nom::Asin => "\\arcsin", Nom::Acos => "\\arccos", Nom::Atan => "\\arctan", Nom::Sinh => "\\sinh", Nom::Cosh => "\\cosh", Nom::Tanh => "\\tanh", Nom::Ln => "\\ln", Nom::Abs => "abs", Nom::Signe => "\\operatorname{sgn}", Nom::Entiere => "floor" } }
fn nom_texte(f: Nom) -> &'static str { match f { Nom::Sin => "sin", Nom::Cos => "cos", Nom::Tan => "tan", Nom::Asin => "arcsin", Nom::Acos => "arccos", Nom::Atan => "arctan", Nom::Sinh => "sinh", Nom::Cosh => "cosh", Nom::Tanh => "tanh", Nom::Ln => "ln", Nom::Abs => "abs", Nom::Signe => "signe", Nom::Entiere => "floor" } }
fn entoure(s: &str) -> String { if s.contains("\\frac") || s.contains("\\sqrt[") { format!("\\left({s}\\right)") } else { format!("({s})") } }
fn lettre(s: &str) -> String {
    let (s, p) = s.find('\'').map_or((s, ""), |i| (&s[..i], &s[i..]));
    const G: &[&str] = &["alpha", "beta", "gamma", "delta", "theta", "lambda", "mu", "nu", "rho", "sigma", "tau", "psi", "omega"];
    let r = if G.contains(&s) { format!("\\{s}") } else if s == "phi" { "\\varphi".into() } else if s == "epsilon" { "\\varepsilon".into() } else if s.chars().count() > 1 { let k = s.chars().next().unwrap().len_utf8(); format!("{}_{{{}}}", &s[..k], &s[k..]) } else { s.into() };
    format!("{r}{p}")
}
fn suite(l: &[E], seul: bool) -> String {
    if l.is_empty() { return "1".into(); }
    let mut r = String::new();
    for (i, f) in l.iter().enumerate() {
        let s = latex(f); let s = if matches!(f, Som(_)) && (l.len() > 1 || !seul) { entoure(&s) } else { s };
        // Deux nombres qui se touchent se lisent comme un seul : un point les sépare.
        if i > 0 && s.starts_with(|c: char| c.is_ascii_digit()) { r.push_str(" \\cdot "); } else if i > 0 && r.ends_with(|c: char| c.is_ascii_alphabetic()) && s.starts_with(|c: char| c.is_ascii_alphabetic()) && r.contains('\\') && r.rsplit('\\').next().is_some_and(|m| m.chars().all(|c| c.is_ascii_alphabetic())) { r.push(' '); } else if i > 0 && matches!(f, F(..)) && !r.ends_with(' ') { r.push_str("\\,"); }
        r.push_str(&s);
    }
    r
}
/// Facteurs dans l'ordre de l'usage : nombres, radicaux, lettres, sommes, puis exponentielles et fonctions.
fn range(l: Vec<E>) -> Vec<E> { let g = |e: &E| match e { N(_) | R(_) => 0, I => 3, Pi => 2, _ if e.constante() => 1, V(_) => 4, Pui(p) if matches!(p.0, V(_)) => 4, Som(_) => 5, Pui(p) if p.0 == Exp => 6, Pui(p) if matches!(p.0, Som(_)) => 5, _ => 7 }; let mut l = l; l.sort_by_key(g); l }
pub fn latex(e: &E) -> String {
    match e {
        N(q) => if q.est_entier() { milliers(&q.n) } else { format!("{}\\frac{{{}}}{{{}}}", if q.negatif() { "-" } else { "" }, milliers(&q.n.abs()), milliers(&q.d)) },
        R(x) => reel_latex(*x), I => "i".into(), Pi => "\\pi".into(), Exp => "e".into(), V(s) => lettre(s), Inf(p) => if *p { "+\\infty" } else { "-\\infty" }.into(),
        Som(l) => { if let Some((a, d)) = sur_commun(l) { return format!("\\frac{{{}}}{{{}}}", latex(&a), milliers(&d.n)); } let mut r = String::new(); for (i, t) in ordonne(l).iter().enumerate() { let s = latex(t); if i > 0 && !s.starts_with('-') { r.push('+'); } r.push_str(&s); } r }
        Pro(l) => {
            if moins_devant(e) { let (k, _) = e.coef(); let mut f: Vec<E> = l[1..].to_vec(); let k = oppose(&k); if !k.est_un() { f.insert(0, k); } let r = if f.len() == 1 { let s = latex(&f[0]); if matches!(f[0], Som(_)) { entoure(&s) } else { s } } else { latex(&Pro(f.into())) }; return format!("-{r}"); }
            let (a, b) = etages(e); if b.is_empty() { return suite(&range(a), false); } format!("\\frac{{{}}}{{{}}}", suite(&range(a), true), suite(&range(b), true))
        }
        Pui(p) => {
            if moins_devant(&p.1) && (p.0 != Exp || p.1.numerique()) { return format!("\\frac{{1}}{{{}}}", latex(&puissance(&p.0, &oppose(&p.1)))); }
            if let N(k) = &p.1 && !k.est_entier() && k.d.en_i64().is_some_and(|d| d < 10) { let b = latex(&if k.n.est_un() { p.0.clone() } else { puissance(&p.0, &N(Q { n: k.n.clone(), d: Ent::from(1) })) }); return if k.d == Ent::from(2) { format!("\\sqrt{{{b}}}") } else { format!("\\sqrt[{}]{{{b}}}", k.d) }; }
            let k = latex(&p.1);
            match &p.0 { F(f, u) if !matches!(f, Nom::Abs | Nom::Entiere) && p.1.entier().is_some() => format!("{}^{{{k}}}{}", nom_latex(*f), entoure(&latex(u))), b => { let s = latex(b); let s = if matches!(b, Som(_) | Pro(_) | Pui(_)) || matches!(b, N(q) if q.negatif() || !q.est_entier()) { entoure(&s) } else { s }; format!("{s}^{{{k}}}") } }
        }
        F(Nom::Abs, u) => format!("\\left|{}\\right|", latex(u)), F(Nom::Entiere, u) => format!("\\left\\lfloor {}\\right\\rfloor", latex(u)),
        F(f, u) => format!("{}{}", nom_latex(*f), entoure(&latex(u))),
    }
}
/// Texte relisible par `lecture::lit`.
pub fn texte(e: &E) -> String {
    let p = |e: &E| { let s = texte(e); if matches!(e, Som(_) | Pro(_) | Pui(_)) || s.starts_with('-') || s.contains('/') { format!("({s})") } else { s } };
    let d = |e: &E| if matches!(e, Pui(x) if x.1.signe() == Some(1)) { texte(e) } else { p(e) };
    let f = |e: &E| { let s = texte(e); if matches!(e, Som(_)) || s.starts_with('-') { format!("({s})") } else { s } };
    match e {
        N(q) => if q.est_entier() { q.n.to_string() } else { format!("{}/{}", q.n, q.d) }, R(x) => decimal(*x, 15), I => "i".into(), Pi => "pi".into(), Exp => "e".into(), V(s) => s.to_string(), Inf(p) => if *p { "inf" } else { "-inf" }.into(),
        Som(l) => { if let Some((a, d)) = sur_commun(l) { return format!("({})/{}", texte(&a), d.n); } let mut r = String::new(); for (i, t) in ordonne(l).iter().enumerate() { let s = texte(t); if i > 0 { r.push_str(if s.starts_with('-') { " - " } else { " + " }); r.push_str(s.strip_prefix('-').unwrap_or(&s)); } else { r.push_str(&s); } } r }
        Pro(l) => {
            if moins_devant(e) { let k = oppose(&l[0]); let mut r = l[1..].to_vec(); if !k.est_un() { r.insert(0, k); } return format!("-{}", if r.len() == 1 { f(&r[0]) } else { texte(&Pro(r.into())) }); }
            let (a, b) = etages(e); let j = |l: Vec<E>| range(l).iter().map(f).collect::<Vec<_>>().join("*"); let h = if a.is_empty() { "1".into() } else { j(a) };
            if b.is_empty() { h } else { let n = b.len(); let s = if n == 1 { d(&b[0]) } else { format!("({})", j(b)) }; format!("{h}/{s}") }
        }
        Pui(x) => if x.1 == q(1, 2) { format!("sqrt({})", texte(&x.0)) } else if x.1 == n(-1) { format!("1/{}", d(&x.0)) } else { format!("{}^{}", p(&x.0), p(&x.1)) },
        F(g, u) => format!("{}({})", nom_texte(*g), texte(u)),
    }
}
/// Dans le langage des figures, lisible aussi par LaTeX : `\x`, sinus en degrés d'où `deg`, nombres à quinze chiffres.
pub fn figure(e: &E) -> String {
    let nb = |x: f64| if x < 0.0 { format!("({x})") } else { format!("{x}") };
    match e {
        N(_) | R(_) => nb(e.evalue(&|_| None)), Pi => nb(std::f64::consts::PI), Exp => nb(std::f64::consts::E), I => "(0/0)".into(), V(s) => format!("\\{s}"), Inf(p) => if *p { "1e300" } else { "(-1e300)" }.into(),
        _ if e.constante() && !e.complexe() => nb(e.evalue(&|_| None)),
        Som(l) => format!("({})", l.iter().map(figure).collect::<Vec<_>>().join("+")),
        Pro(l) => format!("({})", l.iter().map(|f| match f { Pui(p) if p.1 == n(-1) => format!("1/{}", figure(&p.0)), f => figure(f) }).collect::<Vec<_>>().join("*")),
        Pui(p) => { let b = figure(&p.0); if p.0 == Exp { return format!("exp({})", figure(&p.1)); }
            match &p.1 { N(k) if *k == Q::frac(1, 2) => format!("sqrt({b})"), N(k) if *k == Q::ent(-1) => format!("(1/{b})"), N(k) if *k == Q::frac(-1, 2) => format!("(1/sqrt({b}))"),
                N(k) if !k.est_entier() && !k.d.pair() => { let r = format!("(abs({b})^({}))", k.en_f64()); if k.n.pair() { r } else { format!("(sign({b})*{r})") } }
                k => format!("({b}^{})", figure(k)) } }
        F(f, u) => { let u = figure(u); match f { Nom::Sin => format!("sin(deg({u}))"), Nom::Cos => format!("cos(deg({u}))"), Nom::Tan => format!("tan(deg({u}))"), Nom::Asin => format!("rad(asin({u}))"), Nom::Acos => format!("rad(acos({u}))"), Nom::Atan => format!("rad(atan({u}))"), Nom::Sinh => format!("sinh({u})"), Nom::Cosh => format!("cosh({u})"), Nom::Tanh => format!("tanh({u})"), Nom::Ln => format!("ln({u})"), Nom::Abs => format!("abs({u})"), Nom::Signe => format!("sign({u})"), Nom::Entiere => format!("floor({u})") } }
    }
}
