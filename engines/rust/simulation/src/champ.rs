//! Champs sur une grille : ondes, chaleur, réaction et diffusion. Les cases vont ligne par ligne, du bas vers le haut.
use crate::{Etat, Noyau};
use std::f64::consts::TAU;

/// Ce que fait le bord de la grille.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bord { Fixe, Libre, Absorbant }

#[derive(Clone, Copy)]
pub struct Grille { pub l: usize, pub h: usize,
    /// Côté d'une case.
    pub pas: f64 }
impl Grille { pub fn nb(&self) -> usize { self.l * self.h } }

/// Source ponctuelle : case, fréquence, amplitude, retard.
pub struct Source { pub case: usize, pub frequence: f64, pub amplitude: f64, pub phase: f64 }

/// Équation des ondes : u″ = c² Δu - a u′.
pub struct Onde {
    pub g: Grille, pub dt: f64, pub bord: Bord, pub amorti: f64, pub sources: Vec<Source>,
    /// (c dt / pas)² de chaque case ; négatif dans un mur, où l'onde reste nulle.
    k: Vec<f32>, u: Vec<f32>, avant: Vec<f32>, suite: Vec<f32>,
}
impl Onde {
    /// `vitesse` : une par case, nulle ou négative dans un mur. Le pas de temps respecte la condition de stabilité.
    pub fn new(g: Grille, depart: Vec<f32>, elan: &[f32], vitesse: &[f64], bord: Bord, amorti: f64, dt_max: f64) -> Onde {
        let c = vitesse.iter().copied().fold(1e-9, f64::max);
        // Un nombre entier de pas par image, sous la limite 1/√2.
        let dt = dt_max / (dt_max * c / (0.68 * g.pas)).ceil().max(1.0);
        let k: Vec<f32> = vitesse.iter().map(|v| if *v > 0.0 { (v * dt / g.pas).powi(2) as f32 } else { -1.0 }).collect();
        let u: Vec<f32> = depart.iter().zip(&k).map(|(u, k)| if *k < 0.0 { 0.0 } else { *u }).collect();
        let mut o = Onde { g, dt, bord, amorti, sources: Vec::new(), k, avant: u.clone(), suite: vec![0.0; u.len()], u };
        // Premier pas au second ordre : u(-dt) = u - dt u′ + dt²/2 c² Δu.
        o.etale(0.5, elan);
        std::mem::swap(&mut o.avant, &mut o.suite);
        o
    }
    fn voisins(&self, i: usize, j: usize) -> f32 {
        let (l, h) = (self.g.l, self.g.h);
        let c = j * l + i;
        let u = &self.u;
        // Au bord : 0 pour un bord tenu, la case elle-même pour un bord libre.
        let hors = if self.bord == Bord::Fixe { 0.0 } else { u[c] };
        (if i > 0 { u[c - 1] } else { hors }) + (if i + 1 < l { u[c + 1] } else { hors }) + (if j > 0 { u[c - l] } else { hors }) + (if j + 1 < h { u[c + l] } else { hors })
    }
    fn etale(&mut self, part: f32, elan: &[f32]) {
        let l = self.g.l;
        for j in 0..self.g.h { for i in 0..l {
            let c = j * l + i;
            self.suite[c] = if self.k[c] < 0.0 { 0.0 } else { self.u[c] + part * self.k[c] * (self.voisins(i, j) - 4.0 * self.u[c]) - self.dt as f32 * elan.get(c).copied().unwrap_or(0.0) };
        } }
    }
    /// Énergie du champ, ½ (u′/c)² + ½ |∇u|², au demi-pas où la méthode la conserve exactement.
    pub fn energie(&self) -> f64 {
        let (l, h) = (self.g.l, self.g.h);
        let v = |c: usize| (f64::from(self.u[c]), f64::from(self.avant[c]));
        let mut e = 0.0;
        for j in 0..h { for i in 0..l {
            let c = j * l + i;
            let (u, a) = v(c);
            if self.k[c] > 0.0 { e += 0.5 * (u - a).powi(2) / f64::from(self.k[c]); }
            for (dehors, d) in [(i + 1 >= l, 1), (j + 1 >= h, l)] {
                if !dehors { let (p, q) = v(c + d); e += 0.5 * (p - u) * (q - a); }
            }
            // Un bord tenu est un voisin de valeur nulle.
            if self.bord == Bord::Fixe { e += 0.5 * u * a * f64::from(u8::from(i == 0) + u8::from(i + 1 == l) + u8::from(j == 0) + u8::from(j + 1 == h)); }
        } }
        e
    }
}
impl Noyau for Onde {
    fn duree(&self) -> f64 { self.dt }
    fn avance(&mut self, rang: u64) {
        let (l, h) = (self.g.l, self.g.h);
        let a = (0.5 * self.amorti * self.dt) as f32;
        let (garde, div) = (1.0 - a, 1.0 / (1.0 + a));
        let bordee = |s: &Self, i: usize, j: usize| { let c = j * l + i; if s.k[c] < 0.0 { 0.0 } else { (2.0 * s.u[c] - garde * s.avant[c] + s.k[c] * (s.voisins(i, j) - 4.0 * s.u[c])) * div } };
        for i in 0..l { self.suite[i] = bordee(self, i, 0); self.suite[(h - 1) * l + i] = bordee(self, i, h - 1); }
        for j in 1..h - 1 {
            self.suite[j * l] = bordee(self, 0, j);
            self.suite[j * l + l - 1] = bordee(self, l - 1, j);
            // Le cœur de la grille, sans test : des tranches de même longueur, que le compilateur sait paralléliser.
            let d = j * l;
            let (u, bas, haut) = (&self.u[d..d + l], &self.u[d - l..d], &self.u[d + l..d + 2 * l]);
            let (avant, k, s) = (&self.avant[d..d + l], &self.k[d..d + l], &mut self.suite[d..d + l]);
            for i in 1..l - 1 {
                let v = (2.0 * u[i] - garde * avant[i] + k[i] * (u[i - 1] + u[i + 1] + bas[i] + haut[i] - 4.0 * u[i])) * div;
                s[i] = if k[i] < 0.0 { 0.0 } else { v };
            }
        }
        if self.bord == Bord::Absorbant {
            // Condition de Mur : au bord, l'onde ne fait que sortir.
            let mur = |s: &mut Self, c: usize, d: usize| if s.k[c] >= 0.0 { let r = s.k[c].sqrt(); s.suite[c] = s.u[d] + (r - 1.0) / (r + 1.0) * (s.suite[d] - s.u[c]); };
            for i in 1..l - 1 { mur(self, i, l + i); mur(self, (h - 1) * l + i, (h - 2) * l + i); }
            for j in 0..h { mur(self, j * l, j * l + 1); mur(self, j * l + l - 1, j * l + l - 2); }
        }
        let t = (rang + 1) as f64 * self.dt;
        for s in &self.sources { if self.k[s.case] >= 0.0 { self.suite[s.case] = (s.amplitude * (TAU * s.frequence * t + s.phase).sin() * (3.0 * t * s.frequence).min(1.0)) as f32; } }
        std::mem::swap(&mut self.avant, &mut self.u);
        std::mem::swap(&mut self.u, &mut self.suite);
    }
    fn etat(&self) -> Etat { Etat::Simple(self.u.iter().chain(&self.avant).copied().collect()) }
    fn remet(&mut self, e: &Etat) { if let Etat::Simple(v) = e { let n = self.u.len(); self.u.copy_from_slice(&v[..n]); self.avant.copy_from_slice(&v[n..]); } }
    fn sortie(&self, s: &mut Vec<f32>) { s.clear(); s.extend_from_slice(&self.u); }
    fn nombres(&self) -> usize { 1 }
    fn cout(&self) -> f64 { 6.0 * self.g.nb() as f64 }
    fn mesures(&self) -> &'static [&'static str] { &["energy", "max"] }
    fn mesure(&self, nom: &str) -> Option<f64> { Some(match nom { "energy" => self.energie(), "max" => self.u.iter().fold(0.0, |m, x| f64::from(x.abs()).max(m)), _ => return None }) }
}

/// Équation de la chaleur : u′ = D Δu. Directions alternées (Peaceman et Rachford) : stable pour tout pas.
pub struct Chaleur { pub g: Grille, pub dt: f64, pub bord: Bord, r: f64, tenues: Vec<bool>, u: Vec<f64>, demi: Vec<f64>, c: Vec<f64>, d: Vec<f64> }
impl Chaleur {
    /// `tenues` : cases dont la température ne change pas.
    pub fn new(g: Grille, depart: Vec<f64>, diffusion: f64, tenues: Vec<bool>, bord: Bord, dt: f64) -> Chaleur { let n = g.l.max(g.h); Chaleur { r: diffusion * dt / (2.0 * g.pas * g.pas), g, dt, bord, tenues, demi: depart.clone(), u: depart, c: vec![0.0; n], d: vec![0.0; n] } }
    /// Un demi-pas : implicite le long de `sens`, explicite en travers. `doux` : un pas entier, implicite et sans partie explicite ;
    /// les premiers le sont, sinon un départ à bords francs ferait osciller les cases voisines.
    fn balaie(&mut self, en_ligne: bool, doux: bool) {
        let (l, h) = (self.g.l, self.g.h);
        let (r, travers) = if doux { (2.0 * self.r, 0.0) } else { (self.r, self.r) };
        let (n, m, pas, saut) = if en_ligne { (l, h, 1, l) } else { (h, l, l, 1) };
        // Un bord tenu à zéro compte pour deux voisins ; un bord libre, pour aucun.
        let bout = if self.bord == Bord::Fixe { 1.0 } else { 0.0 };
        for q in 0..m {
            for k in 0..n {
                let i = q * saut + k * pas;
                let x = self.u[i];
                if self.tenues[i] { self.d[k] = x; self.c[k] = 0.0; continue; }
                let (g, dr) = (if q > 0 { self.u[i - saut] } else { x * (1.0 - bout) }, if q + 1 < m { self.u[i + saut] } else { x * (1.0 - bout) });
                let d = x + travers * (g + dr - 2.0 * x);
                let voisins = f64::from(u8::from(k > 0) + u8::from(k + 1 < n)) + if k == 0 { bout } else { 0.0 } + if k + 1 == n { bout } else { 0.0 };
                let (a, b) = (if k > 0 { -r } else { 0.0 }, 1.0 + r * voisins);
                let c = if k + 1 < n { -r } else { 0.0 };
                let p = b - a * if k > 0 { self.c[k - 1] } else { 0.0 };
                self.c[k] = c / p;
                self.d[k] = (d - a * if k > 0 { self.d[k - 1] } else { 0.0 }) / p;
            }
            let mut suite = 0.0;
            for k in (0..n).rev() { suite = self.d[k] - self.c[k] * suite; self.demi[q * saut + k * pas] = suite; }
        }
        std::mem::swap(&mut self.u, &mut self.demi);
    }
    pub fn moyenne(&self) -> f64 { self.u.iter().sum::<f64>() / self.u.len() as f64 }
}
impl Noyau for Chaleur {
    fn duree(&self) -> f64 { self.dt }
    fn avance(&mut self, rang: u64) { let doux = rang < 2; self.balaie(true, doux); self.balaie(false, doux); }
    fn etat(&self) -> Etat { Etat::Double(self.u.clone()) }
    fn remet(&mut self, e: &Etat) { if let Etat::Double(v) = e { self.u.copy_from_slice(v); } }
    fn sortie(&self, s: &mut Vec<f32>) { s.clear(); s.extend(self.u.iter().map(|x| *x as f32)); }
    fn nombres(&self) -> usize { 1 }
    fn cout(&self) -> f64 { 24.0 * self.g.nb() as f64 }
    fn mesures(&self) -> &'static [&'static str] { &["mean", "max", "min"] }
    fn mesure(&self, nom: &str) -> Option<f64> { Some(match nom { "mean" => self.moyenne(), "max" => self.u.iter().copied().fold(f64::MIN, f64::max), "min" => self.u.iter().copied().fold(f64::MAX, f64::min), _ => return None }) }
}

/// Réaction et diffusion de Gray et Scott : deux substances dont le mélange dessine taches et rayures.
pub struct Reaction { pub g: Grille, pub apport: f32, pub retrait: f32, pub diffusions: [f32; 2],
    /// Pas de calcul par seconde de la simulation.
    pub rythme: f64, u: Vec<f32>, v: Vec<f32>, suite: [Vec<f32>; 2] }
impl Reaction {
    pub fn new(g: Grille, v: Vec<f32>, apport: f64, retrait: f64, rythme: f64) -> Reaction { let n = g.nb(); Reaction { g, apport: apport as f32, retrait: retrait as f32, diffusions: [0.21, 0.105], rythme, u: v.iter().map(|x| 1.0 - 0.5 * x).collect(), v, suite: [vec![0.0; n], vec![0.0; n]] } }
}
impl Noyau for Reaction {
    fn duree(&self) -> f64 { 1.0 / self.rythme }
    fn avance(&mut self, _: u64) {
        let (l, h) = (self.g.l, self.g.h);
        let (f, k, [a, b]) = (self.apport, self.apport + self.retrait, self.diffusions);
        let [su, sv] = &mut self.suite;
        // Les bords opposés se touchent.
        for j in 0..h {
            let (d, bas, haut) = (j * l, (j + h - 1) % h * l, (j + 1) % h * l);
            let (u, ub, uh) = (&self.u[d..d + l], &self.u[bas..bas + l], &self.u[haut..haut + l]);
            let (v, vb, vh) = (&self.v[d..d + l], &self.v[bas..bas + l], &self.v[haut..haut + l]);
            let (x, y) = (&mut su[d..d + l], &mut sv[d..d + l]);
            let mut une = |i: usize, g: usize, r: usize| {
                let c = u[i] * v[i] * v[i];
                x[i] = u[i] + a * (u[g] + u[r] + ub[i] + uh[i] - 4.0 * u[i]) - c + f * (1.0 - u[i]);
                y[i] = v[i] + b * (v[g] + v[r] + vb[i] + vh[i] - 4.0 * v[i]) + c - k * v[i];
            };
            une(0, l - 1, 1);
            for i in 1..l - 1 { une(i, i - 1, i + 1); }
            une(l - 1, l - 2, 0);
        }
        std::mem::swap(&mut self.u, su);
        std::mem::swap(&mut self.v, sv);
    }
    fn etat(&self) -> Etat { Etat::Simple(self.u.iter().chain(&self.v).copied().collect()) }
    fn remet(&mut self, e: &Etat) { if let Etat::Simple(v) = e { let n = self.u.len(); self.u.copy_from_slice(&v[..n]); self.v.copy_from_slice(&v[n..]); } }
    fn sortie(&self, s: &mut Vec<f32>) { s.clear(); s.extend_from_slice(&self.v); }
    fn nombres(&self) -> usize { 1 }
    fn cout(&self) -> f64 { 12.0 * self.g.nb() as f64 }
    fn mesures(&self) -> &'static [&'static str] { &["mean", "max"] }
    fn mesure(&self, nom: &str) -> Option<f64> { Some(match nom { "mean" => self.v.iter().map(|x| f64::from(*x)).sum::<f64>() / self.v.len() as f64, "max" => self.v.iter().fold(0.0, |m, x| f64::from(*x).max(m)), _ => return None }) }
}
