//! Le reste des méthodes et des propriétés de Manim : courbes une à une, pointes, valeurs de style, morceaux
//! d'un graphe, d'une table ou d'un univers. Les plus courantes sont dans `methodes.rs`.
use super::formes::{BAS, DEVANT, DROITE, GAUCHE, HAUT};
use super::outils::{grille, grille3};
use crate::couleurs::melange;
use crate::langage::compile::B;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::valeurs::{Valeur, dico, liste, texte, tuple, vecteur};
use crate::scene::geometrie::{self as geo, O, P3, distance, fois, moins, norme, plus, unitaire};
use crate::scene::objet::{CADRE, Donnees, Id};
use std::f64::consts::TAU;
use std::rc::Rc;

pub const METHODES: &[&str] = &["insert", "get_time_based_updaters", "get_family_updaters", "match_updaters", "apply_to_family", "apply_function_to_submobject_positions", "repeat", "repeat_submobject", "add_n_more_submobjects", "apply_points_function_about_point", "is_off_screen", "stretch_about_point", "scale_to_fit_depth", "stretch_to_fit_depth", "match_depth", "match_dim_size",
    "add_background_rectangle_to_family_members_with_points", "set_submobject_colors_by_radial_gradient", "to_original_color", "reduce_across_dimension", "nonempty_submobjects", "get_merged_array", "get_points_defining_boundary", "get_extremum_along_dim", "length_over_dim", "get_pieces", "get_z_index_reference_point", "has_points", "has_no_points", "align_data", "null_point_align", "push_self_into_submobjects", "interpolate", "interpolate_color",
    "set_cap_style", "set_joint_type", "get_style", "get_fill_rgbas", "get_fill_colors", "get_fill_opacities", "get_stroke_rgbas", "get_stroke_colors", "get_stroke_opacities", "rotate_sheen_direction", "get_sheen_direction", "get_sheen_factor", "get_gradient_start_and_end_points",
    "set_anchors_and_handles", "add_cubic_bezier_curve", "add_cubic_bezier_curves", "has_new_path_started", "get_last_point", "is_closed", "change_anchor_mode", "add_subpath", "consider_points_equals", "get_cubic_bezier_tuples", "get_cubic_bezier_tuples_from_points", "get_subpaths", "get_nth_curve_points", "get_nth_curve_function", "get_nth_curve_length", "get_nth_curve_function_with_length", "get_num_curves", "get_curve_functions", "get_curve_functions_with_lengths", "get_anchors_and_handles", "get_start_anchors", "get_end_anchors", "get_arc_length", "align_points", "force_direction",
    "create_tip", "get_unpositioned_tip", "position_tip", "reset_endpoints_based_on_tip", "asign_tip_attr", "assign_tip_attr", "has_start_tip", "pop_tips", "get_default_tip_length", "get_first_handle", "get_last_handle", "move_arc_center_to", "set_path_arc", "set_points_by_ends", "get_normal_vector", "reset_normal_vector",
    "add_background_to_entries", "set_opacity_by_tex", "sort_alphabetically", "set_color_by_text", "creation_anim", "shift_brace", "change_brace_label", "get_all_submobjects", "add_key_value_pair", "add_vertices", "remove_vertices", "add_edges", "remove_edges",
    "add_title", "add_label", "complete_p_list", "get_division_along_dimension", "get_horizontal_division", "get_vertical_division", "get_subdivision_braces_and_labels", "get_side_braces_and_labels", "get_top_braces_and_labels", "get_bottom_braces_and_labels", "add_braces_and_labels", "get_vertex_groups", "get_lines", "update_path", "set_resampling_algorithm", "get_pixel_array", "fit_to_coordinate_system", "nudge_submobjects", "get_colored_background_image", "set_direction", "add_bases", "set_start_and_end_attrs", "pointify", "generate_points",
    "point_to_polar", "pt2pr", "get_z_axis", "plot_surface", "get_vertical_lines_to_graph", "get_default_coordinate_values", "get_coordinate_labels", "rotate_about_zero", "rotate_about_number", "add_ticks", "get_tick", "get_tick_marks", "get_tick_range", "get_number_mobjects",
    "__add__", "__iadd__", "__sub__", "__isub__", "__len__", "__getitem__", "__contains__"];
/// Réglages d'une construction que l'on peut relire ensuite : `ligne.buff`, `cadre.corner_radius`.
const RELUS: &[(&str, &[&str])] = &[("Line", &["buff", "path_arc"]), ("Arrow", &["buff", "path_arc"]), ("DashedLine", &["buff", "dash_length", "dashed_ratio"]), ("SurroundingRectangle", &["buff", "corner_radius"]), ("AnnularSector", &["inner_radius", "outer_radius"]), ("Surface", &["u_range", "v_range", "resolution"]), ("Graph", &["layout_scale"])];
const PAR_DEFAUT: &[(&str, &str, f64)] = &[("Line", "buff", 0.0), ("Line", "path_arc", 0.0), ("Arrow", "buff", 0.25), ("Arrow", "path_arc", 0.0), ("Vector", "buff", 0.0), ("DashedLine", "buff", 0.0), ("DashedLine", "dash_length", 0.05), ("DashedLine", "dashed_ratio", 0.5), ("SurroundingRectangle", "buff", 0.1), ("SurroundingRectangle", "corner_radius", 0.0), ("AnnularSector", "inner_radius", 1.0), ("AnnularSector", "outer_radius", 2.0), ("StreamLines", "flow_speed", 1.0)];

fn reel(x: f64) -> Option<Valeur> { Some(Valeur::Reel(x)) }
fn cubique(c: &[P3]) -> Valeur { super::outils::courbe(c) }
fn courbes(l: &[P3]) -> Vec<&[P3]> { geo::sous_chemins(l).into_iter().flat_map(|s| l[s].chunks_exact(4).collect::<Vec<_>>()).collect() }
/// Sens de parcours : positif dans le sens des aiguilles d'une montre.
fn aiguilles(l: &[P3]) -> bool { let p: Vec<P3> = l.chunks_exact(4).map(|c| c[0]).collect(); (0..p.len()).map(|i| { let q = p[(i + 1) % p.len()]; (q[0] - p[i][0]) * (q[1] + p[i][1]) }).sum::<f64>() > 0.0 }
fn moyenne(l: &[P3]) -> P3 { fois(l.iter().fold(O, |s, p| plus(s, *p)), 1.0 / l.len().max(1) as f64) }

impl Machine {
    /// Réglages à retenir avant que la construction ne les consomme.
    pub fn a_relire(&self, n: &str, a: &Args) -> Vec<(Rc<str>, Valeur)> {
        let mut r = Vec::new();
        if !a.n.is_empty() && let Some((_, l)) = RELUS.iter().find(|x| x.0 == n) { for (k, v) in &a.n { if l.contains(&&**k) { r.push((k.clone(), v.clone())); } } }
        if n == "Surface" && let Some(f) = a.p.first().or_else(|| a.n.iter().find(|x| &*x.0 == "func").map(|x| &x.1)) { r.push(("func".into(), f.clone())); }
        if n == "Angle" && a.p.len() > 1 { r.push(("_cotes".into(), tuple(a.p[..2].to_vec()))); }
        r
    }
    fn part_droite(&self, i: Id) -> Option<Id> { self.monde.traces(i).first().copied() }
    fn teintes_de(&self, i: Id, bord: bool) -> Vec<[f64; 4]> {
        let s = self.part_droite(i).map_or(self.monde.o(i).style, |j| self.monde.o(j).style);
        let (c, o) = if bord { (s.trait_, s.opacite) } else { (s.fond, s.opacite_fond) };
        let f = |c: crate::couleurs::Couleur, k: f64| [c[0].into(), c[1].into(), c[2].into(), o * k];
        match s.degrade { Some(d) => { let p = if bord { d.part_trait } else { d.part }; vec![f(c, p[0]), f(if bord { d.trait2 } else { d.fond2 }, p[1])] } None => vec![f(c, 1.0)] }
    }
    fn textes_libres(&mut self, a: &mut Args) -> Res<Vec<Rc<str>>> { std::mem::take(&mut a.p).iter().map(|v| self.chaine(v)).collect() }
    fn enfants(&self, i: Id) -> Vec<Id> { self.monde.o(i).enfants.clone() }
    fn ajoute_points(&mut self, i: Id, l: &[P3]) { let mut p = (*self.monde.o(i).points).clone(); if p.len() % 4 == 1 { p.pop(); } p.extend_from_slice(l); self.monde.m(i).points = Rc::new(p); }
    fn points_de(&mut self, v: &Valeur) -> Res<Vec<P3>> { self.elements(v)?.iter().map(|p| self.point(p)).collect() }
    fn dictionnaire(&self, i: Id, n: &str) -> Vec<(Valeur, Valeur)> { match self.attr(i, n) { Some(Valeur::Dict(d)) => d.borrow().paires(), _ => Vec::new() } }

    pub fn methode_plus(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let moi = Valeur::Objet(i);
        let axe = |v: Option<Valeur>| v.and_then(|v| v.nombre()).map_or(0, |x| (x as usize).min(2));
        Ok(Some(match n {
            /* ---------- groupes et famille ---------- */
            "insert" => { let k = a.prend("index").unwrap_or(Valeur::Ent(0)); let k = self.entier(&k)?; let o = self.arg_objet(a, "mobject")?; let mut e = self.enfants(i); let n = e.len() as i64; e.insert((if k < 0 { k + n } else { k }).clamp(0, n) as usize, o); self.monde.m(i).enfants = e; moi }
            "get_time_based_updaters" => liste(self.monde.o(i).suiveurs.iter().filter(|x| x.1).map(|x| x.0.clone()).collect()),
            "get_family_updaters" => liste(self.monde.famille(i).into_iter().flat_map(|j| self.monde.o(j).suiveurs.iter().map(|x| x.0.clone()).collect::<Vec<_>>()).collect()),
            "match_updaters" => { let o = self.arg_objet(a, "mobject")?; self.monde.m(i).suiveurs = self.monde.o(o).suiveurs.clone(); moi }
            "apply_to_family" => { let f = a.prend("func").unwrap_or(Valeur::Rien); for j in self.monde.traces(i) { self.rappelle(&f, vec![Valeur::Objet(j)])?; } moi }
            "apply_function_to_submobject_positions" => { let f = a.prend("function").unwrap_or(Valeur::Rien); for j in self.enfants(i) { let c = self.monde.centre(j); let v = self.rappelle(&f, vec![vecteur(c)])?; let p = self.point(&v)?; self.monde.va(j, p); } moi }
            "repeat" => { let v = a.prend("times").unwrap_or(Valeur::Ent(1)); let k = self.compte(&v, 200)?; for j in self.monde.traces(i) { let l = self.monde.o(j).points.repeat(k); self.monde.m(j).points = Rc::new(l); } moi }
            "repeat_submobject" => { let o = self.arg_objet(a, "submob")?; Valeur::Objet(self.monde.copie(o)) }
            "add_n_more_submobjects" => { let v = a.prend("n").unwrap_or(Valeur::Ent(0)); let k = self.compte(&v, 5000)?; let e = self.enfants(i); let mut r = Vec::new(); let total = e.len() + k; if e.is_empty() { for _ in 0..k { let o = self.vierge("VMobject", Vec::new()); r.push(self.monde.ajoute(o)); } } else { let mut vu = usize::MAX; for t in 0..total { let j = t * e.len() / total; if j == vu { let c = self.monde.copie(e[j]); self.monde.styles(c, |s| { s.opacite = 0.0; s.opacite_fond = 0.0; }); r.push(c); } else { r.push(e[j]); vu = j; } } } self.monde.m(i).enfants = r; moi }
            "nonempty_submobjects" => { let l = self.enfants(i).into_iter().filter(|j| !self.monde.traces(*j).is_empty()).map(Valeur::Objet).collect(); liste(l) }
            "push_self_into_submobjects" => { let mut o = self.vierge("VMobject", (*self.monde.o(i).points).clone()); o.style = self.monde.o(i).style; let j = self.monde.ajoute(o); self.monde.m(i).points = Rc::default(); self.monde.m(i).enfants.insert(0, j); moi }
            "get_pieces" => { let v = a.prend("n_pieces").unwrap_or(Valeur::Ent(1)); let k = self.compte(&v, 5000)?.max(1); let mut l = Vec::new(); for t in 0..k { let c = self.monde.copie(i); let p = geo::portion(&self.monde.o(c).points, t as f64 / k as f64, (t + 1) as f64 / k as f64); self.monde.m(c).points = Rc::new(p); l.push(c); } Valeur::Objet(self.groupe(l)) }
            "get_all_submobjects" => { let l = self.dictionnaire(i, "submob_dict").into_iter().map(|x| x.1).collect(); liste(l) }
            "add_key_value_pair" => { let (k, v) = (a.prend("key").unwrap_or(Valeur::Rien), self.arg_objet(a, "value")?); let mut d = self.dictionnaire(i, "submob_dict"); d.push((k, Valeur::Objet(v))); self.pose_attribut_de(i, "submob_dict", dico(d)); self.monde.m(i).enfants.push(v); Valeur::Rien }
            "__len__" => Valeur::Ent(self.monde.o(i).enfants.len() as i64 + i64::from(!self.monde.o(i).points.is_empty() && self.monde.o(i).enfants.is_empty())),
            "__getitem__" => { let k = a.prend("value").unwrap_or(Valeur::Rien); self.indice(&moi, &k)? }
            "__contains__" => { let v = a.prend("item").unwrap_or(Valeur::Rien); let dedans = match &v { Valeur::Objet(j) => self.enfants(i).contains(j), v => self.dictionnaire(i, "submob_dict").iter().any(|x| x.0.egal(v)) }; Valeur::Bool(dedans) }
            "__add__" | "__iadd__" | "__sub__" | "__isub__" => { let v = a.prend("vmobject").unwrap_or(Valeur::Rien); self.opere(if n.contains("add") { B::Plus } else { B::Moins }, &moi, &v, n.starts_with("__i"))? }

            /* ---------- mesurer, étirer ---------- */
            "is_off_screen" => { let (c, d) = (self.monde.centre(CADRE), self.monde.taille(CADRE)); Valeur::Bool(self.monde.boite(i).is_none_or(|(p, q)| (0..2).any(|k| p[k] > c[k] + d[k] / 2.0 || q[k] < c[k] - d[k] / 2.0))) }
            "stretch_about_point" => { let f = self.place_nombre(a, "factor", 1.0)?; let k = axe(a.prend("dim")); let p = self.place_point(a, "point", O)?; let mut s = [1.0; 3]; s[k] = f; self.monde.echelle(i, s, p); moi }
            "scale_to_fit_depth" | "stretch_to_fit_depth" | "match_depth" => { let v = a.prend("depth").or_else(|| a.nomme("mobject")).unwrap_or(Valeur::Rien); let l = if let Valeur::Objet(o) = v { self.monde.taille(o)[2] } else { self.nombre(&v)? }; self.taille_selon(i, 2, l, n.starts_with("stretch") || a.nomme("stretch").is_some_and(|v| v.vrai())); moi }
            "match_dim_size" => { let o = self.arg_objet(a, "mobject")?; let k = axe(a.prend("dim")); let seul = a.nomme("stretch").is_some_and(|v| v.vrai()); let l = self.monde.taille(o)[k]; self.taille_selon(i, k, l, seul); moi }
            "length_over_dim" => { let k = axe(a.prend("dim")); return Ok(reel(self.monde.taille(i)[k])); }
            "reduce_across_dimension" => { let f = a.prend("reduce_func").unwrap_or(Valeur::Rien); let k = axe(a.prend("dim")); let l: Vec<f64> = self.monde.traces(i).into_iter().flat_map(|j| self.monde.o(j).points.iter().map(|p| p[k]).collect::<Vec<_>>()).collect(); if l.is_empty() { return Ok(reel(0.0)); } self.rappelle(&f, vec![vecteur(l)])? }
            "get_extremum_along_dim" => { let v = a.prend("points"); let k = axe(a.prend("dim")); let cle = self.place_nombre(a, "key", 0.0)?; let (p, q) = match v { Some(v) if !matches!(v, Valeur::Rien) => { let l = self.points_de(&v)?; l.iter().fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(p, q), x| (std::array::from_fn(|k| p[k].min(x[k])), std::array::from_fn(|k| q[k].max(x[k])))) } _ => self.monde.boite(i).unwrap_or((O, O)) }; return Ok(reel(if cle < 0.0 { p[k] } else if cle == 0.0 { (p[k] + q[k]) / 2.0 } else { q[k] })); }
            "get_merged_array" | "get_points_defining_boundary" => { a.p.clear(); let l: Vec<P3> = self.monde.traces(i).into_iter().flat_map(|j| (*self.monde.o(j).points).clone()).collect(); grille3(&l) }
            "get_z_index_reference_point" => vecteur(self.monde.centre(i)),
            "has_points" => Valeur::Bool(!self.monde.o(i).points.is_empty()),
            "has_no_points" => Valeur::Bool(self.monde.o(i).points.is_empty()),
            "apply_points_function_about_point" => {
                let f = a.prend("func").unwrap_or(Valeur::Rien);
                let p = match (a.prend("about_point"), a.prend("about_edge")) { (Some(v), _) if !matches!(v, Valeur::Rien) => self.point(&v)?, (_, Some(v)) if !matches!(v, Valeur::Rien) => { let d = self.point(&v)?; self.monde.critique(i, d) } _ => self.monde.centre(i) };
                for j in self.monde.traces(i) { let l: Vec<P3> = self.monde.o(j).points.iter().map(|q| moins(*q, p)).collect(); let v = self.rappelle(&f, vec![grille3(&l)])?; let l = self.points_de(&v)?.into_iter().map(|q| plus(q, p)).collect(); self.monde.m(j).points = Rc::new(l); }
                moi
            }

            /* ---------- styles ---------- */
            "set_cap_style" => { let v = a.prend("cap_style").unwrap_or(Valeur::Rien); let b = self.forme_bout(&v)?; self.monde.styles(i, |s| s.bouts = b); moi }
            "set_joint_type" => { let v = a.prend("joint_type").unwrap_or(Valeur::Rien); let b = self.forme_coin(&v)?; self.monde.styles(i, |s| s.coins = b); moi }
            "get_style" => { a.prend("simple"); let s = self.monde.o(i).style; dico([("fill_opacity", Valeur::Reel(s.opacite_fond)), ("stroke_opacity", Valeur::Reel(s.opacite)), ("stroke_width", Valeur::Reel(s.epaisseur)), ("fill_color", Valeur::Couleur(s.fond)), ("stroke_color", Valeur::Couleur(s.trait_))].map(|(k, v)| (texte(k), v)).to_vec()) }
            "get_fill_rgbas" | "get_stroke_rgbas" => grille(&self.teintes_de(i, n.contains("stroke")).iter().map(|x| x.to_vec()).collect::<Vec<_>>()),
            "get_fill_colors" | "get_stroke_colors" => liste(self.teintes_de(i, n.contains("stroke")).iter().map(|x| Valeur::Couleur([x[0] as f32, x[1] as f32, x[2] as f32])).collect()),
            "get_fill_opacities" | "get_stroke_opacities" => vecteur(self.teintes_de(i, n.contains("stroke")).iter().map(|x| x[3]).collect::<Vec<_>>()),
            "rotate_sheen_direction" => { let t = self.place_nombre(a, "angle", 0.0)?; let u = self.place_point(a, "axis", DEVANT)?; self.monde.styles(i, |s| s.tourne(t, u)); moi }
            "get_sheen_direction" => vecteur(self.monde.o(i).style.degrade.map_or([-1.0, 1.0, 0.0], |d| [d.sens[0], d.sens[1], 0.0])),
            "get_sheen_factor" => return Ok(reel(self.reflet(i))),
            "get_gradient_start_and_end_points" => { let d = self.monde.o(i).style.degrade.map_or([-1.0, 1.0], |d| d.sens); let (c, t) = (self.monde.centre(i), self.monde.taille(i)); let v = [d[0] * t[0] / 2.0, d[1] * t[1] / 2.0, 0.0]; tuple(vec![vecteur(moins(c, v)), vecteur(plus(c, v))]) }
            "to_original_color" => moi,
            "set_submobject_colors_by_radial_gradient" => {
                let c = match a.prend("center") { Some(v) if !matches!(v, Valeur::Rien) => self.point(&v)?, _ => self.monde.centre(i) };
                let r = self.place_nombre(a, "radius", 1.0)?.max(1e-9);
                let (x, y) = (a.prend("inner_color"), a.prend("outer_color"));
                let x = match x { Some(v) => self.couleur(&v)?, None => self.encre() };
                let y = match y { Some(v) => self.couleur(&v)?, None => self.fond };
                for j in self.monde.traces(i) { let t = (distance(self.monde.centre(j), c) / r).min(1.0); self.colorie(j, &[melange(x, y, t as f32)], true, true); }
                moi
            }
            "add_background_rectangle_to_family_members_with_points" => { let l = self.monde.traces(i); for j in l { let b = Args { p: a.p.clone(), n: a.n.clone() }; self.methode_moteur(j, "add_background_rectangle", b)?; } a.p.clear(); a.n.clear(); moi }
            "interpolate" | "interpolate_color" => {
                let (x, y) = (self.arg_objet(a, "mobject1")?, self.arg_objet(a, "mobject2")?);
                let t = self.place_nombre(a, "alpha", 0.0)?;
                let chemin = a.prend("path_func").filter(|v| !matches!(v, Valeur::Rien));
                if self.monde.o(i).classe == "ValueTracker" { self.monde.m(i).valeur = geo::mele(self.monde.o(x).valeur, self.monde.o(y).valeur, t); return Ok(Some(moi)); }
                let (l, r, s) = (self.monde.famille(i), self.monde.famille(x), self.monde.famille(y));
                for ((j, p), q) in l.into_iter().zip(r).zip(s) {
                    let (p, q) = (self.monde.o(p), self.monde.o(q));
                    let (u, v) = (p.style, q.style);
                    if n == "interpolate" {
                        let (b, c) = geo::aligne(&p.points, &q.points, false);
                        let m = match &chemin { Some(f) => { let v = self.rappelle(f, vec![grille3(&b), grille3(&c), Valeur::Reel(t)])?; self.points_de(&v)? } None => b.iter().zip(&c).map(|(b, c)| geo::entre(*b, *c, t)).collect() };
                        self.monde.m(j).points = Rc::new(m);
                    }
                    let k = t as f32;
                    let s = &mut self.monde.m(j).style;
                    (s.trait_, s.fond) = (melange(u.trait_, v.trait_, k), melange(u.fond, v.fond, k));
                    (s.opacite, s.opacite_fond, s.epaisseur) = (geo::mele(u.opacite, v.opacite, t), geo::mele(u.opacite_fond, v.opacite_fond, t), geo::mele(u.epaisseur, v.epaisseur, t));
                }
                moi
            }

            /* ---------- courbes une à une ---------- */
            "set_anchors_and_handles" => { let mut l = Vec::new(); for k in ["anchors1", "handles1", "handles2", "anchors2"] { let v = a.prend(k).unwrap_or(Valeur::Rien); l.push(self.points_de(&v)?); } if l.iter().any(|x| x.len() != l[0].len()) { return self.faute("Il faut autant de points dans chacune des quatre listes."); } let p = (0..l[0].len()).flat_map(|k| [l[0][k], l[1][k], l[2][k], l[3][k]]).collect(); self.monde.m(i).points = Rc::new(p); moi }
            "add_cubic_bezier_curve" => { let mut l = [O; 4]; for (p, k) in l.iter_mut().zip(["anchor1", "handle1", "handle2", "anchor2"]) { *p = self.place_point(a, k, O)?; } self.ajoute_points(i, &l); Valeur::Rien }
            "add_cubic_bezier_curves" | "add_subpath" => { let v = a.prend("points").or_else(|| a.nomme("curves")).unwrap_or(Valeur::Rien); let l = self.points_de(&v)?; if l.len() % 4 != 0 { return self.faute("Un tracé compte quatre points par courbe : départ, deux poignées, arrivée."); } self.ajoute_points(i, &l); moi }
            "has_new_path_started" => Valeur::Bool(self.monde.o(i).points.len() % 4 == 1),
            "get_last_point" => match self.monde.o(i).points.last() { Some(p) => vecteur(*p), None => return self.faute("Ce tracé est vide.") },
            "is_closed" => { let l = &self.monde.o(i).points; Valeur::Bool(l.len() > 1 && distance(l[0], l[l.len() - 1]) < 1e-6) }
            "change_anchor_mode" => { let v = a.prend("mode").unwrap_or(Valeur::Rien); let m = self.chaine(&v)?; if !matches!(&*m, "smooth" | "jagged") { return self.faute("« change_anchor_mode » attend « smooth » ou « jagged »."); } self.methode_moteur(i, if &*m == "smooth" { "make_smooth" } else { "make_jagged" }, Args::default())?; moi }
            "consider_points_equals" => { let (p, q) = (self.place_point(a, "p0", O)?, self.place_point(a, "p1", O)?); Valeur::Bool(distance(p, q) < 1e-6) }
            "get_cubic_bezier_tuples" => { let l = self.monde.o(i).points.clone(); liste(courbes(&l).into_iter().map(grille3).collect()) }
            "get_cubic_bezier_tuples_from_points" => { let v = a.prend("points").unwrap_or(Valeur::Rien); let l = self.points_de(&v)?; liste(l.chunks_exact(4).map(grille3).collect()) }
            "get_subpaths" => { let l = self.monde.o(i).points.clone(); liste(geo::sous_chemins(&l).into_iter().map(|s| grille3(&l[s])).collect()) }
            "get_num_curves" => { let l = self.monde.o(i).points.clone(); Valeur::Ent(courbes(&l).len() as i64) }
            "get_nth_curve_points" | "get_nth_curve_function" | "get_nth_curve_length" | "get_nth_curve_function_with_length" => {
                let v = a.prend("n").unwrap_or(Valeur::Ent(0));
                a.nomme("sample_points");
                let l = self.monde.o(i).points.clone();
                let c = courbes(&l);
                let c = c[self.rang(&v, c.len())?];
                match n { "get_nth_curve_points" => grille3(c), "get_nth_curve_function" => cubique(c), "get_nth_curve_length" => return Ok(reel(geo::longueur(c))), _ => tuple(vec![cubique(c), Valeur::Reel(geo::longueur(c))]) }
            }
            "get_curve_functions" | "get_curve_functions_with_lengths" => { a.nomme("sample_points"); let l = self.monde.o(i).points.clone(); let longs = n.ends_with("lengths"); liste(courbes(&l).into_iter().map(|c| if longs { tuple(vec![cubique(c), Valeur::Reel(geo::longueur(c))]) } else { cubique(c) }).collect()) }
            "get_anchors_and_handles" => { let l = self.monde.o(i).points.clone(); liste((0..4).map(|k| grille3(&courbes(&l).iter().map(|c| c[k]).collect::<Vec<_>>())).collect()) }
            "get_start_anchors" | "get_end_anchors" => { let l = self.monde.o(i).points.clone(); let k = if n == "get_start_anchors" { 0 } else { 3 }; grille3(&courbes(&l).iter().map(|c| c[k]).collect::<Vec<_>>()) }
            "get_arc_length" => { a.prend("sample_points_per_curve"); return Ok(reel(geo::longueur(&self.monde.o(i).points))); }
            "align_points" | "align_data" => { let o = self.arg_objet(a, "vmobject")?; a.prend("skip_point_alignment"); let (l, r) = if n == "align_points" { (vec![i], vec![o]) } else { (self.monde.famille(i), self.monde.famille(o)) }; for (x, y) in l.into_iter().zip(r) { let (p, q) = geo::aligne(&self.monde.o(x).points, &self.monde.o(y).points, false); self.monde.m(x).points = Rc::new(p); self.monde.m(y).points = Rc::new(q); } moi }
            "null_point_align" => moi,
            "force_direction" => { let v = a.prend("target_direction").unwrap_or(Valeur::Rien); let veut = &*self.chaine(&v)? == "CW"; let l = self.monde.o(i).points.clone(); if aiguilles(&l) != veut { let mut l = (*l).clone(); l.reverse(); self.monde.m(i).points = Rc::new(l); } moi }

            /* ---------- pointes, segments, arcs ---------- */
            "create_tip" | "get_unpositioned_tip" => {
                let l = self.arg_nombre(a, "tip_length", 0.35)?;
                let forme = self.forme_pointe(a)?;
                a.nomme("tip_width");
                let debut = self.arg_vrai(a, "at_start", false);
                let c = self.monde.copie(i);
                self.met_pointe_de(c, l, debut, &forme);
                let Some(t) = self.enfants(c).into_iter().rev().find(|j| self.monde.o(*j).classe == "ArrowTip") else { return self.faute("Cet objet n'a pas de bout où poser une pointe.") };
                if n != "create_tip" { self.monde.va(t, O); }
                Valeur::Objet(t)
            }
            "position_tip" => {
                let t = self.arg_objet(a, "tip")?;
                let debut = a.prend("at_start").is_some_and(|v| v.vrai());
                let (p, u) = self.sur(i, if debut { 0.0 } else { 1.0 }).unwrap_or((O, DROITE));
                let l = self.monde.o(t).points.clone();
                let ici = geo::angle_de(moins(l[0], moyenne(&l)));
                self.monde.tourne(t, geo::angle_de(if debut { fois(u, -1.0) } else { u }) - ici, DEVANT, l[0]);
                self.monde.deplace(t, moins(p, l[0]));
                Valeur::Objet(t)
            }
            "reset_endpoints_based_on_tip" | "reset_normal_vector" | "generate_points" | "set_start_and_end_attrs" => { *a = Args::default(); moi }
            "asign_tip_attr" | "assign_tip_attr" => { let t = self.arg_objet(a, "tip")?; a.prend("at_start"); if !self.enfants(i).contains(&t) { self.monde.m(i).enfants.push(t); } moi }
            "has_start_tip" => { let p = self.extremites(i).0; Valeur::Bool(self.enfants(i).iter().any(|j| self.monde.o(*j).classe == "ArrowTip" && self.monde.o(*j).points.first().is_some_and(|q| distance(*q, p) < 1e-6))) }
            "pop_tips" => { let (p, q) = self.extremites(i); let l: Vec<Id> = self.enfants(i).into_iter().filter(|j| self.monde.o(*j).classe == "ArrowTip").collect(); let e = self.enfants(i).into_iter().filter(|j| !l.contains(j)).collect(); self.monde.m(i).enfants = e; if self.monde.o(i).points.len() == 4 { self.monde.m(i).points = Rc::new(geo::segment(p, q).to_vec()); } Valeur::Objet(self.groupe(l)) }
            "get_default_tip_length" => return Ok(reel(0.35)),
            "get_first_handle" | "get_last_handle" => { let l = &self.monde.o(i).points; if l.len() < 4 { return self.faute("Ce tracé est vide."); } vecteur(l[if n == "get_first_handle" { 1 } else { l.len() - 2 }]) }
            "move_arc_center_to" => { let p = self.place_point(a, "point", O)?; let c = self.methode_moteur(i, "get_arc_center", Args::default())?; let c = self.point(&c)?; self.monde.deplace(i, moins(p, c)); moi }
            "set_path_arc" | "set_points_by_ends" => {
                let (p, q) = if n == "set_path_arc" { self.extremites(i) } else { (self.place_point(a, "start", O)?, self.place_point(a, "end", O)?) };
                let m = if n == "set_path_arc" { 0.0 } else { self.place_nombre(a, "buff", 0.0)? };
                let t = self.place_nombre(a, "path_arc", 0.0)?;
                let u = fois(unitaire(moins(q, p)), m);
                let (p, q) = (plus(p, u), moins(q, u));
                let l = if t.abs() > 1e-9 { super::formes::arc_entre(p, q, t) } else { geo::segment(p, q).to_vec() };
                let pointes = self.enfants(i).iter().any(|j| self.monde.o(*j).classe == "ArrowTip");
                if pointes && t.abs() < 1e-9 { self.pose_bouts(i, p, q); } else { self.monde.m(i).points = Rc::new(l); if pointes { let e = self.enfants(i).into_iter().filter(|j| self.monde.o(*j).classe != "ArrowTip").collect(); self.monde.m(i).enfants = e; self.met_pointe_de(i, 0.35, false, ""); } }
                self.pose_attribut_de(i, "path_arc", Valeur::Reel(t));
                moi
            }
            "get_normal_vector" => vecteur(DEVANT),
            "get_vertex_groups" => { let l = self.monde.o(i).points.clone(); liste(geo::sous_chemins(&l).into_iter().map(|s| grille3(&l[s].chunks_exact(4).map(|c| c[0]).collect::<Vec<_>>())).collect()) }
            "get_lines" => match self.attr(i, "_cotes") { Some(v) => { let l = self.elements(&v)?; let l = l.iter().map(|v| self.objet(v)).collect::<Res<Vec<_>>>()?; Valeur::Objet(self.groupe(l)) } None => return self.faute("Cet objet n'est pas un angle.") },

            /* ---------- textes et tables ---------- */
            "add_background_to_entries" => { let c = a.prend("color").unwrap_or(Valeur::Couleur(self.fond)); for j in { let g = self.enfants(i)[0]; self.enfants(g) } { let b = Args { p: Vec::new(), n: vec![("color".into(), c.clone())] }; self.methode_moteur(j, "add_background_rectangle", b)?; } moi }
            "set_opacity_by_tex" => {
                let t = a.prend("tex").unwrap_or(Valeur::Rien);
                let t = self.chaine(&t)?;
                let k = self.place_nombre(a, "opacity", 0.5)?;
                if let Some(v) = a.prend("remaining_opacity").filter(|v| !matches!(v, Valeur::Rien)) { let x = self.nombre(&v)?; self.methode_moteur(i, "set_opacity", Args::place(vec![Valeur::Reel(x)]))?; }
                let v = self.methode_moteur(i, "get_parts_by_tex", Args::place(vec![Valeur::Texte(t)]))?;
                let g = self.objet(&v)?;
                self.methode_moteur(g, "set_opacity", Args::place(vec![Valeur::Reel(k)]))?;
                moi
            }
            "sort_alphabetically" => { let mut l = self.enfants(i); l.sort_by_key(|j| self.monde.o(*j).tex.clone()); self.monde.m(i).enfants = l; moi }
            "set_color_by_text" => { let (t, c) = (a.prend("text").unwrap_or(Valeur::Rien), a.prend("color").unwrap_or(Valeur::Rien)); let (t, c) = (self.chaine(&t)?, self.couleur(&c)?); let tout = self.monde.o(i).tex.clone().unwrap_or_default(); self.teinte_mot(i, &tout, &t, c); moi }
            "creation_anim" => {
                let (Some(b), Some(e)) = (self.attr(i, "brace"), self.attr(i, "label")) else { return self.faute("Cet objet n'est pas une accolade avec étiquette.") };
                let (x, y) = (a.prend("label_anim").unwrap_or(Valeur::Interne("FadeIn".into())), a.prend("brace_anim").unwrap_or(Valeur::Interne("GrowFromCenter".into())));
                let l = vec![self.rappelle(&y, vec![b])?, self.rappelle(&x, vec![e])?];
                self.interne(&"AnimationGroup".into(), &mut Args { p: l, n: std::mem::take(&mut a.n) })?
            }
            "shift_brace" | "change_brace_label" => {
                let (Some(Valeur::Objet(b)), Some(Valeur::Objet(e))) = (self.attr(i, "brace"), self.attr(i, "label")) else { return self.faute("Cet objet n'est pas une accolade avec étiquette.") };
                let v = a.prend("obj").unwrap_or(Valeur::Rien);
                let v = if let Valeur::Liste(_) = v { let l = self.elements(&v)?; let l = l.iter().map(|v| self.objet(v)).collect::<Res<Vec<_>>>()?; Valeur::Objet(self.groupe(l)) } else { v };
                let d = self.attr(b, "_direction").unwrap_or_else(|| vecteur(BAS));
                let k = self.interne(&"Brace".into(), &mut Args { p: vec![v], n: vec![("direction".into(), d)] })?;
                let k = self.objet(&k)?;
                self.monde.devient(b, k);
                let l = self.textes_libres(a)?;
                if !l.is_empty() { let f = self.formule(&l, 48.0, false)?; self.monde.devient(e, f); }
                self.au_bout(b, e, 0.1)?;
                moi
            }

            /* ---------- graphes ---------- */
            "add_vertices" | "remove_vertices" | "add_edges" | "remove_edges" => return self.retouche_graphe(i, n, a).map(Some),

            /* ---------- univers ---------- */
            "complete_p_list" => { let v = a.prend("p_list").unwrap_or(Valeur::Rien); let mut p = match v.nombre() { Some(x) => vec![x], None => v.nombres().unwrap_or_default() }; let r = 1.0 - p.iter().sum::<f64>(); if r.abs() > 1e-9 { p.push(r); } vecteur(p) }
            "add_title" => { let v = a.prend("title").unwrap_or(texte("Sample space")); let m = self.place_nombre(a, "buff", 0.25)?; let s = self.chaine(&v)?; let t = self.formule(&[s], 48.0, true)?; let (l, k) = (self.monde.taille(t)[0], self.monde.taille(i)[0]); if l > k { self.monde.echelle(t, [k / l; 3], O); } self.a_cote(t, i, HAUT, m, O); self.pose_attribut_de(i, "title", Valeur::Objet(t)); self.monde.m(i).enfants.push(t); moi }
            "add_label" => { let v = a.prend("label").unwrap_or(Valeur::Rien); self.pose_attribut_de(i, "label", v); moi }
            "get_horizontal_division" | "get_vertical_division" | "get_division_along_dimension" => { let p = a.prend("p_list").unwrap_or(Valeur::Rien); let vertical = if n == "get_division_along_dimension" { axe(a.prend("dim")) == 0 } else { n == "get_vertical_division" }; for k in ["colors", "vect"] { if let Some(v) = a.prend(k) { a.n.push((k.into(), v)); } } let c = self.monde.copie(i); let mut b = Args { p: vec![p], n: std::mem::take(&mut a.n) }; self.partage(c, vertical, &mut b)?; self.attr(c, if vertical { "vertical_parts" } else { "horizontal_parts" }).unwrap_or(Valeur::Rien) }
            "get_subdivision_braces_and_labels" | "get_side_braces_and_labels" | "get_top_braces_and_labels" | "get_bottom_braces_and_labels" => {
                let cote = n == "get_side_braces_and_labels";
                let parts = if n.starts_with("get_sub") { a.prend("parts") } else { self.attr(i, if cote { "horizontal_parts" } else { "vertical_parts" }) };
                let Some(Valeur::Objet(parts)) = parts else { return self.faute("Partagez d'abord cet univers avec divide_horizontally ou divide_vertically.") };
                let v = a.prend("labels").unwrap_or(Valeur::Rien);
                let d = if n.starts_with("get_top") { HAUT } else if n.starts_with("get_bottom") { BAS } else { self.place_point(a, "direction", GAUCHE)? };
                let m = self.place_nombre(a, "buff", 0.1)?;
                a.prend("min_num_quads");
                let noms = self.elements(&v)?;
                let (mut b, mut l) = (Vec::new(), Vec::new());
                for (j, e) in self.enfants(parts).into_iter().zip(noms) {
                    let k = self.interne(&"Brace".into(), &mut Args { p: vec![Valeur::Objet(j), vecteur(d)], n: vec![("buff".into(), Valeur::Reel(m))] })?;
                    let k = self.objet(&k)?;
                    let e = self.etiquette(&e, 40.0)?;
                    self.au_bout(k, e, m)?;
                    b.push(k);
                    l.push(e);
                }
                let (b, l) = (self.groupe(b), self.groupe(l));
                self.pose_attribut_de(parts, "braces", Valeur::Objet(b));
                self.pose_attribut_de(parts, "labels", Valeur::Objet(l));
                Valeur::Objet(self.groupe(vec![b, l]))
            }
            "add_braces_and_labels" => { for k in ["horizontal_parts", "vertical_parts"] { if let Some(Valeur::Objet(p)) = self.attr(i, k) { for k in ["braces", "labels"] { if let Some(Valeur::Objet(g)) = self.attr(p, k) { self.monde.m(i).enfants.push(g); } } } } Valeur::Rien }

            /* ---------- images, champs, traces, solides ---------- */
            "set_resampling_algorithm" => { a.prend("resampling_algorithm"); self.avise("Une image garde ici ses pixels nets : le lissage est sans effet."); moi }
            "get_pixel_array" => { let l = self.monde.traces(i).into_iter().map(|j| { let c = self.monde.o(j).style.fond; vecteur(c.map(|x| f64::from((x * 255.0).round())).to_vec()) }).collect(); liste(l) }
            "update_path" | "fit_to_coordinate_system" => { a.p.clear(); if n == "update_path" { self.methode_moteur(i, "update", Args::place(vec![Valeur::Reel(0.0)]))?; } moi }
            "nudge_submobjects" => { let f = Args { p: std::mem::take(&mut a.p), n: std::mem::take(&mut a.n) }; for j in self.enfants(i) { self.methode_moteur(j, "nudge", Args { p: f.p.clone(), n: f.n.clone() })?; } moi }
            "get_colored_background_image" => return self.faute("Le fond coloré d'un champ n'est pas pris en charge : coloriez les flèches avec « colors »."),
            "set_direction" => { *a = Args::default(); moi }
            "add_bases" => { *a = Args::default(); self.avise("Donnez « show_ends=True » (Cylinder) ou « show_base=True » (Cone) à la création."); moi }
            "pointify" => { let v = a.prend("mob_or_point").unwrap_or(Valeur::Rien); let d = self.place_point(a, "direction", O)?; match &v { Valeur::Objet(j) => vecteur(self.monde.critique(*j, d)), v => vecteur(self.point(v)?) } }

            /* ---------- repères ---------- */
            "point_to_polar" | "pt2pr" => { let p = self.place_point(a, "point", O)?; let c = self.monde.p2c(i, p); vecteur([c[0].hypot(c[1]), c[1].atan2(c[0])]) }
            "get_z_axis" => match self.attr(i, "z_axis") { Some(v) => v, None => return self.faute("Ce repère n'a que deux axes.") },
            "plot_surface" => {
                let f = a.prend("function").unwrap_or(Valeur::Rien);
                // La surface d'une fonction de deux variables, prise dans les unités du repère.
                let f = Valeur::Methode(Rc::new((tuple(vec![f, moi.clone()]), "__nappe".into())));
                let mut n = std::mem::take(&mut a.n);
                let teintes = n.iter().position(|x| &*x.0 == "colorscale").map(|k| n.remove(k).1);
                n.retain(|x| !matches!(&*x.0, "colorscale_axis"));
                let s = self.interne(&"Surface".into(), &mut Args { p: vec![f], n })?;
                if let Some(c) = teintes { let s = self.objet(&s)?; self.methode_moteur(s, "set_fill_by_value", Args { p: Vec::new(), n: vec![("axes".into(), moi), ("colorscale".into(), c)] })?; }
                s
            }
            "get_vertical_lines_to_graph" => {
                let g = self.arg_objet(a, "graph")?;
                let r = match a.prend("x_range").and_then(|v| v.nombres()) { Some(l) if l.len() >= 2 => [l[0], l[1]], _ => { let v = self.attribut(&Valeur::Objet(g), &"x_range".into()).or_else(|_| self.attribut(&Valeur::Objet(g), &"t_range".into()))?; let l = v.nombres().unwrap_or(vec![0.0, 1.0]); [l[0], l[1]] } };
                let v = a.prend("num_lines").unwrap_or(Valeur::Ent(20));
                let k = self.compte(&v, 2000)?;
                let mut l = Vec::new();
                for t in 0..k {
                    let x = if k > 1 { geo::mele(r[0], r[1], t as f64 / (k - 1) as f64) } else { r[0] };
                    let p = self.point_courbe(Some(i), g, x)?;
                    let v = self.methode_moteur(i, "get_vertical_line", Args { p: vec![vecteur(p)], n: a.n.clone() })?;
                    l.push(self.objet(&v)?);
                }
                a.n.clear();
                Valeur::Objet(self.groupe(l))
            }
            "get_default_coordinate_values" => { let mut r = Vec::new(); for (k, nom) in ["x_axis", "y_axis"].iter().enumerate() { if let Some(Valeur::Objet(x)) = self.attr(i, nom) { for v in self.marques(x) { r.push(if k == 0 { Valeur::Reel(v) } else if v.abs() > 1e-9 { Valeur::Complexe(0.0, v) } else { continue }); } } } liste(r) }
            "get_coordinate_labels" => { let avant = self.enfants(i); let k = Args { p: std::mem::take(&mut a.p), n: std::mem::take(&mut a.n) }; self.methode_moteur(i, "add_coordinates", k)?; let l: Vec<Id> = self.enfants(i).into_iter().filter(|j| !avant.contains(j)).collect(); self.monde.m(i).enfants = avant; Valeur::Objet(self.groupe(l)) }
            "rotate_about_zero" | "rotate_about_number" => { let x = if n == "rotate_about_number" { self.place_nombre(a, "number", 0.0)? } else { 0.0 }; let t = self.place_nombre(a, "angle", 0.0)?; let u = self.place_point(a, "axis", DEVANT)?; let c = self.monde.n2p(i, x); self.monde.tourne(i, t, u, c); moi }
            "add_ticks" => moi,
            "get_tick" => { let x = self.place_nombre(a, "x", 0.0)?; let h = self.place_nombre(a, "size", 0.1)?; let (p, q) = self.extremites(i); let (c, v) = (self.monde.n2p(i, x), geo::normale(unitaire(moins(q, p)))); let s = self.monde.o(i).style; let t = self.trace("Line", geo::segment(moins(c, fois(v, h)), plus(c, fois(v, h))).to_vec(), a)?; self.monde.styles(t, |x| { x.trait_ = s.trait_; x.epaisseur = 2.0; }); Valeur::Objet(t) }
            "get_tick_marks" => self.attr(i, "ticks").unwrap_or(Valeur::Rien),
            "get_tick_range" => vecteur(self.marques(i)),
            "get_number_mobjects" => { let l: Vec<f64> = if a.p.is_empty() { self.marques(i) } else { std::mem::take(&mut a.p).iter().map(|v| self.nombre(v)).collect::<Res<_>>()? }; let mut r = Vec::new(); for x in l { let v = self.methode_moteur(i, "get_number_mobject", Args { p: vec![Valeur::Reel(x)], n: a.n.clone() })?; r.push(self.objet(&v)?); } a.n.clear(); Valeur::Objet(self.groupe(r)) }
            _ => return Ok(None),
        }))
    }
    fn taille_selon(&mut self, i: Id, k: usize, l: f64, seul: bool) { let t = self.monde.taille(i)[k]; if t > 1e-9 { let mut s = [l / t; 3]; if seul { s = [1.0; 3]; s[k] = l / t; } let c = self.monde.centre(i); self.monde.echelle(i, s, c); } }
    fn marques(&self, i: Id) -> Vec<f64> { if let Donnees::Graduee(g) = &self.monde.o(i).donnees { super::graphes::graduations(g, true).into_iter().map(|x| g.valeur(x)).collect() } else { Vec::new() } }
    /// Part de blanc ou de noir ajoutée à la seconde teinte d'un reflet.
    fn reflet(&self, i: Id) -> f64 { let s = self.monde.o(i).style; let Some(d) = s.degrade else { return 0.0 }; let k = (0..3).max_by(|a, b| (d.fond2[*a] - s.fond[*a]).abs().total_cmp(&(d.fond2[*b] - s.fond[*b]).abs())).unwrap_or(0); let x = d.fond2[k] - s.fond[k]; f64::from(if x >= 0.0 { x / (1.0 - s.fond[k]).max(1e-6) } else { x / s.fond[k].max(1e-6) }) }

    /// Sommets et arêtes ajoutés ou retirés d'un graphe déjà dessiné.
    fn retouche_graphe(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Valeur> {
        let (mut s, mut e) = (self.dictionnaire(i, "vertices"), self.dictionnaire(i, "edges"));
        if s.is_empty() && self.attr(i, "vertices").is_none() { return self.faute(format!("« {n} » ne s'applique qu'à un graphe.")); }
        let vus = std::mem::take(&mut a.p);
        let mut faits = Vec::new();
        match n {
            "add_vertices" => {
                let (places, noms, propres) = (a.nomme("positions"), a.nomme("labels"), a.nomme("vertex_config"));
                for k in ["label_fill_color", "vertex_type", "vertex_mobjects"] { a.nomme(k); }
                let lu = |d: &Option<Valeur>, k: &Valeur| if let Some(Valeur::Dict(d)) = d { d.borrow().lit(k).cloned() } else { None };
                let c = self.monde.centre(i);
                for v in vus {
                    if s.iter().any(|x| x.0.egal(&v)) { return self.faute(format!("Le sommet « {} » existe déjà.", v.montre())); }
                    let p = match lu(&places, &v) { Some(p) => self.point(&p)?, None => c };
                    let nom = match &noms { Some(Valeur::Dict(_)) => lu(&noms, &v), Some(l) if l.vrai() => Some(v.clone()), _ => None };
                    let mut r = self.reglages(lu(&propres, &v).or_else(|| propres.clone().filter(|_| lu(&propres, &v).is_none())))?;
                    r.n.retain(|x| !matches!(x.1, Valeur::Dict(_)));
                    r.n.push(("point".into(), vecteur(p)));
                    if let Some(l) = &nom { r.p.push(if let Valeur::Objet(_) = l { l.clone() } else { texte(l.montre()) }); }
                    let o = self.interne(&if nom.is_some() { "LabeledDot" } else { "Dot" }.into(), &mut r)?;
                    let j = self.objet(&o)?;
                    self.monde.m(i).enfants.push(j);
                    faits.push(j);
                    s.push((v, o));
                }
            }
            "add_edges" => {
                a.nomme("edge_type");
                let propres = a.nomme("edge_config");
                let modele = e.first().and_then(|x| if let Valeur::Objet(j) = x.1 { Some(self.monde.o(j).style) } else { None });
                let oriente = e.first().is_some_and(|x| if let Valeur::Objet(j) = x.1 { self.enfants(j).iter().any(|k| self.monde.o(*k).classe == "ArrowTip") } else { false });
                for v in vus {
                    let l = self.elements(&v)?;
                    if l.len() != 2 { return self.faute("Une arête est un couple de sommets."); }
                    let manquants: Vec<Valeur> = l.iter().filter(|k| !s.iter().any(|x| x.0.egal(k))).cloned().collect();
                    if !manquants.is_empty() { let v = self.retouche_graphe(i, "add_vertices", &mut Args::place(manquants))?; faits.extend(self.objet(&v).map(|g| self.enfants(g))?); s = self.dictionnaire(i, "vertices"); }
                    let c = |m: &Machine, k: &Valeur| s.iter().find(|x| x.0.egal(k)).and_then(|x| if let Valeur::Objet(j) = x.1 { Some(m.monde.centre(j)) } else { None }).unwrap_or(O);
                    let (p, q) = (c(self, &l[0]), c(self, &l[1]));
                    let q = if norme(moins(q, p)) < 1e-9 { plus(p, [1e-3, 0.0, 0.0]) } else { q };
                    let mut r = self.reglages(propres.clone())?;
                    r.n.retain(|x| !matches!(x.1, Valeur::Dict(_)));
                    let j = if oriente { self.fleche("Arrow", p, q, &mut r)? } else { let j = self.trace("Line", geo::segment(p, q).to_vec(), &mut Args::default())?; if let Some(s) = modele { self.monde.m(j).style = s; } self.habille(j, &mut r)?; j };
                    self.monde.m(i).enfants.insert(0, j);
                    faits.push(j);
                    e.push((tuple(l), Valeur::Objet(j)));
                }
            }
            _ => {
                let sommets = n == "remove_vertices";
                for v in vus {
                    let mut trouve = false;
                    let mut tri = |l: &mut Vec<(Valeur, Valeur)>, f: &dyn Fn(&Valeur) -> bool| l.retain(|x| { if f(&x.0) { trouve = true; if let Valeur::Objet(j) = x.1 { faits.push(j); } false } else { true } });
                    if sommets { tri(&mut e, &|k| if let Valeur::Tuple(t) = k { t.iter().any(|x| x.egal(&v)) } else { false }); tri(&mut s, &|k| k.egal(&v)); } else { tri(&mut e, &|k| k.egal(&v)); }
                    if !trouve { return self.faute(format!("Ce graphe n'a pas « {} ».", v.montre())); }
                }
                let l = self.enfants(i).into_iter().filter(|j| !faits.contains(j)).collect();
                self.monde.m(i).enfants = l;
            }
        }
        self.pose_attribut_de(i, "vertices", dico(s));
        self.pose_attribut_de(i, "edges", dico(e));
        self.relie(i);
        Ok(Valeur::Objet(self.groupe(faits)))
    }

    /* ---------- propriétés ---------- */
    pub fn attribut_plus(&mut self, i: Id, n: &str) -> Res<Option<Valeur>> {
        let o = self.monde.o(i);
        let classe = o.classe;
        if let Some(x) = PAR_DEFAUT.iter().find(|x| x.1 == n && x.0 == classe) { return Ok(reel(x.2)); }
        Ok(Some(match n {
            "name" => texte(o.famille.as_ref().map_or(classe.to_string(), |c| c.nom.to_string())),
            "joint_type" => texte(match o.style.coins { crate::scene::objet::Coin::Rond => "ROUND", crate::scene::objet::Coin::Pointu => "MITER", crate::scene::objet::Coin::Coupe => "BEVEL", crate::scene::objet::Coin::Auto => "AUTO" }),
            "cap_style" => texte(match o.style.bouts { crate::scene::objet::Bout::Plat => "BUTT", crate::scene::objet::Bout::Carre => "SQUARE", crate::scene::objet::Bout::Rond => "ROUND", crate::scene::objet::Bout::Auto => "AUTO" }),
            "sheen_factor" => return Ok(reel(self.reflet(i))),
            "sheen_direction" => return self.methode_plus(i, "get_sheen_direction", &mut Args::default()),
            "n_points_per_cubic_curve" | "n_points_per_curve" => Valeur::Ent(4),
            "stop_angle" => { let l = &o.points; if l.len() < 4 { return Ok(None); } let q = l[l.len() - 1]; let v = self.methode_moteur(i, "get_arc_center", Args::default())?; let c = self.point(&v)?; Valeur::Reel(geo::angle_de(moins(q, c)).rem_euclid(TAU)) }
            "start" => vecteur(self.extremites(i).0),
            "end" => vecteur(self.extremites(i).1),
            "x_length" | "y_length" | "z_length" => { let Some(Valeur::Objet(x)) = self.attr(i, &format!("{}_axis", &n[..1])) else { return Ok(None) }; let (p, q) = self.extremites(x); Valeur::Reel(distance(p, q)) }
            "u_range" | "v_range" | "resolution" | "func" if classe == "Surface" => return Ok(self.attr(i, &format!("_{n}"))),
            "font_size" => { let Some(v) = self.attr(i, "_corps") else { return Ok(None) }; let l = v.nombres().unwrap_or_default(); let h = self.monde.taille(i)[1]; Valeur::Reel(if l[1] > 0.0 { l[0] * h / l[1] } else { l[0] }) }
            "unit_size" if matches!(o.donnees, Donnees::Graduee(_)) => Valeur::Reel(distance(self.monde.n2p(i, 1.0), self.monde.n2p(i, 0.0))),
            "scaling" if matches!(o.donnees, Donnees::Graduee(_)) => Valeur::Interne("LinearBase".into()),
            "numbers" | "faded_lines" if matches!(o.donnees, Donnees::Graduee(_) | Donnees::Reperes(_)) => { let l = if n == "faded_lines" && classe != "Axes" { self.enfants(i).first().map(|g| self.enfants(*g)).unwrap_or_default() } else { Vec::new() }; Valeur::Objet(self.groupe(l)) }
            "tex_strings" => { let l = self.enfants(i).into_iter().filter_map(|j| self.monde.o(j).tex.clone()).map(Valeur::Texte).collect(); liste(l) }
            "chars" => { let l: Vec<Id> = self.enfants(i); if classe == "Paragraph" { Valeur::Objet(self.groupe(l)) } else { Valeur::Objet(self.monde.copie(i)) } }
            "lines_text" => Valeur::Objet(i),
            "lines" => { let l = self.enfants(i); liste(l.into_iter().map(Valeur::Objet).collect()) }
            "elements_without_labels" => return self.attribut(&Valeur::Objet(i), &"elements".into()).map(Some),
            "angle_value" => Valeur::Reel(o.valeur),
            "underline" | "label" if matches!(classe, "MathTex" | "Line" | "Arrow") => { let Some(j) = o.enfants.last() else { return Ok(None) }; Valeur::Objet(*j) }
            "frame_shape" => tuple(vec![Valeur::Reel(self.cadre[1]), Valeur::Reel(self.cadre[0])]),
            _ => return Ok(None),
        }))
    }
    /// Forme des bouts d'un trait, telle que l'écrit l'auteur.
    pub fn forme_bout(&self, v: &Valeur) -> Res<crate::scene::objet::Bout> {
        use crate::scene::objet::Bout;
        Ok(match &*self.chaine(v)?.to_uppercase() { "ROUND" => Bout::Rond, "BUTT" => Bout::Plat, "SQUARE" => Bout::Carre, "AUTO" => Bout::Auto, x => return self.faute(format!("Bout « {x} » inconnu : ROUND, BUTT, SQUARE ou AUTO.")) })
    }
    pub fn forme_coin(&self, v: &Valeur) -> Res<crate::scene::objet::Coin> {
        use crate::scene::objet::Coin;
        Ok(match &*self.chaine(v)?.to_uppercase() { "ROUND" => Coin::Rond, "MITER" => Coin::Pointu, "BEVEL" => Coin::Coupe, "AUTO" => Coin::Auto, x => return self.faute(format!("Jointure « {x} » inconnue : ROUND, MITER, BEVEL ou AUTO.")) })
    }
    /// `Circle.from_three_points(…)`, `Angle.from_three_points(…)`, `X.set_default(…)`.
    pub fn methode_de_classe(&mut self, c: &str, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        Ok(Some(match (c, n) {
            ("Circle", "from_three_points") => {
                let (p, q, r) = (self.place_point(a, "p1", O)?, self.place_point(a, "p2", O)?, self.place_point(a, "p3", O)?);
                let (m, k) = (geo::entre(p, q, 0.5), geo::entre(q, r, 0.5));
                let c = self.croisement(m, plus(m, geo::normale(moins(q, p))), k, plus(k, geo::normale(moins(r, q))))?;
                let mut b = Args { p: Vec::new(), n: std::mem::take(&mut a.n) };
                b.n.push(("radius".into(), Valeur::Reel(distance(p, c))));
                let v = self.interne(&"Circle".into(), &mut b)?;
                let i = self.objet(&v)?;
                self.monde.deplace(i, c);
                v
            }
            ("Angle" | "RightAngle", "from_three_points") => {
                let (p, q, r) = (self.place_point(a, "A", O)?, self.place_point(a, "B", O)?, self.place_point(a, "C", O)?);
                let l = |m: &mut Machine, x: P3, y: P3| { let o = m.vierge("Line", geo::segment(x, y).to_vec()); Valeur::Objet(m.monde.ajoute(o)) };
                let p = vec![l(self, q, p), l(self, q, r)];
                self.interne(&c.into(), &mut Args { p, n: std::mem::take(&mut a.n) })?
            }
            (_, "set_default") => { a.p.clear(); let n = std::mem::take(&mut a.n); if n.is_empty() { self.defauts.remove(c); } else { let l = self.defauts.entry(c.into()).or_default(); for (k, v) in n { l.retain(|x| x.0 != k); l.push((k, v)); } } Valeur::Rien }
            ("VectorField" | "ArrowVectorField" | "StreamLines", "shift_func" | "scale_func") => { let (f, v) = (a.prend("func").unwrap_or(Valeur::Rien), a.prend(if n == "shift_func" { "shift_vector" } else { "scalar" }).unwrap_or(Valeur::Rien)); Valeur::Methode(Rc::new((tuple(vec![f, v]), format!("__{n}").into()))) }
            _ => return Ok(None),
        }))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use crate::objets::formes::rectangle;

    #[test]
    fn les_methodes_ne_sont_annoncees_qu_une_fois() {
        let mut l: Vec<_> = METHODES.iter().chain(crate::objets::methodes::METHODES).collect();
        l.sort_unstable();
        let double: Vec<_> = l.windows(2).filter(|w| w[0] == w[1]).map(|w| w[0]).collect();
        assert!(double.is_empty(), "{double:?}");
    }
    #[test]
    fn le_sens_de_parcours_se_lit_sur_le_trace() { let r = rectangle(2.0, 1.0); assert!(!aiguilles(&r)); let mut s = r; s.reverse(); assert!(aiguilles(&s)); }
}
