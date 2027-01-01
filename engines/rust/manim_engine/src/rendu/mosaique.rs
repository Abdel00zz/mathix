//! Formes collées. Deux surfaces qui partagent un bord couvrent chacune une part des mêmes pixels. Peintes l'une après
//! l'autre, elles y laissent passer le fond : un fil clair ou sombre suit leur bord. On reconnaît ici celles qui se touchent
//! sans se recouvrir. De même teinte, elles ne font plus qu'un tracé ; de teintes différentes, elles forment une mosaïque, où
//! les parts d'un même pixel s'ajoutent au lieu de se cacher. Aucune forme n'est gonflée, et une image sans formes collées
//! garde sa liste de dessin au nombre près.
use super::liste::{PENTE, NUANCE, TETE};
use std::collections::HashMap;

/// Tête d'une mosaïque dans la liste : -6, longueur jusqu'après sa fin, encombrement (x0, y0, x1, y1). Des tracés ordinaires,
/// sans trait, la suivent ; -7 la ferme.
pub const MOSAIQUE: f32 = -6.0;
pub const FIN: f32 = -7.0;

/// Jour permis entre deux formes collées, et recouvrement toléré, en pixels : l'écart de deux courbes suivies par des cordes.
const JOUR: f32 = 0.25;
const MORDU: f64 = 0.12;
/// Longueur d'un bord commun qui vaut la peine, en pixels.
const COMMUN: f64 = 1.0;
/// Essais permis pour une image, au-delà desquels les formes restantes se dessinent seules.
const PATIENCE: usize = 1_000_000;

type B = [f32; 4];
type P = [f64; 2];

/// Une forme pleine, sans trait ni halo, qui peut se coller à ses voisines : le début de son tracé et son encombrement.
pub type Forme = (usize, B);

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Lien { Libre, Colle, Croise }
/// Ce que l'image précédente a trouvé, rangé par l'empreinte des deux tracés : ce qui n'a pas bougé n'est pas cherché de nouveau.
pub type Liens = HashMap<[u64; 2], Lien>;
fn empreinte(f: &[f32]) -> u64 { f.iter().fold(f.len() as u64, |h, x| (h ^ u64::from(x.to_bits())).wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29)) }

/// Commandes d'un tracé : où elles commencent, après le dégradé, les teintes et le halo.
fn commandes(f: &[f32]) -> usize {
    let mut k = TETE;
    if f.get(k) == Some(&5.0) { k += PENTE; }
    if f.get(k) == Some(&7.0) { k += 2 + f[k + 1] as usize * NUANCE; }
    if f.get(k) == Some(&8.0) { k += 2 + f[k + 1] as usize * 4; }
    if f.get(k) == Some(&6.0) { k += 3; }
    k
}
fn nombres(c: f32) -> usize { match c as u8 { 1 | 2 => 2, 3 => 6, _ => 0 } }

/// Le tour d'une forme, en lignes droites ; `sens` : 1 ou -1 selon qu'il tourne dans un sens ou dans l'autre.
struct Tour { cordes: Vec<[P; 2]>, sens: f64 }
impl Tour {
    fn lit(f: &[f32]) -> Tour {
        let mut cordes: Vec<[P; 2]> = Vec::with_capacity(f.len() / 3);
        let p = |k: usize| [f64::from(f[k]), f64::from(f[k + 1])];
        let (mut k, mut debut, mut ici) = (0, [0.0; 2], [0.0; 2]);
        let ajoute = |l: &mut Vec<[P; 2]>, a: P, b: P| if a != b { l.push([a, b]); };
        while k < f.len() {
            match f[k] as u8 {
                1 => { ajoute(&mut cordes, ici, debut); (debut, ici) = (p(k + 1), p(k + 1)); }
                2 => { ajoute(&mut cordes, ici, p(k + 1)); ici = p(k + 1); }
                3 => {
                    let (a, b, c, d) = (ici, p(k + 1), p(k + 3), p(k + 5));
                    let plie = |a: P, b: P, c: P| (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1]);
                    let n = (0.75 * plie(a, b, c).max(plie(b, c, d)) / 0.05).sqrt().ceil().clamp(1.0, 128.0) as usize;
                    for i in 1..=n {
                        let t = i as f64 / n as f64;
                        let u = 1.0 - t;
                        let q = if i == n { d } else { [0, 1].map(|j| u * u * u * a[j] + 3.0 * u * u * t * b[j] + 3.0 * u * t * t * c[j] + t * t * t * d[j]) };
                        ajoute(&mut cordes, ici, q);
                        ici = q;
                    }
                }
                _ => { ajoute(&mut cordes, ici, debut); ici = debut; }
            }
            k += 1 + nombres(f[k]);
        }
        ajoute(&mut cordes, ici, debut);
        // Aire signée, comptée depuis un point du tour : les grands nombres ne s'y perdent pas.
        let o = cordes.first().map_or([0.0; 2], |c| c[0]);
        let aire: f64 = cordes.iter().map(|[a, b]| (a[0] - o[0]) * (b[1] - o[1]) - (b[0] - o[0]) * (a[1] - o[1])).sum();
        Tour { cordes, sens: if aire < 0.0 { -1.0 } else { 1.0 } }
    }
    /// Vrai si `p` est dans la forme, à plus de `marge` de son bord.
    fn contient(&self, p: P, marge: f64) -> bool {
        let mut n = 0;
        for c in &self.cordes {
            let [a, b] = c;
            if a[1].min(b[1]) < p[1] + marge && a[1].max(b[1]) > p[1] - marge && loin(p, c) < marge { return false; }
            if (a[1] > p[1]) != (b[1] > p[1]) && a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) > p[0] { n += if b[1] > a[1] { 1 } else { -1 }; }
        }
        n != 0
    }
    /// Encombrement des cordes qui passent dans la boîte `b`, à `JOUR` près ; rien s'il n'y en a pas.
    fn dans(&self, b: &[f64; 4]) -> Option<[f64; 4]> {
        let m = f64::from(JOUR);
        let l = self.cordes.iter().map(|[a, c]| [a[0].min(c[0]), a[1].min(c[1]), a[0].max(c[0]), a[1].max(c[1])]).filter(|c| c[0] <= b[2] + m && c[2] >= b[0] - m && c[1] <= b[3] + m && c[3] >= b[1] - m);
        let r = l.fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |r, c| [r[0].min(c[0]), r[1].min(c[1]), r[2].max(c[2]), r[3].max(c[3])]);
        (r[0] <= r[2]).then(|| [r[0].max(b[0] - m), r[1].max(b[1] - m), r[2].min(b[2] + m), r[3].min(b[3] + m)])
    }
    /// Vrai si la forme tourne partout dans le même sens : ses parties ne s'annulent pas entre elles.
    fn franc(&self) -> bool {
        let l = &self.cordes;
        // Un polygone convexe, le cas courant : il tourne du même côté à chaque coin, et une seule fois.
        let suite = (0..l.len()).all(|k| l[k][1] == l[(k + 1) % l.len()][0]);
        let coude = |k: usize| { let ([a, b], [_, c]) = (l[k], l[(k + 1) % l.len()]); self.sens * ((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0])) };
        if suite && l.len() <= 4 && (0..l.len()).all(|k| coude(k) >= -1e-9) { return true; }
        let (bas, haut) = l.iter().flatten().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), p| (a.min(p[1]), b.max(p[1])));
        let mut b = Balai::new(self, 1, [bas, haut]);
        etages(&[self], 1, [bas, haut]).windows(2).all(|e| e[1] - e[0] < 1e-3 || { b.coupe((e[0] + e[1]) / 2.0); b.envers.is_none() })
    }
}
/// Les niveaux où un tour commence ou finit une corde, le long de l'axe `k` : entre deux, rien ne change de forme.
fn etages(l: &[&Tour], k: usize, [bas, haut]: P) -> Vec<f64> {
    let mut r: Vec<f64> = l.iter().flat_map(|t| &t.cordes).map(|c| c[0][k]).filter(|y| *y > bas && *y < haut).collect();
    r.extend([bas, haut]);
    r.sort_unstable_by(f64::total_cmp);
    r
}
/// Suit un tour d'étage en étage, et donne les intervalles qu'il y couvre.
struct Balai<'a> { tour: &'a Tour, k: usize, ordre: Vec<u32>, suivant: usize, actives: Vec<u32>, passages: Vec<(f64, f64)>, pleins: Vec<P>, envers: Option<f64> }
impl<'a> Balai<'a> {
    fn new(tour: &'a Tour, k: usize, [debut, fin]: P) -> Balai<'a> {
        let bas = |i: &u32| { let [a, b] = tour.cordes[*i as usize]; a[k].min(b[k]) };
        let mut ordre: Vec<u32> = (0..tour.cordes.len() as u32).filter(|i| { let [a, b] = tour.cordes[*i as usize]; a[k] != b[k] && a[k].min(b[k]) < fin && a[k].max(b[k]) > debut }).collect();
        ordre.sort_unstable_by(|a, b| bas(a).total_cmp(&bas(b)));
        Balai { tour, k, ordre, suivant: 0, actives: Vec::new(), passages: Vec::new(), pleins: Vec::new(), envers: None }
    }
    fn coupe(&mut self, y: f64) {
        let (l, k) = (&self.tour.cordes, self.k);
        while let Some(i) = self.ordre.get(self.suivant) { let [a, b] = l[*i as usize]; if a[k].min(b[k]) > y { break; } self.actives.push(*i); self.suivant += 1; }
        self.actives.retain(|i| { let [a, b] = l[*i as usize]; a[k].max(b[k]) > y });
        self.passages.clear();
        for i in &self.actives { let [a, b] = l[*i as usize]; self.passages.push((a[1 - k] + (y - a[k]) / (b[k] - a[k]) * (b[1 - k] - a[1 - k]), if b[k] > a[k] { 1.0 } else { -1.0 })); }
        self.passages.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        self.pleins.clear();
        // Sur l'axe des x, un tour direct entre dans la forme en descendant ; sur l'autre, en montant.
        let sens = self.tour.sens * if k == 1 { -1.0 } else { 1.0 };
        let (mut n, mut debut) = (0.0, 0.0);
        for (x, s) in &self.passages {
            let avant = n;
            n += s * sens;
            if avant == 0.0 { debut = *x; } else if n == 0.0 { if *x - debut > 1e-9 { if avant < 0.0 && *x - debut > MORDU { self.envers = Some(y); } self.pleins.push([debut, *x]); } }
        }
    }
}
/// Parcourt deux formes ensemble. Rend la longueur de leur bord commun, ou rien si elles se recouvrent.
fn parcourt(a: &Tour, b: &Tour, k: usize, bornes: P) -> Option<f64> {
    let (mut p, mut q, mut commun) = (Balai::new(a, k, bornes), Balai::new(b, k, bornes), 0.0);
    for e in etages(&[a, b], k, bornes).windows(2) {
        let (epais, y) = (e[1] - e[0], (e[0] + e[1]) / 2.0);
        if epais < 1e-3 { continue; }
        p.coupe(y);
        q.coupe(y);
        let (mut i, mut j) = (0, 0);
        while i < p.pleins.len() && j < q.pleins.len() {
            let ([a0, a1], [b0, b1]) = (p.pleins[i], q.pleins[j]);
            let (debut, fin) = (a0.max(b0), a1.min(b1));
            if fin - debut > MORDU {
                // Large ici, le recouvrement peut n'être qu'un cheveu le long d'un bord presque couché : son milieu touche alors un bord.
                let m = if k == 1 { [(debut + fin) / 2.0, y] } else { [y, (debut + fin) / 2.0] };
                if a.cordes.iter().chain(&b.cordes).all(|c| loin(m, c) > MORDU / 2.0) { return None; }
            } else if fin - debut > -f64::from(JOUR) { commun += epais; }
            if a1 < b1 { i += 1; } else { j += 1; }
        }
    }
    Some(commun)
}
fn loin(p: P, [a, b]: &[P; 2]) -> f64 {
    let d = [b[0] - a[0], b[1] - a[1]];
    let t = (((p[0] - a[0]) * d[0] + (p[1] - a[1]) * d[1]) / (d[0] * d[0] + d[1] * d[1])).clamp(0.0, 1.0);
    (a[0] + t * d[0] - p[0]).hypot(a[1] + t * d[1] - p[1])
}

/// Ce que deux formes dont les encombrements se touchent sont l'une pour l'autre.
fn lien<'a>(u: &B, v: &B, tours: impl Fn(bool) -> &'a Tour) -> Lien {
    let (bas, haut) = ([0, 1].map(|k| f64::from(u[k].max(v[k]))), [0, 1].map(|k| f64::from(u[k + 2].min(v[k + 2]))));
    for k in 0..2 { if haut[k] - bas[k] <= MORDU { return if haut[1 - k] - bas[1 - k] > COMMUN { Lien::Colle } else { Lien::Libre }; } }
    let (a, b) = (tours(false), tours(true));
    // Deux bords qui ne s'approchent nulle part : la place où ils pourraient se toucher se vide en quelques pas.
    let mut place = [bas[0], bas[1], haut[0], haut[1]];
    for t in [a, b, a, b, a, b] {
        if let Some(p) = t.dans(&place) { if p == place { break; } place = p; continue; }
        let dedans = |a: &Tour, b: &Tour| a.cordes.first().is_some_and(|c| b.contient(c[0], 0.0));
        return if dedans(a, b) || dedans(b, a) { Lien::Croise } else { Lien::Libre };
    }
    // Le cas courant, une forme posée sur une autre : un point bien au fond des deux le dit aussitôt.
    let fond = |x: f64, y: f64| { let p = [0, 1].map(|k| bas[k] + [x, y][k] * (haut[k] - bas[k])); a.contient(p, 0.5) && b.contient(p, 0.5) };
    if [(0.5, 0.5), (0.3, 0.37), (0.7, 0.63), (0.33, 0.7), (0.67, 0.3)].into_iter().any(|(x, y)| fond(x, y)) { return Lien::Croise; }
    match parcourt(a, b, 1, [bas[1], haut[1]]) {
        None => Lien::Croise,
        Some(n) if n > COMMUN => Lien::Colle,
        // Un bord commun tout à fait couché ne se voit qu'en parcourant l'autre axe.
        _ => match parcourt(a, b, 0, [bas[0], haut[0]]) { None => Lien::Croise, Some(n) if n > COMMUN => Lien::Colle, _ => Lien::Libre },
    }
}

/// Paires de formes dont les encombrements se touchent, la plus ancienne d'abord.
fn paires(formes: &[Forme]) -> Vec<(u32, u32)> {
    let mut ordre: Vec<u32> = (0..formes.len() as u32).collect();
    ordre.sort_unstable_by(|a, b| formes[*a as usize].1[0].total_cmp(&formes[*b as usize].1[0]));
    let (mut r, mut ouvertes): (Vec<(u32, u32)>, Vec<u32>) = (Vec::new(), Vec::new());
    for i in ordre {
        let b = &formes[i as usize].1;
        ouvertes.retain(|j| formes[*j as usize].1[2] + JOUR >= b[0]);
        for j in &ouvertes { let c = &formes[*j as usize].1; if c[1] <= b[3] + JOUR && b[1] <= c[3] + JOUR { r.push((i.min(*j), i.max(*j))); } }
        ouvertes.push(i);
    }
    r.sort_unstable_by_key(|(a, b)| (*b, *a));
    r
}

/// Encombrement d'un tracé quelconque, trait et halo compris ; tout l'écran pour ce qui n'est pas un simple tracé.
fn encombrement(f: &[f32]) -> B {
    if f[0] < 0.0 { return [f32::NEG_INFINITY, f32::NEG_INFINITY, f32::INFINITY, f32::INFINITY]; }
    let mut k = commandes(f);
    let m = 1.0 + 2.0 * f[0] + if k >= TETE + 3 && f[k - 3] == 6.0 { f[k - 2] } else { 0.0 };
    let mut b = [f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY];
    while k < f.len() { let n = nombres(f[k]); for p in f[k + 1..k + 1 + n].chunks_exact(2) { b = [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]; } k += 1 + n; }
    [b[0] - m, b[1] - m, b[2] + m, b[3] + m]
}
fn touche(a: &B, b: &B) -> bool { a[0] <= b[2] && b[0] <= a[2] && a[1] <= b[3] && b[1] <= a[3] }

/// Les mêmes commandes, parcourues dans l'autre sens.
fn retourne(f: &[f32], r: &mut Vec<f32>) {
    let (mut k, mut chemin): (usize, Vec<&[f32]>) = (0, Vec::new());
    let rends = |l: &mut Vec<&[f32]>, r: &mut Vec<f32>| {
        let ferme = l.last().is_some_and(|c| c[0] == 4.0);
        if ferme { l.pop(); }
        let Some(c) = l.last() else { return };
        r.extend([1.0, c[c.len() - 2], c[c.len() - 1]]);
        for i in (1..l.len()).rev() {
            let (c, a) = (l[i], l[i - 1]);
            let fin = [a[a.len() - 2], a[a.len() - 1]];
            if c[0] == 3.0 { r.extend([3.0, c[3], c[4], c[1], c[2], fin[0], fin[1]]); } else { r.extend([2.0, fin[0], fin[1]]); }
        }
        if ferme { r.push(4.0); }
        l.clear();
    };
    while k < f.len() { if f[k] == 1.0 { rends(&mut chemin, r); } chemin.push(&f[k..k + 1 + nombres(f[k])]); k += 1 + nombres(f[k]); }
    rends(&mut chemin, r);
}

/// Réunit dans `flux` les formes collées. Chaque groupe prend la place de sa première forme : rien de ce qui se dessine entre
/// elles ne touche celles qui avancent.
pub fn assemble(flux: &mut Vec<f32>, formes: &[Forme], liens: &mut Liens) {
    if formes.len() < 2 { return; }
    let paires = paires(formes);
    if paires.is_empty() { return; }
    let fin = |d: usize| d + TETE + flux[d + TETE - 1] as usize;
    // Les autres tracés, dans l'ordre : une forme ne passe pas devant celui qu'elle touche.
    let (premiere, derniere) = paires.iter().fold((usize::MAX, 0), |(a, b), c| (a.min(formes[c.0 as usize].0), b.max(formes[c.1 as usize].0)));
    let (mut autres, mut i, mut k): (Vec<(usize, B)>, usize, usize) = (Vec::new(), premiere, formes.partition_point(|x| x.0 < premiere));
    while i < derniere { let f = fin(i); if formes.get(k).is_some_and(|x| x.0 == i) { k += 1; } else { autres.push((i, encombrement(&flux[i..f]))); } i = f; }
    // Pour chaque forme, le dernier tracé qui l'arrête ; la recherche reprend où elle s'était arrêtée.
    let mut arrets: Vec<(usize, Option<usize>)> = vec![(usize::MAX, None); formes.len()];
    let mut patience = PATIENCE;
    let mut passe = |m: u32, place: usize| {
        let ((ici, boite), (vu, arret)) = (formes[m as usize], &mut arrets[m as usize]);
        if arret.is_none() && *vu > place {
            let entre = &autres[autres.partition_point(|x| x.0 < place)..autres.partition_point(|x| x.0 < ici.min(*vu))];
            patience = patience.saturating_sub(1 + entre.len());
            (*vu, *arret) = (place, entre.iter().rev().find(|x| touche(&x.1, &boite)).map(|x| x.0));
        }
        patience > 0 && arret.is_none_or(|x| x < place)
    };
    let tours: Vec<std::cell::OnceCell<Tour>> = formes.iter().map(|_| std::cell::OnceCell::new()).collect();
    let tour = |i: u32| tours[i as usize].get_or_init(|| { let d = formes[i as usize].0; let f = &flux[d..fin(d)]; Tour::lit(&f[commandes(f)..]) });
    let marques: Vec<std::cell::OnceCell<u64>> = formes.iter().map(|_| std::cell::OnceCell::new()).collect();
    let marque = |i: u32| *marques[i as usize].get_or_init(|| { let d = formes[i as usize].0; let f = &flux[d..fin(d)]; empreinte(&f[commandes(f)..]) });
    let connus = std::mem::take(liens);
    let (mut colles, mut croises): (Vec<(u32, u32)>, Vec<Vec<u32>>) = (Vec::new(), vec![Vec::new(); formes.len()]);
    for (a, b) in paires {
        // Un tracé les sépare : la seconde ne rejoindra jamais la première, ni rien de plus ancien.
        if !passe(b, formes[a as usize].0) { continue; }
        let cle = [marque(a), marque(b)];
        let ici = connus.get(&cle).copied().unwrap_or_else(|| lien(&formes[a as usize].1, &formes[b as usize].1, |second| tour(if second { b } else { a })));
        liens.insert(cle, ici);
        match ici {
            Lien::Libre => {}
            Lien::Colle => colles.push((a, b)),
            Lien::Croise => { croises[a as usize].push(b); croises[b as usize].push(a); }
        }
    }
    if colles.is_empty() { return; }

    let (mut groupe, mut membres): (Vec<u32>, Vec<Vec<u32>>) = ((0..formes.len() as u32).collect(), (0..formes.len() as u32).map(|i| vec![i]).collect());
    for (a, b) in colles {
        let (g, h) = (groupe[a as usize].min(groupe[b as usize]) as usize, groupe[a as usize].max(groupe[b as usize]) as usize);
        if g == h { continue; }
        // Un groupe porte le rang de sa première forme.
        let libre = |m: u32| croises[m as usize].iter().all(|x| groupe[*x as usize] as usize != g && !(*x as usize > g && *x < m));
        if !membres[h].iter().all(|m| libre(*m) && passe(*m, formes[g].0)) { continue; }
        let l = std::mem::take(&mut membres[h]);
        for m in &l { groupe[*m as usize] = g as u32; }
        membres[g].extend(l);
    }
    if membres.iter().all(|m| m.len() < 2) { return; }

    let mut r: Vec<f32> = Vec::with_capacity(flux.len() + 64);
    let (mut i, mut k) = (0, 0);
    while i < flux.len() {
        let suite = fin(i);
        if formes.get(k).is_none_or(|x| x.0 != i) { r.extend_from_slice(&flux[i..suite]); i = suite; continue; }
        let l = &mut membres[k];
        if groupe[k] as usize == k && l.len() == 1 { r.extend_from_slice(&flux[i..suite]); } else if groupe[k] as usize == k {
            l.sort_unstable();
            reunit(flux, formes, l, tour, &mut r);
        }
        (i, k) = (suite, k + 1);
    }
    *flux = r;
}

/// Écrit un groupe : un tracé par teinte, et une mosaïque s'il y en a plusieurs.
fn reunit<'a>(flux: &[f32], formes: &[Forme], l: &[u32], tour: impl Fn(u32) -> &'a Tour, r: &mut Vec<f32>) {
    let debut = r.len();
    r.extend([MOSAIQUE, 0.0, f32::INFINITY, f32::INFINITY, f32::NEG_INFINITY, f32::NEG_INFINITY, 0.0, 0.0, 0.0, 0.0, 0.0]);
    let trace = |i: u32| { let d = formes[i as usize].0; &flux[d..d + TETE + flux[d + TETE - 1] as usize] };
    // Seules se confondent des formes d'une même teinte, sans dégradé, qui tournent partout dans un seul sens.
    let unie = |f: &[f32]| f.get(TETE) == Some(&1.0);
    let mut fait = vec![false; l.len()];
    let mut nb = 0;
    for k in 0..l.len() {
        let b = formes[l[k] as usize].1;
        for d in 0..2 { r[debut + 2 + d] = r[debut + 2 + d].min(b[d]); r[debut + 4 + d] = r[debut + 4 + d].max(b[d + 2]); }
        if fait[k] { continue; }
        let (f, ici) = (trace(l[k]), r.len());
        r.extend_from_slice(f);
        nb += 1;
        if !unie(f) || !l[k + 1..].iter().zip(&fait[k + 1..]).any(|(m, x)| !x && trace(*m)[5..9] == f[5..9]) || !tour(l[k]).franc() { continue; }
        for j in k + 1..l.len() {
            let g = trace(l[j]);
            if fait[j] || !unie(g) || g[5..9] != f[5..9] || !tour(l[j]).franc() { continue; }
            fait[j] = true;
            if tour(l[j]).sens == tour(l[k]).sens { r.extend_from_slice(&g[TETE..]); } else { retourne(&g[TETE..], r); }
        }
        r[ici + TETE - 1] = (r.len() - ici - TETE) as f32;
    }
    if nb == 1 { r.drain(debut..debut + TETE); return; }
    r.push(FIN);
    r.extend([0.0; TETE - 1]);
    r[debut + 1] = (r.len() - debut) as f32;
}
