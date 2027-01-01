//! Le cœur des calculs : chaque opération parcourt la mémoire sur place, par lignes aussi longues que possible, sans
//! recopier ce qu'elle lit. Une vue, une transposée ou un tableau étalé ne sont que d'autres pas.
use super::{Cases, DIMS, Forme, Tableau, Type};
use std::cell::Cell;
use std::rc::Rc;

type Nombres = [Cell<f64>];

/// Visite la forme `f` dans l'ordre de lecture. Chaque appel reçoit, pour `N` tableaux, le début d'une ligne et son
/// pas ; les dimensions qui se suivent en mémoire pour tous n'en font qu'une.
pub fn lignes<const N: usize>(f: &Forme, debuts: [i32; N], pas: [&[i32; DIMS]; N], mut g: impl FnMut([i32; N], usize, [i32; N])) {
    if f.nb() == 0 { return; }
    let mut l: [(i32, [i32; N]); DIMS] = [(1, [0; N]); DIMS];
    let mut r = 0;
    for (k, n) in f.dims().iter().enumerate() {
        if *n == 1 { continue; }
        let n = *n as i32;
        let p: [i32; N] = std::array::from_fn(|j| pas[j][k]);
        if r > 0 && (0..N).all(|j| l[r - 1].1[j] == p[j] * n) { l[r - 1] = (l[r - 1].0 * n, p); } else { l[r] = (n, p); r += 1; }
    }
    if r == 0 { return g(debuts, 1, [0; N]); }
    let (n, p) = l[r - 1];
    let (mut ici, mut rang) = (debuts, [0i32; DIMS]);
    'tout: loop {
        g(ici, n as usize, p);
        let mut k = r - 1;
        loop {
            if k == 0 { break 'tout; }
            k -= 1;
            rang[k] += 1;
            for (x, p) in ici.iter_mut().zip(&l[k].1) { *x += p; }
            if rang[k] < l[k].0 { break; }
            rang[k] = 0;
            for (x, p) in ici.iter_mut().zip(&l[k].1) { *x -= p * l[k].0; }
        }
    }
}
/// `n` cases à partir de `i`, quand elles se suivent.
fn suite(s: &Nombres, i: i32, n: usize) -> &Nombres { &s[i as usize..i as usize + n] }
fn case(s: &Nombres, i: i32, k: i32, p: i32) -> f64 { s[(i + k * p) as usize].get() }

impl Tableau {
    /// Début et pas de ce tableau étalé sur la forme `f` : une dimension de taille 1 ne fait plus avancer.
    pub(super) fn etale_sur(&self, f: &Forme) -> Option<(i32, [i32; DIMS])> {
        let (debut, propre) = self.repere();
        let (a, b) = (self.forme.dims(), f.dims());
        let trop = a.len().saturating_sub(b.len());
        if a[..trop].iter().any(|x| *x != 1) { return None; }
        let a = &a[trop..];
        let mut p = [0; DIMS];
        for k in 0..a.len() { let j = b.len() - a.len() + k; if a[k] == 1 { continue; } if a[k] != b[j] { return None; } p[j] = propre[trop + k]; }
        Some((debut as i32, p))
    }
    /// Les nombres d'une vue, dans l'ordre de lecture.
    pub(super) fn releve(&self) -> Vec<f64> {
        let (d, p) = self.repere();
        let (s, large) = (self.stock(), self.large());
        let mut v = Vec::with_capacity(self.forme.nb() * large);
        lignes(&self.forme, [d as i32], [&p], |[i], n, [p]| match (large, p) {
            (1, 1) => v.extend(suite(s, i, n).iter().map(Cell::get)),
            (1, _) => v.extend((0..n as i32).map(|k| case(s, i, k, p))),
            (_, 1) => v.extend(suite(s, 2 * i, 2 * n).iter().map(Cell::get)),
            _ => for k in 0..n as i32 { let r = 2 * (i + k * p) as usize; v.push(s[r].get()); v.push(s[r + 1].get()); },
        });
        v
    }
    /// Écrit `v` sur les cases d'une vue de ce tableau. Rend vrai si un entier y perd sa partie décimale.
    pub(super) fn recopie(&self, debut: usize, f: &Forme, pas: &[i32; DIMS], v: &Rc<Tableau>) -> Option<bool> {
        // Une tranche recopiée sur elle-même se lit en entier avant que rien ne change.
        let v = if std::ptr::eq(v.stock().as_ptr(), self.stock().as_ptr()) { v.copie() } else { v.clone() };
        let (e, q) = v.etale_sur(f)?;
        let (s, t) = (self.stock(), v.stock());
        if self.genre == Type::Complexe || v.genre == Type::Complexe {
            let (l, m) = (self.large() as i32, v.large() as i32);
            lignes(f, [debut as i32, e], [pas, &q], |[i, j], n, [p, q]| for k in 0..n as i32 { let (r, u) = (((i + k * p) * l) as usize, ((j + k * q) * m) as usize); s[r].set(t[u].get()); if l == 2 { s[r + 1].set(if m == 2 { t[u + 1].get() } else { 0.0 }); } });
            return Some(false);
        }
        let mut tronque = false;
        let (genre, brut) = (self.genre, self.genre >= v.genre);
        lignes(f, [debut as i32, e], [pas, &q], |[i, j], n, [p, q]| {
            if brut && p == 1 && q == 1 { for (x, y) in suite(s, i, n).iter().zip(suite(t, j, n)) { x.set(y.get()); } return; }
            if brut && p == 1 && q == 0 { let y = t[j as usize].get(); for x in suite(s, i, n) { x.set(y); } return; }
            for k in 0..n as i32 {
                let mut x = case(t, j, k, q);
                if !brut { match genre { Type::Ent => { tronque |= x.fract() != 0.0; x = x.trunc(); } Type::Bool => x = f64::from(u8::from(x != 0.0)), _ => {} } }
                s[(i + k * p) as usize].set(x);
            }
        });
        Some(tronque)
    }
}
/// `g` sur chaque paire de cases de deux tableaux de réels étalés sur `f`.
#[inline]
pub fn deux(f: &Forme, a: &Tableau, b: &Tableau, g: impl Fn(f64, f64) -> f64) -> Vec<f64> {
    let mut v = Vec::with_capacity(f.nb());
    let (Some((i, p)), Some((j, q))) = (a.etale_sur(f), b.etale_sur(f)) else { return v };
    let (s, t) = (a.stock(), b.stock());
    lignes(f, [i, j], [&p, &q], |[i, j], n, [p, q]| match (p, q) {
        (1, 1) => v.extend(suite(s, i, n).iter().zip(suite(t, j, n)).map(|(x, y)| g(x.get(), y.get()))),
        (1, 0) => { let y = t[j as usize].get(); v.extend(suite(s, i, n).iter().map(|x| g(x.get(), y))); }
        (0, 1) => { let x = s[i as usize].get(); v.extend(suite(t, j, n).iter().map(|y| g(x, y.get()))); }
        _ => v.extend((0..n as i32).map(|k| g(case(s, i, k, p), case(t, j, k, q)))),
    });
    v
}
/// Le même parcours sur des complexes ; un réel y entre avec une partie imaginaire nulle.
#[inline]
pub fn deux_complexes(f: &Forme, a: &Tableau, b: &Tableau, mut g: impl FnMut((f64, f64), (f64, f64))) {
    let (Some((i, p)), Some((j, q))) = (a.etale_sur(f), b.etale_sur(f)) else { return };
    let (s, t) = (a.stock(), b.stock());
    let paire = |c: &Nombres| (c[0].get(), c[1].get());
    match (a.large(), b.large()) {
        (2, 2) => lignes(f, [i, j], [&p, &q], |[i, j], n, [p, q]| {
            if p == 1 && q == 1 { for (x, y) in suite(s, 2 * i, 2 * n).chunks_exact(2).zip(suite(t, 2 * j, 2 * n).chunks_exact(2)) { g(paire(x), paire(y)); } return; }
            for k in 0..n as i32 { g(paire(&s[2 * (i + k * p) as usize..]), paire(&t[2 * (j + k * q) as usize..])); }
        }),
        (2, _) => lignes(f, [i, j], [&p, &q], |[i, j], n, [p, q]| for k in 0..n as i32 { g(paire(&s[2 * (i + k * p) as usize..]), (case(t, j, k, q), 0.0)); }),
        (_, 2) => lignes(f, [i, j], [&p, &q], |[i, j], n, [p, q]| for k in 0..n as i32 { g((case(s, i, k, p), 0.0), paire(&t[2 * (j + k * q) as usize..])); }),
        _ => lignes(f, [i, j], [&p, &q], |[i, j], n, [p, q]| for k in 0..n as i32 { g((case(s, i, k, p), 0.0), (case(t, j, k, q), 0.0)); }),
    }
}
/// Là où `c` est vrai, la case de `a` ; ailleurs, celle de `b`.
pub fn selon(c: &Tableau, a: &Tableau, b: &Tableau) -> Result<Rc<Tableau>, String> {
    let f = super::commune(&c.forme, &a.forme).and_then(|f| super::commune(&f, &b.forme)).ok_or("Ces trois tableaux n'ont pas des formes compatibles.")?;
    let f = Forme::new(&f.liste())?;
    crate::langage::profond::travaille(f.nb() / 24);
    let genre = a.genre.max(b.genre);
    let (Some((i, p)), Some((j, q)), Some((k, r))) = (c.etale_sur(&f), a.etale_sur(&f), b.etale_sur(&f)) else { return Err("Ces trois tableaux n'ont pas des formes compatibles.".into()) };
    let (t, s, u) = (c.stock(), a.stock(), b.stock());
    let (lc, la, lb) = (c.large() as i32, a.large() as i32, b.large() as i32);
    if genre == Type::Complexe {
        let mut v = Vec::with_capacity(2 * f.nb());
        let lit = |s: &Nombres, l: i32, i: i32| { let i = (l * i) as usize; [s[i].get(), if l == 2 { s[i + 1].get() } else { 0.0 }] };
        lignes(&f, [i, j, k], [&p, &q, &r], |[i, j, k], n, [p, q, r]| for x in 0..n as i32 { let [m, w] = lit(t, lc, i + x * p); v.extend(if m != 0.0 || w != 0.0 { lit(s, la, j + x * q) } else { lit(u, lb, k + x * r) }); });
        return Ok(Tableau::new(f, genre, v));
    }
    let mut v = Vec::with_capacity(f.nb());
    lignes(&f, [i, j, k], [&p, &q, &r], |[i, j, k], n, [p, q, r]| {
        if p == 1 && lc == 1 && (0..=1).contains(&q) && (0..=1).contains(&r) {
            let m = suite(t, i, n);
            match (q, r) {
                (1, 1) => v.extend(m.iter().zip(suite(s, j, n)).zip(suite(u, k, n)).map(|((m, x), y)| if m.get() != 0.0 { x.get() } else { y.get() })),
                (1, _) => { let y = u[k as usize].get(); v.extend(m.iter().zip(suite(s, j, n)).map(|(m, x)| if m.get() != 0.0 { x.get() } else { y })); }
                (_, 1) => { let x = s[j as usize].get(); v.extend(m.iter().zip(suite(u, k, n)).map(|(m, y)| if m.get() != 0.0 { x } else { y.get() })); }
                _ => { let (x, y) = (s[j as usize].get(), u[k as usize].get()); v.extend(m.iter().map(|m| if m.get() != 0.0 { x } else { y })); }
            }
            return;
        }
        v.extend((0..n as i32).map(|x| if case(t, lc * i, x, lc * p) != 0.0 { case(s, j, x, q) } else { case(u, k, x, r) }));
    });
    Ok(Tableau::new(f, genre, v))
}

/// Résume `v` le long de sa dimension du milieu, ligne après ligne. `None` si l'opération ne se fait pas ainsi.
pub fn par_lignes(nom: &str, v: &[f64], [dehors, n, dedans]: [usize; 3]) -> Option<Vec<f64>> {
    let mut r = Vec::with_capacity(dehors * dedans);
    let mut plie = |depart: f64, g: &dyn Fn(&mut [f64], &[f64])| for i in 0..dehors { let mut s = vec![depart; dedans]; for k in 0..n { let d = (i * n + k) * dedans; g(&mut s, &v[d..d + dedans]); } r.extend(s); };
    match nom {
        "sum" | "mean" => for i in 0..dehors {
            // La somme garde ses restes, comme `somme` : une longue suite de petits nombres ne perd rien.
            let (mut s, mut c) = (vec![0.0f64; dedans], vec![0.0f64; dedans]);
            for k in 0..n { let d = (i * n + k) * dedans; for ((s, c), x) in s.iter_mut().zip(&mut c).zip(&v[d..d + dedans]) { let t = *s + x; *c += if s.abs() >= x.abs() { (*s - t) + x } else { (x - t) + *s }; *s = t; } }
            let part = if nom == "mean" { n as f64 } else { 1.0 };
            r.extend(s.iter().zip(&c).map(|(s, c)| if c.is_finite() { s + c } else { *s } / part));
        },
        "prod" => plie(1.0, &|s, l| for (s, x) in s.iter_mut().zip(l) { *s *= x; }),
        "max" => plie(f64::NEG_INFINITY, &|s, l| for (s, x) in s.iter_mut().zip(l) { *s = s.max(*x); }),
        "min" => plie(f64::INFINITY, &|s, l| for (s, x) in s.iter_mut().zip(l) { *s = s.min(*x); }),
        "any" => plie(0.0, &|s, l| for (s, x) in s.iter_mut().zip(l) { if *x != 0.0 { *s = 1.0; } }),
        "all" => plie(1.0, &|s, l| for (s, x) in s.iter_mut().zip(l) { if *x == 0.0 { *s = 0.0; } }),
        "count_nonzero" => plie(0.0, &|s, l| for (s, x) in s.iter_mut().zip(l) { if *x != 0.0 { *s += 1.0; } }),
        _ => return None,
    }
    Some(r)
}
/// Produit scalaire, quatre termes à la fois.
pub fn scalaire(a: &[Cell<f64>], b: &[f64]) -> f64 {
    let mut s = [0.0; 4];
    let (x, y) = (a.chunks_exact(4), b.chunks_exact(4));
    let reste: f64 = x.remainder().iter().zip(y.remainder()).map(|(a, b)| a.get() * b).sum();
    for (a, b) in x.zip(y) { for k in 0..4 { s[k] += a[k].get() * b[k]; } }
    (s[0] + s[1]) + (s[2] + s[3]) + reste
}
/// Vrai si toutes les cases se suivent : rien à recopier pour les lire.
pub fn est_vue(t: &Tableau) -> bool { matches!(t.cases, Cases::Vue { .. }) }
