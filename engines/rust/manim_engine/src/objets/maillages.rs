//! Maillages : un solide quelconque, donné par ses sommets et ses faces.
//!
//! `Mesh(vertices, faces)` lit deux tableaux. Une face a trois sommets ou plus. Les sommets peuvent bouger à chaque image,
//! par `set_points` : les faces, leurs voisines et leurs teintes restent.
use super::outils::grille3;
use crate::couleurs::Couleur;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::tableau::{self, Tableau, Type};
use crate::langage::valeurs::Valeur;
use crate::scene::geometrie::P3;
use crate::scene::objet::{Donnees, Id, Maille, Reseau};
use std::cell::OnceCell;
use std::rc::Rc;

pub const CLASSES: &[&str] = &["Mesh", "MeshMobject"];
/// Au-delà, la page peinerait à dessiner le solide soixante fois par seconde.
const FACES_MAX: usize = 300_000;

impl Reseau {
    /// Relie les faces entre elles. `contours` : les sommets de chaque face, dans l'ordre.
    pub fn new(contours: &[Vec<u32>], vives: bool) -> Reseau {
        let (mut faces, mut aretes, mut origines) = (Vec::with_capacity(contours.len()), Vec::with_capacity(contours.len()), Vec::with_capacity(contours.len()));
        for (n, l) in contours.iter().enumerate() {
            // Une face à plus de trois côtés s'ouvre en éventail ; ses coupes intérieures ne sont pas des arêtes.
            for k in 1..l.len().saturating_sub(1) {
                faces.push([l[0], l[k], l[k + 1]]);
                aretes.push(u8::from(k == 1) | 2 | u8::from(k + 2 == l.len()) << 2);
                origines.push(n as u32);
            }
        }
        Reseau::relie(faces, aretes, origines, vives)
    }
    fn relie(faces: Vec<[u32; 3]>, aretes: Vec<u8>, origines: Vec<u32>, vives: bool) -> Reseau {
        let sommets = faces.iter().flatten().max().map_or(0, |k| *k as usize + 1);
        Reseau { faces, voisines: OnceCell::new(), aretes, origines, vives, sommets }
    }
    /// La face de l'autre côté de chaque arête, cherchée la première fois que l'on dessine ce solide.
    pub fn voisines(&self) -> &[[u32; 3]] {
        self.voisines.get_or_init(|| {
            const RIEN: u32 = u32::MAX;
            let mut voisines = vec![[RIEN; 3]; self.faces.len()];
            // Chaque arête attend sa jumelle dans la file de son plus petit sommet.
            let (mut tetes, mut suivantes) = (vec![RIEN; self.sommets], vec![RIEN; 3 * self.faces.len()]);
            let bouts = |h: u32| { let (f, k) = (self.faces[h as usize / 3], h as usize % 3); let (a, b) = (f[k], f[(k + 1) % 3]); (a.min(b), a.max(b)) };
            for h in 0..3 * self.faces.len() as u32 {
                let (bas, haut) = bouts(h);
                if bas == haut { continue; }
                let (mut avant, mut ici) = (RIEN, tetes[bas as usize]);
                while ici != RIEN && bouts(ici).1 != haut { avant = ici; ici = suivantes[ici as usize]; }
                if ici == RIEN { suivantes[h as usize] = tetes[bas as usize]; tetes[bas as usize] = h; continue; }
                if avant == RIEN { tetes[bas as usize] = suivantes[ici as usize]; } else { suivantes[avant as usize] = suivantes[ici as usize]; }
                voisines[h as usize / 3][h as usize % 3] = ici / 3;
                voisines[ici as usize / 3][ici as usize % 3] = h / 3;
            }
            voisines
        })
    }
}

/// Lit une suite de points d'un coup quand elle est déjà un tableau : le cas de tout solide animé.
pub fn points_du_tableau(v: &Valeur) -> Option<Vec<P3>> {
    let Valeur::Tableau(t) = v else { return None };
    let d = t.forme.liste();
    if d.len() != 2 || !(2..=3).contains(&d[1]) || t.genre == Type::Complexe { return None; }
    let l = t.nombres();
    l.iter().all(|x| x.is_finite()).then(|| l.chunks_exact(d[1]).map(|c| [c[0], c[1], if d[1] == 3 { c[2] } else { 0.0 }]).collect())
}

impl Machine {
    pub fn maillage(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        if !CLASSES.contains(&n) { return Ok(None); }
        if !self.monde.espace { self.avise("Cet objet est dans l'espace : écrivez class … (ThreeDScene) pour régler la caméra."); }
        let Some(p) = a.prend("vertices").or_else(|| a.nomme("verts")) else { return self.faute("« Mesh » attend ses sommets, puis ses faces : Mesh(vertices, faces).") };
        let p = self.sommets(&p)?;
        let Some(f) = a.prend("faces").or_else(|| a.nomme("triangles")).or_else(|| a.nomme("tris")) else { return self.faute("« Mesh » attend aussi ses faces : une liste de rangs de sommets pour chacune.") };
        for k in ["shade_in_3d", "gloss", "shadow", "reflectiveness"] { a.nomme(k); }
        let vives = self.arg_vrai(a, "flat", false);
        let reseau = self.faces(&f, vives)?;
        if reseau.sommets > p.len() { return self.faute(format!("Une face cite le sommet {} : il y en a {}, comptés depuis 0.", reseau.sommets - 1, p.len())); }
        let mut m = Maille { contour: self.arg_nombre(a, "contour", 0.0)?.clamp(0.0, 60.0), pas: [usize::from(self.arg_vrai(a, "edges", false)); 2], reseau: Some(Rc::new(reseau)), ..Maille::default() };
        if let Some(v) = a.nomme("verso") && v.vrai() { m.verso = Some(self.couleur(&v)?); }
        let teintes = match a.nomme("vertex_colors") { Some(v) if !matches!(v, Valeur::Rien) => Some(v), _ => a.nomme("face_colors").filter(|v| !matches!(v, Valeur::Rien)) };
        if let Some(v) = teintes { m.teintes = Some(self.lit_teintes(&v, &m, p.len())?); }
        let mut o = self.vierge("Mesh", p);
        let fond = match a.nomme("fill_color").or_else(|| a.nomme("color")) { Some(v) => self.couleur(&v)?, None => self.teinte("BLUE_D") };
        (o.style.fond, o.style.opacite_fond) = (fond, self.arg_nombre(a, "fill_opacity", 1.0)?.clamp(0.0, 1.0));
        o.style.trait_ = match a.nomme("stroke_color") { Some(v) => self.couleur(&v)?, None => crate::couleurs::melange(fond, [0.0; 3], 0.45) };
        (o.style.epaisseur, o.style.opacite) = (self.arg_nombre(a, "stroke_width", 1.6)?, self.arg_nombre(a, "stroke_opacity", 0.8)?);
        (o.facette, o.donnees) = (true, Donnees::Maille(Rc::new(m)));
        let i = self.monde.ajoute(o);
        self.habille(i, a)?;
        Ok(Some(Valeur::Objet(i)))
    }
    fn sommets(&mut self, v: &Valeur) -> Res<Vec<P3>> {
        if let Some(l) = points_du_tableau(v) { self.pas(l.len() as u64 / 8)?; return Ok(l); }
        self.elements(v)?.iter().map(|p| self.point(p)).collect()
    }
    fn faces(&mut self, v: &Valeur, vives: bool) -> Res<Reseau> {
        // Un film que l'on enregistre prend le temps de dessiner de plus gros solides.
        let max = if self.long { 4 * FACES_MAX } else { FACES_MAX };
        let mut l: Vec<Vec<u32>> = Vec::new();
        if let Valeur::Tableau(t) = v && t.forme.rang() >= 2 {
            let c = t.forme.dims().last().map_or(0, |n| *n as usize);
            if c == 3 {
                // Des triangles déjà rangés : le cas de tout solide calculé par la scène.
                let n = t.nombres();
                if n.iter().any(|x| *x < 0.0) { return self.faute("Le rang d'un sommet n'est pas négatif : le premier est 0."); }
                let f: Vec<[u32; 3]> = n.chunks_exact(3).map(|f| [f[0] as u32, f[1] as u32, f[2] as u32]).collect();
                if f.len() > max { return self.faute(format!("Ce solide dépasse {max} triangles.")); }
                self.pas(f.len() as u64 / 8)?;
                let k = f.len();
                return Ok(Reseau::relie(f, vec![7; k], (0..k as u32).collect(), vives));
            }
            if c >= 3 { l = t.nombres().chunks_exact(c).map(|f| f.iter().map(|x| if *x < 0.0 { u32::MAX } else { *x as u32 }).collect()).collect(); } else if !t.est_vide() { return self.faute("Une face relie trois sommets ou plus."); }
        } else { for f in self.elements(v)? { let f = self.elements(&f)?; l.push(f.iter().map(|x| self.entier(x).map(|x| u32::try_from(x).unwrap_or(u32::MAX))).collect::<Res<_>>()?); } }
        if l.iter().any(|f| f.len() < 3) { return self.faute("Une face relie trois sommets ou plus."); }
        if l.iter().flatten().any(|k| *k == u32::MAX) { return self.faute("Le rang d'un sommet n'est pas négatif : le premier est 0."); }
        if l.iter().map(|f| f.len() - 2).sum::<usize>() > max { return self.faute(format!("Ce solide dépasse {max} triangles.")); }
        self.pas(l.len() as u64)?;
        Ok(Reseau::new(&l, vives))
    }
    /// Une teinte par sommet, ou une par face donnée : le nombre décide. Un tableau contient des parts de rouge, vert et bleu.
    fn lit_teintes(&mut self, v: &Valeur, m: &Maille, sommets: usize) -> Res<Rc<Vec<Couleur>>> {
        let l: Vec<Couleur> = match v {
            Valeur::Tableau(t) if t.forme.rang() == 2 && t.forme.liste()[1] >= 3 => { let c = t.forme.liste()[1]; let l = t.nombres(); let k = if t.genre == Type::Ent { 255.0 } else { 1.0 }; l.chunks_exact(c).map(|x| [x[0], x[1], x[2]].map(|x| (x / k) as f32)).collect() }
            v => self.couleurs(v)?,
        };
        let faces = m.reseau.as_ref().and_then(|r| r.origines.last()).map_or(0, |k| *k as usize + 1);
        if l.len() != sommets && l.len() != faces { return self.faute(format!("Il faut une couleur par sommet ({sommets}) ou par face ({faces}), pas {}.", l.len())); }
        Ok(Rc::new(l))
    }

    /// Ce qu'un maillage change par un attribut ; faux pour tout autre objet ou tout autre nom.
    pub fn pose_maillage(&mut self, i: Id, n: &str, v: &Valeur) -> Res<bool> {
        let Donnees::Maille(m) = self.monde.o(i).donnees.clone() else { return Ok(false) };
        match n {
            // Une surface garde sa grille : elle attend autant de sommets.
            "points" | "vertices" => {
                let l = self.sommets(v)?;
                let faut = self.monde.o(i).points.len();
                if m.reseau.is_none() && l.len() != faut { return self.faute(format!("Cette surface a {faut} sommets : {} points n'y entrent pas.", l.len())); }
                self.monde.m(i).points = Rc::new(l);
            }
            "triangles" | "faces" if let Some(r) = &m.reseau => {
                let r = self.faces(v, r.vives)?;
                self.monde.m(i).donnees = Donnees::Maille(Rc::new(Maille { reseau: Some(Rc::new(r)), ..(*m).clone() }));
            }
            "vertex_colors" | "face_colors" => {
                let teintes = if matches!(v, Valeur::Rien) { None } else { Some(self.lit_teintes(v, &m, self.monde.o(i).points.len())?) };
                self.monde.m(i).donnees = Donnees::Maille(Rc::new(Maille { teintes, ..(*m).clone() }));
            }
            _ => return Ok(false),
        }
        Ok(true)
    }
    pub fn lit_maillage(&self, i: Id, n: &str) -> Option<Valeur> {
        let o = self.monde.o(i);
        let Donnees::Maille(m) = &o.donnees else { return None };
        Some(match n {
            "points" | "vertices" => grille3(&o.points),
            "triangles" | "faces" => { let r = m.reseau.as_ref()?; Valeur::Tableau(Tableau::new(tableau::Forme::new(&[r.faces.len(), 3]).ok()?, Type::Ent, r.faces.iter().flatten().map(|k| f64::from(*k)).collect())) }
            "vertex_colors" => { let t = m.teintes.as_ref()?; Valeur::Tableau(Tableau::new(tableau::Forme::new(&[t.len(), 3]).ok()?, Type::Reel, t.iter().flatten().map(|x| f64::from(*x)).collect())) }
            _ => return None,
        })
    }
}
