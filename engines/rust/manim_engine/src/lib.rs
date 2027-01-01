//! Moteur Manim de Mathix. Une scène écrite en Python pour Manim est lue ici, sans Python : elle devient un film
//! dont chaque image est une fonction exacte du temps. Formules et textes sont des tracés, comme tout le reste.
pub mod couleurs;
pub mod langage;
pub mod objets;
pub mod parole;
pub mod reglages;
pub mod rendu;
pub mod scene;
pub mod texte;
#[cfg(target_arch = "wasm32")]
mod wasm;

use couleurs::Theme;
use langage::interprete::{Cours, Machine};
use langage::journal;
use reglages::{Reglage, Type};
use rendu::carreaux::Carreaux;
use rendu::liste::Liste;
use scene::objet::Monde;
use std::rc::Rc;

#[global_allocator]
static MEMOIRE: langage::profond::Compteur = langage::profond::Compteur;

/// Faute de l'auteur, à la ligne où elle se trouve.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Erreur { pub ligne: usize, pub message: String,
    /// Numéro de l'exception que l'auteur a levée ; 0 pour une faute trouvée par le moteur.
    pub levee: u32 }
impl Erreur {
    pub fn new(ligne: usize, message: impl Into<String>) -> Erreur { Erreur { ligne, message: message.into(), levee: 0 } }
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
    cours: Option<(usize, Cours)>,
    pub image: Liste,
    pub carreaux: Carreaux,
    /// Nombres inchangés des six suites de `carreaux`.
    pub gardes: [usize; 6],
    /// Ce que voit l'élève : une figure fixe, une animation, ou une figure qu'il règle.
    pub genre: Type,
    pub reglages: Vec<Reglage>,
    /// État que l'élève règle : la fin du film, avec ses valeurs.
    regle: Monde,
}

impl Film {
    pub fn ouvre(source: &str, theme: Theme) -> Result<Film, Erreur> {
        let mut dehors = Vec::new();
        journal::prete(&mut dehors);
        let r = Film::lit(source, theme);
        journal::prete(&mut dehors);
        r
    }
    fn lit(source: &str, theme: Theme) -> Result<Film, Erreur> {
        let declare = reglages::declare(source)?;
        let l = langage::syntaxe::lis(source)?;
        let mut m = Machine::new(theme);
        if reglages::consignes(source).any(|x| (x.1, x.2) == ("calcul", "long")) { m.calcule_longtemps(); }
        m.programme(&l)?;
        let reglages = reglages::lis(source, &mut m)?;
        // Ce qui suit la dernière animation est le dernier moment.
        let fin = journal::prend();
        m.histoire.ajoute(fin);
        let (plans, duree) = (std::mem::take(&mut m.plans), m.temps);
        let genre = if !reglages.is_empty() { Type::Dynamique } else if plans.iter().any(|p| p.vivant) { Type::Animation } else { Type::Figure };
        if let Some(d) = declare && d != genre {
            m.ligne = reglages::consignes(source).find(|x| x.1 == "type").map_or(1, |x| x.0);
            m.avise(format!("Le type écrit est « {} », mais cette scène est de type « {} » : {}.", d.nom(), genre.nom(), match genre { Type::Figure => "rien ne bouge", Type::Animation => "elle bouge toute seule", Type::Dynamique => "l'élève peut la régler" }));
        }
        let regle = if reglages.is_empty() { Monde::default() } else { m.monde.clone() };
        Ok(Film { machine: m, plans, duree, cours: None, image: Liste::default(), carreaux: Carreaux::default(), gardes: [0; 6], genre, reglages, regle })
    }
    /// Ce que le lecteur doit savoir du film, en JSON.
    pub fn description(&self) -> String {
        let etapes: Vec<String> = self.etapes().iter().map(|(t, s)| format!("{{\"t\":{t},\"texte\":{}}}", json(s))).collect();
        let mut sons = self.machine.sons.clone();
        sons.sort_by(|a, b| a.0.total_cmp(&b.0));
        let sons: Vec<String> = sons.iter().map(|(t, nom, force)| format!("{{\"t\":{t},\"nom\":{},\"force\":{force}}}", json(nom))).collect();
        let avis: Vec<String> = self.avis().iter().map(|(l, m)| format!("{{\"ligne\":{l},\"message\":{}}}", json(m))).collect();
        let regles: Vec<String> = self.reglages.iter().map(|r| r.json(&self.regle, self.cadre())).collect();
        format!("{{\"type\":\"{}\",\"reglages\":[{}],\"duree\":{},\"cadre\":[{},{}],\"moments\":{},\"objets\":{},\"etapes\":[{}],\"sons\":[{}],\"avis\":[{}]}}", self.genre.nom(), regles.join(","), self.duree, self.cadre()[0], self.cadre()[1], self.moments(), self.objets(), etapes.join(","), sons.join(","), avis.join(","))
    }
    pub fn cadre(&self) -> [f64; 2] { self.machine.cadre }
    /// Sons demandés par `self.add_sound` : instant, nom, force.
    pub fn sons(&self) -> &[(f64, Rc<str>, f64)] { &self.machine.sons }
    /// Débuts des étapes et phrases dites, en secondes.
    pub fn etapes(&self) -> &[(f64, Rc<str>)] { &self.machine.etapes }
    pub fn avis(&self) -> &[(usize, String)] { &self.machine.avis }
    pub fn moments(&self) -> usize { self.plans.len() }
    pub fn objets(&self) -> usize { self.machine.monde.objets.len() }
    fn plan(&self, t: f64) -> usize { self.plans.partition_point(|p| p.debut <= t + 1e-9).saturating_sub(1) }
    /// Vrai si la scène montre une simulation, qu'il faut parfois préparer avant de la dessiner.
    pub fn simule(&self) -> bool { self.machine.monde.objets.iter().any(|o| matches!(o.donnees, scene::objet::Donnees::Simulation(_))) }
    /// Vrai si l'image ne change pas entre ces deux instants : le lecteur peut alors se reposer.
    pub fn repos(&self, a: f64, b: f64) -> bool { let i = self.plan(a); i == self.plan(b) && self.plans.get(i).is_none_or(|p| !p.vivant) }

    /// L'instant posé montre-t-il une étiquette, dont la taille suit celle de l'écran ?
    pub fn etiquettes(&self) -> bool { let m = &self.machine.monde; m.racines.iter().any(|r| m.famille(*r).iter().any(|i| m.o(*i).etiquette)) }
    /// Dessine l'instant `t`, en secondes, sur une surface de `l` pixels de large.
    pub fn pose(&mut self, t: f64, l: f64) -> Result<&Liste, Erreur> {
        self.place(t)?;
        self.image.dessine(&self.machine.monde, self.machine.cadre, self.machine.fond, l);
        Ok(&self.image)
    }
    /// Avance d'au plus `cout` opérations les simulations que montre l'instant `t`. Rend la part qui reste à calculer : 0 quand
    /// `pose` répondra sans attendre. Le lecteur peut ainsi sauter loin dans une simulation sans figer la page.
    pub fn approche(&mut self, t: f64, cout: f64) -> Result<f64, Erreur> {
        self.place(t)?;
        let m = &self.machine.monde;
        let l: Vec<_> = m.racines.iter().flat_map(|r| m.famille(*r)).filter_map(|i| { let o = m.o(i); if let scene::objet::Donnees::Simulation(s) = &o.donnees && o.style.opacite_fond > 0.002 { Some((s.clone(), o.valeur)) } else { None } }).collect();
        let mut reste = cout;
        for (s, h) in &l { let r = s.reste(*h); if reste > 0.0 { s.approche(*h, reste); } reste -= r; }
        let (reste, total) = l.iter().fold((0.0, 0.0), |(a, b), (s, h)| (a + s.reste(*h), b + s.cout(*h)));
        Ok(if reste > 0.0 { (reste / total.max(reste)).clamp(1e-6, 1.0) } else { 0.0 })
    }
    /// Met le monde à l'instant `t`.
    fn place(&mut self, t: f64) -> Result<(), Erreur> {
        let t = t.clamp(0.0, self.duree);
        let i = self.plan(t);
        self.machine.nouvelle_image();
        if let Some(p) = self.plans.get(i) {
            let mut c = match self.cours.take() { Some((j, c)) if i == j => Some(c), _ => None };
            self.machine.temps = t;
            journal::prete(&mut self.machine.journal);
            // Listes, dictionnaires et variables partagées reviennent à ce qu'ils étaient au début de ce moment.
            if c.is_none() { journal::defait(0); self.machine.histoire.va(p.moment); }
            let r = self.machine.image(p, (t - p.debut).min(p.duree), &mut c);
            journal::prete(&mut self.machine.journal);
            r?;
            self.cours = c.map(|c| (i, c));
        }
        Ok(())
    }
    /// Règle le `k`-ième réglage : un nombre, ou une place dans l'image en fractions du cadre. Les suiveurs s'y adaptent.
    pub fn regle(&mut self, k: usize, v: [f64; 2]) -> Result<(), Erreur> {
        let Some(r) = self.reglages.get(k) else { return Ok(()) };
        self.machine.nouvelle_image();
        let cadre = self.machine.cadre;
        std::mem::swap(&mut self.machine.monde, &mut self.regle);
        r.pose(&mut self.machine.monde, cadre, v);
        journal::prete(&mut self.machine.journal);
        journal::defait(0);
        self.cours = None;
        let fin = self.machine.histoire.moments.len();
        self.machine.histoire.va(fin);
        let suite = self.machine.suiveurs(None).and_then(|()| self.machine.rappels(1)).map(|_| ());
        journal::prete(&mut self.machine.journal);
        std::mem::swap(&mut self.machine.monde, &mut self.regle);
        suite
    }
    /// Valeurs présentes des réglages, dans l'ordre.
    pub fn valeurs(&self) -> Vec<[f64; 2]> { self.reglages.iter().map(|r| r.valeur(&self.regle, self.machine.cadre)).collect() }
    /// Dessine la scène comme l'élève l'a réglée.
    /// Découpe l'image présente en carreaux pour la carte graphique.
    pub fn prepare(&mut self) { self.gardes = self.carreaux.prepare(&self.image, self.image.garde); self.image.garde = self.image.flux.len(); }
    pub fn pose_reglee(&mut self, l: f64) -> &Liste { self.image.dessine(&self.regle, self.machine.cadre, self.machine.fond, l); &self.image }
}
