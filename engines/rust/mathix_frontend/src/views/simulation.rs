//! Simulations d'épreuve : des sujets composés à partir des exercices d'examens nationaux.
//!
//! Chaque simulation reprend la structure du bac : un exercice par thème principal de la
//! classe (les thèmes présents dans au moins la moitié des sujets), soit 4 exercices en
//! Sciences Mathématiques et 5 en Sciences Expérimentales. Trois niveaux sont proposés ;
//! le nombre d'étoiles affiché est celui de la moyenne réelle des exercices retenus.
//!
//! La composition est déterministe : elle ne dépend que des sujets publiés, si bien que
//! « Simulation ★★ n° 2 » désigne toujours la même épreuve (et la même progression).

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

/// Nombre d'épreuves proposées par niveau.
pub const SIMS_PER_LEVEL: usize = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct Simulation {
    /// Identifiant stable, aussi clé de progression : « sim-2-3 ».
    pub id: String,
    /// Niveau demandé (1 abordable, 2 standard, 3 exigeant).
    pub level: u8,
    /// Étoiles affichées : moyenne réelle des difficultés retenues.
    pub stars: u8,
    /// Numéro dans le niveau (1, 2, …).
    pub number: usize,
    pub exercises: Vec<Value>,
    pub points: f64,
}

/// Chemin virtuel d'une simulation : dans le dossier des examens, pour que les médias
/// des exercices (chemins relatifs) restent valides.
pub fn simulation_path(class_id: &str, sim_id: &str) -> String {
    format!("data/{class_id}/examen/{sim_id}.json")
}

/// « sim-2-3 » si le chemin désigne une simulation.
pub fn simulation_id_from_path(path: &str) -> Option<&str> {
    let file = path.rsplit('/').next()?;
    let id = file.strip_suffix(".json")?;
    let mut it = id.split('-');
    (it.next() == Some("sim")
        && it.next().and_then(|l| l.parse::<u8>().ok()).is_some()
        && it.next().and_then(|n| n.parse::<usize>().ok()).is_some()
        && it.next().is_none())
    .then_some(id)
}

fn difficulty_level(ex: &Value) -> u8 {
    let d = ex.get("difficulty").and_then(Value::as_str).unwrap_or("").to_lowercase();
    if d.contains("difficile") || d.contains("hard") {
        3
    } else if d.contains("facile") || d.contains("easy") {
        1
    } else {
        2
    }
}

/// Petit hachage stable (FNV-1a) pour départager les exercices sans hasard.
fn stable_hash(s: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in s.bytes() {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

fn canonical_key(path: &str) -> &str {
    let s = path.trim().trim_start_matches('/');
    s.strip_prefix("public/").unwrap_or(s)
}

/// Les simulations de la classe, ou `None` tant que tous les sujets ne sont pas chargés
/// (la composition doit être la même pour tout le monde).
pub fn build_simulations(index: Option<&Value>, docs: &BTreeMap<String, Value>) -> Option<Vec<Simulation>> {
    let list = index?.get("examens").or_else(|| index?.get("exams"))?.as_array()?;
    let mut loaded: Vec<(&str, &Value)> = Vec::new();
    for e in list {
        let path = e.get("path").and_then(Value::as_str)?;
        let doc = docs.get(canonical_key(path))?;
        loaded.push((path, doc));
    }
    if loaded.is_empty() {
        return None;
    }

    // Thèmes principaux : thème principal d'un exercice dans au moins la moitié des sujets.
    let mut presence: BTreeMap<String, usize> = BTreeMap::new();
    let mut first_seen: Vec<String> = Vec::new();
    for (_, doc) in &loaded {
        let mut seen = BTreeSet::new();
        for ex in doc.get("exercises").and_then(Value::as_array).into_iter().flatten() {
            if let Some(t) = ex.get("theme").and_then(Value::as_str) {
                if seen.insert(t.to_string()) {
                    *presence.entry(t.to_string()).or_default() += 1;
                    if !first_seen.iter().any(|x| x == t) {
                        first_seen.push(t.to_string());
                    }
                }
            }
        }
    }
    let half = loaded.len().div_ceil(2);
    // Ordre de l'épreuve : place moyenne du thème dans les vrais sujets.
    let mut rank: BTreeMap<String, (f64, f64)> = BTreeMap::new();
    for (_, doc) in &loaded {
        for (i, ex) in doc.get("exercises").and_then(Value::as_array).into_iter().flatten().enumerate() {
            if let Some(t) = ex.get("theme").and_then(Value::as_str) {
                let pos = ex.get("number").and_then(Value::as_f64).unwrap_or((i + 1) as f64);
                let e = rank.entry(t.to_string()).or_insert((0.0, 0.0));
                e.0 += pos;
                e.1 += 1.0;
            }
        }
    }
    let mean_rank = |t: &str| rank.get(t).map(|(s, n)| s / n.max(1.0)).unwrap_or(f64::MAX);
    let mut main: Vec<String> = first_seen.into_iter().filter(|t| presence.get(t).copied().unwrap_or(0) >= half).collect();
    main.sort_by(|a, b| mean_rank(a).partial_cmp(&mean_rank(b)).unwrap_or(std::cmp::Ordering::Equal));
    if main.len() < 3 {
        return None;
    }

    // Réservoir par thème : (exercice, niveau, sujet).
    let mut pools: BTreeMap<&str, Vec<(&Value, u8, &str)>> = BTreeMap::new();
    for (path, doc) in &loaded {
        for ex in doc.get("exercises").and_then(Value::as_array).into_iter().flatten() {
            if let Some(t) = ex.get("theme").and_then(Value::as_str) {
                if main.iter().any(|m| m == t) {
                    pools.entry(t).or_default().push((ex, difficulty_level(ex), path));
                }
            }
        }
    }

    let mut out = Vec::new();
    for level in 1u8..=3 {
        let mut used: BTreeSet<String> = BTreeSet::new();
        for k in 0..SIMS_PER_LEVEL {
            let mut picked: Vec<Value> = Vec::new();
            let mut exams_in_sim: BTreeSet<&str> = BTreeSet::new();
            let mut diff_sum = 0u32;
            let mut pts_sum = 0.0f64;
            let n_main = main.len();
            for (ti, theme) in main.iter().enumerate() {
                let Some(pool) = pools.get(theme.as_str()) else { continue };
                // Le plus gros exercice (souvent le problème) complète l'épreuve à 20 points.
                let is_closer = ti + 1 == n_main;
                let free = |ex: &Value| !used.contains(ex.get("id").and_then(Value::as_str).unwrap_or(""));
                let weight = |ex: &Value| ex.get("points").and_then(Value::as_f64).unwrap_or(0.0);
                // Le dernier exercice est un vrai problème (≥ 5 pts), pas une question isolée.
                let need_problem = is_closer && pool.iter().any(|(ex, _, _)| free(ex) && weight(ex) >= 5.0);
                let best = pool
                    .iter()
                    .filter(|(ex, _, _)| free(ex) && (!need_problem || weight(ex) >= 5.0))
                    .min_by_key(|(ex, lv, path)| {
                        let id = ex.get("id").and_then(Value::as_str).unwrap_or("");
                        let pts = ex.get("points").and_then(Value::as_f64).unwrap_or(0.0);
                        let off = if is_closer { ((pts_sum + pts - 20.0).abs() * 2.0).round() as u32 } else { 0 };
                        // Le niveau prime ; viser 20 points coûte au plus un niveau.
                        let dist = (*lv as i32 - level as i32).unsigned_abs();
                        (
                            dist * 3 + match off { 0 => 0, 1..=2 => 1, 3..=4 => 2, _ => 4 },
                            off,
                            exams_in_sim.contains(path) as u8,
                            stable_hash(&format!("{id}#{level}#{k}")),
                        )
                    });
                if let Some((ex, lv, path)) = best {
                    if let Some(id) = ex.get("id").and_then(Value::as_str) {
                        used.insert(id.to_string());
                    }
                    exams_in_sim.insert(path);
                    diff_sum += *lv as u32;
                    pts_sum += ex.get("points").and_then(Value::as_f64).unwrap_or(0.0);
                    picked.push((*ex).clone());
                }
            }
            if picked.len() < main.len() {
                continue;
            }
            let mean = diff_sum as f64 / picked.len() as f64;
            let stars = if mean < 1.9 { 1 } else if mean < 2.5 { 2 } else { 3 };
            let points = picked.iter().filter_map(|e| e.get("points").and_then(Value::as_f64)).sum();
            out.push(Simulation {
                id: format!("sim-{level}-{}", k + 1),
                level,
                stars,
                number: k + 1,
                exercises: picked,
                points,
            });
        }
    }
    Some(out)
}

/// Document d'épreuve (même forme qu'un sujet national) pour une simulation.
pub fn simulation_doc(sim: &Simulation, index: Option<&Value>, docs: &BTreeMap<String, Value>) -> Value {
    let duration = index
        .and_then(|d| d.get("examens"))
        .and_then(Value::as_array)
        .and_then(|a| a.first())
        .and_then(|e| e.get("path").and_then(Value::as_str))
        .and_then(|p| docs.get(canonical_key(p)))
        .and_then(|d| d.get("duration").and_then(Value::as_u64))
        .unwrap_or(180);
    let exercises: Vec<Value> = sim
        .exercises
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let mut e = e.clone();
            if let Some(o) = e.as_object_mut() {
                o.insert("number".into(), json!(i + 1));
            }
            e
        })
        .collect();
    json!({
        "id": sim.id,
        "title": format!("Simulation {} — épreuve {}", "★".repeat(sim.stars as usize), sim.number),
        "type": "simulation",
        "duration": duration,
        "totalPoints": sim.points,
        "exercises": exercises,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Value, BTreeMap<String, Value>) {
        let mut docs = BTreeMap::new();
        let mut examens = Vec::new();
        for y in 0..6 {
            let path = format!("data/c/examen/nat_{y}.json");
            let ex = |n: u32, theme: &str, diff: &str, pts: f64| {
                json!({ "id": format!("e{y}-{n}"), "number": n, "theme": theme, "difficulty": diff, "points": pts, "questions": [] })
            };
            let mut exs = vec![
                ex(1, "complexes", if y % 2 == 0 { "facile" } else { "moyen" }, 3.0),
                ex(2, "geometrie", if y % 3 == 0 { "difficile" } else { "facile" }, 3.0),
                ex(3, "probabilites", "moyen", 3.0),
                ex(4, "analyse", if y < 3 { "difficile" } else { "moyen" }, 11.0),
            ];
            if y == 0 {
                exs.push(ex(5, "rare", "facile", 2.0));
            }
            docs.insert(path.clone(), json!({ "id": format!("nat-{y}"), "duration": 180, "exercises": exs }));
            examens.push(json!({ "id": format!("nat-{y}"), "year": 2020 + y, "path": path }));
        }
        let index = json!({ "themes": [{ "id": "analyse" }, { "id": "complexes" }, { "id": "geometrie" }, { "id": "probabilites" }], "examens": examens });
        (index, docs)
    }

    #[test]
    fn simulations_take_one_exercise_per_main_theme_and_end_with_analysis() {
        let (index, docs) = fixture();
        let sims = build_simulations(Some(&index), &docs).expect("all loaded");
        assert_eq!(sims.len(), 3 * SIMS_PER_LEVEL);
        for s in &sims {
            let themes: Vec<&str> = s.exercises.iter().map(|e| e["theme"].as_str().unwrap()).collect();
            assert_eq!(themes, ["complexes", "geometrie", "probabilites", "analyse"], "{}", s.id);
            assert_eq!(s.exercises.iter().map(|e| e["number"].as_u64().unwrap()).collect::<Vec<_>>(), [1, 2, 3, 4]);
            assert!((s.points - 20.0).abs() < 1e-9);
        }
        // Pas deux fois le même exercice dans un même niveau.
        let lvl1: Vec<&str> = sims.iter().filter(|s| s.level == 1).flat_map(|s| s.exercises.iter().map(|e| e["id"].as_str().unwrap())).collect();
        let uniq: BTreeSet<&&str> = lvl1.iter().collect();
        assert_eq!(uniq.len(), lvl1.len());
        // Le niveau abordable est réellement plus facile que le niveau exigeant.
        let first = sims.iter().find(|s| s.id == "sim-1-1").unwrap();
        let hard = sims.iter().find(|s| s.id == "sim-3-1").unwrap();
        assert!(first.stars <= hard.stars);
        // Composition stable.
        assert_eq!(build_simulations(Some(&index), &docs).unwrap(), sims);
    }

    #[test]
    fn simulations_wait_for_every_exam_and_parse_their_path() {
        let (index, mut docs) = fixture();
        docs.remove("data/c/examen/nat_3.json");
        assert!(build_simulations(Some(&index), &docs).is_none());
        assert_eq!(simulation_id_from_path("data/c/examen/sim-2-3.json"), Some("sim-2-3"));
        assert_eq!(simulation_id_from_path("data/c/examen/nat_2020_normale.json"), None);
        assert_eq!(simulation_path("c", "sim-1-2"), "data/c/examen/sim-1-2.json");
    }

}
