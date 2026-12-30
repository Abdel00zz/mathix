//! Fractales. Deux sortes de réponses :
//! - [`image`] : un octet par pixel. 0 : vide ; 1 à 254 : une nuance ; 255 : l'intérieur de l'ensemble.
//! - [`trace`] : des points, dans l'unité du dessin. L'ordre est un nombre réel : entre deux entiers, le motif pousse.
//!
//! Le hasard est reproductible : ajouter des points ne déplace pas les premiers.
use std::f64::consts::PI;

const COTE_MAX: usize = 2400;
struct Alea(u64);
impl Alea {
    fn neuf(graine: f64) -> Self { Alea((graine.abs() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x2545_F491_4F6C_DD1D) }
    fn suivant(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    }
}
fn entier(x: f64, a: usize, b: usize) -> Option<usize> { x.is_finite().then(|| (x.max(0.) as usize).clamp(a, b)) }

/// q : genre, largeur, hauteur en pixels, puis les réglages du genre.
pub fn image(q: &[f64]) -> Option<Vec<u8>> {
    if q.len() < 4 || q.iter().any(|x| !x.is_finite()) { return None; }
    let (w, h, r) = (entier(q[1], 1, COTE_MAX)?, entier(q[2], 1, COTE_MAX)?, &q[3..]);
    match q[0] as i64 {
        1 if r.len() >= 4 => Some(plan(w, h, r, None)),
        2 if r.len() >= 6 => Some(plan(w, h, r, Some([r[4], r[5]]))),
        3 if r.len() >= 2 => Some(pascal(w, h, entier(r[0], 1, 1024)?, entier(r[1], 2, 1000)? as u32)),
        4 if r.len() >= 2 => Some(automate(w, h, entier(r[0], 1, 1200)?, entier(r[1], 0, 255)? as u8)),
        5 if r.len() >= 6 => Some(chaos(w, h, r)),
        6 if r.len() >= 4 => Some(fougere(w, h, r)),
        _ => None,
    }
}

/* ---------- le plan complexe ---------- */
/// Temps d'échappement lissé : la teinte ne dépend que du point, jamais du cadrage. Un zoom garde ses couleurs.
fn teinte(mut z: [f64; 2], c: [f64; 2], n: usize) -> u8 {
    let (mut vu, mut puissance) = (z, 8usize);
    for i in 0..n {
        let (a, b) = (z[0] * z[0], z[1] * z[1]);
        if a + b > 256. {
            let nu = i as f64 + 1. - ((a + b).ln() * 0.5 / std::f64::consts::LN_2).log2();
            return 1 + ((nu.max(0.) + 1.).ln() * 72.).rem_euclid(254.) as u8;
        }
        z = [a - b + c[0], 2. * z[0] * z[1] + c[1]];
        // Une orbite qui repasse au même point ne s'échappera jamais : inutile d'aller au bout.
        if (z[0] - vu[0]).abs() < 1e-15 && (z[1] - vu[1]).abs() < 1e-15 { return 255; }
        if i == puissance { vu = z; puissance *= 2; }
    }
    255
}
fn plan(w: usize, h: usize, r: &[f64], julia: Option<[f64; 2]>) -> Vec<u8> {
    let (pas, n) = (r[2].abs() / w as f64, r[3].clamp(8., 6000.) as usize);
    let mut l = Vec::with_capacity(w * h);
    for j in 0..h {
        let y = r[1] + (h as f64 / 2. - j as f64 - 0.5) * pas;
        for i in 0..w {
            let x = r[0] + (i as f64 + 0.5 - w as f64 / 2.) * pas;
            l.push(if let Some(c) = julia { teinte([x, y], c, n) } else {
                // La cardioïde et le grand disque sont dans l'ensemble : une formule le dit tout de suite.
                let (u, y2) = (x - 0.25, y * y);
                let q = u * u + y2;
                if q * (q + u) <= 0.25 * y2 || (x + 1.) * (x + 1.) + y2 <= 0.0625 { 255 } else { teinte([0., 0.], [x, y], n) }
            });
        }
    }
    l
}

/* ---------- des cases ---------- */
/// Triangle de Pascal : 1 pour un multiple de n, 2 pour les autres nombres.
fn pascal(w: usize, h: usize, lignes: usize, n: u32) -> Vec<u8> {
    let mut l = vec![0; w * h];
    let (mut rang, mut fait) = (vec![1 % n], 0);
    for j in 0..h {
        let k = (j * lignes / h).min(lignes - 1);
        while fait < k {
            let mut s = Vec::with_capacity(rang.len() + 1);
            s.push(1 % n);
            s.extend(rang.windows(2).map(|p| (p[0] + p[1]) % n));
            s.push(1 % n);
            rang = s;
            fait += 1;
        }
        for i in 0..w {
            let c = ((i as f64 + 0.5) / w as f64 - 0.5) * lignes as f64 + (k as f64 + 1.) / 2.;
            if c >= 0. && c < (k + 1) as f64 { l[j * w + i] = if rang[c as usize] == 0 { 1 } else { 2 }; }
        }
    }
    l
}
/// Automate de Wolfram, parti d'une seule case : 1 pour une case allumée, 2 pour une case éteinte.
fn automate(w: usize, h: usize, lignes: usize, regle: u8) -> Vec<u8> {
    let large = 2 * lignes + 1;
    let (mut c, mut fait) = (vec![0u8; large + 2], 0);
    c[lignes + 1] = 1;
    let mut l = vec![0; w * h];
    for j in 0..h {
        let k = (j * lignes / h).min(lignes - 1);
        while fait < k {
            let bord = if regle & 1 == 1 && fait % 2 == 0 { 1 } else { 0 };
            let mut s = vec![bord; large + 2];
            for i in 1..=large { s[i] = (regle >> (c[i - 1] * 4 + c[i] * 2 + c[i + 1])) & 1; }
            c = s;
            fait += 1;
        }
        for i in 0..w { l[j * w + i] = 2 - c[1 + (i * large / w).min(large - 1)]; }
    }
    l
}

/* ---------- des points au hasard ---------- */
fn pose(l: &mut [u8], w: usize, h: usize, x: f64, y: f64, taille: usize, v: u8) {
    let (i, j) = (x.floor() as i64 - taille as i64 / 2, y.floor() as i64 - taille as i64 / 2);
    for b in j..j + taille as i64 { for a in i..i + taille as i64 { if a >= 0 && b >= 0 && a < w as i64 && b < h as i64 { l[b as usize * w + a as usize] = v; } } }
}
/// Les sommets d'un polygone régulier dans le carré unité, la pointe en haut.
pub fn sommet(i: usize, k: usize) -> [f64; 2] {
    let a = PI / 2. + 2. * PI * i as f64 / k as f64 + if k % 2 == 0 { PI / k as f64 } else { 0. };
    [a.cos(), a.sin()]
}
/// r : points, sommets, rapport, sans répéter, graine, taille, x, y. La nuance d'un point est le numéro du sommet choisi.
fn chaos(w: usize, h: usize, r: &[f64]) -> Vec<u8> {
    let (n, k) = (r[0].clamp(0., 400_000.) as usize, r[1].clamp(3., 8.) as usize);
    let (rapport, libre, taille) = (r[2], r[3] == 0., r[5].clamp(1., 12.) as usize);
    let mut a = Alea::neuf(r[4]);
    let (mut p, mut avant) = ([r.get(6).copied().unwrap_or(0.1), r.get(7).copied().unwrap_or(0.1)], usize::MAX);
    let mut l = vec![0; w * h];
    for _ in 0..n {
        let mut s = (a.suivant() * k as f64) as usize % k;
        while !libre && s == avant { s = (a.suivant() * k as f64) as usize % k; }
        avant = s;
        let q = sommet(s, k);
        p = [p[0] + rapport * (q[0] - p[0]), p[1] + rapport * (q[1] - p[1])];
        pose(&mut l, w, h, (p[0] + 1.05) / 2.1 * w as f64, (1.05 - p[1]) / 2.1 * h as f64, taille, 1 + s as u8);
    }
    l
}
/// Fougère de Barnsley. r : points, courbure, graine, taille. Plus un pixel reçoit de points, plus il est foncé.
fn fougere(w: usize, h: usize, r: &[f64]) -> Vec<u8> {
    let (n, c, mut a) = (r[0].clamp(0., 600_000.) as usize, r[1].clamp(-0.12, 0.12), Alea::neuf(r[2]));
    let mut p = [0f64, 0f64];
    let mut l = vec![0u8; w * h];
    for i in 0..n {
        let (u, [x, y]) = (a.suivant(), p);
        p = if u < 0.01 { [0., 0.16 * y] } else if u < 0.86 { [0.85 * x + c * y, -c * x + 0.85 * y + 1.6] }
            else if u < 0.93 { [0.2 * x - 0.26 * y, 0.23 * x + 0.22 * y + 1.6] } else { [-0.15 * x + 0.28 * y, 0.26 * x + 0.24 * y + 0.44] };
        if i < 12 { continue; }
        let (i, j) = (((p[0] + 5.) / 10. * w as f64) as i64, ((10.2 - p[1]) / 10.4 * h as f64) as i64);
        if i >= 0 && j >= 0 && i < w as i64 && j < h as i64 { let v = &mut l[j as usize * w + i as usize]; *v = if *v == 0 { 70 } else { v.saturating_add(34).min(254) }; }
    }
    l
}

/* ---------- des tracés ---------- */
/// q : genre, ordre, puis les réglages.
pub fn trace(q: &[f64]) -> Option<Vec<f64>> {
    if q.len() < 2 || q.iter().any(|x| !x.is_finite()) || q[1] < 0. { return None; }
    match q[0] as i64 {
        1 => Some(koch(q[1].min(7.), q.get(2).copied().unwrap_or(1.) != 0.)),
        2 => Some(sierpinski(q[1].min(8.))),
        3 if q.len() >= 8 => Some(arbre(q[1].min(12.), &q[2..])),
        4 if q.len() >= 4 => Some(cote(q[1].min(9.), q[2], q[3]).into_iter().flatten().collect()),
        5 if q.len() >= 5 => cases(&q[1..]),
        6 => Some(tapis(q[1].min(5.))),
        7 if q.len() >= 4 => Some(relief(q[1].min(10.), q[2], q[3]).into_iter().flatten().collect()),
        _ => None,
    }
}
/// Courbe de Koch : fermée autour d'un triangle de rayon 1, ou un seul côté de (0,0) à (1,0).
fn koch(ordre: f64, ferme: bool) -> Vec<f64> {
    let (k, t) = (ordre.floor() as usize, ordre.fract());
    let mut l: Vec<[f64; 2]> = if ferme { [0, 2, 1, 0].map(|i| sommet(i, 3)).to_vec() } else { vec![[0., 0.], [1., 0.]] };
    for tour in 0..k + usize::from(t > 0.) {
        let u = if tour < k { 1. } else { t };
        let mut s = Vec::with_capacity(l.len() * 4);
        for p in l.windows(2) {
            let ([a, b], d) = (p[0], [p[1][0] - p[0][0], p[1][1] - p[0][1]]);
            let m = u * 3f64.sqrt() / 6.;
            s.extend([[a, b], [a + d[0] / 3., b + d[1] / 3.], [a + d[0] / 2. - m * d[1], b + d[1] / 2. + m * d[0]], [a + d[0] * 2. / 3., b + d[1] * 2. / 3.]]);
        }
        s.push(*l.last().unwrap_or(&[0., 0.]));
        l = s;
    }
    l.into_iter().flatten().collect()
}
type Tri = [[f64; 2]; 3];
/// Triangles pleins, puis leurs trous : 6 nombres chacun. Pendant un passage, le trou grandit depuis le centre.
fn sierpinski(ordre: f64) -> Vec<f64> {
    let (k, t) = (ordre.floor() as usize, ordre.fract());
    let mut l: Vec<Tri> = vec![[0, 1, 2].map(|i| sommet(i, 3))];
    let milieu = |a: [f64; 2], b: [f64; 2]| [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2.];
    for _ in 0..k {
        l = l.into_iter().flat_map(|[a, b, c]| { let (d, e, f) = (milieu(a, b), milieu(b, c), milieu(c, a)); [[a, d, f], [d, b, e], [f, e, c]] }).collect();
    }
    let mut r = vec![l.len() as f64];
    for z in &l { r.extend(z.iter().flatten()); }
    if t > 0. {
        for [a, b, c] in l {
            let g = [(a[0] + b[0] + c[0]) / 3., (a[1] + b[1] + c[1]) / 3.];
            for p in [milieu(a, b), milieu(c, a), milieu(b, c)] { r.extend([g[0] + t * (p[0] - g[0]), g[1] + t * (p[1] - g[1])]); }
        }
    }
    r
}
/// Arbre : le tronc va de (0,0) à (0,1) ; ses deux branches vont de (0,1) aux points A et B. Chaque branche se recopie.
/// r : ax, ay, bx, by, désordre, graine. Réponse : segments x0, y0, x1, y1, niveau.
fn arbre(ordre: f64, r: &[f64]) -> Vec<f64> {
    let (k, t) = (ordre.floor() as usize, ordre.fract());
    let (a, b, desordre) = ([r[0], r[1] - 1.], [r[2], r[3] - 1.], r[4].clamp(0., 1.));
    let mut hasard = Alea::neuf(r[5]);
    let mut s = vec![0., 0., 0., 1., 0.];
    let mut l = vec![([0f64, 1f64], [0f64, 1f64])]; // bout de la branche, sa direction
    for n in 1..=k + usize::from(t > 0.) {
        let u = if n <= k { 1. } else { t };
        let mut suite = Vec::with_capacity(l.len() * 2);
        for (p, d) in l {
            for c in [a, b] {
                let mut v = [d[1] * c[0] + d[0] * c[1], d[1] * c[1] - d[0] * c[0]]; // c exprimé dans le repère de la branche
                if desordre > 0. {
                    let (z, e) = ((hasard.suivant() - 0.5) * 1.6 * desordre, 1. + (hasard.suivant() - 0.5) * desordre);
                    v = [e * (v[0] * z.cos() - v[1] * z.sin()), e * (v[0] * z.sin() + v[1] * z.cos())];
                }
                let q = [p[0] + u * v[0], p[1] + u * v[1]];
                s.extend([p[0], p[1], q[0], q[1], n as f64]);
                suite.push((q, v));
            }
        }
        l = suite;
    }
    s
}
/// Une île imaginaire : un polygone dont chaque côté se casse au hasard. Le tracé tient dans le carré de −1 à 1.
fn cote(ordre: f64, desordre: f64, graine: f64) -> Vec<[f64; 2]> {
    let (k, t) = (ordre.floor() as usize, ordre.fract());
    let mut a = Alea::neuf(graine);
    let mut l: Vec<[f64; 2]> = (0..=6).map(|i| { let z = PI * (i % 6) as f64 / 3. + 0.4; let r = 0.62 + 0.14 * ((i % 6) as f64 * 2.3).sin(); [r * z.cos(), r * z.sin()] }).collect();
    for n in 0..k + usize::from(t > 0.) {
        let u = if n < k { 1. } else { t };
        let mut s = Vec::with_capacity(l.len() * 2);
        for p in l.windows(2) {
            let d = [p[1][0] - p[0][0], p[1][1] - p[0][1]];
            let (x, y) = ((a.suivant() - 0.5) * 0.35, (a.suivant() - 0.5) * 2. * desordre.clamp(0., 0.5));
            s.extend([p[0], [p[0][0] + d[0] * (0.5 + u * x) - u * y * d[1], p[0][1] + d[1] * (0.5 + u * x) + u * y * d[0]]]);
        }
        s.push(l[0]);
        l = s;
    }
    l
}
/// Un relief : le segment de (0,0) à (1,0), dont chaque morceau se casse en son milieu, plus ou moins haut.
/// Chaque passage casse deux fois moins haut que le précédent. Un ordre à virgule fait pousser les dernières pointes.
fn relief(ordre: f64, desordre: f64, graine: f64) -> Vec<[f64; 2]> {
    let (k, t, mut a) = (ordre.floor() as usize, ordre.fract(), Alea::neuf(graine));
    let (mut l, mut h) = (vec![[0f64, 0f64], [1., 0.]], desordre.clamp(0., 1.));
    for n in 0..k + usize::from(t > 0.) {
        let u = if n < k { 1. } else { t };
        let mut s = Vec::with_capacity(l.len() * 2);
        for p in l.windows(2) {
            let y = if n == 0 { 0.5 + 0.5 * a.suivant() } else { 2. * a.suivant() - 1. };
            s.extend([p[0], [(p[0][0] + p[1][0]) / 2., (p[0][1] + p[1][1]) / 2. + u * h * y]]);
        }
        s.push([1., 0.]);
        l = s;
        h *= 0.52;
    }
    l
}
/// Les cases d'une grille de n × n que la côte traverse. q : ordre, désordre, graine, n. Réponse : colonne, ligne.
fn cases(q: &[f64]) -> Option<Vec<f64>> {
    let (l, n) = (cote(q[0].min(9.), q[1], q[2]), entier(q[3], 1, 128)?);
    let mut vu = vec![false; n * n];
    let rang = |x: f64| (((x + 1.) / 2. * n as f64) as i64).clamp(0, n as i64 - 1) as usize;
    for p in l.windows(2) {
        let pas = (((p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1]) * n as f64 * 8.) as usize).max(1);
        for i in 0..=pas { let t = i as f64 / pas as f64; vu[rang(p[0][1] + t * (p[1][1] - p[0][1])) * n + rang(p[0][0] + t * (p[1][0] - p[0][0]))] = true; }
    }
    Some(vu.iter().enumerate().filter(|x| *x.1).flat_map(|(i, _)| [(i % n) as f64, (i / n) as f64]).collect())
}
/// Tapis de Sierpinski dans le carré unité. Le nombre de carrés pleins, ces carrés, puis les trous qui s'ouvrent : x, y, côté.
fn tapis(ordre: f64) -> Vec<f64> {
    let (k, t) = (ordre.floor() as usize, ordre.fract());
    let mut l = vec![[0f64, 0f64, 1f64]];
    for _ in 0..k { l = l.into_iter().flat_map(|[x, y, c]| (0..9).filter(|i| *i != 4).map(move |i| [x + (i % 3) as f64 * c / 3., y + (i / 3) as f64 * c / 3., c / 3.])).collect(); }
    let mut r = vec![l.len() as f64];
    r.extend(l.iter().flatten());
    if t > 0. { r.extend(l.iter().flat_map(|[x, y, c]| { let d = t * c / 3.; [x + c / 2. - d / 2., y + c / 2. - d / 2., d] })); }
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    fn aire(l: &[f64]) -> f64 { l.chunks(2).collect::<Vec<_>>().windows(2).map(|p| p[0][0] * p[1][1] - p[1][0] * p[0][1]).sum::<f64>().abs() / 2. }

    #[test]
    fn le_flocon_a_une_aire_finie_et_un_perimetre_qui_grandit() {
        let (a0, long) = (aire(&koch(0., true)), |l: &[f64]| l.chunks(2).collect::<Vec<_>>().windows(2).map(|p| (p[1][0] - p[0][0]).hypot(p[1][1] - p[0][1])).sum::<f64>());
        for n in 1..=6 {
            let l = koch(n as f64, true);
            assert_eq!(l.len(), 2 * (3 * 4usize.pow(n) + 1));
            assert!((aire(&l) / a0 - (1. + 0.6 * (1. - (4f64 / 9.).powi(n as i32)))).abs() < 1e-9, "aire {n}");
            assert!((long(&l) / long(&koch(0., true)) - (4f64 / 3.).powi(n as i32)).abs() < 1e-9, "périmètre {n}");
        }
        // Le passage d'un ordre au suivant est continu, et les pointes sortent du triangle.
        assert!((aire(&koch(1.0001, true)) - aire(&koch(1., true))).abs() < 1e-3);
        assert!(aire(&koch(0.5, true)) > a0);
    }
    #[test]
    fn sierpinski_triple_et_pascal_lui_ressemble() {
        assert_eq!(sierpinski(4.).len(), 1 + 81 * 6);
        assert_eq!(sierpinski(4.5).len(), 1 + 81 * 12);
        assert_eq!(tapis(2.)[0], 64.);
        // Les 2^n premières lignes de Pascal ont 3^n nombres impairs.
        let l = pascal(64, 32, 32, 2);
        let impairs = (0..32).map(|j| (0..64).filter(|i| l[j * 64 + i] == 2).count()).sum::<usize>();
        assert_eq!(impairs, 2 * 243);
        // La règle 90, partie d'une case, donne le même dessin.
        let a = automate(65, 32, 32, 90);
        assert_eq!(a.iter().filter(|x| **x == 1).count(), 243);
    }
    #[test]
    fn mandelbrot_connait_son_interieur() {
        for (x, y, dedans) in [(0., 0., true), (-1., 0., true), (0.26, 0., false), (0., 1., true), (-0.1, 0.75, true), (0.5, 0.5, false), (-2., 0., true), (0.3, 0.6, false)] {
            assert_eq!(teinte([0., 0.], [x, y], 2000) == 255, dedans, "{x} {y}");
            if dedans { assert_eq!(plan(1, 1, &[x, y, 1e-9, 2000.], None)[0], 255); }
        }
        assert!(plan(40, 30, &[0., 0., 3., 200.], Some([0., 0.])).iter().any(|x| *x == 255));
    }
    #[test]
    fn le_hasard_se_rejoue_et_une_cote_garde_sa_forme() {
        let q = |n: f64| chaos(80, 80, &[n, 3., 0.5, 0., 7., 1.]);
        assert_eq!(q(500.), q(500.));
        assert!(q(500.).iter().zip(q(2000.)).all(|(a, b)| *a == 0 || b != 0));
        let l = cote(6., 0.3, 5.);
        assert_eq!(l.len(), 6 * 64 + 1);
        assert_eq!(l[0], l[6 * 64]);
        assert!(l.iter().flatten().all(|x| x.abs() < 1.));
        let n = |k: f64| cases(&[8., 0.3, 5., k]).unwrap().len() / 2;
        assert!(n(32.) > 2 * n(16.) - 6 && n(32.) < 4 * n(16.));
    }
}
