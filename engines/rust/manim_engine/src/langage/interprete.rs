//! Machine d'une scène : ce qu'elle sait, et comment ses valeurs se lisent, s'écrivent et s'appellent. Rien ne sort du
//! moteur : ni fichier, ni réseau, ni code étranger. Un budget arrête une boucle sans fin ; toute erreur porte la ligne
//! de l'auteur.
use super::profond;
use super::compile::{self, B, C, Globales};
use super::dico::{Table, ordre_ensemble};
use super::journal::{self, Annule, Histoire};
use super::python;
use super::syntaxe::{Ins, Instr};
use super::tableau::{self, Tableau};
use super::valeurs::{Animateur, Cellule, Champs, Classe, Cloture, Descripteur, Instance, Iter, Iterateur, Liste, Valeur, calcule, iter, liste, texte, tuple, vecteur};
use super::vm::{Cadre, Membre, Rend};
use crate::Erreur;
use crate::couleurs::{self, Couleur, Theme};
use crate::objets::catalogue;
use crate::scene::allures::{self, Allure};
use crate::scene::anime::Preparee;
use crate::scene::geometrie::P3;
use crate::scene::objet::{Donnees, Id, Monde};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

pub type Res<T> = Result<T, Erreur>;
/// Ordres que peut suivre une scène entière, puis une seule image.
const PAS_MAX: u64 = 100_000_000;
const PAS_IMAGE: u64 = 15_000_000;
/// Travail sur de grands tableaux, compté à part : il est voulu, et ne cache pas de boucle sans fin.
const CALCUL_MAX: u64 = 600_000_000;
const CALCUL_IMAGE: u64 = 60_000_000;
/// « #! calcul long » : l'auteur accepte une ouverture lente, pour un film que l'on enregistre.
const LONG: u64 = 20;
const OBJETS_MAX: usize = 60_000;
/// Suites qui se nourrissent l'une de l'autre, comme des filtres à la chaîne.
const SUITES_MAX: u32 = 1000;
/// Mémoire que peut prendre une scène dans le navigateur : au-delà, un téléphone fermerait la page.
#[cfg(target_arch = "wasm32")]
fn lourde() -> bool { core::arch::wasm32::memory_size::<0>() > 4096 }
#[cfg(not(target_arch = "wasm32"))]
fn lourde() -> bool { false }
/// Une suite sans fin (`count()`, un générateur) ne se range pas dans une liste.
const SUITE_MAX: usize = 1_000_000;

/// Arguments d'un appel, retirés à mesure qu'ils sont lus.
#[derive(Default)]
pub struct Args { pub p: Vec<Valeur>, pub n: Vec<(Rc<str>, Valeur)> }
impl Args {
    pub fn place(p: Vec<Valeur>) -> Args { Args { p, n: Vec::new() } }
    pub fn nomme(&mut self, nom: &str) -> Option<Valeur> { let i = self.n.iter().position(|x| &*x.0 == nom)?; Some(self.n.remove(i).1) }
    /// Argument donné par son nom ou à la place suivante.
    pub fn prend(&mut self, nom: &str) -> Option<Valeur> { self.nomme(nom).or_else(|| if self.p.is_empty() { None } else { Some(self.p.remove(0)) }) }
}

/// Un moment de la scène : l'état au départ et ce qui bouge jusqu'à la fin.
/// `tours` : combien de fois rappeler les suiveurs pour que chacun voie la place finale de ceux qu'il suit.
pub struct Plan { pub debut: f64, pub duree: f64, pub avant: Monde, pub anims: Vec<Preparee>, pub vivant: bool, pub pas: bool, pub tours: usize,
    /// Combien de moments de l'histoire le précèdent.
    pub moment: usize }
/// Dernier pas d'une simulation : l'image suivante repart de là.
pub struct Cours { pub pas: u64, pub monde: Monde, pub marque: usize }

/// « de », accordé avec le mot qui suit : « d'une liste », « de la scène ».
fn de(g: &str) -> String { if g.starts_with(['a', 'e', 'i', 'o', 'u']) { format!("d'{g}") } else { format!("de {g}") } }

pub struct Machine {
    pub monde: Monde,
    pub ligne: usize,
    pub theme: Theme,
    pub cadre: [f64; 2],
    pub fond: Couleur,
    pub plans: Vec<Plan>,
    pub temps: f64,
    pub etapes: Vec<(f64, Rc<str>)>,
    /// Sons demandés par la scène : instant, nom et force (1 : telle quelle). Le lecteur les fabrique ou les cherche.
    pub sons: Vec<(f64, Rc<str>, f64)>,
    pub avis: Vec<(usize, String)>,
    pub budget: u64,
    pub calcul: u64,
    pub long: bool,
    suites: u32,
    /// Scène jouée : la dernière du fichier.
    pub jouee: Option<Rc<Classe>>,
    /// Pas intermédiaire d'une simulation : l'image ne sera pas montrée, un tracé coûteux peut attendre.
    pub brouillon: bool,
    /// Objets en cours d'animation : leurs suiveurs attendent.
    pub occupes: Vec<Id>,
    /// Suiveurs posés par l'auteur, avec leur ligne : un groupe suivi mais jamais ajouté à la scène se signale.
    pub suivis: Vec<(Id, usize)>,
    /// Noms posés dans `construct` : un réglage y retrouve son objet.
    pub decor: Option<Vec<(Rc<str>, Valeur)>>,

    pub(super) pile: Vec<Valeur>,
    pub(super) cadres: Vec<Cadre>,
    pub(super) natifs: usize,
    /// Variables du fichier, et ce que valent celles que l'auteur n'a pas posées.
    globales: Globales,
    pub(super) variables: Vec<Rc<Cellule>>,
    integres: Vec<Option<Valeur>>,
    /// Valeur d'un générateur qui vient de finir.
    pub(super) rendu: Valeur,
    pub(super) classe_lue: Option<(Champs, Rc<Cellule>)>,
    /// Dernière exception levée par l'auteur, et son numéro.
    levee: (u32, Valeur),
    exceptions: HashMap<&'static str, Rc<Classe>>,
    /// Famille de fonctions qui a reconnu un nom de Manim : la prochaine fois, on y va droit.
    pub(crate) familles: HashMap<Rc<str>, u8>,
    /// Fonctions qui ne se compilent pas à part : inutile d'essayer à chaque image.
    pub(super) lentes: HashMap<usize, Rc<compile::Code>>,
    /// Changements des listes, dictionnaires et tableaux, moment par moment.
    pub histoire: Histoire,
    pub journal: Vec<Annule>,
    /// Animations de l'auteur en train de se jouer : `super().interpolate_mobject(…)` y retrouve celle du moteur.
    pub auteurs: Vec<(Rc<Instance>, Rc<Preparee>)>,
    /// Commandes TeX de l'auteur : nom, nombre d'arguments, ce qu'elles valent.
    pub commandes: Vec<(String, usize, String)>,
    /// Réglages posés par `X.set_default(…)`.
    pub defauts: HashMap<Rc<str>, Vec<(Rc<str>, Valeur)>>,
}

impl Machine {
    pub fn new(theme: Theme) -> Machine {
        let mut m = Machine {
            monde: Monde::default(), ligne: 1, theme, cadre: [128.0 / 9.0, 8.0], fond: couleurs::nommee("BLACK", theme).unwrap_or_default(), plans: Vec::new(), temps: 0.0, etapes: Vec::new(), sons: Vec::new(), avis: Vec::new(),
            budget: PAS_MAX, calcul: CALCUL_MAX, long: false, suites: 0, jouee: None, occupes: Vec::new(), suivis: Vec::new(), decor: None, brouillon: false, pile: Vec::with_capacity(256), cadres: Vec::new(), natifs: 0, globales: Globales::default(), variables: Vec::new(), integres: Vec::new(),
            rendu: Valeur::Rien, classe_lue: None, levee: (0, Valeur::Rien), exceptions: HashMap::new(), lentes: HashMap::new(), familles: HashMap::new(), commandes: Vec::new(), defauts: HashMap::new(), histoire: Histoire::default(), journal: Vec::new(), auteurs: Vec::new(),
        };
        m.monde.sources = super::hasard::sources();
        m.reserves();
        m
    }
    pub fn faute<T>(&self, m: impl Into<String>) -> Res<T> { Err(Erreur::new(self.ligne, m)) }
    /// Ce que « print » écrit : tout, jusqu'à la fin de la lecture, puis seulement ce qui n'a pas déjà été dit.
    pub fn imprime(&mut self, s: &str) { if self.decor.is_none() && self.avis.len() < 40 { self.avis.push((self.ligne, format!("print : {s}"))); } else { self.avise(format!("print : {s}")); } }
    pub fn avise(&mut self, m: impl Into<String>) { let x = (self.ligne, m.into()); if self.avis.len() < 50 && !self.avis.contains(&x) { self.avis.push(x); } }
    pub fn calcule_longtemps(&mut self) { self.long = true; (self.budget, self.calcul) = (LONG * PAS_MAX, LONG * CALCUL_MAX); }
    /// Le travail permis pour une image. Le dessin des images précédentes n'est pas à sa charge.
    pub fn nouvelle_image(&mut self) { let k = if self.long { LONG } else { 1 }; (self.budget, self.calcul) = (k * PAS_IMAGE, k * CALCUL_IMAGE); profond::travail(); }
    #[inline]
    pub fn pas(&mut self, n: u64) -> Res<()> {
        // Un seul ordre qui coûte des milliers de pas travaille sur un tableau.
        let (n, t) = if n > 2000 { (1, n + profond::travail()) } else { (n, profond::travail()) };
        if self.budget < n || self.calcul < t || self.monde.vivants() > OBJETS_MAX || lourde() { return self.epuise(); }
        self.budget -= n;
        self.calcul -= t;
        Ok(())
    }
    #[cold]
    fn epuise(&mut self) -> Res<()> {
        let calculs = self.budget > 0;
        self.budget = 0;
        if self.monde.vivants() > OBJETS_MAX { return self.faute(format!("Plus de {OBJETS_MAX} objets dans la scène.")); }
        if lourde() { return self.faute("Cette scène demande trop de mémoire : une liste ou un texte grandit peut-être sans fin."); }
        if calculs { return self.faute("Cette scène demande trop de calculs sur ses tableaux : prenez moins de points ou moins de pas, ou écrivez « #! calcul long » en tête d'un film à enregistrer."); }
        self.faute("Cette scène demande trop de calculs : une boucle ne s'arrête peut-être jamais.")
    }

    /* ---------- lecture des valeurs ---------- */
    pub fn nombre(&self, v: &Valeur) -> Res<f64> {
        match v.nombre() { Some(x) if x.is_finite() => Ok(x), Some(_) => self.faute("Ce nombre n'est pas défini (division par zéro ou racine négative ?)."), None => self.faute(format!("Un nombre est attendu, pas {}.", v.genre())) }
    }
    pub fn entier(&self, v: &Valeur) -> Res<i64> { if let Some(n) = v.entier() { return Ok(n); } let x = self.nombre(v)?; if x.fract() != 0.0 { return self.faute(format!("Un entier est attendu, pas {x}.")); } Ok(x as i64) }
    pub fn compte(&self, v: &Valeur, max: usize) -> Res<usize> { let n = self.entier(v)?; if n < 0 || n as usize > max { return self.faute(format!("Une valeur entre 0 et {max} est attendue.")); } Ok(n as usize) }
    pub fn point(&self, v: &Valeur) -> Res<P3> {
        let indefini = || self.faute("Ce point a une coordonnée non définie.");
        match v {
            Valeur::Tableau(t) => { if let Some(p) = t.en_point() { return if p.iter().all(|x| x.is_finite()) { Ok(p) } else { indefini() }; } }
            Valeur::Objet(i) => return Ok(self.monde.centre(*i)),
            Valeur::Complexe(a, b) => return Ok([*a, *b, 0.0]),
            _ => {}
        }
        // numpy accepte un point entre deux paires de crochets.
        let l = v.nombres().or_else(|| tableau::tableau(v).filter(|t| t.forme.rang() == 2 && t.forme.dims()[0] == 1).map(|t| t.nombres()));
        match l {
            Some(l) if (2..=3).contains(&l.len()) && l.iter().all(|x| x.is_finite()) => Ok([l[0], l[1], l.get(2).copied().unwrap_or(0.0)]),
            Some(l) if l.iter().any(|x| !x.is_finite()) => indefini(),
            _ => self.faute(format!("Un point [x, y, z] est attendu, pas {}.", v.genre())),
        }
    }
    pub fn objet(&self, v: &Valeur) -> Res<Id> {
        match v { Valeur::Objet(i) => Ok(*i), Valeur::Animateur(_) => self.faute("Un objet est attendu ; « .animate » ne s'emploie que dans self.play."), _ => self.faute(format!("Un objet est attendu, pas {}.", v.genre())) }
    }
    pub fn couleur(&mut self, v: &Valeur) -> Res<Couleur> {
        match v {
            Valeur::Couleur(c) => Ok(*c),
            Valeur::Texte(s) => {
                let nom = s.trim();
                if let Some(c) = couleurs::hexa(nom).or_else(|| couleurs::nommee(&nom.to_uppercase(), self.theme)).or_else(|| crate::objets::outils::couleur_svg(nom)) { return Ok(c); }
                self.faute(format!("Couleur « {nom} » inconnue."))
            }
            // Un dégradé garde ici sa première teinte.
            Valeur::Liste(_) | Valeur::Tuple(_) if v.nombres().is_none() => { let l = self.elements(v)?; match l.first() { Some(c) => self.couleur(c), None => self.faute("Liste de couleurs vide.") } }
            _ => match v.nombres() { Some(l) if matches!(l.len(), 3 | 4) => Ok([l[0] as f32, l[1] as f32, l[2] as f32]), _ => self.faute(format!("Une couleur est attendue, pas {}.", v.genre())) },
        }
    }
    pub fn couleurs(&mut self, v: &Valeur) -> Res<Vec<Couleur>> {
        match v { Valeur::Liste(_) | Valeur::Tuple(_) if v.nombres().is_none() => { let l = self.elements(v)?; l.iter().map(|c| self.couleur(c)).collect() } _ => Ok(vec![self.couleur(v)?]) }
    }
    pub fn chaine(&self, v: &Valeur) -> Res<Rc<str>> { match v { Valeur::Texte(s) => Ok(s.clone()), v if v.nombre().is_some() => Ok(v.montre().into()), _ => self.faute(format!("Un texte est attendu, pas {}.", v.genre())) } }
    pub fn allure(&mut self, v: &Valeur) -> Res<Allure> {
        match v {
            Valeur::Allure(a) => Ok((**a).clone()),
            Valeur::Interne(n) if allures::cherche(n).is_some() => Ok(allures::cherche(n).unwrap()),
            Valeur::Fonction(_) | Valeur::Interne(_) | Valeur::Native(_) | Valeur::Liee(_) | Valeur::Methode(_) | Valeur::Instance(_) => { let mut l = Vec::with_capacity(257); for i in 0..=256 { let y = self.rappelle(v, vec![Valeur::Reel(f64::from(i) / 256.0)])?; l.push(self.nombre(&y)?); } Ok(Allure::Releve(Rc::new(l))) }
            _ => self.faute("Une allure est attendue, par exemple smooth ou linear."),
        }
    }

    /* ---------- suites ---------- */
    /// Toutes les valeurs d'une suite.
    pub fn elements(&mut self, v: &Valeur) -> Res<Vec<Valeur>> {
        Ok(match v {
            Valeur::Liste(l) => l.borrow().clone(),
            Valeur::Tuple(l) => l.to_vec(),
            Valeur::Tableau(t) => { if t.forme.rang() == 0 { return self.faute("On ne peut pas parcourir un nombre."); } (0..t.len()).map(|k| t.element(k)).collect() }
            Valeur::Dict(d) => d.borrow().iter().map(|x| x.0.clone()).collect(),
            Valeur::Ensemble(d) => ordre_ensemble(&d.borrow()),
            Valeur::Texte(s) => { self.pas(s.len() as u64 * 2)?; s.chars().map(|c| texte(c.encode_utf8(&mut [0; 4]))).collect() }
            Valeur::Plage(p) => { let n = p.len(); if n > SUITE_MAX { return self.faute("Cette suite est trop longue."); } self.pas(n as u64)?; (0..n).map(|k| Valeur::Ent(p.rang(k))).collect() }
            Valeur::Objet(i) if !self.a_methode(v, "__iter__") => self.monde.o(*i).enfants.iter().map(|e| Valeur::Objet(*e)).collect(),
            Valeur::Couleur(c) => c.iter().map(|x| Valeur::Reel(f64::from(*x))).collect(),
            Valeur::Iter(_) | Valeur::Instance(_) | Valeur::Classe(_) | Valeur::Objet(_) => { let i = self.parcours(v)?; self.premiers(&i, usize::MAX)? }
            _ => return self.faute(format!("On ne peut pas parcourir {}.", v.genre())),
        })
    }
    /// Au plus `n` valeurs d'une suite.
    pub fn premiers(&mut self, i: &Rc<Iterateur>, n: usize) -> Res<Vec<Valeur>> {
        let mut l = Vec::new();
        while l.len() < n { self.pas(1)?; match self.suivant(i)? { Some(v) => l.push(v), None => break } if l.len() > SUITE_MAX { return self.faute("Cette suite est trop longue, ou ne finit jamais."); } }
        Ok(l)
    }
    /// Prépare le parcours d'une valeur, comme `iter`.
    pub fn parcours(&mut self, v: &Valeur) -> Res<Rc<Iterateur>> {
        Ok(Iterateur::new(match v {
            Valeur::Iter(i) => return Ok(i.clone()),
            Valeur::Liste(_) | Valeur::Tuple(_) => Iter::Suite(v.clone(), 0),
            Valeur::Tableau(t) if t.forme.rang() > 0 => Iter::Suite(v.clone(), 0),
            Valeur::Plage(p) => Iter::Plage(**p, 0),
            Valeur::Instance(i) if i.nuplet().is_none() => {
                if let Some(r) = self.speciale(v, "__iter__", Vec::new())? { if let Valeur::Iter(i) = r { return Ok(i); } if self.a_methode(&r, "__next__") { Iter::Objet(r) } else { return self.parcours(&r); } }
                else if self.a_methode(v, "__next__") { Iter::Objet(v.clone()) }
                else if self.a_methode(v, "__getitem__") { let mut l = Vec::new(); while l.len() < SUITE_MAX { self.pas(1)?; match self.speciale(v, "__getitem__", vec![Valeur::Ent(l.len() as i64)]) { Ok(Some(x)) => l.push(x), Err(e) if &*self.nom_exception(&e) == "IndexError" => break, Err(e) => return Err(e), Ok(None) => break } } Iter::Valeurs(Rc::new(l), 0) }
                else { return self.faute(format!("On ne peut pas parcourir un objet {}.", i.classe.nom)); }
            }
            Valeur::Instance(i) => Iter::Valeurs(Rc::new(i.nuplet().unwrap_or_default()), 0),
            Valeur::Classe(c) => { let l = python::membres(c); if l.is_empty() { return self.faute("On ne peut pas parcourir une classe."); } Iter::Valeurs(Rc::new(l), 0) }
            Valeur::Objet(_) if self.a_methode(v, "__iter__") => { let r = self.speciale(v, "__iter__", Vec::new())?.unwrap_or(Valeur::Rien); return self.parcours(&r); }
            v => Iter::Valeurs(Rc::new(self.elements(v)?), 0),
        }))
    }
    /// La valeur suivante, ou `None` à la fin.
    pub fn suivant(&mut self, i: &Rc<Iterateur>) -> Res<Option<Valeur>> {
        if self.suites >= SUITES_MAX { return self.imbrique(); }
        self.suites += 1;
        let r = self.pioche(i);
        self.suites -= 1;
        r
    }
    fn pioche(&mut self, i: &Rc<Iterateur>) -> Res<Option<Valeur>> {
        {
            let mut e = i.change();
            match &mut *e {
                Iter::Plage(p, k) => { let x = p.rang(*k); let r = if p.pas > 0 { x < p.fin } else { x > p.fin }; if r { *k += 1; return Ok(Some(Valeur::Ent(x))); } return Ok(None); }
                Iter::Suite(v, k) => { let x = match v { Valeur::Liste(l) => l.borrow().get(*k).cloned(), Valeur::Tuple(l) => l.get(*k).cloned(), Valeur::Tableau(t) if *k < t.len() => Some(t.element(*k)), _ => None }; if x.is_some() { *k += 1; } return Ok(x); }
                Iter::Valeurs(l, k) => { let x = l.get(*k).cloned(); *k += 1; return Ok(x); }
                Iter::Fini => return Ok(None),
                Iter::Repete(v, n) => return Ok(match n { Some(0) => None, Some(n) => { *n -= 1; Some(v.clone()) } None => Some(v.clone()) }),
                Iter::Compte(v, pas) => { let r = calcule("+", v, pas); let x = v.clone(); return match r { Ok(r) => { *v = r; Ok(Some(x)) } Err(m) => self.faute(m) }; }
                Iter::Generateur(_) => {}
                _ => {}
            }
        }
        if matches!(&*i.i.borrow(), Iter::Generateur(_)) { return self.reprend(i, Valeur::Rien); }
        let e = i.i.borrow().clone();
        match e {
            Iter::Enumere(j, n) => Ok(match self.suivant(&j)? { Some(v) => { *i.change() = Iter::Enumere(j, n + 1); Some(tuple(vec![Valeur::Ent(n), v])) } None => None }),
            Iter::Zip(l, strict) => {
                let mut r = Vec::with_capacity(l.len());
                for (k, j) in l.iter().enumerate() { match self.suivant(j)? { Some(v) => r.push(v), None => { if strict { let autre = k > 0 || { let mut a = false; for j in &l[1..] { a |= self.suivant(j)?.is_some(); } a }; if autre { return self.faute("zip(strict=True) : ces suites n'ont pas la même longueur."); } } *i.change() = Iter::Fini; return Ok(None); } } }
                if r.is_empty() { return Ok(None); }
                Ok(Some(tuple(r)))
            }
            Iter::Applique(f, l) => { let mut r = Vec::with_capacity(l.len()); for j in &l { match self.suivant(j)? { Some(v) => r.push(v), None => return Ok(None) } } self.rappelle(&f, r).map(Some) }
            Iter::Filtre(f, j, garde) => loop { self.pas(1)?; let Some(v) = self.suivant(&j)? else { return Ok(None) }; let b = if matches!(f, Valeur::Rien) { self.verite(&v)? } else { let r = self.rappelle(&f, vec![v.clone()])?; self.verite(&r)? }; if b == garde { return Ok(Some(v)); } },
            Iter::TantQue(f, j) => { let Some(v) = self.suivant(&j)? else { return Ok(None) }; let r = self.rappelle(&f, vec![v.clone()])?; if self.verite(&r)? { Ok(Some(v)) } else { *i.change() = Iter::Fini; Ok(None) } }
            Iter::Des(f, j, parti) => loop { self.pas(1)?; let Some(v) = self.suivant(&j)? else { return Ok(None) }; if parti { return Ok(Some(v)); } let r = self.rappelle(&f, vec![v.clone()])?; if !self.verite(&r)? { *i.change() = Iter::Des(f, j, true); return Ok(Some(v)); } },
            Iter::Cycle(j, mut l, k) => {
                if let Some(j) = j { if let Some(v) = self.suivant(&j)? { l.push(v.clone()); *i.change() = Iter::Cycle(Some(j), l, 0); return Ok(Some(v)); } }
                if l.is_empty() { return Ok(None); }
                let v = l[k % l.len()].clone();
                *i.change() = Iter::Cycle(None, l, k + 1);
                Ok(Some(v))
            }
            Iter::Chaine(source, mut present) => loop {
                if let Some(j) = &present && let Some(v) = self.suivant(j)? { *i.change() = Iter::Chaine(source, present); return Ok(Some(v)); }
                let Some(v) = self.suivant(&source)? else { *i.change() = Iter::Fini; return Ok(None) };
                present = Some(self.parcours(&v)?);
            },
            Iter::Accumule(j, f, total) => {
                let v = self.suivant(&j)?;
                let r = match (v, total) { (None, _) => return Ok(None), (Some(v), None) => v, (Some(v), Some(t)) => match &f { Some(f) => self.rappelle(f, vec![t, v])?, None => self.opere(B::Plus, &t, &v, false)? } };
                *i.change() = Iter::Accumule(j, f, Some(r.clone()));
                Ok(Some(r))
            }
            Iter::Tranche(j, saute, fin, pas, rang) => {
                if fin.is_some_and(|f| rang.max(saute) >= f) { return Ok(None); }
                let mut k = rang;
                while k < saute { self.pas(1)?; if self.suivant(&j)?.is_none() { return Ok(None); } k += 1; }
                let v = self.suivant(&j)?;
                *i.change() = Iter::Tranche(j, saute + pas, fin, pas, k + 1);
                Ok(v)
            }
            Iter::Appel(f, fin) => { let v = self.rappelle(&f, Vec::new())?; if self.egalite(&v, &fin)? { *i.change() = Iter::Fini; Ok(None) } else { Ok(Some(v)) } }
            Iter::Objet(o) => match self.speciale(&o, "__next__", Vec::new()) { Ok(v) => Ok(v), Err(e) if &*self.nom_exception(&e) == "StopIteration" => Ok(None), Err(e) => Err(e) },
            _ => Ok(None),
        }
    }

    /* ---------- le fichier ---------- */
    pub fn programme(&mut self, l: &[Ins]) -> Res<()> {
        self.prepare_exceptions();
        // Sans classe, le fichier entier est la scène.
        let seul = !l.iter().any(|i| matches!(&i.i, Instr::Classe { corps, .. } if corps.iter().any(|j| matches!(&j.i, Instr::Def(f) if &*f.nom == "construct"))));
        let code = compile::compile(l, &mut self.globales)?;
        self.complete();
        if seul { let k = self.globales.rang(&"self".into()); self.complete(); self.variables[k as usize].pose(Valeur::Scene); }
        self.fichier(code)?;
        let Some(c) = self.jouee.clone() else { return Ok(()) };
        self.monde.espace = c.racine().is_some_and(|n| n.contains("ThreeD"));
        for f in ["__init__", "setup", "construct", "tear_down"] { if f == "setup" { self.monte_decor()?; } if let Some(m) = self.membre(&Valeur::Scene, &c, f)? { self.appelle(&m, Args::default())?; } }
        Ok(())
    }
    fn fichier(&mut self, code: Rc<compile::Code>) -> Res<()> { let f = Rc::new(Cloture { code, captures: Vec::new(), defauts: Vec::new(), attributs: RefCell::default() }); self.execute(&f, None, Args::default(), Rend::Valeur).map(|_| ()) }
    fn complete(&mut self) { while self.variables.len() < self.globales.noms.len() { self.variables.push(Cellule::new(Valeur::Absent)); self.integres.push(None); } }
    /// Valeur d'un nom que l'auteur n'a pas posé : une constante, une fonction, une classe de Manim.
    pub(super) fn integre(&mut self, k: usize) -> Res<Valeur> {
        if let Some(v) = &self.integres[k] { return Ok(v.clone()); }
        let n = self.globales.noms[k].clone();
        let v = self.connu(&n)?;
        if !n.starts_with("FRAME_") { self.integres[k] = Some(v.clone()); }
        Ok(v)
    }
    pub(crate) fn connu(&mut self, n: &Rc<str>) -> Res<Valeur> {
        if let Some(v) = python::cherche(n) { return Ok(v); }
        if let Some(v) = catalogue::constante(n, self.theme, self.cadre) { return Ok(match v { Valeur::Tableau(t) => match t.en_point() { Some(p) => Valeur::Tableau(Tableau::point(p, true)), None => Valeur::Tableau(t) }, v => v }); }
        if let Some(c) = self.exceptions.get(&**n) { return Ok(Valeur::Classe(c.clone())); }
        if let Some(v) = crate::objets::outils::cherche(n) { return Ok(v); }
        if catalogue::est_connu(n) || (n.ends_with("Scene") && n.starts_with(char::is_uppercase)) { return Ok(Valeur::Interne(n.clone())); }
        if catalogue::OFFICIELS.contains(&&**n) { return self.faute(format!("« {n} » existe dans Manim, mais pas encore dans ce moteur.")); }
        self.faute(match catalogue::proche(n) { Some(x) => format!("« {n} » est inconnu. Vouliez-vous dire « {x} » ?"), None => format!("« {n} » est inconnu.") })
    }
    /// Valeur d'une expression écrite hors de la scène, avec les noms de `construct`.
    pub fn evalue_texte(&mut self, s: &str) -> Res<Valeur> {
        let ligne = self.ligne;
        let faux = |_| Erreur::new(ligne, format!("« {s} » n'est pas une valeur."));
        let l = super::syntaxe::lis(&format!("__valeur__ = ({s}\n)\n")).map_err(faux)?;
        let code = compile::compile(&l, &mut self.globales).map_err(faux)?;
        self.complete();
        let marque = journal::marque();
        for (n, v) in self.decor.clone().unwrap_or_default() { if let Some(k) = self.globales.rangs.get(&n) { self.variables[*k as usize].pose(v); } }
        let r = self.fichier(code);
        let k = self.globales.rang(&"__valeur__".into()) as usize;
        let v = self.variables[k].lit();
        journal::defait(marque);
        self.ligne = ligne;
        r.map_err(|e| Erreur::new(ligne, e.message))?;
        Ok(v)
    }
    /// Un nom posé par l'auteur dans `construct`, ou dans le fichier.
    pub fn nom_pose(&self, n: &str) -> Option<Valeur> {
        if let Some((_, v)) = self.decor.iter().flatten().rev().find(|x| &*x.0 == n) { return Some(v.clone()); }
        let v = self.variables.get(*self.globales.rangs.get(n)? as usize)?.lit();
        (!matches!(v, Valeur::Absent)).then_some(v)
    }

    /* ---------- classes de l'auteur ---------- */
    pub(super) fn classe(&mut self, code: &Rc<compile::Code>, parents: Vec<Valeur>, champs: Champs) -> Res<Valeur> {
        let nom = code.nom.clone();
        let (mut siens, mut moteur): (Vec<Rc<Classe>>, Vec<Rc<str>>) = (Vec::new(), Vec::new());
        let ajoute = |n: &Rc<str>, l: &mut Vec<Rc<str>>| if !l.contains(n) { l.push(n.clone()); };
        for p in &parents {
            match p {
                Valeur::Classe(c) => { siens.push(c.clone()); for n in &c.moteur { ajoute(n, &mut moteur); } }
                Valeur::Interne(n) => {
                    // Ces scènes préparent un décor chez Manim ; ici, elles partent d'une page blanche.
                    if n.ends_with("Scene") && !catalogue::SCENES.contains(&&**n) { self.avise(format!("« {n} » se joue ici comme une scène ordinaire : son décor n'est pas dessiné. Scènes reconnues : {}.", catalogue::SCENES.join(", "))); }
                    ajoute(n, &mut moteur);
                }
                Valeur::Native(n) if matches!(n.nom, "object" | "Generic") => {}
                Valeur::Native(n) => return self.faute(format!("Hériter de « {} » n'est pas pris en charge.", n.nom)),
                p => return self.faute(format!("{nom} hérite de {}, qui n'est pas une classe.", p.genre())),
            }
        }
        // Ordre de Python : chaque classe avant ses parents, et les parents dans l'ordre écrit.
        let mut listes: Vec<Vec<Rc<Classe>>> = siens.iter().map(|c| std::iter::once(c.clone()).chain(c.lignee.iter().cloned()).collect()).collect();
        listes.push(siens);
        let mut lignee: Vec<Rc<Classe>> = Vec::new();
        loop {
            listes.retain(|l| !l.is_empty());
            if listes.is_empty() { break; }
            let Some(c) = listes.iter().map(|l| l[0].clone()).find(|c| !listes.iter().any(|l| l[1..].iter().any(|x| Rc::ptr_eq(x, c)))) else { return self.faute(format!("Les parents de {nom} se contredisent dans leur ordre.")) };
            for l in &mut listes { if Rc::ptr_eq(&l[0], &c) { l.remove(0); } }
            lignee.push(c);
        }
        let mut champs = champs;
        // Toujours posée, même vide : une classe n'emprunte pas la description de son parent.
        if champs.lit("__doc__").is_none() { champs.pose("__doc__".into(), code.doc.clone().map_or(Valeur::Rien, Valeur::Texte)); }
        let c = Rc::new(Classe { nom, lignee, moteur, valeurs: RefCell::new(champs), donnees: RefCell::new(None), annonces: code.annonces.clone(), epoque: Cell::new(journal::horloge()) });
        if matches!(c.racine().map(|n| &**n), Some("Enum" | "IntEnum" | "Flag" | "IntFlag" | "StrEnum")) { self.enumere(&c)?; }
        if matches!(c.racine().map(|n| &**n), Some("NamedTuple")) { python::pose_champs(self, &c, false, false, true)?; }
        // Un parent peut préparer chaque classe qui descend de lui.
        if let Some(Valeur::Fonction(g)) = c.lignee.iter().find_map(|p| p.valeurs.borrow().lit("__init_subclass__").cloned()) { self.rappelle(&Valeur::Fonction(g), vec![Valeur::Classe(c.clone())])?; }
        if c.est_scene() && c.cherche("construct").is_some() { if self.jouee.is_some() { self.avise("Ce fichier contient plusieurs scènes : la dernière est jouée."); } self.jouee = Some(c.clone()); }
        Ok(Valeur::Classe(c))
    }
    /// Chaque valeur écrite dans une énumération devient l'un de ses membres.
    fn enumere(&mut self, c: &Rc<Classe>) -> Res<()> {
        let l: Vec<(Rc<str>, Valeur)> = c.valeurs.borrow().iter().filter(|(n, v)| !n.starts_with('_') && !matches!(v, Valeur::Fonction(_) | Valeur::Descripteur(_))).cloned().collect();
        let mut dernier = 0;
        for (n, v) in l {
            let v = if matches!(&v, Valeur::Interne(a) if &**a == "auto") { Valeur::Ent(dernier + 1) } else { v };
            if let Some(k) = v.entier() { dernier = k; }
            let o = Instance::new(c.clone(), Champs::from(vec![("name".into(), Valeur::Texte(n.clone())), ("value".into(), v.clone())]));
            if c.cherche("__init__").is_some() { let a = if let Valeur::Tuple(l) = &v { (**l).clone() } else { vec![v] }; self.speciale(&Valeur::Instance(o.clone()), "__init__", a)?; }
            c.pose(n, Valeur::Instance(o));
        }
        Ok(())
    }
    /// Classe de l'auteur à laquelle appartient une valeur.
    pub fn classe_de(&self, v: &Valeur) -> Option<Rc<Classe>> { match v { Valeur::Instance(i) => Some(i.classe.clone()), Valeur::Objet(i) => self.monde.o(*i).famille.clone(), Valeur::Scene => self.jouee.clone(), Valeur::Classe(c) => Some(c.clone()), _ => None } }
    pub fn a_methode(&self, v: &Valeur, n: &str) -> bool { if let Valeur::Classe(_) = v { return false; } self.classe_de(v).is_some_and(|c| c.cherche(n).is_some()) }
    /// Appelle une méthode spéciale de l'auteur (`__add__`, `__len__`…), s'il l'a écrite.
    pub fn speciale(&mut self, v: &Valeur, n: &str, a: Vec<Valeur>) -> Res<Option<Valeur>> {
        if !matches!(v, Valeur::Instance(_) | Valeur::Objet(_)) { return Ok(None); }
        let Some(c) = self.classe_de(v) else { return Ok(None) };
        match self.membre(v, &c, n)? { Some(f) => self.rappelle(&f, a).map(Some), None => Ok(None) }
    }
    fn dans_classe(&mut self, moi: &Valeur, c: &Rc<Classe>, v: Valeur, n: &str) -> Res<Membre> {
        Ok(match v {
            Valeur::Fonction(g) => if let Valeur::Classe(_) = moi { Membre::Valeur(Valeur::Fonction(g)) } else { Membre::Methode(g, moi.clone()) },
            // Une méthode gardée par « @cache » reçoit l'objet comme les autres.
            Valeur::Methode(ref k) if &*k.1 == "__retient__" && !matches!(moi, Valeur::Classe(_)) => Membre::Valeur(lie(v, moi.clone())),
            Valeur::Descripteur(d) => match &*d {
                Descripteur::Statique(f) => Membre::Valeur(f.clone()),
                Descripteur::DeClasse(Valeur::Fonction(g)) => Membre::Methode(g.clone(), Valeur::Classe(c.clone())),
                Descripteur::DeClasse(f) => Membre::Valeur(f.clone()),
                Descripteur::Propriete { .. } if matches!(moi, Valeur::Classe(_)) => Membre::Valeur(Valeur::Descripteur(d)),
                Descripteur::Propriete { lit, garde, .. } => { let v = self.rappelle(lit, vec![moi.clone()])?; if *garde && let Valeur::Instance(i) = moi { i.pose(n, v.clone()); } Membre::Valeur(v) }
            },
            v => Membre::Valeur(v),
        })
    }
    /// Ce que désigne `n` dans la classe de `moi`, déjà lié à lui.
    pub fn membre(&mut self, moi: &Valeur, c: &Rc<Classe>, n: &str) -> Res<Option<Valeur>> {
        let Some(v) = c.cherche(n) else { return Ok(None) };
        Ok(Some(match self.dans_classe(moi, c, v, n)? { Membre::Methode(g, moi) => lie(Valeur::Fonction(g), moi), Membre::Valeur(v) => v, Membre::Moteur => Valeur::Rien }))
    }
    /// Ce qu'appelle « o.n(…) ».
    pub(super) fn membre_de(&mut self, o: &Valeur, n: &Rc<str>) -> Res<Membre> {
        let c = match o {
            Valeur::Instance(i) => { if let Some(v) = i.lit(n) { return Ok(Membre::Valeur(v)); } i.classe.clone() }
            Valeur::Objet(i) => {
                let famille = self.monde.o(*i).famille.clone();
                if let Some(v) = self.attr(*i, n) && (famille.is_some() || !n.starts_with('_')) { return Ok(Membre::Valeur(v)); }
                match famille { Some(c) => c, None => return Ok(Membre::Moteur) }
            }
            Valeur::Scene => { if let Some(v) = self.monde.attributs.get(n) { return Ok(Membre::Valeur(v.clone())); } match self.jouee.clone() { Some(c) => c, None => return Ok(Membre::Moteur) } }
            Valeur::Super(s) => {
                let Some(c) = self.classe_de(&s.0) else { return Ok(Membre::Moteur) };
                return match c.cherche_apres(&s.1, n) { Some(Valeur::Fonction(g)) => Ok(Membre::Methode(g, s.0.clone())), Some(v) => self.dans_classe(&s.0, &c, v, n), None => Ok(Membre::Moteur) };
            }
            Valeur::Classe(c) => c.clone(),
            _ => return Ok(Membre::Moteur),
        };
        match c.cherche(n) { Some(v) => self.dans_classe(o, &c, v, n), None => Ok(Membre::Moteur) }
    }
    pub(super) fn methode_du_moteur(&mut self, o: &Valeur, n: &Rc<str>, a: Args) -> Res<Valeur> {
        match o {
            _ if &**n == "__dict__.update" => {
                let mut a = a;
                if let Some(v) = a.p.first() { let Valeur::Dict(d) = v else { return self.faute("Un dictionnaire est attendu.") }; let l = d.borrow().paires(); for (k, v) in l { a.n.push((self.chaine(&k)?, v)); } }
                for (k, v) in a.n { if let Valeur::Instance(i) = o { i.pose(&k, v); } else { self.pose_attribut(o, &k, v)?; } }
                Ok(Valeur::Rien)
            }
            Valeur::Objet(i) if &**n == "__init__" => { let r = self.monde.o(*i).famille.as_ref().and_then(|c| c.racine().cloned()); self.fonde(*i, r, a)?; Ok(Valeur::Rien) }
            Valeur::Objet(i) if &**n != "animate" => self.methode(*i, n, a),
            Valeur::Super(s) => { let s = s.clone(); self.parente(&s.0, n, a) }
            Valeur::Dict(_) if !python::DICT.contains(&&**n) => { let f = self.attribut(o, n)?; self.appelle(&f, a) }
            Valeur::Liste(_) | Valeur::Dict(_) | Valeur::Texte(_) | Valeur::Tuple(_) | Valeur::Tableau(_) | Valeur::Ensemble(_) | Valeur::Iter(_) => self.methode_valeur(o, n, a),
            _ => { let f = self.attribut(o, n)?; self.appelle(&f, a) }
        }
    }
    /// L'objet d'une classe, avant son « __init__ ».
    fn objet_nu(&mut self, c: &Rc<Classe>, racine: &Option<Rc<str>>, a: &Args) -> Res<Valeur> {
        Ok(match racine.as_deref() {
            Some("Enum" | "IntEnum" | "Flag" | "IntFlag" | "StrEnum") => { let v = a.p.first().cloned().unwrap_or(Valeur::Rien); return match python::membres(c).into_iter().find(|m| matches!(m, Valeur::Instance(i) if i.lit("value").is_some_and(|x| x.egal(&v)))) { Some(m) => Ok(m), None => self.faute(format!("{} n'a pas de membre de valeur {}.", c.nom, v.repr())) }; }
            Some("BaseException") => Valeur::Instance(Instance::new(c.clone(), Champs::from(vec![("args".into(), tuple(a.p.clone()))]))),
            Some(n) if !catalogue::ANIMATIONS.contains(&n) && n != "NamedTuple" => { let mut o = self.vierge("VMobject", Vec::new()); o.famille = Some(c.clone()); Valeur::Objet(self.monde.ajoute(o)) }
            _ => Valeur::Instance(Instance::new(c.clone(), Champs::default())),
        })
    }
    /// Fabrique un objet d'une classe de l'auteur. Rend aussi le `__init__` qu'il reste à appeler.
    pub(super) fn fabrique(&mut self, c: &Rc<Classe>, a: Args) -> Res<(Valeur, Option<(Rc<Cloture>, Args)>)> {
        if c.est_scene() { return self.faute(format!("La scène « {} » se joue toute seule : ne l'appelez pas.", c.nom)); }
        let racine = c.racine().cloned();
        if c.moteur.iter().any(|n| &**n == "ABC") {
            let marque = |v: &Valeur| matches!(v, Valeur::Fonction(f) if f.attributs.borrow().lit("__isabstractmethod__").is_some());
            let manque = std::iter::once(c).chain(&c.lignee).find_map(|p| p.valeurs.borrow().iter().find(|(n, v)| marque(v) && c.cherche(n).as_ref().is_some_and(marque)).map(|x| x.0.clone()));
            if let Some(n) = manque { return self.leve_nommee("TypeError", format!("{} ne se crée pas : sa méthode « {n} » reste à écrire.", c.nom)); }
        }
        // « __new__ » choisit l'objet ; « __init__ » ne suit que s'il est bien de cette classe.
        let neuf = match c.cherche("__new__") {
            Some(Valeur::Fonction(g)) => { let mut p = vec![Valeur::Classe(c.clone())]; p.extend(a.p.iter().cloned()); let o = self.execute(&g, None, Args { p, n: a.n.clone() }, Rend::Valeur)?; if self.classe_de(&o).is_none_or(|x| !x.descend(c)) { return Ok((o, None)); } Some(o) }
            _ => None,
        };
        let init = c.cherche("__init__");
        let o = if let Some(o) = neuf { o } else { self.objet_nu(c, &racine, &a)? };
        if racine.as_deref().is_some_and(|n| matches!(n, "Enum" | "IntEnum" | "Flag" | "IntFlag" | "StrEnum")) { return Ok((o, None)); }
        if let Some(Valeur::Fonction(g)) = init { return Ok((o, Some((g, a)))); }
        match &o {
            Valeur::Objet(i) => self.fonde(*i, racine, a)?,
            Valeur::Instance(i) if c.donnees().is_some() => python::remplit(self, i, a)?,
            Valeur::Instance(i) => self.fonde_instance(i, a)?,
            _ => {}
        }
        Ok((o, None))
    }
    fn fonde_instance(&mut self, i: &Rc<Instance>, a: Args) -> Res<()> {
        match i.classe.racine().map(|n| &**n) {
            Some("BaseException") => { i.pose("args", tuple(a.p)); Ok(()) }
            Some(n) if catalogue::ANIMATIONS.contains(&n) => { let n: Rc<str> = n.into(); self.fonde_animation(i, &n, a) }
            _ if a.p.is_empty() && a.n.is_empty() => Ok(()),
            _ => self.faute(format!("La classe {} n'a pas de « __init__ » : elle ne prend aucune valeur.", i.classe.nom)),
        }
    }
    /// Construction d'origine : l'objet prend la forme de la classe du moteur, et garde ce qu'il est déjà.
    pub fn fonde(&mut self, i: Id, racine: Option<Rc<str>>, mut a: Args) -> Res<()> {
        let Some(n) = racine else { return if a.p.is_empty() && a.n.is_empty() { Ok(()) } else { self.faute("Cette classe n'a pas de « __init__ » : elle ne prend aucune valeur.") } };
        let v = self.interne(&n, &mut a)?;
        self.reste(&n, &a);
        let j = self.objet(&v).or_else(|_| self.faute(format!("On ne peut pas hériter de {n}.")))?;
        let mut o = self.monde.o(j).clone();
        let moi = self.monde.m(i);
        o.attributs.append(&mut moi.attributs);
        o.famille = moi.famille.take();
        *moi = o;
        Ok(())
    }
    /// `super().f(…)` quand aucun parent écrit par l'auteur n'a cette méthode : celle du moteur.
    fn parente(&mut self, moi: &Valeur, n: &Rc<str>, mut a: Args) -> Res<Valeur> {
        match moi {
            // Les réglages donnés à la scène d'origine restent lisibles par son décor.
            Valeur::Scene if matches!(&**n, "__init__" | "setup" | "construct" | "tear_down") => { for (k, v) in std::mem::take(&mut a.n) { self.retient(&k, v); } Ok(Valeur::Rien) }
            Valeur::Scene => { let r = self.scene(n, &mut a)?; self.reste(n, &a); Ok(r) }
            Valeur::Objet(i) if &**n == "__init__" => { let r = self.monde.o(*i).famille.as_ref().and_then(|c| c.racine().cloned()); self.fonde(*i, r, a)?; Ok(Valeur::Rien) }
            Valeur::Objet(i) => self.methode_moteur(*i, n, a),
            Valeur::Instance(i) => match &**n {
                "__init__" if i.classe.donnees().is_some() => { python::remplit(self, i, a)?; Ok(Valeur::Rien) }
                "__init__" => { self.fonde_instance(i, a)?; Ok(Valeur::Rien) }
                "__repr__" | "__str__" => Ok(texte(moi.repr())),
                "__eq__" => Ok(Valeur::Bool(a.p.first().is_some_and(|b| moi.meme(b)))),
                "__setattr__" if a.p.len() == 2 => { let k = self.chaine(&a.p[0])?; i.pose(&k, a.p.remove(1)); Ok(Valeur::Rien) }
                _ => self.methode_animation(i, n, a),
            },
            Valeur::Classe(_) if &**n == "__init_subclass__" => Ok(Valeur::Rien),
            _ if &**n == "__new__" => { let Some(Valeur::Classe(c)) = a.p.first().cloned() else { return self.faute("__new__ attend une classe.") }; let r = c.racine().cloned(); self.objet_nu(&c, &r, &Args::default()) }
            _ => self.faute(format!("super() n'a pas de méthode « {n} ».")),
        }
    }

    /// Ce que désigne « o.n » pour un objet, une classe de l'auteur, ou `super()`.
    pub fn attribut_auteur(&mut self, o: &Valeur, n: &Rc<str>) -> Res<Valeur> {
        match o {
            Valeur::Instance(i) => {
                if let Some(v) = i.lit(n) { return Ok(v); }
                let c = i.classe.clone();
                if let Some(v) = self.membre(o, &c, n)? { return Ok(v); }
                if let Some(v) = self.attribut_commun(o, n)? { return Ok(v); }
                if c.racine().is_some_and(|r| catalogue::ANIMATIONS.contains(&&**r)) && crate::objets::gestes::METHODES.contains(&&**n) { return Ok(Valeur::Methode(Rc::new((o.clone(), n.clone())))); }
                if let Some(v) = self.speciale(o, "__getattr__", vec![Valeur::Texte(n.clone())])? { return Ok(v); }
                self.faute(format!("« {n} » n'existe pas pour un objet {}.", c.nom))
            }
            Valeur::Classe(c) => {
                if let Some(v) = self.membre(o, c, n)? { return Ok(v); }
                if let Some(v) = self.attribut_commun(o, n)? { return Ok(v); }
                match c.racine() { Some(r) if &**n == "__init__" || crate::objets::methodes::est_methode(n) => Ok(Valeur::Methode(Rc::new((Valeur::Interne(r.clone()), n.clone())))), _ => self.faute(format!("« {n} » n'existe pas pour la classe {}.", c.nom)) }
            }
            _ => match self.membre_de(o, n)? { Membre::Methode(g, moi) => Ok(lie(Valeur::Fonction(g), moi)), Membre::Valeur(v) => Ok(v), Membre::Moteur => Ok(Valeur::Methode(Rc::new((o.clone(), n.clone())))) },
        }
    }

    /* ---------- exceptions ---------- */
    fn prepare_exceptions(&mut self) {
        let l: &[(&'static str, &str)] = &[("BaseException", ""), ("GeneratorExit", "BaseException"), ("KeyboardInterrupt", "BaseException"), ("Exception", "BaseException"), ("ArithmeticError", "Exception"), ("ZeroDivisionError", "ArithmeticError"), ("OverflowError", "ArithmeticError"), ("LookupError", "Exception"), ("IndexError", "LookupError"), ("KeyError", "LookupError"), ("ValueError", "Exception"), ("TypeError", "Exception"), ("AttributeError", "Exception"), ("NameError", "Exception"), ("RuntimeError", "Exception"), ("RecursionError", "RuntimeError"), ("NotImplementedError", "RuntimeError"), ("AssertionError", "Exception"), ("StopIteration", "Exception"), ("ImportError", "Exception"), ("OSError", "Exception"), ("Warning", "Exception"), ("UserWarning", "Warning")];
        for (n, p) in l {
            let lignee = self.exceptions.get(p).map_or(Vec::new(), |p| std::iter::once(p.clone()).chain(p.lignee.iter().cloned()).collect());
            self.exceptions.insert(n, Rc::new(Classe { nom: (*n).into(), lignee, moteur: vec!["BaseException".into()], valeurs: RefCell::default(), donnees: RefCell::new(None), annonces: Vec::new(), epoque: Cell::new(0) }));
        }
    }
    /// Un budget épuisé, ou une fonction absente du moteur, ne se rattrape pas : la scène le croirait sans effet.
    pub(super) fn rattrapable(&self, e: &Erreur) -> bool { self.budget > 0 && (e.levee > 0 || !(e.message.contains("pris en charge") || e.message.contains("pas encore dans ce moteur"))) }
    /// L'attribut demandé n'existe pas : ce que cherchent `hasattr` et `getattr`.
    pub(super) fn sans_attribut(&self, e: &Erreur) -> bool { self.budget > 0 && &*self.nom_exception(e) == "AttributeError" }
    /// Nom Python d'une erreur du moteur.
    pub fn nom_exception(&self, e: &Erreur) -> Rc<str> {
        if e.levee > 0 && e.levee == self.levee.0 && let Valeur::Instance(i) = &self.levee.1 { return i.classe.nom.clone(); }
        let m = &*e.message;
        (if m.starts_with("Division par zéro") { "ZeroDivisionError" } else if m.starts_with("La clé ") { "KeyError" } else if m.starts_with("L'indice ") { "IndexError" } else if m.ends_with("est inconnu.") || m.contains("est inconnu. Vouliez") || m.contains("n'a pas encore de valeur") { "NameError" }
            else if m.contains("n'existe pas pour") || m.starts_with("La scène n'a rien") || m.contains("est demandé à une valeur vide") || m.starts_with("Rien n'est sauvegardé") { "AttributeError" } else if m.starts_with("Cette suite est finie") { "StopIteration" } else if m.starts_with("La bibliothèque « ") { "ImportError" } else if m.starts_with("Une fonction s'appelle elle-même") || m == profond::TROP_IMBRIQUE { "RecursionError" }
            else if m.starts_with("Ce nombre n'est pas défini") || m.contains("n'est pas un entier") || m.contains("n'est pas un nombre") || m.contains("noms pour") || m.starts_with("Cette valeur n'est pas dans") || m.contains("est vide") || m.contains("est ambiguë") || m.contains("n'a pas de membre de valeur") || m.contains("formes compatibles") || m.contains("Tailles incompatibles") || m.contains("même taille") { "ValueError" }
            else if m.contains("ne s'applique pas à") || m.starts_with("On ne peut pas") || m.starts_with("Il manque") || m.contains("est attendu") || m.contains("ne sert pas de clé") { "TypeError" } else { "Exception" }).into()
    }
    pub(super) fn exception_de(&mut self, e: Erreur) -> Valeur {
        profond::travaille(25);
        if e.levee > 0 && e.levee == self.levee.0 { return std::mem::replace(&mut self.levee.1, Valeur::Rien); }
        let n = self.nom_exception(&e);
        let c = self.exceptions[&*n].clone();
        let args = if &*n == "StopIteration" { Vec::new() } else { vec![texte(&e.message)] };
        Valeur::Instance(Instance::new(c, Champs::from(vec![("args".into(), tuple(args)), ("__ligne".into(), Valeur::Ent(e.ligne as i64)), ("__message".into(), texte(&e.message))])))
    }
    pub(super) fn exception_est(&mut self, e: &Valeur, g: &Valeur) -> Res<bool> {
        let Valeur::Instance(i) = e else { return Ok(false) };
        match g {
            // Une erreur du moteur sans nom précis se laisse prendre par les noms les plus courants.
            Valeur::Classe(c) => Ok(i.classe.descend(c) || (&*i.classe.nom == "Exception" && i.lit("__message").is_some() && matches!(&*c.nom, "ValueError" | "TypeError" | "AttributeError" | "RuntimeError"))),
            Valeur::Tuple(l) => { for g in l.iter() { if self.exception_est(e, g)? { return Ok(true); } } Ok(false) }
            _ => self.faute("« except » attend un genre d'exception, par exemple ValueError."),
        }
    }
    pub(super) fn leve<T>(&mut self, v: Valeur) -> Res<T> {
        let v = if let Valeur::Classe(_) = v { self.appelle(&v, Args::default())? } else { v };
        let Valeur::Instance(i) = &v else { return self.faute("« raise » attend une exception, par exemple ValueError(\"…\").") };
        if !i.classe.descend_de("BaseException") { return self.faute("« raise » attend une exception, par exemple ValueError(\"…\")."); }
        let (ligne, message) = match (i.lit("__ligne"), i.lit("__message")) { (Some(Valeur::Ent(l)), Some(Valeur::Texte(m))) => (l as usize, m.to_string()), _ => { let s = self.ecrit(&v)?; (self.ligne, if s.is_empty() { i.classe.nom.to_string() } else { format!("{} : {s}", i.classe.nom) }) } };
        self.levee = (self.levee.0 + 1, v);
        Err(Erreur { ligne, message, levee: self.levee.0 })
    }
    /// La fin d'une suite. Ce qu'un générateur a rendu en finissant voyage avec l'exception, comme en Python.
    pub(super) fn suite_finie<T>(&mut self, produit: bool) -> Res<T> {
        let v = if produit { std::mem::replace(&mut self.rendu, Valeur::Rien) } else { Valeur::Rien };
        if matches!(v, Valeur::Rien) { return self.faute("Cette suite est finie."); }
        let c = Valeur::Classe(self.exceptions["StopIteration"].clone());
        let e = self.rappelle(&c, vec![v])?;
        self.leve(e)
    }
    pub(super) fn exception_nommee(&mut self, n: &'static str) -> Res<Valeur> { let c = Valeur::Classe(self.exceptions[n].clone()); self.rappelle(&c, Vec::new()) }
    pub(super) fn leve_nommee<T>(&mut self, n: &'static str, m: String) -> Res<T> { let c = Valeur::Classe(self.exceptions[n].clone()); let v = self.rappelle(&c, vec![texte(m)])?; self.leve(v) }
    pub(super) fn entre_dans(&mut self, c: &Valeur) -> Res<Valeur> {
        match c {
            Valeur::Module(_) => Ok(Valeur::Rien),
            Valeur::Iter(i) => Ok(self.suivant(i)?.unwrap_or(Valeur::Rien)),
            _ => match self.speciale(c, "__enter__", Vec::new())? { Some(v) => Ok(v), None => self.faute(format!("« with » attend un objet qui a __enter__ et __exit__, pas {}.", c.genre())) },
        }
    }
    pub(super) fn sort_de(&mut self, c: &Valeur, e: &Valeur) -> Res<bool> {
        match c {
            Valeur::Module(_) => Ok(false),
            Valeur::Iter(i) if matches!(e, Valeur::Rien) => { self.suivant(i)?; Ok(false) }
            // Le générateur d'un « @contextmanager » voit l'exception à son « yield » ; s'il la garde, elle s'arrête là.
            Valeur::Iter(i) => { self.jette_dans(i, e.clone())?; Ok(true) }
            _ => { let g = match e { Valeur::Instance(i) => Valeur::Classe(i.classe.clone()), _ => Valeur::Rien }; match self.speciale(c, "__exit__", vec![g, e.clone(), Valeur::Rien])? { Some(v) => self.verite(&v), None => Ok(false) } }
        }
    }

    /* ---------- calculs et comparaisons ---------- */
    pub fn verite(&mut self, v: &Valeur) -> Res<bool> {
        Ok(match v {
            Valeur::Bool(b) => *b,
            Valeur::Tableau(t) if t.forme.nb() > 1 => return self.faute("La vérité d'un tableau de plusieurs nombres est ambiguë : écrivez .any() ou .all()."),
            Valeur::Instance(i) => { if let Some(r) = self.speciale(v, "__bool__", Vec::new())? { return self.verite(&r); } if let Some(r) = self.speciale(v, "__len__", Vec::new())? { return Ok(r.vrai()); } i.nuplet().is_none_or(|l| !l.is_empty()) }
            // Comme dans Manim, un groupe vide est faux.
            Valeur::Objet(i) => { let o = self.monde.o(*i); !(o.classe == "VGroup" && o.enfants.is_empty() && o.points.is_empty()) }
            v => v.vrai(),
        })
    }
    pub fn egalite(&mut self, a: &Valeur, b: &Valeur) -> Res<bool> {
        if self.a_methode(a, "__eq__") && let Some(r) = self.speciale(a, "__eq__", vec![b.clone()])? { return self.verite(&r); }
        if !matches!(a, Valeur::Instance(_)) && self.a_methode(b, "__eq__") && let Some(r) = self.speciale(b, "__eq__", vec![a.clone()])? { return self.verite(&r); }
        let suite = |v: &Valeur| match v { Valeur::Liste(l) => Some(l.borrow().clone()), Valeur::Tuple(l) => Some(l.to_vec()), _ => None };
        if std::mem::discriminant(a) == std::mem::discriminant(b) && let (Some(x), Some(y)) = (suite(a), suite(b)) && x.iter().any(|v| matches!(v, Valeur::Instance(_))) {
            if x.len() != y.len() { return Ok(false); }
            return match profond::descend(|| -> Res<bool> { for (p, q) in x.iter().zip(&y) { if !p.meme(q) && !self.egalite(p, q)? { return Ok(false); } } Ok(true) }) { Some(r) => r, None => self.imbrique() };
        }
        let r = a.egal(b);
        if !r && profond::deborde() { return self.imbrique(); }
        Ok(r)
    }
    pub(super) fn imbrique<T>(&self) -> Res<T> { profond::deborde(); self.faute(profond::TROP_IMBRIQUE) }
    pub fn contient(&mut self, l: &Valeur, x: &Valeur) -> Res<bool> {
        match (l, x) {
            (Valeur::Texte(l), Valeur::Texte(x)) => { self.pas(l.len() as u64 / 8)?; return Ok(l.contains(&**x)); }
            (Valeur::Dict(d) | Valeur::Ensemble(d), x) => { let x = self.cle(x.clone(), d)?; return Ok(d.borrow().cherche(&x).is_some()); }
            (Valeur::Plage(p), Valeur::Ent(x)) => return Ok(p.contient(*x)),
            _ => {}
        }
        if let Some(r) = self.speciale(l, "__contains__", vec![x.clone()])? { return self.verite(&r); }
        for (k, y) in self.elements(l)?.into_iter().enumerate() { if k % 64 == 63 { self.pas(64)?; } if y.meme(x) || self.egalite(&y, x)? { return Ok(true); } }
        Ok(false)
    }
    pub(super) fn compare(&mut self, c: C, x: &Valeur, y: &Valeur) -> Res<Valeur> {
        let op = match c {
            C::Est => return Ok(Valeur::Bool(x.meme(y))),
            C::NEstPas => return Ok(Valeur::Bool(!x.meme(y))),
            C::Dans | C::HorsDe => return Ok(Valeur::Bool(self.contient(y, x)? == (c == C::Dans))),
            C::Egal => "==", C::Different => "!=", C::Inf => "<", C::Sup => ">", C::InfEgal => "<=", C::SupEgal => ">=",
        };
        let large = |v: &Valeur| matches!(v, Valeur::Tableau(t) if t.forme.rang() > 0);
        if (large(x) || large(y)) && let (Some(a), Some(b)) = (tableau::tableau(x), tableau::tableau(y)) {
            return match tableau::applique(op, &a, &b) { Ok(t) => Ok(Valeur::Tableau(t)), Err(_) if matches!(c, C::Egal | C::Different) => Ok(Valeur::Bool(c == C::Different)), Err(m) => self.faute(m) };
        }
        if matches!(c, C::Egal | C::Different) {
            if c == C::Different && let Some(r) = self.speciale(x, "__ne__", vec![y.clone()])? { return Ok(r); }
            if c == C::Egal && self.a_methode(x, "__eq__") && let Some(r) = self.speciale(x, "__eq__", vec![y.clone()])? { return Ok(r); }
            return Ok(Valeur::Bool(self.egalite(x, y)? == (c == C::Egal)));
        }
        let (m, inverse) = match c { C::Inf => ("__lt__", "__gt__"), C::Sup => ("__gt__", "__lt__"), C::InfEgal => ("__le__", "__ge__"), _ => ("__ge__", "__le__") };
        if let Some(r) = self.speciale(x, m, vec![y.clone()])? { return Ok(r); }
        if let Some(r) = self.speciale(y, inverse, vec![x.clone()])? { return Ok(r); }
        if let (Valeur::Ensemble(a), Valeur::Ensemble(b)) = (x, y) {
            let (a, b) = (a.borrow(), b.borrow());
            let dans = |a: &Table, b: &Table| a.iter().all(|k| b.cherche(&k.0).is_some());
            return Ok(Valeur::Bool(match c { C::Inf => a.len() < b.len() && dans(&a, &b), C::InfEgal => dans(&a, &b), C::Sup => b.len() < a.len() && dans(&b, &a), _ => dans(&b, &a) }));
        }
        match self.ordre(x, y)? { None => Ok(Valeur::Bool(false)), Some(o) => Ok(Valeur::Bool(match c { C::Inf => o.is_lt(), C::Sup => o.is_gt(), C::InfEgal => o.is_le(), _ => o.is_ge() })) }
    }
    /// Ordre de deux valeurs ; `None` pour un nombre indéfini.
    pub fn ordre(&mut self, x: &Valeur, y: &Valeur) -> Res<Option<std::cmp::Ordering>> {
        use std::cmp::Ordering::{Equal, Greater, Less};
        if let Some(r) = self.speciale(x, "__lt__", vec![y.clone()])? { if self.verite(&r)? { return Ok(Some(Less)); } let r = self.speciale(y, "__lt__", vec![x.clone()])?; return Ok(Some(if r.is_some_and(|r| r.vrai()) { Greater } else { Equal })); }
        if let (Valeur::Tuple(a), Valeur::Tuple(b)) = (x, y) { for (p, q) in a.iter().zip(b.iter()) { if !self.egalite(p, q)? { return self.ordre(p, q); } } return Ok(Some(a.len().cmp(&b.len()))); }
        match x.compare(y) { Some(o) => Ok(Some(o)), None if x.nombre().is_some() && y.nombre().is_some() => Ok(None), None if profond::deborde() => self.imbrique(), None => self.faute(format!("On ne peut pas comparer {} et {}.", x.genre(), y.genre())) }
    }
    pub fn opere(&mut self, b: B, x: &Valeur, y: &Valeur, sur_place: bool) -> Res<Valeur> {
        // « int | float », « Dot | None » : plusieurs types admis.
        if b == B::Ou && matches!(x, Valeur::Native(_) | Valeur::Interne(_) | Valeur::Classe(_) | Valeur::Tuple(_)) && matches!(y, Valeur::Native(_) | Valeur::Interne(_) | Valeur::Classe(_) | Valeur::Rien) { return Ok(tuple(if let Valeur::Tuple(l) = x { l.iter().cloned().chain([y.clone()]).collect() } else { vec![x.clone(), y.clone()] })); }
        let siens = |v: &Valeur| matches!(v, Valeur::Instance(_) | Valeur::Objet(_));
        if siens(x) || siens(y) {
            let [m, r, i] = b.methodes();
            let refuse = |v: &Valeur| matches!(v, Valeur::Interne(n) if &**n == "NotImplemented");
            if sur_place && let Some(v) = self.speciale(x, i, vec![y.clone()])? && !refuse(&v) { return Ok(v); }
            if let Some(v) = self.speciale(x, m, vec![y.clone()])? && !refuse(&v) { return Ok(v); }
            if let Some(v) = self.speciale(y, r, vec![x.clone()])? && !refuse(&v) { return Ok(v); }
            if let Some(v) = self.opere_objet(b, x, y, sur_place)? { return Ok(v); }
            if let Valeur::Instance(i) = x && let Some(l) = i.nuplet() { return self.opere(b, &tuple(l), y, false); }
        }
        if sur_place {
            match x {
                Valeur::Liste(l) if b == B::Plus => { let e = self.elements(y)?; self.pas(e.len() as u64)?; l.borrow_mut().extend(e); return Ok(x.clone()); }
                Valeur::Ensemble(_) | Valeur::Dict(_) if b == B::Ou => { let e = match y { Valeur::Dict(d) | Valeur::Ensemble(d) => d.borrow().paires(), _ => return self.faute(format!("« |= » ne s'applique pas à {}.", y.genre())) }; if let Valeur::Ensemble(d) | Valeur::Dict(d) = x { let mut d = d.borrow_mut(); for (k, v) in e { d.pose(k, v); } } return Ok(x.clone()); }
                Valeur::Tableau(t) if !t.fige && b != B::Matrice => {
                    let r = calcule(b.nom(), x, y).or_else(|m| self.faute(m))?;
                    let Valeur::Tableau(r) = &r else { return Ok(r) };
                    if r.forme != t.forme { return self.faute(format!("Le résultat, de forme {}, n'entre plus dans le tableau {}.", r.forme.montre(), t.forme.montre())); }
                    if r.genre > t.genre { return self.faute("Ce tableau est fait d'entiers : écrivez ses nombres avec une virgule (np.array([1.0, …])) pour y ajouter des réels."); }
                    tableau::note(t);
                    t.pose(None, &Valeur::Tableau(r.clone())).or_else(|m| self.faute(m))?;
                    return Ok(x.clone());
                }
                _ => {}
            }
        }
        if let Valeur::Tableau(t) = x { self.pas(t.forme.nb() as u64 / 8)?; }
        calcule(b.nom(), x, y).or_else(|m| self.faute(m))
    }
    /// Opérateurs de Manim : `groupe += objet`, `compteur += 1`, `axes @ (x, y)`.
    fn opere_objet(&mut self, b: B, x: &Valeur, y: &Valeur, sur_place: bool) -> Res<Option<Valeur>> {
        if let Valeur::Objet(i) = x {
            let i = *i;
            if sur_place && self.monde.o(i).classe == "ValueTracker" { let v = calcule(b.nom(), &Valeur::Reel(self.monde.o(i).valeur), y).or_else(|m| self.faute(m))?; self.methode(i, "set_value", Args::place(vec![v]))?; return Ok(Some(x.clone())); }
            match b {
                B::Plus if sur_place => { self.methode(i, "add", Args::place(vec![y.clone()]))?; return Ok(Some(x.clone())); }
                B::Moins if sur_place => { self.methode(i, "remove", Args::place(vec![y.clone()]))?; return Ok(Some(x.clone())); }
                B::Plus if let Valeur::Objet(j) = y => { let mut l = if self.monde.o(i).classe == "VGroup" { self.monde.o(i).enfants.clone() } else { vec![i] }; l.push(*j); return Ok(Some(Valeur::Objet(self.groupe(l)))); }
                B::Matrice if matches!(self.monde.o(i).donnees, Donnees::Reperes(_)) => { let p = self.point(y)?; return Ok(Some(super::valeurs::point(self.monde.c2p(i, p)))); }
                B::Matrice if matches!(self.monde.o(i).donnees, Donnees::Graduee(_)) => { let t = self.nombre(y)?; return Ok(Some(super::valeurs::point(self.monde.n2p(i, t)))); }
                _ => {}
            }
        }
        if let (B::Matrice, Valeur::Objet(i)) = (b, y) && matches!(self.monde.o(*i).donnees, Donnees::Reperes(_)) { let p = self.point(x)?; let c = self.monde.p2c(*i, p); return Ok(Some(vecteur(c[..2].to_vec()))); }
        Ok(None)
    }
    pub(super) fn oppose(&mut self, x: &Valeur) -> Res<Valeur> {
        if let Some(v) = self.speciale(x, "__neg__", Vec::new())? { return Ok(v); }
        match x { Valeur::Complexe(a, b) => Ok(Valeur::Complexe(-a, -b)), Valeur::Tableau(_) | Valeur::Exact(_) => calcule("*", x, &Valeur::Ent(-1)).or_else(|m| self.faute(m)), x if x.nombre().is_some() => calcule("-", &Valeur::Ent(0), x).or_else(|m| self.faute(m)), _ => self.faute(format!("« - » ne s'applique pas à {}.", x.genre())) }
    }
    pub(super) fn inverse(&mut self, x: &Valeur) -> Res<Valeur> {
        if let Some(v) = self.speciale(x, "__invert__", Vec::new())? { return Ok(v); }
        match x { Valeur::Tableau(t) if t.genre == tableau::Type::Bool => calcule("^", x, &Valeur::Bool(true)).or_else(|m| self.faute(m)), Valeur::Tableau(_) => { let y = self.oppose(x)?; calcule("-", &y, &Valeur::Ent(1)).or_else(|m| self.faute(m)) } x => match x.entier() { Some(n) => Ok(Valeur::Ent(!n)), None => self.faute(format!("« ~ » ne s'applique pas à {}.", x.genre())) } }
    }
    /// Clé sous laquelle ranger `k`. Un objet de l'auteur qui a `__eq__` retrouve celle qui lui est égale.
    pub fn cle(&mut self, k: Valeur, d: &Rc<super::dico::Dico>) -> Res<Valeur> {
        if let Valeur::Tuple(l) = &k { super::profond::travaille(l.len() / 2); }
        if !k.est_cle() { return self.cle_refusee(&k); }
        if let Valeur::Instance(i) = &k && i.classe.cherche("__eq__").is_some() {
            let l: Vec<Valeur> = d.borrow().iter().filter(|x| matches!(x.0, Valeur::Instance(_))).map(|x| x.0.clone()).collect();
            for x in l { if x.meme(&k) || self.egalite(&k, &x)? { return Ok(x); } }
        }
        Ok(k)
    }
    pub(super) fn cle_refusee<T>(&self, k: &Valeur) -> Res<T> { self.faute(format!("Cette valeur peut changer : {} ne sert pas de clé. Employez un tuple.", k.genre())) }

    /* ---------- indices ---------- */
    pub fn rang(&self, k: &Valeur, n: usize) -> Res<usize> {
        let i = self.entier(k)?;
        let j = if i < 0 { i + n as i64 } else { i };
        if j < 0 || j >= n as i64 { return self.faute(format!("L'indice {i} n'existe pas : il y a {n} élément{}.", if n > 1 { "s" } else { "" })); }
        Ok(j as usize)
    }
    fn tranche(&self, t: &[Option<i64>; 3], n: usize) -> Res<Vec<usize>> { let (d, k, p) = tableau::tranche(t, n).or_else(|m| self.faute(m))?; Ok((0..k as i64).map(|j| (d as i64 + j * p) as usize).collect()) }
    pub fn indice(&mut self, o: &Valeur, k: &Valeur) -> Res<Valeur> {
        match (o, k) {
            (Valeur::Tableau(t), k) => return t.indice(k).or_else(|m| self.faute(m)),
            (Valeur::Dict(d), k) => {
                let propre;
                let k = if let Valeur::Instance(_) = k { propre = self.cle(k.clone(), d)?; &propre } else { if !k.est_cle() { return self.cle_refusee(k); } k };
                if let Some(v) = d.borrow().lit(k) { return Ok(v.clone()); }
                let Some(f) = &d.defaut else { return self.faute(format!("La clé « {} » n'existe pas.", k.montre())) };
                let v = if matches!(f, Valeur::Interne(n) if &**n == "Counter") { return Ok(Valeur::Ent(0)) } else { self.rappelle(f, Vec::new())? };
                d.borrow_mut().pose(k.clone(), v.clone());
                return Ok(v);
            }
            (Valeur::Liste(l), Valeur::Tranche(t)) => { let l = l.borrow(); return Ok(liste(self.tranche(t, l.len())?.into_iter().map(|i| l[i].clone()).collect())); }
            (Valeur::Liste(l), k) => { let l = l.borrow(); return Ok(l[self.rang(k, l.len())?].clone()); }
            (Valeur::Tuple(l), Valeur::Tranche(t)) => return Ok(tuple(self.tranche(t, l.len())?.into_iter().map(|i| l[i].clone()).collect())),
            (Valeur::Tuple(l), k) => return Ok(l[self.rang(k, l.len())?].clone()),
            (Valeur::Texte(s), Valeur::Tranche(t)) => { let c: Vec<char> = s.chars().collect(); return Ok(texte(self.tranche(t, c.len())?.into_iter().map(|i| c[i]).collect::<String>())); }
            (Valeur::Texte(s), k) => { self.pas(s.len() as u64 / 4)?; let n = s.chars().count(); let i = self.rang(k, n)?; return Ok(texte(s.chars().nth(i).map_or(String::new(), |c| c.to_string()))); }
            (Valeur::Plage(p), Valeur::Tranche(t)) => { let (d, n, pas) = tableau::tranche(t, p.len()).or_else(|m| self.faute(m))?; let debut = p.rang(d); let pas = p.pas * pas; return Ok(Valeur::Plage(Rc::new(super::valeurs::Plage { debut, fin: debut + pas * n as i64, pas }))); }
            (Valeur::Plage(p), k) => return Ok(Valeur::Ent(p.rang(self.rang(k, p.len())?))),
            (Valeur::Module("config"), Valeur::Texte(n)) => return self.attribut(o, n),
            // « LineJointType["ROUND"] », « XKCD["AZURE"] ».
            (Valeur::Module(m), Valeur::Texte(n)) if let Some(v) = crate::objets::outils::module(m, n) => return Ok(v),
            (Valeur::Native(f), k) if matches!(f.nom, "mgrid" | "ogrid" | "r_" | "c_") => return super::numpy_plus::par_tranches(self, f.nom, k),
            // « list[int] », « Color["ROUGE"] ».
            (Valeur::Native(_) | Valeur::Interne(_), _) => return Ok(o.clone()),
            (Valeur::Classe(c), Valeur::Texte(n)) => return match c.cherche(n) { Some(v @ Valeur::Instance(_)) => Ok(v), _ => self.faute(format!("La clé « {n} » n'existe pas.")) },
            (Valeur::Instance(i), k) => { if let Some(v) = self.speciale(o, "__getitem__", vec![k.clone()])? { return Ok(v); } if let Some(l) = i.nuplet() { return self.indice(&tuple(l), k); } return self.faute(format!("On ne peut pas prendre un élément d'un objet {}.", i.classe.nom)); }
            (Valeur::Objet(i), k) => {
                if let Some(v) = self.speciale(o, "__getitem__", vec![k.clone()])? { return Ok(v); }
                let c = self.monde.o(*i).classe;
                // « graphe[1] » désigne le sommet 1, pas le deuxième objet ; un VDict se lit par ses clés.
                if c == "Graph" { let d = self.attribut(o, &"vertices".into())?; return self.indice(&d, k); }
                if c == "VDict" && let Some(d) = self.attr(*i, "submob_dict") { return self.indice(&d, k); }
                let l = self.monde.o(*i).enfants.clone();
                if let Valeur::Tranche(t) = k { let e = self.tranche(t, l.len())?.into_iter().map(|i| l[i]).collect(); return Ok(Valeur::Objet(self.groupe(e))); }
                if let Valeur::Tuple(t) = k { let mut v = o.clone(); for k in t.iter() { v = self.indice(&v, k)?; } return Ok(v); }
                return Ok(Valeur::Objet(l[self.rang(k, l.len())?]));
            }
            _ => {}
        }
        self.faute(format!("On ne peut pas prendre un élément {}.", de(if let Valeur::Rien = o { "une valeur vide (None)" } else { o.genre() })))
    }
    pub(super) fn pose_indice(&mut self, o: &Valeur, k: Valeur, v: Valeur) -> Res<()> {
        match o {
            Valeur::Liste(l) => {
                if let Valeur::Tranche(t) = &k {
                    let e = self.elements(&v)?;
                    let n = l.borrow().len();
                    let r = self.tranche(t, n)?;
                    if t[2].unwrap_or(1) == 1 { let d = t[0].map_or(0, |x| if x < 0 { x + n as i64 } else { x }).clamp(0, n as i64) as usize; let _anciens: Vec<Valeur> = l.borrow_mut().splice(d..d + r.len(), e).collect(); }
                    else { if e.len() != r.len() { return self.faute(format!("Cette tranche a {} places pour {} valeurs.", r.len(), e.len())); } let mut l = l.borrow_mut(); for (i, x) in r.into_iter().zip(e) { l[i] = x; } }
                    return Ok(());
                }
                let n = l.borrow().len();
                let i = self.rang(&k, n)?;
                let _ancien = std::mem::replace(&mut l.borrow_mut()[i], v);
            }
            Valeur::Dict(d) => { let k = self.cle(k, d)?; d.borrow_mut().pose(k, v); }
            Valeur::Tableau(t) => {
                if t.fige { return self.faute("Une constante de Manim ne se modifie pas : copiez-la avec .copy()."); }
                tableau::note(t);
                if t.pose(Some(&k), &v).or_else(|m| self.faute(m))? { self.avise("Ce tableau est fait d'entiers : la partie décimale est perdue. Écrivez ses nombres avec une virgule."); }
            }
            Valeur::Objet(i) if !self.a_methode(o, "__setitem__") => {
                let i = *i;
                let j = self.objet(&v)?;
                if self.monde.o(i).classe == "VDict" && let Some(Valeur::Dict(d)) = self.attr(i, "submob_dict") { if let Some(Valeur::Objet(a)) = d.borrow().lit(&k).cloned() { self.monde.m(i).enfants.retain(|e| *e != a); } let mut t = d.borrow().clone(); t.pose(k, v); self.pose_attribut_de(i, "submob_dict", Valeur::Dict(super::dico::Dico::new(t))); self.monde.m(i).enfants.push(j); return Ok(()); }
                let r = self.rang(&k, self.monde.o(i).enfants.len())?;
                self.monde.m(i).enfants[r] = j;
            }
            _ => if self.speciale(o, "__setitem__", vec![k, v])?.is_none() { return self.faute(format!("On ne peut pas modifier un élément {}.", de(o.genre()))); },
        }
        Ok(())
    }
    pub(super) fn efface_indice(&mut self, o: &Valeur, k: &Valeur) -> Res<()> {
        match o {
            Valeur::Liste(l) => { let n = l.borrow().len(); let r = if let Valeur::Tranche(t) = k { self.tranche(t, n)? } else { vec![self.rang(k, n)?] }; let mut i = 0; l.borrow_mut().retain(|_| { i += 1; !r.contains(&(i - 1)) }); }
            Valeur::Dict(d) => { let r = d.borrow_mut().retire(k); if r.is_none() { return self.faute(format!("La clé « {} » n'existe pas.", k.montre())); } }
            _ => if self.speciale(o, "__delitem__", vec![k.clone()])?.is_none() { return self.faute(format!("On ne peut pas supprimer un élément {}.", de(o.genre()))); },
        }
        Ok(())
    }
    pub(super) fn efface_attribut(&mut self, o: &Valeur, n: &Rc<str>) -> Res<()> {
        let ote = match o { Valeur::Instance(i) => i.change().retire(n).is_some(), Valeur::Scene => Rc::make_mut(&mut self.monde.attributs).remove(n).is_some(), Valeur::Objet(i) => { let l = &mut self.monde.m(*i).attributs; let k = l.len(); l.retain(|x| x.0 != *n); l.len() < k } _ => false };
        if ote { Ok(()) } else { self.faute(format!("« {n} » n'existe pas pour {}.", o.genre())) }
    }

    /* ---------- écriture ---------- */
    fn ecris(&mut self, v: &Valeur, repr: bool) -> Res<String> {
        v.ecris(repr, &mut |v, repr| {
            if !matches!(v, Valeur::Instance(_) | Valeur::Objet(_)) { return Ok(None); }
            for n in if repr { &["__repr__"][..] } else { &["__str__", "__repr__"] } { if let Some(r) = self.speciale(v, n, Vec::new())? { return self.chaine(&r).map(|s| Some(s.to_string())); } }
            let Valeur::Objet(i) = v else { return Ok(None) };
            let o = self.monde.o(*i);
            if let Some(c) = &o.famille { return Ok(Some(c.nom.to_string())); }
            Ok(Some(if o.classe == "VGroup" { format!("VGroup({})", o.enfants.iter().take(20).map(|e| self.monde.o(*e).classe).collect::<Vec<_>>().join(", ")) } else { o.classe.into() }))
        })
    }
    /// Comme `str(v)`.
    pub fn ecrit(&mut self, v: &Valeur) -> Res<String> { match v { Valeur::Texte(s) => Ok(s.to_string()), v => self.ecris(v, false) } }
    /// Comme `repr(v)`.
    pub fn represente(&mut self, v: &Valeur) -> Res<String> { self.ecris(v, true) }

    /* ---------- appels ---------- */
    pub fn rappelle(&mut self, f: &Valeur, args: Vec<Valeur>) -> Res<Valeur> { self.appelle(f, Args::place(args)) }
    pub fn appelle(&mut self, f: &Valeur, mut a: Args) -> Res<Valeur> {
        self.pas(5)?;
        match f {
            Valeur::Fonction(c) => self.execute(&c.clone(), None, a, Rend::Valeur),
            Valeur::Native(n) => { let ligne = self.ligne; let r = (n.f)(self, &mut a)?; self.ligne = ligne; self.reste(n.nom, &a); Ok(r) }
            Valeur::Interne(n) => { let ligne = self.ligne; let r = self.interne(&n.clone(), &mut a)?; self.ligne = ligne; self.reste(n, &a); Ok(r) }
            Valeur::Allure(x) => { let t = a.prend("t").unwrap_or(Valeur::Rien); if let Valeur::Tableau(t) = &t { return Ok(Valeur::Tableau(Tableau::new(t.forme, tableau::Type::Reel, t.nombres().into_iter().map(|t| x.a(t)).collect()))); } Ok(Valeur::Reel(x.a(self.nombre(&t)?))) }
            Valeur::Liee(l) => { let l = l.clone(); let mut p = l.1.clone(); p.append(&mut a.p); for (n, v) in &l.2 { if !a.n.iter().any(|x| x.0 == *n) { a.n.push((n.clone(), v.clone())); } } a.p = p; self.appelle(&l.0, a) }
            Valeur::Methode(m) => {
                let (o, n) = &**m;
                match o {
                    Valeur::Scene => { let r = self.scene(n, &mut a)?; self.reste(n, &a); Ok(r) }
                    Valeur::Objet(i) => self.methode(*i, n, a),
                    // « .animate(run_time=2) » règle l'animation ; les méthodes suivantes agissent sur la cible.
                    Valeur::Animateur(x) => { self.methode(x.cible, n, a)?; Ok(Valeur::Animateur(x.clone())) }
                    Valeur::Super(s) => { let s = s.clone(); self.parente(&s.0, n, a) }
                    Valeur::Instance(i) => self.methode_animation(&i.clone(), n, a),
                    // « VGroup.__init__(self, …) », l'ancienne écriture de super().
                    Valeur::Interne(c) if &**n == "__init__" && !a.p.is_empty() => { let moi = a.p.remove(0); if let Valeur::Objet(i) = moi { self.fonde(i, Some(c.clone()), a)?; Ok(Valeur::Rien) } else { self.parente(&moi, n, a) } }
                    Valeur::Interne(_) if matches!(&**n, "set_default" | "from_three_points" | "shift_func" | "scale_func") => self.methode_valeur(o, n, a),
                    Valeur::Interne(c) if !a.p.is_empty() && !catalogue::SCENES.contains(&&**c) => { let moi = a.p.remove(0); let i = self.objet(&moi)?; self.methode_moteur(i, n, a) }
                    Valeur::Native(_) if !a.p.is_empty() => { let moi = a.p.remove(0); self.methode_du_moteur(&moi, n, a) }
                    _ => self.methode_valeur(o, n, a),
                }
            }
            Valeur::Classe(c) => match self.fabrique(c, a)? { (o, None) => Ok(o), (o, Some((g, a))) => self.execute(&g, Some(o.clone()), a, Rend::Objet(o)) },
            Valeur::Animateur(x) => { let mut o = x.options.clone(); o.append(&mut a.n); Ok(Valeur::Animateur(Rc::new(Animateur { objet: x.objet, cible: x.cible, options: o }))) }
            Valeur::Objet(_) | Valeur::Instance(_) if self.a_methode(f, "__call__") => { let c = self.classe_de(f).unwrap(); let g = self.membre(f, &c, "__call__")?.unwrap_or(Valeur::Rien); self.appelle(&g, a) }
            Valeur::Objet(i) if let Donnees::Courbe(c) = &self.monde.o(*i).donnees => { let g = c.f.clone(); self.appelle(&g, a) }
            Valeur::Descripteur(d) => match &**d { Descripteur::Statique(g) => self.appelle(&g.clone(), a), _ => self.faute("Une propriété ne s'appelle pas.") },
            Valeur::Rien => self.faute("On ne peut pas appeler une valeur vide (None)."),
            _ => self.faute(format!("On ne peut pas appeler {}.", f.genre())),
        }
    }
    /// Un suiveur attend-il le temps écoulé ? `None` si ce n'est pas une fonction.
    pub fn attend_dt(&self, f: &Valeur) -> Option<bool> {
        match f {
            Valeur::Fonction(c) => Some(c.attend_dt(0)),
            Valeur::Liee(l) => if let Valeur::Fonction(c) = &l.0 { Some(c.attend_dt(l.1.len())) } else { Some(false) },
            Valeur::Methode(m) => Some(matches!(&*m.1, "__pousse" | "__coule" | "__borde")),
            Valeur::Interne(_) | Valeur::Native(_) | Valeur::Allure(_) => Some(false),
            Valeur::Instance(i) => if let Some(Valeur::Fonction(c)) = i.classe.cherche("__call__") { Some(c.attend_dt(1)) } else { None },
            _ => None,
        }
    }
    /// Un réglage que le moteur ne connaît pas est signalé, jamais ignoré en silence.
    pub(crate) fn reste(&mut self, nom: &str, a: &Args) { for (n, _) in &a.n { if !catalogue::SANS_EFFET.contains(&&**n) { self.avise(format!("Le réglage « {n} » de {nom} n'a pas d'effet ici.")); } } }
    /// Une fonction qui se souvient de ses résultats, ou une liste partagée par des fonctions du moteur.
    pub(crate) fn memoire() -> Valeur { Valeur::Dict(super::dico::Dico::new(Table::default())) }
}
/// Fonction liée à son premier argument.
pub fn lie(f: Valeur, moi: Valeur) -> Valeur { Valeur::Liee(Rc::new((f, vec![moi], Vec::new()))) }
/// Une suite déjà calculée, à parcourir.
pub fn suite(l: Vec<Valeur>) -> Valeur { iter(Iter::Valeurs(Rc::new(l), 0)) }
pub fn nouvelle_liste(l: Vec<Valeur>) -> Rc<Liste> { Liste::new(l) }

impl Drop for Machine {
    /// Une fonction du fichier et les variables qu'elle partage se tiennent l'une l'autre : on les sépare.
    fn drop(&mut self) { for v in &self.variables { let _ancien = v.v.replace(Valeur::Absent); } }
}
