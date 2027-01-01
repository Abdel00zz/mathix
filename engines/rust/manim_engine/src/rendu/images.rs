//! Ce qu'une simulation montre : l'image d'un champ, des grains, une surface qui se plie, des traînées.
//!
//! Deux têtes s'ajoutent à la liste de dessin, à la place de l'épaisseur :
//! - `IMAGE` : opacité, largeur, hauteur et début dans `pixels` (en points), deux nombres qui changent avec le contenu ; puis les
//!   quatre coins (x, y, poids de perspective), depuis le haut gauche, et le cadre visible.
//! - `GRAINS` : opacité, billes ou disques, largeur et force du halo, nombre ; puis le cadre visible, et x, y, rayon, teinte, opacité de chacun.
use super::liste::{Liste, Montre, Piece, TETE, Vue};
use super::toiles::{self, Carre, Toile};
use crate::scene::geometrie::{P3, distance, fois, plus};
use crate::scene::objet::{Monde, Objet, Style, empreinte};
use crate::scene::simulation::{Aspect, Repere, Simulation};

pub const IMAGE: f32 = -4.0;
pub const GRAINS: f32 = -5.0;
/// Nombres après la tête d'une image, puis avant le premier grain.
pub const COINS: usize = 16;
pub const CADRE_GRAINS: usize = 4;
/// Nombres d'un grain dans la liste.
pub const UN_GRAIN: usize = 5;
/// Un grain dans l'espace : sa place, son rayon, sa teinte et son opacité.
pub(super) type Grain = (P3, f64, [u8; 3], f32);

fn serre(c: [u8; 3]) -> f32 { (u32::from(c[0]) << 16 | u32::from(c[1]) << 8 | u32::from(c[2])) as f32 }
fn huit(c: crate::couleurs::Couleur) -> [u8; 3] { c.map(|x| (x.clamp(0.0, 1.0) * 255.0).round() as u8) }

/// Vrai si l'objet doit se ranger parmi les surfaces : un tissu, ou un champ en relief.
pub(super) fn en_surface(s: &Simulation) -> bool { match &s.aspect { Aspect::Tissu(_) => true, Aspect::Champ(c) => c.relief != 0.0, Aspect::Grains(_) => false } }

/// Pose les carrés d'un tissu ou d'un relief parmi ceux des autres surfaces.
pub(super) fn tisse(vue: &Vue, o: &Objet, s: &Simulation, toiles: &mut Vec<Toile>, carres: &mut Vec<Carre>) {
    s.a(o.valeur);
    let (r, l) = (s.repere(&o.points), s.sortie.borrow());
    match &s.aspect {
        Aspect::Tissu(m) => {
            let p: Vec<P3> = l.chunks_exact(3).map(|q| r.place([f64::from(q[0]), f64::from(q[1]), f64::from(q[2])])).collect();
            toiles::tisse(vue, &p, &o.style, o.z, m, None, toiles, carres);
        }
        Aspect::Champ(c) => {
            let (u, v) = (c.maille.u, c.maille.v);
            let k = c.relief / c.bornes[1].abs().max(c.bornes[0].abs()).max(1e-12);
            let (mut p, mut t) = (Vec::with_capacity((u + 1) * (v + 1)), Vec::with_capacity((u + 1) * (v + 1)));
            for i in 0..=u { for j in 0..=v {
                let (x, y) = (i as f64 / u as f64, j as f64 / v as f64);
                let e = c.melange(x, y, |n| { let q = c.teinte(&l, n); [c.valeur(&l, n), f64::from(q[0]), f64::from(q[1]), f64::from(q[2])] });
                p.push(r.place([(x - 0.5) * s.taille[0], (y - 0.5) * s.taille[1], k * e[0]]));
                t.push([e[1], e[2], e[3]].map(|x| (x / 255.0) as f32));
            } }
            toiles::tisse(vue, &p, &o.style, o.z, &c.maille, Some(t), toiles, carres);
        }
        Aspect::Grains(_) => {}
    }
}

/// Les grains d'un nuage ou d'une simulation, tels que l'instant les place ; rien pour ce qui n'en a pas.
pub(super) fn grains_de(monde: &Monde, m: Montre) -> Vec<Grain> {
    match m {
        Montre::Nuage(i, n) => {
            let o = monde.o(i);
            let unie = huit(o.style.fond);
            o.points.iter().enumerate().map(|(k, p)| { let (c, a) = n.teintes.get(k).map_or((unie, 1.0), |t| (huit([t[0], t[1], t[2]]), t[3].clamp(0.0, 1.0))); (*p, o.valeur, c, a) }).collect()
        }
        Montre::Simulation(i, s) => {
            let (o, Aspect::Grains(g)) = (monde.o(i), &s.aspect) else { return Vec::new() };
            s.a(o.valeur);
            let (r, unie) = (s.repere(&o.points), huit(o.style.fond));
            s.sortie.borrow().chunks_exact(4).enumerate().map(|(k, q)| {
                let teinte = if let Some(c) = g.teintes.get(k) { *c } else if let Some((t, vite)) = &g.palette { t.teinte((f64::from(q[3]) / vite) as f32) } else { unie };
                (r.place([f64::from(q[0]), f64::from(q[1]), f64::from(q[2])]), g.rayons[k] * r.echelle, teinte, 1.0)
            }).collect()
        }
        Montre::Image(_) => Vec::new(),
    }
}

impl Liste {
    /// Dessine un champ plat, une image ou des grains. `choix` : les seuls grains à montrer, déjà rangés du plus loin au plus près.
    pub(super) fn montre(&mut self, monde: &Monde, vue: &Vue, p: &Piece, m: Montre, choix: Option<&[Grain]>) {
        match m {
            Montre::Simulation(i, s) => {
                let o = monde.o(i);
                s.a(o.valeur);
                let r = s.repere(&o.points);
                if !r.echelle.is_finite() || r.echelle < 1e-9 { return; }
                match &s.aspect {
                    Aspect::Champ(c) => {
                        let debut = self.pixels.len();
                        let l = s.sortie.borrow();
                        self.pixels.reserve(4 * c.l * c.h);
                        for j in (0..c.h).rev() { for i in 0..c.l { self.pixels.extend(c.teinte(&l, j * c.l + i)); } }
                        let (x, y) = (s.taille[0] / 2.0, s.taille[1] / 2.0);
                        self.plaque(vue, p, [c.l, c.h], debut, [[-x, y], [x, y], [x, -y], [-x, -y]].map(|q| r.place([q[0], q[1], 0.0])), None);
                        self.contour(vue, p);
                    }
                    Aspect::Grains(g) => {
                        if g.trace > 0.0 && choix.is_none() { self.trainees(vue, p, g, s, &r); }
                        self.grains(vue, p, g.billes, choix, monde, m);
                    }
                    Aspect::Tissu(_) => {}
                }
            }
            Montre::Nuage(_, n) => self.grains(vue, p, n.billes, choix, monde, m),
            Montre::Image(d) => if let [a, b, c, e] = p.points[..] {
                let debut = self.pixels.len();
                self.pixels.extend(&d.pixels);
                self.plaque(vue, p, [d.l, d.h], debut, [a, b, e, c], Some(d.cle));
                self.contour(vue, p);
            },
        }
    }
    /// Les traînées d'une simulation, quand ses grains se dessinent à part.
    pub(super) fn traine(&mut self, monde: &Monde, vue: &Vue, p: &Piece) {
        if let Some(Montre::Simulation(i, s)) = p.montre && let Aspect::Grains(g) = &s.aspect && g.trace > 0.0 { let o = monde.o(i); s.a(o.valeur); let r = s.repere(&o.points); self.trainees(vue, p, g, s, &r); }
    }
    /// Le bord d'un champ, si l'objet a un trait.
    fn contour(&mut self, vue: &Vue, p: &Piece) {
        if p.style.epaisseur * p.style.opacite < 0.004 || p.points.len() != 4 { return; }
        let c = [0, 1, 3, 2, 0].map(|k| p.points[k]);
        let l: Vec<P3> = c.windows(2).flat_map(|w| crate::scene::geometrie::segment(w[0], w[1])).collect();
        self.trace(vue, &Piece { points: &l, montre: None, style: Style { opacite_fond: 0.0, ..p.style }, ..*p });
    }
    /// Pose une image dont les points sont déjà dans `pixels`, à partir de `debut`.
    fn plaque(&mut self, vue: &Vue, p: &Piece, [l, h]: [usize; 2], debut: usize, coins: [P3; 4], cle: Option<u64>) {
        // Le contenu, réduit à deux nombres : la carte ne reçoit que les images qui ont changé.
        let cle = cle.unwrap_or_else(|| empreinte(&self.pixels[debut..]));
        let coins = coins.map(|q| vue.poids(q, p.fixe, p.centre));
        if coins.iter().flatten().any(|v| !v.is_finite()) { self.pixels.truncate(debut); return; }
        self.flux.extend([IMAGE, p.style.opacite_fond as f32, l as f32, h as f32, (debut / 4) as f32, (cle & 0xff_ffff) as f32, (cle >> 24 & 0xff_ffff) as f32, 0.0, 0.0, 0.0, COINS as f32]);
        self.flux.extend(coins.iter().flatten());
        self.flux.extend(self.bornes);
        self.traces += 1;
    }
    fn grains(&mut self, vue: &Vue, p: &Piece, billes: bool, choix: Option<&[Grain]>, monde: &Monde, m: Montre) {
        let tous;
        let l = if let Some(l) = choix { l } else { tous = grains_de(monde, m); &tous[..] };
        let debut = self.flux.len();
        let halo = if p.style.lueur[0] * p.style.lueur[1] > 1e-4 { (p.style.lueur[0] * vue.zoom() * vue.px) as f32 } else { 0.0 };
        self.flux.extend([GRAINS, p.style.opacite_fond as f32, if billes { 1.0 } else { 0.0 }, halo, p.style.lueur[1] as f32, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0]);
        self.flux.extend(self.bornes);
        let tete = self.flux.len();
        // Dans l'espace, le plus proche passe devant ; à plat, l'ordre donné reste.
        let trie = choix.is_none() && !vue.de_face();
        let mut loins: Vec<(f64, [f32; UN_GRAIN])> = Vec::with_capacity(if trie { l.len() } else { 0 });
        for (ici, rayon, teinte, force) in l {
            let [x, y, w] = vue.poids(*ici, p.fixe, p.centre);
            let rayon = (rayon * vue.px * vue.zoom()) as f32 / w;
            let m = rayon + halo + 1.0;
            let b = self.bornes;
            if !(x.is_finite() && y.is_finite() && rayon.is_finite()) || rayon <= 0.0 || w <= 0.0 || *force < 0.002 || x + m < b[0] || y + m < b[1] || x - m > b[2] || y - m > b[3] { continue; }
            let g = [x, y, rayon, serre(*teinte), *force];
            if trie { loins.push((vue.profondeur(*ici), g)); } else { self.flux.extend(g); }
        }
        if trie { loins.sort_by(|a, b| a.0.total_cmp(&b.0)); for (_, q) in &loins { self.flux.extend(q); } }
        if self.flux.len() == tete { self.flux.truncate(debut); return; }
        self.flux[debut + 5] = ((self.flux.len() - tete) / UN_GRAIN) as f32;
        self.flux[debut + TETE - 1] = (self.flux.len() - tete + CADRE_GRAINS) as f32;
        self.traces += 1;
    }
    /// La trace de chaque corps, de plus en plus présente vers lui.
    fn trainees(&mut self, vue: &Vue, p: &Piece, g: &crate::scene::simulation::Grains, s: &Simulation, r: &Repere) {
        let n = g.rayons.len();
        let mut chemins: Vec<Vec<P3>> = vec![Vec::new(); n];
        let place = |q: &[f32]| r.place([f64::from(q[0]), f64::from(q[1]), f64::from(q[2])]);
        s.traces(|v| for (c, q) in chemins.iter_mut().zip(v.chunks_exact(4)) { c.push(place(q)); });
        for (c, q) in chemins.iter_mut().zip(s.sortie.borrow().chunks_exact(4)) { c.push(place(q)); }
        let l = s.sortie.borrow();
        for (k, c) in chemins.iter().enumerate() {
            let long: f64 = c.windows(2).map(|w| distance(w[0], w[1])).sum();
            if c.len() < 2 || long < 1e-6 { continue; }
            let teinte = if let Some(t) = g.teintes.get(k) { t.map(|x| f32::from(x) / 255.0) } else if let Some((t, vite)) = &g.palette { t.teinte((f64::from(l[4 * k + 3]) / vite) as f32).map(|x| f32::from(x) / 255.0) } else { p.style.fond };
            let courbe = lisse(c);
            let mut style = Style { trait_: teinte, epaisseur: g.trace, opacite: p.style.opacite_fond, fond: teinte, coins: crate::scene::objet::Coin::Rond, bouts: crate::scene::objet::Bout::Rond, ..Style::default() };
            style.nuance().part_trait = [0.0, 0.85];
            self.trace(vue, &Piece { points: &courbe, style, montre: None, long: true, ..*p });
        }
    }
}
/// Courbe douce par des points rapprochés (Catmull et Rom).
fn lisse(l: &[P3]) -> Vec<P3> {
    let n = l.len();
    let mut r = Vec::with_capacity(4 * n);
    for k in 0..n - 1 {
        let (a, b, c, d) = (l[k.saturating_sub(1)], l[k], l[k + 1], l[(k + 2).min(n - 1)]);
        let vers = |p: P3, q: P3, s: P3, u: f64| plus(p, fois([0, 1, 2].map(|i| s[i] - q[i]), u / 6.0));
        r.extend([b, vers(b, a, c, 1.0), vers(c, b, d, -1.0), c]);
    }
    r
}
