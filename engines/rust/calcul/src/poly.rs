//! Polynômes : à plusieurs inconnues pour réduire les fractions, à une inconnue pour factoriser.
use crate::expr::{E, depense, n, produit, puissance, somme};
use crate::nombre::{Ent, Q};
use E::*;

/* ---------- plusieurs inconnues ---------- */
/// Au niveau 0, un nombre ; au niveau k, un polynôme en la k-ième inconnue dont les coefficients sont de niveau k − 1.
#[derive(Clone, PartialEq, Debug)]
pub enum M { C(Q), P(Vec<M>) }
impl M {
    pub fn cst(k: usize, q: Q) -> M { if k == 0 { M::C(q) } else if q.est_zero() { M::P(vec![]) } else { M::P(vec![M::cst(k - 1, q)]) } }
    /// La i-ième inconnue (à partir de 0), à la puissance p.
    pub fn inconnue(k: usize, i: usize, p: usize) -> M { if k == i + 1 { let mut v = vec![M::cst(k - 1, Q::ent(0)); p]; v.push(M::cst(k - 1, Q::ent(1))); M::P(v) } else { M::P(vec![M::inconnue(k - 1, i, p)]) } }
    pub fn est_zero(&self) -> bool { match self { M::C(q) => q.est_zero(), M::P(v) => v.is_empty() } }
    fn net(mut v: Vec<M>) -> M { while v.last().is_some_and(M::est_zero) { v.pop(); } M::P(v) }
    pub fn plus(&self, b: &M) -> M { match (self, b) { (M::C(x), M::C(y)) => M::C(x.plus(y)), (M::P(x), M::P(y)) => { let (x, y) = if x.len() >= y.len() { (x, y) } else { (y, x) }; M::net(x.iter().enumerate().map(|(i, c)| y.get(i).map_or_else(|| c.clone(), |d| c.plus(d))).collect()) } _ => self.clone() } }
    pub fn oppose(&self) -> M { match self { M::C(q) => M::C(q.oppose()), M::P(v) => M::P(v.iter().map(M::oppose).collect()) } }
    pub fn moins(&self, b: &M) -> M { self.plus(&b.oppose()) }
    pub fn fois(&self, b: &M) -> M {
        match (self, b) {
            (M::C(x), M::C(y)) => { depense(1); M::C(x.fois(y)) }
            (M::P(x), M::P(y)) => { if x.is_empty() || y.is_empty() { return M::P(vec![]); } let mut r: Vec<Option<M>> = vec![None; x.len() + y.len() - 1];
                for (i, a) in x.iter().enumerate() { if a.est_zero() { continue; } for (j, b) in y.iter().enumerate() { let p = a.fois(b); let c = &mut r[i + j]; *c = Some(match c.take() { None => p, Some(q) => q.plus(&p) }); } }
                let z = M::zero_comme(&x[0]); M::net(r.into_iter().map(|c| c.unwrap_or_else(|| z.clone())).collect()) }
            _ => self.clone(),
        }
    }
    fn zero_comme(a: &M) -> M { match a { M::C(_) => M::C(Q::ent(0)), M::P(_) => M::P(vec![]) } }
    pub fn echelle(&self, q: &Q) -> M { match self { M::C(x) => M::C(x.fois(q)), M::P(v) => M::P(v.iter().map(|c| c.echelle(q)).collect()) } }
    /// Quotient, seulement s'il tombe juste.
    pub fn divise(&self, b: &M) -> Option<M> {
        match (self, b) {
            (M::C(x), M::C(y)) => (!y.est_zero()).then(|| M::C(x.sur(y))),
            (M::P(x), M::P(y)) => {
                if y.is_empty() { return None; } if x.is_empty() { return Some(M::P(vec![])); } if x.len() < y.len() { return None; }
                let mut r = x.clone(); let mut q = vec![M::zero_comme(&x[0]); x.len() - y.len() + 1];
                for i in (0..q.len()).rev() {
                    let c = r[i + y.len() - 1].clone(); if c.est_zero() { continue; }
                    if !depense(1) { return None; }
                    let c = c.divise(&y[y.len() - 1])?;
                    for (j, d) in y.iter().enumerate() { r[i + j] = r[i + j].moins(&c.fois(d)); }
                    q[i] = c;
                }
                r.iter().all(M::est_zero).then(|| M::net(q))
            }
            _ => None,
        }
    }
    fn nombres(&self, f: &mut dyn FnMut(&Q)) { match self { M::C(q) => f(q), M::P(v) => v.iter().for_each(|c| c.nombres(f)) } }
    fn tete(&self) -> Q { match self { M::C(q) => q.clone(), M::P(v) => v.last().map_or(Q::ent(0), M::tete) } }
    /// Facteur numérique : le reste a des coefficients entiers premiers entre eux, et une tête positive.
    pub fn facteur(&self) -> Q {
        let mut g: Option<Q> = None;
        self.nombres(&mut |q| if !q.est_zero() { g = Some(match g.take() { None => q.abs(), Some(g) => Q { n: g.n.pgcd(&q.n), d: g.d.fois(&q.d).divise(&g.d.pgcd(&q.d)).0 } }); });
        let g = g.unwrap_or(Q::ent(1)); if self.tete().negatif() { g.oppose() } else { g }
    }
    fn propre(&self) -> M { let f = self.facteur(); if f.est_un() { self.clone() } else { self.echelle(&f.inverse()) } }
    /// Plus grand diviseur commun, au facteur numérique près.
    pub fn pgcd(&self, b: &M) -> M {
        let (M::P(x), M::P(y)) = (self, b) else { return M::C(Q::ent(1)) };
        if x.is_empty() { return b.propre(); } if y.is_empty() { return self.propre(); }
        let contenu = |v: &[M]| -> M { let mut g = M::zero_comme(&v[0]); for c in v.iter().rev() { g = if g.est_zero() { c.propre_ou_un() } else { g.pgcd(c) }; if g.constant() { break; } } g };
        let (cx, cy) = (contenu(x), contenu(y)); let c = cx.pgcd(&cy);
        let par = |v: &[M], c: &M| M::P(v.iter().map(|a| a.divise(c).unwrap_or_else(|| a.clone())).collect()).propre();
        let (mut a, mut b) = (par(x, &cx), par(y, &cy));
        if a.taille() < b.taille() { std::mem::swap(&mut a, &mut b); }
        while b.taille() > 1 {
            if !depense(20) { return M::P(vec![M::un_comme(&x[0])]); }
            let r = a.reste(&b); a = b;
            b = match &r { M::P(v) if !v.is_empty() => { let c = contenu(v); par(v, &c) } _ => r };
        }
        let g = if b.taille() == 1 { M::P(vec![M::un_comme(&x[0])]) } else { a };
        g.fois(&M::P(vec![c])).propre()
    }
    fn propre_ou_un(&self) -> M { match self { M::C(_) => M::C(Q::ent(1)), m => m.propre() } }
    fn un_comme(a: &M) -> M { match a { M::C(_) => M::C(Q::ent(1)), M::P(v) => M::P(vec![v.first().map_or(M::C(Q::ent(1)), M::un_comme)]) } }
    pub fn constant(&self) -> bool { match self { M::C(q) => !q.est_zero(), M::P(v) => v.len() == 1 && v[0].constant() } }
    pub fn taille(&self) -> usize { if let M::P(v) = self { v.len() } else { 1 } }
    /// Reste d'une division sans fraction.
    fn reste(&self, b: &M) -> M {
        let (M::P(x), M::P(y)) = (self, b) else { return self.clone() };
        let (mut r, l) = (x.clone(), &y[y.len() - 1]);
        while r.len() >= y.len() { let c = r[r.len() - 1].clone(); let k = r.len() - y.len(); r = r.iter().map(|a| a.fois(l)).collect(); for (j, d) in y.iter().enumerate() { r[k + j] = r[k + j].moins(&c.fois(d)); } let M::P(v) = M::net(r) else { unreachable!() }; r = v; if !depense(5) { return M::P(vec![]); } }
        M::P(r)
    }
    fn monomes(&self, k: usize, e: &mut Vec<usize>, f: &mut dyn FnMut(&Q, &[usize])) { match self { M::C(q) => if !q.est_zero() { f(q, e) }, M::P(v) => for (i, c) in v.iter().enumerate() { e[k - 1] = i; c.monomes(k - 1, e, f); e[k - 1] = 0; } } }
}

/// Une inconnue de la fraction : `base^(reste/den)`. √x, x et x² s'écrivent tous avec la même.
#[derive(Debug, Clone)]
pub struct Gen { pub base: E, pub reste: E, pub den: Ent }
impl Gen { fn puis(&self, p: usize) -> E { puissance(&self.base, &produit(vec![N(Q::new(Ent::from(p as i64), self.den.clone())), self.reste.clone()])) } }
/// Morceaux (base, reste, coefficient rationnel) d'une puissance non entière.
fn morceaux(e: &E) -> Vec<(E, E, Q)> {
    let (b, k) = e.base_exposant();
    k.termes().into_iter().map(|t| { let (c, r) = t.coef(); match c { N(q) => (b.clone(), r, q), _ => (b.clone(), t, Q::ent(1)) } }).collect()
}
fn collecte(e: &E, g: &mut Vec<Gen>) -> bool {
    match e {
        N(_) => true, R(_) | Inf(_) => false,
        Som(l) | Pro(l) => l.iter().all(|x| collecte(x, g)),
        Pui(p) if p.1.entier().is_some() && p.0 != Exp => collecte(&p.0, g),
        e => { for (b, r, q) in morceaux(e) { match g.iter_mut().find(|x| x.base == b && x.reste == r) { Some(x) => x.den = x.den.fois(&q.d).divise(&x.den.pgcd(&q.d)).0, None => g.push(Gen { base: b, reste: r, den: q.d }) } } g.len() <= 7 }
    }
}
pub struct Fraction { pub num: M, pub den: M, pub gens: Vec<Gen> }
impl Fraction {
    /// Met toute l'expression sur un seul dénominateur, et simplifie.
    pub fn de(e: &E) -> Option<Fraction> { let mut g = vec![]; if !collecte(e, &mut g) { return None; } let (num, den) = Self::va(e, &g)?; let mut f = Fraction { num, den, gens: g }; f.regle(); Some(f) }
    fn reduit(a: M, b: M) -> (M, M) { if b.constant() { return (a, b); } let g = a.pgcd(&b); if g.constant() { return (a, b); } match (a.divise(&g), b.divise(&g)) { (Some(x), Some(y)) => (x, y), _ => (a, b) } }
    fn regle(&mut self) { let f = self.den.facteur(); if !f.est_un() { let i = f.inverse(); self.den = self.den.echelle(&i); self.num = self.num.echelle(&i); } }
    fn va(e: &E, g: &[Gen]) -> Option<(M, M)> {
        let k = g.len(); let un = || M::cst(k, Q::ent(1));
        if !depense(1) { return None; }
        Some(match e {
            N(q) => (M::cst(k, q.clone()), un()),
            Som(l) => { let mut r = (M::cst(k, Q::ent(0)), un()); for x in l.iter() { let (a, b) = Self::va(x, g)?; r = if b == r.1 { (r.0.plus(&a), b) } else { let (rb, bb) = Self::reduit(r.1.clone(), b.clone()); (r.0.fois(&bb).plus(&a.fois(&rb)), r.1.fois(&bb)) }; r = Self::reduit(r.0, r.1); } r }
            Pro(l) => { let mut r = (un(), un()); for x in l.iter() { let (a, b) = Self::va(x, g)?; let ((a, d), (c, b)) = (Self::reduit(a, r.1), Self::reduit(r.0, b)); r = (a.fois(&c), b.fois(&d)); } r }
            Pui(p) if p.1.entier().is_some() && p.0 != Exp => { let m = p.1.entier()?; if m.abs() > 60 { return None; } let (a, b) = Self::va(&p.0, g)?; let (a, b) = if m < 0 { (b, a) } else { (a, b) }; if b.est_zero() { return None; } let (mut x, mut y) = (un(), un()); for _ in 0..m.abs() { x = x.fois(&a); y = y.fois(&b); } (x, y) }
            e => { let (mut x, mut y) = (un(), un()); for (b, r, q) in morceaux(e) { let i = g.iter().position(|z| z.base == b && z.reste == r)?; let m = q.fois(&Q { n: g[i].den.clone(), d: Ent::from(1) }).en_i64()?; if m.abs() > 400 { return None; } let t = M::inconnue(k, i, m.unsigned_abs() as usize); if m < 0 { y = y.fois(&t) } else { x = x.fois(&t) } } (x, y) }
        })
    }
    pub fn rend(m: &M, g: &[Gen]) -> E { let mut t = vec![]; m.monomes(g.len(), &mut vec![0; g.len()], &mut |q, e| { let mut l = vec![N(q.clone())]; l.extend(e.iter().enumerate().filter(|x| *x.1 > 0).map(|(i, p)| g[i].puis(*p))); t.push(produit(l)); }); somme(t) }
    pub fn numerateur(&self) -> E { Self::rend(&self.num, &self.gens) }
    pub fn denominateur(&self) -> E { Self::rend(&self.den, &self.gens) }
}

/* ---------- une inconnue, coefficients rationnels ---------- */
pub type P = Vec<Q>;
pub fn net(mut p: P) -> P { while p.last().is_some_and(Q::est_zero) { p.pop(); } p }
pub fn pfois(a: &P, b: &P) -> P { if a.is_empty() || b.is_empty() { return vec![]; } let mut r = vec![Q::ent(0); a.len() + b.len() - 1]; for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { r[i + j] = r[i + j].plus(&x.fois(y)); } } net(r) }
pub fn pplus(a: &P, b: &P) -> P { net((0..a.len().max(b.len())).map(|i| a.get(i).cloned().unwrap_or(Q::ent(0)).plus(&b.get(i).cloned().unwrap_or(Q::ent(0)))).collect()) }
pub fn pechelle(a: &P, q: &Q) -> P { net(a.iter().map(|x| x.fois(q)).collect()) }
pub fn pdivise(a: &P, b: &P) -> (P, P) {
    let mut r = a.clone(); if a.len() < b.len() { return (vec![], r); }
    let (mut q, l) = (vec![Q::ent(0); a.len() - b.len() + 1], b[b.len() - 1].inverse());
    for i in (0..q.len()).rev() { let c = r[i + b.len() - 1].fois(&l); if !c.est_zero() { for (j, d) in b.iter().enumerate() { r[i + j] = r[i + j].moins(&c.fois(d)); } } q[i] = c; }
    (net(q), net(r))
}
fn unitaire(a: &P) -> P { a.last().map_or(vec![], |l| pechelle(a, &l.inverse())) }
pub fn ppgcd(a: &P, b: &P) -> P { let (mut a, mut b) = (unitaire(a), unitaire(b)); while !b.is_empty() { let r = unitaire(&pdivise(&a, &b).1); a = b; b = r; } a }
pub fn pderive(a: &P) -> P { net(a.iter().enumerate().skip(1).map(|(i, c)| c.fois(&Q::ent(i as i64))).collect()) }
pub fn pvaleur(a: &P, x: f64) -> f64 { a.iter().rev().fold(0.0, |s, c| s * x + c.en_f64()) }

/// Toutes les racines complexes, par la méthode de Durand et Kerner, polies par Newton.
pub fn racines(c: &[f64]) -> Vec<(f64, f64)> {
    let d = c.len() - 1; let l = c[d]; let c: Vec<f64> = c.iter().map(|x| x / l).collect();
    let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let div = |a: (f64, f64), b: (f64, f64)| { let m = b.0 * b.0 + b.1 * b.1; ((a.0 * b.0 + a.1 * b.1) / m, (a.1 * b.0 - a.0 * b.1) / m) };
    let val = |z: (f64, f64)| c.iter().rev().fold((0.0, 0.0), |s, x| { let p = mul(s, z); (p.0 + x, p.1) });
    let ray = c[..d].iter().enumerate().map(|(i, x)| x.abs().powf(1.0 / (d - i) as f64)).fold(0.0, f64::max).max(1e-3);
    let mut z: Vec<(f64, f64)> = (0..d).map(|k| { let t = 0.4 + std::f64::consts::TAU * k as f64 / d as f64; (ray * t.cos(), ray * t.sin()) }).collect();
    for _ in 0..500 { let mut m: f64 = 0.0; for i in 0..d { let q = (0..d).filter(|j| *j != i).fold((1.0, 0.0), |s, j| mul(s, (z[i].0 - z[j].0, z[i].1 - z[j].1))); let e = div(val(z[i]), q); if e.0.is_finite() && e.1.is_finite() { z[i] = (z[i].0 - e.0, z[i].1 - e.1); m = m.max(e.0.hypot(e.1)); } } if m < 1e-15 * ray { break; } }
    z
}
/// Factorisation sur les rationnels : coefficient, puis facteurs à coefficients entiers et leur ordre.
/// Les racines numériques proposent les facteurs, une division exacte les prouve.
pub fn factorise(p: &P) -> (Q, Vec<(P, u32)>) {
    let p = net(p.clone()); if p.len() < 2 { return (p.first().cloned().unwrap_or(Q::ent(0)), vec![]); }
    let (mut c, mut r) = (p[p.len() - 1].clone(), vec![]);
    let p = unitaire(&p); let mut g = ppgcd(&p, &pderive(&p)); let mut w = pdivise(&p, &g).0; let mut k = 1;
    while w.len() > 1 { let y = ppgcd(&w, &g); let f = pdivise(&w, &y).0; if f.len() > 1 { r.extend(premiers(&f).into_iter().map(|f| (f, k))); } g = pdivise(&g, &y).0; w = y; k += 1; }
    for (f, k) in &r { c = c.sur(&f[f.len() - 1].puissance(i64::from(*k))); }
    r.sort_by(|a, b| a.0.len().cmp(&b.0.len()).then_with(|| b.0[0].cmp(&a.0[0])));
    (c, r)
}
/// Le même polynôme à coefficients entiers premiers entre eux, tête positive.
pub fn entiers(f: &P) -> P { let m = M::P(f.iter().cloned().map(M::C).collect()); pechelle(f, &m.facteur().inverse()) }
fn premiers(f: &P) -> Vec<P> {
    let mut f = entiers(f); let mut r = vec![];
    if f[0].est_zero() { r.push(vec![Q::ent(0), Q::ent(1)]); f = f[1..].to_vec(); }
    if f.len() < 3 || f.len() > 15 { if f.len() > 1 { r.push(f); } return r; }
    let mut z = racines(&f.iter().map(Q::en_f64).collect::<Vec<_>>());
    let mut t = 1;
    'taille: while 2 * t <= f.len() - 1 {
        let m = f.len() - 1; let mut s: Vec<usize> = (0..t).collect();
        loop {
            if !depense(1) { break 'taille; }
            let im: f64 = s.iter().map(|i| z[*i].1).sum::<f64>();
            if im.abs() < 1e-6 {
                let mut q = vec![(1.0, 0.0)];
                for i in &s { let (a, b) = z[*i]; let mut u = vec![(0.0, 0.0); q.len() + 1]; for (j, c) in q.iter().enumerate() { u[j + 1].0 += c.0; u[j + 1].1 += c.1; u[j].0 -= c.0 * a - c.1 * b; u[j].1 -= c.0 * b + c.1 * a; } q = u; }
                let l = f[f.len() - 1].en_f64(); // un facteur entier, multiplié par la tête, a des coefficients entiers
                if q.iter().all(|c| (c.1 * l).abs() < 1e-4 && ((c.0 * l) - (c.0 * l).round()).abs() < 1e-4 && (c.0 * l).abs() < 1e15) {
                    let g = entiers(&q.iter().map(|c| Q::ent((c.0 * l).round() as i64)).collect()); let (h, reste) = pdivise(&f, &g);
                    if reste.is_empty() { r.push(g); f = entiers(&h); for i in s.iter().rev() { z.remove(*i); } continue 'taille; }
                }
            }
            let mut i = t; while i > 0 && s[i - 1] == m - t + i - 1 { i -= 1; } if i == 0 { break; }
            s[i - 1] += 1; for j in i..t { s[j] = s[j - 1] + 1; }
        }
        t += 1;
    }
    if f.len() > 1 { r.push(f); }
    r
}
pub fn en_expr(p: &P, x: &E) -> E { somme(p.iter().enumerate().map(|(i, c)| produit(vec![N(c.clone()), puissance(x, &n(i as i64))])).collect()) }
/// Coefficients de e, vu comme un polynôme en x : ils ne contiennent pas x.
pub fn coefficients(e: &E, x: &str) -> Option<Vec<E>> {
    let mut r: Vec<Vec<E>> = vec![];
    for t in crate::forme::developpe(e).termes() {
        let (mut d, mut c) = (0usize, vec![]);
        for f in t.facteurs() { if !f.contient(x) { c.push(f); continue; } let (b, k) = f.base_exposant(); let k = k.entier().filter(|k| (0..=200).contains(k))?; if b != V(x.into()) { return None; } d += k as usize; }
        if r.len() <= d { r.resize(d + 1, vec![]); } r[d].push(produit(c));
    }
    let mut r: Vec<E> = r.into_iter().map(somme).collect(); while r.last().is_some_and(E::est_zero) { r.pop(); } Some(r)
}
pub fn rationnels(l: &[E]) -> Option<P> { l.iter().map(|c| c.rationnel().cloned()).collect() }
