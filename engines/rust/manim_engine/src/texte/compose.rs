//! Compose une formule TeX en glyphes placés, sans navigateur. Les règles et les constantes sont celles
//! de KaTeX (annexe G du TeXbook) ; tests/manim_engine.test.mjs compare les boîtes obtenues aux siennes.
use super::glyphes::{self, AMS, GOTHIQUE, GRANDE, GRASSE, ITALIQUE, MACHINE, MAIN, PENCHEE, RONDE, SANS, SANS_GRASSE, SANS_PENCHEE};
use super::symboles::SYMBOLES;
use crate::scene::geometrie::P3;
use std::cell::Cell;
use std::rc::Rc;

mod plus;
pub use plus::{Habit, ligne};

/// Séparateur de morceaux de `MathTex("a", "+", "b")` : il compte, sans rien dessiner ni espacer.
pub const COUPE: char = '\u{E000}';

#[derive(Clone, Debug)]
pub enum Forme {
    /// Police, signe, étirement vertical.
    Signe(u8, u32, f64),
    /// Trait plein : largeur, hauteur.
    Regle(f64, f64),
    /// Flèche posée sur un vecteur : longueur, sens (−1, 1 ou 0 pour les deux).
    Fleche(f64, i8),
    /// Accolade couchée : largeur, vers le bas ou non.
    Accolade(f64, bool),
    /// Contour fermé, plein : arc, crochet, trait de biffure.
    Trace(Rc<Vec<P3>>),
}
#[derive(Clone, Debug)]
pub struct Piece { pub forme: Forme, pub x: f64, pub y: f64, pub k: f64, pub partie: usize, pub couleur: Option<Rc<str>> }

/// Boîte composée, en cadratins, origine sur la ligne de base.
#[derive(Clone, Debug, Default)]
pub struct Boite { pub w: f64, pub h: f64, pub d: f64, pub pieces: Vec<Piece>, italique: f64, biais: f64, seul: bool }

impl Boite {
    fn pose(&mut self, b: Boite, x: f64, y: f64) {
        self.h = self.h.max(b.h + y);
        self.d = self.d.max(b.d - y);
        self.pieces.extend(b.pieces.into_iter().map(|p| Piece { x: p.x + x, y: p.y + y, ..p }));
    }
    fn suit(&mut self, b: Boite) {
        let w = b.w;
        self.pose(b, self.w, 0.0);
        self.w += w;
    }
    fn haut(&self) -> f64 { self.h + self.d }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Classe { Ord, Op, Bin, Rel, Ouvre, Ferme, Ponct, Interne }
use Classe::{Bin, Ferme, Interne, Op, Ord, Ouvre, Ponct, Rel};
const CLASSES: [Classe; 8] = [Ord, Op, Bin, Rel, Ouvre, Ferme, Ponct, Interne];

/// Style TeX, 0 à 7 : D, D', T, T', S, S', SS, SS' (le prime : exposants abaissés).
#[derive(Clone, Copy, PartialEq, Eq)]
struct Style(u8);
impl Style {
    const D: Style = Style(0);
    const T: Style = Style(2);
    fn sup(self) -> Style { Style([4, 5, 4, 5, 6, 7, 6, 7][self.0 as usize]) }
    fn sub(self) -> Style { Style([5, 5, 5, 5, 7, 7, 7, 7][self.0 as usize]) }
    fn num(self) -> Style { Style([2, 3, 4, 5, 6, 7, 6, 7][self.0 as usize]) }
    fn den(self) -> Style { Style([3, 3, 5, 5, 7, 7, 7, 7][self.0 as usize]) }
    fn serre(self) -> Style { Style(self.0 | 1) }
    fn grand(self) -> bool { self.0 < 2 }
    fn petit(self) -> bool { self.0 >= 4 }
    /// Taille des lettres, puis indice de la colonne de constantes.
    fn k(self) -> f64 { [1.0, 1.0, 0.7, 0.5][self.0 as usize / 2] }
    fn i(self) -> usize { [0, 0, 1, 2][self.0 as usize / 2] }
}

const AXE: f64 = 0.25;
const OEIL: f64 = 0.431;
const REGLE: [f64; 3] = [0.04, 0.049, 0.049];
const NUM: [[f64; 3]; 3] = [[0.677, 0.732, 0.925], [0.394, 0.384, 0.387], [0.444, 0.471, 0.504]];
const DEN: [[f64; 3]; 2] = [[0.686, 0.752, 1.025], [0.345, 0.344, 0.532]];
const SUP: [[f64; 3]; 3] = [[0.413, 0.503, 0.504], [0.363, 0.431, 0.404], [0.289, 0.286, 0.294]];
const SUB: [[f64; 3]; 2] = [[0.15, 0.143, 0.2], [0.247, 0.286, 0.4]];
const CHUTE_SUP: [f64; 3] = [0.386, 0.353, 0.494];
const CHUTE_SUB: [f64; 3] = [0.05, 0.071, 0.1];

#[derive(Clone, Copy, PartialEq, Eq)]
enum Police { Math, Droit, Gras, Double, Ronde, Sans, Penchee, Machine, Gothique }

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fin { Tout, Droite, Case(bool) }

pub type Res<T> = Result<T, String>;

struct Lecteur<'a> { s: &'a str, i: usize, police: Police, partie: &'a Cell<usize>, couleur: Option<Rc<str>>, niveau: u8,
    /// Taille en cours dans un texte : « \Large », « \small »…
    taille: f64 }

/// Une formule, en grand format comme `MathTex`.
pub fn formule(tex: &str) -> Res<Boite> { compose(tex, false) }
/// Un texte où les formules sont entre `$…$`, comme `Tex`.
pub fn texte(tex: &str) -> Res<Boite> { compose(tex, true) }

fn compose(tex: &str, texte: bool) -> Res<Boite> {
    if tex.len() > 8000 { return Err("formule au-delà de 8 000 caractères".into()); }
    let partie = Cell::new(0);
    let mut l = Lecteur { s: tex, i: 0, police: if texte { Police::Droit } else { Police::Math }, partie: &partie, couleur: None, niveau: 0, taille: 1.0 };
    let b = if texte { l.prose(tex, Police::Droit, 1.0)? } else if tex.contains("\\\\") || tex.contains('&') {
        // MathTex compose dans align* : les retours à la ligne et les & y sont permis.
        l.tableau("aligned", Style::D)?.0
    } else { l.liste(Style::D, Fin::Tout)? };
    if l.i < l.s.len() && !texte { return Err(format!("« {} » inattendu dans la formule", l.reste().chars().take(12).collect::<String>())); }
    Ok(b)
}

/// Texte ordinaire (`Text`), sans formule : une police sans empattement, comme par défaut dans Manim.
pub fn prose_simple(s: &str, grasse: bool, italique: bool) -> Res<Boite> {
    let f = if grasse { SANS_GRASSE } else if italique { SANS_PENCHEE } else { SANS };
    let mut b = Boite::default();
    for c in s.chars() { b.suit(lettre_texte(c, f)?); }
    Ok(b)
}

fn signe(f: u8, c: u32, k: f64) -> Option<Boite> {
    let g = glyphes::glyphe(f, c)?;
    Some(Boite {
        w: (g.w + g.italique) * k, h: g.h * k, d: g.d * k, italique: g.italique * k, biais: g.biais * k, seul: true,
        pieces: if glyphes::contour(&g).is_empty() { Vec::new() } else { vec![Piece { forme: Forme::Signe(f, c, 1.0), x: 0.0, y: 0.0, k, partie: 0, couleur: None }] },
    })
}

/// Lettre d'un texte, accents compris : l'accent se pose sur la lettre, comme en TeX.
fn lettre_texte(c: char, f: u8) -> Res<Boite> {
    let espace = |w: f64| Ok(Boite { w, ..Boite::default() });
    let c = match c { ' ' | '\u{a0}' => return espace(0.25 + if matches!(f, SANS | SANS_GRASSE | SANS_PENCHEE) { 0.08 } else { 0.0 }), '\u{202f}' => return espace(0.167), COUPE => return espace(0.0), '\'' => '’', c => c };
    let lui = |f: u8, c: char| signe(f, c as u32, 1.0).map(|mut b| { b.w -= b.italique; b });
    if c == '°' {
        // Le « ° » de ces polices est un accent, petit et large : on prend le rond de `^\circ`.
        let mut b = Boite::default();
        b.pose(signe(MAIN, 0x2218, 0.7).unwrap_or_default(), 0.0, 0.40);
        b.w = 0.36;
        return Ok(b);
    }
    if let Some(b) = lui(f, c) { return Ok(b); }
    let bases = [("aeiouyAEIOUY", [("àèìòùỳÀÈÌÒÙỲ", 0x2cb), ("áéíóúýÁÉÍÓÚÝ", 0x2ca), ("âêîôûŷÂÊÎÔÛŶ", 0x2c6), ("äëïöüÿÄËÏÖÜŸ", 0xa8)]),
        ("nNaoAO  ", [("ñÑãõÃÕ", 0x2dc), ("", 0), ("", 0), ("", 0)])];
    for (lettres, series) in bases {
        for (s, accent) in series {
            let Some(i) = s.chars().position(|x| x == c) else { continue };
            let mut base = lettres.chars().nth(i).unwrap_or('e');
            if base == 'i' { base = 'ı'; }
            let Some(mut b) = lui(f, base).or_else(|| lui(MAIN, base)) else { break };
            let Some(a) = signe(f, accent, 1.0).or_else(|| signe(MAIN, accent, 1.0)) else { break };
            let x = (b.w - a.w) / 2.0 + if base.is_uppercase() { 0.03 } else { 0.0 };
            let y = (b.h - 0.44).max(0.0);
            b.pose(a, x, y);
            return Ok(b);
        }
    }
    if let Some(base) = match c { 'ç' => Some('c'), 'Ç' => Some('C'), _ => None } {
        let mut b = lui(f, base).unwrap_or_default();
        let a = signe(MAIN, 0xb8, 1.0).unwrap_or_default();
        let x = (b.w - a.w) / 2.0;
        b.pose(a, x, 0.0);
        return Ok(b);
    }
    let autre = match c { '«' => '≪', '»' => '≫', '−' => '−', '…' => '…', '-' | '‐' | '‑' => '-', '×' => '×', '·' | '‧' => '⋅', c => c };
    if matches!(c, '«' | '»') { return signe(MAIN, autre as u32, 0.62).ok_or_else(String::new); }
    if c == '€' {
        // Un C barré de deux traits : la police de KaTeX n'a pas ce signe.
        let mut b = lui(f, 'C').unwrap_or_default();
        for y in [0.27, 0.39] { b.pieces.push(Piece { forme: Forme::Regle(0.42, 0.045), x: -0.01, y, k: 1.0, partie: 0, couleur: None }); }
        return Ok(b);
    }
    for g in [MAIN, AMS, PENCHEE] { if let Some(b) = lui(g, autre) { return Ok(b); } }
    if let Some(b) = plus::dans_un_texte(c, f) { return Ok(b); }
    Err(format!("le signe « {c} » n'existe pas dans les polices du moteur"))
}

fn espacement(a: Classe, b: Classe, serre: bool) -> f64 {
    const FIN: f64 = 1.0 / 6.0;
    let x = match (a, b) {
        (Ord | Ferme, Op) | (Op, Ord | Op) | (Interne, Op) => return FIN,
        (Ord | Ferme | Interne, Bin) | (Bin, Ord | Op | Ouvre | Interne) => 4.0 / 18.0,
        (Ord | Op | Ferme | Interne, Rel) | (Rel, Ord | Op | Ouvre | Interne) => 5.0 / 18.0,
        (Ord | Op | Ferme, Interne) | (Interne, Ord | Ouvre | Ponct | Interne) | (Ponct, _) => FIN,
        _ => 0.0,
    };
    if serre { 0.0 } else { x }
}

const FONCTIONS: &[&str] = &["sin", "cos", "tan", "cot", "sec", "csc", "arcsin", "arccos", "arctan", "sinh", "cosh", "tanh", "coth", "log", "ln", "lg", "exp",
    "ker", "deg", "dim", "arg", "hom", "ch", "sh", "th", "tg", "cotg", "Arcsin", "Arccos", "Arctan"];
const LIMITES: &[&str] = &["lim", "max", "min", "sup", "inf", "gcd", "det", "Pr", "limsup", "liminf", "PGCD", "PPCM"];

impl<'a> Lecteur<'a> {
    fn reste(&self) -> &'a str { &self.s[self.i..] }
    fn voir(&self) -> Option<char> { self.reste().chars().next() }
    fn blancs(&mut self) {
        while let Some(c) = self.voir() {
            if c == COUPE { self.partie.set(self.partie.get() + 1); } else if !c.is_whitespace() { break; }
            self.i += c.len_utf8();
        }
    }
    fn commande(&mut self) -> &'a str {
        let r = &self.reste()[1..];
        let n = r.bytes().take_while(u8::is_ascii_alphabetic).count();
        let n = if n == 0 { r.chars().next().map_or(0, char::len_utf8) } else { n };
        self.i += 1 + n;
        &r[..n]
    }
    /// Contenu brut d'un groupe `{…}`, ou un seul signe.
    fn brut(&mut self) -> Res<&'a str> {
        self.blancs();
        match self.voir() {
            Some('{') => {
                let r = self.reste();
                let (mut p, mut saute) = (0, false);
                for (k, c) in r.char_indices() {
                    if saute { saute = false; continue; }
                    match c { '\\' => saute = true, '{' => p += 1, '}' => { p -= 1; if p == 0 { self.i += k + 1; return Ok(&r[1..k]); } } _ => {} }
                }
                Err("une accolade n'est pas refermée".into())
            }
            Some('\\') => { let d = self.i; self.commande(); Ok(&self.s[d..self.i]) }
            Some(c) => { let d = self.i; self.i += c.len_utf8(); Ok(&self.s[d..self.i]) }
            None => Err("il manque un argument à la fin de la formule".into()),
        }
    }
    fn option(&mut self) -> Option<&'a str> {
        let r = self.reste();
        if !r.starts_with('[') { return None; }
        let f = r.find(']')?;
        self.i += f + 1;
        Some(&r[1..f])
    }
    fn sous(&self, s: &'a str, police: Police) -> Res<Lecteur<'a>> {
        if self.niveau > 40 { return Err("formule trop imbriquée".into()); }
        Ok(Lecteur { s, i: 0, police, partie: self.partie, couleur: self.couleur.clone(), niveau: self.niveau + 1, taille: self.taille })
    }
    fn groupe(&mut self, st: Style) -> Res<Boite> { let g = self.brut()?; self.sous(g, self.police)?.liste(st, Fin::Tout) }
    fn marque(&self, mut b: Boite) -> Boite {
        for p in &mut b.pieces { p.partie = self.partie.get(); if p.couleur.is_none() { p.couleur.clone_from(&self.couleur); } }
        b
    }

    fn liste(&mut self, st0: Style, fin: Fin) -> Res<Boite> {
        if fin == Fin::Tout && self.i == 0 && let Some((k, nom)) = barre(self.s) {
            let n = self.sous(&self.s[..k], self.police)?.liste(st0.num(), fin)?;
            let trait_ = self.partie.get();
            let d = self.sous(&self.s[k + nom.len()..], self.police)?.liste(st0.den(), fin)?;
            self.i = self.s.len();
            return Ok(self.fraction(n, d, st0, nom == "\\choose", trait_));
        }
        // Après le « & » d'un alignement, la relation garde son espace, comme si un terme la précédait.
        let (mut st, mut out, mut prec) = (st0, Boite::default(), (fin == Fin::Case(true)).then_some(Ord));
        let mut nombre = 0;
        loop {
            self.blancs();
            let r = self.reste();
            let Some(c) = self.voir() else { break };
            if matches!(fin, Fin::Case(_)) && (c == '&' || r.starts_with("\\\\") || r.starts_with("\\end") || (r.starts_with("\\cr") && !r[3..].starts_with(|c: char| c.is_ascii_alphabetic())) || r.starts_with("\\hline") || r.starts_with("\\cline")) { break; }
            if fin == Fin::Droite && r.starts_with("\\middle") { break; }
            if fin == Fin::Droite && r.starts_with("\\right") && !r[6..].starts_with(|c: char| c.is_ascii_alphabetic()) { break; }
            let k = st.k();
            if c == '\\' {
                let ici = self.i;
                let vide = match self.commande() {
                    "displaystyle" => { st = Style::D; true }
                    "textstyle" => { st = Style::T; true }
                    "scriptstyle" => { st = Style(4); true }
                    "limits" | "nolimits" | "relax" | "nonumber" | "notag" | "left." => true,
                    "," | "thinspace" => { out.w += k / 6.0; true }
                    ":" | ">" | "medspace" => { out.w += 4.0 / 18.0 * k; true }
                    ";" | "thickspace" => { out.w += 5.0 / 18.0 * k; true }
                    "!" => { out.w -= k / 6.0; true }
                    " " | "space" => { out.w += 0.25 * k; true }
                    "quad" | "hfill" => { out.w += k; true }
                    "enspace" => { out.w += 0.5 * k; true }
                    "vspace" | "label" => { self.brut()?; true }
                    "large" | "Large" | "LARGE" | "huge" | "Huge" | "small" | "footnotesize" | "scriptsize" | "tiny" | "normalsize" | "hline" | "allowbreak" | "nobreak" | "scriptscriptstyle" => true,
                    "qquad" => { out.w += 2.0 * k; true }
                    "hspace" | "kern" | "mkern" | "mspace" | "mskip" | "hskip" => { let g = self.brut()?; out.w += dimension(g) * k; true }
                    "color" => { let g = self.brut()?; self.couleur = Some(g.into()); true }
                    _ => false,
                };
                if vide { continue; }
                self.i = ici;
            } else if c == '~' { self.i += 1; out.w += 0.25 * k; continue; }
            else if matches!(c, '}' | '&' | '^' | '_') && c != '^' && c != '_' { return Err(format!("« {c} » de trop dans la formule")); }
            let (mut classe, b, limites) = if matches!(c, '^' | '_') { (Ord, Boite::default(), false) } else { self.atome(st)? };
            let b = self.scripts(b, st, limites)?;
            if classe == Bin && matches!(prec, None | Some(Bin | Op | Rel | Ouvre | Ponct)) { classe = Ord; }
            // Un signe binaire suivi d'une relation ou d'une fermeture redevient un simple signe.
            if classe == Bin { let suite = self.reste().trim_start_matches([' ', COUPE]); if suite.is_empty() || suite.starts_with([')', ']', '=', '<', '>', ',', ';']) { classe = Ord; } }
            if let Some(p) = prec { out.w += espacement(p, classe, st.petit()) * k; }
            nombre += 1;
            let (it, biais, seul) = (b.italique, b.biais, b.seul);
            out.suit(b);
            (out.italique, out.biais, out.seul) = (it, biais, seul && nombre == 1);
            prec = Some(classe);
        }
        Ok(out)
    }

    fn scripts(&mut self, base: Boite, st: Style, limites: bool) -> Res<Boite> {
        let (mut sup, mut sub, mut force): (Option<Boite>, Option<Boite>, Option<bool>) = (None, None, None);
        let k = st.k();
        loop {
            self.blancs();
            if self.reste().starts_with("\\limits") { self.i += 7; force = Some(true); continue; }
            if self.reste().starts_with("\\nolimits") { self.i += 9; force = Some(false); continue; }
            match self.voir() {
                Some('^') => {
                    if sup.is_some() { return Err("deux exposants de suite : ajoutez des accolades".into()); }
                    self.i += 1;
                    sup = Some(self.groupe(st.sup())?);
                }
                Some('_') => {
                    if sub.is_some() { return Err("deux indices de suite : ajoutez des accolades".into()); }
                    self.i += 1;
                    sub = Some(self.groupe(st.sub())?);
                }
                Some('\'') => {
                    let mut p = sup.take().unwrap_or_default();
                    while self.voir() == Some('\'') { self.i += 1; p.suit(self.marque(signe(MAIN, 0x2032, st.sup().k()).unwrap_or_default())); }
                    if self.voir() == Some('^') { self.i += 1; p.suit(self.groupe(st.sup())?); }
                    sup = Some(p);
                }
                Some(c) if let Some((haut, s)) = plus::exposant(c) => {
                    self.i += c.len_utf8();
                    let x = self.sous(s, Police::Droit)?.liste(if haut { st.sup() } else { st.sub() }, Fin::Tout)?;
                    if haut { sup.get_or_insert_default().suit(x); } else { sub.get_or_insert_default().suit(x); }
                }
                _ => break,
            }
        }
        if sup.is_none() && sub.is_none() { return Ok(base); }
        if force.unwrap_or(limites && st.grand()) { return Ok(bornes(base, sup, sub, k)); }
        let i = st.i();
        let caractere = base.seul;
        let (ks, is) = (st.sup().k(), st.sup().i());
        let mut monte = if caractere || sup.is_none() { 0.0 } else { base.h - CHUTE_SUP[is] * ks };
        let mut baisse = if caractere || sub.is_none() { 0.0 } else { base.d + CHUTE_SUB[is] * ks };
        let mini = SUP[if st.0 == 0 { 0 } else if st.0 & 1 == 1 { 2 } else { 1 }][i] * k;
        let oeil = OEIL * k;
        match (&sup, &sub) {
            (Some(p), Some(b)) => {
                monte = monte.max(mini).max(p.d + 0.25 * oeil);
                baisse = baisse.max(SUB[1][i] * k);
                let ecart = 4.0 * REGLE[i] * k;
                if (monte - p.d) - (b.h - baisse) < ecart {
                    baisse = ecart - (monte - p.d) + b.h;
                    let psi = 0.8 * oeil - (monte - p.d);
                    if psi > 0.0 { monte += psi; baisse -= psi; }
                }
            }
            (None, Some(b)) => baisse = baisse.max(SUB[0][i] * k).max(b.h - 0.8 * oeil),
            (Some(p), None) => monte = monte.max(mini).max(p.d + 0.25 * oeil),
            _ => {}
        }
        let it = if caractere { base.italique } else { 0.0 };
        let mut b = base;
        let w = b.w;
        let mut plus = 0.0f64;
        if let Some(p) = sup { plus = plus.max(p.w); b.pose(p, w, monte); }
        if let Some(p) = sub { plus = plus.max(p.w - it); b.pose(p, w - it, -baisse); }
        b.w = w + plus + 0.05;
        (b.italique, b.seul) = (0.0, false);
        Ok(b)
    }

    fn lettre(&self, c: char, st: Style) -> Res<(Classe, Boite)> {
        let k = st.k();
        let classe = if matches!(self.police, Police::Math | Police::Gras) { match c {
            '+' | '-' | '*' | '−' | '×' | '÷' | '±' | '·' => Bin, '=' | '<' | '>' | ':' | '≤' | '≥' | '≠' | '≈' | '∈' | '→' | '⇒' | '⇔' => Rel,
            '(' | '[' => Ouvre, ')' | ']' | '!' | '?' => Ferme, ',' | ';' => Ponct, _ => Ord } } else { Ord };
        let u = match c { '-' if self.police != Police::Droit => 0x2212, '*' => 0x2217, '|' => 0x2223, '·' => 0x22c5, c => c as u32 };
        let mut polices: Vec<u8> = match self.police {
            Police::Math if c.is_ascii_alphabetic() || ('α'..='ω').contains(&c) || matches!(c, 'ϵ' | 'ϕ' | 'ϑ' | 'ϱ' | 'ϖ' | 'ς') => vec![PENCHEE],
            Police::Gras => vec![GRASSE], Police::Double => vec![AMS], Police::Ronde => vec![RONDE], Police::Sans => vec![SANS], Police::Penchee => vec![ITALIQUE], Police::Machine => vec![MACHINE], Police::Gothique => vec![GOTHIQUE],
            _ => vec![MAIN],
        };
        polices.extend([MAIN, AMS, PENCHEE]);
        for f in polices { if let Some(b) = signe(f, u, k) { return Ok((classe, self.marque(b))); } }
        lettre_texte(c, MAIN).map(|b| (Ord, self.marque(mise(b, k))))
    }

    /// Texte composé en mode texte : `$…$` repasse en formule, les commandes de style s'appliquent.
    fn prose(&mut self, s: &'a str, police: Police, k: f64) -> Res<Boite> {
        let mut l = self.sous(s, police)?;
        let (mut lignes, mut b) = (Vec::new(), Boite::default());
        let f = |p: Police| match p { Police::Gras => GRASSE, Police::Penchee => ITALIQUE, Police::Sans => SANS, Police::Machine => MACHINE, Police::Gothique => GOTHIQUE, _ => MAIN };
        while let Some(c) = l.voir() {
            match c {
                COUPE => { l.i += c.len_utf8(); l.partie.set(l.partie.get() + 1); }
                '$' => {
                    let r = &l.reste()[1..];
                    let n = r.find('$').ok_or("un « $ » n'est pas refermé")?;
                    l.i += n + 2;
                    let x = l.sous(&r[..n], Police::Math)?.liste(Style::T, Fin::Tout)?;
                    b.suit(x);
                }
                '{' => { let g = l.brut()?; let x = l.prose(g, l.police, 1.0)?; b.suit(x); }
                '}' => return Err("« } » de trop dans le texte".into()),
                '~' => { l.i += 1; b.w += 0.25; }
                '\\' => {
                    let nom = l.commande();
                    match nom {
                        "\\" | "newline" => lignes.push(std::mem::take(&mut b)),
                        " " | "," => b.w += if nom == " " { 0.25 } else { 1.0 / 6.0 },
                        "quad" => b.w += 1.0,
                        "qquad" => b.w += 2.0,
                        "textbf" | "textit" | "emph" | "textrm" | "text" | "textsf" | "underline" | "mbox" => {
                            let g = l.brut()?;
                            let p = match nom { "textbf" => Police::Gras, "textit" | "emph" => Police::Penchee, "textsf" => Police::Sans, "textrm" => Police::Droit, _ => l.police };
                            let mut x = l.prose(g, p, 1.0)?;
                            if nom == "underline" { x = souligne(x, 0.04); l.marque_nus(&mut x); }
                            b.suit(x);
                        }
                        "textcolor" => { let c = l.brut()?; let g = l.brut()?; let avant = l.couleur.replace(c.into()); let x = l.prose(g, l.police, 1.0); l.couleur = avant; b.suit(x?); }
                        "%" | "$" | "&" | "#" | "_" | "{" | "}" => { let x = lettre_texte(nom.chars().next().unwrap_or(' '), f(l.police))?; b.suit(l.marque(x)); }
                        "centering" | "raggedright" | "noindent" | "par" | "bigskip" | "medskip" | "smallskip" | "null" => {}
                        "hspace" | "vspace" => { if l.reste().starts_with('*') { l.i += 1; } let d = dimension(l.brut()?); if nom == "hspace" { b.w += d; } }
                        "hfill" => b.w += 1.0,
                        "'" | "`" | "^" | "\"" | "c" => { let g = l.brut()?; let x = plus::accent(nom, g, f(l.police))?; b.suit(l.marque(x)); }
                        "bf" | "bfseries" => l.police = Police::Gras, "it" | "itshape" | "em" => l.police = Police::Penchee, "sf" | "sffamily" => l.police = Police::Sans, "tt" | "ttfamily" => l.police = Police::Machine, "rm" | "rmfamily" | "normalfont" => l.police = Police::Droit,
                        // Une taille change toute la suite du groupe.
                        "tiny" | "scriptsize" | "footnotesize" | "small" | "normalsize" | "large" | "Large" | "LARGE" | "huge" | "Huge" => {
                            let t = match nom { "tiny" => 0.5, "scriptsize" => 0.7, "footnotesize" => 0.8, "small" => 0.9, "large" => 1.2, "Large" => 1.44, "LARGE" => 1.728, "huge" => 2.074, "Huge" => 2.488, _ => 1.0 };
                            let r = l.reste().trim_start();
                            l.i = l.s.len();
                            let avant = std::mem::replace(&mut l.taille, t);
                            let x = l.prose(r, l.police, t / avant)?;
                            b.suit(x);
                        }
                        _ => { l.i -= nom.len() + 1; let (_, x, _) = Lecteur { police: Police::Math, ..l.sous(l.s, Police::Math)? }.depuis(l.i, |m| m.atome(Style::T), &mut l.i)?; b.suit(x); }
                    }
                }
                '`' | '\'' if l.reste().starts_with("``") || l.reste().starts_with("''") => { l.i += 2; let x = lettre_texte(if c == '`' { '“' } else { '”' }, f(l.police))?; b.suit(l.marque(x)); }
                '-' if l.reste().starts_with("--") => { let n = if l.reste().starts_with("---") { 3 } else { 2 }; l.i += n; let x = lettre_texte(if n == 3 { '—' } else { '–' }, f(l.police))?; b.suit(l.marque(x)); }
                c => { l.i += c.len_utf8(); if c.is_whitespace() { if b.w > 0.0 || !lignes.is_empty() || police != Police::Droit || self.niveau > 0 { b.w += 0.25; } } else { let x = lettre_texte(c, f(l.police))?; b.suit(l.marque(x)); } }
            }
        }
        if lignes.is_empty() { return Ok(mise(b, k)); }
        lignes.push(b);
        // Paragraphe centré : les lignes de base sont à 1,2 cadratin l'une de l'autre.
        let w = lignes.iter().fold(0.0, |m: f64, l| m.max(l.w));
        let mut tout = Boite { w, ..Boite::default() };
        let mut y = 0.0;
        for l in lignes { let x = (w - l.w) / 2.0; tout.pose(l, x, y); y -= 1.2; }
        Ok(mise(tout, k))
    }
    /// Lit avec `f` depuis la position `ou`, puis reporte la nouvelle position.
    fn depuis<T>(mut self, ou: usize, f: impl FnOnce(&mut Self) -> Res<T>, suite: &mut usize) -> Res<T> { self.i = ou; let r = f(&mut self); *suite = self.i; r }
    fn marque_nus(&self, b: &mut Boite) { for p in &mut b.pieces { if matches!(p.forme, Forme::Regle(..)) { p.partie = self.partie.get(); } } }
    fn dessin(&self, forme: Forme, x: f64, y: f64) -> Piece { Piece { forme, x, y, k: 1.0, partie: self.partie.get(), couleur: self.couleur.clone() } }

    fn atome(&mut self, st: Style) -> Res<(Classe, Boite, bool)> {
        let k = st.k();
        let c = self.voir().ok_or("formule incomplète")?;
        if c == '{' { let g = self.brut()?; let mut b = self.sous(g, self.police)?.liste(st, Fin::Tout)?; b.seul &= !g.is_empty(); return Ok((Ord, b, false)); }
        if c == '$' { self.i += 1; return Ok((Ord, Boite::default(), false)); }
        if c != '\\' {
            self.i += c.len_utf8();
            if let Some(tex) = plus::clavier(c) { return self.touche(tex, st); }
            // Un nombre se lit d'un trait ; la virgule décimale s'écrit {,}.
            return self.lettre(c, st).map(|(cl, b)| (cl, b, false));
        }
        let nom = self.commande();
        let simple = |b: Boite| Ok((Ord, b, false));
        match nom {
            "frac" | "dfrac" | "tfrac" | "cfrac" | "binom" | "dbinom" | "tbinom" => {
                let s = if nom.starts_with('d') || nom == "cfrac" { Style(st.0 & 1) } else if nom.starts_with('t') { Style::T } else { st };
                let choix = nom.ends_with("binom");
                let n = self.groupe(s.num())?;
                let barre = self.partie.get();
                let d = self.groupe(s.den())?;
                simple(self.fraction(n, d, s, choix, barre))
            }
            "sqrt" => {
                let indice = self.option();
                let avant = self.partie.get();
                let indice = indice.map(|o| self.sous(o, self.police)?.liste(Style(6), Fin::Tout)).transpose()?;
                let x = self.groupe(st.serre())?;
                let mut b = self.racine(x, st, avant);
                if let Some(r) = indice {
                    let leve = 0.6 * (b.h - b.d);
                    let dec = (r.w + 5.0 / 18.0 * k - 10.0 / 18.0 * k).max(0.0);
                    let mut t = Boite::default();
                    let x0 = 5.0 / 18.0 * k;
                    t.pose(r, (x0).min(dec + x0) - if dec > 0.0 { 0.0 } else { 0.05 }, leve);
                    let w = b.w;
                    t.pose(b, dec, 0.0);
                    t.w = w + dec;
                    b = t;
                }
                simple(b)
            }
            "left" => {
                let g = self.brut()?;
                let ouvre = self.partie.get();
                let mut x = self.liste(st, Fin::Droite)?;
                // « \\middle| » prend la hauteur de tout ce que les délimiteurs entourent.
                let mut suites = Vec::new();
                while self.reste().starts_with("\\middle") { self.i += 7; let m = self.brut()?; let partie = self.partie.get(); suites.push((m, partie, self.liste(st, Fin::Droite)?)); }
                if !suites.is_empty() {
                    let (h, d) = suites.iter().fold((x.h, x.d), |(h, d), s| (h.max(s.2.h), d.max(s.2.d)));
                    for (m, partie, b) in suites {
                        let mut t = self.marque(delimiteur(m, (2.0 * (h - AXE * k).max(d + AXE * k)).max(0.0), k)?);
                        for q in &mut t.pieces { q.partie = partie; }
                        x.w += 0.1 * k;
                        x.suit(t);
                        x.w += 0.1 * k;
                        x.suit(b);
                    }
                }
                if !self.reste().starts_with("\\right") { return Err("« \\left » sans « \\right »".into()); }
                self.i += 6;
                let d = self.brut()?;
                let ferme = self.partie.get();
                Ok((Interne, self.encadre(g, d, x, k, ouvre, ferme)?, false))
            }
            "big" | "bigl" | "bigr" | "bigm" | "Big" | "Bigl" | "Bigr" | "Bigm" | "bigg" | "biggl" | "biggr" | "Bigg" | "Biggl" | "Biggr" => {
                let g = self.brut()?;
                let n = match nom.trim_end_matches(['l', 'r', 'm']) { "big" => 1.2, "Big" => 1.8, "bigg" => 2.4, _ => 3.0 };
                let cl = if nom.ends_with('l') { Ouvre } else if nom.ends_with('r') { Ferme } else if nom.ends_with('m') { Rel } else { Ord };
                Ok((cl, self.marque(delimiteur(g, n - 0.01, 1.0)?), false))
            }
            "text" | "textrm" | "textnormal" | "textbf" | "textit" | "emph" | "mbox" | "textsf" => {
                let g = self.brut()?;
                let p = match nom { "textbf" => Police::Gras, "textit" | "emph" => Police::Penchee, "textsf" => Police::Sans, _ => Police::Droit };
                let b = self.prose(g, p, k)?;
                // « 15\text{ paires} » : l'espace de tête compte dans une formule.
                if p != Police::Droit || self.niveau > 0 || !g.starts_with(char::is_whitespace) { return simple(b); }
                let mut t = Boite { w: 0.25 * k, ..Boite::default() };
                t.suit(b);
                simple(t)
            }
            "mathrm" | "mathbf" | "boldsymbol" | "mathbb" | "mathcal" | "mathscr" | "mathsf" | "mathit" | "bm" | "operatorname" | "rm" | "bf" => {
                let p = match nom { "mathbf" | "boldsymbol" | "bm" | "bf" => Police::Gras, "mathbb" => Police::Double, "mathcal" | "mathscr" => Police::Ronde, "mathsf" => Police::Sans, "mathit" => Police::Penchee, _ => Police::Droit };
                if matches!(nom, "rm" | "bf") { self.police = p; return simple(Boite::default()); }
                let etoile = self.reste().starts_with('*');
                if etoile { self.i += 1; }
                let g = self.brut()?;
                let b = self.sous(g, p)?.liste(st, Fin::Tout)?;
                Ok((if nom == "operatorname" { Op } else { Ord }, b, etoile))
            }
            "vec" | "overrightarrow" | "overleftarrow" | "overleftrightarrow" => {
                let mut b = self.groupe(st.serre())?;
                let l = if nom == "vec" { 0.471 * k } else { b.w.max(0.888 * k) };
                let x = if nom == "vec" { (b.w - b.italique - l) / 2.0 + b.biais } else { (b.w - l) / 2.0 };
                if x < 0.0 { for p in &mut b.pieces { p.x -= x; } b.w = l; }
                let y = b.h + if nom == "vec" { 0.16 } else { 0.2 } * k;
                let p = Piece { k, ..self.dessin(Forme::Fleche(l / k, match nom { "overleftarrow" => -1, "overleftrightarrow" => 0, _ => 1 }), x.max(0.0), y) };
                b.pieces.push(p);
                b.h = y + 0.16 * k;
                (b.italique, b.seul) = (0.0, false);
                simple(b)
            }
            "bar" | "hat" | "tilde" | "dot" | "ddot" | "acute" | "grave" | "check" | "widehat" | "widetilde" | "breve" | "mathring" => {
                let mut b = self.groupe(st.serre())?;
                let u = match nom { "bar" => 0x2c9, "hat" | "widehat" => 0x2c6, "tilde" | "widetilde" => 0x2dc, "dot" => 0x2d9, "ddot" => 0xa8, "acute" => 0x2ca, "grave" => 0x2cb, "check" => 0x2c7, "breve" => 0x2d8, _ => 0x2da };
                let large = nom.starts_with("wide") && b.w > 0.6 * k;
                let a = if large { signe(GRANDE + if b.w > 1.3 * k { 3 } else if b.w > 0.9 * k { 2 } else { 1 }, u, k) } else { None }.or_else(|| signe(MAIN, u, k)).unwrap_or_default();
                let (x, y) = ((b.w - b.italique - a.w) / 2.0 + b.biais, b.h - b.h.min(OEIL * k) + if large { -0.07 * k } else { 0.0 });
                let (w, it, sk) = (b.w, b.italique, b.biais);
                b.pose(self.marque(a), x, y);
                (b.w, b.italique, b.biais) = (w, it, sk);
                simple(b)
            }
            "overline" => { let mut b = self.groupe(st.serre())?; let e = REGLE[st.i()] * k; let y = b.h + 3.0 * e; let p = self.dessin(Forme::Regle(b.w, e), 0.0, y); b.pieces.push(p); b.h = y + 2.0 * e; b.seul = false; simple(b) }
            "underline" => { let x = self.groupe(st)?; let mut b = souligne(x, REGLE[st.i()] * k); self.marque_nus(&mut b); b.seul = false; simple(b) }
            "underbrace" | "overbrace" => {
                let mut b = self.groupe(Style::D)?;
                let bas = nom == "underbrace";
                let p = self.dessin(Forme::Accolade(b.w, bas), 0.0, if bas { -b.d - 0.1 } else { b.h + 0.1 });
                b.pieces.push(p);
                if bas { b.d += 0.48 } else { b.h += 0.48 }
                b.seul = false;
                let (mut sup, mut sub) = (None, None);
                self.blancs();
                if bas && self.voir() == Some('_') { self.i += 1; sub = Some(self.groupe(st.sub())?); } else if !bas && self.voir() == Some('^') { self.i += 1; sup = Some(self.groupe(st.sup())?); }
                Ok((Op, bornes(b, sup, sub, k), true))
            }
            "boxed" | "fbox" => {
                let g = self.brut()?;
                let x = if nom == "fbox" { self.prose(g, Police::Droit, 1.0)? } else { self.sous(g, self.police)?.liste(Style::D, Fin::Tout)? };
                let (m, e) = (0.34, 0.04);
                let mut b = Boite { w: x.w + 2.0 * m, h: x.h + m, d: x.d + m, ..Boite::default() };
                let (w, h, d) = (b.w, b.h, b.d);
                b.pose(x, m, 0.0);
                for (l, t, x, y) in [(w, e, 0.0, h - e), (w, e, 0.0, -d), (e, h + d, 0.0, -d), (e, h + d, w - e, -d)] { let p = self.dessin(Forme::Regle(l, t), x, y); b.pieces.push(p); }
                simple(b)
            }
            "textcolor" => { let c = self.brut()?; let g = self.brut()?; let mut l = self.sous(g, self.police)?; l.couleur = Some(c.into()); l.liste(st, Fin::Tout).and_then(simple) }
            "phantom" => { let mut b = self.groupe(st)?; b.pieces.clear(); simple(b) }
            "mathop" => Ok((Op, self.groupe(st)?, true)),
            "mathbin" => Ok((Bin, self.groupe(st)?, false)),
            "mathrel" => Ok((Rel, self.groupe(st)?, false)),
            "stackrel" | "overset" | "underset" => {
                let x = self.groupe(st.sup())?;
                let b = self.groupe(st)?;
                Ok((Rel, if nom == "underset" { bornes(b, None, Some(x), k) } else { bornes(b, Some(x), None, k) }, false))
            }
            "not" => { let (cl, mut b, l) = self.atome(st)?; if let Some(s) = signe(MAIN, 0x338, k).or_else(|| signe(MAIN, '/' as u32, k)) { let x = (b.w - s.w) / 2.0; let w = b.w; b.pose(self.marque(s), x, 0.0); b.w = w; } Ok((cl, b, l)) }
            "ne" | "neq" => { let mut b = signe(MAIN, 0x3d, k).unwrap_or_default(); let s = signe(MAIN, '/' as u32, k).unwrap_or_default(); let (w, x) = (b.w, (b.w - s.w) / 2.0); b.pose(s, x, 0.0); b.w = w; (b.h, b.d) = (0.716 * k, 0.215 * k); Ok((Rel, self.marque(b), false)) }
            "notin" => { let mut b = signe(MAIN, 0x2208, k).unwrap_or_default(); let s = signe(MAIN, '/' as u32, k).unwrap_or_default(); let (w, x) = (b.w, (b.w - s.w) / 2.0); b.pose(s, x, 0.0); b.w = w; Ok((Rel, self.marque(b), false)) }
            "implies" | "impliedby" | "iff" => {
                let mut b = Boite { w: 5.0 / 18.0 * k, ..Boite::default() };
                b.suit(self.marque(longue(match nom { "implies" => 0x21d2, "impliedby" => 0x21d0, _ => 0x21d4 }, k)));
                b.w += 5.0 / 18.0 * k;
                Ok((Rel, b, false))
            }
            "longrightarrow" | "longleftarrow" | "Longrightarrow" | "Longleftarrow" | "Longleftrightarrow" | "longleftrightarrow" | "longmapsto" => {
                let c = match nom { "longrightarrow" => 0x2192, "longleftarrow" => 0x2190, "Longrightarrow" => 0x21d2, "Longleftarrow" => 0x21d0, "Longleftrightarrow" => 0x21d4, "longmapsto" => 0x21a6, _ => 0x2194 };
                Ok((Rel, self.marque(longue(c, k)), false))
            }
            "dots" | "dotsc" | "dotso" => Ok((Interne, self.marque(signe(MAIN, 0x2026, k).unwrap_or_default()), false)),
            "dotsb" | "dotsm" => Ok((Interne, self.marque(signe(MAIN, 0x22ef, k).unwrap_or_default()), false)),
            "bmod" | "pmod" | "mod" => {
                let g = if nom == "bmod" { None } else { Some(self.groupe(st)?) };
                let mut b = Boite { w: if nom == "bmod" { 4.0 / 18.0 } else { 0.5 } * k, ..Boite::default() };
                let par = |c: char| self.marque(signe(MAIN, c as u32, k).unwrap_or_default());
                if nom == "pmod" { b.suit(par('(')); }
                for c in "mod".chars() { b.suit(par(c)); }
                if let Some(g) = g { b.w += k / 3.0; b.suit(g); } else { b.w += 4.0 / 18.0 * k; }
                if nom == "pmod" { b.suit(par(')')); }
                simple(b)
            }
            "begin" => {
                let e = self.brut()?.trim_end_matches('*');
                self.environnement(e, st)
            }
            "R" | "N" | "Z" | "Q" | "C" | "D" | "K" | "P" | "E" if !matches!(nom, "P" | "E" | "D") || self.police == Police::Math => Ok((Ord, self.marque(signe(AMS, nom.as_bytes()[0].into(), k).unwrap_or_default()), false)),
            "Vect" | "Card" | "card" | "Im" if nom != "Im" => self.operateur(nom, st, false),
            n if FONCTIONS.contains(&n) => self.operateur(match n { "ch" => "ch", x => x }, st, false),
            n if LIMITES.contains(&n) => self.operateur(match n { "limsup" => "lim sup", "liminf" => "lim inf", x => x }, st, true),
            "sum" | "prod" | "coprod" | "bigcup" | "bigcap" | "bigoplus" | "bigotimes" | "bigvee" | "bigwedge" | "int" | "iint" | "iiint" | "oint" => {
                let c = match nom { "sum" => 0x2211, "prod" => 0x220f, "coprod" => 0x2210, "bigcup" => 0x22c3, "bigcap" => 0x22c2, "bigoplus" => 0x2a01, "bigotimes" => 0x2a02, "bigvee" => 0x22c1, "bigwedge" => 0x22c0, "oint" => 0x222e, _ => 0x222b };
                let f = GRANDE + if st.grand() { 2 } else { 1 };
                let un = signe(f, c, k).ok_or("grand signe absent des polices")?;
                let mut b = Boite::default();
                for i in 0..match nom { "iint" => 2, "iiint" => 3, _ => 1 } { if i > 0 { b.w -= 0.42 * k; } let mut u = un.clone(); if i > 0 { u.w -= 0.0; } b.suit(u); b.italique = un.italique; }
                let y = -((b.h - b.d) / 2.0 - AXE * k);
                let (w, it) = (b.w, b.italique);
                let mut r = Boite { w, h: f64::MIN, d: f64::MIN, ..Boite::default() };
                r.pose(b, 0.0, y);
                (r.italique, r.seul) = (it, true);
                let int = nom.ends_with("int");
                Ok((Op, self.marque(r), !int))
            }
            _ => {
                if let Some(r) = self.autre(nom, st)? { return Ok(r); }
                let i = SYMBOLES.binary_search_by(|s| s.0.cmp(nom)).map_err(|_| format!("commande « \\{nom} » inconnue"))?;
                let (_, f, cl, penchee, u) = SYMBOLES[i];
                let f = if penchee == 1 && self.police == Police::Math { PENCHEE } else if self.police == Police::Gras && f == MAIN { GRASSE } else { f };
                let u = if u == 0x27e8 { 0x27e8 } else { u };
                let b = signe(f, u.into(), k).or_else(|| signe(MAIN, u.into(), k)).or_else(|| signe(AMS, u.into(), k)).or_else(|| signe(PENCHEE, u.into(), k))
                    .ok_or_else(|| format!("le signe « \\{nom} » n'existe pas dans les polices"))?;
                Ok((CLASSES[cl as usize], self.marque(b), false))
            }
        }
    }

    fn operateur(&self, nom: &str, st: Style, limites: bool) -> Res<(Classe, Boite, bool)> {
        let mut b = Boite::default();
        for c in nom.chars() { if c == ' ' { b.w += st.k() / 6.0; } else { b.suit(signe(MAIN, c as u32, st.k()).unwrap_or_default()); } }
        Ok((Op, self.marque(b), limites))
    }

    fn fraction(&self, n: Boite, d: Boite, s: Style, choix: bool, barre: usize) -> Boite {
        let (i, k) = (s.i(), s.k());
        let (e, axe) = (if choix { 0.0 } else { REGLE[i] * k }, AXE * k);
        let r = REGLE[i] * k;
        let (mut monte, jeu, mut baisse) = if s.grand() { (NUM[0][i], if choix { 7.0 * r } else { 3.0 * r }, DEN[0][i]) }
            else if choix { (NUM[2][i], 3.0 * r, DEN[1][i]) } else { (NUM[1][i], r, DEN[1][i]) };
        monte *= k;
        baisse *= k;
        if choix {
            let c = (monte - n.d) - (d.h - baisse);
            if c < jeu { monte += 0.5 * (jeu - c); baisse += 0.5 * (jeu - c); }
        } else {
            monte = monte.max(jeu + axe + e / 2.0 + n.d);
            baisse = baisse.max(jeu - axe + e / 2.0 + d.h);
        }
        let w = n.w.max(d.w);
        let mut b = Boite { w, ..Boite::default() };
        let (xn, xd) = ((w - n.w) / 2.0, (w - d.w) / 2.0);
        b.pose(n, xn, monte);
        if !choix { b.pieces.push(Piece { partie: barre, ..self.dessin(Forme::Regle(w, e), 0.0, axe - e / 2.0) }); }
        b.pose(d, xd, -baisse);
        let bord = 0.12 * k;
        let mut t = Boite::default();
        if choix {
            let h = if s.grand() { 2.39 } else { 1.01 } * k;
            t.suit(self.marque(delimiteur("(", h, k).unwrap_or_default()));
            t.suit(b);
            t.suit(self.marque(delimiteur(")", h, k).unwrap_or_default()));
        } else { t.w = bord; t.suit(b); t.w += bord; }
        t
    }

    fn racine(&self, mut x: Boite, st: Style, partie: usize) -> Boite {
        let k = st.k();
        if x.h == 0.0 { x.h = OEIL * k; }
        let r = REGLE[st.i()] * k;
        let phi = if st.grand() { OEIL * k } else { r };
        let mut jeu = r + phi / 4.0;
        let mini = x.haut() + jeu + r;
        let (police, taille, avance, etire, ks) = if mini <= k { (MAIN, k, 0.833 * k, 1.0, k) } else {
            match [1.2, 1.8, 2.4, 3.0].iter().position(|t| mini <= *t) {
                Some(i) => (GRANDE + 1 + i as u8, [1.2, 1.8, 2.4, 3.0][i], 1.0, 1.0, 1.0),
                None => (GRANDE + 4, mini, 1.0, mini / 3.0, 1.0),
            }
        };
        let e = 0.04 * ks;
        let creux = taille - e;
        if creux > x.haut() + jeu { jeu = (jeu + creux - x.haut()) / 2.0; }
        let haut = x.h + jeu + e;
        let mut b = Boite::default();
        // Le haut du signe touche le haut de la barre.
        let sommet = glyphes::glyphe(police, 0x221a).map_or(0.8, |g| g.h);
        b.pieces.push(Piece { forme: Forme::Signe(police, 0x221a, etire), k: ks, partie, ..self.dessin(Forme::Regle(0.0, 0.0), 0.0, haut - sommet * ks * etire) });
        b.pieces.push(Piece { partie, ..self.dessin(Forme::Regle(x.w + 0.02, e), avance - 0.012, haut - e) });
        let w = avance + x.w;
        b.pose(x, avance, 0.0);
        (b.w, b.h, b.d) = (w, haut + e, b.d.max(taille - haut));
        b
    }

    fn encadre(&self, g: &str, d: &str, x: Boite, k: f64, ouvre: usize, ferme: usize) -> Res<Boite> {
        let axe = AXE * k;
        let m = (x.h - axe).max(x.d + axe);
        let haut = (m / 500.0 * 901.0).max(2.0 * m - 0.5);
        let mut b = self.marque(delimiteur(g, haut, k)?);
        for q in &mut b.pieces { q.partie = ouvre; }
        b.suit(x);
        let mut p = self.marque(delimiteur(d, haut, k)?);
        for q in &mut p.pieces { q.partie = ferme; }
        b.suit(p);
        Ok(b)
    }

    fn environnement(&mut self, e: &str, st: Style) -> Res<(Classe, Boite, bool)> {
        let (g, d) = match e {
            "pmatrix" => ("(", ")"), "bmatrix" => ("[", "]"), "Bmatrix" => ("\\{", "\\}"), "vmatrix" => ("|", "|"), "Vmatrix" => ("\\|", "\\|"),
            "cases" | "dcases" => ("\\{", "."), "rcases" => (".", "\\}"),
            "matrix" | "array" | "aligned" | "align" | "split" | "gathered" | "gather" | "smallmatrix" | "alignedat" | "alignat" | "multline" | "eqnarray" | "equation" | "displaymath" | "math" | "subarray" | "tabular" | "flalign" => ("", ""),
            "center" | "flushleft" => ("", ""),
            _ => return Err(format!("environnement « {e} » non pris en charge")),
        };
        let partie = self.partie.get();
        let (b, _) = self.tableau(e, st)?;
        if g.is_empty() { return Ok((Ord, b, false)); }
        Ok((Interne, self.encadre(g, d, b, st.k(), partie, self.partie.get())?, false))
    }

    /// Lit les cases d'un tableau jusqu'à `\end{…}` ou la fin, puis les range.
    fn tableau(&mut self, e: &str, st: Style) -> Res<(Boite, usize)> {
        let texte = e == "tabular";
        let menu = matches!(e, "subarray" | "smallmatrix");
        if e == "alignat" || e == "alignedat" { self.brut()?; }
        let colonnes: Vec<char> = if matches!(e, "array" | "tabular" | "subarray") && (e != "subarray" || self.voir() == Some('{')) { modele(self.brut()?) } else if e == "eqnarray" { vec!['r', 'c', 'l'] } else { Vec::new() };
        let aligne = matches!(e, "aligned" | "align" | "split" | "alignedat" | "alignat" | "flalign");
        let sc = if menu { Style(st.0.max(4)) } else if aligne || matches!(e, "gathered" | "gather" | "dcases" | "multline" | "eqnarray" | "equation" | "displaymath") { Style::D } else if st.petit() { st } else { Style::T };
        let k = st.k();
        let (etire, jot) = (if e.ends_with("cases") { 1.2 } else if menu { 0.5 } else { 1.0 }, if aligne || e.starts_with("gather") || matches!(e, "multline" | "eqnarray") { 0.3 } else { 0.0 });
        let etire = if menu && !st.petit() { etire } else if menu { etire / 0.7 } else { etire };
        // Traits qui ne couvrent que quelques colonnes, et cases qui en couvrent plusieurs.
        let (mut courts, mut larges): (Vec<(usize, usize, usize)>, Vec<(usize, usize, usize, char)>) = (Vec::new(), Vec::new());
        let (mut lignes, mut ligne, mut traits): (Vec<Vec<Boite>>, Vec<Boite>, Vec<usize>) = (Vec::new(), Vec::new(), Vec::new());
        let mut plus: Vec<f64> = Vec::new();
        loop {
            self.blancs();
            if self.reste().starts_with("\\hline") { self.i += 6; traits.push(lignes.len()); continue; }
            if self.reste().starts_with("\\cline") { self.i += 6; let (a, b) = self.brut()?.split_once('-').and_then(|(a, b)| Some((a.trim().parse::<usize>().ok()?, b.trim().parse::<usize>().ok()?))).unwrap_or((1, 1)); courts.push((lignes.len(), a.max(1) - 1, b.max(1))); continue; }
            let (police, couleur) = (self.police, self.couleur.clone());
            if self.reste().starts_with("\\multicolumn") {
                self.i += 12;
                let n = self.brut()?.trim().parse::<usize>().unwrap_or(1).clamp(1, 40);
                let m = modele(self.brut()?).into_iter().find(|c| *c != '|').unwrap_or('c');
                let g = self.brut()?;
                let b = if texte { self.prose(g, Police::Droit, 1.0)? } else { self.sous(g, police)?.liste(sc, Fin::Tout)? };
                larges.push((lignes.len(), ligne.len(), n, m));
                ligne.push(b);
                for _ in 1..n { ligne.push(Boite::default()); }
                self.blancs();
            } else {
                let c = if texte { self.cellule()? } else { self.liste(sc, Fin::Case(aligne && ligne.len() % 2 == 1))? };
                ligne.push(c);
            }
            (self.police, self.couleur) = (police, couleur);
            let r = self.reste();
            if r.starts_with('&') { self.i += 1; continue; }
            if r.starts_with("\\hline") || r.starts_with("\\cline") { ligne.pop(); continue; }
            if let Some(n) = [("\\\\", 2), ("\\cr", 3)].iter().find(|x| r.starts_with(x.0)).map(|x| x.1) {
                self.i += n;
                plus.push(self.option().map_or(0.0, dimension));
                lignes.push(std::mem::take(&mut ligne));
                continue;
            }
            if r.starts_with("\\end") { self.i += 4; self.brut()?; }
            break;
        }
        if ligne.iter().any(|c| c.w > 0.0) { lignes.push(ligne); }
        let nc = lignes.iter().map(Vec::len).max().unwrap_or(0);
        if nc > 40 || lignes.len() > 60 { return Err("tableau trop grand".into()); }
        let commune = |i: usize, j: usize| larges.iter().find(|x| x.0 == i && x.1 == j).copied();
        let mut larg: Vec<f64> = (0..nc).map(|j| lignes.iter().enumerate().filter(|(i, _)| commune(*i, j).is_none()).filter_map(|(_, l)| l.get(j)).fold(0.0, |m: f64, c| m.max(c.w))).collect();
        let col = if e == "smallmatrix" { 0.14 } else { 0.5 } * k;
        // Une case commune plus large que ses colonnes les écarte.
        for (i, j, n, _) in &larges { let w = lignes[*i][*j].w - 2.0 * col * (*n as f64 - 1.0); let ici: f64 = larg[*j..(j + n).min(nc)].iter().sum(); if w > ici { for x in &mut larg[*j..(j + n).min(nc)] { *x += (w - ici) / *n as f64; } } }
        // Bord gauche de chaque colonne.
        let cote = matches!(e, "array" | "tabular");
        let mut x = if cote { col } else { 0.0 };
        let mut gauche = Vec::new();
        for (j, w) in larg.iter().enumerate() {
            if j > 0 { x += if aligne { if j % 2 == 0 { 1.0 } else { 0.0 } } else if e.ends_with("cases") { 1.0 } else { 2.0 * col }; }
            gauche.push(x);
            x += w;
        }
        if e == "multline" && lignes.len() > 1 { let w = larg[0] + 2.0 * k; larg[0] = w; x = w; }
        let largeur = x + if cote { col } else { 0.0 };
        let pas = 1.2 * etire * k;
        let mut y = 0.0;
        let mut b = Boite::default();
        let mut bases = Vec::new();
        for (i, l) in lignes.iter().enumerate() {
            let h = l.iter().fold(0.7 * pas, |m, c| m.max(c.h));
            let d = l.iter().fold(0.3 * pas, |m, c| m.max(c.d)) + if i + 1 < lignes.len() { jot } else { 0.0 } + plus.get(i).copied().unwrap_or(0.0);
            bases.push((y + h, y));
            y += h + d;
        }
        let haut = y / 2.0 + AXE * k;
        let modele: Vec<char> = colonnes.iter().copied().filter(|c| *c != '|').collect();
        let derniere = lignes.len().max(1) - 1;
        for (i, (l, (base, _))) in lignes.into_iter().zip(&bases).enumerate() {
            for (j, c) in l.into_iter().enumerate() {
                if let Some((_, _, n, m)) = commune(i, j) { let z = (j + n - 1).min(nc - 1); let reste = gauche[z] + larg[z] - gauche[j] - c.w; b.pose(c, gauche[j] + reste * match m { 'l' => 0.0, 'r' => 1.0, _ => 0.5 }, haut - base); continue; }
                let reste = larg[j] - c.w;
                if e == "multline" { b.pose(c, reste * if i == 0 { 0.0 } else if i == derniere { 1.0 } else { 0.5 }, haut - base); continue; }
                let part = if aligne { if j % 2 == 0 { 1.0 } else { 0.0 } } else if e.ends_with("cases") { 0.0 } else { match modele.get(j) { Some('l') => 0.0, Some('r') => 1.0, _ => 0.5 } };
                b.pose(c, gauche[j] + reste * part, haut - base);
            }
        }
        for t in traits { let p = self.dessin(Forme::Regle(largeur, 0.04), 0.0, haut - bases.get(t).map_or(y, |b| b.1) - 0.02); b.pieces.push(p); }
        for (t, j, z) in courts { let z = z.min(nc).max(j + 1); if j >= nc { continue; } let (x0, x1) = ((gauche[j] - col).max(0.0), (gauche[z - 1] + larg[z - 1] + col).min(largeur)); let p = self.dessin(Forme::Regle(x1 - x0, 0.04), x0, haut - bases.get(t).map_or(y, |b| b.1) - 0.02); b.pieces.push(p); }
        let mut j = 0;
        for c in colonnes {
            if c != '|' { j += 1; continue; }
            let xx = if j == 0 { 0.0 } else if j >= nc { largeur - 0.04 } else { gauche[j] - col - 0.02 };
            // Le trait s'interrompt là où une case couvre plusieurs colonnes.
            let mut d = 0;
            for i in 0..=bases.len() {
                if i < bases.len() && !larges.iter().any(|(l, a, n, _)| *l == i && *a < j && j < a + n) { continue; }
                if i > d { let (h, bas) = (bases[d].1, bases.get(i).map_or(y, |b| b.1)); let p = self.dessin(Forme::Regle(0.04, bas - h), xx, haut - bas); b.pieces.push(p); }
                d = i + 1;
            }
        }
        (b.w, b.h, b.d) = (largeur, haut, y - haut);
        Ok((b, nc))
    }
}

/// Position d'un `\\over` ou d'un `\\choose` hors de toute accolade.
fn barre(s: &str) -> Option<(usize, &'static str)> {
    let mut p = 0;
    for (i, c) in s.char_indices() {
        match c {
            '{' => p += 1, '}' => p -= 1,
            '\\' if p == 0 => if let Some(n) = ["\\over", "\\choose"].into_iter().find(|n| s[i..].starts_with(n) && !s[i + n.len()..].starts_with(|c: char| c.is_ascii_alphabetic())) { return Some((i, n)); },
            _ => {}
        }
    }
    None
}
/// Colonnes d'un tableau : « @{…} » et « p{…} » ne gardent que leur place, « *{3}{c} » se répète.
fn modele(s: &str) -> Vec<char> {
    let (c, mut r, mut i) = (s.chars().collect::<Vec<_>>(), Vec::new(), 0);
    let saute = |i: &mut usize| -> String { while c.get(*i) == Some(&' ') { *i += 1; } let d = *i; let mut p = 0; while *i < c.len() { if c[*i] == '{' { p += 1; } if c[*i] == '}' { p -= 1; } *i += 1; if p == 0 { break; } } c[d..*i].iter().filter(|x| !matches!(x, '{' | '}')).collect() };
    while i < c.len() {
        match c[i] {
            'l' | 'c' | 'r' | '|' => { r.push(c[i]); i += 1; }
            '@' | '!' | '>' | '<' => { i += 1; saute(&mut i); }
            'p' | 'm' | 'b' => { i += 1; saute(&mut i); r.push('l'); }
            '*' => { i += 1; let n: usize = saute(&mut i).trim().parse().unwrap_or(1); let m = saute(&mut i); for _ in 0..n.min(40) { r.extend(m.chars().filter(|x| "lcr|".contains(*x))); } }
            _ => i += 1,
        }
    }
    r
}

fn mise(mut b: Boite, k: f64) -> Boite {
    if (k - 1.0).abs() < 1e-12 { return b; }
    for p in &mut b.pieces { p.x *= k; p.y *= k; p.k *= k; }
    Boite { w: b.w * k, h: b.h * k, d: b.d * k, italique: b.italique * k, biais: b.biais * k, ..b }
}

fn souligne(mut b: Boite, e: f64) -> Boite {
    let y = -b.d - 4.0 * e;
    b.pieces.push(Piece { forme: Forme::Regle(b.w, e), x: 0.0, y, k: 1.0, partie: 0, couleur: None });
    b.d += 5.0 * e;
    b
}

/// Flèche longue : le signe court, étiré par un trait.
fn longue(c: u32, k: f64) -> Boite {
    // La police a ces flèches d'un seul tenant : aucun raccord.
    let entiere = match c { 0x2190 => 0x27f5, 0x2192 => 0x27f6, 0x2194 => 0x27f7, 0x21d0 => 0x27f8, 0x21d2 => 0x27f9, 0x21d4 => 0x27fa, 0x21a6 => 0x27fc, _ => 0 };
    if let Some(b) = signe(MAIN, entiere, k) { return b; }
    let u = signe(MAIN, c, k).unwrap_or_default();
    let mut b = Boite::default();
    let double = matches!(c, 0x21d2 | 0x21d0 | 0x21d4);
    let gauche = matches!(c, 0x2190 | 0x21d0);
    let plus = if double { 0.62 } else { 0.638 } * k;
    let w = u.w;
    let ys: &[f64] = if double { &[0.133, 0.327] } else { &[0.23] };
    // Une flèche à deux pointes réunit une flèche à gauche et une flèche à droite.
    if let Some((a, z)) = match c { 0x2194 => Some((0x2190, 0x2192)), 0x21d4 => Some((0x21d0, 0x21d2)), _ => None } {
        b.pose(signe(MAIN, z, k).unwrap_or_default(), plus, 0.0);
        b.pose(signe(MAIN, a, k).unwrap_or_default(), 0.0, 0.0);
        b.w = w + plus;
        return b;
    }
    b.pose(u, if gauche { 0.0 } else { plus }, 0.0);
    for y in ys { b.pieces.push(Piece { forme: Forme::Regle(plus + 0.2 * k, 0.04 * k), x: if gauche { w - 0.2 * k } else { 0.1 * k }, y: y * k, k: 1.0, partie: 0, couleur: None }); }
    b.w = w + plus;
    b
}

/// Bornes placées au-dessus et au-dessous d'un grand opérateur.
fn bornes(base: Boite, sup: Option<Boite>, sub: Option<Boite>, k: f64) -> Boite {
    let penche = if base.seul { base.italique } else { 0.0 };
    let lb = base.w - penche;
    let demi = [lb / 2.0, sup.as_ref().map_or(0.0, |b| b.w / 2.0 - penche / 2.0), sub.as_ref().map_or(0.0, |b| b.w / 2.0 + penche / 2.0)].into_iter().fold(0.0, f64::max);
    let droite = [lb / 2.0 + penche, sup.as_ref().map_or(0.0, |b| b.w / 2.0 + penche / 2.0), sub.as_ref().map_or(0.0, |b| b.w / 2.0 - penche / 2.0)].into_iter().fold(0.0, f64::max);
    let (h, d) = (base.h, base.d);
    let mut b = Boite::default();
    b.pose(base, demi - lb / 2.0, 0.0);
    if let Some(p) = sup {
        let y = h + (0.111 * k).max(0.2 * k - p.d) + p.d;
        let haut = y + p.h + 0.1 * k;
        let x = demi - p.w / 2.0 + penche / 2.0;
        b.pose(p, x, y);
        b.h = haut;
    }
    if let Some(p) = sub {
        let y = d + (0.166 * k).max(0.6 * k - p.h) + p.h;
        let bas = y + p.d + 0.1 * k;
        let x = demi - p.w / 2.0 - penche / 2.0;
        b.pose(p, x, -y);
        b.d = bas;
    }
    b.w = demi + droite;
    b
}

/// Délimiteur assez grand pour `haut`, centré sur l'axe.
fn delimiteur(s: &str, haut: f64, k: f64) -> Res<Boite> {
    let c = match s.trim_start_matches('\\') {
        "." | "" => return Ok(Boite { w: 0.12 * k, ..Boite::default() }),
        "(" | "lparen" => '(', ")" | "rparen" => ')', "[" | "lbrack" => '[', "]" | "rbrack" => ']',
        "{" | "lbrace" => '{', "}" | "rbrace" => '}', "langle" | "<" => '⟨', "rangle" | ">" => '⟩',
        "vert" | "lvert" | "rvert" => '∣', "Vert" | "lVert" | "rVert" => '∥', "|" => if s.starts_with('\\') { '∥' } else { '∣' },
        "lfloor" => '⌊', "rfloor" => '⌋', "lceil" => '⌈', "rceil" => '⌉', "/" => '/', "backslash" => '\\', "lgroup" => '⟮', "rgroup" => '⟯', "lmoustache" => '⎰', "rmoustache" => '⎱', "uparrow" => '↑', "downarrow" => '↓', "updownarrow" => '↕', "Uparrow" => '⇑', "Downarrow" => '⇓', "Updownarrow" => '⇕',
        _ => return Err(format!("délimiteur « {s} » inconnu")),
    } as u32;
    let droit = matches!(char::from_u32(c), Some('∣' | '∥'));
    let essais = [(MAIN, k), (MAIN, 1.0), (GRANDE + 1, 1.0), (GRANDE + 2, 1.0), (GRANDE + 3, 1.0), (GRANDE + 4, 1.0)];
    let mut dernier = None;
    for (f, t) in essais {
        if droit && f != MAIN { break; }
        let Some(b) = signe(f, c, t) else { continue };
        let assez = b.haut() >= haut;
        dernier = Some((b, f, t));
        if assez { break; }
    }
    let (mut b, _, _) = dernier.ok_or("délimiteur absent des polices")?;
    b.w -= b.italique;
    let etire = if b.haut() < haut { haut / b.haut() } else { 1.0 };
    let y = AXE * k - etire * (b.h - b.d) / 2.0;
    for p in &mut b.pieces { p.y = y; if let Forme::Signe(_, _, e) = &mut p.forme { *e = etire; } }
    let demi = etire * b.haut() / 2.0;
    (b.h, b.d, b.italique, b.seul) = (demi + AXE * k, demi - AXE * k, 0.0, false);
    Ok(b)
}

fn dimension(s: &str) -> f64 {
    let s = s.trim();
    let n = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    let v: f64 = s[..n].trim().parse().unwrap_or(0.0);
    v * match &s[n..] { "pt" => 0.1, "mm" => 0.2845, "cm" => 2.845, "ex" => 0.431, "mu" => 1.0 / 18.0, _ => 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn nombre(s: &str) -> usize { formule(s).unwrap_or_else(|e| panic!("{s} : {e}")).pieces.len() }

    #[test]
    fn les_formules_du_programme_se_composent() {
        assert_eq!(nombre("x"), 1);
        assert_eq!(nombre(r"\frac{23}{49}"), 5);
        assert_eq!(nombre(r"\sqrt{x^2+1}"), 6);
        for s in [r"f'(x)=\lim_{h\to 0}\dfrac{f(x+h)-f(x)}{h}", r"\sum_{k=1}^{n}k=\frac{n(n+1)}{2}", r"\int_0^1 e^{-t^2}\,dt", r"\binom{6}{2}=15",
            r"\overrightarrow{AB}\cdot\vec{u}=0", r"\left(\frac{a}{b}\right)^{2}", r"\begin{pmatrix}1&2\\3&4\end{pmatrix}", r"\begin{cases}x+y=1\\x-y=3\end{cases}",
            r"P_B(A)=\frac{P(A\cap B)}{P(B)}", r"z=\overline{a+ib}", r"\text{événement à préciser, ça}", r"a\neq b,\ x\notin\mathbb{R}", r"3{,}14\leqslant x", r"|z|=\sqrt[3]{8}",
            r"A&=1\\ &=2", r"\underbrace{1+\dots+1}_{n}", r"\boxed{x=2}", r"\ln x\implies\exp", r"\widehat{ABC}=90^\circ"] { assert!(nombre(s) > 0); }
    }

    #[test]
    fn les_erreurs_se_disent() {
        for (s, m) in [(r"\frac{1}{2", "accolade"), (r"\foo", "\\foo"), ("a}", "de trop"), (r"\left(x", "\\right"), ("x^2^3", "exposants"), ("猫", "polices")] {
            assert!(formule(s).unwrap_err().contains(m), "{s}");
        }
    }

    #[test]
    fn les_morceaux_gardent_leur_numero_sans_changer_l_espacement() {
        let a = formule("a+b=c").unwrap();
        let b = formule(&["a", "+", "b", "=c"].join(&COUPE.to_string())).unwrap();
        assert!((a.w - b.w).abs() < 1e-12);
        assert_eq!(b.pieces.iter().map(|p| p.partie).collect::<Vec<_>>(), [0, 1, 2, 3, 3]);
    }
}
