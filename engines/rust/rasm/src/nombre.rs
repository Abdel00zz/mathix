//! Un nombre de la figure : connu tout de suite, ou calculé pendant l'animation.
//! Tout ce qui est connu est calculé ici, une fois ; seul le reste part dans la figure.

use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub enum N {
    C(f64),
    V(Rc<str>),
    Moins(Rc<N>),
    Op(&'static str, Rc<N>, Rc<N>),
    F(&'static str, Vec<N>),
}
use N::{C, F, Moins, Op, V};

pub fn var(n: &str) -> N {
    V(n.into())
}
fn presque(a: f64) -> f64 {
    if a.abs() < 1e-13 { 0.0 } else { a }
}

impl N {
    pub fn cst(&self) -> Option<f64> {
        if let C(x) = self { Some(*x) } else { None }
    }
    pub fn oppose(self) -> N {
        match self {
            C(x) => C(-x),
            Moins(x) => (*x).clone(),
            Op("-", a, b) => Op("-", b, a),
            n => Moins(n.into()),
        }
    }
    pub fn op(o: &'static str, a: N, b: N) -> N {
        if let (C(x), C(y)) = (&a, &b) {
            return C(presque(calcule(o, *x, *y)));
        }
        match (o, &a, &b) {
            ("+", C(z), _) if *z == 0.0 => b,
            ("+" | "-", _, C(z)) if *z == 0.0 => a,
            ("+", _, C(y)) if *y < 0.0 => Op("-", a.into(), C(-y).into()),
            ("-", _, C(y)) if *y < 0.0 => Op("+", a.into(), C(-y).into()),
            ("+", _, Moins(y)) => N::op("-", a.clone(), (**y).clone()),
            ("+", Moins(x), _) => N::op("-", b.clone(), (**x).clone()),
            ("-", _, Moins(y)) => N::op("+", a.clone(), (**y).clone()),
            ("-", C(z), _) if *z == 0.0 => b.oppose(),
            ("-", _, _) if a == b => C(0.0),
            ("*", C(z), _) | ("*", _, C(z)) if *z == 0.0 => C(0.0),
            ("*", C(u), x) | ("*", x, C(u)) if *u == 1.0 => x.clone(),
            ("*", C(u), x) | ("*", x, C(u)) if *u == -1.0 => x.clone().oppose(),
            ("*", C(u), Op("*", v, x)) if v.cst().is_some() => N::op("*", C(u * v.cst().unwrap_or(1.0)), (**x).clone()),
            ("*", _, C(_)) => N::op("*", b, a),
            ("/", C(z), _) if *z == 0.0 => C(0.0),
            ("/" | "^", _, C(u)) if *u == 1.0 => a,
            ("^", _, C(z)) if *z == 0.0 => C(1.0),
            ("&&", C(x), n) | ("&&", n, C(x)) => if *x == 0.0 { C(0.0) } else { n.clone() },
            ("||", C(x), n) | ("||", n, C(x)) => if *x == 0.0 { n.clone() } else { C(1.0) },
            _ => Op(o, a.into(), b.into()),
        }
    }
    /// Une fonction, sous son nom pgfmath. Les angles y sont en degrés : `sin(deg(x))`.
    pub fn f(nom: &'static str, a: Vec<N>) -> N {
        if a.iter().all(|x| x.cst().is_some()) {
            let v: Vec<f64> = a.iter().filter_map(N::cst).collect();
            return C(presque(fonction(nom, &v)));
        }
        match (nom, a.as_slice()) {
            ("deg", [F("rad", x)]) | ("rad", [F("deg", x)]) => x[0].clone(),
            ("deg", [Moins(x)]) => N::f("deg", vec![(**x).clone()]).oppose(),
            ("deg", [Op("*", k, x)]) if k.cst().is_some() && matches!(**x, F("rad", _)) => N::op("*", (**k).clone(), N::f("deg", vec![(**x).clone()])),
            ("ifthenelse", [C(x), o, n]) => if *x == 0.0 { n.clone() } else { o.clone() },
            _ => F(nom, a),
        }
    }
    pub fn eval(&self, lire: &dyn Fn(&str) -> f64) -> f64 {
        match self {
            C(x) => *x,
            V(n) => lire(n),
            Moins(x) => -x.eval(lire),
            Op(o, a, b) => presque(calcule(o, a.eval(lire), b.eval(lire))),
            F(n, a) => presque(fonction(n, &a.iter().map(|x| x.eval(lire)).collect::<Vec<_>>())),
        }
    }
    pub fn variables(&self, f: &mut dyn FnMut(&Rc<str>)) {
        match self {
            C(_) => {}
            V(n) => f(n),
            Moins(x) => x.variables(f),
            Op(_, a, b) => { a.variables(f); b.variables(f); }
            F(_, a) => a.iter().for_each(|x| x.variables(f)),
        }
    }
    pub fn remplace(&self, nom: &str, par: &N) -> N {
        match self {
            C(_) => self.clone(),
            V(n) => if &**n == nom { par.clone() } else { self.clone() },
            Moins(x) => x.remplace(nom, par).oppose(),
            Op(o, a, b) => N::op(o, a.remplace(nom, par), b.remplace(nom, par)),
            F(n, a) => N::f(n, a.iter().map(|x| x.remplace(nom, par)).collect()),
        }
    }
    /// La dérivée exacte par rapport à `x`. `None` : une fonction que l'on ne sait pas dériver.
    pub fn derive(&self, x: &str) -> Option<N> {
        let mut depend = false;
        self.variables(&mut |v| depend |= &**v == x);
        if !depend { return Some(C(0.0)); }
        let k = |v: f64| C(v);
        Some(match self {
            C(_) => C(0.0),
            V(_) => C(1.0),
            Moins(a) => a.derive(x)?.oppose(),
            Op(o, a, b) => {
                let (da, db) = (a.derive(x)?, b.derive(x)?);
                match *o {
                    "+" | "-" => N::op(o, da, db),
                    "*" => plus(&fois(&da, b), &fois(a, &db)),
                    "/" => sur(&moins(&fois(&da, b), &fois(a, &db)), &N::op("^", (**b).clone(), k(2.0))),
                    "^" => match b.cst() {
                        Some(n) => fois(&fois(&k(n), &N::op("^", (**a).clone(), k(n - 1.0))), &da),
                        None => fois(self, &plus(&fois(&db, &N::f("ln", vec![(**a).clone()])), &fois(b, &sur(&da, a)))),
                    },
                    _ => return None,
                }
            }
            F(n, a) => {
                let (u, du) = (a.first()?, a.first()?.derive(x)?);
                let d = match *n {
                    "sin" => fois(&N::f("cos", vec![u.clone()]), &N::f("rad", vec![k(1.0)])),
                    "cos" => fois(&N::f("sin", vec![u.clone()]), &N::f("rad", vec![k(-1.0)])),
                    "tan" => fois(&plus(&k(1.0), &N::op("^", self.clone(), k(2.0))), &N::f("rad", vec![k(1.0)])),
                    "deg" => N::f("deg", vec![k(1.0)]),
                    "rad" => N::f("rad", vec![k(1.0)]),
                    "atan" => fois(&N::f("deg", vec![k(1.0)]), &sur(&k(1.0), &plus(&k(1.0), &N::op("^", u.clone(), k(2.0))))),
                    "sqrt" => sur(&k(1.0), &fois(&k(2.0), self)),
                    "cbrt" => sur(&k(1.0), &fois(&k(3.0), &N::op("^", self.clone(), k(2.0)))),
                    "exp" => self.clone(),
                    "ln" => sur(&k(1.0), u),
                    "log10" => sur(&k(1.0), &fois(&k(std::f64::consts::LN_10), u)),
                    "abs" => N::f("sign", vec![u.clone()]),
                    "sinh" => N::f("cosh", vec![u.clone()]),
                    "cosh" => N::f("sinh", vec![u.clone()]),
                    _ => return None,
                };
                fois(&d, &du)
            }
        })
    }
    /// Nombre d'opérations : au-delà de quelques-unes, une valeur mérite un nom.
    pub fn poids(&self) -> usize {
        match self {
            C(_) | V(_) => 0,
            Moins(x) => x.poids(),
            Op(_, a, b) => 1 + a.poids() + b.poids(),
            F(_, a) => 1 + a.iter().map(N::poids).sum::<usize>(),
        }
    }
    fn rang(&self) -> u8 {
        match self {
            C(x) => if *x < 0.0 { 4 } else { 9 },
            V(_) | F(..) => 9,
            Moins(_) => 4,
            Op(o, ..) => match *o { "||" => 0, "&&" => 1, "+" | "-" => 3, "*" | "/" => 5, "^" => 7, _ => 2 },
        }
    }
    fn dans(&self, s: &mut String, mini: u8) {
        let p = self.rang() < mini;
        if p { s.push('('); }
        match self {
            C(x) => s.push_str(&chiffres(*x)),
            V(n) => { s.push('\\'); s.push_str(n); }
            Moins(x) => { s.push('-'); x.dans(s, 5); }
            Op("^", a, b) => { /* \x^2 vaut -(3^2) dans LaTeX quand \x = -3 : la base garde ses parenthèses */
                if matches!(**a, C(x) if x >= 0.0) { a.dans(s, 9); } else { s.push('('); a.dans(s, 0); s.push(')'); }
                s.push('^');
                b.dans(s, 9);
            }
            Op(o, a, b) => {
                let r = self.rang();
                a.dans(s, r);
                s.push_str(o);
                b.dans(s, if matches!(*o, "-" | "/") || r == 2 { r + 1 } else if *o == "*" || *o == "+" { r.max(4) + u8::from(*o == "*") } else { r });
            }
            F(n, a) => {
                s.push_str(n);
                s.push('(');
                for (i, x) in a.iter().enumerate() {
                    if i > 0 { s.push(','); }
                    x.dans(s, 0);
                }
                s.push(')');
            }
        }
        if p { s.push(')'); }
    }
    pub fn ecrit(&self) -> String {
        let mut s = String::new();
        self.dans(&mut s, 0);
        s
    }
}

/// Un nombre lisible : cinq décimales au plus, sans zéros inutiles.
pub fn chiffres(x: f64) -> String {
    if !x.is_finite() {
        return "0".into();
    }
    let s = if x != 0.0 && x.abs() < 1e-3 { format!("{x:.9}") } else { format!("{x:.5}") };
    let s = s.trim_end_matches('0').trim_end_matches('.');
    if s == "-0" || s.is_empty() { "0".into() } else { s.into() }
}
/// Un nombre dans une phrase : virgule française.
pub fn francais(x: f64, decimales: usize) -> String {
    let s = format!("{x:.decimales$}");
    let s = if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.') } else { &s };
    (if s == "-0" { "0" } else { s }).replace('.', "{,}")
}

fn calcule(o: &str, a: f64, b: f64) -> f64 {
    let v = |x: bool| f64::from(u8::from(x));
    match o {
        "+" => a + b,
        "-" => a - b,
        "*" => a * b,
        "/" => a / b,
        "^" => a.powf(b),
        "<" => v(a < b),
        ">" => v(a > b),
        "<=" => v(a <= b + 1e-9),
        ">=" => v(a >= b - 1e-9),
        "==" => v((a - b).abs() < 1e-9),
        "!=" => v((a - b).abs() >= 1e-9),
        "&&" => v(a != 0.0 && b != 0.0),
        "||" => v(a != 0.0 || b != 0.0),
        _ => f64::NAN,
    }
}
fn fonction(n: &str, a: &[f64]) -> f64 {
    let x = a.first().copied().unwrap_or(f64::NAN);
    let y = a.get(1).copied().unwrap_or(f64::NAN);
    match n {
        "sin" => x.to_radians().sin(),
        "cos" => x.to_radians().cos(),
        "tan" => x.to_radians().tan(),
        "asin" => x.asin().to_degrees(),
        "acos" => x.acos().to_degrees(),
        "atan" => x.atan().to_degrees(),
        "atan2" => x.atan2(y).to_degrees(),
        "deg" => x.to_degrees(),
        "rad" => x.to_radians(),
        "sinh" => x.sinh(),
        "cosh" => x.cosh(),
        "tanh" => x.tanh(),
        "sqrt" => x.sqrt(),
        "cbrt" => x.cbrt(),
        "abs" => x.abs(),
        "exp" => x.exp(),
        "ln" => x.ln(),
        "log10" => x.log10(),
        "floor" => x.floor(),
        "ceil" => x.ceil(),
        "round" => x.round(),
        "sign" => if x == 0.0 { 0.0 } else { x.signum() },
        "min" => a.iter().copied().fold(f64::INFINITY, f64::min),
        "max" => a.iter().copied().fold(f64::NEG_INFINITY, f64::max),
        "veclen" => x.hypot(y),
        "Mod" => x.rem_euclid(y),
        "factorial" => (1..=(x.round().max(0.0) as u32).min(170)).map(f64::from).product(),
        "gcd" => { let (mut a, mut b) = (x.round().abs(), y.round().abs()); while b > 0.5 { (a, b) = (b, a % b); } a }
        "not" => f64::from(u8::from(x == 0.0)),
        "ifthenelse" => if x == 0.0 { a.get(2).copied().unwrap_or(f64::NAN) } else { y },
        _ => f64::NAN,
    }
}

/// Un point ou un vecteur.
pub type P = [N; 2];
pub fn c(x: f64) -> N {
    C(x)
}
pub fn plus(a: &N, b: &N) -> N {
    N::op("+", a.clone(), b.clone())
}
pub fn moins(a: &N, b: &N) -> N {
    N::op("-", a.clone(), b.clone())
}
pub fn fois(a: &N, b: &N) -> N {
    N::op("*", a.clone(), b.clone())
}
pub fn sur(a: &N, b: &N) -> N {
    N::op("/", a.clone(), b.clone())
}
pub fn somme(a: &P, b: &P) -> P {
    [plus(&a[0], &b[0]), plus(&a[1], &b[1])]
}
pub fn ecart(a: &P, b: &P) -> P {
    [moins(&b[0], &a[0]), moins(&b[1], &a[1])]
}
pub fn etire(k: &N, a: &P) -> P {
    [fois(k, &a[0]), fois(k, &a[1])]
}
pub fn scal(a: &P, b: &P) -> N {
    plus(&fois(&a[0], &b[0]), &fois(&a[1], &b[1]))
}
pub fn det(a: &P, b: &P) -> N {
    moins(&fois(&a[0], &b[1]), &fois(&a[1], &b[0]))
}
pub fn norme(a: &P) -> N {
    N::f("veclen", vec![a[0].clone(), a[1].clone()])
}
/// Direction d'un vecteur, en degrés.
pub fn cap(a: &P) -> N {
    N::f("atan2", vec![a[1].clone(), a[0].clone()])
}
/// Le point à la distance `r` et à l'angle `t` (en degrés) de `o`.
pub fn polaire(o: &P, r: &N, t: &N) -> P {
    [plus(&o[0], &fois(r, &N::f("cos", vec![t.clone()]))), plus(&o[1], &fois(r, &N::f("sin", vec![t.clone()])))]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ce_qui_est_connu_est_calcule() {
        let x = var("x");
        assert_eq!(plus(&c(1.0), &c(2.0)), c(3.0));
        assert_eq!(fois(&c(0.0), &x), c(0.0));
        assert_eq!(moins(&x, &x), c(0.0));
        assert_eq!(fois(&c(2.0), &fois(&c(3.0), &x)).ecrit(), "6*\\x");
        assert_eq!(N::f("sin", vec![N::f("deg", vec![N::f("rad", vec![x])])]).ecrit(), "sin(\\x)");
    }
    #[test]
    fn les_parentheses_sont_celles_du_calcul() {
        let (a, b) = (var("a"), var("b"));
        let lire = |n: &str| if n == "a" { -3.0 } else { 2.0 };
        for (n, s) in [
            (N::op("^", a.clone(), c(2.0)), "(\\a)^2"),
            (moins(&a, &moins(&b, &c(1.0))), "\\a-(\\b-1)"),
            (sur(&a, &fois(&b, &a)), "\\a/(\\b*\\a)"),
            (fois(&plus(&a, &b), &b), "(\\a+\\b)*\\b"),
            (fois(&a, &sur(&b, &a)), "\\a*(\\b/\\a)"),
            (fois(&a, &b.clone().oppose()), "\\a*(-\\b)"),
            (plus(&a, &sur(&b, &c(2.0))), "\\a+\\b/2"),
        ] {
            assert_eq!(n.ecrit(), s);
            assert!(n.eval(&lire).is_finite());
        }
        assert_eq!(N::op("^", a, c(2.0)).eval(&lire), 9.0);
    }
    #[test]
    fn la_derivee_est_celle_du_cours() {
        let x = var("x");
        let r = |u: &N| N::f("deg", vec![u.clone()]);
        for f in [
            N::op("^", x.clone(), c(3.0)), N::f("sin", vec![r(&fois(&c(2.0), &x))]), N::f("exp", vec![fois(&x, &x)]), sur(&N::f("ln", vec![x.clone()]), &x),
            N::f("sqrt", vec![plus(&x, &c(1.0))]), N::f("tan", vec![r(&x)]), N::op("^", c(2.0), x.clone()), N::f("rad", vec![N::f("atan", vec![x.clone()])]),
        ] {
            let d = f.derive("x").unwrap();
            for a in [0.3, 0.9, 1.2] {
                let h = 1e-6;
                let n = (f.eval(&|_| a + h) - f.eval(&|_| a - h)) / (2.0 * h);
                assert!((d.eval(&|_| a) - n).abs() < 1e-5 * (1.0 + n.abs()), "{} en {a}", f.ecrit());
            }
        }
        assert_eq!(N::f("floor", vec![x.clone()]).derive("x"), None);
    }
    #[test]
    fn les_nombres_s_ecrivent_court() {
        assert_eq!(chiffres(1.0 / 3.0), "0.33333");
        assert_eq!(chiffres(-2.0), "-2");
        assert_eq!(chiffres(0.0001), "0.0001");
        assert_eq!(francais(2.5, 2), "2{,}5");
        assert_eq!(francais(10.0, 0), "10");
    }
}
