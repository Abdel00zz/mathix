//! Juger ce que l'élève écrit : l'égalité avec la réponse attendue, sans arrondi, et la forme de l'écriture.
//! La forme se lit avant toute simplification : 2x + 3x et 5x sont égaux, un seul des deux est réduit.
use crate::expr::{E, fois, n, oppose, plus, puissance, racine, sur, v};
use crate::forme;
use crate::lecture::lit;
use crate::nombre::{Ent, Q};
use std::collections::BTreeMap;

/// Ce qui est écrit, signe par signe. `Nb` garde à part un nombre à virgule.
#[derive(Clone, Debug, PartialEq)]
enum T { Nb(Q, bool), Let(char), Som(Vec<T>), Pro(Vec<T>), Div(Box<T>, Box<T>), Pui(Box<T>, Box<T>), Neg(Box<T>), Par(Box<T>), Rac(Box<T>) }
use T::*;

struct Ecrit { c: Vec<char>, i: usize, prof: u32 }
impl Ecrit {
    fn prend(&mut self, l: &[char]) -> bool { let oui = self.c.get(self.i).is_some_and(|c| l.contains(c)); self.i += usize::from(oui); oui }
    fn somme(&mut self) -> Option<T> {
        self.prof += 1; if self.prof > 60 { return None; }
        let mut l = vec![]; let mut moins = self.prend(&['-']); if !moins { self.prend(&['+']); }
        loop { let t = self.produit()?; l.push(if moins { Neg(Box::new(t)) } else { t }); if self.prend(&['+']) { moins = false } else if self.prend(&['-']) { moins = true } else { break; } }
        self.prof -= 1; Some(if l.len() == 1 { l.remove(0) } else { Som(l) })
    }
    fn produit(&mut self) -> Option<T> {
        let mut r = self.signe()?;
        loop {
            if self.prend(&['*']) { r = joint(r, self.signe()?); } else if self.prend(&['/']) { r = Div(Box::new(r), Box::new(self.signe()?)); }
            else if self.c.get(self.i).is_some_and(|c| c.is_alphanumeric() || matches!(c, '(' | '√')) { r = joint(r, self.puiss()?); } else { return Some(r); }
        }
    }
    fn signe(&mut self) -> Option<T> { if self.prend(&['-']) { Some(Neg(Box::new(self.signe()?))) } else { self.puiss() } }
    fn puiss(&mut self) -> Option<T> { let b = self.atome()?; if self.prend(&['^']) { let k = self.signe()?; Some(Pui(Box::new(b), Box::new(k))) } else { Some(b) } }
    fn atome(&mut self) -> Option<T> {
        let c = *self.c.get(self.i)?; self.i += 1;
        if c == '(' { let t = self.somme()?; return self.prend(&[')']).then(|| Par(Box::new(t))); }
        if c == '√' { return Some(Rac(Box::new(self.atome()?))); }
        if c.is_ascii_digit() { let d = self.i - 1; while self.c.get(self.i).is_some_and(|c| c.is_ascii_digit() || *c == '.') { self.i += 1; } let s: String = self.c[d..self.i].iter().collect(); return Some(Nb(Q::lit(&s)?, s.contains('.'))); }
        c.is_ascii_alphabetic().then_some(Let(c))
    }
}
fn joint(a: T, b: T) -> T { if let Pro(mut l) = a { l.push(b); Pro(l) } else { Pro(vec![a, b]) } }
fn ecrit(s: &str) -> Option<T> {
    let mut c = vec![]; for x in s.replace("sqrt", "√").chars() { match x { ' ' | '\u{a0}' | '\u{202f}' => {} '−' | '–' => c.push('-'), '×' | '·' => c.push('*'), '÷' | ':' => c.push('/'), ',' => c.push('.'), '²' => c.extend(['^', '2']), '³' => c.extend(['^', '3']), x => c.push(x) } }
    if c.len() > 200 { return None; } let mut e = Ecrit { c, i: 0, prof: 0 }; let t = e.somme()?; (e.i == e.c.len()).then_some(t)
}
fn nu(t: &T) -> &T { if let Par(x) = t { nu(x) } else { t } }
fn sans_signe(t: &T) -> &T { match t { Neg(x) => nu(x), Par(x) => sans_signe(x), x => x } }
fn valeur(t: &T) -> E {
    match t { Nb(q, _) => E::N(q.clone()), Let(c) => v(&c.to_string()), Som(l) => l.iter().fold(n(0), |s, x| plus(&s, &valeur(x))), Pro(l) => l.iter().fold(n(1), |p, x| fois(&p, &valeur(x))),
        Div(a, b) => sur(&valeur(a), &valeur(b)), Pui(a, b) => puissance(&valeur(a), &valeur(b)), Neg(x) => oppose(&valeur(x)), Par(x) => valeur(x), Rac(x) => racine(&valeur(x)) }
}
fn entier(t: &T) -> Option<Ent> { match sans_signe(t) { Nb(q, false) => Some(q.n.clone()), _ => None } }
/// Un entier, ou une fraction d'entiers que rien ne simplifie.
fn irreductible(t: &T) -> bool { match sans_signe(t) { Nb(_, virgule) => !virgule, Div(a, b) => match (entier(a), &**b) { (Some(a), Nb(b, false)) => !b.est_un() && !b.est_zero() && a.pgcd(&b.n).est_un(), _ => false }, _ => false } }
/// a × 10ⁿ, avec un seul chiffre non nul devant la virgule.
fn scientifique(t: &T) -> bool {
    let bon = |q: &Q| *q >= Q::ent(1) && *q < Q::ent(10); let dix = |t: &T| matches!(t, Pui(b, k) if matches!(nu(b), Nb(q, false) if *q == Q::ent(10)) && entier(k).is_some());
    match sans_signe(t) { Pro(l) => matches!(&l[..], [a, p] if matches!(sans_signe(a), Nb(q, _) if bon(q)) && dix(p)), _ => false }
}
/// Les lettres d'un terme et leurs exposants ; rien si le terme peut encore se réduire.
fn monome(t: &T) -> Option<BTreeMap<String, i64>> {
    let mut l = BTreeMap::new(); let (mut nombres, mut pile) = (0, vec![sans_signe(t)]);
    while let Some(x) = pile.pop() {
        match x {
            Nb(..) => nombres += 1, Pro(f) => pile.extend(f.iter()), Let(c) => { if l.insert(c.to_string(), 1).is_some() { return None; } }
            Pui(b, k) => { let (Let(c), Nb(k, false)) = (nu(b), nu(k)) else { return None; }; let k = k.en_i64()?; if k < 2 || l.insert(c.to_string(), k).is_some() { return None; } }
            Div(a, b) => match (nu(a), nu(b)) { (_, Nb(..)) if irreductible(x) => nombres += 1, (a @ (Let(_) | Pui(..) | Pro(_)), Nb(q, false)) if nombres == 0 => {
                    // 2x/3 : un seul nombre, la fraction 2/3.
                    let c = if let Pro(f) = a { f.iter().find_map(entier) } else { None }; if q.est_un() || c.is_some_and(|c| !c.pgcd(&q.n).est_un()) { return None; } pile.push(a); }
                _ => return None },
            Rac(r) => { let Nb(q, false) = nu(r) else { return None; }; let e = racine(&E::N(q.clone())); if !matches!(e, E::Pui(_)) || l.insert(format!("√{}", q.n.en_i64()?), 1).is_some() { return None; } }
            _ => return None,
        }
    }
    (nombres < 2).then_some(l)
}
/// Développé et réduit : une somme de termes tous différents, chacun écrit au plus court.
fn reduit(t: &T) -> bool {
    let l: Vec<&T> = match nu(t) { Som(l) => l.iter().collect(), x => vec![x] }; let mut vus = vec![];
    if l.len() > 1 && l.iter().any(|x| valeur(x).est_zero()) { return false; }
    l.iter().all(|x| monome(x).is_some_and(|m| { let neuf = !vus.contains(&m); vus.push(m); neuf }))
}
/// Un produit dont aucun facteur ne se factorise encore.
fn factorise(t: &T) -> bool {
    let t = sans_signe(t); let l: Vec<&T> = match t { Pro(l) => l.iter().collect(), Pui(..) => vec![t], _ => return false };
    let base = |x: &T| -> T { let x = nu(x); if let Pui(b, _) = x { nu(b).clone() } else { x.clone() } };
    l.iter().any(|x| matches!(base(x), Som(_))) && l.iter().all(|x| match base(x) { Som(s) => reduit(&Som(s.clone())) && !matches!(forme::factorise(&valeur(&Som(s))), E::Pro(_) | E::Pui(_)), Nb(..) | Let(_) | Neg(_) | Div(..) => true, _ => false })
}
/// Égalité sans arrondi quand la différence se calcule ; sinon, comparaison en plusieurs points.
fn egal(a: &E, b: &E) -> bool { if let (Some(x), Some(y)) = (a.rationnel(), b.rationnel()) { return x == y; } forme::developpe(&plus(a, &oppose(b))).est_zero() || forme::pareil(a, b) }

/// « juge », la réponse, la réponse attendue puis les erreurs prévues, séparées par des tabulations. Sortie : un objet JSON.
pub fn programme(p: &str) -> String {
    let l: Vec<&str> = p.trim_end_matches('\n').split('\t').skip(1).collect(); crate::expr::ouvre(4_000_000);
    let faute = |s: &str| format!("{{\"lisible\":false,\"faute\":\"{}\"}}", s.replace('\\', "\\\\").replace('"', "\\\""));
    let Some((t, e)) = l.first().and_then(|s| Some((ecrit(s)?, lit(s, &vec![]).ok()?))) else { return faute("Écriture incomplète."); };
    if e.indefini() { return faute("Division par zéro."); }
    let comme = |s: &&str| if s.trim().is_empty() { Ok(false) } else { lit(s, &vec![]).map(|a| egal(&e, &a)) };
    let mut r = vec![]; for s in l.iter().skip(1) { match comme(s) { Ok(b) => r.push(b), Err(m) => return faute(&format!("Réponse attendue « {s} » : {m}")) } }
    let x = if e.constante() { e.valeur() } else { None }.map_or("null".into(), |x| format!("{x:?}"));
    format!("{{\"lisible\":true,\"valeur\":{x},\"juste\":{},\"vaut\":[{}],\"reduit\":{},\"factorise\":{},\"irreductible\":{},\"scientifique\":{}}}",
        r.first().copied().unwrap_or(false), r.iter().skip(1).map(bool::to_string).collect::<Vec<_>>().join(","), reduit(&t), factorise(&t), irreductible(&t), scientifique(&t))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn forme_de(s: &str) -> String { let t = ecrit(s).unwrap_or_else(|| panic!("{s}")); [(reduit(&t), 'r'), (factorise(&t), 'f'), (irreductible(&t), 'i'), (scientifique(&t), 's')].iter().filter(|x| x.0).map(|x| x.1).collect() }
    #[test]
    fn la_forme_se_lit_sur_l_ecriture() {
        for (s, f) in [("x^2+5x+6", "r"), ("6+x²+5x", "r"), ("x*x+5x+6", ""), ("x^2+3x+2x+6", ""), ("2x+3x", ""), ("5x", "r"), ("5x+0", ""), ("2*3x", ""), ("x^2/2+x", "r"), ("2x/4", ""), ("2x/3", "r"), ("1/2x+1", "r"),
            ("(x+2)(x+3)", "f"), ("(x+2)^2", "f"), ("3(x+2)", "f"), ("3x+6", "r"), ("3(2x+4)", ""), ("(x+2)(x^2-9)", ""), ("-2(x-1)", "f"), ("x(x-3)", "f"), ("(x+2)(x+3)+1", ""), ("3x", "r"),
            ("5/3", "ri"), ("-5/3", "ri"), ("(-5)/3", "ri"), ("10/6", ""), ("5/1", ""), ("7", "ri"), ("0,5", "r"), ("3+4", ""), ("3√2", "r"), ("√8", ""), ("√9", ""), ("sqrt(2)+1", "r"),
            ("4,2×10^-4", "s"), ("42*10^(-5)", ""), ("0,42*10^-3", ""), ("-7*10^3", "s")] { assert_eq!(forme_de(s), f, "{s}"); }
        for s in ["", "2x+", "(x", "3//4", "x$", "2,3,4"] { assert!(ecrit(s).is_none(), "{s}"); }
    }
    #[test]
    fn egalite_exacte_et_erreurs_prevues() {
        let j = |l: &[&str]| programme(&format!("juge\t{}", l.join("\t")));
        for (l, m) in [(&["(2x+3)^2", "4x^2+12x+9", "4x^2+9"][..], "\"juste\":true,\"vaut\":[false],\"reduit\":false"), (&["4x²+9", "4x^2+12x+9", "4x^2+9"], "\"juste\":false,\"vaut\":[true],\"reduit\":true"), (&["0,333333333333", "1/3"], "\"juste\":false"),
            (&["-10/6", "-5/3"], "\"juste\":true,\"vaut\":[],\"reduit\":false,\"factorise\":false,\"irreductible\":false"), (&["2√2", "√8"], "\"juste\":true"), (&["7"], "\"valeur\":7.0,\"juste\":false"), (&["2x", "x+x"], "\"valeur\":null,\"juste\":true"),
            (&["1/0", "1"], "\"lisible\":false"), (&["2x+", "x"], "\"lisible\":false"), (&["3", "x+"], "Réponse attendue")] { let r = j(l); assert!(r.contains(m), "{l:?} → {r}"); }
    }
}
