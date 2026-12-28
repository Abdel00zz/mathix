//! Moteur mixte 3.8. Les deux textes ne sont lus qu'à l'ouverture ou à l'édition.
//! Les poses et les gestes travaillent ensuite sur un seul point, en unités de la scène.
use serde::{Deserialize, Serialize};

pub mod lecture;
pub mod temps;
#[cfg(target_arch = "wasm32")]
mod wasm;

pub type Point = [f64; 2];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Construction {
    pub nom: String,
    pub depart: Point,
    pub segment: [Point; 2],
    pub origine: Point,
    pub couleur: String,
    pub etiquette: String,
    pub ancre: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Mouvement {
    pub nom: String,
    pub depart: Point,
    pub actions: Vec<Action>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Vers { cible: Point, duree: f64 },
    Attendre(f64),
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Erreur {
    pub source: String,
    pub ligne: usize,
    pub message: String,
}

impl Erreur {
    pub fn new(source: &str, ligne: usize, message: impl Into<String>) -> Self {
        Self { source: source.into(), ligne, message: message.into() }
    }
}

#[derive(Deserialize)]
struct Document {
    schema: String,
    repere: Repere,
    sources: [Source; 2],
    liaisons: [Liaison; 1],
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Repere {
    unite: f64,
    axe_y: String,
    plan_z: f64,
}
#[derive(Deserialize)]
struct Source {
    id: String,
    langage: String,
    lignes: Vec<String>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Liaison {
    id: String,
    point_tikz: String,
    centre_manim: String,
}

/// Métadonnées immuables transmises une fois au dessin.
#[derive(Debug, Serialize)]
pub struct Description {
    pub id: String,
    pub construction: Construction,
    pub duree: f64,
}

pub struct Scene {
    pub description: Description,
    pub temps: temps::Temps,
}

fn erreur(message: &str) -> Erreur {
    Erreur::new("scene", 0, message)
}

fn identifiant(s: &str) -> bool {
    !s.is_empty() && s.len() <= 64 && s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_' || c == b'-')
}

/// Lit le contrat de scène v1. Les résultats de vérification éventuels du
/// document servent exclusivement aux tests et n'entrent jamais dans les calculs.
pub fn ouvrir(octets: &[u8]) -> Result<Scene, Erreur> {
    if octets.len() > 128 * 1024 {
        return Err(erreur("Document au-delà de 128 Kio."));
    }
    let doc: Document = serde_json::from_slice(octets)
        .map_err(|e| Erreur::new("scene", e.line(), "Format attendu pour la scène mixte v1 : deux sources et une liaison."))?;
    if doc.schema != "mathix.scene-mixte.exemple.v1" {
        return Err(erreur("Version de document non reconnue."));
    }
    if doc.repere.unite != 1.0 || doc.repere.axe_y != "haut" || doc.repere.plan_z != 0.0 {
        return Err(erreur("Le repère 3.8 est unitaire, à axe vertical ascendant, dans le plan z = 0."));
    }
    let [a,b] = doc.sources;
    let (t,m) = match (a.langage.as_str(),b.langage.as_str()) {
        ("tikz-dyna", "manim") => (a,b),
        ("manim", "tikz-dyna") => (b,a),
        _ => return Err(erreur("Il faut une source TikZ-Dyna et une source Manim.")),
    };
    let [lien] = doc.liaisons;
    if t.id == m.id || ![&t.id,&m.id,&lien.id].iter().all(|s| identifiant(s)) {
        return Err(erreur("Vérifiez les identifiants de la scène et des deux sources distinctes."));
    }
    for source in [&t, &m] {
        if source.lignes.len() > 512 || source.lignes.iter().any(|l| l.contains(['\r','\n'])) {
            return Err(erreur("Une instruction par ligne et 512 lignes au maximum par source."));
        }
    }
    let construction = lecture::tikz(&t.lignes.join("\n"))?;
    let mouvement = lecture::manim(&m.lignes.join("\n"))?;
    if lien.point_tikz != format!("{}.{}", t.id, construction.nom)
        || lien.centre_manim != format!("{}.{}", m.id, mouvement.nom) {
        return Err(erreur("La liaison doit désigner le point TikZ et le centre du Dot Manim."));
    }
    if mouvement.depart != construction.depart {
        return Err(erreur("Le centre du Dot et le point TikZ doivent avoir la même position initiale."));
    }
    let temps = temps::Temps::new(construction.depart, construction.segment, &mouvement.actions)?;
    let description = Description { id: lien.id, construction, duree: temps.duree() };
    Ok(Scene { description, temps })
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{Value, json};

    fn contrat() -> Value {
        serde_json::from_str(include_str!("../../../../doc/contrats/scene-mixte-v1.json")).unwrap()
    }

    #[test]
    fn la_scene_lie_les_deux_extraits_du_contrat() {
        let doc = contrat();
        let mut scene = ouvrir(&serde_json::to_vec(&doc).unwrap()).unwrap();
        assert_eq!(scene.description.id, "sommet");
        assert_eq!(scene.description.duree, 3400.0);
        let temps = &mut scene.temps;
        for e in doc["verification"]["posesSansGeste"].as_array().unwrap() {
            let p = temps.pose(e["ms"].as_f64().unwrap()).point;
            assert_eq!(p, [e["sommet"][0].as_f64().unwrap(), e["sommet"][1].as_f64().unwrap()]);
        }
        assert_eq!(temps.pose(2000.0).repos, 1400.0);
        let p = temps.glisse(1000.0, [5.0, 2.0]);
        assert_eq!(p.point, [4.0, 1.0]);
        assert!(p.suspendu);
        assert!(!temps.reprend(1000.0).suspendu);
        assert_eq!(temps.pose(1500.0).point, [3.5, 1.0]);
        temps.reinitialise();
        assert_eq!(temps.pose(1000.0).point, [2.0, 1.0]);
    }

    #[test]
    fn la_liaison_est_explicite_et_independante_de_l_ordre() {
        let mut doc = contrat();
        doc["sources"].as_array_mut().unwrap().reverse();
        doc.as_object_mut().unwrap().remove("verification");
        assert!(ouvrir(&serde_json::to_vec(&doc).unwrap()).is_ok());
        for (champ, valeur) in [
            ("/sources/0/id",json!("construction")),
            ("/liaisons/0/centreManim",json!("mouvement.q")),
            ("/liaisons/0/pointTikz",json!("construction.B")),
            ("/sources/0/lignes/0",json!("p = Dot([2,1,0])")),
            ("/repere/planZ",json!(1)),
            ("/schema",json!("autre")),
        ] {
            let mut autre = doc.clone();
            *autre.pointer_mut(champ).unwrap() = valeur;
            assert!(ouvrir(&serde_json::to_vec(&autre).unwrap()).is_err(), "{champ}");
        }
    }
}
