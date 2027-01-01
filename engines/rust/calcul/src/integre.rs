//! Primitives et intégrales. Une primitive n'est rendue que si sa dérivée redonne bien la fonction.
use crate::expr::*;
use crate::forme::{developpe, pareil, simplifie};
use crate::nombre::{Ent, Q};
use crate::poly::{self, Fraction, M};
use E::*;

fn lineaire(u: &E, x: &str) -> Option<(E, E)> { let c = poly::coefficients(u, x)?; (c.len() == 2).then(|| (c[1].clone(), c[0].clone())) }
fn lnabs(u: &E) -> E { fonction(Nom::Ln, &fonction(Nom::Abs, u)) }
fn demi(e: &E) -> E { fois(&q(1, 2), e) }

pub fn primitive(e: &E, x: &str) -> Option<E> {
    let f = borne(6_000_000, || prim(e, x, 0).or_else(|| { let s = simplifie(e); if s == *e { None } else { prim(&s, x, 0) } }))?;
    let f = belle(&f, x);
    pareil(&derive(&f, x), e).then_some(f)
}
/// Forme courte, sans constante inutile.
fn belle(f: &E, x: &str) -> E { let s = simplifie(f); let s = if s.poids() < f.poids() { s } else { f.clone() }; somme(s.termes().into_iter().filter(|t| t.contient(x)).collect()) }

fn table(e: &E, x: &str) -> Option<E> {
    let i = |a: &E, r: E| Some(sur(&r, a));
    match e {
        V(_) => Some(demi(&carre(e))),
        Pui(p) if !p.1.contient(x) => {
            if let F(f, u) = &p.0 && let Some((a, _)) = lineaire(u, x) {
                match (f, p.1.entier()) { (Nom::Cos, Some(-2)) => return i(&a, fonction(Nom::Tan, u)), (Nom::Sin, Some(-2)) => return i(&a, oppose(&inverse(&fonction(Nom::Tan, u)))), (Nom::Tan, Some(2)) => return Some(moins(&sur(&fonction(Nom::Tan, u), &a), &v(x))), (Nom::Cos, Some(-1)) => return i(&a, lnabs(&plus(&fonction(Nom::Tan, u), &inverse(&fonction(Nom::Cos, u))))), (Nom::Sin, Some(-1)) => return i(&a, lnabs(&fonction(Nom::Tan, &demi(u)))), (Nom::Tan, Some(-1)) => return i(&a, lnabs(&fonction(Nom::Sin, u))), (Nom::Cosh, Some(-2)) => return i(&a, fonction(Nom::Tanh, u)), _ => {} }
            }
            let (a, _) = lineaire(&p.0, x)?; let k = plus(&p.1, &n(1)); if k.est_zero() { return i(&a, lnabs(&p.0)); } i(&a, sur(&puissance(&p.0, &k), &k))
        }
        Pui(p) if !p.0.contient(x) => { let (a, _) = lineaire(&p.1, x)?; i(&a, sur(e, &fonction(Nom::Ln, &p.0))) }
        F(f, u) => {
            let (a, _) = lineaire(u, x)?; let g = |f: Nom| fonction(f, u); let u = &**u;
            i(&a, match f { Nom::Sin => oppose(&g(Nom::Cos)), Nom::Cos => g(Nom::Sin), Nom::Tan => oppose(&lnabs(&g(Nom::Cos))), Nom::Sinh => g(Nom::Cosh), Nom::Cosh => g(Nom::Sinh), Nom::Tanh => fonction(Nom::Ln, &g(Nom::Cosh)), Nom::Ln => moins(&fois(u, e), u),
                Nom::Atan => moins(&fois(u, e), &demi(&fonction(Nom::Ln, &plus(&n(1), &carre(u))))), Nom::Asin => plus(&fois(u, e), &racine(&moins(&n(1), &carre(u)))), Nom::Acos => moins(&fois(u, e), &racine(&moins(&n(1), &carre(u)))), Nom::Abs => demi(&fois(u, e)), Nom::Signe => g(Nom::Abs), Nom::Entiere => return None })
        }
        _ => None,
    }
}
fn prim(e: &E, x: &str, p: u32) -> Option<E> {
    if p > 7 || !depense(100) { return None; }
    if !e.contient(x) { return Some(fois(e, &v(x))); }
    if let Som(l) = e { return l.iter().map(|t| prim(t, x, p)).collect::<Option<Vec<_>>>().map(somme).or_else(|| ensemble(e, x, p)); }
    if let Pro(l) = e { let (c, r): (Vec<E>, Vec<E>) = l.iter().cloned().partition(|f| !f.contient(x)); if !c.is_empty() { return Some(developpe(&fois(&produit(c), &prim(&produit(r), x, p)?))); } }
    if let Some(r) = table(e, x) { return Some(r); }
    ensemble(e, x, p)
}
fn ensemble(e: &E, x: &str, p: u32) -> Option<E> {
    rationnelle(e, x).or_else(|| quadratique(e, x)).or_else(|| substitue(e, x, p)).or_else(|| parties(e, x, p)).or_else(|| trigo(e, x, p)).or_else(|| radicaux(e, x, p))
        .or_else(|| { let d = developpe(e); if d != *e && matches!(d, Som(_)) { prim(&d, x, p + 1) } else { None } })
}

/* ---------- fractions rationnelles ---------- */
/// (Ax + B)/(ax² + bx + c), avec des coefficients exacts quelconques.
fn second(aa: &E, bb: &E, a: &E, b: &E, c: &E, x: &str) -> Option<E> {
    let t = v(x); let f = somme(vec![fois(a, &carre(&t)), fois(b, &t), c.clone()]); let d = developpe(&moins(&carre(b), &produit(vec![n(4), a.clone(), c.clone()])));
    let l = plus(&produit(vec![n(2), a.clone(), t]), b); let r = simplifie(&moins(bb, &sur(&fois(aa, b), &fois(&n(2), a)))); let tete = produit(vec![aa.clone(), inverse(&fois(&n(2), a)), if d.signe() == Some(-1) && a.signe() == Some(1) { fonction(Nom::Ln, &f) } else { lnabs(&f) }]);
    if r.est_zero() { return Some(tete); }
    let g = if d.est_zero() { oppose(&sur(&fois(&n(2), &r), &l)) } else if d.signe() == Some(1) || d.signe().is_none() && d.positif() { let s = racine(&d); let z = |s: &E| moins(&v(x), &simplifie(&sur(&moins(s, b), &fois(&n(2), a)))); produit(vec![r, inverse(&s), lnabs(&sur(&z(&s), &z(&oppose(&s))))]) }
        else if d.signe() == Some(-1) || oppose(&d).positif() { let s = racine(&oppose(&d)); let s = if let Pro(_) | F(..) = &s { sans_abs(&s) } else { s }; produit(vec![n(2), r, inverse(&s), fonction(Nom::Atan, &simplifie(&sur(&l, &s)))]) } else { return None };
    Some(plus(&tete, &g))
}
fn sans_abs(e: &E) -> E { produit(e.facteurs().into_iter().map(|f| if let F(Nom::Abs, u) = &f { (**u).clone() } else { f }).collect()) }
fn rationnelle(e: &E, x: &str) -> Option<E> {
    let f = Fraction::de(e)?;
    if f.gens.iter().any(|g| g.base != v(x) && g.base.contient(x) || !g.den.est_un()) { return None; }
    if f.gens.len() != 1 || f.gens[0].base != v(x) {
        let (a, b) = (poly::coefficients(&f.numerateur(), x)?, poly::coefficients(&f.denominateur(), x)?); if b.len() > 3 || a.len() > 2 || b.len() < 3 { return None; }
        return second(a.get(1).unwrap_or(&n(0)), a.first().unwrap_or(&n(0)), &b[2], &b[1], &b[0], x);
    }
    let l = |m: &M| -> poly::P { if let M::P(v) = m { v.iter().map(|c| if let M::C(q) = c { q.clone() } else { Q::ent(0) }).collect() } else { vec![] } };
    let (a, b) = (l(&f.num), l(&f.den)); let (ent, r) = poly::pdivise(&a, &b); let t = v(x);
    let mut s: Vec<E> = ent.iter().enumerate().map(|(i, c)| produit(vec![N(c.sur(&Q::ent(i as i64 + 1))), puissance(&t, &n(i as i64 + 1))])).collect();
    if r.is_empty() { return Some(somme(s)); } if b.len() > 13 { return None; }
    let (c0, fs) = poly::factorise(&b); if fs.iter().any(|f| f.0.len() > 3) { return None; }
    // Éléments simples : un système linéaire exact.
    let d = b.len() - 1; let mut col: Vec<poly::P> = vec![]; let mut qui = vec![];
    for (i, (f, k)) in fs.iter().enumerate() { for j in 1..=*k { let mut m = vec![c0.clone()]; for (i2, (g, k2)) in fs.iter().enumerate() { for _ in 0..if i2 == i { k2 - j } else { *k2 } { m = poly::pfois(&m, g); } } for z in 0..f.len() - 1 { let mut u = vec![Q::ent(0); z]; u.push(Q::ent(1)); col.push(poly::pfois(&m, &u)); qui.push((i, j, z)); } } }
    let mut m: Vec<Vec<Q>> = (0..d).map(|i| { let mut l: Vec<Q> = col.iter().map(|c| c.get(i).cloned().unwrap_or(Q::ent(0))).collect(); l.push(r.get(i).cloned().unwrap_or(Q::ent(0))); l }).collect();
    for i in 0..d { let p = (i..d).find(|p| !m[*p][i].est_zero())?; m.swap(i, p); let v = m[i][i].inverse(); for z in &mut m[i] { *z = z.fois(&v); } for j in 0..d { if j != i && !m[j][i].est_zero() { let k = m[j][i].clone(); for z in i..=d { let w = m[i][z].fois(&k); m[j][z] = m[j][z].moins(&w); } } } }
    let val = |i: usize, j: u32, z: usize| qui.iter().position(|q| *q == (i, j, z)).map_or(Q::ent(0), |c| m[c][d].clone());
    for (i, (f, k)) in fs.iter().enumerate() { let fe = poly::en_expr(f, &t); for j in 1..=*k {
        let (bb, aa) = (val(i, j, 0), if f.len() == 3 { val(i, j, 1) } else { Q::ent(0) }); if aa.est_zero() && bb.est_zero() { continue; }
        if f.len() == 2 { let u = N(bb.sur(&f[1])); s.push(if j == 1 { fois(&u, &lnabs(&fe)) } else { sur(&u, &fois(&n(1 - i64::from(j)), &puissance(&fe, &n(i64::from(j) - 1)))) }); continue; }
        let (a, b, c) = (&f[2], &f[1], &f[0]); let deux_a = a.fois(&Q::ent(2));
        // Au-delà de l'ordre 1 : formule de réduction.
        let (mut reste, mut j) = (bb.moins(&aa.fois(b).sur(&deux_a)), j);
        if j == 1 { s.push(second(&N(aa), &N(bb), &N(a.clone()), &N(b.clone()), &N(c.clone()), x)?); continue; }
        s.push(produit(vec![N(aa.sur(&deux_a)), puissance(&fe, &n(1 - i64::from(j))), q(1, 1 - i64::from(j))]));
        let l = plus(&fois(&N(deux_a.clone()), &t), &N(b.clone())); let dd = a.fois(c).fois(&Q::ent(4)).moins(&b.fois(b));
        while j > 1 { let k = Q::ent(i64::from(j) - 1).fois(&dd); s.push(produit(vec![N(reste.sur(&k)), l.clone(), puissance(&fe, &n(1 - i64::from(j)))])); reste = reste.fois(&Q::ent(2 * i64::from(j) - 3)).fois(&deux_a).sur(&k); j -= 1; }
        s.push(second(&n(0), &N(reste), &N(a.clone()), &N(b.clone()), &N(c.clone()), x)?);
    } }
    Some(somme(s))
}
/* ---------- racine d'un trinôme ---------- */
fn quadratique(e: &E, x: &str) -> Option<E> {
    let mut r = None; e.parcourt(&mut |t| if r.is_none() && let Pui(p) = t && matches!(&p.1, N(q) if q.d == Ent::from(2)) && p.0.contient(x) { r = Some(p.0.clone()); });
    let u = r?; let c = poly::coefficients(&u, x)?; if c.len() != 3 { return None; }
    let s = racine(&u); let (a, b, c) = (&c[2], &c[1], &c[0]); let g = a.signe()?;
    // e = P/√u avec P un polynôme de degré 2 au plus.
    let m = poly::coefficients(&crate::forme::reduis(&fois(e, &s)), x)?; if m.len() > 3 { return None; }
    let z = |i: usize| m.get(i).cloned().unwrap_or(n(0)); let l = plus(&produit(vec![n(2), a.clone(), v(x)]), b); let d = developpe(&moins(&carre(b), &produit(vec![n(4), a.clone(), c.clone()])));
    let k = if g < 0 { let w = racine(&d); produit(vec![inverse(&racine(&oppose(a))), fonction(Nom::Asin, &simplifie(&oppose(&sur(&l, &w))))]) } else { fois(&inverse(&racine(a)), &lnabs(&simplifie(&demi(&plus(&l, &produit(vec![n(2), racine(a), s.clone()])))))) };
    // ∫ (αx² + βx + γ)/√u = (px + q)√u + r ∫ 1/√u, par identification.
    let p = sur(&z(2), &fois(&n(2), a)); let q0 = sur(&moins(&z(1), &produit(vec![q(3, 2), b.clone(), p.clone()])), a); let r = moins(&moins(&z(0), &fois(&p, c)), &demi(&fois(&q0, b)));
    Some(plus(&fois(&plus(&fois(&p, &v(x)), &q0), &s), &fois(&simplifie(&r), &k)))
}
/* ---------- changement de variable ---------- */
fn substitue(e: &E, x: &str, p: u32) -> Option<E> {
    let mut l: Vec<E> = vec![]; let mut met = |t: &E| if t.contient(x) && *t != v(x) && !l.contains(t) && l.len() < 14 { l.push(t.clone()); };
    e.parcourt(&mut |t| match t { F(_, u) => { met(t); met(u); } Pui(k) => { if k.0 == Exp || !k.1.numerique() { met(t); met(&k.1); } else { met(&k.0); if matches!(k.0, V(_)) && k.1.entier().is_some_and(|m| m > 1 && m % 2 == 0) { met(t); } } } _ => {} });
    if let Pro(f) = e { for t in f.iter() { if let Som(_) = t { met(t); } } }
    let u = format!("u{p}");
    for t in &l {
        if *t == *e && matches!(t, Pui(_)) { continue; }
        let d = derive(t, x); if d.est_zero() || !depense(400) { continue; }
        let r = fois(e, &inverse(&d)); let essai = |r: &E| { let r = r.change(t, &v(&u)); (!r.contient(x)).then_some(r) };
        let r = essai(&r).or_else(|| borne(60_000, || essai(&simplifie(&r)))).or_else(|| { let (a, b) = borne(60_000, || crate::forme::fraction(&r))?; essai(&sur(&a, &b)) });
        if let Some(r) = r && r != e.change(&v(x), &v(&u)) && let Some(f) = prim(&r, &u, p + 1) { return Some(f.remplace(&u, t)); }
    }
    None
}
/// t = ⁿ√(ax + b), ou t = e^(ax) : l'intégrale devient une fraction rationnelle.
fn radicaux(e: &E, x: &str, p: u32) -> Option<E> {
    let u = format!("u{p}"); let (mut r, mut k): (Option<(E, Ent)>, Vec<E>) = (None, vec![]);
    e.parcourt(&mut |t| if let Pui(w) = t { if let N(q) = &w.1 && !q.est_entier() && w.0.contient(x) { r = Some(match r.take() { Some((b, d)) if b == w.0 => { let d = d.fois(&q.d).divise(&d.pgcd(&q.d)).0; (b, d) } _ => (w.0.clone(), q.d.clone()) }); } if w.0 == Exp { for y in w.1.termes() { if y.contient(x) { k.push(y); } } } });
    if let Some((b, d)) = r && let Some((a, c)) = lineaire(&b, x) && let Some(m) = d.en_i64() {
        let t = v(&u); let f = e.change(&b, &puissance(&F(Nom::Abs, t.clone().into()), &n(m))).change(&F(Nom::Abs, t.clone().into()), &t).remplace(x, &sur(&moins(&puissance(&t, &n(m)), &c), &a)); let f = change_abs(&f, &t);
        return Some(prim(&simplifie(&produit(vec![f, n(m), puissance(&t, &n(m - 1)), inverse(&a)])), &u, p + 1)?.remplace(&u, &puissance(&b, &N(Q::frac(1, m)))));
    }
    if let Some(y) = k.first() && let Some((a, _)) = lineaire(y, x) {
        let g = k.iter().try_fold(Q::ent(1), |g, z| { let q = simplifie(&sur(z, y)); let q = q.rationnel()?.clone(); Some(Q { n: g.n.pgcd(&q.n), d: g.d.fois(&q.d).divise(&g.d.pgcd(&q.d)).0 }) })?;
        let a = fois(&a, &N(g)); let w = exp(&fois(&a, &v(x))); let f = e.change(&w, &v(&u)); if !f.contient(x) { return Some(prim(&simplifie(&sur(&f, &fois(&a, &v(&u)))), &u, p + 1)?.remplace(&u, &w)); }
    }
    None
}
fn change_abs(e: &E, t: &E) -> E { match e { F(Nom::Abs, u) if **u == *t => t.clone(), Som(l) => somme(l.iter().map(|y| change_abs(y, t)).collect()), Pro(l) => produit(l.iter().map(|y| change_abs(y, t)).collect()), Pui(p) => puissance(&change_abs(&p.0, t), &change_abs(&p.1, t)), F(f, u) => fonction(*f, &change_abs(u, t)), e => e.clone() } }
/* ---------- par parties ---------- */
fn parties(e: &E, x: &str, p: u32) -> Option<E> {
    let l = e.facteurs();
    let expo = |t: &E| matches!(t, Pui(k) if !k.0.contient(x) && lineaire(&k.1, x).is_some()); let osc = |t: &E| matches!(t, F(Nom::Sin | Nom::Cos, u) if lineaire(u, x).is_some());
    // e^(ax) sin(bx) : les deux intégrations par parties, d'un coup.
    if l.len() == 2 && let (Some(f), Some(g)) = (l.iter().find(|t| expo(t)), l.iter().find(|t| osc(t))) && let (Pui(k), F(s, u)) = (f, g) {
        let a = fois(&lineaire(&k.1, x)?.0, &fonction(Nom::Ln, &k.0)); let b = lineaire(u, x)?.0; let (si, co) = (fonction(Nom::Sin, u), fonction(Nom::Cos, u));
        let h = if *s == Nom::Sin { moins(&fois(&a, &si), &fois(&b, &co)) } else { plus(&fois(&a, &co), &fois(&b, &si)) }; return Some(produit(vec![f.clone(), h, inverse(&plus(&carre(&a), &carre(&b)))]));
    }
    let coupe = |i: &dyn Fn(&E) -> bool| -> (E, E) { let (a, b): (Vec<E>, Vec<E>) = l.iter().cloned().partition(|t| i(t)); (produit(a), produit(b)) };
    let log = |t: &E| matches!(t.base_exposant().0, F(Nom::Ln | Nom::Atan | Nom::Asin | Nom::Acos, _)) && t.base_exposant().1.entier().is_some_and(|k| k > 0);
    let (u, w) = if l.iter().any(log) { coupe(&log) } else { let (a, b) = coupe(&|t| poly::coefficients(t, x).is_some()); if a.est_un() || b.est_un() { return None; } (a, b) };
    if !w.est_un() && !l.iter().any(log) && !w.facteurs().iter().all(|t| expo(t) || osc(t) || table(t, x).is_some()) { return None; }
    let vv = prim(&w, x, p + 1)?; let s = developpe(&fois(&derive(&u, x), &vv)); let s = if l.iter().any(log) { simplifie(&s) } else { s };
    Some(moins(&fois(&u, &vv), &prim(&s, x, p + 1)?))
}
/* ---------- sinus et cosinus ---------- */
/// Produits et puissances de sinus et cosinus, écrits comme une somme de sinus et cosinus.
pub fn linearise(e: &E) -> E {
    let mut s = vec![(n(1), n(0), true)]; let mut autres = vec![]; // Σ c·cos u (vrai) ou c·sin u (faux)
    for f in e.facteurs() {
        let (b, k) = f.base_exposant();
        match (&b, k.entier()) { (F(g @ (Nom::Sin | Nom::Cos), u), Some(k)) if (1..=12).contains(&k) => for _ in 0..k { s = s.into_iter().flat_map(|(c, w, co)| {
            let (p, m) = (plus(&w, u), moins(&w, u)); let c = demi(&c); match (co, *g == Nom::Cos) { (true, true) => [(c.clone(), p, true), (c, m, true)], (true, false) => [(c.clone(), p, false), (oppose(&c), m, false)], (false, true) => [(c.clone(), p, false), (c, m, false)], (false, false) => [(oppose(&c), p, true), (c, m, true)] } }).collect(); },
            _ => autres.push(f) }
    }
    let r = somme(s.into_iter().map(|(c, u, co)| fois(&c, &fonction(if co { Nom::Cos } else { Nom::Sin }, &developpe(&u)))).collect()); if autres.is_empty() { r } else { developpe(&fois(&produit(autres), &r)) }
}
fn trigo(e: &E, x: &str, p: u32) -> Option<E> {
    let nb: i64 = e.facteurs().iter().filter_map(|f| { let (b, k) = f.base_exposant(); matches!(b, F(Nom::Sin | Nom::Cos, _)).then(|| k.entier().filter(|k| *k > 0)).flatten() }).sum();
    if nb > 1 { let l = linearise(e); if l != *e { return prim(&l, x, p + 1); } }
    // Fraction en sin u, cos u : t = tan(u/2) la rend rationnelle.
    let mut a: Option<E> = None; let mut seul = true; e.parcourt(&mut |t| if let F(f, u) = t && u.contient(x) { if matches!(f, Nom::Sin | Nom::Cos | Nom::Tan) && a.as_ref().is_none_or(|a| *a == **u) { a = Some((**u).clone()); } else { seul = false; } });
    let w = a.filter(|_| seul)?; let (k, _) = lineaire(&w, x)?; let u = format!("u{p}"); let t = v(&u); let d = inverse(&plus(&n(1), &carre(&t)));
    let f = crate::forme::sans_tan(e).change(&fonction(Nom::Sin, &w), &produit(vec![n(2), t.clone(), d.clone()])).change(&fonction(Nom::Cos, &w), &fois(&moins(&n(1), &carre(&t)), &d)); if f.contient(x) { return None; }
    Some(prim(&simplifie(&produit(vec![f, n(2), d, inverse(&k)])), &u, p + 1)?.remplace(&u, &fonction(Nom::Tan, &demi(&w))))
}

/* ---------- intégrale entre deux bornes ---------- */
pub struct Integrale { pub exact: Option<E>, pub valeur: f64, pub erreur: f64, pub primitive: Option<E> }
/// Points de ]a, b[ où la fonction peut ne pas exister.
fn ruptures(e: &E, x: &str, a: f64, b: f64) -> Vec<f64> {
    let (c, d) = (a.max(-1e3), b.min(1e3)); let mut r = vec![]; let mut l: Vec<E> = vec![];
    e.parcourt(&mut |t| match t { Pui(p) if p.0.contient(x) && p.1.signe() == Some(-1) => l.push(p.0.clone()), F(Nom::Ln, u) if u.contient(x) => l.push((**u).clone()), F(Nom::Tan, u) if u.contient(x) => l.push(fonction(Nom::Cos, u)), _ => {} });
    for u in l { r.extend(crate::numerique::zeros(&mut |t| u.evalue(&|_| Some(t)), c, d, 2000)); } r.retain(|z| *z > a + 1e-9 && *z < b - 1e-9); r.sort_by(f64::total_cmp); r.dedup_by(|a, b| (*a - *b).abs() < 1e-9); r
}
pub fn integrale(e: &E, x: &str, a: &E, b: &E) -> Option<Integrale> {
    let (Some(xa), Some(xb)) = (borne_reelle(a), borne_reelle(b)) else {
        let f = primitive(e, x)?; let r = simplifie(&moins(&f.remplace(x, b), &f.remplace(x, a))); return Some(Integrale { exact: Some(r), valeur: f64::NAN, erreur: 0.0, primitive: Some(f) }); };
    if e.variables().iter().any(|s| &**s != x) { let f = primitive(e, x)?; let r = simplifie(&moins(&f.remplace(x, b), &f.remplace(x, a))); return Some(Integrale { exact: Some(r), valeur: f64::NAN, erreur: 0.0, primitive: Some(f) }); }
    if xa > xb { let r = integrale(e, x, b, a)?; return Some(Integrale { exact: r.exact.map(|v| simplifie(&oppose(&v))), valeur: -r.valeur, ..r }); }
    let brut = |a: f64, b: f64| crate::numerique::integrale(&mut |t| e.evalue(&|_| Some(t)), a, b, 1e-10);
    // Une valeur absolue se coupe là où ce qu'elle contient change de signe.
    let mut abs = None; e.parcourt(&mut |t| if abs.is_none() && let F(Nom::Abs, u) = t && u.contient(x) { abs = Some((t.clone(), (**u).clone())); });
    if let Some((t, u)) = abs {
        let dedans = |s: &E| s.valeur().is_some_and(|s| s > xa + 1e-12 && s < xb - 1e-12); let z = crate::resous::resous(&u, &n(0), x); let mut c = vec![];
        for (s, p) in z.solutions.into_iter().zip(z.periodes) {
            let Some(p) = p else { if dedans(&s) { c.push(s); } continue };
            // |sin x| se coupe à chaque période, pas seulement à la première solution.
            let (i, j) = s.valeur().zip(p.valeur()).map(|(v, t)| { let t = t.abs(); (((xa - v) / t).floor(), ((xb - v) / t).ceil()) })?;
            if !(j - i <= 200.0) { let (y, er) = brut(xa, xb)?; return Some(Integrale { exact: None, valeur: y, erreur: er, primitive: None }); }
            let p = if p.valeur() < Some(0.0) { oppose(&p) } else { p }; c.extend((i as i64..=j as i64).map(|k| simplifie(&plus(&s, &fois(&n(k), &p)))).filter(&dedans));
        }
        c.sort_by(|s, t| s.valeur().unwrap_or(0.0).total_cmp(&t.valeur().unwrap_or(0.0))); c.dedup_by(|s, t| s.valeur().zip(t.valeur()).is_some_and(|(s, t)| (s - t).abs() < 1e-12)); c.insert(0, a.clone()); c.push(b.clone());
        let mut r = Integrale { exact: Some(n(0)), valeur: 0.0, erreur: 0.0, primitive: None };
        for w in c.windows(2) { let (p, q) = (borne_reelle(&w[0])?, borne_reelle(&w[1])?); let m = if p.is_infinite() && q.is_infinite() { 0.0 } else if p.is_infinite() { q - 1.0 } else if q.is_infinite() { p + 1.0 } else { p + (q - p) * 0.437 }; let s = u.evalue(&|_| Some(m)); let i = integrale(&e.change(&t, &if s < 0.0 { oppose(&u) } else { u.clone() }), x, &w[0], &w[1])?; r.valeur += i.valeur; r.erreur += i.erreur; r.exact = match (r.exact, i.exact) { (Some(a), Some(b)) => Some(plus(&a, &b)), _ => None }; }
        // Second calcul : si un changement de signe a été oublié, la somme numérique le voit, et c'est elle qui compte.
        if let Some((y, er)) = brut(xa, xb) && (y - r.valeur).abs() > 1e-6 * (1.0 + y.abs()) + 10.0 * er { return Some(Integrale { exact: None, valeur: y, erreur: er, primitive: None }); }
        r.exact = r.exact.map(|e| simplifie(&e)); return Some(r);
    }
    let f = primitive(e, x); let cas = ruptures(e, x, xa, xb);
    let lim = |t: &E, droite: bool| -> Option<E> { let f = f.as_ref()?; let l = crate::limite::limite(f, x, t, Some(droite)); if droite { l.droite } else { l.gauche.or(l.droite) } };
    if !cas.is_empty() {
        // La fonction n'est pas définie partout : l'intégrale existe seulement si chaque morceau converge.
        // tan x sur [0, π] : près de π/2, (x − π/2) tan x ne tend pas vers 0, et une somme numérique s'arrêterait à un nombre sans valeur.
        let pese = |z: f64, h: f64| (h * e.evalue(&|_| Some(z + h))).abs(); if cas.iter().any(|z| [1.0, -1.0].iter().any(|s| { let (g, d) = (pese(*z, s * 1e-3), pese(*z, s * 1e-5)); d > 1e-9 && d >= 0.98 * g })) { return None; }
        let mut p = vec![xa]; p.extend(&cas); p.push(xb); let (mut s, mut er) = (0.0, 0.0); for w in p.windows(2) { let (y, z) = brut(w[0], w[1])?; s += y; er += z; }
        return Some(Integrale { exact: None, valeur: s, erreur: er, primitive: f });
    }
    let exact = lim(b, false).zip(lim(a, true)).map(|(y, z)| moins(&y, &z)).filter(|r| !r.indefini());
    let num = crate::numerique::integrale(&mut |t| e.evalue(&|_| Some(t)), xa, xb, 1e-11);
    match (exact, num) {
        (Some(r), _) if r.infini() => Some(Integrale { valeur: r.evalue(&|_| None), exact: Some(r), erreur: 0.0, primitive: f }),
        (Some(r), Some((y, er))) => { let r = simplifie(&r); let ok = r.valeur().is_some_and(|z| (z - y).abs() < 1e-7 * (1.0 + y.abs()) + 10.0 * er); Some(Integrale { exact: ok.then_some(r), valeur: y, erreur: er, primitive: f }) }
        (None, Some((y, er))) if !diverge(e, x, b, false) && !diverge(e, x, a, true) => Some(Integrale { exact: None, valeur: y, erreur: er, primitive: f }),
        _ => None,
    }
}
/// Critère de Riemann : si (x − a) f(x) ne tend pas vers 0, l'intégrale n'existe pas, même si une somme numérique semble se stabiliser.
fn diverge(e: &E, x: &str, a: &E, droite: bool) -> bool {
    let d = if a.infini() { v(x) } else { if e.evalue(&|_| a.valeur()).is_finite() { return false; } moins(&v(x), a) };
    let l = crate::limite::limite(&fois(&d, e), x, a, Some(droite)); let l = if droite { l.droite } else { l.gauche.or(l.droite) }; l.is_some_and(|l| !l.est_zero())
}
fn borne_reelle(e: &E) -> Option<f64> { match e { Inf(s) => Some(if *s { f64::INFINITY } else { f64::NEG_INFINITY }), e => e.valeur() } }
