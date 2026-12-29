//! Surfaces paramétrées X(u, v) : maillage, courbures, contour apparent, géodésiques, transport
//! parallèle. Les dérivées sont exactes ([`Jet`]) ; ce qui est caché se décide sur le maillage
//! projeté ([`Ecran`]), pour plusieurs surfaces à la fois.
//!
//! Une surface se décrit par : `nu, nv, u0, u1, v0, v1`, douze nombres pour la vue (abscisse,
//! ordonnée, profondeur ; chacune `a·x + b·y + c·z + d`), les trois longueurs de programme, puis
//! les trois programmes.

use crate::courbes;
use crate::programme::{Jet, Op, PILE, Valeur, calcule, lire};

pub type V3 = [f64; 3];
pub fn moins(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn plus(a: V3, b: V3, k: f64) -> V3 { [a[0] + k * b[0], a[1] + k * b[1], a[2] + k * b[2]] }
pub fn scal(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn croix(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn norme(a: V3) -> f64 { scal(a, a).sqrt() }
pub fn unite(a: V3) -> V3 {
    let l = norme(a);
    if l > 1e-300 { a.map(|x| x / l) } else { [0.; 3] }
}
fn mel(a: V3, b: V3, t: f64) -> V3 { plus(a, moins(b, a), t) }

/// Lecture d'une demande, nombre par nombre.
pub struct Lecteur<'a>(pub &'a [f64]);
impl<'a> Lecteur<'a> {
    pub fn x(&mut self) -> Option<f64> {
        let (&x, r) = self.0.split_first()?;
        self.0 = r;
        x.is_finite().then_some(x)
    }
    pub fn n(&mut self, max: usize) -> Option<usize> {
        let x = self.x()?;
        (x.fract() == 0. && x >= 0. && x <= max as f64).then_some(x as usize)
    }
    pub fn liste<const N: usize>(&mut self) -> Option<[f64; N]> {
        let mut r = [0.; N];
        for x in &mut r { *x = self.x()?; }
        Some(r)
    }
    /// Une longueur, puis le programme.
    pub fn programme(&mut self, variables: usize) -> Option<Vec<Op>> {
        let n = self.n(256)?;
        if self.0.len() < n { return None; }
        let (code, r) = self.0.split_at(n);
        self.0 = r;
        lire(code, variables)
    }
}

/// La surface autour d'un point : dérivées et normale.
#[derive(Clone, Copy, Debug)]
pub struct Local {
    pub p: V3,
    pub u: V3,
    pub v: V3,
    pub uu: V3,
    pub uv: V3,
    pub vv: V3,
    pub n: V3,
}
impl Local {
    /// Courbure de Gauss et courbure moyenne.
    pub fn courbures(&self) -> [f64; 2] {
        let (e, f, g) = (scal(self.u, self.u), scal(self.u, self.v), scal(self.v, self.v));
        let (l, m, n) = (scal(self.uu, self.n), scal(self.uv, self.n), scal(self.vv, self.n));
        let d = e * g - f * f;
        if d > 0. { [(l * n - m * m) / d, (e * n - 2. * f * m + g * l) / (2. * d)] } else { [0.; 2] }
    }
    /// Coordonnées (a, b) de la partie tangente de w : a·X_u + b·X_v.
    pub fn tangent(&self, w: V3) -> [f64; 2] {
        let (e, f, g) = (scal(self.u, self.u), scal(self.u, self.v), scal(self.v, self.v));
        let (p, q, d) = (scal(w, self.u), scal(w, self.v), e * g - f * f);
        [(p * g - q * f) / d, (q * e - p * f) / d]
    }
    fn second(&self, [a, b]: [f64; 2]) -> V3 {
        plus(plus(self.uu.map(|x| x * a * a), self.uv, 2. * a * b), self.vv, b * b)
    }
}

pub struct Nappe {
    nu: usize,
    nv: usize,
    u: [f64; 2],
    v: [f64; 2],
    vue: [[f64; 4]; 3],
    x: [Vec<Op>; 3],
    ferme: [bool; 2],
}

impl Nappe {
    pub fn lis(q: &mut Lecteur) -> Option<Self> {
        let (nu, nv) = (q.n(120)?, q.n(120)?);
        let [u0, u1, v0, v1] = q.liste()?;
        let vue = [q.liste()?, q.liste()?, q.liste()?];
        let x = [q.programme(2)?, q.programme(2)?, q.programme(2)?];
        if nu < 2 || nv < 2 || nu * nv > 6400 || u0 == u1 || v0 == v1 { return None; }
        let mut s = Nappe { nu, nv, u: [u0, u1], v: [v0, v1], vue, x, ferme: [false; 2] };
        // Une surface qui revient sur elle-même n'a pas de bord de ce côté.
        s.ferme = [0, 1].map(|k| {
            (0..7).all(|i| {
                let t = (i as f64 + 0.37) / 7.;
                let q = |b: f64| if k == 0 { s.point(s.en(b, t)) } else { s.point(s.en(t, b)) };
                matches!((q(0.), q(1.), q(0.5)), (Some(a), Some(b), Some(m))
                    if norme(moins(a, b)) < 1e-6 * (1e-9 + norme(moins(a, m))))
            })
        });
        Some(s)
    }
    fn en(&self, s: f64, t: f64) -> [f64; 2] {
        [self.u[0] + (self.u[1] - self.u[0]) * s, self.v[0] + (self.v[1] - self.v[0]) * t]
    }
    pub fn point(&self, w: [f64; 2]) -> Option<V3> {
        let mut p = [0.; PILE];
        Some([calcule(&self.x[0], &w, &mut p)?, calcule(&self.x[1], &w, &mut p)?, calcule(&self.x[2], &w, &mut p)?])
    }
    fn brut(&self, [u, v]: [f64; 2]) -> Option<Local> {
        let w = [Jet::variable(u, 0), Jet::variable(v, 1)];
        let mut p = [Jet::nombre(0.); PILE];
        let q = [calcule(&self.x[0], &w, &mut p)?, calcule(&self.x[1], &w, &mut p)?, calcule(&self.x[2], &w, &mut p)?];
        let (a, b) = (q.map(|j| j.d[0]), q.map(|j| j.d[1]));
        Some(Local {
            p: q.map(|j| j.x), u: a, v: b, n: croix(a, b),
            uu: q.map(|j| j.dd[0]), uv: q.map(|j| j.dd[1]), vv: q.map(|j| j.dd[2]),
        })
    }
    /// Au pôle d'une sphère ou à la pointe d'un cône, la normale se lit juste à côté.
    pub fn local(&self, w: [f64; 2]) -> Option<Local> {
        let l = self.brut(w)?;
        let [du, dv] = [self.u[1] - self.u[0], self.v[1] - self.v[0]];
        let bon = |l: &Local| {
            let (a, b, n) = (norme(l.u) * du.abs(), norme(l.v) * dv.abs(), norme(l.n) * (du * dv).abs());
            n.is_finite() && l.uu.iter().chain(&l.uv).chain(&l.vv).all(|x| x.is_finite())
                && n > 1e-7 * (a.max(b)).powi(2) && n > 1e-14
        };
        if bon(&l) { return Some(Local { n: unite(l.n), ..l }); }
        // À un pôle, seule la latitude s'écarte : chaque méridien garde sa propre normale.
        let (m, a, b) = (self.en(0.5, 0.5), norme(l.u) * du.abs(), norme(l.v) * dv.abs());
        let (fu, fv) = if a < 1e-6 * b { (0., 1.) } else if b < 1e-6 * a { (1., 0.) } else { (1., 1.) };
        for e in [1e-4, 1e-3, 1e-2] {
            let q = self.brut([w[0] + fu * ((m[0] - w[0]) * e + 1e-5 * du), w[1] + fv * ((m[1] - w[1]) * e + 1e-6 * dv)])?;
            if bon(&q) { return Some(Local { p: l.p, n: unite(q.n), ..q }); }
        }
        None
    }
    /// Abscisse, ordonnée et profondeur à l'écran.
    pub fn ecran(&self, p: V3) -> V3 { projette(&self.vue, p) }
    fn regard(&self) -> V3 { let [a, b, c, _] = self.vue[2]; [a, b, c] }
    /// Nul quand le regard rase la surface.
    fn profil(&self, l: &Local) -> f64 { scal(l.n, self.regard()) }
}

pub fn projette(vue: &[[f64; 4]; 3], p: V3) -> V3 {
    [0, 1, 2].map(|i| vue[i][0] * p[0] + vue[i][1] * p[1] + vue[i][2] * p[2] + vue[i][3])
}

/* ---------- ce qui cache ---------- */
struct Triangle { s: [V3; 3], jeu: f64 }
/// Les triangles projetés, rangés dans une grille : « y a-t-il quelque chose devant ce point ? »
pub struct Ecran { t: Vec<Triangle>, x0: f64, y0: f64, pas: f64, m: usize, cases: Vec<Vec<u32>>, fin: f64 }

impl Ecran {
    pub fn neuf(nappes: &[Nappe]) -> Self {
        let mut t = Vec::new();
        for s in nappes {
            let g: Vec<Option<V3>> = (0..=s.nu).flat_map(|i| (0..=s.nv).map(move |j| (i, j)))
                .map(|(i, j)| s.point(s.en(i as f64 / s.nu as f64, j as f64 / s.nv as f64)).map(|p| s.ecran(p))).collect();
            for i in 0..s.nu {
                for j in 0..s.nv {
                    let k = i * (s.nv + 1) + j;
                    let (Some(a), Some(b), Some(c), Some(d)) = (g[k], g[k + s.nv + 1], g[k + s.nv + 2], g[k + 1]) else { continue };
                    // La facette est plate, la surface non : l'écart au centre donne le jeu à laisser.
                    let m = mel(mel(a, c, 0.5), mel(b, d, 0.5), 0.5);
                    let vrai = s.point(s.en((i as f64 + 0.5) / s.nu as f64, (j as f64 + 0.5) / s.nv as f64)).map_or(m, |p| s.ecran(p));
                    let e = norme(moins(m, vrai)) + 0.5 * norme(moins(mel(a, c, 0.5), mel(b, d, 0.5)));
                    for z in [[a, b, c], [a, c, d]] {
                        let n = unite(croix(moins(z[1], z[0]), moins(z[2], z[0])));
                        t.push(Triangle { s: z, jeu: 2.2 * e / n[2].abs().max(0.12) });
                    }
                }
            }
        }
        let (mut a, mut b) = ([f64::INFINITY; 2], [f64::NEG_INFINITY; 2]);
        for p in t.iter().flat_map(|t| t.s) { for k in 0..2 { a[k] = a[k].min(p[k]); b[k] = b[k].max(p[k]); } }
        let cote = (b[0] - a[0]).max(b[1] - a[1]).max(1e-9);
        let m = ((t.len() as f64 / 2.).sqrt().ceil() as usize).clamp(4, 80);
        let mut e = Ecran { cases: vec![Vec::new(); m * m], x0: a[0], y0: a[1], pas: cote * 1.000001 / m as f64, m, t, fin: cote * 2e-3 };
        if e.t.is_empty() { return e; }
        for (n, z) in e.t.iter().enumerate() {
            let q = |k: usize, o: f64| {
                let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
                for p in &z.s { lo = lo.min(p[k]); hi = hi.max(p[k]); }
                let c = |x: f64| (((x - o) / e.pas) as usize).min(m - 1);
                (c(lo), c(hi))
            };
            let ((i0, i1), (j0, j1)) = (q(0, e.x0), q(1, e.y0));
            for i in i0..=i1 { for j in j0..=j1 { e.cases[i * m + j].push(n as u32); } }
        }
        e
    }
    /// `q` : abscisse, ordonnée, profondeur (la plus grande est la plus proche de l'œil).
    pub fn devant(&self, q: V3) -> bool {
        let (i, j) = ((q[0] - self.x0) / self.pas, (q[1] - self.y0) / self.pas);
        if !(i >= 0. && j >= 0. && i < self.m as f64 && j < self.m as f64) { return false; }
        self.cases[i as usize * self.m + j as usize].iter().any(|&n| {
            let Triangle { s: [a, b, c], jeu } = &self.t[n as usize];
            let d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
            if d.abs() < 1e-12 { return false; }
            let s = ((q[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (q[1] - a[1])) / d;
            let t = ((b[0] - a[0]) * (q[1] - a[1]) - (q[0] - a[0]) * (b[1] - a[1])) / d;
            s >= 0. && t >= 0. && s + t <= 1. && a[2] + s * (b[2] - a[2]) + t * (c[2] - a[2]) > q[2] + jeu + self.fin
        })
    }
}

/* ---------- traits ---------- */
/// Une ligne à l'écran : ses points, et pour chacun où regarder s'il est caché (décalé pour un contour).
#[derive(Default)]
struct Ligne { p: Vec<V3>, essai: Vec<V3>, ferme: bool }

/// Genre, vu ou caché, puis la courbe de Bézier.
struct Morceau { genre: usize, vu: bool, l: Vec<[f64; 2]> }

fn decoupe(e: &Ecran, l: &Ligne, genre: usize, sortie: &mut Vec<Morceau>) {
    let n = l.p.len();
    if n < 2 { return; }
    let vu: Vec<bool> = l.essai.iter().map(|q| !e.devant(*q)).collect();
    let mut m: Vec<(bool, Vec<V3>)> = vec![(vu[0], vec![l.p[0]])];
    for i in 1..n {
        if vu[i] != vu[i - 1] {
            let (mut a, mut b) = (0., 1.);
            for _ in 0..14 {
                let t = (a + b) / 2.;
                if !e.devant(mel(l.essai[i - 1], l.essai[i], t)) == vu[i - 1] { a = t } else { b = t }
            }
            let q = mel(l.p[i - 1], l.p[i], (a + b) / 2.);
            m.last_mut().unwrap().1.push(q);
            m.push((vu[i], vec![q]));
        }
        m.last_mut().unwrap().1.push(l.p[i]);
    }
    // Un éclat de moins d'un demi-millimètre rejoint ses voisins.
    let long = |l: &[V3]| l.windows(2).map(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1])).sum::<f64>();
    let mut r: Vec<(bool, Vec<V3>)> = Vec::new();
    let seul = m.len() == 1;
    for (v, l) in m {
        let v = if !seul && long(&l) < 0.05 { r.last().map_or(!v, |x| x.0) } else { v };
        match r.last_mut() {
            Some(x) if x.0 == v => x.1.extend(&l[1..]),
            _ => r.push((v, l)),
        }
    }
    if l.ferme && r.len() > 1 && r[0].0 == r[r.len() - 1].0 {
        let (_, mut z) = r.pop().unwrap();
        z.extend(&r[0].1[1..]);
        r[0].1 = z;
    }
    for (vu, l) in r { sortie.push(Morceau { genre, vu, l: l.iter().map(|p| [p[0], p[1]]).collect() }); }
}

/// Tous les morceaux, en Bézier : genre, vu, nombre d'arcs, départ, arcs. `k` : pixels par centimètre.
fn ecris(m: &[Morceau], k: f64, r: &mut Vec<f64>) {
    for z in m {
        let px: Vec<[f64; 2]> = z.l.iter().map(|p| [p[0] * k, p[1] * k]).collect();
        let mut c = courbes::lisse(&px, 0.12, 24.);
        if c.arcs.is_empty() { c = courbes::Courbe { depart: px[0], arcs: px.windows(2).map(|w| [w[0], w[1], w[1]]).collect() }; }
        r.extend([z.genre as f64, z.vu as u8 as f64, c.arcs.len() as f64, c.depart[0] / k, c.depart[1] / k]);
        r.extend(c.arcs.iter().flatten().flatten().map(|x| x / k));
    }
}

/// Ligne g = 0 dans le rectangle (0..1)², suivie de case en case. `g` rend None hors du domaine.
pub fn niveau(nu: usize, nv: usize, g: &dyn Fn(f64, f64) -> Option<f64>) -> Vec<Vec<[f64; 2]>> {
    use std::collections::BTreeMap;
    let (fu, fv) = (nu as f64, nv as f64);
    let z: Vec<Option<f64>> = (0..=nu).flat_map(|i| (0..=nv).map(move |j| (i, j)))
        .map(|(i, j)| g(i as f64 / fu, j as f64 / fv).map(|x| if x.abs() < 1e-12 { 1e-14 } else { x })).collect(); // un zéro posé sur la couture ne compte qu'une fois
    let id = |i: usize, j: usize| i * (nv + 1) + j;
    let mut points: BTreeMap<(usize, usize), [f64; 2]> = BTreeMap::new();
    let mut voisins: BTreeMap<(usize, usize), Vec<(usize, usize)>> = BTreeMap::new();
    let pose = |n: usize| [(n / (nv + 1)) as f64 / fu, (n % (nv + 1)) as f64 / fv];
    let mut cote = |a: usize, b: usize| -> Option<(usize, usize)> {
        let (mut x, mut y) = (z[a]?, z[b]?);
        if (x > 0.) == (y > 0.) { return None; }
        points.entry((a, b)).or_insert_with(|| {
            let (mut p, mut q) = (pose(a), pose(b));
            let mut m = p;
            for r in 0..24 {
                // Fausse position, puis dichotomie si elle s'enlise.
                let t = if r % 3 == 2 { 0.5 } else { x / (x - y) };
                m = [p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t];
                let Some(w) = g(m[0], m[1]) else { break };
                if w.abs() < 1e-13 || (p[0] - q[0]).abs() + (p[1] - q[1]).abs() < 1e-10 { break; }
                if (w > 0.) == (x > 0.) { p = m; x = w } else { q = m; y = w }
            }
            m
        });
        Some((a, b))
    };
    for i in 0..nu {
        for j in 0..nv {
            let (a, b, c, d) = (id(i, j), id(i + 1, j), id(i + 1, j + 1), id(i, j + 1));
            let s: Vec<_> = [cote(a, b), cote(b, c), cote(d, c), cote(a, d)].into_iter().flatten().collect();
            let paires: &[[usize; 2]] = match s.len() {
                2 => &[[0, 1]],
                4 if g((i as f64 + 0.5) / fu, (j as f64 + 0.5) / fv).is_some_and(|m| (m > 0.) == (z[a] > Some(0.))) => &[[0, 1], [2, 3]],
                4 => &[[0, 3], [1, 2]],
                _ => &[],
            };
            for &[x, y] in paires {
                voisins.entry(s[x]).or_default().push(s[y]);
                voisins.entry(s[y]).or_default().push(s[x]);
            }
        }
    }
    let mut vus = std::collections::BTreeSet::new();
    let mut lignes = Vec::new();
    // Les lignes ouvertes d'abord, prises par un bout ; puis les boucles.
    for ouvert in [true, false] {
        for (&k, v) in &voisins {
            if vus.contains(&k) || (ouvert && v.len() != 1) { continue; }
            let mut l = vec![k];
            vus.insert(k);
            while let Some(&s) = voisins[l.last().unwrap()].iter().find(|s| !vus.contains(*s)) { vus.insert(s); l.push(s); }
            let boucle = !ouvert && l.len() > 2;
            let mut l: Vec<[f64; 2]> = l.iter().map(|k| points[k]).collect();
            if boucle { l.push(l[0]); }
            if l.len() > 1 { lignes.push(l); }
        }
    }
    lignes
}

/// Recolle les lignes coupées par la couture d'une surface fermée.
fn recolle(mut l: Vec<Ligne>, tol: f64) -> Vec<Ligne> {
    let pres = |a: V3, b: V3| norme(moins(a, b)) < tol;
    let mut i = 0;
    while i < l.len() {
        let (a, b) = (l[i].p[0], *l[i].p.last().unwrap());
        if l[i].p.len() > 2 && pres(a, b) { l[i].ferme = true; i += 1; continue; }
        let trouve = (i + 1..l.len()).find_map(|j| {
            let (c, d) = (l[j].p[0], *l[j].p.last().unwrap());
            if pres(b, c) { Some((j, false, false)) } else if pres(b, d) { Some((j, false, true)) }
            else if pres(a, c) { Some((j, true, false)) } else if pres(a, d) { Some((j, true, true)) } else { None }
        });
        let Some((j, moi, lui)) = trouve else { i += 1; continue };
        let mut o = l.remove(j);
        if moi { l[i].p.reverse(); l[i].essai.reverse(); }
        if lui { o.p.reverse(); o.essai.reverse(); }
        l[i].p.extend(&o.p[1..]);
        l[i].essai.extend(&o.essai[1..]);
    }
    l
}

impl Nappe {
    /// Contour apparent : là où le regard rase la surface.
    fn contour(&self) -> Vec<Ligne> {
        let g = |s: f64, t: f64| self.local(self.en(s, t)).map(|l| self.profil(&l));
        let w = self.regard();
        niveau(self.nu, self.nv, &g).into_iter().filter_map(|l| {
            let mut r = Ligne::default();
            for [s, t] in l {
                let Some(o) = self.local(self.en(s, t)) else { continue };
                let q = self.ecran(o.p);
                // Le contour se voit depuis le côté bombé : on regarde juste au-delà.
                let sens = if scal(o.second(o.tangent(w)), o.n) > 0. { -1. } else { 1. };
                let b = plus(self.ecran(plus(o.p, o.n, 1.)), q, -1.);
                let d = b[0].hypot(b[1]).max(1e-9);
                r.p.push(q);
                r.essai.push([q[0] + sens * 0.035 * b[0] / d, q[1] + sens * 0.035 * b[1] / d, q[2]]);
            }
            (r.p.len() > 1).then_some(r)
        }).collect()
    }
    fn suis(&self, f: impl Fn(f64) -> [f64; 2], n: usize) -> Vec<Ligne> {
        let mut r = vec![Ligne::default()];
        for i in 0..=n {
            let [s, t] = f(i as f64 / n as f64);
            match self.point(self.en(s, t)) {
                Some(p) => { let q = self.ecran(p); let l = r.last_mut().unwrap(); l.p.push(q); l.essai.push(q); }
                None => r.push(Ligne::default()),
            }
        }
        // Un bord réduit à un point (pôle, pointe) ne se trace pas.
        r.retain(|l| l.p.len() > 1 && l.p.iter().any(|p| norme(moins(*p, l.p[0])) > 1e-6));
        r
    }
    fn taille(&self) -> f64 {
        let p: Vec<V3> = [[0., 0.], [0.25, 0.5], [0.5, 0.25], [0.5, 1.], [1., 0.5], [0.75, 0.8]].iter()
            .filter_map(|&[s, t]| self.point(self.en(s, t))).collect();
        p.iter().flat_map(|a| p.iter().map(move |b| norme(moins(*a, *b)))).fold(1e-9, f64::max)
    }
    fn dehors(&self, w: [f64; 2]) -> bool {
        let f = |x: f64, [a, b]: [f64; 2]| x < a.min(b) - 1e-9 * (b - a).abs() || x > a.max(b) + 1e-9 * (b - a).abs();
        (!self.ferme[0] && f(w[0], self.u)) || (!self.ferme[1] && f(w[1], self.v))
    }
    /// Géodésique : partie de `w`, à `angle` degrés de X_u, elle avance de `long`. La ligne s'arrête au bord.
    pub fn geodesique(&self, w: [f64; 2], angle: f64, long: f64, n: usize) -> Option<Vec<[f64; 2]>> {
        let o = self.local(w)?;
        let a = angle.to_radians();
        let e = unite(o.u);
        let d = plus(e.map(|x| x * a.cos()), croix(o.n, e), a.sin());
        let ([p, q], sens) = (o.tangent(d), long.signum());
        // X″ reste normale à la surface : c'est toute l'équation.
        let f = |y: [f64; 4]| -> Option<[f64; 4]> {
            let l = self.local([y[0], y[1]])?;
            let [a, b] = l.tangent(l.second([y[2], y[3]]));
            Some([y[2], y[3], -a, -b])
        };
        let (h, mut y, mut r) = (long.abs() / n as f64, [w[0], w[1], p * sens, q * sens], vec![w]);
        for _ in 0..n {
            for _ in 0..4 {
                let (h, av) = (h / 4., |y: [f64; 4], k: [f64; 4], h: f64| [0, 1, 2, 3].map(|i| y[i] + h * k[i]));
                let k1 = f(y)?;
                let k2 = f(av(y, k1, h / 2.))?;
                let k3 = f(av(y, k2, h / 2.))?;
                let k4 = f(av(y, k3, h))?;
                y = [0, 1, 2, 3].map(|i| y[i] + h / 6. * (k1[i] + 2. * k2[i] + 2. * k3[i] + k4[i]));
            }
            if self.dehors([y[0], y[1]]) || !y.iter().all(|x| x.is_finite()) { break; }
            r.push([y[0], y[1]]);
        }
        Some(r)
    }
}

/// Ce qu'une autre surface laisse voir d'une facette : son contour, coupé là où l'autre passe devant.
fn coupe(e: &Ecran, z: &[V3; 4]) -> Option<Vec<V3>> {
    let vu = z.map(|p| !e.devant(p));
    if vu == [true; 4] { return None; }
    let mut r = Vec::new();
    for i in 0..4 {
        let j = (i + 1) % 4;
        if vu[i] { r.push(z[i]); }
        if vu[i] != vu[j] {
            let (mut a, mut b) = (0., 1.);
            for _ in 0..10 {
                let t = (a + b) / 2.;
                if !e.devant(mel(z[i], z[j], t)) == vu[i] { a = t } else { b = t }
            }
            r.push(mel(z[i], z[j], (a + b) / 2.));
        }
    }
    Some(r)
}

/// Opération 8 : [k, traits en u, traits en v, opaque, nombre de surfaces, surface, celles qui la cachent…]
/// → la surface prête à dessiner. Réponse : sommets, facettes, puis (x, y, z, nx, ny, nz, K, H) par sommet,
/// (i, j, n, n points à l'écran si une autre surface la coupe) par facette du fond vers l'avant, et les
/// morceaux (0 contour, 1 bord, 2 lignes de coordonnées).
pub fn dessine(q: &[f64]) -> Option<Vec<f64>> {
    let mut q = Lecteur(q);
    let (k, lu, lv, opaque, n) = (q.x()?, q.n(60)?, q.n(60)?, q.x()? != 0., q.n(8)?);
    if !(k > 0. && k < 1e5) || n == 0 { return None; }
    let toutes: Vec<Nappe> = (0..n).map(|_| Nappe::lis(&mut q)).collect::<Option<_>>()?;
    let (seule, autres) = (Ecran::neuf(&toutes[..1]), Ecran::neuf(&toutes[1..]));
    let e = Ecran::neuf(&toutes);
    let s = &toutes[0];
    let (nu, nv) = (s.nu, s.nv);
    let g: Vec<Option<Local>> = (0..=nu).flat_map(|i| (0..=nv).map(move |j| (i, j)))
        .map(|(i, j)| s.local(s.en(i as f64 / nu as f64, j as f64 / nv as f64))).collect();
    let mut faces: Vec<(f64, usize, usize, Option<Vec<V3>>)> = Vec::new();
    for i in 0..nu {
        for j in 0..nv {
            let c = i * (nv + 1) + j;
            let (Some(a), Some(b), Some(c), Some(d)) = (g[c], g[c + nv + 1], g[c + nv + 2], g[c + 1]) else { continue };
            let z = [a, b, c, d].map(|l| s.ecran(l.p));
            let m = mel(mel(z[0], z[2], 0.5), mel(z[1], z[3], 0.5), 0.5);
            // Une facette entièrement cachée n'est pas envoyée.
            if opaque && seule.devant(m) && z.iter().all(|p| seule.devant(mel(*p, m, 0.08))) { continue; }
            let reste = if n > 1 { coupe(&autres, &z) } else { None };
            if reste.as_ref().is_some_and(|r| r.len() < 3) { continue; }
            faces.push((m[2], i, j, reste));
        }
    }
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut m = Vec::new();
    let mut passe = |l: Vec<Ligne>, genre| for x in &l { decoupe(&e, x, genre, &mut m) };
    let (pas, tol) = (nu.max(nv).max(40), 1e-6 * s.taille());
    for (n, k) in [(lu, 0), (lv, 1)] {
        for i in 0..=n {
            // Le bord a son propre trait ; sur une surface fermée, le dernier trait est le premier.
            if n == 0 || (s.ferme[k] && i == n) || (!s.ferme[k] && (i == 0 || i == n)) { continue; }
            let c = i as f64 / n as f64;
            passe(s.suis(|t| if k == 0 { [c, t] } else { [t, c] }, pas), 2);
        }
    }
    let mut bords = Vec::new();
    for k in 0..2 {
        if s.ferme[k] { continue; }
        for c in [0., 1.] { bords.extend(s.suis(|t| if k == 0 { [c, t] } else { [t, c] }, pas)); }
    }
    passe(bords, 1);
    passe(recolle(s.contour(), tol), 0);
    let mut r = vec![g.len() as f64, faces.len() as f64];
    for l in &g {
        match l {
            Some(l) => { r.extend(l.p); r.extend(l.n); r.extend(l.courbures()); }
            None => r.extend([0.; 8]),
        }
    }
    for (_, i, j, reste) in faces {
        let l = reste.unwrap_or_default();
        r.extend([i as f64, j as f64, l.len() as f64]);
        r.extend(l.iter().flat_map(|p| [p[0], p[1]]));
    }
    ecris(&m, k, &mut r);
    Some(r)
}

/// La courbe demandée, en points de l'espace : lignes et numéro de genre.
enum Trace { Surface(Vec<Vec<[f64; 2]>>), Espace(Vec<Vec<V3>>) }

fn lis_courbe(q: &mut Lecteur, s: Option<&Nappe>) -> Option<Trace> {
    let mode = q.n(4)?;
    Some(match mode {
        // u(t), v(t) sur la surface
        0 => {
            let ([a, b], n) = (q.liste()?, q.n(2000)?.max(2));
            let (f, g, mut p) = (q.programme(1)?, q.programme(1)?, [0.; PILE]);
            let mut l = vec![Vec::new()];
            for i in 0..=n {
                let t = a + (b - a) * i as f64 / n as f64;
                match (calcule(&f, &[t], &mut p), calcule(&g, &[t], &mut p)) {
                    (Some(u), Some(v)) => l.last_mut()?.push([u, v]),
                    _ => l.push(Vec::new()),
                }
            }
            Trace::Surface(l)
        }
        // x(t), y(t), z(t) dans l'espace
        1 => {
            let ([a, b], n) = (q.liste()?, q.n(2000)?.max(2));
            let (f, mut p) = ([q.programme(1)?, q.programme(1)?, q.programme(1)?], [0.; PILE]);
            let mut l = vec![Vec::new()];
            for i in 0..=n {
                let t = [a + (b - a) * i as f64 / n as f64];
                match (calcule(&f[0], &t, &mut p), calcule(&f[1], &t, &mut p), calcule(&f[2], &t, &mut p)) {
                    (Some(x), Some(y), Some(z)) => l.last_mut()?.push([x, y, z]),
                    _ => l.push(Vec::new()),
                }
            }
            Trace::Espace(l)
        }
        // géodésique : u, v, angle, longueur
        2 => {
            let [u, v, a, l] = q.liste()?;
            Trace::Surface(vec![s?.geodesique([u, v], a, l, 200)?])
        }
        // lignes données point par point : axes, flèches
        4 => {
            let mut l = Vec::new();
            for _ in 0..q.n(200)? {
                let n = q.n(400)?;
                l.push((0..n).map(|_| q.liste()).collect::<Option<Vec<V3>>>()?);
            }
            Trace::Espace(l)
        }
        // lignes de niveau de g(u, v) ; `sol` les pose à une hauteur donnée
        _ => {
            let (sol, z, n) = (q.n(1)? == 1, q.x()?, q.n(60)?);
            let mut c = Vec::new();
            for _ in 0..n { c.push(q.x()?); }
            let (g, s) = (q.programme(2)?, s?);
            let mut l = Vec::new();
            for c in c {
                let f = |a: f64, b: f64| calcule(&g, &s.en(a, b), &mut [0.; PILE]).map(|x| x - c);
                l.extend(niveau(s.nu.max(48), s.nv.max(48), &f).into_iter().map(|l| l.iter().map(|&[a, b]| s.en(a, b)).collect::<Vec<_>>()));
            }
            if sol {
                Trace::Espace(l.iter().map(|l| l.iter().filter_map(|w| s.point(*w)).map(|p| [p[0], p[1], z]).collect()).collect())
            } else { Trace::Surface(l) }
        }
    })
}

/// Opération 9 : [k, 12 nombres de vue, porteuse (0 : aucune), nombre de surfaces, surfaces, courbe, 1 si
/// chaque ligne reste seule] → morceaux ; leur genre est le rang de la ligne.
pub fn courbe(q: &[f64]) -> Option<Vec<f64>> {
    let mut q = Lecteur(q);
    let k = q.x()?;
    if !(k > 0. && k < 1e5) { return None; }
    let vue = [q.liste()?, q.liste()?, q.liste()?];
    let (porte, n) = (q.n(8)?, q.n(8)?);
    let s: Vec<Nappe> = (0..n).map(|_| Nappe::lis(&mut q)).collect::<Option<_>>()?;
    let porte = if porte > 0 { Some(s.get(porte - 1)?) } else { None };
    let lignes: Vec<Vec<V3>> = match lis_courbe(&mut q, porte)? {
        Trace::Surface(l) => { let s = porte?; l.iter().map(|l| l.iter().filter_map(|w| s.point(*w)).map(|p| s.ecran(p)).collect()).collect() }
        Trace::Espace(l) => l.iter().map(|l| l.iter().map(|p| projette(&vue, *p)).collect()).collect(),
    };
    let e = Ecran::neuf(&s);
    let seules = q.0.first() == Some(&1.);
    let mut l: Vec<Ligne> = lignes.into_iter().filter(|l| l.len() > 1).map(|p| Ligne { essai: p.clone(), p, ferme: false }).collect();
    if !seules { l = recolle(l, 1e-6); }
    let mut m = Vec::new();
    for (i, x) in l.iter().enumerate() {
        // Un segment droit se regarde en quarante points.
        let n = if x.p.len() < 40 { 40usize.div_ceil(x.p.len() - 1) } else { 1 };
        let p: Vec<V3> = x.p.windows(2).flat_map(|w| (0..n).map(|t| mel(w[0], w[1], t as f64 / n as f64)).collect::<Vec<_>>()).chain(x.p.last().copied()).collect();
        decoupe(&e, &Ligne { essai: p.clone(), p, ferme: x.ferme }, i, &mut m);
    }
    let mut r = Vec::new();
    ecris(&m, k, &mut r);
    Some(r)
}

/// Opération 10 : [n, angle, surface, courbe] → repère mobile en n points à égale distance de paramètre :
/// u, v, point, X_u, X_v, normale, vecteur transporté (parti à `angle` degrés de X_u), K, H.
pub fn repere(q: &[f64]) -> Option<Vec<f64>> {
    let mut q = Lecteur(q);
    let (n, angle) = (q.n(200)?.max(1), q.x()?.to_radians());
    let s = Nappe::lis(&mut q)?;
    let Trace::Surface(l) = lis_courbe(&mut q, Some(&s))? else { return None };
    let l = l.first().filter(|l| !l.is_empty())?;
    // Transport : entre deux points voisins, la plus petite rotation qui amène une normale sur l'autre.
    let fin = 40;
    let total = if n > 1 { (n - 1) * fin } else { 0 };
    let (mut w, mut avant, mut r): (V3, V3, Vec<f64>) = ([0.; 3], [0.; 3], Vec::new());
    for i in 0..=total {
        let x = if total > 0 { i as f64 / total as f64 * (l.len() - 1) as f64 } else { 0. };
        let (j, t) = ((x as usize).min(l.len() - 1), x.fract());
        let b = l[(j + 1).min(l.len() - 1)];
        let o = s.local([0, 1].map(|c| l[j][c] + (b[c] - l[j][c]) * t))?;
        if i == 0 {
            let e = unite(o.u);
            w = plus(e.map(|x| x * angle.cos()), croix(o.n, e), angle.sin());
        } else {
            let (c, m) = (croix(avant, o.n), 1. + scal(avant, o.n));
            if m > 1e-9 { w = plus(plus(w, croix(c, w), 1.), croix(c, croix(c, w)), 1. / m); }
            w = unite(plus(w, o.n, -scal(w, o.n)));
        }
        avant = o.n;
        if i % fin == 0 {
            r.extend([l[j][0] + (b[0] - l[j][0]) * t, l[j][1] + (b[1] - l[j][1]) * t]);
            for a in [o.p, o.u, o.v, o.n, w] { r.extend(a); }
            r.extend(o.courbures());
        }
    }
    Some(r)
}

/// Opération 13 : [n, t0, t1, x(t), y(t), z(t)] → repère de Frenet : point, T, N, B, courbure, torsion.
pub fn frenet(q: &[f64]) -> Option<Vec<f64>> {
    let mut q = Lecteur(q);
    let (n, [a, b]) = (q.n(400)?.max(1), q.liste()?);
    let f = [q.programme(1)?, q.programme(1)?, q.programme(1)?];
    let en = |t: f64| -> Option<(V3, V3, V3, V3, f64, f64)> {
        let mut p = [Jet::nombre(0.); PILE];
        let x = [Jet::variable(t, 0)];
        let j = [calcule(&f[0], &x, &mut p)?, calcule(&f[1], &x, &mut p)?, calcule(&f[2], &x, &mut p)?];
        let (d, dd) = (j.map(|j| j.d[0]), j.map(|j| j.dd[0]));
        let (v, c) = (norme(d), croix(d, dd));
        if v < 1e-12 || !norme(c).is_finite() { return None; }
        let (tg, courbure) = (unite(d), norme(c) / v.powi(3));
        // Sur une droite, la normale n'est pas définie : on en choisit une.
        let bi = if courbure > 1e-9 { unite(c) } else { unite(croix(tg, if tg[2].abs() < 0.9 { [0., 0., 1.] } else { [1., 0., 0.] })) };
        Some((j.map(|j| j.x), tg, croix(bi, tg), bi, courbure, v))
    };
    let h = 1e-4 * (b - a).abs().max(1e-3);
    let mut r = Vec::new();
    for i in 0..n {
        let t = if n > 1 { a + (b - a) * i as f64 / (n - 1) as f64 } else { a };
        let (p, tg, no, bi, c, v) = en(t)?;
        let torsion = match (en(t - h), en(t + h)) {
            (Some(x), Some(y)) if c > 1e-9 => -scal(moins(y.3, x.3), no) / (2. * h * v),
            _ => 0.,
        };
        for a in [p, tg, no, bi] { r.extend(a); }
        r.extend([c, torsion]);
    }
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    // Programmes en radians : u → 1, v → 20
    const COS_U: [f64; 2] = [1., 13.];
    const SIN_U: [f64; 2] = [1., 12.];
    const TOUR: f64 = std::f64::consts::TAU;
    /// Vue le long de l'axe des y : abscisse x, hauteur z, profondeur −y.
    const VUE: [f64; 12] = [1., 0., 0., 0., 0., 0., 1., 0., 0., -1., 0., 0.];

    fn bloc(n: [usize; 2], d: [f64; 4], x: [&[f64]; 3]) -> Vec<f64> {
        let mut q = vec![n[0] as f64, n[1] as f64];
        q.extend(d);
        q.extend(VUE);
        for c in x { q.push(c.len() as f64); q.extend(c); }
        q
    }
    fn tore() -> Vec<f64> {
        // (2 + cos v) cos u, (2 + cos v) sin u, sin v
        let r = [0., 2., 20., 13., 2.];
        let x: Vec<f64> = r.iter().chain(&COS_U).copied().chain([4.]).collect();
        let y: Vec<f64> = r.iter().chain(&SIN_U).copied().chain([4.]).collect();
        bloc([48, 24], [0., TOUR, 0., TOUR], [&x, &y, &[20., 12.]])
    }
    fn sphere() -> Vec<f64> {
        // latitude v de −90° à 90°
        let x = [20., 13., 1., 13., 4.];
        let y = [20., 13., 1., 12., 4.];
        bloc([48, 24], [0., TOUR, -TOUR / 4., TOUR / 4.], [&x, &y, &[20., 12.]])
    }
    fn lis(q: &[f64]) -> Nappe { Nappe::lis(&mut Lecteur(q)).unwrap() }
    fn morceaux(mut r: &[f64]) -> Vec<(usize, bool, Vec<f64>)> {
        let mut m = Vec::new();
        while r.len() >= 5 {
            let n = r[2] as usize;
            m.push((r[0] as usize, r[1] == 1., r[3..5 + 6 * n].to_vec()));
            r = &r[5 + 6 * n..];
        }
        assert!(r.is_empty());
        m
    }

    #[test]
    fn courbures_connues() {
        let t = lis(&tore());
        assert_eq!(t.ferme, [true, true]);
        for v in [0., 0.7, 2., 3.1] {
            let [k, _] = t.local([0.4, v]).unwrap().courbures();
            assert!((k - v.cos() / (2. + v.cos())).abs() < 1e-12);
        }
        let s = lis(&sphere());
        assert_eq!(s.ferme, [true, false]);
        for w in [[0.3, 0.2], [0., TOUR / 4.], [1., -TOUR / 4.]] {
            let o = s.local(w).unwrap();
            assert!((o.courbures()[0] - 1.).abs() < 1e-3, "pôle compris");
            assert!(norme(moins(o.n, o.p)).min(norme(plus(o.n, o.p, 1.))) < 1e-2);
        }
    }

    #[test]
    fn contour_de_la_sphere() {
        let mut q = vec![40., 0., 0., 1., 1.];
        q.extend(sphere());
        let r = dessine(&q).unwrap();
        let (nv, nf) = (r[0] as usize, r[1] as usize);
        assert_eq!(nv, 49 * 25);
        assert!(nf < 48 * 24 * 6 / 10, "les facettes de derrière sont retirées : {nf}");
        let m = morceaux(&r[2 + 8 * nv + 3 * nf..]);
        assert_eq!(m.len(), 1, "un seul cercle, sans bord ni couture");
        let (genre, vu, l) = &m[0];
        assert!(*genre == 0 && *vu);
        for p in [&l[..2], &l[l.len() - 2..]] { assert!((p[0].hypot(p[1]) - 1.).abs() < 5e-3); }
        assert!((l[0] - l[l.len() - 2]).hypot(l[1] - l[l.len() - 1]) < 1e-6, "il se referme");
    }

    #[test]
    fn un_cercle_passe_derriere() {
        // L'équateur vu de face : une moitié devant, une moitié cachée.
        let mut q = vec![40.];
        let mut vue = VUE;
        vue[4..8].copy_from_slice(&[0., 0.5, 0.75f64.sqrt(), 0.]); // vue plongeante
        vue[8..12].copy_from_slice(&[0., -(0.75f64.sqrt()), 0.5, 0.]);
        q.extend(vue);
        q.extend([1., 1.]);
        let mut s = sphere();
        s[6..18].copy_from_slice(&vue);
        q.extend(&s);
        q.extend([0., 0., TOUR, 160., 1., 1., 2., 0., 0.]);
        let m = morceaux(&courbe(&q).unwrap());
        assert_eq!(m.len(), 2);
        let (vu, cache) = (m.iter().find(|m| m.1).unwrap(), m.iter().find(|m| !m.1).unwrap());
        // le trait caché est celui du fond (ordonnée positive en vue plongeante)
        assert!(cache.2[1..].iter().skip(5).step_by(6).any(|y| *y > 0.45));
        assert!(vu.2[1..].iter().skip(5).step_by(6).any(|y| *y < -0.45));
    }

    #[test]
    fn geodesiques() {
        let s = lis(&sphere());
        // Un grand cercle reste dans un plan passant par le centre.
        let l = s.geodesique([0., 0.], 40., 3., 60).unwrap();
        assert_eq!(l.len(), 61);
        let p: Vec<V3> = l.iter().map(|w| s.point(*w).unwrap()).collect();
        let n = unite(croix(p[0], p[20]));
        assert!(p.iter().all(|p| scal(n, *p).abs() < 1e-7));
        // Longueur parcourue : celle qui est demandée.
        let long: f64 = p.windows(2).map(|w| norme(moins(w[1], w[0]))).sum();
        assert!((long - 3.).abs() < 1e-3, "{long}");
        // Un angle droit avec X_u : on suit le méridien.
        assert!(s.geodesique([1., 0.], 90., 1., 10).unwrap().iter().all(|w| (w[0] - 1.).abs() < 1e-9));
    }

    #[test]
    fn transport_autour_d_un_parallele() {
        // Au parallèle de latitude φ, le vecteur revient tourné de 2π·sin φ.
        let phi = 0.5f64;
        let mut q = vec![33., 0.];
        q.extend(sphere());
        q.extend([0., 0., TOUR, 200., 1., 1., 2., 0., phi]);
        let r = repere(&q).unwrap();
        assert_eq!(r.len(), 33 * 19);
        let (a, z) = (&r[14..17], &r[32 * 19 + 14..32 * 19 + 17]);
        let c = a[0] * z[0] + a[1] * z[1] + a[2] * z[2];
        assert!((c - (TOUR * phi.sin()).cos()).abs() < 2e-3, "{c}");
    }

    #[test]
    fn helice() {
        // (cos t, sin t, t) : courbure et torsion 1/2
        let q = [3., 0., 2., 2., 1., 13., 2., 1., 12., 1., 1.];
        let r = frenet(&q).unwrap();
        for m in r.chunks(14) { assert!((m[12] - 0.5).abs() < 1e-9 && (m[13] - 0.5).abs() < 1e-5, "{m:?}"); }
    }

    #[test]
    fn niveaux_d_un_paraboloide() {
        // z = x² + y², z = 1 : un cercle de rayon 1, entier
        let g = |a: f64, b: f64| { let (x, y) = (4. * a - 2., 4. * b - 2.); Some(x * x + y * y - 1.) };
        let l = niveau(40, 40, &g);
        assert_eq!(l.len(), 1);
        assert_eq!(l[0][0], *l[0].last().unwrap());
        assert!(l[0].iter().all(|p| ((4. * p[0] - 2.).hypot(4. * p[1] - 2.) - 1.).abs() < 1e-6));
    }

    #[test]
    fn demandes_mal_formees() {
        let t = tore();
        for n in 0..t.len() {
            let mut q = vec![40., 6., 6., 1., 1.];
            q.extend(&t[..n]);
            assert!(dessine(&q).is_none());
        }
        assert!(courbe(&[]).is_none() && repere(&[1., 0.]).is_none() && frenet(&[2., 0.]).is_none());
    }
}
