//! Formes planes, groupes et suiveurs de valeur, avec les réglages par défaut de Manim.
use crate::couleurs::nommee;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::valeurs::Valeur;
use crate::scene::geometrie::{self as geo, O, P3, brisee, fois, moins, norme, normale, plus, unitaire};
use crate::scene::objet::{Donnees, Fixe, Id, Objet, Style};
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

pub const HAUT: P3 = [0.0, 1.0, 0.0];
pub const BAS: P3 = [0.0, -1.0, 0.0];
pub const DROITE: P3 = [1.0, 0.0, 0.0];
pub const GAUCHE: P3 = [-1.0, 0.0, 0.0];
pub const DEVANT: P3 = [0.0, 0.0, 1.0];

/// Triangle plein d'une pointe de flèche, dont le sommet est en `p`.
pub fn pointe(p: P3, sens: P3, l: f64) -> Vec<P3> {
    let n = if sens[0].hypot(sens[1]) > 1e-9 { unitaire(normale(sens)) } else { DROITE };
    let base = moins(p, fois(sens, l));
    brisee(&[p, plus(base, fois(n, l / 2.0)), moins(base, fois(n, l / 2.0))], true)
}
/// Pointe d'une forme donnée, et si elle est pleine. Le premier point est toujours le bout.
fn pointe_de(forme: &str, p: P3, sens: P3, l: f64) -> (Vec<P3>, bool) {
    let n = if sens[0].hypot(sens[1]) > 1e-9 { unitaire(normale(sens)) } else { DROITE };
    let a = |x: f64, y: f64| plus(p, plus(fois(sens, x * l), fois(n, y * l)));
    let trace = if forme.contains("Circle") { geo::arc(a(-0.5, 0.0), l / 2.0, geo::angle_de(sens), TAU) }
        else if forme.contains("Square") { brisee(&[p, a(0.0, 0.5), a(-1.0, 0.5), a(-1.0, -0.5), a(0.0, -0.5)], true) }
        else if forme == "StealthTip" { brisee(&[p, a(-1.2, 0.5), a(-0.85, 0.0), a(-1.2, -0.5)], true) }
        else { pointe(p, sens, l) };
    (trace, !matches!(forme, "ArrowTriangleTip" | "ArrowCircleTip" | "ArrowSquareTip"))
}
pub fn rectangle(l: f64, h: f64) -> Vec<P3> { let (x, y) = (l / 2.0, h / 2.0); brisee(&[[x, y, 0.0], [-x, y, 0.0], [-x, -y, 0.0], [x, -y, 0.0]], true) }
pub fn arrondi(l: f64, h: f64, r: f64) -> Vec<P3> {
    let r = r.abs().min(l / 2.0).min(h / 2.0);
    if r < 1e-9 { return rectangle(l, h); }
    let (x, y) = (l / 2.0 - r, h / 2.0 - r);
    let mut p: Vec<P3> = Vec::new();
    for (c, a) in [([x, y, 0.0], 0.0), ([-x, y, 0.0], PI / 2.0), ([-x, -y, 0.0], PI), ([x, -y, 0.0], 1.5 * PI)] {
        let q = geo::arc(c, r, a, PI / 2.0);
        if let Some(d) = p.last().copied() { p.extend(geo::segment(d, q[0])); }
        p.extend(q);
    }
    let (a, b) = (p[p.len() - 1], p[0]);
    p.extend(geo::segment(a, b));
    p
}
fn polygone(n: usize, r: f64, debut: f64, saut: usize) -> Vec<P3> {
    let s = |i: usize| { let t = debut + TAU * (i as f64) / n as f64; [r * t.cos(), r * t.sin(), 0.0] };
    if saut <= 1 { return brisee(&(0..n).map(s).collect::<Vec<_>>(), true); }
    let mut vus = vec![false; n];
    let mut l = Vec::new();
    for d in 0..n { if vus[d] { continue; } let (mut p, mut i) = (Vec::new(), d); while !vus[i] { vus[i] = true; p.push(s(i)); i = (i + saut) % n; } l.extend(brisee(&p, true)); }
    l
}
/// Accolade horizontale de largeur `l`, pointe en bas ; la pointe est la fin de la quatrième cubique.
pub fn accolade(l: f64, h: f64) -> Vec<P3> {
    let r = (h * 1.1).min(l / 4.0);
    let (m, e, c) = (l / 2.0, (0.22 * h).min(0.06), -h / 2.0);
    let q = |a: P3, k1: P3, k2: P3, b: P3| [a, k1, k2, b];
    let mut p = Vec::new();
    p.extend(q([0.0, 0.0, 0.0], [0.05 * r, 0.75 * c, 0.0], [0.35 * r, c, 0.0], [r, c, 0.0]));
    p.extend(geo::segment([r, c, 0.0], [m - r, c, 0.0]));
    p.extend(q([m - r, c, 0.0], [m - 0.35 * r, c, 0.0], [m - 0.05 * r, 1.25 * c, 0.0], [m, -h, 0.0]));
    p.extend(q([m, -h, 0.0], [m + 0.05 * r, 1.25 * c, 0.0], [m + 0.35 * r, c, 0.0], [m + r, c, 0.0]));
    p.extend(geo::segment([m + r, c, 0.0], [l - r, c, 0.0]));
    p.extend(q([l - r, c, 0.0], [l - 0.35 * r, c, 0.0], [l - 0.05 * r, 0.75 * c, 0.0], [l, 0.0, 0.0]));
    let d = c + e;
    p.extend(q([l, 0.0, 0.0], [l - 0.12 * r, 0.75 * d, 0.0], [l - 0.4 * r, d, 0.0], [l - r, d, 0.0]));
    p.extend(geo::segment([l - r, d, 0.0], [m + r, d, 0.0]));
    p.extend(q([m + r, d, 0.0], [m + 0.4 * r, d, 0.0], [m + 0.08 * r, d - 0.1 * h, 0.0], [m, -h, 0.0]));
    p.extend(q([m, -h, 0.0], [m - 0.08 * r, d - 0.1 * h, 0.0], [m - 0.4 * r, d, 0.0], [m - r, d, 0.0]));
    p.extend(geo::segment([m - r, d, 0.0], [r, d, 0.0]));
    p.extend(q([r, d, 0.0], [0.4 * r, d, 0.0], [0.12 * r, 0.75 * d, 0.0], [0.0, 0.0, 0.0]));
    p
}
/// Coupe un tracé en tirets, à longueur égale, bouts pleins.
pub fn tirets(l: &[P3], n: usize, part: f64) -> Vec<Vec<P3>> {
    let ferme = l.first().zip(l.last()).is_some_and(|(a, b)| geo::distance(*a, *b) < 1e-6);
    let n = n.clamp(1, 600);
    let pas = if ferme { 1.0 / n as f64 } else { 1.0 / (n as f64 - 1.0 + part) };
    (0..n).map(|i| geo::portion(l, i as f64 * pas, i as f64 * pas + part * pas)).filter(|p| !p.is_empty()).collect()
}

impl Machine {
    /// Angle du petit arc. Le signe du rayon détermine le sens du parcours.
    fn angle_rayon(&self, p: P3, q: P3, rayon: f64) -> Res<f64> {
        let d = geo::distance(p, q) / 2.0;
        if d == 0.0 { return Ok(0.0); }
        if rayon.abs() < d { return self.faute("Ce rayon est trop petit pour joindre les deux points."); }
        Ok(2.0 * (d / rayon).asin())
    }

    pub fn encre(&self) -> crate::couleurs::Couleur { nommee("WHITE", self.theme).unwrap_or_default() }
    pub fn teinte(&self, nom: &str) -> crate::couleurs::Couleur { nommee(nom, self.theme).unwrap_or_default() }
    pub fn vierge(&self, classe: &'static str, points: Vec<P3>) -> Objet {
        let c = self.encre();
        Objet { classe, famille: None, donnees: Donnees::Rien, points: Rc::new(points), style: Style { trait_: c, epaisseur: 4.0, opacite: 1.0, fond: c, ..Style::default() }, enfants: Vec::new(), z: 0.0, valeur: 0.0, suiveurs: Vec::new(), fixe: Fixe::Monde, etiquette: false, facette: false, tex: None, cible: None, sauvegarde: None, attributs: Vec::new() }
    }
    pub fn groupe(&mut self, enfants: Vec<Id>) -> Id { let mut o = self.vierge("VGroup", Vec::new()); o.enfants = enfants; self.monde.ajoute(o) }
    /// Objets de départ : cadre de la caméra et réglages de l'espace.
    pub fn reserves(&mut self) {
        let mut c = self.vierge("camera.frame", rectangle(self.cadre[0], self.cadre[1]));
        c.style.opacite = 0.0;
        self.monde.ajoute(c);
        for v in [0.0, -PI / 2.0, 0.0, 1.0, 20.0] { let mut o = self.vierge("ValueTracker", Vec::new()); o.valeur = v; self.monde.ajoute(o); }
        // La lampe de Manim : à gauche, devant et au-dessus.
        let mut l = self.vierge("Dot3D", vec![[-7.0, -9.0, 10.0]; 4]);
        l.style.opacite = 0.0;
        self.monde.ajoute(l);
    }
    pub fn trace(&mut self, classe: &'static str, points: Vec<P3>, a: &mut Args) -> Res<Id> {
        let o = self.vierge(classe, points);
        let i = self.monde.ajoute(o);
        self.habille(i, a)?;
        Ok(i)
    }
    /// Couleurs, épaisseur, opacités et rang donnés à la création.
    pub fn habille(&mut self, i: Id, a: &mut Args) -> Res<()> {
        if let Some(v) = a.nomme("color") && !matches!(v, Valeur::Rien) { let l = self.couleurs(&v)?; self.colorie(i, &l, true, true); }
        if let Some(v) = a.nomme("stroke_color") && !matches!(v, Valeur::Rien) { let l = self.couleurs(&v)?; self.colorie(i, &l, true, false); }
        if let Some(v) = a.nomme("fill_color") && !matches!(v, Valeur::Rien) { let l = self.couleurs(&v)?; self.colorie(i, &l, false, true); }
        if let Some(v) = a.nomme("stroke_width") { let x = self.nombre(&v)?; self.monde.styles(i, |s| s.epaisseur = x); }
        if let Some(v) = a.nomme("stroke_opacity") { self.opacite_trait(i, &v)?; }
        if let Some(v) = a.nomme("fill_opacity") { self.opacite_fond(i, &v)?; }
        if let Some(v) = a.nomme("sheen_factor") { let x = self.nombre(&v)?; self.lustre(i, x); }
        if let Some(v) = a.nomme("sheen_direction") { let d = self.point(&v)?; self.sens_degrade(i, d); }
        if let Some(v) = a.nomme("cap_style") { let b = self.forme_bout(&v)?; self.monde.styles(i, |s| s.bouts = b); }
        if let Some(v) = a.nomme("joint_type") { let c = self.forme_coin(&v)?; self.monde.styles(i, |s| s.coins = c); }
        if let Some(v) = a.nomme("opacity") { let x = self.nombre(&v)?.clamp(0.0, 1.0); self.monde.styles(i, |s| { s.opacite = x; if s.opacite_fond > 0.0 { s.opacite_fond = x; } }); }
        if let Some(v) = a.nomme("z_index") { let x = self.nombre(&v)?; for i in self.monde.famille(i) { self.monde.m(i).z = x; } }
        Ok(())
    }
    /// Reflet de Manim : la seconde teinte est la première, éclaircie.
    pub fn lustre(&mut self, i: Id, x: f64) {
        let clair = |c: crate::couleurs::Couleur| crate::couleurs::melange(c, [if x < 0.0 { 0.0 } else { 1.0 }; 3], x.abs().min(1.0) as f32);
        self.monde.styles(i, |s| { let (t, f) = (clair(s.trait_), clair(s.fond)); let d = s.nuance(); (d.trait2, d.fond2, d.milieu) = (t, f, Default::default()); });
    }
    /// Une couleur pour tous, ou un dégradé réparti sur les tracés de la famille.
    pub fn colorie(&mut self, i: Id, l: &[crate::couleurs::Couleur], bord: bool, fond: bool) {
        let mut f = if l.len() > 1 { self.monde.traces(i) } else { self.monde.famille(i) };
        // Un tracé encore vide garde ses teintes pour les points qui viendront.
        if f.is_empty() { f.push(i); }
        for j in &f { if matches!(self.monde.o(*j).donnees, Donnees::Nuage(_)) { self.teinte_nuage(*j, Vec::new()); } }
        let n = f.len();
        if l.len() > 1 && n == 1 {
            // Un tracé seul porte toutes les teintes, d'un bout à l'autre.
            self.monde.m(f[0]).style.nuancie(l, bord, fond);
            return;
        }
        for (k, j) in f.into_iter().enumerate() {
            let c = degrade(l, if n > 1 { k as f64 / (n - 1) as f64 } else { 0.0 });
            let s = &mut self.monde.m(j).style;
            if s.degrade.is_some() { s.nuancie(&[c], bord, fond); continue; }
            if bord { s.trait_ = c; }
            if fond { s.fond = c; }
        }
    }
    /// Opacité du fond : une valeur, ou deux pour un fond qui s'efface d'un bout à l'autre.
    pub fn opacite_fond(&mut self, i: Id, v: &Valeur) -> Res<()> {
        let (x, l) = self.opacites(v)?;
        self.monde.styles(i, |s| { s.opacite_fond = x; if let Some(p) = l { s.nuance().part = p; } else if let Some(d) = &mut s.degrade { d.part = [1.0; 2]; } });
        Ok(())
    }
    pub fn opacite_trait(&mut self, i: Id, v: &Valeur) -> Res<()> {
        let (x, l) = self.opacites(v)?;
        self.monde.styles(i, |s| { s.opacite = x; if let Some(p) = l { s.nuance().part_trait = p; } else if let Some(d) = &mut s.degrade { d.part_trait = [1.0; 2]; } });
        Ok(())
    }
    /// Une opacité, ou une liste : la plus forte, et la part qui en reste à chaque bout.
    fn opacites(&mut self, v: &Valeur) -> Res<(f64, Option<[f64; 2]>)> {
        let l = match v { Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Tableau(_) => self.elements(v)?.iter().map(|x| self.nombre(x)).collect::<Res<Vec<_>>>()?, v => vec![self.nombre(v)?] };
        let [a, b] = [l.first(), l.last()].map(|x| x.copied().unwrap_or(1.0).clamp(0.0, 1.0));
        let x = a.max(b);
        Ok((x, (l.len() > 1 && x > 0.0).then(|| [a / x, b / x])))
    }
    /// Direction d'un dégradé, du premier bout vers le second.
    pub fn sens_degrade(&mut self, i: Id, d: P3) { self.monde.styles(i, |s| if let Some(x) = &mut s.degrade { x.sens = [d[0], d[1]]; }); }
    /// Halo autour d'un objet. Sur papier blanc, il reste discret.
    pub fn eclaire(&mut self, i: Id, largeur: f64, force: f64) {
        let k = if self.theme == crate::couleurs::Theme::Clair { 0.35 } else { 1.0 };
        self.monde.styles(i, |s| s.lueur = [largeur.max(0.0), force.clamp(0.0, 1.0) * k]);
    }
    pub fn arg_nombre(&self, a: &mut Args, nom: &str, defaut: f64) -> Res<f64> { match a.nomme(nom) { Some(Valeur::Rien) | None => Ok(defaut), Some(v) => self.nombre(&v) } }
    pub fn place_nombre(&self, a: &mut Args, nom: &str, defaut: f64) -> Res<f64> { match a.prend(nom) { Some(Valeur::Rien) | None => Ok(defaut), Some(v) => self.nombre(&v) } }
    pub fn arg_point(&self, a: &mut Args, nom: &str, defaut: P3) -> Res<P3> { match a.nomme(nom) { Some(Valeur::Rien) | None => Ok(defaut), Some(v) => self.point(&v) } }
    pub fn place_point(&self, a: &mut Args, nom: &str, defaut: P3) -> Res<P3> { match a.prend(nom) { Some(Valeur::Rien) | None => Ok(defaut), Some(v) => self.point(&v) } }
    pub fn arg_vrai(&self, a: &mut Args, nom: &str, defaut: bool) -> bool { a.nomme(nom).map_or(defaut, |v| v.vrai()) }
    pub fn arg_objet(&self, a: &mut Args, nom: &str) -> Res<Id> { match a.prend(nom) { Some(v) => self.objet(&v), None => self.faute("Il manque un objet dans cet appel.") } }
    /// Tous les objets donnés en place, listes comprises.
    pub fn objets(&mut self, a: &mut Args) -> Res<Vec<Id>> {
        let mut r = Vec::new();
        for v in std::mem::take(&mut a.p) { match v { Valeur::Objet(i) => r.push(i), Valeur::Liste(_) | Valeur::Tuple(_) => for x in self.elements(&v)? { r.push(self.objet(&x)?); }, v => r.push(self.objet(&v)?) } }
        Ok(r)
    }
    /// Extrémité donnée par un point, ou par un objet dont on prend le bord.
    fn bout(&self, v: &Valeur, vers: P3) -> Res<P3> {
        if let Valeur::Objet(i) = v {
            let mut m = (f64::NEG_INFINITY, self.monde.centre(*i));
            let c = m.1;
            for j in self.monde.famille(*i) { for p in self.monde.o(j).points.chunks_exact(4).flat_map(|c| [c[0], c[3]]) { let s = geo::scalaire(moins(p, c), vers); if s > m.0 + 1e-9 { m = (s, p); } } }
            return Ok(m.1);
        }
        self.point(v)
    }
    fn bouts(&self, a: &mut Args) -> Res<(P3, P3)> {
        let (s, e) = (a.prend("start"), a.prend("end"));
        let (s, e) = (s.unwrap_or_else(|| crate::langage::valeurs::vecteur(GAUCHE)), e.unwrap_or_else(|| crate::langage::valeurs::vecteur(DROITE)));
        let d = moins(self.point(&e)?, self.point(&s)?);
        Ok((self.bout(&s, d)?, self.bout(&e, fois(d, -1.0))?))
    }
    /// Segment ou flèche de `p` à `q`, marges déjà retirées.
    fn segment(&mut self, classe: &'static str, p: P3, q: P3, arc: f64) -> Id {
        let l = if arc == 0.0 { geo::segment(p, q).to_vec() } else { arc_entre(p, q, arc) };
        let mut o = self.vierge(classe, l);
        o.donnees = Donnees::Segment { tampon: 0.0 };
        self.monde.ajoute(o)
    }
    /// Pose une pointe au bout (ou au début) d'un tracé et raccourcit le fût jusqu'à sa base.
    pub fn met_pointe(&mut self, i: Id, l: f64, debut: bool) { self.met_pointe_de(i, l, debut, "") }
    /// Forme demandée par « tip_shape », ou la pointe ordinaire.
    pub fn forme_pointe(&self, a: &mut Args) -> Res<Rc<str>> {
        match a.nomme("tip_shape") { Some(Valeur::Interne(n)) if super::catalogue::POINTES.contains(&&*n) => Ok(n), Some(Valeur::Rien) | None => Ok("".into()), Some(_) => self.faute(format!("« tip_shape » attend une de ces pointes : {}.", super::catalogue::POINTES.join(", "))) }
    }
    pub fn met_pointe_de(&mut self, i: Id, l: f64, debut: bool, forme: &str) {
        let p = self.monde.o(i).points.clone();
        let total = geo::longueur(&p);
        if total < 1e-9 { return; }
        let l = l.min(total);
        let (bout, sens) = if debut { let (a, d) = geo::point_a(&p, 0.0).unwrap(); (a, fois(d, -1.0)) } else { geo::point_a(&p, 1.0).unwrap() };
        let base = geo::point_a(&p, if debut { l / total } else { 1.0 - l / total }).map_or(bout, |x| x.0);
        let sens = if geo::distance(base, bout) > 1e-9 { unitaire(moins(bout, base)) } else { sens };
        let coupe = 0.9 * l / total;
        self.monde.m(i).points = Rc::new(if debut { geo::portion(&p, coupe, 1.0) } else { geo::portion(&p, 0.0, 1.0 - coupe) });
        let (trace, pleine) = pointe_de(forme, bout, sens, l);
        let mut t = self.vierge("ArrowTip", trace);
        t.style = self.monde.o(i).style;
        t.style.fond = t.style.trait_;
        t.style.opacite_fond = if pleine { t.style.opacite } else { 0.0 };
        t.style.epaisseur = if pleine { 0.0 } else { 3.0 };
        if !forme.is_empty() { t.tex = Some(forme.into()); }
        t.z = self.monde.o(i).z;
        let t = self.monde.ajoute(t);
        self.monde.m(i).enfants.push(t);
    }
    pub fn fleche(&mut self, classe: &'static str, p: P3, q: P3, a: &mut Args) -> Res<Id> {
        let marge = self.arg_nombre(a, "buff", if classe == "Vector" { 0.0 } else { 0.25 })?;
        let arc = self.arg_nombre(a, "path_arc", 0.0)?;
        let rapport = self.arg_nombre(a, "max_tip_length_to_length_ratio", 0.25)?;
        let gros = self.arg_nombre(a, "max_stroke_width_to_length_ratio", 5.0)?;
        let taille = self.arg_nombre(a, "tip_length", 0.35)?;
        let forme = self.forme_pointe(a)?;
        let i = self.segment(classe, p, q, arc);
        self.monde.m(i).style.epaisseur = 6.0;
        self.habille(i, a)?;
        self.raccourcit(i, marge);
        let l = geo::longueur(&self.monde.o(i).points.clone());
        let e = self.monde.o(i).style.epaisseur.min(gros * l);
        self.monde.m(i).style.epaisseur = e;
        self.monde.m(i).donnees = Donnees::Segment { tampon: marge };
        self.met_pointe_de(i, taille.min(rapport * l), false, &forme);
        if classe.contains("Double") { self.met_pointe_de(i, taille.min(rapport * l), true, &forme); }
        Ok(i)
    }
    fn raccourcit(&mut self, i: Id, marge: f64) {
        let p = self.monde.o(i).points.clone();
        let l = geo::longueur(&p);
        if marge > 0.0 && l > 2.0 * marge { self.monde.m(i).points = Rc::new(geo::portion(&p, marge / l, 1.0 - marge / l)); }
    }
    /// Début et fin d'un tracé, pointes comprises.
    pub fn extremites(&self, i: Id) -> (P3, P3) {
        let o = self.monde.o(i);
        let (mut a, mut b) = match (o.points.first(), o.points.last()) { (Some(a), Some(b)) => (*a, *b), _ => match o.enfants.first().zip(o.enfants.last()) { Some((x, y)) => (self.extremites(*x).0, self.extremites(*y).1), None => (O, O) } };
        for e in &o.enfants { let t = self.monde.o(*e); if t.classe == "ArrowTip" && let Some(p) = t.points.first() { if geo::distance(*p, b) <= geo::distance(*p, a) { b = *p; } else { a = *p; } } }
        (a, b)
    }

    pub fn formes(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let i = match n {
            "Dot" | "SmallDot" | "AnnotationDot" | "Dot3D" | "LabeledDot" => {
                let etiquette = if n == "LabeledDot" { let v = a.prend("label").unwrap_or(Valeur::Rien); Some(match v { Valeur::Objet(i) => i, v => { let s = self.chaine(&v)?; self.formule(&[s], 48.0, false)? } }) } else { None };
                let p = self.place_point(a, "point", O)?;
                let r = match etiquette { Some(e) => 0.1 + self.monde.taille(e)[0].hypot(self.monde.taille(e)[1]) / 2.0, None => 0.08 };
                let r = self.place_nombre(a, "radius", if n == "SmallDot" { 0.04 } else if n == "AnnotationDot" { 0.104 } else { r })?;
                let mut o = self.vierge("Dot", geo::arc(p, r, 0.0, TAU));
                o.style.opacite_fond = 1.0;
                o.style.epaisseur = 0.0;
                if n == "AnnotationDot" { o.style.epaisseur = 5.0; o.style.trait_ = self.encre(); o.style.fond = self.teinte("BLUE"); }
                if n == "Dot3D" { o.fixe = Fixe::Orientation; }
                let i = self.monde.ajoute(o);
                self.habille(i, a)?;
                if let Some(e) = etiquette { self.monde.va(e, p); let c = self.teinte("BLACK"); self.colorie(e, &[c], true, true); self.monde.m(i).enfants.push(e); }
                i
            }
            // Point lumineux de ManimGL : un cœur vif, un halo jusqu'à `radius`.
            "GlowDot" => {
                let p = match a.prend("center") { Some(v) => self.point(&v)?, None => self.arg_point(a, "point", O)? };
                let (r, f) = (self.place_nombre(a, "radius", 0.2)?, self.arg_nombre(a, "glow_factor", 2.0)?);
                let mut o = self.vierge("Dot", geo::arc(p, 0.3 * r, 0.0, TAU));
                let c = self.teinte("YELLOW");
                (o.style.fond, o.style.trait_, o.style.opacite_fond, o.style.epaisseur) = (c, c, 1.0, 0.0);
                let i = self.monde.ajoute(o);
                self.eclaire(i, 1.4 * r, (0.45 * f).min(1.0));
                self.habille(i, a)?;
                i
            }
            "Circle" => { let r = self.place_nombre(a, "radius", 1.0)?; let c = self.arg_point(a, "arc_center", O)?; let i = self.trace("Circle", geo::arc(c, r, 0.0, TAU), &mut Args::default())?; let k = self.teinte("RED"); self.colorie(i, &[k], true, true); self.habille(i, a)?; i }
            "Ellipse" => { let (w, h) = (self.place_nombre(a, "width", 2.0)?, self.place_nombre(a, "height", 1.0)?); let i = self.trace("Ellipse", geo::arc(O, 1.0, 0.0, TAU), a)?; self.monde.echelle(i, [w / 2.0, h / 2.0, 1.0], O); i }
            "Arc" => { let (r, d, t) = (self.place_nombre(a, "radius", 1.0)?, self.place_nombre(a, "start_angle", 0.0)?, self.place_nombre(a, "angle", TAU / 4.0)?); let c = self.arg_point(a, "arc_center", O)?; self.trace("Arc", geo::arc(c, r, d, t), a)? }
            "ArcBetweenPoints" | "CurvedArrow" | "CurvedDoubleArrow" => {
                let (p, q) = (self.place_point(a, if n == "ArcBetweenPoints" { "start" } else { "start_point" }, GAUCHE)?, self.place_point(a, if n == "ArcBetweenPoints" { "end" } else { "end_point" }, DROITE)?);
                let angle = self.place_nombre(a, "angle", TAU / 4.0)?;
                let t = match a.prend("radius") {
                    Some(Valeur::Rien) | None => angle,
                    Some(v) => self.angle_rayon(p, q, self.nombre(&v)?)?,
                };
                let taille = self.arg_nombre(a, "tip_length", 0.35)?;
                let i = self.trace(if n == "ArcBetweenPoints" { "ArcBetweenPoints" } else { "CurvedArrow" }, arc_entre(p, q, t), a)?;
                if n != "ArcBetweenPoints" { let l = geo::longueur(&self.monde.o(i).points.clone()); self.met_pointe(i, taille.min(0.35 * l), false); if n == "CurvedDoubleArrow" { self.met_pointe(i, taille.min(0.35 * l), true); } }
                i
            }
            "TangentialArc" => {
                let (l1, l2, r) = (self.arg_objet(a, "line1")?, self.arg_objet(a, "line2")?, self.place_nombre(a, "radius", 0.5)?);
                let ((p, q), (s, t)) = (self.extremites(l1), self.extremites(l2));
                let c = self.croisement(p, q, s, t)?;
                let (u, v) = (unitaire(moins(if geo::distance(q, c) > geo::distance(p, c) { q } else { p }, c)), unitaire(moins(if geo::distance(t, c) > geo::distance(s, c) { t } else { s }, c)));
                let demi = geo::scalaire(u, v).clamp(-1.0, 1.0).acos() / 2.0;
                let centre = plus(c, fois(unitaire(plus(u, v)), r / demi.sin().max(1e-6)));
                let (x, y) = (plus(c, fois(u, r / demi.tan())), plus(c, fois(v, r / demi.tan())));
                let (d, f) = (geo::angle_de(moins(x, centre)), geo::angle_de(moins(y, centre)));
                self.trace("Arc", geo::arc(centre, r, d, tour_court(f - d)), a)?
            }
            "Annulus" | "AnnularSector" | "Sector" => {
                let (r0, r1) = if n == "Sector" { let r = self.place_nombre(a, "radius", 1.0)?; (self.arg_nombre(a, "inner_radius", 0.0)?, self.arg_nombre(a, "outer_radius", r)?) } else { (self.place_nombre(a, "inner_radius", 1.0)?, self.place_nombre(a, "outer_radius", 2.0)?) };
                let c = self.arg_point(a, "arc_center", O)?;
                let l = if n == "Annulus" { let mut l = geo::arc(c, r1, 0.0, TAU); l.extend(geo::arc(c, r0, 0.0, -TAU)); l } else {
                    let (t, d) = (self.arg_nombre(a, "angle", TAU / 4.0)?, self.arg_nombre(a, "start_angle", 0.0)?);
                    let mut l = geo::arc(c, r1, d, t);
                    let fin = l[l.len() - 1];
                    let retour = if r0 > 1e-9 { geo::arc(c, r0, d + t, -t) } else { vec![c; 4] };
                    l.extend(geo::segment(fin, retour[0]));
                    if r0 > 1e-9 { l.extend(&retour); }
                    let (x, y) = (l[l.len() - 1], l[0]);
                    l.extend(geo::segment(x, y));
                    l
                };
                let i = self.trace("Annulus", l, &mut Args::default())?;
                self.monde.styles(i, |s| { s.epaisseur = 0.0; s.opacite_fond = 1.0; });
                for (k, r) in [("inner_radius", r0), ("outer_radius", r1)] { self.pose_attribut_de(i, k, Valeur::Reel(r)); }
                self.habille(i, a)?;
                i
            }
            "CubicBezier" => { let p = (0..4).map(|k| self.place_point(a, ["start_anchor", "start_handle", "end_handle", "end_anchor"][k], O)).collect::<Res<Vec<_>>>()?; self.trace("CubicBezier", p, a)? }
            "Line" | "Line3D" => { let (p, q) = self.bouts(a)?; let (b, t) = (self.arg_nombre(a, "buff", 0.0)?, self.arg_nombre(a, "path_arc", 0.0)?); if let Some(v) = a.nomme("thickness") { let e = self.nombre(&v)?; a.n.push(("stroke_width".into(), Valeur::Reel(e * 100.0))); } let i = self.segment("Line", p, q, t); self.raccourcit(i, b); self.habille(i, a)?; i }
            "LabeledLine" | "LabeledArrow" => {
                let e = a.prend("label").unwrap_or(Valeur::Rien);
                let place = self.arg_nombre(a, "label_position", 0.5)?;
                let (p, q) = self.bouts(a)?;
                let e = match e { Valeur::Objet(i) => i, v => { let s = self.chaine(&v)?; self.formule(&[s], 48.0, false)? } };
                let i = if n == "LabeledArrow" { self.fleche("Arrow", p, q, a)? } else { let i = self.segment("Line", p, q, 0.0); self.habille(i, a)?; i };
                self.monde.va(e, geo::entre(p, q, place));
                let t = self.monde.taille(e);
                let c = self.monde.centre(e);
                let f = self.fond;
                let r = self.trace("Rectangle", rectangle(t[0] + 0.2, t[1] + 0.2), &mut Args::default())?;
                self.monde.va(r, c);
                self.monde.styles(r, |s| { s.fond = f; s.opacite_fond = 1.0; s.epaisseur = 0.0; });
                self.monde.m(i).enfants.extend([r, e]);
                i
            }
            "DashedLine" => {
                let (p, q) = self.bouts(a)?;
                let (d, r, b) = (self.arg_nombre(a, "dash_length", 0.05)?, self.arg_nombre(a, "dashed_ratio", 0.5)?, self.arg_nombre(a, "buff", 0.0)?);
                let i = self.segment("DashedLine", p, q, 0.0);
                self.raccourcit(i, b);
                self.habille(i, a)?;
                let l = geo::longueur(&self.monde.o(i).points.clone());
                self.pointille(i, (l / d.max(0.005) * r).ceil().max(2.0) as usize, r);
                i
            }
            "DashedVMobject" => {
                let o = self.arg_objet(a, "vmobject")?;
                let (k, r) = (self.arg_nombre(a, "num_dashes", 15.0)?, self.arg_nombre(a, "dashed_ratio", 0.5)?);
                self.arg_vrai(a, "equal_lengths", true);
                let i = self.monde.copie(o);
                for j in self.monde.traces(i) { self.pointille(j, k as usize, r); }
                self.habille(i, a)?;
                i
            }
            "TangentLine" => {
                let (o, t, l) = (self.arg_objet(a, "vmob")?, self.place_nombre(a, "alpha", 0.5)?, self.arg_nombre(a, "length", 1.0)?);
                a.nomme("d_alpha");
                let Some((p, d)) = self.sur(o, t) else { return self.faute("Cet objet n'a pas de tracé.") };
                let i = self.segment("Line", moins(p, fois(d, l / 2.0)), plus(p, fois(d, l / 2.0)), 0.0);
                self.habille(i, a)?;
                i
            }
            "Arrow" | "DoubleArrow" | "Arrow3D" => { let (p, q) = self.bouts(a)?; for k in ["thickness", "height", "base_radius"] { a.nomme(k); } if n == "Arrow3D" { a.n.push(("buff".into(), Valeur::Ent(0))); } self.fleche(if n == "DoubleArrow" { "DoubleArrow" } else { "Arrow" }, p, q, a)? }
            "Vector" => { let d = self.place_point(a, "direction", DROITE)?; self.fleche("Vector", O, d, a)? }
            "Elbow" => { let (w, t) = (self.arg_nombre(a, "width", 0.2)?, self.arg_nombre(a, "angle", 0.0)?); let i = self.trace("Elbow", brisee(&[fois(HAUT, w), [w, w, 0.0], fois(DROITE, w)], false), a)?; self.monde.tourne(i, t, DEVANT, O); i }
            "RightAngle" | "Angle" => self.angle(n == "RightAngle", a)?,
            "Square" => { let c = self.place_nombre(a, "side_length", 2.0)?; self.trace("Square", rectangle(c, c), a)? }
            "Rectangle" | "RoundedRectangle" | "ScreenRectangle" | "FullScreenRectangle" => {
                let (w, h) = match n { "ScreenRectangle" => { let h = self.arg_nombre(a, "height", 4.0)?; (h * 16.0 / 9.0, h) } "FullScreenRectangle" => (self.cadre[0], self.cadre[1]), _ => { a.nomme("grid_xstep"); (4.0, 2.0) } };
                let r = self.arg_nombre(a, "corner_radius", if n == "RoundedRectangle" { 0.5 } else { 0.0 })?;
                // Rectangle(color, height, width) : seuls les noms sont sûrs ; en place, l'ordre de Manim est respecté.
                if let Some(Valeur::Couleur(_)) = a.p.first() { let c = a.p.remove(0); a.n.push(("color".into(), c)); }
                let (h, w) = (self.place_nombre(a, "height", h)?, self.place_nombre(a, "width", w)?);
                self.trace("Rectangle", arrondi(w, h, r), a)?
            }
            "Triangle" | "RegularPolygon" | "RegularPolygram" => {
                let k = if n == "Triangle" { 3 } else { let v = a.prend(if n == "RegularPolygon" { "n" } else { "num_vertices" }).unwrap_or(Valeur::Ent(6)); self.compte(&v, 400)?.max(3) };
                let (saut, r) = (self.arg_nombre(a, "density", if n == "RegularPolygram" { 2.0 } else { 1.0 })?, self.arg_nombre(a, "radius", 1.0)?);
                let d = self.arg_nombre(a, "start_angle", if k % 2 == 1 { TAU / 4.0 } else { 0.0 })?;
                let i = self.trace("RegularPolygon", polygone(k, r, d, saut.max(1.0) as usize), &mut Args::default())?;
                let c = self.teinte("BLUE");
                self.colorie(i, &[c], true, true);
                self.habille(i, a)?;
                i
            }
            "Star" => {
                let v = a.prend("n").unwrap_or(Valeur::Ent(5));
                let k = self.compte(&v, 200)?.max(3);
                let (r, s, d) = (self.arg_nombre(a, "outer_radius", 1.0)?, self.arg_nombre(a, "density", 2.0)?, self.arg_nombre(a, "start_angle", TAU / 4.0)?);
                let r0 = self.arg_nombre(a, "inner_radius", r * (PI * s / k as f64).cos() / (PI * (s - 1.0) / k as f64).cos())?;
                let p: Vec<P3> = (0..2 * k).map(|i| { let t = d + PI * i as f64 / k as f64; let r = if i % 2 == 0 { r } else { r0 }; [r * t.cos(), r * t.sin(), 0.0] }).collect();
                self.trace("Star", brisee(&p, true), a)?
            }
            "Polygon" | "Polygram" | "ConvexHull" => {
                let mut l = Vec::new();
                let places = std::mem::take(&mut a.p);
                if n == "Polygram" { for g in &places { let e = self.elements(g)?; let p = e.iter().map(|v| self.point(v)).collect::<Res<Vec<_>>>()?; l.extend(brisee(&p, true)); } } else {
                    let mut p = places.iter().map(|v| self.point(v)).collect::<Res<Vec<_>>>()?;
                    if n == "ConvexHull" { p = enveloppe(p); }
                    if p.len() < 3 { return self.faute("Un polygone demande au moins trois points."); }
                    l = brisee(&p, true);
                }
                let i = self.trace("Polygon", l, &mut Args::default())?;
                let c = self.teinte("BLUE");
                self.colorie(i, &[c], true, true);
                self.habille(i, a)?;
                i
            }
            "ArcPolygon" => {
                let p = std::mem::take(&mut a.p).iter().map(|v| self.point(v)).collect::<Res<Vec<_>>>()?;
                if p.len() < 2 { return self.faute("ArcPolygon attend au moins deux points."); }
                // « arc_config » : les réglages de tous les côtés, ou une liste, un par côté.
                let mut cotes = match a.nomme("arc_config") { None | Some(Valeur::Rien) => Vec::new(), Some(v @ Valeur::Dict(_)) => vec![self.reglages(Some(v))?], Some(v) => self.elements(&v)?.into_iter().map(|v| self.reglages(Some(v))).collect::<Res<Vec<_>>>()? };
                let t = self.arg_nombre(a, "angle", PI / 4.0)?;
                // ArcPolygon conserve l'angle demandé quand le rayon est nul.
                let r = self.arg_nombre(a, "radius", 0.0)?;
                let mut l = Vec::new();
                let nb = cotes.len();
                let mut regles = Vec::new();
                for c in &mut cotes { let u = self.arg_nombre(c, "angle", t)?; regles.push((u, self.arg_nombre(c, "radius", if c.n.iter().any(|x| &*x.0 == "angle") { 0.0 } else { r })?)); }
                if let Some(c) = cotes.into_iter().next() { for (k, v) in c.n { if !a.n.iter().any(|x| x.0 == k) { a.n.push((k, v)); } } }
                for (k, (&x, &y)) in p.iter().zip(p.iter().cycle().skip(1)).enumerate() {
                    let (t, r) = if nb > 0 { regles[k % nb] } else { (t, r) };
                    let angle = if r == 0.0 { t } else { self.angle_rayon(x, y, r)? };
                    l.extend(arc_entre(x, y, angle));
                }
                self.trace("ArcPolygon", l, a)?
            }
            "Union" | "Intersection" | "Difference" | "Exclusion" => {
                use crate::scene::ensembles::{self as ens, Operation};
                let l = self.objets(a)?;
                if l.len() < 2 || (l.len() > 2 && matches!(n, "Difference" | "Exclusion")) { return self.faute(format!("{n} attend {} formes fermées.", if matches!(n, "Difference" | "Exclusion") { "deux" } else { "au moins deux" })); }
                // Un groupe ou un texte compte pour tout ce qu'il couvre.
                let mut formes = Vec::new();
                for i in l {
                    let t: Vec<Rc<Vec<P3>>> = self.monde.traces(i).into_iter().map(|j| self.monde.o(j).points.clone()).collect();
                    if t.iter().map(|p| p.len()).sum::<usize>() > 12_000 { return self.faute(format!("{n} : cette forme a trop de détails.")); }
                    let mut t = t.into_iter();
                    let Some(p) = t.next() else { return self.faute(format!("{n} attend des formes fermées.")) };
                    formes.push(t.fold((*p).clone(), |x, y| ens::combine(&x, &y, Operation::Reunion)));
                }
                let mut f = formes.into_iter();
                let p = f.next().unwrap_or_default();
                let q = f.fold(p, |x, y| match n { "Union" => ens::combine(&x, &y, Operation::Reunion), "Intersection" => ens::combine(&x, &y, Operation::Intersection), "Difference" => ens::combine(&x, &y, Operation::Difference), _ => ens::exclusion(&x, &y) });
                self.trace("Union", ens::simplifie(&q), a)?
            }
            "Cutout" => {
                let l = self.objets(a)?;
                let Some((p, trous)) = l.split_first() else { return self.faute("Cutout attend une forme et ce qu'on lui retire.") };
                let mut q = (*self.monde.o(*p).points).clone();
                let sens = |l: &[P3]| l.chunks_exact(4).map(|c| c[0][0] * c[3][1] - c[3][0] * c[0][1]).sum::<f64>();
                let s = sens(&q);
                for t in trous { let mut r = (*self.monde.o(*t).points).clone(); if sens(&r) * s > 0.0 { r.reverse(); } q.extend(r); }
                self.trace("Cutout", q, a)?
            }
            "Cross" => {
                let o = match a.prend("mobject") { Some(v) if !matches!(v, Valeur::Rien) => Some(self.objet(&v)?), _ => None };
                let k = self.arg_nombre(a, "scale_factor", 1.0)?;
                let mut l = geo::segment([-1.0, 1.0, 0.0], [1.0, -1.0, 0.0]).to_vec();
                l.extend(geo::segment([1.0, 1.0, 0.0], [-1.0, -1.0, 0.0]));
                let i = self.trace("Cross", l, &mut Args::default())?;
                let c = self.teinte("RED");
                self.monde.styles(i, |s| { s.trait_ = c; s.epaisseur = 6.0; });
                self.habille(i, a)?;
                if let Some(o) = o { let (t, c) = (self.monde.taille(o), self.monde.centre(o)); self.monde.echelle(i, [k * t[0] / 2.0, k * t[1] / 2.0, 1.0], O); self.monde.va(i, c); }
                i
            }
            "SurroundingRectangle" | "BackgroundRectangle" => {
                let l = self.objets(a)?;
                if l.is_empty() { return self.faute("Il manque l'objet à entourer."); }
                let fond = n == "BackgroundRectangle";
                let m = match a.nomme("buff") { Some(v) => match v.nombres() { Some(l) if l.len() == 2 => [l[0], l[1]], _ => { let x = self.nombre(&v)?; [x, x] } }, None => if fond { [0.0; 2] } else { [0.1; 2] } };
                let r = self.arg_nombre(a, "corner_radius", 0.0)?;
                let (mut p, mut q) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
                for i in l { if let Some((a, b)) = self.monde.boite(i) { for k in 0..3 { p[k] = p[k].min(a[k]); q[k] = q[k].max(b[k]); } } }
                if !p[0].is_finite() { return self.faute("L'objet à entourer est vide."); }
                let i = self.trace("SurroundingRectangle", arrondi(q[0] - p[0] + 2.0 * m[0], q[1] - p[1] + 2.0 * m[1], r), &mut Args::default())?;
                self.monde.deplace(i, geo::entre(p, q, 0.5));
                let c = if fond { self.fond } else { self.teinte("YELLOW") };
                self.monde.styles(i, |s| { s.trait_ = c; s.fond = c; if fond { s.epaisseur = 0.0; s.opacite = 0.0; s.opacite_fond = 0.75; } });
                self.habille(i, a)?;
                i
            }
            "Underline" => { let o = self.arg_objet(a, "mobject")?; let b = self.arg_nombre(a, "buff", 0.1)?; let (p, q) = (self.monde.critique(o, [-1.0, -1.0, 0.0]), self.monde.critique(o, [1.0, -1.0, 0.0])); let i = self.segment("Line", plus(p, fois(BAS, b)), plus(q, fois(BAS, b)), 0.0); self.habille(i, a)?; i }
            "Brace" | "BraceBetweenPoints" | "BraceLabel" | "BraceText" | "ArcBrace" => self.accolade_de(n, a)?,
            "VMobject" | "Mobject" | "ThreeDVMobject" => self.trace("VMobject", Vec::new(), a)?,
            "VectorizedPoint" | "Point" => { let p = self.place_point(a, "location", O)?; let i = self.trace("VectorizedPoint", vec![p; 4], a)?; self.monde.styles(i, |s| { s.epaisseur = 0.0; s.opacite = 0.0; }); i }
            "VGroup" | "Group" => { let l = self.objets(a)?; let i = self.groupe(l); self.habille(i, a)?; i }
            "VDict" => {
                let v = a.prend("mapping_or_iterable").unwrap_or(Valeur::Rien);
                let paires: Vec<(Valeur, Valeur)> = match &v { Valeur::Dict(d) => d.borrow().paires(), v => { let l = self.elements(v)?; let mut r = Vec::new(); for x in l { let e = self.elements(&x)?; if e.len() == 2 { r.push((e[0].clone(), e[1].clone())); } } r } };
                self.arg_vrai(a, "show_keys", false);
                let l = paires.iter().map(|x| self.objet(&x.1)).collect::<Res<Vec<_>>>()?;
                let i = self.groupe(l);
                self.monde.m(i).attributs.push(("submob_dict".into(), crate::langage::valeurs::dico(paires)));
                i
            }
            "CurvesAsSubmobjects" => { let o = self.arg_objet(a, "vmobject")?; let (p, s) = (self.monde.o(o).points.clone(), self.monde.o(o).style); let l = p.chunks_exact(4).map(|c| { let mut x = self.vierge("VMobject", c.to_vec()); x.style = s; self.monde.ajoute(x) }).collect(); self.groupe(l) }
            "TracedPath" => {
                let f = a.prend("traced_point_func").unwrap_or(Valeur::Rien);
                let d = self.arg_nombre(a, "dissipating_time", 0.0)?;
                let i = self.trace("TracedPath", Vec::new(), &mut Args::default())?;
                self.monde.styles(i, |s| s.epaisseur = 2.0);
                self.habille(i, a)?;
                self.monde.m(i).valeur = d;
                self.monde.m(i).suiveurs.push((Valeur::Methode(Rc::new((f, "__trace".into()))), true));
                i
            }
            "ValueTracker" | "ComplexValueTracker" => { let v = a.prend("value").unwrap_or(Valeur::Ent(0)); let mut o = self.vierge("ValueTracker", Vec::new()); if let Valeur::Complexe(x, y) = v { o.points = Rc::new(vec![[x, y, 0.0]]); } else { o.valeur = self.nombre(&v)?; if n == "ComplexValueTracker" { o.points = Rc::new(vec![[o.valeur, 0.0, 0.0]]); } } self.monde.ajoute(o) }
            _ => return Ok(None),
        };
        Ok(Some(Valeur::Objet(i)))
    }

    pub fn pointille(&mut self, i: Id, n: usize, part: f64) {
        let p = self.monde.o(i).points.clone();
        let mut s = self.monde.o(i).style;
        // Un bout rond mangerait le jour entre deux tirets.
        if s.bouts == crate::scene::objet::Bout::Auto { s.bouts = crate::scene::objet::Bout::Plat; }
        let z = self.monde.o(i).z;
        let l: Vec<Id> = geo::sous_chemins(&p).into_iter().flat_map(|r| tirets(&p[r], n, part)).map(|d| { let mut o = self.vierge("Line", d); o.style = s; o.z = z; self.monde.ajoute(o) }).collect();
        let o = self.monde.m(i);
        o.points = Rc::default();
        o.enfants = l;
    }
    /// Point à la part `t` d'un objet, groupes compris.
    pub fn sur(&self, i: Id, t: f64) -> Option<(P3, P3)> {
        let l: Vec<P3> = self.monde.traces(i).into_iter().flat_map(|j| (*self.monde.o(j).points).clone()).collect();
        geo::point_a(&l, t)
    }
    pub fn croisement(&self, p: P3, q: P3, s: P3, t: P3) -> Res<P3> {
        let (u, v) = (moins(q, p), moins(t, s));
        let d = u[0] * v[1] - u[1] * v[0];
        if d.abs() < 1e-12 { return self.faute("Ces deux droites sont parallèles."); }
        let w = moins(s, p);
        Ok(plus(p, fois(u, (w[0] * v[1] - w[1] * v[0]) / d)))
    }
    fn angle(&mut self, droit: bool, a: &mut Args) -> Res<Id> {
        let (l1, l2) = (self.arg_objet(a, "line1")?, self.arg_objet(a, "line2")?);
        let ((p, q), (s, t)) = (self.extremites(l1), self.extremites(l2));
        let c = if geo::distance(p, s) < 1e-6 { p } else { self.croisement(p, q, s, t)? };
        let quart = a.nomme("quadrant").and_then(|v| v.nombres()).unwrap_or(vec![1.0, 1.0]);
        let autre = self.arg_vrai(a, "other_angle", false);
        let coude = self.arg_vrai(a, "elbow", droit);
        let point = self.arg_vrai(a, "dot", false);
        let (rp, dp, cp) = (self.arg_nombre(a, "dot_radius", 0.0)?, self.arg_nombre(a, "dot_distance", 0.55)?, a.nomme("dot_color"));
        let (u, v) = (fois(unitaire(moins(q, p)), quart[0]), fois(unitaire(moins(t, s)), quart[1]));
        let defaut = 0.4 * geo::distance(p, q).min(geo::distance(s, t)).min(1.0);
        let r = match (a.nomme("length"), a.nomme("radius")) { (Some(v), _) | (_, Some(v)) if !matches!(v, Valeur::Rien) => self.nombre(&v)?, _ => if droit { 0.2 } else { defaut } };
        if coude { let (x, y) = (plus(c, fois(u, r)), plus(c, fois(v, r))); let m = plus(x, fois(v, r)); return self.trace("Angle", brisee(&[x, m, y], false), a); }
        let (d, f) = (geo::angle_de(u), geo::angle_de(v));
        let mut t = (f - d).rem_euclid(TAU);
        if autre { t -= TAU; }
        let i = self.trace("Angle", geo::arc(c, r, d, t), a)?;
        self.monde.m(i).valeur = t;
        if point {
            let m = d + t / 2.0;
            let mut o = self.vierge("Dot", geo::arc(plus(c, [r * dp * m.cos(), r * dp * m.sin(), 0.0]), if rp > 0.0 { rp } else { r / 10.0 }, 0.0, TAU));
            o.style = self.monde.o(i).style;
            o.style.opacite_fond = 1.0;
            o.style.epaisseur = 0.0;
            if let Some(v) = cp { o.style.fond = self.couleur(&v)?; } else { o.style.fond = o.style.trait_; }
            let e = self.monde.ajoute(o);
            self.monde.m(i).enfants.push(e);
        }
        Ok(i)
    }
    fn accolade_de(&mut self, n: &str, a: &mut Args) -> Res<Id> {
        let (cible, texte) = if n == "BraceBetweenPoints" { (None, None) } else { let o = self.arg_objet(a, "mobject")?; (Some(o), if matches!(n, "BraceLabel" | "BraceText") { a.prend("text") } else { None }) };
        let (p, q) = if cible.is_none() { (self.place_point(a, "point_1", O)?, self.place_point(a, "point_2", O)?) } else { (O, O) };
        let defaut = if cible.is_none() { let d = unitaire(moins(q, p)); [d[1], -d[0], 0.0] } else { BAS };
        let d = unitaire(self.place_point(a, if texte.is_some() { "brace_direction" } else { "direction" }, defaut)?);
        let b = self.arg_nombre(a, "buff", 0.2)?;
        a.nomme("sharpness");
        // On mesure l'objet dans le repère où la direction demandée est le bas.
        let t = -PI / 2.0 - geo::angle_de(d);
        let points: Vec<P3> = match cible { Some(o) => self.monde.famille(o).iter().flat_map(|i| self.monde.o(*i).points.chunks_exact(4).flat_map(|c| [c[0], c[3]]).collect::<Vec<_>>()).collect(), None => vec![p, q] };
        if points.is_empty() { return self.faute("L'objet de cette accolade est vide."); }
        let (mut x0, mut x1, mut y0) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY);
        for p in points { let r = geo::tourne(p, t, DEVANT); x0 = x0.min(r[0]); x1 = x1.max(r[0]); y0 = y0.min(r[1]); }
        let l: Vec<P3> = accolade((x1 - x0).max(0.3), 0.25).into_iter().map(|p| geo::tourne([p[0] + x0, p[1] + y0 - b, 0.0], -t, DEVANT)).collect();
        let i = self.trace("Brace", l, &mut Args::default())?;
        self.monde.styles(i, |s| { s.epaisseur = 0.0; s.opacite_fond = 1.0; });
        let police = self.arg_nombre(a, "font_size", 48.0)?;
        self.habille(i, a)?;
        self.monde.m(i).attributs.push(("_direction".into(), crate::langage::valeurs::vecteur(d)));
        let Some(v) = texte else { return Ok(i) };
        let e = match v { Valeur::Objet(e) => e, v => { let s = self.chaine(&v)?; if n == "BraceText" { self.prose(&s, police, false, false)? } else { self.formule(&[s], police, false)? } } };
        self.au_bout(i, e, 0.1)?;
        let g = self.groupe(vec![i, e]);
        for (k, x) in [("brace", i), ("label", e)] { self.monde.m(g).attributs.push((k.into(), Valeur::Objet(x))); }
        Ok(g)
    }
    /// Place une étiquette à la pointe d'une accolade.
    pub fn au_bout(&mut self, i: Id, e: Id, marge: f64) -> Res<()> {
        let o = self.monde.o(i);
        let pointe = o.points.get(11).copied().unwrap_or(O);
        let bord = geo::entre(o.points[0], o.points[23], 0.5);
        let d = unitaire(moins(pointe, bord));
        let but = plus(pointe, fois(d, marge));
        // Le bord de l'étiquette qui fait face à la pointe, puis son centre sur l'axe.
        let t = self.monde.taille(e);
        let recul = (t[0] * d[0].abs() + t[1] * d[1].abs()) / 2.0;
        self.monde.va(e, plus(but, fois(d, recul)));
        Ok(())
    }
}

pub fn tour_court(t: f64) -> f64 { let t = t.rem_euclid(TAU); if t > PI { t - TAU } else { t } }
pub fn arc_entre(p: P3, q: P3, t: f64) -> Vec<P3> {
    if t.abs() < 1e-9 { return geo::segment(p, q).to_vec(); }
    let d = moins(q, p);
    let r = norme(d) / 2.0 / (t / 2.0).sin();
    let c = plus(geo::entre(p, q, 0.5), fois(unitaire(normale(d)), r * (t / 2.0).cos()));
    let mut l = geo::arc(c, geo::distance(c, p), geo::angle_de(moins(p, c)), t);
    let n = l.len() - 1;
    l[0] = p;
    l[n] = q;
    l
}
fn enveloppe(mut p: Vec<P3>) -> Vec<P3> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let tourne = |a: P3, b: P3, c: P3| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let moitie = |it: &mut dyn Iterator<Item = &P3>| { let mut l: Vec<P3> = Vec::new(); for q in it { while l.len() > 1 && tourne(l[l.len() - 2], l[l.len() - 1], *q) <= 0.0 { l.pop(); } l.push(*q); } l.pop(); l };
    let mut l = moitie(&mut p.iter());
    l.extend(moitie(&mut p.iter().rev()));
    l
}
pub fn degrade(l: &[crate::couleurs::Couleur], t: f64) -> crate::couleurs::Couleur {
    if l.len() < 2 { return l.first().copied().unwrap_or_default(); }
    let x = t.clamp(0.0, 1.0) * (l.len() - 1) as f64;
    let i = (x as usize).min(l.len() - 2);
    crate::couleurs::melange(l[i], l[i + 1], (x - i as f64) as f32)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Film, couleurs::Theme};

    fn contour(expression: &str) -> Res<Film> {
        let scene = format!("from manim import *
class Test(Scene):
    def construct(self):
        A = [0, 4 / np.sqrt(3), 0]
        B = [-2, -2 / np.sqrt(3), 0]
        C = [2, -2 / np.sqrt(3), 0]
        self.add({expression})");
        Film::ouvre(&scene, Theme::Clair)
    }

    #[test]
    fn les_appuis_du_triangle_de_reuleaux_suivent_les_arcs_pendant_le_tour() {
        for expression in [
            "ArcPolygon(A,B,C,radius=4)",
            "ArcPolygon(A,C,B,radius=-4)",
            "ArcPolygon(A,B,C,radius=0,angle=PI/3)",
            "ArcPolygonFromArcs(ArcBetweenPoints(A,B,radius=4),ArcBetweenPoints(B,C,radius=4),ArcBetweenPoints(C,A,radius=4))",
        ] {
            let mut f = contour(expression).unwrap();
            assert!(f.avis().is_empty());
            let monde = &mut f.machine.monde;
            let i = monde.racines[0];
            for pas in 0..720 {
                let [w, h, _] = monde.taille(i);
                // Trois arcs de 60° dessinés par paires de cubiques de 30°.
                assert!((w - 4.0).abs().max((h - 4.0).abs()) < 1.6e-6, "{expression} à {pas}/2° : {w} × {h}");
                monde.tourne(i, TAU / 720.0, DEVANT, O);
            }
        }
    }

    #[test]
    fn le_rayon_est_verifie_sur_chaque_corde() {
        assert!(contour("ArcPolygon(A,B,C,radius=1.99)").is_err());
        assert!(contour("ArcBetweenPoints(A,B,radius=0)").is_err());
        let f = contour("ArcBetweenPoints(A,A,radius=0)").unwrap();
        let m = &f.machine.monde;
        assert_eq!(m.taille(m.racines[0]), O);
    }
}
