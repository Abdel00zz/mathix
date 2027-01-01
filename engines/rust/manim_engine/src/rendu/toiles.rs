//! Surfaces lisses. Une toile est une grille de sommets ; la lumière est calculée en chaque pixel par la carte
//! graphique, à partir des normales des sommets. Les carrés de toutes les toiles sont rangés du plus loin au plus près.
//! Un trait est coupé là où il passe derrière une toile, et seulement là.
use super::images;
use super::liste::{Liste, Montre, Piece, TETE, Vue, milieu};
use crate::couleurs::{Couleur, melange};
use crate::scene::geometrie::{self as geo, O, P3, distance, fois, moins, norme, plus, scalaire, unitaire, vectoriel};
use crate::scene::objet::{Fixe, Maille, Monde, Reseau, Style};
use std::collections::HashMap;

/// Tête d'un carré dans la liste de dessin, à la place de l'épaisseur : -3, trait (la couleur éclairée, pour un dessin
/// sans carte), fond, demi-épaisseur du contour, puis la suite : quatre coins (x, y, normale), lignes (demi-épaisseur,
/// masque) et leur teinte, enfin la profondeur des quatre coins. Masque : bits 0 à 3, les bords à ourler ; bits 4 à 7, les
/// bords qui portent une ligne ; bit 8, un pan qui en touche un autre dans son plan. Quand les coins ont chacun leur teinte, quatre nombres de 24 bits suivent.
pub const CARRE: f32 = -3.0;
pub const SUITE: usize = 26;
/// Plans de `z_index` que la carte distingue ; au-delà, ils se confondent.
const PLANS: usize = 16;
/// Cases de l'image où l'on range les carrés pour savoir ce qui passe devant un point.
const CASES: [usize; 2] = [72, 40];
/// Un trait posé sur une surface en suit les facettes à cette distance près.
const COLLE: f64 = 0.035;

struct Sommet { q: P3, e: [f32; 2], n: P3 }
pub struct Toile {
    /// Plans qu'elle peut avoir sans être tenue pour courbe.
    plis: usize, style: Style, z: f64, contour: f64, verso: Option<Couleur>, sommets: Vec<Sommet>,
    /// Une teinte par sommet, au lieu d'une seule pour toute la toile.
    teintes: Option<Vec<Couleur>> }
pub struct Carre { toile: u32, coins: [u32; 4], loin: f64, masque: u8, dos: bool,
    /// Rang parmi les surfaces confondues dans ce plan, de la plus ancienne à la dernière ; rien si elle y est seule.
    plan: Option<u8> }

/// Normale vue depuis l'œil : `z` y vaut le cosinus de l'angle avec le regard.
fn du_regard(n: P3, v: P3) -> P3 {
    let w = [v[1], -v[0], 0.0];
    let a = vectoriel(w, n);
    let b = vectoriel(w, a);
    plus(plus(n, a), fois(b, 1.0 / (1.0 + v[2]).max(1e-6)))
}
/// Lumière d'un point, la lampe étant vers `l` : la même que dans carte.js.
fn lumiere(c: Couleur, n: P3, l: P3) -> Couleur {
    let jour = scalaire(n, l).max(0.0);
    let eclat = scalaire(n, unitaire(plus(l, [0.0, 0.0, 1.0]))).max(0.0).powi(24);
    melange(c.map(|x| (x * (0.58 + 0.46 * jour as f32)).min(1.0)), [1.0; 3], (0.3 * eclat + 0.06 * jour) as f32)
}
/// Une paroi mince cache d'autant plus qu'on la regarde de biais.
fn paroi(a: f64, z: f64) -> f64 { if a >= 0.995 { a } else { 1.0 - (1.0 - a).powf(1.0 / z.max(0.16)) } }

fn sommet(vue: &Vue, q: P3, n: P3) -> Sommet {
    let n = if norme(n) > 0.0 { du_regard(unitaire(n), unitaire(moins([0.0, 0.0, vue.focale], q))) } else { [0.0, 0.0, 1.0] };
    Sommet { q, e: if q.iter().all(|x| x.is_finite()) { vue.pixel(vue.projette(q)) } else { [0.0; 2] }, n }
}

/// Projette un solide donné par ses faces. Une face est un carré dont deux coins se confondent.
#[allow(clippy::too_many_arguments)]
fn tisse_solide(vue: &Vue, points: &[P3], style: &Style, z: f64, m: &Maille, r: &Reseau, toiles: &mut Vec<Toile>, carres: &mut Vec<Carre>) {
    if points.len() < r.sommets { return; }
    let q: Vec<P3> = points.iter().map(|p| vue.tourne(*p)).collect();
    let oeil = [0.0, 0.0, vue.focale];
    let mut normales = vec![O; q.len()];
    // Chaque face : sa normale, et le côté qu'elle montre (0 si elle est réduite à un trait).
    let faces: Vec<(P3, i8)> = r.faces.iter().map(|f| {
        let s = f.map(|k| q[k as usize]);
        let n = vectoriel(moins(s[1], s[0]), moins(s[2], s[0]));
        if n.iter().any(|x| !x.is_finite()) || norme(n) < 1e-12 { return (O, 0); }
        for k in f { normales[*k as usize] = plus(normales[*k as usize], n); }
        (unitaire(n), if scalaire(n, moins(oeil, s[0])) >= 0.0 { 1 } else { -1 })
    }).collect();
    // Une couture : deux bords libres au même endroit. Leurs sommets, confondus dans l'espace, partagent leur normale.
    let cle = |p: P3| p.map(|x| (x * 1e5).round() as i64);
    let mut coutures: HashMap<[[i64; 3]; 2], (u32, u8)> = HashMap::new();
    let mut reunis: HashMap<[i64; 3], (P3, Vec<u32>)> = HashMap::new();
    let mut voisines = r.voisines().to_vec();
    for (f, v) in r.voisines().iter().enumerate() { for k in 0..3 {
        if v[k] != u32::MAX || faces[f].1 == 0 { continue; }
        let bouts = [r.faces[f][k], r.faces[f][(k + 1) % 3]];
        let c = bouts.map(|k| cle(q[k as usize]));
        for (b, c) in bouts.iter().zip(&c) { let e = reunis.entry(*c).or_insert_with(|| (O, Vec::new())); if !e.1.contains(b) { e.1.push(*b); e.0 = plus(e.0, normales[*b as usize]); } }
        let ordre = if c[0] <= c[1] { c } else { [c[1], c[0]] };
        match coutures.remove(&ordre) { Some((g, j)) => { voisines[f][k] = g; voisines[g as usize][j as usize] = f as u32; } None => { coutures.insert(ordre, (f as u32, k as u8)); } }
    } }
    for (n, l) in reunis.values() { if l.len() > 1 { for k in l { normales[*k as usize] = *n; } } }

    let toile = toiles.len() as u32;
    let par_face = m.teintes.as_ref().is_some_and(|t| t.len() != points.len());
    // Des faces vives, ou teintées chacune à sa façon, ne partagent pas leurs sommets.
    let ouvertes = r.vives || par_face;
    let mut sommets: Vec<Sommet> = if ouvertes { Vec::with_capacity(3 * r.faces.len()) } else { q.iter().zip(&normales).map(|(q, n)| sommet(vue, *q, *n)).collect() };
    let mut nues: Option<Vec<Couleur>> = m.teintes.as_ref().map(|t| if ouvertes { Vec::with_capacity(3 * r.faces.len()) } else { (**t).clone() });
    for (k, (f, (n, sens))) in r.faces.iter().zip(&faces).enumerate() {
        if *sens == 0 { continue; }
        let coins = if ouvertes {
            let d = sommets.len() as u32;
            for s in f { sommets.push(sommet(vue, q[*s as usize], if r.vives { *n } else { normales[*s as usize] })); }
            if let (Some(l), Some(t)) = (&mut nues, &m.teintes) { for s in f { l.push(t.get(if par_face { r.origines[k] } else { *s } as usize).copied().unwrap_or(style.fond)); } }
            [d, d + 1, d + 2, d + 2]
        } else { [f[0], f[1], f[2], f[2]] };
        let mut masque = 0u8;
        // Les trois côtés d'une face sont les bords 0, 1 et 3 du carré : le bord 2 est réduit à un point.
        for (c, bord) in [0u8, 1, 3].into_iter().enumerate() {
            let v = voisines[k][c];
            let arete = r.aretes[k] >> c & 1 == 1;
            let libre = v == u32::MAX || faces[v as usize].1 != *sens || (r.vives && arete && scalaire(faces[v as usize].0, *n) < 0.999);
            if libre { masque |= 1 << bord; }
            if m.pas[0] > 0 && arete { masque |= 16 << bord; }
        }
        carres.push(Carre { toile, coins, loin: f.iter().map(|k| q[*k as usize][2]).sum::<f64>() / 3.0, masque, dos: *sens < 0, plan: None });
    }
    toiles.push(Toile { plis: PLIS[1], style: *style, z, contour: m.contour, verso: m.verso, sommets, teintes: nues });
}

/// Projette une toile et ajoute ses carrés.
#[allow(clippy::too_many_arguments)]
pub(super) fn tisse(vue: &Vue, points: &[P3], style: &Style, z: f64, m: &Maille, teintes: Option<Vec<Couleur>>, toiles: &mut Vec<Toile>, carres: &mut Vec<Carre>) {
    if let Some(r) = &m.reseau { tisse_solide(vue, points, style, z, m, r, toiles, carres); return; }
    let (a, b) = (m.u, m.v);
    if points.len() != (a + 1) * (b + 1) { return; }
    let teintes = teintes.or_else(|| m.teintes.as_ref().filter(|t| t.len() == points.len()).map(|t| (**t).clone()));
    let place = |i: usize, j: usize| i * (b + 1) + j;
    let q: Vec<P3> = points.iter().map(|p| vue.tourne(*p)).collect();
    let sain = |p: &P3| p.iter().all(|x| x.is_finite());
    let mut normales = vec![O; q.len()];
    let mut faces = vec![0i8; a * b];
    let oeil = [0.0, 0.0, vue.focale];
    for i in 0..a { for j in 0..b {
        let c = [place(i, j), place(i + 1, j), place(i + 1, j + 1), place(i, j + 1)];
        if c.iter().any(|k| !sain(&q[*k])) { continue; }
        let n = vectoriel(moins(q[c[2]], q[c[0]]), moins(q[c[3]], q[c[1]]));
        if norme(n) < 1e-10 { continue; }
        let centre = fois(c.iter().fold(O, |s, k| plus(s, q[*k])), 0.25);
        faces[i * b + j] = if scalaire(n, moins(oeil, centre)) >= 0.0 { 1 } else { -1 };
        for k in c { normales[k] = plus(normales[k], n); }
    } }
    // Une surface qui se referme n'a pas de couture ; les sommets réunis en un pôle partagent leur normale.
    let proche = |x: usize, y: usize| distance(q[x], q[y]) < 1e-6;
    let boucle_u = a > 2 && (0..=b).all(|j| proche(place(0, j), place(a, j)));
    let boucle_v = b > 2 && (0..=a).all(|i| proche(place(i, 0), place(i, b)));
    let mut partage = |l: &[usize]| { let s = l.iter().fold(O, |s, k| plus(s, normales[*k])); for k in l { normales[*k] = s; } };
    if boucle_u { for j in 0..=b { partage(&[place(0, j), place(a, j)]); } }
    if boucle_v { for i in 0..=a { partage(&[place(i, 0), place(i, b)]); } }
    for i in [0, a] { let l: Vec<usize> = (0..=b).map(|j| place(i, j)).collect(); if l.iter().all(|k| proche(*k, l[0])) { partage(&l); } }
    for j in [0, b] { let l: Vec<usize> = (0..=a).map(|i| place(i, j)).collect(); if l.iter().all(|k| proche(*k, l[0])) { partage(&l); } }

    let toile = toiles.len() as u32;
    let sommets: Vec<Sommet> = q.iter().zip(&normales).map(|(q, n)| sommet(vue, *q, *n)).collect();
    let voisine = |i: isize, j: isize| -> i8 {
        let tour = |x: isize, n: usize, boucle: bool| if x >= 0 && x < n as isize { Some(x as usize) } else if boucle { Some(x.rem_euclid(n as isize) as usize) } else { None };
        match (tour(i, a, boucle_u), tour(j, b, boucle_v)) { (Some(i), Some(j)) => faces[i * b + j], _ => 0 }
    };
    let ligne = |k: usize, pas: usize| pas > 0 && k.is_multiple_of(pas);
    for i in 0..a { for j in 0..b {
        let sens = faces[i * b + j];
        if sens == 0 { continue; }
        let coins = [place(i, j), place(i + 1, j), place(i + 1, j + 1), place(i, j + 1)];
        let (x, y) = (i as isize, j as isize);
        let mut masque = 0u8;
        for (k, (v, l)) in [(voisine(x, y - 1), ligne(j, m.pas[1])), (voisine(x + 1, y), ligne(i + 1, m.pas[0])), (voisine(x, y + 1), ligne(j + 1, m.pas[1])), (voisine(x - 1, y), ligne(i, m.pas[0]))].into_iter().enumerate() {
            let (s, t) = (&sommets[coins[k]], &sommets[coins[(k + 1) % 4]]);
            if (s.e[0] - t.e[0]).hypot(s.e[1] - t.e[1]) < 0.01 { continue; }
            if v != sens { masque |= 1 << k; }
            if l { masque |= 16 << k; }
        }
        let loin = coins.iter().map(|k| q[*k][2]).sum::<f64>() / 4.0;
        carres.push(Carre { toile, coins: coins.map(|k| k as u32), loin, masque, dos: sens < 0, plan: None });
    } }
    toiles.push(Toile { plis: PLIS[0], style: *style, z, contour: m.contour, verso: m.verso, sommets, teintes });
}

/// Un pan : les carrés d'une toile qui sont dans un même plan, `n·p = d`.
struct Pan { toile: u32, n: P3, d: f64, carres: Vec<u32> }
/// Au-delà de tant de plans, une toile est tenue pour courbe : une grille, puis un solide.
const PLIS: [usize; 2] = [3, 24];
/// Écarts sous lesquels deux plans n'en font qu'un : sinus de leur angle, distance. Un auteur qui décale une feuille d'un cheveu garde son ordre.
const MEME: [f64; 2] = [1e-5, 3e-5];
/// Avance d'une surface sur celle qu'elle recouvre dans le même plan : un cheveu dans l'espace, un cinquantième de pixel de sa
/// pente, et quatre fois ce que la carte confond. Assez pour que le calcul ne balance plus entre les deux, trop peu pour se voir.
const AVANCE: [f64; 3] = [3e-4, 0.02, 2e-6];

/// Range les carrés d'une toile par plan, dans `r` ; rien si elle est courbe.
fn pans(t: &Toile, rang: u32, carres: &[Carre], debut: usize, r: &mut Vec<Pan>) {
    let (mut plans, mut places): ([(P3, f64); PLIS[1]], Vec<(u8, u32)>) = ([(O, 0.0); PLIS[1]], Vec::new());
    let mut n = 0;
    for (k, c) in carres.iter().enumerate() {
        let q = c.coins.map(|k| t.sommets[k as usize].q);
        let v = vectoriel(moins(q[2], q[0]), moins(q[3], q[1]));
        if !norme(v).is_finite() || norme(v) < 1e-12 { continue; }
        let v = unitaire(v);
        let v = if v.iter().find(|x| x.abs() > 1e-4).is_some_and(|x| *x < 0.0) { fois(v, -1.0) } else { v };
        let d = scalaire(v, q[0]);
        // Le cas courant : toute la toile est dans le plan de son premier carré.
        if places.is_empty() && t.sommets.iter().all(|s| (scalaire(v, s.q) - d).abs() < MEME[1]) { r.push(Pan { toile: rang, n: v, d, carres: (debut as u32..(debut + carres.len()) as u32).collect() }); return; }
        if !q.iter().all(|p| (scalaire(v, *p) - d).abs() < MEME[1]) { return; }
        let i = match (0..n).rev().find(|i| (plans[*i].1 - d).abs() < MEME[1] && norme(vectoriel(plans[*i].0, v)) < MEME[0]) {
            Some(i) => i,
            None if n == t.plis => return,
            None => { plans[n] = (v, d); n += 1; n - 1 }
        };
        places.push((i as u8, (debut + k) as u32));
    }
    r.extend((0..n).map(|i| Pan { toile: rang, n: plans[i].0, d: plans[i].1, carres: places.iter().filter(|p| p.0 as usize == i).map(|p| p.1).collect() }));
}
/// Surfaces confondues. Entre deux pans d'un même plan qui se recouvrent, la dernière dessinée l'emporte, d'où qu'on regarde.
/// Celles qui se traversent ne sont pas touchées, ni celles qui s'assemblent bord à bord.
fn confond(toiles: &[Toile], carres: &mut [Carre]) {
    if toiles.len() < 2 { return; }
    let (mut l, mut i, mut entieres): (Vec<Pan>, usize, Vec<(u32, usize, usize)>) = (Vec::new(), 0, Vec::new());
    while i < carres.len() {
        let t = carres[i].toile;
        let fin = i + carres[i..].iter().take_while(|c| c.toile == t).count();
        let avant = l.len();
        pans(&toiles[t as usize], t, &carres[i..fin], i, &mut l);
        // Une surface courbe se reconnaît si elle est la copie exacte d'une autre.
        if l.len() == avant {
            let s = &toiles[t as usize];
            let jumelle = entieres.iter().rev().find(|(j, a, b)| { let o = &toiles[*j as usize]; o.z == s.z && b - a == fin - i && o.sommets.len() == s.sommets.len() && o.sommets.iter().zip(&s.sommets).all(|(p, q)| distance(p.q, q.q) < MEME[1]) }).map(|(_, a, _)| *a);
            if let Some(a) = jumelle { for k in 0..fin - i { let r = *carres[a + k].plan.get_or_insert(0); carres[i + k].plan = Some(r.saturating_add(1)); } }
            entieres.push((t, i, fin));
        }
        i = fin;
    }
    l.sort_by(|a, b| a.d.total_cmp(&b.d));
    let mut paires: Vec<(u32, u32, usize, usize)> = Vec::new();
    for (i, a) in l.iter().enumerate() {
        for (j, b) in l.iter().enumerate().skip(i + 1) {
            if b.d - a.d > MEME[1] { break; }
            if a.toile == b.toile || toiles[a.toile as usize].z != toiles[b.toile as usize].z || norme(vectoriel(a.n, b.n)) > MEME[0] { continue; }
            paires.push(if a.toile < b.toile { (b.toile, a.toile, i, j) } else { (a.toile, b.toile, j, i) });
        }
    }
    // Dans l'ordre du dessin : ce qu'une surface recouvre a déjà son rang.
    paires.sort_unstable();
    for (_, _, dessous, dessus) in paires {
        let Some(loins) = recouvre(toiles, carres, &l[dessous], &l[dessus]) else { continue };
        for (k, x) in l[dessus].carres.iter().zip(loins) { carres[*k as usize].loin = x; }
        let bas = l[dessous].carres.first().and_then(|k| carres[*k as usize].plan).unwrap_or(0);
        for k in &l[dessous].carres { carres[*k as usize].plan = Some(bas); }
        for k in &l[dessus].carres { let c = &mut carres[*k as usize]; c.plan = Some(c.plan.unwrap_or(0).max(bas.saturating_add(1))); }
    }
}
/// Si le pan `b` recouvre `a` : la profondeur où ranger chacun de ses carrés pour qu'il passe après ceux qu'il cache.
fn recouvre(toiles: &[Toile], carres: &[Carre], a: &Pan, b: &Pan) -> Option<Vec<f64>> {
    type Q = [[f64; 2]; 4];
    let coins = |k: u32| { let c = &carres[k as usize]; c.coins.map(|i| toiles[c.toile as usize].sommets[i as usize].q) };
    let q = coins(a.carres[0]);
    let u = unitaire([moins(q[1], q[0]), moins(q[2], q[1])].into_iter().max_by(|x, y| norme(*x).total_cmp(&norme(*y)))?);
    let v = vectoriel(a.n, u);
    let plan = |l: &[u32]| -> Vec<(Q, [f64; 4])> { l.iter().map(|k| { let p: Q = coins(*k).map(|p| [scalaire(p, u), scalaire(p, v)]); (p, p.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])])) }).collect() };
    let (p, q) = (plan(&a.carres), plan(&b.carres));
    const BORD: f64 = 1e-4;
    let touche = |x: &[f64; 4], y: &[f64; 4]| x[0] < y[2] - BORD && y[0] < x[2] - BORD && x[1] < y[3] - BORD && y[1] < x[3] - BORD;
    let tout = |l: &[(Q, [f64; 4])]| l.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, x| [b[0].min(x.1[0]), b[1].min(x.1[1]), b[2].max(x.1[2]), b[3].max(x.1[3])]);
    let (t, s) = (tout(&p), tout(&q));
    if !touche(&t, &s) { return None; }
    // Les carrés du dessous, rangés par cases : chacun du dessus ne regarde que ses voisins.
    let n = ((p.len() as f64).sqrt().ceil() as usize).clamp(1, 48);
    let case = |x: f64, d: usize| (((x - t[d]) / (t[d + 2] - t[d]).max(1e-9) * n as f64).max(0.0) as usize).min(n - 1);
    let mut cases: Vec<Vec<u32>> = vec![Vec::new(); n * n];
    for (k, (_, b)) in p.iter().enumerate() { for y in case(b[1], 1)..=case(b[3], 1) { for x in case(b[0], 0)..=case(b[2], 0) { cases[y * n + x].push(k as u32); } } }
    let separe = |p: &Q, q: &Q| (0..4).any(|k| {
        let (a, b) = (p[k], p[(k + 1) % 4]);
        let l = (b[0] - a[0]).hypot(b[1] - a[1]);
        if l < 1e-9 { return false; }
        let w = [(b[1] - a[1]) / l, (a[0] - b[0]) / l];
        let etendue = |q: &Q| q.iter().map(|x| x[0] * w[0] + x[1] * w[1]).fold([f64::INFINITY, f64::NEG_INFINITY], |m, x| [m[0].min(x), m[1].max(x)]);
        let (x, y) = (etendue(p), etendue(q));
        x[1] < y[0] + BORD || y[1] < x[0] + BORD
    });
    let mut vrai = false;
    let loins = q.iter().zip(&b.carres).map(|((c, b), k)| {
        let mut loin = carres[*k as usize].loin;
        if !touche(&t, b) { return loin; }
        for y in case(b[1], 1)..=case(b[3], 1) { for x in case(b[0], 0)..=case(b[2], 0) { for j in &cases[y * n + x] {
            let (d, e) = &p[*j as usize];
            if !touche(e, b) { continue; }
            vrai = vrai || !separe(d, c) && !separe(c, d);
            loin = loin.max(carres[a.carres[*j as usize] as usize].loin);
        } } }
        loin
    }).collect();
    vrai.then_some(loins)
}

/// Profondeur du carré `c` sous le point `p` de l'image, s'il le couvre.
fn sous(t: &Toile, c: &Carre, p: [f32; 2]) -> Option<f64> {
    let s = c.coins.map(|k| &t.sommets[k as usize]);
    let aire = |a: [f32; 2], b: [f32; 2], c: [f32; 2]| (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    for [x, y, z] in [[0, 1, 2], [0, 2, 3]] {
        let (a, b, c) = (s[x], s[y], s[z]);
        let total = aire(a.e, b.e, c.e);
        if total.abs() < 1e-6 { continue; }
        let (u, v) = (aire(p, b.e, c.e) / total, aire(a.e, p, c.e) / total);
        let w = 1.0 - u - v;
        if u >= -1e-3 && v >= -1e-3 && w >= -1e-3 { return Some(f64::from(u) * a.q[2] + f64::from(v) * b.q[2] + f64::from(w) * c.q[2]); }
    }
    None
}

/// Les carrés rangés du plus loin au plus près, et l'index qui dit lesquels couvrent un point de l'image.
struct Rangee<'a> { toiles: &'a [Toile], carres: &'a [Carre], bornes: [f32; 4], debuts: Vec<u32>, sacs: Vec<u32> }
impl<'a> Rangee<'a> {
    fn new(toiles: &'a [Toile], carres: &'a [Carre], bornes: [f32; 4]) -> Rangee<'a> {
        let mut r = Rangee { toiles, carres, bornes, debuts: vec![0; CASES[0] * CASES[1] + 1], sacs: Vec::new() };
        let mut pose: Vec<(u32, u32)> = Vec::with_capacity(carres.len() * 2);
        for (k, c) in carres.iter().enumerate() {
            let s = c.coins.map(|i| toiles[c.toile as usize].sommets[i as usize].e);
            let (bas, haut) = ([0, 1].map(|d| s.iter().fold(f32::INFINITY, |m, p| m.min(p[d]))), [0, 1].map(|d| s.iter().fold(f32::NEG_INFINITY, |m, p| m.max(p[d]))));
            if haut[0] < bornes[0] || haut[1] < bornes[1] || bas[0] > bornes[2] || bas[1] > bornes[3] { continue; }
            let ([x0, y0], [x1, y1]) = (r.case(bas), r.case(haut));
            for y in y0..=y1 { for x in x0..=x1 { pose.push(((y * CASES[0] + x) as u32, k as u32)); } }
        }
        for (c, _) in &pose { r.debuts[*c as usize + 1] += 1; }
        for k in 1..r.debuts.len() { r.debuts[k] += r.debuts[k - 1]; }
        let mut place = r.debuts.clone();
        r.sacs = vec![0; pose.len()];
        for (c, k) in pose { let p = &mut place[c as usize]; r.sacs[*p as usize] = k; *p += 1; }
        r
    }
    fn case(&self, p: [f32; 2]) -> [usize; 2] {
        let b = self.bornes;
        [0, 1].map(|d| (((p[d] - b[d]) / (b[d + 2] - b[d]).max(1e-6) * CASES[d] as f32).max(0.0) as usize).min(CASES[d] - 1))
    }
    /// Rangs entre lesquels un point doit passer : après ce qui est derrière lui ou sous lui, avant ce qui est devant.
    fn entre(&self, p: [f32; 2], loin: f64, z: f64, colle: f64) -> [usize; 2] {
        let mut r = [0, usize::MAX];
        let b = self.bornes;
        if !(p[0] >= b[0] && p[1] >= b[1] && p[0] <= b[2] && p[1] <= b[3]) { return r; }
        let [x, y] = self.case(p);
        let c = y * CASES[0] + x;
        for k in &self.sacs[self.debuts[c] as usize..self.debuts[c + 1] as usize] {
            let carre = &self.carres[*k as usize];
            let t = &self.toiles[carre.toile as usize];
            if t.z != z { continue; }
            let Some(s) = sous(t, carre, p) else { continue };
            if s <= loin + colle { r[0] = r[0].max(*k as usize + 1); } else { r[1] = r[1].min(*k as usize); }
        }
        // Deux toiles qui se frôlent peuvent se contredire : ce qui est devant l'emporte.
        if r[0] > r[1] { r[0] = r[1]; }
        r
    }
    /// Rang d'une profondeur parmi les carrés du même plan `z`.
    fn rang(&self, loin: f64, z: f64) -> usize { self.carres.partition_point(|c| { let t = self.toiles[c.toile as usize].z; t < z || (t == z && c.loin <= loin) }) }
}

/// Ce qui se dessine : une pièce, un morceau de trait, un paquet de grains, ou leurs traînées.
enum Quoi { Piece(usize), Coupe(usize, Vec<P3>, bool), Grains(usize, Vec<images::Grain>), Traine(usize) }

impl Liste {
    /// Dessine les pièces et les toiles, du plus loin au plus près.
    pub(super) fn etage(&mut self, monde: &Monde, vue: &Vue, pieces: &[Piece], toiles: &[Toile], mut carres: Vec<Carre>) {
        confond(toiles, &mut carres);
        carres.sort_by(|a, b| toiles[a.toile as usize].z.total_cmp(&toiles[b.toile as usize].z).then(a.loin.total_cmp(&b.loin)));
        let mut plans: Vec<f64> = toiles.iter().map(|t| t.z).collect();
        plans.sort_by(f64::total_cmp);
        plans.dedup();
        let r = Rangee::new(toiles, &carres, self.bornes);
        // Rang parmi les carrés, puis profondeur : l'ordre des choses qui passent au même rang.
        let mut choses: Vec<(f64, usize, f64, Quoi)> = Vec::with_capacity(pieces.len());
        for (k, p) in pieces.iter().enumerate() {
            if p.profondeur >= 1e5 { choses.push((p.z, usize::MAX, p.profondeur, Quoi::Piece(k))); continue; }
            let vers = |q: P3| { let t = vue.tourne(q); (vue.pixel(vue.projette(t)), t[2]) };
            let mince = p.style.opacite_fond <= 0.002 && p.fixe == Fixe::Monde && !p.points.is_empty() && p.montre.is_none();
            // Chaque grain passe devant ou derrière les surfaces : ils se suivent par paquets, du plus loin au plus près.
            if let Some(m @ (Montre::Nuage(..) | Montre::Simulation(..))) = p.montre && p.fixe == Fixe::Monde {
                let mut l: Vec<(f64, [f32; 2], images::Grain)> = images::grains_de(monde, m).into_iter().map(|g| { let (e, loin) = vers(g.0); (loin, e, g) }).collect();
                if !l.is_empty() {
                    l.sort_by(|a, b| a.0.total_cmp(&b.0));
                    let c = vers(p.centre.1).1;
                    choses.push((p.z, r.rang(c, p.z), c, Quoi::Traine(k)));
                    let (mut paquet, mut borne, mut dernier): (Vec<images::Grain>, [usize; 2], f64) = (Vec::new(), [0, usize::MAX], 0.0);
                    for (loin, e, g) in l {
                        let ici = r.entre(e, loin, p.z, 0.5 * g.1 + 0.01);
                        let commun = [borne[0].max(ici[0]), borne[1].min(ici[1])];
                        if commun[0] > commun[1] { choses.push((p.z, r.rang(dernier, p.z).clamp(borne[0], borne[1]), dernier, Quoi::Grains(k, std::mem::take(&mut paquet)))); borne = ici; } else { borne = commun; }
                        dernier = loin;
                        paquet.push(g);
                    }
                    choses.push((p.z, r.rang(dernier, p.z).clamp(borne[0], borne[1]), dernier, Quoi::Grains(k, paquet)));
                    continue;
                }
            }
            if !mince {
                let (e, loin) = vers(if p.fixe == Fixe::Orientation || p.montre.is_some() { p.centre.1 } else { milieu(p.points) });
                let [bas, haut] = r.entre(e, loin, p.z, 0.12);
                choses.push((p.z, r.rang(loin, p.z).clamp(bas, haut.max(bas)), loin, Quoi::Piece(k)));
                continue;
            }
            // Un trait : on le suit par petits pas, et on ne le coupe que là où il doit changer de rang.
            let (mut cours, mut borne, mut somme, mut n): (Vec<P3>, [usize; 2], f64, f64) = (Vec::new(), [0, usize::MAX], 0.0, 0.0);
            let mut coupe = false;
            for c in p.points.chunks_exact(4) {
                let m = (distance(c[0], c[3]).max(distance(c[0], c[1]) + distance(c[2], c[3])) / 0.09).ceil().clamp(1.0, 160.0) as usize;
                let mut debut = 0;
                let voit = |t: f64| { let (e, loin) = vers(geo::bezier(c, t)); (r.entre(e, loin, p.z, COLLE), loin) };
                let mut bout = voit(0.0).0;
                for i in 0..m {
                    // Le milieu et les deux bouts du pas : un bout caché le reste, même au ras d'un profil.
                    let (ici, loin) = voit((i as f64 + 0.5) / m as f64);
                    let suite = voit((i as f64 + 1.0) / m as f64).0;
                    let haut = bout[1].min(ici[1]).min(suite[1]);
                    let bas = bout[0].max(ici[0]).max(suite[0]).min(haut);
                    bout = suite;
                    let commun = [borne[0].max(bas), borne[1].min(haut)];
                    if commun[0] > commun[1] {
                        if i > debut { cours.extend(geo::morceau(c, debut as f64 / m as f64, i as f64 / m as f64)); }
                        debut = i;
                        coupe = true;
                        let moyen = somme / f64::max(n, 1.0);
                        choses.push((p.z, r.rang(moyen, p.z).clamp(borne[0], borne[1]), moyen + 0.02, Quoi::Coupe(k, std::mem::take(&mut cours), true)));
                        (borne, somme, n) = ([bas, haut], 0.0, 0.0);
                    } else { borne = commun; }
                    somme += loin;
                    n += 1.0;
                }
                cours.extend(if debut == 0 { [c[0], c[1], c[2], c[3]] } else { geo::morceau(c, debut as f64 / m as f64, 1.0) });
            }
            if !cours.is_empty() {
                let moyen = somme / f64::max(n, 1.0);
                choses.push((p.z, r.rang(moyen, p.z).clamp(borne[0], borne[1]), moyen + 0.02, if coupe { Quoi::Coupe(k, cours, true) } else { Quoi::Piece(k) }));
            }
        }
        choses.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)).then(a.2.total_cmp(&b.2)));
        let mut suivant = 0;
        for (z, rang, _, quoi) in &choses {
            let fin = (*rang).min(carres.len());
            while suivant < carres.len() && (toiles[carres[suivant].toile as usize].z < *z || (toiles[carres[suivant].toile as usize].z == *z && suivant < fin)) { self.carre(&toiles[carres[suivant].toile as usize], &carres[suivant], vue, &plans); suivant += 1; }
            match quoi {
                Quoi::Piece(k) => self.piece(monde, vue, &pieces[*k]),
                Quoi::Traine(k) => self.traine(monde, vue, &pieces[*k]),
                Quoi::Grains(k, l) => if let Some(m) = pieces[*k].montre { self.montre(monde, vue, &pieces[*k], m, Some(l)); },
                Quoi::Coupe(k, l, rond) => { let p = &pieces[*k]; let boite = p.style.degrade.map(|_| self.boite(vue, p.points, p.fixe, p.centre)); self.trace(vue, &Piece { points: l, rond: *rond && p.style.opacite >= 0.99, boite, long: false, ..*p }); }
            }
        }
        for c in &carres[suivant..] { self.carre(&toiles[c.toile as usize], c, vue, &plans); }
    }

    fn carre(&mut self, t: &Toile, c: &Carre, vue: &Vue, plans: &[f64]) {
        let s = &t.style;
        let coins = c.coins.map(|k| &t.sommets[k as usize]);
        let m = 4.0 + (t.contour * 0.01 * vue.px) as f32;
        let [bas, haut] = [f32::min, f32::max].map(|f| [0, 1].map(|d| coins.iter().map(|q| q.e[d]).reduce(f).unwrap()));
        if !(bas[0] + bas[1] + haut[0] + haut[1]).is_finite() || haut[0] < self.bornes[0] - m || haut[1] < self.bornes[1] - m || bas[0] > self.bornes[2] + m || bas[1] > self.bornes[3] + m { return; }
        // Vue de dos, la surface montre l'autre côté ; au bord, une normale ne dépasse pas le profil.
        let n = coins.map(|q| { let n = if c.dos { fois(q.n, -1.0) } else { q.n }; if n[2] < 0.0 { let l = n[0].hypot(n[1]).max(1e-9); [n[0] / l, n[1] / l, 0.0] } else { n } });
        let moyenne = unitaire(n.iter().fold([0.0, 0.0, 1e-6], |s, n| plus(s, *n)));
        let nues = t.teintes.as_ref().map(|l| c.coins.map(|k| l[k as usize]));
        let fond = match (&nues, t.verso) { (Some(l), _) => [0, 1, 2].map(|k| l.iter().map(|c| c[k]).sum::<f32>() / 4.0), (_, Some(v)) if c.dos => v, _ => s.fond };
        let plat = lumiere(fond, moyenne, vue.lampe);
        let part = paroi(s.opacite_fond, moyenne[2]) as f32;
        let demi = |x: f64| if s.opacite > 0.002 { (x * 0.005 * vue.px).clamp(0.0, 1e4) as f32 } else { 0.0 };
        self.flux.extend([CARRE, plat[0], plat[1], plat[2], part, fond[0], fond[1], fond[2], s.opacite_fond as f32, demi(t.contour), if nues.is_some() { SUITE + 4 } else { SUITE } as f32]);
        for (q, n) in coins.iter().zip(&n) { self.flux.extend([q.e[0], q.e[1], n[0] as f32, n[1] as f32]); }
        self.flux.extend([demi(s.epaisseur), f32::from(c.masque) + if c.plan.is_some() { 256.0 } else { 0.0 }, s.trait_[0], s.trait_[1], s.trait_[2], s.opacite as f32]);
        // La profondeur varie régulièrement sur l'image ; plus elle est grande, plus le point est proche.
        let plan = plans.iter().position(|z| *z == t.z).unwrap_or(0).min(PLANS - 1) as f64;
        let avance = f64::from(c.plan.unwrap_or(0));
        let cheveu = if avance > 0.0 { avance * (AVANCE[0] + (AVANCE[1] * penche(coins)).min(0.05)) } else { 0.0 };
        self.flux.extend(coins.iter().map(|q| ((plan + (vue.focale / (vue.focale - q.q[2] - cheveu).max(0.05 * vue.focale) / 20.0).clamp(0.0, 0.999)) / PLANS as f64 * (1.0 + avance * AVANCE[2])) as f32));
        if let Some(l) = nues { self.flux.extend(l.map(|c| c.iter().fold(0u32, |n, x| n << 8 | (x.clamp(0.0, 1.0) * 255.0).round() as u32) as f32)); }
        self.traces += 1;
    }
}

/// Ce que la profondeur d'un carré change d'un pixel au suivant.
fn penche(c: [&Sommet; 4]) -> f64 {
    let d = |k: usize| ([0, 1].map(|i| f64::from(c[k].e[i] - c[0].e[i])), c[k].q[2] - c[0].q[2]);
    [(1, 2), (2, 3)].into_iter().map(|(i, j)| { let ((a, x), (b, y)) = (d(i), d(j)); let n = a[0] * b[1] - a[1] * b[0]; if n.abs() < 1e-6 { 0.0 } else { ((x * b[1] - y * a[1]) / n).hypot((y * a[0] - x * b[0]) / n) } }).fold(0.0, f64::max)
}

/// Le même carré dessiné par des tracés ordinaires : la surface, puis ses lignes. Sert au SVG et au canevas.
pub fn contour(f: &[f32]) -> [[f32; 2]; 4] { [0, 1, 2, 3].map(|k| [f[TETE + 4 * k], f[TETE + 4 * k + 1]]) }
