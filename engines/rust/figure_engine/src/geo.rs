//! Points, boîtes et segments, en pixels.

pub type P = [f64; 2];

pub fn points(q: &[f64]) -> Vec<P> {
    q.chunks_exact(2).map(|c| [c[0], c[1]]).collect()
}
pub fn dist(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
/// Longueur d'un vecteur en pixels. En WebAssembly, `hypot` passe par un calcul logiciel bien plus lent, utile aux seuls nombres démesurés.
fn norme(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}
/// La même distance, pour le placement des étiquettes qui la demande des millions de fois.
pub fn dist_vite(a: P, b: P) -> f64 {
    norme(a[0] - b[0], a[1] - b[1])
}
pub fn moins(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1]]
}
pub fn plus(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1]]
}
pub fn fois(a: P, k: f64) -> P {
    [a[0] * k, a[1] * k]
}
pub fn scal(a: P, b: P) -> f64 {
    a[0] * b[0] + a[1] * b[1]
}
/// Vecteur de longueur 1, ou nul.
pub fn unite(a: P) -> P {
    let l = a[0].hypot(a[1]);
    if l < 1e-12 { [0.0, 0.0] } else { fois(a, 1.0 / l) }
}

/// Un rectangle droit : gauche, haut, droite, bas.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Boite {
    pub x0: f64,
    pub y0: f64,
    pub x1: f64,
    pub y1: f64,
}

impl Boite {
    pub fn centree(c: P, w: f64, h: f64) -> Self {
        Boite { x0: c[0] - w / 2.0, y0: c[1] - h / 2.0, x1: c[0] + w / 2.0, y1: c[1] + h / 2.0 }
    }
    pub fn aire(&self) -> f64 {
        (self.x1 - self.x0).max(0.0) * (self.y1 - self.y0).max(0.0)
    }
    pub fn commun(&self, o: &Boite) -> f64 {
        let w = self.x1.min(o.x1) - self.x0.max(o.x0);
        let h = self.y1.min(o.y1) - self.y0.max(o.y0);
        if w > 0.0 && h > 0.0 { w * h } else { 0.0 }
    }
    pub fn elargie(&self, m: f64) -> Self {
        Boite { x0: self.x0 - m, y0: self.y0 - m, x1: self.x1 + m, y1: self.y1 + m }
    }
    /// Longueur du segment [ab] à l'intérieur de la boîte (Liang–Barsky).
    pub fn dedans(&self, a: P, b: P) -> f64 {
        let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
        let (mut t0, mut t1) = (0.0_f64, 1.0_f64);
        for (p, q) in [(-dx, a[0] - self.x0), (dx, self.x1 - a[0]), (-dy, a[1] - self.y0), (dy, self.y1 - a[1])] {
            if p.abs() < 1e-12 {
                if q < 0.0 {
                    return 0.0;
                }
            } else if p < 0.0 {
                t0 = t0.max(q / p);
            } else {
                t1 = t1.min(q / p);
            }
        }
        if t1 > t0 { (t1 - t0) * norme(dx, dy) } else { 0.0 }
    }
    /// Distance d'un point à la boîte ; 0 s'il est dedans.
    pub fn ecart(&self, p: P) -> f64 {
        norme((self.x0 - p[0]).max(p[0] - self.x1).max(0.0), (self.y0 - p[1]).max(p[1] - self.y1).max(0.0))
    }
    /// De combien la boîte sort de `cadre` : gauche, haut, droite, bas.
    pub fn sort(&self, cadre: &Boite) -> [f64; 4] {
        [cadre.x0 - self.x0, cadre.y0 - self.y0, self.x1 - cadre.x1, self.y1 - cadre.y1].map(|v| v.max(0.0))
    }
}

/// Aire commune à deux rectangles penchés, chacun donné par ses coins dans l'ordre : l'un est rogné par les côtés de l'autre.
pub fn commun_penche(a: &[P; 4], b: &[P; 4]) -> f64 {
    let aire = |l: &[P]| 0.5 * (0..l.len()).map(|i| l[i][0] * l[(i + 1) % l.len()][1] - l[(i + 1) % l.len()][0] * l[i][1]).sum::<f64>();
    let (mut l, sens) = (a.to_vec(), aire(b).signum());
    for i in 0..4 {
        let (p, u) = (b[i], moins(b[(i + 1) % 4], b[i]));
        let cote = |q: P| sens * (u[0] * (q[1] - p[1]) - u[1] * (q[0] - p[0]));
        let mut r = Vec::with_capacity(l.len() + 1);
        for (k, &q) in l.iter().enumerate() {
            let s = l[(k + 1) % l.len()];
            let (x, y) = (cote(q), cote(s));
            if x >= 0.0 {
                r.push(q);
            }
            if (x > 0.0 && y < 0.0) || (x < 0.0 && y > 0.0) {
                r.push(plus(q, fois(moins(s, q), x / (x - y))));
            }
        }
        l = r;
    }
    aire(&l).abs()
}

/// Le point est-il dans le polygone (règle pair-impair) ?
pub fn dans(p: P, l: &[P]) -> bool {
    let mut r = false;
    for i in 0..l.len() {
        let (a, b) = (l[i], l[(i + 1) % l.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            r = !r;
        }
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn segment_dans_une_boite() {
        let b = Boite::centree([0.0, 0.0], 4.0, 2.0);
        assert!((b.dedans([-5.0, 0.0], [5.0, 0.0]) - 4.0).abs() < 1e-9);
        assert_eq!(b.dedans([-5.0, 3.0], [5.0, 3.0]), 0.0);
        assert!((b.dedans([0.0, 0.0], [1.0, 0.0]) - 1.0).abs() < 1e-9);
        assert_eq!(b.dedans([1.0, 0.0], [1.0, 0.0]), 0.0);
    }

    #[test]
    fn point_dans_un_polygone() {
        let c = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]];
        assert!(dans([1.0, 1.0], &c) && !dans([5.0, 1.0], &c));
    }

    #[test]
    fn aire_commune_de_rectangles_penches() {
        let carre = |x: f64, y: f64| [[x - 1.0, y - 1.0], [x + 1.0, y - 1.0], [x + 1.0, y + 1.0], [x - 1.0, y + 1.0]];
        let losange = |x: f64, y: f64| [[x, y - 1.0], [x + 1.0, y], [x, y + 1.0], [x - 1.0, y]];
        assert!((commun_penche(&carre(0.0, 0.0), &carre(1.0, 0.0)) - 2.0).abs() < 1e-9);
        assert!((commun_penche(&carre(0.0, 0.0), &losange(0.0, 0.0)) - 2.0).abs() < 1e-9);
        assert_eq!(commun_penche(&losange(0.0, 0.0), &losange(1.1, 1.1)), 0.0); // leurs boîtes droites se touchent presque, pas eux
        let mut envers = losange(0.5, 0.0);
        envers.reverse();
        assert!((commun_penche(&losange(0.0, 0.0), &envers) - commun_penche(&losange(0.0, 0.0), &losange(0.5, 0.0))).abs() < 1e-9);
    }

    #[test]
    fn distance_d_un_point_a_une_boite() {
        let b = Boite::centree([0.0, 0.0], 4.0, 2.0);
        assert_eq!((b.ecart([1.0, 0.5]), b.ecart([5.0, 0.0]), b.ecart([5.0, 5.0])), (0.0, 3.0, 5.0));
    }
}
