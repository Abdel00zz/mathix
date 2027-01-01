//! Méthodes et propriétés des objets, avec les règles de placement de Manim.
use super::formes::{BAS, DEVANT, DROITE, GAUCHE, HAUT, degrade, rectangle};
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::rapide::{Entree, Releve, Sortie};
use crate::langage::valeurs::{Animateur, Descripteur, Valeur, liste, matrice, tuple, vecteur};
use crate::scene::geometrie::{self as geo, O, P3, distance, fois, moins, norme, plus, unitaire};
use crate::scene::objet::{CADRE, Donnees, Fixe, Id, LAMPE};
use std::f64::consts::PI;
use std::rc::Rc;

pub const METHODES: &[&str] = &["shift", "move_to", "next_to", "to_edge", "to_corner", "align_to", "center", "align_on_border", "shift_onto_screen", "scale", "scale_to_fit_width", "scale_to_fit_height", "stretch", "stretch_to_fit_width", "stretch_to_fit_height", "rescale_to_fit", "rotate", "rotate_about_origin", "flip",
    "set_color", "set_fill", "set_stroke", "set_opacity", "set_fill_opacity", "set_stroke_opacity", "set_style", "set_background_stroke", "set_backstroke", "set_sheen", "couche", "etiquette", "set_sheen_direction", "set_glow", "set_z_index", "set_x", "set_y", "set_z", "set_coord", "set", "set_width", "set_height", "match_color", "match_style", "match_width", "match_height", "match_x", "match_y", "match_z", "match_points", "match_coord",
    "copy", "become", "save_state", "restore", "generate_target", "add", "add_to_back", "remove", "arrange", "arrange_submobjects", "arrange_in_grid", "set_color_by_tex", "set_color_by_tex_to_color_map", "set_color_by_t2c", "set_color_by_gradient", "set_submobject_colors_by_gradient", "set_colors_by_radial_gradient", "get_part_by_tex", "get_parts_by_tex", "index_of_part", "index_of_part_by_tex",
    "get_center", "get_top", "get_bottom", "get_left", "get_right", "get_corner", "get_edge_center", "get_critical_point", "get_zenith", "get_nadir", "get_boundary_point", "get_x", "get_y", "get_z", "get_coord", "get_start", "get_end", "get_start_and_end", "get_midpoint", "get_width", "get_height", "get_color", "get_fill_color", "get_stroke_color", "get_fill_opacity", "get_stroke_opacity", "get_stroke_width", "get_center_of_mass", "get_arc_center", "get_tip", "get_tips", "has_tip", "add_tip", "get_vector", "get_unit_vector", "get_angle", "get_slope", "get_length", "set_length", "set_angle", "get_projection", "put_start_and_end_on", "put_start_and_end_on_with_projection",
    "point_from_proportion", "proportion_from_point", "get_point_from_function", "point_at_angle", "get_vertices", "get_anchors", "get_all_points", "get_points", "get_subcurve", "pointwise_become_partial", "get_family", "family_members_with_points", "submobject_family", "split", "get_tex_string", "get_text",
    "add_updater", "remove_updater", "clear_updaters", "suspend_updating", "resume_updating", "update", "get_updaters", "has_time_based_updater", "set_value", "get_value", "increment_value",
    "set_points", "set_points_as_corners", "set_points_smoothly", "add_points_as_corners", "append_points", "append_vectorized_mobject", "start_new_path", "add_line_to", "add_cubic_bezier_curve_to", "add_quadratic_bezier_curve_to", "add_smooth_curve_to", "close_path", "clear_points", "reverse_direction", "reverse_points", "make_smooth", "make_jagged", "round_corners", "insert_n_curves",
    "apply_function", "apply_function_to_position", "apply_complex_function", "apply_matrix", "apply_over_attr_arrays", "shuffle", "shuffle_submobjects", "invert", "sort", "sort_submobjects", "surround", "replace", "space_out_submobjects", "add_background_rectangle", "add_background_rectangle_to_submobjects", "fade", "fade_to", "set_shade_in_3d", "fix_in_frame", "fix_orientation", "reset_points", "init_points", "add_to_family",
    "get_direction", "put_at_tip", "get_text_label", "get_tex", "change_label", "create", "change_layout", "fade_all_but",
    "get_entries", "get_rows", "get_columns", "get_brackets", "get_mob_matrix", "set_column_colors", "set_row_colors", "get_cell", "get_highlighted_cell", "add_highlighted_cell", "get_horizontal_lines", "get_vertical_lines", "get_entries_without_labels", "get_row_labels", "get_col_labels", "get_labels",
    "coords_to_point", "c2p", "point_to_coords", "p2c", "number_to_point", "n2p", "point_to_number", "p2n", "polar_to_point", "pr2pt", "get_origin", "get_axes", "get_axis", "get_x_axis", "get_y_axis", "get_unit_size", "get_x_unit_size", "get_y_unit_size", "add_numbers", "add_labels", "add_coordinates", "get_number_mobject", "plot", "get_graph", "plot_parametric_curve", "plot_polar_graph", "plot_implicit_curve", "plot_derivative_graph", "plot_antiderivative_graph", "plot_line_graph",
    "input_to_graph_point", "i2gp", "input_to_graph_coords", "i2gc", "slope_of_tangent", "angle_of_tangent", "get_axis_labels", "get_x_axis_label", "get_y_axis_label", "get_z_axis_label", "get_graph_label", "get_area", "get_riemann_rectangles", "get_vertical_line", "get_horizontal_line", "get_lines_to_point", "get_line_from_axis_to_point", "get_T_label", "get_secant_slope_group", "prepare_for_nonlinear_transform", "change_bar_values", "get_bar_labels", "divide_vertically", "divide_horizontally",
    "set_fill_by_checkerboard", "set_fill_by_value", "auto_zoom", "append", "index", "underlying_function", "get_num_points",
    "nudge", "get_nudge_updater", "start_submobject_movement", "stop_submobject_movement", "start_animation", "end_animation", "add_points", "thin_out", "filter_out"];

/// Vrai si un objet a cette méthode.
pub fn est_methode(n: &str) -> bool { METHODES.contains(&n) || super::complements::METHODES.contains(&n) || super::simulations::METHODES.contains(&n) }
fn signe(x: f64) -> f64 { if x.abs() < 1e-9 { 0.0 } else { x.signum() } }

impl Machine {
    pub fn attr(&self, i: Id, n: &str) -> Option<Valeur> { self.monde.o(i).attributs.iter().find(|x| &*x.0 == n).map(|x| x.1.clone()) }
    /// Point fixe d'une transformation : `about_point`, `about_edge`, sinon le centre.
    fn ancre(&self, i: Id, a: &mut Args) -> Res<P3> {
        if let Some(v) = a.nomme("about_point") && !matches!(v, Valeur::Rien) { return self.point(&v); }
        if let Some(v) = a.nomme("about_edge") && !matches!(v, Valeur::Rien) { return Ok(self.monde.critique(i, self.point(&v)?)); }
        Ok(self.monde.centre(i))
    }
    /// Point visé dans une direction : le bord d'un objet, ou le point lui-même.
    fn vise(&self, v: &Valeur, d: P3) -> Res<P3> { match v { Valeur::Objet(i) => Ok(self.monde.critique(*i, d)), v => self.point(v) } }
    fn cadre_vu(&self) -> (P3, P3) { (self.monde.centre(CADRE), [self.cadre[0] / 2.0, self.cadre[1] / 2.0, 0.0]) }
    fn contre_bord(&mut self, i: Id, d: P3, marge: f64) {
        let demi = self.cadre_vu().1;
        let p = self.monde.critique(i, d);
        self.monde.deplace(i, [0, 1, 2].map(|k| (signe(d[k]) * demi[k] - p[k] - marge * d[k]) * signe(d[k]).abs()));
    }
    /// Change la taille selon une dimension, avec ou sans garder les proportions.
    fn ajuste(&mut self, i: Id, k: usize, l: f64, seul: bool, a: &mut Args) -> Res<()> {
        let t = self.monde.taille(i)[k];
        if t < 1e-9 { return Ok(()); }
        let c = self.ancre(i, a)?;
        let s = l / t;
        let mut f = [s; 3];
        if seul { f = [1.0; 3]; f[k] = s; }
        self.monde.echelle(i, f, c);
        Ok(())
    }
    fn axe_ou(v: Option<Valeur>) -> Option<usize> { v.and_then(|v| v.nombre()).map(|x| x as usize).filter(|k| *k < 3) }
    fn numeros(&self, i: Id) -> Vec<Id> { self.monde.o(i).enfants.clone() }

    /// Lettres d'une formule qui écrivent `tex`, même si l'auteur ne l'a pas découpée.
    fn lettres(&mut self, i: Id, tex: &str) -> Vec<Vec<Id>> {
        let cles = |m: &Machine, i: Id| m.monde.traces(i).into_iter().map(|j| (j, m.monde.o(j).tex.clone().unwrap_or_default())).collect::<Vec<_>>();
        let texte = self.monde.o(i).classe == "Text";
        let Ok(m) = (if texte { self.prose(tex, 48.0, false, false) } else { self.formule(&[tex.into()], 48.0, false) }) else { return Vec::new() };
        let (motif, tout) = (cles(self, m), cles(self, i));
        if motif.is_empty() { return Vec::new(); }
        let (mut r, mut k) = (Vec::new(), 0);
        while k + motif.len() <= tout.len() { if motif.iter().zip(&tout[k..]).all(|(a, b)| a.1 == b.1) { r.push(tout[k..k + motif.len()].iter().map(|x| x.0).collect()); k += motif.len(); } else { k += 1; } }
        r
    }
    /// Morceaux d'une formule désignés par leur TeX.
    fn morceaux(&mut self, i: Id, tex: &str) -> Vec<Id> {
        let e: Vec<Id> = self.numeros(i).into_iter().filter(|j| self.monde.o(*j).tex.is_some() && self.monde.o(*j).points.is_empty()).collect();
        let exacts: Vec<Id> = e.iter().copied().filter(|j| self.monde.o(*j).tex.as_deref().is_some_and(|t| t.trim() == tex.trim())).collect();
        if !exacts.is_empty() { return exacts; }
        let l = self.lettres(i, tex);
        if !l.is_empty() { return l.into_iter().map(|x| self.groupe(x)).collect(); }
        e.into_iter().filter(|j| self.monde.o(*j).tex.as_deref().is_some_and(|t| t.contains(tex))).collect()
    }
    fn teinte_morceaux(&mut self, i: Id, tex: &str, c: crate::couleurs::Couleur) { let l = self.morceaux(i, tex); if l.is_empty() { self.avise(format!("« {tex} » n'apparaît pas dans cette formule.")); } for j in l { self.colorie(j, &[c], true, true); } }
    fn reclasse(&mut self, i: Id, f: impl FnOnce(&mut Vec<Id>)) { let mut e = self.numeros(i); f(&mut e); self.monde.m(i).enfants = e; }

    /// Pose les extrémités d'un segment ; les pointes gardent leur taille.
    pub fn pose_bouts(&mut self, i: Id, p: P3, q: P3) {
        let (a, b) = self.extremites(i);
        let pointes: Vec<Id> = self.numeros(i).into_iter().filter(|j| self.monde.o(*j).classe == "ArrowTip").collect();
        if matches!(self.monde.o(i).donnees, Donnees::Segment { .. }) && self.monde.o(i).points.len() == 4 {
            // Longueur de chaque pointe, mesurée le long de la flèche, et sa forme.
            let sens = unitaire(moins(b, a));
            let l: Vec<(f64, bool, Rc<str>)> = pointes.iter().map(|j| {
                let o = self.monde.o(*j);
                let (t, forme) = (&o.points, o.tex.clone().unwrap_or_else(|| "".into()));
                let long = t.iter().map(|p| geo::scalaire(moins(*p, t[0]), sens).abs()).fold(0.0, f64::max);
                (if &*forme == "StealthTip" { long / 1.2 } else { long }, distance(t[0], a) < distance(t[0], b), forme)
            }).collect();
            self.monde.m(i).points = Rc::new(geo::segment(p, q).to_vec());
            self.reclasse(i, |e| e.retain(|j| !pointes.contains(j)));
            let long = distance(p, q);
            for (t, debut, forme) in l { self.met_pointe_de(i, t.min(0.3 * long), debut, &forme); }
            return;
        }
        let (u, v) = (moins(b, a), moins(q, p));
        if norme(u) < 1e-9 { if self.monde.o(i).points.len() == 4 { self.monde.m(i).points = Rc::new(geo::segment(p, q).to_vec()); } return; }
        let k = norme(v) / norme(u);
        self.monde.echelle(i, [k; 3], a);
        let mut axe = geo::vectoriel(u, v);
        if norme(axe) < 1e-12 { axe = DEVANT; }
        let t = (geo::scalaire(u, v) / (norme(u) * norme(v)).max(1e-18)).clamp(-1.0, 1.0).acos();
        self.monde.tourne(i, t, axe, a);
        self.monde.deplace(i, moins(p, a));
    }
    fn ajoute_chemin(&mut self, i: Id, l: impl IntoIterator<Item = P3>) { let mut p = (*self.monde.o(i).points).clone(); if p.len() % 4 == 1 { p.pop(); } p.extend(l); self.monde.m(i).points = Rc::new(p); }
    fn dernier(&self, i: Id) -> Res<P3> { match self.monde.o(i).points.last() { Some(p) => Ok(*p), None => self.faute("Ce tracé est vide : commencez par start_new_path.") } }
    fn liste_points(&mut self, a: &mut Args) -> Res<Vec<P3>> { let v = a.prend("points").unwrap_or(Valeur::Rien); if let Some(l) = super::maillages::points_du_tableau(&v) { return Ok(l); } self.elements(&v)?.iter().map(|p| self.point(p)).collect() }

    pub fn methode(&mut self, i: Id, n: &str, a: Args) -> Res<Valeur> {
        if let Some(c) = self.monde.o(i).famille.clone() && let Some(f) = self.membre(&Valeur::Objet(i), &c, n)? { return self.appelle(&f, a); }
        self.methode_moteur(i, n, a)
    }
    /// Une méthode de repère n'existe pas pour un cercle : `hasattr` doit le dire.
    pub fn sait_faire(&self, i: Id, n: &str) -> bool {
        let o = self.monde.o(i);
        matches!(o.donnees, Donnees::Reperes(_) | Donnees::Graduee(_)) || o.famille.as_ref().is_some_and(|c| c.cherche(n).is_some()) || o.classe == "BarChart" || !super::graphes::DE_REPERE.contains(&n)
    }
    pub fn methode_moteur(&mut self, i: Id, n: &str, mut a: Args) -> Res<Valeur> {
        self.pas(2)?;
        let a = &mut a;
        // « family=False » : l'objet seul, sans ceux qu'il contient.
        let seul = (n.starts_with("set_") || n.starts_with("fade")) && a.nomme("family").is_some_and(|v| !v.vrai());
        let enfants = if seul { std::mem::take(&mut self.monde.m(i).enfants) } else { Vec::new() };
        let r = self.methode_de(i, n, a);
        if seul { self.monde.m(i).enfants = enfants; }
        let r = r?;
        if let Some((x, _)) = a.n.first() && !super::catalogue::SANS_EFFET.contains(&&**x) && !n.starts_with("__") { self.avise(format!("Le réglage « {x} » de {n} n'a pas d'effet ici.")); }
        Ok(r)
    }
    fn methode_de(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Valeur> {
        let moi = Valeur::Objet(i);
        let nombre = |x: f64| Ok(Valeur::Reel(x));
        let point = |p: P3| Ok(vecteur(p));
        if matches!(self.monde.o(i).donnees, Donnees::Reperes(_) | Donnees::Graduee(_)) { if let Some(v) = self.methode_repere(i, n, a)? { return Ok(v); } }
        if self.monde.o(i).classe == "BarChart" { if let Some(v) = self.methode_barres(i, n, a)? { return Ok(v); } }
        if let Some(v) = self.methode_champ(i, n, a)? { return Ok(v); }
        if let Some(v) = self.methode_nuage(i, n, a)? { return Ok(v); }
        if let Some(v) = self.methode_simulation(i, n, a)? { return Ok(v); }
        if matches!(self.monde.o(i).donnees, Donnees::Tableau { .. }) { if let Some(v) = self.methode_tableau(i, n, a)? { return Ok(v); } }
        match n {
            /* ---------- placer ---------- */
            "shift" => { let mut d = O; for v in std::mem::take(&mut a.p) { d = plus(d, self.point(&v)?); } if let Some(v) = a.nomme("vector") { d = plus(d, self.point(&v)?); } self.monde.deplace(i, d); }
            "move_to" => {
                let v = a.prend("point_or_mobject").unwrap_or_else(|| vecteur(O));
                let bord = self.place_point(a, "aligned_edge", O)?;
                let garde = self.arg_point(a, "coor_mask", [1.0; 3])?;
                let (but, ici) = (self.vise(&v, bord)?, self.monde.critique(i, bord));
                self.monde.deplace(i, [0, 1, 2].map(|k| (but[k] - ici[k]) * garde[k]));
            }
            "next_to" => {
                let v = a.prend("mobject_or_point").unwrap_or(Valeur::Rien);
                let d = self.place_point(a, "direction", DROITE)?;
                let marge = self.place_nombre(a, "buff", 0.25)?;
                let bord = self.place_point(a, "aligned_edge", O)?;
                let qui = match a.nomme("submobject_to_align") { Some(Valeur::Rien) | None => i, Some(v) => self.objet(&v)? };
                let rang = a.nomme("index_of_submobject_to_align");
                let (qui, v) = match (rang, &v) { (Some(k), Valeur::Objet(o)) if !matches!(k, Valeur::Rien) => { let (e, f) = (self.numeros(qui), self.numeros(*o)); (e[self.rang(&k, e.len())?], Valeur::Objet(f[self.rang(&k, f.len())?])) } _ => (qui, v) };
                let but = self.vise(&v, plus(bord, d))?;
                let ici = self.monde.critique(qui, moins(bord, d));
                self.monde.deplace(i, plus(moins(but, ici), fois(d, marge)));
            }
            "to_edge" | "to_corner" | "align_on_border" => { let d = self.place_point(a, if n == "to_edge" { "edge" } else if n == "to_corner" { "corner" } else { "direction" }, if n == "to_corner" { [-1.0, -1.0, 0.0] } else { GAUCHE })?; let m = self.place_nombre(a, "buff", 0.5)?; self.contre_bord(i, d, m); }
            "align_to" => { let v = a.prend("mobject_or_point").unwrap_or(Valeur::Rien); let d = self.place_point(a, "direction", O)?; let (but, ici) = (self.vise(&v, d)?, self.monde.critique(i, d)); self.monde.deplace(i, [0, 1, 2].map(|k| if d == O || d[k].abs() > 1e-9 { but[k] - ici[k] } else { 0.0 })); }
            "center" => self.monde.va(i, O),
            "shift_onto_screen" => { let (_, demi) = self.cadre_vu(); let m = self.arg_nombre(a, "buff", 0.5)?; if let Some((p, q)) = self.monde.boite(i) { let d = [0, 1].map(|k| if q[k] > demi[k] - m { demi[k] - m - q[k] } else if p[k] < m - demi[k] { m - demi[k] - p[k] } else { 0.0 }); self.monde.deplace(i, [d[0], d[1], 0.0]); } }
            "set_x" | "set_y" | "set_z" | "set_coord" => { let v = self.place_nombre(a, "value", 0.0)?; let k = match n { "set_x" => 0, "set_y" => 1, "set_z" => 2, _ => Self::axe_ou(a.prend("dim")).unwrap_or(0) }; let d = self.place_point(a, "direction", O)?; let p = self.monde.critique(i, d)[k]; let mut m = O; m[k] = v - p; self.monde.deplace(i, m); }
            "match_x" | "match_y" | "match_z" | "match_coord" => { let v = a.prend("mobject").unwrap_or(Valeur::Rien); let k = match n { "match_x" => 0, "match_y" => 1, "match_z" => 2, _ => Self::axe_ou(a.prend("dim")).unwrap_or(0) }; let d = self.place_point(a, "direction", O)?; let mut m = O; m[k] = self.vise(&v, d)?[k] - self.monde.critique(i, d)[k]; self.monde.deplace(i, m); }
            "arrange" | "arrange_submobjects" => { let d = self.place_point(a, "direction", DROITE)?; let m = self.place_nombre(a, "buff", 0.25)?; let centre = a.prend("center").is_none_or(|v| v.vrai()); let bord = self.arg_point(a, "aligned_edge", O)?; self.aligne_suite(i, d, m, bord); if centre { self.monde.va(i, O); } }
            "arrange_in_grid" => {
                let e = self.numeros(i);
                let lit = |m: &Machine, v: Option<Valeur>| -> Res<Option<usize>> { match v { Some(v) if !matches!(v, Valeur::Rien) => m.compte(&v, 1000).map(Some), _ => Ok(None) } };
                let (l, c) = (lit(self, a.prend("rows"))?, lit(self, a.prend("cols"))?);
                let m = match a.prend("buff") { Some(v) => match v.nombres() { Some(l) if l.len() == 2 => [l[0], l[1]], _ => { let x = self.nombre(&v)?; [x, x] } }, None => [0.25; 2] };
                let bord = self.arg_point(a, "cell_alignment", O)?;
                // « col_alignments="rcl" », « row_alignments="ucd" » : une lettre par colonne ou par ligne.
                let mut lettres = |m: &Machine, n: &str| -> Res<Vec<f64>> { Ok(match a.nomme(n) { Some(v) if !matches!(v, Valeur::Rien) => m.chaine(&v)?.chars().map(|c| match c { 'l' | 'd' => -1.0, 'r' | 'u' => 1.0, _ => 0.0 }).collect(), _ => Vec::new() }) };
                let (al_c, al_l) = (lettres(self, "col_alignments")?, lettres(self, "row_alignments")?);
                let nb = e.len();
                let c = c.unwrap_or_else(|| l.map_or_else(|| (nb as f64).sqrt().ceil() as usize, |l| nb.div_ceil(l.max(1)))).max(1);
                let l = l.unwrap_or(nb.div_ceil(c)).max(1);
                if l * c < nb { return self.faute(format!("Une grille de {l} sur {c} ne contient pas {nb} objets.")); }
                let par_colonne = match a.nomme("flow_order") { Some(v) => self.chaine(&v)?.starts_with(['d', 'u']), None => false };
                let ou = |k: usize| if par_colonne { (k % l, k / l) } else { (k / c, k % c) };
                let (mut w, mut h) = (vec![0.0f64; c], vec![0.0f64; l]);
                for (k, x) in e.iter().enumerate() { let (t, (r, s)) = (self.monde.taille(*x), ou(k)); w[s] = w[s].max(t[0]); h[r] = h[r].max(t[1]); }
                for (k, x) in e.iter().enumerate() {
                    let (r, s) = ou(k);
                    let (gx, hy) = (w[..s].iter().sum::<f64>() + s as f64 * m[0], -h[..r].iter().sum::<f64>() - r as f64 * m[1]);
                    let bord = [al_c.get(s).copied().unwrap_or(bord[0]), al_l.get(r).copied().unwrap_or(bord[1]), 0.0];
                    let but = [gx + w[s] * (0.5 + 0.5 * signe(bord[0])), hy - h[r] * (0.5 - 0.5 * signe(bord[1])), 0.0];
                    let ici = self.monde.critique(*x, bord);
                    self.monde.deplace(*x, moins(but, [ici[0], ici[1], 0.0]));
                }
                self.monde.va(i, O);
            }
            "space_out_submobjects" => { let k = self.place_nombre(a, "factor", 1.5)?; let c = self.monde.centre(i); for j in self.numeros(i) { let p = self.monde.centre(j); self.monde.va(j, plus(c, fois(moins(p, c), k))); } }

            /* ---------- changer de taille, tourner ---------- */
            "scale" => { let v = a.prend("scale_factor").unwrap_or(Valeur::Ent(1)); let k = match v.nombres() { Some(l) if l.len() == 2 || l.len() == 3 => [l[0], l[1], l.get(2).copied().unwrap_or(1.0)], _ => [self.nombre(&v)?; 3] }; let c = self.ancre(i, a)?; let traits = a.nomme("scale_stroke").is_some_and(|v| v.vrai()); self.monde.echelle(i, k, c); if traits { let t = (k[0] * k[1]).abs().sqrt(); self.monde.styles(i, |s| s.epaisseur *= t); } if self.monde.o(i).classe == "ValueTracker" { self.monde.m(i).valeur *= k[0]; } }
            "scale_to_fit_width" | "set_width" | "match_width" => { let v = a.prend("width").or_else(|| a.nomme("mobject")).unwrap_or(Valeur::Rien); let l = if let Valeur::Objet(o) = v { self.monde.taille(o)[0] } else { self.nombre(&v)? }; let seul = self.arg_vrai(a, "stretch", false); self.ajuste(i, 0, l, seul, a)?; }
            "scale_to_fit_height" | "set_height" | "match_height" => { let v = a.prend("height").or_else(|| a.nomme("mobject")).unwrap_or(Valeur::Rien); let l = if let Valeur::Objet(o) = v { self.monde.taille(o)[1] } else { self.nombre(&v)? }; let seul = self.arg_vrai(a, "stretch", false); self.ajuste(i, 1, l, seul, a)?; }
            "stretch_to_fit_width" => { let l = self.place_nombre(a, "width", 1.0)?; self.ajuste(i, 0, l, true, a)?; }
            "stretch_to_fit_height" => { let l = self.place_nombre(a, "height", 1.0)?; self.ajuste(i, 1, l, true, a)?; }
            "rescale_to_fit" => { let l = self.place_nombre(a, "length", 1.0)?; let k = Self::axe_ou(a.prend("dim")).unwrap_or(0); let seul = self.arg_vrai(a, "stretch", false); self.ajuste(i, k, l, seul, a)?; }
            "stretch" => { let f = self.place_nombre(a, "factor", 1.0)?; let k = Self::axe_ou(a.prend("dim")).unwrap_or(0); let c = self.ancre(i, a)?; let mut s = [1.0; 3]; s[k] = f; self.monde.echelle(i, s, c); }
            "replace" | "surround" => {
                let o = self.arg_objet(a, "mobject")?;
                let k = Self::axe_ou(a.prend("dim_to_match")).unwrap_or(0);
                let etire = self.arg_vrai(a, "stretch", false);
                let (c, t, ici) = (self.monde.centre(o), self.monde.taille(o), self.monde.taille(i));
                let b = if n == "surround" { 1.0 + 2.0 * self.arg_nombre(a, "buff", 0.1)? / t[k].max(1e-9) } else { 1.0 };
                let f = |k: usize| if ici[k] > 1e-9 { b * t[k] / ici[k] } else { 1.0 };
                let s = if etire { [f(0), f(1), 1.0] } else if n == "surround" { [f(0).max(f(1)); 3] } else { [f(k); 3] };
                let p = self.monde.centre(i);
                self.monde.echelle(i, s, p);
                self.monde.va(i, c);
            }
            "rotate" | "rotate_about_origin" => { let t = self.place_nombre(a, "angle", 0.0)?; let axe = self.place_point(a, "axis", DEVANT)?; let c = if n == "rotate" { self.ancre(i, a)? } else { O }; self.monde.tourne(i, t, axe, c); }
            "flip" => { let axe = self.place_point(a, "axis", HAUT)?; let c = self.ancre(i, a)?; self.monde.tourne(i, PI, axe, c); }

            /* ---------- couleurs ---------- */
            "set_color" => { let v = a.prend("color").unwrap_or(Valeur::Rien); let l = self.couleurs(&v)?; self.colorie(i, &l, true, true); }
            "set_color_by_gradient" | "set_submobject_colors_by_gradient" | "set_colors_by_radial_gradient" => {
                let mut l = Vec::new();
                for v in std::mem::take(&mut a.p) { l.extend(self.couleurs(&v)?); }
                // Un groupe se colore par sous-objet ; un tracé seul porte le dégradé, de gauche à droite.
                let e = self.numeros(i);
                if e.len() > 1 { let n = e.len(); for (k, j) in e.into_iter().enumerate() { let c = degrade(&l, k as f64 / (n - 1) as f64); self.colorie(j, &[c], true, true); } } else { self.colorie(i, &l, true, true); self.sens_degrade(i, DROITE); }
            }
            "set_fill" => { let (c, o) = (a.prend("color"), a.prend("opacity")); if let Some(c) = c && !matches!(c, Valeur::Rien) { let l = self.couleurs(&c)?; self.colorie(i, &l, false, true); } if let Some(o) = o && !matches!(o, Valeur::Rien) { self.opacite_fond(i, &o)?; } }
            "set_stroke" if a.nomme("background").is_some_and(|v| v.vrai()) => self.lisere(i, a)?,
            "set_background_stroke" | "set_backstroke" => self.lisere(i, a)?,
            "set_stroke" => { let (c, w, o) = (a.prend("color"), a.prend("width"), a.prend("opacity")); if let Some(c) = c && !matches!(c, Valeur::Rien) { let l = self.couleurs(&c)?; self.colorie(i, &l, true, false); } if let Some(w) = w && !matches!(w, Valeur::Rien) { let x = self.nombre(&w)?.max(0.0); self.monde.styles(i, |s| s.epaisseur = x); } if let Some(o) = o && !matches!(o, Valeur::Rien) { self.opacite_trait(i, &o)?; } }
            "set_opacity" => { let x = self.place_nombre(a, "opacity", 1.0)?.clamp(0.0, 1.0); self.monde.styles(i, |s| { s.opacite = x; s.opacite_fond = x; }); }
            "set_fill_opacity" => { let x = self.place_nombre(a, "opacity", 1.0)?.clamp(0.0, 1.0); self.monde.styles(i, |s| s.opacite_fond = x); }
            "set_stroke_opacity" => { let v = a.prend("opacity").unwrap_or(Valeur::Ent(1)); self.opacite_trait(i, &v)?; }
            "fade" => { let x = 1.0 - self.place_nombre(a, "darkness", 0.5)?; for j in self.monde.famille(i) { self.monde.attenue(j, x); } }
            "fade_to" => { let v = a.prend("color").unwrap_or(Valeur::Rien); let c = self.couleur(&v)?; let t = self.place_nombre(a, "alpha", 0.5)? as f32; self.monde.styles(i, |s| s.recolore(|x| crate::couleurs::melange(x, c, t))); }
            "set_style" => self.habille(i, a)?,
            "match_color" => { let o = self.arg_objet(a, "mobject")?; let c = self.teinte_vue(o); self.colorie(i, &[c], true, true); }
            "match_style" => { let o = self.arg_objet(a, "vmobject")?; let s = self.monde.traces(o).first().map_or(self.monde.o(o).style, |j| self.monde.o(*j).style); self.monde.styles(i, |x| *x = s); }
            "couche" => {
                let v = a.prend("nom").unwrap_or(Valeur::Rien);
                let nom = self.chaine(&v)?;
                let Some(z) = super::graphes::couche(&nom) else { return self.faute(format!("La couche « {nom} » n'existe pas. Du fond vers le lecteur : {}.", super::graphes::COUCHES.map(|x| x.0).join(", "))) };
                for j in self.monde.famille(i) { self.monde.m(j).z = z; }
            }
            "set_z_index" => { let z = self.place_nombre(a, "z_index_value", 0.0)?; for j in self.monde.famille(i) { self.monde.m(j).z = z; } }
            "set_color_by_tex" => { let t = a.prend("tex").unwrap_or(Valeur::Rien); let t = self.chaine(&t)?; let c = a.prend("color").unwrap_or(Valeur::Rien); let c = self.couleur(&c)?; self.teinte_morceaux(i, &t, c); }
            "set_color_by_tex_to_color_map" | "set_color_by_t2c" => { let Some(Valeur::Dict(d)) = a.prend("texs_to_color_map").or_else(|| a.nomme("t2c")) else { return self.faute("Un dictionnaire {tex: couleur} est attendu.") }; let l = d.borrow().paires(); for (t, c) in l { let (t, c) = (self.chaine(&t)?, self.couleur(&c)?); self.teinte_morceaux(i, &t, c); } }
            "get_part_by_tex" => { let t = a.prend("tex").unwrap_or(Valeur::Rien); let t = self.chaine(&t)?; return match self.morceaux(i, &t).first() { Some(j) => Ok(Valeur::Objet(*j)), None => self.faute(format!("« {t} » n'apparaît pas dans cette formule.")) }; }
            "get_parts_by_tex" => { let t = a.prend("tex").unwrap_or(Valeur::Rien); let t = self.chaine(&t)?; let l = self.morceaux(i, &t); return Ok(Valeur::Objet(self.groupe(l))); }
            "index_of_part" | "index" => { let o = self.arg_objet(a, "part")?; return match self.numeros(i).iter().position(|x| *x == o) { Some(k) => Ok(Valeur::Ent(k as i64)), None => self.faute("Cet élément n'est pas dans le groupe.") }; }
            "index_of_part_by_tex" => { let t = a.prend("tex").unwrap_or(Valeur::Rien); let t = self.chaine(&t)?; let j = self.morceaux(i, &t); return match j.first().and_then(|j| self.numeros(i).iter().position(|x| x == j)) { Some(k) => Ok(Valeur::Ent(k as i64)), None => self.faute(format!("« {t} » n'est pas un morceau de cette formule.")) }; }

            /* ---------- copier, sauver ---------- */
            "copy" => return Ok(Valeur::Objet(self.monde.copie(i))),
            "become" => {
                let o = self.arg_objet(a, "mobject")?;
                let garde: Vec<bool> = ["match_height", "match_width", "match_center", "stretch"].iter().map(|k| self.arg_vrai(a, k, false)).collect();
                let (t, c) = (self.monde.taille(i), self.monde.centre(i));
                self.monde.devient(i, o);
                let mut v = Args::default();
                if garde[3] { self.ajuste(i, 0, t[0], true, &mut v)?; self.ajuste(i, 1, t[1], true, &mut v)?; } else { if garde[1] { self.ajuste(i, 0, t[0], false, &mut v)?; } if garde[0] { self.ajuste(i, 1, t[1], false, &mut v)?; } }
                if garde[2] { self.monde.va(i, c); }
            }
            "match_points" => { let o = self.arg_objet(a, "vmobject")?; self.monde.m(i).points = self.monde.o(o).points.clone(); }
            "save_state" => { let c = self.monde.copie(i); self.monde.m(i).sauvegarde = Some(c); }
            "restore" => match self.monde.o(i).sauvegarde { Some(c) => self.monde.devient(i, c), None => return self.faute("Rien à rétablir : appelez d'abord save_state.") },
            "generate_target" => { let c = self.monde.copie(i); self.monde.m(i).cible = Some(c); return Ok(Valeur::Objet(c)); }

            /* ---------- groupes ---------- */
            "add" | "append" if self.monde.o(i).classe == "ValueTracker" => { let v = self.place_nombre(a, "d", 0.0)?; self.monde.m(i).valeur += v; }
            "add" | "append" | "add_to_back" => { let l = self.objets(a)?; if l.iter().any(|j| self.monde.famille(*j).contains(&i)) { return self.faute("Un groupe ne peut pas se contenir lui-même."); } self.reclasse(i, |e| { e.retain(|x| !l.contains(x)); if n == "add_to_back" { e.splice(0..0, l); } else { e.extend(l); } }); }
            "remove" => { let l = self.objets(a)?; self.reclasse(i, |e| e.retain(|x| !l.contains(x))); }
            "invert" => { a.prend("recursive"); self.reclasse(i, |e| e.reverse()); }
            "shuffle" | "shuffle_submobjects" => { a.prend("recursive"); let mut e = self.numeros(i); for k in (1..e.len()).rev() { let j = (self.hasard() * (k + 1) as f64) as usize; e.swap(k, j.min(k)); } self.monde.m(i).enfants = e; }
            "sort" | "sort_submobjects" => { let f = a.prend("point_to_num_func"); let g = a.prend("submob_func"); let mut l = Vec::new(); for j in self.numeros(i) { let v = match (&g, &f) { (Some(g), _) => { let v = self.rappelle(g, vec![Valeur::Objet(j)])?; self.nombre(&v)? } (_, Some(f)) if !matches!(f, Valeur::Rien) => { let c = self.monde.centre(j); let v = self.rappelle(f, vec![vecteur(c)])?; self.nombre(&v)? } _ => self.monde.centre(j)[0] }; l.push((v, j)); } l.sort_by(|a, b| a.0.total_cmp(&b.0)); self.monde.m(i).enfants = l.into_iter().map(|x| x.1).collect(); }
            "get_family" | "submobject_family" => return Ok(liste(self.monde.famille(i).into_iter().map(Valeur::Objet).collect())),
            "family_members_with_points" => return Ok(liste(self.monde.traces(i).into_iter().map(Valeur::Objet).collect())),
            "split" => return Ok(liste(self.numeros(i).into_iter().map(Valeur::Objet).collect())),
            "add_background_rectangle" | "add_background_rectangle_to_submobjects" => {
                let l = if n.ends_with("submobjects") { self.numeros(i) } else { vec![i] };
                let (c, o, m) = (a.nomme("color"), self.arg_nombre(a, "opacity", 0.75)?, self.arg_nombre(a, "buff", 0.0)?);
                let c = match c { Some(v) if !matches!(v, Valeur::Rien) => self.couleur(&v)?, _ => self.fond };
                for j in l { let (t, p) = (self.monde.taille(j), self.monde.centre(j)); let mut r = self.vierge("Rectangle", rectangle(t[0] + 2.0 * m, t[1] + 2.0 * m)); r.style = crate::scene::objet::Style { trait_: c, epaisseur: 0.0, opacite: 0.0, fond: c, opacite_fond: o, ..Default::default() }; let r = self.monde.ajoute(r); self.monde.deplace(r, p); self.reclasse(j, |e| e.insert(0, r)); self.pose_attribut_de(j, "background_rectangle", Valeur::Objet(r)); }
            }

            /* ---------- mesurer ---------- */
            "get_center" => return point(self.monde.centre(i)),
            "get_top" => return point(self.monde.critique(i, HAUT)),
            "get_bottom" => return point(self.monde.critique(i, BAS)),
            "get_left" => return point(self.monde.critique(i, GAUCHE)),
            "get_right" => return point(self.monde.critique(i, DROITE)),
            "get_zenith" => return point(self.monde.critique(i, DEVANT)),
            "get_nadir" => return point(self.monde.critique(i, [0.0, 0.0, -1.0])),
            "get_corner" | "get_edge_center" | "get_critical_point" => { let d = self.place_point(a, "direction", O)?; return point(self.monde.critique(i, d)); }
            "get_boundary_point" => { let d = self.place_point(a, "direction", O)?; let mut m = (f64::NEG_INFINITY, O); for j in self.monde.traces(i) { for c in self.monde.o(j).points.chunks_exact(4) { for p in [c[0], c[3]] { let s = geo::scalaire(p, d); if s > m.0 { m = (s, p); } } } } return point(m.1); }
            "get_x" | "get_y" | "get_z" | "get_coord" => { let k = match n { "get_x" => 0, "get_y" => 1, "get_z" => 2, _ => Self::axe_ou(a.prend("dim")).unwrap_or(0) }; let d = self.place_point(a, "direction", O)?; return nombre(self.monde.critique(i, d)[k]); }
            "get_width" => return nombre(self.monde.taille(i)[0]),
            "get_height" => return nombre(self.monde.taille(i)[1]),
            "get_color" => return Ok(Valeur::Couleur(self.teinte_vue(i))),
            "get_fill_color" => return Ok(Valeur::Couleur(self.monde.o(i).style.fond)),
            "get_stroke_color" => return Ok(Valeur::Couleur(self.monde.o(i).style.trait_)),
            "get_fill_opacity" => return nombre(self.monde.o(i).style.opacite_fond),
            "get_stroke_opacity" => return nombre(self.monde.o(i).style.opacite),
            "get_stroke_width" => return nombre(self.monde.o(i).style.epaisseur),
            "get_center_of_mass" => { let l: Vec<P3> = self.monde.traces(i).into_iter().flat_map(|j| self.monde.o(j).points.chunks_exact(4).map(|c| c[0]).collect::<Vec<_>>()).collect(); return point(fois(l.iter().fold(O, |s, p| plus(s, *p)), 1.0 / l.len().max(1) as f64)); }
            "get_arc_center" => { let p = self.monde.o(i).points.clone(); if p.len() < 4 { return point(self.monde.centre(i)); } let c = &p[..4]; let (u, v) = (geo::normale(moins(c[1], c[0])), geo::normale(moins(c[3], c[2]))); return point(self.croisement(c[0], plus(c[0], u), c[3], plus(c[3], v))?); }
            "get_start" => return point(self.extremites(i).0),
            "get_end" => return point(self.extremites(i).1),
            "get_start_and_end" => { let (p, q) = self.extremites(i); return Ok(tuple(vec![vecteur(p), vecteur(q)])); }
            "get_midpoint" => return point(self.sur(i, 0.5).map_or(O, |x| x.0)),
            "get_vector" => { let (p, q) = self.extremites(i); return point(moins(q, p)); }
            "get_unit_vector" => { let (p, q) = self.extremites(i); return point(unitaire(moins(q, p))); }
            "get_angle" => { let (p, q) = self.extremites(i); return nombre(geo::angle_de(moins(q, p))); }
            "get_slope" => { let (p, q) = self.extremites(i); if (q[0] - p[0]).abs() < 1e-12 { return self.faute("Une droite verticale n'a pas de pente."); } return nombre((q[1] - p[1]) / (q[0] - p[0])); }
            "get_length" => { let (p, q) = self.extremites(i); return nombre(distance(p, q)); }
            "get_projection" => { let x = self.place_point(a, "point", O)?; let (p, q) = self.extremites(i); let u = unitaire(moins(q, p)); return point(plus(p, fois(u, geo::scalaire(moins(x, p), u)))); }
            "get_value" => { let o = self.monde.o(i); if o.classe == "Angle" { let k = self.arg_vrai(a, "degrees", false); let v = self.monde.o(i).valeur; return nombre(if k { v.to_degrees() } else { v }); } if let (Some(p), "ValueTracker") = (o.points.first(), o.classe) { return Ok(Valeur::Complexe(p[0], p[1])); } if let Some(Valeur::Objet(t)) = self.attr(i, "tracker") { return nombre(self.monde.o(t).valeur); } return nombre(o.valeur); }
            "point_from_proportion" => { let t = self.place_nombre(a, "alpha", 0.0)?; return match self.sur(i, t) { Some((p, _)) => point(p), None => self.faute("Cet objet n'a pas de tracé.") }; }
            "proportion_from_point" => { let p = self.place_point(a, "point", O)?; let l: Vec<P3> = self.monde.traces(i).into_iter().flat_map(|j| (*self.monde.o(j).points).clone()).collect(); let mut m = (f64::INFINITY, 0.0); for k in 0..=400 { let t = f64::from(k) / 400.0; if let Some((q, _)) = geo::point_a(&l, t) { let d = distance(p, q); if d < m.0 { m = (d, t); } } } return nombre(m.1); }
            "point_at_angle" => { let t = self.place_nombre(a, "angle", 0.0)?; let c = self.monde.centre(i); let d = [t.cos(), t.sin(), 0.0]; let mut m = (f64::NEG_INFINITY, c); for k in 0..720 { if let Some((q, _)) = self.sur(i, f64::from(k) / 720.0) { let s = geo::scalaire(unitaire(moins(q, c)), d); if s > m.0 { m = (s, q); } } } return point(m.1); }
            "get_point_from_function" => { let v = a.prend("t").unwrap_or(Valeur::Rien); let x = self.nombre(&v)?; return point(self.point_courbe(None, i, x)?); }
            "underlying_function" => { let Donnees::Courbe(c) = self.monde.o(i).donnees.clone() else { return self.faute("Ce n'est pas une courbe.") }; return self.appelle(&c.f, std::mem::take(a)); }
            "get_vertices" | "get_anchors" => { let l = &self.monde.o(i).points; let mut r: Vec<Valeur> = Vec::new(); for s in geo::sous_chemins(l) { let l = &l[s]; r.extend(l.chunks_exact(4).map(|c| vecteur(c[0]))); if n == "get_anchors" || distance(l[0], l[l.len() - 1]) > 1e-6 { r.push(vecteur(l[l.len() - 1])); } } return Ok(liste(r)); }
            "get_all_points" | "get_points" => return Ok(liste(self.monde.traces(i).into_iter().flat_map(|j| self.monde.o(j).points.iter().map(|p| vecteur(*p)).collect::<Vec<_>>()).collect())),
            "get_num_points" => return Ok(Valeur::Ent(self.monde.o(i).points.len() as i64)),
            "get_tex_string" | "get_tex_part" => return Ok(Valeur::Texte(self.monde.o(i).tex.clone().unwrap_or_default())),
            "has_tip" => return Ok(Valeur::Bool(self.numeros(i).iter().any(|j| self.monde.o(*j).classe == "ArrowTip"))),
            "get_tip" => { return match self.numeros(i).into_iter().find(|j| self.monde.o(*j).classe == "ArrowTip") { Some(j) => Ok(Valeur::Objet(j)), None => self.faute("Cet objet n'a pas de pointe.") }; }
            "get_tips" => { let l = self.numeros(i).into_iter().filter(|j| self.monde.o(*j).classe == "ArrowTip").collect(); return Ok(Valeur::Objet(self.groupe(l))); }
            "get_direction" => return Ok(self.attr(i, "_direction").unwrap_or_else(|| vecteur(BAS))),

            /* ---------- segments ---------- */
            "add_tip" => { let l = self.arg_nombre(a, "tip_length", 0.35)?; let forme = self.forme_pointe(a)?; for k in ["tip", "tip_width"] { a.nomme(k); } let debut = self.arg_vrai(a, "at_start", false); self.met_pointe_de(i, l, debut, &forme); }
            "put_start_and_end_on" | "put_start_and_end_on_with_projection" => { let (p, q) = (self.place_point(a, "start", O)?, self.place_point(a, "end", O)?); self.pose_bouts(i, p, q); }
            "set_length" => { let l = self.place_nombre(a, "length", 1.0)?; let (p, q) = self.extremites(i); let (c, u) = (geo::entre(p, q, 0.5), unitaire(moins(q, p))); self.pose_bouts(i, moins(c, fois(u, l / 2.0)), plus(c, fois(u, l / 2.0))); }
            "set_angle" => { let t = self.place_nombre(a, "angle", 0.0)?; let (p, q) = self.extremites(i); let c = match a.nomme("about_point") { Some(v) if !matches!(v, Valeur::Rien) => self.point(&v)?, _ => p }; let d = t - geo::angle_de(moins(q, p)); self.monde.tourne(i, d, DEVANT, c); }
            "put_at_tip" => { let e = self.arg_objet(a, "mob")?; let m = self.arg_nombre(a, "buff", 0.1)?; self.au_bout(i, e, m)?; }
            "fade_all_but" => { let v = a.prend("index_or_string").unwrap_or(Valeur::Ent(0)); let k = self.arg_nombre(a, "opacity", 0.5)?; let l = self.numeros(i); let garde = match &v { Valeur::Texte(t) => l.iter().position(|j| self.monde.o(*j).tex.as_deref() == Some(&**t)).ok_or(()).or_else(|()| self.faute(format!("La liste n'a pas de ligne « {t} ».")))?, v => self.rang(v, l.len())? }; for (r, j) in l.into_iter().enumerate() { let x = if r == garde { 1.0 } else { k }; for e in self.monde.traces(j) { self.monde.m(e).style.opacite_fond = x; } } }
            "change_layout" => self.change_disposition(i, a)?,
            "get_text_label" | "get_text" | "get_tex" => {
                let l = std::mem::take(&mut a.p).iter().map(|v| self.chaine(v)).collect::<Res<Vec<_>>>()?;
                let m = self.arg_nombre(a, "buff", 0.1)?;
                if self.monde.o(i).classe != "Brace" { return Ok(Valeur::Texte(self.monde.o(i).tex.clone().unwrap_or_default())); }
                let e = self.formule(&l, 48.0, n != "get_tex")?;
                self.au_bout(i, e, m)?;
                return Ok(Valeur::Objet(e));
            }
            "change_label" => { let Some(Valeur::Objet(b)) = self.attr(i, "brace") else { return self.faute("Cet objet n'a pas d'étiquette.") }; let l = std::mem::take(&mut a.p).iter().map(|v| self.chaine(v)).collect::<Res<Vec<_>>>()?; let e = self.formule(&l, 48.0, false)?; self.au_bout(b, e, 0.1)?; self.monde.m(i).enfants = vec![b, e]; self.pose_attribut_de(i, "label", Valeur::Objet(e)); }

            /* ---------- suiveurs et valeurs ---------- */
            "add_updater" => {
                let f = a.prend("update_function").unwrap_or(Valeur::Rien);
                let Some(dt) = self.attend_dt(&f) else { return self.faute("add_updater attend une fonction.") };
                a.prend("index");
                let vite = self.arg_vrai(a, "call_updater", false);
                self.monde.m(i).suiveurs.push((f.clone(), dt));
                self.suivis.push((i, self.ligne));
                if vite { let mut l = vec![moi.clone()]; if dt { l.push(Valeur::Reel(0.0)); } self.rappelle(&f, l)?; }
            }
            "remove_updater" => { let f = a.prend("update_function").unwrap_or(Valeur::Rien); self.monde.m(i).suiveurs.retain(|(g, _)| !g.meme(&f)); }
            "clear_updaters" => { a.prend("recursive"); for j in self.monde.famille(i) { if !self.monde.o(j).suiveurs.is_empty() { self.monde.m(j).suiveurs.clear(); } } }
            "suspend_updating" | "resume_updating" => { a.prend("recursive"); let v = Valeur::Bool(n == "suspend_updating"); for j in self.monde.famille(i) { self.pose_attribut_de(j, "_suspendu", v.clone()); } }
            "update" => { let dt = self.place_nombre(a, "dt", 0.0)?; for j in self.monde.famille(i) { self.suit(j, Some(dt))?; } }
            "get_updaters" => return Ok(liste(self.monde.o(i).suiveurs.iter().map(|x| x.0.clone()).collect())),
            "has_time_based_updater" => return Ok(Valeur::Bool(self.monde.o(i).suiveurs.iter().any(|x| x.1))),
            "set_value" | "increment_value" => {
                let v = a.prend(if n == "set_value" { "value" } else { "d_value" }).unwrap_or(Valeur::Ent(0));
                if let Some(Valeur::Objet(t)) = self.attr(i, "tracker") { let x = self.nombre(&v)?; self.monde.m(t).valeur = x; return Ok(moi); }
                let plus_ = if n == "set_value" { 0.0 } else { 1.0 };
                let complexe = self.monde.o(i).classe == "ValueTracker" && !self.monde.o(i).points.is_empty();
                if complexe { let p = self.point(&if let Valeur::Complexe(..) = v { v } else { Valeur::Complexe(self.nombre(&v)?, 0.0) })?; let q = self.monde.o(i).points[0]; self.monde.m(i).points = Rc::new(vec![plus(p, fois(q, plus_))]); } else { let x = self.nombre(&v)? + plus_ * self.monde.o(i).valeur; self.ecrit_nombre(i, x)?; }
            }

            /* ---------- tracés point par point ---------- */
            "set_points_as_corners" | "set_points_smoothly" | "add_points_as_corners" => {
                let mut l = self.liste_points(a)?;
                let depart = self.monde.o(i).points.last().copied().filter(|_| n == "add_points_as_corners");
                if let Some(p) = depart { l.insert(0, p); }
                let t = if n == "set_points_smoothly" { geo::lisse(&l) } else { geo::brisee(&l, false) };
                if n.starts_with("set") { self.monde.m(i).points = Rc::new(t); } else { self.ajoute_chemin(i, t); }
            }
            "set_points" if matches!(self.monde.o(i).donnees, Donnees::Maille(_)) => { let v = a.prend("points").unwrap_or(Valeur::Rien); self.pose_maillage(i, "points", &v)?; }
            "set_points" | "append_points" => { let l = self.liste_points(a)?; if l.len() % 4 != 0 { return self.faute("Un tracé compte quatre points par courbe : départ, deux poignées, arrivée."); } if n == "set_points" { self.monde.m(i).points = Rc::new(l); } else { self.ajoute_chemin(i, l); } }
            "append_vectorized_mobject" => { let o = self.arg_objet(a, "vectorized_mobject")?; let l = (*self.monde.o(o).points).clone(); self.ajoute_chemin(i, l); }
            "start_new_path" => { let p = self.place_point(a, "point", O)?; self.ajoute_chemin(i, [p]); }
            "add_line_to" => { let q = self.place_point(a, "point", O)?; let p = self.dernier(i)?; self.ajoute_chemin(i, geo::segment(p, q)); }
            "add_cubic_bezier_curve_to" => { let p = self.dernier(i)?; let l = [self.place_point(a, "handle1", O)?, self.place_point(a, "handle2", O)?, self.place_point(a, "anchor", O)?]; self.ajoute_chemin(i, [p, l[0], l[1], l[2]]); }
            "add_quadratic_bezier_curve_to" => { let p = self.dernier(i)?; let (h, q) = (self.place_point(a, "handle", O)?, self.place_point(a, "anchor", O)?); self.ajoute_chemin(i, [p, geo::entre(p, h, 2.0 / 3.0), geo::entre(q, h, 2.0 / 3.0), q]); }
            "add_smooth_curve_to" => { let p = self.dernier(i)?; let l = self.monde.o(i).points.clone(); let q = self.point(&a.p.pop().unwrap_or(Valeur::Rien))?; let h = if l.len() >= 4 { moins(fois(p, 2.0), l[l.len() - 2]) } else { p }; self.ajoute_chemin(i, [p, h, geo::entre(q, h, 0.5), q]); }
            "close_path" => { let l = self.monde.o(i).points.clone(); if let Some(s) = geo::sous_chemins(&l).last() && distance(l[s.start], l[s.end - 1]) > 1e-9 { self.ajoute_chemin(i, geo::segment(l[s.end - 1], l[s.start])); } }
            "clear_points" | "reset_points" | "init_points" => self.monde.m(i).points = Rc::default(),
            "reverse_direction" | "reverse_points" => for j in self.monde.traces(i) { let mut l = (*self.monde.o(j).points).clone(); l.reverse(); self.monde.m(j).points = Rc::new(l); },
            "make_smooth" | "make_jagged" => for j in self.monde.traces(i) { let l = self.monde.o(j).points.clone(); let mut r = Vec::new(); for s in geo::sous_chemins(&l) { let l = &l[s]; let mut p: Vec<P3> = l.chunks_exact(4).map(|c| c[0]).collect(); p.push(l[l.len() - 1]); r.extend(if n == "make_smooth" { geo::lisse(&p) } else { geo::brisee(&p, false) }); } self.monde.m(j).points = Rc::new(r); },
            "insert_n_curves" => { let v = a.prend("n").unwrap_or(Valeur::Ent(0)); let k = self.compte(&v, 2000)?; for j in self.monde.traces(i) { let l = geo::insere(k, &self.monde.o(j).points); self.monde.m(j).points = Rc::new(l); } }
            "round_corners" => { let r = self.place_nombre(a, "radius", 0.5)?; for k in ["evenly_distribute_anchors", "components_per_rounded_corner"] { a.nomme(k); } for j in self.monde.traces(i) { let l = arrondit(&self.monde.o(j).points, r.abs()); self.monde.m(j).points = Rc::new(l); } }
            "get_subcurve" => { let (x, y) = (self.place_nombre(a, "a", 0.0)?, self.place_nombre(a, "b", 1.0)?); let c = self.monde.copie(i); let l = geo::portion(&self.monde.o(c).points, x, y); self.monde.m(c).points = Rc::new(l); return Ok(Valeur::Objet(c)); }
            "pointwise_become_partial" => { let o = self.arg_objet(a, "vmobject")?; let (x, y) = (self.place_nombre(a, "a", 0.0)?, self.place_nombre(a, "b", 1.0)?); let l = geo::portion(&self.monde.o(o).points, x, y); self.monde.m(i).points = Rc::new(l); }
            "apply_function" | "apply_complex_function" | "apply_function_to_position" => {
                let f = a.prend("function").unwrap_or(Valeur::Rien);
                a.nomme("about_point");
                a.nomme("about_edge");
                let f = if n == "apply_complex_function" { Valeur::Methode(Rc::new((f, "__complexe".into()))) } else { f };
                if n.ends_with("position") { let c = self.monde.centre(i); let v = self.rappelle(&f, vec![vecteur(c)])?; let p = self.point(&v)?; self.monde.va(i, p); return Ok(moi); }
                let mut f = Releve::new(self, &f, &[Entree::Point], Sortie::Point);
                for j in self.monde.traces(i) { let l = self.monde.o(j).points.clone(); let mut r = Vec::with_capacity(l.len()); for p in l.iter() { r.push(f.sure(self, p)?); } self.monde.m(j).points = Rc::new(r); }
            }
            "apply_matrix" => { let v = a.prend("matrix").unwrap_or(Valeur::Rien); let m = self.matrice3(&v)?; let c = match a.nomme("about_point") { Some(v) if !matches!(v, Valeur::Rien) => self.point(&v)?, _ => match a.nomme("about_edge") { Some(v) if !matches!(v, Valeur::Rien) => self.monde.critique(i, self.point(&v)?), _ => O } }; self.monde.applique(i, |p| applique3(&m, p, c)); }

            /* ---------- espace ---------- */
            "set_shade_in_3d" => { a.p.clear(); }
            "fix_in_frame" => for j in self.monde.famille(i) { self.monde.m(j).fixe = Fixe::Cadre; },
            "etiquette" => for j in self.monde.famille(i) { self.monde.m(j).etiquette = true; },
            "fix_orientation" => for j in self.monde.famille(i) { self.monde.m(j).fixe = Fixe::Orientation; },
            "set_fill_by_checkerboard" => { let mut l = Vec::new(); for v in std::mem::take(&mut a.p) { l.push(self.couleur(&v)?); } let o = a.nomme("opacity"); if let Some(o) = o { let x = self.nombre(&o)?; self.monde.styles(i, |s| s.opacite_fond = x); } if !l.is_empty() { for j in self.numeros(i) { let k = self.monde.o(j).valeur as usize; self.monde.m(j).style.fond = l[k % l.len()]; } } }
            "set_fill_by_value" => {
                let axes = self.arg_objet(a, "axes")?;
                let l = match a.prend("colorscale").or_else(|| a.nomme("colors")) { Some(v) => self.elements(&v)?, None => vec![] };
                let axe = Self::axe_ou(a.nomme("axis")).unwrap_or(2);
                let mut teintes = Vec::new();
                for v in &l { teintes.push(self.couleur(v)?); }
                // Une surface lisse prend une teinte par sommet.
                for j in self.monde.famille(i) {
                    let Donnees::Maille(m) = self.monde.o(j).donnees.clone() else { continue };
                    if teintes.is_empty() { continue; }
                    let v: Vec<f64> = self.monde.o(j).points.iter().map(|p| self.monde.p2c(axes, *p)[axe]).collect();
                    let (bas, haut) = v.iter().filter(|x| x.is_finite()).fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), x| (a.min(*x), b.max(*x)));
                    let l = v.iter().map(|x| degrade(&teintes, if x.is_finite() { (x - bas) / (haut - bas).max(1e-9) } else { 0.0 })).collect();
                    self.monde.m(j).donnees = Donnees::Maille(Rc::new(crate::scene::objet::Maille { teintes: Some(Rc::new(l)), ..(*m).clone() }));
                }
                let e: Vec<Id> = self.monde.traces(i).into_iter().filter(|j| !matches!(self.monde.o(*j).donnees, Donnees::Maille(_))).collect();
                let v: Vec<f64> = e.iter().map(|j| self.monde.p2c(axes, self.monde.centre(*j))[axe]).collect();
                let (m, x) = (v.iter().copied().fold(f64::INFINITY, f64::min), v.iter().copied().fold(f64::NEG_INFINITY, f64::max));
                if !teintes.is_empty() { for (j, y) in e.into_iter().zip(v) { self.monde.m(j).style.fond = degrade(&teintes, (y - m) / (x - m).max(1e-9)); } }
            }
            "auto_zoom" => { let l = self.objets(a)?; let m = self.arg_nombre(a, "margin", 0.5)?; let g = self.groupe(l); if let Some((p, q)) = self.monde.boite(g) { let r = ((q[0] - p[0] + m) / self.cadre[0]).max((q[1] - p[1] + m) / self.cadre[1]); let w = self.cadre[0] * r; let mut v = Args::default(); self.ajuste(i, 0, w, false, &mut v)?; self.monde.va(i, geo::entre(p, q, 0.5)); } }
            "set" => { for (k, v) in std::mem::take(&mut a.n) { self.pose_attribut(&moi, &k, v)?; } }
            "set_sheen" => { let x = self.place_nombre(a, "factor", 0.0)?; let d = self.place_point(a, "direction", [-1.0, 1.0, 0.0])?; self.lustre(i, x); self.sens_degrade(i, d); }
            "set_sheen_direction" => { let d = self.place_point(a, "direction", [-1.0, 1.0, 0.0])?; self.monde.styles(i, |s| { s.nuance(); }); self.sens_degrade(i, d); }
            "set_glow" => { let (l, f) = (self.place_nombre(a, "width", 0.35)?, self.place_nombre(a, "opacity", 0.6)?); self.eclaire(i, l, f); }
            "apply_over_attr_arrays" | "add_to_family" => { *a = Args::default(); self.avise(format!("« {n} » n'a pas d'effet ici.")); }
            "divide_vertically" | "divide_horizontally" => return self.partage(i, n == "divide_vertically", a),

            /* ---------- rouages du moteur ---------- */
            "__derivee" => { let v = a.p.pop().unwrap_or(Valeur::Rien); let x = self.nombre(&v)?; return nombre(self.pente(i, x)?); }
            "__variable" => { let g = a.p.pop().unwrap_or(Valeur::Rien); let g = self.objet(&g)?; if let Some(Valeur::Objet(t)) = self.attr(g, "tracker") { let v = self.monde.o(t).valeur; if v != self.monde.o(i).valeur { self.ecrit_nombre(i, v)?; } } }
            _ if n.starts_with("__primitive:") => { let v = a.p.pop().unwrap_or(Valeur::Rien); let x = self.nombre(&v)?; let y0: f64 = n[12..].parse().unwrap_or(0.0); return nombre(y0 + self.integrale(i, 0.0, x)?); }
            _ => {
                if let Some(v) = self.attr(i, n) { return self.appelle(&v, std::mem::take(a)); }
                if let Some(v) = self.methode_plus(i, n, a)? { return Ok(v); }
                let c = self.monde.o(i).classe;
                return self.inconnu(n, c);
            }
        }
        Ok(moi)
    }
    fn inconnu<T>(&self, n: &str, de: &str) -> Res<T> {
        let ecart = |x: &str| { let (mut c, mut d) = (0, 0); for (p, q) in x.chars().zip(n.chars()) { if p == q { c += 1; } else { d += 1; } } (c, d + x.len().abs_diff(n.len())) };
        match METHODES.iter().chain(super::complements::METHODES).map(|x| (ecart(x), x)).filter(|((c, d), _)| (1..=2).contains(d) && *c >= 3).min_by_key(|x| x.0.1) { Some((_, x)) => self.faute(format!("« {n} » n'existe pas pour {de}. Vouliez-vous dire « {x} » ?")), None => self.faute(format!("« {n} » n'existe pas pour {de}, ou n'est pas encore pris en charge.")) }
    }
    /// Couleur que l'on voit : celle du premier tracé, bord ou fond.
    /// Liseré peint sous l'objet, de la couleur du fond par défaut.
    fn lisere(&mut self, i: Id, a: &mut Args) -> Res<()> {
        let teinte = match a.prend("color") { Some(Valeur::Rien) | None => self.fond, Some(v) => self.couleur(&v)? };
        let l = crate::scene::objet::Lisere { teinte, epaisseur: self.place_nombre(a, "width", 3.0)?.max(0.0), opacite: self.place_nombre(a, "opacity", 1.0)?.clamp(0.0, 1.0) };
       
        self.monde.styles(i, |s| s.lisere = Some(l));
        Ok(())
    }
    pub fn teinte_vue(&self, i: Id) -> crate::couleurs::Couleur { let s = self.monde.traces(i).first().map_or(self.monde.o(i).style, |j| self.monde.o(*j).style); if s.epaisseur * s.opacite > 0.0 { s.trait_ } else { s.fond } }
    pub fn matrice3(&self, v: &Valeur) -> Res<[P3; 3]> {
        let m = matrice(v).filter(|m| (2..=3).contains(&m.len()) && m[0].len() == m.len());
        let Some(m) = m else { return self.faute("Une matrice 2×2 ou 3×3 est attendue.") };
        let mut r = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
        for (i, l) in m.iter().enumerate() { for (j, x) in l.iter().enumerate() { r[i][j] = *x; } }
        Ok(r)
    }

    fn methode_tableau(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let Donnees::Tableau { lignes, colonnes } = self.monde.o(i).donnees else { return Ok(None) };
        let e = self.numeros(self.numeros(i)[0]);
        let place = |m: &Machine, v: Option<Valeur>| -> Res<Option<(usize, usize)>> { match v { Some(v) if !matches!(v, Valeur::Rien) => { let l = v.nombres().unwrap_or_default(); if l.len() != 2 || l[0] < 1.0 || l[1] < 1.0 || l[0] > lignes as f64 || l[1] > colonnes as f64 { return m.faute(format!("Une case (ligne, colonne) de (1, 1) à ({lignes}, {colonnes}) est attendue.")); } Ok(Some((l[0] as usize - 1, l[1] as usize - 1))) } _ => Ok(None) } };
        let par_ligne = |m: &mut Machine| { let l = (0..lignes).map(|r| m.groupe(e[r * colonnes..(r + 1) * colonnes].to_vec())).collect(); m.groupe(l) };
        let par_colonne = |m: &mut Machine| { let l = (0..colonnes).map(|c| m.groupe((0..lignes).map(|r| e[r * colonnes + c]).collect())).collect(); m.groupe(l) };
        Ok(Some(match n {
            "get_entries" | "get_entries_without_labels" => match place(self, a.prend("pos"))? { Some((l, c)) => Valeur::Objet(e[l * colonnes + c]), None => Valeur::Objet(self.numeros(i)[0]) },
            "create" => {
                let p = self.numeros(i);
                let rang = self.place_nombre(a, "lag_ratio", 1.0)?;
                let mut faits = Vec::new();
                for (n, j) in [("Create", p[1]), ("Write", p[0])] { faits.push(self.interne(&n.into(), &mut Args::place(vec![Valeur::Objet(j)]))?); }
                let mut b = Args { p: faits, n: vec![("lag_ratio".into(), Valeur::Reel(rang))] };
                b.n.append(&mut a.n);
                self.interne(&"AnimationGroup".into(), &mut b)?
            }
            "get_rows" | "get_mob_matrix" => Valeur::Objet(par_ligne(self)),
            "get_columns" => Valeur::Objet(par_colonne(self)),
            "get_row_labels" => { let g = par_colonne(self); Valeur::Objet(self.numeros(g)[0]) }
            "get_col_labels" | "get_labels" => { let g = par_ligne(self); Valeur::Objet(self.numeros(g)[0]) }
            "get_brackets" if self.monde.o(i).classe == "Matrix" => Valeur::Objet(self.numeros(i)[1]),
            "get_horizontal_lines" | "get_vertical_lines" => { let t = self.numeros(self.numeros(i)[1]); let l = t.into_iter().filter(|j| { let s = self.monde.taille(*j); (s[0] > s[1]) == (n == "get_horizontal_lines") }).collect(); Valeur::Objet(self.groupe(l)) }
            "set_row_colors" | "set_column_colors" => { let g = if n == "set_row_colors" { par_ligne(self) } else { par_colonne(self) }; for (v, j) in std::mem::take(&mut a.p).iter().zip(self.numeros(g)) { let c = self.couleurs(v)?; self.colorie(j, &c, true, true); } Valeur::Objet(i) }
            "get_cell" | "get_highlighted_cell" | "add_highlighted_cell" => {
                let (l, c) = place(self, a.prend("pos"))?.unwrap_or((0, 0));
                // La case va jusqu'au milieu de l'espace qui la sépare des voisines, ou du bord du tableau.
                let (p, q) = self.monde.boite(i).unwrap_or((O, O));
                let bornes = |m: &Machine, k: usize| -> (f64, f64) {
                    let t = m.numeros(m.numeros(i)[1]);
                    let mut x: Vec<f64> = t.iter().filter(|j| { let s = m.monde.taille(**j); (s[1] > s[0]) == (k == 0) }).map(|j| m.monde.centre(*j)[k]).collect();
                    x.extend([p[k], q[k]]);
                    x.sort_by(f64::total_cmp);
                    x.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
                    let r = if k == 0 { c } else { x.len() - 2 - l.min(x.len() - 2) };
                    (x[r.min(x.len() - 2)], x[(r + 1).min(x.len() - 1)])
                };
                let ((x0, x1), (y0, y1)) = (bornes(self, 0), bornes(self, 1));
                let k = self.trace("Rectangle", rectangle(x1 - x0, y1 - y0), &mut Args::default())?;
                self.monde.deplace(k, [(x0 + x1) / 2.0, (y0 + y1) / 2.0, 0.0]);
                if n != "get_cell" { let t = match a.prend("color") { Some(v) => self.couleur(&v)?, None => self.teinte("PURE_YELLOW") }; self.monde.styles(k, |s| { s.fond = t; s.trait_ = t; s.epaisseur = 0.0; s.opacite_fond = 1.0; }); }
                self.habille(k, a)?;
                // La case passe derrière, et le tableau garde ses éléments en première place.
                if n == "add_highlighted_cell" { self.monde.m(k).z = self.monde.o(i).z - 1.0; self.monde.m(i).enfants.push(k); Valeur::Objet(i) } else { Valeur::Objet(k) }
            }
            _ => return Ok(None),
        }))
    }

    /* ---------- propriétés ---------- */
    pub fn attribut(&mut self, o: &Valeur, n: &Rc<str>) -> Res<Valeur> {
        let i = match o {
            Valeur::Objet(i) => *i,
            Valeur::Animateur(x) => { if est_methode(n) || self.monde.o(x.cible).famille.as_ref().is_some_and(|c| c.cherche(n).is_some()) { return Ok(Valeur::Methode(Rc::new((o.clone(), n.clone())))); } return self.inconnu(n, "« .animate »"); }
            Valeur::Instance(_) | Valeur::Classe(_) | Valeur::Super(_) => return self.attribut_auteur(o, n),
            _ => return self.attribut_valeur(o, n),
        };
        let famille = self.monde.o(i).famille.clone();
        if let Some(v) = self.attr(i, n) && (famille.is_some() || !n.starts_with('_')) { return Ok(v); }
        if let Some(c) = &famille && let Some(v) = self.membre(o, c, n)? { return Ok(v); }
        if &**n == "paint" { return Ok(self.peinture(i)); }
        if let Some(v) = self.lit_maillage(i, n).or_else(|| self.lit_nuage(i, n)) { return Ok(v); }
        let x = self.monde.o(i);
        let nombre = |x: f64| Ok(Valeur::Reel(x));
        match &**n {
            "animate" => { let c = self.monde.copie(i); Ok(Valeur::Animateur(Rc::new(Animateur { objet: i, cible: c, options: Vec::new() }))) }
            "width" => nombre(self.monde.taille(i)[0]),
            "height" => nombre(self.monde.taille(i)[1]),
            "depth" => nombre(self.monde.taille(i)[2]),
            "color" => Ok(Valeur::Couleur(self.teinte_vue(i))),
            "fill_color" => Ok(Valeur::Couleur(x.style.fond)),
            "stroke_color" => Ok(Valeur::Couleur(x.style.trait_)),
            "fill_opacity" => nombre(x.style.opacite_fond),
            "stroke_opacity" => nombre(x.style.opacite),
            "stroke_width" => nombre(x.style.epaisseur),
            "z_index" => nombre(x.z),
            "submobjects" => Ok(liste(x.enfants.iter().map(|e| Valeur::Objet(*e)).collect())),
            "points" => Ok(super::outils::grille3(&x.points)),
            "target" => match x.cible { Some(c) => Ok(Valeur::Objet(c)), None => self.faute("Cet objet n'a pas de cible : appelez d'abord generate_target.") },
            "saved_state" => match x.sauvegarde { Some(c) => Ok(Valeur::Objet(c)), None => self.faute("Rien n'est sauvegardé : appelez d'abord save_state.") },
            "tex_string" | "text" | "original_text" => Ok(Valeur::Texte(x.tex.clone().unwrap_or_default())),
            "number" => nombre(x.valeur),
            "num_decimal_places" if let Donnees::Nombre(f) = &x.donnees => Ok(Valeur::Ent(f.decimales as i64)),
            "unit" | "include_sign" if let Donnees::Nombre(f) = &x.donnees => Ok(if &**n == "unit" { Valeur::Texte(f.unite.clone()) } else { Valeur::Bool(f.signe) }),
            "updaters" => Ok(liste(x.suiveurs.iter().map(|x| x.0.clone()).collect())),
            "radius" => nombre(self.monde.taille(i)[0] / 2.0),
            "side_length" => nombre(self.monde.taille(i)[0]),
            "tip" => self.methode(i, "get_tip", Args::default()),
            "arc_center" => self.methode(i, "get_arc_center", Args::default()),
            "axes" => self.methode(i, "get_axes", Args::default()),
            "frame" if i == CADRE => Ok(o.clone()),
            "x_range" | "y_range" | "t_range" => { let l = match &x.donnees { Donnees::Reperes(r) => { let Donnees::Graduee(g) = &self.monde.o(if &**n == "y_range" { r.y } else { r.x }).donnees else { return self.faute("Axe illisible.") }; vec![g.min, g.max, g.pas] } Donnees::Graduee(g) => vec![g.min, g.max, g.pas], Donnees::Courbe(c) => vec![c.min, c.max], _ => return self.inconnu(n, x.classe) }; Ok(vecteur(l)) }
            "function" => { let Donnees::Courbe(c) = &x.donnees else { return self.inconnu(n, x.classe) }; Ok(c.f.clone()) }
            "elements" if matches!(x.donnees, Donnees::Tableau { .. }) => Ok(Valeur::Objet(x.enfants[0])),
            "font_size" => { if let Donnees::Nombre(f) = &x.donnees { return nombre(f.taille); } let c = x.classe; match self.attribut_plus(i, n)? { Some(v) => Ok(v), None => self.inconnu(n, c) } }
            _ if est_methode(n) => Ok(Valeur::Methode(Rc::new((o.clone(), n.clone())))),
            _ => { let c = x.classe; match self.attribut_plus(i, n)? { Some(v) => Ok(v), None => self.inconnu(n, c) } }
        }
    }
    pub fn pose_attribut(&mut self, o: &Valeur, n: &Rc<str>, v: Valeur) -> Res<()> {
        // Une propriété de l'auteur s'écrit par la fonction qu'il a donnée avec « @x.setter ».
        if let Valeur::Objet(_) | Valeur::Instance(_) | Valeur::Scene = o && let Some(Valeur::Descripteur(d)) = self.classe_de(o).and_then(|c| c.cherche(n)) && let Descripteur::Propriete { pose, garde: false, .. } = &*d {
            return match pose { Some(f) => self.rappelle(f, vec![o.clone(), v]).map(|_| ()), None => self.faute(format!("« {n} » se calcule : ajoutez « @{n}.setter » pour pouvoir l'écrire.")) };
        }
        let i = match o { Valeur::Objet(i) => *i, _ => return self.pose_attribut_valeur(o, n, v) };
        if &**n == "paint" { return self.pose_peinture(i, &v); }
        if self.pose_maillage(i, n, &v)? || self.pose_nuage(i, n, &v)? { return Ok(()); }
        // Dans une classe de l'auteur, « self.value » ou « self.x » sont ses propres noms.
        if self.monde.o(i).famille.is_some() && !matches!(&**n, "width" | "height" | "color" | "fill_color" | "stroke_color" | "fill_opacity" | "stroke_opacity" | "stroke_width" | "target" | "submobjects") { self.pose_attribut_de(i, n, v); return Ok(()); }
        let mut a = Args::place(vec![v.clone()]);
        let methode = match &**n { "points" => "set_points", "width" => "scale_to_fit_width", "height" => "scale_to_fit_height", "x" => "set_x", "y" => "set_y", "z" => "set_z", "color" => "set_color", "fill_color" => "set_fill", "stroke_color" => "set_stroke", "fill_opacity" => "set_fill_opacity", "stroke_opacity" => "set_stroke_opacity", "opacity" => "set_opacity", "z_index" => "set_z_index", "value" | "number" => "set_value",
            "stroke_width" => { a = Args { p: Vec::new(), n: vec![("width".into(), v)] }; "set_stroke" }
            "target" => { let c = self.objet(&v)?; self.monde.m(i).cible = Some(c); return Ok(()); }
            "submobjects" => { let l = self.elements(&v)?; let l = l.iter().map(|x| self.objet(x)).collect::<Res<Vec<_>>>()?; self.monde.m(i).enfants = l; return Ok(()); }
            _ => { self.pose_attribut_de(i, n, v); return Ok(()); } };
        self.methode(i, methode, a)?;
        Ok(())
    }

    /* ---------- suiveurs ---------- */
    /// Rappelle les fonctions attachées à un objet.
    pub fn suit(&mut self, i: Id, dt: Option<f64>) -> Res<()> {
        if self.monde.o(i).suiveurs.is_empty() || self.occupes.contains(&i) || matches!(self.attr(i, "_suspendu"), Some(Valeur::Bool(true))) { return Ok(()); }
        for (f, avec) in self.monde.o(i).suiveurs.clone() {
            match (avec, dt) { (false, _) => { self.rappelle(&f, vec![Valeur::Objet(i)])?; } (true, Some(dt)) => { self.rappelle(&f, vec![Valeur::Objet(i), Valeur::Reel(dt)])?; } _ => {} }
        }
        Ok(())
    }
    /// Met à jour toute la scène, dans l'ordre où les objets y sont entrés.
    pub fn suiveurs(&mut self, dt: Option<f64>) -> Res<()> {
        if let Some(dt) = dt { for (i, v) in self.monde.orbite.clone() { self.monde.m(i).valeur += v * dt; } }
        let mut l: Vec<Id> = (0..=LAMPE).chain(self.monde.racines.iter().flat_map(|r| self.monde.famille(*r))).filter(|i| !self.monde.o(*i).suiveurs.is_empty()).collect();
        // Une trace passe la dernière : son bout reste collé au point qu'elle suit, même s'il est entré après elle.
        l.sort_by_key(|i| self.monde.o(*i).classe == "TracedPath");
        for i in l { self.suit(i, dt)?; }
        Ok(())
    }
}

pub fn applique3(m: &[P3; 3], p: P3, c: P3) -> P3 { let q = moins(p, c); plus(c, m.map(|l| geo::scalaire(l, q))) }

/// Remplace chaque angle vif par un arc tangent.
fn arrondit(l: &[P3], r: f64) -> Vec<P3> {
    let mut s = Vec::new();
    for rg in geo::sous_chemins(l) {
        let c: Vec<&[P3]> = l[rg].chunks_exact(4).collect();
        let n = c.len();
        let ferme = n > 1 && distance(c[0][0], c[n - 1][3]) < 1e-6;
        // Retrait au bout de chaque côté : la même longueur des deux côtés d'un angle.
        let retrait = |i: usize| -> f64 {
            if i + 1 == n && !ferme { return 0.0; }
            let (a, b) = (c[i], c[(i + 1) % n]);
            let t = geo::scalaire(unitaire(moins(a[3], a[0])), unitaire(moins(b[3], b[0]))).clamp(-1.0, 1.0).acos();
            (r * (t / 2.0).tan()).min(distance(a[0], a[3]) / 2.0).min(distance(b[0], b[3]) / 2.0)
        };
        // Poignées d'un arc de cercle : leur part de ce retrait dépend de l'angle tourné.
        let poignee = |i: usize| { let (a, b) = (c[i], c[(i + 1) % n]); let t = geo::scalaire(unitaire(moins(a[3], a[0])), unitaire(moins(b[3], b[0]))).clamp(-1.0, 1.0).acos(); 4.0 / 3.0 * (t / 4.0).tan() / (t / 2.0).tan().max(1e-9) };
        for i in 0..n {
            let (av, ap) = (if i == 0 && !ferme { 0.0 } else { retrait((i + n - 1) % n) }, retrait(i));
            let u = unitaire(moins(c[i][3], c[i][0]));
            let (p, q) = (plus(c[i][0], fois(u, av)), moins(c[i][3], fois(u, ap)));
            s.extend(geo::segment(p, q));
            if ap > 1e-9 { let b = c[(i + 1) % n]; let v = unitaire(moins(b[3], b[0])); let f = plus(b[0], fois(v, ap)); let k = poignee(i); s.extend([q, plus(q, fois(u, ap * k)), moins(f, fois(v, ap * k)), f]); }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_methodes_annoncees_sont_uniques() {
        let mut l = METHODES.to_vec();
        l.sort_unstable();
        let n = l.len();
        l.dedup();
        assert_eq!(n, l.len());
    }
}
