//! Placement des étiquettes.
//!
//! L'auteur choisit une place ; le moteur ne la change que si l'étiquette y touche un trait, une
//! autre étiquette ou le bord. Le même déplacement sert à toutes les étapes : pendant l'animation,
//! une étiquette suit son point sans jamais sauter.
//!
//! Elle ne passe pas non plus en face d'un autre point : un nom bien lisible au mauvais endroit
//! rend la figure fausse. Des noms trop serrés vont plutôt un coup dessus, un coup dessous.

use std::collections::{BTreeMap, BTreeSet};

use crate::geo::{Boite, P, dans, dist_vite as dist, moins, plus, scal};
use crate::scene::{Jeu, Scene, Trait, commun};

/// En dessous de cette gêne, l'étiquette est lisible : on n'y touche pas.
const GENE: f64 = 2.4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub d: P,
    /// Un trait passe encore derrière : un liseré couleur du papier détache les lettres.
    pub halo: bool,
    /// Agrandissement : 1, ou un peu moins pour une rangée de noms trop serrés.
    pub z: f64,
    pub rang: Rang,
}
/// Une étiquette placée avec toute sa rangée ne bouge plus seule.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Rang {
    #[default]
    Seule,
    /// Écartée des autres, du côté voulu par l'auteur.
    Ecartee,
    /// Un coup dessus, un coup dessous : son côté a été choisi, il n'y a pas à la ramener de l'autre.
    Alternee,
}
impl Default for Pose {
    fn default() -> Self {
        Pose { d: [0.0; 2], halo: false, z: 1.0, rang: Rang::Seule }
    }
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
    /// Comme `en_nombres`, avec en plus l'agrandissement de chaque étiquette ; 2 s'ajoute au liseré d'une étiquette alternée.
    pub fn en_nombres_z(&self) -> Vec<f64> {
        let mut r = self.marges.to_vec();
        r.extend([self.gene_avant, self.gene_apres]);
        for p in &self.poses {
            r.extend([p.d[0], p.d[1], f64::from(u8::from(p.halo) + 2 * u8::from(p.rang == Rang::Alternee)), p.z]);
        }
        r
    }
}

/// Le texte `b`, centré en `c`, qui nomme le point `a`, se lit-il comme le nom du point `q` ?
/// Il faut qu'il ait passé le milieu des deux points et que `q` en soit aussi près que `a`.
pub(crate) fn trompeuse(b: &Boite, c: P, a: P, q: P) -> bool {
    let u = moins(q, a);
    let l = scal(u, u);
    l > 9.0 && scal(moins(c, a), u) > 0.4 * l && b.ecart(q) < b.ecart(a) + 1.0
}

/// Les points que le texte ancré en `a` ne nomme pas : les marques du dessin et les ancres des autres noms.
/// Un nom écrit à quelques pixels près de la marque qu'il désigne la désigne quand même, sauf si un autre la serre de plus près.
pub(crate) fn autres_points(marques: &[P], noms: Vec<P>, a: P, taille: f64) -> Vec<P> {
    let sien = marques.iter().copied().filter(|m| dist(*m, a) < 0.6 * taille && !noms.iter().any(|n| dist(*n, *m) < dist(a, *m))).min_by(|p, q| dist(*p, a).total_cmp(&dist(*q, a)));
    marques.iter().copied().chain(noms).filter(|p| sien.is_none_or(|s| dist(*p, s) > 1.0)).collect()
}

/// Cette étiquette désigne-t-elle un point : un nom, ou un texte qui part d'une marque ?
pub(crate) fn designe(nom: bool, marques: &[P], a: P) -> bool {
    nom || marques.iter().any(|m| dist(*m, a) < 2.5)
}

/// Numéro, centre, force, et le rectangle du texte.
type Voisine = (usize, P, f64, Option<[f64; 4]>);

/// Ce qu'une étiquette rencontre dans un état.
struct Lieu {
    texte: Option<[f64; 4]>,
    c: P,
    f: f64,
    /// Segments à portée : départ, arrivée, poids, et s'il passe sous le fond.
    s: Vec<(P, P, f64, bool)>,
    /// Le fond opaque qui porte le texte : tant qu'il y reste, les traits d'en dessous ne se voient pas.
    fond: Option<Boite>,
    /// Les autres étiquettes visibles, et leur force.
    v: Vec<Voisine>,
    /// Les points que nomment les autres étiquettes.
    p: Vec<P>,
    /// Les points que l'élève voit : ceux qui sont marqués, ceux qui ont un nom.
    n: Vec<P>,
    /// Elle désigne un point : même la place écrite par l'auteur peut alors tromper.
    designe: bool,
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
        let pas: Vec<f64> = (0..s.etiquettes.len()).map(|i| table.places(i).iter().map(|(d, _)| dist(*d, [0.0; 2])).fold(table.saut(i), f64::max)).collect();
        for e in &s.etats {
            for v in e.vues.iter().filter(|v| v.f > 0.25) {
                let l = &s.etiquettes[v.i];
                let portee = s.boite(v.i, v.c).elargie(pas[v.i] + 5.0);
                let mut seg = Vec::new();
                let fond = fond(e, &s.boite(v.i, v.c));
                for (rang, t) in e.traits.iter().enumerate().filter(|(_, t)| t.poids > 0.04) {
                    let poids = if t.plein { 0.3 * t.poids } else { t.poids };
                    seg.extend(t.l.windows(2).filter(|w| portee.dedans(w[0], w[1]) > 0.0).map(|w| (w[0], w[1], poids, fond.is_some_and(|f| rang < f.0))));
                }
                let autres = e.vues.iter().filter(|o| o.i != v.i && o.f > 0.25 && portee.commun(&s.boite(o.i, o.c).elargie(pas[o.i])) > 0.0).map(|o| (o.i, o.c, o.f, o.texte)).collect();
                let loin = dist(l.v, [0.0; 2]) + 0.4 * s.taille + 2.0 * pas[v.i] + 1.0;
                let points = e.vues.iter().filter(|o| o.i != v.i && s.etiquettes[o.i].jeu == Jeu::Autour).map(|o| moins(o.c, s.etiquettes[o.i].v)).filter(|q| dist(*q, v.c) < loin).collect();
                let proche = |q: &P| dist(*q, v.c) < loin + 2.0 * l.w;
                let marques: Vec<P> = e.points.iter().copied().filter(proche).collect();
                let noms = e.vues.iter().filter(|o| o.i != v.i && o.f > 0.25 && s.etiquettes[o.i].nom).map(|o| moins(o.c, s.etiquettes[o.i].v)).filter(proche).collect();
                table.lieux[v.i].push(Lieu { texte: v.texte, c: v.c, f: v.f, s: seg, fond: fond.map(|f| f.1), v: autres, p: points, designe: designe(l.nom, &e.points, moins(v.c, l.v)), n: autres_points(&marques, noms, moins(v.c, l.v), s.taille) });
            }
        }
        table
    }

    /// Le plus long pas d'une étiquette rangée avec ses voisines : de l'autre côté du point, et un peu de travers.
    fn saut(&self, i: usize) -> f64 {
        let e = &self.s.etiquettes[i];
        if e.jeu == Jeu::Autour && !self.voulues[i] { 2.0 * dist(e.v, [0.0; 2]) + 0.65 * e.h } else { 0.0 }
    }

    /// Encombrement d'une étiquette centrée en `c`, réduite ou non.
    fn boite(&self, i: usize, c: P, z: f64) -> Boite {
        let b = self.s.boite(i, c);
        if z == 1.0 { b } else { Boite { x0: c[0] + z * (b.x0 - c[0]), y0: c[1] + z * (b.y0 - c[1]), x1: c[0] + z * (b.x1 - c[0]), y1: c[1] + z * (b.y1 - c[1]) } }
    }

    /// Longueur de trait sous l'étiquette, pondérée, en largeurs de lettre. `air` : espace voulu autour.
    fn barre(&self, i: usize, l: &Lieu, d: P, z: f64, air: f64) -> f64 {
        let c = plus(l.c, d);
        let texte = l.texte.map(|[w, haut, bas, angle]| [z * w, z * haut, z * bas, angle]);
        let longueur = encre(self.s, i, c, texte, air);
        // Le rectangle droit qui contient l'étiquette, même penchée : la plupart des segments n'y entrent pas.
        let e = &self.s.etiquettes[i];
        let [w, haut, bas, angle] = texte.unwrap_or([e.w, e.encre[0], e.encre[1], 0.0]);
        let (sin, cos) = (angle.sin().abs(), angle.cos().abs());
        let (w, h) = (w / 2.0 + air, haut.abs().max(bas.abs()) + air);
        let (dx, dy) = (w * cos + h * sin + 0.01, w * sin + h * cos + 0.01);
        let (x0, x1, y0, y1) = (c[0] - dx, c[0] + dx, c[1] - dy, c[1] + dy);
        let porte = l.fond.is_some_and(|f| tient(&self.boite(i, c, z), &f));
        l.s.iter()
            .filter(|(p, q, _, dessous)| !(porte && *dessous) && !((p[0] < x0 && q[0] < x0) || (p[0] > x1 && q[0] > x1) || (p[1] < y0 && q[1] < y0) || (p[1] > y1 && q[1] > y1)))
            .map(|&(p, q, k, _)| k * longueur(p, q))
            .sum::<f64>()
            / (0.5 * self.s.taille)
    }

    /// La gêne dans un état, et à part ce que coûte de passer pour le nom d'un autre point. Tout s'y ajoute : passé `borne`,
    /// la place est déjà perdue et le calcul s'arrête. Les étiquettes voisines, vite comparées, passent avant les traits.
    fn gene_en(&self, i: usize, l: &Lieu, d: P, poses: &[Pose], borne: f64) -> (f64, f64) {
        let z = poses[i].z;
        let b = self.boite(i, plus(l.c, d), z);
        // Sortir du cadre coûte moins : l'hôte peut l'agrandir.
        let mut g = 0.6 * b.sort(&self.s.cadre).iter().sum::<f64>();
        for &(j, c, f, texte) in &l.v {
            if self.voulues[i] && self.voulues[j] {
                continue;
            }
            let o = self.boite(j, plus(c, poses[j].d), poses[j].z);
            let texte_de = |t: Option<[f64; 4]>, z: f64, air: f64| t.map(|[w, haut, bas, angle]| [z * w + 2.0 * air, z * haut - air, z * bas + air, angle]);
            let partage = |air: f64| commun((plus(l.c, d), texte_de(l.texte, z, air)), (plus(c, poses[j].d), texte_de(texte, poses[j].z, 0.0)), [&b.elargie(air), &o]);
            let part = partage(0.0) / b.aire().min(o.aire()).max(1.0);
            if part > 0.02 {
                g += f * (8.0 + 30.0 * part);
            } else if (poses[i].rang == Rang::Seule || poses[j].rang == Rang::Seule) && partage(3.0) > 0.0 {
                g += 2.0 * f;
            }
        }
        // Le nom d'un point reste plus près de lui que de tout autre point.
        let mut faux = 0.0;
        let e = &self.s.etiquettes[i];
        if e.jeu == Jeu::Autour {
            let (c, a) = (plus(l.c, d), moins(l.c, e.v));
            let loin = dist(c, a);
            g += if d != [0.0, 0.0] && poses[i].rang == Rang::Seule { 4.0 } else { 0.0 } * l.p.iter().filter(|q| dist(**q, a) > 3.0 && dist(**q, c) < loin + 0.4 * self.s.taille).count() as f64;
            // Passer en face d'un autre point est pire que tout : la figure deviendrait fausse.
            if d != [0.0, 0.0] || l.designe {
                faux = 12.0 * l.n.iter().filter(|q| trompeuse(&b, c, a, **q)).count() as f64;
            }
        }
        // Toucher un trait gêne ; le frôler, un peu.
        if g * l.f < borne {
            let frole = self.barre(i, l, d, z, 2.5);
            g += 1.4 * frole;
            if frole > 0.0 && g * l.f < borne {
                g += 5.0 * self.barre(i, l, d, z, 0.5);
            }
        }
        (g * l.f, faux * l.f)
    }

    /// Gêne de l'étiquette `i` décalée de `d`, toutes étapes comprises ; exacte tant qu'elle reste sous `borne`.
    fn gene(&self, i: usize, d: P, poses: &[Pose], borne: f64) -> f64 {
        let l = &self.lieux[i];
        if l.is_empty() {
            return 0.0;
        }
        let n = l.len() as f64;
        let (mut somme, mut max, mut trompe, mut fois) = (0.0_f64, 0.0_f64, 0.0_f64, 0);
        for x in l {
            let (g, faux) = self.gene_en(i, x, d, poses, borne * n);
            somme += g;
            max = max.max(g);
            trompe += faux;
            fois += usize::from(faux > 0.0);
            if somme / n + 0.5 * max >= borne {
                break;
            }
        }
        // Deux points qui se croisent le temps d'une étape ne font pas changer leurs noms de côté pour toute la figure.
        somme / n + 0.5 * max + if 2 * fois >= l.len() { 1.5 * trompe / n } else { 0.0 }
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

    /// La plus gênée d'abord, jusqu'à ce que plus rien ne s'améliore. Une étiquette déjà rangée avec ses voisines ne bouge plus.
    fn ajuste(&self, places: &[Vec<(P, f64)>], poses: &mut [Pose], prix: &mut [f64], tours: usize) {
        for _ in 0..tours {
            let g: Vec<f64> = (0..poses.len()).map(|i| self.gene(i, poses[i].d, poses, f64::INFINITY)).collect();
            let mut ordre: Vec<usize> = (0..poses.len()).filter(|&i| places[i].len() > 1 && poses[i].rang == Rang::Seule && g[i] + prix[i] > GENE).collect();
            ordre.sort_by(|&a, &b| g[b].total_cmp(&g[a]));
            let mut change = false;
            for i in ordre {
                let ici = self.gene(i, poses[i].d, poses, f64::INFINITY) + prix[i];
                let mut mieux = (ici - 0.6, poses[i].d, prix[i]);
                for &(d, p) in &places[i] {
                    if p < mieux.0 {
                        let g = self.gene(i, d, poses, mieux.0 - p) + p;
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
    }

    /// Les étiquettes du même côté de points alignés, si serrées que deux voisines se touchent : chaque groupe dans l'ordre des points.
    /// Avec chaque étiquette, la place de son point le long de la rangée et le demi-encombrement dans ce sens.
    fn rangees(&self, places: &[Vec<(P, f64)>]) -> Vec<Vec<(usize, f64, f64)>> {
        let (mut vues, mut r) = (BTreeSet::new(), Vec::new());
        for e in &self.s.etats {
            let mut lignes: BTreeMap<(bool, bool, i64), Vec<(usize, f64, f64)>> = BTreeMap::new();
            for v in e.vues.iter().filter(|v| v.f > 0.25 && places[v.i].len() > 1) {
                let l = &self.s.etiquettes[v.i];
                let debout = l.v[0].abs() < 1.0;
                if l.jeu != Jeu::Autour || debout == (l.v[1].abs() < 1.0) {
                    continue;
                }
                let (a, k, demi) = (moins(v.c, l.v), usize::from(!debout), if debout { l.w / 2.0 } else { 0.4 * l.h });
                lignes.entry((debout, l.v[1 - k] > 0.0, (a[1 - k] / 2.0).round() as i64)).or_default().push((v.i, a[k], demi));
            }
            for (_, mut l) in lignes {
                l.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
                let mut debut = 0;
                for k in 1..=l.len() {
                    if k < l.len() && l[k].1 - l[k - 1].1 < l[k].2 + l[k - 1].2 + 2.0 {
                        continue;
                    }
                    // Deux noms au même point sont une mise en évidence, pas une rangée.
                    let groupe = &l[debut..k];
                    if groupe.len() > 1 && groupe.windows(2).all(|w| w[1].1 - w[0].1 > 0.5) && vues.insert(groupe.iter().map(|x| x.0).collect::<Vec<_>>()) {
                        r.push(groupe.to_vec());
                    }
                    debut = k;
                }
            }
        }
        r
    }

    /// Une rangée trop serrée : un nom sur deux passe de l'autre côté de son point ; s'il le faut, toute la rangée rétrécit un peu.
    fn alterne(&self, places: &[Vec<(P, f64)>], poses: &mut [Pose], prix: &mut [f64]) -> bool {
        let mut change = false;
        for rangee in self.rangees(places) {
            let mut autour: BTreeSet<usize> = rangee.iter().map(|x| x.0).collect();
            for &(i, ..) in &rangee {
                autour.extend(self.lieux[i].iter().flat_map(|l| l.v.iter().map(|v| v.0)));
            }
            let total = |p: &[Pose], q: &[f64]| autour.iter().map(|&i| self.gene(i, p[i].d, p, f64::INFINITY) + q[i]).sum::<f64>();
            if rangee.iter().all(|&(i, ..)| self.gene(i, poses[i].d, poses, f64::INFINITY) + prix[i] <= GENE) {
                continue;
            }
            let mut mieux = (total(poses, prix) - 0.6, None);
            for z in [1.0, 0.86, 0.74] {
                if z < 1.0 && (!self.s.reduit || z * self.s.taille < 10.0) {
                    break;
                }
                for phase in 0..3 {
                    let (mut p, mut q) = (poses.to_vec(), prix.to_vec());
                    for cote in 0..2 {
                        // À la troisième façon, personne ne change de côté.
                        let la: Vec<_> = rangee.iter().enumerate().filter(|(k, _)| if phase == 2 { cote == 0 } else { (k + phase) % 2 == cote }).map(|(_, x)| *x).collect();
                        for ((i, t, _), x) in la.iter().zip(ecarte(&la, z)) {
                            let v = self.s.etiquettes[*i].v;
                            let (glisse, autre) = (x - t, f64::from(u8::from(cote == 1)));
                            p[*i] = Pose { d: if v[0].abs() < 1.0 { [glisse, -2.0 * autre * v[1]] } else { [-2.0 * autre * v[0], glisse] }, halo: false, z, rang: if phase < 2 { Rang::Alternee } else { Rang::Ecartee } };
                            let k = glisse / self.s.taille;
                            q[*i] = 7.4 * autre + if glisse == 0.0 { 0.0 } else { 2.0 * k * k + 0.15 } + 12.0 * (1.0 - z);
                        }
                    }
                    let g = total(&p, &q);
                    if g < mieux.0 {
                        mieux = (g, Some((p, q)));
                    }
                }
            }
            if let Some((p, q)) = mieux.1 {
                poses.copy_from_slice(&p);
                prix.copy_from_slice(&q);
                change = true;
            }
        }
        change
    }
}

/// Des textes centrés au plus près de leur point, sans se toucher ni changer d'ordre : les paquets qui se gênent
/// s'écartent autour de leur milieu commun.
fn ecarte(l: &[(usize, f64, f64)], z: f64) -> Vec<f64> {
    let mut cumul = 0.0;
    let mut paquets: Vec<(f64, f64, usize)> = Vec::new();
    let mut rangs = Vec::with_capacity(l.len());
    for &(_, t, demi) in l {
        let r = cumul + z * demi;
        cumul += 2.0 * z * demi + 2.0;
        rangs.push(r);
        paquets.push((t - r, 1.0, 1));
        while let [.., a, b] = paquets[..] {
            if a.0 <= b.0 {
                break;
            }
            paquets.truncate(paquets.len() - 2);
            paquets.push(((a.0 * a.1 + b.0 * b.1) / (a.1 + b.1), a.1 + b.1, a.2 + b.2));
        }
    }
    paquets.iter().flat_map(|p| std::iter::repeat_n(p.0, p.2)).zip(&rangs).zip(l).map(|((c, r), x)| if (c + r - x.1).abs() < 1e-6 { x.1 } else { c + r }).collect()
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
    let tours = if travail > 12_000_000 { 1 } else if travail > 4_000_000 { 2 } else { 6 };
    table.ajuste(&places, &mut poses, &mut prix, tours);
    if tours > 1 && table.alterne(&places, &mut poses, &mut prix) {
        table.ajuste(&places, &mut poses, &mut prix, 2);
    }
    let mut marges = [0.0_f64; 4];
    for (i, lieux) in table.lieux.iter().enumerate() {
        for l in lieux {
            let c = plus(l.c, poses[i].d);
            // Le cadre doit contenir la ligne entière, accents et indices compris.
            // La boîte d'encre, plus serrée, sert seulement à éviter les collisions.
            let e = &s.etiquettes[i];
            let ligne = Boite::centree(c, e.w * poses[i].z, e.h * poses[i].z).elargie(1.0);
            for (m, x) in marges.iter_mut().zip(ligne.sort(&s.cadre)) {
                *m = m.max(x);
            }
            poses[i].halo |= s.etiquettes[i].jeu != Jeu::Fixe && !table.voulues[i] && table.barre(i, l, poses[i].d, poses[i].z, 0.0) > 0.12;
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
fn encre(s: &Scene, i: usize, c: P, texte: Option<[f64; 4]>, air: f64) -> impl Fn(P, P) -> f64 {
    let e = &s.etiquettes[i];
    let [w, haut, bas, angle] = texte.unwrap_or([e.w, e.encre[0], e.encre[1], 0.0]);
    let b = Boite { x0: -w / 2.0, y0: haut, x1: w / 2.0, y1: bas }.elargie(air);
    let (sin, cos) = angle.sin_cos();
    let local = move |p| {
        let [x, y] = moins(p, c);
        [cos * x + sin * y, cos * y - sin * x]
    };
    move |p, q| b.dedans(local(p), local(q))
}

/// Ce fond porte-t-il tout le texte ?
fn tient(b: &Boite, fond: &Boite) -> bool {
    b.sort(fond).iter().all(|x| *x < 2.0)
}
/// Le plus haut des fonds opaques sous ce texte, et le nombre de traits qu'il cache.
fn fond(e: &crate::scene::Etat, b: &Boite) -> Option<(usize, Boite)> {
    e.fonds.iter().copied().filter(|(_, f)| tient(b, f)).max_by_key(|f| f.0)
}

/// Une étiquette et ce qui la touche, pour le contrôle de lisibilité.
/// Un trait tracé avant le fond opaque qui porte le texte ne se voit plus.
pub(crate) fn barree(s: &Scene, v: &crate::scene::Vue, e: &crate::scene::Etat) -> bool {
    let longueur = encre(s, v.i, v.c, v.texte, 0.0);
    let l: f64 = e.traits.iter().skip(fond(e, &s.boite(v.i, v.c)).map_or(0, |f| f.0)).filter(|t| !t.plein).map(|t| t.poids * t.l.windows(2).map(|w| longueur(w[0], w[1])).sum::<f64>()).sum();
    l > 0.45 * s.taille
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scene::{Etat, Etiquette, Trait, Vue, encre_usuelle};

    const CADRE: Boite = Boite { x0: 0.0, y0: 0.0, x1: 300.0, y1: 200.0 };
    fn etiquette(jeu: Jeu, v: P) -> Etiquette {
        Etiquette { jeu, v, w: 14.0, h: 18.0, encre: encre_usuelle(18.0), nom: false, lisere: false }
    }
    fn ligne(l: &[P]) -> Trait {
        Trait { poids: 1.0, plein: false, l: l.to_vec() }
    }
    fn scene(etiquettes: Vec<Etiquette>, etats: Vec<Etat>) -> Scene {
        Scene { cadre: CADRE, taille: 16.0, etiquettes, etats, reduit: true }
    }

    #[test]
    fn une_etiquette_libre_ne_bouge_pas() {
        let s = scene(vec![etiquette(Jeu::Autour, [12.0, -12.0])], vec![Etat { points: vec![], fonds: vec![], vues: vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }], traits: vec![ligne(&[[0.0, 180.0], [300.0, 180.0]])] }]);
        let p = place(&s);
        assert_eq!(p.poses[0], Pose::default());
        assert_eq!(p.marges, [0.0; 4]);
    }

    #[test]
    fn un_mot_incline_peut_longer_un_trait() {
        let s = scene(vec![etiquette(Jeu::Leger, [0.0; 2])], vec![]);
        let v = Vue { i: 0, c: [50.0, 50.0], f: 1.0, texte: Some([80.0, -4.8, 4.8, std::f64::consts::FRAC_PI_4]) };
        let avec = |t| Etat { traits: vec![t], ..Etat::default() };
        assert!(!barree(&s, &v, &avec(ligne(&[[0.0, 12.0], [90.0, 102.0]]))));
        assert!(barree(&s, &v, &avec(ligne(&[[0.0, 0.0], [100.0, 100.0]]))));
    }

    #[test]
    fn elle_quitte_le_trait_qui_la_barre() {
        // un point sur une droite montante, son nom posé dessus par erreur
        let s = scene(vec![etiquette(Jeu::Autour, [11.0, -11.0])], vec![Etat { points: vec![], fonds: vec![], vues: vec![Vue { texte: None, i: 0, c: [111.0, 89.0], f: 1.0 }], traits: vec![ligne(&[[40.0, 160.0], [180.0, 20.0]])] }]);
        let p = place(&s);
        assert!(p.gene_avant > 5.0 && p.gene_apres < 0.5, "{} → {}", p.gene_avant, p.gene_apres);
        assert!(dist([111.0 + p.poses[0].d[0], 89.0 + p.poses[0].d[1]], [100.0, 100.0]) < 26.0, "elle reste près de son point");
        assert!(!p.poses[0].halo);
    }

    #[test]
    fn deux_etiquettes_superposees_se_separent() {
        let vues = vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }, Vue { texte: None, i: 1, c: [104.0, 101.0], f: 1.0 }];
        let p = place(&scene(vec![etiquette(Jeu::Leger, [0.0; 2]), etiquette(Jeu::Leger, [0.0; 2])], vec![Etat { points: vec![], fonds: vec![], vues, traits: vec![] }]));
        assert!(p.gene_apres < 0.1 * p.gene_avant);
    }

    #[test]
    fn un_seul_deplacement_pour_toutes_les_etapes() {
        // le point avance ; à la seconde étape seulement, son nom rencontre un trait
        let etat = |x: f64| Etat { points: vec![], fonds: vec![], vues: vec![Vue { texte: None, i: 0, c: [x + 12.0, 100.0], f: 1.0 }], traits: vec![ligne(&[[162.0, 20.0], [162.0, 180.0]])] };
        let p = place(&scene(vec![etiquette(Jeu::Autour, [12.0, 0.0])], vec![etat(60.0), etat(150.0)]));
        assert!(p.poses[0].d != [0.0, 0.0] && p.gene_apres < 0.5);
    }

    #[test]
    fn une_etiquette_trop_longue_demande_de_la_place() {
        let mut e = etiquette(Jeu::Leger, [0.0; 2]);
        e.w = 120.0;
        let p = place(&scene(vec![e], vec![Etat { points: vec![], fonds: vec![], vues: vec![Vue { texte: None, i: 0, c: [290.0, 100.0], f: 1.0 }], traits: vec![] }]));
        assert!(p.marges[2] > 30.0 && p.marges[0] == 0.0, "{:?}", p.marges);
    }

    #[test]
    fn un_nombre_barre_ou_entoure_reste_en_place() {
        let cercle = |n: i32| Trait { poids: 1.0, plein: false, l: (0..=n).map(|i| f64::from(i) * std::f64::consts::TAU / f64::from(n)).map(|a| [100.0 + 12.0 * a.cos(), 100.0 + 12.0 * a.sin()]).collect() };
        for t in [ligne(&[[92.0, 108.0], [108.0, 92.0]]), cercle(20), cercle(40)] {
            let s = scene(vec![etiquette(Jeu::Leger, [0.0; 2])], vec![Etat { points: vec![], fonds: vec![], vues: vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }], traits: vec![t] }]);
            assert_eq!(place(&s).poses[0], Pose::default());
        }
    }

    #[test]
    fn une_etiquette_en_remplace_une_autre() {
        let vues = vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }, Vue { texte: None, i: 1, c: [100.0, 100.0], f: 1.0 }];
        let p = place(&scene(vec![etiquette(Jeu::Leger, [0.0; 2]), etiquette(Jeu::Leger, [0.0; 2])], vec![Etat { points: vec![], fonds: vec![], vues, traits: vec![] }]));
        assert_eq!(p.poses, vec![Pose::default(); 2]);
    }

    #[test]
    fn une_graduation_reste_en_face_de_son_trait() {
        let s = scene(vec![etiquette(Jeu::Graduation, [-12.0, 0.0])], vec![Etat { points: vec![], fonds: vec![], vues: vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }], traits: vec![ligne(&[[0.0, 160.0], [200.0, 40.0]])] }]);
        assert_eq!(place(&s).poses[0], Pose { halo: true, ..Pose::default() });
    }

    #[test]
    fn un_nom_ne_va_pas_sur_un_autre_point() {
        // A en (100, 100), son nom barré ; B tout près, à droite
        let (a, b) = (etiquette(Jeu::Autour, [0.0, -14.0]), etiquette(Jeu::Autour, [0.0, 14.0]));
        let vues = vec![Vue { texte: None, i: 0, c: [100.0, 86.0], f: 1.0 }, Vue { texte: None, i: 1, c: [126.0, 114.0], f: 1.0 }];
        let p = place(&scene(vec![a, b], vec![Etat { points: vec![], fonds: vec![], vues, traits: vec![ligne(&[[40.0, 86.0], [160.0, 86.0]])] }]));
        let c = [100.0 + p.poses[0].d[0], 86.0 + p.poses[0].d[1]];
        assert!(p.poses[0].d != [0.0, 0.0] && dist(c, [100.0, 100.0]) < dist(c, [126.0, 100.0]), "{c:?}");
    }

    #[test]
    fn une_case_de_tableau_reste_en_place() {
        let s = scene(vec![etiquette(Jeu::Fixe, [0.0; 2])], vec![Etat { points: vec![], fonds: vec![], vues: vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }], traits: vec![ligne(&[[0.0, 100.0], [300.0, 100.0]])] }]);
        assert_eq!(place(&s).poses[0], Pose::default());
    }

    #[test]
    fn lisere_sur_un_trait_mais_pas_sur_une_surface() {
        let grille: Vec<Trait> = (0..30).flat_map(|i| [ligne(&[[f64::from(i) * 10.0, 0.0], [f64::from(i) * 10.0, 200.0]])]).collect();
        let vues = vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }];
        let e = vec![etiquette(Jeu::Leger, [0.0; 2])];
        assert!(place(&scene(e.clone(), vec![Etat { points: vec![], fonds: vec![], vues: vues.clone(), traits: grille.clone() }])).poses[0].halo);
        let mut t = grille;
        t.push(Trait { poids: 0.3, plein: true, l: vec![[0.0, 0.0], [300.0, 0.0], [300.0, 200.0], [0.0, 200.0]] });
        assert!(!place(&scene(e, vec![Etat { points: vec![], fonds: vec![], vues, traits: t }])).poses[0].halo);
    }

    /// Un nom écrit au-dessus de son point.
    fn nomme(x: f64, w: f64) -> (Etiquette, Vue) {
        (Etiquette { w, nom: true, ..etiquette(Jeu::Autour, [0.0, -16.0]) }, Vue { texte: None, i: 0, c: [x, 84.0], f: 1.0 })
    }
    fn rangee(ecart: f64, n: usize, w: f64) -> (Scene, Vec<P>) {
        let points: Vec<P> = (0..n).map(|i| [90.0 + ecart * i as f64, 100.0]).collect();
        let (e, v): (Vec<_>, Vec<_>) = points.iter().enumerate().map(|(i, p)| (nomme(p[0], w).0, Vue { i, ..nomme(p[0], w).1 })).unzip();
        (scene(e, vec![Etat { points: points.clone(), vues: v, ..Etat::default() }]), points)
    }

    #[test]
    fn un_nom_trompe_quand_il_est_devant_le_voisin() {
        let b = |x: f64| Boite::centree([x, 84.0], 14.0, 14.0);
        let (a, q) = ([100.0, 100.0], [112.0, 100.0]);
        assert!(!trompeuse(&b(100.0), [100.0, 84.0], a, q));
        assert!(trompeuse(&b(111.0), [111.0, 84.0], a, q));
        assert!(!trompeuse(&b(101.0), [101.0, 84.0], a, [101.0, 100.0]), "deux points confondus ont le même nom");
    }

    #[test]
    fn la_marque_la_plus_proche_est_la_sienne() {
        let (pres, loin) = ([103.0, 100.0], [120.0, 100.0]);
        assert_eq!(autres_points(&[pres, loin], vec![], [100.0, 100.0], 16.0), vec![loin]);
        // un autre nom la serre de plus près : elle est à lui
        assert_eq!(autres_points(&[pres], vec![[103.5, 100.0]], [100.0, 100.0], 16.0).len(), 2);
    }

    #[test]
    fn des_noms_trop_larges_gardent_leur_point() {
        for (ecart, n) in [(12.6, 3), (12.6, 5), (8.4, 5), (6.3, 5)] {
            let (s, points) = rangee(ecart, n, 17.0);
            let p = place(&s);
            for (i, pose) in p.poses.iter().enumerate() {
                let c = plus(s.etats[0].vues[i].c, pose.d);
                let b = Boite { x0: c[0] - 8.5 * pose.z, y0: c[1] - 7.2 * pose.z, x1: c[0] + 8.5 * pose.z, y1: c[1] + 7.2 * pose.z };
                assert!(points.iter().enumerate().all(|(j, q)| j == i || !trompeuse(&b, c, points[i], *q)), "écart {ecart} : le nom {i} passe devant un autre point");
            }
            assert!(p.poses.iter().all(|p| p.z >= 0.7), "écart {ecart} : {:?}", p.poses);
        }
    }

    #[test]
    fn un_croisement_passager_ne_change_pas_la_place() {
        let (e, v) = nomme(100.0, 14.0);
        let etat = |x: f64| Etat { points: vec![[100.0, 100.0], [x, 84.0]], vues: vec![v.clone()], ..Etat::default() };
        assert_eq!(place(&scene(vec![e], vec![etat(20.0), etat(104.0), etat(200.0), etat(250.0)])).poses[0].d, [0.0, 0.0]);
    }

    #[test]
    fn un_trait_cache_par_un_fond_ne_gene_pas() {
        let case = Boite { x0: 80.0, y0: 80.0, x1: 120.0, y1: 120.0 };
        let etat = |fonds| Etat { fonds, vues: vec![Vue { texte: None, i: 0, c: [100.0, 100.0], f: 1.0 }], traits: vec![ligne(&[[0.0, 98.0], [300.0, 102.0]])], ..Etat::default() };
        let d = |fonds| place(&scene(vec![etiquette(Jeu::Leger, [0.0; 2])], vec![etat(fonds)])).poses[0].d;
        assert_eq!(d(vec![(1, case)]), [0.0, 0.0]);
        assert!(d(vec![]) != [0.0, 0.0] && d(vec![(0, case)]) != [0.0, 0.0], "un fond dessiné avant le trait ne le cache pas");
    }
}
