//! Accès aux glyphes : métriques et contours, en millièmes de cadratin (fichier produit par scripts/glyphes-manim.mjs).
use crate::scene::geometrie::P3;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

static DONNEES: &[u8] = include_bytes!("glyphes.bin");
pub const MAIN: u8 = 0;
pub const PENCHEE: u8 = 1;
pub const AMS: u8 = 2;
pub const GRASSE: u8 = 3;
pub const RONDE: u8 = 4;
/// Tailles 1 à 4 des grands signes : `GRANDE + taille`.
pub const GRANDE: u8 = 4;
pub const SANS: u8 = 9;
pub const SANS_GRASSE: u8 = 10;
pub const ITALIQUE: u8 = 11;
pub const MACHINE: u8 = 12;
pub const GOTHIQUE: u8 = 13;
pub const SANS_PENCHEE: u8 = 14;

/// Métriques en cadratins.
#[derive(Clone, Copy, Debug)]
pub struct Glyphe { pub w: f64, pub h: f64, pub d: f64, pub italique: f64, pub biais: f64, ou: usize }

fn u16le(o: usize) -> u16 { u16::from_le_bytes([DONNEES[o], DONNEES[o + 1]]) }
fn table(police: u8) -> (usize, usize) {
    let mut o = 1;
    for _ in 0..police { o += 2 + 16 * u16le(o) as usize; }
    (o + 2, u16le(o) as usize)
}

pub fn glyphe(police: u8, signe: u32) -> Option<Glyphe> {
    let c = u16::try_from(signe).ok()?;
    let (base, n) = table(police);
    let (mut a, mut b) = (0, n);
    while a < b {
        let m = (a + b) / 2;
        let o = base + 16 * m;
        match u16le(o).cmp(&c) {
            std::cmp::Ordering::Less => a = m + 1,
            std::cmp::Ordering::Greater => b = m,
            std::cmp::Ordering::Equal => {
                let x = |k: usize| f64::from(u16le(o + 2 + 2 * k) as i16) / 1000.0;
                let ou = u32::from_le_bytes([DONNEES[o + 12], DONNEES[o + 13], DONNEES[o + 14], DONNEES[o + 15]]) as usize;
                return Some(Glyphe { w: x(0), h: x(1), d: x(2), italique: x(3), biais: x(4), ou });
            }
        }
    }
    None
}

thread_local! { static MEMOIRE: RefCell<HashMap<usize, Rc<Vec<P3>>>> = RefCell::new(HashMap::new()); }

/// Contours d'un glyphe en cubiques, en cadratins, la ligne de base en y = 0.
pub fn contour(g: &Glyphe) -> Rc<Vec<P3>> {
    MEMOIRE.with(|m| m.borrow_mut().entry(g.ou).or_insert_with(|| Rc::new(lis(g.ou))).clone())
}

fn lis(ou: usize) -> Vec<P3> {
    let polices = DONNEES[0];
    let (b, n) = table(polices - 1);
    let mut o = b + 16 * n + ou;
    let mut entier = || { let (mut v, mut k) = (0u32, 0); loop { let x = DONNEES[o]; o += 1; v |= u32::from(x & 127) << k; if x < 128 { return v; } k += 7; } };
    let signe = |v: u32| if v & 1 == 1 { -(((v + 1) / 2) as i32) } else { (v / 2) as i32 };
    let mut r = Vec::new();
    for _ in 0..entier() {
        let n = entier() as usize;
        let (mut x, mut y) = (0, 0);
        let mut p: Vec<(P3, bool)> = Vec::with_capacity(n + 1);
        for _ in 0..n {
            let v = entier();
            x += signe(v >> 1);
            y += signe(entier());
            let q = [f64::from(x) / 1000.0, f64::from(y) / 1000.0, 0.0];
            // Deux points de contrôle voisins sous-entendent leur milieu.
            if let Some((a, false)) = p.last().copied() && v & 1 == 0 { p.push((milieu(a, q), true)); }
            p.push((q, v & 1 == 1));
        }
        if !p[0].1 {
            let (d, s) = p[p.len() - 1];
            p.insert(0, (if s { d } else { milieu(d, p[0].0) }, true));
        }
        let debut = p[0].0;
        let mut ici = debut;
        let mut controle: Option<P3> = None;
        for (q, sur) in p.into_iter().skip(1).chain([(debut, true)]) {
            if !sur { controle = Some(q); continue; }
            let k = controle.take().unwrap_or_else(|| milieu(ici, q));
            if ici != q { r.extend([ici, tiers(ici, k), tiers(q, k), q]); }
            ici = q;
        }
    }
    r
}
fn milieu(a: P3, b: P3) -> P3 { [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0, 0.0] }
fn tiers(a: P3, k: P3) -> P3 { [a[0] + 2.0 / 3.0 * (k[0] - a[0]), a[1] + 2.0 / 3.0 * (k[1] - a[1]), 0.0] }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::geometrie::sous_chemins;

    #[test]
    fn tous_les_contours_se_lisent_et_se_ferment() {
        let mut total = 0;
        for f in 0..DONNEES[0] {
            let (base, n) = table(f);
            for i in 0..n {
                let g = glyphe(f, u32::from(u16le(base + 16 * i))).unwrap();
                let c = contour(&g);
                for s in sous_chemins(&c) { assert!((c[s.start][0] - c[s.end - 1][0]).abs() < 1e-9 && (c[s.start][1] - c[s.end - 1][1]).abs() < 1e-9); }
                total += 1;
            }
        }
        assert!(total > 1400);
        // Le « o » a un trou, le « i » deux morceaux, l'espace rien.
        assert_eq!(sous_chemins(&contour(&glyphe(MAIN, 'o' as u32).unwrap())).len(), 2);
        assert_eq!(sous_chemins(&contour(&glyphe(MAIN, 'i' as u32).unwrap())).len(), 2);
        assert!(contour(&glyphe(MAIN, ' ' as u32).unwrap()).is_empty());
        assert!(glyphe(MAIN, 0x4e00).is_none());
    }
}
