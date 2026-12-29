//! Une expression pgfmath traduite en suite d'opérations (voir `engines/tikz/src/programme.js`).
//! Le même programme se calcule avec des nombres, ou avec des [`Jet`] : la valeur et ses dérivées
//! premières et secondes par rapport à deux variables, exactes, sans différence finie.

pub const PILE: usize = 32;
const DEG: f64 = std::f64::consts::PI / 180.0;

// Aucun branchement ni appel utilisateur : un programme se termine toujours.
pub enum Op {
    Nombre(f64),
    Variable(usize),
    Binaire(u8),
    Unaire(u8),
}

/// Lit un programme de `variables` variables (une ou deux).
pub fn lire(code: &[f64], variables: usize) -> Option<Vec<Op>> {
    if code.len() > 256 { return None; }
    let mut ops = Vec::with_capacity(code.len());
    let mut hauteur = 0;
    let mut tokens = code.iter();
    while let Some(&t) = tokens.next() {
        if t.fract() != 0. || !(0. ..=28.).contains(&t) { return None; }
        let op = match t as u8 {
            0 => { hauteur += 1; Op::Nombre(*tokens.next()?) }
            1 => { hauteur += 1; Op::Variable(0) }
            20 if variables > 1 => { hauteur += 1; Op::Variable(1) }
            n @ (2..=6 | 27 | 28) if hauteur >= 2 => { hauteur -= 1; Op::Binaire(n) }
            n @ (7..=19 | 21..=26) if hauteur >= 1 => Op::Unaire(n),
            _ => return None,
        };
        if hauteur > PILE { return None; }
        ops.push(op);
    }
    (hauteur == 1).then_some(ops)
}

pub trait Valeur: Copy {
    fn nombre(x: f64) -> Self;
    fn binaire(n: u8, a: Self, b: Self) -> Self;
    fn unaire(n: u8, a: Self) -> Self;
    fn fini(&self) -> bool;
}

pub fn calcule<V: Valeur>(ops: &[Op], x: &[V], p: &mut [V; PILE]) -> Option<V> {
    let mut i = 0;
    for op in ops {
        match *op {
            Op::Nombre(v) => { p[i] = V::nombre(v); i += 1; }
            Op::Variable(k) => { p[i] = *x.get(k)?; i += 1; }
            Op::Binaire(n) => { i -= 1; p[i - 1] = V::binaire(n, p[i - 1], p[i]); }
            Op::Unaire(n) => p[i - 1] = V::unaire(n, p[i - 1]),
        }
        if !p[i - 1].fini() { return None; }
    }
    Some(p[0])
}

// Un sinus de 180° vaut zéro, comme dans pgfmath.
fn net(y: f64) -> f64 { if y.abs() < 1e-15 { 0. } else { y } }

impl Valeur for f64 {
    fn nombre(x: f64) -> Self { x }
    fn fini(&self) -> bool { self.is_finite() }
    fn binaire(n: u8, a: Self, b: Self) -> Self {
        match n {
            2 => a + b,
            3 => a - b,
            4 => a * b,
            5 => a / b,
            6 => a.powf(b),
            27 => a.min(b),
            28 => a.max(b),
            _ => f64::NAN,
        }
    }
    fn unaire(n: u8, a: Self) -> Self {
        match n {
            7 => -a,
            8 => a.abs(),
            9 => a.sqrt(),
            10 => a.exp(),
            11 => a.ln(),
            12 => a.sin(),
            13 => a.cos(),
            14 => a.tan(),
            15 => net((a * DEG).sin()),
            16 => net((a * DEG).cos()),
            17 => (a * DEG).tan(),
            18 => a / DEG,
            19 => a * DEG,
            21 => a.sinh(),
            22 => a.cosh(),
            23 => a.tanh(),
            24 => a.asin() / DEG,
            25 => a.acos() / DEG,
            26 => a.atan() / DEG,
            _ => f64::NAN,
        }
    }
}

/// Une valeur et ses dérivées : ∂u, ∂v, ∂uu, ∂uv, ∂vv.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Jet {
    pub x: f64,
    pub d: [f64; 2],
    pub dd: [f64; 3],
}

impl Jet {
    pub fn variable(x: f64, k: usize) -> Self {
        let mut d = [0.; 2];
        d[k] = 1.;
        Jet { x, d, dd: [0.; 3] }
    }
    /// f(self), connaissant f, f′ et f″ en ce point.
    fn compose(self, f: f64, f1: f64, f2: f64) -> Self {
        let [a, b] = self.d;
        // 0 × ∞ : une direction où rien ne varie n'apporte rien.
        let m = |k: f64, y: f64| if y == 0. { 0. } else { k * y };
        Jet {
            x: f,
            d: [m(f1, a), m(f1, b)],
            dd: [
                m(f2, a * a) + m(f1, self.dd[0]),
                m(f2, a * b) + m(f1, self.dd[1]),
                m(f2, b * b) + m(f1, self.dd[2]),
            ],
        }
    }
    fn plus(self, o: Self, k: f64) -> Self {
        Jet {
            x: self.x + k * o.x,
            d: [0, 1].map(|i| self.d[i] + k * o.d[i]),
            dd: [0, 1, 2].map(|i| self.dd[i] + k * o.dd[i]),
        }
    }
    fn fois(self, o: Self) -> Self {
        let (a, b) = (self, o);
        let second = |i: usize, j: usize, k: usize| {
            a.dd[k] * b.x + a.d[i] * b.d[j] + a.d[j] * b.d[i] + a.x * b.dd[k]
        };
        Jet {
            x: a.x * b.x,
            d: [0, 1].map(|i| a.d[i] * b.x + a.x * b.d[i]),
            dd: [second(0, 0, 0), second(0, 1, 1), second(1, 1, 2)],
        }
    }
    fn constant(&self) -> bool { self.d == [0.; 2] && self.dd == [0.; 3] }
}

impl Valeur for Jet {
    fn nombre(x: f64) -> Self { Jet { x, ..Default::default() } }
    // Une dérivée infinie (pointe d'un cône) se traite plus haut, pas ici.
    fn fini(&self) -> bool { self.x.is_finite() }
    fn binaire(n: u8, a: Self, b: Self) -> Self {
        match n {
            2 => a.plus(b, 1.),
            3 => a.plus(b, -1.),
            4 => a.fois(b),
            5 => a.fois(b.compose(1. / b.x, -1. / (b.x * b.x), 2. / (b.x * b.x * b.x))),
            6 if b.constant() => {
                let c = b.x;
                let k = |m: f64, e: f64| if m == 0. { 0. } else { m * a.x.powf(e) };
                a.compose(a.x.powf(c), k(c, c - 1.), k(c * (c - 1.), c - 2.))
            }
            6 => Jet::unaire(10, b.fois(Jet::unaire(11, a))),
            27 => if a.x <= b.x { a } else { b },
            28 => if a.x >= b.x { a } else { b },
            _ => Jet::nombre(f64::NAN),
        }
    }
    fn unaire(n: u8, a: Self) -> Self {
        let x = a.x;
        let f = f64::unaire(n, x);
        let (d, e) = match n {
            7 => (-1., 0.),
            8 => (if x < 0. { -1. } else { 1. }, 0.),
            9 => (0.5 / f, -0.25 / (f * x)),
            10 => (f, f),
            11 => (1. / x, -1. / (x * x)),
            12 => (x.cos(), -f),
            13 => (-x.sin(), -f),
            14 => (1. + f * f, 2. * f * (1. + f * f)),
            15 => (DEG * (x * DEG).cos(), -DEG * DEG * f),
            16 => (-DEG * (x * DEG).sin(), -DEG * DEG * f),
            17 => (DEG * (1. + f * f), 2. * DEG * DEG * f * (1. + f * f)),
            18 => (1. / DEG, 0.),
            19 => (DEG, 0.),
            21 => (x.cosh(), f),
            22 => (x.sinh(), f),
            23 => (1. - f * f, -2. * f * (1. - f * f)),
            24 | 25 => {
                let (s, r) = (if n == 24 { 1. } else { -1. }, 1. - x * x);
                (s / (r.sqrt() * DEG), s * x / (r * r.sqrt() * DEG))
            }
            26 => {
                let r = 1. + x * x;
                (1. / (r * DEG), -2. * x / (r * r * DEG))
            }
            _ => (f64::NAN, f64::NAN),
        };
        a.compose(f, d, e)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les dérivées exactes contre des différences finies, pour chaque fonction.
    #[test]
    fn derivees_exactes() {
        let h = 1e-4;
        for n in (7..=19).chain(21..=26) {
            // f(u²·v/3 + 0,2)
            let code = [1., 1., 4., 20., 4., 0., 3., 5., 0., 0.2, 2., n as f64];
            let ops = lire(&code, 2).unwrap();
            let f = |u: f64, v: f64| calcule(&ops, &[u, v], &mut [0.; PILE]).unwrap();
            let (u, v) = (0.9, 0.7);
            let j = calcule(&ops, &[Jet::variable(u, 0), Jet::variable(v, 1)], &mut [Jet::default(); PILE]).unwrap();
            let proche = |a: f64, b: f64, quoi: &str| {
                assert!((a - b).abs() < 1e-3 * (1. + a.abs()), "{n} {quoi} : {a} contre {b}")
            };
            proche(j.x, f(u, v), "f");
            proche(j.d[0], (f(u + h, v) - f(u - h, v)) / (2. * h), "u");
            proche(j.d[1], (f(u, v + h) - f(u, v - h)) / (2. * h), "v");
            proche(j.dd[0], (f(u + h, v) - 2. * f(u, v) + f(u - h, v)) / (h * h), "uu");
            proche(j.dd[1], (f(u + h, v + h) - f(u + h, v - h) - f(u - h, v + h) + f(u - h, v - h)) / (4. * h * h), "uv");
            proche(j.dd[2], (f(u, v + h) - 2. * f(u, v) + f(u, v - h)) / (h * h), "vv");
        }
    }

    #[test]
    fn puissances_et_quotients() {
        // u^v puis u/v, dérivées connues
        let ops = lire(&[1., 20., 6.], 2).unwrap();
        let j = calcule(&ops, &[Jet::variable(2., 0), Jet::variable(3., 1)], &mut [Jet::default(); PILE]).unwrap();
        assert!((j.x - 8.).abs() < 1e-12 && (j.d[0] - 12.).abs() < 1e-12 && (j.d[1] - 8. * 2f64.ln()).abs() < 1e-12);
        // (−2)² reste défini, 0² a pour dérivée seconde 2
        let ops = lire(&[1., 0., 2., 6.], 2).unwrap();
        let j = calcule(&ops, &[Jet::variable(0., 0)], &mut [Jet::default(); PILE]).unwrap();
        assert_eq!((j.x, j.d, j.dd), (0., [0., 0.], [2., 0., 0.]));
        assert!(lire(&[20.], 1).is_none(), "une seule variable");
        assert!(lire(&[1., 20., 29.], 2).is_none());
    }
}
