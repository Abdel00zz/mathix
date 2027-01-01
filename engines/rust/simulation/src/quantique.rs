//! Équation de Schrödinger à deux dimensions : i ψ′ = -½ Δψ + V ψ. Chaque pas est un produit de rotations (Strang, puis Crank et
//! Nicolson le long des lignes et des colonnes) : la probabilité totale reste égale à 1.
use crate::champ::Grille;
use crate::{Etat, Noyau};

type C = [f64; 2];
fn fois(a: C, b: C) -> C { [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]] }
fn inverse(a: C) -> C { let n = a[0] * a[0] + a[1] * a[1]; [a[0] / n, -a[1] / n] }

pub struct Quantique {
    pub g: Grille, pub dt: f64,
    psi: Vec<C>,
    /// e^(-i V dt/2) de chaque case ; un mur annule l'onde.
    phases: Vec<C>, murs: Vec<bool>, potentiel: Vec<f64>,
    /// Coefficients de la descente : ils ne changent pas d'un pas à l'autre.
    colonnes: Descente, lignes: Descente,
    tourne: Vec<C>, travail: Vec<C>,
}
/// Résolution de (1 + iH dt/2) ψ′ = (1 - iH dt/2) ψ le long des colonnes d'une grille de `l` par `h`, toutes ensemble.
struct Descente { l: usize, h: usize, r: f64, c: Vec<C>, inv: Vec<C> }
impl Descente {
    fn new(l: usize, h: usize, r: f64, mur: impl Fn(usize, usize) -> bool) -> Descente {
        let (mut c, mut inv) = (vec![[0.0; 2]; l * h], vec![[0.0; 2]; l * h]);
        for j in 0..h { for i in 0..l {
            if mur(i, j) { continue; }
            let q = if j > 0 { fois([0.0, -r], c[(j - 1) * l + i]) } else { [0.0; 2] };
            let v = inverse([1.0 - q[0], 2.0 * r - q[1]]);
            inv[j * l + i] = v;
            if j + 1 < h && !mur(i, j + 1) { c[j * l + i] = fois([0.0, -r], v); }
        } }
        Descente { l, h, r, c, inv }
    }
    fn resout(&self, psi: &mut [C], d: &mut [C]) {
        let (l, h, r) = (self.l, self.h, self.r);
        let vide = vec![[0.0; 2]; l];
        for j in 0..h {
            let (fait, reste) = d.split_at_mut(j * l);
            let avant = if j > 0 { &fait[(j - 1) * l..] } else { &vide[..] };
            let (bas, z, haut) = (if j > 0 { &psi[(j - 1) * l..j * l] } else { &vide[..] }, &psi[j * l..(j + 1) * l], if j + 1 < h { &psi[(j + 1) * l..(j + 2) * l] } else { &vide[..] });
            let (inv, d) = (&self.inv[j * l..(j + 1) * l], &mut reste[..l]);
            for i in 0..l {
                let lap = [bas[i][0] + haut[i][0] - 2.0 * z[i][0], bas[i][1] + haut[i][1] - 2.0 * z[i][1]];
                d[i] = fois([z[i][0] - r * (lap[1] + avant[i][1]), z[i][1] + r * (lap[0] + avant[i][0])], inv[i]);
            }
        }
        for j in (0..h).rev() {
            let (tete, suite) = psi.split_at_mut((j + 1) * l);
            let suite = if j + 1 < h { &suite[..l] } else { &vide[..] };
            let (z, c, d) = (&mut tete[j * l..], &self.c[j * l..(j + 1) * l], &d[j * l..(j + 1) * l]);
            for i in 0..l { let p = fois(c[i], suite[i]); z[i] = [d[i][0] - p[0], d[i][1] - p[1]]; }
        }
    }
}
/// Échange lignes et colonnes, par petits carrés pour rester dans la mémoire rapide.
fn transpose(de: &[C], vers: &mut [C], l: usize, h: usize) {
    const B: usize = 16;
    for y in (0..h).step_by(B) { for x in (0..l).step_by(B) { for j in y..(y + B).min(h) { for i in x..(x + B).min(l) { vers[i * h + j] = de[j * l + i]; } } } }
}
/// Paquet d'ondes : centre, élan, largeur.
pub struct Paquet { pub centre: [f64; 2], pub elan: [f64; 2], pub largeur: f64 }
impl Quantique {
    /// `ici(c)` : place du centre de la case `c`. `potentiel` infini : un mur.
    pub fn new(g: Grille, ici: impl Fn(usize) -> [f64; 2], paquets: &[Paquet], potentiel: Vec<f64>, dt: f64) -> Quantique {
        let murs: Vec<bool> = potentiel.iter().map(|v| !v.is_finite()).collect();
        let mut psi: Vec<C> = (0..g.nb()).map(|c| {
            if murs[c] { return [0.0; 2]; }
            let p = ici(c);
            paquets.iter().fold([0.0; 2], |s, q| {
                let (x, y) = (p[0] - q.centre[0], p[1] - q.centre[1]);
                let (a, t) = ((-(x * x + y * y) / (4.0 * q.largeur * q.largeur)).exp(), q.elan[0] * x + q.elan[1] * y);
                [s[0] + a * t.cos(), s[1] + a * t.sin()]
            })
        }).collect();
        let n: f64 = psi.iter().map(|z| z[0] * z[0] + z[1] * z[1]).sum::<f64>() * g.pas * g.pas;
        for z in &mut psi { *z = z.map(|x| x / n.max(1e-300).sqrt()); }
        let phases = potentiel.iter().map(|v| if v.is_finite() { let a = -v * dt / 2.0; [a.cos(), a.sin()] } else { [0.0; 2] }).collect();
        let r = dt / (4.0 * g.pas * g.pas);
        let (colonnes, lignes) = (Descente::new(g.l, g.h, r, |i, j| murs[j * g.l + i]), Descente::new(g.h, g.l, r, |j, i| murs[j * g.l + i]));
        Quantique { g, dt, tourne: vec![[0.0; 2]; psi.len()], travail: vec![[0.0; 2]; psi.len()], psi, phases, murs, potentiel, colonnes, lignes }
    }
    pub fn norme(&self) -> f64 { self.psi.iter().map(|z| z[0] * z[0] + z[1] * z[1]).sum::<f64>() * self.g.pas * self.g.pas }
    /// Probabilité dans les cases que `ou` désigne.
    pub fn part(&self, ou: impl Fn(usize) -> bool) -> f64 { self.psi.iter().enumerate().filter(|(c, _)| ou(*c)).map(|(_, z)| z[0] * z[0] + z[1] * z[1]).sum::<f64>() * self.g.pas * self.g.pas }
    pub fn energie(&self) -> f64 {
        let (l, h) = (self.g.l, self.g.h);
        let mut e = 0.0;
        let ecart = |a: C, b: C| (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2);
        for j in 0..h { for i in 0..l {
            let c = j * l + i;
            let z = self.psi[c];
            if !self.murs[c] { e += self.potentiel[c] * (z[0] * z[0] + z[1] * z[1]) * self.g.pas * self.g.pas; }
            // Au bord, l'onde est nulle.
            if i == 0 { e += 0.5 * ecart(z, [0.0; 2]); }
            if j == 0 { e += 0.5 * ecart(z, [0.0; 2]); }
            e += 0.5 * (ecart(z, if i + 1 < l { self.psi[c + 1] } else { [0.0; 2] }) + ecart(z, if j + 1 < h { self.psi[c + l] } else { [0.0; 2] }));
        } }
        e
    }
}
impl Noyau for Quantique {
    fn duree(&self) -> f64 { self.dt }
    fn avance(&mut self, _: u64) {
        for (z, p) in self.psi.iter_mut().zip(&self.phases) { *z = fois(*z, *p); }
        transpose(&self.psi, &mut self.tourne, self.g.l, self.g.h);
        self.lignes.resout(&mut self.tourne, &mut self.travail);
        transpose(&self.tourne, &mut self.psi, self.g.h, self.g.l);
        self.colonnes.resout(&mut self.psi, &mut self.travail);
        for (z, p) in self.psi.iter_mut().zip(&self.phases) { *z = fois(*z, *p); }
    }
    fn etat(&self) -> Etat { Etat::Double(self.psi.iter().flatten().copied().collect()) }
    fn remet(&mut self, e: &Etat) { if let Etat::Double(v) = e { for (z, x) in self.psi.iter_mut().flatten().zip(v) { *z = *x; } } }
    fn sortie(&self, s: &mut Vec<f32>) { s.clear(); s.extend(self.psi.iter().flatten().map(|x| *x as f32)); }
    fn nombres(&self) -> usize { 2 }
    fn cout(&self) -> f64 { 30.0 * self.g.nb() as f64 }
    fn mesures(&self) -> &'static [&'static str] { &["norm", "energy"] }
    fn mesure(&self, nom: &str) -> Option<f64> { Some(match nom { "norm" => self.norme(), "energy" => self.energie(), _ => return None }) }
}
