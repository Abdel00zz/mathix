//! Fonctions de Python, de numpy et de Manim, et méthodes des valeurs ordinaires.
use crate::couleurs::melange;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::valeurs::{Valeur, calcule, formate, liste, matrice, produit, texte, vecteur};
use crate::scene::allures::{self, Allure};
use crate::scene::geometrie::{self as geo, O, P3, distance, fois, plus};
use crate::scene::objet::{CADRE, FOCALE, GAMMA, PHI, THETA, ZOOM};
use std::cell::RefCell;
use std::f64::consts::{E, PI, TAU};
use std::rc::Rc;

/// Fonctions d'un nombre, valables pour `math` comme pour `np`.
fn reelle(n: &str) -> Option<fn(f64) -> f64> {
    Some(match n {
        "sin" => f64::sin, "cos" => f64::cos, "tan" => f64::tan, "arcsin" | "asin" => f64::asin, "arccos" | "acos" => f64::acos, "arctan" | "atan" => f64::atan,
        "sinh" => f64::sinh, "cosh" => f64::cosh, "tanh" => f64::tanh, "arcsinh" | "asinh" => f64::asinh, "arccosh" | "acosh" => f64::acosh, "arctanh" | "atanh" => f64::atanh,
        "exp" => f64::exp, "log" => f64::ln, "log10" => f64::log10, "log2" => f64::log2, "log1p" => f64::ln_1p, "expm1" => f64::exp_m1, "sqrt" => f64::sqrt, "cbrt" => f64::cbrt, "abs" | "fabs" | "absolute" => f64::abs, "square" => |x| x * x,
        "floor" => f64::floor, "ceil" => f64::ceil, "trunc" => f64::trunc, "sign" => |x| if x == 0.0 { 0.0 } else { x.signum() }, "radians" | "deg2rad" => f64::to_radians, "degrees" | "rad2deg" => f64::to_degrees,
        "round" | "rint" => |x| x.round_ties_even(),
        _ => return None,
    })
}
fn gamma(x: f64) -> f64 { if x < 0.5 { return PI / ((PI * x).sin() * gamma(1.0 - x)); } let x = x - 1.0; let c = [676.520_368_121_885_1, -1_259.139_216_722_402_8, 771.323_428_777_653_1, -176.615_029_162_140_6, 12.507_343_278_686_905, -0.138_571_095_265_720_12, 9.984_369_578_019_572e-6, 1.505_632_735_149_311_6e-7]; let t = x + 7.5; TAU.sqrt() * t.powf(x + 0.5) * (-t).exp() * c.iter().enumerate().fold(0.999_999_999_999_809_9, |s, (i, c)| s + c / (x + i as f64 + 1.0)) }
fn module(m: &'static str, n: &str) -> Option<Valeur> {
    if matches!(m, "sympy" | "scipy") { return super::exact::module(m, n); }
    if let Some(v) = match n { "pi" => Some(PI), "e" => Some(E), "tau" => Some(TAU), "inf" | "infty" => Some(f64::INFINITY), "nan" => Some(f64::NAN), _ => None } && (m == "np" || m == "math") { return Some(Valeur::Reel(v)); }
    match (m, n) { ("np", "linalg") => return Some(Valeur::Module("np.linalg")), ("np", "random") => return Some(Valeur::Module("random")), _ => {} }
    let connus: &[&str] = match m {
        "np" => &["array", "asarray", "arctan2", "linspace", "arange", "zeros", "ones", "full", "eye", "identity", "zeros_like", "ones_like", "dot", "matmul", "cross", "clip", "maximum", "minimum", "power", "mod", "add", "subtract", "multiply", "divide", "sum", "prod", "mean", "median", "std", "var", "max", "min", "amax", "amin", "argmax", "argmin", "append", "concatenate", "cumsum", "diff", "real", "imag", "angle", "conj", "conjugate", "transpose", "hypot", "sinc", "heaviside", "where", "sort", "unique", "allclose", "isclose", "polyval", "interp", "repeat", "tile", "flip", "outer", "float64", "int64", "gcd", "lcm", "isnan"],
        "np.linalg" => &["norm", "inv", "det", "solve"],
        "math" => &["atan2", "pow", "hypot", "factorial", "gcd", "lcm", "comb", "perm", "isclose", "fmod", "dist", "gamma", "prod", "copysign", "fsum", "isnan", "isinf"],
        "random" => &["random", "rand", "uniform", "randint", "choice", "choices", "sample", "shuffle", "seed", "gauss", "normal", "randn", "permutation", "randrange"],
        "itertools" => &["product", "combinations", "permutations", "chain", "cycle", "count"],
        _ => &[],
    };
    ((matches!(m, "np" | "math") && reelle(n).is_some()) || connus.contains(&n)).then(|| Valeur::Methode(Rc::new((Valeur::Module(m), n.into()))))
}

impl Machine {
    /// Hasard reproductible : la même scène donne toujours le même tirage (xorshift*).
    pub fn hasard(&mut self) -> f64 { let mut x = self.monde.graine; x ^= x >> 12; x ^= x << 25; x ^= x >> 27; self.monde.graine = x; (x.wrapping_mul(0x2545_F491_4F6C_DD1D) >> 11) as f64 / (1u64 << 53) as f64 }
    fn normale(&mut self) -> f64 { let (u, v) = (self.hasard().max(1e-300), self.hasard()); (-2.0 * u.ln()).sqrt() * (TAU * v).cos() }
    /// Applique une fonction à un nombre, à chaque terme d'un tableau, ou aux lignes d'une matrice.
    fn partout(&mut self, v: &Valeur, f: &dyn Fn(f64) -> f64) -> Res<Valeur> {
        if let Some(x) = v.nombre() { return Ok(Valeur::Reel(f(x))); }
        if let Some(l) = v.nombres() { return Ok(vecteur(l.into_iter().map(f).collect::<Vec<_>>())); }
        if matches!(v, Valeur::Liste(_) | Valeur::Tuple(_)) { let l = self.elements(v)?; return Ok(liste(l.iter().map(|x| self.partout(x, f)).collect::<Res<_>>()?)); }
        self.faute(format!("Un nombre est attendu, pas {}.", v.genre()))
    }
    fn deux(&mut self, a: &mut Args) -> Res<(Valeur, Valeur)> { if a.p.len() < 2 { return self.faute("Deux valeurs sont attendues."); } let x = a.p.remove(0); Ok((x, a.p.remove(0))) }
    fn suite(&mut self, a: &mut Args) -> Res<Vec<f64>> { let v = a.prend("a").unwrap_or(Valeur::Rien); match v.nombres().or_else(|| matrice(&v).map(|m| m.concat())) { Some(l) if !l.is_empty() => Ok(l), _ => self.faute("Une suite de nombres non vide est attendue.") } }
    fn tableau(&mut self, v: &Valeur) -> Res<Valeur> {
        if let Some(l) = v.nombres() { return Ok(vecteur(l)); }
        if let Some(m) = matrice(v) { return Ok(liste(m.into_iter().map(vecteur).collect())); }
        Ok(match v { Valeur::Liste(_) | Valeur::Tuple(_) => liste(self.elements(v)?), v => v.clone() })
    }
    fn plein(&mut self, a: &mut Args, x: f64) -> Res<Valeur> { let v = a.prend("shape").unwrap_or(Valeur::Ent(0)); a.nomme("dtype"); Ok(match v.nombres() { Some(l) if l.len() == 2 => liste((0..(l[0] as usize).min(10_000)).map(|_| vecteur(vec![x; (l[1] as usize).min(10_000)])).collect()), Some(l) if l.len() == 1 => vecteur(vec![x; (l[0] as usize).min(100_000)]), _ => { let n = self.compte(&v, 100_000)?; vecteur(vec![x; n]) } }) }

    fn mathematiques(&mut self, m: &'static str, n: &str, a: &mut Args) -> Res<Valeur> {
        let reel = |x: f64| Ok(Valeur::Reel(x));
        if m == "random" { return self.tirage(n, a); }
        if m == "sympy" { return self.sympy(n, a); }
        if m == "scipy" { return self.scipy(n, a); }
        if m == "itertools" { return self.combine(n, a); }
        if m == "np.linalg" {
            let v = a.prend("x").unwrap_or(Valeur::Rien);
            for k in ["axis", "ord"] { a.nomme(k); }
            return match n {
                "norm" => match (&v, v.nombres()) { (_, Some(l)) => reel(l.iter().map(|x| x * x).sum::<f64>().sqrt()), (Valeur::Complexe(x, y), _) => reel(x.hypot(*y)), _ => self.faute("Un vecteur est attendu.") },
                _ => {
                    let Some(mut m) = matrice(&v).filter(|m| m.len() == m[0].len() && m.len() < 30) else { return self.faute("Une matrice carrée est attendue.") };
                    let k = m.len();
                    let droite = if n == "solve" { match a.prend("b").and_then(|v| v.nombres()) { Some(b) if b.len() == k => b.into_iter().map(|x| vec![x]).collect(), _ => return self.faute("Le second membre n'a pas la bonne taille.") } } else { (0..k).map(|i| (0..k).map(|j| f64::from(u8::from(i == j))).collect()).collect::<Vec<Vec<f64>>>() };
                    let (mut r, mut det) = (droite, 1.0);
                    for c in 0..k {
                        let p = (c..k).max_by(|i, j| m[*i][c].abs().total_cmp(&m[*j][c].abs())).unwrap();
                        if m[p][c].abs() < 1e-12 { return if n == "det" { reel(0.0) } else { self.faute("Cette matrice n'est pas inversible.") }; }
                        if p != c { m.swap(p, c); r.swap(p, c); det = -det; }
                        det *= m[c][c];
                        let q = m[c][c];
                        for x in m[c].iter_mut().chain(r[c].iter_mut()) { *x /= q; }
                        for i in 0..k { if i != c { let f = m[i][c]; let (x, y) = (m[c].clone(), r[c].clone()); for (z, w) in m[i].iter_mut().zip(&x) { *z -= f * w; } for (z, w) in r[i].iter_mut().zip(&y) { *z -= f * w; } } }
                    }
                    match n { "det" => reel(det), "solve" => Ok(vecteur(r.into_iter().map(|l| l[0]).collect::<Vec<_>>())), _ => Ok(liste(r.into_iter().map(vecteur).collect())) }
                }
            };
        }
        if let Some(f) = reelle(n) {
            let v = a.prend("x").unwrap_or(Valeur::Rien);
            if let Valeur::Complexe(x, y) = v {
                let e = x.exp();
                return match n { "exp" => Ok(Valeur::Complexe(e * y.cos(), e * y.sin())), "abs" | "absolute" => reel(x.hypot(y)), "log" => Ok(Valeur::Complexe(x.hypot(y).ln(), y.atan2(x))), "sin" => Ok(Valeur::Complexe(x.sin() * y.cosh(), x.cos() * y.sinh())), "cos" => Ok(Valeur::Complexe(x.cos() * y.cosh(), -x.sin() * y.sinh())), "sqrt" => calcule("**", &v, &Valeur::Reel(0.5)).or_else(|m| self.faute(m)), _ => self.faute(format!("« {n} » n'est pas prévu pour un complexe.")) };
            }
            if n == "log" && let Some(b) = a.prend("base") { let (x, b) = (self.nombre(&v)?, self.nombre(&b)?); return reel(x.ln() / b.ln()); }
            if n == "round" && let Some(d) = a.prend("decimals") { let k = 10f64.powi(self.entier(&d)? as i32); return self.partout(&v, &|x| (x * k).round_ties_even() / k); }
            // En Python, math.floor et math.ceil rendent un entier.
            if m == "math" && matches!(n, "floor" | "ceil" | "trunc") { let x = self.nombre(&v)?; return Ok(Valeur::Ent(f(x) as i64)); }
            return self.partout(&v, &f);
        }
        a.nomme("dtype");
        a.nomme("axis");
        let par = |m: &mut Machine, a: &mut Args, op: &'static str| -> Res<Valeur> { let (x, y) = m.deux(a)?; let (x, y) = (m.tableau(&x)?, m.tableau(&y)?); calcule(op, &x, &y).or_else(|e| m.faute(e)) };
        let choisit = |m: &mut Machine, a: &mut Args, f: fn(f64, f64) -> f64| -> Res<Valeur> { let (x, y) = m.deux(a)?; match (x.nombre(), y.nombre()) { (Some(x), Some(y)) => reel(f(x, y)), (Some(x), None) => m.partout(&y, &|y| f(x, y)), (None, Some(y)) => m.partout(&x, &|x| f(x, y)), _ => { let (Some(x), Some(y)) = (x.nombres(), y.nombres()) else { return m.faute("Deux tableaux de nombres sont attendus.") }; Ok(vecteur(x.iter().zip(&y).map(|(x, y)| f(*x, *y)).collect::<Vec<_>>())) } } };
        match n {
            "array" | "asarray" | "sort" | "unique" => { let v = a.prend("object").unwrap_or(Valeur::Rien); let v = self.tableau(&v)?; if let (Valeur::Vecteur(l), true) = (&v, n != "array" && n != "asarray") { let mut l = (**l).clone(); l.sort_by(f64::total_cmp); if n == "unique" { l.dedup(); } return Ok(vecteur(l)); } Ok(v) }
            "float64" => { let v = a.prend("x").unwrap_or(Valeur::Rien); reel(self.nombre(&v)?) }
            "int64" => { let v = a.prend("x").unwrap_or(Valeur::Rien); Ok(Valeur::Ent(self.nombre(&v)? as i64)) }
            "arctan2" | "atan2" => choisit(self, a, f64::atan2),
            "hypot" => choisit(self, a, f64::hypot),
            "maximum" => choisit(self, a, f64::max),
            "minimum" => choisit(self, a, f64::min),
            "copysign" => choisit(self, a, f64::copysign),
            "fmod" => choisit(self, a, |x, y| x % y),
            "heaviside" => choisit(self, a, |x, y| if x > 0.0 { 1.0 } else if x < 0.0 { 0.0 } else { y }),
            "power" | "pow" => par(self, a, "**"),
            "mod" => par(self, a, "%"),
            "add" => par(self, a, "+"),
            "subtract" => par(self, a, "-"),
            "multiply" => par(self, a, "*"),
            "divide" => par(self, a, "/"),
            "dot" | "matmul" => { let (x, y) = self.deux(a)?; if let (Some(x), Some(y)) = (x.nombre(), y.nombre()) { return reel(x * y); } produit(&x, &y).or_else(|e| self.faute(e)) }
            "cross" => { let (x, y) = self.deux(a)?; Ok(vecteur(geo::vectoriel(self.point(&x)?, self.point(&y)?))) }
            "linspace" => { let (x, y) = self.deux(a)?; let (x, y) = (self.nombre(&x)?, self.nombre(&y)?); let v = a.prend("num").unwrap_or(Valeur::Ent(50)); let n = self.compte(&v, 100_000)?; let bout = self.arg_vrai(a, "endpoint", true); let k = if bout { n.max(2) - 1 } else { n.max(1) } as f64; Ok(vecteur((0..n).map(|i| x + (y - x) * i as f64 / k).collect::<Vec<_>>())) }
            "arange" => { let l = std::mem::take(&mut a.p).iter().map(|v| self.nombre(v)).collect::<Res<Vec<_>>>()?; let (x, y, d) = match l[..] { [y] => (0.0, y, 1.0), [x, y] => (x, y, 1.0), [x, y, d] if d != 0.0 => (x, y, d), _ => return self.faute("arange attend (fin), (début, fin) ou (début, fin, pas).") }; let n = ((y - x) / d - 1e-9).ceil().max(0.0); if n > 100_000.0 { return self.faute("Ce tableau est trop long."); } Ok(vecteur((0..n as usize).map(|i| x + d * i as f64).collect::<Vec<_>>())) }
            "zeros" => self.plein(a, 0.0),
            "ones" => self.plein(a, 1.0),
            "full" => { let x = if a.p.len() > 1 { let v = a.p.remove(1); self.nombre(&v)? } else { 0.0 }; self.plein(a, x) }
            "zeros_like" | "ones_like" => { let v = a.prend("a").unwrap_or(Valeur::Rien); let x = f64::from(u8::from(n == "ones_like")); self.partout(&v, &|_| x) }
            "eye" | "identity" => { let v = a.prend("N").unwrap_or(Valeur::Ent(3)); let k = self.compte(&v, 100)?; Ok(liste((0..k).map(|i| vecteur((0..k).map(|j| f64::from(u8::from(i == j))).collect::<Vec<_>>())).collect())) }
            "clip" => { let v = a.prend("a").unwrap_or(Valeur::Rien); let (x, y) = self.deux(a)?; let (x, y) = (self.nombre(&x)?, self.nombre(&y)?); self.partout(&v, &|v| v.max(x).min(y)) }
            "sum" | "fsum" => reel(self.suite(a)?.iter().sum()),
            "prod" => reel(self.suite(a)?.iter().product()),
            "mean" => { let l = self.suite(a)?; reel(l.iter().sum::<f64>() / l.len() as f64) }
            "median" => { let mut l = self.suite(a)?; l.sort_by(f64::total_cmp); let k = l.len(); reel((l[(k - 1) / 2] + l[k / 2]) / 2.0) }
            "std" | "var" => { let l = self.suite(a)?; let m = l.iter().sum::<f64>() / l.len() as f64; let v = l.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / l.len() as f64; reel(if n == "std" { v.sqrt() } else { v }) }
            "max" | "amax" => reel(self.suite(a)?.into_iter().fold(f64::NEG_INFINITY, f64::max)),
            "min" | "amin" => reel(self.suite(a)?.into_iter().fold(f64::INFINITY, f64::min)),
            "argmax" | "argmin" => { let l = self.suite(a)?; let s = if n == "argmax" { 1.0 } else { -1.0 }; let mut m = 0; for (i, x) in l.iter().enumerate() { if s * x > s * l[m] { m = i; } } Ok(Valeur::Ent(m as i64)) }
            "append" => { let (x, y) = self.deux(a)?; let mut l = x.nombres().unwrap_or_default(); match y.nombre() { Some(y) => l.push(y), None => l.extend(y.nombres().unwrap_or_default()) } Ok(vecteur(l)) }
            "concatenate" => { let v = a.prend("arrays").unwrap_or(Valeur::Rien); let mut r = Vec::new(); for x in self.elements(&v)? { r.extend(self.elements(&x)?); } let r = liste(r); self.tableau(&r) }
            "cumsum" => { let mut s = 0.0; Ok(vecteur(self.suite(a)?.into_iter().map(|x| { s += x; s }).collect::<Vec<_>>())) }
            "diff" => Ok(vecteur(self.suite(a)?.windows(2).map(|w| w[1] - w[0]).collect::<Vec<_>>())),
            "flip" => { let mut l = self.suite(a)?; l.reverse(); Ok(vecteur(l)) }
            "repeat" | "tile" => { let (x, y) = self.deux(a)?; let k = self.compte(&y, 10_000)?; let l = x.nombre().map(|x| vec![x]).or_else(|| x.nombres()).unwrap_or_default(); if k * l.len() > 100_000 { return self.faute("Ce tableau est trop long."); } Ok(vecteur(if n == "tile" { l.repeat(k) } else { l.iter().flat_map(|x| vec![*x; k]).collect::<Vec<_>>() })) }
            "outer" => { let (x, y) = self.deux(a)?; let (x, y) = (x.nombres().unwrap_or_default(), y.nombres().unwrap_or_default()); Ok(liste(x.iter().map(|p| vecteur(y.iter().map(|q| p * q).collect::<Vec<_>>())).collect())) }
            "transpose" => { let v = a.prend("a").unwrap_or(Valeur::Rien); match matrice(&v) { Some(m) => Ok(liste((0..m[0].len()).map(|j| vecteur(m.iter().map(|l| l[j]).collect::<Vec<_>>())).collect())), None => Ok(v) } }
            "polyval" => { let (p, x) = self.deux(a)?; let p = p.nombres().unwrap_or_default(); self.partout(&x, &|x| p.iter().fold(0.0, |s, c| s * x + c)) }
            "interp" => { let v = a.prend("x").unwrap_or(Valeur::Rien); let (x, y) = self.deux(a)?; let (Some(x), Some(y)) = (x.nombres(), y.nombres()) else { return self.faute("interp attend deux suites.") }; if x.len() != y.len() || x.is_empty() { return self.faute("interp attend deux suites de même longueur."); } self.partout(&v, &|v| { let k = x.partition_point(|q| *q <= v); if k == 0 { y[0] } else if k == x.len() { y[k - 1] } else { geo::mele(y[k - 1], y[k], (v - x[k - 1]) / (x[k] - x[k - 1])) } }) }
            "where" => { let c = a.prend("condition").unwrap_or(Valeur::Rien); let (x, y) = self.deux(a)?; Ok(if c.vrai() { x } else { y }) }
            "sinc" => { let v = a.prend("x").unwrap_or(Valeur::Rien); self.partout(&v, &|x| if x == 0.0 { 1.0 } else { (PI * x).sin() / (PI * x) }) }
            "real" | "imag" | "angle" | "conj" | "conjugate" => { let (x, y) = match a.prend("z").unwrap_or(Valeur::Rien) { Valeur::Complexe(x, y) => (x, y), v => (self.nombre(&v)?, 0.0) }; match n { "real" => reel(x), "imag" => reel(y), "angle" => reel(y.atan2(x)), _ => Ok(Valeur::Complexe(x, -y)) } }
            "factorial" => { let v = a.prend("n").unwrap_or(Valeur::Rien); let k = self.compte(&v, 170)?; let mut r = Valeur::Ent(1); for i in 2..=k as i64 { r = calcule("*", &r, &Valeur::Ent(i)).or_else(|e| self.faute(e))?; } Ok(r) }
            "comb" | "perm" => { let (x, y) = self.deux(a)?; let (p, q) = (self.compte(&x, 1000)?, self.compte(&y, 1000)?); let mut r = 1.0; if q > p { return Ok(Valeur::Ent(0)); } for i in 0..q { r *= (p - i) as f64; if n == "comb" { r /= (i + 1) as f64; r = r.round(); } } Ok(if r < 9e15 { Valeur::Ent(r as i64) } else { Valeur::Reel(r) }) }
            "gcd" | "lcm" => { let (x, y) = self.deux(a)?; let (x, y) = (self.entier(&x)?.unsigned_abs(), self.entier(&y)?.unsigned_abs()); let (mut p, mut q) = (x, y); while q > 0 { (p, q) = (q, p % q); } Ok(Valeur::Ent(if n == "gcd" { p } else if p == 0 { 0 } else { x / p * y } as i64)) }
            "gamma" => { let v = a.prend("x").unwrap_or(Valeur::Rien); let x = self.nombre(&v)?; reel(gamma(x)) }
            "dist" => { let (x, y) = self.deux(a)?; reel(distance(self.point(&x)?, self.point(&y)?)) }
            "isnan" | "isinf" => { let v = a.prend("x").and_then(|v| v.nombre()).unwrap_or(0.0); Ok(Valeur::Bool(if n == "isnan" { v.is_nan() } else { v.is_infinite() })) }
            "isclose" | "allclose" => { let (x, y) = self.deux(a)?; for k in ["rel_tol", "abs_tol", "rtol", "atol"] { a.nomme(k); } let l = |v: &Valeur| v.nombre().map(|x| vec![x]).or_else(|| v.nombres()).unwrap_or_default(); let (x, y) = (l(&x), l(&y)); Ok(Valeur::Bool(x.len() == y.len() && x.iter().zip(&y).all(|(p, q)| (p - q).abs() <= 1e-8 + 1e-6 * q.abs()))) }
            _ => self.faute(format!("« {n} » n'est pas pris en charge.")),
        }
    }
    fn tirage(&mut self, n: &str, a: &mut Args) -> Res<Valeur> {
        let repete = |m: &mut Machine, a: &mut Args, f: &mut dyn FnMut(&mut Machine) -> f64| -> Res<Valeur> { let v = a.prend("size"); match v { Some(v) if !matches!(v, Valeur::Rien) => { let k = m.compte(&v, 100_000)?; Ok(vecteur((0..k).map(|_| f(m)).collect::<Vec<_>>())) } _ => Ok(Valeur::Reel(f(m))) } };
        match n {
            "seed" => { let v = a.prend("a").unwrap_or(Valeur::Ent(0)); let k = self.entier(&v)? as u64; self.monde.graine = k.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1; for _ in 0..4 { self.hasard(); } Ok(Valeur::Rien) }
            "random" | "rand" => repete(self, a, &mut |m| m.hasard()),
            "uniform" => { let (x, y) = (self.place_nombre(a, "low", 0.0)?, self.place_nombre(a, "high", 1.0)?); repete(self, a, &mut |m| x + (y - x) * m.hasard()) }
            "gauss" | "normal" => { let (x, y) = (self.place_nombre(a, "loc", 0.0)?, self.place_nombre(a, "scale", 1.0)?); repete(self, a, &mut |m| x + y * m.normale()) }
            "randn" => repete(self, a, &mut |m| m.normale()),
            // Bornes comprises, comme random.randint ; np.random.randint exclut la dernière.
            "randint" | "randrange" => { let l = std::mem::take(&mut a.p).iter().map(|v| self.entier(v)).collect::<Res<Vec<_>>>()?; let (x, y) = match l[..] { [y] => (0, y - 1), [x, y] => (x, if n == "randint" { y } else { y - 1 }), _ => return self.faute("randint attend deux entiers.") }; if y < x { return self.faute("Aucun entier entre ces bornes."); } Ok(Valeur::Ent(x + (self.hasard() * (y - x + 1) as f64) as i64)) }
            "choice" | "choices" | "sample" | "shuffle" | "permutation" => {
                let v = a.prend("a").unwrap_or(Valeur::Rien);
                let mut l = if let Valeur::Ent(k) = v { (0..k.min(100_000)).map(Valeur::Ent).collect() } else { self.elements(&v)? };
                if l.is_empty() { return self.faute("Cette liste est vide."); }
                if n == "choice" && a.p.is_empty() && !a.n.iter().any(|x| &*x.0 == "size") { let k = (self.hasard() * l.len() as f64) as usize; return Ok(l.swap_remove(k)); }
                if n == "choices" || n == "choice" { let k = a.prend("k").or_else(|| a.nomme("size")).unwrap_or(Valeur::Ent(1)); let k = self.compte(&k, 100_000)?; return Ok(liste((0..k).map(|_| l[(self.hasard() * l.len() as f64) as usize].clone()).collect())); }
                for k in (1..l.len()).rev() { let j = (self.hasard() * (k + 1) as f64) as usize; l.swap(k, j); }
                if n == "sample" { let k = a.prend("k").unwrap_or(Valeur::Ent(1)); let k = self.compte(&k, l.len())?; l.truncate(k); }
                if let (Valeur::Liste(d), "shuffle") = (&v, n) { *d.borrow_mut() = l; return Ok(Valeur::Rien); }
                Ok(liste(l))
            }
            _ => self.faute(format!("random.{n} n'est pas pris en charge.")),
        }
    }
    fn combine(&mut self, n: &str, a: &mut Args) -> Res<Valeur> {
        let l = std::mem::take(&mut a.p);
        let tuple = |v: Vec<Valeur>| Valeur::Tuple(Rc::new(v));
        match n {
            "chain" => { let mut r = Vec::new(); for v in &l { r.extend(self.elements(v)?); } Ok(liste(r)) }
            "product" => { let fois_ = a.nomme("repeat").and_then(|v| v.nombre()).unwrap_or(1.0) as usize; let mut s = Vec::new(); for _ in 0..fois_.clamp(1, 8) { for v in &l { s.push(self.elements(v)?); } } let mut r: Vec<Vec<Valeur>> = vec![Vec::new()]; for e in &s { if r.len() * e.len() > 50_000 { return self.faute("Trop de combinaisons."); } r = r.into_iter().flat_map(|p| e.iter().map(move |x| { let mut q = p.clone(); q.push(x.clone()); q }).collect::<Vec<_>>()).collect(); } Ok(liste(r.into_iter().map(tuple).collect())) }
            "combinations" | "permutations" => {
                let e = self.elements(&l[0])?;
                let k = match l.get(1) { Some(v) => self.compte(v, 12)?, None => e.len() };
                let mut r: Vec<Vec<usize>> = vec![Vec::new()];
                for _ in 0..k { r = r.into_iter().flat_map(|p| (0..e.len()).filter(|i| if n == "combinations" { p.last().is_none_or(|x| i > x) } else { !p.contains(i) }).map(|i| { let mut q = p.clone(); q.push(i); q }).collect::<Vec<_>>()).collect(); if r.len() > 50_000 { return self.faute("Trop de combinaisons."); } }
                Ok(liste(r.into_iter().map(|p| tuple(p.into_iter().map(|i| e[i].clone()).collect())).collect()))
            }
            _ => self.faute(format!("itertools.{n} ne s'arrête jamais : utilisez une boucle.")),
        }
    }

    /* ---------- fonctions nommées ---------- */
    pub fn interne(&mut self, n: &Rc<str>, a: &mut Args) -> Res<Valeur> {
        self.pas(5)?;
        if let Some(v) = self.formes(n, a)? { return Ok(v); }
        if let Some(v) = self.textes(n, a)? { return Ok(v); }
        if let Some(v) = self.graphes(n, a)? { return Ok(v); }
        if let Some(v) = self.champs(n, a)? { return Ok(v); }
        if let Some(v) = self.annexes(n, a)? { return Ok(v); }
        if let Some(v) = self.solides(n, a)? { return Ok(v); }
        if let Some(v) = self.animation(n, a)? { return Ok(v); }
        let reel = |x: f64| Ok(Valeur::Reel(x));
        match &**n {
            "TikZ" => { let v = a.prend("code").unwrap_or(Valeur::Rien); let s = self.chaine(&v)?; let i = self.tikz(&s)?; self.habille(i, a)?; Ok(Valeur::Objet(i)) }
            "range" => { let l = std::mem::take(&mut a.p).iter().map(|v| self.entier(v)).collect::<Res<Vec<_>>>()?; let (x, y, d) = match l[..] { [y] => (0, y, 1), [x, y] => (x, y, 1), [x, y, d] if d != 0 => (x, y, d), _ => return self.faute("range attend un à trois entiers.") }; let n = if d > 0 { (y - x + d - 1).div_euclid(d) } else { (x - y - d - 1).div_euclid(-d) }.max(0); if n > 200_000 { return self.faute("Cette boucle est trop longue."); } Ok(liste((0..n).map(|i| Valeur::Ent(x + i * d)).collect())) }
            "len" => { let v = a.prend("obj").unwrap_or(Valeur::Rien); Ok(Valeur::Ent(self.elements(&v)?.len() as i64)) }
            "enumerate" => { let v = a.prend("iterable").unwrap_or(Valeur::Rien); let d = a.prend("start").unwrap_or(Valeur::Ent(0)); let d = self.entier(&d)?; Ok(liste(self.elements(&v)?.into_iter().enumerate().map(|(i, x)| Valeur::Tuple(Rc::new(vec![Valeur::Ent(d + i as i64), x]))).collect())) }
            "zip" => { let mut l = Vec::new(); for v in std::mem::take(&mut a.p) { l.push(self.elements(&v)?); } a.nomme("strict"); let k = l.iter().map(Vec::len).min().unwrap_or(0); Ok(liste((0..k).map(|i| Valeur::Tuple(Rc::new(l.iter().map(|x| x[i].clone()).collect()))).collect())) }
            "list" | "tuple" => { let e = match a.prend("iterable") { Some(v) => self.elements(&v)?, None => Vec::new() }; Ok(if &**n == "list" { liste(e) } else { Valeur::Tuple(Rc::new(e)) }) }
            "dict" => { let mut r = Vec::new(); if let Some(v) = a.prend("iterable") { match v { Valeur::Dict(d) => r.clone_from(&d.borrow()), v => for x in self.elements(&v)? { let p = self.elements(&x)?; if p.len() != 2 { return self.faute("dict attend des couples."); } r.push((p[0].clone(), p[1].clone())); } } } for (k, v) in std::mem::take(&mut a.n) { r.push((Valeur::Texte(k), v)); } Ok(Valeur::Dict(Rc::new(RefCell::new(r)))) }
            "int" => { let v = a.prend("x").unwrap_or(Valeur::Ent(0)); match &v { Valeur::Texte(s) => s.trim().parse().map(Valeur::Ent).or_else(|_| self.faute(format!("« {s} » n'est pas un entier."))), v => Ok(Valeur::Ent(self.nombre(v)? as i64)) } }
            "float" => { let v = a.prend("x").unwrap_or(Valeur::Ent(0)); match &v { Valeur::Texte(s) => s.trim().parse().map(Valeur::Reel).or_else(|_| self.faute(format!("« {s} » n'est pas un nombre."))), v => reel(self.nombre(v)?) } }
            "str" => Ok(texte(a.prend("x").map_or(String::new(), |v| v.montre()))),
            "bool" => Ok(Valeur::Bool(a.prend("x").is_some_and(|v| v.vrai()))),
            "complex" => { let (x, y) = (self.place_nombre(a, "real", 0.0)?, self.place_nombre(a, "imag", 0.0)?); Ok(Valeur::Complexe(x, y)) }
            "abs" => { let v = a.prend("x").unwrap_or(Valeur::Rien); match v { Valeur::Ent(k) => Ok(Valeur::Ent(k.abs())), Valeur::Complexe(x, y) => reel(x.hypot(y)), v => self.partout(&v, &f64::abs) } }
            "min" | "max" => {
                let l = if a.p.len() == 1 { let v = a.p.remove(0); self.elements(&v)? } else { std::mem::take(&mut a.p) };
                let (cle, defaut) = (a.nomme("key"), a.nomme("default"));
                let mut m: Option<(f64, Valeur)> = None;
                for v in l { let k = match &cle { Some(f) => self.rappelle(f, vec![v.clone()])?, None => v.clone() }; let k = self.nombre(&k)?; if m.as_ref().is_none_or(|(x, _)| if &**n == "min" { k < *x } else { k > *x }) { m = Some((k, v)); } }
                match m.map(|x| x.1).or(defaut) { Some(v) => Ok(v), None => self.faute("Cette liste est vide.") }
            }
            "sum" => { let v = a.prend("iterable").unwrap_or(Valeur::Rien); let mut s = a.prend("start").unwrap_or(Valeur::Ent(0)); for x in self.elements(&v)? { s = calcule("+", &s, &x).or_else(|e| self.faute(e))?; } Ok(s) }
            "round" => { let v = a.prend("number").unwrap_or(Valeur::Rien); match a.prend("ndigits") { Some(d) if !matches!(d, Valeur::Rien) => { let k = 10f64.powi(self.entier(&d)? as i32); let x = self.nombre(&v)?; reel((x * k).round_ties_even() / k) } _ => Ok(Valeur::Ent(self.nombre(&v)?.round_ties_even() as i64)) } }
            "divmod" => { let (x, y) = self.deux(a)?; let q = calcule("//", &x, &y).or_else(|e| self.faute(e))?; let r = calcule("%", &x, &y).or_else(|e| self.faute(e))?; Ok(Valeur::Tuple(Rc::new(vec![q, r]))) }
            "pow" => { let (x, y) = self.deux(a)?; calcule("**", &x, &y).or_else(|e| self.faute(e)) }
            "sorted" => { let v = a.prend("iterable").unwrap_or(Valeur::Rien); let e = self.elements(&v)?; let (f, r) = (a.nomme("key"), self.arg_vrai(a, "reverse", false)); Ok(liste(self.trie(e, f, r)?)) }
            "reversed" => { let v = a.prend("iterable").unwrap_or(Valeur::Rien); let mut e = self.elements(&v)?; e.reverse(); Ok(liste(e)) }
            "map" | "filter" => { let f = a.prend("function").unwrap_or(Valeur::Rien); let mut l = Vec::new(); for v in std::mem::take(&mut a.p) { l.push(self.elements(&v)?); } let k = l.iter().map(Vec::len).min().unwrap_or(0); let mut r = Vec::new(); for i in 0..k { let v = self.rappelle(&f, l.iter().map(|x| x[i].clone()).collect())?; if &**n == "map" { r.push(v); } else if v.vrai() { r.push(l[0][i].clone()); } } Ok(liste(r)) }
            "any" | "all" => { let v = a.prend("iterable").unwrap_or(Valeur::Rien); let e = self.elements(&v)?; Ok(Valeur::Bool(if &**n == "any" { e.iter().any(Valeur::vrai) } else { e.iter().all(Valeur::vrai) })) }
            "print" => { let s = std::mem::take(&mut a.p).iter().map(Valeur::montre).collect::<Vec<_>>().join(" "); a.n.clear(); self.avise(format!("print : {s}")); Ok(Valeur::Rien) }
            "isinstance" => { let (v, c) = self.deux(a)?; if let Valeur::Classe(k) = &c { return Ok(Valeur::Bool(matches!(&v, Valeur::Objet(i) if self.monde.o(*i).famille.as_ref().is_some_and(|f| f.descend(&k.nom))))); } let noms = if let Valeur::Interne(c) = &c { vec![c.clone()] } else { self.elements(&c)?.iter().filter_map(|c| if let Valeur::Interne(c) = c { Some(c.clone()) } else { None }).collect() }; Ok(Valeur::Bool(noms.iter().any(|c| match (&v, &**c) { (Valeur::Ent(_), "int") | (Valeur::Reel(_), "float") | (Valeur::Texte(_), "str") | (Valeur::Liste(_), "list") | (Valeur::Tuple(_), "tuple") | (Valeur::Dict(_), "dict") | (Valeur::Bool(_), "bool") | (Valeur::Objet(_), "Mobject" | "VMobject") => true, (Valeur::Objet(i), "VGroup" | "Group") => self.monde.o(*i).classe == "VGroup", (Valeur::Objet(i), c) => self.monde.o(*i).classe == c, _ => false }))) }

            "always_redraw" => { let f = a.prend("func").unwrap_or(Valeur::Rien); let v = self.rappelle(&f, Vec::new())?; let i = self.objet(&v)?; self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((f, "__redessine".into()))), false)); Ok(v) }
            "always_shift" => { let i = self.arg_objet(a, "mobject")?; let d = self.place_point(a, "direction", [1.0, 0.0, 0.0])?; let v = self.place_nombre(a, "rate", 0.1)?; self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((vecteur(fois(d, v)), "__glisse".into()))), true)); Ok(Valeur::Objet(i)) }
            "always_rotate" => { let i = self.arg_objet(a, "mobject")?; let v = self.place_nombre(a, "rate", 20f64.to_radians())?; let p = a.nomme("about_point").unwrap_or(Valeur::Rien); self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((Valeur::Tuple(Rc::new(vec![Valeur::Reel(v), p])), "__tourne".into()))), true)); Ok(Valeur::Objet(i)) }
            "interpolate" => { let (x, y) = self.deux(a)?; let t = self.place_nombre(a, "alpha", 0.0)?; if let (Some(x), Some(y)) = (x.nombre(), y.nombre()) { return reel(geo::mele(x, y, t)); } Ok(vecteur(geo::entre(self.point(&x)?, self.point(&y)?, t))) }
            "inverse_interpolate" => { let (x, y) = self.deux(a)?; let v = self.place_nombre(a, "value", 0.0)?; let (x, y) = (self.nombre(&x)?, self.nombre(&y)?); if x == y { return self.faute("Division par zéro."); } reel((v - x) / (y - x)) }
            "interpolate_color" => { let (x, y) = self.deux(a)?; let t = self.place_nombre(a, "alpha", 0.0)?; Ok(Valeur::Couleur(melange(self.couleur(&x)?, self.couleur(&y)?, t as f32))) }
            "color_gradient" => { let v = a.prend("reference_colors").unwrap_or(Valeur::Rien); let l = self.couleurs(&v)?; let v = a.prend("length_of_output").unwrap_or(Valeur::Ent(2)); let k = self.compte(&v, 5000)?; Ok(liste((0..k).map(|i| Valeur::Couleur(super::formes::degrade(&l, i as f64 / (k.max(2) - 1) as f64))).collect())) }
            "ManimColor" | "Color" => { let v = a.prend("value").unwrap_or(Valeur::Rien); Ok(Valeur::Couleur(self.couleur(&v)?)) }
            "rgb_to_color" => { let v = a.prend("rgb").unwrap_or(Valeur::Rien); let p = v.nombres().unwrap_or_default(); if p.len() != 3 { return self.faute("Trois composantes sont attendues."); } let k = if p.iter().any(|x| *x > 1.0) { 255.0 } else { 1.0 }; Ok(Valeur::Couleur([0, 1, 2].map(|i| (p[i] / k) as f32))) }
            "hex_to_rgb" => { let v = a.prend("hex").unwrap_or(Valeur::Rien); let c = self.couleur(&v)?; Ok(vecteur(c.map(|x| (f64::from(x) * 255.0).round()))) }
            "normalize" => { let v = self.place_point(a, "vect", O)?; Ok(vecteur(geo::unitaire(v))) }
            "angle_of_vector" => { let v = self.place_point(a, "vector", O)?; reel(geo::angle_de(v)) }
            "angle_between_vectors" => { let (x, y) = self.deux(a)?; let (x, y) = (self.point(&x)?, self.point(&y)?); reel(geo::scalaire(geo::unitaire(x), geo::unitaire(y)).clamp(-1.0, 1.0).acos()) }
            "rotate_vector" => { let v = self.place_point(a, "vector", O)?; let t = self.place_nombre(a, "angle", 0.0)?; let axe = self.place_point(a, "axis", [0.0, 0.0, 1.0])?; Ok(vecteur(geo::tourne(v, t, axe))) }
            "midpoint" => { let (x, y) = self.deux(a)?; Ok(vecteur(geo::entre(self.point(&x)?, self.point(&y)?, 0.5))) }
            "center_of_mass" => { let v = a.prend("points").unwrap_or(Valeur::Rien); let e = self.elements(&v)?; let mut s = O; for p in &e { s = plus(s, self.point(p)?); } Ok(vecteur(fois(s, 1.0 / e.len().max(1) as f64))) }
            "line_intersection" => { let (x, y) = self.deux(a)?; let (x, y) = (self.elements(&x)?, self.elements(&y)?); if x.len() != 2 || y.len() != 2 { return self.faute("Deux droites, données par deux points chacune, sont attendues."); } let p: Vec<P3> = x.iter().chain(&y).map(|p| self.point(p)).collect::<Res<_>>()?; Ok(vecteur(self.croisement(p[0], p[1], p[2], p[3])?)) }
            "squish_rate_func" => { let f = a.prend("func").unwrap_or(Valeur::Rien); let f = self.allure(&f)?; let (x, y) = (self.place_nombre(a, "a", 0.4)?, self.place_nombre(a, "b", 0.6)?); Ok(Valeur::Allure(Allure::Serre(Rc::new(f), x, y))) }
            "not_quite_there" => { let f = match a.prend("func") { Some(f) => self.allure(&f)?, None => Allure::F(allures::douce) }; let p = self.place_nombre(a, "proportion", 0.7)?; Ok(Valeur::Allure(Allure::Part(Rc::new(f), p))) }
            _ => self.faute(format!("« {n} » n'est pas encore pris en charge.")),
        }
    }
    fn trie(&mut self, e: Vec<Valeur>, cle: Option<Valeur>, inverse: bool) -> Res<Vec<Valeur>> {
        let mut l = Vec::with_capacity(e.len());
        for v in e { let k = match &cle { Some(f) if !matches!(f, Valeur::Rien) => self.rappelle(f, vec![v.clone()])?, _ => v.clone() }; l.push((k, v)); }
        fn ordre(a: &Valeur, b: &Valeur) -> std::cmp::Ordering { match (a, b) { (Valeur::Texte(x), Valeur::Texte(y)) => x.cmp(y), (Valeur::Tuple(x), Valeur::Tuple(y)) => x.iter().zip(y.iter()).map(|(p, q)| ordre(p, q)).find(|o| o.is_ne()).unwrap_or(x.len().cmp(&y.len())), _ => match (a.nombre(), b.nombre()) { (Some(x), Some(y)) => x.total_cmp(&y), _ => std::cmp::Ordering::Equal } } }
        l.sort_by(|a, b| if inverse { ordre(&b.0, &a.0) } else { ordre(&a.0, &b.0) });
        Ok(l.into_iter().map(|x| x.1).collect())
    }

    /* ---------- valeurs ordinaires ---------- */
    pub fn attribut_valeur(&mut self, o: &Valeur, n: &Rc<str>) -> Res<Valeur> {
        let methode = || Ok(Valeur::Methode(Rc::new((o.clone(), n.clone()))));
        match (o, &**n) {
            (Valeur::Scene, _) => self.attribut_scene(n),
            (Valeur::Camera, _) => match &**n {
                "frame" => Ok(Valeur::Objet(CADRE)), "phi_tracker" => Ok(Valeur::Objet(PHI)), "theta_tracker" => Ok(Valeur::Objet(THETA)), "gamma_tracker" => Ok(Valeur::Objet(GAMMA)), "zoom_tracker" => Ok(Valeur::Objet(ZOOM)), "focal_distance_tracker" => Ok(Valeur::Objet(FOCALE)),
                "frame_width" => Ok(Valeur::Reel(self.monde.taille(CADRE)[0])), "frame_height" => Ok(Valeur::Reel(self.monde.taille(CADRE)[1])), "frame_center" => Ok(vecteur(self.monde.centre(CADRE))),
                "background_color" => Ok(Valeur::Couleur(self.fond)),
                "get_phi" | "get_theta" | "get_gamma" | "get_zoom" | "set_phi" | "set_theta" | "set_zoom" | "auto_zoom" => methode(),
                _ => self.faute(format!("La caméra n'a pas de réglage « {n} ».")),
            },
            (Valeur::Module("rate_functions"), _) => match allures::cherche(n) { Some(f) => Ok(Valeur::Allure(f)), None if matches!(&**n, "squish_rate_func" | "not_quite_there") => Ok(Valeur::Interne(n.clone())), None => self.faute(format!("Allure « {n} » inconnue.")) },
            (Valeur::Module("config"), k) => match k { "frame_width" => Ok(Valeur::Reel(self.cadre[0])), "frame_height" => Ok(Valeur::Reel(self.cadre[1])), "frame_x_radius" => Ok(Valeur::Reel(self.cadre[0] / 2.0)), "frame_y_radius" => Ok(Valeur::Reel(self.cadre[1] / 2.0)), "background_color" => Ok(Valeur::Couleur(self.fond)), "pixel_width" => Ok(Valeur::Ent(1920)), "pixel_height" => Ok(Valeur::Ent(1080)), "frame_rate" => Ok(Valeur::Ent(60)), _ => self.faute(format!("Le réglage « {n} » de config n'existe pas ici.")) },
            (Valeur::Module(m), _) => match module(m, n) { Some(v) => Ok(v), None => self.faute(format!("« {m}.{n} » n'est pas pris en charge.")) },
            (Valeur::Exact(x), _) => self.attribut_exact(&x.clone(), n),
            // Le résultat de solve_ivp : sol.t, sol.y, sol.sol.
            (Valeur::Dict(d), "t" | "y" | "sol" | "success") if d.borrow().iter().any(|x| x.0.egal(&texte("success"))) => { let v = d.borrow().iter().find(|x| x.0.egal(&texte(&**n))).map(|x| x.1.clone()); match v { Some(v) => Ok(v), None => self.faute("Ajoutez dense_output=True à solve_ivp pour lire sol.sol(t).") } }
            (Valeur::Complexe(x, _), "real") => Ok(Valeur::Reel(*x)),
            (Valeur::Complexe(_, y), "imag") => Ok(Valeur::Reel(*y)),
            (v, "real") if v.nombre().is_some() => Ok(v.clone()),
            (Valeur::Vecteur(l), "size") => Ok(Valeur::Ent(l.len() as i64)),
            (Valeur::Vecteur(l), "shape") => Ok(Valeur::Tuple(Rc::new(vec![Valeur::Ent(l.len() as i64)]))),
            (Valeur::Vecteur(_), "T") => Ok(o.clone()),
            (Valeur::Liste(_), "T") if matrice(o).is_some() => self.mathematiques("np", "transpose", &mut Args::place(vec![o.clone()])),
            (Valeur::Liste(_) | Valeur::Texte(_) | Valeur::Dict(_) | Valeur::Tuple(_) | Valeur::Vecteur(_) | Valeur::Couleur(_) | Valeur::Complexe(..), _) => methode(),
            (Valeur::Fonction(_) | Valeur::Methode(_), "__name__") => Ok(texte("fonction")),
            (Valeur::Interne(c), "__init__" | "setup") if super::catalogue::SCENES.contains(&&**c) => methode(),
            (Valeur::Interne(c), "set_default") => { let c = c.clone(); self.faute(format!("{c}.set_default n'est pas pris en charge : passez les réglages à chaque appel.")) }
            (Valeur::Rien, _) => self.faute(format!("« {n} » est demandé à une valeur vide (None).")),
            _ => self.faute(format!("« {n} » n'existe pas pour {}.", o.genre())),
        }
    }
    pub fn pose_attribut_valeur(&mut self, o: &Valeur, n: &Rc<str>, v: Valeur) -> Res<()> {
        match (o, &**n) {
            (Valeur::Scene, _) => { Rc::make_mut(&mut self.monde.attributs).insert(n.clone(), v); }
            (Valeur::Camera | Valeur::Module("config"), "background_color") => self.fond = self.couleur(&v)?,
            (Valeur::Camera, "frame") => self.avise("Le cadre de la caméra ne se remplace pas."),
            (Valeur::Camera | Valeur::Module("config"), "frame_width" | "frame_height") => {
                let x = self.nombre(&v)?;
                if !(x > 0.0) { return self.faute("Une taille positive est attendue."); }
                let k = usize::from(&**n == "frame_height");
                // Avant toute image, config fixe la taille de la scène ; la caméra, elle, garde ses proportions.
                if matches!(o, Valeur::Camera) { let mut a = Args::place(vec![v]); a.n.clear(); self.methode(CADRE, if k == 0 { "scale_to_fit_width" } else { "scale_to_fit_height" }, a)?; return Ok(()); }
                self.cadre[k] = x;
                let c = super::formes::rectangle(self.cadre[0], self.cadre[1]);
                self.monde.m(CADRE).points = Rc::new(c);
            }
            (Valeur::Module("config"), "pixel_width" | "pixel_height" | "frame_rate" | "quality" | "max_files_cached" | "disable_caching" | "verbosity" | "preview") => {}
            _ => return self.faute(format!("On ne peut pas régler « {n} » sur {}.", o.genre())),
        }
        Ok(())
    }
    pub fn methode_valeur(&mut self, o: &Valeur, n: &str, mut a: Args) -> Res<Valeur> {
        let a = &mut a;
        match o {
            Valeur::Module(m) => return self.mathematiques(m, n, a),
            Valeur::Exact(x) => return self.demande(&x.0.clone(), n, a),
            Valeur::Tuple(l) if matches!(n, "__exact__" | "__suit__") => return self.compose_exact(&l.clone(), n, a),
            // « ZoomedScene.__init__(self, zoom_factor=0.3) », l'ancienne écriture de super().
            Valeur::Interne(_) => { for (k, v) in std::mem::take(&mut a.n) { self.retient(&k, v); } return Ok(Valeur::Rien); }
            Valeur::Camera => {
                let k = match n { "get_phi" | "set_phi" => PHI, "get_theta" | "set_theta" => THETA, "get_gamma" => GAMMA, "auto_zoom" => { let mut b = Args::default(); std::mem::swap(&mut b, a); return self.methode(CADRE, "auto_zoom", b); } _ => ZOOM };
                if n.starts_with("set") { let v = self.place_nombre(a, "value", 0.0)?; self.monde.m(k).valeur = v; return Ok(Valeur::Rien); }
                return Ok(Valeur::Reel(self.monde.o(k).valeur));
            }
            Valeur::Couleur(c) => return Ok(match n { "to_hex" | "get_hex" => texte(format!("#{:02X}{:02X}{:02X}", (c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8)), "lighter" => Valeur::Couleur(melange(*c, [1.0; 3], self.place_nombre(a, "blend", 0.2)? as f32)), "darker" => Valeur::Couleur(melange(*c, [0.0; 3], self.place_nombre(a, "blend", 0.2)? as f32)), "to_rgb" => vecteur(c.map(f64::from)), "interpolate" => { let v = a.prend("other").unwrap_or(Valeur::Rien); let d = self.couleur(&v)?; Valeur::Couleur(melange(*c, d, self.place_nombre(a, "alpha", 0.5)? as f32)) } "invert" => Valeur::Couleur(c.map(|x| 1.0 - x)), _ => return self.faute(format!("« {n} » n'existe pas pour une couleur.")) }),
            Valeur::Complexe(x, y) => return if n == "conjugate" { Ok(Valeur::Complexe(*x, -y)) } else { self.faute(format!("« {n} » n'existe pas pour un complexe.")) },
            _ => {}
        }
        // Rouages : fonctions enveloppées par le moteur.
        match n {
            "__relie" => { let i = self.objet(&a.p[0])?; self.relie(i); return Ok(Valeur::Rien); }
            "__redessine" => { let i = self.objet(&a.p[0])?; let v = self.rappelle(o, Vec::new())?; let j = self.objet(&v)?; self.monde.devient(i, j); return Ok(Valeur::Rien); }
            "__glisse" => { let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); let d = self.point(o)?; self.monde.deplace(i, fois(d, dt)); return Ok(Valeur::Rien); }
            "__tourne" => { let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); let l = self.elements(o)?; let c = if matches!(l[1], Valeur::Rien) { self.monde.centre(i) } else { self.point(&l[1])? }; let v = self.nombre(&l[0])?; self.monde.tourne(i, v * dt, [0.0, 0.0, 1.0], c); return Ok(Valeur::Rien); }
            "__pousse" => { let l = self.elements(o)?; let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); let v = self.nombre(&l[1])?; self.pousse(&l[0], i, v * dt, 1, l[2].vrai())?; return Ok(Valeur::Rien); }
            "__coule" => { let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); self.coule(i, o, dt)?; return Ok(Valeur::Rien); }
            "__borde" => { let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); self.borde(i, o, dt)?; return Ok(Valeur::Rien); }
            "__suit" => { let l = self.elements(o)?; let (i, c) = (self.objet(&a.p[0])?, self.objet(&l[0])?); let p = plus(self.monde.centre(c), self.point(&l[1])?); self.monde.va(i, p); return Ok(Valeur::Rien); }
            "__decimal" => { let (i, t) = (self.objet(&a.p[0])?, a.p[1].clone()); let v = self.rappelle(o, vec![t])?; let x = self.nombre(&v)?; self.ecrit_nombre(i, x)?; return Ok(Valeur::Rien); }
            "__trace" => {
                let i = self.objet(&a.p[0])?;
                let v = self.rappelle(o, Vec::new())?;
                let q = self.point(&v)?;
                let mut l = (*self.monde.o(i).points).clone();
                let p = l.last().copied().unwrap_or(q);
                if l.is_empty() { l = vec![q; 4]; } else if distance(p, q) > 1e-6 { l.extend(geo::segment(p, q)); }
                let d = self.monde.o(i).valeur;
                if d > 0.0 { let garde = (d * 60.0) as usize * 4; if l.len() > garde { l.drain(..l.len() - garde); } }
                self.monde.m(i).points = Rc::new(l);
                return Ok(Valeur::Rien);
            }
            "__polaire" => { let t = self.nombre(&a.p[0])?; let v = self.rappelle(o, vec![Valeur::Reel(t)])?; let r = self.nombre(&v)?; return Ok(vecteur([r * t.cos(), r * t.sin(), 0.0])); }
            "__complexe" => {
                // Point seul, ou (x, y, z, t) d'une homotopie.
                let p = if a.p.len() == 1 { self.point(&a.p[0])? } else { [self.nombre(&a.p[0])?, self.nombre(&a.p[1])?, self.nombre(&a.p[2])?] };
                let mut l = vec![Valeur::Complexe(p[0], p[1])];
                if a.p.len() > 1 { l.push(a.p[3].clone()); }
                let v = self.rappelle(o, l)?;
                let q = if let Some(x) = v.nombre() { [x, 0.0, 0.0] } else { self.point(&v)? };
                return Ok(vecteur([q[0], q[1], p[2]]));
            }
            _ => {}
        }
        if matches!(n, "append" | "extend" | "insert" | "pop" | "remove" | "clear" | "sort" | "reverse" | "update" | "setdefault") { self.prudence(); }
        let inconnu = |m: &Machine| m.faute(format!("« {n} » n'existe pas pour {}.", o.genre()));
        match o {
            Valeur::Liste(l) => match n {
                "append" => { let v = a.prend("object").unwrap_or(Valeur::Rien); if l.borrow().len() > 200_000 { return self.faute("Cette liste est trop longue."); } l.borrow_mut().push(v); Ok(Valeur::Rien) }
                "extend" => { let v = a.prend("iterable").unwrap_or(Valeur::Rien); let e = self.elements(&v)?; l.borrow_mut().extend(e); Ok(Valeur::Rien) }
                "insert" => { let (k, v) = self.deux(a)?; let k = self.entier(&k)?; let n = l.borrow().len() as i64; let k = if k < 0 { (k + n).max(0) } else { k.min(n) }; l.borrow_mut().insert(k as usize, v); Ok(Valeur::Rien) }
                "pop" => { let k = a.prend("index").unwrap_or(Valeur::Ent(-1)); let n = l.borrow().len(); let k = self.rang(&k, n)?; Ok(l.borrow_mut().remove(k)) }
                "remove" => { let v = a.prend("value").unwrap_or(Valeur::Rien); let k = l.borrow().iter().position(|x| x.egal(&v)); match k { Some(k) => { l.borrow_mut().remove(k); Ok(Valeur::Rien) } None => self.faute("Cette valeur n'est pas dans la liste.") } }
                "reverse" => { l.borrow_mut().reverse(); Ok(Valeur::Rien) }
                "sort" => { let (f, r) = (a.nomme("key"), self.arg_vrai(a, "reverse", false)); let e = l.borrow().clone(); let e = self.trie(e, f, r)?; *l.borrow_mut() = e; Ok(Valeur::Rien) }
                "clear" => { l.borrow_mut().clear(); Ok(Valeur::Rien) }
                "copy" => Ok(liste(l.borrow().clone())),
                "tolist" => Ok(o.clone()),
                "index" | "count" => self.compte_dans(&l.borrow().clone(), n, a),
                "dot" => { let v = a.prend("b").unwrap_or(Valeur::Rien); produit(o, &v).or_else(|e| self.faute(e)) }
                _ => inconnu(self),
            },
            Valeur::Tuple(l) => if matches!(n, "index" | "count") { self.compte_dans(&l.clone(), n, a) } else { inconnu(self) },
            Valeur::Vecteur(l) => match n {
                "copy" | "flatten" | "ravel" | "astype" => Ok(o.clone()),
                "tolist" => Ok(liste(l.iter().map(|x| Valeur::Reel(*x)).collect())),
                "dot" | "sum" | "mean" | "max" | "min" | "std" | "argmax" | "argmin" | "round" | "clip" => { let mut b = Args { p: vec![o.clone()], n: Vec::new() }; b.p.append(&mut a.p); self.mathematiques("np", n, &mut b) }
                _ => inconnu(self),
            },
            Valeur::Dict(d) => match n {
                "items" => Ok(liste(d.borrow().iter().map(|(k, v)| Valeur::Tuple(Rc::new(vec![k.clone(), v.clone()]))).collect())),
                "keys" => Ok(liste(d.borrow().iter().map(|x| x.0.clone()).collect())),
                "values" => Ok(liste(d.borrow().iter().map(|x| x.1.clone()).collect())),
                "get" | "pop" | "setdefault" => { let k = a.prend("key").unwrap_or(Valeur::Rien); let v = a.prend("default"); let i = d.borrow().iter().position(|x| x.0.egal(&k)); match i { Some(i) => Ok(if n == "pop" { d.borrow_mut().remove(i).1 } else { d.borrow()[i].1.clone() }), None if n == "setdefault" => { let v = v.unwrap_or(Valeur::Rien); d.borrow_mut().push((k, v.clone())); Ok(v) } None if n == "pop" && v.is_none() => self.faute(format!("La clé « {} » n'existe pas.", k.montre())), None => Ok(v.unwrap_or(Valeur::Rien)) } }
                "update" => { if let Some(Valeur::Dict(e)) = a.prend("other") { let e = e.borrow().clone(); let mut d = d.borrow_mut(); for (k, v) in e { match d.iter_mut().find(|x| x.0.egal(&k)) { Some(x) => x.1 = v, None => d.push((k, v)) } } } Ok(Valeur::Rien) }
                "copy" => Ok(Valeur::Dict(Rc::new(RefCell::new(d.borrow().clone())))),
                _ => inconnu(self),
            },
            Valeur::Texte(s) => {
                let l = std::mem::take(&mut a.p);
                let mot = |m: &Machine, k: usize| -> Res<Rc<str>> { match l.get(k) { Some(v) => m.chaine(v), None => m.faute("Un texte est attendu.") } };
                Ok(match n {
                    "join" => { let e = self.elements(&l.first().cloned().unwrap_or(Valeur::Rien))?; let e = e.iter().map(|x| self.chaine(x)).collect::<Res<Vec<_>>>()?; texte(e.join(s)) }
                    "split" => liste(if l.is_empty() { s.split_whitespace().map(texte).collect() } else { let m = mot(self, 0)?; s.split(&*m).map(texte).collect() }),
                    "strip" => texte(s.trim()), "lstrip" => texte(s.trim_start()), "rstrip" => texte(s.trim_end()),
                    "upper" => texte(s.to_uppercase()), "lower" => texte(s.to_lowercase()), "capitalize" => { let mut c = s.chars(); texte(c.next().map_or(String::new(), |f| f.to_uppercase().collect::<String>() + c.as_str())) }
                    "replace" => { let (x, y) = (mot(self, 0)?, mot(self, 1)?); texte(s.replace(&*x, &y)) }
                    "startswith" => Valeur::Bool(s.starts_with(&*mot(self, 0)?)), "endswith" => Valeur::Bool(s.ends_with(&*mot(self, 0)?)),
                    "find" => Valeur::Ent(s.find(&*mot(self, 0)?).map_or(-1, |k| s[..k].chars().count() as i64)),
                    "count" => Valeur::Ent(s.matches(&*mot(self, 0)?).count() as i64),
                    "isdigit" => Valeur::Bool(!s.is_empty() && s.bytes().all(|c| c.is_ascii_digit())),
                    "zfill" | "ljust" | "rjust" | "center" => { let k = self.compte(l.first().unwrap_or(&Valeur::Rien), 1000)?; let f = match n { "zfill" => return Ok(texte(format!("{}{s}", "0".repeat(k.saturating_sub(s.chars().count()))))), "ljust" => "<", "rjust" => ">", _ => "^" }; texte(formate(o, &format!("{f}{k}")).or_else(|e| self.faute(e))?) }
                    "format" => {
                        let (mut r, mut reste, mut k) = (String::new(), &**s, 0);
                        while let Some(i) = reste.find(['{', '}']) {
                            r.push_str(&reste[..i]);
                            let c = &reste[i..i + 1];
                            if reste[i + 1..].starts_with(c) { r.push_str(c); reste = &reste[i + 2..]; continue; }
                            let Some(f) = reste[i..].find('}') else { return self.faute("Accolade non fermée dans format.") };
                            let (nom, fmt) = reste[i + 1..i + f].split_once(':').unwrap_or((&reste[i + 1..i + f], ""));
                            let v = if nom.is_empty() { k += 1; l.get(k - 1).cloned() } else if let Ok(j) = nom.parse::<usize>() { l.get(j).cloned() } else { a.nomme(nom) };
                            let Some(v) = v else { return self.faute(format!("Il manque la valeur « {nom} » pour format.")) };
                            r.push_str(&formate(&v, fmt).or_else(|e| self.faute(e))?);
                            reste = &reste[i + f + 1..];
                        }
                        r.push_str(reste);
                        texte(r)
                    }
                    _ => return inconnu(self),
                })
            }
            _ => inconnu(self),
        }
    }
    fn compte_dans(&mut self, l: &[Valeur], n: &str, a: &mut Args) -> Res<Valeur> { let v = a.prend("value").unwrap_or(Valeur::Rien); if n == "count" { return Ok(Valeur::Ent(l.iter().filter(|x| x.egal(&v)).count() as i64)); } match l.iter().position(|x| x.egal(&v)) { Some(k) => Ok(Valeur::Ent(k as i64)), None => self.faute("Cette valeur n'est pas dans la liste.") } }
}
