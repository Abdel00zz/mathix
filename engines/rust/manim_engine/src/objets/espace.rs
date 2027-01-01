//! Surfaces et solides : des facettes planes, rangées selon leur profondeur et ombrées au dessin.
use super::formes::DEVANT;
use crate::couleurs::Couleur;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::rapide::{Entree, Releve, Sortie};
use crate::langage::valeurs::{Valeur, vecteur};
use crate::scene::geometrie::{self as geo, O, P3, brisee, distance, fois, moins, norme, plus, unitaire, vectoriel};
use crate::scene::objet::{Donnees, Id, Maille, Style};
use std::rc::Rc;
use std::f64::consts::{PI, TAU};

const OR: f64 = 1.618_033_988_749_895;

/// Rotation qui amène l'axe vertical sur `d`.
fn dresse(p: P3, d: P3) -> P3 {
    let d = unitaire(d);
    let axe = vectoriel(DEVANT, d);
    if norme(axe) < 1e-9 { return if d[2] < 0.0 { [p[0], -p[1], -p[2]] } else { p }; }
    geo::tourne(p, d[2].clamp(-1.0, 1.0).acos(), axe)
}
/// Enveloppe convexe de sommets placés sur une sphère, faces planes réunies.
fn faces_convexes(s: &[P3]) -> Vec<Vec<usize>> {
    let mut r: Vec<Vec<usize>> = Vec::new();
    for i in 0..s.len() { for j in i + 1..s.len() { for k in j + 1..s.len() {
        let n = vectoriel(moins(s[j], s[i]), moins(s[k], s[i]));
        if norme(n) < 1e-9 { continue; }
        let d: Vec<f64> = s.iter().map(|p| geo::scalaire(moins(*p, s[i]), n)).collect();
        if !(d.iter().all(|x| *x < 1e-6) || d.iter().all(|x| *x > -1e-6)) { continue; }
        let mut f: Vec<usize> = (0..s.len()).filter(|q| d[*q].abs() < 1e-6).collect();
        if r.iter().any(|g| f.iter().all(|x| g.contains(x))) { continue; }
        let c = fois(f.iter().fold(O, |a, q| plus(a, s[*q])), 1.0 / f.len() as f64);
        let (u, v) = (unitaire(moins(s[f[0]], c)), unitaire(vectoriel(n, moins(s[f[0]], c))));
        let angle = |q: usize| { let w = moins(s[q], c); geo::scalaire(w, v).atan2(geo::scalaire(w, u)) };
        f.sort_by(|a, b| angle(*a).total_cmp(&angle(*b)));
        r.push(f);
    } } }
    r
}

impl Machine {
    fn facette(&mut self, p: &[P3], style: Style) -> Id {
        let mut o = self.vierge("Facette", brisee(p, true));
        o.style = style;
        o.facette = true;
        self.monde.ajoute(o)
    }
    /// Nombre de carrés. Une surface lisse en prend trois fois plus, et peut aller jusqu'à 200 par côté.
    fn grain(&mut self, a: &mut Args, d: [usize; 2]) -> Res<[usize; 2]> {
        let lisse = a.n.iter().any(|x| &*x.0 == "lisse" && x.1.vrai());
        let max = if lisse { 200 } else { 80 };
        Ok(match a.nomme("resolution") {
            None | Some(Valeur::Rien) => if lisse { d.map(|x| (3 * x).min(max)) } else { d },
            Some(v) => match v.nombre() { Some(x) => { let n = self.compte(&Valeur::Ent(x as i64), max)?.max(1); [n, n] } None => { let l = self.elements(&v)?; if l.len() != 2 { return self.faute("« resolution » attend un nombre ou un couple."); } [self.compte(&l[0], max)?.max(1), self.compte(&l[1], max)?.max(1)] } },
        })
    }
    /// Quadrille une surface paramétrée ; damier ou teinte unie.
    fn nappe(&mut self, u: [f64; 2], v: [f64; 2], n: [usize; 2], a: &mut Args, defaut: (Couleur, f64, f64), f: &mut dyn FnMut(&mut Machine, f64, f64) -> Res<Option<P3>>) -> Res<Id> {
        if self.arg_vrai(a, "lisse", false) { return self.maille(u, v, n, a, defaut.0, f); }
        let damier = match a.nomme("checkerboard_colors") { None => None, Some(v) if !v.vrai() => Some(Vec::new()), Some(v) => Some(self.couleurs(&v)?) };
        let mut style = Style { trait_: self.teinte("LIGHT_GRAY"), epaisseur: self.arg_nombre(a, "stroke_width", defaut.2)?, opacite: 0.6, fond: defaut.0, opacite_fond: self.arg_nombre(a, "fill_opacity", defaut.1)?.clamp(0.0, 1.0), ..Default::default() };
        let mut unie = false;
        if let Some(v) = a.nomme("fill_color").or_else(|| a.nomme("color")) { style.fond = self.couleur(&v)?; unie = true; }
        if let Some(v) = a.nomme("stroke_color") { style.trait_ = self.couleur(&v)?; }
        if let Some(v) = a.nomme("stroke_opacity") { style.opacite = self.nombre(&v)?; }
        let teintes = match damier { Some(l) if !l.is_empty() => l, _ => { let c = style.fond; if unie { vec![c] } else { vec![c, crate::couleurs::melange(c, [0.0; 3], 0.12)] } } };
        for k in ["should_make_jagged", "pre_function_handle_to_anchor_scale_factor", "surface_piece_config"] { a.nomme(k); }
        let mut p = Vec::with_capacity((n[0] + 1) * (n[1] + 1));
        for i in 0..=n[0] { for j in 0..=n[1] { p.push(f(self, geo::mele(u[0], u[1], i as f64 / n[0] as f64), geo::mele(v[0], v[1], j as f64 / n[1] as f64))?); } }
        let mut e = Vec::new();
        for i in 0..n[0] { for j in 0..n[1] {
            let k = |i: usize, j: usize| p[i * (n[1] + 1) + j];
            let (Some(a), Some(b), Some(c), Some(d)) = (k(i, j), k(i + 1, j), k(i + 1, j + 1), k(i, j + 1)) else { continue };
            style.fond = teintes[(i + j) % teintes.len()];
            // Près d'un pôle, deux coins se confondent.
            let mut q = vec![a, b, c, d];
            q.dedup_by(|x, y| distance(*x, *y) < 1e-9);
            if q.len() > 1 && distance(q[0], q[q.len() - 1]) < 1e-9 { q.pop(); }
            if q.len() > 2 { let x = self.facette(&q, style); self.monde.m(x).valeur = ((i + j) % 1024) as f64; e.push(x); }
        } }
        let i = self.groupe(e);
        self.monde.m(i).classe = "Surface";
        Ok(i)
    }
    /// Surface lisse : une seule grille, éclairée en chaque pixel. `grille=(12, 6)` y trace des lignes, `contour` en
    /// borde le profil, `verso` donne la couleur de l'autre côté.
    fn maille(&mut self, u: [f64; 2], v: [f64; 2], mut n: [usize; 2], a: &mut Args, fond: Couleur, f: &mut dyn FnMut(&mut Machine, f64, f64) -> Res<Option<P3>>) -> Res<Id> {
        for k in ["checkerboard_colors", "should_make_jagged", "pre_function_handle_to_anchor_scale_factor", "surface_piece_config"] { a.nomme(k); }
        let mut pas = [0; 2];
        if let Some(g) = a.nomme("grille") && g.vrai() {
            let g = self.elements(&g)?;
            if g.len() != 2 { return self.faute("« grille » attend deux nombres de parts, comme (12, 6)."); }
            for k in 0..2 { let g = self.compte(&g[k], 100)?; if g > 0 { pas[k] = n[k].div_ceil(g); n[k] = pas[k] * g; } }
        }
        let fond = match a.nomme("fill_color").or_else(|| a.nomme("color")) { Some(v) => self.couleur(&v)?, None => fond };
        let trait_ = match a.nomme("stroke_color") { Some(v) => self.couleur(&v)?, None => crate::couleurs::melange(fond, [0.0; 3], 0.45) };
        let verso = match a.nomme("verso") { Some(v) if v.vrai() => Some(self.couleur(&v)?), _ => None };
        let style = Style { trait_, epaisseur: self.arg_nombre(a, "stroke_width", 1.6)?, opacite: self.arg_nombre(a, "stroke_opacity", 0.7)?, fond, opacite_fond: self.arg_nombre(a, "fill_opacity", 1.0)?.clamp(0.0, 1.0), ..Default::default() };
        let contour = self.arg_nombre(a, "contour", 2.0)?.clamp(0.0, 60.0);
        let mut p = Vec::with_capacity((n[0] + 1) * (n[1] + 1));
        for i in 0..=n[0] { for j in 0..=n[1] { p.push(f(self, geo::mele(u[0], u[1], i as f64 / n[0] as f64), geo::mele(v[0], v[1], j as f64 / n[1] as f64))?.unwrap_or([f64::NAN; 3])); } }
        let mut o = self.vierge("Surface", p);
        (o.style, o.facette, o.donnees) = (style, true, Donnees::Maille(Rc::new(Maille { u: n[0], v: n[1], pas, contour, verso, ..Maille::default() })));
        Ok(self.monde.ajoute(o))
    }
    fn pose_solide(&mut self, i: Id, d: P3, c: P3, a: &mut Args) -> Res<Id> { self.monde.applique(i, |p| plus(dresse(p, d), c)); self.habille(i, a)?; Ok(i) }

    pub fn solides(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let bleu = self.teinte("BLUE_D");
        if super::catalogue::ESPACE.contains(&n) && !matches!(n, "Dot3D" | "Line3D" | "Arrow3D" | "ThreeDVMobject") && !self.monde.espace { self.avise("Cet objet est dans l'espace : écrivez class … (ThreeDScene) pour régler la caméra."); }
        let lit = |v: Option<Valeur>, d: [f64; 2]| v.and_then(|v| v.nombres()).filter(|l| l.len() >= 2).map_or(d, |l| [l[0], l[1]]);
        let i = match n {
            "ThreeDAxes" => self.reperes(n, a)?,
            "Surface" => {
                let f = a.prend("func").unwrap_or(Valeur::Rien);
                let (u, v) = (lit(a.prend("u_range"), [0.0, 1.0]), lit(a.prend("v_range"), [0.0, 1.0]));
                let g = self.grain(a, [32, 32])?;
                let auteur = f.clone();
                let mut f = Releve::new(self, &f, &[Entree::Reel, Entree::Reel], Sortie::Point);
                let i = self.nappe(u, v, g, a, (bleu, 1.0, 0.5), &mut |m, x, y| f.image(m, &[x, y]))?;
                for (k, v) in [("_func", auteur), ("_u_range", vecteur(u)), ("_v_range", vecteur(v)), ("_resolution", crate::langage::valeurs::tuple(g.map(|x| Valeur::Ent(x as i64)).to_vec()))] { self.pose_attribut_de(i, k, v); }
                self.habille(i, a)?;
                i
            }
            "Sphere" => {
                let c = self.place_point(a, "center", O)?;
                let r = self.place_nombre(a, "radius", 1.0)?;
                let g = self.grain(a, [32, 16])?;
                let (u, v) = (lit(a.nomme("u_range"), [0.0, TAU]), lit(a.nomme("v_range"), [0.0, PI]));
                let i = self.nappe(u, v, g, a, (bleu, 1.0, 0.5), &mut |_, u, v| Ok(Some([r * u.cos() * v.sin(), r * u.sin() * v.sin(), -r * v.cos()])))?;
                self.pose_solide(i, DEVANT, c, a)?
            }
            "Torus" => {
                let (r, s) = (self.place_nombre(a, "major_radius", 3.0)?, self.place_nombre(a, "minor_radius", 1.0)?);
                let g = self.grain(a, [36, 18])?;
                let (u, v) = (lit(a.nomme("u_range"), [0.0, TAU]), lit(a.nomme("v_range"), [0.0, TAU]));
                let i = self.nappe(u, v, g, a, (bleu, 1.0, 0.5), &mut |_, u, v| { let k = r - s * v.cos(); Ok(Some([k * u.cos(), k * u.sin(), -s * v.sin()])) })?;
                self.pose_solide(i, DEVANT, O, a)?
            }
            "Cone" | "Cylinder" => {
                let cone = n == "Cone";
                let (r, h) = (self.place_nombre(a, if cone { "base_radius" } else { "radius" }, 1.0)?, self.place_nombre(a, "height", if cone { 1.0 } else { 2.0 })?);
                let d = self.place_point(a, "direction", DEVANT)?;
                let bouts = self.arg_vrai(a, if cone { "show_base" } else { "show_ends" }, !cone);
                let v = lit(a.nomme("v_range"), [0.0, TAU]);
                a.nomme("u_min");
                let g = self.grain(a, if cone { [8, 32] } else { [6, 32] })?;
                let i = self.nappe([0.0, 1.0], v, g, a, (bleu, 1.0, 0.5), &mut |_, u, t| Ok(Some(if cone { [r * u * t.cos(), r * u * t.sin(), -h * u] } else { [r * t.cos(), r * t.sin(), h * (u - 0.5)] })))?;
                if bouts && let Donnees::Maille(m) = self.monde.o(i).donnees.clone() {
                    let mut l = vec![i];
                    for z in if cone { vec![-h] } else { vec![-h / 2.0, h / 2.0] } {
                        let mut p = vec![[0.0, 0.0, z]; m.v + 1];
                        p.extend((0..=m.v).map(|k| { let t = geo::mele(v[0], v[1], k as f64 / m.v as f64); [r * t.cos(), r * t.sin(), z] }));
                        let mut o = self.vierge("Surface", p);
                        (o.style, o.facette, o.donnees) = (self.monde.o(i).style, true, Donnees::Maille(Rc::new(Maille { u: 1, pas: [0; 2], ..(*m).clone() })));
                        l.push(self.monde.ajoute(o));
                    }
                    let i = self.groupe(l);
                    return Ok(Some(Valeur::Objet(self.pose_solide(i, d, O, a)?)));
                }
                if bouts && let Some(f) = self.monde.o(i).enfants.first().copied() {
                    let s = self.monde.o(f).style;
                    for z in if cone { vec![-h] } else { vec![-h / 2.0, h / 2.0] } {
                        // Le disque est découpé en secteurs : chacun trouve sa place en profondeur.
                        for k in 0..g[1] { let t = |k: usize| geo::mele(v[0], v[1], k as f64 / g[1] as f64); let (x, y) = (t(k), t(k + 1)); let q = self.facette(&[[0.0, 0.0, z], [r * x.cos(), r * x.sin(), z], [r * y.cos(), r * y.sin(), z]], Style { opacite: 0.0, ..s }); self.monde.m(i).enfants.push(q); }
                    }
                }
                self.pose_solide(i, d, O, a)?
            }
            "Cube" | "Prism" => {
                let d = if n == "Cube" { let c = self.place_nombre(a, "side_length", 2.0)?; [c; 3] } else { self.place_point(a, "dimensions", [3.0, 2.0, 1.0])? };
                let c = self.teinte("BLUE");
                let s = Style { trait_: c, epaisseur: 0.0, opacite: 1.0, fond: c, opacite_fond: 0.75, ..Default::default() };
                let mut e = Vec::new();
                for k in 0..3 { for z in [-1.0, 1.0] { let q: Vec<P3> = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].iter().map(|x| { let mut p = [0.0; 3]; p[k] = z * d[k] / 2.0; p[(k + 1) % 3] = x[0] * d[(k + 1) % 3] / 2.0; p[(k + 2) % 3] = x[1] * d[(k + 2) % 3] / 2.0; p }).collect(); e.push(self.facette(&q, s)); } }
                let i = self.groupe(e);
                self.habille(i, a)?;
                i
            }
            "Tetrahedron" | "Octahedron" | "Icosahedron" | "Dodecahedron" | "Polyhedron" | "ConvexHull3D" => {
                let (s, f) = if n == "ConvexHull3D" {
                    a.nomme("tolerance");
                    let mut s: Vec<P3> = Vec::new();
                    for v in std::mem::take(&mut a.p) { let p = self.point(&v)?; if !s.iter().any(|q| distance(*q, p) < 1e-9) { s.push(p); } }
                    if s.len() > 60 { return self.faute("ConvexHull3D accepte 60 points au plus."); }
                    let f = faces_convexes(&s);
                    if f.len() < 4 { return self.faute("ConvexHull3D attend au moins quatre points qui ne sont pas dans un même plan."); }
                    // Les points intérieurs disparaissent ; les faces sont renumérotées.
                    let garde: Vec<usize> = (0..s.len()).filter(|i| f.iter().any(|g| g.contains(i))).collect();
                    let f = f.into_iter().map(|g| g.into_iter().map(|i| garde.iter().position(|j| *j == i).unwrap()).collect()).collect();
                    (garde.into_iter().map(|i| s[i]).collect(), f)
                } else if n == "Polyhedron" {
                    let (s, f) = (a.prend("vertex_coords").unwrap_or(Valeur::Rien), a.prend("faces_list").unwrap_or(Valeur::Rien));
                    let s = self.elements(&s)?.iter().map(|p| self.point(p)).collect::<Res<Vec<_>>>()?;
                    let mut g = Vec::new();
                    for x in self.elements(&f)? { let l = self.elements(&x)?; g.push(l.iter().map(|k| self.rang(k, s.len())).collect::<Res<Vec<_>>>()?); }
                    (s, g)
                } else {
                    let c = self.place_nombre(a, "edge_length", 1.0)?;
                    let signes = |l: &[P3]| -> Vec<P3> { let mut r: Vec<P3> = Vec::new(); for p in l { for k in 0..8 { let q = [0, 1, 2].map(|j| if k >> j & 1 == 1 { -p[j] } else { p[j] }); if !r.iter().any(|x| distance(*x, q) < 1e-9) { r.push(q); } } } r };
                    let mut s = match n {
                        "Tetrahedron" => vec![[1.0, 1.0, 1.0], [1.0, -1.0, -1.0], [-1.0, 1.0, -1.0], [-1.0, -1.0, 1.0]],
                        "Octahedron" => signes(&[[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]]),
                        "Icosahedron" => signes(&[[0.0, 1.0, OR], [1.0, OR, 0.0], [OR, 0.0, 1.0]]),
                        _ => signes(&[[1.0, 1.0, 1.0], [0.0, 1.0 / OR, OR], [1.0 / OR, OR, 0.0], [OR, 0.0, 1.0 / OR]]),
                    };
                    let arete = (1..s.len()).map(|k| distance(s[0], s[k])).fold(f64::INFINITY, f64::min);
                    for p in &mut s { *p = fois(*p, c / arete); }
                    let f = faces_convexes(&s);
                    (s, f)
                };
                for k in ["graph_config"] { a.nomme(k); }
                let mut style = { let v = a.nomme("faces_config"); self.reglages(v)? };
                let (c, t) = (self.teinte("BLUE"), self.encre());
                let l = f.iter().map(|g| { let p: Vec<P3> = g.iter().map(|k| s[*k]).collect(); self.facette(&p, Style { trait_: t, epaisseur: 2.0, opacite: 1.0, fond: c, opacite_fond: 0.5, ..Default::default() }) }).collect();
                let i = self.groupe(l);
                self.habille(i, &mut style)?;
                self.habille(i, a)?;
                self.pose_attribut_de(i, "faces", Valeur::Objet(i));
                self.pose_attribut_de(i, "vertex_coords", crate::langage::valeurs::liste(s.into_iter().map(vecteur).collect()));
                i
            }
            _ => return Ok(None),
        };
        Ok(Some(Valeur::Objet(i)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_solides_ont_leurs_faces() {
        let cube: Vec<P3> = (0..8).map(|k| [0, 1, 2].map(|j| if k >> j & 1 == 1 { 1.0 } else { -1.0 })).collect();
        let f = faces_convexes(&cube);
        assert_eq!((f.len(), f.iter().all(|x| x.len() == 4)), (6, true));
        for q in &f { for w in 0..4 { assert!((distance(cube[q[w]], cube[q[(w + 1) % 4]]) - 2.0).abs() < 1e-9); } }
        let p = dresse([0.0, 0.0, 2.0], [1.0, 1.0, 0.0]);
        assert!(distance(p, fois(unitaire([1.0, 1.0, 0.0]), 2.0)) < 1e-9);
    }
}
