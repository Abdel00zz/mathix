//! Un groupe fini d'ordre 64 au plus, donné comme produit de groupes connus : sa table, tous ses
//! sous-groupes, ceux qui sont distingués, leurs classes de conjugaison et leur type.

use crate::surface::Lecteur;

/// Un facteur : 0 cyclique Z/n, 1 diédral D_n (2n éléments), 2 symétrique S_n, 3 alterné A_n, 4 quaternions Q_n.
struct Facteur { genre: usize, n: usize, ordre: usize, perms: Vec<Vec<usize>> }

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 { return vec![vec![]]; }
    // Ordre lexicographique : la première est l'identité.
    let mut r = Vec::new();
    let mut p: Vec<usize> = (0..n).collect();
    loop {
        r.push(p.clone());
        let Some(i) = (1..n).rev().find(|&i| p[i - 1] < p[i]) else { return r };
        let j = (i..n).rev().find(|&j| p[j] > p[i - 1]).unwrap();
        p.swap(i - 1, j);
        p[i..].reverse();
    }
}
fn paire(p: &[usize]) -> bool {
    (0..p.len()).flat_map(|i| (0..i).map(move |j| (i, j))).filter(|&(i, j)| p[j] > p[i]).count() % 2 == 0
}

impl Facteur {
    fn neuf(genre: usize, n: usize) -> Option<Self> {
        let perms = match genre {
            2 if (1..=4).contains(&n) => permutations(n),
            3 if (2..=5).contains(&n) => permutations(n).into_iter().filter(|p| paire(p)).collect(),
            2 | 3 => return None,
            _ => Vec::new(),
        };
        let ordre = match genre {
            0 if n >= 1 => n,
            1 if n >= 1 => 2 * n,
            2 | 3 => perms.len(),
            4 if n >= 8 && n % 4 == 0 => n,
            _ => return None,
        };
        Some(Facteur { genre, n, ordre, perms })
    }
    /// Produit de deux éléments. D_n : r^a s^e est rangé en a + n·e ; Q_n : a^k b^e en k + (n/2)·e.
    fn produit(&self, x: usize, y: usize) -> usize {
        match self.genre {
            0 => (x + y) % self.n,
            1 | 4 => {
                let m = if self.genre == 1 { self.n } else { self.n / 2 };
                let ((a, e), (b, f)) = ((x % m, x / m), (y % m, y / m));
                let mut k = if e == 1 { a + m - b } else { a + b };
                if self.genre == 4 && e + f == 2 { k += m / 2; } // b² = a^(m/2)
                k % m + m * ((e + f) % 2)
            }
            _ => {
                let (p, q) = (&self.perms[x], &self.perms[y]);
                let r: Vec<usize> = q.iter().map(|&i| p[i]).collect();
                self.perms.binary_search(&r).unwrap_or(0)
            }
        }
    }
}

struct Groupe { n: usize, t: Vec<u8> }
impl Groupe {
    fn neuf(f: &[Facteur]) -> Option<Self> {
        let n = f.iter().try_fold(1usize, |p, x| p.checked_mul(x.ordre).filter(|&p| p <= 64))?;
        // Un élément est un nombre à plusieurs chiffres, un par facteur ; le premier facteur varie le moins vite.
        let chiffres = |mut x: usize| {
            let mut c = vec![0; f.len()];
            for (i, g) in f.iter().enumerate().rev() { c[i] = x % g.ordre; x /= g.ordre; }
            c
        };
        let c: Vec<_> = (0..n).map(chiffres).collect();
        let t = (0..n * n).map(|k| {
            c[k / n].iter().zip(&c[k % n]).zip(f).fold(0, |r, ((&x, &y), g)| r * g.ordre + g.produit(x, y)) as u8
        }).collect();
        Some(Groupe { n, t })
    }
    fn fois(&self, a: usize, b: usize) -> usize { self.t[a * self.n + b] as usize }
    fn inverse(&self, a: usize) -> usize { (0..self.n).find(|&b| self.fois(a, b) == 0).unwrap_or(0) }
    fn ordre(&self, a: usize) -> usize {
        let (mut x, mut n) = (a, 1);
        while x != 0 { x = self.fois(x, a); n += 1; }
        n
    }
    /// Le plus petit sous-groupe qui contient ces éléments.
    fn engendre(&self, s: u64) -> u64 {
        let g: Vec<usize> = elements(s).collect();
        let (mut m, mut file) = (1u64, vec![0]);
        while let Some(x) = file.pop() {
            for &a in &g {
                let y = self.fois(x, a);
                if m >> y & 1 == 0 { m |= 1 << y; file.push(y); }
            }
        }
        m
    }
    fn sous_groupes(&self) -> Vec<u64> {
        let mut cycles: Vec<u64> = (0..self.n).map(|a| self.engendre(1 << a)).collect();
        cycles.sort_unstable();
        cycles.dedup();
        let mut r = cycles.clone();
        let mut i = 0;
        while i < r.len() && r.len() < 400 {
            for &c in &cycles {
                if c & !r[i] != 0 {
                    let h = self.engendre(r[i] | c);
                    if !r.contains(&h) { r.push(h); }
                }
            }
            i += 1;
        }
        r
    }
    fn conjugue(&self, h: u64, g: usize) -> u64 {
        let i = self.inverse(g);
        elements(h).fold(0, |m, x| m | 1 << self.fois(self.fois(g, x), i))
    }
    /// Type du sous-groupe : [genre, paramètres…]. 0 cyclique ou produit de cycliques (facteurs invariants),
    /// 1 diédral, 2 S_n, 3 A_n, 4 quaternions, 9 inconnu (son ordre).
    fn genre(&self, h: u64) -> Vec<f64> {
        let e: Vec<usize> = elements(h).collect();
        let n = e.len();
        let o: Vec<usize> = e.iter().map(|&x| self.ordre(x)).collect();
        let combien = |k: usize| o.iter().filter(|&&x| x == k).count();
        if e.iter().all(|&a| e.iter().all(|&b| self.fois(a, b) == self.fois(b, a))) {
            // Combien de x vérifient p^k·x = 0 dit combien de facteurs sont d'ordre au moins p^k.
            let (mut m, mut inv) = (n, Vec::<usize>::new());
            let mut p = 2;
            while m > 1 {
                if m % p != 0 { p += 1; continue; }
                while m % p == 0 { m /= p; }
                let (mut avant, mut q) = (1, p);
                loop {
                    let c = o.iter().filter(|&&x| q % x == 0).count();
                    if c == avant { break; }
                    let (mut r, mut x) = (0, c / avant);
                    while x > 1 { x /= p; r += 1; }
                    while inv.len() < r { inv.push(1); }
                    for f in inv.iter_mut().take(r) { *f *= p; }
                    avant = c;
                    q *= p;
                }
            }
            inv.reverse();
            if inv.is_empty() { inv.push(1); }
            return std::iter::once(0.).chain(inv.iter().map(|&x| x as f64)).collect();
        }
        let m = n / 2;
        let t = match n {
            6 => [2, 3],
            12 if combien(3) == 8 => [3, 4],
            24 if combien(2) == 9 && combien(3) == 8 && combien(4) == 6 => [2, 4],
            60 if combien(5) == 24 && combien(3) == 20 => [3, 5],
            _ if combien(m) > 0 && combien(2) == m + usize::from(m % 2 == 0) => [1, m],
            _ if n % 4 == 0 && combien(m) > 0 && combien(2) == 1 => [4, n],
            _ => [9, n],
        };
        t.map(|x| x as f64).to_vec()
    }
}
impl Groupe {
    /// Le plus petit système de générateurs, pris dans l'ordre des éléments.
    fn generateurs(&self, h: u64) -> Vec<usize> {
        let e: Vec<usize> = elements(h).filter(|&x| x > 0).collect();
        fn cherche(g: &Groupe, h: u64, e: &[usize], k: usize, s: u64) -> Option<Vec<usize>> {
            if k == 0 { return (g.engendre(s) == h).then(Vec::new); }
            (0..e.len()).find_map(|i| cherche(g, h, &e[i + 1..], k - 1, s | 1 << e[i]).map(|mut r| { r.insert(0, e[i]); r }))
        }
        (0..=6).find_map(|k| cherche(self, h, &e, k, 0)).unwrap_or(e)
    }
    /// Les classes à gauche gH, celle de l'élément neutre en premier.
    fn classes(&self, h: u64) -> Vec<Vec<usize>> {
        let (mut vus, mut r) = (0u64, Vec::new());
        for g in 0..self.n {
            if vus >> g & 1 == 1 { continue; }
            let c: Vec<usize> = elements(h).map(|x| self.fois(g, x)).collect();
            for x in &c { vus |= 1 << x; }
            r.push(c);
        }
        r
    }
    fn distingue(&self, h: u64) -> bool { (0..self.n).all(|g| self.conjugue(h, g) == h) }
    fn lis(q: &mut Lecteur) -> Option<Self> {
        let n = q.n(6)?;
        if n == 0 { return None; }
        let f = (0..n).map(|_| Facteur::neuf(q.n(4)?, q.n(64)?)).collect::<Option<Vec<_>>>()?;
        Groupe::neuf(&f)
    }
    /// Des éléments : leur nombre, puis leurs rangs.
    fn liste(&self, q: &mut Lecteur) -> Option<Vec<usize>> { (0..q.n(8)?).map(|_| q.n(self.n - 1)).collect() }
}
fn elements(h: u64) -> impl Iterator<Item = usize> { (0..64).filter(move |i| h >> i & 1 == 1) }

/// Opération 11 : [facteurs, (genre, n)…] → [ordre, table (ordre²), centre et dérivé (rangs des sous-groupes),
/// nombre de sous-groupes, puis pour chacun : effectif, éléments…, distingué, classe, longueur du type, type…,
/// nombre de générateurs, générateurs…, puis nombre d'inclusions immédiates et (petit, grand)…]. Les sous-groupes vont du plus petit au plus grand.
pub fn analyse(q: &[f64]) -> Option<Vec<f64>> {
    let mut q = Lecteur(q);
    let g = Groupe::lis(&mut q).filter(|_| q.0.is_empty())?;
    let tout = if g.n == 64 { u64::MAX } else { (1 << g.n) - 1 };
    let mut s: Vec<(u64, u64)> = g.sous_groupes().into_iter()
        // Une classe de conjugaison se reconnaît à son plus petit membre.
        .map(|h| (h, (0..g.n).map(|x| g.conjugue(h, x)).min().unwrap_or(h))).collect();
    s.sort_by_key(|&(h, c)| (h.count_ones(), c.reverse_bits() ^ u64::MAX, h.reverse_bits() ^ u64::MAX));
    let mut classes: Vec<u64> = Vec::new();
    let centre = (0..g.n).filter(|&a| (0..g.n).all(|b| g.fois(a, b) == g.fois(b, a))).fold(0u64, |m, x| m | 1 << x);
    let commutateurs = (0..g.n * g.n).fold(1u64, |m, k| {
        let (a, b) = (k / g.n, k % g.n);
        m | 1 << g.fois(g.fois(a, b), g.fois(g.inverse(a), g.inverse(b)))
    });
    let rang = |h: u64| s.iter().position(|x| x.0 == h).map_or(-1., |i| i as f64);
    let mut r = vec![g.n as f64];
    r.extend(g.t.iter().map(|&x| x as f64));
    r.extend([rang(centre), rang(g.engendre(commutateurs)), s.len() as f64]);
    for &(h, c) in &s {
        r.push(h.count_ones() as f64);
        r.extend(elements(h).map(|x| x as f64));
        let k = classes.iter().position(|&x| x == c).unwrap_or_else(|| { classes.push(c); classes.len() - 1 });
        r.extend([f64::from(s.iter().filter(|x| x.1 == c).count() == 1), k as f64]);
        let t = g.genre(h);
        r.push(t.len() as f64);
        r.extend(t);
        let e = g.generateurs(h);
        r.push(e.len() as f64);
        r.extend(e.iter().map(|&x| x as f64));
    }
    let mut a = Vec::new();
    for (i, &(h, _)) in s.iter().enumerate() {
        for (j, &(k, _)) in s.iter().enumerate() {
            let dans = |x: u64, y: u64| x != y && x & !y == 0;
            if dans(h, k) && !s.iter().any(|&(m, _)| dans(h, m) && dans(m, k)) { a.extend([i as f64, j as f64]); }
        }
    }
    r.push(a.len() as f64 / 2.);
    r.extend(a);
    debug_assert!(s.last().is_some_and(|x| x.0 == tout));
    Some(r)
}

/// Opération 15 : [facteurs…, nb générateurs, générateurs d'un sous-groupe H…]
/// → [effectif de H, distingué, nb de classes, éléments rangés classe par classe…].
pub fn partage(q: &[f64]) -> Option<Vec<f64>> {
    let mut q = Lecteur(q);
    let g = Groupe::lis(&mut q)?;
    let h = g.engendre(g.liste(&mut q)?.iter().fold(0, |m, &x| m | 1 << x));
    let c = g.classes(h);
    let mut r = vec![h.count_ones() as f64, f64::from(g.distingue(h)), c.len() as f64];
    r.extend(c.iter().flatten().map(|&x| x as f64));
    Some(r)
}

type P2 = [f64; 2];
fn polaire(r: f64, t: f64) -> P2 { [r * t.sin(), r * t.cos()] }
fn ecart(a: P2, b: P2) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }

/// Les anneaux du graphe : les classes g⟨a⟩, chacune parcourue par le premier générateur.
struct Graphe { anneaux: Vec<Vec<usize>>, liens: Vec<(usize, usize)>, n: usize }
impl Graphe {
    /// `pose` : pour chaque place, l'anneau qui l'occupe, son décalage, et s'il tourne à l'envers.
    fn place(&self, pose: &[(usize, usize, bool)]) -> Vec<P2> {
        let (nb, m, pi2) = (pose.len(), self.anneaux[0].len(), std::f64::consts::TAU);
        let mut p = vec![[0.; 2]; self.n];
        for (k, &(a, d, envers)) in pose.iter().enumerate() {
            let t = pi2 * k as f64 / nb as f64;
            let (c, r) = match nb {
                1 => ([0., 0.], 1.),
                2 => ([0., 0.], if k == 0 { 1. } else { 0.5 }),
                _ => (polaire(0.7, t), (0.7 * (pi2 / 2. / nb as f64).sin() * 0.66).min(0.36)),
            };
            for i in 0..m {
                let q = polaire(r, if nb > 2 { t } else { 0. } + pi2 * i as f64 / m as f64);
                p[self.anneaux[a][if envers { m - 1 - (i + d) % m } else { (i + d) % m }]] = [c[0] + q[0], c[1] + q[1]];
            }
        }
        p
    }
    /// Liens courts, qui ne passent pas sur un autre élément.
    fn cout(&self, p: &[P2]) -> f64 {
        self.liens.iter().map(|&(a, b)| {
            let (u, l) = ([p[b][0] - p[a][0], p[b][1] - p[a][1]], ecart(p[a], p[b]).max(1e-9));
            let touche = (0..self.n).filter(|&x| x != a && x != b).filter(|&x| {
                let v = [p[x][0] - p[a][0], p[x][1] - p[a][1]];
                let t = (u[0] * v[0] + u[1] * v[1]) / l / l;
                t > 0. && t < 1. && (u[0] * v[1] - u[1] * v[0]).abs() / l < 0.12
            }).count();
            l + 0.6 * touche as f64
        }).sum()
    }
}

/// Opération 16 : [facteurs…, nb générateurs (0 : choisis ici), générateurs…, puis rien ou nb et générateurs de H]
/// → [nb générateurs, générateurs…, (x, y) de chaque élément, le rayon du graphe valant 1, nb de classes,
/// (x, y) de chaque classe repliée…, distingué, classe de chaque élément…].
pub fn cayley(q: &[f64]) -> Option<Vec<f64>> {
    let mut q = Lecteur(q);
    let g = Groupe::lis(&mut q)?;
    let mut e = g.liste(&mut q)?;
    if e.is_empty() {
        // D'abord l'élément d'ordre maximal, puis celui qui agrandit le plus le sous-groupe engendré.
        let mieux = |s: u64| (0..g.n).rev().max_by_key(|&x| (g.engendre(s | 1 << x).count_ones(), g.ordre(x) == 2)).unwrap_or(0);
        let mut s = 0u64;
        while e.is_empty() || (g.engendre(s).count_ones() as usize) < g.n { let x = mieux(s); e.push(x); s |= 1 << x; }
    }
    let m = g.ordre(e[0]);
    let mut anneaux: Vec<Vec<usize>> = Vec::new();
    for x in 0..g.n {
        if anneaux.iter().any(|a| a.contains(&x)) { continue; }
        anneaux.push((0..m).scan(x, |y, _| { let r = *y; *y = g.fois(*y, e[0]); Some(r) }).collect());
    }
    let liens = e[1..].iter().flat_map(|&b| (0..g.n).map(move |x| (x, b))).map(|(x, b)| (x, g.fois(x, b))).filter(|(a, b)| a != b).collect();
    let t = Graphe { anneaux, liens, n: g.n };
    // Faire tourner les anneaux et les échanger tant que les liens raccourcissent.
    let mut pose: Vec<(usize, usize, bool)> = (0..t.anneaux.len()).map(|a| (a, 0, false)).collect();
    let mut c = t.cout(&t.place(&pose));
    for _ in 0..20 {
        let avant = c;
        for k in 1..pose.len() {
            for d in 0..2 * m {
                let avant = pose[k];
                pose[k] = (avant.0, d % m, d >= m);
                let x = t.cout(&t.place(&pose));
                if x < c - 1e-9 { c = x } else { pose[k] = avant; }
            }
            for j in 1..k {
                pose.swap(j, k);
                let x = t.cout(&t.place(&pose));
                if x < c - 1e-9 { c = x } else { pose.swap(j, k); }
            }
        }
        if c > avant - 1e-9 { break; }
    }
    let p = t.place(&pose);
    let mut r = vec![e.len() as f64];
    r.extend(e.iter().map(|&x| x as f64));
    r.extend(p.iter().flatten());
    if q.0.is_empty() { r.push(0.); return Some(r); }
    let h = g.engendre(g.liste(&mut q)?.iter().fold(0, |m, &x| m | 1 << x));
    let classes = g.classes(h);
    // Chaque classe se replie vers la place libre la plus proche de ses éléments.
    let n = classes.len();
    let place = |i: usize| if n < 2 { [0., 0.] } else { polaire(0.72, std::f64::consts::TAU * i as f64 / n as f64) };
    let loin = |k: usize, i: usize| classes[k].iter().map(|&x| ecart(p[x], place(i)).powi(2)).sum::<f64>();
    let mut a: Vec<usize> = (0..n).collect();
    loop {
        let mut mieux = false;
        for i in 0..n {
            for j in 0..i {
                if loin(i, a[j]) + loin(j, a[i]) < loin(i, a[i]) + loin(j, a[j]) - 1e-9 { a.swap(i, j); mieux = true; }
            }
        }
        if !mieux { break; }
    }
    r.push(n as f64);
    r.extend(a.iter().flat_map(|&i| place(i)));
    r.push(f64::from(g.distingue(h)));
    r.extend((0..g.n).map(|x| classes.iter().position(|c| c.contains(&x)).unwrap_or(0) as f64));
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn groupe(f: &[(usize, usize)]) -> Groupe {
        Groupe::neuf(&f.iter().map(|&(g, n)| Facteur::neuf(g, n).unwrap()).collect::<Vec<_>>()).unwrap()
    }

    #[test]
    fn ce_sont_des_groupes() {
        for f in [&[(0, 12)][..], &[(1, 4)], &[(1, 5)], &[(2, 3)], &[(2, 4)], &[(3, 4)], &[(4, 8)], &[(4, 12)], &[(0, 2), (0, 2)], &[(0, 2), (2, 3)]] {
            let g = groupe(f);
            for a in 0..g.n {
                assert_eq!((g.fois(a, 0), g.fois(0, a), g.fois(a, g.inverse(a))), (a, a, 0));
                for b in 0..g.n { for c in 0..g.n { assert_eq!(g.fois(g.fois(a, b), c), g.fois(a, g.fois(b, c)), "{f:?}"); } }
            }
        }
    }

    #[test]
    fn nombres_de_sous_groupes_connus() {
        for (f, n, distingues) in [
            (&[(2, 3)][..], 6, 3), (&[(1, 4)], 10, 6), (&[(4, 8)], 6, 6), (&[(3, 4)], 10, 3), (&[(2, 4)], 30, 4),
            (&[(0, 12)], 6, 6), (&[(0, 2), (0, 2)], 5, 5), (&[(0, 2), (0, 4)], 8, 8), (&[(3, 5)], 59, 2), (&[(1, 6)], 16, 7),
        ] {
            let g = groupe(f);
            let s = g.sous_groupes();
            assert_eq!(s.len(), n, "{f:?}");
            assert_eq!(s.iter().filter(|&&h| (0..g.n).all(|x| g.conjugue(h, x) == h)).count(), distingues, "{f:?}");
        }
    }

    #[test]
    fn types_reconnus() {
        let t = |f: &[(usize, usize)]| { let g = groupe(f); g.genre(if g.n == 64 { u64::MAX } else { (1 << g.n) - 1 }) };
        assert_eq!(t(&[(0, 1)]), [0., 1.]);
        assert_eq!(t(&[(0, 2), (0, 3)]), [0., 6.]);
        assert_eq!(t(&[(0, 2), (0, 2)]), [0., 2., 2.]);
        assert_eq!(t(&[(0, 4), (0, 6)]), [0., 2., 12.]);
        assert_eq!(t(&[(1, 2)]), [0., 2., 2.]);
        assert_eq!(t(&[(1, 3)]), [2., 3.]);
        assert_eq!(t(&[(1, 4)]), [1., 4.]);
        assert_eq!(t(&[(1, 6)]), [1., 6.]);
        assert_eq!(t(&[(0, 2), (2, 3)]), [1., 6.]);
        assert_eq!(t(&[(3, 4)]), [3., 4.]);
        assert_eq!(t(&[(2, 4)]), [2., 4.]);
        assert_eq!(t(&[(4, 8)]), [4., 8.]);
        assert_eq!(t(&[(3, 5)]), [3., 5.]);
        assert_eq!(t(&[(0, 2), (4, 8)]), [9., 16.]);
    }

    #[test]
    fn reponse_complete() {
        let r = analyse(&[1., 1., 4.]).unwrap();
        assert_eq!(r[0], 8.);
        // Le centre de D4 et son dérivé sont le même sous-groupe d'ordre 2.
        assert_eq!(r[65], r[66]);
        assert_eq!(r[67], 10.);
        // treillis de D4 : 15 inclusions immédiates
        assert_eq!(r[r.len() - 31], 15.);
        assert!(analyse(&[1., 2., 5.]).is_none() && analyse(&[2., 0., 9.]).is_none() && analyse(&[2., 0., 9., 0., 9.]).is_none());
    }

    #[test]
    fn generateurs_et_classes() {
        let g = groupe(&[(1, 4)]);
        // D4 = ⟨r, s⟩ ; {e, r²} = ⟨r²⟩ ; {e, r², s, r²s} = ⟨r², s⟩
        assert_eq!((g.generateurs(255), g.generateurs(0b101), g.generateurs(0b1110101 & 0b1010101)), (vec![1, 4], vec![2], vec![2, 4]));
        // Le centre de D4 donne quatre classes, sans distinction de côté ; ⟨s⟩ n'est pas distingué.
        assert_eq!(partage(&[1., 1., 4., 1., 2.]).unwrap(), [2., 1., 4., 0., 2., 1., 3., 4., 6., 5., 7.]);
        assert_eq!(partage(&[1., 1., 4., 1., 4.]).unwrap()[..3], [2., 0., 4.]);
        assert!(partage(&[1., 1., 4., 1., 8.]).is_none());
    }
    #[test]
    fn graphes_de_cayley() {
        for (q, n) in [(vec![1., 0., 12., 0.], 12), (vec![1., 1., 4., 0.], 8), (vec![1., 3., 4., 0.], 12), (vec![1., 2., 4., 0.], 24), (vec![2., 0., 2., 0., 2., 0.], 4)] {
            let r = cayley(&q).unwrap();
            let k = r[0] as usize;
            let p: Vec<P2> = r[1 + k..1 + k + 2 * n].chunks(2).map(|c| [c[0], c[1]]).collect();
            assert_eq!(r.len(), 2 + k + 2 * n);
            // Tous distincts, dans le disque de rayon 1,1.
            for i in 0..n { assert!(p[i][0].hypot(p[i][1]) < 1.1); for j in 0..i { assert!(ecart(p[i], p[j]) > 0.08, "{q:?} {i} {j}"); } }
        }
        // D4 : chaque réflexion se place en face de sa rotation, les quatre liens sont égaux.
        let r = cayley(&[1., 1., 4., 0., 1., 2.]).unwrap();
        for x in 0..4 { assert!((ecart([r[3 + 2 * x], r[4 + 2 * x]], [r[11 + 2 * x], r[12 + 2 * x]]) - 0.5).abs() < 1e-9); }
        assert_eq!((r[0], r[19], r[28]), (2., 4., 1.));
        assert!(cayley(&[1., 1., 4., 1.]).is_none());
    }
}
