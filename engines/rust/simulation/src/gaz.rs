//! Gaz de sphères dures dans une boîte, à deux ou trois dimensions. Les chocs sont élastiques : énergie et quantité de
//! mouvement se conservent. Une grille évite de comparer toutes les paires.
use crate::{Etat, Hasard, Noyau};

pub struct Gaz {
    pub boite: [f64; 3], pub rayon: f64, pub pesanteur: f64, pub dt: f64,
    pub lieux: Vec<[f64; 3]>, pub vitesses: Vec<[f64; 3]>, pub masses: Vec<f64>,
    /// Impulsion donnée aux parois et temps écoulé : leur rapport est la pression.
    impulsion: f64, temps: f64,
    tetes: Vec<u32>, suivants: Vec<u32>,
}
impl Gaz {
    /// Boîte centrée sur l'origine. Une profondeur nulle donne un gaz plan.
    pub fn new(boite: [f64; 3], rayon: f64, lieux: Vec<[f64; 3]>, vitesses: Vec<[f64; 3]>, masses: Vec<f64>, pesanteur: f64, dt: f64) -> Gaz { Gaz { boite, rayon, pesanteur, dt, suivants: vec![0; lieux.len()], lieux, vitesses, masses, impulsion: 0.0, temps: 0.0, tetes: Vec::new() } }
    /// `n` billes rangées sans se toucher, aux vitesses tirées au sort pour la température `t` (m = k = 1).
    pub fn remplit(boite: [f64; 3], rayon: f64, n: usize, t: f64, graine: u64, dt: f64) -> Option<Gaz> {
        let mut h = Hasard(graine);
        let d = 2.0 * rayon * 1.02;
        let nb = boite.map(|l| if l > 0.0 { ((l - 2.0 * rayon) / d + 1.0 + 1e-9).floor().max(0.0) as usize } else { 1 });
        let places = nb[0] * nb[1] * nb[2];
        if places < n { return None; }
        // Un réseau tiré au sort : assez lâche, il ne laisse voir aucun rang au bout de quelques chocs.
        let mut ordre: Vec<usize> = (0..places).collect();
        for k in 0..n { let j = k + (h.uniforme() * (places - k) as f64) as usize; ordre.swap(k, j); }
        let ici = |k: usize, x: usize| if boite[x] > 0.0 { (k as f64 - (nb[x] - 1) as f64 / 2.0) * ((boite[x] - 2.0 * rayon) / (nb[x].max(2) - 1) as f64) } else { 0.0 };
        let lieux: Vec<[f64; 3]> = ordre[..n].iter().map(|k| [ici(k % nb[0], 0), ici(k / nb[0] % nb[1], 1), ici(k / (nb[0] * nb[1]), 2)]).collect();
        let dims = if boite[2] > 0.0 { 3 } else { 2 };
        let mut v: Vec<[f64; 3]> = (0..n).map(|_| [0, 1, 2].map(|x| if x < dims { h.normal() } else { 0.0 })).collect();
        // Le gaz entier ne dérive pas, et sa température est exactement celle demandée.
        if n > 1 {
            let m = [0, 1, 2].map(|x| v.iter().map(|v| v[x]).sum::<f64>() / n as f64);
            for v in &mut v { for x in 0..3 { v[x] -= m[x]; } }
            let e: f64 = v.iter().flatten().map(|x| x * x).sum::<f64>() / (dims * n) as f64;
            for x in v.iter_mut().flatten() { *x *= (t / e.max(1e-300)).sqrt(); }
        }
        Some(Gaz::new(boite, rayon, lieux, v, vec![1.0; n], 0.0, dt))
    }
    fn choc(&mut self, i: usize, j: usize) {
        let (p, q) = (self.lieux[i], self.lieux[j]);
        let d = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
        let r2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
        let s = 2.0 * self.rayon;
        if r2 >= s * s || r2 == 0.0 { return; }
        let r = r2.sqrt();
        let n = d.map(|x| x / r);
        let (a, b) = (self.masses[i], self.masses[j]);
        let v: f64 = (0..3).map(|x| (self.vitesses[i][x] - self.vitesses[j][x]) * n[x]).sum();
        if v < 0.0 { let k = 2.0 * v / (a + b); for x in 0..3 { self.vitesses[i][x] -= k * b * n[x]; self.vitesses[j][x] += k * a * n[x]; } }
        // Deux billes entrées l'une dans l'autre se séparent, sans changer de vitesse.
        let e = (s - r) / (a + b);
        for x in 0..3 { self.lieux[i][x] += e * b * n[x]; self.lieux[j][x] -= e * a * n[x]; }
    }
    pub fn pression(&self) -> f64 {
        let b = self.boite;
        let bord = if b[2] > 0.0 { 2.0 * (b[0] * b[1] + b[1] * b[2] + b[0] * b[2]) } else { 2.0 * (b[0] + b[1]) };
        if self.temps > 0.0 { self.impulsion / (self.temps * bord) } else { 0.0 }
    }
    pub fn cinetique(&self) -> f64 { self.vitesses.iter().zip(&self.masses).map(|(v, m)| 0.5 * m * v.iter().map(|x| x * x).sum::<f64>()).sum() }
}
impl Noyau for Gaz {
    fn duree(&self) -> f64 { self.dt }
    fn avance(&mut self, _: u64) {
        let n = self.lieux.len();
        for i in 0..n {
            self.vitesses[i][1] -= self.pesanteur * self.dt;
            for x in 0..3 {
                self.lieux[i][x] += self.dt * self.vitesses[i][x];
                let m = self.boite[x] / 2.0 - self.rayon;
                if self.boite[x] <= 0.0 { continue; }
                let p = self.lieux[i][x];
                if p.abs() > m {
                    self.lieux[i][x] = m.copysign(p);
                    if self.vitesses[i][x] * p > 0.0 { self.impulsion += 2.0 * self.masses[i] * self.vitesses[i][x].abs(); self.vitesses[i][x] *= -1.0; }
                }
            }
        }
        self.temps += self.dt;
        // Une bille ne touche que celles de sa case et des cases voisines.
        let cote = 2.0 * self.rayon;
        let nb = self.boite.map(|l| ((l / cote).floor() as usize).clamp(1, 400));
        self.tetes.clear();
        self.tetes.resize(nb[0] * nb[1] * nb[2], u32::MAX);
        let place = |p: &[f64; 3], b: &[f64; 3]| [0, 1, 2].map(|x| if b[x] > 0.0 { (((p[x] / b[x] + 0.5) * nb[x] as f64) as usize).min(nb[x] - 1) } else { 0 });
        for i in 0..n { let c = place(&self.lieux[i], &self.boite); let k = c[0] + nb[0] * (c[1] + nb[1] * c[2]); self.suivants[i] = self.tetes[k]; self.tetes[k] = i as u32; }
        for i in 0..n {
            let c = place(&self.lieux[i], &self.boite);
            for z in c[2].saturating_sub(1)..=(c[2] + 1).min(nb[2] - 1) { for y in c[1].saturating_sub(1)..=(c[1] + 1).min(nb[1] - 1) { for x in c[0].saturating_sub(1)..=(c[0] + 1).min(nb[0] - 1) {
                let mut j = self.tetes[x + nb[0] * (y + nb[1] * z)];
                while j != u32::MAX { if (j as usize) < i { self.choc(i, j as usize); } j = self.suivants[j as usize]; }
            } } }
        }
    }
    fn etat(&self) -> Etat { Etat::Double(self.lieux.iter().chain(&self.vitesses).flatten().copied().chain([self.impulsion, self.temps]).collect()) }
    fn remet(&mut self, e: &Etat) {
        let Etat::Double(v) = e else { return };
        let n = 3 * self.lieux.len();
        for (p, q) in self.lieux.iter_mut().flatten().zip(&v[..n]) { *p = *q; }
        for (p, q) in self.vitesses.iter_mut().flatten().zip(&v[n..2 * n]) { *p = *q; }
        (self.impulsion, self.temps) = (v[2 * n], v[2 * n + 1]);
    }
    fn sortie(&self, s: &mut Vec<f32>) {
        s.clear();
        for (p, v) in self.lieux.iter().zip(&self.vitesses) { s.extend(p.map(|x| x as f32)); s.push(v.iter().map(|x| x * x).sum::<f64>().sqrt() as f32); }
    }
    fn nombres(&self) -> usize { 4 }
    fn cout(&self) -> f64 { self.lieux.len() as f64 * if self.boite[2] > 0.0 { 260.0 } else { 110.0 } }
    fn mesures(&self) -> &'static [&'static str] { &["energy", "pressure", "temperature"] }
    fn mesure(&self, nom: &str) -> Option<f64> {
        let dims = if self.boite[2] > 0.0 { 3.0 } else { 2.0 };
        Some(match nom { "energy" => self.cinetique(), "pressure" => self.pression(), "temperature" => 2.0 * self.cinetique() / (dims * self.lieux.len().max(1) as f64), _ => return None })
    }
}
