//! Le hasard, tel que Python et numpy le tirent : une même graine donne ici les mêmes nombres que chez eux.
//!
//! Trois sources : `random` de Python et `np.random` (Mersenne Twister), et chaque `np.random.default_rng(graine)`
//! (PCG64). Elles font partie du monde : revenir en arrière dans l'animation les ramène aussi.
use super::interprete::{Args, Machine, Res};
use super::numpy::{forme, grille, nombres};
use super::python::{du, natives};
use super::tableau::{self, Forme, Tableau, Type};
use super::valeurs::{Native, Valeur, calcule, dico, liste, texte, tuple};
use std::rc::Rc;

/* ---------- les générateurs ---------- */
/// Mersenne Twister, 623 fois équidistribué.
#[derive(Clone)]
pub struct Twister { l: [u32; 624], k: usize }
impl Twister {
    fn simple(graine: u32) -> Twister { let mut l = [0; 624]; l[0] = graine; for i in 1..624 { let x: u32 = l[i - 1]; l[i] = 1_812_433_253_u32.wrapping_mul(x ^ (x >> 30)).wrapping_add(i as u32); } Twister { l, k: 624 } }
    fn par_mots(mots: &[u32]) -> Twister {
        let mut t = Twister::simple(19_650_218);
        let l = &mut t.l;
        let (mut i, mut j) = (1, 0);
        for _ in 0..624.max(mots.len()) {
            l[i] = (l[i] ^ (l[i - 1] ^ (l[i - 1] >> 30)).wrapping_mul(1_664_525)).wrapping_add(mots[j]).wrapping_add(j as u32);
            i += 1; j += 1;
            if i >= 624 { l[0] = l[623]; i = 1; }
            if j >= mots.len() { j = 0; }
        }
        for _ in 0..623 { l[i] = (l[i] ^ (l[i - 1] ^ (l[i - 1] >> 30)).wrapping_mul(1_566_083_941)).wrapping_sub(i as u32); i += 1; if i >= 624 { l[0] = l[623]; i = 1; } }
        l[0] = 0x8000_0000;
        t
    }
    fn mot(&mut self) -> u32 {
        if self.k >= 624 {
            let l = &mut self.l;
            for i in 0..624 { let y = (l[i] & 0x8000_0000) | (l[(i + 1) % 624] & 0x7fff_ffff); l[i] = l[(i + 397) % 624] ^ (y >> 1) ^ if y & 1 == 1 { 0x9908_b0df } else { 0 }; }
            self.k = 0;
        }
        let mut y = self.l[self.k];
        self.k += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }
}
/// PCG64, le générateur de `default_rng`.
#[derive(Clone)]
pub struct Pcg { etat: u128, pas: u128, reste: Option<u32> }
impl Pcg {
    /// La graine, coupée en mots de 32 bits, est mélangée comme par `SeedSequence`.
    fn new(mots: &[u32]) -> Pcg {
        let brouille = |x: u32, c: &mut u32, par: u32| { let mut x = x ^ *c; *c = c.wrapping_mul(par); x = x.wrapping_mul(*c); x ^ (x >> 16) };
        let mele = |x: u32, y: u32| { let r = 0xca01_f9dd_u32.wrapping_mul(x).wrapping_sub(0x4973_f715_u32.wrapping_mul(y)); r ^ (r >> 16) };
        let (mut c, mut bassin) = (0x43b0_d7e5_u32, [0u32; 4]);
        const A: u32 = 0x931e_8875;
        for (i, b) in bassin.iter_mut().enumerate() { *b = brouille(mots.get(i).copied().unwrap_or(0), &mut c, A); }
        for i in 0..4 { for j in 0..4 { if i != j { bassin[j] = mele(bassin[j], brouille(bassin[i], &mut c, A)); } } }
        for m in mots.iter().skip(4) { for b in &mut bassin { *b = mele(*b, brouille(*m, &mut c, A)); } }
        let mut c = 0x8b51_f9dd_u32;
        let m: Vec<u64> = (0..8).map(|i| u64::from(brouille(bassin[i % 4], &mut c, 0x58f3_8ded))).collect();
        let long = |i: usize| m[2 * i] | m[2 * i + 1] << 32;
        let (depart, suite) = (u128::from(long(0)) << 64 | u128::from(long(1)), u128::from(long(2)) << 64 | u128::from(long(3)));
        let mut p = Pcg { etat: 0, pas: suite << 1 | 1, reste: None };
        p.avance();
        p.etat = p.etat.wrapping_add(depart);
        p.avance();
        p
    }
    fn avance(&mut self) { self.etat = self.etat.wrapping_mul(2_549_297_995_355_413_924_u128 << 64 | 4_865_540_595_714_422_341).wrapping_add(self.pas); }
    fn long(&mut self) -> u64 { self.avance(); (((self.etat >> 64) as u64) ^ self.etat as u64).rotate_right((self.etat >> 122) as u32) }
    fn mot(&mut self) -> u32 { if let Some(x) = self.reste.take() { return x; } let x = self.long(); self.reste = Some((x >> 32) as u32); x as u32 }
}

#[derive(Clone)]
pub enum Source { Twister(Twister, Option<f64>), Pcg(Pcg) }
impl Source {
    pub fn python(graine: u64) -> Source { let m = [graine as u32, (graine >> 32) as u32]; Source::Twister(Twister::par_mots(if m[1] == 0 { &m[..1] } else { &m }), None) }
    pub fn ancien(graine: u32) -> Source { Source::Twister(Twister::simple(graine), None) }
    fn mot(&mut self) -> u32 { match self { Source::Twister(t, _) => t.mot(), Source::Pcg(p) => p.mot() } }
    fn long(&mut self) -> u64 { match self { Source::Twister(t, _) => { let bas = u64::from(t.mot()); u64::from(t.mot()) << 32 | bas } Source::Pcg(p) => p.long() } }
    /// Un nombre de [0 ; 1[, à 53 bits.
    pub fn part(&mut self) -> f64 { match self { Source::Twister(t, _) => { let (a, b) = (t.mot() >> 5, t.mot() >> 6); (f64::from(a) * 67_108_864.0 + f64::from(b)) / 9_007_199_254_740_992.0 } Source::Pcg(p) => (p.long() >> 11) as f64 / 9_007_199_254_740_992.0 } }
    fn est_pcg(&self) -> bool { matches!(self, Source::Pcg(_)) }
    /// Un entier de 0 à `n` − 1, par rejet sur les bits : la méthode de Python.
    fn sous(&mut self, n: u64) -> u64 {
        if n < 2 { if n == 1 { self.mot(); } return 0; }
        let k = 64 - n.leading_zeros();
        loop { let r = if k <= 32 { u64::from(self.mot() >> (32 - k)) } else { let bas = u64::from(self.mot()); bas | u64::from(self.mot() >> (64 - k)) << 32 }; if r < n { return r; } }
    }
    /// Un entier de 0 à `n`, compris : la méthode de numpy, avec un masque pour l'ancien générateur, par produit pour le nouveau.
    fn jusque(&mut self, n: u64) -> u64 {
        if n == 0 { return 0; }
        if !self.est_pcg() {
            let masque = u64::MAX >> n.leading_zeros();
            loop { let r = if n <= 0xffff_ffff { u64::from(self.mot()) } else { self.long() } & masque; if r <= n { return r; } }
        }
        if n == 0xffff_ffff { return u64::from(self.mot()); }
        if n == u64::MAX { return self.long(); }
        if n < 0xffff_ffff {
            let l = n + 1;
            let mut m = u64::from(self.mot()) * l;
            if (m as u32 as u64) < l { let seuil = (0xffff_ffff - n) % l; while (m as u32 as u64) < seuil { m = u64::from(self.mot()) * l; } }
            return m >> 32;
        }
        let l = u128::from(n) + 1;
        let mut m = u128::from(self.long()) * l;
        if u128::from(m as u64) < l { let seuil = u128::from(u64::MAX - n) % l; while u128::from(m as u64) < seuil { m = u128::from(self.long()) * l; } }
        (m >> 64) as u64
    }
    /// Loi normale centrée réduite de numpy.
    fn normale(&mut self) -> f64 {
        if let Source::Twister(_, garde) = self {
            if let Some(x) = garde.take() { return x; }
            loop {
                let (x, y) = (2.0 * self.part() - 1.0, 2.0 * self.part() - 1.0);
                let r = x * x + y * y;
                if r >= 1.0 || r == 0.0 { continue; }
                let f = (-2.0 * r.ln() / r).sqrt();
                if let Source::Twister(_, g) = self { *g = Some(f * x); }
                return f * y;
            }
        }
        TABLES.with(|t| loop {
            let r = self.long();
            let (i, r) = ((r & 0xff) as usize, r >> 8);
            let rabs = (r >> 1) & 0x000f_ffff_ffff_ffff;
            let x = rabs as f64 * t.wn[i] * if r & 1 == 1 { -1.0 } else { 1.0 };
            if rabs < t.kn[i] { return x; }
            if i == 0 { loop { let (a, b) = (-(-self.part()).ln_1p() / BOUT_N, -(-self.part()).ln_1p()); if b + b > a * a { return if (rabs >> 8) & 1 == 1 { -(BOUT_N + a) } else { BOUT_N + a }; } } }
            if (t.fnn[i - 1] - t.fnn[i]) * self.part() + t.fnn[i] < (-0.5 * x * x).exp() { return x; }
        })
    }
    fn exponentielle(&mut self) -> f64 {
        if !self.est_pcg() { return -(-self.part()).ln_1p(); }
        TABLES.with(|t| loop {
            let r = self.long() >> 3;
            let (i, r) = ((r & 0xff) as usize, r >> 8);
            let x = r as f64 * t.we[i];
            if r < t.ke[i] { return x; }
            if i == 0 { return BOUT_E - (-self.part()).ln_1p(); }
            if (t.fe[i - 1] - t.fe[i]) * self.part() + t.fe[i] < (-x).exp() { return x; }
        })
    }
    fn poisson(&mut self, l: f64) -> f64 {
        if l == 0.0 { return 0.0; }
        if l < 10.0 { let borne = (-l).exp(); let (mut k, mut p) = (0.0, 1.0); loop { p *= self.part(); if p > borne { k += 1.0; } else { return k; } } }
        let (racine, log) = (l.sqrt(), l.ln());
        let b = 0.931 + 2.53 * racine;
        let a = -0.059 + 0.02483 * b;
        let (inverse, v0) = (1.1239 + 1.1328 / (b - 3.4), 0.9277 - 3.6224 / (b - 2.0));
        loop {
            let (u, v) = (self.part() - 0.5, self.part());
            let us = 0.5 - u.abs();
            let k = ((2.0 * a / us + b) * u + l + 0.43).floor();
            if us >= 0.07 && v <= v0 { return k; }
            if k < 0.0 || (us < 0.013 && v > us) { continue; }
            if v.ln() + inverse.ln() - (a / (us * us) + b).ln() <= -l + k * log - log_gamma(k + 1.0) { return k; }
        }
    }
    fn binomiale(&mut self, n: u64, p: f64) -> f64 {
        if n == 0 || p <= 0.0 { return 0.0; }
        if p > 0.5 { return n as f64 - self.binomiale(n, 1.0 - p); }
        let (nf, q) = (n as f64, 1.0 - p);
        // De grands nombres se comptent un à un : la loi est la même, le tirage diffère de celui de numpy.
        if nf * p > 30.0 { return (0..n).filter(|_| self.part() < p).count() as f64; }
        let (depart, borne) = ((nf * if self.est_pcg() { (-p).ln_1p() } else { q.ln() }).exp(), nf.min(nf * p + 10.0 * (nf * p * q + 1.0).sqrt()));
        let (mut k, mut px, mut u) = (0.0, depart, self.part());
        while u > px { k += 1.0; if k > borne { (k, px, u) = (0.0, depart, self.part()); } else { u -= px; px = (nf - k + 1.0) * p * px / (k * q); } }
        k
    }
    /// Range `n` places dans un ordre tiré au hasard ; seules les `dernieres` changent de place.
    fn bat(&mut self, n: usize, premier: usize, python: bool, mut echange: impl FnMut(usize, usize)) { for i in (premier.max(1)..n).rev() { let j = if python { self.sous(i as u64 + 1) } else { self.jusque(i as u64) } as usize; echange(i, j); } }
}
const BOUT_N: f64 = 3.654_152_885_361_008_8;
const BOUT_E: f64 = 7.697_117_470_131_05;
/// Les 256 marches de la méthode des ziggourats, pour les lois normale et exponentielle.
struct Tables { kn: [u64; 256], wn: [f64; 256], fnn: [f64; 256], ke: [u64; 256], we: [f64; 256], fe: [f64; 256] }
thread_local! { static TABLES: Box<Tables> = Box::new(tables()); }
fn tables() -> Tables {
    let marches = |bout: f64, aire: f64, grain: f64, f: fn(f64) -> f64, inverse: fn(f64) -> f64| {
        let (mut k, mut w, mut g) = ([0u64; 256], [0.0; 256], [0.0; 256]);
        let mut x1 = bout;
        (w[255], g[255]) = (x1 / grain, f(x1));
        (k[0], w[0], g[0]) = ((x1 * g[255] / aire * grain) as u64, aire / g[255] / grain, 1.0);
        for i in (1..255).rev() { let x = inverse(aire / x1 + g[i + 1]); k[i + 1] = (x / x1 * grain) as u64; w[i] = x / grain; g[i] = f(x); x1 = x; }
        k[1] = 0;
        (k, w, g)
    };
    let (kn, wn, fnn) = marches(BOUT_N, 0.004_928_673_233_974_655, 4_503_599_627_370_496.0, |x| (-0.5 * x * x).exp(), |y| (-2.0 * y.ln()).sqrt());
    let (ke, we, fe) = marches(BOUT_E, 0.003_949_659_822_581_557, 9_007_199_254_740_992.0, |x| (-x).exp(), |y| -y.ln());
    Tables { kn, wn, fnn, ke, we, fe }
}
fn log_gamma(x: f64) -> f64 {
    const A: [f64; 10] = [8.333333333333333e-02, -2.777777777777778e-03, 7.936507936507937e-04, -5.952380952380952e-04, 8.417508417508418e-04, -1.917526917526918e-03, 6.410256410256410e-03, -2.955065359477124e-02, 1.796443723688307e-01, -1.39243221690590e+00];
    if x == 1.0 || x == 2.0 { return 0.0; }
    let n = if x < 7.0 { (7.0 - x) as i64 } else { 0 };
    let x0 = x + n as f64;
    let x2 = 1.0 / (x0 * x0);
    let g = A.iter().rev().fold(0.0, |s, a| s * x2 + a);
    let mut g = g / x0 + 0.5 * std::f64::consts::TAU.ln() + (x0 - 0.5) * x0.ln() - x0;
    let mut y = x0;
    for _ in 0..n { g -= (y - 1.0).ln(); y -= 1.0; }
    g
}

/* ---------- les fonctions ---------- */
/// Rang des deux sources communes ; les suivantes viennent de `default_rng`.
const PYTHON: usize = 0;
const NUMPY: usize = 1;
pub fn sources() -> Rc<Vec<Source>> { Rc::new(vec![Source::python(0), Source::ancien(0)]) }

/// Une fonction par nom, liée à sa source.
macro_rules! tirages { ($k:expr; $($n:literal)*) => { natives![$($n => |m, a| m.tirage($k, $n, a)),*] } }
pub static DE_PYTHON: &[Native] = tirages![PYTHON; "seed" "random" "uniform" "gauss" "normalvariate" "expovariate" "triangular" "randint" "randrange" "choice" "choices" "sample" "shuffle" "getrandbits" "betavariate" "Random"];
pub static DE_NUMPY: &[Native] = tirages![NUMPY; "seed" "random" "random_sample" "ranf" "sample" "rand" "randn" "standard_normal" "normal" "uniform" "randint" "random_integers" "integers" "choice" "permutation" "permuted" "shuffle" "exponential" "standard_exponential" "poisson" "binomial" "triangular" "lognormal" "rayleigh" "multivariate_normal" "default_rng" "RandomState"];
static APPEL: &[Native] = natives!["generateur" => |m, a| { let (Valeur::Ent(k), Valeur::Texte(n)) = (du(m, a, "source")?, du(m, a, "nom")?) else { return m.faute("Un générateur est attendu.") }; m.tirage(k as usize, &n, a) }];
const CLE: &str = "__rng__";
/// « rng.normal » : `None` si `o` n'est pas un générateur.
pub fn du_generateur(o: &Valeur, n: &str) -> Option<Valeur> {
    let Valeur::Dict(d) = o else { return None };
    let k = d.borrow().lit(&texte(CLE)).cloned()?;
    DE_NUMPY.iter().any(|f| f.nom == n).then(|| Valeur::Liee(Rc::new((Valeur::Native(&APPEL[0]), vec![k, texte(n)], Vec::new()))))
}
/// Mots de 32 bits d'une graine.
fn mots(m: &mut Machine, v: &Valeur) -> Res<Vec<u32>> {
    let un = |n: u64| { let l = [n as u32, (n >> 32) as u32]; if l[1] == 0 { vec![l[0]] } else { l.to_vec() } };
    if let Some(n) = v.entier() { return if n < 0 { m.faute("Une graine n'est pas négative.") } else { Ok(un(n as u64)) }; }
    if let Valeur::Texte(_) | Valeur::Reel(_) = v { return Ok(un(v.empreinte())); }
    let mut r = Vec::new();
    for x in m.elements(v)? { r.extend(mots(m, &x)?); }
    Ok(r)
}

impl Machine {
    /// Un nombre de [0 ; 1[ pour le moteur lui-même : la source de Python.
    pub fn hasard(&mut self) -> f64 { self.source(PYTHON).part() }
    fn source(&mut self, k: usize) -> &mut Source { let l = Rc::make_mut(&mut self.monde.sources); let k = k.min(l.len() - 1); &mut l[k] }
    fn tire(&mut self, k: usize, a: &mut Args, genre: Type, mut f: impl FnMut(&mut Source) -> f64) -> Res<Valeur> {
        match a.prend("size") {
            Some(v) if !matches!(v, Valeur::Rien) => { let g = forme(self, &v)?; self.pas(g.nb() as u64 / 2)?; let s = self.source(k); let l = (0..g.nb()).map(|_| f(s)).collect(); Ok(Valeur::Tableau(Tableau::new(g, genre, l))) }
            _ => { let x = f(self.source(k)); Ok(if genre == Type::Ent { Valeur::Ent(x as i64) } else { Valeur::Reel(x) }) }
        }
    }
    /// Deux paramètres qui peuvent être des tableaux : `f` s'applique à un tirage de leur forme commune.
    fn etale(&mut self, k: usize, a: &mut Args, noms: [&str; 2], defaut: [f64; 2], tire: impl FnMut(&mut Source) -> f64, f: impl Fn(&mut Machine, Valeur, Valeur, Valeur) -> Res<Valeur>) -> Res<Valeur> {
        let p = noms.iter().zip(defaut).map(|(n, d)| a.prend(n).unwrap_or(Valeur::Reel(d))).collect::<Vec<_>>();
        let p = p.into_iter().map(|v| if v.nombre().is_some() { Ok(v) } else { grille(self, &v).map(Valeur::Tableau) }).collect::<Res<Vec<_>>>()?;
        if p.iter().any(|v| v.nombre().is_none()) && a.p.is_empty() && !a.n.iter().any(|x| &*x.0 == "size") {
            let mut g = Forme::default();
            for v in &p { let t = grille(self, v)?; g = tableau::commune(&g, &t.forme).ok_or(()).or_else(|()| self.faute("Ces paramètres n'ont pas des formes compatibles."))?; }
            a.n.push(("size".into(), tuple(g.liste().iter().map(|x| Valeur::Ent(*x as i64)).collect())));
        }
        let u = self.tire(k, a, Type::Reel, tire)?;
        f(self, p[0].clone(), p[1].clone(), u)
    }
    pub fn tirage(&mut self, k: usize, n: &str, a: &mut Args) -> Res<Valeur> {
        let calc = |m: &mut Machine, op: &'static str, x: &Valeur, y: &Valeur| calcule(op, x, y).or_else(|e| m.faute(e));
        let reel = |x: f64| Ok(Valeur::Reel(x));
        if k == PYTHON {
            return match n {
                "seed" | "Random" => {
                    let v = a.prend("a").filter(|v| !matches!(v, Valeur::Rien)).unwrap_or(Valeur::Ent(0));
                    a.nomme("version");
                    let v = match v.entier() { Some(n) => Valeur::Ent(n.saturating_abs()), None => v };
                    *self.source(PYTHON) = Source::Twister(Twister::par_mots(&mots(self, &v)?), None);
                    Ok(if n == "seed" { Valeur::Rien } else { Valeur::Module("random") })
                }
                "random" => reel(self.hasard()),
                "getrandbits" => { let v = du(self, a, "k")?; let n = self.entier(&v)?; if !(0..=62).contains(&n) { return self.faute("getrandbits rend ici 62 bits au plus."); } let s = self.source(PYTHON); let x = if n == 0 { 0 } else if n <= 32 { u64::from(s.mot() >> (32 - n)) } else { let bas = u64::from(s.mot()); bas | u64::from(s.mot() >> (64 - n)) << 32 }; Ok(Valeur::Ent(x as i64)) }
                "uniform" => { let (x, y) = (self.place_nombre(a, "a", 0.0)?, self.place_nombre(a, "b", 1.0)?); reel(x + (y - x) * self.hasard()) }
                "gauss" => {
                    let (x, y) = (self.place_nombre(a, "mu", 0.0)?, self.place_nombre(a, "sigma", 1.0)?);
                    let Source::Twister(_, g) = self.source(PYTHON) else { return reel(x) };
                    if let Some(z) = g.take() { return reel(x + z * y); }
                    let (t, r) = (self.hasard() * std::f64::consts::TAU, (-2.0 * (1.0 - self.hasard()).ln()).sqrt());
                    if let Source::Twister(_, g) = self.source(PYTHON) { *g = Some(t.sin() * r); }
                    reel(x + t.cos() * r * y)
                }
                "normalvariate" => { let (x, y) = (self.place_nombre(a, "mu", 0.0)?, self.place_nombre(a, "sigma", 1.0)?); let c = 4.0 * (-0.5f64).exp() / 2f64.sqrt(); loop { let (u, v) = (self.hasard(), 1.0 - self.hasard()); let z = c * (u - 0.5) / v; if z * z / 4.0 <= -v.ln() { return reel(x + z * y); } } }
                "expovariate" => { let l = self.place_nombre(a, "lambd", 1.0)?; reel(-(1.0 - self.hasard()).ln() / l) }
                "triangular" => {
                    let (mut x, mut y) = (self.place_nombre(a, "low", 0.0)?, self.place_nombre(a, "high", 1.0)?);
                    let c = a.prend("mode").filter(|v| !matches!(v, Valeur::Rien));
                    let mut u = self.hasard();
                    let mut c = match c { Some(c) => (self.nombre(&c)? - x) / (y - x), None => 0.5 };
                    if u > c { u = 1.0 - u; c = 1.0 - c; (x, y) = (y, x); }
                    reel(x + (y - x) * (u * c).sqrt())
                }
                "randint" | "randrange" => {
                    let l = std::mem::take(&mut a.p).into_iter().chain(["a", "b"].iter().filter_map(|n| a.nomme(n))).map(|v| self.entier(&v)).collect::<Res<Vec<_>>>()?;
                    let (x, y, d) = match (n, &l[..]) { ("randint", [x, y]) => (*x, y + 1, 1), ("randrange", [y]) => (0, *y, 1), ("randrange", [x, y]) => (*x, *y, 1), ("randrange", [x, y, d]) if *d != 0 => (*x, *y, *d), _ => return self.faute(if n == "randint" { "randint attend deux entiers." } else { "randrange attend un à trois entiers." }) };
                    let n = if d > 0 { (y - x + d - 1).max(0) / d } else { (x - y - d - 1).max(0) / -d };
                    if n == 0 { return self.faute("Aucun entier entre ces bornes."); }
                    Ok(Valeur::Ent(x + d * self.source(PYTHON).sous(n as u64) as i64))
                }
                "choice" => { let v = du(self, a, "seq")?; let mut l = self.elements(&v)?; if l.is_empty() { return self.faute("Cette liste est vide."); } let i = self.source(PYTHON).sous(l.len() as u64) as usize; Ok(l.swap_remove(i)) }
                "choices" => {
                    let v = du(self, a, "population")?;
                    let l = self.elements(&v)?;
                    if l.is_empty() { return self.faute("Cette liste est vide."); }
                    let cumul = match a.nomme("cum_weights") { Some(c) => Some(nombres(self, &c)?), None => match a.prend("weights").filter(|v| !matches!(v, Valeur::Rien)) { Some(p) => { let mut s = 0.0; Some(nombres(self, &p)?.into_iter().map(|x| { s += x; s }).collect()) } None => None } };
                    if cumul.as_ref().is_some_and(|c: &Vec<f64>| c.len() != l.len() || c.last().is_none_or(|x| *x <= 0.0)) { return self.faute("Autant de poids positifs que de valeurs sont attendus."); }
                    let n = match a.prend("k") { Some(v) => self.compte(&v, 1_000_000)?, None => 1 };
                    self.pas(n as u64)?;
                    let s = self.source(PYTHON);
                    Ok(liste((0..n).map(|_| { let u = s.part(); l[match &cumul { Some(c) => c.partition_point(|x| *x <= u * c[c.len() - 1]).min(l.len() - 1), None => (u * l.len() as f64) as usize }].clone() }).collect()))
                }
                "sample" => {
                    let (v, k) = (du(self, a, "population")?, du(self, a, "k")?);
                    let mut l = self.elements(&v)?;
                    let (n, k) = (l.len(), self.compte(&k, 1_000_000)?);
                    if k > n { return self.faute(format!("On ne tire pas {k} valeurs sans remise parmi {n}.")); }
                    let borne = 21 + if k > 5 { 4usize.saturating_pow((3.0 * k as f64).log(4.0).ceil() as u32) } else { 0 };
                    let s = self.source(PYTHON);
                    let mut r = Vec::with_capacity(k);
                    if n <= borne { for i in 0..k { let j = s.sous((n - i) as u64) as usize; r.push(l[j].clone()); l[j] = l[n - i - 1].clone(); } } else { let mut vus = std::collections::HashSet::new(); for _ in 0..k { let mut j = s.sous(n as u64) as usize; while !vus.insert(j) { j = s.sous(n as u64) as usize; } r.push(l[j].clone()); } }
                    Ok(liste(r))
                }
                "shuffle" => { let v = du(self, a, "x")?; self.bat(k, &v) }
                _ => self.faute(format!("« random.{n} » n'est pas pris en charge.")),
            };
        }
        match n {
            "seed" => { let v = a.prend("seed").filter(|v| !matches!(v, Valeur::Rien)).unwrap_or(Valeur::Ent(0)); let l = mots(self, &v)?; *self.source(k) = if v.entier().is_some() { Source::ancien(l[0]) } else { Source::Twister(Twister::par_mots(&l), None) }; Ok(Valeur::Rien) }
            "default_rng" | "RandomState" => {
                let v = a.prend("seed").filter(|v| !matches!(v, Valeur::Rien)).unwrap_or(Valeur::Ent(0));
                if du_generateur(&v, "normal").is_some() { return Ok(v); }
                let l = mots(self, &v)?;
                let s = if n == "default_rng" { Source::Pcg(Pcg::new(&l)) } else { Source::ancien(l.first().copied().unwrap_or(0)) };
                let t = Rc::make_mut(&mut self.monde.sources);
                // Au-delà de mille générateurs, le dernier sert encore : une scène n'en a guère plus d'un.
                if t.len() < 1000 { t.push(s); } else if let Some(x) = t.last_mut() { *x = s; }
                Ok(dico(vec![(texte(CLE), Valeur::Ent(t.len() as i64 - 1))]))
            }
            "random" | "random_sample" | "ranf" | "sample" => { a.nomme("dtype"); self.tire(k, a, Type::Reel, Source::part) }
            "rand" | "randn" => { if !a.p.is_empty() { let l = std::mem::take(&mut a.p); for v in &l { self.entier(v)?; } a.n.push(("size".into(), tuple(l))); } self.tire(k, a, Type::Reel, if n == "rand" { Source::part } else { Source::normale }) }
            "standard_normal" => { a.nomme("dtype"); self.tire(k, a, Type::Reel, Source::normale) }
            "standard_exponential" => self.tire(k, a, Type::Reel, Source::exponentielle),
            "normal" => self.etale(k, a, ["loc", "scale"], [0.0, 1.0], Source::normale, |m, x, y, u| { let v = calc(m, "*", &y, &u)?; calc(m, "+", &x, &v) }),
            "lognormal" => { let v = self.etale(k, a, ["mean", "sigma"], [0.0, 1.0], Source::normale, |m, x, y, u| { let v = calc(m, "*", &y, &u)?; calc(m, "+", &x, &v) })?; Ok(match &v { Valeur::Tableau(t) => Valeur::Tableau(Tableau::new(t.forme, Type::Reel, t.nombres().iter().map(|x| x.exp()).collect())), v => Valeur::Reel(v.nombre().unwrap_or(0.0).exp()) }) }
            "uniform" => self.etale(k, a, ["low", "high"], [0.0, 1.0], Source::part, |m, x, y, u| { let e = calc(m, "-", &y, &x)?; let v = calc(m, "*", &e, &u)?; calc(m, "+", &x, &v) }),
            "exponential" => { let l = a.prend("scale").unwrap_or(Valeur::Reel(1.0)); let u = self.tire(k, a, Type::Reel, Source::exponentielle)?; calc(self, "*", &l, &u) }
            "rayleigh" => { let l = self.place_nombre(a, "scale", 1.0)?; self.tire(k, a, Type::Reel, move |s| l * (2.0 * s.exponentielle()).sqrt()) }
            "triangular" => { let (x, c, y) = (self.place_nombre(a, "left", 0.0)?, self.place_nombre(a, "mode", 0.5)?, self.place_nombre(a, "right", 1.0)?); self.tire(k, a, Type::Reel, move |s| { let (base, g) = (y - x, c - x); let u = s.part(); if u <= g / base { x + (u * g * base).sqrt() } else { y - ((1.0 - u) * (y - c) * base).sqrt() } }) }
            "poisson" => {
                let l = a.prend("lam").unwrap_or(Valeur::Reel(1.0));
                if l.nombre().is_none() { let t = grille(self, &l)?; self.pas(t.forme.nb() as u64)?; let s = self.source(k); return Ok(Valeur::Tableau(Tableau::new(t.forme, Type::Ent, t.nombres().into_iter().map(|l| s.poisson(l.max(0.0))).collect()))); }
                let l = self.nombre(&l)?;
                if !(0.0..1e9).contains(&l) { return self.faute("Une moyenne positive est attendue."); }
                self.tire(k, a, Type::Ent, move |s| s.poisson(l))
            }
            "binomial" => { let (n, p) = (du(self, a, "n")?, du(self, a, "p")?); let (n, p) = (self.compte(&n, 1_000_000)?, self.nombre(&p)?); if !(0.0..=1.0).contains(&p) { return self.faute("Une probabilité est entre 0 et 1."); } self.pas(n as u64)?; self.tire(k, a, Type::Ent, move |s| s.binomiale(n as u64, p)) }
            "randint" | "integers" | "random_integers" => {
                let x = du(self, a, "low")?;
                let y = a.prend("high").filter(|v| !matches!(v, Valeur::Rien));
                let (x, y) = match y { Some(y) => (self.entier(&x)?, self.entier(&y)?), None => (0, self.entier(&x)?) };
                a.nomme("dtype");
                let y = if n == "random_integers" || a.nomme("endpoint").is_some_and(|v| v.vrai()) { y } else { y - 1 };
                if y < x { return self.faute("Aucun entier entre ces bornes."); }
                self.tire(k, a, Type::Ent, move |s| (x + s.jusque((y - x) as u64) as i64) as f64)
            }
            "permutation" | "permuted" => {
                let v = du(self, a, "x")?;
                a.nomme("axis");
                let n = match v.entier() { Some(n) => self.compte(&Valeur::Ent(n), 1_000_000)?, None => self.elements(&v)?.len() };
                let mut o: Vec<usize> = (0..n).collect();
                self.pas(n as u64 / 2)?;
                self.source(k).bat(n, 1, false, |i, j| o.swap(i, j));
                let rangs = Valeur::Tableau(Tableau::new(Forme::suite(n), Type::Ent, o.iter().map(|x| *x as f64).collect()));
                if v.entier().is_some() { return Ok(rangs); }
                let t = Valeur::Tableau(grille(self, &v)?);
                self.indice(&t, &rangs)
            }
            "shuffle" => { let v = du(self, a, "x")?; self.bat(k, &v) }
            "choice" => {
                let v = du(self, a, "a")?;
                let l = if let Some(n) = v.entier() { let n = self.compte(&Valeur::Ent(n), 1_000_000)?; Valeur::Tableau(Tableau::new(Forme::suite(n), Type::Ent, (0..n).map(|x| x as f64).collect())) } else { v };
                let n = match &l { Valeur::Tableau(t) => t.len(), v => self.elements(v)?.len() };
                if n == 0 { return self.faute("Cette liste est vide."); }
                let taille = a.prend("size").filter(|v| !matches!(v, Valeur::Rien));
                let remise = a.prend("replace").is_none_or(|v| v.vrai());
                let poids = match a.prend("p").filter(|v| !matches!(v, Valeur::Rien)) { Some(p) => { let p = nombres(self, &p)?; if p.len() != n || p.iter().any(|x| *x < 0.0) || p.iter().sum::<f64>() <= 0.0 { return self.faute("Autant de poids positifs que de valeurs sont attendus."); } Some(p) } None => None };
                let bat = a.nomme("shuffle").is_none_or(|v| v.vrai());
                let g = match &taille { Some(t) => forme(self, t)?, None => Forme::default() };
                self.pas(g.nb() as u64)?;
                let cumule = |p: &[f64]| { let mut s = 0.0; let mut c: Vec<f64> = p.iter().map(|x| { s += x; s }).collect(); for x in &mut c { *x /= s; } c };
                let rang = |c: &[f64], u: f64| c.partition_point(|x| *x <= u).min(c.len() - 1);
                let s = self.source(k);
                let o: Vec<usize> = if remise || taille.is_none() {
                    match &poids { Some(p) => { let c = cumule(p); (0..g.nb()).map(|_| rang(&c, s.part())).collect() } None => (0..g.nb()).map(|_| s.jusque(n as u64 - 1) as usize).collect() }
                } else if g.nb() > poids.as_ref().map_or(n, |p| p.iter().filter(|x| **x > 0.0).count()) { return self.faute(format!("On ne tire pas {} valeurs sans remise parmi {n}.", g.nb())); }
                else if let Some(mut p) = poids {
                    let mut r: Vec<usize> = Vec::new();
                    while r.len() < g.nb() {
                        let u: Vec<f64> = (0..g.nb() - r.len()).map(|_| s.part()).collect();
                        for i in &r { p[*i] = 0.0; }
                        let c = cumule(&p);
                        for i in u.into_iter().map(|u| rang(&c, u)) { if !r.contains(&i) { r.push(i); } }
                    }
                    r
                } else if !s.est_pcg() { let mut o: Vec<usize> = (0..n).collect(); s.bat(n, 1, false, |i, j| o.swap(i, j)); o.truncate(g.nb()); o }
                else if n > 10_000 && g.nb() > n / if bat { 50 } else { 20 } { let mut o: Vec<usize> = (0..n).collect(); s.bat(n, (n - g.nb()).max(1), false, |i, j| o.swap(i, j)); o.split_off(n - g.nb()) }
                else {
                    // Floyd : un tirage par valeur, sans jamais reprendre la même.
                    let (mut vus, mut r) = (std::collections::HashSet::new(), Vec::with_capacity(g.nb()));
                    for j in n - g.nb()..n { let x = s.jusque(j as u64) as usize; let x = if vus.insert(x) { x } else { vus.insert(j); j }; r.push(x); }
                    if bat { s.bat(r.len(), 1, false, |i, j| r.swap(i, j)); }
                    r
                };
                if taille.is_none() { return self.indice(&l, &Valeur::Ent(o[0] as i64)); }
                let rangs = Tableau::new(g, Type::Ent, o.iter().map(|x| *x as f64).collect());
                // Une liste d'objets reste une liste ; des nombres font un tableau.
                match tableau::tableau(&l) { Some(t) => self.indice(&Valeur::Tableau(t), &Valeur::Tableau(rangs)), None => { let l = self.elements(&l)?; Ok(liste(o.iter().map(|i| l[*i].clone()).collect())) } }
            }
            "multivariate_normal" => {
                let (moyenne, cov) = (du(self, a, "mean")?, du(self, a, "cov")?);
                let (mu, c) = (nombres(self, &moyenne)?, grille(self, &cov)?);
                let n = mu.len();
                if c.forme.liste() != [n, n] { return self.faute("La matrice de covariance est carrée, de la taille de la moyenne."); }
                // Cholesky : la loi est la même que chez numpy, qui passe par les valeurs singulières.
                let c = c.nombres();
                let mut l = vec![0.0; n * n];
                for i in 0..n { for j in 0..=i { let s: f64 = c[i * n + j] - (0..j).map(|k| l[i * n + k] * l[j * n + k]).sum::<f64>(); l[i * n + j] = if i == j { s.max(0.0).sqrt() } else if l[j * n + j] > 0.0 { s / l[j * n + j] } else { 0.0 }; } }
                let g = match a.prend("size").filter(|v| !matches!(v, Valeur::Rien)) { Some(v) => forme(self, &v)?, None => Forme::default() };
                self.pas((g.nb() * n) as u64)?;
                let s = self.source(k);
                let mut r = Vec::with_capacity(g.nb() * n);
                for _ in 0..g.nb() { let z: Vec<f64> = (0..n).map(|_| s.normale()).collect(); for i in 0..n { r.push(mu[i] + (0..=i).map(|j| l[i * n + j] * z[j]).sum::<f64>()); } }
                let f = Forme::new(&[g.liste(), vec![n]].concat()).or_else(|e| self.faute(e))?;
                Ok(Valeur::Tableau(Tableau::new(f, Type::Reel, r)))
            }
            _ => self.faute(format!("« np.random.{n} » n'est pas pris en charge.")),
        }
    }
    /// Mélange une liste ou les lignes d'un tableau, sur place.
    fn bat(&mut self, k: usize, v: &Valeur) -> Res<Valeur> {
        match v {
            Valeur::Liste(d) => { let mut l = d.borrow().clone(); self.pas(l.len() as u64)?; self.source(k).bat(l.len(), 1, k == PYTHON, |i, j| l.swap(i, j)); *d.borrow_mut() = l; }
            Valeur::Tableau(t) => { let n = t.len(); let mut o: Vec<usize> = (0..n).collect(); self.pas(n as u64)?; self.source(k).bat(n, 1, k == PYTHON, |i, j| o.swap(i, j)); let r = self.indice(v, &Valeur::Tableau(Tableau::new(Forme::suite(n), Type::Ent, o.iter().map(|x| *x as f64).collect())))?; tableau::note(t); t.pose(None, &r).or_else(|e| self.faute(e))?; }
            v => return self.faute(format!("Une liste ou un tableau est attendu, pas {}.", v.genre())),
        }
        Ok(Valeur::Rien)
    }
}
