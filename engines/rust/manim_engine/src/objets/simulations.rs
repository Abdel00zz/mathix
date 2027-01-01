//! Les simulations qu'une scène peut poser : corps, gaz, tissu, ondes, chaleur, réaction, mécanique quantique et fluide.
//! L'auteur donne le départ et les règles ; le calcul est fait par la caisse `simulation`, vérifiée contre des lois connues.
use crate::couleurs::{Couleur, Theme};
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::rapide::{Entree, Releve, Sortie};
use crate::langage::valeurs::{Valeur, vecteur};
use crate::scene::geometrie::{self as geo, P3};
use crate::scene::objet::{Donnees, Id, Maille};
use crate::scene::simulation::{Aspect, Champ, Grains, Lecture, Simulation};
use simulation::champ::{Bord, Chaleur, Grille, Onde, Reaction, Source};
use simulation::corps::Corps;
use simulation::fluide::{Fluide, Vue};
use simulation::gaz::Gaz;
use simulation::palette::{NOMS, Palette};
use simulation::quantique::{Paquet, Quantique};
use simulation::tissu::{Obstacle, Tissu};
use simulation::{Bobine, Hasard, Noyau};
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

pub const CLASSES: &[&str] = &["NBody", "HardGas", "Cloth", "WaveField", "HeatField", "ReactionField", "QuantumField", "FluidField"];
pub const METHODES: &[&str] = &["start", "stop", "run", "set_time", "get_time", "measure", "value_at", "position_of", "speed_of", "get_count"];
/// Une image toutes les soixantièmes de seconde : les pas de calcul en sont des parts entières.
const IMAGE: f64 = 1.0 / 60.0;
const CASES_MAX: usize = 400 * 400;
const GRAINS_MAX: usize = 20_000;
/// Opérations permises pour une mesure : l'auteur la demande pendant la lecture de la scène.
const MESURE_MAX: f64 = 8e9;

fn huit(c: Couleur) -> [u8; 3] { c.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8) }

/// Grille d'un champ et place du centre de ses cases.
struct Cadre { g: Grille, l: f64, h: f64 }
impl Cadre { fn ici(&self, c: usize) -> [f64; 2] { [((c % self.g.l) as f64 + 0.5) * self.g.pas - self.l / 2.0, ((c / self.g.l) as f64 + 0.5) * self.g.pas - self.h / 2.0] } }

impl Machine {
    pub fn simulations(&mut self, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let i = match n {
            "NBody" => self.corps(a)?,
            "HardGas" => self.gaz(a)?,
            "Cloth" => self.tissu(a)?,
            "WaveField" => self.onde(a)?,
            "HeatField" => self.chaleur(a)?,
            "ReactionField" => self.reaction(a)?,
            "QuantumField" => self.quantique(a)?,
            "FluidField" => self.fluide(a)?,
            _ => return Ok(None),
        };
        self.habille(i, a)?;
        Ok(Some(Valeur::Objet(i)))
    }

    /* ---------- ce que toutes partagent ---------- */
    fn pose_simulation(&mut self, classe: &'static str, noyau: Box<dyn Noyau>, trace: Option<(f64, usize)>, aspect: Aspect, taille: P3) -> Id {
        let mut b = Bobine::new(noyau);
        if let Some((duree, points)) = trace { b.trace(duree, points); }
        let mut o = self.vierge(classe, Simulation::coins(taille, matches!(aspect, Aspect::Champ(_))));
        (o.style.epaisseur, o.style.opacite_fond) = (0.0, 1.0);
        o.donnees = Donnees::Simulation(Rc::new(Simulation::new(b, aspect, taille)));
        self.monde.ajoute(o)
    }
    /// « cmap » : un nom, ou une liste de couleurs.
    fn palette(&mut self, a: &mut Args, claire: &str, sombre: &str) -> Res<Palette> {
        let defaut = if self.theme == Theme::Clair { claire } else { sombre };
        match a.nomme("cmap") {
            None | Some(Valeur::Rien) => Ok(Palette::nommee(defaut).unwrap_or_else(|| Palette::de(&[[0.0; 3], [1.0; 3]]))),
            Some(Valeur::Texte(s)) => match Palette::nommee(&s) { Some(p) => Ok(p), None => self.faute(format!("La palette « {s} » n'existe pas. Choisissez parmi {}, ou donnez une liste de couleurs.", NOMS.join(", "))) },
            Some(v) => { let l = self.couleurs(&v)?; if l.len() < 2 { return self.faute("« cmap » attend un nom de palette ou au moins deux couleurs."); } Ok(Palette::de(&l)) }
        }
    }
    fn positif(&self, a: &mut Args, nom: &str, defaut: f64) -> Res<f64> { let x = self.arg_nombre(a, nom, defaut)?; if x > 0.0 { Ok(x) } else { self.faute(format!("« {nom} » doit être positif.")) } }
    fn cadre_champ(&mut self, a: &mut Args, resolution: usize) -> Res<Cadre> {
        let (l, h) = (self.positif(a, "width", 8.0)?, self.positif(a, "height", 4.5)?);
        let n = match a.nomme("resolution") { Some(v) => self.compte(&v, 1000)?.max(8), None => resolution };
        let pas = l.max(h) / n as f64;
        let g = Grille { l: ((l / pas).round() as usize).max(4), h: ((h / pas).round() as usize).max(4), pas };
        if g.nb() > CASES_MAX { return self.faute(format!("Une grille compte {CASES_MAX} cases au plus : baissez « resolution ».")); }
        Ok(Cadre { g, l: g.l as f64 * pas, h: g.h as f64 * pas })
    }
    /// Une valeur par case : un nombre, une fonction de (x, y), ou une forme, qui vaut 1 à l'intérieur.
    fn cases(&mut self, v: Option<Valeur>, c: &Cadre, defaut: f64) -> Res<Vec<f64>> {
        let v = match v { None | Some(Valeur::Rien) => return Ok(vec![defaut; c.g.nb()]), Some(v) => v };
        if let Some(x) = v.nombre() { return Ok(vec![x; c.g.nb()]); }
        if let Valeur::Objet(i) = v { return Ok(self.dedans(i, c)); }
        let mut f = Releve::new(self, &v, &[Entree::Reel, Entree::Reel], Sortie::Brut);
        (0..c.g.nb()).map(|k| Ok(f.image(self, &c.ici(k))?.map_or(0.0, |p| p[0]))).collect()
    }
    /// Cases dont le centre est dans une forme fermée, ou dans l'une de celles d'un groupe.
    fn dedans(&self, i: Id, c: &Cadre) -> Vec<f64> {
        let mut r = vec![0.0; c.g.nb()];
        for t in self.monde.traces(i) {
            let p = &self.monde.o(t).points;
            let mut bords: Vec<[P3; 2]> = Vec::new();
            for s in geo::sous_chemins(p) {
                let mut l: Vec<P3> = p[s].chunks_exact(4).flat_map(|c| (0..12).map(|k| geo::bezier(c, f64::from(k) / 12.0))).collect();
                if let Some(q) = l.first().copied() { l.push(q); }
                bords.extend(l.windows(2).map(|w| [w[0], w[1]]));
            }
            // Ligne par ligne : un bord franchi change le compte de toutes les cases à sa droite.
            for j in 0..c.g.h {
                let y = c.ici(j * c.g.l)[1];
                let mut passe: Vec<(f64, i32)> = bords.iter().filter(|[p, q]| (p[1] <= y) != (q[1] <= y)).map(|[p, q]| (p[0] + (y - p[1]) / (q[1] - p[1]) * (q[0] - p[0]), if q[1] > p[1] { 1 } else { -1 })).collect();
                passe.sort_by(|a, b| a.0.total_cmp(&b.0));
                let (mut k, mut tour) = (0, 0);
                for i in 0..c.g.l { let x = c.ici(j * c.g.l + i)[0]; while k < passe.len() && passe[k].0 <= x { tour += passe[k].1; k += 1; } if tour != 0 { r[j * c.g.l + i] = 1.0; } }
            }
        }
        r
    }
    fn murs(&mut self, a: &mut Args, nom: &str, c: &Cadre) -> Res<Option<(Vec<bool>, [u8; 3])>> {
        let clair = self.theme == Theme::Clair;
        let teinte = match a.nomme("wall_color") { Some(v) => self.couleur(&v)?, None => if clair { [0.36, 0.42, 0.52] } else { [0.62, 0.68, 0.78] } };
        let v = a.nomme(nom);
        if matches!(v, None | Some(Valeur::Rien)) { return Ok(None); }
        Ok(Some((self.cases(v, c, 0.0)?.iter().map(|x| *x != 0.0).collect(), huit(teinte))))
    }
    fn bord_champ(&self, a: &mut Args, noms: [(&str, Bord); 3], defaut: Bord) -> Res<Bord> {
        let Some(v) = a.nomme("boundary") else { return Ok(defaut) };
        let s = self.chaine(&v)?;
        match noms.iter().find(|x| x.0 == &*s && !x.0.is_empty()) { Some(x) => Ok(x.1), None => self.faute(format!("« boundary » vaut {}.", noms.iter().filter(|x| !x.0.is_empty()).map(|x| format!("\"{}\"", x.0)).collect::<Vec<_>>().join(" ou "))) }
    }
    /// Un champ posé dans la scène : sa palette, ses bornes, son relief.
    #[allow(clippy::too_many_arguments)]
    fn pose_champ(&mut self, a: &mut Args, classe: &'static str, c: &Cadre, noyau: Box<dyn Noyau>, palette: Palette, bornes: [f64; 2], lecture: Lecture, murs: Option<(Vec<bool>, [u8; 3])>) -> Res<Id> {
        let bas = self.arg_nombre(a, "vmin", f64::NAN).unwrap_or(f64::NAN);
        let haut = self.arg_nombre(a, "vmax", f64::NAN).unwrap_or(f64::NAN);
        // Une borne donnée seule garde le zéro au milieu d'une échelle à deux sens.
        let haut = if haut.is_nan() { bornes[1] } else { haut };
        let bas = if !bas.is_nan() { bas } else if bornes[0] < 0.0 && bornes[0] == -bornes[1] { -haut } else { bornes[0] };
        if haut <= bas { return self.faute("« vmax » doit dépasser « vmin »."); }
        let relief = self.arg_nombre(a, "relief", 0.0)?;
        // Un carré du relief couvre un nombre entier de cases : un front raide y garde un bord droit.
        let saut = c.g.l.max(c.g.h).div_ceil(160);
        let (mut u, mut v) = ((c.g.l / saut).max(4), (c.g.h / saut).max(4));
        let pas = self.lignes(a, [u, v])?;
        if pas[0] > 0 { u = u.div_ceil(pas[0]) * pas[0]; }
        if pas[1] > 0 { v = v.div_ceil(pas[1]) * pas[1]; }
        let maille = Rc::new(Maille { u, v, pas, ..Maille::default() });
        let champ = Champ { l: c.g.l, h: c.g.h, palette, bornes: [bas, haut], lecture, relief, maille, murs, voile: self.arg_vrai(a, "transparent", false) };
        let i = self.pose_simulation(classe, noyau, None, Aspect::Champ(champ), [c.l, c.h, 0.0]);
        let clair = self.theme == Theme::Clair;
        let o = self.monde.m(i);
        o.facette = relief != 0.0;
        if pas != [0; 2] && relief != 0.0 { (o.style.trait_, o.style.epaisseur, o.style.opacite) = (if clair { [0.1, 0.16, 0.3] } else { [0.75, 0.82, 0.95] }, 1.4, 0.45); }
        Ok(i)
    }
    /// « grille=(12, 6) » : une ligne tous les tant de carrés.
    fn lignes(&mut self, a: &mut Args, n: [usize; 2]) -> Res<[usize; 2]> {
        let Some(g) = a.nomme("grille").filter(Valeur::vrai) else { return Ok([0; 2]) };
        let g = self.elements(&g)?;
        if g.len() != 2 { return self.faute("« grille » attend deux nombres de parts, comme (12, 6)."); }
        let mut pas = [0; 2];
        for k in 0..2 { let x = self.compte(&g[k], 200)?; if x > 0 { pas[k] = n[k].div_ceil(x); } }
        Ok(pas)
    }
    /// Une liste de points, ou un seul.
    fn grappe(&mut self, v: &Valeur) -> Res<Vec<P3>> {
        if let Valeur::Objet(_) = v { return Ok(vec![self.point(v)?]); }
        let l = self.elements(v)?;
        if l.first().is_some_and(|x| x.nombre().is_some()) { return Ok(vec![self.point(v)?]); }
        if l.len() > GRAINS_MAX { return self.faute(format!("Une simulation compte {GRAINS_MAX} grains au plus.")); }
        l.iter().map(|x| self.point(x)).collect()
    }
    /// Un nombre pour tous, ou un par grain.
    fn un_par_grain(&mut self, v: Option<Valeur>, n: usize, defaut: f64, nom: &str) -> Res<Vec<f64>> {
        let v = match v { None | Some(Valeur::Rien) => return Ok(vec![defaut; n]), Some(v) => v };
        if v.nombre().is_some() { return Ok(vec![self.nombre(&v)?; n]); }
        let l = self.elements(&v)?.iter().map(|x| self.nombre(x)).collect::<Res<Vec<_>>>()?;
        if l.len() != n { return self.faute(format!("« {nom} » compte {} valeurs pour {n} grains.", l.len())); }
        Ok(l)
    }
    /// Teintes des grains : « colors » en répartit une liste, « cmap » suit la vitesse, sinon tous ont la couleur de l'objet.
    fn grains(&mut self, a: &mut Args, n: usize, rayons: Vec<f64>, vite: f64, colore: bool) -> Res<Grains> {
        let teintes = match a.nomme("colors") { Some(v) => { let l = self.couleurs(&v)?; (0..n).map(|k| huit(if l.len() == n { l[k] } else { super::formes::degrade(&l, k as f64 / (n.max(2) - 1) as f64) })).collect() } None => Vec::new() };
        let palette = if teintes.is_empty() && (colore || a.n.iter().any(|x| &*x.0 == "cmap")) { let p = self.palette(a, "plum", "ember")?; Some((p, self.arg_nombre(a, "vmax", vite)?.max(1e-9))) } else { None };
        Ok(Grains { rayons, teintes, palette, billes: self.arg_vrai(a, "shaded", self.monde.espace), trace: 0.0 })
    }

    /* ---------- corps ---------- */
    fn corps(&mut self, a: &mut Args) -> Res<Id> {
        let v = a.prend("positions").unwrap_or(Valeur::Rien);
        let g = self.arg_nombre(a, "G", 1.0)?;
        let adouci = self.arg_nombre(a, "softening", f64::NAN).unwrap_or(f64::NAN);
        let petits = match a.nomme("substeps") { Some(v) => self.compte(&v, 200)?.max(1), None => if matches!(&v, Valeur::Texte(s) if &**s != "figure_eight") { 1 } else { 4 } };
        let dt = IMAGE / petits as f64;
        let mut c = if let Valeur::Texte(nom) = &v {
            let n = match a.nomme("count") { Some(v) => self.compte(&v, GRAINS_MAX)?.max(3), None => 1500 };
            let r = self.positif(a, "radius_of_disk", 3.0)?;
            let graine = self.arg_nombre(a, "seed", 1.0)? as u64;
            match &**nom {
                "galaxy" => galaxies(&[Disque { n, r, centre: [0.0; 3], v: [0.0; 3], penche: 0.0, sens: 1.0 }], g, graine, dt),
                "collision" => galaxies(&[Disque { n: n / 2, r: 0.55 * r, centre: [-r, 0.35 * r, 0.0], v: [0.32, -0.08, 0.0], penche: 0.5, sens: 1.0 }, Disque { n: n - n / 2, r: 0.55 * r, centre: [r, -0.35 * r, 0.0], v: [-0.32, 0.08, 0.0], penche: -0.7, sens: 1.0 }], g, graine, dt),
                "figure_eight" => { let k = r / 1.08; let (p, w) = ([0.970_004_36 * k, -0.243_087_53 * k, 0.0], [-0.932_407_37, -0.864_731_46]); let e = (g / k).sqrt(); Corps::new(vec![p, p.map(|x| -x), [0.0; 3]], vec![[-w[0] / 2.0 * e, -w[1] / 2.0 * e, 0.0], [-w[0] / 2.0 * e, -w[1] / 2.0 * e, 0.0], [w[0] * e, w[1] * e, 0.0]], vec![1.0; 3], g, 0.0, dt) }
                _ => return self.faute(format!("Le départ « {nom} » n'existe pas : \"galaxy\", \"collision\", \"figure_eight\", ou une liste de positions.")),
            }
        } else {
            let l = self.grappe(&v)?;
            let n = l.len();
            if n == 0 { return self.faute("NBody attend une liste de positions, ou un départ comme \"galaxy\"."); }
            let vitesses = match a.prend("velocities") { Some(v) if !matches!(v, Valeur::Rien) => self.grappe(&v)?, _ => vec![[0.0; 3]; n] };
            if vitesses.len() != n { return self.faute(format!("« velocities » compte {} vitesses pour {n} corps.", vitesses.len())); }
            let m = a.prend("masses");
            let masses = self.un_par_grain(m, n, 1.0, "masses")?;
            if masses.iter().any(|m| *m <= 0.0) { return self.faute("Une masse est un nombre positif."); }
            Corps::new(l, vitesses, masses, g, 0.0, dt)
        };
        if adouci.is_finite() { c.adouci = adouci.max(0.0); } else if c.adouci == 0.0 && c.lieux.len() > 3 { c.adouci = 0.02; }
        let n = c.lieux.len();
        if let Some(q) = a.nomme("charges") { let q = self.un_par_grain(Some(q), n, 0.0, "charges")?; if n > 1200 { return self.faute("Des charges se calculent deux à deux : 1200 au plus."); } c.charges = Some(q); }
        let plus_lourd = c.masses.iter().copied().fold(0.0, f64::max);
        // Sans réglage, un corps plus lourd paraît plus gros, sans que le plus léger disparaisse.
        let r = if n > 300 { 0.022 } else { 0.08 };
        let rayons = match a.nomme("radius") { Some(v) => self.un_par_grain(Some(v), n, r, "radius")?, None => c.masses.iter().map(|m| r * (m / plus_lourd).cbrt().max(if n > 300 { 0.9 } else { 0.4 })).collect() };
        let vite = 1.3 * (c.vitesses.iter().map(|v| v.iter().map(|x| x * x).sum::<f64>()).sum::<f64>() / n as f64).sqrt();
        let etendue = c.lieux.iter().flatten().fold(0.05f64, |m, x| m.max(x.abs()));
        let plat = c.lieux.iter().chain(&c.vitesses).all(|p| p[2] == 0.0);
        let mut aspect = self.grains(a, n, rayons, vite, n > 300)?;
        let duree = self.arg_nombre(a, "trail", 0.0)?.max(0.0);
        let fin = self.arg_nombre(a, "trail_width", 2.5)?;
        if duree > 0.0 && n > 400 { self.avise("Au-delà de 400 corps, les traînées ne sont pas dessinées."); } else if duree > 0.0 { aspect.trace = fin; }
        let trace = (aspect.trace > 0.0).then_some((duree, 90));
        Ok(self.pose_simulation("NBody", Box::new(c), trace, Aspect::Grains(aspect), [2.0 * etendue, 2.0 * etendue, if plat { 0.0 } else { 2.0 * etendue }]))
    }
    fn gaz(&mut self, a: &mut Args) -> Res<Id> {
        let v = a.prend("count").unwrap_or(Valeur::Ent(300));
        let n = self.compte(&v, GRAINS_MAX)?.max(1);
        let boite = [self.positif(a, "width", 6.0)?, self.positif(a, "height", 4.0)?, self.arg_nombre(a, "depth", 0.0)?.max(0.0)];
        let r = self.positif(a, "radius", if n > 1000 { 0.03 } else { 0.06 })?;
        let t = self.positif(a, "temperature", 1.0)?;
        let graine = self.arg_nombre(a, "seed", 1.0)? as u64;
        let pesanteur = self.arg_nombre(a, "gravity", 0.0)?;
        let petits = match a.nomme("substeps") { Some(v) => self.compte(&v, 200)?.max(1), None => ((4.0 * t.sqrt() * IMAGE / r).ceil() as usize).clamp(2, 40) };
        // « start » : la part de la boîte occupée au départ.
        let part = match a.nomme("start") { Some(v) => match &*self.chaine(&v)? { "left" => Some(0), "bottom" => Some(1), "all" => None, _ => return self.faute("« start » vaut \"all\", \"left\" ou \"bottom\".") }, None => None };
        let mut depart = boite;
        if let Some(k) = part { depart[k] /= 2.0; }
        let Some(mut g) = Gaz::remplit(depart, r, n, t, graine, IMAGE / petits as f64) else { return self.faute(format!("{n} billes de rayon {r} ne tiennent pas dans cette boîte.")) };
        if let Some(k) = part { for p in &mut g.lieux { p[k] -= boite[k] / 4.0; } g.boite = boite; }
        g.pesanteur = pesanteur;
        let deux = a.nomme("sides");
        let mut aspect = self.grains(a, n, vec![r; n], 2.6 * t.sqrt(), deux.is_none())?;
        if let Some(v) = deux { let l = self.couleurs(&v)?; if l.len() != 2 { return self.faute("« sides » attend deux couleurs : celle des billes de gauche, puis celle des billes de droite."); } // La gauche et la droite de ce que le gaz occupe au départ.
            let milieu = if part == Some(0) { -boite[0] / 4.0 } else { 0.0 };
            (aspect.teintes, aspect.palette) = (g.lieux.iter().map(|p| huit(l[usize::from(p[0] > milieu)])).collect(), None); }
        Ok(self.pose_simulation("HardGas", Box::new(g), None, Aspect::Grains(aspect), boite))
    }
    fn tissu(&mut self, a: &mut Args) -> Res<Id> {
        if !self.monde.espace { self.avise("Cet objet est dans l'espace : écrivez class … (ThreeDScene) pour régler la caméra."); }
        let (l, h) = (self.positif(a, "width", 4.0)?, self.positif(a, "height", 3.0)?);
        let n = match a.nomme("resolution") { Some(v) => self.compte(&v, 120)?.max(4), None => 36 };
        let pas = l.max(h) / n as f64;
        let (u, v) = (((l / pas).round() as usize).max(2), ((h / pas).round() as usize).max(2));
        let couche = match a.nomme("orientation") { Some(v) => match &*self.chaine(&v)? { "horizontal" => true, "vertical" => false, _ => return self.faute("« orientation » vaut \"vertical\" ou \"horizontal\".") }, None => false };
        // « center » : où le tissu commence. L'obstacle et le sol gardent les repères de la scène.
        let centre = self.arg_point(a, "center", [0.0; 3])?;
        let place = |i: usize, j: usize| { let (x, y) = ((i as f64 / u as f64 - 0.5) * l, (j as f64 / v as f64 - 0.5) * h); geo::plus(centre, if couche { [x, y, 0.0] } else { [x, 0.0, y] }) };
        let mut tenus = vec![false; (u + 1) * (v + 1)];
        let nom = match a.nomme("pins") { Some(Valeur::Texte(s)) => Some(s), None => Some("top".into()), Some(Valeur::Rien) => Some("none".into()), Some(f) => {
            // Une fonction de (x, y), dans le plan du tissu, dit quels points sont tenus.
            let mut r = Releve::new(self, &f, &[Entree::Reel, Entree::Reel], Sortie::Brut);
            for i in 0..=u { for j in 0..=v { tenus[i * (v + 1) + j] = r.image(self, &[(i as f64 / u as f64 - 0.5) * l, (j as f64 / v as f64 - 0.5) * h])?.is_some_and(|p| p[0] != 0.0); } }
            None
        } };
        if let Some(nom) = nom { for i in 0..=u { for j in 0..=v { tenus[i * (v + 1) + j] = match &*nom { "top" => j == v, "left" => i == 0, "corners" => (i == 0 || i == u) && (j == v || (couche && j == 0)), "none" => false, _ => return self.faute("« pins » vaut \"top\", \"left\", \"corners\", \"none\", ou une fonction de (x, y).") }; } } }
        let souplesse = self.arg_nombre(a, "softness", 1e-7)?.clamp(0.0, 1e-2);
        let mut t = Tissu::new(u, v, place, |i, j| tenus[i * (v + 1) + j], souplesse, IMAGE);
        t.pesanteur = [0.0, 0.0, -self.arg_nombre(a, "gravity", 9.81)?];
        t.vent = self.arg_point(a, "wind", [0.0; 3])?;
        t.frein = self.arg_nombre(a, "drag", 0.4)?.max(0.0);
        if let Some(v) = a.nomme("substeps") { t.petits = self.compte(&v, 100)?.max(1); }
        if let Some(v) = a.nomme("floor").filter(|v| !matches!(v, Valeur::Rien)) { t.sol = Some(self.nombre(&v)?); }
        if let Some(v) = a.nomme("sphere") { let e = self.elements(&v)?; if e.len() != 2 { return self.faute("« sphere » attend un centre et un rayon : (ORIGIN, 1)."); } let (centre, rayon) = (self.point(&e[0])?, self.nombre(&e[1])?); t.obstacles.push(Obstacle { centre, rayon: rayon + 0.02 }); }
        let c = self.teinte("BLUE_D");
        let verso = match a.nomme("verso") { Some(v) if v.vrai() => Some(self.couleur(&v)?), _ => None };
        let m = Maille { u, v, pas: self.lignes(a, [u, v])?, contour: self.arg_nombre(a, "contour", 1.6)?.max(0.0), verso, ..Maille::default() };
        let i = self.pose_simulation("Cloth", Box::new(t), None, Aspect::Tissu(Rc::new(m)), if couche { [l, h, 0.0] } else { [l, 0.0, h] });
        let o = self.monde.m(i);
        o.facette = true;
        (o.style.fond, o.style.trait_, o.style.opacite, o.style.epaisseur) = (c, crate::couleurs::melange(c, [0.0; 3], 0.45), 0.7, 1.2);
        Ok(i)
    }

    /* ---------- champs ---------- */
    fn onde(&mut self, a: &mut Args) -> Res<Id> {
        let c = self.cadre_champ(a, 200)?;
        let v = a.prend("initial");
        let depart = self.cases(v, &c, 0.0)?;
        let v = a.nomme("velocity");
        let elan: Vec<f32> = if v.is_some() { self.cases(v, &c, 0.0)?.iter().map(|x| *x as f32).collect() } else { Vec::new() };
        let v = a.nomme("speed");
        let mut vitesse = self.cases(v, &c, 2.0)?;
        let murs = self.murs(a, "walls", &c)?;
        if let Some((m, _)) = &murs { for (v, m) in vitesse.iter_mut().zip(m) { if *m { *v = 0.0; } } }
        if vitesse.iter().all(|v| *v <= 0.0) { return self.faute("« speed » doit être positive quelque part."); }
        let bord = self.bord_champ(a, [("absorb", Bord::Absorbant), ("fixed", Bord::Fixe), ("free", Bord::Libre)], Bord::Absorbant)?;
        let amorti = self.arg_nombre(a, "damping", 0.0)?.max(0.0);
        let mut o = Onde::new(c.g, depart.iter().map(|x| *x as f32).collect(), &elan, &vitesse, bord, amorti, IMAGE);
        let (f, force) = (self.positif(a, "frequency", 1.5)?, self.arg_nombre(a, "amplitude", 1.0)?);
        let mut haut = depart.iter().fold(0.0f64, |m, x| m.max(x.abs()));
        if let Some(v) = a.nomme("sources") {
            let mut pose = |cases: &mut dyn Iterator<Item = usize>, phase: f64| for case in cases { o.sources.push(Source { case, frequence: f, amplitude: force, phase }); };
            if let Valeur::Texte(cote) = &v {
                // Une onde plane entre par un côté.
                let (l, h) = (c.g.l, c.g.h);
                match &**cote { "left" => pose(&mut (0..h).map(|j| j * l + 1), 0.0), "right" => pose(&mut (0..h).map(|j| j * l + l - 2), 0.0), "bottom" => pose(&mut (0..l).map(|i| l + i), 0.0), "top" => pose(&mut (0..l).map(|i| (h - 2) * l + i), 0.0), _ => return self.faute("« sources » vaut \"left\", \"right\", \"bottom\", \"top\", ou une liste de points.") }
                haut = haut.max(1.1 * force.abs());
            } else {
                let l = self.grappe(&v)?;
                let v = a.nomme("phases");
                let phases = self.un_par_grain(v, l.len(), 0.0, "phases")?;
                let r = self.arg_nombre(a, "source_radius", 0.12)?.max(0.75 * c.g.pas);
                for (p, phase) in l.iter().zip(phases) { pose(&mut (0..c.g.nb()).filter(|k| { let q = c.ici(*k); (q[0] - p[0]).hypot(q[1] - p[1]) <= r }), phase); }
                haut = haut.max(0.6 * force.abs());
            }
        }
        let p = self.palette(a, "redblue", "night")?;
        let haut = if haut > 0.0 { haut } else { 1.0 };
        self.pose_champ(a, "WaveField", &c, Box::new(o), p, [-haut, haut], Lecture::Nombre, murs)
    }
    fn chaleur(&mut self, a: &mut Args) -> Res<Id> {
        let c = self.cadre_champ(a, 160)?;
        let v = a.prend("initial");
        let depart = self.cases(v, &c, 0.0)?;
        let d = self.positif(a, "diffusivity", 0.2)?;
        let v = a.nomme("held");
        let tenues: Vec<bool> = self.cases(v, &c, 0.0)?.iter().map(|x| *x != 0.0).collect();
        let bord = self.bord_champ(a, [("insulated", Bord::Libre), ("cold", Bord::Fixe), ("", Bord::Libre)], Bord::Libre)?;
        let (bas, haut) = depart.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(b, h), x| (b.min(*x), h.max(*x)));
        let bas = if bord == Bord::Fixe { bas.min(0.0) } else { bas };
        let p = self.palette(a, "heat", "inferno")?;
        self.pose_champ(a, "HeatField", &c, Box::new(Chaleur::new(c.g, depart, d, tenues, bord, IMAGE)), p, [bas, if haut > bas { haut } else { bas + 1.0 }], Lecture::Nombre, None)
    }
    fn reaction(&mut self, a: &mut Args) -> Res<Id> {
        let c = self.cadre_champ(a, 192)?;
        let graines = match a.prend("initial") {
            None | Some(Valeur::Rien) => {
                // Quelques taches au hasard, toujours les mêmes pour une même graine.
                let mut h = Hasard(self.arg_nombre(a, "seed", 1.0)? as u64);
                let l: Vec<[f64; 2]> = (0..12).map(|_| [(h.uniforme() - 0.5) * c.l, (h.uniforme() - 0.5) * c.h]).collect();
                (0..c.g.nb()).map(|k| { let p = c.ici(k); if l.iter().any(|q| (p[0] - q[0]).abs().max((p[1] - q[1]).abs()) < 4.0 * c.g.pas) { 0.5 } else { 0.0 } }).collect()
            }
            v => self.cases(v, &c, 0.0)?,
        };
        let (f, k) = (self.arg_nombre(a, "feed", 0.037)?, self.arg_nombre(a, "kill", 0.06)?);
        let rythme = self.positif(a, "rate", 900.0)?.min(6000.0);
        let r = Reaction::new(c.g, graines.iter().map(|x| *x as f32).collect(), f, k, (rythme * IMAGE).ceil() / IMAGE);
        let p = self.palette(a, "sky", "ocean")?;
        self.pose_champ(a, "ReactionField", &c, Box::new(r), p, [0.02, 0.36], Lecture::Nombre, None)
    }
    fn quantique(&mut self, a: &mut Args) -> Res<Id> {
        let c = self.cadre_champ(a, 200)?;
        let (centres, elans) = (a.prend("center").unwrap_or_else(|| vecteur([-c.l / 4.0, 0.0, 0.0])), a.prend("momentum").unwrap_or_else(|| vecteur([4.0, 0.0, 0.0])));
        let (centres, elans) = (self.grappe(&centres)?, self.grappe(&elans)?);
        if centres.len() != elans.len() { return self.faute("Donnez autant d'élans (« momentum ») que de centres (« center »)."); }
        let largeur = self.positif(a, "packet_width", 0.5)?;
        let paquets: Vec<Paquet> = centres.iter().zip(&elans).map(|(c, e)| Paquet { centre: [c[0], c[1]], elan: [e[0], e[1]], largeur }).collect();
        let murs = self.murs(a, "walls", &c)?;
        let v = a.nomme("potential");
        let mut potentiel = self.cases(v, &c, 0.0)?;
        if let Some((m, _)) = &murs { for (v, m) in potentiel.iter_mut().zip(m) { if *m { *v = f64::INFINITY; } } }
        let lecture = match a.nomme("show") { Some(v) => match &*self.chaine(&v)? { "density" => Lecture::Module, "phase" => Lecture::Phase, "real" => Lecture::Reelle, _ => return self.faute("« show » vaut \"density\", \"phase\" ou \"real\".") }, None => Lecture::Module };
        let vif = elans.iter().fold(1.0f64, |m, e| m.max(e[0].hypot(e[1])));
        let petits = (IMAGE * vif * vif / 0.12).ceil().clamp(2.0, 24.0);
        let q = Quantique::new(c.g, |k| c.ici(k), &paquets, potentiel, IMAGE / petits);
        // Le plus haut de l'onde au départ ; elle s'étale ensuite, et la racine carrée garde visible ce qui faiblit.
        let haut = 1.0 / (TAU * largeur * largeur * paquets.len() as f64);
        let (p, bornes) = match lecture { Lecture::Phase => (Palette::cyclique(), [0.0, 0.5 * haut]), Lecture::Reelle => (self.palette(a, "redblue", "night")?, [-haut.sqrt(), haut.sqrt()]), _ => (self.palette(a, "sky", "ocean")?, [0.0, 0.6 * haut]) };
        self.pose_champ(a, "QuantumField", &c, Box::new(q), p, bornes, lecture, murs)
    }
    fn fluide(&mut self, a: &mut Args) -> Res<Id> {
        let c = self.cadre_champ(a, 240)?;
        let v = a.prend("obstacle");
        if let Some(v) = v { a.n.push(("obstacle".into(), v)); }
        let murs = self.murs(a, "obstacle", &c)?;
        let plein = murs.as_ref().map_or_else(|| vec![false; c.g.nb()], |m| m.0.clone());
        // La taille qui compte pour le nombre de Reynolds : la hauteur de l'obstacle.
        let haut = { let l: Vec<usize> = (0..c.g.h).filter(|j| plein[j * c.g.l..(j + 1) * c.g.l].contains(&true)).collect(); match (l.first(), l.last()) { (Some(a), Some(b)) => (b - a + 1) as f64 * c.g.pas, _ => c.h / 4.0 } };
        let long = self.positif(a, "length", haut)?;
        let (re, u) = (self.positif(a, "reynolds", 150.0)?, self.positif(a, "speed", 2.0)?);
        // Vitesse du réseau : assez petite pour que le fluide reste incompressible.
        let entree = 0.09;
        let viscosite = entree * (long / c.g.pas) / re;
        if viscosite < 0.0012 { return self.faute(format!("Ce nombre de Reynolds est trop grand pour cette grille : {:.0} au plus, ou augmentez « resolution ».", entree * (long / c.g.pas) / 0.0012)); }
        let rythme = u / (entree * c.g.pas);
        let vue = match a.nomme("show") { Some(v) => match &*self.chaine(&v)? { "vorticity" => Vue::Tourbillons, "speed" => Vue::Vitesse, _ => return self.faute("« show » vaut \"vorticity\" ou \"speed\".") }, None => Vue::Tourbillons };
        let parois = self.arg_vrai(a, "channel", false);
        let (l, h) = (c.l, c.h);
        // Un léger travers au départ : les tourbillons naissent plus tôt.
        let depart = |k: usize| { let p = c.ici(k); [entree, 0.12 * entree * (2.0 * PI * p[0] / l * 3.0).sin() * (PI * (p[1] / h + 0.5)).sin()] };
        let f = Fluide::new(c.g, plein, entree, viscosite, (rythme * IMAGE).ceil() / IMAGE, parois, depart, vue);
        let (p, bornes) = if vue == Vue::Vitesse { (self.palette(a, "sky", "ember")?, [0.0, 1.7 * entree]) } else { let w = 3.0 * entree / (long / c.g.pas); (self.palette(a, "redblue", "night")?, [-w, w]) };
        self.pose_champ(a, "FluidField", &c, Box::new(f), p, bornes, Lecture::Nombre, murs)
    }

    /* ---------- méthodes ---------- */
    pub fn methode_simulation(&mut self, i: Id, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        let Donnees::Simulation(s) = self.monde.o(i).donnees.clone() else { return Ok(None) };
        let t = self.monde.o(i).valeur;
        match n {
            // L'heure de la simulation avance avec celle de la scène, sans animation à écrire.
            "start" => { let v = self.place_nombre(a, "speed", 1.0)?; self.monde.orbite.retain(|x| x.0 != i); self.monde.orbite.push((i, v)); }
            "stop" => self.monde.orbite.retain(|x| x.0 != i),
            "run" => { let d = self.place_nombre(a, "seconds", 1.0)?; self.monde.m(i).valeur = (t + d).max(0.0); }
            "set_time" => { let t = self.place_nombre(a, "time", 0.0)?; self.monde.m(i).valeur = t.max(0.0); }
            "get_time" => return Ok(Some(Valeur::Reel(t))),
            "get_count" => return Ok(Some(Valeur::Ent(match &s.aspect { Aspect::Grains(g) => g.rayons.len(), Aspect::Champ(c) => c.l * c.h, Aspect::Tissu(m) => (m.u + 1) * (m.v + 1) } as i64))),
            "measure" => {
                let v = a.prend("name").unwrap_or(Valeur::Rien);
                let nom = self.chaine(&v)?;
                self.mesurable(&s, t)?;
                return match s.mesure(t, &nom) { Some(x) => Ok(Some(Valeur::Reel(x))), None => self.faute(format!("Cette simulation ne mesure pas « {nom} », mais {}.", s.mesures().join(", "))) };
            }
            "value_at" => {
                let v = a.prend("point").unwrap_or(Valeur::Rien);
                let p = self.point(&v)?;
                let Aspect::Champ(c) = &s.aspect else { return self.faute("« value_at » se demande à un champ : ondes, chaleur, réaction, quantique ou fluide.") };
                self.mesurable(&s, t)?;
                let q = s.repere(&self.monde.o(i).points).retour(p);
                s.a(t);
                return Ok(Some(Valeur::Reel(c.entre(&s.sortie.borrow(), q[0] / s.taille[0] + 0.5, q[1] / s.taille[1] + 0.5))));
            }
            "position_of" | "speed_of" => {
                let v = a.prend("index").unwrap_or(Valeur::Ent(0));
                let pas = match &s.aspect { Aspect::Grains(_) => 4, Aspect::Tissu(_) => 3, Aspect::Champ(_) => return self.faute(format!("« {n} » se demande à des corps, à un gaz ou à un tissu.")) };
                self.mesurable(&s, t)?;
                s.a(t);
                let l = s.sortie.borrow();
                let k = self.rang(&v, l.len() / pas)? * pas;
                if n == "speed_of" { if pas == 3 { return self.faute("« speed_of » se demande à des corps ou à un gaz."); } return Ok(Some(Valeur::Reel(f64::from(l[k + 3])))); }
                return Ok(Some(vecteur(s.repere(&self.monde.o(i).points).place([0, 1, 2].map(|x| f64::from(l[k + x]))))));
            }
            _ => return Ok(None),
        }
        Ok(Some(Valeur::Objet(i)))
    }
    /// Lire un nombre dans une simulation oblige à la calculer pendant la lecture de la scène : pas plus de quelques secondes.
    fn mesurable(&self, s: &Simulation, t: f64) -> Res<()> { if s.cout(t) > MESURE_MAX { return self.faute("Lire cette simulation demande trop de calculs à cet instant : baissez « resolution », ou lisez-la plus tôt."); } Ok(()) }
}

/// Un disque d'étoiles autour d'un centre lourd.
struct Disque { n: usize, r: f64, centre: P3, v: P3, penche: f64, sens: f64 }
/// Galaxies en équilibre : chaque étoile part à la vitesse qui la garderait sur un cercle.
fn galaxies(l: &[Disque], g: f64, graine: u64, dt: f64) -> Corps {
    let mut h = Hasard(graine);
    let (mut lieux, mut vitesses, mut masses) = (Vec::new(), Vec::new(), Vec::new());
    for d in l {
        let (mut p, mut m) = (vec![[0.0; 3]], vec![1.0]);
        for _ in 1..d.n {
            // Densité en exp(-3 r / R), coupée au bord.
            let r = loop { let r = d.r * h.uniforme(); if h.uniforme() < 3.0 * std::f64::consts::E * r / d.r * (-3.0 * r / d.r).exp() && r > 0.04 * d.r { break r; } };
            let t = TAU * h.uniforme();
            p.push([r * t.cos(), r * t.sin(), 0.015 * d.r * h.normal()]);
            m.push(0.6 / d.n as f64);
        }
        let c = Corps::new(p.clone(), vec![[0.0; 3]; d.n], m.clone(), g, 0.03 * d.r, dt).accelerations();
        let tourne = |q: P3| { let (s, k) = d.penche.sin_cos(); [q[0], k * q[1] - s * q[2], s * q[1] + k * q[2]] };
        for (q, f) in p.iter().zip(&c) {
            let r = q[0].hypot(q[1]);
            let v = if r > 0.0 { (-(f[0] * q[0] + f[1] * q[1])).max(0.0).sqrt() } else { 0.0 };
            let s = 0.05 * v;
            let w = if r > 0.0 { [d.sens * -v * q[1] / r + s * h.normal(), d.sens * v * q[0] / r + s * h.normal(), 0.0] } else { [0.0; 3] };
            lieux.push(geo::plus(tourne(*q), d.centre));
            vitesses.push(geo::plus(tourne(w), d.v));
        }
        masses.extend(m);
    }
    let r = l.iter().map(|d| d.r).fold(0.0, f64::max);
    Corps::new(lieux, vitesses, masses, g, 0.03 * r, dt)
}
