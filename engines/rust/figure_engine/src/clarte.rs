//! Ce qu'un élève voit d'un coup d'œil : combien de traits, combien d'étiquettes, et lesquelles
//! se lisent mal. Le budget (`assets/js/express/tikz-clarte.js`) refuse une figure trop chargée.

use std::collections::BTreeSet;

use crate::etiquettes::{autres_points, barree, designe, trompeuse, voulues};
use crate::geo::moins;
use crate::scene::{Jeu, Scene, commun};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Clarte {
    /// Au plus chargé des états.
    pub traits: usize,
    pub etiquettes: usize,
    /// Étiquettes distinctes qui sortent du cadre, paires qui se recouvrent, étiquettes barrées.
    pub coupees: usize,
    pub superposees: usize,
    pub barrees: usize,
    /// Noms de points qui se lisent comme le nom d'un autre point.
    pub ambigues: usize,
}

impl Clarte {
    pub fn en_nombres(&self) -> Vec<f64> {
        [self.traits, self.etiquettes, self.coupees, self.superposees, self.barrees].map(|x| x as f64).to_vec()
    }
    pub fn en_nombres_fins(&self) -> Vec<f64> {
        let mut r = self.en_nombres();
        r.push(self.ambigues as f64);
        r
    }
}

pub fn mesure(s: &Scene) -> Clarte {
    let (mut c, mut paires, mut b, mut a) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    let mut r = Clarte::default();
    let expres = voulues(s);
    for e in &s.etats {
        let vues: Vec<_> = e.vues.iter().filter(|v| v.f > 0.25).collect();
        r.traits = r.traits.max(e.traits.iter().filter(|t| t.poids > 0.04).count());
        r.etiquettes = r.etiquettes.max(vues.len());
        for (k, v) in vues.iter().enumerate() {
            let q = s.boite(v.i, v.c);
            if q.sort(&s.cadre).iter().any(|&x| x > 1.5) {
                c.insert(v.i);
            }
            if !expres[v.i] && !s.etiquettes[v.i].lisere && barree(s, v, e) {
                b.insert(v.i);
            }
            let l = &s.etiquettes[v.i];
            if l.jeu == Jeu::Autour {
                let ici = moins(v.c, l.v);
                let noms = vues.iter().filter(|o| o.i != v.i && s.etiquettes[o.i].nom).map(|o| moins(o.c, s.etiquettes[o.i].v));
                let points = || autres_points(&e.points, noms.collect(), ici, s.taille);
                if designe(l.nom, &e.points, ici) && points().iter().any(|p| trompeuse(&q, v.c, ici, *p)) {
                    a.insert(v.i);
                }
            }
            for o in &vues[k + 1..] {
                let z = s.boite(o.i, o.c);
                if !(expres[v.i] && expres[o.i]) && commun((v.c, v.texte), (o.c, o.texte), [&q, &z]) > 0.08 * q.aire().min(z.aire()) {
                    paires.insert((v.i.min(o.i), v.i.max(o.i)));
                }
            }
        }
    }
    r.coupees = c.len();
    r.superposees = paires.len();
    r.barrees = b.len();
    r.ambigues = a.len();
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::Boite;
    use crate::scene::{Etat, Etiquette, Trait, Vue, encre_usuelle};

    #[test]
    fn compte_les_defauts() {
        let e = |w| Etiquette { jeu: Jeu::Leger, v: [0.0; 2], w, h: 18.0, encre: encre_usuelle(18.0), nom: false, lisere: false };
        let v = |i, x| Vue { texte: None, i, c: [x, 50.0], f: 1.0 };
        let s = Scene {
            cadre: Boite { x0: 0.0, y0: 0.0, x1: 200.0, y1: 100.0 },
            taille: 16.0,
            etiquettes: vec![e(20.0), e(20.0), e(40.0), e(20.0)],
            reduit: true,
            etats: vec![Etat {
                points: vec![],
                fonds: vec![],
                vues: vec![v(0, 50.0), v(1, 60.0), v(2, 190.0), v(3, 120.0)],
                traits: vec![Trait { poids: 1.0, plein: false, l: vec![[120.0, 0.0], [120.0, 100.0]] }],
            }],
        };
        assert_eq!(mesure(&s), Clarte { traits: 1, etiquettes: 4, coupees: 1, superposees: 1, barrees: 1, ambigues: 0 });
    }

    #[test]
    fn compte_les_noms_qui_designent_un_autre_point() {
        let s = |x: f64, points: Vec<[f64; 2]>| Scene {
            cadre: Boite { x0: 0.0, y0: 0.0, x1: 200.0, y1: 100.0 },
            taille: 16.0,
            etiquettes: vec![Etiquette { jeu: Jeu::Autour, v: [x - 50.0, -16.0], w: 14.0, h: 18.0, encre: encre_usuelle(18.0), nom: true, lisere: false }],
            reduit: true,
            etats: vec![Etat { points, vues: vec![Vue { texte: None, i: 0, c: [x, 44.0], f: 1.0 }], ..Etat::default() }],
        };
        let deux = vec![[50.0, 60.0], [62.0, 60.0]];
        assert_eq!((mesure(&s(50.0, deux.clone())).ambigues, mesure(&s(61.0, deux)).ambigues), (0, 1));
        assert_eq!(mesure(&s(61.0, vec![[50.0, 60.0]])).ambigues, 0, "seul, il n'y a pas de doute");
    }
}
