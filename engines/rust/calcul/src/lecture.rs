//! Lire une formule comme on l'écrit : 2x², sin 2x, \frac{1}{2}, 0{,}5, √(x+1), |x − 3|.
use crate::expr::*;
use crate::nombre::Q;
use E::*;

#[derive(Clone, PartialEq, Debug)]
enum Mot { Nb(Q), Nom(String), S(char), Fin }
/// Fonctions que l'auteur a déjà définies : nom, inconnues, expression.
pub type Defs = Vec<(String, Vec<String>, E)>;
const FONCTIONS: &[(&str, Nom)] = &[("sin", Nom::Sin), ("cos", Nom::Cos), ("tan", Nom::Tan), ("tg", Nom::Tan), ("arcsin", Nom::Asin), ("asin", Nom::Asin), ("arccos", Nom::Acos), ("acos", Nom::Acos), ("arctan", Nom::Atan), ("atan", Nom::Atan), ("sinh", Nom::Sinh), ("sh", Nom::Sinh), ("cosh", Nom::Cosh), ("ch", Nom::Cosh), ("tanh", Nom::Tanh), ("th", Nom::Tanh), ("ln", Nom::Ln), ("abs", Nom::Abs), ("signe", Nom::Signe), ("floor", Nom::Entiere), ("sinr", Nom::Sin), ("cosr", Nom::Cos), ("tanr", Nom::Tan)];
const AUTRES: &[&str] = &["exp", "sqrt", "racine", "cbrt", "log", "frac", "dfrac", "tfrac"];
const LETTRES: &[&str] = &["pi", "alpha", "beta", "gamma", "delta", "epsilon", "theta", "lambda", "mu", "nu", "rho", "sigma", "tau", "phi", "varphi", "psi", "omega", "inf", "infty", "infini", "oo", "droite", "gauche"];

fn mots(s: &str, defs: &Defs, virgule: bool) -> Result<Vec<Mot>, String> {
    let c: Vec<char> = s.chars().collect(); let (mut i, mut r) = (0, vec![]);
    // Entre parenthèses, une virgule sépare deux valeurs ; ailleurs elle peut être décimale.
    let mut prof = 0;
    let texte = |a: usize, b: usize| c[a..b].iter().collect::<String>();
    while i < c.len() {
        let x = c[i];
        if x.is_whitespace() || x == '~' { i += 1; continue; }
        if x.is_ascii_digit() || x == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit) {
            let mut t = String::new();
            loop {
                match c.get(i) { Some(d) if d.is_ascii_digit() => { t.push(*d); i += 1; } Some('.') if !t.contains('.') => { t.push('.'); i += 1; }
                    Some('{') if c.get(i + 1) == Some(&',') && c.get(i + 2) == Some(&'}') && !t.contains('.') => { t.push('.'); i += 3; }
                    Some(',') if virgule && prof == 0 && !t.contains('.') && c.get(i + 1).is_some_and(char::is_ascii_digit) => { t.push('.'); i += 1; }
                    _ => break }
            }
            r.push(Mot::Nb(Q::lit(&t).ok_or("nombre illisible")?)); continue;
        }
        if x == '\\' {
            let d = i + 1; i = d; while i < c.len() && c[i].is_ascii_alphabetic() { i += 1; }
            if i == d { i += 1; continue; } // \, \; \! : une espace
            let m = texte(d, i);
            match m.as_str() { "left" | "right" | "displaystyle" | "quad" | "big" | "Big" => {} "cdot" | "times" => r.push(Mot::S('*')), "div" => r.push(Mot::S('/')), "le" | "leq" | "ge" | "geq" => return Err("Une inégalité ne se résout pas ici.".into()), _ => r.push(Mot::Nom(m)) }
            continue;
        }
        if x.is_alphabetic() && !"πθαβλμω∞".contains(x) {
            let d = i; while i < c.len() && c[i].is_alphabetic() && !"π∞".contains(c[i]) { i += 1; }
            let m = texte(d, i); let connu = |m: &str| crate::commande::NOMS.contains(&m) || FONCTIONS.iter().any(|f| f.0 == m) || AUTRES.contains(&m) || LETTRES.contains(&m) || defs.iter().any(|f| f.0 == m);
            // Un nom inconnu se lit lettre à lettre : xy = x × y.
            let l: Vec<char> = m.chars().collect(); let mut a = 0;
            while a < l.len() {
                let b = (a + 1..=l.len()).rev().find(|b| connu(&l[a..*b].iter().collect::<String>())).unwrap_or(a + 1); let mut m: String = l[a..b].iter().collect(); a = b;
                if a == l.len() && !connu(&m) && m != "e" && m != "i" {
                    if c.get(i) == Some(&'_') { i += 1; if c.get(i) == Some(&'{') { i += 1; while i < c.len() && c[i] != '}' { m.push(c[i]); i += 1; } i += 1; } else if let Some(x) = c.get(i) { m.push(*x); i += 1; } }
                    else { while i < c.len() && c[i].is_ascii_digit() { m.push(c[i]); i += 1; } }
                }
                while a == l.len() && matches!(c.get(i), Some('\'' | '’' | '′')) { m.push('\''); i += 1; }
                r.push(Mot::Nom(m));
            }
            continue;
        }
        i += 1; prof += i32::from(x == '(') - i32::from(x == ')');
        let m = match x { 'π' => Mot::Nom("pi".into()), '∞' => Mot::Nom("inf".into()), 'θ' => Mot::Nom("theta".into()), 'α' => Mot::Nom("alpha".into()), 'β' => Mot::Nom("beta".into()), 'λ' => Mot::Nom("lambda".into()), 'μ' => Mot::Nom("mu".into()), 'ω' => Mot::Nom("omega".into()), '√' => Mot::Nom("sqrt".into()),
            '²' | '³' => { r.push(Mot::S('^')); Mot::Nb(Q::ent(if x == '²' { 2 } else { 3 })) } '−' | '–' => Mot::S('-'), '×' | '·' => Mot::S('*'), '÷' | ':' => Mot::S('/'), '[' => Mot::S('['), ';' => Mot::S(','),
            '*' if c.get(i) == Some(&'*') => { i += 1; Mot::S('^') } '=' if c.get(i) == Some(&'=') => { i += 1; Mot::S('=') } '+' | '-' | '*' | '/' | '^' | '(' | ')' | '{' | '}' | ']' | '|' | ',' | '=' | '!' => Mot::S(x), _ => return Err(format!("« {x} » n'est pas compris.")) };
        r.push(m);
    }
    r.push(Mot::Fin); Ok(r)
}
struct Lecteur<'a> { m: Vec<Mot>, i: usize, defs: &'a Defs, barre: u32, prof: u32, rep: Option<(usize, usize, crate::commande::Reponse)> }
type R<T> = Result<T, String>;
impl Lecteur<'_> {
    fn vu(&self) -> &Mot { &self.m[self.i] }
    fn est(&self, c: char) -> bool { *self.vu() == Mot::S(c) }
    fn prend(&mut self, c: char) -> bool { let v = self.est(c); if v { self.i += 1; } v }
    fn exige(&mut self, c: char) -> R<()> { if self.prend(c) { Ok(()) } else { Err(format!("Il manque « {c} ».")) } }
    fn somme(&mut self) -> R<E> {
        self.prof += 1; if self.prof > 120 { return Err("Trop de parenthèses.".into()); }
        let mut l = vec![]; let mut s = if self.prend('-') { -1 } else { self.prend('+'); 1 };
        loop { let t = self.produit()?; l.push(if s < 0 { oppose(&t) } else { t }); if self.prend('+') { s = 1 } else if self.prend('-') { s = -1 } else { break; } }
        self.prof -= 1; Ok(somme(l))
    }
    fn debut(&self) -> bool { match self.vu() { Mot::Nb(_) | Mot::Nom(_) => true, Mot::S(c) => matches!(c, '(' | '{' | '[') || *c == '|' && self.barre == 0, Mot::Fin => false } }
    fn produit(&mut self) -> R<E> {
        let mut r = self.signe()?;
        loop { if self.prend('*') { let b = self.signe()?; r = fois(&r, &b); } else if self.prend('/') { let b = self.signe()?; if b.est_zero() { return Err("Division par zéro.".into()); } r = sur(&r, &b); } else if self.debut() { let b = self.puiss()?; r = fois(&r, &b); } else { return Ok(r); } }
    }
    fn signe(&mut self) -> R<E> { if self.prend('-') { return Ok(oppose(&self.signe()?)); } if self.prend('+') { return self.signe(); } self.puiss() }
    fn exposant(&mut self) -> R<E> { if self.prend('{') { let e = self.somme()?; self.exige('}')?; Ok(e) } else if self.prend('-') { Ok(oppose(&self.exposant()?)) } else { let a = self.atome()?; if self.prend('^') { let k = self.exposant()?; return Ok(puissance(&a, &k)); } Ok(a) } }
    fn puiss(&mut self) -> R<E> {
        let mut b = self.atome()?;
        loop { if self.prend('!') { let k = b.entier().filter(|k| (0..=300).contains(k)).ok_or("La factorielle porte sur un entier.")?; b = produit((1..=k).map(n).collect()); } else if self.prend('^') { let k = self.exposant()?; let r = puissance(&b, &k); if r.indefini() { return Err("Cette puissance n'existe pas.".into()); } b = r; } else { return Ok(b); } }
    }
    fn groupe(&mut self) -> R<E> { for (o, f) in [('(', ')'), ('{', '}'), ('[', ']')] { if self.prend(o) { let b = std::mem::take(&mut self.barre); let e = self.somme()?; self.barre = b; self.exige(f)?; return Ok(e); } } self.atome() }
    /// Argument sans parenthèses : sin 2x, mais sin x cos x s'arrête avant cos.
    fn argument(&mut self) -> R<E> {
        if self.est('(') || self.est('{') || self.est('[') { return self.groupe(); }
        let mut r = self.signe()?;
        while self.debut() && !self.est('(') && !matches!(self.vu(), Mot::Nom(m) if FONCTIONS.iter().any(|f| f.0 == m) || AUTRES.contains(&m.as_str())) { let b = self.puiss()?; r = fois(&r, &b); }
        Ok(r)
    }
    fn atome(&mut self) -> R<E> {
        let m = self.vu().clone(); self.i += usize::from(m != Mot::Fin);
        match m {
            Mot::Nb(q) => Ok(N(q)),
            Mot::S('(' | '{' | '[') => { self.i -= 1; self.groupe() }
            Mot::S('|') => { self.barre += 1; let e = self.somme()?; self.barre -= 1; self.exige('|')?; Ok(fonction(Nom::Abs, &e)) }
            Mot::Nom(m) => self.nom(&m),
            Mot::S(c) => Err(format!("« {c} » est mal placé.")),
            Mot::Fin => Err("La formule s'arrête trop tôt.".into()),
        }
    }
    fn nom(&mut self, m: &str) -> R<E> {
        if let Some(d) = self.defs.iter().find(|d| d.0 == m).cloned() {
            // Le nom seul d'une fonction désigne son expression : derive(f).
            if d.1.is_empty() || !self.est('(') { return Ok(d.2); }
            self.exige('(')?; let mut a = vec![]; loop { a.push(self.somme()?); if !self.prend(',') { break; } } self.exige(')')?;
            if a.len() != d.1.len() { return Err(format!("{m} attend {} valeur(s).", d.1.len())); }
            // Deux temps : f(y, x) n'échange pas ses inconnues en chemin.
            let mut e = d.2.clone(); for (i, x) in d.1.iter().enumerate() { e = e.remplace(x, &v(&format!("§{i}"))); } for (i, x) in a.iter().enumerate() { e = e.remplace(&format!("§{i}"), x); } return Ok(e);
        }
        if crate::commande::NOMS.contains(&m) {
            let debut = self.i - 1; self.exige('(')?; let mut a = vec![]; loop { let x = self.somme()?; let y = if self.prend('=') { Some(self.somme()?) } else { None }; a.push((x, y)); if !self.prend(',') { break; } } self.exige(')')?;
            let r = crate::commande::execute(m, a)?; let e = r.expr.clone(); self.rep = Some((debut, self.i, r)); return e.ok_or_else(|| format!("{m} rend plusieurs valeurs : on l'écrit seul sur sa ligne."));
        }
        if let Some((_, f)) = FONCTIONS.iter().find(|f| f.0 == m) {
            let k = if self.prend('^') { Some(self.exposant()?) } else { None };
            // « sin » tout seul vaut sin x.
            if matches!(self.vu(), Mot::Fin | Mot::S(')' | ',')) { return Ok(fonction(*f, &v("x"))); }
            let u = self.argument()?; let f = if k == Some(n(-1)) { match f { Nom::Sin => Nom::Asin, Nom::Cos => Nom::Acos, Nom::Tan => Nom::Atan, f => *f } } else { *f };
            let r = fonction(f, &u); if r.indefini() { return Err(format!("{m} n'est pas défini ici.")); }
            return Ok(match k { Some(k) if k != n(-1) => puissance(&r, &k), _ => r });
        }
        Ok(match m {
            "exp" => { let u = self.argument()?; exp(&u) }
            "sqrt" | "racine" => { let k = if m == "sqrt" && self.prend('[') { let k = self.somme()?; self.exige(']')?; k } else { n(2) }; let u = self.groupe()?; puissance(&u, &inverse(&k)) }
            "cbrt" => { let u = self.argument()?; puissance(&u, &q(1, 3)) }
            "log" => { let u = self.argument()?; sur(&fonction(Nom::Ln, &u), &fonction(Nom::Ln, &n(10))) }
            "frac" | "dfrac" | "tfrac" => { let (a, b) = (self.groupe()?, self.groupe()?); if b.est_zero() { return Err("Division par zéro.".into()); } sur(&a, &b) }
            "pi" => Pi, "e" => Exp, "i" => I, "inf" | "infty" | "infini" | "oo" => Inf(true),
            "varphi" => v("phi"), m => v(m),
        })
    }
}
/// Une formule seule, où la virgule peut être décimale.
pub fn lit(s: &str, defs: &Defs) -> R<E> { let l = lit_liste(s, defs, true)?; match &l[..] { [(e, None)] => Ok(e.clone()), [(_, Some(_))] => Err("Une seule expression est attendue, sans signe égal.".into()), _ => Err("Une seule expression est attendue.".into()) } }
/// Une suite de formules séparées par des virgules ; chacune peut être une équation.
pub fn lit_liste(s: &str, defs: &Defs, virgule: bool) -> R<Vec<(E, Option<E>)>> {
    if s.len() > 4000 { return Err("La formule est trop longue.".into()); }
    let mut l = Lecteur { m: mots(s, defs, virgule)?, i: 0, defs, barre: 0, prof: 0, rep: None }; let mut r = vec![];
    loop { let a = l.somme()?; let b = if l.prend('=') { Some(l.somme()?) } else { None }; r.push((a, b)); if !l.prend(',') { break; } }
    if *l.vu() != Mot::Fin { return Err(match l.vu() { Mot::S(c) => format!("« {c} » est de trop."), _ => "La formule est mal formée.".into() }); }
    Ok(r)
}
/// Une ligne de calcul : la réponse détaillée si c'est une commande, sinon l'expression réduite.
pub fn ligne(s: &str, defs: &Defs) -> R<crate::commande::Reponse> {
    if s.len() > 4000 { return Err("La formule est trop longue.".into()); }
    let mut l = Lecteur { m: mots(s, defs, true)?, i: 0, defs, barre: 0, prof: 0, rep: None };
    let e = l.somme(); let fin = l.m.len() - 1;
    if let Some((0, f, r)) = l.rep.take() && f == fin { return Ok(r); }
    let e = e?; if l.i != fin { return Err(match l.vu() { Mot::S('=') => "Une équation se résout avec resous(…, x).".into(), Mot::S(c) => format!("« {c} » est de trop."), _ => "La formule est mal formée.".into() }); }
    Ok(crate::commande::Reponse::simple("expression", crate::forme::simplifie(&e)))
}
