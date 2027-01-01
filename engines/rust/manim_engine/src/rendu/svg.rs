//! Image fixe en SVG : affiche d'une scène, contrôle visuel et tests.
use super::images::{CADRE_GRAINS, GRAINS, IMAGE, UN_GRAIN};
use super::liste::{Liste, NUANCE, PENTE, TETE};
use super::mosaique::{FIN, MOSAIQUE};
use super::toiles::{CARRE, contour};
use std::fmt::Write;

fn nombre(s: &mut String, x: f32) { let y = (x * 100.0).round() / 100.0; let _ = write!(s, "{}", if y == 0.0 { 0.0 } else { y }); }
fn teinte(c: &[f32]) -> String { let x = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8; format!("#{:02x}{:02x}{:02x}", x(c[0]), x(c[1]), x(c[2])) }
fn attribut(s: &mut String, nom: &str, x: f32) { let _ = write!(s, " {nom}=\""); nombre(s, x); s.push('"'); }

/// Un halo est une pile de traits de plus en plus fins et présents  ; moteur.js les dessine de même.
pub const HALOS: usize = 12;
pub fn halo(k: usize) -> (f32, f32) { let x = (k + 1) as f32 / HALOS as f32; (1.0 - k as f32 / HALOS as f32, 0.3 * x * x) }

/// Un carré de surface lisse : une teinte, ses lignes et la part du contour qu'il porte.
fn carre(s: &mut String, f: &[f32]) {
    let c = contour(f);
    let point = |s: &mut String, p: [f32; 2]| { nombre(s, p[0]); s.push(' '); nombre(s, p[1]); };
    s.push_str("<path d=\"M");
    for (k, p) in c.iter().enumerate() { if k > 0 { s.push('L'); } point(s, *p); }
    let _ = write!(s, "Z\" fill=\"{}\"", teinte(&f[1..4]));
    if f[4] < 0.995 { attribut(s, "fill-opacity", f[4]); } else { let _ = write!(s, " stroke=\"{}\" stroke-width=\"0.6\"", teinte(&f[1..4])); }
    s.push_str("/>");
    let x = &f[TETE + 16..];
    for (bit, demi) in [(4, x[0]), (0, f[9])] { for k in 0..4 {
        if x[1] as u32 >> (bit + k) & 1 == 0 || demi <= 0.0 { continue; }
        s.push_str("<path d=\"M");
        point(s, c[k]);
        s.push('L');
        point(s, c[(k + 1) % 4]);
        let _ = write!(s, "\" stroke=\"{}\" stroke-linecap=\"round\"", teinte(&x[2..5]));
        attribut(s, "stroke-width", 2.0 * demi);
        attribut(s, "stroke-opacity", x[5]);
        s.push_str("/>");
    } }
}

/// L'image d'un champ, en PNG dans le SVG, posée sur trois de ses coins : la perspective, s'il y en a une, y est approchée.
fn image(s: &mut String, f: &[f32], pixels: &[u8]) {
    let (l, h, debut) = (f[2] as usize, f[3] as usize, 4 * f[4] as usize);
    let c = |k: usize| [f[TETE + 3 * k], f[TETE + 3 * k + 1]];
    let (a, b, d) = (c(0), c(1), c(3));
    let _ = write!(s, "<image width=\"{l}\" height=\"{h}\" preserveAspectRatio=\"none\" transform=\"matrix({} {} {} {} {} {})\"", (b[0] - a[0]) / l as f32, (b[1] - a[1]) / l as f32, (d[0] - a[0]) / h as f32, (d[1] - a[1]) / h as f32, a[0], a[1]);
    if f[1] < 1.0 { attribut(s, "opacity", f[1]); }
    let _ = write!(s, " href=\"data:image/png;base64,{}\"/>", base64(&png(&pixels[debut..debut + 4 * l * h], l, h)));
}
/// Des grains : un tracé par teinte ; une bille porte en plus un reflet.
fn grains(s: &mut String, f: &[f32]) {
    let l: Vec<&[f32]> = f[TETE + CADRE_GRAINS..].chunks_exact(UN_GRAIN).collect();
    let rond = |s: &mut String, x: f32, y: f32, r: f32| { s.push('M'); nombre(s, x - r); s.push(' '); nombre(s, y); for d in [2.0 * r, -2.0 * r] { s.push('a'); for (n, v) in [r, r, 0.0, 1.0, 0.0, d, 0.0].iter().enumerate() { if n > 0 { s.push(' '); } nombre(s, *v); } } s.push('Z'); };
    let _ = write!(s, "<g{}>", if f[1] < 1.0 { format!(" opacity=\"{:.3}\"", f[1]) } else { String::new() });
    let mut i = 0;
    while i < l.len() {
        let mut j = i;
        while j < l.len() && l[j][3..] == l[i][3..] { j += 1; }
        let c = l[i][3] as u32;
        s.push_str("<path d=\"");
        for g in &l[i..j] { rond(s, g[0], g[1], g[2]); }
        let _ = write!(s, "\" fill=\"#{c:06x}\"");
        if l[i][4] < 1.0 { attribut(s, "fill-opacity", l[i][4]); }
        s.push_str("/>");
        if f[2] > 0.0 { s.push_str("<path d=\""); for g in &l[i..j] { rond(s, g[0] - 0.3 * g[2], g[1] - 0.35 * g[2], 0.35 * g[2]); } s.push_str("\" fill=\"#ffffff\" fill-opacity=\"0.35\"/>"); }
        i = j;
    }
    s.push_str("</g>");
}
/// Un PNG sans compression : court à écrire, exact, et lu partout.
fn png(rvba: &[u8], l: usize, h: usize) -> Vec<u8> {
    let table: Vec<u32> = (0..256u32).map(|n| (0..8).fold(n, |c, _| if c & 1 == 1 { 0xedb8_8320 ^ c >> 1 } else { c >> 1 })).collect();
    let bloc = |r: &mut Vec<u8>, nom: &[u8], d: &[u8]| {
        r.extend((d.len() as u32).to_be_bytes());
        let debut = r.len();
        r.extend(nom);
        r.extend(d);
        let crc = !r[debut..].iter().fold(!0u32, |c, b| table[((c ^ u32::from(*b)) & 255) as usize] ^ c >> 8);
        r.extend(crc.to_be_bytes());
    };
    let brut: Vec<u8> = rvba.chunks_exact(4 * l).flat_map(|x| std::iter::once(0).chain(x.iter().copied())).collect();
    let mut z = vec![0x78, 0x01];
    let n = brut.len().div_ceil(65_535);
    for (k, x) in brut.chunks(65_535).enumerate() { z.push(u8::from(k + 1 == n)); z.extend((x.len() as u16).to_le_bytes()); z.extend((!(x.len() as u16)).to_le_bytes()); z.extend(x); }
    let (a, b) = brut.iter().fold((1u32, 0u32), |(a, b), x| { let a = (a + u32::from(*x)) % 65_521; (a, (b + a) % 65_521) });
    z.extend((b << 16 | a).to_be_bytes());
    let mut r = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut tete = Vec::new();
    tete.extend((l as u32).to_be_bytes());
    tete.extend((h as u32).to_be_bytes());
    tete.extend([8, 6, 0, 0, 0]);
    bloc(&mut r, b"IHDR", &tete);
    bloc(&mut r, b"IDAT", &z);
    bloc(&mut r, b"IEND", &[]);
    r
}
fn base64(d: &[u8]) -> String {
    const L: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut s = String::with_capacity(d.len().div_ceil(3) * 4);
    for c in d.chunks(3) { let n = u32::from(c[0]) << 16 | u32::from(c.get(1).copied().unwrap_or(0)) << 8 | u32::from(c.get(2).copied().unwrap_or(0)); for k in 0..4 { if k > c.len() { s.push('='); } else { s.push(L[(n >> (18 - 6 * k) & 63) as usize] as char); } } }
    s
}

/// Un trait dont la teinte suit le chemin, en soixante-quatre morceaux au plus. Chacun commence une commande plus tôt et couvre la
/// fin du précédent : rien ne se voit entre eux. L'opacité, si elle change, vient d'un masque fait des mêmes morceaux, en gris.
fn le_long(s: &mut String, t: &[f32], teintes: &[f32], f: &[f32]) {
    if t[0] <= 0.0 { return; }
    let (mut commandes, mut k): (Vec<&[f32]>, usize) = (Vec::new(), 0);
    while k < f.len() { let n = match f[k] as u8 { 1 | 2 => 3, 3 => 7, _ => 1 }; commandes.push(&f[k..k + n]); k += n; }
    let nb = teintes.len() / 4 - 1;
    let a = |x: f32| { let u = x * nb as f32; let j = (u as usize).min(nb - 1); let (p, q) = (&teintes[4 * j..], &teintes[4 * j + 4..]); [0, 1, 2, 3].map(|c| p[c] + (q[c] - p[c]) * (u - j as f32)) };
    let par = commandes.len().div_ceil(64).max(1);
    let morceaux = |s: &mut String, large: f32, masque: bool| for j in (0..commandes.len()).step_by(par) {
        let c = a(((j as f32 + par as f32 / 2.0) / commandes.len() as f32).min(1.0));
        let (debut, fin) = (j.saturating_sub(1), (j + par).min(commandes.len()));
        s.push_str("<path d=\"");
        for (n, x) in commandes[debut..fin].iter().enumerate() {
            // Le morceau part de la fin de la commande qui le précède.
            if n == 0 && x[0] > 1.0 && let Some(q) = commandes[..debut].iter().rev().find(|q| q.len() > 2) { s.push('M'); nombre(s, q[q.len() - 2]); s.push(' '); nombre(s, q[q.len() - 1]); }
            s.push(match x[0] as u8 { 1 => 'M', 2 => 'L', 3 => 'C', _ => 'Z' });
            for (n, v) in x[1..].iter().enumerate() { if n > 0 { s.push(' '); } nombre(s, *v); }
        }
        let _ = write!(s, "\" stroke=\"{}\"", teinte(&if masque { [c[3] * t[4]; 3] } else { [c[0], c[1], c[2]] }));
        attribut(s, "stroke-width", large);
        s.push_str("/>");
    };
    let bouts = ["", " stroke-linecap=\"round\"", " stroke-linecap=\"square\"", ""][usize::from(t[9] as u8 & 3)];
    if teintes.chunks_exact(4).all(|c| c[3] * t[4] >= 0.99) {
        let _ = write!(s, "<g fill=\"none\" stroke-linejoin=\"round\"{bouts}>");
        morceaux(s, t[0], false);
    } else {
        let cle = f.iter().chain(teintes).flat_map(|x| x.to_bits().to_le_bytes()).fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
        let _ = write!(s, "<mask id=\"m{cle:x}\" maskUnits=\"userSpaceOnUse\" x=\"0\" y=\"0\" width=\"100%\" height=\"100%\"><g fill=\"none\" stroke-linejoin=\"round\"{bouts}>");
        morceaux(s, t[0], true);
        let _ = write!(s, "</g></mask><g fill=\"none\" stroke-linejoin=\"round\" stroke-linecap=\"round\" mask=\"url(#m{cle:x})\">");
        morceaux(s, t[0] + 2.0, false);
    }
    s.push_str("</g>");
}
pub fn svg(l: &Liste) -> String {
    let (w, h) = (l.l as f32, l.h as f32);
    let mut s = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 {w} {h}\" width=\"{w}\" height=\"{h}\"><rect width=\"{w}\" height=\"{h}\" fill=\"{}\"/>", teinte(&l.fond));
    let f = &l.flux;
    let (mut i, mut collees) = (0, false);
    while i < f.len() {
        let t = &f[i..i + TETE];
        let fin = i + TETE + t[10] as usize;
        if t[0] == -2.0 { s.push_str("</g>"); i = fin; continue; }
        // Des formes collées ajoutent leurs parts d'un même pixel ; un lecteur qui ne sait pas le faire les peint l'une après l'autre.
        if t[0] == MOSAIQUE || t[0] == FIN { collees = t[0] == MOSAIQUE; s.push_str(if collees { "<g style=\"isolation:isolate\">" } else { "</g>" }); i = fin; continue; }
        if t[0] == IMAGE { image(&mut s, &f[i..fin], &l.pixels); i = fin; continue; }
        if t[0] == GRAINS { grains(&mut s, &f[i..fin]); i = fin; continue; }
        if t[0] == CARRE { carre(&mut s, &f[i..fin]); i = fin; continue; }
        let mut k = i + TETE;
        let (mut trait_, mut fond) = (teinte(&t[1..4]), teinte(&t[5..8]));
        if f[k] == 5.0 {
            let g = &f[k + 1..k + PENTE];
            let milieu = if f.get(k + PENTE) == Some(&7.0) { &f[k + PENTE + 2..][..f[k + PENTE + 1] as usize * NUANCE] } else { &[] };
            // Le nom vient du contenu : deux images d'une même page peuvent porter le même dégradé sans se gêner.
            let mut pente = |lettre: char, depart: &str, arrivee: &str, parts: [f32; 2]| {
                let rang = if lettre == 't' { 0 } else { 3 };
                let cle = g.iter().chain(milieu).flat_map(|x| x.to_bits().to_le_bytes()).chain(depart.bytes()).fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
                let _ = write!(s, "<linearGradient id=\"{lettre}{cle:x}\" gradientUnits=\"userSpaceOnUse\"");
                for (n, x) in ["x1", "y1", "x2", "y2"].iter().zip(g) { attribut(&mut s, n, *x); }
                s.push('>');
                let nb = milieu.len() / NUANCE + 1;
                let entre = milieu.chunks_exact(NUANCE).enumerate().map(|(i, c)| { let t = (i + 1) as f32 / nb as f32; ((t * 1e4).round() / 1e4, teinte(&c[rang..rang + 3]), parts[0] + (parts[1] - parts[0]) * t) });
                for (o, c, p) in std::iter::once((0.0, depart.to_string(), parts[0])).chain(entre).chain(std::iter::once((1.0, arrivee.to_string(), parts[1]))) { let _ = write!(s, "<stop offset=\"{o}\" stop-color=\"{c}\""); if p < 1.0 { attribut(&mut s, "stop-opacity", p); } s.push_str("/>"); }
                s.push_str("</linearGradient>");
                format!("url(#{lettre}{cle:x})")
            };
            if t[0] > 0.0 { trait_ = pente('t', &trait_, &teinte(&g[4..7]), [g[12], g[13]]); }
            if t[8] > 0.0 { fond = pente('f', &fond, &teinte(&g[7..10]), [g[10], g[11]]); }
            k += PENTE;
            if !milieu.is_empty() { k += 2 + milieu.len(); }
        }
        let chemin: &[f32] = if f[k] == 8.0 { let n = f[k + 1] as usize * 4; k += 2 + n; &f[k - n..k] } else { &[] };
        let lueur = if f[k] == 6.0 { k += 3; Some((f[k - 2], f[k - 1])) } else { None };
        if !chemin.is_empty() { le_long(&mut s, t, chemin, &f[k..fin]); i = fin; continue; }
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
        let _ = write!(s, "<path d=\"{d}\"{}", if collees { " style=\"mix-blend-mode:plus-lighter\"" } else { "" });
        if t[8] > 0.0 { let _ = write!(s, " fill=\"{fond}\""); if t[8] < 1.0 { attribut(&mut s, "fill-opacity", t[8]); } } else { s.push_str(" fill=\"none\""); }
        if t[0] > 0.0 { let _ = write!(s, " stroke=\"{trait_}\""); attribut(&mut s, "stroke-width", t[0]); let g = t[9] as u8; s.push_str(["", " stroke-linecap=\"round\"", " stroke-linecap=\"square\"", ""][usize::from(g & 3)]); s.push_str([" stroke-linejoin=\"round\"", "", " stroke-linejoin=\"bevel\"", ""][usize::from(g >> 2 & 3)]); if t[4] < 1.0 { attribut(&mut s, "stroke-opacity", t[4]); } }
        s.push_str("/>");
        i = fin;
    }
    s.push_str("</svg>");
    s
}
