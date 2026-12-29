//! Image fixe en SVG : affiche d'une scène, contrôle visuel et tests.
use super::liste::{Liste, TETE};
use std::fmt::Write;

fn nombre(s: &mut String, x: f32) { let y = (x * 100.0).round() / 100.0; let _ = write!(s, "{}", if y == 0.0 { 0.0 } else { y }); }
fn teinte(c: &[f32]) -> String { let x = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8; format!("#{:02x}{:02x}{:02x}", x(c[0]), x(c[1]), x(c[2])) }
fn attribut(s: &mut String, nom: &str, x: f32) { let _ = write!(s, " {nom}=\""); nombre(s, x); s.push('"'); }

/// Un halo est une pile de traits de plus en plus fins et présents  ; moteur.js les dessine de même.
pub const HALOS: usize = 12;
pub fn halo(k: usize) -> (f32, f32) { let x = (k + 1) as f32 / HALOS as f32; (1.0 - k as f32 / HALOS as f32, 0.3 * x * x) }

pub fn svg(l: &Liste) -> String {
    let (w, h) = (l.l as f32, l.h as f32);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\"><rect width=\"{w}\" height=\"{h}\" fill=\"{}\"/>", teinte(&l.fond));
    let f = &l.flux;
    let mut i = 0;
    while i < f.len() {
        let t = &f[i..i + TETE];
        let fin = i + TETE + t[10] as usize;
        if t[0] == -2.0 { s.push_str("</g>"); i = fin; continue; }
        let mut k = i + TETE;
        let (mut trait_, mut fond) = (teinte(&t[1..4]), teinte(&t[5..8]));
        if f[k] == 5.0 {
            let g = &f[k + 1..k + 13];
            // Le nom vient du contenu : deux images d'une même page peuvent porter le même dégradé sans se gêner.
            let mut pente = |lettre: char, depart: &str, arrivee: &str, parts: [f32; 2]| {
                let cle = g.iter().flat_map(|x| x.to_bits().to_le_bytes()).chain(depart.bytes()).fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
                let _ = write!(s, "<linearGradient id=\"{lettre}{cle:x}\" gradientUnits=\"userSpaceOnUse\"");
                for (n, x) in ["x1", "y1", "x2", "y2"].iter().zip(g) { attribut(&mut s, n, *x); }
                s.push('>');
                for (o, c, p) in [(0, depart, parts[0]), (1, arrivee, parts[1])] { let _ = write!(s, "<stop offset=\"{o}\" stop-color=\"{c}\""); if p < 1.0 { attribut(&mut s, "stop-opacity", p); } s.push_str("/>"); }
                s.push_str("</linearGradient>");
                format!("url(#{lettre}{cle:x})")
            };
            if t[0] > 0.0 { trait_ = pente('t', &trait_, &teinte(&g[4..7]), [1.0; 2]); }
            if t[8] > 0.0 { fond = pente('f', &fond, &teinte(&g[7..10]), [g[10], g[11]]); }
            k += 13;
        }
        let lueur = if f[k] == 6.0 { k += 3; Some((f[k - 2], f[k - 1])) } else { None };
        let mut d = String::new();
        while k < fin {
            let (lettre, n) = match f[k] as u8 { 1 => ('M', 2), 2 => ('L', 2), 3 => ('C', 6), _ => ('Z', 0) };
            d.push(lettre);
            for j in 0..n { if j > 0 { d.push(' '); } nombre(&mut d, f[k + 1 + j]); }
            k += 1 + n;
        }
        if t[0] == -1.0 {
            let cle = d.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
            let _ = write!(s, "<clipPath id=\"c{cle:x}\"><path d=\"{d}\"/></clipPath><g clip-path=\"url(#c{cle:x})\">");
            i = fin;
            continue;
        }
        if let Some((large, force)) = lueur {
            let (c, op) = if t[0] > 0.0 { (&trait_, t[4]) } else { (&fond, t[8]) };
            let _ = write!(s, "<g fill=\"none\" stroke=\"{c}\" stroke-linejoin=\"round\" stroke-linecap=\"round\">");
            for j in 0..HALOS { let (part, a) = halo(j); let _ = write!(s, "<path d=\"{d}\""); attribut(&mut s, "stroke-width", t[0] + large * part); let _ = write!(s, " stroke-opacity=\"{:.4}\"/>", a * force * op); }
            s.push_str("</g>");
        }
        let _ = write!(s, "<path d=\"{d}\"");
        if t[8] > 0.0 { let _ = write!(s, " fill=\"{fond}\""); if t[8] < 1.0 { attribut(&mut s, "fill-opacity", t[8]); } } else { s.push_str(" fill=\"none\""); }
        if t[0] > 0.0 { let _ = write!(s, " stroke=\"{trait_}\""); attribut(&mut s, "stroke-width", t[0]); s.push_str(" stroke-linejoin=\"round\""); if t[4] < 1.0 { attribut(&mut s, "stroke-opacity", t[4]); } if t[9] > 0.0 { s.push_str(" stroke-linecap=\"round\""); } }
        s.push_str("/>");
        i = fin;
    }
    s.push_str("</svg>");
    s
}
