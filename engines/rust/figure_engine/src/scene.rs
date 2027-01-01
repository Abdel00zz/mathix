//! La figure telle que l'hôte la décrit : des étiquettes, et pour chaque état de l'animation
//! leur place et les traits visibles.

use crate::geo::{Boite, P, commun_penche};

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
    /// Haut et bas des lettres, comptés depuis le centre ; d'ordinaire, quatre dixièmes de la ligne de part et d'autre.
    pub encre: [f64; 2],
    /// C'est le nom d'un point : `A`, `M'`, `C_1`.
    pub nom: bool,
    /// Un nombre d'axe : il porte son liseré, un trait qui passe derrière ne le barre pas.
    pub lisere: bool,
}

/// Sans mesure des lettres, l'encre d'un texte occupe les huit dixièmes de sa ligne.
pub fn encre_usuelle(h: f64) -> [f64; 2] {
    [-0.4 * h, 0.4 * h]
}

/// Une étiquette visible dans un état : son numéro, son centre, sa force (0 à 1).
#[derive(Clone, Copy, Debug)]
pub struct Vue {
    pub i: usize,
    pub c: P,
    pub f: f64,
    /// Avant rotation, dans cette image : largeur, haut et bas des lettres ; puis l'angle en radians.
    pub texte: Option<[f64; 4]>,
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
    /// Les points marqués sur le dessin, qu'ils portent un nom ou non.
    pub points: Vec<P>,
    /// Les fonds opaques : chacun cache les traits de numéro plus petit que le sien.
    pub fonds: Vec<(usize, Boite)>,
}

#[derive(Clone, Debug)]
pub struct Scene {
    pub cadre: Boite,
    /// Taille du texte, en pixels.
    pub taille: f64,
    pub etiquettes: Vec<Etiquette>,
    pub etats: Vec<Etat>,
    /// L'hôte sait réduire un peu une étiquette.
    pub reduit: bool,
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
    lecture(q, false)
}
/// La même suite, où chaque étiquette dit en plus `haut bas nom`, chaque vue `haut bas`, et chaque état finit par ses points, `n x y…`, et ses fonds opaques, `n (rang x0 y0 x1 y1)…`.
pub fn lis_encre(q: &[f64]) -> Option<Scene> {
    lecture(q, true)
}
fn lecture(q: &[f64], fine: bool) -> Option<Scene> {
    let mut l = Lecteur(q.iter());
    let cadre = Boite { x0: l.x()?, y0: l.x()?, x1: l.x()?, y1: l.x()? };
    let taille = l.x()?.clamp(4.0, 200.0);
    let n = l.n()?;
    let mut etiquettes = Vec::with_capacity(n);
    for _ in 0..n {
        let role = l.x()? as i64;
        let jeu = match role {
            3 => Jeu::Graduation,
            2 => Jeu::Autour,
            1 => Jeu::Leger,
            _ => Jeu::Fixe,
        };
        let (v, w, h) = (l.p()?, l.x()?.max(0.0), l.x()?.max(0.0));
        let (encre, nom) = if fine { (l.p()?, l.x()? > 0.5) } else { (encre_usuelle(h), false) };
        etiquettes.push(Etiquette { jeu, v, w, h, encre, nom, lisere: role == 4 });
    }
    let m = l.n()?;
    let mut etats = Vec::with_capacity(m);
    for _ in 0..m {
        let mut e = Etat::default();
        for _ in 0..l.n()? {
            let i = l.x()? as usize;
            let (c, f, w, h, angle) = (l.p()?, l.x()?.clamp(0.0, 1.0), l.x()?, l.x()?, l.x()?);
            let [haut, bas] = if fine { l.p()? } else { encre_usuelle(h) };
            let v = Vue { i, c, f, texte: Some([w, haut, bas, angle]) };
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
        if fine {
            for _ in 0..l.n()? {
                e.points.push(l.p()?);
            }
            for _ in 0..l.n()? {
                e.fonds.push((l.x()? as usize, Boite { x0: l.x()?, y0: l.x()?, x1: l.x()?, y1: l.x()? }));
            }
        }
        etats.push(e);
    }
    Some(Scene { cadre, taille, etiquettes, etats, reduit: fine })
}

/// Aire commune à deux textes vus ensemble, d'après leurs vrais rectangles s'ils sont penchés.
/// `droites` : leurs boîtes droites, qui suffisent quand aucun ne l'est.
pub fn commun(a: (P, Option<[f64; 4]>), b: (P, Option<[f64; 4]>), droites: [&Boite; 2]) -> f64 {
    let commun = droites[0].commun(droites[1]);
    let penche = |t: Option<[f64; 4]>| t.is_some_and(|t| t[3].sin().abs() > 0.02);
    let (Some(u), Some(v)) = (a.1, b.1) else { return commun };
    if commun == 0.0 || !(penche(a.1) || penche(b.1)) {
        return commun;
    }
    let coins = |c: P, [w, haut, bas, angle]: [f64; 4]| {
        let (s, k) = angle.sin_cos();
        [[-w / 2.0, haut], [w / 2.0, haut], [w / 2.0, bas], [-w / 2.0, bas]].map(|[x, y]| [c[0] + k * x - s * y, c[1] + s * x + k * y])
    };
    commun_penche(&coins(a.0, u), &coins(b.0, v))
}

impl Scene {
    /// Encombrement d'une étiquette : l'encre d'un texte n'est pas sa ligne.
    pub fn boite(&self, i: usize, c: P) -> Boite {
        let e = &self.etiquettes[i];
        Boite { x0: c[0] - e.w / 2.0, y0: c[1] + e.encre[0], x1: c[0] + e.w / 2.0, y1: c[1] + e.encre[1] }
    }
}
