//! Taille d'une formule sans navigateur : largeur, hauteur et profondeur en cadratins (em).
//!
//! Le moteur relit le TeX comme KaTeX le compose (styles, espaces entre classes de signes,
//! fractions, racines, délimiteurs, tableaux) avec les métriques des mêmes polices
//! (`metriques.rs`). La page sort ainsi de Rust avec ses tailles déjà choisies : la feuille de
//! style n'a plus qu'à les appliquer, et le navigateur ne mesure rien.

use std::fmt::Write;

use crate::metriques::{COMMANDES, P0, P1, P2, P3, P4};

/// Boîte d'une formule, en em de la formule elle-même.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Boite {
    pub w: f32,
    pub h: f32,
    pub d: f32,
}

impl Boite {
    pub fn haut(&self) -> f32 {
        self.h + self.d
    }
    fn a_cote(&mut self, b: Boite) {
        self.w += b.w;
        self.h = self.h.max(b.h);
        self.d = self.d.max(b.d);
    }
    fn fois(self, k: f32) -> Boite {
        Boite { w: self.w * k, h: self.h * k, d: self.d * k }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Classe {
    Ord,
    Op,
    Bin,
    Rel,
    Ouvre,
    Ferme,
    Ponct,
    Interne,
}
use Classe::{Bin, Ferme, Interne, Op, Ord, Ouvre, Ponct, Rel};

const CLASSES: [Classe; 8] = [Ord, Op, Bin, Rel, Ouvre, Ferme, Ponct, Interne];

/// Style TeX : grand (D), texte (T), indice (S), indice d'indice (SS).
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Style {
    D,
    T,
    S,
    Ss,
}

impl Style {
    fn taille(self) -> f32 {
        match self {
            Style::D | Style::T => 1.0,
            Style::S => 0.7,
            Style::Ss => 0.5,
        }
    }
    fn exposant(self) -> Style {
        if self <= Style::T { Style::S } else { Style::Ss }
    }
    fn fraction(self) -> Style {
        match self {
            Style::D => Style::T,
            Style::T => Style::S,
            _ => Style::Ss,
        }
    }
}

type Table = &'static [(u16, i16, i16, i16, i16)];
const M: f32 = 0.001;

fn signe(t: Table, c: char) -> Option<(Boite, f32)> {
    let k = u16::try_from(c as u32).ok()?;
    let i = t.binary_search_by_key(&k, |e| e.0).ok()?;
    let (_, w, h, d, it) = t[i];
    Some((Boite { w: f32::from(w) * M, h: f32::from(h) * M, d: f32::from(d) * M }, f32::from(it) * M))
}

/// Lettre sans accent, pour les textes français.
fn sans_accent(c: char) -> char {
    match c {
        'à' | 'â' | 'ä' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' => 'i',
        'ô' | 'ö' => 'o',
        'ù' | 'û' | 'ü' => 'u',
        'ç' => 'c',
        'É' | 'È' | 'Ê' => 'E',
        'À' | 'Â' => 'A',
        '’' => '\'',
        _ => c,
    }
}

/// Largeur d'un texte courant (droit), en em. Les fiches sont composées dans la même famille.
pub fn largeur_texte(s: &str) -> f32 {
    s.chars()
        .map(|c| match c {
            '\u{a0}' | '\u{202f}' | ' ' => 0.333,
            _ => signe(P0, sans_accent(c)).map_or(0.55, |(b, _)| b.w),
        })
        .sum()
}

/// Boîte d'une formule : `grand` compose en `\displaystyle`. `trou` donne la largeur d'un
/// `\blank[…]{réponse}` à partir de son identifiant et de sa réponse.
pub fn mesure(tex: &str, grand: bool, trou: &dyn Fn(&str, &str) -> Option<Boite>) -> Boite {
    let (tex, _) = crate::normalize::expand(&proteger_trous(&crate::latex::moderniser(tex)), 6);
    let mut l = Lecteur { s: &tex, i: 0, trou, police: Police::Math };
    l.liste(if grand { Style::D } else { Style::T }, Fin::Tout)
}

/// Boîte d'une formule sans trou.
pub fn mesure_simple(tex: &str, grand: bool) -> Boite {
    mesure(tex, grand, &|_, _| None)
}

/// `\blank` est aussi une macro KaTeX : on la renomme pour que l'expansion la laisse passer.
fn proteger_trous(tex: &str) -> String {
    tex.replace("\\blank", "\\TROU")
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Police {
    Math,
    Droit,
    Gras,
    Double,
    Ronde,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Fin {
    Tout,
    Accolade,
    Droite,
    Case,
}

struct Lecteur<'a> {
    s: &'a str,
    i: usize,
    trou: &'a dyn Fn(&str, &str) -> Option<Boite>,
    police: Police,
}

/// Espace entre deux atomes voisins, en em (`serre` : en indice, seuls les espaces fins restent).
fn espace(a: Classe, b: Classe, serre: bool) -> f32 {
    const FIN: f32 = 0.16667;
    const MOYEN: f32 = 0.22222;
    const LARGE: f32 = 0.27778;
    let x = match (a, b) {
        (Ord | Ferme, Op) | (Op, Ord | Op) => return FIN,
        (Ord | Ferme, Bin) | (Bin, Ord | Op | Ouvre | Interne) | (Interne, Bin) => MOYEN,
        (Ord | Op | Ferme | Interne, Rel) | (Rel, Ord | Op | Ouvre | Interne) => LARGE,
        (Ord | Op | Ferme, Interne) | (Interne, Ord | Ouvre | Ponct | Interne) => FIN,
        (Interne, Op) => return FIN,
        (Ponct, _) => FIN,
        _ => 0.0,
    };
    if serre { 0.0 } else { x }
}

/// Chasse d'un délimiteur extensible assez grand pour couvrir `haut`.
fn delimiteur(d: &str, haut: f32) -> f32 {
    let t = match d {
        "." | "" => return 0.12,
        "(" | ")" => [0.389, 0.458, 0.597, 0.736, 0.792, 0.875],
        "[" | "]" | "\\lbrack" | "\\rbrack" => [0.278, 0.417, 0.472, 0.528, 0.583, 0.667],
        "\\{" | "\\}" | "\\lbrace" | "\\rbrace" => [0.5, 0.583, 0.667, 0.75, 0.806, 0.889],
        "|" | "\\vert" | "\\lvert" | "\\rvert" => [0.278, 0.333, 0.333, 0.333, 0.333, 0.333],
        "\\|" | "\\Vert" | "\\lVert" | "\\rVert" => [0.5, 0.556, 0.556, 0.556, 0.556, 0.556],
        "\\langle" | "\\rangle" | "<" | ">" => [0.389, 0.472, 0.611, 0.75, 0.806, 0.806],
        _ => [0.444, 0.472, 0.528, 0.583, 0.639, 0.667],
    };
    let k = [1.0, 1.2, 1.8, 2.4, 3.0].iter().position(|m| haut <= *m + 0.001).unwrap_or(5);
    t[k]
}

impl<'a> Lecteur<'a> {
    fn reste(&self) -> &'a str {
        &self.s[self.i..]
    }
    fn voir(&self) -> Option<char> {
        self.reste().chars().next()
    }
    fn blancs(&mut self) {
        while let Some(c) = self.voir().filter(|c| c.is_whitespace()) {
            self.i += c.len_utf8();
        }
    }
    /// Commande `\nom` (ou `\,`) à la position courante.
    fn commande(&mut self) -> &'a str {
        let r = &self.reste()[1..];
        let n = r.bytes().take_while(u8::is_ascii_alphabetic).count();
        let n = if n == 0 { r.chars().next().map_or(0, char::len_utf8) } else { n };
        self.i += 1 + n;
        &r[..n]
    }
    /// Groupe `{…}` brut, ou signe seul.
    /// Longueur avec ou sans accolades : `{1em}`, `1mu`, `-.5em`.
    fn dimension(&mut self) -> &'a str {
        self.blancs();
        let r = self.reste();
        if r.starts_with('{') {
            return self.brut();
        }
        let n = r.bytes().take_while(|c| c.is_ascii_digit() || b"+-. ".contains(c)).count();
        let n = n + r.as_bytes()[n..].iter().take(2).take_while(|c| c.is_ascii_alphabetic()).count();
        self.i += n;
        &r[..n]
    }

    fn brut(&mut self) -> &'a str {
        self.blancs();
        let r = self.reste();
        match r.chars().next() {
            Some('{') => {
                let b = r.as_bytes();
                let (mut p, mut k) = (0i32, 0usize);
                while k < b.len() {
                    match b[k] {
                        b'\\' => k += 1,
                        b'{' => p += 1,
                        b'}' => {
                            p -= 1;
                            if p == 0 {
                                break;
                            }
                        }
                        _ => {}
                    }
                    k += 1;
                }
                let fin = k.min(b.len());
                self.i += (fin + 1).min(b.len());
                &r[1..fin.max(1)]
            }
            Some('\\') => {
                let d = self.i;
                self.commande();
                &self.s[d..self.i]
            }
            Some(c) => {
                self.i += c.len_utf8();
                &r[..c.len_utf8()]
            }
            None => "",
        }
    }
    /// Argument facultatif `[…]`.
    fn option(&mut self) -> Option<&'a str> {
        self.blancs();
        let r = self.reste();
        if !r.starts_with('[') {
            return None;
        }
        let fin = r.find(']')?;
        self.i += fin + 1;
        Some(&r[1..fin])
    }
    fn sous(&self, tex: &str, st: Style) -> Boite {
        self.sous_police(tex, st, self.police)
    }
    fn sous_police(&self, tex: &str, st: Style, police: Police) -> Boite {
        Lecteur { s: tex, i: 0, trou: self.trou, police }.liste(st, Fin::Tout)
    }
    fn arg(&mut self, st: Style) -> Boite {
        let g = self.brut();
        self.sous(g, st)
    }

    /// Suite d'atomes, en em de la taille normale (`st` règle l'échelle des signes).
    fn liste(&mut self, st0: Style, fin: Fin) -> Boite {
        let mut st = st0;
        let mut out = Boite::default();
        let mut prec: Option<Classe> = None;
        let mut taille = 1.0f32;
        loop {
            self.blancs();
            let Some(c) = self.voir() else { break };
            if c == '}' && fin == Fin::Accolade {
                break;
            }
            if fin == Fin::Case && (c == '&' || self.reste().starts_with("\\\\") || self.reste().starts_with("\\end")) {
                break;
            }
            if fin == Fin::Droite && self.reste().starts_with("\\right") && !self.reste()[6..].starts_with(|c: char| c.is_ascii_alphabetic()) {
                break;
            }
            let k = st.taille() * taille;
            // Commandes sans boîte : styles, tailles, espaces.
            if c == '\\' {
                let d = self.i;
                let nom = self.commande();
                let vide = match nom {
                    "displaystyle" => { st = Style::D; true }
                    "textstyle" => { st = Style::T; true }
                    "scriptstyle" => { st = Style::S; true }
                    "scriptscriptstyle" => { st = Style::Ss; true }
                    "large" => { taille = 1.2; true }
                    "Large" => { taille = 1.44; true }
                    "LARGE" => { taille = 1.728; true }
                    "small" => { taille = 0.9; true }
                    "footnotesize" => { taille = 0.8; true }
                    "normalsize" => { taille = 1.0; true }
                    "limits" | "nolimits" | "nobreak" | "allowbreak" | "hline" | "relax" => true,
                    "," | "thinspace" => { out.w += 0.16667 * k; true }
                    ":" | ">" | "medspace" => { out.w += 0.22222 * k; true }
                    ";" | "thickspace" => { out.w += 0.27778 * k; true }
                    "!" => { out.w -= 0.16667 * k; true }
                    " " => { out.w += 0.25 * k; true }
                    "quad" => { out.w += k; true }
                    "qquad" => { out.w += 2.0 * k; true }
                    "hspace" | "mspace" | "kern" | "mskip" | "mkern" | "hskip" => { let g = self.dimension(); out.w += longueur(g) * k; true }
                    "color" => { self.brut(); true }
                    "arraystretch" => true,
                    _ => false,
                };
                if vide {
                    continue;
                }
                self.i = d;
            } else if c == '~' {
                self.i += 1;
                out.w += 0.25 * k;
                continue;
            } else if c == '&' {
                self.i += 1;
                continue;
            }
            let avant = self.i;
            let (mut classe, mut b, limites) = self.atome(st);
            if self.i == avant {
                // Signe illisible : on avance toujours.
                self.i += c.len_utf8();
                continue;
            }
            b = self.scripts(b, st, limites);
            // Un opérateur binaire sans opérande est un simple signe.
            if classe == Bin && matches!(prec, None | Some(Bin | Op | Rel | Ouvre | Ponct)) {
                classe = Ord;
            }
            if let Some(p) = prec {
                out.w += espace(p, classe, st >= Style::S) * k;
            }
            out.a_cote(b.fois(taille));
            prec = Some(classe);
        }
        out
    }

    /// Indices et exposants qui suivent un atome.
    fn scripts(&mut self, base: Boite, st: Style, limites: bool) -> Boite {
        let (mut sup, mut sub): (Option<Boite>, Option<Boite>) = (None, None);
        let mut force = false;
        loop {
            self.blancs();
            if self.reste().starts_with("\\limits") {
                self.i += 7;
                force = true;
                continue;
            }
            match self.voir() {
                Some('^') => {
                    self.i += 1;
                    sup = Some(self.arg(st.exposant()));
                }
                Some('_') => {
                    self.i += 1;
                    sub = Some(self.arg(st.exposant()));
                }
                Some('\'') => {
                    let n = self.reste().bytes().take_while(|b| *b == b'\'').count();
                    self.i += n;
                    let p = Boite { w: 0.275 * n as f32 / 0.7 * st.exposant().taille(), h: 0.56 * st.exposant().taille(), d: 0.0 };
                    let mut q = sup.unwrap_or_default();
                    q.a_cote(p);
                    sup = Some(q);
                }
                _ => break,
            }
        }
        if sup.is_none() && sub.is_none() {
            return base;
        }
        let mut b = base;
        let k = st.taille();
        if force || (limites && st == Style::D) {
            for (x, dessus) in [(sup, true), (sub, false)] {
                if let Some(x) = x {
                    b.w = b.w.max(x.w);
                    if dessus { b.h += x.haut() + 0.2 } else { b.d += x.haut() + 0.27 }
                }
            }
            return b;
        }
        b.w += sup.unwrap_or_default().w.max(sub.unwrap_or_default().w) + 0.05 * k;
        if let Some(x) = sup {
            let monte = (0.413 * k).max(base.h - 0.386 * k * 0.7).max(x.d + 0.108 * k);
            b.h = b.h.max(monte + x.h);
        }
        if let Some(x) = sub {
            let baisse = (0.15 * k).max(base.d + 0.05 * k).max(x.h - 0.345 * k);
            b.d = b.d.max(baisse + x.d);
        }
        b
    }

    fn lettre(&self, c: char, st: Style) -> (Classe, Boite) {
        let k = st.taille();
        let table = match self.police {
            Police::Droit => P0,
            Police::Gras => P3,
            Police::Double => P2,
            Police::Ronde => P4,
            Police::Math => if c.is_ascii_alphabetic() { P1 } else { P0 },
        };
        let c2 = match c {
            '-' if self.police == Police::Math => '\u{2212}',
            '*' if self.police == Police::Math => '\u{2217}',
            '\u{2019}' => '\'',
            _ => sans_accent(c),
        };
        let (mut b, it) = signe(table, c2).or_else(|| signe(P0, c2)).or_else(|| signe(P2, c2)).unwrap_or((Boite { w: 0.6, h: 0.7, d: 0.0 }, 0.0));
        b.w += it;
        let classe = if self.police == Police::Math {
            match c {
                '+' | '-' | '*' => Bin,
                '=' | '<' | '>' | ':' => Rel,
                '(' | '[' => Ouvre,
                ')' | ']' | '!' | '?' => Ferme,
                ',' | ';' => Ponct,
                _ => Ord,
            }
        } else {
            Ord
        };
        (classe, b.fois(k))
    }

    /// Un atome : sa classe, sa boîte, et s'il prend ses bornes dessous et dessus.
    fn atome(&mut self, st: Style) -> (Classe, Boite, bool) {
        let k = st.taille();
        let Some(c) = self.voir() else { return (Ord, Boite::default(), false) };
        if c == '{' {
            let b = self.arg(st);
            return (Ord, b, false);
        }
        if c != '\\' {
            self.i += c.len_utf8();
            if matches!(c, '}' | '$') {
                return (Ord, Boite::default(), false);
            }
            let (cl, b) = self.lettre(c, st);
            return (cl, b, false);
        }
        let nom = self.commande();
        let regle = 0.04;
        match nom {
            "TROU" => {
                let id = self.option().unwrap_or("");
                let rep = self.brut();
                let b = (self.trou)(id, &rep.replace("\\TROU", "\\blank")).unwrap_or_else(|| self.sous(rep, st));
                (Ord, b, false)
            }
            "frac" | "dfrac" | "tfrac" | "cfrac" | "binom" | "dbinom" | "tbinom" => {
                let s = if nom.starts_with('d') || nom == "cfrac" { Style::D } else if nom.starts_with('t') { Style::T } else { st };
                let (n, d) = (self.arg(s.fraction()), self.arg(s.fraction()));
                let e = s.taille();
                let axe = 0.25 * e;
                let grand = s == Style::D;
                let jeu = if grand { 3.0 * regle } else { regle };
                let monte = (if grand { 0.677 } else { 0.394 } * e).max(n.d + axe + regle / 2.0 + jeu);
                let baisse = (if grand { 0.686 } else { 0.345 } * e).max(d.h - axe + regle / 2.0 + jeu);
                let mut b = Boite { w: n.w.max(d.w) + 0.24, h: monte + n.h, d: baisse + d.d };
                if nom.ends_with("binom") {
                    b.w += 2.0 * delimiteur("(", if grand { 2.4 } else { 1.0 }) - 0.24;
                }
                (Ord, b, false)
            }
            "sqrt" => {
                let indice = self.option().map_or(0.0, |o| (self.sous(o, Style::Ss).w - 0.35).max(0.0));
                let x = self.arg(st);
                let phi = if st == Style::D { 0.431 * k } else { regle };
                let vide = regle + phi / 4.0;
                let haut = x.haut() + vide + regle;
                let signe = if haut <= 1.0 * k.max(0.7) { 0.833 * k } else { 1.0 * k.max(0.7) };
                let total = [1.0, 1.2, 1.8, 2.4, 3.0].iter().copied().find(|m| haut <= *m).unwrap_or(haut);
                let jeu = (vide + (total - haut) / 2.0).min(vide + 0.3);
                (Ord, Boite { w: x.w + signe + indice, h: x.h + jeu + regle + 0.04, d: (total - x.h - jeu).clamp(x.d, x.d + 0.35) }, false)
            }
            "left" => {
                let g = self.brut();
                let x = self.liste(st, Fin::Droite);
                let dr = if self.reste().starts_with("\\right") {
                    self.i += 6;
                    self.brut()
                } else {
                    "."
                };
                let axe = 0.25 * k;
                let moitie = (x.h - axe).max(x.d + axe);
                let haut = (moitie * 1.802).max(2.0 * moitie - 0.5);
                let w = x.w + delimiteur(g, haut) * k.max(0.7) + delimiteur(dr, haut) * k.max(0.7);
                let bord = haut.max(1.0 * k) / 2.0;
                (Interne, Boite { w, h: x.h.max(bord + axe), d: x.d.max(bord - axe) }, false)
            }
            "middle" => {
                let g = self.brut();
                (Ord, Boite { w: delimiteur(g, 1.2), h: 0.85, d: 0.35 }, false)
            }
            "big" | "bigl" | "bigr" | "bigm" | "Big" | "Bigl" | "Bigr" | "bigg" | "biggl" | "biggr" | "Bigg" | "Biggl" | "Biggr" => {
                let g = self.brut();
                let n = match nom.trim_end_matches(['l', 'r', 'm']) { "big" => 1.2, "Big" => 1.8, "bigg" => 2.4, _ => 3.0 };
                let cl = if nom.ends_with('l') { Ouvre } else if nom.ends_with('r') { Ferme } else { Ord };
                (cl, Boite { w: delimiteur(g, n), h: n / 2.0 + 0.25, d: n / 2.0 - 0.25 }, false)
            }
            "text" | "textrm" | "textnormal" | "textbf" | "textit" | "emph" | "mbox" | "textsf" => {
                let g = self.brut();
                (Ord, self.texte(g, st, if nom == "textbf" { Police::Gras } else { Police::Droit }), false)
            }
            "mathrm" | "mathbf" | "boldsymbol" | "mathbb" | "mathcal" | "mathscr" | "mathsf" | "mathit" | "bm" | "operatorname" => {
                let p = match nom {
                    "mathbf" => Police::Gras,
                    "mathbb" => Police::Double,
                    "mathcal" | "mathscr" => Police::Ronde,
                    "mathit" | "boldsymbol" | "bm" => Police::Math,
                    _ => Police::Droit,
                };
                if self.reste().starts_with('*') {
                    self.i += 1;
                }
                let g = self.brut();
                (if nom == "operatorname" { Op } else { Ord }, self.sous_police(g, st, p), false)
            }
            "bar" | "hat" | "tilde" | "dot" | "ddot" | "vec" | "acute" | "grave" | "check" | "overline" | "widehat" | "widetilde" | "overrightarrow" | "overleftarrow" => {
                let mut b = self.arg(st);
                b.h += match nom {
                    "overline" => 0.2,
                    "overrightarrow" | "overleftarrow" => 0.522,
                    "vec" => 0.28,
                    _ => 0.2,
                } * k;
                if nom.starts_with("overright") || nom.starts_with("overleft") {
                    b.w = b.w.max(0.888 * k);
                }
                (Ord, b, false)
            }
            "underline" => {
                let mut b = self.arg(st);
                b.d += 0.2;
                (Ord, b, false)
            }
            "underbrace" | "overbrace" => {
                let mut b = self.arg(Style::D);
                b.w = b.w.max(1.6);
                if nom == "underbrace" { b.d += 0.65 } else { b.h += 0.65 }
                (Op, self.scripts(b, Style::D, true), false)
            }
            "boxed" | "fbox" => {
                let b = self.arg(Style::D);
                (Ord, Boite { w: b.w + 0.68, h: b.h + 0.34, d: b.d + 0.34 }, false)
            }
            "colorbox" | "fcolorbox" => {
                self.brut();
                if nom == "fcolorbox" {
                    self.brut();
                }
                let g = self.brut();
                let b = self.texte(g, st, Police::Droit);
                (Ord, Boite { w: b.w + 0.68, h: b.h + 0.34, d: b.d + 0.34 }, false)
            }
            "textcolor" | "htmlClass" | "htmlData" | "htmlStyle" | "htmlId" => {
                self.brut();
                (Ord, self.arg(st), false)
            }
            "cancel" | "phantom" | "mathstrut" | "smash" | "mathord" | "mathopen" | "mathclose" | "mathbin" | "mathrel" => {
                let b = if nom == "mathstrut" { Boite { w: 0.0, h: 0.75, d: 0.25 } } else { self.arg(st) };
                (match nom { "mathbin" => Bin, "mathrel" => Rel, "mathopen" => Ouvre, "mathclose" => Ferme, _ => Ord }, b, false)
            }
            "stackrel" | "overset" | "underset" => {
                let x = self.arg(st.exposant());
                let mut b = self.arg(st);
                b.w = b.w.max(x.w);
                if nom == "underset" { b.d += x.haut() + 0.2 } else { b.h += x.haut() + 0.2 }
                (Rel, b, false)
            }
            "xrightarrow" | "xleftarrow" | "xleftrightarrow" | "xmapsto" => {
                let sous = self.option().map(|o| self.sous(o, st.exposant())).unwrap_or_default();
                let x = self.arg(st.exposant());
                (Rel, Boite { w: (x.w.max(sous.w) + 0.7).max(1.469), h: 0.5 + x.haut(), d: sous.haut() + 0.1 }, false)
            }
            "rule" => {
                self.option();
                let (a, b) = (self.brut(), self.brut());
                (Ord, Boite { w: longueur(a), h: longueur(b), d: 0.0 }, false)
            }
            "raisebox" => {
                self.brut();
                let g = self.brut();
                (Ord, self.texte(g, st, Police::Droit), false)
            }
            "rlap" | "llap" | "clap" | "mathrlap" | "mathllap" | "mathclap" => {
                let b = self.arg(st);
                (Ord, Boite { w: 0.0, ..b }, false)
            }
            "not" => (Rel, Boite::default(), false),
            "pmod" | "bmod" => {
                let b = if nom == "pmod" { self.arg(st).w + if st == Style::D { 4.05 } else { 3.55 } } else { 2.4 };
                (Ord, Boite { w: b * k, h: 0.75 * k, d: 0.25 * k }, false)
            }
            "begin" => (Ord, self.tableau(st), false),
            "lim" | "max" | "min" | "sup" | "inf" | "det" | "gcd" | "Pr" | "limsup" | "liminf" => (Op, self.sous_police(nom, st, Police::Droit), true),
            "sin" | "cos" | "tan" | "cot" | "ln" | "log" | "exp" | "arg" | "deg" | "dim" | "ker" | "sinh" | "cosh" | "tanh" | "arcsin" | "arccos" | "arctan" | "sec" | "csc" | "lg" | "hom" => {
                (Op, self.sous_police(nom, st, Police::Droit), false)
            }
            "{" | "}" => (if nom == "{" { Ouvre } else { Ferme }, Boite { w: 0.5, h: 0.75, d: 0.25 }.fois(k), false),
            "|" => (Ord, Boite { w: 0.5, h: 0.75, d: 0.25 }.fois(k), false),
            "%" | "$" | "#" | "_" | "&" => (Ord, Boite { w: 0.8, h: 0.75, d: 0.1 }.fois(k), false),
            _ => match COMMANDES.binary_search_by(|e| e.0.cmp(nom)) {
                Ok(i) => {
                    let e = COMMANDES[i];
                    let cl = CLASSES[e.1 as usize];
                    let (w, h, d) = if st == Style::D { (e.5, e.6, e.7) } else { (e.2, e.3, e.4) };
                    let integrale = nom.contains("int");
                    (cl, Boite { w: f32::from(w) * M, h: f32::from(h) * M, d: f32::from(d) * M }.fois(k), cl == Op && !integrale)
                }
                Err(_) => (Ord, Boite { w: 0.6 * k, h: 0.7 * k, d: 0.0 }, false),
            },
        }
    }

    /// `\text{…}` : texte droit, avec ses formules `$…$`.
    fn texte(&self, g: &str, st: Style, police: Police) -> Boite {
        let mut out = Boite::default();
        for (i, part) in g.split('$').enumerate() {
            if i % 2 == 1 {
                out.a_cote(self.sous_police(part, st, Police::Math));
                continue;
            }
            let mut reste = part;
            while let Some(c) = reste.chars().next() {
                if c == '\\' {
                    let mut l = Lecteur { s: reste, i: 0, trou: self.trou, police };
                    let nom = l.commande();
                    if !matches!(nom, "displaystyle" | "textstyle" | "quad" | "qquad" | "," | " ") {
                        let a = l.brut();
                        out.a_cote(l.texte(a, st, if nom == "textbf" { Police::Gras } else { police }));
                    } else if nom.contains("quad") {
                        out.w += 1.0;
                    }
                    reste = &reste[l.i.max(1)..];
                    continue;
                }
                reste = &reste[c.len_utf8()..];
                match c {
                    ' ' | '~' | '\u{a0}' | '\u{202f}' => out.w += 0.25 * st.taille(),
                    '{' | '}' => {}
                    _ => out.a_cote(Lecteur { s: "", i: 0, trou: self.trou, police }.lettre(c, st).1),
                }
            }
        }
        out
    }

    /// Environnement : la commande `\begin` vient d'être lue.
    fn tableau(&mut self, st: Style) -> Boite {
        let env = self.brut().trim_end_matches('*').to_string();
        if matches!(env.as_str(), "array" | "alignedat") {
            self.option();
            self.brut();
        }
        let aligne = matches!(env.as_str(), "aligned" | "align" | "split" | "gathered" | "alignedat");
        let dans = if aligne || matches!(env.as_str(), "dcases") { Style::D } else { st.max(Style::T) };
        let mut cols: Vec<f32> = Vec::new();
        let (mut total, mut col) = (0.0f32, 0usize);
        let mut rang = Boite::default();
        let mut clore = |rang: &mut Boite| {
            total += rang.h.max(0.84) + rang.d.max(0.36) + if aligne { 0.3 } else { 0.0 };
            *rang = Boite::default();
        };
        loop {
            let x = self.liste(dans, Fin::Case);
            if cols.len() <= col {
                cols.push(0.0);
            }
            cols[col] = cols[col].max(x.w);
            rang.a_cote(x);
            if self.voir() == Some('&') {
                self.i += 1;
                col += 1;
            } else if self.reste().starts_with("\\\\") {
                self.i += 2;
                self.option();
                clore(&mut rang);
                col = 0;
            } else {
                if self.reste().starts_with("\\end") {
                    self.i += 4;
                    self.brut();
                }
                break;
            }
        }
        if rang.w > 0.0 {
            clore(&mut rang);
        }
        let n = cols.len() as f32;
        let somme: f32 = cols.iter().sum();
        let w = match env.as_str() {
            _ if aligne => somme + (n / 2.0 - 1.0).max(0.0),
            "cases" | "rcases" | "dcases" => somme + (n - 1.0) + 0.24 + delimiteur("\\{", total),
            "array" => somme + n,
            _ => somme + (n - 1.0) + match env.as_str() { "pmatrix" => 2.0 * delimiteur("(", total), "bmatrix" => 2.0 * delimiteur("[", total), "vmatrix" => 0.67, _ => 0.0 },
        };
        Boite { w, h: total / 2.0 + 0.25, d: total / 2.0 - 0.25 }
    }
}

/// Longueur TeX (`2.6em`, `10pt`, `3mu`) en em.
fn longueur(s: &str) -> f32 {
    let s = s.trim();
    let n = s.find(|c: char| c.is_ascii_alphabetic()).unwrap_or(s.len());
    let v: f32 = s[..n].trim().parse().unwrap_or(0.0);
    match s[n..].trim() {
        "pt" => v / 10.0,
        "mu" => v / 18.0,
        "ex" => v * 0.431,
        "cm" => v * 2.845,
        "mm" => v * 0.2845,
        _ => v,
    }
}

/// Coupe une formule à ses relations de premier niveau (`=`, `\iff`, `\in`…). Un morceau encore
/// plus large que `max` em se coupe à ses `+` et `-`. Chaque morceau commence par son signe.
pub fn morceaux(tex: &str, max: f32, large: &dyn Fn(&str) -> f32) -> Vec<String> {
    let rel = coupes(tex, |n| {
        matches!(n, "=" | "<" | ">")
            || n.strip_prefix('\\').is_some_and(|c| {
                COMMANDES.binary_search_by(|e| e.0.cmp(c)).is_ok_and(|i| CLASSES[COMMANDES[i].1 as usize] == Rel) && !matches!(c, "mid" | "nmid" | "colon")
            })
    });
    rel.into_iter()
        .flat_map(|m| {
            if large(&m) <= max {
                return vec![m];
            }
            // Trop long encore : après un grand espace, devant un `+` ou un `-`, puis entre deux mots.
            coupes(&m, |n| matches!(n, "+" | "-" | "\\qquad" | "\\quad"))
        })
        .flat_map(|m| if large(&m) <= max { vec![m] } else { mots(&m) })
        .map(sans_espace_coupe)
        .collect()
}

/// Un morceau rogné après `\ ` garderait un `\` seul, que KaTeX refuse : on l'enlève. `\\` reste.
fn sans_espace_coupe(mut m: String) -> String {
    m.truncate(m.trim_end().len());
    if m.bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 1 {
        m.pop();
    }
    m
}

/// `\text{une phrase}` de premier niveau : un morceau tous les deux ou trois mots.
fn mots(tex: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    let mut l = Lecteur { s: tex, i: 0, trou: &|_, _| None, police: Police::Math };
    while let Some(c) = l.voir() {
        let ici = l.i;
        if c == '\\' {
            let nom = l.commande();
            if nom == "text" {
                let g = l.brut();
                if g.contains(['$', '\\', '{']) {
                    out.last_mut().unwrap().push_str(&tex[ici..l.i]);
                    continue;
                }
                for m in g.split_inclusive(' ') {
                    let _ = write!(out.last_mut().unwrap(), "\\text{{{m}}}");
                    if m.trim().len() > 2 && m.ends_with(' ') {
                        out.push(String::new());
                    }
                }
                continue;
            }
            if matches!(nom, "left" | "begin") {
                return vec![tex.to_string()];
            }
            if nom == "blank" {
                l.option();
                l.brut();
            }
        } else if c == '{' {
            l.brut();
        } else {
            l.i += c.len_utf8();
        }
        out.last_mut().unwrap().push_str(&tex[ici..l.i]);
    }
    out.retain(|m| !m.trim().is_empty());
    out
}

fn coupes(tex: &str, est: impl Fn(&str) -> bool) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut l = Lecteur { s: tex, i: 0, trou: &|_, _| None, police: Police::Math };
    // Les crochets ne comptent pas : `]0,+\infty[` les emploie à l'envers.
    let (mut debut, mut prof, mut par, mut coupable) = (0usize, 0i32, 0i32, false);
    while let Some(c) = l.voir() {
        let ici = l.i;
        let jeton = match c {
            '\\' => {
                let nom = l.commande();
                match nom {
                    "left" | "begin" => prof += 1,
                    "right" | "end" => prof -= 1,
                    "blank" => {
                        l.option();
                        l.brut();
                        coupable = true;
                        continue;
                    }
                    _ => {}
                }
                &tex[ici..l.i]
            }
            _ => {
                l.i += c.len_utf8();
                match c {
                    '{' => prof += 1,
                    '}' => prof -= 1,
                    '(' => par += 1,
                    ')' => par = (par - 1).max(0),
                    _ => {}
                }
                &tex[ici..l.i]
            }
        };
        if prof == 0 && par == 0 && coupable && est(jeton) {
            out.push(tex[debut..ici].trim().to_string());
            debut = ici;
            coupable = false;
        } else if !c.is_whitespace() && !est(jeton) && !matches!(jeton, "\\," | "\\;" | "\\:" | "\\ " | "\\displaystyle" | "\\quad" | "\\qquad") {
            coupable = true;
        }
    }
    out.push(tex[debut..].trim().to_string());
    out.retain(|m| !m.is_empty());
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(t: &str) -> f32 {
        mesure_simple(t, true).w
    }

    #[test]
    fn largeurs_proches_de_katex() {
        // Largeurs relevées dans KaTeX 0.19 (\displaystyle), en em.
        for (t, k) in [("x", 0.572), ("z=x+iy", 4.508), ("\\sqrt{x}", 1.405)] {
            assert!((w(t) - k).abs() < 0.12, "{t} : {} au lieu de {k}", w(t));
        }
        assert!(w("\\dfrac{a}{b}") < w("\\dfrac{a+b}{c}"));
    }

    #[test]
    fn hauteur_des_fractions() {
        assert!(mesure_simple("x+1", false).haut() < 1.1);
        assert!(mesure_simple("\\dfrac{\\pi}{3}", false).haut() > 1.6);
        assert!(mesure_simple("\\frac{\\pi}{3}", false).haut() < 1.4);
    }

    #[test]
    fn coupe_aux_relations_de_premier_niveau() {
        let m = |t| morceaux(t, 99.0, &|_| 0.0);
        assert_eq!(m("a=b=c"), ["a", "=b", "=c"]);
        assert_eq!(m("\\frac{a=b}{c}\\iff x=2"), ["\\frac{a=b}{c}", "\\iff x", "=2"]);
        assert_eq!(m("\\left|x=1\\right|"), ["\\left|x=1\\right|"]);
        assert_eq!(m("=\\blank[k]{a=b}"), ["=\\blank[k]{a=b}"]);
        assert_eq!(m("\\begin{array}{c}]0,1[&a=b\\end{array}").len(), 1);
        assert_eq!(morceaux("a=b+c-d", 1.0, &|_| 9.0), ["a", "=b", "+c", "-d"]);
        assert_eq!(morceaux("u_n\\ \\Rightarrow P", 1.0, &|_| 9.0), ["u_n", "\\Rightarrow P"], "aucun antislash seul");
        assert_eq!(morceaux("\\text{la droite }D", 1.0, &|_| 9.0), ["\\text{la }\\text{droite }", "D"]);
    }

    #[test]
    fn texte_illisible_ne_bloque_pas() {
        for t in ["\\", "{", "}", "\\frac", "\\left(", "\\begin{array}", "^", "é$", "\\blank[", "\\end{x}"] {
            let _ = mesure_simple(t, true);
            let _ = morceaux(t, 5.0, &|_| 9.0);
        }
    }

    /// Un saut de ligne suivi d'une lettre n'est pas un raccourci (`\\d`, `\\N`, `\\R`…).
    #[test]
    fn le_saut_de_ligne_n_est_pas_un_raccourci() {
        for l in ["d", "N", "R", "Z"] {
            let colle = format!(r"\begin{{pmatrix}}0\\{l}\end{{pmatrix}}");
            let separe = format!(r"\begin{{pmatrix}}0\\ {l}\end{{pmatrix}}");
            assert!((mesure_simple(&colle, true).w - mesure_simple(&separe, true).w).abs() < 0.001, "{l}");
            assert_eq!(crate::normalize::expand(&colle, 6).0, colle);
        }
    }
}
