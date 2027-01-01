//! Les animations que l'auteur nomme, traduites en gestes. Durées, allures et décalages par défaut sont ceux de Manim.
use super::catalogue::ANIMATIONS;
use super::formes::{DEVANT, HAUT};
use super::methodes::applique3;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::valeurs::{Animateur, Instance, Valeur, liste, tuple, vecteur};
use crate::scene::allures::{self, Allure};
use crate::scene::anime::{Anim, Geste, Paliers, allure_ecriture, cadence_ecriture};
use crate::scene::geometrie::{self as geo, O, P3, fois, moins, plus, unitaire};
use crate::scene::objet::Id;
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

/// Plus longue suite commune : les termes appariés gardent leur ordre, rien ne se croise.
fn communs(a: &[(Id, Rc<str>)], b: &[(Id, Rc<str>)]) -> Vec<(Id, Id)> {
    let (n, m) = (a.len(), b.len());
    if n * m > 250_000 { return Vec::new(); }
    let mut t = vec![0u32; (n + 1) * (m + 1)];
    let w = m + 1;
    for i in (0..n).rev() { for j in (0..m).rev() { t[i * w + j] = if a[i].1 == b[j].1 { t[(i + 1) * w + j + 1] + 1 } else { t[(i + 1) * w + j].max(t[i * w + j + 1]) }; } }
    let (mut i, mut j, mut r) = (0, 0, Vec::new());
    while i < n && j < m { if a[i].1 == b[j].1 { r.push((a[i].0, b[j].0)); i += 1; j += 1; } else if t[(i + 1) * w + j] >= t[i * w + j + 1] { i += 1; } else { j += 1; } }
    r
}

/// Avancement d'une animation dont la vitesse change : `l` donne la vitesse atteinte à chaque part, et la vitesse varie
/// régulièrement entre deux. Rend l'avancement selon le temps, et l'allongement de la durée.
fn allure_a_vitesses(mut l: Vec<(f64, f64)>) -> Option<(Allure, f64)> {
    if l.iter().any(|(p, v)| !(0.0..=1.0).contains(p) || *v < 0.0) { return None; }
    l.sort_by(|x, y| x.0.total_cmp(&y.0));
    if l.first().is_none_or(|x| x.0 > 0.0) { l.insert(0, (0.0, 1.0)); }
    if l.last().is_none_or(|x| x.0 < 1.0) { let v = l.last().map_or(1.0, |x| x.1); l.push((1.0, v)); }
    // Entre deux parts, le temps mis est l'espace divisé par la vitesse moyenne.
    let mut morceaux = Vec::new();
    let mut total = 0.0;
    for w in l.windows(2) {
        let ((p, u), (q, v)) = (w[0], w[1]);
        if q - p < 1e-12 { continue; }
        if u + v <= 0.0 { return None; }
        let t = 2.0 * (q - p) / (u + v);
        morceaux.push((total, t, p, u, v));
        total += t;
    }
    let releve = (0..=1024).map(|i| {
        let t = total * f64::from(i) / 1024.0;
        let k = morceaux.partition_point(|m| m.0 <= t).saturating_sub(1);
        let (d, t1, p, u, v) = morceaux[k];
        let s = (t - d).min(t1);
        (p + u * s + (v - u) * s * s / (2.0 * t1)).clamp(0.0, 1.0)
    }).collect();
    Some((Allure::Releve(Rc::new(releve)), total))
}

/// Méthodes que l'auteur peut réécrire pour dessiner lui-même les images de son animation.
pub const DESSINE: &[&str] = &["interpolate", "interpolate_mobject", "interpolate_submobject"];
const REPRISES: &[&str] = &["interpolate", "interpolate_mobject", "interpolate_submobject", "begin", "finish", "clean_up_from_scene"];
/// Ce qu'une animation de l'auteur reçoit de celle du moteur.
pub const METHODES: &[&str] = &["begin", "finish", "interpolate", "interpolate_mobject", "interpolate_submobject", "clean_up_from_scene", "_setup_scene", "update_mobjects", "get_sub_alpha", "create_starting_mobject", "get_all_mobjects", "get_all_families_zipped", "get_run_time", "set_run_time", "get_rate_func", "set_rate_func", "set_name", "is_remover", "is_introducer", "copy"];

/// Animations écrites par l'auteur : une classe qui descend d'`Animation`, de `Transform`, de `Create`…
impl Machine {
    fn montre_reglages(i: &Rc<Instance>, g: &Anim) { for (n, v) in [("run_time", Valeur::Reel(g.duree)), ("rate_func", Valeur::Allure(Rc::new(g.allure.clone()))), ("lag_ratio", Valeur::Reel(g.lag)), ("remover", Valeur::Bool(g.retire)), ("introducer", Valeur::Bool(g.introduit))] { i.pose(n, v); } }
    /// `super().__init__(…)` : l'animation du moteur est prête, et ses réglages se lisent sur celle de l'auteur.
    pub fn fonde_animation(&mut self, i: &Rc<Instance>, n: &Rc<str>, mut a: Args) -> Res<()> {
        // `create_target` donnera l'arrivée au moment de jouer.
        let sans_cible = i.classe.cherche("create_target").is_some() && a.p.len() < 2 && !a.n.iter().any(|x| &*x.0 == "target_mobject");
        let n: Rc<str> = if sans_cible { "Animation".into() } else { n.clone() };
        if &*n == "Animation" && matches!(a.p.first(), None | Some(Valeur::Rien)) && !a.n.iter().any(|x| &*x.0 == "mobject" && !matches!(x.1, Valeur::Rien)) { a.nomme("mobject"); let o = self.vierge("VMobject", Vec::new()); let o = Valeur::Objet(self.monde.ajoute(o)); if a.p.is_empty() { a.p.push(o); } else { a.p[0] = o; } }
        let Valeur::Anim(g) = self.interne(&n, &mut a)? else { return self.faute(format!("On ne peut pas hériter de {n}.")) };
        self.reste(&n, &a);
        if let Some(o) = g.objet { i.pose("mobject", Valeur::Objet(o)); }
        if let Geste::Transforme { cible, .. } = &g.geste { i.pose("target_mobject", Valeur::Objet(*cible)); }
        if let Geste::Groupe { anims, .. } = &g.geste { i.pose("animations", liste(anims.iter().map(|x| Valeur::Anim(x.clone())).collect())); }
        Self::montre_reglages(i, &g);
        i.pose("__anim", Valeur::Anim(g));
        Ok(())
    }
    fn anime_auteur(&mut self, i: &Rc<Instance>) -> Res<Rc<Anim>> {
        let Some(Valeur::Anim(g)) = i.lit("__anim") else { return self.faute(format!("L'animation {} n'est pas prête : appelez super().__init__(objet) dans son « __init__ ».", i.classe.nom)) };
        let mut g = (*g).clone();
        if let Some(Valeur::Objet(o)) = i.lit("mobject") { g.objet = Some(o); }
        if i.classe.cherche("create_target").is_some() && let Some(v) = self.speciale(&Valeur::Instance(i.clone()), "create_target", Vec::new())? { let c = self.objet(&v)?; i.pose("target_mobject", v); g.geste = Geste::Transforme { cible: c, remplace: false, arc: 0.0, axe: DEVANT }; }
        // L'auteur a pu changer ces réglages après super().__init__.
        let lu = |n: &str| i.lit(n).filter(|v| !matches!(v, Valeur::Rien));
        if let Some(v) = lu("run_time") { g.duree = self.nombre(&v)?; }
        if !(0.0..=600.0).contains(&g.duree) { return self.faute("Une durée entre 0 et 600 secondes est attendue."); }
        if let Some(v) = lu("rate_func") { g.allure = self.allure(&v)?; }
        if let Some(v) = lu("lag_ratio") { g.lag = self.nombre(&v)?; }
        if let Some(v) = lu("remover") { g.retire = v.vrai(); }
        if let Some(v) = lu("introducer") { g.introduit = v.vrai(); }
        if !REPRISES.iter().any(|n| i.classe.cherche(n).is_some()) { return Ok(Rc::new(g)); }
        let mut x = Anim::new(Geste::Attend, g.objet);
        (x.duree, x.allure, x.lag, x.retire, x.introduit) = (g.duree, g.allure.clone(), g.lag, g.retire, g.introduit);
        x.geste = Geste::Auteur(i.clone(), Rc::new(g));
        Ok(Rc::new(x))
    }
    /// Avant la première image : `begin`, ou ce que le moteur ferait à sa place.
    pub fn commence(&mut self, i: &Rc<Instance>) -> Res<()> { if self.speciale(&Valeur::Instance(i.clone()), "begin", Vec::new())?.is_none() { self.methode_animation(i, "begin", Args::default())?; } Ok(()) }
    /// Image à la part `t` : la première des méthodes que l'auteur a écrites, ou l'animation du moteur.
    pub fn interpole(&mut self, i: &Rc<Instance>, t: f64) -> Res<()> {
        let moi = Valeur::Instance(i.clone());
        if self.speciale(&moi, "interpolate", vec![Valeur::Reel(t)])?.is_some() || self.speciale(&moi, "interpolate_mobject", vec![Valeur::Reel(t)])?.is_some() { return Ok(()); }
        self.interpole_parts(i, t)
    }
    /// Familles mises côte à côte : l'objet, son départ, et sa cible s'il en a une.
    fn familles_de(&self, i: &Rc<Instance>) -> Vec<Vec<Valeur>> {
        let l: Vec<Vec<Id>> = ["mobject", "starting_mobject", "target_mobject"].iter().filter_map(|n| if let Some(Valeur::Objet(o)) = i.lit(n) { Some(self.monde.traces(o)) } else { None }).collect();
        let n = l.iter().map(Vec::len).min().unwrap_or(0);
        (0..n).map(|k| l.iter().map(|x| Valeur::Objet(x[k])).collect()).collect()
    }
    fn interpole_parts(&mut self, i: &Rc<Instance>, t: f64) -> Res<()> {
        let Some(base) = self.auteurs.iter().rev().find(|x| Rc::ptr_eq(&x.0, i)).map(|x| x.1.clone()) else { return Ok(()) };
        if i.classe.cherche("interpolate_submobject").is_none() { return self.joue(&base, t); }
        let l = self.familles_de(i);
        let n = l.len();
        for (k, mut p) in l.into_iter().enumerate() { p.push(Valeur::Reel(base.anim.part(t, k, n))); self.speciale(&Valeur::Instance(i.clone()), "interpolate_submobject", p)?; }
        Ok(())
    }
    /// Méthode du moteur, pour une animation de l'auteur.
    pub fn methode_animation(&mut self, i: &Rc<Instance>, n: &str, mut a: Args) -> Res<Valeur> {
        let moi = Valeur::Instance(i.clone());
        let mobile = |m: &Machine| match i.lit("mobject") { Some(Valeur::Objet(o)) => Ok(o), _ => m.faute("Cette animation n'a pas d'objet : donnez-le à super().__init__(objet).") };
        let copie = |m: &mut Machine| -> Res<Id> { let o = mobile(m)?; let c = m.monde.copie(o); for j in m.monde.famille(c) { m.monde.m(j).suiveurs.clear(); } Ok(c) };
        Ok(match n {
            "begin" => { if i.lit("mobject").is_some() { let c = copie(self)?; i.pose("starting_mobject", Valeur::Objet(c)); } Valeur::Rien }
            "create_starting_mobject" => Valeur::Objet(copie(self)?),
            "interpolate" => { let t = self.arg_nombre(&mut a, "alpha", 0.0)?; if self.speciale(&moi, "interpolate_mobject", vec![Valeur::Reel(t)])?.is_none() { self.interpole_parts(i, t)?; } Valeur::Rien }
            "interpolate_mobject" => { let t = self.place_nombre(&mut a, "alpha", 0.0)?; self.interpole_parts(i, t)?; Valeur::Rien }
            "get_sub_alpha" => { let t = self.place_nombre(&mut a, "alpha", 0.0)?; let (k, m) = (self.place_nombre(&mut a, "index", 0.0)?, self.place_nombre(&mut a, "num_submobjects", 1.0)?); let mut g = Anim::new(Geste::Attend, None); if let Some(v) = i.lit("rate_func") { g.allure = self.allure(&v)?; } if let Some(v) = i.lit("lag_ratio") { g.lag = self.nombre(&v)?; } Valeur::Reel(g.part(t, k.max(0.0) as usize, m.max(1.0) as usize)) }
            "get_all_mobjects" => tuple(["mobject", "starting_mobject", "target_mobject"].iter().filter_map(|n| i.lit(n)).collect()),
            "get_all_families_zipped" => liste(self.familles_de(i).into_iter().map(tuple).collect()),
            "get_run_time" => i.lit("run_time").unwrap_or(Valeur::Ent(1)),
            "get_rate_func" => i.lit("rate_func").unwrap_or(Valeur::Rien),
            "is_remover" => i.lit("remover").unwrap_or(Valeur::Bool(false)),
            "is_introducer" => i.lit("introducer").unwrap_or(Valeur::Bool(false)),
            "set_run_time" | "set_rate_func" | "set_name" => { let v = a.prend(&n[4..]).unwrap_or(Valeur::Rien); i.pose(&n[4..], v); moi }
            "copy" => Valeur::Instance(Instance::new(i.classe.clone(), i.champs.borrow().clone())),
            "finish" | "clean_up_from_scene" | "_setup_scene" | "update_mobjects" | "interpolate_submobject" => Valeur::Rien,
            _ => return self.faute(format!("« {n} » n'existe pas pour l'animation {}.", i.classe.nom)),
        })
    }
}

impl Machine {
    fn lin() -> Allure { Allure::F(allures::lineaire) }
    fn retour() -> Allure { Allure::F(allures::aller_retour) }
    /// Une seule cible : l'objet donné, ou un groupe s'il y en a plusieurs.
    fn cible_de(&mut self, a: &mut Args) -> Res<Id> { let l = self.objets(a)?; match l.len() { 0 => self.faute("Cette animation attend un objet."), 1 => Ok(l[0]), _ => Ok(self.groupe(l)) } }
    pub fn anime_de(&mut self, v: &Valeur) -> Res<Rc<Anim>> {
        match v {
            Valeur::Anim(a) => Ok(a.clone()),
            Valeur::Animateur(x) => self.anime_methode(x),
            Valeur::Instance(i) if i.classe.racine().is_some_and(|r| ANIMATIONS.contains(&&**r)) => self.anime_auteur(i),
            Valeur::Objet(_) => self.faute("self.play attend une animation : écrivez par exemple Create(objet) ou objet.animate…"),
            Valeur::Interne(n) => self.faute(format!("Il manque les parenthèses de {n}(…).")),
            _ => self.faute(format!("Une animation est attendue, pas {}.", v.genre())),
        }
    }
    fn anime_methode(&mut self, x: &Animateur) -> Res<Rc<Anim>> {
        let mut a = Args { p: Vec::new(), n: x.options.clone() };
        let arc = self.arg_nombre(&mut a, "path_arc", 0.0)?;
        let g = Anim::new(Geste::Transforme { cible: x.cible, remplace: false, arc, axe: DEVANT }, Some(x.objet));
        let g = self.regle_anim(g, &mut a)?;
        for (n, _) in &a.n { self.avise(format!("Le réglage « {n} » de .animate n'a pas d'effet ici.")); }
        Ok(Rc::new(g))
    }
    /// Réglages communs à toutes les animations.
    pub fn regle_anim(&mut self, mut g: Anim, a: &mut Args) -> Res<Anim> {
        if let Some(v) = a.nomme("run_time") && !matches!(v, Valeur::Rien) { let x = self.nombre(&v)?; if !(0.0..=600.0).contains(&x) { return self.faute("Une durée entre 0 et 600 secondes est attendue."); } g.duree = x; }
        if let Some(v) = a.nomme("rate_func") && !matches!(v, Valeur::Rien) { g.allure = self.allure(&v)?; }
        if let Some(v) = a.nomme("lag_ratio") && !matches!(v, Valeur::Rien) { let x = self.nombre(&v)?; g.lag = if g.lag < 0.0 { -x } else { x }; }
        if let Some(v) = a.nomme("remover") { g.retire = v.vrai(); }
        if let Some(v) = a.nomme("introducer") { g.introduit = v.vrai(); }
        if a.nomme("reverse_rate_function").is_some_and(|v| v.vrai()) { g.inverse = !g.inverse; }
        for k in ["name", "replace_mobject_with_target_in_scene", "group", "path_func", "suspend_mobject_updating"] { a.nomme(k); }
        // L'auteur lit la durée et l'allure sur son animation : elles y sont écrites aussi.
        if let Geste::Auteur(i, base) = &g.geste {
            let mut b = (**base).clone();
            (b.duree, b.allure, b.lag) = (g.duree, g.allure.clone(), g.lag);
            let (i, b) = (i.clone(), Rc::new(b));
            Self::montre_reglages(&i, &g);
            g.geste = Geste::Auteur(i, b);
        }
        Ok(g)
    }
    /// Transformation vers une copie modifiée de l'objet.
    fn vers_copie(&mut self, o: Id, f: impl FnOnce(&mut Machine, Id) -> Res<()>) -> Res<Anim> { let c = self.monde.copie(o); f(self, c)?; Ok(Anim::new(Geste::Transforme { cible: c, remplace: false, arc: 0.0, axe: DEVANT }, Some(o))) }
    /// Groupe d'animations : durée calculée, puis étirée si l'auteur en donne une.
    fn ensemble(&mut self, anims: Vec<Rc<Anim>>, lag: f64, succession: bool, a: &mut Args) -> Res<Anim> {
        if anims.is_empty() { return self.faute("Ce groupe d'animations est vide."); }
        let mut g = Anim::new(Geste::Groupe { anims: anims.clone(), succession }, None);
        g.allure = Self::lin();
        g.lag = lag;
        g.duree = -1.0;
        let mut g = self.regle_anim(g, a)?;
        if g.duree < 0.0 { let (mut d, mut fin) = (0.0, 0.0f64); for x in &anims { fin = fin.max(d + x.duree); d += x.duree * g.lag; } g.duree = fin; }
        Ok(g)
    }
    /// Éclair dont les bouts s'affinent : des morceaux de plus en plus courts et épais, de même milieu.
    fn eclair_effile(&mut self, o: Id, long: f64, n: usize, a: &mut Args) -> Res<Anim> {
        let n = n.clamp(2, 40);
        let l = (0..n).map(|k| {
            let c = self.monde.copie(o);
            let part = (k + 1) as f64 / n as f64;
            self.monde.styles(c, |s| { s.epaisseur *= part; if k + 1 < n { s.lueur = [0.0; 2]; } });
            let mut g = Anim::new(Geste::Eclair(long * (1.0 - k as f64 / n as f64), long), Some(c));
            (g.introduit, g.retire, g.allure) = (true, true, Self::lin());
            Rc::new(g)
        }).collect();
        let nomme = a.n.iter().any(|x| &*x.0 == "rate_func");
        let mut g = self.ensemble(l, 0.0, false, a)?;
        if !nomme { g.allure = Allure::F(crate::scene::allures::douce); }
        Ok(g)
    }
    fn anims_de(&mut self, l: Vec<Valeur>) -> Res<Vec<Rc<Anim>>> { let mut r = Vec::new(); for v in l { match &v { Valeur::Liste(_) | Valeur::Tuple(_) => { let e = self.elements(&v)?; r.extend(self.anims_de(e)?); } v => r.push(self.anime_de(v)?) } } Ok(r) }
    /// Signes d'une formule, repérés par leur dessin.
    fn signes(&self, i: Id) -> Vec<(Id, Rc<str>)> {
        self.monde.traces(i).into_iter().map(|j| {
            let o = self.monde.o(j);
            let cle = o.tex.clone().unwrap_or_else(|| {
                // Une forme quelconque est reconnue à ses points, ramenés à sa boîte.
                let (c, t) = (self.monde.centre(j), self.monde.taille(j));
                let k = t[0].max(t[1]).max(1e-9);
                o.points.iter().flat_map(|p| [((p[0] - c[0]) / k * 200.0).round() as i32, ((p[1] - c[1]) / k * 200.0).round() as i32]).map(|x| x.to_string()).collect::<Vec<_>>().join(",").into()
            });
            (j, cle)
        }).collect()
    }
    fn accorde_termes(&mut self, x: Id, y: Id, a: &mut Args, par_tex: bool) -> Res<Anim> {
        let mut paires = Vec::new();
        let (mut pris, mut vus): (Vec<Id>, Vec<Id>) = (Vec::new(), Vec::new());
        let parts = |m: &Machine, i: Id| -> Vec<Id> { let mut r = Vec::new(); let mut pile = vec![i]; while let Some(i) = pile.pop() { if m.monde.o(i).classe == "SingleStringMathTex" { r.push(i); } else { pile.extend(m.monde.o(i).enfants.iter().rev()); } } r };
        let (px, py) = (parts(self, x), parts(self, y));
        let cartes: Vec<(Rc<str>, Rc<str>)> = match a.nomme("key_map") { Some(Valeur::Dict(d)) => d.borrow().iter().map(|(k, v)| Ok((self.chaine(k)?, self.chaine(v)?))).collect::<Res<_>>()?, _ => Vec::new() };
        if par_tex {
            let cle = |m: &Machine, i: Id| m.monde.o(i).tex.clone().unwrap_or_default().split_whitespace().collect::<String>();
            for i in &px {
                let k = cle(self, *i);
                let k = cartes.iter().find(|c| c.0.split_whitespace().collect::<String>() == k).map_or(k, |c| c.1.split_whitespace().collect());
                if let Some(j) = py.iter().find(|j| !vus.contains(j) && cle(self, **j) == k) { paires.push((*i, *j)); vus.push(*j); pris.push(*i); }
            }
        }
        // Une formule que l'auteur n'a pas découpée s'accorde signe à signe.
        if !par_tex || (px.len() <= 1 && py.len() <= 1) || paires.is_empty() {
            let libres = |m: &Machine, i: Id, l: &[Id]| { let hors: Vec<Id> = l.iter().flat_map(|j| m.monde.famille(*j)).collect(); m.signes(i).into_iter().filter(|(j, _)| !hors.contains(j)).collect::<Vec<_>>() };
            let (u, mut v) = (libres(self, x, &pris), libres(self, y, &vus));
            if par_tex { paires.extend(communs(&u, &v)); } else { for (i, k) in u { if let Some(p) = v.iter().position(|w| w.1 == k) { paires.push((i, v.remove(p).0)); } } }
        }
        a.nomme("transform_mismatches");
        a.nomme("fade_transform_mismatches");
        let arc = self.arg_nombre(a, "path_arc", 0.0)?;
        Ok(Anim::new(Geste::Termes { cible: y, paires, arc }, Some(x)))
    }

    pub fn animation(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let g = match n {
            "Wait" => { let d = self.place_nombre(a, "run_time", 1.0)?; for k in ["stop_condition", "frozen_frame"] { a.nomme(k); } let mut g = Anim::new(Geste::Attend, None); g.duree = d; g }
            "Animation" => { let o = self.arg_objet(a, "mobject")?; Anim::new(Geste::Attend, Some(o)) }
            "Add" => { let o = self.cible_de(a)?; let mut g = Anim::new(Geste::Attend, Some(o)); g.duree = 0.0; g.introduit = true; g }
            "Create" | "ShowCreation" | "ShowPartial" => { let o = self.cible_de(a)?; let mut g = Anim::new(Geste::Trace, Some(o)); g.lag = 1.0; g.introduit = true; g }
            "Uncreate" => { let o = self.cible_de(a)?; let mut g = Anim::new(Geste::Trace, Some(o)); g.lag = 1.0; g.inverse = true; g.retire = true; g }
            "DrawBorderThenFill" | "Write" | "Unwrite" => {
                let inverse = self.arg_vrai(a, "reverse", n == "Unwrite");
                for k in ["stroke_width", "stroke_color", "draw_border_animation_config", "fill_animation_config"] { a.nomme(k); }
                let o = self.cible_de(a)?;
                let mut g = Anim::new(Geste::Ecrit, Some(o));
                g.introduit = n != "Unwrite";
                if n == "DrawBorderThenFill" { (g.duree, g.allure) = (2.0, allure_ecriture(false)); } else { let k = self.monde.traces(o).len(); (g.duree, g.lag) = cadence_ecriture(k); g.allure = allure_ecriture(true); }
                if n == "Unwrite" { g.inverse = true; g.retire = true; }
                if inverse { g.lag = -g.lag; }
                g
            }
            "AddTextLetterByLetter" | "RemoveTextLetterByLetter" | "AddTextWordByWord" => {
                let t = self.arg_nombre(a, "time_per_char", 0.1)?;
                let o = self.cible_de(a)?;
                let mut g = Anim::new(Geste::Paliers(Paliers::Cumule), Some(o));
                g.duree = t * self.monde.traces(o).len().max(1) as f64;
                g.allure = Self::lin();
                if n.starts_with('R') { g.inverse = true; g.retire = true; } else { g.introduit = true; }
                g
            }
            "ShowIncreasingSubsets" | "ShowSubmobjectsOneByOne" => { let o = self.cible_de(a)?; a.nomme("int_func"); let mut g = Anim::new(Geste::Paliers(if n == "ShowIncreasingSubsets" { Paliers::Cumule } else { Paliers::UnParUn }), Some(o)); g.introduit = true; g.allure = Self::lin(); g }
            "FadeIn" | "FadeOut" => {
                let entre = n == "FadeIn";
                let decale = self.arg_point(a, "shift", O)?;
                let vers = match a.nomme("target_position") { Some(v) if !matches!(v, Valeur::Rien) => Some(self.point(&v)?), _ => None };
                let echelle = self.arg_nombre(a, "scale", 1.0)?;
                let o = self.cible_de(a)?;
                let mut g = Anim::new(Geste::Fondu { entre, decale, echelle, vers }, Some(o));
                g.introduit = entre;
                g.retire = !entre;
                g
            }
            "GrowFromCenter" | "GrowFromPoint" | "GrowFromEdge" | "GrowArrow" | "SpinInFromNothing" => {
                let o = self.arg_objet(a, "mobject")?;
                let point = match n { "GrowFromPoint" => { let v = a.prend("point").unwrap_or(Valeur::Rien); self.point(&v)? } "GrowFromEdge" => { let d = self.place_point(a, "edge", O)?; self.monde.critique(o, d) } "GrowArrow" => self.extremites(o).0, _ => self.monde.centre(o) };
                let angle = if n == "SpinInFromNothing" { self.arg_nombre(a, "angle", PI / 2.0)? } else { 0.0 };
                let couleur = match a.nomme("point_color") { Some(v) if !matches!(v, Valeur::Rien) => Some(self.couleur(&v)?), _ => None };
                let mut g = Anim::new(Geste::Grandit { point, angle, couleur }, Some(o));
                g.introduit = true;
                g
            }
            "SpiralIn" => {
                let o = self.arg_objet(a, "shapes")?;
                let k = self.arg_nombre(a, "scale_factor", 8.0)?;
                a.nomme("fade_in_fraction");
                let c = self.monde.centre(o);
                let mut l = Vec::new();
                for j in self.monde.o(o).enfants.clone() { let d = self.monde.centre(j); let mut x = Anim::new(Geste::Grandit { point: c, angle: TAU, couleur: None }, Some(j)); x.introduit = true; let _ = (k, d); l.push(Rc::new(x)); }
                self.ensemble(l, 0.0, false, a)?
            }
            "Transform" | "ReplacementTransform" | "TransformFromCopy" | "ClockwiseTransform" | "CounterclockwiseTransform" => {
                let o = self.arg_objet(a, "mobject")?;
                let c = self.arg_objet(a, "target_mobject")?;
                let arc = self.arg_nombre(a, "path_arc", match n { "ClockwiseTransform" => -PI, "CounterclockwiseTransform" => PI, _ => 0.0 })?;
                let axe = self.arg_point(a, "path_arc_axis", DEVANT)?;
                a.nomme("path_arc_centers");
                // L'original reste en place : c'est un double qui part vers la cible.
                let o = if n == "TransformFromCopy" { let d = self.monde.copie(o); for j in self.monde.famille(d) { self.monde.m(j).suiveurs.clear(); } d } else { o };
                Anim::new(Geste::Transforme { cible: c, remplace: matches!(n, "ReplacementTransform" | "TransformFromCopy"), arc, axe }, Some(o))
            }
            "MoveToTarget" => { let o = self.arg_objet(a, "mobject")?; let arc = self.arg_nombre(a, "path_arc", 0.0)?; let Some(c) = self.monde.o(o).cible else { return self.faute("Cet objet n'a pas de cible : appelez d'abord generate_target.") }; let c = self.monde.copie(c); Anim::new(Geste::Transforme { cible: c, remplace: false, arc, axe: DEVANT }, Some(o)) }
            "Restore" => { let o = self.arg_objet(a, "mobject")?; let Some(c) = self.monde.o(o).sauvegarde else { return self.faute("Rien à rétablir : appelez d'abord save_state.") }; let c = self.monde.copie(c); Anim::new(Geste::Transforme { cible: c, remplace: false, arc: 0.0, axe: DEVANT }, Some(o)) }
            "ApplyMethod" => {
                let Some(Valeur::Methode(m)) = a.prend("method") else { return self.faute("ApplyMethod attend une méthode, par exemple objet.shift.") };
                let Valeur::Objet(o) = m.0 else { return self.faute("ApplyMethod attend la méthode d'un objet.") };
                let p = std::mem::take(&mut a.p);
                self.vers_copie(o, |x, c| x.methode(c, &m.1, Args::place(p)).map(|_| ()))?
            }
            "ApplyFunction" => { let f = a.prend("function").unwrap_or(Valeur::Rien); let o = self.arg_objet(a, "mobject")?; let c = self.monde.copie(o); let v = self.rappelle(&f, vec![Valeur::Objet(c)])?; let c = self.objet(&v)?; Anim::new(Geste::Transforme { cible: c, remplace: false, arc: 0.0, axe: DEVANT }, Some(o)) }
            "ApplyPointwiseFunction" | "ApplyComplexFunction" | "ApplyPointwiseFunctionToCenter" => { let f = a.prend("function").unwrap_or(Valeur::Rien); let o = self.arg_objet(a, "mobject")?; let m = match n { "ApplyPointwiseFunction" => "apply_function", "ApplyComplexFunction" => "apply_complex_function", _ => "apply_function_to_position" }; let mut g = self.vers_copie(o, |x, c| x.methode(c, m, Args::place(vec![f])).map(|_| ()))?; if n == "ApplyPointwiseFunction" { g.duree = 3.0; } g }
            "ApplyMatrix" => { let v = a.prend("matrix").unwrap_or(Valeur::Rien); let m = self.matrice3(&v)?; let o = self.arg_objet(a, "mobject")?; let c = self.arg_point(a, "about_point", O)?; let mut g = self.vers_copie(o, |x, k| { x.monde.applique(k, |p| applique3(&m, p, c)); Ok(()) })?; g.duree = 3.0; g }
            "FadeToColor" => { let o = self.arg_objet(a, "mobject")?; let v = a.prend("color").unwrap_or(Valeur::Rien); let c = self.couleurs(&v)?; self.vers_copie(o, |x, k| { x.colorie(k, &c, true, true); Ok(()) })? }
            "ScaleInPlace" | "ShrinkToCenter" => { let o = self.arg_objet(a, "mobject")?; let k = if n == "ScaleInPlace" { self.place_nombre(a, "scale_factor", 1.0)? } else { 0.0 }; let c = self.monde.centre(o); self.vers_copie(o, |x, j| { x.monde.echelle(j, [k; 3], c); Ok(()) })? }
            "CyclicReplace" | "Swap" => {
                let arc = self.arg_nombre(a, "path_arc", PI / 2.0)?;
                let l = self.objets(a)?;
                if l.len() < 2 { return self.faute("Il faut au moins deux objets à échanger."); }
                let places: Vec<P3> = l.iter().map(|i| self.monde.centre(*i)).collect();
                let mut r = Vec::new();
                for (k, i) in l.iter().enumerate() { let c = self.monde.copie(*i); self.monde.va(c, places[(k + 1) % l.len()]); r.push(Rc::new(Anim::new(Geste::Transforme { cible: c, remplace: false, arc, axe: DEVANT }, Some(*i)))); }
                self.ensemble(r, 0.0, false, a)?
            }
            "FadeTransform" | "FadeTransformPieces" => { let o = self.arg_objet(a, "mobject")?; let c = self.arg_objet(a, "target_mobject")?; let etire = self.arg_vrai(a, "stretch", true); a.nomme("dim_to_match"); Anim::new(Geste::FonduVers { cible: c, etire }, Some(o)) }
            "TransformMatchingTex" | "TransformMatchingShapes" => { let o = self.arg_objet(a, "mobject")?; let c = self.arg_objet(a, "target_mobject")?; self.accorde_termes(o, c, a, n == "TransformMatchingTex")? }
            "Indicate" => { let o = self.arg_objet(a, "mobject")?; let k = self.place_nombre(a, "scale_factor", 1.2)?; let c = match a.prend("color") { Some(v) => self.couleur(&v)?, None => self.teinte("YELLOW") }; let mut g = Anim::new(Geste::Indique { echelle: k, couleur: Some(c) }, Some(o)); g.allure = Self::retour(); g }
            "Wiggle" => { let o = self.arg_objet(a, "mobject")?; let (k, t, f) = (self.arg_nombre(a, "scale_value", 1.1)?, self.arg_nombre(a, "rotation_angle", 0.01 * TAU)?, self.arg_nombre(a, "n_wiggles", 6.0)?); for k in ["scale_about_point", "rotate_about_point"] { a.nomme(k); } let mut g = Anim::new(Geste::Secoue { echelle: k, angle: t, fois: f }, Some(o)); g.duree = 2.0; g }
            "ApplyWave" => { let o = self.arg_objet(a, "mobject")?; let d = self.place_point(a, "direction", HAUT)?; let (k, w) = (self.arg_nombre(a, "amplitude", 0.2)?, self.arg_nombre(a, "time_width", 1.0)?); a.nomme("ripples"); let (p, q) = self.monde.boite(o).unwrap_or((O, O)); let mut g = Anim::new(Geste::Onde { pousse: fois(unitaire(d), k), largeur: w.max(0.05), x0: p[0], x1: q[0] }, Some(o)); g.duree = 2.0; g }
            "Blink" => { let o = self.arg_objet(a, "mobject")?; let (x, y, k) = (self.arg_nombre(a, "time_on", 0.5)?, self.arg_nombre(a, "time_off", 0.5)?, self.arg_nombre(a, "blinks", 1.0)?); let cache = self.arg_vrai(a, "hide_at_end", false); let mut g = Anim::new(Geste::Clignote(k), Some(o)); g.duree = k * (x + y); g.allure = Self::lin(); g.retire = cache; g }
            "ShowPassingFlash" => { let o = self.arg_objet(a, "mobject")?; let w = self.arg_nombre(a, "time_width", 0.1)?; let mut g = Anim::new(Geste::Eclair(w, w), Some(o)); g.introduit = true; g.retire = true; g }
            "ShowPassingFlashWithThinningStrokeWidth" | "VShowPassingFlash" => { let o = self.arg_objet(a, "vmobject")?; let w = self.arg_nombre(a, "time_width", if n == "VShowPassingFlash" { 0.3 } else { 0.1 })?; let k = self.arg_nombre(a, "n_segments", 10.0)?; a.nomme("taper_width"); self.eclair_effile(o, w, k as usize, a)? }
            "Flash" => {
                let v = a.prend("point").unwrap_or(Valeur::Rien);
                let p = self.point(&v)?;
                let (l, k, r, w, t) = (self.arg_nombre(a, "line_length", 0.2)?, self.arg_nombre(a, "num_lines", 12.0)?, self.arg_nombre(a, "flash_radius", 0.1)?, self.arg_nombre(a, "line_stroke_width", 3.0)?, self.arg_nombre(a, "time_width", 1.0)?);
                let c = match a.nomme("color") { Some(v) => self.couleur(&v)?, None => self.teinte("YELLOW") };
                let k = k.clamp(1.0, 200.0) as usize;
                let mut e = Vec::new();
                for i in 0..k { let t = TAU * i as f64 / k as f64; let u = [t.cos(), t.sin(), 0.0]; let mut o = self.vierge("Line", geo::segment(plus(p, fois(u, r)), plus(p, fois(u, r + l))).to_vec()); o.style.trait_ = c; o.style.epaisseur = w; e.push(self.monde.ajoute(o)); }
                let o = self.groupe(e);
                let mut g = Anim::new(Geste::Eclair(t, t), Some(o));
                (g.introduit, g.retire) = (true, true);
                g
            }
            "FocusOn" => {
                let v = a.prend("focus_point").unwrap_or(Valeur::Rien);
                let p = self.point(&v)?;
                let (op, r) = (self.arg_nombre(a, "opacity", 0.2)?, self.cadre[0].hypot(self.cadre[1]) / 2.0);
                let c = match a.nomme("color") { Some(v) => self.couleur(&v)?, None => self.teinte("GRAY") };
                let mut disque = |r: f64, x: f64, q: P3| { let mut o = self.vierge("Dot", geo::arc(q, r, 0.0, TAU)); (o.style.fond, o.style.opacite_fond, o.style.epaisseur) = (c, x, 0.0); self.monde.ajoute(o) };
                let (o, f) = (disque(r, 0.0, O), disque(1e-3, op, p));
                let mut g = Anim::new(Geste::Transforme { cible: f, remplace: false, arc: 0.0, axe: DEVANT }, Some(o));
                (g.introduit, g.retire, g.duree) = (true, true, 2.0);
                g
            }
            "Circumscribe" | "FlashAround" => {
                let o = self.arg_objet(a, "mobject")?;
                let rond = a.prend("shape").is_some_and(|v| matches!(&v, Valeur::Interne(n) if &**n == "Circle"));
                let (entre, sort, t, m, w) = (self.arg_vrai(a, "fade_in", false), self.arg_vrai(a, "fade_out", false), self.arg_nombre(a, "time_width", if n == "FlashAround" { 1.0 } else { 0.3 })?, self.arg_nombre(a, "buff", 0.1)?, self.arg_nombre(a, "stroke_width", 4.0)?);
                let c = match a.nomme("color") { Some(v) => self.couleur(&v)?, None => self.teinte("YELLOW") };
                let s = self.monde.taille(o);
                let l = if rond { geo::arc(O, s[0].hypot(s[1]) / 2.0 + m, 0.0, TAU) } else { super::formes::rectangle(s[0] + 2.0 * m, s[1] + 2.0 * m) };
                let p = self.monde.centre(o);
                let mut f = self.vierge("SurroundingRectangle", l.into_iter().map(|q| plus(q, p)).collect());
                (f.style.trait_, f.style.epaisseur) = (c, w);
                let f = self.monde.ajoute(f);
                if entre || sort {
                    let fondu = |vient: bool| { let mut g = Anim::new(Geste::Fondu { entre: vient, decale: O, echelle: 1.0, vers: None }, Some(f)); (g.introduit, g.retire) = (vient, !vient); Rc::new(g) };
                    let trace = |inverse: bool| { let mut g = Anim::new(Geste::Trace, Some(f)); (g.introduit, g.inverse, g.retire) = (!inverse, inverse, inverse); Rc::new(g) };
                    let l = vec![if entre { fondu(true) } else { trace(false) }, if sort { fondu(false) } else { trace(true) }];
                    self.ensemble(l, 1.0, true, a)?
                } else if n == "FlashAround" { self.eclair_effile(f, t, 10, a)? } else { let mut g = Anim::new(Geste::Eclair(t, t), Some(f)); (g.introduit, g.retire) = (true, true); g }
            }
            "Rotate" | "Rotating" => {
                let o = self.arg_objet(a, "mobject")?;
                let continu = n == "Rotating";
                let radians = a.nomme("radians");
                let angle = match radians { Some(v) => self.nombre(&v)?, None => self.place_nombre(a, "angle", if continu { TAU } else { PI })? };
                let axe = self.arg_point(a, "axis", DEVANT)?;
                let point = match (a.nomme("about_point"), a.nomme("about_edge")) { (Some(v), _) if !matches!(v, Valeur::Rien) => Some(self.point(&v)?), (_, Some(v)) if !matches!(v, Valeur::Rien) => { let d = self.point(&v)?; Some(self.monde.critique(o, d)) } _ => None };
                let mut g = Anim::new(Geste::Tourne { angle, axe, point }, Some(o));
                if continu { (g.duree, g.allure) = (5.0, Self::lin()); }
                g
            }
            "MoveAlongPath" => { let o = self.arg_objet(a, "mobject")?; let c = self.arg_objet(a, "path")?; a.nomme("suspend_mobject_updating"); if self.monde.o(c).points.is_empty() { return self.faute("Ce chemin est vide."); } Anim::new(Geste::Chemin(c), Some(o)) }
            "Homotopy" | "ComplexHomotopy" | "SmoothedVectorizedHomotopy" => { let f = a.prend("homotopy").or_else(|| a.nomme("complex_homotopy")).unwrap_or(Valeur::Rien); let o = self.arg_objet(a, "mobject")?; let f = if n == "ComplexHomotopy" { Valeur::Methode(Rc::new((f, "__complexe".into()))) } else { f }; let mut g = Anim::new(Geste::Homotopie(f, n == "SmoothedVectorizedHomotopy"), Some(o)); g.duree = 3.0; if n == "SmoothedVectorizedHomotopy" { g.allure = Self::lin(); } g }
            "PhaseFlow" => { let f = a.prend("function").unwrap_or(Valeur::Rien); let o = self.arg_objet(a, "mobject")?; let d = self.place_nombre(a, "virtual_time", 1.0)?; if !(d > 0.0 && d <= 200.0) { return self.faute("virtual_time : une durée entre 0 et 200 est attendue."); } a.nomme("suspend_mobject_updating"); let mut g = Anim::new(Geste::Flot(f, d), Some(o)); g.allure = Self::lin(); g }
            "ChangeSpeed" => {
                let x = match a.prend("anim") { Some(v) => self.anime_de(&v)?, None => return self.faute("ChangeSpeed attend une animation.") };
                let Some(Valeur::Dict(d)) = a.prend("speedinfo") else { return self.faute("ChangeSpeed attend un dictionnaire {part du temps: vitesse}, par exemple {0.3: 1, 0.5: 0.2, 0.8: 1}.") };
                let mut l = Vec::new();
                for (k, v) in d.borrow().iter() { l.push((self.nombre(k)?, self.nombre(v)?)); }
                a.nomme("affects_speed_updaters");
                let Some((ici, temps)) = allure_a_vitesses(l) else { return self.faute("Chaque part doit être entre 0 et 1, et chaque vitesse positive.") };
                let (retire, introduit, d) = (x.retire, x.introduit, x.duree);
                let mut g = Anim::new(Geste::Groupe { anims: vec![x], succession: false }, None);
                (g.duree, g.allure, g.retire, g.introduit) = (d * temps, ici, retire, introduit);
                self.regle_anim(g, a)?
            }
            "TransformAnimations" => {
                let l = std::mem::take(&mut a.p);
                let l = self.anims_de(l)?;
                let [x, y] = &l[..] else { return self.faute("TransformAnimations attend deux animations.") };
                let (Some(p), Some(_)) = (x.objet, y.objet) else { return self.faute("TransformAnimations attend deux animations d'un seul objet chacune.") };
                let mut g = Anim::new(Geste::Passe(x.clone(), y.clone()), Some(p));
                g.duree = x.duree.max(y.duree);
                g.introduit = x.introduit;
                g
            }
            "TypeWithCursor" | "UntypeWithCursor" => {
                let o = self.arg_objet(a, "text")?;
                let c = self.arg_objet(a, "cursor")?;
                let (marge, t) = (self.arg_nombre(a, "buff", 0.1)?, self.arg_nombre(a, "time_per_char", 0.1)?);
                let (droit, reste) = (self.arg_vrai(a, "keep_cursor_y", true), self.arg_vrai(a, "leave_cursor_on", true));
                let ecrit = n.starts_with('T');
                let lettres = self.monde.traces(o);
                if lettres.is_empty() { return self.faute("Ce texte est vide."); }
                let (large, y) = (self.monde.taille(c)[0], self.monde.centre(o)[1]);
                let a_cote = |m: &Machine, i: Id, d: f64| { let p = m.monde.critique(i, [d, 0.0, 0.0]); [p[0] + d * (marge + large / 2.0), if droit { y } else { p[1] }, 0.0] };
                let mut places = vec![a_cote(self, lettres[0], -1.0)];
                places.extend(lettres.iter().map(|i| a_cote(self, *i, 1.0)));
                let mut frappe = Anim::new(Geste::Paliers(Paliers::Cumule), Some(o));
                let mut curseur = Anim::new(Geste::Places(Rc::new(places)), Some(c));
                for g in [&mut frappe, &mut curseur] { (g.duree, g.allure, g.introduit, g.inverse) = (t * lettres.len() as f64, Self::lin(), ecrit, !ecrit); }
                frappe.retire = !ecrit;
                curseur.introduit = true;
                curseur.retire = !reste;
                self.ensemble(vec![Rc::new(frappe), Rc::new(curseur)], 0.0, false, a)?
            }
            "UpdateFromFunc" | "UpdateFromAlphaFunc" => { let o = self.arg_objet(a, "mobject")?; let f = a.prend("update_function").unwrap_or(Valeur::Rien); a.nomme("suspend_mobject_updating"); Anim::new(Geste::Rappel(f, n == "UpdateFromAlphaFunc"), Some(o)) }
            "MaintainPositionRelativeTo" => { let o = self.arg_objet(a, "mobject")?; let c = self.arg_objet(a, "tracked_mobject")?; let d = moins(self.monde.centre(o), self.monde.centre(c)); let f = Valeur::Methode(Rc::new((tuple(vec![Valeur::Objet(c), vecteur(d)]), "__suit".into()))); Anim::new(Geste::Rappel(f, false), Some(o)) }
            "ChangeDecimalToValue" => { let o = self.arg_objet(a, "decimal_mob")?; let x = self.place_nombre(a, "target_number", 0.0)?; Anim::new(Geste::Compte(x), Some(o)) }
            "ChangingDecimal" => { let o = self.arg_objet(a, "decimal_mob")?; let f = a.prend("number_update_func").unwrap_or(Valeur::Rien); Anim::new(Geste::Rappel(Valeur::Methode(Rc::new((f, "__decimal".into()))), true), Some(o)) }
            "Broadcast" => {
                let o = self.arg_objet(a, "mobject")?;
                let p = self.arg_point(a, "focal_point", self.monde.centre(o))?;
                let (k, x, y, w) = (self.arg_nombre(a, "n_mobs", 5.0)?, self.arg_nombre(a, "initial_opacity", 1.0)?, self.arg_nombre(a, "final_opacity", 0.0)?, self.arg_nombre(a, "initial_width", 0.0)?);
                let large = self.monde.taille(o)[0].max(1e-9);
                let mut l = Vec::new();
                for _ in 0..k.clamp(1.0, 60.0) as usize {
                    let (d, f) = (self.monde.copie(o), self.monde.copie(o));
                    for (i, z) in [(d, x), (f, y)] { self.monde.styles(i, |s| { s.opacite *= z; s.opacite_fond *= z; }); self.monde.va(i, p); }
                    self.monde.echelle(d, [(w / large).max(1e-4); 3], p);
                    let mut g = Anim::new(Geste::Transforme { cible: f, remplace: false, arc: 0.0, axe: DEVANT }, Some(d));
                    (g.introduit, g.retire) = (true, true);
                    l.push(Rc::new(g));
                }
                if !a.n.iter().any(|x| &*x.0 == "run_time") { a.n.push(("run_time".into(), Valeur::Ent(3))); }
                self.ensemble(l, 0.2, false, a)?
            }
            "AnimationGroup" | "LaggedStart" | "Succession" => { let p = std::mem::take(&mut a.p); let l = self.anims_de(p)?; self.ensemble(l, match n { "LaggedStart" => 0.05, "Succession" => 1.0, _ => 0.0 }, n == "Succession", a)? }
            "LaggedStartMap" => {
                let f = a.prend("animation_class").unwrap_or(Valeur::Rien);
                let v = a.prend("mobject").unwrap_or(Valeur::Rien);
                let arg = a.prend("arg_creator");
                let mut commun = Args::default();
                // Durée et décalage règlent l'ensemble, le reste règle chaque animation.
                std::mem::swap(&mut commun, a);
                for k in ["run_time", "lag_ratio"] { if let Some(v) = commun.nomme(k) { a.n.push((k.into(), v)); } }
                if !a.n.iter().any(|x| &*x.0 == "run_time") { a.n.push(("run_time".into(), Valeur::Ent(2))); }
                let mut l = Vec::new();
                for x in self.elements(&v)? { let p = match &arg { Some(g) if !matches!(g, Valeur::Rien) => { let r = self.rappelle(g, vec![x])?; match r { Valeur::Tuple(t) => (*t).clone(), v => vec![v] } } _ => vec![x] }; let r = self.appelle(&f, Args { p, n: commun.n.clone() })?; l.push(self.anime_de(&r)?); }
                self.ensemble(l, 0.05, false, a)?
            }
            _ => return Ok(None),
        };
        let g = if matches!(g.geste, Geste::Groupe { .. }) { g } else { self.regle_anim(g, a)? };
        Ok(Some(Valeur::Anim(Rc::new(g))))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_vitesse_change_sans_saut_et_le_mouvement_finit() {
        // À moitié de la vitesse, le mouvement dure deux fois plus.
        let (a, t) = allure_a_vitesses(vec![(0.0, 0.5)]).unwrap();
        assert!((t - 2.0).abs() < 1e-9 && (a.a(0.5) - 0.5).abs() < 1e-6 && (a.a(1.0) - 1.0).abs() < 1e-9);
        // Un ralenti au milieu : on y passe plus de temps, l'avancement ne recule jamais.
        let (a, t) = allure_a_vitesses(vec![(0.3, 1.0), (0.5, 0.1), (0.7, 1.0)]).unwrap();
        assert!(t > 1.2);
        let l: Vec<f64> = (0..=100).map(|i| a.a(f64::from(i) / 100.0)).collect();
        assert!(l.windows(2).all(|w| w[1] >= w[0] - 1e-9 && w[1] - w[0] < 0.03));
        assert!(allure_a_vitesses(vec![(0.5, -1.0)]).is_none() && allure_a_vitesses(vec![(0.0, 0.0), (1.0, 0.0)]).is_none());
    }

    #[test]
    fn les_termes_communs_gardent_leur_ordre() {
        let l = |s: &str, d: usize| s.chars().enumerate().map(|(i, c)| (d + i, Rc::from(c.to_string()))).collect::<Vec<(Id, Rc<str>)>>();
        let p = communs(&l("a+b=c", 0), &l("a=c-b", 10));
        assert_eq!(p, [(0, 10), (3, 11), (4, 12)]);
    }
}
