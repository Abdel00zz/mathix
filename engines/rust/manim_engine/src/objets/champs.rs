//! Champs de vecteurs : flèches, lignes de courant, et objets portés par le champ.
use super::formes::degrade;
use crate::couleurs::Couleur;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::rapide::{Entree, Releve, Sortie};
use crate::langage::valeurs::{Valeur, tuple, vecteur};
use crate::scene::allures::{Allure, douce, lineaire};
use crate::scene::anime::{Anim, Geste};
use crate::scene::geometrie::{self as geo, O, P3, distance, fois, moins, plus};
use crate::scene::objet::{Donnees, Id};
use std::rc::Rc;

/// Réglages communs aux champs : couleurs selon la force, et teinte seule s'il y en a une.
struct Teintes { bornes: (f64, f64), echelle: Vec<Couleur>, seule: Option<Couleur>, regle: Option<Valeur> }
impl Teintes { fn de(&self, force: f64) -> Couleur { self.seule.unwrap_or_else(|| degrade(&self.echelle, ((force - self.bornes.0) / (self.bornes.1 - self.bornes.0)).clamp(0.0, 1.0))) } }

const POINT: &[Entree] = &[Entree::Point];
const METHODES: &[&str] = &["nudge", "get_nudge_updater", "start_submobject_movement", "stop_submobject_movement"];
const METHODES_COURANT: &[&str] = &["create", "start_animation", "end_animation"];

impl Machine {
    /// Vitesse du champ en un point ; nulle là où il n'est pas défini.
    fn vitesse(&mut self, f: &mut Releve, p: P3) -> Res<P3> { Ok(f.image(self, &p)?.unwrap_or(O)) }
    /// Point porté par le champ pendant `h` (Runge-Kutta d'ordre 4).
    pub fn avance(&mut self, f: &mut Releve, p: P3, h: f64) -> Res<P3> {
        let a = self.vitesse(f, p)?;
        let b = self.vitesse(f, plus(p, fois(a, h / 2.0)))?;
        let c = self.vitesse(f, plus(p, fois(b, h / 2.0)))?;
        let d = self.vitesse(f, plus(p, fois(c, h)))?;
        Ok(plus(p, fois(plus(plus(a, d), fois(plus(b, c), 2.0)), h / 6.0)))
    }
    fn teintes_champ(&mut self, a: &mut Args) -> Res<Teintes> {
        let bornes = (self.arg_nombre(a, "min_color_scheme_value", 0.0)?, self.arg_nombre(a, "max_color_scheme_value", 2.0)?);
        if bornes.1 <= bornes.0 { return self.faute("max_color_scheme_value doit dépasser min_color_scheme_value."); }
        let regle = a.nomme("color_scheme").filter(|v| !matches!(v, Valeur::Rien));
        let echelle = match a.nomme("colors") { Some(v) => self.couleurs(&v)?, None => ["BLUE", "GREEN", "YELLOW", "RED"].map(|n| self.teinte(n)).to_vec() };
        let seule = match a.nomme("color") { Some(v) if !matches!(v, Valeur::Rien) => Some(self.couleur(&v)?), _ => None };
        Ok(Teintes { bornes, echelle, seule, regle })
    }
    /// Teinte d'une vitesse : selon sa longueur, ou selon la règle « color_scheme » de l'auteur.
    fn teinte_de(&mut self, t: &Teintes, v: P3) -> Res<Couleur> { let x = match &t.regle { Some(f) => { let r = self.rappelle(f, vec![vecteur(v)])?; self.nombre(&r)? } None => geo::norme(v) }; Ok(t.de(x)) }
    /// Points de départ : ceux d'un quadrillage, pas nul remplacé par un demi.
    fn quadrille(&mut self, a: &mut Args, dx: [f64; 3], dy: [f64; 3], max: f64) -> Res<([f64; 3], [f64; 3], Vec<P3>)> {
        let pas = |r: [f64; 3]| [r[0], r[1], if r[2] > 0.0 { r[2] } else { 0.5 }];
        let (x, y) = (pas(self.plage(a, "x_range", dx)?), pas(self.plage(a, "y_range", dy)?));
        if (x[1] - x[0]) / x[2] * (y[1] - y[0]) / y[2] > max { return self.faute("Ce champ a trop de lignes : augmentez le pas."); }
        let nb = |r: [f64; 3]| ((r[1] - r[0]) / r[2] + 1e-6) as usize;
        let l = (0..=nb(x)).flat_map(|i| (0..=nb(y)).map(move |j| [x[0] + i as f64 * x[2], y[0] + j as f64 * y[2], 0.0])).collect();
        Ok((x, y, l))
    }

    pub fn champs(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        if !matches!(n, "VectorField" | "ArrowVectorField" | "StreamLines") { return Ok(None); }
        let f = match a.prend("func") { Some(f) => f, None => return self.faute(format!("{n} attend une fonction : lambda p: …")) };
        let t = self.teintes_champ(a)?;
        let d = [self.cadre[0] / 2.0, self.cadre[1] / 2.0];
        let i = match n {
            "ArrowVectorField" => {
                let (_, _, l) = self.quadrille(a, [-d[0].floor(), d[0].floor(), 0.5], [-d[1], d[1], 0.5], 4000.0)?;
                let longueur = a.nomme("length_func");
                a.nomme("vector_config");
                let mut e = Vec::new();
                let mut champ = Releve::new(self, &f, POINT, Sortie::Point);
                for p in l {
                    let v = self.vitesse(&mut champ, p)?;
                    let l = geo::norme(v);
                    if l < 1e-9 { continue; }
                    let k = match &longueur { Some(g) => { let r = self.rappelle(g, vec![Valeur::Reel(l)])?; self.nombre(&r)? } None => 0.45 / (1.0 + (-l).exp()) };
                    let mut o = self.vierge("Vector", geo::segment(p, plus(p, fois(v, k / l))).to_vec());
                    o.style.trait_ = t.de(l);
                    o.style.epaisseur = 2.5;
                    o.donnees = Donnees::Segment { tampon: 0.0 };
                    let q = self.monde.ajoute(o);
                    self.met_pointe(q, (0.35 * k).min(0.18), false);
                    e.push(q);
                }
                self.groupe(e)
            }
            "StreamLines" => self.courants(&f, &t, d, a)?,
            _ => self.groupe(Vec::new()),
        };
        self.habille(i, a)?;
        self.pose_attribut_de(i, "func", f.clone());
        self.pose_attribut_de(i, "_champ", f);
        Ok(Some(Valeur::Objet(i)))
    }

    /// Lignes de courant : chaque point du quadrillage, un peu déplacé au hasard, suit le champ.
    fn courants(&mut self, f: &Valeur, t: &Teintes, d: [f64; 2], a: &mut Args) -> Res<Id> {
        let (x, y, l) = self.quadrille(a, [-d[0].ceil(), d[0].ceil(), 0.5], [-d[1].ceil(), d[1].ceil(), 0.5], 4000.0)?;
        let bruit = self.arg_nombre(a, "noise_factor", y[2] / 2.0)?;
        let fois_ = self.arg_nombre(a, "n_repeats", 1.0)?.clamp(1.0, 10.0) as usize;
        let (dt, vie) = (self.arg_nombre(a, "dt", 0.05)?, self.arg_nombre(a, "virtual_time", 3.0)?);
        let (ancres, marge) = (self.arg_nombre(a, "max_anchors_per_line", 24.0)?.clamp(4.0, 100.0) as usize, self.arg_nombre(a, "padding", 3.0)?);
        let (epais, op) = (self.arg_nombre(a, "stroke_width", 1.0)?, self.arg_nombre(a, "opacity", 1.0)?);
        for k in ["three_dimensions", "z_range"] { a.nomme(k); }
        if !(dt > 0.0 && vie > 0.0 && vie / dt <= 2000.0) { return self.faute("StreamLines : « dt » et « virtual_time » doivent être positifs, avec 2000 pas au plus."); }
        let pas = (vie / dt) as usize + 1;
        let dehors = |p: P3| p[0] < x[0] - marge || p[0] > x[1] + marge || p[1] < y[0] - marge || p[1] > y[1] + marge;
        let mut e = Vec::new();
        let f = &mut Releve::new(self, f, POINT, Sortie::Point);
        for p in l.iter().flat_map(|p| std::iter::repeat_n(*p, fois_)) {
            let mut l = vec![[p[0] + (self.hasard() - 0.5) * bruit, p[1] + (self.hasard() - 0.5) * bruit, 0.0]];
            for _ in 0..pas { let p = *l.last().unwrap(); let q = plus(p, fois(self.vitesse(f, p)?, dt)); if dehors(q) || distance(p, q) < 1e-9 { break; } l.push(q); }
            if l.len() < 2 { continue; }
            let saut = l.len().div_ceil(ancres).max(1);
            let (p, q) = (l[0], *l.last().unwrap());
            let mut s: Vec<P3> = l.iter().copied().step_by(saut).collect();
            if distance(*s.last().unwrap(), q) > 1e-9 { s.push(q); }
            // La ligne change de teinte avec la vitesse, relevée en cinq points.
            let mut teintes = Vec::with_capacity(5);
            for k in 0..5 { let v = self.vitesse(f, l[k * (l.len() - 1) / 4])?; teintes.push(self.teinte_de(t, v)?); }
            let mut o = self.vierge("StreamLine", geo::lisse(&s));
            let (u, v) = (teintes[0], teintes[4]);
            (o.style.trait_, o.style.epaisseur, o.style.opacite) = (u, epais, op);
            if teintes.iter().any(|c| *c != u) || u != v { let d = moins(q, p); o.style.nuancie(&teintes, true, false); o.style.nuance().sens = [d[0], d[1]].map(|x| if x.abs() < 1e-9 { 0.0 } else { x.signum() }); }
            // Temps que met un point à la parcourir.
            o.valeur = (l.len() - 1) as f64 * dt;
            e.push(self.monde.ajoute(o));
        }
        if e.is_empty() { return self.faute("Ce champ est nul partout : aucune ligne à tracer."); }
        let i = self.groupe(e);
        self.pose_attribut_de(i, "virtual_time", Valeur::Reel(vie));
        self.pose_attribut_de(i, "stream_lines", Valeur::Objet(i));
        self.pose_attribut_de(i, "_courant", Valeur::Bool(true));
        Ok(i)
    }

    /// Méthodes propres aux champs ; `None` si `i` n'en est pas un.
    pub fn methode_champ(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let Some(f) = self.attr(i, "_champ") else { return Ok(None) };
        if METHODES_COURANT.contains(&n) && self.attr(i, "_courant").is_some() { return self.methode_courant(i, n, a).map(Some); }
        if !METHODES.contains(&n) { return Ok(None); }
        let moi = Valeur::Objet(i);
        if n == "nudge" {
            let o = self.arg_objet(a, "mob")?;
            let (dt, k) = (self.place_nombre(a, "dt", 1.0)?, self.place_nombre(a, "substeps", 1.0)?);
            let tous = a.prend("pointwise").is_some_and(|v| v.vrai());
            self.pousse(&f, o, dt, k.clamp(1.0, 200.0) as usize, tous)?;
            return Ok(Some(moi));
        }
        if n == "stop_submobject_movement" { for j in self.monde.o(i).enfants.clone() { self.monde.m(j).suiveurs.retain(|s| !matches!(&s.0, Valeur::Methode(m) if &*m.1 == "__pousse")); } return Ok(Some(moi)); }
        let v = self.place_nombre(a, "speed", 1.0)?;
        let tous = a.prend("pointwise").is_some_and(|v| v.vrai());
        let g = Valeur::Methode(Rc::new((tuple(vec![f, Valeur::Reel(v), Valeur::Bool(tous)]), "__pousse".into())));
        if n == "get_nudge_updater" { return Ok(Some(g)); }
        for j in self.monde.o(i).enfants.clone() { self.monde.m(j).suiveurs.push((g.clone(), true)); }
        Ok(Some(moi))
    }
    /// L'objet entier suit la vitesse de son centre, ou chacun de ses points suit la sienne.
    pub fn pousse(&mut self, f: &Valeur, o: Id, dt: f64, k: usize, tous: bool) -> Res<()> {
        let h = dt / k as f64;
        // Pour quelques appels, compiler coûterait plus que de calculer.
        let f = &mut if tous || k > 4 { Releve::new(self, f, POINT, Sortie::Point) } else { Releve::simple(f, POINT, Sortie::Point) };
        for _ in 0..k {
            if tous {
                for j in self.monde.traces(o) { let l = self.monde.o(j).points.clone(); let q = l.iter().map(|p| self.avance(f, *p, h)).collect::<Res<Vec<_>>>()?; self.monde.m(j).points = Rc::new(q); }
            } else { let c = self.monde.centre(o); let q = self.avance(f, c, h)?; self.monde.deplace(o, moins(q, c)); }
        }
        Ok(())
    }

    fn methode_courant(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Valeur> {
        let vie = self.attr(i, "virtual_time").and_then(|v| v.nombre()).unwrap_or(3.0);
        let lignes = self.monde.o(i).enfants.clone();
        match n {
            "create" => {
                let lag = self.place_nombre(a, "lag_ratio", 0.5 / lignes.len() as f64)?;
                let duree = self.place_nombre(a, "run_time", vie)?;
                // Dans le désordre, sinon l'image se remplirait de gauche à droite.
                let mut l = lignes;
                for k in (1..l.len()).rev() { let j = (self.hasard() * (k + 1) as f64) as usize; l.swap(k, j.min(k)); }
                let anims = l.into_iter().map(|j| { let mut g = Anim::new(Geste::Trace, Some(j)); g.introduit = true; Rc::new(g) }).collect();
                let mut g = Anim::new(Geste::Groupe { anims, succession: false }, None);
                (g.duree, g.lag, g.allure) = (duree, lag, Allure::F(lineaire));
                Ok(Valeur::Anim(Rc::new(self.regle_anim(g, a)?)))
            }
            "start_animation" => {
                let monte = a.prend("warm_up").is_none_or(|v| v.vrai());
                let (vitesse, large) = (self.place_nombre(a, "flow_speed", 1.0)?, self.place_nombre(a, "time_width", 0.3)?);
                for k in ["rate_func", "line_animation_class"] { a.prend(k); }
                if !(vitesse > 0.0 && large > 0.0) { return self.faute("start_animation : « flow_speed » et « time_width » doivent être positifs."); }
                self.monde.m(i).suiveurs.retain(|s| !matches!(&s.0, Valeur::Methode(m) if &*m.1 == "__coule"));
                self.pose_attribut_de(i, "flow_speed", Valeur::Reel(vitesse));
                let entier = self.monde.copie(i);
                self.pose_attribut_de(i, "_entier", Valeur::Objet(entier));
                // Chaque ligne a son propre départ ; sans mise en route, le courant est déjà établi.
                for j in &lignes { let t = self.hasard() * vie; self.monde.m(*j).valeur = if monte { -t } else { t }; }
                let g = Valeur::Methode(Rc::new((vecteur([entier as f64, vie, vitesse, large]), "__coule".into())));
                self.monde.m(i).suiveurs.push((g.clone(), true));
                self.rappelle(&g, vec![Valeur::Objet(i), Valeur::Reel(0.0)])?;
                Ok(Valeur::Rien)
            }
            _ => {
                let Some(Valeur::Objet(entier)) = self.attr(i, "_entier") else { return self.faute("Appelez d'abord start_animation.") };
                self.monde.m(i).suiveurs.retain(|s| !matches!(&s.0, Valeur::Methode(m) if &*m.1 == "__coule"));
                let c = self.monde.copie(entier);
                let mut g = Anim::new(Geste::Transforme { cible: c, remplace: false, arc: 0.0, axe: [0.0, 0.0, 1.0] }, Some(i));
                (g.duree, g.allure) = (vie / 2.0, Allure::F(douce));
                Ok(Valeur::Anim(Rc::new(self.regle_anim(g, a)?)))
            }
        }
    }
    /// Avance les lignes de courant de `dt` : sur chacune, un trait passe, puis recommence.
    pub fn coule(&mut self, i: Id, o: &Valeur, dt: f64) -> Res<()> {
        let l = o.nombres().unwrap_or_default();
        let (entier, vie, vitesse, large) = (l[0] as Id, l[1], l[2], l[3]);
        for (j, k) in self.monde.o(i).enfants.clone().into_iter().zip(self.monde.o(entier).enfants.clone()) {
            let mut t = self.monde.o(j).valeur + dt * vitesse;
            if t >= vie { t -= vie; }
            self.monde.m(j).valeur = t;
            if self.brouillon { continue; }
            let u = (t / self.monde.o(k).valeur.max(1e-9)).clamp(0.0, 1.0) * (1.0 + large);
            let l = self.monde.o(k).points.clone();
            self.monde.m(j).points = Rc::new(if u <= 0.0 || u >= 1.0 + large { Vec::new() } else { geo::portion(&l, (u - large).max(0.0), u.min(1.0)) });
        }
        Ok(())
    }
}
