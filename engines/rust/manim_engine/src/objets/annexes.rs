//! Objets complémentaires de Manim : étiquettes encadrées, bord animé, code, nuages de points, pixels, dessins SVG.
use super::formes::{GAUCHE, HAUT, arrondi, rectangle};
use crate::couleurs::{Couleur, melange};
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::valeurs::{Valeur, vecteur};
use crate::scene::allures::douce;
use crate::scene::geometrie::{self as geo, O, P3, distance, moins, plus};
use crate::scene::objet::Id;
use std::f64::consts::TAU;
use std::rc::Rc;

/// Petit rond en quatre courbes : un nuage en compte des milliers.
fn grain(p: P3, r: f64) -> [P3; 16] {
    let k = 0.552_285 * r;
    let q = |x: f64, y: f64| plus(p, [x, y, 0.0]);
    [q(r, 0.0), q(r, k), q(k, r), q(0.0, r), q(0.0, r), q(-k, r), q(-r, k), q(-r, 0.0), q(-r, 0.0), q(-r, -k), q(-k, -r), q(0.0, -r), q(0.0, -r), q(k, -r), q(r, -k), q(r, 0.0)]
}
const GRAINS_MAX: usize = 20_000;

/// Point intérieur le plus loin du bord, et sa distance : la place d'une étiquette.
fn coeur(bords: &[Vec<P3>]) -> (P3, f64) {
    let cotes: Vec<(P3, P3)> = bords.iter().flat_map(|l| (0..l.len()).map(|i| (l[i], l[(i + 1) % l.len()]))).collect();
    let marge = |p: P3| {
        let (mut dedans, mut d) = (false, f64::INFINITY);
        for (a, b) in &cotes {
            if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] { dedans = !dedans; }
            let u = moins(*b, *a);
            let t = (geo::scalaire(moins(p, *a), u) / geo::scalaire(u, u).max(1e-18)).clamp(0.0, 1.0);
            d = d.min(distance(p, geo::entre(*a, *b, t)));
        }
        if dedans { d } else { -d }
    };
    let tous = || bords.iter().flatten();
    let borne = |k: usize, f: fn(f64, f64) -> f64, d: f64| tous().map(|p| p[k]).fold(d, f);
    let (mut a, mut b) = ([borne(0, f64::min, f64::INFINITY), borne(1, f64::min, f64::INFINITY)], [borne(0, f64::max, f64::NEG_INFINITY), borne(1, f64::max, f64::NEG_INFINITY)]);
    let mut m = ([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, 0.0], f64::NEG_INFINITY);
    // Un quadrillage, resserré autour du meilleur point.
    for _ in 0..7 {
        let n = 24;
        let d = [(b[0] - a[0]) / f64::from(n), (b[1] - a[1]) / f64::from(n)];
        for i in 0..=n { for j in 0..=n { let p = [a[0] + d[0] * f64::from(i), a[1] + d[1] * f64::from(j), 0.0]; let x = marge(p); if x > m.1 + 1e-9 { m = (p, x); } } }
        (a, b) = ([m.0[0] - 1.5 * d[0], m.0[1] - 1.5 * d[1]], [m.0[0] + 1.5 * d[0], m.0[1] + 1.5 * d[1]]);
    }
    m
}

const MOTS: &[&str] = &["False", "None", "True", "and", "as", "assert", "async", "await", "break", "class", "continue", "def", "del", "elif", "else", "except", "finally", "for", "from", "global", "if", "import", "in", "is", "lambda", "nonlocal", "not", "or", "pass", "raise", "return", "try", "while", "with", "yield", "let", "const", "function", "var", "new", "int", "float", "void", "double", "char", "bool", "fn", "pub", "use", "struct", "impl", "Algorithme", "Variables", "Début", "Fin", "Si", "Alors", "Sinon", "Pour", "TantQue", "Afficher", "Lire"];
#[derive(Clone, Copy, PartialEq, Debug)]
enum Encre { Simple, Mot, Texte, Nombre, Note, Appel }
/// Nature de chaque signe d'une ligne de code.
fn colore(l: &str) -> Vec<(char, Encre)> {
    let c: Vec<char> = l.chars().collect();
    let (mut r, mut i) = (Vec::with_capacity(c.len()), 0);
    while i < c.len() {
        let d = i;
        let nature = match c[i] {
            '#' => { i = c.len(); Encre::Note }
            '/' if c.get(i + 1) == Some(&'/') && !l.contains(" // ") => { i = c.len(); Encre::Note }
            q @ ('"' | '\'') if c[i + 1..].contains(&q) => { i += 1; while i < c.len() && c[i] != q { i += if c[i] == '\\' { 2 } else { 1 }; } i = (i + 1).min(c.len()); Encre::Texte }
            x if x.is_ascii_digit() => { while i < c.len() && (c[i].is_alphanumeric() || c[i] == '.') { i += 1; } Encre::Nombre }
            x if x.is_alphabetic() || x == '_' => {
                while i < c.len() && (c[i].is_alphanumeric() || c[i] == '_') { i += 1; }
                let m: String = c[d..i].iter().collect();
                if MOTS.contains(&&*m) { Encre::Mot } else if c.get(i) == Some(&'(') { Encre::Appel } else { Encre::Simple }
            }
            _ => { i += 1; Encre::Simple }
        };
        r.extend(c[d..i].iter().map(|x| (*x, nature)));
    }
    r
}

impl Machine {
    fn cree(&mut self, n: &str, p: Vec<Valeur>, a: Args) -> Res<Id> { let v = self.interne(&n.into(), &mut Args { p, n: a.n })?; self.objet(&v) }
    /// Texte sur un fond de papier, avec ou sans cadre.
    fn etiquette_encadree(&mut self, a: &mut Args) -> Res<Id> {
        let v = a.prend("label").unwrap_or(Valeur::Rien);
        let mut c = { let v = a.nomme("label_config"); self.reglages(v)? };
        let police = self.arg_nombre(&mut c, "font_size", 48.0)?;
        let e = match v { Valeur::Objet(i) => i, v => { let s = self.chaine(&v)?; self.formule(&[s], police, false)? } };
        self.habille(e, &mut c)?;
        let (t, p, papier, encre) = (self.monde.taille(e), self.monde.centre(e), self.fond, self.encre());
        let mut l = Vec::new();
        for (nom, fond) in [("box_config", 1.0), ("frame_config", 0.0)] {
            let v = a.nomme(nom);
            if fond == 0.0 && v.is_none() { continue; }
            let mut c = self.reglages(v)?;
            let (m, r) = (self.arg_nombre(&mut c, "buff", 0.12)?, self.arg_nombre(&mut c, "corner_radius", 0.08)?);
            let (w, h) = (t[0] + 2.0 * m, t[1] + 2.0 * m);
            let mut o = self.vierge("Rectangle", arrondi(w, h, r.min(w / 2.0).min(h / 2.0)));
            (o.style.fond, o.style.opacite_fond, o.style.trait_, o.style.epaisseur) = (papier, fond, encre, if fond == 0.0 { 1.5 } else { 0.0 });
            let i = self.monde.ajoute(o);
            self.habille(i, &mut c)?;
            self.monde.va(i, p);
            l.push(i);
        }
        l.insert(1, e);
        Ok(self.groupe(l))
    }

    pub fn annexes(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let i = match n {
            "Label" => { let i = self.etiquette_encadree(a)?; self.habille(i, a)?; i }
            "LabeledPolygram" => {
                let sommets = std::mem::take(&mut a.p);
                let mut l = Vec::new();
                for g in &sommets { let e = self.elements(g)?; l.push(e.iter().map(|v| self.point(v)).collect::<Res<Vec<_>>>()?); }
                if l.is_empty() || l.iter().any(|g| g.len() < 3) { return self.faute("LabeledPolygram attend un contour d'au moins trois points, entre crochets."); }
                a.nomme("precision");
                let (p, r) = coeur(&l);
                let e = self.etiquette_encadree(a)?;
                self.monde.va(e, p);
                let i = self.cree("Polygram", sommets, std::mem::take(a))?;
                self.monde.m(i).enfants.push(e);
                for (n, v) in [("pole", vecteur(p)), ("radius", Valeur::Reel(r)), ("label", Valeur::Objet(e))] { self.pose_attribut_de(i, n, v); }
                i
            }
            "ArcPolygonFromArcs" => {
                let arcs = self.objets(a)?;
                let mut l: Vec<P3> = Vec::new();
                for i in &arcs { let q = self.monde.o(*i).points.clone(); if q.len() < 4 { return self.faute("ArcPolygonFromArcs attend des arcs."); } if let Some(p) = l.last().copied() && distance(p, q[0]) > 1e-6 { l.extend(geo::segment(p, q[0])); } l.extend(q.iter()); }
                if let (Some(p), Some(q)) = (l.last().copied(), l.first().copied()) && distance(p, q) > 1e-6 { l.extend(geo::segment(p, q)); }
                if l.is_empty() { return self.faute("ArcPolygonFromArcs attend au moins un arc."); }
                let i = self.trace("ArcPolygon", l, a)?;
                self.pose_attribut_de(i, "arcs", crate::langage::valeurs::liste(arcs.into_iter().map(Valeur::Objet).collect()));
                i
            }
            "AnimatedBoundary" => {
                let o = self.arg_objet(a, "vmobject")?;
                let l = match a.prend("colors") { Some(v) => self.couleurs(&v)?, None => ["BLUE_D", "BLUE_B", "BLUE_E", "GRAY_BROWN"].map(|n| self.teinte(n)).to_vec() };
                let (w, v) = (self.arg_nombre(a, "max_stroke_width", 3.0)?, self.arg_nombre(a, "cycle_rate", 0.5)?);
                let retour = self.arg_vrai(a, "back_and_forth", true);
                for k in ["draw_rate_func", "fade_rate_func"] { a.nomme(k); }
                let deux = [0, 1].map(|_| { let c = self.monde.copie(o); for j in self.monde.famille(c) { self.monde.m(j).suiveurs.clear(); } self.monde.styles(c, |s| { s.opacite_fond = 0.0; s.epaisseur = 0.0; s.opacite = 1.0; }); c });
                let i = self.groupe(deux.to_vec());
                let mut r = vec![Valeur::Objet(o), Valeur::Reel(w), Valeur::Reel(v), Valeur::Bool(retour)];
                r.extend(l.into_iter().map(Valeur::Couleur));
                self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((Valeur::Tuple(Rc::new(r)), "__borde".into()))), true));
                i
            }
            "Code" => self.code(a)?,
            "PMobject" | "PointCloudDot" => {
                let nuage = n == "PointCloudDot";
                let c = if nuage { self.place_point(a, "center", O)? } else { O };
                let (rayon, densite) = if nuage { (self.place_nombre(a, "radius", 2.0)?, self.arg_nombre(a, "density", 10.0)?) } else { (0.0, 0.0) };
                let w = self.arg_nombre(a, "stroke_width", if nuage { 2.0 } else { 4.0 })?;
                let mut p = Vec::new();
                if nuage {
                    if !(rayon > 0.0 && densite > 0.0) || (rayon * densite).powi(2) * 3.2 > GRAINS_MAX as f64 { return self.faute(format!("Ce nuage est vide ou dépasse {GRAINS_MAX} points : changez « radius » ou « density ».")); }
                    let e = 1.0 / densite;
                    for k in 1..(rayon * densite - 1e-9).ceil() as usize { let r = k as f64 * e; let m = ((TAU * (r + e) / e) as usize).max(1); p.extend((0..m).map(|j| { let t = TAU * j as f64 / m as f64; plus(c, [r * t.cos(), r * t.sin(), 0.0]) })); }
                    p.push(c);
                }
                let t = self.teinte("YELLOW");
                let mut o = self.vierge("PMobject", Vec::new());
                (o.style.trait_, o.style.fond, o.style.epaisseur, o.style.opacite_fond, o.valeur) = (t, t, 0.0, 1.0, 0.006 * w);
                let i = self.monde.ajoute(o);
                self.seme(i, &p)?;
                self.habille(i, a)?;
                i
            }
            "PGroup" => { let l = self.objets(a)?; if l.iter().any(|j| !matches!(self.monde.o(*j).classe, "PMobject")) { return self.faute("PGroup ne réunit que des nuages de points (PMobject)."); } let i = self.groupe(l); self.habille(i, a)?; i }
            "ImageMobject" => self.pixels(a)?,
            "SVGMobject" | "VMobjectFromSVGPath" => {
                let v = a.prend(if n == "SVGMobject" { "file_name" } else { "path_obj" }).unwrap_or(Valeur::Rien);
                let s = self.chaine(&v)?;
                if n == "VMobjectFromSVGPath" {
                    for k in ["long_lines", "should_subdivide_sharp_curves", "should_remove_null_curves"] { a.nomme(k); }
                    let l = super::svg::chemin(&s).or_else(|m| self.faute(m))?;
                    // Comme Manim, l'axe vertical du SVG descend ; ici, il monte.
                    self.trace("VMobject", l.into_iter().map(|p| [p[0], -p[1], 0.0]).collect(), a)?
                } else {
                    if !s.trim_start().starts_with('<') { return self.faute("Une scène ne lit aucun fichier : donnez à SVGMobject le texte du dessin, SVGMobject(\"<svg …>…</svg>\")."); }
                    let h = match a.nomme("height") { Some(Valeur::Rien) => None, Some(v) => Some(self.nombre(&v)?), None => Some(2.0) };
                    let w = match a.nomme("width") { Some(Valeur::Rien) | None => None, Some(v) => Some(self.nombre(&v)?) };
                    for k in ["should_center", "use_svg_cache", "path_string_config", "svg_default"] { a.nomme(k); }
                    let i = self.svg(&s)?;
                    let t = self.monde.taille(i);
                    let k = match (w, h) { (Some(w), _) if t[0] > 1e-9 => w / t[0], (_, Some(h)) if t[1] > 1e-9 => h / t[1], _ => 1.0 };
                    self.monde.echelle(i, [k; 3], O);
                    self.monde.va(i, O);
                    self.habille(i, a)?;
                    i
                }
            }
            "LogBase" => { let b = self.place_nombre(a, "base", 10.0)?; if !(b > 1.0) { return self.faute("La base d'une échelle logarithmique doit dépasser 1."); } let c = a.prend("custom_labels").is_none_or(|v| v.vrai()); return Ok(Some(Valeur::Tuple(Rc::new(vec![crate::langage::valeurs::texte("LogBase"), Valeur::Reel(b), Valeur::Bool(c)])))); }
            _ => return Ok(None),
        };
        Ok(Some(Valeur::Objet(i)))
    }

    /// Bord qui se redessine sans fin, d'une couleur à la suivante, pendant que le précédent s'efface.
    pub fn borde(&mut self, i: Id, o: &Valeur, dt: f64) -> Res<()> {
        let l = self.elements(o)?;
        let (cible, w, v, retour) = (self.objet(&l[0])?, self.nombre(&l[1])?, self.nombre(&l[2])?, l[3].vrai());
        let t = self.monde.o(i).valeur + dt;
        self.monde.m(i).valeur = t;
        if self.brouillon { return Ok(()); }
        let teintes = l[4..].iter().map(|c| self.couleur(c)).collect::<Res<Vec<_>>>()?;
        let tour = t * v;
        let (k, u) = (tour as usize, douce(tour.fract()));
        let (vient, part) = (self.monde.o(i).enfants[0], self.monde.o(i).enfants[1]);
        let bornes = if retour && k % 2 == 1 { (1.0 - u, 1.0) } else { (0.0, u) };
        for (x, (a, b), c, e) in [(vient, bornes, k % teintes.len(), w), (part, (0.0, 1.0), (k + teintes.len() - 1) % teintes.len(), if tour >= 1.0 { (1.0 - u) * w } else { 0.0 })] {
            for (j, s) in self.monde.traces(cible).into_iter().zip(self.monde.famille(x).into_iter().filter(|j| self.monde.o(*j).classe != "VGroup").collect::<Vec<_>>()) {
                let q = geo::portion(&self.monde.o(j).points, a, b);
                let o = self.monde.m(s);
                (o.points, o.style.trait_, o.style.epaisseur) = (Rc::new(q), teintes[c], e);
            }
        }
        Ok(())
    }

    fn seme(&mut self, i: Id, l: &[P3]) -> Res<()> {
        let o = self.monde.o(i);
        if o.points.len() / 16 + l.len() > GRAINS_MAX { return self.faute(format!("Un nuage compte {GRAINS_MAX} points au plus.")); }
        let r = o.valeur;
        let mut p = (*o.points).clone();
        p.extend(l.iter().flat_map(|q| grain(*q, r)));
        self.monde.m(i).points = Rc::new(p);
        Ok(())
    }
    /// Méthodes d'un nuage de points ; `None` pour tout autre objet.
    pub fn methode_nuage(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        if self.monde.o(i).classe != "PMobject" { return Ok(None); }
        let milieu = |c: &[P3]| fois_deux(plus(c[0], c[7]));
        match n {
            "add_points" => {
                let v = a.prend("points").unwrap_or(Valeur::Rien);
                let l = self.elements(&v)?.iter().map(|p| self.point(p)).collect::<Res<Vec<_>>>()?;
                for k in ["rgbas", "alpha"] { a.nomme(k); }
                if let Some(v) = a.nomme("color") { let c = self.couleur(&v)?; self.colorie(i, &[c], true, true); }
                self.seme(i, &l)?;
            }
            // Un point sur `factor` reste.
            "thin_out" => { let k = self.place_nombre(a, "factor", 5.0)?.max(1.0) as usize; let l = self.monde.o(i).points.chunks_exact(16).step_by(k).flatten().copied().collect(); self.monde.m(i).points = Rc::new(l); }
            "filter_out" => {
                let f = a.prend("condition").unwrap_or(Valeur::Rien);
                let l = self.monde.o(i).points.clone();
                let mut r = Vec::with_capacity(l.len());
                for c in l.chunks_exact(16) { if !self.rappelle(&f, vec![vecteur(milieu(c))])?.vrai() { r.extend_from_slice(c); } }
                self.monde.m(i).points = Rc::new(r);
            }
            "get_all_points" | "get_points" => return Ok(Some(crate::langage::valeurs::liste(self.monde.o(i).points.chunks_exact(16).map(|c| vecteur(milieu(c))).collect()))),
            "get_num_points" => return Ok(Some(Valeur::Ent((self.monde.o(i).points.len() / 16) as i64))),
            _ => return Ok(None),
        }
        Ok(Some(Valeur::Objet(i)))
    }

    /// Image donnée par ses pixels : des nombres de 0 à 255, ou des triplets.
    fn pixels(&mut self, a: &mut Args) -> Res<Id> {
        let v = a.prend("filename_or_array").unwrap_or(Valeur::Rien);
        if matches!(v, Valeur::Texte(_)) { return self.faute("Une scène ne lit aucun fichier : ImageMobject accepte ici un tableau de pixels, par exemple [[0, 255], [255, 0]]."); }
        let hauteur = self.arg_nombre(a, "scale_to_resolution", 1080.0)?;
        for k in ["invert", "image_mode"] { a.nomme(k); }
        let lignes = self.elements(&v)?;
        let c = self.cadre[1] / hauteur.max(1.0);
        let mut e = Vec::new();
        for (j, l) in lignes.iter().enumerate() { for (i, x) in self.elements(l)?.iter().enumerate() {
            if e.len() >= 6400 { return self.faute("Cette image a trop de pixels : 6400 au plus."); }
            let t: Couleur = match (x.nombre(), x.nombres()) { (Some(g), _) => [(g / 255.0).clamp(0.0, 1.0) as f32; 3], (_, Some(l)) if l.len() >= 3 => [0, 1, 2].map(|k| (l[k] / 255.0).clamp(0.0, 1.0) as f32), _ => return self.faute("Un pixel est un nombre de 0 à 255, ou [rouge, vert, bleu].") };
            let mut o = self.vierge("Rectangle", rectangle(c, c).into_iter().map(|p| plus(p, [i as f64 * c, -(j as f64) * c, 0.0])).collect());
            // Un trait de même teinte ferme le jour entre deux pixels voisins.
            (o.style.fond, o.style.trait_, o.style.opacite_fond, o.style.epaisseur) = (t, t, 1.0, 0.4);
            e.push(self.monde.ajoute(o));
        } }
        if e.is_empty() { return self.faute("Cette image est vide."); }
        let i = self.groupe(e);
        self.monde.va(i, O);
        self.habille(i, a)?;
        Ok(i)
    }

    /// Programme colorié, à largeur fixe, sur une carte.
    fn code(&mut self, a: &mut Args) -> Res<Id> {
        let v = a.nomme("code_string").or_else(|| a.nomme("code")).or_else(|| a.prend("code_string"));
        if v.is_none() { return self.faute("Une scène ne lit aucun fichier : donnez le texte du programme, Code(code_string=\"…\")."); }
        let s = self.chaine(&v.unwrap())?;
        let tab = self.arg_nombre(a, "tab_width", 4.0)?.clamp(1.0, 16.0) as usize;
        let numeros = a.nomme("add_line_numbers").or_else(|| a.nomme("insert_line_no")).is_none_or(|v| v.vrai());
        let debut = self.arg_nombre(a, "line_numbers_from", 1.0)? as i64;
        let fenetre = a.nomme("background").is_some_and(|v| matches!(&v, Valeur::Texte(s) if &**s == "window"));
        for k in ["language", "formatter_style", "style", "font", "file_name", "code_file"] { a.nomme(k); }
        let mut paragraphe = { let v = a.nomme("paragraph_config"); self.reglages(v)? };
        let police = match a.nomme("font_size") { Some(v) => self.nombre(&v)?, None => self.arg_nombre(&mut paragraphe, "font_size", 24.0)? };
        let mut carte = { let v = a.nomme("background_config"); self.reglages(v)? };
        let marge = self.arg_nombre(&mut carte, "buff", 0.3)?;
        let em = police / 88.0;
        let (pas, saut) = (0.6 * em, 1.45 * em);
        let encre = self.encre();
        let gris = self.teinte("GRAY_C");
        let teinte = |m: &Machine, e: Encre| match e { Encre::Mot => m.teinte("PURPLE"), Encre::Texte => m.teinte("GREEN"), Encre::Nombre => m.teinte("ORANGE"), Encre::Note => m.teinte("GRAY_C"), Encre::Appel => m.teinte("BLUE"), Encre::Simple => m.encre() };
        let texte = s.trim_matches('\n').replace('\t', &" ".repeat(tab));
        let (mut lignes, mut num) = (Vec::new(), Vec::new());
        let large = texte.lines().map(|l| l.chars().count()).max().unwrap_or(0);
        for (j, l) in texte.lines().enumerate() {
            let y = -(j as f64) * saut;
            let mut e = Vec::new();
            for (k, (c, x)) in colore(l).into_iter().enumerate() {
                if c.is_whitespace() { continue; }
                let t = teinte(self, x);
                for g in self.lettre_code(c, em, [(k as f64 + 0.5) * pas, y, 0.0])? { self.colorie(g, &[t], true, true); e.push(g); }
            }
            lignes.push(self.groupe(e));
            if numeros {
                let n = (debut + j as i64).to_string();
                let mut e = Vec::new();
                for (k, c) in n.chars().enumerate() { for g in self.lettre_code(c, 0.85 * em, [(k as f64 - n.len() as f64 - 1.2) * pas, y, 0.0])? { self.colorie(g, &[gris], true, true); e.push(g); } }
                num.push(self.groupe(e));
            }
        }
        if lignes.is_empty() { return self.faute("Ce programme est vide."); }
        let (lignes, nb) = (self.groupe(lignes), num.len());
        let num = self.groupe(num);
        // La carte entoure le texte, les numéros et, en fenêtre, les trois pastilles.
        let chiffres = if nb > 0 { (debut + nb as i64 - 1).to_string().len() as f64 + 1.4 } else { 0.0 };
        let g = -chiffres * pas;
        let (d, haut) = (large as f64 * pas, 0.85 * em + if fenetre { 0.35 } else { 0.0 });
        let bas = -(texte.lines().count() as f64 - 1.0) * saut - 0.35 * em;
        let (w, h) = (d - g + 2.0 * marge, haut - bas + 2.0 * marge);
        let mut o = self.vierge("Rectangle", arrondi(w, h, 0.14));
        (o.style.fond, o.style.opacite_fond, o.style.trait_, o.style.epaisseur, o.style.opacite) = (melange(self.fond, encre, 0.05), 1.0, encre, 1.0, 0.25);
        let r = self.monde.ajoute(o);
        self.monde.va(r, [(g + d) / 2.0, (haut + bas) / 2.0, 0.0]);
        self.habille(r, &mut carte)?;
        let mut parts = vec![r];
        if fenetre {
            let c = plus(self.monde.critique(r, plus(HAUT, GAUCHE)), [0.28, -0.24, 0.0]);
            for (k, n) in ["RED", "YELLOW", "GREEN"].into_iter().enumerate() { let t = self.teinte(n); let mut o = self.vierge("Dot", geo::arc(plus(c, [0.22 * k as f64, 0.0, 0.0]), 0.06, 0.0, TAU)); (o.style.fond, o.style.opacite_fond, o.style.epaisseur) = (t, 1.0, 0.0); parts.push(self.monde.ajoute(o)); }
        }
        if nb > 0 { parts.push(num); }
        parts.push(lignes);
        let i = self.groupe(parts);
        self.monde.va(i, O);
        for (n, v) in [("background", r), ("line_numbers", num), ("line_no", num), ("code_lines", lignes), ("code", lignes)] { self.pose_attribut_de(i, n, Valeur::Objet(v)); }
        self.habille(i, a)?;
        Ok(i)
    }
    /// Un signe centré dans sa case : le code garde ses colonnes. Un accent est un tracé de plus.
    fn lettre_code(&mut self, c: char, em: f64, p: P3) -> Res<Vec<Id>> {
        let (l, large) = self.lettre(c, em)?;
        for i in &l { self.monde.deplace(*i, plus(p, [-large / 2.0, 0.0, 0.0])); }
        Ok(l)
    }
}
fn fois_deux(p: P3) -> P3 { geo::fois(p, 0.5) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_etiquette_se_place_au_plus_large() {
        // Un L : le cœur est dans le coin, loin des deux branches.
        let l = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [2.0, 2.0], [2.0, 4.0], [0.0, 4.0]].map(|[x, y]| [x, y, 0.0]).to_vec();
        let (p, r) = coeur(&[l]);
        assert!((r - 1.1716).abs() < 1e-2 && (p[0] - r).abs() < 1e-2 && (p[1] - r).abs() < 1e-2, "{p:?} {r}");
        // Un trou au milieu d'un carré : l'étiquette l'évite.
        let c = |d: f64| [[-d, -d, 0.0], [d, -d, 0.0], [d, d, 0.0], [-d, d, 0.0]].to_vec();
        let (p, r) = coeur(&[c(3.0), c(1.0)]);
        assert!(r > 0.99 && p[0].abs().max(p[1].abs()) > 1.5, "{p:?} {r}");
    }
    #[test]
    fn le_code_distingue_ses_mots() {
        let l = colore("if f(x) > 1.5: # ok");
        let n = |s: &str| { let k = "if f(x) > 1.5: # ok".find(s).unwrap(); l[k].1 };
        assert_eq!([n("if"), n("f("), n("x"), n("1.5"), n("# ok")], [Encre::Mot, Encre::Appel, Encre::Simple, Encre::Nombre, Encre::Note]);
        assert_eq!(colore("l'aire").len(), 6);
    }
}
