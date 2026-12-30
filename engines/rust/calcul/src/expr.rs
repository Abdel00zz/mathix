//! Les expressions et leurs constructeurs. Une expression bâtie ici est toujours sous une forme unique :
//! termes semblables réunis, radicaux réduits, valeurs remarquables remplacées. Rien n'est approché, sauf `R`.
use crate::nombre::{Ent, Q, facteurs};
use std::cell::Cell;
use std::cmp::Ordering;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Nom { Sin, Cos, Tan, Asin, Acos, Atan, Sinh, Cosh, Tanh, Ln, Abs, Signe, Entiere }
#[derive(Clone, Debug, PartialEq)]
pub enum E {
    N(Q),
    /// Valeur approchée : elle rend approché tout ce qu'elle touche.
    R(f64),
    I,
    Pi,
    /// Le nombre e.
    Exp,
    V(Rc<str>),
    Som(Rc<Vec<E>>),
    Pro(Rc<Vec<E>>),
    Pui(Rc<(E, E)>),
    F(Nom, Rc<E>),
    /// +∞ (vrai) ou −∞.
    Inf(bool),
}
use E::*;

thread_local! { static RESTE: Cell<u32> = const { Cell::new(20_000_000) }; }
/// Un calcul a droit à un nombre borné d'opérations : la page ne se fige jamais.
pub fn ouvre(n: u32) { RESTE.with(|r| r.set(n)); }
pub fn depense(n: u32) -> bool { RESTE.with(|r| { let v = r.get().saturating_sub(n); r.set(v); v > 0 }) }
/// Un calcul intermédiaire n'use que sa part : s'il est trop long, on garde l'expression telle quelle.
pub fn borne<T>(n: u32, f: impl FnOnce() -> T) -> T { let a = RESTE.with(Cell::get); let m = a.min(n); ouvre(m); let r = f(); ouvre(a - (m - RESTE.with(Cell::get))); r }
pub fn epuise() -> bool { RESTE.with(|r| r.get() == 0) }

pub fn n(k: i64) -> E { N(Q::ent(k)) }
pub fn q(a: i64, b: i64) -> E { N(Q::frac(a, b)) }
pub fn v(s: &str) -> E { V(s.into()) }
pub fn plus(a: &E, b: &E) -> E { somme(vec![a.clone(), b.clone()]) }
pub fn moins(a: &E, b: &E) -> E { somme(vec![a.clone(), oppose(b)]) }
pub fn fois(a: &E, b: &E) -> E { produit(vec![a.clone(), b.clone()]) }
pub fn sur(a: &E, b: &E) -> E { produit(vec![a.clone(), inverse(b)]) }
pub fn oppose(a: &E) -> E { produit(vec![n(-1), a.clone()]) }
pub fn inverse(a: &E) -> E { puissance(a, &n(-1)) }
pub fn carre(a: &E) -> E { puissance(a, &n(2)) }
pub fn racine(a: &E) -> E { puissance(a, &q(1, 2)) }
pub fn exp(a: &E) -> E { puissance(&Exp, a) }

impl E {
    pub fn est_zero(&self) -> bool { matches!(self, N(q) if q.est_zero()) || matches!(self, R(x) if *x == 0.0) }
    pub fn est_un(&self) -> bool { matches!(self, N(q) if q.est_un()) }
    pub fn numerique(&self) -> bool { matches!(self, N(_) | R(_)) }
    pub fn rationnel(&self) -> Option<&Q> { if let N(q) = self { Some(q) } else { None } }
    pub fn entier(&self) -> Option<i64> { self.rationnel().and_then(Q::en_i64) }
    pub fn termes(&self) -> Vec<E> { match self { Som(l) => (**l).clone(), N(q) if q.est_zero() => vec![], e => vec![e.clone()] } }
    pub fn facteurs(&self) -> Vec<E> { match self { Pro(l) => (**l).clone(), e => vec![e.clone()] } }
    /// Base et exposant : x vaut x¹.
    pub fn base_exposant(&self) -> (E, E) { match self { Pui(p) => (p.0.clone(), p.1.clone()), Exp => (Exp, n(1)), e => (e.clone(), n(1)) } }
    /// Coefficient numérique et reste.
    pub fn coef(&self) -> (E, E) {
        match self {
            N(_) | R(_) => (self.clone(), n(1)),
            Pro(l) if l[0].numerique() => (l[0].clone(), if l.len() == 2 { l[1].clone() } else { Pro(Rc::new(l[1..].to_vec())) }),
            e => (n(1), e.clone()),
        }
    }
    pub fn parcourt(&self, f: &mut dyn FnMut(&E)) { f(self); match self { Som(l) | Pro(l) => l.iter().for_each(|x| x.parcourt(f)), Pui(p) => { p.0.parcourt(f); p.1.parcourt(f); } F(_, u) => u.parcourt(f), _ => {} } }
    pub fn contient(&self, x: &str) -> bool { match self { V(s) => &**s == x, Som(l) | Pro(l) => l.iter().any(|e| e.contient(x)), Pui(p) => p.0.contient(x) || p.1.contient(x), F(_, u) => u.contient(x), _ => false } }
    pub fn a(&self, f: &dyn Fn(&E) -> bool) -> bool { let mut r = false; self.parcourt(&mut |e| r |= f(e)); r }
    pub fn approche(&self) -> bool { self.a(&|e| matches!(e, R(_))) }
    pub fn complexe(&self) -> bool { self.a(&|e| matches!(e, I)) }
    pub fn infini(&self) -> bool { self.a(&|e| matches!(e, Inf(_))) }
    pub fn indefini(&self) -> bool { self.a(&|e| matches!(e, R(x) if x.is_nan())) }
    pub fn variables(&self) -> Vec<Rc<str>> { let mut r: Vec<Rc<str>> = vec![]; self.parcourt(&mut |e| if let V(s) = e && !r.contains(s) { r.push(s.clone()); }); r }
    pub fn constante(&self) -> bool { !self.a(&|e| matches!(e, V(_))) }
    /// Longueur de l'écriture : la plus courte de deux formes égales est la plus simple.
    pub fn poids(&self) -> usize {
        match self {
            N(q) => 1 + (q.n.bits() + q.d.bits()) / 12 + usize::from(!q.est_entier()) + usize::from(q.negatif()),
            Som(l) => l.iter().map(E::poids).sum::<usize>() + l.len() - 1,
            Pro(l) => l.iter().map(E::poids).sum::<usize>() + usize::from(l.iter().any(|x| matches!(x, Som(_)))),
            Pui(p) => p.0.poids() + match &p.1 { N(q) if q.est_entier() || *q == Q::frac(1, 2) => 1 + usize::from(q.negatif()), e => 1 + e.poids() } + usize::from(matches!(p.0, Som(_))),
            F(_, u) => 1 + u.poids(), _ => 1,
        }
    }
    pub fn remplace(&self, x: &str, par: &E) -> E {
        match self {
            V(s) if &**s == x => par.clone(),
            Som(l) => somme(l.iter().map(|e| e.remplace(x, par)).collect()),
            Pro(l) => produit(l.iter().map(|e| e.remplace(x, par)).collect()),
            Pui(p) => puissance(&p.0.remplace(x, par), &p.1.remplace(x, par)),
            F(f, u) => fonction(*f, &u.remplace(x, par)),
            e => e.clone(),
        }
    }
    /// Remplace une sous-expression entière par une autre.
    pub fn change(&self, de: &E, par: &E) -> E {
        if self == de { return par.clone(); }
        match self {
            Som(l) => somme(l.iter().map(|e| e.change(de, par)).collect()),
            Pro(l) => produit(l.iter().map(|e| e.change(de, par)).collect()),
            Pui(p) => { let b = p.0.change(de, par); let (db, de_) = de.base_exposant(); // x⁴ vu comme (x²)², e^(2x) comme (e^x)²
                if p.0 == db && de_ != n(1) && !p.1.est_zero() { let r = sur(&p.1, &de_); if let Some(k) = r.rationnel() && k.est_entier() { return puissance(par, &r); } }
                puissance(&b, &p.1.change(de, par)) }
            F(f, u) => fonction(*f, &u.change(de, par)),
            e => e.clone(),
        }
    }
    pub fn valeur(&self) -> Option<f64> { let x = self.evalue(&|_| None); x.is_finite().then_some(x) }
    /// Valeur réelle ; NaN hors du domaine ou si une variable manque.
    pub fn evalue(&self, env: &dyn Fn(&str) -> Option<f64>) -> f64 {
        match self {
            N(q) => q.en_f64(), R(x) => *x, I => f64::NAN, Pi => std::f64::consts::PI, Exp => std::f64::consts::E,
            V(s) => env(s).unwrap_or(f64::NAN), Inf(p) => if *p { f64::INFINITY } else { f64::NEG_INFINITY },
            Som(l) => l.iter().map(|e| e.evalue(env)).sum(),
            Pro(l) => if self.complexe() { let (a, b) = self.evalue_c(env); if b.abs() < 1e-12 * (1.0 + a.abs()) { a } else { f64::NAN } } else { l.iter().map(|e| e.evalue(env)).product() },
            Pui(p) => {
                let b = p.0.evalue(env);
                match &p.1 { N(e) if e.est_entier() => match e.en_i64() { Some(k) if k.abs() < 1 << 30 => b.powi(k as i32), _ => b.powf(e.en_f64()) },
                    N(e) if b < 0.0 => if e.d.pair() { f64::NAN } else { let r = (-b).powf(e.en_f64()); if e.n.pair() { r } else { -r } }, // racine cubique d'un négatif
                    N(e) if *e == Q::frac(1, 2) => b.sqrt(),
                    e => if matches!(p.0, Exp) { e.evalue(env).exp() } else { b.powf(e.evalue(env)) } }
            }
            F(f, u) => f.evalue(u.evalue(env)),
        }
    }
    /// Valeur complexe (partie réelle, partie imaginaire).
    pub fn evalue_c(&self, env: &dyn Fn(&str) -> Option<f64>) -> (f64, f64) {
        let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
        match self {
            I => (0.0, 1.0),
            Som(l) => l.iter().map(|e| e.evalue_c(env)).fold((0.0, 0.0), |s, z| (s.0 + z.0, s.1 + z.1)),
            Pro(l) => l.iter().map(|e| e.evalue_c(env)).fold((1.0, 0.0), mul),
            Pui(p) => { let (b, e) = (p.0.evalue_c(env), p.1.evalue_c(env));
                if b.1 == 0.0 && e.1 == 0.0 { let r = self.evalue(env); if !r.is_nan() { return (r, 0.0); } }
                if b == (0.0, 0.0) { return (0.0, 0.0); }
                let l = (b.0.hypot(b.1).ln(), b.1.atan2(b.0)); let w = mul(l, e); (w.0.exp() * w.1.cos(), w.0.exp() * w.1.sin()) }
            F(f, u) => { let (a, b) = u.evalue_c(env); if b == 0.0 { return (f.evalue(a), 0.0); } match f { Nom::Ln => (a.hypot(b).ln(), b.atan2(a)), Nom::Abs => (a.hypot(b), 0.0), Nom::Sin => (a.sin() * b.cosh(), a.cos() * b.sinh()), Nom::Cos => (a.cos() * b.cosh(), -a.sin() * b.sinh()), _ => (f64::NAN, f64::NAN) } }
            e => (e.evalue(env), 0.0),
        }
    }
    /// Signe d'une constante réelle : 1, 0, −1.
    pub fn signe(&self) -> Option<i32> { match self { N(q) => Some(if q.est_zero() { 0 } else if q.negatif() { -1 } else { 1 }), Inf(p) => Some(if *p { 1 } else { -1 }), e if e.constante() => { let x = e.valeur()?; if x.abs() < 1e-11 { None } else { Some(x.signum() as i32) } } _ => None } }
    /// Vrai si l'expression ne peut être négative pour aucune valeur réelle des variables.
    pub fn positif(&self) -> bool {
        match self {
            N(q) => !q.negatif(), R(x) => *x >= 0.0, Pi | Exp => true, Inf(p) => *p, I | V(_) => false,
            Som(l) | Pro(l) => l.iter().all(E::positif) || (self.constante() && self.signe() == Some(1)),
            Pui(p) => p.0.positif() || matches!(&p.1, N(q) if q.est_entier() && q.n.pair() || !q.est_entier() && q.d.pair()),
            F(f, _) => matches!(f, Nom::Abs | Nom::Cosh | Nom::Acos) || (self.constante() && self.signe() == Some(1)),
        }
    }
}
impl Nom {
    pub fn evalue(self, x: f64) -> f64 {
        match self { Nom::Sin => x.sin(), Nom::Cos => x.cos(), Nom::Tan => x.tan(), Nom::Asin => x.asin(), Nom::Acos => x.acos(), Nom::Atan => x.atan(), Nom::Sinh => x.sinh(), Nom::Cosh => x.cosh(), Nom::Tanh => x.tanh(), Nom::Ln => if x == 0.0 { f64::NEG_INFINITY } else { x.ln() }, Nom::Abs => x.abs(), Nom::Signe => if x == 0.0 { 0.0 } else { x.signum() }, Nom::Entiere => x.floor() }
    }
}

/* ---------- ordre ---------- */
fn rang(e: &E) -> u8 { match e { N(_) | R(_) => 0, I => 1, Pi => 2, Exp => 3, V(_) => 4, F(..) => 5, Som(_) => 6, Pui(_) => 7, Pro(_) => 8, Inf(_) => 9 } }
fn suites(a: &[E], b: &[E]) -> Ordering { for (x, y) in a.iter().rev().zip(b.iter().rev()) { let o = ordre(x, y); if o != Ordering::Equal { return o; } } a.len().cmp(&b.len()) }
/// Ordre total : x < x² < x³, les nombres d'abord.
pub fn ordre(a: &E, b: &E) -> Ordering {
    match (a, b) {
        (N(x), N(y)) => x.cmp(y),
        (N(_) | R(_), N(_) | R(_)) => a.evalue(&|_| None).total_cmp(&b.evalue(&|_| None)),
        (V(x), V(y)) => x.cmp(y),
        (F(f, u), F(g, w)) => f.cmp(g).then_with(|| ordre(u, w)),
        (Som(x), Som(y)) => suites(x, y),
        (Pro(x), Pro(y)) => suites(x, y),
        (Pro(x), _) => suites(x, std::slice::from_ref(b)), (_, Pro(y)) => suites(std::slice::from_ref(a), y),
        (Inf(x), Inf(y)) => x.cmp(y),
        (Pui(_), _) | (_, Pui(_)) => { let ((b1, e1), (b2, e2)) = (a.base_exposant(), b.base_exposant()); ordre(&b1, &b2).then_with(|| ordre(&e1, &e2)) }
        _ => rang(a).cmp(&rang(b)),
    }
}

/* ---------- nombres ---------- */
fn nplus(a: &E, b: &E) -> E { match (a, b) { (N(x), N(y)) => N(x.plus(y)), _ => R(a.evalue(&|_| None) + b.evalue(&|_| None)) } }
fn nfois(a: &E, b: &E) -> E { match (a, b) { (N(x), N(y)) => N(x.fois(y)), _ => R(a.evalue(&|_| None) * b.evalue(&|_| None)) } }

/* ---------- somme ---------- */
pub fn somme(l: Vec<E>) -> E {
    let (mut c, mut t, mut inf, mut pile) = (n(0), Vec::<(E, E)>::new(), None, l); pile.reverse();
    while let Some(e) = pile.pop() {
        match e {
            Som(l) => pile.extend(l.iter().rev().cloned()),
            N(_) | R(_) => c = nplus(&c, &e),
            Inf(p) => { if inf.is_some_and(|q| q != p) { return R(f64::NAN); } inf = Some(p); }
            e => { let (k, r) = e.coef(); match t.iter_mut().find(|x| x.1 == r) { Some(x) => x.0 = nplus(&x.0, &k), None => t.push((k, r)) } }
        }
    }
    if let Some(p) = inf { return if c.indefini() || t.iter().any(|x| x.0.indefini()) { R(f64::NAN) } else { Inf(p) }; }
    t.retain(|x| !x.0.est_zero());
    // sin²u + cos²u = 1, pour deux coefficients égaux.
    let trig = |e: &E, f: Nom| -> Option<(E, E)> { let l = e.facteurs(); let i = l.iter().position(|x| matches!(x, Pui(p) if p.1 == n(2) && matches!(&p.0, F(g, _) if *g == f)))?; let Pui(p) = &l[i] else { return None }; let F(_, u) = &p.0 else { return None }; let mut r = l.clone(); r.remove(i); Some(((**u).clone(), produit(r))) };
    'encore: loop {
        for i in 0..t.len() { if let Some((u, r)) = trig(&t[i].1, Nom::Sin) { for j in 0..t.len() { if t[j].0 == t[i].0 && let Some((w, s)) = trig(&t[j].1, Nom::Cos) && u == w && r == s {
            let k = t[i].0.clone(); let (a, b) = (i.max(j), i.min(j)); t.remove(a); t.remove(b);
            let mut l: Vec<E> = t.iter().map(|(k, r)| produit(vec![k.clone(), r.clone()])).collect(); l.push(c); l.push(produit(vec![k, r])); return somme(l);
        } } } }
        break 'encore;
    }
    t.sort_by(|a, b| ordre(&a.1, &b.1));
    let mut r: Vec<E> = vec![]; if !c.est_zero() || t.is_empty() { r.push(c); }
    r.extend(t.into_iter().map(|(k, e)| attache(k, e)));
    if r.len() == 1 { r.pop().unwrap() } else { Som(Rc::new(r)) }
}
/// k × e, sans rien développer d'autre qu'une somme.
fn attache(k: E, e: E) -> E {
    if k.est_un() { return e; }
    match e { Pro(l) => { let mut r = vec![k]; r.extend(l.iter().cloned()); Pro(Rc::new(r)) } e if e.est_un() => k, Som(l) => somme(l.iter().map(|x| produit(vec![k.clone(), x.clone()])).collect()), e => Pro(Rc::new(vec![k, e])) }
}

/* ---------- produit ---------- */
pub fn produit(l: Vec<E>) -> E {
    let (mut c, mut b, mut pile, mut inf, mut i) = (n(1), Vec::<(E, E)>::new(), l, None::<bool>, 0u32); pile.reverse();
    let mut tours = 0;
    loop {
        while let Some(e) = pile.pop() {
            match e {
                Pro(l) => pile.extend(l.iter().rev().cloned()),
                N(_) | R(_) => c = nfois(&c, &e),
                I => i += 1,
                Inf(p) => inf = Some(inf.is_none_or(|q| q) == p),
                e => { let (x, k) = e.base_exposant(); match b.iter_mut().find(|y| y.0 == x) { Some(y) => y.1 = plus(&y.1, &k), None => b.push((x, k)) } }
            }
        }
        // √2 × √3 = √6 : les radicaux de même indice se réunissent.
        for a in 0..b.len() { for d in (a + 1..b.len()).rev() { if let (N(x), N(y)) = (&b[a].0, &b[d].0) && b[a].1 == b[d].1 && matches!(b[a].1, N(_)) { b[a].0 = N(x.fois(y)); b.remove(d); } } }
        if inf.is_none() && c.est_zero() { return c; }
        // Une puissance peut se réduire à un nombre ou à un produit : on recommence avec ce qu'elle a donné.
        let mut change = false; let mut reste = vec![];
        for (x, k) in b.drain(..) { let p = puissance(&x, &k); if matches!(p, Pro(_) | N(_) | R(_) | I | Inf(_)) || p.base_exposant() != (x, k) { change |= !p.est_un(); pile.push(p); } else { reste.push((p.base_exposant().0, p.base_exposant().1)); } }
        b = reste; tours += 1;
        if !change || tours > 40 { while let Some(e) = pile.pop() { if !e.est_un() { let (x, k) = e.base_exposant(); b.push((x, k)); } } break; }
    }
    match i % 4 { 2 => c = nfois(&c, &n(-1)), 3 => c = nfois(&c, &n(-1)), _ => {} }
    let mut r: Vec<E> = b.into_iter().map(|(x, k)| if k.est_un() { x } else { Pui(Rc::new((x, k))) }).collect();
    if i % 2 == 1 { r.push(I); }
    if let Some(p) = inf {
        let s = r.iter().try_fold(c.signe().unwrap_or(0), |s, e| if e.positif() { Some(s) } else { e.signe().map(|t| s * t) });
        return match s { Some(0) => R(f64::NAN), Some(s) => Inf(p == (s > 0)), None => R(f64::NAN) };
    }
    if c.est_zero() { return c; }
    r.sort_by(ordre);
    if r.is_empty() { return c; }
    let e = if r.len() == 1 { r.pop().unwrap() } else { Pro(Rc::new(r)) };
    attache(c, e)
}

/* ---------- puissance ---------- */
/// Facteur commun rationnel d'une somme, du signe du plus haut terme.
pub fn contenu(l: &[E]) -> Q {
    let mut g: Option<Q> = None;
    for e in l { let (k, _) = e.coef(); let N(k) = k else { return Q::ent(1) }; g = Some(match g { None => k.abs(), Some(g) => Q { n: g.n.pgcd(&k.n), d: g.d.fois(&k.d).divise(&g.d.pgcd(&k.d)).0 } }); }
    let g = g.unwrap_or(Q::ent(1));
    if l.iter().max_by(|a, b| ordre(&a.coef().1, &b.coef().1)).is_some_and(|e| matches!(e.coef().0, N(k) if k.negatif())) { g.oppose() } else { g }
}
fn radical(b: &Q, e: &Q) -> E {
    // b > 0. On sort ce qui est une puissance exacte et l'on chasse le radical du dénominateur : √(1/2) = √2/2.
    let q_ = e.d.en_i64().unwrap_or(1); let p = &e.n;
    let k = N(Q { n: p.clone(), d: Ent::from(1) }).entier().unwrap_or(0);
    if k.abs() > 60 || q_ > 60 || b.n.bits() * k.unsigned_abs() as usize > 4000 { return Pui(Rc::new((N(b.clone()), N(e.clone())))); }
    let c = b.puissance(k); // b^p, puis racine q-ième
    let c = Q::new(c.n.fois(&c.d.puissance(q_ as u32 - 1)), Ent::from(1)); let d = b.puissance(k).d;
    let (mut dehors, mut f) = (Q::new(Ent::from(1), d), vec![]);
    for (x, k) in facteurs(&c.n) { let r = x.racine(q_ as u32); if x.bits() > 40 && r.puissance(q_ as u32) == x { dehors = dehors.fois(&Q { n: r.puissance(k), d: Ent::from(1) }); continue; }
        dehors = dehors.fois(&Q { n: x.puissance(k / q_ as u32), d: Ent::from(1) }); if k % q_ as u32 > 0 { f.push((x, k % q_ as u32)); } }
    if f.is_empty() { return N(dehors); }
    // ⁶√4 = ∛2 : indice le plus petit possible.
    let g = f.iter().fold(q_, |g, (_, k)| { let (mut a, mut b) = (g, i64::from(*k)); while b > 0 { (a, b) = (b, a % b); } a });
    let dedans = f.iter().fold(Ent::from(1), |s, (x, k)| s.fois(&x.puissance(k / g as u32)));
    let r = Pui(Rc::new((N(Q { n: dedans, d: Ent::from(1) }), N(Q::frac(1, q_ / g)))));
    if dehors.est_un() { r } else { Pro(Rc::new(vec![N(dehors), r])) }
}
pub fn puissance(b: &E, e: &E) -> E {
    if let N(k) = e { if k.est_zero() { return n(1); } if k.est_un() { return b.clone(); } }
    let brute = || Pui(Rc::new((b.clone(), e.clone())));
    match (b, e) {
        (R(x), _) if e.constante() && !e.complexe() => { let p = e.evalue(&|_| None); return R(if *x < 0.0 { E::Pui(Rc::new((b.clone(), e.clone()))).evalue(&|_| None) } else { x.powf(p) }); }
        (N(x), R(p)) => return R(x.en_f64().powf(*p)),
        (Inf(s), N(k)) => return if k.negatif() { n(0) } else if *s { Inf(true) } else if k.est_entier() { Inf(k.n.pair()) } else { R(f64::NAN) },
        (Exp, Inf(s)) => return if *s { Inf(true) } else { n(0) },
        (N(x), Inf(s)) if *x > Q::ent(1) => return if *s { Inf(true) } else { n(0) },
        (N(x), Inf(s)) if !x.negatif() && *x < Q::ent(1) => return if *s { n(0) } else { Inf(true) },
        (Inf(true), Inf(s)) => return if *s { Inf(true) } else { n(0) },
        (_, Inf(_)) => return R(f64::NAN),
        (N(x), _) if x.est_un() => return n(1),
        (N(x), N(k)) if x.est_zero() => return if k.negatif() { R(f64::NAN) } else { n(0) },
        (N(x), N(k)) => {
            if let Some(p) = k.en_i64() { if (x.n.bits().max(x.d.bits()) as u64).saturating_mul(p.unsigned_abs()) < 60_000 { return N(x.puissance(p)); } return brute(); }
            if x.negatif() {
                if k.d.pair() { if k.d == Ent::from(2) && let Some(p) = k.n.en_i64() { return produit(vec![puissance(&I, &n(p)), puissance(&N(x.oppose()), e)]); } return brute(); }
                let r = radical(&x.oppose(), k); return if k.n.pair() { r } else { produit(vec![n(-1), r]) };
            }
            return radical(x, k);
        }
        (I, N(k)) => if let Some(p) = k.en_i64() { return [n(1), I, n(-1), produit(vec![n(-1), I])][p.rem_euclid(4) as usize].clone(); },
        (Exp, _) => {
            // e^(k ln u) = u^k, et e^(iπq) dès que ses coordonnées sont connues.
            let t = e.termes(); let (mut p, mut r) = (vec![], vec![]);
            for x in &t {
                let l = x.facteurs();
                if let Some(i) = l.iter().position(|y| matches!(y, F(Nom::Ln, _))) && !x.complexe() { let F(_, u) = &l[i] else { unreachable!() }; let mut k = l.clone(); k.remove(i); let k = produit(k); if k.constante() || !k.numerique() { p.push(puissance(u, &k)); continue; } }
                if l.contains(&I) { let a = produit(l.iter().filter(|y| **y != I).cloned().collect()); let (k, z) = a.coef(); if z == Pi && k.rationnel().is_some() { let (c, s) = (fonction(Nom::Cos, &a), fonction(Nom::Sin, &a)); if !matches!(c, F(..)) && !matches!(s, F(..)) && !c.a(&|e| matches!(e, F(..))) { p.push(plus(&c, &fois(&I, &s))); continue; } } }
                r.push(x.clone());
            }
            if p.is_empty() { return brute(); }
            if !r.is_empty() { p.push(exp(&somme(r))); }
            return produit(p);
        }
        _ => {}
    }
    // 9^x = 3^(2x), (1/2)^x = 2^(−x) : une seule base pour des puissances comparables.
    if let N(x) = b && !e.numerique() && !x.negatif() {
        if x.n.est_un() && !x.est_un() { return puissance(&N(x.inverse()), &oppose(e)); }
        if x.est_entier() { let g = facteurs(&x.n).iter().fold(0u32, |g, (_, k)| { let (mut a, mut b) = (g, *k); while b > 0 { (a, b) = (b, a % b); } a }); if g > 1 { return puissance(&N(Q { n: x.n.racine(g), d: Ent::from(1) }), &fois(&n(i64::from(g)), e)); } }
    }
    let k = e.rationnel();
    match b {
        Pro(l) if k.is_some_and(Q::est_entier) => return produit(l.iter().map(|x| puissance(x, e)).collect()),
        Pro(l) if k.is_some() => {
            // Seuls les facteurs dont le signe est sûr sortent d'une racine.
            let (mut d, mut r, impair) = (vec![], vec![], k.is_some_and(|k| !k.d.pair()));
            for x in l.iter() { let s = x.positif() && !matches!(x, Pui(p) if matches!(&p.1, N(q) if q.est_entier() && q.n.pair()) && !p.0.positif() && false); if s { d.push(puissance(x, e)); } else if let N(q) = x && (impair || !q.oppose().est_un()) { d.push(puissance(&N(q.oppose()), e)); if impair { if !k.unwrap().n.pair() { d.push(n(-1)); } } else { r.push(n(-1)); } } else { r.push(x.clone()); } }
            if d.is_empty() || r.is_empty() && d.is_empty() { return brute(); }
            if !r.is_empty() { let m = produit(r); d.push(if m == *b { brute() } else { puissance(&m, e) }); }
            return produit(d);
        }
        Pui(p) => {
            if k.is_some_and(Q::est_entier) { return puissance(&p.0, &fois(&p.1, e)); }
            if p.0 == Exp || p.0.positif() { return puissance(&p.0, &fois(&p.1, e)); }
            if let (N(a), Some(k)) = (&p.1, k) {
                let z = a.fois(k);
                if a.est_entier() && a.n.pair() { return if z.est_entier() && z.n.pair() { puissance(&p.0, &N(z)) } else { puissance(&fonction(Nom::Abs, &p.0), &N(z)) }; }
                return puissance(&p.0, &N(z));
            }
        }
        Som(l) if k.is_some() => {
            let k = k.unwrap(); let c = contenu(l);
            let c = if k.est_entier() || !k.d.pair() { c } else { c.abs() };
            // Sous une racine carrée, seul un carré parfait sort : √(4x+4) = 2√(x+1), mais √(2x+2) reste entier.
            let c = if k.est_entier() { c } else { let m = k.d.en_i64().unwrap_or(1) as u32; let f = |x: &Ent| facteurs(x).into_iter().fold(Ent::from(1), |s, (p, j)| s.fois(&p.puissance(j / m * m))); let s = Q::new(f(&c.n), f(&c.d)); if c.negatif() && !k.d.pair() { s.oppose() } else { s } };
            if !c.est_un() { let i = N(c.inverse()); let m = somme(l.iter().map(|x| fois(&i, x)).collect()); return produit(vec![puissance(&N(c), e), Pui(Rc::new((m, e.clone())))]); }
        }
        F(Nom::Abs, u) if k.is_some_and(|k| k.est_entier() && k.n.pair()) => return puissance(u, e),
        _ => {}
    }
    brute()
}

/* ---------- fonctions ---------- */
/// cos(rπ), pour r multiple de 1/12 ou de 1/5 : null sinon.
fn cos_exact(r: &Q) -> Option<E> {
    let r = r.moins(&Q::new(r.fois(&Q::frac(1, 2)).partie_entiere().fois(&Ent::from(2)), Ent::from(1))); // dans [0, 2[
    let r = if r > Q::ent(1) { Q::ent(2).moins(&r) } else { r };
    let (r, s) = if r > Q::frac(1, 2) { (Q::ent(1).moins(&r), -1) } else { (r, 1) };
    let rc = |k: i64| racine(&n(k));
    let c = match (r.n.en_i64()?, r.d.en_i64()?) { (0, _) => n(1), (1, 2) => n(0), (1, 3) => q(1, 2), (1, 4) => fois(&q(1, 2), &rc(2)), (1, 6) => fois(&q(1, 2), &rc(3)), (1, 12) => fois(&q(1, 4), &plus(&rc(6), &rc(2))), (5, 12) => fois(&q(1, 4), &moins(&rc(6), &rc(2))), (1, 5) => fois(&q(1, 4), &plus(&n(1), &rc(5))), (2, 5) => fois(&q(1, 4), &plus(&n(-1), &rc(5))), _ => return None };
    Some(if s < 0 { oppose(&c) } else { c })
}
/// L'angle rπ (0 ≤ r ≤ 1) dont c est le cosinus.
fn arc_exact(c: &E) -> Option<Q> { [(0, 1), (1, 6), (1, 4), (1, 3), (1, 2), (2, 3), (3, 4), (5, 6), (1, 1), (1, 12), (5, 12), (7, 12), (11, 12), (1, 5), (2, 5), (3, 5), (4, 5)].into_iter().map(|(a, b)| Q::frac(a, b)).find(|r| cos_exact(r).as_ref() == Some(c)) }
fn signe_devant(u: &E) -> bool { match u { Som(l) => contenu(l).negatif(), e => matches!(e.coef().0, N(k) if k.negatif()) || matches!(e.coef().0, R(x) if x < 0.0) } }

pub fn fonction(f: Nom, u: &E) -> E {
    let brute = |u: &E| F(f, Rc::new(u.clone()));
    if let R(x) = u { return R(f.evalue(*x)); }
    if let Inf(s) = u {
        let demi = fois(&q(1, 2), &Pi);
        return match f { Nom::Ln if *s => Inf(true), Nom::Abs => Inf(true), Nom::Atan => if *s { demi } else { oppose(&demi) }, Nom::Tanh | Nom::Signe => n(if *s { 1 } else { -1 }), Nom::Sinh => Inf(*s), Nom::Cosh => Inf(true), _ => R(f64::NAN) };
    }
    let impaire = matches!(f, Nom::Sin | Nom::Tan | Nom::Asin | Nom::Atan | Nom::Sinh | Nom::Tanh | Nom::Signe);
    if signe_devant(u) { if impaire { return oppose(&fonction(f, &oppose(u))); } if matches!(f, Nom::Cos | Nom::Cosh | Nom::Abs) { return fonction(f, &oppose(u)); } }
    match f {
        Nom::Sin | Nom::Cos | Nom::Tan => {
            let mut p = Q::ent(0); let reste: Vec<E> = u.termes().into_iter().filter(|t| { let (k, r) = t.coef(); if r == Pi && let N(k) = k { p = p.plus(&k); false } else { true } }).collect();
            if reste.is_empty() {
                if u.est_zero() { return n(i64::from(f == Nom::Cos)); }
                let (c, s) = (cos_exact(&p), cos_exact(&Q::frac(1, 2).moins(&p)));
                match f { Nom::Cos => if let Some(c) = c { return c; }, Nom::Sin => if let Some(s) = s { return s; }, _ => if let (Some(c), Some(s)) = (c, s) { return if c.est_zero() { R(f64::NAN) } else { crate::forme::simplifie(&sur(&s, &c)) }; } }
            } else if p.fois(&Q::ent(2)).est_entier() && !p.est_zero() {
                // Un quart de tour échange sinus et cosinus.
                let w = somme(reste); let t = p.fois(&Q::ent(2)).en_i64().unwrap_or(0).rem_euclid(4);
                return match (f, t) { (Nom::Tan, 0 | 2) => fonction(f, &w), (Nom::Tan, _) => oppose(&inverse(&fonction(f, &w))), (Nom::Sin, 0) | (Nom::Cos, 0) => fonction(f, &w), (_, 2) => oppose(&fonction(f, &w)), (Nom::Sin, 1) => fonction(Nom::Cos, &w), (Nom::Sin, _) => oppose(&fonction(Nom::Cos, &w)), (_, 1) => oppose(&fonction(Nom::Sin, &w)), _ => fonction(Nom::Sin, &w) };
            }
            if let F(g, w) = u { match (f, g) { (Nom::Sin, Nom::Asin) | (Nom::Cos, Nom::Acos) | (Nom::Tan, Nom::Atan) => return (**w).clone(), (Nom::Cos, Nom::Asin) | (Nom::Sin, Nom::Acos) => return racine(&moins(&n(1), &carre(w))), _ => {} } }
        }
        Nom::Acos => if u.constante() && let Some(r) = arc_exact(u) { return produit(vec![N(r), Pi]); },
        Nom::Asin => if u.constante() && let Some(r) = arc_exact(u) { return produit(vec![N(Q::frac(1, 2).moins(&r)), Pi]); },
        Nom::Atan => { if u.est_zero() { return n(0); } if u.constante() { let t3 = racine(&n(3)); for (t, a, b) in [(n(1), 1, 4), (t3.clone(), 1, 3), (fois(&q(1, 3), &t3), 1, 6), (moins(&n(2), &t3), 1, 12), (plus(&n(2), &t3), 5, 12), (moins(&racine(&n(2)), &n(1)), 1, 8)] { if *u == t { return produit(vec![q(a, b), Pi]); } } } }
        Nom::Sinh | Nom::Tanh => if u.est_zero() { return n(0); },
        Nom::Cosh => if u.est_zero() { return n(1); },
        Nom::Ln => match u {
            Exp => return n(1),
            Pui(p) if p.0 == Exp && !p.1.complexe() => return p.1.clone(),
            Pui(p) if p.0.positif() || matches!(&p.1, N(q) if !q.est_entier()) => return fois(&p.1, &fonction(f, &p.0)),
            N(x) => {
                if x.est_un() { return n(0); } if x.est_zero() { return Inf(false); }
                if x.negatif() { return brute(u); }
                if !x.est_entier() { return moins(&fonction(f, &N(Q { n: x.n.clone(), d: Ent::from(1) })), &fonction(f, &N(Q { n: x.d.clone(), d: Ent::from(1) }))); }
                let l = facteurs(&x.n); let g = l.iter().fold(0u32, |g, (_, k)| { let (mut a, mut b) = (g, *k); while b > 0 { (a, b) = (b, a % b); } a });
                if g > 1 { return fois(&n(i64::from(g)), &brute(&N(Q { n: x.n.racine(g), d: Ent::from(1) }))); }
            }
            Pro(l) if l.iter().any(|x| matches!(x, Exp) || matches!(x, Pui(p) if p.0 == Exp)) || u.constante() && l.iter().all(E::positif) => return somme(l.iter().map(|x| fonction(f, x)).collect()),
            _ => {}
        },
        Nom::Abs => {
            if u.positif() { return u.clone(); }
            if u.constante() && !u.complexe() && let Some(s) = u.signe() { return if s < 0 { oppose(u) } else { u.clone() }; }
            let (k, r) = u.coef(); if !k.est_un() { return fois(&k, &fonction(f, &r)); }
            if u.constante() && u.complexe() { let u = crate::forme::developpe(u); let (mut a, mut b) = (vec![], vec![]); for t in u.termes() { let l = t.facteurs(); if l.contains(&I) { b.push(produit(l.into_iter().filter(|x| *x != I).collect())); } else { a.push(t); } } return racine(&crate::forme::developpe(&plus(&carre(&somme(a)), &carre(&somme(b))))); }
            if let Pro(l) = u { let (p, r): (Vec<E>, Vec<E>) = l.iter().cloned().partition(E::positif); if !p.is_empty() { return fois(&produit(p), &fonction(f, &produit(r))); } }
            if let Pui(p) = u && matches!(p.1, N(_)) { return puissance(&fonction(f, &p.0), &p.1); }
        }
        Nom::Signe => if let Some(s) = u.signe() { return n(i64::from(s)); },
        Nom::Entiere => if u.constante() { if let N(x) = u { return N(Q { n: x.partie_entiere(), d: Ent::from(1) }); } if let Some(x) = u.valeur() { return n(x.floor() as i64); } },
    }
    brute(u)
}

/* ---------- dérivée ---------- */
pub fn derive(e: &E, x: &str) -> E {
    if !e.contient(x) { return n(0); }
    match e {
        V(_) => n(1),
        Som(l) => somme(l.iter().map(|t| derive(t, x)).collect()),
        Pro(l) => somme((0..l.len()).filter(|i| l[*i].contient(x)).map(|i| produit(l.iter().enumerate().map(|(j, f)| if i == j { derive(f, x) } else { f.clone() }).collect())).collect()),
        Pui(p) => {
            let (b, k) = (&p.0, &p.1);
            if !k.contient(x) { return produit(vec![k.clone(), puissance(b, &moins(k, &n(1))), derive(b, x)]); }
            if !b.contient(x) { return produit(vec![e.clone(), fonction(Nom::Ln, b), derive(k, x)]); }
            fois(e, &plus(&fois(&derive(k, x), &fonction(Nom::Ln, b)), &produit(vec![k.clone(), derive(b, x), inverse(b)])))
        }
        F(f, u) => {
            let c = match f {
                Nom::Sin => fonction(Nom::Cos, u), Nom::Cos => oppose(&fonction(Nom::Sin, u)), Nom::Tan => plus(&n(1), &carre(e)),
                Nom::Asin => puissance(&moins(&n(1), &carre(u)), &q(-1, 2)), Nom::Acos => oppose(&puissance(&moins(&n(1), &carre(u)), &q(-1, 2))), Nom::Atan => inverse(&plus(&n(1), &carre(u))),
                Nom::Sinh => fonction(Nom::Cosh, u), Nom::Cosh => fonction(Nom::Sinh, u), Nom::Tanh => moins(&n(1), &carre(e)),
                Nom::Ln => inverse(u), Nom::Abs => fonction(Nom::Signe, u), Nom::Signe | Nom::Entiere => n(0),
            };
            fois(&c, &derive(u, x))
        }
        _ => n(0),
    }
}
