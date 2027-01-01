//! Corps qui s'attirent, ou charges qui se repoussent. Pas saute-mouton : l'énergie ne dérive pas. Au-delà de quelques
//! centaines de corps, un arbre remplace un groupe lointain par son centre (Barnes et Hut).
use crate::{Etat, Noyau};

/// Au-delà, l'arbre va plus vite que toutes les paires.
const DIRECT: usize = 220;
/// Corps d'une feuille : ils partagent une seule liste de voisins.
const FEUILLE: usize = 24;
/// Au-delà, des corps confondus restent ensemble.
const PROFOND: usize = 40;

/// Un groupe de corps, de `debut` à `fin` dans l'ordre de l'arbre ; `suivant` est le premier nœud qui n'en fait pas partie.
#[derive(Clone, Copy)]
struct Noeud { bas: [f64; 3], haut: [f64; 3], cote: f64, masse: f64, bary: [f64; 3], debut: u32, fin: u32, suivant: u32, feuille: bool }

pub struct Corps {
    pub masses: Vec<f64>,
    /// Charges : si elles existent, la force suit q q′ et non m m′.
    pub charges: Option<Vec<f64>>,
    pub g: f64, pub adouci: f64, pub ouverture: f64, pub dt: f64,
    pub lieux: Vec<[f64; 3]>, pub vitesses: Vec<[f64; 3]>,
    forces: Vec<[f64; 3]>, arbre: Vec<Noeud>, ordre: Vec<u32>, a_jour: bool,
}
impl Corps {
    pub fn new(lieux: Vec<[f64; 3]>, vitesses: Vec<[f64; 3]>, masses: Vec<f64>, g: f64, adouci: f64, dt: f64) -> Corps {
        let n = lieux.len();
        Corps { masses, charges: None, g, adouci, ouverture: 0.6, dt, lieux, vitesses, forces: vec![[0.0; 3]; n], arbre: Vec::new(), ordre: Vec::new(), a_jour: false }
    }
    fn paires(&mut self) {
        let n = self.lieux.len();
        let e2 = self.adouci * self.adouci;
        self.forces.fill([0.0; 3]);
        for i in 0..n {
            let (p, m) = (self.lieux[i], self.masses[i]);
            let mut f = [0.0; 3];
            for j in i + 1..n {
                let q = self.lieux[j];
                let d = [q[0] - p[0], q[1] - p[1], q[2] - p[2]];
                let r2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2] + e2;
                if r2 == 0.0 { continue; }
                let k = self.g / (r2 * r2.sqrt());
                // Accélérations de i et de j : opposées, au rapport des masses.
                let (a, b) = match &self.charges { None => (k * self.masses[j], k * m), Some(c) => { let q = -k * c[i] * c[j]; (q / m, q / self.masses[j]) } };
                let g = &mut self.forces[j];
                for x in 0..3 { f[x] += a * d[x]; g[x] -= b * d[x]; }
            }
            for x in 0..3 { self.forces[i][x] += f[x]; }
        }
    }
    /// Range les corps `debut..fin` dans l'arbre, coupé en huit autour de `centre`.
    fn plante(&mut self, debut: usize, fin: usize, centre: [f64; 3], demi: f64, profondeur: usize) {
        let ici = self.arbre.len();
        let (mut bas, mut haut, mut masse, mut bary) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3], 0.0, [0.0; 3]);
        for i in &self.ordre[debut..fin] {
            let (p, m) = (self.lieux[*i as usize], self.masses[*i as usize]);
            masse += m;
            for x in 0..3 { bas[x] = bas[x].min(p[x]); haut[x] = haut[x].max(p[x]); bary[x] += m * p[x]; }
        }
        let feuille = fin - debut <= FEUILLE || profondeur > PROFOND;
        let cote = (0..3).map(|x| haut[x] - bas[x]).fold(0.0, f64::max);
        self.arbre.push(Noeud { bas, haut, cote, masse, bary: bary.map(|x| x / masse), debut: debut as u32, fin: fin as u32, suivant: 0, feuille });
        if !feuille {
            // Un tri par octant, qui garde l'ordre des corps d'un même octant.
            let octant = |i: u32| (0..3).fold(0, |k, x| k | usize::from(self.lieux[i as usize][x] > centre[x]) << x);
            let mut bornes = [0usize; 9];
            let l: Vec<(usize, u32)> = self.ordre[debut..fin].iter().map(|i| (octant(*i), *i)).collect();
            for (k, _) in &l { bornes[k + 1] += 1; }
            for k in 0..8 { bornes[k + 1] += bornes[k]; }
            let mut place = bornes;
            for (k, i) in l { self.ordre[debut + place[k]] = i; place[k] += 1; }
            for k in 0..8 {
                if bornes[k] == bornes[k + 1] { continue; }
                let h = demi / 2.0;
                self.plante(debut + bornes[k], debut + bornes[k + 1], [0, 1, 2].map(|x| centre[x] + if k >> x & 1 == 1 { h } else { -h }), h, profondeur + 1);
            }
        }
        self.arbre[ici].suivant = self.arbre.len() as u32;
    }
    fn cueille(&mut self) {
        let n = self.lieux.len();
        let (mut a, mut b) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for p in &self.lieux { for x in 0..3 { a[x] = a[x].min(p[x]); b[x] = b[x].max(p[x]); } }
        self.ordre.clear();
        self.ordre.extend(0..n as u32);
        self.arbre.clear();
        self.plante(0, n, [0, 1, 2].map(|x| (a[x] + b[x]) / 2.0), (0..3).map(|x| b[x] - a[x]).fold(1e-9, f64::max) / 2.0, 0);
        let (e2, t) = ((self.adouci * self.adouci) as f32, self.ouverture);
        // Ce qui attire un groupe : des centres lointains et des corps proches, vus depuis le milieu du groupe.
        let mut vus: [Vec<f32>; 4] = Default::default();
        for f in 0..self.arbre.len() {
            let feuille = self.arbre[f];
            if !feuille.feuille { continue; }
            let o = [0, 1, 2].map(|x| (feuille.bas[x] + feuille.haut[x]) / 2.0);
            for v in &mut vus { v.clear(); }
            let mut k = 0;
            while k < self.arbre.len() {
                let q = &self.arbre[k];
                // Distance du groupe au centre de masse : zéro s'il est dedans.
                let r2: f64 = (0..3).map(|x| (feuille.bas[x] - q.bary[x]).max(q.bary[x] - feuille.haut[x]).max(0.0).powi(2)).sum();
                if q.cote * q.cote < t * t * r2 { for x in 0..3 { vus[x].push((q.bary[x] - o[x]) as f32); } vus[3].push(q.masse as f32); k = q.suivant as usize; continue; }
                if q.feuille { for i in &self.ordre[q.debut as usize..q.fin as usize] { let p = self.lieux[*i as usize]; for x in 0..3 { vus[x].push((p[x] - o[x]) as f32); } vus[3].push(self.masses[*i as usize] as f32); } k = q.suivant as usize; continue; }
                k += 1;
            }
            for i in &self.ordre[feuille.debut as usize..feuille.fin as usize] {
                let p = self.lieux[*i as usize];
                self.forces[*i as usize] = attire([0, 1, 2].map(|x| (p[x] - o[x]) as f32), &vus, e2).map(|x| self.g * f64::from(x));
            }
        }
    }
    fn pousse(&mut self) { if self.charges.is_some() || self.lieux.len() <= DIRECT { self.paires(); } else { self.cueille(); } self.a_jour = true; }
    /// Écart relatif moyen entre l'arbre et le calcul de toutes les paires.
    pub fn ecart_arbre(&mut self) -> f64 {
        self.paires();
        let exactes = self.forces.clone();
        self.cueille();
        self.a_jour = false;
        let norme = |f: [f64; 3]| f.iter().map(|x| x * x).sum::<f64>().sqrt();
        exactes.iter().zip(&self.forces).map(|(a, b)| norme([a[0] - b[0], a[1] - b[1], a[2] - b[2]]) / norme(*a).max(1e-300)).sum::<f64>() / exactes.len() as f64
    }
    pub fn cinetique(&self) -> f64 { self.vitesses.iter().zip(&self.masses).map(|(v, m)| 0.5 * m * v.iter().map(|x| x * x).sum::<f64>()).sum() }
    pub fn potentielle(&self) -> f64 {
        let mut s = 0.0;
        for i in 0..self.lieux.len() { for j in i + 1..self.lieux.len() {
            let r2 = (0..3).map(|x| (self.lieux[i][x] - self.lieux[j][x]).powi(2)).sum::<f64>() + self.adouci * self.adouci;
            s -= self.g / r2.sqrt() * match &self.charges { None => self.masses[i] * self.masses[j], Some(c) => -c[i] * c[j] };
        } }
        s
    }
    pub fn moment(&self) -> f64 { self.lieux.iter().zip(&self.vitesses).zip(&self.masses).map(|((p, v), m)| m * (p[0] * v[1] - p[1] * v[0])).sum() }
}
impl Noyau for Corps {
    fn duree(&self) -> f64 { self.dt }
    fn avance(&mut self, _: u64) {
        if !self.a_jour { self.pousse(); }
        let h = self.dt / 2.0;
        for i in 0..self.lieux.len() { for x in 0..3 { self.vitesses[i][x] += h * self.forces[i][x]; self.lieux[i][x] += self.dt * self.vitesses[i][x]; } }
        self.pousse();
        for (v, f) in self.vitesses.iter_mut().zip(&self.forces) { for x in 0..3 { v[x] += h * f[x]; } }
    }
    fn etat(&self) -> Etat { Etat::Double(self.lieux.iter().chain(&self.vitesses).flatten().copied().collect()) }
    fn remet(&mut self, e: &Etat) {
        let Etat::Double(v) = e else { return };
        let n = 3 * self.lieux.len();
        for (p, q) in self.lieux.iter_mut().flatten().zip(&v[..n]) { *p = *q; }
        for (p, q) in self.vitesses.iter_mut().flatten().zip(&v[n..]) { *p = *q; }
        // Les forces se refont depuis les places : le même calcul, donc les mêmes nombres.
        self.a_jour = false;
    }
    fn sortie(&self, s: &mut Vec<f32>) {
        s.clear();
        for (p, v) in self.lieux.iter().zip(&self.vitesses) { s.extend(p.map(|x| x as f32)); s.push(v.iter().map(|x| x * x).sum::<f64>().sqrt() as f32); }
    }
    fn nombres(&self) -> usize { 4 }
    fn cout(&self) -> f64 { let n = self.lieux.len() as f64; if self.charges.is_some() || n <= DIRECT as f64 { 6.0 * n * n + 40.0 * n } else { 60.0 * n * n.log2() } }
    fn mesures(&self) -> &'static [&'static str] { &["energy", "kinetic", "potential", "momentum"] }
    fn mesure(&self, nom: &str) -> Option<f64> { Some(match nom { "energy" => self.cinetique() + self.potentielle(), "kinetic" => self.cinetique(), "potential" => self.potentielle(), "momentum" => self.moment(), _ => return None }) }
}
impl Corps {
    /// Accélération de chaque corps, à l'instant présent.
    pub fn accelerations(mut self) -> Vec<[f64; 3]> { self.pousse(); self.forces }
}

/// Somme de m d / (d² + e²)^(3/2) sur tous les corps vus, par paquets de huit que le processeur traite ensemble.
fn attire(p: [f32; 3], vus: &[Vec<f32>; 4], e2: f32) -> [f32; 3] {
    const L: usize = 8;
    // Un corps ne s'attire pas : sa distance nulle ne doit pas diviser.
    let une = |x: f32, y: f32, z: f32, m: f32| { let d = [x - p[0], y - p[1], z - p[2]]; let r2 = d[0] * d[0] + d[1] * d[1] + d[2] * d[2] + e2 + 1e-18; let k = m / (r2 * r2.sqrt()); d.map(|x| x * k) };
    let mut s = [[0.0f32; L]; 3];
    let [x, y, z, m] = vus;
    let (x, y, z, m) = (x.as_chunks::<L>(), y.as_chunks::<L>(), z.as_chunks::<L>(), m.as_chunks::<L>());
    for (((x, y), z), m) in x.0.iter().zip(y.0).zip(z.0).zip(m.0) {
        let mut f = [[0.0f32; L]; 3];
        for k in 0..L { let q = une(x[k], y[k], z[k], m[k]); (f[0][k], f[1][k], f[2][k]) = (q[0], q[1], q[2]); }
        for c in 0..3 { for k in 0..L { s[c][k] += f[c][k]; } }
    }
    let mut r = s.map(|l| l.iter().sum::<f32>());
    for k in 0..x.1.len() { let q = une(x.1[k], y.1[k], z.1[k], m.1[k]); for c in 0..3 { r[c] += q[c]; } }
    r
}
