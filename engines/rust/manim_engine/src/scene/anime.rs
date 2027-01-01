//! Les animations. Chacune se prépare une fois, sur le monde du début, puis donne l'image de n'importe quelle
//! part `t` de son temps sans rien garder de l'image d'avant : sauter, reculer et lire donnent le même dessin.
use super::allures::{Allure, double, lineaire};
use super::geometrie::{self as geo, O, P3, fois, moins, plus};
use super::objet::{Arbre, Donnees, Id, Maille, Monde, Nuage, Objet};
use crate::couleurs::{Couleur, melange};
use crate::langage::interprete::{Machine, Res};
use crate::langage::rapide::{Entree, Releve, Sortie};
use crate::langage::valeurs::{Instance, Valeur};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Paliers { Cumule, UnParUn }

#[derive(Clone)]
pub enum Geste {
    Attend,
    /// Create : le crayon suit le tracé.
    Trace,
    /// DrawBorderThenFill et Write : le contour, puis l'encre.
    Ecrit,
    Paliers(Paliers),
    Fondu { entre: bool, decale: P3, echelle: f64, vers: Option<P3> },
    Grandit { point: P3, angle: f64, couleur: Option<Couleur> },
    Transforme { cible: Id, remplace: bool, arc: f64, axe: P3 },
    /// Passage d'une formule à une autre, terme à terme.
    Termes { cible: Id, paires: Vec<(Id, Id)>, arc: f64 },
    /// FadeTransform : l'un s'efface dans l'autre, tous deux portés de la première place à la seconde.
    FonduVers { cible: Id, etire: bool },
    Tourne { angle: f64, axe: P3, point: Option<P3> },
    Chemin(Id),
    /// Morceau de tracé qui passe : sa longueur, et celle du plus long quand plusieurs passent ensemble.
    Eclair(f64, f64),
    Indique { echelle: f64, couleur: Option<Couleur> },
    Secoue { echelle: f64, angle: f64, fois: f64 },
    Onde { pousse: P3, largeur: f64, x0: f64, x1: f64 },
    Clignote(f64),
    /// Homotopie ; `true` : seuls les sommets la suivent, puis le tracé est lissé.
    Homotopie(Valeur, bool),
    /// PhaseFlow : chaque point est porté par un champ pendant cette durée.
    Flot(Valeur, f64),
    /// TransformAnimations : d'une animation à une autre, toutes deux en train de se jouer.
    Passe(Rc<Anim>, Rc<Anim>),
    /// Places occupées l'une après l'autre : un curseur suit les lettres.
    Places(Rc<Vec<P3>>),
    /// UpdateFromAlphaFunc, UpdateFromFunc : la fonction reçoit l'objet, et la part du temps si `true`.
    Rappel(Valeur, bool),
    Compte(f64),
    /// Animation écrite par l'auteur, et celle du moteur dont elle descend.
    Auteur(Rc<Instance>, Rc<Anim>),
    Groupe { anims: Vec<Rc<Anim>>, succession: bool },
}

#[derive(Clone)]
pub struct Anim {
    pub geste: Geste,
    pub objet: Option<Id>,
    pub duree: f64,
    pub allure: Allure,
    /// Décalage entre un sous-objet et le suivant, en part de leur durée.
    pub lag: f64,
    pub inverse: bool,
    pub retire: bool,
    pub introduit: bool,
}

/// Deux objets mis en correspondance ; `id` manque pour un figurant créé le temps du passage.
pub struct Noeud { id: Option<Id>, a: Rc<Objet>, b: Rc<Objet>, enfants: Vec<Noeud> }

enum Etat {
    Rien,
    Famille(Vec<(Id, Rc<Objet>)>, P3),
    Passage(Noeud, usize),
    Termes(Vec<(Noeud, usize)>, Vec<(Id, Rc<Objet>)>, Vec<Rc<Objet>>),
    /// Départ, arrivée, et l'encombrement de chacun.
    Fondu(Vec<(Id, Rc<Objet>)>, Vec<Rc<Objet>>, [(P3, P3); 2]),
    /// Tracés, avec le rang de l'élément auquel ils appartiennent, et le nombre d'éléments.
    Paliers(Vec<(Id, Rc<Objet>, usize)>, usize),
    Groupe(Vec<(Preparee, f64, f64)>, f64),
    /// Trajet de chaque point, relevé à intervalles réguliers.
    Trajets(Vec<(Id, Rc<Objet>, Vec<Vec<P3>>)>),
    Deux(Box<[Preparee; 2]>),
    Auteur(Rc<Preparee>),
}
pub struct Preparee { pub anim: Rc<Anim>, etat: Etat }

/// Copie sans enfants ; `vide` : réduite à un point, `cache` : transparente.
fn figurant(o: &Rc<Objet>, point: Option<P3>, cache: bool) -> Rc<Objet> {
    let mut x = (**o).clone();
    x.enfants.clear();
    x.suiveurs.clear();
    if let Some(p) = point { x.points = Rc::new(vec![p; 4]); }
    if cache { x.style.opacite = 0.0; x.style.opacite_fond = 0.0; }
    Rc::new(x)
}
fn milieu(a: &Arbre) -> P3 {
    let (mut s, mut n) = (O, 0.0);
    fn va(a: &Arbre, s: &mut P3, n: &mut f64) { for p in a.o.points.iter() { *s = plus(*s, *p); *n += 1.0; } for e in &a.enfants { va(e, s, n); } }
    va(a, &mut s, &mut n);
    fois(s, 1.0 / f64::max(n, 1.0))
}

/// Accorde deux arbres : un tracé seul face à un groupe se dédouble, un enfant sans vis-à-vis naît du plus proche.
fn accorde(mut a: Arbre, mut b: Arbre) -> Noeud {
    for inverse in [false, true] {
        let (x, y) = if inverse { (&mut b, &mut a) } else { (&mut a, &mut b) };
        if x.o.points.is_empty() && !y.o.points.is_empty() && !x.enfants.is_empty() {
            y.enfants.insert(0, Arbre { id: None, o: figurant(&y.o, None, false), enfants: Vec::new() });
            let mut o = (*y.o).clone();
            o.points = Rc::default();
            y.o = Rc::new(o);
        }
    }
    let n = a.enfants.len().max(b.enfants.len());
    let (ca, cb) = (milieu(&a), milieu(&b));
    let etend = |x: &mut Arbre, autre: &Arbre, centre: P3| {
        let k = x.enfants.len();
        if k == n { return; }
        if k == 0 {
            x.enfants = autre.enfants.iter().map(|e| fantome(e, centre)).collect();
            return;
        }
        let mut l: Vec<Arbre> = Vec::with_capacity(n);
        for (i, e) in std::mem::take(&mut x.enfants).into_iter().enumerate() {
            let copies = (0..n).filter(|j| j * k / n == i).count();
            let doubles: Vec<Arbre> = (1..copies).map(|_| double_de(&e)).collect();
            l.push(e);
            l.extend(doubles);
        }
        x.enfants = l;
    };
    etend(&mut a, &b, ca);
    etend(&mut b, &a, cb);
    let (mut oa, mut ob) = (a.o, b.o);
    if !oa.points.is_empty() || !ob.points.is_empty() {
        // Deux surfaces lisses passent l'une dans l'autre, sommet par sommet ; la plus grossière prend la finesse de l'autre.
        let semblables = if let (Donnees::Maille(x), Donnees::Maille(y)) = (oa.donnees.clone(), ob.donnees.clone()) {
            let (u, v) = (x.u.max(y.u), x.v.max(y.v));
            // Un solide ne passe sommet par sommet que vers un solide de mêmes faces ; vers un autre, il attend et cède la place.
            let solide = x.reseau.is_some() || y.reseau.is_some();
            if solide && (x.reseau != y.reseau || oa.points.len() != ob.points.len()) { ob = oa.clone(); }
            if !solide { for (o, g) in [(&mut oa, &x), (&mut ob, &y)] { if !o.points.is_empty() && (g.u, g.v) != (u, v) { let o = Rc::make_mut(o); (o.points, o.donnees) = (Rc::new(g.affine(&o.points, u, v)), Donnees::Maille(Rc::new(g.plus_fine(u, v)))); } } }
            !oa.points.is_empty() && !ob.points.is_empty()
        } else if let (Donnees::Nuage(x), Donnees::Nuage(y)) = (oa.donnees.clone(), ob.donnees.clone()) {
            // Deux nuages : chaque point a son vis-à-vis ; dans le moins nombreux, plusieurs partent du même endroit.
            let k = oa.points.len().max(ob.points.len());
            let vide = oa.points.is_empty() || ob.points.is_empty();
            for (o, g) in [(&mut oa, &x), (&mut ob, &y)] {
                let l = o.points.len();
                if vide || l == k { continue; }
                let o = Rc::make_mut(o);
                o.points = Rc::new((0..k).map(|i| o.points[i * l / k]).collect());
                if !g.teintes.is_empty() { o.donnees = Donnees::Nuage(Rc::new(Nuage { teintes: (0..k).map(|i| g.teintes[(i * l / k).min(g.teintes.len() - 1)]).collect(), billes: g.billes })); }
            }
            !vide
        } else if let Donnees::Nuage(_) | Donnees::Image(_) = oa.donnees {
            // Ce qui n'est pas un tracé ne se change pas en tracé : il attend, puis cède la place.
            if oa.points.len() != ob.points.len() || !matches!(ob.donnees, Donnees::Image(_)) { ob = oa.clone(); }
            true
        } else { false };
        let (pa, pb) = if semblables { ((*oa.points).clone(), (*ob.points).clone()) } else { geo::aligne(&oa.points, &ob.points, true) };
        // Un tracé qui naît de rien ou qui disparaît le fait en transparence.
        let (va, vb) = (oa.points.is_empty(), ob.points.is_empty());
        let pose = |o: &mut Rc<Objet>, p: Vec<P3>, cache: bool| { let o = Rc::make_mut(o); o.points = Rc::new(p); if cache { o.style.opacite = 0.0; o.style.opacite_fond = 0.0; } };
        pose(&mut oa, pa, va);
        pose(&mut ob, pb, vb);
    }
    Noeud { id: a.id, a: oa, b: ob, enfants: a.enfants.into_iter().zip(b.enfants).map(|(x, y)| accorde(x, y)).collect() }
}
fn fantome(e: &Arbre, c: P3) -> Arbre {
    Arbre { id: None, o: figurant(&e.o, if e.o.points.is_empty() { None } else { Some(c) }, true), enfants: e.enfants.iter().map(|x| fantome(x, c)).collect() }
}
fn double_de(e: &Arbre) -> Arbre {
    let cache = e.o.style.opacite_fond < 1.0;
    Arbre { id: None, o: figurant(&e.o, None, cache), enfants: e.enfants.iter().map(double_de).collect() }
}
fn compte(n: &Noeud) -> usize { 1 + n.enfants.iter().map(compte).sum::<usize>() }

fn teinte(a: Couleur, b: Couleur, t: f64) -> Couleur { melange(a, b, t as f32) }
fn mele(a: &Objet, b: &Objet, t: f64, arc: f64, axe: P3, o: &mut Objet) {
    let (x, y) = (&a.style, &b.style);
    o.style.epaisseur = geo::mele(x.epaisseur, y.epaisseur, t);
    o.style.opacite = geo::mele(x.opacite, y.opacite, t);
    o.style.opacite_fond = geo::mele(x.opacite_fond, y.opacite_fond, t);
    o.style.trait_ = teinte(x.trait_, y.trait_, t);
    // Une couleur invisible ne teinte pas le passage.
    let fond = |p: Couleur, q: Couleur| if x.opacite_fond <= 0.0 { q } else if y.opacite_fond <= 0.0 { p } else { teinte(p, q, t) };
    o.style.fond = fond(x.fond, y.fond);
    o.style.degrade = match (x.degrade, y.degrade) {
        (None, None) => None,
        (dx, dy) => {
            // Un objet d'une seule teinte devient un dégradé de même sens que l'autre.
            let sens = |d: Option<super::objet::Degrade>, e: Option<super::objet::Degrade>| d.or(e).map_or([0.0; 2], |d| d.sens);
            let bouts = |mut s: super::objet::Style| *s.nuance();
            let (p, q, sp, sq) = (bouts(*x), bouts(*y), sens(dx, dy), sens(dy, dx));
            Some(super::objet::Degrade { trait2: teinte(p.trait2, q.trait2, t), fond2: fond(p.fond2, q.fond2), sens: [0, 1].map(|k| geo::mele(sp[k], sq[k], t)), part: [0, 1].map(|k| geo::mele(p.part[k], q.part[k], t)), part_trait: [0, 1].map(|k| geo::mele(p.part_trait[k], q.part_trait[k], t)), milieu: super::objet::Nuances::de(p.milieu.nb().max(q.milieu.nb()), |u| { let (c, d) = (x.teintes_a(u), y.teintes_a(u)); [teinte(c[0], d[0], t), fond(c[1], d[1])] }) })
        }
    };
    o.style.lueur = [0, 1].map(|k| geo::mele(x.lueur[k], y.lueur[k], t));
    o.style.lisere = match (x.lisere, y.lisere) {
        (Some(p), Some(q)) => Some(super::objet::Lisere { teinte: teinte(p.teinte, q.teinte, t), epaisseur: geo::mele(p.epaisseur, q.epaisseur, t), opacite: geo::mele(p.opacite, q.opacite, t) }),
        (Some(p), None) => Some(super::objet::Lisere { opacite: p.opacite * (1.0 - t), ..p }),
        (None, Some(q)) => Some(super::objet::Lisere { opacite: q.opacite * t, ..q }),
        _ => None,
    };
    o.valeur = geo::mele(a.valeur, b.valeur, t);
    o.points = if t <= 0.0 { a.points.clone() } else { Rc::new(a.points.iter().zip(b.points.iter()).map(|(p, q)| geo::sur_arc(*p, *q, t, arc, axe)).collect()) };
}
/// Écrit l'image d'un passage dans le monde et rend le numéro de l'objet.
fn pose(m: &mut Monde, n: &Noeud, rang: &mut usize, alpha: &dyn Fn(usize) -> f64, arc: f64, axe: P3) -> Id {
    let t = alpha(*rang);
    *rang += 1;
    let mut o = match n.id { Some(i) => m.o(i).clone(), None => (*n.a).clone() };
    let heure = o.valeur;
    mele(&n.a, &n.b, t, arc, axe, &mut o);
    // Une simulation en marche garde son heure, sauf si l'animation la règle.
    if matches!(o.donnees, Donnees::Simulation(_)) && n.a.valeur == n.b.valeur { o.valeur = heure; }
    // Une surface affinée pour le passage porte sa nouvelle grille avec ses nouveaux sommets.
    if let (Donnees::Nuage(x), Donnees::Nuage(y)) = (&n.a.donnees, &n.b.donnees) && x.teintes != y.teintes {
        let ici = |x: &Nuage, c: Couleur, k: usize| x.teintes.get(k).copied().unwrap_or([c[0], c[1], c[2], 1.0]);
        let teintes = (0..o.points.len()).map(|k| { let (p, q) = (ici(x, n.a.style.fond, k), ici(y, n.b.style.fond, k)); std::array::from_fn(|i| p[i] + (q[i] - p[i]) * t as f32) }).collect();
        o.donnees = Donnees::Nuage(Rc::new(Nuage { teintes, billes: x.billes }));
    }
    if let Donnees::Maille(x) = &n.a.donnees {
        o.donnees = n.a.donnees.clone();
        if let Donnees::Maille(y) = &n.b.donnees && (x.teintes.is_some() || y.teintes.is_some()) { o.donnees = Donnees::Maille(Rc::new(Maille { teintes: x.entre_teintes(y, [n.a.style.fond, n.b.style.fond], o.points.len(), t), ..(**x).clone() })); }
    }
    o.enfants = n.enfants.iter().map(|e| pose(m, e, rang, alpha, arc, axe)).collect();
    match n.id { Some(i) => { *m.m(i) = o; i } None => m.ajoute(o) }
}

impl Anim {
    pub fn new(geste: Geste, objet: Option<Id>) -> Anim {
        Anim { geste, objet, duree: 1.0, allure: Allure::F(super::allures::douce), lag: 0.0, inverse: false, retire: false, introduit: false }
    }
    pub fn part(&self, t: f64, i: usize, n: usize) -> f64 {
        // Un décalage négatif commence par le dernier.
        let (i, lag) = if self.lag < 0.0 { (n - 1 - i.min(n - 1), -self.lag) } else { (i, self.lag) };
        let v = t * (n.saturating_sub(1) as f64 * lag + 1.0) - i as f64 * lag;
        let x = self.allure.a(v);
        if self.inverse { 1.0 - x } else { x }
    }
    /// Objets que l'animation touche : ils entrent en scène avec elle.
    pub fn concernes(&self, l: &mut Vec<(Id, bool)>) {
        if let Geste::Groupe { anims, .. } = &self.geste { for a in anims { a.concernes(l); } }
        if let Geste::Auteur(_, a) = &self.geste { a.concernes(l); }
        if let Some(o) = self.objet { l.push((o, self.introduit)); }
    }
}

impl Preparee {
    /// Vrai si une fonction de l'auteur dessine ses images.
    pub fn de_l_auteur(&self) -> bool { match &self.etat { Etat::Auteur(_) => true, Etat::Groupe(l, _) => l.iter().any(|x| x.0.de_l_auteur()), Etat::Deux(d) => d.iter().any(Preparee::de_l_auteur), _ => false } }
}
impl Machine {
    pub fn prepare(&mut self, a: &Rc<Anim>) -> Res<Preparee> {
        let famille = |m: &Monde, i: Id, tous: bool| if tous { m.famille(i) } else { m.traces(i) }.into_iter().map(|i| (i, m.objets[i].clone())).collect::<Vec<_>>();
        let m = &mut self.monde;
        let etat = match (&a.geste, a.objet) {
            (Geste::Groupe { anims, succession }, _) => {
                let (mut l, mut debut, mut fin) = (Vec::new(), 0.0, 0.0f64);
                let monde = m.clone();
                for x in anims {
                    if *succession { self.fait_entrer(x); }
                    let p = self.prepare(x)?;
                    if *succession { self.joue(&p, 1.0)?; self.acheve(&p); self.suiveurs(None)?; }
                    l.push((p, debut, x.duree));
                    fin = fin.max(debut + x.duree);
                    debut += x.duree * a.lag;
                }
                // Les objets créés en cours de route gardent leur numéro ; tout le reste revient au départ.
                if *succession { let n = monde.objets.len(); let ajouts = self.monde.objets.split_off(n); self.monde = monde; self.monde.objets.extend(ajouts); }
                Etat::Groupe(l, fin.max(1e-9))
            }
            (Geste::Flot(f, duree), Some(o)) => {
                let n = (duree / 0.05).ceil().clamp(8.0, 80.0) as usize;
                let mut l = Vec::new();
                let depart = famille(m, o, false);
                let mut f = Releve::new(self, f, &[Entree::Point], Sortie::Point);
                for (i, x) in depart {
                    let mut releves = vec![(*x.points).clone()];
                    for _ in 0..n { let mut q = Vec::with_capacity(x.points.len()); for p in releves.last().unwrap().clone() { q.push(self.avance(&mut f, p, duree / n as f64)?); } releves.push(q); }
                    l.push((i, x, releves));
                }
                Etat::Trajets(l)
            }
            (Geste::Auteur(i, base), _) => { self.commence(i)?; Etat::Auteur(Rc::new(self.prepare(base)?)) }
            (Geste::Passe(x, y), _) => Etat::Deux(Box::new([self.prepare(x)?, self.prepare(y)?])),
            (Geste::Transforme { cible, .. }, Some(o)) => { let n = accorde(m.arbre(o), m.arbre(*cible)); let k = compte(&n); Etat::Passage(n, k) }
            (Geste::Termes { cible, paires, .. }, Some(o)) => {
                let noeuds: Vec<_> = paires.iter().map(|(x, y)| { let n = accorde(m.arbre(*x), m.arbre(*y)); let k = compte(&n); (n, k) }).collect();
                let pris: Vec<Id> = paires.iter().flat_map(|(x, _)| m.famille(*x)).collect();
                let vus: Vec<Id> = paires.iter().flat_map(|(_, y)| m.famille(*y)).collect();
                let restent = famille(m, o, false).into_iter().filter(|(i, _)| !pris.contains(i)).collect();
                let viennent = m.traces(*cible).into_iter().filter(|i| !vus.contains(i)).map(|i| m.objets[i].clone()).collect();
                Etat::Termes(noeuds, restent, viennent)
            }
            (Geste::FonduVers { cible, .. }, Some(o)) => { let v = m.traces(*cible).into_iter().map(|i| m.objets[i].clone()).collect(); let b = [m.boite(o).unwrap_or((O, O)), m.boite(*cible).unwrap_or((O, O))]; Etat::Fondu(famille(m, o, false), v, b) }
            (Geste::Paliers(_), Some(o)) => {
                // Les éléments d'un groupe, ou les lettres d'un texte.
                let mut g = o;
                while m.o(g).points.is_empty() && m.o(g).enfants.len() == 1 { g = m.o(g).enfants[0]; }
                let parts: Vec<Vec<Id>> = if matches!(m.o(o).classe, "MathTex" | "Text") { m.traces(o).into_iter().map(|i| vec![i]).collect() } else { m.o(g).enfants.iter().map(|e| m.traces(*e)).collect() };
                let n = parts.len();
                Etat::Paliers(parts.into_iter().enumerate().flat_map(|(k, l)| l.into_iter().map(move |i| (i, k))).map(|(i, k)| (i, m.objets[i].clone(), k)).collect(), n)
            }
            (Geste::Ecrit | Geste::Trace | Geste::Eclair(..), Some(o)) => Etat::Famille(famille(m, o, false), O),
            (Geste::Compte(_), Some(o)) => Etat::Famille(vec![(o, m.objets[o].clone())], O),
            (Geste::Attend | Geste::Rappel(..), _) | (_, None) => Etat::Rien,
            (_, Some(o)) => { let c = m.centre(o); Etat::Famille(famille(m, o, true), c) }
        };
        Ok(Preparee { anim: a.clone(), etat })
    }

    /// Les objets animés qui ne sont pas encore en scène y entrent.
    pub fn fait_entrer(&mut self, a: &Anim) {
        let mut l = Vec::new();
        a.concernes(&mut l);
        for (o, introduit) in l { if o > super::objet::LAMPE && (introduit || !self.monde.present(o)) { self.monde.entre_en_scene(o); } }
    }

    /// Image de l'animation à la part `t` de sa durée.
    pub fn joue(&mut self, p: &Preparee, t: f64) -> Res<()> {
        let a = &*p.anim;
        let m = &mut self.monde;
        match (&a.geste, &p.etat) {
            (Geste::Groupe { succession, .. }, Etat::Groupe(l, fin)) => {
                let ici = if t >= 1.0 { *fin } else { a.allure.a(t) * fin };
                for (x, debut, duree) in l {
                    if *succession && ici < *debut && *debut > 0.0 { break; }
                    let u = if *duree > 0.0 { ((ici - debut) / duree).clamp(0.0, 1.0) } else { 1.0 };
                    if *succession { self.fait_entrer(&x.anim); }
                    self.joue(x, u)?;
                    if *succession && ici >= debut + duree { self.acheve(x); }
                }
            }
            (Geste::Transforme { arc, axe, .. }, Etat::Passage(n, k)) => { pose(m, n, &mut 0, &|i| a.part(t, i, *k), *arc, *axe); }
            (Geste::Termes { arc, .. }, Etat::Termes(l, restent, viennent)) => {
                let u = a.part(t, 0, 1);
                for (n, _) in l { pose(m, n, &mut 0, &|_| u, *arc, [0.0, 0.0, 1.0]); }
                // Ce qui part s'efface d'abord, ce qui arrive paraît ensuite : rien ne se chevauche.
                croise(m, a.objet, restent, viennent, (1.0 - geo_borne(u / 0.45), geo_borne((u - 0.55) / 0.45)), &|p| p, &|p| p);
            }
            (Geste::FonduVers { etire, .. }, Etat::Fondu(restent, viennent, b)) => {
                let u = a.part(t, 0, 1);
                let ici = (geo::entre(b[0].0, b[1].0, u), geo::entre(b[0].1, b[1].1, u));
                let vers = |d: (P3, P3)| move |p: P3| {
                    let k = [0, 1, 2].map(|k| if d.1[k] - d.0[k] > 1e-9 { (ici.1[k] - ici.0[k]) / (d.1[k] - d.0[k]) } else { 1.0 });
                    let k = if *etire { k } else { [k[1]; 3] };
                    [0, 1, 2].map(|j| (ici.0[j] + ici.1[j]) / 2.0 + (p[j] - (d.0[j] + d.1[j]) / 2.0) * k[j])
                };
                croise(m, a.objet, restent, viennent, (1.0 - u, u), &vers(b[0]), &vers(b[1]));
            }
            (Geste::Paliers(p), Etat::Paliers(l, n)) => {
                let r = (a.part(t, 0, 1) * *n as f64 + 1e-9).ceil() as usize;
                for (i, o, k) in l { let e = m.o(*i).enfants.clone(); let mut x = (**o).clone(); x.enfants = e; m.objets[*i] = Rc::new(x); if !match p { Paliers::Cumule => *k < r, Paliers::UnParUn => k + 1 == r.max(1) } { m.attenue(*i, 0.0); } }
            }
            (Geste::Compte(fin), Etat::Famille(l, _)) => { let (i, o) = &l[0]; let v = geo::mele(o.valeur, *fin, a.part(t, 0, 1)); let i = *i; self.ecrit_nombre(i, v)?; }
            (Geste::Rappel(f, avec), _) => {
                let mut args = vec![Valeur::Objet(a.objet.unwrap_or(0))];
                if *avec { args.push(Valeur::Reel(a.part(t, 0, 1))); }
                self.rappelle(f, args)?;
            }
            (Geste::Flot(..), Etat::Trajets(l)) => {
                let u = a.part(t, 0, 1);
                for (i, _, r) in l {
                    let n = r.len() - 1;
                    let s = (u * n as f64).clamp(0.0, n as f64);
                    let k = (s as usize).min(n - 1);
                    let v = s - k as f64;
                    // Courbe lisse entre deux relevés, passant exactement par eux.
                    let q = (0..r[0].len()).map(|j| { let (p0, p1, p2, p3) = (r[k.saturating_sub(1)][j], r[k][j], r[k + 1][j], r[(k + 2).min(n)][j]); [0, 1, 2].map(|c| p1[c] + 0.5 * v * (p2[c] - p0[c] + v * (2.0 * p0[c] - 5.0 * p1[c] + 4.0 * p2[c] - p3[c] + v * (3.0 * (p1[c] - p2[c]) + p3[c] - p0[c])))) }).collect();
                    m.m(*i).points = Rc::new(q);
                }
            }
            (Geste::Auteur(i, _), Etat::Auteur(base)) => { self.auteurs.push((i.clone(), base.clone())); let r = self.interpole(i, t); self.auteurs.pop(); r?; }
            (Geste::Passe(..), Etat::Deux(d)) => {
                let [x, y] = &**d;
                self.joue(x, t)?;
                self.joue(y, t)?;
                let m = &mut self.monde;
                if let (Some(p), Some(q)) = (x.anim.objet, y.anim.objet) { let u = a.part(t, 0, 1); let n = accorde(m.arbre(p), m.arbre(q)); pose(m, &n, &mut 0, &|_| u, 0.0, [0.0, 0.0, 1.0]); }
            }
            (Geste::Places(l), Etat::Famille(f, c)) => {
                let k = (a.part(t, 0, 1) * (l.len() - 1) as f64 + 1e-9).ceil() as usize;
                let d = moins(l[k.min(l.len() - 1)], *c);
                for (i, o) in f { m.m(*i).points = Rc::new(o.points.iter().map(|p| plus(*p, d)).collect()); }
            }
            (Geste::Homotopie(f, lisse), Etat::Famille(l, _)) => {
                let n = l.len();
                let mut f = Releve::new(self, f, &[Entree::Reel, Entree::Reel, Entree::Reel, Entree::Reel], Sortie::Point);
                for (k, (i, o)) in l.iter().enumerate() {
                    let u = a.part(t, k, n);
                    let mut q = Vec::with_capacity(o.points.len());
                    let mut va = |m: &mut Machine, p: P3| f.sure(m, &[p[0], p[1], p[2], u]);
                    if *lisse {
                        for r in geo::sous_chemins(&o.points) {
                            let mut s = Vec::new();
                            for (j, c) in o.points[r].chunks_exact(4).enumerate() { if j == 0 { s.push(va(self, c[0])?); } s.push(va(self, c[3])?); }
                            q.extend(geo::lisse(&s));
                        }
                    } else { for p in o.points.iter() { q.push(va(self, *p)?); } }
                    self.monde.m(*i).points = Rc::new(q);
                }
            }
            (g, Etat::Famille(l, c)) => { let n = l.len(); for (k, (i, o)) in l.iter().enumerate() { if g.par_objet() { image(m, g, *i, o, *c, a.part(t, k, n)); } } if let Geste::Chemin(ch) = g && let Some(o) = a.objet && let Some((p, _)) = geo::point_a(&m.o(*ch).points.clone(), a.part(t, 0, 1)) { m.va(o, p); } }
            _ => {}
        }
        Ok(())
    }

    /// Fin d'une animation : ce qui devait partir part, ce qui remplace prend la place.
    pub fn acheve(&mut self, p: &Preparee) {
        let a = &*p.anim;
        if let Etat::Groupe(l, _) = &p.etat { for (x, ..) in l { self.acheve(x); } }
        // Celle du moteur ne finit son travail que si l'auteur l'a laissée dessiner.
        if let (Geste::Auteur(i, _), Etat::Auteur(x)) = (&a.geste, &p.etat) && !crate::objets::gestes::DESSINE.iter().any(|n| i.classe.cherche(n).is_some()) { self.acheve(x); }
        let m = &mut self.monde;
        let Some(o) = a.objet else { return };
        match &a.geste {
            Geste::Transforme { cible, remplace: true, .. } | Geste::Termes { cible, .. } | Geste::FonduVers { cible, .. } => {
                let ou = m.racines.iter().position(|r| *r == o);
                let deja = m.present(*cible);
                m.sort_de_scene(o);
                if !deja { match ou { Some(k) if k <= m.racines.len() => m.racines.insert(k, *cible), _ => m.racines.push(*cible) } }
            }
            // Un aller-retour finit où il a commencé : la dernière image est déjà la bonne.
            Geste::Transforme { .. } | Geste::Passe(..) if (a.part(1.0, 0, 1) - 1.0).abs() > 1e-6 => {}
            Geste::Passe(_, y) => if let Some(c) = y.objet { m.devient(o, c); },
            // L'objet a exactement la structure de sa cible, sans figurants.
            Geste::Transforme { cible, .. } => {
                let c = *cible;
                // Une simulation garde l'heure où le mouvement l'a laissée : elle n'a pas cessé d'avancer.
                let heures: Vec<(Id, f64)> = m.famille(o).into_iter().filter(|i| matches!(m.o(*i).donnees, Donnees::Simulation(_))).map(|i| (i, m.o(i).valeur)).collect();
                m.devient(o, c);
                for (i, h) in heures { m.m(i).valeur = h; }
            }
            _ => {}
        }
        if a.retire { m.sort_de_scene(o); }
        if a.retire && let Etat::Famille(l, _) = &p.etat { for (i, x) in l { let e = self.monde.o(*i).enfants.clone(); let mut x = (**x).clone(); x.enfants = e; self.monde.objets[*i] = Rc::new(x); } }
    }
}
impl Machine {
    /// Dernières volontés d'une animation de l'auteur : `finish`, puis `clean_up_from_scene`.
    pub fn quitte(&mut self, p: &Preparee) -> Res<()> {
        match (&p.anim.geste, &p.etat) {
            (_, Etat::Groupe(l, _)) => for x in l { self.quitte(&x.0)?; },
            (Geste::Auteur(i, _), Etat::Auteur(base)) => {
                self.auteurs.push((i.clone(), base.clone()));
                let moi = Valeur::Instance(i.clone());
                let r = self.speciale(&moi, "finish", Vec::new()).and_then(|_| self.speciale(&moi, "clean_up_from_scene", vec![Valeur::Scene]));
                self.auteurs.pop();
                r?;
                self.quitte(base)?;
            }
            _ => {}
        }
        Ok(())
    }
}
fn geo_borne(x: f64) -> f64 { x.clamp(0.0, 1.0) }

fn croise(m: &mut Monde, o: Option<Id>, restent: &[(Id, Rc<Objet>)], viennent: &[Rc<Objet>], (part, vient): (f64, f64), fa: &dyn Fn(P3) -> P3, fb: &dyn Fn(P3) -> P3) {
    let porte = |x: &mut Objet, f: &dyn Fn(P3) -> P3| x.points = Rc::new(x.points.iter().map(|p| f(*p)).collect());
    for (i, x) in restent { let mut x = (**x).clone(); porte(&mut x, fa); m.objets[*i] = Rc::new(x); m.attenue(*i, part); }
    let Some(o) = o else { return };
    for v in viennent {
        let mut x = (**v).clone();
        x.enfants.clear();
        porte(&mut x, fb);
        let i = m.ajoute(x);
        m.attenue(i, vient);
        m.m(o).enfants.push(i);
    }
}

impl Geste { fn par_objet(&self) -> bool { !matches!(self, Geste::Chemin(_)) } }

/// Image d'un seul tracé, à partir de ce qu'il était au départ.
fn image(m: &mut Monde, g: &Geste, i: Id, o: &Rc<Objet>, c: P3, u: f64) {
    let enfants = m.o(i).enfants.clone();
    let mut x = (**o).clone();
    x.enfants = enfants;
    if matches!(o.donnees, Donnees::Simulation(_)) { x.valeur = m.o(i).valeur; }
    let points = |x: &mut Objet, f: &dyn Fn(P3) -> P3| x.points = Rc::new(o.points.iter().map(|p| f(*p)).collect());
    let voile = |x: &mut Objet, v: f64| { x.style.opacite *= v; x.style.opacite_fond *= v; };
    match g {
        // Une simulation paraît d'un bloc : ses coins ne sont pas un tracé.
        Geste::Trace | Geste::Ecrit if matches!(o.donnees, Donnees::Nuage(_)) => x.points = Rc::new(o.points[..(u.clamp(0.0, 1.0) * o.points.len() as f64).round() as usize].to_vec()),
        Geste::Trace | Geste::Ecrit if matches!(o.donnees, Donnees::Simulation(_) | Donnees::Image(_)) => voile(&mut x, u.clamp(0.0, 1.0)),
        Geste::Trace | Geste::Ecrit if matches!(&o.donnees, Donnees::Maille(g) if g.reseau.is_some()) => voile(&mut x, u.clamp(0.0, 1.0)),
        Geste::Trace | Geste::Ecrit if matches!(o.donnees, Donnees::Maille(_)) => {
            // Une surface lisse se déroule rangée par rangée : celles qui attendent sont repliées sur le bord.
            let Donnees::Maille(g) = &o.donnees else { return };
            let (l, bout) = (g.v + 1, u.clamp(0.0, 1.0) * g.u as f64);
            let mut p = (*o.points).clone();
            if p.len() == (g.u + 1) * l { let i = (bout as usize).min(g.u - 1); for j in 0..l { let q = geo::entre(o.points[i * l + j], o.points[(i + 1) * l + j], bout - i as f64); for k in i + 1..=g.u { if k as f64 > bout { p[k * l + j] = q; } } } }
            x.points = Rc::new(p);
        }
        Geste::Trace => {
            x.points = Rc::new(geo::portion(&o.points, 0.0, u));
            // La surface paraît quand son contour se ferme : pas de remplissage à moitié tracé.
            x.style.opacite_fond *= if geo::sous_chemins(&o.points).len() == 1 { u * u } else { u };
            if x.style.opacite * x.style.epaisseur <= 0.0 { x.points = o.points.clone(); }
        }
        Geste::Ecrit => {
            let bord = Rc::new((**o).clone());
            let fin = &bord.style;
            let encre = if fin.opacite > 0.0 && fin.epaisseur > 0.0 { fin.trait_ } else { fin.fond };
            if u < 0.5 {
                x.points = Rc::new(geo::portion(&o.points, 0.0, 2.0 * u));
                x.style = super::objet::Style { trait_: encre, epaisseur: if u > 0.0 { 2.0 } else { 0.0 }, opacite: 1.0, fond: fin.fond, opacite_fond: 0.0, ..*fin };
            } else {
                let v = 2.0 * u - 1.0;
                let plein = fin.opacite * fin.epaisseur > 0.0;
                x.style.trait_ = encre;
                x.style.epaisseur = geo::mele(2.0, if plein { fin.epaisseur } else { 0.0 }, v);
                x.style.opacite = geo::mele(1.0, if plein { fin.opacite } else { 1.0 }, v);
                x.style.opacite_fond = fin.opacite_fond * v;
                if v >= 1.0 { x.style = o.style; }
            }
        }
        Geste::Fondu { entre: vient, decale, echelle, vers } => {
            // Part de présence : 0 absent, 1 en place.
            let v = if *vient { u } else { 1.0 - u };
            let s = 1.0 + (echelle - 1.0) * (1.0 - v);
            let d = fois(match vers { Some(p) => moins(*p, c), None if *vient => fois(*decale, -1.0), None => *decale }, 1.0 - v);
            points(&mut x, &|p| plus(plus(c, fois(moins(p, c), s)), d));
            voile(&mut x, v);
        }
        Geste::Grandit { point, angle, couleur } => {
            points(&mut x, &|p| { let q = moins(p, *point); plus(*point, fois(if *angle == 0.0 { q } else { geo::tourne(q, angle * (u - 1.0), [0.0, 0.0, 1.0]) }, u)) });
            if let Some(c) = couleur { x.style.recolore(|y| teinte(*c, y, u)); }
        }
        Geste::Tourne { angle, axe, point } => { let c = point.unwrap_or(c); points(&mut x, &|p| plus(c, geo::tourne(moins(p, c), angle * u, *axe))); x.style.tourne(angle * u, *axe); }
        Geste::Eclair(l, long) => { let b = u * (1.0 + long) - (long - l) / 2.0; x.points = Rc::new(geo::portion(&o.points, b - l, b)); x.style.opacite_fond = 0.0; }
        Geste::Indique { echelle, couleur } => {
            points(&mut x, &|p| plus(c, fois(moins(p, c), 1.0 + (echelle - 1.0) * u)));
            if let Some(k) = couleur { x.style.recolore(|y| teinte(y, *k, u)); }
        }
        Geste::Secoue { echelle, angle, fois: f } => {
            let (s, w) = (super::allures::aller_retour(u), super::allures::aller_retour(u) * (f * std::f64::consts::PI * u).sin());
            points(&mut x, &|p| plus(c, fois(geo::tourne(moins(p, c), angle * w, [0.0, 0.0, 1.0]), 1.0 + (echelle - 1.0) * s)));
        }
        Geste::Onde { pousse, largeur, x0, x1 } => {
            // Une bosse traverse l'objet de gauche à droite.
            let bas = u * (1.0 + largeur) - largeur;
            points(&mut x, &|p| {
                let v = ((p[0] - x0) / (x1 - x0).max(1e-9) - bas) / largeur;
                plus(p, fois(*pousse, if (0.0..1.0).contains(&v) { super::allures::aller_retour(v) } else { 0.0 }))
            });
        }
        Geste::Clignote(f) => if (u * f * 2.0).floor() as i64 % 2 == 1 { voile(&mut x, 0.0); },
        _ => {}
    }
    m.objets[i] = Rc::new(x);
}

/// Réglages par défaut de Write : plus la formule est longue, plus les lettres se suivent de près.
pub fn cadence_ecriture(n: usize) -> (f64, f64) { (if n < 15 { 1.0 } else { 2.0 }, (4.0 / n.max(1) as f64).min(0.2)) }
pub fn allure_ecriture(rang: bool) -> Allure { Allure::F(if rang { lineaire } else { double }) }
