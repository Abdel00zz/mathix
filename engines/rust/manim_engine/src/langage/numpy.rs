//! numpy, `math`, `cmath`, `random` et `statistics`, écrits en Rust sur les tableaux de `tableau.rs`.
use super::hasard;
use super::interprete::{Args, Machine, Res};
use super::python::{du, natives};
use super::tableau::{self, CASES_MAX, Forme, Tableau, Type};
use super::valeurs::{Native, Valeur, calcule, entier, liste, produit, texte, tuple, vecteur};
use crate::scene::geometrie as geo;
use calcul::nombre::Ent as Entier;
use std::f64::consts::{E, PI, TAU};
use std::rc::Rc;

fn reel(x: f64) -> Res<Valeur> { Ok(Valeur::Reel(x)) }
/// Arrondi comme en Python : le réel le plus proche du nombre écrit avec `d` décimales.
pub fn arrondi_juste(x: f64, d: i32) -> f64 { if !x.is_finite() { return x; } if d >= 0 { return if d > 17 { x } else { format!("{x:.*}", d as usize).parse().unwrap_or(x) }; } let k = 10f64.powi(-d); (x / k).round_ties_even() * k }
fn gamma(x: f64) -> f64 { if x < 0.5 { return PI / ((PI * x).sin() * gamma(1.0 - x)); } if x.fract() == 0.0 && x < 20.0 { return (1..x as u64).product::<u64>() as f64; } let x = x - 1.0; let c = [676.520_368_121_885_1, -1_259.139_216_722_402_8, 771.323_428_777_653_1, -176.615_029_162_140_6, 12.507_343_278_686_905, -0.138_571_095_265_720_12, 9.984_369_578_019_572e-6, 1.505_632_735_149_311_6e-7]; let t = x + 7.5; TAU.sqrt() * t.powf(x + 0.5) * (-t).exp() * c.iter().enumerate().fold(0.999_999_999_999_809_9, |s, (i, c)| s + c / (x + i as f64 + 1.0)) }
/// Fonction d'erreur, par sa série près de zéro et une fraction continue plus loin.
fn erf(x: f64) -> f64 {
    let a = x.abs();
    if a < 2.5 { let (mut s, mut t, mut n) = (a, a, 0.0); while f64::abs(t) > 1e-17 * s && n < 200.0 { n += 1.0; t *= -a * a / n; s += t / (2.0 * n + 1.0); } return x.signum() * s * 2.0 / PI.sqrt(); }
    let mut f = 0.0;
    for k in (1..60).rev() { f = f64::from(k) / 2.0 / (a + f); }
    x.signum() * (1.0 - (-a * a).exp() / PI.sqrt() / (a + f))
}

/// Applique une fonction à un nombre, ou à chaque terme d'un tableau.
pub fn partout(m: &mut Machine, v: &Valeur, f: impl Fn(f64) -> f64) -> Res<Valeur> {
    if let Some(x) = v.nombre() && !matches!(v, Valeur::Tableau(t) if t.forme.rang() > 0) { return reel(f(x)); }
    let Some(t) = tableau::tableau(v).filter(|t| t.genre != Type::Complexe) else { return m.faute(format!("Un nombre est attendu, pas {}.", v.genre())) };
    m.pas(t.forme.nb() as u64 / 8)?;
    Ok(Valeur::Tableau(Tableau::new(t.forme, Type::Reel, t.nombres().into_iter().map(f).collect())))
}
type C = (f64, f64);
pub fn sur_complexe(n: &str, (x, y): C) -> Option<C> {
    let par = |a: C, b: C| tableau::complexe("*", a, b).and_then(Result::ok);
    let sur = |a: C, b: C| tableau::complexe("/", a, b).and_then(Result::ok);
    let e = x.exp();
    Some(match n {
        "exp" => (e * y.cos(), e * y.sin()), "log" => (x.hypot(y).ln(), y.atan2(x)), "sin" => (x.sin() * y.cosh(), x.cos() * y.sinh()), "cos" => (x.cos() * y.cosh(), -x.sin() * y.sinh()),
        "sinh" => (x.sinh() * y.cos(), x.cosh() * y.sin()), "cosh" => (x.cosh() * y.cos(), x.sinh() * y.sin()),
        "tan" => sur(sur_complexe("sin", (x, y))?, sur_complexe("cos", (x, y))?)?, "tanh" => sur(sur_complexe("sinh", (x, y))?, sur_complexe("cosh", (x, y))?)?,
        "sqrt" => { let r = x.hypot(y); let a = ((r + x) / 2.0).max(0.0).sqrt(); (a, ((r - x) / 2.0).max(0.0).sqrt() * if y < 0.0 { -1.0 } else { 1.0 }) }
        "square" => par((x, y), (x, y))?, "conjugate" => (x, -y),
        _ => return None,
    })
}
/// Ces fonctions laissent entier un nombre entier.
pub fn garde_entier(n: &str) -> bool { matches!(n, "abs" | "absolute" | "square" | "sign") }
/// Fonction d'un nombre, réel, complexe ou en tableau.
fn elementaire(m: &mut Machine, a: &mut Args, n: &'static str, f: fn(f64) -> f64) -> Res<Valeur> {
    let v = du(m, a, "x")?;
    a.nomme("dtype");
    let inconnu = |m: &Machine| m.faute(format!("« {n} » n'est pas prévu pour un complexe."));
    if let Valeur::Complexe(x, y) = v { return if matches!(n, "abs" | "absolute") { reel(x.hypot(y)) } else { match sur_complexe(n, (x, y)) { Some(r) => Ok(Valeur::Complexe(r.0, r.1)), None => inconnu(m) } }; }
    if let Some(t) = tableau::tableau(&v).filter(|t| t.genre == Type::Complexe) {
        let l = t.nombres();
        if matches!(n, "abs" | "absolute") { return Ok(Valeur::Tableau(Tableau::new(t.forme, Type::Reel, l.chunks(2).map(|c| c[0].hypot(c[1])).collect()))); }
        let mut r = Vec::with_capacity(l.len());
        for c in l.chunks(2) { match sur_complexe(n, (c[0], c[1])) { Some(c) => r.extend([c.0, c.1]), None => return inconnu(m) } }
        return Ok(Valeur::Tableau(Tableau::new(t.forme, Type::Complexe, r)));
    }
    let entiers = garde_entier(n) && tableau::tableau(&v).is_some_and(|t| t.genre <= Type::Ent);
    // Les plus simples ont leur propre boucle, sans appel de fonction.
    let r = match n { "sqrt" => partout(m, &v, |x| x.sqrt())?, "abs" | "absolute" => partout(m, &v, |x| x.abs())?, "square" => partout(m, &v, |x| x * x)?, _ => partout(m, &v, f)? };
    Ok(if entiers { match r { Valeur::Reel(x) => Valeur::Ent(x as i64), Valeur::Tableau(t) => Valeur::Tableau(t.converti(Type::Ent)), r => r } } else { r })
}
pub fn par_nom(m: &mut Machine, n: &str, v: Valeur) -> Res<Valeur> { match NP_REELLES.iter().find(|x| x.nom == n) { Some(f) => (f.f)(m, &mut Args::place(vec![v])), None => m.faute(format!("« {n} » n'est pas pris en charge.")) } }
pub fn arrondi(m: &mut Machine, v: &Valeur, d: i64) -> Res<Valeur> { let k = 10f64.powi(d as i32); let entiers = tableau::tableau(v).is_some_and(|t| t.genre <= Type::Ent); let r = partout(m, v, |x| (x * k).round_ties_even() / k)?; Ok(if entiers { m_ent(r) } else { r }) }
fn m_ent(r: Valeur) -> Valeur { match r { Valeur::Tableau(t) => Valeur::Tableau(t.converti(Type::Ent)), Valeur::Reel(x) => Valeur::Ent(x as i64), r => r } }

macro_rules! reelles { ($($n:literal => $f:expr),* $(,)?) => { &[$(Native { nom: $n, f: |m, a| elementaire(m, a, $n, $f), reelle: Some($f) }),*] } }
static NP_REELLES: &[Native] = reelles![
    "sin" => f64::sin, "cos" => f64::cos, "tan" => f64::tan, "arcsin" => f64::asin, "arccos" => f64::acos, "arctan" => f64::atan, "sinh" => f64::sinh, "cosh" => f64::cosh, "tanh" => f64::tanh, "arcsinh" => f64::asinh, "arccosh" => f64::acosh, "arctanh" => f64::atanh,
    "exp" => f64::exp, "exp2" => f64::exp2, "log" => f64::ln, "log10" => f64::log10, "log2" => f64::log2, "log1p" => f64::ln_1p, "expm1" => f64::exp_m1, "sqrt" => f64::sqrt, "cbrt" => f64::cbrt, "abs" => f64::abs, "fabs" => f64::abs, "absolute" => f64::abs, "square" => |x| x * x, "reciprocal" => |x| 1.0 / x,
    "floor" => f64::floor, "ceil" => f64::ceil, "trunc" => f64::trunc, "sign" => |x| if x == 0.0 { 0.0 } else { x.signum() }, "radians" => f64::to_radians, "deg2rad" => f64::to_radians, "degrees" => f64::to_degrees, "rad2deg" => f64::to_degrees, "rint" => f64::round_ties_even,
    "sinc" => |x| if x == 0.0 { 1.0 } else { (PI * x).sin() / (PI * x) }, "nan_to_num" => |x| if x.is_nan() { 0.0 } else { x.clamp(f64::MIN, f64::MAX) }, "i0" => |x| { let mut s = 1.0; let mut t = 1.0; for k in 1..60 { t *= (x / 2.0 / f64::from(k)).powi(2); s += t; } s },
];
/// Fonction de `math` : un seul nombre, et une faute quand il n'a pas d'image.
fn scalaire(m: &mut Machine, a: &mut Args, f: fn(f64) -> f64) -> Res<Valeur> {
    let v = du(m, a, "x")?;
    let Some(x) = v.nombre() else { if matches!(v, Valeur::Complexe(..)) { return m.faute("La bibliothèque math ne connaît que les réels : employez cmath ou numpy."); } return m.faute(format!("Un nombre est attendu, pas {}.", v.genre())) };
    let y = f(x);
    if y.is_nan() && !x.is_nan() || y.is_infinite() && x.is_finite() { return m.faute("Ce nombre n'est pas défini (division par zéro ou racine négative ?)."); }
    reel(y)
}
macro_rules! scalaires { ($($n:literal => $f:expr),* $(,)?) => { &[$(Native { nom: $n, f: |m, a| scalaire(m, a, $f), reelle: Some($f) }),*] } }
static MATH_REELLES: &[Native] = scalaires![
    "sin" => f64::sin, "cos" => f64::cos, "tan" => f64::tan, "asin" => f64::asin, "acos" => f64::acos, "atan" => f64::atan, "sinh" => f64::sinh, "cosh" => f64::cosh, "tanh" => f64::tanh, "asinh" => f64::asinh, "acosh" => f64::acosh, "atanh" => f64::atanh,
    "exp" => f64::exp, "exp2" => f64::exp2, "expm1" => f64::exp_m1, "log10" => f64::log10, "log2" => f64::log2, "log1p" => f64::ln_1p, "sqrt" => f64::sqrt, "cbrt" => f64::cbrt, "fabs" => f64::abs, "radians" => f64::to_radians, "degrees" => f64::to_degrees, "gamma" => gamma, "erf" => erf, "erfc" => |x| 1.0 - erf(x), "lgamma" => |x| gamma(x).abs().ln(),
];
fn en_entier(m: &mut Machine, a: &mut Args, n: &str, f: fn(f64) -> f64) -> Res<Valeur> { let v = du(m, a, "x")?; if let Valeur::Ent(_) | Valeur::Grand(_) = v { return Ok(v); } if let Some(r) = m.speciale(&v, n, Vec::new())? { return Ok(r); } let x = f(m.nombre(&v)?); Ok(if x.abs() < 9e18 { Valeur::Ent(x as i64) } else { Valeur::Reel(x) }) }
fn pgcd(a: &Entier, b: &Entier) -> Entier { let (mut p, mut q) = (a.abs(), b.abs()); while !q.est_zero() { let r = p.divise(&q).1; p = q; q = r; } p }
fn exact(m: &Machine, v: &Valeur) -> Res<Entier> { match v { Valeur::Grand(n) => Ok((**n).clone()), v => m.entier(v).map(Entier::from) } }
fn combien(m: &mut Machine, a: &mut Args, ordonne: bool) -> Res<Valeur> {
    let (n, k) = (du(m, a, "n")?, a.prend("k"));
    let n = m.compte(&n, 20_000)?;
    let k = match k { Some(v) if !matches!(v, Valeur::Rien) => m.compte(&v, 20_000)?, _ => n };
    if k > n { return Ok(Valeur::Ent(0)); }
    let k = if ordonne { k } else { k.min(n - k) };
    m.pas(k as u64 * 20)?;
    let mut r = Entier::from(1);
    for i in 0..k { r = r.fois(&Entier::from((n - i) as i64)); if !ordonne { r = r.divise(&Entier::from(i as i64 + 1)).0; } }
    Ok(entier(r))
}
static MATHS: &[Native] = natives![
    "floor" => |m, a| en_entier(m, a, "__floor__", f64::floor), "ceil" => |m, a| en_entier(m, a, "__ceil__", f64::ceil), "trunc" => |m, a| en_entier(m, a, "__trunc__", f64::trunc),
    "log" => |m, a| { let v = du(m, a, "x")?; let b = a.prend("base"); let mut p = Args::place(vec![v]); let x = scalaire(m, &mut p, f64::ln)?.nombre().unwrap_or(0.0); match b { Some(b) => { let b = m.nombre(&b)?.ln(); if b == 0.0 { return m.faute("Division par zéro."); } reel(x / b) } None => reel(x) } },
    "atan2" => |m, a| { let (y, x) = (du(m, a, "y")?, du(m, a, "x")?); reel(m.nombre(&y)?.atan2(m.nombre(&x)?)) },
    "pow" => |m, a| { let (x, y) = (du(m, a, "x")?, du(m, a, "y")?); let r = m.nombre(&x)?.powf(m.nombre(&y)?); if r.is_nan() { return m.faute("Ce nombre n'est pas défini (division par zéro ou racine négative ?)."); } reel(r) },
    "hypot" => |m, a| { let mut s = 0.0; for v in std::mem::take(&mut a.p) { let x = m.nombre(&v)?; s = f64::hypot(s, x); } reel(s) },
    "fmod" => |m, a| { let (x, y) = (du(m, a, "x")?, du(m, a, "y")?); reel(m.nombre(&x)? % m.nombre(&y)?) },
    "copysign" => |m, a| { let (x, y) = (du(m, a, "x")?, du(m, a, "y")?); reel(m.nombre(&x)?.copysign(m.nombre(&y)?)) },
    "modf" => |m, a| { let v = du(m, a, "x")?; let x = m.nombre(&v)?; Ok(tuple(vec![Valeur::Reel(x.fract()), Valeur::Reel(x.trunc())])) },
    "dist" => |m, a| { let (x, y) = (du(m, a, "p")?, du(m, a, "q")?); match (x.nombres(), y.nombres()) { (Some(x), Some(y)) if x.len() == y.len() => reel(x.iter().zip(&y).map(|(p, q)| (p - q) * (p - q)).sum::<f64>().sqrt()), _ => m.faute("Deux points de même taille sont attendus.") } },
    "factorial" => |m, a| { let v = du(m, a, "n")?; let k = m.compte(&v, 5000)?; m.pas(k as u64 * 20)?; let mut r = Entier::from(1); for i in 2..=k as i64 { r = r.fois(&Entier::from(i)); } Ok(entier(r)) },
    "comb" => |m, a| combien(m, a, false), "perm" => |m, a| combien(m, a, true),
    "gcd" => |m, a| { let mut r = Entier::from(0); for v in std::mem::take(&mut a.p) { r = pgcd(&r, &exact(m, &v)?); } Ok(entier(r)) },
    "lcm" => |m, a| { let mut r = Entier::from(1); for v in std::mem::take(&mut a.p) { let x = exact(m, &v)?; if x.est_zero() { return Ok(Valeur::Ent(0)); } let d = pgcd(&r, &x); r = r.fois(&x).abs().divise(&d).0; } Ok(entier(r)) },
    "isqrt" => |m, a| { let v = du(m, a, "n")?; let n = m.entier(&v)?; if n < 0 { return m.faute("Ce nombre n'est pas défini : racine d'un négatif."); } let mut r = (n as f64).sqrt() as i64; while r * r > n { r -= 1; } while (r + 1) * (r + 1) <= n { r += 1; } Ok(Valeur::Ent(r)) },
    "isclose" => proche, "fsum" => |m, a| { let v = du(m, a, "seq")?; let l = nombres(m, &v)?; reel(somme(&l)) }, "prod" => |m, a| { let v = du(m, a, "iterable")?; let mut r = a.nomme("start").unwrap_or(Valeur::Ent(1)); for x in m.elements(&v)? { r = calcule("*", &r, &x).or_else(|e| m.faute(e))?; } Ok(r) },
    "sumprod" => |m, a| { let (x, y) = (du(m, a, "p")?, du(m, a, "q")?); produit(&x, &y).or_else(|e| m.faute(e)) },
    "isnan" => |m, a| { let v = du(m, a, "x")?; Ok(Valeur::Bool(v.nombre().is_some_and(f64::is_nan))) }, "isinf" => |m, a| { let v = du(m, a, "x")?; Ok(Valeur::Bool(v.nombre().is_some_and(f64::is_infinite))) }, "isfinite" => |m, a| { let v = du(m, a, "x")?; Ok(Valeur::Bool(v.nombre().is_some_and(f64::is_finite))) },
    "phase" => |m, a| { let v = du(m, a, "z")?; let z = complexe(m, &v)?; reel(z.1.atan2(z.0)) }, "polar" => |m, a| { let v = du(m, a, "z")?; let z = complexe(m, &v)?; Ok(tuple(vec![Valeur::Reel(z.0.hypot(z.1)), Valeur::Reel(z.1.atan2(z.0))])) }, "rect" => |m, a| { let (r, t) = (m.place_nombre(a, "r", 0.0)?, m.place_nombre(a, "phi", 0.0)?); Ok(Valeur::Complexe(r * t.cos(), r * t.sin())) },
];
fn complexe(m: &Machine, v: &Valeur) -> Res<C> { match v { Valeur::Complexe(x, y) => Ok((*x, *y)), v => Ok((m.nombre(v)?, 0.0)) } }
/// Somme sans perte de petits morceaux (Neumaier).
pub fn somme(l: &[f64]) -> f64 {
    if l.len() < 64 { return petite_somme(l); }
    // Huit sommes de front, chacune avec ses restes, réunies à la fin.
    let (mut s, mut c) = ([0.0f64; 8], [0.0f64; 8]);
    let p = l.chunks_exact(8);
    let reste = p.remainder();
    for l in p { for k in 0..8 { let x = l[k]; let t = s[k] + x; c[k] += if s[k].abs() >= x.abs() { (s[k] - t) + x } else { (x - t) + s[k] }; s[k] = t; } }
    if c.iter().any(|x| !x.is_finite()) { return petite_somme(l); }
    petite_somme(&[&s[..], reste, &c[..]].concat())
}
fn petite_somme(l: &[f64]) -> f64 { let (mut s, mut c) = (0.0f64, 0.0f64); for x in l { let t = s + x; c += if s.abs() >= x.abs() { (s - t) + x } else { (x - t) + s }; s = t; } if c.is_finite() { s + c } else { s } }

/* ---------- tableaux ---------- */
pub(super) fn grille(m: &mut Machine, v: &Valeur) -> Res<Rc<Tableau>> {
    if let Some(t) = tableau::tableau(v) { return Ok(t); }
    if let Valeur::Iter(_) | Valeur::Dict(_) | Valeur::Ensemble(_) = v { let l = liste(m.elements(v)?); if let Some(t) = tableau::tableau(&l) { return Ok(t); } }
    // Une liste d'objets de la scène, ou de lignes inégales, dit ce qui ne va pas.
    if let Valeur::Liste(_) | Valeur::Tuple(_) = v { let l = m.elements(v)?; let t: Option<Vec<_>> = l.iter().map(tableau::tableau).collect(); return match t { Some(t) => tableau::empile(&t).or_else(|e| m.faute(e)), None => m.faute(format!("Un tableau ne contient que des nombres, pas {}.", l.iter().find(|x| tableau::tableau(x).is_none()).map_or("cela", |x| x.genre()))) }; }
    m.faute(format!("Un tableau est attendu, pas {}.", v.genre()))
}
pub(super) fn nombres(m: &mut Machine, v: &Valeur) -> Res<Vec<f64>> { let t = grille(m, v)?; if t.genre == Type::Complexe { return m.faute("Des nombres réels sont attendus."); } Ok(t.nombres()) }
pub(super) fn rend(t: Rc<Tableau>) -> Valeur { if t.forme.rang() == 0 { t.seul().unwrap_or(Valeur::Rien) } else { Valeur::Tableau(t) } }
pub(super) fn type_de(m: &Machine, v: Option<Valeur>) -> Res<Option<Type>> {
    Ok(match v {
        None | Some(Valeur::Rien) => None,
        Some(v) => { let n: Rc<str> = match &v { Valeur::Native(n) => n.nom.into(), Valeur::Texte(s) => s.clone(), _ => return m.faute("dtype attend int, float, complex ou bool.") }; Some(if n.contains("int") || &*n == "i" { Type::Ent } else if n.contains("complex") { Type::Complexe } else if n.contains("bool") { Type::Bool } else if n.contains("float") || &*n == "f" || &*n == "d" { Type::Reel } else { return m.faute(format!("Ce moteur ne range que des nombres dans un tableau, pas « {n} ».")) }) }
    })
}
pub(super) fn forme(m: &mut Machine, v: &Valeur) -> Res<Forme> { let l = match v.entier() { Some(n) => vec![n], None => m.elements(v)?.iter().map(|x| m.entier(x)).collect::<Res<Vec<_>>>()? }; if l.iter().any(|x| *x < 0) { return m.faute("Une taille n'est pas négative."); } Forme::new(&l.iter().map(|x| *x as usize).collect::<Vec<_>>()).or_else(|e| m.faute(e)) }
fn axe(m: &Machine, a: &mut Args) -> Res<Option<i64>> { match a.nomme("axis") { Some(v) if !matches!(v, Valeur::Rien) => m.entier(&v).map(Some), _ => Ok(None) } }
fn plein(m: &mut Machine, a: &mut Args, x: f64, defaut: Type) -> Res<Valeur> { let v = du(m, a, "shape")?; let f = forme(m, &v)?; let d = a.prend("dtype"); let t = type_de(m, d)?.unwrap_or(defaut); m.pas(f.nb() as u64 / 8)?; let n = f.nb() * if t == Type::Complexe { 2 } else { 1 }; let v = if t == Type::Complexe { (0..n).map(|k| if k % 2 == 0 { x } else { 0.0 }).collect() } else { vec![x; n] }; Ok(Valeur::Tableau(Tableau::new(f, t, v))) }
fn comme(m: &mut Machine, a: &mut Args, x: f64) -> Res<Valeur> { let v = du(m, a, "a")?; let t = grille(m, &v)?; let d = a.nomme("dtype"); let g = type_de(m, d)?.unwrap_or(t.genre); let n = t.forme.nb(); Ok(rend(Tableau::new(t.forme, g, if g == Type::Complexe { (0..2 * n).map(|k| if k % 2 == 0 { x } else { 0.0 }).collect() } else { vec![x; n] }))) }
fn deux(m: &mut Machine, a: &mut Args, op: &'static str) -> Res<Valeur> {
    let (x, y) = (du(m, a, "x1")?, du(m, a, "x2")?);
    if matches!(op, "max" | "min" | "atan2" | "hypot" | "<" | ">" | "<=" | ">=" | "==" | "!=") || (x.nombres().is_some() && x.nombre().is_none()) || matches!(x, Valeur::Liste(_)) || matches!(y, Valeur::Liste(_)) { let (p, q) = (grille(m, &x)?, grille(m, &y)?); return tableau::applique(op, &p, &q).map(rend).or_else(|e| m.faute(e)); }
    calcule(op, &x, &y).or_else(|e| m.faute(e))
}
fn point_a_point(m: &mut Machine, a: &mut Args, f: fn(f64, f64) -> f64) -> Res<Valeur> {
    let (x, y) = (du(m, a, "x1")?, du(m, a, "x2")?);
    let (p, q) = (grille(m, &x)?, grille(m, &y)?);
    // La somme donne la forme commune ; chaque terme est ensuite recalculé.
    let z = tableau::applique("*", &p, &Tableau::new(Forme::default(), Type::Reel, vec![0.0])).and_then(|z| tableau::applique("*", &q, &Tableau::new(Forme::default(), Type::Reel, vec![0.0])).and_then(|w| tableau::applique("+", &z, &w))).or_else(|e| m.faute(e))?;
    let (p, q) = (tableau::applique("+", &p, &z).or_else(|e| m.faute(e))?.nombres(), tableau::applique("+", &q, &z).or_else(|e| m.faute(e))?.nombres());
    Ok(rend(Tableau::new(z.forme, Type::Reel, p.iter().zip(&q).map(|(x, y)| f(*x, *y)).collect())))
}
fn moyenne(l: &[f64]) -> f64 { somme(l) / l.len() as f64 }
fn variance(l: &[f64], d: f64) -> f64 { let m = moyenne(l); l.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (l.len() as f64 - d) }
fn quantile(l: &[f64], q: f64) -> f64 { let mut l = l.to_vec(); l.sort_by(f64::total_cmp); let x = q.clamp(0.0, 1.0) * (l.len() - 1) as f64; let k = x.floor() as usize; l[k] + (l[(k + 1).min(l.len() - 1)] - l[k]) * x.fract() }
fn rang_extreme(l: &[f64], s: f64) -> f64 { let mut k = 0; for (i, x) in l.iter().enumerate() { if s * x > s * l[k] { k = i; } } k as f64 }
/// Somme, moyenne, maximum… de tout un tableau ou le long d'un axe.
fn resume(m: &mut Machine, a: &mut Args, n: &'static str) -> Res<Valeur> {
    let v = du(m, a, "a")?;
    let t = grille(m, &v)?;
    let (q, d) = (if matches!(n, "percentile" | "quantile") { let q = du(m, a, "q")?; m.nombre(&q)? / if n == "percentile" { 100.0 } else { 1.0 } } else { 0.0 }, match a.nomme("ddof") { Some(d) => m.nombre(&d)?, None => 0.0 });
    let mut t = t;
    let mut dims_gardees = None;
    let x = match a.prend("axis") {
        // Plusieurs dimensions à la fois : elles passent à la fin, et n'en font plus qu'une.
        Some(Valeur::Tuple(l)) => {
            let n = t.forme.rang() as i64;
            let mut l = l.iter().map(|v| m.entier(v).map(|k| if k < 0 { k + n } else { k })).collect::<Res<Vec<_>>>()?;
            l.sort_unstable();
            l.dedup();
            if l.iter().any(|k| *k < 0 || *k >= n) { return m.faute("Ce tableau n'a pas toutes ces dimensions."); }
            let d = t.forme.liste();
            let reste: Vec<usize> = (0..d.len()).filter(|k| !l.contains(&(*k as i64))).collect();
            let ordre: Vec<usize> = reste.iter().copied().chain(l.iter().map(|k| *k as usize)).collect();
            dims_gardees = Some((0..d.len()).map(|k| if l.contains(&(k as i64)) { 1 } else { d[k] as i64 }).collect::<Vec<i64>>());
            let f: Vec<i64> = reste.iter().map(|k| d[*k] as i64).chain([l.iter().map(|k| d[*k as usize]).product::<usize>() as i64]).collect();
            t = permute(m, &t, &ordre)?.range(&f).or_else(|e| m.faute(e))?;
            Some(-1)
        }
        Some(v) if !matches!(v, Valeur::Rien) => Some(m.entier(&v)?),
        _ => None,
    };
    a.nomme("dtype");
    let garde = a.nomme("keepdims").is_some_and(|v| v.vrai());
    if let Some(f) = dims_gardees && garde {
        let r = resume(m, &mut Args { p: vec![Valeur::Tableau(t)], n: [("axis", Valeur::Ent(-1)), ("ddof", Valeur::Reel(d)), ("q", Valeur::Reel(if n == "percentile" { q * 100.0 } else { q }))].into_iter().filter(|x| x.0 != "q" || matches!(n, "percentile" | "quantile")).map(|(k, v)| (k.into(), v)).collect() }, n)?;
        return grille(m, &r)?.range(&f).map(Valeur::Tableau).or_else(|e| m.faute(e));
    }
    m.pas(t.forme.nb() as u64 / 16)?;
    if t.est_vide() && t.genre == Type::Complexe && n == "sum" && x.is_none() { return Ok(Valeur::Complexe(0.0, 0.0)); }
    if t.genre == Type::Complexe && matches!(n, "sum" | "mean") {
        // Parties réelle et imaginaire, chacune de son côté.
        let part = |k: usize| Tableau::new(t.forme, Type::Reel, t.nombres().chunks(2).map(|c| c[k]).collect());
        let f = |l: &[f64]| if n == "sum" { somme(l) } else { moyenne(l) };
        let (p, q) = (tableau::resume(n, &part(0), x, garde, |g| g, &f).or_else(|e| m.faute(e))?, tableau::resume(n, &part(1), x, garde, |g| g, &f).or_else(|e| m.faute(e))?);
        let i = calcule("*", &q, &Valeur::Complexe(0.0, 1.0)).or_else(|e| m.faute(e))?;
        return calcule("+", &p, &i).or_else(|e| m.faute(e));
    }
    if t.est_vide() && t.forme.rang() > 1 && let Some(x) = x {
        // Aucune ligne, ou des lignes vides : la forme du résultat reste celle que numpy annonce.
        let mut f = t.forme.liste();
        let k = if x < 0 { x + f.len() as i64 } else { x };
        if (0..f.len() as i64).contains(&k) {
            if garde { f[k as usize] = 1; } else { f.remove(k as usize); }
            let (f, neutre) = (Forme::new(&f).or_else(|e| m.faute(e))?, f64::from(u8::from(matches!(n, "prod" | "all"))));
            if f.nb() == 0 || matches!(n, "sum" | "prod" | "any" | "all") { return Ok(Valeur::Tableau(Tableau::new(f, match n { "any" | "all" => Type::Bool, "sum" | "prod" | "max" | "min" => t.genre.max(Type::Ent), "argmax" | "argmin" | "count_nonzero" => Type::Ent, _ => Type::Reel }, vec![neutre; f.nb()]))); }
        }
    }
    if t.est_vide() && matches!(n, "sum" | "prod" | "any" | "all") { return Ok(match n { "sum" => Valeur::Reel(0.0), "prod" => Valeur::Reel(1.0), n => Valeur::Bool(n == "all") }); }
    let genre = |g: Type| match n { "sum" | "prod" if g <= Type::Ent => Type::Ent, "max" | "min" | "ptp" => g, "argmax" | "argmin" | "count_nonzero" => Type::Ent, "any" | "all" => Type::Bool, _ => Type::Reel };
    let f = |l: &[f64]| match n {
        "sum" => somme(l), "prod" => l.iter().product(), "mean" => moyenne(l), "max" => l.iter().copied().fold(f64::NEG_INFINITY, f64::max), "min" => l.iter().copied().fold(f64::INFINITY, f64::min), "ptp" => l.iter().copied().fold(f64::NEG_INFINITY, f64::max) - l.iter().copied().fold(f64::INFINITY, f64::min),
        "std" => variance(l, d).sqrt(), "var" => variance(l, d), "median" => quantile(l, 0.5), "percentile" | "quantile" => quantile(l, q), "argmax" => rang_extreme(l, 1.0), "argmin" => rang_extreme(l, -1.0),
        "any" => f64::from(u8::from(l.iter().any(|x| *x != 0.0))), "all" => f64::from(u8::from(l.iter().all(|x| *x != 0.0))), _ => l.iter().filter(|x| **x != 0.0).count() as f64,
    };
    tableau::resume(n, &t, x, garde, genre, &f).or_else(|e| m.faute(e))
}
/// Transforme chaque ligne le long d'un axe : `cumsum`, `sort`, `diff`, `flip`…
fn par_ligne(m: &mut Machine, a: &mut Args, n: &'static str) -> Res<Valeur> {
    let v = du(m, a, "a")?;
    let mut t = grille(m, &v)?;
    if t.genre == Type::Complexe {
        if !matches!(n, "cumsum" | "diff" | "flip" | "roll") { return m.faute(format!("« {n} » attend des nombres réels.")); }
        // Parties réelle et imaginaire, chacune de son côté.
        let mut parts = Vec::new();
        for k in 0..2 {
            let mut b = Args { p: a.p.clone(), n: a.n.clone() };
            b.p.insert(0, Valeur::Tableau(Tableau::new(t.forme, Type::Reel, t.nombres().chunks(2).map(|c| c[k]).collect())));
            let r = par_ligne(m, &mut b, n)?;
            parts.push(grille(m, &r)?);
        }
        *a = Args::default();
        let (x, y) = (parts[0].nombres(), parts[1].nombres());
        return Ok(Valeur::Tableau(Tableau::new(parts[0].forme, Type::Complexe, x.into_iter().zip(y).flat_map(|(x, y)| [x, y]).collect())));
    }
    let ordre = if n == "diff" { a.prend("n").and_then(|v| v.entier()).unwrap_or(1).clamp(0, 20) } else { 1 };
    let k = if n == "roll" { let k = du(m, a, "shift")?; m.entier(&k)? } else { 0 };
    let choisi = match a.prend("axis") { Some(v) if !matches!(v, Valeur::Rien) => Some(m.entier(&v)?), _ => None };
    a.nomme("kind");
    m.pas(t.forme.nb() as u64 / if matches!(n, "sort" | "argsort" | "gradient") { 1 } else { 4 })?;
    // Sans axe, cumsum et roll lisent tout le tableau à la suite ; sort et diff vont le long du dernier.
    if choisi.is_none() && t.forme.rang() > 1 && matches!(n, "cumsum" | "cumprod" | "roll") { let f = t.forme; t = t.range(&[-1]).or_else(|e| m.faute(e))?; if n == "roll" { let mut l = t.nombres(); let c = l.len().max(1); l.rotate_right(k.rem_euclid(c as i64) as usize); return Ok(Valeur::Tableau(Tableau::new(f, t.genre, l))); } }
    if choisi.is_none() && n == "flip" { let mut l = t.nombres(); l.reverse(); return Ok(Valeur::Tableau(Tableau::new(t.forme, t.genre, l))); }
    let d = t.forme.liste();
    if d.is_empty() { return m.faute("Une suite de nombres est attendue."); }
    let x = choisi.unwrap_or(-1);
    let x = if x < 0 { x + d.len() as i64 } else { x };
    if x < 0 || x as usize >= d.len() { return m.faute(format!("Ce tableau n'a pas de dimension {x}.")); }
    let x = x as usize;
    let (dehors, dedans, c) = (d[..x].iter().product::<usize>(), d[x + 1..].iter().product::<usize>(), d[x]);
    let lu = t.nombres();
    if matches!(n, "roll" | "flip" | "diff" | "cumsum" | "cumprod") && c > 0 && (n != "diff" || ordre < c as i64) {
        // Par tranches entières : les cases voisines avancent ensemble.
        let (mut v, mut c2) = (lu, c);
        for _ in 0..ordre {
            let bloc = c2 * dedans;
            let mut r = Vec::with_capacity(v.len());
            for b in v.chunks_exact(bloc.max(1)) { match n {
                "roll" => { let p = k.rem_euclid(c as i64) as usize * dedans; r.extend_from_slice(&b[bloc - p..]); r.extend_from_slice(&b[..bloc - p]); }
                "flip" => for l in b.chunks_exact(dedans).rev() { r.extend_from_slice(l); },
                "diff" => r.extend(b[dedans..].iter().zip(b).map(|(y, x)| y - x)),
                _ => { let debut = r.len(); r.extend_from_slice(&b[..dedans]); for i in dedans..bloc { let avant = r[debut + i - dedans]; r.push(if n == "cumsum" { avant + b[i] } else { avant * b[i] }); } }
            } }
            v = r;
            if n == "diff" { c2 -= 1; }
        }
        let mut d = d;
        d[x] = c2;
        return Ok(Valeur::Tableau(Tableau::new(Forme::new(&d).or_else(|e| m.faute(e))?, if t.genre == Type::Bool && n != "roll" && n != "flip" { Type::Ent } else { t.genre }, v)));
    }
    let mut lignes = Vec::with_capacity(dehors * dedans);
    for i in 0..dehors { for j in 0..dedans {
        let mut l: Vec<f64> = (0..c).map(|k| lu[(i * c + k) * dedans + j]).collect();
        match n {
            "cumsum" => { let mut s = 0.0; for x in &mut l { s += *x; *x = s; } }
            "cumprod" => { let mut s = 1.0; for x in &mut l { s *= *x; *x = s; } }
            "sort" => l.sort_by(f64::total_cmp),
            "argsort" => { let mut r: Vec<usize> = (0..c).collect(); r.sort_by(|p, q| l[*p].total_cmp(&l[*q])); l = r.into_iter().map(|x| x as f64).collect(); }
            "flip" => l.reverse(),
            "roll" => l.rotate_right(k.rem_euclid(c.max(1) as i64) as usize),
            "gradient" => { let g: Vec<f64> = (0..c).map(|k| if c < 2 { 0.0 } else if k == 0 { l[1] - l[0] } else if k == c - 1 { l[k] - l[k - 1] } else { (l[k + 1] - l[k - 1]) / 2.0 }).collect(); l = g; }
            _ => for _ in 0..ordre { l = l.windows(2).map(|w| w[1] - w[0]).collect(); },
        }
        lignes.push(l);
    } }
    let c2 = lignes.first().map_or(0, Vec::len);
    let mut r = vec![0.0; dehors * c2 * dedans];
    for i in 0..dehors { for j in 0..dedans { for k in 0..c2 { r[(i * c2 + k) * dedans + j] = lignes[i * dedans + j][k]; } } }
    let mut d = d;
    d[x] = c2;
    Ok(Valeur::Tableau(Tableau::new(Forme::new(&d).or_else(|e| m.faute(e))?, if n == "argsort" { Type::Ent } else if n == "gradient" { Type::Reel } else if t.genre == Type::Bool { Type::Ent } else { t.genre }, r)))
}
fn proche(m: &mut Machine, a: &mut Args) -> Res<Valeur> {
    let (x, y) = (du(m, a, "a")?, du(m, a, "b")?);
    // numpy : |a − b| ≤ atol + rtol·|b| ; math : |a − b| ≤ max(rel_tol·max(|a|, |b|), abs_tol).
    let math = a.n.iter().any(|x| matches!(&*x.0, "rel_tol" | "abs_tol"));
    let (r, t) = if math { (m.place_nombre(a, "rel_tol", 1e-9)?, m.place_nombre(a, "abs_tol", 0.0)?) } else { (m.place_nombre(a, "rtol", 1e-5)?, m.place_nombre(a, "atol", 1e-8)?) };
    let (p, q) = (grille(m, &x)?, grille(m, &y)?);
    let e = tableau::applique("-", &p, &q).or_else(|e| m.faute(e))?;
    // Ajouter un écart nul étale `q` à la forme commune.
    let nul = tableau::applique("*", &e, &Tableau::new(Forme::default(), Type::Reel, vec![0.0])).or_else(|e| m.faute(e))?;
    let q = tableau::applique("+", &q, &nul).or_else(|e| m.faute(e))?;
    let (d, q) = (e.nombres(), q.nombres());
    Ok(rend(Tableau::new(e.forme, Type::Bool, if e.genre == Type::Complexe { d.chunks(2).zip(q.chunks(2)).map(|(d, q)| f64::from(u8::from(d[0].hypot(d[1]) <= t + r * q[0].hypot(q[1])))).collect() } else { d.iter().zip(&q).map(|(d, q)| f64::from(u8::from(if math { d.abs() <= (r * q.abs().max((q + d).abs())).max(t) } else { d.abs() <= t + r * q.abs() || *d == 0.0 }))).collect() })))
}
fn assemble(m: &mut Machine, a: &mut Args, n: &'static str) -> Res<Valeur> {
    let v = du(m, a, "arrays")?;
    let mut l = Vec::new();
    for x in m.elements(&v)? { l.push(grille(m, &x)?); }
    let x = match a.prend("axis") { Some(v) if !matches!(v, Valeur::Rien) => m.entier(&v)?, _ => 0 };
    let r = |m: &Machine, r: Result<Rc<Tableau>, String>| r.or_else(|e| m.faute(e));
    let haut = |m: &Machine, t: &Rc<Tableau>, d: usize| -> Res<Rc<Tableau>> { let mut f: Vec<i64> = t.forme.liste().iter().map(|x| *x as i64).collect(); while f.len() < d { f.insert(0, 1); } r(m, t.range(&f)) };
    let t = match n {
        "concatenate" => r(m, tableau::joint(&l, x))?,
        "stack" => { let t = r(m, tableau::empile(&l))?; if x == 0 { t } else { let d = t.forme.rang() as i64; let but = if x < 0 { x + d } else { x }; deplace(m, &t, 0, but as usize)? } }
        "vstack" => { let l = l.iter().map(|t| haut(m, t, 2)).collect::<Res<Vec<_>>>()?; r(m, tableau::joint(&l, 0))? }
        "hstack" => { let l = l.iter().map(|t| haut(m, t, 1)).collect::<Res<Vec<_>>>()?; r(m, tableau::joint(&l, if l.first().is_some_and(|t| t.forme.rang() > 1) { 1 } else { 0 }))? }
        _ => { let l = l.iter().map(|t| if t.forme.rang() < 2 { r(m, t.range(&[-1, 1])) } else { Ok(t.clone()) }).collect::<Res<Vec<_>>>()?; r(m, tableau::joint(&l, 1))? }
    };
    Ok(Valeur::Tableau(t))
}
/// Déplace une dimension d'un tableau.
fn deplace(m: &Machine, t: &Rc<Tableau>, de: usize, vers: usize) -> Res<Rc<Tableau>> {
    let mut l: Vec<usize> = (0..t.forme.rang()).collect();
    if de >= l.len() || vers >= l.len() { return m.faute("Ce tableau n'a pas cette dimension."); }
    let x = l.remove(de);
    l.insert(vers, x);
    permute(m, t, &l)
}
fn permute(m: &Machine, t: &Rc<Tableau>, l: &[usize]) -> Res<Rc<Tableau>> {
    let d = t.forme.liste();
    let mut v = l.to_vec();
    v.sort_unstable();
    if v != (0..d.len()).collect::<Vec<_>>() { return m.faute("Ces dimensions ne sont pas celles du tableau."); }
    let f = Forme::new(&l.iter().map(|k| d[*k]).collect::<Vec<_>>()).or_else(|e| m.faute(e))?;
    let mut pas = vec![1usize; d.len()];
    for k in (0..d.len().saturating_sub(1)).rev() { pas[k] = pas[k + 1] * d[k + 1]; }
    let (lu, w) = (t.nombres(), if t.genre == Type::Complexe { 2 } else { 1 });
    let mut r = Vec::with_capacity(lu.len());
    let nf = f.liste();
    for i in 0..f.nb() { let (mut i, mut ou) = (i, 0); for k in (0..nf.len()).rev() { ou += (i % nf[k]) * pas[l[k]]; i /= nf[k]; } r.extend_from_slice(&lu[ou * w..(ou + 1) * w]); }
    Ok(Tableau::new(f, t.genre, r))
}
fn partie(m: &mut Machine, a: &mut Args, n: &str) -> Res<Valeur> {
    let v = du(m, a, "z")?;
    let deg = a.nomme("deg").is_some_and(|v| v.vrai());
    let t = grille(m, &v)?;
    if t.genre != Type::Complexe && matches!(n, "real" | "conj") { return Ok(v); }
    let c = t.converti(Type::Complexe).nombres();
    if n == "conj" { return Ok(rend(Tableau::new(t.forme, Type::Complexe, c.chunks(2).flat_map(|c| [c[0], -c[1]]).collect()))); }
    Ok(rend(Tableau::new(t.forme, Type::Reel, c.chunks(2).map(|c| match n { "real" => c[0], "imag" => c[1], _ => { let t = c[1].atan2(c[0]); if deg { t.to_degrees() } else { t } } }).collect())))
}
/// `np.pad` : ajoute des cases autour d'un tableau, remplies d'une valeur, du bord, ou de l'autre côté.
fn marge(m: &mut Machine, a: &mut Args) -> Res<Valeur> {
    let (v, k) = (du(m, a, "array")?, du(m, a, "pad_width")?);
    let mode = match a.prend("mode") { Some(v) => m.chaine(&v)?, None => "constant".into() };
    if !matches!(&*mode, "constant" | "edge" | "wrap" | "reflect") { return m.faute("np.pad connaît les modes \"constant\", \"edge\", \"wrap\" et \"reflect\"."); }
    let c = match a.nomme("constant_values") { Some(v) => m.nombre(&v)?, None => 0.0 };
    let t = grille(m, &v)?;
    let d = t.forme.liste();
    // Un nombre, un couple pour toutes les dimensions, ou un couple pour chacune.
    let g = grille(m, &k)?;
    let l: Vec<usize> = g.nombres().iter().map(|x| x.max(0.0) as usize).collect();
    let largeurs: Vec<[usize; 2]> = match (g.forme.rang(), l.len()) { (0, _) | (_, 1) => vec![[l[0]; 2]; d.len()], (1, 2) => vec![[l[0], l[1]]; d.len()], (2, n) if n == 2 * d.len() => l.chunks(2).map(|c| [c[0], c[1]]).collect(), _ => return m.faute("« pad_width » attend un nombre, un couple, ou un couple par dimension.") };
    let vers: Vec<usize> = d.iter().zip(&largeurs).map(|(n, l)| n + l[0] + l[1]).collect();
    let f = tableau::Forme::new(&vers).or_else(|e| m.faute(e))?;
    m.pas(f.nb() as u64 / 4)?;
    let (lu, w) = (t.nombres(), if t.genre == Type::Complexe { 2 } else { 1 });
    if t.forme.nb() == 0 && &*mode != "constant" { return m.faute("Un tableau vide n'a pas de bord à prolonger."); }
    // Pour chaque dimension, la case lue par chaque case du résultat : aucune hors du tableau, avec une constante.
    let sources: Vec<Vec<Option<usize>>> = (0..d.len()).map(|x| (0..vers[x]).map(|i| {
        let (i, n) = (i as i64 - largeurs[x][0] as i64, d[x] as i64);
        if (0..n).contains(&i) { return Some(i as usize); }
        match &*mode { "edge" => Some(i.clamp(0, n - 1) as usize), "wrap" => Some(i.rem_euclid(n) as usize), "reflect" => { let p = (2 * (n - 1)).max(1); let q = i.rem_euclid(p); Some(if q < n { q } else { p - q } as usize) } _ => None }
    }).collect()).collect();
    let vide = if w == 2 { vec![c, 0.0] } else { vec![c] };
    let mut r = Vec::with_capacity(f.nb() * w);
    let (dernier, large) = (vers.last().copied().unwrap_or(1), d.last().copied().unwrap_or(1));
    for k in 0..f.nb() / dernier.max(1) {
        // La ligne lue, puis ses cases : d'un trait au milieu, une à une sur les bords.
        let (mut reste, mut ligne, mut pas) = (k, Some(0usize), 1usize);
        for x in (0..d.len().saturating_sub(1)).rev() { ligne = match (ligne, sources[x][reste % vers[x]]) { (Some(l), Some(i)) => Some(l + i * pas), _ => None }; reste /= vers[x]; pas *= d[x]; }
        let Some(l) = ligne else { for _ in 0..dernier { r.extend_from_slice(&vide); } continue };
        let l = &lu[l * large * w..(l + 1) * large * w];
        let Some([avant, _]) = largeurs.last() else { r.extend_from_slice(l); continue };
        let derniere = &sources[d.len() - 1];
        let un = |r: &mut Vec<f64>, i: &Option<usize>| match i { Some(i) => r.extend_from_slice(&l[i * w..(i + 1) * w]), None => r.extend_from_slice(&vide) };
        for i in &derniere[..*avant] { un(&mut r, i); }
        r.extend_from_slice(l);
        for i in &derniere[avant + large..] { un(&mut r, i); }
    }
    Ok(Valeur::Tableau(Tableau::new(f, t.genre, r)))
}
fn repete(m: &mut Machine, a: &mut Args, tuile: bool) -> Res<Valeur> {
    let (v, k) = (du(m, a, "a")?, du(m, a, "repeats")?);
    let t = grille(m, &v)?;
    let x = match a.prend("axis") { Some(v) if !matches!(v, Valeur::Rien) => Some(m.entier(&v)?), _ => None };
    let w = if t.genre == Type::Complexe { 2 } else { 1 };
    let borne = |m: &Machine, n: usize| if n > CASES_MAX { m.faute("Ce tableau est trop long.") } else { Ok(()) };
    if tuile && let Some(l) = k.nombres() && k.nombre().is_none() {
        // np.tile(a, (lignes, colonnes))
        let l: Vec<usize> = l.iter().map(|x| x.max(0.0) as usize).collect();
        if l.len() > 2 || t.forme.rang() > 2 {
            // Le tableau prend autant de dimensions que la répétition, puis chacune se répète à son tour.
            let r = |m: &Machine, r: Result<Rc<Tableau>, String>| r.or_else(|e| m.faute(e));
            let n = l.len().max(t.forme.rang());
            let mut f: Vec<i64> = t.forme.liste().iter().map(|x| *x as i64).collect();
            while f.len() < n { f.insert(0, 1); }
            let mut t = r(m, t.range(&f))?;
            borne(m, l.iter().fold(t.forme.nb(), |n, x| n.saturating_mul(*x)))?;
            for (k, fois) in l.iter().rev().enumerate() { if *fois != 1 { t = r(m, tableau::joint(&vec![t.clone(); *fois], (n - 1 - k) as i64))?; } }
            return Ok(Valeur::Tableau(t));
        }
        let (y, z) = if l.len() == 2 { (l[0], l[1]) } else { (1, l[0]) };
        let (h, c) = if t.forme.rang() == 2 { (t.forme.liste()[0], t.forme.liste()[1]) } else { (1, t.forme.nb()) };
        borne(m, h * c * y * z)?;
        let lu = t.nombres();
        let ligne: Vec<f64> = (0..h).flat_map(|i| lu[i * c * w..(i + 1) * c * w].repeat(z)).collect();
        let r = Tableau::new(Forme::new(&[h * y, c * z]).or_else(|e| m.faute(e))?, t.genre, ligne.repeat(y));
        return Ok(Valeur::Tableau(if l.len() == 2 || t.forme.rang() == 2 { r } else { r.range(&[-1]).or_else(|e| m.faute(e))? }));
    }
    let l = t.nombres();
    if tuile { let k = m.compte(&k, CASES_MAX)?; borne(m, k * l.len())?; return Ok(Valeur::Tableau(Tableau::new(Forme::suite(k * l.len() / w), t.genre, l.repeat(k)))); }
    let ks = match k.nombre() { Some(_) => vec![m.compte(&k, CASES_MAX)?], None => nombres(m, &k)?.iter().map(|x| x.max(0.0) as usize).collect() };
    let d = t.forme.liste();
    let (dehors, n, dedans) = match x {
        None => (1, l.len() / w, w),
        Some(x) => { let k = if x < 0 { x + d.len() as i64 } else { x }; if !(0..d.len() as i64).contains(&k) { return m.faute(format!("Ce tableau n'a pas de dimension {x}.")); } let k = k as usize; (d[..k].iter().product(), d[k], d[k + 1..].iter().product::<usize>() * w) }
    };
    if ks.len() != 1 && ks.len() != n { return m.faute(format!("Il faut une répétition par élément : {n}, pas {}.", ks.len())); }
    let long: usize = if ks.len() == 1 { ks[0].saturating_mul(n) } else { ks.iter().sum() };
    borne(m, dehors.saturating_mul(long).saturating_mul(dedans / w))?;
    let mut r = Vec::with_capacity(dehors * long * dedans);
    for i in 0..dehors { for k in 0..n { let c = &l[(i * n + k) * dedans..(i * n + k + 1) * dedans]; let fois = ks[if ks.len() == 1 { 0 } else { k }]; if dedans == 1 { r.extend(std::iter::repeat_n(c[0], fois)); } else { for _ in 0..fois { r.extend_from_slice(c); } } } }
    let f = match x { None => Forme::suite(long), Some(x) => { let mut d = d; let k = if x < 0 { x + d.len() as i64 } else { x } as usize; d[k] = long; Forme::new(&d).or_else(|e| m.faute(e))? } };
    Ok(Valeur::Tableau(Tableau::new(f, t.genre, r)))
}
/// `np.uint8(x)`, `np.float32(x)`… d'un nombre, d'une liste ou d'un tableau. Un petit entier fait le tour de ses valeurs.
fn type_partout(m: &mut Machine, a: &mut Args, n: &'static str) -> Res<Valeur> {
    let v = du(m, a, "x")?;
    let tour = match n { "uint8" => 256.0, "uint16" => 65_536.0, "uint32" => 4_294_967_296.0, _ => 0.0 };
    let vers = |x: f64| if tour > 0.0 { x.trunc().rem_euclid(tour) } else if n.starts_with("int") { x.trunc() } else { x };
    let entier = n.contains("int");
    if !matches!(v, Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Tableau(_)) { let x = vers(m.nombre(&v)?); return Ok(if entier { Valeur::Ent(x as i64) } else { Valeur::Reel(x) }); }
    let t = grille(m, &v)?;
    Ok(Valeur::Tableau(Tableau::new(t.forme, if entier { Type::Ent } else { Type::Reel }, t.nombres().into_iter().map(vers).collect())))
}
fn pose_type(m: &mut Machine, a: &mut Args, t: Rc<Tableau>) -> Res<Valeur> { let d = a.prend("dtype"); Ok(rend(match type_de(m, d)? { Some(g) if g != t.genre => t.converti(g), _ => t.copie() })) }

static NP: &[Native] = natives![
    "indices" => |m, a| {
        let v = du(m, a, "dimensions")?;
        let f = forme(m, &v)?;
        m.pas((f.nb() * f.rang()) as u64)?;
        let d = f.liste();
        let l: Vec<Rc<Tableau>> = (0..d.len()).map(|k| { let apres: usize = d[k + 1..].iter().product(); Tableau::new(f, Type::Ent, (0..f.nb()).map(|i| ((i / apres) % d[k]) as f64).collect()) }).collect();
        tableau::empile(&l).map(Valeur::Tableau).or_else(|e| m.faute(e))
    },
    "array" => |m, a| { let v = du(m, a, "object")?; for k in ["copy", "ndmin", "order"] { a.nomme(k); }
        // Des textes ou des objets se rangent dans une liste : elle se parcourt et se lit de la même façon.
        if let Valeur::Liste(_) | Valeur::Tuple(_) = v { let l = m.elements(&v)?; if !l.is_empty() && l.iter().all(|x| matches!(x, Valeur::Texte(_) | Valeur::Objet(_) | Valeur::Instance(_) | Valeur::Couleur(_))) { a.n.clear(); return Ok(liste(l)); } } let t = grille(m, &v)?; pose_type(m, a, t) }, "asarray" => |m, a| { let v = du(m, a, "a")?; if a.p.is_empty() && a.n.is_empty() && matches!(v, Valeur::Tableau(_)) { return Ok(v); } let t = grille(m, &v)?; pose_type(m, a, t) },
    "copy" => |m, a| { let v = du(m, a, "a")?; Ok(rend(grille(m, &v)?.copie())) },
    "zeros" => |m, a| plein(m, a, 0.0, Type::Reel), "ones" => |m, a| plein(m, a, 1.0, Type::Reel), "empty" => |m, a| plein(m, a, 0.0, Type::Reel),
    "full" => |m, a| { let v = du(m, a, "shape")?; let x = du(m, a, "fill_value")?; let f = forme(m, &v)?; let t = grille(m, &x)?; let d = a.prend("dtype"); let g = type_de(m, d)?.unwrap_or(t.genre); let t = t.converti(g); let r = Tableau::new(f, g, vec![0.0; f.nb() * if g == Type::Complexe { 2 } else { 1 }]); r.pose(None, &Valeur::Tableau(t)).or_else(|e| m.faute(e))?; Ok(Valeur::Tableau(r)) },
    "zeros_like" => |m, a| comme(m, a, 0.0), "ones_like" => |m, a| comme(m, a, 1.0), "empty_like" => |m, a| comme(m, a, 0.0), "full_like" => |m, a| { let v = du(m, a, "a")?; let x = du(m, a, "fill_value")?; let x = m.nombre(&x)?; let t = grille(m, &v)?; Ok(Valeur::Tableau(Tableau::new(t.forme, t.genre.max_reel(), vec![x; t.forme.nb()]))) },
    "eye" => identite, "identity" => identite,
    "diag" => |m, a| { let v = du(m, a, "v")?; let t = grille(m, &v)?; let l = t.nombres(); if t.forme.rang() == 2 { let c = t.forme.liste()[1]; let n = t.len().min(c); return Ok(Valeur::Tableau(Tableau::new(Forme::suite(n), t.genre, (0..n).map(|k| l[k * c + k]).collect()))); } let n = l.len(); let f = Forme::new(&[n, n]).or_else(|e| m.faute(e))?; let mut r = vec![0.0; n * n]; for (k, x) in l.iter().enumerate() { r[k * n + k] = *x; } Ok(Valeur::Tableau(Tableau::new(f, t.genre, r))) },
    "linspace" => |m, a| {
        let (x, y) = (du(m, a, "start")?, du(m, a, "stop")?);
        let v = a.prend("num").unwrap_or(Valeur::Ent(50));
        let n = m.compte(&v, CASES_MAX)?;
        let bout = a.nomme("endpoint").is_none_or(|v| v.vrai());
        a.nomme("dtype");
        let k = if bout { n.max(2) - 1 } else { n.max(1) } as f64;
        m.pas(n as u64 / 8)?;
        // Entre deux points, ou deux complexes : la même suite, calculée d'un bloc.
        if x.nombre().is_none() || y.nombre().is_none() { let t = Valeur::Tableau(Tableau::suite((0..n).map(|i| i as f64 / k).collect()).range(&[-1, 1]).or_else(|e| m.faute(e))?); let t = if matches!(x, Valeur::Complexe(..)) || matches!(y, Valeur::Complexe(..)) { Valeur::Tableau(grille(m, &t)?.range(&[-1]).or_else(|e| m.faute(e))?) } else { t }; let d = calcule("-", &Valeur::Tableau(grille(m, &y)?), &x).or_else(|e| m.faute(e))?; let d = calcule("*", &t, &d).or_else(|e| m.faute(e))?; return calcule("+", &d, &x).or_else(|e| m.faute(e)); }
        let (x, y) = (m.nombre(&x)?, m.nombre(&y)?);
        let r = vecteur((0..n).map(|i| if bout && i + 1 == n && n > 1 { y } else { x + (y - x) * i as f64 / k }).collect::<Vec<_>>());
        Ok(if a.nomme("retstep").is_some_and(|v| v.vrai()) { tuple(vec![r, Valeur::Reel((y - x) / k)]) } else { r })
    },
    "logspace" => |m, a| { let (x, y) = (m.place_nombre(a, "start", 0.0)?, m.place_nombre(a, "stop", 1.0)?); let v = a.prend("num").unwrap_or(Valeur::Ent(50)); let n = m.compte(&v, 100_000)?; let b = m.place_nombre(a, "base", 10.0)?; Ok(vecteur((0..n).map(|i| b.powf(x + (y - x) * i as f64 / (n.max(2) - 1) as f64)).collect::<Vec<_>>())) },
    "geomspace" => |m, a| { let (x, y) = (m.place_nombre(a, "start", 1.0)?, m.place_nombre(a, "stop", 1.0)?); let v = a.prend("num").unwrap_or(Valeur::Ent(50)); let n = m.compte(&v, 100_000)?; Ok(vecteur((0..n).map(|i| x * (y / x).powf(i as f64 / (n.max(2) - 1) as f64)).collect::<Vec<_>>())) },
    "arange" => |m, a| { a.nomme("dtype"); let p = std::mem::take(&mut a.p); let entiers = p.iter().all(|v| matches!(v, Valeur::Ent(_))); let mut l = p.iter().map(|v| m.nombre(v)).collect::<Res<Vec<_>>>()?; if let Some(v) = a.nomme("step") { if l.len() == 1 { l.insert(0, 0.0); } l.push(m.nombre(&v)?); } let (x, y, d) = match l[..] { [y] => (0.0, y, 1.0), [x, y] => (x, y, 1.0), [x, y, d] if d != 0.0 => (x, y, d), _ => return m.faute("arange attend (fin), (début, fin) ou (début, fin, pas).") }; let n = ((y - x) / d - 1e-9).ceil().max(0.0); if n > CASES_MAX as f64 { return m.faute("Ce tableau est trop long."); } m.pas(n as u64 / 8)?; Ok(Valeur::Tableau(Tableau::new(Forme::suite(n as usize), if entiers { Type::Ent } else { Type::Reel }, (0..n as usize).map(|i| x + d * i as f64).collect()))) },
    "meshgrid" => |m, a| {
        let ij = a.nomme("indexing").is_some_and(|v| v.montre() == "ij");
        let l = std::mem::take(&mut a.p).iter().map(|v| nombres(m, v)).collect::<Res<Vec<_>>>()?;
        let mut d: Vec<usize> = l.iter().map(Vec::len).collect();
        if !ij && d.len() > 1 { d.swap(0, 1); }
        let f = Forme::new(&d).or_else(|e| m.faute(e))?;
        m.pas(f.nb() as u64)?;
        let mut r = Vec::new();
        for (k, x) in l.iter().enumerate() { let ax = if !ij && k < 2 && l.len() > 1 { 1 - k } else { k }; let (n, dedans) = (d[ax], d[ax + 1..].iter().product::<usize>()); r.push(Valeur::Tableau(Tableau::new(f, Type::Reel, (0..f.nb()).map(|i| x[i / dedans % n]).collect()))); }
        Ok(liste(r))
    },
    "sum" => |m, a| resume(m, a, "sum"), "nansum" => |m, a| resume(m, a, "sum"), "prod" => |m, a| resume(m, a, "prod"), "mean" => |m, a| resume(m, a, "mean"), "average" => |m, a| { let w = a.nomme("weights"); let Some(w) = w else { return resume(m, a, "mean") }; let v = du(m, a, "a")?; let (l, w) = (nombres(m, &v)?, nombres(m, &w)?); if l.len() != w.len() { return m.faute("Autant de poids que de valeurs sont attendus."); } reel(l.iter().zip(&w).map(|(x, y)| x * y).sum::<f64>() / w.iter().sum::<f64>()) },
    "median" => |m, a| resume(m, a, "median"), "std" => |m, a| resume(m, a, "std"), "var" => |m, a| resume(m, a, "var"), "percentile" => |m, a| resume(m, a, "percentile"), "quantile" => |m, a| resume(m, a, "quantile"), "max" => |m, a| resume(m, a, "max"), "amax" => |m, a| resume(m, a, "max"), "nanmax" => |m, a| resume(m, a, "max"), "min" => |m, a| resume(m, a, "min"), "amin" => |m, a| resume(m, a, "min"), "nanmin" => |m, a| resume(m, a, "min"), "ptp" => |m, a| resume(m, a, "ptp"),
    "argmax" => |m, a| resume(m, a, "argmax"), "argmin" => |m, a| resume(m, a, "argmin"), "any" => |m, a| resume(m, a, "any"), "all" => |m, a| resume(m, a, "all"), "count_nonzero" => |m, a| resume(m, a, "count_nonzero"),
    "cumsum" => |m, a| par_ligne(m, a, "cumsum"), "cumprod" => |m, a| par_ligne(m, a, "cumprod"), "sort" => |m, a| par_ligne(m, a, "sort"), "argsort" => |m, a| par_ligne(m, a, "argsort"), "diff" => |m, a| par_ligne(m, a, "diff"), "flip" => |m, a| par_ligne(m, a, "flip"), "roll" => |m, a| par_ligne(m, a, "roll"),
    "gradient" => |m, a| { let v = du(m, a, "f")?; let mut b = Args::place(vec![v]); let g = par_ligne(m, &mut b, "gradient")?; match a.prend("dx") { None => Ok(g), Some(h) => { let h = if h.nombre().is_some() { h } else { let mut b = Args::place(vec![h]); par_ligne(m, &mut b, "gradient")? }; calcule("/", &g, &h).or_else(|e| m.faute(e)) } } },
    "add" => |m, a| deux(m, a, "+"), "subtract" => |m, a| deux(m, a, "-"), "multiply" => |m, a| deux(m, a, "*"), "divide" => |m, a| deux(m, a, "/"), "true_divide" => |m, a| deux(m, a, "/"), "floor_divide" => |m, a| deux(m, a, "//"), "power" => |m, a| deux(m, a, "**"), "mod" => |m, a| deux(m, a, "%"), "remainder" => |m, a| deux(m, a, "%"), "fmod" => |m, a| point_a_point(m, a, |x, y| x % y),
    "maximum" => |m, a| deux(m, a, "max"), "minimum" => |m, a| deux(m, a, "min"), "fmax" => |m, a| deux(m, a, "max"), "fmin" => |m, a| deux(m, a, "min"), "arctan2" => |m, a| deux(m, a, "atan2"), "hypot" => |m, a| deux(m, a, "hypot"), "heaviside" => |m, a| point_a_point(m, a, |x, y| if x > 0.0 { 1.0 } else if x < 0.0 { 0.0 } else { y }), "copysign" => |m, a| point_a_point(m, a, f64::copysign),
    "greater" => |m, a| deux(m, a, ">"), "less" => |m, a| deux(m, a, "<"), "greater_equal" => |m, a| deux(m, a, ">="), "less_equal" => |m, a| deux(m, a, "<="), "equal" => |m, a| deux(m, a, "=="), "not_equal" => |m, a| deux(m, a, "!="),
    "logical_and" => |m, a| point_a_point(m, a, |x, y| f64::from(u8::from(x != 0.0 && y != 0.0))).map(en_bool), "logical_or" => |m, a| point_a_point(m, a, |x, y| f64::from(u8::from(x != 0.0 || y != 0.0))).map(en_bool), "logical_xor" => |m, a| point_a_point(m, a, |x, y| f64::from(u8::from((x != 0.0) != (y != 0.0)))).map(en_bool), "logical_not" => |m, a| { let v = du(m, a, "x")?; partout(m, &v, |x| f64::from(u8::from(x == 0.0))).map(en_bool) },
    "isnan" => |m, a| { let v = du(m, a, "x")?; partout(m, &v, |x| f64::from(u8::from(x.is_nan()))).map(en_bool) }, "isinf" => |m, a| { let v = du(m, a, "x")?; partout(m, &v, |x| f64::from(u8::from(x.is_infinite()))).map(en_bool) }, "isfinite" => |m, a| { let v = du(m, a, "x")?; partout(m, &v, |x| f64::from(u8::from(x.is_finite()))).map(en_bool) },
    "isclose" => proche, "allclose" => |m, a| { let v = proche(m, a)?; resume(m, &mut Args::place(vec![v]), "all") }, "array_equal" => |m, a| { let (x, y) = (du(m, a, "a1")?, du(m, a, "a2")?); let (p, q) = (grille(m, &x)?, grille(m, &y)?); Ok(Valeur::Bool(p.forme == q.forme && p.nombres() == q.nombres())) },
    "dot" => |m, a| { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); if x.nombre().is_some() && y.nombre().is_some() { return calcule("*", &x, &y).or_else(|e| m.faute(e)); } produit(&x, &y).or_else(|e| m.faute(e)) }, "matmul" => |m, a| { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); produit(&x, &y).or_else(|e| m.faute(e)) }, "inner" => |m, a| { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); produit(&x, &y).or_else(|e| m.faute(e)) }, "vdot" => |m, a| { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); produit(&x, &y).or_else(|e| m.faute(e)) },
    "cross" => croise,
    "outer" => |m, a| { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); let (p, q) = (grille(m, &x)?, grille(m, &y)?); let r = |m: &Machine, r: Result<Rc<Tableau>, String>| r.or_else(|e| m.faute(e)); let (p, q) = (r(m, p.range(&[-1, 1]))?, r(m, q.range(&[1, -1]))?); Ok(Valeur::Tableau(r(m, tableau::applique("*", &p, &q))?)) },
    "kron" => |m, a| {
        let (x, y) = (du(m, a, "a")?, du(m, a, "b")?);
        let (p, q) = (grille(m, &x)?, grille(m, &y)?);
        if p.genre.max(q.genre) == Type::Complexe { return m.faute("Des nombres réels sont attendus."); }
        // Le plus petit prend des dimensions de taille 1, puis chaque case du premier porte une copie du second.
        let rang = p.forme.rang().max(q.forme.rang());
        let egal = |t: &Tableau| { let mut d = t.forme.liste(); while d.len() < rang { d.insert(0, 1); } d };
        let (c, d) = (egal(&p), egal(&q));
        let f = Forme::new(&c.iter().zip(&d).map(|(x, y)| x * y).collect::<Vec<_>>()).or_else(|e| m.faute(e))?;
        m.pas(f.nb() as u64 / 4)?;
        let (u, v, g) = (p.nombres(), q.nombres(), f.liste());
        let r = (0..f.nb()).map(|i| { let (mut i, mut a, mut b, mut sa, mut sb) = (i, 0, 0, 1, 1); for k in (0..rang).rev() { let x = i % g[k]; i /= g[k]; a += x / d[k] * sa; b += x % d[k] * sb; sa *= c[k]; sb *= d[k]; } u[a] * v[b] }).collect();
        Ok(Valeur::Tableau(Tableau::new(f, p.genre.max(q.genre), r)))
    },
    "trace" => |m, a| { let v = du(m, a, "a")?; match super::valeurs::matrice(&v) { Some(l) => { let r = Valeur::Reel(l.iter().enumerate().filter_map(|(k, x)| x.get(k)).sum()); Ok(if tableau::tableau(&v).is_some_and(|t| t.genre <= Type::Ent) { m_ent(r) } else { r }) } None => m.faute("Une matrice est attendue.") } },
    "transpose" => |m, a| { let v = du(m, a, "a")?; let t = grille(m, &v)?; match a.prend("axes") { Some(x) if !matches!(x, Valeur::Rien) => { let l = nombres(m, &x)?.iter().map(|x| *x as usize).collect::<Vec<_>>(); permute(m, &t, &l).map(Valeur::Tableau) } _ => Ok(Valeur::Tableau(t.transpose())) } },
    "swapaxes" => |m, a| { let v = du(m, a, "a")?; let (x, y) = (du(m, a, "axis1")?, du(m, a, "axis2")?); let t = grille(m, &v)?; let n = t.forme.rang() as i64; let mut l: Vec<usize> = (0..n as usize).collect(); let (x, y) = (m.entier(&x)?.rem_euclid(n.max(1)) as usize, m.entier(&y)?.rem_euclid(n.max(1)) as usize); if l.len() < 2 { return m.faute("Ce tableau n'a pas cette dimension."); } l.swap(x, y); permute(m, &t, &l).map(Valeur::Tableau) },
    "moveaxis" => |m, a| { let v = du(m, a, "a")?; let (x, y) = (du(m, a, "source")?, du(m, a, "destination")?); let t = grille(m, &v)?; let n = t.forme.rang().max(1) as i64; deplace(m, &t, m.entier(&x)?.rem_euclid(n) as usize, m.entier(&y)?.rem_euclid(n) as usize).map(Valeur::Tableau) },
    "reshape" => |m, a| { let v = du(m, a, "a")?; let f = du(m, a, "shape")?; let l = match f.entier() { Some(n) => vec![n], None => m.elements(&f)?.iter().map(|x| m.entier(x)).collect::<Res<_>>()? }; grille(m, &v)?.range(&l).map(Valeur::Tableau).or_else(|e| m.faute(e)) },
    "ravel" => |m, a| { let v = du(m, a, "a")?; grille(m, &v)?.range(&[-1]).map(Valeur::Tableau).or_else(|e| m.faute(e)) }, "squeeze" => |m, a| { let v = du(m, a, "a")?; let t = grille(m, &v)?; let l: Vec<i64> = t.forme.liste().iter().filter(|x| **x != 1).map(|x| *x as i64).collect(); t.range(&l).map(rend).or_else(|e| m.faute(e)) },
    "broadcast_to" => |m, a| { let v = du(m, a, "array")?; let f = du(m, a, "shape")?; let (t, f) = (grille(m, &v)?, forme(m, &f)?); m.pas(f.nb() as u64 / 8)?; tableau::etends(&t, f).map(Valeur::Tableau).or_else(|e| m.faute(e)) },
    "pad" => marge,
    "ix_" => |m, a| {
        // Une grille de rangs : chaque liste reçoit sa propre dimension.
        let l = std::mem::take(&mut a.p);
        let n = l.len();
        let mut r = Vec::with_capacity(n);
        for (k, v) in l.iter().enumerate() {
            let t = grille(m, v)?;
            let t = if t.genre == Type::Bool { Tableau::new(tableau::Forme::suite(t.nombres().iter().filter(|x| **x != 0.0).count()), Type::Ent, t.nombres().iter().enumerate().filter(|x| *x.1 != 0.0).map(|x| x.0 as f64).collect()) } else { t };
            let mut f = vec![1i64; n];
            f[k] = -1;
            r.push(Valeur::Tableau(t.range(&f).or_else(|e| m.faute(e))?));
        }
        Ok(tuple(r))
    },
    "expand_dims" => |m, a| { let v = du(m, a, "a")?; let x = du(m, a, "axis")?; let t = grille(m, &v)?; let mut l: Vec<i64> = t.forme.liste().iter().map(|x| *x as i64).collect(); let k = m.entier(&x)?; let k = if k < 0 { k + l.len() as i64 + 1 } else { k }.clamp(0, l.len() as i64) as usize; l.insert(k, 1); t.range(&l).map(Valeur::Tableau).or_else(|e| m.faute(e)) },
    "atleast_1d" => |m, a| { let v = du(m, a, "a")?; let t = grille(m, &v)?; if t.forme.rang() > 0 { return Ok(Valeur::Tableau(t)); } t.range(&[1]).map(Valeur::Tableau).or_else(|e| m.faute(e)) },
    "concatenate" => |m, a| assemble(m, a, "concatenate"), "stack" => |m, a| assemble(m, a, "stack"), "vstack" => |m, a| assemble(m, a, "vstack"), "hstack" => |m, a| assemble(m, a, "hstack"), "column_stack" => |m, a| assemble(m, a, "column_stack"),
    "append" => |m, a| { let (x, y) = (du(m, a, "arr")?, du(m, a, "values")?); let x_ = axe(m, a)?; let (mut p, mut q) = (grille(m, &x)?, grille(m, &y)?); let r = |m: &Machine, r: Result<Rc<Tableau>, String>| r.or_else(|e| m.faute(e)); if x_.is_none() { p = r(m, p.range(&[-1]))?; q = r(m, q.range(&[-1]))?; } Ok(Valeur::Tableau(r(m, tableau::joint(&[p, q], x_.unwrap_or(0)))?)) },
    "insert" => |m, a| { let (x, k, v) = (du(m, a, "arr")?, du(m, a, "obj")?, du(m, a, "values")?); let (mut l, k, v) = (nombres(m, &x)?, m.entier(&k)?, nombres(m, &v)?); let n = l.len() as i64; let k = if k < 0 { k + n } else { k }.clamp(0, n) as usize; l.splice(k..k, v); Ok(vecteur(l)) },
    "delete" => |m, a| { let (x, k) = (du(m, a, "arr")?, du(m, a, "obj")?); let x_ = axe(m, a)?; let t = grille(m, &x)?; let n = t.len() as i64; let k: Vec<usize> = nombres(m, &k)?.iter().map(|k| (*k as i64).rem_euclid(n.max(1)) as usize).collect(); if t.forme.rang() == 1 || x_ == Some(0) { let l: Vec<Rc<Tableau>> = (0..t.len()).filter(|i| !k.contains(i)).filter_map(|i| tableau::tableau(&t.element(i))).collect(); return tableau::empile(&l).map(Valeur::Tableau).or_else(|e| m.faute(e)); } m.faute("delete travaille sur une suite, ou sur les lignes (axis=0).") },
    "repeat" => |m, a| repete(m, a, false), "tile" => |m, a| repete(m, a, true),
    "clip" => |m, a| { let v = du(m, a, "a")?; let (x, y) = (a.prend("a_min").unwrap_or(Valeur::Rien), a.prend("a_max").unwrap_or(Valeur::Rien)); let (x, y) = (if let Valeur::Rien = x { f64::NEG_INFINITY } else { m.nombre(&x)? }, if let Valeur::Rien = y { f64::INFINITY } else { m.nombre(&y)? }); let e = tableau::tableau(&v).is_some_and(|t| t.genre <= Type::Ent) && (!x.is_finite() || x.fract() == 0.0) && (!y.is_finite() || y.fract() == 0.0); let r = partout(m, &v, |v| v.max(x).min(y))?; Ok(if e { m_ent(r) } else { r }) },
    "round" => |m, a| { let v = du(m, a, "a")?; let d = match a.prend("decimals") { Some(d) => m.entier(&d)?, None => 0 }; if let Some(x) = v.nombre() && !matches!(v, Valeur::Tableau(_)) { return reel(arrondi_juste(x, d as i32)); } arrondi(m, &v, d) }, "around" => |m, a| { let v = du(m, a, "a")?; let d = match a.prend("decimals") { Some(d) => m.entier(&d)?, None => 0 }; arrondi(m, &v, d) },
    "where" => |m, a| {
        let c = du(m, a, "condition")?;
        let t = grille(m, &c)?;
        let (Some(x), Some(y)) = (a.prend("x"), a.prend("y")) else {
            // Sans autre argument : les rangs des termes vrais, un tableau par dimension.
            let (d, l) = (t.forme.liste(), t.nombres());
            let mut r: Vec<Vec<f64>> = vec![Vec::new(); d.len().max(1)];
            for (i, x) in l.iter().enumerate() { if *x != 0.0 { let mut i = i; for k in (0..d.len()).rev() { r[k].push((i % d[k]) as f64); i /= d[k]; } } }
            return Ok(tuple(r.into_iter().map(|l| Valeur::Tableau(Tableau::new(Forme::suite(l.len()), Type::Ent, l))).collect()));
        };
        if t.forme.rang() == 0 && (tableau::tableau(&x).is_none() || tableau::tableau(&y).is_none()) { return Ok(if c.vrai() { x } else { y }); }
        let (p, q) = (grille(m, &x)?, grille(m, &y)?);
        Ok(rend(tableau::noyau::selon(&t, &p, &q).or_else(|e| m.faute(e))?))
    },
    "nonzero" => |m, a| { let v = du(m, a, "a")?; let f = module("np", "where").unwrap_or(Valeur::Rien); m.rappelle(&f, vec![v]) }, "flatnonzero" => |m, a| { let v = du(m, a, "a")?; let l = grille(m, &v)?.nombres(); let r: Vec<f64> = l.iter().enumerate().filter(|x| *x.1 != 0.0).map(|x| x.0 as f64).collect(); Ok(Valeur::Tableau(Tableau::new(Forme::suite(r.len()), Type::Ent, r))) },
    "lexsort" => |m, a| {
        // La dernière clé compte d'abord, comme dans numpy.
        let v = du(m, a, "keys")?;
        let cles = m.elements(&v)?.iter().map(|k| grille(m, k).map(|t| t.nombres())).collect::<Res<Vec<_>>>()?;
        let n = cles.first().map_or(0, Vec::len);
        if cles.iter().any(|c| c.len() != n) { return m.faute("Ces clés n'ont pas la même longueur."); }
        m.pas((n * cles.len()) as u64)?;
        let mut l: Vec<usize> = (0..n).collect();
        l.sort_by(|a, b| cles.iter().rev().fold(std::cmp::Ordering::Equal, |o, c| o.then(c[*a].total_cmp(&c[*b]))));
        Ok(Valeur::Tableau(Tableau::new(Forme::suite(n), Type::Ent, l.into_iter().map(|x| x as f64).collect())))
    },
    "argwhere" => |m, a| { let v = du(m, a, "a")?; let t = grille(m, &v)?; let (d, l) = (t.forme.liste(), t.nombres()); let mut r = Vec::new(); for (i, x) in l.iter().enumerate() { if *x != 0.0 { let mut c = vec![0.0; d.len()]; let mut i = i; for k in (0..d.len()).rev() { c[k] = (i % d[k]) as f64; i /= d[k]; } r.extend(c); } } let n = r.len() / d.len().max(1); Ok(Valeur::Tableau(Tableau::new(Forme::new(&[n, d.len()]).or_else(|e| m.faute(e))?, Type::Ent, r))) },
    "unique" => |m, a| { let v = du(m, a, "ar")?; let t = grille(m, &v)?; let mut l = t.nombres(); l.sort_by(f64::total_cmp); let c = a.nomme("return_counts").is_some_and(|v| v.vrai()); let mut r: Vec<(f64, f64)> = Vec::new(); for x in l { match r.last_mut() { Some(y) if y.0 == x => y.1 += 1.0, _ => r.push((x, 1.0)) } } let n = Forme::suite(r.len()); let u = Valeur::Tableau(Tableau::new(n, t.genre, r.iter().map(|x| x.0).collect())); Ok(if c { tuple(vec![u, Valeur::Tableau(Tableau::new(n, Type::Ent, r.iter().map(|x| x.1).collect()))]) } else { u }) },
    "real" => |m, a| partie(m, a, "real"), "imag" => |m, a| partie(m, a, "imag"), "angle" => |m, a| partie(m, a, "angle"), "conj" => |m, a| partie(m, a, "conj"), "conjugate" => |m, a| partie(m, a, "conj"),
    "polyval" => |m, a| { let (p, x) = (du(m, a, "p")?, du(m, a, "x")?); let p = nombres(m, &p)?; if let Valeur::Complexe(..) = x { let mut s = Valeur::Complexe(0.0, 0.0); for c in p { s = calcule("*", &s, &x).and_then(|s| calcule("+", &s, &Valeur::Reel(c))).or_else(|e| m.faute(e))?; } return Ok(s); } partout(m, &x, |x| p.iter().fold(0.0, |s, c| s * x + c)) },
    "polyfit" => |m, a| { let (x, y, d) = (du(m, a, "x")?, du(m, a, "y")?, du(m, a, "deg")?); let (x, y, d) = (nombres(m, &x)?, nombres(m, &y)?, m.compte(&d, 20)?); if x.len() != y.len() || x.len() <= d { return m.faute("polyfit attend deux suites de même longueur, plus longues que le degré."); } let l: Vec<Vec<f64>> = x.iter().map(|x| (0..=d).rev().map(|k| x.powi(k as i32)).collect()).collect(); match moindres_carres(&l, &y.iter().map(|y| vec![*y]).collect::<Vec<_>>()) { Some(r) => Ok(vecteur(r.into_iter().map(|l| l[0]).collect::<Vec<_>>())), None => m.faute("Ces points ne déterminent pas un polynôme de ce degré.") } },
    "roots" => |m, a| { let v = du(m, a, "p")?; let l = nombres(m, &v)?; let r = racines(&l); m.pas(l.len() as u64 * 500)?; Ok(if r.iter().all(|z| z.1.abs() < 1e-10 * (1.0 + z.0.abs())) { vecteur(r.iter().map(|z| z.0).collect::<Vec<_>>()) } else { Valeur::Tableau(Tableau::new(Forme::suite(r.len()), Type::Complexe, r.iter().flat_map(|z| [z.0, z.1]).collect())) }) },
    "poly1d" => |m, a| { let v = du(m, a, "c")?; Ok(Valeur::Liee(Rc::new((module("np", "polyval").unwrap_or(Valeur::Rien), vec![vecteur(nombres(m, &v)?)], Vec::new())))) },
    "polyder" => |m, a| { let v = du(m, a, "p")?; let l = nombres(m, &v)?; let n = l.len(); Ok(vecteur(l.iter().take(n.saturating_sub(1)).enumerate().map(|(k, c)| c * (n - 1 - k) as f64).collect::<Vec<_>>())) }, "polyint" => |m, a| { let v = du(m, a, "p")?; let l = nombres(m, &v)?; let n = l.len(); let mut r: Vec<f64> = l.iter().enumerate().map(|(k, c)| c / (n - k) as f64).collect(); r.push(0.0); Ok(vecteur(r)) },
    "polymul" => |m, a| produit_polynomes(m, a), "polyadd" => |m, a| { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); let (mut x, mut y) = (nombres(m, &x)?, nombres(m, &y)?); while x.len() < y.len() { x.insert(0, 0.0); } while y.len() < x.len() { y.insert(0, 0.0); } Ok(vecteur(x.iter().zip(&y).map(|(p, q)| p + q).collect::<Vec<_>>())) }, "convolve" => |m, a| produit_polynomes(m, a),
    "interp" => |m, a| { let v = du(m, a, "x")?; let (x, y) = (du(m, a, "xp")?, du(m, a, "fp")?); let (x, y) = (nombres(m, &x)?, nombres(m, &y)?); if x.len() != y.len() || x.is_empty() { return m.faute("interp attend deux suites de même longueur."); } partout(m, &v, |v| { let k = x.partition_point(|q| *q <= v); if k == 0 { y[0] } else if k == x.len() { y[k - 1] } else { geo::mele(y[k - 1], y[k], (v - x[k - 1]) / (x[k] - x[k - 1])) } }) },
    "trapezoid" => trapezes, "trapz" => trapezes,
    "searchsorted" => |m, a| { let (l, v) = (du(m, a, "a")?, du(m, a, "v")?); let droite = a.nomme("side").is_some_and(|v| v.montre() == "right"); let l = nombres(m, &l)?; partout(m, &v, |v| l.partition_point(|x| if droite { *x <= v } else { *x < v }) as f64).map(m_ent) }, "digitize" => |m, a| { let (v, l) = (du(m, a, "x")?, du(m, a, "bins")?); let l = nombres(m, &l)?; partout(m, &v, |v| l.partition_point(|x| *x <= v) as f64).map(m_ent) },
    "histogram" => |m, a| {
        let v = du(m, a, "a")?;
        let l = nombres(m, &v)?;
        let (b, r, dens) = (a.prend("bins").unwrap_or(Valeur::Ent(10)), a.prend("range"), a.nomme("density").is_some_and(|v| v.vrai()));
        let (x, y) = match r { Some(r) if !matches!(r, Valeur::Rien) => { let r = nombres(m, &r)?; if r.len() != 2 { return m.faute("range attend deux bornes."); } (r[0], r[1]) } _ => (l.iter().copied().fold(f64::INFINITY, f64::min), l.iter().copied().fold(f64::NEG_INFINITY, f64::max)) };
        let e: Vec<f64> = if b.nombre().is_some() { let n = m.compte(&b, 100_000)?.max(1); let (x, y) = if x == y || !x.is_finite() { (x.min(0.0) - 0.5, y.max(0.0) + 0.5) } else { (x, y) }; (0..=n).map(|k| x + (y - x) * k as f64 / n as f64).collect() } else { nombres(m, &b)? };
        if e.len() < 2 { return m.faute("Au moins deux bornes sont attendues."); }
        let mut c = vec![0.0; e.len() - 1];
        for x in &l { let k = e.partition_point(|b| b <= x); if k > 0 && k < e.len() { c[k - 1] += 1.0; } else if *x == e[e.len() - 1] { let n = c.len(); c[n - 1] += 1.0; } }
        let total: f64 = c.iter().sum();
        let h = if dens { vecteur(c.iter().zip(e.windows(2)).map(|(c, w)| c / total / (w[1] - w[0])).collect::<Vec<_>>()) } else { Valeur::Tableau(Tableau::new(Forme::suite(c.len()), Type::Ent, c)) };
        Ok(tuple(vec![h, vecteur(e)]))
    },
    "bincount" => |m, a| { let v = du(m, a, "x")?; let l = nombres(m, &v)?; let n = l.iter().copied().fold(-1.0, f64::max); if n > 1e6 || l.iter().any(|x| *x < 0.0) { return m.faute("bincount attend de petits entiers positifs."); } let min = a.nomme("minlength").and_then(|v| v.entier()).unwrap_or(0).clamp(0, 1_000_000) as usize; let mut r = vec![0.0; ((n + 1.0) as usize).max(min)]; for x in l { r[x as usize] += 1.0; } Ok(Valeur::Tableau(Tableau::new(Forme::suite(r.len()), Type::Ent, r))) },
    "corrcoef" => |m, a| { let (x, y) = (du(m, a, "x")?, du(m, a, "y")?); let (x, y) = (nombres(m, &x)?, nombres(m, &y)?); if x.len() != y.len() || x.len() < 2 { return m.faute("corrcoef attend deux suites de même longueur."); } let (p, q) = (moyenne(&x), moyenne(&y)); let c = x.iter().zip(&y).map(|(a, b)| (a - p) * (b - q)).sum::<f64>() / x.len() as f64 / (variance(&x, 0.0) * variance(&y, 0.0)).sqrt(); Ok(Valeur::Tableau(Tableau::grille(&[vec![1.0, c], vec![c, 1.0]]))) },
    "triu" => |m, a| triangle(m, a, true), "tril" => |m, a| triangle(m, a, false),
    "vectorize" => |m, a| { let f = du(m, a, "pyfunc")?; a.nomme("otypes"); let _ = m; Ok(Valeur::Liee(Rc::new((Valeur::Native(&VECTORISE), vec![f], Vec::new())))) },
    "apply_along_axis" => |m, a| { let (f, x, v) = (du(m, a, "func1d")?, du(m, a, "axis")?, du(m, a, "arr")?); let t = grille(m, &v)?; if t.forme.rang() != 2 { return m.faute("apply_along_axis attend une matrice."); } let t = if m.entier(&x)? == 0 { t.transpose() } else { t }; let mut r = Vec::new(); for k in 0..t.len() { r.push(m.rappelle(&f, vec![t.element(k)])?); } Ok(Valeur::Tableau(grille(m, &liste(r))?)) },
    "fromfunction" => |m, a| { let (f, s) = (du(m, a, "function")?, du(m, a, "shape")?); a.nomme("dtype"); let g = forme(m, &s)?; let d = g.liste(); let l = (0..d.len()).map(|k| { let dedans: usize = d[k + 1..].iter().product(); Valeur::Tableau(Tableau::new(g, Type::Reel, (0..g.nb()).map(|i| (i / dedans % d[k]) as f64).collect())) }).collect(); m.rappelle(&f, l) },
    "fromiter" => |m, a| { let v = du(m, a, "iter")?; let l = liste(m.elements(&v)?); let t = grille(m, &l)?; pose_type(m, a, t) },
    "gcd" => |m, a| point_a_point(m, a, |x, y| { let (mut x, mut y) = (x.abs(), y.abs()); while y != 0.0 { (x, y) = (y, x % y); } x }).map(m_ent), "lcm" => |m, a| point_a_point(m, a, |x, y| { let (mut p, mut q) = (x.abs(), y.abs()); while q != 0.0 { (p, q) = (q, p % q); } if p == 0.0 { 0.0 } else { (x / p * y).abs() } }).map(m_ent),
    "ndarray" => |m, _| m.faute("Écrivez np.array(…) pour créer un tableau."), "float64" => |m, a| type_partout(m, a, "float64"), "float32" => |m, a| type_partout(m, a, "float32"), "float16" => |m, a| type_partout(m, a, "float16"), "int64" => |m, a| type_partout(m, a, "int64"), "int32" => |m, a| type_partout(m, a, "int32"), "int16" => |m, a| type_partout(m, a, "int16"), "int8" => |m, a| type_partout(m, a, "int8"), "uint8" => |m, a| type_partout(m, a, "uint8"), "uint16" => |m, a| type_partout(m, a, "uint16"), "uint32" => |m, a| type_partout(m, a, "uint32"), "bool_" => |m, a| { let v = du(m, a, "x")?; m.verite(&v).map(Valeur::Bool) }, "complex128" => |m, a| { let v = du(m, a, "x")?; let z = complexe(m, &v)?; Ok(Valeur::Complexe(z.0, z.1)) }, "floating" => |m, _| m.faute("np.floating est un genre, pas une fonction."), "integer" => |m, _| m.faute("np.integer est un genre, pas une fonction."),
    "isscalar" => |m, a| { let v = du(m, a, "x")?; Ok(Valeur::Bool(!matches!(v, Valeur::Tableau(_)) && (v.nombre().is_some() || matches!(v, Valeur::Complexe(..) | Valeur::Texte(_))))) }, "shape" => |m, a| { let v = du(m, a, "a")?; let t = grille(m, &v)?; Ok(tuple(t.forme.liste().iter().map(|x| Valeur::Ent(*x as i64)).collect())) }, "size" => |m, a| { let v = du(m, a, "a")?; Ok(Valeur::Ent(grille(m, &v)?.forme.nb() as i64)) }, "ndim" => |m, a| { let v = du(m, a, "a")?; Ok(Valeur::Ent(grille(m, &v)?.forme.rang() as i64)) },
    "seterr" => |_, a| { *a = Args::default(); Ok(Valeur::Rien) }, "set_printoptions" => |_, a| { *a = Args::default(); Ok(Valeur::Rien) },
];
static VECTORISE: Native = Native { nom: "vectorize.applique", f: |m, a| {
    let f = du(m, a, "f")?;
    let l = std::mem::take(&mut a.p);
    if l.iter().all(|v| v.nombre().is_some() || matches!(v, Valeur::Complexe(..))) { return m.rappelle(&f, l); }
    let t = l.iter().map(|v| grille(m, v)).collect::<Res<Vec<_>>>()?;
    let n = t.iter().map(|t| t.forme.nb()).max().unwrap_or(0);
    let forme = t.iter().find(|t| t.forme.nb() == n).map_or(Forme::default(), |t| t.forme);
    let e = t.iter().map(|t| t.range(&[-1]).or_else(|e| m.faute(e))).collect::<Res<Vec<_>>>()?;
    let mut r = Vec::with_capacity(n);
    for i in 0..n { let l = e.iter().map(|t| t.element(if t.len() == 1 { 0 } else { i.min(t.len() - 1) })).collect(); r.push(m.rappelle(&f, l)?); }
    let r = grille(m, &liste(r))?;
    r.range(&forme.liste().iter().map(|x| *x as i64).collect::<Vec<_>>()).map(Valeur::Tableau).or_else(|e| m.faute(e))
}, reelle: None };
impl Type { fn max_reel(self) -> Type { if self == Type::Complexe { Type::Reel } else { self } } }
pub(super) fn en_bool(v: Valeur) -> Valeur { match v { Valeur::Tableau(t) => Valeur::Tableau(t.converti(Type::Bool)), v => Valeur::Bool(v.vrai()) } }
/// Produit vectoriel de deux vecteurs, ou ligne par ligne. Deux vecteurs du plan donnent un nombre.
fn croise(m: &mut Machine, a: &mut Args) -> Res<Valeur> {
    let (x, y) = (du(m, a, "a")?, du(m, a, "b")?);
    a.nomme("axis");
    let (p, q) = (grille(m, &x)?, grille(m, &y)?);
    let bout = |t: &Tableau| t.forme.dims().last().map_or(0, |n| *n as usize);
    let (cp, cq) = (bout(&p), bout(&q));
    if !(2..=3).contains(&cp) || !(2..=3).contains(&cq) || p.genre.max(q.genre) == Type::Complexe { return m.faute("Le produit vectoriel attend deux vecteurs de 2 ou 3 nombres."); }
    // Les suites de vecteurs s'étalent l'une sur l'autre, comme deux tableaux que l'on ajoute.
    let suite = |t: &Tableau| { let mut l = t.forme.liste(); l.pop(); Forme::new(&l).unwrap_or_default() };
    let Some(commune) = tableau::commune(&suite(&p), &suite(&q)) else { return m.faute(format!("Des vecteurs de forme {} et {} ne vont pas ensemble.", p.forme.montre(), q.forme.montre())) };
    let large = |m: &Machine, t: Rc<Tableau>, c: usize| -> Res<Rc<Tableau>> { if suite(&t) == commune { Ok(t) } else { tableau::etends(&t, Forme::new(&[commune.liste(), vec![c]].concat()).or_else(|e| m.faute(e))?).or_else(|e| m.faute(e)) } };
    let (p, q) = (large(m, p, cp)?, large(m, q, cq)?);
    let (u, v, n) = (p.nombres(), q.nombres(), commune.nb());
    m.pas(n as u64 / 4)?;
    let lit = |l: &[f64], c: usize, k: usize| [l[k * c], l[k * c + 1], if c == 3 { l[k * c + 2] } else { 0.0 }];
    let plan = cp == 2 && cq == 2;
    let mut r = Vec::with_capacity(3 * n);
    for k in 0..n {
        let w = geo::vectoriel(lit(&u, cp, k), lit(&v, cq, k));
        if plan { r.push(w[2]); } else { r.extend(w); }
    }
    let mut f = commune.liste();
    if !plan { f.push(3); }
    let f = Forme::new(&f).or_else(|e| m.faute(e))?;
    Ok(rend(Tableau::new(f, p.genre.max(q.genre).max(Type::Ent), r)))
}
fn identite(m: &mut Machine, a: &mut Args) -> Res<Valeur> { let v = a.prend("N").unwrap_or(Valeur::Ent(3)); let n = m.compte(&v, 1000)?; let c = match a.prend("M") { Some(v) if v.entier().is_some() => m.compte(&v, 1000)?, _ => n }; let k = match a.nomme("k") { Some(v) => m.entier(&v)?, None => 0 }; a.nomme("dtype"); Ok(Valeur::Tableau(Tableau::new(Forme::new(&[n, c]).or_else(|e| m.faute(e))?, Type::Reel, (0..n * c).map(|i| f64::from(u8::from((i % c.max(1)) as i64 == (i / c.max(1)) as i64 + k))).collect()))) }
fn triangle(m: &mut Machine, a: &mut Args, haut: bool) -> Res<Valeur> { let v = du(m, a, "m")?; let k = match a.prend("k") { Some(k) => m.entier(&k)?, None => 0 }; let t = grille(m, &v)?; if t.forme.rang() != 2 { return m.faute("Une matrice est attendue."); } let c = t.forme.liste()[1]; Ok(Valeur::Tableau(Tableau::new(t.forme, t.genre, t.nombres().into_iter().enumerate().map(|(i, x)| { let d = (i % c) as i64 - (i / c) as i64; if if haut { d >= k } else { d <= k } { x } else { 0.0 } }).collect()))) }
fn trapezes(m: &mut Machine, a: &mut Args) -> Res<Valeur> { let y = du(m, a, "y")?; let y = nombres(m, &y)?; let x = a.prend("x"); let d = m.place_nombre(a, "dx", 1.0)?; match x { Some(x) if !matches!(x, Valeur::Rien) => { let x = nombres(m, &x)?; if x.len() != y.len() { return m.faute("Deux suites de même longueur sont attendues."); } reel(x.windows(2).zip(y.windows(2)).map(|(x, y)| (x[1] - x[0]) * (y[0] + y[1]) / 2.0).sum()) } _ => reel(y.windows(2).map(|y| d * (y[0] + y[1]) / 2.0).sum()) } }
fn produit_polynomes(m: &mut Machine, a: &mut Args) -> Res<Valeur> { let (x, y) = (du(m, a, "a")?, du(m, a, "v")?); let (x, y) = (nombres(m, &x)?, nombres(m, &y)?); let mode = a.prend("mode").map(|v| v.montre()); if x.is_empty() || y.is_empty() { return m.faute("Une suite de nombres non vide est attendue."); } m.pas((x.len() * y.len()) as u64 / 8)?; let mut r = vec![0.0; x.len() + y.len() - 1]; for (i, p) in x.iter().enumerate() { for (j, q) in y.iter().enumerate() { r[i + j] += p * q; } } let (l, c) = (x.len().max(y.len()), x.len().min(y.len())); Ok(vecteur(match mode.as_deref() { Some("same") => r[(c - 1) / 2..(c - 1) / 2 + l].to_vec(), Some("valid") => r[c - 1..l].to_vec(), _ => r })) }

/* ---------- algèbre linéaire ---------- */
fn carree(m: &mut Machine, a: &mut Args) -> Res<Vec<Vec<f64>>> { let v = du(m, a, "a")?; match super::valeurs::matrice(&v) { Some(l) if l.len() == l[0].len() && l.len() <= 200 => Ok(l), _ => m.faute("Une matrice carrée est attendue.") } }
/// Pivot de Gauss : réduit `m`, applique les mêmes gestes à `r`, et rend le déterminant.
fn gauss(m: &mut [Vec<f64>], r: &mut [Vec<f64>]) -> f64 {
    let (n, mut det) = (m.len(), 1.0);
    let taille = m.iter().flatten().fold(0.0f64, |s, x| s.max(x.abs()));
    for c in 0..n {
        let p = (c..n).max_by(|i, j| m[*i][c].abs().total_cmp(&m[*j][c].abs())).unwrap_or(c);
        if m[p][c].abs() <= 1e-14 * taille { return 0.0; }
        if p != c { m.swap(p, c); r.swap(p, c); det = -det; }
        det *= m[c][c];
        let q = m[c][c];
        for x in m[c].iter_mut().chain(r[c].iter_mut()) { *x /= q; }
        for i in 0..n { if i != c { let f = m[i][c]; if f == 0.0 { continue; } let (x, y) = (m[c].clone(), r[c].clone()); for (z, w) in m[i].iter_mut().zip(&x) { *z -= f * w; } for (z, w) in r[i].iter_mut().zip(&y) { *z -= f * w; } } }
    }
    det
}
fn moindres_carres(l: &[Vec<f64>], y: &[Vec<f64>]) -> Option<Vec<Vec<f64>>> {
    // Orthogonalisation (Gram-Schmidt repris) : plus sûre que les équations normales.
    let (n, k) = (l.len(), l.first()?.len());
    let mut q: Vec<Vec<f64>> = Vec::new();
    let mut r = vec![vec![0.0; k]; k];
    for j in 0..k {
        let mut v: Vec<f64> = l.iter().map(|x| x[j]).collect();
        for _ in 0..2 { for (i, u) in q.iter().enumerate() { let s: f64 = u.iter().zip(&v).map(|(a, b)| a * b).sum(); r[i][j] += s; for (a, b) in v.iter_mut().zip(u) { *a -= s * b; } } }
        let d = v.iter().map(|x| x * x).sum::<f64>().sqrt();
        if d < 1e-13 * (n as f64).sqrt() { return None; }
        r[j][j] = d;
        q.push(v.into_iter().map(|x| x / d).collect());
    }
    let c = y.first()?.len();
    let mut s = vec![vec![0.0; c]; k];
    for t in 0..c { for j in (0..k).rev() { let b: f64 = q[j].iter().zip(y).map(|(a, y)| a * y[t]).sum(); s[j][t] = (b - (j + 1..k).map(|i| r[j][i] * s[i][t]).sum::<f64>()) / r[j][j]; } }
    Some(s)
}
/// Racines d'un polynôme, toutes ensemble (Durand-Kerner).
fn racines(l: &[f64]) -> Vec<C> {
    let l: Vec<f64> = l.iter().copied().skip_while(|x| *x == 0.0).collect();
    let nulles = l.iter().rev().take_while(|x| **x == 0.0).count();
    let l = &l[..l.len() - nulles];
    if l.len() < 2 { return vec![(0.0, 0.0); nulles]; }
    let c: Vec<f64> = l.iter().map(|x| x / l[0]).collect();
    let n = c.len() - 1;
    let par = |a: C, b: C| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let r0 = 1.0 + c[1..].iter().fold(0.0f64, |s, x| s.max(x.abs()));
    let mut z: Vec<C> = (0..n).map(|k| { let t = TAU * k as f64 / n as f64 + 0.4; (r0.min(3.0) * t.cos(), r0.min(3.0) * t.sin()) }).collect();
    for _ in 0..500 {
        let mut e = 0.0f64;
        for k in 0..n {
            let p = c.iter().fold((0.0, 0.0), |s, x| { let s = par(s, z[k]); (s.0 + x, s.1) });
            let d = (0..n).filter(|j| *j != k).fold((1.0, 0.0), |s, j| par(s, (z[k].0 - z[j].0, z[k].1 - z[j].1)));
            let q = d.0 * d.0 + d.1 * d.1;
            if q == 0.0 { z[k].0 += 1e-6; e = 1.0; continue; }
            let w = ((p.0 * d.0 + p.1 * d.1) / q, (p.1 * d.0 - p.0 * d.1) / q);
            z[k] = (z[k].0 - w.0, z[k].1 - w.1);
            e = e.max(w.0.hypot(w.1));
        }
        if e < 1e-14 { break; }
    }
    for x in &mut z { if x.1.abs() < 1e-9 * (1.0 + x.0.abs()) { x.1 = 0.0; } }
    z.extend(std::iter::repeat_n((0.0, 0.0), nulles));
    z.sort_by(|a, b| b.0.total_cmp(&a.0).then(b.1.total_cmp(&a.1)));
    z
}
/// Valeurs et vecteurs propres d'une matrice symétrique (Jacobi).
fn propres_symetrique(m: &[Vec<f64>]) -> (Vec<f64>, Vec<Vec<f64>>) {
    let n = m.len();
    let mut a = m.to_vec();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect();
    for _ in 0..100 {
        let hors: f64 = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| a[i][j] * a[i][j]).sum();
        if hors < 1e-28 * (1.0 + a.iter().flatten().map(|x| x * x).sum::<f64>()) { break; }
        for p in 0..n { for q in p + 1..n {
            if a[p][q] == 0.0 { continue; }
            let t = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = if t >= 0.0 { 1.0 } else { -1.0 } / (t.abs() + (t * t + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for l in a.iter_mut() { let (x, y) = (l[p], l[q]); l[p] = c * x - s * y; l[q] = s * x + c * y; }
            for k in 0..n { let (x, y) = (a[p][k], a[q][k]); a[p][k] = c * x - s * y; a[q][k] = s * x + c * y; }
            for l in v.iter_mut() { let (x, y) = (l[p], l[q]); l[p] = c * x - s * y; l[q] = s * x + c * y; }
        } }
    }
    let mut o: Vec<usize> = (0..n).collect();
    o.sort_by(|i, j| a[*i][*i].total_cmp(&a[*j][*j]));
    // Signe de chaque vecteur : son plus grand terme est positif.
    let signe = |k: usize| { let x = v.iter().map(|l| l[k]).max_by(|a, b| a.abs().total_cmp(&b.abs())).unwrap_or(1.0); if x < 0.0 { -1.0 } else { 1.0 } };
    (o.iter().map(|k| a[*k][*k]).collect(), (0..n).map(|i| o.iter().map(|k| signe(*k) * v[i][*k]).collect()).collect())
}
/// Coefficients du polynôme caractéristique (Faddeev-Le Verrier).
fn caracteristique(m: &[Vec<f64>]) -> Vec<f64> {
    let n = m.len();
    let mut c = vec![1.0];
    let mut a = vec![vec![0.0; n]; n];
    for k in 1..=n { for (i, l) in a.iter_mut().enumerate() { l[i] += c[k - 1]; } a = (0..n).map(|i| (0..n).map(|j| (0..n).map(|t| m[i][t] * a[t][j]).sum()).collect()).collect(); c.push(-(0..n).map(|i| a[i][i]).sum::<f64>() / k as f64); }
    c
}
/// Matrice à deux lignes, valeurs propres réelles : dans l'ordre et avec les signes que rend numpy (rotation de LAPACK, dlanv2).
fn propres_deux(l: &[Vec<f64>]) -> Option<([f64; 2], [[f64; 2]; 2])> {
    let ([a, b], [c, d]) = ([l[0][0], l[0][1]], [l[1][0], l[1][1]]);
    if c == 0.0 { let v = if a == d { [-1.0, 0.0] } else { let x = b / (d - a); let n = x.hypot(1.0); [x / n, 1.0 / n] }; return Some(([a, d], [[1.0, if b == 0.0 { 0.0 } else { v[0] }], [0.0, if b == 0.0 { 1.0 } else { v[1] }]])); }
    if b == 0.0 { let x = c / (a - d); let n = x.hypot(1.0); return (a != d).then_some(([d, a], [[0.0, 1.0 / n], [1.0, x / n]])); }
    let p = 0.5 * (a - d);
    let (grand, petit) = (b.abs().max(c.abs()), b.abs().min(c.abs()) * b.signum() * c.signum());
    let echelle = p.abs().max(grand);
    let z = p / echelle * p + grand / echelle * petit;
    if z < 4.0 * f64::EPSILON { return None; }
    let z = p + (echelle.sqrt() * z.sqrt()).copysign(if p == 0.0 { 1.0 } else { p });
    let (r1, r2) = (d + z, d - grand / z * petit);
    let t = c.hypot(z);
    let (cs, sn) = (z / t, c / t);
    // Le second vecteur : celui de la matrice triangulaire, ramené par la même rotation.
    let x = -(b - c) / (r1 - r2);
    let v = [cs * x - sn, sn * x + cs];
    let n = v[0].hypot(v[1]);
    Some(([r1, r2], [[cs, v[0] / n], [sn, v[1] / n]]))
}
fn propres(m: &mut Machine, a: &mut Args, vecteurs: bool, libre: bool) -> Res<Valeur> {
    let l = carree(m, a)?;
    let n = l.len();
    if libre && n == 2 && l.iter().flatten().all(|x| x.is_finite()) && let Some((w, v)) = propres_deux(&l) {
        let w = vecteur(w.to_vec());
        return Ok(if vecteurs { tuple(vec![w, Valeur::Tableau(Tableau::grille(&v.map(|l| l.to_vec())))]) } else { w });
    }
    m.pas((n * n * n) as u64 * 20)?;
    let symetrique = (0..n).all(|i| (0..i).all(|j| (l[i][j] - l[j][i]).abs() <= 1e-12 * (1.0 + l[i][j].abs())));
    if symetrique { let (w, v) = propres_symetrique(&l); let w = vecteur(w); return Ok(if vecteurs { tuple(vec![w, Valeur::Tableau(Tableau::grille(&v))]) } else { w }); }
    if n > 12 { return m.faute("Les valeurs propres d'une matrice non symétrique se calculent ici jusqu'à 12 lignes."); }
    let z = racines(&caracteristique(&l));
    let reels = z.iter().all(|z| z.1 == 0.0);
    let w = if reels { vecteur(z.iter().map(|z| z.0).collect::<Vec<_>>()) } else { Valeur::Tableau(Tableau::new(Forme::suite(n), Type::Complexe, z.iter().flat_map(|z| [z.0, z.1]).collect())) };
    if !vecteurs { return Ok(w); }
    // Chaque vecteur propre : le noyau de M − λ, par itération inverse sur une matrice réelle de taille double.
    let mut cols: Vec<Vec<C>> = Vec::new();
    for (k, z) in z.iter().enumerate() {
        let d = 1e-9 * (1.0 + z.0.hypot(z.1));
        let g: Vec<Vec<f64>> = (0..2 * n).map(|i| (0..2 * n).map(|j| { let (p, q, x) = (i % n, j % n, if i / n == j / n { l[i % n][j % n] } else { 0.0 }); x - if p == q { if i / n == j / n { z.0 + d } else if i < n { -z.1 } else { z.1 } } else { 0.0 } }).collect()).collect();
        let mut v: Vec<f64> = (0..2 * n).map(|i| if i < n { 1.0 + 0.37 * ((i * 7 + k * 3) % 5) as f64 } else { 0.0 }).collect();
        for _ in 0..4 { let mut g = g.clone(); let mut b: Vec<Vec<f64>> = v.iter().map(|x| vec![*x]).collect(); if gauss(&mut g, &mut b) == 0.0 { break; } v = b.into_iter().map(|x| x[0]).collect(); let s = v.iter().map(|x| x * x).sum::<f64>().sqrt(); for x in &mut v { *x /= s; } }
        // Phase : le plus grand terme devient réel et positif.
        let mut c: Vec<C> = (0..n).map(|i| (v[i], v[i + n])).collect();
        let g = c.iter().copied().max_by(|a, b| a.0.hypot(a.1).total_cmp(&b.0.hypot(b.1))).unwrap_or((1.0, 0.0));
        let r = g.0.hypot(g.1);
        if r > 0.0 { for x in &mut c { *x = ((x.0 * g.0 + x.1 * g.1) / r, (x.1 * g.0 - x.0 * g.1) / r); } }
        // Le reste du calcul, cent mille fois plus petit que la précision, est un vrai zéro.
        let plus = c.iter().map(|x| x.0.abs().max(x.1.abs())).fold(0.0, f64::max) * 1e-20;
        for x in &mut c { if x.0.abs() < plus { x.0 = 0.0; } if x.1.abs() < plus { x.1 = 0.0; } }
        cols.push(c);
    }
    let f = Forme::new(&[n, n]).or_else(|e| m.faute(e))?;
    Ok(tuple(vec![w, Valeur::Tableau(if reels { Tableau::new(f, Type::Reel, (0..n).flat_map(|i| cols.iter().map(move |c| c[i].0)).collect()) } else { Tableau::new(f, Type::Complexe, (0..n).flat_map(|i| cols.iter().flat_map(move |c| [c[i].0, c[i].1])).collect()) })]))
}
static LINALG: &[Native] = natives![
    "norm" => |m, a| {
        let v = du(m, a, "x")?;
        let ordre = a.prend("ord").filter(|v| !matches!(v, Valeur::Rien)).and_then(|v| v.nombre()).unwrap_or(2.0);
        let t = grille(m, &v)?;
        let t = if t.genre == Type::Complexe { Tableau::new(t.forme, Type::Reel, t.nombres().chunks(2).map(|c| c[0].hypot(c[1])).collect()) } else { t };
        let (x, g) = (axe(m, a)?, a.nomme("keepdims").is_some_and(|v| v.vrai()));
        if x.is_none() && t.est_vide() { return reel(0.0); }
        let f = move |l: &[f64]| if ordre == 2.0 { l.iter().map(|x| x * x).sum::<f64>().sqrt() } else if ordre.is_infinite() { l.iter().fold(0.0f64, |s, x| s.max(x.abs())) } else if ordre == 1.0 { l.iter().map(|x| x.abs()).sum() } else { l.iter().map(|x| x.abs().powf(ordre)).sum::<f64>().powf(1.0 / ordre) };
        tableau::resume("", &t, x, g, |_| Type::Reel, &f).or_else(|e| m.faute(e))
    },
    "det" => |m, a| { let mut l = carree(m, a)?; let mut r = vec![Vec::new(); l.len()]; reel(gauss(&mut l, &mut r)) },
    "inv" => |m, a| { let mut l = carree(m, a)?; let n = l.len(); let mut r: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect(); m.pas((n * n * n) as u64)?; if gauss(&mut l, &mut r) == 0.0 { return m.faute("Cette matrice n'est pas inversible."); } Ok(Valeur::Tableau(Tableau::grille(&r))) },
    "pinv" => |m, a| { let v = du(m, a, "a")?; let Some(l) = super::valeurs::matrice(&v) else { return m.faute("Une matrice est attendue.") }; let n = l.len(); let i: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| f64::from(u8::from(i == j))).collect()).collect(); match moindres_carres(&l, &i) { Some(r) => Ok(Valeur::Tableau(Tableau::grille(&r))), None => m.faute("Les colonnes de cette matrice ne sont pas indépendantes.") } },
    "solve" => |m, a| { let mut l = carree(m, a)?; let b = du(m, a, "b")?; let suite = b.nombres(); let mut r: Vec<Vec<f64>> = match (&suite, super::valeurs::matrice(&b)) { (Some(b), _) => b.iter().map(|x| vec![*x]).collect(), (_, Some(b)) => b, _ => Vec::new() }; if r.len() != l.len() { return m.faute("Le second membre n'a pas la bonne taille."); } if gauss(&mut l, &mut r) == 0.0 { return m.faute("Cette matrice n'est pas inversible."); } Ok(if suite.is_some() { vecteur(r.into_iter().map(|l| l[0]).collect::<Vec<_>>()) } else { Valeur::Tableau(Tableau::grille(&r)) }) },
    "lstsq" => |m, a| { let (x, y) = (du(m, a, "a")?, du(m, a, "b")?); a.prend("rcond"); let Some(l) = super::valeurs::matrice(&x) else { return m.faute("Une matrice est attendue.") }; let y = nombres(m, &y)?; if y.len() != l.len() { return m.faute("Le second membre n'a pas la bonne taille."); } let Some(r) = moindres_carres(&l, &y.iter().map(|y| vec![*y]).collect::<Vec<_>>()) else { return m.faute("Les colonnes de cette matrice ne sont pas indépendantes.") }; let r: Vec<f64> = r.into_iter().map(|l| l[0]).collect(); let e: f64 = l.iter().zip(&y).map(|(l, y)| (l.iter().zip(&r).map(|(a, b)| a * b).sum::<f64>() - y).powi(2)).sum(); Ok(tuple(vec![vecteur(r), vecteur([e]), Valeur::Ent(l[0].len() as i64), Valeur::Rien])) },
    "eig" => |m, a| propres(m, a, true, true), "eigh" => |m, a| propres(m, a, true, false), "eigvals" => |m, a| propres(m, a, false, true), "eigvalsh" => |m, a| propres(m, a, false, false),
    "matrix_power" => |m, a| { let v = du(m, a, "a")?; let n = du(m, a, "n")?; let n = m.entier(&n)?; let k = grille(m, &v)?.len(); let mut r = identite(m, &mut Args::place(vec![Valeur::Ent(k as i64)]))?; if tableau::tableau(&v).is_some_and(|t| t.genre <= Type::Ent) { r = m_ent(r); } let mut b = if n < 0 { let f = module("np.linalg", "inv").unwrap_or(Valeur::Rien); m.rappelle(&f, vec![v])? } else { v }; let mut n = n.unsigned_abs(); while n > 0 { if n & 1 == 1 { r = produit(&r, &b).or_else(|e| m.faute(e))?; } b = produit(&b, &b).or_else(|e| m.faute(e))?; n >>= 1; } Ok(r) },
    "matrix_rank" => |m, a| { let v = du(m, a, "a")?; let Some(l) = super::valeurs::matrice(&v) else { return m.faute("Une matrice est attendue.") }; let c = l[0].len(); let g: Vec<Vec<f64>> = (0..c).map(|i| (0..c).map(|j| l.iter().map(|r| r[i] * r[j]).sum()).collect()).collect(); let w = propres_symetrique(&g).0; let x = w.iter().copied().fold(0.0, f64::max); Ok(Valeur::Ent(w.iter().filter(|y| **y > 1e-20 * x.max(1e-300) * c as f64 && **y > 1e-14 * x).count() as i64)) },
    "svd" => |m, a| { let v = du(m, a, "a")?; for k in ["full_matrices", "compute_uv"] { a.nomme(k); } let Some(l) = super::valeurs::matrice(&v) else { return m.faute("Une matrice est attendue.") }; let c = l[0].len(); m.pas((c * c * l.len()) as u64)?; let g: Vec<Vec<f64>> = (0..c).map(|i| (0..c).map(|j| l.iter().map(|r| r[i] * r[j]).sum()).collect()).collect(); let (w, p) = propres_symetrique(&g); let k = c.min(l.len()); let o: Vec<usize> = (0..c).rev().take(k).collect(); let s: Vec<f64> = o.iter().map(|i| w[*i].max(0.0).sqrt()).collect(); let vt: Vec<Vec<f64>> = o.iter().map(|i| p.iter().map(|r| r[*i]).collect()).collect(); let u: Vec<Vec<f64>> = l.iter().map(|r| vt.iter().zip(&s).map(|(v, s)| if *s > 1e-14 { r.iter().zip(v).map(|(a, b)| a * b).sum::<f64>() / s } else { 0.0 }).collect()).collect(); Ok(tuple(vec![Valeur::Tableau(Tableau::grille(&u)), vecteur(s), Valeur::Tableau(Tableau::grille(&vt))])) },
    "qr" => |m, a| { let v = du(m, a, "a")?; let Some(l) = super::valeurs::matrice(&v) else { return m.faute("Une matrice est attendue.") }; let k = l[0].len(); let mut q: Vec<Vec<f64>> = Vec::new(); let mut r = vec![vec![0.0; k]; k]; for j in 0..k { let mut v: Vec<f64> = l.iter().map(|x| x[j]).collect(); for _ in 0..2 { for (i, u) in q.iter().enumerate() { let s: f64 = u.iter().zip(&v).map(|(a, b)| a * b).sum(); r[i][j] += s; for (a, b) in v.iter_mut().zip(u) { *a -= s * b; } } } let d = v.iter().map(|x| x * x).sum::<f64>().sqrt(); if d < 1e-13 { return m.faute("Les colonnes de cette matrice ne sont pas indépendantes."); } r[j][j] = d; q.push(v.into_iter().map(|x| x / d).collect()); } Ok(tuple(vec![Valeur::Tableau(Tableau::grille(&(0..l.len()).map(|i| q.iter().map(|c| c[i]).collect()).collect::<Vec<Vec<f64>>>())), Valeur::Tableau(Tableau::grille(&r))])) },
];
/// Transformée de Fourier : rapide pour une puissance de deux, directe sinon.
fn fourier(v: &[C], sens: f64) -> Vec<C> {
    let n = v.len();
    if n <= 1 { return v.to_vec(); }
    if n % 2 == 1 { return (0..n).map(|k| v.iter().enumerate().fold((0.0, 0.0), |s, (j, x)| { let t = sens * TAU * ((j * k) % n) as f64 / n as f64; (s.0 + x.0 * t.cos() - x.1 * t.sin(), s.1 + x.0 * t.sin() + x.1 * t.cos()) })).collect(); }
    let (p, q): (Vec<C>, Vec<C>) = (fourier(&v.iter().step_by(2).copied().collect::<Vec<_>>(), sens), fourier(&v.iter().skip(1).step_by(2).copied().collect::<Vec<_>>(), sens));
    (0..n).map(|k| { let t = sens * TAU * k as f64 / n as f64; let (a, b) = (p[k % (n / 2)], q[k % (n / 2)]); (a.0 + b.0 * t.cos() - b.1 * t.sin(), a.1 + b.0 * t.sin() + b.1 * t.cos()) }).collect()
}
fn transformee(m: &mut Machine, a: &mut Args, n: &str) -> Res<Valeur> {
    let v = du(m, a, "a")?;
    let mut l: Vec<C> = grille(m, &v)?.converti(Type::Complexe).nombres().chunks(2).map(|c| (c[0], c[1])).collect();
    let k = l.len();
    if k == 0 || (k % 2 == 1 && k > 5000) { return m.faute("Cette suite est vide, ou trop longue pour ce calcul."); }
    m.pas(k as u64 * 20)?;
    if n == "irfft" { let n = 2 * (k - 1); l = (0..n).map(|i| if i < k { l[i] } else { (l[n - i].0, -l[n - i].1) }).collect(); }
    let mut r = fourier(&l, if n.starts_with('i') { 1.0 } else { -1.0 });
    let c = r.len() as f64;
    if n.starts_with('i') { for x in &mut r { *x = (x.0 / c, x.1 / c); } }
    if n == "irfft" { return Ok(vecteur(r.iter().map(|x| x.0).collect::<Vec<_>>())); }
    if n == "rfft" { r.truncate(k / 2 + 1); }
    Ok(Valeur::Tableau(Tableau::new(Forme::suite(r.len()), Type::Complexe, r.iter().flat_map(|x| [x.0, x.1]).collect())))
}
fn frequences(m: &mut Machine, a: &mut Args, moitie: bool) -> Res<Valeur> { let v = du(m, a, "n")?; let n = m.compte(&v, 1_000_000)?.max(1); let d = m.place_nombre(a, "d", 1.0)?; let c = n as f64 * d; Ok(vecteur(if moitie { (0..=n / 2).map(|k| k as f64 / c).collect::<Vec<_>>() } else { (0..n).map(|k| if k < n.div_ceil(2) { k as f64 } else { k as f64 - n as f64 } / c).collect() })) }
static FFT: &[Native] = natives![
    "fft" => |m, a| transformee(m, a, "fft"), "ifft" => |m, a| transformee(m, a, "ifft"), "rfft" => |m, a| transformee(m, a, "rfft"), "irfft" => |m, a| transformee(m, a, "irfft"),
    "fftfreq" => |m, a| frequences(m, a, false), "rfftfreq" => |m, a| frequences(m, a, true),
    "fftshift" => |m, a| { let v = du(m, a, "x")?; let t = grille(m, &v)?; let w = if t.genre == Type::Complexe { 2 } else { 1 }; let mut l = t.nombres(); let k = t.forme.nb() / 2 * w; l.rotate_right(k); Ok(Valeur::Tableau(Tableau::new(t.forme, t.genre, l))) },
];

static STATISTIQUES: &[Native] = natives![
    "mean" => |m, a| resume(m, a, "mean"), "fmean" => |m, a| resume(m, a, "mean"), "median" => |m, a| resume(m, a, "median"), "pstdev" => |m, a| resume(m, a, "std"), "pvariance" => |m, a| resume(m, a, "var"),
    "stdev" => |m, a| { let v = du(m, a, "data")?; let l = nombres(m, &v)?; if l.len() < 2 { return m.faute("Au moins deux valeurs sont attendues."); } reel(variance(&l, 1.0).sqrt()) }, "variance" => |m, a| { let v = du(m, a, "data")?; let l = nombres(m, &v)?; if l.len() < 2 { return m.faute("Au moins deux valeurs sont attendues."); } reel(variance(&l, 1.0)) },
    "mode" => |m, a| { let v = du(m, a, "data")?; let l = m.elements(&v)?; let mut r: Vec<(Valeur, usize)> = Vec::new(); for x in l { match r.iter_mut().find(|y| y.0.egal(&x)) { Some(y) => y.1 += 1, None => r.push((x, 1)) } } let k = r.iter().map(|x| x.1).max(); match r.into_iter().find(|x| Some(x.1) == k) { Some(x) => Ok(x.0), None => m.faute("Cette liste est vide.") } },
];

/// D'où vient une fonction : le même nom ne suit pas la même règle dans Python, numpy et `math`.
pub const PYTHON: u8 = 0;
pub const NUMPY: u8 = 1;
pub const MATH: u8 = 2;
pub const HASARD: u8 = 3;
pub const AUTRE: u8 = 4;
pub fn famille(n: &'static Native) -> u8 {
    let est = |l: &'static [Native]| l.as_ptr_range().contains(&std::ptr::from_ref(n));
    if est(NP_REELLES) || est(NP) || est(LINALG) || est(FFT) { NUMPY } else if est(MATH_REELLES) || est(MATHS) { MATH } else if est(hasard::DE_PYTHON) || est(hasard::DE_NUMPY) { HASARD } else if est(STATISTIQUES) || std::ptr::eq(n, &RACINE) { AUTRE } else { PYTHON }
}

/// Noms de chaque bibliothèque, pour la référence du guide.
pub fn listes() -> Vec<(&'static str, Vec<&'static str>)> {
    let noms = |l: &[&'static [Native]]| -> Vec<&'static str> { l.iter().flat_map(|l| l.iter().map(|n| n.nom)).collect() };
    vec![("`numpy` (`np.…`)", noms(&[NP_REELLES, NP, super::numpy_plus::PLUS]).into_iter().filter(|n| !n.contains('.')).chain(["mgrid", "ogrid", "r_", "c_"]).collect()), ("Méthodes d'un tableau", [DIRECTES, PROPRES].concat()), ("`np.linalg`", noms(&[LINALG])), ("`np.fft`", noms(&[FFT])), ("`np.random`", noms(&[hasard::DE_NUMPY])), ("`random`", noms(&[hasard::DE_PYTHON])), ("`math`", noms(&[MATH_REELLES, MATHS])), ("`statistics`", noms(&[STATISTIQUES]))]
}
fn dans(l: &'static [Native], n: &str) -> Option<Valeur> { l.iter().find(|x| x.nom == n).map(Valeur::Native) }
pub fn module(m: &'static str, n: &str) -> Option<Valeur> {
    let nombre = match n { "pi" => Some(PI), "e" => Some(E), "tau" => Some(TAU), "inf" | "infty" => Some(f64::INFINITY), "nan" => Some(f64::NAN), _ => None };
    if let Some(x) = nombre && matches!(m, "np" | "math" | "cmath") { return Some(Valeur::Reel(x)); }
    match (m, n) {
        ("np", "linalg") => Some(Valeur::Module("np.linalg")), ("np", "random") => Some(Valeur::Module("np.random")), ("np", "fft") => Some(Valeur::Module("np.fft")),
        ("np", "newaxis") => Some(Valeur::Rien), ("np", "float" | "float_") => Some(super::python::native("float")), ("np", "int" | "int_") => Some(super::python::native("int")), ("np", "bool") => Some(super::python::native("bool")), ("np", "complex") => Some(super::python::native("complex")),
        ("np", "testing") => Some(Valeur::Module("np.testing")), ("np", "typing") => Some(Valeur::Module("np.typing")), ("np.testing", _) => dans(TESTING, n),
        ("np", _) => dans(NP_REELLES, n).or_else(|| dans(NP, n)).or_else(|| super::numpy_plus::cherche(n)),
        ("np.linalg", _) => dans(LINALG, n), ("np.fft", _) => dans(FFT, n),
        ("np.random", _) => dans(hasard::DE_NUMPY, n), ("random", _) => dans(hasard::DE_PYTHON, n),
        ("cmath", _) => dans(NP_REELLES, n).filter(|_| matches!(n, "exp" | "log" | "sin" | "cos" | "tan" | "sqrt" | "sinh" | "cosh" | "tanh")).map(|v| if n == "sqrt" { Valeur::Native(&RACINE) } else { v }).or_else(|| dans(MATHS, n).filter(|_| matches!(n, "phase" | "polar" | "rect" | "isclose"))),
        ("math", "phase" | "polar" | "rect") => None,
        ("math", _) => dans(MATH_REELLES, n).or_else(|| dans(MATHS, n)),
        ("statistics", _) => dans(STATISTIQUES, n),
        _ => None,
    }
}
/// `np.testing` : une scène contrôle ses propres calculs.
static TESTING: &[Native] = natives![
    "assert_allclose" => |m, a| proches(m, a, None), "assert_array_equal" => |m, a| proches(m, a, Some(-1)), "assert_equal" => |m, a| proches(m, a, Some(-1)),
    "assert_almost_equal" => |m, a| proches(m, a, Some(7)), "assert_array_almost_equal" => |m, a| proches(m, a, Some(6)),
];
/// `decimales` : celles que l'on compare par défaut, ou -1 pour une égalité exacte ; `None` : un écart relatif.
fn proches(m: &mut Machine, a: &mut Args, decimales: Option<i64>) -> Res<Valeur> {
    let (x, y) = (du(m, a, "actual")?, du(m, a, "desired")?);
    let mut lis = |n: &str, d: f64| -> Res<f64> { match a.nomme(n) { Some(v) => m.nombre(&v), None => Ok(d) } };
    let (rtol, atol) = match decimales { None => (lis("rtol", 1e-7)?, lis("atol", 0.0)?), Some(-1) => (0.0, 0.0), Some(d) => (0.0, 1.5 * 10f64.powf(-lis("decimal", d as f64)?)) };
    *a = Args::default();
    let mut b = Args::place(vec![x.clone(), y.clone()]);
    b.n = vec![("rtol".into(), Valeur::Reel(rtol)), ("atol".into(), Valeur::Reel(atol))];
    let Some(Valeur::Native(f)) = dans(NP, "allclose") else { return Ok(Valeur::Rien) };
    if (f.f)(m, &mut b)?.vrai() { return Ok(Valeur::Rien); }
    m.leve_nommee("AssertionError", format!("{} n'est pas égal à {}", x.montre(), y.montre()))
}
/// `cmath.sqrt` : un négatif a une racine.
static RACINE: Native = Native { nom: "sqrt", f: |m, a| { let v = du(m, a, "z")?; let z = complexe(m, &v)?; let r = sur_complexe("sqrt", z).unwrap_or(z); Ok(Valeur::Complexe(r.0, r.1)) }, reelle: None };

/* ---------- méthodes et attributs d'un tableau ---------- */
const DIRECTES: &[&str] = &["dot", "sum", "mean", "max", "min", "std", "var", "prod", "argmax", "argmin", "argsort", "round", "clip", "cumsum", "cumprod", "any", "all", "ptp", "transpose", "repeat", "ravel", "squeeze", "conj", "conjugate", "swapaxes", "trace", "nonzero", "searchsorted"];
const PROPRES: &[&str] = &["copy", "flatten", "astype", "tolist", "reshape", "sort", "fill", "item", "resize", "tobytes", "view"];
pub fn attribut(t: &Rc<Tableau>, n: &str) -> Option<Valeur> {
    Some(match n {
        "size" => Valeur::Ent(t.forme.nb() as i64), "ndim" => Valeur::Ent(t.forme.rang() as i64), "shape" => tuple(t.forme.liste().iter().map(|x| Valeur::Ent(*x as i64)).collect()), "T" => Valeur::Tableau(t.transpose()),
        // L'auteur protège un tableau de toute écriture : rien à faire ici.
        "flags" => Valeur::Module("flags"),
        "dtype" => texte(match t.genre { Type::Bool => "bool", Type::Ent => "int64", Type::Reel => "float64", Type::Complexe => "complex128" }),
        "real" if t.genre != Type::Complexe => Valeur::Tableau(t.clone()), "real" | "imag" => { let l = t.converti(Type::Complexe).nombres(); let k = usize::from(n == "imag"); Valeur::Tableau(Tableau::new(t.forme, Type::Reel, l.chunks(2).map(|c| c[k]).collect())) }
        "flat" => Valeur::Tableau(t.range(&[-1]).ok()?),
        n if DIRECTES.contains(&n) || PROPRES.contains(&n) => Valeur::Methode(Rc::new((Valeur::Tableau(t.clone()), n.into()))),
        _ => return None,
    })
}
pub fn methode(m: &mut Machine, t: &Rc<Tableau>, n: &str, a: &mut Args) -> Res<Valeur> {
    if DIRECTES.contains(&n) {
        if n == "transpose" && a.p.len() > 1 { let l = tuple(std::mem::take(&mut a.p)); a.p = vec![l]; }
        let Some(Valeur::Native(f)) = module("np", n) else { return m.faute(format!("« {n} » n'existe pas pour un tableau.")) };
        a.p.insert(0, Valeur::Tableau(t.clone()));
        return (f.f)(m, a);
    }
    Ok(match n {
        "copy" => Valeur::Tableau(t.copie()),
        "flatten" => Valeur::Tableau(t.range(&[-1]).or_else(|e| m.faute(e))?),
        "astype" => { a.nomme("copy"); let d = du(m, a, "dtype")?; let g = type_de(m, Some(d))?.unwrap_or(t.genre); Valeur::Tableau(t.converti(g)) }
        "reshape" => { a.nomme("order"); let l = if a.p.len() == 1 && a.p[0].entier().is_none() { m.elements(&a.p.remove(0))? } else { std::mem::take(&mut a.p) }; let l = l.iter().map(|x| m.entier(x)).collect::<Res<Vec<_>>>()?; Valeur::Tableau(t.range(&l).or_else(|e| m.faute(e))?) }
        "tolist" => en_listes(t),
        "view" => { a.p.insert(0, Valeur::Tableau(t.clone())); let Some(Valeur::Native(f)) = super::numpy_plus::cherche("ndarray.view") else { return Ok(Valeur::Rien) }; return (f.f)(m, a); }
        "sort" => { let l = par_ligne(m, &mut Args { p: vec![Valeur::Tableau(t.clone())], n: std::mem::take(&mut a.n) }, "sort")?; tableau::note(t); t.pose(None, &l).or_else(|e| m.faute(e))?; Valeur::Rien }
        "fill" => { let v = du(m, a, "value")?; tableau::note(t); t.pose(None, &v).or_else(|e| m.faute(e))?; Valeur::Rien }
        "item" => match a.prend("k") { Some(k) => Valeur::Tableau(t.range(&[-1]).or_else(|e| m.faute(e))?).pour_indice(m, &k)?, None => match t.seul() { Some(v) => v, None => return m.faute("item attend un tableau d'un seul nombre.") } },
        _ => return m.faute(format!("« {n} » n'existe pas pour un tableau.")),
    })
}
impl Valeur { fn pour_indice(&self, m: &mut Machine, k: &Valeur) -> Res<Valeur> { m.indice(self, k) } }
fn en_listes(t: &Rc<Tableau>) -> Valeur { if t.forme.rang() == 0 { return t.seul().unwrap_or(Valeur::Rien); } liste((0..t.len()).map(|k| match t.element(k) { Valeur::Tableau(t) => en_listes(&t), v => v }).collect()) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_racines_et_valeurs_propres_sont_justes() {
        let r = racines(&[1.0, -6.0, 11.0, -6.0]);
        for (z, x) in r.iter().zip([3.0, 2.0, 1.0]) { assert!((z.0 - x).abs() < 1e-9 && z.1 == 0.0, "{r:?}"); }
        let r = racines(&[1.0, 0.0, 1.0]);
        assert!(r.iter().all(|z| z.0.abs() < 1e-9 && (z.1.abs() - 1.0).abs() < 1e-9), "{r:?}");
        let (w, v) = propres_symetrique(&[vec![2.0, 1.0], vec![1.0, 2.0]]);
        assert!((w[0] - 1.0).abs() < 1e-12 && (w[1] - 3.0).abs() < 1e-12 && (v[0][1] - v[1][1]).abs() < 1e-12);
        assert_eq!(caracteristique(&[vec![1.0, 2.0], vec![3.0, 4.0]]), vec![1.0, -5.0, -2.0]);
        assert!((erf(0.5) - 0.520_499_877_813_046_5).abs() < 1e-14 && (erf(3.0) - 0.999_977_909_503_001_4).abs() < 1e-14 && (gamma(5.0) - 24.0).abs() < 1e-12);
        assert_eq!([arrondi_juste(2.675, 2), arrondi_juste(0.125, 2), arrondi_juste(1234.0, -2)], [2.67, 0.12, 1200.0]);
    }
}
