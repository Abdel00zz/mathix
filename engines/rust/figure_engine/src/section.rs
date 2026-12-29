//! Coupe d'une sphère dans le repère local du plan, centré en Ω, avec z = h.
//! Projection orthographique dans le repère (droite, avant, haut) de la scène.

/// Les angles sont en radians. Les coordonnées de l'image sont en unités de
/// la scène, avec l'ordonnée vers le haut et la profondeur vers l'observateur.
///
/// Résultat pour le lecteur WASM : cas (0 extérieur, 1 tangent, 2 sécant,
/// 3 grand cercle), rayon de section, distance au plan, Hx, Hy, Mx, My,
/// demi-petit axe, sinus à la frontière de visibilité, profondeur de M.
pub fn section(r: f64, h: f64, elevation: f64, angle: f64) -> Option<[f64; 10]> {
    if r <= 0.0 || ![r, h, elevation, angle].into_iter().all(f64::is_finite) {
        return None;
    }

    let d = h.abs();
    let (cas, rayon) = if d > r {
        (0.0, 0.0)
    } else if d == r {
        (1.0, 0.0)
    } else if d == 0.0 {
        (3.0, r)
    } else {
        // √((R − d)(R + d)), en gardant la petite différence près du
        // contact et en évitant de former R² ou R + d aux grandes échelles.
        (2.0, r * (((r - d) / r) * (1.0 + d / r)).sqrt())
    };

    let (sin_e, cos_e) = elevation.sin_cos();
    let (sin_a, cos_a) = angle.sin_cos();
    let hy = h * cos_e;
    let profondeur_h = h * sin_e;
    let avant = rayon * sin_a;
    let mx = rayon * cos_a;
    let my = hy - avant * sin_e;
    let profondeur_m = profondeur_h + avant * cos_e;

    // À élévation comprise entre 0 et π/2, la partie avant correspond à
    // sin(angle) ≥ limite. Les bornes −1 et +1 donnent un arc entier ou nul.
    let amplitude = rayon * cos_e;
    let limite = if amplitude != 0.0 {
        (-profondeur_h / amplitude).clamp(-1.0, 1.0)
    } else if profondeur_h > 0.0 {
        -1.0
    } else if profondeur_h < 0.0 {
        1.0
    } else {
        0.0
    };

    Some([cas, rayon, d, 0.0, hy, mx, my, rayon * sin_e.abs(), limite, profondeur_m])
}

#[cfg(test)]
mod tests {
    use super::section;
    use std::f64::consts::{FRAC_PI_2, FRAC_PI_6, PI};

    fn proche(x: f64, y: f64) {
        assert!((x - y).abs() < 1e-12, "{x} ≠ {y}");
    }

    #[test]
    fn contact_des_deux_cotes_et_plan_exterieur() {
        for h in [-2.65_f64, -2.0, 2.0, 2.65] {
            let s = section(2.0, h, FRAC_PI_6, 0.85).unwrap();
            assert_eq!(s[0], if h.abs() > 2.0 { 0.0 } else { 1.0 });
            assert_eq!(s[1], 0.0);
            assert_eq!(s[2], h.abs());
            assert_eq!(s[3..5], s[5..7]);
            assert_eq!(s[7], 0.0);
            assert_eq!(s[8], -h.signum());
            proche(s[9], h * 0.5);
        }
    }

    #[test]
    fn coupe_et_grand_cercle_conservent_le_rayon_spatial() {
        for h in [-1.2, 0.0, 1.2] {
            for a in [0.0, 0.8, FRAC_PI_2, PI, 4.7] {
                let s = section(2.0, h, FRAC_PI_6, a).unwrap();
                assert_eq!(s[0], if h == 0.0 { 3.0 } else { 2.0 });
                proche(s[1], if h == 0.0 { 2.0 } else { 1.6 });
                proche(s[3], 0.0);
                proche(s[4], h * FRAC_PI_6.cos());
                proche(s[5], s[1] * a.cos());
                proche(s[6], s[4] - s[1] * a.sin() * 0.5);
                proche(s[7], s[1] * 0.5);
                proche(s[5].powi(2) + s[6].powi(2) + s[9].powi(2), 4.0);
                assert_eq!(a.sin() >= s[8], s[9] >= 0.0);
            }
        }
    }

    #[test]
    fn les_arcs_changent_sur_la_silhouette_de_la_sphere() {
        let limite = section(2.0, 1.2, FRAC_PI_6, 0.0).unwrap()[8];
        for a in [limite.asin(), PI - limite.asin()] {
            let s = section(2.0, 1.2, FRAC_PI_6, a).unwrap();
            proche(s[9], 0.0);
            proche(s[5].hypot(s[6]), 2.0);
        }
        for h in [-1.99_f64, 1.99] {
            let s = section(2.0, h, FRAC_PI_6, 0.0).unwrap();
            assert_eq!(s[8], -h.signum());
        }
    }

    #[test]
    fn la_tangence_ne_mange_pas_les_petits_cercles() {
        for r in [2e-200_f64, 2.0, 2e200] {
            let s = section(r, r.next_down(), FRAC_PI_6, 0.0).unwrap();
            assert_eq!(s[0], 2.0);
            assert!(s[1].is_finite() && s[1] > 0.0);
            proche(s[1] / (r * (2.0 * ((r - r.next_down()) / r)).sqrt()), 1.0);
            assert_eq!(section(r, r.next_up(), FRAC_PI_6, 0.0).unwrap()[0], 0.0);
        }
    }

    #[test]
    fn rejette_les_parametres_invalides() {
        for r in [0.0, -1.0, f64::INFINITY, f64::NAN] {
            assert!(section(r, 0.0, 0.0, 0.0).is_none());
        }
        assert!(section(2.0, f64::NAN, 0.0, 0.0).is_none());
        assert!(section(2.0, 0.0, f64::INFINITY, 0.0).is_none());
        assert!(section(2.0, 0.0, 0.0, f64::NEG_INFINITY).is_none());
    }
}
