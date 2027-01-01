//! Des points à la courbe : la courbe de Bézier qui passe à moins d'une tolérance de tous les
//! points (P. J. Schneider, « An algorithm for automatically fitting digitized curves », 1990).
//! Un vrai coin, comme la pointe de |x|, reste un coin.

use crate::geo::{P, dist, fois, moins, plus, scal, unite};

/// Une courbe : son départ, puis ses arcs (premier contrôle, second contrôle, arrivée).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Courbe {
    pub depart: P,
    pub arcs: Vec<[P; 3]>,
}

#[inline(always)]
fn bez(a: P, s: &[P; 3], t: f64) -> P {
    let u = 1.0 - t;
    let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    [0, 1].map(|j| k[0] * a[j] + k[1] * s[0][j] + k[2] * s[1][j] + k[3] * s[2][j])
}

/// Un point est un coin si la direction y change d'un coup, bien plus qu'à ses voisins.
fn coins(l: &[P], cos_coin: f64) -> Vec<usize> {
    let mut r = vec![0];
    for i in 1..l.len() - 1 {
        if scal(unite(moins(l[i], l[i - 1])), unite(moins(l[i + 1], l[i]))) < cos_coin {
            r.push(i);
        }
    }
    r.push(l.len() - 1);
    r
}

/// Direction de la courbe en `i`, vers l'intérieur du morceau : une parabole par trois points.
fn tangente(l: &[P], i: usize, sens: isize) -> P {
    let a = |k: isize| l[(i as isize + sens * k) as usize];
    if l.len() < 3 {
        return unite(moins(a(1), a(0)));
    }
    let (p, q, r) = (a(0), a(1), a(2));
    let (d1, d2) = (dist(p, q).max(1e-9), dist(q, r).max(1e-9));
    let (u, v) = (fois(moins(q, p), 1.0 / d1), fois(moins(r, q), 1.0 / d2));
    let t = unite(moins(u, fois(moins(v, u), d1 / (d1 + d2))));
    if t == [0.0, 0.0] { unite(u) } else { t }
}

/// Le meilleur arc pour des paramètres donnés : moindres carrés sur la longueur des deux poignées.
fn arc(l: &[P], u: &[f64], t1: P, t2: P) -> [P; 3] {
    let (a, b) = (l[0], l[l.len() - 1]);
    let (mut c, mut x) = ([[0.0; 2]; 2], [0.0; 2]);
    for (p, &t) in l.iter().zip(u) {
        let v = 1.0 - t;
        let (b0, b1, b2, b3) = (v * v * v, 3.0 * t * v * v, 3.0 * t * t * v, t * t * t);
        let (a1, a2) = (fois(t1, b1), fois(t2, b2));
        c[0][0] += scal(a1, a1);
        c[0][1] += scal(a1, a2);
        c[1][1] += scal(a2, a2);
        let r = moins(*p, plus(fois(a, b0 + b1), fois(b, b2 + b3)));
        x[0] += scal(a1, r);
        x[1] += scal(a2, r);
    }
    c[1][0] = c[0][1];
    let det = c[0][0] * c[1][1] - c[1][0] * c[0][1];
    let corde = dist(a, b);
    let (mut g, mut h) = (corde / 3.0, corde / 3.0);
    if det.abs() > 1e-12 {
        g = (x[0] * c[1][1] - x[1] * c[0][1]) / det;
        h = (c[0][0] * x[1] - c[1][0] * x[0]) / det;
    }
    // une poignée négative ou démesurée ferait une boucle
    let ok = |z: f64| z > 1e-6 * corde && z < 4.0 * corde;
    if !ok(g) || !ok(h) {
        (g, h) = (corde / 3.0, corde / 3.0);
    }
    [plus(a, fois(t1, g)), plus(b, fois(t2, h)), b]
}

/// Paramètre plus juste : un pas de Newton vers le point le plus proche de la courbe.
#[inline(always)]
fn affine(a: P, s: &[P; 3], p: P, t: f64) -> f64 {
    let d1 = [moins(s[0], a), moins(s[1], s[0]), moins(s[2], s[1])].map(|v| fois(v, 3.0));
    let d2 = [moins(d1[1], d1[0]), moins(d1[2], d1[1])].map(|v| fois(v, 2.0));
    let u = 1.0 - t;
    let q1 = plus(plus(fois(d1[0], u * u), fois(d1[1], 2.0 * u * t)), fois(d1[2], t * t));
    let q2 = plus(fois(d2[0], u), fois(d2[1], t));
    let e = moins(bez(a, s, t), p);
    let den = scal(q1, q1) + scal(e, q2);
    if den.abs() < 1e-12 { t } else { (t - scal(e, q1) / den).clamp(0.0, 1.0) }
}

/// Entre deux points voisins d'un graphe, la courbe reste près de leur corde : le tracé adaptatif a mis un point partout où
/// elle s'en écarte. En pixels. Sans cette limite, une branche presque verticale se bombait, ou revenait en arrière.
const VENTRE: f64 = 0.6;

/// Distance de `p` au segment [a, b].
fn au_segment(p: P, a: P, b: P) -> f64 {
    let v = moins(b, a);
    let t = (scal(moins(p, a), v) / scal(v, v).max(1e-12)).clamp(0.0, 1.0);
    dist(p, plus(a, fois(v, t)))
}

/// `bombe` : écart permis à la corde entre deux points voisins.
struct Reglage {
    tol: f64,
    bombe: f64,
}

fn ajuste(l: &[P], t1: P, t2: P, g: &Reglage, prof: usize, r: &mut Vec<[P; 3]>, travail: &mut [f64]) {
    let n = l.len();
    let (a, b) = (l[0], l[n - 1]);
    if n == 2 || prof == 0 {
        let corde = moins(b, a);
        let d = dist(a, b) / 3.0;
        // une poignée qui s'écarte trop de la corde se raccourcit : la direction reste la même
        let poignee = |t: P| {
            let ecart = (t[0] * corde[1] - t[1] * corde[0]).abs() / 3.0;
            if n == 2 && ecart > g.bombe { d * g.bombe / ecart } else { d }
        };
        r.push([plus(a, fois(t1, poignee(t1))), plus(b, fois(t2, poignee(t2))), b]);
        return;
    }
    let tol = g.tol;
    // Les deux sous-arcs sont calculés successivement. Un seul tableau
    // de paramètres suffit pour toutes les subdivisions de la courbe.
    let u = &mut travail[..n];
    u[0] = 0.;
    for i in 1..n {
        u[i] = u[i - 1] + dist(l[i], l[i - 1]);
    }
    let total = u[n - 1].max(1e-12);
    u.iter_mut().for_each(|x| *x /= total);
    let mut pire = (0.0, n / 2);
    let tol2 = tol * tol;
    for tour in 0..5 {
        let s = arc(l, u, t1, t2);
        pire = (0.0, n / 2);
        for i in 1..n - 1 {
            let v = moins(bez(a, &s, u[i]), l[i]);
            let e = scal(v, v);
            if e > pire.0 {
                pire = (e, i);
            }
        }
        if pire.0 <= tol2 {
            let mut ventre = (g.bombe, 0);
            if g.bombe.is_finite() {
                for i in 1..n {
                    let e = au_segment(bez(a, &s, (u[i - 1] + u[i]) / 2.0), l[i - 1], l[i]);
                    if e > ventre.0 {
                        ventre = (e, i);
                    }
                }
            }
            if ventre.1 == 0 {
                r.push(s);
                return;
            }
            pire.1 = ventre.1;
            break;
        }
        if pire.0 > 144.0 * tol2 || tour == 4 {
            break;
        }
        for i in 1..n - 1 {
            u[i] = affine(a, &s, l[i], u[i]);
        }
    }
    let i = pire.1.clamp(1, n - 2);
    let m = unite(moins(l[i + 1], l[i - 1]));
    let m = if m == [0.0, 0.0] { unite(moins(l[i], l[i - 1])) } else { m };
    ajuste(&l[..=i], t1, fois(m, -1.0), g, prof - 1, r, travail);
    ajuste(&l[i..], m, t2, g, prof - 1, r, travail);
}

/// `tol` : écart permis, en pixels ; `coin` : angle, en degrés, à partir duquel un point est un coin.
pub fn lisse(l: &[P], tol: f64, coin: f64) -> Courbe {
    let mut p: Vec<P> = Vec::with_capacity(l.len());
    for &q in l {
        if !(q[0].is_finite() && q[1].is_finite()) {
            return Courbe::default();
        }
        if p.last().is_none_or(|&z| dist(z, q) > 1e-6) {
            p.push(q);
        }
    }
    if p.len() < 2 {
        return Courbe::default();
    }
    let ferme = p.len() > 3 && dist(p[0], p[p.len() - 1]) < 1e-3;
    let c = coins(&p, coin.to_radians().cos());
    // Avec un grand angle de coin, les points sont ceux de l'auteur, parfois très espacés : rien ne borne le ventre.
    let g = Reglage { tol: tol.max(1e-3), bombe: if coin <= 30.0 { VENTRE } else { f64::INFINITY } };
    let mut arcs = Vec::new();
    let mut travail = vec![0.; p.len()];
    for w in c.windows(2) {
        let m = &p[w[0]..=w[1]];
        let (mut t1, mut t2) = (tangente(m, 0, 1), tangente(m, m.len() - 1, -1));
        // une courbe fermée sans coin se referme sans cassure
        if ferme && c.len() == 2 {
            let t = unite(moins(p[1], p[p.len() - 2]));
            (t1, t2) = (t, fois(t, -1.0));
        }
        ajuste(m, t1, t2, &g, 24, &mut arcs, &mut travail);
    }
    Courbe { depart: p[0], arcs }
}

pub fn en_nombres(c: &Courbe) -> Vec<f64> {
    if c.arcs.is_empty() {
        return Vec::new();
    }
    c.depart.into_iter().chain(c.arcs.iter().flatten().flatten().copied()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trace(f: impl Fn(f64) -> f64, a: f64, b: f64, n: usize, k: f64) -> Vec<P> {
        (0..=n).map(|i| a + (b - a) * i as f64 / n as f64).map(|x| [x * k, -f(x) * k]).collect()
    }
    /// Plus grande distance d'un point fin de la fonction à la courbe lissée.
    fn ecart(c: &Courbe, vrai: &[P]) -> f64 {
        let mut q = vec![c.depart];
        let mut a = c.depart;
        for s in &c.arcs {
            q.extend((1..=80).map(|i| bez(a, s, i as f64 / 80.0)));
            a = s[2];
        }
        vrai.iter()
            .map(|&p| {
                q.windows(2)
                    .map(|w| {
                        let v = moins(w[1], w[0]);
                        let t = (scal(moins(p, w[0]), v) / scal(v, v).max(1e-12)).clamp(0.0, 1.0);
                        dist(p, plus(w[0], fois(v, t)))
                    })
                    .fold(f64::INFINITY, f64::min)
            })
            .fold(0.0, f64::max)
    }

    #[test]
    fn une_courbe_tient_en_peu_d_arcs() {
        for (f, a, b) in [
            ((|x: f64| x.sin()) as fn(f64) -> f64, -6.0, 6.0),
            (|x| x * x * x - 3.0 * x + 2.0, -2.2, 2.2),
            (|x| 12.0 / (x * x + 3.0), -6.0, 6.0),
            (|x| x.sqrt(), 0.0, 6.0),
        ] {
            let c = lisse(&trace(f, a, b, 80, 40.0), 0.12, 24.0);
            assert!(c.arcs.len() <= 16, "{} arcs", c.arcs.len());
            // hors du premier pas de la racine, où quatre-vingts points ne suffisent à personne
            let e = ecart(&c, &trace(f, a + 0.1, b, 900, 40.0));
            assert!(e < 0.5, "écart de {e} px");
        }
    }

    #[test]
    fn un_coin_reste_un_coin() {
        let c = lisse(&trace(|x| x.abs(), -2.0, 2.0, 40, 40.0), 0.1, 24.0);
        assert!(c.arcs.iter().any(|s| dist(s[2], [0.0, 0.0]) < 1e-9), "la pointe est sur la courbe");
        assert!(ecart(&c, &trace(|x| x.abs(), -2.0, 2.0, 400, 40.0)) < 0.05);
    }

    #[test]
    fn un_cercle_se_referme() {
        let l: Vec<P> = (0..=72).map(|i| (i as f64 * 5.0).to_radians()).map(|t| [100.0 * t.cos(), 100.0 * t.sin()]).collect();
        let c = lisse(&l, 0.1, 24.0);
        assert!(c.arcs.len() <= 8 && dist(c.depart, c.arcs[c.arcs.len() - 1][2]) < 1e-3);
        let (a, b) = (moins(c.arcs[0][0], c.depart), moins(c.depart, c.arcs[c.arcs.len() - 1][1]));
        assert!(scal(unite(a), unite(b)) > 0.9999, "pas de cassure au raccord");
    }

    #[test]
    fn une_branche_presque_verticale_ne_se_bombe_pas() {
        // sin(1/x) près de 0,1 : soixante pixels de haut, un de large, et un seul segment entre deux points
        let l = [[4.0, 21.76], [5.07, -39.97], [5.43, -35.47], [5.9, -19.05], [6.85, 17.17], [8.28, 39.71], [9.7, 33.27]];
        let c = lisse(&l, 0.12, 24.0);
        let mut a = c.depart;
        for s in &c.arcs {
            for i in 0..=40 {
                let p = bez(a, s, i as f64 / 40.0);
                let e = l.windows(2).map(|w| au_segment(p, w[0], w[1])).fold(f64::INFINITY, f64::min);
                assert!(e < 1.0, "écart de {e} px");
            }
            a = s[2];
        }
    }

    #[test]
    fn valeurs_impossibles() {
        assert_eq!(lisse(&[[0.0, 0.0], [f64::NAN, 1.0]], 0.1, 24.0), Courbe::default());
        assert_eq!(lisse(&[[1.0, 1.0], [1.0, 1.0]], 0.1, 24.0), Courbe::default());
    }
}
