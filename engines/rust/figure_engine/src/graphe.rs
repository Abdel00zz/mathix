//! Évalue y = f(x), projette et ajuste ses Bézier en un appel. Le trajet
//! rapide ne s'applique qu'aux courbes assez échantillonnées. Une réponse
//! vide rend la main au tracé adaptatif, notamment au voisinage des pôles.
use crate::{courbes, geo::P, programme::{PILE, calcule, lire}};

// Mêmes seuils qu'echantillons.js, en pixels à l'échelle de travail 1,5.
// On compare les carrés afin de ne pas calculer deux racines par point.
fn a_affiner(points: &[P], [x,y]: P) -> bool {
    let Some(&[u,v]) = points.last() else { return false };
    if (x-u).powi(2)+(y-v).powi(2) > (24_f64/1.5).powi(2) { return true; }
    if points.len() < 2 { return false; }
    let [a,b] = points[points.len()-2];
    let corde = (x-a).powi(2)+(y-b).powi(2);
    corde < 1e-18 || ((x-a)*(v-b)-(y-b)*(u-a)).powi(2) > (0.35_f64/1.5).powi(2)*corde
}

/// [n, début, fin, pixels/cm, six coefficients de la transformation, opérations...]
/// → départ et triplets de contrôle en pixels, comme l'opération 2.
pub fn trace(q: &[f64]) -> Option<Vec<f64>> {
    let &[n, a, b, k, xx, yx, xy, yy, tx, ty, ref code @ ..] = q else { return None };
    if code.len() > 128 || !q.iter().all(|v| v.is_finite())
        || !(20.0..=4000.0).contains(&n) || n.fract() != 0.0 || k <= 0. || a == b {
        return None;
    }
    let ops = lire(code, 1)?;
    let mut points = Vec::with_capacity(n as usize);
    let mut pile = [0.; PILE];
    for i in 0..n as usize {
        let x = a + (b-a) * i as f64 / (n-1.);
        let x = if x.abs() < 1e-12 { 0. } else { x };
        let y = calcule(&ops, &[x], &mut pile)?;
        let h = yx*x + yy*y + ty;
        let p = [(xx*x + xy*y + tx)*k, h*k];
        if h.abs() >= 1e5 || !p.iter().all(|v| v.abs() <= 1e9) || a_affiner(&points, p) {
            return None;
        }
        points.push(p);
    }
    let c = courbes::lisse(&points, 0.12, 24.);
    Some(courbes::en_nombres(&c))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn courbe(programme: &[f64]) -> Option<Vec<f64>> {
        let mut q = vec![121.,-2.,2.,40.,1.,0.,0.,1.,0.,0.];
        q.extend_from_slice(programme);
        trace(&q)
    }

    #[test]
    fn parabole() {
        let c = courbe(&[1.,0.,2.,6.,0.,2.,3.]).unwrap();
        assert_eq!(c.len() % 6, 2);
        assert_eq!(&c[..2], &[-80.,80.]);
        assert_eq!(&c[c.len()-2..], &[80.,80.]);
    }

    #[test]
    fn renvoie_les_coupures_au_trace_adaptatif() {
        assert!(courbe(&[0.,1.,1.,5.]).is_none()); // 1/x
        assert!(courbe(&[1.,9.]).is_none()); // racine en dehors de son domaine
        assert!(courbe(&[1.,8.]).is_none()); // pointe de |x|
        assert!(courbe(&[1.,0.,50.,4.]).is_none()); // segments trop longs
    }

    #[test]
    fn programmes_invalides() {
        for code in [&[][..], &[1.,2.], &[1.,0.], &[1.,1.], &[1.,0.5], &[0.,f64::NAN], &[1.; 33], &[1.; 129]] {
            assert!(courbe(code).is_none());
        }
    }
}
