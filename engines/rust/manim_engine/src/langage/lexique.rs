//! Découpe une scène en jetons. Comme en Python, le retrait des lignes ouvre et ferme les blocs,
//! et un retour à la ligne ne compte pas entre parenthèses.
use crate::Erreur;
use std::rc::Rc;

#[derive(Clone, Debug, PartialEq)]
pub enum Jeton {
    Nom(Rc<str>),
    Ent(i64),
    /// Entier trop long pour 64 bits, en chiffres décimaux.
    Grand(Rc<str>),
    Reel(f64), Imaginaire(f64),
    /// Texte, et s'il est composé (`f"…"`).
    Texte(Rc<str>, bool),
    Signe(&'static str),
    Ligne,
    Entre,
    Sort,
    Fin,
}

const SIGNES: &[&str] = &["**=", "//=", "<<=", ">>=", "...", "->", "**", "//", "<<", ">>", "==", "!=", "<=", ">=", "+=", "-=", "*=", "/=", "%=", "@=", "&=", "|=", "^=", ":=", "+", "-", "*", "/", "%", "@", "&", "|", "^", "~", "(", ")", "[", "]", "{", "}", ",", ":", ".", ";", "=", "<", ">"];

pub fn jetons(source: &str) -> Result<Vec<(Jeton, usize)>, Erreur> {
    if source.len() > 256 * 1024 { return Err(Erreur::new(1, "Scène au-delà de 256 Kio.")); }
    let c: Vec<char> = source.replace("\r\n", "\n").chars().collect();
    let (mut r, mut i, mut ligne, mut fermer) = (Vec::new(), 0, 1, Vec::<(char, usize)>::new());
    let mut retraits = vec![0usize];
    let mut debut = true;
    while i < c.len() {
        if debut && fermer.is_empty() {
            let mut n = 0;
            while i < c.len() && matches!(c[i], ' ' | '\t') { n += if c[i] == '\t' { 8 - n % 8 } else { 1 }; i += 1; }
            if i >= c.len() { break; }
            if c[i] == '#' { while i < c.len() && c[i] != '\n' { i += 1; } }
            if i < c.len() && c[i] == '\n' { i += 1; ligne += 1; continue; }
            if i >= c.len() { break; }
            debut = false;
            if n > *retraits.last().unwrap() { retraits.push(n); r.push((Jeton::Entre, ligne)); }
            while n < *retraits.last().unwrap() {
                retraits.pop();
                if n > *retraits.last().unwrap() { return Err(Erreur::new(ligne, "Le retrait de cette ligne ne correspond à aucun bloc.")); }
                r.push((Jeton::Sort, ligne));
            }
            continue;
        }
        let x = c[i];
        match x {
            '\n' => { i += 1; if fermer.is_empty() { r.push((Jeton::Ligne, ligne)); debut = true; } ligne += 1; }
            ' ' | '\t' | '\r' | '\u{a0}' => i += 1,
            '#' => while i < c.len() && c[i] != '\n' { i += 1; },
            '\\' if c.get(i + 1) == Some(&'\n') => { i += 2; ligne += 1; }
            '0' if c.get(i + 1).is_some_and(|y| matches!(y, 'x' | 'X' | 'b' | 'B' | 'o' | 'O')) => {
                let base = match c[i + 1] { 'x' | 'X' => 16, 'b' | 'B' => 2, _ => 8 };
                let d = i + 2;
                i = d;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1; }
                let t: String = c[d..i].iter().filter(|x| **x != '_').collect();
                r.push((Jeton::Ent(i64::from_str_radix(&t, base).map_err(|_| Erreur::new(ligne, format!("Nombre « {t} » illisible.")))?), ligne));
            }
            '0'..='9' => nombre(&c, &mut i, ligne, &mut r)?,
            '.' if c.get(i + 1).is_some_and(char::is_ascii_digit) => nombre(&c, &mut i, ligne, &mut r)?,
            '"' | '\'' => texte(&c, &mut i, &mut ligne, false, false, &mut r)?,
            _ if x.is_alphabetic() || x == '_' => {
                let d = i;
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1; }
                let nom: String = c[d..i].iter().collect();
                if i < c.len() && matches!(c[i], '"' | '\'') && nom.len() <= 2 && nom.chars().all(|x| "rRfFbBuU".contains(x)) {
                    let bas = nom.to_lowercase();
                    texte(&c, &mut i, &mut ligne, bas.contains('r'), bas.contains('f'), &mut r)?;
                } else { r.push((Jeton::Nom(nom.into()), ligne)); }
            }
            _ => {
                let s = SIGNES.iter().find(|s| s.chars().enumerate().all(|(k, y)| c.get(i + k) == Some(&y)))
                    .ok_or_else(|| Erreur::new(ligne, format!("Signe « {x} » inattendu.")))?;
                match *s {
                    "(" | "[" | "{" => fermer.push((match x { '(' => ')', '[' => ']', _ => '}' }, ligne)),
                    ")" | "]" | "}" => match fermer.pop() {
                        Some((f, _)) if f == x => {}
                        Some((f, l)) => return Err(Erreur::new(ligne, format!("« {x} » ferme ce qui a été ouvert à la ligne {l} ; « {f} » est attendu."))),
                        None => return Err(Erreur::new(ligne, format!("« {x} » de trop."))),
                    },
                    _ => {}
                }
                r.push((Jeton::Signe(s), ligne));
                i += s.len();
            }
        }
        if r.len() > 120_000 { return Err(Erreur::new(ligne, "Scène trop longue.")); }
    }
    if let Some((f, l)) = fermer.pop() { return Err(Erreur::new(l, format!("Il manque « {f} » pour fermer ce qui commence ici."))); }
    r.push((Jeton::Ligne, ligne));
    for _ in 1..retraits.len() { r.push((Jeton::Sort, ligne)); }
    r.push((Jeton::Fin, ligne));
    Ok(r)
}

fn nombre(c: &[char], i: &mut usize, ligne: usize, r: &mut Vec<(Jeton, usize)>) -> Result<(), Erreur> {
    let d = *i;
    let mut reel = false;
    while *i < c.len() {
        match c[*i] {
            '0'..='9' | '_' => {}
            '.' if !reel => reel = true,
            'e' | 'E' if c.get(*i + 1).is_some_and(|x| x.is_ascii_digit() || matches!(x, '+' | '-')) => { reel = true; *i += 1; }
            _ => break,
        }
        *i += 1;
    }
    let s: String = c[d..*i].iter().filter(|x| **x != '_').collect();
    let faux = || Erreur::new(ligne, format!("Nombre « {s} » illisible."));
    let imaginaire = c.get(*i) == Some(&'j') && !c.get(*i + 1).is_some_and(|x| x.is_alphanumeric());
    if !imaginaire && c.get(*i).is_some_and(|x| x.is_alphabetic()) { return Err(faux()); }
    let v: f64 = s.parse().map_err(|_| faux())?;
    if !v.is_finite() { return Err(faux()); }
    if imaginaire { *i += 1; r.push((Jeton::Imaginaire(v), ligne)); return Ok(()); }
    r.push((if reel { Jeton::Reel(v) } else { s.parse().map_or_else(|_| Jeton::Grand(s.as_str().into()), Jeton::Ent) }, ligne));
    Ok(())
}

fn texte(c: &[char], i: &mut usize, ligne: &mut usize, brut: bool, compose: bool, r: &mut Vec<(Jeton, usize)>) -> Result<(), Erreur> {
    let (g, debut) = (c[*i], *ligne);
    let triple = c.get(*i + 1) == Some(&g) && c.get(*i + 2) == Some(&g);
    *i += if triple { 3 } else { 1 };
    let mut s = String::new();
    loop {
        let Some(&x) = c.get(*i) else { return Err(Erreur::new(debut, "Ce texte n'est pas refermé.")) };
        if x == g && (!triple || (c.get(*i + 1) == Some(&g) && c.get(*i + 2) == Some(&g))) { *i += if triple { 3 } else { 1 }; break; }
        if x == '\n' { if !triple { return Err(Erreur::new(debut, "Ce texte n'est pas refermé sur sa ligne.")); } *ligne += 1; }
        if x == '\\' {
            let y = c.get(*i + 1).copied().unwrap_or(' ');
            *i += 2;
            if brut { s.push('\\'); s.push(y); if y == '\n' { *ligne += 1; } continue; }
            match y {
                'n' => s.push('\n'), 't' => s.push('\t'), 'r' if !c.get(*i).is_some_and(|z| z.is_alphabetic()) => s.push('\r'), '\\' | '"' | '\'' => s.push(y), '\n' => *ligne += 1,
                // « \u00e9 » et « \x41 » : un caractère donné par son numéro.
                'x' | 'u' | 'U' => {
                    let n = match y { 'x' => 2, 'u' => 4, _ => 8 };
                    let t: String = c.iter().skip(*i).take(n).collect();
                    match u32::from_str_radix(&t, 16).ok().filter(|_| t.chars().count() == n).and_then(char::from_u32) { Some(x) => { s.push(x); *i += n; } None => { s.push('\\'); s.push(y); } }
                }
                _ => { s.push('\\'); s.push(y); }
            }
            continue;
        }
        s.push(x);
        *i += 1;
    }
    r.push((Jeton::Texte(s.into(), compose), debut));
    Ok(())
}
