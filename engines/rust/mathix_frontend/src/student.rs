//! Logique métier côté élève : événements SPA, quotas invité, progression Révision, Quiz, Concours, Print & Orientation.

use serde_json::{json, Map, Value};

use crate::actions::{action_selector, Action};
use crate::html::{esc, format_class_short, icon};
use crate::orientation::{orientation_class_path, ORIENTATION_INDEX_PATH};
use crate::router::Route;
use crate::store::{storage_effect, storage_str_effect, Store, KEY_MUTED, KEY_PRINT, KEY_SB_COLLAPSED};
use crate::views::dashboard::{
    active_concours_school_id, exam_acc_open, render_concours_body, render_concours_results,
    render_dashboard_panel, render_exams_results, render_olympiads_view,
    render_problems_view, DashboardData,
};
use crate::views::modals::{
    orientation_subtitle, render_help_modal_body, render_lightbox_html,
    render_orientation_chapter_items, render_orientation_modal_body,
    render_orientation_tab_content,
};
use crate::views::print::{render_print_header, render_print_job, toggle_exercise, PrintContext, PrintExerciseEntry};
use crate::views::print_dialog::{render_preview_footer, render_print_modal_html};
use crate::views::print_state::PrintStudioState;
use crate::views::revision::{open_focus_for_block, render_focus_dialog};
use crate::views::role::render_role_results;
use crate::App;

impl App {
    /// Indice ciblé selon la nature de l'écart (premier essai manqué).
    pub(crate) fn blank_hint(verdict: math_engine::blank::BlankVerdict, expected: &str) -> &'static str {
        use math_engine::blank::BlankVerdict::*;
        match verdict {
            SignError => "Presque : vérifie le signe.",
            ImaginaryUnit => "Un i en trop ou en moins : une partie imaginaire est un réel, elle s'écrit sans i.",
            Factor => "Bonne piste : vérifie le coefficient.",
            NearNumeric => "Presque : donne la valeur exacte, pas une approximation.",
            MissingRelation if expected.contains('=') => "Ici on attend une égalité, de la forme … = ….",
            MissingRelation => "Ici on attend une expression, pas une égalité.",
            Exact | Mismatch => "Pas encore : relis la ligne qui précède et réessaie.",
        }
    }

    /// Joint l'usage des indices à l'auto-évaluation : `hintsUsed` (indices
    /// distincts ouverts pendant la séance) et `hintsAll` si l'élève a tout affiché.
    /// Le portfolio admin en déduit l'autonomie par exercice et par chapitre.
    fn insert_hint_usage(&self, patch: &mut Map<String, Value>, prefix: &str) {
        patch.insert("hintsUsed".into(), json!(self.exo_state.hints_used_for(prefix)));
        patch.insert("hintsAll".into(), json!(self.exo_state.hints_all_used));
    }

    pub(crate) fn toggle_student_sidebar(&mut self, effs: &mut Vec<Value>) {
        if !self.is_admin && self.current_route.has_sidebar() {
            let next = !self.is_sb_collapsed();
            self.store.sb_collapsed = Some(next);
            effs.push(storage_str_effect(KEY_SB_COLLAPSED, Some(if next { "1" } else { "0" }), false));
            self.push_shell_sync(effs);
            effs.push(json!({ "type": "sound", "name": "tap" }));
        }
    }

    pub(crate) fn push_sidebar_icons(effs: &mut Vec<Value>) {
        effs.push(json!({
            "type": "init-icons",
            "icons": {
                "panel-left-close": icon("panel-left-close", 20, ""),
                "panel-left-open": icon("panel-left-open", 20, ""),
                "compass": icon("compass", 22, ""),
                "question-circle": icon("question-circle", 22, ""),
                "settings": icon("sliders", 22, "")
            }
        }));
    }

    pub(crate) fn guest_chapter_limit_msg(&self, class_id: &str, class_doc: Option<&Value>) -> String {
        let is_ar = self.store.is_ar();
        let active_title = self
            .store
            .guest_claimed_chapter(class_id, class_doc)
            .and_then(|cid| {
                class_doc.and_then(|doc| {
                    Store::find_chapter(doc, &cid)
                        .and_then(|c| c.get("title"))
                        .and_then(Value::as_str)
                        .map(math_engine::analyze::plain_title)
                })
            })
            .filter(|s| !s.trim().is_empty());

        match (is_ar, active_title) {
            (true, Some(t)) => format!(
                "الدخول بدون حساب محدود في فصل واحد لكل مستوى (« {t} » مفعّل حالياً). سجّل دخولك لفتح كل الفصول."
            ),
            (true, None) => {
                "الدخول بدون حساب محدود في فصل واحد لكل مستوى (الملخص، الاختبار والتمارين). سجّل دخولك لفتح كل الفصول.".into()
            }
            (false, Some(t)) => format!(
                "Accès sans compte limité à 1 chapitre par classe (« {t} » déjà actif). Connectez-vous pour tout débloquer."
            ),
            (false, None) => {
                "Accès sans compte limité à 1 chapitre par classe (cours, quiz et exercices). Connectez-vous pour tout débloquer.".into()
            }
        }
    }

    pub(crate) fn guest_gate_route(&self, route: &Route) -> Option<String> {
        if self.is_admin || self.store.is_authenticated() {
            return None;
        }
        let is_ar = self.store.is_ar();
        match route {
            Route::Dashboard { tab, .. } if tab != "cours" => Some(if is_ar {
                "سجّل دخولك للوصول إلى الامتحانات والمسائل والأولمبياد والمباريات.".into()
            } else {
                "Connectez-vous pour accéder aux Examens, Problèmes, Olympiades et Concours.".into()
            }),
            Route::Cadre { .. } | Route::ExamDetail { .. } | Route::Concours { .. } => Some(if is_ar {
                "سجّل دخولك للوصول إلى الامتحانات والمباريات والإطار المرجعي.".into()
            } else {
                "Connectez-vous pour accéder aux examens, concours et au cadre référentiel.".into()
            }),
            Route::Revision { class_id, chapter_id, path } => {
                let mp = self.class_manifest_path(class_id);
                let class_doc = self.get_doc(&mp);
                if !self.store.is_guest_chapter_allowed(class_id, class_doc.as_ref(), chapter_id) {
                    return Some(self.guest_chapter_limit_msg(class_id, class_doc.as_ref()));
                }
                if let Some(doc) = class_doc.as_ref()
                    && !self.store.is_guest_allowed_revision(class_id, doc, chapter_id, path) {
                        return Some(self.guest_chapter_limit_msg(class_id, Some(doc)));
                    }
                None
            }
            Route::Quiz { class_id, chapter_id, path } => {
                let mp = self.class_manifest_path(class_id);
                let class_doc = self.get_doc(&mp);
                if !self.store.is_guest_chapter_allowed(class_id, class_doc.as_ref(), chapter_id) {
                    return Some(self.guest_chapter_limit_msg(class_id, class_doc.as_ref()));
                }
                if let Some(doc) = class_doc.as_ref()
                    && !self.store.is_guest_allowed_quiz(class_id, doc, chapter_id, path) {
                        return Some(self.guest_chapter_limit_msg(class_id, Some(doc)));
                    }
                None
            }
            Route::ExerciseList { class_id, chapter_id } => {
                let mp = self.class_manifest_path(class_id);
                let class_doc = self.get_doc(&mp);
                if !self.store.is_guest_chapter_allowed(class_id, class_doc.as_ref(), chapter_id) {
                    return Some(self.guest_chapter_limit_msg(class_id, class_doc.as_ref()));
                }
                if let Some(doc) = class_doc.as_ref()
                    && !self.store.is_guest_allowed_exercise_chapter(class_id, doc, chapter_id) {
                        return Some(self.guest_chapter_limit_msg(class_id, Some(doc)));
                    }
                None
            }
            Route::ExerciseDetail { class_id, chapter_id, ex_path } => {
                let mp = self.class_manifest_path(class_id);
                let class_doc = self.get_doc(&mp);
                if !self.store.is_guest_chapter_allowed(class_id, class_doc.as_ref(), chapter_id) {
                    return Some(self.guest_chapter_limit_msg(class_id, class_doc.as_ref()));
                }
                if let Some(doc) = class_doc.as_ref()
                    && !self.store.is_guest_allowed_exercise_chapter(class_id, doc, chapter_id) {
                        return Some(self.guest_chapter_limit_msg(class_id, Some(doc)));
                    }
                let ch_man = format!("data/{class_id}/{chapter_id}/manifest.json");
                if let Some(man) = self.get_doc(&ch_man)
                    && !self.store.is_guest_allowed_exercise_path(&man, ex_path) {
                        return Some(self.guest_chapter_limit_msg(class_id, class_doc.as_ref()));
                    }
                None
            }
            _ => None,
        }
    }

    /// Active automatiquement le chapitre choisi comme quota unique (1/1) de la classe en mode invité.
    pub(crate) fn maybe_claim_guest_route(&mut self, route: &Route, effs: &mut Vec<Value>) {
        if self.is_admin || self.store.is_authenticated() {
            return;
        }
        let (class_id, chapter_id) = match route {
            Route::Revision { class_id, chapter_id, .. }
            | Route::Quiz { class_id, chapter_id, .. }
            | Route::ExerciseList { class_id, chapter_id }
            | Route::ExerciseDetail { class_id, chapter_id, .. } => (class_id.as_str(), chapter_id.as_str()),
            _ => return,
        };
        let mp = self.class_manifest_path(class_id);
        let Some(class_doc) = self.get_doc(&mp) else {
            return;
        };
        if !self.store.is_guest_chapter_allowed(class_id, Some(&class_doc), chapter_id) {
            return;
        }
        let (se_opt, newly_claimed) =
            self.store.claim_guest_chapter(class_id, chapter_id, Some(&class_doc), self.now_ms);
        if let Some(se) = se_opt {
            effs.push(se);
        }
        if newly_claimed {
            let clean_title = Store::find_chapter(&class_doc, chapter_id)
                .and_then(|c| c.get("title"))
                .and_then(Value::as_str)
                .map(math_engine::analyze::plain_title)
                .filter(|s| !s.trim().is_empty())
                .unwrap_or_else(|| chapter_id.to_string());
            let msg = if self.store.is_ar() {
                format!("تم تفعيل فصل « {clean_title} » (1/1 مجاني لهذا المستوى).")
            } else {
                format!("Chapitre « {clean_title} » activé (1/1 offert pour cette classe).")
            };
            effs.push(json!({ "type": "toast", "message": msg, "tone": "info" }));
        }
    }

    pub(crate) fn redirect_guest_to_login(&mut self, msg: &str, effs: &mut Vec<Value>, with_transition: bool) {
        self.login_error = None;
        self.student_auth_loading = false;
        effs.push(json!({ "type": "toast", "message": msg, "tone": "info" }));
        self.navigate_to("#/connexion", effs, with_transition);
        effs.push(json!({ "type": "set-hash", "hash": "#/connexion", "silent": true }));
    }

    pub(crate) fn queue_exam_docs(&mut self, effs: &mut Vec<Value>, class_id: &str) {
        let Some(idx_doc) = self.get_doc(&format!("data/{class_id}/examen/index.json")) else {
            return;
        };
        let paths: Vec<String> = idx_doc
            .get("examens")
            .or_else(|| idx_doc.get("exams"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|e| e.get("path").and_then(Value::as_str))
                    .map(|s| s.to_string())
                    .collect()
            })
            .unwrap_or_default();
        for p in paths {
            self.queue_fetch(effs, &p, true);
        }
    }

    pub(crate) fn queue_chapter_exercises(&mut self, effs: &mut Vec<Value>, class_id: &str, chapter_id: &str) {
        let ch_man = format!("data/{class_id}/{chapter_id}/manifest.json");
        let Some(man) = self.get_doc(&ch_man) else {
            return;
        };
        let paths: Vec<String> = man["exercises"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|e| e["path"].as_str())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.to_string())
                    .collect()
            })
            .unwrap_or_default();
        for p in paths {
            self.queue_fetch(effs, &p, true);
        }
    }

    pub(crate) fn class_label_for(&self, class_id: &str) -> String {
        self.classes
            .iter()
            .find(|c| c["id"].as_str() == Some(class_id))
            .and_then(|c| c["title"].as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format_class_short(class_id))
    }

    pub(crate) fn build_print_context(&self) -> Option<PrintContext> {
        match &self.current_route {
            Route::ExerciseDetail { class_id, chapter_id, ex_path } => {
                let man = self.get_doc(&format!("data/{class_id}/{chapter_id}/manifest.json"));
                let all_ex = man
                    .as_ref()
                    .and_then(|m| m["exercises"].as_array())
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                let ch_title = man
                    .as_ref()
                    .and_then(|m| m["title"].as_str())
                    .map(math_engine::analyze::plain_title)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| math_engine::analyze::plain_title(chapter_id));

                let can_scope_all = all_ex.len() > 1;
                let mut entries = Vec::new();
                let mut missing_count = 0usize;

                if self.print_state.scope == "all" && !all_ex.is_empty() {
                    for (k, item) in all_ex.iter().enumerate() {
                        let p = item["path"].as_str().unwrap_or("").to_string();
                        let doc = if p.is_empty() { None } else { self.get_doc(&p) };
                        if doc.is_none() {
                            missing_count += 1;
                        }
                        let num = doc
                            .as_ref()
                            .and_then(|d| d["number"].as_u64())
                            .or_else(|| item["number"].as_u64())
                            .unwrap_or((k + 1) as u64);
                        let title = doc
                            .as_ref()
                            .and_then(|d| d["topic"].as_str().or_else(|| d["title"].as_str()))
                            .map(|s| s.to_string());
                        entries.push(PrintExerciseEntry { num, title, path: p, doc });
                    }
                } else {
                    let doc = self.get_doc(ex_path);
                    let cur_idx = all_ex
                        .iter()
                        .position(|e| e["path"].as_str() == Some(ex_path.as_str()))
                        .unwrap_or(0);
                    let num = doc
                        .as_ref()
                        .and_then(|d| d["number"].as_u64())
                        .or_else(|| all_ex.get(cur_idx).and_then(|e| e["number"].as_u64()))
                        .unwrap_or((cur_idx + 1) as u64);
                    let title = doc
                        .as_ref()
                        .and_then(|d| d["topic"].as_str().or_else(|| d["title"].as_str()))
                        .map(|s| s.to_string());
                    entries.push(PrintExerciseEntry {
                        num,
                        title,
                        path: ex_path.clone(),
                        doc,
                    });
                }

                Some(PrintContext {
                    header_kicker: "Série d’exercices · Mathématiques".into(),
                    doc_title: ch_title,
                    class_label: self.class_label_for(class_id),
                    year_label: String::new(),
                    scope_all_label: format!("Toute la série ({})", all_ex.len()),
                    can_scope_all,
                    missing_count,
                    entries,
                    root_prefix: self.root_prefix.clone(),
                    details: Vec::new(),
                })
            }
            Route::ExamDetail { class_id, path, .. } => {
                let exam = self.get_doc(path)?;
                let all_ex = exam["exercises"].as_array().map(Vec::as_slice).unwrap_or_default();
                let doc_title = math_engine::analyze::plain_title(
                    exam["title"].as_str().unwrap_or("Examen national"),
                );
                let can_scope_all = all_ex.len() > 1;
                let active_idx = self.exo_state.active_exam_idx.min(all_ex.len().saturating_sub(1));
                let mut entries = Vec::new();
                if self.print_state.scope == "all" || all_ex.len() <= 1 {
                    for (k, ex) in all_ex.iter().enumerate() {
                        let num = ex["number"].as_u64().unwrap_or((k + 1) as u64);
                        let title = ex["topic"]
                            .as_str()
                            .or_else(|| ex["title"].as_str())
                            .map(|s| s.to_string());
                        entries.push(PrintExerciseEntry {
                            num,
                            title,
                            path: path.clone(),
                            doc: Some(ex.clone()),
                        });
                    }
                } else if let Some(ex) = all_ex.get(active_idx) {
                    let num = ex["number"].as_u64().unwrap_or((active_idx + 1) as u64);
                    let title = ex["topic"]
                        .as_str()
                        .or_else(|| ex["title"].as_str())
                        .map(|s| s.to_string());
                    entries.push(PrintExerciseEntry {
                        num,
                        title,
                        path: path.clone(),
                        doc: Some(ex.clone()),
                    });
                }
                let mut details = Vec::new();
                if let Some(min) = exam["duration"].as_u64().filter(|m| *m > 0) {
                    let (h, m) = (min / 60, min % 60);
                    details.push(match (h, m) {
                        (0, m) => format!("Durée : {m} min"),
                        (h, 0) => format!("Durée : {h} h"),
                        (h, m) => format!("Durée : {h} h {m:02}"),
                    });
                }
                if let Some(c) = exam["coefficient"].as_u64().filter(|c| *c > 0) {
                    details.push(format!("Coefficient {c}"));
                }
                Some(PrintContext {
                    header_kicker: "Épreuve de mathématiques".into(),
                    doc_title,
                    class_label: self.class_label_for(class_id),
                    year_label: String::new(),
                    scope_all_label: format!("Toute l’épreuve ({})", all_ex.len()),
                    can_scope_all,
                    missing_count: 0,
                    entries,
                    root_prefix: self.root_prefix.clone(),
                    details,
                })
            }
            #[cfg(feature = "admin")]
            Route::Admin { tab, .. } if tab == "studio" => {
                if self.studio_state.kind != "exercise" {
                    return None;
                }
                let doc = self.studio_state.draft_doc.as_ref()?.clone();
                let num = doc["number"].as_u64().unwrap_or(1);
                let doc_title = doc["topic"]
                    .as_str()
                    .or_else(|| doc["title"].as_str())
                    .map(math_engine::analyze::plain_title)
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("Exercice {num:02}"));
                let path = self.studio_state.current_path.clone().unwrap_or_default();
                Some(PrintContext {
                    header_kicker: "Atelier éditorial · Mathématiques".into(),
                    doc_title: doc_title.clone(),
                    class_label: self.class_label_for(&self.studio_state.class_id),
                    year_label: String::new(),
                    scope_all_label: "Exercice complet".into(),
                    can_scope_all: false,
                    missing_count: 0,
                    details: Vec::new(),
                    entries: vec![PrintExerciseEntry {
                        num,
                        title: Some(doc_title),
                        path,
                        doc: Some(doc),
                    }],
                    root_prefix: self.root_prefix.clone(),
                })
            }
            _ => None,
        }
    }

    pub(crate) fn push_print_modal_effects(&self, effs: &mut Vec<Value>, reopen: bool) {
        let Some(ctx) = self.build_print_context() else {
            return;
        };
        let html = render_print_modal_html(&ctx, &self.print_state);
        effs.push(json!({
            "type": "dialog",
            "selector": "#print-dlg",
            "open": true,
            "html": html,
            "preserveScroll": !reopen
        }));
    }

    /// Un texte saisi ne change que l'en-tête et le pied de page : les champs et les
    /// exercices déjà composés restent en place, la frappe n'est jamais interrompue.
    fn push_print_text_effects(&self, effs: &mut Vec<Value>) {
        let Some(ctx) = self.build_print_context() else { return };
        for (selector, html) in [
            ("#print-dlg .print-head", render_print_header(&ctx, &self.print_state)),
            ("#print-dlg .st-pv-foot", render_preview_footer(&ctx, &self.print_state)),
        ] {
            effs.push(json!({ "type": "patch", "selector": selector, "html": html }));
        }
        self.push_print_page_effect(effs);
    }

    /// Retient les réglages d'une séance à l'autre, seulement s'ils ont changé.
    fn keep_print_settings(&self, effs: &mut Vec<Value>, before: &Value) {
        let now = self.print_state.saved();
        if now != *before {
            effs.push(storage_effect(KEY_PRINT, &now));
        }
    }

    fn push_print_page_effect(&self, effs: &mut Vec<Value>) {
        effs.push(json!({ "type": "print-page", "page": self.print_state.page, "pages": self.print_state.pages }));
    }

    pub(crate) fn apply_exam_theme_focus(&mut self, effs: &mut Vec<Value>, path: &str, theme: Option<&str>, ex: Option<&str>) {
        let Some(tid) = theme.filter(|s| !s.is_empty()) else { return };
        let Some(doc) = self.get_doc(path) else { return };
        if let Some(exs) = doc.get("exercises").and_then(Value::as_array) {
            // L'exercice demandé ; sinon celui dont c'est le thème principal ; sinon un sous-thème.
            let asked = ex.and_then(|eid| {
                exs.iter().position(|e| {
                    e.get("id").and_then(Value::as_str) == Some(eid)
                        && crate::views::dashboard::exercise_matches_theme(e, tid)
                })
            });
            let primary = exs
                .iter()
                .position(|e| e.get("theme").and_then(Value::as_str) == Some(tid));
            if let Some(idx) = asked.or(primary).or_else(|| {
                exs.iter()
                    .position(|e| crate::views::dashboard::exercise_matches_theme(e, tid))
            }) {
                self.exo_state.active_exam_idx = idx;
                // Une seule feuille en mode thème : on descend directement à la partie du thème, s'il y en a une.
                if let Some(n) = crate::views::exercise::theme_focus_part(&exs[idx], tid) {
                    effs.push(json!({ "type": "scroll-to", "selector": format!("#exam-{idx}-part{n}") }));
                }
            }
        }
    }

    pub(crate) fn queue_concours_annales(&mut self, effs: &mut Vec<Value>, man: &Value) {
        let paths: Vec<String> = man
            .get("annales")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter(|a| {
                        a.get("questionsCount")
                            .or_else(|| a.get("count"))
                            .and_then(Value::as_u64)
                            .unwrap_or(1)
                            > 0
                    })
                    .filter_map(|a| a.get("path").and_then(Value::as_str))
                    .map(|s| s.to_string())
                    .collect()
            })
            .unwrap_or_default();
        for p in paths {
            self.queue_fetch(effs, &p, true);
        }
    }

    pub(crate) fn concours_quiz_key(class_id: &str, school_id: &str, mode: &str, path: Option<&str>, theme: Option<&str>) -> String {
        format!(
            "conc::{class_id}::{school_id}::{mode}::{}::{}",
            path.unwrap_or(""),
            theme.unwrap_or("")
        )
    }

    pub(crate) fn pick_concours_quiz_path(man: &Value, mode: &str) -> Option<String> {
        let primary = if mode == "simulation" { "annales" } else { "quizzes" };
        let fallback = if mode == "simulation" { "quizzes" } else { "annales" };
        for key in [primary, fallback] {
            if let Some(arr) = man.get(key).and_then(Value::as_array)
                && let Some(p) = arr
                    .iter()
                    .find(|it| {
                        let cnt = it
                            .get("questionsCount")
                            .or_else(|| it.get("count"))
                            .and_then(Value::as_u64)
                            .unwrap_or(1);
                        cnt > 0
                            && it["path"].as_str().map(|s| !s.is_empty()).unwrap_or(false)
                    })
                    .and_then(|it| it["path"].as_str())
                {
                    return Some(Self::canonical_path(p));
                }
        }
        None
    }

    pub(crate) fn concours_school_time(&self, school_id: &str, man: Option<&Value>) -> Option<u64> {
        man.and_then(|m| m["timePerQuestion"].as_u64())
            .or_else(|| {
                self.get_doc("data/concours/schools.json").and_then(|sc| {
                    sc["schools"]
                        .as_array()?
                        .iter()
                        .find(|s| s["id"].as_str() == Some(school_id))
                        .and_then(|s| s["timePerQuestion"].as_u64())
                })
            })
    }

    pub(crate) fn concours_theme_name(&self, school_id: &str, theme_id: &str) -> String {
        if let Some(sc) = self.get_doc("data/concours/schools.json")
            && let Some(schools) = sc["schools"].as_array()
                && let Some(s) = schools.iter().find(|s| s["id"].as_str() == Some(school_id))
                    && let Some(themes) = s["themes"].as_array()
                        && let Some(t) = themes.iter().find(|t| t["id"].as_str() == Some(theme_id))
                            && let Some(name) = t["name"].as_str().filter(|v| !v.is_empty()) {
                                return name.to_string();
                            }
        theme_id.to_string()
    }

    pub(crate) fn concours_fallback_title(&self, school_id: &str, mode: &str, man: Option<&Value>, qp: &str) -> String {
        let school_name = man
            .and_then(|m| m["name"].as_str())
            .unwrap_or(match school_id {
                "ensa" => "ENSA",
                "ensam" => "ENSAM",
                "medecine" => "Médecine",
                _ => school_id,
            });
        if let Some(m) = man {
            if let Some(arr) = m["quizzes"].as_array()
                && let Some(q) = arr.iter().find(|it| it["path"].as_str().map(Self::canonical_path).as_deref() == Some(qp))
                    && let Some(t) = q["title"].as_str().filter(|s| !s.is_empty()) {
                        return format!("{school_name} — {t}");
                    }
            if let Some(arr) = m["annales"].as_array()
                && let Some(a) = arr.iter().find(|it| it["path"].as_str().map(Self::canonical_path).as_deref() == Some(qp))
                    && let Some(y) = a["year"].as_str().filter(|s| !s.is_empty()) {
                        return format!("{school_name} {y}");
                    }
        }
        let mode_lbl = if mode == "simulation" { "Simulation" } else { "Entraînement" };
        format!("{school_name} — {mode_lbl}")
    }

    pub(crate) fn concours_school_questions_limit(&self, school_id: &str, man: Option<&Value>) -> usize {
        man.and_then(|m| m["questionsPerExam"].as_u64())
            .or_else(|| {
                self.get_doc("data/concours/schools.json").and_then(|sc| {
                    sc["schools"]
                        .as_array()?
                        .iter()
                        .find(|s| s["id"].as_str() == Some(school_id))
                        .and_then(|s| s["questionsPerExam"].as_u64())
                })
            })
            .filter(|&n| n > 0)
            .unwrap_or(30) as usize
    }

    pub(crate) fn try_init_concours_quiz(&mut self, class_id: &str, school_id: &str, mode: &str, path: Option<&str>, theme: Option<&str>) {
        let key = Self::concours_quiz_key(class_id, school_id, mode, path, theme);
        if self.quiz_loaded_key == key {
            return;
        }
        let man = self.get_doc(&format!("data/concours/{school_id}/manifest.json"));

        if path.is_none() && (theme.is_some() || mode == "simulation") {
            let Some(ref m) = man else { return };
            let mut ann_entries: Vec<(u32, String)> = m
                .get("annales")
                .and_then(Value::as_array)
                .map(|arr| {
                    arr.iter()
                        .filter(|a| {
                            a.get("questionsCount")
                                .or_else(|| a.get("count"))
                                .and_then(Value::as_u64)
                                .unwrap_or(1)
                                > 0
                        })
                        .filter_map(|a| {
                            let p = Self::canonical_path(a.get("path").and_then(Value::as_str)?);
                            let yr = a
                                .get("year")
                                .and_then(|v| v.as_str().map(|s| s.to_string()).or_else(|| v.as_u64().map(|n| n.to_string())))
                                .unwrap_or_default()
                                .chars()
                                .take(4)
                                .collect::<String>()
                                .parse::<u32>()
                                .unwrap_or(0);
                            Some((yr, p))
                        })
                        .collect()
                })
                .unwrap_or_default();
            ann_entries.sort_by(|a, b| b.0.cmp(&a.0));
            let ann_paths: Vec<String> = ann_entries.into_iter().map(|(_, p)| p).collect();

            if !ann_paths.is_empty()
                && ann_paths.iter().any(|p| self.get_doc(p).is_none() && !self.failed_paths.contains(p))
            {
                return;
            }

            let limit = self.concours_school_questions_limit(school_id, man.as_ref());
            let school_name = m.get("name").and_then(Value::as_str).unwrap_or(school_id);
            let time_per_q = self.concours_school_time(school_id, man.as_ref());

            if let Some(tid) = theme.filter(|s| !s.is_empty()) {
                let mut collected = Vec::new();
                for p in &ann_paths {
                    if let Some(doc) = self.get_doc(p)
                        && let Some(qs) = doc.get("questions").and_then(Value::as_array) {
                            for q in qs {
                                if q.get("theme").and_then(Value::as_str) == Some(tid) {
                                    collected.push(q.clone());
                                    if collected.len() >= limit {
                                        break;
                                    }
                                }
                            }
                        }
                    if collected.len() >= limit {
                        break;
                    }
                }
                if collected.is_empty() {
                    if let Some(qp) = m
                        .get("quizzes")
                        .and_then(Value::as_array)
                        .and_then(|arr| arr.iter().find(|q| q.get("theme").and_then(Value::as_str) == Some(tid)))
                        .and_then(|q| q.get("path").and_then(Value::as_str))
                        .map(Self::canonical_path)
                        && let Some(doc) = self.get_doc(&qp) {
                            let fallback_title = self.concours_fallback_title(school_id, mode, man.as_ref(), &qp);
                            self.quiz_state.init_from_doc_with_opts(
                                class_id, "concours", &doc, true, school_id, mode, Some(&fallback_title), time_per_q, false,
                            );
                            self.quiz_state.set_source_path(&qp);
                            self.quiz_loaded_key = key;
                        }
                    return;
                }
                let theme_name = self.concours_theme_name(school_id, tid);
                let synth_doc = json!({
                    "title": format!("{school_name} — {theme_name}"),
                    "questions": collected
                });
                self.quiz_state.init_from_doc_with_opts(
                    class_id, "concours", &synth_doc, true, school_id, mode, None, time_per_q, false,
                );
                self.quiz_loaded_key = key;
                return;
            }

            if mode == "simulation" && !ann_paths.is_empty() {
                let mut collected = Vec::new();
                for p in &ann_paths {
                    if let Some(doc) = self.get_doc(p)
                        && let Some(qs) = doc.get("questions").and_then(Value::as_array) {
                            for q in qs {
                                collected.push(q.clone());
                                if collected.len() >= limit {
                                    break;
                                }
                            }
                        }
                    if collected.len() >= limit {
                        break;
                    }
                }
                if !collected.is_empty() {
                    let synth_doc = json!({
                        "title": format!("{school_name} — Simulation complète"),
                        "questions": collected
                    });
                    self.quiz_state.init_from_doc_with_opts(
                        class_id, "concours", &synth_doc, true, school_id, mode, None, time_per_q, false,
                    );
                    self.quiz_loaded_key = key;
                    return;
                }
            }
        }

        let qp = if let Some(p) = path {
            Some(Self::canonical_path(p))
        } else {
            man.as_ref().and_then(|m| Self::pick_concours_quiz_path(m, mode))
        };
        let Some(qp) = qp else { return };
        let Some(doc) = self.get_doc(&qp) else { return };
        let time_per_q = self.concours_school_time(school_id, man.as_ref());
        let fallback_title = self.concours_fallback_title(school_id, mode, man.as_ref(), &qp);
        self.quiz_state.init_from_doc_with_opts(
            class_id,
            "concours",
            &doc,
            true,
            school_id,
            mode,
            Some(&fallback_title),
            time_per_q,
            path.is_none(),
        );
        self.quiz_state.set_source_path(&qp);
        self.quiz_loaded_key = key;
    }

    pub(crate) fn push_revision_blanks_sync(&self, effs: &mut Vec<Value>, class_id: &str, chapter_id: &str, path: &str) {
        let sh = json_engine::pedagogy::sheet_hash(path);
        let revealed: Vec<String> = self
            .store
            .revealed_blanks_for_sheet(class_id, chapter_id, path)
            .into_iter()
            .collect();
        effs.push(json!({
            "type": "sync-blanks",
            "sheetHash": sh,
            "revealed": revealed,
            "revealAll": self.rev_state.all_blanks
        }));
    }

    pub(crate) fn push_revision_progress_effects(
        effs: &mut Vec<Value>,
        pct: u64,
        blanks_pct: u32,
        stage: &str,
        tooltip: &str,
    ) {
        let pct_str = format!("{pct}%");
        let pct_num = pct.to_string();
        let blanks_num = blanks_pct.to_string();
        effs.push(json!({ "type": "patch", "selector": "#les-pct", "html": pct_str }));
        effs.push(json!({ "type": "set-attr", "selector": "#les-pct", "attr": "title", "value": tooltip }));
        effs.push(json!({ "type": "set-attr", "selector": "#les-pct", "attr": "aria-label", "value": tooltip }));
        effs.push(json!({ "type": "set-attr", "selector": "#les", "attr": "data-stage", "value": stage }));
        effs.push(json!({ "type": "set-style", "selector": "#les", "prop": "--rev-pct", "value": pct_num }));
        effs.push(json!({ "type": "set-style", "selector": "#les", "prop": "--rev-blanks", "value": blanks_num }));
        effs.push(json!({ "type": "set-attr", "selector": ".rp", "attr": "data-stage", "value": stage }));
        effs.push(json!({ "type": "set-attr", "selector": ".rp", "attr": "aria-valuenow", "value": pct_num }));
        effs.push(json!({ "type": "set-attr", "selector": ".rp", "attr": "aria-label", "value": tooltip }));
        effs.push(json!({ "type": "set-style", "selector": ".rp", "prop": "--rev-pct", "value": pct_num }));
        effs.push(json!({ "type": "set-style", "selector": ".rp", "prop": "--rev-blanks", "value": blanks_num }));
    }

    pub(crate) fn recompute_revision_progress(
        &mut self,
        effs: &mut Vec<Value>,
        push_dom_patch: bool,
        play_milestone: bool,
    ) -> Option<json_engine::pedagogy::PedagogicalAssessment> {
        let Route::Revision { ref class_id, ref chapter_id, ref path } = self.current_route.clone() else {
            return None;
        };
        let doc = self.get_doc(path)?;
        let dom_counts_opt = if self.rev_state.dom_blank_counts.is_empty() {
            None
        } else {
            Some(&self.rev_state.dom_blank_counts)
        };
        let topo = json_engine::pedagogy::extract_sheet_topology(&doc, path, dom_counts_opt);
        let signals = self.store.revision_signals(class_id, chapter_id, path);
        let revealed = self.store.revealed_blanks_for_sheet(class_id, chapter_id, path);
        let prev_pct = self.store.revision_pct(class_id, chapter_id, Some(path));
        let assessment = json_engine::pedagogy::evaluate_revision_progress(&topo, &signals, &revealed, prev_pct);

        let mut store_effs = self.store.save_revision_brain_state(
            class_id,
            chapter_id,
            path,
            &signals,
            assessment.blanks_total,
            assessment.pct,
            self.now_ms,
        );
        effs.append(&mut store_effs);

        if push_dom_patch {
            Self::push_revision_progress_effects(
                effs,
                assessment.pct,
                assessment.blanks_weighted_pct,
                assessment.mastery_stage,
                &assessment.summary_tooltip,
            );
        }

        if play_milestone && assessment.pct > prev_pct {
            let crossed = (prev_pct < 50 && assessment.pct >= 50)
                || (prev_pct < 80 && assessment.pct >= 80)
                || (prev_pct < 100 && assessment.pct >= 100);
            if crossed {
                effs.push(json!({ "type": "sound", "name": "ok" }));
            }
        }
        Some(assessment)
    }

    pub(crate) fn push_rev_theme_sync(&self, effs: &mut Vec<Value>) {
        let th = self.store.theme();
        let seg_idx = match th {
            "light" => "0",
            "dark" => "1",
            _ => "2",
        };
        let th_state = match th {
            "auto" => format!("Auto · {}", if self.is_dark() { "Sombre" } else { "Clair" }),
            "dark" => "Sombre".into(),
            _ => "Clair".into(),
        };
        effs.push(json!({ "type": "set-style", "selector": "#les-theme-seg", "prop": "--seg-idx", "value": seg_idx }));
        effs.push(json!({ "type": "patch", "selector": "#les-theme-state", "html": esc(&th_state) }));
        for opt in ["light", "dark", "auto"] {
            let active = th == opt;
            let sel = format!(r#"[data-les-theme="{opt}"]"#);
            effs.push(json!({ "type": "set-class", "selector": sel, "class": "is-active", "on": active }));
            effs.push(json!({ "type": "set-attr", "selector": sel, "attr": "aria-checked", "value": if active { "true" } else { "false" } }));
        }
    }

    /// Prépare le quiz d'un chapitre et reprend la tentative en cours s'il y en a une
    /// (sauvegardée après chaque réponse, synchronisée entre appareils).
    pub(crate) fn init_chapter_quiz(&mut self, class_id: &str, chapter_id: &str, doc: &Value, path: &str) -> bool {
        self.quiz_state.init_from_doc(class_id, chapter_id, doc, false, "", "");
        self.quiz_state.set_source_path(path);
        self.quiz_loaded_key = format!("quiz::{class_id}::{chapter_id}::{path}");
        match self.store.quiz_attempt(class_id, chapter_id).cloned() {
            Some(snap) => self.quiz_state.restore_attempt(&snap),
            None => false,
        }
    }

    /// Message discret à la reprise : « Reprise · question 8 sur 20 ».
    pub(crate) fn quiz_resume_toast(qs: &crate::views::quiz::QuizState, is_ar: bool) -> Value {
        let (cur, n) = (qs.current_idx + 1, qs.questions.len());
        let msg = if is_ar {
            format!("استئناف · السؤال {cur} من {n}")
        } else {
            format!("Reprise · question {cur} sur {n}")
        };
        json!({ "type": "toast", "message": msg, "tone": "ok" })
    }

    pub(crate) fn record_quiz_step_progress(&mut self, effs: &mut Vec<Value>) {
        if !self.quiz_state.is_concours {
            let attempt = self.quiz_state.attempt_snapshot(self.now_ms);
            let mut qe = self.store.record_quiz_answered(
                &self.quiz_state.class_id,
                &self.quiz_state.chapter_id,
                self.quiz_state.answered_count(),
                self.quiz_state.questions.len(),
                attempt,
                self.now_ms,
            );
            effs.append(&mut qe);
        }
    }

    pub(crate) fn toggle_theme(&mut self, effs: &mut Vec<Value>) {
        let next = if self.is_dark() { "light" } else { "dark" };
        effs.push(self.store.set_profile_field("theme", json!(next)));
        self.push_shell_sync(effs);
    }

    pub(crate) fn op_event(&mut self, req: &Value) -> Value {
        let action_raw = req["action"].as_str().unwrap_or("");
        let data = &req["data"];
        let value = req["value"].as_str().unwrap_or("");
        let checked = req["checked"].as_bool().unwrap_or(false);
        let mut effs = Vec::new();
        let Some(action) = Action::parse(action_raw) else {
            let _ = checked;
            return json!({ "ok": true, "effects": effs });
        };

        #[cfg(feature = "admin")]
        if action.is_admin_or_studio() {
            self.handle_admin_action(action, data, value, &mut effs);
            return json!({ "ok": true, "effects": effs });
        }

        match action {
            // === Global shell & sidebar ===
            Action::RetryLoad => {
                self.failed_paths.clear();
                if self.classes.is_empty() {
                    self.queue_fetch(&mut effs, "data/manifest.json", false);
                }
                let cur = self.current_hash.clone();
                self.navigate_to(&cur, &mut effs, false);
            }
            Action::SbToggle => {
                self.toggle_student_sidebar(&mut effs);
            }
            Action::SbTheme | Action::ToggleTheme => {
                self.toggle_theme(&mut effs);
                if matches!(self.current_route, Route::Revision { .. }) {
                    self.push_rev_theme_sync(&mut effs);
                }
            }
            Action::ToggleLang => {
                let next = if self.store.is_ar() { "fr" } else { "ar" };
                effs.push(self.store.set_profile_field("lang", json!(next)));
                self.push_shell_sync(&mut effs);
                self.render_current_route(&mut effs, "none");
                effs.push(json!({ "type": "sound", "name": "tap" }));
            }
            Action::SetLang => {
                let next = if value == "ar" || data["lang"].as_str() == Some("ar") { "ar" } else { "fr" };
                if next != self.store.lang() {
                    effs.push(self.store.set_profile_field("lang", json!(next)));
                    self.push_shell_sync(&mut effs);
                    self.render_current_route(&mut effs, "none");
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                }
            }
            Action::SetTheme => {
                let th = if !value.is_empty() { value } else { data["theme"].as_str().unwrap_or("auto") };
                if matches!(th, "auto" | "light" | "dark") && th != self.store.theme() {
                    effs.push(self.store.set_profile_field("theme", json!(th)));
                    self.push_shell_sync(&mut effs);
                    if matches!(self.current_route, Route::Revision { .. }) {
                        self.push_rev_theme_sync(&mut effs);
                    }
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                }
            }
            Action::SetClass => {
                let cid = value.trim();
                let cid = if cid.is_empty() { data["class"].as_str().unwrap_or("").trim() } else { cid };
                if !cid.is_empty() && !self.is_admin {
                    let target = format!("#/eleve/{cid}");
                    effs.push(self.store.set_profile_field("classId", json!(cid)));
                    effs.push(json!({ "type": "dialog", "selector": "#set", "open": false }));
                    self.navigate_to(&target, &mut effs, true);
                    effs.push(json!({ "type": "set-hash", "hash": target, "silent": true }));
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                }
            }
            Action::SbOrient => {
                if !self.is_admin {
                    if let Some(cid) = self.active_student_class_id().map(str::to_string)
                        && self.orient_state.class_id != cid {
                            self.orient_state.class_id = cid;
                            self.orient_state.detail_modes.clear();
                        }
                    self.orient_state.open = true;
                    self.help_open = false;
                    self.push_shell_sync(&mut effs);
                    self.queue_orientation_docs(&mut effs);
                    self.push_orientation_modal(&mut effs);
                }
            }
            Action::SbHelp => {
                if !self.is_admin {
                    self.orient_state.open = false;
                    self.help_open = true;
                    self.push_shell_sync(&mut effs);
                    let is_ar = self.store.is_ar();
                    effs.push(json!({
                        "type": "modal",
                        "open": true,
                        "title": if is_ar { "المساعدة والاختصارات" } else { "Aide et raccourcis" },
                        "subtitle": if is_ar { "دليل الاستخدام السريع لـ Mathix" } else { "Guide de prise en main Mathix" },
                        "body": render_help_modal_body(is_ar),
                        "footer": ""
                    }));
                }
            }
            Action::OpenSettings => {
                if !self.is_admin {
                    self.reset_armed = false;
                    if self.classes.is_empty() {
                        self.queue_fetch(&mut effs, "data/manifest.json", false);
                    }
                    let cur_cid = self.active_student_class_id().unwrap_or("").to_string();
                    let classes_meta: Vec<Value> = self
                        .classes
                        .iter()
                        .filter_map(|c| {
                            let id = c["id"].as_str()?;
                            let title = c["title"].as_str().unwrap_or(id);
                            Some(json!({ "id": id, "title": title }))
                        })
                        .collect();
                    effs.push(json!({
                        "type": "open-settings",
                        "profile": self.store.profile,
                        "muted": self.store.muted,
                        "googleUser": self.store.google_user,
                        "studentUser": self.store.student_user,
                        "currentClassId": cur_cid,
                        "classes": classes_meta
                    }));
                }
            }
            Action::LoginMode => {
                if !self.is_admin {
                    let mode = if data["mode"].as_str() == Some("register") { "register" } else { "login" };
                    self.login_error = None;
                    self.student_auth_loading = false;
                    self.current_route = Route::Login { mode: mode.into() };
                    let h = self.current_route.canonical_hash();
                    self.current_hash = h.clone();
                    effs.push(json!({ "type": "set-hash", "hash": h, "silent": true }));
                    self.push_shell_sync(&mut effs);
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::GoLogin => {
                if !self.is_admin {
                    self.login_error = None;
                    self.student_auth_loading = false;
                    effs.push(json!({ "type": "dialog", "selector": "#set", "open": false }));
                    self.navigate_to("#/connexion", &mut effs, true);
                    effs.push(json!({ "type": "set-hash", "hash": "#/connexion", "silent": true }));
                }
            }
            Action::RequireAccount => {
                if !self.is_admin {
                    let is_ar = self.store.is_ar();
                    let reason = data["reason"].as_str().unwrap_or("");
                    let msg: String = match reason {
                        "revision" | "quiz" | "exercice" | "exercices" => {
                            if let Route::Dashboard { ref class_id, .. } = self.current_route {
                                let mp = self.class_manifest_path(class_id);
                                let doc = self.get_doc(&mp);
                                self.guest_chapter_limit_msg(class_id, doc.as_ref())
                            } else if is_ar {
                                "الدخول بدون حساب محدود في فصل واحد لكل مستوى. سجّل دخولك لفتح كل الفصول.".into()
                            } else {
                                "Accès sans compte limité à 1 chapitre par classe. Connectez-vous pour tout débloquer.".into()
                            }
                        }
                        "tab" => {
                            if is_ar {
                                "سجّل دخولك للوصول إلى الامتحانات والمسائل والأولمبياد والمباريات.".into()
                            } else {
                                "Connectez-vous pour accéder aux Examens, Problèmes, Olympiades et Concours.".into()
                            }
                        }
                        _ => {
                            if is_ar {
                                "سجّل دخولك بحساب لفتح هذا العنصر.".into()
                            } else {
                                "Connectez-vous avec votre compte pour débloquer cet élément.".into()
                            }
                        }
                    };
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                    self.redirect_guest_to_login(&msg, &mut effs, true);
                }
            }
            Action::StudentPhoneSubmit => {
                if !self.is_admin {
                    let mode = match &self.current_route {
                        Route::Login { mode } => mode.as_str(),
                        _ => data["mode"].as_str().unwrap_or("login"),
                    };
                    let action = if mode == "register" { "register" } else { "login" };
                    let phone = data["phone"].as_str().unwrap_or("").trim();
                    let first_name = data["firstName"].as_str().unwrap_or("").trim();
                    let last_name = data["lastName"].as_str().unwrap_or("").trim();
                    let password = data["password"].as_str().unwrap_or("");
                    if phone.is_empty()
                        || password.is_empty()
                        || (action == "register" && (first_name.len() < 2 || last_name.len() < 2))
                    {
                        self.login_error = Some(if action == "register" {
                            "Complétez votre prénom, nom, numéro de téléphone et mot de passe.".into()
                        } else {
                            "Saisissez votre numéro de téléphone et votre mot de passe.".into()
                        });
                        self.render_current_route(&mut effs, "none");
                    } else {
                        self.login_error = None;
                        self.student_auth_loading = true;
                        self.render_current_route(&mut effs, "none");
                        effs.push(json!({
                            "type": "student-phone-auth",
                            "action": action,
                            "phone": phone,
                            "firstName": first_name,
                            "lastName": last_name,
                            "password": password,
                            "classId": self.store.class_id().unwrap_or("")
                        }));
                    }
                }
            }
            Action::StudentGoogleLogin => {
                if !self.is_admin {
                    effs.push(json!({ "type": "firebase-google-login" }));
                }
            }
            Action::StudentLogout => {
                if !self.is_admin {
                    self.login_error = None;
                    self.student_auth_loading = false;
                    effs.push(self.store.set_profile_field("loginSkipped", json!(false)));
                    let mut se = self.store.set_student_user(None);
                    effs.append(&mut se);
                    let mut ge = self.store.set_google_user(None);
                    effs.append(&mut ge);
                    effs.push(json!({ "type": "student-logout" }));
                    self.navigate_to("#/connexion", &mut effs, true);
                    effs.push(json!({ "type": "set-hash", "hash": "#/connexion", "silent": true }));
                }
            }
            Action::StudentContinueGuest => {
                if !self.is_admin {
                    self.login_error = None;
                    self.student_auth_loading = false;
                    effs.push(self.store.set_profile_field("loginSkipped", json!(true)));
                    let target = self
                        .store
                        .class_id()
                        .map(|cid| format!("#/eleve/{cid}"))
                        .unwrap_or_else(|| "#/eleve".to_string());
                    self.navigate_to(&target, &mut effs, true);
                    effs.push(json!({ "type": "set-hash", "hash": target, "silent": true }));
                }
            }
            Action::SetPalette => {
                let pal = data["pal"].as_str().unwrap_or(crate::store::DEFAULT_PALETTE);
                let _ = self.store.set_profile_field("paletteVer", json!(2));
                effs.push(self.store.set_profile_field("palette", json!(pal)));
                self.push_shell_sync(&mut effs);
                effs.push(json!({ "type": "sound", "name": "tap" }));
            }
            Action::ToggleSound => {
                self.store.muted = !self.store.muted;
                effs.push(storage_str_effect(KEY_MUTED, Some(if self.store.muted { "1" } else { "0" }), false));
                let on = !self.store.muted;
                effs.push(json!({ "type": "set-attr", "selector": "#sw-sound", "attr": "aria-checked", "value": if on { "true" } else { "false" } }));
                effs.push(json!({ "type": "set-class", "selector": "#sw-sound", "class": "is-on", "on": on }));
                if on {
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                }
            }
            Action::ToggleFree => {
                let next = !self.store.free_mode();
                effs.push(self.store.set_profile_field("freeMode", json!(next)));
                effs.push(json!({ "type": "set-attr", "selector": "#sw-free", "attr": "aria-checked", "value": if next { "true" } else { "false" } }));
                effs.push(json!({ "type": "set-class", "selector": "#sw-free", "class": "is-on", "on": next }));
                if matches!(self.current_route, Route::Dashboard { .. }) {
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::SettingsSave => {
                let fn_v = data["fn"].as_str().unwrap_or("").trim();
                let ln_v = data["ln"].as_str().unwrap_or("").trim();
                let sc_v = data["sc"].as_str().unwrap_or("").trim();
                let th_v = data["th"].as_str().unwrap_or("auto");
                let lang_v = data["lang"].as_str().unwrap_or("");
                let cls_v = data["cls"].as_str().unwrap_or("").trim();
                effs.push(self.store.set_profile_field("firstName", json!(fn_v)));
                effs.push(self.store.set_profile_field("lastName", json!(ln_v)));
                effs.push(self.store.set_profile_field("school", json!(sc_v)));
                effs.push(self.store.set_profile_field("theme", json!(th_v)));
                if (lang_v == "fr" || lang_v == "ar") && lang_v != self.store.lang() {
                    effs.push(self.store.set_profile_field("lang", json!(lang_v)));
                }
                let prev_cid = self.active_student_class_id().unwrap_or("").to_string();
                if !cls_v.is_empty() && !self.is_admin && cls_v != prev_cid {
                    let target = format!("#/eleve/{cls_v}");
                    effs.push(self.store.set_profile_field("classId", json!(cls_v)));
                    self.navigate_to(&target, &mut effs, true);
                    effs.push(json!({ "type": "set-hash", "hash": target, "silent": true }));
                } else {
                    self.push_shell_sync(&mut effs);
                    self.render_current_route(&mut effs, "none");
                }
                let msg = if self.store.is_ar() { "تم حفظ الإعدادات" } else { "Paramètres enregistrés" };
                effs.push(json!({ "type": "toast", "message": msg, "tone": "ok" }));
            }
            Action::ExportBackup => {
                let content = self.store.export_backup(self.now_ms);
                effs.push(json!({
                    "type": "download",
                    "filename": "mathix-sauvegarde.json",
                    "content": content
                }));
                let msg = if self.store.is_ar() { "تم تحميل النسخة الاحتياطية" } else { "Sauvegarde téléchargée" };
                effs.push(json!({ "type": "toast", "message": msg, "tone": "ok" }));
            }
            Action::ResetProgress => {
                if !self.reset_armed {
                    self.reset_armed = true;
                    let msg = if self.store.is_ar() {
                        "انقر مرة أخرى على إعادة ضبط للتأكيد"
                    } else {
                        "Cliquez à nouveau sur Réinitialiser pour confirmer"
                    };
                    effs.push(json!({ "type": "toast", "message": msg, "tone": "warn" }));
                } else {
                    self.reset_armed = false;
                    let mut re = self.store.reset_all();
                    effs.append(&mut re);
                    if !self.is_admin {
                        effs.push(json!({ "type": "cloud-reset" }));
                    }
                    effs.push(json!({ "type": "dialog", "selector": "#set", "open": false }));
                    let msg = if self.store.is_ar() { "تمت إعادة ضبط التقدم" } else { "Progression réinitialisée" };
                    effs.push(json!({ "type": "toast", "message": msg, "tone": "ok" }));
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::CloudSync => {
                effs.push(json!({ "type": "cloud-sync-now" }));
            }

            // === Modals & Lightbox ===
            Action::ModalClose => {
                self.orient_state.open = false;
                self.help_open = false;
                #[cfg(feature = "admin")]
                {
                    self.admin_state.portfolio_student_id = None;
                    self.admin_state.portfolio_loading = false;
                    self.studio_state.media_target = None;
                    self.studio_state.media_pick_gallery = false;
                    self.studio_state.res_modal_ch_id = None;
                }
                self.push_shell_sync(&mut effs);
                effs.push(json!({ "type": "modal", "open": false }));
            }
            Action::ModalClosed => {
                if self.orient_state.open || self.help_open {
                    self.orient_state.open = false;
                    self.help_open = false;
                    self.push_shell_sync(&mut effs);
                }
            }
            Action::OrientTab => {
                let tab = data["otab"].as_str().unwrap_or("programme").to_string();
                self.orient_state.active_tab = tab.clone();
                for t in ["programme", "conseils", "filieres"] {
                    effs.push(json!({
                        "type": "set-attr",
                        "selector": format!(r#"{}[data-otab="{t}"]"#, action_selector(Action::OrientTab)),
                        "attr": "aria-selected",
                        "value": if t == tab { "true" } else { "false" }
                    }));
                }
                let idx_doc = self.get_doc(ORIENTATION_INDEX_PATH);
                let opath = orientation_class_path(idx_doc.as_ref(), &self.orient_state.class_id);
                let cls_doc = self.get_doc(&opath);
                let html = render_orientation_tab_content(
                    &self.orient_state,
                    idx_doc.as_ref(),
                    cls_doc.as_ref(),
                    self.store.is_ar(),
                );
                effs.push(json!({ "type": "patch", "selector": "#orient-list", "html": html, "animate": true }));
                effs.push(json!({ "type": "sound", "name": "tap" }));
            }
            Action::OrientMode => {
                if let Some(ch) = data["ch"].as_str().and_then(|s| s.parse::<u32>().ok()) {
                    let mode = data["mode"].as_str().unwrap_or("contents").to_string();
                    self.orient_state.detail_modes.insert(ch, mode.clone());
                    for m in ["contents", "capacities", "recommendations"] {
                        effs.push(json!({
                            "type": "set-attr",
                            "selector": format!(r#"{}[data-ch="{ch}"][data-mode="{m}"]"#, action_selector(Action::OrientMode)),
                            "attr": "aria-pressed",
                            "value": if m == mode { "true" } else { "false" }
                        }));
                    }
                    let idx_doc = self.get_doc(ORIENTATION_INDEX_PATH);
                    let opath = orientation_class_path(idx_doc.as_ref(), &self.orient_state.class_id);
                    let cls_doc = self.get_doc(&opath);
                    let html = render_orientation_chapter_items(cls_doc.as_ref(), ch, &mode);
                    effs.push(json!({
                        "type": "patch",
                        "selector": format!("#orient-ch-list-{ch}"),
                        "html": html,
                        "animate": true
                    }));
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                }
            }
            Action::MediaZoom => {
                let src = data["src"].as_str().unwrap_or("");
                let alt = data["alt"].as_str().unwrap_or("");
                let cap = data["cap"].as_str().unwrap_or("");
                effs.push(json!({
                    "type": "lightbox",
                    "open": true,
                    "html": render_lightbox_html(src, alt, cap)
                }));
            }
            Action::LightboxClose => {
                effs.push(json!({ "type": "lightbox", "open": false }));
            }

            // === Role Picker ===
            Action::RoleFilter => {
                let filter = data["filter"].as_str().unwrap_or("all").to_string();
                self.role_filter = filter.clone();
                for f in ["all", "lycee", "college"] {
                    effs.push(json!({
                        "type": "set-attr",
                        "selector": format!(r#"{}[data-filter="{f}"]"#, action_selector(Action::RoleFilter)),
                        "attr": "aria-pressed",
                        "value": if f == filter { "true" } else { "false" }
                    }));
                }
                let html = render_role_results(&self.classes, &self.role_filter, &self.store);
                effs.push(json!({ "type": "patch", "selector": "#role-results", "html": html, "animate": true }));
            }
            Action::PickClass => {
                if let Some(cid) = data["class"].as_str() {
                    effs.push(self.store.set_profile_field("classId", json!(cid)));
                }
            }

            // === Dashboard & Cadre ===
            Action::DashTab => {
                let tab = data["tab"].as_str().unwrap_or("cours").to_string();
                if !self.is_admin && !self.store.is_authenticated() && tab != "cours" {
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                    let tab_msg = if self.store.is_ar() {
                        "سجّل دخولك للوصول إلى الامتحانات والمسائل والأولمبياد والمباريات."
                    } else {
                        "Connectez-vous pour accéder aux Examens, Problèmes, Olympiades et Concours."
                    };
                    self.redirect_guest_to_login(tab_msg, &mut effs, true);
                    return json!({ "ok": true, "effects": effs });
                }
                let tab_rank = |t: &str| -> i32 {
                    match t {
                        "cours" => 0,
                        "examens" => 1,
                        "problemes" => 2,
                        "olympiades" => 3,
                        "concours" => 4,
                        _ => 0,
                    }
                };
                let prev_tab = if self.dash_state.active_tab.is_empty() {
                    "cours"
                } else {
                    self.dash_state.active_tab.as_str()
                };
                let prev_rank = tab_rank(prev_tab);
                let next_rank = tab_rank(&tab);
                let dir = if next_rank > prev_rank {
                    "right"
                } else if next_rank < prev_rank {
                    "left"
                } else {
                    ""
                };
                self.dash_state.active_tab = tab.clone();
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    if tab == "examens" && Self::has_examens(class_id) {
                        self.queue_exam_docs(&mut effs, class_id);
                    }
                    let next_hash = if tab == "cours" {
                        format!("#/eleve/{class_id}")
                    } else {
                        format!("#/eleve/{class_id}?tab={tab}")
                    };
                    self.current_route = Route::Dashboard { class_id: class_id.clone(), tab: tab.clone() };
                    self.current_hash = next_hash.clone();
                    effs.push(json!({ "type": "set-hash", "hash": next_hash, "silent": true }));

                    let mp = self.class_manifest_path(class_id);
                    let canon = Self::canonical_path(&mp);
                    if let Some(class_doc) = self.get_doc(&canon) {
                        let problems = if Self::has_problemes(class_id) {
                            self.get_doc(&format!("data/{class_id}/problemes/index.json"))
                        } else {
                            None
                        };
                        let exams = if Self::has_examens(class_id) {
                            self.get_doc(&format!("data/{class_id}/examen/index.json"))
                        } else {
                            None
                        };
                        let olympiads = if Self::has_olympiads(class_id) {
                            self.get_doc(&format!("data/{class_id}/olympiad/manifest.json"))
                        } else {
                            None
                        };
                        let concours = if Self::has_concours(class_id) {
                            self.get_doc("data/manifest.json")
                        } else {
                            None
                        };
                        let concours_schools = if Self::has_concours(class_id) {
                            self.get_doc("data/concours/schools.json")
                        } else {
                            None
                        };
                        let mut concours_manifests: Vec<(&str, Value)> = Vec::new();
                        if Self::has_concours(class_id) {
                            for sid in ["ensa", "ensam", "medecine"] {
                                if let Some(m) = self.get_doc(&format!("data/concours/{sid}/manifest.json")) {
                                    concours_manifests.push((sid, m));
                                }
                            }
                        }
                        let cadre = if Self::has_cadre(class_id) {
                            self.get_doc(&format!("data/{class_id}/examen/cadre_referentiel.json"))
                        } else {
                            None
                        };
                        let ddata = DashboardData {
                            class_id,
                            class_doc: &class_doc,
                            problems: problems.as_ref(),
                            exams: exams.as_ref(),
                            exam_docs: &self.effective_docs(),
                            olympiads: olympiads.as_ref(),
                            concours: concours.as_ref(),
                            concours_schools: concours_schools.as_ref(),
                            concours_manifests,
                            cadre: cadre.as_ref(),
                        };
                        let (active_tab, panel_html) = render_dashboard_panel(&ddata, &self.dash_state, &self.store);
                        for t in ["cours", "examens", "problemes", "olympiades", "concours"] {
                            effs.push(json!({
                                "type": "set-attr",
                                "selector": format!(r#"#nav-tabs {}[data-tab="{t}"]"#, action_selector(Action::DashTab)),
                                "attr": "aria-selected",
                                "value": if t == active_tab { "true" } else { "false" }
                            }));
                        }
                        effs.push(json!({
                            "type": "set-attr",
                            "selector": "#dash-panel",
                            "attr": "data-tab",
                            "value": active_tab
                        }));
                        effs.push(json!({ "type": "set-attr", "selector": "body", "attr": "data-section", "value": active_tab }));
                        effs.push(json!({
                            "type": "patch",
                            "selector": "#dash-panel",
                            "html": panel_html,
                            "animate": true,
                            "dir": dir
                        }));
                    } else {
                        self.render_current_route(&mut effs, "none");
                    }
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                }
            }
            Action::DashToggleChapter => {
                let ch = data["ch"].as_str().unwrap_or("").to_string();
                // Rien n'est déplié par défaut : sans choix de l'élève, aucun chapitre ouvert.
                let prev_open = self.dash_state.open_chapter_id.clone().unwrap_or_default();
                let next_open = if prev_open == ch { String::new() } else { ch };
                self.dash_state.open_chapter_id = Some(next_open.clone());
                if !prev_open.is_empty() && prev_open != next_open {
                    effs.push(json!({
                        "type": "set-class",
                        "selector": format!(r#".ch[data-ch-id="{prev_open}"]"#),
                        "class": "open",
                        "on": false
                    }));
                    effs.push(json!({
                        "type": "set-attr",
                        "selector": format!(r#"{}[data-ch="{prev_open}"]"#, action_selector(Action::DashToggleChapter)),
                        "attr": "aria-expanded",
                        "value": "false"
                    }));
                }
                if !next_open.is_empty() {
                    effs.push(json!({
                        "type": "set-class",
                        "selector": format!(r#".ch[data-ch-id="{next_open}"]"#),
                        "class": "open",
                        "on": true
                    }));
                    effs.push(json!({
                        "type": "set-attr",
                        "selector": format!(r#"{}[data-ch="{next_open}"]"#, action_selector(Action::DashToggleChapter)),
                        "attr": "aria-expanded",
                        "value": "true"
                    }));
                }
                self.push_shell_sync(&mut effs);
            }
            Action::ProbTheme => {
                let theme = data["theme"].as_str().unwrap_or("").to_string();
                if !theme.is_empty() && self.dash_state.prob_theme == theme {
                    self.dash_state.prob_theme.clear();
                } else {
                    self.dash_state.prob_theme = theme;
                }
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let probs = self.get_doc(&format!("data/{class_id}/problemes/index.json"));
                    let html = render_problems_view(class_id, probs.as_ref(), &self.dash_state, &self.store);
                    effs.push(json!({ "type": "patch", "selector": "#prob-view", "html": html }));
                    self.push_shell_sync(&mut effs);
                }
            }
            Action::ProbDiff => {
                let diff = data["diff"].as_str().unwrap_or("").to_string();
                if !diff.is_empty() && self.dash_state.prob_diff == diff {
                    self.dash_state.prob_diff.clear();
                } else {
                    self.dash_state.prob_diff = diff;
                }
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let probs = self.get_doc(&format!("data/{class_id}/problemes/index.json"));
                    let html = render_problems_view(class_id, probs.as_ref(), &self.dash_state, &self.store);
                    effs.push(json!({ "type": "patch", "selector": "#prob-view", "html": html }));
                }
            }
            Action::ProbStatus => {
                let status = data["status"].as_str().unwrap_or("").to_string();
                if self.dash_state.prob_status == status {
                    self.dash_state.prob_status.clear();
                } else {
                    self.dash_state.prob_status = status;
                }
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let probs = self.get_doc(&format!("data/{class_id}/problemes/index.json"));
                    let html = render_problems_view(class_id, probs.as_ref(), &self.dash_state, &self.store);
                    effs.push(json!({ "type": "patch", "selector": "#prob-view", "html": html }));
                }
            }
            Action::ProbReset => {
                self.dash_state.prob_theme.clear();
                self.dash_state.prob_diff.clear();
                self.dash_state.prob_status.clear();
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let probs = self.get_doc(&format!("data/{class_id}/problemes/index.json"));
                    let html = render_problems_view(class_id, probs.as_ref(), &self.dash_state, &self.store);
                    effs.push(json!({ "type": "patch", "selector": "#prob-view", "html": html }));
                    self.push_shell_sync(&mut effs);
                }
            }
            Action::ExamFilter => {
                let filter = data["filter"].as_str().unwrap_or("").to_string();
                self.dash_state.exam_filter = filter.clone();
                self.dash_state.exam_open.clear();
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    for f in ["", "themes", "simulations"] {
                        effs.push(json!({
                            "type": "set-attr",
                            "selector": format!(r#"{}[data-filter="{f}"]"#, action_selector(Action::ExamFilter)),
                            "attr": "aria-pressed",
                            "value": if f == filter { "true" } else { "false" }
                        }));
                    }
                    let exams = self.get_doc(&format!("data/{class_id}/examen/index.json"));
                    let res_html = render_exams_results(class_id, exams.as_ref(), &self.effective_docs(), &self.dash_state, &self.store);
                    effs.push(json!({ "type": "patch", "selector": "#exam-results", "html": res_html }));
                    self.push_shell_sync(&mut effs);
                }
            }
            Action::ExamOpen => {
                // Accordéon : une seule entrée ouverte ; re-cliquer l'entrée ouverte la referme.
                let key = data["key"].as_str().unwrap_or("").to_string();
                if let Route::Dashboard { .. } = self.current_route {
                    let cur = exam_acc_open(&self.dash_state);
                    let next = if key == cur { String::new() } else { key };
                    self.dash_state.exam_open = if next.is_empty() { "-".into() } else { next.clone() };
                    for (k, on) in [(cur, false), (next, true)] {
                        if k.is_empty() {
                            continue;
                        }
                        let sel = format!(r#"#exam-results .acc[data-acc="{k}"]"#);
                        effs.push(json!({ "type": "set-class", "selector": sel, "class": "open", "on": on }));
                        effs.push(json!({
                            "type": "set-attr",
                            "selector": format!("{sel} > .acc-hd"),
                            "attr": "aria-expanded",
                            "value": if on { "true" } else { "false" }
                        }));
                    }
                }
            }
            Action::OlyScope => {
                let scope = data["scope"].as_str().unwrap_or("").to_string();
                if !scope.is_empty() && self.dash_state.oly_scope == scope {
                    self.dash_state.oly_scope.clear();
                } else {
                    self.dash_state.oly_scope = scope;
                }
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let oly = self.get_doc(&format!("data/{class_id}/olympiad/manifest.json"));
                    // Clear selected year if it no longer has a matching item in the new scope
                    if !self.dash_state.oly_year.is_empty() && !self.dash_state.oly_scope.is_empty() {
                        let has_match = oly
                            .as_ref()
                            .and_then(|d| d.get("items").or_else(|| d.get("olympiads")))
                            .and_then(Value::as_array)
                            .map(|arr| {
                                arr.iter().any(|it| {
                                    let yr = it.get("year")
                                        .and_then(|v| v.as_u64().map(|y| y.to_string()).or_else(|| v.as_str().map(|s| s.to_string())))
                                        .unwrap_or_default();
                                    let sc = it.get("badge")
                                        .or_else(|| it.get("stage"))
                                        .or_else(|| it.get("phase"))
                                        .and_then(Value::as_str)
                                        .unwrap_or("")
                                        .trim()
                                        .to_lowercase();
                                    yr == self.dash_state.oly_year && sc == self.dash_state.oly_scope
                                })
                            })
                            .unwrap_or(false);
                        if !has_match {
                            self.dash_state.oly_year.clear();
                        }
                    }
                    let html = render_olympiads_view(class_id, oly.as_ref(), &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#oly-view", "html": html }));
                }
            }
            Action::OlyYear => {
                let yr = data["year"].as_str().unwrap_or("").to_string();
                if !yr.is_empty() && self.dash_state.oly_year == yr {
                    self.dash_state.oly_year.clear();
                } else {
                    self.dash_state.oly_year = yr;
                }
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let oly = self.get_doc(&format!("data/{class_id}/olympiad/manifest.json"));
                    let html = render_olympiads_view(class_id, oly.as_ref(), &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#oly-view", "html": html }));
                }
            }
            Action::OlySort => {
                self.dash_state.oly_asc = !self.dash_state.oly_asc;
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let oly = self.get_doc(&format!("data/{class_id}/olympiad/manifest.json"));
                    let html = render_olympiads_view(class_id, oly.as_ref(), &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#oly-view", "html": html }));
                }
            }
            Action::OlyReset => {
                self.dash_state.oly_scope.clear();
                self.dash_state.oly_year.clear();
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let oly = self.get_doc(&format!("data/{class_id}/olympiad/manifest.json"));
                    let html = render_olympiads_view(class_id, oly.as_ref(), &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#oly-view", "html": html }));
                }
            }
            Action::ConcSchool => {
                let school = if !value.trim().is_empty() {
                    value.trim().to_string()
                } else {
                    data["school"].as_str().unwrap_or("ensa").to_string()
                };
                self.dash_state.conc_school = school;
                self.dash_state.conc_theme.clear();
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let mp = self.class_manifest_path(class_id);
                    if let Some(class_doc) = self.get_doc(&mp) {
                        let concours = self.get_doc("data/manifest.json");
                        let concours_schools = self.get_doc("data/concours/schools.json");
                        let mut concours_manifests: Vec<(&str, Value)> = Vec::new();
                        for sid in ["ensa", "ensam", "medecine"] {
                            if let Some(m) = self.get_doc(&format!("data/concours/{sid}/manifest.json")) {
                                concours_manifests.push((sid, m));
                            }
                        }
                        let dd = DashboardData {
                            class_id,
                            class_doc: &class_doc,
                            problems: None,
                            exams: None,
                            exam_docs: &self.effective_docs(),
                            olympiads: None,
                            concours: concours.as_ref(),
                            concours_schools: concours_schools.as_ref(),
                            concours_manifests,
                            cadre: None,
                        };
                        let active_sid = active_concours_school_id(&dd, &self.dash_state);
                        for sid in ["ensa", "ensam", "medecine"] {
                            effs.push(json!({
                                "type": "set-attr",
                                "selector": format!(r#".cc-school-tab[data-school="{sid}"]"#),
                                "attr": "aria-selected",
                                "value": if sid == active_sid { "true" } else { "false" }
                            }));
                        }
                        let body_html = render_concours_body(&dd, &self.dash_state, &self.store);
                        effs.push(json!({ "type": "set-attr", "selector": "#conc-body", "attr": "data-school", "value": active_sid }));
                        effs.push(json!({ "type": "patch", "selector": "#conc-body", "html": body_html }));
                        effs.push(json!({ "type": "sound", "name": "tap" }));
                    }
                }
            }
            Action::ConcKind => {
                let kind = data["kind"].as_str().unwrap_or("").to_string();
                self.dash_state.conc_kind = kind.clone();
                if kind == "annales" {
                    self.dash_state.conc_theme.clear();
                }
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let mp = self.class_manifest_path(class_id);
                    if let Some(class_doc) = self.get_doc(&mp) {
                        for k in ["", "annales", "themes", "simulation"] {
                            effs.push(json!({
                                "type": "set-attr",
                                "selector": format!(r#"{}[data-kind="{k}"]"#, action_selector(Action::ConcKind)),
                                "attr": "aria-pressed",
                                "value": if k == kind { "true" } else { "false" }
                            }));
                        }
                        let concours = self.get_doc("data/manifest.json");
                        let concours_schools = self.get_doc("data/concours/schools.json");
                        let mut concours_manifests: Vec<(&str, Value)> = Vec::new();
                        for sid in ["ensa", "ensam", "medecine"] {
                            if let Some(m) = self.get_doc(&format!("data/concours/{sid}/manifest.json")) {
                                concours_manifests.push((sid, m));
                            }
                        }
                        let dd = DashboardData {
                            class_id,
                            class_doc: &class_doc,
                            problems: None,
                            exams: None,
                            exam_docs: &self.effective_docs(),
                            olympiads: None,
                            concours: concours.as_ref(),
                            concours_schools: concours_schools.as_ref(),
                            concours_manifests,
                            cadre: None,
                        };
                        let res_html = render_concours_results(&dd, &self.dash_state, &self.store);
                        effs.push(json!({ "type": "patch", "selector": "#conc-results", "html": res_html }));
                    }
                }
            }
            Action::CadreDomain => {
                let dom = data["domain"].as_str().unwrap_or("").to_string();
                if !dom.is_empty() && self.dash_state.cadre_domain == dom {
                    self.dash_state.cadre_domain.clear();
                } else {
                    self.dash_state.cadre_domain = dom;
                }
                self.render_current_route(&mut effs, "none");
            }
            Action::CadreStatus => {
                let st = data["status"].as_str().unwrap_or("").to_string();
                if !st.is_empty() && self.dash_state.cadre_status == st {
                    self.dash_state.cadre_status.clear();
                } else {
                    self.dash_state.cadre_status = st;
                }
                self.render_current_route(&mut effs, "none");
            }
            Action::CadreReset => {
                self.dash_state.cadre_domain.clear();
                self.dash_state.cadre_status.clear();
                self.render_current_route(&mut effs, "none");
            }
            Action::CadreToggle => {
                if let Route::Cadre { ref class_id } = self.current_route.clone() {
                    let sid = data["skill"].as_str().unwrap_or("");
                    let (_on, se) = self.store.toggle_skill_mastered(class_id, sid);
                    effs.push(se);
                    self.render_current_route(&mut effs, "none");
                }
            }

            // === Revision / Problems ===
            Action::RevJump => {
                self.rev_state.toc_open = false;
                effs.push(json!({ "type": "popover-hide", "selector": "#toc" }));
                if let Some(t) = data["target"].as_str() {
                    effs.push(json!({ "type": "scroll-to", "selector": t }));
                }
            }
            Action::RevTheme => {
                let th = data["lesTheme"].as_str().unwrap_or("auto");
                effs.push(self.store.set_profile_field("theme", json!(th)));
                self.push_shell_sync(&mut effs);
                self.push_rev_theme_sync(&mut effs);
            }
            Action::RevZoom => {
                let delta = data["delta"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                self.rev_state.zoom = (self.rev_state.zoom + delta).clamp(80, 140);
                let z = format!("{}%", self.rev_state.zoom);
                // Même mécanisme que les exercices : échelle du contenu (texte, formules,
                // espacements), appliquée tout de suite, sans re-rendu, et mémorisée.
                let f = format!("{:.2}", self.rev_state.zoom as f64 / 100.0);
                effs.push(json!({ "type": "set-style", "selector": "#les", "prop": "--les-zoom", "value": f }));
                effs.push(json!({ "type": "patch", "selector": "#les-zoom-val", "html": z }));
                effs.push(json!({ "type": "set-attr", "selector": "#btn-zoom-out", "attr": "disabled", "value": if self.rev_state.zoom <= 80 { json!("") } else { Value::Null } }));
                effs.push(json!({ "type": "set-attr", "selector": "#btn-zoom-in", "attr": "disabled", "value": if self.rev_state.zoom >= 140 { json!("") } else { Value::Null } }));
                effs.push(self.store.set_profile_field("revZoom", json!(self.rev_state.zoom)));
                effs.push(json!({ "type": "fit-math", "selector": "#les" }));
            }
            Action::RevSeyes => {
                self.rev_state.seyes = !self.rev_state.seyes;
                let is_problem = self.rev_state.chapter_id == "problemes";
                let paper = if self.rev_state.seyes && !is_problem { "seyes" } else { "plain" };
                effs.push(json!({ "type": "set-attr", "selector": "#les", "attr": "data-paper", "value": paper }));
                effs.push(json!({ "type": "set-attr", "selector": action_selector(Action::RevSeyes), "attr": "aria-checked", "value": if self.rev_state.seyes { "true" } else { "false" } }));
            }
            Action::RevToggleAll => {
                self.rev_state.all_open = !self.rev_state.all_open;
                effs.push(json!({ "type": "toggle-all-details", "open": self.rev_state.all_open }));
                let lbl = if self.store.is_ar() {
                    if self.rev_state.all_open { "طي الكل" } else { "توسيع الكل" }
                } else if self.rev_state.all_open {
                    "Tout replier"
                } else {
                    "Tout déplier"
                };
                effs.push(json!({ "type": "patch", "selector": format!("{} span", action_selector(Action::RevToggleAll)), "html": lbl }));
            }
            Action::RevToggleBlanks => {
                self.rev_state.all_blanks = !self.rev_state.all_blanks;
                effs.push(json!({ "type": "set-class", "selector": "#les", "class": "reveal-all-blanks", "on": self.rev_state.all_blanks }));
                let cid = self.rev_state.class_id.clone();
                let chid = self.rev_state.chapter_id.clone();
                let p = self.rev_state.path.clone();
                self.push_revision_blanks_sync(&mut effs, &cid, &chid, &p);
                effs.push(json!({ "type": "toggle-all-blanks", "revealed": self.rev_state.all_blanks }));
                let lbl = if self.store.is_ar() {
                    if self.rev_state.all_blanks { "إخفاء الفراغات" } else { "إظهار الفراغات" }
                } else if self.rev_state.all_blanks {
                    "Masquer les blancs"
                } else {
                    "Révéler les blancs"
                };
                effs.push(json!({ "type": "patch", "selector": format!("{} span", action_selector(Action::RevToggleBlanks)), "html": lbl }));
            }
            Action::RevPrint => {
                effs.push(json!({ "type": "print" }));
            }
            Action::ExoPrint => {
                effs.push(json!({ "type": "popover-hide", "selector": "#exo-menu" }));
                let (kind, key) = match &self.current_route {
                    Route::ExamDetail { path, .. } => ("exam", path.clone()),
                    Route::ExerciseDetail { class_id, chapter_id, .. } => ("exercise", format!("{class_id}/{chapter_id}")),
                    _ => ("exercise", String::new()),
                };
                self.print_state.open_for(kind, &key);
                if self.print_state.scope == "all"
                    && let Route::ExerciseDetail { ref class_id, ref chapter_id, .. } = self.current_route.clone() {
                        self.queue_chapter_exercises(&mut effs, class_id, chapter_id);
                    }
                self.push_print_modal_effects(&mut effs, true);
            }
            Action::PrintOpt => {
                let opt = data["opt"].as_str().unwrap_or("");
                // Un champ de saisie porte sa valeur, un bouton la donne dans `data-val`.
                let val = data["val"].as_str().unwrap_or(value);
                let before = self.print_state.saved();
                if opt == "exercise" {
                    let nums: Vec<u64> = self.build_print_context().map(|c| c.entries.iter().map(|e| e.num).collect()).unwrap_or_default();
                    if let Ok(num) = val.parse() {
                        self.print_state.exercise_range = toggle_exercise(&self.print_state.exercise_range, num, &nums);
                    }
                } else {
                    self.print_state.apply_option(opt, val, PrintStudioState::is_toggle(opt).then_some(checked));
                }
                self.keep_print_settings(&mut effs, &before);
                if opt == "scope" && self.print_state.scope == "all"
                    && let Route::ExerciseDetail { ref class_id, ref chapter_id, .. } = self.current_route.clone() {
                        self.queue_chapter_exercises(&mut effs, class_id, chapter_id);
                    }
                if self.print_state.open {
                    if PrintStudioState::is_text(opt) {
                        self.push_print_text_effects(&mut effs);
                    } else {
                        self.push_print_modal_effects(&mut effs, false);
                    }
                }
            }
            Action::PrintPreset => {
                let before = self.print_state.saved();
                self.print_state.apply_preset(data["preset"].as_str().unwrap_or(""));
                self.keep_print_settings(&mut effs, &before);
                if self.print_state.open {
                    self.push_print_modal_effects(&mut effs, false);
                }
            }
            Action::PrintNav => {
                let pages = data["pages"].as_u64().map(|n| n.min(999) as u32);
                self.print_state.go_to(data["to"].as_str().unwrap_or(""), pages);
                if self.print_state.open {
                    self.push_print_page_effect(&mut effs);
                }
            }
            Action::PrintTogglePv => {
                self.print_state.mobile_preview = !self.print_state.mobile_preview;
                if self.print_state.open {
                    self.push_print_modal_effects(&mut effs, false);
                }
            }
            Action::PrintClose => {
                self.print_state.open = false;
                self.print_state.exercise_range.clear();
                effs.push(json!({ "type": "dialog", "selector": "#print-dlg", "open": false }));
            }
            Action::PrintClosed => {
                self.print_state.open = false;
                self.print_state.exercise_range.clear();
            }
            Action::PrintConfirm => {
                if let Some(ctx) = self.build_print_context() {
                    let html = render_print_job(&ctx, &self.print_state);
                    self.print_state.open = false;
                    effs.push(json!({ "type": "dialog", "selector": "#print-dlg", "open": false }));
                    effs.push(json!({
                        "type": "print-document",
                        "html": html,
                        "widthMm": self.print_state.sheet().text_width()
                    }));
                }
            }
            Action::RevMarkDone => {
                let cid = self.rev_state.class_id.clone();
                let chid = self.rev_state.chapter_id.clone();
                let p = self.rev_state.path.clone();
                self.rev_state.last_activity_at = self.now_ms;
                let mut sig = self.store.revision_signals(&cid, &chid, &p);
                sig.manual_done = true;
                let dom_opt = if self.rev_state.dom_blank_counts.is_empty() { None } else { Some(&self.rev_state.dom_blank_counts) };
                let (blanks_worked, blanks_total, blanks_pct, tooltip) = if let Some(doc) = self.get_doc(&p) {
                    let topo = json_engine::pedagogy::extract_sheet_topology(&doc, &p, dom_opt);
                    let revealed = self.store.revealed_blanks_for_sheet(&cid, &chid, &p);
                    let a = json_engine::pedagogy::evaluate_revision_progress(&topo, &sig, &revealed, 100);
                    (a.blanks_worked, a.blanks_total, a.blanks_weighted_pct, a.summary_tooltip)
                } else {
                    (0, 0, 100, "Progression réelle : 100 %".to_string())
                };
                let mut re = self.store.save_revision_brain_state(&cid, &chid, &p, &sig, blanks_total, 100, self.now_ms);
                effs.append(&mut re);
                Self::push_revision_progress_effects(&mut effs, 100, blanks_pct, "maitrise", &tooltip);
                effs.push(json!({ "type": "sound", "name": "ok" }));
                let remaining = blanks_total.saturating_sub(blanks_worked);
                let msg = if blanks_total > 0 && remaining == 0 {
                    "Fiche maîtrisée à 100 % — tous les blancs ont été travaillés !".to_string()
                } else if remaining > 0 {
                    format!("Fiche marquée à 100 % · {remaining} blanc{} reste{} à tester en rappel actif.",
                        if remaining > 1 { "s" } else { "" },
                        if remaining > 1 { "nt" } else { "" })
                } else {
                    "Fiche marquée comme lue à 100 % !".to_string()
                };
                effs.push(json!({ "type": "toast", "message": msg, "tone": "ok" }));
            }
            Action::RevToggleBlock => {
                let blk_idx = data["blkIdx"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                if blk_idx > 0 && !self.rev_state.class_id.is_empty() {
                    self.rev_state.last_activity_at = self.now_ms;
                    let cid = self.rev_state.class_id.clone();
                    let chid = self.rev_state.chapter_id.clone();
                    let p = self.rev_state.path.clone();
                    let mut sig = self.store.revision_signals(&cid, &chid, &p);
                    if sig.opened_blocks.insert(blk_idx) {
                        let dom_opt = if self.rev_state.dom_blank_counts.is_empty() { None } else { Some(&self.rev_state.dom_blank_counts) };
                        if let Some(doc) = self.get_doc(&p) {
                            let topo = json_engine::pedagogy::extract_sheet_topology(&doc, &p, dom_opt);
                            let revealed = self.store.revealed_blanks_for_sheet(&cid, &chid, &p);
                            let prev_pct = self.store.revision_pct(&cid, &chid, Some(&p));
                            let a = json_engine::pedagogy::evaluate_revision_progress(&topo, &sig, &revealed, prev_pct);
                            let mut se = self.store.save_revision_brain_state(&cid, &chid, &p, &sig, a.blanks_total, a.pct, self.now_ms);
                            effs.append(&mut se);
                            Self::push_revision_progress_effects(
                                &mut effs,
                                a.pct,
                                a.blanks_weighted_pct,
                                a.mastery_stage,
                                &a.summary_tooltip,
                            );
                        }
                    }
                }
            }
            Action::RevSyncDom => {
                if let Some(raw) = data["blankCounts"].as_str()
                    && let Ok(parsed) = serde_json::from_str::<Value>(raw)
                        && let Some(obj) = parsed.as_object() {
                            self.rev_state.dom_blank_counts.clear();
                            for (k, v) in obj {
                                if let (Ok(bi), Some(cnt)) = (k.parse::<usize>(), v.as_u64())
                                    && cnt > 0 {
                                        self.rev_state.dom_blank_counts.insert(bi, cnt as usize);
                                    }
                            }
                            let _ = self.recompute_revision_progress(&mut effs, true, false);
                        }
            }
            Action::FocusNavBlock => {
                let blk_idx = data["blkIdx"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                if let Some(doc) = self.get_doc(&self.rev_state.path)
                    && open_focus_for_block(&doc, blk_idx, &mut self.rev_state, &self.root_prefix) {
                        self.rev_state.last_activity_at = self.now_ms;
                        let cid = self.rev_state.class_id.clone();
                        let chid = self.rev_state.chapter_id.clone();
                        let p = self.rev_state.path.clone();
                        if blk_idx > 0 && !cid.is_empty() {
                            let mut sig = self.store.revision_signals(&cid, &chid, &p);
                            let changed = sig.focus_blocks.insert(blk_idx) | sig.opened_blocks.insert(blk_idx);
                            if changed {
                                let dom_opt = if self.rev_state.dom_blank_counts.is_empty() { None } else { Some(&self.rev_state.dom_blank_counts) };
                                let topo = json_engine::pedagogy::extract_sheet_topology(&doc, &p, dom_opt);
                                let revealed = self.store.revealed_blanks_for_sheet(&cid, &chid, &p);
                                let prev_pct = self.store.revision_pct(&cid, &chid, Some(&p));
                                let a = json_engine::pedagogy::evaluate_revision_progress(&topo, &sig, &revealed, prev_pct);
                                let mut se = self.store.save_revision_brain_state(&cid, &chid, &p, &sig, a.blanks_total, a.pct, self.now_ms);
                                effs.append(&mut se);
                                Self::push_revision_progress_effects(
                                    &mut effs,
                                    a.pct,
                                    a.blanks_weighted_pct,
                                    a.mastery_stage,
                                    &a.summary_tooltip,
                                );
                            }
                        }
                        if action == Action::FocusNavBlock {
                            effs.push(json!({ "type": "sound", "name": "tap" }));
                        }
                        self.push_focus_dialog_effects(&mut effs);
                    }
            }
            Action::FocusPrev => {
                if self.rev_state.focus_step_mode && self.rev_state.focus_idx > 0 {
                    self.rev_state.focus_idx -= 1;
                    self.rev_state.last_activity_at = self.now_ms;
                    self.push_focus_dialog_effects(&mut effs);
                }
            }
            Action::FocusNext => {
                if self.rev_state.focus_step_mode
                    && self.rev_state.focus_idx + 1 < self.rev_state.focus_steps.len()
                {
                    self.rev_state.focus_idx += 1;
                    self.rev_state.last_activity_at = self.now_ms;
                    self.push_focus_dialog_effects(&mut effs);
                }
            }
            Action::FocusGoto => {
                if let Some(idx) = data["idx"].as_str().and_then(|s| s.parse::<usize>().ok())
                    && idx < self.rev_state.focus_steps.len() {
                        self.rev_state.focus_idx = idx;
                        self.rev_state.focus_step_mode = true;
                        self.rev_state.last_activity_at = self.now_ms;
                        self.push_focus_dialog_effects(&mut effs);
                    }
            }
            Action::FocusToggleMode => {
                if self.rev_state.focus_steps.len() > 1 {
                    self.rev_state.focus_step_mode = !self.rev_state.focus_step_mode;
                    if self.rev_state.focus_step_mode && self.rev_state.focus_idx >= self.rev_state.focus_steps.len() {
                        self.rev_state.focus_idx = 0;
                    }
                    self.push_focus_dialog_effects(&mut effs);
                }
            }
            Action::FocusClose => {
                self.rev_state.focus_open = false;
                effs.push(json!({ "type": "dialog", "selector": "#focus-dlg", "open": false }));
            }
            Action::FocusClosed => {
                self.rev_state.focus_open = false;
            }
            Action::ToggleBlank => {
                let bid = data["bid"].as_str().unwrap_or("");
                let revealed = data["revealed"].as_str() == Some("true");
                if !bid.is_empty() && !self.rev_state.class_id.is_empty() {
                    self.rev_state.last_activity_at = self.now_ms;
                    let cid = self.rev_state.class_id.clone();
                    let chid = self.rev_state.chapter_id.clone();
                    let p = self.rev_state.path.clone();
                    effs.push(self.store.set_blank_revealed(&cid, &chid, bid, revealed, self.now_ms));

                    if revealed {
                        let dt_ms = if self.rev_state.last_blank_at > 0 {
                            Some(self.now_ms.saturating_sub(self.rev_state.last_blank_at))
                        } else {
                            None
                        };
                        self.rev_state.last_blank_at = self.now_ms;
                        let mut sig = self.store.revision_signals(&cid, &chid, &p);
                        sig.record_blank_reveal(bid, dt_ms);
                        // Enregistre aussi le bloc parent comme exploré si le blanc y appartient (`b:<hash>:<blk>:<idx>`)
                        if let Some(blk_idx) = bid.split(':').nth(2).and_then(|s| s.parse::<usize>().ok())
                            && blk_idx > 0 {
                                sig.opened_blocks.insert(blk_idx);
                            }
                        let dom_opt = if self.rev_state.dom_blank_counts.is_empty() { None } else { Some(&self.rev_state.dom_blank_counts) };
                        if let Some(doc) = self.get_doc(&p) {
                            let topo = json_engine::pedagogy::extract_sheet_topology(&doc, &p, dom_opt);
                            let rev_set = self.store.revealed_blanks_for_sheet(&cid, &chid, &p);
                            let prev_pct = self.store.revision_pct(&cid, &chid, Some(&p));
                            let a = json_engine::pedagogy::evaluate_revision_progress(&topo, &sig, &rev_set, prev_pct);
                            let mut se = self.store.save_revision_brain_state(&cid, &chid, &p, &sig, a.blanks_total, a.pct, self.now_ms);
                            effs.append(&mut se);
                            Self::push_revision_progress_effects(
                                &mut effs,
                                a.pct,
                                a.blanks_weighted_pct,
                                a.mastery_stage,
                                &a.summary_tooltip,
                            );
                            let crossed = (prev_pct < 50 && a.pct >= 50)
                                || (prev_pct < 80 && a.pct >= 80)
                                || (prev_pct < 100 && a.pct >= 100);
                            effs.push(json!({ "type": "sound", "name": if crossed { "ok" } else { "tap" } }));
                        }
                    }
                    self.push_revision_blanks_sync(&mut effs, &cid, &chid, &p);
                }
            }

            Action::BlankChoices => {
                // Trou « à choix » : l'attendu, des leurres plausibles, un ordre stable par trou.
                let bid = data["bid"].as_str().unwrap_or("").to_string();
                let expected = data["expected"].as_str().unwrap_or("");
                let math = data["math"].as_str() == Some("1");
                let pool: Vec<String> = data["pool"]
                    .as_str()
                    .and_then(|p| serde_json::from_str::<Vec<String>>(p).ok())
                    .unwrap_or_default();
                let complex = self.rev_state.path.contains("complexe");
                let seed = bid.bytes().fold(1469598103934665603u64, |h, b| (h ^ u64::from(b)).wrapping_mul(1099511628211));
                let options = math_engine::blank::blank_choices(expected, &pool, math, complex, 3, seed);
                effs.push(json!({ "type": "blank-choices", "bid": bid, "math": math, "options": options }));
            }
            Action::CheckBlank => {
                // Récupération active : l'élève propose, le moteur juge et qualifie l'écart.
                // Juste → trou trouvé ; premier écart → indice ciblé ; second → réponse donnée.
                let bid = data["bid"].as_str().unwrap_or("").to_string();
                let answer = data["answer"].as_str().unwrap_or("");
                let expected = data["expected"].as_str().unwrap_or("");
                if !bid.is_empty() && !expected.is_empty() && !answer.trim().is_empty() {
                    use math_engine::blank::{check_blank_answer, BlankVerdict};
                    self.rev_state.last_activity_at = self.now_ms;
                    let verdict = check_blank_answer(answer, expected);
                    let (state, hint) = if verdict == BlankVerdict::Exact {
                        self.rev_state.blank_misses.remove(&bid);
                        ("ok", String::new())
                    } else {
                        let misses = self.rev_state.blank_misses.entry(bid.clone()).or_insert(0);
                        *misses = misses.saturating_add(1);
                        if *misses >= 2 {
                            ("given", "Voici la réponse : compare-la à la tienne.".to_string())
                        } else {
                            let swapped = answer.replace("Re", "\u{1}").replace("Im", "Re").replace('\u{1}', "Im");
                            let re_im = (answer.contains("Re") || answer.contains("Im"))
                                && math_engine::blank::check_blank_answer(&swapped, expected) == BlankVerdict::Exact;
                            let hint = if re_im {
                                "Partie réelle et partie imaginaire sont inversées : relis la définition."
                            } else {
                                Self::blank_hint(verdict, expected)
                            };
                            ("retry", hint.to_string())
                        }
                    };
                    effs.push(json!({
                        "type": "blank-verdict",
                        "bid": bid,
                        "state": state,
                        "verdict": verdict.as_str(),
                        "hint": hint,
                    }));
                    effs.push(json!({ "type": "sound", "name": if state == "ok" { "ok" } else { "tap" } }));
                }
            }

            // === Exercises & Exams ===
            Action::ExoZoom => {
                let delta = data["delta"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                self.exo_state.zoom = (self.exo_state.zoom + delta).clamp(80, 140);
                let z = format!("{}%", self.exo_state.zoom);
                // Échelle de toute la feuille (texte, formules, marges) : les tailles en rem suivent.
                let f = format!("{:.2}", self.exo_state.zoom as f64 / 100.0);
                effs.push(json!({ "type": "set-style", "selector": "#exo", "prop": "--exo-zoom", "value": f }));
                effs.push(json!({ "type": "patch", "selector": "#exo-zoom-val", "html": z }));
                effs.push(json!({ "type": "set-attr", "selector": "#exo-zoom-out", "attr": "disabled", "value": if self.exo_state.zoom <= 80 { json!("") } else { Value::Null } }));
                effs.push(json!({ "type": "set-attr", "selector": "#exo-zoom-in", "attr": "disabled", "value": if self.exo_state.zoom >= 140 { json!("") } else { Value::Null } }));
                effs.push(self.store.set_profile_field("exoZoom", json!(self.exo_state.zoom)));
                effs.push(json!({ "type": "fit-math", "selector": "#exo" }));
            }
            Action::ExoPoints => {
                self.exo_state.show_pts = !self.exo_state.show_pts;
                let on = self.exo_state.show_pts;
                effs.push(json!({ "type": "set-attr", "selector": "#exo", "attr": "data-pts", "value": if on { "on" } else { "off" } }));
                effs.push(json!({ "type": "set-attr", "selector": action_selector(Action::ExoPoints), "attr": "aria-checked", "value": if on { "true" } else { "false" } }));
                effs.push(self.store.set_profile_field("exoPts", json!(on)));
            }
            Action::ExoPaper => {
                self.exo_state.grid_paper = !self.exo_state.grid_paper;
                let paper = if self.exo_state.grid_paper { "seyes" } else { "plain" };
                effs.push(json!({ "type": "set-attr", "selector": "#exo", "attr": "data-paper", "value": paper }));
                effs.push(json!({ "type": "set-attr", "selector": action_selector(Action::ExoPaper), "attr": "aria-checked", "value": if self.exo_state.grid_paper { "true" } else { "false" } }));
                effs.push(self.store.set_profile_field("exoPaper", json!(self.exo_state.grid_paper)));
            }
            Action::ExoToggleAllHints => {
                self.exo_state.all_hints = !self.exo_state.all_hints;
                if self.exo_state.all_hints {
                    self.exo_state.hints_all_used = true;
                }
                self.exo_state.open_hints.clear();
                effs.push(json!({ "type": "popover-hide", "selector": "#exo-menu" }));
                effs.push(json!({ "type": "sound", "name": "tap" }));
                self.render_current_route(&mut effs, "none");
            }
            Action::ExoToggleHint => {
                let target = data["target"].as_str().unwrap_or("").to_string();
                // `open_hints` retient les exceptions à « tout afficher ».
                if !self.exo_state.open_hints.remove(&target) {
                    self.exo_state.hints_seen.insert(target.clone());
                    self.exo_state.open_hints.insert(target.clone());
                }
                let ouvert = self.exo_state.all_hints ^ self.exo_state.open_hints.contains(&target);
                effs.extend(crate::views::indice::bascule(&target, ouvert));
            }
            Action::ExoOpenEval => {
                // « all » : pied d'une épreuve complète, l'auto-évaluation vaut pour tous ses exercices.
                self.exo_state.pending_eval_idx = match data["evalIdx"].as_str() {
                    Some("all") => usize::MAX,
                    v => v.and_then(|s| s.parse::<usize>().ok()).unwrap_or(0),
                };
                let sec = self.exo_state.elapsed_sec;
                let dur = crate::html::fmt_time(sec);
                let is_ar = self.store.is_ar();
                let time_lbl = if is_ar { "الوقت المستغرق" } else { "Temps passé" };
                let time_txt = format!("{time_lbl} : {dur}");
                let tone = eval_duration_tone(sec);
                effs.push(json!({
                    "type": "open-eval",
                    "timeText": time_txt,
                    "timeLabel": time_lbl,
                    "duration": dur,
                    "elapsedSec": sec,
                    "tone": tone,
                }));
            }
            Action::EvalSave => {
                let level = data["lv"].as_str().unwrap_or("medium");
                match self.current_route.clone() {
                    Route::ExerciseDetail { class_id, chapter_id, ex_path } => {
                        let ex_id = self.get_doc(&ex_path).and_then(|d| d["id"].as_str().map(|s| s.to_string())).unwrap_or(ex_path);
                        let mut p = Map::new();
                        p.insert("evaluated".into(), json!(level));
                        p.insert("durationSec".into(), json!(self.exo_state.elapsed_sec));
                        self.insert_hint_usage(&mut p, "ex0-p");
                        let mut se = self.store.set_exercise(&class_id, &chapter_id, &ex_id, p, self.now_ms);
                        effs.append(&mut se);
                    }
                    Route::ExamDetail { class_id, path, theme, ex: ex_param } => {
                        if let Some(exam) = self.get_doc(&path) {
                            let exam_id = exam["id"].as_str().unwrap_or("exam");
                            let exam_ch = format!("exam-{exam_id}");
                            let exs = exam["exercises"].as_array().map(Vec::as_slice).unwrap_or_default();
                            let pick = self.exo_state.pending_eval_idx;
                            let mut done_ids = Vec::new();
                            for (i, ex) in exs.iter().enumerate().filter(|(i, _)| pick == usize::MAX || *i == pick) {
                                let eid = ex["id"].as_str().unwrap_or("ex");
                                let mut p = Map::new();
                                p.insert("evaluated".into(), json!(level));
                                p.insert("durationSec".into(), json!(self.exo_state.elapsed_sec));
                                self.insert_hint_usage(&mut p, &format!("exam-{i}-p"));
                                let mut se = self.store.set_exercise(&class_id, &exam_ch, eid, p, self.now_ms);
                                effs.append(&mut se);
                                done_ids.push(eid.to_string());
                            }
                            // Séance d'épreuve : une par ouverture, enrichie à chaque évaluation.
                            if !done_ids.is_empty() {
                                let start = if self.exo_state.session_at > 0 { self.exo_state.session_at } else { self.now_ms };
                                let hints = self.exo_state.hints_seen.len();
                                let isolated = theme.is_some() || ex_param.is_some();
                                effs.push(self.store.record_exam_session(
                                    &class_id,
                                    &exam_ch,
                                    start,
                                    self.exo_state.elapsed_sec,
                                    &done_ids,
                                    hints,
                                    self.exo_state.hints_all_used,
                                    isolated,
                                    self.now_ms,
                                ));
                            }
                        }
                    }
                    _ => {}
                }
                effs.push(json!({ "type": "sound", "name": "ok" }));
                effs.push(json!({ "type": "toast", "message": "Auto-évaluation enregistrée", "tone": "ok" }));
                self.render_current_route(&mut effs, "none");
            }
            // === Quiz & Concours ===
            Action::QuizPick => {
                if !self.quiz_state.submitted
                    && let Some(idx) = data["idx"].as_str().and_then(|s| s.parse::<usize>().ok()) {
                        self.quiz_state.selected_choice = Some(idx);
                        effs.push(json!({ "type": "sound", "name": "pick" }));
                        self.render_current_route(&mut effs, "none");
                    }
            }
            Action::QuizInput => {
                if !self.quiz_state.submitted {
                    self.quiz_state.input_value = value.to_string();
                    let can = !self.quiz_state.input_value.trim().is_empty();
                    effs.push(json!({ "type": "set-attr", "selector": action_selector(Action::QuizSubmit), "attr": "disabled", "value": if can { Value::Null } else { json!("") } }));
                }
            }
            Action::QuizMove => {
                if !self.quiz_state.submitted {
                    let pos = data["pos"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                    let len = self.quiz_state.order_items.len();
                    if dir < 0 && pos > 0 && pos < len {
                        self.quiz_state.order_items.swap(pos, pos - 1);
                        effs.push(json!({ "type": "sound", "name": "pick" }));
                    } else if dir > 0 && pos + 1 < len {
                        self.quiz_state.order_items.swap(pos, pos + 1);
                        effs.push(json!({ "type": "sound", "name": "pick" }));
                    }
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::QuizSubmit => {
                if !self.quiz_state.submitted && !self.quiz_state.finished {
                    let ok = self.quiz_state.evaluate_current();
                    effs.push(json!({ "type": "sound", "name": if ok { "ok" } else { "ko" } }));
                    self.record_quiz_step_progress(&mut effs);
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::QuizPrev => {
                if self.quiz_state.go_prev() {
                    effs.push(json!({ "type": "sound", "name": "step" }));
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::QuizSkip => {
                if !self.quiz_state.submitted && !self.quiz_state.finished {
                    let done = self.quiz_state.skip_current();
                    if done {
                        let tot = self.quiz_state.questions.len().max(1);
                        let pct = (self.quiz_state.score * 100) / tot;
                        let fin_snd = if pct >= 80 { "finish-hi" } else if pct >= 50 { "finish-mid" } else { "finish-low" };
                        effs.push(json!({ "type": "sound", "name": fin_snd }));
                        effs.push(json!({ "type": "timer", "active": false }));
                        if self.quiz_state.is_concours {
                            let mut ce = self.store.record_concours_attempt(
                                &self.quiz_state.school_id,
                                &self.quiz_state.mode,
                                self.quiz_state.score,
                                self.quiz_state.questions.len(),
                                self.now_ms,
                            );
                            effs.append(&mut ce);
                        } else {
                            let detail = self.quiz_state.outcome();
                            let mut qe = self.store.record_quiz_attempt_detail(
                                &self.quiz_state.class_id,
                                &self.quiz_state.chapter_id,
                                self.quiz_state.score,
                                self.quiz_state.questions.len(),
                                self.quiz_state.total_elapsed,
                                &detail,
                                self.now_ms,
                            );
                            effs.append(&mut qe);
                        }
                    } else {
                        effs.push(json!({ "type": "sound", "name": "step" }));
                    }
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::QuizNext => {
                if self.quiz_state.submitted && !self.quiz_state.finished {
                    let done = self.quiz_state.advance();
                    if done {
                        let tot = self.quiz_state.questions.len().max(1);
                        let pct = (self.quiz_state.score * 100) / tot;
                        let fin_snd = if pct >= 80 { "finish-hi" } else if pct >= 50 { "finish-mid" } else { "finish-low" };
                        effs.push(json!({ "type": "sound", "name": fin_snd }));
                        effs.push(json!({ "type": "timer", "active": false }));
                        if self.quiz_state.is_concours {
                            let mut ce = self.store.record_concours_attempt(
                                &self.quiz_state.school_id,
                                &self.quiz_state.mode,
                                self.quiz_state.score,
                                self.quiz_state.questions.len(),
                                self.now_ms,
                            );
                            effs.append(&mut ce);
                        } else {
                            let detail = self.quiz_state.outcome();
                            let mut qe = self.store.record_quiz_attempt_detail(
                                &self.quiz_state.class_id,
                                &self.quiz_state.chapter_id,
                                self.quiz_state.score,
                                self.quiz_state.questions.len(),
                                self.quiz_state.total_elapsed,
                                &detail,
                                self.now_ms,
                            );
                            effs.append(&mut qe);
                        }
                    } else {
                        effs.push(json!({ "type": "sound", "name": "step" }));
                    }
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::QuizHint => {
                if !self.quiz_state.submitted && !self.quiz_state.finished {
                    self.quiz_state.hint_revealed = true;
                    effs.push(json!({ "type": "sound", "name": "hint" }));
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::QuizRetry => {
                self.quiz_state.restart_full();
                effs.push(json!({ "type": "timer", "active": true }));
                self.render_current_route(&mut effs, "none");
            }
            Action::QuizRetryWrong => {
                if self.quiz_state.retry_wrong_only() > 0 {
                    effs.push(json!({ "type": "timer", "active": true }));
                    self.render_current_route(&mut effs, "none");
                }
            }
            Action::Keydown => {
                let key = data["key"].as_str().unwrap_or("");
                let ctrl = data["ctrl"].as_bool().unwrap_or(false);
                let shift = data["shift"].as_bool().unwrap_or(false);
                if self.rev_state.focus_open {
                    match key {
                        "ArrowRight" | " " => {
                            if self.rev_state.focus_step_mode
                                && self.rev_state.focus_idx + 1 < self.rev_state.focus_steps.len()
                            {
                                self.rev_state.focus_idx += 1;
                                self.push_focus_dialog_effects(&mut effs);
                            }
                        }
                        "ArrowLeft" => {
                            if self.rev_state.focus_step_mode && self.rev_state.focus_idx > 0 {
                                self.rev_state.focus_idx -= 1;
                                self.push_focus_dialog_effects(&mut effs);
                            }
                        }
                        "v" | "V" => {
                            if self.rev_state.focus_steps.len() > 1 {
                                self.rev_state.focus_step_mode = !self.rev_state.focus_step_mode;
                                self.push_focus_dialog_effects(&mut effs);
                            }
                        }
                        "Home" => {
                            if !self.rev_state.focus_steps.is_empty() {
                                self.rev_state.focus_idx = 0;
                                self.rev_state.focus_step_mode = self.rev_state.focus_steps.len() > 1;
                                self.push_focus_dialog_effects(&mut effs);
                            }
                        }
                        "End"
                            if !self.rev_state.focus_steps.is_empty() => {
                                self.rev_state.focus_idx = self.rev_state.focus_steps.len() - 1;
                                self.push_focus_dialog_effects(&mut effs);
                            }
                        _ => {}
                    }
                    return json!({ "ok": true, "effects": effs });
                }
                if self.print_state.open {
                    if key == "Escape" {
                        self.print_state.open = false;
                        effs.push(json!({ "type": "dialog", "selector": "#print-dlg", "open": false }));
                    } else if matches!(key, "PageUp" | "PageDown") {
                        self.print_state.go_to(if key == "PageUp" { "prev" } else { "next" }, None);
                        self.push_print_page_effect(&mut effs);
                    }
                    return json!({ "ok": true, "effects": effs });
                }
                if ctrl && (key == "b" || key == "B") {
                    if !self.is_admin {
                        self.toggle_student_sidebar(&mut effs);
                    }
                    #[cfg(feature = "admin")]
                    if self.is_admin && self.admin_state.auth_mode == "ready" {
                        self.toggle_admin_sidebar(&mut effs);
                    }
                } else if ctrl && (key == "s" || key == "S") {
                    #[cfg(feature = "admin")]
                    if matches!(self.current_route, Route::Admin { ref tab, .. } if tab == "studio") {
                        self.handle_admin_action(Action::StudioPublish, &json!({}), "", &mut effs);
                    }
                } else if ctrl && (key == "z" || key == "Z" || key == "y" || key == "Y") {
                    #[cfg(feature = "admin")]
                    if matches!(self.current_route, Route::Admin { ref tab, .. } if tab == "studio") {
                        let redo = key == "y" || key == "Y" || shift;
                        let act = if redo { Action::StudioRedo } else { Action::StudioUndo };
                        self.handle_admin_action(act, &json!({}), "", &mut effs);
                    }
                } else if shift && (key == "D" || key == "d") {
                    self.toggle_theme(&mut effs);
                } else if matches!(self.current_route, Route::Quiz { .. } | Route::Concours { .. }) && !self.quiz_state.finished {
                    let is_bool = self.quiz_state.current_q().is_some_and(|q| crate::views::quiz::QuizState::question_type(q) == "boolean");
                    let pick = match key {
                        "a" | "A" | "1" => Some(0),
                        "b" | "B" | "2" => Some(1),
                        "c" | "C" | "3" => Some(2),
                        "d" | "D" | "4" => Some(3),
                        "v" | "V" if is_bool => Some(0),
                        "f" | "F" if is_bool => Some(1),
                        _ => None,
                    };
                    // Une lettre n'a d'effet que si le choix existe (Vrai/Faux : A et B seulement).
                    let n_choices = self.quiz_state.current_q().map_or(0, |q| match crate::views::quiz::QuizState::question_type(q) {
                        "boolean" => 2,
                        "mcq" | "error" => q["options"]
                            .as_array()
                            .or_else(|| q["choices"].as_array())
                            .or_else(|| q["lines"].as_array())
                            .map_or(0, Vec::len),
                        _ => 0,
                    });
                    if let Some(i) = pick.filter(|&i| i < n_choices) {
                        if !self.quiz_state.submitted {
                            self.quiz_state.selected_choice = Some(i);
                            effs.push(json!({ "type": "sound", "name": "pick" }));
                            self.render_current_route(&mut effs, "none");
                        }
                    } else if key == "Enter" {
                        if self.quiz_state.submitted {
                            return self.op_event(&json!({ "action": Action::QuizNext.as_str() }));
                        } else if self.quiz_state.selected_choice.is_some() || !self.quiz_state.input_value.trim().is_empty() {
                            return self.op_event(&json!({ "action": Action::QuizSubmit.as_str() }));
                        }
                    } else if !ctrl && !shift && (key == "ArrowLeft" || key == "ArrowRight") {
                        let is_ar = self.store.is_ar();
                        let go_prev = if is_ar { key == "ArrowRight" } else { key == "ArrowLeft" };
                        if go_prev {
                            return self.op_event(&json!({ "action": Action::QuizPrev.as_str() }));
                        } else if self.quiz_state.submitted {
                            return self.op_event(&json!({ "action": Action::QuizNext.as_str() }));
                        } else {
                            return self.op_event(&json!({ "action": Action::QuizSkip.as_str() }));
                        }
                    }
                }
            }

            #[cfg(feature = "admin")]
            // Action admin/studio reçue par l'app élève (page en cache, DOM modifié) :
            // ignorée sans erreur ; dans la build admin elle est traitée plus haut.
            _ => {}
        }

        let _ = checked;
        json!({ "ok": true, "effects": effs })
    }

    pub(crate) fn push_focus_dialog_effects(&self, effs: &mut Vec<Value>) {
        if !self.rev_state.class_id.is_empty() && !self.rev_state.path.is_empty() {
            self.push_revision_blanks_sync(
                effs,
                &self.rev_state.class_id,
                &self.rev_state.chapter_id,
                &self.rev_state.path,
            );
        }
        effs.push(json!({
            "type": "dialog",
            "selector": "#focus-dlg",
            "open": true,
            "attrs": {
                "data-k": self.rev_state.focus_kind,
                "data-ctype": self.rev_state.focus_ctype
            },
            "html": render_focus_dialog(&self.rev_state)
        }));
    }

    pub(crate) fn queue_orientation_docs(&mut self, effs: &mut Vec<Value>) {
        self.queue_fetch(effs, ORIENTATION_INDEX_PATH, true);
        let idx_doc = self.get_doc(ORIENTATION_INDEX_PATH);
        let opath = orientation_class_path(idx_doc.as_ref(), &self.orient_state.class_id);
        self.queue_fetch(effs, &opath, true);
    }

    pub(crate) fn push_orientation_modal(&self, effs: &mut Vec<Value>) {
        let idx_doc = self.get_doc(ORIENTATION_INDEX_PATH);
        let opath = orientation_class_path(idx_doc.as_ref(), &self.orient_state.class_id);
        let cls_doc = self.get_doc(&opath);
        let is_ar = self.store.is_ar();
        let (body, footer) = render_orientation_modal_body(
            &self.orient_state,
            idx_doc.as_ref(),
            cls_doc.as_ref(),
            Self::has_cadre(&self.orient_state.class_id),
            is_ar,
        );
        effs.push(json!({
            "type": "modal",
            "open": true,
            "wide": true,
            "title": if is_ar { "التوجيه والبرنامج الرسمي" } else { "Orientation & Programme officiel" },
            "subtitle": orientation_subtitle(&self.orient_state.class_id),
            "body": body,
            "footer": footer
        }));
    }
}

/// Maps elapsed exercise time (in seconds) to a dynamic visual pace tone:
/// - `< 5 min` (`fast`): emerald green
/// - `5–15 min` (`mid`): warm amber/orange
/// - `>= 15 min` (`long`): crimson/red
pub fn eval_duration_tone(elapsed_sec: u64) -> &'static str {
    if elapsed_sec < 300 {
        "fast"
    } else if elapsed_sec < 900 {
        "mid"
    } else {
        "long"
    }
}

#[cfg(test)]
mod eval_tone_tests {
    use super::eval_duration_tone;

    #[test]
    fn maps_elapsed_seconds_to_dynamic_color_tiers() {
        assert_eq!(eval_duration_tone(0), "fast");
        assert_eq!(eval_duration_tone(45), "fast");
        assert_eq!(eval_duration_tone(299), "fast");
        assert_eq!(eval_duration_tone(300), "mid");
        assert_eq!(eval_duration_tone(600), "mid");
        assert_eq!(eval_duration_tone(899), "mid");
        assert_eq!(eval_duration_tone(900), "long");
        assert_eq!(eval_duration_tone(1800), "long");
    }
}
