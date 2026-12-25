//! Du texte aux jetons, ligne par ligne. Le retrait d'une ligne dit à quel bloc elle appartient.

use crate::avis::{Avis, ECRITURE, Lieu, cle};

#[derive(Debug, Clone, PartialEq)]
pub enum J {
    Mot(String),
    Nb(f64),
    Txt(String),
    Op(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct Jeton {
    pub j: J,
    pub lieu: Lieu,
}

/// Une ligne utile. `brut` : une ligne de TikZ, gardée telle quelle.
#[derive(Debug, Clone)]
pub struct Ligne {
    pub no: u32,
    pub retrait: usize,
    pub jetons: Vec<Jeton>,
    pub brut: Option<String>,
}

const OPS: [&str; 32] = [
    "...", "->", "<=", ">=", "==", "!=", "..", "+", "-", "*", "/", "^", "(", ")", "[", "]", "{", "}", ",", ";", ":", "=", "<", ">", "°", "|", ".", "×", "÷", "≤", "≥", "→",
];

fn lis_ligne(s: &str, no: u32, dans: &mut Vec<Jeton>, avis: &mut Vec<Avis>) {
    let c: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < c.len() {
        let d = i;
        let ici = |fin: usize| Lieu { ligne: no, col: d as u32 + 1, fin: fin as u32 + 1 };
        if c[i].is_whitespace() {
            i += 1;
            continue;
        }
        if c[i] == '#' {
            break;
        }
        if c[i] == '"' || c[i] == '«' || c[i] == '“' {
            let fin = match c[i] {
                '"' => '"',
                '«' => '»',
                _ => '”',
            };
            i += 1;
            let t = i;
            while i < c.len() && c[i] != fin {
                i += 1;
            }
            let texte: String = c[t..i].iter().collect();
            if i == c.len() {
                avis.push(Avis { code: ECRITURE, grave: true, ligne: no, col: d as u32 + 1, fin: i as u32 + 1, texte: "Ce texte n’est pas fermé.".into(), aide: format!("Ajoutez {fin} à la fin du texte.") });
                return;
            }
            i += 1;
            dans.push(Jeton { j: J::Txt(texte.trim().to_string()), lieu: ici(i) });
            continue;
        }
        if c[i].is_ascii_digit() || (c[i] == '.' && c.get(i + 1).is_some_and(char::is_ascii_digit) && (i == 0 || c[i - 1] != '.')) {
            while i < c.len() && (c[i].is_ascii_digit() || (c[i] == '.' && c.get(i + 1) != Some(&'.') && !c[d..i].contains(&'.'))) {
                i += 1;
            }
            let t: String = c[d..i].iter().collect();
            dans.push(Jeton { j: J::Nb(t.parse().unwrap_or(0.0)), lieu: ici(i) });
            continue;
        }
        if c[i].is_alphabetic() || c[i] == '_' {
            while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_' || c[i] == '\'' || c[i] == '’') {
                i += 1;
            }
            let t: String = c[d..i].iter().map(|x| if *x == '’' { '\'' } else { *x }).collect();
            dans.push(Jeton { j: J::Mot(t), lieu: ici(i) });
            continue;
        }
        let reste: String = c[i..(i + 3).min(c.len())].iter().collect();
        if let Some(o) = OPS.iter().find(|o| reste.starts_with(**o)) {
            i += o.chars().count();
            let o = match *o {
                "×" => "*",
                "÷" => "/",
                "≤" => "<=",
                "≥" => ">=",
                "→" => "->",
                "..." => "..",
                o => o,
            };
            dans.push(Jeton { j: J::Op(o), lieu: ici(i) });
            continue;
        }
        avis.push(Avis { code: ECRITURE, grave: true, ligne: no, col: d as u32 + 1, fin: d as u32 + 2, texte: format!("Le signe « {} » n’a pas de sens ici.", c[i]), aide: if c[i] == '\\' { "Les commandes LaTeX s’écrivent entre guillemets, dans un texte.".into() } else { String::new() } });
        i += 1;
    }
}

/// Le programme en lignes. Une ligne qui finit par une virgule ou une parenthèse ouverte continue sur la suivante.
pub fn lignes(source: &str, avis: &mut Vec<Avis>) -> Vec<Ligne> {
    let mut r: Vec<Ligne> = Vec::new();
    let (mut brut, mut suite): (Option<usize>, bool) = (None, false);
    for (k, l) in source.lines().enumerate() {
        let no = k as u32 + 1;
        let retrait = l.chars().take_while(|c| c.is_whitespace()).map(|c| if c == '\t' { 4 } else { 1 }).sum();
        if l.trim().is_empty() {
            continue;
        }
        if let Some(n) = brut {
            if retrait > n {
                r.push(Ligne { no, retrait, jetons: Vec::new(), brut: Some(l.trim().to_string()) });
                continue;
            }
            brut = None;
        }
        let mut jetons = Vec::new();
        lis_ligne(l, no, &mut jetons, avis);
        if jetons.is_empty() {
            continue;
        }
        if suite {
            if let Some(p) = r.last_mut() {
                p.jetons.append(&mut jetons);
            }
        } else {
            r.push(Ligne { no, retrait, jetons, brut: None });
        }
        let Some(p) = r.last() else { continue };
        let ouvertes = p.jetons.iter().fold(0i32, |n, j| match j.j {
            J::Op("(" | "[") => n + 1,
            J::Op(")" | "]") => n - 1,
            _ => n,
        });
        /* [0 ; 1[ ouvre deux crochets : seules les parenthèses et la virgule prolongent une ligne */
        suite = matches!(p.jetons.last().map(|j| &j.j), Some(J::Op(","))) || (ouvertes > 0 && matches!(p.jetons.last().map(|j| &j.j), Some(J::Op("(" | "["))));
        if p.jetons.len() == 2 && p.jetons[1].j == J::Op(":") && matches!(&p.jetons[0].j, J::Mot(m) if cle(m) == "tikz") {
            brut = Some(p.retrait);
        }
    }
    r
}
