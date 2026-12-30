//! Le langage du calcul : une ligne, une question. `derive(x^2 sin(x), x)`, `integre(f(x), x, 0, 1)`, `resous(x^2=2, x)`…
use crate::ecriture::{figure, latex, texte};
use crate::equadiff;
use crate::expr::*;
use crate::forme;
use crate::integre;
use crate::lecture::{Defs, ligne};
use crate::limite;
use E::*;

pub const NOMS: &[&str] = &["derive", "primitive", "integre", "limite", "resous", "developpe", "factorise", "simplifie", "valeur", "taylor", "equadiff"];
#[derive(Clone, Debug)]
pub struct Reponse {
    pub genre: &'static str,
    /// Le résultat, quand il y en a un seul.
    pub expr: Option<E>,
    /// Les solutions, et leur période s'il y en a une.
    pub liste: Vec<(E, Option<E>)>,
    pub exact: bool, pub valeur: Option<f64>, pub erreur: f64, pub note: String,
}
impl Reponse {
    pub fn simple(genre: &'static str, e: E) -> Reponse { Reponse { genre, exact: !e.approche(), valeur: if e.constante() { e.valeur() } else { None }, expr: Some(e), liste: vec![], erreur: 0.0, note: String::new() } }
    fn avec(mut self, n: impl Into<String>) -> Reponse { self.note = n.into(); self }
}
type A = Vec<(E, Option<E>)>;
fn lettre(a: &A, i: usize) -> Result<String, String> { match a.get(i) { Some((V(s), None)) => Ok(s.to_string()), Some(_) => Err("Le nom de l'inconnue est attendu.".into()), None => { let v: Vec<_> = a[0].0.variables().into_iter().chain(a[0].1.iter().flat_map(E::variables)).collect(); Ok(if v.is_empty() || v.iter().any(|s| &**s == "x") { "x".into() } else { v[0].to_string() }) } } }
/// Exécute une commande. Le message d'erreur s'adresse à l'auteur de la figure.
pub fn execute(m: &str, a: A) -> Result<Reponse, String> {
    if a.is_empty() { return Err(format!("{m} attend une expression.")); }
    if !matches!(m, "resous" | "equadiff") && a.iter().any(|x| x.1.is_some()) { return Err(format!("{m} attend une expression, sans signe égal.")); }
    let e = a[0].0.clone(); let s = Reponse::simple;
    let r = match m {
        "derive" => { let x = lettre(&a, 1)?; let k = a.get(2).map_or(Some(1), |k| k.0.entier()).filter(|k| (1..=20).contains(k)).ok_or("L'ordre d'une dérivée est un entier de 1 à 20.")?; let mut d = e.clone(); for _ in 0..k { d = forme::simplifie(&derive(&d, &x)); } s("dérivée", d) }
        "primitive" | "integre" if a.len() < 3 => { let x = lettre(&a, 1)?; let f = integre::primitive(&e, &x).ok_or("Cette fonction n'a pas de primitive simple. Entre deux bornes, integre donne sa valeur.")?; s("primitive", f).avec("vérifiée par dérivation") }
        "integre" => {
            if a.len() != 4 { return Err("integre attend l'expression, l'inconnue et deux bornes.".into()); }
            let i = integre::integrale(&e, &lettre(&a, 1)?, &a[2].0, &a[3].0).ok_or("Cette intégrale ne converge pas, ou n'a pas pu être calculée.")?;
            if i.exact.as_ref().is_some_and(E::infini) { return Err("Cette intégrale ne converge pas : l'aire est infinie.".into()); }
            let note = match &i.primitive { Some(f) if i.exact.is_some() => format!("primitive : {}", texte(f)), _ => String::new() };
            match i.exact { Some(v) => { let mut r = s("intégrale", v).avec(note); if r.valeur.is_none() && i.valeur.is_finite() { r.valeur = Some(i.valeur); } r } None => Reponse { erreur: i.erreur, ..s("intégrale", R(i.valeur)) }.avec("aucune formule simple : valeur approchée, erreur estimée") }
        }
        "limite" => {
            if a.len() < 3 { return Err("limite attend l'expression, l'inconnue et le point.".into()); } let x = lettre(&a, 1)?;
            let c = match a.get(3).map(|c| texte(&c.0)).as_deref() { Some("droite") => Some(true), Some("gauche") => Some(false), _ => None };
            let l = limite::limite(&e, &x, &a[2].0, c); let (g, d) = limite::cotes(&e, &x, &a[2].0); let manque = c.is_none() && (g && l.gauche.is_none() || d && l.droite.is_none());
            match l.valeur() { Some(v) if !manque => s("limite", v), _ => match (&l.gauche, &l.droite) { (Some(g), Some(d)) if !manque => return Err(format!("Deux limites différentes : {} à gauche, {} à droite.", texte(g), texte(d))), _ => return Err("Cette limite n'existe pas, ou n'a pas été trouvée.".into()) } }
        }
        "resous" => {
            let x = lettre(&a, 1)?; let r = crate::resous::resous(&e, a[0].1.as_ref().unwrap_or(&n(0)), &x); if r.toutes { return Ok(Reponse { genre: "équation", expr: None, liste: vec![], exact: true, valeur: None, erreur: 0.0, note: "toutes les valeurs conviennent".into() }); }
            if r.solutions.is_empty() && !r.exact { return Err("Aucune solution trouvée entre −1000 et 1000, sans preuve qu'il n'y en a pas.".into()); }
            let note = if r.solutions.is_empty() { "aucune solution réelle" } else if r.exact { "solutions exactes, reportées dans l'équation" } else { "valeurs approchées entre −1000 et 1000" }; let l: Vec<_> = r.solutions.into_iter().zip(r.periodes).collect();
            Reponse { genre: "équation", expr: if let [(e, None)] = &l[..] { Some(e.clone()) } else { None }, valeur: l.first().and_then(|e| e.0.valeur()), liste: l, exact: r.exact, erreur: if r.exact { 0.0 } else { 1e-12 }, note: note.into() }
        }
        "developpe" => s("expression", forme::developpe(&e)), "factorise" => s("expression", forme::factorise(&e)), "simplifie" => s("expression", forme::simplifie(&e)),
        "valeur" => { let v = e.valeur().ok_or("Cette expression n'a pas de valeur numérique.")?; Reponse { exact: false, erreur: v.abs() * 1e-15, ..s("valeur", R(v)) } }
        "taylor" => { let x = lettre(&a, 1)?; let c = a.get(2).map_or(n(0), |c| c.0.clone()); let k = a.get(3).map_or(Some(5), |k| k.0.entier()).filter(|k| (0..=20).contains(k)).ok_or("L'ordre est un entier de 0 à 20.")?; let t = limite::taylor(&e, &x, &c, k as usize).ok_or("Pas de développement limité en ce point.")?; let u = moins(&v(&x), &c); s("développement", somme(t.into_iter().map(|(k, c)| fois(&c, &puissance(&u, &N(k)))).collect())) }
        "equadiff" => {
            let (g, d) = (&a[0].0, a[0].1.clone().ok_or("Une équation est attendue, par exemple y' = 2y + 1.")?); let q = equadiff::lit(g, &d).ok_or("L'inconnue doit porter un accent : y' ou y''.")?;
            // y(0) = 1 se lit « y × 0 = 1 » : les conditions passent donc par `ligne_equadiff`.
            let y = equadiff::generale(&q).ok_or("Pas de solution exacte simple pour cette équation.")?; s("solution générale", y)
        }
        _ => return Err(format!("« {m} » n'est pas une commande.")),
    };
    if r.expr.as_ref().is_some_and(E::indefini) { return Err("Ce résultat n'existe pas.".into()); }
    Ok(r)
}
/// `equadiff(y' = 2y + 1, y(0) = 1)` : les conditions s'écrivent comme des valeurs de la fonction.
fn ligne_equadiff(t: &str, defs: &Defs) -> Option<Result<Reponse, String>> {
    let c = t.trim().strip_prefix("equadiff(")?.strip_suffix(')')?; let (mut p, mut m, mut d) = (vec![], 0, 0);
    for (i, x) in c.char_indices() { match x { '(' | '{' => d += 1, ')' | '}' => d -= 1, ',' | ';' if d == 0 => { p.push(&c[m..i]); m = i + 1; } _ => {} } } p.push(&c[m..]);
    Some((|| {
        let expr = |s: &str| ligne(s, defs).and_then(|r| r.expr.ok_or_else(|| "Une seule valeur est attendue.".to_string()));
        let (g, r) = p[0].split_once('=').ok_or("Une équation est attendue, par exemple y' = 2y + 1.")?; let q = equadiff::lit(&expr(g)?, &expr(r)?).ok_or("L'inconnue doit porter un accent : y' ou y''.")?;
        let mut k = vec![]; for s in &p[1..] { let (g, r) = s.split_once('=').ok_or("Une condition s'écrit y(0) = 1.")?; let g = g.trim(); let i = g.find('(').ok_or("Une condition s'écrit y(0) = 1.")?; let nom = g[..i].trim(); if nom.trim_end_matches('\'') != q.y { return Err(format!("La condition porte sur {}.", q.y)); } k.push((nom.len() - q.y.len(), expr(g[i + 1..].trim_end_matches(')'))?, expr(r)?)); }
        let y = equadiff::generale(&q).ok_or("Pas de solution exacte simple pour cette équation.")?; if k.is_empty() { return Ok(Reponse::simple("solution générale", y)); } if k.len() != q.ordre { return Err(format!("Il faut {} condition(s).", q.ordre)); }
        let e = equadiff::particuliere(&q, &y, &k).ok_or("Ces conditions ne donnent pas de solution exacte.")?; Ok(Reponse::simple("solution", e).avec("vérifiée dans l'équation"))
    })())
}
/// « f(x) = … » ou « A = … » : le nom, les inconnues et ce qui suit.
fn definition(s: &str) -> Option<(String, Vec<String>, &str)> {
    let i = s.find('=')?; let (g, d) = (s[..i].trim(), &s[i + 1..]); let (nom, args) = match g.find('(') { None => (g, vec![]), Some(j) => (g[..j].trim(), g[j + 1..].strip_suffix(')')?.split(',').map(|x| x.trim().to_string()).collect()) };
    let bon = |s: &str| s.starts_with(|c: char| c.is_alphabetic()) && s.chars().all(|c| c.is_alphanumeric() || c == '\'' || c == '_'); (bon(nom) && !NOMS.contains(&nom) && args.iter().all(|a| bon(a))).then(|| (nom.to_string(), args, d))
}
/// Exécute un programme ligne à ligne ; une définition sert aux lignes suivantes.
pub fn lignes(p: &str) -> Vec<(Option<String>, Vec<String>, Result<Reponse, String>)> {
    let mut defs: Defs = vec![]; let mut r = vec![];
    for l in p.lines() {
        let l = l.trim(); if l.is_empty() { continue; } ouvre(20_000_000); let (nom, args, d) = definition(l).map_or((None, vec![], l), |(n, a, d)| (Some(n), a, d));
        // Les inconnues de la fonction priment sur les noms déjà définis.
        let locaux: Defs = defs.iter().filter(|x| !args.contains(&x.0)).cloned().collect();
        let v = ligne_equadiff(d, &locaux).unwrap_or_else(|| ligne(d, &locaux)); let v = if epuise() { Err("Ce calcul est trop long.".into()) } else { v };
        if let (Some(n), Ok(Reponse { expr: Some(e), .. })) = (&nom, &v) { defs.retain(|x| x.0 != *n || x.1.len() != args.len()); defs.insert(0, (n.clone(), args.clone(), e.clone())); }
        r.push((nom, args, v));
    }
    r
}
fn chaine(s: &str, r: &mut String) { r.push('"'); for c in s.chars() { match c { '"' => r.push_str("\\\""), '\\' => r.push_str("\\\\"), c if (c as u32) < 32 => r.push_str(&format!("\\u{:04x}", c as u32)), c => r.push(c) } } r.push('"'); }
fn nombre(x: Option<f64>) -> String { match x { Some(x) if x.is_finite() => format!("{x:?}"), _ => "null".into() } }
/// Le programme et ses réponses, en JSON.
pub fn programme(p: &str) -> String {
    if p.starts_with("juge\t") { return crate::reponse::programme(p); } // la réponse d'un élève
    let mut r = String::from("[");
    for (i, (nom, args, v)) in lignes(p).into_iter().enumerate() {
        if i > 0 { r.push(','); } r.push('{'); if let Some(n) = &nom { r.push_str("\"nom\":"); chaine(n, &mut r); r.push_str(",\"args\":["); for (i, a) in args.iter().enumerate() { if i > 0 { r.push(','); } chaine(a, &mut r); } r.push_str("],"); }
        match v {
            Err(e) => { r.push_str("\"faute\":"); chaine(&e, &mut r); }
            Ok(v) => {
                r.push_str("\"genre\":"); chaine(v.genre, &mut r); r.push_str(&format!(",\"exact\":{},\"valeur\":{},\"erreur\":{:?},\"note\":", v.exact, nombre(v.valeur), v.erreur)); chaine(&v.note, &mut r);
                let trois = |e: &E, r: &mut String| { r.push_str("\"latex\":"); chaine(&latex(e), r); r.push_str(",\"texte\":"); chaine(&texte(e), r); r.push_str(",\"figure\":"); chaine(&figure(e), r); };
                if let Some(e) = &v.expr { r.push(','); trois(e, &mut r); }
                if v.genre == "équation" { r.push_str(",\"liste\":["); for (i, (e, p)) in v.liste.iter().enumerate() { if i > 0 { r.push(','); } r.push('{'); trois(e, &mut r); r.push_str(&format!(",\"valeur\":{}", nombre(e.valeur()))); if let Some(p) = p { r.push_str(",\"periode\":"); chaine(&latex(p), &mut r); r.push_str(&format!(",\"pas\":{}", nombre(p.valeur()))); } r.push('}'); } r.push(']'); }
            }
        }
        r.push('}');
    }
    r.push(']'); r
}
