//! Peindre une surface en douceur. Chaque facette est découpée le long de ses lignes d'égale teinte et
//! d'égale lumière ; les morceaux de même couleur qui se touchent n'en font plus qu'un, d'un seul contour.
//! L'ordre de profondeur est respecté : seules les facettes qui ne se recouvrent pas se mélangent.
use crate::surface::Lecteur;
use std::collections::BTreeMap;

/// Écran, teinte (0 à 1), lumière (−1 à 1).
type Point = [f64; 4];
type P2 = [f64; 2];
/// Finesse de l'écran : un centième de pixel.
const GRAIN: f64 = 100.;

/// Point de l'arête où la grandeur `c` vaut `k`. Les deux facettes voisines trouvent le même.
fn passage(a: &Point, b: &Point, c: usize, k: f64) -> Point {
    let (a, b) = if (a[0], a[1]) <= (b[0], b[1]) { (a, b) } else { (b, a) };
    let t = (k - a[c]) / (b[c] - a[c]);
    let mut p: Point = std::array::from_fn(|i| a[i] + t * (b[i] - a[i]));
    p[c] = k;
    p
}
/// Garde la partie où `s·(p[c] − k) ≥ 0`.
fn garde(l: &[Point], c: usize, k: f64, s: f64) -> Vec<Point> {
    let mut r = Vec::with_capacity(l.len() + 2);
    for (i, p) in l.iter().enumerate() {
        let q = &l[(i + 1) % l.len()];
        let (a, b) = (s * (p[c] - k), s * (q[c] - k));
        if a >= 0. { r.push(*p); }
        if a * b < 0. { r.push(passage(p, q, c, k)); }
    }
    r
}
/// Tranches de `l` entre deux multiples consécutifs de 1/n : (numéro, morceau).
fn tranches(l: Vec<Point>, c: usize, bas: f64, haut: f64, n: usize) -> Vec<(usize, Vec<Point>)> {
    let pas = (haut - bas) / n as f64;
    let rang = |x: f64| ((x - bas) / pas).clamp(0., n as f64 - 1e-9);
    let (a, b) = l.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[c]), b.max(p[c])));
    let (i, j) = (rang(a) as usize, rang(b) as usize);
    if i == j { return vec![(i, l)]; }
    (i..=j).map(|k| {
        let bas_k = if k == i { l.clone() } else { garde(&l, c, bas + k as f64 * pas, 1.) };
        (k, if k == j || bas_k.len() < 3 { bas_k } else { garde(&bas_k, c, bas + (k + 1) as f64 * pas, -1.) })
    }).filter(|(_, m)| m.len() > 2).collect()
}

fn tour(o: P2, a: P2, b: P2) -> f64 { (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]) }
fn enveloppe(mut p: Vec<P2>) -> Vec<P2> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let mut r: Vec<P2> = Vec::with_capacity(2 * p.len());
    for sens in 0..2 {
        let d = r.len();
        for &q in &p {
            while r.len() >= d + 2 && tour(r[r.len() - 2], r[r.len() - 1], q) <= 0. { r.pop(); }
            r.push(q);
        }
        r.pop();
        if sens == 0 { p.reverse(); }
    }
    r
}
/// Deux convexes se recouvrent-ils de plus d'un vingtième de pixel ? Un côté commun ne compte pas.
fn recouvre(a: &[P2], b: &[P2]) -> bool {
    [(a, b), (b, a)].iter().all(|(a, b)| (0..a.len()).all(|i| {
        let (p, q) = (a[i], a[(i + 1) % a.len()]);
        let l = ((q[0] - p[0]).powi(2) + (q[1] - p[1]).powi(2)).sqrt();
        l < 1e-9 || b.iter().map(|&x| tour(p, q, x) / l).fold(f64::MIN, f64::max) > 0.05
    }))
}

/// L'étage de chaque facette : au-dessus de toutes celles, déjà peintes, qu'elle recouvre.
fn etages(f: &[Vec<P2>]) -> Vec<usize> {
    let boite = |l: &[P2]| l.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
    let b: Vec<[f64; 4]> = f.iter().map(|l| boite(l)).collect();
    let t = b.iter().filter(|b| b[2] >= b[0]).fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |t, b| [t[0].min(b[0]), t[1].min(b[1]), t[2].max(b[2]), t[3].max(b[3])]);
    const N: usize = 48;
    let case = |x: f64, k: usize| (((x - t[k]) / (t[k + 2] - t[k]).max(1e-9) * N as f64) as usize).min(N - 1);
    let (mut grille, mut r, mut vu) = (vec![Vec::<usize>::new(); N * N], vec![0; f.len()], vec![usize::MAX; f.len()]);
    for i in 0..f.len() {
        if f[i].len() < 3 { continue; }
        let mut e = 0;
        for x in case(b[i][0], 0)..=case(b[i][2], 0) {
            for y in case(b[i][1], 1)..=case(b[i][3], 1) {
                let c = &mut grille[x * N + y];
                for &j in c.iter() {
                    if vu[j] == i || r[j] < e { continue; }
                    vu[j] = i;
                    if b[i][0] < b[j][2] && b[j][0] < b[i][2] && b[i][1] < b[j][3] && b[j][1] < b[i][3] && recouvre(&f[i], &f[j]) { e = r[j] + 1; }
                }
                c.push(i);
            }
        }
        r[i] = e;
    }
    r
}

type Coin = (i64, i64);
/// Les côtés d'une même couleur : deux côtés opposés s'annulent, il ne reste que le tour.
#[derive(Default)]
struct Tache(BTreeMap<(Coin, Coin), u32>);
impl Tache {
    fn ajoute(&mut self, l: &[Point]) {
        let mut c: Vec<Coin> = l.iter().map(|p| ((p[0] * GRAIN).round() as i64, (p[1] * GRAIN).round() as i64)).collect();
        c.dedup();
        while c.len() > 1 && c.first() == c.last() { c.pop(); }
        let n = c.len();
        let aire: i64 = (0..n).map(|i| c[i].0 * c[(i + 1) % n].1 - c[(i + 1) % n].0 * c[i].1).sum();
        if n < 3 || aire == 0 { return; }
        if aire < 0 { c.reverse(); }
        for i in 0..n {
            let (a, b) = (c[i], c[(i + 1) % n]);
            if let Some(k) = self.0.get_mut(&(b, a)) {
                *k -= 1;
                if *k == 0 { self.0.remove(&(b, a)); }
            } else { *self.0.entry((a, b)).or_default() += 1; }
        }
    }
    /// Suit les côtés restants jusqu'à refermer chaque boucle, puis ôte les points alignés.
    fn boucles(self) -> Vec<Vec<Coin>> {
        let mut suite: BTreeMap<Coin, Vec<Coin>> = BTreeMap::new();
        for ((a, b), k) in self.0 { for _ in 0..k { suite.entry(a).or_default().push(b); } }
        let mut r = Vec::new();
        while let Some((&d, _)) = suite.iter().next() {
            let (mut l, mut p) = (vec![d], d);
            while let Some(v) = suite.get_mut(&p) {
                let Some(q) = v.pop() else { break };
                if v.is_empty() { suite.remove(&p); }
                if q == d { break; }
                l.push(q);
                p = q;
            }
            let l = allege(&l);
            if l.len() > 2 { r.push(l); }
        }
        r
    }
}
fn allege(l: &[Coin]) -> Vec<Coin> {
    let mut r: Vec<Coin> = Vec::with_capacity(l.len());
    for (i, &p) in l.iter().enumerate() {
        let q = l[(i + 1) % l.len()];
        if let Some(&a) = r.last() {
            let f = |x: Coin| [x.0 as f64, x.1 as f64];
            let (u, v) = ((p.0 - a.0, p.1 - a.1), (q.0 - p.0, q.1 - p.1));
            let d = ((q.0 - a.0) as f64).hypot((q.1 - a.1) as f64);
            // Trois centièmes de pixel, et seulement si l'on continue dans le même sens.
            if u.0 * v.0 + u.1 * v.1 > 0 && tour(f(a), f(p), f(q)).abs() < 3. * d { continue; }
        }
        r.push(p);
    }
    r
}

/// Opération 14 : [nuances de teinte, nuances de lumière, nb sommets, nb facettes,
/// (x, y, teinte, lumière, côté vu)…, (i, j, k, l, nb points, points 2D…)…] en pixels, du fond vers l'œil
/// → [nb taches, (nuance de teinte, nuance de lumière, nb boucles, (nb points, x, y…)…)…].
/// `côté vu` est la normale projetée sur le regard : la face que l'on voit reçoit la lumière.
pub fn peint(q: &[f64]) -> Option<Vec<f64>> {
    let mut q = Lecteur(q);
    let (nt, nl, nv, nf) = (q.n(256)?.max(1), q.n(256)?.max(1), q.n(100_000)?, q.n(100_000)?);
    let v: Vec<[f64; 5]> = (0..nv).map(|_| q.liste()).collect::<Option<_>>()?;
    if v.iter().any(|p| p[0].abs() > 1e6 || p[1].abs() > 1e6) { return None; }
    let mut faces = Vec::with_capacity(nf);
    for _ in 0..nf {
        let mut s = [[0.; 5]; 4];
        for x in &mut s { *x = *v.get(q.n(nv)?)?; }
        let signe = if s.iter().map(|p| p[4]).sum::<f64>() < 0. { -1. } else { 1. };
        let coins: Vec<Point> = s.iter().map(|p| [p[0], p[1], p[2].clamp(0., 1.), (signe * p[3]).clamp(-1., 1.)]).collect();
        let c = q.n(64)?;
        if c == 0 { faces.push(coins); continue; }
        // Facette entamée par une autre surface : teinte et lumière varient comme sur la facette entière.
        let (o, a, b) = (coins[0], coins[1], coins[3]);
        let (d, moy) = (tour([o[0], o[1]], [a[0], a[1]], [b[0], b[1]]), |k: usize| coins.iter().map(|p| p[k]).sum::<f64>() / 4.);
        let mut l = Vec::with_capacity(c);
        for _ in 0..c {
            let p: P2 = q.liste()?;
            if p.iter().any(|x| x.abs() > 1e6) { return None; }
            let (s, t) = (tour([o[0], o[1]], p, [b[0], b[1]]) / d, tour([o[0], o[1]], [a[0], a[1]], p) / d);
            let sur = |k: usize, m: f64| if d.abs() < 1e-3 { moy(k) } else { (o[k] + s * (a[k] - o[k]) + t * (b[k] - o[k])).clamp(m, 1.) };
            l.push([p[0], p[1], sur(2, 0.), sur(3, -1.)]);
        }
        faces.push(l);
    }
    let e = etages(&faces.iter().map(|l| enveloppe(l.iter().map(|p| [p[0], p[1]]).collect())).collect::<Vec<_>>());
    let mut taches: BTreeMap<(usize, usize, usize), Tache> = BTreeMap::new();
    for (l, e) in faces.into_iter().zip(e) {
        for (t, m) in tranches(l, 2, 0., 1., nt) {
            for (b, m) in tranches(m, 3, -1., 1., nl) { taches.entry((e, t, b)).or_default().ajoute(&m); }
        }
    }
    let mut r = vec![0.];
    for ((_, t, b), x) in taches {
        let l = x.boucles();
        if l.is_empty() { continue; }
        r[0] += 1.;
        r.extend([t as f64, b as f64, l.len() as f64]);
        for l in l {
            r.push(l.len() as f64);
            r.extend(l.iter().flat_map(|p| [p.0 as f64 / GRAIN, p.1 as f64 / GRAIN]));
        }
    }
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une grille plate de n × n facettes de 10 pixels, teinte selon x.
    fn grille(n: usize, nt: f64, decale: f64) -> Vec<f64> {
        let mut q = vec![nt, 1., ((n + 1) * (n + 1)) as f64, (n * n) as f64];
        for i in 0..=n { for j in 0..=n { q.extend([10. * i as f64 + decale, 10. * j as f64, i as f64 / n as f64, 0., 1.]); } }
        for i in 0..n { for j in 0..n { let a = i * (n + 1) + j; q.extend([a, a + n + 1, a + n + 2, a + 1, 0].map(|x| x as f64)); } }
        q
    }
    fn lis(r: &[f64]) -> Vec<(usize, usize, Vec<Vec<P2>>)> {
        let mut q = Lecteur(r);
        let n = q.n(100_000).unwrap();
        let l = (0..n).map(|_| (q.n(256).unwrap(), q.n(256).unwrap(), (0..q.n(100_000).unwrap()).map(|_| (0..q.n(100_000).unwrap()).map(|_| q.liste().unwrap()).collect()).collect())).collect();
        assert!(q.0.is_empty());
        l
    }
    fn aire(l: &[P2]) -> f64 { (0..l.len()).map(|i| tour([0., 0.], l[i], l[(i + 1) % l.len()])).sum::<f64>() / 2. }

    #[test]
    fn une_couleur_un_seul_contour() {
        let t = lis(&peint(&grille(8, 1., 0.)).unwrap());
        assert_eq!((t.len(), t[0].2.len(), t[0].2[0].len()), (1, 1, 4), "{t:?}");
        assert!((aire(&t[0].2[0]) - 6400.).abs() < 1e-6);
    }
    #[test]
    fn les_bandes_recouvrent_tout_sans_se_chevaucher() {
        let t = lis(&peint(&grille(8, 5., 3.3)).unwrap());
        assert_eq!(t.iter().map(|x| x.0).collect::<Vec<_>>(), [0, 1, 2, 3, 4]);
        for (_, _, b) in &t { assert_eq!(b.len(), 1); assert!((aire(&b[0]) - 1280.).abs() < 0.1); }
    }
    #[test]
    fn l_ordre_est_garde_quand_deux_facettes_se_recouvrent() {
        // Une facette sombre, une claire par-dessus, puis une sombre au-dessus des deux : trois étages.
        let mut q = vec![2., 1., 12., 3.];
        for (d, t) in [(0., 0.2), (3., 0.8), (6., 0.2)] { for (x, y) in [(0., 0.), (10., 0.), (10., 10.), (0., 10.)] { q.extend([x + d, y + d, t, 0., 1.]); } }
        for f in 0..3 { q.extend([4 * f, 4 * f + 1, 4 * f + 2, 4 * f + 3, 0].map(|x| x as f64)); }
        assert_eq!(lis(&peint(&q).unwrap()).iter().map(|x| x.0).collect::<Vec<_>>(), [0, 1, 0]);
    }
    #[test]
    fn la_face_vue_est_eclairee() {
        let mut q = vec![1., 4., 4., 1.];
        for (x, y) in [(0., 0.), (10., 0.), (10., 10.), (0., 10.)] { q.extend([x, y, 0., -0.9, -1.]); }
        q.extend([0., 1., 2., 3., 0.]);
        assert_eq!(lis(&peint(&q).unwrap())[0].1, 3);
    }
    #[test]
    fn demandes_refusees() {
        assert!(peint(&[]).is_none() && peint(&[1., 1., 1., 1., 0., 0., 0., 0., 0., 0., 1., 2., 3., 0.]).is_none());
        assert_eq!(peint(&[1., 1., 0., 0.]), Some(vec![0.]));
    }
}
