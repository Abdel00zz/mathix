//! Une simulation crée des objets à chaque pas : une étiquette refaite, une copie. Le ménage garde ceux que la scène
//! montre ou que l'auteur peut encore nommer, et rend la place des autres.
use super::interprete::Machine;
use super::valeurs::{Cellule, Cloture, Iter, Valeur};
use super::vm::Cadre;
use crate::scene::anime::{Anim, Geste, Preparee};
use crate::scene::objet::{Donnees, Id, Monde};
use std::collections::HashSet;
use std::rc::Rc;

#[derive(Default)]
struct Tour { vus: HashSet<usize>, objets: Vec<Id>,
    /// Valeurs qui restent à parcourir : une longue chaîne ne descend pas dans la pile.
    reste: Vec<Valeur> }
impl Tour {
    fn neuf<T: ?Sized>(&mut self, p: *const T) -> bool { self.vus.insert(p.cast::<u8>() as usize) }
    fn cellule(&mut self, c: &Rc<Cellule>) { if self.neuf(Rc::as_ptr(c)) { self.valeur(&c.v.borrow()); } }
    fn cloture(&mut self, f: &Rc<Cloture>) {
        if !self.neuf(Rc::as_ptr(f)) { return; }
        for c in &f.captures { self.cellule(c); }
        for v in f.defauts.iter().flatten() { self.valeur(v); }
        for (_, v) in f.attributs.borrow().iter() { self.valeur(v); }
    }
    fn cadre(&mut self, c: &Cadre) { self.cloture(&c.f); }
    fn valeur(&mut self, v: &Valeur) { if let Valeur::Objet(i) = v { self.objets.push(*i); } else if v.contient() || matches!(v, Valeur::Animateur(_) | Valeur::Anim(_) | Valeur::Classe(_)) { self.reste.push(v.clone()); } }
    fn finis(&mut self) { while let Some(v) = self.reste.pop() { self.parcourt(&v); } }
    fn parcourt(&mut self, v: &Valeur) {
        match v {
            Valeur::Objet(i) => self.objets.push(*i),
            Valeur::Liste(l) => if self.neuf(Rc::as_ptr(l)) { for v in l.borrow().iter() { self.valeur(v); } },
            Valeur::Tuple(l) => if self.neuf(Rc::as_ptr(l)) { for v in l.iter() { self.valeur(v); } },
            Valeur::Dict(d) | Valeur::Ensemble(d) => if self.neuf(Rc::as_ptr(d)) { for (k, v) in d.borrow().iter() { self.valeur(k); self.valeur(v); } if let Some(f) = &d.defaut { self.valeur(f); } },
            Valeur::Fonction(f) => self.cloture(f),
            Valeur::Methode(m) => if self.neuf(Rc::as_ptr(m)) { self.valeur(&m.0); },
            Valeur::Liee(l) => if self.neuf(Rc::as_ptr(l)) { self.valeur(&l.0); for v in l.1.iter().chain(l.2.iter().map(|x| &x.1)) { self.valeur(v); } },
            Valeur::Animateur(a) => self.objets.extend([a.objet, a.cible]),
            Valeur::Anim(a) => self.anim(a),
            Valeur::Classe(c) => if self.neuf(Rc::as_ptr(c)) { for (_, v) in c.valeurs.borrow().iter() { self.valeur(v); } },
            Valeur::Instance(i) => if self.neuf(Rc::as_ptr(i)) { for (_, v) in i.champs.borrow().iter() { self.valeur(v); } self.valeur(&Valeur::Classe(i.classe.clone())); },
            Valeur::Super(s) => self.valeur(&s.0),
            Valeur::Case(c) => self.cellule(c),
            Valeur::Iter(i) => if self.neuf(Rc::as_ptr(i)) { self.suite(&i.i.borrow()); },
            _ => {}
        }
    }
    /// Une animation garde ses objets, ses fonctions, et les champs que l'auteur lui a donnés.
    fn anim(&mut self, a: &Anim) {
        self.objets.extend(a.objet);
        match &a.geste {
            Geste::Groupe { anims, .. } => for a in anims { self.anim(a); },
            Geste::Passe(a, b) => { self.anim(a); self.anim(b); }
            Geste::Auteur(i, a) => { self.valeur(&Valeur::Instance(i.clone())); self.anim(a); }
            Geste::Rappel(f, _) | Geste::Homotopie(f, _) | Geste::Flot(f, _) => self.valeur(f),
            Geste::Transforme { cible, .. } | Geste::Termes { cible, .. } | Geste::FonduVers { cible, .. } | Geste::Chemin(cible) => self.objets.push(*cible),
            _ => {}
        }
    }
    fn suite(&mut self, i: &Iter) {
        let mut va = |l: &[&Rc<super::valeurs::Iterateur>]| self.reste.extend(l.iter().map(|i| Valeur::Iter((*i).clone())));
        match i {
            Iter::Enumere(i, _) | Iter::Tranche(i, ..) | Iter::Chaine(i, None) => va(&[i]),
            Iter::Chaine(i, Some(j)) => va(&[i, j]),
            Iter::Zip(l, _) => va(&l.iter().collect::<Vec<_>>()),
            Iter::Suite(v, _) | Iter::Repete(v, _) | Iter::Objet(v) => self.valeur(v),
            Iter::Valeurs(l, _) => for v in l.iter() { self.valeur(v); },
            Iter::Applique(f, l) => { va(&l.iter().collect::<Vec<_>>()); self.valeur(f); }
            Iter::Filtre(f, i, _) | Iter::TantQue(f, i) | Iter::Des(f, i, _) => { va(&[i]); self.valeur(f); }
            Iter::Compte(a, b) | Iter::Appel(a, b) => { self.valeur(a); self.valeur(b); }
            Iter::Cycle(i, l, _) => { if let Some(i) = i { va(&[i]); } for v in l { self.valeur(v); } }
            Iter::Accumule(i, f, t) => { va(&[i]); for v in [f, t].into_iter().flatten() { self.valeur(v); } }
            Iter::Generateur(g) => { self.cadre(&g.0); for v in &g.1 { self.valeur(v); } }
            Iter::Fini | Iter::Plage(..) => {}
        }
    }
}

impl Machine {
    /// Rend la place des objets créés après `n0` que plus rien ne désigne, ni la scène, ni l'auteur, ni les animations en cours.
    pub fn menage(&mut self, avant: &Monde, anims: &[Preparee]) {
        // Ce qui existait avant ce moment reste ; une place alors libre a pu servir depuis.
        let n0 = avant.objets.len();
        let mut libre = vec![false; n0];
        for i in &avant.libres { libre[*i] = true; }
        let mut t = Tour::default();
        t.objets.extend((0..n0.min(self.monde.objets.len())).filter(|i| !libre[*i]));
        t.objets.extend(&self.monde.racines);
        t.objets.extend(&self.occupes);
        for v in self.monde.attributs.values() { t.valeur(v); }
        for c in &self.variables { t.cellule(c); }
        for (_, v) in self.decor.iter().flatten() { t.valeur(v); }
        for v in &self.pile { t.valeur(v); }
        for c in &self.cadres { t.cadre(c); }
        for p in anims { t.anim(&p.anim); }
        for (i, _) in &self.auteurs { t.valeur(&Valeur::Instance(i.clone())); }
        let mut vus = vec![false; self.monde.objets.len()];
        loop {
            t.finis();
            let Some(i) = t.objets.pop() else { break };
            if std::mem::replace(&mut vus[i], true) { continue; }
            let o = self.monde.objets[i].clone();
            t.objets.extend(&o.enfants);
            t.objets.extend(o.cible.iter().chain(&o.sauvegarde));
            for (_, v) in &o.attributs { t.valeur(v); }
            for (v, _) in &o.suiveurs { t.valeur(v); }
            match &o.donnees { Donnees::Loupe(j) => t.objets.push(*j), Donnees::Reperes(r) => t.objets.extend([Some(r.x), Some(r.y), r.z].into_iter().flatten()), Donnees::Courbe(c) => t.valeur(&c.f), _ => {} }
        }
        self.monde.libere(n0, &avant.libres, &vus);
    }
}
