//! Tableaux de numpy : des nombres rangés en une à six dimensions. Une ligne, une colonne ou une tranche est une
//! vue : la modifier modifie le tableau d'origine. Un tableau de complexes range ses parties deux par deux.
use super::valeurs::{Valeur, horloge, reel};
use std::cell::Cell;
use std::rc::Rc;
pub mod noyau;

pub const DIMS: usize = 6;
/// Nombre de cases au plus : un calcul démesuré s'arrête avec une phrase, pas en épuisant la mémoire.
pub const CASES_MAX: usize = 10_000_000;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Type { Bool, Ent, Reel, Complexe }

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Forme { n: u8, d: [u32; DIMS] }
impl Forme {
    pub fn new(l: &[usize]) -> Result<Forme, String> {
        if l.len() > DIMS { return Err(format!("Un tableau a {DIMS} dimensions au plus.")); }
        if l.iter().product::<usize>() > CASES_MAX || l.iter().any(|x| *x > CASES_MAX) { return Err("Ce tableau est trop grand.".into()); }
        let mut d = [0; DIMS];
        for (x, y) in d.iter_mut().zip(l) { *x = *y as u32; }
        Ok(Forme { n: l.len() as u8, d })
    }
    pub fn suite(n: usize) -> Forme { Forme::rangee(&[n]) }
    fn rangee(l: &[usize]) -> Forme { let mut d = [0; DIMS]; for (x, y) in d.iter_mut().zip(l) { *x = *y as u32; } Forme { n: l.len() as u8, d } }
    pub fn dims(&self) -> &[u32] { &self.d[..self.n as usize] }
    pub fn liste(&self) -> Vec<usize> { self.dims().iter().map(|x| *x as usize).collect() }
    pub fn rang(&self) -> usize { self.n as usize }
    pub fn nb(&self) -> usize { self.dims().iter().fold(1, |n, x| n.saturating_mul(*x as usize)) }
    /// Pas entre deux cases voisines de chaque dimension, quand tout est rangé à la suite.
    fn pas(&self) -> [i32; DIMS] { let mut p = [0; DIMS]; let mut s = 1; for k in (0..self.rang()).rev() { p[k] = s; s *= self.d[k] as i32; } p }
    pub fn montre(&self) -> String { let l: Vec<String> = self.dims().iter().map(u32::to_string).collect(); if l.len() == 1 { format!("({},)", l[0]) } else { format!("({})", l.join(", ")) } }
}

enum Cases { Petit([Cell<f64>; 4]), Grand(Box<[Cell<f64>]>), Vue { de: Rc<Tableau>, debut: usize, pas: [i32; DIMS] } }
pub struct Tableau { pub forme: Forme, pub genre: Type, cases: Cases, pub epoque: Cell<u32>,
    /// Constante de Manim (`UP`, `ORIGIN`…) : `+=` en fait une copie, au lieu de déplacer le haut pour toute la scène.
    pub fige: bool }

/// Ce que désigne un indice : une vue, ou des cases prises une à une.
enum Choix { Vue(usize, Forme, [i32; DIMS]), Cases(Vec<usize>, Forme) }

impl Tableau {
    pub fn new(forme: Forme, genre: Type, v: Vec<f64>) -> Rc<Tableau> {
        debug_assert_eq!(v.len(), forme.nb() * if genre == Type::Complexe { 2 } else { 1 });
        let cases = if v.len() <= 4 { let c = [0, 1, 2, 3].map(|k| Cell::new(v.get(k).copied().unwrap_or(0.0))); Cases::Petit(c) } else { Cases::Grand(v.into_iter().map(Cell::new).collect()) };
        Rc::new(Tableau { forme, genre, cases, epoque: Cell::new(horloge()), fige: false })
    }
    pub fn point(p: [f64; 3], fige: bool) -> Rc<Tableau> { Rc::new(Tableau { forme: Forme::suite(3), genre: Type::Reel, cases: Cases::Petit([p[0], p[1], p[2], 0.0].map(Cell::new)), epoque: Cell::new(horloge()), fige }) }
    pub fn suite(v: Vec<f64>) -> Rc<Tableau> { let f = Forme::suite(v.len()); Tableau::new(f, Type::Reel, v) }
    pub fn grille(l: &[Vec<f64>]) -> Rc<Tableau> { let n = l.first().map_or(0, Vec::len); Tableau::new(Forme::rangee(&[l.len(), n]), Type::Reel, l.concat()) }

    /// Le tableau qui possède les cases : lui-même, ou celui dont il est une vue.
    pub fn racine(self: &Rc<Tableau>) -> &Rc<Tableau> { if let Cases::Vue { de, .. } = &self.cases { de } else { self } }
    fn stock(&self) -> &[Cell<f64>] { match &self.cases { Cases::Petit(c) => &c[..], Cases::Grand(c) => c, Cases::Vue { de, .. } => de.stock() } }
    fn large(&self) -> usize { if self.genre == Type::Complexe { 2 } else { 1 } }
    fn repere(&self) -> (usize, [i32; DIMS]) { if let Cases::Vue { debut, pas, .. } = &self.cases { (*debut, *pas) } else { (0, self.forme.pas()) } }
    pub fn len(&self) -> usize { self.forme.dims().first().map_or(0, |x| *x as usize) }
    pub fn est_vide(&self) -> bool { self.forme.nb() == 0 }

    /// Tous les nombres, dans l'ordre de lecture ; pour des complexes, partie réelle puis imaginaire de chacun.
    pub fn nombres(&self) -> Vec<f64> {
        let (n, l) = (self.forme.nb(), self.large());
        if noyau::est_vue(self) { return self.releve(); }
        self.stock()[..n * l].iter().map(Cell::get).collect()
    }
    /// Les cases à la suite, sans copie quand elles le sont déjà ; sinon `garde` les reçoit.
    fn a_la_suite<'a>(&'a self, garde: &'a mut Vec<f64>) -> &'a [Cell<f64>] {
        if noyau::est_vue(self) { *garde = self.releve(); return Cell::from_mut(garde.as_mut_slice()).as_slice_of_cells(); }
        &self.stock()[..self.forme.nb() * self.large()]
    }
    /// Trois coordonnées, sans rien allouer : le cas de loin le plus courant.
    pub fn en_point(&self) -> Option<[f64; 3]> {
        if self.forme.rang() != 1 || self.genre == Type::Complexe || !(2..=3).contains(&self.len()) { return None; }
        let (d, p) = self.repere();
        let s = self.stock();
        let x = |k: usize| s[(d as i32 + p[0] * k as i32) as usize].get();
        Some([x(0), x(1), if self.len() == 3 { x(2) } else { 0.0 }])
    }
    fn valeur(&self, r: usize) -> Valeur {
        let s = self.stock();
        match self.genre { Type::Bool => Valeur::Bool(s[r].get() != 0.0), Type::Ent => Valeur::Ent(s[r].get() as i64), Type::Reel => Valeur::Reel(s[r].get()), Type::Complexe => Valeur::Complexe(s[2 * r].get(), s[2 * r + 1].get()) }
    }
    /// Le k-ième élément : un nombre, ou une ligne si le tableau a plusieurs dimensions.
    pub fn element(self: &Rc<Tableau>, k: usize) -> Valeur {
        let (d, p) = self.repere();
        let d = (d as i32 + p[0] * k as i32) as usize;
        if self.forme.rang() <= 1 { return self.valeur(d); }
        let mut pas = [0; DIMS];
        pas[..DIMS - 1].copy_from_slice(&p[1..]);
        let mut f = Forme { n: self.forme.n - 1, d: [0; DIMS] };
        f.d[..DIMS - 1].copy_from_slice(&self.forme.d[1..]);
        Valeur::Tableau(self.vue(d, f, pas))
    }
    pub fn seul(&self) -> Option<Valeur> { (self.forme.nb() == 1).then(|| self.valeur(self.repere().0)) }
    fn vue(self: &Rc<Tableau>, debut: usize, forme: Forme, pas: [i32; DIMS]) -> Rc<Tableau> { Rc::new(Tableau { forme, genre: self.genre, cases: Cases::Vue { de: self.racine().clone(), debut, pas }, epoque: Cell::new(0), fige: false }) }
    pub fn copie(&self) -> Rc<Tableau> { Tableau::new(self.forme, self.genre, self.nombres()) }

    /// État des cases, pour le journal : tout le stock, ou l'échange avec un état gardé.
    pub fn etat(&self) -> Vec<f64> { self.stock().iter().map(Cell::get).collect() }
    pub fn echange(&self, v: &mut [f64]) { for (c, x) in self.stock().iter().zip(v) { *x = c.replace(*x); } }

    pub fn converti(&self, t: Type) -> Rc<Tableau> {
        let v = self.nombres();
        let v = match (self.genre, t) {
            (Type::Complexe, Type::Complexe) => v,
            (_, Type::Complexe) => v.into_iter().flat_map(|x| [x, 0.0]).collect(),
            (Type::Complexe, _) => v.chunks(2).map(|c| c[0]).collect(),
            (_, Type::Ent) => v.into_iter().map(f64::trunc).collect(),
            (_, Type::Bool) => v.into_iter().map(|x| f64::from(u8::from(x != 0.0))).collect(),
            _ => v,
        };
        Tableau::new(self.forme, t, v)
    }
    pub fn range(&self, l: &[i64]) -> Result<Rc<Tableau>, String> {
        let n = self.forme.nb();
        let connu: usize = l.iter().filter(|x| **x >= 0).map(|x| *x as usize).product();
        let d: Vec<usize> = l.iter().map(|x| if *x < 0 { n.checked_div(connu).unwrap_or(0) } else { *x as usize }).collect();
        if l.iter().filter(|x| **x < 0).count() > 1 || d.iter().product::<usize>() != n { return Err(format!("Un tableau de {n} nombres ne se range pas en {}.", Forme::new(&d)?.montre())); }
        Ok(Tableau::new(Forme::new(&d)?, self.genre, self.nombres()))
    }
    pub fn transpose(self: &Rc<Tableau>) -> Rc<Tableau> {
        let n = self.forme.rang();
        if n < 2 { return self.clone(); }
        let (d, p) = self.repere();
        let (mut f, mut q) = (self.forme, p);
        for k in 0..n { f.d[k] = self.forme.d[n - 1 - k]; q[k] = p[n - 1 - k]; }
        self.vue(d, f, q)
    }

    /* ---------- indices ---------- */
    fn choisit(&self, k: &Valeur) -> Result<Choix, String> {
        let seul = [k.clone()];
        let l: &[Valeur] = if let Valeur::Tuple(l) = k { l } else { &seul };
        let points = |v: &Valeur| matches!(v, Valeur::Interne(n) if &**n == "Ellipsis");
        let (mut debut, pas) = self.repere();
        let dims = self.forme.liste();
        let mange: usize = l.iter().filter(|v| !matches!(v, Valeur::Rien) && !points(v)).map(|v| match v { Valeur::Tableau(m) if m.genre == Type::Bool => m.forme.rang(), _ => 1 }).sum();
        if mange > dims.len() { return Err(format!("Trop d'indices : ce tableau a {} dimension{}.", dims.len(), if dims.len() > 1 { "s" } else { "" })); }
        // Chaque dimension du résultat : sa taille et son pas, ou la liste des rangs qu'elle visite.
        let mut r: Vec<(usize, i32)> = Vec::new();
        // Les listes de rangs et les masques avancent ensemble : leur forme commune prend une seule place dans le résultat.
        let (mut listes, mut ou): (Vec<(Forme, Vec<i32>)>, usize) = (Vec::new(), 0);
        let mut axe = 0;
        for v in l {
            match v {
                Valeur::Rien => r.push((1, 0)),
                v if points(v) => for _ in 0..dims.len() - mange { r.push((dims[axe], pas[axe])); axe += 1; },
                Valeur::Tranche(t) => { let (d, n, p) = tranche(t, dims[axe])?; debut = (debut as i32 + d as i32 * pas[axe]) as usize; r.push((n, p as i32 * pas[axe])); axe += 1; }
                Valeur::Tableau(m) if m.genre == Type::Bool => {
                    let k = m.forme.rang();
                    if m.forme.liste() != dims[axe..axe + k] { return Err(format!("Ce masque {} ne correspond pas au tableau {}.", m.forme.montre(), self.forme.montre())); }
                    let f = Forme::new(&dims[axe..axe + k])?;
                    let mut p = [0; DIMS];
                    p[..k].copy_from_slice(&pas[axe..axe + k]);
                    let v: Vec<i32> = m.nombres().iter().zip(parcours_signe(&f, &p)).filter(|(x, _)| **x != 0.0).map(|(_, r)| r).collect();
                    if listes.is_empty() { ou = r.len(); }
                    listes.push((Forme::suite(v.len()), v));
                    axe += k;
                }
                Valeur::Tableau(_) | Valeur::Liste(_) => {
                    let e = tableau(v).filter(|t| t.genre != Type::Complexe).ok_or("Des rangs entiers sont attendus.")?;
                    let (forme, e) = (e.forme, e.nombres());
                    let n = dims[axe] as i64;
                    let e = e.iter().map(|x| { let i = *x as i64; let j = if i < 0 { i + n } else { i }; if j < 0 || j >= n { Err(format!("L'indice {i} n'existe pas : il y a {n} éléments.")) } else { Ok(j as i32 * pas[axe]) } }).collect::<Result<Vec<_>, _>>()?;
                    if listes.is_empty() { ou = r.len(); }
                    listes.push((forme, e));
                    axe += 1;
                }
                v => {
                    let i = v.entier().ok_or_else(|| format!("Un indice est un entier, une tranche ou un masque, pas {}.", v.genre()))?;
                    let n = dims[axe] as i64;
                    let j = if i < 0 { i + n } else { i };
                    if j < 0 || j >= n { return Err(format!("L'indice {i} n'existe pas : il y a {n} élément{}.", if n > 1 { "s" } else { "" })); }
                    debut = (debut as i32 + j as i32 * pas[axe]) as usize;
                    axe += 1;
                }
            }
        }
        while axe < dims.len() { r.push((dims[axe], pas[axe])); axe += 1; }
        if listes.is_empty() {
            let mut p = [0; DIMS];
            let forme = Forme::new(&r.iter().map(|x| x.0).collect::<Vec<_>>())?;
            for (x, y) in p.iter_mut().zip(&r) { *x = y.1; }
            return Ok(Choix::Vue(debut, forme, p));
        }
        // Séparés par une tranche, les rangs choisis passent devant, comme dans numpy.
        let fixe = |v: &Valeur| !matches!(v, Valeur::Rien | Valeur::Tranche(_)) && !points(v);
        let (premier, dernier) = (l.iter().position(fixe).unwrap_or(0), l.iter().rposition(fixe).unwrap_or(0));
        if l[premier..=dernier].iter().any(|v| !fixe(v)) { ou = 0; }
        let mut commun = listes[0].0;
        for (f, _) in &listes[1..] { commun = commune(&commun, f).ok_or("Ces listes de rangs n'ont pas la même longueur.")?; }
        let mut rangs = vec![debut as i32; commun.nb()];
        for (f, e) in &listes { for (x, k) in rangs.iter_mut().zip(etale(f, &commun).ok_or("Ces listes de rangs n'ont pas la même longueur.")?) { *x += e[k]; } }
        let taille = |l: &[(usize, i32)]| l.iter().map(|x| x.0).collect::<Vec<_>>();
        let forme = Forme::new(&[taille(&r[..ou]), commun.liste(), taille(&r[ou..])].concat())?;
        let deplie = |l: &[(usize, i32)]| l.iter().fold(vec![0i32], |c, (n, p)| c.iter().flat_map(|c| (0..*n as i32).map(move |i| c + p * i)).collect());
        let (avant, apres) = (deplie(&r[..ou]), deplie(&r[ou..]));
        let mut cases = Vec::with_capacity(forme.nb());
        for a in &avant { for b in &rangs { for c in &apres { cases.push(a + b + c); } } }
        Ok(Choix::Cases(cases.into_iter().map(|x| x as usize).collect(), forme))
    }
    pub fn indice(self: &Rc<Tableau>, k: &Valeur) -> Result<Valeur, String> {
        // Un rang seul, de très loin le cas le plus fréquent.
        if let Valeur::Ent(i) = k && self.forme.rang() > 0 { let n = self.len() as i64; let j = if *i < 0 { i + n } else { *i }; if j < 0 || j >= n { return Err(format!("L'indice {i} n'existe pas : il y a {n} élément{}.", if n > 1 { "s" } else { "" })); } return Ok(self.element(j as usize)); }
        Ok(match self.choisit(k)? {
            Choix::Vue(d, f, _) if f.rang() == 0 => self.valeur(d),
            Choix::Vue(d, f, p) => Valeur::Tableau(self.vue(d, f, p)),
            Choix::Cases(c, f) => { let (s, l) = (self.stock(), self.large()); Valeur::Tableau(Tableau::new(f, self.genre, if l == 1 { c.iter().map(|r| s[*r].get()).collect() } else { c.iter().flat_map(|r| [s[2 * r].get(), s[2 * r + 1].get()]).collect() })) }
        })
    }
    /// Rangs des cases désignées, et leur forme : une case peut y figurer plusieurs fois.
    pub fn cases_de(&self, k: &Valeur) -> Result<(Vec<usize>, Forme), String> { Ok(match self.choisit(k)? { Choix::Vue(d, f, p) => (parcours(d, &f, &p), f), Choix::Cases(c, f) => (c, f) }) }
    /// Refait chaque case à partir de ce qu'elle contient déjà ; pour des réels.
    pub fn sur_place(&self, cases: &[usize], f: impl Fn(usize, f64) -> f64) { let s = self.stock(); for (k, c) in cases.iter().enumerate() { s[*c].set(f(k, s[*c].get())); } }
    /// Écrit `v` dans les cases désignées. Rend vrai si une valeur a perdu sa partie décimale dans un tableau d'entiers.
    pub fn pose(&self, k: Option<&Valeur>, v: &Valeur) -> Result<bool, String> {
        let choix = match k { None => { let (d, p) = self.repere(); Choix::Vue(d, self.forme, p) } Some(k) => self.choisit(k)? };
        let v = tableau(v).ok_or_else(|| format!("Des nombres sont attendus, pas {}.", v.genre()))?;
        if v.genre == Type::Complexe && self.genre != Type::Complexe { return Err("Ce tableau ne contient que des réels : créez-le avec dtype=complex.".into()); }
        let (cases, forme) = match choix {
            Choix::Vue(d, f, p) => { super::profond::travaille(f.nb() / 64); return self.recopie(d, &f, &p, &v).ok_or_else(|| format!("Une valeur de forme {} n'entre pas dans {}.", v.forme.montre(), f.montre())); }
            Choix::Cases(c, f) => (c, f),
        };
        let (l, m, s) = (self.large(), v.large(), self.stock());
        let e = v.nombres();
        let lu = etale(&v.forme, &forme).ok_or_else(|| format!("Une valeur de forme {} n'entre pas dans {}.", v.forme.montre(), forme.montre()))?;
        let mut tronque = false;
        for (c, i) in cases.into_iter().zip(lu) {
            for k in 0..l {
                let mut x = if k < m { e[i * m + k] } else { 0.0 };
                match self.genre { Type::Ent => { tronque |= x.fract() != 0.0; x = x.trunc(); } Type::Bool => x = f64::from(u8::from(x != 0.0)), _ => {} }
                s[c * l + k].set(x);
            }
        }
        Ok(tronque)
    }

    /* ---------- lecture ---------- */
    pub fn montre(self: &Rc<Tableau>) -> String {
        // Comme numpy : autant de décimales pour tous, sans zéro inutile, et des colonnes alignées.
        let v = self.nombres();
        let ecrit: Vec<String> = match self.genre {
            Type::Bool => v.iter().map(|x| if *x != 0.0 { "True" } else { "False" }.into()).collect(),
            Type::Ent => v.iter().map(|x| format!("{x:.0}")).collect(),
            Type::Complexe => v.chunks(2).map(|c| format!("{}{}{}j", reel(c[0]), if c[1] < 0.0 { "" } else { "+" }, reel(c[1]))).collect(),
            Type::Reel => {
                let court = |x: f64| { let s = format!("{x:.8}"); s.trim_end_matches('0').to_string() };
                let l: Vec<String> = v.iter().map(|x| if x.is_finite() { court(*x) } else if x.is_nan() { "nan".into() } else if *x > 0.0 { "inf".into() } else { "-inf".into() }).collect();
                let k = l.iter().filter_map(|s| s.split_once('.')).map(|x| x.1.len()).max().unwrap_or(0);
                l.iter().map(|s| match s.split_once('.') { Some((_, d)) => format!("{s}{}", " ".repeat(k - d.len())), None => s.clone() }).collect()
            }
        };
        let n = ecrit.iter().map(|s| s.chars().count()).max().unwrap_or(0);
        fn bloc(l: &[String], d: &[u32], n: usize, retrait: usize) -> String {
            if d.len() == 1 { return format!("[{}]", l.iter().map(|s| format!("{s:>n$}")).collect::<Vec<_>>().join(" ")); }
            let k = l.len() / (d[0] as usize).max(1);
            format!("[{}]", l.chunks(k.max(1)).map(|c| bloc(c, &d[1..], n, retrait + 1)).collect::<Vec<_>>().join(&format!("{}{}", "\n".repeat(d.len() - 1), " ".repeat(retrait + 1))))
        }
        if self.forme.rang() == 0 { return ecrit.first().cloned().unwrap_or_default(); }
        bloc(&ecrit, self.forme.dims(), n, 0)
    }
}

fn parcours(debut: usize, f: &Forme, pas: &[i32; DIMS]) -> Vec<usize> { parcours_signe(f, pas).into_iter().map(|x| (debut as i32 + x) as usize).collect() }
fn parcours_signe(f: &Forme, pas: &[i32; DIMS]) -> Vec<i32> {
    let mut l = Vec::with_capacity(f.nb());
    noyau::lignes(f, [0], [pas], |[i], n, [p]| l.extend((0..n as i32).map(|k| i + k * p)));
    l
}
/// Début, nombre et pas d'une tranche sur `n` éléments.
pub fn tranche(t: &[Option<i64>; 3], n: usize) -> Result<(usize, usize, i64), String> {
    let n = n as i64;
    let pas = t[2].unwrap_or(1);
    if pas == 0 { return Err("Le pas d'une tranche ne peut pas être nul.".into()); }
    let borne = |x: i64| if x < 0 { x + n } else { x };
    let (i, fin) = if pas > 0 { (t[0].map_or(0, borne).clamp(0, n), t[1].map_or(n, borne).clamp(0, n)) } else { (t[0].map_or(n - 1, borne).clamp(-1, n - 1), t[1].map_or(-1, borne).clamp(-1, n - 1)) };
    let k = if pas > 0 { (fin - i + pas - 1).max(0) / pas } else { (i - fin - pas - 1).max(0) / -pas };
    Ok((if k == 0 { 0 } else { i as usize }, k as usize, pas))
}
/// Étend `t` à la forme `vers`, comme `np.broadcast_to`.
pub fn etends(t: &Tableau, vers: Forme) -> Result<Rc<Tableau>, String> {
    let r = etale(&t.forme, &vers).ok_or_else(|| format!("Un tableau de forme {} ne s'étend pas à {}.", t.forme.montre(), vers.montre()))?;
    let (v, l) = (t.nombres(), t.large());
    Ok(Tableau::new(vers, t.genre, r.into_iter().flat_map(|k| v[k * l..(k + 1) * l].to_vec()).collect()))
}
/// Pour chaque case de `vers`, le rang à lire dans un tableau de forme `de`, étalé comme le fait numpy.
fn etale(de: &Forme, vers: &Forme) -> Option<Vec<usize>> {
    let (a, b) = (de.dims(), vers.dims());
    let trop = a.len().saturating_sub(b.len());
    if a[..trop].iter().any(|x| *x != 1) { return None; }
    let a = &a[trop..];
    let propre = de.pas();
    let mut p = [0; DIMS];
    for k in 0..a.len() {
        let j = b.len() - a.len() + k;
        if a[k] == b[j] { p[j] = propre[trop + k]; } else if a[k] != 1 { return None; }
    }
    Some(parcours(0, vers, &p))
}
pub fn commune(a: &Forme, b: &Forme) -> Option<Forme> {
    if a == b { return Some(*a); }
    let (x, y) = (a.dims(), b.dims());
    let n = x.len().max(y.len());
    let mut f = Forme { n: n as u8, d: [0; DIMS] };
    for k in 0..n {
        let lit = |l: &[u32]| if k + l.len() >= n { l[k + l.len() - n] } else { 1 };
        let (p, q) = (lit(x), lit(y));
        f.d[k] = if p == q || q == 1 { p } else if p == 1 { q } else { return None };
    }
    Some(f)
}

/// Lit un tableau dans une valeur : un nombre, une suite, une suite de suites. `None` si elle contient autre chose que des nombres.
pub fn tableau(v: &Valeur) -> Option<Rc<Tableau>> {
    let nul = Forme::default();
    match v {
        Valeur::Tableau(t) => return Some(t.clone()),
        Valeur::Bool(b) => return Some(Tableau::new(nul, Type::Bool, vec![f64::from(u8::from(*b))])),
        Valeur::Ent(n) => return Some(Tableau::new(nul, Type::Ent, vec![*n as f64])),
        Valeur::Complexe(a, b) => return Some(Tableau::new(nul, Type::Complexe, vec![*a, *b])),
        Valeur::Couleur(c) => return Some(Tableau::suite(c.map(f64::from).to_vec())),
        Valeur::Plage(_) => {}
        v => if let Some(x) = v.nombre() { return Some(Tableau::new(nul, Type::Reel, vec![x])); },
    }
    let l: Vec<Rc<Tableau>> = match v {
        Valeur::Liste(l) => super::profond::descend(|| l.borrow().iter().map(tableau).collect::<Option<_>>())??,
        Valeur::Tuple(l) => super::profond::descend(|| l.iter().map(tableau).collect::<Option<_>>())??,
        Valeur::Plage(p) if p.len() > CASES_MAX => return None,
        Valeur::Plage(p) => return Some(Tableau::new(Forme::suite(p.len()), Type::Ent, (0..p.len()).map(|k| p.rang(k) as f64).collect())),
        _ => return None,
    };
    empile(&l).ok()
}
/// Range des tableaux de même forme l'un derrière l'autre, dans une dimension de plus.
pub fn empile(l: &[Rc<Tableau>]) -> Result<Rc<Tableau>, String> {
    let Some(a) = l.first() else { return Ok(Tableau::suite(Vec::new())) };
    super::profond::travaille(l.len() * 6);
    if l.iter().any(|t| t.forme != a.forme) { return Err("Ces lignes n'ont pas la même longueur.".into()); }
    let genre = l.iter().map(|t| t.genre).fold(Type::Bool, |a, b| if b > a { b } else { a });
    let mut d = vec![l.len()];
    d.extend(a.forme.liste());
    Ok(Tableau::new(Forme::new(&d)?, genre, l.iter().flat_map(|t| if t.genre == genre || genre != Type::Complexe { t.nombres() } else { t.converti(genre).nombres() }).collect()))
}

/* ---------- opérations ---------- */
pub fn applique(op: &str, a: &Tableau, b: &Tableau) -> Result<Rc<Tableau>, String> {
    let f = commune(&a.forme, &b.forme).ok_or_else(|| if a.forme.rang() == 1 && b.forme.rang() == 1 { format!("Ces deux vecteurs n'ont pas la même taille ({} et {}).", a.len(), b.len()) } else { format!("Ces deux tableaux n'ont pas des formes compatibles : {} et {}.", a.forme.montre(), b.forme.montre()) })?;
    if f.nb() > CASES_MAX { return Err("Ce tableau est trop grand.".into()); }
    super::profond::travaille(f.nb() / 32);
    if a.genre == Type::Complexe || b.genre == Type::Complexe { return complexes(op, a, b, f); }
    let logique = matches!(op, "<" | ">" | "<=" | ">=" | "==" | "!=");
    let deux_bool = a.genre == Type::Bool && b.genre == Type::Bool;
    let entiers = a.genre <= Type::Ent && b.genre <= Type::Ent;
    if !entiers && matches!(op, "&" | "|" | "^" | "<<" | ">>") { return Err(format!("« {op} » s'applique à des entiers ou à des masques.")); }
    let b01 = |x: bool| if x { 1.0 } else { 0.0 };
    // Chaque opération a sa propre boucle : le processeur la mène sur plusieurs nombres à la fois.
    macro_rules! va { ($g:expr) => { noyau::deux(&f, a, b, $g) } }
    let v: Vec<f64> = match op {
        "+" => va!(|x, y| x + y), "-" => va!(|x, y| x - y), "*" => va!(|x, y| x * y), "/" => va!(|x, y| x / y),
        "//" => va!(|x: f64, y: f64| (x / y).floor()), "%" => va!(|x: f64, y: f64| x - y * (x / y).floor()),
        "**" => {
            // Une petite puissance se fait par produits, comme dans numpy.
            let k = if b.forme.nb() == 1 { b.nombres()[0] } else { f64::NAN };
            if k == 2.0 { va!(|x, _| x * x) } else if k == 3.0 { va!(|x, _| x * x * x) } else if k == 4.0 { va!(|x, _| { let y = x * x; y * y }) } else if k == 1.0 { va!(|x, _| x) } else if k == -1.0 { va!(|x, _| 1.0 / x) } else if k == 0.5 { va!(|x: f64, _| x.sqrt()) } else { super::profond::travaille(f.nb() / 4); va!(f64::powf) }
        }
        "<" => va!(|x, y| b01(x < y)), ">" => va!(|x, y| b01(x > y)), "<=" => va!(|x, y| b01(x <= y)), ">=" => va!(|x, y| b01(x >= y)), "==" => va!(|x, y| b01(x == y)), "!=" => va!(|x, y| b01(x != y)),
        "max" => va!(f64::max), "min" => va!(f64::min), "atan2" => va!(f64::atan2), "hypot" => va!(f64::hypot),
        "&" => va!(|x, y| ((x as i64) & (y as i64)) as f64), "|" => va!(|x, y| ((x as i64) | (y as i64)) as f64), "^" => va!(|x, y| ((x as i64) ^ (y as i64)) as f64),
        "<<" => va!(|x, y| ((x as i64) << (y as i64).clamp(0, 62)) as f64), ">>" => va!(|x, y| ((x as i64) >> (y as i64).clamp(0, 62)) as f64),
        _ => return Err(format!("Opération « {op} » non prise en charge.")),
    };
    let genre = if logique || (deux_bool && matches!(op, "&" | "|" | "^")) { Type::Bool } else if entiers && matches!(op, "+" | "-" | "*" | "max" | "min") { Type::Ent } else if entiers && op != "/" && op != "atan2" && op != "hypot" && v.iter().all(|x| x.is_finite() && x.fract() == 0.0) { Type::Ent } else { Type::Reel };
    Ok(Tableau::new(f, genre, v))
}
fn complexes(op: &str, a: &Tableau, b: &Tableau, f: Forme) -> Result<Rc<Tableau>, String> {
    if op == "==" || op == "!=" { let (mut v, egal) = (Vec::with_capacity(f.nb()), op == "=="); noyau::deux_complexes(&f, a, b, |p, q| v.push(f64::from(u8::from((p == q) == egal)))); return Ok(Tableau::new(f, Type::Bool, v)); }
    let mut v = Vec::with_capacity(2 * f.nb());
    match op {
        "+" => noyau::deux_complexes(&f, a, b, |(a, b), (c, d)| v.extend([a + c, b + d])),
        "-" => noyau::deux_complexes(&f, a, b, |(a, b), (c, d)| v.extend([a - c, b - d])),
        "*" => noyau::deux_complexes(&f, a, b, |(a, b), (c, d)| v.extend([a * c - b * d, a * d + b * c])),
        _ => {
            let mut faute = None;
            noyau::deux_complexes(&f, a, b, |p, q| match complexe(op, p, q).unwrap_or(Ok((f64::NAN, f64::NAN))) { Ok(r) => v.extend([r.0, r.1]), Err(e) => faute = Some(e) });
            if let Some(e) = faute { return Err(e); }
        }
    }
    Ok(Tableau::new(f, Type::Complexe, v))
}
/// Calcul sur deux complexes ; `None` pour une division par zéro.
pub fn complexe(op: &str, (a, b): (f64, f64), (c, d): (f64, f64)) -> Option<Result<(f64, f64), String>> {
    Some(Ok(match op {
        "+" => (a + c, b + d), "-" => (a - c, b - d), "*" => (a * c - b * d, a * d + b * c),
        // La méthode de Smith, celle de Python : elle ne déborde pas et donne les mêmes derniers chiffres.
        "/" => { if c == 0.0 && d == 0.0 { return None; } if c.abs() >= d.abs() { let r = d / c; let n = c + d * r; ((a + b * r) / n, (b - a * r) / n) } else { let r = c / d; let n = c * r + d; ((a * r + b) / n, (b * r - a) / n) } }
        "**" if d == 0.0 && c.fract() == 0.0 && c.abs() <= 64.0 => {
            // Puissance entière : exacte pour de petits entiers, sans passer par le logarithme.
            let (mut r, mut x, mut n) = ((1.0, 0.0), (a, b), c.abs() as u32);
            while n > 0 { if n & 1 == 1 { r = (r.0 * x.0 - r.1 * x.1, r.0 * x.1 + r.1 * x.0); } x = (x.0 * x.0 - x.1 * x.1, 2.0 * x.0 * x.1); n >>= 1; }
            if c < 0.0 { let m = r.0 * r.0 + r.1 * r.1; if m == 0.0 { return None; } (r.0 / m, -r.1 / m) } else { r }
        }
        "**" => { if a == 0.0 && b == 0.0 { return Some(Ok((0.0, 0.0))); } let (l, t) = (a.hypot(b).ln(), b.atan2(a)); let (r, s) = ((c * l - d * t).exp(), c * t + d * l); (r * s.cos(), r * s.sin()) }
        _ => return Some(Err(format!("Opération « {op} » impossible sur des complexes."))),
    }))
}

/// Des matrices rangées par paquets : chacune se multiplie avec celle de même rang, une matrice seule avec toutes.
fn paquets(a: &Tableau, b: &Tableau) -> Result<Valeur, String> {
    if a.genre == Type::Complexe || b.genre == Type::Complexe { return Err("Le produit de matrices complexes demande deux dimensions au plus.".into()); }
    let (seul_a, seul_b) = (a.forme.rang() == 1, b.forme.rang() == 1);
    let (mut da, mut db) = (a.forme.liste(), b.forme.liste());
    if seul_a { da.insert(0, 1); }
    if seul_b { db.push(1); }
    let (l, k, k2, n) = (da[da.len() - 2], da[da.len() - 1], db[db.len() - 2], db[db.len() - 1]);
    if k != k2 { return Err(format!("Ces matrices ne se multiplient pas : {} colonnes contre {} lignes.", k, k2)); }
    let (fa, fb) = (Forme::new(&da[..da.len() - 2])?, Forme::new(&db[..db.len() - 2])?);
    let f = commune(&fa, &fb).ok_or("Ces paquets de matrices n'ont pas la même taille.")?;
    let travail = f.nb().saturating_mul(l).saturating_mul(k).saturating_mul(n);
    if travail > 400_000_000 || f.nb().saturating_mul(l * n) > CASES_MAX { return Err("Ce produit de matrices est trop grand.".into()); }
    super::profond::travaille(travail / 8);
    let (x, y) = (a.nombres(), b.nombres());
    let (ra, rb) = (etale(&fa, &f).unwrap_or_default(), etale(&fb, &f).unwrap_or_default());
    let mut v = vec![0.0; f.nb() * l * n];
    for (p, (i, j)) in ra.into_iter().zip(rb).enumerate() {
        let (x, y, r) = (&x[i * l * k..(i + 1) * l * k], &y[j * k * n..(j + 1) * k * n], &mut v[p * l * n..(p + 1) * l * n]);
        for i in 0..l { for t in 0..k { let a = x[i * k + t]; for j in 0..n { r[i * n + j] += a * y[t * n + j]; } } }
    }
    let mut d = f.liste();
    if !seul_a { d.push(l); }
    if !seul_b { d.push(n); }
    Ok(Valeur::Tableau(Tableau::new(Forme::new(&d)?, if a.genre <= Type::Ent && b.genre <= Type::Ent { Type::Ent } else { Type::Reel }, v)))
}

/// Produit matriciel : lignes par colonnes, une suite valant une ligne à gauche et une colonne à droite.
pub fn produit(a: &Tableau, b: &Tableau) -> Result<Valeur, String> {
    if a.forme.rang() == 0 || b.forme.rang() == 0 { return Ok(Valeur::Tableau(applique("*", a, b)?)); }
    if a.forme.rang() > 2 || b.forme.rang() > 2 { return paquets(a, b); }
    let c = a.genre == Type::Complexe || b.genre == Type::Complexe;
    let en_complexe = |t: &Tableau| (c && t.genre != Type::Complexe).then(|| t.converti(Type::Complexe));
    let (a2, b2) = (en_complexe(a), en_complexe(b));
    let (a2, b2) = (a2.as_deref().unwrap_or(a), b2.as_deref().unwrap_or(b));
    let (mut ga, mut gb) = (Vec::new(), Vec::new());
    let (x, y) = (a2.a_la_suite(&mut ga), b2.a_la_suite(&mut gb));
    let (l, k) = if a.forme.rang() == 1 { (1, a.len()) } else { (a.len(), a.forme.liste()[1]) };
    let (m, n) = if b.forme.rang() == 1 { (b.len(), 1) } else { (b.len(), b.forme.liste()[1]) };
    if k != m { return Err(format!("Tailles incompatibles : {} et {}.", a.forme.montre(), b.forme.montre())); }
    let w = if c { 2 } else { 1 };
    let travail = l.saturating_mul(n).saturating_mul(k);
    if travail > 400_000_000 || l.saturating_mul(n) > CASES_MAX { return Err("Ce produit de matrices est trop grand.".into()); }
    super::profond::travaille(travail / 8);
    let mut v = vec![0.0; l * n * w];
    // Ligne par ligne : la mémoire est lue dans l'ordre où elle est rangée.
    if !c && n < 8 && k >= 8 {
        // Peu de colonnes : chacune, relevée d'avance, se multiplie d'un trait avec chaque ligne.
        let colonnes: Vec<f64> = (0..n).flat_map(|j| (0..k).map(move |t| (t, j))).map(|(t, j)| y[t * n + j].get()).collect();
        for i in 0..l { for j in 0..n { v[i * n + j] = noyau::scalaire(&x[i * k..(i + 1) * k], &colonnes[j * k..(j + 1) * k]); } }
    } else if !c { for i in 0..l { let r = &mut v[i * n..(i + 1) * n]; for (t, a) in x[i * k..(i + 1) * k].iter().enumerate() { let a = a.get(); for (r, b) in r.iter_mut().zip(&y[t * n..(t + 1) * n]) { *r += a * b.get(); } } } }
    else { for i in 0..l { let r = &mut v[2 * i * n..2 * (i + 1) * n]; for (t, a) in x[2 * i * k..2 * (i + 1) * k].as_chunks::<2>().0.iter().enumerate() {
        let a = [a[0].get(), a[1].get()];
        for (r, b) in r.as_chunks_mut::<2>().0.iter_mut().zip(y[2 * t * n..2 * (t + 1) * n].as_chunks::<2>().0) { let b = [b[0].get(), b[1].get()]; *r = [r[0] + a[0] * b[0] - a[1] * b[1], r[1] + a[0] * b[1] + a[1] * b[0]]; }
    } } }
    let genre = if c { Type::Complexe } else if a.genre <= Type::Ent && b.genre <= Type::Ent { Type::Ent } else { Type::Reel };
    let forme = match (a.forme.rang(), b.forme.rang()) { (1, 1) => Forme::default(), (1, _) => Forme::suite(n), (_, 1) => Forme::suite(l), _ => Forme::new(&[l, n])? };
    let t = Tableau::new(forme, genre, v);
    Ok(if forme.rang() == 0 { t.seul().unwrap_or(Valeur::Rien) } else { Valeur::Tableau(t) })
}

/// Résume un tableau, en entier ou le long d'une dimension : somme, maximum, moyenne…
pub fn resume(nom: &str, t: &Rc<Tableau>, axe: Option<i64>, garde: bool, genre: impl Fn(Type) -> Type, f: &dyn Fn(&[f64]) -> f64) -> Result<Valeur, String> {
    let g = genre(t.genre);
    let Some(a) = axe else { let v = t.nombres(); if v.is_empty() { return Err("Une suite de nombres non vide est attendue.".into()); } let r = Tableau::new(Forme::default(), g, vec![f(&v)]); return Ok(r.seul().unwrap_or(Valeur::Rien)); };
    let d = t.forme.liste();
    let a = if a < 0 { a + d.len() as i64 } else { a } as usize;
    if a >= d.len() { return Err(format!("Ce tableau n'a pas de dimension {a}.")); }
    let v = t.nombres();
    let (dehors, dedans, n) = (d[..a].iter().product::<usize>(), d[a + 1..].iter().product::<usize>(), d[a]);
    if n == 0 { return Err("Une suite de nombres non vide est attendue.".into()); }
    let r = if dedans == 1 { v.chunks_exact(n).map(f).collect() } else if let Some(r) = noyau::par_lignes(nom, &v, [dehors, n, dedans]) { r } else {
        let mut r = Vec::with_capacity(dehors * dedans);
        let mut l = vec![0.0; n];
        for i in 0..dehors { for j in 0..dedans { for (k, x) in l.iter_mut().enumerate() { *x = v[(i * n + k) * dedans + j]; } r.push(f(&l)); } }
        r
    };
    let mut d = d;
    if garde { d[a] = 1; } else { d.remove(a); }
    let r = Tableau::new(Forme::new(&d)?, g, r);
    Ok(if r.forme.rang() == 0 { r.seul().unwrap_or(Valeur::Rien) } else { Valeur::Tableau(r) })
}
/// Met des tableaux bout à bout le long d'une dimension.
pub fn joint(l: &[Rc<Tableau>], axe: i64) -> Result<Rc<Tableau>, String> {
    let Some(a) = l.first() else { return Err("Au moins un tableau est attendu.".into()) };
    let n = a.forme.rang();
    let axe = if axe < 0 { axe + n as i64 } else { axe } as usize;
    if axe >= n || l.iter().any(|t| t.forme.rang() != n || t.forme.liste().iter().zip(a.forme.liste()).enumerate().any(|(k, (x, y))| k != axe && *x != y)) { return Err("Ces tableaux n'ont pas des formes compatibles.".into()); }
    let genre = l.iter().map(|t| t.genre).fold(Type::Bool, |a, b| if b > a { b } else { a });
    let w = if genre == Type::Complexe { 2 } else { 1 };
    let v: Vec<(Vec<f64>, usize)> = l.iter().map(|t| { let t = if genre == Type::Complexe { t.converti(genre) } else { t.clone() }; (t.nombres(), t.forme.liste()[axe..].iter().product::<usize>() * w) }).collect();
    let dehors: usize = a.forme.liste()[..axe].iter().product();
    let mut r = Vec::new();
    for i in 0..dehors { for (x, k) in &v { r.extend_from_slice(&x[i * k..(i + 1) * k]); } }
    let mut d = a.forme.liste();
    d[axe] = l.iter().map(|t| t.forme.liste()[axe]).sum();
    Ok(Tableau::new(Forme::new(&d)?, genre, r))
}

/// Somme, produit… de deux points, ou d'un point et d'un nombre : de très loin les calculs les plus fréquents.
pub fn rapide(op: &str, a: &Valeur, b: &Valeur) -> Option<Valeur> {
    let g: fn(f64, f64) -> f64 = match op { "+" => |x, y| x + y, "-" => |x, y| x - y, "*" => |x, y| x * y, "/" => |x, y| x / y, _ => return None };
    fn lit(v: &Valeur) -> Option<([f64; 4], usize)> {
        match v {
            Valeur::Reel(x) => Some(([*x; 4], 0)),
            Valeur::Ent(x) => Some(([*x as f64; 4], 0)),
            Valeur::Tableau(t) if t.genre == Type::Reel && t.forme.rang() == 1 => if let Cases::Petit(c) = &t.cases { Some(([c[0].get(), c[1].get(), c[2].get(), c[3].get()], t.len())) } else { None },
            _ => None,
        }
    }
    if !matches!(a, Valeur::Tableau(_)) && !matches!(b, Valeur::Tableau(_)) { return None; }
    let ((x, n), (y, m)) = (lit(a)?, lit(b)?);
    if (n != m && n != 0 && m != 0) || (n == 0 && m == 0) { return None; }
    let k = n.max(m);
    let mut r = [0.0; 4];
    for i in 0..k { r[i] = g(x[i], y[i]); }
    Some(Valeur::Tableau(Rc::new(Tableau { forme: Forme::suite(k), genre: Type::Reel, cases: Cases::Petit(r.map(Cell::new)), epoque: Cell::new(horloge()), fige: false })))
}
/// Prépare un tableau à être modifié : son état d'avant va au journal.
pub fn note(t: &Rc<Tableau>) { let r = t.racine().clone(); super::journal::note(&r.epoque, || super::journal::Annule::Tableau(r.clone(), r.etat())); }

#[cfg(test)]
mod tests {
    use super::*;

    fn t(l: usize, c: usize) -> Rc<Tableau> { Tableau::new(Forme::new(&[l, c]).unwrap(), Type::Ent, (0..l * c).map(|k| k as f64).collect()) }

    #[test]
    fn une_colonne_est_une_vue() {
        let a = t(3, 4);
        let tout = Valeur::Tranche(Rc::new([None; 3]));
        let Ok(Valeur::Tableau(c)) = a.indice(&super::super::valeurs::tuple(vec![tout, Valeur::Ent(1)])) else { panic!() };
        assert_eq!(c.montre(), "[1 5 9]");
        c.pose(None, &Valeur::Ent(0)).unwrap();
        assert_eq!(a.montre(), "[[ 0  0  2  3]\n [ 4  0  6  7]\n [ 8  0 10 11]]");
        assert_eq!(a.transpose().montre().lines().next(), Some("[[ 0  4  8]"));
    }

    #[test]
    fn un_masque_choisit_et_remplace() {
        let a = t(2, 3);
        let m = applique(">", &a, &tableau(&Valeur::Ent(2)).unwrap()).unwrap();
        let Ok(Valeur::Tableau(r)) = a.indice(&Valeur::Tableau(m.clone())) else { panic!() };
        assert_eq!(r.montre(), "[3 4 5]");
        a.pose(Some(&Valeur::Tableau(m)), &Valeur::Ent(9)).unwrap();
        assert_eq!(a.montre(), "[[0 1 2]\n [9 9 9]]");
    }

    #[test]
    fn les_formes_s_etalent_ou_se_refusent() {
        let ligne = Tableau::suite(vec![1.0, 2.0, 3.0]);
        assert_eq!(applique("+", &t(2, 3), &ligne).unwrap().montre(), "[[1. 3. 5.]\n [4. 6. 8.]]");
        assert!(applique("+", &t(2, 3), &Tableau::suite(vec![1.0, 2.0])).is_err());
        assert!(matches!(produit(&t(2, 3), &t(2, 3)), Err(e) if e.contains("Tailles incompatibles")));
    }
}
