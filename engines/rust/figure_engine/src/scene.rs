//! La figure telle que l'hôte la décrit : des étiquettes, et pour chaque état de l'animation
//! leur place et les traits visibles.

use crate::geo::{Boite, P};

/// Ce qu'une étiquette a le droit de faire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Jeu {
    /// Elle reste où l'auteur l'a mise : nœud encadré, case d'un tableau.
    Fixe,
    /// Une graduation : elle reste en face de son trait, mais un liseré peut la détacher.
    Graduation,
    /// Elle peut glisser un peu.
    Leger,
    /// Elle nomme un point : elle peut aussi tourner autour.
    Autour,
}

#[derive(Clone, Debug)]
pub struct Etiquette {
    pub jeu: Jeu,
    /// Du point nommé au centre de l'étiquette.
    pub v: P,
    pub w: f64,
    pub h: f64,
}

/// Une étiquette visible dans un état : son numéro, son centre, sa force (0 à 1).
#[derive(Clone, Copy, Debug)]
pub struct Vue {
    pub i: usize,
    pub c: P,
    pub f: f64,
    /// Dimensions avant rotation et angle en radians dans cette image.
    pub texte: Option<[f64; 3]>,
}

/// Une ligne visible. `poids` : 0 invisible, 1 trait noir épais. `plein` : le contour d'une surface.
#[derive(Clone, Debug)]
pub struct Trait {
    pub poids: f64,
    pub plein: bool,
    pub l: Vec<P>,
}

#[derive(Clone, Debug, Default)]
pub struct Etat {
    pub vues: Vec<Vue>,
    pub traits: Vec<Trait>,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub cadre: Boite,
    /// Taille du texte, en pixels.
    pub taille: f64,
    pub etiquettes: Vec<Etiquette>,
    pub etats: Vec<Etat>,
}

struct Lecteur<'a>(std::slice::Iter<'a, f64>);
impl Lecteur<'_> {
    fn x(&mut self) -> Option<f64> {
        self.0.next().copied().filter(|x| x.is_finite())
    }
    /// Un nombre d'éléments : il ne peut dépasser ce qui reste à lire.
    fn n(&mut self) -> Option<usize> {
        let n = self.x()?;
        (n >= 0.0 && n <= self.0.len() as f64).then_some(n as usize)
    }
    fn p(&mut self) -> Option<P> {
        Some([self.x()?, self.x()?])
    }
}

/// `x0 y0 x1 y1 taille | n (jeu vx vy w h)… | états (n (i cx cy force largeur hauteur angle)… | m (poids plein k x y…)…)…`
pub fn lis(q: &[f64]) -> Option<Scene> {
    let mut l = Lecteur(q.iter());
    let cadre = Boite { x0: l.x()?, y0: l.x()?, x1: l.x()?, y1: l.x()? };
    let taille = l.x()?.clamp(4.0, 200.0);
    let n = l.n()?;
    let mut etiquettes = Vec::with_capacity(n);
    for _ in 0..n {
        let jeu = match l.x()? as i64 {
            3 => Jeu::Graduation,
            2 => Jeu::Autour,
            1 => Jeu::Leger,
            _ => Jeu::Fixe,
        };
        etiquettes.push(Etiquette { jeu, v: l.p()?, w: l.x()?.max(0.0), h: l.x()?.max(0.0) });
    }
    let m = l.n()?;
    let mut etats = Vec::with_capacity(m);
    for _ in 0..m {
        let mut e = Etat::default();
        for _ in 0..l.n()? {
            let i = l.x()? as usize;
            let v = Vue { i, c: l.p()?, f: l.x()?.clamp(0.0, 1.0), texte: Some([l.x()?, l.x()?, l.x()?]) };
            if i >= etiquettes.len() {
                return None;
            }
            e.vues.push(v);
        }
        for _ in 0..l.n()? {
            let (poids, plein) = (l.x()?.clamp(0.0, 1.0), l.x()? > 0.5);
            let k = l.n()?;
            let mut t = Vec::with_capacity(k);
            for _ in 0..k {
                t.push(l.p()?);
            }
            e.traits.push(Trait { poids, plein, l: t });
        }
        etats.push(e);
    }
    Some(Scene { cadre, taille, etiquettes, etats })
}

impl Scene {
    /// Encombrement d'une étiquette : l'encre d'un texte occupe moins que sa ligne.
    pub fn boite(&self, i: usize, c: P) -> Boite {
        let e = &self.etiquettes[i];
        Boite::centree(c, e.w, e.h * 0.8)
    }
}
