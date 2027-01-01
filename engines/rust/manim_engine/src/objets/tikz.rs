//! `TikZ(r"\draw …")` : un dessin TikZ devient des objets de la scène, un sous-objet par commande. On peut donc
//! l'écrire, le transformer et l'animer comme le reste. Un centimètre vaut une unité.
use super::formes::{DEVANT, pointe, rectangle, tirets};
use crate::couleurs::{Couleur, hexa, melange};
use crate::langage::interprete::{Machine, Res};
use crate::scene::geometrie::{self as geo, O, P3, distance, fois, moins, plus, unitaire};
use crate::scene::objet::Id;
use std::collections::HashMap;
use std::f64::consts::TAU;

#[derive(Clone)]
struct Options { trait_: Option<Couleur>, fond: Option<Couleur>, teinte: Option<Couleur>, epais: f64, tiret: Option<(f64, f64)>, debut: bool, fin: bool, op_trait: f64, op_fond: f64, place: P3, ecart: f64, arrondi: f64, tour: f64, echelle: f64, police: f64 }
impl Default for Options { fn default() -> Options { Options { trait_: None, fond: None, teinte: None, epais: 0.4, tiret: None, debut: false, fin: false, op_trait: 1.0, op_fond: 1.0, place: O, ecart: 0.12, arrondi: 0.0, tour: 0.0, echelle: 1.0, police: 33.7 } } }

/// Coupe à la profondeur zéro des accolades, crochets et parenthèses.
fn coupe(s: &str, sep: char) -> Vec<&str> {
    let (mut p, mut d, mut r) = (0i32, 0, Vec::new());
    let mut echappe = false;
    for (i, c) in s.char_indices() {
        if echappe { echappe = false; continue; }
        match c { '\\' => echappe = true, '{' | '[' | '(' => p += 1, '}' | ']' | ')' => p -= 1, c if c == sep && p == 0 => { r.push(&s[d..i]); d = i + c.len_utf8(); } _ => {} }
    }
    r.push(&s[d..]);
    r
}
/// Lit un bloc délimité en tête de `s` ; rend son contenu et la suite.
fn bloc(s: &str, o: char, f: char) -> Option<(&str, &str)> {
    let s = s.trim_start();
    if !s.starts_with(o) { return None; }
    let mut p = 0;
    for (i, c) in s.char_indices() { if c == o { p += 1; } else if c == f { p -= 1; if p == 0 { return Some((&s[1..i], &s[i + 1..])); } } }
    None
}

impl Machine {
    fn mesure_tikz(&self, s: &str) -> Res<f64> {
        let s = s.trim();
        let (n, k) = [("cm", 1.0), ("mm", 0.1), ("pt", 0.035_146), ("em", 0.351), ("ex", 0.15)].iter().find_map(|(u, k)| s.strip_suffix(u).map(|n| (n, *k))).unwrap_or((s, 1.0));
        let n = n.trim().trim_start_matches('{').trim_end_matches('}');
        match n.parse::<f64>() {
            // Au-delà, une grille ou un tireté demanderait des millions de traits.
            Ok(x) if x.abs() <= 1e5 => Ok(x * k),
            Ok(x) if x.is_finite() => self.faute(format!("TikZ : « {s} » est trop grand.")),
            _ => self.faute(format!("TikZ : « {s} » n'est pas un nombre.")),
        }
    }
    fn couleur_tikz(&mut self, s: &str) -> Option<Couleur> {
        let mut m = s.trim().split('!');
        let nom = m.next()?.trim();
        let une = |x: &Machine, n: &str| match n { "blue" => Some(x.teinte("BLUE")), "red" => Some(x.teinte("RED")), "green" => Some(x.teinte("GREEN")), "orange" => Some(x.teinte("ORANGE")), "purple" | "violet" => Some(x.teinte("PURPLE")), "teal" | "cyan" => Some(x.teinte("TEAL")), "yellow" => Some(x.teinte("YELLOW")), "brown" => Some(x.teinte("LIGHT_BROWN")), "pink" | "magenta" => Some(x.teinte("PINK")), "gray" => Some(x.teinte("GRAY_B")), "lightgray" => Some(x.teinte("GRAY_D")), "darkgray" => Some(x.teinte("GRAY_A")), "black" => Some(x.encre()), "white" => Some(x.fond), n => hexa(n) };
        let mut c = une(self, nom)?;
        while let Some(p) = m.next() { let t = p.trim().parse::<f32>().ok()? / 100.0; let autre = m.next().and_then(|n| une(self, n.trim())).unwrap_or(self.fond); c = melange(autre, c, t); }
        Some(c)
    }
    fn options_tikz(&mut self, s: &str, mut o: Options) -> Res<Options> {
        for x in coupe(s, ',') {
            let x = x.trim();
            if x.is_empty() { continue; }
            let (k, v) = x.split_once('=').map_or((x, ""), |(k, v)| (k.trim(), v.trim()));
            let largeur = |n: &str| Some(match n { "ultra thin" => 0.1, "very thin" => 0.2, "thin" => 0.4, "semithick" => 0.6, "thick" => 0.8, "very thick" => 1.2, "ultra thick" => 1.6, _ => return None });
            if let Some(w) = largeur(x) { o.epais = w; continue; }
            // « above left=2pt » : la place, puis l'écart.
            let mots: Vec<&str> = k.split_whitespace().collect();
            if !mots.is_empty() && mots.iter().all(|m| ["above", "below", "left", "right"].contains(m)) { o.place = mots.iter().fold(O, |p, m| plus(p, match *m { "above" => [0.0, 1.0, 0.0], "below" => [0.0, -1.0, 0.0], "left" => [-1.0, 0.0, 0.0], _ => [1.0, 0.0, 0.0] })); if !v.is_empty() { o.ecart = self.mesure_tikz(v)? + 0.08; } continue; }
            match k {
                "->" | "-stealth" | "-latex" | "-Stealth" => o.fin = true,
                "<-" => o.debut = true,
                "<->" => (o.debut, o.fin) = (true, true),
                "-" => (o.debut, o.fin) = (false, false),
                "dashed" => o.tiret = Some((0.105, 0.5)),
                "densely dashed" => o.tiret = Some((0.105, 0.6)),
                "dotted" => o.tiret = Some((0.05, 0.3)),
                "solid" => o.tiret = None,
                "line width" => o.epais = self.mesure_tikz(v)? / 0.035_146,
                "opacity" => { let x = self.mesure_tikz(v)?; (o.op_trait, o.op_fond) = (x, x); }
                "fill opacity" => o.op_fond = self.mesure_tikz(v)?,
                "draw opacity" => o.op_trait = self.mesure_tikz(v)?,
                "rounded corners" => o.arrondi = if v.is_empty() { 0.14 } else { self.mesure_tikz(v)? },
                "rotate" => o.tour = self.mesure_tikz(v)?.to_radians(),
                "scale" => o.echelle = self.mesure_tikz(v)?,
                "draw" if v.is_empty() => o.trait_ = o.teinte.or(Some(self.encre())),
                "draw" | "fill" | "color" | "text" => match self.couleur_tikz(v) { Some(c) => match k { "draw" => o.trait_ = Some(c), "fill" => o.fond = Some(c), _ => { o.teinte = Some(c); if o.trait_.is_some() { o.trait_ = Some(c); } } }, None if v == "none" => if k == "fill" { o.fond = None; } else { o.trait_ = None; }, None => return self.faute(format!("TikZ : couleur « {v} » inconnue.")) },
                "font" => o.police *= if v.contains("footnotesize") || v.contains("scriptsize") { 0.8 } else if v.contains("small") { 0.9 } else if v.contains("Large") { 1.44 } else if v.contains("large") { 1.2 } else { 1.0 },
                "midway" | "pos" | "circle" | "inner sep" | "minimum size" | "outer sep" | ">" | "line cap" | "line join" | "anchor" | "x" | "y" | "baseline" | "samples" | "sloped" | "step" => {}
                _ => match self.couleur_tikz(x) { Some(c) => { o.teinte = Some(c); if o.trait_.is_some() { o.trait_ = Some(c); } if o.fond.is_some() { o.fond = Some(c); } } None => self.avise(format!("TikZ : l'option « {x} » n'a pas d'effet ici.")) },
            }
        }
        Ok(o)
    }
    fn point_tikz(&self, s: &str, noms: &HashMap<String, P3>) -> Res<P3> {
        let s = s.trim();
        if let Some(p) = noms.get(s) { return Ok(*p); }
        for (m, vertical) in [("|-", true), ("-|", false)] { if let Some((a, b)) = s.split_once(m) { let (a, b) = (self.point_tikz(a, noms)?, self.point_tikz(b, noms)?); return Ok(if vertical { [a[0], b[1], 0.0] } else { [b[0], a[1], 0.0] }); } }
        if let Some((t, r)) = s.split_once(':') { let (t, r) = (self.mesure_tikz(t)?.to_radians(), self.mesure_tikz(r)?); return Ok([r * t.cos(), r * t.sin(), 0.0]); }
        let l = coupe(s, ',');
        if l.len() < 2 { return self.faute(format!("TikZ : le point « {s} » n'est pas défini.")); }
        Ok([self.mesure_tikz(l[0])?, self.mesure_tikz(l[1])?, if l.len() > 2 { self.mesure_tikz(l[2])? } else { 0.0 }])
    }
    fn noeud_tikz(&mut self, s: &str, p: P3, o: &Options) -> Res<Option<Id>> {
        if s.trim().is_empty() { return Ok(None); }
        let i = self.formule(&[s.replace("\\\\", " ").into()], o.police * o.echelle, true)?;
        let c = o.teinte.unwrap_or(self.encre());
        self.colorie(i, &[c], true, true);
        let t = self.monde.taille(i);
        let d = [0, 1].map(|k| o.place[k] * (t[k] / 2.0 + if o.place[0] * o.place[1] != 0.0 { 0.7 * o.ecart } else { o.ecart }));
        self.monde.va(i, plus(p, [d[0], d[1], 0.0]));
        if o.tour != 0.0 { self.monde.tourne(i, o.tour, DEVANT, p); }
        if let Some(f) = o.fond { let (t, c) = (self.monde.taille(i), self.monde.centre(i)); let mut r = self.vierge("Rectangle", rectangle(t[0] + 0.2, t[1] + 0.2)); (r.style.fond, r.style.opacite_fond, r.style.epaisseur) = (f, o.op_fond, 0.0); let r = self.monde.ajoute(r); self.monde.deplace(r, c); return Ok(Some(self.groupe(vec![r, i]))); }
        Ok(Some(i))
    }

    pub fn tikz(&mut self, code: &str) -> Res<Id> {
        let sans: String = code.lines().map(|l| match l.find('%') { Some(k) if !l[..k].ends_with('\\') => &l[..k], _ => l }).collect::<Vec<_>>().join("\n");
        let mut s = sans.trim();
        let mut base = Options::default();
        if let Some(r) = s.strip_prefix("\\begin{tikzpicture}") { s = r.trim_end().strip_suffix("\\end{tikzpicture}").unwrap_or(r); if let Some((o, r)) = bloc(s, '[', ']') { base = self.options_tikz(o, base)?; s = r; } }
        let echelle = base.echelle;
        base.echelle = 1.0;
        let mut noms: HashMap<String, P3> = HashMap::new();
        let mut tout = Vec::new();
        for i in coupe(s, ';') {
            let i = i.trim();
            if i.is_empty() { continue; }
            self.pas(50)?;
            let n = i[1..].find(|c: char| !c.is_ascii_alphabetic()).map_or(i.len(), |k| k + 1);
            let (cmd, mut reste) = (&i[..n], &i[n..]);
            let mut o = base.clone();
            match cmd { "\\draw" => o.trait_ = Some(self.encre()), "\\fill" => o.fond = Some(self.encre()), "\\filldraw" => (o.trait_, o.fond) = (Some(self.encre()), Some(self.encre())), "\\path" | "\\node" | "\\coordinate" => {} _ => return self.faute(format!("TikZ : « {} » n'est pas pris en charge ici ; utilisez une boucle Python ou les objets de Manim.", cmd.chars().take(20).collect::<String>())) }
            if let Some((x, r)) = bloc(reste, '[', ']') { o = self.options_tikz(x, o)?; reste = r; }
            if cmd == "\\node" || cmd == "\\coordinate" {
                let (mut p, mut nom) = (O, None);
                reste = reste.trim_start();
                if let Some((x, r)) = bloc(reste, '(', ')') { nom = Some(x.trim().to_string()); reste = r.trim_start(); }
                if let Some((x, r)) = bloc(reste, '[', ']') { o = self.options_tikz(x, o)?; reste = r.trim_start(); }
                if let Some(r) = reste.strip_prefix("at") { let Some((x, r)) = bloc(r, '(', ')') else { return self.faute("TikZ : un point est attendu après « at ».") }; p = fois(self.point_tikz(x, &noms)?, 1.0); reste = r; }
                if let Some(k) = nom { noms.insert(k, p); }
                if cmd == "\\node" { let Some((t, _)) = bloc(reste, '{', '}') else { return self.faute("TikZ : le texte du nœud manque.") }; if let Some(i) = self.noeud_tikz(t, p, &o)? { tout.push(i); } }
                continue;
            }
            tout.push(self.chemin_tikz(reste, &o, &noms)?);
        }
        let g = self.groupe(tout);
        if (echelle - 1.0).abs() > 1e-9 { self.monde.echelle(g, [echelle; 3], O); }
        Ok(g)
    }

    fn chemin_tikz(&mut self, s: &str, o: &Options, noms: &HashMap<String, P3>) -> Res<Id> {
        let (mut l, mut noeuds): (Vec<P3>, Vec<Id>) = (Vec::new(), Vec::new());
        let (mut ici, mut debut, mut avant) = (O, O, O);
        let mut s = s.trim();
        // Lien en attente : segment, équerre, ou courbe avec ses poignées.
        enum Lien { Rien, Droit, Equerre(bool), Courbe(P3, P3), Arc(f64) }
        let mut lien = Lien::Rien;
        while !s.is_empty() {
            let relatif = if let Some(r) = s.strip_prefix("++") { s = r; 2 } else if let Some(r) = s.strip_prefix('+') { s = r; 1 } else { 0 };
            if s.starts_with('(') || s.starts_with("cycle") {
                let p = if let Some(r) = s.strip_prefix("cycle") { s = r.trim_start(); debut } else { let Some((x, r)) = bloc(s, '(', ')') else { return self.faute("TikZ : parenthèse non fermée.") }; s = r.trim_start(); let p = self.point_tikz(x, noms)?; if relatif > 0 { plus(ici, p) } else { p } };
                avant = ici;
                match std::mem::replace(&mut lien, Lien::Rien) {
                    Lien::Rien => debut = p,
                    Lien::Droit => l.extend(geo::segment(ici, p)),
                    Lien::Equerre(v) => { let c = if v { [ici[0], p[1], 0.0] } else { [p[0], ici[1], 0.0] }; l.extend(geo::brisee(&[ici, c, p], false)); }
                    Lien::Courbe(a, b) => l.extend([ici, a, b, p]),
                    Lien::Arc(t) => l.extend(super::formes::arc_entre(ici, p, t)),
                }
                if relatif != 1 { ici = p; }
                continue;
            }
            if let Some(r) = s.strip_prefix("--") { lien = Lien::Droit; s = r.trim_start(); continue; }
            if let Some(r) = s.strip_prefix("|-") { lien = Lien::Equerre(true); s = r.trim_start(); continue; }
            if let Some(r) = s.strip_prefix("-|") { lien = Lien::Equerre(false); s = r.trim_start(); continue; }
            if let Some(r) = s.strip_prefix("..") {
                let Some(r) = r.trim_start().strip_prefix("controls") else { return self.faute("TikZ : « controls » est attendu après « .. ».") };
                let Some((a, r)) = bloc(r, '(', ')') else { return self.faute("TikZ : un point de contrôle est attendu.") };
                let a = self.point_tikz(a, noms)?;
                let (b, r) = match r.trim_start().strip_prefix("and") { Some(r) => { let Some((b, r)) = bloc(r, '(', ')') else { return self.faute("TikZ : un point de contrôle est attendu.") }; (self.point_tikz(b, noms)?, r) } None => (a, r) };
                lien = Lien::Courbe(a, b);
                s = r.trim_start().strip_prefix("..").unwrap_or(r).trim_start();
                continue;
            }
            let n = s.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(s.len());
            let (mot, r) = (&s[..n], s[n..].trim_start());
            match mot {
                "to" => { s = r; lien = Lien::Droit; if let Some((x, r)) = bloc(s, '[', ']') { for y in coupe(x, ',') { let (k, v) = y.split_once('=').map_or((y.trim(), "30"), |(k, v)| (k.trim(), v.trim())); let t = 2.0 * self.mesure_tikz(if k.starts_with("bend") { v } else { "0" })?.to_radians(); match k { "bend left" => lien = Lien::Arc(-t), "bend right" => lien = Lien::Arc(t), _ => {} } } s = r.trim_start(); } }
                "circle" | "ellipse" => {
                    let (a, b, r) = if let Some((x, r)) = bloc(r, '(', ')') { let (a, b) = x.split_once("and").unwrap_or((x, x)); (self.mesure_tikz(a)?, self.mesure_tikz(b)?, r) } else if let Some((x, r)) = bloc(r, '[', ']') { let v = x.split_once('=').map_or("1", |x| x.1); let v = self.mesure_tikz(v)?; (v, v, r) } else { return self.faute("TikZ : le rayon du cercle manque.") };
                    l.extend(geo::arc(O, 1.0, 0.0, TAU).iter().map(|p| [ici[0] + a * p[0], ici[1] + b * p[1], 0.0]));
                    s = r.trim_start();
                }
                "arc" => {
                    let Some((x, r)) = bloc(r, '(', ')') else { return self.faute("TikZ : écrivez arc (début:fin:rayon).") };
                    let v = x.split(':').map(|x| self.mesure_tikz(x)).collect::<Res<Vec<_>>>()?;
                    if v.len() != 3 { return self.faute("TikZ : écrivez arc (début:fin:rayon)."); }
                    let (a, b) = (v[0].to_radians(), v[1].to_radians());
                    let c = moins(ici, [v[2] * a.cos(), v[2] * a.sin(), 0.0]);
                    let q = geo::arc(c, v[2], a, b - a);
                    ici = q[q.len() - 1];
                    l.extend(q);
                    s = r.trim_start();
                }
                "rectangle" | "grid" => {
                    let mut r = r;
                    let mut pas = 1.0;
                    if let Some((x, q)) = bloc(r, '[', ']') { if let Some((_, v)) = x.split_once('=') { pas = self.mesure_tikz(v)?; } r = q.trim_start(); }
                    let rel = r.starts_with("++");
                    let Some((x, r)) = bloc(r.trim_start_matches('+'), '(', ')') else { return self.faute("TikZ : le coin opposé manque.") };
                    let p = self.point_tikz(x, noms)?;
                    let p = if rel { plus(ici, p) } else { p };
                    if mot == "grid" {
                        if !(pas > 1e-6) { return self.faute("TikZ : ce quadrillage est trop serré."); }
                        let bornes = |k: usize| ((ici[k].min(p[k]) / pas - 1e-6).ceil() as i64, (ici[k].max(p[k]) / pas + 1e-6).floor() as i64);
                        if (bornes(0).1 - bornes(0).0) + (bornes(1).1 - bornes(1).0) > 2000 { return self.faute("TikZ : ce quadrillage est trop serré."); }
                        for i in bornes(0).0..=bornes(0).1 { let x = i as f64 * pas; l.extend(geo::segment([x, ici[1], 0.0], [x, p[1], 0.0])); }
                        for i in bornes(1).0..=bornes(1).1 { let y = i as f64 * pas; l.extend(geo::segment([ici[0], y, 0.0], [p[0], y, 0.0])); }
                    } else if o.arrondi > 0.0 { let c = geo::entre(ici, p, 0.5); l.extend(super::formes::arrondi((p[0] - ici[0]).abs(), (p[1] - ici[1]).abs(), o.arrondi).iter().map(|q| plus(*q, c))); } else { l.extend(geo::brisee(&[ici, [p[0], ici[1], 0.0], p, [ici[0], p[1], 0.0]], true)); }
                    ici = p;
                    s = r.trim_start();
                }
                "node" => {
                    let mut r = r;
                    let mut op = Options { trait_: None, fond: None, teinte: o.teinte.or(o.trait_), tour: 0.0, ..o.clone() };
                    let mut part = None;
                    if let Some((x, q)) = bloc(r, '[', ']') { op = self.options_tikz(x, op)?; for y in coupe(x, ',') { let y = y.trim(); if y == "midway" { part = Some(0.5); } else if let Some(v) = y.strip_prefix("pos=") { part = Some(self.mesure_tikz(v)?); } } r = q.trim_start(); }
                    if let Some((_, q)) = bloc(r, '(', ')') { r = q.trim_start(); }
                    let Some((t, q)) = bloc(r, '{', '}') else { return self.faute("TikZ : le texte du nœud manque.") };
                    // Un nœud placé avant l'arrivée vise le segment en cours.
                    let p = match part { Some(k) => geo::entre(avant, ici, k), None => ici };
                    if let Some(i) = self.noeud_tikz(t, p, &op)? { noeuds.push(i); }
                    s = q.trim_start();
                }
                _ => return self.faute(format!("TikZ : « {} » n'est pas pris en charge ici.", s.chars().take(16).collect::<String>())),
            }
        }
        let (epais, pas) = (o.epais * 3.5, 0.035_146 * 6.0 * (0.8 + 0.4 * o.epais));
        let mut morceaux = Vec::new();
        if let Some(c) = o.fond { let mut x = self.vierge("VMobject", l.clone()); (x.style.fond, x.style.opacite_fond, x.style.epaisseur) = (c, o.op_fond, 0.0); if let (Some(t), None, false, false) = (o.trait_, o.tiret, o.debut, o.fin) { (x.style.trait_, x.style.epaisseur, x.style.opacite) = (t, epais, o.op_trait); } morceaux.push(self.monde.ajoute(x)); }
        if let Some(c) = o.trait_ && (o.fond.is_none() || o.tiret.is_some() || o.debut || o.fin) {
            let mut pointes = Vec::new();
            for (oui, au_debut) in [(o.fin, false), (o.debut, true)] {
                if !oui || l.is_empty() { continue; }
                let n = geo::longueur(&l);
                let Some((bout, _)) = geo::point_a(&l, if au_debut { 0.0 } else { 1.0 }) else { continue };
                let Some((base, _)) = geo::point_a(&l, if au_debut { pas / n } else { 1.0 - pas / n }) else { continue };
                if distance(bout, base) > 1e-9 { pointes.push(pointe(bout, unitaire(moins(bout, base)), pas)); }
                let k = 0.8 * pas / n;
                l = if au_debut { geo::portion(&l, k, 1.0) } else { geo::portion(&l, 0.0, 1.0 - k) };
            }
            let traces: Vec<P3> = match o.tiret { Some((d, r)) => geo::sous_chemins(&l).into_iter().flat_map(|g| { let n = (geo::longueur(&l[g.clone()]) / d * r).ceil().max(1.0) as usize; tirets(&l[g], n, r) }).flatten().collect(), None => l };
            let mut x = self.vierge("VMobject", traces);
            (x.style.trait_, x.style.epaisseur, x.style.opacite) = (c, epais, o.op_trait);
            morceaux.push(self.monde.ajoute(x));
            for p in pointes { let mut x = self.vierge("ArrowTip", p); (x.style.fond, x.style.opacite_fond, x.style.epaisseur) = (c, o.op_trait, 0.0); morceaux.push(self.monde.ajoute(x)); }
        }
        morceaux.extend(noeuds);
        Ok(if morceaux.len() == 1 { morceaux[0] } else { self.groupe(morceaux) })
    }
}
