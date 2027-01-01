//! Couleurs d'un champ. Les teintes se mêlent dans OKLab, où un écart de nombre est un écart pour l'œil : aucune bande ne
//! ressort là où le champ varie régulièrement.
type Rvb = [f32; 3];

fn droit(x: f64) -> f64 { if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) } }
fn courbe(x: f64) -> f64 { let x = x.clamp(0.0, 1.0); if x <= 0.0031308 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 } }
/// Du rouge, vert, bleu de l'écran vers OKLab (Ottosson, 2020), et retour.
pub fn oklab(c: Rvb) -> [f64; 3] {
    let [r, v, b] = c.map(|x| droit(f64::from(x)));
    let l = (0.412_221_470_8 * r + 0.536_332_536_3 * v + 0.051_445_994_9 * b).cbrt();
    let m = (0.211_903_498_2 * r + 0.680_699_545_1 * v + 0.107_396_956_6 * b).cbrt();
    let s = (0.088_302_461_9 * r + 0.281_718_837_6 * v + 0.629_978_700_5 * b).cbrt();
    [0.210_454_255_3 * l + 0.793_617_785 * m - 0.004_072_046_8 * s, 1.977_998_495_1 * l - 2.428_592_205 * m + 0.450_593_709_9 * s, 0.025_904_037_1 * l + 0.782_771_766_2 * m - 0.808_675_766 * s]
}
pub fn ecran(c: [f64; 3]) -> Rvb {
    let l = (c[0] + 0.396_337_777_4 * c[1] + 0.215_803_757_3 * c[2]).powi(3);
    let m = (c[0] - 0.105_561_345_8 * c[1] - 0.063_854_172_8 * c[2]).powi(3);
    let s = (c[0] - 0.089_484_177_5 * c[1] - 1.291_485_548 * c[2]).powi(3);
    [4.076_741_662_1 * l - 3.307_711_591_3 * m + 0.230_969_929_2 * s, -1.268_438_004_6 * l + 2.609_757_401_1 * m - 0.341_319_396_5 * s, -0.004_196_086_3 * l - 0.703_418_614_7 * m + 1.707_614_701 * s].map(|x| courbe(x) as f32)
}
/// Teinte à la part `t`, entre des arrêts à intervalles égaux.
pub fn mele(l: &[Rvb], t: f64) -> Rvb {
    let x = t.clamp(0.0, 1.0) * (l.len().max(2) - 1) as f64;
    let i = (x as usize).min(l.len().saturating_sub(2));
    let (a, b) = (oklab(l[i]), oklab(l[(i + 1).min(l.len() - 1)]));
    let u = x - i as f64;
    ecran([0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * u))
}

/// 256 teintes prêtes à l'emploi.
pub struct Palette(pub Vec<[u8; 3]>);
impl Palette {
    pub fn de(l: &[Rvb]) -> Palette { Palette((0..256).map(|k| mele(l, f64::from(k) / 255.0).map(|x| (x * 255.0).round() as u8)).collect()) }
    /// Une palette par son nom. « viridis », « magma », « inferno » et « cividis » suivent leurs arrêts publiés (domaine public).
    pub fn nommee(nom: &str) -> Option<Palette> { arrets(nom).map(|l| Palette::de(&l)) }
    /// Un tour complet de teintes, toutes de la même clarté : une phase n'a ni début ni fin.
    pub fn cyclique() -> Palette { Palette((0..256).map(|k| { let a = f64::from(k) / 255.0 * std::f64::consts::TAU; ecran([0.68, 0.13 * a.cos(), 0.13 * a.sin()]).map(|x| (x * 255.0).round() as u8) }).collect()) }
    pub fn teinte(&self, t: f32) -> [u8; 3] { self.0[if t.is_finite() { (t.clamp(0.0, 1.0) * 255.0).round() as usize } else { 0 }] }
}
pub const NOMS: &[&str] = &["viridis", "magma", "inferno", "cividis", "coolwarm", "night", "ember", "ocean", "sky", "plum", "heat", "redblue", "gray"];
fn arrets(nom: &str) -> Option<Vec<Rvb>> {
    let l: &[u32] = match nom {
        "viridis" => &[0x440154, 0x482878, 0x3e4989, 0x31688e, 0x26828e, 0x1f9e89, 0x35b779, 0x6ece58, 0xb5de2b, 0xfde725],
        "magma" => &[0x000004, 0x180f3d, 0x440f76, 0x721f81, 0x9e2f7f, 0xcd4071, 0xf1605d, 0xfd9668, 0xfeca8d, 0xfcfdbf],
        "inferno" => &[0x000004, 0x1b0c41, 0x4a0c6b, 0x781c6d, 0xa52c60, 0xcf4446, 0xed6925, 0xfb9b06, 0xf7d13d, 0xfcffa4],
        "cividis" => &[0x00224e, 0x123570, 0x3b496c, 0x575d6d, 0x707173, 0x8a8678, 0xa59c74, 0xc3b369, 0xe1cc55, 0xfee838],
        // Deux sens opposés autour d'un gris clair : positif et négatif.
        "coolwarm" => &[0x3b4cc0, 0x6f92f3, 0xaac7fd, 0xdddddd, 0xf7b89c, 0xe7745b, 0xb40426],
        // Le zéro se fond dans la nuit : seule l'onde se voit.
        "night" => &[0x7fd6ff, 0x2f8fdc, 0x153a78, 0x0b1739, 0x6b2a4a, 0xff8069, 0xffe3b0],
        "ember" => &[0x0b1739, 0x3a1c5c, 0x8c2f66, 0xe0574f, 0xffa65a, 0xfff6e2],
        "ocean" => &[0x0b1739, 0x123a6b, 0x1f6fae, 0x4fa9e3, 0xa8dcf5, 0xfff6e2],
        // Sur du papier : le zéro est blanc, la force se lit à l'encre.
        "sky" => &[0xffffff, 0xcfe6fb, 0x86bdf0, 0x3f86d8, 0x1c4688, 0x0d2350],
        "plum" => &[0x1c4688, 0x3f5fc4, 0x7a4fc0, 0xb8429a, 0xd8434f, 0xf08a3c],
        "heat" => &[0xffffff, 0xffe9bd, 0xffc168, 0xf5823b, 0xd63a3a, 0x7d1435],
        "redblue" => &[0x123a7a, 0x2f6fc9, 0x9cc7f2, 0xffffff, 0xf9b4a4, 0xdc4a44, 0x8c1330],
        "gray" => &[0x000000, 0xffffff],
        _ => return None,
    };
    Some(l.iter().map(|c| [16, 8, 0].map(|k| (c >> k & 255) as f32 / 255.0)).collect())
}
#[cfg(test)]
mod essais {
    use super::*;
    #[test]
    fn aller_et_retour_dans_oklab() { for c in [[0.0, 0.0, 0.0], [1.0, 1.0, 1.0], [0.9, 0.2, 0.4], [0.1, 0.7, 0.3]] { let d = ecran(oklab(c)); for k in 0..3 { assert!((c[k] - d[k]).abs() < 2e-3, "{c:?} {d:?}"); } } }
    #[test]
    fn la_clarte_monte_sans_retour() {
        for n in ["viridis", "magma", "inferno", "cividis", "ember", "ocean", "gray"] {
            let p = Palette::nommee(n).unwrap();
            let l: Vec<f64> = p.0.iter().map(|c| oklab(c.map(|x| f32::from(x) / 255.0))[0]).collect();
            for k in 1..256 { assert!(l[k] >= l[k - 1] - 0.006, "{n}, teinte {k}"); }
        }
        for n in NOMS { assert!(Palette::nommee(n).is_some_and(|p| p.0.len() == 256)); }
    }
}
