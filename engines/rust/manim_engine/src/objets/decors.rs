//! Scènes qui viennent avec leur décor : la loupe (ZoomedScene), les vecteurs (VectorScene), les transformations
//! linéaires (LinearTransformationScene) et l'espace prêt à l'emploi (SpecialThreeDScene).
use super::formes::{DEVANT, DROITE, HAUT, rectangle};
use super::methodes::applique3;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::valeurs::{Valeur, dico, liste, texte, tuple, vecteur};
use crate::scene::allures::{Allure, douce};
use crate::scene::anime::{Anim, Geste};
use crate::scene::geometrie::{self as geo, O, P3, fois, moins, plus, unitaire};
use crate::scene::objet::{Donnees, Id, PHI, THETA};
use std::rc::Rc;

const LOUPE: &[&str] = &["activate_zooming", "get_zoom_in_animation", "get_zoomed_display_pop_out_animation", "get_zoom_factor"];
const VECTEURS: &[&str] = &["add_plane", "add_axes", "lock_in_faded_grid", "get_vector", "add_vector", "write_vector_coordinates", "get_basis_vectors", "get_vector_label", "label_vector"];
const LINEAIRE: &[&str] = &["add_transformable_mobject", "add_background_mobject", "add_foreground_mobject", "add_moving_mobject", "get_unit_square", "add_unit_square", "add_transformable_label", "add_title", "get_ghost_vectors", "apply_matrix", "apply_transposed_matrix", "apply_inverse", "apply_inverse_transpose", "apply_nonlinear_transformation", "apply_function"];
const ESPACE: &[&str] = &["get_axes", "get_sphere", "set_camera_to_default_position", "get_default_camera_position"];

type M3 = [P3; 3];
fn transposee(m: M3) -> M3 { [0, 1, 2].map(|i| [0, 1, 2].map(|j| m[j][i])) }
fn inverse(m: M3) -> Option<M3> {
    let c = [geo::vectoriel(m[1], m[2]), geo::vectoriel(m[2], m[0]), geo::vectoriel(m[0], m[1])];
    let d = geo::scalaire(m[0], c[0]);
    (d.abs() > 1e-12).then(|| transposee(c.map(|l| fois(l, 1.0 / d))))
}

impl Machine {
    fn genre_scene(&self) -> Rc<str> { self.jouee.as_ref().and_then(|c| c.racine().cloned()).unwrap_or_else(|| "Scene".into()) }
    /// Réglage de la scène : donné à `__init__`, écrit dans la classe, ou celui d'origine.
    fn regle_scene(&self, n: &str) -> Option<Valeur> { self.monde.attributs.get(n).cloned().or_else(|| self.jouee.as_ref().and_then(|c| c.cherche(n)).filter(|v| !matches!(v, Valeur::Fonction(_) | Valeur::Descripteur(_)))) }
    fn nombre_scene(&self, n: &str, d: f64) -> Res<f64> { match self.regle_scene(n) { Some(Valeur::Rien) | None => Ok(d), Some(v) => self.nombre(&v) } }
    fn vrai_scene(&self, n: &str, d: bool) -> bool { self.regle_scene(n).map_or(d, |v| v.vrai()) }
    pub fn retient(&mut self, n: &str, v: Valeur) { Rc::make_mut(&mut self.monde.attributs).insert(n.into(), v); }
    fn retenus(&mut self, n: &str) -> Vec<Id> { match self.monde.attributs.get(n).cloned() { Some(v) => self.elements(&v).unwrap_or_default().iter().filter_map(|v| if let Valeur::Objet(i) = v { Some(*i) } else { None }).collect(), None => Vec::new() } }
    fn retient_aussi(&mut self, n: &str, l: &[Id]) { let mut e = self.retenus(n); e.extend(l); self.retient(n, liste(e.into_iter().map(Valeur::Objet).collect())); }
    fn fait(&mut self, n: &str, p: Vec<Valeur>, r: &[(&str, Valeur)]) -> Res<Id> { let mut a = Args { p, n: r.iter().map(|(k, v)| ((*k).into(), v.clone())).collect() }; let v = self.interne(&n.into(), &mut a)?; self.objet(&v) }

    /// Vrai si la scène jouée offre cette méthode.
    pub fn methode_decor(&self, n: &str) -> bool {
        match &*self.genre_scene() { "ZoomedScene" => LOUPE.contains(&n), "VectorScene" => VECTEURS.contains(&n), "LinearTransformationScene" => VECTEURS.contains(&n) || LINEAIRE.contains(&n), "SpecialThreeDScene" => ESPACE.contains(&n), _ => false }
    }
    /// Objets que la scène fournit : la loupe est créée la première fois qu'on la nomme.
    pub fn attribut_decor(&mut self, n: &str) -> Res<Option<Valeur>> {
        if &*self.genre_scene() == "LinearTransformationScene" && matches!(n, "moving_vectors" | "transformable_mobjects" | "background_mobjects" | "foreground_mobjects") {
            let mut l = match n { "moving_vectors" => self.retenus("_vecteurs"), "transformable_mobjects" => self.retenus("_transformables"), _ => Vec::new() };
            if n == "moving_vectors" && let Some(Valeur::Objet(b)) = self.monde.attributs.get("basis_vectors") { let b = self.monde.o(*b).enfants.clone(); l.splice(0..0, b); }
            return Ok(Some(liste(l.into_iter().map(Valeur::Objet).collect())));
        }
        if &*self.genre_scene() == "ZoomedScene" && matches!(n, "zoomed_camera" | "zoomed_display") { self.loupe()?; return Ok(self.monde.attributs.get(n).cloned()); }
        Ok(None)
    }
    /// Décor posé avant `construct`.
    pub fn monte_decor(&mut self) -> Res<()> {
        if &*self.genre_scene() != "LinearTransformationScene" { return Ok(()); }
        let [l, h] = self.cadre;
        let gris = self.teinte("GRAY");
        if self.vrai_scene("include_background_plane", true) {
            let p = self.fait("NumberPlane", Vec::new(), &[("faded_line_ratio", Valeur::Ent(0))])?;
            self.colorie(p, &[gris], true, true);
            self.monde.styles(p, |s| { s.epaisseur = s.epaisseur.min(1.0); s.opacite *= 0.6; });
            self.monde.entre_en_scene(p);
            self.retient("background_plane", Valeur::Objet(p));
        }
        if self.vrai_scene("include_foreground_plane", true) {
            let coordonnees = self.vrai_scene("show_coordinates", false);
            // La grille qui bouge est bleue : elle se détache de la grise, qui reste en place.
            let bleu = dico(vec![(texte("stroke_color"), Valeur::Couleur(self.teinte("BLUE_D"))), (texte("stroke_opacity"), Valeur::Reel(0.5))]);
            let p = self.fait("NumberPlane", Vec::new(), &[("x_range", vecteur([-l.ceil(), l.ceil(), 1.0])), ("y_range", vecteur([-h.ceil(), h.ceil(), 1.0])), ("faded_line_ratio", Valeur::Ent(1)), ("background_line_style", bleu)])?;
            if coordonnees { self.methode(p, "add_coordinates", Args::default())?; }
            self.monde.entre_en_scene(p);
            self.retient("plane", Valeur::Objet(p));
            self.retient_aussi("_transformables", &[p]);
        }
        if self.vrai_scene("show_basis_vectors", true) {
            let b = self.base()?;
            self.monde.entre_en_scene(b);
            let e = self.monde.o(b).enfants.clone();
            for (n, i) in [("i_hat", e[0]), ("j_hat", e[1]), ("basis_vectors", b)] { self.retient(n, Valeur::Objet(i)); }
            self.retient_aussi("_vecteurs", &e);
        }
        Ok(())
    }
    fn base(&mut self) -> Res<Id> {
        let w = self.nombre_scene("basis_vector_stroke_width", 6.0)?;
        let mut l = Vec::new();
        for (p, n, d) in [([1.0, 0.0, 0.0], "i_hat_color", "GREEN"), ([0.0, 1.0, 0.0], "j_hat_color", "RED")] { let c = match self.regle_scene(n) { Some(v) => self.couleur(&v)?, None => self.teinte(d) }; l.push(self.fait("Vector", vec![vecteur(p)], &[("color", Valeur::Couleur(c)), ("stroke_width", Valeur::Reel(w))])?); }
        Ok(self.groupe(l))
    }

    /* ---------- loupe ---------- */
    /// Cadre visé et écran agrandi : l'écran redessine la scène, il ne copie pas une image.
    fn loupe(&mut self) -> Res<(Id, Id)> {
        if let (Some(Valeur::Objet(a)), Some(Valeur::Objet(b))) = (self.monde.attributs.get("zoomed_camera"), self.monde.attributs.get("zoomed_display")) { return Ok((*a, *b)); }
        let (l, h) = (self.nombre_scene("zoomed_display_width", 3.0)?, self.nombre_scene("zoomed_display_height", 3.0)?);
        let (k, w, marge) = (self.nombre_scene("zoom_factor", 0.15)?, self.nombre_scene("image_frame_stroke_width", 3.0)?, self.nombre_scene("zoomed_display_corner_buff", 0.5)?);
        if !(l > 0.0 && h > 0.0 && k > 0.0) { return self.faute("La loupe attend des tailles et un « zoom_factor » positifs."); }
        let centre = |m: &Machine, n: &str| match m.regle_scene(n) { Some(Valeur::Rien) | None => Ok(None), Some(v) => m.point(&v).map(Some) };
        let (vise, place) = (centre(self, "zoomed_camera_frame_starting_position")?.unwrap_or(O), centre(self, "zoomed_display_center")?);
        let coin = centre(self, "zoomed_display_corner")?.unwrap_or(plus(HAUT, DROITE));
        let encre = self.encre();
        let mut o = self.vierge("Rectangle", rectangle(l * k, h * k).into_iter().map(|p| plus(p, vise)).collect());
        (o.style.trait_, o.style.epaisseur) = (encre, 2.0);
        let vu = self.monde.ajoute(o);
        self.pose_attribut_de(vu, "frame", Valeur::Objet(vu));
        let demi = [self.cadre[0] / 2.0, self.cadre[1] / 2.0];
        let p = place.unwrap_or([coin[0] * (demi[0] - marge - l / 2.0), coin[1] * (demi[1] - marge - h / 2.0), 0.0]);
        let mut o = self.vierge("Rectangle", rectangle(l, h).into_iter().map(|q| plus(q, p)).collect());
        (o.style.trait_, o.style.epaisseur, o.donnees) = (encre, w, Donnees::Loupe(vu));
        let ecran = self.monde.ajoute(o);
        self.pose_attribut_de(ecran, "display_frame", Valeur::Objet(ecran));
        self.retient("zoomed_camera", Valeur::Objet(vu));
        self.retient("zoomed_display", Valeur::Objet(ecran));
        Ok((vu, ecran))
    }
    /// L'objet part d'un rectangle et rejoint sa place.
    fn depuis(&mut self, i: Id, p: P3, t: P3) -> Anim {
        let c = self.monde.copie(i);
        let (q, s) = (self.monde.centre(i), self.monde.taille(i));
        self.monde.applique(i, |x| [0, 1, 2].map(|k| p[k] + (x[k] - q[k]) * if s[k] > 1e-9 { t[k] / s[k] } else { 1.0 }));
        let mut g = Anim::new(Geste::Transforme { cible: c, remplace: false, arc: 0.0, axe: DEVANT }, Some(i));
        (g.introduit, g.allure) = (true, Allure::F(douce));
        g
    }

    /* ---------- transformations ---------- */
    /// Joue une transformation du plan : les objets la suivent, les vecteurs suivent leur extrémité.
    fn transforme_tout(&mut self, f: &mut dyn FnMut(&mut Machine, P3) -> Res<P3>, courbe: bool, a: &mut Args) -> Res<Valeur> {
        let mut l: Vec<Rc<Anim>> = Vec::new();
        if let Some(v) = a.nomme("added_anims") { for x in self.elements(&v)? { l.push(self.anime_de(&x)?); } }
        let vers = |c: Id, o: Id| Rc::new(Anim::new(Geste::Transforme { cible: c, remplace: false, arc: 0.0, axe: DEVANT }, Some(o)));
        for o in self.retenus("_transformables") {
            // Une droite ne reste pas droite sous une application quelconque : on la découpe d'abord.
            if courbe { for j in self.monde.traces(o) { let p = self.monde.o(j).points.clone(); if p.len() < 60 { self.monde.m(j).points = Rc::new(geo::insere(if geo::longueur(&p) > 1.0 { 24 } else { 2 }, &p)); } } }
            let c = self.monde.copie(o);
            for j in self.monde.traces(c) { let mut q = Vec::new(); for p in self.monde.o(j).points.iter().copied().collect::<Vec<_>>() { q.push(f(self, p)?); } self.monde.m(j).points = Rc::new(q); }
            l.push(vers(c, o));
        }
        let vecteurs = self.retenus("_vecteurs");
        if self.vrai_scene("leave_ghost_vectors", false) { let g = self.fantomes(&vecteurs); self.monde.entre_en_scene(g); self.retient_aussi("_fantomes", &[g]); }
        let mut bouts = Vec::new();
        for o in vecteurs { let c = self.monde.copie(o); let (p, q) = self.extremites(o); let (p, q) = (f(self, p)?, f(self, q)?); if geo::distance(p, q) < 1e-6 { self.monde.echelle(c, [1e-3; 3], p); } else { self.pose_bouts(c, p, q); } bouts.push((o, q)); l.push(vers(c, o)); }
        for (e, (v, suivante)) in self.etiquettes()? {
            let q = bouts.iter().find(|x| x.0 == v).map_or(O, |x| x.1);
            let c = match suivante { Some(s) => s, None => self.monde.copie(e) };
            self.pose_etiquette(c, q);
            l.push(vers(c, e));
        }
        if let Some(v) = self.monde.attributs.get("_mobiles").cloned() { for x in self.elements(&v)? { let e = self.elements(&x)?; let (o, c) = (self.objet(&e[0])?, self.objet(&e[1])?); l.push(vers(c, o)); } self.retient("_mobiles", liste(Vec::new())); }
        if l.is_empty() { return self.faute("Cette scène n'a rien à transformer."); }
        if !a.n.iter().any(|x| &*x.0 == "run_time") { a.n.push(("run_time".into(), Valeur::Ent(3))); }
        for x in &mut l { let mut b = Args { p: Vec::new(), n: a.n.clone() }; let g = self.regle_anim((**x).clone(), &mut b)?; *x = Rc::new(g); }
        a.n.clear();
        self.joue_plan(l, None)?;
        Ok(Valeur::Rien)
    }
    fn fantomes(&mut self, l: &[Id]) -> Id { let c = l.iter().map(|i| { let c = self.monde.copie(*i); self.monde.styles(c, |s| { s.opacite *= 0.35; s.opacite_fond *= 0.35; }); c }).collect(); self.groupe(c) }
    #[allow(clippy::type_complexity)]
    fn etiquettes(&mut self) -> Res<Vec<(Id, (Id, Option<Id>))>> {
        let Some(v) = self.monde.attributs.get("_etiquettes").cloned() else { return Ok(Vec::new()) };
        let mut r = Vec::new();
        for x in self.elements(&v)? { let e = self.elements(&x)?; let suite = if let Valeur::Objet(i) = e[2] { Some(self.monde.copie(i)) } else { None }; r.push((self.objet(&e[0])?, (self.objet(&e[1])?, suite))); }
        Ok(r)
    }
    /// Au bout du vecteur, un peu au-delà.
    fn pose_etiquette(&mut self, e: Id, q: P3) { let t = self.monde.taille(e); let d = unitaire(q); self.monde.va(e, plus(q, [d[0] * (t[0] / 2.0 + 0.2), d[1] * (t[1] / 2.0 + 0.2), 0.0])); }
    fn matrice_de(&mut self, a: &mut Args) -> Res<M3> {
        let v = a.prend("matrix").unwrap_or(Valeur::Rien);
        // Un complexe donne la similitude directe qu'il représente.
        if let Valeur::Complexe(x, y) = v { return Ok([[x, -y, 0.0], [y, x, 0.0], DEVANT]); }
        self.matrice3(&v)
    }

    pub fn scene_decor(&mut self, n: &str, a: &mut Args) -> Res<Valeur> {
        let moi = |i: Id| Ok(Valeur::Objet(i));
        match n {
            "activate_zooming" => {
                let (vu, ecran) = self.loupe()?;
                self.retient("zoom_activated", Valeur::Bool(true));
                let anime = a.prend("animate").is_some_and(|v| v.vrai());
                if anime { let v = self.scene_decor("get_zoom_in_animation", &mut Args::default())?; let g = self.anime_de(&v)?; self.joue_plan(vec![g], None)?; let v = self.scene_decor("get_zoomed_display_pop_out_animation", &mut Args::default())?; let g = self.anime_de(&v)?; self.joue_plan(vec![g], None)?; }
                for i in [vu, ecran] { self.monde.entre_en_scene(i); for j in self.monde.famille(i) { self.monde.m(j).z += 1000.0; } }
                Ok(Valeur::Rien)
            }
            "get_zoom_in_animation" => { let (vu, _) = self.loupe()?; let c = self.cadre; let p = self.monde.centre(crate::scene::objet::CADRE); let mut g = self.depuis(vu, p, [c[0], c[1], 0.0]); g.duree = self.place_nombre(a, "run_time", 2.0)?; Ok(Valeur::Anim(Rc::new(self.regle_anim(g, a)?))) }
            "get_zoomed_display_pop_out_animation" => { let (vu, ecran) = self.loupe()?; let (p, t) = (self.monde.centre(vu), self.monde.taille(vu)); let g = self.depuis(ecran, p, t); Ok(Valeur::Anim(Rc::new(self.regle_anim(g, a)?))) }
            "get_zoom_factor" => { let (vu, ecran) = self.loupe()?; Ok(Valeur::Reel(self.monde.taille(vu)[1] / self.monde.taille(ecran)[1].max(1e-9))) }

            "add_plane" | "add_axes" => {
                let anime = a.prend("animate").is_some_and(|v| v.vrai());
                let mut b = std::mem::take(a);
                b.p.clear();
                let v = self.interne(&if n == "add_plane" { "NumberPlane" } else { "Axes" }.into(), &mut b)?;
                let i = self.objet(&v)?;
                if anime { let mut g = Anim::new(Geste::Trace, Some(i)); (g.introduit, g.lag) = (true, 0.5); self.joue_plan(vec![Rc::new(g)], None)?; } else { self.monde.entre_en_scene(i); }
                self.retient(if n == "add_plane" { "plane" } else { "axes" }, v);
                moi(i)
            }
            "lock_in_faded_grid" => {
                let (d, x) = (self.place_nombre(a, "dimness", 0.7)?, self.place_nombre(a, "axes_dimness", 0.5)?);
                let p = self.fait("NumberPlane", Vec::new(), &[])?;
                let axes = self.fait("Axes", Vec::new(), &[("x_length", Valeur::Reel(self.cadre[0])), ("y_length", Valeur::Reel(self.cadre[1])), ("tips", Valeur::Bool(false))])?;
                self.monde.styles(p, |s| { s.opacite *= 1.0 - d; s.opacite_fond *= 1.0 - d; });
                self.monde.styles(axes, |s| { s.opacite *= 1.0 - x; s.opacite_fond *= 1.0 - x; });
                for i in [p, axes] { self.monde.entre_en_scene(i); }
                Ok(Valeur::Rien)
            }
            "get_vector" | "add_vector" => {
                let v = a.prend("vector").or_else(|| a.nomme("numerical_vector")).unwrap_or(Valeur::Rien);
                let lineaire = &*self.genre_scene() == "LinearTransformationScene";
                let (c, anime) = if n == "add_vector" { (a.prend("color"), a.prend("animate").map_or(!lineaire, |v| v.vrai())) } else { (a.nomme("color"), false) };
                let i = match v { Valeur::Objet(i) => i, v => { let p = self.point(&v)?; let mut b = std::mem::take(a); b.p = vec![vecteur(p)]; let v = self.interne(&"Vector".into(), &mut b)?; self.objet(&v)? } };
                let c = match c { Some(v) if !matches!(v, Valeur::Rien) => self.couleur(&v)?, _ => self.teinte("YELLOW") };
                self.colorie(i, &[c], true, true);
                if n == "add_vector" {
                    if anime { let mut g = Anim::new(Geste::Grandit { point: self.extremites(i).0, angle: 0.0, couleur: None }, Some(i)); g.introduit = true; self.joue_plan(vec![Rc::new(g)], None)?; } else { self.monde.entre_en_scene(i); }
                    self.retient_aussi("_vecteurs", &[i]);
                }
                moi(i)
            }
            "get_basis_vectors" => { a.n.clear(); let i = self.base()?; moi(i) }
            "write_vector_coordinates" => {
                let i = self.arg_objet(a, "vector")?;
                let (p, q) = self.extremites(i);
                let d = moins(q, p);
                let entier = d[..2].iter().all(|x| (x - x.round()).abs() < 1e-6);
                let l = liste(d[..2].iter().map(|x| liste(vec![if entier { Valeur::Ent(x.round() as i64) } else { Valeur::Reel((x * 10.0).round() / 10.0) }])).collect());
                a.n.clear();
                let m = self.fait("Matrix", vec![l], &[])?;
                self.monde.echelle(m, [0.75; 3], O);
                let c = self.monde.o(i).style.trait_;
                self.colorie(m, &[c], true, true);
                self.a_cote(m, i, if d[0] < 0.0 { fois(DROITE, -1.0) } else { DROITE }, 0.2, O);
                let mut g = Anim::new(Geste::Ecrit, Some(m));
                g.introduit = true;
                self.joue_plan(vec![Rc::new(g)], None)?;
                moi(m)
            }
            "get_vector_label" | "label_vector" | "add_transformable_label" => {
                let i = self.arg_objet(a, "vector")?;
                let v = a.prend("label").unwrap_or(Valeur::Rien);
                let k = self.arg_nombre(a, "label_scale_factor", 0.8)?;
                let bout = a.nomme("at_tip").is_some_and(|v| v.vrai()) || n == "add_transformable_label";
                let nom = match a.prend(if n == "add_transformable_label" { "transformation_name" } else { "direction" }) { Some(v) => self.chaine(&v)?, None => "L".into() };
                let suivante = a.nomme("new_label");
                a.nomme("rotate");
                let c = match a.nomme("color") { Some(v) => self.couleur(&v)?, None => self.monde.o(i).style.trait_ };
                let anime = n == "label_vector" && a.prend("animate").is_none_or(|v| v.vrai());
                let ecrit = |m: &mut Machine, v: &Valeur| -> Res<Id> { let e = if let Valeur::Objet(e) = v { *e } else { let s = m.chaine(v)?; let s = if s.len() == 1 { format!("\\vec{{{s}}}").into() } else { s }; m.formule(&[s], 48.0 * k, false)? }; m.colorie(e, &[c], true, true); Ok(e) };
                let e = ecrit(self, &v)?;
                let (p, q) = self.extremites(i);
                if bout { self.pose_etiquette(e, q); } else { let u = unitaire(moins(q, p)); let t = self.monde.taille(e); let cote = geo::normale(u); let cote = if &*nom == "right" { fois(cote, -1.0) } else { cote }; self.monde.va(e, plus(geo::entre(p, q, 0.5), fois(cote, t[0].hypot(t[1]) / 2.0 + 0.1))); }
                if n == "add_transformable_label" {
                    let s = match suivante { Some(v) => ecrit(self, &v)?, None => { let t = self.chaine(&v).or_else(|_| self.faute("add_transformable_label attend le texte de l'étiquette, ou « new_label »."))?; ecrit(self, &texte(format!("{nom}({})", if t.len() == 1 { format!("\\vec{{{t}}}") } else { t.to_string() })))? } };
                    let x = tuple(vec![Valeur::Objet(e), Valeur::Objet(i), Valeur::Objet(s)]);
                    let mut l = match self.monde.attributs.get("_etiquettes").cloned() { Some(v) => self.elements(&v)?, None => Vec::new() };
                    l.push(x);
                    self.retient("_etiquettes", liste(l));
                    self.monde.entre_en_scene(e);
                } else if n == "label_vector" { if anime { let mut g = Anim::new(Geste::Ecrit, Some(e)); g.introduit = true; self.joue_plan(vec![Rc::new(g)], None)?; } else { self.monde.entre_en_scene(e); } }
                moi(e)
            }

            "add_transformable_mobject" | "add_background_mobject" | "add_foreground_mobject" => {
                let l = self.objets(a)?;
                for i in &l { self.monde.entre_en_scene(*i); if n == "add_background_mobject" { let k = self.monde.racines.pop().unwrap(); self.monde.racines.insert(0, k); } if n == "add_foreground_mobject" { for j in self.monde.famille(*i) { self.monde.m(j).z += 1000.0; } } }
                if n == "add_transformable_mobject" { self.retient_aussi("_transformables", &l); }
                Ok(Valeur::Rien)
            }
            "add_moving_mobject" => { let i = self.arg_objet(a, "mobject")?; let c = self.arg_objet(a, "target_mobject")?; self.monde.entre_en_scene(i); let mut l = match self.monde.attributs.get("_mobiles").cloned() { Some(v) => self.elements(&v)?, None => Vec::new() }; l.push(tuple(vec![Valeur::Objet(i), Valeur::Objet(c)])); self.retient("_mobiles", liste(l)); Ok(Valeur::Rien) }
            "get_unit_square" | "add_unit_square" => {
                let anime = n == "add_unit_square" && a.prend("animate").is_some_and(|v| v.vrai());
                let c = match a.prend("color") { Some(v) => self.couleur(&v)?, None => self.teinte("YELLOW") };
                let (op, w) = (self.place_nombre(a, "opacity", 0.3)?, self.place_nombre(a, "stroke_width", 3.0)?);
                let mut o = self.vierge("Rectangle", rectangle(1.0, 1.0).into_iter().map(|p| plus(p, [0.5, 0.5, 0.0])).collect());
                (o.style.trait_, o.style.fond, o.style.opacite_fond, o.style.epaisseur) = (c, c, op, w);
                let i = self.monde.ajoute(o);
                if n == "add_unit_square" {
                    // Sous les vecteurs, comme chez Manim.
                    if anime { let mut g = Anim::new(Geste::Ecrit, Some(i)); g.introduit = true; self.joue_plan(vec![Rc::new(g)], None)?; } else { self.monde.entre_en_scene(i); }
                    if let Some(Valeur::Objet(b)) = self.monde.attributs.get("basis_vectors").cloned() && self.monde.present(b) { self.monde.entre_en_scene(b); }
                    self.retient_aussi("_transformables", &[i]);
                    self.retient("square", Valeur::Objet(i));
                    return Ok(Valeur::Scene);
                }
                moi(i)
            }
            "add_title" => {
                let v = a.prend("title").unwrap_or(Valeur::Rien);
                let k = self.place_nombre(a, "scale_factor", 1.0)?;
                let anime = a.prend("animate").is_some_and(|v| v.vrai());
                let i = match v { Valeur::Objet(i) => i, v => { let s = self.chaine(&v)?; self.formule(&[s], 48.0 * k, true)? } };
                let h = self.monde.taille(i)[1];
                self.monde.va(i, [0.0, self.cadre[1] / 2.0 - 0.5 - h / 2.0, 0.0]);
                for j in self.monde.famille(i) { self.monde.m(j).z += 1000.0; }
                if anime { let mut g = Anim::new(Geste::Ecrit, Some(i)); g.introduit = true; self.joue_plan(vec![Rc::new(g)], None)?; } else { self.monde.entre_en_scene(i); }
                self.retient("title", Valeur::Objet(i));
                Ok(Valeur::Scene)
            }
            "get_ghost_vectors" => { let l = self.retenus("_fantomes"); let i = self.groupe(l); moi(i) }
            "apply_matrix" | "apply_transposed_matrix" | "apply_inverse" | "apply_inverse_transpose" => {
                let mut m = self.matrice_de(a)?;
                if n.contains("transpose") { m = transposee(m); }
                if n.contains("inverse") { m = match inverse(m) { Some(m) => m, None => return self.faute("Cette matrice n'a pas d'inverse : son déterminant est nul.") }; }
                self.transforme_tout(&mut |_, p| Ok(applique3(&m, p, O)), false, a)
            }
            "apply_nonlinear_transformation" | "apply_function" => { let f = a.prend("function").unwrap_or(Valeur::Rien); self.transforme_tout(&mut |m, p| { let v = m.rappelle(&f, vec![vecteur(p)])?; m.point(&v) }, true, a) }

            "get_axes" => { let i = self.fait("ThreeDAxes", Vec::new(), &[])?; moi(i) }
            "get_sphere" => { let v = self.interne(&"Sphere".into(), a)?; Ok(v) }
            "get_default_camera_position" => Ok(dico(vec![(texte("phi"), Valeur::Reel(70f64.to_radians())), (texte("theta"), Valeur::Reel(-110f64.to_radians()))])),
            "set_camera_to_default_position" => { self.monde.m(PHI).valeur = 70f64.to_radians(); self.monde.m(THETA).valeur = -110f64.to_radians(); Ok(Valeur::Rien) }
            _ => self.faute(format!("self.{n} n'est pas pris en charge.")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_matrice_et_son_inverse_se_compensent() {
        let m = [[2.0, 1.0, 0.0], [1.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        let i = inverse(m).unwrap();
        for p in [[1.0, 2.0, 3.0], [-1.0, 0.5, 0.0]] { let q = applique3(&i, applique3(&m, p, O), O); assert!(geo::distance(p, q) < 1e-9, "{q:?}"); }
        assert!(inverse([[1.0, 2.0, 0.0], [2.0, 4.0, 0.0], [0.0, 0.0, 1.0]]).is_none());
        assert_eq!(transposee(m), m);
    }
}
