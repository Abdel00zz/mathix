//! Placement des étiquettes.
//!
//! L'auteur choisit une place ; le moteur ne la change que si l'étiquette y touche un trait, une
//! autre étiquette ou le bord. Le même déplacement sert à toutes les étapes : pendant l'animation,
//! une étiquette suit son point sans jamais sauter.

use crate::geo::{Boite, P, dans, dist, moins, plus};
use crate::scene::{Jeu, Scene, Trait};

/// En dessous de cette gêne, l'étiquette est lisible : on n'y touche pas.
const GENE: f64 = 2.4;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub d: P,
    /// Un trait passe encore derrière : un liseré couleur du papier détache les lettres.
    pub halo: bool,
}

#[derive(Clone, Debug, Default)]
pub struct Placement {
    pub poses: Vec<Pose>,
    /// Place qui manque autour du cadre : gauche, haut, droite, bas (px).
    pub marges: [f64; 4],
    pub gene_avant: f64,
    pub gene_apres: f64,
}

impl Placement {
    pub fn en_nombres(&self) -> Vec<f64> {
        let mut r = self.marges.to_vec();
        r.extend([self.gene_avant, self.gene_apres]);
        for p in &self.poses {
            r.extend([p.d[0], p.d[1], f64::from(u8::from(p.halo))]);
        }
        r
    }
}

/// Ce qu'une étiquette rencontre dans un état.
struct Lieu {
    texte: Option<[f64; 3]>,
    c: P,
    f: f64,
    /// Segments à portée : départ, arrivée, poids.
    s: Vec<(P, P, f64)>,
    /// Les autres étiquettes visibles, et leur force.
    v: Vec<(usize, P, f64)>,
    /// Les points que nomment les autres étiquettes.
    p: Vec<P>,
}

struct Table<'a> {
    s: &'a Scene,
    lieux: Vec<Vec<Lieu>>,
    /// Étiquettes que l'auteur a voulues exactement là : elles ne bougent pas.
    voulues: Vec<bool>,
}

/// Un trait centré sur l'étiquette et à sa taille est fait pour elle : nombre barré, entouré, case.
fn pour_elle(t: &Trait, b: &Boite, c: P, taille: f64) -> bool {
    let Some(&d) = t.l.first() else { return false };
    let q = t.l.iter().fold(Boite { x0: d[0], y0: d[1], x1: d[0], y1: d[1] }, |q, p| Boite { x0: q.x0.min(p[0]), y0: q.y0.min(p[1]), x1: q.x1.max(p[0]), y1: q.y1.max(p[1]) });
    let grand = (b.x1 - b.x0).max(b.y1 - b.y0);
    dist([(q.x0 + q.x1) / 2.0, (q.y0 + q.y1) / 2.0], c) < 0.3 * taille && (q.x1 - q.x0).max(q.y1 - q.y0) < 2.2 * grand + taille
}

/// Étiquettes posées exprès : l'une remplace l'autre au même endroit, ou un trait est fait pour elle.
pub(crate) fn voulues(s: &Scene) -> Vec<bool> {
    let mut r = vec![false; s.etiquettes.len()];
    for e in &s.etats {
        for (k, v) in e.vues.iter().enumerate() {
            for o in &e.vues[k + 1..] {
                if dist(v.c, o.c) < 0.25 * s.taille {
                    (r[v.i], r[o.i]) = (true, true);
                }
            }
            if !r[v.i] && v.f > 0.25 {
                let b = s.boite(v.i, v.c);
                r[v.i] = e.traits.iter().any(|t| t.poids > 0.02 && t.l.len() < 90 && pour_elle(t, &b, v.c, s.taille));
            }
        }
    }
    r
}

impl<'a> Table<'a> {
    /// Chaque étiquette ne garde que ce qu'elle peut rencontrer, à sa place la plus lointaine.
    fn neuve(s: &'a Scene) -> Self {
        let mut table = Table { s, lieux: s.etiquettes.iter().map(|_| Vec::new()).collect(), voulues: voulues(s) };
        let pas: Vec<f64> = (0..s.etiquettes.len()).map(|i| table.places(i).iter().map(|(d, _)| dist(*d, [0.0; 2])).fold(0.0, f64::max)).collect();
        for e in &s.etats {
            for v in e.vues.iter().filter(|v| v.f > 0.25) {
                let l = &s.etiquettes[v.i];
                let portee = s.boite(v.i, v.c).elargie(pas[v.i] + 5.0);
                let mut seg = Vec::new();
                for t in e.traits.iter().filter(|t| t.poids > 0.04) {
                    let poids = if t.plein { 0.3 * t.poids } else { t.poids };
                    seg.extend(t.l.windows(2).filter(|w| portee.dedans(w[0], w[1]) > 0.0).map(|w| (w[0], w[1], poids)));
                }
                let autres = e.vues.iter().filter(|o| o.i != v.i && o.f > 0.25 && portee.commun(&s.boite(o.i, o.c).elargie(pas[o.i])) > 0.0).map(|o| (o.i, o.c, o.f)).collect();
                let loin = dist(l.v, [0.0; 2]) + 0.4 * s.taille + 2.0 * pas[v.i] + 1.0;
                let points = e.vues.iter().filter(|o| o.i != v.i && s.etiquettes[o.i].jeu == Jeu::Autour).map(|o| moins(o.c, s.etiquettes[o.i].v)).filter(|q| dist(*q, v.c) < loin).collect();
                table.lieux[v.i].push(Lieu { texte: v.texte, c: v.c, f: v.f, s: seg, v: autres, p: points });
            }
        }
        table
    }

    /// Longueur de trait sous l'étiquette, pondérée, en largeurs de lettre. `air` : espace voulu autour.
    fn barre(&self, i: usize, l: &Lieu, d: P, air: f64) -> f64 {
        let c = plus(l.c, d);
        let longueur = encre(self.s, i, c, l.texte, air);
        // Le rectangle droit qui contient l'étiquette, même penchée : la plupart des segments n'y entrent pas.
        let e = &self.s.etiquettes[i];
        let [w, h, angle] = l.texte.unwrap_or([e.w, e.h, 0.0]);
        let (sin, cos) = (angle.sin().abs(), angle.cos().abs());
        let (w, h) = (w / 2.0 + air, 0.4 * h + air);
        let (dx, dy) = (w * cos + h * sin + 0.01, w * sin + h * cos + 0.01);
        let (x0, x1, y0, y1) = (c[0] - dx, c[0] + dx, c[1] - dy, c[1] + dy);
        l.s.iter()
            .filter(|(p, q, _)| !((p[0] < x0 && q[0] < x0) || (p[0] > x1 && q[0] > x1) || (p[1] < y0 && q[1] < y0) || (p[1] > y1 && q[1] > y1)))
            .map(|&(p, q, k)| k * longueur(p, q))
            .sum::<f64>()
            / (0.5 * self.s.taille)
    }

    /// La gêne dans un état. Tout s'y ajoute : passé `borne`, la place est déjà perdue et le calcul s'arrête.
    /// Les étiquettes voisines, vite comparées, passent avant les traits.
    fn gene_en(&self, i: usize, l: &Lieu, d: P, poses: &[Pose], borne: f64) -> f64 {
        let b = self.s.boite(i, plus(l.c, d));
        // Sortir du cadre coûte moins : l'hôte peut l'agrandir.
        let mut g = 0.6 * b.sort(&self.s.cadre).iter().sum::<f64>();
        for &(j, c, f) in &l.v {
            if self.voulues[i] && self.voulues[j] {
                continue;
            }
            let o = self.s.boite(j, plus(c, poses[j].d));
            let part = b.commun(&o) / b.aire().min(o.aire()).max(1.0);
            if part > 0.02 {
                g += f * (8.0 + 30.0 * part);
            } else if b.elargie(3.0).commun(&o) > 0.0 {
                g += 2.0 * f;
            }
        }
        // Le nom d'un point reste plus près de lui que de tout autre point.
        let e = &self.s.etiquettes[i];
        if d != [0.0, 0.0] && e.jeu == Jeu::Autour {
            let (c, a) = (plus(l.c, d), moins(l.c, e.v));
            let loin = dist(c, a);
            g += 4.0 * l.p.iter().filter(|q| dist(**q, a) > 3.0 && dist(**q, c) < loin + 0.4 * self.s.taille).count() as f64;
        }
        // Toucher un trait gêne ; le frôler, un peu.
        if g * l.f < borne {
            let frole = self.barre(i, l, d, 2.5);
            g += 1.4 * frole;
            if frole > 0.0 && g * l.f < borne {
                g += 5.0 * self.barre(i, l, d, 0.5);
            }
        }
        g * l.f
    }

    /// Gêne de l'étiquette `i` décalée de `d`, toutes étapes comprises ; exacte tant qu'elle reste sous `borne`.
    fn gene(&self, i: usize, d: P, poses: &[Pose], borne: f64) -> f64 {
        let l = &self.lieux[i];
        if l.is_empty() {
            return 0.0;
        }
        let n = l.len() as f64;
        let (mut somme, mut max) = (0.0_f64, 0.0_f64);
        for x in l {
            let g = self.gene_en(i, x, d, poses, borne * n);
            somme += g;
            max = max.max(g);
            if somme / n + 0.5 * max >= borne {
                break;
            }
        }
        somme / n + 0.5 * max
    }

    /// Places possibles, chacune avec ce qu'elle coûte : s'éloigner de ce que l'auteur a voulu.
    fn places(&self, i: usize) -> Vec<(P, f64)> {
        let (e, t) = (&self.s.etiquettes[i], self.s.taille);
        let mut r = vec![([0.0, 0.0], 0.0)];
        if matches!(e.jeu, Jeu::Fixe | Jeu::Graduation) || self.voulues[i] {
            return r;
        }
        for k in [0.2, 0.4, 0.6, 0.85] {
            for a in 0..8 {
                let a = f64::from(a) * std::f64::consts::FRAC_PI_4;
                r.push(([k * t * a.cos(), k * t * a.sin()], 2.0 * k * k + 0.15));
            }
        }
        if e.jeu == Jeu::Autour {
            let h = 0.8 * e.h;
            let ecart = (e.v[0].abs() - e.w / 2.0).max(e.v[1].abs() - h / 2.0).clamp(2.0, 1.2 * t);
            let v = crate::geo::unite(e.v);
            for x in -1..=1 {
                for y in -1..=1 {
                    if x == 0 && y == 0 {
                        continue;
                    }
                    let (x, y) = (f64::from(x), f64::from(y));
                    let g = if x != 0.0 && y != 0.0 { 0.55 } else { 1.0 };
                    for plus_loin in [0.0, 0.35 * t] {
                        let c = [x * (e.w / 2.0 + g * ecart + plus_loin), y * (h / 2.0 + g * ecart + plus_loin)];
                        let u = crate::geo::unite([x, y]);
                        let tour = 1.0 - (u[0] * v[0] + u[1] * v[1]);
                        r.push(([c[0] - e.v[0], c[1] - e.v[1]], 2.2 + 2.6 * tour + plus_loin / t));
                    }
                }
            }
        }
        r
    }
}

/// Pose toutes les étiquettes : la plus gênée d'abord, jusqu'à ce que plus rien ne s'améliore.
pub fn place(s: &Scene) -> Placement {
    let n = s.etiquettes.len();
    let table = Table::neuve(s);
    let mut poses = vec![Pose::default(); n];
    let gene = |p: &[Pose]| (0..n).map(|i| table.gene(i, p[i].d, p, f64::INFINITY)).collect::<Vec<f64>>();
    let avant = gene(&poses);
    let places: Vec<Vec<(P, f64)>> = (0..n).map(|i| if table.lieux[i].is_empty() { Vec::new() } else { table.places(i) }).collect();
    let mut prix = vec![0.0; n];
    // Une figure de plusieurs centaines d'étiquettes serrées s'arrête au premier tour plutôt que de figer la page.
    let travail: usize = (0..n).map(|i| places[i].len() * table.lieux[i].iter().map(|l| l.s.len() + l.v.len()).sum::<usize>()).sum();
    for _ in 0..if travail > 12_000_000 { 1 } else if travail > 4_000_000 { 2 } else { 6 } {
        let g = gene(&poses);
        let mut ordre: Vec<usize> = (0..n).filter(|&i| places[i].len() > 1 && g[i] + prix[i] > GENE).collect();
        ordre.sort_by(|&a, &b| g[b].total_cmp(&g[a]));
        let mut change = false;
        for i in ordre {
            let ici = table.gene(i, poses[i].d, &poses, f64::INFINITY) + prix[i];
            let mut mieux = (ici - 0.6, poses[i].d, prix[i]);
            for &(d, p) in &places[i] {
                if p < mieux.0 {
                    let g = table.gene(i, d, &poses, mieux.0 - p) + p;
                    if g < mieux.0 {
                        mieux = (g, d, p);
                    }
                }
            }
            if mieux.1 != poses[i].d {
                poses[i].d = mieux.1;
                prix[i] = mieux.2;
                change = true;
            }
        }
        if !change {
            break;
        }
    }
    let mut marges = [0.0_f64; 4];
    for (i, lieux) in table.lieux.iter().enumerate() {
        for l in lieux {
            let c = plus(l.c, poses[i].d);
            // Le cadre doit contenir la ligne entière, accents et indices compris.
            // La boîte d'encre, plus serrée, sert seulement à éviter les collisions.
            let e = &s.etiquettes[i];
            let ligne = Boite::centree(c, e.w, e.h).elargie(1.0);
            for (m, x) in marges.iter_mut().zip(ligne.sort(&s.cadre)) {
                *m = m.max(x);
            }
            poses[i].halo |= s.etiquettes[i].jeu != Jeu::Fixe && !table.voulues[i] && table.barre(i, l, poses[i].d, 0.0) > 0.12;
        }
    }
    // Sur une surface colorée, un liseré blanc ferait une tache.
    for e in &s.etats {
        for v in &e.vues {
            let c = plus(v.c, poses[v.i].d);
            if poses[v.i].halo && e.traits.iter().any(|t| t.plein && t.poids > 0.05 && dans(c, &t.l)) {
                poses[v.i].halo = false;
            }
        }
    }
    let apres = gene(&poses);
    Placement { poses, marges, gene_avant: avant.iter().sum(), gene_apres: apres.iter().sum() }
}

/// Projeter les segments dans le repère du texte. Le rectangle englobant
/// de toute la séquence est trop large pour juger un mot incliné ou animé.
fn encre(s: &Scene, i: usize, c: P, texte: Option<[f64; 3]>, air: f64) -> impl Fn(P, P) -> f64 {
    let e = &s.etiquettes[i];
    let [w, h, angle] = texte.unwrap_or([e.w, e.h, 0.0]);
    let b = Boite::centree([0.0; 2], w, h * 0.8).elargie(air);
    let (sin, cos) = angle.sin_cos();
    let local = move |p| {
        let [x, y] = moins(p, c);
        [cos * x + sin * y, cos * y - sin * x]
    };
    move |p, q| b.dedans(local(p), local(q))
}

/// Une étiquette et ce qui la touche, pour le contrôle de lisibilité.
pub(crate) fn barree(s: &Scene, v: &crate::scene::Vue, traits: &[crate::scene::Trait]) -> bool {
    let longueur = encre(s, v.i, v.c, v.texte, 0.0);
    let l: f64 = traits.iter().filter(|t| !t.plein).map(|t| t.poids * t.l.windows(2).map(|w| longueur(w[0], w[1])).sum::<f64>()).sum();
    l > 0.45 * s.taille
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geo::dist;
    use crate::scene::{Etat, Etiquette, Trait, Vue};

    const CADRE: Boite = Boite { x0: 0.0, y0: 0.0, x1: 300.0, y1: 200.0 };
    fn etiquette(jeu: Jeu, v: P) -> Etiquette {
        Etiquette { jeu, v, w: 14.0, h: 18.0 }
    }
    fn ligne(l: &[P]) -> Trait {
        Trait { poids: 1.0, plein: false, l: l.to_vec() }
    }
    fn scene(etiquettes: Vec<Etiquette>, etats: Vec<Etat>) -> Scene {
        Scene { cadre: CADRE, taille: 16.0, etiquettes, etats }
    }

    #[test]
    fn une_etiquette_libre_ne_bouge_pas() {
        let s = scene(vec![etiquette(Jeu::Autour, [12.0, -12.0])], vec![Etat { vues: vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }], traits: vec![ligne(&[[0.0, 180.0], [300.0, 180.0]])] }]);
        let p = place(&s);
        assert_eq!(p.poses[0], Pose::default());
        assert_eq!(p.marges, [0.0; 4]);
    }

    #[test]
    fn un_mot_incline_peut_longer_un_trait() {
        let s = scene(vec![etiquette(Jeu::Leger, [0.0; 2])], vec![]);
        let v = Vue { i: 0, c: [50.0, 50.0], f: 1.0, texte: Some([80.0, 12.0, std::f64::consts::FRAC_PI_4]) };
        assert!(!barree(&s, &v, &[ligne(&[[0.0, 12.0], [90.0, 102.0]])]));
        assert!(barree(&s, &v, &[ligne(&[[0.0, 0.0], [100.0, 100.0]])]));
    }

    #[test]
    fn elle_quitte_le_trait_qui_la_barre() {
        // un point sur une droite montante, son nom posé dessus par erreur
        let s = scene(vec![etiquette(Jeu::Autour, [11.0, -11.0])], vec![Etat { vues: vec![Vue { texte: None, i: 0, c: [111.0, 89.0], f: 1.0 }], traits: vec![ligne(&[[40.0, 160.0], [180.0, 20.0]])] }]);
        let p = place(&s);
        assert!(p.gene_avant > 5.0 && p.gene_apres < 0.5, "{} → {}", p.gene_avant, p.gene_apres);
        assert!(dist([111.0 + p.poses[0].d[0], 89.0 + p.poses[0].d[1]], [100.0, 100.0]) < 26.0, "elle reste près de son point");
        assert!(!p.poses[0].halo);
    }

    #[test]
    fn deux_etiquettes_superposees_se_separent() {
        let vues = vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }, Vue { texte: None, i: 1, c: [104.0, 101.0], f: 1.0 }];
        let p = place(&scene(vec![etiquette(Jeu::Leger, [0.0; 2]), etiquette(Jeu::Leger, [0.0; 2])], vec![Etat { vues, traits: vec![] }]));
        assert!(p.gene_apres < 0.1 * p.gene_avant);
    }

    #[test]
    fn un_seul_deplacement_pour_toutes_les_etapes() {
        // le point avance ; à la seconde étape seulement, son nom rencontre un trait
        let etat = |x: f64| Etat { vues: vec![Vue { texte: None, i: 0, c: [x + 12.0, 100.0], f: 1.0 }], traits: vec![ligne(&[[162.0, 20.0], [162.0, 180.0]])] };
        let p = place(&scene(vec![etiquette(Jeu::Autour, [12.0, 0.0])], vec![etat(60.0), etat(150.0)]));
        assert!(p.poses[0].d != [0.0, 0.0] && p.gene_apres < 0.5);
    }

    #[test]
    fn une_etiquette_trop_longue_demande_de_la_place() {
        let mut e = etiquette(Jeu::Leger, [0.0; 2]);
        e.w = 120.0;
        let p = place(&scene(vec![e], vec![Etat { vues: vec![Vue { texte: None, i: 0, c: [290.0, 100.0], f: 1.0 }], traits: vec![] }]));
        assert!(p.marges[2] > 30.0 && p.marges[0] == 0.0, "{:?}", p.marges);
    }

    #[test]
    fn un_nombre_barre_ou_entoure_reste_en_place() {
        let cercle = |n: i32| Trait { poids: 1.0, plein: false, l: (0..=n).map(|i| f64::from(i) * std::f64::consts::TAU / f64::from(n)).map(|a| [100.0 + 12.0 * a.cos(), 100.0 + 12.0 * a.sin()]).collect() };
        for t in [ligne(&[[92.0, 108.0], [108.0, 92.0]]), cercle(20), cercle(40)] {
            let s = scene(vec![etiquette(Jeu::Leger, [0.0; 2])], vec![Etat { vues: vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }], traits: vec![t] }]);
            assert_eq!(place(&s).poses[0], Pose::default());
        }
    }

    #[test]
    fn une_etiquette_en_remplace_une_autre() {
        let vues = vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }, Vue { texte: None, i: 1, c: [100.0, 100.0], f: 1.0 }];
        let p = place(&scene(vec![etiquette(Jeu::Leger, [0.0; 2]), etiquette(Jeu::Leger, [0.0; 2])], vec![Etat { vues, traits: vec![] }]));
        assert_eq!(p.poses, vec![Pose::default(); 2]);
    }

    #[test]
    fn une_graduation_reste_en_face_de_son_trait() {
        let s = scene(vec![etiquette(Jeu::Graduation, [-12.0, 0.0])], vec![Etat { vues: vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }], traits: vec![ligne(&[[0.0, 160.0], [200.0, 40.0]])] }]);
        assert_eq!(place(&s).poses[0], Pose { d: [0.0, 0.0], halo: true });
    }

    #[test]
    fn un_nom_ne_va_pas_sur_un_autre_point() {
        // A en (100, 100), son nom barré ; B tout près, à droite
        let (a, b) = (etiquette(Jeu::Autour, [0.0, -14.0]), etiquette(Jeu::Autour, [0.0, 14.0]));
        let vues = vec![Vue { texte: None, i: 0, c: [100.0, 86.0], f: 1.0 }, Vue { texte: None, i: 1, c: [126.0, 114.0], f: 1.0 }];
        let p = place(&scene(vec![a, b], vec![Etat { vues, traits: vec![ligne(&[[40.0, 86.0], [160.0, 86.0]])] }]));
        let c = [100.0 + p.poses[0].d[0], 86.0 + p.poses[0].d[1]];
        assert!(p.poses[0].d != [0.0, 0.0] && dist(c, [100.0, 100.0]) < dist(c, [126.0, 100.0]), "{c:?}");
    }

    #[test]
    fn une_case_de_tableau_reste_en_place() {
        let s = scene(vec![etiquette(Jeu::Fixe, [0.0; 2])], vec![Etat { vues: vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }], traits: vec![ligne(&[[0.0, 100.0], [300.0, 100.0]])] }]);
        assert_eq!(place(&s).poses[0], Pose::default());
    }

    #[test]
    fn lisere_sur_un_trait_mais_pas_sur_une_surface() {
        let grille: Vec<Trait> = (0..30).flat_map(|i| [ligne(&[[f64::from(i) * 10.0, 0.0], [f64::from(i) * 10.0, 200.0]])]).collect();
        let vues = vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }];
        let e = vec![etiquette(Jeu::Leger, [0.0; 2])];
        assert!(place(&scene(e.clone(), vec![Etat { vues: vues.clone(), traits: grille.clone() }])).poses[0].halo);
        let mut t = grille;
        t.push(Trait { poids: 0.3, plein: true, l: vec![[0.0, 0.0], [300.0, 0.0], [300.0, 200.0], [0.0, 200.0]] });
        assert!(!place(&scene(e, vec![Etat { vues, traits: t }])).poses[0].halo);
    }
}
