//! Palette de Manim. En thème clair, le blanc devient l'encre, le noir devient le papier et chaque
//! teinte prend sa version lisible de la charte Mathix (engines/tikz/src/couleurs.js).
pub type Couleur = [f32; 3];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Theme { Clair, Sombre }

pub fn hexa(s: &str) -> Option<Couleur> {
    let h = s.trim().strip_prefix('#')?;
    let h: String = if h.len() == 3 { h.chars().flat_map(|c| [c, c]).collect() } else { h.to_string() };
    if h.len() < 6 || !h.is_ascii() { return None; }
    let x = |i: usize| u8::from_str_radix(&h[i..i + 2], 16).ok().map(|v| f32::from(v) / 255.0);
    Some([x(0)?, x(2)?, x(4)?])
}
pub fn melange(a: Couleur, b: Couleur, t: f32) -> Couleur { [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * t) }

/// (famille, cinq teintes de Manim de A à E, teinte de la charte)
const FAMILLES: &[(&str, [&str; 5], &str)] = &[
    ("BLUE", ["#C7E9F1", "#9CDCEB", "#58C4DD", "#29ABCA", "#236B8E"], "#294ec1"),
    ("TEAL", ["#ACEAD7", "#76DDC0", "#5CD0B3", "#55C1A7", "#49A88F"], "#00857a"),
    ("GREEN", ["#C9E2AE", "#A6CF8C", "#83C167", "#77B05D", "#699C52"], "#1f7d52"),
    ("YELLOW", ["#FFF1B6", "#FFEA94", "#F7D96F", "#F4D345", "#E8C11C"], "#c98a00"),
    ("GOLD", ["#F7C797", "#F9B775", "#F0AC5F", "#E1A158", "#C78D46"], "#a8690c"),
    ("RED", ["#F7A1A3", "#FF8080", "#FC6255", "#E65A4C", "#CF5044"], "#c03431"),
    ("MAROON", ["#ECABC1", "#EC92AB", "#C55F73", "#A24D61", "#94424F"], "#9c2f55"),
    ("PURPLE", ["#CAA3E8", "#B189C6", "#9A72AC", "#715582", "#644172"], "#6a3d9a"),
];
const SEULES: &[(&str, &str, &str)] = &[
    ("WHITE", "#FFFFFF", "#19243a"), ("BLACK", "#000000", "#ffffff"),
    ("GRAY_A", "#DDDDDD", "#35445a"), ("GRAY_B", "#BBBBBB", "#5b657a"), ("GRAY_C", "#888888", "#7b8599"),
    ("GRAY_D", "#444444", "#b4bccb"), ("GRAY_E", "#222222", "#e1e6ef"),
    ("GRAY", "#888888", "#7b8599"), ("LIGHT_GRAY", "#BBBBBB", "#5b657a"), ("DARK_GRAY", "#444444", "#b4bccb"),
    ("LIGHTER_GRAY", "#DDDDDD", "#35445a"), ("DARKER_GRAY", "#222222", "#e1e6ef"),
    ("ORANGE", "#FF862F", "#c25a08"), ("PINK", "#D147BD", "#c0427f"), ("LIGHT_PINK", "#DC75CD", "#d1709f"),
    ("LIGHT_BROWN", "#CD853F", "#a5682a"), ("DARK_BROWN", "#8B4513", "#7d4b1c"), ("GRAY_BROWN", "#736357", "#736357"),
    ("DARK_BLUE", "#236B8E", "#1c3789"),
    ("PURE_RED", "#FF0000", "#d11a1a"), ("PURE_GREEN", "#00FF00", "#0d8a2f"), ("PURE_BLUE", "#0000FF", "#1a2ee0"),
];

pub fn nommee(nom: &str, theme: Theme) -> Option<Couleur> {
    let nom = &nom.replace("GREY", "GRAY");
    if let Some((_, s, c)) = SEULES.iter().find(|x| x.0 == nom) {
        return hexa(if theme == Theme::Clair { c } else { s });
    }
    let (famille, lettre) = match nom.rsplit_once('_') { Some((f, l)) => (f, l), None => (nom.as_str(), "C") };
    let i = ["A", "B", "C", "D", "E"].iter().position(|x| *x == lettre)?;
    let (_, teintes, charte) = FAMILLES.iter().find(|x| x.0 == famille)?;
    if theme == Theme::Sombre { return hexa(teintes[i]); }
    let c = hexa(charte)?;
    Some(match i { 0 => melange(c, [1.0; 3], 0.42), 1 => melange(c, [1.0; 3], 0.22), 3 => melange(c, [0.0; 3], 0.14), 4 => melange(c, [0.0; 3], 0.3), _ => c })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_theme_clair_garde_le_contraste() {
        let lum = |c: Couleur| { let f = |x: f32| if x <= 0.04045 { x / 12.92 } else { ((x + 0.055) / 1.055).powf(2.4) }; 0.2126 * f(c[0]) + 0.7152 * f(c[1]) + 0.0722 * f(c[2]) };
        for n in ["WHITE", "BLUE", "TEAL", "GREEN", "RED", "MAROON", "PURPLE", "GOLD", "ORANGE", "PINK", "GRAY_B", "GRAY_A"] {
            let c = 1.05 / (lum(nommee(n, Theme::Clair).unwrap()) + 0.05);
            assert!(c >= 4.0, "{n} : contraste {c:.2} sur papier blanc");
        }
        assert_eq!(nommee("BLUE_C", Theme::Sombre), hexa("#58C4DD"));
        assert_eq!(nommee("GREY_B", Theme::Sombre), nommee("LIGHT_GRAY", Theme::Sombre));
        assert!(nommee("BLUE_Z", Theme::Clair).is_none() && nommee("X", Theme::Clair).is_none());
    }
}
