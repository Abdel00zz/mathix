//! Valeurs que manipule une scène, et leur calcul : nombres, textes, listes, tableaux numpy, classes de l'auteur.
use super::profond;
use super::compile::Code;
use super::dico::{Dico, Table};
use super::journal::{self, Annule};
pub use super::journal::horloge;
use super::tableau::{self, Tableau, Type};
use super::vm::Cadre;
use crate::couleurs::Couleur;
use crate::scene::allures::Allure;
use crate::scene::anime::Anim;
use crate::scene::objet::Id;
use calcul::nombre::Ent as Entier;
use std::cell::{Cell, Ref, RefCell, RefMut};
use std::cmp::Ordering;
use std::rc::Rc;

/// `max` : longueur au plus d'une `deque`, qui oublie à un bout ce qu'elle reçoit de trop à l'autre.
pub struct Liste { pub v: RefCell<Vec<Valeur>>, epoque: Cell<u32>, max: Option<usize> }
impl Drop for Liste { fn drop(&mut self) { profond::vide(self.v.get_mut()); } }
impl Liste {
    pub fn new(v: Vec<Valeur>) -> Rc<Liste> { Rc::new(Liste { v: RefCell::new(v), epoque: Cell::new(horloge()), max: None }) }
    pub fn file(v: Vec<Valeur>, max: usize) -> Rc<Liste> { Rc::new(Liste { v: RefCell::new(v), epoque: Cell::new(horloge()), max: Some(max) }) }
    pub fn max(&self) -> Option<usize> { self.max }
    pub fn borrow(&self) -> Ref<'_, Vec<Valeur>> { self.v.borrow() }
    pub fn borrow_mut(self: &Rc<Liste>) -> RefMut<'_, Vec<Valeur>> { journal::note(&self.epoque, || Annule::Liste(self.clone(), self.v.borrow().clone())); self.v.borrow_mut() }
}
/// Suite de valeurs qui ne change plus.
pub struct Nuplet(Vec<Valeur>);
impl std::ops::Deref for Nuplet { type Target = Vec<Valeur>; fn deref(&self) -> &Vec<Valeur> { &self.0 } }
impl Drop for Nuplet { fn drop(&mut self) { profond::vide(&mut self.0); } }
/// Variable partagée entre une fonction et celles qu'elle contient, ou variable du fichier.
pub struct Cellule { pub v: RefCell<Valeur>, epoque: Cell<u32> }
impl Drop for Cellule { fn drop(&mut self) { let v = self.v.get_mut(); if v.contient() { profond::jette(std::mem::replace(v, Rien), |v, p| p.push(v)); } } }
impl Cellule {
    pub fn new(v: Valeur) -> Rc<Cellule> { Rc::new(Cellule { v: RefCell::new(v), epoque: Cell::new(horloge()) }) }
    pub fn lit(&self) -> Valeur { self.v.borrow().clone() }
    pub fn pose(self: &Rc<Cellule>, v: Valeur) { journal::note(&self.epoque, || Annule::Cellule(self.clone(), self.lit())); let _ancien = self.v.replace(v); }
}
/// Noms et valeurs, dans l'ordre où ils sont posés.
#[derive(Clone, Default)]
pub struct Champs(Vec<(Rc<str>, Valeur)>);
/// Écriture `array([1., 2.])` d'un tableau, à partir de ce que montre `print` : une virgule après chaque terme et chaque ligne.
fn virgules(s: &str) -> String {
    let mut r = String::from("array(");
    let mut avant = '[';
    for c in s.chars() {
        if matches!(c, ' ' | '\n') && !matches!(avant, ' ' | '[' | '\n') { r.push(','); }
        if avant == '\n' && c != '\n' { r.push_str("      "); }
        r.push(c);
        avant = c;
    }
    r + ")"
}
impl Champs {
    pub fn lit(&self, n: &str) -> Option<&Valeur> { self.0.iter().find(|x| &*x.0 == n).map(|x| &x.1) }
    pub fn pose(&mut self, n: Rc<str>, v: Valeur) { match self.0.iter_mut().find(|x| x.0 == n) { Some(x) => x.1 = v, None => self.0.push((n, v)) } }
    pub fn retire(&mut self, n: &str) -> Option<Valeur> { let k = self.0.iter().position(|x| &*x.0 == n)?; Some(self.0.remove(k).1) }
    pub fn iter(&self) -> std::slice::Iter<'_, (Rc<str>, Valeur)> { self.0.iter() }
    pub fn len(&self) -> usize { self.0.len() }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
}
impl From<Vec<(Rc<str>, Valeur)>> for Champs { fn from(l: Vec<(Rc<str>, Valeur)>) -> Champs { Champs(l) } }

/// Un champ d'une `@dataclass` ou d'un `namedtuple` : sa valeur par défaut, ou la fonction qui la fabrique.
#[derive(Clone)]
pub struct Champ { pub nom: Rc<str>, pub defaut: Option<Valeur>, pub fabrique: Option<Valeur>, pub demande: bool, pub compare: bool }
pub struct Donnees { pub champs: Vec<Champ>, pub gele: bool, pub ordre: bool, pub nuplet: bool }

/// Classe écrite par l'auteur : ses méthodes, ses valeurs, et ce dont elle hérite.
pub struct Classe {
    pub nom: Rc<str>,
    /// Ses ancêtres écrits par l'auteur, dans l'ordre où Python les consulte.
    pub lignee: Vec<Rc<Classe>>,
    /// Ses ancêtres fournis par le moteur, du plus proche au plus lointain.
    pub moteur: Vec<Rc<str>>,
    pub valeurs: RefCell<Champs>,
    pub donnees: RefCell<Option<Rc<Donnees>>>,
    /// Champs annoncés par « nom: type ».
    pub annonces: Vec<Rc<str>>,
    pub epoque: Cell<u32>,
}
impl Classe {
    pub fn cherche(&self, n: &str) -> Option<Valeur> { let v = self.valeurs.borrow().lit(n).cloned(); v.or_else(|| self.lignee.iter().find_map(|c| c.valeurs.borrow().lit(n).cloned())) }
    /// La même recherche, à partir de la classe qui suit `apres` : c'est ce que fait `super()`.
    pub fn cherche_apres(&self, apres: &Rc<Classe>, n: &str) -> Option<Valeur> {
        let k = if std::ptr::eq(self, &**apres) { 0 } else { self.lignee.iter().position(|c| Rc::ptr_eq(c, apres)).map_or(0, |k| k + 1) };
        self.lignee[k..].iter().find_map(|c| c.valeurs.borrow().lit(n).cloned())
    }
    pub fn pose(self: &Rc<Classe>, n: Rc<str>, v: Valeur) { journal::note(&self.epoque, || Annule::Classe(self.clone(), self.valeurs.borrow().clone())); self.valeurs.borrow_mut().pose(n, v); }
    /// Classe du moteur dont elle descend.
    pub fn racine(&self) -> Option<&Rc<str>> { self.moteur.iter().find(|n| !matches!(&***n, "object" | "ABC" | "Protocol" | "Generic")) }
    pub fn descend(&self, c: &Classe) -> bool { std::ptr::eq(self, c) || self.lignee.iter().any(|x| std::ptr::eq(&**x, c)) }
    pub fn descend_de(&self, n: &str) -> bool { &*self.nom == n || self.lignee.iter().any(|x| &*x.nom == n) || self.moteur.iter().any(|x| &**x == n) }
    pub fn est_scene(&self) -> bool { self.racine().is_some_and(|n| n.ends_with("Scene")) }
    pub fn donnees(&self) -> Option<Rc<Donnees>> { self.donnees.borrow().clone().or_else(|| self.lignee.iter().find_map(|c| c.donnees.borrow().clone())) }
}
/// Objet d'une classe de l'auteur qui ne descend pas d'un objet dessiné.
pub struct Instance { pub classe: Rc<Classe>, pub champs: RefCell<Champs>, pub epoque: Cell<u32> }
impl Drop for Instance { fn drop(&mut self) { let c = &mut self.champs.get_mut().0; if c.iter().any(|x| x.1.contient()) { profond::jette(std::mem::take(c), |c, p| p.extend(c.into_iter().map(|x| x.1))); } } }
impl Instance {
    pub fn new(classe: Rc<Classe>, champs: Champs) -> Rc<Instance> { Rc::new(Instance { classe, champs: RefCell::new(champs), epoque: Cell::new(horloge()) }) }
    pub fn lit(&self, n: &str) -> Option<Valeur> { self.champs.borrow().lit(n).cloned() }
    pub fn change(self: &Rc<Instance>) -> RefMut<'_, Champs> { journal::note(&self.epoque, || Annule::Instance(self.clone(), self.champs.borrow().clone())); self.champs.borrow_mut() }
    pub fn pose(self: &Rc<Instance>, n: &str, v: Valeur) { let mut c = self.change(); match c.0.iter_mut().find(|x| &*x.0 == n) { Some(x) => { let _ancien = std::mem::replace(&mut x.1, v); } None => c.0.push((n.into(), v)) } }
    /// Champs d'un `namedtuple`, qui se parcourt comme un tuple.
    pub fn nuplet(&self) -> Option<Vec<Valeur>> { let d = self.classe.donnees()?; d.nuplet.then(|| d.champs.iter().filter_map(|c| self.lit(&c.nom)).collect()) }
}
/// Fonction écrite par l'auteur, avec ce qu'elle retient de l'endroit où elle est née.
pub struct Cloture { pub code: Rc<Code>, pub captures: Vec<Rc<Cellule>>, pub defauts: Vec<Option<Valeur>>, pub attributs: RefCell<Champs> }
impl Cloture {
    /// Un suiveur qui attend le temps écoulé : son second paramètre s'appelle `dt`, ou n'a pas de valeur par défaut.
    pub fn attend_dt(&self, saute: usize) -> bool { let p = &self.code.params; p.len() > saute + 1 && (p[saute + 1..].iter().any(|n| &**n == "dt") || self.defauts[saute + 1].is_none()) }
}
/// Méthodes qui ne reçoivent pas l'objet comme les autres.
pub enum Descripteur { Statique(Valeur), DeClasse(Valeur), Propriete { lit: Valeur, pose: Option<Valeur>, garde: bool } }

/// Fonction de Python ou de numpy, écrite en Rust.
pub struct Native { pub nom: &'static str, pub f: fn(&mut super::interprete::Machine, &mut super::interprete::Args) -> super::interprete::Res<Valeur>,
    /// La même, pour un seul nombre : le cas le plus fréquent se passe de tout le reste.
    pub reelle: Option<fn(f64) -> f64> }

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Plage { pub debut: i64, pub fin: i64, pub pas: i64 }
impl Plage {
    pub fn len(&self) -> usize { let (a, b, p) = (i128::from(self.debut), i128::from(self.fin), i128::from(self.pas)); let n = if p > 0 { (b - a + p - 1).div_euclid(p) } else { (a - b - p - 1).div_euclid(-p) }; usize::try_from(n.max(0)).unwrap_or(usize::MAX) }
    pub fn is_empty(&self) -> bool { self.len() == 0 }
    pub fn rang(&self, k: usize) -> i64 { self.debut.wrapping_add(self.pas.wrapping_mul(k as i64)) }
    pub fn contient(&self, x: i64) -> bool { (if self.pas > 0 { x >= self.debut && x < self.fin } else { x <= self.debut && x > self.fin }) && (i128::from(x) - i128::from(self.debut)) % i128::from(self.pas) == 0 }
}
/// Une suite que l'on parcourt une valeur à la fois.
#[derive(Clone)]
pub enum Iter {
    Fini,
    /// Une liste, un tuple, un texte, un tableau… et le rang du prochain.
    Suite(Valeur, usize),
    Valeurs(Rc<Vec<Valeur>>, usize),
    Plage(Plage, usize),
    Enumere(Rc<Iterateur>, i64),
    Zip(Vec<Rc<Iterateur>>, bool),
    Applique(Valeur, Vec<Rc<Iterateur>>),
    /// `filter`, `filterfalse` : garde les valeurs dont le test vaut le booléen.
    Filtre(Valeur, Rc<Iterateur>, bool),
    TantQue(Valeur, Rc<Iterateur>),
    Des(Valeur, Rc<Iterateur>, bool),
    Compte(Valeur, Valeur),
    Cycle(Option<Rc<Iterateur>>, Vec<Valeur>, usize),
    Chaine(Rc<Iterateur>, Option<Rc<Iterateur>>),
    Repete(Valeur, Option<usize>),
    Accumule(Rc<Iterateur>, Option<Valeur>, Option<Valeur>),
    Tranche(Rc<Iterateur>, usize, Option<usize>, usize, usize),
    /// `iter(f, sentinelle)`.
    Appel(Valeur, Valeur),
    /// Objet de l'auteur qui définit `__next__`.
    Objet(Valeur),
    Generateur(Box<(Cadre, Vec<Valeur>)>),
}
pub struct Iterateur { pub i: RefCell<Iter>, epoque: Cell<u32> }
impl Drop for Iterateur { fn drop(&mut self) { let i = self.i.get_mut(); if !matches!(i, Iter::Fini | Iter::Plage(..)) { profond::jette(std::mem::replace(i, Iter::Fini), |i, p| p.push(Valeur::Iter(Iterateur::new(i)))); } } }
impl Iterateur {
    pub fn new(i: Iter) -> Rc<Iterateur> { Rc::new(Iterateur { i: RefCell::new(i), epoque: Cell::new(horloge()) }) }
    pub fn change(self: &Rc<Iterateur>) -> RefMut<'_, Iter> { journal::note(&self.epoque, || Annule::Iter(self.clone(), self.i.borrow().clone())); self.i.borrow_mut() }
}

/// `objet.animate…` : une copie reçoit les changements, l'animation y mène.
pub struct Animateur { pub objet: Id, pub cible: Id, pub options: Vec<(Rc<str>, Valeur)> }

#[derive(Clone)]
pub enum Valeur {
    Rien,
    /// Variable qui n'a pas encore de valeur : ne sort jamais de la machine.
    Absent,
    Bool(bool),
    Ent(i64),
    /// Entier de plus de 64 bits, exact.
    Grand(Rc<Entier>),
    Reel(f64),
    Complexe(f64, f64),
    Texte(Rc<str>),
    Couleur(Couleur),
    Liste(Rc<Liste>),
    Tuple(Rc<Nuplet>),
    Tableau(Rc<Tableau>),
    Dict(Rc<Dico>),
    Ensemble(Rc<Dico>),
    Plage(Rc<Plage>),
    Iter(Rc<Iterateur>),
    Objet(Id),
    Animateur(Rc<Animateur>),
    Anim(Rc<Anim>),
    Fonction(Rc<Cloture>),
    /// Fonction ou classe de Manim.
    Interne(Rc<str>),
    Native(&'static Native),
    /// Méthode du moteur, liée à sa valeur.
    Methode(Rc<(Valeur, Rc<str>)>),
    /// Fonction liée à son premier argument, ou à plusieurs pour `functools.partial`.
    Liee(Rc<(Valeur, Vec<Valeur>, Vec<(Rc<str>, Valeur)>)>),
    Descripteur(Rc<Descripteur>),
    Module(&'static str),
    /// Expression ou égalité de sympy, calculée exactement.
    Exact(crate::objets::exact::Exact),
    Scene,
    Camera,
    Allure(Rc<Allure>),
    Tranche(Rc<[Option<i64>; 3]>),
    Classe(Rc<Classe>),
    Instance(Rc<Instance>),
    /// `super()` : l'objet, et la classe après laquelle chercher.
    Super(Rc<(Valeur, Rc<Classe>)>),
    /// Case d'une variable partagée : ne sort jamais de la machine.
    Case(Rc<Cellule>),
}
use Valeur::*;

pub fn liste(v: Vec<Valeur>) -> Valeur { Liste(self::Liste::new(v)) }
pub fn tuple(v: Vec<Valeur>) -> Valeur { profond::travaille(6 + v.len()); Tuple(Rc::new(Nuplet(v))) }
pub fn vecteur(v: impl Into<Vec<f64>>) -> Valeur { Tableau(self::Tableau::suite(v.into())) }
pub fn point(p: [f64; 3]) -> Valeur { Tableau(self::Tableau::point(p, false)) }
pub fn texte(s: impl AsRef<str>) -> Valeur { Texte(s.as_ref().into()) }
pub fn dico(l: Vec<(Valeur, Valeur)>) -> Valeur { Dict(Dico::new(l.into_iter().collect())) }
pub fn ensemble(l: impl IntoIterator<Item = Valeur>) -> Valeur { Ensemble(Dico::new(l.into_iter().map(|x| (x, Rien)).collect())) }
pub fn iter(i: Iter) -> Valeur { Valeur::Iter(Iterateur::new(i)) }
/// Un entier exact, dans sa forme la plus courte.
pub fn entier(n: Entier) -> Valeur { match n.en_i64() { Some(k) => Ent(k), None => Grand(Rc::new(n)) } }

impl Valeur {
    /// Vrai si cette valeur en tient d'autres, qui peuvent en tenir d'autres encore.
    pub fn contient(&self) -> bool { matches!(self, Liste(_) | Tuple(_) | Dict(_) | Ensemble(_) | Iter(_) | Fonction(_) | Methode(_) | Liee(_) | Instance(_) | Super(_) | Case(_)) }
    pub fn genre(&self) -> &'static str {
        match self {
            Rien => "None", Absent | Case(_) => "une variable", Bool(_) => "un booléen", Ent(_) | Reel(_) | Grand(_) => "un nombre", Complexe(..) => "un nombre complexe", Texte(_) => "un texte", Couleur(_) => "une couleur",
            Liste(_) => "une liste", Tuple(_) => "un tuple", Tableau(t) => if t.forme.rang() == 1 { "un vecteur" } else { "un tableau" }, Dict(_) => "un dictionnaire", Ensemble(_) => "un ensemble", Plage(_) => "un intervalle d'entiers", Iter(_) => "une suite à parcourir",
            Objet(_) => "un objet", Animateur(_) | Anim(_) => "une animation", Fonction(_) | Interne(_) | Native(_) | Methode(_) | Liee(_) | Descripteur(_) => "une fonction", Module(_) => "une bibliothèque", Exact(_) => "une expression",
            Scene => "la scène", Camera => "la caméra", Allure(_) => "une allure", Tranche(_) => "une tranche", Classe(_) => "une classe", Instance(_) => "un objet de l'auteur", Super(_) => "super()",
        }
    }
    /// Nom du type, comme l'écrit Python.
    pub fn type_python(&self) -> Rc<str> {
        match self {
            Rien => "NoneType", Bool(_) => "bool", Ent(_) | Grand(_) => "int", Reel(_) => "float", Complexe(..) => "complex", Texte(_) => "str", Couleur(_) => "ManimColor", Liste(l) => if l.max.is_some() { "deque" } else { "list" }, Tuple(_) => "tuple", Tableau(_) => "ndarray",
            Dict(d) => if d.defaut.is_some() { "defaultdict" } else { "dict" }, Ensemble(_) => "set", Plage(_) => "range", Iter(i) => if matches!(&*i.i.borrow(), self::Iter::Generateur(_)) { "generator" } else { "iterator" }, Fonction(_) => "function", Interne(_) | Classe(_) => "type", Native(_) => "builtin_function_or_method",
            Methode(_) | Liee(_) => "method", Module(_) => "module", Tranche(_) => "slice", Instance(i) => return i.classe.nom.clone(), Descripteur(_) => "property", Animateur(_) => "_AnimationBuilder", Anim(_) => "Animation", Scene => "Scene", Camera => "Camera", _ => "object",
        }.into()
    }
    #[inline]
    pub fn nombre(&self) -> Option<f64> { match self { Ent(n) => Some(*n as f64), Reel(x) => Some(*x), Bool(b) => Some(f64::from(u8::from(*b))), Grand(n) => Some(n.en_f64()), Tableau(t) => t.seul().and_then(|v| v.nombre()), Exact(x) if x.1.is_none() && x.0.constante() => x.0.valeur(), _ => None } }
    /// Entier, si la valeur en est un exactement.
    pub fn entier(&self) -> Option<i64> { match self { Ent(n) => Some(*n), Bool(b) => Some(i64::from(*b)), Tableau(t) if t.genre <= Type::Ent => t.seul().and_then(|v| v.entier()), _ => None } }
    fn exact(&self) -> Option<Entier> { match self { Grand(n) => Some((**n).clone()), v => v.entier().map(Entier::from) } }
    pub fn vrai(&self) -> bool {
        match self {
            Rien | Absent => false, Bool(b) => *b, Ent(n) => *n != 0, Reel(x) => *x != 0.0, Complexe(a, b) => *a != 0.0 || *b != 0.0, Texte(s) => !s.is_empty(), Liste(l) => !l.borrow().is_empty(), Tuple(l) => !l.is_empty(),
            Dict(d) | Ensemble(d) => !d.borrow().is_empty(), Plage(p) => !p.is_empty(), Tableau(t) => match t.seul() { Some(v) => v.vrai(), None => !t.est_vide() }, _ => true,
        }
    }
    /// Suite de nombres, pour un vecteur, une liste ou un tuple.
    pub fn nombres(&self) -> Option<Vec<f64>> {
        match self {
            Tableau(t) if t.forme.rang() <= 1 && t.genre != Type::Complexe => Some(t.nombres()),
            Liste(l) => l.borrow().iter().map(Valeur::nombre).collect(),
            Tuple(l) => l.iter().map(Valeur::nombre).collect(),
            Plage(p) if p.len() <= tableau::CASES_MAX => Some((0..p.len()).map(|k| p.rang(k) as f64).collect()),
            Instance(i) => i.nuplet()?.iter().map(Valeur::nombre).collect(),
            _ => None,
        }
    }
    pub fn egal(&self, b: &Valeur) -> bool {
        match (self, b) {
            (Ent(a), Ent(b)) => a == b,
            (Texte(a), Texte(b)) => a.len() == b.len() && { profond::travaille(a.len() / 32); a == b },
            (Rien, Rien) | (Scene, Scene) | (Camera, Camera) => true,
            (Rien, _) | (_, Rien) | (Texte(_), _) | (_, Texte(_)) => false,
            (Objet(a), Objet(b)) => a == b,
            (Couleur(a), Couleur(b)) => a == b,
            (Grand(a), Grand(b)) => a == b,
            (Complexe(a, c), Complexe(x, y)) => a == x && c == y,
            (Complexe(a, c), v) | (v, Complexe(a, c)) => *c == 0.0 && v.nombre() == Some(*a),
            (Interne(a), Interne(b)) => a == b,
            (Native(a), Native(b)) => a.nom == b.nom,
            (Module(a), Module(b)) => a == b,
            (Exact(a), Exact(b)) => a == b,
            (Dict(a), Dict(b)) => { if Rc::ptr_eq(a, b) { return true; } let (a, b) = (a.borrow(), b.borrow()); a.len() == b.len() && profond::descend(|| a.iter().all(|(k, v)| b.lit(k).is_some_and(|w| v.egal(w)))).unwrap_or(false) }
            (Ensemble(a), Ensemble(b)) => { if Rc::ptr_eq(a, b) { return true; } let (a, b) = (a.borrow(), b.borrow()); a.len() == b.len() && a.iter().all(|x| b.cherche(&x.0).is_some()) }
            (Liste(a), Liste(b)) => { if Rc::ptr_eq(a, b) { return true; } let (a, b) = (a.borrow(), b.borrow()); profond::travaille(a.len()); a.len() == b.len() && profond::descend(|| a.iter().zip(b.iter()).all(|(x, y)| x.egal(y))).unwrap_or(false) }
            (Tuple(a), Tuple(b)) => Rc::ptr_eq(a, b) || a.len() == b.len() && { profond::travaille(a.len()); true } && profond::descend(|| a.iter().zip(b.iter()).all(|(x, y)| x.egal(y))).unwrap_or(false),
            (Tableau(a), Tableau(b)) if a.forme.nb() != 1 || b.forme.nb() != 1 => a.forme == b.forme && a.nombres() == b.nombres(),
            (Plage(a), Plage(b)) => a == b || (a.is_empty() && b.is_empty()),
            (Instance(a), Instance(b)) => Rc::ptr_eq(a, b) || match (a.classe.donnees(), Rc::ptr_eq(&a.classe, &b.classe)) { (Some(d), true) => d.champs.iter().filter(|c| c.compare).all(|c| matches!((a.lit(&c.nom), b.lit(&c.nom)), (Some(x), Some(y)) if x.egal(&y))), _ => false },
            (Instance(a), Tuple(_)) if a.nuplet().is_some() => tuple(a.nuplet().unwrap_or_default()).egal(b),
            (Tuple(_), Instance(_)) => b.egal(self),
            _ => match (self.nombre(), b.nombre()) { (Some(x), Some(y)) => x == y, (None, None) => self.meme(b), _ => false },
        }
    }
    /// Identité, comme `is` : la même liste, la même fonction, le même objet.
    pub fn meme(&self, b: &Valeur) -> bool {
        match (self, b) {
            (Liste(a), Liste(b)) => Rc::ptr_eq(a, b), (Tuple(a), Tuple(b)) => Rc::ptr_eq(a, b) || (a.len() == b.len() && profond::descend(|| a.iter().zip(b.iter()).all(|(x, y)| x.meme(y))).unwrap_or(false)), (Dict(a), Dict(b)) | (Ensemble(a), Ensemble(b)) => Rc::ptr_eq(a, b), (Tableau(a), Tableau(b)) => Rc::ptr_eq(a, b) || (a.forme == b.forme && a.nombres() == b.nombres()),
            (Fonction(a), Fonction(b)) => Rc::ptr_eq(a, b), (Classe(a), Classe(b)) => Rc::ptr_eq(a, b), (Instance(a), Instance(b)) => Rc::ptr_eq(a, b), (Iter(a), Iter(b)) => Rc::ptr_eq(a, b), (Anim(a), Anim(b)) => Rc::ptr_eq(a, b), (Animateur(a), Animateur(b)) => Rc::ptr_eq(a, b), (Allure(a), Allure(b)) => Rc::ptr_eq(a, b),
            (Methode(a), Methode(b)) => a.1 == b.1 && a.0.meme(&b.0), (Liee(a), Liee(b)) => a.0.meme(&b.0) && a.1.len() == b.1.len() && a.1.iter().zip(&b.1).all(|(x, y)| x.meme(y)),
            (Bool(a), Bool(b)) => a == b, (Bool(_), _) | (_, Bool(_)) => false,
            (Reel(a), Reel(b)) => a == b || (a.is_nan() && b.is_nan()), (Absent, Absent) => true,
            (Rien | Ent(_) | Grand(_) | Complexe(..) | Texte(_) | Couleur(_) | Objet(_) | Interne(_) | Native(_) | Module(_) | Exact(_) | Scene | Camera | Plage(_), _) => std::mem::discriminant(self) == std::mem::discriminant(b) && self.egal(b),
            _ => false,
        }
    }
    /// Empreinte d'une clé de dictionnaire : deux valeurs égales ont la même.
    pub fn empreinte(&self) -> u64 {
        const K: u64 = 0x517c_c1b7_2722_0a95;
        profond::travaille(match self { Texte(s) => 2 + s.len() / 8, Tuple(l) => 2 + l.len(), _ => 1 });
        let mele = |h: u64, x: u64| (h.rotate_left(5) ^ x).wrapping_mul(K);
        let h = match self {
            Texte(s) => { let mut h = 7; for c in s.as_bytes().chunks(8) { let mut x = 0u64; for b in c { x = (x << 8) | u64::from(*b); } h = mele(h, x); } h }
            Tuple(l) => profond::descend(|| l.iter().fold(11, |h, x| mele(h, x.empreinte()))).unwrap_or(11),
            Objet(i) => mele(13, *i as u64),
            Interne(n) => n.bytes().fold(17, |h, b| mele(h, u64::from(b))),
            Native(n) => n.nom.bytes().fold(19, |h, b| mele(h, u64::from(b))),
            Fonction(f) => mele(23, Rc::as_ptr(f) as *const u8 as u64), Classe(c) => mele(23, Rc::as_ptr(c) as *const u8 as u64),
            Instance(i) => match i.classe.donnees() { Some(d) => d.champs.iter().filter(|c| c.compare).filter_map(|c| i.lit(&c.nom)).fold(11, |h, x| mele(h, profond::descend(|| x.empreinte()).unwrap_or(11))), None => mele(23, Rc::as_ptr(i) as *const u8 as u64) },
            Couleur(c) => c.iter().fold(29, |h, x| mele(h, u64::from(x.to_bits()))),
            Complexe(a, b) if *b != 0.0 => mele(mele(31, a.to_bits()), b.to_bits()), Complexe(a, _) => return Reel(*a).empreinte(),
            v => match v.nombre() { Some(x) => mele(3, if x == 0.0 { 0 } else { x.to_bits() }), None => 1 },
        };
        h ^ (h >> 32)
    }
    /// Une clé ne doit pas pouvoir changer.
    fn longueur(&self) -> usize { match self { Liste(l) => l.borrow().len(), Tuple(l) => l.len(), _ => 0 } }
    pub fn est_cle(&self) -> bool { match self { Liste(_) | Dict(_) | Ensemble(_) | Tableau(_) => false, Tuple(l) => profond::descend(|| l.iter().all(Valeur::est_cle)).unwrap_or(false), _ => true } }

    /// Écriture d'une valeur, comme `str` en Python.
    pub fn montre(&self) -> String { self.ecris(false, &mut |_, _| Ok::<_, ()>(None)).unwrap_or_default() }
    pub fn repr(&self) -> String { self.ecris(true, &mut |_, _| Ok::<_, ()>(None)).unwrap_or_default() }
    /// `propre` écrit les objets de l'auteur qui savent le faire ; `repr` : un texte garde ses guillemets.
    pub fn ecris<E>(&self, repr: bool, propre: &mut dyn FnMut(&Valeur, bool) -> Result<Option<String>, E>) -> Result<String, E> {
        profond::travaille(6);
        if let Some(s) = propre(self, repr)? { return Ok(s); }
        let mut suite = |l: &[Valeur]| -> Result<String, E> { let mut r = String::new(); for (k, v) in l.iter().enumerate() { if k > 0 { r.push_str(", "); } if r.len() > 100_000 { r.push('…'); break; } r.push_str(&v.ecris(true, propre)?); } Ok(r) };
        Ok(match self {
            Rien => "None".into(), Bool(b) => if *b { "True" } else { "False" }.into(), Ent(n) => n.to_string(), Grand(n) => { profond::travaille((n.bits() / 32).pow(2)); n.to_string() } Reel(x) => reel(*x),
            Texte(s) => if repr { cite(s) } else { s.to_string() },
            Complexe(a, b) => { let court = |x: f64| { let s = reel(x); s.strip_suffix(".0").map_or(s.clone(), str::to_string) }; if *a == 0.0 && !a.is_sign_negative() { format!("{}j", court(*b)) } else { format!("({}{}{}j)", court(*a), if b.is_sign_negative() || b.is_nan() { "" } else { "+" }, court(*b)) } }
            Liste(l) => { let e = l.borrow().clone(); let s = profond::ecrit(Rc::as_ptr(l), "[...]", || Ok(format!("[{}]", suite(&e)?)))?; match l.max() { None => s, Some(usize::MAX) => format!("deque({s})"), Some(k) => format!("deque({s}, maxlen={k})") } }
            Tuple(l) => profond::ecrit(Rc::as_ptr(l), "(...)", || Ok(if l.len() == 1 { format!("({},)", suite(l)?) } else { format!("({})", suite(l)?) }))?,
            Dict(d) => { let l = d.borrow().paires(); let s = profond::ecrit(Rc::as_ptr(d), "{...}", || { let mut r = Vec::with_capacity(l.len()); for (k, v) in &l { r.push(format!("{}: {}", k.ecris(true, propre)?, v.ecris(true, propre)?)); } Ok(format!("{{{}}}", r.join(", "))) })?; match &d.defaut { Some(Interne(_)) => if l.is_empty() { "Counter()".into() } else { format!("Counter({s})") }, Some(f) => format!("defaultdict({}, {s})", f.repr()), None => s } }
            Ensemble(d) => { let l = super::dico::ordre_ensemble(&d.borrow()); if l.is_empty() { "set()".into() } else { format!("{{{}}}", suite(&l)?) } }
            Tableau(t) => { let s = t.montre(); if repr { virgules(&s) } else { s } }
            Plage(p) => if p.pas == 1 { format!("range({}, {})", p.debut, p.fin) } else { format!("range({}, {}, {})", p.debut, p.fin, p.pas) },
            Exact(x) => crate::objets::exact::python(x),
            Couleur(c) => format!("#{:02X}{:02X}{:02X}", (c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8),
            Classe(c) => format!("<class '__main__.{}'>", c.nom), Interne(n) => format!("<class 'manim.{n}'>"),
            Native(n) => if TYPES.contains(&n.nom) { format!("<class '{}'>", n.nom) } else { format!("<built-in function {}>", n.nom) },
            Fonction(f) => format!("<function {}>", f.code.nom), Module(m) => format!("<module '{}'>", if *m == "np" { "numpy" } else { m }),
            Instance(i) => match (i.classe.donnees(), i.classe.racine().map(|n| &**n)) {
                (Some(d), _) => profond::ecrit(Rc::as_ptr(i), "...", || { let mut r = Vec::new(); for c in &d.champs { r.push(format!("{}={}", c.nom, i.lit(&c.nom).unwrap_or(Rien).ecris(true, propre)?)); } Ok(format!("{}({})", i.classe.nom, r.join(", "))) })?,
                (_, Some("Enum" | "IntEnum" | "Flag")) => { let n = i.lit("name").map_or(String::new(), |v| v.montre()); if repr { format!("<{}.{n}: {}>", i.classe.nom, i.lit("value").unwrap_or(Rien).repr()) } else { format!("{}.{n}", i.classe.nom) } }
                (_, Some("BaseException")) => { let Some(Tuple(l)) = i.lit("args") else { return Ok(i.classe.nom.to_string()) }; if repr { format!("{}({})", i.classe.nom, suite(&l)?) } else if l.len() == 1 { l[0].ecris(false, propre)? } else if l.is_empty() { String::new() } else { format!("({})", suite(&l)?) } }
                _ => format!("<{} object>", i.classe.nom),
            },
            _ => self.genre().into(),
        })
    }
    /// Ordre de deux valeurs, comme `<` en Python ; `None` si elles ne se comparent pas.
    pub fn compare(&self, b: &Valeur) -> Option<Ordering> {
        fn suites(a: &[Valeur], b: &[Valeur]) -> Option<Ordering> { profond::travaille(a.len().min(b.len()) * 2); for (x, y) in a.iter().zip(b) { if !x.egal(y) { return profond::descend(|| x.compare(y))?; } } Some(a.len().cmp(&b.len())) }
        match (self, b) {
            (Ent(a), Ent(b)) => Some(a.cmp(b)),
            (Texte(a), Texte(b)) => Some(a.cmp(b)),
            (Tuple(a), Tuple(b)) => suites(a, b),
            (Liste(a), Liste(b)) => suites(&a.borrow(), &b.borrow()),
            (Grand(_), _) | (_, Grand(_)) if self.exact().is_some() && b.exact().is_some() => Some(self.exact()?.cmp(&b.exact()?)),
            (Instance(a), Instance(c)) if a.classe.donnees().is_some_and(|d| d.ordre || d.nuplet) => { let l = |i: &self::Instance| i.classe.donnees().map(|d| d.champs.iter().filter_map(|c| i.lit(&c.nom)).collect::<Vec<_>>()); suites(&l(a)?, &l(c)?) }
            _ => self.nombre()?.partial_cmp(&b.nombre()?),
        }
    }
}
/// Fonctions de Python qui sont aussi des types.
pub const TYPES: &[&str] = &["int", "float", "str", "bool", "complex", "list", "tuple", "dict", "set", "frozenset", "range", "type", "object", "bytes", "slice", "property", "ndarray"];

/// Un réel écrit comme par Python : le plus court qui se relise sans perte.
pub fn reel(x: f64) -> String {
    if x.is_nan() { return "nan".into(); }
    if x.is_infinite() { return if x > 0.0 { "inf" } else { "-inf" }.into(); }
    let a = x.abs();
    if a != 0.0 && !(1e-4..1e16).contains(&a) { let s = format!("{x:e}"); let (m, e) = s.split_once('e').unwrap_or((&s, "0")); let n: i32 = e.parse().unwrap_or(0); return format!("{m}e{}{:02}", if n < 0 { "-" } else { "+" }, n.abs()); }
    if x.fract() == 0.0 { format!("{x:.1}") } else { x.to_string() }
}
fn cite(s: &str) -> String {
    let g = if s.contains('\'') && !s.contains('"') { '"' } else { '\'' };
    let mut r = String::from(g);
    for c in s.chars() { match c { '\n' => r.push_str("\\n"), '\t' => r.push_str("\\t"), '\r' => r.push_str("\\r"), '\\' => r.push_str("\\\\"), c if c == g => { r.push('\\'); r.push(c); } c => r.push(c) } }
    r.push(g);
    r
}
pub fn par_trois(s: &str, sep: &str) -> String {
    let (signe, c) = s.strip_prefix('-').map_or(("", s), |c| ("-", c));
    let n = c.len();
    let mut r = String::from(signe);
    for (i, x) in c.chars().enumerate() { if i > 0 && (n - i) % 3 == 0 { r.push_str(sep); } r.push(x); }
    r
}

fn sur_reels(op: &str, a: f64, b: f64) -> Result<f64, String> {
    let nul = || Err("Division par zéro.".to_string());
    Ok(match op {
        "+" => a + b, "-" => a - b, "*" => a * b,
        "/" => { if b == 0.0 { return nul(); } a / b }
        "//" => { if b == 0.0 { return nul(); } (a / b).floor() }
        "%" => { if b == 0.0 { return nul(); } let r = a % b; if r != 0.0 && (r < 0.0) != (b < 0.0) { r + b } else { r } }
        "**" => { if a == 0.0 && b < 0.0 { return nul(); } a.powf(b) }
        _ => return Err(format!("Opération « {op} » non prise en charge.")),
    })
}
fn sur_entiers(op: &str, x: &Valeur, y: &Valeur) -> Option<Result<Valeur, String>> {
    let (a, b) = (x.exact()?, y.exact()?);
    // Multiplier ou diviser deux longs entiers prend un temps qui suit le produit de leurs longueurs.
    let (p, q) = (a.bits() / 32 + 1, b.bits() / 32 + 1);
    profond::travaille(match op { "**" => { let n = p * usize::try_from(b.en_i64().unwrap_or(0)).unwrap_or(0).min(20_000); n * n / 2 } "+" | "-" => p + q, _ => p * q });
    let nul = || Some(Err("Division par zéro.".to_string()));
    // Quotient arrondi vers le bas, et reste du signe du diviseur.
    let bas = |a: &Entier, b: &Entier| { let (q, r) = a.divise(b); if !r.est_zero() && r.negatif() != b.negatif() { (q.moins(&Entier::from(1)), r.plus(b)) } else { (q, r) } };
    Some(Ok(entier(match op {
        "+" => a.plus(&b), "-" => a.moins(&b), "*" => { if a.bits() + b.bits() > 400_000 { return Some(Err("Ce nombre est trop grand.".into())); } a.fois(&b) }
        "//" => { if b.est_zero() { return nul(); } bas(&a, &b).0 }
        "%" => { if b.est_zero() { return nul(); } bas(&a, &b).1 }
        "**" if !b.negatif() => { let n = b.en_i64().unwrap_or(i64::MAX); if a.bits() as i64 > 1 && n.saturating_mul(a.bits() as i64) > 400_000 { return Some(Err("Ce nombre est trop grand.".into())); } if a.bits() <= 1 { if n == 0 || !a.negatif() || n % 2 == 0 { if a.est_zero() && n > 0 { a } else { Entier::from(1) } } else { a } } else { a.puissance(n as u32) } }
        "/" => { if b.est_zero() { return nul(); } return Some(Ok(Reel(calcul::nombre::Q::new(a, b).en_f64()))); }
        _ => {
            let (Some(p), Some(q)) = (a.en_i64(), b.en_i64()) else { return if op == "<<" { b.en_i64().filter(|q| (0..100_000).contains(q)).map(|q| Ok(entier(a.fois(&Entier::from(2).puissance(q as u32))))) } else { None } };
            match op { "&" => Entier::from(p & q), "|" => Entier::from(p | q), "^" => Entier::from(p ^ q), "<<" if (0..100_000).contains(&q) => a.fois(&Entier::from(2).puissance(q as u32)), ">>" if q >= 0 => Entier::from(p >> q.min(63)), "<<" | ">>" => return Some(Err("Un décalage est positif.".into())), _ => return None }
        }
    })))
}

pub fn calcule(op: &'static str, a: &Valeur, b: &Valeur) -> Result<Valeur, String> {
    if let (Ent(x), Ent(y)) = (a, b) {
        let r = match op {
            "+" => x.checked_add(*y), "-" => x.checked_sub(*y), "*" => x.checked_mul(*y),
            "//" if *y != 0 => x.checked_div_euclid(*y).map(|q| if *y < 0 && x.rem_euclid(*y) != 0 { q - 1 } else { q }), "%" if *y != 0 => x.checked_rem_euclid(*y).map(|r| if *y < 0 && r != 0 { r + *y } else { r }),
            "**" if *y >= 0 => u32::try_from(*y).ok().and_then(|y| x.checked_pow(y)),
            "/" if *y != 0 && x.unsigned_abs() < 1 << 53 && y.unsigned_abs() < 1 << 53 => return Ok(Reel(*x as f64 / *y as f64)),
            _ => None,
        };
        if let Some(r) = r { return Ok(Ent(r)); }
    }
    if let (Reel(x), Reel(y)) = (a, b) { if !(op == "**" && *x < 0.0 && y.fract() != 0.0) { return sur_reels(op, *x, *y).map(Reel); } }
    if let Some(r) = tableau::rapide(op, a, b) { return Ok(r); }
    if let (Bool(x), Bool(y)) = (a, b) { match op { "&" => return Ok(Bool(x & y)), "|" => return Ok(Bool(x | y)), "^" => return Ok(Bool(x ^ y)), _ => {} } }
    if !matches!(a, Tableau(_)) && !matches!(b, Tableau(_)) {
        if let Some(r) = sur_entiers(op, a, b) { return r; }
        if let Some(r) = crate::objets::exact::opere(op, a, b) { return r; }
        if let (Some(x), Some(y)) = (a.nombre(), b.nombre()) {
            // La racine d'un négatif est un complexe, comme en Python.
            if op == "**" && x < 0.0 && y.fract() != 0.0 { let r = tableau::complexe(op, (x, 0.0), (y, 0.0)).unwrap_or(Ok((f64::NAN, 0.0)))?; return Ok(Complexe(r.0, r.1)); }
            if !matches!(op, "+" | "-" | "*" | "/" | "//" | "%" | "**") { return Err(format!("« {op} » s'applique à des entiers.")); }
            return sur_reels(op, x, y).map(Reel);
        }
    }
    match (op, a, b) {
        ("+", Texte(x), Texte(y)) if x.len() + y.len() > 1_000_000 => return Err("Texte trop long.".into()),
        ("+", Liste(_), Liste(_)) | ("+", Tuple(_), Tuple(_)) if a.longueur() + b.longueur() > 2_000_000 => return Err("Liste trop longue.".into()),
        ("+", Texte(x), Texte(y)) => return Ok(texte(format!("{x}{y}"))),
        ("*", Texte(x), n) | ("*", n, Texte(x)) if n.entier().is_some() => { let n = usize::try_from(n.entier().unwrap_or(0)).unwrap_or(0); if n.saturating_mul(x.len()) > 1_000_000 { return Err("Texte trop long.".into()); } return Ok(texte(x.repeat(n))); }
        ("%", Texte(x), v) => return super::textes::pourcent(x, v),
        ("+", Liste(x), Liste(y)) => return Ok(liste(x.borrow().iter().chain(y.borrow().iter()).cloned().collect())),
        ("+", Tuple(x), Tuple(y)) => return Ok(tuple(x.iter().chain(y.iter()).cloned().collect())),
        ("*", l @ (Liste(_) | Tuple(_)), n) | ("*", n, l @ (Liste(_) | Tuple(_))) if n.entier().is_some() => {
            let x = match l { Liste(x) => x.borrow().clone(), Tuple(x) => x.to_vec(), _ => Vec::new() };
            let n = usize::try_from(n.entier().unwrap_or(0)).unwrap_or(0);
            if n.saturating_mul(x.len()) > 2_000_000 { return Err("Liste trop longue.".into()); }
            let r = (0..n).flat_map(|_| x.iter().cloned()).collect();
            return Ok(if matches!(l, Liste(_)) { liste(r) } else { tuple(r) });
        }
        ("|", Dict(x), Dict(y)) => { let mut t = x.borrow().clone(); for (k, v) in y.borrow().iter() { t.pose(k.clone(), v.clone()); } return Ok(Dict(Dico::new(t))); }
        ("|" | "&" | "-" | "^", Ensemble(x), Ensemble(y)) => {
            let (x, y) = (x.borrow(), y.borrow());
            let dans = |t: &Table, k: &Valeur| t.cherche(k).is_some();
            let de = |f: &dyn Fn(&Valeur) -> bool| x.iter().map(|x| x.0.clone()).filter(|k| f(k)).collect::<Vec<_>>();
            return Ok(ensemble(match op { "|" => de(&|_| true).into_iter().chain(y.iter().map(|x| x.0.clone())).collect(), "&" => de(&|k| dans(&y, k)), "-" => de(&|k| !dans(&y, k)), _ => de(&|k| !dans(&y, k)).into_iter().chain(y.iter().map(|x| x.0.clone()).filter(|k| !dans(&x, k))).collect::<Vec<_>>() }));
        }
        ("@", x, y) => return produit(x, y),
        _ => {}
    }
    let complexe = |v: &Valeur| match v { Complexe(a, b) => Some((*a, *b)), Tableau(_) => None, v => v.nombre().map(|x| (x, 0.0)) };
    if (matches!(a, Complexe(..)) || matches!(b, Complexe(..))) && let (Some(x), Some(y)) = (complexe(a), complexe(b)) { return match tableau::complexe(op, x, y) { Some(r) => r.map(|r| Complexe(r.0, r.1)), None => Err("Division par zéro.".into()) }; }
    // Tableaux : terme à terme, un nombre s'applique à tous.
    if matches!(a, Tableau(_)) || matches!(b, Tableau(_)) { if let (Some(x), Some(y)) = (tableau::tableau(a), tableau::tableau(b)) { return tableau::applique(op, &x, &y).map(Tableau); } }
    Err(format!("« {op} » ne s'applique pas à {} et {}.", a.genre(), b.genre()))
}
/// Produit scalaire, ou matrice par vecteur ou matrice.
pub fn produit(a: &Valeur, b: &Valeur) -> Result<Valeur, String> { let (Some(x), Some(y)) = (tableau::tableau(a), tableau::tableau(b)) else { return Err("Une matrice est attendue.".into()) }; tableau::produit(&x, &y) }
pub fn matrice(v: &Valeur) -> Option<Vec<Vec<f64>>> {
    let t = tableau::tableau(v)?;
    if t.forme.rang() != 2 || t.genre == Type::Complexe || t.est_vide() { return None; }
    let n = t.forme.dims()[1] as usize;
    Some(t.nombres().chunks(n).map(<[f64]>::to_vec).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calcule_comme_python() {
        let c = |op, a: Valeur, b: Valeur| calcule(op, &a, &b).map(|v| v.montre()).unwrap_or_else(|e| e);
        assert_eq!(c("/", Ent(7), Ent(2)), "3.5");
        assert_eq!(c("//", Ent(-7), Ent(2)), "-4");
        assert_eq!([c("//", Ent(7), Ent(-2)), c("//", Ent(-7), Ent(-2)), c("//", Reel(-7.5), Ent(2))], ["-4", "3", "-4.0"]);
        assert_eq!([c("%", Ent(-7), Ent(3)), c("%", Ent(7), Ent(-3)), c("%", Reel(-0.5), Ent(2))], ["2", "-2", "1.5"]);
        assert_eq!(c("**", Ent(2), Ent(-1)), "0.5");
        assert_eq!(c("**", Ent(10), Ent(30)), "1000000000000000000000000000000");
        assert_eq!(c("%", calcule("**", &Ent(10), &Ent(30)).unwrap(), Ent(7)), "1");
        assert_eq!(c("*", vecteur([1.0, 2.0, 3.0]), Ent(2)), "[2. 4. 6.]");
        assert_eq!(c("+", vecteur([1.0, 2.0]), vecteur([1.0, 2.0, 3.0])), "Ces deux vecteurs n'ont pas la même taille (2 et 3).");
        assert_eq!(c("/", Ent(1), Ent(0)), "Division par zéro.");
        assert_eq!(c("*", Complexe(0.0, 1.0), Complexe(0.0, 1.0)), "(-1+0j)");
        assert_eq!(c("+", texte("a"), Ent(1)), "« + » ne s'applique pas à un texte et un nombre.");
        assert!(Bool(true).egal(&Ent(1)) && !texte("1").egal(&Ent(1)));
    }

    #[test]
    fn un_reel_s_ecrit_comme_en_python() {
        for (x, s) in [(0.1, "0.1"), (1.0, "1.0"), (1e16, "1e+16"), (1e-5, "1e-05"), (1.5e-7, "1.5e-07"), (123456789.0, "123456789.0"), (-0.0, "-0.0"), (1.0 / 3.0, "0.3333333333333333")] { assert_eq!(reel(x), s); }
    }

    #[test]
    fn un_grand_dictionnaire_retrouve_ses_cles() {
        let d = Dico::new(Table::default());
        for k in 0..500 { d.borrow_mut().pose(Ent(k * 7), Ent(k)); }
        for k in (0..500).step_by(3) { d.borrow_mut().retire(&Ent(k * 7)); }
        for k in 0..500 { assert_eq!(d.borrow().lit(&Reel((k * 7) as f64)).is_some(), k % 3 != 0, "{k}"); }
        assert!(std::mem::size_of::<Valeur>() <= 24, "{}", std::mem::size_of::<Valeur>());
    }

    #[test]
    fn le_journal_defait_puis_refait() {
        let (l, n) = (self::Liste::new(vec![Ent(1)]), journal::marque());
        l.borrow_mut().push(Ent(2));
        l.borrow_mut().push(Ent(3));
        let mut h = journal::Histoire::default();
        h.ajoute(journal::prend().split_off(n));
        h.va(0);
        assert_eq!(liste(l.borrow().clone()).montre(), "[1]");
        h.va(1);
        assert_eq!(liste(l.borrow().clone()).montre(), "[1, 2, 3]");
    }
}
