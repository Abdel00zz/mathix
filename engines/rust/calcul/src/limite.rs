//! Limites et développements limités. La limite suit la méthode de Gruntz : on repère ce qui varie le plus vite,
//! on développe en série autour, et le premier terme répond. Aucune table de « formes indéterminées ».
use crate::expr::*;
use crate::forme::{developpe, pareil, reduis};
use crate::nombre::Q;
use E::*;

/// Termes (exposant, coefficient) dans l'ordre, puis l'exposant du premier terme négligé.
#[derive(Clone, Debug)]
pub struct Serie { pub t: Vec<(Q, E)>, pub o: Option<Q> }
impl Serie {
    fn cst(e: E) -> Serie { Serie { t: if e.est_zero() { vec![] } else { vec![(Q::ent(0), e)] }, o: None } }
    fn range(mut t: Vec<(Q, E)>, o: Option<Q>) -> Serie {
        t.sort_by(|a, b| a.0.cmp(&b.0)); let mut r: Vec<(Q, Vec<E>)> = vec![];
        for (k, c) in t { if o.as_ref().is_some_and(|o| k >= *o) { continue; } match r.last_mut() { Some(x) if x.0 == k => x.1.push(c), _ => r.push((k, vec![c])) } }
        Serie { t: r.into_iter().filter_map(|(k, l)| { let un = l.len() == 1; let c = somme(l); let c = if un { c } else { reduis(&c) }; (!nul(&c)).then_some((k, c)) }).collect(), o }
    }
    fn plus(&self, b: &Serie) -> Serie { let o = match (&self.o, &b.o) { (Some(x), Some(y)) => Some(x.clone().min(y.clone())), (x, y) => x.clone().or(y.clone()) }; Serie::range(self.t.iter().chain(&b.t).cloned().collect(), o) }
    fn val(&self) -> Option<Q> { self.t.first().map(|x| x.0.clone()).or(self.o.clone()) }
    fn fois(&self, b: &Serie, n: usize) -> Serie {
        let (Some(x), Some(y)) = (self.val(), b.val()) else { return Serie::cst(n_(0)) };
        let mut o = None; let mut m = |q: Q| o = Some(match o.take() { None => q, Some(p) => q.min(p) });
        if let Some(p) = &self.o { m(p.plus(&y)); } if let Some(p) = &b.o { m(p.plus(&x)); }
        let mut t = vec![]; for (i, a) in &self.t { for (j, c) in &b.t { t.push((i.plus(j), fois(a, c))); } }
        Serie::range(t, o).coupe(n)
    }
    fn coupe(mut self, n: usize) -> Serie { if self.t.len() > n { let k = self.t[n].0.clone(); self.t.truncate(n); self.o = Some(self.o.map_or(k.clone(), |o| o.min(k))); } self }
    fn echelle(&self, e: &E, k: &Q) -> Serie { Serie { t: self.t.iter().map(|(i, c)| (i.plus(k), developpe(&fois(e, c)))).collect(), o: self.o.as_ref().map(|o| o.plus(k)) } }
}
fn n_(k: i64) -> E { n(k) }
fn nul(c: &E) -> bool { c.est_zero() || !c.numerique() && c.poids() > 2 && pareil(c, &n(0)) }
/// Σ c(j) u^j, pour une série u sans terme constant.
fn compose(u: &Serie, n: usize, c: &mut dyn FnMut(usize) -> Option<E>) -> Option<Serie> {
    let mut r = Serie::cst(c(0)?); let mut p = Serie::cst(n_(1));
    if u.t.is_empty() && u.o.is_none() { return Some(r); }
    for j in 1..=n { p = p.fois(u, n); let k = c(j)?; if !k.est_zero() { r = r.plus(&p.echelle(&k, &Q::ent(0))); } if !depense(30) { return None; } }
    let v = u.val()?; let o = v.fois(&Q::ent(n as i64 + 1)); Some(r.plus(&Serie { t: vec![], o: Some(o) }))
}
/// Sépare la tête : e = c w^a (1 + u).
fn tete(s: &Serie, n: usize) -> Option<(E, Q, Serie)> { let (a, c) = s.t.first()?.clone(); let i = inverse(&c); let mut u = s.echelle(&i, &a.oppose()); u.t.remove(0); Some((c, a, u.coupe(n))) }
/// Série de e en w → 0⁺, à n termes ; `h` est ce que vaut ln w, `x` l'inconnue qui tend vers +∞ dans les coefficients.
pub fn serie(e: &E, w: &str, h: &E, x: &str, n: usize) -> Option<Serie> {
    if !depense(20) { return None; }
    if !e.contient(w) { return Some(Serie::cst(e.clone())); }
    match e {
        V(_) => Some(Serie { t: vec![(Q::ent(1), n_(1))], o: None }),
        Som(l) => l.iter().try_fold(Serie::cst(n_(0)), |s, t| Some(s.plus(&serie(t, w, h, x, n)?))),
        Pro(l) => l.iter().try_fold(Serie::cst(n_(1)), |s, t| Some(s.fois(&serie(t, w, h, x, n)?, n))),
        Pui(p) if p.0 == Exp || p.1.contient(w) => {
            let s = serie(&ln_de(e), w, h, x, n)?; if s.t.first().is_some_and(|t| t.0.negatif()) { return None; }
            let (c, u) = separe(s)?; let mut f = n_(1); Some(compose(&u, n, &mut |j| { if j > 0 { f = sur(&f, &n_(j as i64)); } Some(f.clone()) })?.echelle(&exp(&c), &Q::ent(0)))
        }
        Pui(p) => {
            let s = serie(&p.0, w, h, x, n)?; let (c, a, u) = tete(&s, n)?;
            let d = if a.est_zero() { Q::ent(0) } else { a.fois(p.1.rationnel()?) };
            let c = if p.1.entier().is_none() && signe_loin(&c, x) == Some(-1) && p.1.rationnel().is_none_or(|q| q.d.pair()) { return None; } else { puissance(&c, &p.1) };
            let mut b = n_(1); Some(compose(&u, n, &mut |j| { if j > 0 { b = produit(vec![b.clone(), plus(&p.1, &n_(1 - j as i64)), q(1, j as i64)]); } Some(b.clone()) })?.echelle(&c, &d))
        }
        F(f, u) => {
            let s = serie(u, w, h, x, n)?;
            match f {
                Nom::Ln => { let (c, a, u) = tete(&s, n)?; let r = compose(&u, n, &mut |j| Some(if j == 0 { n_(0) } else { q(if j % 2 == 1 { 1 } else { -1 }, j as i64) }))?; Some(r.plus(&Serie::cst(plus(&fonction(Nom::Ln, &c), &fois(&N(a), h))))) }
                Nom::Abs | Nom::Signe => { let g = signe_loin(&s.t.first()?.1, x)?; if *f == Nom::Signe { return Some(Serie::cst(n_(i64::from(g)))); } Some(s.echelle(&n_(i64::from(g)), &Q::ent(0))) }
                Nom::Atan if s.t.first().is_some_and(|t| t.0.negatif()) => { let g = i64::from(signe_loin(&s.t[0].1, x)?); let r = serie(&fonction(Nom::Atan, &inverse(u)), w, h, x, n)?.echelle(&n_(-1), &Q::ent(0)); Some(r.plus(&Serie::cst(fois(&q(g, 2), &Pi)))) }
                Nom::Entiere => None,
                f => {
                    if s.t.first().is_some_and(|t| t.0.negatif()) { return None; }
                    let (c, u) = separe(s)?; let z = "§z"; let mut d = fonction(*f, &v(z)); let mut k = n_(1);
                    compose(&u, n, &mut |j| { if j > 0 { d = derive(&d, z); k = fois(&k, &q(1, j as i64)); } let v = d.remplace(z, &c); (!v.indefini()).then(|| fois(&k, &v)) })
                }
            }
        }
        _ => None,
    }
}
fn separe(s: Serie) -> Option<(E, Serie)> { let mut s = s; if s.o.as_ref().is_some_and(|o| *o <= Q::ent(0)) { return None; } let c = if s.t.first().is_some_and(|t| t.0.est_zero()) { s.t.remove(0).1 } else { n_(0) }; Some((c, s)) }

/// Signe de c quand x devient très grand.
fn signe_loin(c: &E, x: &str) -> Option<i32> {
    if !c.contient(x) { return c.signe(); }
    let l: Vec<f64> = [30.0, 90.0, 300.0, 600.0, 1e4, 1e7].iter().map(|t| c.evalue(&|_| Some(*t))).filter(|v| v.is_finite() && *v != 0.0).collect();
    let d = l.last()?.signum(); (l.len() < 2 || l[l.len() - 2].signum() == d).then_some(d as i32)
}
/// Tangente et fonctions hyperboliques, écrites avec sinus, cosinus et exponentielles.
fn prepare(e: &E, x: &str) -> E {
    match e {
        Som(l) => somme(l.iter().map(|t| prepare(t, x)).collect()), Pro(l) => produit(l.iter().map(|t| prepare(t, x)).collect()),
        Pui(p) => { puissance(&prepare(&p.0, x), &prepare(&p.1, x)) }
        F(f, u) => { let u = prepare(u, x); let (a, b) = (exp(&u), exp(&oppose(&u))); match f { Nom::Sinh => fois(&q(1, 2), &moins(&a, &b)), Nom::Cosh => fois(&q(1, 2), &plus(&a, &b)), Nom::Tanh => sur(&moins(&a, &b), &plus(&a, &b)), Nom::Tan => sur(&fonction(Nom::Sin, &u), &fonction(Nom::Cos, &u)), f => fonction(*f, &u) } }
        e => e.clone(),
    }
}
/// Logarithme de e. Une puissance à exposant variable compte comme une exponentielle : b^k = e^(k ln b).
fn ln_de(e: &E) -> E { match e { Pui(p) if p.0 == Exp => p.1.clone(), Pui(p) => fois(&p.1, &fonction(Nom::Ln, &p.0)), e => fonction(Nom::Ln, e) } }
fn plus_vite(a: Vec<E>, b: Vec<E>, x: &str, p: u32) -> Option<Vec<E>> {
    if a.is_empty() { return Some(b); } if b.is_empty() { return Some(a); }
    if a[0] == b[0] { let mut a = a; for y in b { if !a.contains(&y) { a.push(y); } } return Some(a); }
    match loin(&sur(&ln_de(&a[0]), &ln_de(&b[0])), x, p + 1)? { Inf(_) => Some(a), l if l.est_zero() => Some(b), _ => { let mut a = a; for y in b { if !a.contains(&y) { a.push(y); } } Some(a) } }
}
/// Les morceaux qui varient le plus vite à l'infini.
fn rapides(e: &E, x: &str, p: u32) -> Option<Vec<E>> {
    if !e.contient(x) { return Some(vec![]); }
    match e {
        V(_) => Some(vec![e.clone()]),
        Som(l) | Pro(l) => l.iter().try_fold(vec![], |s, t| plus_vite(s, rapides(t, x, p)?, x, p)),
        Pui(k) if k.1.contient(x) => { let l = ln_de(e); let r = rapides(&l, x, p)?; if matches!(loin(&l, x, p + 1)?, Inf(_)) { plus_vite(vec![e.clone()], r, x, p) } else { Some(r) } }
        Pui(k) => rapides(&k.0, x, p), F(_, u) => rapides(u, x, p), _ => Some(vec![]),
    }
}
/// Limite de e quand x → +∞.
fn loin(e: &E, x: &str, p: u32) -> Option<E> {
    if p > 14 || !depense(200) { return None; }
    let mut e = prepare(e, x); if e.indefini() { return None; }
    if !e.contient(x) { return Some(e); }
    if e == v(x) { return Some(Inf(true)); }
    // Un sinus qui oscille : entre ses deux bornes, la fonction est encadrée.
    let mut osc = None; e.parcourt(&mut |t| if osc.is_none() && let F(Nom::Sin | Nom::Cos, u) = t && u.contient(x) { osc = Some((t.clone(), (**u).clone())); });
    if let Some((t, u)) = osc && matches!(loin(&u, x, p + 1)?, Inf(_)) {
        let s = e.change(&t, &v("§s")); if !reduis(&derive(&derive(&s, "§s"), "§s")).est_zero() { return None; }
        let (a, b) = (loin(&s.remplace("§s", &n(-1)), x, p + 1)?, loin(&s.remplace("§s", &n(1)), x, p + 1)?); return (a == b).then_some(a);
    }
    let mut o = rapides(&e, x, p)?; if o.is_empty() { return None; }
    let mut tours = 0; while o.contains(&v(x)) { let g = exp(&v(x)); e = e.remplace(x, &g); o = o.iter().map(|t| t.remplace(x, &g)).collect(); tours += 1; if tours > 3 { return None; } }
    let g = o.iter().min_by_key(|t| t.poids())?.clone(); let mut h = ln_de(&g);
    match loin(&h, x, p + 1)? { Inf(true) => h = oppose(&h), Inf(false) => {} _ => return None }
    o.sort_by_key(|t| std::cmp::Reverse(t.poids()));
    for t in &o { let k = ln_de(t); let c = loin(&sur(&k, &h), x, p + 1)?; let c = crate::forme::simplifie(&c); c.rationnel()?; let r = reduis(&moins(&k, &fois(&c, &h))); e = e.change(t, &fois(&exp(&r), &puissance(&v("§w"), &c))); }
    let mut n = 3; let s = loop { let s = serie(&e, "§w", &h, x, n)?; if !s.t.is_empty() { break s; } if s.o.is_none() { return Some(n_(0)); } n *= 2; if n > 30 { return None; } };
    let (k, c) = &s.t[0];
    if k.est_zero() { return loin(&reduis(c), x, p + 1); }
    if k.negatif() { return Some(Inf(signe_loin(c, x)? > 0)); }
    Some(n_(0))
}

pub struct Limite { pub gauche: Option<E>, pub droite: Option<E> }
impl Limite { pub fn valeur(&self) -> Option<E> { match (&self.gauche, &self.droite) { (Some(a), Some(b)) => (a == b || pareil(a, b)).then(|| b.clone()), (a, b) => a.clone().or(b.clone()) } } }
/// Points de plus en plus proches de a, d'un seul côté.
fn approche_de(a: &E, droite: bool, k: i32) -> f64 { match a { Inf(s) => { let t = 10f64.powf(if k < 12 { 0.5 + f64::from(k) * 0.5 } else { 7.0 * 1.45f64.powi(k - 12) }); if *s { t } else { -t } } a => { let c = a.valeur().unwrap_or(0.0); let t = 10f64.powf(-0.5 - f64::from(k) * 0.5) * (1.0 + c.abs()); if droite { c + t } else { c - t } } } }
fn existe(e: &E, x: &str, a: &E, droite: bool) -> bool { (2..9).filter(|k| { let t = approche_de(a, droite, *k); !e.evalue(&|s| (s == x).then_some(t).or(Some(1.37))).is_nan() }).count() >= 5 }
/// La valeur trouvée s'accorde-t-elle avec les valeurs de la fonction près du point ?
fn confirme(e: &E, x: &str, a: &E, droite: bool, l: &E) -> bool {
    if e.variables().iter().any(|s| &**s != x) { return true; }
    let f: Vec<f64> = (0..if matches!(a, Inf(_)) { 22 } else { 12 }).map(|k| { let t = approche_de(a, droite, k); e.evalue(&|_| Some(t)) }).filter(|v| v.is_finite()).collect(); if f.len() < 3 { return true; }
    match l { Inf(s) => { let m = f.len(); let g = |v: f64| if *s { v } else { -v }; g(f[m - 1]) > g(f[m / 2]) + 0.1 * f[m / 2].abs() || g(f[m - 1]) > 1e3 || f.iter().any(|v| g(*v) > 1e6) }
        l => { let Some(l) = l.valeur() else { return false }; let d: Vec<f64> = f.iter().map(|v| (v - l).abs()).collect(); let m = d.iter().copied().fold(f64::MAX, f64::min); m < 1e-4 * (1.0 + l.abs()) || m < 0.6 * d[0] } }
}
fn un_cote(e: &E, x: &str, a: &E, droite: bool) -> Option<E> {
    let g = "§x"; let t = inverse(&v(g)); let par = match a { Inf(true) => v(g), Inf(false) => oppose(&v(g)), a => if droite { plus(a, &t) } else { moins(a, &t) } };
    let l = borne(3_000_000, || loin(&e.remplace(x, &par), g, 0))?; let l = if l.infini() { l } else { crate::forme::simplifie(&l) }; if l.indefini() || l.complexe() { return None; }
    confirme(e, x, a, droite, &l).then_some(l)
}
/// Limite de e quand x tend vers a ; `cote` : par la droite (vrai), par la gauche (faux), ou des deux côtés.
pub fn limite(e: &E, x: &str, a: &E, cote: Option<bool>) -> Limite {
    if !e.a(&|t| matches!(t, F(Nom::Signe | Nom::Entiere | Nom::Tan, _))) { let d = e.remplace(x, a); if !d.indefini() && !d.complexe() && [true, false].into_iter().all(|c| cote.is_some_and(|k| k != c) || matches!(a, Inf(_)) && !c || !existe(e, x, a, c) || confirme(e, x, a, c, &d)) { let d = if d.infini() { d } else { crate::forme::simplifie(&d) }; return Limite { gauche: Some(d.clone()), droite: Some(d) }; } }
    if matches!(a, Inf(_)) { let l = un_cote(e, x, a, true); return Limite { gauche: None, droite: l }; }
    let f = |c: bool| if cote.is_none_or(|k| k == c) && existe(e, x, a, c) { un_cote(e, x, a, c) } else { None };
    Limite { gauche: f(false), droite: f(true) }
}
/// Les côtés où la fonction existe : une limite « des deux côtés » ne vaut que si chacun répond.
pub fn cotes(e: &E, x: &str, a: &E) -> (bool, bool) { if matches!(a, Inf(_)) { (false, true) } else { (existe(e, x, a, false), existe(e, x, a, true)) } }
/// Développement limité de e en a, à l'ordre n : les coefficients de (x − a)^k.
pub fn taylor(e: &E, x: &str, a: &E, m: usize) -> Option<Vec<(Q, E)>> {
    let w = "§w"; let f = e.remplace(x, &plus(a, &v(w)));
    let mut k = m + 2; loop { let s = borne(3_000_000, || serie(&f, w, &fonction(Nom::Ln, &v(w)), "§x", k))?; if s.o.as_ref().is_none_or(|o| *o > Q::ent(m as i64)) { return Some(s.t.into_iter().filter(|t| t.0 <= Q::ent(m as i64)).map(|(k, c)| (k, crate::forme::simplifie(&c))).collect()); } k += m + 2; if k > 80 { return None; } }
}
