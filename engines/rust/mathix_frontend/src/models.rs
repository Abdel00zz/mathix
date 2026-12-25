//! Typed domain models for Mathix JSON manifests and revision sheets.
//!
//! Powered by official `serde` + `serde_json`, progressively replacing ad-hoc
//! untyped `Value` indexing while remaining 100% tolerant of optional or extra
//! fields in existing `public/data/**` JSON documents.

use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;

/// Strips an optional UTF-8 BOM (`\u{feff}`) before deserializing JSON into `T`.
pub fn parse_json_stripped<T: DeserializeOwned>(raw: &str) -> Result<T, serde_json::Error> {
    let clean = raw.strip_prefix('\u{feff}').unwrap_or(raw);
    serde_json::from_str(clean)
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ManifestMeta {
    pub version: String,
    pub last_updated: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClassEntry {
    pub id: String,
    pub title: String,
    pub path: String,
}

impl ClassEntry {
    pub fn is_college(&self) -> bool {
        self.id.contains("college")
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ConcoursEntry {
    pub id: String,
    pub name: String,
    pub manifest_path: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RootManifest {
    pub meta: ManifestMeta,
    pub classes: Vec<ClassEntry>,
    pub concours: Vec<ConcoursEntry>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ResourceRef {
    pub id: String,
    pub path: String,
    pub title: Option<String>,
    pub questions_count: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ChapterEntry {
    pub id: String,
    pub title: String,
    pub pinned: bool,
    pub quiz_count: Option<u32>,
    pub manifest_path: Option<String>,
    pub revisions: Vec<ResourceRef>,
    pub quizzes: Vec<ResourceRef>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClassManifest {
    pub id: String,
    pub title: String,
    pub chapters: Vec<ChapterEntry>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RevisionHeader {
    pub title: Option<String>,
    #[serde(alias = "title_ar")]
    pub title_ar: Option<String>,
    pub subtitle: Option<String>,
    pub category: Option<String>,
    pub context: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum BlockContent {
    Text(String),
    List(Vec<String>),
    Other(Value),
}

impl Default for BlockContent {
    fn default() -> Self {
        Self::Text(String::new())
    }
}

impl BlockContent {
    pub fn to_latex_string(&self) -> String {
        match self {
            BlockContent::Text(s) => s.clone(),
            BlockContent::List(items) => {
                if items.len() > 1 {
                    let body: String = items.iter().map(|p| format!("\\item {p}\n")).collect();
                    format!("\\begin{{itemize}}\n{body}\\end{{itemize}}")
                } else {
                    items.first().cloned().unwrap_or_default()
                }
            }
            BlockContent::Other(_) => String::new(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RevisionBlock {
    #[serde(rename = "type")]
    pub kind: String,
    pub title: Option<String>,
    pub content: BlockContent,
    pub media: Option<Value>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RevisionSection {
    pub title: Option<String>,
    #[serde(alias = "title_ar")]
    pub title_ar: Option<String>,
    pub intro: Option<String>,
    pub blocks: Vec<RevisionBlock>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct LexiconEntry {
    pub term: Option<String>,
    pub fr: Option<String>,
    pub ar: Option<String>,
    pub arabic: Option<String>,
    pub definition: Option<String>,
    pub desc: Option<String>,
    pub variants: Vec<String>,
}

impl LexiconEntry {

}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct RevisionDoc {
    pub header: RevisionHeader,
    pub title: Option<String>,
    pub sections: Vec<RevisionSection>,
    pub lexique: Vec<LexiconEntry>,
    pub glossary: Vec<LexiconEntry>,
}

impl RevisionDoc {
    pub fn raw_title(&self) -> &str {
        self.header
            .title
            .as_deref()
            .or(self.title.as_deref())
            .unwrap_or("Fiche de cours")
    }

}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExerciseSubQuestion {
    pub id: String,
    pub content: Option<String>,
    pub question: Option<String>,
    pub statement: Option<String>,
    pub prompt: Option<String>,
    pub bareme: Option<f64>,
    pub points: Option<f64>,
    pub hint: Option<String>,
    pub correction: Option<String>,
    pub solution: Option<String>,
    pub media: Option<Value>,
}

impl ExerciseSubQuestion {
    pub fn body_text(&self) -> &str {
        self.content
            .as_deref()
            .or(self.question.as_deref())
            .or(self.statement.as_deref())
            .or(self.prompt.as_deref())
            .unwrap_or("")
    }

}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExerciseQuestion {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub title: Option<String>,
    pub content: Option<String>,
    pub question: Option<String>,
    pub statement: Option<String>,
    pub prompt: Option<String>,
    pub bareme: Option<f64>,
    pub points: Option<f64>,
    pub hint: Option<String>,
    pub correction: Option<String>,
    pub solution: Option<String>,
    pub media: Option<Value>,
    pub sub_questions: Vec<ExerciseSubQuestion>,
}

impl ExerciseQuestion {
    pub fn is_part_header(&self) -> bool {
        self.kind.as_deref() == Some("partie")
    }

    pub fn body_text(&self) -> &str {
        self.content
            .as_deref()
            .or(self.question.as_deref())
            .or(self.statement.as_deref())
            .or(self.prompt.as_deref())
            .unwrap_or("")
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExerciseDoc {
    pub id: String,
    pub number: Option<u64>,
    pub title: Option<String>,
    pub topic: Option<String>,
    pub theme: Option<String>,
    pub sub_themes: Vec<String>,
    pub difficulty: Option<String>,
    pub stars: Option<u64>,
    pub points: Option<f64>,
    pub context: Option<String>,
    pub statement: Option<String>,
    pub questions: Vec<ExerciseQuestion>,
}

impl ExerciseDoc {
    pub fn display_topic(&self) -> Option<&str> {
        self.topic
            .as_deref()
            .or(self.title.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
    }

    pub fn question_count(&self) -> usize {
        self.questions
            .iter()
            .filter(|q| !q.is_part_header())
            .map(|q| q.sub_questions.len().max(1))
            .sum()
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ExamDoc {
    pub id: String,
    pub title: String,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub year: Option<u32>,
    pub session: Option<String>,
    pub class_id: Option<String>,
    pub duration: Option<u32>,
    pub coefficient: Option<f64>,
    pub total_points: Option<f64>,
    pub exercises: Vec<ExerciseDoc>,
}

impl ExamDoc {
    pub fn computed_points(&self) -> f64 {
        self.total_points.unwrap_or_else(|| {
            self.exercises
                .iter()
                .filter_map(|ex| ex.points)
                .sum()
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn repo_root() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .find(|p| p.join("public/data/manifest.json").is_file())
            .expect("repo root with public/data/manifest.json")
            .to_path_buf()
    }

    /// Format du manifeste racine, indépendant du catalogue publié :
    /// une classe lycée et une classe collège doivent se lire et se classer.
    #[test]
    fn deserializes_root_manifest_format_with_college_fixture() {
        let raw = r#"{
          "meta": { "version": "2.0.0", "lastUpdated": "2026-12-19" },
          "classes": [
            { "id": "2eme-bac-sc-math", "title": "2ème Bac SM", "path": "data/classes/2eme-bac-sc-math.json" },
            { "id": "3eme-annee-college", "title": "3ème collège", "path": "data/classes/3eme-annee-college.json" }
          ],
          "concours": []
        }"#;
        let manifest: RootManifest = parse_json_stripped(raw).unwrap();
        assert_eq!(manifest.classes.len(), 2);
        assert!(manifest.classes.iter().any(|c| c.id == "2eme-bac-sc-math" && !c.is_college()));
        assert!(manifest.classes.iter().any(|c| c.id == "3eme-annee-college" && c.is_college()));
    }

    /// Catalogue effectivement publié : chaque classe listée doit exister
    /// sur disque et se lire. Les fichiers de classes hors catalogue restent
    /// conservés sans être exigés ici.
    #[test]
    fn deserializes_real_root_and_class_manifests() {
        let root = repo_root();
        let raw = std::fs::read_to_string(root.join("public/data/manifest.json")).unwrap();
        let manifest: RootManifest = parse_json_stripped(&raw).unwrap();
        assert!(!manifest.classes.is_empty());
        assert!(manifest.classes.iter().any(|c| c.id == "2eme-bac-sc-math" && !c.is_college()));
        for entry in &manifest.classes {
            let path = root.join("public").join(&entry.path);
            let class_raw = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("classe publiée {} illisible : {e}", entry.id));
            let class: ClassManifest = parse_json_stripped(&class_raw).unwrap();
            assert_eq!(class.id, entry.id);
        }

        let sm_raw =
            std::fs::read_to_string(root.join("public/data/classes/2eme-bac-sc-math.json")).unwrap();
        let sm: ClassManifest = parse_json_stripped(&sm_raw).unwrap();
        assert_eq!(sm.id, "2eme-bac-sc-math");
        assert!(sm.chapters.len() >= 10);
        // Premier chapitre publié doté d'une fiche : ne dépend pas d'un chapitre précis.
        let suites = sm
            .chapters
            .iter()
            .find(|c| !c.revisions.is_empty())
            .expect("au moins un chapitre avec fiche de révision");

        let rev_raw =
            std::fs::read_to_string(root.join("public").join(&suites.revisions[0].path)).unwrap();
        let rev: RevisionDoc = parse_json_stripped(&rev_raw).unwrap();
        assert!(!rev.raw_title().is_empty());
        assert!(!rev.sections.is_empty());
        assert!(rev.sections.iter().any(|s| !s.blocks.is_empty()));
    }

    #[test]
    fn deserializes_real_exercises_and_national_exams() {
        let root = repo_root();
        // Tous les exercices publiés du chapitre : chacun se lit et pose au moins une question.
        let man: serde_json::Value = parse_json_stripped(
            &std::fs::read_to_string(root.join("public/data/2eme-bac-sc-math/suites-numeriques/manifest.json")).unwrap(),
        )
        .unwrap();
        let paths: Vec<&str> =
            man["exercises"].as_array().unwrap().iter().map(|e| e["path"].as_str().unwrap()).collect();
        assert!(paths.len() >= 11, "11 à 29 problèmes par chapitre");
        for path in &paths {
            let raw = std::fs::read_to_string(root.join("public").join(path)).unwrap();
            let ex: ExerciseDoc = parse_json_stripped(&raw).unwrap();
            assert!(!ex.id.is_empty(), "{path}");
            assert!(ex.display_topic().is_some_and(|t| !t.is_empty()), "{path}");
            assert!(ex.question_count() > 0, "{path}");
        }

        let exam_raw = std::fs::read_to_string(
            root.join("public/data/2eme-bac-sc-math/examen/nat_2023_rattrapage.json"),
        )
        .unwrap();
        let exam: ExamDoc = parse_json_stripped(&exam_raw).unwrap();
        assert_eq!(exam.year, Some(2023));
        assert!(!exam.exercises.is_empty());
        assert!((exam.computed_points() - 20.0).abs() < 0.01);
        assert!(exam.exercises.iter().all(|e| e.question_count() > 0));
    }

    #[test]
    fn block_content_handles_string_and_list_and_bom() {
        let raw = "\u{feff}{\"type\":\"cela_permet_de\",\"content\":[\"Calculer une limite\",\"Conclure\"]}";
        let blk: RevisionBlock = parse_json_stripped(raw).unwrap();
        assert_eq!(blk.kind, "cela_permet_de");
        let tex = blk.content.to_latex_string();
        assert!(tex.contains("\\begin{itemize}"));
        assert!(tex.contains("\\item Calculer une limite"));
    }

    #[test]
    fn maud_templates_auto_escape_xss_payloads() {
        let store = crate::store::Store::new();
        let classes = vec![serde_json::json!({
            "id": "x\" onclick=\"alert(1)",
            "title": "<script>alert('xss')</script>"
        })];
        let html = crate::views::role::render_role_results(&classes, "all", &store);
        assert!(!html.contains("<script>"));
        assert!(html.contains("&lt;script&gt;"));
        assert!(!html.contains("\" onclick=\""));

        let login_html = crate::views::role::render_login_screen(
            "login",
            Some("<img src=x onerror=alert(1)>"),
            false,
            false,
            false,
        );
        assert!(!login_html.contains("<img src=x"));
        assert!(login_html.contains("&lt;img src=x"));
    }
}
