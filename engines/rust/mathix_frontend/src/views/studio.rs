//! Editorial Studio view (strictly compiled only with `--features admin`).
//! Complete Rust/WASM Studio inspired by ProfStudioApp:
//! - Catalog rail with Chapter creation & per-chapter Resource Manager + Batch JSON Import
//! - 26-type Revision editor, 5-type Quiz editor, and nested Exercise editor (add/delete/reorder)
//! - Sticky command bar (search, section jump, 60-step Undo/Redo, 14 LaTeX formatting macros)
//! - Contextual per-block/question Media Editor (multi-upload, gallery picker, anchor/position/size/caption)
//! - Live KaTeX + Media preview, Rust `json_engine::studio` audit/diff/format, Version History & Ctrl+S publish.

use std::collections::{BTreeMap, BTreeSet};
use serde_json::{json, Map, Value};

use crate::actions::{data_action, Action};
use crate::html::{dir_of_path, esc, esc_attr, icon, search_matches};
use crate::math_html::{
    has_media_src, is_drawn, render_inline_title, render_math, resolve_media_src,
    wrap_with_media,
};
use crate::router::build_student_href_for_path;
use crate::store::Store;

/// Target node for the contextual per-block/question Media Editor modal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StudioMediaTarget {
    RevBlock { si: usize, bi: usize },
    QuizQ { qi: usize },
    ExoLead,
    ExoQ { qi: usize },
    ExoSubQ { qi: usize, sqi: usize },
}

/// 26 canonical Revision block types grouped into 4 pedagogical families.
pub const REVISION_PALETTE: &[(&str, &str, &str)] = &[
    ("text", "Paragraphe", "structure"),
    ("intro", "Introduction", "structure"),
    ("summary", "Résumé", "structure"),
    ("definition", "Définition", "cours"),
    ("theorem", "Théorème", "cours"),
    ("proposition", "Proposition", "cours"),
    ("property", "Propriété", "cours"),
    ("lemma", "Lemme", "cours"),
    ("corollary", "Corollaire", "cours"),
    ("consequence", "Conséquence", "cours"),
    ("method", "Méthode", "cours"),
    ("strategy", "Stratégie", "cours"),
    ("technique", "Technique", "cours"),
    ("rappel", "Rappel", "cours"),
    ("cela_permet_de", "Cela permet de", "cours"),
    ("example", "Exemple", "pratique"),
    ("application", "Application", "pratique"),
    ("exploration", "Activité", "pratique"),
    ("problem", "Problème", "pratique"),
    ("proof", "Démonstration", "aide"),
    ("remark", "Remarque", "aide"),
    ("note", "Note", "aide"),
    ("warning", "Attention", "aide"),
    ("intuition", "Intuition", "aide"),
    ("hint", "Indice", "aide"),
    ("solution", "Solution", "aide"),
];

/// 14 LaTeX inline formatting macros matching the mother app's `editable.tsx`.
pub const LATEX_MACROS: &[(&str, &str, &str, &str, &str)] = &[
    ("bold", "Gras", "\\textbf{", "}", "texte"),
    ("italic", "Italique", "\\textit{", "}", "texte"),
    ("underline", "Souligné", "\\underline{", "}", "texte"),
    ("bullet", "Puce", "\\itemsize{", "}", "élément"),
    ("enum", "Numéro", "\\begin{enumerate}\n\\item ", "\n\\end{enumerate}", "question"),
    ("hl", "Surligné", "\\hl{", "}", "point clé"),
    ("cols", "Colonnes", "\\begin{columns}", "\\column Seconde colonne\\end{columns}", "Première colonne"),
    ("image", "Image", "\\image[width=55%,align=center]{", "}", "/api/media?id=..."),
    ("blank", "Trou", "\\blank{", "}", "réponse"),
    ("question", "Question", "\\question{", "}", "énoncé"),
    ("mathqst", "Titre-qst", "\\mathqst{", "}", "Question d'accroche ?"),
    ("objectif", "Objectif", "\\objectif{", "}", "objectif"),
    ("defi", "Défi", "\\defi{", "}", "défi"),
    ("savant", "Savant", "\\savant{", "}", "note historique"),
];

pub const MEDIA_POSITIONS: &[(&str, &str)] = &[
    ("top", "Au-dessus du texte"),
    ("bottom", "En dessous du texte"),
    ("left", "Colonne à gauche"),
    ("right", "Colonne à droite"),
    ("float-left", "Habillage à gauche"),
    ("float-right", "Habillage à droite"),
    ("inline", "En ligne, avant le texte"),
    ("inline-right", "En ligne, après le texte"),
];

pub fn revision_block_meta(raw_type: &str) -> (&'static str, &'static str) {
    let canon = json_engine::studio::canonical_block_type(raw_type);
    for &(t, lbl, grp) in REVISION_PALETTE {
        if t == canon {
            return (lbl, grp);
        }
    }
    ("Bloc", "cours")
}

pub fn empty_revision_block(block_type: &str) -> Value {
    let canon = json_engine::studio::canonical_block_type(block_type);
    if canon == "cela_permet_de" {
        json!({ "type": "cela_permet_de", "content": [""] })
    } else {
        json!({ "type": canon, "content": "" })
    }
}

pub fn empty_quiz_question(qtype: &str, idx: usize) -> Value {
    let id = format!("q{}", idx + 1);
    match qtype {
        "boolean" => json!({
            "id": id,
            "type": "boolean",
            "prompt": "Affirmation à évaluer :",
            "isTrue": true,
            "explanation": ""
        }),
        "input" => json!({
            "id": id,
            "type": "input",
            "prompt": "Calculer la valeur exacte :",
            "answer": "",
            "explanation": ""
        }),
        "order" => json!({
            "id": id,
            "type": "order",
            "prompt": "Classer les étapes dans le bon ordre :",
            "items": [
                { "id": "i1", "text": "Étape 1" },
                { "id": "i2", "text": "Étape 2" }
            ],
            "correctOrder": [0, 1],
            "explanation": ""
        }),
        "error" => json!({
            "id": id,
            "type": "error",
            "prompt": "Repérer la ligne qui contient une erreur :",
            "options": [
                { "id": "a", "text": "Étape 1", "isCorrect": false },
                { "id": "b", "text": "Étape 2 (erronée)", "isCorrect": true }
            ],
            "explanation": ""
        }),
        _ => json!({
            "id": id,
            "type": "mcq",
            "prompt": "Nouvelle question :",
            "options": [
                { "id": "a", "text": "Choix A", "isCorrect": true },
                { "id": "b", "text": "Choix B", "isCorrect": false }
            ],
            "explanation": ""
        }),
    }
}

/// Flattens a `media` JSON field (single object, array, or `{ ..., additionalImages: [...] }`)
/// into a uniform `Vec<Value>` of individual media objects (image or drawn figure) for editing.
pub fn extract_media_list(media: Option<&Value>) -> Vec<Value> {
    let garde = |l: &[Value]| l.iter().filter(|m| m.is_object() && has_media_src(m)).cloned().collect::<Vec<_>>();
    match media {
        Some(Value::String(s)) if !s.trim().is_empty() => vec![json!({ "src": s.trim(), "position": "bottom" })],
        Some(Value::Array(arr)) => garde(arr),
        Some(Value::Object(map)) => match map.get("images").and_then(Value::as_array) {
            Some(imgs) => garde(imgs),
            None => {
                let mut first = map.clone();
                let extra = first.remove("additionalImages");
                let mut out = garde(&[Value::Object(first)]);
                out.extend(garde(extra.as_ref().and_then(Value::as_array).map_or(&[], Vec::as_slice)));
                out
            }
        },
        _ => Vec::new(),
    }
}

/// Packs an edited list of media image objects back into canonical `media` JSON
/// (matching `mediaGallery.ts` and `math_html.rs`).
pub fn pack_media_list(items: &[Value]) -> Option<Value> {
    let clean: Vec<Map<String, Value>> = items
        .iter()
        .filter(|v| has_media_src(v))
        .filter_map(|v| {
            // Ce que l'éditeur ne montre pas (recit, aspect, kind, style…) reste tel que l'auteur l'a écrit.
            let mut m = v.as_object()?.clone();
            m.retain(|k, v| match v {
                Value::Null => false,
                Value::String(s) if k == "code" => {
                    *s = s.trim_end().to_string();
                    !s.is_empty()
                }
                Value::String(s) => {
                    *s = s.trim().to_string();
                    !s.is_empty()
                }
                Value::Number(n) if k == "naturalWidth" || k == "naturalHeight" => n.as_u64().is_some_and(|n| n > 0),
                Value::Bool(b) if k == "autoFit" => *b,
                _ => k != "additionalImages" && k != "images",
            });
            if m.get("anchor").and_then(Value::as_str) != Some("item") || m.get("targetItem").and_then(Value::as_u64).is_none_or(|n| n == 0) {
                m.remove("targetItem");
            }
            Some(m)
        })
        .collect();

    if clean.is_empty() {
        return None;
    }
    let mut first = clean[0].clone();
    if clean.len() > 1 {
        let rest: Vec<Value> = clean[1..].iter().cloned().map(Value::Object).collect();
        first.insert("additionalImages".into(), Value::Array(rest));
    }
    Some(Value::Object(first))
}

#[derive(Clone, Debug)]
pub struct StudioState {
    pub class_id: String,
    pub open_chapters: BTreeSet<String>,
    pub chapter_exercises: BTreeMap<String, Vec<Value>>,
    pub rail_collapsed: bool,
    pub filter_text: String,
    pub current_path: Option<String>,
    pub kind: String,
    pub original_doc: Option<Value>,
    pub draft_doc: Option<Value>,
    pub raw_json: String,
    pub parse_error: Option<String>,
    pub mode: String, // "split" | "fields" | "json" | "render"
    pub dirty: bool,
    // Undo / Redo + internal document search
    pub undo_stack: Vec<Value>,
    pub redo_stack: Vec<Value>,
    pub doc_search: String,
    pub add_block_type: String,
    pub add_quiz_type: String,
    // Contextual per-block / question Media Editor modal
    pub media_target: Option<StudioMediaTarget>,
    pub media_draft: Vec<Value>,
    pub media_pick_gallery: bool,
    pub media_block_type: String,
    pub media_subject: String,
    // Chapter & Resource Manager + Batch JSON Import modal
    pub res_modal_ch_id: Option<String>,
    pub res_modal_tab: String, // "revision" | "quiz" | "exercise"
    pub res_rename_path: Option<String>,
    pub res_rename_draft: String,
    pub import_paste_mode: bool,
    pub import_paste_text: String,
    pub import_entries: Vec<Value>,
    pub import_message: Option<String>,
}

impl Default for StudioState {
    fn default() -> Self {
        Self {
            class_id: "2eme-bac-sc-math".into(),
            open_chapters: BTreeSet::new(),
            chapter_exercises: BTreeMap::new(),
            rail_collapsed: false,
            filter_text: String::new(),
            current_path: None,
            kind: "unknown".into(),
            original_doc: None,
            draft_doc: None,
            raw_json: String::new(),
            parse_error: None,
            mode: "split".into(),
            dirty: false,
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
            doc_search: String::new(),
            add_block_type: "property".into(),
            add_quiz_type: "mcq".into(),
            media_target: None,
            media_draft: Vec::new(),
            media_pick_gallery: false,
            media_block_type: String::new(),
            media_subject: String::new(),
            res_modal_ch_id: None,
            res_modal_tab: "exercise".into(),
            res_rename_path: None,
            res_rename_draft: String::new(),
            import_paste_mode: false,
            import_paste_text: String::new(),
            import_entries: Vec::new(),
            import_message: None,
        }
    }
}

impl StudioState {
    pub fn open_doc(&mut self, path: &str, doc: Value) {
        self.current_path = Some(path.to_string());
        let det = json_engine::studio::op_studio_detect(&doc, path);
        self.kind = det["kind"].as_str().unwrap_or("unknown").to_string();
        self.raw_json = serde_json::to_string_pretty(&doc).unwrap_or_else(|_| doc.to_string());
        self.original_doc = Some(doc.clone());
        self.draft_doc = Some(doc);
        self.parse_error = None;
        self.dirty = false;
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.doc_search.clear();
        self.media_target = None;
        self.media_draft.clear();
    }

    pub fn push_undo(&mut self) {
        if let Some(ref doc) = self.draft_doc {
            if self.undo_stack.last() != Some(doc) {
                self.undo_stack.push(doc.clone());
                if self.undo_stack.len() > 60 {
                    self.undo_stack.remove(0);
                }
            }
            self.redo_stack.clear();
        }
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else { return false };
        if let Some(cur) = self.draft_doc.take() {
            self.redo_stack.push(cur);
        }
        self.raw_json = serde_json::to_string_pretty(&prev).unwrap_or_else(|_| prev.to_string());
        self.draft_doc = Some(prev);
        self.parse_error = None;
        self.recompute_dirty();
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else { return false };
        if let Some(cur) = self.draft_doc.take() {
            self.undo_stack.push(cur);
        }
        self.raw_json = serde_json::to_string_pretty(&next).unwrap_or_else(|_| next.to_string());
        self.draft_doc = Some(next);
        self.parse_error = None;
        self.recompute_dirty();
        true
    }

    pub fn update_raw_json(&mut self, raw: &str) {
        self.raw_json = raw.to_string();
        match serde_json::from_str(raw) {
            Ok(doc) => {
                let path = self.current_path.as_deref().unwrap_or("doc.json");
                let det = json_engine::studio::op_studio_detect(&doc, path);
                self.kind = det["kind"].as_str().unwrap_or("unknown").to_string();
                self.draft_doc = Some(doc);
                self.parse_error = None;
            }
            Err(e) => {
                self.parse_error = Some(e.to_string());
            }
        }
        self.recompute_dirty();
    }

    pub fn recompute_dirty(&mut self) {
        if let (Some(orig), Some(draft)) = (&self.original_doc, &self.draft_doc) {
            let diff = json_engine::studio::op_studio_diff(&json!({ "original": orig }), draft);
            self.dirty = diff["changed"].as_bool().unwrap_or(false);
        } else {
            self.dirty = false;
        }
    }

    pub fn base_dir(&self) -> String {
        self.current_path
            .as_deref()
            .map(dir_of_path)
            .unwrap_or_default()
    }
}

pub fn render_studio(
    classes: &[Value],
    class_doc: Option<&Value>,
    problemes: Option<&Value>,
    st: &StudioState,
    store: &Store,
    root_prefix: &str,
    xp: Option<&crate::views::studio_express::XpStudioCtx>,
) -> String {
    let class_opts: String = classes
        .iter()
        .map(|c| {
            let id = c["id"].as_str().unwrap_or("");
            let t = c["title"].as_str().unwrap_or(id);
            format!(
                r##"<option value="{id_a}"{sel}>{t_e}</option>"##,
                id_a = esc_attr(id),
                sel = if id == st.class_id { " selected" } else { "" },
                t_e = esc(t),
            )
        })
        .collect();

    let chapters = class_doc
        .and_then(|d| d["chapters"].as_array())
        .map(Vec::as_slice)
        .unwrap_or_default();
    let q = st.filter_text.trim();
    let act_open = data_action(Action::StudioOpen);
    let file_btn = |lbl: &str, path: &str, ico: &str| -> String {
        let is_active = st.current_path.as_deref() == Some(path);
        let is_ov = store.get_override(path).is_some();
        let ov_drift = is_ov && store.override_base_drift(path) == Some(true);
        format!(
            r##"<button type="button" class="st-cat-item{act}" {act_open} data-path="{pa}">
              {ic}
              <span class="st-cat-item__lbl">{le}</span>
              {ov}
            </button>"##,
            act = if is_active { " is-active" } else { "" },
            pa = esc_attr(path),
            ic = icon(ico, 12, ""),
            le = esc(lbl),
            ov = if ov_drift {
                r##"<span class="st-ov-dot is-drift" title="Publié · le fichier source a changé depuis la publication"></span>"##
            } else if is_ov {
                r##"<span class="st-ov-dot" title="Publié"></span>"##
            } else {
                ""
            },
        )
    };

    let mut cat_html = String::new();
    for (idx, ch) in chapters.iter().enumerate() {
        let ch_id = ch["id"].as_str().unwrap_or("");
        let ch_title = math_engine::analyze::plain_title(ch["title"].as_str().unwrap_or(ch_id));
        let quizzes = ch["quizzes"].as_array().map(Vec::as_slice).unwrap_or_default();
        let revisions = ch["revisions"].as_array().map(Vec::as_slice).unwrap_or_default();
        let exercises = st.chapter_exercises.get(ch_id).cloned().unwrap_or_default();

        let matches = q.is_empty()
            || search_matches(&ch_title, q)
            || revisions.iter().any(|r| search_matches(r["path"].as_str().unwrap_or(""), q))
            || quizzes.iter().any(|r| search_matches(r["path"].as_str().unwrap_or(""), q));
        if !matches {
            continue;
        }

        let is_open = !q.is_empty() || st.open_chapters.contains(ch_id);
        let files_html = if is_open {
            let mut f = String::new();
            if !revisions.is_empty() {
                f.push_str(r##"<p class="st-cat-sec-lbl">Révision</p>"##);
                for (k, r) in revisions.iter().enumerate() {
                    let p = r["path"].as_str().unwrap_or("");
                    f.push_str(&file_btn(&format!("Révision {}", k + 1), p, "file"));
                }
            }
            if !quizzes.is_empty() {
                f.push_str(r##"<p class="st-cat-sec-lbl">Quiz</p>"##);
                for (k, r) in quizzes.iter().enumerate() {
                    let p = r["path"].as_str().unwrap_or("");
                    f.push_str(&file_btn(&format!("Quiz {}", k + 1), p, "square-root"));
                }
            }
            if !exercises.is_empty() {
                f.push_str(&format!(r##"<p class="st-cat-sec-lbl">Exercices ({})</p>"##, exercises.len()));
                for (k, r) in exercises.iter().enumerate() {
                    let p = r["path"].as_str().unwrap_or("");
                    f.push_str(&file_btn(&format!("Exercice {}", k + 1), p, "calculator"));
                }
            }
            let man_path = format!("data/{}/{ch_id}/manifest.json", st.class_id);
            f.push_str(r##"<p class="st-cat-sec-lbl">Structure</p>"##);
            f.push_str(&file_btn("manifest.json", &man_path, "code"));
            format!(r##"<div class="st-cat-files">{f}</div>"##)
        } else {
            String::new()
        };

        cat_html.push_str(&format!(
            r##"<div class="st-cat-group{op}">
              <div class="st-cat-group__hd">
                <button type="button" class="st-cat-group__toggle" {act_tch} data-ch="{cid_a}" aria-expanded="{is_open}">
                  <span class="st-cat-group__chev">{chev}</span>
                  <span class="st-cat-group__num">{:02}</span>
                  <span class="st-cat-group__title">{ct_e}</span>
                </button>
                <button type="button" class="st-cat-group__edit" {act_rm} data-ch="{cid_a}" title="Gérer / importer des ressources (JSON)" aria-label="Gérer les ressources de {ct_a}">{ico_ed}</button>
              </div>
              {files_html}
            </div>"##,
            idx + 1,
            act_tch = data_action(Action::StudioToggleCh),
            act_rm = data_action(Action::StudioOpenResManager),
            op = if is_open { " is-open" } else { "" },
            cid_a = esc_attr(ch_id),
            chev = icon("chevron-right", 13, ""),
            ct_e = esc(&ch_title),
            ct_a = esc_attr(&ch_title),
            ico_ed = icon("edit", 13, ""),
        ));
    }

    if let Some(index) = problemes {
        let list = index["problemes"].as_array().map(Vec::as_slice).unwrap_or_default();
        let titre = |p: &Value| math_engine::analyze::plain_title(p["title"].as_str().unwrap_or(""));
        let vus: Vec<&Value> = list.iter().filter(|p| q.is_empty() || search_matches(&titre(p), q)).collect();
        if q.is_empty() || !vus.is_empty() {
            let is_open = !q.is_empty() || st.open_chapters.contains("problemes");
            let fichiers = if is_open {
                let mut f = file_btn("Ordre, thèmes, difficulté", &json_engine::routing::index_des_problemes(&st.class_id), "list");
                vus.iter().for_each(|p| f.push_str(&file_btn(&titre(p), p["path"].as_str().unwrap_or(""), "compass")));
                format!(r##"<div class="st-cat-files">{f}</div>"##)
            } else {
                String::new()
            };
            cat_html.push_str(&format!(
                r##"<div class="st-cat-group{op}"><div class="st-cat-group__hd">
                  <button type="button" class="st-cat-group__toggle" {act} data-ch="problemes" aria-expanded="{is_open}"><span class="st-cat-group__chev">{chev}</span><span class="st-cat-group__title">Problèmes</span></button>
                  <button type="button" class="st-cat-group__edit" {neuf} title="Nouveau problème" aria-label="Nouveau problème">{plus}</button>
                </div>{fichiers}</div>"##,
                op = if is_open { " is-open" } else { "" },
                act = data_action(Action::StudioToggleCh),
                chev = icon("chevron-right", 13, ""),
                neuf = data_action(Action::StudioNewProbModal),
                plus = icon("plus", 13, ""),
            ));
        }
    }

    let has_doc = st.draft_doc.is_some();
    let audit = st.draft_doc.as_ref().and_then(|d| {
        st.current_path.as_deref().map(|p| json_engine::studio::op_studio_audit(d, p))
    });
    let schema_errs = audit.as_ref().and_then(|a| a["schemaErrors"].as_array()).map(|a| a.len()).unwrap_or(0);
    let latex_errs = audit.as_ref().and_then(|a| a["latexIssues"].as_array()).map(|a| a.len()).unwrap_or(0);
    let total_errs = schema_errs + latex_errs;
    let has_err = st.parse_error.is_some() || total_errs > 0;

    let status_cls = if has_err { "is-err" } else if st.dirty { "is-dirty" } else { "is-sync" };

    let diag_html = if let Some(ref aud) = audit {
        let m = &aud["metrics"];
        let mut issue_items = String::new();
        if let Some(ref pe) = st.parse_error {
            issue_items.push_str(&format!(r##"<li>JSON : {}</li>"##, esc(pe)));
        }
        let mut shown = 0usize;
        if let Some(arr) = aud["schemaErrors"].as_array() {
            for e in arr {
                if shown >= 5 { break; }
                let msg = e["message"].as_str().or_else(|| e.as_str()).unwrap_or("Erreur de schéma");
                issue_items.push_str(&format!(r##"<li>Schéma : {}</li>"##, esc(msg)));
                shown += 1;
            }
        }
        if let Some(arr) = aud["latexIssues"].as_array() {
            for e in arr {
                if shown >= 5 { break; }
                let msg = e["message"].as_str().or_else(|| e.as_str()).unwrap_or("Anomalie LaTeX");
                issue_items.push_str(&format!(r##"<li>LaTeX : {}</li>"##, esc(msg)));
                shown += 1;
            }
        }
        let details_ul = if !issue_items.is_empty() {
            format!(r##"<ul class="st-diag-list" style="margin:6px 0 0;padding-left:18px;font-size:12px;flex-basis:100%">{issue_items}</ul>"##)
        } else {
            String::new()
        };
        format!(
            r##"<div class="st-diag {cls}" style="flex-wrap:wrap">
              <span class="st-diag__pill">{pill}</span>
              <span>Type : <strong>{k}</strong></span>
              <span>Formules : <strong>{f}</strong></span>
              <span>Blancs : <strong>{b}</strong></span>
              <span>Tableaux : <strong>{t}</strong></span>
              {details_ul}
            </div>"##,
            cls = if has_err { "is-err" } else { "is-ok" },
            pill = if st.parse_error.is_some() {
                "JSON invalide".into()
            } else if total_errs > 0 {
                format!("{total_errs} erreur(s)")
            } else {
                "Valide".into()
            },
            k = esc(&st.kind),
            f = m["formulas"].as_u64().unwrap_or(0),
            b = m["blanks"].as_u64().unwrap_or(0),
            t = m["tables"].as_u64().unwrap_or(0),
        )
    } else {
        String::new()
    };

    let active_class_title = classes
        .iter()
        .find(|c| c["id"].as_str() == Some(st.class_id.as_str()))
        .and_then(|c| c["title"].as_str())
        .unwrap_or(&st.class_id);
    let ch_count = chapters.len();
    let first_ch_action = chapters
        .first()
        .and_then(|c| c["id"].as_str())
        .map(|first_id| {
            let first_title = math_engine::analyze::plain_title(
                chapters[0]["title"].as_str().unwrap_or(first_id),
            );
            format!(
                r##"<button type="button" class="st-welcome__action" {act_rm} data-ch="{fid}">
                  <span class="st-welcome__action-ico">{ico_ed}</span>
                  <span class="st-welcome__action-txt">
                    <strong>Gérer &amp; importer dans « {ft} »</strong>
                    <span>Créer des fiches, quiz, exercices ou importer un lot JSON</span>
                  </span>
                  <span class="st-welcome__action-chev">{ico_ch}</span>
                </button>"##,
                act_rm = data_action(Action::StudioOpenResManager),
                fid = esc_attr(first_id),
                ft = esc(&first_title),
                ico_ed = icon("upload", 15, ""),
                ico_ch = icon("chevron-right", 14, ""),
            )
        })
        .unwrap_or_default();

    let base_dir = st.base_dir();
    // Clé de défilement : l'hôte rend sa position à chaque panneau quand la page est
    // reconstruite sur place (changement de type, ajout, déplacement de bloc, annuler…).
    // Elle inclut le fichier ouvert : en ouvrir un autre repart bien du haut.
    let sk = esc_attr(st.current_path.as_deref().unwrap_or(""));
    let workspace_html = if let Some(ref doc) = st.draft_doc {
        let mut panes = String::new();
        if st.mode == "fields" || st.mode == "split" {
            panes.push_str(&format!(
                r##"<div class="st-pane st-pane--edit" data-scroll-key="edit:{sk}">{}</div>"##,
                match xp {
                    Some(ctx) if st.kind == "express" => crate::views::studio_express::render_express_fields(doc, st, ctx, root_prefix),
                    _ if st.kind == "problemes" => crate::views::studio_problemes::render_problemes_fields(doc, st),
                    _ => render_fields_editor(doc, st, &base_dir, root_prefix),
                }
            ));
        }
        if st.mode == "json" {
            let err_h = match &st.parse_error {
                Some(e) => format!(r##"<div class="st-json-err">Erreur JSON : {}</div>"##, esc(e)),
                None => String::new(),
            };
            panes.push_str(&format!(
                r##"<div class="st-pane st-pane--json" data-scroll-key="json:{sk}">{err_h}<textarea class="st-json-ta" id="st-json-ta" data-scroll-key="json-ta:{sk}" {act} spellcheck="false">{}</textarea></div>"##,
                esc(&st.raw_json),
                act = data_action(Action::StudioJsonInput),
            ));
        }
        if st.mode == "render" || st.mode == "split" {
            panes.push_str(&format!(
                r##"<div class="st-pane st-pane--preview" data-scroll-key="preview:{sk}"><div class="st-pane__hd"><span>Aperçu élève</span><small>mis à jour en direct</small></div><div class="st-preview" id="st-live-preview">{}</div></div>"##,
                match xp {
                    Some(ctx) if st.kind == "express" => crate::views::studio_express::render_express_preview(
                        doc,
                        st.current_path.as_deref().unwrap_or(""),
                        ctx,
                        root_prefix,
                    ),
                    _ if st.kind == "problemes" => crate::views::studio_problemes::render_problemes_preview(doc, &st.class_id, store),
                    _ => render_live_preview_ext(doc, &st.kind, &base_dir, root_prefix),
                }
            ));
        }
        format!(r##"<div class="st-workspace is-{}">{panes}</div>"##, esc_attr(&st.mode))
    } else {
        format!(
            r##"<div class="st-workspace">
              <div class="st-welcome">
                <div class="st-welcome__head">
                  <div class="st-welcome__ico">{ico_ed_lg}</div>
                  <div>
                    <h2 class="st-welcome__title">Studio éditorial Mathix</h2>
                    <p class="st-welcome__sub">{cls_e} · {ch_count} chapitre(s). Ouvrez un fichier à gauche ou lancez une action rapide ci-dessous.</p>
                  </div>
                </div>
                <div class="st-welcome__list">
                  <button type="button" class="st-welcome__action" {act_nc}>
                    <span class="st-welcome__action-ico">{ico_p_lg}</span>
                    <span class="st-welcome__action-txt">
                      <strong>Nouveau chapitre</strong>
                      <span>Ajouter un chapitre et son manifeste dans {cls_e}</span>
                    </span>
                    <span class="st-welcome__action-chev">{ico_ch}</span>
                  </button>
                  {first_ch_action}
                  <button type="button" class="st-welcome__action" {act_mm}>
                    <span class="st-welcome__action-ico">{ico_img}</span>
                    <span class="st-welcome__action-txt">
                      <strong>Médiathèque cloud</strong>
                      <span>Parcourir ou téléverser les figures et schémas mathématiques</span>
                    </span>
                    <span class="st-welcome__action-chev">{ico_ch}</span>
                  </button>
                </div>
                <div class="st-welcome__keys">
                  <span><kbd>Ctrl</kbd><kbd>S</kbd> Publier</span>
                  <span><kbd>Ctrl</kbd><kbd>B</kbd> Replier la navigation</span>
                </div>
              </div>
            </div>"##,
            ico_ed_lg = icon("edit", 20, ""),
            ico_p_lg = icon("plus", 15, ""),
            ico_img = icon("image", 15, ""),
            ico_ch = icon("chevron-right", 14, ""),
            cls_e = esc(active_class_title),
            act_nc = data_action(Action::StudioNewChapterModal),
            act_mm = data_action(Action::StudioMediaModal),
        )
    };

    // Fil d'Ariane façon Overleaf : chapitre › fichier (chemin complet en infobulle).
    let (crumb_ch, crumb_file) = match st.current_path.as_deref() {
        Some(p) => {
            let mut ch_lbl = String::new();
            let mut file_lbl = p.rsplit('/').next().unwrap_or(p).to_string();
            for ch in chapters {
                let ch_id = ch["id"].as_str().unwrap_or("");
                if ch_id.is_empty() || !p.contains(&format!("/{ch_id}/")) {
                    continue;
                }
                ch_lbl = math_engine::analyze::plain_title(ch["title"].as_str().unwrap_or(ch_id));
                let find = |arr: Option<&Vec<Value>>, lbl: &str| {
                    arr.and_then(|a| a.iter().position(|r| r["path"].as_str() == Some(p)))
                        .map(|k| format!("{lbl} {}", k + 1))
                };
                let exs = st.chapter_exercises.get(ch_id).cloned().unwrap_or_default();
                if let Some(l) = find(ch["revisions"].as_array(), "Révision")
                    .or_else(|| find(ch["quizzes"].as_array(), "Quiz"))
                    .or_else(|| find(Some(&exs), "Exercice"))
                {
                    file_lbl = l;
                }
                break;
            }
            if p.contains("/problemes/") {
                ch_lbl = "Problèmes".into();
                file_lbl = st.draft_doc.as_ref().and_then(|d| d["header"]["title"].as_str()).map_or_else(|| "Ordre, thèmes, difficulté".into(), math_engine::analyze::plain_title);
            }
            (ch_lbl, file_lbl)
        }
        None => (String::new(), String::new()),
    };
    let path_label = match &st.current_path {
        Some(p) => format!(
            r##"<span class="st-crumb" title="{pa}">{ch}<strong>{f}</strong></span>"##,
            pa = esc_attr(p),
            ch = if crumb_ch.is_empty() {
                String::new()
            } else {
                format!(r##"<span class="st-crumb__ch">{}</span><span class="st-crumb__sep" aria-hidden="true">/</span>"##, esc(&crumb_ch))
            },
            f = esc(&crumb_file),
        ),
        None => r##"<span class="st-crumb st-crumb--empty">Aucun fichier ouvert</span>"##.into(),
    };

    let student_href = st.current_path.as_deref().and_then(|p| build_student_href_for_path(p, "../"));

    // Conflit dossier ↔ Studio : le fichier source a été modifié (dans le dossier, puis déployé)
    // après la publication active. La publication reste servie aux élèves tant qu'elle existe.
    let drift_html = match st.current_path.as_deref().map(|p| (p, store.override_source_state(p))) {
        Some((_, Some(crate::store::OverrideSource::Drifted))) => r##"<div class="st-drift" role="alert"><strong>Conflit avec le fichier source.</strong> Ce fichier a été modifié dans le dossier depuis la publication active, et les élèves voient toujours la publication. Comparez avec la version déployée, puis republiez ou retirez la publication (onglet Contenu).</div>"##.to_string(),
        Some((_, Some(crate::store::OverrideSource::Merged))) => r##"<div class="st-drift is-merged" role="status">Le fichier source déployé contient déjà cette publication : elle peut être retirée sans changement visible.</div>"##.to_string(),
        _ => String::new(),
    };

    let dis = if has_doc { "" } else { " disabled" };
    let print_dis = if has_doc && st.kind == "exercise" { "" } else { " disabled" };
    let hist_count = st
        .current_path
        .as_deref()
        .and_then(|p| store.history.get(p).and_then(Value::as_array))
        .map(|a| a.len())
        .unwrap_or(0);

    // Plan du document (sections de la fiche) : navigation permanente dans le catalogue.
    let outline_html = match (st.kind.as_str(), st.draft_doc.as_ref()) {
        ("revision" | "express", Some(doc)) => {
            let secs = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
            let (ar_done, ar_total) = revision_ar_coverage(doc);
            let mut ltr_idx = 0usize;
            let items: String = secs
                .iter()
                .enumerate()
                .map(|(si, s)| {
                    let raw = s["title"].as_str().unwrap_or("");
                    let has_t = !raw.trim().is_empty();
                    let has_ar = section_title_ar(s).is_some();
                    let t = math_engine::analyze::plain_title(raw);
                    let n = s["blocks"].as_array().map(|a| a.len()).unwrap_or(0);
                    let ltr_lbl = if has_t {
                        let c = (b'A' + (ltr_idx % 26) as u8) as char;
                        ltr_idx += 1;
                        c.to_string()
                    } else {
                        "·".to_string()
                    };
                    let ar_badge = if has_t {
                        if has_ar {
                            r##"<span class="st-outline__ar is-ok" title="Traduction arabe présente">ع</span>"##
                        } else {
                            r##"<span class="st-outline__ar is-miss" title="Traduction arabe manquante">ع</span>"##
                        }
                    } else {
                        ""
                    };
                    format!(
                        r##"<button type="button" class="st-outline__item" {act} data-si="{si}" title="{ta}"><span class="st-outline__ltr">{ltr_lbl}</span><span class="st-outline__t">{te}</span>{ar_badge}<span class="st-outline__n">{n}</span></button>"##,
                        act = data_action(Action::StudioJumpSec),
                        ta = esc_attr(&t),
                        te = if !has_t {
                            "<em>Introduction</em>".to_string()
                        } else {
                            crate::math_html::render_inline_title(raw)
                        },
                    )
                })
                .collect();
            let ar_hd = if ar_total > 0 {
                let cls = if ar_done == ar_total {
                    " is-done"
                } else if ar_done > 0 {
                    " is-part"
                } else {
                    ""
                };
                format!(r##"<span class="st-ar-cov{cls}">AR {ar_done}/{ar_total}</span>"##)
            } else {
                String::new()
            };
            format!(
                r##"<div class="st-outline" aria-label="Plan du document"><p class="st-outline__hd">Plan du document <span>{ar_hd} {}</span></p><div class="st-outline__list" data-scroll-key="outline">{items}</div></div>"##,
                secs.len()
            )
        }
        _ => String::new(),
    };

    let (status_long, status_title) = if has_err {
        ("Erreur", "Corrigez les erreurs signalées en bas avant de publier")
    } else if st.dirty {
        ("Non publié", "Modifications locales non publiées")
    } else {
        ("À jour", "Aucune modification en attente")
    };
    let menu_item = |act: Action, ico: &str, label: &str, hint: &str, disabled: &str, extra_cls: &str| {
        format!(
            r##"<button type="button" class="st-menu__item{extra_cls}" {a}{disabled}>{i}<span>{label}</span><kbd>{hint}</kbd></button>"##,
            a = data_action(act),
            i = icon(ico, 14, ""),
        )
    };
    let more_menu = format!(
        r##"<details class="st-more">
          <summary class="ib" title="Plus d’actions" aria-label="Plus d’actions">{ico_more}</summary>
          <div class="st-menu" role="menu">
            {m_med}{m_pr}
            <hr />
            {m_fm}{m_dl}
            <hr />
            {m_rv}
          </div>
        </details>"##,
        ico_more = icon("more-vertical", 16, ""),
        m_med = menu_item(Action::StudioMediaModal, "image", "Médiathèque", "", "", ""),
        m_pr = menu_item(Action::StudioPrint, "print", "Atelier d’impression A4", "", print_dis, ""),
        m_fm = menu_item(Action::StudioFormat, "sparkles", "Formater et normaliser", "", dis, ""),
        m_dl = menu_item(Action::StudioDownload, "download", "Télécharger le .json", "", dis, ""),
        m_rv = menu_item(Action::StudioRevert, "refresh", "Abandonner les modifications", "", if has_doc && st.dirty { "" } else { " disabled" }, " is-danger"),
    );

    format!(
        r##"<div class="studio-shell{col_cls}{doc_cls}" id="studio-shell">
          <aside class="st-rail" aria-label="Catalogue des contenus">
            <div class="st-rail__top">
              <div class="st-rail__brand-row">
                <span class="st-rail__title-wrap">
                  <p class="st-rail__kicker">Chapitres</p>
                  <span class="st-rail__count">{ch_count}</span>
                </span>
                <button type="button" class="st-rail__add" {act_nc} title="Créer un nouveau chapitre">{ico_plus} Nouveau</button>
              </div>
              <select id="st-class-sel" {act_cls} aria-label="Choisir une classe">{class_opts}</select>
              <div class="st-rail__search">
                {ico_search}
                <input id="st-cat-filter" type="search" {act_flt} value="{f_val}" placeholder="Filtrer…" aria-label="Filtrer le catalogue" />
              </div>
            </div>
            <div class="st-rail__list" data-scroll-key="rail">{cat_html}</div>
            {outline_html}
          </aside>

          <section class="st-main">
            <header class="st-bar">
              <div class="st-bar__left">
                <button class="ib" type="button" {act_tr} title="Afficher / masquer le catalogue (Ctrl+B)" aria-label="Afficher / masquer le catalogue">{ico_rail}</button>
                {path_label}
                <span class="st-status-pill {status_cls}" role="status" title="{status_title}"><i class="st-status-dot"></i><span>{status_long}</span></span>
              </div>
              <div class="st-modes" role="tablist" aria-label="Disposition">
                <button type="button" {act_md} data-m="fields" aria-selected="{m_f}" title="Éditeur seul">Éditeur</button>
                <button type="button" {act_md} data-m="split" aria-selected="{m_s}" title="Éditeur et aperçu côte à côte">Côte à côte</button>
                <button type="button" {act_md} data-m="render" aria-selected="{m_r}" title="Aperçu seul">Aperçu</button>
                <button type="button" {act_md} data-m="json" aria-selected="{m_j}" title="Source JSON">JSON</button>
              </div>
              <div class="st-actions">
                {st_btn}
                <button class="ib" type="button" {act_hs} title="Historique des versions ({hist_count})" aria-label="Historique des versions"{dis}>{ico_hist}</button>
                {more_menu}
                <button class="btn primary sm st-publish{pub_dirty}" type="button" {act_pb} title="Publier pour les élèves (Ctrl+S)"{pub_dis}>Publier</button>
              </div>
            </header>
            {drift_html}
            {workspace_html}
            {diag_html}
          </section>
        </div>"##,
        act_nc = data_action(Action::StudioNewChapterModal),
        act_cls = data_action(Action::StudioClass),
        act_flt = data_action(Action::StudioFilter),
        act_tr = data_action(Action::StudioToggleRail),
        act_md = data_action(Action::StudioMode),
        act_hs = data_action(Action::StudioHistoryModal),
        act_pb = data_action(Action::StudioPublish),
        col_cls = if st.rail_collapsed { " is-rail-collapsed" } else { "" },
        doc_cls = if has_doc { " has-doc" } else { "" },
        f_val = esc_attr(&st.filter_text),
        ico_plus = icon("plus", 12, ""),
        ico_search = icon("search", 13, ""),
        ico_rail = icon(if st.rail_collapsed { "panel-left-open" } else { "panel-left-close" }, 16, ""),
        ico_hist = icon("clock", 15, ""),
        st_btn = student_href
            .map(|h| format!(r##"<a class="ib" title="Ouvrir côté élève" aria-label="Ouvrir côté élève" href="{h}">{}</a>"##, icon("eye", 15, "")))
            .unwrap_or_default(),
        m_f = st.mode == "fields",
        m_s = st.mode == "split",
        m_j = st.mode == "json",
        m_r = st.mode == "render",
        pub_dirty = if st.dirty && !has_err { " is-dirty" } else { "" },
        pub_dis = if !has_doc || st.parse_error.is_some() { " disabled" } else { "" },
    )
}

fn render_latex_toolbar() -> String {
    let act_ltx = data_action(Action::StudioLatexFmt);
    let btns: String = LATEX_MACROS
        .iter()
        .map(|&(id, label, _, _, _)| {
            format!(
                r##"<button type="button" class="st-ltx-btn" {act_ltx} data-fmt="{id}" title="Appliquer « {label} » sur la sélection">{label}</button>"##
            )
        })
        .collect();
    format!(r##"<div class="st-latex-bar" role="toolbar" aria-label="Formatage LaTeX"><span class="st-latex-bar__lbl">LaTeX</span>{btns}</div>"##)
}

pub(crate) fn render_command_bar(st: &StudioState, section_pills: &str, count_label: &str) -> String {
    let undo_dis = if st.undo_stack.is_empty() { " disabled" } else { "" };
    let redo_dis = if st.redo_stack.is_empty() { " disabled" } else { "" };
    let ltx = render_latex_toolbar();
    format!(
        r##"<div class="st-cmdbar">
          <div class="st-cmdbar__row">
            <input type="search" class="st-cmdbar__search" {act_ds} value="{sq}" placeholder="Rechercher dans ce document…" aria-label="Rechercher dans le document" />
            {sec_h}
            <span class="st-cmdbar__cnt">{cnt}</span>
            <div class="st-pos-pill" role="group" aria-label="Annuler / Rétablir">
              <button type="button" class="ib" {act_un} title="Annuler (Ctrl+Z)" aria-label="Annuler"{undo_dis}>{ico_u}</button>
              <button type="button" class="ib" {act_rd} title="Rétablir (Ctrl+Shift+Z)" aria-label="Rétablir"{redo_dis}>{ico_r}</button>
            </div>
          </div>
          {ltx}
        </div>"##,
        act_ds = data_action(Action::StudioDocSearch),
        act_un = data_action(Action::StudioUndo),
        act_rd = data_action(Action::StudioRedo),
        sq = esc_attr(&st.doc_search),
        sec_h = if section_pills.is_empty() {
            String::new()
        } else {
            format!(r##"<div class="st-cmdbar__secs">{section_pills}</div>"##)
        },
        cnt = esc(count_label),
        ico_u = icon("chevron-left", 14, ""),
        ico_r = icon("chevron-right", 14, ""),
    )
}

fn render_media_btn(count: usize, attrs: &str, label_prefix: &str) -> String {
    let cls = if count > 0 { "st-media-btn is-has" } else { "st-media-btn" };
    let txt = if count > 0 {
        format!("{label_prefix} ({count})")
    } else {
        label_prefix.to_string()
    };
    format!(
        r##"<button type="button" class="{cls}" {act} {attrs} title="Gérer les images et les figures">{ico}<span>{txt}</span></button>"##,
        act = data_action(Action::StudioOpenMediaEditor),
        ico = icon("image", 13, ""),
    )
}

/// La figure elle-même, réduite, à la place d'une image : le même dessin que chez l'élève.
fn figure_mini(item: &Value, base_dir: &str, root_prefix: &str) -> String {
    let m = json!({ "src": item["src"], "code": item["code"], "kind": item["kind"], "aspect": item["aspect"], "alt": item["alt"] });
    format!(r##"<span class="st-mini" inert>{}</span>"##, wrap_with_media(&m, "", "default", "default", base_dir, root_prefix))
}

fn render_media_thumbs(media: Option<&Value>, base_dir: &str, root_prefix: &str) -> String {
    let list = extract_media_list(media);
    if list.is_empty() {
        return String::new();
    }
    let chips: String = list
        .iter()
        .map(|m| {
            let vue = if is_drawn(m) {
                figure_mini(m, base_dir, root_prefix)
            } else {
                format!(r##"<img src="{}" alt="" loading="lazy" />"##, esc_attr(&resolve_media_src(m["src"].as_str().unwrap_or(""), base_dir, root_prefix)))
            };
            let pos = m["position"].as_str().unwrap_or("top");
            let anc = m["anchor"].as_str().unwrap_or("");
            let tag = if anc.is_empty() { pos.to_string() } else { format!("{anc} · {pos}") };
            format!(
                r##"<div class="st-mthumb">{vue}<span>{tag_e}</span></div>"##,
                tag_e = esc(&tag),
            )
        })
        .collect();
    format!(r##"<div class="st-mthumbs">{chips}</div>"##)
}

fn render_block_type_select(current_type: &str, attrs: &str) -> String {
    let canon = json_engine::studio::canonical_block_type(current_type);
    let mut opts = String::new();
    for &(grp, grp_lbl) in &[
        ("structure", "Structure"),
        ("cours", "Cours"),
        ("pratique", "Pratique"),
        ("aide", "Aide"),
    ] {
        opts.push_str(&format!(r##"<optgroup label="{grp_lbl}">"##));
        for &(t, lbl, g) in REVISION_PALETTE {
            if g != grp {
                continue;
            }
            let sel = if t == canon { " selected" } else { "" };
            opts.push_str(&format!(r##"<option value="{t}"{sel}>{lbl}</option>"##));
        }
        opts.push_str("</optgroup>");
    }
    format!(r##"<select class="st-blk__type" {attrs} aria-label="Type du bloc">{opts}</select>"##)
}

fn render_fields_editor(doc: &Value, st: &StudioState, base_dir: &str, root_prefix: &str) -> String {
    let kind = st.kind.as_str();
    let sq = st.doc_search.trim();

    if kind == "revision" {
        let title = doc["header"]["title"].as_str().unwrap_or("");
        let title_ar = doc["header"]["titleAr"]
            .as_str()
            .or_else(|| doc["header"]["title_ar"].as_str())
            .unwrap_or("");
        let subtitle = doc["header"]["subtitle"].as_str().unwrap_or("");
        let context = doc["header"]["context"].as_str().unwrap_or("");
        let sections = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
        let (ar_done, ar_total) = revision_ar_coverage(doc);
        let total_blocks: usize = sections
            .iter()
            .map(|s| s["blocks"].as_array().map(|a| a.len()).unwrap_or(0))
            .sum();

        let cmdbar = render_command_bar(
            st,
            "",
            &format!("{} sect. · {} blocs · AR {ar_done}/{ar_total}", sections.len(), total_blocks),
        );

        let mut sec_html = String::new();
        let mut ltr_idx = 0usize;
        for (si, s) in sections.iter().enumerate() {
            let stitle = s["title"].as_str().unwrap_or("");
            let stitle_ar = section_title_ar(s).unwrap_or("");
            let has_title = !stitle.trim().is_empty();
            let blocks = s["blocks"].as_array().map(Vec::as_slice).unwrap_or_default();
            let ltr_badge = if has_title {
                let c = (b'A' + (ltr_idx % 26) as u8) as char;
                ltr_idx += 1;
                format!("{c}.")
            } else {
                "Intro".to_string()
            };
            let ltr_cls = if has_title { "st-sec__ltr" } else { "st-sec__ltr is-intro" };
            let mut b_html = String::new();
            let mut matched_in_sec = 0usize;
            for (bi, b) in blocks.iter().enumerate() {
                let bt = b["type"].as_str().unwrap_or("text");
                let btitle = b["title"].as_str().unwrap_or("");
                let content = match &b["content"] {
                    Value::String(x) => x.clone(),
                    Value::Array(arr) => arr.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>().join("\n"),
                    _ => String::new(),
                };
                let (bt_lbl, grp) = revision_block_meta(bt);
                if !sq.is_empty()
                    && !search_matches(bt_lbl, sq)
                    && !search_matches(btitle, sq)
                    && !search_matches(&content, sq)
                    && !search_matches(stitle, sq)
                    && !search_matches(stitle_ar, sq)
                {
                    continue;
                }
                matched_in_sec += 1;
                let grp_cls = match grp {
                    "pratique" => " is-pratique",
                    "aide" => " is-aide",
                    _ => "",
                };
                let m_cnt = extract_media_list(b.get("media")).len();
                let m_btn = render_media_btn(
                    m_cnt,
                    &format!(r#"data-kind="rev-block" data-si="{si}" data-bi="{bi}""#),
                    "Images",
                );
                let m_thumbs = render_media_thumbs(b.get("media"), base_dir, root_prefix);
                let type_sel = render_block_type_select(
                    bt,
                    &format!(r#"{} data-si="{si}" data-bi="{bi}""#, data_action(Action::StudioRevBlkType)),
                );
                let up_dis = if bi == 0 { " disabled" } else { "" };
                let dn_dis = if bi + 1 >= blocks.len() { " disabled" } else { "" };
                let purpose_foot = if json_engine::studio::canonical_block_type(bt) == "cela_permet_de" {
                    format!(
                        r##"<div class="st-blk__hint">Une compétence par ligne · <button type="button" class="st-inline-link" {act} data-si="{si}" data-bi="{bi}">+ Ajouter une compétence</button></div>"##,
                        act = data_action(Action::StudioRevBlkAddItem),
                    )
                } else {
                    String::new()
                };
                b_html.push_str(&format!(
                    r##"<div class="st-blk" data-sync="b-{si}-{bi}">
                      <div class="st-blk__hd">
                        <span class="st-blk__group-pill{grp_cls}">{type_sel}<span class="st-blk__num">#{bnum}</span></span>
                        <input class="st-blk__title" type="text" {act_btl} data-si="{si}" data-bi="{bi}" value="{btl_a}" placeholder="Titre du bloc (optionnel)…" />
                        <div class="st-row-acts">
                          <div class="st-pos-pill">
                            <button type="button" class="ib" {act_bmv} data-si="{si}" data-bi="{bi}" data-dir="-1" title="Monter le bloc"{up_dis}>{ico_u}</button>
                            <button type="button" class="ib" {act_bmv} data-si="{si}" data-bi="{bi}" data-dir="1" title="Descendre le bloc"{dn_dis}>{ico_d}</button>
                          </div>
                          <button type="button" class="ib" {act_bin} data-si="{si}" data-bi="{bi}" title="Insérer un bloc juste après">{ico_p}</button>
                          {m_btn}
                          <button type="button" class="ib st-ib-danger" {act_bdl} data-si="{si}" data-bi="{bi}" title="Supprimer ce bloc">{ico_del}</button>
                        </div>
                      </div>
                      <textarea class="st-json-ta" style="min-height:88px" rows="4" {act_bcn} data-si="{si}" data-bi="{bi}" placeholder="Contenu LaTeX / texte du bloc…">{c_e}</textarea>
                      {purpose_foot}
                      {m_thumbs}
                    </div>"##,
                    act_btl = data_action(Action::StudioRevBlkTitle),
                    act_bmv = data_action(Action::StudioRevBlkMove),
                    act_bin = data_action(Action::StudioRevBlkInsert),
                    act_bdl = data_action(Action::StudioRevBlkDel),
                    act_bcn = data_action(Action::StudioRevBlkContent),
                    bnum = bi + 1,
                    btl_a = esc_attr(btitle),
                    c_e = esc(&content),
                    ico_u = icon("chevron-up", 13, ""),
                    ico_d = icon("chevron-down", 13, ""),
                    ico_p = icon("plus", 13, ""),
                    ico_del = icon("trash", 13, ""),
                ));
            }
            if !sq.is_empty() && matched_in_sec == 0 {
                continue;
            }
            let su_dis = if si == 0 { " disabled" } else { "" };
            let sd_dis = if si + 1 >= sections.len() { " disabled" } else { "" };
            let sdel_dis = if sections.len() <= 1 { " disabled" } else { "" };
            let add_sel = render_block_type_select(
                &st.add_block_type,
                &data_action(Action::StudioAddBlkTypePick),
            );
            let ar_row = if has_title {
                let ar_ok = if !stitle_ar.is_empty() { " is-ok" } else { "" };
                let math_hint = if stitle.contains('$') && !stitle_ar.contains('$') {
                    r##"<span class="st-sec__ar-hint" title="Gardez les formules LaTeX entre $…$ : le rendu les isole automatiquement en LTR">$…$ LTR</span>"##
                } else {
                    ""
                };
                format!(
                    r##"<div class="st-sec__ar-row">
                    <span class="st-ar-tag{ar_ok}" title="Traduction arabe affichée à droite du titre de section">AR</span>
                    <input class="st-sec__title-ar ar-auto" type="text" dir="rtl" lang="ar" {act_star} data-si="{si}" value="{star_a}" placeholder="الترجمة العربية لعنوان الفقرة (مثال: الخاصيات الجبرية للدالة $\ln$)…" aria-label="Traduction arabe de la section {ltr_badge}" />
                    {math_hint}
                  </div>"##,
                    act_star = data_action(Action::StudioRevSecTitleAr),
                    star_a = esc_attr(stitle_ar),
                )
            } else {
                String::new()
            };
            let add_target_lbl = if has_title {
                format!("en {}", ltr_badge.trim_end_matches('.'))
            } else {
                "en intro".to_string()
            };
            sec_html.push_str(&format!(
                r##"<div class="st-sec" id="st-sec-{si}" data-sync="s-{si}">
                  <div class="st-sec__hd">
                    <span class="{ltr_cls}">{ltr_badge}</span>
                    <input class="st-sec__title" type="text" {act_st} data-si="{si}" value="{st_a}" placeholder="Titre de section (laisser vide pour l’introduction)…" />
                    <span class="badge">{n} blocs</span>
                    <div class="st-row-acts">
                      <div class="st-pos-pill">
                        <button type="button" class="ib" {act_smv} data-si="{si}" data-dir="-1" title="Monter la section"{su_dis}>{ico_u}</button>
                        <button type="button" class="ib" {act_smv} data-si="{si}" data-dir="1" title="Descendre la section"{sd_dis}>{ico_d}</button>
                      </div>
                      <button type="button" class="ib st-ib-danger" {act_sdl} data-si="{si}" title="Supprimer la section"{sdel_dis}>{ico_del}</button>
                    </div>
                  </div>
                  {ar_row}
                  <div class="st-blocks">{b_html}</div>
                  <div class="st-add-bar">
                    {add_sel}
                    <button type="button" class="btn sm" {act_ba} data-si="{si}">{ico_p} Ajouter un bloc {add_target_lbl}</button>
                  </div>
                </div>"##,
                act_st = data_action(Action::StudioRevSecTitle),
                act_smv = data_action(Action::StudioRevSecMove),
                act_sdl = data_action(Action::StudioRevSecDel),
                act_ba = data_action(Action::StudioRevBlkAdd),
                st_a = esc_attr(stitle),
                n = blocks.len(),
                ico_u = icon("chevron-up", 13, ""),
                ico_d = icon("chevron-down", 13, ""),
                ico_del = icon("trash", 13, ""),
                ico_p = icon("plus", 13, ""),
            ));
        }

        let cov_cls = if ar_total > 0 && ar_done == ar_total {
            " is-done"
        } else if ar_done > 0 {
            " is-part"
        } else {
            ""
        };
        format!(
            r##"<div class="st-ed-body">
              {cmdbar}
              <div class="st-card">
                <div class="st-card__hd st-card__hd--split">
                  <span>En-tête de la fiche</span>
                  <span id="st-ar-cov"><span class="st-ar-cov{cov_cls}" title="Sections titrées pourvues d’une traduction arabe (titleAr)">AR {ar_done}/{ar_total}</span></span>
                </div>
                <div class="st-grid2">
                  <label class="fld">Titre (FR)<input type="text" {act_rt} value="{t_a}" /></label>
                  <label class="fld fld--ar">Titre arabe (AR)<input type="text" class="st-inp-ar ar-auto" dir="rtl" lang="ar" {act_rtar} value="{tar_a}" placeholder="العنوان بالعربية (اختياري)…" /></label>
                </div>
                <div class="st-grid2" style="margin-top:8px">
                  <label class="fld">Sous-titre<input type="text" {act_rs} value="{s_a}" /></label>
                  <label class="fld">Contexte / Niveau<input type="text" {act_rc} value="{ctx_a}" placeholder="Ex. 2e Bac Sciences Expérimentales" /></label>
                </div>
              </div>
              <div class="st-sections">{sec_html}</div>
              <button type="button" class="btn" style="justify-content:center" {act_rsa}>{ico_p} Ajouter une section</button>
            </div>"##,
            act_rt = data_action(Action::StudioRevTitle),
            act_rtar = data_action(Action::StudioRevTitleAr),
            act_rs = data_action(Action::StudioRevSub),
            act_rc = data_action(Action::StudioRevCtx),
            act_rsa = data_action(Action::StudioRevSecAdd),
            t_a = esc_attr(title),
            tar_a = esc_attr(title_ar),
            s_a = esc_attr(subtitle),
            ctx_a = esc_attr(context),
            ico_p = icon("plus", 14, ""),
        )
    } else if kind == "quiz" {
        let title = doc["title"].as_str().unwrap_or("");
        let qs = doc["questions"].as_array().map(Vec::as_slice).unwrap_or_default();
        let cmdbar = render_command_bar(st, "", &format!("{} question(s)", qs.len()));

        let items: String = qs
            .iter()
            .enumerate()
            .filter_map(|(qi, q)| {
                let qtype = q["type"].as_str().unwrap_or("mcq");
                let pr = q["prompt"].as_str().or_else(|| q["question"].as_str()).unwrap_or("");
                let ex = q["explanation"].as_str().unwrap_or("");
                let hint = q["hint"].as_str().unwrap_or("");
                if !sq.is_empty() && !search_matches(pr, sq) && !search_matches(ex, sq) {
                    return None;
                }
                let m_cnt = extract_media_list(q.get("media")).len();
                let m_btn = render_media_btn(m_cnt, &format!(r#"data-kind="quiz-q" data-qi="{qi}""#), "Images");
                let m_thumbs = render_media_thumbs(q.get("media"), base_dir, root_prefix);
                let up_dis = if qi == 0 { " disabled" } else { "" };
                let dn_dis = if qi + 1 >= qs.len() { " disabled" } else { "" };

                let extra_editor = if matches!(qtype, "mcq" | "error") || q["options"].is_array() {
                    let opts = q["options"].as_array().map(Vec::as_slice).unwrap_or_default();
                    let rows: String = opts
                        .iter()
                        .enumerate()
                        .map(|(oi, o)| {
                            let ot = o["text"].as_str().or_else(|| o.as_str()).unwrap_or("");
                            let is_ok = o["isCorrect"].as_bool().unwrap_or(false)
                                || q["correctIndex"].as_u64() == Some(oi as u64);
                            let ltr = (b'A' + (oi % 26) as u8) as char;
                            format!(
                                r##"<div style="display:flex;gap:7px;align-items:center;margin-top:6px">
                                  <input type="radio" name="st-q-corr-{qi}" {act_oc} data-qi="{qi}" data-oi="{oi}"{chk} title="Définir comme bonne réponse" />
                                  <span class="badge">{ltr}</span>
                                  <input type="text" class="inp" style="flex:1" {act_ot} data-qi="{qi}" data-oi="{oi}" value="{ot_a}" />
                                  <button type="button" class="ib st-ib-danger" {act_od} data-qi="{qi}" data-oi="{oi}" title="Supprimer ce choix"{del_dis}>{ico_x}</button>
                                </div>"##,
                                act_oc = data_action(Action::StudioQuizOptCorrect),
                                act_ot = data_action(Action::StudioQuizOptText),
                                act_od = data_action(Action::StudioQuizOptDel),
                                chk = if is_ok { " checked" } else { "" },
                                ot_a = esc_attr(ot),
                                del_dis = if opts.len() <= 2 { " disabled" } else { "" },
                                ico_x = icon("xmark", 12, ""),
                            )
                        })
                        .collect();
                    format!(
                        r##"<div style="margin:6px 0">
                          <div style="display:flex;justify-content:space-between;align-items:center">
                            <small class="body-muted">Choix (cocher la bonne réponse)</small>
                            <button type="button" class="st-inline-link" {act_oa} data-qi="{qi}">+ Ajouter un choix</button>
                          </div>
                          {rows}
                        </div>"##,
                        act_oa = data_action(Action::StudioQuizOptAdd),
                    )
                } else if qtype == "boolean" || qtype == "true-false" {
                    let is_true = q["isTrue"].as_bool().unwrap_or(true);
                    format!(
                        r##"<label class="fld">Réponse Vrai / Faux
                          <select class="inp" {act_qb} data-qi="{qi}">
                            <option value="true"{s1}>Vrai</option>
                            <option value="false"{s2}>Faux</option>
                          </select>
                        </label>"##,
                        act_qb = data_action(Action::StudioQuizBool),
                        s1 = if is_true { " selected" } else { "" },
                        s2 = if !is_true { " selected" } else { "" },
                    )
                } else if qtype == "input" {
                    let ans = q["answer"].as_str().or_else(|| q["correctAnswer"].as_str()).unwrap_or("");
                    format!(
                        r##"<label class="fld">Réponse attendue (LaTeX ou nombre)<input type="text" class="inp" {act_qa} data-qi="{qi}" value="{}" /></label>"##,
                        esc_attr(ans),
                        act_qa = data_action(Action::StudioQuizAnswer),
                    )
                } else {
                    String::new()
                };

                let qt_opts: String = [
                    ("mcq", "QCM"),
                    ("boolean", "Vrai / Faux"),
                    ("input", "Saisie"),
                    ("order", "Ordre"),
                    ("error", "Erreur à repérer"),
                ]
                .iter()
                .map(|&(t, l)| {
                    let sel = if qtype == t || (t == "boolean" && qtype == "true-false") { " selected" } else { "" };
                    format!(r##"<option value="{t}"{sel}>{l}</option>"##)
                })
                .collect();

                Some(format!(
                    r##"<div class="st-blk" data-sync="q-{qi}">
                      <div class="st-blk__hd">
                        <span class="badge">Q{}</span>
                        <select class="st-blk__type" {act_qt} data-qi="{qi}">{qt_opts}</select>
                        <div class="st-row-acts" style="margin-inline-start:auto">
                          <div class="st-pos-pill">
                            <button type="button" class="ib" {act_qm} data-qi="{qi}" data-dir="-1" title="Monter"{up_dis}>{ico_u}</button>
                            <button type="button" class="ib" {act_qm} data-qi="{qi}" data-dir="1" title="Descendre"{dn_dis}>{ico_d}</button>
                          </div>
                          {m_btn}
                          <button type="button" class="ib st-ib-danger" {act_qd} data-qi="{qi}" title="Supprimer la question">{ico_del}</button>
                        </div>
                      </div>
                      <label class="fld">Énoncé<textarea class="st-json-ta" style="min-height:64px" rows="2" {act_qp} data-qi="{qi}">{pr_e}</textarea></label>
                      {m_thumbs}
                      {extra_editor}
                      <div class="st-grid2" style="margin-top:6px">
                        <label class="fld">Indice (optionnel)<input type="text" class="inp" {act_qh} data-qi="{qi}" value="{h_a}" placeholder="Piste pour l’élève…" /></label>
                        <label class="fld">Explication<input type="text" class="inp" {act_qe} data-qi="{qi}" value="{ex_a}" placeholder="Justification après réponse…" /></label>
                      </div>
                    </div>"##,
                    qi + 1,
                    act_qt = data_action(Action::StudioQuizType),
                    act_qm = data_action(Action::StudioQuizMove),
                    act_qd = data_action(Action::StudioQuizDel),
                    act_qp = data_action(Action::StudioQuizPrompt),
                    act_qh = data_action(Action::StudioQuizHint),
                    act_qe = data_action(Action::StudioQuizExp),
                    pr_e = esc(pr),
                    h_a = esc_attr(hint),
                    ex_a = esc_attr(ex),
                    ico_u = icon("chevron-up", 13, ""),
                    ico_d = icon("chevron-down", 13, ""),
                    ico_del = icon("trash", 13, ""),
                ))
            })
            .collect();

        let add_q_opts: String = [
            ("mcq", "QCM"),
            ("boolean", "Vrai / Faux"),
            ("input", "Saisie"),
            ("order", "Ordre"),
            ("error", "Erreur"),
        ]
        .iter()
        .map(|&(t, l)| {
            let sel = if st.add_quiz_type == t { " selected" } else { "" };
            format!(r##"<option value="{t}"{sel}>{l}</option>"##)
        })
        .collect();

        format!(
            r##"<div class="st-ed-body">
              {cmdbar}
              <div class="st-card">
                <div class="st-card__hd">En-tête du quiz</div>
                <label class="fld">Titre<input type="text" {act_qtl} value="{}" /></label>
              </div>
              <div class="st-blocks">{items}</div>
              <div class="st-add-bar">
                <select class="st-add-sel" {act_qtp}>{add_q_opts}</select>
                <button type="button" class="btn sm" {act_qad}>{ico_p} Ajouter une question</button>
              </div>
            </div>"##,
            esc_attr(title),
            act_qtl = data_action(Action::StudioQuizTitle),
            act_qtp = data_action(Action::StudioAddQuizTypePick),
            act_qad = data_action(Action::StudioQuizAdd),
            ico_p = icon("plus", 13, ""),
        )
    } else if kind == "exercise" {
        let topic = doc["topic"].as_str().unwrap_or("");
        let diff = doc["difficulty"].as_str().unwrap_or("");
        let ctx = doc["context"].as_str().unwrap_or("");
        let qs = doc["questions"].as_array().map(Vec::as_slice).unwrap_or_default();
        let cmdbar = render_command_bar(st, "", &format!("{} question(s)", qs.len()));
        let lead_m_cnt = extract_media_list(doc.get("media")).len();
        let lead_m_btn = render_media_btn(lead_m_cnt, r#"data-kind="exo-lead""#, "Images énoncé");
        let lead_m_thumbs = render_media_thumbs(doc.get("media"), base_dir, root_prefix);

        let items: String = qs
            .iter()
            .enumerate()
            .filter_map(|(qi, q)| {
                let content = q["content"].as_str().or_else(|| q["question"].as_str()).unwrap_or("");
                let hint = q["hint"].as_str().unwrap_or("");
                if !sq.is_empty() && !search_matches(content, sq) {
                    let sub_hit = q["subQuestions"].as_array().map(|a| {
                        a.iter().any(|s| search_matches(s["content"].as_str().unwrap_or(""), sq))
                    }).unwrap_or(false);
                    if !sub_hit {
                        return None;
                    }
                }
                let q_m_cnt = extract_media_list(q.get("media")).len();
                let q_m_btn = render_media_btn(q_m_cnt, &format!(r#"data-kind="exo-q" data-qi="{qi}""#), "Images");
                let q_m_thumbs = render_media_thumbs(q.get("media"), base_dir, root_prefix);
                let up_dis = if qi == 0 { " disabled" } else { "" };
                let dn_dis = if qi + 1 >= qs.len() { " disabled" } else { "" };

                let sq_html: String = q["subQuestions"]
                    .as_array()
                    .map(|sqs| {
                        sqs.iter()
                            .enumerate()
                            .map(|(sqi, sq_item)| {
                                let sid = sq_item["id"].as_str().unwrap_or("");
                                let sc = sq_item["content"].as_str().or_else(|| sq_item["question"].as_str()).unwrap_or("");
                                let sh = sq_item["hint"].as_str().or_else(|| sq_item["indication"].as_str()).unwrap_or("");
                                let bar = sq_item["bareme"]
                                    .as_f64()
                                    .map(|n| format!("{n}"))
                                    .unwrap_or_default();
                                let lbl = if sid.is_empty() {
                                    format!("{})", (b'a' + (sqi % 26) as u8) as char)
                                } else {
                                    format!("{sid})")
                                };
                                let sq_m_cnt = extract_media_list(sq_item.get("media")).len();
                                let sq_m_btn = render_media_btn(
                                    sq_m_cnt,
                                    &format!(r#"data-kind="exo-sq" data-qi="{qi}" data-sqi="{sqi}""#),
                                    "Images",
                                );
                                let sq_m_thumbs = render_media_thumbs(sq_item.get("media"), base_dir, root_prefix);
                                format!(
                                    r##"<div style="margin-top:10px;padding:10px 12px;border-inline-start:3px solid var(--accent);background:var(--surface);border-radius:8px">
                                      <div class="st-blk__hd" style="margin-bottom:6px">
                                        <span class="badge badge--accent">Sous-question {lbl_e}</span>
                                        <label class="st-inline-bareme">Barème<input type="text" {act_sb} data-qi="{qi}" data-sqi="{sqi}" value="{bar_a}" placeholder="pt" /></label>
                                        <div class="st-row-acts" style="margin-inline-start:auto">
                                          {sq_m_btn}
                                          <button type="button" class="ib st-ib-danger" {act_sd} data-qi="{qi}" data-sqi="{sqi}" title="Supprimer la sous-question">{ico_del}</button>
                                        </div>
                                      </div>
                                      <label class="fld">Énoncé<textarea class="st-json-ta" style="min-height:56px" rows="2" {act_sc} data-qi="{qi}" data-sqi="{sqi}">{sc_e}</textarea></label>
                                      {sq_m_thumbs}
                                      <label class="fld">Indice<textarea class="st-json-ta" style="min-height:46px" rows="2" {act_sh} data-qi="{qi}" data-sqi="{sqi}">{sh_e}</textarea></label>
                                    </div>"##,
                                    act_sb = data_action(Action::StudioExoSqBareme),
                                    act_sd = data_action(Action::StudioExoSqDel),
                                    act_sc = data_action(Action::StudioExoSqContent),
                                    act_sh = data_action(Action::StudioExoSqHint),
                                    lbl_e = esc(&lbl),
                                    bar_a = esc_attr(&bar),
                                    sc_e = esc(sc),
                                    sh_e = esc(sh),
                                    ico_del = icon("trash", 12, ""),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default();

                Some(format!(
                    r##"<div class="st-blk" data-sync="q-{qi}">
                      <div class="st-blk__hd">
                        <span class="badge">Question {}</span>
                        <div class="st-row-acts" style="margin-inline-start:auto">
                          <div class="st-pos-pill">
                            <button type="button" class="ib" {act_qm} data-qi="{qi}" data-dir="-1" title="Monter"{up_dis}>{ico_u}</button>
                            <button type="button" class="ib" {act_qm} data-qi="{qi}" data-dir="1" title="Descendre"{dn_dis}>{ico_d}</button>
                          </div>
                          <button type="button" class="btn sm" {act_sa} data-qi="{qi}">{ico_p} Sous-question</button>
                          {q_m_btn}
                          <button type="button" class="ib st-ib-danger" {act_qd} data-qi="{qi}" title="Supprimer la question">{ico_del}</button>
                        </div>
                      </div>
                      <label class="fld">Énoncé<textarea class="st-json-ta" style="min-height:64px" rows="2" {act_qc} data-qi="{qi}">{}</textarea></label>
                      {q_m_thumbs}
                      <label class="fld">Indice<textarea class="st-json-ta" style="min-height:48px" rows="2" {act_qh} data-qi="{qi}">{}</textarea></label>
                      {sq_html}
                    </div>"##,
                    qi + 1,
                    esc(content),
                    esc(hint),
                    act_qm = data_action(Action::StudioExoQMove),
                    act_sa = data_action(Action::StudioExoSqAdd),
                    act_qd = data_action(Action::StudioExoQDel),
                    act_qc = data_action(Action::StudioExoQContent),
                    act_qh = data_action(Action::StudioExoQHint),
                    ico_u = icon("chevron-up", 13, ""),
                    ico_d = icon("chevron-down", 13, ""),
                    ico_p = icon("plus", 12, ""),
                    ico_del = icon("trash", 13, ""),
                ))
            })
            .collect();

        format!(
            r##"<div class="st-ed-body">
              {cmdbar}
              <div class="st-card">
                <div class="st-card__hd" style="display:flex;align-items:center;justify-content:space-between">
                  <span>En-tête de l’exercice</span>
                  {lead_m_btn}
                </div>
                <div class="st-grid2">
                  <label class="fld">Thème / Sujet<input type="text" {act_tp} value="{t_a}" /></label>
                  <label class="fld">Difficulté<input type="text" {act_df} value="{d_a}" placeholder="Facile | Moyen | Difficile" /></label>
                </div>
                <label class="fld" style="margin-top:10px">Contexte / Énoncé initial<textarea class="st-json-ta" style="min-height:68px" rows="2" {act_ct}>{c_e}</textarea></label>
                {lead_m_thumbs}
              </div>
              <div class="st-blocks">{items}</div>
              <button type="button" class="btn" style="justify-content:center" {act_qa}>{ico_p} Ajouter une question</button>
            </div>"##,
            act_tp = data_action(Action::StudioExoTopic),
            act_df = data_action(Action::StudioExoDiff),
            act_ct = data_action(Action::StudioExoCtx),
            act_qa = data_action(Action::StudioExoQAdd),
            t_a = esc_attr(topic),
            d_a = esc_attr(diff),
            c_e = esc(ctx),
            ico_p = icon("plus", 14, ""),
        )
    } else {
        let pretty = serde_json::to_string_pretty(doc).unwrap_or_else(|_| doc.to_string());
        format!(
            r##"<div class="st-ed-body">
              <p class="body-muted">Édition JSON directe (aperçu temps réel synchronisé) :</p>
              <textarea class="st-json-ta" rows="20" {act} spellcheck="false">{}</textarea>
            </div>"##,
            esc(&pretty),
            act = data_action(Action::StudioJsonInput),
        )
    }
}

pub fn section_title_ar(sec: &Value) -> Option<&str> {
    sec.get("titleAr")
        .or_else(|| sec.get("title_ar"))
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
}

/// Compte `(sections_titrées_avec_titleAr, sections_titrées_totales)` d'une fiche de révision.
pub fn revision_ar_coverage(doc: &Value) -> (usize, usize) {
    let sections = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
    let mut total = 0usize;
    let mut done = 0usize;
    for s in sections {
        let has_title = s["title"].as_str().map(|t| !t.trim().is_empty()).unwrap_or(false);
        if has_title {
            total += 1;
            if section_title_ar(s).is_some() {
                done += 1;
            }
        }
    }
    (done, total)
}

pub fn render_live_preview(doc: &Value, kind: &str) -> String {
    render_live_preview_ext(doc, kind, "", "../")
}

pub fn render_live_preview_ext(doc: &Value, kind: &str, base_dir: &str, root_prefix: &str) -> String {
    if kind == "revision" {
        let title = doc["header"]["title"].as_str().unwrap_or("Aperçu fiche");
        let title_ar = doc["header"]["titleAr"]
            .as_str()
            .or_else(|| doc["header"]["title_ar"].as_str())
            .map(str::trim)
            .unwrap_or("");
        let sub = doc["header"]["subtitle"].as_str().unwrap_or("");
        let sections = doc["sections"].as_array().map(Vec::as_slice).unwrap_or_default();
        let hdr_ar = if title_ar.is_empty() {
            String::new()
        } else {
            format!(
                r##"<span class="st-prev-h1__ar ar-auto" dir="rtl" lang="ar">{}</span>"##,
                render_inline_title(title_ar)
            )
        };
        let mut body = format!(
            r##"<h2 class="les-h1 st-prev-h1"><span class="st-prev-h1__fr">{}</span>{hdr_ar}</h2>"##,
            render_inline_title(title)
        );
        if !sub.trim().is_empty() {
            body.push_str(&format!(
                r##"<p class="body-muted" style="margin:0 0 14px;font-size:13.5px">{}</p>"##,
                render_inline_title(sub)
            ));
        }
        let mut ltr_idx = 0usize;
        for (si, s) in sections.iter().enumerate() {
            let st_t = s["title"].as_str().unwrap_or("");
            if !st_t.trim().is_empty() {
                let ltr = (b'A' + (ltr_idx % 26) as u8) as char;
                let ltr_ar = crate::views::revision::section_letter_ar(ltr_idx);
                ltr_idx += 1;
                let st_ar = section_title_ar(s).unwrap_or("");
                let ar_cls = if st_ar.is_empty() { "" } else { " has-ar" };
                let ar_span = if st_ar.is_empty() {
                    String::new()
                } else {
                    format!(
                        r##"<span class="st-prev-lh__ar ar-auto" dir="rtl" lang="ar"><span class="st-prev-lh__ltr-ar">{ltr_ar}</span><span>{}</span></span>"##,
                        crate::views::revision::render_inline_title_ar(st_ar)
                    )
                };
                body.push_str(&format!(
                    r##"<h3 class="les-sec-h st-prev-lh{ar_cls}" data-sync="s-{si}"><span class="st-prev-lh__fr" dir="ltr" lang="fr"><span class="st-prev-lh__ltr">{ltr}.</span><span>{}</span></span>{ar_span}</h3>"##,
                    render_inline_title(st_t)
                ));
            }
            for (bi, b) in s["blocks"].as_array().map(Vec::as_slice).unwrap_or_default().iter().enumerate() {
                let bt = b["type"].as_str().unwrap_or("note");
                let (bt_lbl, _) = revision_block_meta(bt);
                let btl = b["title"].as_str().unwrap_or("");
                let inner = match &b["content"] {
                    Value::Array(arr) => {
                        let lis: String = arr
                            .iter()
                            .filter_map(Value::as_str)
                            .map(|item| format!(r##"<li>{}</li>"##, render_math(item)))
                            .collect();
                        format!(r##"<ul style="margin:4px 0;padding-left:18px">{lis}</ul>"##)
                    }
                    Value::String(x) => render_math(x),
                    _ => String::new(),
                };
                let wrapped = if let Some(m) = b.get("media") {
                    wrap_with_media(m, &inner, "revision", "default", base_dir, root_prefix)
                } else {
                    inner
                };
                body.push_str(&format!(
                    r##"<div class="blk" data-k="b" data-sync="b-{si}-{bi}"><div class="bh"><span class="bt">{}</span>{}</div><div class="bx">{wrapped}</div></div>"##,
                    esc(bt_lbl),
                    if btl.is_empty() {
                        String::new()
                    } else {
                        format!(r##"<span class="bn">{}</span>"##, render_inline_title(btl))
                    },
                ));
            }
        }
        body
    } else if kind == "quiz" {
        let title = doc["title"].as_str().unwrap_or("Aperçu quiz");
        let qs = doc["questions"].as_array().map(Vec::as_slice).unwrap_or_default();
        let items: String = qs
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let pr = q["prompt"].as_str().or_else(|| q["question"].as_str()).unwrap_or("");
                let pr_html = render_math(pr);
                let pr_wrapped = if let Some(m) = q.get("media") {
                    wrap_with_media(m, &pr_html, "quiz", "default", base_dir, root_prefix)
                } else {
                    pr_html
                };
                let opts_h: String = q["options"]
                    .as_array()
                    .map(|arr| {
                        let lis: String = arr
                            .iter()
                            .enumerate()
                            .map(|(oi, o)| {
                                let ot = o["text"].as_str().or_else(|| o.as_str()).unwrap_or("");
                                let ok = o["isCorrect"].as_bool().unwrap_or(false)
                                    || q["correctIndex"].as_u64() == Some(oi as u64);
                                format!(
                                    r##"<li style="margin:4px 0;color:{}">{} {}</li>"##,
                                    if ok { "var(--ok)" } else { "var(--ink)" },
                                    if ok { "✓" } else { "•" },
                                    render_math(ot)
                                )
                            })
                            .collect();
                        format!(r##"<ul style="margin:8px 0 0;padding-left:16px;list-style:none">{lis}</ul>"##)
                    })
                    .unwrap_or_default();
                format!(
                    r##"<div class="blk" data-k="e" data-sync="q-{i}"><div class="bh"><span class="bt">Question {}</span></div><div class="bx">{pr_wrapped}{opts_h}</div></div>"##,
                    i + 1,
                )
            })
            .collect();
        format!(
            r##"<h2 class="les-h1" style="font-size:22px;margin-bottom:14px">{}</h2>{items}"##,
            render_inline_title(title)
        )
    } else if kind == "exercise" {
        let topic = doc["topic"].as_str().unwrap_or("Aperçu exercice");
        let ctx = doc["context"].as_str().unwrap_or("");
        let qs = doc["questions"].as_array().map(Vec::as_slice).unwrap_or_default();
        let ctx_rendered = if ctx.is_empty() {
            String::new()
        } else {
            format!(r##"<div class="exo-ctx">{}</div>"##, render_math(ctx))
        };
        let lead_wrapped = if let Some(m) = doc.get("media") {
            wrap_with_media(m, &ctx_rendered, "exo", "default", base_dir, root_prefix)
        } else {
            ctx_rendered
        };
        let items: String = qs
            .iter()
            .enumerate()
            .map(|(i, q)| {
                let c = q["content"].as_str().or_else(|| q["question"].as_str()).unwrap_or("");
                let c_html = render_math(c);
                let c_wrapped = if let Some(m) = q.get("media") {
                    wrap_with_media(m, &c_html, "exo", "default", base_dir, root_prefix)
                } else {
                    c_html
                };
                let sqs_h: String = q["subQuestions"]
                    .as_array()
                    .map(|arr| {
                        arr.iter()
                            .enumerate()
                            .map(|(si, sq)| {
                                let sid = sq["id"].as_str().unwrap_or("");
                                let lbl = if sid.is_empty() {
                                    format!("{})", (b'a' + (si % 26) as u8) as char)
                                } else {
                                    format!("{sid})")
                                };
                                let sc = sq["content"].as_str().or_else(|| sq["question"].as_str()).unwrap_or("");
                                let sc_html = render_math(sc);
                                let sc_w = if let Some(m) = sq.get("media") {
                                    wrap_with_media(m, &sc_html, "exo", "default", base_dir, root_prefix)
                                } else {
                                    sc_html
                                };
                                format!(
                                    r##"<div style="margin-top:8px;padding-left:12px;border-left:2px solid var(--line)"><strong>{lbl_e}</strong> {sc_w}</div>"##,
                                    lbl_e = esc(&lbl),
                                )
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                format!(
                    r##"<div class="blk" data-k="e" data-sync="q-{i}"><div class="bh"><span class="bt">Question {}</span></div><div class="bx">{c_wrapped}{sqs_h}</div></div>"##,
                    i + 1,
                )
            })
            .collect();
        format!(
            r##"<h2 class="les-h1" style="font-size:22px;margin-bottom:14px">{}</h2>{lead_wrapped}{items}"##,
            render_inline_title(topic),
        )
    } else {
        format!(
            r##"<pre class="st-json-ta" style="white-space:pre-wrap">{}</pre>"##,
            esc(&serde_json::to_string_pretty(doc).unwrap_or_else(|_| doc.to_string()))
        )
    }
}

/// D'où vient une figure (code écrit sur place, ou fichier) et le bouton qui l'ouvre dans l'atelier.
fn figure_source(img: &Value, mi: usize, ctx: &crate::views::studio_express::XpStudioCtx, url: &str) -> String {
    let (src, code) = (img["src"].as_str().unwrap_or(""), img["code"].as_str().unwrap_or(""));
    let scene = src.ends_with(".py") || img["kind"].as_str() == Some("manim");
    let nom = src.rsplit('/').next().unwrap_or("").rsplit_once('.').map_or("", |x| x.0);
    // Le fichier est au chapitre : l'atelier le retrouve par son nom, et peut enregistrer une copie modifiée.
    let du_chapitre = ctx.figures.get(nom).is_some_and(|(_, p)| p.is_empty() || src.ends_with(p.as_str()) || p.ends_with(src));
    let dit = if code.trim().is_empty() {
        format!(r##"<span class="body-muted">Fichier</span> <code>{}</code>"##, esc(src))
    } else {
        let n = code.lines().count();
        format!(r##"<span class="body-muted">Code écrit dans le contenu, {n} ligne{}</span>"##, if n > 1 { "s" } else { "" })
    };
    let bouton = if scene {
        String::new()
    } else {
        format!(
            r##"<button type="button" class="btn sm" data-atelier="modifie" data-sortie="media" data-mi="{mi}" aria-haspopup="dialog" data-ref="{}" data-src="{}" data-url="{}" data-code="{}" data-alt="{}">{} Modifier la figure</button>"##,
            if du_chapitre { esc_attr(nom) } else { String::new() },
            esc_attr(src),
            esc_attr(url),
            esc_attr(code).replace('\n', "&#10;"),
            esc_attr(img["alt"].as_str().unwrap_or("")),
            icon("edit", 13, "")
        )
    };
    format!(r##"<div class="st-med-ed__src" style="grid-column:1/-1">{dit}{bouton}</div>"##)
}

/// Contextual per-block / per-question Media Editor modal body.
pub fn render_block_media_modal(
    st: &StudioState,
    gallery_items: &[Value],
    ctx: &crate::views::studio_express::XpStudioCtx,
    root_prefix: &str,
) -> String {
    let base_dir = st.base_dir();
    let folder = st
        .current_path
        .as_deref()
        .map(dir_of_path)
        .unwrap_or_else(|| "uploads".into());
    let bt = json_engine::studio::canonical_block_type(&st.media_block_type);
    let is_app = bt == "application";
    let is_reveal = matches!(
        bt,
        "definition" | "theorem" | "proposition" | "property" | "lemma" | "corollary"
            | "consequence" | "method" | "strategy" | "technique" | "rappel" | "example"
            | "proof" | "solution"
    );

    let gallery_html = if st.media_pick_gallery {
        let act_pick = data_action(Action::StudioBlkMediaPick);
        let cards: String = gallery_items
            .iter()
            .take(60)
            .map(|item| {
                let url = item["url"].as_str().unwrap_or("");
                let name = item["name"].as_str().unwrap_or(url);
                let resolved = resolve_media_src(url, &base_dir, root_prefix);
                let cloud = item["cloud"].as_bool().unwrap_or(false);
                format!(
                    r##"<button type="button" class="st-gal-pick" {act_pick} data-url="{ua}" data-name="{na}">
                      <img src="{ra}" alt="" loading="lazy" />
                      <span>{ne}</span>
                      {cl}
                    </button>"##,
                    ua = esc_attr(url),
                    na = esc_attr(name),
                    ra = esc_attr(&resolved),
                    ne = esc(name),
                    cl = if cloud { r##"<em class="badge badge--accent">Cloud</em>"## } else { "" },
                )
            })
            .collect();
        format!(
            r##"<div class="st-gal-box">
              <div class="st-gal-box__hd"><strong>Choisir une image existante ({})</strong><button type="button" class="btn sm" {act_tg}>Fermer la galerie</button></div>
              <div class="st-gal-grid">{cards}</div>
            </div>"##,
            gallery_items.len(),
            act_tg = data_action(Action::StudioBlkMediaToggleGal),
        )
    } else {
        String::new()
    };

    let act_fld = data_action(Action::StudioBlkMediaField);
    let act_mv = data_action(Action::StudioBlkMediaMove);
    let act_dl = data_action(Action::StudioBlkMediaDel);
    let items_html = if st.media_draft.is_empty() {
        r##"<div class="empty" style="padding:28px 16px"><div class="body-muted">Aucune image ni figure pour cet élément. Importez un fichier, choisissez dans la médiathèque, ajoutez une URL ou dessinez une figure TikZ.</div></div>"##.to_string()
    } else {
        st.media_draft
            .iter()
            .enumerate()
            .map(|(mi, img)| {
                let src = img["src"].as_str().unwrap_or("");
                let resolved = resolve_media_src(src, &base_dir, root_prefix);
                let drawn = is_drawn(img);
                let pos = img["position"].as_str().unwrap_or("top");
                let anc = img["anchor"].as_str().unwrap_or("");
                let width = match &img["width"] {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => String::new(),
                };
                let height = match &img["height"] {
                    Value::String(s) => s.clone(),
                    Value::Number(n) => n.to_string(),
                    _ => String::new(),
                };
                let alt = img["alt"].as_str().unwrap_or("");
                let cap = img["caption"].as_str().unwrap_or("");
                let auto_fit = img["autoFit"].as_bool() == Some(true);
                let fit_hint = match pos {
                    "left" | "right" => "La colonne s’équilibre avec la hauteur du texte voisin.",
                    "float-left" | "float-right" => "L’habillage vise le nombre d’or : le texte longe l’image puis reprend toute la largeur.",
                    "inline" | "inline-right" => "L’image partage la ligne avec le texte, à hauteur égale.",
                    _ => "La hauteur suit la longueur du texte : jamais une image géante pour trois lignes.",
                };
                let size_lbl = if auto_fit { "maximum" } else { "px ou %" };
                let ti = img["targetItem"].as_u64().unwrap_or(1);
                let up_dis = if mi == 0 { " disabled" } else { "" };
                let dn_dis = if mi + 1 >= st.media_draft.len() { " disabled" } else { "" };

                let pos_opts: String = MEDIA_POSITIONS
                    .iter()
                    .map(|&(v, lbl)| {
                        let sel = if pos == v { " selected" } else { "" };
                        format!(r##"<option value="{v}"{sel}>{lbl}</option>"##)
                    })
                    .collect();

                let anchor_field = if is_app || is_reveal {
                    let lead_lbl = "Avec l’énoncé (toujours visible)";
                    let cont_lbl = if is_app {
                        "Avec la correction (dépliable)"
                    } else {
                        "Avec le contenu (à découvrir)"
                    };
                    let item_sel = if anc == "item" { " selected" } else { "" };
                    let lead_sel = if anc == "lead" || (anc.is_empty() && is_app && pos != "bottom") { " selected" } else { "" };
                    let cont_sel = if anc == "content" || (anc.is_empty() && !(is_app && pos != "bottom")) { " selected" } else { "" };
                    let item_num = if anc == "item" {
                        format!(r##"<label class="fld">Question n°<input type="number" min="1" class="inp" {act_fld} data-mi="{mi}" data-f="targetItem" value="{ti}" /></label>"##)
                    } else {
                        String::new()
                    };
                    format!(
                        r##"<label class="fld">Association (zone)
                          <select class="inp" {act_fld} data-mi="{mi}" data-f="anchor">
                            <option value="lead"{lead_sel}>{lead_lbl}</option>
                            <option value="content"{cont_sel}>{cont_lbl}</option>
                            <option value="item"{item_sel}>Entre deux questions (liste)</option>
                          </select>
                        </label>{item_num}"##
                    )
                } else {
                    String::new()
                };

                let source_h = if drawn { figure_source(img, mi, ctx, &resolved) } else {
                    format!(
                        r##"<label class="fld" style="grid-column:1/-1">URL de l’image<input type="text" class="inp" {act_fld} data-mi="{mi}" data-f="src" value="{}" placeholder="/api/media?id=… ou https://…" /></label>"##,
                        esc_attr(src)
                    )
                };
                // Une figure garde ses proportions : seul le placement d'une image s'ajuste au texte voisin.
                let fit_h = if drawn { String::new() } else {
                    format!(
                        r##"<label class="st-fit" style="grid-column:1/-1">
                            <input type="checkbox" {act_fld} data-mi="{mi}" data-f="autoFit"{} />
                            <span class="st-fit__t"><b>Ajustement intelligent au contenu</b><small>{fit_hint}</small></span>
                          </label>"##,
                        if auto_fit { " checked" } else { "" }
                    )
                };
                let height_h = if drawn { String::new() } else {
                    format!(
                        r##"<label class="fld">Hauteur ({size_lbl})<input type="text" class="inp" {act_fld} data-mi="{mi}" data-f="height" value="{}" placeholder="auto" inputmode="decimal" /></label>"##,
                        esc_attr(&height)
                    )
                };
                let thumb_h = if drawn {
                    figure_mini(img, &base_dir, root_prefix)
                } else if resolved.is_empty() {
                    format!(r##"<div class="st-med-ed__ph">{}</div>"##, icon("image", 24, ""))
                } else {
                    format!(r##"<img src="{}" alt="" class="st-med-ed__img" />"##, esc_attr(&resolved))
                };

                format!(
                    r##"<section class="st-med-ed__item">
                      <div class="st-med-ed__hd">
                        <strong>{} {}</strong>
                        <div class="st-row-acts">
                          <button type="button" class="ib" {act_mv} data-mi="{mi}" data-dir="-1" title="Monter"{up_dis}>{ico_u}</button>
                          <button type="button" class="ib" {act_mv} data-mi="{mi}" data-dir="1" title="Descendre"{dn_dis}>{ico_d}</button>
                          <button type="button" class="ib st-ib-danger" {act_dl} data-mi="{mi}" title="Supprimer">{ico_del}</button>
                        </div>
                      </div>
                      <div class="st-med-ed__grid">
                        <div class="st-med-ed__thumb">{thumb_h}</div>
                        <div class="st-med-ed__fields">
                          {source_h}
                          {anchor_field}
                          <label class="fld">Position<select class="inp" {act_fld} data-mi="{mi}" data-f="position">{pos_opts}</select></label>
                          {fit_h}
                          <label class="fld">Largeur ({size_lbl})<input type="text" class="inp" {act_fld} data-mi="{mi}" data-f="width" value="{w_a}" placeholder="65% ou 360" inputmode="decimal" /></label>
                          {height_h}
                          <label class="fld">Description (alt)<input type="text" class="inp" {act_fld} data-mi="{mi}" data-f="alt" value="{alt_a}" placeholder="Courbe représentative…" /></label>
                          <label class="fld" style="grid-column:1/-1">Légende<input type="text" class="inp" {act_fld} data-mi="{mi}" data-f="caption" value="{cap_a}" placeholder="Figure 1 — …" /></label>
                        </div>
                      </div>
                    </section>"##,
                    if drawn { "Figure" } else { "Image" },
                    mi + 1,
                    w_a = esc_attr(&width),
                    alt_a = esc_attr(alt),
                    cap_a = esc_attr(cap),
                    ico_u = icon("chevron-up", 13, ""),
                    ico_d = icon("chevron-down", 13, ""),
                    ico_del = icon("trash", 13, ""),
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };

    format!(
        r##"<div class="st-med-ed">
          {atelier}
          <div class="st-med-ed__bar">
            <label class="btn primary sm" style="cursor:pointer" title="PNG, JPG, GIF, SVG, WebP, ou une figure .tikz ou .tex">
              {ico_up} Importer un fichier
              <input type="file" id="st-blk-media-file" data-folder="{folder_a}" accept="image/*,.tikz,.tex" multiple style="display:none" />
            </label>
            <button type="button" class="btn sm" data-atelier="insere" data-sortie="media" aria-haspopup="dialog">{ico_t} Figure TikZ</button>
            <button type="button" class="btn sm" {act_tg}>{ico_img} Médiathèque</button>
            <button type="button" class="btn sm" {act_au}>{ico_p} Ajouter une URL</button>
          </div>
          {gallery_html}
          <div class="st-med-ed__list">{items_html}</div>
        </div>"##,
        atelier = crate::views::studio_express::atelier_data(st, ctx, root_prefix).replace(r#"id="st-tikz""#, r#"id="st-tikz-media""#),
        ico_t = icon("chart", 14, ""),
        act_tg = data_action(Action::StudioBlkMediaToggleGal),
        act_au = data_action(Action::StudioBlkMediaAddUrl),
        folder_a = esc_attr(&folder),
        ico_up = icon("upload", 14, ""),
        ico_img = icon("image", 14, ""),
        ico_p = icon("plus", 14, ""),
    )
}

pub fn render_block_media_footer(count: usize) -> String {
    format!(
        r##"<div style="display:flex;align-items:center;justify-content:space-between;width:100%;gap:10px">
          <span class="body-muted" style="font-size:12px">{count} média(s) prêt(s)</span>
          <div style="display:inline-flex;gap:8px">
            <button type="button" class="btn sm" {act_cls}>Annuler</button>
            <button type="button" class="btn primary sm" {act_sv}>Enregistrer sur le bloc</button>
          </div>
        </div>"##,
        act_cls = data_action(Action::ModalClose),
        act_sv = data_action(Action::StudioBlkMediaSave),
    )
}

/// Chapter Resource Manager + Batch JSON Import modal body.
pub fn render_resource_manager_modal(
    st: &StudioState,
    chapter: Option<&Value>,
    exercises: &[Value],
) -> String {
    let ch_id = st.res_modal_ch_id.as_deref().unwrap_or("");
    let ch_title = chapter
        .and_then(|c| c["title"].as_str())
        .unwrap_or(ch_id);
    let revisions = chapter
        .and_then(|c| c["revisions"].as_array())
        .map(Vec::as_slice)
        .unwrap_or_default();
    let quizzes = chapter
        .and_then(|c| c["quizzes"].as_array())
        .map(Vec::as_slice)
        .unwrap_or_default();

    let tab = st.res_modal_tab.as_str();
    let act_rt = data_action(Action::StudioResTab);
    let tab_btn = |id: &str, lbl: &str, cnt: usize| -> String {
        let act = if tab == id { " is-active" } else { "" };
        format!(
            r##"<button type="button" class="st-res-tab{act}" {act_rt} data-tab="{id}"><span>{lbl}</span><span class="badge">{cnt}</span></button>"##
        )
    };

    let rows_html = match tab {
        "revision" => {
            if revisions.is_empty() {
                r##"<div class="st-res-empty"><strong>Aucune fiche de révision</strong>Créez une fiche vierge ou importez un fichier JSON à droite.</div>"##.to_string()
            } else {
                revisions
                    .iter()
                    .enumerate()
                    .map(|(i, r)| {
                        let p = r["path"].as_str().unwrap_or("");
                        render_resource_row(i, revisions.len(), &format!("Révision {}", i + 1), p, "revision", false)
                    })
                    .collect()
            }
        }
        "quiz" => {
            if quizzes.is_empty() {
                r##"<div class="st-res-empty"><strong>Aucun quiz dans ce chapitre</strong>Créez un quiz vierge ou importez un fichier JSON à droite.</div>"##.to_string()
            } else {
                quizzes
                    .iter()
                    .enumerate()
                    .map(|(i, r)| {
                        let p = r["path"].as_str().unwrap_or("");
                        render_resource_row(i, quizzes.len(), &format!("Quiz {}", i + 1), p, "quiz", false)
                    })
                    .collect()
            }
        }
        _ => {
            if exercises.is_empty() {
                r##"<div class="st-res-empty"><strong>Aucun exercice dans ce chapitre</strong>Créez un exercice vierge ou importez un ou plusieurs fichiers JSON à droite.</div>"##.to_string()
            } else {
                exercises
                    .iter()
                    .enumerate()
                    .map(|(i, r)| {
                        let p = r["path"].as_str().unwrap_or("");
                        let num = r["id"]
                            .as_str()
                            .and_then(json_engine::studio::extract_trailing_number)
                            .or_else(|| json_engine::studio::extract_trailing_number(p))
                            .unwrap_or((i + 1) as u32);
                        render_resource_row(i, exercises.len(), &format!("Exercice {num}"), p, "exercise", true)
                    })
                    .collect()
            }
        }
    };

    let (section_lbl, create_lbl) = match tab {
        "revision" => ("Fiches de révision", "Nouvelle révision"),
        "quiz" => ("Quiz du chapitre", "Nouveau quiz"),
        _ => ("Exercices du chapitre", "Nouvel exercice"),
    };

    let valid_cnt = st
        .import_entries
        .iter()
        .filter(|e| e["kind"].is_string() && e["error"].is_null())
        .count();

    let entries_html: String = st
        .import_entries
        .iter()
        .map(|e| {
            let src = e["source"].as_str().unwrap_or("import.json");
            let err = e["error"].as_str();
            let kind = e["kind"].as_str().unwrap_or("");
            let kind_lbl = match kind {
                "exercise" => "Exercice",
                "quiz" => "Quiz",
                "revision" => "Révision",
                _ => "Inconnu",
            };
            if let Some(em) = err {
                format!(
                    r##"<div class="st-imp-row is-err"><span class="st-imp-ico">✕</span><div style="flex:1;min-width:0"><strong>{s}</strong><div style="font-size:11.5px">{em_e}</div></div></div>"##,
                    s = esc(src),
                    em_e = esc(em),
                )
            } else {
                format!(
                    r##"<div class="st-imp-row is-ok"><span class="st-imp-ico">✓</span><strong style="flex:1;min-width:0">{s}</strong><span class="badge">{kind_lbl}</span></div>"##,
                    s = esc(src),
                )
            }
        })
        .collect();

    let import_input_html = if st.import_paste_mode {
        format!(
            r##"<textarea class="st-json-ta" style="min-height:112px" rows="4" {act_pi} placeholder="Collez un objet JSON {{ ... }} ou un tableau [{{ ... }}, {{ ... }}] (exercice, quiz ou révision)…">{}</textarea>
            <button type="button" class="btn sm" style="align-self:flex-start" {act_pa}>Analyser le JSON</button>"##,
            esc(&st.import_paste_text),
            act_pi = data_action(Action::StudioImportPasteInput),
            act_pa = data_action(Action::StudioImportAnalyze),
        )
    } else {
        format!(
            r##"<label class="st-file-drop">
              {ico_up}
              <span>Sélectionner un ou plusieurs fichiers <code>.json</code></span>
              <small>Détection automatique : exercice, quiz ou révision</small>
              <input type="file" id="st-import-files" accept=".json,application/json" multiple style="display:none" />
            </label>"##,
            ico_up = icon("upload", 18, ""),
        )
    };

    let imp_msg = st
        .import_message
        .as_deref()
        .map(|m| format!(r##"<div class="st-imp-msg">{m_e}</div>"##, m_e = esc(m)))
        .unwrap_or_default();

    let files_act = if st.import_paste_mode { data_action(Action::StudioImportTogglePaste) } else { String::new() };
    let paste_act = if !st.import_paste_mode { data_action(Action::StudioImportTogglePaste) } else { String::new() };

    format!(
        r##"<div class="st-res-mgr">
          <div class="st-res-mgr__chbar">
            <form class="st-res-mgr__rename" {act_cr}>
              <input type="text" class="inp" name="title" value="{ct_a}" aria-label="Titre du chapitre" />
              <button type="submit" class="btn sm">Renommer</button>
            </form>
            <button type="button" class="btn sm st-res-mgr__del" {act_cd} data-ch="{cid_a}" title="Supprimer ce chapitre du catalogue">{ico_del} Supprimer</button>
          </div>

          <div class="st-res-mgr__tabs" role="tablist" aria-label="Types de ressources">
            {t_rev}
            {t_q}
            {t_ex}
          </div>

          <div class="st-res-mgr__grid">
            <div class="st-res-mgr__col st-res-mgr__col--list">
              <div class="st-res-col__hd">
                <h3 class="st-res-col__title">{section_lbl}</h3>
                <button type="button" class="btn primary sm" {act_rc}>{ico_p} {create_lbl}</button>
              </div>
              <div class="st-res-list">{rows_html}</div>
            </div>

            <div class="st-res-mgr__col st-res-mgr__col--import">
              <section class="st-imp-box">
                <div class="st-imp-box__hd">
                  <div>
                    <h3 class="st-imp-box__title">Import par lot (JSON)</h3>
                    <p class="st-imp-box__sub">Exercices, quiz et révisions</p>
                  </div>
                  <div class="st-imp-seg" role="group" aria-label="Mode d'import">
                    <button type="button" {files_act} aria-pressed="{is_files}">Fichiers</button>
                    <button type="button" {paste_act} aria-pressed="{is_paste}">Coller JSON</button>
                  </div>
                </div>
                {import_input_html}
                <div class="st-imp-entries">{entries_html}</div>
                {imp_msg}
                <button type="button" class="btn primary sm st-imp-commit" {act_ic}{imp_dis}>
                  {ico_up} Importer {valid_cnt} ressource(s)
                </button>
              </section>
            </div>
          </div>
        </div>"##,
        act_cr = data_action(Action::StudioChRename),
        act_cd = data_action(Action::StudioChDelete),
        act_rc = data_action(Action::StudioResCreate),
        act_ic = data_action(Action::StudioImportCommit),
        ct_a = esc_attr(ch_title),
        cid_a = esc_attr(ch_id),
        ico_del = icon("trash", 13, ""),
        ico_p = icon("plus", 13, ""),
        ico_up = icon("upload", 14, ""),
        t_rev = tab_btn("revision", "Révisions", revisions.len()),
        t_q = tab_btn("quiz", "Quiz", quizzes.len()),
        t_ex = tab_btn("exercise", "Exercices", exercises.len()),
        is_files = !st.import_paste_mode,
        is_paste = st.import_paste_mode,
        imp_dis = if valid_cnt == 0 { " disabled" } else { "" },
    )
}

fn render_resource_row(
    idx: usize,
    total: usize,
    label: &str,
    path: &str,
    kind: &str,
    can_reorder: bool,
) -> String {
    let move_btns = if can_reorder {
        let up_dis = if idx == 0 { " disabled" } else { "" };
        let dn_dis = if idx + 1 >= total { " disabled" } else { "" };
        let act_mv = data_action(Action::StudioResMove);
        format!(
            r##"<div class="st-pos-pill">
              <button type="button" class="ib" {act_mv} data-idx="{idx}" data-dir="-1" title="Monter"{up_dis}>{ico_u}</button>
              <button type="button" class="ib" {act_mv} data-idx="{idx}" data-dir="1" title="Descendre"{dn_dis}>{ico_d}</button>
            </div>"##,
            ico_u = icon("chevron-up", 12, ""),
            ico_d = icon("chevron-down", 12, ""),
        )
    } else {
        String::new()
    };
    let fname = path.rsplit('/').next().unwrap_or(path);
    format!(
        r##"<div class="st-res-row">
          {move_btns}
          <button type="button" class="st-res-row__open" {act_ro} data-path="{pa}">
            <strong>{le}</strong>
            <small>{fe}</small>
          </button>
          <button type="button" class="ib st-ib-danger" {act_rd} data-path="{pa}" data-kind="{kind}" title="Retirer du catalogue">{ico_del}</button>
        </div>"##,
        act_ro = data_action(Action::StudioResOpen),
        act_rd = data_action(Action::StudioResDelete),
        pa = esc_attr(path),
        le = esc(label),
        fe = esc(fname),
        ico_del = icon("trash", 13, ""),
    )
}

pub fn render_new_chapter_modal() -> String {
    format!(
        r##"<form {act_cc} style="display:grid;gap:12px">
      <label class="fld">Titre du chapitre
        <input type="text" class="inp" name="title" required placeholder="Ex. Nombres complexes" autofocus />
      </label>
      <p class="body-muted" style="margin:0;font-size:12px">Un identifiant normalisé (slug) et un <code>manifest.json</code> seront générés automatiquement.</p>
      <div style="display:flex;justify-content:flex-end;gap:8px">
        <button type="button" class="btn sm" {act_mc}>Annuler</button>
        <button type="submit" class="btn primary sm">Créer le chapitre</button>
      </div>
    </form>"##,
        act_cc = data_action(Action::StudioChCreate),
        act_mc = data_action(Action::ModalClose),
    )
}

pub fn render_history_modal(path: &str, entries: &[Value]) -> String {
    if entries.is_empty() {
        return r##"<div class="empty" style="padding:24px"><div class="body-muted">Aucune version antérieure enregistrée pour ce document. Publiez une modification pour démarrer l’historique.</div></div>"##.to_string();
    }
    let act_hl = data_action(Action::StudioHistoryLoad);
    let rows: String = entries
        .iter()
        .enumerate()
        .map(|(i, e)| {
            let note = e["note"].as_str().unwrap_or("Publication");
            let at_ms = e["at"].as_u64().unwrap_or(0);
            let len = e["json"].as_str().map(|s| s.len()).unwrap_or(0);
            format!(
                r##"<div class="st-res-row">
                  <div style="flex:1;min-width:0">
                    <strong>Version {} · {ne}</strong>
                    <div class="body-muted" style="font-size:11.5px">{kb} Ko · horodatage {at_ms}</div>
                  </div>
                  <button type="button" class="btn sm" {act_hl} data-hi="{i}" data-path="{pa}">Charger</button>
                </div>"##,
                entries.len() - i,
                ne = esc(note),
                kb = (len / 1024).max(1),
                pa = esc_attr(path),
            )
        })
        .collect();
    format!(
        r##"<div class="st-res-list">{rows}</div>
        <p class="body-muted" style="margin:10px 0 0;font-size:12px">« Charger » replace la version dans l’éditeur (sans publier automatiquement) afin de relire avant republication.</p>"##
    )
}

#[cfg(test)]
mod studio_bilingual_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn revision_ar_coverage_and_preview_render_bilingual_split() {
        let doc = json!({
            "header": {
                "title": "Fonctions logarithmes",
                "titleAr": "الدوال اللوغاريتمية",
                "subtitle": "Cours complet"
            },
            "sections": [
                { "id": "intro", "title": "", "blocks": [{ "type": "intro", "content": "Intro." }] },
                { "id": "s1", "title": "Propriétés algébriques de $\\ln$", "titleAr": "الخاصيات الجبرية للدالة $\\ln$", "blocks": [] },
                { "id": "s2", "title": "Autres fonctions logarithmes", "blocks": [] }
            ]
        });
        assert_eq!(revision_ar_coverage(&doc), (1, 2));

        let mut st = StudioState::default();
        st.kind = "revision".into();
        let ed_html = render_fields_editor(&doc, &st, "", "../");
        assert!(ed_html.contains("studio-rev-title-ar"));
        assert!(ed_html.contains("studio-rev-sec-title-ar"));
        assert!(ed_html.contains("AR 1/2"));
        let sec_ar_act = data_action(Action::StudioRevSecTitleAr);
        // Intro section must not get an Arabic title input
        assert!(!ed_html.contains(&format!(r#"{sec_ar_act} data-si="0""#)));
        assert!(ed_html.contains(&format!(r#"{sec_ar_act} data-si="1""#)));

        let prev = render_live_preview(&doc, "revision");
        assert!(prev.contains("st-prev-lh has-ar"));
        assert!(prev.contains("st-prev-lh__ltr\">A.</span>"));
        assert!(prev.contains("الخاصيات الجبرية للدالة"));
    }
}
