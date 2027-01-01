//! Allures d'un mouvement (`rate_func`), avec les formules de Manim : temps écoulé (0 à 1) vers part parcourue.
use std::f64::consts::PI;
use std::rc::Rc;

#[derive(Clone)]
pub enum Allure {
    F(fn(f64) -> f64),
    /// `squish_rate_func(f, a, b)` : tout se passe entre a et b.
    Serre(Rc<Allure>, f64, f64),
    /// `not_quite_there(f, p)`.
    Part(Rc<Allure>, f64),
    /// Fonction écrite par l'auteur, relevée une fois pour toutes : la pose reste une fonction du temps.
    Releve(Rc<Vec<f64>>),
}

impl Allure {
    pub fn a(&self, t: f64) -> f64 {
        let t = t.clamp(0.0, 1.0);
        match self {
            Allure::F(f) => f(t),
            Allure::Serre(f, a, b) => if a == b { *a } else { f.a((t - a) / (b - a)) },
            Allure::Part(f, p) => p * f.a(t),
            Allure::Releve(v) => {
                let x = t * (v.len() - 1) as f64;
                let i = (x as usize).min(v.len() - 2);
                v[i] + (v[i + 1] - v[i]) * (x - i as f64)
            }
        }
    }
}

pub fn lineaire(t: f64) -> f64 { t }
pub fn sigmoide(x: f64) -> f64 { 1.0 / (1.0 + (-x).exp()) }
pub fn douce(t: f64) -> f64 {
    let e = sigmoide(-5.0);
    ((sigmoide(10.0 * (t - 0.5)) - e) / (1.0 - 2.0 * e)).clamp(0.0, 1.0)
}
pub fn double(t: f64) -> f64 { if t < 0.5 { 0.5 * douce(2.0 * t) } else { 0.5 * (1.0 + douce(2.0 * t - 1.0)) } }
pub fn aller_retour(t: f64) -> f64 { douce(if t < 0.5 { 2.0 * t } else { 2.0 * (1.0 - t) }) }
fn avec_pause(t: f64) -> f64 {
    let p = 1.0 / 3.0;
    let a = 2.0 / (1.0 - p);
    if t < 0.5 - p / 2.0 { douce(a * t) } else if t < 0.5 + p / 2.0 { 1.0 } else { douce(a - a * t) }
}
fn elan(t: f64) -> f64 {
    let (m, f) = (1.0 - t, -0.5);
    15.0 * t.powi(2) * m.powi(4) * f + 20.0 * t.powi(3) * m.powi(3) * f + 15.0 * t.powi(4) * m.powi(2) + 6.0 * t.powi(5) * m + t.powi(6)
}
fn oscille(t: f64) -> f64 { aller_retour(t) * (2.0 * PI * t).sin() }
fn rebond(t: f64) -> f64 {
    let (n, d) = (7.5625, 2.75);
    if t < 1.0 / d { n * t * t }
    else if t < 2.0 / d { let t = t - 1.5 / d; n * t * t + 0.75 }
    else if t < 2.5 / d { let t = t - 2.25 / d; n * t * t + 0.9375 }
    else { let t = t - 2.625 / d; n * t * t + 0.984375 }
}
const C1: f64 = 1.70158;
fn elastique_in(t: f64) -> f64 { if t <= 0.0 || t >= 1.0 { t } else { -(2f64.powf(10.0 * t - 10.0)) * ((t * 10.0 - 10.75) * 2.0 * PI / 3.0).sin() } }
fn expo_in(t: f64) -> f64 { if t <= 0.0 { 0.0 } else { 2f64.powf(10.0 * t - 10.0) } }

macro_rules! aisance {
    ($nom:ident, $in:expr) => {
        mod $nom {
            #[allow(unused_imports)]
            use super::*;
            pub fn entre(t: f64) -> f64 { let f: fn(f64) -> f64 = $in; f(t) }
            pub fn sort(t: f64) -> f64 { 1.0 - entre(1.0 - t) }
            pub fn deux(t: f64) -> f64 { if t < 0.5 { entre(2.0 * t) / 2.0 } else { 1.0 - entre(2.0 - 2.0 * t) / 2.0 } }
        }
    };
}
aisance!(sinus, |t| 1.0 - (t * PI / 2.0).cos());
aisance!(quad, |t| t * t);
aisance!(cubique, |t| t * t * t);
aisance!(quart, |t| t.powi(4));
aisance!(quint, |t| t.powi(5));
aisance!(expo, expo_in);
aisance!(cercle, |t| 1.0 - (1.0 - t * t).max(0.0).sqrt());
aisance!(recul, |t| (C1 + 1.0) * t * t * t - C1 * t * t);
aisance!(ressort, elastique_in);
aisance!(balle, |t| 1.0 - rebond(1.0 - t));

pub const TOUTES: &[(&str, fn(f64) -> f64)] = &[
    ("linear", lineaire), ("smooth", douce), ("double_smooth", double), ("there_and_back", aller_retour),
    ("there_and_back_with_pause", avec_pause), ("running_start", elan), ("wiggle", oscille),
    ("smoothstep", |t| t * t * (3.0 - 2.0 * t)),
    ("smootherstep", |t| t * t * t * (10.0 + t * (6.0 * t - 15.0))),
    ("smoothererstep", |t| t.powi(4) * (35.0 + t * (-84.0 + t * (70.0 - 20.0 * t)))),
    ("rush_into", |t| 2.0 * douce(t / 2.0)), ("rush_from", |t| 2.0 * douce(t / 2.0 + 0.5) - 1.0),
    ("slow_into", |t| (1.0 - (1.0 - t) * (1.0 - t)).max(0.0).sqrt()),
    ("lingering", |t| (t / 0.8).min(1.0)), ("exponential_decay", |t| 1.0 - (-t / 0.1).exp()), ("zero", |_| 0.0),
    ("unit_interval", lineaire),
    ("ease_in_sine", sinus::entre), ("ease_out_sine", sinus::sort), ("ease_in_out_sine", sinus::deux),
    ("ease_in_quad", quad::entre), ("ease_out_quad", quad::sort), ("ease_in_out_quad", quad::deux),
    ("ease_in_cubic", cubique::entre), ("ease_out_cubic", cubique::sort), ("ease_in_out_cubic", cubique::deux),
    ("ease_in_quart", quart::entre), ("ease_out_quart", quart::sort), ("ease_in_out_quart", quart::deux),
    ("ease_in_quint", quint::entre), ("ease_out_quint", quint::sort), ("ease_in_out_quint", quint::deux),
    ("ease_in_expo", expo::entre), ("ease_out_expo", expo::sort), ("ease_in_out_expo", expo::deux),
    ("ease_in_circ", cercle::entre), ("ease_out_circ", cercle::sort), ("ease_in_out_circ", cercle::deux),
    ("ease_in_back", recul::entre), ("ease_out_back", recul::sort), ("ease_in_out_back", recul::deux),
    ("ease_in_elastic", ressort::entre), ("ease_out_elastic", ressort::sort), ("ease_in_out_elastic", ressort::deux),
    ("ease_in_bounce", balle::entre), ("ease_out_bounce", balle::sort), ("ease_in_out_bounce", balle::deux),
];

pub fn cherche(nom: &str) -> Option<Allure> {
    TOUTES.iter().find(|x| x.0 == nom).map(|x| Allure::F(x.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bornes_et_valeurs_de_reference() {
        for (nom, f) in TOUTES {
            let (a, b) = (f(0.0), f(1.0));
            let retour = ["there_and_back", "there_and_back_with_pause", "wiggle", "zero"].contains(nom);
            assert!(a.abs() < 1e-3, "{nom}(0) = {a}");
            assert!((b - if retour { 0.0 } else { 1.0 }).abs() < 1e-3, "{nom}(1) = {b}");
            for i in 0..=50 { assert!(f(i as f64 / 50.0).is_finite(), "{nom}"); }
        }
        // Valeurs calculées à la main à partir de la définition de Manim.
        assert!((douce(0.5) - 0.5).abs() < 1e-12);
        assert!((douce(0.25) - 0.070_103_716_545_107).abs() < 1e-9, "{}", douce(0.25));
        assert!((aller_retour(0.5) - 1.0).abs() < 1e-12);
        let s = Allure::Serre(Rc::new(Allure::F(lineaire)), 0.2, 0.6);
        assert_eq!([s.a(0.1), s.a(0.4), s.a(0.9)].map(|x| (x * 1e9).round() / 1e9), [0.0, 0.5, 1.0]);
    }
}
