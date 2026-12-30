//! Résoudre f(x) = g(x) sur les réels. Chaque solution trouvée par l'algèbre est reportée dans l'équation,
//! et un balayage numérique vérifie qu'aucune n'a été oubliée.
use crate::expr::*;
use crate::forme::{developpe, fraction, pareil, simplifie};
use crate::nombre::Q;
use crate::numerique;
use crate::poly;
use std::rc::Rc;
use E::*;

#[derive(Debug, Clone, Default)]
pub struct Solutions { pub solutions: Vec<E>, /** Périodes : x = solution + k × période. */ pub periodes: Vec<Option<E>>, /** Toutes les valeurs sont exactes et la liste est complète. */ pub exact: bool, pub toutes: bool }
const K: &str = "k";

pub fn resous(a: &E, b: &E, x: &str) -> Solutions {
    let f = simplifie(&moins(a, b)); let brut = moins(a, b);
    if !f.contient(x) { return Solutions { exact: true, toutes: f.est_zero(), ..Solutions::default() }; }
    let l = borne(6_000_000, || va(&f, x, 0)); let seul = f.variables().iter().all(|s| &**s == x);
    let bonne = |s: &E| -> bool { if s.complexe() || s.indefini() || s.infini() { return false; } if !seul { return true; } let Some(t) = s.valeur() else { return false }; let v = brut.evalue(&|_| Some(t)); let g = brut.evalue(&|_| Some(t + 1e-6 * (1.0 + t.abs()))); v.is_finite() && v.abs() < 1e-8 * (1.0 + t.abs()) + 1e-3 * (g - v).abs() || limite_nulle(&brut, x, s) };
    let (mut r, mut ex) = (Solutions::default(), l.is_some());
    for (s, p) in l.unwrap_or_default() { let essai = if p.is_some() { (0..6).map(|k| s.remplace(K, &n(k))).collect() } else { vec![s.clone()] }; if essai.iter().any(bonne) && !r.solutions.iter().any(|y| pareil(y, &s)) { if s.approche() { ex = false; } r.solutions.push(s); r.periodes.push(p); } }
    if seul {
        // Balayage : l'algèbre a-t-elle tout vu ?
        let mut vus = vec![]; let mut g = |t: f64| f.evalue(&|_| Some(t));
        for (c, n) in [(1.0, 160), (10.0, 400), (100.0, 1000), (1000.0, 1000)] { vus.extend(numerique::zeros(&mut g, -c + 1.234e-4, c + 1.71e-4, n)); }
        vus.sort_by(f64::total_cmp); vus.dedup_by(|a, b| (*a - *b).abs() < 1e-6 * (1.0 + a.abs()));
        let connu = |z: f64, r: &Solutions| r.solutions.iter().zip(&r.periodes).any(|(s, p)| s.valeur().is_some_and(|v| match p { None => (v - z).abs() < 1e-5 * (1.0 + z.abs()), Some(p) => { let p = p.valeur().unwrap_or(1.0); let k = (z - v) / p; (k - k.round()).abs() * p.abs() < 1e-5 * (1.0 + z.abs()) } }));
        let oublis: Vec<f64> = vus.into_iter().filter(|z| !connu(*z, &r)).filter(|z| { let v = brut.evalue(&|_| Some(*z)); let h = 1e-3 * (1.0 + z.abs()); v.is_finite() && v.abs() < 1e-6 && [z - h, z + h].iter().any(|t| brut.evalue(&|_| Some(*t)).abs() > 1e-9) }).take(24).collect();
        if !oublis.is_empty() { ex = false; for z in oublis { r.solutions.push(R(z)); r.periodes.push(None); } }
    }
    let mut o: Vec<usize> = (0..r.solutions.len()).collect(); o.sort_by(|i, j| r.solutions[*i].valeur().unwrap_or(0.0).total_cmp(&r.solutions[*j].valeur().unwrap_or(0.0)));
    Solutions { solutions: o.iter().map(|i| r.solutions[*i].clone()).collect(), periodes: o.iter().map(|i| r.periodes[*i].clone()).collect(), exact: ex, toutes: false }
}
fn limite_nulle(f: &E, x: &str, s: &E) -> bool { let e = f.remplace(x, s); !e.indefini() && e.valeur().is_some_and(|v| v.abs() < 1e-9) }
type L = Vec<(E, Option<E>)>;
fn seules(l: Vec<E>) -> L { l.into_iter().map(|e| (e, None)).collect() }
/// Solutions candidates de e = 0 ; `None` si l'algèbre ne suffit pas.
fn va(e: &E, x: &str, p: u32) -> Option<L> {
    if p > 8 || !depense(200) { return None; } if !e.contient(x) { return Some(vec![]); }
    let e = &fraction(e).map_or_else(|| e.clone(), |(a, _)| a); if !e.contient(x) { return Some(vec![]); }
    if let Some(c) = poly::coefficients(e, x) { return polynome(&c, x); }
    let f = crate::forme::factorise(e); let l: Vec<E> = f.facteurs().into_iter().filter(|t| t.contient(x)).collect();
    if l.len() > 1 { let mut r = vec![]; for t in l { let (b, k) = t.base_exposant(); if b == Exp || !b.contient(x) || k.signe() == Some(-1) { continue; } r.extend(va(&b, x, p + 1)?); } return Some(r); }
    if let [t] = &l[..] { let (b, k) = t.base_exposant(); if !b.contient(x) { return Some(vec![]); } if k.signe() == Some(1) && b != *t { return va(&b, x, p + 1); } }
    // Une seule fonction porte l'inconnue : t = u(x), puis on résout u(x) = t.
    let mut u: Vec<E> = vec![]; e.parcourt(&mut |t| if t.contient(x) && match t { F(..) => true, Pui(k) => !matches!(k.1, N(ref q) if q.est_entier()) || matches!(k.0, V(_)), _ => false } && !u.contains(t) { u.push(t.clone()); });
    if let Some(m) = u.iter().filter_map(|t| if let Pui(k) = t && !k.0.contient(x) { Some(t) } else { None }).min_by_key(|t| t.poids()).cloned() { u.insert(0, m); }
    let t = format!("t{p}");
    for w in &u { for g in [e.clone(), developpe(e)] { let h = g.change(w, &v(&t)); if h.contient(x) || h == g { continue; } let Some(s) = va(&h, &t, p + 1) else { continue }; let mut r = vec![]; let mut ok = true; for (s, q) in s { if q.is_some() { ok = false; break; } match inverse_de(w, &s, x, p) { Some(l) => r.extend(l), None => { ok = false; break; } } } if ok { return Some(r); } } }
    logarithmes(e, x, p).or_else(|| trigonometrie(e, x, p)).or_else(|| isole(e, x, p))
}
fn polynome(c: &[E], x: &str) -> Option<L> {
    if let Some(q) = poly::rationnels(c) {
        let mut r = vec![]; for (f, _) in poly::factorise(&q).1 { match f.len() { 2 | 3 => r.extend(polynome_simple(&f.iter().cloned().map(N).collect::<Vec<_>>())?),
            m => { // Bicarré, puis racines numériques polies.
                if f.iter().enumerate().all(|(i, c)| i % 2 == 0 || c.est_zero()) && m == 5 { let g: Vec<E> = f.iter().step_by(2).cloned().map(N).collect(); for z in polynome_simple(&g)? { if z.signe().is_some_and(|s| s > 0) { let z = simplifie(&racine(&z)); r.push(oppose(&z)); r.push(z); } } }
                else if let Some(l) = cubique(&f) { r.extend(l); }
                else { let c: Vec<f64> = f.iter().map(Q::en_f64).collect(); for (a, b) in poly::racines(&c) { if b.abs() < 1e-7 * (1.0 + a.abs()) { let d = poly::pderive(&f); let mut a = a; for _ in 0..4 { let v = poly::pvaleur(&d, a); if v != 0.0 { a -= poly::pvaleur(&f, a) / v; } } r.push(R(a)); } } } } } }
        return Some(seules(r));
    }
    let _ = x; if c.len() > 3 { return None; } Some(seules(polynome_simple(c)?))
}
/// x³ = a : la seule racine réelle s'écrit avec un radical.
fn cubique(f: &poly::P) -> Option<Vec<E>> { let m = f.len() - 1; if f[1..m].iter().any(|c| !c.est_zero()) { return None; } let z = N(f[0].oppose().sur(&f[m])); if m % 2 == 1 { Some(vec![puissance(&z, &N(Q::frac(1, m as i64)))]) } else if z.signe() == Some(1) { let r = puissance(&z, &N(Q::frac(1, m as i64))); Some(vec![oppose(&r), r]) } else { Some(vec![]) } }
fn polynome_simple(c: &[E]) -> Option<Vec<E>> {
    match c { [_] | [] => Some(vec![]), [b, a] => Some(vec![simplifie(&oppose(&sur(b, a)))]),
        [c, b, a] => { let d = simplifie(&moins(&carre(b), &produit(vec![n(4), a.clone(), c.clone()]))); if d.est_zero() { return Some(vec![simplifie(&oppose(&sur(b, &fois(&n(2), a))))]); } if d.constante() && d.signe() != Some(1) { return Some(vec![]); } let s = racine(&d); Some([-1, 1].iter().map(|k| simplifie(&sur(&plus(&oppose(b), &fois(&n(*k), &s)), &fois(&n(2), a)))).collect()) } _ => None }
}
/// Résout w(x) = s.
fn inverse_de(w: &E, s: &E, x: &str, p: u32) -> Option<L> {
    let va1 = |u: &E, s: &E| va(&moins(u, s), x, p + 1); let (sg, tour) = (s.signe(), fois(&n(2), &Pi));
    match w {
        Pui(k) if !k.0.contient(x) => if sg.is_some_and(|g| g <= 0) { Some(vec![]) } else { va1(&k.1, &if k.0 == Exp { fonction(Nom::Ln, s) } else { crate::forme::simplifie(&sur(&fonction(Nom::Ln, s), &fonction(Nom::Ln, &k.0))) }) },
        Pui(k) => { let N(q) = &k.1 else { return None }; let i = N(q.inverse()); if q.est_entier() && q.n.pair() { if sg == Some(-1) { return Some(vec![]); } let r = puissance(s, &i); if r.est_zero() { return va1(&k.0, &r); } let mut l = va1(&k.0, &r)?; l.extend(va1(&k.0, &oppose(&r))?); return Some(l); } if q.d.pair() && sg == Some(-1) { return Some(vec![]); } va1(&k.0, &puissance(s, &i)) }
        F(f, u) => match f {
            Nom::Ln => va1(u, &exp(s)), Nom::Abs => { if sg == Some(-1) { return Some(vec![]); } let mut l = va1(u, s)?; if !s.est_zero() { l.extend(va1(u, &oppose(s))?); } Some(l) }
            Nom::Atan => va1(u, &fonction(Nom::Tan, s)), Nom::Asin => va1(u, &fonction(Nom::Sin, s)), Nom::Acos => va1(u, &fonction(Nom::Cos, s)),
            Nom::Sin | Nom::Cos | Nom::Tan => {
                if *f != Nom::Tan && s.valeur().is_some_and(|v| v.abs() > 1.0 + 1e-12) { return Some(vec![]); }
                let a = fonction(match f { Nom::Sin => Nom::Asin, Nom::Cos => Nom::Acos, _ => Nom::Atan }, s);
                let l = match f { Nom::Tan => vec![(a, Pi)], Nom::Sin if a.est_zero() => vec![(a, Pi)], Nom::Cos if s.est_zero() => vec![(a, Pi)], Nom::Sin => vec![(a.clone(), tour.clone()), (moins(&Pi, &a), tour)], _ => vec![(a.clone(), tour.clone()), (oppose(&a), tour)] };
                let c = poly::coefficients(u, x)?; if c.len() != 2 { return None; } let mut r: L = vec![]; for (a, t) in l { let s = simplifie(&sur(&moins(&a, &c[0]), &c[1])); let t = simplifie(&fonction(Nom::Abs, &sur(&t, &c[1]))); let s = dans_un_tour(&s, &t); if !r.iter().any(|y| y.0 == s) { r.push((s, Some(t))); } } Some(r)
            }
            Nom::Sinh => va1(u, &fonction(Nom::Ln, &plus(s, &racine(&plus(&carre(s), &n(1)))))), _ => None,
        },
        _ => None,
    }
}
/// La solution la plus proche de zéro, dans ]−T/2, T/2].
fn dans_un_tour(s: &E, t: &E) -> E { let (Some(a), Some(b)) = (s.valeur(), t.valeur()) else { return s.clone() }; let k = -((a / b - 0.5 - 1e-9).ceil()); if k == 0.0 { s.clone() } else { simplifie(&plus(s, &fois(&n(k as i64), t))) } }
/// ln A + ln B = c devient AB = e^c.
fn logarithmes(e: &E, x: &str, p: u32) -> Option<L> {
    let (mut l, mut r) = (vec![], vec![]); for t in e.termes() { let (k, y) = t.coef(); if let F(Nom::Ln, u) = &y && u.contient(x) && k.entier().is_some() { l.push(puissance(u, &k)); } else if t.contient(x) { return None; } else { r.push(oppose(&t)); } }
    if l.len() < 2 { return None; } va(&moins(&produit(l), &exp(&somme(r))), x, p + 1)
}
/// a sin u + b cos u = c, et sommes de sinus de même argument.
fn trigonometrie(e: &E, x: &str, p: u32) -> Option<L> {
    let mut u: Option<E> = None; e.parcourt(&mut |t| if let F(Nom::Sin | Nom::Cos | Nom::Tan, w) = t && w.contient(x) && u.as_ref().is_none_or(|u| w.poids() < u.poids()) { u = Some((**w).clone()); }); let u = u?;
    let (s, c) = (fonction(Nom::Sin, &u), fonction(Nom::Cos, &u)); let g = developpe(&double(e, &u)); let h = g.change(&s, &v("§s")).change(&c, &v("§c")); if h.contient(x) { return None; }
    let ps = poly::coefficients(&h, "§s")?; if ps.len() == 2 && !ps[1].contient("§c") && let Some(pc) = poly::coefficients(&ps[0], "§c") && pc.len() == 2 {
        let (a, b, d) = (&ps[1], &pc[1], &pc[0]); let r = simplifie(&racine(&plus(&carre(a), &carre(b)))); let ph = simplifie(&fonction(Nom::Acos, &simplifie(&sur(b, &r)))); let ph = if a.signe() == Some(-1) { oppose(&ph) } else { ph };
        return inverse_de(&F(Nom::Cos, Rc::new(moins(&u, &ph))), &simplifie(&oppose(&sur(d, &r))), x, p + 1); }
    for (de, vers) in [(&s, &c), (&c, &s)] { let h = developpe(&g.change(&carre(de), &moins(&n(1), &carre(vers)))); if !h.a(&|t| t == de) && h != *e && !h.est_zero() { return va(&h, x, p + 1); } }
    let f = crate::forme::factorise(&g); if matches!(f, Pro(_)) && f != *e { return va(&f, x, p + 1); } None
}
/// sin 2u et cos 2u, écrits avec sin u et cos u.
fn double(e: &E, u: &E) -> E { let d = fois(&n(2), u); let (s, c) = (fonction(Nom::Sin, u), fonction(Nom::Cos, u)); e.change(&fonction(Nom::Sin, &d), &produit(vec![n(2), s.clone(), c.clone()])).change(&fonction(Nom::Cos, &d), &moins(&carre(&c), &carre(&s))).change(&fonction(Nom::Tan, u), &sur(&s, &c)) }
/// Un radical ou une valeur absolue seule d'un côté : on élève au carré, le report dans l'équation trie ensuite.
fn isole(e: &E, x: &str, p: u32) -> Option<L> {
    let t = e.termes(); let r = |t: &E| t.facteurs().iter().any(|f| matches!(f, Pui(k) if k.0.contient(x) && k.1 == q(1, 2)) || matches!(f, F(Nom::Abs, _)));
    let i = t.iter().position(r)?; let a = &t[i]; let mut reste = t.clone(); reste.remove(i); if t.iter().filter(|t| r(t)).count() > 3 { return None; }
    let g = developpe(&moins(&carre(a), &carre(&somme(reste)))); if g.poids() > 400 { return None; } va(&g, x, p + 1)
}
