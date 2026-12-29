//! Lignes de niveau f(x, y) = c : chaque ligne est suivie d'un bout à l'autre, ses points sont
//! posés exactement sur la courbe, puis elle devient une courbe de Bézier lisse.
//!
//! Demande : `nx, ny, x0, x1, y0, y1`, huit nombres pour la vue (l'écran en pixels vaut
//! `(a·x + c·y + e·z + tx, b·x + d·y + f·z + ty)`, dans l'ordre `a, b, c, d, e, f, tx, ty`),
//! le nombre de niveaux, les niveaux, puis le programme de f.
//! Réponse, pour chaque ligne : rang du niveau, 1 si elle se referme, nombre d'arcs, départ, arcs.

use crate::courbes;
use crate::programme::{PILE, calcule};
use crate::surface::{Lecteur, niveau};

/// Au-delà de ce saut entre deux points voisins, la ligne traverse une coupure de f, pas un niveau.
const ECART: f64 = 1e-6;

pub fn trace(q: &[f64]) -> Option<Vec<f64>> {
    let mut q = Lecteur(q);
    let (nx, ny) = (q.n(240)?, q.n(240)?);
    let [x0, x1, y0, y1] = q.liste()?;
    let [a, b, c, d, e, f, tx, ty] = q.liste()?;
    if nx < 4 || ny < 4 || x0 == x1 || y0 == y1 { return None; }
    let n = q.n(64)?;
    let niveaux = (0..n).map(|_| q.x()).collect::<Option<Vec<_>>>()?;
    let ops = q.programme(2)?;
    let en = |u: f64, v: f64| [x0 + (x1 - x0) * u, y0 + (y1 - y0) * v];
    let valeur = |u: f64, v: f64| calcule(&ops, &en(u, v), &mut [0.; PILE]);
    let echelle = {
        let (mut bas, mut haut) = (f64::INFINITY, f64::NEG_INFINITY);
        for i in 0..=12 { for j in 0..=12 { if let Some(z) = valeur(i as f64 / 12., j as f64 / 12.) { bas = bas.min(z); haut = haut.max(z); } } }
        if haut > bas { haut - bas } else { 1. }
    };
    let mut r = Vec::new();
    for (rang, &z) in niveaux.iter().enumerate() {
        for l in niveau(nx, ny, &|u, v| valeur(u, v).map(|w| w - z)) {
            // Un pôle change de signe sans passer par zéro : la ligne trouvée n'en est pas une.
            let sur = |p: &[f64; 2]| valeur(p[0], p[1]).is_some_and(|w| (w - z).abs() < ECART * echelle.max(z.abs()).max(1.));
            for m in l.split(|p| !sur(p)) {
                if m.len() < 2 { continue; }
                let px: Vec<[f64; 2]> = m.iter().map(|p| { let [x, y] = en(p[0], p[1]); [a * x + c * y + e * z + tx, b * x + d * y + f * z + ty] }).collect();
                let k = courbes::lisse(&px, 0.12, 24.);
                let ferme = m.len() == l.len() && l.len() > 3 && l[0] == l[l.len() - 1];
                let (depart, arcs) = if k.arcs.is_empty() { (px[0], px.windows(2).map(|w| [w[0], w[1], w[1]]).collect()) } else { (k.depart, k.arcs) };
                r.extend([rang as f64, ferme as u8 as f64, arcs.len() as f64, depart[0], depart[1]]);
                r.extend(arcs.iter().flatten().flatten());
            }
        }
    }
    Some(r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn demande(niveaux: &[f64], code: &[f64]) -> Vec<f64> {
        let mut q = vec![40., 40., -2., 2., -2., 2., 50., 0., 0., -50., 0., 0., 0., 0., niveaux.len() as f64];
        q.extend_from_slice(niveaux);
        q.push(code.len() as f64);
        q.extend_from_slice(code);
        q
    }
    /// (rang, ferme, points des bouts d'arc)
    fn lignes(mut r: &[f64]) -> Vec<(usize, bool, Vec<[f64; 2]>)> {
        let mut l = Vec::new();
        while let [rang, ferme, n, x, y, reste @ ..] = r {
            let k = *n as usize * 6;
            let mut p = vec![[*x, *y]];
            p.extend(reste[..k].chunks(6).map(|c| [c[4], c[5]]));
            l.push((*rang as usize, *ferme == 1., p));
            r = &reste[k..];
        }
        l
    }

    #[test]
    fn deux_cercles_exacts() {
        // x² + y² = 1 et = 2,25
        let r = lignes(&trace(&demande(&[1., 2.25], &[1., 0., 2., 6., 20., 0., 2., 6., 2.])).unwrap());
        assert_eq!(r.len(), 2);
        for (rang, ferme, p) in r {
            assert!(ferme);
            let rayon = [50., 75.][rang];
            for [x, y] in p { assert!((x.hypot(y) - rayon).abs() < 0.15, "{x} {y}"); }
        }
    }

    #[test]
    fn une_selle_donne_deux_branches_par_niveau() {
        // x·y = 1 : deux branches ouvertes
        let r = lignes(&trace(&demande(&[1.], &[1., 20., 4.])).unwrap());
        assert_eq!(r.len(), 2);
        assert!(r.iter().all(|l| !l.1));
    }

    #[test]
    fn un_pole_n_est_pas_un_niveau() {
        // 1/x change de signe en 0 sans s'annuler
        assert!(trace(&demande(&[0.], &[0., 1., 1., 5.])).unwrap().is_empty());
    }

    #[test]
    fn demandes_refusees() {
        assert!(trace(&[]).is_none());
        assert!(trace(&demande(&[1.], &[1., 2.])).is_none());
        assert!(trace(&demande(&[f64::NAN], &[1.])).is_none());
    }
}
