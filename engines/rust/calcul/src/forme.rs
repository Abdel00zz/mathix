//! Changer la forme d'une expression sans changer sa valeur : développer, factoriser, réduire, simplifier.
use crate::expr::*;
use crate::nombre::Q;
use crate::poly::{self, Fraction};
use std::rc::Rc;
use E::*;

pub fn developpe(e: &E) -> E {
    if !depense(2) { return e.clone(); }
    match e {
        Som(l) => somme(l.iter().map(developpe).collect()),
        Pro(l) => {
            let mut s = vec![n(1)];
            for f in l.iter() { let t = developpe(f).termes(); if t.is_empty() { return n(0); } if s.len() * t.len() > 4000 || !depense((s.len() * t.len()) as u32) { return e.clone(); } s = s.iter().flat_map(|a| t.iter().map(move |b| fois(a, b))).collect(); if t.len() > 1 { s = somme(s).termes(); } }
            let r = somme(s); if r.a(&|x| matches!(x, Pro(l) if l.iter().filter(|y| matches!(y, Som(_))).count() > 0)) && r != *e { developpe(&r) } else { r }
        }
        Pui(p) => {
            let (b, k) = (developpe(&p.0), if p.0 == Exp { developpe(&p.1) } else { p.1.clone() });
            if let (Som(_), Some(k)) = (&b, k.entier()) && (2..=40).contains(&k) { let mut r = b.clone(); for _ in 1..k { r = developpe(&Pro(Rc::new(vec![r, b.clone()]))); if epuise() { return e.clone(); } } return r; }
            puissance(&b, &k)
        }
        F(f, u) => fonction(*f, &developpe(u)),
        e => e.clone(),
    }
}
/// Met en facteur ce que tous les termes ont en commun : e^x + x e^x = (1 + x) e^x.
pub fn commun(e: &E) -> E {
    let Som(l) = e else { return e.clone() };
    let mut c: Vec<(E, Q)> = l[0].coef().1.facteurs().iter().filter_map(|f| { let (b, k) = f.base_exposant(); if b.numerique() { return None; } if b == Exp && !k.numerique() { return Some((f.clone(), Q::ent(1))); } Some((b, k.rationnel()?.clone())) }).collect();
    for t in &l[1..] { let f = t.coef().1.facteurs(); c = c.into_iter().filter_map(|(b, k)| { if f.contains(&b) { return Some((b, k.min(Q::ent(1)))); } let j = f.iter().find_map(|g| { let (x, j) = g.base_exposant(); (x == b).then(|| j.rationnel().cloned()).flatten() })?; Some((b, k.min(j))) }).collect(); }
    let q = contenu(l); let q = if q.negatif() && l.iter().any(|t| t.coef().0.signe() == Some(1)) { q.abs() } else { q };
    if c.is_empty() && q.est_un() { return e.clone(); }
    let mut d: Vec<E> = vec![N(q)]; d.extend(c.iter().map(|(b, k)| puissance(b, &N(k.clone())))); let d = produit(d);
    let i = inverse(&d); let r = somme(l.iter().map(|t| fois(t, &i)).collect());
    colle(&d, &r)
}
/// d × r, écrit tel quel : 2(x + 1) n'est pas redéveloppé.
pub fn colle(d: &E, r: &E) -> E { if d.est_un() { return r.clone(); } if r.est_un() { return d.clone(); } let mut f = d.facteurs(); f.extend(r.facteurs()); f.sort_by(ordre); Pro(Rc::new(f)) }

/// Chasse les racines carrées et i du dénominateur, par la quantité conjuguée.
fn rationalise(a: E, b: E) -> (E, E) {
    let (mut a, mut b) = (a, b);
    for _ in 0..4 {
        let mut c = None; b.parcourt(&mut |e| if c.is_none() && (*e == I || matches!(e, Pui(p) if matches!(p.0, N(_)) && p.1 == q(1, 2))) { c = Some(e.clone()); });
        let Some(c) = c else { break };
        let j = somme(b.termes().into_iter().map(|t| if t.facteurs().contains(&c) { oppose(&t) } else { t }).collect());
        let (x, y) = (developpe(&fois(&a, &j)), developpe(&fois(&b, &j))); if y.est_zero() || epuise() { break; }
        (a, b) = (x, y);
    }
    (a, b)
}
/// Une seule fraction, réduite.
pub fn fraction(e: &E) -> Option<(E, E)> {
    let f = Fraction::de(e)?; let (a, b) = (f.numerateur(), f.denominateur()); if epuise() { return None; }
    if b.a(&|x| *x == I || matches!(x, Pui(p) if matches!(p.0, N(_)) && p.1 == q(1, 2))) { let (a, b) = rationalise(a, b); let f = Fraction::de(&sur(&a, &b))?; let (x, y) = (f.numerateur(), f.denominateur()); return Some(if y.poids() < b.poids() { (x, y) } else { (a, b) }); }
    Some((a, b))
}
/// Facteurs d'un polynôme en une seule inconnue (x, e^x, sin x…), à coefficients rationnels.
fn facteurs_de(e: &E) -> E {
    if let Som(_) = e { let c = commun(e); if let Pro(l) = &c && matches!(l.iter().filter(|f| matches!(f, Som(_))).count(), 1) { let i = l.iter().position(|f| matches!(f, Som(_))).unwrap(); let r = facteurs_de(&l[i]); if r != l[i] { let mut l = (**l).clone(); l.remove(i); return colle(&Pro(Rc::new(l)), &r); } return c; } }
    let Some(f) = Fraction::de(e) else { return commun(e) };
    if f.gens.len() != 1 || !f.den.constant() { return deux_carres(e).unwrap_or_else(|| commun(e)); }
    let poly::M::P(v) = &f.num else { return e.clone() }; let p: poly::P = v.iter().map(|c| if let poly::M::C(q) = c { q.clone() } else { Q::ent(0) }).collect();
    let (c, l) = poly::factorise(&p); if l.len() < 2 && l.first().is_none_or(|x| x.1 == 1) { return commun(e); }
    let g = { let mut m = vec![Q::ent(0), Q::ent(1)]; m.truncate(2); Fraction::rend(&poly::M::P(m.into_iter().map(poly::M::C).collect()), &f.gens) };
    let r: Vec<E> = l.iter().map(|(p, k)| puissance(&poly::en_expr(p, &g), &n(i64::from(*k)))).collect();
    let mut r: Vec<E> = r.into_iter().flat_map(|x| x.facteurs()).collect(); r.sort_by(ordre); if !c.est_un() { r.insert(0, N(c)); }
    if r.len() == 1 { r.pop().unwrap() } else { Pro(Rc::new(r)) }
}
/// a² − b² = (a − b)(a + b) et a² ± 2ab + b², quand il y a plusieurs lettres.
fn deux_carres(e: &E) -> Option<E> {
    let t = e.termes(); let r = |x: &E| -> Option<E> { let y = racine(x); (!y.a(&|z| matches!(z, Pui(p) if matches!(&p.1, N(q) if !q.est_entier())))).then(|| if let F(Nom::Abs, u) = &y { (**u).clone() } else { y.change(&F(Nom::Abs, Rc::new(n(0))), &n(0)) }) };
    let sans = |x: E| -> E { let l: Vec<E> = x.facteurs().into_iter().map(|f| match &f { F(Nom::Abs, u) => (**u).clone(), Pui(p) => if let F(Nom::Abs, u) = &p.0 { puissance(u, &p.1) } else { f }, _ => f }).collect(); produit(l) };
    if t.len() == 2 { let (p, m) = if t[0].coef().0.signe()? > 0 && t[1].coef().0.signe()? < 0 { (&t[0], &t[1]) } else if t[1].coef().0.signe()? > 0 && t[0].coef().0.signe()? < 0 { (&t[1], &t[0]) } else { return None }; let (a, b) = (sans(r(p)?), sans(r(&oppose(m))?)); return Some(Pro(Rc::new(vec![moins(&a, &b), plus(&a, &b)]))); }
    if t.len() == 3 { for i in 0..3 { let (a, b) = (r(&t[(i + 1) % 3]), r(&t[(i + 2) % 3])); if let (Some(a), Some(b)) = (a, b) { let (a, b) = (sans(a), sans(b)); let d = produit(vec![n(2), a.clone(), b.clone()]); if d == t[i] { return Some(carre(&plus(&a, &b))); } if d == oppose(&t[i]) { return Some(carre(&moins(&a, &b))); } } } }
    None
}
pub fn factorise(e: &E) -> E { borne(400_000, || factorise_(e)) }
fn factorise_(e: &E) -> E {
    let Some((a, b)) = fraction(e) else { return commun(e) };
    let (x, y) = (facteurs_de(&a), facteurs_de(&b));
    if b.est_un() { x } else { let y: Vec<E> = y.facteurs().iter().map(inverse).collect(); colle(&x, &Pro(Rc::new(if y.len() == 1 { return colle(&x, &y[0]) } else { y }))) }
}

/// Échange sin² contre 1 − cos² (ou l'inverse).
fn echange(e: &E, de: Nom, vers: Nom) -> E {
    match e {
        Som(l) => somme(l.iter().map(|x| echange(x, de, vers)).collect()), Pro(l) => produit(l.iter().map(|x| echange(x, de, vers)).collect()),
        Pui(p) => if let (F(f, u), Some(k)) = (&p.0, p.1.entier()) && *f == de && k >= 2 { fois(&puissance(&moins(&n(1), &carre(&F(vers, u.clone()))), &n(k / 2)), &puissance(&p.0, &n(k % 2))) } else { puissance(&echange(&p.0, de, vers), &p.1) },
        e => e.clone(),
    }
}
/// tan u devient sin u / cos u ; tanh de même.
pub fn sans_tan(e: &E) -> E {
    match e { Som(l) => somme(l.iter().map(sans_tan).collect()), Pro(l) => produit(l.iter().map(sans_tan).collect()), Pui(p) => puissance(&sans_tan(&p.0), &sans_tan(&p.1)),
        F(f, u) => { let u = sans_tan(u); match f { Nom::Tan => sur(&fonction(Nom::Sin, &u), &fonction(Nom::Cos, &u)), Nom::Tanh => sur(&fonction(Nom::Sinh, &u), &fonction(Nom::Cosh, &u)), f => fonction(*f, &u) } } e => e.clone() }
}
/// Regroupe : 2 sin u cos u = sin 2u, cos²u − sin²u = cos 2u, sin u / cos u = tan u, ln a + ln b = ln ab.
fn regroupe(e: &E) -> E {
    match e {
        Som(l) => {
            let l: Vec<E> = l.iter().map(regroupe).collect();
            for (i, a) in l.iter().enumerate() { for (j, b) in l.iter().enumerate() { let ((k, x), (m, y)) = (a.coef(), b.coef());
                if let (Pui(p), Pui(r)) = (&x, &y) && p.1 == n(2) && r.1 == n(2) && let (F(Nom::Cos, u), F(Nom::Sin, w)) = (&p.0, &r.0) && u == w && k == oppose(&m) { let mut r: Vec<E> = l.iter().enumerate().filter(|z| z.0 != i && z.0 != j).map(|z| z.1.clone()).collect(); r.push(fois(&k, &fonction(Nom::Cos, &fois(&n(2), u)))); return regroupe(&somme(r)); }
                // 1 − 2 sin²u = cos 2u ; 2 cos²u − 1 = cos 2u.
                if let (N(c), Pui(p)) = (a, &y) && p.1 == n(2) && let F(f, u) = &p.0 && matches!(f, Nom::Cos | Nom::Sin) && m == N(c.fois(&Q::ent(-2))) { let mut r: Vec<E> = l.iter().enumerate().filter(|z| z.0 != i && z.0 != j).map(|z| z.1.clone()).collect(); let s = if *f == Nom::Sin { a.clone() } else { oppose(a) }; r.push(fois(&s, &fonction(Nom::Cos, &fois(&n(2), u)))); return regroupe(&somme(r)); }
            } }
            somme(l)
        }
        Pro(l) => {
            let l: Vec<E> = l.iter().map(regroupe).collect();
            for (i, a) in l.iter().enumerate() { let (x, k) = a.base_exposant(); if let F(Nom::Sin, u) = &x { for (j, b) in l.iter().enumerate() { let (y, m) = b.base_exposant(); if let F(Nom::Cos, w) = &y && u == w {
                let reste = |v: E| { let mut r: Vec<E> = l.iter().enumerate().filter(|z| z.0 != i && z.0 != j).map(|z| z.1.clone()).collect(); r.push(v); regroupe(&produit(r)) };
                if k == m && k.entier().is_some_and(|k| k != 0) { return reste(puissance(&fois(&q(1, 2), &fonction(Nom::Sin, &fois(&n(2), u))), &k)); }
                if k == oppose(&m) && k.entier().is_some_and(|k| k > 0) { return reste(puissance(&fonction(Nom::Tan, u), &k)); }
            } } } }
            produit(l)
        }
        Pui(p) => puissance(&regroupe(&p.0), &regroupe(&p.1)), F(f, u) => fonction(*f, &regroupe(u)), e => e.clone(),
    }
}
/// ln a − ln b = ln(a/b), pour des constantes ou des termes simples.
pub fn reunit_ln(e: &E) -> E {
    let t = e.termes(); let (mut l, mut r) = (vec![], vec![]);
    for x in t { let (k, y) = x.coef(); if let (N(q), F(Nom::Ln, u)) = (&k, &y) && q.est_entier() && q.abs() < Q::ent(12) { l.push(puissance(u, &k)); } else { r.push(x); } }
    if l.len() < 2 { return e.clone(); }
    r.push(F(Nom::Ln, Rc::new(produit(l)))); somme(r)
}
/// ln 6 = ln 2 + ln 3 : les logarithmes d'entiers, ramenés aux nombres premiers.
fn ln_premiers(e: &E) -> E {
    match e { Som(l) => somme(l.iter().map(ln_premiers).collect()), Pro(l) => produit(l.iter().map(ln_premiers).collect()), Pui(p) => puissance(&ln_premiers(&p.0), &ln_premiers(&p.1)),
        F(Nom::Ln, u) => match &**u { N(q) if q.est_entier() && !q.negatif() => somme(crate::nombre::facteurs(&q.n).into_iter().map(|(p, k)| fois(&n(i64::from(k)), &fonction(Nom::Ln, &N(Q { n: p, d: crate::nombre::Ent::from(1) })))).collect()), _ => e.clone() }, e => e.clone() }
}
fn dedans(e: &E) -> E { match e { Som(l) => somme(l.iter().map(dedans).collect()), Pro(l) => produit(l.iter().map(dedans).collect()), Pui(p) => { let (b, k) = (dedans(&p.0), dedans(&p.1)); let k = if k.numerique() { k } else { court(&k) }; let b = if matches!(k, N(ref q) if !q.est_entier()) { court(&b) } else { b }; puissance(&b, &k) } F(f, u) => fonction(*f, &court(u)), e => e.clone() } }
fn court(e: &E) -> E {
    if epuise() || matches!(e, N(_) | V(_) | Pi | Exp | I | R(_)) { return e.clone(); }
    let e = dedans(e); let mut m = e.clone();
    let mut essaie = |x: E| if !epuise() && !x.indefini() && x.poids() < m.poids() { m = x; };
    let d = developpe(&e); let trig = d.a(&|x| matches!(x, F(Nom::Sin | Nom::Cos | Nom::Tan, _)));
    let mut l = vec![d.clone()];
    if d.a(&|x| matches!(x, F(Nom::Ln, u) if matches!(**u, N(_)))) { let p = ln_premiers(&d); if p != d { l.push(developpe(&p)); } }
    if trig { let s = sans_tan(&d); if s != d { l.push(developpe(&s)); } for (a, b) in [(Nom::Sin, Nom::Cos), (Nom::Cos, Nom::Sin)] { l.push(developpe(&echange(&s, a, b))); } if d.poids() < 120 { l.push(somme(d.termes().iter().map(crate::integre::linearise).collect())); } }
    for x in &l {
        essaie(x.clone()); essaie(commun(x)); if trig { essaie(regroupe(x)); }
        if let Some((a, b)) = fraction(x) {
            let f = sur(&a, &b); essaie(f.clone()); if trig { essaie(regroupe(&f)); }
            let (fa, fb) = (facteurs_de(&a), facteurs_de(&b)); essaie(sur(&a, &fb)); let f = if b.est_un() { fa } else { sur(&fa, &fb) }; if trig { essaie(regroupe(&f)); } essaie(f);
        }
    }
    m
}
/// La plus courte des formes égales essayées.
pub fn simplifie(e: &E) -> E { borne(300_000, || { let r = court(e); let s = court(&r); if s.poids() < r.poids() { s } else { r } }) }
/// Simplifie à moindre coût, au milieu d'un calcul.
pub fn reduis(e: &E) -> E { let d = developpe(e); if d.numerique() || d.est_zero() { return d; } match fraction(&d) { Some((a, b)) => { let f = sur(&a, &b); if f.poids() < d.poids() { f } else { d } } None => d } }

/// Les deux expressions ont-elles la même valeur ? Comparées en huit points, à 10⁻⁸ près.
pub fn pareil(a: &E, b: &E) -> bool {
    if a.infini() || b.infini() { return a == b; }
    let mut v = a.variables(); for x in b.variables() { if !v.contains(&x) { v.push(x); } }
    let (mut bons, mut vus) = (0, 0);
    for k in 0..40u32 {
        let env = |s: &str| v.iter().position(|x| &**x == s).map(|i| { let t = (f64::from(k) * 0.754_877_666 + i as f64 * 0.569_840_29 + 0.137).fract(); if k % 2 == 0 { 0.1 + 2.4 * t } else { -3.0 + 7.0 * t } });
        let (x, y) = (a.evalue(&env), b.evalue(&env)); if !x.is_finite() || !y.is_finite() { if v.is_empty() { let (x, y) = (a.evalue_c(&env), b.evalue_c(&env)); return (x.0 - y.0).hypot(x.1 - y.1) <= 1e-8 * (1.0 + x.0.hypot(x.1)); } continue; }
        vus += 1; if (x - y).abs() <= 1e-8 * (1.0 + x.abs().max(y.abs())) { bons += 1; } if v.is_empty() || vus == 8 { break; }
    }
    vus > 0 && bons == vus
}
