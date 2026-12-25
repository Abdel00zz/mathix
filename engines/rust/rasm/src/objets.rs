//! Ce qu'une figure contient, et comment chaque chose s'écrit en TikZ.

use crate::nombre::{N, P, c, chiffres, ecart, etire, norme, plus, somme, sur};
use std::rc::Rc;

#[derive(Debug, Clone, PartialEq)]
pub enum Obj {
    Point(P),
    Segment(P, P),
    Droite(P, P),
    Demi(P, P),
    Fleche(P, P),
    Cercle(P, N),
    Ellipse(P, N, N),
    /// Centre, rayon, angles de départ et d'arrivée en degrés.
    Arc(P, N, N, N),
    Poly(Vec<P>, bool),
    /// x et y en fonction de `\x`, de a à b.
    Courbe(N, N, N, N),
    /// Entre deux fonctions de `\x`, de a à b.
    Aire(N, N, N, N),
    /// Trois points ; vrai : angle droit.
    Angle(P, P, P, bool),
    Egaux(Vec<(P, P)>, u8),
    Texte(String, P),
    Accolade(P, P, String),
    Cote(P, P, String),
    Schema { cmd: &'static str, args: String, opts: String, avance: bool, place: Option<P>, vue: Option<(N, N)> },
}

pub type Lire<'a> = &'a dyn Fn(&str) -> f64;
type Boite = Vec<[f64; 2]>;

pub fn ev(p: &P, l: Lire) -> [f64; 2] {
    [p[0].eval(l), p[1].eval(l)]
}

impl Obj {
    /// Les points qui bornent l'objet à un instant donné. Une droite n'en a que deux : elle remplit le cadre des autres.
    pub fn etendue(&self, l: Lire) -> Boite {
        let e = |p: &P| ev(p, l);
        let rond = |o: &P, a: f64, b: f64| { let o = e(o); vec![[o[0] - a, o[1] - b], [o[0] + a, o[1] + b]] };
        match self {
            Obj::Point(p) => vec![e(p)],
            Obj::Texte(t, p) => {
                let (q, w) = (e(p), largeur(t) / 2.0);
                vec![[q[0] - w, q[1] - 0.25], [q[0] + w, q[1] + 0.25]]
            }
            Obj::Segment(a, b) | Obj::Fleche(a, b) | Obj::Droite(a, b) | Obj::Demi(a, b) | Obj::Accolade(a, b, _) | Obj::Cote(a, b, _) => vec![e(a), e(b)],
            Obj::Cercle(o, r) => { let r = r.eval(l); rond(o, r, r) }
            Obj::Ellipse(o, a, b) => rond(o, a.eval(l), b.eval(l)),
            Obj::Arc(o, r, a, b) => {
                let (o, r, a, b) = (e(o), r.eval(l), a.eval(l), b.eval(l));
                (0..=16).map(|i| { let t = (a + (b - a) * f64::from(i) / 16.0).to_radians(); [o[0] + r * t.cos(), o[1] + r * t.sin()] }).collect()
            }
            Obj::Poly(p, _) => p.iter().map(e).collect(),
            Obj::Courbe(x, y, a, b) => echantillon(a, b, l).into_iter().map(|t| { let l2 = |n: &str| if n == "x" { t } else { l(n) }; [x.eval(&l2), y.eval(&l2)] }).collect(),
            Obj::Aire(f, g, a, b) => echantillon(a, b, l).into_iter().flat_map(|t| { let l2 = |n: &str| if n == "x" { t } else { l(n) }; [[t, f.eval(&l2)], [t, g.eval(&l2)]] }).collect(),
            Obj::Angle(_, o, _, _) => vec![e(o)],
            Obj::Egaux(s, _) => s.iter().flat_map(|(a, b)| [e(a), e(b)]).collect(),
            Obj::Schema { place, .. } => place.iter().map(e).collect(),
        }
    }
    /// Le milieu de l'objet, pour y poser son nom : un point et la direction de l'objet.
    pub fn ancre(&self) -> Option<(P, Option<P>)> {
        let mi = |a: &P, b: &P| etire(&c(0.5), &somme(a, b));
        Some(match self {
            Obj::Point(p) | Obj::Texte(_, p) => (p.clone(), None),
            Obj::Segment(a, b) | Obj::Fleche(a, b) => (mi(a, b), Some(ecart(a, b))),
            Obj::Droite(a, b) | Obj::Demi(a, b) => (b.clone(), Some(ecart(a, b))),
            Obj::Cercle(o, r) | Obj::Ellipse(o, r, _) => ([plus(&o[0], &crate::nombre::fois(r, &c(0.7071))), plus(&o[1], &crate::nombre::fois(r, &c(0.7071)))], Some([c(-1.0), c(1.0)])),
            Obj::Poly(p, _) => (etire(&sur(&c(1.0), &c(p.len() as f64)), &p.iter().fold([c(0.0), c(0.0)], |s, q| somme(&s, q))), None),
            Obj::Courbe(x, y, _, b) => ([x.remplace("x", b), y.remplace("x", b)], None),
            _ => return None,
        })
    }
    /// Les directions qui partent d'un point `p` de l'objet, pour poser son étiquette du côté libre.
    pub fn directions(&self, p: [f64; 2], l: Lire) -> Vec<[f64; 2]> {
        let pres = |q: [f64; 2]| (q[0] - p[0]).hypot(q[1] - p[1]) < 1e-6;
        let mut r = Vec::new();
        let mut trait_ = |a: [f64; 2], b: [f64; 2], infini: (bool, bool)| {
            let u = [b[0] - a[0], b[1] - a[1]];
            let n2 = u[0] * u[0] + u[1] * u[1];
            if n2 < 1e-12 { return; }
            let t = ((p[0] - a[0]) * u[0] + (p[1] - a[1]) * u[1]) / n2;
            if !pres([a[0] + t * u[0], a[1] + t * u[1]]) || (t < -1e-6 && !infini.0) || (t > 1.0 + 1e-6 && !infini.1) { return; }
            if t < 1.0 - 1e-6 || infini.1 { r.push(u); }
            if t > 1e-6 || infini.0 { r.push([-u[0], -u[1]]); }
        };
        match self {
            Obj::Segment(a, b) | Obj::Fleche(a, b) => trait_(ev(a, l), ev(b, l), (false, false)),
            Obj::Droite(a, b) => trait_(ev(a, l), ev(b, l), (true, true)),
            Obj::Demi(a, b) => trait_(ev(a, l), ev(b, l), (false, true)),
            Obj::Poly(s, f) => {
                for i in 0..s.len() - usize::from(!f) { trait_(ev(&s[i], l), ev(&s[(i + 1) % s.len()], l), (false, false)); }
            }
            Obj::Cercle(o, rayon) => {
                let o = ev(o, l);
                let v = [p[0] - o[0], p[1] - o[1]];
                if (v[0].hypot(v[1]) - rayon.eval(l)).abs() < 1e-6 { r.extend([[-v[1], v[0]], [v[1], -v[0]], [-v[0], -v[1]]]); }
            }
            Obj::Courbe(..) => {
                let e = self.etendue(l);
                for w in e.windows(2) {
                    let t = [w[1][0] - w[0][0], w[1][1] - w[0][1]];
                    let long = t[0].hypot(t[1]);
                    if (w[0][0] - p[0]).hypot(w[0][1] - p[1]) < long && (w[1][0] - p[0]).hypot(w[1][1] - p[1]) < long * 1.05 { r.extend([t, [-t[0], -t[1]]]); }
                }
            }
            _ => {}
        }
        r
    }
}

fn echantillon(a: &N, b: &N, l: Lire) -> Vec<f64> {
    let (a, b) = (a.eval(l), b.eval(l));
    (0..=48).map(|i| a + (b - a) * f64::from(i) / 48.0).collect()
}
/// Largeur approchée d'un texte composé, en centimètres : une fraction a celle de son plus long étage,
/// une valeur calculée celle de quelques chiffres.
pub fn largeur(t: &str) -> f64 {
    signes(&t.chars().collect::<Vec<_>>()) * 0.19
}
fn signes(t: &[char]) -> f64 {
    /* la fin d'un groupe {…} ou […] qui commence en i */
    let groupe = |i: usize| -> usize {
        let Some(o) = t.get(i).filter(|c| matches!(c, '{' | '[')) else { return i };
        let f = if *o == '{' { '}' } else { ']' };
        let mut n = 0;
        for (j, c) in t.iter().enumerate().skip(i) { if c == o { n += 1; } else if *c == f { n -= 1; if n == 0 { return j + 1; } } }
        t.len()
    };
    let (mut n, mut i) = (0.0f64, 0);
    while i < t.len() {
        let ch = t[i];
        i += 1;
        if ch != '\\' {
            n += match ch { '$' | '{' | '}' | '^' | '_' => 0.0, 'i' | 'l' | ' ' | '.' | ',' | '\'' => 0.55, 'm' | 'w' | 'M' | 'W' => 1.5, _ => 1.0 };
            continue;
        }
        let d = i;
        while i < t.len() && t[i].is_ascii_alphabetic() { i += 1; }
        let m: String = t[d..i].iter().collect();
        match m.as_str() {
            "" => { i += 1; n += 0.4; }
            "frac" | "dfrac" | "tfrac" => { let a = groupe(i); let b = groupe(a); n += signes(&t[i..a]).max(signes(&t[a..b])) + 0.4; i = b; }
            "num" => { i = groupe(groupe(i)); n += 3.5; }
            "text" | "mathrm" | "mathbf" | "vec" | "overrightarrow" | "widehat" | "left" | "right" | "displaystyle" | "large" => {}
            "quad" => n += 3.0,
            "qquad" => n += 6.0,
            _ => n += 1.0,
        }
    }
    n
}

/// Une coordonnée TikZ.
pub fn coord(p: &P) -> String {
    let g = |n: &N| { let s = n.ecrit(); if matches!(n, N::C(_) | N::V(_)) { s } else { format!("{{{s}}}") } };
    format!("({},{})", g(&p[0]), g(&p[1]))
}
pub fn arg(n: &N) -> String {
    if let N::C(x) = n { chiffres(*x) } else { format!("{{{}}}", n.ecrit()) }
}
/// Le vecteur unitaire de a vers b.
pub fn unitaire(a: &P, b: &P) -> P {
    let v = ecart(a, b);
    let n = norme(&v);
    [sur(&v[0], &n), sur(&v[1], &n)]
}
pub type Ref = Rc<Obj>;
