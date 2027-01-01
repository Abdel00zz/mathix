//! Formules, textes, nombres, matrices et tableaux : chaque lettre est un tracé, donc s'écrit et se transforme.
use super::formes::{DROITE, GAUCHE, HAUT, accolade, pointe, rectangle};
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::valeurs::Valeur;
use crate::scene::geometrie::{self as geo, O, P3};
use crate::scene::objet::{Donnees, Id, Nombre};
use crate::texte::compose::{self, Boite, COUPE, Forme, Habit};
use crate::texte::glyphes;
use std::rc::Rc;

/// Un cadratin de formule vaut `font_size / 96` unités, comme dans Manim ; `Text` est un peu plus grand.
const EM: f64 = 1.0 / 96.0;
const EM_TEXTE: f64 = 1.0 / 88.0;

/// Allonge un délimiteur droit de `d` à chaque bout : ses crochets gardent leur épaisseur, seule la tige grandit.
fn allonge(l: &mut [P3], milieu: f64, d: f64) {
    for c in l.chunks_exact_mut(4) {
        let tiers = geo::entre(c[0], c[3], 1.0 / 3.0);
        let droit = geo::distance(tiers, c[1]) < 1e-6;
        for q in c.iter_mut() { q[1] += if q[1] > milieu { d } else { -d }; }
        if droit { c.copy_from_slice(&geo::segment(c[0], c[3])); }
    }
}
/// `[ ] ⌊ ⌋ ⌈ ⌉ ∣ ∥` : une tige droite, des bouts plats.
fn tige(c: u32) -> bool { matches!(char::from_u32(c), Some('[' | ']' | '⌊' | '⌋' | '⌈' | '⌉' | '∣' | '∥')) }

impl Machine {
    /// Tracés d'une boîte composée, un groupe par morceau.
    fn glyphes(&mut self, b: &Boite, k: f64, noms: &[Rc<str>]) -> Res<Vec<Id>> {
        let mut parts: Vec<Vec<Id>> = vec![Vec::new(); noms.len()];
        for p in &b.pieces {
            let (points, cle): (Vec<P3>, String) = match &p.forme {
                Forme::Signe(f, c, etire) => {
                    let Some(g) = glyphes::glyphe(*f, *c) else { continue };
                    let mut l: Vec<P3> = glyphes::contour(&g).iter().map(|q| [q[0], q[1], 0.0]).collect();
                    let mut etire = *etire;
                    if tige(*c) && (etire - 1.0).abs() > 1e-9 {
                        let (bas, haut) = l.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), q| (a.min(q[1]), b.max(q[1])));
                        allonge(&mut l, (bas + haut) / 2.0, (etire - 1.0) * (haut - bas) / 2.0);
                        for q in &mut l { q[1] += (etire - 1.0) * (bas + haut) / 2.0; }
                        etire = 1.0;
                    }
                    (l.iter().map(|q| [k * (p.x + p.k * q[0]), k * (p.y + p.k * etire * q[1]), 0.0]).collect(), format!("{f}:{c}"))
                }
                Forme::Regle(w, h) => (rectangle(w * p.k * k, h * p.k * k).iter().map(|q| [q[0] + k * (p.x + w * p.k / 2.0), q[1] + k * (p.y + h * p.k / 2.0), 0.0]).collect(), "regle".into()),
                Forme::Fleche(l, sens) => {
                    let (l, e, t) = (l * p.k * k, 0.045 * p.k * k, 0.17 * p.k * k);
                    let (x, y) = (p.x * k, p.y * k);
                    let mut q: Vec<P3> = rectangle(l - 0.8 * t, e).iter().map(|q| [q[0] + x + l / 2.0 - 0.4 * t * f64::from(*sens), q[1] + y, 0.0]).collect();
                    if *sens >= 0 { q.extend(pointe([x + l, y, 0.0], DROITE, t)); }
                    if *sens <= 0 { q.extend(pointe([x, y, 0.0], GAUCHE, t)); }
                    (q, "fleche".into())
                }
                Forme::Trace(l) => (l.iter().map(|q| [k * (p.x + p.k * q[0]), k * (p.y + p.k * q[1]), 0.0]).collect(), format!("trace:{}", l.len())),
                Forme::Accolade(w, bas) => (accolade(w * k, 0.34 * k).iter().map(|q| [q[0] + p.x * k, if *bas { q[1] } else { -q[1] } + p.y * k, 0.0]).collect(), "accolade".into()),
            };
            let mut o = self.vierge("Glyphe", points);
            o.style.epaisseur = 0.0;
            o.style.opacite_fond = 1.0;
            o.tex = Some(cle.into());
            if let Some(c) = &p.couleur { let c = self.couleur(&Valeur::Texte(c.clone()))?; o.style.fond = c; o.style.trait_ = c; }
            let i = self.monde.ajoute(o);
            let n = parts.len();
            parts[p.partie.min(n - 1)].push(i);
        }
        Ok(parts.into_iter().zip(noms).map(|(l, nom)| { let i = self.groupe(l); let o = self.monde.m(i); o.classe = "SingleStringMathTex"; o.tex = Some(nom.clone()); i }).collect())
    }
    /// `MathTex` ou `Tex` : un sous-objet par texte donné, une lettre par sous-sous-objet.
    pub fn formule(&mut self, l: &[Rc<str>], police: f64, prose: bool) -> Res<Id> {
        self.pas(200)?;
        let mut noms: Vec<Rc<str>> = Vec::new();
        for s in l { decoupe(s, &mut noms); }
        if noms.is_empty() { noms.push("".into()); }
        let tout = noms.join(&COUPE.to_string());
        let b = if prose { compose::texte(&tout) } else { compose::formule(&tout) }.or_else(|m| self.faute(format!("Formule : {m}.")))?;
        let enfants = self.glyphes(&b, police * EM, &noms)?;
        let i = self.groupe(enfants);
        let o = self.monde.m(i);
        o.classe = "MathTex";
        o.tex = Some(l.concat().into());
        self.monde.va(i, O);
        Ok(i)
    }
    pub fn prose(&mut self, s: &str, police: f64, gras: bool, italique: bool) -> Res<Id> {
        self.pas(100)?;
        let mut enfants = Vec::new();
        for (k, ligne) in s.split('\n').enumerate() {
            let b = compose::prose_simple(ligne, gras, italique).or_else(|m| self.faute(format!("Texte : {m}.")))?;
            let l = self.glyphes(&b, police * EM_TEXTE, &[ligne.into()])?;
            let e = self.monde.o(l[0]).enfants.clone();
            for i in e { self.monde.deplace(i, [0.0, -1.3 * police * EM_TEXTE * k as f64, 0.0]); enfants.push(i); }
        }
        let i = self.groupe(enfants);
        let o = self.monde.m(i);
        o.classe = "Text";
        o.tex = Some(s.into());
        self.monde.va(i, O);
        Ok(i)
    }
    /// Un seul signe posé sur la ligne de base, à partir de x = 0, et sa largeur.
    pub fn lettre(&mut self, c: char, em: f64) -> Res<(Vec<Id>, f64)> {
        let b = compose::prose_simple(&c.to_string(), false, false).or_else(|m| self.faute(format!("Texte : {m}.")))?;
        let l = self.glyphes(&b, em, &["".into()])?;
        Ok((self.monde.o(l[0]).enfants.clone(), b.w * em))
    }
    fn chiffres(&mut self, v: f64, f: &Nombre) -> Res<Id> {
        let v = if f.decimales == 0 { v.round() } else { v };
        let mut s = format!("{v:.*}", f.decimales);
        if s.trim_start_matches(['-', '0', '.']).is_empty() { s = s.trim_start_matches('-').into(); }
        let (e, d) = s.split_once('.').map_or((s.as_str(), ""), |x| x);
        let mut t = if f.groupe { crate::langage::valeurs::par_trois(e, "\\,") } else { e.to_string() };
        // La virgule française, sans l'espace que TeX met après une ponctuation.
        if !d.is_empty() { t = format!("{t}{{,}}{d}"); }
        if f.signe && v >= 0.0 { t.insert(0, '+'); }
        self.formule(&[format!("{t}{}", f.unite).into()], f.taille, false)
    }
    /// Change la valeur d'un nombre affiché : même place, même style, bord gauche fixe.
    pub fn ecrit_nombre(&mut self, i: Id, v: f64) -> Res<()> {
        let Donnees::Nombre(f) = self.monde.o(i).donnees.clone() else { self.monde.m(i).valeur = v; return Ok(()) };
        let g = self.monde.critique(i, [-1.0, -1.0, 0.0]);
        let style = self.monde.traces(i).first().map(|j| self.monde.o(*j).style);
        let h = self.monde.taille(i)[1];
        let avant = self.monde.o(i).tex.clone();
        let n = self.chiffres(v, &f)?;
        // Un nombre agrandi ou réduit garde sa taille : on compare à la hauteur d'origine de son texte.
        let k = match &avant { Some(t) if h > 0.0 => { let x = self.formule(&[t.clone()], f.taille, false)?; let r = self.monde.taille(x)[1]; if r > 0.0 { h / r } else { 1.0 } } _ => 1.0 };
        if (k - 1.0).abs() > 1e-6 { self.monde.echelle(n, [k, k, 1.0], O); }
        if let Some(s) = style { self.monde.styles(n, |x| *x = s); }
        let d = self.monde.critique(n, [-1.0, -1.0, 0.0]);
        self.monde.deplace(n, [0, 1, 2].map(|j| g[j] - d[j]));
        let (donnees, z) = (self.monde.o(i).donnees.clone(), self.monde.o(i).z);
        self.monde.devient(i, n);
        let o = self.monde.m(i);
        (o.valeur, o.donnees) = (v, donnees);
        if z != 0.0 { for j in self.monde.famille(i) { self.monde.m(j).z = z; } }
        Ok(())
    }

    fn textes_de(&mut self, a: &mut Args) -> Res<Vec<Rc<str>>> { std::mem::take(&mut a.p).iter().map(|v| self.chaine(v)).collect() }

    /// Un texte, une liste ou une formule : « height » et « width » règlent sa taille une fois composé.
    pub fn textes(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let taille = if matches!(n, "Text" | "MarkupText" | "Paragraph" | "MathTex" | "Tex" | "SingleStringMathTex" | "BulletedList") { [a.nomme("width"), a.nomme("height")] } else { [None, None] };
        let v = self.un_texte(n, a)?;
        if let Some(Valeur::Objet(i)) = v { for (k, x) in taille.into_iter().enumerate() { if let Some(x) = x.filter(|x| !matches!(x, Valeur::Rien)) { let (x, t) = (self.nombre(&x)?, self.monde.taille(i)[k]); if t > 1e-9 { let c = self.monde.centre(i); self.monde.echelle(i, [x / t; 3], c); } } } }
        Ok(v)
    }
    fn un_texte(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let police = match a.nomme("font_size") { Some(v) => Some(self.nombre(&v)?), None => None };
        let i = match n {
            "MathTex" | "Tex" | "SingleStringMathTex" => {
                let mut l = self.textes_de(a)?;
                a.nomme("tex_template");
                if !self.commandes.is_empty() { for s in &mut l { if let Some(t) = self.developpe(s) { *s = t.into(); } } }
                if let Some(v) = a.nomme("tex_string") { l.push(self.chaine(&v)?); }
                let sep = match a.nomme("arg_separator") { Some(v) => self.chaine(&v)?, None => "".into() };
                if !sep.is_empty() { let k = l.len(); for s in l.iter_mut().take(k.saturating_sub(1)) { *s = format!("{s}{sep}").into(); } }
                let mut isole: Vec<Rc<str>> = match a.nomme("substrings_to_isolate") { Some(Valeur::Texte(s)) => vec![s], Some(v) => { let e = self.elements(&v)?; e.iter().map(|x| self.chaine(x)).collect::<Res<_>>()? } None => Vec::new() };
                let teintes: Vec<(Rc<str>, Valeur)> = match a.nomme("tex_to_color_map") { Some(Valeur::Dict(d)) => d.borrow().iter().map(|(k, v)| Ok((self.chaine(k)?, v.clone()))).collect::<Res<_>>()?, _ => Vec::new() };
                isole.extend(teintes.iter().map(|x| x.0.clone()));
                if !isole.is_empty() { l = l.iter().flat_map(|s| isole_dans(s, &isole)).collect(); }
                let i = self.formule(&l, police.unwrap_or(48.0), n == "Tex")?;
                self.habille_formule(i, a)?;
                for (s, c) in teintes { let c = self.couleur(&c)?; self.teinte_tex(i, &s, c); }
                self.retient_corps(i, police.unwrap_or(48.0));
                i
            }
            "Text" | "MarkupText" | "Paragraph" => {
                let l = self.textes_de(a)?;
                let mut s = l.join("\n");
                if let Some(v) = a.nomme("text") { s = self.chaine(&v)?.to_string(); }
                if s.len() > 20_000 { return self.faute("Texte au-delà de 20 000 caractères."); }
                let i = self.texte_habille(n, &s, police.unwrap_or(48.0), a)?;
                self.retient_corps(i, police.unwrap_or(48.0));
                i
            }
            "Title" => {
                let l = self.textes_de(a)?;
                let trait_ = self.arg_vrai(a, "include_underline", true);
                let juste = a.nomme("match_underline_width_to_text").is_some_and(|v| v.vrai());
                let sous = self.arg_nombre(a, "underline_buff", 0.25)?;
                let i = self.formule(&l, police.unwrap_or(48.0), true)?;
                self.habille_formule(i, a)?;
                let h = self.monde.taille(i)[1];
                self.monde.va(i, [0.0, self.cadre[1] / 2.0 - 0.5 - h / 2.0, 0.0]);
                if trait_ { let (c, l) = (self.monde.critique(i, [0.0, -1.0, 0.0]), if juste { self.monde.taille(i)[0] / 2.0 } else { self.cadre[0] / 2.0 - 1.0 }); let mut o = self.vierge("Line", crate::scene::geometrie::segment([-l, c[1] - sous, 0.0], [l, c[1] - sous, 0.0]).to_vec()); o.style.epaisseur = 2.0; let t = self.monde.ajoute(o); self.monde.m(i).enfants.push(t); }
                i
            }
            "BulletedList" => {
                let l = self.textes_de(a)?;
                let b = self.arg_nombre(a, "buff", 0.5)?;
                let decale = self.arg_nombre(a, "dot_scale_factor", 2.0)? / 2.0;
                let p = police.unwrap_or(48.0);
                let mut e = Vec::new();
                for s in l { let i = self.formule(&[format!("$\\bullet$ {s}").into()], p, true)?; if (decale - 1.0).abs() > 1e-9 && let Some(j) = self.monde.traces(i).first().copied() { let c = self.monde.centre(j); self.monde.echelle(j, [decale; 3], c); } e.push(i); }
                let i = self.groupe(e);
                self.aligne_suite(i, [0.0, -1.0, 0.0], b, GAUCHE);
                self.monde.va(i, O);
                self.habille_formule(i, a)?;
                i
            }
            "DecimalNumber" | "Integer" => {
                let v = self.place_nombre(a, "number", 0.0)?;
                let d = self.arg_nombre(a, "num_decimal_places", if n == "Integer" { 0.0 } else { 2.0 })?;
                let unite = match a.nomme("unit") { Some(Valeur::Rien) | None => "".into(), Some(v) => self.chaine(&v)? };
                let f = Nombre { decimales: d.clamp(0.0, 12.0) as usize, signe: self.arg_vrai(a, "include_sign", false), unite, taille: police.unwrap_or(48.0), groupe: self.arg_vrai(a, "group_with_commas", true) };
                for k in ["show_ellipsis", "edge_to_fix", "include_background_rectangle"] { a.nomme(k); }
                let i = self.chiffres(v, &f)?;
                let o = self.monde.m(i);
                (o.classe, o.valeur, o.donnees) = ("DecimalNumber", v, Donnees::Nombre(Rc::new(f)));
                self.habille(i, a)?;
                i
            }
            "Variable" => {
                let v = self.place_nombre(a, "var", 0.0)?;
                let e = a.prend("label").unwrap_or(Valeur::Rien);
                let d = self.arg_nombre(a, "num_decimal_places", 2.0)?;
                a.nomme("var_type");
                let e = match e { Valeur::Objet(i) => i, v => { let s = self.chaine(&v)?; self.formule(&[s], 48.0, false)? } };
                let egal = self.formule(&["=".into()], 48.0, false)?;
                let x = self.appelle(&Valeur::Interne("DecimalNumber".into()), Args { p: vec![Valeur::Reel(v)], n: vec![("num_decimal_places".into(), Valeur::Reel(d))] })?;
                let x = self.objet(&x)?;
                let t = self.appelle(&Valeur::Interne("ValueTracker".into()), Args::place(vec![Valeur::Reel(v)]))?;
                let i = self.groupe(vec![e, egal, x]);
                self.aligne_suite(i, DROITE, 0.25, O);
                self.monde.va(i, O);
                self.habille(i, a)?;
                self.monde.m(i).attributs = vec![("tracker".into(), t), ("value".into(), Valeur::Objet(x)), ("label".into(), Valeur::Objet(e))];
                self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((Valeur::Objet(x), "__variable".into()))), false));
                i
            }
            "Matrix" | "IntegerMatrix" | "DecimalMatrix" | "MobjectMatrix" => self.matrice(n, police, a)?,
            "Table" | "MathTable" | "IntegerTable" | "DecimalTable" | "MobjectTable" => self.table(n, police, a)?,
            _ => return Ok(None),
        };
        Ok(Some(Valeur::Objet(i)))
    }

    /// Habille une formule. Comme dans Manim, `color=` teinte l'encre seulement : ce que `\textcolor` a coloré garde sa teinte.
    fn habille_formule(&mut self, i: Id, a: &mut Args) -> Res<()> {
        let (encre, seule) = (self.encre(), a.n.iter().any(|(k, _)| &**k == "color") && !a.n.iter().any(|(k, _)| &**k == "fill_color"));
        let gardes: Vec<(Id, crate::couleurs::Couleur)> = if seule { self.monde.traces(i).into_iter().map(|j| (j, self.monde.o(j).style.fond)).filter(|(_, c)| *c != encre).collect() } else { Vec::new() };
        self.habille(i, a)?;
        for (j, c) in gardes { let s = &mut self.monde.m(j).style; (s.trait_, s.fond, s.degrade) = (c, c, None); }
        Ok(())
    }

    /// `Text`, `MarkupText` et `Paragraph` : chaque lettre garde sa graisse, sa pente, sa couleur et sa taille.
    fn texte_habille(&mut self, n: &str, s: &str, police: f64, a: &mut Args) -> Res<Id> {
        let mut base = Habit::SIMPLE;
        if let Some(v) = a.nomme("font") { let f = self.chaine(&v)?; base.police = famille(&f); }
        if let Some(v) = a.nomme("weight") { base.gras = est_gras(&self.chaine(&v)?); }
        if let Some(v) = a.nomme("slant") { base.penche = est_penche(&self.chaine(&v)?); }
        let saut = match a.nomme("line_spacing") { Some(v) => { let x = self.nombre(&v)?; if x < 0.0 { 1.3 } else { 1.0 + x } } None => 1.3 };
        let cote = match a.nomme("alignment") { Some(Valeur::Texte(s)) => match &*s { "center" => 0.5, "right" => 1.0, _ => 0.0 }, _ => 0.0 };
        let (mut l, mut teintes): (Vec<(char, Habit)>, Vec<Option<crate::couleurs::Couleur>>) = if n == "MarkupText" { self.balises(s, base)? } else { s.chars().map(|c| ((c, base), None)).unzip() };
        let clair: Vec<char> = l.iter().map(|x| x.0).collect();
        for (cle, genre) in [("t2f", 0), ("text2font", 0), ("t2s", 1), ("text2slant", 1), ("t2w", 2), ("text2weight", 2)] {
            let Some(Valeur::Dict(d)) = a.nomme(cle) else { continue };
            let d = d.borrow().paires();
            for (k, v) in d { let (k, v) = (self.chaine(&k)?, self.chaine(&v)?); for r in endroits(&clair, &k) { for x in &mut l[r] { match genre { 0 => x.1.police = famille(&v), 1 => x.1.penche = est_penche(&v), _ => x.1.gras = est_gras(&v) } } } }
        }
        // t2c, puis t2g : une couleur, ou un passage de l'une à l'autre.
        for (cle, passage) in [("t2c", false), ("text2color", false), ("t2g", true), ("text2gradient", true)] {
            let Some(Valeur::Dict(d)) = a.nomme(cle) else { continue };
            let d = d.borrow().paires();
            for (k, v) in d {
                let (k, v) = (self.chaine(&k)?, if passage { self.couleurs(&v)? } else { vec![self.couleur(&v)?] });
                for r in endroits(&clair, &k) { let m = r.len(); for (j, x) in teintes[r].iter_mut().enumerate() { *x = Some(super::formes::degrade(&v, if m > 1 { j as f64 / (m - 1) as f64 } else { 0.0 })); } }
            }
        }
        let etale = match a.nomme("gradient") { Some(v) if !matches!(v, Valeur::Rien) => Some(self.couleurs(&v)?), _ => None };
        self.pas(100 + l.len() as u64)?;
        let em = police * EM_TEXTE;
        let mut lignes: Vec<(Vec<Id>, f64)> = Vec::new();
        let mut a_teindre = Vec::new();
        let mut debut = 0;
        for (k, morceau) in l.split(|x| x.0 == '\n').enumerate() {
            let (b, rangs) = compose::ligne(morceau).or_else(|m| self.faute(format!("Texte : {m}.")))?;
            let g = self.glyphes(&b, em, &["".into()])?;
            let e = self.monde.o(g[0]).enfants.clone();
            for (i, r) in e.iter().zip(rangs) { self.monde.deplace(*i, [0.0, -saut * em * k as f64, 0.0]); if let Some(c) = teintes[debut + r] { a_teindre.push((*i, c)); } }
            lignes.push((e, b.w * em));
            debut += morceau.len() + 1;
        }
        let large = lignes.iter().fold(0.0, |m: f64, l| m.max(l.1));
        if cote > 0.0 { for (e, w) in &lignes { for i in e { self.monde.deplace(*i, [cote * (large - w), 0.0, 0.0]); } } }
        let paragraphe = n == "Paragraph";
        let enfants = if paragraphe { lignes.into_iter().map(|l| { let i = self.groupe(l.0); self.monde.m(i).classe = "Text"; i }).collect() } else { lignes.into_iter().flat_map(|l| l.0).collect() };
        let i = self.groupe(enfants);
        let o = self.monde.m(i);
        o.classe = if paragraphe { "Paragraph" } else { "Text" };
        o.tex = Some(clair.into_iter().collect::<String>().into());
        self.monde.va(i, O);
        self.habille(i, a)?;
        if let Some(l) = etale { self.colorie(i, &l, true, true); }
        for (i, c) in a_teindre { self.colorie(i, &[c], true, true); }
        Ok(i)
    }
    /// Lit les balises d'un `MarkupText`, comme Pango : b, i, u, s, sup, sub, big, small, tt, span, gradient, color.
    fn balises(&mut self, s: &str, base: Habit) -> Res<(Vec<(char, Habit)>, Vec<Option<crate::couleurs::Couleur>>)> {
        type Teinte = Option<crate::couleurs::Couleur>;
        let (mut l, mut teintes): (Vec<(char, Habit)>, Vec<Teinte>) = (Vec::new(), Vec::new());
        // Balise, habit et couleur ; pour un dégradé, son début et ses deux couleurs.
        type Ouverte = (String, Habit, Teinte, Option<(usize, [crate::couleurs::Couleur; 2])>);
        let mut pile: Vec<Ouverte> = vec![(String::new(), base, None, None)];
        let mut reste = s;
        while let Some(c) = reste.chars().next() {
            let (_, h, t, _) = pile.last().unwrap().clone();
            if c == '<' && let Some(f) = reste.find('>') {
                let b = &reste[1..f];
                reste = &reste[f + 1..];
                if let Some(n) = b.strip_prefix('/') {
                    if pile.len() < 2 || pile.last().unwrap().0 != n.trim() { return self.faute(format!("Texte à balises : « </{}> » ferme une balise qui n'est pas ouverte.", n.trim())); }
                    if let Some((_, _, _, Some((d, [p, q])))) = pile.pop() { let m = teintes.len() - d; for (k, x) in teintes[d..].iter_mut().enumerate() { *x = Some(crate::couleurs::melange(p, q, if m > 1 { k as f32 / (m - 1) as f32 } else { 0.0 })); } }
                    continue;
                }
                let (nom, atts) = b.split_once(char::is_whitespace).unwrap_or((b, ""));
                let (mut h, mut t, mut passage) = (h, t, None);
                match nom.trim_end_matches('/') {
                    "b" => h.gras = true, "i" => h.penche = true, "u" => h.souligne = true, "s" => h.barre = true, "tt" => h.police = crate::texte::glyphes::MACHINE,
                    "big" => h.taille *= 1.2, "small" => h.taille /= 1.2,
                    "sup" => { h.leve += 0.33 * h.taille; h.taille *= 0.7; } "sub" => { h.leve -= 0.16 * h.taille; h.taille *= 0.7; }
                    "br" => { l.push(('\n', h)); teintes.push(None); continue; }
                    "span" | "color" | "gradient" => {
                        let mut deux = [None; 2];
                        for (n, v) in super::svg::attributs(atts) { match n.as_str() {
                            "foreground" | "fgcolor" | "color" | "col" => t = Some(self.couleur(&Valeur::Texte(v.as_str().into()))?),
                            "from" => deux[0] = Some(self.couleur(&Valeur::Texte(v.as_str().into()))?), "to" => deux[1] = Some(self.couleur(&Valeur::Texte(v.as_str().into()))?),
                            "weight" | "font_weight" => h.gras = est_gras(&v) || v.parse::<f64>().is_ok_and(|x| x >= 600.0), "style" | "font_style" => h.penche = est_penche(&v),
                            "underline" => h.souligne = v != "none" && v != "false", "strikethrough" => h.barre = v == "true",
                            "font" | "face" | "font_family" => h.police = famille(&v),
                            "size" | "font_size" => h.taille *= match v.as_str() { "xx-small" => 0.58, "x-small" => 0.69, "small" | "smaller" => 0.83, "large" | "larger" => 1.2, "x-large" => 1.44, "xx-large" => 1.73, v => v.strip_suffix('%').and_then(|v| v.parse::<f64>().ok()).map_or(1.0, |x| x / 100.0) },
                            _ => self.avise(format!("Texte à balises : « {n} » n'a pas d'effet ici.")),
                        } }
                        if let [Some(p), Some(q)] = deux { passage = Some((l.len(), [p, q])); }
                    }
                    x => return self.faute(format!("Texte à balises : « <{x}> » n'est pas une balise connue.")),
                }
                pile.push((nom.into(), h, t, passage));
                continue;
            }
            let (c, saute) = if c == '&' { [("&lt;", '<'), ("&gt;", '>'), ("&amp;", '&'), ("&quot;", '"'), ("&apos;", '’'), ("&#39;", '’'), ("&nbsp;", ' ')].iter().find(|x| reste.starts_with(x.0)).map_or((c, 1), |x| (x.1, x.0.len())) } else { (c, c.len_utf8()) };
            l.push((c, h));
            teintes.push(t);
            reste = &reste[saute..];
        }
        if pile.len() > 1 { return self.faute(format!("Texte à balises : « <{}> » n'est pas refermée.", pile.last().unwrap().0)); }
        Ok((l, teintes))
    }
    /// Garde le corps d'un texte et sa hauteur : ses changements d'échelle le font varier.
    fn retient_corps(&mut self, i: Id, police: f64) { let h = self.monde.taille(i)[1]; self.pose_attribut_de(i, "_corps", crate::langage::valeurs::vecteur([police, h])); }
    /// Colorie les morceaux dont le TeX est `s`, ou à défaut les suites de lettres identiques.
    pub fn teinte_tex(&mut self, i: Id, s: &str, c: crate::couleurs::Couleur) {
        let l: Vec<Id> = self.monde.famille(i).into_iter().filter(|j| self.monde.o(*j).tex.as_deref() == Some(s)).collect();
        for j in l { self.colorie(j, &[c], true, true); }
    }
    pub fn teinte_mot(&mut self, i: Id, tout: &str, mot: &str, c: crate::couleurs::Couleur) {
        let visibles = |s: &str| s.chars().filter(|c| !c.is_whitespace()).count();
        // Un accent est un tracé de plus : on compte les lettres telles qu'elles sont dessinées.
        let traces = |s: &str| s.chars().filter(|c| !c.is_whitespace()).map(|c| compose::prose_simple(&c.to_string(), false, false).map_or(1, |b| b.pieces.len())).sum::<usize>();
        let _ = visibles;
        let e = self.monde.o(i).enfants.clone();
        for (k, _) in tout.match_indices(mot) { let d = traces(&tout[..k]); for j in e.iter().skip(d).take(traces(mot)) { self.colorie(*j, &[c], true, true); } }
    }

    fn cellule(&mut self, v: &Valeur, n: &str, police: f64, reglages: &[(Rc<str>, Valeur)]) -> Res<Id> {
        if let Valeur::Objet(i) = v { return Ok(*i); }
        if matches!(n, "DecimalMatrix" | "IntegerMatrix") && v.nombre().is_some() {
            // Chaque case est un nombre que l'on peut faire varier.
            let mut a = Args { p: vec![v.clone()], n: reglages.to_vec() };
            if !a.n.iter().any(|x| &*x.0 == "font_size") { a.n.push(("font_size".into(), Valeur::Reel(police))); }
            if n == "DecimalMatrix" && !a.n.iter().any(|x| &*x.0 == "num_decimal_places") { a.n.push(("num_decimal_places".into(), Valeur::Ent(1))); }
            let v = self.interne(&if n == "DecimalMatrix" { "DecimalNumber" } else { "Integer" }.into(), &mut a)?;
            return self.objet(&v);
        }
        if n.starts_with("Decimal") { let x = self.nombre(v)?; return self.formule(&[format!("{x:.1}").replace('.', "{,}").into()], police, false); }
        let s = match v { Valeur::Reel(x) => x.to_string().replace('.', "{,}").into(), v => self.chaine(v)? };
        if n == "Table" { self.prose(&s, police, false, false) } else { self.formule(&[s], police, false) }
    }
    fn grille(&mut self, a: &mut Args, nom: &str) -> Res<Vec<Vec<Valeur>>> {
        let v = a.prend(nom).unwrap_or(Valeur::Rien);
        let l = self.elements(&v)?;
        let g = l.iter().map(|x| match x { Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Tableau(_) => self.elements(x), x => Ok(vec![x.clone()]) }).collect::<Res<Vec<_>>>()?;
        if g.is_empty() || g[0].is_empty() || g.iter().any(|l| l.len() != g[0].len()) { return self.faute("Chaque ligne doit avoir le même nombre d'éléments."); }
        Ok(g)
    }
    fn matrice(&mut self, n: &str, police: Option<f64>, a: &mut Args) -> Res<Id> {
        let g = self.grille(a, "matrix")?;
        let (dv, dh) = (self.arg_nombre(a, "v_buff", 0.8)?, self.arg_nombre(a, "h_buff", 1.3)?);
        let bords = [("left_bracket", "["), ("right_bracket", "]")].map(|(k, d)| a.nomme(k).map_or(d.to_string(), |v| v.montre()));
        let reglages: Vec<(Rc<str>, Valeur)> = match a.nomme("element_to_mobject_config") { Some(Valeur::Dict(d)) => d.borrow().iter().filter_map(|(k, v)| if let Valeur::Texte(k) = k { Some((k.clone(), v.clone())) } else { None }).collect(), _ => Vec::new() };
        for k in ["element_to_mobject", "bracket_h_buff", "bracket_v_buff", "element_alignment_corner", "bracket_config", "stretch_brackets", "add_background_rectangles_to_entries", "include_background_rectangle"] { a.nomme(k); }
        let (nl, nc) = (g.len(), g[0].len());
        let mut e = Vec::new();
        for (i, l) in g.iter().enumerate() { for (j, v) in l.iter().enumerate() { let c = self.cellule(v, n, police.unwrap_or(48.0), &reglages)?; self.monde.va(c, [j as f64 * dh, -(i as f64) * dv, 0.0]); e.push(c); } }
        let m = self.groupe(e);
        let h = self.monde.taille(m)[1] + 0.4;
        let mut crochets = Vec::new();
        for (k, b) in bords.iter().enumerate() {
            let nu = b.trim_start_matches("\\left").trim_start_matches("\\right");
            // Le plus grand signe de la police qui tient dans cette hauteur, puis ce qui manque.
            let grand = [(1.5, "\\Bigg"), (1.2, "\\bigg"), (0.9, "\\Big"), (0.6, "\\big")].into_iter().find(|x| x.0 <= h).map_or(format!("\\left{nu}\\right."), |x| format!("{}{nu}", x.1));
            let i = self.formule(&[grand.into()], 48.0, false)?;
            let t = self.monde.taille(i)[1].max(1e-6);
            if matches!(nu, "[" | "]" | "|" | "\\|" | "\\lbrack" | "\\rbrack" | "\\vert" | "\\Vert") {
                let c = self.monde.centre(i)[1];
                for j in self.monde.traces(i) { let l: &mut Vec<P3> = Rc::make_mut(&mut self.monde.m(j).points); allonge(l, c, (h - t) / 2.0); }
            } else { self.monde.echelle(i, [1.0, h / t, 1.0], O); }
            let bord = self.monde.critique(m, if k == 0 { GAUCHE } else { DROITE });
            let w = self.monde.taille(i)[0] / 2.0 + 0.25;
            let centre = self.monde.centre(m)[1];
            self.monde.va(i, [bord[0] + if k == 0 { -w } else { w }, centre, 0.0]);
            crochets.push(i);
        }
        let b = self.groupe(crochets);
        let i = self.groupe(vec![m, b]);
        let o = self.monde.m(i);
        (o.classe, o.donnees) = ("Matrix", Donnees::Tableau { lignes: nl, colonnes: nc });
        self.monde.va(i, O);
        self.habille(i, a)?;
        Ok(i)
    }
    fn table(&mut self, n: &str, police: Option<f64>, a: &mut Args) -> Res<Id> {
        let mut g = self.grille(a, "table")?;
        let mut lire = |m: &mut Machine, k: &str| -> Res<Vec<Valeur>> { match a.nomme(k) { Some(v) if !matches!(v, Valeur::Rien) => m.elements(&v), _ => Ok(Vec::new()) } };
        let (rl, cl) = (lire(self, "row_labels")?, lire(self, "col_labels")?);
        let coin = a.nomme("top_left_entry");
        let (dv, dh) = (self.arg_nombre(a, "v_buff", 0.8)?, self.arg_nombre(a, "h_buff", 1.3)?);
        let cadre = self.arg_vrai(a, "include_outer_lines", false);
        let traits = a.nomme("line_config");
        for k in ["element_to_mobject", "element_to_mobject_config", "arrange_in_grid_config", "include_background_rectangle", "add_background_rectangles_to_entries"] { a.nomme(k); }
        let vide = Valeur::Texte("".into());
        if !rl.is_empty() { if rl.len() != g.len() { return self.faute("Il faut une étiquette par ligne."); } for (l, e) in g.iter_mut().zip(&rl) { l.insert(0, e.clone()); } }
        if !cl.is_empty() { let mut l = cl; if !rl.is_empty() { l.insert(0, coin.unwrap_or(vide)); } if l.len() != g[0].len() { return self.faute("Il faut une étiquette par colonne."); } g.insert(0, l); }
        let (nl, nc) = (g.len(), g[0].len());
        let mut e = Vec::new();
        for l in &g { for v in l { e.push(if matches!(v, Valeur::Texte(s) if s.is_empty()) { self.groupe(Vec::new()) } else { self.cellule(v, n, police.unwrap_or(48.0), &[])? }); } }
        let larg: Vec<f64> = (0..nc).map(|j| (0..nl).map(|i| self.monde.taille(e[i * nc + j])[0]).fold(0.0, f64::max) + dh).collect();
        let haut: Vec<f64> = (0..nl).map(|i| (0..nc).map(|j| self.monde.taille(e[i * nc + j])[1]).fold(0.0, f64::max) + dv).collect();
        let (w, h) = (larg.iter().sum::<f64>(), haut.iter().sum::<f64>());
        let (xs, ys) = (cumule(-w / 2.0, &larg, 1.0), cumule(h / 2.0, &haut, -1.0));
        for i in 0..nl { for j in 0..nc { let x = e[i * nc + j]; if self.monde.boite(x).is_some() { self.monde.va(x, [(xs[j] + xs[j + 1]) / 2.0, (ys[i] + ys[i + 1]) / 2.0, 0.0]); } } }
        let borne = |n: usize| if cadre { 0..n + 1 } else { 1..n };
        let mut l = Vec::new();
        for i in borne(nl) { let o = self.vierge("Line", crate::scene::geometrie::segment([-w / 2.0, ys[i], 0.0], [w / 2.0, ys[i], 0.0]).to_vec()); l.push(self.monde.ajoute(o)); }
        for j in borne(nc) { let o = self.vierge("Line", crate::scene::geometrie::segment([xs[j], h / 2.0, 0.0], [xs[j], -h / 2.0, 0.0]).to_vec()); l.push(self.monde.ajoute(o)); }
        let (m, t) = (self.groupe(e), self.groupe(l));
        self.monde.styles(t, |s| s.epaisseur = 2.0);
        if let Some(Valeur::Dict(d)) = traits { let mut x = Args::default(); for (k, v) in d.borrow().iter() { x.n.push((self.chaine(k)?, v.clone())); } self.habille(t, &mut x)?; }
        let i = self.groupe(vec![m, t]);
        let o = self.monde.m(i);
        (o.classe, o.donnees) = ("Table", Donnees::Tableau { lignes: nl, colonnes: nc });
        self.habille(i, a)?;
        Ok(i)
    }
    /// Range les enfants d'un groupe l'un après l'autre.
    pub fn aligne_suite(&mut self, i: Id, d: P3, marge: f64, bord: P3) {
        let e = self.monde.o(i).enfants.clone();
        for w in e.windows(2) { self.a_cote(w[1], w[0], d, marge, bord); }
    }
    /// `next_to` : le bord opposé vient se poser contre l'autre objet.
    pub fn a_cote(&mut self, i: Id, autre: Id, d: P3, marge: f64, bord: P3) {
        let but = self.monde.critique(autre, [0, 1, 2].map(|k| bord[k] + d[k]));
        let ici = self.monde.critique(i, [0, 1, 2].map(|k| bord[k] - d[k]));
        self.monde.deplace(i, [0, 1, 2].map(|k| but[k] - ici[k] + marge * d[k]));
        let _ = HAUT;
    }
}

fn cumule(debut: f64, l: &[f64], s: f64) -> Vec<f64> { let mut r = vec![debut]; for x in l { r.push(r[r.len() - 1] + s * x); } r }

/// `{{ … }}` isole un morceau, comme dans Manim.
fn decoupe(s: &str, r: &mut Vec<Rc<str>>) {
    let mut reste = s;
    while let Some(d) = reste.find("{{") {
        let Some(f) = reste[d..].find("}}") else { break };
        let mut f = d + f;
        while reste[f + 2..].starts_with('}') { f += 1; }
        if !reste[..d].trim().is_empty() { r.push(reste[..d].into()); }
        r.push(reste[d + 2..f].into());
        reste = &reste[f + 2..];
    }
    if !reste.is_empty() { r.push(reste.into()); }
}
fn isole_dans(s: &Rc<str>, l: &[Rc<str>]) -> Vec<Rc<str>> {
    let (mut r, mut reste) = (Vec::new(), &**s);
    while !reste.is_empty() {
        // Le premier motif trouvé, le plus long à égalité ; jamais au milieu d'une commande.
        let m = l.iter().filter(|x| !x.is_empty()).filter_map(|x| reste.match_indices(&**x as &str).map(|p| p.0).find(|p| {
            let avant = &reste[..*p];
            let lettre = x.starts_with(|c: char| c.is_ascii_alphabetic());
            !(lettre && avant.rfind('\\').is_some_and(|k| avant[k + 1..].chars().all(|c| c.is_ascii_alphabetic())))
        }).map(|p| (p, x))).min_by_key(|(p, x)| (*p, usize::MAX - x.len()));
        let Some((p, x)) = m else { r.push(reste.into()); break };
        if p > 0 { r.push(reste[..p].into()); }
        r.push(x.clone());
        reste = &reste[p + x.len()..];
    }
    r
}
fn est_gras(s: &str) -> bool { matches!(s.to_uppercase().as_str(), "BOLD" | "SEMIBOLD" | "HEAVY" | "ULTRABOLD" | "ULTRAHEAVY") }
fn est_penche(s: &str) -> bool { matches!(s.to_uppercase().as_str(), "ITALIC" | "OBLIQUE") }
/// Police du moteur la plus proche de celle que nomme l'auteur : à largeur fixe, à empattements, ou bâton.
fn famille(s: &str) -> u8 {
    use crate::texte::glyphes::{MACHINE, MAIN, SANS};
    let s = s.to_lowercase();
    let a = |l: &[&str]| l.iter().any(|x| s.contains(x));
    if a(&["mono", "courier", "consolas", "menlo", "code", "typewriter"]) { MACHINE } else if !s.contains("sans") && a(&["times", "serif", "georgia", "garamond", "roman", "cambria", "palatino", "baskerville"]) { MAIN } else { SANS }
}
/// Places d'un mot dans un texte, ou d'une tranche écrite « [2:5] », comme chez Manim.
fn endroits(l: &[char], cle: &str) -> Vec<std::ops::Range<usize>> {
    let n = l.len() as i64;
    if let Some((a, b)) = cle.strip_prefix('[').and_then(|c| c.strip_suffix(']')).and_then(|c| c.split_once(':')) {
        let lit = |s: &str, d: i64| if s.trim().is_empty() { Some(d) } else { s.trim().parse::<i64>().ok().map(|x| if x < 0 { x + n } else { x }.clamp(0, n)) };
        if let (Some(a), Some(b)) = (lit(a, 0), lit(b, n)) { return if a < b { vec![a as usize..b as usize] } else { Vec::new() }; }
    }
    let m: Vec<char> = cle.chars().collect();
    if m.is_empty() || m.len() > l.len() { return Vec::new(); }
    let (mut r, mut k) = (Vec::new(), 0);
    while k + m.len() <= l.len() { if l[k..k + m.len()] == m[..] { r.push(k..k + m.len()); k += m.len(); } else { k += 1; } }
    r
}
