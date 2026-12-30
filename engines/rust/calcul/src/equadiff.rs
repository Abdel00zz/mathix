//! Équations différentielles. Les formes du programme ont une solution exacte ; les autres se calculent
//! par un pas adaptatif, avec une erreur mesurée.
use crate::expr::*;
use crate::forme::{developpe, simplifie};
use crate::integre::primitive;
use crate::numerique::Dopri;
use E::*;

/// Une équation F(x, y, y′, y″) = 0 : les noms y, y' et y'' y sont des lettres ordinaires.
pub struct Equation { pub x: String, pub y: String, pub ordre: usize, pub e: E }
/// Condition y^(k)(a) = b.
pub type Condition = (usize, E, E);

/// Isole la dérivée la plus haute : y″ = g(x, y, y′).
pub fn isolee(q: &Equation) -> Option<E> { let d = format!("{}{}", q.y, "'".repeat(q.ordre)); let c = crate::poly::coefficients(&q.e, &d)?; (c.len() == 2).then(|| simplifie(&oppose(&sur(&c[0], &c[1])))) }
/// Solution générale, avec les constantes K (ordre 1) ou A et B (ordre 2).
pub fn generale(q: &Equation) -> Option<E> {
    let g = isolee(q)?; let (x, y) = (&*q.x, &*q.y); let y1 = format!("{y}'");
    if q.ordre == 1 {
        let c = crate::poly::coefficients(&g, y);
        // y′ = a(x) y + b(x)
        if let Some(c) = c && c.len() <= 2 { let a = c.get(1).cloned().unwrap_or(n(0)); let b = c.first().cloned().unwrap_or(n(0)); let h = exp(&primitive(&a, x).or(a.est_zero().then(|| n(0)))?); let h = simplifie(&sans_abs(&h));
            let p = if b.est_zero() { n(0) } else if !a.contient(x) && !b.contient(x) && !a.est_zero() { oppose(&sur(&b, &a)) } else { simplifie(&developpe(&fois(&h, &primitive(&simplifie(&sur(&b, &h)), x)?))) }; return Some(plus(&fois(&v("K"), &h), &p)); }
        // Variables séparées : y′ = u(x) w(y)
        let f = crate::forme::factorise(&g); let (u, w): (Vec<E>, Vec<E>) = f.facteurs().into_iter().partition(|t| !t.contient(y)); let (u, w) = (produit(u), produit(w)); if w.contient(x) { return None; }
        let (a, b) = (primitive(&simplifie(&inverse(&w)), y)?, primitive(&u, x).unwrap_or_else(|| fois(&u, &v(x)))); let s = crate::resous::resous(&a, &plus(&b, &v("K")), y); return s.solutions.last().cloned();
    }
    if q.ordre != 2 { return None; }
    let l = crate::poly::coefficients(&g, &y1)?; if l.len() > 2 { return None; } let a = l.get(1).cloned().unwrap_or(n(0)); let m = crate::poly::coefficients(&l.first().cloned().unwrap_or(n(0)), y)?; if m.len() > 2 { return None; } let b = m.get(1).cloned().unwrap_or(n(0)); let c = m.first().cloned().unwrap_or(n(0));
    if a.contient(x) || a.contient(y) || b.contient(x) { return None; }
    // y″ = a y′ + b y + c(x) : équation caractéristique r² − a r − b = 0.
    let d = simplifie(&plus(&carre(&a), &fois(&n(4), &b))); let t = v(x); let r = fois(&q_(1, 2), &a);
    let (u, w) = if d.est_zero() { let h = exp(&fois(&r, &t)); (h.clone(), fois(&t, &h)) } else if d.signe() == Some(1) || d.positif() { let s = fois(&q_(1, 2), &racine(&d)); let z = |r: E| exp(&fois(&simplifie(&r), &t)); (z(plus(&r, &s)), z(moins(&r, &s))) } else if d.signe() == Some(-1) || oppose(&d).positif() { let s = produit(simplifie(&fois(&q_(1, 2), &racine(&oppose(&d)))).facteurs().into_iter().map(|f| if let F(Nom::Abs, u) = &f { (**u).clone() } else { f }).collect()); let h = exp(&fois(&r, &t)); (fois(&h, &fonction(Nom::Cos, &fois(&s, &t))), fois(&h, &fonction(Nom::Sin, &fois(&s, &t)))) } else { return None };
    let p = if c.est_zero() { n(0) } else if !c.contient(x) && !b.est_zero() { oppose(&sur(&c, &b)) } else {
        // Variation des constantes.
        let j = simplifie(&moins(&fois(&u, &derive(&w, x)), &fois(&derive(&u, x), &w))); let z = |f: &E| primitive(&simplifie(&developpe(&crate::integre::linearise(&sur(&fois(f, &c), &j)))), x).or_else(|| primitive(&simplifie(&sur(&fois(f, &c), &j)), x));
        let part = simplifie(&developpe(&moins(&fois(&w, &z(&u)?), &fois(&u, &z(&w)?)))); somme(part.termes().into_iter().filter(|t| { let k = t.coef().1; k != u.coef().1 && k != w.coef().1 }).collect()) };
    Some(somme(vec![fois(&v("A"), &u), fois(&v("B"), &w), p]))
}
fn q_(a: i64, b: i64) -> E { q(a, b) }
/// e^(k ln|u|) = u^k : le signe passe dans la constante.
fn sans_abs(e: &E) -> E { match e { F(Nom::Abs, u) => (**u).clone(), Pro(l) => produit(l.iter().map(sans_abs).collect()), Pui(p) => puissance(&sans_abs(&p.0), &p.1), e => e.clone() } }
/// Fixe les constantes par les conditions données : un système linéaire d'une ou deux inconnues.
pub fn particuliere(q: &Equation, g: &E, c: &[Condition]) -> Option<E> {
    let eq: Vec<E> = c.iter().map(|(k, a, b)| { let mut f = g.clone(); for _ in 0..*k { f = derive(&f, &q.x); } moins(&f.remplace(&q.x, a), b) }).collect();
    let f = match (q.ordre, &eq[..]) {
        (1, [e]) => { let e = simplifie(e); let s = if let Some(c) = crate::poly::coefficients(&e, "K") && c.len() == 2 { simplifie(&oppose(&sur(&c[0], &c[1]))) } else { crate::resous::resous(&e, &n(0), "K").solutions.first()?.clone() }; g.remplace("K", &s) }
        (2, [e, f]) => { let co = |e: &E, l: &str, m: &str| -> Option<(E, E)> { let c = crate::poly::coefficients(e, l)?; let d = c.get(1).cloned().unwrap_or(n(0)); Some((d, c.first().cloned().unwrap_or(n(0)).remplace(m, &v(m)))) };
            let (a1, r1) = co(e, "A", "B")?; let (b1, c1) = co(&r1, "B", "A")?; let (a2, r2) = co(f, "A", "B")?; let (b2, c2) = co(&r2, "B", "A")?; let d = simplifie(&moins(&fois(&a1, &b2), &fois(&a2, &b1))); if d.est_zero() { return None; }
            let a = simplifie(&sur(&moins(&fois(&b1, &c2), &fois(&b2, &c1)), &d)); let b = simplifie(&sur(&moins(&fois(&a2, &c1), &fois(&a1, &c2)), &d)); g.remplace("A", &a).remplace("B", &b) }
        _ => return None };
    let s = simplifie(&f); let s = if s.poids() <= f.poids() { s } else { f }; juste(q, &s).then_some(s)
}
/// La solution, reportée dans l'équation, donne-t-elle zéro ?
pub fn juste(q: &Equation, s: &E) -> bool { let mut e = q.e.clone(); let mut d = vec![s.clone()]; for i in 0..q.ordre { let z = derive(&d[i], &q.x); d.push(z); } for k in (0..=q.ordre).rev() { e = e.remplace(&format!("{}{}", q.y, "'".repeat(k)), &d[k]); } crate::forme::pareil(&e, &n(0)) || simplifie(&e).est_zero() }
/// Valeurs numériques de y aux abscisses demandées, à partir des conditions en un même point.
pub fn numerique(q: &Equation, c: &[Condition], en: &[f64], tol: f64) -> Option<Vec<f64>> {
    let g = isolee(q)?; if c.len() != q.ordre || c.iter().any(|z| z.1 != c[0].1) { return None; } let t0 = c[0].1.valeur()?; let mut y0 = vec![0.0; q.ordre]; for (k, _, b) in c { *y0.get_mut(*k)? = b.valeur()?; }
    let noms: Vec<String> = (0..q.ordre).map(|k| format!("{}{}", q.y, "'".repeat(k))).collect(); let m = q.ordre;
    let mut f = |t: f64, y: &[f64], d: &mut [f64]| { for i in 0..m - 1 { d[i] = y[i + 1]; } d[m - 1] = g.evalue(&|s| if s == q.x { Some(t) } else { noms.iter().position(|z| z == s).map(|i| y[i]) }); };
    let mut r = vec![f64::NAN; en.len()]; let mut o: Vec<usize> = (0..en.len()).collect(); o.sort_by(|a, b| en[*a].total_cmp(&en[*b])); let (av, ap): (Vec<usize>, Vec<usize>) = o.into_iter().partition(|i| en[*i] < t0);
    for (l, rev) in [(ap, false), (av, true)] { let l: Vec<usize> = if rev { l.into_iter().rev().collect() } else { l }; let s: Vec<f64> = l.iter().map(|i| en[*i]).collect(); let t = Dopri::new(&mut f, tol).suit(t0, &y0, &s); for (i, y) in l.iter().zip(&t.y) { r[*i] = y[0]; } }
    Some(r)
}
/// Lit « y' = 2y + 1 » : l'inconnue est la lettre qui porte un accent, la variable est l'autre (x par défaut).
pub fn lit(a: &E, b: &E) -> Option<Equation> {
    let e = moins(a, b); let mut y = None; let mut ordre = 0; for s in e.variables() { if let Some(i) = s.find('\'') { y = Some(s[..i].to_string()); ordre = ordre.max(s.len() - i); } } let y = y?;
    let x = e.variables().iter().find(|s| matches!(&***s, "x" | "t") && ***s != *y).map_or("x".into(), |s| s.to_string()); Some(Equation { x, y, ordre, e })
}
