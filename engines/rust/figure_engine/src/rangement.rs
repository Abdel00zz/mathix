//! Un treillis (diagramme de Hasse) rangé par niveaux : l'ordre de chaque rangée limite les
//! croisements, garde côte à côte les éléments d'une même classe et raccourcit les traits.

struct Treillis<'a> {
    niveau: Vec<usize>,
    classe: &'a [f64],
    large: &'a [f64],
    aretes: Vec<(usize, usize)>,
    /// Écart entre voisins d'une rangée, et écart ordinaire.
    pas: Vec<f64>,
    commun: f64,
}
/// L'ordre de chaque rangée et son décalage, en demi-écarts.
#[derive(Clone)]
struct Pose { rangs: Vec<Vec<usize>>, decale: Vec<f64> }

impl Treillis<'_> {
    fn place(&self, p: &Pose) -> Vec<f64> {
        let mut x = vec![0.; self.niveau.len()];
        for (k, r) in p.rangs.iter().enumerate() {
            for (i, &s) in r.iter().enumerate() { x[s] = (i as f64 - (r.len() as f64 - 1.) / 2.) * self.pas[k] + p.decale[k] * self.commun / 2.; }
        }
        x
    }
    fn cout(&self, p: &Pose) -> f64 {
        let (x, n) = (self.place(p), &self.niveau);
        let mut c = p.decale.iter().map(|d| d.abs() * 0.8).sum::<f64>();
        for (i, &(a, b)) in self.aretes.iter().enumerate() {
            let e = (x[a] - x[b]).abs() / self.commun;
            c += e * 0.12 + e * e * 0.02;
            for &(p, q) in &self.aretes[..i] {
                if n[a] == n[p] && n[b] == n[q] && (x[a] - x[p]) * (x[b] - x[q]) < -1e-9 { c += 1.; }
            }
            // Un trait qui saute une rangée ne doit pas passer sur un élément.
            let (bas, haut) = if n[a] < n[b] { (a, b) } else { (b, a) };
            for (k, r) in p.rangs.iter().enumerate().take(n[haut]).skip(n[bas] + 1) {
                let ici = x[bas] + (x[haut] - x[bas]) * (k - n[bas]) as f64 / (n[haut] - n[bas]) as f64;
                c += r.iter().filter(|&&s| (x[s] - ici).abs() < self.large[s] / 2. + 0.05).count() as f64 * 6.;
            }
        }
        // Une classe de conjugaison ne se coupe pas en deux.
        for r in &p.rangs {
            for (i, &s) in r.iter().enumerate().filter(|z| self.classe[*z.1] >= 0.) {
                if let Some(j) = r[..i].iter().rposition(|&t| self.classe[t] == self.classe[s]) { c += 4. * (i - j - 1) as f64; }
            }
        }
        c
    }
}

/// La plus longue chaîne qui mène à chaque élément ; rien si les relations tournent en rond.
fn chaines(n: usize, a: &[f64]) -> Option<Vec<f64>> {
    let mut r = vec![0.; n];
    for _ in 0..=n {
        let mut bouge = false;
        for c in a.chunks(2) {
            let (a, b) = (c[0] as usize, c[1] as usize);
            if r[b] < r[a] + 1. { r[b] = r[a] + 1.; bouge = true; }
        }
        if !bouge { return Some(r); }
    }
    None
}

/// [n, m, niveaux… (−1 : à trouver), classes…, largeurs…, (a, b)…, a sous b] → abscisses…, niveaux….
pub fn range(q: &[f64]) -> Option<Vec<f64>> {
    let &[n, m, ref r @ ..] = q else { return None };
    if !(1. ..=80.).contains(&n) || !(0. ..=600.).contains(&m) || n.fract() != 0. || m.fract() != 0. { return None; }
    let (n, m) = (n as usize, m as usize);
    if r.len() != 3 * n + 2 * m || r.iter().any(|x| !x.is_finite()) { return None; }
    if r[3 * n..].iter().any(|&x| !(x >= 0. && x < n as f64)) { return None; }
    let hauteurs = if r[0] < 0. { chaines(n, &r[3 * n..])? } else { r[..n].to_vec() };
    if hauteurs.iter().any(|x| !(0. ..=80.).contains(x)) { return None; }
    let niveau: Vec<usize> = hauteurs.iter().map(|&x| x as usize).collect();
    let mut rangs = vec![Vec::new(); niveau.iter().max()? + 1];
    for s in 0..n { rangs[niveau[s]].push(s); }
    let large = &r[2 * n..3 * n];
    let plus = |i: &[usize]| i.iter().map(|&s| large[s]).fold(0.9, f64::max) + 0.12;
    let commun = plus(&(0..n).collect::<Vec<_>>());
    let t = Treillis {
        classe: &r[n..2 * n], large, commun,
        aretes: r[3 * n..].chunks(2).map(|c| (c[0] as usize, c[1] as usize)).collect(),
        // Une rangée de quatre éléments ou plus se serre à la largeur de ses propres noms.
        pas: rangs.iter().map(|r| if r.len() < 4 { commun } else { plus(r) }).collect(),
        niveau,
    };
    let mut p = Pose { decale: vec![0.; rangs.len()], rangs };
    let mut meilleur = (t.cout(&p), p.clone());
    // Barycentres dans les deux sens, puis échanges deux à deux et décalages tant qu'ils améliorent le dessin.
    for tour in 0..8 {
        let nb = p.rangs.len();
        for k in 0..nb {
            let (k, x) = (if tour % 2 == 0 { k } else { nb - 1 - k }, t.place(&p));
            let centre = |s: usize| {
                let v: Vec<f64> = t.aretes.iter().filter_map(|&(a, b)| if a == s { Some(x[b]) } else if b == s { Some(x[a]) } else { None }).collect();
                if v.is_empty() { x[s] } else { v.iter().sum::<f64>() / v.len() as f64 }
            };
            let mut r: Vec<(f64, usize)> = p.rangs[k].iter().map(|&s| (centre(s), s)).collect();
            r.sort_by(|a, b| a.0.total_cmp(&b.0));
            p.rangs[k] = r.into_iter().map(|z| z.1).collect();
        }
        let mut c = t.cout(&p);
        for _ in 0..12 {
            let avant = c;
            for k in 0..nb {
                for i in 0..p.rangs[k].len() {
                    for j in 0..i {
                        p.rangs[k].swap(i, j);
                        let d = t.cout(&p);
                        if d < c - 1e-9 { c = d } else { p.rangs[k].swap(i, j); }
                    }
                }
                if p.rangs[k].len() < 4 {
                    for e in [-4., -3., -2., -1., 0., 1., 2., 3., 4.] {
                        let d0 = std::mem::replace(&mut p.decale[k], e);
                        let d = t.cout(&p);
                        if d < c - 1e-9 { c = d } else { p.decale[k] = d0; }
                    }
                }
            }
            if c > avant - 1e-9 || n > 40 { break; }
        }
        if c < meilleur.0 - 1e-9 { meilleur = (c, p.clone()); }
    }
    let mut x = t.place(&meilleur.1);
    x.extend(hauteurs);
    Some(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn un_treillis_sans_croisement() {
        // Deux rangées de trois, reliées à l'envers : le rangement les démêle.
        let q = [6., 3., 0., 0., 0., 1., 1., 1., -1., -1., -1., -1., -1., -1., 1., 1., 1., 1., 1., 1., 0., 5., 1., 4., 2., 3.];
        let x = range(&q).unwrap();
        for (a, b) in [(0, 5), (1, 4), (2, 3)] { assert_eq!(x[a], x[b]); }
    }
    #[test]
    fn une_classe_reste_groupee() {
        // Quatre éléments entre un haut et un bas ; 1 et 3 sont conjugués.
        let q = [6., 8., 0., 1., 1., 1., 1., 2., -1., 7., 8., 7., 9., -1., 1., 1., 1., 1., 1., 1.,
                 0., 1., 0., 2., 0., 3., 0., 4., 1., 5., 2., 5., 3., 5., 4., 5.];
        let x = range(&q).unwrap();
        assert!(((x[1] - x[3]).abs() - 1.12).abs() < 1e-12);
    }
    #[test]
    fn demandes_refusees() {
        assert!(range(&[]).is_none() && range(&[1., 0., 0.]).is_none() && range(&[1., 1., 0., 0., 1., 0., 4.]).is_none());
        assert_eq!(range(&[1., 0., 0., -1., 1.]), Some(vec![0., 0.]));
        // Niveaux trouvés seuls ; une boucle est refusée.
        let q = |c: [f64; 6]| [vec![3., 3., -1., -1., -1., -1., -1., -1., 1., 1., 1.], c.to_vec()].concat();
        assert_eq!(range(&q([0., 1., 1., 2., 0., 2.])).unwrap()[3..], [0., 1., 2.]);
        assert!(range(&q([0., 1., 1., 2., 2., 0.])).is_none());
    }
    #[test]
    fn un_trait_contourne_un_element() {
        // 0 sous 1 et 2 ; 3 au-dessus de 1 ; 4 au-dessus de tout. Le trait 2–4 évite 3.
        let q = [5., 5., 0., 1., 1., 2., 3., -1., -1., -1., -1., -1., 1., 1., 1., 1., 1.,
                 0., 1., 0., 2., 1., 3., 3., 4., 2., 4.];
        let x = range(&q).unwrap();
        assert!((x[3] - (x[2] + x[4]) / 2.).abs() > 0.5, "{x:?}");
    }
}
