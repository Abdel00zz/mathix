//! Dessins SVG : le texte d'un dessin devient des tracés de la scène. Chemins, formes simples, groupes et transformations.
use crate::couleurs::{Couleur, hexa};
use crate::langage::interprete::{Machine, Res};
use crate::scene::geometrie::{self as geo, P3, plus, segment};
use crate::scene::objet::Id;
use std::f64::consts::{PI, TAU};

/// Nombres d'une suite SVG, où « -1-2 » et « .5.5 » en contiennent deux.
struct Lecteur<'a> { s: &'a [u8], i: usize }
impl Lecteur<'_> {
    fn blancs(&mut self) { while self.i < self.s.len() && (self.s[self.i].is_ascii_whitespace() || self.s[self.i] == b',') { self.i += 1; } }
    fn nombre(&mut self) -> Option<f64> {
        self.blancs();
        let d = self.i;
        let (mut point, mut e) = (false, false);
        while let Some(c) = self.s.get(self.i) {
            match c {
                b'0'..=b'9' => {}
                b'+' | b'-' if self.i == d || matches!(self.s[self.i - 1], b'e' | b'E') => {}
                b'.' if !point && !e => point = true,
                b'e' | b'E' if !e && self.i > d => e = true,
                _ => break,
            }
            self.i += 1;
        }
        std::str::from_utf8(&self.s[d..self.i]).ok()?.parse().ok()
    }
    /// Drapeau d'un arc : un seul chiffre, parfois collé au suivant.
    fn drapeau(&mut self) -> Option<bool> { self.blancs(); let c = *self.s.get(self.i)?; self.i += 1; match c { b'0' => Some(false), b'1' => Some(true), _ => None } }
}

/// Arc d'ellipse d'un point à un autre (annexe B de la norme SVG).
fn arc(p: P3, q: P3, [mut rx, mut ry]: [f64; 2], tour: f64, [grand, sens]: [bool; 2]) -> Vec<P3> {
    (rx, ry) = (rx.abs(), ry.abs());
    if rx < 1e-12 || ry < 1e-12 { return segment(p, q).to_vec(); }
    let (s, c) = tour.to_radians().sin_cos();
    let (dx, dy) = ((p[0] - q[0]) / 2.0, (p[1] - q[1]) / 2.0);
    let (x, y) = (c * dx + s * dy, -s * dx + c * dy);
    let l = (x / rx).powi(2) + (y / ry).powi(2);
    if l < 1e-18 { return Vec::new(); }
    if l > 1.0 { rx *= l.sqrt(); ry *= l.sqrt(); }
    let k = (((rx * ry).powi(2) / ((rx * y).powi(2) + (ry * x).powi(2)) - 1.0).max(0.0)).sqrt() * if grand == sens { -1.0 } else { 1.0 };
    let (cx, cy) = (k * rx * y / ry, -k * ry * x / rx);
    let (a, b) = (((y - cy) / ry).atan2((x - cx) / rx), ((-y - cy) / ry).atan2((-x - cx) / rx));
    let mut d = b - a;
    if sens && d < 0.0 { d += TAU; } else if !sens && d > 0.0 { d -= TAU; }
    let m = [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
    let mut r: Vec<P3> = geo::arc([0.0; 3], 1.0, a, d).into_iter().map(|u| { let (x, y) = (rx * u[0] + cx, ry * u[1] + cy); [c * x - s * y + m[0], s * x + c * y + m[1], 0.0] }).collect();
    r[0] = p;
    *r.last_mut().unwrap() = q;
    r
}

/// Tracé d'un attribut `d`, en cubiques, axe vertical vers le bas comme dans le fichier.
pub fn chemin(d: &str) -> Result<Vec<P3>, String> {
    let mut l = Lecteur { s: d.as_bytes(), i: 0 };
    let (mut r, mut p, mut debut): (Vec<P3>, P3, P3) = (Vec::new(), [0.0; 3], [0.0; 3]);
    let (mut lettre, mut poignee, mut avant) = (0u8, [0.0; 3], 0u8);
    let faute = |i: usize| format!("Chemin SVG illisible près de « {} ».", d.get(i.saturating_sub(4)..(i + 8).min(d.len())).unwrap_or(d));
    loop {
        l.blancs();
        let Some(c) = l.s.get(l.i).copied() else { break };
        if c.is_ascii_alphabetic() { lettre = c; l.i += 1; } else if lettre == 0 || matches!(lettre, b'z' | b'Z') { return Err(faute(l.i)); }
        let rel = lettre.is_ascii_lowercase();
        let o = if rel { p } else { [0.0; 3] };
        let ici = l.i;
        let mut n = || l.nombre().ok_or_else(|| faute(ici));
        let maj = lettre.to_ascii_uppercase();
        match maj {
            b'M' | b'L' | b'T' => {
                let q = plus(o, [n()?, n()?, 0.0]);
                if maj == b'M' { p = q; debut = q; lettre = if rel { b'l' } else { b'L' }; avant = b'M'; continue; }
                if maj == b'T' { let h = if matches!(avant, b'Q' | b'T') { [2.0 * p[0] - poignee[0], 2.0 * p[1] - poignee[1], 0.0] } else { p }; r.extend([p, geo::entre(p, h, 2.0 / 3.0), geo::entre(q, h, 2.0 / 3.0), q]); poignee = h; } else { r.extend(segment(p, q)); }
                p = q;
            }
            b'H' => { let q = [o[0] + n()?, p[1], 0.0]; r.extend(segment(p, q)); p = q; }
            b'V' => { let q = [p[0], o[1] + n()?, 0.0]; r.extend(segment(p, q)); p = q; }
            b'C' | b'S' => {
                let a = if maj == b'C' { plus(o, [n()?, n()?, 0.0]) } else if matches!(avant, b'C' | b'S') { [2.0 * p[0] - poignee[0], 2.0 * p[1] - poignee[1], 0.0] } else { p };
                let (b, q) = (plus(o, [n()?, n()?, 0.0]), plus(o, [n()?, n()?, 0.0]));
                r.extend([p, a, b, q]);
                (poignee, p) = (b, q);
            }
            b'Q' => { let (h, q) = (plus(o, [n()?, n()?, 0.0]), plus(o, [n()?, n()?, 0.0])); r.extend([p, geo::entre(p, h, 2.0 / 3.0), geo::entre(q, h, 2.0 / 3.0), q]); (poignee, p) = (h, q); }
            b'A' => {
                let (rx, ry, t) = (n()?, n()?, n()?);
                let f = [l.drapeau().ok_or_else(|| faute(ici))?, l.drapeau().ok_or_else(|| faute(ici))?];
                let q = plus(o, [l.nombre().ok_or_else(|| faute(ici))?, l.nombre().ok_or_else(|| faute(ici))?, 0.0]);
                r.extend(arc(p, q, [rx, ry], t, f));
                p = q;
            }
            b'Z' => { if geo::distance(p, debut) > 1e-9 { r.extend(segment(p, debut)); } p = debut; }
            _ => return Err(faute(ici)),
        }
        avant = maj;
    }
    Ok(r)
}

/// Transformation affine [a, b, c, d, e, f] de la norme.
type Affine = [f64; 6];
const IDENTITE: Affine = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];
fn compose(m: Affine, n: Affine) -> Affine { [m[0] * n[0] + m[2] * n[1], m[1] * n[0] + m[3] * n[1], m[0] * n[2] + m[2] * n[3], m[1] * n[2] + m[3] * n[3], m[0] * n[4] + m[2] * n[5] + m[4], m[1] * n[4] + m[3] * n[5] + m[5]] }
fn transformation(s: &str) -> Affine {
    let mut m = IDENTITE;
    for t in s.split(')') {
        let Some((nom, v)) = t.split_once('(') else { continue };
        let mut l = Lecteur { s: v.as_bytes(), i: 0 };
        let v: Vec<f64> = std::iter::from_fn(|| l.nombre()).collect();
        let x = |k: usize, d: f64| v.get(k).copied().unwrap_or(d);
        let n = match nom.trim().trim_start_matches(',').trim() {
            "matrix" => [x(0, 1.0), x(1, 0.0), x(2, 0.0), x(3, 1.0), x(4, 0.0), x(5, 0.0)],
            "translate" => [1.0, 0.0, 0.0, 1.0, x(0, 0.0), x(1, 0.0)],
            "scale" => [x(0, 1.0), 0.0, 0.0, x(1, x(0, 1.0)), 0.0, 0.0],
            "rotate" => { let (s, c) = x(0, 0.0).to_radians().sin_cos(); let (a, b) = (x(1, 0.0), x(2, 0.0)); [c, s, -s, c, a - c * a + s * b, b - s * a - c * b] }
            "skewX" => [1.0, 0.0, x(0, 0.0).to_radians().tan(), 1.0, 0.0, 0.0],
            "skewY" => [1.0, x(0, 0.0).to_radians().tan(), 0.0, 1.0, 0.0, 0.0],
            _ => IDENTITE,
        };
        m = compose(m, n);
    }
    m
}

#[derive(Clone)]
struct Etat { m: Affine, fond: Option<Couleur>, trait_: Option<Couleur>, epais: f64, op: [f64; 3], courante: Couleur, pente: Option<([f64; 2], Couleur)>, bouts: Option<String>, coins: Option<String> }

/// Attributs d'une balise, ceux de `style` compris.
pub fn attributs(s: &str) -> Vec<(String, String)> {
    let mut r = Vec::new();
    let mut reste = s;
    while let Some(k) = reste.find('=') {
        let nom = reste[..k].trim().rsplit(char::is_whitespace).next().unwrap_or("").to_string();
        let v = reste[k + 1..].trim_start();
        let Some(q) = v.chars().next().filter(|c| matches!(c, '"' | '\'')) else { break };
        let Some(f) = v[1..].find(q) else { break };
        let texte = &v[1..=f];
        if nom == "style" { for x in texte.split(';') { if let Some((n, v)) = x.split_once(':') { r.push((n.trim().into(), v.trim().into())); } } } else { r.push((nom, texte.to_string())); }
        reste = &v[f + 2..];
    }
    r
}

/// Remplace chaque « <use href="#nom"/> » par ce qu'il désigne, à la place demandée.
fn deplie(s: &str) -> std::borrow::Cow<'_, str> {
    if !s.contains("<use") { return s.into(); }
    let mut r = String::new();
    let mut reste = s;
    while let Some(k) = reste.find("<use") {
        r.push_str(&reste[..k]);
        let Some(f) = reste[k..].find('>') else { return s.into() };
        let balise = &reste[k + 4..k + f];
        let l = attributs(balise.trim_end_matches('/'));
        let lit = |n: &str| l.iter().find(|x| x.0 == n).map(|x| x.1.as_str());
        let cible = lit("href").or_else(|| lit("xlink:href")).and_then(|v| v.strip_prefix('#')).and_then(|n| element(s, n)).unwrap_or("");
        // Un dessin qui se contient lui-même n'aurait pas de fin.
        if !cible.contains("<use") {
            let place = |n: &str| lit(n).unwrap_or("0").to_string();
            r.push_str(&format!("<g transform=\"{} translate({} {})\"", lit("transform").unwrap_or(""), place("x"), place("y")));
            for (n, v) in &l { if !matches!(n.as_str(), "transform" | "x" | "y" | "href" | "xlink:href" | "id" | "width" | "height") { r.push_str(&format!(" {n}=\"{v}\"")); } }
            r.push('>');
            r.push_str(&cible.replacen("<symbol", "<g", 1).replace("</symbol>", "</g>"));
            r.push_str("</g>");
        }
        reste = &reste[k + f + 1..];
    }
    r.push_str(reste);
    r.into()
}
/// La balise d'identifiant `n`, avec tout ce qu'elle contient.
fn element<'a>(s: &'a str, n: &str) -> Option<&'a str> {
    let i = [format!("id=\"{n}\""), format!("id='{n}'")].iter().find_map(|c| s.find(c.as_str()))?;
    let d = s[..i].rfind('<')?;
    let f = d + s[d..].find('>')? + 1;
    if s[d..f].ends_with("/>") { return Some(&s[d..f]); }
    let nom = s[d + 1..].split(|c: char| c.is_whitespace() || c == '>').next()?;
    let (ouvre, ferme) = (format!("<{nom}"), format!("</{nom}>"));
    let (mut k, mut fond) = (f, 1);
    while fond > 0 {
        let g = k + s[k..].find(&ferme)?;
        fond += s[k..g].matches(&ouvre).count();
        fond -= 1;
        k = g + ferme.len();
    }
    Some(&s[d..k])
}
/// Dégradés du dessin : leur nom, leur sens, la première et la dernière teinte.
fn degrades(s: &str) -> Vec<(String, [f64; 2], String, String)> {
    let mut r = Vec::new();
    for genre in ["<linearGradient", "<radialGradient"] { for (k, _) in s.match_indices(genre) {
        let Some(f) = s[k..].find('>') else { continue };
        let l = attributs(&s[k + genre.len()..k + f]);
        let Some(nom) = l.iter().find(|x| x.0 == "id").map(|x| x.1.clone()) else { continue };
        let Some(corps) = element(s, &nom) else { continue };
        let mut teintes = Vec::new();
        for (i, _) in corps.match_indices("<stop") { let Some(f) = corps[i..].find('>') else { continue }; if let Some(c) = attributs(corps[i + 5..i + f].trim_end_matches('/')).into_iter().find(|x| x.0 == "stop-color") { teintes.push(c.1); } }
        let part = |n: &str, d: f64| l.iter().find(|x| x.0 == n).and_then(|x| { let v = x.1.trim(); let c = v.ends_with('%'); v.trim_end_matches('%').parse::<f64>().ok().map(|x| if c { x / 100.0 } else { x }) }).unwrap_or(d);
        let d = [part("x2", 1.0) - part("x1", 0.0), part("y1", 0.0) - part("y2", 0.0)];
        let sens = d.map(|x| if x.abs() < 1e-9 { 0.0 } else { x.signum() });
        if let (Some(a), Some(b)) = (teintes.first(), teintes.last()) { r.push((nom, if sens == [0.0; 2] { [1.0, 0.0] } else { sens }, a.clone(), b.clone())); }
    } }
    r
}

impl Machine {
    fn teinte_svg(&mut self, s: &str, courante: Couleur) -> Option<Couleur> {
        let s = s.trim();
        match s {
            "none" | "transparent" => None,
            "currentColor" => Some(courante),
            "white" => Some([1.0; 3]),
            "black" => Some([0.0; 3]),
            _ if s.starts_with('#') => hexa(s),
            _ if s.starts_with("rgb") => { let v = s.split_once('(')?.1.trim_end_matches(')').replace('%', " "); let mut l = Lecteur { s: v.as_bytes(), i: 0 }; let k = if s.contains('%') { 100.0 } else { 255.0 }; Some([l.nombre()?, l.nombre()?, l.nombre()?].map(|x| (x / k).clamp(0.0, 1.0) as f32)) }
            // Dans un dessin, « orange » ou « purple » sont les couleurs du navigateur, pas celles de Manim.
            _ => super::outils::couleur_svg(s).or_else(|| self.couleur(&crate::langage::valeurs::texte(s)).ok()).or(Some(courante)),
        }
    }
    /// Un groupe : un sous-objet par forme dessinée, dans l'ordre du fichier.
    pub fn svg(&mut self, s: &str) -> Res<Id> {
        let developpe = deplie(s);
        let s = &*developpe;
        let pentes = degrades(s);
        let encre = self.encre();
        let mut pile = vec![(String::new(), Etat { m: IDENTITE, fond: Some(encre), trait_: None, epais: 1.0, op: [1.0; 3], courante: encre, pente: None, bouts: None, coins: None })];
        let (mut e, mut reste, mut cache) = (Vec::new(), s, 0usize);
        while let Some(k) = reste.find('<') {
            reste = &reste[k..];
            if let Some(r) = reste.strip_prefix("<!--") { reste = r.split_once("-->").map_or("", |x| x.1); continue; }
            let Some(f) = reste.find('>') else { break };
            let (balise, suite) = (&reste[1..f], &reste[f + 1..]);
            reste = suite;
            if balise.starts_with(['?', '!']) { continue; }
            if let Some(n) = balise.strip_prefix('/') { let n = n.trim(); if pile.len() > 1 && pile.last().is_some_and(|x| x.0 == n) { pile.pop(); if matches!(n, "defs" | "clipPath" | "mask" | "symbol" | "marker" | "pattern") { cache -= 1; } } continue; }
            let seule = balise.ends_with('/');
            let corps = balise.trim_end_matches('/');
            let (nom, atts) = corps.split_once(char::is_whitespace).unwrap_or((corps, ""));
            let l = attributs(atts);
            let lit = |n: &str| l.iter().rev().find(|x| x.0 == n).map(|x| x.1.as_str());
            let x = |n: &str, d: f64| lit(n).and_then(|v| Lecteur { s: v.as_bytes(), i: 0 }.nombre()).unwrap_or(d);
            let mut g = pile.last().unwrap().1.clone();
            if let Some(v) = lit("transform") { g.m = compose(g.m, transformation(v)); }
            if let Some(v) = lit("color") { g.courante = self.teinte_svg(v, g.courante).unwrap_or(g.courante); }
            if let Some(v) = lit("fill") { g.pente = None; let p = v.trim().strip_prefix("url(#").and_then(|v| pentes.iter().find(|p| p.0 == v.trim_end_matches(')').trim())); match p { Some((_, sens, d, f)) => { g.fond = self.teinte_svg(d, g.courante); g.pente = self.teinte_svg(f, g.courante).map(|c| (*sens, c)); } None => g.fond = self.teinte_svg(v, g.courante) } }
            if let Some(v) = lit("stroke") { g.trait_ = self.teinte_svg(v, g.courante); }
            g.epais = x("stroke-width", g.epais);
            g.op = [g.op[0] * x("opacity", 1.0), x("fill-opacity", g.op[1]), x("stroke-opacity", g.op[2])];
            let forme = match nom {
                "path" => chemin(lit("d").unwrap_or("")).or_else(|m| self.faute(m))?,
                "rect" => { let (w, h) = (x("width", 0.0), x("height", 0.0)); let r = x("rx", x("ry", 0.0)).min(w / 2.0).min(h / 2.0); let c = [x("x", 0.0) + w / 2.0, x("y", 0.0) + h / 2.0, 0.0]; if w <= 0.0 || h <= 0.0 { Vec::new() } else { (if r > 0.0 { super::formes::arrondi(w, h, r) } else { super::formes::rectangle(w, h) }).into_iter().map(|p| plus(p, c)).collect() } }
                "circle" | "ellipse" => { let (a, b) = if nom == "circle" { (x("r", 0.0), x("r", 0.0)) } else { (x("rx", 0.0), x("ry", 0.0)) }; if a <= 0.0 || b <= 0.0 { Vec::new() } else { geo::arc([0.0; 3], 1.0, 0.0, 2.0 * PI).into_iter().map(|p| [a * p[0] + x("cx", 0.0), b * p[1] + x("cy", 0.0), 0.0]).collect() } }
                "line" => segment([x("x1", 0.0), x("y1", 0.0), 0.0], [x("x2", 0.0), x("y2", 0.0), 0.0]).to_vec(),
                "polyline" | "polygon" => { let mut n = Lecteur { s: lit("points").unwrap_or("").as_bytes(), i: 0 }; let mut p = Vec::new(); while let (Some(a), Some(b)) = (n.nombre(), n.nombre()) { p.push([a, b, 0.0]); } geo::brisee(&p, nom == "polygon") }
                "text" | "image" => { self.avise(format!("SVG : la balise « {nom} » n'est pas dessinée.")); Vec::new() }
                _ => Vec::new(),
            };
            if !forme.is_empty() && cache == 0 && lit("display") != Some("none") && (g.fond.is_some() || g.trait_.is_some()) {
                let m = g.m;
                let mut o = self.vierge("VMobject", forme.into_iter().map(|p| [m[0] * p[0] + m[2] * p[1] + m[4], -(m[1] * p[0] + m[3] * p[1] + m[5]), 0.0]).collect());
                (o.style.fond, o.style.opacite_fond) = (g.fond.unwrap_or(encre), if g.fond.is_some() { g.op[0] * g.op[1] } else { 0.0 });
                (o.style.trait_, o.style.opacite, o.style.epaisseur) = (g.trait_.or(g.fond).unwrap_or(encre), g.op[0] * g.op[2], if g.trait_.is_some() { 4.0 * g.epais.min(1.5) } else { 0.0 });
                if let (Some((sens, c)), Some(_)) = (g.pente, g.fond) { o.style.degrade = Some(crate::scene::objet::Degrade { trait2: o.style.trait_, fond2: c, sens, part: [1.0; 2], part_trait: [1.0; 2], milieu: Default::default() }); }
                o.style.bouts = match lit("stroke-linecap").or(g.bouts.as_deref()) { Some("round") => crate::scene::objet::Bout::Rond, Some("square") => crate::scene::objet::Bout::Carre, _ => crate::scene::objet::Bout::Auto };
                o.style.coins = match lit("stroke-linejoin").or(g.coins.as_deref()) { Some("round") => crate::scene::objet::Coin::Rond, Some("bevel") => crate::scene::objet::Coin::Coupe, _ => crate::scene::objet::Coin::Auto };
                e.push(self.monde.ajoute(o));
            }
            if let Some(v) = lit("stroke-linecap") { g.bouts = Some(v.into()); }
            if let Some(v) = lit("stroke-linejoin") { g.coins = Some(v.into()); }
            if !seule && !matches!(nom, "path" | "rect" | "circle" | "ellipse" | "line" | "polyline" | "polygon" | "stop") { if matches!(nom, "defs" | "clipPath" | "mask" | "symbol" | "marker" | "pattern") { cache += 1; } pile.push((nom.to_string(), g)); }
        }
        if e.is_empty() { return self.faute("Ce dessin SVG ne contient aucune forme."); }
        Ok(self.groupe(e))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_chemin_svg_se_lit_comme_dans_un_navigateur() {
        let fin = |d: &str| *chemin(d).unwrap().last().unwrap();
        assert_eq!(fin("M1 2l3-4h-1.5v2z"), [1.0, 2.0, 0.0]);
        assert_eq!(fin("m.5.5 1 1 1 1"), [2.5, 2.5, 0.0]);
        // Demi-cercle de rayon 1 : il passe par (1, −1) ou (1, 1) selon le sens ; drapeaux collés acceptés.
        let l = chemin("M0 0A1 1 0 012 0").unwrap();
        let m = geo::point_a(&l, 0.5).unwrap().0;
        assert!((m[0] - 1.0).abs() < 1e-3 && (m[1] + 1.0).abs() < 1e-3, "{m:?}");
        // La tangente se prolonge après S et T.
        let l = chemin("M0 0C0 1 1 2 2 2S4 3 4 4").unwrap();
        assert_eq!(l[5], [3.0, 2.0, 0.0]);
        assert!(chemin("M0 0L1").is_err() && chemin("3 4").is_err() && chemin("").unwrap().is_empty());
        assert_eq!(transformation("translate(3,4) scale(2)"), [2.0, 0.0, 0.0, 2.0, 3.0, 4.0]);
    }
}
