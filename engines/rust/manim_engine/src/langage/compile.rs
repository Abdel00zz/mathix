//! Compile une scène : l'arbre lu dans le fichier devient une suite d'ordres pour la machine (`vm.rs`). Chaque nom y est
//! déjà remplacé par sa place, une fois pour toutes : une case de la fonction, une variable partagée, ou une globale.
use super::syntaxe::{Arg, Attrape, Boucle, Cible, Ex, Expr, Fonction, Ins, Instr, Morceau, Motif};
use super::valeurs::{Valeur, texte};
use crate::Erreur;
use crate::objets::catalogue;
use calcul::nombre::Ent as Entier;
use std::collections::HashMap;
use std::rc::Rc;

/// Opération à deux termes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum B { Plus, Moins, Fois, Sur, Quotient, Reste, Puissance, Matrice, Et, Ou, Xou, Gauche, Droite }
impl B {
    pub fn nom(self) -> &'static str { match self { B::Plus => "+", B::Moins => "-", B::Fois => "*", B::Sur => "/", B::Quotient => "//", B::Reste => "%", B::Puissance => "**", B::Matrice => "@", B::Et => "&", B::Ou => "|", B::Xou => "^", B::Gauche => "<<", B::Droite => ">>" } }
    /// Méthodes de l'auteur : à gauche, à droite, sur place.
    pub fn methodes(self) -> [&'static str; 3] {
        match self {
            B::Plus => ["__add__", "__radd__", "__iadd__"], B::Moins => ["__sub__", "__rsub__", "__isub__"], B::Fois => ["__mul__", "__rmul__", "__imul__"], B::Sur => ["__truediv__", "__rtruediv__", "__itruediv__"], B::Quotient => ["__floordiv__", "__rfloordiv__", "__ifloordiv__"], B::Reste => ["__mod__", "__rmod__", "__imod__"],
            B::Puissance => ["__pow__", "__rpow__", "__ipow__"], B::Matrice => ["__matmul__", "__rmatmul__", "__imatmul__"], B::Et => ["__and__", "__rand__", "__iand__"], B::Ou => ["__or__", "__ror__", "__ior__"], B::Xou => ["__xor__", "__rxor__", "__ixor__"], B::Gauche => ["__lshift__", "__rlshift__", "__ilshift__"], B::Droite => ["__rshift__", "__rrshift__", "__irshift__"],
        }
    }
    fn de(s: &str) -> Option<B> { Some(match s { "+" => B::Plus, "-" => B::Moins, "*" => B::Fois, "/" => B::Sur, "//" => B::Quotient, "%" => B::Reste, "**" => B::Puissance, "@" => B::Matrice, "&" => B::Et, "|" => B::Ou, "^" => B::Xou, "<<" => B::Gauche, ">>" => B::Droite, _ => return None }) }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum C { Egal, Different, Inf, Sup, InfEgal, SupEgal, Est, NEstPas, Dans, HorsDe }

/// Un ordre tient sur huit octets. « pile : a b → c » : ce qu'il prend, puis ce qu'il laisse.
#[derive(Clone, Copy, Debug)]
pub enum Op {
    Const(u32), Local(u16), Cellule(u16), Capture(u16), Globale(u32),
    PoseLocal(u16), PoseCellule(u16), PoseCapture(u16), PoseGlobale(u32),
    /// Variable d'un tour de compréhension : à elle seule si une fonction la retient.
    PoseNeuve(u16), PoseCelluleNeuve(u16),
    /// Donne à une variable partagée une case toute neuve : chaque « [… for x in …] » a la sienne.
    Renouvelle(u16),
    EffaceLocal(u16), EffaceCellule(u16), EffaceCapture(u16), EffaceGlobale(u32),
    Attribut(u32),
    /// valeur objet →
    PoseAttribut(u32), EffaceAttribut(u32),
    Indice,
    /// valeur objet indice →
    PoseIndice, EffaceIndice,
    Binaire(B), Augmente(B), Compare(C), Moins, Plus, Inverse, Non,
    Saute(u32), SiFaux(u32), SiVrai(u32), GardeSiFaux(u32), GardeSiVrai(u32),
    Iter, Suivant(u32),
    Liste(u32), Tuple(u32), Ensemble(u32), Dict(u32), Tranche,
    /// Ajoute à la collection placée si loin sous le sommet.
    Ajoute(u16), AjouteEnsemble(u16), AjouteDict(u16), Etend, EtendDict,
    Depaquete(u32), DepaqueteEtoile(u16, u16),
    Depile, Jette, Double, Double2, Echange, Monte3,
    Appel(u32), AppelNomme(u16, u32), AppelMethode(u16, u32), AppelMethodeNomme(u16, u32),
    /// fonction liste dictionnaire → résultat
    AppelVariable,
    Fonction(u32), Classe(u16, u32), FinClasse,
    Retour, Produit, ProduitDe,
    Essaie(u32), FinEssai, EstDe, Leve, Affirme(bool),
    Entre, Sort(bool),
    Formate(u8), Compose(u32), Super, Surveille(u32),
    EstSuite(u16, bool), EstDict, EstClasse, Champ(u16), Contient,
}

#[derive(Debug, Default)]
pub struct Code {
    pub nom: Rc<str>, pub ligne: usize,
    pub ops: Vec<Op>, pub lignes: Vec<u32>, pub consts: Vec<Valeur>, pub noms: Vec<Rc<str>>, pub codes: Vec<Rc<Code>>, pub appels: Vec<Vec<Rc<str>>>,
    pub params: Vec<Rc<str>>, pub places: usize, pub avec_defaut: Vec<bool>, pub reste: bool, pub cles: bool,
    /// Nom de chaque case ; vide pour une case de travail.
    pub cases: Vec<Rc<str>>,
    /// Cases partagées avec une fonction intérieure.
    pub boites: Vec<u16>,
    /// D'où vient chaque variable retenue : une case de la fonction qui l'entoure, ou l'une de ses propres captures.
    pub captures: Vec<(bool, u16)>,
    pub produit: bool,
    pub annonces: Vec<Rc<str>>,
    /// Le texte écrit en tête d'une fonction ou d'une classe : son `__doc__`.
    pub doc: Option<Rc<str>>,
}
impl std::fmt::Debug for Valeur { fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result { f.write_str(&self.repr()) } }

fn description(corps: &[Ins]) -> Option<Rc<str>> { match corps.first().map(|i| &i.i) { Some(Instr::Expr(Ex { e: Expr::Texte(s), .. })) => Some(s.clone()), _ => None } }

/// Variables du fichier : leur nom et leur rang.
#[derive(Default)]
pub struct Globales { pub rangs: HashMap<Rc<str>, u32>, pub noms: Vec<Rc<str>> }
impl Globales {
    pub fn rang(&mut self, n: &Rc<str>) -> u32 { if let Some(k) = self.rangs.get(n) { return *k; } let k = self.noms.len() as u32; self.noms.push(n.clone()); self.rangs.insert(n.clone(), k); k }
}

type Res<T> = Result<T, Erreur>;
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sorte { Fichier, Fonction, Classe }
/// Ce qui entoure une instruction : une boucle à quitter, un `finally` à jouer avant de partir.
enum Contexte<'a> { Boucle { reprise: usize, sorties: Vec<usize>, pile: bool }, Essai, Enfin(Rc<Enfin<'a>>), Attrape(u16) }
enum Enfin<'a> { Corps(&'a [Ins]), Sort(u16) }

struct Portee<'a> { sorte: Sorte, code: Code, visibles: HashMap<Rc<str>, u16>, dehors: HashMap<Rc<str>, bool>, boites: Vec<bool>, noms_captures: Vec<Rc<str>>, contexte: Vec<Contexte<'a>>, premier: Option<Rc<str>>, rangs: HashMap<Rc<str>, u32>, ligne: usize }
enum Acces { Local(u16), Capture(u16), Globale(u32) }

struct Compilateur<'a, 'g> { p: Vec<Portee<'a>>, g: &'g mut Globales }

/// Compile un fichier entier.
pub fn compile(l: &[Ins], g: &mut Globales) -> Res<Rc<Code>> {
    let mut c = Compilateur { p: Vec::new(), g };
    c.ouvre(Sorte::Fichier, "fichier".into(), 1);
    c.bloc(l)?;
    c.rien();
    c.op(Op::Retour);
    Ok(c.ferme())
}

/// Noms auxquels une suite d'instructions donne une valeur, dans l'ordre, sans entrer dans les fonctions.
fn poses(l: &[Ins], r: &mut Vec<Rc<str>>) {
    fn ajoute(n: &Rc<str>, r: &mut Vec<Rc<str>>) { if !r.contains(n) { r.push(n.clone()); } }
    fn cible(c: &Cible, r: &mut Vec<Rc<str>>) { match c { Cible::Nom(n, _) => ajoute(n, r), Cible::Plusieurs(l) => for c in l { cible(c, r); }, Cible::Etoile(c) => cible(c, r), Cible::Attribut(e, _) => expr(e, r), Cible::Indice(a, b) => { expr(a, r); expr(b, r); } } }
    fn motif(m: &Motif, r: &mut Vec<Rc<str>>) {
        match m { Motif::Nom(n, m) => { ajoute(n, r); if let Some(m) = m { motif(m, r); } } Motif::Ou(l) | Motif::Suite(l) => for m in l { motif(m, r); }, Motif::Reste(Some(n)) => ajoute(n, r), Motif::Dict(l) => for (_, m) in l { motif(m, r); }, Motif::Classe(_, l) => for (_, m) in l { motif(m, r); }, _ => {} }
    }
    // Seul « := » pose un nom depuis une expression.
    fn expr(e: &Ex, r: &mut Vec<Rc<str>>) {
        match &e.e {
            Expr::Morse(n, x) => { ajoute(n, r); expr(x, r); }
            Expr::Compose(l) => for m in l { if let Morceau::Valeur { e, .. } = m { expr(e, r); } },
            Expr::Liste(l) | Expr::Tuple(l) | Expr::Ensemble(l) => for x in l { expr(x, r); },
            Expr::Dict(l) => for (k, v) in l { if let Some(k) = k { expr(k, r); } expr(v, r); },
            Expr::Etoile(x) | Expr::Moins(x) | Expr::Plus(x) | Expr::Inverse(x) | Expr::Non(x) | Expr::Attribut(x, _) | Expr::ProduitDe(x) | Expr::Produit(Some(x)) => expr(x, r),
            Expr::Calcul(_, a, b) | Expr::Et(a, b) | Expr::Ou(a, b) | Expr::Indice(a, b) => { expr(a, r); expr(b, r); }
            Expr::Compare(a, l) => { expr(a, r); for (_, b) in l { expr(b, r); } }
            Expr::Si(a, b, c) => { expr(a, r); expr(b, r); expr(c, r); }
            Expr::Appel(f, l) => { expr(f, r); for a in l { match a { Arg::Place(e) | Arg::Nomme(_, e) | Arg::Etoile(e) | Arg::DeuxEtoiles(e) => expr(e, r) } } }
            Expr::Pour(e, b) | Expr::PourEnsemble(e, b) => { expr(e, r); for (_, x, si) in b { expr(x, r); for s in si { expr(s, r); } } }
            Expr::PourDict(k, v, b) => { expr(k, r); expr(v, r); for (_, x, si) in b { expr(x, r); for s in si { expr(s, r); } } }
            _ => {}
        }
    }
    for i in l {
        match &i.i {
            Instr::Affecte(c, e) => { for c in c { cible(c, r); } expr(e, r); }
            Instr::Annonce(n, Some(e)) => { ajoute(n, r); expr(e, r); }
            Instr::Augmente(c, _, e) => { cible(c, r); expr(e, r); }
            Instr::Expr(e) | Instr::Retour(Some(e)) | Instr::Leve(Some(e)) => expr(e, r),
            Instr::Affirme(e, m) => { expr(e, r); if let Some(m) = m { expr(m, r); } }
            Instr::Si(l, s) => { for (e, b) in l { expr(e, r); poses(b, r); } poses(s, r); }
            Instr::Pour(c, e, b, s) => { cible(c, r); expr(e, r); poses(b, r); poses(s, r); }
            Instr::Tantque(e, b, s) => { expr(e, r); poses(b, r); poses(s, r); }
            Instr::Def(f) => ajoute(&f.nom, r),
            Instr::Classe { nom, .. } => ajoute(nom, r),
            Instr::Essaie { corps, attrapes, sinon, enfin } => { poses(corps, r); for a in attrapes { if let Some(n) = &a.nom { ajoute(n, r); } poses(&a.corps, r); } poses(sinon, r); poses(enfin, r); }
            Instr::Avec(l, b) => { for (e, c) in l { expr(e, r); if let Some(c) = c { cible(c, r); } } poses(b, r); }
            Instr::Efface(l) => for c in l { cible(c, r); },
            Instr::Cas(e, l) => { expr(e, r); for (m, s, b) in l { motif(m, r); if let Some(s) = s { expr(s, r); } poses(b, r); } }
            _ => {}
        }
    }
}
fn dehors(l: &[Ins], r: &mut HashMap<Rc<str>, bool>) {
    for i in l {
        match &i.i {
            Instr::Dehors(n, g) => for n in n { r.insert(n.clone(), *g); },
            Instr::Si(l, s) => { for (_, b) in l { dehors(b, r); } dehors(s, r); }
            Instr::Pour(_, _, b, s) | Instr::Tantque(_, b, s) => { dehors(b, r); dehors(s, r); }
            Instr::Essaie { corps, attrapes, sinon, enfin } => { dehors(corps, r); for a in attrapes { dehors(&a.corps, r); } dehors(sinon, r); dehors(enfin, r); }
            Instr::Avec(_, b) => dehors(b, r),
            Instr::Cas(_, l) => for (_, _, b) in l { dehors(b, r); },
            _ => {}
        }
    }
}

impl<'a> Compilateur<'a, '_> {
    fn ouvre(&mut self, sorte: Sorte, nom: Rc<str>, ligne: usize) { self.p.push(Portee { sorte, code: Code { nom, ligne, ..Code::default() }, visibles: HashMap::new(), dehors: HashMap::new(), boites: Vec::new(), noms_captures: Vec::new(), contexte: Vec::new(), premier: None, rangs: HashMap::new(), ligne }); }
    fn ferme(&mut self) -> Rc<Code> {
        let mut p = self.p.pop().unwrap();
        // Une case retenue par une fonction intérieure devient une variable partagée.
        for o in &mut p.code.ops {
            *o = match *o {
                Op::Local(k) if p.boites[k as usize] => Op::Cellule(k), Op::PoseLocal(k) if p.boites[k as usize] => Op::PoseCellule(k), Op::EffaceLocal(k) if p.boites[k as usize] => Op::EffaceCellule(k),
                Op::PoseNeuve(k) => if p.boites[k as usize] { Op::PoseCelluleNeuve(k) } else { Op::PoseLocal(k) },
                o => o,
            };
        }
        p.code.boites = p.boites.iter().enumerate().filter(|x| *x.1).map(|x| x.0 as u16).collect();
        Rc::new(p.code)
    }
    fn ici(&mut self) -> &mut Portee<'a> { self.p.last_mut().unwrap() }
    fn faute<T>(&self, m: impl Into<String>) -> Res<T> { Err(Erreur::new(self.p.last().map_or(1, |p| p.ligne), m)) }

    /* ---------- émission ---------- */
    fn op(&mut self, o: Op) -> usize { let p = self.ici(); p.code.ops.push(o); p.code.lignes.push(p.ligne as u32); p.code.ops.len() - 1 }
    fn a(&self) -> usize { self.p.last().unwrap().code.ops.len() }
    /// Fait pointer un saut déjà écrit vers l'ordre qui vient.
    fn vise(&mut self, k: usize) {
        let but = self.a() as u32;
        let o = &mut self.ici().code.ops[k];
        *o = match *o { Op::Saute(_) => Op::Saute(but), Op::SiFaux(_) => Op::SiFaux(but), Op::SiVrai(_) => Op::SiVrai(but), Op::GardeSiFaux(_) => Op::GardeSiFaux(but), Op::GardeSiVrai(_) => Op::GardeSiVrai(but), Op::Suivant(_) => Op::Suivant(but), Op::Essaie(_) => Op::Essaie(but), o => o };
    }
    fn constante(&mut self, v: Valeur) { let c = &mut self.ici().code.consts; let k = c.iter().position(|x| x.meme(&v) && !matches!(v, Valeur::Reel(_))).unwrap_or(c.len()); if k == c.len() { c.push(v); } self.op(Op::Const(k as u32)); }
    fn rien(&mut self) { self.constante(Valeur::Rien); }
    fn nom(&mut self, n: &Rc<str>) -> u32 { let p = self.ici(); if let Some(k) = p.rangs.get(n) { return *k; } let k = p.code.noms.len() as u32; p.code.noms.push(n.clone()); p.rangs.insert(n.clone(), k); k }
    fn case(&mut self, n: Rc<str>) -> Res<u16> { let p = self.ici(); let k = p.code.cases.len(); if k >= 60_000 { return self.faute("Trop de variables dans cette fonction."); } p.code.cases.push(n); p.boites.push(false); Ok(k as u16) }

    /* ---------- noms ---------- */
    /// Variable `n` vue d'une fonction intérieure à la portée `k`.
    fn retient(&mut self, k: usize, n: &Rc<str>) -> Option<(bool, u16)> {
        let p = &mut self.p[k];
        if (p.sorte != Sorte::Classe || &**n == "__class__") && !p.dehors.contains_key(n) && let Some(s) = p.visibles.get(n) { p.boites[*s as usize] = true; return Some((true, *s)); }
        if p.dehors.get(n) == Some(&true) { return None; }
        if let Some(i) = p.noms_captures.iter().position(|x| x == n) { return Some((false, i as u16)); }
        if k == 0 { return None; }
        let d = self.retient(k - 1, n)?;
        let p = &mut self.p[k];
        p.code.captures.push(d);
        p.noms_captures.push(n.clone());
        Some((false, p.noms_captures.len() as u16 - 1))
    }
    fn acces(&mut self, n: &Rc<str>) -> Acces {
        let k = self.p.len() - 1;
        let p = &self.p[k];
        let d = p.dehors.get(n).copied();
        if d.is_none() && let Some(s) = p.visibles.get(n) { return Acces::Local(*s); }
        if d == Some(true) { return Acces::Globale(self.g.rang(n)); }
        if let Some(i) = p.noms_captures.iter().position(|x| x == n) { return Acces::Capture(i as u16); }
        if k > 0 && let Some(d) = self.retient(k - 1, n) {
            let p = &mut self.p[k];
            p.code.captures.push(d);
            p.noms_captures.push(n.clone());
            return Acces::Capture(p.noms_captures.len() as u16 - 1);
        }
        Acces::Globale(self.g.rang(n))
    }
    fn lit(&mut self, n: &Rc<str>) { let o = match self.acces(n) { Acces::Local(k) => Op::Local(k), Acces::Capture(k) => Op::Capture(k), Acces::Globale(k) => Op::Globale(k) }; self.op(o); }
    fn pose(&mut self, n: &Rc<str>, neuve: bool) {
        if catalogue::est_connu(n) { let k = self.nom(n); self.op(Op::Surveille(k)); }
        let o = match self.acces(n) { Acces::Local(k) => if neuve { Op::PoseNeuve(k) } else { Op::PoseLocal(k) }, Acces::Capture(k) => Op::PoseCapture(k), Acces::Globale(k) => Op::PoseGlobale(k) };
        self.op(o);
    }
    fn declare(&mut self, l: &'a [Ins]) -> Res<()> {
        let mut d = HashMap::new();
        dehors(l, &mut d);
        let mut n = Vec::new();
        poses(l, &mut n);
        for n in n { if !d.contains_key(&n) && !self.ici().visibles.contains_key(&n) { let k = self.case(n.clone())?; self.ici().visibles.insert(n, k); } }
        self.ici().dehors = d;
        Ok(())
    }

    /* ---------- instructions ---------- */
    fn bloc(&mut self, l: &'a [Ins]) -> Res<()> { for i in l { self.instruction(i)?; } Ok(()) }
    fn instruction(&mut self, i: &'a Ins) -> Res<()> {
        self.ici().ligne = i.ligne;
        match &i.i {
            // Une documentation entre guillemets ne calcule rien.
            Instr::Expr(e) if matches!(e.e, Expr::Texte(_) | Expr::Rien) => {}
            Instr::Expr(e) => { self.expr(e)?; self.op(Op::Jette); }
            Instr::Affecte(l, e) => { self.expr(e)?; for (k, c) in l.iter().enumerate() { if k + 1 < l.len() { self.op(Op::Double); } self.cible(c, false)?; } }
            Instr::Augmente(c, op, e) => {
                let Some(b) = B::de(op) else { return self.faute(format!("Opération « {op}= » non prise en charge.")) };
                match c {
                    Cible::Nom(n, _) => { self.lit(n); self.expr(e)?; self.op(Op::Augmente(b)); self.pose(n, false); }
                    Cible::Attribut(o, n) => { self.expr(o)?; self.op(Op::Double); let k = self.nom(n); self.op(Op::Attribut(k)); self.expr(e)?; self.op(Op::Augmente(b)); self.op(Op::Echange); self.op(Op::PoseAttribut(k)); }
                    Cible::Indice(o, k) => { self.expr(o)?; self.expr(k)?; self.op(Op::Double2); self.op(Op::Indice); self.expr(e)?; self.op(Op::Augmente(b)); self.op(Op::Monte3); self.op(Op::PoseIndice); }
                    _ => return self.faute("Affectation impossible."),
                }
            }
            Instr::Annonce(n, v) => {
                let p = self.ici();
                if p.sorte == Sorte::Classe && !p.code.annonces.contains(n) { p.code.annonces.push(n.clone()); }
                if let Some(e) = v { self.expr(e)?; self.pose(n, false); }
            }
            Instr::Si(cas, sinon) => {
                let mut fins = Vec::new();
                for (k, (c, b)) in cas.iter().enumerate() {
                    let j = self.si_faux(c)?;
                    self.bloc(b)?;
                    if k + 1 < cas.len() || !sinon.is_empty() { fins.push(self.op(Op::Saute(0))); }
                    for j in j { self.vise(j); }
                }
                self.bloc(sinon)?;
                for j in fins { self.vise(j); }
            }
            Instr::Pour(c, e, b, sinon) => {
                self.expr(e)?;
                self.op(Op::Iter);
                let reprise = self.a();
                let fin = self.op(Op::Suivant(0));
                self.cible(c, false)?;
                self.ici().contexte.push(Contexte::Boucle { reprise, sorties: Vec::new(), pile: true });
                self.bloc(b)?;
                self.op(Op::Saute(reprise as u32));
                let Some(Contexte::Boucle { sorties, .. }) = self.ici().contexte.pop() else { unreachable!() };
                self.vise(fin);
                self.bloc(sinon)?;
                for j in sorties { self.vise(j); }
            }
            Instr::Tantque(c, b, sinon) => {
                let reprise = self.a();
                let fin = self.si_faux(c)?;
                self.ici().contexte.push(Contexte::Boucle { reprise, sorties: Vec::new(), pile: false });
                self.bloc(b)?;
                self.op(Op::Saute(reprise as u32));
                let Some(Contexte::Boucle { sorties, .. }) = self.ici().contexte.pop() else { unreachable!() };
                for j in fin { self.vise(j); }
                self.bloc(sinon)?;
                for j in sorties { self.vise(j); }
            }
            Instr::Def(f) => {
                for d in &f.decorateurs { self.expr(d)?; }
                self.fonction(f)?;
                for _ in &f.decorateurs { self.op(Op::Appel(1)); }
                self.pose(&f.nom, false);
            }
            Instr::Classe { nom, parents, corps, decorateurs } => {
                for d in decorateurs { self.expr(d)?; }
                for p in parents { self.expr(p)?; }
                let ligne = i.ligne;
                self.ouvre(Sorte::Classe, nom.clone(), ligne);
                let k = self.case("__class__".into())?;
                self.ici().visibles.insert("__class__".into(), k);
                // La case existe toujours : la classe s'y range une fois faite.
                self.ici().boites[k as usize] = true;
                self.ici().code.doc = description(corps);
                self.declare(corps)?;
                self.bloc(corps)?;
                self.op(Op::FinClasse);
                let c = self.ferme();
                self.ici().code.codes.push(c);
                let k = self.ici().code.codes.len() as u32 - 1;
                self.op(Op::Classe(parents.len() as u16, k));
                for _ in decorateurs { self.op(Op::Appel(1)); }
                self.pose(nom, false);
            }
            Instr::Retour(e) => {
                if self.ici().sorte != Sorte::Fonction { return self.faute("« return » ne s'emploie que dans une fonction."); }
                match e { Some(e) => self.expr(e)?, None => self.rien() }
                self.quitte(0)?;
                self.op(Op::Retour);
            }
            Instr::Essaie { corps, attrapes, sinon, enfin } => {
                if enfin.is_empty() { self.essaie(corps, attrapes, sinon)?; } else {
                    self.avec_enfin(Enfin::Corps(enfin), |c| if attrapes.is_empty() { c.bloc(corps) } else { c.essaie(corps, attrapes, sinon) })?;
                }
            }
            Instr::Leve(e) => match e {
                Some(e) => { self.expr(e)?; self.op(Op::Leve); }
                None => { let Some(k) = self.ici().contexte.iter().rev().find_map(|c| if let Contexte::Attrape(k) = c { Some(*k) } else { None }) else { return self.faute("« raise » seul ne s'emploie que dans un « except ».") }; self.op(Op::Local(k)); self.op(Op::Leve); }
            },
            Instr::Affirme(e, m) => { self.expr(e)?; let j = self.op(Op::SiVrai(0)); if let Some(m) = m { self.expr(m)?; } self.op(Op::Affirme(m.is_some())); self.vise(j); }
            Instr::Avec(l, b) => self.avec(l, b)?,
            Instr::Efface(l) => for c in l { self.efface(c)?; },
            Instr::Cas(e, l) => {
                self.expr(e)?;
                let s = self.case("".into())?;
                self.op(Op::PoseLocal(s));
                let mut fins = Vec::new();
                for (m, si, b) in l {
                    let mut echecs = Vec::new();
                    self.motif(m, s, &mut echecs)?;
                    if let Some(si) = si { echecs.extend(self.si_faux(si)?); }
                    self.bloc(b)?;
                    fins.push(self.op(Op::Saute(0)));
                    for j in echecs { self.vise(j); }
                }
                for j in fins { self.vise(j); }
            }
            Instr::Dehors(..) | Instr::Passe => {}
            Instr::Casse | Instr::Continue => {
                let Some(k) = self.ici().contexte.iter().rposition(|c| matches!(c, Contexte::Boucle { .. })) else { return self.faute("« break » et « continue » ne s'emploient que dans une boucle.") };
                self.quitte(k + 1)?;
                let casse = matches!(i.i, Instr::Casse);
                let Contexte::Boucle { reprise, pile, .. } = &self.ici().contexte[k] else { unreachable!() };
                let (reprise, pile) = (*reprise, *pile);
                if !casse { self.op(Op::Saute(reprise as u32)); return Ok(()); }
                if pile { self.op(Op::Depile); }
                let j = self.op(Op::Saute(0));
                if let Contexte::Boucle { sorties, .. } = &mut self.ici().contexte[k] { sorties.push(j); }
            }
        }
        Ok(())
    }
    /// Avant de quitter des blocs par `return`, `break` ou `continue` : ferme les essais, joue les `finally`.
    fn quitte(&mut self, jusque: usize) -> Res<()> {
        let garde = self.ici().contexte.split_off(jusque);
        let mut reste = garde;
        let mut remis = Vec::new();
        while let Some(c) = reste.pop() {
            match &c {
                // Un `return` laisse sa valeur au sommet : les suites en cours, dessous, partiront avec le cadre.
                Contexte::Boucle { .. } | Contexte::Attrape(_) => {}
                Contexte::Essai => { self.op(Op::FinEssai); }
                Contexte::Enfin(e) => {
                    let e = e.clone();
                    // Le corps du `finally` se compile dans le contexte qui l'entoure.
                    let n = reste.len();
                    self.ici().contexte.append(&mut reste);
                    let r = self.enfin(&e);
                    let k = self.ici().contexte.len() - n;
                    reste = self.ici().contexte.split_off(k);
                    r?;
                }
            }
            remis.push(c);
        }
        remis.reverse();
        self.ici().contexte.append(&mut remis);
        Ok(())
    }
    fn enfin(&mut self, e: &Enfin<'a>) -> Res<()> {
        match e {
            Enfin::Corps(l) => self.bloc(l),
            Enfin::Sort(k) => { self.op(Op::Local(*k)); self.op(Op::Sort(false)); Ok(()) }
        }
    }
    fn avec_enfin(&mut self, e: Enfin<'a>, f: impl FnOnce(&mut Self) -> Res<()>) -> Res<()> {
        let e = Rc::new(e);
        let j = self.op(Op::Essaie(0));
        self.ici().contexte.push(Contexte::Enfin(e.clone()));
        self.ici().contexte.push(Contexte::Essai);
        f(self)?;
        let c = &mut self.ici().contexte;
        c.truncate(c.len() - 2);
        self.op(Op::FinEssai);
        self.enfin(&e)?;
        let fin = self.op(Op::Saute(0));
        self.vise(j);
        let x = self.case("".into())?;
        self.op(Op::PoseLocal(x));
        let mut avale = None;
        self.ici().contexte.push(Contexte::Attrape(x));
        if let Enfin::Sort(k) = &*e { self.op(Op::Local(x)); self.op(Op::Local(*k)); self.op(Op::Sort(true)); avale = Some(self.op(Op::SiVrai(0))); } else { self.enfin(&e)?; }
        self.ici().contexte.pop();
        self.op(Op::Local(x));
        self.op(Op::Leve);
        if let Some(j) = avale { self.vise(j); }
        self.vise(fin);
        Ok(())
    }
    fn avec(&mut self, l: &'a [(Ex, Option<Cible>)], b: &'a [Ins]) -> Res<()> {
        let Some(((e, c), reste)) = l.split_first() else { return self.bloc(b) };
        self.expr(e)?;
        let k = self.case("".into())?;
        self.op(Op::Double);
        self.op(Op::PoseLocal(k));
        self.op(Op::Entre);
        match c { Some(c) => self.cible(c, false)?, None => { self.op(Op::Depile); } }
        self.avec_enfin(Enfin::Sort(k), |m| m.avec(reste, b))
    }
    fn essaie(&mut self, corps: &'a [Ins], attrapes: &'a [Attrape], sinon: &'a [Ins]) -> Res<()> {
        let j = self.op(Op::Essaie(0));
        self.ici().contexte.push(Contexte::Essai);
        self.bloc(corps)?;
        self.ici().contexte.pop();
        self.op(Op::FinEssai);
        self.bloc(sinon)?;
        let mut fins = vec![self.op(Op::Saute(0))];
        self.vise(j);
        let x = self.case("".into())?;
        self.op(Op::PoseLocal(x));
        for a in attrapes {
            let suite = match &a.genre { Some(g) => { self.op(Op::Local(x)); self.expr(g)?; self.op(Op::EstDe); Some(self.op(Op::SiFaux(0))) } None => None };
            if let Some(n) = &a.nom { self.op(Op::Local(x)); self.pose(n, false); }
            self.ici().contexte.push(Contexte::Attrape(x));
            self.bloc(&a.corps)?;
            self.ici().contexte.pop();
            fins.push(self.op(Op::Saute(0)));
            if let Some(s) = suite { self.vise(s); }
        }
        self.op(Op::Local(x));
        self.op(Op::Leve);
        for j in fins { self.vise(j); }
        Ok(())
    }
    fn cible(&mut self, c: &'a Cible, neuve: bool) -> Res<()> {
        match c {
            Cible::Nom(n, l) => { self.ici().ligne = *l; self.pose(n, neuve); }
            Cible::Attribut(o, n) => { self.expr(o)?; let k = self.nom(n); self.op(Op::PoseAttribut(k)); }
            Cible::Indice(o, k) => { self.expr(o)?; self.expr(k)?; self.op(Op::PoseIndice); }
            Cible::Plusieurs(l) => {
                match l.iter().position(|c| matches!(c, Cible::Etoile(_))) {
                    Some(k) => { if l[k + 1..].iter().any(|c| matches!(c, Cible::Etoile(_))) { return self.faute("Une seule étoile est permise à gauche de « = »."); } self.op(Op::DepaqueteEtoile(k as u16, (l.len() - k - 1) as u16)); }
                    None => { self.op(Op::Depaquete(l.len() as u32)); }
                }
                for c in l { self.cible(if let Cible::Etoile(c) = c { c } else { c }, neuve)?; }
            }
            Cible::Etoile(_) => return self.faute("L'étoile s'emploie parmi plusieurs noms : a, *b = suite."),
        }
        Ok(())
    }
    fn efface(&mut self, c: &'a Cible) -> Res<()> {
        match c {
            Cible::Nom(n, _) => { let o = match self.acces(n) { Acces::Local(k) => Op::EffaceLocal(k), Acces::Capture(k) => Op::EffaceCapture(k), Acces::Globale(k) => Op::EffaceGlobale(k) }; self.op(o); }
            Cible::Attribut(o, n) => { self.expr(o)?; let k = self.nom(n); self.op(Op::EffaceAttribut(k)); }
            Cible::Indice(o, k) => { self.expr(o)?; self.expr(k)?; self.op(Op::EffaceIndice); }
            Cible::Plusieurs(l) => for c in l { self.efface(c)?; },
            Cible::Etoile(_) => return self.faute("« del » n'accepte pas d'étoile."),
        }
        Ok(())
    }
    /// Teste la valeur de la case `s` ; un échec saute aux ordres rangés dans `echecs`.
    fn motif(&mut self, m: &'a Motif, s: u16, echecs: &mut Vec<usize>) -> Res<()> {
        match m {
            Motif::Tout | Motif::Reste(_) => {}
            Motif::Valeur(e) => { self.op(Op::Local(s)); self.expr(e)?; self.op(Op::Compare(if matches!(e.e, Expr::Rien | Expr::Bool(_)) { C::Est } else { C::Egal })); echecs.push(self.op(Op::SiFaux(0))); }
            Motif::Nom(n, m) => { if let Some(m) = m { self.motif(m, s, echecs)?; } self.op(Op::Local(s)); self.pose(n, false); }
            Motif::Ou(l) => {
                let mut bons = Vec::new();
                for (k, m) in l.iter().enumerate() {
                    if k + 1 == l.len() { self.motif(m, s, echecs)?; break; }
                    let mut e = Vec::new();
                    self.motif(m, s, &mut e)?;
                    bons.push(self.op(Op::Saute(0)));
                    for j in e { self.vise(j); }
                }
                for j in bons { self.vise(j); }
            }
            Motif::Suite(l) => {
                let etoile = l.iter().position(|m| matches!(m, Motif::Reste(_)));
                self.op(Op::Local(s));
                self.op(Op::EstSuite((l.len() - usize::from(etoile.is_some())) as u16, etoile.is_some()));
                echecs.push(self.op(Op::SiFaux(0)));
                for (k, m) in l.iter().enumerate() {
                    let apres = etoile.is_some_and(|e| k > e);
                    let rang = |k: usize| Valeur::Ent(if apres { k as i64 - l.len() as i64 } else { k as i64 });
                    if let Motif::Reste(n) = m {
                        let Some(n) = n else { continue };
                        self.op(Op::Local(s));
                        self.constante(Valeur::Ent(k as i64));
                        if k + 1 == l.len() { self.rien(); } else { self.constante(Valeur::Ent(k as i64 + 1 - l.len() as i64)); }
                        self.rien();
                        self.op(Op::Tranche);
                        self.op(Op::Indice);
                        self.pose(n, false);
                        continue;
                    }
                    if matches!(m, Motif::Tout) { continue; }
                    self.op(Op::Local(s));
                    self.constante(rang(k));
                    self.op(Op::Indice);
                    let e = self.case("".into())?;
                    self.op(Op::PoseLocal(e));
                    self.motif(m, e, echecs)?;
                }
            }
            Motif::Dict(l) => {
                self.op(Op::Local(s));
                self.op(Op::EstDict);
                echecs.push(self.op(Op::SiFaux(0)));
                for (k, m) in l {
                    self.op(Op::Local(s));
                    self.expr(k)?;
                    self.op(Op::Contient);
                    echecs.push(self.op(Op::SiFaux(0)));
                    self.op(Op::Local(s));
                    self.expr(k)?;
                    self.op(Op::Indice);
                    let e = self.case("".into())?;
                    self.op(Op::PoseLocal(e));
                    self.motif(m, e, echecs)?;
                }
            }
            Motif::Classe(c, l) => {
                self.op(Op::Local(s));
                self.expr(c)?;
                self.op(Op::EstClasse);
                echecs.push(self.op(Op::SiFaux(0)));
                for (k, (n, m)) in l.iter().enumerate() {
                    self.op(Op::Local(s));
                    match n { Some(n) => { let k = self.nom(n); self.op(Op::Attribut(k)); } None => { self.op(Op::Champ(k as u16)); } }
                    let e = self.case("".into())?;
                    self.op(Op::PoseLocal(e));
                    self.motif(m, e, echecs)?;
                }
            }
        }
        Ok(())
    }

    /* ---------- fonctions ---------- */
    fn fonction(&mut self, f: &'a Rc<Fonction>) -> Res<()> {
        for (_, d) in &f.params { if let Some(d) = d { self.expr(d)?; } }
        self.ouvre(Sorte::Fonction, f.nom.clone(), f.ligne);
        for n in f.params.iter().map(|x| &x.0).chain(&f.reste).chain(&f.cles) { let k = self.case(n.clone())?; self.ici().visibles.insert(n.clone(), k); }
        let p = self.ici();
        p.premier = f.params.first().map(|x| x.0.clone()).or_else(|| f.reste.clone());
        let c = &mut p.code;
        c.params = f.params.iter().map(|x| x.0.clone()).collect();
        c.avec_defaut = f.params.iter().map(|x| x.1.is_some()).collect();
        (c.places, c.reste, c.cles, c.produit, c.doc) = (f.places, f.reste.is_some(), f.cles.is_some(), f.produit, description(&f.corps));
        self.declare(&f.corps)?;
        self.bloc(&f.corps)?;
        if !matches!(f.corps.last().map(|i| &i.i), Some(Instr::Retour(_))) { self.rien(); self.op(Op::Retour); }
        let c = self.ferme();
        self.ici().code.codes.push(c);
        let k = self.ici().code.codes.len() as u32 - 1;
        self.op(Op::Fonction(k));
        Ok(())
    }

    /* ---------- expressions ---------- */
    /// Teste une condition ; rend les sauts à faire pointer là où elle est fausse.
    fn si_faux(&mut self, e: &'a Ex) -> Res<Vec<usize>> {
        match &e.e {
            Expr::Et(a, b) => { let mut l = self.si_faux(a)?; l.extend(self.si_faux(b)?); Ok(l) }
            Expr::Non(x) => { self.expr(x)?; Ok(vec![self.op(Op::SiVrai(0))]) }
            _ => { self.expr(e)?; Ok(vec![self.op(Op::SiFaux(0))]) }
        }
    }
    fn expr(&mut self, e: &'a Ex) -> Res<()> {
        let ligne = std::mem::replace(&mut self.ici().ligne, e.ligne);
        let r = self.expression(e);
        self.ici().ligne = ligne;
        r
    }
    fn expression(&mut self, e: &'a Ex) -> Res<()> {
        match &e.e {
            Expr::Rien => self.rien(),
            Expr::Bool(b) => self.constante(Valeur::Bool(*b)),
            Expr::Ent(n) => self.constante(Valeur::Ent(*n)),
            Expr::Grand(s) => self.constante(super::valeurs::entier(Entier::lit(s))),
            Expr::Reel(x) => self.constante(Valeur::Reel(*x)),
            Expr::Imaginaire(x) => self.constante(Valeur::Complexe(0.0, *x)),
            Expr::Texte(s) => self.constante(Valeur::Texte(s.clone())),
            Expr::Compose(l) => {
                for m in l {
                    match m {
                        Morceau::Texte(s) => self.constante(Valeur::Texte(s.clone())),
                        Morceau::Valeur { e, conversion, format } => { self.expr(e)?; if let Some(f) = format { self.expr(f)?; } self.op(Op::Formate(match conversion { Some('r' | 'a') => 2, Some('s') => 4, _ => 0 } | u8::from(format.is_some()))); }
                    }
                }
                if l.is_empty() { self.constante(texte("")); } else { self.op(Op::Compose(l.len() as u32)); }
            }
            Expr::Nom(n) => self.lit(n),
            Expr::Liste(l) => self.suite(l, Op::Liste)?,
            Expr::Tuple(l) => {
                if l.iter().any(|x| matches!(x.e, Expr::Etoile(_))) { self.constante(super::python::native("tuple")); self.suite(l, Op::Liste)?; self.op(Op::Appel(1)); } else { self.suite(l, Op::Tuple)?; }
            }
            Expr::Ensemble(l) => { self.op(Op::Ensemble(0)); for x in l { if let Expr::Etoile(x) = &x.e { self.expr(x)?; self.op(Op::Etend); } else { self.expr(x)?; self.op(Op::AjouteEnsemble(0)); } } }
            Expr::Dict(l) => {
                if l.iter().all(|x| x.0.is_some()) && l.len() < 1000 { for (k, v) in l { if let Some(k) = k { self.expr(k)?; } self.expr(v)?; } self.op(Op::Dict(l.len() as u32)); return Ok(()); }
                self.op(Op::Dict(0));
                for (k, v) in l { match k { Some(k) => { self.expr(k)?; self.expr(v)?; self.op(Op::AjouteDict(0)); } None => { self.expr(v)?; self.op(Op::EtendDict); } } }
            }
            Expr::Etoile(_) => return self.faute("L'étoile ne s'emploie que dans une liste ou un appel."),
            Expr::Moins(x) => match &x.e { Expr::Ent(n) => self.constante(Valeur::Ent(-n)), Expr::Reel(x) => self.constante(Valeur::Reel(-x)), _ => { self.expr(x)?; self.op(Op::Moins); } },
            Expr::Plus(x) => { self.expr(x)?; self.op(Op::Plus); }
            Expr::Inverse(x) => { self.expr(x)?; self.op(Op::Inverse); }
            Expr::Non(x) => { self.expr(x)?; self.op(Op::Non); }
            Expr::Calcul(op, a, b) => { let Some(b2) = B::de(op) else { return self.faute(format!("Opération « {op} » non prise en charge.")) }; self.expr(a)?; self.expr(b)?; self.op(Op::Binaire(b2)); }
            Expr::Compare(a, l) => {
                self.expr(a)?;
                let mut fins = Vec::new();
                for (k, (op, b)) in l.iter().enumerate() {
                    self.expr(b)?;
                    let c = match *op { "==" => C::Egal, "!=" => C::Different, "<" => C::Inf, ">" => C::Sup, "<=" => C::InfEgal, ">=" => C::SupEgal, "is" => C::Est, "is not" => C::NEstPas, "in" => C::Dans, _ => C::HorsDe };
                    if k + 1 == l.len() { self.op(Op::Compare(c)); break; }
                    // a < b < c : b sert deux fois, et n'est calculé qu'une.
                    let m = self.case("".into())?;
                    self.op(Op::Double);
                    self.op(Op::PoseLocal(m));
                    self.op(Op::Compare(c));
                    fins.push(self.op(Op::GardeSiFaux(0)));
                    self.op(Op::Local(m));
                }
                for j in fins { self.vise(j); }
            }
            Expr::Et(a, b) => { self.expr(a)?; let j = self.op(Op::GardeSiFaux(0)); self.expr(b)?; self.vise(j); }
            Expr::Ou(a, b) => { self.expr(a)?; let j = self.op(Op::GardeSiVrai(0)); self.expr(b)?; self.vise(j); }
            Expr::Si(c, a, b) => { let j = self.si_faux(c)?; self.expr(a)?; let fin = self.op(Op::Saute(0)); for j in j { self.vise(j); } self.expr(b)?; self.vise(fin); }
            Expr::Lambda(f) => self.fonction(f)?,
            Expr::Attribut(o, n) => { self.expr(o)?; self.ici().ligne = e.ligne; let k = self.nom(n); self.op(Op::Attribut(k)); }
            Expr::Indice(o, k) => { self.expr(o)?; self.expr(k)?; self.ici().ligne = e.ligne; self.op(Op::Indice); }
            Expr::Tranche(t) => { for x in t { match x { Some(x) => self.expr(x)?, None => self.rien() } } self.op(Op::Tranche); }
            Expr::Morse(n, x) => { self.expr(x)?; self.op(Op::Double); self.pose(n, false); }
            Expr::Pour(x, b) => { self.op(Op::Liste(0)); self.boucles(b, 0, &mut |c, n| { c.expr(x)?; c.op(Op::Ajoute(n)); Ok(()) })?; }
            Expr::PourEnsemble(x, b) => { self.op(Op::Ensemble(0)); self.boucles(b, 0, &mut |c, n| { c.expr(x)?; c.op(Op::AjouteEnsemble(n)); Ok(()) })?; }
            Expr::PourDict(k, v, b) => { self.op(Op::Dict(0)); self.boucles(b, 0, &mut |c, n| { c.expr(k)?; c.expr(v)?; c.op(Op::AjouteDict(n)); Ok(()) })?; }
            Expr::Generateur(f, source) => { self.fonction(f)?; self.expr(source)?; self.op(Op::Iter); self.op(Op::Appel(1)); }
            Expr::Produit(x) => { match x { Some(x) => self.expr(x)?, None => self.rien() } self.op(Op::Produit); }
            Expr::ProduitDe(x) => { self.expr(x)?; self.op(Op::Iter); self.op(Op::ProduitDe); }
            Expr::Appel(f, a) => self.appel(f, a, e.ligne)?,
        }
        Ok(())
    }
    fn suite(&mut self, l: &'a [Ex], fin: fn(u32) -> Op) -> Res<()> {
        if l.len() < 1000 && !l.iter().any(|x| matches!(x.e, Expr::Etoile(_))) { for x in l { self.expr(x)?; } self.op(fin(l.len() as u32)); return Ok(()); }
        self.op(Op::Liste(0));
        for x in l { if let Expr::Etoile(x) = &x.e { self.expr(x)?; self.op(Op::Etend); } else { self.expr(x)?; self.op(Op::Ajoute(0)); } }
        Ok(())
    }
    /// Boucles d'une compréhension ; ses variables ne se voient que d'elle.
    fn boucles(&mut self, b: &'a [Boucle], n: u16, f: &mut dyn FnMut(&mut Self, u16) -> Res<()>) -> Res<()> {
        let Some(((c, e, si), reste)) = b.split_first() else { return f(self, n) };
        self.expr(e)?;
        self.op(Op::Iter);
        let mut noms = Vec::new();
        fn va(c: &Cible, l: &mut Vec<Rc<str>>) { match c { Cible::Nom(n, _) => l.push(n.clone()), Cible::Plusieurs(p) => for c in p { va(c, l); }, Cible::Etoile(c) => va(c, l), _ => {} } }
        va(c, &mut noms);
        let mut avant = Vec::new();
        for n in noms { let k = self.case("".into())?; let p = self.ici(); let d = p.dehors.remove(&n); let v = p.visibles.insert(n.clone(), k); avant.push((n, v, d)); self.op(Op::Renouvelle(k)); }
        let reprise = self.a();
        let fin = self.op(Op::Suivant(0));
        self.cible(c, false)?;
        for s in si { for j in self.si_faux(s)? { let o = &mut self.ici().code.ops[j]; *o = match *o { Op::SiFaux(_) => Op::SiFaux(reprise as u32), Op::SiVrai(_) => Op::SiVrai(reprise as u32), o => o }; } }
        self.boucles(reste, n + 1, f)?;
        self.op(Op::Saute(reprise as u32));
        self.vise(fin);
        for (n, v, d) in avant.into_iter().rev() { let p = self.ici(); if let Some(d) = d { p.dehors.insert(n.clone(), d); } match v { Some(v) => { p.visibles.insert(n, v); } None => { p.visibles.remove(&n); } } }
        Ok(())
    }
    fn appel(&mut self, f: &'a Ex, a: &'a [Arg], ligne: usize) -> Res<()> {
        // « super() » : la classe où la méthode est écrite, et l'objet de la méthode.
        if a.is_empty() && let Expr::Nom(n) = &f.e && &**n == "super" {
            let Some(moi) = self.p.windows(2).rev().find(|w| w[0].sorte == Sorte::Classe && w[1].sorte == Sorte::Fonction).and_then(|w| w[1].premier.clone()) else { return self.faute("super() ne s'emploie que dans une méthode.") };
            self.lit(&"__class__".into());
            self.lit(&moi);
            self.op(Op::Super);
            return Ok(());
        }
        let simple = !a.iter().any(|x| matches!(x, Arg::Etoile(_) | Arg::DeuxEtoiles(_))) && a.len() < 250;
        if !simple {
            self.expr(f)?;
            self.op(Op::Liste(0));
            for x in a { match x { Arg::Place(e) => { self.expr(e)?; self.op(Op::Ajoute(0)); } Arg::Etoile(e) => { self.expr(e)?; self.op(Op::Etend); } _ => {} } }
            self.op(Op::Dict(0));
            for x in a { match x { Arg::Nomme(n, e) => { self.constante(Valeur::Texte(n.clone())); self.expr(e)?; self.op(Op::AjouteDict(0)); } Arg::DeuxEtoiles(e) => { self.expr(e)?; self.op(Op::EtendDict); } _ => {} } }
            self.ici().ligne = ligne;
            self.op(Op::AppelVariable);
            return Ok(());
        }
        // « self.__dict__.update(…) » écrit les champs de l'objet.
        if simple && let Expr::Attribut(d, n) = &f.e && &**n == "update" && let Expr::Attribut(o, d) = &d.e && &**d == "__dict__" {
            self.expr(o)?;
            let mut noms: Vec<Rc<str>> = vec!["__dict__.update".into()];
            for x in a { if let Arg::Place(e) = x { self.expr(e)?; } }
            for x in a { if let Arg::Nomme(n, e) = x { self.expr(e)?; noms.push(n.clone()); } }
            self.ici().ligne = ligne;
            let p = self.ici();
            p.code.appels.push(noms);
            let k = (p.code.appels.len() - 1) as u32;
            self.op(Op::AppelMethodeNomme(a.len() as u16, k));
            return Ok(());
        }
        let methode = if let Expr::Attribut(o, n) = &f.e { self.expr(o)?; Some(n.clone()) } else { self.expr(f)?; None };
        // Les arguments nommés passent après les autres : leur ordre d'écriture ne change pas le résultat.
        for x in a { if let Arg::Place(e) = x { self.expr(e)?; } }
        let mut noms: Vec<Rc<str>> = Vec::new();
        for x in a { if let Arg::Nomme(n, e) = x { if noms.contains(n) { return self.faute(format!("« {n} » est donné deux fois.")); } self.expr(e)?; noms.push(n.clone()); } }
        self.ici().ligne = ligne;
        let n = a.len() as u16;
        match (methode, noms.is_empty()) {
            (None, true) => { self.op(Op::Appel(u32::from(n))); }
            (Some(m), true) => { let k = self.nom(&m); self.op(Op::AppelMethode(n, k)); }
            (m, false) => {
                let avec = m.is_some();
                if let Some(m) = m { noms.insert(0, m); }
                self.ici().code.appels.push(noms);
                let k = self.ici().code.appels.len() as u32 - 1;
                self.op(if avec { Op::AppelMethodeNomme(n, k) } else { Op::AppelNomme(n, k) });
            }
        }
        Ok(())
    }
}
