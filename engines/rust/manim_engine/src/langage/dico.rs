//! Dictionnaires et ensembles : les clés gardent l'ordre d'arrivée, et se retrouvent sans parcourir la suite.
use super::journal::{self, Annule, horloge};
use super::valeurs::Valeur;
use std::cell::{Cell, Ref, RefCell, RefMut};
use std::rc::Rc;

/// En deçà, comparer une à une est plus rapide que calculer un rang.
const SEUIL: usize = 8;
const VIDE: u32 = u32::MAX;

#[derive(Clone, Default)]
pub struct Table { l: Vec<(Valeur, Valeur)>, rangs: Vec<u32> }
impl Table {
    pub fn iter(&self) -> std::slice::Iter<'_, (Valeur, Valeur)> { self.l.iter() }
    pub fn len(&self) -> usize { self.l.len() }
    pub fn is_empty(&self) -> bool { self.l.is_empty() }
    pub fn paires(&self) -> Vec<(Valeur, Valeur)> { self.l.clone() }
    pub fn paire(&self, k: usize) -> Option<&(Valeur, Valeur)> { self.l.get(k) }
    fn indexe(&mut self) {
        let n = (self.l.len() * 2 + 2).next_power_of_two();
        self.rangs.clear();
        self.rangs.resize(n, VIDE);
        for k in 0..self.l.len() { let mut i = self.l[k].0.empreinte() as usize & (n - 1); while self.rangs[i] != VIDE { i = (i + 1) & (n - 1); } self.rangs[i] = k as u32; }
    }
    pub fn cherche(&self, k: &Valeur) -> Option<usize> {
        super::profond::travaille(3);
        if self.rangs.is_empty() { return self.l.iter().position(|x| x.0.egal(k)); }
        let n = self.rangs.len();
        let mut i = k.empreinte() as usize & (n - 1);
        loop { let r = self.rangs[i]; if r == VIDE { return None; } if self.l[r as usize].0.egal(k) { return Some(r as usize); } i = (i + 1) & (n - 1); }
    }
    pub fn lit(&self, k: &Valeur) -> Option<&Valeur> { self.cherche(k).map(|i| &self.l[i].1) }
    pub fn pose(&mut self, k: Valeur, v: Valeur) {
        super::profond::travaille(6);
        if let Some(i) = self.cherche(&k) { self.l[i].1 = v; return; }
        self.l.push((k, v));
        if self.l.len() <= SEUIL { return; }
        let n = self.rangs.len();
        if self.l.len() * 2 > n { self.indexe(); return; }
        let r = self.l.len() - 1;
        let mut i = self.l[r].0.empreinte() as usize & (n - 1);
        while self.rangs[i] != VIDE { i = (i + 1) & (n - 1); }
        self.rangs[i] = r as u32;
    }
    pub fn retire(&mut self, k: &Valeur) -> Option<(Valeur, Valeur)> { let i = self.cherche(k)?; Some(self.retire_rang(i)) }
    pub fn retire_rang(&mut self, i: usize) -> (Valeur, Valeur) {
        super::profond::travaille(self.l.len() * 4);
        let x = self.l.remove(i);
        self.rangs.clear();
        if self.l.len() > SEUIL { self.indexe(); }
        x
    }
    pub fn vide(&mut self) { self.l.clear(); self.rangs.clear(); }
}
impl FromIterator<(Valeur, Valeur)> for Table { fn from_iter<T: IntoIterator<Item = (Valeur, Valeur)>>(l: T) -> Table { let mut t = Table::default(); for (k, v) in l { t.pose(k, v); } t } }

/// Un dictionnaire, ou un ensemble dont les valeurs ne servent pas. `defaut` : la fabrique d'un `defaultdict`.
pub struct Dico { pub t: RefCell<Table>, pub epoque: Cell<u32>, pub defaut: Option<Valeur> }
impl Drop for Dico { fn drop(&mut self) { let l = &mut self.t.get_mut().l; if l.iter().any(|x| x.0.contient() || x.1.contient()) { super::profond::jette(std::mem::take(l), |l, p| p.extend(l.into_iter().flat_map(|x| [x.0, x.1]))); } } }
impl Dico {
    pub fn new(t: Table) -> Rc<Dico> { Rc::new(Dico { t: RefCell::new(t), epoque: Cell::new(horloge()), defaut: None }) }
    pub fn avec_defaut(t: Table, d: Valeur) -> Rc<Dico> { Rc::new(Dico { t: RefCell::new(t), epoque: Cell::new(horloge()), defaut: Some(d) }) }
    pub fn borrow(&self) -> Ref<'_, Table> { self.t.borrow() }
    pub fn borrow_mut(self: &Rc<Dico>) -> RefMut<'_, Table> { journal::note(&self.epoque, || Annule::Dico(self.clone(), self.t.borrow().clone())); self.t.borrow_mut() }
}
/// Ordre dans lequel Python parcourt un ensemble d'entiers : selon leur place dans sa table.
pub fn ordre_ensemble(t: &Table) -> Vec<Valeur> {
    let mut l: Vec<Valeur> = t.iter().map(|x| x.0.clone()).collect();
    if l.len() < 2 || !l.iter().all(|x| matches!(x, Valeur::Ent(_) | Valeur::Bool(_))) { return l; }
    let mut n = 8usize;
    for k in 1..=l.len() { if k * 5 >= (n - 1) * 3 { n = (if k > 50_000 { k * 2 } else { k * 4 } + 1).next_power_of_two(); } }
    l.sort_by_key(|x| { let i = x.entier().unwrap_or(0); (if i == -1 { -2 } else { i }) as u64 as usize & (n - 1) });
    l
}
