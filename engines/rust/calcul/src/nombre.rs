//! Entiers sans limite de taille et fractions exactes. Aucun arrondi ici.
use std::cmp::Ordering;
use std::fmt;

/// Entier signé : chiffres en base 2³², le plus faible d'abord. Zéro n'a aucun chiffre.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Ent { neg: bool, m: Vec<u32> }

fn net(mut m: Vec<u32>) -> Vec<u32> { while m.last() == Some(&0) { m.pop(); } m }
fn compare(a: &[u32], b: &[u32]) -> Ordering { a.len().cmp(&b.len()).then_with(|| a.iter().rev().cmp(b.iter().rev())) }
fn ajoute(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (a, b) = if a.len() >= b.len() { (a, b) } else { (b, a) };
    let (mut r, mut c) = (Vec::with_capacity(a.len() + 1), 0u64);
    for (i, x) in a.iter().enumerate() { let s = u64::from(*x) + u64::from(b.get(i).copied().unwrap_or(0)) + c; r.push(s as u32); c = s >> 32; }
    if c > 0 { r.push(c as u32); }
    r
}
/// a − b, avec a ≥ b.
fn retire(a: &[u32], b: &[u32]) -> Vec<u32> {
    let (mut r, mut c) = (Vec::with_capacity(a.len()), 0i64);
    for (i, x) in a.iter().enumerate() { let mut s = i64::from(*x) - i64::from(b.get(i).copied().unwrap_or(0)) - c; c = i64::from(s < 0); if s < 0 { s += 1 << 32; } r.push(s as u32); }
    net(r)
}
fn multiplie(a: &[u32], b: &[u32]) -> Vec<u32> {
    if a.is_empty() || b.is_empty() { return vec![]; }
    let mut r = vec![0u32; a.len() + b.len()];
    for (i, x) in a.iter().enumerate() {
        let mut c = 0u64;
        for (j, y) in b.iter().enumerate() { let s = u64::from(*x) * u64::from(*y) + u64::from(r[i + j]) + c; r[i + j] = s as u32; c = s >> 32; }
        r[i + b.len()] = c as u32;
    }
    net(r)
}
fn divise_petit(a: &[u32], d: u32) -> (Vec<u32>, u32) {
    let (mut q, mut r) = (vec![0u32; a.len()], 0u64);
    for i in (0..a.len()).rev() { let s = (r << 32) | u64::from(a[i]); q[i] = (s / u64::from(d)) as u32; r = s % u64::from(d); }
    (net(q), r as u32)
}
/// Division longue (algorithme D de Knuth).
fn divise(a: &[u32], b: &[u32]) -> (Vec<u32>, Vec<u32>) {
    if compare(a, b) == Ordering::Less { return (vec![], a.to_vec()); }
    if b.len() == 1 { let (q, r) = divise_petit(a, b[0]); return (q, net(vec![r])); }
    let d = b[b.len() - 1].leading_zeros();
    let decale = |v: &[u32]| -> Vec<u32> { let mut r = vec![0u32; v.len() + 1]; for (i, x) in v.iter().enumerate() { let s = u64::from(*x) << d; r[i] |= s as u32; r[i + 1] = (s >> 32) as u32; } r };
    let (mut u, v) = (decale(a), net(decale(b)));
    let n = v.len();
    if u.len() == a.len() { u.push(0); }
    let mut q = vec![0u32; u.len() - n];
    for j in (0..u.len() - n).rev() {
        let t = (u64::from(u[j + n]) << 32) | u64::from(u[j + n - 1]);
        let (mut e, mut r) = (t / u64::from(v[n - 1]), t % u64::from(v[n - 1]));
        while e >= 1 << 32 || e * u64::from(v[n - 2]) > ((r << 32) | u64::from(u[j + n - 2])) { e -= 1; r += u64::from(v[n - 1]); if r >= 1 << 32 { break; } }
        let (mut c, mut k) = (0i64, 0u64);
        for i in 0..n { let p = e * u64::from(v[i]) + k; k = p >> 32; let s = i64::from(u[i + j]) - c - i64::from(p as u32); u[i + j] = s as u32; c = i64::from(s < 0); }
        let s = i64::from(u[j + n]) - c - k as i64;
        u[j + n] = s as u32;
        if s < 0 { e -= 1; let mut c = 0u64; for i in 0..n { let s = u64::from(u[i + j]) + u64::from(v[i]) + c; u[i + j] = s as u32; c = s >> 32; } u[j + n] = u[j + n].wrapping_add(c as u32); }
        q[j] = e as u32;
    }
    let mut r = vec![0u32; n];
    for i in 0..n { r[i] = ((((u64::from(u[i + 1])) << 32) | u64::from(u[i])) >> d) as u32; }
    (net(q), net(r))
}

impl Ent {
    pub fn zero() -> Ent { Ent::default() }
    fn de(neg: bool, m: Vec<u32>) -> Ent { Ent { neg: neg && !m.is_empty(), m } }
    pub fn est_zero(&self) -> bool { self.m.is_empty() }
    pub fn est_un(&self) -> bool { !self.neg && self.m == [1] }
    pub fn negatif(&self) -> bool { self.neg }
    pub fn pair(&self) -> bool { self.m.first().is_none_or(|x| x & 1 == 0) }
    pub fn oppose(&self) -> Ent { Ent::de(!self.neg, self.m.clone()) }
    pub fn abs(&self) -> Ent { Ent::de(false, self.m.clone()) }
    /// Nombre de chiffres binaires.
    pub fn bits(&self) -> usize { self.m.last().map_or(0, |x| self.m.len() * 32 - x.leading_zeros() as usize) }
    pub fn plus(&self, b: &Ent) -> Ent {
        if self.neg == b.neg { return Ent::de(self.neg, ajoute(&self.m, &b.m)); }
        match compare(&self.m, &b.m) { Ordering::Less => Ent::de(b.neg, retire(&b.m, &self.m)), _ => Ent::de(self.neg, retire(&self.m, &b.m)) }
    }
    pub fn moins(&self, b: &Ent) -> Ent { self.plus(&b.oppose()) }
    pub fn fois(&self, b: &Ent) -> Ent { Ent::de(self.neg != b.neg, multiplie(&self.m, &b.m)) }
    /// Quotient et reste, du signe du dividende. Le diviseur n'est pas nul.
    pub fn divise(&self, b: &Ent) -> (Ent, Ent) { let (q, r) = divise(&self.m, &b.m); (Ent::de(self.neg != b.neg, q), Ent::de(self.neg, r)) }
    pub fn pgcd(&self, b: &Ent) -> Ent { let (mut a, mut b) = (self.abs(), b.abs()); while !b.est_zero() { let r = a.divise(&b).1; a = b; b = r; } a }
    pub fn puissance(&self, mut n: u32) -> Ent { let (mut r, mut b) = (Ent::from(1), self.clone()); while n > 0 { if n & 1 == 1 { r = r.fois(&b); } n >>= 1; if n > 0 { b = b.fois(&b); } } r }
    pub fn en_i64(&self) -> Option<i64> {
        if self.m.len() > 2 { return None; }
        let v = self.m.iter().rev().fold(0u64, |s, x| (s << 32) | u64::from(*x));
        if v > i64::MAX as u64 { None } else if self.neg { Some(-(v as i64)) } else { Some(v as i64) }
    }
    /// Racine n-ième entière par défaut d'un entier positif.
    pub fn racine(&self, n: u32) -> Ent {
        if self.est_zero() || n == 1 { return self.clone(); }
        let (mut a, mut b) = (Ent::from(0), Ent::from(1).fois(&Ent::from(2).puissance(self.bits() as u32 / n + 1)));
        while b.moins(&a) > Ent::from(1) { let m = a.plus(&b).divise(&Ent::from(2)).0; if m.puissance(n) <= *self { a = m; } else { b = m; } }
        a
    }
    /// Mantisse et exposant de 2 : même un très grand entier a une valeur approchée.
    fn flottant(&self) -> (f64, i32) {
        let n = self.m.len(); let s = if self.neg { -1.0 } else { 1.0 };
        let v = self.m.iter().rev().take(3).fold(0f64, |s, x| s * 4_294_967_296.0 + f64::from(*x));
        (s * v, 32 * (n.saturating_sub(3)) as i32)
    }
    pub fn en_f64(&self) -> f64 { let (v, e) = self.flottant(); if e > 1100 { v.signum() * f64::INFINITY } else { v * 2f64.powi(e) } }
    pub fn lit(s: &str) -> Ent { let mut r = Ent::zero(); let b = Ent::from(10); for c in s.bytes().filter(u8::is_ascii_digit) { r = r.fois(&b).plus(&Ent::from(i64::from(c - b'0'))); } r }
}
impl From<i64> for Ent { fn from(n: i64) -> Ent { let v = n.unsigned_abs(); Ent::de(n < 0, net(vec![v as u32, (v >> 32) as u32])) } }
impl Ord for Ent { fn cmp(&self, b: &Ent) -> Ordering { match (self.neg, b.neg) { (false, true) => Ordering::Greater, (true, false) => Ordering::Less, (false, false) => compare(&self.m, &b.m), _ => compare(&b.m, &self.m) } } }
impl PartialOrd for Ent { fn partial_cmp(&self, b: &Ent) -> Option<Ordering> { Some(self.cmp(b)) } }
impl fmt::Display for Ent {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.m.is_empty() { return f.write_str("0"); }
        let (mut m, mut l) = (self.m.clone(), vec![]);
        while !m.is_empty() { let (q, r) = divise_petit(&m, 1_000_000_000); l.push(r); m = q; }
        if self.neg { f.write_str("-")?; }
        write!(f, "{}", l.pop().unwrap_or(0))?;
        for x in l.iter().rev() { write!(f, "{x:09}")?; }
        Ok(())
    }
}

/// Fraction irréductible, de dénominateur positif.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Q { pub n: Ent, pub d: Ent }
impl Q {
    pub fn new(n: Ent, d: Ent) -> Q {
        if d.est_un() { return Q { n, d }; }
        let g = n.pgcd(&d); let (n, d) = if g.est_un() { (n, d) } else { (n.divise(&g).0, d.divise(&g).0) };
        if d.negatif() { Q { n: n.oppose(), d: d.oppose() } } else { Q { n, d } }
    }
    pub fn ent(n: i64) -> Q { Q { n: Ent::from(n), d: Ent::from(1) } }
    pub fn frac(n: i64, d: i64) -> Q { Q::new(Ent::from(n), Ent::from(d)) }
    pub fn est_zero(&self) -> bool { self.n.est_zero() }
    pub fn est_un(&self) -> bool { self.n.est_un() && self.d.est_un() }
    pub fn est_entier(&self) -> bool { self.d.est_un() }
    pub fn negatif(&self) -> bool { self.n.negatif() }
    pub fn plus(&self, b: &Q) -> Q { Q::new(self.n.fois(&b.d).plus(&b.n.fois(&self.d)), self.d.fois(&b.d)) }
    pub fn moins(&self, b: &Q) -> Q { self.plus(&b.oppose()) }
    pub fn fois(&self, b: &Q) -> Q { Q::new(self.n.fois(&b.n), self.d.fois(&b.d)) }
    pub fn oppose(&self) -> Q { Q { n: self.n.oppose(), d: self.d.clone() } }
    pub fn abs(&self) -> Q { Q { n: self.n.abs(), d: self.d.clone() } }
    /// L'inverse d'une fraction non nulle.
    pub fn inverse(&self) -> Q { if self.n.negatif() { Q { n: self.d.oppose(), d: self.n.oppose() } } else { Q { n: self.d.clone(), d: self.n.clone() } } }
    pub fn sur(&self, b: &Q) -> Q { self.fois(&b.inverse()) }
    pub fn puissance(&self, n: i64) -> Q { let b = if n < 0 { self.inverse() } else { self.clone() }; let k = n.unsigned_abs() as u32; Q { n: b.n.puissance(k), d: b.d.puissance(k) } }
    pub fn en_f64(&self) -> f64 { let ((a, i), (b, j)) = (self.n.flottant(), self.d.flottant()); let e = i - j; if e.abs() > 2000 { return if e > 0 { a.signum() * f64::INFINITY } else { 0.0 }; } a / b * 2f64.powi(e) }
    pub fn en_i64(&self) -> Option<i64> { if self.d.est_un() { self.n.en_i64() } else { None } }
    pub fn partie_entiere(&self) -> Ent { let (q, r) = self.n.divise(&self.d); if r.negatif() { q.moins(&Ent::from(1)) } else { q } }
    /// Lit « 12 », « 0.25 », « 1.5e-3 » sans arrondi.
    pub fn lit(s: &str) -> Option<Q> {
        let (m, e) = match s.find(['e', 'E']) { Some(i) => (&s[..i], s[i + 1..].parse::<i32>().ok()?), None => (s, 0) };
        let (a, b) = m.split_once('.').unwrap_or((m, ""));
        if a.len() + b.len() == 0 || !a.bytes().chain(b.bytes()).all(|c| c.is_ascii_digit()) || e.abs() > 400 || s.len() > 400 { return None; }
        let n = Ent::lit(&format!("{a}{b}")); let k = e - b.len() as i32; let p = Ent::from(10).puissance(k.unsigned_abs());
        Some(if k < 0 { Q::new(n, p) } else { Q::new(n.fois(&p), Ent::from(1)) })
    }
    /// La fraction la plus simple à moins de `tol` de x : développement en fraction continue.
    pub fn proche(x: f64, tol: f64, max: i64) -> Option<Q> {
        if !x.is_finite() || x.abs() > 1e12 { return None; }
        let (mut a, mut b, mut c, mut d, mut y) = (1i64, 0i64, x.floor() as i64, 1i64, x);
        for _ in 0..40 {
            if (x - c as f64 / d as f64).abs() <= tol { return Some(Q::frac(c, d)); }
            let r = y - y.floor(); if r < 1e-14 { return None; } y = 1.0 / r;
            let t = y.floor(); if t > 1e9 { return None; } let t = t as i64;
            let (e, f) = (t.checked_mul(c)?.checked_add(a)?, t.checked_mul(d)?.checked_add(b)?); if f > max { return None; }
            (a, b, c, d) = (c, d, e, f);
        }
        None
    }
}
impl Ord for Q { fn cmp(&self, b: &Q) -> Ordering { self.n.fois(&b.d).cmp(&b.n.fois(&self.d)) } }
impl PartialOrd for Q { fn partial_cmp(&self, b: &Q) -> Option<Ordering> { Some(self.cmp(b)) } }

/// Facteurs premiers d'un entier positif, par essais jusqu'à 10⁶ ; le dernier facteur peut rester composé s'il est énorme.
pub fn facteurs(n: &Ent) -> Vec<(Ent, u32)> {
    let (mut n, mut r) = (n.abs(), vec![]);
    if n.est_zero() { return r; }
    let mut p = 2i64;
    while p < 1_000_000 && !n.est_un() {
        if let Some(v) = n.en_i64() { if p * p > v { break; } }
        let d = Ent::from(p); let mut k = 0;
        loop { let (q, s) = n.divise(&d); if !s.est_zero() { break; } n = q; k += 1; }
        if k > 0 { r.push((d, k)); }
        p += if p == 2 { 1 } else { 2 };
    }
    if !n.est_un() { r.push((n, 1)); }
    r
}
/// Les diviseurs positifs, au plus `max`.
pub fn diviseurs(n: &Ent, max: usize) -> Vec<Ent> {
    let mut r = vec![Ent::from(1)];
    for (p, k) in facteurs(n) { let l = r.clone(); let mut q = Ent::from(1); for _ in 0..k { q = q.fois(&p); r.extend(l.iter().map(|x| x.fois(&q))); if r.len() > max { return r; } } }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn grands_entiers() {
        let f = (1..=60).fold(Ent::from(1), |s, k| s.fois(&Ent::from(k)));
        assert_eq!(f.to_string(), "8320987112741390144276341183223364380754172606361245952449277696409600000000000000");
        let (a, b) = (Ent::lit("123456789012345678901234567890123456789"), Ent::lit("987654321098765432109"));
        let (q, r) = a.divise(&b);
        assert_eq!(q.fois(&b).plus(&r), a);
        assert!(r < b && !r.negatif());
        assert_eq!(f.fois(&b).pgcd(&a.fois(&b)), b.fois(&f.pgcd(&a)));
        assert_eq!(Ent::from(2).puissance(200).racine(2), Ent::from(2).puissance(100));
        assert_eq!((-7i64).rem_euclid(3), 2);
        assert_eq!(Q::frac(-7, 2).partie_entiere(), Ent::from(-4));
        for (x, y) in [(5i64, -8i64), (-5, 8), (1 << 40, 1 << 33), (-(1 << 40), 3)] { assert_eq!(Ent::from(x).plus(&Ent::from(y)).en_i64(), Some(x + y)); assert_eq!(Ent::from(x).divise(&Ent::from(y)), (Ent::from(x / y), Ent::from(x % y))); }
    }
    #[test]
    fn divisions_au_hasard() {
        let mut g = 88172645463325252u64; let mut h = || { g ^= g << 13; g ^= g >> 7; g ^= g << 17; g };
        for i in 0..4000 {
            let mut f = |n: usize| { let mut e = Ent::from(0); for _ in 0..n { let x = h(); let x = match x % 5 { 0 => 0xFFFF_FFFF, 1 => 0x8000_0000, 2 => 0, _ => x >> 32 }; e = e.fois(&Ent::from(1 << 32)).plus(&Ent::from(x as i64)); } e };
            let (a, b) = (f(1 + i % 7), f(1 + i % 4)); if b.est_zero() { continue; }
            let (q, r) = a.divise(&b); assert_eq!(q.fois(&b).plus(&r), a); assert!(r < b);
        }
    }
    #[test]
    fn fractions() {
        assert_eq!(Q::lit("0.1").unwrap().plus(&Q::lit("0.2").unwrap()), Q::frac(3, 10));
        assert_eq!(Q::lit("1.5e-3").unwrap(), Q::frac(3, 2000));
        assert_eq!(Q::proche(0.428_571_428_571_428_55, 1e-14, 1000), Some(Q::frac(3, 7)));
        assert_eq!(facteurs(&Ent::from(360)).iter().map(|(p, k)| (p.en_i64().unwrap(), *k)).collect::<Vec<_>>(), [(2, 3), (3, 2), (5, 1)]);
    }
}
