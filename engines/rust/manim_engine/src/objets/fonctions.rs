//! Fonctions de Manim, et ce que savent faire les valeurs ordinaires. Python et numpy sont dans `langage`.
use crate::couleurs::melange;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::python::{self, DICT, ENSEMBLE, LISTE};
use crate::langage::valeurs::{Descripteur, Valeur, liste, texte, tuple, vecteur};
use crate::langage::{numpy, textes};
use crate::scene::allures::{self, Allure};
use crate::scene::geometrie::{self as geo, O, P3, distance, fois, moins, plus};
use crate::scene::objet::{CADRE, FOCALE, GAMMA, LAMPE, PHI, THETA, ZOOM};
use std::rc::Rc;

const COULEUR: &[&str] = &["to_hex", "get_hex", "lighter", "darker", "to_rgb", "interpolate", "invert", "to_rgba", "to_rgba_with_alpha", "to_int_rgb", "to_int_rgba", "to_integer", "to_hsv", "opacity", "contrasting", "into"];

impl Machine {
    fn deux(&mut self, a: &mut Args) -> Res<(Valeur, Valeur)> { if a.p.len() < 2 { return self.faute("Deux valeurs sont attendues."); } let x = a.p.remove(0); Ok((x, a.p.remove(0))) }

    /* ---------- fonctions nommées ---------- */
    /// Appelle une classe ou une fonction de Manim. La famille qui la reconnaît est retenue pour la fois suivante.
    pub fn interne(&mut self, n: &Rc<str>, a: &mut Args) -> Res<Valeur> {
        self.pas(5)?;
        if !self.defauts.is_empty() && let Some(l) = self.defauts.get(n).cloned() { for (k, v) in l { if !a.n.iter().any(|x| x.0 == k) { a.n.push((k, v)); } } }
        let relus = self.a_relire(n, a);
        for k in self.familles.get(n).copied().unwrap_or(0)..9 {
            let v = match k { 0 => self.formes(n, a)?, 1 => self.textes(n, a)?, 2 => self.graphes(n, a)?, 3 => self.champs(n, a)?, 4 => self.annexes(n, a)?, 5 => self.solides(n, a)?, 6 => self.animation(n, a)?, 7 => self.simulations(n, a)?, _ => self.maillage(n, a)? };
            if let Some(v) = v { if let Valeur::Objet(i) = v { for (k, x) in relus { self.pose_attribut_de(i, &k, x); } } self.familles.insert(n.clone(), k); return Ok(v); }
        }
        self.familles.insert(n.clone(), 9);
        let reel = |x: f64| Ok(Valeur::Reel(x));
        match &**n {
            "TikZ" => { let v = a.prend("code").unwrap_or(Valeur::Rien); let s = self.chaine(&v)?; let i = self.tikz(&s)?; self.habille(i, a)?; Ok(Valeur::Objet(i)) }
            "always_redraw" => { let f = a.prend("func").unwrap_or(Valeur::Rien); let v = self.rappelle(&f, Vec::new())?; let i = self.objet(&v)?; self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((f, "__redessine".into()))), false)); Ok(v) }
            "always_shift" => { let i = self.arg_objet(a, "mobject")?; let d = self.place_point(a, "direction", [1.0, 0.0, 0.0])?; let v = self.place_nombre(a, "rate", 0.1)?; self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((vecteur(fois(d, v)), "__glisse".into()))), true)); Ok(Valeur::Objet(i)) }
            "always_rotate" => { let i = self.arg_objet(a, "mobject")?; let v = self.place_nombre(a, "rate", 20f64.to_radians())?; let p = a.nomme("about_point").unwrap_or(Valeur::Rien); self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((tuple(vec![Valeur::Reel(v), p]), "__tourne".into()))), true)); Ok(Valeur::Objet(i)) }
            "interpolate" => { let (x, y) = self.deux(a)?; let t = self.place_nombre(a, "alpha", 0.0)?; if let (Some(x), Some(y)) = (x.nombre(), y.nombre()) { return reel(geo::mele(x, y, t)); } Ok(vecteur(geo::entre(self.point(&x)?, self.point(&y)?, t))) }
            "inverse_interpolate" => { let (x, y) = self.deux(a)?; let v = self.place_nombre(a, "value", 0.0)?; let (x, y) = (self.nombre(&x)?, self.nombre(&y)?); if x == y { return self.faute("Division par zéro."); } reel((v - x) / (y - x)) }
            "interpolate_color" => { let (x, y) = self.deux(a)?; let t = self.place_nombre(a, "alpha", 0.0)?; Ok(Valeur::Couleur(melange(self.couleur(&x)?, self.couleur(&y)?, t as f32))) }
            "color_gradient" => { let v = a.prend("reference_colors").unwrap_or(Valeur::Rien); let l = self.couleurs(&v)?; let v = a.prend("length_of_output").unwrap_or(Valeur::Ent(2)); let k = self.compte(&v, 5000)?; Ok(liste((0..k).map(|i| Valeur::Couleur(super::formes::degrade(&l, i as f64 / (k.max(2) - 1) as f64))).collect())) }
            "ManimColor" | "Color" => { let v = a.prend("value").unwrap_or(Valeur::Rien); Ok(Valeur::Couleur(self.couleur(&v)?)) }
            "rgb_to_color" => { let v = a.prend("rgb").unwrap_or(Valeur::Rien); let p = v.nombres().unwrap_or_default(); if p.len() != 3 { return self.faute("Trois composantes sont attendues."); } let k = if p.iter().any(|x| *x > 1.0) { 255.0 } else { 1.0 }; Ok(Valeur::Couleur([0, 1, 2].map(|i| (p[i] / k) as f32))) }
            "hex_to_rgb" => { let v = a.prend("hex").unwrap_or(Valeur::Rien); let c = self.couleur(&v)?; Ok(vecteur(c.map(|x| (f64::from(x) * 255.0).round()))) }
            "normalize" => { let v = self.place_point(a, "vect", O)?; Ok(vecteur(geo::unitaire(v))) }
            "angle_of_vector" => { let v = self.place_point(a, "vector", O)?; reel(geo::angle_de(v)) }
            "angle_between_vectors" => { let (x, y) = self.deux(a)?; let (x, y) = (self.point(&x)?, self.point(&y)?); reel(geo::scalaire(geo::unitaire(x), geo::unitaire(y)).clamp(-1.0, 1.0).acos()) }
            "rotate_vector" => { let v = self.place_point(a, "vector", O)?; let t = self.place_nombre(a, "angle", 0.0)?; let axe = self.place_point(a, "axis", [0.0, 0.0, 1.0])?; Ok(vecteur(geo::tourne(v, t, axe))) }
            "sigmoid" => { let v = a.prend("x").unwrap_or(Valeur::Rien); numpy::partout(self, &v, allures::sigmoide) }
            "choose" => { let (x, y) = self.deux(a)?; let f = python::module("math", "comb").unwrap_or(Valeur::Rien); self.rappelle(&f, vec![x, y]) }
            "clip" => { let (v, x) = self.deux(a)?; let y = a.prend("max_a").unwrap_or(Valeur::Rien); let (k, bas, haut) = (self.nombre(&v)?, self.nombre(&x)?, self.nombre(&y)?); Ok(if k < bas { x } else if k > haut { y } else { v }) }
            // Par moitiés, comme Manim : `None` quand la valeur cherchée n'est pas entre les deux bouts.
            "binary_search" => {
                let f = a.prend("function").unwrap_or(Valeur::Rien);
                let [but, mut g, mut d] = [self.place_nombre(a, "target", 0.0)?, self.place_nombre(a, "lower_bound", 0.0)?, self.place_nombre(a, "upper_bound", 1.0)?];
                let ecart = self.place_nombre(a, "tolerance", 1e-4)?.max(1e-15);
                let mut milieu = (g + d) / 2.0;
                for _ in 0..200 {
                    if (d - g).abs() <= ecart { break; }
                    milieu = (g + d) / 2.0;
                    let mut l = [0.0; 3];
                    for (y, x) in l.iter_mut().zip([g, milieu, d]) { let v = self.rappelle(&f, vec![Valeur::Reel(x)])?; *y = self.nombre(&v)?; }
                    let [x, y, z] = l;
                    if x == but { return reel(g); }
                    if z == but { return reel(d); }
                    if x <= but && but <= z { if y > but { d = milieu; } else { g = milieu; } } else if x > but && but > z { (g, d) = (d, g); } else { return Ok(Valeur::Rien); }
                }
                reel(milieu)
            }
            "midpoint" => { let (x, y) = self.deux(a)?; Ok(vecteur(geo::entre(self.point(&x)?, self.point(&y)?, 0.5))) }
            "center_of_mass" => { let v = a.prend("points").unwrap_or(Valeur::Rien); let e = self.elements(&v)?; let mut s = O; for p in &e { s = plus(s, self.point(p)?); } Ok(vecteur(fois(s, 1.0 / e.len().max(1) as f64))) }
            "line_intersection" => { let (x, y) = self.deux(a)?; let (x, y) = (self.elements(&x)?, self.elements(&y)?); if x.len() != 2 || y.len() != 2 { return self.faute("Deux droites, données par deux points chacune, sont attendues."); } let p: Vec<P3> = x.iter().chain(&y).map(|p| self.point(p)).collect::<Res<_>>()?; Ok(vecteur(self.croisement(p[0], p[1], p[2], p[3])?)) }
            "squish_rate_func" => { let f = a.prend("func").unwrap_or(Valeur::Rien); let f = self.allure(&f)?; let (x, y) = (self.place_nombre(a, "a", 0.4)?, self.place_nombre(a, "b", 0.6)?); Ok(Valeur::Allure(Rc::new(Allure::Serre(Rc::new(f), x, y)))) }
            "not_quite_there" => { let f = match a.prend("func") { Some(f) => self.allure(&f)?, None => Allure::F(allures::douce) }; let p = self.place_nombre(a, "proportion", 0.7)?; Ok(Valeur::Allure(Rc::new(Allure::Part(Rc::new(f), p)))) }
            _ => self.faute(format!("« {n} » n'est pas encore pris en charge.")),
        }
    }

    /* ---------- valeurs ordinaires ---------- */
    pub fn attribut_valeur(&mut self, o: &Valeur, n: &Rc<str>) -> Res<Valeur> {
        let methode = || Ok(Valeur::Methode(Rc::new((o.clone(), n.clone()))));
        let connue = match o { Valeur::Liste(_) => LISTE.contains(&&**n), Valeur::Dict(_) => DICT.contains(&&**n), Valeur::Ensemble(_) => ENSEMBLE.contains(&&**n), Valeur::Texte(_) => textes::METHODES.contains(&&**n), Valeur::Couleur(_) => COULEUR.contains(&&**n), Valeur::Iter(_) => matches!(&**n, "send" | "close" | "__next__" | "__iter__"), Valeur::Tuple(_) | Valeur::Plage(_) => matches!(&**n, "index" | "count"), _ => false };
        if connue { return methode(); }
        match (o, &**n) {
            (Valeur::Scene, _) => return self.attribut_scene(n),
            (Valeur::Camera, _) => return match &**n {
                "frame" => Ok(Valeur::Objet(CADRE)), "phi_tracker" => Ok(Valeur::Objet(PHI)), "theta_tracker" => Ok(Valeur::Objet(THETA)), "gamma_tracker" => Ok(Valeur::Objet(GAMMA)), "zoom_tracker" => Ok(Valeur::Objet(ZOOM)), "focal_distance_tracker" => Ok(Valeur::Objet(FOCALE)),
                // Dès que l'auteur la nomme, la lampe reste à sa place dans la scène.
                "light_source" => { if self.monde.o(LAMPE).valeur == 0.0 { self.monde.m(LAMPE).valeur = 1.0; } Ok(Valeur::Objet(LAMPE)) }
                "frame_width" => Ok(Valeur::Reel(self.monde.taille(CADRE)[0])), "frame_height" => Ok(Valeur::Reel(self.monde.taille(CADRE)[1])), "frame_center" => Ok(vecteur(self.monde.centre(CADRE))),
                "background_color" => Ok(Valeur::Couleur(self.fond)),
                "background_opacity" => Ok(Valeur::Reel(1.0)),
                "frame_shape" => Ok(tuple(vec![Valeur::Reel(self.cadre[1]), Valeur::Reel(self.cadre[0])])),
                "pixel_width" => Ok(Valeur::Ent(1920)), "pixel_height" => Ok(Valeur::Ent(1080)), "frame_rate" => Ok(Valeur::Ent(60)),
                "reset" | "get_mobjects_to_display" => methode(),
                "get_phi" | "get_theta" | "get_gamma" | "get_zoom" | "get_focal_distance" | "set_focal_distance" | "set_phi" | "set_theta" | "set_zoom" | "auto_zoom" => methode(),
                _ => self.faute(format!("La caméra n'a pas de réglage « {n} ».")),
            },
            (Valeur::Module("rate_functions"), _) => return match allures::cherche(n) { Some(f) => Ok(Valeur::Allure(Rc::new(f))), None if matches!(&**n, "squish_rate_func" | "not_quite_there") => Ok(Valeur::Interne(n.clone())), None => self.faute(format!("Allure « {n} » inconnue.")) },
            (Valeur::Module("config"), k) => return match k { "frame_width" => Ok(Valeur::Reel(self.cadre[0])), "frame_height" => Ok(Valeur::Reel(self.cadre[1])), "frame_x_radius" => Ok(Valeur::Reel(self.cadre[0] / 2.0)), "frame_y_radius" => Ok(Valeur::Reel(self.cadre[1] / 2.0)), "background_color" => Ok(Valeur::Couleur(self.fond)), "pixel_width" => Ok(Valeur::Ent(1920)), "pixel_height" => Ok(Valeur::Ent(1080)), "frame_rate" => Ok(Valeur::Ent(60)), "aspect_ratio" => Ok(Valeur::Reel(self.cadre[0] / self.cadre[1])), "quality" => Ok(texte("high_quality")), "renderer" => Ok(texte("cairo")), "top" => Ok(vecteur([0.0, self.cadre[1] / 2.0, 0.0])), "bottom" => Ok(vecteur([0.0, -self.cadre[1] / 2.0, 0.0])), "left_side" => Ok(vecteur([-self.cadre[0] / 2.0, 0.0, 0.0])), "right_side" => Ok(vecteur([self.cadre[0] / 2.0, 0.0, 0.0])), "tex_template" => Ok(Valeur::Module("TexTemplate")), "preview" | "disable_caching" | "transparent" | "save_last_frame" => Ok(Valeur::Bool(false)), _ => self.faute(format!("Le réglage « {n} » de config n'existe pas ici.")) },
            (Valeur::Module("TexTemplate"), _) => return Ok(if n.contains("preamble") || &**n == "body" || n.starts_with("add_") || matches!(&**n, "copy" | "get_texcode_for_expression") { methode()? } else { o.clone() }),
            (Valeur::Module(m), _) if let Some(v) = super::outils::module(m, n) => return Ok(v),
            (Valeur::Module("manim" | "manimlib"), _) => return self.connu(n),
            (Valeur::Module(m), _) => return match python::module(m, n) { Some(v) => Ok(v), None => self.faute(format!("« {m}.{n} » n'est pas pris en charge.")) },
            (Valeur::Exact(x), _) => return self.attribut_exact(&x.clone(), n),
            // Le résultat de solve_ivp : sol.t, sol.y, sol.sol.
            (Valeur::Dict(d), "x" | "fun" | "root" | "converged" | "slope" | "intercept" | "rvalue") if ["fun", "root", "slope"].iter().any(|k| d.borrow().lit(&texte(*k)).is_some()) && d.borrow().lit(&texte(&**n)).is_some() => return Ok(d.borrow().lit(&texte(&**n)).cloned().unwrap_or(Valeur::Rien)),
            (Valeur::Dict(d), "t" | "y" | "sol" | "success") if d.borrow().lit(&texte("success")).is_some() => { let v = d.borrow().lit(&texte(&**n)).cloned(); return match v { Some(v) => Ok(v), None => self.faute("Ajoutez dense_output=True à solve_ivp pour lire sol.sol(t).") }; }
            (Valeur::Complexe(x, _), "real") => return Ok(Valeur::Reel(*x)),
            (Valeur::Complexe(_, y), "imag") => return Ok(Valeur::Reel(*y)),
            (Valeur::Complexe(..), "conjugate") => return methode(),
            (Valeur::Tableau(t), _) => if let Some(v) = numpy::attribut(t, n) { return Ok(v); },
            (Valeur::Plage(p), "start") => return Ok(Valeur::Ent(p.debut)), (Valeur::Plage(p), "stop") => return Ok(Valeur::Ent(p.fin)), (Valeur::Plage(p), "step") => return Ok(Valeur::Ent(p.pas)),
            (v, "real") if v.nombre().is_some() => return Ok(v.clone()),
            (v, "imag") if v.nombre().is_some() => return Ok(Valeur::Ent(0)),
            (Valeur::Ent(_), "numerator") => return Ok(o.clone()), (Valeur::Ent(_), "denominator") => return Ok(Valeur::Ent(1)),
            (Valeur::Ent(_) | Valeur::Bool(_), "bit_length") | (Valeur::Reel(_), "is_integer") | (Valeur::Ent(_) | Valeur::Reel(_), "conjugate" | "round") => return methode(),
            (Valeur::Dict(_), k) if let Some(v) = self.lit_peinture(o, k).or_else(|| crate::langage::hasard::du_generateur(o, k)) => return Ok(v),
            // Ce que l'auteur a écrit sur une fonction, une classe ou une propriété.
            (Valeur::Fonction(f), _) => if let Some(v) = f.attributs.borrow().lit(n) { return Ok(v.clone()); },
            (Valeur::Classe(c), "__init__") if c.cherche(n).is_none() => return methode(),
            (Valeur::Native(f), _) if f.nom == "chain" && &**n == "from_iterable" => return Ok(python::native("chain.from_iterable")),
            (Valeur::Native(f), k) if let Some(v) = crate::langage::numpy_plus::forme_de(f.nom, k) => return Ok(v),
            (Valeur::Native(_), k) if LISTE.contains(&k) || DICT.contains(&k) || ENSEMBLE.contains(&k) || textes::METHODES.contains(&k) => return methode(),
            (Valeur::Interne(c), "__init__" | "setup") if super::catalogue::SCENES.contains(&&**c) => return methode(),
            (Valeur::Interne(c), "set_default" | "from_three_points" | "shift_func" | "scale_func") => { let _ = c; return methode(); }
            (Valeur::Interne(c), _) if &**c == "ManimColor" && let Some(v) = super::outils::fabrique(n) => return Ok(v),
            (Valeur::Interne(c), "setup" | "construct" | "tear_down") if super::catalogue::SCENES.contains(&&**c) => return methode(),
            (Valeur::Interne(c), k) if k == "__init__" || super::methodes::est_methode(k) && c.starts_with(char::is_uppercase) => return methode(),
            (Valeur::Descripteur(_), "setter" | "getter" | "deleter") => return methode(),
            (Valeur::Rien, _) => return self.faute(format!("« {n} » est demandé à une valeur vide (None).")),
            _ => {}
        }
        if let Some(v) = self.attribut_commun(o, n)? { return Ok(v); }
        self.faute(format!("« {n} » n'existe pas pour {}.", o.genre()))
    }
    pub fn pose_attribut_valeur(&mut self, o: &Valeur, n: &Rc<str>, v: Valeur) -> Res<()> {
        match (o, &**n) {
            (Valeur::Module("flags"), _) => {}
            (Valeur::Scene, _) => { Rc::make_mut(&mut self.monde.attributs).insert(n.clone(), v); }
            (Valeur::Instance(i), _) => {
                if i.classe.donnees().is_some_and(|d| d.gele) && !i.classe.descend_de("Animation") { return self.faute(format!("« {n} » ne se modifie pas : {} est figée (frozen).", i.classe.nom)); }
                if self.a_methode(o, "__setattr__") { self.speciale(o, "__setattr__", vec![Valeur::Texte(n.clone()), v])?; return Ok(()); }
                i.pose(n, v);
            }
            (Valeur::Classe(c), _) => c.pose(n.clone(), v),
            (Valeur::Fonction(f), _) => f.attributs.borrow_mut().pose(n.clone(), v),
            (Valeur::Camera | Valeur::Module("config"), "background_color") => self.fond = self.couleur(&v)?,
            (Valeur::Camera, "frame") => self.avise("Le cadre de la caméra ne se remplace pas."),
            (Valeur::Camera | Valeur::Module("config"), "frame_width" | "frame_height") => {
                let x = self.nombre(&v)?;
                if !(x > 0.0) { return self.faute("Une taille positive est attendue."); }
                let k = usize::from(&**n == "frame_height");
                // Avant toute image, config fixe la taille de la scène ; la caméra, elle, garde ses proportions.
                if matches!(o, Valeur::Camera) { let mut a = Args::place(vec![v]); a.n.clear(); self.methode(CADRE, if k == 0 { "scale_to_fit_width" } else { "scale_to_fit_height" }, a)?; return Ok(()); }
                self.cadre[k] = x;
                let c = super::formes::rectangle(self.cadre[0], self.cadre[1]);
                self.monde.m(CADRE).points = Rc::new(c);
            }
            (Valeur::Module("config"), "pixel_width" | "pixel_height" | "frame_rate" | "quality" | "max_files_cached" | "disable_caching" | "verbosity" | "preview" | "tex_template" | "renderer" | "transparent") => {}
            _ => return self.faute(format!("On ne peut pas régler « {n} » sur {}.", o.genre())),
        }
        Ok(())
    }
    pub fn methode_valeur(&mut self, o: &Valeur, n: &str, mut a: Args) -> Res<Valeur> {
        let a = &mut a;
        match o {
            Valeur::Liste(l) => { let r = self.methode_liste(o, &l.clone(), n, a)?; self.reste(n, a); return Ok(r); }
            Valeur::Texte(s) => { let r = self.methode_texte(&s.clone(), n, a)?; self.reste(n, a); return Ok(r); }
            Valeur::Dict(d) => { let r = self.methode_dict(&d.clone(), n, a)?; self.reste(n, a); return Ok(r); }
            Valeur::Ensemble(d) => return self.methode_ensemble(o, &d.clone(), n, a),
            Valeur::Iter(i) => return self.methode_iter(&i.clone(), n, a),
            Valeur::Tableau(t) if !n.starts_with("__") => { let r = numpy::methode(self, &t.clone(), n, a)?; self.reste(n, a); return Ok(r); }
            Valeur::Tuple(l) if n == "__retient__" => return self.retient_resultat(&l.clone(), std::mem::take(a)),
            Valeur::Tuple(l) if matches!(n, "__exact__" | "__suit__" | "__spline") => return self.compose_exact(&l.clone(), n, a),
            Valeur::Tuple(l) if matches!(n, "index" | "count") => return self.methode_suite(&l.clone(), n, a),
            Valeur::Plage(_) if matches!(n, "index" | "count") => { let l = self.elements(o)?; return self.methode_suite(&l, n, a); }
            Valeur::Module("sympy") => return self.sympy(n, a),
            Valeur::Module("scipy") => return self.scipy(n, a),
            Valeur::Exact(x) => return self.demande(&x.0.clone(), n, a),
            // « ZoomedScene.__init__(self, zoom_factor=0.3) », l'ancienne écriture de super().
            Valeur::Interne(c) if matches!(n, "set_default" | "from_three_points" | "shift_func" | "scale_func") => { let c = c.clone(); return match self.methode_de_classe(&c, n, a)? { Some(v) => Ok(v), None => self.faute(format!("« {n} » n'existe pas pour {c}.")) }; }
            Valeur::Interne(_) => { for (k, v) in std::mem::take(&mut a.n) { self.retient(&k, v); } return Ok(Valeur::Rien); }
            Valeur::Camera if n == "reset" => { a.p.clear(); return Ok(o.clone()); }
            Valeur::Camera if n == "get_mobjects_to_display" => { *a = Args::default(); return self.scene(&"get_moving_mobjects".into(), a); }
            Valeur::Camera => {
                let k = match n { "get_phi" | "set_phi" => PHI, "get_theta" | "set_theta" => THETA, "get_gamma" => GAMMA, "get_focal_distance" | "set_focal_distance" => FOCALE, "auto_zoom" => { let mut b = Args::default(); std::mem::swap(&mut b, a); return self.methode(CADRE, "auto_zoom", b); } _ => ZOOM };
                if n.starts_with("set") { let v = self.place_nombre(a, "value", 0.0)?; self.monde.m(k).valeur = v; return Ok(Valeur::Rien); }
                return Ok(Valeur::Reel(self.monde.o(k).valeur));
            }
            Valeur::Couleur(c) => return Ok(match n { "to_hex" | "get_hex" => texte(format!("#{:02X}{:02X}{:02X}", (c[0] * 255.0).round() as u8, (c[1] * 255.0).round() as u8, (c[2] * 255.0).round() as u8)), "lighter" => Valeur::Couleur(melange(*c, [1.0; 3], self.place_nombre(a, "blend", 0.2)? as f32)), "darker" => Valeur::Couleur(melange(*c, [0.0; 3], self.place_nombre(a, "blend", 0.2)? as f32)), "to_rgb" => vecteur(c.map(f64::from)), "interpolate" => { let v = a.prend("other").unwrap_or(Valeur::Rien); let d = self.couleur(&v)?; Valeur::Couleur(melange(*c, d, self.place_nombre(a, "alpha", 0.5)? as f32)) } "invert" => Valeur::Couleur(c.map(|x| 1.0 - x)), _ => return match self.methode_couleur(*c, n, a)? { Some(v) => Ok(v), None => self.faute(format!("« {n} » n'existe pas pour une couleur.")) } }),
            Valeur::Complexe(x, y) if n == "conjugate" => return Ok(Valeur::Complexe(*x, -y)),
            Valeur::Ent(_) | Valeur::Reel(_) if n == "conjugate" => return Ok(o.clone()),
            // Un nombre sorti d'un tableau garde le « .round(3) » de numpy.
            Valeur::Ent(_) if n == "round" => { a.prend("decimals"); self.reste(n, a); return Ok(o.clone()); }
            Valeur::Reel(x) if n == "round" => { let d = match a.prend("decimals") { Some(d) => self.entier(&d)?, None => 0 }; self.reste(n, a); return Ok(Valeur::Reel(numpy::arrondi_juste(*x, d as i32))); }
            Valeur::Ent(k) if n == "bit_length" => return Ok(Valeur::Ent(i64::from(64 - k.unsigned_abs().leading_zeros()))),
            Valeur::Bool(b) if n == "bit_length" => return Ok(Valeur::Ent(i64::from(*b))),
            // « @x.setter » ajoute à une propriété la fonction qui l'écrit.
            Valeur::Descripteur(d) if let Descripteur::Propriete { lit, pose, .. } = &**d => { let f = python::du(self, a, "f")?; return Ok(Valeur::Descripteur(Rc::new(match n { "setter" => Descripteur::Propriete { lit: lit.clone(), pose: Some(f), garde: false }, "getter" => Descripteur::Propriete { lit: f, pose: pose.clone(), garde: false }, _ => Descripteur::Propriete { lit: lit.clone(), pose: pose.clone(), garde: false } }))); }
            Valeur::Reel(x) if n == "is_integer" => return Ok(Valeur::Bool(x.fract() == 0.0)),
            _ => {}
        }
        // Rouages : fonctions enveloppées par le moteur.
        match n {
            "__relie" => { let i = self.objet(&a.p[0])?; self.relie(i); return Ok(Valeur::Rien); }
            "__redessine" => { let i = self.objet(&a.p[0])?; let v = self.rappelle(o, Vec::new())?; let j = self.objet(&v)?; self.monde.devient(i, j); return Ok(Valeur::Rien); }
            "__glisse" => { let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); let d = self.point(o)?; self.monde.deplace(i, fois(d, dt)); return Ok(Valeur::Rien); }
            "__tourne" => { let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); let l = self.elements(o)?; let c = if matches!(l[1], Valeur::Rien) { self.monde.centre(i) } else { self.point(&l[1])? }; let v = self.nombre(&l[0])?; self.monde.tourne(i, v * dt, [0.0, 0.0, 1.0], c); return Ok(Valeur::Rien); }
            // La surface z = f(x, y), dans les unités d'un repère.
            "__nappe" => { let l = self.elements(o)?; let (u, v) = (a.p[0].clone(), a.p[1].clone()); let z = self.rappelle(&l[0], vec![u.clone(), v.clone()])?; let p = [self.nombre(&u)?, self.nombre(&v)?, self.nombre(&z)?]; let i = self.objet(&l[1])?; return Ok(vecteur(self.monde.c2p(i, p))); }
            "__shift_func" | "__scale_func" => { let l = self.elements(o)?; let p = self.point(&a.p[0])?; let q = if n == "__shift_func" { moins(p, self.point(&l[1])?) } else { fois(p, self.nombre(&l[1])?) }; return self.rappelle(&l[0], vec![vecteur(q)]); }
            "add_to_preamble" | "add_to_document" => { let l = std::mem::take(&mut a.p); for v in &l { if let Valeur::Texte(s) = v { self.retient_commandes(s); } } a.n.clear(); return Ok(o.clone()); }
            "copy" if matches!(o, Valeur::Module("TexTemplate")) => return Ok(o.clone()),
            "__pousse" => { let l = self.elements(o)?; let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); let v = self.nombre(&l[1])?; self.pousse(&l[0], i, v * dt, 1, l[2].vrai())?; return Ok(Valeur::Rien); }
            "__coule" => { let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); self.coule(i, o, dt)?; return Ok(Valeur::Rien); }
            "__borde" => { let (i, dt) = (self.objet(&a.p[0])?, self.nombre(&a.p[1])?); self.borde(i, o, dt)?; return Ok(Valeur::Rien); }
            "__suit" => { let l = self.elements(o)?; let (i, c) = (self.objet(&a.p[0])?, self.objet(&l[0])?); let p = plus(self.monde.centre(c), self.point(&l[1])?); self.monde.va(i, p); return Ok(Valeur::Rien); }
            "__decimal" => { let (i, t) = (self.objet(&a.p[0])?, a.p[1].clone()); let v = self.rappelle(o, vec![t])?; let x = self.nombre(&v)?; self.ecrit_nombre(i, x)?; return Ok(Valeur::Rien); }
            "__trace" => {
                let i = self.objet(&a.p[0])?;
                let v = self.rappelle(o, Vec::new())?;
                let q = self.point(&v)?;
                let mut l = (*self.monde.o(i).points).clone();
                let p = l.last().copied().unwrap_or(q);
                let d = self.monde.o(i).valeur;
                // Comme chez Manim, une trace qui s'efface continue de s'effacer quand le point s'arrête.
                if l.is_empty() { l = vec![q; 4]; } else if distance(p, q) > 1e-6 { l.extend(geo::segment(p, q)); } else if d > 0.0 && l.len() > 4 { l.drain(..4); }
                if d > 0.0 { let garde = (d * 60.0) as usize * 4; if l.len() > garde { l.drain(..l.len() - garde); } }
                let sens = geo::moins(q, l[0]);
                let o = self.monde.m(i);
                o.points = Rc::new(l);
                // L'opacité change de la queue vers la tête de la trace.
                if let Some(g) = &mut o.style.degrade && g.part_trait != [1.0; 2] { let n = sens[0].abs().max(sens[1].abs()).max(1e-9); g.sens = [sens[0] / n, sens[1] / n]; }
                return Ok(Valeur::Rien);
            }
            "__polaire" => { let t = self.nombre(&a.p[0])?; let v = self.rappelle(o, vec![Valeur::Reel(t)])?; let r = self.nombre(&v)?; return Ok(vecteur([r * t.cos(), r * t.sin(), 0.0])); }
            "__complexe" => {
                // Point seul, ou (x, y, z, t) d'une homotopie.
                let p = if a.p.len() == 1 { self.point(&a.p[0])? } else { [self.nombre(&a.p[0])?, self.nombre(&a.p[1])?, self.nombre(&a.p[2])?] };
                let mut l = vec![Valeur::Complexe(p[0], p[1])];
                if a.p.len() > 1 { l.push(a.p[3].clone()); }
                let v = self.rappelle(o, l)?;
                let q = if let Some(x) = v.nombre() { [x, 0.0, 0.0] } else { self.point(&v)? };
                return Ok(vecteur([q[0], q[1], p[2]]));
            }
            _ => {}
        }
        self.faute(format!("« {n} » n'existe pas pour {}.", o.genre()))
    }
}
