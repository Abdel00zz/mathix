//! Le temps d'une simulation. Des jalons gardent l'état de loin en loin : revenir en arrière ne refait que quelques pas.
use crate::{Etat, Noyau};
use std::collections::VecDeque;

/// Mémoire des jalons, en octets. Au-delà, un jalon sur deux s'en va.
const MEMOIRE: usize = 48 << 20;

pub struct Bobine {
    pub noyau: Box<dyn Noyau>,
    rang: u64,
    jalons: Vec<(u64, Etat)>,
    ecart: u64,
    memoire: usize,
    /// Sorties aux deux pas qui entourent l'instant demandé, et leurs rangs.
    avant: Vec<f32>, apres: Vec<f32>, vus: [u64; 2],
    /// Sorties passées, une tous les `maille` pas, sur `longueur` pas : la trace d'un point.
    passe: VecDeque<(u64, Vec<f32>)>, maille: u64, longueur: u64,
    /// Pas calculés depuis l'ouverture.
    pub faits: u64,
}
impl Bobine {
    pub fn new(noyau: Box<dyn Noyau>) -> Bobine {
        let depart = noyau.etat();
        // Un jalon coûte une copie : on en pose assez pour qu'un retour reste sous un quart de seconde.
        let ecart = (2.5e7 / noyau.cout().max(1.0)).clamp(8.0, 256.0) as u64;
        Bobine { noyau, rang: 0, memoire: depart.octets(), jalons: vec![(0, depart)], ecart, avant: Vec::new(), apres: Vec::new(), vus: [u64::MAX; 2], passe: VecDeque::new(), maille: 1, longueur: 0, faits: 0 }
    }
    /// Garde la trace des `duree` dernières secondes, en `points` relevés au plus.
    pub fn trace(&mut self, duree: f64, points: usize) {
        self.longueur = (duree / self.noyau.duree()).ceil().max(0.0) as u64;
        self.maille = self.longueur.div_ceil(points.max(1) as u64).max(1);
        self.longueur = self.longueur.div_ceil(self.maille) * self.maille;
        self.passe.clear();
        self.vus = [u64::MAX; 2];
    }
    /// Dernier pas dont on a besoin pour montrer l'instant `t`.
    fn cible(&self, t: f64) -> (u64, f32) {
        let x = (t.max(0.0) / self.noyau.duree()).min(1e15);
        // Un instant à un milliardième de pas d'un rang est ce rang.
        let n = (x + 1e-9).floor();
        (n as u64 + 1, (x - n).clamp(0.0, 1.0) as f32)
    }
    /// Opérations à faire avant de pouvoir montrer l'instant `t`.
    pub fn reste(&self, t: f64) -> f64 {
        let (fin, _) = self.cible(t);
        if self.vus[1] == fin { return 0.0; }
        let depart = if self.pret(fin) { self.rang } else { self.jalon(fin).0 };
        (fin - depart.min(fin)) as f64 * self.noyau.cout()
    }
    /// Peut-on continuer d'ici, sans revenir à un jalon ? La trace doit être entière.
    fn pret(&self, fin: u64) -> bool {
        self.rang < fin && (self.longueur == 0 || {
            let debut = (fin - 1).saturating_sub(self.longueur).div_ceil(self.maille) * self.maille;
            debut >= self.rang || self.passe.front().is_some_and(|p| p.0 <= debut)
        })
    }
    fn jalon(&self, fin: u64) -> &(u64, Etat) {
        let debut = (fin - 1).saturating_sub(self.longueur);
        &self.jalons[self.jalons.partition_point(|j| j.0 <= debut) - 1]
    }
    fn pas(&mut self) {
        self.noyau.avance(self.rang);
        self.rang += 1;
        self.faits += 1;
        if self.rang.is_multiple_of(self.ecart) && self.jalons.last().is_some_and(|j| j.0 < self.rang) {
            let e = self.noyau.etat();
            self.memoire += e.octets();
            self.jalons.push((self.rang, e));
            if self.memoire > MEMOIRE {
                self.ecart *= 2;
                let ecart = self.ecart;
                self.jalons.retain(|j| j.0.is_multiple_of(ecart));
                self.memoire = self.jalons.iter().map(|j| j.1.octets()).sum();
            }
        }
    }
    fn releve(&mut self) {
        if self.longueur == 0 || !self.rang.is_multiple_of(self.maille) || self.passe.back().is_some_and(|p| p.0 >= self.rang) { return; }
        let garde = self.longueur / self.maille + 2;
        let mut v = if self.passe.len() as u64 > garde { self.passe.pop_front().map(|p| p.1).unwrap_or_default() } else { Vec::new() };
        self.noyau.sortie(&mut v);
        self.passe.push_back((self.rang, v));
    }
    /// Avance d'au plus `cout` opérations vers l'instant `t` ; vrai quand il est prêt à être montré.
    pub fn approche(&mut self, t: f64, cout: f64) -> bool {
        let (fin, _) = self.cible(t);
        if self.vus[1] == fin { return true; }
        if !self.pret(fin) {
            let (rang, etat) = self.jalon(fin).clone();
            self.noyau.remet(&etat);
            self.rang = rang;
            self.passe.clear();
            self.vus = [u64::MAX; 2];
        }
        self.releve();
        let mut reste = cout;
        while self.rang < fin {
            if self.rang + 1 == fin { self.noyau.sortie(&mut self.avant); self.vus[0] = self.rang; }
            if reste <= 0.0 { return false; }
            self.pas();
            self.releve();
            reste -= self.noyau.cout();
        }
        self.noyau.sortie(&mut self.apres);
        self.vus = [fin - 1, fin];
        true
    }
    /// Ce qui se dessine à l'instant `t`, entre deux pas voisins.
    pub fn a(&mut self, t: f64, sortie: &mut Vec<f32>) {
        self.approche(t, f64::INFINITY);
        let k = self.cible(t).1;
        sortie.clear();
        sortie.extend(self.avant.iter().zip(&self.apres).map(|(a, b)| a + (b - a) * k));
    }
    /// Relevés passés, du plus ancien au plus récent, qui précèdent l'instant montré par `a`.
    pub fn traces(&self) -> impl Iterator<Item = &[f32]> {
        let fin = self.vus[0];
        let debut = fin.saturating_sub(self.longueur);
        self.passe.iter().filter(move |p| p.0 >= debut && p.0 <= fin).map(|p| &p.1[..])
    }
    /// Mesure à l'instant `t`, au pas le plus proche avant lui.
    pub fn mesure(&mut self, t: f64, nom: &str) -> Option<f64> {
        self.approche(t, f64::INFINITY);
        // Le noyau a un pas d'avance sur l'instant montré : une mesure lente n'y voit pas de différence.
        self.noyau.mesure(nom)
    }
    pub fn jalons(&self) -> usize { self.jalons.len() }
}

#[cfg(test)]
mod essais {
    use super::*;
    /// Une suite sans loi : le moindre écart de chemin se verrait.
    struct Suite(Vec<f64>);
    impl Noyau for Suite {
        fn duree(&self) -> f64 { 0.01 }
        fn avance(&mut self, rang: u64) { for x in &mut self.0 { *x = 3.9 * *x * (1.0 - *x) + 1e-6 * (rang % 7) as f64; } }
        fn etat(&self) -> Etat { Etat::Double(self.0.clone()) }
        fn remet(&mut self, e: &Etat) { if let Etat::Double(v) = e { self.0.clone_from(v); } }
        fn sortie(&self, s: &mut Vec<f32>) { s.clear(); s.extend(self.0.iter().map(|x| *x as f32)); }
        fn nombres(&self) -> usize { 1 }
        fn cout(&self) -> f64 { 1e6 }
        fn mesure(&self, _: &str) -> Option<f64> { None }
        fn mesures(&self) -> &'static [&'static str] { &[] }
    }
    fn vue(b: &mut Bobine, t: f64) -> (Vec<f32>, Vec<Vec<f32>>) { let mut s = Vec::new(); b.a(t, &mut s); let l = b.traces().map(<[f32]>::to_vec).collect(); (s, l) }
    #[test]
    fn un_instant_ne_depend_pas_du_chemin() {
        for trace in [0.0, 0.35] {
            let neuve = || { let mut b = Bobine::new(Box::new(Suite(vec![0.31, 0.62, 0.17]))); if trace > 0.0 { b.trace(trace, 10); } b };
            let mut b = neuve();
            let ordre: Vec<f64> = (0..400).map(|k| k as f64 * 0.0137).collect();
            let droit: Vec<_> = ordre.iter().map(|t| vue(&mut b, *t)).collect();
            let mut h = crate::Hasard(5);
            for _ in 0..600 { let k = (h.uniforme() * 400.0) as usize; assert_eq!(vue(&mut b, ordre[k]), droit[k], "instant {}", ordre[k]); }
            for k in [399, 0, 250, 3] { assert_eq!(vue(&mut neuve(), ordre[k]), droit[k]); }
            if trace > 0.0 { assert!(droit[399].1.len() >= 9 && droit[0].1.len() == 1); }
        }
    }
    #[test]
    fn un_long_calcul_se_fait_par_morceaux() {
        let mut b = Bobine::new(Box::new(Suite(vec![0.2; 4])));
        let mut n = 0;
        assert!(b.reste(20.0) > 1e9);
        while !b.approche(20.0, 1e8) { n += 1; assert!(n < 100); }
        assert!(n >= 19 && b.reste(20.0) == 0.0);
        let mut c = Bobine::new(Box::new(Suite(vec![0.2; 4])));
        assert_eq!(vue(&mut b, 20.0), vue(&mut c, 20.0));
    }
    #[test]
    fn la_memoire_reste_bornee() {
        let mut b = Bobine::new(Box::new(Suite(vec![0.4; 200_000])));
        vue(&mut b, 12.0);
        assert!(b.memoire <= MEMOIRE + 1_600_000 && b.jalons() > 4, "{} jalons, {} octets", b.jalons(), b.memoire);
        let fin = vue(&mut b, 12.0);
        vue(&mut b, 1.0);
        assert_eq!(vue(&mut b, 12.0), fin);
    }
}
