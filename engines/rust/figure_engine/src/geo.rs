//! Points, boîtes et segments, en pixels.

pub type P = [f64; 2];

pub fn points(q: &[f64]) -> Vec<P> {
    q.chunks_exact(2).map(|c| [c[0], c[1]]).collect()
}
pub fn dist(a: P, b: P) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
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
        if t1 > t0 { (t1 - t0) * dx.hypot(dy) } else { 0.0 }
    }
    /// De combien la boîte sort de `cadre` : gauche, haut, droite, bas.
    pub fn sort(&self, cadre: &Boite) -> [f64; 4] {
        [cadre.x0 - self.x0, cadre.y0 - self.y0, self.x1 - cadre.x1, self.y1 - cadre.y1].map(|v| v.max(0.0))
    }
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
}
