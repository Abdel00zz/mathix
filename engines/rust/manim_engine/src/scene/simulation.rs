//! Une simulation dans la scène : son calcul, partagé par les copies de l'objet, et la façon de la montrer. L'heure de la
//! simulation est la valeur de l'objet : une animation la fait avancer comme n'importe quel nombre.
use super::geometrie::{self as geo, P3, fois, moins, plus, unitaire, vectoriel};
use super::objet::Maille;
use simulation::Bobine;
use simulation::palette::Palette;
use std::cell::RefCell;
use std::rc::Rc;

/// Opérations au-delà desquelles une simulation s'arrête où elle est : cinq minutes environ sur un ordinateur courant.
const TOTAL: f64 = 3e11;

pub struct Simulation {
    bobine: RefCell<Bobine>,
    pub aspect: Aspect,
    /// Étendue du calcul le long de ses trois axes, en unités de la scène au départ.
    pub taille: P3,
    /// Ce que le calcul vient de rendre.
    pub sortie: RefCell<Vec<f32>>,
}
pub enum Aspect {
    /// Des grains : quatre nombres chacun, la place et la vitesse.
    Grains(Grains),
    /// Une grille de cases, peinte ou dressée en relief.
    Champ(Champ),
    /// Un tissu : les sommets d'une surface lisse.
    Tissu(Rc<Maille>),
}
pub struct Grains { pub rayons: Vec<f64>, pub teintes: Vec<[u8; 3]>,
    /// Teintes selon la vitesse, et vitesse la plus grande.
    pub palette: Option<(Palette, f64)>,
    /// Grains éclairés comme des billes.
    pub billes: bool,
    /// Épaisseur des traînées ; zéro : aucune.
    pub trace: f64 }
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Lecture { Nombre,
    /// Deux nombres par case, la partie réelle et la partie imaginaire : le carré du module, ou la phase.
    Module, Phase, Reelle }
pub struct Champ { pub l: usize, pub h: usize, pub palette: Palette, pub bornes: [f64; 2], pub lecture: Lecture,
    /// Hauteur du relief pour la plus grande valeur ; zéro : une image plate.
    pub relief: f64, pub maille: Rc<Maille>,
    pub murs: Option<(Vec<bool>, [u8; 3])>,
    /// Les valeurs nulles laissent voir ce qui est dessous.
    pub voile: bool }

impl Simulation {
    pub fn new(bobine: Bobine, aspect: Aspect, taille: P3) -> Simulation { Simulation { bobine: RefCell::new(bobine), aspect, taille, sortie: RefCell::default() } }
    fn heure(&self, t: f64) -> f64 { let n = &self.bobine.borrow().noyau; t.clamp(0.0, (TOTAL / n.cout().max(1.0)).floor() * n.duree()) }
    /// Opérations nécessaires pour montrer l'instant `t`, depuis le début.
    pub fn cout(&self, t: f64) -> f64 { let n = &self.bobine.borrow().noyau; t.max(0.0) / n.duree() * n.cout() }
    /// Avance vers l'instant `t` ; vrai quand il peut être dessiné sans attendre.
    pub fn approche(&self, t: f64, cout: f64) -> bool { let t = self.heure(t); self.bobine.borrow_mut().approche(t, cout) }
    pub fn reste(&self, t: f64) -> f64 { let t = self.heure(t); self.bobine.borrow().reste(t) }
    /// Met dans `sortie` l'état de l'instant `t`.
    pub fn a(&self, t: f64) { let t = self.heure(t); self.bobine.borrow_mut().a(t, &mut self.sortie.borrow_mut()); }
    /// Rappelle les places passées de chaque grain, de la plus ancienne à la plus récente.
    pub fn traces(&self, mut f: impl FnMut(&[f32])) { for v in self.bobine.borrow().traces() { f(v); } }
    pub fn mesure(&self, t: f64, nom: &str) -> Option<f64> { let t = self.heure(t); self.bobine.borrow_mut().mesure(t, nom) }
    pub fn mesures(&self) -> &'static [&'static str] { self.bobine.borrow().noyau.mesures() }

    /// Les coins de la boîte qui porte la simulation : quatre pour une grille, huit sinon. Le bit `k` du rang dit de quel côté
    /// de l'axe `k` se trouve le coin.
    pub fn coins(taille: P3, plat: bool) -> Vec<P3> { (0..if plat { 4 } else { 8 }).map(|c| [0, 1, 2].map(|k| if plat && k == 2 { 0.0 } else if c >> k & 1 == 1 { taille[k] / 2.0 } else { -taille[k] / 2.0 })).collect() }
    /// Repère porté par ces coins : un point du calcul y trouve sa place, même si l'objet a été tourné ou agrandi.
    pub fn repere(&self, p: &[P3]) -> Repere {
        let axe = |k: usize| if self.taille[k] > 0.0 { p.get(1 << k).map(|q| fois(moins(*q, p[0]), 1.0 / self.taille[k])) } else { None };
        let (x, y) = (axe(0).unwrap_or([1.0, 0.0, 0.0]), axe(1).unwrap_or([0.0, 1.0, 0.0]));
        let echelle = (geo::norme(x) * geo::norme(y)).sqrt();
        let z = axe(2).unwrap_or_else(|| fois(unitaire(vectoriel(x, y)), echelle));
        let n = p.len().max(1) as f64;
        Repere { centre: fois(p.iter().fold([0.0; 3], |s, q| plus(s, *q)), 1.0 / n), axes: [x, y, z], echelle }
    }
}
pub struct Repere { pub centre: P3, pub axes: [P3; 3], pub echelle: f64 }
impl Repere {
    pub fn place(&self, p: P3) -> P3 { (0..3).fold(self.centre, |s, k| plus(s, fois(self.axes[k], p[k]))) }
    /// Du point de la scène vers le calcul ; les axes restent perpendiculaires sous toute rotation et tout agrandissement.
    pub fn retour(&self, p: P3) -> P3 { let d = moins(p, self.centre); self.axes.map(|a| geo::scalaire(d, a) / geo::scalaire(a, a).max(1e-18)) }
}

impl Champ {
    /// Nombre d'une case, tel que la palette le lit.
    pub fn valeur(&self, s: &[f32], c: usize) -> f64 {
        match self.lecture {
            Lecture::Nombre => f64::from(s[c]),
            Lecture::Reelle => f64::from(s[2 * c]),
            Lecture::Module | Lecture::Phase => f64::from(s[2 * c]).powi(2) + f64::from(s[2 * c + 1]).powi(2),
        }
    }
    fn part(&self, v: f64) -> f32 { ((v - self.bornes[0]) / (self.bornes[1] - self.bornes[0])) as f32 }
    /// Teinte et opacité d'une case.
    pub fn teinte(&self, s: &[f32], c: usize) -> [u8; 4] {
        if let Some((m, t)) = &self.murs && m[c] { return [t[0], t[1], t[2], 255]; }
        let v = self.valeur(s, c);
        let (teinte, force) = if self.lecture == Lecture::Phase {
            let a = s[2 * c + 1].atan2(s[2 * c]) / std::f32::consts::TAU;
            (self.palette.teinte(a - a.floor()), self.part(v).clamp(0.0, 1.0).sqrt())
        } else {
            let p = self.part(v);
            // Entre deux bornes opposées, zéro est au milieu.
            (self.palette.teinte(p), if self.bornes[0] < 0.0 { (2.0 * p - 1.0).abs() } else { p }.clamp(0.0, 1.0))
        };
        [teinte[0], teinte[1], teinte[2], if self.voile || self.lecture == Lecture::Phase { (255.0 * (2.0 * force).min(1.0)).round() as u8 } else { 255 }]
    }
    /// Valeur en un point de la grille, entre les centres des quatre cases voisines ; `x` et `y` vont de 0 à 1.
    pub fn entre(&self, s: &[f32], x: f64, y: f64) -> f64 { self.melange(x, y, |c| [self.valeur(s, c), 0.0, 0.0, 0.0])[0] }
    pub fn melange(&self, x: f64, y: f64, f: impl Fn(usize) -> [f64; 4]) -> [f64; 4] {
        let lieu = |t: f64, n: usize| { let u = (t * n as f64 - 0.5).clamp(0.0, (n - 1) as f64); let i = (u as usize).min(n.saturating_sub(2)); (i, u - i as f64) };
        let ((i, a), (j, b)) = (lieu(x, self.l), lieu(y, self.h));
        let mut r = [0.0; 4];
        for (di, dj, p) in [(0, 0, (1.0 - a) * (1.0 - b)), (1, 0, a * (1.0 - b)), (0, 1, (1.0 - a) * b), (1, 1, a * b)] {
            if p == 0.0 { continue; }
            let v = f((j + dj) * self.l + i + di);
            for k in 0..4 { r[k] += p * v[k]; }
        }
        r
    }
}
