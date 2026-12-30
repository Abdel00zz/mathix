//! Liste de dessin. Chaque tracé : `TETE` nombres (épaisseur, trait RVBA, fond RVBA, bouts ronds, taille de la
//! suite), puis des commandes : 1 x y (aller), 2 x y (ligne), 3 six nombres (courbe), 4 (fermer). Avant elles, s'il y a lieu :
//! Une épaisseur de -1 ouvre une découpe : la suite en est le contour ; -2 la ferme. Elles encadrent l'écran d'une loupe.
//! 5 x0 y0 x1 y1, trait RVB, fond RVB, deux parts (dégradé vers ces teintes) et 6 largeur force (halo).
use crate::couleurs::{Couleur, melange};
use crate::scene::geometrie::{self as geo, O, P3, distance, entre, moins, plus};
use crate::scene::objet::{CADRE, Degrade, Donnees, FOCALE, Fixe, GAMMA, Id, Monde, PHI, Style, THETA, ZOOM};

pub const TETE: usize = 11;

#[derive(Default)]
pub struct Liste { pub l: f64, pub h: f64, pub fond: Couleur, pub traces: usize, pub flux: Vec<f32>,
    /// Début de `flux` identique à l'image précédente, à un tracé près : l'écran n'a pas à le redessiner.
    pub fige: usize,
    precedent: Vec<f32>,
    /// Partie visible, en pixels : l'image entière, ou l'écran d'une loupe.
    bornes: [f32; 4],
}

/// Caméra : de l'espace vers le cadre, puis vers les pixels.
#[derive(Clone)]
struct Vue { m: [P3; 3], focale: f64, zoom: f64, centre: P3, cadre: [f64; 2], px: f64, plat: bool,
    /// Déplacement de l'image dans le cadre ; pour une loupe, la place de son écran.
    decale: [f64; 2], loupe: bool }
impl Vue {
    fn new(monde: &Monde, cadre: [f64; 2], l: f64) -> Vue {
        let v = |i: Id| monde.o(i).valeur;
        let (phi, theta, gamma) = (v(PHI), v(THETA), v(GAMMA));
        let plat = !monde.espace || (phi == 0.0 && gamma == 0.0 && (theta + std::f64::consts::FRAC_PI_2).abs() < 1e-12 && !monde.racines.iter().any(|r| monde.famille(*r).iter().any(|i| monde.o(*i).facette)));
        let tourne = |p: P3| { let z = [0.0, 0.0, 1.0]; geo::tourne(geo::tourne(geo::tourne(p, -theta - std::f64::consts::FRAC_PI_2, z), -phi, [1.0, 0.0, 0.0]), gamma, z) };
        let (x, y, z) = (tourne([1.0, 0.0, 0.0]), tourne([0.0, 1.0, 0.0]), tourne([0.0, 0.0, 1.0]));
        // Un cadre agrandi montre plus de scène.
        let large = monde.taille(CADRE)[0].max(1e-6);
        Vue { m: [[x[0], y[0], z[0]], [x[1], y[1], z[1]], [x[2], y[2], z[2]]], focale: v(FOCALE).max(0.1), zoom: v(ZOOM) * cadre[0] / large, centre: monde.centre(CADRE), cadre, px: l / cadre[0], plat, decale: [0.0; 2], loupe: false }
    }
    fn tourne(&self, p: P3) -> P3 { let p = moins(p, self.centre); self.m.map(|l| geo::scalaire(l, p)) }
    fn projette(&self, q: P3) -> [f64; 2] { let d = self.focale - q[2]; let k = self.zoom * if d > 0.05 * self.focale { self.focale / d } else { 20.0 }; [q[0] * k, q[1] * k] }
    fn pixel(&self, p: [f64; 2]) -> [f32; 2] { [((p[0] + self.decale[0] + self.cadre[0] / 2.0) * self.px) as f32, ((self.cadre[1] / 2.0 - p[1] - self.decale[1]) * self.px) as f32] }
    fn point(&self, p: P3, fixe: Fixe, c: ([f64; 2], P3)) -> [f32; 2] {
        self.pixel(match fixe {
            Fixe::Cadre => [p[0], p[1]],
            Fixe::Orientation if !self.plat => { let k = self.zoom; [c.0[0] + k * (p[0] - c.1[0]), c.0[1] + k * (p[1] - c.1[1])] }
            _ if self.plat => [(p[0] - self.centre[0]) * self.zoom, (p[1] - self.centre[1]) * self.zoom],
            _ => self.projette(self.tourne(p)),
        })
    }
}

/// Place d'un point sur l'image, en fractions du cadre, et l'inverse pour une scène vue de face.
pub fn vers_image(monde: &Monde, cadre: [f64; 2], p: P3) -> [f64; 2] { let q = Vue::new(monde, cadre, 1.0).point(p, Fixe::Monde, ([0.0; 2], O)); [f64::from(q[0]), f64::from(q[1]) * cadre[0] / cadre[1]] }
pub fn vers_scene(monde: &Monde, cadre: [f64; 2], [x, y]: [f64; 2]) -> P3 { let v = Vue::new(monde, cadre, 1.0); [v.centre[0] + (x - 0.5) * cadre[0] / v.zoom, v.centre[1] + (0.5 - y) * cadre[1] / v.zoom, 0.0] }

fn droite(c: &[P3]) -> bool {
    let (a, b) = (entre(c[0], c[3], 1.0 / 3.0), entre(c[0], c[3], 2.0 / 3.0));
    let e = 1e-7;
    (0..3).all(|k| (a[k] - c[1][k]).abs() < e && (b[k] - c[2][k]).abs() < e)
}

#[derive(Clone, Copy)]
struct Piece<'a> { z: f64, profondeur: f64, points: &'a [P3], coupe: Option<[P3; 4]>, style: Style, fixe: Fixe, centre: ([f64; 2], P3), rond: bool, loupe: Option<(Id, Id)> }
/// Longueur d'un dégradé dans la suite, commande comprise.
const PENTE: usize = 13;

impl Liste {
    pub fn dessine(&mut self, monde: &Monde, cadre: [f64; 2], fond: Couleur, l: f64) {
        let pareil = self.l == l && self.fond == fond;
        self.l = l;
        self.h = l * cadre[1] / cadre[0];
        self.fond = fond;
        self.traces = 0;
        std::mem::swap(&mut self.flux, &mut self.precedent);
        self.flux.clear();
        self.bornes = [0.0, 0.0, l as f32, self.h as f32];
        self.couche(monde, &Vue::new(monde, cadre, l), &[]);
        self.fige = 0;
        while pareil && self.fige < self.flux.len() && self.flux[self.fige] >= 0.0 {
            let fin = self.fige + TETE + self.flux[self.fige + TETE - 1] as usize;
            if self.precedent.get(self.fige..fin) != Some(&self.flux[self.fige..fin]) { break; }
            self.fige = fin;
        }
    }

    /// Dessine la scène vue par `vue`, sans les objets de `sauf`.
    fn couche(&mut self, monde: &Monde, vue: &Vue, sauf: &[Id]) {
        let mut ids: Vec<Id> = monde.racines.iter().flat_map(|r| monde.famille(*r)).filter(|i| { let o = monde.o(*i); !sauf.contains(i) && !o.points.is_empty() && (o.style.opacite_fond > 0.002 || o.style.opacite * o.style.epaisseur > 0.004) }).collect();
        nombres_devant(monde, &mut ids);
        // Dans l'espace, une pointe plate se verrait de profil : elle pivote autour de sa flèche pour faire face.
        let mut tournees: std::collections::HashMap<Id, Vec<P3>> = std::collections::HashMap::new();
        if !vue.plat { for i in &ids { let o = monde.o(*i); if o.fixe == Fixe::Monde && matches!(o.classe, "ArrowTip" | "AxisTip") && let Some(l) = de_face(vue, &o.points) { tournees.insert(*i, l); } } }
        let volumes = !vue.plat && ids.iter().any(|i| monde.o(*i).facette);
        let mut pieces: Vec<Piece> = Vec::with_capacity(ids.len());
        // Une étiquette tournée vers le lecteur garde ses lettres en place : le groupe entier a un seul centre.
        let mut centres: std::collections::HashMap<Id, P3> = std::collections::HashMap::new();
        if !vue.plat { for r in &monde.racines { marque(monde, *r, None, &mut centres); } }
        // Les lisérés d'un texte passent tous sous ses lettres : celles-ci attendent la fin du groupe.
        let mut attente: Vec<Piece> = Vec::new();
        for i in ids {
            let o = monde.o(i);
            if o.style.lisere.is_none() { pieces.append(&mut attente); }
            let mut style = o.style;
            if vue.loupe && (o.fixe == Fixe::Cadre || matches!(o.donnees, Donnees::Loupe(_))) { continue; }
            let loupe = if let Donnees::Loupe(c) = o.donnees { Some((c, i)) } else { None };
            let pose = |p: P3| if vue.plat { 0.0 } else { vue.tourne(p)[2] };
            let c3 = if vue.plat || (o.fixe != Fixe::Orientation && !o.facette && !volumes) { O } else { centres.get(&i).copied().unwrap_or_else(|| milieu(&o.points)) };
            let centre = if o.fixe == Fixe::Orientation && !vue.plat { (vue.projette(vue.tourne(c3)), c3) } else { ([0.0; 2], O) };
            let devant = match o.fixe { Fixe::Cadre => 1e6, Fixe::Orientation if o.tex.is_some() => 1e5, _ => 0.0 };
            let mut profondeur = devant;
            if volumes && devant == 0.0 { profondeur = pose(milieu(&o.points)); }
            if o.facette && !vue.plat { style = ombre(vue, &o.points, style); }
            let fin = style.opacite_fond <= 0.002 && style.opacite >= 0.99;
            if volumes && fin && o.fixe == Fixe::Monde {
                // Un trait est coupé en petits morceaux : chacun passe devant ou derrière les surfaces. Leurs halos se superposeraient.
                style.lueur = [0.0; 2];
                for c in o.points.chunks_exact(4) {
                    let n = (distance(c[0], c[3]) / 0.2).ceil().clamp(1.0, 60.0) as usize;
                    for k in 0..n { let m = geo::morceau(c, k as f64 / n as f64, (k + 1) as f64 / n as f64); pieces.push(Piece { z: o.z, profondeur: pose(entre(m[0], m[3], 0.5)) + 0.02, points: &[], coupe: Some(m), style, fixe: o.fixe, centre, rond: true, loupe: None }); }
                }
                continue;
            }
            let piece = Piece { z: o.z, profondeur, points: tournees.get(&i).map_or(&o.points[..], |l| &l[..]), coupe: None, style, fixe: o.fixe, centre, rond: false, loupe };
            if let Some(l) = style.lisere {
                pieces.push(Piece { style: Style { trait_: l.teinte, epaisseur: l.epaisseur + style.epaisseur, opacite: l.opacite * style.presence(), ..Style::default() }, ..piece });
                attente.push(piece);
            } else { pieces.push(piece); }
        }
        pieces.append(&mut attente);
        pieces.sort_by(|a, b| a.z.total_cmp(&b.z).then(if volumes { a.profondeur.total_cmp(&b.profondeur) } else { (a.profondeur >= 1e5).cmp(&(b.profondeur >= 1e5)) }));
        for p in &pieces { if let Some((vu, ecran)) = p.loupe { self.loupe(monde, vue, p, vu, ecran); } self.trace(vue, p); }
    }

    /// Écran d'une loupe : le fond, puis la scène agrandie, découpée à ses bords. Les traits gardent leur épaisseur.
    fn loupe(&mut self, monde: &Monde, vue: &Vue, p: &Piece, vu: Id, ecran: Id) {
        let (a, b) = (monde.taille(vu), monde.taille(ecran));
        if a[0] < 1e-6 || b[0] < 1e-6 || p.style.presence() < 0.02 { return; }
        let debut = self.flux.len();
        self.trace(vue, &Piece { style: Style { fond: self.fond, opacite_fond: 1.0, ..Style::default() }, loupe: None, ..*p });
        if self.flux.len() == debut { return; }
        let coupe = self.flux.len();
        self.flux.extend_from_within(debut..);
        self.flux[coupe] = -1.0;
        let c = monde.centre(ecran);
        let k = vue.zoom;
        let place = [vue.decale[0] + (c[0] - vue.centre[0]) * k, vue.decale[1] + (c[1] - vue.centre[1]) * k];
        let agrandie = Vue { zoom: k * b[0] / a[0], centre: monde.centre(vu), decale: place, loupe: true, ..vue.clone() };
        let (l, h) = ((b[0] * k * vue.px / 2.0) as f32, (b[1] * k * vue.px / 2.0) as f32);
        let [x, y] = agrandie.pixel([0.0; 2]);
        let avant = std::mem::replace(&mut self.bornes, [x - l, y - h, x + l, y + h]);
        self.couche(monde, &agrandie, &[vu]);
        self.bornes = avant;
        self.flux.push(-2.0);
        self.flux.extend([0.0; TETE - 1]);
    }

    fn trace(&mut self, vue: &Vue, p: &Piece) {
        let debut = self.flux.len();
        let s = &p.style;
        let epais = if s.opacite > 0.002 { (s.epaisseur * 0.01 * vue.px) as f32 } else { 0.0 };
        let [r, v, b] = s.trait_;
        let [fr, fv, fb] = s.fond;
        self.flux.extend([epais, r, v, b, s.opacite as f32, fr, fv, fb, s.opacite_fond as f32, f32::from(u8::from(p.rond)), 0.0]);
        if s.degrade.is_some() { self.flux.extend([0.0; PENTE]); }
        let halo = if s.lueur[0] * s.lueur[1] > 1e-4 { (s.lueur[0] * vue.zoom * vue.px) as f32 } else { 0.0 };
        if halo > 0.0 { self.flux.extend([6.0, halo, s.lueur[1] as f32]); }
        let tete = self.flux.len();
        let (mut bas, mut haut) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
        let points: &[P3] = match &p.coupe { Some(c) => c, None => p.points };
        let (mut plume, mut depart): (Option<P3>, Option<P3>) = (None, None);
        let mut va = |f: &mut Vec<f32>, q: P3| { let q = vue.point(q, p.fixe, p.centre); for k in 0..2 { bas[k] = bas[k].min(q[k]); haut[k] = haut[k].max(q[k]); } f.extend(q); };
        for c in points.chunks_exact(4) {
            if plume.is_none_or(|q| distance(q, c[0]) > 1e-6) {
                if let (Some(q), Some(d)) = (plume, depart) && distance(q, d) < 1e-6 { self.flux.push(4.0); }
                self.flux.push(1.0);
                va(&mut self.flux, c[0]);
                depart = Some(c[0]);
            }
            if droite(c) { self.flux.push(2.0); va(&mut self.flux, c[3]); } else { self.flux.push(3.0); for q in &c[1..] { va(&mut self.flux, *q); } }
            plume = Some(c[3]);
        }
        if let (Some(q), Some(d)) = (plume, depart) && distance(q, d) < 1e-6 && points.len() > 4 { self.flux.push(4.0); }
        // Hors du cadre : rien à dessiner.
        let m = epais + halo + 1.0;
        if self.flux.len() == tete || !(bas[0].is_finite() && haut[0].is_finite() && bas[1].is_finite() && haut[1].is_finite()) || haut[0] < self.bornes[0] - m || haut[1] < self.bornes[1] - m || bas[0] - m > self.bornes[2] || bas[1] - m > self.bornes[3] { self.flux.truncate(debut); return; }
        if let Some(Degrade { trait2, fond2, sens, part }) = s.degrade {
            // Comme Manim : la droite passe par le centre de l'objet et joint les bords de son encombrement.
            let (c, d) = ([0, 1].map(|k| (bas[k] + haut[k]) / 2.0), [0, 1].map(|k| (haut[k] - bas[k]) / 2.0 * sens[k] as f32));
            let ([a, b, e], [x, y, z]) = (trait2, fond2);
            self.flux[debut + TETE..debut + TETE + PENTE].copy_from_slice(&[5.0, c[0] - d[0], c[1] + d[1], c[0] + d[0], c[1] - d[1], a, b, e, x, y, z, part[0] as f32, part[1] as f32]);
        }
        self.flux[debut + TETE - 1] = (self.flux.len() - debut - TETE) as f32;
        self.traces += 1;
    }
}

/// Les nombres d'un repère passent après ses deux axes : sinon l'axe vertical barre le zéro de l'autre.
fn nombres_devant(monde: &Monde, ids: &mut [Id]) {
    let axes: Vec<Id> = monde.racines.iter().flat_map(|r| monde.famille(*r)).filter(|i| matches!(monde.o(*i).donnees, Donnees::Reperes(_))).collect();
    for a in axes {
        let Donnees::Reperes(r) = &monde.o(a).donnees else { continue };
        let ecrits: std::collections::HashSet<Id> = [Some(r.x), Some(r.y), r.z].into_iter().flatten().flat_map(|k| monde.o(k).attributs.iter().filter(|x| &*x.0 == "numbers").filter_map(|x| if let crate::langage::valeurs::Valeur::Objet(n) = x.1 { Some(n) } else { None }).collect::<Vec<_>>()).flat_map(|n| monde.famille(n)).collect();
        if ecrits.is_empty() { continue; }
        let du_repere: std::collections::HashSet<Id> = monde.famille(a).into_iter().collect();
        let (Some(debut), Some(fin)) = (ids.iter().position(|i| du_repere.contains(i)), ids.iter().rposition(|i| du_repere.contains(i))) else { continue };
        ids[debut..=fin].sort_by_key(|i| ecrits.contains(i));
    }
}

/// La même pointe, tournée autour de sa flèche pour montrer sa face au lecteur. Le premier point est le bout.
fn de_face(vue: &Vue, l: &[P3]) -> Option<Vec<P3>> {
    let bout = *l.first()?;
    let sens = moins(bout, milieu(l));
    if geo::norme(sens) < 1e-9 { return None; }
    let d = geo::unitaire(sens);
    let ecart = |q: P3| { let v = moins(q, bout); moins(v, geo::fois(d, geo::scalaire(v, d))) };
    let large = l.iter().map(|q| ecart(*q)).max_by(|a, b| geo::norme(*a).total_cmp(&geo::norme(*b)))?;
    if geo::norme(large) < 1e-9 { return None; }
    let s = geo::unitaire(large);
    let (b, u) = (vue.tourne(bout), vue.m.map(|x| geo::scalaire(x, d)));
    let n = geo::vectoriel(u, moins([0.0, 0.0, vue.focale], b));
    if geo::norme(n) < 1e-6 { return None; }
    let n = geo::unitaire(n);
    let n = [0, 1, 2].map(|k| vue.m[0][k] * n[0] + vue.m[1][k] * n[1] + vue.m[2][k] * n[2]);
    let n = if geo::scalaire(n, s) < 0.0 { geo::fois(n, -1.0) } else { n };
    Some(l.iter().map(|q| { let e = geo::scalaire(ecart(*q), s); plus(*q, geo::fois(moins(n, s), e)) }).collect())
}

fn milieu(l: &[P3]) -> P3 { let n = l.len() / 4; geo::fois(l.chunks_exact(4).fold(O, |s, c| plus(s, c[0])), 1.0 / n.max(1) as f64) }
fn marque(m: &Monde, i: Id, c: Option<P3>, r: &mut std::collections::HashMap<Id, P3>) {
    let o = m.o(i);
    let c = if o.fixe == Fixe::Orientation { Some(c.unwrap_or_else(|| m.centre(i))) } else { None };
    if let Some(c) = c { r.insert(i, c); }
    for e in &o.enfants { marque(m, *e, c, r); }
}

/// Lumière d'une facette : face au lecteur, éclairée d'en haut à gauche.
fn ombre(vue: &Vue, l: &[P3], mut s: Style) -> Style {
    let p: Vec<P3> = l.chunks_exact(4).map(|c| vue.tourne(c[0])).collect();
    if p.len() < 3 { return s; }
    // Normale de Newell : juste même si la facette n'est pas tout à fait plane.
    let mut n = O;
    for k in 0..p.len() { let (a, b) = (p[k], p[(k + 1) % p.len()]); n = plus(n, geo::vectoriel(a, b)); }
    let mut n = geo::unitaire(n);
    let vers = geo::unitaire(moins([0.0, 0.0, vue.focale], milieu(l)));
    if geo::scalaire(n, vers) < 0.0 { n = geo::fois(n, -1.0); }
    let lumiere = geo::unitaire([-0.55, 0.75, 0.9]);
    let jour = geo::scalaire(n, lumiere).max(0.0);
    let demi = geo::unitaire(plus(lumiere, vers));
    let eclat = geo::scalaire(n, demi).max(0.0).powi(24);
    s.degrade = None;
    let c = melange(s.fond.map(|x| x * (0.58 + 0.46 * jour as f32)).map(|x| x.min(1.0)), [1.0; 3], (0.3 * eclat + 0.06 * jour) as f32);
    s.fond = c;
    if s.epaisseur * s.opacite <= 0.0 { if s.opacite_fond >= 0.99 { s.trait_ = c; s.opacite = 1.0; s.epaisseur = 1.2; } } else { s.opacite *= if s.epaisseur <= 0.5 { 0.55 } else { 1.0 }; }
    s
}
