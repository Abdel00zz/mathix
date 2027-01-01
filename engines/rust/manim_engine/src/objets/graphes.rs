//! Axes, courbes, aires, diagrammes et graphes. Une courbe est relevée sur sa fonction : ses trous, ses sauts et
//! ses angles sont cherchés, au lieu d'être lissés.
use super::formes::{BAS, DEVANT, DROITE, GAUCHE, HAUT, degrade, pointe, rectangle};
use crate::couleurs::{Theme, melange};
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::rapide::{Entree, Releve, Sortie};
use crate::langage::valeurs::{Valeur, liste, texte, vecteur};
use crate::scene::geometrie::{self as geo, O, P3, distance, fois, moins, plus, unitaire};
use crate::scene::objet::{Courbe, Donnees, Graduee, Id, Reperes, Style};
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

/// Réunit des réglages ; le premier qui parle l'emporte.
fn fusion(l: Vec<Args>) -> Args { let mut r = Args::default(); for a in l { for (n, v) in a.n { if !r.n.iter().any(|x| x.0 == n) { r.n.push((n, v)); } } } r }
fn regle(l: &[(&str, Valeur)]) -> Args { Args { p: Vec::new(), n: l.iter().map(|(n, v)| ((*n).into(), v.clone())).collect() } }
fn decimales(pas: f64) -> usize { (0..6).find(|n| { let x = pas * 10f64.powi(*n); (x - x.round()).abs() < 1e-7 }).unwrap_or(6) as usize }
/// Valeurs graduées : à partir de zéro s'il est sur l'axe, sinon du bord gauche.
pub fn graduations(g: &Graduee, bout: bool) -> Vec<f64> {
    if g.pas <= 0.0 || (g.max - g.min) / g.pas > 2000.0 { return Vec::new(); }
    let base = if g.min < 0.0 && g.max > 0.0 { 0.0 } else { g.min };
    let (a, b) = (((g.min - base) / g.pas - 1e-6).ceil() as i64, ((g.max - base) / g.pas + 1e-6).floor() as i64);
    (a..=b).map(|i| base + i as f64 * g.pas).filter(|x| bout || *x < g.max - 1e-6 * g.pas).collect()
}

/// Méthodes que seuls les repères et les axes savent faire.
pub const DE_REPERE: &[&str] = &["coords_to_point", "c2p", "number_to_point", "n2p", "polar_to_point", "pr2pt", "point_to_coords", "p2c", "point_to_number", "p2n", "get_origin", "get_axis", "get_x_axis", "get_y_axis", "get_unit_size", "get_x_unit_size", "get_y_unit_size", "add_numbers", "add_labels", "get_number_mobject", "plot", "plot_parametric_curve", "get_graph", "plot_polar_graph", "plot_implicit_curve", "plot_derivative_graph", "plot_antiderivative_graph", "plot_line_graph", "input_to_graph_point", "i2gp", "input_to_graph_coords", "i2gc", "slope_of_tangent", "angle_of_tangent", "get_axis_labels", "get_x_axis_label", "get_y_axis_label", "get_z_axis_label", "get_graph_label", "get_area", "get_riemann_rectangles", "get_vertical_line", "get_horizontal_line", "get_lines_to_point", "get_secant_slope_group", "get_line_from_axis_to_point"];

/// Les couches d'une image, du fond vers le lecteur. Un objet sans couche est à 0, avec les autres.
pub const COUCHES: [(&str, f64); 10] = [("fond", -40.0), ("grille", -30.0), ("aire", -20.0), ("axes", -10.0), ("nombres", -8.0), ("courbe", -5.0), ("objet", 0.0), ("point", 10.0), ("texte", 20.0), ("devant", 30.0)];
pub fn couche(nom: &str) -> Option<f64> { COUCHES.iter().find(|x| x.0 == nom).map(|x| x.1) }

impl Machine {
    pub fn reglages(&mut self, v: Option<Valeur>) -> Res<Args> {
        match v { None | Some(Valeur::Rien) => Ok(Args::default()), Some(Valeur::Dict(d)) => { let mut a = Args::default(); for (k, v) in d.borrow().iter() { a.n.push((self.chaine(k)?, v.clone())); } Ok(a) } Some(v) => self.faute(format!("Un dictionnaire de réglages est attendu, pas {}.", v.genre())) }
    }
    pub fn plage(&mut self, a: &mut Args, nom: &str, d: [f64; 3]) -> Res<[f64; 3]> {
        let v = if nom == "x_range" || a.n.iter().any(|x| &*x.0 == nom) { a.prend(nom) } else { None };
        let r = match v { None | Some(Valeur::Rien) => d, Some(v) => match v.nombres() { Some(l) if (2..=3).contains(&l.len()) => [l[0], l[1], l.get(2).copied().unwrap_or(d[2])], _ => return self.faute(format!("« {nom} » attend [début, fin] ou [début, fin, pas].")) } };
        if !(r[1] > r[0]) || !r.iter().all(|x| x.is_finite()) { return self.faute(format!("« {nom} » : la fin doit dépasser le début.")); }
        Ok(r)
    }
    /// Étiquette donnée par un objet, un nombre ou du TeX.
    pub fn etiquette(&mut self, v: &Valeur, police: f64) -> Res<Id> { if let Valeur::Objet(i) = v { return Ok(*i); } let s = match v { Valeur::Reel(x) => x.to_string().replace('.', "{,}").into(), v => self.chaine(v)? }; self.formule(&[s], police, false) }

    fn axe(&mut self, a: &mut Args) -> Res<Id> {
        let r = self.plage(a, "x_range", [-7.0, 7.0, 1.0])?;
        let long = match a.nomme("length") { Some(Valeur::Rien) | None => self.arg_nombre(a, "unit_size", 1.0)? * (r[1] - r[0]), Some(v) => self.nombre(&v)? };
        let tourne = self.arg_nombre(a, "rotation", 0.0)?;
        let (base, ecrites) = match a.nomme("scaling") { Some(Valeur::Tuple(l)) if l.len() == 3 => (self.nombre(&l[1])?, l[2].vrai()), _ => (0.0, false) };
        let g = Graduee { min: r[0], max: r[1], pas: r[2], base, net: self.arg_vrai(a, "_net", false) };
        let (avec, taille) = (self.arg_vrai(a, "include_ticks", true), self.arg_nombre(a, "tick_size", 0.1)?);
        let fleche = self.arg_vrai(a, "include_tip", false);
        let (tl, _) = (self.arg_nombre(a, "tip_width", 0.25)?.min(self.arg_nombre(a, "tip_height", 0.25)?), a.nomme("tip_shape"));
        let grands = a.nomme("numbers_with_elongated_ticks").and_then(|v| v.nombres()).unwrap_or_default();
        let multiple = self.arg_nombre(a, "longer_tick_multiple", 2.0)?;
        let sans_origine = self.arg_vrai(a, "exclude_origin_tick", false);
        let mut o = self.vierge("NumberLine", geo::segment([-long / 2.0, 0.0, 0.0], [long / 2.0, 0.0, 0.0]).to_vec());
        o.style.epaisseur = 2.0;
        o.donnees = Donnees::Graduee(Rc::new(g.clone()));
        let i = self.monde.ajoute(o);
        let mut traits = Vec::new();
        if avec { for x in graduations(&g, !fleche) {
            if sans_origine && x.abs() < 1e-9 { continue; }
            let (p, h) = (self.monde.n2p(i, g.valeur(x)), if grands.iter().any(|y| (y - x).abs() < 1e-6) { taille * multiple } else { taille });
            let mut t = self.vierge("Line", geo::segment(plus(p, [0.0, -h, 0.0]), plus(p, [0.0, h, 0.0])).to_vec());
            t.style.epaisseur = 2.0;
            traits.push(self.monde.ajoute(t));
        } }
        let ticks = self.groupe(traits);
        self.monde.m(i).enfants.push(ticks);
        self.monde.m(i).attributs.push(("ticks".into(), Valeur::Objet(ticks)));
        if fleche {
            let mut t = self.vierge("AxisTip", pointe([long / 2.0 + 0.3 * tl, 0.0, 0.0], DROITE, tl));
            t.style.epaisseur = 0.0;
            t.style.opacite_fond = 1.0;
            let t = self.monde.ajoute(t);
            self.monde.m(i).enfants.push(t);
            self.monde.m(i).attributs.push(("tip".into(), Valeur::Objet(t)));
        }
        let nombres = (self.arg_vrai(a, "include_numbers", false), a.nomme("numbers_to_include").and_then(|v| v.nombres()), a.nomme("numbers_to_exclude").and_then(|v| v.nombres()).unwrap_or_default());
        let police = self.arg_nombre(a, "font_size", 36.0)?;
        let vers = self.arg_point(a, "label_direction", BAS)?;
        let marge = self.arg_nombre(a, "line_to_number_buff", 0.25)?;
        let mut deci = { let v = a.nomme("decimal_number_config"); self.reglages(v)? };
        for k in ["label_constructor", "numbers_with_elongated"] { a.nomme(k); }
        self.habille(i, a)?;
        if tourne != 0.0 { self.monde.tourne(i, tourne, DEVANT, O); }
        self.monde.m(i).attributs.extend([("_vers".into(), vecteur(vers)), ("_marge".into(), Valeur::Reel(marge)), ("_police".into(), Valeur::Reel(police)), ("_fleche".into(), Valeur::Bool(fleche)), ("_exclus".into(), vecteur(nombres.2.clone())), ("_puissances".into(), Valeur::Bool(ecrites))]);
        if let Some(v) = deci.nomme("num_decimal_places") { self.monde.m(i).attributs.push(("_decimales".into(), v)); }
        if nombres.0 || nombres.1.is_some() { self.gradue(i, nombres.1, None)?; }
        Ok(i)
    }
    fn attribut_de(&self, i: Id, n: &str) -> Option<Valeur> { self.monde.o(i).attributs.iter().find(|x| &*x.0 == n).map(|x| x.1.clone()) }
    pub fn pose_attribut_de(&mut self, i: Id, n: &str, v: Valeur) { let l = &mut self.monde.m(i).attributs; match l.iter_mut().find(|x| &*x.0 == n) { Some(x) => x.1 = v, None => l.push((n.into(), v)) } }

    /// Écrit les nombres d'un axe, droits quel que soit l'axe.
    pub fn gradue(&mut self, i: Id, valeurs: Option<Vec<f64>>, textes: Option<Vec<(f64, Valeur)>>) -> Res<Id> {
        let Donnees::Graduee(g) = self.monde.o(i).donnees.clone() else { return self.faute("Cet objet n'est pas un axe gradué.") };
        let lit = |m: &Machine, n: &str, d: f64| m.attribut_de(i, n).and_then(|v| v.nombre()).unwrap_or(d);
        let (marge, police, fleche) = (lit(self, "_marge", 0.25), lit(self, "_police", 36.0), lit(self, "_fleche", 0.0) > 0.0);
        let vers = self.attribut_de(i, "_vers").map_or(Ok(BAS), |v| self.point(&v))?;
        let exclus = self.attribut_de(i, "_exclus").and_then(|v| v.nombres()).unwrap_or_default();
        let deci = self.attribut_de(i, "_decimales").and_then(|v| v.nombre()).map_or_else(|| decimales(g.pas).max(if (g.min / g.pas).fract().abs() > 1e-6 && g.min >= 0.0 { decimales(g.min) } else { 0 }), |x| x as usize);
        let l: Vec<(f64, Option<Valeur>)> = match (textes, valeurs) { (Some(l), _) => l.into_iter().map(|(x, v)| (x, Some(v))).collect(), (None, Some(v)) => v.into_iter().map(|x| (x, None)).collect(), _ => graduations(&g, !fleche).into_iter().filter(|x| g.base > 0.0 || !exclus.iter().any(|y| (x - y).abs() < 1e-9)).map(|x| (g.valeur(x), None)).collect() };
        let puissances = g.base > 0.0 && lit(self, "_puissances", 0.0) > 0.0;
        let style = self.monde.o(i).style;
        let liseret = crate::scene::objet::Lisere { teinte: self.fond, epaisseur: 0.32 * police, opacite: 1.0 };
        let mut e = Vec::new();
        for (x, v) in l {
            let t = match v { Some(v) => self.etiquette(&v, police)?, None if puissances => { let s = format!("{}^{{{}}}", g.base, (g.rang(x) * 1e6).round() / 1e6).replace('.', "{,}"); self.formule(&[s.into()], police, false)? } None => { let deci = if g.base > 0.0 { decimales(x) } else { deci }; let s = format!("{:.deci$}", if x.abs() < 1e-12 { 0.0 } else { x }).replace('.', "{,}"); self.formule(&[s.into()], police, false)? } };
            self.colorie(t, &[style.trait_], true, true);
            let p = self.monde.n2p(i, x);
            let mut m = self.vierge("VectorizedPoint", vec![p; 4]);
            m.style.opacite = 0.0;
            let m = self.monde.ajoute(m);
            self.a_cote(t, m, vers, marge, O);
            // Une ligne de la grille ou l'autre axe passe derrière le nombre sans le brouiller.
            self.monde.styles(t, |s| s.lisere = Some(liseret));
            e.push(t);
        }
        let n = self.groupe(e);
        self.monde.m(i).enfants.push(n);
        self.pose_attribut_de(i, "numbers", Valeur::Objet(n));
        Ok(n)
    }

    /// Deux ou trois axes qui se croisent à leur origine, centrés sur le milieu des plages.
    pub fn reperes(&mut self, n: &str, a: &mut Args) -> Res<Id> {
        let plan = matches!(n, "NumberPlane" | "ComplexPlane");
        let trois = n == "ThreeDAxes";
        let [dx, dy] = if trois { [[-6.0, 6.0, 1.0], [-5.0, 5.0, 1.0]] } else if plan { let d = [self.cadre[0] / 2.0, self.cadre[1] / 2.0]; [[-d[0], d[0], 1.0], [-d[1], d[1], 1.0]] } else { [[-7.0, 7.0, 1.0], [-4.0, 4.0, 1.0]] };
        let xr = self.plage(a, "x_range", dx)?;
        let yr = if a.p.is_empty() { self.plage(a, "y_range", dy)? } else { let v = a.p.remove(0); a.n.push(("y_range".into(), v)); self.plage(a, "y_range", dy)? };
        let zr = if trois { Some(self.plage(a, "z_range", [-4.0, 4.0, 1.0])?) } else { None };
        let long = |m: &Machine, a: &mut Args, k: &str, d: f64| -> Res<f64> { m.arg_nombre(a, k, d) };
        let xl = long(self, a, "x_length", if plan { xr[1] - xr[0] } else if trois { 10.5 } else { 12.0 })?;
        let yl = long(self, a, "y_length", if plan { yr[1] - yr[0] } else if trois { 10.5 } else { 6.0 })?;
        let zl = if trois { long(self, a, "z_length", 6.5)? } else { 0.0 };
        // Un repère soigné : quadrillage net et ajouré, axes prolongés, couches rangées.
        let soigne = !trois && self.arg_vrai(a, "soigne", false);
        let pointes = self.arg_vrai(a, "tips", !plan || soigne);
        let nombres = soigne && self.arg_vrai(a, "nombres", true);
        let noms = if soigne { match a.nomme("noms") { Some(v) if v.vrai() => self.elements(&v)?, _ => Vec::new() } } else { Vec::new() };
        let debord = if soigne { self.arg_nombre(a, "debord", 0.45)?.clamp(0.0, 3.0) } else { 0.0 };
        let tous = { let v = a.nomme("axis_config"); self.reglages(v)? };
        let base = if plan { regle(&[("include_ticks", Valeur::Bool(false)), ("line_to_number_buff", Valeur::Reel(0.1)), ("label_direction", vecteur([1.0, -1.0, 0.0])), ("font_size", Valeur::Ent(24))]) } else { Args::default() };
        let dit = a.nomme("background_line_style");
        let style_fond = self.reglages(dit.clone())?;
        let pales = self.arg_nombre(a, "faded_line_ratio", 1.0)?.max(0.0) as usize;
        // Sans style propre, les lignes pâles suivent les autres, tous les nombres divisés par deux.
        let style_pale = match a.nomme("faded_line_style") {
            None | Some(Valeur::Rien) => { let mut s = self.reglages(dit)?; for (_, v) in &mut s.n { if let Ok(x) = self.nombre(v) { *v = Valeur::Reel(x / 2.0); } } s }
            v => self.reglages(v)?,
        };
        let teinte_dite = style_fond.n.iter().any(|(k, _)| matches!(&**k, "stroke_color" | "color"));
        a.nomme("make_smooth_after_applying_functions");
        let copie = |x: &Args| Args { p: Vec::new(), n: x.n.clone() };
        let mut ids = Vec::new();
        for (k, (r, l, angle, vers)) in [(xr, xl, 0.0, BAS), (yr, yl, PI / 2.0, GAUCHE)].into_iter().chain(zr.map(|z| (z, zl, 0.0, GAUCHE))).enumerate() {
            let propre = { let v = a.nomme(["x_axis_config", "y_axis_config", "z_axis_config"][k]); self.reglages(v)? };
            let mut defauts = regle(&[("include_tip", Valeur::Bool(pointes)), ("numbers_to_exclude", vecteur([0.0]))]);
            if !plan || soigne { defauts.n.push(("label_direction".into(), vecteur(vers))); }
            if soigne {
                // L'encre d'un axe : franche, un peu plus épaisse que la grille.
                let encre = crate::couleurs::hexa(if self.theme == Theme::Clair { "#2b3550" } else { "#d3def2" }).unwrap_or_default();
                defauts.n.retain(|(n, _)| &**n != "include_tip");
                defauts.n.extend(regle(&[("include_tip", Valeur::Bool(false)), ("include_ticks", Valeur::Bool(!plan)), ("tick_size", Valeur::Reel(0.06)), ("stroke_width", Valeur::Reel(2.4)), ("color", Valeur::Couleur(encre)), ("include_numbers", Valeur::Bool(nombres)), ("font_size", Valeur::Ent(28)), ("line_to_number_buff", Valeur::Reel(0.14)), ("_net", Valeur::Bool(true))]).n);
            }
            let mut x = fusion(vec![regle(&[("x_range", vecteur(r)), ("length", Valeur::Reel(l)), ("rotation", Valeur::Reel(angle))]), propre, copie(&tous), if soigne { Args::default() } else { copie(&base) }, defauts]);
            let i = self.axe(&mut x)?;
            for (n, _) in &x.n { if !super::catalogue::SANS_EFFET.contains(&&**n) { self.avise(format!("Le réglage « {n} » des axes n'a pas d'effet ici.")); } }
            if k == 2 { self.monde.tourne(i, -PI / 2.0, HAUT, O); }
            let q = self.monde.n2p(i, self.monde.origine_axe(i));
            self.monde.deplace(i, fois(q, -1.0));
            ids.push(i);
        }
        let i = self.groupe(ids.clone());
        let o = self.monde.m(i);
        o.classe = "Axes";
        o.donnees = Donnees::Reperes(Rc::new(Reperes { x: ids[0], y: ids[1], z: ids.get(2).copied(), polaire: false }));
        o.attributs = vec![("x_axis".into(), Valeur::Objet(ids[0])), ("y_axis".into(), Valeur::Objet(ids[1]))];
        if let Some(z) = ids.get(2) { o.attributs.push(("z_axis".into(), Valeur::Objet(*z))); }
        let lu = |m: &Machine, k: usize, r: f64| if let Donnees::Graduee(g) = &m.monde.o(ids[k]).donnees { g.valeur(r) } else { r };
        let milieu = self.monde.c2p(i, [lu(self, 0, (xr[0] + xr[1]) / 2.0), lu(self, 1, (yr[0] + yr[1]) / 2.0), zr.map_or(0.0, |z| (z[0] + z[1]) / 2.0)]);
        self.monde.deplace(i, fois(milieu, -1.0));
        self.habille(i, a)?;
        if soigne { self.finition(i, [(xr, xl), (yr, yl)], &noms, pointes, nombres, debord)?; }
        if plan && soigne { let l = self.papier(i, [xr, yr], pales, [style_pale, style_fond], debord)?; let o = self.monde.m(i); o.enfants.insert(0, l[0]); o.attributs.push(("background_lines".into(), Valeur::Objet(l[1]))); o.classe = if n == "ComplexPlane" { "ComplexPlane" } else { "NumberPlane" }; }
        else if plan {
            let clair = self.theme == Theme::Clair;
            // Sur papier clair, la grille des figures TikZ : bleu-gris, fine, avec une ligne pâle entre deux unités.
            let c = if clair { crate::couleurs::hexa("#5b657a").unwrap_or_default() } else { self.teinte("BLUE_D") };
            let mut fond = Vec::new();
            for (fin, style) in [(true, style_pale), (false, style_fond)] {
                if fin && pales == 0 { continue; }
                let mut e = Vec::new();
                for (k, r, autre) in [(0, xr, yr), (1, yr, xr)] {
                    let pas = if fin { r[2] / (pales + 1) as f64 } else { r[2] };
                    for x in graduations(&Graduee { min: r[0], max: r[1], pas, base: 0.0, net: false }, true) {
                        let entier = ((x / r[2]) - (x / r[2]).round()).abs() < 1e-6;
                        if (fin && entier) || x.abs() < 1e-9 { continue; }
                        let p = |y: f64| if k == 0 { [lu(self, 0, x), lu(self, 1, y), 0.0] } else { [lu(self, 0, y), lu(self, 1, x), 0.0] };
                        let (p, q) = (self.monde.c2p(i, p(autre[0])), self.monde.c2p(i, p(autre[1])));
                        let o = self.vierge("Line", geo::segment(p, q).to_vec());
                        e.push(self.monde.ajoute(o));
                    }
                }
                let g = self.groupe(e);
                let (w, op) = match (fin, clair) { (true, true) => (1.0, 0.13), (true, false) => (1.0, 0.5), (false, true) => (1.5, 0.32), (false, false) => (2.0, 1.0) };
                // Une teinte choisie par la scène s'affiche pleine, comme dans Manim.
                let op = if teinte_dite { if fin { 0.5 } else { 1.0 } } else { op };
                self.monde.styles(g, |s| { s.trait_ = c; s.epaisseur = w; s.opacite = op; });
                let mut style = style;
                self.habille(g, &mut style)?;
                fond.push(g);
            }
            let nom = fond.last().copied();
            let o = self.monde.m(i);
            o.enfants.splice(0..0, fond);
            if let Some(g) = nom { o.attributs.push(("background_lines".into(), Valeur::Objet(g))); }
            o.classe = if n == "ComplexPlane" { "ComplexPlane" } else { "NumberPlane" };
        }
        Ok(i)
    }

    /// Termine un repère soigné : les axes dépassent la grille et finissent en pointe, l'origine et les axes ont leur nom, chaque chose a sa couche.
    fn finition(&mut self, i: Id, r: [([f64; 3], f64); 2], noms: &[Valeur], pointes: bool, nombres: bool, debord: f64) -> Res<()> {
        let axes = self.reperes_ids(i)?;
        for j in self.monde.famille(i) { self.monde.m(j).z = couche("axes").unwrap_or(0.0); }
        for (k, axe) in axes.iter().enumerate().take(2) {
            let (style, dedans) = (self.monde.o(*axe).style, r[k].0);
            let (p, q) = (self.monde.n2p(*axe, dedans[0]), self.monde.n2p(*axe, dedans[1]));
            let d = unitaire(moins(q, p));
            let bout = plus(q, fois(d, debord + if pointes { 0.12 } else { 0.0 }));
            let mut l = geo::segment(moins(p, fois(d, debord)), p).to_vec();
            l.extend(geo::segment(q, if pointes { moins(bout, fois(d, 0.14)) } else { bout }));
            let mut o = self.vierge("Line", l);
            (o.style, o.donnees, o.z) = (style, Donnees::Net, -10.0);
            let mut e = vec![self.monde.ajoute(o)];
            if pointes {
                let mut t = self.vierge("AxisTip", super::formes::pointe(bout, d, 0.2));
                (t.style, t.z) = (Style { fond: style.trait_, opacite_fond: 1.0, epaisseur: 0.0, ..style }, -10.0);
                e.push(self.monde.ajoute(t));
            }
            if let Some(v) = noms.get(k) {
                let t = self.etiquette(v, 34.0)?;
                self.colorie(t, &[style.trait_], true, true);
                // Au bout de l'axe horizontal, à gauche du bout de l'axe vertical : jamais sur un nombre.
                let (c, taille) = (self.monde.centre(t), self.monde.taille(t));
                self.monde.deplace(t, moins(plus(bout, if k == 0 { fois(d, 0.16 + taille[0] / 2.0) } else { plus(fois(GAUCHE, 0.18 + taille[0] / 2.0), fois(d, -0.04)) }), c));
                for j in self.monde.famille(t) { self.monde.m(j).z = -8.0; }
                e.push(t);
            }
            self.monde.m(*axe).enfants.extend(e);
        }
        if nombres {
            // Un seul zéro, dans l'angle des deux axes.
            if r.iter().all(|(r, _)| r[0] < 0.0 && r[1] > 0.0) {
                let t = self.formule(&["0".into()], 28.0, false)?;
                let encre = self.monde.o(axes[0]).style.trait_;
                self.colorie(t, &[encre], true, true);
                let (o, taille) = (self.monde.c2p(i, O), self.monde.taille(t));
                let c = self.monde.centre(t);
                self.monde.deplace(t, moins(plus(o, [-0.12 - taille[0] / 2.0, -0.14 - taille[1] / 2.0, 0.0]), c));
                self.monde.m(axes[0]).enfants.push(t);
                self.pose_attribut_de(i, "origine", Valeur::Objet(t));
            }
            for j in self.boites_de(i).into_iter().map(|x| x.0).collect::<Vec<_>>() { for j in self.monde.famille(j) { let o = self.monde.m(j); o.z = -8.0; o.style.lisere = None; } }
        }
        self.pose_attribut_de(i, "_soigne", Valeur::Reel(debord));
        Ok(())
    }
    /// Les nombres d'un repère et la place que chacun occupe, avec un peu d'air.
    fn boites_de(&mut self, i: Id) -> Vec<(Id, P3, P3)> {
        let mut l: Vec<Id> = Vec::new();
        for k in self.reperes_ids(i).unwrap_or_default() { if let Some(Valeur::Objet(n)) = self.attribut_de(k, "numbers") { l.extend(self.monde.o(n).enfants.iter().copied()); } }
        if let Some(Valeur::Objet(n)) = self.attribut_de(i, "origine") { l.push(n); }
        l.into_iter().filter_map(|n| self.monde.boite(n).map(|(a, b)| (n, plus(a, [-0.06, -0.06, 0.0]), plus(b, [0.06, 0.06, 0.0])))).collect()
    }
    /// Le quadrillage d'un repère soigné. Chaque finesse est un seul tracé : deux lignes qui se croisent ne se renforcent pas.
    /// Une ligne s'interrompt sous un nombre, et s'efface doucement au-delà du repère. Rend le groupe, puis les lignes principales.
    fn papier(&mut self, i: Id, r: [[f64; 3]; 2], pales: usize, styles: [Args; 2], debord: f64) -> Res<[Id; 2]> {
        let clair = self.theme == Theme::Clair;
        let encre = crate::couleurs::hexa(if clair { "#5b657a" } else { "#9db6e0" }).unwrap_or_default();
        let boites = self.boites_de(i);
        let (coin, fin) = (self.monde.c2p(i, [r[0][0], r[1][0], 0.0]), self.monde.c2p(i, [r[0][1], r[1][1], 0.0]));
        let (mut tout, mut nettes) = (Vec::new(), 0);
        for (fine, mut style) in [true, false].into_iter().zip(styles) {
            if fine && pales == 0 { continue; }
            // Au centre, puis les quatre bords qui s'effacent : bas, haut, gauche, droite.
            let mut l: [Vec<P3>; 5] = Default::default();
            for k in 0..2 {
                let pas = if fine { r[k][2] / (pales + 1) as f64 } else { r[k][2] };
                for x in graduations(&Graduee { min: r[k][0], max: r[k][1], pas, base: 0.0, net: false }, true) {
                    let entier = ((x / r[k][2]) - (x / r[k][2]).round()).abs() < 1e-6;
                    if (fine && entier) || x.abs() < 1e-9 { continue; }
                    let ici = self.monde.c2p(i, if k == 0 { [x, 0.0, 0.0] } else { [0.0, x, 0.0] })[k];
                    let j = 1 - k;
                    let place = |t: f64| if k == 0 { [ici, t, 0.0] } else { [t, ici, 0.0] };
                    let mut trous: Vec<(f64, f64)> = boites.iter().filter(|(_, a, b)| a[k] < ici && ici < b[k]).map(|(_, a, b)| (a[j], b[j])).collect();
                    trous.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let mut t = coin[j];
                    for (a, b) in trous { if a > t { l[0].extend(geo::segment(place(t), place(a.min(fin[j])))); } t = t.max(b); }
                    if t < fin[j] { l[0].extend(geo::segment(place(t), place(fin[j]))); }
                    if debord > 0.0 { l[1 + 2 * k].extend(geo::segment(place(coin[j] - debord), place(coin[j]))); l[2 + 2 * k].extend(geo::segment(place(fin[j]), place(fin[j] + debord))); }
                }
            }
            let (w, op) = match (fine, clair) { (true, true) => (1.0, 0.16), (true, false) => (1.0, 0.13), (false, true) => (1.3, 0.38), (false, false) => (1.3, 0.32) };
            let mut e = Vec::new();
            for (n, p) in l.into_iter().enumerate() {
                if p.is_empty() { continue; }
                let mut o = self.vierge("VMobject", p);
                (o.donnees, o.z) = (Donnees::Net, -30.0);
                o.style = Style { trait_: encre, epaisseur: w, opacite: op, ..o.style };
                e.push((n, self.monde.ajoute(o)));
            }
            let g = self.groupe(e.iter().map(|x| x.1).collect());
            self.monde.m(g).z = -30.0;
            self.habille(g, &mut style)?;
            for (n, j) in e { if n > 0 { let s = &mut self.monde.m(j).style; let t = s.trait_; let d = s.nuance(); d.trait2 = t; d.sens = if n < 3 { [0.0, 1.0] } else { [1.0, 0.0] }; d.part_trait = if n % 2 == 1 { [0.0, 1.0] } else { [1.0, 0.0] }; } }
            tout.push(g);
            nettes = g;
        }
        let g = self.groupe(tout);
        self.monde.m(g).z = -30.0;
        Ok([g, nettes])
    }

    /// Relève un tracé paramétré ; `None` là où il n'existe pas.
    pub fn suit_courbe(&mut self, a: f64, b: f64, n: usize, g: &mut dyn FnMut(&mut Machine, f64) -> Res<Option<P3>>) -> Res<Vec<P3>> {
        let mut lit = |m: &mut Machine, t: f64| -> Res<Option<P3>> {
            match g(m, t) { Ok(p) => Ok(p.filter(|p| p.iter().all(|x| x.is_finite() && x.abs() < 60.0))), Err(e) if e.domaine() => Ok(None), Err(e) => Err(e) }
        };
        // Morceaux continus, en (paramètre, point).
        let mut morceaux: Vec<Vec<(f64, P3)>> = vec![Vec::new()];
        let mut avant: Option<(f64, Option<P3>)> = None;
        for i in 0..=n {
            let t = a + (b - a) * i as f64 / n as f64;
            let p = lit(self, t)?;
            if let Some((s, q)) = avant {
                match (q, p) {
                    (Some(q), Some(p)) if distance(q, p) > 0.35 => {
                        // Grand pas : on affine, et l'on coupe si le saut résiste.
                        let mut pile = vec![(s, q, t, p, 0)];
                        while let Some((s, q, t, p, d)) = pile.pop() {
                            let ecart = distance(q, p);
                            if ecart <= 0.35 || d >= 14 {
                                if ecart > 0.35 { morceaux.push(Vec::new()); }
                                if t < a + (b - a) * i as f64 / n as f64 - 1e-15 * (b - a) { morceaux.last_mut().unwrap().push((t, p)); }
                                continue;
                            }
                            let m = (s + t) / 2.0;
                            match lit(self, m)? { Some(r) => { pile.push((m, r, t, p, d + 1)); pile.push((s, q, m, r, d + 1)); } None => { morceaux.push(Vec::new()); } }
                        }
                    }
                    (Some(q), None) => { let (x, y) = self.bord(&mut lit, (s, q), t)?; if x != s { morceaux.last_mut().unwrap().push((x, y)); } morceaux.push(Vec::new()); }
                    (None, Some(p)) => { let (x, y) = self.bord(&mut lit, (t, p), s)?; if x != t { morceaux.last_mut().unwrap().push((x, y)); } }
                    _ => {}
                }
            }
            if let Some(p) = p { morceaux.last_mut().unwrap().push((t, p)); }
            avant = Some((t, p));
        }
        let mut r = Vec::new();
        for m in morceaux {
            let p: Vec<P3> = m.iter().map(|x| x.1).collect();
            if p.len() < 2 { continue; }
            // Un angle vif sépare deux courbes lisses.
            let tour = |i: usize| { let (u, v) = (unitaire(moins(p[i], p[i - 1])), unitaire(moins(p[i + 1], p[i]))); geo::scalaire(u, v).clamp(-1.0, 1.0).acos() };
            let mut debut = 0;
            for i in 2..p.len().saturating_sub(2) { let t = tour(i); if t > 0.35 && tour(i - 1) < 0.3 * t && tour(i + 1) < 0.3 * t { r.extend(geo::lisse(&p[debut..=i])); debut = i; } }
            r.extend(geo::lisse(&p[debut..]));
        }
        Ok(r)
    }
    /// Dernier point défini entre un point connu et un paramètre où la courbe n'existe pas.
    fn bord(&mut self, lit: &mut dyn FnMut(&mut Machine, f64) -> Res<Option<P3>>, (mut s, mut p): (f64, P3), mut t: f64) -> Res<(f64, P3)> {
        for _ in 0..24 { let m = (s + t) / 2.0; match lit(self, m)? { Some(q) => { s = m; p = q; } None => t = m } }
        Ok((s, p))
    }
    /// Tracé de y = f(x) dans un repère, ou dans la scène.
    fn trace_fonction(&mut self, f: &Valeur, axes: Option<Id>, a: f64, b: f64) -> Res<Vec<P3>> { self.trace_entre(f, axes, a, b, [f64::NEG_INFINITY, f64::INFINITY]) }
    /// La même, coupée là où elle sort de `h` : une courbe ne quitte pas la feuille d'un repère soigné.
    fn trace_entre(&mut self, f: &Valeur, axes: Option<Id>, a: f64, b: f64, h: [f64; 2]) -> Res<Vec<P3>> {
        let mut f = Releve::new(self, f, &[Entree::Reel], Sortie::Nombre);
        self.suit_courbe(a, b, 100, &mut |m, x| Ok(f.image(m, &[x])?.filter(|p| h[0] <= p[0] && p[0] <= h[1]).map(|p| match axes { Some(i) => m.monde.c2p(i, [x, p[0], 0.0]), None => [x, p[0], 0.0] })))
    }
    fn trace_parametre(&mut self, f: &Valeur, axes: Option<Id>, a: f64, b: f64) -> Res<Vec<P3>> {
        let mut f = Releve::new(self, f, &[Entree::Reel], Sortie::Point);
        self.suit_courbe(a, b, 160, &mut |m, t| Ok(f.image(m, &[t])?.map(|p| match axes { Some(i) => m.monde.c2p(i, p), None => p })))
    }
    fn courbe(&mut self, f: Valeur, axes: Option<Id>, r: [f64; 2], param: bool, a: &mut Args) -> Res<Id> {
        for k in ["discontinuities", "dt", "colorscale", "colorscale_axis", "use_smoothing"] { a.nomme(k); }
        let l = if param { self.trace_parametre(&f, axes, r[0], r[1])? } else { let h = self.feuille(axes); self.trace_entre(&f, axes, r[0], r[1], h)? };
        if l.is_empty() { self.avise("Cette courbe n'a aucun point visible : vérifiez la fonction et sa plage."); }
        let mut o = self.vierge("ParametricFunction", l);
        o.donnees = Donnees::Courbe(Rc::new(Courbe { f, min: r[0], max: r[1], axes, param }));
        let i = self.monde.ajoute(o);
        self.habille(i, a)?;
        Ok(i)
    }
    /// Les hauteurs qu'une courbe peut prendre : toutes, ou celles de la feuille d'un repère soigné et de son bord.
    fn feuille(&self, axes: Option<Id>) -> [f64; 2] {
        let Some((i, debord)) = axes.and_then(|i| self.attribut_de(i, "_soigne").and_then(|v| v.nombre()).map(|d| (i, d))) else { return [f64::NEG_INFINITY, f64::INFINITY] };
        let [a, b, _] = self.plage_axe(i, 1);
        let u = distance(self.monde.c2p(i, [0.0, 1.0, 0.0]), self.monde.c2p(i, O)).max(1e-9);
        [a - debord / u, b + debord / u]
    }
    fn donnees_courbe(&self, i: Id) -> Res<Rc<Courbe>> { if let Donnees::Courbe(c) = &self.monde.o(i).donnees { Ok(c.clone()) } else { self.faute("Une courbe tracée par axes.plot est attendue.") } }
    fn plage_axe(&self, i: Id, k: usize) -> [f64; 3] { if let Donnees::Reperes(r) = &self.monde.o(i).donnees && let Donnees::Graduee(g) = &self.monde.o(if k == 0 { r.x } else { r.y }).donnees { [g.valeur(g.min), g.valeur(g.max), g.pas] } else { [-7.0, 7.0, 1.0] } }
    fn image_de(&mut self, c: &Rc<Courbe>, x: f64) -> Res<P3> {
        if c.param { let p = self.rappelle(&c.f, vec![Valeur::Reel(x)])?; return self.point(&p); }
        let y = self.rappelle(&c.f, vec![Valeur::Reel(x)])?;
        Ok([x, self.nombre(&y)?, 0.0])
    }
    pub fn point_courbe(&mut self, axes: Option<Id>, courbe: Id, x: f64) -> Res<P3> { let c = self.donnees_courbe(courbe)?; let p = self.image_de(&c, x)?; Ok(match axes.or(c.axes) { Some(i) => self.monde.c2p(i, p), None => p }) }
    pub fn pente(&mut self, courbe: Id, x: f64) -> Res<f64> { let c = self.donnees_courbe(courbe)?; let h = 1e-5 * (1.0 + x.abs()); let (p, q) = (self.image_de(&c, x - h)?, self.image_de(&c, x + h)?); Ok((q[1] - p[1]) / (q[0] - p[0])) }
    pub fn integrale(&mut self, courbe: Id, a: f64, b: f64) -> Res<f64> { let c = self.donnees_courbe(courbe)?; let n = 40; let h = (b - a) / f64::from(n); let mut s = 0.0; for i in 0..=n { let y = self.image_de(&c, a + h * f64::from(i))?[1]; s += y * if i == 0 || i == n { 1.0 } else if i % 2 == 1 { 4.0 } else { 2.0 }; } Ok(s * h / 3.0) }

    /// Méthodes propres aux repères et aux axes.
    pub fn methode_repere(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let r = self.methode_du_repere(i, n, a)?;
        // Dans un repère soigné, une aire passe sous les axes et une courbe au-dessus, quel que soit l'ordre d'écriture.
        let z = match n { "plot" | "get_graph" | "plot_parametric_curve" | "plot_implicit_curve" | "plot_line_graph" => "courbe", "get_area" | "get_riemann_rectangles" => "aire", _ => return Ok(r) };
        if let (Some(Valeur::Objet(o)), Some(_), Some(z)) = (&r, self.attribut_de(i, "_soigne"), couche(z)) { for j in self.monde.famille(*o) { let o = self.monde.m(j); if o.z == 0.0 { o.z = z; } } }
        Ok(r)
    }
    fn methode_du_repere(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let axes = matches!(self.monde.o(i).donnees, Donnees::Reperes(_));
        let jaune = self.teinte("YELLOW");
        Ok(Some(match n {
            "coords_to_point" | "c2p" | "number_to_point" | "n2p" | "polar_to_point" | "pr2pt" => {
                // Des abscisses et des ordonnées en tableaux : une ligne par coordonnée, comme dans Manim.
                if a.p.len() > 1 && n.starts_with('c') && a.p.iter().any(|v| matches!(v, Valeur::Tableau(t) if t.forme.rang() == 1) || matches!(v, Valeur::Liste(_))) {
                    let l = std::mem::take(&mut a.p).iter().map(|v| v.nombres().or_else(|| v.nombre().map(|x| vec![x]))).collect::<Option<Vec<_>>>();
                    let Some(l) = l else { return self.faute("Des coordonnées sont attendues."); };
                    let k = l.iter().map(Vec::len).max().unwrap_or(0);
                    if l.iter().any(|x| x.len() != k && x.len() != 1) { return self.faute("Ces listes de coordonnées n'ont pas la même longueur."); }
                    let c = |j: usize, i: usize| l.get(j).map_or(0.0, |x| if x.len() == 1 { x[0] } else { x[i] });
                    let p: Vec<P3> = (0..k).map(|j| self.monde.c2p(i, [c(0, j), c(1, j), c(2, j)])).collect();
                    return Ok(Some(super::outils::grille(&(0..3).map(|d| p.iter().map(|p| p[d]).collect()).collect::<Vec<_>>())));
                }
                if let [Valeur::Tableau(t)] = &a.p[..] && t.forme.rang() == 2 { let p: Vec<P3> = self.elements(&a.p[0].clone())?.iter().map(|x| self.point(x).map(|p| self.monde.c2p(i, p))).collect::<Res<_>>()?; return Ok(Some(super::outils::grille3(&p))); }
                // Une liste de points rend une liste de points.
                if a.p.len() == 1 { let v = a.p[0].clone(); match &v { Valeur::Complexe(x, y) => return Ok(Some(vecteur(self.monde.c2p(i, [*x, *y, 0.0])))), Valeur::Liste(_) | Valeur::Tuple(_) if v.nombres().is_none() => { let e = self.elements(&v)?; let mut r = Vec::new(); for x in e { let p = self.point(&x)?; r.push(vecteur(self.monde.c2p(i, p))); } return Ok(Some(liste(r))); } _ => {} } }
                let l = match a.p.first().and_then(|v| v.nombres()) { Some(l) if a.p.len() == 1 => l, _ => a.p.iter().map(|v| self.nombre(v)).collect::<Res<Vec<_>>>()? };
                if l.is_empty() || l.len() > 3 || !l.iter().all(|x| x.is_finite()) { return self.faute("Des coordonnées sont attendues."); }
                let mut c = [l[0], l.get(1).copied().unwrap_or(0.0), l.get(2).copied().unwrap_or(0.0)];
                let polaire = n.starts_with('p') && l.len() > 1;
                if polaire { c = [l[0] * l[1].cos(), l[0] * l[1].sin(), 0.0]; }
                a.p.clear();
                vecteur(self.monde.c2p(i, c))
            }
            "point_to_coords" | "p2c" => { let p = self.place_point(a, "point", O)?; let c = self.monde.p2c(i, p); let trois = matches!(&self.monde.o(i).donnees, Donnees::Reperes(r) if r.z.is_some()); vecteur(if trois { c.to_vec() } else { c[..2].to_vec() }) }
            "point_to_number" | "p2n" => { let p = self.place_point(a, "point", O)?; let c = self.monde.p2c(i, p); if self.monde.o(i).classe == "ComplexPlane" { Valeur::Complexe(c[0], c[1]) } else { Valeur::Reel(c[0]) } }
            "get_origin" => vecteur(self.monde.c2p(i, O)),
            "get_axes" => { let e = self.reperes_ids(i)?; Valeur::Objet(self.groupe(e)) }
            "get_axis" => { let v = a.prend("index").unwrap_or(Valeur::Ent(0)); let e = self.reperes_ids(i)?; let k = self.rang(&v, e.len())?; Valeur::Objet(e[k]) }
            "get_x_axis" => Valeur::Objet(self.reperes_ids(i)?[0]),
            "get_y_axis" => Valeur::Objet(self.reperes_ids(i)?[1]),
            "get_unit_size" | "get_x_unit_size" | "get_y_unit_size" => { let k = if axes { self.reperes_ids(i)?[usize::from(n.contains("_y_"))] } else { i }; Valeur::Reel(distance(self.monde.n2p(k, 1.0), self.monde.n2p(k, 0.0))) }
            "add_numbers" => { let v = a.prend("x_values").and_then(|v| v.nombres()); if let Some(x) = a.nomme("excluding") { self.pose_attribut_de(i, "_exclus", x); } if let Some(x) = a.nomme("font_size") { self.pose_attribut_de(i, "_police", x); } self.gradue(i, v, None)?; Valeur::Objet(i) }
            "add_labels" => { let v = a.prend("dict_values").unwrap_or(Valeur::Rien); let Valeur::Dict(d) = v else { return self.faute("Un dictionnaire {valeur: étiquette} est attendu.") }; if let Some(x) = a.nomme("font_size") { self.pose_attribut_de(i, "_police", x); } let l = d.borrow().iter().map(|(k, v)| Ok((self.nombre(k)?, v.clone()))).collect::<Res<Vec<_>>>()?; self.gradue(i, None, Some(l))?; Valeur::Objet(i) }
            "get_number_mobject" => { let x = self.place_nombre(a, "x", 0.0)?; let g = self.gradue(i, Some(vec![x]), None)?; self.monde.m(i).enfants.pop(); Valeur::Objet(self.monde.o(g).enfants[0]) }
            "add_coordinates" if self.monde.o(i).classe == "PolarPlane" => {
                let r = a.prend("r_values").and_then(|v| v.nombres());
                a.prend("a_values");
                let x = self.reperes_ids(i)?[0];
                let Donnees::Graduee(g) = &self.monde.o(x).donnees else { return Ok(None) };
                // Les rayons se lisent sur la moitié droite de l'axe.
                let r = r.unwrap_or_else(|| (0..=(g.max / g.pas + 1e-6) as i64).map(|k| k as f64 * g.pas).collect());
                self.gradue(x, Some(r), None)?;
                self.azimuts(i)?;
                Valeur::Objet(i)
            }
            "add_coordinates" => {
                let v = std::mem::take(&mut a.p);
                for (k, x) in self.reperes_ids(i)?.into_iter().enumerate() {
                    match v.get(k) { Some(Valeur::Rien) => {} Some(Valeur::Dict(d)) => { let l = d.borrow().iter().map(|(k, v)| Ok((self.nombre(k)?, v.clone()))).collect::<Res<Vec<_>>>()?; self.gradue(x, None, Some(l))?; } Some(l) => { let l = l.nombres(); self.gradue(x, l, None)?; } None => { self.gradue(x, None, None)?; } }
                }
                Valeur::Objet(i)
            }
            "plot" | "plot_parametric_curve" | "get_graph" => {
                let param = n == "plot_parametric_curve";
                let f = a.prend("function").unwrap_or(Valeur::Rien);
                let d = self.plage_axe(i, 0);
                let r = self.plage(a, if a.n.iter().any(|x| &*x.0 == "t_range") { "t_range" } else { "x_range" }, if param { [0.0, 1.0, 0.0] } else { d })?;
                Valeur::Objet(self.courbe(f, Some(i), [r[0], r[1]], param, a)?)
            }
            "plot_polar_graph" => { let f = a.prend("r_func").unwrap_or(Valeur::Rien); let r = if let Some(v) = a.prend("theta_range") { v.nombres().unwrap_or(vec![0.0, TAU]) } else { vec![0.0, TAU] }; Valeur::Objet(self.courbe(Valeur::Methode(Rc::new((f, "__polaire".into()))), Some(i), [r[0], r[1]], true, a)?) }
            "plot_implicit_curve" => { let f = a.prend("func").unwrap_or(Valeur::Rien); let (x, y) = (self.plage_axe(i, 0), self.plage_axe(i, 1)); Valeur::Objet(self.implicite(&f, Some(i), x, y, a)?) }
            "plot_derivative_graph" | "plot_antiderivative_graph" => {
                let g = self.arg_objet(a, "graph")?;
                let c = self.donnees_courbe(g)?;
                let derive = n == "plot_derivative_graph";
                let y0 = if derive { 0.0 } else { self.arg_nombre(a, "y_intercept", 0.0)? };
                let r = self.plage(a, "x_range", [c.min, c.max, 1.0])?;
                if derive && !a.n.iter().any(|x| &*x.0 == "color") { let v = self.teinte("GREEN"); a.n.push(("color".into(), Valeur::Couleur(v))); }
                let f = Valeur::Methode(Rc::new((Valeur::Objet(g), if derive { "__derivee".into() } else { format!("__primitive:{y0}").into() })));
                Valeur::Objet(self.courbe(f, Some(i), [r[0], r[1]], false, a)?)
            }
            "plot_line_graph" => {
                let (x, y) = (a.prend("x_values").and_then(|v| v.nombres()).unwrap_or_default(), a.prend("y_values").and_then(|v| v.nombres()).unwrap_or_default());
                if x.len() != y.len() || x.is_empty() { return self.faute("Il faut autant d'abscisses que d'ordonnées."); }
                let c = match a.nomme("line_color") { Some(v) => self.couleur(&v)?, None => jaune };
                let (points, r) = (self.arg_vrai(a, "add_vertex_dots", true), self.arg_nombre(a, "vertex_dot_radius", 0.08)?);
                let mut style = { let v = a.nomme("vertex_dot_style"); self.reglages(v)? };
                let p: Vec<P3> = x.iter().zip(&y).map(|(x, y)| self.monde.c2p(i, [*x, *y, 0.0])).collect();
                let t = self.trace("VMobject", geo::brisee(&p, false), a)?;
                self.colorie(t, &[c], true, false);
                let mut e = Vec::new();
                if points { for q in &p { let mut o = self.vierge("Dot", geo::arc(*q, r, 0.0, TAU)); o.style.opacite_fond = 1.0; o.style.epaisseur = 0.0; e.push(self.monde.ajoute(o)); } }
                let s = self.groupe(e);
                self.habille(s, &mut style)?;
                let g = self.groupe(vec![t, s]);
                self.pose_attribut_de(g, "line_graph", Valeur::Objet(t));
                self.pose_attribut_de(g, "vertex_dots", Valeur::Objet(s));
                Valeur::Objet(g)
            }
            "input_to_graph_point" | "i2gp" => { let x = self.place_nombre(a, "x", 0.0)?; let g = self.arg_objet(a, "graph")?; vecteur(self.point_courbe(Some(i), g, x)?) }
            "input_to_graph_coords" | "i2gc" => { let x = self.place_nombre(a, "x", 0.0)?; let g = self.arg_objet(a, "graph")?; let c = self.donnees_courbe(g)?; let p = self.image_de(&c, x)?; vecteur([p[0], p[1]]) }
            "slope_of_tangent" => { let x = self.place_nombre(a, "x", 0.0)?; let g = self.arg_objet(a, "graph")?; Valeur::Reel(self.pente(g, x)?) }
            "angle_of_tangent" => { let x = self.place_nombre(a, "x", 0.0)?; let g = self.arg_objet(a, "graph")?; let h = 1e-4; let (p, q) = (self.point_courbe(Some(i), g, x - h)?, self.point_courbe(Some(i), g, x + h)?); Valeur::Reel(geo::angle_de(moins(q, p))) }
            "get_axis_labels" => {
                let (x, y) = (a.prend("x_label").unwrap_or(Valeur::Texte("x".into())), a.prend("y_label").unwrap_or(Valeur::Texte("y".into())));
                let (x, y) = (self.nom_axe(i, 0, &x, a)?, self.nom_axe(i, 1, &y, a)?);
                Valeur::Objet(self.groupe(vec![x, y]))
            }
            "get_x_axis_label" | "get_y_axis_label" | "get_z_axis_label" => { let v = a.prend("label").unwrap_or(Valeur::Rien); Valeur::Objet(self.nom_axe(i, match n.as_bytes()[4] { b'x' => 0, b'y' => 1, _ => 2 }, &v, a)?) }
            "get_graph_label" => {
                let g = self.arg_objet(a, "graph")?;
                let v = a.prend("label").unwrap_or(Valeur::Texte("f(x)".into()));
                let c = self.donnees_courbe(g)?;
                let x = self.place_nombre(a, "x_val", c.max)?;
                let (d, m) = (self.place_point(a, "direction", DROITE)?, self.arg_nombre(a, "buff", 0.25)?);
                let t = self.etiquette(&v, 48.0)?;
                let teinte = match a.nomme("color") { Some(Valeur::Rien) | None => self.monde.o(g).style.trait_, Some(v) => self.couleur(&v)? };
                self.colorie(t, &[teinte], true, true);
                let p = self.point_courbe(Some(i), g, x)?;
                let q = self.vierge("VectorizedPoint", vec![p; 4]);
                let q = self.monde.ajoute(q);
                self.a_cote(t, q, d, m, O);
                if self.arg_vrai(a, "dot", false) { let mut o = self.vierge("Dot", geo::arc(p, 0.08, 0.0, TAU)); o.style.fond = teinte; o.style.opacite_fond = 1.0; o.style.epaisseur = 0.0; let o = self.monde.ajoute(o); self.monde.m(t).enfants.push(o); }
                Valeur::Objet(t)
            }
            "get_area" => {
                let g = self.arg_objet(a, "graph")?;
                let c = self.donnees_courbe(g)?;
                let r = self.plage(a, "x_range", [c.min, c.max, 1.0])?;
                let teintes = match a.nomme("color") { Some(v) => self.couleurs(&v)?, None => vec![self.teinte("BLUE"), self.teinte("GREEN")] };
                let op = a.nomme("opacity").or_else(|| a.nomme("fill_opacity")).unwrap_or(Valeur::Reel(0.3));
                let sens = self.arg_point(a, "sheen_direction", [-1.0, 1.0, 0.0])?;
                let autre = match a.nomme("bounded_graph") { Some(Valeur::Rien) | None => None, Some(v) => Some(self.objet(&v)?) };
                let mut l = if c.param { self.trace_parametre(&c.f, Some(i), r[0], r[1])? } else { self.trace_fonction(&c.f, Some(i), r[0], r[1])? };
                if l.is_empty() { return self.faute("Cette aire est vide."); }
                let mut base = match autre { Some(b) => { let d = self.donnees_courbe(b)?; self.trace_fonction(&d.f, Some(i), r[0], r[1])? } None => { let (p, q) = (self.monde.p2c(i, l[0]), self.monde.p2c(i, l[l.len() - 1])); geo::segment(self.monde.c2p(i, [p[0], 0.0, 0.0]), self.monde.c2p(i, [q[0], 0.0, 0.0])).to_vec() } };
                if base.is_empty() { return self.faute("Cette aire est vide : la courbe qui la borde n'est pas définie ici."); }
                base.reverse();
                let (fin, debut) = (l[l.len() - 1], l[0]);
                l.extend(geo::segment(fin, base[0]));
                let bas = base[base.len() - 1];
                l.extend(base);
                l.extend(geo::segment(bas, debut));
                let k = self.trace("VMobject", l, a)?;
                self.monde.styles(k, |s| s.epaisseur = 0.0);
                self.colorie(k, &teintes, false, true);
                self.opacite_fond(k, &op)?;
                self.sens_degrade(k, sens);
                Valeur::Objet(k)
            }
            "get_riemann_rectangles" => {
                let g = self.arg_objet(a, "graph")?;
                let c = self.donnees_courbe(g)?;
                let r = self.plage(a, "x_range", [c.min, c.max, 1.0])?;
                let dx = self.place_nombre(a, "dx", 0.1)?;
                if !(dx > 0.0) || (r[1] - r[0]) / dx > 2000.0 { return self.faute("Le pas « dx » donne trop de rectangles."); }
                let ou = match a.nomme("input_sample_type") { Some(v) => match &*self.chaine(&v)? { "left" => 0.0, "right" => 1.0, "center" => 0.5, _ => return self.faute("« input_sample_type » vaut left, right ou center.") }, None => 0.0 };
                let teintes = match a.nomme("color") { Some(v) => self.couleurs(&v)?, None => vec![self.teinte("BLUE"), self.teinte("GREEN")] };
                let (signe, w) = (self.arg_vrai(a, "show_signed_area", true), self.arg_nombre(a, "stroke_width", 1.0)?);
                let bord = match a.nomme("stroke_color") { Some(v) => self.couleur(&v)?, None => self.fond };
                let op = self.arg_nombre(a, "fill_opacity", 1.0)?;
                let autre = match a.nomme("bounded_graph") { Some(Valeur::Rien) | None => None, Some(v) => { let b = self.objet(&v)?; Some(self.donnees_courbe(b)?) } };
                for k in ["blend", "width_scale_factor"] { a.nomme(k); }
                let nb = ((r[1] - r[0]) / dx - 1e-9).ceil() as usize;
                let rouge = self.teinte("RED");
                let mut e = Vec::new();
                for k in 0..nb {
                    let x = r[0] + k as f64 * dx;
                    let (y, bas) = (self.image_de(&c, x + ou * dx)?[1], match &autre { Some(b) => self.image_de(b, x + ou * dx)?[1], None => 0.0 });
                    let p = [[x, bas], [x + dx, bas], [x + dx, y], [x, y]].map(|q| self.monde.c2p(i, [q[0], q[1], 0.0]));
                    let mut o = self.vierge("Rectangle", geo::brisee(&p, true));
                    let t = degrade(&teintes, if nb > 1 { k as f64 / (nb - 1) as f64 } else { 0.0 });
                    o.style = crate::scene::objet::Style { trait_: bord, epaisseur: w, opacite: 1.0, fond: if signe && y < bas { rouge } else { t }, opacite_fond: op, ..Default::default() };
                    e.push(self.monde.ajoute(o));
                }
                Valeur::Objet(self.groupe(e))
            }
            "get_vertical_line" | "get_horizontal_line" | "get_lines_to_point" => {
                let p = self.place_point(a, "point", O)?;
                let mut style = { let v = a.nomme("line_config"); self.reglages(v)? };
                let plein = a.nomme("line_func").is_some_and(|v| matches!(&v, Valeur::Interne(n) if &**n == "Line"));
                let c = self.monde.p2c(i, p);
                let mut e = Vec::new();
                for (oui, q) in [(n != "get_vertical_line", [0.0, c[1], c[2]]), (n != "get_horizontal_line", [c[0], 0.0, c[2]])] {
                    if !oui { continue; }
                    let q = self.monde.c2p(i, q);
                    let mut o = self.vierge("Line", geo::segment(q, p).to_vec());
                    o.style.epaisseur = 2.0;
                    let k = self.monde.ajoute(o);
                    let l = distance(p, q);
                    if !plein && l > 1e-6 { self.pointille(k, (l / 0.1).ceil().max(2.0) as usize, 0.5); }
                    e.push(k);
                }
                let k = if e.len() == 1 { e[0] } else { self.groupe(e) };
                self.habille(k, a)?;
                self.habille(k, &mut style)?;
                Valeur::Objet(k)
            }
            "get_T_label" => {
                let x = self.place_nombre(a, "x_val", 0.0)?;
                let g = self.arg_objet(a, "graph")?;
                let e = a.nomme("label");
                let teinte = |m: &mut Self, a: &mut Args, k: &str| match a.nomme(k) { Some(v) if !matches!(v, Valeur::Rien) => m.couleur(&v).map(Some), _ => Ok(None) };
                let (du_nom, du_bout, du_trait) = (teinte(self, a, "label_color")?, teinte(self, a, "triangle_color")?, teinte(self, a, "line_color")?);
                let grand = self.arg_nombre(a, "triangle_size", 0.25)?;
                let (p, q) = (self.point_courbe(Some(i), g, x)?, self.monde.c2p(i, [x, 0.0, 0.0]));
                let t = match a.nomme("line_func") { Some(f) => { let v = self.rappelle(&f, vec![vecteur(q), vecteur(p)])?; self.objet(&v)? } None => { let o = self.vierge("Line", geo::segment(q, p).to_vec()); self.monde.ajoute(o) } };
                if let Some(c) = du_trait { self.colorie(t, &[c], true, true); }
                let o = self.vierge("Triangle", pointe(q, HAUT, grand * 0.8));
                let m = self.monde.ajoute(o);
                self.monde.styles(m, |s| s.opacite_fond = 1.0);
                if let Some(c) = du_bout { self.colorie(m, &[c], true, true); }
                let mut l = vec![t, m];
                if let Some(v) = e { let k = self.etiquette(&v, 48.0)?; if let Some(c) = du_nom { self.colorie(k, &[c], true, true); } self.a_cote(k, m, BAS, 0.25, O); l.push(k); }
                Valeur::Objet(self.groupe(l))
            }
            "get_secant_slope_group" => self.secante(i, a)?,
            "get_line_from_axis_to_point" => { let k = a.prend("index").unwrap_or(Valeur::Ent(0)); let p = a.prend("point").unwrap_or(Valeur::Rien); a.p.push(p); return self.methode_repere(i, if k.vrai() { "get_horizontal_line" } else { "get_vertical_line" }, a); }
            "prepare_for_nonlinear_transform" => { let k = a.prend("num_inserted_curves").and_then(|v| v.nombre()).unwrap_or(50.0) as usize; for j in self.monde.traces(i) { let l = geo::insere(k.min(200).saturating_sub(self.monde.o(j).points.len() / 4), &self.monde.o(j).points); self.monde.m(j).points = Rc::new(l); } Valeur::Objet(i) }
            _ => return Ok(None),
        }))
    }
    fn reperes_ids(&self, i: Id) -> Res<Vec<Id>> { match &self.monde.o(i).donnees { Donnees::Reperes(r) => Ok([Some(r.x), Some(r.y), r.z].into_iter().flatten().collect()), Donnees::Graduee(_) => Ok(vec![i]), _ => self.faute("Un repère est attendu.") } }
    fn nom_axe(&mut self, i: Id, k: usize, v: &Valeur, a: &mut Args) -> Res<Id> {
        let l = self.reperes_ids(i)?;
        let Some(axe) = l.get(k).copied() else { return self.faute("Cet axe n'existe pas.") };
        let e = self.etiquette(v, 48.0)?;
        let bord = self.arg_point(a, "edge", if k == 0 && l.len() < 3 { [1.0, 1.0, 0.0] } else { [1.0, 1.0, 0.0] })?;
        let d = self.arg_point(a, "direction", if k == 0 { [1.0, 1.0, 0.0] } else { [1.0, 0.5, 0.0] })?;
        let m = self.arg_nombre(a, "buff", 0.1)?;
        if l.len() == 3 {
            // Dans l'espace, l'étiquette suit le bout de l'axe et reste tournée vers le lecteur.
            let (p, q) = (self.monde.o(axe).points[0], *self.monde.o(axe).points.last().unwrap());
            self.monde.va(e, plus(q, fois(unitaire(moins(q, p)), 0.45)));
            for j in self.monde.famille(e) { self.monde.m(j).fixe = crate::scene::objet::Fixe::Orientation; }
            return Ok(e);
        }
        let p = self.monde.critique(axe, bord);
        let q = self.vierge("VectorizedPoint", vec![p; 4]);
        let q = self.monde.ajoute(q);
        self.a_cote(e, q, d, m, O);
        Ok(e)
    }
    fn secante(&mut self, i: Id, a: &mut Args) -> Res<Valeur> {
        let x = self.place_nombre(a, "x", 0.0)?;
        let g = self.arg_objet(a, "graph")?;
        let dx = self.place_nombre(a, "dx", 0.1)?;
        let (p, q) = (self.point_courbe(Some(i), g, x)?, self.point_courbe(Some(i), g, x + dx)?);
        let coin = { let (u, v) = (self.monde.p2c(i, p), self.monde.p2c(i, q)); self.monde.c2p(i, [v[0], u[1], 0.0]) };
        let (jaune, courbe) = (self.teinte("YELLOW"), self.monde.o(g).style.trait_);
        let long = self.arg_nombre(a, "secant_line_length", 10.0)?;
        let avec = self.arg_vrai(a, "include_secant_line", true);
        let mut l = Vec::new();
        for (nom, cle, u, v, d) in [("dx_line", "dx_line_color", p, coin, jaune), ("df_line", "dy_line_color", coin, q, courbe)] {
            let c = match a.nomme(cle) { Some(Valeur::Rien) | None => d, Some(v) => self.couleur(&v)? };
            let mut o = self.vierge("Line", geo::segment(u, v).to_vec());
            o.style.trait_ = c;
            l.push((nom, self.monde.ajoute(o)));
        }
        for (nom, cle, ligne, vers) in [("dx_label", "dx_label", 0, if q[1] < p[1] { HAUT } else { BAS }), ("df_label", "dy_label", 1, if q[0] < p[0] { GAUCHE } else { DROITE })] {
            if let Some(v) = a.nomme(cle) && !matches!(v, Valeur::Rien) { let e = self.etiquette(&v, 40.0)?; let (_, t) = l[ligne]; let c = self.monde.o(t).style.trait_; self.colorie(e, &[c], true, true); self.a_cote(e, t, vers, 0.12, O); l.push((nom, e)); }
        }
        if avec {
            let c = match a.nomme("secant_line_color") { Some(Valeur::Rien) | None => self.teinte("GREEN"), Some(v) => self.couleur(&v)? };
            let (m, u) = (geo::entre(p, q, 0.5), unitaire(moins(q, p)));
            let mut o = self.vierge("Line", geo::segment(moins(m, fois(u, long / 2.0)), plus(m, fois(u, long / 2.0))).to_vec());
            o.style.trait_ = c;
            l.push(("secant_line", self.monde.ajoute(o)));
        }
        let s = self.groupe(l.iter().map(|x| x.1).collect());
        for (n, x) in l { self.pose_attribut_de(s, n, Valeur::Objet(x)); }
        Ok(Valeur::Objet(s))
    }

    /// Ligne de niveau f(x, y) = 0 : quadrillage, puis points ramenés sur la courbe et reliés.
    fn implicite(&mut self, f: &Valeur, axes: Option<Id>, xr: [f64; 3], yr: [f64; 3], a: &mut Args) -> Res<Id> {
        for k in ["min_depth", "max_quads", "use_smoothing"] { a.nomme(k); }
        let (nx, ny) = (72usize, 48usize);
        let (px, py) = ((xr[1] - xr[0]) / nx as f64, (yr[1] - yr[0]) / ny as f64);
        // Décalage infime : une courbe qui passe par les nœuds ne dégénère pas.
        let en = |i: f64, j: f64| [xr[0] + (i + 1.234e-6) * px, yr[0] + (j + 2.345e-6) * py];
        let mut f = Releve::new(self, f, &[Entree::Reel, Entree::Reel], Sortie::Brut);
        let mut val = |m: &mut Machine, p: [f64; 2]| -> Res<f64> { Ok(f.image(m, &p)?.map_or(f64::NAN, |p| p[0])) };
        let mut v = vec![0.0; (nx + 1) * (ny + 1)];
        for j in 0..=ny { for i in 0..=nx { v[j * (nx + 1) + i] = val(self, en(i as f64, j as f64))?; } }
        let mut points: std::collections::HashMap<usize, P3> = std::collections::HashMap::new();
        let mut liens: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
        for j in 0..ny { for i in 0..nx {
            let s = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)];
            let x = s.map(|(i, j)| v[j * (nx + 1) + i]);
            if x.iter().any(|x| !x.is_finite()) { continue; }
            // Arête k entre les coins k et k + 1 ; son numéro est partagé par les deux carrés voisins.
            let aretes = [2 * (j * (nx + 1) + i), 2 * (j * (nx + 1) + i + 1) + 1, 2 * ((j + 1) * (nx + 1) + i), 2 * (j * (nx + 1) + i) + 1];
            let mut coupes = Vec::new();
            for k in 0..4 {
                let (a, b) = (x[k], x[(k + 1) % 4]);
                if (a > 0.0) == (b > 0.0) { continue; }
                if !points.contains_key(&aretes[k]) {
                    let (p, q) = (en(s[k].0 as f64, s[k].1 as f64), en(s[(k + 1) % 4].0 as f64, s[(k + 1) % 4].1 as f64));
                    let (mut t0, mut t1, mut fa) = (0.0, 1.0, a);
                    let entre = |t: f64| [p[0] + t * (q[0] - p[0]), p[1] + t * (q[1] - p[1])];
                    for _ in 0..12 { let t = (t0 + t1) / 2.0; let y = val(self, entre(t))?; if (y > 0.0) == (fa > 0.0) { t0 = t; fa = y; } else { t1 = t; } }
                    let r = entre((t0 + t1) / 2.0);
                    // Un pôle change aussi de signe, mais la fonction n'y tend pas vers zéro.
                    if val(self, r)?.abs() > a.abs().max(b.abs()) { continue; }
                    points.insert(aretes[k], match axes { Some(i) => self.monde.c2p(i, [r[0], r[1], 0.0]), None => [r[0], r[1], 0.0] });
                }
                coupes.push(aretes[k]);
            }
            let paires: Vec<(usize, usize)> = match coupes.len() { 2 => vec![(0, 1)], 4 => { let m = val(self, en(i as f64 + 0.5, j as f64 + 0.5))?; if (m > 0.0) == (x[0] > 0.0) { vec![(0, 1), (2, 3)] } else { vec![(3, 0), (1, 2)] } } _ => Vec::new() };
            for (a, b) in paires { let (a, b) = (coupes[a], coupes[b]); liens.entry(a).or_default().push(b); liens.entry(b).or_default().push(a); }
        } }
        let mut l = Vec::new();
        let mut restent: Vec<usize> = liens.keys().copied().collect();
        restent.sort_by_key(|k| (liens[k].len() != 1, *k));
        let mut vus = std::collections::HashSet::new();
        for d in restent {
            if vus.contains(&d) { continue; }
            let (mut p, mut k) = (Vec::new(), d);
            loop { vus.insert(k); p.push(points[&k]); match liens[&k].iter().find(|x| !vus.contains(x)) { Some(x) => k = *x, None => { if p.len() > 2 && liens[&k].contains(&d) { p.push(points[&d]); } break; } } }
            p.dedup_by(|a, b| distance(*a, *b) < 1e-4);
            l.extend(geo::lisse(&p));
        }
        self.trace("ImplicitFunction", l, a)
    }

    pub fn graphes(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let i = match n {
            "NumberLine" | "UnitInterval" => {
                if n == "UnitInterval" { let mut x = fusion(vec![std::mem::take(a), regle(&[("x_range", vecteur([0.0, 1.0, 0.1])), ("unit_size", Valeur::Ent(10)), ("numbers_with_elongated_ticks", vecteur([0.0, 1.0]))])]); let i = self.axe(&mut x)?; *a = x; return Ok(Some(Valeur::Objet(i))); }
                self.axe(a)?
            }
            "Axes" | "NumberPlane" | "ComplexPlane" => self.reperes(n, a)?,
            "PolarPlane" => {
                let max = self.arg_nombre(a, "radius_max", 4.0)?;
                let taille = self.arg_nombre(a, "size", 2.0 * max)?;
                let pas = self.arg_nombre(a, "radius_step", 1.0)?;
                let rayons = self.arg_nombre(a, "azimuth_step", 20.0)?.clamp(1.0, 360.0) as usize;
                let unite = match a.nomme("azimuth_units") { Some(Valeur::Rien) => "".into(), Some(v) => self.chaine(&v)?, None => "PI radians".into() };
                let sens = if a.nomme("azimuth_direction").is_some_and(|v| matches!(&v, Valeur::Texte(s) if &**s == "CW")) { -1.0 } else { 1.0 };
                let decale = self.arg_nombre(a, "azimuth_offset", 0.0)?;
                let court = a.nomme("azimuth_compact_fraction").is_none_or(|v| v.vrai());
                let corps = self.arg_nombre(a, "azimuth_label_font_size", 24.0)?;
                let ecart = self.arg_nombre(a, "azimuth_label_buff", 0.1)?;
                let mut c = regle(&[("include_ticks", Valeur::Bool(false)), ("line_to_number_buff", Valeur::Reel(0.1)), ("label_direction", vecteur([-1.0, -1.0, 0.0])), ("font_size", Valeur::Ent(24))]);
                if let Some(v) = a.nomme("radius_config") { let v = self.reglages(Some(v))?; for (k, v) in v.n { c.n.retain(|x| x.0 != k); c.n.push((k, v)); } }
                let rayon = crate::langage::valeurs::dico(c.n.into_iter().map(|(k, v)| (Valeur::Texte(k), v)).collect::<Vec<_>>());
                let mut x = fusion(vec![regle(&[("x_range", vecteur([-max, max, pas])), ("y_range", vecteur([-max, max, pas])), ("x_length", Valeur::Reel(taille)), ("y_length", Valeur::Reel(taille)), ("tips", Valeur::Bool(false)), ("axis_config", rayon)])]);
                let i = self.reperes("Axes", &mut x)?;
                let (c, clair) = (self.teinte("BLUE_D"), self.theme == Theme::Clair);
                let mut e = Vec::new();
                for k in 1..=((max / pas + 1e-6) as usize).min(60) { let o = self.vierge("Circle", geo::arc(O, k as f64 * pas * taille / 2.0 / max, 0.0, TAU)); e.push(self.monde.ajoute(o)); }
                for k in 0..rayons { let t = decale + sens * TAU * k as f64 / rayons as f64; let o = self.vierge("Line", geo::segment(O, [taille / 2.0 * t.cos(), taille / 2.0 * t.sin(), 0.0]).to_vec()); e.push(self.monde.ajoute(o)); }
                let g = self.groupe(e);
                self.monde.styles(g, |s| { s.trait_ = c; s.epaisseur = 1.5; s.opacite = if clair { 0.4 } else { 0.8 }; });
                self.monde.m(i).enfants.insert(0, g);
                self.monde.m(i).classe = "PolarPlane";
                // Posées par `add_coordinates` : tout ce qu'il faut pour écrire les angles autour du plus grand cercle.
                self.pose_attribut_de(i, "_azimut", vecteur([rayons as f64, sens, decale, f64::from(u8::from(court)), corps, ecart, taille / 2.0]));
                self.pose_attribut_de(i, "_unite", texte(&*unite));
                self.habille(i, a)?;
                i
            }
            "FunctionGraph" => { let f = a.prend("function").unwrap_or(Valeur::Rien); let d = self.cadre[0] / 2.0; let r = self.plage(a, "x_range", [-d, d, 1.0])?; let c = self.teinte("YELLOW"); if !a.n.iter().any(|x| &*x.0 == "color") { a.n.push(("color".into(), Valeur::Couleur(c))); } self.courbe(f, None, [r[0], r[1]], false, a)? }
            "ParametricFunction" => { let f = a.prend("function").unwrap_or(Valeur::Rien); let nom = if a.n.iter().any(|x| &*x.0 == "t_range") { "t_range" } else { "x_range" }; let r = self.plage(a, nom, [0.0, 1.0, 0.01])?; self.courbe(f, None, [r[0], r[1]], true, a)? }
            "ImplicitFunction" => { let f = a.prend("func").unwrap_or(Valeur::Rien); let d = [self.cadre[0] / 2.0, self.cadre[1] / 2.0]; let x = self.plage(a, "x_range", [-d[0], d[0], 1.0])?; let y = self.plage(a, "y_range", [-d[1], d[1], 1.0])?; self.implicite(&f, None, x, y, a)? }
            "BarChart" => self.barres(a)?,
            "SampleSpace" => { let (h, w) = (self.place_nombre(a, "height", 3.0)?, self.place_nombre(a, "width", 3.0)?); let i = self.trace("Rectangle", rectangle(w, h), &mut Args::default())?; let (c, b) = (self.teinte("DARK_GRAY"), self.teinte("LIGHT_GRAY")); self.monde.styles(i, |s| { s.fond = c; s.opacite_fond = 1.0; s.trait_ = b; s.epaisseur = 0.5; }); self.habille(i, a)?; i }
            "Graph" | "DiGraph" => self.graphe(n == "DiGraph", a)?,
            _ => return Ok(None),
        };
        Ok(Some(Valeur::Objet(i)))
    }

    /// Angles d'un repère polaire, écrits autour du plus grand cercle : fractions de π ou de τ, degrés, grades, tours.
    fn azimuts(&mut self, i: Id) -> Res<()> {
        let (Some(r), Some(Valeur::Texte(unite))) = (self.attr(i, "_azimut").and_then(|v| v.nombres()), self.attr(i, "_unite")) else { return Ok(()) };
        let [n, sens, decale, court, corps, ecart, rayon] = r[..] else { return Ok(()) };
        let n = n as i64;
        let c = self.monde.c2p(i, O);
        let pgcd = |mut a: i64, mut b: i64| { while b != 0 { (a, b) = (b, a % b); } a.max(1) };
        let mut e = Vec::new();
        for k in 0..n {
            // L'angle est k / n de tour.
            let fraction = |p: i64, q: i64, nom: &str| { let d = pgcd(p, q); let (p, q) = (p / d, q / d); let haut = match (p, nom) { (1, x) if !x.is_empty() => x.to_string(), (p, x) => format!("{p}{x}") }; if p == 0 { "0".into() } else if q == 1 { haut } else if court > 0.0 || nom.is_empty() { format!("\\tfrac{{{haut}}}{{{q}}}") } else { format!("\\tfrac{{{p}}}{{{q}}}{nom}") } };
            let nombre = |x: f64| { let s = format!("{x:.1}"); s.trim_end_matches('0').trim_end_matches('.').to_string() };
            let part = k as f64 / n as f64;
            let s = match &*unite { "PI radians" => fraction(2 * k, n, "\\pi"), "TAU radians" => fraction(k, n, "\\tau"), "degrees" => format!("{}^\\circ", nombre(360.0 * part)), "gradians" => format!("{}^g", nombre(400.0 * part)), "" => fraction(k, n, ""), _ => return self.faute("azimuth_units attend « PI radians », « TAU radians », « degrees », « gradians » ou None.") };
            let t = decale + sens * TAU * part;
            let j = self.formule(&[s.into()], corps, false)?;
            let (d, g) = ([t.cos(), t.sin(), 0.0], self.monde.taille(j));
            // Le bord de l'étiquette, et non son centre, est à distance égale du cercle.
            let l = rayon + ecart + (g[0] / 2.0 * d[0].abs()).hypot(g[1] / 2.0 * d[1].abs());
            self.monde.va(j, plus(c, fois(d, l)));
            e.push(j);
        }
        let g = self.groupe(e);
        self.monde.m(i).enfants.push(g);
        self.pose_attribut_de(i, "azimuth_labels", Valeur::Objet(g));
        Ok(())
    }
    fn barres(&mut self, a: &mut Args) -> Res<Id> {
        let v = a.prend("values").and_then(|v| v.nombres()).unwrap_or_default();
        if v.is_empty() { return self.faute("BarChart attend une liste de nombres."); }
        let noms = match a.prend("bar_names") { Some(v) if !matches!(v, Valeur::Rien) => self.elements(&v)?, _ => Vec::new() };
        let max = v.iter().copied().fold(0.0, f64::max);
        let yl = self.arg_nombre(a, "y_length", self.cadre[1] - 4.0)?;
        let pas = { let brut: f64 = max.max(1e-9) / 5.0; let p = 10f64.powf(brut.log10().floor()); [1.0, 2.0, 2.5, 5.0, 10.0].into_iter().map(|k| k * p).find(|x| *x >= brut - 1e-12).unwrap_or(brut) };
        let min = v.iter().copied().fold(0.0, f64::min);
        let yr = self.plage(a, "y_range", [(min / pas).floor() * pas, (max / pas).ceil() * pas, pas])?;
        let xl = self.arg_nombre(a, "x_length", (v.len() as f64 * 1.3).min(self.cadre[0] - 2.0))?;
        let (large, op, trait_) = (self.arg_nombre(a, "bar_width", 0.6)?, self.arg_nombre(a, "bar_fill_opacity", 0.7)?, self.arg_nombre(a, "bar_stroke_width", 3.0)?);
        let teintes = match a.nomme("bar_colors") { Some(v) => self.couleurs(&v)?, None => ["BLUE", "TEAL", "GREEN", "GOLD", "RED"].map(|n| self.teinte(n)).to_vec() };
        let (xc, yc, ac) = (a.nomme("x_axis_config"), a.nomme("y_axis_config"), a.nomme("axis_config"));
        let mut x = regle(&[("x_range", vecteur([0.0, v.len() as f64, 1.0])), ("y_range", vecteur(yr)), ("x_length", Valeur::Reel(xl)), ("y_length", Valeur::Reel(yl)), ("tips", Valeur::Bool(false))]);
        if let Some(v) = ac { x.n.push(("axis_config".into(), v)); }
        let dico = |l: Vec<(&str, Valeur)>| crate::langage::valeurs::dico(l.into_iter().map(|(k, v)| (Valeur::Texte(k.into()), v)).collect());
        x.n.push(("x_axis_config".into(), xc.unwrap_or_else(|| dico(vec![("include_ticks", Valeur::Bool(false))]))));
        x.n.push(("y_axis_config".into(), yc.unwrap_or_else(|| dico(vec![("include_numbers", Valeur::Bool(true)), ("font_size", Valeur::Ent(24)), ("numbers_to_exclude", vecteur(Vec::new()))]))));
        let i = self.reperes("Axes", &mut x)?;
        let mut e = Vec::new();
        for (k, y) in v.iter().enumerate() {
            let p = self.barre(i, k, *y, large);
            let mut o = self.vierge("Rectangle", p);
            let c = degrade(&teintes, if v.len() > 1 { k as f64 / (v.len() - 1) as f64 } else { 0.0 });
            o.style = crate::scene::objet::Style { trait_: c, epaisseur: trait_, opacite: 1.0, fond: c, opacite_fond: op, ..Default::default() };
            e.push(self.monde.ajoute(o));
        }
        let b = self.groupe(e.clone());
        let mut t = Vec::new();
        for (k, n) in noms.iter().enumerate().take(v.len()) { let m = self.etiquette(n, 30.0)?; let p = self.monde.c2p(i, [k as f64 + 0.5, 0.0, 0.0]); let q = self.vierge("VectorizedPoint", vec![p; 4]); let q = self.monde.ajoute(q); self.a_cote(m, q, if v[k] < 0.0 { HAUT } else { BAS }, 0.2, O); t.push(m); }
        let t = self.groupe(t);
        self.monde.m(i).enfants.extend([b, t]);
        self.monde.m(i).classe = "BarChart";
        for (n, x) in [("bars", b), ("bar_labels", t)] { self.pose_attribut_de(i, n, Valeur::Objet(x)); }
        self.pose_attribut_de(i, "values", liste(v.iter().map(|x| Valeur::Reel(*x)).collect()));
        self.pose_attribut_de(i, "_large", Valeur::Reel(large));
        self.habille(i, a)?;
        Ok(i)
    }
    fn barre(&self, i: Id, k: usize, y: f64, large: f64) -> Vec<P3> {
        let (g, d) = (k as f64 + (1.0 - large) / 2.0, k as f64 + (1.0 + large) / 2.0);
        // Une hauteur nulle garde un trait invisible : la barre peut encore grandir.
        let y = if y.abs() < 1e-9 { 1e-9 } else { y };
        geo::brisee(&[[d, y], [g, y], [g, 0.0], [d, 0.0]].map(|p| self.monde.c2p(i, [p[0], p[1], 0.0])), true)
    }
    pub fn methode_barres(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let (Some(Valeur::Objet(b)), Some(v)) = (self.attribut_de(i, "bars"), self.attribut_de(i, "values")) else { return Ok(None) };
        Ok(Some(match n {
            "change_bar_values" => {
                let v = a.prend("values").and_then(|v| v.nombres()).unwrap_or_default();
                a.nomme("update_colors");
                let large = self.attribut_de(i, "_large").and_then(|v| v.nombre()).unwrap_or(0.6);
                for (k, (y, o)) in v.iter().zip(self.monde.o(b).enfants.clone()).enumerate() { let p = self.barre(i, k, *y, large); self.monde.m(o).points = Rc::new(p); }
                self.pose_attribut_de(i, "values", vecteur(v));
                Valeur::Objet(i)
            }
            "get_bar_labels" => {
                let police = self.arg_nombre(a, "font_size", 24.0)?;
                let teinte = match a.nomme("color") { Some(v) if !matches!(v, Valeur::Rien) => Some(self.couleur(&v)?), _ => None };
                let marge = self.arg_nombre(a, "buff", 0.25)?;
                a.nomme("label_constructor");
                let v = v.nombres().unwrap_or_default();
                let mut e = Vec::new();
                for (y, o) in v.iter().zip(self.monde.o(b).enfants.clone()) { let t = self.etiquette(&if y.fract() == 0.0 { Valeur::Ent(*y as i64) } else { Valeur::Reel(*y) }, police)?; let c = teinte.unwrap_or(self.monde.o(o).style.fond); self.colorie(t, &[c], true, true); self.a_cote(t, o, if *y < 0.0 { BAS } else { HAUT }, marge, O); e.push(t); }
                Valeur::Objet(self.groupe(e))
            }
            _ => return Ok(None),
        }))
    }

    fn graphe(&mut self, oriente: bool, a: &mut Args) -> Res<Id> {
        let (s, e) = (a.prend("vertices").unwrap_or(Valeur::Rien), a.prend("edges").unwrap_or(Valeur::Rien));
        let s = self.elements(&s)?;
        let mut aretes = Vec::new();
        for x in self.elements(&e)? { let p = self.elements(&x)?; if p.len() != 2 { return self.faute("Une arête est un couple de sommets."); } let k = |v: &Valeur| s.iter().position(|y| y.egal(v)); match (k(&p[0]), k(&p[1])) { (Some(i), Some(j)) => aretes.push((i, j, x.clone())), _ => return self.faute("Une arête relie un sommet qui n'existe pas.") } }
        let etiquettes = a.prend("labels").unwrap_or(Valeur::Bool(false));
        let plan = a.prend("layout").unwrap_or(Valeur::Texte("circular".into()));
        let k = self.arg_nombre(a, "layout_scale", 2.0)?;
        let racine = a.nomme("root_vertex");
        let parts = a.nomme("partitions");
        a.nomme("layout_config");
        a.nomme("vertex_type");
        a.nomme("edge_type");
        let (vc, ec) = (a.nomme("vertex_config"), a.nomme("edge_config"));
        let paires: Vec<(usize, usize)> = aretes.iter().map(|x| (x.0, x.1)).collect();
        let p = self.dispose(&s, &paires, &plan, k, racine, parts)?;
        // Réglages communs, ou propres à un sommet ou à une arête.
        let propre = |m: &mut Machine, v: &Option<Valeur>, cle: &Valeur| -> Res<Args> { let Some(Valeur::Dict(d)) = v else { return Ok(Args::default()) }; let seul = d.borrow().lit(cle).cloned(); let mut l = vec![m.reglages(seul)?]; let mut r = Args::default(); for (k, v) in d.borrow().iter() { if let Valeur::Texte(k) = k && !matches!(v, Valeur::Dict(_)) { r.n.push((k.clone(), v.clone())); } } l.push(r); Ok(fusion(l)) };
        let mut sommets = Vec::new();
        for (i, v) in s.iter().enumerate() {
            let mut c = propre(self, &vc, v)?;
            let e = match &etiquettes { Valeur::Dict(d) => d.borrow().lit(v).cloned(), l if l.vrai() => Some(v.clone()), _ => None };
            c.p.push(match e { Some(Valeur::Objet(_)) | None => Valeur::Rien, Some(e) => Valeur::Texte(e.montre().into()) });
            let avec = !matches!(c.p[0], Valeur::Rien);
            if !avec { c.p.clear(); }
            c.n.push(("point".into(), vecteur(p[i])));
            let Some(o) = self.formes(if avec { "LabeledDot" } else { "Dot" }, &mut c)? else { unreachable!() };
            sommets.push(self.objet(&o)?);
        }
        let mut traits = Vec::new();
        for (i, j, cle) in &aretes {
            let mut c = propre(self, &ec, cle)?;
            c.nomme("tip_config");
            let (r, r2) = (self.monde.taille(sommets[*i])[0] / 2.0, self.monde.taille(sommets[*j])[0] / 2.0);
            let u = unitaire(moins(p[*j], p[*i]));
            let (x, y) = (plus(p[*i], fois(u, r)), moins(p[*j], fois(u, r2)));
            let o = if oriente { c.n.push(("buff".into(), Valeur::Ent(0))); if !c.n.iter().any(|x| &*x.0 == "stroke_width") { c.n.push(("stroke_width".into(), Valeur::Ent(4))); } self.fleche("Arrow", x, y, &mut c)? } else { self.trace("Line", geo::segment(x, y).to_vec(), &mut c)? };
            traits.push(o);
        }
        let i = self.groupe(traits.iter().chain(&sommets).copied().collect());
        let dico = |l: Vec<(Valeur, Id)>| crate::langage::valeurs::dico(l.into_iter().map(|(k, v)| (k, Valeur::Objet(v))).collect());
        self.pose_attribut_de(i, "vertices", dico(s.into_iter().zip(sommets).collect()));
        self.pose_attribut_de(i, "edges", dico(aretes.into_iter().map(|x| x.2).zip(traits).collect()));
        self.monde.m(i).classe = "Graph";
        self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((Valeur::Rien, "__relie".into()))), false));
        self.habille(i, a)?;
        Ok(i)
    }

    /// Places des sommets d'un graphe, selon la disposition demandée.
    fn dispose(&mut self, s: &[Valeur], aretes: &[(usize, usize)], plan: &Valeur, k: f64, racine: Option<Valeur>, parts: Option<Valeur>) -> Res<Vec<P3>> {
        let n = s.len();
        let cercle = |i: usize| { let t = TAU * i as f64 / n.max(1) as f64; [k * t.cos(), k * t.sin(), 0.0] };
        let mut p: Vec<P3> = (0..n).map(cercle).collect();
        if let Valeur::Dict(d) = plan { for (i, v) in s.iter().enumerate() { let x = d.borrow().lit(v).cloned(); match x { Some(x) => p[i] = self.point(&x)?, None => return self.faute(format!("Le sommet « {} » n'a pas de place.", v.montre())) } } } else {
            match &*self.chaine(plan)? {
                "circular" => {}
                "tree" => {
                    let r = racine.as_ref().and_then(|r| s.iter().position(|y| y.egal(r))).unwrap_or(0);
                    let mut niveau = vec![usize::MAX; n];
                    let mut enfants = vec![Vec::new(); n];
                    niveau[r] = 0;
                    let mut file = std::collections::VecDeque::from([r]);
                    while let Some(i) = file.pop_front() { for (x, y) in aretes { for (x, y) in [(*x, *y), (*y, *x)] { if x == i && niveau[y] == usize::MAX { niveau[y] = niveau[i] + 1; enfants[i].push(y); file.push_back(y); } } } }
                    // Une feuille prend la place suivante, un parent se centre sur ses enfants.
                    fn range(i: usize, e: &[Vec<usize>], x: &mut [f64], suivant: &mut f64) { if e[i].is_empty() { x[i] = *suivant; *suivant += 1.0; } else { for j in &e[i] { range(*j, e, x, suivant); } x[i] = (x[e[i][0]] + x[*e[i].last().unwrap()]) / 2.0; } }
                    let (mut x, mut suivant) = (vec![0.0; n], 0.0);
                    range(r, &enfants, &mut x, &mut suivant);
                    let haut = niveau.iter().filter(|x| **x != usize::MAX).max().copied().unwrap_or(0) as f64;
                    let l = suivant - 1.0;
                    for i in 0..n { p[i] = [if l > 0.0 { (x[i] / l - 0.5) * 2.0 * k } else { 0.0 }, if haut > 0.0 && niveau[i] != usize::MAX { (0.5 - niveau[i] as f64 / haut) * 2.0 * k * 0.75 } else { 0.0 }, 0.0]; }
                }
                "partite" => {
                    let g = match parts { Some(v) => { let l = self.elements(&v)?; l.iter().map(|x| self.elements(x)).collect::<Res<Vec<_>>>()? } None => return self.faute("Un graphe « partite » demande « partitions ».") };
                    let mut ou: Vec<usize> = vec![g.len(); n];
                    for (c, l) in g.iter().enumerate() { for v in l { if let Some(i) = s.iter().position(|y| y.egal(v)) { ou[i] = c; } } }
                    let colonnes = ou.iter().max().copied().unwrap_or(0) + 1;
                    for c in 0..colonnes { let l: Vec<usize> = (0..n).filter(|i| ou[*i] == c).collect(); for (r, i) in l.iter().enumerate() { p[*i] = [if colonnes > 1 { (c as f64 / (colonnes - 1) as f64 - 0.5) * 2.0 * k } else { 0.0 }, if l.len() > 1 { (0.5 - r as f64 / (l.len() - 1) as f64) * 2.0 * k } else { 0.0 }, 0.0]; } }
                }
                "spring" | "kamada_kawai" | "planar" | "spectral" => {
                    // Ressorts sur les arêtes, répulsion ailleurs ; départ sur le cercle, donc toujours le même dessin.
                    for t in 0..300 { let c = 0.2 * (1.0 - f64::from(t) / 300.0); let q = p.clone(); for i in 0..n { let mut f = O; for j in 0..n { if i != j { let d = moins(q[i], q[j]); let l = geo::norme(d).max(0.05); f = plus(f, fois(d, 1.0 / (l * l * l).max(0.01))); } } for (x, y) in aretes { let j = if *x == i { *y } else if *y == i { *x } else { continue }; f = plus(f, fois(moins(q[j], q[i]), geo::norme(moins(q[j], q[i])) * 0.8)); } let l = geo::norme(f); if l > 0.0 { p[i] = plus(q[i], fois(f, c.min(l) / l)); } } }
                    let c = fois(p.iter().fold(O, |s, x| plus(s, *x)), 1.0 / n.max(1) as f64);
                    let r = p.iter().map(|x| distance(*x, c)).fold(1e-9, f64::max);
                    for x in &mut p { *x = fois(moins(*x, c), k / r); }
                }
                x => return self.faute(format!("Disposition « {x} » inconnue : circular, tree, partite, spring, ou un dictionnaire de places.")),
            }
        }
        Ok(p)
    }
    /// Sommets, arêtes et objets d'un graphe : (clés, sommets, arêtes par rangs, traits).
    #[allow(clippy::type_complexity)]
    fn parties(&self, i: Id) -> Option<(Vec<Valeur>, Vec<Id>, Vec<(usize, usize)>, Vec<Id>)> {
        let lit = |n: &str| match self.attribut_de(i, n) { Some(Valeur::Dict(d)) => Some(d.borrow().iter().filter_map(|(k, v)| if let Valeur::Objet(x) = v { Some((k.clone(), *x)) } else { None }).collect::<Vec<_>>()), _ => None };
        let (s, e) = (lit("vertices")?, lit("edges")?);
        let rang = |v: &Valeur| s.iter().position(|x| x.0.egal(v));
        let mut l = Vec::new();
        for (k, _) in &e { let Valeur::Tuple(t) = k else { return None }; l.push((rang(t.first()?)?, rang(t.get(1)?)?)); }
        let (cles, sommets) = s.iter().cloned().unzip();
        Some((cles, sommets, l, e.into_iter().map(|x| x.1).collect()))
    }
    /// Les arêtes rejoignent leurs sommets, où qu'ils soient.
    pub fn relie(&mut self, i: Id) {
        let Some((_, s, e, traits)) = self.parties(i) else { return };
        for ((a, b), t) in e.into_iter().zip(traits) {
            let (p, q) = (self.monde.centre(s[a]), self.monde.centre(s[b]));
            let u = unitaire(moins(q, p));
            let (r, r2) = (self.monde.taille(s[a])[0] / 2.0, self.monde.taille(s[b])[0] / 2.0);
            let (p, q) = (plus(p, fois(u, r)), moins(q, fois(u, r2)));
            let (x, y) = self.extremites(t);
            if distance(x, p) + distance(y, q) > 1e-9 { self.pose_bouts(t, p, q); }
        }
    }
    pub fn change_disposition(&mut self, i: Id, a: &mut Args) -> Res<()> {
        let Some((cles, s, e, _)) = self.parties(i) else { return self.faute("« change_layout » ne s'applique qu'à un graphe.") };
        let plan = a.prend("layout").unwrap_or(Valeur::Texte("spring".into()));
        let k = self.arg_nombre(a, "layout_scale", 2.0)?;
        let (racine, parts) = (a.nomme("root_vertex"), a.nomme("partitions"));
        a.nomme("layout_config");
        let p = self.dispose(&cles, &e, &plan, k, racine, parts)?;
        for (j, q) in s.into_iter().zip(p) { self.monde.va(j, q); }
        self.relie(i);
        Ok(())
    }

    /// Partage d'un univers en bandes, à l'échelle des probabilités.
    pub fn partage(&mut self, i: Id, vertical: bool, a: &mut Args) -> Res<Valeur> {
        let v = a.prend("p_list").unwrap_or(Valeur::Rien);
        let mut p = match v.nombre() { Some(x) => vec![x], None => v.nombres().unwrap_or_default() };
        let s: f64 = p.iter().sum();
        if p.is_empty() || p.iter().any(|x| *x < 0.0) || s > 1.0 + 1e-9 { return self.faute("Des probabilités positives, de somme au plus 1, sont attendues."); }
        if s < 1.0 - 1e-9 { p.push(1.0 - s); }
        let teintes = match a.nomme("colors") { Some(v) => self.couleurs(&v)?, None => if vertical { vec![self.teinte("MAROON_B"), self.teinte("YELLOW")] } else { vec![self.teinte("GREEN_E"), self.teinte("BLUE_E")] } };
        a.nomme("vect");
        let (x, y) = self.monde.boite(i).unwrap_or((O, O));
        let mut c = 0.0;
        let mut e = Vec::new();
        for (k, q) in p.iter().enumerate() {
            let (d, f) = (c, c + q);
            c = f;
            let (g, h) = if vertical { ([geo::mele(x[0], y[0], d), x[1], 0.0], [geo::mele(x[0], y[0], f), y[1], 0.0]) } else { ([x[0], geo::mele(y[1], x[1], f), 0.0], [y[0], geo::mele(y[1], x[1], d), 0.0]) };
            let mut o = self.vierge("SampleSpace", geo::brisee(&[[h[0], h[1], 0.0], [g[0], h[1], 0.0], g, [h[0], g[1], 0.0]], true));
            o.style = self.monde.o(i).style;
            o.style.fond = degrade(&teintes, if p.len() > 1 { k as f64 / (p.len() - 1) as f64 } else { 0.0 });
            o.style.opacite_fond = 1.0;
            e.push(self.monde.ajoute(o));
        }
        let g = self.groupe(e);
        self.monde.m(i).enfants.push(g);
        self.pose_attribut_de(i, if vertical { "vertical_parts" } else { "horizontal_parts" }, Valeur::Objet(g));
        let _ = melange;
        Ok(Valeur::Objet(i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_graduations_partent_de_zero_et_s_arretent_avant_la_fleche() {
        let g = |min, max, pas, b| graduations(&Graduee { min, max, pas, base: 0.0, net: false }, b);
        assert_eq!(g(-1.5, 2.0, 1.0, true), [-1.0, 0.0, 1.0, 2.0]);
        assert_eq!(g(-1.5, 2.0, 1.0, false), [-1.0, 0.0, 1.0]);
        assert_eq!(g(1.0, 2.0, 0.5, true), [1.0, 1.5, 2.0]);
        assert_eq!([decimales(1.0), decimales(0.5), decimales(0.25)], [0, 1, 2]);
    }
}
