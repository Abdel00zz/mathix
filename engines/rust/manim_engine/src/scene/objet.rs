//! Le monde d'une scène : des objets numérotés, partagés sans copie entre les instants (`Rc`).
//! Photographier un monde coûte un compteur par objet ; seul un objet modifié est recopié.
use super::geometrie::{self as geo, O, P3, moins, plus};
use crate::couleurs::Couleur;
use crate::langage::valeurs::{Classe, Valeur, tuple};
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
/// La lampe : tant que l'auteur n'y touche pas (valeur nulle), elle suit le regard, en haut à gauche.
pub const LAMPE: Id = 6;

/// Seconde teinte d'un objet, atteinte dans la direction `sens` ; `part`, `part_trait` : ce qui reste de l'opacité du
/// fond et du trait à chaque bout.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Degrade { pub trait2: Couleur, pub fond2: Couleur, pub sens: [f64; 2], pub part: [f64; 2], pub part_trait: [f64; 2], pub milieu: Nuances }
/// Teintes d'un dégradé entre ses deux bouts, à intervalles égaux : celle du trait et celle du fond, sur huit bits.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Nuances { nb: u8, teintes: [[u32; 2]; NUANCES] }
/// Nombre de teintes permises entre les deux bouts.
pub const NUANCES: usize = 6;
fn serre(c: Couleur) -> u32 { c.iter().fold(0, |n, x| n << 8 | (x.clamp(0.0, 1.0) * 255.0).round() as u32) }
fn desserre(n: u32) -> Couleur { [16, 8, 0].map(|k| (n >> k & 255) as f32 / 255.0) }
impl Nuances {
    /// Paires (trait, fond), dans l'ordre.
    pub fn paires(&self) -> impl Iterator<Item = [Couleur; 2]> + '_ { self.teintes[..self.nb as usize].iter().map(|c| c.map(desserre)) }
    pub fn nb(&self) -> usize { self.nb as usize }
    /// Les mêmes teintes, passées par `f`.
    pub fn refait(mut self, f: impl Fn(Couleur) -> Couleur) -> Self { for c in &mut self.teintes[..self.nb as usize] { *c = c.map(|x| serre(f(desserre(x)))); } self }
    /// Donne `n` teintes à cette suite ; `f` reçoit la part du chemin.
    pub fn de(n: usize, mut f: impl FnMut(f64) -> [Couleur; 2]) -> Self {
        let mut r = Self { nb: n.min(NUANCES) as u8, ..Self::default() };
        for k in 0..r.nb as usize { r.teintes[k] = f((k + 1) as f64 / (f64::from(r.nb) + 1.0)).map(serre); }
        r
    }
}
/// Liseré peint sous l'objet : une lettre reste lisible sur une courbe.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lisere { pub teinte: Couleur, pub epaisseur: f64, pub opacite: f64 }

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Style { pub trait_: Couleur, pub epaisseur: f64, pub opacite: f64, pub fond: Couleur, pub opacite_fond: f64, pub degrade: Option<Degrade>, pub lisere: Option<Lisere>,
    /// Halo : largeur ajoutée au trait, en unités de la scène, et force de 0 à 1.
    pub lueur: [f64; 2],
    pub bouts: Bout, pub coins: Coin }
/// Bouts d'un trait. `Auto` : plats, comme dans Manim.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Bout { #[default] Auto, Plat, Rond, Carre }
/// Angles d'un trait. `Auto` : vifs, sauf pour une lettre ou la trace d'un point.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Coin { #[default] Auto, Pointu, Rond, Coupe }

impl Style {
    /// Le même style, où les deux bouts du dégradé existent.
    pub fn nuance(&mut self) -> &mut Degrade { let (t, f) = (self.trait_, self.fond); self.degrade.get_or_insert(Degrade { trait2: t, fond2: f, sens: [-1.0, 1.0], part: [1.0; 2], part_trait: [1.0; 2], milieu: Nuances::default() }) }
    /// Un dégradé tourne avec son objet.
    pub fn tourne(&mut self, t: f64, axe: P3) { if let Some(d) = &mut self.degrade { let p = geo::tourne([d.sens[0], d.sens[1], 0.0], t, axe); d.sens = [p[0], p[1]]; } }
    /// Teintes du trait et du fond à la part `t` du dégradé.
    pub fn teintes_a(&self, t: f64) -> [Couleur; 2] {
        let Some(d) = &self.degrade else { return [self.trait_, self.fond] };
        let l: Vec<[Couleur; 2]> = std::iter::once([self.trait_, self.fond]).chain(d.milieu.paires()).chain(std::iter::once([d.trait2, d.fond2])).collect();
        let x = t.clamp(0.0, 1.0) * (l.len() - 1) as f64;
        let i = (x as usize).min(l.len() - 2);
        [0, 1].map(|k| crate::couleurs::melange(l[i][k], l[i + 1][k], (x - i as f64) as f32))
    }
    /// Répartit `l` d'un bout à l'autre du trait, du fond, ou des deux ; l'autre garde ses teintes.
    pub fn nuancie(&mut self, l: &[Couleur], bord: bool, fond: bool) {
        let avant = *self;
        let lit = |t: f64| { let x = t * (l.len() - 1) as f64; let i = (x as usize).min(l.len().saturating_sub(2)); let c = if l.len() > 1 { crate::couleurs::melange(l[i], l[i + 1], (x - i as f64) as f32) } else { l[0] }; let [p, q] = avant.teintes_a(t); [if bord { c } else { p }, if fond { c } else { q }] };
        let n = (l.len().max(2) - 2).max(if bord && fond { 0 } else { avant.degrade.map_or(0, |d| d.milieu.nb()) });
        let [a, b] = [lit(0.0), lit(1.0)];
        let d = self.nuance();
        (d.trait2, d.fond2, d.milieu) = (b[0], b[1], Nuances::de(n, lit));
        (self.trait_, self.fond) = (a[0], a[1]);
    }
    /// Applique la même transformation à toutes les teintes.
    pub fn recolore(&mut self, f: impl Fn(Couleur) -> Couleur) { self.trait_ = f(self.trait_); self.fond = f(self.fond); if let Some(d) = &mut self.degrade { d.trait2 = f(d.trait2); d.fond2 = f(d.fond2); d.milieu = d.milieu.refait(&f); } }
    /// Part visible de l'objet, trait ou fond.
    pub fn presence(&self) -> f64 { self.opacite_fond.max(if self.epaisseur > 0.0 { self.opacite } else { 0.0 }) }
}

/// Place d'un objet quand la caméra tourne dans l'espace.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Fixe { #[default] Monde, Cadre, Orientation }

#[derive(Clone, Debug)]
pub struct Graduee { pub min: f64, pub max: f64, pub pas: f64,
    /// Base d'une échelle logarithmique ; 0 pour une échelle ordinaire. `min`, `max` et `pas` sont alors des exposants.
    pub base: f64,
    /// L'axe se pose sur les points de l'écran, avec son quadrillage.
    pub net: bool }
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

/// Grille d'une surface lisse : nombre de carrés, une ligne tous les `pas` carrés (0 : aucune), épaisseur du contour,
/// couleur de l'autre côté.
#[derive(Clone, Default, PartialEq)]
pub struct Maille { pub u: usize, pub v: usize, pub pas: [usize; 2], pub contour: f64, pub verso: Option<Couleur>,
    /// Faces d'un solide quelconque, à la place de la grille. `pas` dit alors si ses arêtes se tracent.
    pub reseau: Option<Rc<Reseau>>,
    /// Une teinte par sommet, ou une par face d'un solide.
    pub teintes: Option<Rc<Vec<Couleur>>> }
/// Faces d'un solide : trois sommets chacune, la face voisine de chaque côté, les côtés qui sont des arêtes (bits 0 à 2)
/// et le rang de la face d'origine. `vives` : chaque face est plane, sans arrondi vers sa voisine.
pub struct Reseau { pub faces: Vec<[u32; 3]>, pub voisines: std::cell::OnceCell<Vec<[u32; 3]>>, pub aretes: Vec<u8>, pub origines: Vec<u32>, pub vives: bool, pub sommets: usize }
impl PartialEq for Reseau { fn eq(&self, r: &Reseau) -> bool { std::ptr::eq(self, r) || (self.vives == r.vives && self.faces == r.faces && self.aretes == r.aretes && self.origines == r.origines) } }
impl Maille {
    /// Les mêmes sommets sur une grille de `u` par `v` carrés.
    pub fn affine(&self, p: &[P3], u: usize, v: usize) -> Vec<P3> {
        if p.len() != (self.u + 1) * (self.v + 1) { return p.to_vec(); }
        let ici = |k: usize, n: usize, de: usize| { let x = k as f64 * de as f64 / n as f64; let i = (x as usize).min(de - 1); (i, x - i as f64) };
        let mut r = Vec::with_capacity((u + 1) * (v + 1));
        for i in 0..=u { for j in 0..=v {
            let ((a, s), (b, t)) = (ici(i, u, self.u), ici(j, v, self.v));
            let q = |a: usize, b: usize| p[a * (self.v + 1) + b];
            r.push(geo::entre(geo::entre(q(a, b), q(a, b + 1), t), geo::entre(q(a + 1, b), q(a + 1, b + 1), t), s));
        } }
        r
    }
    pub fn plus_fine(&self, u: usize, v: usize) -> Maille {
        let teintes = self.teintes.as_ref().map(|t| Rc::new(self.affine(&t.iter().map(|c| c.map(f64::from)).collect::<Vec<_>>(), u, v).into_iter().map(|c| c.map(|x| x as f32)).collect()));
        Maille { u, v, pas: [self.pas[0] * u / self.u, self.pas[1] * v / self.v], teintes, ..self.clone() }
    }
    /// Teintes à mi-chemin de deux surfaces de même grille ; `a` et `b` sont leurs couleurs unies.
    pub fn entre_teintes(&self, autre: &Maille, [a, b]: [Couleur; 2], n: usize, t: f64) -> Option<Rc<Vec<Couleur>>> {
        if self.teintes.is_none() && autre.teintes.is_none() || self.teintes == autre.teintes { return self.teintes.clone(); }
        let n = self.teintes.as_ref().or(autre.teintes.as_ref()).map_or(n, |l| l.len());
        let ici = |m: &Maille, c: Couleur, k: usize| m.teintes.as_ref().and_then(|l| l.get(k)).copied().unwrap_or(c);
        Some(Rc::new((0..n).map(|k| crate::couleurs::melange(ici(self, a, k), ici(autre, b, k), t as f32)).collect()))
    }
}

/// Nuage de points : `points` en sont les centres, et `valeur` le rayon. Une teinte par point, ou aucune.
#[derive(PartialEq)]
pub struct Nuage { pub teintes: Vec<[f32; 4]>, pub billes: bool }
/// Image : ses pixels, RVBA sur huit bits et de haut en bas, teintes déjà multipliées par l'opacité. `cle` dit s'ils ont changé.
pub struct Image { pub l: usize, pub h: usize, pub pixels: Vec<u8>, pub cle: u64 }
impl Image {
    pub fn new(l: usize, h: usize, pixels: Vec<u8>) -> Image { let cle = empreinte(&pixels); Image { l, h, pixels, cle } }
}
/// Réduit des pixels à un nombre : deux images égales se reconnaissent sans tout relire.
pub fn empreinte(p: &[u8]) -> u64 { p.chunks(8).fold(0xcbf2_9ce4_8422_2325_u64, |h, b| { let mut x = [0; 8]; x[..b.len()].copy_from_slice(b); (h ^ u64::from_le_bytes(x)).wrapping_mul(0x100_0000_01b3).rotate_left(23) }) }

/// Ce que l'objet sait de lui-même, en plus de son dessin.
#[derive(Clone, Default)]
pub enum Donnees { #[default] Rien, Graduee(Rc<Graduee>), Reperes(Rc<Reperes>), Courbe(Rc<Courbe>), Nombre(Rc<Nombre>), Segment { tampon: f64 }, Tableau { lignes: usize, colonnes: usize }, Barres(Rc<Vec<f64>>, f64),
    /// Écran de loupe : il montre, agrandi, ce que couvre le cadre désigné.
    Loupe(Id),
    /// Surface lisse : ses points sont les sommets d'une grille, et non des courbes.
    Maille(Rc<Maille>),
    /// Nuage de points, ou image dont les points sont les quatre coins.
    Nuage(Rc<Nuage>), Image(Rc<Image>),
    /// Simulation : ses points sont les coins de la boîte qui la porte, et sa valeur est son heure.
    Simulation(Rc<super::simulation::Simulation>),
    /// Lignes droites d'un quadrillage : posées exactement sur les points de l'écran, elles ont toutes la même finesse.
    Net }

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
    /// Un nom posé sur la figure : il garde sa taille à l'écran quand la page agrandit l'image (Liste::agrandi).
    pub etiquette: bool,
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
    /// État de la scène de l'auteur : `self.x`, tirages au sort. Il remonte le temps avec les objets.
    pub attributs: Rc<HashMap<Rc<str>, Valeur>>,
    /// Les sources de hasard : revenir en arrière dans l'animation les ramène aussi.
    pub sources: Rc<Vec<crate::langage::hasard::Source>>,
    /// Places d'objets de passage que plus rien ne désigne : les suivants les reprennent.
    pub libres: Vec<Id>,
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
        Valeur::Dict(d) => crate::langage::valeurs::dico(d.borrow().iter().map(|(k, v)| (redirige(k, vers), redirige(v, vers))).collect()),
        Valeur::Liste(l) => crate::langage::valeurs::liste(l.borrow().iter().map(|v| redirige(v, vers)).collect()),
        Valeur::Tuple(l) => tuple(l.iter().map(|v| redirige(v, vers)).collect()),
        v => v.clone(),
    }
}

impl Monde {
    pub fn ajoute(&mut self, o: Objet) -> Id { if let Some(i) = self.libres.pop() { self.objets[i] = Rc::new(o); return i; } self.objets.push(Rc::new(o)); self.objets.len() - 1 }
    /// Nombre d'objets qui servent.
    pub fn vivants(&self) -> usize { self.objets.len() - self.libres.len() }
    pub fn o(&self, i: Id) -> &Objet { &self.objets[i] }
    pub fn m(&mut self, i: Id) -> &mut Objet { Rc::make_mut(&mut self.objets[i]) }

    /// L'objet puis sa descendance, dans l'ordre du dessin.
    pub fn famille(&self, i: Id) -> Vec<Id> {
        let (mut r, mut pile) = (Vec::new(), vec![i]);
        while let Some(i) = pile.pop() {
            r.push(i);
            pile.extend(self.o(i).enfants.iter().rev());
        }
        crate::langage::profond::travaille(r.len() * 4);
        r
    }
    pub fn traces(&self, i: Id) -> Vec<Id> { let mut f = self.famille(i); f.retain(|i| !self.o(*i).points.is_empty()); f }

    /// Pour les courbes, un appui peut toucher l'intérieur d'une cubique après rotation.
    pub fn boite(&self, i: Id) -> Option<(P3, P3)> {
        let (mut a, mut b) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for i in self.famille(i) {
            let o = self.o(i);
            let l = &o.points;
            if matches!(o.donnees, Donnees::Maille(_) | Donnees::Simulation(_) | Donnees::Nuage(_) | Donnees::Image(_)) { for p in l.iter() { for k in 0..3 { a[k] = a[k].min(p[k]); b[k] = b[k].max(p[k]); } } continue; }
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
    pub fn tourne(&mut self, i: Id, t: f64, axe: P3, c: P3) { self.applique(i, |p| plus(c, geo::tourne(moins(p, c), t, axe))); self.styles(i, |s| s.tourne(t, axe)); }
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
            match ancien.get(k) { Some(a) => { self.devient(*a, *e); enfants.push(*a); } None => {
                // Le chiffre qui s'ajoute à un nombre fixé à l'écran y reste fixé, lui aussi.
                let (c, f) = (self.copie(*e), self.o(i).fixe);
                if f != Fixe::Monde { for j in self.famille(c) { self.m(j).fixe = f; } }
                enfants.push(c);
            } }
        }
        let o = self.m(i);
        o.points = b.points.clone();
        o.style = b.style;
        o.enfants = enfants;
        o.valeur = b.valeur;
        o.tex.clone_from(&b.tex);
        o.facette = b.facette;
        let maille = |d: &Donnees| matches!(d, Donnees::Maille(_));
        if maille(&b.donnees) || (classe == b.classe && !matches!(b.donnees, Donnees::Reperes(_))) { o.donnees = b.donnees.clone(); } else if maille(&o.donnees) { o.donnees = Donnees::Rien; }
    }

    /// Libère les objets créés après `n0` qui ne sont pas dans `vus`.
    pub fn libere(&mut self, n0: usize, libres: &[Id], vus: &[bool]) {
        let Some(vide) = self.objets.first().map(|o| { let mut o = (**o).clone(); (o.points, o.enfants, o.suiveurs, o.attributs) = (Rc::default(), Vec::new(), Vec::new(), Vec::new()); Rc::new(o) }) else { return };
        // Les dernières places se retirent : la scène se copie plus vite.
        while self.objets.len() > n0 && !vus[self.objets.len() - 1] { self.objets.pop(); }
        self.libres = libres.iter().copied().chain((n0..self.objets.len()).rev()).filter(|i| !vus[*i]).collect();
        for i in &self.libres { self.objets[*i] = vide.clone(); }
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
