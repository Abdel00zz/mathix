//! Réunion, intersection et différence de deux formes planes. Les bords restent de vraies courbes :
//! ils sont coupés là où ils se croisent, puis on garde les morceaux utiles et on les remet bout à bout.
use super::geometrie::{P3, bezier, distance, entre, moins, morceau, plus, segment, sous_chemins};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Operation { Reunion, Intersection, Difference }

type Cubique = [P3; 4];
#[derive(Clone, Copy, PartialEq)]
enum Cote { Dedans, Dehors, Bord(bool) }

/// En deçà, deux points sont le même point.
const PRES: f64 = 1e-6;

fn cubiques(l: &[P3]) -> Vec<Cubique> { l.as_chunks::<4>().0.to_vec() }
fn derive(c: &Cubique, t: f64) -> P3 {
    let u = 1.0 - t;
    let k = [u * u, 2.0 * u * t, t * t];
    [0, 1, 2].map(|i| 3.0 * (k[0] * (c[1][i] - c[0][i]) + k[1] * (c[2][i] - c[1][i]) + k[2] * (c[3][i] - c[2][i])))
}
fn croix(a: P3, b: P3) -> f64 { a[0] * b[1] - a[1] * b[0] }
fn droite(c: &Cubique) -> bool { let d = moins(c[3], c[0]); croix(d, moins(c[1], c[0])).abs() + croix(d, moins(c[2], c[0])).abs() < 1e-12 }
fn retourne(l: &mut [Cubique]) { l.reverse(); for c in l { c.reverse(); } }

/// Aire signée d'un contour fermé, exacte pour des cubiques (formule de Green).
pub fn aire(l: &[P3]) -> f64 {
    cubiques(l).iter().map(|c| {
        // Quadrature de Gauss à trois points : exacte jusqu'au degré cinq, celui de x·y'.
        [(0.112_701_665_379_258_3, 5.0 / 18.0), (0.5, 4.0 / 9.0), (0.887_298_334_620_741_7, 5.0 / 18.0)].iter().map(|(t, k)| k * croix(bezier(c, *t), derive(c, *t))).sum::<f64>() / 2.0
    }).sum()
}

/// Nombre de tours du bord autour de `p`, par les traversées exactes d'une demi-droite horizontale.
fn tours(l: &[Cubique], p: P3) -> i32 {
    let mut n = 0;
    for c in l {
        if c.iter().all(|q| q[1] < p[1]) || c.iter().all(|q| q[1] > p[1]) || c.iter().all(|q| q[0] < p[0]) { continue; }
        // La hauteur est monotone entre deux zéros de sa dérivée.
        let y = c.map(|q| q[1]);
        let (a, b, d) = (y[3] - 3.0 * y[2] + 3.0 * y[1] - y[0], 2.0 * (y[2] - 2.0 * y[1] + y[0]), y[1] - y[0]);
        let mut coupes = vec![0.0, 1.0];
        if a.abs() < 1e-12 { if b.abs() > 1e-12 { coupes.push(-d / b); } } else { let e = b * b - 4.0 * a * d; if e > 0.0 { let r = e.sqrt(); coupes.extend([(-b - r) / (2.0 * a), (-b + r) / (2.0 * a)]); } }
        coupes.retain(|t| (0.0..=1.0).contains(t));
        coupes.sort_by(f64::total_cmp);
        for w in coupes.windows(2) {
            let (mut u, mut v) = (w[0], w[1]);
            let (yu, yv) = (bezier(c, u)[1], bezier(c, v)[1]);
            let monte = yu <= p[1] && yv > p[1];
            if !monte && !(yv <= p[1] && yu > p[1]) { continue; }
            for _ in 0..48 { let m = (u + v) / 2.0; if (bezier(c, m)[1] <= p[1]) == monte { u = m; } else { v = m; } }
            if bezier(c, u)[0] > p[0] { n += if monte { 1 } else { -1 }; }
        }
    }
    n
}

/// Le point de `c` le plus proche de `p` : paramètre et distance.
fn projette(c: &Cubique, p: P3) -> (f64, f64) {
    let e = |t: f64| distance(bezier(c, t), p);
    let k = (0..=16).min_by(|a, b| e(f64::from(*a) / 16.0).total_cmp(&e(f64::from(*b) / 16.0))).unwrap_or(0);
    let (mut a, mut b) = ((f64::from(k) - 1.0).max(0.0) / 16.0, (f64::from(k) + 1.0).min(16.0) / 16.0);
    for _ in 0..40 { let (x, y) = (a + (b - a) / 3.0, b - (b - a) / 3.0); if e(x) < e(y) { b = y; } else { a = x; } }
    let t = (a + b) / 2.0;
    [0.0, t, 1.0].into_iter().map(|t| (t, e(t))).min_by(|x, y| x.1.total_cmp(&y.1)).unwrap_or((t, e(t)))
}

/// Contours fermés, le plein à gauche : le tour extérieur dans un sens, les trous dans l'autre.
fn range(l: &[P3]) -> Vec<Cubique> {
    let mut tours_: Vec<Vec<Cubique>> = Vec::new();
    for r in sous_chemins(l) {
        let l = &l[r];
        let mut c: Vec<Cubique> = cubiques(l).into_iter().filter(|c| distance(c[0], c[3]) + distance(c[0], c[1]) + distance(c[2], c[3]) > PRES).collect();
        let (Some(a), Some(b)) = (c.first().map(|c| c[0]), c.last().map(|c| c[3])) else { continue };
        if distance(a, b) > PRES { c.push(segment(b, a)); }
        tours_.push(c);
    }
    let sens: Vec<f64> = tours_.iter().map(|c| aire(c.as_flattened())).collect();
    for i in 0..tours_.len() {
        let p = bezier(&tours_[i][0], 0.437);
        let trou = (0..tours_.len()).filter(|j| *j != i && sens[*j].abs() > sens[i].abs() && tours(&tours_[*j], p) != 0).count() % 2 == 1;
        if (sens[i] < 0.0) != trou { retourne(&mut tours_[i]); }
    }
    tours_.into_iter().flatten().collect()
}

fn boite(c: &[P3]) -> [f64; 4] { c.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]) }
fn loin(a: [f64; 4], b: [f64; 4]) -> bool { a[2] < b[0] - PRES || b[2] < a[0] - PRES || a[3] < b[1] - PRES || b[3] < a[1] - PRES }

/// Paramètres où deux cubiques se croisent.
fn croisements(c: &Cubique, d: &Cubique) -> Vec<(f64, f64)> {
    let mut r: Vec<(f64, f64)> = Vec::new();
    if loin(boite(c), boite(d)) { return r; }
    let (n, m) = (if droite(c) { 1 } else { 16 }, if droite(d) { 1 } else { 16 });
    let points = |c: &Cubique, n: usize| (0..=n).map(|i| bezier(c, i as f64 / n as f64)).collect::<Vec<_>>();
    let (p, q) = (points(c, n), points(d, m));
    for i in 0..n { for j in 0..m {
        let (a, b, e, f) = (p[i], p[i + 1], q[j], q[j + 1]);
        let (u, v) = (moins(b, a), moins(f, e));
        let k = croix(u, v);
        // La corde s'écarte un peu de l'arc : on accepte un léger dépassement, Newton tranche ensuite.
        let marge = if n + m > 2 { 0.2 } else { 1e-9 };
        if k.abs() < 1e-14 { continue; }
        let (s, t) = (croix(moins(e, a), v) / k, croix(moins(e, a), u) / k);
        if s < -marge || s > 1.0 + marge || t < -marge || t > 1.0 + marge { continue; }
        let (mut s, mut t) = ((i as f64 + s) / n as f64, (j as f64 + t) / m as f64);
        for _ in 0..12 {
            let (x, u, v) = (moins(bezier(d, t), bezier(c, s)), derive(c, s), derive(d, t));
            let k = croix(u, v);
            if k.abs() < 1e-14 { break; }
            (s, t) = ((s + croix(x, v) / k).clamp(-0.1, 1.1), (t + croix(x, u) / k).clamp(-0.1, 1.1));
        }
        let dedans = |x: f64| (-1e-7..=1.0 + 1e-7).contains(&x);
        if dedans(s) && dedans(t) && distance(bezier(c, s), bezier(d, t)) < PRES && !r.iter().any(|x| (x.0 - s).abs() < 1e-7) { r.push((s, t)); }
    } }
    r
}

/// Coupe chaque bord à tous les croisements, et là où finit un morceau de l'autre (bords communs).
fn coupe(a: &[Cubique], b: &[Cubique]) -> (Vec<Cubique>, Vec<Cubique>) {
    let (mut x, mut y) = (vec![Vec::new(); a.len()], vec![Vec::new(); b.len()]);
    for (i, c) in a.iter().enumerate() { for (j, d) in b.iter().enumerate() {
        for (s, t) in croisements(c, d) { x[i].push(s); y[j].push(t); }
        if loin(boite(c), boite(d)) { continue; }
        for p in [d[0], d[3]] { let (t, e) = projette(c, p); if e < PRES { x[i].push(t); } }
        for p in [c[0], c[3]] { let (t, e) = projette(d, p); if e < PRES { y[j].push(t); } }
    } }
    let taille = |l: &[Cubique], t: Vec<Vec<f64>>| {
        let mut r = Vec::new();
        for (c, mut t) in l.iter().zip(t) {
            t.sort_by(f64::total_cmp);
            let mut debut = 0.0;
            let mut p = c[0];
            for t in t.into_iter().filter(|t| *t < 1.0).chain([1.0]) {
                let q = bezier(c, t);
                if t < 1.0 && (distance(p, q) < 2.0 * PRES || distance(q, c[3]) < 2.0 * PRES) { continue; }
                r.push(morceau(c, debut, t));
                (debut, p) = (t, q);
            }
        }
        r
    };
    (taille(a, x), taille(b, y))
}

fn cote(c: &Cubique, autre: &[Cubique]) -> Cote {
    for t in [0.437, 0.681] {
        let p = bezier(c, t);
        let proche = autre.iter().filter(|d| !loin([p[0], p[1], p[0], p[1]], boite(&d[..]))).map(|d| (d, projette(d, p))).min_by(|x, y| x.1.1.total_cmp(&y.1.1));
        match proche {
            Some((d, (u, e))) if e < 2.0 * PRES => if t > 0.5 { let (x, y) = (derive(c, t), derive(d, u)); return Cote::Bord(x[0] * y[0] + x[1] * y[1] > 0.0); },
            _ => return if tours(autre, p) != 0 { Cote::Dedans } else { Cote::Dehors },
        }
    }
    Cote::Dehors
}

/// Remet les morceaux bout à bout en contours fermés.
fn enchaine(mut l: Vec<Cubique>) -> Vec<P3> {
    let mut r: Vec<P3> = Vec::new();
    while let Some(premier) = l.pop() {
        let depart = premier[0];
        let mut fin = premier[3];
        r.extend(premier);
        while distance(fin, depart) > 20.0 * PRES {
            let Some(k) = (0..l.len()).min_by(|a, b| distance(l[*a][0], fin).total_cmp(&distance(l[*b][0], fin))) else { break };
            if distance(l[k][0], fin) > 1e-3 { break; }
            let mut c = l.swap_remove(k);
            // Le raccord est exact : aucun trou, si petit soit-il.
            let d = moins(fin, c[0]);
            (c[0], c[1]) = (fin, plus(c[1], d));
            fin = c[3];
            r.extend(c);
        }
        let n = r.len();
        if distance(fin, depart) <= 20.0 * PRES { r[n - 1] = depart; } else { r.extend(segment(fin, depart)); }
    }
    r
}

pub fn combine(a: &[P3], b: &[P3], op: Operation) -> Vec<P3> {
    let (a, b) = (range(a), range(b));
    let (x, y) = coupe(&a, &b);
    let mut l: Vec<Cubique> = x.into_iter().filter(|c| match (op, cote(c, &b)) {
        (Operation::Intersection, Cote::Dedans) | (Operation::Reunion | Operation::Difference, Cote::Dehors) => true,
        (o, Cote::Bord(meme)) => meme == (o != Operation::Difference),
        _ => false,
    }).collect();
    let mut m: Vec<Cubique> = y.into_iter().filter(|c| cote(c, &a) == if op == Operation::Reunion { Cote::Dehors } else { Cote::Dedans }).collect();
    if op == Operation::Difference { retourne(&mut m); }
    // Les morceaux sont pris par la fin : l'ordre rendu suit celui du premier bord.
    l.extend(m);
    l.reverse();
    enchaine(l)
}

/// Ce que l'une des formes couvre, mais pas les deux.
pub fn exclusion(a: &[P3], b: &[P3]) -> Vec<P3> {
    let mut l = combine(a, b, Operation::Difference);
    l.extend(combine(b, a, Operation::Difference));
    l
}

/// Tracé un peu simplifié : deux segments alignés à la suite n'en font qu'un.
pub fn simplifie(l: &[P3]) -> Vec<P3> {
    let mut r: Vec<P3> = Vec::new();
    for c in cubiques(l) {
        let n = r.len();
        if n >= 4 && droite(&c) && distance(r[n - 1], c[0]) < 1e-9 {
            let d: Cubique = [r[n - 4], r[n - 3], r[n - 2], r[n - 1]];
            let (u, v) = (moins(d[3], d[0]), moins(c[3], c[0]));
            if droite(&d) && croix(u, v).abs() < 1e-9 && u[0] * v[0] + u[1] * v[1] > 0.0 { let (a, b) = (d[0], c[3]); r.truncate(n - 4); r.extend([a, entre(a, b, 1.0 / 3.0), entre(a, b, 2.0 / 3.0), b]); continue; }
        }
        r.extend(c);
    }
    r
}

#[cfg(test)]
mod tests {
    use super::super::geometrie::{arc, brisee, sous_chemins};
    use super::*;
    use std::f64::consts::{PI, TAU};
    use Operation::{Difference, Intersection, Reunion};

    fn rect(x: f64, y: f64, l: f64, h: f64) -> Vec<P3> { brisee(&[[x, y, 0.0], [x + l, y, 0.0], [x + l, y + h, 0.0], [x, y + h, 0.0]], true) }
    fn vaut(l: &[P3], a: f64) { let x = aire(l); assert!((x - a).abs() < 2e-3, "aire {x} au lieu de {a}"); }

    #[test]
    fn deux_cercles_donnent_une_lentille() {
        let (a, b) = (arc([-0.5, 0.0, 0.0], 1.0, 0.0, TAU), arc([0.5, 0.0, 0.0], 1.0, 0.0, TAU));
        let lentille = 2.0 * PI / 3.0 - 3f64.sqrt() / 2.0;
        vaut(&combine(&a, &b, Intersection), lentille);
        vaut(&combine(&a, &b, Reunion), TAU - lentille);
        vaut(&combine(&a, &b, Difference), PI - lentille);
        vaut(&exclusion(&a, &b), TAU - 2.0 * lentille);
        assert_eq!(sous_chemins(&combine(&a, &b, Intersection)).len(), 1);
    }

    #[test]
    fn les_bords_communs_ne_genent_pas() {
        let (a, b) = (rect(0.0, 0.0, 2.0, 2.0), rect(2.0, 0.0, 1.0, 2.0));
        let u = simplifie(&combine(&a, &b, Reunion));
        vaut(&u, 6.0);
        assert_eq!(sous_chemins(&u).len(), 1, "le côté commun disparaît");
        assert!(combine(&a, &b, Intersection).is_empty());
        vaut(&combine(&a, &b, Difference), 4.0);
        // Une forme avec elle-même, puis avec un coin partagé.
        vaut(&combine(&a, &a, Reunion), 4.0);
        vaut(&combine(&a, &a, Intersection), 4.0);
        assert!(combine(&a, &a, Difference).is_empty());
        let c = rect(0.0, 0.0, 1.0, 1.0);
        vaut(&combine(&a, &c, Difference), 3.0);
        vaut(&combine(&a, &c, Intersection), 1.0);
        vaut(&combine(&a, &c, Reunion), 4.0);
    }

    #[test]
    fn dedans_dehors_et_trous() {
        let (a, b, c) = (arc([0.0; 3], 2.0, 0.0, TAU), arc([0.0; 3], 1.0, 0.0, -TAU), arc([9.0, 0.0, 0.0], 1.0, 0.0, TAU));
        let anneau = combine(&a, &b, Difference);
        vaut(&anneau, 3.0 * PI);
        assert_eq!(sous_chemins(&anneau).len(), 2);
        vaut(&combine(&anneau, &rect(0.0, -5.0, 5.0, 10.0), Intersection), 1.5 * PI);
        vaut(&combine(&anneau, &b, Reunion), 4.0 * PI);
        vaut(&combine(&a, &c, Reunion), 5.0 * PI);
        assert!(combine(&a, &c, Intersection).is_empty());
    }

    /// Sur des formes tirées au sort, les aires suivent toujours les règles des ensembles.
    #[test]
    fn les_aires_suivent_les_regles_des_ensembles() {
        let mut g = 12345u64;
        let mut tire = move |a: f64, b: f64| { g = g.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407); a + (b - a) * ((g >> 33) as f64 / (1u64 << 31) as f64) };
        for k in 0..600 {
            let mut forme = |k: usize| -> Vec<P3> {
                let c = [tire(-1.0, 1.0), tire(-1.0, 1.0), 0.0];
                if k.is_multiple_of(2) { let e = tire(0.4, 1.6); arc(c, tire(0.3, 1.5), tire(0.0, 6.0), TAU).into_iter().map(|p| [p[0], c[1] + e * (p[1] - c[1]), 0.0]).collect() }
                else { let n = 3 + k % 5; let d = tire(0.0, 6.0); let r = tire(0.4, 1.6); brisee(&(0..n).map(|i| { let t = d + TAU * i as f64 / n as f64; [c[0] + r * t.cos(), c[1] + r * t.sin(), 0.0] }).collect::<Vec<_>>(), true) }
            };
            let (a, b) = (forme(k), forme(k / 2));
            let (x, y) = (aire(&a).abs(), aire(&b).abs());
            let (u, i, d, e) = (aire(&combine(&a, &b, Reunion)), aire(&combine(&a, &b, Intersection)), aire(&combine(&a, &b, Difference)), aire(&exclusion(&a, &b)));
            assert!((u + i - x - y).abs() < 1e-5 && (d + i - x).abs() < 1e-5 && (e + i - u).abs() < 1e-5, "tirage {k} : {x} {y} -> {u} {i} {d} {e}");
        }
    }
}
