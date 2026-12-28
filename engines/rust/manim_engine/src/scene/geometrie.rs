//! Points de l'espace et tracés de Bézier. Un tracé est, comme dans Manim, une suite de cubiques de
//! quatre points ; deux cubiques qui ne se touchent pas commencent un autre sous-chemin.
use std::f64::consts::{PI, TAU};
use std::ops::Range;

pub type P3 = [f64; 3];
pub const O: P3 = [0.0; 3];

pub fn plus(a: P3, b: P3) -> P3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn moins(a: P3, b: P3) -> P3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn fois(a: P3, k: f64) -> P3 { [a[0] * k, a[1] * k, a[2] * k] }
pub fn scalaire(a: P3, b: P3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn vectoriel(a: P3, b: P3) -> P3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn norme(a: P3) -> f64 { scalaire(a, a).sqrt() }
pub fn distance(a: P3, b: P3) -> f64 { norme(moins(a, b)) }
pub fn unitaire(a: P3) -> P3 { let n = norme(a); if n > 1e-12 { fois(a, 1.0 / n) } else { O } }
pub fn mele(a: f64, b: f64, t: f64) -> f64 { a + (b - a) * t }
pub fn entre(a: P3, b: P3, t: f64) -> P3 { [mele(a[0], b[0], t), mele(a[1], b[1], t), mele(a[2], b[2], t)] }
pub fn angle_de(a: P3) -> f64 { a[1].atan2(a[0]) }
/// Quart de tour direct dans le plan.
pub fn normale(a: P3) -> P3 { [-a[1], a[0], 0.0] }

/// Rotation d'angle `t` autour de l'axe `u` passant par l'origine (Rodrigues).
pub fn tourne(p: P3, t: f64, u: P3) -> P3 {
    let (s, c) = t.sin_cos();
    if u[0] == 0.0 && u[1] == 0.0 {
        let s = if u[2] < 0.0 { -s } else { s };
        return [p[0] * c - p[1] * s, p[0] * s + p[1] * c, p[2]];
    }
    let u = unitaire(u);
    plus(plus(fois(p, c), fois(vectoriel(u, p), s)), fois(u, scalaire(u, p) * (1.0 - c)))
}

pub fn segment(a: P3, b: P3) -> [P3; 4] { [a, entre(a, b, 1.0 / 3.0), entre(a, b, 2.0 / 3.0), b] }

pub fn brisee(sommets: &[P3], ferme: bool) -> Vec<P3> {
    let mut l: Vec<P3> = sommets.windows(2).flat_map(|w| segment(w[0], w[1])).collect();
    if let (true, Some(a), Some(b)) = (ferme, sommets.last(), sommets.first()) && distance(*a, *b) > 1e-9 {
        l.extend(segment(*a, *b));
    }
    l
}

/// Arc de cercle dans le plan, en morceaux d'un huitième de tour au plus.
pub fn arc(centre: P3, rayon: f64, debut: f64, angle: f64) -> Vec<P3> {
    let n = ((angle.abs() / (TAU / 8.0)) - 1e-9).ceil().clamp(1.0, 256.0) as usize;
    let d = angle / n as f64;
    let k = 4.0 / 3.0 * (d / 4.0).tan();
    let mut l = Vec::with_capacity(4 * n);
    for i in 0..n {
        let (s0, c0) = (debut + d * i as f64).sin_cos();
        let (s1, c1) = (debut + d * (i + 1) as f64).sin_cos();
        let en = |x: f64, y: f64| plus(centre, [rayon * x, rayon * y, 0.0]);
        l.extend([en(c0, s0), en(c0 - k * s0, s0 + k * c0), en(c1 + k * s1, s1 - k * c1), en(c1, s1)]);
    }
    if (angle.abs() - TAU).abs() < 1e-9 && let Some(p) = l.first().copied() {
        *l.last_mut().unwrap() = p;
    }
    l
}

/// Courbe lisse passant par les points : spline cubique, naturelle ou fermée, résolue en temps linéaire.
pub fn lisse(p: &[P3]) -> Vec<P3> {
    let n = p.len().saturating_sub(1);
    if n == 0 { return Vec::new(); }
    if n == 1 { return segment(p[0], p[1]).to_vec(); }
    let ferme = distance(p[0], p[n]) < 1e-9;
    // Tangentes d : d[i-1] + 4 d[i] + d[i+1] = 3 (p[i+1] - p[i-1]).
    let mut d = vec![O; n + 1];
    let tri = |diag: &[f64], bord: (f64, f64), droite: &[P3]| -> Vec<P3> {
        let m = diag.len();
        let (mut c, mut x) = (vec![0.0; m], droite.to_vec());
        for i in 0..m {
            let sous = if i == 0 { 0.0 } else if i == m - 1 { bord.1 } else { 1.0 };
            let sur = if i == 0 { bord.0 } else { 1.0 };
            let pivot = diag[i] - if i > 0 { sous * c[i - 1] } else { 0.0 };
            c[i] = sur / pivot;
            x[i] = fois(if i > 0 { moins(x[i], fois(x[i - 1], sous)) } else { x[i] }, 1.0 / pivot);
        }
        for i in (0..m - 1).rev() { x[i] = moins(x[i], fois(x[i + 1], c[i])); }
        x
    };
    if ferme && n > 2 {
        // Système cyclique ramené à deux systèmes tridiagonaux (Sherman-Morrison).
        let r: Vec<P3> = (0..n).map(|i| fois(moins(p[i + 1], p[(i + n - 1) % n]), 3.0)).collect();
        let mut diag = vec![4.0; n];
        let g = -4.0;
        diag[0] -= g;
        diag[n - 1] -= 1.0 / g;
        let y = tri(&diag, (1.0, 1.0), &r);
        let mut u = vec![O; n];
        u[0] = [g; 3];
        u[n - 1] = [1.0; 3];
        let z = tri(&diag, (1.0, 1.0), &u);
        let bas = 1.0 + z[0][0] + z[n - 1][0] / g;
        let f = fois(plus(y[0], fois(y[n - 1], 1.0 / g)), 1.0 / bas);
        for i in 0..n { d[i] = [0, 1, 2].map(|k| y[i][k] - f[k] * z[i][k]); }
        d[n] = d[0];
    } else {
        let mut diag = vec![4.0; n + 1];
        diag[0] = 2.0;
        diag[n] = 2.0;
        let r: Vec<P3> = (0..=n).map(|i| fois(moins(p[(i + 1).min(n)], p[i.saturating_sub(1)]), 3.0)).collect();
        d = tri(&diag, (1.0, 1.0), &r);
    }
    (0..n).flat_map(|i| [p[i], plus(p[i], fois(d[i], 1.0 / 3.0)), moins(p[i + 1], fois(d[i + 1], 1.0 / 3.0)), p[i + 1]]).collect()
}

pub fn bezier(c: &[P3], t: f64) -> P3 {
    let u = 1.0 - t;
    let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
    [0, 1, 2].map(|i| k[0] * c[0][i] + k[1] * c[1][i] + k[2] * c[2][i] + k[3] * c[3][i])
}

/// Morceau exact d'une cubique entre deux paramètres (de Casteljau).
pub fn morceau(c: &[P3], a: f64, b: f64) -> [P3; 4] {
    let gauche = |c: [P3; 4], t: f64| {
        let (x, y, z) = (entre(c[0], c[1], t), entre(c[1], c[2], t), entre(c[2], c[3], t));
        let (u, v) = (entre(x, y, t), entre(y, z, t));
        let m = entre(u, v, t);
        ([c[0], x, u, m], [m, v, z, c[3]])
    };
    let c = [c[0], c[1], c[2], c[3]];
    if a <= 0.0 && b >= 1.0 { return c; }
    let g = if b >= 1.0 { c } else { gauche(c, b).0 };
    if a <= 0.0 { g } else { gauche(g, a / b.max(1e-12)).1 }
}

/// Bornes, en points, des sous-chemins.
pub fn sous_chemins(l: &[P3]) -> Vec<Range<usize>> {
    let (mut r, mut debut) = (Vec::new(), 0);
    let fin = l.len() / 4 * 4;
    let mut i = 4;
    while i <= fin {
        if i == fin || distance(l[i - 1], l[i]) > 1e-6 {
            r.push(debut..i);
            debut = i;
        }
        i += 4;
    }
    r
}

const PAS: usize = 10;
/// Longueurs cumulées d'une cubique, à `PAS` intervalles.
fn mesure(c: &[P3]) -> [f64; PAS + 1] {
    let mut s = [0.0; PAS + 1];
    let droite = distance(c[0], c[3]);
    if distance(c[0], c[1]) + distance(c[1], c[2]) + distance(c[2], c[3]) - droite < 1e-9 && (distance(c[0], c[1]) - droite / 3.0).abs() < 1e-9 {
        for (i, x) in s.iter_mut().enumerate() { *x = droite * i as f64 / PAS as f64; }
        return s;
    }
    let mut a = c[0];
    for i in 1..=PAS {
        let b = bezier(c, i as f64 / PAS as f64);
        s[i] = s[i - 1] + distance(a, b);
        a = b;
    }
    s
}
fn parametre(s: &[f64; PAS + 1], l: f64) -> f64 {
    let total = s[PAS];
    if total <= 0.0 || l >= total { return 1.0; }
    if l <= 0.0 { return 0.0; }
    let i = s.partition_point(|x| *x < l).clamp(1, PAS);
    (i as f64 - 1.0 + (l - s[i - 1]) / (s[i] - s[i - 1]).max(1e-15)) / PAS as f64
}

pub fn longueur(l: &[P3]) -> f64 { l.chunks_exact(4).map(|c| mesure(c)[PAS]).sum() }

/// Point atteint après la part `t` de la longueur, avec la direction du parcours.
pub fn point_a(l: &[P3], t: f64) -> Option<(P3, P3)> {
    let m: Vec<_> = l.chunks_exact(4).map(mesure).collect();
    let total: f64 = m.iter().map(|s| s[PAS]).sum();
    let mut reste = t.clamp(0.0, 1.0) * total;
    for (i, (c, s)) in l.chunks_exact(4).zip(&m).enumerate() {
        if reste <= s[PAS] || i + 1 == m.len() {
            let u = parametre(s, reste);
            let (a, b) = (bezier(c, (u - 1e-3).max(0.0)), bezier(c, (u + 1e-3).min(1.0)));
            return Some((bezier(c, u), unitaire(moins(b, a))));
        }
        reste -= s[PAS];
    }
    None
}

/// Part [a, b] d'un tracé, mesurée en longueur : le crayon avance à vitesse constante.
pub fn portion(l: &[P3], a: f64, b: f64) -> Vec<P3> {
    let (a, b) = (a.clamp(0.0, 1.0), b.clamp(0.0, 1.0));
    if a <= 0.0 && b >= 1.0 { return l.to_vec(); }
    if b <= a { return Vec::new(); }
    let m: Vec<_> = l.chunks_exact(4).map(mesure).collect();
    let total: f64 = m.iter().map(|s| s[PAS]).sum();
    let (a, b) = (a * total, b * total);
    let (mut pos, mut r) = (0.0, Vec::new());
    for (c, s) in l.chunks_exact(4).zip(&m) {
        let n = s[PAS];
        let (x, y) = (a.max(pos), b.min(pos + n));
        if y - x > 1e-12 {
            if x <= pos && y >= pos + n { r.extend_from_slice(c); } else { r.extend(morceau(c, parametre(s, x - pos), parametre(s, y - pos))); }
        }
        pos += n;
    }
    r
}

/// Ajoute `n` cubiques sans changer le dessin, en coupant d'abord les plus longues.
pub fn insere(n: usize, l: &[P3]) -> Vec<P3> {
    let k = l.len() / 4;
    if n == 0 || k == 0 { return l.to_vec(); }
    let tailles: Vec<f64> = l.chunks_exact(4).map(|c| mesure(c)[PAS]).collect();
    let mut parts = vec![1usize; k];
    let total: f64 = tailles.iter().sum();
    if total <= 0.0 {
        for i in 0..n { parts[i % k] += 1; }
    } else {
        let mut donne = 0;
        for i in 0..k { let x = (n as f64 * tailles[i] / total).floor() as usize; parts[i] += x; donne += x; }
        for _ in donne..n {
            let i = (0..k).max_by(|&i, &j| (tailles[i] / parts[i] as f64).total_cmp(&(tailles[j] / parts[j] as f64))).unwrap_or(0);
            parts[i] += 1;
        }
    }
    let mut r = Vec::with_capacity(l.len() + 4 * n);
    for (c, p) in l.chunks_exact(4).zip(parts) {
        for i in 0..p { r.extend(morceau(c, i as f64 / p as f64, (i + 1) as f64 / p as f64)); }
    }
    r
}

fn ferme(l: &[P3]) -> bool { l.len() >= 8 && distance(l[0], l[l.len() - 1]) < 1e-6 }
fn aire(l: &[P3]) -> f64 { l.chunks_exact(4).map(|c| c[0][0] * c[3][1] - c[3][0] * c[0][1]).sum() }
fn milieu(l: &[P3]) -> P3 { let n = l.len() / 4; fois(l.chunks_exact(4).fold(O, |s, c| plus(s, c[0])), 1.0 / n.max(1) as f64) }

/// Met deux tracés en correspondance, point à point. Les sous-chemins se répondent dans l'ordre ; deux
/// contours fermés tournent dans le même sens et partent du même côté, ce qui évite la torsion.
pub fn aligne(a: &[P3], b: &[P3], libre: bool) -> (Vec<P3>, Vec<P3>) {
    let (sa, sb) = (sous_chemins(a), sous_chemins(b));
    if sa.is_empty() && sb.is_empty() { return (Vec::new(), Vec::new()); }
    let point = |l: &[P3], s: &[Range<usize>], autre: &[P3]| match s.last() {
        Some(r) => milieu(&l[r.clone()]),
        None => milieu(autre),
    };
    let (pa, pb) = (point(a, &sa, b), point(b, &sb, a));
    let (mut ra, mut rb) = (Vec::new(), Vec::new());
    for i in 0..sa.len().max(sb.len()) {
        let x = sa.get(i).map_or_else(|| vec![pa; 4], |r| a[r.clone()].to_vec());
        let y = sb.get(i).map_or_else(|| vec![pb; 4], |r| b[r.clone()].to_vec());
        let n = x.len().max(y.len()) / 4;
        let (x, mut y) = (insere(n - x.len() / 4, &x), insere(n - y.len() / 4, &y));
        if libre && ferme(&x) && ferme(&y) {
            if aire(&x) * aire(&y) < 0.0 && sa.len() == 1 && sb.len() == 1 { y.reverse(); }
            let (ca, cb) = (milieu(&x), milieu(&y));
            let ecart = |d: usize| (0..n).map(|k| {
                let e = moins(moins(x[4 * k], ca), moins(y[4 * ((k + d) % n)], cb));
                scalaire(e, e)
            }).sum::<f64>();
            let mut mieux = (0, ecart(0) * (1.0 - 1e-6));
            for d in 1..n { let e = ecart(d); if e < mieux.1 { mieux = (d, e); } }
            y.rotate_left(4 * mieux.0);
        }
        ra.extend(x);
        rb.extend(y);
    }
    (ra, rb)
}

/// Interpolation le long d'un arc d'angle donné (Transform avec `path_arc`).
pub fn sur_arc(a: P3, b: P3, t: f64, angle: f64, axe: P3) -> P3 {
    if angle.abs() < 1e-6 { return entre(a, b, t); }
    let v = fois(moins(b, a), 0.5);
    let mut centre = plus(a, v);
    if (angle.abs() - PI).abs() > 1e-9 { centre = plus(centre, fois(vectoriel(unitaire(axe), v), 1.0 / (angle / 2.0).tan())); }
    plus(centre, tourne(moins(a, centre), t * angle, axe))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_arc_reste_sur_son_cercle_et_le_cercle_se_ferme() {
        let c = arc([1.0, 2.0, 0.0], 3.0, 0.4, TAU);
        assert_eq!(c.first(), c.last());
        for q in c.chunks_exact(4) { for i in 0..=8 { assert!((distance(bezier(q, i as f64 / 8.0), [1.0, 2.0, 0.0]) - 3.0).abs() < 2e-5); } }
        assert!((longueur(&c) - TAU * 3.0).abs() < 0.02);
    }

    #[test]
    fn la_portion_avance_a_vitesse_constante() {
        // Un rectangle allongé : après la moitié du temps, la moitié du périmètre.
        let r = brisee(&[O, [4.0, 0.0, 0.0], [4.0, 1.0, 0.0], [0.0, 1.0, 0.0]], true);
        for (t, p) in [(0.2, [2.0, 0.0, 0.0]), (0.4, [4.0, 0.0, 0.0]), (0.5, [4.0, 1.0, 0.0]), (0.9, [0.0, 1.0, 0.0])] {
            assert!(distance(*portion(&r, 0.0, t).last().unwrap(), p) < 1e-9);
        }
        assert!((longueur(&portion(&r, 0.3, 0.8)) - 5.0).abs() < 1e-9);
        assert_eq!(portion(&r, 0.0, 1.0), r);
    }

    #[test]
    fn la_courbe_lisse_passe_par_ses_points_sans_angle() {
        for ferme in [false, true] {
            let mut p: Vec<P3> = (0..7).map(|i| { let t = i as f64 * TAU / 7.0; [2.0 * t.cos(), t.sin(), 0.1 * t] }).collect();
            if ferme { p.push(p[0]); }
            let l = lisse(&p);
            for (i, c) in l.chunks_exact(4).enumerate() { assert_eq!((c[0], c[3]), (p[i], p[i + 1])); }
            for i in 1..l.len() / 4 { assert!(distance(fois(l[4 * i], 2.0), plus(l[4 * i - 2], l[4 * i + 1])) < 1e-9); }
            if ferme { assert!(distance(fois(l[0], 2.0), plus(l[1], l[l.len() - 2])) < 1e-9); }
        }
    }

    #[test]
    fn l_alignement_conserve_les_deux_dessins() {
        let carre = brisee(&[[1.0, 1.0, 0.0], [-1.0, 1.0, 0.0], [-1.0, -1.0, 0.0], [1.0, -1.0, 0.0]], true);
        let mut anneau = arc(O, 2.0, 0.0, TAU);
        anneau.extend(arc(O, 1.0, 0.0, -TAU));
        let (a, b) = aligne(&carre, &anneau, true);
        assert_eq!(a.len(), b.len());
        assert!((longueur(&a) - 8.0).abs() < 1e-9);
        assert!((longueur(&b) - longueur(&anneau)).abs() < 0.02);
        // Sans torsion : le coin du carré vise le point du cercle placé dans la même direction.
        let (a, b) = aligne(&carre, &arc(O, 1.0, 0.0, TAU), true);
        for (x, y) in a.iter().step_by(4).zip(b.iter().step_by(4)) { assert!(scalaire(unitaire(*x), unitaire(*y)) > 0.99, "{x:?} {y:?}"); }
    }
}
