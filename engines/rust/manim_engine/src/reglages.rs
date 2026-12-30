//! Ce que l'élève règle dans une scène, et le type de la figure. Des commentaires « #! », que Python ignore,
//! nomment un objet de `construct` :
//!   #! type dynamique
//!   #! curseur a [0:5:0.1] {texte}       un ValueTracker
//!   #! point M dans -3:3 -2:2 pas 0.5    un objet que l'on tire
//!   #! point M sur courbe                un objet qui reste sur un tracé
use crate::langage::interprete::Machine;
use crate::langage::syntaxe;
use crate::langage::valeurs::{Portee, Valeur};
use crate::rendu::liste::{vers_image, vers_scene};
use crate::scene::geometrie::{self as geo, P3, distance};
use crate::scene::objet::{Id, Monde};
use crate::{Erreur, json};
use std::rc::Rc;

/// Ce que l'élève a sous les yeux.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Type { Figure, Animation, Dynamique }
impl Type {
    pub const TOUS: [(&'static str, Type); 3] = [("figure", Type::Figure), ("animation", Type::Animation), ("dynamique", Type::Dynamique)];
    pub fn nom(self) -> &'static str { Type::TOUS.iter().find(|x| x.1 == self).unwrap().0 }
}

pub enum Genre { Curseur([f64; 3]), Point { zone: Option<[f64; 4]>, pas: f64, sur: Option<Id> } }
pub struct Reglage { pub nom: String, pub texte: String, pub objet: Id, pub genre: Genre, pub lecture: bool }

/// Les commentaires « #! » d'une scène, avec leur ligne : le mot, puis le reste.
pub fn consignes(source: &str) -> impl Iterator<Item = (usize, &str, &str)> {
    source.lines().enumerate().filter_map(|(i, l)| { let s = l.trim().strip_prefix("#!")?.trim(); let (m, r) = s.split_once(char::is_whitespace).unwrap_or((s, "")); Some((i + 1, m, r.trim())) })
}
/// Type écrit par l'auteur.
pub fn declare(source: &str) -> Result<Option<Type>, Erreur> {
    let Some((l, _, r)) = consignes(source).find(|x| x.1 == "type") else { return Ok(None) };
    Type::TOUS.iter().find(|x| x.0 == r).map(|x| Some(x.1)).ok_or_else(|| Erreur::new(l, format!("Type « {r} » inconnu. Écrivez figure, animation ou dynamique.")))
}

/// Suite de nombres séparés par « : », écrits comme dans la scène : `0:2*PI:0.1`.
fn bornes(m: &mut Machine, p: &Rc<Portee>, s: &str) -> Result<Vec<f64>, Erreur> {
    s.split(':').map(|x| { let v = m.lit_valeur(x.trim(), p)?; m.nombre(&v) }).collect()
}

pub fn lis(source: &str, m: &mut Machine) -> Result<Vec<Reglage>, Erreur> {
    let p = m.decor.clone().unwrap_or_else(|| m.globaux.clone());
    let mut l = Vec::new();
    for (ligne, mot, reste) in consignes(source) {
        m.ligne = ligne;
        if matches!(mot, "type" | "description") { continue; }
        if !matches!(mot, "curseur" | "point") { return m.faute(format!("Consigne « #! {mot} » inconnue. Écrivez type, description, curseur ou point.")); }
        let (nom, r) = reste.split_once(char::is_whitespace).unwrap_or((reste, ""));
        let nom = nom.strip_prefix("self.").unwrap_or(nom);
        let v = p.lit(nom).filter(|_| !reste.starts_with("self.")).or_else(|| m.monde.attributs.get(nom).cloned());
        let Some(Valeur::Objet(objet)) = v else { return m.faute(format!("Aucun objet ne s'appelle « {nom} » dans construct.")) };
        let (mut texte, mut r) = (nom.to_string(), r.trim());
        if let (Some(i), Some(j)) = (r.find('{'), r.rfind('}')) && i < j { texte = r[i + 1..j].trim().to_string(); r = r[..i].trim(); }
        // Lecture linéaire : les bornes du curseur correspondent au début et à la fin du film.
        let lecture = mot == "curseur" && r.ends_with(" lecture");
        if lecture { r = r.strip_suffix(" lecture").unwrap_or(r).trim_end(); }
        let genre = if mot == "curseur" {
            let Some(b) = r.strip_prefix('[').and_then(|r| r.strip_suffix(']')) else { return m.faute("Un curseur attend ses bornes : #! curseur a [0:5:0.1] {texte}. Il part de la valeur du ValueTracker.") };
            let b = bornes(m, &p, b)?;
            if !(2..=3).contains(&b.len()) || b[0] >= b[1] || b.get(2).is_some_and(|x| *x <= 0.0) { return m.faute("Les bornes d'un curseur s'écrivent [min:max:pas]."); }
            if m.monde.o(objet).classe != "ValueTracker" { return m.faute(format!("« {nom} » n'est pas un ValueTracker : un curseur règle un nombre.")); }
            Genre::Curseur([b[0], b[1], b.get(2).copied().unwrap_or((b[1] - b[0]) / 100.0)])
        } else {
            let (mut zone, mut pas, mut sur) = (None, 0.0, None);
            let mots: Vec<&str> = r.split_whitespace().collect();
            let mut i = 0;
            while i < mots.len() {
                match (mots[i], mots.get(i + 1), mots.get(i + 2)) {
                    ("dans", Some(x), Some(y)) => { let (x, y) = (bornes(m, &p, x)?, bornes(m, &p, y)?); if x.len() != 2 || y.len() != 2 || x[0] > x[1] || y[0] > y[1] { return m.faute("Une zone s'écrit « dans xmin:xmax ymin:ymax »."); } zone = Some([x[0], x[1], y[0], y[1]]); i += 3; }
                    ("pas", Some(x), _) => { pas = bornes(m, &p, x)?[0]; if pas <= 0.0 { return m.faute("Le pas doit être positif."); } i += 2; }
                    ("sur", Some(x), _) => { let v = m.lit_valeur(x, &p)?; sur = Some(m.objet(&v)?); i += 2; }
                    (x, ..) => return m.faute(format!("« {x} » n'est pas compris. Écrivez « dans xmin:xmax ymin:ymax », « pas 0.5 » ou « sur courbe ».")),
                }
            }
            Genre::Point { zone, pas, sur }
        };
        l.push(Reglage { nom: nom.to_string(), texte, objet, genre, lecture });
    }
    Ok(l)
}

/// Point d'un tracé le plus proche de `p`.
fn proche(m: &Monde, i: Id, p: P3) -> P3 {
    let mut r = (f64::INFINITY, p);
    for j in m.traces(i) { for c in m.o(j).points.chunks_exact(4) { for k in 0..=16 { let q = geo::bezier(c, f64::from(k) / 16.0); let d = distance(p, q); if d < r.0 { r = (d, q); } } } }
    r.1
}

impl Reglage {
    /// Donne une valeur, ramenée dans ce qui est permis. `v` : un nombre, ou une place dans l'image en fractions du cadre.
    pub fn pose(&self, m: &mut Monde, cadre: [f64; 2], v: [f64; 2]) {
        let cran = |x: f64, a: f64, pas: f64| if pas > 0.0 { a + ((x - a) / pas).round() * pas } else { x };
        match &self.genre {
            Genre::Curseur([a, b, pas]) => m.m(self.objet).valeur = cran(v[0], *a, *pas).clamp(*a, *b),
            Genre::Point { zone, pas, sur } => {
                let mut p = vers_scene(m, cadre, v);
                let z = zone.unwrap_or([-1e3, 1e3, -1e3, 1e3]);
                for k in 0..2 { p[k] = cran(p[k], zone.map_or(0.0, |z| z[2 * k]), *pas).clamp(z[2 * k], z[2 * k + 1]); }
                if let Some(c) = sur { p = proche(m, *c, p); }
                m.va(self.objet, p);
            }
        }
    }
    /// Ce que montre le lecteur : la valeur d'un curseur, ou la place d'un point dans l'image.
    pub fn valeur(&self, m: &Monde, cadre: [f64; 2]) -> [f64; 2] { if let Genre::Curseur(_) = self.genre { [m.o(self.objet).valeur, 0.0] } else { vers_image(m, cadre, m.centre(self.objet)) } }
    pub fn json(&self, m: &Monde, cadre: [f64; 2]) -> String {
        let [x, y] = self.valeur(m, cadre);
        let suite = match &self.genre { Genre::Curseur([a, b, p]) => format!("\"genre\":\"curseur\",\"min\":{a},\"max\":{b},\"pas\":{p},\"valeur\":{x}"), Genre::Point { .. } => format!("\"genre\":\"point\",\"x\":{x},\"y\":{y}") };
        let lecture = if self.lecture { ",\"lecture\":true" } else { "" };
        format!("{{\"nom\":{},\"texte\":{},{suite}{lecture}}}", json(&self.nom), json(&self.texte))
    }
}

impl Machine {
    /// Valeur d'une expression écrite hors de la scène, avec les noms de `construct`.
    fn lit_valeur(&mut self, s: &str, p: &Rc<Portee>) -> Result<Valeur, Erreur> {
        let ligne = self.ligne;
        let q = Portee::new(Some(p.clone()));
        let l = syntaxe::lis(&format!("_v = {s}\n")).map_err(|_| Erreur::new(ligne, format!("« {s} » n'est pas une valeur.")))?;
        let r = self.bloc_en(&l, &q);
        self.ligne = ligne;
        r.map_err(|e| Erreur::new(ligne, e.message))?;
        q.lit("_v").ok_or_else(|| Erreur::new(ligne, format!("« {s} » n'est pas une valeur.")))
    }
}
