//! Moteur Manim de Mathix. Une scène écrite en Python pour Manim est lue ici, sans Python : elle devient un film
//! dont chaque image est une fonction exacte du temps. Formules et textes sont des tracés, comme tout le reste.
pub mod couleurs;
pub mod langage;
pub mod objets;
pub mod reglages;
pub mod rendu;
pub mod scene;
pub mod texte;
#[cfg(target_arch = "wasm32")]
mod wasm;

use couleurs::Theme;
use langage::interprete::{Machine, PAS_IMAGE};
use reglages::{Reglage, Type};
use rendu::liste::Liste;
use scene::objet::Monde;
use std::rc::Rc;

/// Faute de l'auteur, à la ligne où elle se trouve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Erreur { pub ligne: usize, pub message: String }
impl Erreur {
    pub fn new(ligne: usize, message: impl Into<String>) -> Erreur { Erreur { ligne, message: message.into() } }
    /// Point où une fonction n'est pas définie : une courbe s'y interrompt au lieu d'échouer.
    pub fn domaine(&self) -> bool { self.message == "Division par zéro." || self.message.starts_with("Ce nombre n'est pas défini") || self.message.starts_with("Ce point a une coordonnée non définie") }
}
/// Texte JSON, guillemets compris.
fn json(s: &str) -> String {
    let mut r = String::from("\"");
    for c in s.chars() { match c { '"' => r.push_str("\\\""), '\\' => r.push_str("\\\\"), '\n' => r.push_str("\\n"), c if (c as u32) < 32 => r.push(' '), c => r.push(c) } }
    r.push('"');
    r
}
impl Erreur { pub fn json(&self) -> String { format!("{{\"ligne\":{},\"message\":{}}}", self.ligne, json(&self.message)) } }
impl std::fmt::Display for Erreur { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { write!(f, "ligne {} : {}", self.ligne, self.message) } }

/// Une scène lue et jouée une fois en entier ; `pose` en donne ensuite n'importe quelle image.
pub struct Film {
    machine: Machine,
    plans: Vec<langage::interprete::Plan>,
    pub duree: f64,
    cours: Option<(usize, (u64, Monde))>,
    pub image: Liste,
    /// Ce que voit l'élève : une figure fixe, une animation, ou une figure qu'il règle.
    pub genre: Type,
    pub reglages: Vec<Reglage>,
    /// État que l'élève règle : la fin du film, avec ses valeurs.
    regle: Monde,
}

impl Film {
    pub fn ouvre(source: &str, theme: Theme) -> Result<Film, Erreur> {
        let declare = reglages::declare(source)?;
        let l = langage::syntaxe::lis(source)?;
        let mut m = Machine::new(theme);
        m.programme(&l)?;
        let reglages = reglages::lis(source, &mut m)?;
        let (plans, duree) = (std::mem::take(&mut m.plans), m.temps);
        let genre = if !reglages.is_empty() { Type::Dynamique } else if plans.iter().any(|p| p.vivant) { Type::Animation } else { Type::Figure };
        if let Some(d) = declare && d != genre {
            m.ligne = reglages::consignes(source).find(|x| x.1 == "type").map_or(1, |x| x.0);
            m.avise(format!("Le type écrit est « {} », mais cette scène est de type « {} » : {}.", d.nom(), genre.nom(), match genre { Type::Figure => "rien ne bouge", Type::Animation => "elle bouge toute seule", Type::Dynamique => "l'élève peut la régler" }));
        }
        let regle = if reglages.is_empty() { Monde::default() } else { m.monde.clone() };
        Ok(Film { machine: m, plans, duree, cours: None, image: Liste::default(), genre, reglages, regle })
    }
    /// Ce que le lecteur doit savoir du film, en JSON.
    pub fn description(&self) -> String {
        let etapes: Vec<String> = self.etapes().iter().map(|(t, s)| format!("{{\"t\":{t},\"texte\":{}}}", json(s))).collect();
        let avis: Vec<String> = self.avis().iter().map(|(l, m)| format!("{{\"ligne\":{l},\"message\":{}}}", json(m))).collect();
        let regles: Vec<String> = self.reglages.iter().map(|r| r.json(&self.regle, self.cadre())).collect();
        format!("{{\"type\":\"{}\",\"reglages\":[{}],\"duree\":{},\"cadre\":[{},{}],\"moments\":{},\"objets\":{},\"etapes\":[{}],\"avis\":[{}]}}", self.genre.nom(), regles.join(","), self.duree, self.cadre()[0], self.cadre()[1], self.moments(), self.objets(), etapes.join(","), avis.join(","))
    }
    pub fn cadre(&self) -> [f64; 2] { self.machine.cadre }
    /// Débuts des étapes et phrases dites, en secondes.
    pub fn etapes(&self) -> &[(f64, Rc<str>)] { &self.machine.etapes }
    pub fn avis(&self) -> &[(usize, String)] { &self.machine.avis }
    pub fn moments(&self) -> usize { self.plans.len() }
    pub fn objets(&self) -> usize { self.machine.monde.objets.len() }
    fn plan(&self, t: f64) -> usize { self.plans.partition_point(|p| p.debut <= t + 1e-9).saturating_sub(1) }
    /// Vrai si l'image ne change pas entre ces deux instants : le lecteur peut alors se reposer.
    pub fn repos(&self, a: f64, b: f64) -> bool { let i = self.plan(a); i == self.plan(b) && self.plans.get(i).is_none_or(|p| !p.vivant) }

    /// Dessine l'instant `t`, en secondes, sur une surface de `l` pixels de large.
    pub fn pose(&mut self, t: f64, l: f64) -> Result<&Liste, Erreur> {
        let t = t.clamp(0.0, self.duree);
        let i = self.plan(t);
        self.machine.budget = PAS_IMAGE;
        if let Some(p) = self.plans.get(i) {
            let mut c = match self.cours.take() { Some((j, c)) if i == j => Some(c), _ => None };
            self.machine.temps = t;
            self.machine.image(p, (t - p.debut).min(p.duree), &mut c)?;
            self.cours = c.map(|c| (i, c));
        }
        self.image.dessine(&self.machine.monde, self.machine.cadre, self.machine.fond, l);
        Ok(&self.image)
    }
    /// Règle le `k`-ième réglage : un nombre, ou une place dans l'image en fractions du cadre. Les suiveurs s'y adaptent.
    pub fn regle(&mut self, k: usize, v: [f64; 2]) -> Result<(), Erreur> {
        let Some(r) = self.reglages.get(k) else { return Ok(()) };
        self.machine.budget = PAS_IMAGE;
        let cadre = self.machine.cadre;
        std::mem::swap(&mut self.machine.monde, &mut self.regle);
        r.pose(&mut self.machine.monde, cadre, v);
        // Deux passes : un objet peut suivre un autre placé après lui dans la scène.
        let suite = self.machine.suiveurs(None).and_then(|()| self.machine.suiveurs(None));
        std::mem::swap(&mut self.machine.monde, &mut self.regle);
        suite
    }
    /// Valeurs présentes des réglages, dans l'ordre.
    pub fn valeurs(&self) -> Vec<[f64; 2]> { self.reglages.iter().map(|r| r.valeur(&self.regle, self.machine.cadre)).collect() }
    /// Dessine la scène comme l'élève l'a réglée.
    pub fn pose_reglee(&mut self, l: f64) -> &Liste { self.image.dessine(&self.regle, self.machine.cadre, self.machine.fond, l); &self.image }
}
