//! La machine : elle suit les ordres écrits par `compile.rs`. Un appel de l'auteur empile un cadre, sans récursion en
//! Rust ; seules les fonctions rappelées par le moteur (suiveur, courbe, clé de tri) ouvrent une boucle à l'intérieur.
use super::compile::{B, C, Code, Op};
use super::interprete::{Args, Machine, Res};
use super::textes::formate;
use super::valeurs::{Cellule, Cloture, Champs, Iter, Iterateur, Valeur, calcule, liste, texte, tuple};
use crate::Erreur;
use std::rc::Rc;

/// Appels de l'auteur emboîtés, comme la limite de Python.
const CADRES_MAX: usize = 1000;
/// Appels du moteur emboîtés : chacun occupe la pile du système.
/// Le plus gourmand en prend près de 3 Ko, et un téléphone n'en laisse qu'un million.
const NATIFS_MAX: usize = 150;

/// Ce que rend un cadre : la valeur de `return`, ou l'objet que `__init__` vient de préparer.
#[derive(Clone)]
pub enum Rend { Valeur, Objet(Valeur),
    /// Une fonction qui se souvient : sa réponse est rangée à cette clé.
    Retient(Valeur, Rc<super::dico::Dico>),
    /// Générateur parcouru par la boucle du cadre d'en dessous, et l'endroit où elle va quand il a fini.
    Boucle(Rc<Iterateur>, u32),
    /// Générateur à qui le cadre d'en dessous laisse la parole : `yield from`.
    Relais(Rc<Iterateur>) }
#[derive(Clone)]
pub struct Cadre { pub f: Rc<Cloture>, pub ip: usize,
    /// Première case du cadre, et hauteur à laquelle ramener la pile à sa sortie.
    pub base: usize, pub retour: usize,
    /// Essais ouverts : où reprendre, et la hauteur de la pile au-dessus de la base.
    pub blocs: Vec<(u32, u32)>, pub rend: Rend }
pub enum Fin { Rend(Valeur), Produit(Valeur, Box<(Cadre, Vec<Valeur>)>) }

/// Comment appeler ce qu'un nom désigne chez un objet.
pub enum Membre { Methode(Rc<Cloture>, Valeur), Valeur(Valeur), Moteur }

impl Machine {
    fn sors(&mut self) -> Valeur { self.pile.pop().unwrap_or(Valeur::Rien) }
    fn sans_valeur<T>(&self, n: &str) -> Res<T> { self.faute(format!("« {n} » n'a pas encore de valeur ici.")) }

    /// Exécute les cadres placés au-dessus de `fond`.
    pub fn tourne(&mut self, fond: usize) -> Res<Fin> {
        if self.natifs >= NATIFS_MAX { let e = self.faute("Une fonction s'appelle elle-même sans fin."); while self.cadres.len() > fond { let c = self.cadres.pop().unwrap(); self.pile.truncate(c.retour); } return e; }
        self.natifs += 1;
        let r = loop { match self.marche(fond) { Ok(f) => break Ok(f), Err(e) => if let Err(e) = self.rattrape(e, fond) { break Err(e); } } };
        self.natifs -= 1;
        r
    }
    /// Cherche le `try` le plus proche au-dessus de `fond`. Sans lui, l'erreur continue vers celui qui a appelé.
    fn rattrape(&mut self, e: Erreur, fond: usize) -> Res<()> {
        let permis = self.rattrapable(&e);
        while self.cadres.len() > fond {
            let c = self.cadres.last_mut().unwrap();
            if permis && let Some((ou, haut)) = c.blocs.pop() {
                c.ip = ou as usize;
                let h = c.base + haut as usize;
                self.pile.truncate(h);
                let v = self.exception_de(e);
                self.pile.push(v);
                return Ok(());
            }
            let c = self.cadres.pop().unwrap();
            self.pile.truncate(c.retour);
        }
        Err(e)
    }

    /// Range les arguments posés sur la pile depuis `base` dans les cases de la fonction, puis ouvre son cadre.
    /// Rend faux si la fonction est un générateur : il attend alors au sommet de la pile, sans avoir commencé.
    pub fn entre(&mut self, f: &Rc<Cloture>, base: usize, retour: usize, rend: Rend, nommes: Vec<(Rc<str>, Valeur)>) -> Res<bool> {
        let code = &f.code;
        let (np, n) = (code.params.len(), self.pile.len() - base);
        if !nommes.is_empty() || code.reste || code.cles || n > code.places || n < np {
            if let Err(e) = self.lie(f, base, nommes) { self.pile.truncate(retour); return Err(e); }
        }
        if self.cadres.len() >= CADRES_MAX { self.pile.truncate(retour); return self.faute("Une fonction s'appelle elle-même sans fin."); }
        self.pile.resize(base + code.cases.len(), Valeur::Absent);
        for k in &code.boites { let k = base + *k as usize; let v = std::mem::replace(&mut self.pile[k], Valeur::Rien); self.pile[k] = Valeur::Case(Cellule::new(v)); }
        let mut c = Cadre { f: f.clone(), ip: 0, base, retour, blocs: Vec::new(), rend };
        if code.produit {
            let cases = self.pile.split_off(base);
            self.pile.truncate(retour);
            (c.base, c.retour) = (0, 0);
            self.pile.push(Valeur::Iter(Iterateur::new(Iter::Generateur(Box::new((c, cases))))));
            return Ok(false);
        }
        self.cadres.push(c);
        Ok(true)
    }
    fn lie(&mut self, f: &Rc<Cloture>, base: usize, mut nommes: Vec<(Rc<str>, Valeur)>) -> Res<()> {
        let code = &f.code;
        let mut places = self.pile.split_off(base).into_iter();
        for (k, n) in code.params.iter().enumerate() {
            let place = if k < code.places { places.next() } else { None };
            let nomme = nommes.iter().position(|x| x.0 == *n).map(|i| nommes.remove(i).1);
            if place.is_some() && nomme.is_some() { return self.faute(format!("« {n} » est donné deux fois à {}.", code.nom)); }
            match place.or(nomme).or_else(|| f.defauts[k].clone()) { Some(v) => self.pile.push(v), None => return self.faute(format!("Il manque « {n} » à l'appel de {}.", code.nom)) }
        }
        let reste: Vec<Valeur> = places.collect();
        if code.reste { self.pile.push(tuple(reste)); } else if !reste.is_empty() { return self.faute(format!("{} attend {} valeur(s) au plus.", code.nom, code.places)); }
        if code.cles { self.pile.push(super::valeurs::dico(nommes.into_iter().map(|(k, v)| (Valeur::Texte(k), v)).collect())); } else if let Some((n, _)) = nommes.first() { return self.faute(format!("{} n'a pas de réglage « {n} ».", code.nom)); }
        Ok(())
    }
    /// Appelle une fonction de l'auteur depuis le moteur.
    pub fn execute(&mut self, f: &Rc<Cloture>, moi: Option<Valeur>, a: Args, rend: Rend) -> Res<Valeur> {
        let (haut, fond, ligne) = (self.pile.len(), self.cadres.len(), self.ligne);
        self.pile.extend(moi);
        self.pile.extend(a.p);
        if !self.entre(f, haut, haut, rend, a.n)? { return Ok(self.sors()); }
        let r = self.tourne(fond)?;
        self.ligne = ligne;
        match r { Fin::Rend(v) => Ok(v), Fin::Produit(..) => self.faute("« yield » inattendu.") }
    }
    /// Lève une exception là où un générateur attend : `throw`, `close`, ou un « with » qui finit mal.
    pub fn jette_dans(&mut self, it: &Rc<Iterateur>, e: Valeur) -> Res<Option<Valeur>> {
        let g = std::mem::replace(&mut *it.change(), Iter::Fini);
        let Iter::Generateur(g) = g else { return self.leve(e) };
        let (mut c, cases) = *g;
        let (haut, fond) = (self.pile.len(), self.cadres.len());
        self.pile.extend(cases);
        (c.base, c.retour) = (haut, haut);
        if c.ip == 0 { c.blocs.clear(); }
        self.cadres.push(c);
        let Err(e) = self.leve::<()>(e) else { return Ok(None) };
        self.rattrape(e, fond)?;
        match self.tourne(fond)? {
            Fin::Produit(v, g) => { *it.change() = Iter::Generateur(g); Ok(Some(v)) }
            Fin::Rend(v) => { self.rendu = v; Ok(None) }
        }
    }
    /// Fait avancer un générateur jusqu'à sa prochaine valeur. `None` : il a fini.
    pub fn reprend(&mut self, it: &Rc<Iterateur>, envoi: Valeur) -> Res<Option<Valeur>> {
        let g = std::mem::replace(&mut *it.change(), Iter::Fini);
        let Iter::Generateur(g) = g else { *it.change() = g; return Ok(None) };
        let (mut c, cases) = *g;
        let (haut, fond) = (self.pile.len(), self.cadres.len());
        self.pile.extend(cases);
        if c.ip > 0 && !matches!(c.f.code.ops[c.ip], Op::ProduitDe) { self.pile.push(envoi); }
        (c.base, c.retour) = (haut, haut);
        self.cadres.push(c);
        match self.tourne(fond)? {
            Fin::Produit(v, g) => { *it.change() = Iter::Generateur(g); Ok(Some(v)) }
            Fin::Rend(v) => { self.rendu = v; Ok(None) }
        }
    }

    fn marche(&mut self, fond: usize) -> Res<Fin> {
        let c = self.cadres.last().unwrap();
        let (mut code, mut f, mut ip, mut base): (Rc<Code>, Rc<Cloture>, usize, usize) = (c.f.code.clone(), c.f.clone(), c.ip, c.base);
        macro_rules! situe { () => { self.ligne = code.lignes[ip - 1] as usize } }
        macro_rules! garde { () => { self.cadres.last_mut().unwrap().ip = ip } }
        macro_rules! reprend { () => {{ let c = self.cadres.last().unwrap(); ip = c.ip; base = c.base; f = c.f.clone(); code = f.code.clone(); }} }
        macro_rules! saute { ($k:expr) => {{ let k = $k as usize; if k < ip { situe!(); self.pas((ip - k) as u64)?; } ip = k; }} }
        loop {
            let op = code.ops[ip];
            ip += 1;
            match op {
                Op::Const(k) => self.pile.push(code.consts[k as usize].clone()),
                Op::Local(k) => { let v = self.pile[base + k as usize].clone(); if let Valeur::Absent = v { situe!(); return self.sans_valeur(&code.cases[k as usize]); } self.pile.push(v); }
                Op::Cellule(k) => { let Valeur::Case(c) = &self.pile[base + k as usize] else { unreachable!() }; let v = c.lit(); if let Valeur::Absent = v { situe!(); return self.sans_valeur(&code.cases[k as usize]); } self.pile.push(v); }
                Op::Capture(k) => { let v = f.captures[k as usize].lit(); if let Valeur::Absent = v { situe!(); return self.faute("Une variable partagée est lue avant d'avoir une valeur."); } self.pile.push(v); }
                Op::Globale(k) => {
                    let v = self.variables[k as usize].lit();
                    if let Valeur::Absent = v { situe!(); let v = self.integre(k as usize)?; self.pile.push(v); } else { self.pile.push(v); }
                }
                Op::PoseLocal(k) => { let v = self.sors(); let _ancien = std::mem::replace(&mut self.pile[base + k as usize], v); }
                Op::PoseCellule(k) => { let v = self.sors(); let Valeur::Case(c) = &self.pile[base + k as usize] else { unreachable!() }; c.pose(v); }
                Op::PoseCelluleNeuve(k) | Op::PoseNeuve(k) => { let v = self.sors(); self.pile[base + k as usize] = Valeur::Case(Cellule::new(v)); }
                Op::Renouvelle(k) => if let Valeur::Case(_) = self.pile[base + k as usize] { self.pile[base + k as usize] = Valeur::Case(Cellule::new(Valeur::Absent)); },
                Op::PoseCapture(k) => { let v = self.sors(); f.captures[k as usize].pose(v); }
                Op::PoseGlobale(k) => { let v = self.sors(); self.variables[k as usize].pose(v); }
                Op::EffaceLocal(k) => { if let Valeur::Absent = self.pile[base + k as usize] { situe!(); return self.sans_valeur(&code.cases[k as usize]); } self.pile[base + k as usize] = Valeur::Absent; }
                Op::EffaceCellule(k) => if let Valeur::Case(c) = &self.pile[base + k as usize] { c.pose(Valeur::Absent); },
                Op::EffaceCapture(k) => f.captures[k as usize].pose(Valeur::Absent),
                Op::EffaceGlobale(k) => self.variables[k as usize].pose(Valeur::Absent),

                Op::Attribut(k) => {
                    let o = self.sors();
                    let n = &code.noms[k as usize];
                    // Le champ d'un objet de l'auteur, sans détour.
                    if let Valeur::Instance(i) = &o && let Some(v) = i.lit(n) { self.pile.push(v); continue; }
                    situe!();
                    let v = self.attribut(&o, n)?;
                    self.pile.push(v);
                }
                Op::PoseAttribut(k) => { situe!(); let o = self.sors(); let v = self.sors(); self.pose_attribut(&o, &code.noms[k as usize], v)?; }
                Op::EffaceAttribut(k) => { situe!(); let o = self.sors(); self.efface_attribut(&o, &code.noms[k as usize])?; }
                Op::Indice => {
                    let k = self.sors();
                    let o = self.sors();
                    if let (Valeur::Liste(l), Valeur::Ent(i)) = (&o, &k) { let l = l.borrow(); let j = if *i < 0 { *i + l.len() as i64 } else { *i }; if let Some(v) = usize::try_from(j).ok().and_then(|j| l.get(j)) { self.pile.push(v.clone()); continue; } }
                    situe!();
                    let v = self.indice(&o, &k)?;
                    self.pile.push(v);
                }
                Op::PoseIndice => { situe!(); let k = self.sors(); let o = self.sors(); let v = self.sors(); self.pose_indice(&o, k, v)?; }
                Op::EffaceIndice => { situe!(); let k = self.sors(); let o = self.sors(); self.efface_indice(&o, &k)?; }
                Op::Binaire(b) => {
                    let y = self.sors();
                    let x = self.pile.last_mut().unwrap();
                    if let Some(r) = eclair(b, x, &y) { *x = r; continue; }
                    let x = self.sors();
                    situe!();
                    let v = self.opere(b, &x, &y, false)?;
                    self.pile.push(v);
                }
                Op::Augmente(b) => {
                    let y = self.sors();
                    let x = self.pile.last_mut().unwrap();
                    if let Some(r) = eclair(b, x, &y) { *x = r; continue; }
                    let x = self.sors();
                    situe!();
                    let v = self.opere(b, &x, &y, true)?;
                    self.pile.push(v);
                }
                Op::Compare(c) => {
                    let y = self.sors();
                    let x = self.sors();
                    let o = match (&x, &y) { (Valeur::Ent(a), Valeur::Ent(b)) => Some(a.cmp(b)), (Valeur::Reel(a), Valeur::Reel(b)) => a.partial_cmp(b), (Valeur::Reel(a), Valeur::Ent(b)) => a.partial_cmp(&(*b as f64)), (Valeur::Ent(a), Valeur::Reel(b)) => (*a as f64).partial_cmp(b), _ => None };
                    if let Some(o) = o { let r = match c { C::Egal => o.is_eq(), C::Different => o.is_ne(), C::Inf => o.is_lt(), C::Sup => o.is_gt(), C::InfEgal => o.is_le(), C::SupEgal => o.is_ge(), C::Est => o.is_eq() && x.meme(&y), C::NEstPas => !x.meme(&y), _ => { situe!(); return self.faute(format!("On ne peut pas parcourir {}.", y.genre())); } }; self.pile.push(Valeur::Bool(r)); continue; }
                    situe!();
                    let v = self.compare(c, &x, &y)?;
                    self.pile.push(v);
                }
                Op::Moins => { let x = self.sors(); let v = match x { Valeur::Reel(x) => Valeur::Reel(-x), Valeur::Ent(n) if n != i64::MIN => Valeur::Ent(-n), x => { situe!(); self.oppose(&x)? } }; self.pile.push(v); }
                Op::Plus => { let x = self.sors(); situe!(); let v = match self.speciale(&x, "__pos__", Vec::new())? { Some(v) => v, None if x.nombre().is_some() || matches!(x, Valeur::Tableau(_) | Valeur::Complexe(..) | Valeur::Exact(_)) => x, None => return self.faute(format!("« + » ne s'applique pas à {}.", x.genre())) }; self.pile.push(v); }
                Op::Inverse => { let x = self.sors(); situe!(); let v = self.inverse(&x)?; self.pile.push(v); }
                Op::Non => { let x = self.sors(); let b = if let Valeur::Bool(b) = x { b } else { situe!(); self.verite(&x)? }; self.pile.push(Valeur::Bool(!b)); }

                Op::Saute(k) => saute!(k),
                Op::SiFaux(k) => { let x = self.sors(); let b = if let Valeur::Bool(b) = x { b } else { situe!(); self.verite(&x)? }; if !b { saute!(k); } }
                Op::SiVrai(k) => { let x = self.sors(); let b = if let Valeur::Bool(b) = x { b } else { situe!(); self.verite(&x)? }; if b { saute!(k); } }
                Op::GardeSiFaux(k) => { let x = self.pile.last().unwrap().clone(); situe!(); if self.verite(&x)? { self.pile.pop(); } else { ip = k as usize; } }
                Op::GardeSiVrai(k) => { let x = self.pile.last().unwrap().clone(); situe!(); if self.verite(&x)? { ip = k as usize; } else { self.pile.pop(); } }

                Op::Iter => { let x = self.sors(); if let Valeur::Iter(_) = x { self.pile.push(x); continue; } situe!(); let i = self.parcours(&x)?; self.pile.push(Valeur::Iter(i)); }
                Op::Suivant(k) => {
                    let Some(Valeur::Iter(i)) = self.pile.last() else { unreachable!() };
                    let i = i.clone();
                    situe!();
                    garde!();
                    if self.ouvre_generateur(&i, Rend::Boucle(i.clone(), k))? { reprend!(); continue; }
                    match self.suivant(&i)? { Some(v) => self.pile.push(v), None => { self.pile.pop(); ip = k as usize; } }
                }
                Op::Liste(n) => { let k = self.pile.len() - n as usize; let l = self.pile.split_off(k); self.pile.push(liste(l)); }
                Op::Tuple(n) => { let k = self.pile.len() - n as usize; let l = self.pile.split_off(k); self.pile.push(tuple(l)); }
                Op::Ensemble(_) => self.pile.push(super::valeurs::ensemble([])),
                Op::Dict(n) => {
                    let k = self.pile.len() - 2 * n as usize;
                    let mut l = self.pile.split_off(k).into_iter();
                    let d = super::dico::Dico::new(super::dico::Table::default());
                    if n > 0 { situe!(); }
                    while let (Some(k), Some(v)) = (l.next(), l.next()) { let k = self.cle(k, &d)?; d.t.borrow_mut().pose(k, v); }
                    self.pile.push(Valeur::Dict(d));
                }
                Op::Tranche => { let (c, b, a) = (self.sors(), self.sors(), self.sors()); situe!(); if [&a, &b, &c].iter().any(|v| fin(v)) { self.pile.push(tuple(vec![Valeur::Interne("tranche".into()), a, b, c])); continue; } let mut r = [None; 3]; for (r, v) in r.iter_mut().zip([a, b, c]) { if !matches!(v, Valeur::Rien) { *r = Some(self.entier(&v)?); } } self.pile.push(Valeur::Tranche(Rc::new(r))); }
                Op::Ajoute(n) => { let v = self.sors(); let k = self.pile.len() - 1 - n as usize; if let Valeur::Liste(l) = &self.pile[k] { l.borrow_mut().push(v); } }
                Op::AjouteEnsemble(n) => { let v = self.sors(); let k = self.pile.len() - 1 - n as usize; if let Valeur::Ensemble(l) = &self.pile[k] { let l = l.clone(); situe!(); let v = self.cle(v, &l)?; l.borrow_mut().pose(v, Valeur::Rien); } }
                Op::AjouteDict(n) => { let v = self.sors(); let c = self.sors(); let k = self.pile.len() - 1 - n as usize; if let Valeur::Dict(l) = &self.pile[k] { let l = l.clone(); situe!(); let c = self.cle(c, &l)?; l.borrow_mut().pose(c, v); } }
                Op::Etend => { situe!(); let v = self.sors(); let e = self.elements(&v)?; match self.pile.last() { Some(Valeur::Liste(l)) => l.borrow_mut().extend(e), Some(Valeur::Ensemble(l)) => { let mut t = l.borrow_mut(); for x in e { t.pose(x, Valeur::Rien); } } _ => {} } }
                Op::EtendDict => {
                    situe!();
                    let v = self.sors();
                    let l = match &v { Valeur::Dict(d) => d.borrow().paires(), v => return self.faute(format!("Un dictionnaire est attendu après « ** », pas {}.", v.genre())) };
                    if let Some(Valeur::Dict(d)) = self.pile.last() { let mut d = d.borrow_mut(); for (k, v) in l { d.pose(k, v); } }
                }
                Op::Depaquete(n) => {
                    let v = self.sors();
                    let n = n as usize;
                    if let Valeur::Tuple(l) = &v && l.len() == n { self.pile.extend(l.iter().rev().cloned()); continue; }
                    situe!();
                    let mut e = if let Valeur::Iter(i) = &v { self.premiers(i, n + 1)? } else { self.elements(&v)? };
                    if e.len() != n { return self.faute(format!("{n} noms pour {} valeurs.", if e.len() > n && matches!(v, Valeur::Iter(_)) { format!("plus de {n}") } else { e.len().to_string() })); }
                    e.reverse();
                    self.pile.append(&mut e);
                }
                Op::DepaqueteEtoile(a, b) => {
                    situe!();
                    let v = self.sors();
                    let mut e = self.elements(&v)?;
                    let (a, b) = (a as usize, b as usize);
                    if e.len() < a + b { return self.faute(format!("Au moins {} valeurs sont attendues, {} trouvée(s).", a + b, e.len())); }
                    let fin = e.split_off(e.len() - b);
                    let milieu = e.split_off(a);
                    self.pile.extend(fin.into_iter().rev());
                    self.pile.push(liste(milieu));
                    self.pile.extend(e.into_iter().rev());
                }
                Op::Depile => { self.pile.pop(); }
                Op::Jette => if let Valeur::Animateur(_) = self.sors() { situe!(); self.avise("Cette animation n'est jamais jouée : placez-la dans self.play."); },
                Op::Double => { let v = self.pile.last().unwrap().clone(); self.pile.push(v); }
                Op::Double2 => { let k = self.pile.len() - 2; let (a, b) = (self.pile[k].clone(), self.pile[k + 1].clone()); self.pile.push(a); self.pile.push(b); }
                Op::Echange => { let k = self.pile.len(); self.pile.swap(k - 1, k - 2); }
                Op::Monte3 => { let v = self.sors(); let k = self.pile.len() - 2; self.pile.insert(k, v); }

                Op::Appel(n) => {
                    let i = self.pile.len() - n as usize - 1;
                    situe!();
                    garde!();
                    if self.lance(i, Vec::new(), None)? { reprend!(); }
                }
                Op::AppelNomme(n, k) => {
                    let noms = &code.appels[k as usize];
                    let i = self.pile.len() - n as usize - 1;
                    let v = self.pile.split_off(self.pile.len() - noms.len());
                    situe!();
                    garde!();
                    if self.lance(i, noms.iter().cloned().zip(v).collect(), None)? { reprend!(); }
                }
                Op::AppelMethode(n, k) => {
                    let i = self.pile.len() - n as usize - 1;
                    let nom = &code.noms[k as usize];
                    // « np.sin(x) » : la fonction s'applique sans rien préparer.
                    if n == 1 && let Valeur::Module(m) = self.pile[i] && let Some(g) = super::python::reelle_de(m, nom) && let Some(x) = match &self.pile[i + 1] { Valeur::Reel(x) => Some(*x), Valeur::Ent(x) if !super::numpy::garde_entier(nom) => Some(*x as f64), _ => None } { let y = g(x); if y.is_finite() || m == "np" { self.pile.truncate(i); self.pile.push(Valeur::Reel(y)); continue; } }
                    situe!();
                    garde!();
                    if self.lance(i, Vec::new(), Some(nom))? { reprend!(); }
                }
                Op::AppelMethodeNomme(n, k) => {
                    let (nom, noms) = code.appels[k as usize].split_first().unwrap();
                    let i = self.pile.len() - n as usize - 1;
                    let v = self.pile.split_off(self.pile.len() - noms.len());
                    situe!();
                    garde!();
                    if self.lance(i, noms.iter().cloned().zip(v).collect(), Some(nom))? { reprend!(); }
                }
                Op::AppelVariable => {
                    let (d, l) = (self.sors(), self.sors());
                    let i = self.pile.len() - 1;
                    situe!();
                    garde!();
                    let mut nommes = Vec::new();
                    if let Valeur::Dict(d) = d { for (k, v) in d.borrow().iter() { nommes.push((self.chaine(k)?, v.clone())); } }
                    if let Valeur::Liste(l) = l { self.pile.extend(l.borrow().iter().cloned()); }
                    if self.lance(i, nommes, None)? { reprend!(); }
                }
                Op::Fonction(k) => {
                    let c = code.codes[k as usize].clone();
                    let mut defauts: Vec<Option<Valeur>> = c.avec_defaut.iter().rev().map(|a| a.then(|| self.sors())).collect();
                    defauts.reverse();
                    let captures = self.capture(&c, &f, base);
                    self.pile.push(Valeur::Fonction(Rc::new(Cloture { code: c, captures, defauts, attributs: Default::default() })));
                }
                Op::Classe(n, k) => {
                    situe!();
                    garde!();
                    let parents = self.pile.split_off(self.pile.len() - n as usize);
                    let c = code.codes[k as usize].clone();
                    let captures = self.capture(&c, &f, base);
                    let corps = Rc::new(Cloture { code: c, captures, defauts: Vec::new(), attributs: Default::default() });
                    self.execute(&corps, None, Args::default(), Rend::Valeur)?;
                    situe!();
                    let Some((champs, case)) = self.classe_lue.take() else { return self.faute("Classe illisible.") };
                    let v = self.classe(&corps.code, parents, champs)?;
                    case.pose(v.clone());
                    self.pile.push(v);
                }
                Op::FinClasse => {
                    let mut l = Vec::new();
                    let mut case = None;
                    for (k, n) in code.cases.iter().enumerate() {
                        let v = match &self.pile[base + k] { Valeur::Case(c) => if &**n == "__class__" { case = Some(c.clone()); continue } else { c.lit() }, v => v.clone() };
                        if !n.is_empty() && !matches!(v, Valeur::Absent) { l.push((n.clone(), v)); }
                    }
                    self.classe_lue = case.map(|c| (Champs::from(l), c));
                    self.pile.push(Valeur::Rien);
                    if let Some(r) = self.revient(fond) { return Ok(r); }
                    reprend!();
                }
                Op::Retour => { if let Some(r) = self.revient(fond) { return Ok(r); } reprend!(); }
                Op::Produit => { let v = self.sors(); garde!(); if let Some(r) = self.donne(v) { return Ok(r); } reprend!(); }
                Op::ProduitDe => {
                    let Some(Valeur::Iter(i)) = self.pile.last() else { unreachable!() };
                    let i = i.clone();
                    situe!();
                    garde!();
                    if self.ouvre_generateur(&i, Rend::Relais(i.clone()))? { reprend!(); continue; }
                    match self.suivant(&i)? {
                        Some(v) => { self.cadres.last_mut().unwrap().ip -= 1; if let Some(r) = self.donne(v) { return Ok(r); } reprend!(); }
                        None => { self.pile.pop(); let v = std::mem::replace(&mut self.rendu, Valeur::Rien); self.pile.push(v); }
                    }
                }
                Op::Essaie(k) => { let h = (self.pile.len() - base) as u32; self.cadres.last_mut().unwrap().blocs.push((k, h)); }
                Op::FinEssai => { self.cadres.last_mut().unwrap().blocs.pop(); }
                Op::EstDe => { situe!(); let g = self.sors(); let e = self.sors(); let b = self.exception_est(&e, &g)?; self.pile.push(Valeur::Bool(b)); }
                Op::Leve => { situe!(); let v = self.sors(); return self.leve(v); }
                Op::Affirme(m) => { situe!(); let s = if m { let v = self.sors(); self.ecrit(&v)? } else { String::new() }; return self.leve_nommee("AssertionError", if s.is_empty() { "Une condition affirmée est fausse.".into() } else { s }); }
                Op::Entre => { situe!(); garde!(); let c = self.sors(); let v = self.entre_dans(&c)?; self.pile.push(v); }
                Op::Sort(avec) => {
                    situe!();
                    garde!();
                    let c = self.sors();
                    let e = if avec { self.sors() } else { Valeur::Rien };
                    let b = self.sort_de(&c, &e)?;
                    if avec { self.pile.push(Valeur::Bool(b)); }
                }
                Op::Formate(m) => {
                    situe!();
                    let s = if m & 1 != 0 { let v = self.sors(); self.chaine(&v)? } else { "".into() };
                    let mut v = self.sors();
                    if m & 2 != 0 { v = texte(self.represente(&v)?); } else if m & 4 != 0 { v = texte(self.ecrit(&v)?); }
                    let v = if s.is_empty() { if let Valeur::Texte(_) = v { v } else { texte(self.ecrit(&v)?) } } else if let Some(r) = self.speciale(&v, "__format__", vec![Valeur::Texte(s.clone())])? { r } else { texte(formate(&v, &s).or_else(|m| self.faute(m))?) };
                    self.pile.push(v);
                }
                Op::Compose(n) => { let k = self.pile.len() - n as usize; let mut s = String::new(); for v in self.pile.drain(k..) { if let Valeur::Texte(t) = v { s.push_str(&t); } } self.pile.push(texte(s)); }
                Op::Super => { situe!(); let moi = self.sors(); let c = self.sors(); let Valeur::Classe(c) = c else { return self.faute("super() ne s'emploie que dans une méthode.") }; self.pile.push(Valeur::Super(Rc::new((moi, c)))); }
                Op::Surveille(k) => if let Some(Valeur::Objet(_)) = self.pile.last() { situe!(); let n = &code.noms[k as usize]; self.avise(format!("« {n} » remplace un nom de Manim.")); },
                Op::EstSuite(n, etoile) => { let v = self.sors(); let l = match &v { Valeur::Liste(l) => Some(l.borrow().len()), Valeur::Tuple(l) => Some(l.len()), Valeur::Tableau(t) => Some(t.len()), Valeur::Plage(p) => Some(p.len()), Valeur::Instance(i) => i.nuplet().map(|l| l.len()), _ => None }; self.pile.push(Valeur::Bool(l.is_some_and(|l| if etoile { l >= n as usize } else { l == n as usize }))); }
                Op::EstDict => { let v = self.sors(); self.pile.push(Valeur::Bool(matches!(v, Valeur::Dict(_)))); }
                Op::EstClasse => { situe!(); let c = self.sors(); let v = self.sors(); let b = self.est_de(&v, &c)?; self.pile.push(Valeur::Bool(b)); }
                Op::Champ(k) => {
                    situe!();
                    let v = self.sors();
                    let r = match &v { Valeur::Instance(i) => { let n = match i.classe.donnees() { Some(d) => d.champs.get(k as usize).map(|c| c.nom.clone()), None => match i.classe.cherche("__match_args__") { Some(l) => self.elements(&l)?.get(k as usize).and_then(|v| if let Valeur::Texte(s) = v { Some(s.clone()) } else { None }), None => None } }; match n { Some(n) => self.attribut(&v, &n)?, None => return self.faute("Ce motif demande plus de champs que la classe n'en a.") } } v if k == 0 => v.clone(), _ => return self.faute("Ce motif demande plus de champs que la classe n'en a.") };
                    self.pile.push(r);
                }
                Op::Contient => { let k = self.sors(); let d = self.sors(); let b = matches!(&d, Valeur::Dict(d) if d.borrow().cherche(&k).is_some()); self.pile.push(Valeur::Bool(b)); }
            }
        }
    }
    /// Place le cadre d'un générateur au-dessus de celui qui le parcourt : la machine y continue, sans récursion.
    /// Rend faux si cette suite n'est pas un générateur.
    fn ouvre_generateur(&mut self, i: &Rc<Iterateur>, rend: Rend) -> Res<bool> {
        if !matches!(&*i.i.borrow(), Iter::Generateur(_)) { return Ok(false); }
        if self.cadres.len() >= CADRES_MAX { return self.faute("Une fonction s'appelle elle-même sans fin."); }
        let Iter::Generateur(g) = std::mem::replace(&mut *i.change(), Iter::Fini) else { unreachable!() };
        let (mut c, cases) = *g;
        let haut = self.pile.len();
        self.pile.extend(cases);
        if c.ip > 0 && !matches!(c.f.code.ops[c.ip], Op::ProduitDe) { self.pile.push(Valeur::Rien); }
        (c.base, c.retour, c.rend) = (haut, haut, rend);
        self.cadres.push(c);
        Ok(true)
    }
    /// « yield » : met le cadre au repos et donne `v` à qui l'attend. Rend quelque chose si c'est le moteur qui attend.
    fn donne(&mut self, v: Valeur) -> Option<Fin> {
        loop {
            let mut c = self.cadres.pop().unwrap();
            let cases = self.pile.split_off(c.base);
            (c.base, c.retour) = (0, 0);
            match std::mem::replace(&mut c.rend, Rend::Valeur) {
                Rend::Boucle(i, _) => { *i.change() = Iter::Generateur(Box::new((c, cases))); self.pile.push(v); return None; }
                // Celui qui laissait la parole donne à son tour la même valeur, et reprendra au même endroit.
                Rend::Relais(i) => { *i.change() = Iter::Generateur(Box::new((c, cases))); self.cadres.last_mut().unwrap().ip -= 1; }
                _ => return Some(Fin::Produit(v, Box::new((c, cases)))),
            }
        }
    }
    /// Ferme le cadre au sommet. Rend sa valeur si c'est lui qu'attendait le moteur, sinon la pose sur la pile.
    fn revient(&mut self, fond: usize) -> Option<Fin> {
        let v = self.sors();
        let c = self.cadres.pop().unwrap();
        if self.decor.is_none() && &*c.f.code.nom == "construct" { self.decor = Some(self.noms_du_cadre(&c)); }
        self.pile.truncate(c.retour);
        let v = match c.rend { Rend::Valeur => v, Rend::Objet(o) => o, Rend::Retient(k, d) => { d.borrow_mut().pose(k, v.clone()); v }
            Rend::Boucle(_, fin) => { self.pile.pop(); self.cadres.last_mut().unwrap().ip = fin as usize; return None; }
            Rend::Relais(_) => { self.pile.pop(); self.pile.push(v); return None; }
        };
        if self.cadres.len() == fond { return Some(Fin::Rend(v)); }
        self.pile.push(v);
        None
    }
    fn noms_du_cadre(&self, c: &Cadre) -> Vec<(Rc<str>, Valeur)> {
        c.f.code.cases.iter().enumerate().filter(|x| !x.1.is_empty()).map(|(k, n)| (n.clone(), match &self.pile[c.base + k] { Valeur::Case(c) => c.lit(), v => v.clone() })).filter(|x| !matches!(x.1, Valeur::Absent)).collect()
    }
    fn capture(&self, c: &Rc<Code>, f: &Rc<Cloture>, base: usize) -> Vec<Rc<Cellule>> {
        c.captures.iter().map(|(ici, k)| if *ici { let Valeur::Case(c) = &self.pile[base + *k as usize] else { unreachable!() }; c.clone() } else { f.captures[*k as usize].clone() }).collect()
    }
    /// Appelle ce qui est posé en `i`, avec les arguments au-dessus ; `nom` : la méthode de ce nom. Rend vrai si un cadre
    /// s'ouvre, faux si le résultat est déjà sur la pile.
    fn lance(&mut self, i: usize, mut nommes: Vec<(Rc<str>, Valeur)>, nom: Option<&Rc<str>>) -> Res<bool> {
        self.pas(10)?;
        if let Some(n) = nom {
            let o = self.pile[i].clone();
            match self.membre_de(&o, n)? {
                Membre::Methode(g, moi) => { self.pile[i] = moi; return self.entre(&g, i, i, Rend::Valeur, nommes); }
                Membre::Valeur(v) => self.pile[i] = v,
                Membre::Moteur => { let p = self.pile.split_off(i + 1); let v = self.methode_du_moteur(&o, n, Args { p, n: nommes })?; self.pile.truncate(i); self.pile.push(v); return Ok(false); }
            }
        }
        // Une fonction liée se déplie sur la pile : ni partial ni une méthode n'ouvrent de boucle à l'intérieur.
        while let Valeur::Liee(l) = &self.pile[i] {
            let l = l.clone();
            for (n, v) in &l.2 { if !nommes.iter().any(|x| x.0 == *n) { nommes.push((n.clone(), v.clone())); } }
            self.pile[i] = l.0.clone();
            self.pile.splice(i + 1..i + 1, l.1.iter().cloned());
        }
        if let Valeur::Methode(m) = &self.pile[i] && &*m.1 == "__retient__" && let Valeur::Tuple(l) = &m.0 && let [Valeur::Fonction(g), Valeur::Dict(d)] = &l[..] {
            let (g, d) = (g.clone(), d.clone());
            let k = tuple(self.pile[i + 1..].iter().cloned().chain(nommes.iter().map(|(n, v)| tuple(vec![texte(n), v.clone()]))).collect());
            let k = self.cle(k, &d)?;
            let deja = d.borrow().lit(&k).cloned();
            if let Some(v) = deja { self.pile.truncate(i); self.pile.push(v); return Ok(false); }
            return self.entre(&g, i + 1, i, Rend::Retient(k, d), nommes);
        }
        match &self.pile[i] {
            Valeur::Fonction(g) => { let g = g.clone(); self.entre(&g, i + 1, i, Rend::Valeur, nommes) }
            Valeur::Classe(c) => {
                let c = c.clone();
                let p = self.pile.split_off(i + 1);
                self.pile.truncate(i);
                match self.fabrique(&c, Args { p, n: nommes })? {
                    (o, None) => { self.pile.push(o); Ok(false) }
                    (o, Some((g, a))) => { self.pile.push(o.clone()); self.pile.extend(a.p); self.entre(&g, i, i, Rend::Objet(o), a.n) }
                }
            }
            _ => { let p = self.pile.split_off(i + 1); let g = self.sors(); let v = self.appelle(&g, Args { p, n: nommes })?; self.pile.push(v); Ok(false) }
        }
    }
}

/// Calculs sur deux nombres ordinaires. Le reste passe par `opere`.
#[inline(always)]
fn eclair(b: B, x: &Valeur, y: &Valeur) -> Option<Valeur> {
    if let (Valeur::Ent(x), Valeur::Ent(y)) = (x, y) {
        return match b { B::Plus => x.checked_add(*y).map(Valeur::Ent), B::Moins => x.checked_sub(*y).map(Valeur::Ent), B::Fois => x.checked_mul(*y).map(Valeur::Ent), B::Sur if *y != 0 && x.unsigned_abs() < 1 << 53 && y.unsigned_abs() < 1 << 53 => Some(Valeur::Reel(*x as f64 / *y as f64)), B::Reste if *y > 0 => Some(Valeur::Ent(x.rem_euclid(*y))), B::Quotient if *y > 0 => Some(Valeur::Ent(x.div_euclid(*y))), _ => None };
    }
    let (a, c) = match (x, y) { (Valeur::Reel(a), Valeur::Reel(c)) => (*a, *c), (Valeur::Reel(a), Valeur::Ent(c)) => (*a, *c as f64), (Valeur::Ent(a), Valeur::Reel(c)) => (*a as f64, *c), _ => return None };
    Some(Valeur::Reel(match b { B::Plus => a + c, B::Moins => a - c, B::Fois => a * c, B::Sur if c != 0.0 => a / c, B::Puissance if c == 2.0 => a * a, B::Puissance if a > 0.0 => a.powf(c), _ => return None }))
}
/// Pour les fonctions du moteur qui n'ont pas besoin des opérateurs de l'auteur.
pub fn ajoute(a: &Valeur, b: &Valeur) -> Result<Valeur, String> { calcule("+", a, b) }
/// Borne ou pas d'une tranche de np.mgrid : un nombre à virgule, ou « 5j » pour cinq points.
pub(super) fn fin(v: &Valeur) -> bool { match v { Valeur::Complexe(..) => true, Valeur::Reel(x) => x.fract() != 0.0, _ => false } }
