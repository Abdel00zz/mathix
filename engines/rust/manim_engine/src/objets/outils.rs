//! Fonctions utilitaires de Manim (`manim.utils`) : couleurs, vecteurs, courbes de Bézier, listes, chemins,
//! décorateurs, et les petits modules qu'une scène importe avec « from manim import * ».
use crate::couleurs::{Couleur, melange};
use crate::langage::compile::B;
use crate::langage::interprete::{Args, Machine, Res};
use crate::langage::python::{self, du, natives};
use crate::langage::tableau::{Forme, Tableau, Type};
use crate::langage::valeurs::{Native, Valeur, dico, liste, matrice, texte, tuple, vecteur};
use crate::scene::geometrie::{self as geo, O, P3, distance, fois, moins, norme, plus, scalaire, unitaire, vectoriel};
use std::f64::consts::{PI, TAU};
use std::rc::Rc;

/// Couleurs nommées de SVG et de X11.
const SVG: &[(&str, u32)] = &[("ALICEBLUE", 0xF0F8FF), ("ANTIQUEWHITE", 0xFAEBD7), ("AQUA", 0x00FFFF), ("AQUAMARINE", 0x7FFFD4), ("AZURE", 0xF0FFFF), ("BEIGE", 0xF5F5DC), ("BISQUE", 0xFFE4C4), ("BLACK", 0), ("BLANCHEDALMOND", 0xFFEBCD), ("BLUE", 0x0000FF), ("BLUEVIOLET", 0x8A2BE2), ("BROWN", 0xA52A2A), ("BURLYWOOD", 0xDEB887), ("CADETBLUE", 0x5F9EA0), ("CHARTREUSE", 0x7FFF00), ("CHOCOLATE", 0xD2691E), ("CORAL", 0xFF7F50), ("CORNFLOWERBLUE", 0x6495ED), ("CORNSILK", 0xFFF8DC), ("CRIMSON", 0xDC143C), ("CYAN", 0x00FFFF),
    ("DARKBLUE", 0x00008B), ("DARKCYAN", 0x008B8B), ("DARKGOLDENROD", 0xB8860B), ("DARKGRAY", 0xA9A9A9), ("DARKGREEN", 0x006400), ("DARKKHAKI", 0xBDB76B), ("DARKMAGENTA", 0x8B008B), ("DARKOLIVEGREEN", 0x556B2F), ("DARKORANGE", 0xFF8C00), ("DARKORCHID", 0x9932CC), ("DARKRED", 0x8B0000), ("DARKSALMON", 0xE9967A), ("DARKSEAGREEN", 0x8FBC8F), ("DARKSLATEBLUE", 0x483D8B), ("DARKSLATEGRAY", 0x2F4F4F), ("DARKTURQUOISE", 0x00CED1), ("DARKVIOLET", 0x9400D3), ("DEEPPINK", 0xFF1493), ("DEEPSKYBLUE", 0x00BFFF), ("DIMGRAY", 0x696969), ("DODGERBLUE", 0x1E90FF),
    ("FIREBRICK", 0xB22222), ("FLORALWHITE", 0xFFFAF0), ("FORESTGREEN", 0x228B22), ("FUCHSIA", 0xFF00FF), ("GAINSBORO", 0xDCDCDC), ("GHOSTWHITE", 0xF8F8FF), ("GOLD", 0xFFD700), ("GOLDENROD", 0xDAA520), ("GRAY", 0x808080), ("GREEN", 0x008000), ("GREENYELLOW", 0xADFF2F), ("HONEYDEW", 0xF0FFF0), ("HOTPINK", 0xFF69B4), ("INDIANRED", 0xCD5C5C), ("INDIGO", 0x4B0082), ("IVORY", 0xFFFFF0), ("KHAKI", 0xF0E68C), ("LAVENDER", 0xE6E6FA), ("LAVENDERBLUSH", 0xFFF0F5), ("LAWNGREEN", 0x7CFC00), ("LEMONCHIFFON", 0xFFFACD),
    ("LIGHTBLUE", 0xADD8E6), ("LIGHTCORAL", 0xF08080), ("LIGHTCYAN", 0xE0FFFF), ("LIGHTGRAY", 0xD3D3D3), ("LIGHTGREEN", 0x90EE90), ("LIGHTPINK", 0xFFB6C1), ("LIGHTSALMON", 0xFFA07A), ("LIGHTSEAGREEN", 0x20B2AA), ("LIGHTSKYBLUE", 0x87CEFA), ("LIGHTSLATEGRAY", 0x778899), ("LIGHTSTEELBLUE", 0xB0C4DE), ("LIGHTYELLOW", 0xFFFFE0), ("LIME", 0x00FF00), ("LIMEGREEN", 0x32CD32), ("LINEN", 0xFAF0E6), ("MAGENTA", 0xFF00FF), ("MAROON", 0x800000), ("MEDIUMAQUAMARINE", 0x66CDAA), ("MEDIUMBLUE", 0x0000CD), ("MEDIUMORCHID", 0xBA55D3), ("MEDIUMPURPLE", 0x9370DB), ("MEDIUMSEAGREEN", 0x3CB371),
    ("MEDIUMSLATEBLUE", 0x7B68EE), ("MEDIUMSPRINGGREEN", 0x00FA9A), ("MEDIUMTURQUOISE", 0x48D1CC), ("MEDIUMVIOLETRED", 0xC71585), ("MIDNIGHTBLUE", 0x191970), ("MINTCREAM", 0xF5FFFA), ("MISTYROSE", 0xFFE4E1), ("MOCCASIN", 0xFFE4B5), ("NAVAJOWHITE", 0xFFDEAD), ("NAVY", 0x000080), ("OLDLACE", 0xFDF5E6), ("OLIVE", 0x808000), ("OLIVEDRAB", 0x6B8E23), ("ORANGE", 0xFFA500), ("ORANGERED", 0xFF4500), ("ORCHID", 0xDA70D6), ("PALEGOLDENROD", 0xEEE8AA), ("PALEGREEN", 0x98FB98), ("PALETURQUOISE", 0xAFEEEE), ("PALEVIOLETRED", 0xDB7093), ("PAPAYAWHIP", 0xFFEFD5),
    ("PEACHPUFF", 0xFFDAB9), ("PERU", 0xCD853F), ("PINK", 0xFFC0CB), ("PLUM", 0xDDA0DD), ("POWDERBLUE", 0xB0E0E6), ("PURPLE", 0x800080), ("REBECCAPURPLE", 0x663399), ("RED", 0xFF0000), ("ROSYBROWN", 0xBC8F8F), ("ROYALBLUE", 0x4169E1), ("SADDLEBROWN", 0x8B4513), ("SALMON", 0xFA8072), ("SANDYBROWN", 0xF4A460), ("SEAGREEN", 0x2E8B57), ("SEASHELL", 0xFFF5EE), ("SIENNA", 0xA0522D), ("SILVER", 0xC0C0C0), ("SKYBLUE", 0x87CEEB), ("SLATEBLUE", 0x6A5ACD), ("SLATEGRAY", 0x708090), ("SNOW", 0xFFFAFA), ("SPRINGGREEN", 0x00FF7F), ("STEELBLUE", 0x4682B4),
    ("TAN", 0xD2B48C), ("TEAL", 0x008080), ("THISTLE", 0xD8BFD8), ("TOMATO", 0xFF6347), ("TURQUOISE", 0x40E0D0), ("VIOLET", 0xEE82EE), ("WHEAT", 0xF5DEB3), ("WHITE", 0xFFFFFF), ("WHITESMOKE", 0xF5F5F5), ("YELLOW", 0xFFFF00), ("YELLOWGREEN", 0x9ACD32)];
/// Les plus employées de l'enquête XKCD.
const XKCD: &[(&str, u32)] = &[("AVOCADO", 0x90B134), ("LIGHTBLUE", 0x95D0FC), ("SKYBLUE", 0x75BBFD), ("ROYALBLUE", 0x0504AA), ("NAVYBLUE", 0x001146), ("GRASSGREEN", 0x3F9B0B), ("FORESTGREEN", 0x06470C), ("LIMEGREEN", 0x89FE05), ("BRIGHTGREEN", 0x01FF07), ("DARKGREEN", 0x033500), ("BRIGHTBLUE", 0x0165FC), ("DARKBLUE", 0x00035B), ("BURNTORANGE", 0xC04E01), ("BRICKRED", 0x8F1402), ("BLOODRED", 0x980002), ("DARKRED", 0x840000), ("HOTPINK", 0xFF028D), ("LIGHTPINK", 0xFFD1DF), ("DUSTYROSE", 0xC0737A), ("LILAC", 0xCEA2FD), ("MAUVE", 0xAE7181), ("PERIWINKLE", 0x8E82FE), ("LAVENDER", 0xC79FEF), ("GOLDENYELLOW", 0xFEC615), ("MUSTARD", 0xCEB301), ("SEAFOAMGREEN", 0x7AF9AB), ("TURQUOISE", 0x06C2AC), ("TEAL", 0x029386), ("CREAM", 0xFFFFC2), ("PEACH", 0xFFB07C), ("RUST", 0xA83C09), ("SAGE", 0x87AE73), ("OLIVEGREEN", 0x677A04), ("SLATE", 0x516572), ("CHARCOAL", 0x343837), ("LIGHTGREY", 0xD8DCD6), ("DARKGREY", 0x363737), ("BLUEGREEN", 0x137E6D), ("MINT", 0x9FFEB0), ("SALMON", 0xFF796C), ("CORAL", 0xFC5A50), ("MAGENTA", 0xC20078), ("VIOLET", 0x9A0EEA), ("INDIGO", 0x380282), ("SAND", 0xE2CA76), ("BEIGE", 0xE6DAA6), ("TAN", 0xD1B26F)];
/// Celles de dvips, connues sous LaTeX.
const DVIPS: &[(&str, u32)] = &[("APRICOT", 0xFBB982), ("AQUAMARINE", 0x00B5BE), ("BITTERSWEET", 0xC04F17), ("BLACK", 0x221E1F), ("BLUE", 0x2D2F92), ("BLUEGREEN", 0x00B3B8), ("BLUEVIOLET", 0x473992), ("BRICKRED", 0xB6321C), ("BROWN", 0x792500), ("BURNTORANGE", 0xF7921D), ("CADETBLUE", 0x74729A), ("CARNATIONPINK", 0xF282B4), ("CERULEAN", 0x00A2E3), ("CORNFLOWERBLUE", 0x41B0E4), ("CYAN", 0x00AEEF), ("DANDELION", 0xFDBC42), ("DARKORCHID", 0xA4538A), ("EMERALD", 0x00A99D), ("FORESTGREEN", 0x009B55), ("FUCHSIA", 0x8C368C), ("GOLDENROD", 0xFFDF42), ("GRAY", 0x949698), ("GREEN", 0x00A64F), ("GREENYELLOW", 0xDFE674), ("JUNGLEGREEN", 0x00A99A), ("LAVENDER", 0xF49EC4), ("LIMEGREEN", 0x8DC73E), ("MAGENTA", 0xEC008C), ("MAHOGANY", 0xA9341F), ("MAROON", 0xAF3235), ("MELON", 0xF89E7B), ("MIDNIGHTBLUE", 0x006795), ("MULBERRY", 0xA93C93), ("NAVYBLUE", 0x006EB8), ("OLIVEGREEN", 0x3C8031), ("ORANGE", 0xF58137), ("ORANGERED", 0xED135A), ("ORCHID", 0xAF72B0), ("PEACH", 0xF7965A), ("PERIWINKLE", 0x7977B8), ("PINEGREEN", 0x008B72), ("PLUM", 0x92268F), ("PROCESSBLUE", 0x00B0F0), ("PURPLE", 0x99479B), ("RAWSIENNA", 0x974006), ("RED", 0xED1B23), ("REDORANGE", 0xF26035), ("REDVIOLET", 0xA1246B), ("RHODAMINE", 0xEF559F), ("ROYALBLUE", 0x0071BC), ("ROYALPURPLE", 0x613F99), ("RUBINERED", 0xED017D), ("SALMON", 0xF69289), ("SEAGREEN", 0x3FBC9D), ("SEPIA", 0x671800), ("SKYBLUE", 0x46C5DD), ("SPRINGGREEN", 0xC6DC67), ("TAN", 0xDA9D76), ("TEALBLUE", 0x00AEB3), ("THISTLE", 0xD883B7), ("TURQUOISE", 0x00B4CE), ("VIOLET", 0x58429B), ("VIOLETRED", 0xEF58A0), ("WHITE", 0xFFFFFF), ("WILDSTRAWBERRY", 0xEE2967), ("YELLOW", 0xFFF200), ("YELLOWGREEN", 0x98CC70), ("YELLOWORANGE", 0xFAA21A)];
const VIVES: &[&str] = &["BLUE", "TEAL", "GREEN", "YELLOW", "GOLD", "RED", "MAROON", "PURPLE", "PINK", "ORANGE"];

fn de_code(c: u32) -> Couleur { [16, 8, 0].map(|k| ((c >> k) & 255) as f32 / 255.0) }
/// Teinte d'un nom de couleur SVG, comme « tomato » : « ManimColor » et `\textcolor` les acceptent.
pub fn couleur_svg(n: &str) -> Option<Couleur> { let n = n.to_uppercase().replace("GREY", "GRAY"); SVG.binary_search_by(|x| x.0.cmp(&n)).ok().map(|i| de_code(SVG[i].1)) }

pub fn tsl(c: Couleur) -> [f64; 3] {
    let [r, v, b] = c.map(f64::from);
    let (h, l) = (r.max(v).max(b), r.min(v).min(b));
    let d = h - l;
    let t = if d == 0.0 { 0.0 } else if h == r { ((v - b) / d).rem_euclid(6.0) } else if h == v { (b - r) / d + 2.0 } else { (r - v) / d + 4.0 } / 6.0;
    [t, if h == 0.0 { 0.0 } else { d / h }, h]
}
pub fn de_tsl(t: [f64; 3]) -> Couleur { let f = |n: f64| { let k = (n + t[0] * 6.0).rem_euclid(6.0); (t[2] - t[2] * t[1] * k.min(4.0 - k).clamp(0.0, 1.0)) as f32 }; [f(5.0), f(3.0), f(1.0)] }

fn reel(x: f64) -> Res<Valeur> { Ok(Valeur::Reel(x)) }
pub fn grille(l: &[Vec<f64>]) -> Valeur { Valeur::Tableau(Tableau::grille(l)) }
pub fn grille3(l: &[P3]) -> Valeur { if l.is_empty() { return Valeur::Tableau(Tableau::new(Forme::new(&[0, 3]).unwrap_or_default(), Type::Reel, Vec::new())); } grille(&l.iter().map(|p| p.to_vec()).collect::<Vec<_>>()) }
fn points(m: &mut Machine, v: &Valeur) -> Res<Vec<P3>> { m.elements(v)?.iter().map(|p| m.point(p)).collect() }
fn couleur_de(m: &mut Machine, a: &mut Args) -> Res<Couleur> { let v = du(m, a, "color")?; m.couleur(&v) }
fn trois(m: &mut Machine, a: &mut Args, n: &str) -> Res<P3> { let v = du(m, a, n)?; m.point(&v) }
fn relie(n: &'static str, l: Vec<Valeur>) -> Valeur { Valeur::Liee(Rc::new((dans(n), l, Vec::new()))) }
fn tire<'a, T>(m: &mut Machine, l: &'a [T]) -> &'a T { let x = m.hasard(); &l[((x * l.len() as f64) as usize).min(l.len() - 1)] }
fn quat(m: &mut Machine, v: &Valeur) -> Res<[f64; 4]> { match v.nombres().as_deref() { Some(&[a, b, c, d]) => Ok([a, b, c, d]), _ => m.faute("Un quaternion est fait de quatre nombres.") } }
fn matrice_tour(t: f64, axe: P3) -> [P3; 3] { let l = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|e| geo::tourne(e, t, axe)); [0, 1, 2].map(|i| [0, 1, 2].map(|j| l[j][i])) }
fn bords(n: usize, plan: &[Vec<f64>]) -> f64 { (0..n).map(|i| { let (p, q) = (&plan[i], &plan[(i + 1) % n]); (q[0] - p[0]) * (q[1] + p[1]) }).sum() }
fn trace_plane(m: &mut Machine, a: &mut Args) -> Res<Vec<Vec<f64>>> { let v = du(m, a, "x_y")?; match matrice(&v) { Some(l) if l.iter().all(|p| p.len() >= 2) => Ok(l), _ => { let l = points(m, &v)?; Ok(l.iter().map(|p| p.to_vec()).collect()) } } }
/// Point d'une courbe de Bézier de degré quelconque.
fn casteljau(l: &[P3], t: f64) -> P3 { let mut l = l.to_vec(); while l.len() > 1 { l = l.windows(2).map(|w| geo::entre(w[0], w[1], t)).collect(); } l.first().copied().unwrap_or(O) }
/// Les deux moitiés d'une courbe coupée en `t`.
fn coupe(l: &[P3], t: f64) -> (Vec<P3>, Vec<P3>) { let (mut g, mut d) = (vec![l[0]], vec![l[l.len() - 1]]); let mut l = l.to_vec(); while l.len() > 1 { l = l.windows(2).map(|w| geo::entre(w[0], w[1], t)).collect(); g.push(l[0]); d.push(l[l.len() - 1]); } d.reverse(); (g, d) }
fn part(l: &[P3], a: f64, b: f64) -> Vec<P3> { if a >= 1.0 { return vec![l[l.len() - 1]; l.len()]; } let d = coupe(l, a).1; coupe(&d, ((b - a) / (1.0 - a)).clamp(0.0, 1.0)).0 }
fn mele_valeurs(m: &mut Machine, x: &Valeur, y: &Valeur, t: &Valeur) -> Res<Valeur> { let d = m.opere(B::Moins, y, x, false)?; let d = m.opere(B::Fois, t, &d, false)?; m.opere(B::Plus, x, &d, false) }
fn redonne(m: &mut Machine, modele: &Valeur, l: Vec<Valeur>) -> Res<Valeur> { if matches!(modele, Valeur::Tableau(_)) { let f = python::module("np", "array").unwrap_or(Valeur::Rien); return m.rappelle(&f, vec![liste(l)]); } Ok(liste(l)) }
fn etale(m: &mut Machine, a: &mut Args, f: fn(usize, usize, usize) -> usize) -> Res<Valeur> { let v = du(m, a, "nparray")?; let n = du(m, a, "length")?; let n = m.compte(&n, 1_000_000)?; let e = m.elements(&v)?; if e.is_empty() { return Ok(v); } let r = (0..n).map(|i| e[f(i, n, e.len()).min(e.len() - 1)].clone()).collect(); redonne(m, &v, r) }

pub static OUTILS: &[Native] = natives![
    /* couleurs */
    "color_to_rgb" => |m, a| Ok(vecteur(couleur_de(m, a)?.map(f64::from))),
    "color_to_rgba" => |m, a| { let c = couleur_de(m, a)?; let o = m.place_nombre(a, "alpha", 1.0)?; Ok(vecteur(vec![c[0].into(), c[1].into(), c[2].into(), o])) },
    "color_to_int_rgb" => |m, a| { let c = couleur_de(m, a)?; Ok(tuple(c.map(|x| Valeur::Ent((x * 255.0) as i64)).to_vec())) },
    "color_to_int_rgba" => |m, a| { let c = couleur_de(m, a)?; let o = m.place_nombre(a, "alpha", 1.0)?; Ok(tuple([c[0], c[1], c[2], o as f32].map(|x| Valeur::Ent((x * 255.0) as i64)).to_vec())) },
    "rgba_to_color" => |m, a| { let v = du(m, a, "rgba")?; let Some(p) = v.nombres().filter(|p| p.len() >= 3) else { return m.faute("Quatre composantes sont attendues.") }; Ok(Valeur::Couleur([0, 1, 2].map(|i| p[i] as f32))) },
    "rgb_to_hex" => |m, a| { let v = du(m, a, "rgb")?; let Some(p) = v.nombres().filter(|p| p.len() >= 3) else { return m.faute("Trois composantes sont attendues.") }; Ok(texte(format!("#{:02X}{:02X}{:02X}", (p[0] * 255.0).round() as u8, (p[1] * 255.0).round() as u8, (p[2] * 255.0).round() as u8))) },
    "invert_color" => |m, a| Ok(Valeur::Couleur(couleur_de(m, a)?.map(|x| 1.0 - x))),
    "average_color" => |m, a| { let v = tuple(std::mem::take(&mut a.p)); let l = m.couleurs(&v)?; if l.is_empty() { return m.faute("Au moins une couleur est attendue."); } Ok(Valeur::Couleur([0, 1, 2].map(|k| (l.iter().map(|c| c[k] * c[k]).sum::<f32>() / l.len() as f32).sqrt()))) },
    "random_color" => |m, _| { let n = tire(m, VIVES); Ok(Valeur::Couleur(m.teinte(n))) },
    "random_bright_color" => |m, _| { let n = tire(m, VIVES); let c = m.teinte(n); let blanc = m.encre(); Ok(Valeur::Couleur(melange(c, blanc, 0.5))) },
    "Mobject1D" => |m, a| m.interne(&"PMobject".into(), a), "Mobject2D" => |m, a| m.interne(&"PMobject".into(), a),
    "RandomColorGenerator" => |m, a| { let g = a.prend("seed"); if let Some(g) = g.filter(|g| !matches!(g, Valeur::Rien)) { let f = python::module("random", "seed").unwrap_or(Valeur::Rien); m.rappelle(&f, vec![g])?; } let l = match a.prend("sample_colors") { Some(v) if !matches!(v, Valeur::Rien) => { let l = m.couleurs(&v)?; liste(l.into_iter().map(Valeur::Couleur).collect()) } _ => liste(VIVES.iter().map(|n| Valeur::Couleur(m.teinte(n))).collect()) }; Ok(dico(vec![(texte("next"), relie("__couleur_suivante", vec![l]))])) },
    "__couleur_suivante" => |m, a| { let v = du(m, a, "l")?; let l = m.elements(&v)?; Ok(tire(m, &l).clone()) },
    "HSV" => |m, a| { let v = du(m, a, "hsv")?; match v.nombres().as_deref() { Some(&[h, s, v]) => Ok(Valeur::Couleur(de_tsl([h, s, v]))), _ => m.faute("Trois composantes sont attendues : teinte, saturation, valeur.") } },
    /* vecteurs */
    "quaternion_mult" => |m, a| { let mut r = [1.0, 0.0, 0.0, 0.0]; for v in std::mem::take(&mut a.p) { let [w, x, y, z] = r; let [p, q, s, t] = quat(m, &v)?; r = [w * p - x * q - y * s - z * t, w * q + x * p + y * t - z * s, w * s + y * p + z * q - x * t, w * t + z * p + x * s - y * q]; } Ok(vecteur(r.to_vec())) },
    "quaternion_from_angle_axis" => |m, a| { let t = m.place_nombre(a, "angle", 0.0)?; let u = unitaire(trois(m, a, "axis")?); a.prend("axis_normalized"); let s = (t / 2.0).sin(); Ok(vecteur(vec![(t / 2.0).cos(), s * u[0], s * u[1], s * u[2]])) },
    "angle_axis_from_quaternion" => |m, a| { let v = du(m, a, "quaternion")?; let [w, x, y, z] = quat(m, &v)?; let u = unitaire([x, y, z]); let mut t = 2.0 * w.clamp(-1.0, 1.0).acos(); if t > PI { t = TAU - t; } Ok(tuple(vec![Valeur::Reel(t), vecteur(u)])) },
    "quaternion_conjugate" => |m, a| { let v = du(m, a, "quaternion")?; let q = quat(m, &v)?; Ok(vecteur(vec![q[0], -q[1], -q[2], -q[3]])) },
    "rotation_matrix" => |m, a| { let t = m.place_nombre(a, "angle", 0.0)?; let u = trois(m, a, "axis")?; let h = a.prend("homogeneous").is_some_and(|v| v.vrai()); let r = matrice_tour(t, u); Ok(if h { grille(&(0..4).map(|i| (0..4).map(|j| if i < 3 && j < 3 { r[i][j] } else { f64::from(u8::from(i == j)) }).collect()).collect::<Vec<_>>()) } else { grille3(&r) }) },
    "rotation_matrix_transpose" => |m, a| { let t = m.place_nombre(a, "angle", 0.0)?; let u = trois(m, a, "axis")?; Ok(grille3(&matrice_tour(-t, u))) },
    "rotation_about_z" => |m, a| { let t = m.place_nombre(a, "angle", 0.0)?; Ok(grille3(&matrice_tour(t, [0.0, 0.0, 1.0]))) },
    "z_to_vector" => |m, a| { let v = unitaire(trois(m, a, "vector")?); let axe = vectoriel([0.0, 0.0, 1.0], v); let t = v[2].clamp(-1.0, 1.0).acos(); Ok(grille3(&matrice_tour(t, if norme(axe) < 1e-9 { [1.0, 0.0, 0.0] } else { axe }))) },
    "thick_diagonal" => |m, a| { let v = du(m, a, "dim")?; let n = m.compte(&v, 500)?; let e = m.place_nombre(a, "thickness", 2.0)?; Ok(grille(&(0..n).map(|i| (0..n).map(|j| f64::from(u8::from((i.abs_diff(j) as f64) < e))).collect()).collect::<Vec<_>>())) },
    "get_unit_normal" => |m, a| { let (u, v) = (unitaire(trois(m, a, "v1")?), unitaire(trois(m, a, "v2")?)); a.prend("tol"); let c = vectoriel(u, v); Ok(vecteur(if norme(c) > 1e-6 { unitaire(c) } else if u[0].abs() + u[1].abs() < 1e-6 { [0.0, -1.0, 0.0] } else { unitaire(vectoriel(vectoriel(u, [0.0, 0.0, 1.0]), u)) })) },
    "compass_directions" => |m, a| { let v = a.prend("n").unwrap_or(Valeur::Ent(4)); let n = m.compte(&v, 5000)?; let d = m.place_point(a, "start_vect", [1.0, 0.0, 0.0])?; Ok(grille3(&(0..n).map(|k| geo::tourne(d, TAU * k as f64 / n as f64, [0.0, 0.0, 1.0])).collect::<Vec<_>>())) },
    "regular_vertices" => |m, a| { let v = du(m, a, "n")?; let n = m.compte(&v, 5000)?; let r = m.arg_nombre(a, "radius", 1.0)?; let t = m.arg_nombre(a, "start_angle", if n % 2 == 0 { 0.0 } else { PI / 2.0 })?; Ok(tuple(vec![grille3(&(0..n).map(|k| { let x = t + TAU * k as f64 / n as f64; [r * x.cos(), r * x.sin(), 0.0] }).collect::<Vec<_>>()), Valeur::Reel(t)])) },
    "complex_to_R3" => |m, a| { let v = du(m, a, "complex_num")?; let v = if let Valeur::Complexe(..) = v { v } else { Valeur::Complexe(m.nombre(&v)?, 0.0) }; Ok(vecteur(m.point(&v)?)) },
    "R3_to_complex" => |m, a| { let p = trois(m, a, "point")?; Ok(Valeur::Complexe(p[0], p[1])) },
    "complex_func_to_R3_func" => |m, a| { let f = du(m, a, "complex_func")?; Ok(Valeur::Methode(Rc::new((f, "__complexe".into())))) },
    "find_intersection" => |m, a| { let mut l = Vec::new(); for n in ["p0s", "v0s", "p1s", "v1s"] { let v = du(m, a, n)?; l.push(points(m, &v)?); } a.prend("threshold"); let mut r = Vec::new(); for i in 0..l[0].len() { let p = |k: usize| l[k][i.min(l[k].len() - 1)]; let (p0, v0, p1, v1) = (p(0), p(1), p(2), p(3)); let n = vectoriel(v1, vectoriel(v0, v1)); let d = scalaire(v0, n); r.push(vecteur(if d.abs() < 1e-12 { p0 } else { plus(p0, fois(v0, scalaire(moins(p1, p0), n) / d)) })); } Ok(liste(r)) },
    "get_winding_number" => |m, a| { let v = du(m, a, "points")?; let l = points(m, &v)?; let mut t = 0.0; for (i, p) in l.iter().enumerate() { let q = l[(i + 1) % l.len()]; let mut d = geo::angle_de(q) - geo::angle_de(*p); d -= TAU * (d / TAU).round(); t += d; } reel(t / TAU) },
    "shoelace" => |m, a| { let l = trace_plane(m, a)?; reel(bords(l.len(), &l) / 2.0) },
    "shoelace_direction" => |m, a| { let l = trace_plane(m, a)?; Ok(texte(if bords(l.len(), &l) > 0.0 { "CW" } else { "CCW" })) },
    "cross" => |m, a| { let (u, v) = (trois(m, a, "v1")?, trois(m, a, "v2")?); Ok(vecteur(vectoriel(u, v))) },
    "cross2d" => |m, a| { let (u, v) = (trois(m, a, "a")?, trois(m, a, "b")?); reel(u[0] * v[1] - u[1] * v[0]) },
    "norm_squared" => |m, a| { let v = trois(m, a, "v")?; reel(scalaire(v, v)) },
    "cartesian_to_spherical" => |m, a| { let v = trois(m, a, "vec")?; let r = norme(v); Ok(vecteur(if r == 0.0 { O } else { [r, v[1].atan2(v[0]), (v[2] / r).acos()] })) },
    "spherical_to_cartesian" => |m, a| { let [r, t, p] = trois(m, a, "spherical")?; Ok(vecteur([r * t.cos() * p.sin(), r * t.sin() * p.sin(), r * p.cos()])) },
    "perpendicular_bisector" => |m, a| { let v = du(m, a, "line")?; let l = points(m, &v)?; let n = m.place_point(a, "norm_vector", [0.0, 0.0, 1.0])?; if l.len() != 2 { return m.faute("Deux points sont attendus."); } let (c, d) = (geo::entre(l[0], l[1], 0.5), vectoriel(moins(l[0], l[1]), n)); Ok(liste(vec![vecteur(plus(c, d)), vecteur(moins(c, d))])) },
    /* courbes de Bézier */
    "bezier_remap" => |m, a| {
        // Chaque courbe coupée en morceaux égaux, jusqu'au compte demandé.
        let (v, n) = (du(m, a, "bezier_tuples")?, du(m, a, "new_number_of_curves")?);
        let e = m.elements(&v)?;
        let n = m.compte(&n, 20_000)?;
        let mut r = Vec::new();
        for (k, c) in e.iter().enumerate() {
            let c = points(m, c)?;
            if c.len() != 4 { return m.faute("Une cubique a quatre points."); }
            let parts = n * (k + 1) / e.len() - n * k / e.len();
            for j in 0..parts { r.push(grille3(&geo::morceau(&c, j as f64 / parts as f64, (j + 1) as f64 / parts as f64))); }
        }
        Ok(liste(r))
    },
    "earclip_triangulation" => |m, a| {
        let (v, bouts) = (du(m, a, "verts")?, du(m, a, "ring_ends")?);
        let l = points(m, &v)?;
        let bouts = m.elements(&bouts)?.iter().map(|x| m.entier(x).map(|x| x.max(0) as usize)).collect::<Res<Vec<_>>>()?;
        if bouts.len() != 1 || bouts[0] > l.len() { return m.faute("earclip_triangulation découpe ici un seul contour, sans trou."); }
        Ok(liste(oreilles(&l[..bouts[0]]).into_iter().map(|x| Valeur::Ent(x as i64)).collect()))
    },
    "bezier" => |m, a| { let v = du(m, a, "points")?; points(m, &v)?; Ok(relie("__bezier", vec![v])) },
    "__bezier" => |m, a| { let v = du(m, a, "points")?; let l = points(m, &v)?; let t = du(m, a, "t")?; if let Some(t) = t.nombre() { return Ok(vecteur(casteljau(&l, t))); } let t = t.nombres().unwrap_or_default(); Ok(grille3(&t.iter().map(|t| casteljau(&l, *t)).collect::<Vec<_>>())) },
    "partial_bezier_points" => |m, a| { let v = du(m, a, "points")?; let l = points(m, &v)?; let (x, y) = (m.place_nombre(a, "a", 0.0)?, m.place_nombre(a, "b", 1.0)?); Ok(grille3(&part(&l, x, y))) },
    "split_bezier" => |m, a| { let v = du(m, a, "points")?; let l = points(m, &v)?; let (mut g, d) = coupe(&l, m.place_nombre(a, "t", 0.5)?); g.extend(d); Ok(grille3(&g)) },
    "subdivide_bezier" => |m, a| { let v = du(m, a, "points")?; let l = points(m, &v)?; let v = du(m, a, "n_divisions")?; let n = m.compte(&v, 5000)?.max(1); Ok(grille3(&(0..n).flat_map(|k| part(&l, k as f64 / n as f64, (k + 1) as f64 / n as f64)).collect::<Vec<_>>())) },
    "integer_interpolate" => |m, a| { let (x, y, t) = (m.place_nombre(a, "start", 0.0)?, m.place_nombre(a, "end", 1.0)?, m.place_nombre(a, "alpha", 0.0)?); if t >= 1.0 { return Ok(tuple(vec![Valeur::Ent(y as i64 - 1), Valeur::Reel(1.0)])); } if t <= 0.0 { return Ok(tuple(vec![Valeur::Ent(x as i64), Valeur::Ent(0)])); } let v = geo::mele(x, y, t).trunc(); Ok(tuple(vec![Valeur::Ent(v as i64), Valeur::Reel(((y - x) * t).rem_euclid(1.0))])) },
    "mid" => |m, a| { let (x, y) = (du(m, a, "start")?, du(m, a, "end")?); let s = m.opere(B::Plus, &x, &y, false)?; m.opere(B::Sur, &s, &Valeur::Reel(2.0), false) },
    "match_interpolate" => |m, a| { let mut l = [0.0; 5]; for (x, n) in l.iter_mut().zip(["new_start", "new_end", "old_start", "old_end", "old_value"]) { *x = m.place_nombre(a, n, 0.0)?; } if l[2] == l[3] { return m.faute("Division par zéro."); } reel(geo::mele(l[0], l[1], (l[4] - l[2]) / (l[3] - l[2]))) },
    "get_smooth_cubic_bezier_handle_points" => |m, a| { let v = du(m, a, "anchors")?; let l = points(m, &v)?; let c = geo::lisse(&l); let p = |k: usize| grille3(&c.chunks_exact(4).map(|c| c[k]).collect::<Vec<_>>()); Ok(tuple(vec![p(1), p(2)])) },
    "is_closed" => |m, a| { let v = du(m, a, "points")?; let l = points(m, &v)?; Ok(Valeur::Bool(l.len() > 1 && distance(l[0], l[l.len() - 1]) < 1e-6)) },
    "point_lies_on_bezier" => |m, a| { let p = trois(m, a, "point")?; let v = du(m, a, "control_points")?; let l = points(m, &v)?; a.prend("round_to"); Ok(Valeur::Bool(plus_pres(&l, p).1 < 1e-5)) },
    "proportions_along_bezier_curve_for_point" => |m, a| { let p = trois(m, a, "point")?; let v = du(m, a, "control_points")?; let l = points(m, &v)?; a.prend("round_to"); let (t, d) = plus_pres(&l, p); Ok(vecteur(if d < 1e-5 { vec![t] } else { Vec::new() })) },
    /* listes */
    "adjacent_n_tuples" => |m, a| { let v = du(m, a, "objects")?; let e = m.elements(&v)?; let k = du(m, a, "n")?; let k = m.compte(&k, 1000)?; Ok(liste((0..e.len()).map(|i| tuple((0..k).map(|j| e[(i + j) % e.len()].clone()).collect())).collect())) },
    "adjacent_pairs" => |m, a| { let v = du(m, a, "objects")?; let e = m.elements(&v)?; Ok(liste((0..e.len()).map(|i| tuple(vec![e[i].clone(), e[(i + 1) % e.len()].clone()])).collect())) },
    "all_elements_are_instances" => |m, a| { let v = du(m, a, "iterable")?; let c = du(m, a, "Class")?; for x in m.elements(&v)? { if !m.est_de(&x, &c)? { return Ok(Valeur::Bool(false)); } } Ok(Valeur::Bool(true)) },
    "concatenate_lists" => |m, a| { let mut r = Vec::new(); for v in std::mem::take(&mut a.p) { r.extend(m.elements(&v)?); } Ok(liste(r)) },
    "list_difference_update" => |m, a| { let (x, y) = (du(m, a, "l1")?, du(m, a, "l2")?); let (mut x, y) = (m.elements(&x)?, m.elements(&y)?); x.retain(|v| !y.iter().any(|w| v.egal(w))); Ok(liste(x)) },
    "list_update" => |m, a| { let (x, y) = (du(m, a, "l1")?, du(m, a, "l2")?); let (mut x, y) = (m.elements(&x)?, m.elements(&y)?); x.retain(|v| !y.iter().any(|w| v.egal(w))); x.extend(y); Ok(liste(x)) },
    "listify" => |m, a| { let v = du(m, a, "obj")?; Ok(liste(if matches!(v, Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Plage(_) | Valeur::Iter(_)) { m.elements(&v)? } else { vec![v] })) },
    "tuplify" => |m, a| { let v = du(m, a, "obj")?; Ok(tuple(if matches!(v, Valeur::Liste(_) | Valeur::Tuple(_) | Valeur::Plage(_) | Valeur::Iter(_)) { m.elements(&v)? } else { vec![v] })) },
    "make_even" => |m, a| { let (x, y) = (du(m, a, "iterable_1")?, du(m, a, "iterable_2")?); let (x, y) = (m.elements(&x)?, m.elements(&y)?); let n = x.len().max(y.len()); let f = |l: &[Valeur]| liste((0..n).map(|i| l[i * l.len() / n].clone()).collect()); Ok(tuple(vec![f(&x), f(&y)])) },
    "make_even_by_cycling" => |m, a| { let (x, y) = (du(m, a, "iterable_1")?, du(m, a, "iterable_2")?); let (x, y) = (m.elements(&x)?, m.elements(&y)?); let n = x.len().max(y.len()); let f = |l: &[Valeur]| liste((0..n).map(|i| l[i % l.len()].clone()).collect()); Ok(tuple(vec![f(&x), f(&y)])) },
    "remove_list_redundancies" => |m, a| { let v = du(m, a, "lst")?; let e = m.elements(&v)?; let mut r: Vec<Valeur> = Vec::new(); for x in e.into_iter().rev() { if !r.iter().any(|y| y.egal(&x)) { r.push(x); } } r.reverse(); Ok(liste(r)) },
    "remove_nones" => |m, a| { let v = du(m, a, "sequence")?; let mut e = m.elements(&v)?; e.retain(Valeur::vrai); Ok(liste(e)) },
    "resize_array" => |m, a| etale(m, a, |i, _, k| i % k),
    "resize_preserving_order" => |m, a| etale(m, a, |i, n, k| i * k / n),
    "stretch_array_to_length" => |m, a| etale(m, a, |i, n, k| (i as f64 * k as f64 / n as f64) as usize),
    "resize_with_interpolation" => |m, a| { let v = du(m, a, "nparray")?; let n = du(m, a, "length")?; let n = m.compte(&n, 1_000_000)?; let e = m.elements(&v)?; let mut r = Vec::new(); for i in 0..n { let x = if n < 2 { 0.0 } else { i as f64 * (e.len() - 1) as f64 / (n - 1) as f64 }; let k = (x as usize).min(e.len() - 1); r.push(mele_valeurs(m, &e[k], &e[(k + 1).min(e.len() - 1)], &Valeur::Reel(x - k as f64))?); } redonne(m, &v, r) },
    /* chemins d'une transformation */
    "straight_path" => |_, _| Ok(relie("__chemin", vec![Valeur::Reel(0.0), vecteur([0.0, 0.0, 1.0])])),
    "path_along_arc" => |m, a| { let t = m.place_nombre(a, "arc_angle", 0.0)?; let u = m.place_point(a, "axis", [0.0, 0.0, 1.0])?; Ok(relie("__chemin", vec![Valeur::Reel(t), vecteur(u)])) },
    "path_along_circles" => |m, a| { let t = m.place_nombre(a, "arc_angle", 0.0)?; a.prend("circles_centers"); let u = m.place_point(a, "axis", [0.0, 0.0, 1.0])?; Ok(relie("__chemin", vec![Valeur::Reel(t), vecteur(u)])) },
    "clockwise_path" => |_, _| Ok(relie("__chemin", vec![Valeur::Reel(-PI), vecteur([0.0, 0.0, 1.0])])),
    "counterclockwise_path" => |_, _| Ok(relie("__chemin", vec![Valeur::Reel(PI), vecteur([0.0, 0.0, 1.0])])),
    "spiral_path" => |m, a| { let t = m.place_nombre(a, "angle", 0.0)?; let u = m.place_point(a, "axis", [0.0, 0.0, 1.0])?; Ok(relie("__chemin", vec![Valeur::Reel(t), vecteur(u)])) },
    "__chemin" => |m, a| { let (t, u) = (m.place_nombre(a, "arc", 0.0)?, m.place_point(a, "axis", [0.0, 0.0, 1.0])?); let (p, q) = (du(m, a, "start_points")?, du(m, a, "end_points")?); let x = m.place_nombre(a, "alpha", 0.0)?; if let (Some(p), Some(q)) = (p.nombres().filter(|p| p.len() == 3), q.nombres().filter(|p| p.len() == 3)) { return Ok(vecteur(geo::sur_arc([p[0], p[1], p[2]], [q[0], q[1], q[2]], x, t, u))); } let (p, q) = (points(m, &p)?, points(m, &q)?); Ok(grille3(&p.iter().zip(&q).map(|(p, q)| geo::sur_arc(*p, *q, x, t, u)).collect::<Vec<_>>())) },
    /* suiveurs et décorateurs */
    "always" => |m, a| { let f = du(m, a, "method")?; let args = std::mem::take(&mut a.p); let noms = std::mem::take(&mut a.n); toujours(m, f, args, noms, false) },
    "f_always" => |m, a| { let f = du(m, a, "method")?; let args = std::mem::take(&mut a.p); let noms = std::mem::take(&mut a.n); toujours(m, f, args, noms, true) },
    "__toujours" => |m, a| { let (f, produit) = (a.p.remove(0), a.p.remove(0).vrai()); let n = m.compte(&a.p.remove(0), 100)?; let mut p: Vec<Valeur> = a.p.drain(..n).collect(); a.p.clear(); if produit { for x in &mut p { *x = m.rappelle(&x.clone(), Vec::new())?; } } m.appelle(&f, Args { p, n: std::mem::take(&mut a.n) })?; Ok(Valeur::Rien) },
    "override_animation" => |m, a| { let c = du(m, a, "animation_class")?; Ok(relie("__pose_marque", vec![texte("_override_animation"), c])) },
    "override_animate" => |m, a| { let f = du(m, a, "method")?; Ok(relie("__pose_animate", vec![f])) },
    "__pose_marque" => |m, a| { let (n, v) = (a.p.remove(0), a.p.remove(0)); let f = du(m, a, "func")?; let n = m.chaine(&n)?; m.pose_attribut(&f, &n, v)?; Ok(f) },
    // La méthode redéfinie garde l'adresse de l'animation écrite pour « .animate ».
    "__pose_animate" => |m, a| { let f = a.p.remove(0); let g = du(m, a, "animation_method")?; m.pose_attribut(&f, &"_override_animate".into(), g.clone())?; Ok(g) },
    "turn_animation_into_updater" => |m, a| { let v = du(m, a, "animation")?; let cycle = a.prend("cycle").is_some_and(|v| v.vrai()); a.nomme("delay"); suit_animation(m, &v, cycle) },
    "cycle_animation" => |m, a| { let v = du(m, a, "animation")?; suit_animation(m, &v, true) },
    "prepare_animation" => |m, a| { let v = du(m, a, "anim")?; Ok(Valeur::Anim(m.anime_de(&v)?)) },
    "tempconfig" => |_, a| { *a = Args::default(); Ok(Valeur::Module("contextlib")) },
    "register_font" => |m, a| { a.p.clear(); m.avise("Les textes gardent la police du moteur : « register_font » est sans effet."); let f = python::module("contextlib", "nullcontext").unwrap_or(Valeur::Rien); m.rappelle(&f, Vec::new()) },
    /* textes et matrices */
    "TexTemplate" => |m, a| { for v in std::mem::take(&mut a.p).into_iter().chain(std::mem::take(&mut a.n).into_iter().map(|x| x.1)) { if let Valeur::Texte(s) = &v { m.retient_commandes(s); } } Ok(Valeur::Module("TexTemplate")) },
    "index_labels" => |m, a| {
        let i = m.arg_objet(a, "mobject")?;
        let h = m.place_nombre(a, "label_height", 0.15)?;
        let (fond, large) = (m.arg_point_couleur(a, "background_stroke_color")?, m.arg_nombre(a, "background_stroke_width", 5.0)?);
        let mut l = Vec::new();
        for (k, j) in m.monde.o(i).enfants.clone().into_iter().enumerate() {
            let e = m.formule(&[k.to_string().into()], 48.0, false)?;
            m.habille(e, &mut Args { p: Vec::new(), n: a.n.clone() })?;
            let t = m.monde.taille(e)[1];
            m.monde.echelle(e, [h / t.max(1e-9); 3], O);
            m.monde.va(e, m.monde.centre(j));
            let s = crate::scene::objet::Lisere { teinte: fond, epaisseur: large, opacite: 1.0 };
            m.monde.styles(e, |x| x.lisere = Some(s));
            l.push(e);
        }
        a.n.clear();
        Ok(Valeur::Objet(m.groupe(l)))
    },
    "print_family" => |m, a| { let i = m.arg_objet(a, "mobject")?; fn dit(m: &mut Machine, i: usize, n: usize, s: &mut String) { let o = m.monde.o(i); s.push_str(&format!("{}{} {i}\n", "   ".repeat(n), o.famille.as_ref().map_or(o.classe.to_string(), |c| c.nom.to_string()))); for j in o.enfants.clone() { dit(m, j, n + 1, s); } } let mut s = String::new(); dit(m, i, 0, &mut s); m.imprime(s.trim_end()); Ok(Valeur::Rien) },
    "matrix_to_tex_string" => |m, a| { let v = du(m, a, "matrix")?; let mut r = Vec::new(); for l in m.elements(&v)? { let e = if matches!(l, Valeur::Texte(_)) || l.nombre().is_some() { vec![l] } else { m.elements(&l)? }; r.push(e.iter().map(Valeur::montre).collect::<Vec<_>>().join(" & ")); } Ok(texte(format!("\\left[ \\begin{{array}}{{c}} {} \\end{{array}} \\right]", r.join(" \\\\ ")))) },
    "matrix_to_mobject" => |m, a| { let v = du(m, a, "matrix")?; m.appelle(&Valeur::Interne("Matrix".into()), Args { p: vec![v], n: std::mem::take(&mut a.n) }) },
    "get_det_text" => |m, a| {
        let i = m.arg_objet(a, "matrix")?;
        let d = a.prend("determinant");
        let fond = a.prend("background_rect").is_some_and(|v| v.vrai());
        a.prend("initial_scale_factor");
        let e = m.formule(&["(".into(), ")".into()], 48.0, false)?;
        let par = m.monde.o(e).enfants.clone();
        let (h, l) = (m.monde.taille(i)[1], m.monde.taille(par[0])[1]);
        for (p, d) in par.iter().zip([-1.0, 1.0]) { m.monde.echelle(*p, [h * 1.1 / l; 3], O); m.a_cote(*p, i, [d, 0.0, 0.0], 0.1, O); }
        let t = m.formule(&["det".into()], 60.0, true)?;
        m.a_cote(t, par[0], [-1.0, 0.0, 0.0], 0.1, O);
        let mut l = vec![t, par[0], par[1]];
        if let Some(d) = d.filter(|d| !matches!(d, Valeur::Rien)) { let q = m.formule(&["=".into()], 48.0, false)?; m.a_cote(q, par[1], [1.0, 0.0, 0.0], 0.2, O); let x = m.formule(&[d.montre().into()], 48.0, false)?; m.a_cote(x, q, [1.0, 0.0, 0.0], 0.2, O); l.extend([q, x]); }
        let g = m.groupe(l);
        if fond { m.methode_moteur(g, "add_background_rectangle", Args::default())?; }
        Ok(Valeur::Objet(g))
    },
];

/// Point d'une courbe le plus proche d'un autre : (part de la courbe, distance).
fn plus_pres(l: &[P3], p: P3) -> (f64, f64) {
    let d = |t: f64| distance(casteljau(l, t), p);
    let (mut t, _) = (0..=200).map(|k| f64::from(k) / 200.0).map(|t| (t, d(t))).min_by(|a, b| a.1.total_cmp(&b.1)).unwrap_or((0.0, f64::MAX));
    let mut pas = 0.005;
    for _ in 0..60 { for x in [(t - pas).max(0.0), (t + pas).min(1.0)] { if d(x) < d(t) { t = x; } } pas *= 0.7; }
    (t, d(t))
}
/// Une méthode rappelée à chaque instant, avec les mêmes valeurs ou des valeurs recalculées.
fn toujours(m: &mut Machine, f: Valeur, args: Vec<Valeur>, noms: Vec<(Rc<str>, Valeur)>, produit: bool) -> Res<Valeur> {
    let Valeur::Methode(x) = &f else { return m.faute("« always » attend la méthode d'un objet : always(point.next_to, carre, UP).") };
    let i = m.objet(&x.0)?;
    let mut p = vec![f.clone(), Valeur::Bool(produit), Valeur::Ent(args.len() as i64)];
    p.extend(args);
    let g = Valeur::Liee(Rc::new((dans("__toujours"), p, noms)));
    m.rappelle(&g, vec![Valeur::Objet(i)])?;
    m.monde.m(i).suiveurs.push((g, false));
    Ok(Valeur::Objet(i))
}
/// L'animation se joue pendant que la scène continue : son objet la porte comme un suiveur.
fn suit_animation(m: &mut Machine, v: &Valeur, cycle: bool) -> Res<Valeur> {
    let a = m.anime_de(v)?;
    let mut l = Vec::new();
    a.concernes(&mut l);
    let Some(i) = a.objet.or_else(|| l.first().map(|x| x.0)) else { return m.faute("Cette animation n'a pas d'objet à suivre.") };
    let temps = m.vierge("ValueTracker", Vec::new());
    let temps = m.monde.ajoute(temps);
    let g = Valeur::Liee(Rc::new((dans("__joue_animation"), vec![Valeur::Anim(a), Valeur::Bool(cycle), Valeur::Objet(temps)], Vec::new())));
    m.pose_attribut_de(i, "_temps", Valeur::Objet(temps));
    m.monde.m(i).suiveurs.push((g, true));
    Ok(Valeur::Objet(i))
}

static CACHES: &[Native] = natives![
    "__joue_animation" => |m, a| {
        let (v, cycle, t) = (a.p.remove(0), a.p.remove(0).vrai(), a.p.remove(0));
        let (i, dt) = (m.objet(&a.p.remove(0))?, a.p.pop().and_then(|x| x.nombre()).unwrap_or(0.0));
        let (Valeur::Anim(g), Valeur::Objet(t)) = (&v, t) else { return Ok(Valeur::Rien) };
        let temps = m.monde.o(t).valeur + dt;
        m.monde.m(t).valeur = temps;
        let d = g.duree.max(1e-6);
        // La position de départ est gardée : chaque image repart d'elle.
        let depart = match m.attr(i, "_depart") { Some(Valeur::Objet(x)) => x, _ => { let c = m.monde.copie(i); m.pose_attribut_de(i, "_depart", Valeur::Objet(c)); c } };
        let u = if cycle { (temps / d).rem_euclid(1.0) } else { (temps / d).min(1.0) };
        let gardes = (m.monde.o(i).suiveurs.clone(), m.monde.o(i).attributs.clone());
        m.monde.devient(i, depart);
        { let o = m.monde.m(i); (o.suiveurs, o.attributs) = gardes; }
        let p = m.prepare(g)?;
        m.joue(&p, u)?;
        if !cycle && temps >= d { let l = &mut m.monde.m(i).suiveurs; l.retain(|x| !matches!(&x.0, Valeur::Liee(f) if matches!(&f.0, Valeur::Native(n) if n.nom == "__joue_animation"))); }
        Ok(Valeur::Rien)
    },
];

fn dans(n: &str) -> Valeur { OUTILS.iter().chain(CACHES).find(|x| x.nom == n).map_or(Valeur::Rien, Valeur::Native) }
/// Un polygone simple découpé en triangles, oreille par oreille.
fn oreilles(l: &[P3]) -> Vec<usize> {
    let croix = |a: P3, b: P3, c: P3| (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
    let aire: f64 = (0..l.len()).map(|k| { let (p, q) = (l[k], l[(k + 1) % l.len()]); p[0] * q[1] - q[0] * p[1] }).sum();
    let mut reste: Vec<usize> = if aire >= 0.0 { (0..l.len()).collect() } else { (0..l.len()).rev().collect() };
    let mut r = Vec::new();
    while reste.len() > 2 {
        let n = reste.len();
        let coin = |k: usize| [reste[(k + n - 1) % n], reste[k], reste[(k + 1) % n]];
        let libre = |k: usize| { let [a, b, c] = coin(k).map(|i| l[i]); croix(a, b, c) > 0.0 && !reste.iter().any(|i| !coin(k).contains(i) && croix(a, b, l[*i]) >= 0.0 && croix(b, c, l[*i]) >= 0.0 && croix(c, a, l[*i]) >= 0.0) };
        let k = (0..n).find(|k| libre(*k)).unwrap_or(0);
        r.extend(coin(k));
        reste.remove(k);
    }
    r
}
/// La courbe d'un tracé, en fonction de sa part.
pub fn courbe(c: &[P3]) -> Valeur { relie("__bezier", vec![grille3(c)]) }
/// Une fonction utilitaire de Manim, ou l'un de ses petits modules.
pub fn cherche(n: &str) -> Option<Valeur> {
    if n.starts_with("__") { return None; }
    if let Some(m) = ["LineJointType", "CapStyleType", "DefaultSectionType", "TexTemplateLibrary", "TexFontTemplates", "XKCD", "X11", "SVGNAMES", "DVIPSNAMES", "BS381", "AS2700"].into_iter().find(|x| *x == n) { return Some(Valeur::Module(m)); }
    match n {
        "RESAMPLING_ALGORITHMS" => return Some(dico(["nearest", "none", "lanczos", "antialias", "bilinear", "linear", "bicubic", "cubic", "box", "hamming"].map(|x| (texte(x), texte(x))).to_vec())),
        "Section" => return Some(Valeur::Module("DefaultSectionType")),
        "logger" | "console" => return Some(Valeur::Module("logger")),
        _ => {}
    }
    match dans(n) { Valeur::Rien => None, v => Some(v) }
}
/// Les noms à montrer dans la référence du guide.
pub fn noms() -> Vec<&'static str> { let mut l: Vec<_> = OUTILS.iter().map(|x| x.nom).filter(|n| !n.starts_with("__")).chain(["LineJointType", "CapStyleType", "TexTemplateLibrary", "TexFontTemplates", "XKCD", "X11", "SVGNAMES", "DVIPSNAMES", "RESAMPLING_ALGORITHMS", "DefaultSectionType"]).collect(); l.sort_unstable(); l }

/// Ce que contient l'un de ces modules.
pub fn module(m: &str, n: &str) -> Option<Valeur> {
    let table = |t: &[(&str, u32)]| t.iter().find(|x| x.0 == n.to_uppercase().replace(['_', ' '], "").replace("GREY", "GRAY")).map(|x| Valeur::Couleur(de_code(x.1)));
    match m {
        "LineJointType" | "CapStyleType" => matches!(n, "AUTO" | "ROUND" | "BEVEL" | "MITER" | "BUTT" | "SQUARE").then(|| texte(n)),
        "DefaultSectionType" => Some(texte(n)),
        "TexTemplateLibrary" | "TexFontTemplates" => Some(Valeur::Module("TexTemplate")),
        "XKCD" => table(XKCD).or_else(|| table(SVG)),
        "SVGNAMES" | "X11" => table(SVG),
        "DVIPSNAMES" => table(DVIPS),
        _ => None,
    }
}

impl Machine {
    pub fn arg_point_couleur(&mut self, a: &mut Args, nom: &str) -> Res<Couleur> { match a.nomme(nom) { Some(Valeur::Rien) | None => Ok(self.fond), Some(v) => self.couleur(&v) } }
    /// Relève « \newcommand », « \def » et « \DeclareMathOperator ».
    pub fn retient_commandes(&mut self, s: &str) {
        let groupe = |s: &str| -> Option<(String, usize)> { let d = s.find('{')?; if !s[..d].trim().is_empty() { return None; } let mut p = 0; for (i, c) in s[d..].char_indices() { match c { '{' => p += 1, '}' => { p -= 1; if p == 0 { return Some((s[d + 1..d + i].to_string(), d + i + 1)); } } _ => {} } } None };
        let mut reste = s;
        while let Some(i) = reste.find('\\') {
            reste = &reste[i + 1..];
            let mot: String = reste.chars().take_while(char::is_ascii_alphabetic).collect();
            if !matches!(&*mot, "newcommand" | "renewcommand" | "providecommand" | "def" | "DeclareMathOperator") { continue; }
            reste = reste[mot.len()..].trim_start_matches('*').trim_start();
            let nom = if reste.starts_with('{') { let Some((g, n)) = groupe(reste) else { break }; reste = &reste[n..]; g } else { let g: String = std::iter::once('\\').chain(reste.trim_start_matches('\\').chars().take_while(char::is_ascii_alphabetic)).collect(); reste = &reste[g.len().min(reste.len())..]; g };
            let mut args = 0;
            if let Some(r) = reste.trim_start().strip_prefix('[') { args = r.chars().next().and_then(|c| c.to_digit(10)).unwrap_or(0) as usize; reste = &r[r.find(']').map_or(r.len(), |k| k + 1)..]; }
            if mot == "def" { while let Some(r) = reste.strip_prefix('#') { args += 1; reste = &r[1.min(r.len())..]; } }
            let Some((corps, n)) = groupe(reste) else { break };
            reste = &reste[n..];
            let nom = nom.trim().trim_start_matches('\\').to_string();
            let corps = if mot == "DeclareMathOperator" { format!("\\operatorname{{{corps}}}") } else { corps };
            if !nom.is_empty() { self.commandes.retain(|x| x.0 != nom); self.commandes.push((nom, args, corps)); }
        }
    }
    /// Remplace les commandes de l'auteur par ce qu'elles veulent dire.
    pub fn developpe(&self, s: &str) -> Option<String> {
        if self.commandes.is_empty() || !s.contains('\\') { return None; }
        let (mut s, mut change) = (s.to_string(), false);
        for _ in 0..12 {
            let mut fait = false;
            let mut r = String::new();
            let mut reste = s.as_str();
            while let Some(i) = reste.find('\\') {
                r.push_str(&reste[..i]);
                let mot: String = reste[i + 1..].chars().take_while(char::is_ascii_alphabetic).collect();
                let apres = &reste[i + 1 + mot.len()..];
                if mot.is_empty() { let n = apres.chars().next().map_or(0, char::len_utf8); r.push_str(&reste[i..i + 1 + n]); reste = &apres[n..]; continue; }
                let Some((_, n, corps)) = self.commandes.iter().find(|x| x.0 == mot) else { r.push_str(&reste[i..i + 1 + mot.len()]); reste = apres; continue };
                let mut suite = apres;
                let mut corps = corps.clone();
                for k in 1..=*n {
                    let t = suite.trim_start();
                    let (g, l) = if t.starts_with('{') { let mut p = 0; let f = t.char_indices().find(|(_, c)| { match c { '{' => p += 1, '}' => p -= 1, _ => {} } p == 0 }).map_or(t.len() - 1, |x| x.0); (&t[1..f], f + 1) } else { let n = t.chars().next().map_or(0, char::len_utf8); (&t[..n], n) };
                    corps = corps.replace(&format!("#{k}"), g);
                    suite = &t[l..];
                }
                // « \R x » : le nom ne doit pas se coller à la lettre qui suit.
                r.push('{');
                r.push_str(&corps);
                r.push('}');
                reste = suite;
                fait = true;
            }
            r.push_str(reste);
            s = r;
            if !fait { break; }
            change = true;
        }
        change.then_some(s)
    }
    /// Méthodes d'une couleur.
    pub fn methode_couleur(&mut self, c: Couleur, n: &str, a: &mut Args) -> Res<Option<Valeur>> {
        Ok(Some(match n {
            "to_rgba" | "to_rgba_with_alpha" => vecteur(vec![c[0].into(), c[1].into(), c[2].into(), self.place_nombre(a, "alpha", 1.0)?]),
            "to_int_rgb" | "to_int_rgba" => { let mut l: Vec<Valeur> = c.map(|x| Valeur::Ent((x * 255.0).round() as i64)).to_vec(); if n.ends_with('a') { l.push(Valeur::Ent(255)); } tuple(l) }
            "to_integer" => Valeur::Ent(c.iter().fold(0, |s, x| s * 256 + (x * 255.0).round() as i64)),
            "to_hsv" => vecteur(tsl(c)),
            "opacity" => { a.p.clear(); self.avise("Une couleur n'a pas d'opacité dans ce moteur : réglez celle de l'objet."); Valeur::Couleur(c) }
            "contrasting" => { a.p.clear(); a.n.clear(); let l = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]; Valeur::Couleur(if l > 0.5 { [0.0; 3] } else { [1.0; 3] }) }
            "into" => Valeur::Couleur(c),
            _ => return Ok(None),
        }))
    }
}
/// « ManimColor.from_rgb(…) » : ce qui fabrique une couleur.
pub static FABRIQUES: &[Native] = natives![
    "from_rgb" => |m, a| { let v = du(m, a, "rgb")?; m.appelle(&Valeur::Interne("rgb_to_color".into()), Args::place(vec![v])) },
    "from_rgba" => |m, a| { let v = du(m, a, "rgba")?; m.appelle(&dans("rgba_to_color"), Args::place(vec![v])) },
    "from_hex" => |m, a| { let v = du(m, a, "hex_str")?; a.prend("alpha"); Ok(Valeur::Couleur(m.couleur(&v)?)) },
    "from_hsv" => |m, a| { let v = du(m, a, "hsv")?; a.prend("alpha"); m.appelle(&dans("HSV"), Args::place(vec![v])) },
    "parse" => |m, a| { let v = du(m, a, "color")?; a.prend("alpha"); Ok(Valeur::Couleur(m.couleur(&v)?)) },
];
pub fn fabrique(n: &str) -> Option<Valeur> { FABRIQUES.iter().find(|x| x.nom == n).map(Valeur::Native) }

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_couleurs_svg_se_cherchent_par_moities() {
        assert!(SVG.windows(2).all(|w| w[0].0 < w[1].0));
        assert_eq!(couleur_svg("tomato"), Some(de_code(0xFF6347)));
        assert_eq!(couleur_svg("DarkGrey"), Some(de_code(0xA9A9A9)));
    }
    #[test]
    fn teinte_saturation_valeur_reviennent_a_la_couleur() {
        for n in ["#FC6255", "#58C4DD", "#83C167", "#000000", "#FFFFFF", "#D147BD"] {
            let c = crate::couleurs::hexa(n).unwrap();
            let d = de_tsl(tsl(c));
            assert!((0..3).all(|i| (c[i] - d[i]).abs() < 1e-5), "{n} : {c:?} {d:?}");
        }
    }
    #[test]
    fn une_courbe_coupee_passe_par_les_memes_points() {
        let l = [[0.0, 0.0, 0.0], [1.0, 2.0, 0.0], [3.0, 2.0, 0.0], [4.0, 0.0, 0.0]];
        let p = part(&l, 0.2, 0.7);
        for k in 0..=10 { let t = f64::from(k) / 10.0; assert!(distance(casteljau(&p, t), geo::bezier(&l, 0.2 + 0.5 * t)) < 1e-9); }
        assert!((plus_pres(&l, geo::bezier(&l, 0.37)).0 - 0.37).abs() < 1e-3);
    }
}
