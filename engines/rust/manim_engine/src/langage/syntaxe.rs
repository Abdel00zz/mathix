//! Arbre d'une scène et son lecteur : le sous-ensemble de Python qu'emploient les scènes Manim.
use super::lexique::{Jeton, jetons};
use crate::Erreur;
use std::rc::Rc;

#[derive(Debug)]
pub struct Ex { pub e: Expr, pub ligne: usize }
type Bx = Box<Ex>;
/// Un `for … in … if …` d'une compréhension.
pub type Boucle = (Cible, Ex, Vec<Ex>);

#[derive(Debug)]
pub enum Expr {
    Rien,
    Bool(bool),
    Ent(i64),
    Grand(Rc<str>),
    Reel(f64),
    Imaginaire(f64),
    Texte(Rc<str>),
    /// Morceaux d'un `f"…"`.
    Compose(Vec<Morceau>),
    Nom(Rc<str>),
    Liste(Vec<Ex>),
    Tuple(Vec<Ex>),
    Ensemble(Vec<Ex>),
    /// Sans clé, la valeur est un dictionnaire versé avec `**`.
    Dict(Vec<(Option<Ex>, Ex)>),
    /// `*suite`, dans une liste ou un tuple.
    Etoile(Bx),
    Moins(Bx),
    Plus(Bx),
    Inverse(Bx),
    Non(Bx),
    Calcul(&'static str, Bx, Bx),
    Compare(Bx, Vec<(&'static str, Ex)>),
    Et(Bx, Bx),
    Ou(Bx, Bx),
    Si(Bx, Bx, Bx),
    Appel(Bx, Vec<Arg>),
    Attribut(Bx, Rc<str>),
    Indice(Bx, Bx),
    Tranche([Option<Bx>; 3]),
    Lambda(Rc<Fonction>),
    /// `nom := valeur`
    Morse(Rc<str>, Bx),
    Pour(Bx, Vec<Boucle>),
    PourEnsemble(Bx, Vec<Boucle>),
    PourDict(Bx, Bx, Vec<Boucle>),
    /// `(x for x in …)` : une fonction qui produit ses valeurs à la demande, et sa première suite.
    Generateur(Rc<Fonction>, Bx),
    Produit(Option<Bx>),
    ProduitDe(Bx),
}
#[derive(Debug)]
pub enum Morceau { Texte(Rc<str>), Valeur { e: Ex, conversion: Option<char>, format: Option<Ex> } }

#[derive(Debug)]
pub enum Arg { Place(Ex), Nomme(Rc<str>, Ex), Etoile(Ex), DeuxEtoiles(Ex) }

#[derive(Debug)]
pub enum Cible { Nom(Rc<str>, usize), Plusieurs(Vec<Cible>), Attribut(Ex, Rc<str>), Indice(Ex, Ex), Etoile(Box<Cible>) }

#[derive(Debug)]
pub struct Fonction {
    pub nom: Rc<str>, pub params: Vec<(Rc<str>, Option<Ex>)>,
    /// Rang du premier paramètre qui ne se donne que par son nom.
    pub places: usize,
    pub reste: Option<Rc<str>>, pub cles: Option<Rc<str>>, pub corps: Vec<Ins>, pub ligne: usize,
    /// La fonction contient `yield` : l'appeler donne un générateur.
    pub produit: bool,
    pub decorateurs: Vec<Ex>,
}

#[derive(Debug)]
pub struct Ins { pub i: Instr, pub ligne: usize }

#[derive(Debug)]
pub enum Instr {
    Expr(Ex),
    Affecte(Vec<Cible>, Ex),
    Augmente(Cible, &'static str, Ex),
    /// `x: type` ou `x: type = valeur` : un champ de `@dataclass`.
    Annonce(Rc<str>, Option<Ex>),
    Si(Vec<(Ex, Vec<Ins>)>, Vec<Ins>),
    Pour(Cible, Ex, Vec<Ins>, Vec<Ins>),
    Tantque(Ex, Vec<Ins>, Vec<Ins>),
    Def(Rc<Fonction>),
    Classe { nom: Rc<str>, parents: Vec<Ex>, corps: Vec<Ins>, decorateurs: Vec<Ex> },
    Retour(Option<Ex>),
    Essaie { corps: Vec<Ins>, attrapes: Vec<Attrape>, sinon: Vec<Ins>, enfin: Vec<Ins> },
    Leve(Option<Ex>),
    Affirme(Ex, Option<Ex>),
    Avec(Vec<(Ex, Option<Cible>)>, Vec<Ins>),
    Efface(Vec<Cible>),
    Cas(Ex, Vec<(Motif, Option<Ex>, Vec<Ins>)>),
    /// `global` ou `nonlocal`.
    Dehors(Vec<Rc<str>>, bool),
    Passe,
    Casse,
    Continue,
}
/// `except genre as nom:`
#[derive(Debug)]
pub struct Attrape { pub genre: Option<Ex>, pub nom: Option<Rc<str>>, pub corps: Vec<Ins> }
#[derive(Debug)]
pub enum Motif { Tout, Valeur(Ex), Nom(Rc<str>, Option<Box<Motif>>), Ou(Vec<Motif>), Suite(Vec<Motif>), Reste(Option<Rc<str>>), Dict(Vec<(Ex, Motif)>), Classe(Ex, Vec<(Option<Rc<str>>, Motif)>) }

/// Opérations à la suite dans une même expression : au-delà, la lire épuiserait la pile.
const LONGUEUR: usize = 500;
/// `produit` : pour chaque fonction en cours de lecture, si un `yield` y a été vu.
struct Lecteur { j: Vec<(Jeton, usize)>, i: usize, niveau: usize, produit: Vec<bool> }
type Res<T> = Result<T, Erreur>;

/// Bibliothèques de Python écrites en Python : elles se lisent quand une scène les demande.
const BIBLIOTHEQUES: &[(&str, &str)] = &[("textwrap", include_str!("bibliotheques/textwrap.py")), ("datetime", include_str!("bibliotheques/datetime.py"))];
pub fn lis(source: &str) -> Res<Vec<Ins>> {
    let mut l = Lecteur { j: jetons(source)?, i: 0, niveau: 0, produit: Vec::new() };
    let mut r = Vec::new();
    while l.voir() != &Jeton::Fin {
        if l.prend_jeton(&Jeton::Ligne) { continue; }
        if l.voir() == &Jeton::Entre { return Err(l.erreur("Retrait inattendu.")); }
        l.instruction(&mut r)?;
    }
    Ok(r)
}

const RESERVES: &[&str] = &["and", "or", "not", "in", "is", "if", "else", "elif", "for", "while", "def", "class", "return", "lambda", "pass", "break", "continue", "import", "from", "as", "with", "try", "except", "finally", "raise", "global", "nonlocal", "del", "yield", "async", "await", "assert"];

impl Lecteur {
    fn voir(&self) -> &Jeton { &self.j[self.i].0 }
    fn ligne(&self) -> usize { self.j[self.i].1 }
    fn erreur(&self, m: impl Into<String>) -> Erreur { Erreur::new(self.ligne(), m) }
    fn avance(&mut self) -> Jeton { let j = self.j[self.i].0.clone(); if self.i + 1 < self.j.len() { self.i += 1; } j }
    fn prend_jeton(&mut self, j: &Jeton) -> bool { let ok = self.voir() == j; if ok { self.avance(); } ok }
    fn est(&self, s: &str) -> bool { matches!(self.voir(), Jeton::Signe(x) if *x == s) }
    fn prend(&mut self, s: &str) -> bool { let ok = self.est(s); if ok { self.avance(); } ok }
    fn est_mot(&self, s: &str) -> bool { matches!(self.voir(), Jeton::Nom(x) if &**x == s) }
    fn prend_mot(&mut self, s: &str) -> bool { let ok = self.est_mot(s); if ok { self.avance(); } ok }
    fn exige(&mut self, s: &str) -> Res<()> { if self.prend(s) { Ok(()) } else { Err(self.erreur(format!("« {s} » attendu, {} trouvé.", self.montre()))) } }
    fn montre(&self) -> String {
        match self.voir() {
            Jeton::Nom(n) => format!("« {n} »"), Jeton::Ent(n) => format!("« {n} »"), Jeton::Grand(n) => format!("« {n} »"), Jeton::Reel(x) => format!("« {x} »"), Jeton::Imaginaire(x) => format!("« {x}j »"), Jeton::Texte(..) => "un texte".into(),
            Jeton::Signe(s) => format!("« {s} »"), Jeton::Ligne => "la fin de la ligne".into(), Jeton::Entre => "un retrait".into(), Jeton::Sort => "la fin du bloc".into(), Jeton::Fin => "la fin de la scène".into(),
        }
    }
    fn nom(&mut self) -> Res<Rc<str>> {
        match self.voir() {
            Jeton::Nom(n) if !RESERVES.contains(&&**n) => { let n = n.clone(); self.avance(); Ok(n) }
            _ => Err(self.erreur(format!("Un nom est attendu, {} trouvé.", self.montre()))),
        }
    }

    fn bloc(&mut self) -> Res<Vec<Ins>> {
        self.exige(":")?;
        let mut r = Vec::new();
        if !self.prend_jeton(&Jeton::Ligne) { self.simples(&mut r)?; return Ok(r); }
        if !self.prend_jeton(&Jeton::Entre) { return Err(self.erreur("Un bloc en retrait est attendu ici.")); }
        self.niveau += 1;
        if self.niveau > 40 { return Err(self.erreur("Blocs trop imbriqués.")); }
        while !self.prend_jeton(&Jeton::Sort) {
            if self.prend_jeton(&Jeton::Ligne) { continue; }
            if self.voir() == &Jeton::Fin { break; }
            if self.voir() == &Jeton::Entre { return Err(self.erreur("Retrait inattendu.")); }
            self.instruction(&mut r)?;
        }
        self.niveau -= 1;
        Ok(r)
    }

    fn mot_suivant(&self, k: usize) -> Option<&Jeton> { self.j.get(self.i + k).map(|x| &x.0) }
    fn instruction(&mut self, r: &mut Vec<Ins>) -> Res<()> {
        let ligne = self.ligne();
        let mut decorateurs = Vec::new();
        while self.prend("@") { decorateurs.push(self.expr()?); if !self.prend_jeton(&Jeton::Ligne) { return Err(self.erreur("Un décorateur occupe sa propre ligne.")); } }
        let mot = match self.voir() { Jeton::Nom(n) => n.to_string(), _ => String::new() };
        if !decorateurs.is_empty() && !matches!(mot.as_str(), "def" | "class") { return Err(self.erreur("Un décorateur précède une fonction ou une classe.")); }
        let i = match mot.as_str() {
            "if" => {
                self.avance();
                let mut cas = vec![(self.expr()?, self.bloc()?)];
                let mut sinon = Vec::new();
                loop {
                    if self.prend_mot("elif") { let c = self.expr()?; cas.push((c, self.bloc()?)); }
                    else { if self.prend_mot("else") { sinon = self.bloc()?; } break; }
                }
                Instr::Si(cas, sinon)
            }
            "for" => { self.avance(); let c = self.cibles()?; if !self.prend_mot("in") { return Err(self.erreur("« in » attendu.")); } let e = self.liste()?; let b = self.bloc()?; Instr::Pour(c, e, b, self.sinon()?) }
            "while" => { self.avance(); let c = self.expr()?; let b = self.bloc()?; Instr::Tantque(c, b, self.sinon()?) }
            "def" => Instr::Def(Rc::new(self.definition(decorateurs)?)),
            "class" => {
                self.avance();
                let nom = self.nom()?;
                let mut parents = Vec::new();
                if self.prend("(") {
                    while !self.est(")") {
                        // « metaclass=ABCMeta » ne change rien ici.
                        if let (Jeton::Nom(_), Some(Jeton::Signe("="))) = (self.voir(), self.mot_suivant(1)) { self.avance(); self.avance(); self.expr()?; } else { parents.push(self.expr()?); }
                        if !self.prend(",") { break; }
                    }
                    self.exige(")")?;
                }
                Instr::Classe { nom, parents, corps: self.bloc()?, decorateurs }
            }
            "try" => {
                self.avance();
                let corps = self.bloc()?;
                let (mut attrapes, mut sinon, mut enfin) = (Vec::new(), Vec::new(), Vec::new());
                while self.prend_mot("except") {
                    let genre = if self.est(":") { None } else { Some(self.liste()?) };
                    let nom = if self.prend_mot("as") { Some(self.nom()?) } else { None };
                    attrapes.push(Attrape { genre, nom, corps: self.bloc()? });
                }
                if self.prend_mot("else") { sinon = self.bloc()?; }
                if self.prend_mot("finally") { enfin = self.bloc()?; }
                if attrapes.is_empty() && enfin.is_empty() { return Err(Erreur::new(ligne, "« try » attend un « except » ou un « finally ».")); }
                Instr::Essaie { corps, attrapes, sinon, enfin }
            }
            "with" => {
                self.avance();
                let p = self.est("(") && self.parenthese_de_with();
                if p { self.avance(); }
                let mut l = Vec::new();
                loop { let e = self.expr()?; let c = if self.prend_mot("as") { Some(self.cible_seule()?) } else { None }; l.push((e, c)); if !self.prend(",") || self.est(")") { break; } }
                if p { self.exige(")")?; }
                Instr::Avec(l, self.bloc()?)
            }
            "match" if self.est_cas() => self.selon()?,
            "async" | "await" => return Err(self.erreur(format!("« {mot} » n'est pas pris en charge dans une scène."))),
            "except" | "finally" | "else" | "elif" => return Err(self.erreur(format!("« {mot} » n'a pas de bloc auquel se rattacher : vérifiez le retrait de la ligne."))),
            _ => return self.simples(r),
        };
        r.push(Ins { i, ligne });
        Ok(())
    }
    fn sinon(&mut self) -> Res<Vec<Ins>> { if self.prend_mot("else") { self.bloc() } else { Ok(Vec::new()) } }
    fn definition(&mut self, decorateurs: Vec<Ex>) -> Res<Fonction> {
        let ligne = self.ligne();
        self.avance();
        let nom = self.nom()?;
        self.exige("(")?;
        let (params, places, reste, cles) = self.params(")")?;
        self.exige(")")?;
        if self.prend("->") { self.expr()?; }
        self.produit.push(false);
        let corps = self.bloc()?;
        let produit = self.produit.pop().unwrap_or(false);
        Ok(Fonction { nom, params, places, reste, cles, corps, ligne, produit, decorateurs })
    }
    /// « with (a as b, c as d): » : la parenthèse entoure toute la liste, et non une expression.
    fn parenthese_de_with(&self) -> bool {
        let (mut n, mut k) = (0, self.i);
        while let Some((x, _)) = self.j.get(k) {
            match x { Jeton::Signe("(" | "[" | "{") => n += 1, Jeton::Signe(")" | "]" | "}") => { n -= 1; if n == 0 { return matches!(self.j.get(k + 1), Some((Jeton::Signe(":"), _))); } } Jeton::Fin => return false, _ => {} }
            k += 1;
        }
        false
    }
    /// « match » reste un nom ordinaire, sauf devant un bloc de « case ».
    fn est_cas(&self) -> bool {
        let mut k = self.i + 1;
        while let Some((x, _)) = self.j.get(k) { if matches!(x, Jeton::Ligne | Jeton::Fin) { break; } k += 1; }
        k > self.i + 2 && matches!(self.j[k - 1].0, Jeton::Signe(":")) && matches!(self.j.get(k + 1), Some((Jeton::Entre, _))) && matches!(self.j.get(k + 2), Some((Jeton::Nom(n), _)) if &**n == "case")
    }
    fn selon(&mut self) -> Res<Instr> {
        self.avance();
        let e = self.liste()?;
        self.exige(":")?;
        self.avance(); self.avance();
        let mut l = Vec::new();
        while !self.prend_jeton(&Jeton::Sort) {
            if self.prend_jeton(&Jeton::Ligne) { continue; }
            if !self.prend_mot("case") { return Err(self.erreur(format!("« case » attendu, {} trouvé.", self.montre()))); }
            let m = self.motifs()?;
            let si = if self.prend_mot("if") { Some(self.expr()?) } else { None };
            l.push((m, si, self.bloc()?));
        }
        Ok(Instr::Cas(e, l))
    }
    fn motifs(&mut self) -> Res<Motif> {
        let m = self.motif()?;
        if !self.est(",") { return Ok(m); }
        let mut l = vec![m];
        while self.prend(",") { if self.est(":") || self.est_mot("if") { break; } l.push(self.motif()?); }
        Ok(Motif::Suite(l))
    }
    fn motif(&mut self) -> Res<Motif> {
        self.niveau += 1;
        if self.niveau > 90 { return Err(self.erreur("Motif trop imbriqué.")); }
        let mut l = vec![self.motif_simple()?];
        while self.prend("|") { l.push(self.motif_simple()?); }
        let m = if l.len() == 1 { l.pop().unwrap() } else { Motif::Ou(l) };
        self.niveau -= 1;
        Ok(if self.prend_mot("as") { Motif::Nom(self.nom()?, Some(Box::new(m))) } else { m })
    }
    fn motif_simple(&mut self) -> Res<Motif> {
        for (ouvre, ferme) in [("(", ")"), ("[", "]")] {
            if self.prend(ouvre) {
                let (mut l, mut suite) = (Vec::new(), ouvre == "[");
                while !self.est(ferme) { l.push(self.motif()?); if !self.prend(",") { break; } suite = true; }
                self.exige(ferme)?;
                return Ok(if suite || l.is_empty() { Motif::Suite(l) } else { l.pop().unwrap() });
            }
        }
        if self.prend("*") { let n = self.nom()?; return Ok(Motif::Reste((&*n != "_").then_some(n))); }
        if self.prend("{") {
            let mut l = Vec::new();
            while !self.est("}") { let k = self.calcule(5)?; self.exige(":")?; l.push((k, self.motif()?)); if !self.prend(",") { break; } }
            self.exige("}")?;
            return Ok(Motif::Dict(l));
        }
        if let Jeton::Nom(n) = self.voir().clone() && !matches!(&*n, "None" | "True" | "False") && !matches!(self.mot_suivant(1), Some(Jeton::Signe("." | "("))) {
            self.nom()?;
            return Ok(if &*n == "_" { Motif::Tout } else { Motif::Nom(n, None) });
        }
        // « Point(x=0, y=a) » : un genre et ses champs ; sinon une valeur.
        if let Jeton::Nom(_) = self.voir() {
            let ligne = self.ligne();
            let mut e = self.atome()?;
            while self.prend(".") { let n = self.nom()?; e = Ex { ligne, e: Expr::Attribut(Box::new(e), n) }; }
            if !self.prend("(") { return Ok(Motif::Valeur(e)); }
            let mut l = Vec::new();
            while !self.est(")") {
                let n = if let (Jeton::Nom(n), Some(Jeton::Signe("="))) = (self.voir().clone(), self.mot_suivant(1)) { self.avance(); self.avance(); Some(n) } else { None };
                l.push((n, self.motif()?));
                if !self.prend(",") { break; }
            }
            self.exige(")")?;
            return Ok(Motif::Classe(e, l));
        }
        Ok(Motif::Valeur(self.calcule(5)?))
    }

    /// Instructions d'une ligne, séparées par « ; ».
    fn simples(&mut self, r: &mut Vec<Ins>) -> Res<()> {
        loop {
            let ligne = self.ligne();
            let i = self.simple()?;
            r.push(Ins { i, ligne });
            if self.prend(";") && self.voir() != &Jeton::Ligne { continue; }
            if !self.prend_jeton(&Jeton::Ligne) { return Err(self.erreur(format!("Fin de ligne attendue, {} trouvé.", self.montre()))); }
            return Ok(());
        }
    }
    fn simple(&mut self) -> Res<Instr> {
        if self.prend_mot("pass") { return Ok(Instr::Passe); }
        if self.prend_mot("break") { return Ok(Instr::Casse); }
        if self.prend_mot("continue") { return Ok(Instr::Continue); }
        for (mot, partout) in [("global", true), ("nonlocal", false)] {
            if self.prend_mot(mot) { let mut l = vec![self.nom()?]; while self.prend(",") { l.push(self.nom()?); } return Ok(Instr::Dehors(l, partout)); }
        }
        if self.prend_mot("return") { return Ok(Instr::Retour(if self.voir() == &Jeton::Ligne { None } else { Some(self.liste()?) })); }
        if self.prend_mot("raise") { let e = if self.voir() == &Jeton::Ligne { None } else { Some(self.expr()?) }; if self.prend_mot("from") { self.expr()?; } return Ok(Instr::Leve(e)); }
        if self.prend_mot("assert") { let e = self.expr()?; return Ok(Instr::Affirme(e, if self.prend(",") { Some(self.expr()?) } else { None })); }
        if self.prend_mot("del") { let e = self.liste()?; return Ok(Instr::Efface(match self.cible(e)? { Cible::Plusieurs(l) => l, c => vec![c] })); }
        if self.est_mot("import") || self.est_mot("from") {
            // Seules les bibliothèques d'une scène Manim sont admises ; elles sont déjà dans le moteur.
            let (ligne, de) = (self.ligne(), self.est_mot("from"));
            self.avance();
            // « import math, random as r » : autant de lignes que de bibliothèques.
            if !de {
                let (mut parts, mut k) = (vec![String::from("import")], self.i);
                while !matches!(self.j[k].0, Jeton::Ligne | Jeton::Fin) {
                    match &self.j[k].0 { Jeton::Signe(",") => parts.push("import".into()), Jeton::Signe(s) => parts.last_mut().unwrap().push_str(s), Jeton::Nom(n) => { let p = parts.last_mut().unwrap(); if !p.ends_with('.') { p.push(' '); } p.push_str(n); } _ => {} }
                    k += 1;
                }
                if parts.len() > 1 {
                    self.i = k;
                    let mut corps = lis(&parts.join("\n"))?;
                    for x in &mut corps { x.ligne = ligne; }
                    return Ok(Instr::Si(vec![(Ex { e: Expr::Bool(true), ligne }, corps)], Vec::new()));
                }
            }
            let m = self.nom()?;
            let ecrite = BIBLIOTHEQUES.iter().find(|x| x.0 == &*m);
            if ecrite.is_none() && !matches!(&*m, "manim" | "numpy" | "math" | "random" | "itertools" | "functools" | "typing" | "manimlib" | "__future__" | "sympy" | "scipy" | "collections" | "dataclasses" | "enum" | "abc" | "copy" | "operator" | "string" | "cmath" | "contextlib" | "colorsys" | "heapq" | "bisect" | "warnings" | "fractions" | "statistics" | "colour" | "time" | "sys") {
                // La faute vient quand la ligne se joue : l'auteur peut la rattraper par « except ImportError ».
                while self.voir() != &Jeton::Ligne { self.avance(); }
                let ex = |e| Ex { e, ligne };
                return Ok(Instr::Expr(ex(Expr::Appel(Box::new(ex(Expr::Nom("__absente".into()))), vec![Arg::Place(ex(Expr::Texte(m)))]))));
            }
            // « from itertools import combinations, product as croise » : chaque nom devient une variable.
            let mut noms = Vec::new();
            let mut sous = Vec::new();
            while self.prend(".") { sous.push(self.nom()?); }
            // « scipy.integrate » : ses fonctions sont rangées dans scipy même ; numpy garde ses parties.
            let origine = |ligne| { if ecrite.is_some() { return Ex { e: Expr::Nom(format!("_{m}_").into()), ligne }; } let mut e = Ex { e: Expr::Nom(if &*m == "numpy" { "np".into() } else if &*m == "collections" && sous.first().is_some_and(|s| &**s == "abc") { "typing".into() } else { m.clone() }), ligne }; if &*m == "numpy" { for s in &sous { e = Ex { e: Expr::Attribut(Box::new(e), s.clone()), ligne }; } } e };
            let choisis = de && self.prend_mot("import");
            // Une bibliothèque écrite en Python se définit d'abord ; ses noms viennent ensuite, comme pour les autres.
            if let Some((_, source)) = ecrite {
                let mut corps = lis(source)?;
                if choisis {
                    let p = self.prend("(");
                    loop { let n = self.nom()?; let alias = if self.prend_mot("as") { self.nom()? } else { n.clone() }; corps.push(Ins { ligne, i: Instr::Affecte(vec![Cible::Nom(alias, ligne)], Ex { e: Expr::Attribut(Box::new(origine(ligne)), n), ligne }) }); if !self.prend(",") || self.est(")") { break; } }
                    if p { self.exige(")")?; }
                } else {
                    let alias = if self.prend_mot("as") { self.nom()? } else { m.clone() };
                    corps.push(Ins { ligne, i: Instr::Affecte(vec![Cible::Nom(alias, ligne)], origine(ligne)) });
                }
                return Ok(Instr::Si(vec![(Ex { e: Expr::Bool(true), ligne }, corps)], Vec::new()));
            }
            if choisis && self.prend("*") {
                // « from sympy import * » : tous ses noms, comme en Python.
                noms.extend(crate::objets::catalogue::etoile(&m).iter().map(|n| (Rc::from(*n), Rc::from(*n))));
            } else if choisis {
                let p = self.prend("(");
                loop { let n = self.nom()?; let alias = if self.prend_mot("as") { self.nom()? } else { n.clone() }; noms.push((n, alias)); if !self.prend(",") || self.est(")") { break; } }
                if p { self.exige(")")?; }
            } else {
                let alias = if self.prend_mot("as") { Some(self.nom()?) } else { None };
                if let Some(x) = alias { let e = origine(ligne); return Ok(if (&*x == "np" && sous.is_empty()) || x == m { Instr::Passe } else { Instr::Affecte(vec![Cible::Nom(x, ligne)], e) }); }
            }
            while self.voir() != &Jeton::Ligne { self.avance(); }
            // Les noms de Manim sont déjà là ; un autre nom qu'on leur donne devient une variable.
            if matches!(&*m, "manim" | "manimlib") { noms.retain(|(n, x)| n != x); }
            if noms.is_empty() || &*m == "__future__" { return Ok(Instr::Passe); }
            let de_manim = matches!(&*m, "manim" | "manimlib");
            let v = noms.iter().map(|(n, _)| Ex { e: if de_manim { Expr::Nom(n.clone()) } else { Expr::Attribut(Box::new(origine(ligne)), n.clone()) }, ligne }).collect();
            return Ok(Instr::Affecte(vec![Cible::Plusieurs(noms.into_iter().map(|(_, x)| Cible::Nom(x, ligne)).collect())], Ex { e: Expr::Tuple(v), ligne }));
        }
        let e = self.liste()?;
        for (s, op) in [("+=", "+"), ("-=", "-"), ("*=", "*"), ("/=", "/"), ("//=", "//"), ("**=", "**"), ("%=", "%"), ("@=", "@"), ("&=", "&"), ("|=", "|"), ("^=", "^"), ("<<=", "<<"), (">>=", ">>")] {
            if self.prend(s) { let v = self.liste()?; return Ok(Instr::Augmente(self.cible(e)?, op, v)); }
        }
        if self.prend(":") {
            let _ = self.expr()?;
            if let Expr::Nom(n) = &e.e { let n = n.clone(); return Ok(Instr::Annonce(n, if self.prend("=") { Some(self.liste()?) } else { None })); }
            if !self.est("=") { return Ok(Instr::Passe); }
        }
        if !self.est("=") { return Ok(Instr::Expr(e)); }
        let mut cibles = vec![self.cible(e)?];
        self.avance();
        let mut v = self.liste()?;
        while self.prend("=") { cibles.push(self.cible(v)?); v = self.liste()?; }
        Ok(Instr::Affecte(cibles, v))
    }
    fn cible(&self, e: Ex) -> Res<Cible> {
        let ligne = e.ligne;
        Ok(match e.e {
            Expr::Nom(n) => Cible::Nom(n, ligne),
            Expr::Etoile(x) => Cible::Etoile(Box::new(self.cible(*x)?)),
            Expr::Attribut(o, n) => Cible::Attribut(*o, n),
            Expr::Indice(o, k) => Cible::Indice(*o, *k),
            Expr::Tuple(l) | Expr::Liste(l) => Cible::Plusieurs(l.into_iter().map(|x| self.cible(x)).collect::<Res<_>>()?),
            _ => return Err(Erreur::new(ligne, "On ne peut pas affecter une valeur à cette expression.")),
        })
    }
    fn cible_seule(&mut self) -> Res<Cible> { let e = if self.est("(") || self.est("[") { self.atome()? } else { self.poste()? }; self.cible(e) }
    fn cibles(&mut self) -> Res<Cible> {
        let mut l = Vec::new();
        let mut plusieurs = false;
        loop {
            let etoile = self.prend("*");
            let c = self.cible_seule()?;
            l.push(if etoile { Cible::Etoile(Box::new(c)) } else { c });
            if !self.prend(",") { break; }
            plusieurs = true;
            if self.est_mot("in") { break; }
        }
        Ok(if plusieurs { Cible::Plusieurs(l) } else { l.pop().unwrap() })
    }
    #[allow(clippy::type_complexity)]
    fn params(&mut self, fin: &str) -> Res<(Vec<(Rc<str>, Option<Ex>)>, usize, Option<Rc<str>>, Option<Rc<str>>)> {
        let (mut p, mut places, mut reste, mut cles) = (Vec::<(Rc<str>, Option<Ex>)>::new(), None, None, None);
        while !self.est(fin) {
            if self.prend("**") { cles = Some(self.nom()?); if fin == ")" && self.prend(":") { self.expr()?; } }
            else if self.prend("*") { places = Some(p.len()); if !self.est(",") { reste = Some(self.nom()?); if fin == ")" && self.prend(":") { self.expr()?; } } }
            else if self.prend("/") {}
            else {
                let n = self.nom()?;
                if p.iter().any(|x| x.0 == n) { return Err(self.erreur(format!("« {n} » figure deux fois dans cette liste."))); }
                if fin == ")" && self.prend(":") { self.expr()?; }
                let d = if self.prend("=") { Some(self.expr()?) } else { None };
                p.push((n, d));
            }
            if !self.prend(",") { break; }
        }
        let k = places.unwrap_or(p.len());
        Ok((p, k, reste, cles))
    }

    /// `a, b, c` sans parenthèses donne un tuple.
    fn liste(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        let e = self.terme()?;
        if !self.est(",") { return Ok(e); }
        let mut l = vec![e];
        while self.prend(",") {
            if matches!(self.voir(), Jeton::Ligne) || ["=", ")", "]", "}", ":"].iter().any(|s| self.est(s)) { break; }
            l.push(self.terme()?);
        }
        Ok(Ex { e: Expr::Tuple(l), ligne })
    }
    /// Un élément d'une liste : `x`, ou `*suite`.
    fn terme(&mut self) -> Res<Ex> { let ligne = self.ligne(); if self.prend("*") { let e = self.ou()?; return Ok(Ex { e: Expr::Etoile(Box::new(e)), ligne }); } self.expr() }
    fn expr(&mut self) -> Res<Ex> {
        self.descend(Self::expression)
    }
    /// Garde-fou : une expression sans fin ne doit pas épuiser la pile.
    fn descend(&mut self, f: fn(&mut Self) -> Res<Ex>) -> Res<Ex> {
        self.niveau += 1;
        if self.niveau > 90 { return Err(self.erreur("Expression trop imbriquée.")); }
        let r = f(self);
        self.niveau -= 1;
        r
    }
    fn expression(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        if self.prend_mot("lambda") { return self.lambda(ligne); }
        if self.prend_mot("yield") { return self.produis(ligne); }
        if let Some(Jeton::Signe(":=")) = self.mot_suivant(1) && let Jeton::Nom(n) = self.voir().clone() { self.nom()?; self.avance(); let e = self.expr()?; return Ok(Ex { e: Expr::Morse(n, Box::new(e)), ligne }); }
        let a = self.ou()?;
        if self.prend_mot("if") {
            let c = self.ou()?;
            if !self.prend_mot("else") { return Err(self.erreur("« else » attendu.")); }
            let b = self.expr()?;
            return Ok(Ex { e: Expr::Si(Box::new(c), Box::new(a), Box::new(b)), ligne });
        }
        Ok(a)
    }
    fn lambda(&mut self, ligne: usize) -> Res<Ex> {
        let (params, places, reste, cles) = self.params(":")?;
        self.exige(":")?;
        self.produit.push(false);
        let e = self.expr()?;
        let produit = self.produit.pop().unwrap_or(false);
        let corps = vec![Ins { ligne: e.ligne, i: Instr::Retour(Some(e)) }];
        Ok(Ex { e: Expr::Lambda(Rc::new(Fonction { nom: "lambda".into(), params, places, reste, cles, corps, ligne, produit, decorateurs: Vec::new() })), ligne })
    }
    fn produis(&mut self, ligne: usize) -> Res<Ex> {
        match self.produit.last_mut() { Some(p) => *p = true, None => return Err(self.erreur("« yield » ne s'emploie que dans une fonction.")) }
        if self.prend_mot("from") { let e = self.expr()?; return Ok(Ex { e: Expr::ProduitDe(Box::new(e)), ligne }); }
        let e = if matches!(self.voir(), Jeton::Ligne) || self.est(")") { None } else { Some(Box::new(self.liste()?)) };
        Ok(Ex { e: Expr::Produit(e), ligne })
    }
    fn ou(&mut self) -> Res<Ex> { let mut a = self.et()?; let mut n = 0; while self.prend_mot("or") { n = self.suite_de(n)?; let b = self.et()?; a = Ex { ligne: a.ligne, e: Expr::Ou(Box::new(a), Box::new(b)) }; } Ok(a) }
    fn suite_de(&self, n: usize) -> Res<usize> { if n >= LONGUEUR { return Err(self.erreur("Calcul trop long pour une seule ligne.")); } Ok(n + 1) }
    fn et(&mut self) -> Res<Ex> { let mut a = self.non()?; let mut n = 0; while self.prend_mot("and") { n = self.suite_de(n)?; let b = self.non()?; a = Ex { ligne: a.ligne, e: Expr::Et(Box::new(a), Box::new(b)) }; } Ok(a) }
    fn non(&mut self) -> Res<Ex> { let ligne = self.ligne(); if self.prend_mot("not") { return Ok(Ex { e: Expr::Non(Box::new(self.descend(Self::non)?)), ligne }); } self.compare() }
    fn compare(&mut self) -> Res<Ex> {
        let a = self.calcule(1)?;
        let mut l = Vec::new();
        loop {
            let op = if let Some(s) = ["==", "!=", "<=", ">=", "<", ">"].iter().find(|s| self.est(s)) { self.avance(); *s }
                else if self.prend_mot("in") { "in" }
                else if self.est_mot("not") { self.avance(); if !self.prend_mot("in") { return Err(self.erreur("« in » attendu après « not ».")); } "not in" }
                else if self.prend_mot("is") { if self.prend_mot("not") { "is not" } else { "is" } }
                else { break };
            l.push((op, self.calcule(1)?));
        }
        Ok(if l.is_empty() { a } else { Ex { ligne: a.ligne, e: Expr::Compare(Box::new(a), l) } })
    }
    /// Opérations à deux valeurs : la plus forte d'abord, de gauche à droite.
    fn calcule(&mut self, force: u8) -> Res<Ex> {
        let mut a = self.signe()?;
        let mut long = 0;
        loop {
            let Jeton::Signe(s) = *self.voir() else { return Ok(a) };
            let f = match s { "|" => 1, "^" => 2, "&" => 3, "<<" | ">>" => 4, "+" | "-" => 5, "*" | "/" | "//" | "%" | "@" => 6, _ => return Ok(a) };
            if f < force { return Ok(a); }
            long = self.suite_de(long)?;
            let ligne = self.ligne();
            self.avance();
            let b = self.calcule(f + 1)?;
            a = Ex { ligne, e: Expr::Calcul(s, Box::new(a), Box::new(b)) };
        }
    }
    fn signe(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        if self.prend("-") { return Ok(Ex { e: Expr::Moins(Box::new(self.descend(Self::signe)?)), ligne }); }
        if self.prend("+") { return Ok(Ex { e: Expr::Plus(Box::new(self.descend(Self::signe)?)), ligne }); }
        if self.prend("~") { return Ok(Ex { e: Expr::Inverse(Box::new(self.descend(Self::signe)?)), ligne }); }
        let a = self.poste()?;
        if self.prend("**") { let b = self.descend(Self::signe)?; return Ok(Ex { ligne, e: Expr::Calcul("**", Box::new(a), Box::new(b)) }); }
        Ok(a)
    }
    fn poste(&mut self) -> Res<Ex> {
        let mut a = self.atome()?;
        for _ in 0..LONGUEUR {
            let ligne = self.ligne();
            if self.prend(".") { let n = match self.avance() { Jeton::Nom(n) => n, _ => return Err(self.erreur("Un nom est attendu après le point.")) }; a = Ex { ligne, e: Expr::Attribut(Box::new(a), n) }; }
            else if self.prend("(") {
                let mut args = Vec::new();
                while !self.est(")") {
                    if self.prend("**") { args.push(Arg::DeuxEtoiles(self.expr()?)); }
                    else if self.prend("*") { args.push(Arg::Etoile(self.expr()?)); }
                    else if let (Jeton::Nom(n), Some((Jeton::Signe("="), _))) = (self.voir().clone(), self.j.get(self.i + 1)) { self.avance(); self.avance(); args.push(Arg::Nomme(n, self.expr()?)); }
                    else { let e = self.expr()?; let e = if self.est_mot("for") { self.generateur(e)? } else { e }; args.push(Arg::Place(e)); }
                    if !self.prend(",") { break; }
                }
                self.exige(")")?;
                a = Ex { ligne, e: Expr::Appel(Box::new(a), args) };
            }
            else if self.prend("[") { let k = self.indice()?; self.exige("]")?; a = Ex { ligne, e: Expr::Indice(Box::new(a), Box::new(k)) }; }
            else { return Ok(a); }
        }
        Err(self.erreur("Cette suite d'appels est trop longue."))
    }
    fn indice(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        let e = self.tranche()?;
        if !self.est(",") { return Ok(e); }
        let mut l = vec![e];
        while self.prend(",") { if self.est("]") { break; } l.push(self.tranche()?); }
        Ok(Ex { e: Expr::Tuple(l), ligne })
    }
    fn tranche(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        let mut t = [None, None, None];
        let mut n = 0;
        if !self.est(":") { let e = self.terme()?; if !self.est(":") { return Ok(e); } t[0] = Some(Box::new(e)); }
        while self.prend(":") { n += 1; if n > 2 { return Err(self.erreur("Tranche illisible.")); } if !self.est(":") && !self.est("]") && !self.est(",") { t[n] = Some(Box::new(self.expr()?)); } }
        Ok(Ex { e: Expr::Tranche(t), ligne })
    }
    /// `(x for x in …)`, dont la première suite est lue tout de suite, comme en Python.
    fn generateur(&mut self, e: Ex) -> Res<Ex> {
        let ligne = e.ligne;
        let mut l = self.boucles()?;
        let source = std::mem::replace(&mut l[0].1, Ex { e: Expr::Nom(".0".into()), ligne });
        let mut corps = vec![Ins { ligne, i: Instr::Expr(Ex { ligne, e: Expr::Produit(Some(Box::new(e))) }) }];
        for (c, e, si) in l.into_iter().rev() {
            for s in si.into_iter().rev() { corps = vec![Ins { ligne, i: Instr::Si(vec![(s, corps)], Vec::new()) }]; }
            corps = vec![Ins { ligne, i: Instr::Pour(c, e, corps, Vec::new()) }];
        }
        Ok(Ex { e: Expr::Generateur(Rc::new(Fonction { nom: "générateur".into(), params: vec![(".0".into(), None)], places: 1, reste: None, cles: None, corps, ligne, produit: true, decorateurs: Vec::new() }), Box::new(source)), ligne })
    }
    fn boucles(&mut self) -> Res<Vec<Boucle>> {
        let mut l = Vec::new();
        while self.prend_mot("for") {
            let c = self.cibles()?;
            if !self.prend_mot("in") { return Err(self.erreur("« in » attendu.")); }
            let e = self.ou()?;
            let mut si = Vec::new();
            while self.prend_mot("if") { si.push(self.ou()?); }
            l.push((c, e, si));
        }
        Ok(l)
    }
    /// Chaque sorte d'atome a sa fonction : une expression très imbriquée use ainsi peu de pile.
    fn atome(&mut self) -> Res<Ex> {
        match self.voir() {
            Jeton::Texte(..) => self.textes(),
            Jeton::Signe("(") => self.parenthese(),
            Jeton::Signe("[") => self.crochets(),
            Jeton::Signe("{") => self.accolades(),
            _ => self.mot_ou_nombre(),
        }
    }
    fn mot_ou_nombre(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        let e = match self.voir().clone() {
            Jeton::Ent(n) => { self.avance(); Expr::Ent(n) }
            Jeton::Grand(n) => { self.avance(); Expr::Grand(n) }
            Jeton::Signe("...") => { self.avance(); Expr::Nom("Ellipsis".into()) }
            Jeton::Reel(x) => { self.avance(); Expr::Reel(x) }
            Jeton::Imaginaire(x) => { self.avance(); Expr::Imaginaire(x) }
            Jeton::Nom(n) => match &*n {
                "None" => { self.avance(); Expr::Rien }
                "True" => { self.avance(); Expr::Bool(true) }
                "False" => { self.avance(); Expr::Bool(false) }
                _ => Expr::Nom(self.nom()?),
            },
            _ => return Err(self.erreur(format!("Une valeur est attendue, {} trouvé.", self.montre()))),
        };
        Ok(Ex { e, ligne })
    }
    /// Un texte, simple ou composé.
    fn textes(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        // Deux textes voisins n'en font qu'un.
        let (mut simple, mut m, mut compose) = (String::new(), Vec::new(), false);
        while let Jeton::Texte(s, f) = self.voir().clone() {
            self.avance();
            if f { compose = true; if !simple.is_empty() { m.push(Morceau::Texte(std::mem::take(&mut simple).into())); } self.morceaux(&s, ligne, &mut m)?; } else { simple.push_str(&s); }
        }
        if !compose { return Ok(Ex { e: Expr::Texte(simple.into()), ligne }); }
        if !simple.is_empty() { m.push(Morceau::Texte(simple.into())); }
        Ok(Ex { e: Expr::Compose(m), ligne })
    }
    /// `(…)` : un tuple, un calcul ou un générateur.
    fn parenthese(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        self.avance();
        if self.prend(")") { return Ok(Ex { e: Expr::Tuple(Vec::new()), ligne }); }
        let e = self.liste()?;
        let e = if self.est_mot("for") { self.generateur(e)? } else { e };
        self.exige(")")?;
        Ok(e)
    }
    /// `[…]`
    fn crochets(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        self.avance();
        let mut l = Vec::new();
        while !self.est("]") {
            let e = self.terme()?;
            if self.est_mot("for") { let b = self.boucles()?; self.exige("]")?; return Ok(Ex { e: Expr::Pour(Box::new(e), b), ligne }); }
            l.push(e);
            if !self.prend(",") { break; }
        }
        self.exige("]")?;
        Ok(Ex { e: Expr::Liste(l), ligne })
    }
    /// `{…}` : un dictionnaire ou un ensemble.
    fn accolades(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        self.avance();
        let (mut d, mut l) = (Vec::new(), Vec::new());
        while !self.est("}") {
            if self.prend("**") { d.push((None, self.ou()?)); } else {
                let k = self.terme()?;
                if self.prend(":") {
                    let v = self.expr()?;
                    if self.est_mot("for") { let b = self.boucles()?; self.exige("}")?; return Ok(Ex { e: Expr::PourDict(Box::new(k), Box::new(v), b), ligne }); }
                    d.push((Some(k), v));
                } else {
                    if self.est_mot("for") { let b = self.boucles()?; self.exige("}")?; return Ok(Ex { e: Expr::PourEnsemble(Box::new(k), b), ligne }); }
                    l.push(k);
                }
                if !d.is_empty() && !l.is_empty() { return Err(self.erreur("« : » attendu : un dictionnaire associe une valeur à chaque clé.")); }
            }
            if !self.prend(",") { break; }
        }
        self.exige("}")?;
        Ok(Ex { e: if l.is_empty() { Expr::Dict(d) } else { Expr::Ensemble(l) }, ligne })
    }
    /// Découpe un `f"…"` ; chaque `{…}` est relu comme une expression.
    fn morceaux(&self, s: &str, ligne: usize, r: &mut Vec<Morceau>) -> Res<()> {
        let c: Vec<char> = s.chars().collect();
        let (mut t, mut i) = (String::new(), 0);
        while i < c.len() {
            if matches!(c[i], '{' | '}') && c.get(i + 1) == Some(&c[i]) { t.push(c[i]); i += 2; continue; }
            if c[i] == '}' { return Err(Erreur::new(ligne, "« } » de trop dans le texte composé ; doublez-la pour l'écrire.")); }
            if c[i] != '{' { t.push(c[i]); i += 1; continue; }
            // Fin de l'expression, puis « !r » et « :format ». Un signe entre guillemets ne compte pas.
            let (d, mut n, mut deux, mut guillemet) = (i + 1, 0, None, None);
            i += 1;
            while i < c.len() && !(n == 0 && guillemet.is_none() && c[i] == '}') {
                match (guillemet, c[i]) {
                    (Some(g), x) => if x == g { guillemet = None; },
                    (None, x @ ('"' | '\'')) if deux.is_none() => guillemet = Some(x),
                    (None, '(' | '[' | '{') => n += 1, (None, ')' | ']' | '}') => n -= 1,
                    (None, ':') if n == 0 && deux.is_none() => deux = Some(i), _ => {}
                }
                i += 1;
            }
            if i >= c.len() { return Err(Erreur::new(ligne, "« { » n'est pas refermée dans le texte composé.")); }
            let mut fin = deux.unwrap_or(i);
            let conversion = (fin >= d + 2 && c[fin - 2] == '!' && matches!(c[fin - 1], 'r' | 's' | 'a')).then(|| { fin -= 2; c[fin + 1] });
            let mut code: String = c[d..fin].iter().collect();
            // « {x=} » écrit aussi l'expression.
            let montre = code.trim_end().strip_suffix('=').filter(|s| !s.ends_with(['=', '!', '<', '>'])).map(str::to_string);
            if let Some(e) = montre { t.push_str(&code); code = e; }
            let mut l = Lecteur { j: jetons(&code).map_err(|e| Erreur::new(ligne, e.message))?, i: 0, niveau: self.niveau + 1, produit: Vec::new() };
            for x in &mut l.j { x.1 = ligne; }
            // Un blanc après « { » ne compte pas pour un retrait.
            l.j.retain(|x| !matches!(x.0, Jeton::Entre | Jeton::Sort));
            let e = l.liste()?;
            if l.voir() != &Jeton::Ligne { return Err(Erreur::new(ligne, "Expression illisible dans le texte composé.")); }
            let format = match deux { None => None, Some(k) => {
                let f: String = c[k + 1..i].iter().collect();
                if f.contains('{') { let mut m = Vec::new(); l.niveau += 1; if l.niveau > 90 { return Err(Erreur::new(ligne, "Texte composé trop imbriqué.")); } l.morceaux(&f, ligne, &mut m)?; Some(Ex { e: Expr::Compose(m), ligne }) } else { Some(Ex { e: Expr::Texte(f.into()), ligne }) }
            } };
            let conversion = conversion.or(if c[d..fin].iter().rev().find(|x| !x.is_whitespace()) == Some(&'=') && format.is_none() && !matches!(c.get(fin.wrapping_sub(2)), Some('=')) { Some('r') } else { None });
            if !t.is_empty() { r.push(Morceau::Texte(std::mem::take(&mut t).into())); }
            r.push(Morceau::Valeur { e, conversion, format });
            i += 1;
        }
        if !t.is_empty() { r.push(Morceau::Texte(t.into())); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_les_tournures_d_une_scene() {
        let s = "from manim import *\nclass A(Scene):\n    def construct(self):\n        # note\n        a, (b, c) = 1, (2, 3)\n        for i, x in enumerate([1, 2]):\n            if i % 2 == 0 and not x: continue\n            elif x is None: pass\n            else:\n                y = x**-2 if x else -x**2\n        f = lambda t, k=2: k*t\n        self.play(*[m.animate.shift(UP) for m in g if m], run_time=2,\n            rate_func=linear)\n        t = f\"{x:.2f} $\" r\"\\alpha\" '''b\nc'''\n        z[1:, ].x += 1; w = {'a': 1, **{}} if 0 else {}\n";
        assert!(lis(s).is_ok(), "{:?}", lis(s).err());
    }

    #[test]
    fn situe_les_fautes() {
        for (s, ligne, m) in [
            ("a = (1,\n2\nb = 3", 1, "Il manque « ) »"), ("a = 1\n  b = 2", 2, "Retrait"), ("if x\n  y", 1, "« : »"), ("x = 'abc", 1, "refermé"),
            ("try:\n  x", 1, "except"), ("x = 1\nelse:\n  y", 2, "else"), ("yield 1", 1, "yield"), ("a = 1 +", 1, "valeur"), ("f(x) = 2", 1, "affecter"), ("a = 1\nb = 3abc", 2, "3"), ("x = 1 ?", 1, "?"), ("a)", 1, "de trop"),
        ] {
            let e = lis(s).unwrap_err();
            assert_eq!(e.ligne, ligne, "{s} : {}", e.message);
            assert!(e.message.contains(m), "{s} : {}", e.message);
        }
        assert!(lis(&"(".repeat(300)).is_err());
        assert!(lis(&format!("x = {}1{}", "(".repeat(500), ")".repeat(500))).is_err());
        assert!(lis(&format!("x = {}1", "-".repeat(5000))).is_err());
        assert!(lis(&format!("x = 1{}", "**1".repeat(5000))).is_err());
    }
}
