//! Une piste linéaire en temps absolu, en millisecondes. Les attentes sont les
//! intervalles entre deux déplacements. Lire une pose n'alloue rien et ne
//! dépend ni de la cadence des images ni de la dernière pose demandée.
use crate::{Action, Erreur, Point};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub point: Point,
    /// Temps de sommeil disponible avant le prochain mouvement ou geste.
    pub repos: f64,
    pub suspendu: bool,
}

#[derive(Debug)]
struct Trajet {
    debut: f64,
    fin: f64,
    cible: Point,
}

#[derive(Debug)]
struct Geste {
    ms: f64,
    point: Point,
}

#[derive(Debug)]
pub struct Temps {
    depart: Point,
    segment: [Point; 2],
    trajets: Vec<Trajet>,
    duree: f64,
    gestes: Vec<Geste>,
    suspendu: bool,
}

fn entre(a: Point, b: Point, u: f64) -> Point {
    if u <= 0.0 {
        a
    } else if u >= 1.0 {
        b
    } else {
        [a[0] + u * (b[0] - a[0]), a[1] + u * (b[1] - a[1])]
    }
}

/// La même projection orthogonale s'applique aux cibles et au pointeur.
fn projette([a, b]: [Point; 2], p: Point) -> Option<Point> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let norme2 = dx * dx + dy * dy;
    if !norme2.is_finite() || norme2 <= 0.0 {
        return None;
    }
    let u = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / norme2;
    u.is_finite().then(|| entre(a, b, u))
}

impl Temps {
    pub fn new(depart: Point, segment: [Point; 2], actions: &[Action]) -> Result<Self, Erreur> {
        let erreur = |message: &str| Erreur::new("scene", 0, message);
        let debut = projette(segment, depart)
            .ok_or_else(|| erreur("Le segment doit avoir deux extrémités distinctes et des coordonnées finies."))?;
        // Tolérer uniquement l'arrondi du calcul de projection.
        let echelle = segment.iter().flatten().fold(1.0_f64, |m, v| m.max(v.abs()));
        if (debut[0] - depart[0]).abs().max((debut[1] - depart[1]).abs()) > 32.0 * f64::EPSILON * echelle {
            return Err(erreur("Le point de départ doit appartenir au segment."));
        }
        let mut trajets = Vec::new();
        let mut duree = 0.0;
        for &action in actions {
            let pas = match action {
                Action::Vers { duree, .. } | Action::Attendre(duree) => duree,
            };
            let fin = duree + pas;
            if !fin.is_finite() || fin <= duree {
                return Err(erreur("Chaque action doit avoir une durée positive et finie."));
            }
            if let Action::Vers { cible, .. } = action {
                let cible = projette(segment, cible).ok_or_else(|| erreur("La cible doit avoir des coordonnées finies."))?;
                trajets.push(Trajet { debut: duree, fin, cible });
            }
            duree = fin;
        }
        Ok(Self { depart: debut, segment, trajets, duree, gestes: Vec::new(), suspendu: false })
    }

    pub fn duree(&self) -> f64 {
        self.duree
    }

    /// À la fin d'un trajet, sa cible remplace toutes les interventions
    /// antérieures. Un geste à l'instant précis de l'arrivée reste prioritaire.
    pub fn pose(&self, ms: f64) -> Pose {
        let t = ms.max(0.0).min(self.duree);
        let i = self.trajets.partition_point(|m| m.fin <= t);
        let j = self.gestes.partition_point(|g| g.ms <= t);
        let (mut depuis, mut point) = match self.trajets[..i].last() {
            Some(m) => (m.fin, m.cible),
            None => (0.0, self.depart),
        };
        if let Some(g) = self.gestes[..j].last().filter(|g| g.ms >= depuis) {
            depuis = g.ms;
            point = g.point;
        }
        // Un saut temporel ne doit pas sauter un geste enregistré pendant une attente.
        let reveil = self.gestes.get(j).map_or(self.duree, |g| g.ms);
        let repos = match self.trajets.get(i) {
            None => reveil - t,
            Some(m) if m.debut > t => reveil.min(m.debut) - t,
            Some(m) if point == m.cible => reveil.min(m.fin) - t,
            Some(m) => {
                let debut = depuis.max(m.debut);
                point = entre(point, m.cible, (t - debut) / (m.fin - debut));
                0.0
            }
        };
        Pose { point, repos, suspendu: self.suspendu }
    }

    /// L'hôte suspend son horloge à cet instant. Les positions successives
    /// du doigt à temps égal ne comptent que pour un geste. Intervenir après
    /// un retour arrière remplace la suite du journal, sans modifier le passé.
    pub fn glisse(&mut self, ms: f64, point: Point) -> Pose {
        let Some(point) = projette(self.segment, point).filter(|_| ms.is_finite()) else {
            return self.pose(ms);
        };
        let ms = ms.clamp(0.0, self.duree);
        self.gestes.truncate(self.gestes.partition_point(|g| g.ms < ms));
        self.gestes.push(Geste { ms, point });
        self.suspendu = true;
        self.pose(ms)
    }

    /// Le prochain trajet garde son échéance, même s'il était déjà commencé.
    pub fn reprend(&mut self, ms: f64) -> Pose {
        self.suspendu = false;
        self.pose(ms)
    }

    pub fn reinitialise(&mut self) {
        self.gestes.clear();
        self.suspendu = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use Action::{Attendre, Vers};

    const SUPPORT: [Point; 2] = [[0.0, 1.0], [4.0, 1.0]];

    fn piste(actions: &[Action]) -> Temps {
        Temps::new([1.0, 1.0], SUPPORT, actions).unwrap()
    }

    fn exemple() -> Temps {
        piste(&[Vers { cible: [3.0, 1.0], duree: 2000.0 }, Attendre(1400.0)])
    }

    #[test]
    fn contrat_poses_repos_et_retour_arriere() {
        let t = exemple();
        assert_eq!(t.duree(), 3400.0);
        for (ms, x, repos) in [
            (0.0, 1.0, 0.0),
            (500.0, 1.5, 0.0),
            (1000.0, 2.0, 0.0),
            (2000.0, 3.0, 1400.0),
            (2700.0, 3.0, 700.0),
            (3400.0, 3.0, 0.0),
            (1000.0, 2.0, 0.0),
        ] {
            assert_eq!(t.pose(ms), Pose { point: [x, 1.0], repos, suspendu: false });
        }
        assert_eq!(t.pose(-100.0), t.pose(0.0));
        assert_eq!(t.pose(4000.0), t.pose(3400.0));
    }

    #[test]
    fn glissement_puis_reprise_sans_saut_sur_le_temps_restant() {
        let mut t = exemple();
        let avant = t.pose(1000.0);
        t.glisse(1000.0, [1.0, -7.0]);
        let geste = t.glisse(1000.0, [5.0, 2.0]);
        assert!(geste.suspendu);
        assert_eq!(geste.point, [4.0, 1.0]);
        assert_eq!(t.gestes.len(), 1);
        assert_eq!(t.reprend(1000.0), Pose { suspendu: false, ..geste });
        assert_eq!(t.pose(1500.0).point, [3.5, 1.0]);
        assert_eq!(t.pose(2000.0).point, [3.0, 1.0]);
        assert_eq!(t.pose(500.0).point, [1.5, 1.0]);
        assert_eq!(t.pose(1000.0).point, geste.point);
        t.reinitialise();
        assert_eq!(t.pose(1000.0), avant);
    }

    #[test]
    fn le_journal_rejoue_les_gestes_et_permet_de_reecrire_la_suite() {
        let mut t = exemple();
        t.glisse(500.0, [-2.0, 0.0]);
        t.reprend(500.0);
        t.glisse(1500.0, [4.0, 7.0]);
        t.reprend(1500.0);
        assert_eq!(t.pose(1750.0).point, [3.5, 1.0]);
        assert_eq!(t.pose(1000.0).point, [1.0, 1.0]);
        t.glisse(1000.0, [2.0, 0.0]);
        t.reprend(1000.0);
        assert_eq!(t.pose(500.0).point, [0.0, 1.0]);
        assert_eq!(t.pose(1500.0).point, [2.5, 1.0]);
    }

    #[test]
    fn un_geste_pendant_une_attente_devient_le_depart_du_trajet_suivant() {
        let mut t = piste(&[
            Attendre(100.0),
            Vers { cible: [3.0, 1.0], duree: 100.0 },
            Attendre(100.0),
            Attendre(100.0),
            Vers { cible: [0.0, 1.0], duree: 200.0 },
        ]);
        assert_eq!(t.pose(0.0).repos, 100.0);
        assert_eq!(t.pose(200.0).repos, 200.0);
        t.glisse(350.0, [4.0, 1.0]);
        assert_eq!(t.reprend(350.0).repos, 50.0);
        assert_eq!(t.pose(200.0).repos, 150.0);
        assert_eq!(t.pose(400.0).point, [4.0, 1.0]);
        assert_eq!(t.pose(500.0).point, [2.0, 1.0]);
        assert_eq!(t.pose(600.0).point, [0.0, 1.0]);
        t.glisse(600.0, [2.5, 1.0]);
        assert_eq!(t.pose(600.0).point, [2.5, 1.0]);
    }

    #[test]
    fn la_projection_oblique_sert_aux_cibles_et_au_pointeur() {
        let mut t = Temps::new(
            [1.0, 1.0],
            [[2.0, 2.0], [0.0, 0.0]],
            &[Vers { cible: [3.0, 5.0], duree: 100.0 }],
        ).unwrap();
        assert_eq!(t.pose(100.0).point, [2.0, 2.0]);
        assert_eq!(t.glisse(0.0, [-1.0, 2.0]).point, [0.5, 0.5]);
        assert_eq!(t.reprend(50.0).point, [1.25, 1.25]);
        assert_eq!(t.glisse(50.0, [f64::NAN, 1.0]).point, [1.25, 1.25]);
        assert!(!t.pose(50.0).suspendu);
    }

    #[test]
    fn pas_de_support_degenere_de_depart_hors_segment_ni_de_duree_invalide() {
        assert!(Temps::new([0.0, 0.0], [[0.0, 0.0]; 2], &[]).is_err());
        assert!(Temps::new([0.0, 0.0], SUPPORT, &[]).is_err());
        assert!(Temps::new([f64::NAN, 1.0], SUPPORT, &[]).is_err());
        for d in [-1.0, 0.0, f64::NAN, f64::INFINITY] {
            assert!(Temps::new([1.0, 1.0], SUPPORT, &[Attendre(d)]).is_err());
        }
    }
}
