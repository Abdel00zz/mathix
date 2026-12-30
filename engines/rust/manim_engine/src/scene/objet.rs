//! Le monde d'une scène : des objets numérotés, partagés sans copie entre les instants (`Rc`).
//! Photographier un monde coûte un compteur par objet ; seul un objet modifié est recopié.
use super::geometrie::{self as geo, O, P3, moins, plus};
use crate::couleurs::Couleur;
use crate::langage::valeurs::{Classe, Valeur};
use std::collections::HashMap;
use std::rc::Rc;

pub type Id = usize;
/// Objets réservés : le cadre de la caméra, puis ses réglages dans l'espace.
pub const CADRE: Id = 0;
pub const PHI: Id = 1;
pub const THETA: Id = 2;
pub const GAMMA: Id = 3;
pub const ZOOM: Id = 4;
pub const FOCALE: Id = 5;

/// Seconde teinte d'un objet, atteinte dans la direction `sens` ; `part` : ce qui reste de l'opacité du fond à chaque bout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Degrade { pub trait2: Couleur, pub fond2: Couleur, pub sens: [f64; 2], pub part: [f64; 2] }
/// Liseré peint sous l'objet : une lettre reste lisible sur une courbe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lisere { pub teinte: Couleur, pub epaisseur: f64, pub opacite: f64 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Style { pub trait_: Couleur, pub epaisseur: f64, pub opacite: f64, pub fond: Couleur, pub opacite_fond: f64, pub degrade: Option<Degrade>, pub lisere: Option<Lisere>,
    /// Halo : largeur ajoutée au trait, en unités de la scène, et force de 0 à 1.
    pub lueur: [f64; 2] }

impl Style {
    /// Le même style, où les deux bouts du dégradé existent.
    pub fn nuance(&mut self) -> &mut Degrade { let (t, f) = (self.trait_, self.fond); self.degrade.get_or_insert(Degrade { trait2: t, fond2: f, sens: [-1.0, 1.0], part: [1.0; 2] }) }
    /// Applique la même transformation à toutes les teintes.
    pub fn recolore(&mut self, f: impl Fn(Couleur) -> Couleur) { self.trait_ = f(self.trait_); self.fond = f(self.fond); if let Some(d) = &mut self.degrade { d.trait2 = f(d.trait2); d.fond2 = f(d.fond2); } }
    /// Part visible de l'objet, trait ou fond.
    pub fn presence(&self) -> f64 { self.opacite_fond.max(if self.epaisseur > 0.0 { self.opacite } else { 0.0 }) }
}

/// Place d'un objet quand la caméra tourne dans l'espace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Fixe { #[default] Monde, Cadre, Orientation }

#[derive(Clone, Debug)]
pub struct Graduee { pub min: f64, pub max: f64, pub pas: f64,
    /// Base d'une échelle logarithmique ; 0 pour une échelle ordinaire. `min`, `max` et `pas` sont alors des exposants.
    pub base: f64 }
impl Graduee {
    /// Du rang sur l'axe à la valeur qu'on y lit, et l'inverse.
    pub fn valeur(&self, r: f64) -> f64 { if self.base > 0.0 { self.base.powf(r) } else { r } }
    pub fn rang(&self, x: f64) -> f64 { if self.base > 0.0 { x.ln() / self.base.ln() } else { x } }
}
#[derive(Clone, Debug)]
pub struct Reperes { pub x: Id, pub y: Id, pub z: Option<Id>, pub polaire: bool }
#[derive(Clone)]
pub struct Courbe { pub f: Valeur, pub min: f64, pub max: f64, pub axes: Option<Id>, pub param: bool }
#[derive(Clone, Debug)]
pub struct Nombre { pub decimales: usize, pub signe: bool, pub unite: Rc<str>, pub taille: f64, pub groupe: bool }

/// Ce que l'objet sait de lui-même, en plus de son dessin.
#[derive(Clone, Default)]
pub enum Donnees { #[default] Rien, Graduee(Rc<Graduee>), Reperes(Rc<Reperes>), Courbe(Rc<Courbe>), Nombre(Rc<Nombre>), Segment { tampon: f64 }, Tableau { lignes: usize, colonnes: usize }, Barres(Rc<Vec<f64>>, f64),
    /// Écran de loupe : il montre, agrandi, ce que couvre le cadre désigné.
    Loupe(Id) }

#[derive(Clone)]
pub struct Objet {
    pub classe: &'static str,
    pub donnees: Donnees,
    pub points: Rc<Vec<P3>>,
    pub style: Style,
    pub enfants: Vec<Id>,
    pub z: f64,
    pub valeur: f64,
    /// Fonctions rappelées à chaque instant, et si elles attendent `dt`.
    pub suiveurs: Vec<(Valeur, bool)>,
    pub fixe: Fixe,
    /// Facette d'une surface : ombrée et rangée selon sa profondeur.
    pub facette: bool,
    pub tex: Option<Rc<str>>,
    pub cible: Option<Id>,
    pub sauvegarde: Option<Id>,
    pub attributs: Vec<(Rc<str>, Valeur)>,
    /// Classe de l'auteur, s'il en a écrit une.
    pub famille: Option<Rc<Classe>>,
}

#[derive(Clone, Default)]
pub struct Monde {
    pub objets: Vec<Rc<Objet>>,
    pub racines: Vec<Id>,
    pub espace: bool,
    /// Rotation continue de la caméra : réglage, vitesse.
    pub orbite: Vec<(Id, f64)>,
    /// État de la scène de l'auteur : `self.x`, variables partagées, tirages au sort. Il remonte le temps avec les objets.
    pub attributs: Rc<HashMap<Rc<str>, Valeur>>,
    pub cases: Vec<Valeur>,
    pub graine: u64,
}

/// Arbre détaché du monde, pour comparer deux objets.
pub struct Arbre { pub id: Option<Id>, pub o: Rc<Objet>, pub enfants: Vec<Arbre> }

/// Complète les bornes d'un arc aux tangentes parallèles aux plans de coordonnées.
/// Les poignées de Bézier bornent le tracé sans nécessairement lui appartenir.
fn extrema_cubique(c: &[P3], bas: &mut P3, haut: &mut P3) {
    for k in 0..3 {
        let (p, q, r, s) = (c[0][k], c[1][k], c[2][k], c[3][k]);
        if q.min(r) >= bas[k] && q.max(r) <= haut[k] { continue; }
        // Dérivée divisée par trois : a t² + 2 b t + d.
        let d = q - p;
        let b = (r - q) - d;
        let a = (s - r) - (r - q) - b;
        let delta = b * b - a * d;
        if delta <= 0.0 { continue; }
        let z = -b - delta.sqrt().copysign(b);
        // La seconde racine couvre aussi la dérivée linéaire (a = 0).
        for t in [if a == 0.0 { 0.0 } else { z / a }, d / z] {
            if t > 0.0 && t < 1.0 {
                let v = geo::bezier(c, t)[k];
                bas[k] = bas[k].min(v);
                haut[k] = haut[k].max(v);
            }
        }
    }
}

/// Copie d'une valeur dont les objets sont remplacés par ceux de la copie.
fn redirige(v: &Valeur, vers: &dyn Fn(Id) -> Id) -> Valeur {
    match v {
        Valeur::Objet(x) => Valeur::Objet(vers(*x)),
        Valeur::Dict(d) => Valeur::Dict(Rc::new(std::cell::RefCell::new(d.borrow().iter().map(|(k, v)| (k.clone(), redirige(v, vers))).collect()))),
        Valeur::Liste(l) => crate::langage::valeurs::liste(l.borrow().iter().map(|v| redirige(v, vers)).collect()),
        Valeur::Tuple(l) => Valeur::Tuple(Rc::new(l.iter().map(|v| redirige(v, vers)).collect())),
        v => v.clone(),
    }
}

impl Monde {
    pub fn ajoute(&mut self, o: Objet) -> Id { self.objets.push(Rc::new(o)); self.objets.len() - 1 }
    pub fn o(&self, i: Id) -> &Objet { &self.objets[i] }
    pub fn m(&mut self, i: Id) -> &mut Objet { Rc::make_mut(&mut self.objets[i]) }

    /// L'objet puis sa descendance, dans l'ordre du dessin.
    pub fn famille(&self, i: Id) -> Vec<Id> {
        let (mut r, mut pile) = (Vec::new(), vec![i]);
        while let Some(i) = pile.pop() {
            r.push(i);
            pile.extend(self.o(i).enfants.iter().rev());
        }
        r
    }
    pub fn traces(&self, i: Id) -> Vec<Id> { let mut f = self.famille(i); f.retain(|i| !self.o(*i).points.is_empty()); f }

    /// Pour les courbes, un appui peut toucher l'intérieur d'une cubique après rotation.
    pub fn boite(&self, i: Id) -> Option<(P3, P3)> {
        let (mut a, mut b) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for i in self.famille(i) {
            let o = self.o(i);
            let l = &o.points;
            let courbe = matches!(o.classe, "Arc" | "ArcBetweenPoints" | "ArcPolygon" | "Circle" | "Ellipse" | "CubicBezier" | "CurvedArrow" | "TangentialArc");
            for c in l.chunks_exact(4) {
                for p in [c[0], c[3]] { for k in 0..3 { a[k] = a[k].min(p[k]); b[k] = b[k].max(p[k]); } }
                if courbe { extrema_cubique(c, &mut a, &mut b); }
            }
            if l.len() < 4 { for p in l.iter() { for k in 0..3 { a[k] = a[k].min(p[k]); b[k] = b[k].max(p[k]); } } }
        }
        a[0].is_finite().then_some((a, b))
    }
    /// Point du bord dans une direction : (0,0,0) est le centre, (1,1,0) le coin en haut à droite.
    pub fn critique(&self, i: Id, d: P3) -> P3 {
        let Some((a, b)) = self.boite(i) else { return O };
        [0, 1, 2].map(|k| if d[k] > 1e-9 { b[k] } else if d[k] < -1e-9 { a[k] } else { (a[k] + b[k]) / 2.0 })
    }
    pub fn centre(&self, i: Id) -> P3 { self.critique(i, O) }
    pub fn taille(&self, i: Id) -> P3 { self.boite(i).map_or(O, |(a, b)| moins(b, a)) }

    pub fn applique(&mut self, i: Id, f: impl Fn(P3) -> P3) {
        for i in self.famille(i) {
            if !self.o(i).points.is_empty() { let l = self.o(i).points.iter().map(|p| f(*p)).collect(); self.m(i).points = Rc::new(l); }
        }
    }
    pub fn deplace(&mut self, i: Id, d: P3) { if d != O { self.applique(i, |p| plus(p, d)); } }
    pub fn echelle(&mut self, i: Id, k: P3, c: P3) { self.applique(i, |p| [0, 1, 2].map(|j| c[j] + (p[j] - c[j]) * k[j])); }
    pub fn tourne(&mut self, i: Id, t: f64, axe: P3, c: P3) { self.applique(i, |p| plus(c, geo::tourne(moins(p, c), t, axe))); }
    pub fn va(&mut self, i: Id, p: P3) { let c = self.centre(i); self.deplace(i, moins(p, c)); }

    pub fn copie(&mut self, i: Id) -> Id {
        let mut paires = Vec::new();
        let r = self.copie_de(i, &mut paires);
        // Un objet désigne ses propres parties (axes, étiquettes) : la copie désigne les siennes.
        let vers = |x: Id| paires.iter().find(|p| p.0 == x).map_or(x, |p| p.1);
        for (_, n) in &paires {
            let o = self.m(*n);
            if let Donnees::Loupe(c) = o.donnees { o.donnees = Donnees::Loupe(vers(c)); }
            if let Donnees::Reperes(r) = &o.donnees { o.donnees = Donnees::Reperes(Rc::new(Reperes { x: vers(r.x), y: vers(r.y), z: r.z.map(vers), polaire: r.polaire })); }
            for (_, v) in &mut o.attributs { *v = redirige(v, &vers); }
        }
        r
    }
    fn copie_de(&mut self, i: Id, paires: &mut Vec<(Id, Id)>) -> Id {
        let mut o = (*self.objets[i]).clone();
        o.enfants = std::mem::take(&mut o.enfants).iter().map(|e| self.copie_de(*e, paires)).collect();
        let n = self.ajoute(o);
        paires.push((i, n));
        n
    }
    /// L'objet prend l'apparence d'un autre en gardant ses numéros : les références de l'auteur restent bonnes.
    pub fn devient(&mut self, i: Id, autre: Id) {
        if i == autre { return; }
        let b = self.objets[autre].clone();
        let (ancien, classe) = (self.o(i).enfants.clone(), self.o(i).classe);
        let mut enfants = Vec::with_capacity(b.enfants.len());
        for (k, e) in b.enfants.iter().enumerate() {
            match ancien.get(k) { Some(a) => { self.devient(*a, *e); enfants.push(*a); } None => { let c = self.copie(*e); enfants.push(c); } }
        }
        let o = self.m(i);
        o.points = b.points.clone();
        o.style = b.style;
        o.enfants = enfants;
        o.valeur = b.valeur;
        o.tex.clone_from(&b.tex);
        o.facette = b.facette;
        if classe == b.classe && !matches!(b.donnees, Donnees::Reperes(_)) { o.donnees = b.donnees.clone(); }
    }

    /// Oublie les objets de passage créés après `n0` que plus rien ne montre.
    pub fn nettoie(&mut self, n0: usize) {
        let mut vus = vec![false; self.objets.len()];
        let mut pile: Vec<Id> = self.racines.iter().copied().chain((0..n0).flat_map(|i| self.o(i).enfants.clone())).collect();
        while let Some(i) = pile.pop() { if !std::mem::replace(&mut vus[i], true) { pile.extend(self.o(i).enfants.iter()); } }
        let mut vers: Vec<Id> = (0..self.objets.len()).collect();
        let mut garde = self.objets[..n0].to_vec();
        for i in n0..self.objets.len() { if vus[i] { vers[i] = garde.len(); garde.push(self.objets[i].clone()); } }
        for o in &mut garde { if o.enfants.iter().any(|e| vers[*e] != *e) { for e in &mut Rc::make_mut(o).enfants { *e = vers[*e]; } } }
        for r in &mut self.racines { *r = vers[*r]; }
        self.objets = garde;
    }

    pub fn arbre(&self, i: Id) -> Arbre {
        Arbre { id: Some(i), o: self.objets[i].clone(), enfants: self.o(i).enfants.iter().map(|e| self.arbre(*e)).collect() }
    }

    /// Place l'objet au premier plan de la scène, une seule fois.
    pub fn entre_en_scene(&mut self, i: Id) {
        let f = self.famille(i);
        self.racines.retain(|r| !f.contains(r));
        self.racines.push(i);
    }
    /// Retire l'objet, même s'il fait partie d'un groupe présent : le reste du groupe demeure.
    pub fn sort_de_scene(&mut self, i: Id) {
        let f = self.famille(i);
        let mut r = Vec::new();
        fn garde(m: &Monde, x: Id, f: &[Id], r: &mut Vec<Id>) {
            if f.contains(&x) { return; }
            if m.famille(x).iter().any(|y| f.contains(y)) { for e in &m.o(x).enfants { garde(m, *e, f, r); } } else { r.push(x); }
        }
        for x in self.racines.clone() { garde(self, x, &f, &mut r); }
        self.racines = r;
    }
    pub fn present(&self, i: Id) -> bool { self.racines.iter().any(|r| *r == i || self.famille(*r).contains(&i)) }

    pub fn styles(&mut self, i: Id, f: impl Fn(&mut Style)) { for i in self.famille(i) { f(&mut self.m(i).style); } }
    pub fn attenue(&mut self, i: Id, k: f64) { let s = &mut self.m(i).style; s.opacite *= k; s.opacite_fond *= k; }

    /// Point du repère de l'auteur vers la scène : les axes sont relus, même déplacés ou tournés.
    pub fn n2p(&self, axe: Id, x: f64) -> P3 {
        let o = self.o(axe);
        let (Donnees::Graduee(g), Some(a), Some(b)) = (&o.donnees, o.points.first(), o.points.last()) else { return O };
        geo::entre(*a, *b, (g.rang(x) - g.min) / (g.max - g.min))
    }
    pub fn p2n(&self, axe: Id, p: P3) -> f64 {
        let o = self.o(axe);
        let (Donnees::Graduee(g), Some(a), Some(b)) = (&o.donnees, o.points.first(), o.points.last()) else { return 0.0 };
        let u = moins(*b, *a);
        g.valeur(g.min + (g.max - g.min) * geo::scalaire(moins(p, *a), u) / geo::scalaire(u, u).max(1e-18))
    }
    pub fn origine_axe(&self, axe: Id) -> f64 { if let Donnees::Graduee(g) = &self.o(axe).donnees { g.valeur(0f64.clamp(g.min.min(g.max), g.max.max(g.min))) } else { 0.0 } }
    pub fn c2p(&self, axes: Id, c: P3) -> P3 {
        match &self.o(axes).donnees {
            Donnees::Reperes(r) => {
                let origine = self.n2p(r.x, self.origine_axe(r.x));
                let mut p = self.n2p(r.x, c[0]);
                p = plus(p, moins(self.n2p(r.y, c[1]), self.n2p(r.y, self.origine_axe(r.y))));
                if let Some(z) = r.z { p = plus(p, moins(self.n2p(z, c[2]), self.n2p(z, self.origine_axe(z)))); }
                let _ = origine;
                p
            }
            Donnees::Graduee(_) => self.n2p(axes, c[0]),
            _ => c,
        }
    }
    pub fn p2c(&self, axes: Id, p: P3) -> P3 {
        match &self.o(axes).donnees { Donnees::Reperes(r) => [self.p2n(r.x, p), self.p2n(r.y, p), r.z.map_or(0.0, |z| self.p2n(z, p))], _ => [self.p2n(axes, p), 0.0, 0.0] }
    }
}
