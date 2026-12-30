//! Formules, textes, nombres, matrices et tableaux : chaque lettre est un tracé, donc s'écrit et se transforme.
use super::formes::{DROITE, GAUCHE, HAUT, accolade, pointe, rectangle};
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::valeurs::Valeur;
use crate::scene::geometrie::{self as geo, O, P3};
use crate::scene::objet::{Donnees, Id, Nombre};
use crate::texte::compose::{self, Boite, COUPE, Forme};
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

    pub fn textes(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let police = match a.nomme("font_size") { Some(v) => Some(self.nombre(&v)?), None => None };
        let i = match n {
            "MathTex" | "Tex" | "SingleStringMathTex" => {
                let mut l = self.textes_de(a)?;
                if let Some(v) = a.nomme("tex_string") { l.push(self.chaine(&v)?); }
                let sep = match a.nomme("arg_separator") { Some(v) => self.chaine(&v)?, None => "".into() };
                if !sep.is_empty() { let k = l.len(); for s in l.iter_mut().take(k.saturating_sub(1)) { *s = format!("{s}{sep}").into(); } }
                let mut isole: Vec<Rc<str>> = match a.nomme("substrings_to_isolate") { Some(Valeur::Texte(s)) => vec![s], Some(v) => { let e = self.elements(&v)?; e.iter().map(|x| self.chaine(x)).collect::<Res<_>>()? } None => Vec::new() };
                let teintes: Vec<(Rc<str>, Valeur)> = match a.nomme("tex_to_color_map") { Some(Valeur::Dict(d)) => d.borrow().iter().map(|(k, v)| Ok((self.chaine(k)?, v.clone()))).collect::<Res<_>>()?, _ => Vec::new() };
                isole.extend(teintes.iter().map(|x| x.0.clone()));
                if !isole.is_empty() { l = l.iter().flat_map(|s| isole_dans(s, &isole)).collect(); }
                let i = self.formule(&l, police.unwrap_or(48.0), n == "Tex")?;
                self.habille(i, a)?;
                for (s, c) in teintes { let c = self.couleur(&c)?; self.teinte_tex(i, &s, c); }
                i
            }
            "Text" | "MarkupText" | "Paragraph" => {
                let l = self.textes_de(a)?;
                let mut s = l.join("\n");
                if let Some(v) = a.nomme("text") { s = self.chaine(&v)?.to_string(); }
                if n == "MarkupText" { s = sans_balises(&s); }
                let gras = a.nomme("weight").is_some_and(|v| matches!(&v, Valeur::Texte(s) if matches!(&**s, "BOLD" | "SEMIBOLD" | "HEAVY")));
                let italique = a.nomme("slant").is_some_and(|v| matches!(&v, Valeur::Texte(s) if &**s == "ITALIC"));
                for k in ["font", "line_spacing", "alignment"] { a.nomme(k); }
                let t2c = a.nomme("t2c");
                let i = self.prose(&s, police.unwrap_or(48.0), gras, italique)?;
                self.habille(i, a)?;
                if let Some(Valeur::Dict(d)) = t2c { let d = d.borrow().clone(); for (k, c) in d { let (k, c) = (self.chaine(&k)?, self.couleur(&c)?); self.teinte_mot(i, &s, &k, c); } }
                i
            }
            "Title" => {
                let l = self.textes_de(a)?;
                let trait_ = self.arg_vrai(a, "include_underline", true);
                a.nomme("match_underline_width_to_text");
                let i = self.formule(&l, police.unwrap_or(48.0), true)?;
                self.habille(i, a)?;
                let h = self.monde.taille(i)[1];
                self.monde.va(i, [0.0, self.cadre[1] / 2.0 - 0.5 - h / 2.0, 0.0]);
                if trait_ { let (c, l) = (self.monde.critique(i, [0.0, -1.0, 0.0]), self.cadre[0] / 2.0 - 1.0); let mut o = self.vierge("Line", crate::scene::geometrie::segment([-l, c[1] - 0.25, 0.0], [l, c[1] - 0.25, 0.0]).to_vec()); o.style.epaisseur = 2.0; let t = self.monde.ajoute(o); self.monde.m(i).enfants.push(t); }
                i
            }
            "BulletedList" => {
                let l = self.textes_de(a)?;
                let b = self.arg_nombre(a, "buff", 0.5)?;
                let p = police.unwrap_or(48.0);
                let mut e = Vec::new();
                for s in l { let i = self.formule(&[format!("$\\bullet$ {s}").into()], p, true)?; e.push(i); }
                let i = self.groupe(e);
                self.aligne_suite(i, [0.0, -1.0, 0.0], b, GAUCHE);
                self.monde.va(i, O);
                self.habille(i, a)?;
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

    /// Colorie les morceaux dont le TeX est `s`, ou à défaut les suites de lettres identiques.
    pub fn teinte_tex(&mut self, i: Id, s: &str, c: crate::couleurs::Couleur) {
        let l: Vec<Id> = self.monde.famille(i).into_iter().filter(|j| self.monde.o(*j).tex.as_deref() == Some(s)).collect();
        for j in l { self.colorie(j, &[c], true, true); }
    }
    fn teinte_mot(&mut self, i: Id, tout: &str, mot: &str, c: crate::couleurs::Couleur) {
        let visibles = |s: &str| s.chars().filter(|c| !c.is_whitespace()).count();
        // Un accent est un tracé de plus : on compte les lettres telles qu'elles sont dessinées.
        let traces = |s: &str| s.chars().filter(|c| !c.is_whitespace()).map(|c| compose::prose_simple(&c.to_string(), false, false).map_or(1, |b| b.pieces.len())).sum::<usize>();
        let _ = visibles;
        let e = self.monde.o(i).enfants.clone();
        for (k, _) in tout.match_indices(mot) { let d = traces(&tout[..k]); for j in e.iter().skip(d).take(traces(mot)) { self.colorie(*j, &[c], true, true); } }
    }

    fn cellule(&mut self, v: &Valeur, n: &str, police: f64) -> Res<Id> {
        if let Valeur::Objet(i) = v { return Ok(*i); }
        if n.starts_with("Decimal") { let x = self.nombre(v)?; return self.formule(&[format!("{x:.1}").replace('.', "{,}").into()], police, false); }
        let s = match v { Valeur::Reel(x) => x.to_string().replace('.', "{,}").into(), v => self.chaine(v)? };
        if n == "Table" { self.prose(&s, police, false, false) } else { self.formule(&[s], police, false) }
    }
    fn grille(&mut self, a: &mut Args, nom: &str) -> Res<Vec<Vec<Valeur>>> {
        let v = a.prend(nom).unwrap_or(Valeur::Rien);
        let l = self.elements(&v)?;
        let g = l.iter().map(|x| match x { Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Vecteur(_) => self.elements(x), x => Ok(vec![x.clone()]) }).collect::<Res<Vec<_>>>()?;
        if g.is_empty() || g[0].is_empty() || g.iter().any(|l| l.len() != g[0].len()) { return self.faute("Chaque ligne doit avoir le même nombre d'éléments."); }
        Ok(g)
    }
    fn matrice(&mut self, n: &str, police: Option<f64>, a: &mut Args) -> Res<Id> {
        let g = self.grille(a, "matrix")?;
        let (dv, dh) = (self.arg_nombre(a, "v_buff", 0.8)?, self.arg_nombre(a, "h_buff", 1.3)?);
        let bords = [("left_bracket", "["), ("right_bracket", "]")].map(|(k, d)| a.nomme(k).map_or(d.to_string(), |v| v.montre()));
        for k in ["element_to_mobject", "element_to_mobject_config", "bracket_h_buff", "bracket_v_buff", "element_alignment_corner", "bracket_config", "stretch_brackets", "add_background_rectangles_to_entries", "include_background_rectangle"] { a.nomme(k); }
        let (nl, nc) = (g.len(), g[0].len());
        let mut e = Vec::new();
        for (i, l) in g.iter().enumerate() { for (j, v) in l.iter().enumerate() { let c = self.cellule(v, n, police.unwrap_or(48.0))?; self.monde.va(c, [j as f64 * dh, -(i as f64) * dv, 0.0]); e.push(c); } }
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
        for l in &g { for v in l { e.push(if matches!(v, Valeur::Texte(s) if s.is_empty()) { self.groupe(Vec::new()) } else { self.cellule(v, n, police.unwrap_or(48.0))? }); } }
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
fn sans_balises(s: &str) -> String { let (mut r, mut dans) = (String::new(), false); for c in s.chars() { match c { '<' => dans = true, '>' if dans => dans = false, c if !dans => r.push(c), _ => {} } } r }
