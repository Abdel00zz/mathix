//! Calcul numérique contrôlé : chaque méthode mesure son erreur et ajuste son pas.
/// Intégrale adaptative de Gauss et Kronrod (7 et 15 points) : valeur et erreur estimée.
/// Les bornes peuvent être infinies. `None` si l'intégrale ne se stabilise pas.
pub fn integrale(f: &mut dyn FnMut(f64) -> f64, a: f64, b: f64, tol: f64) -> Option<(f64, f64)> {
    if a == b { return Some((0.0, 0.0)); }
    if a > b { return integrale(f, b, a, tol).map(|(v, e)| (-v, e)); }
    if a.is_infinite() || b.is_infinite() {
        // x = t/(1 − t²), ou une demi-droite ramenée à [0, 1[.
        return if a.is_infinite() && b.is_infinite() { integrale(&mut |t| { let d = 1.0 - t * t; let v = f(t / d); if v == 0.0 { 0.0 } else { v * (1.0 + t * t) / (d * d) } }, -1.0, 1.0, tol) }
        else if b.is_infinite() { integrale(&mut |t| { let d = 1.0 - t; let v = f(a + t / d); if v == 0.0 { 0.0 } else { v / (d * d) } }, 0.0, 1.0, tol) } else { integrale(&mut |t| { let d = 1.0 - t; let v = f(b - t / d); if v == 0.0 { 0.0 } else { v / (d * d) } }, 0.0, 1.0, tol) };
    }
    const X: [f64; 8] = [0.991_455_371_120_812_6, 0.949_107_912_342_758_5, 0.864_864_423_359_769_1, 0.741_531_185_599_394_4, 0.586_087_235_467_691_1, 0.405_845_151_377_397_2, 0.207_784_955_007_898_47, 0.0];
    const K: [f64; 8] = [0.022_935_322_010_529_224, 0.063_092_092_629_978_55, 0.104_790_010_322_250_18, 0.140_653_259_715_525_92, 0.169_004_726_639_267_9, 0.190_350_578_064_785_4, 0.204_432_940_075_298_9, 0.209_482_141_084_727_83];
    const G: [f64; 4] = [0.129_484_966_168_869_7, 0.279_705_391_489_276_64, 0.381_830_050_505_118_94, 0.417_959_183_673_469_4];
    let mut morceau = |a: f64, b: f64| -> (f64, f64) {
        let (c, h) = ((a + b) / 2.0, (b - a) / 2.0); let (mut k, mut g) = (0.0, 0.0);
        for i in 0..8 { let s = if i == 7 { f(c) } else { f(c - h * X[i]) + f(c + h * X[i]) }; k += K[i] * s; if i % 2 == 1 { g += G[i / 2] * s; } }
        (k * h, ((k - g) * h).abs())
    };
    let mut l = vec![]; let n = 4; for i in 0..n { let (x, y) = (a + (b - a) * f64::from(i) / f64::from(n), a + (b - a) * f64::from(i + 1) / f64::from(n)); let (v, e) = morceau(x, y); l.push((x, y, v, e)); }
    for _ in 0..3000 {
        let (s, e) = l.iter().fold((0.0, 0.0), |(s, e), x| (s + x.2, e + x.3)); if !s.is_finite() { return None; }
        if e <= tol * (1.0 + s.abs()) { return Some((s, e.max(1e-15 * s.abs()))); }
        let i = (0..l.len()).max_by(|i, j| l[*i].3.total_cmp(&l[*j].3))?; let (x, y, ..) = l.swap_remove(i); let m = (x + y) / 2.0;
        if m <= x || m >= y { return if e <= 1e-6 * (1.0 + s.abs()) { Some((s, e)) } else { None }; }
        for (x, y) in [(x, m), (m, y)] { let (v, e) = morceau(x, y); l.push((x, y, v, e)); }
    }
    let (s, e) = l.iter().fold((0.0, 0.0), |(s, e), x| (s + x.2, e + x.3)); (e <= 1e-5 * (1.0 + s.abs())).then_some((s, e))
}
/// Racine encadrée, méthode de Brent.
pub fn brent(f: &mut dyn FnMut(f64) -> f64, a: f64, b: f64) -> Option<f64> {
    let (mut a, mut b) = (a, b); let (mut fa, mut fb) = (f(a), f(b));
    if fa == 0.0 { return Some(a); } if fb == 0.0 { return Some(b); } if !(fa * fb < 0.0) { return None; }
    let (mut c, mut fc, mut d, mut e) = (a, fa, b - a, b - a);
    for _ in 0..200 {
        if fb * fc > 0.0 { c = a; fc = fa; d = b - a; e = d; }
        if fc.abs() < fb.abs() { a = b; b = c; c = a; fa = fb; fb = fc; fc = fa; }
        let t = 2.0 * f64::EPSILON * b.abs() + 1e-300; let m = (c - b) / 2.0; if m.abs() <= t || fb == 0.0 { return Some(b); }
        if e.abs() < t || fa.abs() <= fb.abs() { d = m; e = m; } else {
            let s = fb / fa; let (mut p, mut q); if a == c { p = 2.0 * m * s; q = 1.0 - s; } else { let (r, u) = (fb / fc, fa / fc); p = s * (2.0 * m * u * (u - r) - (b - a) * (r - 1.0)); q = (u - 1.0) * (r - 1.0) * (s - 1.0); }
            if p > 0.0 { q = -q; } else { p = -p; }
            if 2.0 * p < (3.0 * m * q - (t * q).abs()).min((e * q).abs()) { e = d; d = p / q; } else { d = m; e = m; }
        }
        a = b; fa = fb; b += if d.abs() > t { d } else { t.copysign(m) }; fb = f(b); if fb.is_nan() { return None; }
    }
    Some(b)
}
/// Toutes les racines vues sur [a, b], y compris celles où la courbe touche l'axe sans le traverser.
pub fn zeros(f: &mut dyn FnMut(f64) -> f64, a: f64, b: f64, n: usize) -> Vec<f64> {
    let mut r: Vec<f64> = vec![]; let h = (b - a) / n as f64; let y: Vec<f64> = (0..=n).map(|i| f(a + h * i as f64)).collect();
    let m = y.iter().filter(|v| v.is_finite()).map(|v| v.abs()).fold(0.0, f64::max).min(1e6);
    let mut ajoute = |x: f64| if !r.iter().any(|z| (z - x).abs() < 1e-7 * (1.0 + x.abs())) { r.push(x) };
    for i in 0..=n {
        let x = a + h * i as f64; if y[i] == 0.0 { ajoute(x); continue; } if i == n { break; }
        if y[i] * y[i + 1] < 0.0 { if let Some(z) = brent(f, x, x + h) { let v = f(z).abs(); if v < 1e-6 * (1.0 + m) && v <= y[i].abs().max(y[i + 1].abs()) { ajoute(z); } } }
        else if i > 0 && y[i].abs() < y[i - 1].abs() && y[i].abs() < y[i + 1].abs() && y[i - 1] * y[i] > 0.0 {
            let (mut p, mut q) = (x - h, x + h); for _ in 0..90 { let (u, v) = (p + (q - p) * 0.382, q - (q - p) * 0.382); if f(u).abs() < f(v).abs() { q = v; } else { p = u; } }
            let z = (p + q) / 2.0; if f(z).abs() < 1e-11 * (1.0 + y[i].abs()) { ajoute(z); }
        }
    }
    r.sort_by(f64::total_cmp); r
}

/// Ce qu'une simulation surveille : elle s'arrête, ou repart d'un nouvel état, quand g s'annule en changeant de signe.
pub struct Trajet { pub t: Vec<f64>, pub y: Vec<Vec<f64>>, pub pas: usize, pub refus: usize }
/// Équations différentielles : Dormand et Prince d'ordre 5(4), pas ajusté à l'erreur, valeurs rendues aux instants `sorties`.
/// `passe` reçoit chaque pas accepté (t, y, fonction d'interpolation) ; s'il rend un instant, l'intégration s'y arrête.
pub struct Dopri<'a> { pub f: &'a mut dyn FnMut(f64, &[f64], &mut [f64]), pub tol: f64, pub pas: f64, pub faits: usize, pub refus: usize }
pub struct Pas { pub t: f64, pub h: f64, r: [Vec<f64>; 5] }
impl Pas { pub fn a(&self, t: f64) -> Vec<f64> { let s = if self.h == 0.0 { 0.0 } else { (t - self.t) / self.h }; let u = 1.0 - s; (0..self.r[0].len()).map(|i| self.r[0][i] + s * (self.r[1][i] + u * (self.r[2][i] + s * (self.r[3][i] + u * self.r[4][i])))).collect() } }
impl<'a> Dopri<'a> {
    pub fn new(f: &'a mut dyn FnMut(f64, &[f64], &mut [f64]), tol: f64) -> Dopri<'a> { Dopri { f, tol, pas: 0.0, faits: 0, refus: 0 } }
    /// Avance d'un pas accepté, sans dépasser `fin`.
    pub fn avance(&mut self, t: f64, y: &[f64], fin: f64) -> Option<(f64, Vec<f64>, Pas)> {
        const C: [f64; 7] = [0.0, 0.2, 0.3, 0.8, 8.0 / 9.0, 1.0, 1.0];
        const A: [[f64; 6]; 7] = [[0.0; 6], [0.2, 0.0, 0.0, 0.0, 0.0, 0.0], [3.0 / 40.0, 9.0 / 40.0, 0.0, 0.0, 0.0, 0.0], [44.0 / 45.0, -56.0 / 15.0, 32.0 / 9.0, 0.0, 0.0, 0.0], [19372.0 / 6561.0, -25360.0 / 2187.0, 64448.0 / 6561.0, -212.0 / 729.0, 0.0, 0.0], [9017.0 / 3168.0, -355.0 / 33.0, 46732.0 / 5247.0, 49.0 / 176.0, -5103.0 / 18656.0, 0.0], [35.0 / 384.0, 0.0, 500.0 / 1113.0, 125.0 / 192.0, -2187.0 / 6784.0, 11.0 / 84.0]];
        const E: [f64; 7] = [71.0 / 57600.0, 0.0, -71.0 / 16695.0, 71.0 / 1920.0, -17253.0 / 339_200.0, 22.0 / 525.0, -1.0 / 40.0];
        const D: [f64; 7] = [-12_715_105_075.0 / 11_282_082_432.0, 0.0, 87_487_479_700.0 / 32_700_410_799.0, -10_690_763_975.0 / 1_880_347_072.0, 701_980_252_875.0 / 199_316_789_632.0, -1_453_857_185.0 / 822_651_844.0, 69_997_945.0 / 29_380_423.0];
        let n = y.len(); let sens = (fin - t).signum(); if fin == t { return None; }
        let mut k = vec![vec![0.0; n]; 7]; (self.f)(t, y, &mut k[0]);
        if self.pas == 0.0 { let (a, b) = (y.iter().map(|v| v.abs()).fold(0.0, f64::max), k[0].iter().map(|v| v.abs()).fold(0.0, f64::max)); self.pas = if b > 1e-10 { 0.01 * a.max(0.1) / b } else { 1e-3 }.min((fin - t).abs() / 10.0); }
        loop {
            let reste = (fin - t).abs(); let h = sens * if self.pas >= reste * 0.999 { reste } else { self.pas }; if t + h == t { return None; }
            let mut z = vec![0.0; n];
            for s in 1..7 { for i in 0..n { z[i] = y[i] + h * (0..s).map(|j| A[s][j] * k[j][i]).sum::<f64>(); } let (_, d) = k.split_at_mut(s); (self.f)(t + C[s] * h, &z, &mut d[0]); }
            let e = ((0..n).map(|i| { let e = h * (0..7).map(|j| E[j] * k[j][i]).sum::<f64>(); let s = self.tol * (1.0 + y[i].abs().max(z[i].abs())); (e / s) * (e / s) }).sum::<f64>() / n.max(1) as f64).sqrt();
            let g = if e.is_nan() { 0.1 } else { (0.9 * e.max(1e-10).powf(-0.2)).clamp(0.2, 5.0) };
            if e <= 1.0 {
                self.faits += 1; if h.abs() >= self.pas * 0.999 || g < 1.0 { self.pas = h.abs() * g; }
                let d: Vec<f64> = (0..n).map(|i| z[i] - y[i]).collect(); let b: Vec<f64> = (0..n).map(|i| h * k[0][i] - d[i]).collect();
                let c = (0..n).map(|i| d[i] - h * k[6][i] - b[i]).collect(); let q = (0..n).map(|i| h * (0..7).map(|j| D[j] * k[j][i]).sum::<f64>()).collect();
                let t1 = if h.abs() == reste { fin } else { t + h };
                return Some((t1, z, Pas { t, h, r: [y.to_vec(), d, b, c, q] }));
            }
            self.refus += 1; self.pas = h.abs() * g.min(0.9); if self.pas < 1e-14 * (1.0 + t.abs()) || self.refus > 200_000 { return None; }
        }
    }
    /// Valeurs aux instants demandés, croissants ou décroissants à partir de t0.
    pub fn suit(&mut self, t0: f64, y0: &[f64], sorties: &[f64]) -> Trajet {
        let mut r = Trajet { t: vec![], y: vec![], pas: 0, refus: 0 }; let Some(fin) = sorties.last().copied() else { return r };
        let (mut t, mut y, mut i, sens) = (t0, y0.to_vec(), 0, if fin < t0 { -1.0 } else { 1.0 });
        while i < sorties.len() && sorties[i] == t0 { r.t.push(t0); r.y.push(y.clone()); i += 1; }
        while i < sorties.len() && self.faits < 500_000 {
            let Some((t1, z, p)) = self.avance(t, &y, fin) else { break };
            while i < sorties.len() && (t1 - sorties[i]) * sens >= 0.0 { r.t.push(sorties[i]); r.y.push(if sorties[i] == t1 { z.clone() } else { p.a(sorties[i]) }); i += 1; }
            t = t1; y = z; if y.iter().any(|v| !v.is_finite() || v.abs() > 1e150) { break; }
        }
        r.pas = self.faits; r.refus = self.refus; r
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::PI;
    #[test]
    fn integrales() {
        let v = |f: fn(f64) -> f64, a: f64, b: f64, r: f64| { let (x, e) = integrale(&mut |x| f(x), a, b, 1e-11).unwrap(); assert!((x - r).abs() < 1e-8, "{x} au lieu de {r}, erreur annoncée {e}"); };
        v(|x| x.sin(), 0.0, PI, 2.0); v(|x| (-x * x).exp(), f64::NEG_INFINITY, f64::INFINITY, PI.sqrt()); v(|x| 1.0 / x.sqrt(), 0.0, 1.0, 2.0); v(|x| 1.0 / (1.0 + x * x), 0.0, f64::INFINITY, PI / 2.0); v(|x| (50.0 * x).cos(), 0.0, 1.0, 50f64.sin() / 50.0);
        assert!(integrale(&mut |x| 1.0 / x, 0.0, 1.0, 1e-10).is_none());
    }
    #[test]
    fn racines_reelles() { let z = zeros(&mut |x| (x - 1.0) * (x - 1.0) * (x + 2.0), -5.0, 5.0, 400); assert!(z.len() == 2 && (z[0] + 2.0).abs() < 1e-12 && (z[1] - 1.0).abs() < 1e-5, "{z:?}"); assert_eq!(zeros(&mut |x: f64| 1.0 / x, -1.0, 1.03, 100).len(), 0); }
    #[test]
    fn oscillateur() {
        // y″ = −y pendant cent tours : l'énergie ne bouge pas, et le pas s'adapte.
        let mut f = |_: f64, y: &[f64], d: &mut [f64]| { d[0] = y[1]; d[1] = -y[0]; }; let mut s = Dopri::new(&mut f, 1e-10);
        let r = s.suit(0.0, &[1.0, 0.0], &[0.5, 1.0, 200.0 * PI]); assert!((r.y[0][0] - 0.5f64.cos()).abs() < 1e-9 && (r.y[2][0] - 1.0).abs() < 1e-5, "{:?}", r.y); println!("{} pas, {} refusés, écart {:e}", r.pas, r.refus, r.y[2][0] - 1.0);
    }
}
