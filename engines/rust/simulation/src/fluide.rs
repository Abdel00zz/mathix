//! Fluide visqueux à deux dimensions, par la méthode de Boltzmann sur réseau (neuf vitesses, forme régularisée). Le fluide
//! entre à gauche, contourne les obstacles et sort à droite.
use crate::champ::Grille;
use crate::{Etat, Noyau};

/// Neuf directions, et l'opposée de chacune.
const E: [[i32; 2]; 9] = [[0, 0], [1, 0], [0, 1], [-1, 0], [0, -1], [1, 1], [-1, 1], [-1, -1], [1, -1]];
const OPP: [usize; 9] = [0, 3, 4, 1, 2, 7, 8, 5, 6];
const W: [f32; 9] = [4.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 9.0, 1.0 / 36.0, 1.0 / 36.0, 1.0 / 36.0, 1.0 / 36.0];

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Vue { Tourbillons, Vitesse }

pub struct Fluide {
    pub g: Grille, pub vue: Vue,
    /// Vitesse d'entrée, en cases par pas (nulle : boîte périodique), et viscosité dans les mêmes unités.
    pub entree: f32, pub viscosite: f64,
    /// Pas de calcul par seconde de la simulation.
    pub rythme: f64,
    /// Parois en haut et en bas ; sinon, ces deux bords se touchent.
    pub parois: bool,
    pub murs: Vec<bool>,
    /// Neuf parts de fluide par case, une suite par direction, après les chocs. Une case de marge fait le tour de la grille.
    f: [Vec<f32>; 9], suite: [Vec<f32>; 9], taux: f32,
    /// Part de l'écart de densité gardée à chaque pas : moins de 1 près des bords, où le son sort au lieu de résonner.
    eponge: Vec<f32>,
    /// Chaque fois qu'une case de fluide touche une paroi : direction, case du mur, case du fluide.
    contacts: Vec<(u8, u32, u32)>, pleines: Vec<u32>,
    /// Force du fluide sur les obstacles au dernier pas.
    force: [f64; 2],
}
fn equilibre(rho: f32, u: f32, v: f32) -> [f32; 9] {
    let q = 1.0 - 1.5 * (u * u + v * v);
    let (a, b) = (rho / 9.0, rho / 36.0);
    let droit = |c: f32| a * (q + 3.0 * c + 4.5 * c * c);
    let biais = |c: f32| b * (q + 3.0 * c + 4.5 * c * c);
    [rho * 4.0 / 9.0 * q, droit(u), droit(v), droit(-u), droit(-v), biais(u + v), biais(v - u), biais(-u - v), biais(u - v)]
}
fn moments(f: &[f32; 9]) -> [f32; 3] {
    let rho = f.iter().sum::<f32>();
    [rho, (f[1] + f[5] + f[8] - f[3] - f[6] - f[7]) / rho, (f[2] + f[5] + f[6] - f[4] - f[7] - f[8]) / rho]
}
/// Largeur traitée d'un coup : le processeur mène plusieurs cases de front.
const FRONT: usize = 16;
impl Fluide {
    #[allow(clippy::too_many_arguments)]
    pub fn new(g: Grille, murs: Vec<bool>, entree: f64, viscosite: f64, rythme: f64, parois: bool, depart: impl Fn(usize) -> [f64; 2], vue: Vue) -> Fluide {
        let (w, nb) = (g.l + 2, (g.l + 2) * (g.h + 2));
        let mut f: [Vec<f32>; 9] = std::array::from_fn(|_| vec![0.0; nb]);
        let mut eponge = vec![1.0f32; nb];
        let (mut contacts, mut pleines) = (Vec::new(), Vec::new());
        let large = |k: usize, n: usize| (1.0 - k as f64 / n.max(1) as f64).max(0.0).powi(2);
        for c in 0..g.nb() {
            let (i, j) = (c % g.l, c / g.l);
            let ici = (j + 1) * w + i + 1;
            let u = if murs[c] { [0.0; 2] } else { depart(c) };
            for (k, x) in equilibre(1.0, u[0] as f32, u[1] as f32).into_iter().enumerate() { f[k][ici] = x; }
            if entree != 0.0 { let bout = large(i, g.l / 14).max(large(g.l - 1 - i, g.l / 8)); eponge[ici] = 1.0 - (0.25 * if parois { bout } else { bout.max(large(j.min(g.h - 1 - j), g.h / 14)) }) as f32; }
            if murs[c] { pleines.push(ici as u32); continue; }
            for (k, [x, y]) in E.iter().enumerate().skip(1) {
                let (a, b) = (i as i32 - x, j as i32 - y);
                let hors = b < 0 || b >= g.h as i32;
                // D'où vient cette part ? D'un mur, ou de la marge si le haut et le bas sont des parois.
                if (parois && hors) || (!hors || !parois) && murs[b.rem_euclid(g.h as i32) as usize * g.l + a.rem_euclid(g.l as i32) as usize] { contacts.push((k as u8, ((b + 1) as usize * w + (a + 1) as usize) as u32, ici as u32)); }
            }
        }
        Fluide { g, vue, eponge, contacts, pleines, entree: entree as f32, viscosite, rythme, parois, murs, suite: f.clone(), f, taux: (1.0 / (3.0 * viscosite + 0.5)) as f32, force: [0.0; 2] }
    }
    fn case(&self, c: usize) -> usize { (c / self.g.l + 1) * (self.g.l + 2) + c % self.g.l + 1 }
    fn parts(&self, ici: usize) -> [f32; 9] { std::array::from_fn(|k| self.f[k][ici]) }
    pub fn vitesse(&self, c: usize) -> [f64; 2] { if self.murs[c] { return [0.0; 2]; } let m = moments(&self.parts(self.case(c))); [f64::from(m[1]), f64::from(m[2])] }
    /// La marge répète le bord d'en face.
    fn borde(&mut self) {
        let (l, h) = (self.g.l, self.g.h);
        let w = l + 2;
        for f in &mut self.f {
            for j in 1..=h { f[j * w] = f[j * w + l]; f[j * w + l + 1] = f[j * w + 1]; }
            f.copy_within(h * w..(h + 1) * w, 0);
            f.copy_within(w..2 * w, (h + 1) * w);
        }
        // Un obstacle renvoie chaque part d'où elle vient.
        let mut force = [0.0f64; 2];
        for (k, mur, ici) in &self.contacts {
            let k = *k as usize;
            let x = self.f[OPP[k]][*ici as usize];
            self.f[k][*mur as usize] = x;
            for d in 0..2 { force[d] -= 2.0 * f64::from(x) * f64::from(E[k][d]); }
        }
        self.force = force;
    }
}
/// `n` cases de front : chacune reçoit de ses voisines, puis les chocs la rapprochent de l'équilibre.
fn choque<const N: usize>(f: &[Vec<f32>; 9], s: &mut [Vec<f32>; 9], eponge: &[f32], w: usize, ici: usize, taux: f32) {
    let lit = |k: usize| -> [f32; N] { let d = (ici as isize - E[k][0] as isize - E[k][1] as isize * w as isize) as usize; f[k][d..d + N].try_into().unwrap() };
    let [a0, a1, a2, a3, a4, a5, a6, a7, a8]: [[f32; N]; 9] = std::array::from_fn(lit);
    let e: [f32; N] = eponge[ici..ici + N].try_into().unwrap();
    let mut r = [[0.0f32; N]; 9];
    let reste = 1.0 - taux;
    for i in 0..N {
        let somme = a0[i] + a1[i] + a2[i] + a3[i] + a4[i] + a5[i] + a6[i] + a7[i] + a8[i];
        let inv = 1.0 / somme;
        let u = (a1[i] + a5[i] + a8[i] - a3[i] - a6[i] - a7[i]) * inv;
        let v = (a2[i] + a5[i] + a6[i] - a4[i] - a7[i] - a8[i]) * inv;
        // Près d'un bord ouvert, la densité revient vers 1.
        let rho = 1.0 + (somme - 1.0) * e[i];
        let k = rho * inv;
        let (uu, vv, uv) = (u * u, v * v, u * v);
        let q = 1.0 - 1.5 * (uu + vv);
        // De l'écart à l'équilibre, on ne garde que les contraintes : les modes propres à la grille s'éteignent aussitôt.
        let diag = a5[i] + a6[i] + a7[i] + a8[i];
        let xx = k * (a1[i] + a3[i] + diag) - rho * (uu + 1.0 / 3.0);
        let yy = k * (a2[i] + a4[i] + diag) - rho * (vv + 1.0 / 3.0);
        let xy = k * (a5[i] - a6[i] + a7[i] - a8[i]) - rho * uv;
        let (dx, dy) = (reste * (xx / 3.0 - yy / 6.0), reste * (yy / 3.0 - xx / 6.0));
        let (dz, croix) = (reste * (xx + yy) / 12.0, 0.25 * reste * xy);
        let (a, b) = (rho / 9.0, rho / 36.0);
        let (px, py) = (a * (q + 4.5 * uu) + dx, a * (q + 4.5 * vv) + dy);
        let (s1, s2) = (u + v, v - u);
        let (p1, p2) = (b * (q + 4.5 * s1 * s1) + dz + croix, b * (q + 4.5 * s2 * s2) + dz - croix);
        r[0][i] = rho * 4.0 / 9.0 * q - 2.0 / 3.0 * reste * (xx + yy);
        r[1][i] = px + 3.0 * a * u;
        r[2][i] = py + 3.0 * a * v;
        r[3][i] = px - 3.0 * a * u;
        r[4][i] = py - 3.0 * a * v;
        r[5][i] = p1 + 3.0 * b * s1;
        r[6][i] = p2 + 3.0 * b * s2;
        r[7][i] = p1 - 3.0 * b * s1;
        r[8][i] = p2 - 3.0 * b * s2;
    }
    for (s, r) in s.iter_mut().zip(&r) { s[ici..ici + N].copy_from_slice(r); }
}
impl Fluide {
    pub fn force(&self) -> [f64; 2] { self.force }
}
impl Noyau for Fluide {
    fn duree(&self) -> f64 { 1.0 / self.rythme }
    fn avance(&mut self, _: u64) {
        self.borde();
        let (l, h) = (self.g.l, self.g.h);
        let w = l + 2;
        for j in 1..=h {
            let mut i = 1;
            while i + FRONT <= l + 1 { choque::<FRONT>(&self.f, &mut self.suite, &self.eponge, w, j * w + i, self.taux); i += FRONT; }
            while i <= l { choque::<1>(&self.f, &mut self.suite, &self.eponge, w, j * w + i, self.taux); i += 1; }
        }
        if self.entree != 0.0 { for j in 1..=h {
            // Entrée à vitesse imposée ; à la sortie, la colonne d'avant se prolonge.
            let voisine: [f32; 9] = std::array::from_fn(|k| self.suite[k][j * w + 2]);
            for (k, x) in equilibre(moments(&voisine)[0], self.entree, 0.0).into_iter().enumerate() { self.suite[k][j * w + 1] = x; self.suite[k][j * w + l] = self.suite[k][j * w + l - 1]; }
        } }
        // Le cœur d'un obstacle reste au repos.
        for c in &self.pleines { for k in 0..9 { self.suite[k][*c as usize] = W[k]; } }
        std::mem::swap(&mut self.f, &mut self.suite);
    }
    fn etat(&self) -> Etat { Etat::Simple(self.f.iter().flatten().copied().chain(self.force.map(|x| x as f32)).collect()) }
    fn remet(&mut self, e: &Etat) {
        let Etat::Simple(v) = e else { return };
        let n = self.f[0].len();
        for (k, f) in self.f.iter_mut().enumerate() { f.copy_from_slice(&v[k * n..(k + 1) * n]); }
        self.force = [f64::from(v[9 * n]), f64::from(v[9 * n + 1])];
    }
    fn sortie(&self, s: &mut Vec<f32>) {
        s.clear();
        let (l, h) = (self.g.l, self.g.h);
        let u: Vec<[f32; 2]> = (0..l * h).map(|c| if self.murs[c] { [0.0; 2] } else { let m = moments(&self.parts(self.case(c))); [m[1], m[2]] }).collect();
        if self.vue == Vue::Vitesse { s.extend(u.iter().map(|u| u[0].hypot(u[1]))); return; }
        for j in 0..h { for i in 0..l {
            let (g, d) = (j * l + i.saturating_sub(1), j * l + (i + 1).min(l - 1));
            let (b, t) = (j.saturating_sub(1) * l + i, (j + 1).min(h - 1) * l + i);
            s.push(0.5 * (u[d][1] - u[g][1] - u[t][0] + u[b][0]));
        } }
    }
    fn nombres(&self) -> usize { 1 }
    fn cout(&self) -> f64 { 16.0 * self.g.nb() as f64 }
    fn mesures(&self) -> &'static [&'static str] { &["drag", "lift", "mass", "kinetic"] }
    fn mesure(&self, nom: &str) -> Option<f64> {
        Some(match nom { "drag" => self.force[0], "lift" => self.force[1],
            "mass" => (0..self.g.nb()).filter(|c| !self.murs[*c]).map(|c| f64::from(self.parts(self.case(c)).iter().sum::<f32>())).sum(),
            "kinetic" => (0..self.g.nb()).map(|c| { let u = self.vitesse(c); 0.5 * (u[0] * u[0] + u[1] * u[1]) }).sum(), _ => return None })
    }
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn l_equilibre_garde_masse_et_vitesse() {
        let m = moments(&equilibre(1.03, 0.07, -0.04));
        assert!((m[0] - 1.03).abs() < 1e-6 && (m[1] - 0.07).abs() < 1e-6 && (m[2] + 0.04).abs() < 1e-6);
        assert!((W.iter().sum::<f32>() - 1.0).abs() < 1e-6);
        for k in 0..9 { assert_eq!(E[k], E[OPP[k]].map(|x| -x)); assert!((equilibre(1.0, 0.0, 0.0)[k] - W[k]).abs() < 1e-7); }
    }
}
