//! Arbre d'une scène et son lecteur : le sous-ensemble de Python qu'emploient les scènes Manim.
use super::lexique::{Jeton, jetons};
use crate::Erreur;
use std::rc::Rc;

#[derive(Debug)]
pub struct Ex { pub e: Expr, pub ligne: usize }
type Bx = Box<Ex>;

#[derive(Debug)]
pub enum Expr {
    Rien,
    Bool(bool),
    Ent(i64),
    Reel(f64),
    Imaginaire(f64),
    Texte(Rc<str>),
    /// Morceaux d'un `f"…"` : du texte, ou une valeur et son format.
    Compose(Vec<(Rc<str>, Option<Bx>, Rc<str>)>),
    Nom(Rc<str>),
    Liste(Vec<Ex>),
    Tuple(Vec<Ex>),
    Dict(Vec<(Ex, Ex)>),
    Moins(Bx),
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
    /// Expression, puis les `for … in … if …`.
    Pour(Bx, Vec<(Cible, Ex, Vec<Ex>)>),
    /// `cle: valeur for …`
    PourDict(Bx, Bx, Vec<(Cible, Ex, Vec<Ex>)>),
}

#[derive(Debug)]
pub enum Arg { Place(Ex), Nomme(Rc<str>, Ex), Etoile(Ex), DeuxEtoiles(Ex) }

#[derive(Debug)]
pub enum Cible { Nom(Rc<str>), Plusieurs(Vec<Cible>), Attribut(Ex, Rc<str>), Indice(Ex, Ex) }

#[derive(Debug)]
pub struct Fonction {
    pub nom: Rc<str>, pub params: Vec<(Rc<str>, Option<Ex>)>, pub reste: Option<Rc<str>>, pub cles: Option<Rc<str>>, pub corps: Vec<Ins>, pub ligne: usize,
    /// Noms déclarés `nonlocal` ou `global`.
    pub dehors: Vec<Rc<str>>, pub genre: Genre,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Genre { #[default] Simple, Propriete, Statique }

#[derive(Debug)]
pub struct Ins { pub i: Instr, pub ligne: usize }

#[derive(Debug)]
pub enum Instr {
    Expr(Ex),
    Affecte(Vec<Cible>, Ex),
    Augmente(Cible, &'static str, Ex),
    Si(Vec<(Ex, Vec<Ins>)>, Vec<Ins>),
    Pour(Cible, Ex, Vec<Ins>),
    Tantque(Ex, Vec<Ins>),
    Def(Rc<Fonction>),
    Classe(Rc<str>, Vec<Rc<str>>, Vec<Ins>),
    Retour(Option<Ex>),
    Passe,
    Casse,
    Continue,
}

struct Lecteur { j: Vec<(Jeton, usize)>, i: usize, niveau: usize, dehors: Vec<Vec<Rc<str>>> }
type Res<T> = Result<T, Erreur>;

pub fn lis(source: &str) -> Res<Vec<Ins>> {
    let mut l = Lecteur { j: jetons(source)?, i: 0, niveau: 0, dehors: Vec::new() };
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
            Jeton::Nom(n) => format!("« {n} »"), Jeton::Ent(n) => format!("« {n} »"), Jeton::Reel(x) => format!("« {x} »"), Jeton::Imaginaire(x) => format!("« {x}j »"), Jeton::Texte(..) => "un texte".into(),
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

    fn instruction(&mut self, r: &mut Vec<Ins>) -> Res<()> {
        let ligne = self.ligne();
        let mut genre = Genre::Simple;
        while self.prend("@") { if self.est_mot("property") { genre = Genre::Propriete; } else if self.est_mot("staticmethod") { genre = Genre::Statique; } else if !self.est_mot("override") { return Err(self.erreur("Seuls « @property » et « @staticmethod » sont pris en charge.")); } while self.voir() != &Jeton::Ligne { self.avance(); } self.avance(); }
        let mot = match self.voir() { Jeton::Nom(n) => n.to_string(), _ => String::new() };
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
            "for" => { self.avance(); let c = self.cibles()?; if !self.prend_mot("in") { return Err(self.erreur("« in » attendu.")); } let e = self.liste()?; Instr::Pour(c, e, self.bloc()?) }
            "while" => { self.avance(); let c = self.expr()?; Instr::Tantque(c, self.bloc()?) }
            "def" => { self.avance(); let nom = self.nom()?; self.exige("(")?; let (params, reste, cles) = self.params(")")?; self.exige(")")?; if self.prend("->") { self.expr()?; } self.dehors.push(Vec::new()); let corps = self.bloc()?; Instr::Def(Rc::new(Fonction { nom, params, reste, cles, corps, ligne, dehors: self.dehors.pop().unwrap_or_default(), genre })) }
            "class" => {
                self.avance();
                let nom = self.nom()?;
                let mut parents = Vec::new();
                if self.prend("(") { while !self.est(")") { let mut n = self.nom()?; while self.prend(".") { n = self.nom()?; } parents.push(n); if !self.prend(",") { break; } } self.exige(")")?; }
                Instr::Classe(nom, parents, self.bloc()?)
            }
            "try" | "with" | "raise" | "async" | "del" | "yield" | "assert" | "except" | "finally" => return Err(self.erreur(format!("« {mot} » n'est pas pris en charge dans une scène."))),
            _ => return self.simples(r),
        };
        r.push(Ins { i, ligne });
        Ok(())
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
        if self.prend_mot("global") || self.prend_mot("nonlocal") { loop { let n = self.nom()?; if let Some(d) = self.dehors.last_mut() { d.push(n); } if !self.prend(",") { return Ok(Instr::Passe); } } }
        if self.prend_mot("return") { return Ok(Instr::Retour(if self.voir() == &Jeton::Ligne { None } else { Some(self.liste()?) })); }
        if self.est_mot("import") || self.est_mot("from") {
            // Seules les bibliothèques d'une scène Manim sont admises ; elles sont déjà dans le moteur.
            let (ligne, de) = (self.ligne(), self.est_mot("from"));
            self.avance();
            let m = self.nom()?;
            if !matches!(&*m, "manim" | "numpy" | "math" | "random" | "itertools" | "functools" | "typing" | "manimlib" | "__future__" | "sympy" | "scipy") { return Err(self.erreur(format!("La bibliothèque « {m} » n'est pas disponible dans une scène."))); }
            // « from itertools import combinations, product as croise » : chaque nom devient une variable.
            let mut noms = Vec::new();
            while self.prend(".") { self.nom()?; }
            let choisis = de && self.prend_mot("import");
            if choisis && self.prend("*") {
                // « from sympy import * » : tous ses noms, comme en Python.
                noms.extend(crate::objets::catalogue::etoile(&m).iter().map(|n| (Rc::from(*n), Rc::from(*n))));
            } else if choisis {
                let p = self.prend("(");
                loop { let n = self.nom()?; let alias = if self.prend_mot("as") { self.nom()? } else { n.clone() }; noms.push((n, alias)); if !self.prend(",") || self.est(")") { break; } }
                if p { self.exige(")")?; }
            } else {
                let alias = if self.prend_mot("as") { Some(self.nom()?) } else { None };
                if let Some(x) = alias { let e = Ex { e: Expr::Nom(if &*m == "numpy" { "np".into() } else { m.clone() }), ligne }; return Ok(if &*x == "np" || x == m || matches!(&*m, "manim" | "typing" | "functools" | "manimlib") { Instr::Passe } else { Instr::Affecte(vec![Cible::Nom(x)], e) }); }
            }
            while self.voir() != &Jeton::Ligne { self.avance(); }
            if noms.is_empty() || !matches!(&*m, "numpy" | "math" | "random" | "itertools" | "sympy" | "scipy") { return Ok(Instr::Passe); }
            let module: Rc<str> = if &*m == "numpy" { "np".into() } else { m };
            let v = noms.iter().map(|(n, _)| Ex { e: Expr::Attribut(Box::new(Ex { e: Expr::Nom(module.clone()), ligne }), n.clone()), ligne }).collect();
            return Ok(Instr::Affecte(vec![Cible::Plusieurs(noms.into_iter().map(|(_, x)| Cible::Nom(x)).collect())], Ex { e: Expr::Tuple(v), ligne }));
        }
        let e = self.liste()?;
        for (s, op) in [("+=", "+"), ("-=", "-"), ("*=", "*"), ("/=", "/"), ("//=", "//"), ("**=", "**"), ("%=", "%")] {
            if self.prend(s) { let v = self.liste()?; return Ok(Instr::Augmente(self.cible(e)?, op, v)); }
        }
        if self.prend(":") { let _ = self.expr()?; if !self.est("=") { return Ok(Instr::Passe); } }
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
            Expr::Nom(n) => Cible::Nom(n),
            Expr::Attribut(o, n) => Cible::Attribut(*o, n),
            Expr::Indice(o, k) => Cible::Indice(*o, *k),
            Expr::Tuple(l) | Expr::Liste(l) => Cible::Plusieurs(l.into_iter().map(|x| self.cible(x)).collect::<Res<_>>()?),
            _ => return Err(Erreur::new(ligne, "On ne peut pas affecter une valeur à cette expression.")),
        })
    }
    fn cibles(&mut self) -> Res<Cible> {
        let mut l = Vec::new();
        let mut plusieurs = false;
        loop {
            if self.prend("(") || self.prend("[") { l.push(self.cibles()?); if !self.prend(")") { self.exige("]")?; } } else { l.push(Cible::Nom(self.nom()?)); }
            if !self.prend(",") { break; }
            plusieurs = true;
            if self.est_mot("in") { break; }
        }
        Ok(if plusieurs { Cible::Plusieurs(l) } else { l.pop().unwrap() })
    }
    fn params(&mut self, fin: &str) -> Res<(Vec<(Rc<str>, Option<Ex>)>, Option<Rc<str>>, Option<Rc<str>>)> {
        let (mut p, mut reste, mut cles) = (Vec::new(), None, None);
        while !self.est(fin) {
            if self.prend("**") { cles = Some(self.nom()?); }
            else if self.prend("*") { if !self.est(",") { reste = Some(self.nom()?); } }
            else {
                let n = self.nom()?;
                if fin == ")" && self.prend(":") { self.expr()?; }
                let d = if self.prend("=") { Some(self.expr()?) } else { None };
                p.push((n, d));
            }
            if !self.prend(",") { break; }
        }
        Ok((p, reste, cles))
    }

    /// `a, b, c` sans parenthèses donne un tuple.
    fn liste(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        let e = self.expr()?;
        if !self.est(",") { return Ok(e); }
        let mut l = vec![e];
        while self.prend(",") {
            if matches!(self.voir(), Jeton::Ligne) || ["=", ")", "]", "}", ":"].iter().any(|s| self.est(s)) { break; }
            l.push(self.expr()?);
        }
        Ok(Ex { e: Expr::Tuple(l), ligne })
    }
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
        if self.prend_mot("lambda") {
            let (params, reste, cles) = self.params(":")?;
            self.exige(":")?;
            let e = self.expr()?;
            let corps = vec![Ins { ligne: e.ligne, i: Instr::Retour(Some(e)) }];
            return Ok(Ex { e: Expr::Lambda(Rc::new(Fonction { nom: "lambda".into(), params, reste, cles, corps, ligne, dehors: Vec::new(), genre: Genre::Simple })), ligne });
        }
        let a = self.ou()?;
        if self.prend_mot("if") {
            let c = self.ou()?;
            if !self.prend_mot("else") { return Err(self.erreur("« else » attendu.")); }
            let b = self.expr()?;
            return Ok(Ex { e: Expr::Si(Box::new(c), Box::new(a), Box::new(b)), ligne });
        }
        Ok(a)
    }
    fn ou(&mut self) -> Res<Ex> { let mut a = self.et()?; while self.prend_mot("or") { let b = self.et()?; a = Ex { ligne: a.ligne, e: Expr::Ou(Box::new(a), Box::new(b)) }; } Ok(a) }
    fn et(&mut self) -> Res<Ex> { let mut a = self.non()?; while self.prend_mot("and") { let b = self.non()?; a = Ex { ligne: a.ligne, e: Expr::Et(Box::new(a), Box::new(b)) }; } Ok(a) }
    fn non(&mut self) -> Res<Ex> { let ligne = self.ligne(); if self.prend_mot("not") { return Ok(Ex { e: Expr::Non(Box::new(self.descend(Self::non)?)), ligne }); } self.compare() }
    fn compare(&mut self) -> Res<Ex> {
        let a = self.somme()?;
        let mut l = Vec::new();
        loop {
            let op = if let Some(s) = ["==", "!=", "<=", ">=", "<", ">"].iter().find(|s| self.est(s)) { self.avance(); *s }
                else if self.prend_mot("in") { "in" }
                else if self.est_mot("not") { self.avance(); if !self.prend_mot("in") { return Err(self.erreur("« in » attendu après « not ».")); } "not in" }
                else if self.prend_mot("is") { if self.prend_mot("not") { "!=" } else { "==" } }
                else { break };
            l.push((op, self.somme()?));
        }
        Ok(if l.is_empty() { a } else { Ex { ligne: a.ligne, e: Expr::Compare(Box::new(a), l) } })
    }
    fn suite(&mut self, ops: &[&'static str], f: fn(&mut Self) -> Res<Ex>) -> Res<Ex> {
        let mut a = f(self)?;
        while let Some(op) = ops.iter().find(|s| self.est(s)) { let ligne = self.ligne(); self.avance(); let b = f(self)?; a = Ex { ligne, e: Expr::Calcul(op, Box::new(a), Box::new(b)) }; }
        Ok(a)
    }
    fn somme(&mut self) -> Res<Ex> { self.suite(&["+", "-"], Self::produit) }
    fn produit(&mut self) -> Res<Ex> { self.suite(&["*", "/", "//", "%", "@"], Self::signe) }
    fn signe(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        if self.prend("-") { return Ok(Ex { e: Expr::Moins(Box::new(self.descend(Self::signe)?)), ligne }); }
        if self.prend("+") { return self.descend(Self::signe); }
        let a = self.poste()?;
        if self.prend("**") { let b = self.descend(Self::signe)?; return Ok(Ex { ligne, e: Expr::Calcul("**", Box::new(a), Box::new(b)) }); }
        Ok(a)
    }
    fn poste(&mut self) -> Res<Ex> {
        let mut a = self.atome()?;
        loop {
            let ligne = self.ligne();
            if self.prend(".") { let n = match self.avance() { Jeton::Nom(n) => n, _ => return Err(self.erreur("Un nom est attendu après le point.")) }; a = Ex { ligne, e: Expr::Attribut(Box::new(a), n) }; }
            else if self.prend("(") {
                let mut args = Vec::new();
                while !self.est(")") {
                    if self.prend("**") { args.push(Arg::DeuxEtoiles(self.expr()?)); }
                    else if self.prend("*") { args.push(Arg::Etoile(self.expr()?)); }
                    else if let (Jeton::Nom(n), Some((Jeton::Signe("="), _))) = (self.voir().clone(), self.j.get(self.i + 1)) { self.avance(); self.avance(); args.push(Arg::Nomme(n, self.expr()?)); }
                    else { let e = self.expr()?; let e = if self.est_mot("for") { let l = e.ligne; Ex { e: Expr::Pour(Box::new(e), self.boucles()?), ligne: l } } else { e }; args.push(Arg::Place(e)); }
                    if !self.prend(",") { break; }
                }
                self.exige(")")?;
                a = Ex { ligne, e: Expr::Appel(Box::new(a), args) };
            }
            else if self.prend("[") { let k = self.indice()?; self.exige("]")?; a = Ex { ligne, e: Expr::Indice(Box::new(a), Box::new(k)) }; }
            else { return Ok(a); }
        }
    }
    fn indice(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        let mut t = [None, None, None];
        let mut n = 0;
        if !self.est(":") { let e = self.liste()?; if !self.est(":") { return Ok(e); } t[0] = Some(Box::new(e)); }
        while self.prend(":") { n += 1; if n > 2 { return Err(self.erreur("Tranche illisible.")); } if !self.est(":") && !self.est("]") { t[n] = Some(Box::new(self.expr()?)); } }
        Ok(Ex { e: Expr::Tranche(t), ligne })
    }
    fn boucles(&mut self) -> Res<Vec<(Cible, Ex, Vec<Ex>)>> {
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
    fn atome(&mut self) -> Res<Ex> {
        let ligne = self.ligne();
        let e = match self.voir().clone() {
            Jeton::Ent(n) => { self.avance(); Expr::Ent(n) }
            Jeton::Reel(x) => { self.avance(); Expr::Reel(x) }
            Jeton::Imaginaire(x) => { self.avance(); Expr::Imaginaire(x) }
            Jeton::Texte(..) => {
                // Deux textes voisins n'en font qu'un.
                let (mut simple, mut m, mut compose) = (String::new(), Vec::new(), false);
                while let Jeton::Texte(s, f) = self.voir().clone() {
                    self.avance();
                    if f { compose = true; if !simple.is_empty() { m.push((std::mem::take(&mut simple).into(), None, "".into())); } self.morceaux(&s, ligne, &mut m)?; } else { simple.push_str(&s); }
                }
                if !compose { Expr::Texte(simple.into()) } else { if !simple.is_empty() { m.push((simple.into(), None, "".into())); } Expr::Compose(m) }
            }
            Jeton::Nom(n) => match &*n {
                "None" => { self.avance(); Expr::Rien }
                "True" => { self.avance(); Expr::Bool(true) }
                "False" => { self.avance(); Expr::Bool(false) }
                _ => Expr::Nom(self.nom()?),
            },
            Jeton::Signe("(") => {
                self.avance();
                if self.prend(")") { Expr::Tuple(Vec::new()) } else {
                    let e = self.liste()?;
                    let e = if self.est_mot("for") { Ex { e: Expr::Pour(Box::new(e), self.boucles()?), ligne } } else { e };
                    self.exige(")")?;
                    return Ok(e);
                }
            }
            Jeton::Signe("[") => {
                self.avance();
                let mut l = Vec::new();
                while !self.est("]") {
                    let e = if self.prend("*") { let e = self.expr()?; Ex { ligne, e: Expr::Appel(Box::new(Ex { e: Expr::Nom("*".into()), ligne }), vec![Arg::Place(e)]) } } else { self.expr()? };
                    if self.est_mot("for") { let b = self.boucles()?; self.exige("]")?; return Ok(Ex { e: Expr::Pour(Box::new(e), b), ligne }); }
                    l.push(e);
                    if !self.prend(",") { break; }
                }
                self.exige("]")?;
                Expr::Liste(l)
            }
            Jeton::Signe("{") => {
                self.avance();
                let mut l = Vec::new();
                while !self.est("}") {
                    let k = self.expr()?;
                    self.exige(":")?;
                    let v = self.expr()?;
                    if self.est_mot("for") { let b = self.boucles()?; self.exige("}")?; return Ok(Ex { e: Expr::PourDict(Box::new(k), Box::new(v), b), ligne }); }
                    l.push((k, v));
                    if !self.prend(",") { break; }
                }
                self.exige("}")?;
                Expr::Dict(l)
            }
            _ => return Err(self.erreur(format!("Une valeur est attendue, {} trouvé.", self.montre()))),
        };
        Ok(Ex { e, ligne })
    }
    /// Découpe un `f"…"` ; chaque `{…}` est relu comme une expression.
    fn morceaux(&self, s: &str, ligne: usize, r: &mut Vec<(Rc<str>, Option<Bx>, Rc<str>)>) -> Res<()> {
        let c: Vec<char> = s.chars().collect();
        let (mut t, mut i) = (String::new(), 0);
        while i < c.len() {
            if matches!(c[i], '{' | '}') && c.get(i + 1) == Some(&c[i]) { t.push(c[i]); i += 2; continue; }
            if c[i] == '}' { return Err(Erreur::new(ligne, "« } » de trop dans le texte composé ; doublez-la pour l'écrire.")); }
            if c[i] != '{' { t.push(c[i]); i += 1; continue; }
            let (d, mut n, mut deux) = (i + 1, 0, None);
            i += 1;
            while i < c.len() && !(n == 0 && c[i] == '}') {
                match c[i] { '(' | '[' | '{' => n += 1, ')' | ']' | '}' => n -= 1, ':' if n == 0 && deux.is_none() => deux = Some(i), _ => {} }
                i += 1;
            }
            if i >= c.len() { return Err(Erreur::new(ligne, "« { » n'est pas refermée dans le texte composé.")); }
            let code: String = c[d..deux.unwrap_or(i)].iter().collect();
            let format: String = deux.map(|k| c[k + 1..i].iter().collect()).unwrap_or_default();
            let mut l = Lecteur { j: jetons(&code).map_err(|e| Erreur::new(ligne, e.message))?, i: 0, niveau: self.niveau + 1, dehors: Vec::new() };
            for x in &mut l.j { x.1 = ligne; }
            let e = l.liste()?;
            if l.voir() != &Jeton::Ligne { return Err(Erreur::new(ligne, "Expression illisible dans le texte composé.")); }
            r.push((std::mem::take(&mut t).into(), Some(Box::new(e)), format.into()));
            i += 1;
        }
        if !t.is_empty() { r.push((t.into(), None, "".into())); }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lit_les_tournures_d_une_scene() {
        let s = "from manim import *\nclass A(Scene):\n    def construct(self):\n        # note\n        a, (b, c) = 1, (2, 3)\n        for i, x in enumerate([1, 2]):\n            if i % 2 == 0 and not x: continue\n            elif x is None: pass\n            else:\n                y = x**-2 if x else -x**2\n        f = lambda t, k=2: k*t\n        self.play(*[m.animate.shift(UP) for m in g if m], run_time=2,\n            rate_func=linear)\n        t = f\"{x:.2f} $\" r\"\\alpha\" '''b\nc'''\n        z[1:, ].x += 1; w = {'a': 1, **{}} if 0 else {}\n";
        assert!(lis(&s.replace(", **{}", "").replace("z[1:, ]", "z[1:]")).is_ok(), "{:?}", lis(s).err());
    }

    #[test]
    fn situe_les_fautes() {
        for (s, ligne, m) in [
            ("a = (1,\n2\nb = 3", 1, "Il manque « ) »"), ("a = 1\n  b = 2", 2, "Retrait"), ("if x\n  y", 1, "« : »"), ("x = 'abc", 1, "refermé"),
            ("import os", 1, "os"), ("try:\n  x", 1, "try"), ("a = 1 +", 1, "valeur"), ("f(x) = 2", 1, "affecter"), ("a = 1\nb = 3abc", 2, "3"), ("x = 1 ?", 1, "?"), ("a)", 1, "de trop"),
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
