//! Nuages de points et images : des milliers de points ou de pixels, dessinés d'un seul geste par la carte graphique.
use super::maillages::points_du_tableau;
use super::outils::grille3;
use crate::couleurs::Couleur;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::tableau::{Forme, Tableau, Type};
use crate::langage::valeurs::{Valeur, vecteur};
use crate::scene::geometrie::{O, P3, brisee, plus};
use crate::scene::objet::{Donnees, Id, Image, Nuage};
use std::f64::consts::TAU;
use std::rc::Rc;

pub const GRAINS_MAX: usize = 500_000;
/// Au-delà, une image devient une texture ; en deçà, chaque pixel est un carré net.
const PIXELS_NETS: usize = 2500;
pub(super) const PIXELS_MAX: usize = 4_000_000;
/// Rayon d'un point pour une épaisseur de 1.
const RAYON: f64 = 0.006;

impl Machine {
    pub fn nuage(&mut self, n: &str, a: &mut Args) -> Res<Id> {
        let disque = n == "PointCloudDot";
        let c = if disque { self.place_point(a, "center", O)? } else { O };
        let (rayon, densite) = if disque { (self.place_nombre(a, "radius", 2.0)?, self.arg_nombre(a, "density", 10.0)?) } else { (0.0, 0.0) };
        let w = self.arg_nombre(a, "stroke_width", if disque { 2.0 } else { 4.0 })?;
        let mut p = Vec::new();
        if disque {
            if !(rayon > 0.0 && densite > 0.0) || (rayon * densite).powi(2) * 3.2 > GRAINS_MAX as f64 { return self.faute(format!("Ce nuage est vide ou dépasse {GRAINS_MAX} points : changez « radius » ou « density ».")); }
            let e = 1.0 / densite;
            for k in 1..(rayon * densite - 1e-9).ceil() as usize { let r = k as f64 * e; let m = ((TAU * (r + e) / e) as usize).max(1); p.extend((0..m).map(|j| { let t = TAU * j as f64 / m as f64; plus(c, [r * t.cos(), r * t.sin(), 0.0]) })); }
            p.push(c);
        }
        let t = self.teinte("YELLOW");
        let billes = self.arg_vrai(a, "shaded", false);
        let mut o = self.vierge("PMobject", p);
        (o.style.trait_, o.style.fond, o.style.epaisseur, o.style.opacite_fond, o.valeur) = (t, t, 0.0, 1.0, RAYON * w);
        o.donnees = Donnees::Nuage(Rc::new(Nuage { teintes: Vec::new(), billes }));
        let i = self.monde.ajoute(o);
        self.habille(i, a)?;
        Ok(i)
    }
    fn lit_points(&mut self, v: &Valeur) -> Res<Vec<P3>> {
        if let Some(l) = points_du_tableau(v) { self.pas(l.len() as u64 / 8)?; return Ok(l); }
        self.elements(v)?.iter().map(|p| self.point(p)).collect()
    }
    /// Teintes d'un nuage : une ligne de parts par point (rouge, vert, bleu, opacité), ou une liste de couleurs.
    pub(super) fn lit_rvba(&mut self, v: &Valeur) -> Res<Vec<[f32; 4]>> {
        if let Valeur::Tableau(t) = v && t.forme.rang() == 2 && t.forme.liste()[1] >= 3 {
            let c = t.forme.liste()[1];
            return Ok(t.nombres().chunks_exact(c).map(|x| [x[0] as f32, x[1] as f32, x[2] as f32, if c > 3 { x[3] as f32 } else { 1.0 }]).collect());
        }
        Ok(self.couleurs(v)?.into_iter().map(|c| [c[0], c[1], c[2], 1.0]).collect())
    }
    /// Change les teintes d'un nuage ; une liste vide lui rend sa couleur unie.
    pub fn teinte_nuage(&mut self, i: Id, teintes: Vec<[f32; 4]>) {
        if let Donnees::Nuage(n) = &self.monde.o(i).donnees && (n.teintes != teintes) { let billes = n.billes; self.monde.m(i).donnees = Donnees::Nuage(Rc::new(Nuage { teintes, billes })); }
    }
    fn seme(&mut self, i: Id, l: Vec<P3>, teintes: Option<Vec<[f32; 4]>>) -> Res<()> {
        let o = self.monde.o(i);
        let Donnees::Nuage(n) = &o.donnees else { return Ok(()) };
        let (avant, ajout) = (o.points.len(), l.len());
        if avant + ajout > GRAINS_MAX { return self.faute(format!("Un nuage compte {GRAINS_MAX} points au plus.")); }
        if teintes.is_some() || !n.teintes.is_empty() {
            let unie = [o.style.fond[0], o.style.fond[1], o.style.fond[2], 1.0];
            let mut t = n.teintes.clone();
            t.resize(avant, unie);
            let nouvelles = teintes.unwrap_or_default();
            if nouvelles.len() > 1 && nouvelles.len() != ajout { return self.faute(format!("Il faut une couleur par point : {ajout}, pas {}.", nouvelles.len())); }
            let seule = nouvelles.first().copied().unwrap_or(unie);
            t.extend((0..ajout).map(|k| nouvelles.get(k).copied().unwrap_or(seule)));
            self.teinte_nuage(i, t);
        }
        Rc::make_mut(&mut self.monde.m(i).points).extend(l);
        Ok(())
    }
    /// Méthodes d'un nuage de points ; `None` pour tout autre objet.
    pub fn methode_nuage(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        if let ("paint", Donnees::Maille(_)) = (n, &self.monde.o(i).donnees) { let v = a.prend("colors").unwrap_or(Valeur::Rien); self.pose_maillage(i, "vertex_colors", &v)?; return Ok(Some(Valeur::Objet(i))); }
        let Donnees::Nuage(nuage) = self.monde.o(i).donnees.clone() else { return Ok(None) };
        let garde = |m: &mut Machine, l: &[usize]| {
            let p = &m.monde.o(i).points;
            let q = l.iter().map(|k| p[*k]).collect();
            if !nuage.teintes.is_empty() { let t = l.iter().filter_map(|k| nuage.teintes.get(*k)).copied().collect(); m.teinte_nuage(i, t); }
            m.monde.m(i).points = Rc::new(q);
        };
        match n {
            "add_points" => {
                let v = a.prend("points").unwrap_or(Valeur::Rien);
                let l = self.lit_points(&v)?;
                let force = self.arg_nombre(a, "alpha", 1.0)? as f32;
                let teintes = match (a.nomme("rgbas"), a.nomme("color")) {
                    (Some(v), _) if !matches!(v, Valeur::Rien) => Some(self.lit_rvba(&v)?),
                    (_, Some(v)) if !matches!(v, Valeur::Rien) => { let c = self.couleur(&v)?; if self.monde.o(i).points.is_empty() && force >= 1.0 { self.colorie(i, &[c], true, true); None } else { Some(vec![[c[0], c[1], c[2], force]]) } }
                    _ => None,
                };
                self.seme(i, l, teintes)?;
            }
            "set_points" => { let v = a.prend("points").unwrap_or(Valeur::Rien); let l = self.lit_points(&v)?; if l.len() > GRAINS_MAX { return self.faute(format!("Un nuage compte {GRAINS_MAX} points au plus.")); } self.monde.m(i).points = Rc::new(l); }
            "paint" => { let v = a.prend("colors").unwrap_or(Valeur::Rien); let t = self.lit_rvba(&v)?; let faut = self.monde.o(i).points.len(); if t.len() != faut { return self.faute(format!("Il faut une couleur par point : {faut}, pas {}.", t.len())); } self.teinte_nuage(i, t); }
            "set_color_by_gradient" => {
                let mut l: Vec<Couleur> = Vec::new();
                for v in std::mem::take(&mut a.p) { l.extend(self.couleurs(&v)?); }
                if l.is_empty() { return self.faute("Des couleurs sont attendues."); }
                let n = self.monde.o(i).points.len();
                let t = (0..n).map(|k| { let c = super::formes::degrade(&l, k as f64 / (n.max(2) - 1) as f64); [c[0], c[1], c[2], 1.0] }).collect();
                self.teinte_nuage(i, t);
            }
            "set_stroke_width" => { let w = self.place_nombre(a, "stroke_width", 4.0)?; self.monde.m(i).valeur = RAYON * w.max(0.0); }
            "get_stroke_width" => return Ok(Some(Valeur::Reel(self.monde.o(i).valeur / RAYON))),
            // Un point sur `factor` reste.
            "thin_out" => { let k = self.place_nombre(a, "factor", 5.0)?.max(1.0) as usize; let l: Vec<usize> = (0..self.monde.o(i).points.len()).step_by(k).collect(); garde(self, &l); }
            "filter_out" => {
                let f = a.prend("condition").unwrap_or(Valeur::Rien);
                let l = self.monde.o(i).points.clone();
                let mut r = Vec::with_capacity(l.len());
                for (k, p) in l.iter().enumerate() { if !self.rappelle(&f, vec![vecteur(*p)])?.vrai() { r.push(k); } }
                garde(self, &r);
            }
            "get_all_points" | "get_points" => return Ok(Some(grille3(&self.monde.o(i).points))),
            "get_num_points" => return Ok(Some(Valeur::Ent(self.monde.o(i).points.len() as i64))),
            _ => return Ok(None),
        }
        Ok(Some(Valeur::Objet(i)))
    }
    /// Attributs d'un nuage ou d'une image que l'on écrit ; faux pour tout le reste.
    pub fn pose_nuage(&mut self, i: Id, n: &str, v: &Valeur) -> Res<bool> {
        match (self.monde.o(i).donnees.clone(), n) {
            (Donnees::Nuage(_), "points") => { self.methode_nuage(i, "set_points", &mut Args::place(vec![v.clone()]))?; }
            (Donnees::Nuage(_), "rgbas") => { let t = self.lit_rvba(v)?; self.teinte_nuage(i, t); }
            (Donnees::Nuage(_), "stroke_width") => { let w = self.nombre(v)?; self.monde.m(i).valeur = RAYON * w.max(0.0); }
            (_, "points") if let Some(coins) = self.facettes(i) => {
                let l = self.lit_points(v)?;
                let faut: usize = coins.iter().map(|x| x.1).sum();
                if l.len() != faut { return self.faute(format!("Cette surface a {faut} coins : {} points n'y entrent pas.", l.len())); }
                let mut l = &l[..];
                for (e, n) in coins { let (x, y) = l.split_at(n); self.monde.m(e).points = Rc::new(brisee(x, true)); l = y; }
            }
            (Donnees::Image(_), "points") => { let l = self.lit_points(v)?; if l.len() != 4 { return self.faute("Une image a quatre coins : haut gauche, haut droit, bas gauche, bas droit."); } self.monde.m(i).points = Rc::new(l); }
            (Donnees::Image(_), "pixel_array") => { let p = self.lit_image(v)?; self.monde.m(i).donnees = Donnees::Image(Rc::new(p)); }
            _ => return Ok(false),
        }
        Ok(true)
    }
    /// Facettes d'une surface quadrillée, et le nombre de coins de chacune ; `points` en est la suite.
    fn facettes(&self, i: Id) -> Option<Vec<(Id, usize)>> {
        let o = self.monde.o(i);
        (o.classe == "Surface" && o.points.is_empty() && !o.enfants.is_empty() && o.enfants.iter().all(|e| self.monde.o(*e).facette)).then(|| o.enfants.iter().map(|e| (*e, self.monde.o(*e).points.len() / 4)).collect())
    }
    pub fn lit_nuage(&self, i: Id, n: &str) -> Option<Valeur> {
        let o = self.monde.o(i);
        match (&o.donnees, n) {
            (Donnees::Nuage(_) | Donnees::Image(_), "points") => Some(grille3(&o.points)),
            (_, "points") if let Some(l) = self.facettes(i) => Some(grille3(&l.iter().flat_map(|(e, n)| (0..*n).map(|k| self.monde.o(*e).points[4 * k])).collect::<Vec<_>>())),
            (Donnees::Nuage(_), "stroke_width") => Some(Valeur::Reel(o.valeur / RAYON)),
            (Donnees::Nuage(x), "rgbas") => { let c = [o.style.fond[0], o.style.fond[1], o.style.fond[2], 1.0]; let n = o.points.len(); Some(Valeur::Tableau(Tableau::new(Forme::new(&[n, 4]).ok()?, Type::Reel, (0..n).flat_map(|k| x.teintes.get(k).copied().unwrap_or(c).map(f64::from)).collect()))) }
            (Donnees::Image(p), "pixel_array") => Some(Valeur::Tableau(Tableau::new(Forme::new(&[p.h, p.l, 4]).ok()?, Type::Ent, p.pixels.iter().map(|x| f64::from(*x)).collect()))),
            _ => None,
        }
    }

    /// Pixels d'une image : des nombres de 0 à 255, ou des parts de rouge, vert, bleu et opacité.
    fn lit_image(&mut self, v: &Valeur) -> Res<Image> {
        let huit = |x: f64| x.clamp(0.0, 255.0).round() as u8;
        if let Valeur::Tableau(t) = v && matches!(t.forme.rang(), 2 | 3) && t.genre != Type::Complexe {
            let d = t.forme.liste();
            let c = d.get(2).copied().unwrap_or(1);
            if !matches!(c, 1 | 3 | 4) || t.est_vide() { return self.faute("Un pixel est un nombre de 0 à 255, ou [rouge, vert, bleu]."); }
            if d[0] * d[1] > PIXELS_MAX { return self.faute(format!("Cette image dépasse {PIXELS_MAX} pixels.")); }
            self.pas((d[0] * d[1]) as u64 / 16)?;
            let l = t.nombres();
            return Ok(Image::new(d[1], d[0], l.chunks_exact(c).flat_map(|x| { let g = |k: usize| huit(x[k]); let a = if c == 4 { x[3].clamp(0.0, 255.0) / 255.0 } else { 1.0 }; if c == 1 { [g(0), g(0), g(0), 255] } else if c == 3 { [g(0), g(1), g(2), 255] } else { [huit(x[0] * a), huit(x[1] * a), huit(x[2] * a), huit(x[3])] } }).collect()));
        }
        let mut pixels = Vec::new();
        let mut large = 0;
        let lignes = self.elements(v)?;
        for l in &lignes {
            let l = self.elements(l)?;
            if l.is_empty() || (large > 0 && l.len() != large) { return self.faute("Les lignes d'une image ont toutes la même longueur."); }
            large = l.len();
            if pixels.len() / 4 + large > PIXELS_MAX { return self.faute(format!("Cette image dépasse {PIXELS_MAX} pixels.")); }
            for x in &l { pixels.extend(match (x.nombre(), x.nombres()) { (Some(g), _) => [huit(g), huit(g), huit(g), 255], (_, Some(l)) if l.len() >= 3 => [huit(l[0]), huit(l[1]), huit(l[2]), 255], _ => return self.faute("Un pixel est un nombre de 0 à 255, ou [rouge, vert, bleu].") }); }
        }
        if pixels.is_empty() { return self.faute("Cette image est vide."); }
        Ok(Image::new(large, lignes.len(), pixels))
    }
    /// `ImageMobject` : une photo confiée par l'hôte, désignée par son nom, ou un tableau de pixels écrit par la scène.
    pub fn photo(&mut self, a: &mut Args) -> Res<Id> {
        let v = a.prend("filename_or_array").unwrap_or(Valeur::Rien);
        let hauteur = self.arg_nombre(a, "scale_to_resolution", 1080.0)?;
        for k in ["invert", "image_mode"] { a.nomme(k); }
        let c = self.cadre[1] / hauteur.max(1.0);
        let p = if let Valeur::Texte(nom) = &v {
            let Some(p) = super::photos::trouve(nom) else { return self.faute(format!("Une scène ne lit aucun fichier : la page doit lui confier la photo « {nom} ». ImageMobject accepte aussi un tableau de pixels, par exemple [[0, 255], [255, 0]].")); };
            p
        } else {
            let p = self.lit_image(&v)?;
            if p.l * p.h <= PIXELS_NETS && p.pixels.chunks_exact(4).all(|x| x[3] == 255) { return self.pixels_nets(&p, c, a); }
            Rc::new(p)
        };
        let (x, y) = (p.l as f64 * c / 2.0, p.h as f64 * c / 2.0);
        let mut o = self.vierge("ImageMobject", vec![[-x, y, 0.0], [x, y, 0.0], [-x, -y, 0.0], [x, -y, 0.0]]);
        (o.style.epaisseur, o.style.opacite_fond, o.donnees) = (0.0, 1.0, Donnees::Image(p));
        let i = self.monde.ajoute(o);
        self.habille(i, a)?;
        Ok(i)
    }
    /// Une petite image montre ses pixels : chacun est un carré aux bords nets.
    fn pixels_nets(&mut self, p: &Image, c: f64, a: &mut Args) -> Res<Id> {
        let teinte = |j: usize, i: usize| { let k = 4 * (j * p.l + i); [p.pixels[k], p.pixels[k + 1], p.pixels[k + 2]].map(|x| f32::from(x) / 255.0) };
        let mut e = Vec::new();
        for j in 0..p.h {
            // Des pixels voisins de même teinte ne font qu'un rectangle.
            let mut i = 0;
            while i < p.l {
                let t = teinte(j, i);
                let n = (i..p.l).take_while(|k| teinte(j, *k) == t).count();
                let mut o = self.vierge("Pixel", super::formes::rectangle(n as f64 * c, c).into_iter().map(|p| plus(p, [(i as f64 + n as f64 / 2.0) * c, -(j as f64) * c, 0.0])).collect());
                // Un trait de même teinte ferme le jour entre deux pixels voisins.
                (o.style.fond, o.style.trait_, o.style.opacite_fond, o.style.epaisseur) = (t, t, 1.0, 0.4);
                e.push(self.monde.ajoute(o));
                i += n;
            }
        }
        let i = self.groupe(e);
        self.monde.va(i, O);
        self.habille(i, a)?;
        Ok(i)
    }
}
