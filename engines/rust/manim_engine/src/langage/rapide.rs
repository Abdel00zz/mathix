//! Compile à part une fonction de l'auteur que le moteur va appeler des centaines de fois : une courbe, une surface, un champ.
//! Elle est suivie une seule fois, avec des arguments inconnus. Ce qui est déjà connu (un réglage, un suiveur, les tours d'une
//! boucle) se calcule aussitôt ; le reste devient une courte suite d'ordres sur des nombres. Un test sur un inconnu ouvre deux
//! suites, une par réponse. Là où cette lecture ne sait pas faire, elle le dit, et l'appel ordinaire reprend la main : le
//! résultat est donc toujours le même, au dernier chiffre près compris.
use super::compile::{B, C, Code, Op};
use super::interprete::{Args, Machine, Res};
use super::numpy;
use super::tableau::{self, Forme, Tableau, Type};
use super::valeurs::{Cellule, Descripteur, Native, Plage, Valeur, liste, tuple};
use crate::scene::allures::{self, Allure};
use crate::scene::geometrie::{self as geo, P3};
use crate::scene::objet::{Donnees, Id, Monde};
use std::rc::Rc;

/// Ordres suivis au plus pendant la lecture, et ordres écrits au plus.
const PAS_MAX: u32 = 60_000;
const ORDRES_MAX: usize = 12_000;
/// Un tableau plus grand reste une valeur ordinaire.
const CASES: usize = 64;
/// Au-delà, un entier n'est plus exact dans un réel.
const EXACT: f64 = 9_007_199_254_740_992.0;

type R = u16;
/// Un ordre : la case d'arrivée d'abord, puis ce qu'il lit.
#[derive(Clone, Copy)]
enum O {
    Plus(R, R, R), Moins(R, R, R), Fois(R, R, R), Carre(R, R), Oppose(R, R),
    /// Division de Python : un diviseur nul arrête le calcul.
    Sur(R, R, R),
    /// Division de numpy : un diviseur nul donne l'infini.
    SurLibre(R, R, R),
    Puissance(R, R, R),
    Un(fn(f64) -> f64, R, R),
    /// Garde un nombre, sauf s'il n'est pas défini.
    Arrete(R, R),
    /// Fonction de `math` : sans image, elle arrête le calcul.
    UnJuste(fn(f64) -> f64, R, R),
    Deux(fn(f64, f64) -> f64, R, R, R),
    /// Reste et quotient de Python.
    Euclide(bool, R, R, R),
    Entiers(B, R, R, R),
    /// Entier le plus proche selon une règle ; trop grand, il passe la main.
    Arrondi(fn(f64) -> f64, R, R),
    Compare(C, R, R, R),
    Non(R, R),
    Choix(R, R, R, R),
    Somme(R, u32, u16),
    Plusieurs(fn(&[f64], &mut [f64]), u32, u16, R, u16),
    Complexe(B, R, u32),
    ComplexeNomme(&'static str, R, R),
    Allure(u16, R, R),
    Repere(Id, R, u32),
    SiFaux(R, u32),
    Rend(u32, u16),
    Lent,
}

/// Ce que donne un appel.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Issue { Juste, Indefini, Lent }
/// Ce que reçoit la fonction.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Entree { Reel, Point, Suite(usize), Complexe }
/// Ce qu'on attend d'elle. `Brut` : un nombre, même infini.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sortie { Nombre, Brut, Point, Suite(usize) }

pub struct Programme { ordres: Vec<O>, listes: Vec<R>, allures: Vec<Rc<Allure>>, cases: Vec<f64>, entrees: usize, pub sortie: Vec<f64>, fini: bool, essais: bool }

fn plus_grand(r: f64, x: f64) -> f64 { if x > r { x } else { r } }
fn plus_petit(r: f64, x: f64) -> f64 { if x < r { x } else { r } }
fn reste_libre(x: f64, y: f64) -> f64 { x - y * (x / y).floor() }
fn quotient_libre(x: f64, y: f64) -> f64 { (x / y).floor() }
fn vrai(b: bool) -> f64 { f64::from(u8::from(b)) }
fn norme(l: &[f64], r: &mut [f64]) { r[0] = l.iter().map(|x| x * x).sum::<f64>().sqrt(); }
fn somme_np(l: &[f64], r: &mut [f64]) { r[0] = numpy::somme(l); }
fn unitaire(l: &[f64], r: &mut [f64]) { r.copy_from_slice(&geo::unitaire([l[0], l[1], l[2]])); }
fn tourne(l: &[f64], r: &mut [f64]) { r.copy_from_slice(&geo::tourne([l[0], l[1], l[2]], l[3], [l[4], l[5], l[6]])); }
fn polaire(l: &[f64], r: &mut [f64]) { r.copy_from_slice(&[l[0] * l[1].cos(), l[0] * l[1].sin()]); }

impl Programme {
    /// Calcule l'image ; elle attend ensuite dans `sortie`.
    pub fn calcule(&mut self, monde: &Monde, x: &[f64]) -> Issue {
        debug_assert_eq!(x.len(), self.entrees);
        let r = &mut self.cases[..];
        r[..x.len()].copy_from_slice(x);
        let indefini = if self.essais { Issue::Lent } else { Issue::Indefini };
        let mut ip = 0;
        macro_rules! c { ($k:expr) => { r[$k as usize] } }
        macro_rules! lit { ($n:literal, $d:expr) => {{ let l = &self.listes[$d as usize..]; let mut v = [0.0; $n]; for (v, k) in v.iter_mut().zip(l) { *v = r[*k as usize]; } v }} }
        loop {
            let o = self.ordres[ip];
            ip += 1;
            match o {
                O::Plus(d, a, b) => c!(d) = c!(a) + c!(b),
                O::Moins(d, a, b) => c!(d) = c!(a) - c!(b),
                O::Fois(d, a, b) => c!(d) = c!(a) * c!(b),
                O::Carre(d, a) => c!(d) = c!(a) * c!(a),
                O::Oppose(d, a) => c!(d) = -c!(a),
                O::Sur(d, a, b) => { let y = c!(b); if y == 0.0 { return indefini; } c!(d) = c!(a) / y; }
                O::SurLibre(d, a, b) => c!(d) = c!(a) / c!(b),
                O::Puissance(d, a, b) => {
                    let (x, y) = (c!(a), c!(b));
                    c!(d) = if y == 2.0 { x * x } else if x > 0.0 { x.powf(y) } else if x == 0.0 && y < 0.0 { return indefini } else if x < 0.0 && y.fract() != 0.0 { return Issue::Lent } else { x.powf(y) };
                }
                O::Un(f, d, a) => c!(d) = f(c!(a)),
                O::Arrete(d, a) => { let x = c!(a); if x.is_nan() { return indefini; } c!(d) = x; }
                O::UnJuste(f, d, a) => { let x = c!(a); let y = f(x); if (y.is_nan() && !x.is_nan()) || (y.is_infinite() && x.is_finite()) { return indefini; } c!(d) = y; }
                O::Deux(f, d, a, b) => c!(d) = f(c!(a), c!(b)),
                O::Euclide(quotient, d, a, b) => {
                    let (x, y) = (c!(a), c!(b));
                    if y == 0.0 { return indefini; }
                    c!(d) = if quotient { (x / y).floor() } else { let r = x % y; if r != 0.0 && (r < 0.0) != (y < 0.0) { r + y } else { r } };
                }
                O::Entiers(o, d, a, b) => {
                    let (x, y) = (c!(a) as i64, c!(b) as i64);
                    let r = match o {
                        B::Plus => x.checked_add(y), B::Moins => x.checked_sub(y), B::Fois => x.checked_mul(y),
                        B::Quotient | B::Reste if y == 0 => return indefini,
                        B::Quotient => Some(x.div_euclid(y) - i64::from(y < 0 && x.rem_euclid(y) != 0)),
                        B::Reste => { let r = x.rem_euclid(y); Some(if y < 0 && r != 0 { r + y } else { r }) }
                        B::Puissance => u32::try_from(y).ok().and_then(|y| x.checked_pow(y)),
                        _ => None,
                    };
                    match r { Some(r) if (r as f64).abs() < EXACT => c!(d) = r as f64, _ => return Issue::Lent }
                }
                O::Arrondi(f, d, a) => { let x = f(c!(a)); if !(x.abs() < EXACT) { return Issue::Lent; } c!(d) = x; }
                O::Compare(o, d, a, b) => { let (x, y) = (c!(a), c!(b)); c!(d) = vrai(match o { C::Egal => x == y, C::Different => x != y, C::Inf => x < y, C::Sup => x > y, C::InfEgal => x <= y, _ => x >= y }); }
                O::Non(d, a) => c!(d) = vrai(c!(a) == 0.0),
                O::Choix(d, c, a, b) => c!(d) = if c!(c) != 0.0 { c!(a) } else { c!(b) },
                // Somme de Python : les petits morceaux perdus sont rendus à la fin.
                O::Somme(d, l, n) => {
                    let l = &self.listes[l as usize..l as usize + n as usize];
                    let (mut s, mut perte) = (r[l[0] as usize], 0.0);
                    for k in &l[1..] { let q = r[*k as usize]; let t = s + q; perte += if f64::abs(s) >= q.abs() { (s - t) + q } else { (q - t) + s }; s = t; }
                    c!(d) = if f64::is_finite(perte) { s + perte } else { s };
                }
                O::Plusieurs(f, l, n, d, m) => {
                    let mut v = [0.0; CASES];
                    for (v, k) in v.iter_mut().zip(&self.listes[l as usize..l as usize + n as usize]) { *v = r[*k as usize]; }
                    f(&v[..n as usize], &mut r[d as usize..d as usize + m as usize]);
                }
                O::Complexe(o, d, l) => { let v = lit!(4, l); match tableau::complexe(o.nom(), (v[0], v[1]), (v[2], v[3])) { Some(Ok((x, y))) => { c!(d) = x; c!(d + 1) = y; } _ => return Issue::Lent } }
                O::ComplexeNomme(n, d, a) => match numpy::sur_complexe(n, (c!(a), c!(a + 1))) { Some((x, y)) => { c!(d) = x; c!(d + 1) = y; } None => return Issue::Lent },
                O::Allure(k, d, a) => { let x = c!(a); if !x.is_finite() { return indefini; } c!(d) = self.allures[k as usize].a(x); }
                O::Repere(i, d, l) => { let v = lit!(3, l); if !v.iter().all(|x| x.is_finite()) { return Issue::Lent; } let p = monde.c2p(i, v); r[d as usize..d as usize + 3].copy_from_slice(&p); }
                O::SiFaux(a, k) => if c!(a) == 0.0 { ip = k as usize; },
                O::Rend(l, n) => {
                    for (s, k) in self.sortie.iter_mut().zip(&self.listes[l as usize..l as usize + n as usize]) { *s = r[*k as usize]; }
                    return if self.fini && !self.sortie.iter().all(|x| x.is_finite()) { Issue::Indefini } else { Issue::Juste };
                }
                O::Lent => return Issue::Lent,
            }
        }
    }
    /// Travail d'un appel, pour le compte des pas.
    pub fn cout(&self) -> u64 { (self.ordres.len() as u64 / 16).clamp(1, 60) }
}

/// Un nombre : connu d'avance, ou rangé dans une case.
#[derive(Clone, Copy)]
enum S { K(f64), R(R) }
/// Une valeur suivie. `V` : connue. `X` : un nombre qui dépend des arguments.
#[derive(Clone)]
enum A {
    V(Valeur), X(Type, R), Z(S, S), Tuple(Rc<Vec<A>>),
    /// Ces quatre-là peuvent changer : la valeur ne donne que leur place.
    Tab(usize), Liste(usize), Iter(usize), Case(usize),
    Fonction(Rc<Nee>), Generateur(Rc<Source>), Methode(Rc<(A, Rc<str>)>),
}
#[derive(Clone)]
struct Tab { forme: Forme, genre: Type, cases: Vec<S>, vu: bool }
#[derive(Clone)]
enum Suite { Plage(Plage, usize), Valeurs(Rc<Vec<A>>, usize), Liste(usize, usize) }
#[derive(Clone)]
enum Tas { Tab(Tab), Liste(Vec<A>), Iter(Suite), Case(A) }
#[derive(Clone)]
enum Case { Dehors(Rc<Cellule>), Dedans(usize) }
/// Fonction née pendant la lecture.
struct Nee { code: Rc<Code>, captures: Rc<Vec<Case>>, defauts: Vec<Option<A>> }
struct Source { code: Rc<Code>, captures: Rc<Vec<Case>>, cases: Vec<A> }
#[derive(Clone)]
struct Cadre { code: Rc<Code>, captures: Rc<Vec<Case>>, ip: usize, base: usize, retour: usize }
#[derive(Clone, Default)]
struct Etat { cadres: Vec<Cadre>, pile: Vec<A>, tas: Vec<Tas> }

/// Cette lecture ne sait pas aller plus loin ici.
struct Abandon;
type Fait<T> = Result<T, Abandon>;
type Nommes = Vec<(Rc<str>, A)>;

struct Lecteur<'a> {
    m: &'a mut Machine, p: Programme, sues: Vec<(u64, R)>, e: Etat,
    /// Branches à lire : l'ordre qui y mène, et l'état où elles commencent.
    attente: Vec<(usize, Etat)>,
    recoltes: Vec<Vec<A>>, pas: u32, attendu: Sortie, enveloppe: Enveloppe, utile: bool,
}
/// Fonctions que le moteur habille : un rayon devient un point du plan, un point se lit comme un complexe.
#[derive(Clone, Copy)]
enum Enveloppe { Rien, Polaire(R), Complexe(R) }

/// Fonctions qui ne font que calculer : avec des arguments connus, leur valeur l'est aussi.
const IMPURES: &[&str] = &["print", "input", "open", "exec", "eval", "setattr", "delattr", "next", "iter", "id", "hash", "map", "filter", "sleep", "time", "perf_counter", "getattr", "hasattr", "deepcopy", "copy", "field", "dataclass", "product", "reduce", "seed", "attrgetter.prend", "itemgetter.prend", "methodcaller.appelle", "wraps.pose", "vectorize.applique", "vectorize", "apply_along_axis", "fromfunction", "fromiter", "muet", "colour", "insort", "heappush", "heappop", "heapify", "fill", "partial", "reversed", "sorted", "min", "max", "sum", "any", "all", "list", "tuple", "enumerate", "zip"];
const FONCTIONS_PURES: &[&str] = &["interpolate", "inverse_interpolate", "normalize", "angle_of_vector", "angle_between_vectors", "rotate_vector", "midpoint", "center_of_mass", "line_intersection", "sigmoid", "interpolate_color", "color_gradient", "ManimColor", "rgb_to_color", "hex_to_rgb"];
const METHODES_PURES: &[&str] = &["get_value", "get_center", "get_x", "get_y", "get_z", "get_top", "get_bottom", "get_left", "get_right", "get_corner", "get_edge_center", "get_critical_point", "get_start", "get_end", "get_width", "get_height", "get_length", "get_angle", "get_slope", "get_unit_vector", "get_vector", "get_radius", "get_arc_center", "point_from_proportion", "point_at_angle", "get_color", "coords_to_point", "c2p", "point_to_coords", "p2c", "number_to_point", "n2p", "point_to_number", "p2n", "polar_to_point", "pr2pt", "get_origin", "get_unit_size", "get_x_unit_size", "get_y_unit_size", "get_num_points", "get_fill_opacity", "get_stroke_width"];
const DIRECTS: &[&str] = &["width", "height", "color", "fill_opacity", "stroke_opacity", "stroke_width", "z_index", "number", "radius"];

fn simple(v: &Valeur) -> bool { matches!(v, Valeur::Rien | Valeur::Bool(_) | Valeur::Ent(_) | Valeur::Grand(_) | Valeur::Reel(_) | Valeur::Complexe(..) | Valeur::Texte(_) | Valeur::Couleur(_) | Valeur::Tableau(_) | Valeur::Plage(_) | Valeur::Tranche(_)) || matches!(v, Valeur::Tuple(l) if l.iter().all(simple)) || matches!(v, Valeur::Liste(l) if l.borrow().iter().all(simple)) || matches!(v, Valeur::Dict(_)) }
fn combien(v: &Valeur) -> usize { match v { Valeur::Liste(l) => l.borrow().len(), Valeur::Tuple(l) => l.len(), Valeur::Tableau(t) => t.forme.nb(), Valeur::Dict(d) | Valeur::Ensemble(d) => d.borrow().len(), Valeur::Texte(s) => s.len(), Valeur::Plage(p) => p.len(), _ => 0 } }
fn nombre(x: f64, t: Type) -> Valeur { match t { Type::Bool => Valeur::Bool(x != 0.0), Type::Ent => Valeur::Ent(x as i64), _ => Valeur::Reel(x) } }

impl Machine {
    /// Prépare une fonction que l'on va appeler souvent. `None` : elle ne se compile pas à part.
    pub fn compile_a_part(&mut self, f: &Valeur, entrees: &[Entree], attendu: Sortie) -> Option<Programme> {
        if let Some(c) = code_de(f) && self.lentes.contains_key(&(Rc::as_ptr(&c) as usize)) { return None; }
        let ligne = self.ligne;
        let n = match attendu { Sortie::Nombre | Sortie::Brut => 1, Sortie::Point => 3, Sortie::Suite(n) => n };
        let p = Programme { ordres: Vec::with_capacity(32), listes: Vec::new(), allures: Vec::new(), cases: Vec::with_capacity(32), entrees: 0, sortie: vec![0.0; n], fini: attendu != Sortie::Brut, essais: false };
        let mut l = Lecteur { m: self, p, sues: Vec::new(), e: Etat::default(), attente: Vec::new(), recoltes: Vec::new(), pas: 0, attendu, enveloppe: Enveloppe::Rien, utile: false };
        let fait = l.lis(f, entrees).is_ok() && l.utile;
        let mut p = l.p;
        self.ligne = ligne;
        if !fait { if let Some(c) = code_de(f) { self.lentes.insert(Rc::as_ptr(&c) as usize, c); } return None; }
        p.ordres.shrink_to_fit();
        Some(p)
    }
}
fn code_de(f: &Valeur) -> Option<Rc<Code>> { match f { Valeur::Fonction(c) => Some(c.code.clone()), Valeur::Methode(m) => code_de(&m.0), Valeur::Liee(l) => code_de(&l.0), _ => None } }

impl Lecteur<'_> {
    /* ---------- écrire ---------- */
    fn case(&mut self) -> Fait<R> { if self.p.cases.len() >= 60_000 { return Err(Abandon); } self.p.cases.push(0.0); Ok((self.p.cases.len() - 1) as R) }
    fn cases(&mut self, n: usize) -> Fait<R> { let r = self.case()?; for _ in 1..n { self.case()?; } Ok(r) }
    fn pose(&mut self, o: O) -> Fait<()> { if self.p.ordres.len() >= ORDRES_MAX { return Err(Abandon); } self.p.ordres.push(o); Ok(()) }
    fn emet(&mut self, o: impl FnOnce(R) -> O) -> Fait<R> { let r = self.case()?; self.pose(o(r))?; Ok(r) }
    fn r(&mut self, s: S) -> Fait<R> {
        let x = match s { S::R(r) => return Ok(r), S::K(x) => x };
        if let Some(k) = self.sues.iter().find(|k| k.0 == x.to_bits()) { return Ok(k.1); }
        let r = self.case()?;
        self.p.cases[r as usize] = x;
        self.sues.push((x.to_bits(), r));
        Ok(r)
    }
    fn range(&mut self, l: &[S]) -> Fait<(u32, u16)> { let r = l.iter().map(|s| self.r(*s)).collect::<Fait<Vec<_>>>()?; let k = self.p.listes.len() as u32; self.p.listes.extend(&r); Ok((k, r.len() as u16)) }
    fn plusieurs(&mut self, f: fn(&[f64], &mut [f64]), l: &[S], n: usize) -> Fait<Vec<S>> {
        if l.len() > CASES { return Err(Abandon); }
        if l.iter().all(|s| matches!(s, S::K(_))) { let l: Vec<f64> = l.iter().map(|s| if let S::K(x) = s { *x } else { 0.0 }).collect(); let mut r = vec![0.0; n]; f(&l, &mut r); return Ok(r.into_iter().map(S::K).collect()); }
        let (k, m) = self.range(l)?;
        let d = self.cases(n)?;
        self.pose(O::Plusieurs(f, k, m, d, n as u16))?;
        Ok((0..n).map(|i| S::R(d + i as R)).collect())
    }

    /* ---------- lire les valeurs ---------- */
    fn scalaire(&self, a: &A) -> Option<(Type, S)> {
        Some(match a {
            A::V(Valeur::Bool(b)) => (Type::Bool, S::K(vrai(*b))),
            A::V(Valeur::Ent(n)) if (*n as f64).abs() < EXACT => (Type::Ent, S::K(*n as f64)),
            A::V(Valeur::Reel(x)) => (Type::Reel, S::K(*x)),
            A::X(t, r) => (*t, S::R(*r)),
            _ => return None,
        })
    }
    fn rend(&self, t: Type, s: S) -> A { match s { S::K(x) => A::V(nombre(x, t)), S::R(r) => A::X(t, r) } }
    fn complexe(&self, a: &A) -> Option<(S, S)> { match a { A::Z(x, y) => Some((*x, *y)), A::V(Valeur::Complexe(x, y)) => Some((S::K(*x), S::K(*y))), a => self.scalaire(a).map(|x| (x.1, S::K(0.0))) } }
    fn tas(&mut self, t: Tas) -> usize { self.e.tas.push(t); self.e.tas.len() - 1 }
    fn nouveau(&mut self, forme: Forme, genre: Type, cases: Vec<S>) -> A { A::Tab(self.tas(Tas::Tab(Tab { forme, genre, cases, vu: false }))) }
    /// Un tableau que cette lecture vient de fabriquer : ses cases pourront changer.
    fn adopte(&mut self, v: Valeur) -> A {
        if let Valeur::Tableau(t) = &v && t.genre != Type::Complexe && t.forme.nb() <= CASES { let c = t.nombres().into_iter().map(S::K).collect(); return self.nouveau(t.forme, t.genre, c); }
        A::V(v)
    }
    fn tab(&self, a: &A) -> Option<Tab> {
        match a {
            A::Tab(k) => if let Tas::Tab(t) = &self.e.tas[*k] { Some(t.clone()) } else { None },
            A::Tuple(l) => self.empile(l),
            A::Liste(k) => if let Tas::Liste(l) = &self.e.tas[*k] { self.empile(l) } else { None },
            A::V(v @ (Valeur::Tableau(_) | Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Plage(_))) => { let t = tableau::tableau(v).filter(|t| t.genre != Type::Complexe && t.forme.nb() <= 4 * CASES)?; Some(Tab { forme: t.forme, genre: t.genre, cases: t.nombres().into_iter().map(S::K).collect(), vu: false }) }
            a => self.scalaire(a).map(|(genre, s)| Tab { forme: Forme::default(), genre, cases: vec![s], vu: false }),
        }
    }
    fn empile(&self, l: &[A]) -> Option<Tab> {
        let l = l.iter().map(|a| self.tab(a)).collect::<Option<Vec<_>>>()?;
        let a = l.first()?;
        if l.len() > CASES || l.iter().any(|t| t.forme != a.forme) { return None; }
        let genre = l.iter().map(|t| t.genre).fold(Type::Bool, |a, b| if b > a { b } else { a });
        let mut d = vec![l.len()];
        d.extend(a.forme.liste());
        Some(Tab { forme: Forme::new(&d).ok()?, genre, cases: l.into_iter().flat_map(|t| t.cases).collect(), vu: false })
    }
    fn est_tab(&self, a: &A) -> bool { matches!(a, A::Tab(_)) || matches!(a, A::V(Valeur::Tableau(_))) }
    fn montre(&mut self, t: Tab) -> A { if t.forme.rang() == 0 { self.rend(t.genre, t.cases[0]) } else { self.nouveau(t.forme, t.genre, t.cases) } }
    /// La valeur ordinaire, si rien n'y dépend des arguments.
    fn connue(&self, a: &A) -> Option<Valeur> {
        Some(match a {
            A::V(v) => v.clone(),
            A::Tuple(l) => tuple(l.iter().map(|a| self.connue(a)).collect::<Option<_>>()?),
            A::Liste(k) => if let Tas::Liste(l) = &self.e.tas[*k] { liste(l.iter().map(|a| self.connue(a)).collect::<Option<_>>()?) } else { return None },
            A::Tab(k) => if let Tas::Tab(t) = &self.e.tas[*k] { Valeur::Tableau(Tableau::new(t.forme, t.genre, t.cases.iter().map(|s| if let S::K(x) = s { Some(*x) } else { None }).collect::<Option<_>>()?)) } else { return None },
            A::Z(S::K(x), S::K(y)) => Valeur::Complexe(*x, *y),
            _ => return None,
        })
    }
    /// Termes d'une suite, tout de suite.
    fn elements(&mut self, a: &A) -> Fait<Vec<A>> {
        Ok(match a {
            A::V(v @ (Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Tableau(_) | Valeur::Dict(_) | Valeur::Ensemble(_) | Valeur::Texte(_) | Valeur::Plage(_))) => { if combien(v) > PAS_MAX as usize { return Err(Abandon); } self.m.elements(v).map_err(|_| Abandon)?.into_iter().map(A::V).collect() }
            A::Tuple(l) => l.to_vec(),
            A::Liste(k) => if let Tas::Liste(l) = &self.e.tas[*k] { l.clone() } else { return Err(Abandon) },
            A::Tab(k) => {
                let Tas::Tab(t) = &mut self.e.tas[*k] else { return Err(Abandon) };
                let d = t.forme.liste();
                if d.is_empty() { return Err(Abandon); }
                if d.len() == 1 { let (g, c) = (t.genre, t.cases.clone()); return Ok(c.into_iter().map(|s| self.rend(g, s)).collect()); }
                // Une ligne est une vue : changer l'une changerait l'autre.
                t.vu = true;
                let t = t.clone();
                let n = t.cases.len() / d[0].max(1);
                let f = Forme::new(&d[1..]).map_err(|_| Abandon)?;
                t.cases.chunks(n.max(1)).map(|c| A::Tab(self.tas(Tas::Tab(Tab { forme: f, genre: t.genre, cases: c.to_vec(), vu: true })))).collect()
            }
            A::Generateur(g) => self.deroule(&g.clone())?,
            A::Iter(k) => { let mut l = Vec::new(); while let Some(x) = self.suivant(*k)? { self.compte(1)?; l.push(x); } l }
            _ => return Err(Abandon),
        })
    }
    fn suivant(&mut self, k: usize) -> Fait<Option<A>> {
        let Tas::Iter(s) = &mut self.e.tas[k] else { return Err(Abandon) };
        Ok(match s {
            Suite::Plage(p, i) => if *i < p.len() { *i += 1; Some(A::V(Valeur::Ent(p.rang(*i - 1)))) } else { None },
            Suite::Valeurs(l, i) => { *i += 1; l.get(*i - 1).cloned() }
            Suite::Liste(l, i) => { *i += 1; let (l, i) = (*l, *i - 1); if let Tas::Liste(l) = &self.e.tas[l] { l.get(i).cloned() } else { None } }
        })
    }
    fn compte(&mut self, n: u32) -> Fait<()> { self.pas += n; if self.pas > PAS_MAX { Err(Abandon) } else { Ok(()) } }

    /* ---------- calculer ---------- */
    fn deux(&mut self, f: fn(f64, f64) -> f64, a: S, b: S) -> Fait<S> { if let (S::K(x), S::K(y)) = (a, b) { return Ok(S::K(f(x, y))); } let (a, b) = (self.r(a)?, self.r(b)?); self.emet(|d| O::Deux(f, d, a, b)).map(S::R) }
    fn un(&mut self, f: fn(f64) -> f64, a: S) -> Fait<S> { match a { S::K(x) => Ok(S::K(f(x))), S::R(r) => self.emet(|d| O::Un(f, d, r)).map(S::R) } }
    /// Une opération terme à terme, avec les règles de numpy.
    fn terme(&mut self, b: B, x: S, y: S) -> Fait<S> {
        let f: fn(f64, f64) -> f64 = match b { B::Plus => |x, y| x + y, B::Moins => |x, y| x - y, B::Fois => |x, y| x * y, B::Sur => |x, y| x / y, B::Quotient => quotient_libre, B::Reste => reste_libre, B::Puissance => f64::powf, _ => return Err(Abandon) };
        if let (S::K(x), S::K(y)) = (x, y) { return Ok(S::K(f(x, y))); }
        let (x, y) = (self.r(x)?, self.r(y)?);
        self.emet(|d| match b { B::Plus => O::Plus(d, x, y), B::Moins => O::Moins(d, x, y), B::Fois => O::Fois(d, x, y), B::Sur => O::SurLibre(d, x, y), _ => O::Deux(f, d, x, y) }).map(S::R)
    }
    /// Applique `f` à deux tableaux de même forme, ou à un tableau et un nombre.
    fn par_paires(&mut self, x: &Tab, y: &Tab, mut f: impl FnMut(&mut Self, S, S) -> Fait<S>) -> Fait<(Forme, Vec<S>)> {
        let (n, m) = (x.cases.len(), y.cases.len());
        if n == 0 || m == 0 { return Err(Abandon); }
        let forme = if x.forme == y.forme || y.forme.rang() == 0 { x.forme } else if x.forme.rang() == 0 { y.forme } else { return Err(Abandon) };
        let mut r = Vec::with_capacity(n.max(m));
        for k in 0..n.max(m) { r.push(f(self, x.cases[if n == 1 { 0 } else { k }], y.cases[if m == 1 { 0 } else { k }])?); }
        Ok((forme, r))
    }
    fn tableaux(&mut self, b: B, x: &Tab, y: &Tab) -> Fait<Tab> {
        if b == B::Matrice { return self.produit(x, y); }
        let entiers = x.genre <= Type::Ent && y.genre <= Type::Ent && b != B::Sur;
        let (forme, cases) = self.par_paires(x, y, |l, p, q| l.terme(b, p, q))?;
        // Un tableau d'entiers ne le reste que si toutes ses valeurs le sont : il faut les connaître.
        let genre = if entiers { if !cases.iter().all(|s| matches!(s, S::K(_))) { return Err(Abandon); } if cases.iter().all(|s| matches!(s, S::K(x) if x.is_finite() && x.fract() == 0.0)) { Type::Ent } else { Type::Reel } } else { Type::Reel };
        Ok(Tab { forme, genre, cases, vu: false })
    }
    fn produit(&mut self, x: &Tab, y: &Tab) -> Fait<Tab> {
        if x.forme.rang() == 0 || y.forme.rang() == 0 || x.forme.rang() > 2 || y.forme.rang() > 2 || (x.genre <= Type::Ent && y.genre <= Type::Ent) { return Err(Abandon); }
        let (dx, dy) = (x.forme.liste(), y.forme.liste());
        let (l, k) = if dx.len() == 1 { (1, dx[0]) } else { (dx[0], dx[1]) };
        let (m, n) = if dy.len() == 1 { (dy[0], 1) } else { (dy[0], dy[1]) };
        if k != m || l * n > CASES { return Err(Abandon); }
        let mut v = vec![S::K(0.0); l * n];
        for i in 0..l { for t in 0..k { for j in 0..n { let p = self.terme(B::Fois, x.cases[i * k + t], y.cases[t * n + j])?; v[i * n + j] = self.terme(B::Plus, v[i * n + j], p)?; } } }
        let d: Vec<usize> = match (dx.len(), dy.len()) { (1, 1) => vec![], (1, _) => vec![n], (_, 1) => vec![l], _ => vec![l, n] };
        Ok(Tab { forme: Forme::new(&d).map_err(|_| Abandon)?, genre: Type::Reel, cases: v, vu: false })
    }
    fn binaire(&mut self, b: B, x: A, y: A, sur_place: bool) -> Fait<A> {
        if let (A::V(p), A::V(q)) = (&x, &y) {
            if !simple(p) || !simple(q) || (sur_place && matches!(p, Valeur::Liste(_) | Valeur::Dict(_))) || (sur_place && matches!(p, Valeur::Tableau(t) if !t.fige)) { return Err(Abandon); }
            let v = self.m.opere(b, p, q, false).map_err(|_| Abandon)?;
            return Ok(self.adopte(v));
        }
        if let (Some((s, p)), Some((t, q))) = (self.scalaire(&x), self.scalaire(&y)) { return self.nombres(b, (s, p), (t, q)); }
        if self.est_tab(&x) || self.est_tab(&y) {
            if sur_place && matches!(&x, A::V(Valeur::Tableau(t)) if !t.fige) { return Err(Abandon); }
            let (p, q) = (self.tab(&x).ok_or(Abandon)?, self.tab(&y).ok_or(Abandon)?);
            let t = self.tableaux(b, &p, &q)?;
            if sur_place && b != B::Matrice && let A::Tab(k) = x {
                if p.vu || t.forme != p.forme || t.genre > p.genre { return Err(Abandon); }
                self.e.tas[k] = Tas::Tab(Tab { genre: p.genre, ..t });
                return Ok(A::Tab(k));
            }
            return Ok(self.montre(t));
        }
        if let (Some(p), Some(q)) = (self.complexe(&x), self.complexe(&y)) {
            if !matches!(b, B::Plus | B::Moins | B::Fois | B::Sur | B::Puissance) { return Err(Abandon); }
            let (l, _) = self.range(&[p.0, p.1, q.0, q.1])?;
            let d = self.cases(2)?;
            self.pose(O::Complexe(b, d, l))?;
            return Ok(A::Z(S::R(d), S::R(d + 1)));
        }
        match b {
            B::Plus => match (&x, &y) {
                (A::Tuple(_) | A::V(Valeur::Tuple(_)), A::Tuple(_) | A::V(Valeur::Tuple(_))) => { let mut l = self.elements(&x)?; l.extend(self.elements(&y)?); Ok(A::Tuple(Rc::new(l))) }
                (A::Liste(k), _) if sur_place => { let l = self.elements(&y)?; let k = *k; if let Tas::Liste(t) = &mut self.e.tas[k] { t.extend(l); } Ok(x) }
                (A::Liste(_) | A::V(Valeur::Liste(_)), A::Liste(_) | A::V(Valeur::Liste(_))) if !sur_place => { let mut l = self.elements(&x)?; l.extend(self.elements(&y)?); Ok(A::Liste(self.tas(Tas::Liste(l)))) }
                _ => Err(Abandon),
            },
            _ => Err(Abandon),
        }
    }
    /// Deux nombres, avec les règles de Python.
    fn nombres(&mut self, b: B, (s, x): (Type, S), (t, y): (Type, S)) -> Fait<A> {
        if s != Type::Reel && t != Type::Reel {
            if s == Type::Bool && t == Type::Bool && matches!(b, B::Et | B::Ou | B::Xou) { let f: fn(f64, f64) -> f64 = match b { B::Et => |x, y| x * y, B::Ou => f64::max, _ => |x, y| vrai(x != y) }; let r = self.deux(f, x, y)?; return Ok(self.rend(Type::Bool, r)); }
            let (x, y) = (self.r(x)?, self.r(y)?);
            return Ok(match b {
                B::Sur => A::X(Type::Reel, self.emet(|d| O::Sur(d, x, y))?),
                B::Plus | B::Moins | B::Fois | B::Quotient | B::Reste | B::Puissance => A::X(Type::Ent, self.emet(|d| O::Entiers(b, d, x, y))?),
                _ => return Err(Abandon),
            });
        }
        let sur = matches!(y, S::K(k) if k != 0.0);
        let deux = matches!(y, S::K(2.0));
        // Un exposant entier connu, et différent de zéro : la puissance existe partout, sauf l'inverse de zéro.
        let (x, y) = (self.r(x)?, self.r(y)?);
        let r = self.emet(|d| match b {
            B::Plus => O::Plus(d, x, y), B::Moins => O::Moins(d, x, y), B::Fois => O::Fois(d, x, y),
            B::Sur => if sur { O::SurLibre(d, x, y) } else { O::Sur(d, x, y) },
            B::Puissance => if deux { O::Carre(d, x) } else { O::Puissance(d, x, y) },
            B::Quotient | B::Reste => O::Euclide(b == B::Quotient, d, x, y),
            _ => O::Lent,
        })?;
        Ok(A::X(Type::Reel, r))
    }
    fn compare(&mut self, c: C, x: &A, y: &A) -> Fait<A> {
        if let (A::V(p), A::V(q)) = (x, y) {
            if !matches!(c, C::Est | C::NEstPas) && (!simple(p) || !simple(q)) { return Err(Abandon); }
            return self.m.compare(c, p, q).map(A::V).map_err(|_| Abandon);
        }
        if matches!(c, C::Est | C::NEstPas) { return if matches!(y, A::V(Valeur::Rien)) || matches!(x, A::V(Valeur::Rien)) { Ok(A::V(Valeur::Bool(c == C::NEstPas))) } else { Err(Abandon) }; }
        if matches!(c, C::Dans | C::HorsDe) { return Err(Abandon); }
        let fait = |l: &mut Self, x: S, y: S| -> Fait<S> { let (x, y) = (l.r(x)?, l.r(y)?); l.emet(|d| O::Compare(c, d, x, y)).map(S::R) };
        if let (Some((_, p)), Some((_, q))) = (self.scalaire(x), self.scalaire(y)) { let r = fait(self, p, q)?; return Ok(self.rend(Type::Bool, r)); }
        if self.est_tab(x) || self.est_tab(y) { let (p, q) = (self.tab(x).ok_or(Abandon)?, self.tab(y).ok_or(Abandon)?); let (forme, cases) = self.par_paires(&p, &q, fait)?; return Ok(self.nouveau(forme, Type::Bool, cases)); }
        Err(Abandon)
    }
    /// Vrai, faux, ou la case qui le dira.
    fn verite(&mut self, a: &A) -> Fait<Result<bool, R>> {
        Ok(match a {
            A::V(v) => { if !simple(v) && !matches!(v, Valeur::Fonction(_) | Valeur::Allure(_) | Valeur::Native(_)) { return Err(Abandon); } Ok(self.m.verite(v).map_err(|_| Abandon)?) }
            A::X(_, r) => Err(*r),
            A::Tuple(l) => Ok(!l.is_empty()),
            A::Liste(k) => if let Tas::Liste(l) = &self.e.tas[*k] { Ok(!l.is_empty()) } else { return Err(Abandon) },
            A::Tab(k) => match &self.e.tas[*k] { Tas::Tab(t) if t.cases.len() == 1 => match t.cases[0] { S::K(x) => Ok(x != 0.0), S::R(r) => Err(r) }, _ => return Err(Abandon) },
            A::Fonction(_) => Ok(true),
            _ => return Err(Abandon),
        })
    }

    /* ---------- fonctions connues du moteur ---------- */
    /// `f` appliquée à un nombre, ou à chaque terme.
    fn elementaire(&mut self, n: &Native, f: fn(f64) -> f64, a: &A, libre: bool) -> Fait<A> {
        let garde = numpy::garde_entier(n.nom);
        if let Some((t, s)) = self.scalaire(a) {
            let r = if libre { self.un(f, s)? } else { let r = self.r(s)?; S::R(self.emet(|d| O::UnJuste(f, d, r))?) };
            return Ok(self.rend(if garde && libre && t != Type::Reel { Type::Ent } else { Type::Reel }, r));
        }
        if !libre { return Err(Abandon); }
        if let A::Z(x, y) = a {
            if matches!(n.nom, "abs" | "absolute") { let r = self.deux(f64::hypot, *x, *y)?; return Ok(self.rend(Type::Reel, r)); }
            let nom = ["exp", "log", "sin", "cos", "sinh", "cosh", "tan", "tanh", "sqrt", "square"].into_iter().find(|x| *x == n.nom).ok_or(Abandon)?;
            let k = self.cases(2)?;
            for (i, s) in [*x, *y].into_iter().enumerate() { let s = self.r(s)?; let zero = self.r(S::K(0.0))?; let d = k + i as R; self.pose(O::Plus(d, s, zero))?; }
            let d = self.cases(2)?;
            self.pose(O::ComplexeNomme(nom, d, k))?;
            return Ok(A::Z(S::R(d), S::R(d + 1)));
        }
        let t = self.tab(a).ok_or(Abandon)?;
        let cases = t.cases.iter().map(|s| self.un(f, *s)).collect::<Fait<Vec<_>>>()?;
        Ok(self.nouveau(t.forme, if garde && t.genre <= Type::Ent { Type::Ent } else { Type::Reel }, cases))
    }
    fn reel(&self, a: &A) -> Fait<S> { self.scalaire(a).map(|x| x.1).ok_or(Abandon) }
    fn point(&self, a: &A) -> Fait<[S; 3]> { let t = self.tab(a).ok_or(Abandon)?; if t.forme.rang() != 1 { return Err(Abandon); } match t.cases[..] { [x, y] => Ok([x, y, S::K(0.0)]), [x, y, z] => Ok([x, y, z]), _ => Err(Abandon) } }
    fn trois(&mut self, l: Vec<S>) -> A { self.nouveau(Forme::suite(l.len()), Type::Reel, l) }
    fn somme(&mut self, l: Vec<A>, debut: A) -> Fait<A> {
        let mut s = debut;
        let mut l = l.into_iter().peekable();
        while let Some(x) = l.peek() {
            if let A::X(Type::Reel, _) = s && self.scalaire(x).is_some() { break; }
            let x = l.next().unwrap();
            // Python part de l'entier zéro : ajouté à un réel, il ne change rien.
            s = if matches!(s, A::V(Valeur::Ent(0))) && matches!(x, A::X(Type::Reel, _) | A::V(Valeur::Reel(_))) { if let A::V(Valeur::Reel(k)) = x { A::X(Type::Reel, self.r(S::K(k))?) } else { x } } else { self.binaire(B::Plus, s, x, false)? };
        }
        let A::X(Type::Reel, r) = s else { return Ok(s) };
        let mut v = vec![S::R(r)];
        for x in l { v.push(self.scalaire(&x).filter(|x| x.0 != Type::Bool).ok_or(Abandon)?.1); }
        if v.len() == 1 { return Ok(s); }
        let (k, n) = self.range(&v)?;
        Ok(A::X(Type::Reel, self.emet(|d| O::Somme(d, k, n))?))
    }
    fn native(&mut self, n: &'static Native, mut p: Vec<A>, mut nommes: Nommes) -> Fait<A> {
        let famille = numpy::famille(n);
        if famille == numpy::HASARD { return Err(Abandon); }
        if !IMPURES.contains(&n.nom) {
            let l: Option<Vec<Valeur>> = p.iter().map(|a| self.connue(a)).collect();
            let d: Option<Vec<(Rc<str>, Valeur)>> = nommes.iter().map(|(n, a)| self.connue(a).map(|v| (n.clone(), v))).collect();
            if let (Some(l), Some(d)) = (l, d) {
                if !l.iter().chain(d.iter().map(|x| &x.1)).all(|v| simple(v) || matches!(v, Valeur::Native(_))) { return Err(Abandon); }
                let v = (n.f)(self.m, &mut Args { p: l, n: d }).map_err(|_| Abandon)?;
                return Ok(self.adopte(v));
            }
        }
        if let Some(f) = n.reelle && p.len() == 1 && nommes.is_empty() { return self.elementaire(n, f, &p[0], famille != numpy::MATH); }
        // Un seul réglage nommé est compris ici ; les autres changent le calcul.
        let mut arg = |l: &mut Vec<A>, n: &str| -> Option<A> { if let Some(k) = nommes.iter().position(|x| &*x.0 == n) { return Some(nommes.remove(k).1); } if l.is_empty() { None } else { Some(l.remove(0)) } };
        let base = famille == numpy::PYTHON;
        let r = match n.nom {
            "abs" if p.len() == 1 => { let x = p.remove(0); if let Some((t, s)) = self.scalaire(&x) { let r = self.un(f64::abs, s)?; self.rend(if t == Type::Reel { t } else { Type::Ent }, r) } else { static ABS: Native = Native { nom: "abs", f: |m, _| m.faute(""), reelle: None }; self.elementaire(&ABS, f64::abs, &x, true)? } }
            "min" | "max" if base => {
                let l = if p.len() == 1 { let x = p.remove(0); self.elements(&x)? } else { std::mem::take(&mut p) };
                let v = l.iter().map(|a| self.scalaire(a)).collect::<Option<Vec<_>>>().ok_or(Abandon)?;
                let t = if v.iter().all(|x| x.0 != Type::Reel) { Type::Ent } else { Type::Reel };
                let mut l = v.into_iter().map(|x| x.1);
                let mut r = l.next().ok_or(Abandon)?;
                for x in l { r = self.deux(if n.nom == "max" { plus_grand } else { plus_petit }, r, x)?; }
                self.rend(t, r)
            }
            "sum" if base => { let x = arg(&mut p, "iterable").ok_or(Abandon)?; let debut = arg(&mut p, "start").unwrap_or(A::V(Valeur::Ent(0))); let l = self.elements(&x)?; self.somme(l, debut)? }
            "any" | "all" if base && p.len() == 1 => {
                let x = p.remove(0);
                let mut r = S::K(vrai(n.nom == "all"));
                for x in self.elements(&x)? { let x = match self.verite(&x)? { Ok(b) => S::K(vrai(b)), Err(k) => S::R(self.emet(|d| O::Un(|x| vrai(x != 0.0), d, k))?) }; r = self.deux(if n.nom == "all" { f64::min } else { f64::max }, r, x)?; }
                self.rend(Type::Bool, r)
            }
            "list" | "tuple" if base && p.len() == 1 => { let x = p.remove(0); let l = self.elements(&x)?; if n.nom == "list" { A::Liste(self.tas(Tas::Liste(l))) } else { A::Tuple(Rc::new(l)) } }
            "reversed" if p.len() == 1 => { let x = p.remove(0); let mut l = self.elements(&x)?; l.reverse(); A::Iter(self.tas(Tas::Iter(Suite::Valeurs(Rc::new(l), 0)))) }
            "enumerate" => { let x = arg(&mut p, "iterable").ok_or(Abandon)?; let d = match arg(&mut p, "start") { Some(A::V(Valeur::Ent(d))) => d, None => 0, _ => return Err(Abandon) }; let l = self.elements(&x)?.into_iter().enumerate().map(|(k, x)| A::Tuple(Rc::new(vec![A::V(Valeur::Ent(d + k as i64)), x]))).collect(); A::Iter(self.tas(Tas::Iter(Suite::Valeurs(Rc::new(l), 0)))) }
            "zip" => { let l = std::mem::take(&mut p).iter().map(|x| self.elements(x)).collect::<Fait<Vec<_>>>()?; let n = l.iter().map(Vec::len).min().unwrap_or(0); let l = (0..n).map(|k| A::Tuple(Rc::new(l.iter().map(|x| x[k].clone()).collect()))).collect(); A::Iter(self.tas(Tas::Iter(Suite::Valeurs(Rc::new(l), 0)))) }
            "len" if p.len() == 1 => { let x = p.remove(0); let n = match &x { A::Tab(k) => if let Tas::Tab(t) = &self.e.tas[*k] { t.forme.dims().first().map(|n| *n as usize) } else { None }, A::Tuple(l) => Some(l.len()), A::Liste(k) => if let Tas::Liste(l) = &self.e.tas[*k] { Some(l.len()) } else { None }, _ => None }; A::V(Valeur::Ent(n.ok_or(Abandon)? as i64)) }
            "float" if p.len() == 1 => { let s = self.reel(&p.remove(0))?; self.rend(Type::Reel, s) }
            "bool" if p.len() == 1 => match self.verite(&p.remove(0))? { Ok(b) => A::V(Valeur::Bool(b)), Err(k) => A::X(Type::Bool, self.emet(|d| O::Un(|x| vrai(x != 0.0), d, k))?) },
            "int" | "floor" | "ceil" | "trunc" if p.len() == 1 && famille != numpy::NUMPY => {
                let (t, s) = self.scalaire(&p.remove(0)).ok_or(Abandon)?;
                if t != Type::Reel { self.rend(Type::Ent, s) } else { let f: fn(f64) -> f64 = match n.nom { "floor" => f64::floor, "ceil" => f64::ceil, _ => f64::trunc }; let r = self.r(s)?; A::X(Type::Ent, self.emet(|d| O::Arrondi(f, d, r))?) }
            }
            "round" => {
                let x = arg(&mut p, if base { "number" } else { "a" }).ok_or(Abandon)?;
                let d = match arg(&mut p, if base { "ndigits" } else { "decimals" }) { Some(A::V(Valeur::Ent(d))) => Some(d), None => None, _ => return Err(Abandon) };
                let (t, s) = self.scalaire(&x).ok_or(Abandon)?;
                if t != Type::Reel { return Err(Abandon); }
                let r = self.r(s)?;
                if base && d.is_none() { A::X(Type::Ent, self.emet(|d| O::Arrondi(f64::round_ties_even, d, r))?) } else { let k = self.r(S::K(d.unwrap_or(0) as f64))?; A::X(Type::Reel, self.emet(|d| O::Deux(|x, d| numpy::arrondi_juste(x, d as i32), d, r, k))?) }
            }
            "complex" if !p.is_empty() && p.len() < 3 && base => { let y = if p.len() == 2 { self.reel(&p.remove(1))? } else { S::K(0.0) }; let x = self.reel(&p.remove(0))?; A::Z(x, y) }
            "pow" if p.len() == 2 && base => { let y = p.pop().unwrap(); let x = p.pop().unwrap(); self.binaire(B::Puissance, x, y, false)? }
            "pow" | "atan2" | "fmod" | "copysign" if famille == numpy::MATH && p.len() == 2 => {
                let (x, y) = (self.reel(&p[0])?, self.reel(&p[1])?);
                p.clear();
                if n.nom == "pow" { let (x, y) = (self.r(x)?, self.r(y)?); let r = self.emet(|d| O::Deux(f64::powf, d, x, y))?; A::X(Type::Reel, self.emet(|d| O::Arrete(d, r))?) }
                else { let r = self.deux(match n.nom { "atan2" => f64::atan2, "fmod" => |x, y| x % y, _ => f64::copysign }, x, y)?; self.rend(Type::Reel, r) }
            }
            "hypot" if famille == numpy::MATH => { let mut s = S::K(0.0); for x in std::mem::take(&mut p) { let x = self.reel(&x)?; s = self.deux(f64::hypot, s, x)?; } self.rend(Type::Reel, s) }
            "log" if famille == numpy::MATH => {
                let s = self.reel(&p.remove(0))?;
                let r = self.r(s)?;
                let r = self.emet(|d| O::UnJuste(f64::ln, d, r))?;
                match arg(&mut p, "base") { None => A::X(Type::Reel, r), Some(b) => { let S::K(b) = self.reel(&b)? else { return Err(Abandon) }; let b = b.ln(); if b == 0.0 || !b.is_finite() { return Err(Abandon); } let b = self.r(S::K(b))?; A::X(Type::Reel, self.emet(|d| O::SurLibre(d, r, b))?) } }
            }
            "dist" if p.len() == 2 => { let (x, y) = (self.tab(&p[0]).ok_or(Abandon)?, self.tab(&p[1]).ok_or(Abandon)?); p.clear(); if x.forme != y.forme || x.forme.rang() != 1 { return Err(Abandon); } let (_, d) = self.par_paires(&x, &y, |l, x, y| l.terme(B::Moins, x, y))?; let r = self.plusieurs(norme, &d, 1)?; self.rend(Type::Reel, r[0]) }
            "add" | "subtract" | "multiply" | "divide" | "true_divide" | "power" | "mod" | "remainder" | "floor_divide" if p.len() == 2 && famille == numpy::NUMPY => {
                let y = p.pop().unwrap();
                let x = p.pop().unwrap();
                self.binaire(match n.nom { "add" => B::Plus, "subtract" => B::Moins, "multiply" => B::Fois, "divide" | "true_divide" => B::Sur, "power" => B::Puissance, "floor_divide" => B::Quotient, _ => B::Reste }, x, y, false)?
            }
            "maximum" | "minimum" | "fmax" | "fmin" | "arctan2" | "hypot" | "heaviside" if p.len() == 2 => {
                let (x, y) = (self.tab(&p[0]).ok_or(Abandon)?, self.tab(&p[1]).ok_or(Abandon)?);
                p.clear();
                let f: fn(f64, f64) -> f64 = match n.nom { "maximum" | "fmax" => f64::max, "minimum" | "fmin" => f64::min, "arctan2" => f64::atan2, "heaviside" => |x, y| if x > 0.0 { 1.0 } else if x < 0.0 { 0.0 } else { y }, _ => f64::hypot };
                if x.genre <= Type::Ent && y.genre <= Type::Ent && !matches!(n.nom, "arctan2" | "hypot" | "heaviside") { return Err(Abandon); }
                let (forme, cases) = self.par_paires(&x, &y, |l, x, y| l.deux(f, x, y))?;
                self.montre(Tab { forme, genre: Type::Reel, cases, vu: false })
            }
            "clip" => {
                let x = arg(&mut p, "a").ok_or(Abandon)?;
                let borne = |l: &Self, v: Option<A>, d: f64| match v { None | Some(A::V(Valeur::Rien)) => Ok(S::K(d)), Some(v) => l.reel(&v) };
                let (a, b) = (arg(&mut p, "a_min"), arg(&mut p, "a_max"));
                let (a, b) = (borne(self, a, f64::NEG_INFINITY)?, borne(self, b, f64::INFINITY)?);
                let t = self.tab(&x).ok_or(Abandon)?;
                if t.genre != Type::Reel { return Err(Abandon); }
                let cases = t.cases.iter().map(|s| { let s = self.deux(f64::max, *s, a)?; self.deux(f64::min, s, b) }).collect::<Fait<Vec<_>>>()?;
                self.montre(Tab { cases, ..t })
            }
            "where" if p.len() == 3 => {
                let (c, x, y) = (self.tab(&p[0]).ok_or(Abandon)?, self.tab(&p[1]).ok_or(Abandon)?, self.tab(&p[2]).ok_or(Abandon)?);
                p.clear();
                let forme = [&c, &x, &y].into_iter().map(|t| t.forme).max_by_key(|f| f.rang()).unwrap();
                if [&c, &x, &y].iter().any(|t| t.forme.rang() > 0 && t.forme != forme) { return Err(Abandon); }
                let genre = if x.genre > y.genre { x.genre } else { y.genre };
                let en = |t: &Tab, k: usize| t.cases[if t.cases.len() == 1 { 0 } else { k }];
                let mut cases = Vec::new();
                for k in 0..forme.nb() { let (c, x, y) = (self.r(en(&c, k))?, self.r(en(&x, k))?, self.r(en(&y, k))?); cases.push(S::R(self.emet(|d| O::Choix(d, c, x, y))?)); }
                self.montre(Tab { forme, genre, cases, vu: false })
            }
            "array" | "asarray" => {
                let x = arg(&mut p, "object").ok_or(Abandon)?;
                let reel = match arg(&mut p, "dtype") { None => false, Some(A::V(Valeur::Native(t))) if t.nom.starts_with("float") => true, _ => return Err(Abandon) };
                let mut t = self.tab(&x).ok_or(Abandon)?;
                if t.forme.rang() == 0 || (n.nom == "asarray" && matches!(x, A::Tab(_))) { return Err(Abandon); }
                if reel { t.genre = Type::Reel; }
                self.nouveau(t.forme, t.genre, t.cases)
            }
            "dot" | "inner" | "vdot" | "matmul" if p.len() == 2 && !base => {
                let y = p.pop().unwrap();
                let x = p.pop().unwrap();
                if self.scalaire(&x).is_some() && self.scalaire(&y).is_some() { self.binaire(B::Fois, x, y, false)? } else { let (x, y) = (self.tab(&x).ok_or(Abandon)?, self.tab(&y).ok_or(Abandon)?); let t = self.produit(&x, &y)?; self.montre(t) }
            }
            "cross" if p.len() == 2 => {
                let (x, y) = (self.tab(&p[0]).ok_or(Abandon)?, self.tab(&p[1]).ok_or(Abandon)?);
                p.clear();
                if x.forme != Forme::suite(3) || y.forme != Forme::suite(3) || (x.genre <= Type::Ent && y.genre <= Type::Ent) { return Err(Abandon); }
                let mut l = Vec::new();
                for (i, j) in [(1, 2), (2, 0), (0, 1)] { let (a, b) = (self.terme(B::Fois, x.cases[i], y.cases[j])?, self.terme(B::Fois, x.cases[j], y.cases[i])?); l.push(self.terme(B::Moins, a, b)?); }
                self.trois(l)
            }
            "norm" if p.len() == 1 && famille == numpy::NUMPY => { let t = self.tab(&p.remove(0)).ok_or(Abandon)?; let r = self.plusieurs(norme, &t.cases, 1)?; self.rend(Type::Reel, r[0]) }
            "sum" | "mean" | "prod" | "max" | "min" | "amax" | "amin" if p.len() == 1 && famille == numpy::NUMPY => {
                let t = self.tab(&p.remove(0)).ok_or(Abandon)?;
                if t.cases.is_empty() || (t.genre != Type::Reel && !matches!(n.nom, "mean")) { return Err(Abandon); }
                let r = match n.nom {
                    "sum" => self.plusieurs(somme_np, &t.cases, 1)?[0],
                    "mean" => { let s = self.plusieurs(somme_np, &t.cases, 1)?[0]; self.terme(B::Sur, s, S::K(t.cases.len() as f64))? }
                    "prod" => { let mut r = S::K(1.0); for s in t.cases { r = self.terme(B::Fois, r, s)?; } r }
                    s => { let (mut r, f): (S, fn(f64, f64) -> f64) = if s.ends_with("max") { (S::K(f64::NEG_INFINITY), f64::max) } else { (S::K(f64::INFINITY), f64::min) }; for s in t.cases { r = self.deux(f, r, s)?; } r }
                };
                self.rend(Type::Reel, r)
            }
            _ => return Err(Abandon),
        };
        if p.is_empty() && nommes.is_empty() { Ok(r) } else { Err(Abandon) }
    }
    fn interne(&mut self, n: &Rc<str>, p: Vec<A>, nommes: Nommes) -> Fait<A> {
        if !FONCTIONS_PURES.contains(&&**n) { return Err(Abandon); }
        let l: Option<Vec<Valeur>> = p.iter().map(|a| self.connue(a)).collect();
        if let Some(l) = l && nommes.is_empty() && l.iter().all(simple) { let v = self.m.interne(n, &mut Args::place(l)).map_err(|_| Abandon)?; return Ok(self.adopte(v)); }
        if !nommes.is_empty() { return Err(Abandon); }
        match (&**n, &p[..]) {
            ("interpolate", [x, y, t]) => {
                let t = self.reel(t)?;
                let mele = |l: &mut Self, x: S, y: S| -> Fait<S> { let d = l.terme(B::Moins, y, x)?; let d = l.terme(B::Fois, d, t)?; l.terme(B::Plus, x, d) };
                if let (Some(x), Some(y)) = (self.scalaire(x), self.scalaire(y)) { let r = mele(self, x.1, y.1)?; return Ok(self.rend(Type::Reel, r)); }
                let (x, y) = (self.point(x)?, self.point(y)?);
                let l = (0..3).map(|k| mele(self, x[k], y[k])).collect::<Fait<Vec<_>>>()?;
                Ok(self.trois(l))
            }
            ("inverse_interpolate", [x, y, v]) => {
                let (x, y, v) = (self.reel(x)?, self.reel(y)?, self.reel(v)?);
                let (a, b) = (self.terme(B::Moins, v, x)?, self.terme(B::Moins, y, x)?);
                let (a, b) = (self.r(a)?, self.r(b)?);
                Ok(A::X(Type::Reel, self.emet(|d| O::Sur(d, a, b))?))
            }
            ("sigmoid", [x]) if let Some((_, x)) = self.scalaire(x) => { let r = self.un(allures::sigmoide, x)?; Ok(self.rend(Type::Reel, r)) }
            ("normalize", [v]) => { let v = self.point(v)?; let l = self.plusieurs(unitaire, &v, 3)?; Ok(self.trois(l)) }
            ("rotate_vector", [v, t, reste @ ..]) if reste.len() < 2 => { let (v, t) = (self.point(v)?, self.reel(t)?); let u = match reste { [u] => self.point(u)?, _ => [S::K(0.0), S::K(0.0), S::K(1.0)] }; let l = self.plusieurs(tourne, &[v[0], v[1], v[2], t, u[0], u[1], u[2]], 3)?; Ok(self.trois(l)) }
            ("angle_of_vector", [v]) => { let v = self.point(v)?; let r = self.deux(f64::atan2, v[1], v[0])?; Ok(self.rend(Type::Reel, r)) }
            ("midpoint", [x, y]) => { let (x, y) = (self.point(x)?, self.point(y)?); let l = (0..3).map(|k| { let d = self.terme(B::Moins, y[k], x[k])?; let d = self.terme(B::Fois, d, S::K(0.5))?; self.terme(B::Plus, x[k], d) }).collect::<Fait<Vec<_>>>()?; Ok(self.trois(l)) }
            _ => Err(Abandon),
        }
    }

    /* ---------- appeler ---------- */
    /// Ouvre le cadre d'une fonction de l'auteur, ou prépare un générateur.
    fn ouvre(&mut self, code: &Rc<Code>, captures: Rc<Vec<Case>>, defauts: &[Option<A>], p: Vec<A>, mut nommes: Nommes) -> Fait<Option<A>> {
        if self.e.cadres.len() > 60 { return Err(Abandon); }
        let base = self.e.pile.len();
        let mut places = p.into_iter();
        for (k, n) in code.params.iter().enumerate() {
            let place = if k < code.places { places.next() } else { None };
            let nomme = nommes.iter().position(|x| x.0 == *n).map(|i| nommes.remove(i).1);
            if place.is_some() && nomme.is_some() { return Err(Abandon); }
            let v = place.or(nomme).or_else(|| defauts.get(k).cloned().flatten()).ok_or(Abandon)?;
            self.e.pile.push(v);
        }
        let reste: Vec<A> = places.collect();
        if code.reste { self.e.pile.push(A::Tuple(Rc::new(reste))); } else if !reste.is_empty() { return Err(Abandon); }
        if code.cles || !nommes.is_empty() { return Err(Abandon); }
        self.e.pile.resize(base + code.cases.len(), A::V(Valeur::Absent));
        for k in &code.boites { let k = base + *k as usize; let v = self.e.pile[k].clone(); self.e.pile[k] = A::Case(self.tas(Tas::Case(v))); }
        if code.produit { let cases = self.e.pile.split_off(base); return Ok(Some(A::Generateur(Rc::new(Source { code: code.clone(), captures, cases })))); }
        self.e.cadres.push(Cadre { code: code.clone(), captures, ip: 0, base, retour: base });
        Ok(None)
    }
    /// Toutes les valeurs d'un générateur, d'un coup : la fonction qui les reçoit ne fait rien d'autre entre deux.
    fn deroule(&mut self, g: &Source) -> Fait<Vec<A>> {
        if self.recoltes.len() > 6 { return Err(Abandon); }
        let (base, fond) = (self.e.pile.len(), self.e.cadres.len());
        self.e.pile.extend(g.cases.iter().cloned());
        self.e.cadres.push(Cadre { code: g.code.clone(), captures: g.captures.clone(), ip: 0, base, retour: base });
        self.recoltes.push(Vec::new());
        let r = self.marche(fond);
        let l = self.recoltes.pop().unwrap_or_default();
        r?;
        Ok(l)
    }
    fn appelle(&mut self, f: A, p: Vec<A>, mut nommes: Nommes) -> Fait<Option<A>> {
        self.compte(4)?;
        match f {
            A::Fonction(n) => self.ouvre(&n.code, n.captures.clone(), &n.defauts, p, nommes),
            A::Methode(m) => { let (o, n) = (&m.0, &m.1); self.methode(o.clone(), n, p, nommes) }
            A::V(v) => match &v {
                Valeur::Fonction(c) => { let d: Vec<Option<A>> = c.defauts.iter().map(|v| v.clone().map(A::V)).collect(); self.ouvre(&c.code, Rc::new(c.captures.iter().cloned().map(Case::Dehors).collect()), &d, p, nommes) }
                Valeur::Native(n) => self.native(n, p, nommes).map(Some),
                Valeur::Interne(n) => self.interne(n, p, nommes).map(Some),
                Valeur::Allure(x) => {
                    let [t] = &p[..] else { return Err(Abandon) };
                    match self.reel(t)? { S::K(t) if t.is_finite() => Ok(Some(A::V(Valeur::Reel(x.a(t))))), S::K(_) => Err(Abandon), S::R(r) => { self.p.allures.push(x.clone()); let k = (self.p.allures.len() - 1) as u16; Ok(Some(A::X(Type::Reel, self.emet(|d| O::Allure(k, d, r))?))) } }
                }
                Valeur::Liee(l) => { let mut q: Vec<A> = l.1.iter().cloned().map(A::V).collect(); q.extend(p); for (n, v) in &l.2 { if !nommes.iter().any(|x| x.0 == *n) { nommes.push((n.clone(), A::V(v.clone()))); } } self.appelle(A::V(l.0.clone()), q, nommes) }
                Valeur::Methode(m) if &*m.1 == "__retient__" => { let Valeur::Tuple(l) = &m.0 else { return Err(Abandon) }; self.appelle(A::V(l[0].clone()), p, nommes) }
                Valeur::Methode(m) if matches!(m.0, Valeur::Objet(_) | Valeur::Tableau(_) | Valeur::Tuple(_) | Valeur::Liste(_) | Valeur::Dict(_)) => self.methode(A::V(m.0.clone()), &m.1, p, nommes),
                Valeur::Objet(i) if let Donnees::Courbe(c) = &self.m.monde.o(*i).donnees => { let g = c.f.clone(); self.appelle(A::V(g), p, nommes) }
                Valeur::Objet(_) | Valeur::Instance(_) => { let g = self.m.classe_de(&v).and_then(|c| c.cherche("__call__")); let Some(Valeur::Fonction(g)) = g else { return Err(Abandon) }; let mut q = vec![A::V(v.clone())]; q.extend(p); self.appelle(A::V(Valeur::Fonction(g)), q, nommes) }
                Valeur::Descripteur(d) if let Descripteur::Statique(g) = &**d => self.appelle(A::V(g.clone()), p, nommes),
                _ => Err(Abandon),
            },
            _ => Err(Abandon),
        }
    }
    /// Ce que trouve `n` dans la classe d'un objet de l'auteur.
    fn dans_classe(&mut self, o: &Valeur, n: &str) -> Option<Valeur> { self.m.classe_de(o)?.cherche(n) }
    fn methode(&mut self, o: A, n: &Rc<str>, p: Vec<A>, nommes: Nommes) -> Fait<Option<A>> {
        if let A::V(v) = &o {
            match v {
                Valeur::Module(_) => { let f = self.m.attribut(v, n).map_err(|_| Abandon)?; return self.appelle(A::V(f), p, nommes); }
                Valeur::Instance(_) | Valeur::Objet(_) | Valeur::Scene | Valeur::Classe(_) | Valeur::Super(_) => {
                    let sien = match v { Valeur::Instance(i) => i.lit(n), Valeur::Objet(i) => { let famille = self.m.monde.o(*i).famille.is_some(); self.m.attr(*i, n).filter(|_| famille || !n.starts_with('_')) } Valeur::Scene => self.m.monde.attributs.get(n).cloned(), _ => None };
                    if let Some(f) = sien { return self.appelle(A::V(f), p, nommes); }
                    let (moi, trouve) = match v { Valeur::Super(s) => (s.0.clone(), self.m.classe_de(&s.0).and_then(|c| c.cherche_apres(&s.1, n))), v => (v.clone(), self.dans_classe(v, n)) };
                    match trouve {
                        Some(f @ Valeur::Fonction(_)) => { let mut q = Vec::with_capacity(p.len() + 1); if !matches!(v, Valeur::Classe(_)) { q.push(A::V(moi)); } q.extend(p); return self.appelle(A::V(f), q, nommes); }
                        Some(Valeur::Descripteur(d)) => match &*d { Descripteur::Statique(f) => return self.appelle(A::V(f.clone()), p, nommes), Descripteur::DeClasse(f) => { let c = self.m.classe_de(&moi).ok_or(Abandon)?; let mut q = vec![A::V(Valeur::Classe(c))]; q.extend(p); return self.appelle(A::V(f.clone()), q, nommes); } _ => return Err(Abandon) },
                        Some(_) => return Err(Abandon),
                        None => {}
                    }
                    let Valeur::Objet(i) = v else { return Err(Abandon) };
                    if !nommes.is_empty() { return Err(Abandon); }
                    if matches!(&**n, "underlying_function" | "function") && let Donnees::Courbe(c) = &self.m.monde.o(*i).donnees { let g = c.f.clone(); return self.appelle(A::V(g), p, nommes); }
                    if METHODES_PURES.contains(&&**n) && let Some(l) = p.iter().map(|a| self.connue(a)).collect::<Option<Vec<_>>>() { let v = self.m.methode(*i, n, Args::place(l)).map_err(|_| Abandon)?; return Ok(Some(self.adopte(v))); }
                    if matches!(&**n, "c2p" | "coords_to_point" | "polar_to_point" | "pr2pt") && matches!(self.m.monde.o(*i).donnees, Donnees::Reperes(_)) {
                        let l = if p.len() == 1 { self.point(&p[0])?.to_vec() } else { p.iter().map(|a| self.reel(a)).collect::<Fait<Vec<_>>>()? };
                        if l.is_empty() || l.len() > 3 { return Err(Abandon); }
                        let mut c = [l[0], l.get(1).copied().unwrap_or(S::K(0.0)), l.get(2).copied().unwrap_or(S::K(0.0))];
                        if n.starts_with('p') { if l.len() != 2 { return Err(Abandon); } let q = self.plusieurs(polaire, &l, 2)?; c = [q[0], q[1], S::K(0.0)]; }
                        let (l, _) = self.range(&c)?;
                        let d = self.cases(3)?;
                        self.pose(O::Repere(*i, d, l))?;
                        return Ok(Some(self.trois(vec![S::R(d), S::R(d + 1), S::R(d + 2)])));
                    }
                    return Err(Abandon);
                }
                Valeur::Texte(_) | Valeur::Tuple(_) | Valeur::Dict(_) | Valeur::Liste(_) | Valeur::Tableau(_) => {
                    let pure = match v { Valeur::Texte(_) | Valeur::Tuple(_) => true, Valeur::Dict(d) => d.defaut.is_none() && matches!(&**n, "get" | "keys" | "values" | "items" | "copy"), Valeur::Liste(_) => matches!(&**n, "index" | "count" | "copy"), _ => !matches!(&**n, "sort" | "fill" | "resize") };
                    if pure && nommes.is_empty() && let Some(l) = p.iter().map(|a| self.connue(a)).collect::<Option<Vec<_>>>() { let v = self.m.methode_du_moteur(v, n, Args::place(l)).map_err(|_| Abandon)?; return Ok(Some(self.adopte(v))); }
                }
                _ => return Err(Abandon),
            }
        }
        if let A::Liste(k) = o { return match (&**n, &p[..]) { ("append", [x]) => { let x = x.clone(); if let Tas::Liste(l) = &mut self.e.tas[k] { l.push(x); } Ok(Some(A::V(Valeur::Rien))) } ("extend", [x]) => { let e = self.elements(&x.clone())?; if let Tas::Liste(l) = &mut self.e.tas[k] { l.extend(e); } Ok(Some(A::V(Valeur::Rien))) } _ => Err(Abandon) }; }
        if let A::X(..) = o && &**n == "conjugate" { return Ok(Some(o)); }
        if let A::Z(x, y) = o && &**n == "conjugate" { let y = self.r(y)?; let y = self.emet(|d| O::Oppose(d, y))?; return Ok(Some(A::Z(x, S::R(y)))); }
        if self.est_tab(&o) {
            if &**n == "copy" { let t = self.tab(&o).ok_or(Abandon)?; return Ok(Some(self.nouveau(t.forme, t.genre, t.cases))); }
            if &**n == "tolist" { let t = self.tab(&o).ok_or(Abandon)?; if t.forme.rang() != 1 { return Err(Abandon); } let l = t.cases.iter().map(|s| self.rend(t.genre, *s)).collect(); return Ok(Some(A::Liste(self.tas(Tas::Liste(l))))); }
            if matches!(&**n, "sum" | "dot" | "max" | "min" | "mean" | "prod" | "clip" | "round") && let Some(Valeur::Native(f)) = numpy::module("np", n) { let mut q = vec![o]; q.extend(p); return self.native(f, q, nommes).map(Some); }
        }
        Err(Abandon)
    }
    fn attribut(&mut self, o: A, n: &Rc<str>) -> Fait<Option<A>> {
        Ok(Some(match &o {
            A::V(v @ Valeur::Module(_)) => A::V(self.m.attribut(v, n).map_err(|_| Abandon)?),
            A::V(v @ (Valeur::Instance(_) | Valeur::Objet(_) | Valeur::Scene | Valeur::Classe(_))) => {
                let sien = match v { Valeur::Instance(i) => i.lit(n), Valeur::Objet(i) => { let famille = self.m.monde.o(*i).famille.is_some(); self.m.attr(*i, n).filter(|_| famille || !n.starts_with('_')) } Valeur::Scene => self.m.monde.attributs.get(n).cloned(), _ => None };
                if let Some(x) = sien { return Ok(Some(A::V(x))); }
                match self.dans_classe(v, n) {
                    Some(Valeur::Descripteur(d)) => match &*d { Descripteur::Propriete { lit, garde: false, .. } if !matches!(v, Valeur::Classe(_)) => return self.appelle(A::V(lit.clone()), vec![o.clone()], Vec::new()), _ => return Err(Abandon) },
                    Some(Valeur::Fonction(_)) => A::Methode(Rc::new((o.clone(), n.clone()))),
                    Some(x) => A::V(x),
                    None => match v {
                        Valeur::Objet(_) if DIRECTS.contains(&&**n) => A::V(self.m.attribut(v, n).map_err(|_| Abandon)?),
                        Valeur::Objet(_) if METHODES_PURES.contains(&&**n) || matches!(&**n, "underlying_function" | "function") => A::Methode(Rc::new((o.clone(), n.clone()))),
                        Valeur::Scene if matches!(&**n, "camera" | "renderer") => A::V(self.m.attribut(v, n).map_err(|_| Abandon)?),
                        _ => return Err(Abandon),
                    },
                }
            }
            A::V(v) if simple(v) => { let r = self.m.attribut(v, n).map_err(|_| Abandon)?; if let Valeur::Methode(_) = r { A::Methode(Rc::new((o.clone(), n.clone()))) } else { A::V(r) } }
            A::X(Type::Reel, _) if &**n == "real" => o,
            A::X(Type::Reel, _) if &**n == "imag" => A::V(Valeur::Reel(0.0)),
            A::Z(x, y) if matches!(&**n, "real" | "imag") => self.rend(Type::Reel, if &**n == "real" { *x } else { *y }),
            A::Tab(k) => {
                let Tas::Tab(t) = &self.e.tas[*k] else { return Err(Abandon) };
                match &**n { "T" | "real" if t.forme.rang() == 1 => o, "size" => A::V(Valeur::Ent(t.cases.len() as i64)), "ndim" => A::V(Valeur::Ent(t.forme.rang() as i64)), "shape" => A::V(tuple(t.forme.liste().iter().map(|x| Valeur::Ent(*x as i64)).collect())), _ => A::Methode(Rc::new((o, n.clone()))) }
            }
            A::Liste(_) | A::Z(..) | A::X(..) => A::Methode(Rc::new((o, n.clone()))),
            _ => return Err(Abandon),
        }))
    }
    fn indice(&mut self, o: &A, k: &A) -> Fait<A> {
        let k = self.connue(k).ok_or(Abandon)?;
        if let A::V(v) = o {
            let pur = match v { Valeur::Dict(d) => d.defaut.is_none() && simple(&k), Valeur::Liste(_) | Valeur::Tuple(_) => true, Valeur::Objet(i) => matches!(k, Valeur::Ent(_)) && self.m.monde.o(*i).famille.is_none() && !matches!(self.m.monde.o(*i).classe, "Graph" | "VDict"), v => simple(v) };
            return if pur { self.m.indice(v, &k).map(A::V).map_err(|_| Abandon) } else { Err(Abandon) };
        }
        let rang = |i: i64, n: usize| usize::try_from(if i < 0 { i + n as i64 } else { i }).ok().filter(|i| *i < n).ok_or(Abandon);
        let coupe = |l: &[A], t: &[Option<i64>; 3]| -> Fait<Vec<A>> { let (d, n, p) = tableau::tranche(t, l.len()).map_err(|_| Abandon)?; Ok((0..n as i64).map(|j| l[(d as i64 + j * p) as usize].clone()).collect()) };
        match (o, &k) {
            (A::Tuple(l), Valeur::Ent(i)) => Ok(l[rang(*i, l.len())?].clone()),
            (A::Tuple(l), Valeur::Tranche(t)) => Ok(A::Tuple(Rc::new(coupe(l, t)?))),
            (A::Liste(j), Valeur::Ent(i)) => { let Tas::Liste(l) = &self.e.tas[*j] else { return Err(Abandon) }; Ok(l[rang(*i, l.len())?].clone()) }
            (A::Liste(j), Valeur::Tranche(t)) => { let Tas::Liste(l) = &self.e.tas[*j] else { return Err(Abandon) }; let l = coupe(l, t)?; Ok(A::Liste(self.tas(Tas::Liste(l)))) }
            (A::Tab(j), Valeur::Ent(i)) => {
                let Tas::Tab(t) = &self.e.tas[*j] else { return Err(Abandon) };
                if t.forme.rang() == 1 { return Ok(self.rend(t.genre, t.cases[rang(*i, t.cases.len())?])); }
                let l = self.elements(o)?;
                Ok(l[rang(*i, l.len())?].clone())
            }
            (A::Tab(j), Valeur::Tranche(s)) => {
                let Tas::Tab(t) = &mut self.e.tas[*j] else { return Err(Abandon) };
                if t.forme.rang() != 1 { return Err(Abandon); }
                t.vu = true;
                let (d, n, p) = tableau::tranche(s, t.cases.len()).map_err(|_| Abandon)?;
                let (genre, cases) = (t.genre, (0..n as i64).map(|j| t.cases[(d as i64 + j * p) as usize]).collect::<Vec<_>>());
                Ok(A::Tab(self.tas(Tas::Tab(Tab { forme: Forme::suite(cases.len()), genre, cases, vu: true }))))
            }
            (A::Tab(j), Valeur::Tuple(l)) if let [Valeur::Ent(a), Valeur::Ent(b)] = l[..] => {
                let Tas::Tab(t) = &self.e.tas[*j] else { return Err(Abandon) };
                let d = t.forme.liste();
                if d.len() != 2 { return Err(Abandon); }
                Ok(self.rend(t.genre, t.cases[rang(a, d[0])? * d[1] + rang(b, d[1])?]))
            }
            _ => Err(Abandon),
        }
    }
    fn pose_indice(&mut self, o: &A, k: &A, v: A) -> Fait<()> {
        let Some(Valeur::Ent(i)) = self.connue(k) else { return Err(Abandon) };
        let s = self.scalaire(&v);
        let rang = |n: usize| usize::try_from(if i < 0 { i + n as i64 } else { i }).ok().filter(|i| *i < n).ok_or(Abandon);
        match o {
            A::Liste(j) => if let Tas::Liste(l) = &mut self.e.tas[*j] { let k = rang(l.len())?; l[k] = v; Ok(()) } else { Err(Abandon) },
            A::Tab(j) => if let Tas::Tab(t) = &mut self.e.tas[*j] { let (_, s) = s.ok_or(Abandon)?; if t.vu || t.forme.rang() != 1 || t.genre != Type::Reel { return Err(Abandon); } let k = rang(t.cases.len())?; t.cases[k] = s; Ok(()) } else { Err(Abandon) },
            _ => Err(Abandon),
        }
    }

    /* ---------- suivre ---------- */
    fn lis(&mut self, f: &Valeur, entrees: &[Entree]) -> Fait<()> {
        let mut p = Vec::new();
        for e in entrees {
            p.push(match e {
                Entree::Reel => A::X(Type::Reel, self.case()?),
                Entree::Complexe => { let r = self.cases(2)?; A::Z(S::R(r), S::R(r + 1)) }
                Entree::Point | Entree::Suite(_) => { let n = if let Entree::Suite(n) = e { *n } else { 3 }; if n == 0 || n > CASES { return Err(Abandon); } let r = self.cases(n)?; self.trois((0..n).map(|k| S::R(r + k as R)).collect()) }
            });
        }
        self.p.entrees = self.p.cases.len();
        // Un point donné peut être changé par la fonction sans que personne le voie : il n'est qu'à elle.
        let mut premier = true;
        let mut f = f.clone();
        if let Valeur::Methode(m) = &f && let Valeur::Fonction(_) | Valeur::Liee(_) | Valeur::Allure(_) | Valeur::Native(_) = &m.0 {
            match (&*m.1, entrees) {
                ("__polaire", [Entree::Reel]) => self.enveloppe = Enveloppe::Polaire(0),
                ("__complexe", [Entree::Point]) => { self.enveloppe = Enveloppe::Complexe(2); p = vec![A::Z(S::R(0), S::R(1))]; }
                ("__complexe", [Entree::Reel, Entree::Reel, Entree::Reel, Entree::Reel]) => { self.enveloppe = Enveloppe::Complexe(2); p = vec![A::Z(S::R(0), S::R(1)), A::X(Type::Reel, 3)]; }
                _ => return Err(Abandon),
            }
            f = m.0.clone();
        }
        let mut r = self.appelle(A::V(f), p, Vec::new());
        loop {
            let fin = match r { Ok(Some(v)) => Ok(v), Ok(None) => self.marche(0), Err(e) => Err(e) };
            if fin.and_then(|v| self.conclut(&v)).is_err() {
                if premier && self.attente.is_empty() { return Err(Abandon); }
                self.p.ordres.push(O::Lent);
            }
            premier = false;
            if self.p.ordres.len() > ORDRES_MAX || self.pas > PAS_MAX { return Err(Abandon); }
            let Some((k, e)) = self.attente.pop() else { return Ok(()) };
            let ici = self.p.ordres.len() as u32;
            if let O::SiFaux(_, c) = &mut self.p.ordres[k] { *c = ici; }
            self.e = e;
            r = Ok(None);
        }
    }
    /// La valeur rendue, dans la forme attendue.
    fn conclut(&mut self, v: &A) -> Fait<()> {
        let l: Vec<S> = match self.enveloppe {
            Enveloppe::Polaire(t) => { let r = self.reel(v)?; let (c, s) = (self.un(f64::cos, S::R(t))?, self.un(f64::sin, S::R(t))?); vec![self.terme(B::Fois, r, c)?, self.terme(B::Fois, r, s)?, S::K(0.0)] }
            Enveloppe::Complexe(z) => { let q = match v { A::Z(x, y) => [*x, *y], v => match self.scalaire(v) { Some(x) => [x.1, S::K(0.0)], None => { let p = self.point(v)?; [p[0], p[1]] } } }; vec![q[0], q[1], S::R(z)] }
            Enveloppe::Rien => match self.attendu {
            Sortie::Nombre | Sortie::Brut => vec![match self.scalaire(v) { Some(x) => x.1, None => { let t = self.tab(v).filter(|t| t.cases.len() == 1 && self.est_tab(v)).ok_or(Abandon)?; t.cases[0] } }],
            Sortie::Point => match v { A::Z(x, y) => vec![*x, *y, S::K(0.0)], v => self.point(v)?.to_vec() },
            Sortie::Suite(n) => { let t = self.tab(v).filter(|t| t.forme == Forme::suite(n)).ok_or(Abandon)?; t.cases }
            },
        };
        let (k, n) = self.range(&l)?;
        self.pose(O::Rend(k, n))?;
        self.utile = true;
        Ok(())
    }
    /// Ouvre deux suites. Celle où le test est vrai continue ; l'autre reprendra à `faux`, avec ou sans le sommet de la pile.
    fn separe(&mut self, r: R, vrai: Option<usize>, faux: Option<usize>, garde_vrai: bool, garde_faux: bool, x: &A) -> Fait<()> {
        if !self.recoltes.is_empty() || self.attente.len() > 400 { return Err(Abandon); }
        let k = self.p.ordres.len();
        self.pose(O::SiFaux(r, 0))?;
        let sur = |b: bool| if let A::X(Type::Bool, _) = x { A::V(Valeur::Bool(b)) } else { x.clone() };
        let mut autre = self.e.clone();
        if garde_faux { autre.pile.push(sur(false)); }
        if let Some(ip) = faux { autre.cadres.last_mut().unwrap().ip = ip; }
        self.attente.push((k, autre));
        if garde_vrai { self.e.pile.push(sur(true)); }
        if let Some(ip) = vrai { self.e.cadres.last_mut().unwrap().ip = ip; }
        Ok(())
    }
    fn sors(&mut self) -> Fait<A> { self.e.pile.pop().ok_or(Abandon) }
    /// Suit la fonction jusqu'à ce que le cadre au-dessus de `fond` rende sa valeur.
    fn marche(&mut self, fond: usize) -> Fait<A> {
        loop {
            self.compte(1)?;
            let c = self.e.cadres.last_mut().unwrap();
            let (code, base) = (c.code.clone(), c.base);
            let op = code.ops[c.ip];
            c.ip += 1;
            let place = |k: u16| base + k as usize;
            macro_rules! saute { ($k:expr) => { self.e.cadres.last_mut().unwrap().ip = $k as usize } }
            macro_rules! resultat { ($r:expr) => { if let Some(v) = $r { self.e.pile.push(v); } } }
            match op {
                Op::Const(k) => self.e.pile.push(A::V(code.consts[k as usize].clone())),
                Op::Local(k) => { let v = self.e.pile[place(k)].clone(); if let A::V(Valeur::Absent) = v { return Err(Abandon); } self.e.pile.push(v); }
                Op::Cellule(k) => { let A::Case(j) = self.e.pile[place(k)] else { return Err(Abandon) }; let v = self.lit_case(&Case::Dedans(j))?; self.e.pile.push(v); }
                Op::Capture(k) => { let c = self.e.cadres.last().unwrap().captures[k as usize].clone(); let v = self.lit_case(&c)?; self.e.pile.push(v); }
                Op::Globale(k) => { let v = self.m.variables[k as usize].lit(); let v = if let Valeur::Absent = v { self.m.integre(k as usize).map_err(|_| Abandon)? } else { v }; self.e.pile.push(A::V(v)); }
                Op::PoseLocal(k) => { let v = self.sors()?; self.e.pile[place(k)] = v; }
                Op::PoseCellule(k) => { let v = self.sors()?; let A::Case(j) = self.e.pile[place(k)] else { return Err(Abandon) }; self.e.tas[j] = Tas::Case(v); }
                Op::PoseNeuve(k) | Op::PoseCelluleNeuve(k) => { let v = self.sors()?; let j = self.tas(Tas::Case(v)); self.e.pile[place(k)] = A::Case(j); }
                Op::Renouvelle(k) => if let A::Case(_) = self.e.pile[place(k)] { let j = self.tas(Tas::Case(A::V(Valeur::Absent))); self.e.pile[place(k)] = A::Case(j); },
                Op::PoseCapture(k) => { let v = self.sors()?; let Case::Dedans(j) = self.e.cadres.last().unwrap().captures[k as usize] else { return Err(Abandon) }; self.e.tas[j] = Tas::Case(v); }
                Op::Attribut(k) => { let o = self.sors()?; let r = self.attribut(o, &code.noms[k as usize])?; resultat!(r); }
                Op::Indice => { let k = self.sors()?; let o = self.sors()?; let v = self.indice(&o, &k)?; self.e.pile.push(v); }
                Op::PoseIndice => { let k = self.sors()?; let o = self.sors()?; let v = self.sors()?; self.pose_indice(&o, &k, v)?; }
                Op::Binaire(b) | Op::Augmente(b) => { let y = self.sors()?; let x = self.sors()?; let v = self.binaire(b, x, y, matches!(op, Op::Augmente(_)))?; self.e.pile.push(v); }
                Op::Compare(c) => { let y = self.sors()?; let x = self.sors()?; let v = self.compare(c, &x, &y)?; self.e.pile.push(v); }
                Op::Moins => {
                    let x = self.sors()?;
                    let v = match &x {
                        A::V(v) => { if !simple(v) { return Err(Abandon); } let v = match v { Valeur::Reel(x) => Valeur::Reel(-x), v => self.m.oppose(v).map_err(|_| Abandon)? }; self.adopte(v) }
                        // Python calcule « 0 − n » pour un booléen ; un entier et un réel changent de signe.
                        A::X(t, r) => { let r = *r; A::X(if *t == Type::Bool { Type::Ent } else { *t }, if *t == Type::Reel { self.emet(|d| O::Oppose(d, r))? } else { let z = self.r(S::K(0.0))?; self.emet(|d| O::Moins(d, z, r))? }) }
                        A::Z(x, y) => { let (x, y) = (self.r(*x)?, self.r(*y)?); A::Z(S::R(self.emet(|d| O::Oppose(d, x))?), S::R(self.emet(|d| O::Oppose(d, y))?)) }
                        x => { let t = self.tab(x).filter(|_| self.est_tab(x)).ok_or(Abandon)?; let k = Tab { forme: Forme::default(), genre: Type::Ent, cases: vec![S::K(-1.0)], vu: false }; let t = self.tableaux(B::Fois, &t, &k)?; self.montre(t) }
                    };
                    self.e.pile.push(v);
                }
                Op::Plus => { let x = self.sors()?; if self.scalaire(&x).is_none() && !self.est_tab(&x) { return Err(Abandon); } self.e.pile.push(x); }
                Op::Non => { let x = self.sors()?; let v = match self.verite(&x)? { Ok(b) => A::V(Valeur::Bool(!b)), Err(r) => A::X(Type::Bool, self.emet(|d| O::Non(d, r))?) }; self.e.pile.push(v); }
                Op::Saute(k) => saute!(k),
                Op::SiFaux(k) => { let x = self.sors()?; match self.verite(&x)? { Ok(true) => {} Ok(false) => saute!(k), Err(r) => self.separe(r, None, Some(k as usize), false, false, &x)? } }
                Op::SiVrai(k) => { let x = self.sors()?; match self.verite(&x)? { Ok(false) => {} Ok(true) => saute!(k), Err(r) => self.separe(r, Some(k as usize), None, false, false, &x)? } }
                Op::GardeSiFaux(k) => { let x = self.sors()?; match self.verite(&x)? { Ok(true) => {} Ok(false) => { self.e.pile.push(x); saute!(k); } Err(r) => self.separe(r, None, Some(k as usize), false, true, &x)? } }
                Op::GardeSiVrai(k) => { let x = self.sors()?; match self.verite(&x)? { Ok(false) => {} Ok(true) => { self.e.pile.push(x); saute!(k); } Err(r) => self.separe(r, Some(k as usize), None, true, false, &x)? } }
                Op::Iter => {
                    let x = self.sors()?;
                    let s = match &x {
                        A::Iter(_) => { self.e.pile.push(x); continue; }
                        A::V(Valeur::Plage(p)) => Suite::Plage(**p, 0),
                        A::Liste(k) => Suite::Liste(*k, 0),
                        // Ce que retient un générateur pourrait changer pendant la boucle.
                        A::Generateur(_) => return Err(Abandon),
                        x => Suite::Valeurs(Rc::new(self.elements(x)?), 0),
                    };
                    let k = self.tas(Tas::Iter(s));
                    self.e.pile.push(A::Iter(k));
                }
                Op::Suivant(k) => { let Some(A::Iter(i)) = self.e.pile.last() else { return Err(Abandon) }; match self.suivant(*i)? { Some(v) => self.e.pile.push(v), None => { self.e.pile.pop(); saute!(k); } } }
                Op::Liste(n) => { let k = self.e.pile.len() - n as usize; let l = self.e.pile.split_off(k); let k = self.tas(Tas::Liste(l)); self.e.pile.push(A::Liste(k)); }
                Op::Tuple(n) => { let k = self.e.pile.len() - n as usize; let l = self.e.pile.split_off(k); let v = if l.iter().all(|a| matches!(a, A::V(_))) { A::V(tuple(l.into_iter().map(|a| if let A::V(v) = a { v } else { Valeur::Rien }).collect())) } else { A::Tuple(Rc::new(l)) }; self.e.pile.push(v); }
                Op::Tranche => { let mut r = [None; 3]; for r in r.iter_mut().rev() { match self.sors()? { A::V(Valeur::Rien) => {} A::V(v) if super::vm::fin(&v) => return Err(Abandon), A::V(v) => *r = Some(self.m.entier(&v).map_err(|_| Abandon)?), _ => return Err(Abandon) } } self.e.pile.push(A::V(Valeur::Tranche(Rc::new(r)))); }
                Op::Ajoute(n) => { let v = self.sors()?; let k = self.e.pile.len() - 1 - n as usize; let A::Liste(j) = self.e.pile[k] else { return Err(Abandon) }; if let Tas::Liste(l) = &mut self.e.tas[j] { l.push(v); } }
                Op::Etend => { let v = self.sors()?; let e = self.elements(&v)?; let Some(A::Liste(j)) = self.e.pile.last() else { return Err(Abandon) }; if let Tas::Liste(l) = &mut self.e.tas[*j] { l.extend(e); } }
                Op::Depaquete(n) => { let v = self.sors()?; let l = self.elements(&v)?; if l.len() != n as usize { return Err(Abandon); } self.e.pile.extend(l.into_iter().rev()); }
                Op::Depile | Op::Jette => { self.sors()?; }
                Op::Double => { let v = self.e.pile.last().cloned().ok_or(Abandon)?; self.e.pile.push(v); }
                Op::Double2 => { let k = self.e.pile.len() - 2; let (a, b) = (self.e.pile[k].clone(), self.e.pile[k + 1].clone()); self.e.pile.extend([a, b]); }
                Op::Echange => { let k = self.e.pile.len(); self.e.pile.swap(k - 1, k - 2); }
                Op::Monte3 => { let v = self.sors()?; let k = self.e.pile.len() - 2; self.e.pile.insert(k, v); }
                Op::Appel(n) => { let p = self.e.pile.split_off(self.e.pile.len() - n as usize); let f = self.sors()?; let r = self.appelle(f, p, Vec::new())?; resultat!(r); }
                Op::AppelNomme(n, k) => { let noms = &code.appels[k as usize]; let mut p = self.e.pile.split_off(self.e.pile.len() - n as usize); let v = p.split_off(p.len() - noms.len()); let f = self.sors()?; let r = self.appelle(f, p, noms.iter().cloned().zip(v).collect())?; resultat!(r); }
                Op::AppelMethode(n, k) => { let p = self.e.pile.split_off(self.e.pile.len() - n as usize); let o = self.sors()?; let r = self.methode(o, &code.noms[k as usize], p, Vec::new())?; resultat!(r); }
                Op::AppelMethodeNomme(n, k) => { let (nom, noms) = code.appels[k as usize].split_first().unwrap(); let mut p = self.e.pile.split_off(self.e.pile.len() - n as usize); let v = p.split_off(p.len() - noms.len()); let o = self.sors()?; let r = self.methode(o, nom, p, noms.iter().cloned().zip(v).collect())?; resultat!(r); }
                Op::AppelVariable => {
                    let (d, l) = (self.sors()?, self.sors()?);
                    let f = self.sors()?;
                    if !matches!(&d, A::V(Valeur::Dict(d)) if d.borrow().is_empty()) { return Err(Abandon); }
                    let p = self.elements(&l)?;
                    let r = self.appelle(f, p, Vec::new())?;
                    resultat!(r);
                }
                Op::Dict(0) => self.e.pile.push(A::V(Valeur::Dict(super::dico::Dico::new(super::dico::Table::default())))),
                Op::EtendDict => { if !matches!(self.sors()?, A::V(Valeur::Dict(d)) if d.borrow().is_empty()) { return Err(Abandon); } }
                Op::Fonction(k) => {
                    let c = code.codes[k as usize].clone();
                    let mut defauts = Vec::new();
                    for a in c.avec_defaut.iter().rev() { defauts.push(if *a { Some(self.sors()?) } else { None }); }
                    defauts.reverse();
                    let mut captures = Vec::new();
                    for (ici, k) in &c.captures { captures.push(if *ici { let A::Case(j) = self.e.pile[place(*k)] else { return Err(Abandon) }; Case::Dedans(j) } else { self.e.cadres.last().unwrap().captures[*k as usize].clone() }); }
                    self.e.pile.push(A::Fonction(Rc::new(Nee { code: c, captures: Rc::new(captures), defauts })));
                }
                Op::Retour => {
                    let v = self.sors()?;
                    let c = self.e.cadres.pop().unwrap();
                    self.e.pile.truncate(c.retour);
                    if self.e.cadres.len() == fond { return Ok(v); }
                    self.e.pile.push(v);
                }
                // Le générateur donne sa valeur et repart aussitôt.
                Op::Produit => { if self.e.cadres.len() != fond + 1 { return Err(Abandon); } let v = self.sors()?; self.recoltes.last_mut().ok_or(Abandon)?.push(v); self.e.pile.push(A::V(Valeur::Rien)); }
                // Dans un « try », une division par zéro a sa réponse : l'appel ordinaire la donnera.
                Op::Essaie(_) => self.p.essais = true,
                Op::FinEssai => {}
                Op::Surveille(_) => {}
                _ => return Err(Abandon),
            }
        }
    }
    fn lit_case(&self, c: &Case) -> Fait<A> {
        let v = match c { Case::Dehors(c) => A::V(c.lit()), Case::Dedans(j) => if let Tas::Case(v) = &self.e.tas[*j] { v.clone() } else { return Err(Abandon) } };
        if let A::V(Valeur::Absent) = v { Err(Abandon) } else { Ok(v) }
    }
}

/// Une fonction de l'auteur que le moteur va relever en beaucoup de points.
pub struct Releve<'f> { f: &'f Valeur, p: Option<Programme>, entrees: &'static [Entree], sortie: Sortie }
impl<'f> Releve<'f> {
    pub fn new(m: &mut Machine, f: &'f Valeur, entrees: &'static [Entree], sortie: Sortie) -> Releve<'f> { Releve { p: m.compile_a_part(f, entrees, sortie), f, entrees, sortie } }
    /// Sans rien compiler : pour quelques appels seulement.
    pub fn simple(f: &'f Valeur, entrees: &'static [Entree], sortie: Sortie) -> Releve<'f> { Releve { f, p: None, entrees, sortie } }
    /// L'image, comme par un appel ordinaire ; `None` là où la fonction n'est pas définie.
    pub fn image(&mut self, m: &mut Machine, x: &[f64]) -> Res<Option<P3>> {
        if let Some(p) = &mut self.p {
            m.pas(p.cout())?;
            match p.calcule(&m.monde, x) {
                Issue::Juste => return Ok(Some([p.sortie[0], p.sortie.get(1).copied().unwrap_or(0.0), p.sortie.get(2).copied().unwrap_or(0.0)])),
                Issue::Indefini => return Ok(None),
                Issue::Lent => {}
            }
        }
        match self.lente(m, x) { Ok(p) => Ok(Some(p)), Err(e) if e.domaine() => Ok(None), Err(e) => Err(e) }
    }
    /// La même, où un point sans image est une erreur.
    pub fn sure(&mut self, m: &mut Machine, x: &[f64]) -> Res<P3> { match self.image(m, x)? { Some(p) => Ok(p), None => self.lente(m, x) } }
    fn lente(&self, m: &mut Machine, x: &[f64]) -> Res<P3> {
        let mut x = x.iter().copied();
        let mut p = Vec::with_capacity(self.entrees.len());
        for e in self.entrees { let mut u = || x.next().unwrap_or(0.0); p.push(match e { Entree::Reel => Valeur::Reel(u()), Entree::Complexe => { let a = u(); Valeur::Complexe(a, u()) } Entree::Point => { let a = u(); let b = u(); super::valeurs::vecteur([a, b, u()]) } Entree::Suite(n) => super::valeurs::vecteur((0..*n).map(|_| u()).collect::<Vec<_>>()) }); }
        let v = m.rappelle(self.f, p)?;
        match self.sortie { Sortie::Nombre => Ok([m.nombre(&v)?, 0.0, 0.0]), Sortie::Brut => Ok([v.nombre().unwrap_or(f64::NAN), 0.0, 0.0]), _ => m.point(&v) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::couleurs::Theme;
    use crate::langage::syntaxe;

    const DECOR: &str = "
from manim import *
from functools import partial, lru_cache
import math
coefficients = [1, -2, 0.5, 3]
decalage = np.array([0.5, 1.5, 2.5])
tourne = np.array([[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]])
compteur = []
texte_long = 'oui'
reglages = {'a': 2, 'b': [1, 2, 3], 'f': lambda x: x + 1}
echelle = 2
def poly(x, a, b=1, c=0): return a * x ** 2 + b * x + c
def horner(x):
    r = 0
    for c in reversed(coefficients): r = r * x + c
    return r
def morceaux(x):
    if x < -2: return 1
    elif x < 0:
        y = x + 1
        return y * 2
    if x == 1: raise ValueError('interdit')
    s = 0
    for k in range(3):
        if x > k: s += 1
        else: break
    return s
def newton(x):
    for _ in range(6): x = x - (x ** 2 - 2) / (2 * x)
    return x
def essaie(x):
    try: return 1 / (x - 1)
    except ZeroDivisionError: return 0
def recursive(x, n=5): return 1 if n == 0 else 1 + x / n * recursive(x, n - 1)
def par_boucle(x):
    s, signe = 0, 1
    for i, c in enumerate(coefficients):
        s += signe * c * x ** i
        signe = -signe
    for a, b in zip([1, 2], (x, x * x)): s += a * b
    return s
def tant_que(x):
    n = 0
    y = abs(x)
    while y < 10 and n < 12:
        y = y * 1.5 + 0.1
        n += 1
    return n + y
def dans_dico(x): return reglages['a'] * reglages['f'](x) + sum(reglages['b']) + reglages.get('c', 4)
def globale(x): return echelle * x
def compose(f, g): return lambda x: f(g(x))
@lru_cache
def memoire(x): return x * 3
def puissance(x):
    l = [x]
    for _ in range(4): l.append(l[-1] * x)
    l[0] = 7
    return sum(l) + l[1:3][0]
def spirale(t):
    r = 0.1 * t
    x, y = r * np.cos(t), r * np.sin(t)
    return np.array([x, y, 0])
def bezier_auteur(t):
    p = [np.array([0.0, 0, 0]), np.array([1.0, 2, 0]), np.array([3.0, 0, 0])]
    while len(p) > 1: p = [(1 - t) * a + t * b for a, b in zip(p, p[1:])]
    return p[0]
def en_place(t):
    r = np.zeros(3)
    r += t * RIGHT
    r[1] = t ** 2
    r *= 2
    return r
def selle(u, v):
    z = u ** 2 - v ** 2
    if abs(z) > 2: z = 2 * np.sign(z)
    return np.array([u, v, z / 3])
def charge(p):
    d = np.linalg.norm(p)
    if d < 0.5: return np.zeros(3)
    return p / d ** 3
def deux_charges(p):
    s = ORIGIN
    for q, c in ((1, LEFT), (-1, RIGHT)):
        r = p - c
        s = s + q * r / (np.linalg.norm(r) ** 3 + 0.01)
    return s
class Outil:
    k = 3
    def __init__(self, a): self.a = a
    def __call__(self, x): return self.a * x
    def methode(self, x): return self.aide(x) + self.k
    def aide(self, x): return x ** self.a
    @property
    def double(self): return 2 * self.a
    def par_propriete(self, x): return self.double * x
    @staticmethod
    def statique(x): return x - 1
instance = Outil(2)
suiveur = ValueTracker(1.5)
point = Dot([0.25, 1, 0])
axes = Axes(x_range=[-3, 3], y_range=[-2, 5])
axes3 = ThreeDAxes()
plan = PolarPlane()
courbe = axes.plot(lambda x: x ** 2)
";

    /// Chaque fonction compilée donne exactement ce que donne l'appel ordinaire, partout, trous et fautes compris.
    #[test]
    fn une_fonction_compilee_ne_change_rien() {
        let liste = include_str!("../../tests/python/rapide.txt");
        let fonctions: Vec<(&str, bool, &str)> = liste.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()).map(|l| { let (t, f) = l.split_once(" | ").unwrap(); (t, t.contains("lent"), f) }).collect();
        assert!(fonctions.len() > 100);
        let mut m = Machine::new(Theme::Clair);
        let source: String = std::iter::once(DECOR.to_string()).chain(fonctions.iter().enumerate().map(|(k, f)| format!("__f{k} = {}\n", f.2))).collect();
        m.programme(&syntaxe::lis(&source).unwrap()).unwrap();
        let t: Vec<f64> = (-40..=40).map(|k| f64::from(k) * 0.1).chain([0.0, 1.0, -1.0, 2.0, 1e-9, -0.3333, std::f64::consts::PI, 7.77, 250.0]).collect();
        let mut faux = Vec::new();
        for (k, (genre, lent, texte)) in fonctions.iter().enumerate() {
            let f = m.nom_pose(&format!("__f{k}")).unwrap();
            let entrees: &'static [Entree] = match genre.split(' ').next().unwrap() { "r" => &[Entree::Reel], "rr" => &[Entree::Reel, Entree::Reel], "p" => &[Entree::Point], _ => &[Entree::Complexe] };
            let sortie = if genre.contains("> n") { Sortie::Nombre } else { Sortie::Point };
            let p = m.compile_a_part(&f, entrees, sortie);
            if p.is_none() != *lent { faux.push(format!("{texte} : {}", if *lent { "se compile, alors qu'elle ne le devrait pas" } else { "ne se compile pas" })); }
            let Some(mut p) = p else { continue };
            let n = match entrees[0] { Entree::Point => 3, Entree::Complexe => 2, _ => entrees.len() };
            let r = Releve::simple(&f, entrees, sortie);
            let mut justes = 0;
            for (i, _) in t.iter().enumerate() {
                let x: Vec<f64> = (0..n).map(|j| t[(i * (1 + 7 * j) + 3 * j) % t.len()]).collect();
                m.budget = 1_000_000;
                let attendu = r.lente(&mut m, &x);
                match (p.calcule(&m.monde, &x), attendu) {
                    (Issue::Lent, _) => {}
                    (Issue::Juste, Ok(q)) if p.sortie.iter().zip(&q).all(|(a, b)| a.to_bits() == b.to_bits() || (*a == 0.0 && *b == 0.0)) => justes += 1,
                    (Issue::Indefini, Err(e)) if e.domaine() => justes += 1,
                    (i, q) => { faux.push(format!("{texte} en {x:?} : {i:?} {:?} au lieu de {}", p.sortie, match q { Ok(q) => format!("{q:?}"), Err(e) => e.message })); break; }
                }
            }
            if justes * 3 < t.len() { faux.push(format!("{texte} : {justes} points seulement sans l'appel ordinaire")); }
        }
        assert!(faux.is_empty(), "\n{}", faux.join("\n"));
    }
}
