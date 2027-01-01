//! Tissu : une grille de masses reliées par des liens qui résistent à l'étirement. Chaque pas est coupé en petits pas, et les
//! liens y sont corrigés une fois (dynamique par positions, XPBD) : le tissu reste stable, même raide.
use crate::{Etat, Noyau};

pub struct Obstacle { pub centre: [f64; 3], pub rayon: f64 }
struct Lien { a: u32, b: u32, long: f64, souplesse: f64 }

pub struct Tissu {
    pub nu: usize, pub nv: usize, pub dt: f64, pub petits: usize,
    pub pesanteur: [f64; 3], pub vent: [f64; 3], pub frein: f64, pub sol: Option<f64>, pub obstacles: Vec<Obstacle>,
    pub lieux: Vec<[f64; 3]>, vitesses: Vec<[f64; 3]>, legers: Vec<f64>, liens: Vec<Lien>, avant: Vec<[f64; 3]>,
}
impl Tissu {
    /// Grille de `nu` par `nv` carrés dont `place(i, j)` donne les nœuds ; `tenu(i, j)` dit ceux qui ne bougent pas.
    pub fn new(nu: usize, nv: usize, place: impl Fn(usize, usize) -> [f64; 3], tenu: impl Fn(usize, usize) -> bool, souplesse: f64, dt: f64) -> Tissu {
        let k = |i: usize, j: usize| (i * (nv + 1) + j) as u32;
        let (mut lieux, mut legers) = (Vec::new(), Vec::new());
        for i in 0..=nu { for j in 0..=nv { lieux.push(place(i, j)); legers.push(if tenu(i, j) { 0.0 } else { 1.0 }); } }
        let mut liens = Vec::new();
        let mut lie = |a: u32, b: u32, s: f64| { let (p, q) = (lieux[a as usize], lieux[b as usize]); let d: f64 = (0..3).map(|x: usize| (p[x] - q[x]) * (p[x] - q[x])).sum(); liens.push(Lien { a, b, long: d.sqrt(), souplesse: s }); };
        for i in 0..=nu { for j in 0..=nv {
            if i < nu { lie(k(i, j), k(i + 1, j), souplesse); }
            if j < nv { lie(k(i, j), k(i, j + 1), souplesse); }
            if i < nu && j < nv { lie(k(i, j), k(i + 1, j + 1), 20.0 * souplesse); lie(k(i + 1, j), k(i, j + 1), 20.0 * souplesse); }
            // Un lien sur deux nœuds s'oppose au pli.
            if i + 2 <= nu { lie(k(i, j), k(i + 2, j), 400.0 * souplesse); }
            if j + 2 <= nv { lie(k(i, j), k(i, j + 2), 400.0 * souplesse); }
        } }
        let n = lieux.len();
        Tissu { nu, nv, dt, petits: 10, pesanteur: [0.0, 0.0, -9.81], vent: [0.0; 3], frein: 0.4, sol: None, obstacles: Vec::new(), avant: lieux.clone(), lieux, vitesses: vec![[0.0; 3]; n], legers, liens }
    }
    /// Plus grand allongement relatif d'un fil.
    pub fn etirement(&self) -> f64 { self.liens.iter().take_while(|_| true).filter(|l| l.long > 0.0).map(|l| { let (p, q) = (self.lieux[l.a as usize], self.lieux[l.b as usize]); ((0..3).map(|x| (p[x] - q[x]).powi(2)).sum::<f64>().sqrt() / l.long - 1.0).max(0.0) }).fold(0.0, f64::max) }
}
impl Noyau for Tissu {
    fn duree(&self) -> f64 { self.dt }
    fn avance(&mut self, rang: u64) {
        let h = self.dt / self.petits as f64;
        let garde = (1.0 - self.frein * h).max(0.0);
        for petit in 0..self.petits {
            // Le vent tourne un peu : un souffle régulier laisserait le tissu figé.
            let t = (rang as f64 * self.petits as f64 + petit as f64) * h;
            let souffle = 0.7 + 0.3 * (1.7 * t).sin() + 0.25 * (4.1 * t + 0.8).sin();
            let venteux = self.vent != [0.0; 3];
            if venteux {
                let nv = self.nv + 1;
                for i in 0..self.nu { for j in 0..self.nv {
                    let c = [i * nv + j, (i + 1) * nv + j, (i + 1) * nv + j + 1, i * nv + j + 1];
                    let (p, q, r, s) = (self.lieux[c[0]], self.lieux[c[1]], self.lieux[c[2]], self.lieux[c[3]]);
                    let (u, v) = ([0, 1, 2].map(|x| r[x] - p[x]), [0, 1, 2].map(|x| s[x] - q[x]));
                    let n = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
                    let l = n.iter().map(|x| x * x).sum::<f64>().sqrt().max(1e-12);
                    let w = self.vitesses[c[0]];
                    let pousse = (0..3).map(|x| (self.vent[x] * souffle - w[x]) * n[x] / l).sum::<f64>();
                    for k in c { if self.legers[k] > 0.0 { for x in 0..3 { self.vitesses[k][x] += 0.25 * h * pousse * n[x] / l; } } }
                } }
            }
            for k in 0..self.lieux.len() {
                self.avant[k] = self.lieux[k];
                if self.legers[k] == 0.0 { continue; }
                for x in 0..3 { self.vitesses[k][x] = self.vitesses[k][x] * garde + h * self.pesanteur[x]; self.lieux[k][x] += h * self.vitesses[k][x]; }
            }
            for l in &self.liens {
                let (a, b) = (l.a as usize, l.b as usize);
                let w = self.legers[a] + self.legers[b];
                if w == 0.0 { continue; }
                let (p, q) = (self.lieux[a], self.lieux[b]);
                let d = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
                let r = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                if r == 0.0 { continue; }
                let k = (l.long - r) / (r * (w + l.souplesse / (h * h)));
                for x in 0..3 { self.lieux[a][x] += k * self.legers[a] * d[x]; self.lieux[b][x] -= k * self.legers[b] * d[x]; }
            }
            for k in 0..self.lieux.len() {
                if self.legers[k] == 0.0 { continue; }
                let mut colle = false;
                for o in &self.obstacles {
                    let d = [0, 1, 2].map(|x| self.lieux[k][x] - o.centre[x]);
                    let r = d.iter().map(|x| x * x).sum::<f64>().sqrt();
                    if r < o.rayon && r > 0.0 { for x in 0..3 { self.lieux[k][x] = o.centre[x] + d[x] * o.rayon / r; } colle = true; }
                }
                if let Some(z) = self.sol && self.lieux[k][2] < z { self.lieux[k][2] = z; colle = true; }
                // Le frottement retient une part du glissement.
                if colle { for x in 0..3 { self.lieux[k][x] -= 0.15 * (self.lieux[k][x] - self.avant[k][x]); } for o in &self.obstacles { let d = [0, 1, 2].map(|x| self.lieux[k][x] - o.centre[x]); let r = d.iter().map(|x| x * x).sum::<f64>().sqrt(); if r < o.rayon && r > 0.0 { for x in 0..3 { self.lieux[k][x] = o.centre[x] + d[x] * o.rayon / r; } } } if let Some(z) = self.sol { self.lieux[k][2] = self.lieux[k][2].max(z); } }
                for x in 0..3 { self.vitesses[k][x] = (self.lieux[k][x] - self.avant[k][x]) / h; }
            }
        }
    }
    fn etat(&self) -> Etat { Etat::Double(self.lieux.iter().chain(&self.vitesses).flatten().copied().collect()) }
    fn remet(&mut self, e: &Etat) {
        let Etat::Double(v) = e else { return };
        let n = 3 * self.lieux.len();
        for (p, q) in self.lieux.iter_mut().flatten().zip(&v[..n]) { *p = *q; }
        for (p, q) in self.vitesses.iter_mut().flatten().zip(&v[n..]) { *p = *q; }
    }
    fn sortie(&self, s: &mut Vec<f32>) { s.clear(); s.extend(self.lieux.iter().flatten().map(|x| *x as f32)); }
    fn nombres(&self) -> usize { 3 }
    fn cout(&self) -> f64 { (self.liens.len() * self.petits * 14 + self.lieux.len() * self.petits * 20) as f64 }
    fn mesures(&self) -> &'static [&'static str] { &["stretch", "kinetic"] }
    fn mesure(&self, nom: &str) -> Option<f64> { Some(match nom { "stretch" => self.etirement(), "kinetic" => self.vitesses.iter().flatten().map(|x| 0.5 * x * x).sum(), _ => return None }) }
}
