//! Data-driven zero-copy loader for Official Moroccan Mathematics Curricula (MEN BIOF JSON files).
//!
//! All curriculum content, capacities, pedagogical recommendations, study method tips,
//! and orientation paths live in external JSON files under `public/data/orientation/`.
//! Every accessor borrows directly from `serde_json::Value` to avoid redundant `String` cloning.

use serde_json::Value;

pub const ORIENTATION_INDEX_PATH: &str = "data/orientation/index.json";

/// Vue empruntée légère d'un chapitre du programme (zéro allocation de `String`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChapterRef<'a> {
    pub id: u32,
    pub title: &'a str,
    pub contents: Vec<&'a str>,
    pub capacities: Vec<&'a str>,
    pub recommendations: Vec<&'a str>,
}

/// Vue empruntée légère d'un conseil méthodologique (zéro allocation de `String`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MethodTipRef<'a> {
    pub title: &'a str,
    pub summary: &'a str,
    pub steps: Vec<&'a str>,
}

/// Vue empruntée légère d'une filière d'orientation (zéro allocation de `String`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OrientationPathRef<'a> {
    pub title: &'a str,
    pub tag: &'a str,
    pub description: &'a str,
    pub requirements: &'a str,
}

fn str_refs(v: Option<&Value>) -> Vec<&str> {
    v.and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(Value::as_str)
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .collect()
        })
        .unwrap_or_default()
}

/// Résout le chemin JSON d'une classe par lecture directe sans allocation intermédiaire.
pub fn orientation_class_path(index_doc: Option<&Value>, class_id: &str) -> String {
    let clean = class_id.trim();
    if let Some(classes) = index_doc.and_then(|d| d.get("classes")).and_then(Value::as_array) {
        for c in classes {
            if c.get("id").and_then(Value::as_str).map(str::trim) == Some(clean) {
                if let Some(p) = c
                    .get("path")
                    .or_else(|| c.get("file"))
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                {
                    return p.to_owned();
                }
                break;
            }
        }
    }
    if clean.is_empty() {
        "data/orientation/2eme-bac-sc-math.json".into()
    } else {
        format!("data/orientation/{clean}.json")
    }
}

/// Parcourt les chapitres d'un document JSON sans cloner les chaînes.
pub fn borrow_chapters(doc: &Value) -> Vec<ChapterRef<'_>> {
    doc.get("chapters")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .enumerate()
                .map(|(idx, ch)| ChapterRef {
                    id: ch
                        .get("id")
                        .and_then(Value::as_u64)
                        .map(|n| n as u32)
                        .unwrap_or((idx + 1) as u32),
                    title: ch.get("title").and_then(Value::as_str).map(str::trim).unwrap_or(""),
                    contents: str_refs(ch.get("contents")),
                    capacities: str_refs(ch.get("capacities")),
                    recommendations: str_refs(ch.get("recommendations")),
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Extrait directement les lignes d'un seul chapitre sans parcourir ni cloner tout le programme.
pub fn borrow_chapter_lines<'a>(doc: &'a Value, ch_id: u32, mode: &str) -> Vec<&'a str> {
    let Some(arr) = doc.get("chapters").and_then(Value::as_array) else {
        return Vec::new();
    };
    let Some(ch) = arr.iter().enumerate().find_map(|(idx, c)| {
        let id = c.get("id").and_then(Value::as_u64).map(|n| n as u32).unwrap_or((idx + 1) as u32);
        (id == ch_id).then_some(c)
    }) else {
        return Vec::new();
    };
    match mode {
        "capacities" => str_refs(ch.get("capacities")),
        "recommendations" => {
            let recs = str_refs(ch.get("recommendations"));
            if recs.is_empty() {
                str_refs(ch.get("contents"))
            } else {
                recs
            }
        }
        _ => str_refs(ch.get("contents")),
    }
}

fn borrow_tips_array(v: Option<&Value>) -> Vec<MethodTipRef<'_>> {
    v.and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|t| {
                    let title = t.get("title").and_then(Value::as_str).map(str::trim).unwrap_or("");
                    if title.is_empty() {
                        return None;
                    }
                    let summary = t
                        .get("summary")
                        .or_else(|| t.get("text"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .unwrap_or("");
                    Some(MethodTipRef {
                        title,
                        summary,
                        steps: str_refs(t.get("steps")),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Conseils méthodologiques empruntés (gère le format par cycle et le tableau direct).
pub fn borrow_method_tips<'a>(index_doc: Option<&'a Value>, class_id: &str) -> Vec<MethodTipRef<'a>> {
    let Some(mt) = index_doc.and_then(|d| d.get("methodTips")) else {
        return Vec::new();
    };
    if mt.is_array() {
        return borrow_tips_array(Some(mt));
    }
    let mut tips = borrow_tips_array(mt.get("common"));
    let specific_key = if mt.get(class_id).is_some() {
        class_id
    } else if class_id.contains("college") {
        "college"
    } else if class_id.contains("2eme-bac") {
        if class_id.contains("sc-math") {
            "2eme-bac-sc-math"
        } else {
            "2eme-bac-sc-ex"
        }
    } else {
        "lycee"
    };
    tips.extend(borrow_tips_array(mt.get(specific_key)));
    tips
}

/// Filières d'orientation empruntées (gère le format par cycle et le tableau direct).
pub fn borrow_orientation_paths<'a>(index_doc: Option<&'a Value>, class_id: &str) -> Vec<OrientationPathRef<'a>> {
    let Some(op) = index_doc.and_then(|d| d.get("orientationPaths")) else {
        return Vec::new();
    };
    let arr_val = if op.is_array() {
        Some(op)
    } else {
        let key = if class_id.contains("college") {
            "college"
        } else if class_id.contains("tronc-commun") {
            "tronc-commun"
        } else {
            "bac"
        };
        op.get(key)
    };
    arr_val
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|p| {
                    let title = p
                        .get("title")
                        .or_else(|| p.get("name"))
                        .and_then(Value::as_str)
                        .map(str::trim)
                        .unwrap_or("");
                    if title.is_empty() {
                        return None;
                    }
                    Some(OrientationPathRef {
                        title,
                        tag: p
                            .get("tag")
                            .or_else(|| p.get("badge"))
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .unwrap_or(""),
                        description: p
                            .get("description")
                            .or_else(|| p.get("desc"))
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .unwrap_or(""),
                        requirements: p
                            .get("requirements")
                            .or_else(|| p.get("req"))
                            .and_then(Value::as_str)
                            .map(str::trim)
                            .unwrap_or(""),
                    })
                })
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn resolves_class_path_and_borrows_single_chapter_lines() {
        let idx = json!({
            "classes": [
                { "id": "2eme-bac-sc-ex", "path": "data/orientation/2eme-bac-sc-ex.json" },
                { "id": "1ere-bac-sc-math", "file": "data/orientation/1ere-bac-sc-math.json" }
            ]
        });
        assert_eq!(orientation_class_path(Some(&idx), "2eme-bac-sc-ex"), "data/orientation/2eme-bac-sc-ex.json");
        assert_eq!(orientation_class_path(Some(&idx), "1ere-bac-sc-math"), "data/orientation/1ere-bac-sc-math.json");
        assert_eq!(orientation_class_path(None, ""), "data/orientation/2eme-bac-sc-math.json");

        let doc = json!({
            "chapters": [
                {
                    "id": 1,
                    "title": "Suites",
                    "contents": ["Limite"],
                    "capacities": ["Calculer"],
                    "recommendations": []
                },
                {
                    "id": 2,
                    "title": "Continuité",
                    "contents": ["TVI"],
                    "capacities": ["Encadrer"],
                    "recommendations": ["Admettre le TVI."]
                }
            ]
        });
        assert_eq!(borrow_chapters(&doc).len(), 2);
        assert_eq!(borrow_chapter_lines(&doc, 2, "recommendations"), vec!["Admettre le TVI."]);
        assert_eq!(borrow_chapter_lines(&doc, 1, "recommendations"), vec!["Limite"]);
        assert_eq!(borrow_chapter_lines(&doc, 2, "capacities"), vec!["Encadrer"]);
    }
}
