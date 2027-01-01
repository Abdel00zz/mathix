//! Commandes de la scène : jouer, attendre, ajouter, raconter, tourner autour.
use crate::langage::interprete::{Args, Cours, Machine, Plan, Res};
use crate::langage::journal;
use crate::langage::valeurs::{Valeur, liste};
use crate::scene::anime::{Anim, Geste, Preparee};
use crate::scene::objet::{CADRE, FOCALE, Fixe, GAMMA, Id, LAMPE, Monde, Objet, PHI, THETA, ZOOM};
use std::rc::Rc;

/// Pas de la simulation, pour ce qui dépend du temps écoulé : toujours le même, donc toujours la même image.
pub const PAS: f64 = 1.0 / 60.0;
const DUREE_MAX: f64 = 1800.0;
/// Rappels au plus pour accorder des suiveurs qui se suivent l'un l'autre.
const TOURS: usize = 6;
const METHODES: &[&str] = &["play", "wait", "pause", "wait_until", "add", "remove", "clear", "bring_to_front", "bring_to_back", "add_foreground_mobject", "add_foreground_mobjects", "remove_foreground_mobject", "remove_foreground_mobjects", "replace", "next_section", "add_subcaption", "add_sound", "add_updater", "remove_updater", "get_mobject_family_members", "is_in_frame",
    "set_camera_orientation", "move_camera", "begin_ambient_camera_rotation", "stop_ambient_camera_rotation", "add_fixed_in_frame_mobjects", "add_fixed_orientation_mobjects", "remove_fixed_in_frame_mobjects", "remove_fixed_orientation_mobjects", "set_to_default_angled_camera_orientation", "interactive_embed", "setup", "tear_down", "get_moving_mobjects", "update_self", "restructure_mobjects", "should_update_mobjects", "compile_animations"];

impl Machine {
    /// Un groupe a un suiveur, ses objets sont à l'écran, mais lui n'a pas été ajouté : rien ne bougera, comme dans Manim.
    fn signale_suiveurs(&mut self) {
        if self.suivis.is_empty() { return; }
        let presents: std::collections::HashSet<Id> = self.monde.racines.iter().flat_map(|r| self.monde.famille(*r)).collect();
        for (i, ligne) in std::mem::take(&mut self.suivis) {
            let o = self.monde.o(i);
            if !presents.contains(&i) && !o.suiveurs.is_empty() && o.enfants.iter().any(|e| presents.contains(e)) {
                let ici = std::mem::replace(&mut self.ligne, ligne);
                self.avise("Ce suiveur ne jouera pas : ses objets sont dans la scène, mais pas leur groupe. Ajoutez-le par self.add(…).");
                self.ligne = ici;
            }
        }
    }

    pub fn attribut_scene(&mut self, n: &Rc<str>) -> Res<Valeur> {
        if let Some(v) = self.monde.attributs.get(n) { return Ok(v.clone()); }
        if let Some(c) = self.jouee.clone() && let Some(v) = self.membre(&Valeur::Scene, &c, n)? { return Ok(v); }
        if METHODES.contains(&&**n) { return Ok(Valeur::Methode(Rc::new((Valeur::Scene, n.clone())))); }
        if self.methode_decor(n) { return Ok(Valeur::Methode(Rc::new((Valeur::Scene, n.clone())))); }
        if let Some(v) = self.attribut_decor(n)? { return Ok(v); }
        match &**n {
            "camera" => Ok(Valeur::Camera),
            "camera_frame" => Ok(Valeur::Objet(CADRE)),
            "time" => Ok(Valeur::Reel(self.temps)),
            "renderer" => Ok(Valeur::Scene),
            "foreground_mobjects" => Ok(liste(self.monde.racines.iter().filter(|i| self.monde.o(**i).z >= 1000.0).map(|i| Valeur::Objet(*i)).collect())),
            "mobjects" => Ok(liste(self.monde.racines.iter().map(|i| Valeur::Objet(*i)).collect())),
            _ => self.faute(format!("La scène n'a rien qui s'appelle « {n} ».")),
        }
    }
    /// Phrase dite à partir de l'instant présent.
    fn raconte(&mut self, v: Option<Valeur>) -> Res<()> { if let Some(v) = v && !matches!(v, Valeur::Rien) { let s = self.chaine(&v)?; if !s.trim().is_empty() { let t = self.temps; match self.etapes.last_mut() { Some(e) if (e.0 - t).abs() < 1e-9 => e.1 = s, _ => self.etapes.push((t, s)) } } } Ok(()) }

    pub fn scene(&mut self, n: &Rc<str>, a: &mut Args) -> Res<Valeur> {
        match &**n {
            "play" => {
                let p = a.nomme("subcaption");
                a.nomme("subcaption_duration");
                a.nomme("subcaption_offset");
                self.raconte(p)?;
                let mut l = Vec::new();
                for v in std::mem::take(&mut a.p) { match &v { Valeur::Liste(_) | Valeur::Tuple(_) => { for x in self.elements(&v)? { l.push(self.anime_de(&x)?); } } v => l.push(self.anime_de(v)?) } }
                if l.is_empty() { return self.faute("self.play attend au moins une animation."); }
                // Les réglages de play l'emportent sur ceux de chaque animation.
                let regles = std::mem::take(&mut a.n);
                if !regles.is_empty() { for x in &mut l { let mut b = Args { p: Vec::new(), n: regles.clone() }; let g = self.regle_anim((**x).clone(), &mut b)?; a.n = b.n; *x = Rc::new(g); } }
                self.joue_plan(l, None)?;
            }
            "wait" | "pause" | "wait_until" => {
                self.signale_suiveurs();
                let v = if &**n == "wait_until" { a.prend("stop_condition"); a.prend("max_time").unwrap_or(Valeur::Ent(1)) } else { a.prend("duration").unwrap_or(Valeur::Ent(1)) };
                for k in ["stop_condition", "frozen_frame", "note"] { a.nomme(k); }
                let d = self.nombre(&v)?;
                if d < 0.0 { return self.faute("Une attente ne peut pas être négative."); }
                if d > 0.0 { self.joue_plan(Vec::new(), Some(d))?; }
            }
            "add" | "bring_to_front" | "add_foreground_mobject" | "add_foreground_mobjects" => {
                let devant = n.contains("foreground");
                for i in self.objets(a)? { self.monde.entre_en_scene(i); if devant { for j in self.monde.famille(i) { self.monde.m(j).z += 1000.0; } } }
                self.suiveurs(None)?;
            }
            "bring_to_back" => { for i in self.objets(a)? { self.monde.entre_en_scene(i); let k = self.monde.racines.pop().unwrap(); self.monde.racines.insert(0, k); } }
            "remove" => for i in self.objets(a)? { self.monde.sort_de_scene(i); },
            "remove_foreground_mobject" | "remove_foreground_mobjects" => for i in self.objets(a)? { for j in self.monde.famille(i) { let o = self.monde.m(j); o.z -= 1000.0; } },
            "clear" => self.monde.racines.clear(),
            "replace" => { let (x, y) = (self.arg_objet(a, "old_mobject")?, self.arg_objet(a, "new_mobject")?); match self.monde.racines.iter().position(|r| *r == x) { Some(k) => self.monde.racines[k] = y, None => return self.faute("Cet objet n'est pas dans la scène.") } }
            "next_section" => { let v = a.prend("name"); for k in ["section_type", "skip_animations"] { a.nomme(k); } self.raconte(v)?; }
            "add_subcaption" => { let v = a.prend("content"); for k in ["duration", "offset"] { a.prend(k); } self.raconte(v)?; }
            // Comme dans Manim : un nom, un retard en secondes, une force en décibels.
            "add_sound" => {
                let nom = a.prend("sound_file").unwrap_or(Valeur::Rien);
                let nom = self.chaine(&nom)?;
                let (retard, force) = (self.place_nombre(a, "time_offset", 0.0)?, match a.prend("gain") { Some(v) if !matches!(v, Valeur::Rien) => self.nombre(&v)?, _ => 0.0 });
                if self.sons.len() >= 2000 { return self.faute("Cette scène demande plus de deux mille sons."); }
                self.sons.push(((self.temps + retard).max(0.0), nom, 10f64.powf(force.clamp(-60.0, 12.0) / 20.0)));
            }
            "is_in_frame" => { let i = self.arg_objet(a, "mobject")?; return Ok(Valeur::Bool(self.monde.present(i))); }
            "update_self" => { a.p.clear(); return Ok(Valeur::Rien); }
            "restructure_mobjects" => { *a = Args::default(); return Ok(Valeur::Scene); }
            "should_update_mobjects" => { let l = self.monde.racines.clone(); return Ok(Valeur::Bool(l.iter().any(|r| self.monde.famille(*r).iter().any(|j| !self.monde.o(*j).suiveurs.is_empty())))); }
            "compile_animations" => { a.n.clear(); return Ok(liste(std::mem::take(&mut a.p))); }
            "get_mobject_family_members" | "get_moving_mobjects" => return Ok(liste(self.monde.racines.iter().flat_map(|r| self.monde.famille(*r)).map(Valeur::Objet).collect())),

            "set_camera_orientation" => { for (i, v) in self.orientation(a)? { self.monde.m(i).valeur = v; } if let Some(v) = a.nomme("frame_center") { let p = self.point(&v)?; self.monde.va(CADRE, p); } }
            "set_to_default_angled_camera_orientation" => { self.monde.m(PHI).valeur = 70f64.to_radians(); self.monde.m(THETA).valeur = -135f64.to_radians(); }
            "move_camera" => {
                let mut l = Vec::new();
                for (i, v) in self.orientation(a)? { l.push(Rc::new(Anim::new(Geste::Compte(v), Some(i)))); }
                if let Some(v) = a.nomme("frame_center") { let p = self.point(&v)?; let c = self.monde.copie(CADRE); self.monde.va(c, p); l.push(Rc::new(Anim::new(Geste::Transforme { cible: c, remplace: false, arc: 0.0, axe: [0.0, 0.0, 1.0] }, Some(CADRE)))); }
                if let Some(v) = a.nomme("added_anims") { for x in self.elements(&v)? { l.push(self.anime_de(&x)?); } }
                if l.is_empty() { return self.faute("move_camera attend au moins un réglage : phi, theta, zoom…"); }
                let regles = std::mem::take(&mut a.n);
                for x in &mut l { let mut b = Args { p: Vec::new(), n: regles.clone() }; let g = self.regle_anim((**x).clone(), &mut b)?; a.n = b.n; *x = Rc::new(g); }
                self.joue_plan(l, None)?;
            }
            "begin_ambient_camera_rotation" => { let v = self.place_nombre(a, "rate", 0.02)?; let k = match a.prend("about") { Some(k) => match &*self.chaine(&k)? { "phi" => PHI, "gamma" => GAMMA, _ => THETA }, None => THETA }; self.monde.orbite.retain(|x| x.0 != k); self.monde.orbite.push((k, v)); }
            "stop_ambient_camera_rotation" => { a.prend("about"); self.monde.orbite.retain(|x| x.0 > FOCALE); }
            "add_fixed_in_frame_mobjects" | "add_fixed_orientation_mobjects" | "remove_fixed_in_frame_mobjects" | "remove_fixed_orientation_mobjects" => {
                for k in ["use_static_center_func", "center_func"] { a.nomme(k); }
                let f = if n.starts_with("remove") { Fixe::Monde } else if n.contains("in_frame") { Fixe::Cadre } else { Fixe::Orientation };
                for i in self.objets(a)? { for j in self.monde.famille(i) { self.monde.m(j).fixe = f; } if f != Fixe::Monde && !self.monde.present(i) { self.monde.entre_en_scene(i); } }
            }
            "interactive_embed" | "setup" | "tear_down" => {}
            _ => return self.scene_decor(n, a),
        }
        Ok(Valeur::Rien)
    }
    fn orientation(&mut self, a: &mut Args) -> Res<Vec<(Id, f64)>> {
        let mut r = Vec::new();
        for (k, i) in [("phi", PHI), ("theta", THETA), ("gamma", GAMMA), ("zoom", ZOOM), ("focal_distance", FOCALE)] { let v = if matches!(k, "phi" | "theta") { a.prend(k) } else { a.nomme(k) }; if let Some(v) = v && !matches!(v, Valeur::Rien) { r.push((i, self.nombre(&v)?)); } }
        if !r.is_empty() { self.monde.espace = true; }
        Ok(r)
    }

    /// Ajoute un moment à la scène, puis passe à l'état de sa fin.
    pub fn joue_plan(&mut self, l: Vec<Rc<Anim>>, attente: Option<f64>) -> Res<()> {
        self.occupes.clear();
        for x in &l { self.fait_entrer(x); }
        self.suiveurs(None)?;
        let scene: Vec<Id> = (0..=LAMPE).chain(self.monde.racines.iter().flat_map(|r| self.monde.famille(*r))).collect();
        let suit = |m: &Monde, dt: bool| scene.iter().filter(|i| m.o(**i).suiveurs.iter().any(|s| s.1 == dt)).count();
        let (libres, reguliers) = (suit(&self.monde, false), suit(&self.monde, true));
        let pas = reguliers > 0 || (libres > 0 && !self.accorde()?);
        let mut anims = Vec::with_capacity(l.len());
        for x in &l { anims.push(self.prepare(x)?); }
        let pas = pas || self.irreguliere(&anims)?;
        let duree = attente.unwrap_or_else(|| l.iter().map(|x| x.duree).fold(0.0, f64::max));
        if self.temps + duree > DUREE_MAX { return self.faute("Cette scène dure plus de trente minutes."); }
        let vivant = !l.is_empty() || pas || !self.monde.orbite.is_empty();
        // À partir d'ici, tout changement d'une liste ou d'une variable partagée appartient à ce moment.
        self.histoire.ajoute(journal::prend());
        let mut plan = Plan { debut: self.temps, duree, avant: self.monde.clone(), anims, vivant, pas, tours: 1, moment: self.histoire.moments.len() };
        let mut cours = None;
        // Le nombre de rappels se mesure une fois, en cours de route et à la fin : chaque image le reprend ensuite.
        let mesure = vivant && !pas && libres > 1;
        if mesure { self.image(&plan, 0.38 * duree, &mut cours)?; plan.tours = self.rappels(1)?; }
        self.image(&plan, duree, &mut cours)?;
        if mesure { plan.tours = self.rappels(plan.tours)?; }
        for p in &plan.anims { self.acheve(p); }
        for p in &plan.anims { self.quitte(p)?; }
        self.occupes.clear();
        for _ in 0..plan.tours { self.suiveurs(None)?; }
        self.temps += duree;
        // Les étiquettes et les copies nées pendant ce moment, et que plus rien ne nomme, rendent leur place.
        let n0 = plan.avant.objets.len();
        if self.monde.objets.len() > n0 + 200 { self.menage(&plan.avant, &plan.anims); }
        if duree > 0.0 { self.plans.push(plan); }
        Ok(())
    }
    /// Vrai si la scène a les mêmes objets qu'en `avant`, avec la même valeur, le même style et le même tracé.
    fn inchange(&self, avant: &Monde) -> bool {
        let famille = |m: &Monde| -> Vec<Id> { (0..=LAMPE).chain(m.racines.iter().flat_map(|r| m.famille(*r))).collect() };
        let l = famille(avant);
        let vus = |a: Id, b: Id| jumeaux(avant, &self.monde, a, b);
        l == famille(&self.monde) && l.iter().all(|i| {
            let (x, y) = (avant.o(*i), self.monde.o(*i));
            semblables(x, y) && x.attributs.len() == y.attributs.len() && x.attributs.iter().zip(&y.attributs).all(|(p, q)| p.0 == q.0 && journal::semblable(&p.1, &q.1, &vus))
        }) && (Rc::ptr_eq(&avant.attributs, &self.monde.attributs) || (avant.attributs.len() == self.monde.attributs.len() && avant.attributs.iter().all(|(n, v)| self.monde.attributs.get(n).is_some_and(|w| journal::semblable(v, w, &vus)))))
    }
    /// Une animation de l'auteur qui se souvient de l'image d'avant ne peut pas être prise n'importe où : on la joue pas à pas.
    fn irreguliere(&mut self, anims: &[Preparee]) -> Res<bool> {
        if !anims.iter().any(Preparee::de_l_auteur) { return Ok(false); }
        let depart = self.monde.clone();
        let m = journal::marque();
        // La même image, atteinte par un détour puis tout droit.
        let mut images = Vec::new();
        for chemin in [&[0.3, 0.6][..], &[0.6]] {
            for t in chemin { for p in anims { self.joue(p, *t)?; } }
            images.push(std::mem::replace(&mut self.monde, depart.clone()));
            journal::defait(m);
        }
        let (x, y) = (&images[0], &images[1]);
        Ok(x.racines.len() != y.racines.len() || x.racines.iter().zip(&y.racines).any(|(a, b)| !jumeaux(x, y, *a, *b)))
    }
    /// Les suiveurs viennent d'être rappelés `tours` fois. Rend le nombre de rappels au bout duquel plus rien ne bouge.
    /// Il en faut plus d'un quand un objet en suit un autre placé après lui dans la scène.
    pub fn rappels(&mut self, tours: usize) -> Res<usize> {
        for n in tours..TOURS {
            let avant = self.monde.clone();
            let m = journal::marque();
            self.suiveurs(None)?;
            let monde = &self.monde;
            if self.inchange(&avant) && !journal::change_depuis(m, &|a, b| jumeaux(monde, &avant, a, b)) { return Ok(n); }
        }
        Ok(TOURS)
    }
    /// Met les suiveurs d'accord avant un moment. Un suiveur sans `dt` doit finir par donner deux fois le même dessin.
    /// Sinon il avance à chaque image : la scène revient à son départ, et on la joue pas à pas.
    fn accorde(&mut self) -> Res<bool> {
        let depart = self.monde.clone();
        let m = journal::marque();
        let n = self.rappels(1)?;
        if n == TOURS {
            self.monde = depart;
            journal::defait(m);
            self.avise("Un suiveur change l'objet à chaque image : il est joué à 60 images par seconde. Préférez une fonction de dt.");
            return Ok(false);
        }
        if n == 1 { self.monde = depart; journal::defait(m); }
        Ok(true)
    }

    fn pose_anims(&mut self, anims: &[Preparee], t: f64) -> Res<()> { for p in anims { let d = p.anim.duree; self.joue(p, if d > 0.0 { (t / d).min(1.0) } else { 1.0 })?; } Ok(()) }
    /// État de la scène `t` secondes après le début d'un plan. `cours` garde le dernier pas d'une simulation.
    pub fn image(&mut self, plan: &Plan, t: f64, cours: &mut Option<Cours>) -> Res<()> {
        self.brouillon = false;
        self.occupes = { let mut l = Vec::new(); for p in &plan.anims { p.anim.concernes(&mut l); } l.into_iter().filter(|(i, _)| *i > LAMPE).flat_map(|(i, _)| plan.avant.famille(i)).collect() };
        let libres: Vec<Id> = plan.anims.iter().filter(|p| matches!(p.anim.geste, Geste::Attend | Geste::Rappel(..) | Geste::Chemin(_))).filter_map(|p| p.anim.objet).collect();
        self.occupes.retain(|i| !libres.contains(i));
        if !plan.pas {
            journal::defait(0);
            self.monde = plan.avant.clone();
            self.pose_anims(&plan.anims, t)?;
            for (i, v) in plan.avant.orbite.clone() { self.monde.m(i).valeur += v * t; }
            for _ in 0..plan.tours { self.suiveurs(None)?; }
            return Ok(());
        }
        // Simulation : des pas égaux depuis le début du plan, quel que soit l'instant demandé.
        let but = (t / PAS + 1e-6).floor() as u64;
        let (mut k, m, marque) = match cours.take() { Some(c) if c.pas <= but => (c.pas, c.monde, c.marque), _ => (0, plan.avant.clone(), 0) };
        self.monde = m;
        journal::defait(marque);
        let n0 = plan.avant.objets.len();
        let reste = t - but as f64 * PAS;
        // Une trace encore vide part de la place d'avant le premier pas.
        if k == 0 { for i in self.monde.racines.iter().flat_map(|r| self.monde.famille(*r)).filter(|i| self.monde.o(*i).classe == "TracedPath" && self.monde.o(*i).points.is_empty()).collect::<Vec<_>>() { self.suit(i, Some(0.0))?; } }
        while k < but {
            k += 1;
            self.brouillon = k < but || reste > 1e-9;
            self.pose_anims(&plan.anims, k as f64 * PAS)?;
            self.suiveurs(Some(PAS))?;
            if self.monde.vivants() > n0 + 8000 { self.menage(&plan.avant, &plan.anims); }
        }
        self.brouillon = false;
        if journal::hauteur() > 2000 { journal::resserre(); }
        *cours = Some(Cours { pas: k, monde: self.monde.clone(), marque: journal::marque() });
        if reste > 1e-9 { self.pose_anims(&plan.anims, t)?; self.suiveurs(Some(reste))?; }
        Ok(())
    }
}
/// Même dessin : la même valeur, le même style et le même tracé.
fn semblables(x: &Objet, y: &Objet) -> bool { (x.valeur - y.valeur).abs() < 1e-9 && x.style == y.style && x.points.len() == y.points.len() && x.points.iter().zip(y.points.iter()).all(|(p, q)| crate::scene::geometrie::distance(*p, *q) < 1e-7) }
/// `a`, pris dans le premier monde, montre la même chose que `b`, pris dans le second, enfants compris.
fn jumeaux(ma: &Monde, mb: &Monde, a: Id, b: Id) -> bool {
    // L'un des deux peut être né entre les deux mondes : on le lit là où il existe.
    let (Some(x), Some(y)) = (ma.objets.get(a).or_else(|| mb.objets.get(a)), mb.objets.get(b).or_else(|| ma.objets.get(b))) else { return false };
    Rc::ptr_eq(x, y) && x.enfants.is_empty() || x.classe == y.classe && x.enfants.len() == y.enfants.len() && semblables(x, y) && x.enfants.iter().zip(&y.enfants).all(|(p, q)| jumeaux(ma, mb, *p, *q))
}
