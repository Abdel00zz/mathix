//! Prépare l'image pour la carte graphique. La liste de dessin est découpée en carreaux de seize pixels : chacun ne garde
//! que les traits qui le touchent. La carte calcule ensuite, pour chaque pixel, la part exacte que le tracé recouvre : les
//! bords sont lisses à toutes les tailles, sans rien suréchantillonner.
//!
//! Pour savoir si un pixel est dans une surface, on compte les contours franchis en venant de sa gauche. `tour` donne ce
//! compte au coin haut gauche du carreau. Un contour qui franchit le bord gauche le change plus bas : un trait vertical,
//! posé sur ce bord, le dit à la carte.
use super::images::{CADRE_GRAINS, COINS, GRAINS, IMAGE, UN_GRAIN};
use super::liste::{Liste, NUANCE, PENTE, TETE};
use super::mosaique::MOSAIQUE;
use super::toiles::{CARRE, SUITE, contour};

/// Côté d'un carreau, en pixels.
pub const COTE: f64 = 16.0;
/// Nombres d'un carreau : place, largeur et tour, encre, plats ; surface (début, nombre), trait (début, nombre) ;
/// découpe (début, nombre et tour).
pub const CARREAU: usize = 10;
/// Nombres d'un carré de surface lisse ou d'un ourlet : quatre coins et leurs normales, fond, trait, réglages, profondeurs.
pub const TOILE: usize = 32;
/// Nombres d'une image : ses coins, son cadre visible, puis opacité, taille, début et contenu.
pub const TABLEAU: usize = 24;
/// Nombres d'un grain : place, rayon, teinte ; opacité, genre, halo ; cadre visible.
pub const GRAIN: usize = 12;
/// Écart permis entre une courbe et sa ligne brisée, en pixels.
const ECART: f64 = 0.06;
/// Écart sous lequel deux points d'un même chemin n'en font qu'un.
const PRES: f64 = 0.01;

type P = [f64; 2];
/// Traits droits rangés par carreau, dans l'encombrement d'un tracé.
#[derive(Default)]
struct Grille { x: usize, y: usize, l: usize, h: usize, sacs: Vec<(u32, [f32; 4])>, bornes: Vec<u32>, tours: Vec<i32>,
    /// Angles vifs qui touchent chaque carreau.
    vifs: Vec<u32> }
/// Un angle vif : le sommet, les deux directions, et le côté où il dépasse.
struct Vif { p: P, d: P, e: P, bout: P, cote: f64 }
#[derive(Default)]
struct Decoupe { x: usize, y: usize, l: usize, h: usize, cases: Vec<(u32, u32, i32)> }
impl Decoupe {
    /// Ce que la découpe laisse voir d'un carreau : ses traits, leur nombre et le tour ; rien et zéro s'il est dehors.
    fn case(&self, x: usize, y: usize) -> (u32, u32, i32) { if x >= self.x && y >= self.y && x < self.x + self.l && y < self.y + self.h { self.cases[(y - self.y) * self.l + x - self.x] } else { (0, 0, 0) } }
}
/// Part d'une forme dans un carreau de mosaïque : ses traits (début, nombre), son tour, son encre.
type Part = (u32, [f32; 4]);

#[derive(Default)]
pub struct Carreaux {
    pub carreaux: Vec<u32>,
    /// Traits droits : x0, y0, x1, y1.
    pub traits: Vec<f32>,
    /// Encres : trait, surface, puis demi-épaisseur, halo, force et genre ; un dégradé en ajoute trois.
    pub encres: Vec<f32>,
    /// Surfaces lisses, `TOILE` nombres par carré ou par ourlet.
    pub toiles: Vec<f32>,
    /// Images et grains d'une simulation, `TABLEAU` et `GRAIN` nombres chacun.
    pub images: Vec<f32>,
    pub grains: Vec<f32>,
    /// Ordre des dessins : genre (0 : carreaux, 1 : toiles, 2 : images, 3 : grains), début et fin.
    pub ordre: Vec<[u32; 3]>,
    /// Ourlets des surfaces opaques, puis surfaces transparentes, en attente : ils se posent après toutes les surfaces opaques.
    ourlets: Vec<f32>, voiles: Vec<f32>,
    /// Après chaque tracé : sa fin dans la liste, puis la taille des six suites.
    reperes: Vec<[usize; 7]>,
    points: Vec<P>,
    /// Rang de chaque point le long du tracé, de 0 à 1, quand ses teintes le suivent.
    rangs: Vec<f32>,
    /// Morceaux du tracé : début, fin, et s'il se referme.
    chemins: Vec<(usize, usize, bool)>,
    fond: Grille, trait_: Grille, tri: Vec<[f32; 4]>, vifs: Vec<Vif>,
    decoupe: Option<Decoupe>,
    parts: Vec<Part>,
}

impl Grille {
    /// Prend l'encombrement `[x0, y0, x1, y1]`, en carreaux et dans l'image.
    fn ouvre(&mut self, b: [f64; 4], l: usize, h: usize) -> bool {
        let borne = |v: f64, n: usize| (v / COTE).floor().clamp(0.0, n as f64) as usize;
        let (x, y) = (borne(b[0], l), borne(b[1], h));
        let (x1, y1) = (borne(b[2] + COTE, l), borne(b[3] + COTE, h));
        (self.x, self.y, self.l, self.h) = (x, y, x1.saturating_sub(x), y1.saturating_sub(y));
        self.sacs.clear();
        self.tours.clear();
        self.tours.resize(self.l * self.h, 0);
        self.vifs.clear();
        self.vifs.resize(self.l * self.h, 0);
        self.l * self.h > 0
    }
    /// Un bord de surface, de `a` vers `b`.
    fn bord(&mut self, a: P, b: P) {
        let (haut, bas, signe) = if a[1] <= b[1] { (a, b, 1) } else { (b, a, -1) };
        let (y0, y1) = (self.y as f64 * COTE, (self.y + self.h) as f64 * COTE);
        if bas[1] < y0 || haut[1] >= y1 { return; }
        let pente = (bas[0] - haut[0]) / (bas[1] - haut[1]);
        let (g, d) = (haut[0].min(bas[0]), haut[0].max(bas[0]));
        let x_a = |y: f64| (haut[0] + (y - haut[1]) * pente).clamp(g, d);
        let r0 = ((haut[1] / COTE).floor() as i64).max(self.y as i64);
        let r1 = ((bas[1] / COTE).floor() as i64).min((self.y + self.h) as i64 - 1);
        for r in r0..=r1 {
            let (yt, yb) = (r as f64 * COTE, (r + 1) as f64 * COTE);
            let debut = if haut[1] < yt { [x_a(yt), yt] } else { haut };
            let fin = if bas[1] > yb { [x_a(yb), yb] } else { bas };
            let ligne = (r as usize - self.y) * self.l;
            if haut[1] < yt {
                let c = (debut[0] / COTE).floor() as i64 + 1 - self.x as i64;
                if c < self.l as i64 { self.tours[ligne + c.max(0) as usize] += signe; }
            }
            self.rangee(ligne, debut, fin, signe, yb);
        }
    }
    /// Le même bord, dans une rangée de carreaux.
    fn rangee(&mut self, ligne: usize, a: P, b: P, signe: i32, bas: f64) {
        let (ca, cb) = ((a[0] / COTE).floor() as i64, (b[0] / COTE).floor() as i64);
        let (g, d) = (ca.min(cb), ca.max(cb));
        let y_a = |c: i64| (a[1] + (c as f64 * COTE - a[0]) / (b[0] - a[0]) * (b[1] - a[1])).clamp(a[1], b[1]);
        let droite = cb > ca;
        for c in g.max(self.x as i64)..=d.min((self.x + self.l) as i64 - 1) {
            let (gauche, y_g) = (c as f64 * COTE, if c > g { y_a(c) } else { 0.0 });
            let bout = |c: i64| [c as f64 * COTE, y_a(c)];
            let entre = if c == ca { a } else if droite { [gauche, y_g] } else { bout(c + 1) };
            let sort = if c == cb { b } else if droite { bout(c + 1) } else { [gauche, y_g] };
            let k = (ligne + (c - self.x as i64) as usize) as u32;
            let mut pose = |a: P, b: P| if a[1] as f32 != b[1] as f32 { self.sacs.push((k, [a[0] as f32, a[1] as f32, b[0] as f32, b[1] as f32])); };
            if signe > 0 { pose(entre, sort); } else { pose(sort, entre); }
            if c > g { if droite == (signe > 0) { pose([gauche, bas], [gauche, y_g]); } else { pose([gauche, y_g], [gauche, bas]); } }
        }
    }
    /// Un trait d'encre, avec sa portée `r` tout autour ; `suite` nombres l'accompagnent.
    fn encre(&mut self, a: P, b: P, r: f64, suite: &[[f32; 4]]) {
        self.pose(a, b, r, [a[0] as f32, a[1] as f32, b[0] as f32, b[1] as f32], suite);
    }
    /// Un angle vif, après tous les traits.
    fn angle(&mut self, v: &Vif, r: f64) {
        let avant = self.sacs.len();
        self.pose(v.p, v.bout, r, [v.p[0] as f32, v.p[1] as f32, v.d[0] as f32, v.d[1] as f32], &[[v.e[0] as f32, v.e[1] as f32, v.cote as f32, 0.0]]);
        for k in (avant..self.sacs.len()).step_by(2) { self.vifs[self.sacs[k].0 as usize] += 1; }
    }
    /// Range `trait_` et sa suite dans tous les carreaux à moins de `r` du segment `ab`.
    fn pose(&mut self, a: P, b: P, r: f64, trait_: [f32; 4], suite: &[[f32; 4]]) {
        let (haut, bas) = if a[1] <= b[1] { (a, b) } else { (b, a) };
        let borne = |v: f64, d: usize, n: usize| ((v / COTE).floor() as i64).clamp(d as i64 - 1, (d + n) as i64);
        if self.l * self.h == 1 { self.sacs.push((0, trait_)); self.sacs.extend(suite.iter().map(|s| (0, *s))); return; }
        for l in borne(haut[1] - r, self.y, self.h).max(self.y as i64)..=borne(bas[1] + r, self.y, self.h).min((self.y + self.h) as i64 - 1) {
            let x_a = |y: f64| if y <= haut[1] { haut[0] } else if y >= bas[1] { bas[0] } else { haut[0] + (y - haut[1]) / (bas[1] - haut[1]) * (bas[0] - haut[0]) };
            let (u, v) = (x_a(l as f64 * COTE - r), x_a((l + 1) as f64 * COTE + r));
            for c in borne(u.min(v) - r, self.x, self.l).max(self.x as i64)..=borne(u.max(v) + r, self.x, self.l).min((self.x + self.l) as i64 - 1) {
                let k = ((l as usize - self.y) * self.l + c as usize - self.x) as u32;
                self.sacs.push((k, trait_));
                self.sacs.extend(suite.iter().map(|s| (k, *s)));
            }
        }
    }
    /// Range les traits carreau par carreau, dans l'ordre où ils sont venus. `bornes` dit où commence chacun.
    fn range(&mut self, tri: &mut Vec<[f32; 4]>) {
        let n = self.l * self.h;
        self.bornes.clear();
        // Une facette ou une lettre tient souvent dans un seul carreau : rien à trier.
        if n == 1 { self.bornes.extend([0, self.sacs.len() as u32]); tri.clear(); tri.extend(self.sacs.iter().map(|s| s.1)); return; }
        self.bornes.resize(n + 1, 0);
        for s in &self.sacs { self.bornes[s.0 as usize + 1] += 1; }
        for k in 0..n { self.bornes[k + 1] += self.bornes[k]; }
        tri.clear();
        tri.resize(self.sacs.len(), [0.0; 4]);
        for (k, s) in &self.sacs { let i = &mut self.bornes[*k as usize]; tri[*i as usize] = *s; *i += 1; }
        for k in (1..=n).rev() { self.bornes[k] = self.bornes[k - 1]; }
        if n > 0 { self.bornes[0] = 0; }
    }
    /// Du compte de chaque rangée à celui de chaque carreau.
    fn cumule(&mut self) { if self.l > 0 { for l in self.tours.chunks_exact_mut(self.l) { for k in 1..l.len() { l[k] += l[k - 1]; } } } }
}

fn ecart(a: P, b: P) -> f64 { (a[0] - b[0]).hypot(a[1] - b[1]) }
/// Chaque sommet où la ligne tourne vraiment : son rang, sa place, les directions d'arrivée et de départ. Une courbe
/// réduite à des cordes tourne si peu à chacune que ses angles se confondent avec un arrondi.
fn tournants(l: &[P], ferme: bool, mut f: impl FnMut(usize, P, P, P)) {
    let sens = |a: P, b: P| { let n = ecart(a, b); (n > 1e-6).then(|| [(b[0] - a[0]) / n, (b[1] - a[1]) / n]) };
    let n = l.len();
    // Un contour fermé répète parfois son premier point : le dernier côté est alors nul.
    let fin = if ferme && n > 1 && ecart(l[n - 1], l[0]) < 1e-6 { n - 1 } else { n };
    if fin < 2 { return; }
    let mut avant = if ferme { sens(l[fin - 1], l[0]) } else { None };
    for k in 0..if ferme { fin } else { fin - 1 } {
        let Some(v) = sens(l[k], l[(k + 1) % fin]) else { continue };
        if let Some(u) = avant && u[0] * v[0] + u[1] * v[1] < 0.985 { f(k, l[k], u, v); }
        avant = Some(v);
    }
}
/// Direction vers l'extérieur d'un angle, et cosinus de la moitié de son tournant.
fn bissectrice(u: P, v: P) -> (P, f64) { let m = [u[0] - v[0], u[1] - v[1]]; let n = m[0].hypot(m[1]).max(1e-12); (m.map(|x| x / n), ((1.0 + u[0] * v[0] + u[1] * v[1]).max(0.0) / 2.0).sqrt()) }
/// L'angle vif de demi-épaisseur `demi`, ou rien si sa pointe dépasse quatre fois l'épaisseur.
fn vif(p: P, u: P, v: P, demi: f64) -> Option<Vif> {
    let (m, c) = bissectrice(u, v);
    if c < 0.25 { return None; }
    Some(Vif { p, d: u, e: v, bout: [p[0] + m[0] * demi / c, p[1] + m[1] * demi / c], cote: if u[0] * v[1] - u[1] * v[0] > 0.0 { 1.0 } else { -1.0 } })
}
fn milieu(a: P, b: P, t: f64) -> P { [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t] }
/// Dégradé d'un tracé, ses teintes intermédiaires, et où la suite reprend.
fn penche(f: &[f32]) -> (Option<&[f32]>, &[f32], usize) {
    let mut k = TETE;
    let pente = if f.get(k) == Some(&5.0) { k += PENTE; Some(&f[TETE + 1..TETE + PENTE]) } else { None };
    let milieu: &[f32] = if f.get(k) == Some(&7.0) { let n = f[k + 1] as usize * NUANCE; k += 2 + n; &f[k - n..k] } else { &[] };
    (pente, milieu, k)
}
/// Couleur telle que l'écran la garde, sur huit bits.
fn teinte(c: &[f32]) -> [f32; 3] { [c[0], c[1], c[2]].map(|x| (x.clamp(0.0, 1.0) * 255.0).round() / 255.0) }

/// Tour d'un carreau, tel que la carte le lit.
fn tour(n: i32) -> u32 { (n.clamp(-30_000, 30_000) + 32_768) as u32 }

/// Un carré de surface lisse, en tracé ordinaire d'une seule teinte.
fn a_plat(f: &[f32]) -> Vec<f32> {
    let c = contour(f);
    let mut r = vec![0.0, f[1], f[2], f[3], 0.0, f[1], f[2], f[3], f[4], 0.0, 13.0, 1.0, c[0][0], c[0][1]];
    for p in &c[1..] { r.extend([2.0, p[0], p[1]]); }
    r.push(4.0);
    r
}

impl Carreaux {
    /// Prépare l'image de `liste`. Rend, pour chaque suite, combien de nombres n'ont pas changé depuis la fois d'avant.
    pub fn prepare(&mut self, liste: &Liste, garde: usize) -> [usize; 6] {
        let garde = if self.decoupe.is_some() { 0 } else { garde };
        while self.reperes.last().is_some_and(|r| r[0] > garde || liste.flux.get(r[0]) == Some(&CARRE)) { self.reperes.pop(); }
        let [mut i, a, b, c, d, e, g] = self.reperes.last().copied().unwrap_or_default();
        self.carreaux.truncate(a);
        self.traits.truncate(b);
        self.encres.truncate(c);
        self.toiles.truncate(d);
        self.images.truncate(e);
        self.grains.truncate(g);
        let reste = [(a / CARREAU) as u32, (d / TOILE) as u32, (e / TABLEAU) as u32, (g / GRAIN) as u32];
        while let Some(o) = self.ordre.last_mut() { let n = reste[o[0] as usize]; if o[1] < n { o[2] = o[2].min(n); break; } self.ordre.pop(); }
        self.decoupe = None;
        let (l, h) = ((liste.l / COTE).ceil().max(1.0) as usize, (liste.h.round() / COTE).ceil().max(1.0) as usize);
        let f = &liste.flux[..];
        while i < f.len() {
            let fin = i + if f[i] == MOSAIQUE { f[i + 1] as usize } else { TETE + f[i + TETE - 1] as usize };
            let surface = f[i] == CARRE && self.decoupe.is_none();
            if f[i] == -2.0 { self.decoupe = None; } else if f[i] == CARRE { if self.decoupe.is_some() { self.trace(&a_plat(&f[i..fin]), l, h); } else { self.toile(&f[i..fin]); } } else if f[i] == MOSAIQUE { self.mosaique(&f[i + TETE..fin - TETE], l, h); } else if f[i] == IMAGE { self.image(&f[i..fin]); } else if f[i] == GRAINS { self.grains(&f[i..fin]); } else { self.trace(&f[i..fin], l, h); }
            self.suit();
            i = fin;
            // On ne reprend pas l'image au milieu d'une suite de surfaces : leurs ourlets attendent encore.
            if surface { if f.get(i) == Some(&CARRE) { continue; } self.acheve_surfaces(); self.suit(); }
            self.reperes.push([i, self.carreaux.len(), self.traits.len(), self.encres.len(), self.toiles.len(), self.images.len(), self.grains.len()]);
        }
        [a, b, c, d, e, g]
    }

    /// Prolonge le dessin en cours, ou en ouvre un autre si le genre a changé.
    fn suit(&mut self) {
        for (genre, fin) in [(0, (self.carreaux.len() / CARREAU) as u32), (1, (self.toiles.len() / TOILE) as u32), (2, (self.images.len() / TABLEAU) as u32), (3, (self.grains.len() / GRAIN) as u32)] {
            let fait = self.ordre.iter().rev().find(|o| o[0] == genre).map_or(0, |o| o[2]);
            if fin <= fait { continue; }
            match self.ordre.last_mut() { Some(o) if o[0] == genre => o[2] = fin, _ => self.ordre.push([genre, fait, fin]) }
        }
    }

    fn image(&mut self, f: &[f32]) { self.images.extend(&f[TETE..TETE + COINS]); self.images.extend(&f[1..7]); self.images.extend([0.0; TABLEAU - COINS - 6]); }
    fn grains(&mut self, f: &[f32]) {
        let cadre = &f[TETE..TETE + CADRE_GRAINS];
        for g in f[TETE + CADRE_GRAINS..].chunks_exact(UN_GRAIN) { self.grains.extend(&g[..4]); self.grains.extend([f[1] * g[4], f[2], f[3], f[4]]); self.grains.extend(cadre); }
    }

    fn acheve_surfaces(&mut self) { self.toiles.append(&mut self.ourlets); self.toiles.append(&mut self.voiles); }
    /// Un carré de surface lisse : son intérieur, puis un ourlet le long de chaque bord libre. Il adoucit ce bord ou en
    /// porte le contour.
    fn toile(&mut self, f: &[f32]) {
        let c = contour(f);
        let (s, prof) = (&f[TETE + 16..TETE + SUITE], &f[TETE + 22..TETE + 26]);
        let (fond, encre, demi) = ([f[5], f[6], f[7], f[8]], [s[2], s[3], s[4], s[5]], f[9]);
        // La profondeur décide, pixel par pixel, entre surfaces opaques : leur ordre est libre, et un ourlet adouci ne
        // se fait plus recouvrir par la surface qui passe derrière lui.
        let (dedans, bords) = if f[8] >= 0.995 { (&mut self.toiles, &mut self.ourlets) } else { (&mut self.voiles, &mut Vec::new()) };
        dedans.extend(&f[TETE..TETE + 16]);
        // Quatre teintes, une par coin : l'opacité prend alors la place du contour.
        let nues = f.get(TETE + SUITE..TETE + SUITE + 4);
        dedans.extend(nues.unwrap_or(&fond));
        dedans.extend(encre);
        dedans.extend(if nues.is_some() { [s[0], f[8], s[1], 2.0] } else { [s[0], demi, s[1], 0.0] });
        dedans.extend(prof);
        let centre = [0, 1].map(|d| c.iter().map(|p| p[d]).sum::<f32>() / 4.0);
        // Dans un plan partagé, l'ourlet suit la pente du plan : il passe sous la surface qui recouvre la sienne, et sur l'autre.
        let pente = if s[1] as u32 & 256 == 0 { [0.0; 2] } else {
            let d = |k: usize| [c[k][0] - c[0][0], c[k][1] - c[0][1], prof[k] - prof[0]];
            [(1, 2), (2, 3)].into_iter().map(|(i, j)| { let (a, b) = (d(i), d(j)); (a[0] * b[1] - a[1] * b[0], a, b) }).max_by(|x, y| x.0.abs().total_cmp(&y.0.abs())).filter(|x| x.0.abs() > 1e-3).map_or([0.0; 2], |(n, a, b)| [(a[2] * b[1] - b[2] * a[1]) / n, (b[2] * a[0] - a[2] * b[0]) / n])
        };
        for k in 0..4 {
            if s[1] as u32 >> k & 1 == 0 { continue; }
            let (a, b) = (c[k], c[(k + 1) % 4]);
            let d = [b[0] - a[0], b[1] - a[1]];
            let long = d[0].hypot(d[1]).max(1e-6);
            let mut n = [d[1] / long, -d[0] / long];
            if (a[0] - centre[0]) * n[0] + (a[1] - centre[1]) * n[1] < 0.0 { n = [-n[0], -n[1]]; }
            let normale = |k: usize| { let i = TETE + 4 * (k % 4); [f[i + 2], f[i + 3]] };
            let (p, q) = (normale(k), normale(k + 1));
            bords.extend([a[0], a[1], p[0], p[1], b[0], b[1], q[0], q[1], n[0], n[1], demi + 1.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
            bords.extend(fond);
            bords.extend(encre);
            bords.extend([s[0], demi, 0.0, 1.0]);
            bords.extend([prof[k], prof[(k + 1) % 4], (n[0] * pente[0] + n[1] * pente[1]) * (demi + 1.0), 0.0]);
        }
        if f[8] < 0.995 { let l = std::mem::take(bords); self.voiles.extend(l); }
    }

    /// Lit le contour et le réduit à des lignes droites. Rend son encombrement.
    fn aplatit(&mut self, f: &[f32], long: bool) -> [f64; 4] {
        self.points.clear();
        self.rangs.clear();
        let mut rang = 0.0f32;
        self.chemins.clear();
        self.vifs.clear();
        let (mut k, mut debut) = (0, 0);
        let p = |k: usize| [f64::from(f[k]), f64::from(f[k + 1])];
        // Un point posé sur le précédent, à un centième de pixel près, donnerait au trait une direction au hasard.
        fn ajoute(l: &mut Vec<P>, debut: usize, p: P) { if l.len() == debut || ecart(l[l.len() - 1], p) > PRES { l.push(p); } }
        while k < f.len() {
            match f[k] as u8 {
                1 => { if self.points.len() > debut { self.chemins.push((debut, self.points.len(), false)); } debut = self.points.len(); self.points.push(p(k + 1)); k += 3; rang -= 1.0; }
                2 => { ajoute(&mut self.points, debut, p(k + 1)); k += 3; }
                3 => {
                    let (a, b, c, d) = (self.points.last().copied().unwrap_or_else(|| p(k + 1)), p(k + 1), p(k + 3), p(k + 5));
                    // Nombre de cordes qui tient la courbe dans l'écart permis (formule de Wang).
                    let plie = |a: P, b: P, c: P| (a[0] - 2.0 * b[0] + c[0]).hypot(a[1] - 2.0 * b[1] + c[1]);
                    let n = (0.75 * plie(a, b, c).max(plie(b, c, d)) / ECART).sqrt().ceil().clamp(1.0, 256.0) as usize;
                    for i in 1..n { let t = i as f64 / n as f64; let (x, y, z) = (milieu(a, b, t), milieu(b, c, t), milieu(c, d, t)); let (x, y) = (milieu(x, y, t), milieu(y, z, t)); ajoute(&mut self.points, debut, milieu(x, y, t)); if long { self.rangs.resize(self.points.len(), rang + t as f32); } }
                    ajoute(&mut self.points, debut, d);
                    k += 7;
                }
                _ => { if self.points.len() > debut { if self.points.len() > debut + 1 && ecart(self.points[debut], self.points[self.points.len() - 1]) <= PRES { self.points.pop(); } self.chemins.push((debut, self.points.len(), true)); let q = self.points[debut]; debut = self.points.len(); self.points.push(q); } k += 1; rang -= 1.0; }
            }
            rang += 1.0;
            if long { self.rangs.resize(self.points.len(), rang); }
        }
        if rang > 0.0 { for r in &mut self.rangs { *r /= rang; } }
        if self.points.len() > debut + 1 || (self.points.len() > debut && self.chemins.is_empty()) { self.chemins.push((debut, self.points.len(), false)); }
        self.points.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])])
    }

    fn surface(&mut self, b: [f64; 4], l: usize, h: usize) {
        if !self.fond.ouvre(b, l, h) { return; }
        for &(d, e, _) in &self.chemins {
            for k in d + 1..e { self.fond.bord(self.points[k - 1], self.points[k]); }
            self.fond.bord(self.points[e - 1], self.points[d]);
        }
        self.fond.cumule();
        self.fond.range(&mut self.tri);
    }

    /// Formes collées : chaque carreau réunit toutes celles qui le touchent, et la carte ajoute leurs parts.
    fn mosaique(&mut self, f: &[f32], l: usize, h: usize) {
        let mut parts = std::mem::take(&mut self.parts);
        parts.clear();
        let mut i = 0;
        while i < f.len() {
            let t = &f[i..i + TETE + f[i + TETE - 1] as usize];
            i += t.len();
            let (pente, milieu, k) = penche(t);
            let b = self.aplatit(&t[k..], false);
            if self.points.is_empty() { continue; }
            let encre = self.teintes(t, pente, milieu, &[], [0.0; 2]);
            self.surface(b, l, h);
            let (g, debut) = (&self.fond, (self.traits.len() / 4) as u32);
            if g.l * g.h == 0 { continue; }
            self.traits.extend(self.tri.iter().flatten());
            for (k, w) in g.tours.iter().enumerate() {
                let (a, n) = (debut + g.bornes[k], g.bornes[k + 1] - g.bornes[k]);
                if n > 0 || *w != 0 { parts.push((((g.y + k / g.l) * l + g.x + k % g.l) as u32, [a as f32, n as f32, *w as f32, encre as f32])); }
            }
        }
        parts.sort_by_key(|p| p.0);
        // Carreaux pleins d'une même forme, à la suite : place, fin et encre.
        let mut plein: Option<(u32, u32, u32)> = None;
        let clot = |s: &mut Vec<u32>, p: &mut Option<(u32, u32, u32)>| if let Some((d, f, e)) = p.take() { s.extend([d % l as u32 | d / l as u32 * 0x1_0000, f - d | tour(1) << 16, e, 0, 0, 0, 0, 0, 0, tour(1) << 16]); };
        for p in parts.chunk_by(|a, b| a.0 == b.0) {
            let (k, [a, n, w, encre]) = p[0];
            let (x, y) = (k % l as u32, k / l as u32);
            let coupe = self.decoupe.as_ref().map_or((0, 0, 1), |d| d.case(x as usize, y as usize));
            if coupe.1 == 0 && coupe.2 == 0 { continue; }
            let coupes = [coupe.0, coupe.1.min(65_535) | tour(coupe.2) << 16];
            if p.len() == 1 && n == 0.0 && coupe.1 == 0 {
                match &mut plein { Some((_, f, e)) if *f == k && x > 0 && *e == encre as u32 => *f += 1, _ => { clot(&mut self.carreaux, &mut plein); plein = Some((k, k + 1, encre as u32)); } }
                continue;
            }
            clot(&mut self.carreaux, &mut plein);
            if p.len() == 1 { self.carreaux.extend([x | y << 16, 1 | tour(w as i32) << 16, encre as u32, 0, a as u32, n as u32, 0, 0, coupes[0], coupes[1]]); continue; }
            let debut = (self.traits.len() / 4) as u32;
            self.traits.extend(p.iter().flat_map(|x| x.1));
            self.carreaux.extend([x | y << 16, 1 | tour(0) << 16, 0, 4, debut, p.len() as u32, 0, 0, coupes[0], coupes[1]]);
        }
        clot(&mut self.carreaux, &mut plein);
        self.parts = parts;
    }

    /// Range les encres d'un tracé. Rend leur place.
    fn teintes(&mut self, f: &[f32], pente: Option<&[f32]>, milieu: &[f32], chemin: &[f32], lueur: [f32; 2]) -> u32 {
        let (epais, encre) = (f[0].max(0.0), (self.encres.len() / 4) as u32);
        let ([r, v, u], [fr, fv, fb]) = (teinte(&f[1..4]), teinte(&f[5..8]));
        self.encres.extend([r, v, u, if epais > 0.0 { f[4] } else { 0.0 }, fr, fv, fb, f[8], epais / 2.0, lueur[0], lueur[1], pente.map_or(-((chemin.len() / 4) as f32), |p| 1.0 + (p[12] * 255.0).round() + 256.0 * (p[13] * 255.0).round() + 65_536.0 * (milieu.len() / NUANCE) as f32)]);
        for c in chemin.chunks_exact(4) { let [r, v, b] = teinte(c); self.encres.extend([r, v, b, c[3]]); }
        if let Some(p) = pente { let (a, b) = (teinte(&p[4..7]), teinte(&p[7..10])); self.encres.extend([p[0], p[1], p[2], p[3], a[0], a[1], a[2], p[10], b[0], b[1], b[2], p[11]]); for c in milieu.chunks_exact(3) { let c = teinte(c); self.encres.extend([c[0], c[1], c[2], 0.0]); } }
        encre
    }

    fn trace(&mut self, f: &[f32], l: usize, h: usize) {
        let (pente, milieu, mut k) = penche(f);
        let chemin: &[f32] = if f.get(k) == Some(&8.0) { let n = f[k + 1] as usize * 4; k += 2 + n; &f[k - n..k] } else { &[] };
        let long = !chemin.is_empty();
        let lueur = if f.get(k) == Some(&6.0) { k += 3; [f[k - 2], f[k - 1]] } else { [0.0; 2] };
        let b = self.aplatit(&f[k..], long);
        if self.points.is_empty() { return; }
        if f[0] == -1.0 {
            self.surface(b, l, h);
            let debut = (self.traits.len() / 4) as u32;
            self.traits.extend(self.tri.iter().flatten());
            let g = &self.fond;
            // Les écrans de loupe ne s'emboîtent pas : une seule découpe à la fois suffit.
            self.decoupe = Some(Decoupe { x: g.x, y: g.y, l: g.l, h: g.h, cases: (0..g.l * g.h).map(|k| (debut + g.bornes[k], g.bornes[k + 1] - g.bornes[k], g.tours[k])).collect() });
            return;
        }
        let (epais, plein) = (f[0].max(0.0), f[8] > 0.0);
        let encre = self.teintes(f, pente, milieu, chemin, lueur);

        if plein { self.surface(b, l, h); } else { (self.fond.l, self.fond.h) = (0, 0); }
        let debut_f = (self.traits.len() / 4) as u32;
        if plein && self.fond.l * self.fond.h > 0 { self.traits.extend(self.tri.iter().flatten()); }
        // Un bout plat se coupe net ; un halo reste rond.
        let demi = f64::from(epais) / 2.0;
        let (bouts, coins) = (f[9] as u8 & 3, if long { 0 } else { f[9] as u8 >> 2 });
        if bouts == 2 { self.allonge(demi); }
        let coupes = coins > 0 && epais > 0.4 && self.angles(demi, coins == 2);
        let plats = epais > 0.0 && (long || coupes || bouts != 1 && self.chemins.iter().any(|c| !c.2));
        let portee = f64::from((epais + lueur[0]) / 2.0) + 0.75;
        let trace = epais > 0.0 || lueur[0] > 0.0;
        let b = self.vifs.iter().map(|v| v.bout).chain(self.points.iter().copied().filter(|_| bouts == 2)).fold(b, |b, p| [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]);
        if trace && self.trait_.ouvre([b[0] - portee, b[1] - portee, b[2] + portee, b[3] + portee], l, h) { self.ruban(portee, demi, [plats, bouts != 1, long && plats], coupes.then_some(coins == 2)); for v in &self.vifs { self.trait_.angle(v, demi + 0.75); } self.trait_.range(&mut self.tri); } else { (self.trait_.l, self.trait_.h) = (0, 0); }
        let debut_t = (self.traits.len() / 4) as u32;
        if self.trait_.l * self.trait_.h > 0 { self.traits.extend(self.tri.iter().flatten()); }
        self.assemble(encre, debut_f, debut_t, u32::from(plats) | u32::from(long && plats) << 1);
    }

    /// Bouts carrés : chaque morceau ouvert se prolonge d'une demi-épaisseur, puis se coupe net.
    fn allonge(&mut self, demi: f64) {
        for &(d, e, ferme) in &self.chemins {
            if ferme || e - d < 2 { continue; }
            for (i, pas) in [(d, 1), (e - 1, -1)] {
                let p = self.points[i];
                let mut k = i;
                while (d..e).contains(&k) && ecart(self.points[k], p) < 1e-6 { k = k.wrapping_add_signed(pas); }
                if (d..e).contains(&k) { let (q, n) = (self.points[k], ecart(self.points[k], p)); self.points[i] = [p[0] + (p[0] - q[0]) / n * demi, p[1] + (p[1] - q[1]) / n * demi]; }
            }
        }
    }
    /// Relève les angles vifs. Au-delà de quatre fois l'épaisseur, la pointe serait trop longue : l'angle est coupé, comme
    /// sur un canevas. Rend vrai s'il y en a de tels ; `tous` les coupe tous.
    fn angles(&mut self, demi: f64, tous: bool) -> bool {
        let mut coupes = false;
        let Carreaux { points, chemins, vifs, .. } = self;
        for &(d, e, ferme) in chemins.iter() { tournants(&points[d..e], ferme, |_, p, u, v| match vif(p, u, v, demi) { Some(x) if !tous => vifs.push(x), _ => coupes = true }); }
        coupes
    }
    /// Pose les traits d'encre. Un bout plat accompagne tous ceux qui en sont assez près pour le dépasser ; un angle coupé,
    /// ceux qui s'y rejoignent.
    fn ruban(&mut self, portee: f64, demi: f64, [plats, nets, long]: [bool; 3], coupes: Option<bool>) {
        let Carreaux { points, chemins, trait_, rangs, .. } = self;
        let loin = ecart;
        for &(d, e, ferme) in chemins.iter() {
            let l = &points[d..e];
            // Deux plans de coupe, puis les rangs des deux bouts quand les teintes suivent le chemin.
            let suite = |i: usize, j: usize, a: [f32; 4], b: [f32; 4]| [a, b, if long { [rangs[d + i], rangs[d + j], 0.0, 0.0] } else { [0.0; 4] }];
            let nb = if long { 3 } else { 2 };
            // Un chemin sans longueur laisse un point si ses bouts sont ronds, et rien s'ils sont plats.
            if l.len() == 1 { if !nets { trait_.encre(l[0], l[0], portee, &suite(0, 0, [0.0; 4], [0.0; 4])[..if plats { nb } else { 0 }]); } continue; }
            if !plats {
                for k in 1..l.len() { trait_.encre(l[k - 1], l[k], portee, &[]); }
                if ferme { trait_.encre(l[l.len() - 1], l[0], portee, &[]); }
                continue;
            }
            let plan = |p: P, q: Option<&P>| -> [f32; 4] { let Some(q) = q else { return [0.0; 4] }; let n = loin(p, *q); [p[0] as f32, p[1] as f32, ((q[0] - p[0]) / n) as f32, ((q[1] - p[1]) / n) as f32] };
            let n = l.len() - 1;
            let (debut, fin) = if ferme || !nets { ([0.0; 4], [0.0; 4]) } else { (plan(l[0], l.iter().find(|q| loin(**q, l[0]) > 1e-6)), plan(l[n], l.iter().rev().find(|q| loin(**q, l[n]) > 1e-6))) };
            // Plan qui coupe chaque angle trop fermé, ou chaque angle, rangé au rang de son sommet.
            let mut plans = vec![[0.0f32; 4]; l.len()];
            if let Some(tous) = coupes {
                tournants(l, ferme, |k, p, u, v| if tous || vif(p, u, v, demi).is_none() {
                    let (m, c) = bissectrice(u, v);
                    plans[k] = [(p[0] + m[0] * demi * c) as f32, (p[1] + m[1] * demi * c) as f32, -m[0] as f32, -m[1] as f32];
                });
            }
            if !ferme { (plans[0], plans[n]) = (debut, fin); }
            // Le bout rond d'un petit morceau dépasserait aussi : le plan vaut pour tous ceux qui en sont à moins d'une demi-épaisseur.
            let nul = [0.0; 4];
            let mut avant: Vec<[f32; 4]> = Vec::with_capacity(n + 1);
            let (mut plan, mut reste) = (nul, 0.0);
            for k in 0..=n {
                if plans[k] != nul { (plan, reste) = (plans[k], demi); }
                avant.push(if reste >= 0.0 { plan } else { nul });
                if k < n { reste -= loin(l[k], l[k + 1]); }
            }
            let tour = ferme && loin(l[n], l[0]) > 0.0;
            (plan, reste) = if ferme { (plans[0], if plans[0] == nul { -1.0 } else { demi }) } else { (nul, -1.0) };
            if tour { trait_.encre(l[n], l[0], portee, &suite(n, n, avant[n], plan)[..nb]); reste -= loin(l[n], l[0]); }
            for k in (0..n).rev() {
                if plans[k + 1] != nul { (plan, reste) = (plans[k + 1], demi); }
                let long = loin(l[k], l[k + 1]);
                if long > 0.0 { trait_.encre(l[k], l[k + 1], portee, &suite(k, k + 1, avant[k], if reste >= 0.0 { plan } else { nul })[..nb]); }
                reste -= long;
            }
        }
    }

    /// Réunit la surface et le trait de chaque carreau. Les carreaux entièrement pleins d'une rangée n'en font qu'un.
    fn assemble(&mut self, encre: u32, debut_f: u32, debut_t: u32, plats: u32) {
        let (f, t) = (&self.fond, &self.trait_);
        let vide = |g: &Grille| g.l * g.h == 0;
        let (x0, y0, x1, y1) = match (vide(f), vide(t)) { (true, true) => return, (false, true) => (f.x, f.y, f.x + f.l, f.y + f.h), (true, false) => (t.x, t.y, t.x + t.l, t.y + t.h), _ => (f.x.min(t.x), f.y.min(t.y), (f.x + f.l).max(t.x + t.l), (f.y + f.h).max(t.y + t.h)) };
        let dans = |g: &Grille, x: usize, y: usize| if x >= g.x && y >= g.y && x < g.x + g.l && y < g.y + g.h { Some((y - g.y) * g.l + x - g.x) } else { None };
        let sortie = &mut self.carreaux;
        for y in y0..y1 {
            // Début de la suite de carreaux pleins en cours.
            let mut plein: Option<usize> = None;
            let clot = |s: &mut Vec<u32>, p: &mut Option<usize>, x: usize| if let Some(d) = p.take() { s.extend([d as u32 | (y as u32) << 16, (x - d) as u32 | tour(1) << 16, encre, 0, 0, 0, 0, 0, 0, tour(1) << 16]); };
            for x in x0..x1 {
                let (mut a, mut n, mut w) = (0, 0, 0);
                if let Some(k) = dans(f, x, y) { (a, n, w) = (debut_f + f.bornes[k], f.bornes[k + 1] - f.bornes[k], f.tours[k]); }
                let (mut b, mut m, mut vifs) = (0, 0, 0);
                if let Some(k) = dans(t, x, y) { (b, m, vifs) = (debut_t + t.bornes[k], t.bornes[k + 1] - t.bornes[k], t.vifs[k]); }
                if n == 0 && m == 0 && w == 0 { clot(sortie, &mut plein, x); continue; }
                let mut coupe = (0, 0, 1);
                if let Some(d) = &self.decoupe {
                    coupe = d.case(x, y);
                    if coupe.1 == 0 && coupe.2 == 0 { clot(sortie, &mut plein, x); continue; }
                }
                if n == 0 && m == 0 && coupe.1 == 0 { plein.get_or_insert(x); continue; }
                clot(sortie, &mut plein, x);
                sortie.extend([x as u32 | (y as u32) << 16, 1 | tour(w) << 16, encre, plats | vifs << 8, a, n, b, m, coupe.0, coupe.1.min(65_535) | tour(coupe.2) << 16]);
            }
            clot(sortie, &mut plein, x1);
        }
    }
}
