//! Journal des changements. Une scène se regarde à n'importe quel instant, dans n'importe quel ordre : ce que l'auteur
//! range dans une liste, un dictionnaire, un tableau ou une variable partagée doit donc remonter le temps avec les objets.
//! Avant son premier changement d'une époque, un contenant dépose ici son état. L'échanger avec l'état présent défait
//! l'époque ; l'échanger encore la refait.
use super::dico::{Dico, Table};
use super::tableau::Tableau;
use super::valeurs::{Cellule, Champs, Classe, Instance, Iter, Iterateur, Liste, Valeur};
use crate::scene::objet::Id;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

pub enum Annule { Liste(Rc<Liste>, Vec<Valeur>), Dico(Rc<Dico>, Table), Cellule(Rc<Cellule>, Valeur), Tableau(Rc<Tableau>, Vec<f64>), Instance(Rc<Instance>, Champs), Classe(Rc<Classe>, Champs), Iter(Rc<Iterateur>, Iter) }
impl Annule {
    fn echange(&mut self) {
        match self {
            Annule::Liste(l, v) => std::mem::swap(&mut *l.v.borrow_mut(), v),
            Annule::Dico(d, v) => std::mem::swap(&mut *d.t.borrow_mut(), v),
            Annule::Cellule(c, v) => std::mem::swap(&mut *c.v.borrow_mut(), v),
            Annule::Tableau(t, v) => t.echange(v),
            Annule::Instance(i, v) => std::mem::swap(&mut *i.champs.borrow_mut(), v),
            Annule::Classe(c, v) => std::mem::swap(&mut *c.valeurs.borrow_mut(), v),
            Annule::Iter(i, v) => std::mem::swap(&mut *i.i.borrow_mut(), v),
        }
    }
    /// Vrai si le contenant n'a plus le contenu qu'il avait. Réécrire la même valeur ne compte pas, et deux objets
    /// dessinés que `jumeaux` trouve semblables non plus : un suiveur refait souvent la même étiquette.
    fn differe(&self, jumeaux: Jumeaux) -> bool {
        let pareil = |a: &[Valeur], b: &[Valeur]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| semblable(x, y, jumeaux));
        let champs = |a: &Champs, b: &Champs| a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| x.0 == y.0 && semblable(&x.1, &y.1, jumeaux));
        match self {
            Annule::Liste(l, v) => !pareil(&l.v.borrow(), v),
            Annule::Dico(d, v) => { let t = d.t.borrow(); t.len() != v.len() || t.iter().zip(v.iter()).any(|(x, y)| !semblable(&x.0, &y.0, jumeaux) || !semblable(&x.1, &y.1, jumeaux)) }
            Annule::Cellule(c, v) => !semblable(&c.v.borrow(), v, jumeaux),
            Annule::Tableau(t, v) => t.etat().iter().zip(v).any(|(a, b)| (a - b).abs() > 1e-9),
            Annule::Instance(i, v) => !champs(&i.champs.borrow(), v),
            Annule::Classe(c, v) => !champs(&c.valeurs.borrow(), v),
            Annule::Iter(..) => true,
        }
    }
    /// Adresse du contenant : elle le désigne tant que le journal le garde.
    fn adresse(&self) -> usize { match self { Annule::Liste(x, _) => Rc::as_ptr(x) as usize, Annule::Dico(x, _) => Rc::as_ptr(x) as usize, Annule::Cellule(x, _) => Rc::as_ptr(x) as usize, Annule::Tableau(x, _) => Rc::as_ptr(x) as usize, Annule::Instance(x, _) => Rc::as_ptr(x) as usize, Annule::Classe(x, _) => Rc::as_ptr(x) as usize, Annule::Iter(x, _) => Rc::as_ptr(x) as usize } }
}
pub type Jumeaux<'a> = &'a dyn Fn(Id, Id) -> bool;
/// Deux valeurs qui se valent pour le dessin : des nombres très proches, des listes de même contenu, des objets jumeaux.
pub fn semblable(a: &Valeur, b: &Valeur, jumeaux: Jumeaux) -> bool {
    match (a, b) {
        (Valeur::Objet(x), Valeur::Objet(y)) => x == y || jumeaux(*x, *y),
        (Valeur::Reel(x), Valeur::Reel(y)) => (x - y).abs() < 1e-9 || a.meme(b),
        (Valeur::Liste(x), Valeur::Liste(y)) => Rc::ptr_eq(x, y) || { let (x, y) = (x.v.borrow(), y.v.borrow()); x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| semblable(p, q, jumeaux)) },
        (Valeur::Tuple(x), Valeur::Tuple(y)) => Rc::ptr_eq(x, y) || (x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| semblable(p, q, jumeaux))),
        (Valeur::Dict(x), Valeur::Dict(y)) => Rc::ptr_eq(x, y) || { let (x, y) = (x.t.borrow(), y.t.borrow()); x.len() == y.len() && x.iter().zip(y.iter()).all(|(p, q)| semblable(&p.0, &q.0, jumeaux) && semblable(&p.1, &q.1, jumeaux)) },
        (Valeur::Tableau(x), Valeur::Tableau(y)) => Rc::ptr_eq(x, y) || (x.forme == y.forme && x.nombres().iter().zip(y.nombres()).all(|(p, q)| (p - q).abs() < 1e-9)),
        _ => a.meme(b),
    }
}

thread_local! {
    static HORLOGE: Cell<u32> = const { Cell::new(1) };
    static PILE: RefCell<Vec<Annule>> = const { RefCell::new(Vec::new()) };
}
/// Époque présente : un contenant qui la porte a déjà déposé son état.
pub fn horloge() -> u32 { HORLOGE.with(Cell::get) }
pub fn avance() { HORLOGE.with(|h| h.set(h.get().wrapping_add(1).max(1))); }
/// À appeler avant tout changement : dépose l'état d'avant, une fois par époque.
pub fn note(epoque: &Cell<u32>, etat: impl FnOnce() -> Annule) { let h = horloge(); if epoque.replace(h) != h { let a = etat(); PILE.with(|p| p.borrow_mut().push(a)); } }

/// Ouvre une époque et rend la hauteur du journal, à laquelle on pourra revenir.
pub fn marque() -> usize { avance(); PILE.with(|p| p.borrow().len()) }
/// Défait tout ce qui a été noté au-dessus de `n`.
pub fn defait(n: usize) {
    let l = PILE.with(|p| { let mut p = p.borrow_mut(); if p.len() > n { p.split_off(n) } else { Vec::new() } });
    for mut a in l.into_iter().rev() { a.echange(); }
    avance();
}
/// Vrai si un contenant a changé depuis la marque.
pub fn change_depuis(n: usize, jumeaux: Jumeaux) -> bool { PILE.with(|p| p.borrow().get(n..).is_some_and(|l| l.iter().any(|a| a.differe(jumeaux)))) }
/// Pour revenir au début, seul compte le premier état déposé par chaque contenant : les suivants s'oublient.
pub fn resserre() { let l = PILE.with(|p| { let mut p = p.borrow_mut(); let mut vus = HashSet::new(); let (garde, oublie): (Vec<Annule>, Vec<Annule>) = p.drain(..).partition(|a| vus.insert(a.adresse())); *p = garde; oublie }); drop(l); }
pub fn hauteur() -> usize { PILE.with(|p| p.borrow().len()) }
/// Le journal d'une machine prend la place du précédent ; l'appeler une seconde fois le rend.
pub fn prete(l: &mut Vec<Annule>) { PILE.with(|p| std::mem::swap(&mut *p.borrow_mut(), l)); avance(); }
pub fn prend() -> Vec<Annule> { avance(); PILE.with(|p| std::mem::take(&mut *p.borrow_mut())) }

/// Changements de chaque moment d'une scène, dans l'ordre : on s'y déplace dans les deux sens.
#[derive(Default)]
pub struct Histoire { pub moments: Vec<Vec<Annule>>, ou: usize }
impl Histoire {
    pub fn ajoute(&mut self, l: Vec<Annule>) { self.moments.push(l); self.ou = self.moments.len(); }
    /// Ramène tous les contenants à leur état après `k` moments.
    pub fn va(&mut self, k: usize) {
        let k = k.min(self.moments.len());
        while self.ou > k { self.ou -= 1; for a in self.moments[self.ou].iter_mut().rev() { a.echange(); } }
        while self.ou < k { for a in &mut self.moments[self.ou] { a.echange(); } self.ou += 1; }
    }
}
