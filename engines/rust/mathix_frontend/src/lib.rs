//! Mathix Frontend — 100% Rust WebAssembly SPA Engine (Student & feature-gated Admin Console).
//!
//! Compiles to two strictly isolated WASM binaries:
//! - Default features → `engines/mathix_app.wasm` (Student SPA, zero admin code)
//! - `--features admin` → `engines/mathix_admin.wasm` (Admin Console + Editorial Studio)

pub mod html;
pub mod lexicon;
pub mod math_html;
pub mod orientation;
pub mod router;
pub mod store;
pub mod views;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use serde_json::{json, Map, Value};

use crate::html::{esc, format_class_short, icon};
#[cfg(feature = "admin")]
use crate::html::esc_attr;
use crate::orientation::{orientation_class_path, ORIENTATION_INDEX_PATH};
use crate::router::{classify_transition, parse_route, Route};
use crate::store::{
    storage_effect, storage_str_effect, Store, KEY_GUEST_QUOTA, KEY_MUTED, KEY_PROFILE,
    KEY_SB_COLLAPSED,
};
use crate::views::dashboard::{
    active_concours_school_id, exam_themes_list, render_cadre_view,
    render_concours_body, render_concours_results, render_dashboard, render_dashboard_panel,
    render_exams_results, render_exams_subbar, render_olympiads_view, render_problems_view,
    DashboardData, DashboardState,
};
use crate::views::exercise::{
    pick_smart_exercise_path, render_exam_detail, render_exercise_detail, render_exercise_list,
    ExerciseState,
};
use crate::views::modals::{
    orientation_subtitle, render_help_modal_body, render_lightbox_html,
    render_orientation_chapter_items, render_orientation_modal_body,
    render_orientation_tab_content, OrientationModalState,
};
use crate::views::print::{
    render_print_modal_html, render_print_surface, PrintContext, PrintExerciseEntry,
    PrintStudioState,
};
use crate::views::quiz::{render_quiz_view, QuizState};
use crate::views::revision::{
    open_focus_for_block, render_focus_dialog, render_revision_view, RevisionState,
};
use crate::views::role::{needs_login_screen, render_login_screen, render_role_picker, render_role_results};

#[cfg(feature = "admin")]
use crate::views::admin::{
    audit_classes_local, render_admin_content, render_admin_dashboard, render_admin_journal,
    render_admin_login, render_admin_pilotage, render_admin_shell,
    render_media_modal, AdminState,
};
#[cfg(feature = "admin")]
use crate::views::studio::{
    empty_quiz_question, empty_revision_block, extract_media_list, pack_media_list,
    render_block_media_footer, render_block_media_modal, render_history_modal,
    render_live_preview_ext, render_new_chapter_modal, render_resource_manager_modal,
    render_studio, StudioMediaTarget, StudioState, LATEX_MACROS,
};

#[cfg(target_arch = "wasm32")]
pub use wasm_abi::{alloc, dealloc, out_free, out_len, out_ptr};

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
pub extern "C" fn process(ptr: *const u8, len: u32) {
    let input = if ptr.is_null() || len == 0 {
        ""
    } else {
        let bytes = unsafe { std::slice::from_raw_parts(ptr, len as usize) };
        std::str::from_utf8(bytes).unwrap_or("")
    };
    let resp = dispatch_json(input);
    wasm_abi::write_output(resp.into_bytes());
}

thread_local! {
    static APP: RefCell<App> = RefCell::new(App::new());
}

/// Entry point for both WASM host and native Rust tests.
pub fn dispatch_json(input: &str) -> String {
    let req: Value = match serde_json::from_str(input) {
        Ok(v) => v,
        Err(e) => return json!({ "ok": false, "error": format!("JSON invalide: {e}"), "effects": [] }).to_string(),
    };
    let op = req["op"].as_str().unwrap_or("");
    let resp = APP.with(|cell| {
        let mut app = cell.borrow_mut();
        app.handle(op, &req)
    });
    resp.to_string()
}

pub struct App {
    pub is_admin: bool,
    pub root_prefix: String,
    pub prefers_dark: bool,
    pub viewport_width: u64,
    pub current_hash: String,
    pub current_route: Route,
    pub store: Store,
    pub classes: Vec<Value>,
    pub data_cache: BTreeMap<String, Value>,
    pub in_flight: BTreeSet<String>,
    pub failed_paths: BTreeSet<String>,
    pub role_filter: String,
    pub dash_state: DashboardState,
    pub rev_state: RevisionState,
    pub exo_state: ExerciseState,
    pub print_state: PrintStudioState,
    pub quiz_state: QuizState,
    pub quiz_loaded_key: String,
    pub orient_state: OrientationModalState,
    pub help_open: bool,
    pub reset_armed: bool,
    pub login_error: Option<String>,
    pub student_auth_loading: bool,
    pub now_ms: u64,
    #[cfg(feature = "admin")]
    pub admin_state: AdminState,
    #[cfg(feature = "admin")]
    pub studio_state: StudioState,
    #[cfg(feature = "admin")]
    pub studio_pending_open: Option<String>,
}

impl Default for App {
    fn default() -> Self {
        Self::new()
    }
}

impl App {
    pub fn new() -> Self {
        Self {
            is_admin: false,
            root_prefix: String::new(),
            prefers_dark: false,
            viewport_width: 1280,
            current_hash: String::new(),
            current_route: Route::RolePicker,
            store: Store::new(),
            classes: Vec::new(),
            data_cache: BTreeMap::new(),
            in_flight: BTreeSet::new(),
            failed_paths: BTreeSet::new(),
            role_filter: "all".into(),
            dash_state: DashboardState::default(),
            rev_state: RevisionState::default(),
            exo_state: ExerciseState::default(),
            print_state: PrintStudioState::default(),
            quiz_state: QuizState::default(),
            quiz_loaded_key: String::new(),
            orient_state: OrientationModalState::default(),
            help_open: false,
            reset_armed: false,
            login_error: None,
            student_auth_loading: false,
            now_ms: 0,
            #[cfg(feature = "admin")]
            admin_state: AdminState {
                collapsed: true,
                tab: "dashboard".into(),
                ..AdminState::default()
            },
            #[cfg(feature = "admin")]
            studio_state: StudioState::default(),
            #[cfg(feature = "admin")]
            studio_pending_open: None,
        }
    }

    pub fn handle(&mut self, op: &str, req: &Value) -> Value {
        if let Some(n) = req["now"].as_u64() {
            self.now_ms = n;
        }
        match op {
            "macros" => json!({ "ok": true, "macros": math_html::katex_macros_json() }),
            "init" => self.op_init(req),
            "hashchange" => self.op_hashchange(req),
            "fetch-result" => self.op_fetch_result(req),
            "event" => self.op_event(req),
            "tick" => self.op_tick(req),
            "scroll" => self.op_scroll(req),
            "storage-sync" => self.op_storage_sync(req),
            "cloud-sync-apply" => self.op_cloud_sync_apply(req),
            "student-auth-state" => self.op_student_auth_state(req),
            "student-phone-auth-result" => self.op_student_phone_auth_result(req),
            #[cfg(feature = "admin")]
            "auth-status" => self.op_auth_status(req),
            #[cfg(feature = "admin")]
            "auth-result" => self.op_auth_result(req),
            #[cfg(feature = "admin")]
            "health-result" => self.op_health_result(req),
            #[cfg(feature = "admin")]
            "media-result" => self.op_media_result(req),
            #[cfg(feature = "admin")]
            "media-uploaded" => self.op_media_uploaded(req),
            #[cfg(feature = "admin")]
            "studio-import-files-loaded" => self.op_studio_import_files_loaded(req),
            #[cfg(feature = "admin")]
            "admin-student-detail-result" => self.op_admin_student_detail_result(req),
            #[cfg(feature = "admin")]
            "admin-class-sensors-result" => self.op_admin_class_sensors_result(req),
            #[cfg(feature = "admin")]
            "admin-user-mutate-result" => self.op_admin_user_mutate_result(req),
            "file-import" => self.op_file_import(req),
            "media-change" => {
                self.prefers_dark = req["prefersDark"].as_bool().unwrap_or(self.prefers_dark);
                let mut effs = Vec::new();
                self.push_shell_sync(&mut effs);
                json!({ "ok": true, "effects": effs })
            }
            "resize" => {
                let prev_col = self.is_sb_collapsed();
                if let Some(w) = req["viewportWidth"].as_u64() {
                    self.viewport_width = w;
                }
                let mut effs = Vec::new();
                if !self.is_admin && self.is_sb_collapsed() != prev_col {
                    self.push_shell_sync(&mut effs);
                }
                json!({ "ok": true, "effects": effs })
            }
            _ => json!({ "ok": false, "error": format!("Unknown op: {op}"), "effects": [] }),
        }
    }

    fn is_dark(&self) -> bool {
        match self.store.theme() {
            "dark" => true,
            "light" => false,
            _ => self.prefers_dark,
        }
    }

    fn is_sb_collapsed(&self) -> bool {
        match self.store.sb_collapsed {
            Some(v) => v,
            None => true,
        }
    }

    fn canonical_path(path: &str) -> String {
        let s = path.trim().trim_start_matches('/');
        if let Some(rest) = s.strip_prefix("public/") {
            rest.to_string()
        } else {
            s.to_string()
        }
    }

    fn resolve_url(&self, canonical: &str) -> String {
        if canonical.starts_with("http://") || canonical.starts_with("https://") || canonical.starts_with('/') {
            canonical.to_string()
        } else if canonical.starts_with("data/") {
            format!("{}public/{canonical}", self.root_prefix)
        } else {
            format!("{}{canonical}", self.root_prefix)
        }
    }

    fn get_doc(&self, path: &str) -> Option<Value> {
        let key = Self::canonical_path(path);
        if let Some(ov) = self.store.get_override(&key) {
            if let Some(raw) = ov["json"].as_str() {
                if let Ok(parsed) = serde_json::from_str(raw) {
                    return Some(parsed);
                }
            }
        }
        self.data_cache.get(&key).cloned()
    }

    fn queue_fetch(&mut self, effs: &mut Vec<Value>, path: &str, optional: bool) {
        let key = Self::canonical_path(path);
        if key.is_empty() || self.get_doc(&key).is_some() || self.in_flight.contains(&key) || self.failed_paths.contains(&key) {
            return;
        }
        self.in_flight.insert(key.clone());
        effs.push(json!({
            "type": "fetch",
            "id": key,
            "url": self.resolve_url(&key),
            "optional": optional
        }));
    }

    pub(crate) fn has_problemes(class_id: &str) -> bool {
        matches!(
            class_id,
            "tronc-commun-sc" | "1ere-bac-sc-math" | "2eme-bac-sc-ex" | "2eme-bac-sc-math"
        )
    }

    pub(crate) fn has_olympiads(class_id: &str) -> bool {
        matches!(class_id, "tronc-commun-sc" | "1ere-bac-sc-math")
    }

    pub(crate) fn has_examens(class_id: &str) -> bool {
        matches!(class_id, "2eme-bac-sc-ex" | "2eme-bac-sc-math")
    }

    pub(crate) fn has_cadre(class_id: &str) -> bool {
        matches!(class_id, "2eme-bac-sc-ex" | "2eme-bac-sc-math")
    }

    pub(crate) fn has_concours(class_id: &str) -> bool {
        matches!(class_id, "2eme-bac-sc-ex" | "2eme-bac-sc-math")
    }

    fn class_manifest_path(&self, class_id: &str) -> String {
        for c in &self.classes {
            if c["id"].as_str() == Some(class_id) {
                if let Some(p) = c["path"].as_str().filter(|s| !s.is_empty()) {
                    return Self::canonical_path(p);
                }
            }
        }
        format!("data/classes/{class_id}.json")
    }

    fn active_student_class_id(&self) -> Option<&str> {
        if self.is_admin {
            return None;
        }
        let cid = match &self.current_route {
            Route::Dashboard { class_id, .. }
            | Route::Cadre { class_id }
            | Route::Revision { class_id, .. }
            | Route::Quiz { class_id, .. }
            | Route::Concours { class_id, .. }
            | Route::ExerciseList { class_id, .. }
            | Route::ExerciseDetail { class_id, .. }
            | Route::ExamDetail { class_id, .. } => Some(class_id.as_str()),
            _ => self.store.class_id(),
        };
        cid.filter(|s| !s.is_empty())
    }

    fn active_student_class_short(&self) -> Option<String> {
        self.active_student_class_id().map(format_class_short)
    }

    fn push_shell_sync(&self, effs: &mut Vec<Value>) {
        let dark = self.is_dark();
        let is_ar = self.store.is_ar();
        let sb_col = self.is_sb_collapsed();
        let theme_attr = match self.store.theme() {
            "dark" => "dark",
            "light" => "light",
            _ => "",
        };
        let (sb_home_tip, sb_orient_tip) = match self.active_student_class_short() {
            Some(cls) => (
                if is_ar { format!("{cls} · تغيير المستوى") } else { format!("{cls} · Changer de classe") },
                if is_ar { format!("التوجيه · {cls}") } else { format!("Orientation · {cls}") },
            ),
            None => (
                if is_ar { "تغيير المستوى".into() } else { "Changer de classe".into() },
                if is_ar { "التوجيه".into() } else { "Orientation".into() },
            ),
        };
        let theme_label = if dark {
            if is_ar { "الوضع الفاتح" } else { "Mode clair" }
        } else if is_ar {
            "الوضع الداكن"
        } else {
            "Mode sombre"
        };
        effs.push(json!({
            "type": "sync-shell",
            "view": self.current_route.view_type(),
            "title": self.current_route.document_title(is_ar),
            "hasSb": self.current_route.has_sidebar(),
            "theme": theme_attr,
            "isDark": dark,
            "lang": self.store.lang(),
            "palette": self.store.palette(),
            "sbCollapsed": sb_col,
            "orientOpen": self.orient_state.open,
            "helpOpen": self.help_open,
            "sbHomeTip": sb_home_tip,
            "sbOrientTip": sb_orient_tip,
            "sbOrientLabel": if is_ar { "التوجيه" } else { "Orientation" },
            "sbHelpLabel": if is_ar { "مساعدة" } else { "Aide" },
            "sbHelpTip": if is_ar { "مساعدة" } else { "Aide" },
            "sbSettingsLabel": if is_ar { "الإعدادات" } else { "Paramètres" },
            "sbSettingsTip": if is_ar { "الإعدادات والملف الشخصي" } else { "Paramètres et profil" },
            "themeLabel": theme_label,
            "themeIcon": icon(if dark { "sun" } else { "moon" }, 18, ""),
            "sbToggleLabel": if is_ar {
                if sb_col { "توسيع الشريط الجانبي" } else { "طي الشريط الجانبي" }
            } else if sb_col {
                "Déplier la barre latérale"
            } else {
                "Replier la barre latérale"
            },
            "sbToggleTip": if is_ar {
                if sb_col { "توسيع (Ctrl+B)" } else { "طي (Ctrl+B)" }
            } else if sb_col {
                "Déplier (Ctrl+B)"
            } else {
                "Replier (Ctrl+B)"
            },
            "sbToggleIcon": icon(if sb_col { "panel-left-open" } else { "panel-left-close" }, 18, "")
        }));
    }

    fn toggle_student_sidebar(&mut self, effs: &mut Vec<Value>) {
        if !self.is_admin && self.current_route.has_sidebar() {
            let next = !self.is_sb_collapsed();
            self.store.sb_collapsed = Some(next);
            effs.push(storage_str_effect(KEY_SB_COLLAPSED, Some(if next { "1" } else { "0" }), false));
            self.push_shell_sync(effs);
            effs.push(json!({ "type": "sound", "name": "tap" }));
        }
    }

    #[cfg(feature = "admin")]
    fn toggle_admin_sidebar(&mut self, effs: &mut Vec<Value>) {
        self.admin_state.collapsed = !self.admin_state.collapsed;
        let col = self.admin_state.collapsed;
        let lbl = if col { "Déplier la barre latérale" } else { "Replier la barre latérale" };
        let tip = if col { "Déplier (Ctrl+B)" } else { "Replier (Ctrl+B)" };
        let ico = icon(if col { "panel-left-open" } else { "panel-left-close" }, 17, "");
        effs.push(json!({
            "type": "set-class",
            "selector": "#adm-shell",
            "class": "is-collapsed",
            "on": col
        }));
        effs.push(json!({
            "type": "set-attr",
            "selector": "#adm-sb-toggle",
            "attr": "aria-expanded",
            "value": if col { "false" } else { "true" }
        }));
        effs.push(json!({
            "type": "set-attr",
            "selector": "#adm-sb-toggle",
            "attr": "aria-label",
            "value": lbl
        }));
        effs.push(json!({
            "type": "set-attr",
            "selector": "#adm-sb-toggle",
            "attr": "title",
            "value": tip
        }));
        effs.push(json!({
            "type": "set-attr",
            "selector": "#adm-sb-toggle",
            "attr": "data-tip",
            "value": tip
        }));
        effs.push(json!({
            "type": "patch",
            "selector": "#adm-sb-toggle",
            "html": ico
        }));
    }

    fn push_sidebar_icons(effs: &mut Vec<Value>) {
        effs.push(json!({
            "type": "init-icons",
            "icons": {
                "panel-left-close": icon("panel-left-close", 18, ""),
                "panel-left-open": icon("panel-left-open", 18, ""),
                "compass": icon("compass", 20, ""),
                "question-circle": icon("question-circle", 20, ""),
                "settings": icon("settings", 20, "")
            }
        }));
    }

    fn op_init(&mut self, req: &Value) -> Value {
        #[cfg(feature = "admin")]
        {
            self.is_admin = req["isAdmin"].as_bool().unwrap_or(false);
        }
        #[cfg(not(feature = "admin"))]
        {
            self.is_admin = false;
        }
        self.root_prefix = req["rootPrefix"].as_str().unwrap_or("").to_string();
        self.prefers_dark = req["prefersDark"].as_bool().unwrap_or(false);
        self.viewport_width = req["viewportWidth"].as_u64().unwrap_or(1280);
        let profile_migrated = self.store.load_from_storage(&req["storage"], &req["session"]);

        let mut effs = Vec::new();
        if profile_migrated {
            effs.push(storage_effect(KEY_PROFILE, &self.store.profile));
        }
        if !self.is_admin {
            Self::push_sidebar_icons(&mut effs);
        }
        #[cfg(feature = "admin")]
        if self.is_admin {
            self.admin_state.auth_mode = "checking".into();
            effs.push(json!({ "type": "auth-check" }));
        }

        self.queue_fetch(&mut effs, "data/manifest.json", false);

        let raw_hash = req["hash"].as_str().unwrap_or("");
        self.navigate_to(raw_hash, &mut effs, false);
        effs.push(json!({ "type": "hide-splash" }));
        json!({ "ok": true, "effects": effs })
    }

    fn op_hashchange(&mut self, req: &Value) -> Value {
        let raw_hash = req["hash"].as_str().unwrap_or("");
        let mut effs = Vec::new();
        self.navigate_to(raw_hash, &mut effs, true);
        json!({ "ok": true, "effects": effs })
    }

    fn guest_chapter_limit_msg(&self, class_id: &str, class_doc: Option<&Value>) -> String {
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

    fn guest_gate_route(&self, route: &Route) -> Option<String> {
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
                if let Some(doc) = class_doc.as_ref() {
                    if !self.store.is_guest_allowed_revision(class_id, doc, chapter_id, path) {
                        return Some(self.guest_chapter_limit_msg(class_id, Some(doc)));
                    }
                }
                None
            }
            Route::Quiz { class_id, chapter_id, path } => {
                let mp = self.class_manifest_path(class_id);
                let class_doc = self.get_doc(&mp);
                if !self.store.is_guest_chapter_allowed(class_id, class_doc.as_ref(), chapter_id) {
                    return Some(self.guest_chapter_limit_msg(class_id, class_doc.as_ref()));
                }
                if let Some(doc) = class_doc.as_ref() {
                    if !self.store.is_guest_allowed_quiz(class_id, doc, chapter_id, path) {
                        return Some(self.guest_chapter_limit_msg(class_id, Some(doc)));
                    }
                }
                None
            }
            Route::ExerciseList { class_id, chapter_id } => {
                let mp = self.class_manifest_path(class_id);
                let class_doc = self.get_doc(&mp);
                if !self.store.is_guest_chapter_allowed(class_id, class_doc.as_ref(), chapter_id) {
                    return Some(self.guest_chapter_limit_msg(class_id, class_doc.as_ref()));
                }
                if let Some(doc) = class_doc.as_ref() {
                    if !self.store.is_guest_allowed_exercise_chapter(class_id, doc, chapter_id) {
                        return Some(self.guest_chapter_limit_msg(class_id, Some(doc)));
                    }
                }
                None
            }
            Route::ExerciseDetail { class_id, chapter_id, ex_path } => {
                let mp = self.class_manifest_path(class_id);
                let class_doc = self.get_doc(&mp);
                if !self.store.is_guest_chapter_allowed(class_id, class_doc.as_ref(), chapter_id) {
                    return Some(self.guest_chapter_limit_msg(class_id, class_doc.as_ref()));
                }
                if let Some(doc) = class_doc.as_ref() {
                    if !self.store.is_guest_allowed_exercise_chapter(class_id, doc, chapter_id) {
                        return Some(self.guest_chapter_limit_msg(class_id, Some(doc)));
                    }
                }
                let ch_man = format!("data/{class_id}/{chapter_id}/manifest.json");
                if let Some(man) = self.get_doc(&ch_man) {
                    if !self.store.is_guest_allowed_exercise_path(&man, ex_path) {
                        return Some(self.guest_chapter_limit_msg(class_id, class_doc.as_ref()));
                    }
                }
                None
            }
            _ => None,
        }
    }

    /// Active automatiquement le chapitre choisi comme quota unique (1/1) de la classe en mode invité.
    fn maybe_claim_guest_route(&mut self, route: &Route, effs: &mut Vec<Value>) {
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

    fn redirect_guest_to_login(&mut self, msg: &str, effs: &mut Vec<Value>, with_transition: bool) {
        self.login_error = None;
        self.student_auth_loading = false;
        effs.push(json!({ "type": "toast", "message": msg, "tone": "info" }));
        self.navigate_to("#/connexion", effs, with_transition);
        effs.push(json!({ "type": "set-hash", "hash": "#/connexion", "silent": true }));
    }

    fn navigate_to(&mut self, raw_hash: &str, effs: &mut Vec<Value>, with_transition: bool) {
        let prev_hash = self.current_hash.clone();
        let prev_route = self.current_route.clone();
        let require_login = !self.is_admin && needs_login_screen(&self.store);
        let mut route = parse_route(raw_hash, self.is_admin, self.store.class_id(), require_login);

        // Enforce intelligent per-class guest quota (max 1 chapter/class: revision, quiz & exercises)
        if let Some(gate_msg) = self.guest_gate_route(&route) {
            self.login_error = None;
            self.student_auth_loading = false;
            effs.push(json!({ "type": "toast", "message": gate_msg, "tone": "info" }));
            route = Route::Login { mode: "login".into() };
        } else {
            self.maybe_claim_guest_route(&route, effs);
        }

        // If entering a chapter's exercise series directly without ?ex=..., skip list page when manifest is cached
        let mut auto_resolved_hash = false;
        if let Route::ExerciseList { ref class_id, ref chapter_id } = route {
            let ch_man = format!("data/{class_id}/{chapter_id}/manifest.json");
            if let Some(man) = self.get_doc(&ch_man) {
                if let Some(ex_path) = pick_smart_exercise_path(&man, class_id, chapter_id, &self.store) {
                    route = Route::ExerciseDetail {
                        class_id: class_id.clone(),
                        chapter_id: chapter_id.clone(),
                        ex_path,
                    };
                    auto_resolved_hash = true;
                }
            }
        }

        let next_hash = route.canonical_hash();
        let (nav_kind, mut nav_dir) = if with_transition {
            classify_transition(&prev_hash, &next_hash)
        } else {
            ("none".into(), String::new())
        };

        if with_transition {
            if let (
                Route::ExerciseDetail { class_id: pc, chapter_id: pch, ex_path: pex },
                Route::ExerciseDetail { class_id: nc, chapter_id: nch, ex_path: nex },
            ) = (&prev_route, &route)
            {
                if pc == nc && pch == nch && pex != nex {
                    if let Some(man) = self.get_doc(&format!("data/{nc}/{nch}/manifest.json")) {
                        if let Some(arr) = man["exercises"].as_array() {
                            let pi = arr.iter().position(|e| e["path"].as_str() == Some(pex.as_str()));
                            let ni = arr.iter().position(|e| e["path"].as_str() == Some(nex.as_str()));
                            if let (Some(p), Some(n)) = (pi, ni) {
                                nav_dir = if n < p { "back".into() } else { "forward".into() };
                            }
                        }
                    }
                }
            }
        }

        self.current_hash = next_hash.clone();
        self.current_route = route.clone();
        if auto_resolved_hash {
            effs.push(json!({ "type": "set-hash", "hash": next_hash, "silent": true }));
        }
        self.reset_armed = false;
        if self.rev_state.focus_open {
            self.rev_state.focus_open = false;
            effs.push(json!({ "type": "dialog", "selector": "#focus-dlg", "open": false }));
        }
        if self.print_state.open {
            self.print_state.open = false;
            effs.push(json!({ "type": "dialog", "selector": "#print-dlg", "open": false }));
        }

        // Route-specific state resets & required fetches
        match &route {
            Route::Login { .. } => {
                effs.push(json!({ "type": "timer", "active": false }));
                if raw_hash.trim() != next_hash {
                    effs.push(json!({ "type": "set-hash", "hash": next_hash, "silent": true }));
                }
            }
            Route::RolePicker => {
                effs.push(json!({ "type": "timer", "active": false }));
                if self.classes.is_empty() {
                    self.failed_paths.remove("data/manifest.json");
                    self.queue_fetch(effs, "data/manifest.json", false);
                }
            }
            Route::Dashboard { class_id, tab } => {
                effs.push(json!({ "type": "timer", "active": false }));
                self.dash_state.active_tab = tab.clone();
                if self.store.class_id() != Some(class_id.as_str()) {
                    self.dash_state.open_chapter_id = None;
                    effs.push(self.store.set_profile_field("classId", json!(class_id.as_str())));
                }
                let mp = self.class_manifest_path(class_id);
                self.failed_paths.remove(&Self::canonical_path(&mp));
                self.queue_fetch(effs, &mp, false);
                if Self::has_problemes(class_id) {
                    self.queue_fetch(effs, &format!("data/{class_id}/problemes/index.json"), true);
                }
                if Self::has_examens(class_id) {
                    self.queue_fetch(effs, &format!("data/{class_id}/examen/index.json"), true);
                    if tab == "examens" {
                        self.queue_exam_docs(effs, class_id);
                    }
                }
                if Self::has_olympiads(class_id) {
                    self.queue_fetch(effs, &format!("data/{class_id}/olympiad/manifest.json"), true);
                }
                if Self::has_cadre(class_id) {
                    self.queue_fetch(effs, &format!("data/{class_id}/examen/cadre_referentiel.json"), true);
                }
                if Self::has_concours(class_id) {
                    self.queue_fetch(effs, "data/concours/schools.json", true);
                    for sid in ["ensa", "ensam", "medecine"] {
                        self.queue_fetch(effs, &format!("data/concours/{sid}/manifest.json"), true);
                    }
                }
                self.queue_fetch(effs, ORIENTATION_INDEX_PATH, true);
                let opath = orientation_class_path(self.get_doc(ORIENTATION_INDEX_PATH).as_ref(), class_id);
                self.queue_fetch(effs, &opath, true);
            }
            Route::Cadre { class_id } => {
                effs.push(json!({ "type": "timer", "active": false }));
                if Self::has_cadre(class_id) {
                    self.queue_fetch(effs, &format!("data/{class_id}/examen/cadre_referentiel.json"), true);
                }
            }
            Route::Revision { class_id, chapter_id, path } => {
                effs.push(json!({ "type": "timer", "active": true }));
                let same_sheet = self.rev_state.class_id == *class_id
                    && self.rev_state.chapter_id == *chapter_id
                    && self.rev_state.path == *path;
                self.rev_state.class_id = class_id.clone();
                self.rev_state.chapter_id = chapter_id.clone();
                self.rev_state.path = path.clone();
                self.rev_state.toc_open = false;
                self.rev_state.menu_open = false;
                self.rev_state.last_activity_at = self.now_ms;
                if !same_sheet {
                    self.rev_state.all_blanks = false;
                    self.rev_state.all_open = false;
                    self.rev_state.last_blank_at = 0;
                    self.rev_state.pending_active_sec = 0;
                    self.rev_state.dom_blank_counts.clear();
                }
                if !self.is_admin && !self.store.is_authenticated() {
                    let mp = self.class_manifest_path(class_id);
                    self.queue_fetch(effs, &mp, true);
                }
                self.failed_paths.remove(&Self::canonical_path(path));
                self.queue_fetch(effs, path, false);
                // Crédit initial mesuré (3 % à l'ouverture, calculé par le cerveau dès chargement de la fiche)
                let guest_manifest_verified = self.is_admin
                    || self.store.is_authenticated()
                    || self.get_doc(&self.class_manifest_path(class_id)).is_some();
                if self.get_doc(path).is_some() && guest_manifest_verified {
                    let _ = self.recompute_revision_progress(effs, false, false);
                } else if guest_manifest_verified && self.store.revision_pct(class_id, chapter_id, Some(path)) == 0 {
                    let mut rev_effs = self.store.set_revision_pct(class_id, chapter_id, path, 3, self.now_ms);
                    effs.append(&mut rev_effs);
                }
            }
            Route::Quiz { class_id, chapter_id, path } => {
                let key = format!("quiz::{class_id}::{chapter_id}::{path}");
                if self.quiz_loaded_key != key {
                    self.quiz_loaded_key.clear();
                }
                if !self.is_admin && !self.store.is_authenticated() {
                    let mp = self.class_manifest_path(class_id);
                    self.queue_fetch(effs, &mp, true);
                }
                self.failed_paths.remove(&Self::canonical_path(path));
                self.queue_fetch(effs, path, false);
                if let Some(doc) = self.get_doc(path) {
                    if self.quiz_loaded_key != key {
                        self.quiz_state.init_from_doc(class_id, chapter_id, &doc, false, "", "");
                        self.quiz_state.set_source_path(path);
                        self.quiz_loaded_key = key;
                    }
                }
                effs.push(json!({ "type": "timer", "active": true }));
            }
            Route::Concours { class_id, school_id, mode, path, theme } => {
                let key = Self::concours_quiz_key(class_id, school_id, mode, path.as_deref(), theme.as_deref());
                if self.quiz_loaded_key != key {
                    self.quiz_loaded_key.clear();
                }
                self.queue_fetch(effs, "data/concours/schools.json", true);
                let man_path = format!("data/concours/{school_id}/manifest.json");
                self.failed_paths.remove(&Self::canonical_path(&man_path));
                self.queue_fetch(effs, &man_path, false);
                if let Some(p) = path.as_deref() {
                    let qp = Self::canonical_path(p);
                    self.failed_paths.remove(&qp);
                    self.queue_fetch(effs, &qp, false);
                } else if let Some(man) = self.get_doc(&man_path) {
                    if theme.is_some() || mode == "simulation" {
                        self.queue_concours_annales(effs, &man);
                    } else if let Some(qp) = Self::pick_concours_quiz_path(&man, mode) {
                        self.failed_paths.remove(&Self::canonical_path(&qp));
                        self.queue_fetch(effs, &qp, false);
                    }
                }
                self.try_init_concours_quiz(class_id, school_id, mode, path.as_deref(), theme.as_deref());
                effs.push(json!({ "type": "timer", "active": true }));
            }
            Route::ExerciseList { class_id, chapter_id } => {
                effs.push(json!({ "type": "timer", "active": false }));
                self.exo_state.elapsed_sec = 0;
                self.exo_state.open_hints.clear();
                self.exo_state.open_sols.clear();
                self.exo_state.switcher_open = false;
                let mp = self.class_manifest_path(class_id);
                let ch_man = format!("data/{class_id}/{chapter_id}/manifest.json");
                self.failed_paths.remove(&Self::canonical_path(&mp));
                self.failed_paths.remove(&Self::canonical_path(&ch_man));
                self.queue_fetch(effs, &mp, false);
                self.queue_fetch(effs, &ch_man, false);
            }
            Route::ExerciseDetail { class_id, chapter_id, ex_path } => {
                self.exo_state.elapsed_sec = 0;
                self.exo_state.open_hints.clear();
                self.exo_state.open_sols.clear();
                self.exo_state.switcher_open = false;
                if !self.is_admin && !self.store.is_authenticated() {
                    let mp = self.class_manifest_path(class_id);
                    self.queue_fetch(effs, &mp, true);
                }
                let ch_man = format!("data/{class_id}/{chapter_id}/manifest.json");
                self.failed_paths.remove(&Self::canonical_path(&ch_man));
                self.failed_paths.remove(&Self::canonical_path(ex_path));
                self.queue_fetch(effs, &ch_man, false);
                self.queue_fetch(effs, ex_path, false);
                effs.push(json!({ "type": "timer", "active": true }));
            }
            Route::ExamDetail { class_id, path, theme } => {
                let _ = class_id;
                self.exo_state.elapsed_sec = 0;
                self.exo_state.active_exam_idx = 0;
                self.exo_state.open_hints.clear();
                self.exo_state.open_sols.clear();
                self.exo_state.switcher_open = false;
                self.failed_paths.remove(&Self::canonical_path(path));
                self.queue_fetch(effs, path, false);
                self.apply_exam_theme_focus(effs, path, theme.as_deref());
                effs.push(json!({ "type": "timer", "active": true }));
            }
            #[cfg(feature = "admin")]
            Route::Admin { tab, query } => {
                effs.push(json!({ "type": "timer", "active": false }));
                self.admin_state.tab = tab.clone();
                self.admin_state.drawer_open = false;
                if tab == "stats" {
                    self.request_admin_pilot_sensors(effs);
                }
                if tab == "studio" {
                    if let Some(p) = query.get("path").filter(|s| !s.is_empty()) {
                        let clean = Self::canonical_path(p);
                        if let Some(doc) = self.get_doc(&clean) {
                            self.studio_state.open_doc(&clean, doc);
                            self.studio_pending_open = None;
                        } else {
                            self.studio_pending_open = Some(clean.clone());
                            self.queue_fetch(effs, &clean, false);
                        }
                    }
                    let cid = self.studio_state.class_id.clone();
                    let mp = self.class_manifest_path(&cid);
                    self.queue_fetch(effs, &mp, false);
                }
            }
        }

        self.push_shell_sync(effs);
        self.render_current_route_with_dir(effs, &nav_kind, &nav_dir);
    }

    fn queue_exam_docs(&mut self, effs: &mut Vec<Value>, class_id: &str) {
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

    fn queue_chapter_exercises(&mut self, effs: &mut Vec<Value>, class_id: &str, chapter_id: &str) {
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

    fn class_label_for(&self, class_id: &str) -> String {
        self.classes
            .iter()
            .find(|c| c["id"].as_str() == Some(class_id))
            .and_then(|c| c["title"].as_str())
            .map(|s| s.to_string())
            .unwrap_or_else(|| format_class_short(class_id))
    }

    fn build_print_context(&self) -> Option<PrintContext> {
        match &self.current_route {
            Route::ExerciseDetail { class_id, chapter_id, ex_path } => {
                let man = self.get_doc(&format!("data/{class_id}/{chapter_id}/manifest.json"));
                let all_ex = man
                    .as_ref()
                    .and_then(|m| m["exercises"].as_array())
                    .cloned()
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
                    year_label: "Édition A4".into(),
                    scope_all_label: format!("Toute la série ({})", all_ex.len()),
                    can_scope_all,
                    missing_count,
                    entries,
                    root_prefix: self.root_prefix.clone(),
                })
            }
            Route::ExamDetail { class_id, path, .. } => {
                let exam = self.get_doc(path)?;
                let all_ex = exam["exercises"].as_array().cloned().unwrap_or_default();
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
                Some(PrintContext {
                    header_kicker: "Épreuve d’examen · Mathématiques".into(),
                    doc_title,
                    class_label: self.class_label_for(class_id),
                    year_label: "Édition A4".into(),
                    scope_all_label: format!("Toute l’épreuve ({})", all_ex.len()),
                    can_scope_all,
                    missing_count: 0,
                    entries,
                    root_prefix: self.root_prefix.clone(),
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
                    year_label: "Édition A4".into(),
                    scope_all_label: "Exercice complet".into(),
                    can_scope_all: false,
                    missing_count: 0,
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

    fn push_print_modal_effects(&self, effs: &mut Vec<Value>, reopen: bool) {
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

    fn apply_exam_theme_focus(&mut self, effs: &mut Vec<Value>, path: &str, theme: Option<&str>) {
        let Some(tid) = theme.filter(|s| !s.is_empty()) else { return };
        let Some(doc) = self.get_doc(path) else { return };
        if let Some(exs) = doc.get("exercises").and_then(Value::as_array) {
            if let Some(idx) = exs.iter().position(|e| e.get("theme").and_then(Value::as_str) == Some(tid)) {
                self.exo_state.active_exam_idx = idx;
                if idx > 0 {
                    effs.push(json!({ "type": "scroll-to", "selector": format!("#exo-sheet-{idx}") }));
                }
            }
        }
    }

    fn queue_concours_annales(&mut self, effs: &mut Vec<Value>, man: &Value) {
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

    fn concours_quiz_key(class_id: &str, school_id: &str, mode: &str, path: Option<&str>, theme: Option<&str>) -> String {
        format!(
            "conc::{class_id}::{school_id}::{mode}::{}::{}",
            path.unwrap_or(""),
            theme.unwrap_or("")
        )
    }

    fn pick_concours_quiz_path(man: &Value, mode: &str) -> Option<String> {
        let primary = if mode == "simulation" { "annales" } else { "quizzes" };
        let fallback = if mode == "simulation" { "quizzes" } else { "annales" };
        for key in [primary, fallback] {
            if let Some(arr) = man.get(key).and_then(Value::as_array) {
                if let Some(p) = arr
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
        }
        None
    }

    fn concours_school_time(&self, school_id: &str, man: Option<&Value>) -> Option<u64> {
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

    fn concours_theme_name(&self, school_id: &str, theme_id: &str) -> String {
        if let Some(sc) = self.get_doc("data/concours/schools.json") {
            if let Some(schools) = sc["schools"].as_array() {
                if let Some(s) = schools.iter().find(|s| s["id"].as_str() == Some(school_id)) {
                    if let Some(themes) = s["themes"].as_array() {
                        if let Some(t) = themes.iter().find(|t| t["id"].as_str() == Some(theme_id)) {
                            if let Some(name) = t["name"].as_str().filter(|v| !v.is_empty()) {
                                return name.to_string();
                            }
                        }
                    }
                }
            }
        }
        theme_id.to_string()
    }

    fn concours_fallback_title(&self, school_id: &str, mode: &str, man: Option<&Value>, qp: &str) -> String {
        let school_name = man
            .and_then(|m| m["name"].as_str())
            .unwrap_or_else(|| match school_id {
                "ensa" => "ENSA",
                "ensam" => "ENSAM",
                "medecine" => "Médecine",
                _ => school_id,
            });
        if let Some(m) = man {
            if let Some(arr) = m["quizzes"].as_array() {
                if let Some(q) = arr.iter().find(|it| it["path"].as_str().map(Self::canonical_path).as_deref() == Some(qp)) {
                    if let Some(t) = q["title"].as_str().filter(|s| !s.is_empty()) {
                        return format!("{school_name} — {t}");
                    }
                }
            }
            if let Some(arr) = m["annales"].as_array() {
                if let Some(a) = arr.iter().find(|it| it["path"].as_str().map(Self::canonical_path).as_deref() == Some(qp)) {
                    if let Some(y) = a["year"].as_str().filter(|s| !s.is_empty()) {
                        return format!("{school_name} {y}");
                    }
                }
            }
        }
        let mode_lbl = if mode == "simulation" { "Simulation" } else { "Entraînement" };
        format!("{school_name} — {mode_lbl}")
    }

    fn concours_school_questions_limit(&self, school_id: &str, man: Option<&Value>) -> usize {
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

    fn try_init_concours_quiz(&mut self, class_id: &str, school_id: &str, mode: &str, path: Option<&str>, theme: Option<&str>) {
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
                    if let Some(doc) = self.get_doc(p) {
                        if let Some(qs) = doc.get("questions").and_then(Value::as_array) {
                            for q in qs {
                                if q.get("theme").and_then(Value::as_str) == Some(tid) {
                                    collected.push(q.clone());
                                    if collected.len() >= limit {
                                        break;
                                    }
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
                    {
                        if let Some(doc) = self.get_doc(&qp) {
                            let fallback_title = self.concours_fallback_title(school_id, mode, man.as_ref(), &qp);
                            self.quiz_state.init_from_doc_with_opts(
                                class_id, "concours", &doc, true, school_id, mode, Some(&fallback_title), time_per_q, false,
                            );
                            self.quiz_state.set_source_path(&qp);
                            self.quiz_loaded_key = key;
                        }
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
                    if let Some(doc) = self.get_doc(p) {
                        if let Some(qs) = doc.get("questions").and_then(Value::as_array) {
                            for q in qs {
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

    fn op_fetch_result(&mut self, req: &Value) -> Value {
        let id = Self::canonical_path(req["id"].as_str().unwrap_or(""));
        let ok = req["ok"].as_bool().unwrap_or(false);
        self.in_flight.remove(&id);

        let mut effs = Vec::new();
        if ok && !req["data"].is_null() {
            let data = req["data"].clone();
            self.data_cache.insert(id.clone(), data.clone());

            if id == "data/manifest.json" {
                if let Some(arr) = data["classes"].as_array() {
                    self.classes = arr.clone();
                    #[cfg(feature = "admin")]
                    if self.is_admin {
                        let paths: Vec<String> = self
                            .classes
                            .iter()
                            .map(|c| {
                                c["path"]
                                    .as_str()
                                    .map(Self::canonical_path)
                                    .unwrap_or_else(|| {
                                        format!("data/classes/{}.json", c["id"].as_str().unwrap_or(""))
                                    })
                            })
                            .collect();
                        for p in paths {
                            self.queue_fetch(&mut effs, &p, true);
                        }
                    }
                    // Validate current Dashboard class against manifest (auto-recover stale localStorage classId)
                    if !self.is_admin && !self.classes.is_empty() {
                        if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                            let known = self
                                .classes
                                .iter()
                                .any(|c| c["id"].as_str() == Some(class_id.as_str()));
                            if !known {
                                effs.push(self.store.set_profile_field("classId", Value::Null));
                                self.current_route = Route::RolePicker;
                                self.current_hash = "#/eleve".into();
                                effs.push(json!({ "type": "set-hash", "hash": "#/eleve", "silent": true }));
                                self.push_shell_sync(&mut effs);
                            } else {
                                let mp = self.class_manifest_path(class_id);
                                let canon = Self::canonical_path(&mp);
                                if self.get_doc(&canon).is_none() && !self.in_flight.contains(&canon) {
                                    self.failed_paths.remove(&canon);
                                    self.queue_fetch(&mut effs, &canon, false);
                                }
                            }
                        }
                    }
                }
            }

            if id.starts_with("data/orientation/") {
                if id == ORIENTATION_INDEX_PATH && self.orient_state.open {
                    let opath = orientation_class_path(Some(&data), &self.orient_state.class_id);
                    self.queue_fetch(&mut effs, &opath, true);
                }
                if self.orient_state.open {
                    self.push_orientation_modal(&mut effs);
                    return json!({ "ok": true, "effects": effs });
                }
            }

            // Re-verify guest access when class/chapter manifests arrive after a deep-link
            let cur_route_snap = self.current_route.clone();
            if let Some(gate_msg) = self.guest_gate_route(&cur_route_snap) {
                self.redirect_guest_to_login(&gate_msg, &mut effs, true);
                return json!({ "ok": true, "effects": effs });
            }
            self.maybe_claim_guest_route(&cur_route_snap, &mut effs);

            // If Examens index arrived while viewing Examens tab, queue individual exam docs for theme filtering
            if let Route::Dashboard { ref class_id, ref tab } = self.current_route.clone() {
                if tab == "examens" && id == format!("data/{class_id}/examen/index.json") {
                    self.queue_exam_docs(&mut effs, class_id);
                }
            }

            // If ExamDetail paper arrived with a theme filter, focus matching exercise
            if let Route::ExamDetail { ref path, ref theme, .. } = self.current_route.clone() {
                if id == Self::canonical_path(path) {
                    self.apply_exam_theme_focus(&mut effs, path, theme.as_deref());
                }
            }

            // If Concours manifest or paper just loaded, fetch/init the quiz
            if let Route::Concours { ref class_id, ref school_id, ref mode, ref path, ref theme } = self.current_route.clone() {
                if path.is_none() && id == format!("data/concours/{school_id}/manifest.json") {
                    if theme.is_some() || mode == "simulation" {
                        self.queue_concours_annales(&mut effs, &data);
                    } else if let Some(qp) = Self::pick_concours_quiz_path(&data, mode) {
                        self.queue_fetch(&mut effs, &qp, false);
                    }
                }
                self.try_init_concours_quiz(class_id, school_id, mode, path.as_deref(), theme.as_deref());
            }

            // Initialize Revision Brain baseline as soon as revision JSON arrives
            if let Route::Revision { ref path, .. } = self.current_route.clone() {
                if id == Self::canonical_path(path) {
                    let _ = self.recompute_revision_progress(&mut effs, false, false);
                }
            }

            // Initialize Quiz when quiz JSON arrives
            if let Route::Quiz { ref class_id, ref chapter_id, ref path } = self.current_route.clone() {
                let canon = Self::canonical_path(path);
                let key = format!("quiz::{class_id}::{chapter_id}::{path}");
                if id == canon && self.quiz_loaded_key != key {
                    if let Some(doc) = self.get_doc(&canon) {
                        self.quiz_state.init_from_doc(class_id, chapter_id, &doc, false, "", "");
                        self.quiz_state.set_source_path(&canon);
                        self.quiz_loaded_key = key;
                    }
                }
            }

            // Directly open first smart exercise when entering a chapter's exercise series
            if let Route::ExerciseList { ref class_id, ref chapter_id } = self.current_route.clone() {
                let man_canon = Self::canonical_path(&format!("data/{class_id}/{chapter_id}/manifest.json"));
                if id == man_canon {
                    if let Some(ex_path) = pick_smart_exercise_path(&data, class_id, chapter_id, &self.store) {
                        let next_route = Route::ExerciseDetail {
                            class_id: class_id.clone(),
                            chapter_id: chapter_id.clone(),
                            ex_path: ex_path.clone(),
                        };
                        let next_hash = next_route.canonical_hash();
                        self.current_route = next_route;
                        self.current_hash = next_hash.clone();
                        self.exo_state.elapsed_sec = 0;
                        self.exo_state.open_hints.clear();
                        self.exo_state.open_sols.clear();
                        self.exo_state.switcher_open = false;
                        self.failed_paths.remove(&Self::canonical_path(&ex_path));
                        self.queue_fetch(&mut effs, &ex_path, false);
                        effs.push(json!({ "type": "set-hash", "hash": next_hash, "silent": true }));
                        effs.push(json!({ "type": "timer", "active": true }));
                        self.push_shell_sync(&mut effs);
                    }
                }
            }

            // Admin Pilotage & Studio hooks
            #[cfg(feature = "admin")]
            if self.is_admin {
                if let Some((ref cid, ref chid)) = self.admin_state.selected_chapter {
                    if id == format!("data/{cid}/{chid}/manifest.json") {
                        self.admin_state.selected_manifest = Some(data.clone());
                    }
                }
                if self.studio_pending_open.as_deref() == Some(id.as_str()) {
                    if let Some(doc) = self.get_doc(&id) {
                        self.studio_state.open_doc(&id, doc);
                    }
                    self.studio_pending_open = None;
                }
                // Populate studio chapter_exercises if a chapter manifest just arrived
                let prefix = format!("data/{}/", self.studio_state.class_id);
                if let Some(rest) = id.strip_prefix(&prefix) {
                    if let Some(ch_id) = rest.strip_suffix("/manifest.json") {
                        if let Some(exs) = data["exercises"].as_array() {
                            self.studio_state.chapter_exercises.insert(ch_id.to_string(), exs.clone());
                        }
                    }
                }
            }

            #[cfg(feature = "admin")]
            if self.is_admin && self.admin_state.tab == "stats" {
                let pilot_manifest = if self.admin_state.pilot_class_id.is_empty() {
                    None
                } else {
                    Some(Self::canonical_path(&self.class_manifest_path(&self.admin_state.pilot_class_id)))
                };
                if id == "data/manifest.json" || pilot_manifest.as_deref() == Some(id.as_str()) {
                    self.request_admin_pilot_sensors(&mut effs);
                }
            }
            #[cfg(feature = "admin")]
            if self.is_admin && self.admin_state.portfolio_student_id.is_some() && !self.admin_state.portfolio_loading {
                if let Some(ref pcid) = self.admin_state.portfolio_class_id {
                    let pf_manifest = Self::canonical_path(&self.class_manifest_path(pcid));
                    if id == pf_manifest {
                        self.push_admin_portfolio_modal(&mut effs);
                    }
                }
            }
        } else {
            self.failed_paths.insert(id.clone());
        }

        // Complete pending full-catalog admin audit once all class manifests finish loading
        #[cfg(feature = "admin")]
        if self.is_admin && self.admin_state.audit_pending {
            let still_loading = self.classes.iter().any(|c| {
                c["id"]
                    .as_str()
                    .map(|cid| {
                        let mp = Self::canonical_path(&self.class_manifest_path(cid));
                        self.in_flight.contains(&mp)
                    })
                    .unwrap_or(false)
            });
            if !still_loading {
                self.admin_state.audit_pending = false;
                self.admin_state.audit_running = false;
                let cache = self.build_admin_class_cache();
                self.admin_state.audit_reports =
                    audit_classes_local(&self.classes, &cache, &self.store.overrides);
                effs.push(json!({
                    "type": "toast",
                    "message": "Audit complet terminé",
                    "tone": "ok"
                }));
            }
        }

        // Re-render current route (skip redundant full re-mounts from background prefetches)
        let mut should_render = match &self.current_route {
            Route::Quiz { .. } | Route::Concours { .. } => self.quiz_state.questions.is_empty() || !self.quiz_loaded_key.is_empty(),
            Route::Revision { path, .. } => {
                let canon = Self::canonical_path(path);
                id == canon || self.get_doc(&canon).is_none()
            }
            _ => true,
        };
        if let Route::Dashboard { ref class_id, ref tab } = self.current_route.clone() {
            let class_canon = Self::canonical_path(&self.class_manifest_path(class_id));
            if self.get_doc(&class_canon).is_some() && id != class_canon && id != "data/manifest.json" {
                let exam_prefix = format!("data/{class_id}/examen/");
                let exam_index = format!("data/{class_id}/examen/index.json");
                let cadre_path = format!("data/{class_id}/examen/cadre_referentiel.json");
                let prob_index = format!("data/{class_id}/problemes/index.json");
                let oly_man = format!("data/{class_id}/olympiad/manifest.json");
                if id == cadre_path {
                    should_render = false;
                } else if id.starts_with(&exam_prefix) && id != exam_index {
                    should_render = false;
                    if tab == "examens" && self.dash_state.exam_filter == "themes" {
                        let exams = self.get_doc(&exam_index);
                        let subbar_html = render_exams_subbar(exams.as_ref(), &self.data_cache, &self.dash_state);
                        let results_html = render_exams_results(class_id, exams.as_ref(), &self.data_cache, &self.dash_state);
                        effs.push(json!({ "type": "patch", "selector": "#exam-subbar", "html": subbar_html }));
                        effs.push(json!({ "type": "patch", "selector": "#exam-results", "html": results_html }));
                        effs.push(json!({ "type": "sync-pill" }));
                    }
                } else if (id == exam_index && tab != "examens")
                    || (id == prob_index && tab != "problemes")
                    || (id == oly_man && tab != "olympiades")
                    || (id.starts_with("data/concours/") && tab != "concours")
                {
                    should_render = false;
                }
            }
        }
        if should_render {
            self.render_current_route(&mut effs, "none");
        }
        if matches!(self.current_route, Route::Dashboard { .. }) {
            self.push_shell_sync(&mut effs);
        }
        if ok && self.print_state.open && self.print_state.scope == "all" {
            self.push_print_modal_effects(&mut effs, false);
        }
        json!({ "ok": true, "effects": effs })
    }

    fn render_current_route(&self, effs: &mut Vec<Value>, transition: &str) {
        self.render_current_route_with_dir(effs, transition, "");
    }

    fn render_current_route_with_dir(&self, effs: &mut Vec<Value>, nav_kind: &str, nav_dir: &str) {
        if let Route::Revision { ref class_id, ref chapter_id, ref path } = self.current_route {
            self.push_revision_blanks_sync(effs, class_id, chapter_id, path);
        }
        let html = self.render_route_html();
        effs.push(json!({
            "type": "mount",
            "selector": "#app",
            "html": html,
            "transition": nav_kind,
            "navKind": nav_kind,
            "navDir": nav_dir
        }));
        if matches!(
            self.current_route,
            Route::RolePicker | Route::Dashboard { .. } | Route::Cadre { .. }
        ) {
            effs.push(json!({ "type": "sync-pill" }));
        }
    }

    fn push_revision_blanks_sync(&self, effs: &mut Vec<Value>, class_id: &str, chapter_id: &str, path: &str) {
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

    fn push_revision_progress_effects(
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

    fn recompute_revision_progress(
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

    fn push_rev_theme_sync(&self, effs: &mut Vec<Value>) {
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

    fn render_route_html(&self) -> String {
        match &self.current_route {
            Route::Login { mode } => render_login_screen(
                mode,
                self.login_error.as_deref(),
                self.student_auth_loading,
                self.is_dark(),
                self.store.is_ar(),
            ),
            Route::RolePicker => {
                if self.classes.is_empty() {
                    if self.failed_paths.contains("data/manifest.json")
                        || !self.in_flight.contains("data/manifest.json")
                    {
                        return load_error_card(
                            "Impossible de charger la liste des classes",
                            "Vérifiez votre connexion puis réessayez.",
                            false,
                        );
                    }
                    return loading_skeleton("Chargement des classes…");
                }
                render_role_picker(&self.classes, &self.role_filter, &self.store, self.is_dark())
            }
            Route::Dashboard { class_id, .. } => {
                let mp = self.class_manifest_path(class_id);
                let canon = Self::canonical_path(&mp);
                let Some(class_doc) = self.get_doc(&canon) else {
                    if self.failed_paths.contains(&canon) || !self.in_flight.contains(&canon) {
                        return load_error_card(
                            "Impossible de charger ce programme",
                            "Le programme demandé n’a pas pu être récupéré. Réessayez ou choisissez une autre classe.",
                            true,
                        );
                    }
                    return loading_skeleton("Chargement du programme…");
                };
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
                let data = DashboardData {
                    class_id,
                    class_doc: &class_doc,
                    problems: problems.as_ref(),
                    exams: exams.as_ref(),
                    exam_docs: &self.data_cache,
                    olympiads: olympiads.as_ref(),
                    concours: concours.as_ref(),
                    concours_schools: concours_schools.as_ref(),
                    concours_manifests,
                    cadre: cadre.as_ref(),
                };
                render_dashboard(&data, &self.dash_state, &self.store, self.is_dark())
            }
            Route::Cadre { class_id } => {
                let path = format!("data/{class_id}/examen/cadre_referentiel.json");
                let cadre = self.get_doc(&path);
                if cadre.is_none() && self.in_flight.contains(&path) {
                    return loading_skeleton("Chargement du cadre référentiel…");
                }
                render_cadre_view(class_id, cadre.as_ref(), &self.dash_state, &self.store)
            }
            Route::Revision { path, .. } => {
                let canon = Self::canonical_path(path);
                let Some(doc) = self.get_doc(&canon) else {
                    if self.failed_paths.contains(&canon) || !self.in_flight.contains(&canon) {
                        return load_error_card(
                            "Impossible de charger cette fiche",
                            "Le contenu de la fiche n’a pas pu être récupéré.",
                            true,
                        );
                    }
                    return loading_skeleton("Chargement de la fiche…");
                };
                render_revision_view(&doc, &self.rev_state, &self.store, self.is_dark(), &self.root_prefix)
            }
            Route::Quiz { .. } | Route::Concours { .. } => {
                if self.quiz_loaded_key.is_empty() && !self.in_flight.is_empty() {
                    return loading_skeleton("Préparation du quiz…");
                }
                if self.quiz_loaded_key.is_empty() && !self.failed_paths.is_empty() {
                    return load_error_card(
                        "Impossible de charger ce sujet",
                        "Le questionnaire demandé n’a pas pu être récupéré.",
                        true,
                    );
                }
                render_quiz_view(&self.quiz_state, self.is_dark(), self.store.is_ar(), &self.root_prefix)
            }
            Route::ExerciseList { class_id, chapter_id } => {
                let man_path = format!("data/{class_id}/{chapter_id}/manifest.json");
                let canon = Self::canonical_path(&man_path);
                let Some(man) = self.get_doc(&canon) else {
                    if self.failed_paths.contains(&canon) || !self.in_flight.contains(&canon) {
                        return load_error_card(
                            "Impossible de charger la série d’exercices",
                            "Le manifeste de ce chapitre n’a pas pu être récupéré.",
                            true,
                        );
                    }
                    return loading_skeleton("Chargement de la série d’exercices…");
                };
                let ch_title = self
                    .get_doc(&self.class_manifest_path(class_id))
                    .and_then(|cd| {
                        cd["chapters"].as_array().and_then(|arr| {
                            arr.iter()
                                .find(|c| c["id"].as_str() == Some(chapter_id.as_str()))
                                .and_then(|c| c["title"].as_str())
                                .map(|s| s.to_string())
                        })
                    })
                    .unwrap_or_else(|| chapter_id.clone());
                render_exercise_list(class_id, chapter_id, &ch_title, &man, &self.store, self.is_dark())
            }
            Route::ExerciseDetail { class_id, chapter_id, ex_path } => {
                let canon = Self::canonical_path(ex_path);
                let Some(ex_doc) = self.get_doc(&canon) else {
                    if self.failed_paths.contains(&canon) || !self.in_flight.contains(&canon) {
                        return load_error_card(
                            "Impossible de charger cet exercice",
                            "Le fichier de l’exercice n’a pas pu être récupéré.",
                            true,
                        );
                    }
                    return loading_skeleton("Chargement de l’exercice…");
                };
                let mut man = self
                    .get_doc(&format!("data/{class_id}/{chapter_id}/manifest.json"))
                    .unwrap_or_else(|| json!({ "exercises": [] }));
                if let Some(arr) = man.get_mut("exercises").and_then(Value::as_array_mut) {
                    for it in arr.iter_mut() {
                        if let Some(p) = it["path"].as_str().map(str::to_string) {
                            let c = Self::canonical_path(&p);
                            if let Some(cached) = self.get_doc(&c) {
                                if let Some(obj) = it.as_object_mut() {
                                    for key in ["title", "topic", "theme", "subtitle", "difficulty", "number", "questions", "points"] {
                                        if !obj.contains_key(key) && !cached[key].is_null() {
                                            obj.insert(key.to_string(), cached[key].clone());
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
                render_exercise_detail(
                    class_id,
                    chapter_id,
                    ex_path,
                    &ex_doc,
                    &man,
                    &self.exo_state,
                    &self.store,
                    self.is_dark(),
                    &self.root_prefix,
                )
            }
            Route::ExamDetail { class_id, path, .. } => {
                let canon = Self::canonical_path(path);
                let Some(exam_doc) = self.get_doc(&canon) else {
                    if self.failed_paths.contains(&canon) || !self.in_flight.contains(&canon) {
                        return load_error_card(
                            "Impossible de charger ce sujet",
                            "Le sujet d’examen n’a pas pu être récupéré.",
                            true,
                        );
                    }
                    return loading_skeleton("Chargement du sujet…");
                };
                render_exam_detail(class_id, path, &exam_doc, &self.exo_state, &self.store, self.is_dark(), &self.root_prefix)
            }
            #[cfg(feature = "admin")]
            Route::Admin { .. } => {
                if !self.store.admin_authed {
                    return render_admin_login(&self.admin_state, self.is_dark());
                }
                let class_cache = self.build_admin_class_cache();
                let panel = match self.admin_state.tab.as_str() {
                    "users" => crate::views::admin_portfolio::render_admin_users_hub(
                        &self.admin_state,
                        &self.store,
                        &self.classes,
                        self.now_ms,
                    ),
                    "pilotage" => render_admin_pilotage(&self.classes, &class_cache, &self.admin_state),
                    "contenu" => render_admin_content(&self.store, &self.admin_state),
                    "stats" => crate::views::admin_portfolio::render_admin_pilot_panel(
                        &self.admin_state,
                        &self.store,
                        &self.classes,
                        &class_cache,
                        self.now_ms,
                    ),
                    "notifications" => crate::views::admin_portfolio::render_admin_notifications_panel(
                        &self.admin_state,
                        &self.store,
                        &self.classes,
                        self.now_ms,
                    ),
                    "journal" => render_admin_journal(&self.store, &self.admin_state.journal_filter),
                    "studio" => {
                        let cdoc = class_cache.get(&self.studio_state.class_id);
                        render_studio(&self.classes, cdoc, &self.studio_state, &self.store, &self.root_prefix)
                    }
                    _ => render_admin_dashboard(&self.classes, &class_cache, &self.store, &self.admin_state, self.now_ms),
                };
                render_admin_shell(&self.admin_state, &self.store, &panel, self.is_dark(), self.now_ms)
            }
        }
    }

    #[cfg(feature = "admin")]
    fn build_admin_class_cache(&self) -> BTreeMap<String, Value> {
        let mut map = BTreeMap::new();
        for c in &self.classes {
            if let Some(cid) = c["id"].as_str() {
                let mp = self.class_manifest_path(cid);
                if let Some(doc) = self.get_doc(&mp) {
                    map.insert(cid.to_string(), doc);
                }
            }
        }
        map
    }

    #[cfg(feature = "admin")]
    fn request_admin_pilot_sensors(&mut self, effs: &mut Vec<Value>) {
        if !self.store.admin_authed {
            return;
        }

        let previous_cid = self.admin_state.pilot_class_id.clone();
        let previous_chid = self.admin_state.pilot_chapter_id.clone();
        let requested_cid = self.admin_state.pilot_class_id.clone();
        let cid = if requested_cid.is_empty() {
            self.classes.first().and_then(|c| c["id"].as_str()).map(str::to_string)
        } else {
            Some(requested_cid)
        };
        let Some(cid) = cid else { return };
        self.admin_state.pilot_class_id = cid.clone();

        let manifest_path = Self::canonical_path(&self.class_manifest_path(&cid));
        let Some(class_doc) = self.get_doc(&manifest_path) else {
            self.failed_paths.remove(&manifest_path);
            self.queue_fetch(effs, &manifest_path, false);
            return;
        };

        let chapters = class_doc["chapters"].as_array();
        let configured_chapter = self.store.class_pilot(&cid)
            .and_then(|p| p["chapterId"].as_str())
            .map(str::to_string);
        let selected_chapter = self.admin_state.pilot_chapter_id.clone();
        let chapter_exists = |candidate: &str| chapters
            .map(|chs| chs.iter().any(|ch| ch["id"].as_str() == Some(candidate)))
            .unwrap_or(false);
        let chid = if !selected_chapter.is_empty() && chapter_exists(&selected_chapter) {
            selected_chapter
        } else if let Some(ch) = configured_chapter.filter(|ch| chapter_exists(ch)) {
            ch
        } else {
            chapters
                .and_then(|chs| chs.first())
                .and_then(|ch| ch["id"].as_str())
                .unwrap_or("")
                .to_string()
        };
        if chid.is_empty() {
            self.admin_state.pilot_sensors_records.clear();
            self.admin_state.pilot_sensors_loading = false;
            self.admin_state.pilot_sensors_error = None;
            return;
        }

        let changed_target = previous_cid != cid || previous_chid != chid;
        self.admin_state.pilot_chapter_id = chid.clone();
        if changed_target {
            self.admin_state.pilot_sensors_records.clear();
            self.admin_state.pilot_sensors_updated_at = None;
        }
        self.admin_state.pilot_sensors_loading = true;
        self.admin_state.pilot_sensors_error = None;
        effs.push(json!({
            "type": "admin-fetch-class-sensors",
            "classId": cid,
            "chapterId": chid,
        }));
    }

    fn op_tick(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        let visible = req["visible"].as_bool().unwrap_or(true);
        match self.current_route.clone() {
            Route::Revision { ref class_id, ref chapter_id, ref path } => {
                // Temps actif uniquement si l'onglet est visible et l'élève actif (< 45 s depuis dernière action)
                let recently_active = self.rev_state.last_activity_at == 0
                    || self.now_ms.saturating_sub(self.rev_state.last_activity_at) <= 45_000;
                if visible && recently_active && self.get_doc(path).is_some() {
                    self.rev_state.pending_active_sec += 1;
                    if self.rev_state.pending_active_sec >= 5 {
                        let delta = self.rev_state.pending_active_sec;
                        self.rev_state.pending_active_sec = 0;
                        let mut sig = self.store.revision_signals(class_id, chapter_id, path);
                        sig.add_active_seconds(delta);
                        let dom_opt = if self.rev_state.dom_blank_counts.is_empty() { None } else { Some(&self.rev_state.dom_blank_counts) };
                        if let Some(doc) = self.get_doc(path) {
                            let topo = json_engine::pedagogy::extract_sheet_topology(&doc, path, dom_opt);
                            let revealed = self.store.revealed_blanks_for_sheet(class_id, chapter_id, path);
                            let prev_pct = self.store.revision_pct(class_id, chapter_id, Some(path));
                            let assessment = json_engine::pedagogy::evaluate_revision_progress(&topo, &sig, &revealed, prev_pct);
                            let mut se = self.store.save_revision_brain_state(
                                class_id,
                                chapter_id,
                                path,
                                &sig,
                                assessment.blanks_total,
                                assessment.pct,
                                self.now_ms,
                            );
                            effs.append(&mut se);
                            if assessment.pct != prev_pct {
                                Self::push_revision_progress_effects(
                                    &mut effs,
                                    assessment.pct,
                                    assessment.blanks_weighted_pct,
                                    assessment.mastery_stage,
                                    &assessment.summary_tooltip,
                                );
                            }
                        }
                    }
                }
            }
            Route::Quiz { .. } | Route::Concours { .. } => {
                if !self.quiz_state.finished && !self.quiz_state.submitted && !self.quiz_state.questions.is_empty() {
                    self.quiz_state.total_elapsed += 1;
                    if self.quiz_state.time_left > 0 {
                        self.quiz_state.time_left -= 1;
                    }
                    if self.quiz_state.time_left == 0 {
                        let ok = self.quiz_state.evaluate_current();
                        effs.push(json!({ "type": "sound", "name": if ok { "ok" } else { "ko" } }));
                        self.record_quiz_step_progress(&mut effs);
                        self.render_current_route(&mut effs, "none");
                    } else {
                        let tm = format!(r#"<bdi dir="ltr">{}</bdi>"#, crate::html::fmt_time(self.quiz_state.time_left));
                        effs.push(json!({ "type": "patch", "selector": "#quiz-timer", "html": tm }));
                        effs.push(json!({ "type": "set-class", "selector": "#quiz-timer", "class": "is-urgent", "on": self.quiz_state.time_left <= 10 }));
                    }
                }
            }
            Route::ExerciseDetail { .. } => {
                if !self.exo_state.timer_paused {
                    self.exo_state.elapsed_sec += 1;
                }
            }
            Route::ExamDetail { .. } => {
                if !self.exo_state.timer_paused {
                    self.exo_state.elapsed_sec += 1;
                    let tm = crate::html::fmt_time(self.exo_state.elapsed_sec);
                    effs.push(json!({ "type": "patch", "selector": "#tm", "html": tm }));
                }
            }
            _ => {}
        }
        json!({ "ok": true, "effects": effs })
    }

    fn op_scroll(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        if let Route::Revision { ref class_id, ref chapter_id, ref path } = self.current_route.clone() {
            self.rev_state.last_activity_at = self.now_ms;
            let ratio = req["ratio"].as_f64().unwrap_or(0.0).clamp(0.0, 1.0);
            let scroll_pct = (ratio * 100.0).round() as u32;
            let mut sig = self.store.revision_signals(class_id, chapter_id, path);
            let mut changed = false;
            if scroll_pct > sig.scroll_pct {
                sig.scroll_pct = scroll_pct;
                changed = true;
            }
            if let Some(arr) = req.get("sections").and_then(Value::as_array) {
                for v in arr {
                    if let Some(si) = v.as_u64() {
                        if sig.visited_sections.insert(si as usize) {
                            changed = true;
                        }
                    }
                }
            }
            if changed {
                let dom_opt = if self.rev_state.dom_blank_counts.is_empty() { None } else { Some(&self.rev_state.dom_blank_counts) };
                if let Some(doc) = self.get_doc(path) {
                    let topo = json_engine::pedagogy::extract_sheet_topology(&doc, path, dom_opt);
                    let revealed = self.store.revealed_blanks_for_sheet(class_id, chapter_id, path);
                    let prev_pct = self.store.revision_pct(class_id, chapter_id, Some(path));
                    let assessment = json_engine::pedagogy::evaluate_revision_progress(&topo, &sig, &revealed, prev_pct);
                    let mut se = self.store.save_revision_brain_state(
                        class_id,
                        chapter_id,
                        path,
                        &sig,
                        assessment.blanks_total,
                        assessment.pct,
                        self.now_ms,
                    );
                    if !se.is_empty() || assessment.pct != prev_pct {
                        effs.append(&mut se);
                        Self::push_revision_progress_effects(
                            &mut effs,
                            assessment.pct,
                            assessment.blanks_weighted_pct,
                            assessment.mastery_stage,
                            &assessment.summary_tooltip,
                        );
                    }
                }
            }
        }
        json!({ "ok": true, "effects": effs })
    }

    fn maybe_emit_announcement_notify(&self, effs: &mut Vec<Value>) {
        if self.is_admin {
            return;
        }
        if let Some(ann) = self.store.active_announcement_for_student() {
            let id = ann["id"].as_str().unwrap_or("");
            let title = ann["title"].as_str().unwrap_or("Mathix");
            let body = ann["body"].as_str().unwrap_or("");
            let url = ann["url"].as_str().unwrap_or("");
            if !id.is_empty() && (!title.is_empty() || !body.is_empty()) {
                effs.push(json!({
                    "type": "native-notify",
                    "id": id,
                    "title": title,
                    "body": body,
                    "url": url,
                }));
            }
        }
    }

    /// Recharge le quiz actif lorsqu'une publication Studio (`overrides`) arrive en direct.
    fn reload_active_route_for_overrides(&mut self) {
        self.quiz_loaded_key.clear();
        match self.current_route.clone() {
            Route::Quiz { class_id, chapter_id, path } => {
                let canon = Self::canonical_path(&path);
                if let Some(doc) = self.get_doc(&canon) {
                    self.quiz_state.init_from_doc(&class_id, &chapter_id, &doc, false, "", "");
                    self.quiz_state.set_source_path(&canon);
                    self.quiz_loaded_key = format!("quiz::{class_id}::{chapter_id}::{path}");
                }
            }
            Route::Concours { class_id, school_id, mode, path, theme } => {
                self.try_init_concours_quiz(&class_id, &school_id, &mode, path.as_deref(), theme.as_deref());
            }
            _ => {}
        }
    }

    fn op_storage_sync(&mut self, req: &Value) -> Value {
        let key = req["key"].as_str().unwrap_or("");
        let val = req["value"].as_str();
        let prev_overrides = if key == crate::store::KEY_OVERRIDES {
            Some(self.store.overrides.clone())
        } else {
            None
        };
        self.store.apply_storage_sync(key, val);
        let overrides_changed = prev_overrides
            .as_ref()
            .map(|prev| *prev != self.store.overrides)
            .unwrap_or(false);
        let mut effs = Vec::new();
        self.push_shell_sync(&mut effs);
        if key == crate::store::KEY_CONFIG {
            self.maybe_emit_announcement_notify(&mut effs);
        }
        if key == KEY_GUEST_QUOTA {
            let cur_snap = self.current_route.clone();
            if let Some(gate_msg) = self.guest_gate_route(&cur_snap) {
                self.redirect_guest_to_login(&gate_msg, &mut effs, true);
                return json!({ "ok": true, "effects": effs });
            }
        }
        if overrides_changed && !self.is_admin {
            self.reload_active_route_for_overrides();
            if !matches!(self.current_route, Route::Login { .. }) {
                self.render_current_route(&mut effs, "none");
            }
            return json!({ "ok": true, "effects": effs });
        }
        let allow_rerender = !matches!(
            self.current_route,
            Route::Login { .. }
                | Route::Revision { .. }
                | Route::Quiz { .. }
                | Route::Concours { .. }
                | Route::ExerciseDetail { .. }
                | Route::ExamDetail { .. }
        );
        if allow_rerender {
            self.render_current_route(&mut effs, "none");
        } else if matches!(self.current_route, Route::Revision { .. }) {
            let _ = self.recompute_revision_progress(&mut effs, false, false);
        }
        json!({ "ok": true, "effects": effs })
    }

    fn op_cloud_sync_apply(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        let prev_overrides = self.store.overrides.clone();
        let (changed, mut seffs) = if self.is_admin {
            self.store.apply_cloud_admin(req)
        } else {
            self.store.apply_cloud_student(req)
        };
        let overrides_changed = self.store.overrides != prev_overrides;
        effs.append(&mut seffs);
        #[cfg(feature = "admin")]
        if self.is_admin {
            self.admin_state.last_sync_at = Some(self.now_ms);
            if changed && self.admin_state.tab == "stats" {
                self.request_admin_pilot_sensors(&mut effs);
            }
        }

        if overrides_changed && !self.is_admin {
            self.reload_active_route_for_overrides();
        }

        let allow_rerender = if self.is_admin {
            #[cfg(feature = "admin")]
            {
                self.store.admin_authed && self.admin_state.tab != "studio"
            }
            #[cfg(not(feature = "admin"))]
            {
                false
            }
        } else if overrides_changed {
            // Une publication Studio a changé : toujours rafraîchir le contenu actif (Révision, Quiz, Exercice, Dashboard)
            !matches!(self.current_route, Route::Login { .. })
        } else {
            // Ne jamais remonter le DOM sur une fiche de révision, un exercice, un examen, un quiz ou la connexion
            // lors d'une simple synchro de progression afin de ne jamais refermer les blocs <details> ouverts.
            !matches!(
                self.current_route,
                Route::Login { .. }
                    | Route::Revision { .. }
                    | Route::Quiz { .. }
                    | Route::Concours { .. }
                    | Route::ExerciseDetail { .. }
                    | Route::ExamDetail { .. }
            )
        };

        if changed {
            if !self.is_admin {
                self.maybe_emit_announcement_notify(&mut effs);
            }
            if allow_rerender {
                self.push_shell_sync(&mut effs);
                self.render_current_route(&mut effs, "none");
            } else if !self.is_admin && matches!(self.current_route, Route::Revision { .. }) {
                // Met à jour la barre de progression en place sans détruire les <details> ouverts
                let _ = self.recompute_revision_progress(&mut effs, false, false);
            }
        }
        if req["manual"].as_bool().unwrap_or(false) {
            let msg = if changed {
                "Synchronisation Cloud terminée (données mises à jour)"
            } else {
                "Synchronisation Cloud à jour"
            };
            effs.push(json!({ "type": "toast", "message": msg, "tone": "ok" }));
        }
        json!({ "ok": true, "changed": changed, "effects": effs })
    }

    fn op_student_auth_state(&mut self, req: &Value) -> Value {
        if self.is_admin {
            return json!({ "ok": true, "effects": [] });
        }
        let mut effs = Vec::new();
        let user = req.get("user").cloned().filter(|v| v.is_object());
        let signed_in = user.is_some();
        let mut prof_effs = self.store.set_google_user(user);
        effs.append(&mut prof_effs);
        if signed_in {
            self.login_error = None;
            if matches!(self.current_route, Route::Login { .. }) {
                let target = self
                    .store
                    .class_id()
                    .map(|cid| format!("#/eleve/{cid}"))
                    .unwrap_or_else(|| "#/eleve".to_string());
                self.navigate_to(&target, &mut effs, true);
                effs.push(json!({ "type": "set-hash", "hash": target, "silent": true }));
                return json!({ "ok": true, "effects": effs });
            }
        }
        if !matches!(
            self.current_route,
            Route::Login { .. }
                | Route::Revision { .. }
                | Route::Quiz { .. }
                | Route::Concours { .. }
                | Route::ExerciseDetail { .. }
                | Route::ExamDetail { .. }
        ) {
            self.push_shell_sync(&mut effs);
            self.render_current_route(&mut effs, "none");
        }
        json!({ "ok": true, "effects": effs })
    }

    fn op_student_phone_auth_result(&mut self, req: &Value) -> Value {
        if self.is_admin {
            return json!({ "ok": true, "effects": [] });
        }
        let mut effs = Vec::new();
        self.student_auth_loading = false;
        let ok = req["ok"].as_bool().unwrap_or(false);
        let silent = req["silent"].as_bool().unwrap_or(false);
        if ok {
            self.login_error = None;
            let user = req.get("user").cloned().filter(|v| v.is_object());
            let mut user_effs = self.store.set_student_user(user);
            effs.append(&mut user_effs);
            effs.push(self.store.set_profile_field("loginSkipped", json!(false)));
            effs.push(json!({ "type": "cloud-sync-pull", "force": true }));
            if !silent {
                effs.push(json!({ "type": "toast", "message": "Connecté avec succès", "tone": "ok" }));
            }
            if matches!(self.current_route, Route::Login { .. }) {
                let target = self
                    .store
                    .class_id()
                    .map(|cid| format!("#/eleve/{cid}"))
                    .unwrap_or_else(|| "#/eleve".to_string());
                self.navigate_to(&target, &mut effs, !silent);
                effs.push(json!({ "type": "set-hash", "hash": target, "silent": true }));
            } else if !matches!(
                self.current_route,
                Route::Revision { .. }
                    | Route::Quiz { .. }
                    | Route::Concours { .. }
                    | Route::ExerciseDetail { .. }
                    | Route::ExamDetail { .. }
            ) {
                self.push_shell_sync(&mut effs);
                self.render_current_route(&mut effs, "none");
            }
        } else if !silent {
            self.login_error = Some(
                req["error"]
                    .as_str()
                    .unwrap_or("Vérifiez votre numéro et votre mot de passe.")
                    .to_string(),
            );
            if matches!(self.current_route, Route::Login { .. }) {
                self.render_current_route(&mut effs, "none");
            } else if let Some(msg) = self.login_error.as_deref() {
                effs.push(json!({ "type": "toast", "message": msg, "tone": "err" }));
            }
        }
        json!({ "ok": true, "effects": effs })
    }

    #[cfg(feature = "admin")]
    fn op_auth_status(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        let mode = req["mode"].as_str().unwrap_or("env").to_string();
        let authenticated = req["authenticated"].as_bool().unwrap_or(false);
        self.admin_state.auth_mode = mode;
        self.admin_state.auth_loading = false;
        self.admin_state.session_expires_at = req["expiresAt"].as_u64();
        if let Some(b) = req["backend"].as_str() {
            self.admin_state.backend_kind = b.to_string();
        }
        if let Some(p) = req["persistence"].as_str() {
            self.admin_state.persistence_kind = p.to_string();
        }
        self.store.admin_authed = authenticated;
        if authenticated {
            effs.push(json!({ "type": "cloud-sync-pull", "force": true }));
            effs.push(json!({ "type": "health-fetch" }));
            if self.admin_state.tab == "stats" {
                self.request_admin_pilot_sensors(&mut effs);
            }
        }
        self.render_current_route(&mut effs, "none");
        json!({ "ok": true, "effects": effs })
    }

    #[cfg(feature = "admin")]
    fn op_auth_result(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        self.admin_state.auth_loading = false;
        let ok = req["ok"].as_bool().unwrap_or(false);
        let silent = req["silent"].as_bool().unwrap_or(false);
        let manual = req["manual"].as_bool().unwrap_or(false);
        if ok {
            self.store.admin_authed = true;
            self.admin_state.login_error = None;
            self.admin_state.remaining_attempts = None;
            self.admin_state.retry_after_sec = None;
            if let Some(exp) = req["expiresAt"].as_u64() {
                self.admin_state.session_expires_at = Some(exp);
            }
            if let Some(m) = req["mode"].as_str() {
                self.admin_state.auth_mode = m.to_string();
            }
            if let Some(b) = req["backend"].as_str() {
                self.admin_state.backend_kind = b.to_string();
            }
            if let Some(p) = req["persistence"].as_str() {
                self.admin_state.persistence_kind = p.to_string();
            }
            if manual {
                effs.push(json!({ "type": "toast", "message": "Session prolongée de 4 heures", "tone": "ok" }));
            } else if !silent {
                effs.push(self.store.push_activity("admin-login", "Connexion console administration", "admin", self.now_ms));
                effs.push(json!({ "type": "cloud-sync-pull", "force": true }));
                effs.push(json!({ "type": "health-fetch" }));
                if self.admin_state.tab == "stats" {
                    self.request_admin_pilot_sensors(&mut effs);
                }
            }
        } else {
            self.store.admin_authed = false;
            self.admin_state.session_expires_at = None;
            self.admin_state.server_health = None;
            self.admin_state.remaining_attempts = req["remainingAttempts"].as_u64();
            self.admin_state.retry_after_sec = req["retryAfterSec"].as_u64();
            self.admin_state.login_error = Some(
                req["error"]
                    .as_str()
                    .unwrap_or("Code d’accès incorrect.")
                    .to_string(),
            );
        }
        self.render_current_route(&mut effs, "none");
        json!({ "ok": true, "effects": effs })
    }

    #[cfg(feature = "admin")]
    fn op_health_result(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        if req["ok"].as_bool().unwrap_or(false) {
            let data = req["data"].clone();
            if let Some(b) = data["backend"].as_str() {
                self.admin_state.backend_kind = b.to_string();
            }
            if let Some(p) = data["persistence"].as_str() {
                self.admin_state.persistence_kind = p.to_string();
            }
            self.admin_state.server_health = Some(data);
            if self.store.admin_authed && self.admin_state.tab == "dashboard" {
                self.render_current_route(&mut effs, "none");
            }
        }
        json!({ "ok": true, "effects": effs })
    }

    #[cfg(feature = "admin")]
    fn push_studio_media_editor_modal(&self, effs: &mut Vec<Value>) {
        let subj = if self.studio_state.media_subject.is_empty() {
            "Images du contenu".to_string()
        } else {
            format!("Images — {}", self.studio_state.media_subject)
        };
        effs.push(json!({
            "type": "modal",
            "open": true,
            "wide": true,
            "portfolio": false,
            "title": subj,
            "subtitle": "Importez depuis votre ordinateur (stockage cloud Firestore), choisissez dans la médiathèque ou configurez le placement",
            "body": render_block_media_modal(&self.studio_state, &self.admin_state.media_items, &self.root_prefix),
            "footer": render_block_media_footer(self.studio_state.media_draft.len())
        }));
    }

    #[cfg(feature = "admin")]
    fn push_studio_resource_manager_modal(&self, effs: &mut Vec<Value>) {
        let Some(ref ch_id) = self.studio_state.res_modal_ch_id else { return };
        let mp = self.class_manifest_path(&self.studio_state.class_id);
        let cdoc = self.get_doc(&mp);
        let ch = cdoc
            .as_ref()
            .and_then(|d| d["chapters"].as_array())
            .and_then(|arr| arr.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str())))
            .cloned();
        let ex_man_path = format!("data/{}/{ch_id}/manifest.json", self.studio_state.class_id);
        let ex_list = self
            .get_doc(&ex_man_path)
            .and_then(|d| d["exercises"].as_array().cloned())
            .or_else(|| self.studio_state.chapter_exercises.get(ch_id).cloned())
            .unwrap_or_default();
        let ch_title = ch
            .as_ref()
            .and_then(|c| c["title"].as_str())
            .unwrap_or(ch_id.as_str());
        effs.push(json!({
            "type": "modal",
            "open": true,
            "wide": true,
            "portfolio": false,
            "title": "Ressources & import JSON du chapitre",
            "subtitle": ch_title,
            "body": render_resource_manager_modal(&self.studio_state, ch.as_ref(), &ex_list),
            "footer": ""
        }));
    }

    #[cfg(feature = "admin")]
    fn sync_studio_preview(&mut self, effs: &mut Vec<Value>) {
        let base_dir = self.studio_state.base_dir();
        if let Some(ref doc) = self.studio_state.draft_doc {
            self.studio_state.raw_json = serde_json::to_string_pretty(doc).unwrap_or_else(|_| doc.to_string());
            let prev_html = render_live_preview_ext(doc, &self.studio_state.kind, &base_dir, &self.root_prefix);
            self.studio_state.recompute_dirty();
            effs.push(json!({ "type": "patch", "selector": "#st-live-preview", "html": prev_html }));
        }
    }

    #[cfg(feature = "admin")]
    fn sync_studio_quiz_count_for_path(&mut self, quiz_path: &str, question_count: usize, effs: &mut Vec<Value>) {
        let clean = Self::canonical_path(quiz_path);
        let parts: Vec<&str> = clean.split('/').collect();
        if parts.len() < 4 || parts[0] != "data" || parts[3] != "quiz" {
            return;
        }
        let cid = parts[1];
        let ch_id = parts[2];
        let class_mp = self.class_manifest_path(cid);
        let Some(mut cdoc) = self.get_doc(&class_mp) else { return };
        let mut changed = false;
        if let Some(ch) = cdoc
            .get_mut("chapters")
            .and_then(Value::as_array_mut)
            .and_then(|arr| arr.iter_mut().find(|c| c["id"].as_str() == Some(ch_id)))
            .and_then(Value::as_object_mut)
        {
            let is_primary = ch
                .get("quizzes")
                .and_then(Value::as_array)
                .and_then(|a| a.first())
                .and_then(|q| q["path"].as_str())
                .map(|p| Self::canonical_path(p) == clean)
                .unwrap_or(false);
            if is_primary && ch.get("quizCount").and_then(Value::as_u64) != Some(question_count as u64) {
                ch.insert("quizCount".into(), json!(question_count));
                changed = true;
            }
        }
        if changed {
            let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_else(|_| cdoc.to_string());
            let mut pe = self.store.publish_override(&class_mp, &raw, "Maj quizCount", self.now_ms);
            effs.append(&mut pe);
            self.data_cache.insert(class_mp, cdoc);
        }
    }

    #[cfg(feature = "admin")]
    fn op_media_result(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        self.admin_state.media_loading = false;
        if req["ok"].as_bool().unwrap_or(false) {
            self.admin_state.media_items = req["files"].as_array().cloned().unwrap_or_default();
            if self.studio_state.media_target.is_some() {
                if self.studio_state.media_pick_gallery {
                    self.push_studio_media_editor_modal(&mut effs);
                }
            } else {
                effs.push(json!({
                    "type": "modal",
                    "open": true,
                    "wide": true,
                    "title": "Médiathèque",
                    "subtitle": "Importez des images (stockage cloud Firestore + compression automatique) ou copiez leur JSON",
                    "body": render_media_modal(&self.admin_state.media_items, false, &self.root_prefix),
                    "footer": ""
                }));
            }
        } else if self.studio_state.media_target.is_none() {
            let err = req["error"].as_str().unwrap_or("Impossible de charger la médiathèque.");
            effs.push(json!({ "type": "toast", "message": err, "tone": "err" }));
        }
        json!({ "ok": true, "effects": effs })
    }

    #[cfg(feature = "admin")]
    fn op_media_uploaded(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        if !req["ok"].as_bool().unwrap_or(false) {
            return json!({ "ok": true, "effects": effs });
        }
        let items = req["items"].as_array().cloned().unwrap_or_default();
        let is_blk = req["target"]["mode"].as_str() == Some("block-editor")
            && self.studio_state.media_target.is_some();
        if is_blk {
            for it in &items {
                let url = it["url"].as_str().unwrap_or("");
                if url.is_empty() {
                    continue;
                }
                let name = it["name"].as_str().unwrap_or("Figure");
                let stem = name.rsplit_once('.').map(|(a, _)| a).unwrap_or(name);
                let mut m = serde_json::Map::new();
                m.insert("src".into(), json!(url));
                m.insert("alt".into(), json!(stem));
                m.insert("position".into(), json!("bottom"));
                m.insert("width".into(), json!("68%"));
                if let Some(w) = it["width"].as_u64().filter(|&n| n > 0) {
                    m.insert("naturalWidth".into(), json!(w));
                }
                if let Some(h) = it["height"].as_u64().filter(|&n| n > 0) {
                    m.insert("naturalHeight".into(), json!(h));
                }
                self.studio_state.media_draft.push(Value::Object(m));
            }
            self.push_studio_media_editor_modal(&mut effs);
        }
        json!({ "ok": true, "effects": effs })
    }

    #[cfg(feature = "admin")]
    fn op_studio_import_files_loaded(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        let files = req["files"].as_array().cloned().unwrap_or_default();
        self.studio_state.import_entries.clear();
        self.studio_state.import_message = None;
        for f in files {
            let name = f["name"].as_str().unwrap_or("import.json");
            let text = f["text"].as_str().unwrap_or("");
            let parsed = json_engine::studio::op_studio_parse_import(&json!({
                "source": name,
                "text": text
            }));
            if let Some(arr) = parsed["entries"].as_array() {
                self.studio_state.import_entries.extend(arr.iter().cloned());
            }
        }
        self.push_studio_resource_manager_modal(&mut effs);
        json!({ "ok": true, "effects": effs })
    }

    #[cfg(feature = "admin")]
    fn push_admin_portfolio_modal(&self, effs: &mut Vec<Value>) {
        let class_cache = self.build_admin_class_cache();
        let (title, subtitle, body, footer, _) = crate::views::admin_portfolio::render_student_portfolio_modal(
            &self.admin_state,
            &self.store,
            &class_cache,
            self.now_ms,
        );
        effs.push(json!({
            "type": "modal",
            "open": true,
            "wide": true,
            "portfolio": true,
            "preserveScroll": true,
            "title": title,
            "subtitle": subtitle,
            "body": body,
            "footer": footer,
        }));
    }

    #[cfg(feature = "admin")]
    fn op_admin_student_detail_result(&mut self, req: &Value) -> Value {
        let sid = req["studentId"].as_str().unwrap_or("");
        if self.admin_state.portfolio_student_id.as_deref() != Some(sid) {
            return json!({ "ok": true, "effects": [] });
        }
        self.admin_state.portfolio_loading = false;
        let mut effs = Vec::new();
        if req["ok"].as_bool().unwrap_or(false) {
            let rec = req.get("record").filter(|v| v.is_object()).cloned();
            if let Some(ref r) = rec {
                if let Some(rcid) = r["profile"]["classId"].as_str().filter(|s| !s.is_empty()) {
                    self.admin_state.portfolio_class_id = Some(rcid.to_string());
                    let mp = self.class_manifest_path(rcid);
                    self.queue_fetch(&mut effs, &mp, false);
                }
            }
            self.admin_state.portfolio_record = rec;
            self.admin_state.portfolio_error = None;
        } else {
            self.admin_state.portfolio_record = None;
            self.admin_state.portfolio_error = Some(
                req["error"].as_str().unwrap_or("Dossier élève indisponible.").to_string(),
            );
        }
        self.push_admin_portfolio_modal(&mut effs);
        json!({ "ok": true, "effects": effs })
    }

    #[cfg(feature = "admin")]
    fn op_admin_class_sensors_result(&mut self, req: &Value) -> Value {
        let cid = req["classId"].as_str().unwrap_or("");
        let chid = req["chapterId"].as_str().unwrap_or("");
        if self.admin_state.tab != "stats"
            || self.admin_state.pilot_class_id != cid
            || self.admin_state.pilot_chapter_id != chid
        {
            return json!({ "ok": true, "effects": [] });
        }

        self.admin_state.pilot_sensors_loading = false;
        if req["ok"].as_bool().unwrap_or(false) {
            self.admin_state.pilot_sensors_records = req["records"].as_array().cloned().unwrap_or_default();
            self.admin_state.pilot_sensors_error = None;
            self.admin_state.pilot_sensors_updated_at = Some(self.now_ms);
        } else {
            self.admin_state.pilot_sensors_records.clear();
            self.admin_state.pilot_sensors_error = Some(
                req["error"].as_str().unwrap_or("Impossible de charger les données de la classe.").to_string(),
            );
            self.admin_state.pilot_sensors_updated_at = None;
        }
        let mut effs = Vec::new();
        self.render_current_route(&mut effs, "none");
        json!({ "ok": true, "effects": effs })
    }

    #[cfg(feature = "admin")]
    fn op_admin_user_mutate_result(&mut self, req: &Value) -> Value {
        let mut effs = Vec::new();
        if req["ok"].as_bool().unwrap_or(false) {
            let act = req["adminAction"].as_str().unwrap_or("");
            let msg = match act {
                "user-set-password" => "Mot de passe mis à jour avec succès",
                "user-delete" => "Compte supprimé du serveur",
                _ => "Compte mis à jour",
            };
            effs.push(json!({ "type": "modal", "open": false }));
            effs.push(json!({ "type": "toast", "message": msg, "tone": "ok" }));
            self.render_current_route(&mut effs, "none");
        }
        json!({ "ok": true, "effects": effs })
    }

    fn op_file_import(&mut self, req: &Value) -> Value {
        let raw = req["text"].as_str().unwrap_or("");
        let mut effs = Vec::new();
        match self.store.import_backup(raw) {
            Ok(mut seffs) => {
                effs.append(&mut seffs);
                effs.push(json!({ "type": "toast", "message": "Sauvegarde restaurée avec succès", "tone": "ok" }));
                self.push_shell_sync(&mut effs);
                self.render_current_route(&mut effs, "none");
            }
            Err(e) => {
                effs.push(json!({ "type": "toast", "message": e, "tone": "err" }));
            }
        }
        json!({ "ok": true, "effects": effs })
    }

    fn record_quiz_step_progress(&mut self, effs: &mut Vec<Value>) {
        if !self.quiz_state.is_concours {
            let mut qe = self.store.record_quiz_answered(
                &self.quiz_state.class_id,
                &self.quiz_state.chapter_id,
                self.quiz_state.history.len(),
                self.quiz_state.questions.len(),
                self.now_ms,
            );
            effs.append(&mut qe);
        }
    }

    fn toggle_theme(&mut self, effs: &mut Vec<Value>) {
        let next = if self.is_dark() { "light" } else { "dark" };
        effs.push(self.store.set_profile_field("theme", json!(next)));
        self.push_shell_sync(effs);
    }

    fn op_event(&mut self, req: &Value) -> Value {
        let action = req["action"].as_str().unwrap_or("");
        let data = &req["data"];
        let value = req["value"].as_str().unwrap_or("");
        let checked = req["checked"].as_bool().unwrap_or(false);
        let mut effs = Vec::new();

        match action {
            // === Global shell & sidebar ===
            "retry-load" => {
                self.failed_paths.clear();
                if self.classes.is_empty() {
                    self.queue_fetch(&mut effs, "data/manifest.json", false);
                }
                let cur = self.current_hash.clone();
                self.navigate_to(&cur, &mut effs, false);
            }
            "sb-toggle" => {
                self.toggle_student_sidebar(&mut effs);
            }
            "sb-theme" | "toggle-theme" => {
                self.toggle_theme(&mut effs);
                if matches!(self.current_route, Route::Revision { .. }) {
                    self.push_rev_theme_sync(&mut effs);
                }
            }
            "toggle-lang" => {
                let next = if self.store.is_ar() { "fr" } else { "ar" };
                effs.push(self.store.set_profile_field("lang", json!(next)));
                self.push_shell_sync(&mut effs);
                self.render_current_route(&mut effs, "none");
                effs.push(json!({ "type": "sound", "name": "tap" }));
            }
            "set-lang" => {
                let next = if value == "ar" || data["lang"].as_str() == Some("ar") { "ar" } else { "fr" };
                if next != self.store.lang() {
                    if next == "ar" {
                        let cur_pal = self.store.palette().to_string();
                        if cur_pal != "mineral" {
                            let _ = self.store.set_profile_field("frPalette", json!(cur_pal));
                        }
                        let _ = self.store.set_profile_field("paletteVer", json!(2));
                        let _ = self.store.set_profile_field("palette", json!("mineral"));
                    } else {
                        let restore_pal = self
                            .store
                            .profile
                            .get("frPalette")
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty() && *s != "botanique")
                            .unwrap_or("quizlet")
                            .to_string();
                        let _ = self.store.set_profile_field("paletteVer", json!(2));
                        let _ = self.store.set_profile_field("palette", json!(restore_pal));
                    }
                    effs.push(self.store.set_profile_field("lang", json!(next)));
                    self.push_shell_sync(&mut effs);
                    self.render_current_route(&mut effs, "none");
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                }
            }
            "set-theme" => {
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
            "set-class" => {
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
            "settings-pick-class" => {
                if !self.is_admin {
                    effs.push(json!({ "type": "dialog", "selector": "#set", "open": false }));
                    self.navigate_to("#/eleve", &mut effs, true);
                    effs.push(json!({ "type": "set-hash", "hash": "#/eleve", "silent": true }));
                }
            }
            "sb-orient" => {
                if !self.is_admin {
                    if let Some(cid) = self.active_student_class_id().map(str::to_string) {
                        if self.orient_state.class_id != cid {
                            self.orient_state.class_id = cid;
                            self.orient_state.detail_modes.clear();
                        }
                    }
                    self.orient_state.open = true;
                    self.help_open = false;
                    self.push_shell_sync(&mut effs);
                    self.queue_orientation_docs(&mut effs);
                    self.push_orientation_modal(&mut effs);
                }
            }
            "sb-help" => {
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
            "open-settings" => {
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
            "login-mode" => {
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
            "go-login" => {
                if !self.is_admin {
                    self.login_error = None;
                    self.student_auth_loading = false;
                    effs.push(json!({ "type": "dialog", "selector": "#set", "open": false }));
                    self.navigate_to("#/connexion", &mut effs, true);
                    effs.push(json!({ "type": "set-hash", "hash": "#/connexion", "silent": true }));
                }
            }
            "require-account" => {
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
                                "سجّل دخولك بحساب Mathix لفتح هذا العنصر.".into()
                            } else {
                                "Connectez-vous avec votre compte Mathix pour débloquer cet élément.".into()
                            }
                        }
                    };
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                    self.redirect_guest_to_login(&msg, &mut effs, true);
                }
            }
            "student-phone-submit" => {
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
            "student-google-login" => {
                if !self.is_admin {
                    effs.push(json!({ "type": "firebase-google-login" }));
                }
            }
            "student-logout" | "student-google-logout" => {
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
            "student-continue-guest" => {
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
            "set-palette" => {
                let pal = data["pal"].as_str().unwrap_or("quizlet");
                let _ = self.store.set_profile_field("paletteVer", json!(2));
                if !self.store.is_ar() {
                    let _ = self.store.set_profile_field("frPalette", json!(pal));
                }
                effs.push(self.store.set_profile_field("palette", json!(pal)));
                self.push_shell_sync(&mut effs);
                effs.push(json!({ "type": "sound", "name": "tap" }));
            }
            "toggle-sound" => {
                self.store.muted = !self.store.muted;
                effs.push(storage_str_effect(KEY_MUTED, Some(if self.store.muted { "1" } else { "0" }), false));
                let on = !self.store.muted;
                effs.push(json!({ "type": "set-attr", "selector": "#sw-sound", "attr": "aria-checked", "value": if on { "true" } else { "false" } }));
                effs.push(json!({ "type": "set-class", "selector": "#sw-sound", "class": "is-on", "on": on }));
                if on {
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                }
            }
            "toggle-free" => {
                let next = !self.store.free_mode();
                effs.push(self.store.set_profile_field("freeMode", json!(next)));
                effs.push(json!({ "type": "set-attr", "selector": "#sw-free", "attr": "aria-checked", "value": if next { "true" } else { "false" } }));
                effs.push(json!({ "type": "set-class", "selector": "#sw-free", "class": "is-on", "on": next }));
                if matches!(self.current_route, Route::Dashboard { .. }) {
                    self.render_current_route(&mut effs, "none");
                }
            }
            "settings-save" => {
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
                    if lang_v == "ar" {
                        let cur_pal = self.store.palette().to_string();
                        if cur_pal != "mineral" {
                            let _ = self.store.set_profile_field("frPalette", json!(cur_pal));
                        }
                        let _ = self.store.set_profile_field("paletteVer", json!(2));
                        let _ = self.store.set_profile_field("palette", json!("mineral"));
                    } else {
                        let restore_pal = self
                            .store
                            .profile
                            .get("frPalette")
                            .and_then(Value::as_str)
                            .filter(|s| !s.is_empty() && *s != "botanique")
                            .unwrap_or("quizlet")
                            .to_string();
                        let _ = self.store.set_profile_field("paletteVer", json!(2));
                        let _ = self.store.set_profile_field("palette", json!(restore_pal));
                    }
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
            "export-backup" => {
                let content = self.store.export_backup(self.now_ms);
                effs.push(json!({
                    "type": "download",
                    "filename": "mathix-sauvegarde.json",
                    "content": content
                }));
                let msg = if self.store.is_ar() { "تم تحميل النسخة الاحتياطية" } else { "Sauvegarde téléchargée" };
                effs.push(json!({ "type": "toast", "message": msg, "tone": "ok" }));
            }
            "reset-progress" => {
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
            "cloud-sync" => {
                effs.push(json!({ "type": "cloud-sync-now" }));
            }

            // === Modals & Lightbox ===
            "modal-close" => {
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
            "modal-closed" => {
                if self.orient_state.open || self.help_open {
                    self.orient_state.open = false;
                    self.help_open = false;
                    self.push_shell_sync(&mut effs);
                }
            }
            "orient-tab" => {
                let tab = data["otab"].as_str().unwrap_or("programme").to_string();
                self.orient_state.active_tab = tab.clone();
                for t in ["programme", "conseils", "filieres"] {
                    effs.push(json!({
                        "type": "set-attr",
                        "selector": format!(r#"[data-action="orient-tab"][data-otab="{t}"]"#),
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
                );
                effs.push(json!({ "type": "patch", "selector": "#orient-list", "html": html, "animate": true }));
                effs.push(json!({ "type": "sound", "name": "tap" }));
            }
            "orient-mode" => {
                if let Some(ch) = data["ch"].as_str().and_then(|s| s.parse::<u32>().ok()) {
                    let mode = data["mode"].as_str().unwrap_or("contents").to_string();
                    self.orient_state.detail_modes.insert(ch, mode.clone());
                    for m in ["contents", "capacities", "recommendations"] {
                        effs.push(json!({
                            "type": "set-attr",
                            "selector": format!(r#"[data-action="orient-mode"][data-ch="{ch}"][data-mode="{m}"]"#),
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
            "media-zoom" => {
                let src = data["src"].as_str().unwrap_or("");
                let alt = data["alt"].as_str().unwrap_or("");
                let cap = data["cap"].as_str().unwrap_or("");
                effs.push(json!({
                    "type": "lightbox",
                    "open": true,
                    "html": render_lightbox_html(src, alt, cap)
                }));
            }
            "lightbox-close" => {
                effs.push(json!({ "type": "lightbox", "open": false }));
            }

            // === Role Picker ===
            "role-filter" => {
                let filter = data["filter"].as_str().unwrap_or("all").to_string();
                self.role_filter = filter.clone();
                for f in ["all", "lycee", "college"] {
                    effs.push(json!({
                        "type": "set-attr",
                        "selector": format!(r#"[data-action="role-filter"][data-filter="{f}"]"#),
                        "attr": "aria-pressed",
                        "value": if f == filter { "true" } else { "false" }
                    }));
                }
                let html = render_role_results(&self.classes, &self.role_filter, &self.store);
                effs.push(json!({ "type": "patch", "selector": "#role-results", "html": html, "animate": true }));
                effs.push(json!({ "type": "sync-pill" }));
            }
            "pick-class" => {
                if let Some(cid) = data["class"].as_str() {
                    effs.push(self.store.set_profile_field("classId", json!(cid)));
                }
            }

            // === Dashboard & Cadre ===
            "dash-tab" => {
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
                            exam_docs: &self.data_cache,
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
                                "selector": format!(r#"#nav-tabs [data-action="dash-tab"][data-tab="{t}"]"#),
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
                        effs.push(json!({
                            "type": "patch",
                            "selector": "#dash-panel",
                            "html": panel_html,
                            "animate": true,
                            "dir": dir
                        }));
                        effs.push(json!({ "type": "sync-pill" }));
                    } else {
                        self.render_current_route(&mut effs, "none");
                    }
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                }
            }
            "dash-toggle-chapter" => {
                let ch = data["ch"].as_str().unwrap_or("").to_string();
                let prev_open = match self.dash_state.open_chapter_id.as_deref() {
                    Some(cur) => cur.to_string(),
                    None => {
                        if let Route::Dashboard { ref class_id, .. } = self.current_route {
                            self.get_doc(&self.class_manifest_path(class_id))
                                .and_then(|d| self.store.default_open_chapter_id(class_id, &d))
                                .unwrap_or_default()
                        } else {
                            String::new()
                        }
                    }
                };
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
                        "selector": format!(r#"[data-action="dash-toggle-chapter"][data-ch="{prev_open}"]"#),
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
                        "selector": format!(r#"[data-action="dash-toggle-chapter"][data-ch="{next_open}"]"#),
                        "attr": "aria-expanded",
                        "value": "true"
                    }));
                }
                self.push_shell_sync(&mut effs);
            }
            "prob-theme" => {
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
                    effs.push(json!({ "type": "sync-pill" }));
                    self.push_shell_sync(&mut effs);
                }
            }
            "prob-diff" => {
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
                    effs.push(json!({ "type": "sync-pill" }));
                }
            }
            "prob-status" => {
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
                    effs.push(json!({ "type": "sync-pill" }));
                }
            }
            "prob-reset" => {
                self.dash_state.prob_theme.clear();
                self.dash_state.prob_diff.clear();
                self.dash_state.prob_status.clear();
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let probs = self.get_doc(&format!("data/{class_id}/problemes/index.json"));
                    let html = render_problems_view(class_id, probs.as_ref(), &self.dash_state, &self.store);
                    effs.push(json!({ "type": "patch", "selector": "#prob-view", "html": html }));
                    effs.push(json!({ "type": "sync-pill" }));
                    self.push_shell_sync(&mut effs);
                }
            }
            "exam-filter" => {
                let filter = data["filter"].as_str().unwrap_or("").to_string();
                self.dash_state.exam_filter = filter.clone();
                if filter != "year" {
                    self.dash_state.exam_year.clear();
                }
                if filter != "themes" {
                    self.dash_state.exam_theme.clear();
                }
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    for f in ["", "year", "themes", "simulations"] {
                        effs.push(json!({
                            "type": "set-attr",
                            "selector": format!(r#"[data-action="exam-filter"][data-filter="{f}"]"#),
                            "attr": "aria-pressed",
                            "value": if f == filter { "true" } else { "false" }
                        }));
                    }
                    let exams = self.get_doc(&format!("data/{class_id}/examen/index.json"));
                    let sub_html = render_exams_subbar(exams.as_ref(), &self.data_cache, &self.dash_state);
                    let res_html = render_exams_results(class_id, exams.as_ref(), &self.data_cache, &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#exam-subbar", "html": sub_html }));
                    effs.push(json!({ "type": "patch", "selector": "#exam-results", "html": res_html }));
                    effs.push(json!({ "type": "sync-pill" }));
                    self.push_shell_sync(&mut effs);
                }
            }
            "exam-year" => {
                let yr = data["year"].as_str().unwrap_or("").to_string();
                let next_yr = if !yr.is_empty() && self.dash_state.exam_year == yr {
                    String::new()
                } else {
                    yr
                };
                self.dash_state.exam_year = next_yr.clone();
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let exams = self.get_doc(&format!("data/{class_id}/examen/index.json"));
                    let mut years = vec![String::new()];
                    if let Some(arr) = exams
                        .as_ref()
                        .and_then(|d| d.get("examens").or_else(|| d.get("exams")))
                        .and_then(Value::as_array)
                    {
                        for ex in arr {
                            if let Some(y) = ex.get("year").and_then(Value::as_u64) {
                                let ys = y.to_string();
                                if !years.contains(&ys) {
                                    years.push(ys);
                                }
                            }
                        }
                    }
                    for y in years {
                        effs.push(json!({
                            "type": "set-attr",
                            "selector": format!(r#"[data-action="exam-year"][data-year="{y}"]"#),
                            "attr": "aria-pressed",
                            "value": if y == next_yr { "true" } else { "false" }
                        }));
                    }
                    let html = render_exams_results(class_id, exams.as_ref(), &self.data_cache, &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#exam-results", "html": html }));
                    effs.push(json!({ "type": "sync-pill" }));
                }
            }
            "exam-session" => {
                let sess = data["session"].as_str().unwrap_or("").to_string();
                self.dash_state.exam_session = sess;
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let exams = self.get_doc(&format!("data/{class_id}/examen/index.json"));
                    let sub_html = render_exams_subbar(exams.as_ref(), &self.data_cache, &self.dash_state);
                    let res_html = render_exams_results(class_id, exams.as_ref(), &self.data_cache, &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#exam-subbar", "html": sub_html }));
                    effs.push(json!({ "type": "patch", "selector": "#exam-results", "html": res_html }));
                    effs.push(json!({ "type": "sync-pill" }));
                }
            }
            "exam-theme" => {
                let theme = data["theme"].as_str().unwrap_or("").to_string();
                let next_theme = if !theme.is_empty() && self.dash_state.exam_theme == theme {
                    String::new()
                } else {
                    theme
                };
                self.dash_state.exam_theme = next_theme.clone();
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let exams = self.get_doc(&format!("data/{class_id}/examen/index.json"));
                    let mut tids = vec![String::new()];
                    for (tid, _) in exam_themes_list(exams.as_ref(), &self.data_cache) {
                        tids.push(tid);
                    }
                    for tid in tids {
                        effs.push(json!({
                            "type": "set-attr",
                            "selector": format!(r#"[data-action="exam-theme"][data-theme="{tid}"]"#),
                            "attr": "aria-pressed",
                            "value": if tid == next_theme { "true" } else { "false" }
                        }));
                    }
                    let html = render_exams_results(class_id, exams.as_ref(), &self.data_cache, &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#exam-results", "html": html }));
                    effs.push(json!({ "type": "sync-pill" }));
                }
            }
            "oly-scope" => {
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
                    effs.push(json!({ "type": "sync-pill" }));
                }
            }
            "oly-year" => {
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
                    effs.push(json!({ "type": "sync-pill" }));
                }
            }
            "oly-sort" => {
                self.dash_state.oly_asc = !self.dash_state.oly_asc;
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let oly = self.get_doc(&format!("data/{class_id}/olympiad/manifest.json"));
                    let html = render_olympiads_view(class_id, oly.as_ref(), &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#oly-view", "html": html }));
                    effs.push(json!({ "type": "sync-pill" }));
                }
            }
            "oly-reset" => {
                self.dash_state.oly_scope.clear();
                self.dash_state.oly_year.clear();
                if let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
                    let oly = self.get_doc(&format!("data/{class_id}/olympiad/manifest.json"));
                    let html = render_olympiads_view(class_id, oly.as_ref(), &self.dash_state);
                    effs.push(json!({ "type": "patch", "selector": "#oly-view", "html": html }));
                    effs.push(json!({ "type": "sync-pill" }));
                }
            }
            "conc-school" => {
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
                            exam_docs: &self.data_cache,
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
                        effs.push(json!({ "type": "sync-pill" }));
                        effs.push(json!({ "type": "sound", "name": "tap" }));
                    }
                }
            }
            "conc-kind" => {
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
                                "selector": format!(r#"[data-action="conc-kind"][data-kind="{k}"]"#),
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
                            exam_docs: &self.data_cache,
                            olympiads: None,
                            concours: concours.as_ref(),
                            concours_schools: concours_schools.as_ref(),
                            concours_manifests,
                            cadre: None,
                        };
                        let res_html = render_concours_results(&dd, &self.dash_state);
                        effs.push(json!({ "type": "patch", "selector": "#conc-results", "html": res_html }));
                        effs.push(json!({ "type": "sync-pill" }));
                    }
                }
            }
            "cadre-domain" => {
                let dom = data["domain"].as_str().unwrap_or("").to_string();
                if !dom.is_empty() && self.dash_state.cadre_domain == dom {
                    self.dash_state.cadre_domain.clear();
                } else {
                    self.dash_state.cadre_domain = dom;
                }
                self.render_current_route(&mut effs, "none");
            }
            "cadre-status" => {
                let st = data["status"].as_str().unwrap_or("").to_string();
                if !st.is_empty() && self.dash_state.cadre_status == st {
                    self.dash_state.cadre_status.clear();
                } else {
                    self.dash_state.cadre_status = st;
                }
                self.render_current_route(&mut effs, "none");
            }
            "cadre-reset" => {
                self.dash_state.cadre_domain.clear();
                self.dash_state.cadre_status.clear();
                self.render_current_route(&mut effs, "none");
            }
            "cadre-toggle" => {
                if let Route::Cadre { ref class_id } = self.current_route.clone() {
                    let sid = data["skill"].as_str().unwrap_or("");
                    let (_on, se) = self.store.toggle_skill_mastered(class_id, sid);
                    effs.push(se);
                    self.render_current_route(&mut effs, "none");
                }
            }

            // === Revision / Problems ===
            "rev-jump" => {
                self.rev_state.toc_open = false;
                effs.push(json!({ "type": "popover-hide", "selector": "#toc" }));
                if let Some(t) = data["target"].as_str() {
                    effs.push(json!({ "type": "scroll-to", "selector": t }));
                }
            }
            "rev-theme" => {
                let th = data["lesTheme"].as_str().unwrap_or("auto");
                effs.push(self.store.set_profile_field("theme", json!(th)));
                self.push_shell_sync(&mut effs);
                self.push_rev_theme_sync(&mut effs);
            }
            "rev-zoom" => {
                let delta = data["delta"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                self.rev_state.zoom = (self.rev_state.zoom + delta).clamp(80, 140);
                let z = format!("{}%", self.rev_state.zoom);
                effs.push(json!({ "type": "set-style", "selector": "#les", "prop": "fontSize", "value": z }));
                effs.push(json!({ "type": "patch", "selector": "#les-zoom-val", "html": z }));
                effs.push(json!({ "type": "fit-math", "selector": "#les" }));
            }
            "rev-seyes" => {
                self.rev_state.seyes = !self.rev_state.seyes;
                let is_problem = self.rev_state.chapter_id == "problemes";
                let paper = if self.rev_state.seyes && !is_problem { "seyes" } else { "plain" };
                effs.push(json!({ "type": "set-attr", "selector": "#les", "attr": "data-paper", "value": paper }));
                effs.push(json!({ "type": "set-attr", "selector": r#"[data-action="rev-seyes"]"#, "attr": "aria-checked", "value": if self.rev_state.seyes { "true" } else { "false" } }));
            }
            "rev-toggle-all" => {
                self.rev_state.all_open = !self.rev_state.all_open;
                effs.push(json!({ "type": "toggle-all-details", "open": self.rev_state.all_open }));
                let lbl = if self.rev_state.all_open { "Tout replier" } else { "Tout déplier" };
                effs.push(json!({ "type": "patch", "selector": r#"[data-action="rev-toggle-all"] span"#, "html": lbl }));
            }
            "rev-toggle-blanks" => {
                self.rev_state.all_blanks = !self.rev_state.all_blanks;
                effs.push(json!({ "type": "set-class", "selector": "#les", "class": "reveal-all-blanks", "on": self.rev_state.all_blanks }));
                let cid = self.rev_state.class_id.clone();
                let chid = self.rev_state.chapter_id.clone();
                let p = self.rev_state.path.clone();
                self.push_revision_blanks_sync(&mut effs, &cid, &chid, &p);
                effs.push(json!({ "type": "toggle-all-blanks", "revealed": self.rev_state.all_blanks }));
                let lbl = if self.rev_state.all_blanks { "Masquer les blancs" } else { "Révéler les blancs" };
                effs.push(json!({ "type": "patch", "selector": r#"[data-action="rev-toggle-blanks"] span"#, "html": lbl }));
            }
            "rev-print" => {
                effs.push(json!({ "type": "print" }));
            }
            "exo-print" => {
                self.print_state.source_kind = match self.current_route {
                    Route::ExamDetail { .. } => "exam".into(),
                    _ => "exercise".into(),
                };
                self.print_state.open = true;
                self.print_state.mobile_preview = false;
                if self.print_state.scope == "all" {
                    if let Route::ExerciseDetail { ref class_id, ref chapter_id, .. } = self.current_route.clone() {
                        self.queue_chapter_exercises(&mut effs, class_id, chapter_id);
                    }
                }
                self.push_print_modal_effects(&mut effs, true);
            }
            "print-opt" => {
                let opt = data["opt"].as_str().unwrap_or("");
                let val = data["val"].as_str().unwrap_or("");
                let chk = if matches!(opt, "showHeader" | "showStudentLine" | "pageBreak") {
                    Some(checked)
                } else {
                    None
                };
                self.print_state.apply_option(opt, val, chk);
                if opt == "scope" && self.print_state.scope == "all" {
                    if let Route::ExerciseDetail { ref class_id, ref chapter_id, .. } = self.current_route.clone() {
                        self.queue_chapter_exercises(&mut effs, class_id, chapter_id);
                    }
                }
                if self.print_state.open {
                    self.push_print_modal_effects(&mut effs, false);
                }
            }
            "print-preset" => {
                let preset = data["preset"].as_str().unwrap_or("");
                self.print_state.apply_preset(preset);
                if self.print_state.open {
                    self.push_print_modal_effects(&mut effs, false);
                }
            }
            "print-toggle-pv" => {
                self.print_state.mobile_preview = !self.print_state.mobile_preview;
                if self.print_state.open {
                    self.push_print_modal_effects(&mut effs, false);
                }
            }
            "print-close" => {
                self.print_state.open = false;
                effs.push(json!({ "type": "dialog", "selector": "#print-dlg", "open": false }));
            }
            "print-closed" => {
                self.print_state.open = false;
            }
            "print-confirm" => {
                if let Some(ctx) = self.build_print_context() {
                    let html = render_print_surface(&ctx, &self.print_state);
                    self.print_state.open = false;
                    effs.push(json!({ "type": "dialog", "selector": "#print-dlg", "open": false }));
                    effs.push(json!({ "type": "print-document", "html": html }));
                }
            }
            "rev-mark-done" => {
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
            "rev-toggle-block" => {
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
            "rev-sync-dom" => {
                if let Some(raw) = data["blankCounts"].as_str() {
                    if let Ok(parsed) = serde_json::from_str(raw) {
                        if let Some(obj) = parsed.as_object() {
                            self.rev_state.dom_blank_counts.clear();
                            for (k, v) in obj {
                                if let (Ok(bi), Some(cnt)) = (k.parse::<usize>(), v.as_u64()) {
                                    if cnt > 0 {
                                        self.rev_state.dom_blank_counts.insert(bi, cnt as usize);
                                    }
                                }
                            }
                            let _ = self.recompute_revision_progress(&mut effs, true, false);
                        }
                    }
                }
            }
            "rev-focus" | "focus-nav-block" => {
                let blk_idx = data["blkIdx"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                if let Some(doc) = self.get_doc(&self.rev_state.path) {
                    if open_focus_for_block(&doc, blk_idx, &mut self.rev_state, &self.root_prefix) {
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
                        if action == "focus-nav-block" {
                            effs.push(json!({ "type": "sound", "name": "tap" }));
                        }
                        self.push_focus_dialog_effects(&mut effs);
                    }
                }
            }
            "focus-prev" => {
                if self.rev_state.focus_step_mode && self.rev_state.focus_idx > 0 {
                    self.rev_state.focus_idx -= 1;
                    self.rev_state.last_activity_at = self.now_ms;
                    self.push_focus_dialog_effects(&mut effs);
                }
            }
            "focus-next" => {
                if self.rev_state.focus_step_mode
                    && self.rev_state.focus_idx + 1 < self.rev_state.focus_steps.len()
                {
                    self.rev_state.focus_idx += 1;
                    self.rev_state.last_activity_at = self.now_ms;
                    self.push_focus_dialog_effects(&mut effs);
                }
            }
            "focus-goto" => {
                if let Some(idx) = data["idx"].as_str().and_then(|s| s.parse::<usize>().ok()) {
                    if idx < self.rev_state.focus_steps.len() {
                        self.rev_state.focus_idx = idx;
                        self.rev_state.focus_step_mode = true;
                        self.rev_state.last_activity_at = self.now_ms;
                        self.push_focus_dialog_effects(&mut effs);
                    }
                }
            }
            "focus-toggle-mode" => {
                if self.rev_state.focus_steps.len() > 1 {
                    self.rev_state.focus_step_mode = !self.rev_state.focus_step_mode;
                    if self.rev_state.focus_step_mode && self.rev_state.focus_idx >= self.rev_state.focus_steps.len() {
                        self.rev_state.focus_idx = 0;
                    }
                    self.push_focus_dialog_effects(&mut effs);
                }
            }
            "focus-close" => {
                self.rev_state.focus_open = false;
                effs.push(json!({ "type": "dialog", "selector": "#focus-dlg", "open": false }));
            }
            "focus-closed" => {
                self.rev_state.focus_open = false;
            }
            "toggle-blank" => {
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
                        if let Some(blk_idx) = bid.split(':').nth(2).and_then(|s| s.parse::<usize>().ok()) {
                            if blk_idx > 0 {
                                sig.opened_blocks.insert(blk_idx);
                            }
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

            // === Exercises & Exams ===
            "exo-switcher-toggle" => {
                self.exo_state.switcher_open = !self.exo_state.switcher_open;
                effs.push(json!({ "type": "sound", "name": "tap" }));
                self.render_current_route(&mut effs, "none");
            }
            "exo-switcher-close" => {
                if self.exo_state.switcher_open {
                    self.exo_state.switcher_open = false;
                    self.render_current_route(&mut effs, "none");
                }
            }
            "exo-toggle-hint" => {
                let target = data["target"].as_str().unwrap_or("").to_string();
                if self.exo_state.open_hints.contains(&target) {
                    self.exo_state.open_hints.remove(&target);
                } else {
                    self.exo_state.open_hints.insert(target);
                }
                self.render_current_route(&mut effs, "none");
            }
            "exo-toggle-sol" => {
                let target = data["target"].as_str().unwrap_or("").to_string();
                if self.exo_state.open_sols.contains(&target) {
                    self.exo_state.open_sols.remove(&target);
                } else {
                    self.exo_state.open_sols.insert(target);
                    if let Route::ExerciseDetail { ref class_id, ref chapter_id, ref ex_path } = self.current_route.clone() {
                        let ex_id = self.get_doc(ex_path).and_then(|d| d["id"].as_str().map(|s| s.to_string())).unwrap_or_else(|| ex_path.clone());
                        let mut p = Map::new();
                        p.insert("correctionsViewed".into(), json!(true));
                        let mut se = self.store.set_exercise(class_id, chapter_id, &ex_id, p, self.now_ms);
                        effs.append(&mut se);
                    }
                }
                self.render_current_route(&mut effs, "none");
            }
            "exo-open-eval" => {
                self.exo_state.pending_eval_idx = data["evalIdx"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let time_txt = format!("Temps passé : {}", crate::html::fmt_time(self.exo_state.elapsed_sec));
                effs.push(json!({ "type": "open-eval", "timeText": time_txt }));
            }
            "eval-save" => {
                let level = data["lv"].as_str().unwrap_or("medium");
                match self.current_route.clone() {
                    Route::ExerciseDetail { class_id, chapter_id, ex_path } => {
                        let ex_id = self.get_doc(&ex_path).and_then(|d| d["id"].as_str().map(|s| s.to_string())).unwrap_or(ex_path);
                        let mut p = Map::new();
                        p.insert("evaluated".into(), json!(level));
                        p.insert("durationSec".into(), json!(self.exo_state.elapsed_sec));
                        let mut se = self.store.set_exercise(&class_id, &chapter_id, &ex_id, p, self.now_ms);
                        effs.append(&mut se);
                    }
                    Route::ExamDetail { class_id, path, .. } => {
                        if let Some(exam) = self.get_doc(&path) {
                            let exam_id = exam["id"].as_str().unwrap_or("exam");
                            let exam_ch = format!("exam-{exam_id}");
                            if let Some(ex) = exam["exercises"].as_array().and_then(|a| a.get(self.exo_state.pending_eval_idx)) {
                                let eid = ex["id"].as_str().unwrap_or("ex");
                                let mut p = Map::new();
                                p.insert("evaluated".into(), json!(level));
                                p.insert("durationSec".into(), json!(self.exo_state.elapsed_sec));
                                let mut se = self.store.set_exercise(&class_id, &exam_ch, eid, p, self.now_ms);
                                effs.append(&mut se);
                            }
                        }
                    }
                    _ => {}
                }
                effs.push(json!({ "type": "sound", "name": "ok" }));
                effs.push(json!({ "type": "toast", "message": "Auto-évaluation enregistrée", "tone": "ok" }));
                self.render_current_route(&mut effs, "none");
            }
            "exam-tab" | "exam-jump" => {
                let idx = data["exI"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                self.exo_state.active_exam_idx = idx;
                self.exo_state.switcher_open = false;
                self.render_current_route(&mut effs, "none");
                effs.push(json!({ "type": "scroll-to", "selector": format!("#exo-sheet-{idx}") }));
            }

            // === Quiz & Concours ===
            "quiz-pick" => {
                if !self.quiz_state.submitted {
                    if let Some(idx) = data["idx"].as_str().and_then(|s| s.parse::<usize>().ok()) {
                        self.quiz_state.selected_choice = Some(idx);
                        effs.push(json!({ "type": "sound", "name": "tap" }));
                        self.render_current_route(&mut effs, "none");
                    }
                }
            }
            "quiz-input" => {
                if !self.quiz_state.submitted {
                    self.quiz_state.input_value = value.to_string();
                    let can = !self.quiz_state.input_value.trim().is_empty();
                    effs.push(json!({ "type": "set-attr", "selector": "[data-action=\"quiz-submit\"]", "attr": "disabled", "value": if can { Value::Null } else { json!("") } }));
                }
            }
            "quiz-move" => {
                if !self.quiz_state.submitted {
                    let pos = data["pos"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                    let len = self.quiz_state.order_items.len();
                    if dir < 0 && pos > 0 && pos < len {
                        self.quiz_state.order_items.swap(pos, pos - 1);
                    } else if dir > 0 && pos + 1 < len {
                        self.quiz_state.order_items.swap(pos, pos + 1);
                    }
                    self.render_current_route(&mut effs, "none");
                }
            }
            "quiz-submit" => {
                if !self.quiz_state.submitted && !self.quiz_state.finished {
                    let ok = self.quiz_state.evaluate_current();
                    effs.push(json!({ "type": "sound", "name": if ok { "ok" } else { "ko" } }));
                    self.record_quiz_step_progress(&mut effs);
                    self.render_current_route(&mut effs, "none");
                }
            }
            "quiz-prev" => {
                if self.quiz_state.go_prev() {
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                    self.render_current_route(&mut effs, "none");
                }
            }
            "quiz-skip" => {
                if !self.quiz_state.submitted && !self.quiz_state.finished {
                    let done = self.quiz_state.skip_current();
                    effs.push(json!({ "type": "sound", "name": "tap" }));
                    if done {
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
                            let mut qe = self.store.record_quiz_attempt(
                                &self.quiz_state.class_id,
                                &self.quiz_state.chapter_id,
                                self.quiz_state.score,
                                self.quiz_state.questions.len(),
                                self.quiz_state.total_elapsed,
                                self.now_ms,
                            );
                            effs.append(&mut qe);
                        }
                    }
                    self.render_current_route(&mut effs, "none");
                }
            }
            "quiz-next" => {
                if self.quiz_state.submitted && !self.quiz_state.finished {
                    let done = self.quiz_state.advance();
                    if done {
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
                            let mut qe = self.store.record_quiz_attempt(
                                &self.quiz_state.class_id,
                                &self.quiz_state.chapter_id,
                                self.quiz_state.score,
                                self.quiz_state.questions.len(),
                                self.quiz_state.total_elapsed,
                                self.now_ms,
                            );
                            effs.append(&mut qe);
                        }
                    }
                    self.render_current_route(&mut effs, "none");
                }
            }
            "quiz-hint" => {
                if !self.quiz_state.submitted && !self.quiz_state.finished {
                    self.quiz_state.hint_revealed = true;
                    self.render_current_route(&mut effs, "none");
                }
            }
            "quiz-retry" => {
                self.quiz_state.restart_full();
                effs.push(json!({ "type": "timer", "active": true }));
                self.render_current_route(&mut effs, "none");
            }
            "quiz-retry-wrong" => {
                if self.quiz_state.retry_wrong_only() > 0 {
                    effs.push(json!({ "type": "timer", "active": true }));
                    self.render_current_route(&mut effs, "none");
                }
            }
            "keydown" => {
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
                        "End" => {
                            if !self.rev_state.focus_steps.is_empty() {
                                self.rev_state.focus_idx = self.rev_state.focus_steps.len() - 1;
                                self.push_focus_dialog_effects(&mut effs);
                            }
                        }
                        _ => {}
                    }
                    return json!({ "ok": true, "effects": effs });
                }
                if self.print_state.open {
                    if key == "Escape" {
                        self.print_state.open = false;
                        effs.push(json!({ "type": "dialog", "selector": "#print-dlg", "open": false }));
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
                        self.handle_admin_event("studio-publish", &json!({}), "", false, &mut effs);
                    }
                } else if ctrl && (key == "z" || key == "Z" || key == "y" || key == "Y") {
                    #[cfg(feature = "admin")]
                    if matches!(self.current_route, Route::Admin { ref tab, .. } if tab == "studio") {
                        let redo = key == "y" || key == "Y" || shift;
                        let act = if redo { "studio-redo" } else { "studio-undo" };
                        self.handle_admin_event(act, &json!({}), "", false, &mut effs);
                    }
                } else if shift && (key == "D" || key == "d") {
                    self.toggle_theme(&mut effs);
                } else if matches!(self.current_route, Route::ExerciseDetail { .. } | Route::ExamDetail { .. }) {
                    if key == "Escape" && self.exo_state.switcher_open {
                        self.exo_state.switcher_open = false;
                        self.render_current_route(&mut effs, "none");
                    } else if !ctrl && !shift && (key == "ArrowLeft" || key == "ArrowRight") {
                        if let Route::ExerciseDetail { ref class_id, ref chapter_id, ref ex_path } = self.current_route.clone() {
                            if let Some(man) = self.get_doc(&format!("data/{class_id}/{chapter_id}/manifest.json")) {
                                if let Some(arr) = man["exercises"].as_array() {
                                    if let Some(cur_idx) = arr.iter().position(|e| e["path"].as_str() == Some(ex_path.as_str())) {
                                        let target_idx = if key == "ArrowLeft" {
                                            cur_idx.checked_sub(1)
                                        } else if cur_idx + 1 < arr.len() {
                                            Some(cur_idx + 1)
                                        } else {
                                            None
                                        };
                                        if let Some(ti) = target_idx {
                                            if let Some(np) = arr[ti]["path"].as_str().filter(|s| !s.is_empty()) {
                                                let next_route = Route::ExerciseDetail {
                                                    class_id: class_id.clone(),
                                                    chapter_id: chapter_id.clone(),
                                                    ex_path: np.to_string(),
                                                };
                                                let next_hash = next_route.canonical_hash();
                                                self.navigate_to(&next_hash, &mut effs, true);
                                                effs.push(json!({ "type": "set-hash", "hash": next_hash, "silent": true }));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                } else if matches!(self.current_route, Route::Quiz { .. } | Route::Concours { .. }) && !self.quiz_state.finished {
                    let pick = match key {
                        "a" | "A" | "1" => Some(0),
                        "b" | "B" | "2" => Some(1),
                        "c" | "C" | "3" => Some(2),
                        "d" | "D" | "4" => Some(3),
                        _ => None,
                    };
                    if let Some(i) = pick {
                        if !self.quiz_state.submitted {
                            self.quiz_state.selected_choice = Some(i);
                            self.render_current_route(&mut effs, "none");
                        }
                    } else if key == "Enter" {
                        if self.quiz_state.submitted {
                            return self.op_event(&json!({ "action": "quiz-next" }));
                        } else if self.quiz_state.selected_choice.is_some() || !self.quiz_state.input_value.trim().is_empty() {
                            return self.op_event(&json!({ "action": "quiz-submit" }));
                        }
                    } else if !ctrl && !shift && (key == "ArrowLeft" || key == "ArrowRight") {
                        let is_ar = self.store.is_ar();
                        let go_prev = if is_ar { key == "ArrowRight" } else { key == "ArrowLeft" };
                        if go_prev {
                            return self.op_event(&json!({ "action": "quiz-prev" }));
                        } else if self.quiz_state.submitted {
                            return self.op_event(&json!({ "action": "quiz-next" }));
                        } else {
                            return self.op_event(&json!({ "action": "quiz-skip" }));
                        }
                    }
                }
            }

            // === Admin & Editorial Studio (feature-gated) ===
            #[cfg(feature = "admin")]
            _ if action.starts_with("admin-") || action.starts_with("studio-") => {
                self.handle_admin_event(action, data, value, checked, &mut effs);
            }

            _ => {
                let _ = checked;
            }
        }

        json!({ "ok": true, "effects": effs })
    }

    fn push_focus_dialog_effects(&self, effs: &mut Vec<Value>) {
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

    fn queue_orientation_docs(&mut self, effs: &mut Vec<Value>) {
        self.queue_fetch(effs, ORIENTATION_INDEX_PATH, true);
        let idx_doc = self.get_doc(ORIENTATION_INDEX_PATH);
        let opath = orientation_class_path(idx_doc.as_ref(), &self.orient_state.class_id);
        self.queue_fetch(effs, &opath, true);
    }

    fn push_orientation_modal(&self, effs: &mut Vec<Value>) {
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

    #[cfg(feature = "admin")]
    fn handle_admin_event(
        &mut self,
        action: &str,
        data: &Value,
        value: &str,
        checked: bool,
        effs: &mut Vec<Value>,
    ) {
        match action {
            "admin-login" => {
                let pass = data["pass"].as_str().unwrap_or("").trim();
                if pass.is_empty() {
                    self.admin_state.login_error = Some("Saisissez votre code d’accès.".into());
                    self.render_current_route(effs, "none");
                } else {
                    self.admin_state.auth_loading = true;
                    self.admin_state.login_error = None;
                    effs.push(json!({
                        "type": "auth-submit",
                        "action": "login",
                        "passcode": pass
                    }));
                    self.render_current_route(effs, "none");
                }
            }
            "admin-logout" => {
                self.store.admin_authed = false;
                self.admin_state.auth_loading = false;
                self.admin_state.login_error = None;
                self.admin_state.remaining_attempts = None;
                self.admin_state.retry_after_sec = None;
                self.admin_state.session_expires_at = None;
                self.admin_state.server_health = None;
                effs.push(json!({ "type": "auth-logout" }));
                self.render_current_route(effs, "none");
            }
            "admin-refresh-session" => {
                effs.push(json!({ "type": "auth-refresh", "manual": true }));
            }
            "admin-tab" => {
                let tab = data["tab"].as_str().unwrap_or("dashboard").to_string();
                self.admin_state.tab = tab.clone();
                self.admin_state.drawer_open = false;
                self.current_route = Route::Admin { tab: tab.clone(), query: BTreeMap::new() };
                let h = format!("#/{tab}");
                self.current_hash = h.clone();
                effs.push(json!({ "type": "set-hash", "hash": h, "silent": true }));
                if tab == "studio" {
                    let cid = self.studio_state.class_id.clone();
                    let mp = self.class_manifest_path(&cid);
                    self.queue_fetch(effs, &mp, false);
                }
                if tab == "stats" {
                    self.request_admin_pilot_sensors(effs);
                }
                self.render_current_route(effs, "none");
            }
            "admin-pilot-class" => {
                self.admin_state.pilot_class_id = value.trim().to_string();
                self.admin_state.pilot_chapter_id.clear();
                self.admin_state.pilot_sensors_records.clear();
                self.admin_state.pilot_sensors_updated_at = None;
                self.request_admin_pilot_sensors(effs);
                self.render_current_route(effs, "none");
            }
            "admin-pilot-chapter" => {
                self.admin_state.pilot_chapter_id = value.trim().to_string();
                self.admin_state.pilot_sensors_records.clear();
                self.admin_state.pilot_sensors_updated_at = None;
                self.request_admin_pilot_sensors(effs);
                self.render_current_route(effs, "none");
            }
            "admin-pilot-refresh-sensors" => {
                self.request_admin_pilot_sensors(effs);
                self.render_current_route(effs, "none");
            }
            "admin-pilot-save" => {
                let cid = data["classId"].as_str().filter(|s| !s.is_empty())
                    .unwrap_or(self.admin_state.pilot_class_id.as_str()).to_string();
                let chid = data["chapterId"].as_str().unwrap_or("").trim().to_string();
                if cid.is_empty() || chid.is_empty() {
                    effs.push(json!({ "type": "toast", "message": "Choisissez une classe et un chapitre avant d’enregistrer.", "tone": "warn" }));
                    return;
                }
                let chapter_title = self
                    .get_doc(&Self::canonical_path(&self.class_manifest_path(&cid)))
                    .and_then(|doc| doc["chapters"].as_array().cloned())
                    .and_then(|chs| chs.into_iter().find(|ch| ch["id"].as_str() == Some(chid.as_str())))
                    .and_then(|ch| ch["title"].as_str().map(str::to_string))
                    .unwrap_or_else(|| chid.clone());
                let exercises: Vec<Value> = data["exercisesCsv"].as_str().unwrap_or("")
                    .split(',')
                    .map(str::trim)
                    .filter(|id| !id.is_empty())
                    .map(|id| json!({ "id": id }))
                    .collect();
                let quiz_asap = data["quizAsap"].as_bool().unwrap_or_else(|| data["quizAsap"].as_str() == Some("1"));
                let pilot = json!({
                    "chapterId": chid,
                    "chapterTitle": chapter_title,
                    "deadline": data["deadline"].as_str().unwrap_or("").trim(),
                    "note": data["note"].as_str().unwrap_or("").trim(),
                    "quizAsap": quiz_asap,
                    "exercises": exercises,
                    "updatedAt": self.now_ms,
                });
                self.admin_state.pilot_class_id = cid.clone();
                self.admin_state.pilot_chapter_id = chid;
                self.admin_state.pilot_sensors_records.clear();
                self.admin_state.pilot_sensors_updated_at = None;
                effs.push(self.store.set_config_pilot(&cid, pilot));
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(self.store.push_activity("pilotage", &format!("Suivi pédagogique mis à jour pour {cid}"), "admin", self.now_ms));
                effs.push(json!({ "type": "toast", "message": "Suivi de classe enregistré", "tone": "ok" }));
                self.request_admin_pilot_sensors(effs);
                self.render_current_route(effs, "none");
            }
            "admin-pilot-remove" => {
                let cid = data["class"].as_str().unwrap_or(&self.admin_state.pilot_class_id).to_string();
                if !cid.is_empty() {
                    effs.push(self.store.remove_config_pilot(&cid));
                    effs.push(json!({ "type": "cloud-push-now" }));
                    effs.push(self.store.push_activity("pilotage", &format!("Suivi pédagogique retiré pour {cid}"), "admin", self.now_ms));
                    if self.admin_state.pilot_class_id == cid {
                        self.admin_state.pilot_chapter_id.clear();
                        self.admin_state.pilot_sensors_records.clear();
                        self.admin_state.pilot_sensors_updated_at = None;
                    }
                    effs.push(json!({ "type": "toast", "message": "Suivi de classe retiré", "tone": "ok" }));
                    self.request_admin_pilot_sensors(effs);
                    self.render_current_route(effs, "none");
                }
            }
            "admin-toggle-sb" => {
                self.toggle_admin_sidebar(effs);
            }
            "admin-toggle-drawer" => {
                self.admin_state.drawer_open = !self.admin_state.drawer_open;
                self.render_current_route(effs, "none");
            }
            "admin-close-drawer" => {
                self.admin_state.drawer_open = false;
                self.render_current_route(effs, "none");
            }
            "admin-theme" => {
                self.toggle_theme(effs);
            }
            "admin-open-class" => {
                let cid = data["class"].as_str().unwrap_or("").to_string();
                if !cid.is_empty() && !self.admin_state.open_classes.contains(&cid) {
                    self.admin_state.open_classes.push(cid);
                }
                self.admin_state.tab = "pilotage".into();
                self.current_route = Route::Admin { tab: "pilotage".into(), query: BTreeMap::new() };
                self.current_hash = "#/pilotage".into();
                effs.push(json!({ "type": "set-hash", "hash": "#/pilotage", "silent": true }));
                self.render_current_route(effs, "none");
            }
            "admin-tree-class" => {
                let cid = data["class"].as_str().unwrap_or("").to_string();
                if let Some(pos) = self.admin_state.open_classes.iter().position(|x| x == &cid) {
                    self.admin_state.open_classes.remove(pos);
                } else {
                    self.admin_state.open_classes.push(cid.clone());
                    let mp = self.class_manifest_path(&cid);
                    self.queue_fetch(effs, &mp, false);
                }
                self.render_current_route(effs, "none");
            }
            "admin-tree-ch" => {
                let cid = data["class"].as_str().unwrap_or("").to_string();
                let chid = data["ch"].as_str().unwrap_or("").to_string();
                let man_path = format!("data/{cid}/{chid}/manifest.json");
                self.admin_state.selected_chapter = Some((cid, chid));
                self.admin_state.selected_manifest = self.get_doc(&man_path);
                if self.admin_state.selected_manifest.is_none() {
                    self.queue_fetch(effs, &man_path, false);
                }
                self.render_current_route(effs, "none");
            }
            "admin-tree-search" => {
                self.admin_state.tree_search = value.to_string();
                self.render_current_route(effs, "none");
            }
            "admin-run-audit" => {
                let mut waiting = false;
                let class_ids: Vec<String> = self
                    .classes
                    .iter()
                    .filter_map(|c| c["id"].as_str().map(|s| s.to_string()))
                    .collect();
                for cid in &class_ids {
                    let mp = Self::canonical_path(&self.class_manifest_path(cid));
                    if self.get_doc(&mp).is_none() {
                        self.failed_paths.remove(&mp);
                        self.queue_fetch(effs, &mp, false);
                        if self.in_flight.contains(&mp) {
                            waiting = true;
                        }
                    }
                }
                if waiting {
                    self.admin_state.audit_pending = true;
                    self.admin_state.audit_running = true;
                    self.render_current_route(effs, "none");
                } else {
                    self.admin_state.audit_pending = false;
                    self.admin_state.audit_running = false;
                    let cache = self.build_admin_class_cache();
                    self.admin_state.audit_reports =
                        audit_classes_local(&self.classes, &cache, &self.store.overrides);
                    effs.push(json!({ "type": "toast", "message": "Audit complet terminé", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            "admin-ov-del" => {
                let p = data["path"].as_str().unwrap_or("");
                let mut oe = self.store.remove_override(p, self.now_ms);
                effs.append(&mut oe);
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(json!({ "type": "toast", "message": "Publication supprimée", "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            "admin-ov-clear" => {
                let mut oe = self.store.clear_overrides(self.now_ms);
                effs.append(&mut oe);
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(json!({ "type": "toast", "message": "Toutes les publications annulées", "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            "admin-users-search" => {
                self.admin_state.user_search = value.to_string();
                self.render_current_route(effs, "none");
            }
            "admin-users-role" => {
                self.admin_state.user_role_filter = data["role"].as_str().unwrap_or("all").to_string();
                self.render_current_route(effs, "none");
            }
            "admin-users-class" => {
                self.admin_state.user_class_filter = value.to_string();
                self.render_current_route(effs, "none");
            }
            "admin-users-sort" => {
                self.admin_state.user_sort_key = value.to_string();
                self.admin_state.user_sort_dir = if value == "name" { "asc".into() } else { "desc".into() };
                self.render_current_route(effs, "none");
            }
            "admin-user-status" => {
                let id = data["id"].as_str().unwrap_or("");
                let status = data["status"].as_str().unwrap_or("approved");
                if let Some(arr) = self.store.users.as_array_mut() {
                    for u in arr.iter_mut() {
                        if u["id"].as_str() == Some(id) {
                            if let Some(m) = u.as_object_mut() {
                                m.insert("status".into(), json!(status));
                            }
                        }
                    }
                }
                effs.push(storage_effect(crate::store::KEY_USERS, &self.store.users));
                effs.push(json!({
                    "type": "admin-user-mutate",
                    "adminAction": "user-update",
                    "accountId": id,
                    "patch": { "status": status }
                }));
                effs.push(self.store.push_activity("user-status", &format!("Compte {id} → {status}"), "admin", self.now_ms));
                self.render_current_route(effs, "none");
            }
            "admin-open-user-config" => {
                let id = data["id"].as_str().unwrap_or("");
                let unified = json_engine::portfolio::op_unify_admin_users(&json!({
                    "users": &self.store.users,
                    "studentsSummary": &self.store.students_summary,
                    "query": "",
                    "roleFilter": "all",
                    "classFilter": "",
                    "sortKey": "name",
                    "sortDir": "asc",
                    "nowMs": self.now_ms,
                }));
                let rows = unified["rows"].as_array().cloned().unwrap_or_default();
                let profs: Vec<Value> = rows
                    .iter()
                    .filter(|u| u["role"].as_str() == Some("prof"))
                    .cloned()
                    .collect();
                if let Some(user) = rows.iter().find(|u| u["id"].as_str() == Some(id) || u["studentId"].as_str() == Some(id)) {
                    let (title, subtitle, body, footer) =
                        crate::views::admin_portfolio::render_user_config_modal(user, &self.classes, &profs);
                    effs.push(json!({
                        "type": "modal",
                        "open": true,
                        "wide": false,
                        "portfolio": false,
                        "title": title,
                        "subtitle": subtitle,
                        "body": body,
                        "footer": footer
                    }));
                }
            }
            "admin-user-config-save" => {
                let id = data["accountId"].as_str().unwrap_or("").trim();
                let name = data["name"].as_str().unwrap_or("").trim();
                let cid = data["classId"].as_str().unwrap_or("").trim();
                let role = data["role"].as_str().unwrap_or("student").trim();
                let status = data["status"].as_str().unwrap_or("approved").trim();
                let prof_id = data["profId"].as_str().unwrap_or("").trim();
                let school = data["school"].as_str().unwrap_or("").trim();
                if !id.is_empty() && !name.is_empty() {
                    let mut found = false;
                    if let Some(arr) = self.store.users.as_array_mut() {
                        for u in arr.iter_mut() {
                            if u["id"].as_str() == Some(id) {
                                if let Some(m) = u.as_object_mut() {
                                    m.insert("name".into(), json!(name));
                                    m.insert("classId".into(), json!(cid));
                                    m.insert("role".into(), json!(role));
                                    m.insert("status".into(), json!(status));
                                    m.insert("profId".into(), json!(prof_id));
                                    m.insert("school".into(), json!(school));
                                }
                                found = true;
                            }
                        }
                        if !found {
                            arr.insert(0, json!({
                                "id": id,
                                "name": name,
                                "classId": cid,
                                "role": role,
                                "status": status,
                                "profId": prof_id,
                                "school": school,
                                "createdAt": self.now_ms
                            }));
                        }
                    }
                    effs.push(storage_effect(crate::store::KEY_USERS, &self.store.users));
                    effs.push(json!({
                        "type": "admin-user-mutate",
                        "adminAction": "user-update",
                        "accountId": id,
                        "patch": {
                            "name": name,
                            "classId": cid,
                            "role": role,
                            "status": status,
                            "profId": prof_id,
                            "school": school
                        }
                    }));
                    effs.push(json!({ "type": "modal", "open": false }));
                    effs.push(json!({ "type": "toast", "message": "Configuration enregistrée", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            "admin-user-set-password" => {
                let id = data["accountId"].as_str().unwrap_or("").trim();
                let phone = data["phone"].as_str().unwrap_or("").trim();
                let new_pass = data["newPassword"].as_str().unwrap_or("");
                if new_pass.len() < 6 {
                    effs.push(json!({ "type": "toast", "message": "Le mot de passe doit contenir au moins 6 caractères.", "tone": "warn" }));
                } else {
                    effs.push(json!({
                        "type": "admin-user-mutate",
                        "adminAction": "user-set-password",
                        "accountId": id,
                        "phone": phone,
                        "newPassword": new_pass
                    }));
                }
            }
            "admin-open-portfolio" => {
                let sid = data["student"].as_str().unwrap_or("").trim().to_string();
                if sid.is_empty() { return; }
                let cid = data["class"].as_str().unwrap_or("").trim().to_string();
                self.admin_state.portfolio_student_id = Some(sid.clone());
                self.admin_state.portfolio_class_id = if cid.is_empty() { None } else { Some(cid.clone()) };
                self.admin_state.portfolio_record = None;
                self.admin_state.portfolio_error = None;
                self.admin_state.portfolio_tab = "cours".into();
                self.admin_state.portfolio_chapter_key = None;
                self.admin_state.portfolio_loading = sid != "__local__";
                if !cid.is_empty() {
                    let mp = self.class_manifest_path(&cid);
                    self.queue_fetch(effs, &mp, false);
                }
                if sid != "__local__" {
                    effs.push(json!({ "type": "admin-fetch-student-detail", "studentId": sid }));
                }
                self.push_admin_portfolio_modal(effs);
            }
            "admin-pf-refresh" => {
                if let Some(sid) = self.admin_state.portfolio_student_id.clone().filter(|s| s != "__local__") {
                    self.admin_state.portfolio_loading = true;
                    self.admin_state.portfolio_error = None;
                    effs.push(json!({ "type": "admin-fetch-student-detail", "studentId": sid }));
                    self.push_admin_portfolio_modal(effs);
                }
            }
            "admin-pf-tab" => {
                self.admin_state.portfolio_tab = data["tab"].as_str().unwrap_or("cours").to_string();
                self.push_admin_portfolio_modal(effs);
            }
            "admin-pf-ch" => {
                self.admin_state.portfolio_chapter_key = data["key"].as_str().map(str::to_string);
                self.push_admin_portfolio_modal(effs);
            }
            "admin-pf-copy-report" => {
                let cache = self.build_admin_class_cache();
                if let Some(pf) = crate::views::admin_portfolio::compute_active_portfolio(
                    &self.admin_state, &self.store, &cache, self.now_ms,
                ) {
                    let text = pf["reportText"].as_str().unwrap_or("");
                    if !text.is_empty() {
                        effs.push(json!({ "type": "copy-text", "text": text }));
                        effs.push(json!({ "type": "toast", "message": "Relevé copié dans le presse-papiers", "tone": "ok" }));
                    }
                }
            }
            "admin-pf-notify" => {
                let sid = data["student"].as_str().unwrap_or("");
                let name = data["name"].as_str().unwrap_or("Élève");
                let cid = data["class"].as_str().unwrap_or("");
                let body = format!(
                    r##"<form data-action="admin-send-notif" class="adm-cfg-form">
                      <input type="hidden" name="targetStudent" value="{}" />
                      <input type="hidden" name="classId" value="{}" />
                      <label class="fld">Titre<input class="inp" name="title" maxlength="90" value="Suivi de votre progression" required /></label>
                      <label class="fld">Message<textarea class="inp" name="body" rows="4" maxlength="260" placeholder="Votre professeur vous adresse un message…" required></textarea></label>
                      <label class="fld">Priorité<select class="inp" name="priority"><option value="normal">Normale</option><option value="high">Prioritaire</option></select></label>
                      <div class="adm-modal-actions"><button type="button" class="btn" data-action="modal-close">Annuler</button><button class="btn primary" type="submit">Envoyer à {}</button></div>
                    </form>"##,
                    esc_attr(sid), esc_attr(cid), esc(name)
                );
                effs.push(json!({ "type": "modal", "open": true, "wide": false, "portfolio": false, "title": "Écrire à l’élève", "subtitle": name, "body": body, "footer": "" }));
            }
            "admin-user-del" => {
                let id = data["id"].as_str().unwrap_or("");
                if let Some(arr) = self.store.users.as_array_mut() {
                    arr.retain(|u| u["id"].as_str() != Some(id));
                }
                if let Some(arr) = self.store.students_summary.as_array_mut() {
                    arr.retain(|s| s["studentId"].as_str() != Some(id));
                }
                effs.push(storage_effect(crate::store::KEY_USERS, &self.store.users));
                effs.push(json!({
                    "type": "admin-user-mutate",
                    "adminAction": "user-delete",
                    "accountId": id
                }));
                self.render_current_route(effs, "none");
            }
            "admin-add-user-modal" => {
                let cls_opts: String = self
                    .classes
                    .iter()
                    .map(|c| {
                        let cid = c["id"].as_str().unwrap_or("");
                        let ct = c["title"].as_str().unwrap_or(cid);
                        format!(r##"<option value="{}">{}</option>"##, esc_attr(cid), esc(ct))
                    })
                    .collect();
                let body = format!(
                    r##"<form id="adm-new-user" data-action="admin-add-user-submit" class="adm-cfg-form">
                      <label class="fld">Nom complet<input class="inp" name="name" required placeholder="Ex. Nadia Bennani" /></label>
                      <label class="fld">Téléphone<input class="inp" name="phone" placeholder="06 00 00 00 00" /></label>
                      <div class="adm-cfg-grid">
                        <label class="fld">Classe<select class="inp" name="classId">{cls_opts}</select></label>
                        <label class="fld">Rôle<select class="inp" name="role"><option value="student">Élève</option><option value="prof">Professeur</option></select></label>
                      </div>
                      <div class="row" style="margin-top:16px">
                        <button type="button" class="btn" data-action="modal-close">Annuler</button>
                        <button type="submit" class="btn primary">Créer</button>
                      </div>
                    </form>"##
                );
                effs.push(json!({
                    "type": "modal",
                    "open": true,
                    "wide": false,
                    "portfolio": false,
                    "title": "Nouveau compte",
                    "subtitle": "Ajouter un élève ou un professeur",
                    "body": body,
                    "footer": ""
                }));
            }
            "admin-add-user-submit" => {
                let name = data["name"].as_str().unwrap_or("").trim();
                if !name.is_empty() {
                    let uid = format!("u-{}", self.now_ms);
                    let phone = data["phone"].as_str().unwrap_or("—").trim();
                    let cid = data["classId"].as_str().unwrap_or("2eme-bac-sc-math").trim();
                    let role = data["role"].as_str().unwrap_or("student").trim();
                    if let Some(arr) = self.store.users.as_array_mut() {
                        arr.insert(0, json!({
                            "id": uid,
                            "name": name,
                            "phone": if phone.is_empty() { "—" } else { phone },
                            "classId": cid,
                            "role": role,
                            "status": "approved",
                            "createdAt": self.now_ms
                        }));
                    }
                    effs.push(storage_effect(crate::store::KEY_USERS, &self.store.users));
                    effs.push(json!({ "type": "cloud-push-now" }));
                    effs.push(json!({ "type": "modal", "open": false }));
                    effs.push(json!({ "type": "toast", "message": "Compte ajouté", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            "admin-free-mode" => {
                effs.push(self.store.set_config_free_mode(checked));
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(self.store.push_activity("free-mode", if checked { "Mode libre global activé" } else { "Mode libre global désactivé" }, "admin", self.now_ms));
                self.render_current_route(effs, "none");
            }
            "admin-notif-subtab" => {
                self.admin_state.notif_subtab = data["sub"].as_str().unwrap_or("send").to_string();
                self.render_current_route(effs, "none");
            }
            "admin-notif-clear-target" => {
                self.admin_state.notif_target_student.clear();
                self.admin_state.notif_target_student_name.clear();
                self.render_current_route(effs, "none");
            }
            "admin-notif-reuse" => {
                let idx = data["idx"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let hist = self.store.announcement_history();
                if let Some(item) = hist.get(idx) {
                    self.admin_state.notif_prefill_title = item["title"].as_str().unwrap_or("").to_string();
                    self.admin_state.notif_prefill_body = item["body"].as_str().unwrap_or("").to_string();
                    self.admin_state.notif_prefill_class = item["classId"].as_str().unwrap_or("").to_string();
                    self.admin_state.notif_subtab = "send".into();
                    self.render_current_route(effs, "none");
                }
            }
            "admin-send-notif" => {
                let title = data["title"].as_str().unwrap_or("").trim();
                let body = data["body"].as_str().unwrap_or("").trim();
                let target_cls = data["classId"].as_str().unwrap_or("").trim();
                let target_student = data["targetStudent"].as_str().unwrap_or("").trim();
                let priority = data["priority"].as_str().unwrap_or("high").trim();
                if title.is_empty() && body.is_empty() {
                    effs.push(json!({ "type": "toast", "message": "Saisissez un titre ou un message à diffuser.", "tone": "warn" }));
                } else {
                    let final_title = if title.is_empty() { "Mathix" } else { title };
                    let target_url = if target_cls.is_empty() {
                        String::new()
                    } else {
                        format!("#/eleve/{target_cls}")
                    };
                    effs.push(self.store.set_config_announcement_ext(
                        final_title,
                        body,
                        target_cls,
                        target_student,
                        priority,
                        &target_url,
                        self.now_ms,
                    ));
                    effs.push(json!({ "type": "cloud-push-now" }));
                    let log_msg = if body.is_empty() {
                        format!("Notification diffusée : {final_title}")
                    } else {
                        format!("Notification diffusée : {final_title} — {body}")
                    };
                    effs.push(self.store.push_activity("announcement", &log_msg, "admin", self.now_ms));
                    self.admin_state.notif_prefill_title.clear();
                    self.admin_state.notif_prefill_body.clear();
                    self.admin_state.notif_target_student.clear();
                    self.admin_state.notif_target_student_name.clear();
                    effs.push(json!({ "type": "modal", "open": false }));
                    effs.push(json!({
                        "type": "toast",
                        "message": if target_student.is_empty() { "Notification diffusée aux élèves" } else { "Message envoyé à l’élève" },
                        "tone": "ok"
                    }));
                    self.render_current_route(effs, "none");
                }
            }
            "admin-clear-notif" => {
                effs.push(self.store.clear_config_announcement());
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(self.store.push_activity("announcement", "Annonce active effacée", "admin", self.now_ms));
                effs.push(json!({ "type": "toast", "message": "Annonce effacée", "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            "admin-unlock-ch" => {
                let cid = data["class"].as_str().unwrap_or("");
                let chid = data["ch"].as_str().unwrap_or("");
                if let Some(e) = self.store.mark_sticky(cid, chid, "quiz") { effs.push(e); }
                if let Some(e) = self.store.mark_sticky(cid, chid, "exercises") { effs.push(e); }
                effs.push(self.store.set_config_unlock_chapter(cid, chid));
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(self.store.push_activity("chapter-unlock", &format!("Chapitre {cid}/{chid} débloqué"), "admin", self.now_ms));
                effs.push(json!({ "type": "toast", "message": format!("Chapitre {chid} débloqué pour les élèves"), "tone": "ok" }));
                if self.admin_state.portfolio_student_id.is_some() {
                    self.push_admin_portfolio_modal(effs);
                }
                self.render_current_route(effs, "none");
            }
            "admin-journal-filter" => {
                self.admin_state.journal_filter = data["af"].as_str().unwrap_or("all").to_string();
                self.render_current_route(effs, "none");
            }

            // === Editorial Studio ===
            "studio-class" => {
                self.studio_state.class_id = value.to_string();
                self.studio_state.open_chapters.clear();
                let mp = self.class_manifest_path(value);
                self.queue_fetch(effs, &mp, false);
                self.render_current_route(effs, "none");
            }
            "studio-filter" => {
                self.studio_state.filter_text = value.to_string();
                self.render_current_route(effs, "none");
            }
            "studio-toggle-rail" => {
                self.studio_state.rail_collapsed = !self.studio_state.rail_collapsed;
                self.render_current_route(effs, "none");
            }
            "studio-toggle-ch" => {
                let ch = data["ch"].as_str().unwrap_or("").to_string();
                if self.studio_state.open_chapters.contains(&ch) {
                    self.studio_state.open_chapters.remove(&ch);
                } else {
                    self.studio_state.open_chapters.insert(ch.clone());
                    let mp = format!("data/{}/{ch}/manifest.json", self.studio_state.class_id);
                    self.queue_fetch(effs, &mp, true);
                }
                self.render_current_route(effs, "none");
            }
            "studio-open" => {
                let p = Self::canonical_path(data["path"].as_str().unwrap_or(""));
                if let Some(doc) = self.get_doc(&p) {
                    self.studio_state.open_doc(&p, doc);
                    self.studio_pending_open = None;
                } else {
                    self.studio_pending_open = Some(p.clone());
                    self.queue_fetch(effs, &p, false);
                }
                self.render_current_route(effs, "none");
            }
            "studio-mode" => {
                self.studio_state.mode = data["m"].as_str().unwrap_or("split").to_string();
                self.render_current_route(effs, "none");
            }
            "studio-json-input" => {
                self.studio_state.update_raw_json(value);
                let base_dir = self.studio_state.base_dir();
                if let Some(ref doc) = self.studio_state.draft_doc {
                    effs.push(json!({
                        "type": "patch",
                        "selector": "#st-live-preview",
                        "html": render_live_preview_ext(doc, &self.studio_state.kind, &base_dir, &self.root_prefix)
                    }));
                }
            }
            "studio-doc-search" => {
                self.studio_state.doc_search = value.to_string();
                self.render_current_route(effs, "none");
            }
            "studio-jump-sec" => {
                let si = data["si"].as_str().unwrap_or("0");
                effs.push(json!({ "type": "scroll-to", "selector": format!("#st-sec-{si}"), "block": "start" }));
            }
            "studio-undo" => {
                if self.studio_state.undo() {
                    effs.push(json!({ "type": "toast", "message": "Modification annulée (Undo)", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            "studio-redo" => {
                if self.studio_state.redo() {
                    effs.push(json!({ "type": "toast", "message": "Modification rétablie (Redo)", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            "studio-latex-fmt" => {
                let fmt_id = data["fmt"].as_str().unwrap_or("");
                if let Some(&(_, _, before, after, placeholder)) = LATEX_MACROS.iter().find(|&&(id, _, _, _, _)| id == fmt_id) {
                    effs.push(json!({
                        "type": "studio-insert-latex",
                        "before": before,
                        "after": after,
                        "placeholder": placeholder
                    }));
                }
            }
            "studio-add-blk-type-pick" => {
                self.studio_state.add_block_type = value.to_string();
            }
            "studio-add-quiz-type-pick" => {
                self.studio_state.add_quiz_type = value.to_string();
            }
            "studio-rev-title" | "studio-rev-sub" | "studio-rev-ctx" | "studio-rev-sec-title" | "studio-rev-blk-title" | "studio-rev-blk-content" => {
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    match action {
                        "studio-rev-title" => {
                            if let Some(root) = doc.as_object_mut() {
                                let hdr = root.entry("header".to_string()).or_insert_with(|| json!({}));
                                if let Some(h) = hdr.as_object_mut() { h.insert("title".into(), json!(value)); }
                            }
                        }
                        "studio-rev-sub" => {
                            if let Some(root) = doc.as_object_mut() {
                                let hdr = root.entry("header".to_string()).or_insert_with(|| json!({}));
                                if let Some(h) = hdr.as_object_mut() { h.insert("subtitle".into(), json!(value)); }
                            }
                        }
                        "studio-rev-ctx" => {
                            if let Some(root) = doc.as_object_mut() {
                                let hdr = root.entry("header".to_string()).or_insert_with(|| json!({}));
                                if let Some(h) = hdr.as_object_mut() { h.insert("context".into(), json!(value)); }
                            }
                        }
                        "studio-rev-sec-title" => {
                            let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(sec) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(Value::as_object_mut) {
                                sec.insert("title".into(), json!(value));
                            }
                        }
                        "studio-rev-blk-title" => {
                            let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let bi = data["bi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(blk) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut).and_then(|b| b.get_mut(bi)).and_then(Value::as_object_mut) {
                                if value.trim().is_empty() {
                                    blk.remove("title");
                                } else {
                                    blk.insert("title".into(), json!(value));
                                }
                            }
                        }
                        "studio-rev-blk-content" => {
                            let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let bi = data["bi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(blk) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut).and_then(|b| b.get_mut(bi)).and_then(Value::as_object_mut) {
                                let keep_array = blk.get("content").map(Value::is_array).unwrap_or(false)
                                    || blk.get("type").and_then(Value::as_str) == Some("cela_permet_de");
                                if keep_array {
                                    let items: Vec<Value> = value
                                        .lines()
                                        .map(str::trim)
                                        .filter(|l| !l.is_empty())
                                        .map(|l| json!(l))
                                        .collect();
                                    blk.insert("content".into(), Value::Array(items));
                                } else {
                                    blk.insert("content".into(), json!(value));
                                }
                            }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
            }
            "studio-rev-blk-type" | "studio-rev-blk-move" | "studio-rev-blk-insert" | "studio-rev-blk-add" | "studio-rev-blk-del" | "studio-rev-blk-add-item" | "studio-rev-sec-add" | "studio-rev-sec-move" | "studio-rev-sec-del" => {
                self.studio_state.push_undo();
                let add_t = self.studio_state.add_block_type.clone();
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let bi = data["bi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                    match action {
                        "studio-rev-blk-type" => {
                            if let Some(blk) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut).and_then(|b| b.get_mut(bi)).and_then(Value::as_object_mut) {
                                let nt = json_engine::studio::canonical_block_type(value);
                                blk.insert("type".into(), json!(nt));
                                if nt == "cela_permet_de" && !blk.get("content").map(Value::is_array).unwrap_or(false) {
                                    let s = blk.get("content").and_then(Value::as_str).unwrap_or("").to_string();
                                    let arr: Vec<Value> = if s.trim().is_empty() { vec![json!("")] } else { s.lines().map(|l| json!(l.trim())).collect() };
                                    blk.insert("content".into(), Value::Array(arr));
                                }
                            }
                        }
                        "studio-rev-blk-move" => {
                            if let Some(blocks) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut) {
                                let target = if dir < 0 { bi.checked_sub(1) } else if bi + 1 < blocks.len() { Some(bi + 1) } else { None };
                                if let Some(t) = target { blocks.swap(bi, t); }
                            }
                        }
                        "studio-rev-blk-insert" => {
                            if let Some(blocks) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut) {
                                let at = (bi + 1).min(blocks.len());
                                blocks.insert(at, empty_revision_block(&add_t));
                            }
                        }
                        "studio-rev-blk-add" => {
                            if let Some(sec) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(Value::as_object_mut) {
                                let blocks = sec.entry("blocks".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = blocks.as_array_mut() {
                                    arr.push(empty_revision_block(&add_t));
                                }
                            }
                        }
                        "studio-rev-blk-del" => {
                            if let Some(blocks) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut) {
                                if bi < blocks.len() { blocks.remove(bi); }
                            }
                        }
                        "studio-rev-blk-add-item" => {
                            if let Some(blk) = doc.get_mut("sections").and_then(Value::as_array_mut).and_then(|a| a.get_mut(si)).and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut).and_then(|b| b.get_mut(bi)).and_then(Value::as_object_mut) {
                                let arr = blk.entry("content".to_string()).or_insert_with(|| json!([]));
                                if let Some(items) = arr.as_array_mut() {
                                    items.push(json!("Nouvelle compétence…"));
                                }
                            }
                        }
                        "studio-rev-sec-add" => {
                            if let Some(root) = doc.as_object_mut() {
                                let secs = root.entry("sections".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = secs.as_array_mut() {
                                    let n = arr.len() + 1;
                                    arr.push(json!({
                                        "id": format!("section-{n}"),
                                        "title": format!("Nouvelle section {n}"),
                                        "blocks": [empty_revision_block("text")]
                                    }));
                                }
                            }
                        }
                        "studio-rev-sec-move" => {
                            if let Some(secs) = doc.get_mut("sections").and_then(Value::as_array_mut) {
                                let target = if dir < 0 { si.checked_sub(1) } else if si + 1 < secs.len() { Some(si + 1) } else { None };
                                if let Some(t) = target { secs.swap(si, t); }
                            }
                        }
                        "studio-rev-sec-del" => {
                            if let Some(secs) = doc.get_mut("sections").and_then(Value::as_array_mut) {
                                if secs.len() > 1 && si < secs.len() { secs.remove(si); }
                            }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
                self.render_current_route(effs, "none");
            }
            "studio-quiz-title" | "studio-quiz-prompt" | "studio-quiz-exp" | "studio-quiz-hint" | "studio-quiz-opt-text" | "studio-quiz-opt-correct" | "studio-quiz-bool" | "studio-quiz-answer" => {
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    match action {
                        "studio-quiz-title" => {
                            if let Some(m) = doc.as_object_mut() { m.insert("title".into(), json!(value)); }
                        }
                        "studio-quiz-prompt" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("prompt".into(), json!(value));
                                q.remove("question");
                            }
                        }
                        "studio-quiz-exp" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("explanation".into(), json!(value));
                            }
                        }
                        "studio-quiz-hint" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                if value.trim().is_empty() { q.remove("hint"); } else { q.insert("hint".into(), json!(value)); }
                            }
                        }
                        "studio-quiz-opt-text" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let oi = data["oi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(opt) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(|q| q.get_mut("options")).and_then(Value::as_array_mut).and_then(|o| o.get_mut(oi)) {
                                if let Some(om) = opt.as_object_mut() { om.insert("text".into(), json!(value)); } else { *opt = json!(value); }
                            }
                        }
                        "studio-quiz-opt-correct" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let oi = data["oi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                let mut has_obj_opts = false;
                                if let Some(opts) = q.get_mut("options").and_then(Value::as_array_mut) {
                                    for (idx, opt) in opts.iter_mut().enumerate() {
                                        if let Some(om) = opt.as_object_mut() {
                                            has_obj_opts = true;
                                            om.insert("isCorrect".into(), json!(idx == oi));
                                        }
                                    }
                                }
                                if !has_obj_opts || q.contains_key("correctIndex") {
                                    q.insert("correctIndex".into(), json!(oi));
                                }
                            }
                        }
                        "studio-quiz-bool" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("isTrue".into(), json!(value == "true"));
                            }
                        }
                        "studio-quiz-answer" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("answer".into(), json!(value));
                            }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
            }
            "studio-quiz-add" | "studio-quiz-type" | "studio-quiz-move" | "studio-quiz-del" | "studio-quiz-opt-add" | "studio-quiz-opt-del" => {
                self.studio_state.push_undo();
                let add_qt = self.studio_state.add_quiz_type.clone();
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let oi = data["oi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                    match action {
                        "studio-quiz-add" => {
                            if let Some(root) = doc.as_object_mut() {
                                let qs = root.entry("questions".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = qs.as_array_mut() {
                                    let idx = arr.len();
                                    arr.push(empty_quiz_question(&add_qt, idx));
                                }
                            }
                        }
                        "studio-quiz-type" => {
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("type".into(), json!(value));
                                if matches!(value, "mcq" | "error") && !q.contains_key("options") {
                                    q.insert("options".into(), json!([
                                        { "id": "a", "text": "Choix A", "isCorrect": true },
                                        { "id": "b", "text": "Choix B", "isCorrect": false }
                                    ]));
                                } else if value == "boolean" && !q.contains_key("isTrue") {
                                    q.insert("isTrue".into(), json!(true));
                                    q.remove("options");
                                } else if value == "input" {
                                    q.remove("options");
                                    if !q.contains_key("answer") { q.insert("answer".into(), json!("")); }
                                }
                            }
                        }
                        "studio-quiz-move" => {
                            if let Some(arr) = doc.get_mut("questions").and_then(Value::as_array_mut) {
                                let target = if dir < 0 { qi.checked_sub(1) } else if qi + 1 < arr.len() { Some(qi + 1) } else { None };
                                if let Some(t) = target { arr.swap(qi, t); }
                            }
                        }
                        "studio-quiz-del" => {
                            if let Some(arr) = doc.get_mut("questions").and_then(Value::as_array_mut) {
                                if qi < arr.len() { arr.remove(qi); }
                            }
                        }
                        "studio-quiz-opt-add" => {
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                let opts = q.entry("options".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = opts.as_array_mut() {
                                    let n = arr.len();
                                    let id = format!("opt-{n}");
                                    arr.push(json!({ "id": id, "text": format!("Choix {}", (b'A' + (n % 26) as u8) as char), "isCorrect": false }));
                                }
                            }
                        }
                        "studio-quiz-opt-del" => {
                            if let Some(opts) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(|q| q.get_mut("options")).and_then(Value::as_array_mut) {
                                if opts.len() > 2 && oi < opts.len() { opts.remove(oi); }
                            }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
                self.render_current_route(effs, "none");
            }
            "studio-exo-topic" | "studio-exo-diff" | "studio-exo-ctx" | "studio-exo-q-content" | "studio-exo-q-hint" | "studio-exo-q-corr" | "studio-exo-sq-content" | "studio-exo-sq-hint" | "studio-exo-sq-corr" | "studio-exo-sq-bareme" => {
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    match action {
                        "studio-exo-topic" => { if let Some(m) = doc.as_object_mut() { m.insert("topic".into(), json!(value)); } }
                        "studio-exo-diff" => { if let Some(m) = doc.as_object_mut() { m.insert("difficulty".into(), json!(value)); } }
                        "studio-exo-ctx" => { if let Some(m) = doc.as_object_mut() { m.insert("context".into(), json!(value)); } }
                        "studio-exo-q-content" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                let key = if q.contains_key("content") || !q.contains_key("question") { "content" } else { "question" };
                                q.insert(key.into(), json!(value));
                            }
                        }
                        "studio-exo-q-hint" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("hint".into(), json!(value));
                            }
                        }
                        "studio-exo-q-corr" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                q.insert("correction".into(), json!(value));
                            }
                        }
                        "studio-exo-sq-content" | "studio-exo-sq-hint" | "studio-exo-sq-corr" | "studio-exo-sq-bareme" => {
                            let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            let sqi = data["sqi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                            if let Some(sq) = doc
                                .get_mut("questions")
                                .and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(qi))
                                .and_then(|q| q.get_mut("subQuestions"))
                                .and_then(Value::as_array_mut)
                                .and_then(|s| s.get_mut(sqi))
                                .and_then(Value::as_object_mut)
                            {
                                match action {
                                    "studio-exo-sq-content" => { sq.insert("content".into(), json!(value)); sq.remove("question"); }
                                    "studio-exo-sq-hint" => { sq.insert("hint".into(), json!(value)); }
                                    "studio-exo-sq-corr" => { sq.insert("correction".into(), json!(value)); }
                                    "studio-exo-sq-bareme" => {
                                        if let Ok(n) = value.trim().replace(',', ".").parse::<f64>() {
                                            sq.insert("bareme".into(), json!(n));
                                        } else if value.trim().is_empty() {
                                            sq.remove("bareme");
                                        }
                                    }
                                    _ => {}
                                }
                            }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
            }
            "studio-exo-q-add" | "studio-exo-q-move" | "studio-exo-q-del" | "studio-exo-sq-add" | "studio-exo-sq-del" => {
                self.studio_state.push_undo();
                if let Some(ref mut doc) = self.studio_state.draft_doc {
                    let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let sqi = data["sqi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                    let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                    match action {
                        "studio-exo-q-add" => {
                            if let Some(root) = doc.as_object_mut() {
                                let qs = root.entry("questions".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = qs.as_array_mut() {
                                    let n = arr.len() + 1;
                                    arr.push(json!({ "id": format!("q{n}"), "content": "", "hint": "", "correction": "" }));
                                }
                            }
                        }
                        "studio-exo-q-move" => {
                            if let Some(arr) = doc.get_mut("questions").and_then(Value::as_array_mut) {
                                let target = if dir < 0 { qi.checked_sub(1) } else if qi + 1 < arr.len() { Some(qi + 1) } else { None };
                                if let Some(t) = target { arr.swap(qi, t); }
                            }
                        }
                        "studio-exo-q-del" => {
                            if let Some(arr) = doc.get_mut("questions").and_then(Value::as_array_mut) {
                                if qi < arr.len() { arr.remove(qi); }
                            }
                        }
                        "studio-exo-sq-add" => {
                            if let Some(q) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(Value::as_object_mut) {
                                let sqs = q.entry("subQuestions".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = sqs.as_array_mut() {
                                    let sid = format!("{}", (b'a' + (arr.len() % 26) as u8) as char);
                                    arr.push(json!({ "id": sid, "content": "", "hint": "", "correction": "" }));
                                }
                            }
                        }
                        "studio-exo-sq-del" => {
                            if let Some(sqs) = doc.get_mut("questions").and_then(Value::as_array_mut).and_then(|a| a.get_mut(qi)).and_then(|q| q.get_mut("subQuestions")).and_then(Value::as_array_mut) {
                                if sqi < sqs.len() { sqs.remove(sqi); }
                            }
                        }
                        _ => {}
                    }
                }
                self.sync_studio_preview(effs);
                self.render_current_route(effs, "none");
            }
            // === Contextual per-block / question Media Editor ===
            "studio-open-media-editor" => {
                let kind = data["kind"].as_str().unwrap_or("");
                let si = data["si"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let bi = data["bi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let qi = data["qi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let sqi = data["sqi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let (target, btype, subj, existing) = match (kind, &self.studio_state.draft_doc) {
                    ("rev-block", Some(doc)) => {
                        let blk = doc["sections"].as_array().and_then(|a| a.get(si))
                            .and_then(|s| s["blocks"].as_array().and_then(|b| b.get(bi)));
                        let bt = blk.and_then(|b| b["type"].as_str()).unwrap_or("text").to_string();
                        let (lbl, _) = crate::views::studio::revision_block_meta(&bt);
                        (
                            StudioMediaTarget::RevBlock { si, bi },
                            bt,
                            format!("{lbl} #{}", bi + 1),
                            extract_media_list(blk.and_then(|b| b.get("media"))),
                        )
                    }
                    ("quiz-q", Some(doc)) => {
                        let q = doc["questions"].as_array().and_then(|a| a.get(qi));
                        (
                            StudioMediaTarget::QuizQ { qi },
                            "quiz".to_string(),
                            format!("Question Q{}", qi + 1),
                            extract_media_list(q.and_then(|x| x.get("media"))),
                        )
                    }
                    ("exo-lead", Some(doc)) => (
                        StudioMediaTarget::ExoLead,
                        "exercise-lead".to_string(),
                        "Énoncé de l’exercice".to_string(),
                        extract_media_list(doc.get("media")),
                    ),
                    ("exo-q", Some(doc)) => {
                        let q = doc["questions"].as_array().and_then(|a| a.get(qi));
                        (
                            StudioMediaTarget::ExoQ { qi },
                            "exercise-question".to_string(),
                            format!("Question {}", qi + 1),
                            extract_media_list(q.and_then(|x| x.get("media"))),
                        )
                    }
                    ("exo-sq", Some(doc)) => {
                        let sq = doc["questions"].as_array().and_then(|a| a.get(qi))
                            .and_then(|q| q["subQuestions"].as_array().and_then(|b| b.get(sqi)));
                        (
                            StudioMediaTarget::ExoSubQ { qi, sqi },
                            "exercise-subquestion".to_string(),
                            format!("Question {} › Sous-question {}", qi + 1, (b'a' + (sqi % 26) as u8) as char),
                            extract_media_list(sq.and_then(|x| x.get("media"))),
                        )
                    }
                    _ => return,
                };
                self.studio_state.media_target = Some(target);
                self.studio_state.media_block_type = btype;
                self.studio_state.media_subject = subj;
                self.studio_state.media_draft = existing;
                self.studio_state.media_pick_gallery = false;
                if self.admin_state.media_items.is_empty() {
                    effs.push(json!({ "type": "media-list" }));
                }
                self.push_studio_media_editor_modal(effs);
            }
            "studio-blk-media-toggle-gal" => {
                self.studio_state.media_pick_gallery = !self.studio_state.media_pick_gallery;
                if self.studio_state.media_pick_gallery {
                    effs.push(json!({ "type": "media-list" }));
                }
                self.push_studio_media_editor_modal(effs);
            }
            "studio-blk-media-pick" => {
                let url = data["url"].as_str().unwrap_or("");
                let name = data["name"].as_str().unwrap_or("");
                if !url.is_empty() {
                    let stem = name.rsplit_once('.').map(|(a, _)| a).unwrap_or(name);
                    self.studio_state.media_draft.push(json!({
                        "src": url,
                        "alt": stem,
                        "position": "bottom",
                        "width": "68%"
                    }));
                    self.studio_state.media_pick_gallery = false;
                    self.push_studio_media_editor_modal(effs);
                }
            }
            "studio-blk-media-add-url" => {
                self.studio_state.media_draft.push(json!({
                    "src": "",
                    "position": "bottom",
                    "width": "68%"
                }));
                self.push_studio_media_editor_modal(effs);
            }
            "studio-blk-media-field" => {
                let mi = data["mi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let field = data["f"].as_str().unwrap_or("");
                if let Some(obj) = self.studio_state.media_draft.get_mut(mi).and_then(Value::as_object_mut) {
                    if field == "targetItem" {
                        let n = value.trim().parse::<u64>().unwrap_or(1).max(1);
                        obj.insert("targetItem".into(), json!(n));
                    } else if !field.is_empty() {
                        obj.insert(field.to_string(), json!(value));
                    }
                }
                if field == "anchor" {
                    self.push_studio_media_editor_modal(effs);
                }
            }
            "studio-blk-media-move" => {
                let mi = data["mi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                let len = self.studio_state.media_draft.len();
                let target = if dir < 0 { mi.checked_sub(1) } else if mi + 1 < len { Some(mi + 1) } else { None };
                if let Some(t) = target {
                    self.studio_state.media_draft.swap(mi, t);
                    self.push_studio_media_editor_modal(effs);
                }
            }
            "studio-blk-media-del" => {
                let mi = data["mi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                if mi < self.studio_state.media_draft.len() {
                    self.studio_state.media_draft.remove(mi);
                    self.push_studio_media_editor_modal(effs);
                }
            }
            "studio-blk-media-save" => {
                if let Some(target) = self.studio_state.media_target.clone() {
                    self.studio_state.push_undo();
                    let packed = pack_media_list(&self.studio_state.media_draft);
                    if let Some(ref mut doc) = self.studio_state.draft_doc {
                        let node_opt = match target {
                            StudioMediaTarget::RevBlock { si, bi } => doc
                                .get_mut("sections").and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(si))
                                .and_then(|s| s.get_mut("blocks")).and_then(Value::as_array_mut)
                                .and_then(|b| b.get_mut(bi))
                                .and_then(Value::as_object_mut),
                            StudioMediaTarget::QuizQ { qi } => doc
                                .get_mut("questions").and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(qi))
                                .and_then(Value::as_object_mut),
                            StudioMediaTarget::ExoLead => doc.as_object_mut(),
                            StudioMediaTarget::ExoQ { qi } => doc
                                .get_mut("questions").and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(qi))
                                .and_then(Value::as_object_mut),
                            StudioMediaTarget::ExoSubQ { qi, sqi } => doc
                                .get_mut("questions").and_then(Value::as_array_mut)
                                .and_then(|a| a.get_mut(qi))
                                .and_then(|q| q.get_mut("subQuestions")).and_then(Value::as_array_mut)
                                .and_then(|s| s.get_mut(sqi))
                                .and_then(Value::as_object_mut),
                        };
                        if let Some(obj) = node_opt {
                            match packed {
                                Some(m) => { obj.insert("media".into(), m); }
                                None => { obj.remove("media"); }
                            }
                            obj.remove("image");
                        }
                    }
                    self.studio_state.media_target = None;
                    self.studio_state.media_pick_gallery = false;
                    self.sync_studio_preview(effs);
                    effs.push(json!({ "type": "modal", "open": false }));
                    effs.push(json!({ "type": "toast", "message": "Images enregistrées sur le bloc (pensez à Publier)", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            // === Chapter & Resource Manager + Batch JSON Import ===
            "studio-new-chapter-modal" => {
                effs.push(json!({
                    "type": "modal",
                    "open": true,
                    "wide": false,
                    "portfolio": false,
                    "title": "Nouveau chapitre",
                    "subtitle": self.studio_state.class_id,
                    "body": render_new_chapter_modal(),
                    "footer": ""
                }));
            }
            "studio-ch-create" => {
                let title = data["title"].as_str().unwrap_or("").trim();
                if title.is_empty() { return; }
                let slug_res = json_engine::studio::op_studio_slugify(&json!({ "text": title }));
                let ch_id = slug_res["slug"].as_str().unwrap_or("nouveau").to_string();
                let cid = self.studio_state.class_id.clone();
                let class_mp = self.class_manifest_path(&cid);
                let Some(mut cdoc) = self.get_doc(&class_mp) else {
                    effs.push(json!({ "type": "toast", "message": "Manifeste de classe non chargé", "tone": "err" }));
                    return;
                };
                let exists = cdoc["chapters"].as_array().map(|a| a.iter().any(|c| c["id"].as_str() == Some(ch_id.as_str()))).unwrap_or(false);
                if exists {
                    effs.push(json!({ "type": "toast", "message": "Un chapitre avec cet identifiant existe déjà", "tone": "err" }));
                    return;
                }
                let ch_mp = format!("data/{cid}/{ch_id}/manifest.json");
                let ch_man = json!({ "id": ch_id, "title": title, "exercises": [] });
                if let Some(root) = cdoc.as_object_mut() {
                    let chs = root.entry("chapters".to_string()).or_insert_with(|| json!([]));
                    if let Some(arr) = chs.as_array_mut() {
                        arr.push(json!({ "id": ch_id, "title": title, "manifestPath": ch_mp, "quizzes": [], "revisions": [] }));
                    }
                }
                let ch_raw = serde_json::to_string_pretty(&ch_man).unwrap_or_default();
                let cls_raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                let mut e1 = self.store.publish_override(&ch_mp, &ch_raw, title, self.now_ms);
                let mut e2 = self.store.publish_override(&class_mp, &cls_raw, title, self.now_ms);
                effs.append(&mut e1);
                effs.append(&mut e2);
                self.data_cache.insert(ch_mp, ch_man);
                self.data_cache.insert(class_mp, cdoc);
                self.studio_state.open_chapters.insert(ch_id);
                effs.push(json!({ "type": "cloud-push-now", "reason": "chapter-create" }));
                effs.push(json!({ "type": "modal", "open": false }));
                effs.push(json!({ "type": "toast", "message": format!("Chapitre « {title} » créé et publié"), "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            "studio-open-res-manager" => {
                let ch_id = data["ch"].as_str().unwrap_or("").to_string();
                if ch_id.is_empty() { return; }
                let ex_mp = format!("data/{}/{ch_id}/manifest.json", self.studio_state.class_id);
                if self.get_doc(&ex_mp).is_none() {
                    self.queue_fetch(effs, &ex_mp, true);
                }
                self.studio_state.res_modal_ch_id = Some(ch_id);
                self.studio_state.import_entries.clear();
                self.studio_state.import_message = None;
                self.push_studio_resource_manager_modal(effs);
            }
            "studio-res-tab" => {
                self.studio_state.res_modal_tab = data["tab"].as_str().unwrap_or("exercise").to_string();
                self.push_studio_resource_manager_modal(effs);
            }
            "studio-ch-rename" => {
                let new_title = data["title"].as_str().unwrap_or("").trim();
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                if new_title.is_empty() { return; }
                let cid = self.studio_state.class_id.clone();
                let class_mp = self.class_manifest_path(&cid);
                if let Some(mut cdoc) = self.get_doc(&class_mp) {
                    if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                        ch.insert("title".into(), json!(new_title));
                    }
                    let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut pe = self.store.publish_override(&class_mp, &raw, new_title, self.now_ms);
                    effs.append(&mut pe);
                    self.data_cache.insert(class_mp, cdoc);
                    effs.push(json!({ "type": "cloud-push-now", "reason": "chapter-rename" }));
                    effs.push(json!({ "type": "toast", "message": "Chapitre renommé", "tone": "ok" }));
                    self.push_studio_resource_manager_modal(effs);
                    self.render_current_route(effs, "none");
                }
            }
            "studio-ch-delete" => {
                let ch_id = data["ch"].as_str().unwrap_or("").to_string();
                if ch_id.is_empty() { return; }
                let cid = self.studio_state.class_id.clone();
                let class_mp = self.class_manifest_path(&cid);
                if let Some(mut cdoc) = self.get_doc(&class_mp) {
                    if let Some(chs) = cdoc.get_mut("chapters").and_then(Value::as_array_mut) {
                        chs.retain(|c| c["id"].as_str() != Some(ch_id.as_str()));
                    }
                    let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut pe = self.store.publish_override(&class_mp, &raw, "Suppression chapitre", self.now_ms);
                    effs.append(&mut pe);
                    self.data_cache.insert(class_mp, cdoc);
                    self.studio_state.res_modal_ch_id = None;
                    effs.push(json!({ "type": "cloud-push-now", "reason": "chapter-delete" }));
                    effs.push(json!({ "type": "modal", "open": false }));
                    effs.push(json!({ "type": "toast", "message": "Chapitre retiré du catalogue", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            "studio-res-open" => {
                let p = Self::canonical_path(data["path"].as_str().unwrap_or(""));
                self.studio_state.res_modal_ch_id = None;
                effs.push(json!({ "type": "modal", "open": false }));
                if let Some(doc) = self.get_doc(&p) {
                    self.studio_state.open_doc(&p, doc);
                    self.studio_pending_open = None;
                } else {
                    self.studio_pending_open = Some(p.clone());
                    self.queue_fetch(effs, &p, false);
                }
                self.render_current_route(effs, "none");
            }
            "studio-res-create" => {
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                let cid = self.studio_state.class_id.clone();
                let kind = self.studio_state.res_modal_tab.clone();
                let class_mp = self.class_manifest_path(&cid);
                let Some(mut cdoc) = self.get_doc(&class_mp) else { return };
                let ch_title = cdoc["chapters"]
                    .as_array()
                    .and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str())))
                    .and_then(|c| c["title"].as_str())
                    .unwrap_or(&ch_id)
                    .to_string();

                let (new_path, template) = if kind == "exercise" {
                    let ex_mp = format!("data/{cid}/{ch_id}/manifest.json");
                    let mut ex_man = self.get_doc(&ex_mp).unwrap_or_else(|| json!({ "id": ch_id, "title": ch_title, "exercises": [] }));
                    let cur_ex = ex_man["exercises"].as_array().cloned().unwrap_or_default();
                    let next_info = json_engine::studio::op_studio_next_number(&json!({
                        "exercises": cur_ex,
                        "classId": cid,
                        "chapterId": ch_id
                    }));
                    let sid = next_info["suggestedId"].as_str().unwrap_or("exercice-1").to_string();
                    let stopic = next_info["suggestedTopic"].as_str().unwrap_or("Exercice 1").to_string();
                    let spath = next_info["suggestedPath"].as_str().unwrap_or("exercises/exercice-1.json").to_string();
                    let tpl = json!({
                        "id": sid,
                        "topic": stopic,
                        "difficulty": "moyen",
                        "context": "",
                        "questions": [{ "id": "q1", "content": "Énoncé de la question 1.", "hint": "", "correction": "" }]
                    });
                    if let Some(arr) = ex_man.as_object_mut().and_then(|m| m.entry("exercises".to_string()).or_insert_with(|| json!([])).as_array_mut()) {
                        arr.push(json!({ "id": sid, "path": spath }));
                    }
                    let tpl_raw = serde_json::to_string_pretty(&tpl).unwrap_or_default();
                    let man_raw = serde_json::to_string_pretty(&ex_man).unwrap_or_default();
                    let mut e1 = self.store.publish_override(&spath, &tpl_raw, &stopic, self.now_ms);
                    let mut e2 = self.store.publish_override(&ex_mp, &man_raw, &ch_title, self.now_ms);
                    effs.append(&mut e1);
                    effs.append(&mut e2);
                    if let Some(arr) = ex_man["exercises"].as_array() {
                        self.studio_state.chapter_exercises.insert(ch_id.clone(), arr.clone());
                    }
                    self.data_cache.insert(ex_mp, ex_man);
                    self.data_cache.insert(spath.clone(), tpl.clone());
                    (spath, tpl)
                } else if kind == "quiz" {
                    let existing_n = cdoc["chapters"].as_array().and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(|c| c["quizzes"].as_array()).map(|a| a.len()).unwrap_or(0);
                    let spath = format!("data/{cid}/{ch_id}/quiz/{ch_id}-quiz-{}.json", existing_n + 1);
                    let tpl = json!({
                        "title": format!("Quiz — {ch_title}"),
                        "questions": [empty_quiz_question("mcq", 0)]
                    });
                    if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                        let qs = ch.entry("quizzes".to_string()).or_insert_with(|| json!([]));
                        if let Some(arr) = qs.as_array_mut() {
                            arr.insert(0, json!({ "id": format!("quiz-{}", existing_n + 1), "path": spath }));
                        }
                        ch.insert("quizCount".into(), json!(1));
                    }
                    let tpl_raw = serde_json::to_string_pretty(&tpl).unwrap_or_default();
                    let cls_raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut e1 = self.store.publish_override(&spath, &tpl_raw, &ch_title, self.now_ms);
                    let mut e2 = self.store.publish_override(&class_mp, &cls_raw, &ch_title, self.now_ms);
                    effs.append(&mut e1);
                    effs.append(&mut e2);
                    self.data_cache.insert(class_mp, cdoc);
                    self.data_cache.insert(spath.clone(), tpl.clone());
                    (spath, tpl)
                } else {
                    let existing_n = cdoc["chapters"].as_array().and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(|c| c["revisions"].as_array()).map(|a| a.len()).unwrap_or(0);
                    let spath = format!("data/{cid}/{ch_id}/revisions/{ch_id}-revision-{}.json", existing_n + 1);
                    let tpl = json!({
                        "header": { "title": ch_title, "subtitle": "", "context": cid },
                        "sections": [{ "id": "section-1", "title": "Section 1", "blocks": [empty_revision_block("definition")] }]
                    });
                    if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                        let revs = ch.entry("revisions".to_string()).or_insert_with(|| json!([]));
                        if let Some(arr) = revs.as_array_mut() {
                            arr.push(json!({ "path": spath }));
                        }
                    }
                    let tpl_raw = serde_json::to_string_pretty(&tpl).unwrap_or_default();
                    let cls_raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut e1 = self.store.publish_override(&spath, &tpl_raw, &ch_title, self.now_ms);
                    let mut e2 = self.store.publish_override(&class_mp, &cls_raw, &ch_title, self.now_ms);
                    effs.append(&mut e1);
                    effs.append(&mut e2);
                    self.data_cache.insert(class_mp, cdoc);
                    self.data_cache.insert(spath.clone(), tpl.clone());
                    (spath, tpl)
                };

                self.studio_state.open_chapters.insert(ch_id);
                self.studio_state.res_modal_ch_id = None;
                self.studio_state.open_doc(&new_path, template);
                effs.push(json!({ "type": "cloud-push-now", "reason": "res-create" }));
                effs.push(json!({ "type": "modal", "open": false }));
                effs.push(json!({ "type": "toast", "message": "Ressource créée, publiée et ouverte dans le Studio", "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            "studio-res-move" => {
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                let idx = data["idx"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let dir = data["dir"].as_str().and_then(|s| s.parse::<i32>().ok()).unwrap_or(0);
                let ex_mp = format!("data/{}/{ch_id}/manifest.json", self.studio_state.class_id);
                if let Some(mut ex_man) = self.get_doc(&ex_mp) {
                    if let Some(arr) = ex_man.get_mut("exercises").and_then(Value::as_array_mut) {
                        let target = if dir < 0 { idx.checked_sub(1) } else if idx + 1 < arr.len() { Some(idx + 1) } else { None };
                        if let Some(t) = target {
                            arr.swap(idx, t);
                            let arr_clone = arr.clone();
                            let raw = serde_json::to_string_pretty(&ex_man).unwrap_or_default();
                            let mut pe = self.store.publish_override(&ex_mp, &raw, "Réorganisation exercices", self.now_ms);
                            effs.append(&mut pe);
                            self.studio_state.chapter_exercises.insert(ch_id, arr_clone);
                            self.data_cache.insert(ex_mp, ex_man);
                            effs.push(json!({ "type": "cloud-push-now", "reason": "res-reorder" }));
                            self.push_studio_resource_manager_modal(effs);
                            self.render_current_route(effs, "none");
                        }
                    }
                }
            }
            "studio-res-delete" => {
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                let path = Self::canonical_path(data["path"].as_str().unwrap_or(""));
                let kind = data["kind"].as_str().unwrap_or("exercise");
                if path.is_empty() { return; }
                let mut rm_e = self.store.remove_override(&path, self.now_ms);
                effs.append(&mut rm_e);
                if kind == "exercise" {
                    let ex_mp = format!("data/{}/{ch_id}/manifest.json", self.studio_state.class_id);
                    if let Some(mut ex_man) = self.get_doc(&ex_mp) {
                        if let Some(arr) = ex_man.get_mut("exercises").and_then(Value::as_array_mut) {
                            arr.retain(|e| Self::canonical_path(e["path"].as_str().unwrap_or("")) != path);
                            self.studio_state.chapter_exercises.insert(ch_id.clone(), arr.clone());
                        }
                        let raw = serde_json::to_string_pretty(&ex_man).unwrap_or_default();
                        let mut pe = self.store.publish_override(&ex_mp, &raw, "Retrait exercice", self.now_ms);
                        effs.append(&mut pe);
                        self.data_cache.insert(ex_mp, ex_man);
                    }
                } else {
                    let class_mp = self.class_manifest_path(&self.studio_state.class_id);
                    if let Some(mut cdoc) = self.get_doc(&class_mp) {
                        if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                            let key = if kind == "quiz" { "quizzes" } else { "revisions" };
                            if let Some(arr) = ch.get_mut(key).and_then(Value::as_array_mut) {
                                arr.retain(|e| Self::canonical_path(e["path"].as_str().unwrap_or("")) != path);
                            }
                            if kind == "quiz" && ch.get("quizzes").and_then(Value::as_array).map(|a| a.is_empty()).unwrap_or(true) {
                                ch.insert("quizCount".into(), json!(0));
                            }
                        }
                        let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                        let mut pe = self.store.publish_override(&class_mp, &raw, "Retrait ressource", self.now_ms);
                        effs.append(&mut pe);
                        self.data_cache.insert(class_mp, cdoc);
                    }
                }
                effs.push(json!({ "type": "cloud-push-now", "reason": "res-delete" }));
                effs.push(json!({ "type": "toast", "message": "Ressource retirée du catalogue", "tone": "ok" }));
                self.push_studio_resource_manager_modal(effs);
                self.render_current_route(effs, "none");
            }
            "studio-import-toggle-paste" => {
                self.studio_state.import_paste_mode = !self.studio_state.import_paste_mode;
                self.studio_state.import_message = None;
                self.push_studio_resource_manager_modal(effs);
            }
            "studio-import-paste-input" => {
                self.studio_state.import_paste_text = value.to_string();
            }
            "studio-import-analyze" => {
                let parsed = json_engine::studio::op_studio_parse_import(&json!({
                    "source": "collé.json",
                    "text": self.studio_state.import_paste_text
                }));
                self.studio_state.import_entries = parsed["entries"].as_array().cloned().unwrap_or_default();
                self.studio_state.import_message = None;
                self.push_studio_resource_manager_modal(effs);
            }
            "studio-import-commit" => {
                let Some(ch_id) = self.studio_state.res_modal_ch_id.clone() else { return };
                let cid = self.studio_state.class_id.clone();
                let valid: Vec<Value> = self
                    .studio_state
                    .import_entries
                    .iter()
                    .filter(|e| e["kind"].is_string() && e["error"].is_null())
                    .cloned()
                    .collect();
                if valid.is_empty() { return; }

                let class_mp = self.class_manifest_path(&cid);
                let ex_mp = format!("data/{cid}/{ch_id}/manifest.json");
                let mut cdoc = self.get_doc(&class_mp).unwrap_or_else(|| json!({ "chapters": [] }));
                let mut ex_man = self.get_doc(&ex_mp).unwrap_or_else(|| json!({ "id": ch_id, "title": ch_id, "exercises": [] }));

                let mut ex_next = json_engine::studio::op_studio_next_number(&json!({
                    "exercises": ex_man["exercises"].as_array().cloned().unwrap_or_default(),
                    "classId": cid,
                    "chapterId": ch_id
                }))["nextNumber"].as_u64().unwrap_or(1);

                let mut quiz_cnt = cdoc["chapters"]
                    .as_array()
                    .and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str())))
                    .and_then(|c| c["quizzes"].as_array())
                    .map(|a| a.len() as u64)
                    .unwrap_or(0);
                let mut rev_cnt = cdoc["chapters"]
                    .as_array()
                    .and_then(|a| a.iter().find(|c| c["id"].as_str() == Some(ch_id.as_str())))
                    .and_then(|c| c["revisions"].as_array())
                    .map(|a| a.len() as u64)
                    .unwrap_or(0);

                let mut ex_added = 0usize;
                let mut cls_changed = false;
                let mut imported_n = 0usize;

                for entry in valid {
                    let kind = entry["kind"].as_str().unwrap_or("");
                    let mut content = entry["content"].clone();
                    match kind {
                        "exercise" => {
                            let n = ex_next;
                            ex_next += 1;
                            let base = format!("exercice-{n}");
                            let path = format!("data/{cid}/{ch_id}/exercises/{base}.json");
                            if let Some(m) = content.as_object_mut() {
                                if m.get("id").and_then(Value::as_str).unwrap_or("").is_empty() {
                                    m.insert("id".into(), json!(base));
                                }
                                if m.get("topic").and_then(Value::as_str).unwrap_or("").is_empty() {
                                    m.insert("topic".into(), json!(format!("Exercice {n}")));
                                }
                            }
                            let raw = serde_json::to_string_pretty(&content).unwrap_or_default();
                            let mut pe = self.store.publish_override(&path, &raw, &base, self.now_ms);
                            effs.append(&mut pe);
                            self.data_cache.insert(path.clone(), content);
                            if let Some(arr) = ex_man.as_object_mut().and_then(|m| m.entry("exercises".to_string()).or_insert_with(|| json!([])).as_array_mut()) {
                                arr.push(json!({ "id": base, "path": path }));
                            }
                            ex_added += 1;
                            imported_n += 1;
                        }
                        "quiz" => {
                            quiz_cnt += 1;
                            let base = format!("quiz-{quiz_cnt}");
                            let path = format!("data/{cid}/{ch_id}/quiz/{base}.json");
                            let q_len = content["questions"].as_array().map(|a| a.len()).unwrap_or(0);
                            let raw = serde_json::to_string_pretty(&content).unwrap_or_default();
                            let mut pe = self.store.publish_override(&path, &raw, &base, self.now_ms);
                            effs.append(&mut pe);
                            self.data_cache.insert(path.clone(), content);
                            if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                                let qs = ch.entry("quizzes".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = qs.as_array_mut() {
                                    arr.insert(0, json!({ "id": base, "path": path }));
                                }
                                ch.insert("quizCount".into(), json!(q_len));
                                cls_changed = true;
                            }
                            imported_n += 1;
                        }
                        "revision" => {
                            rev_cnt += 1;
                            let base = format!("revision-{rev_cnt}");
                            let path = format!("data/{cid}/{ch_id}/revisions/{base}.json");
                            let raw = serde_json::to_string_pretty(&content).unwrap_or_default();
                            let mut pe = self.store.publish_override(&path, &raw, &base, self.now_ms);
                            effs.append(&mut pe);
                            self.data_cache.insert(path.clone(), content);
                            if let Some(ch) = cdoc.get_mut("chapters").and_then(Value::as_array_mut).and_then(|a| a.iter_mut().find(|c| c["id"].as_str() == Some(ch_id.as_str()))).and_then(Value::as_object_mut) {
                                let revs = ch.entry("revisions".to_string()).or_insert_with(|| json!([]));
                                if let Some(arr) = revs.as_array_mut() {
                                    arr.push(json!({ "path": path }));
                                }
                                cls_changed = true;
                            }
                            imported_n += 1;
                        }
                        _ => {}
                    }
                }
                if ex_added > 0 {
                    let raw = serde_json::to_string_pretty(&ex_man).unwrap_or_default();
                    let mut pe = self.store.publish_override(&ex_mp, &raw, "Import exercices", self.now_ms);
                    effs.append(&mut pe);
                    if let Some(arr) = ex_man["exercises"].as_array() {
                        self.studio_state.chapter_exercises.insert(ch_id.clone(), arr.clone());
                    }
                    self.data_cache.insert(ex_mp, ex_man);
                }
                if cls_changed {
                    let raw = serde_json::to_string_pretty(&cdoc).unwrap_or_default();
                    let mut pe = self.store.publish_override(&class_mp, &raw, "Import ressources", self.now_ms);
                    effs.append(&mut pe);
                    self.data_cache.insert(class_mp, cdoc);
                }
                self.studio_state.import_entries.clear();
                self.studio_state.import_paste_text.clear();
                self.studio_state.import_message = Some(format!("{imported_n} ressource(s) importée(s) et publiée(s) avec succès !"));
                effs.push(json!({ "type": "cloud-push-now", "reason": "batch-import" }));
                effs.push(json!({ "type": "toast", "message": format!("{imported_n} ressource(s) JSON importée(s)"), "tone": "ok" }));
                self.push_studio_resource_manager_modal(effs);
                self.render_current_route(effs, "none");
            }
            // === Version History ===
            "studio-history-modal" => {
                if let Some(ref p) = self.studio_state.current_path {
                    let canon = Self::canonical_path(p);
                    let entries = self.store.history.get(&canon).and_then(Value::as_array).cloned().unwrap_or_default();
                    effs.push(json!({
                        "type": "modal",
                        "open": true,
                        "wide": false,
                        "portfolio": false,
                        "title": "Historique des versions",
                        "subtitle": canon,
                        "body": render_history_modal(&canon, &entries),
                        "footer": ""
                    }));
                }
            }
            "studio-history-load" => {
                let hi = data["hi"].as_str().and_then(|s| s.parse::<usize>().ok()).unwrap_or(0);
                let path = Self::canonical_path(data["path"].as_str().unwrap_or(""));
                if let Some(raw) = self
                    .store
                    .history
                    .get(&path)
                    .and_then(Value::as_array)
                    .and_then(|a| a.get(hi))
                    .and_then(|e| e["json"].as_str())
                    .map(str::to_string)
                {
                    self.studio_state.push_undo();
                    self.studio_state.update_raw_json(&raw);
                    effs.push(json!({ "type": "modal", "open": false }));
                    effs.push(json!({ "type": "toast", "message": "Ancienne version chargée (cliquez sur Publier pour l’activer)", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            // === Global Media Gallery ===
            "studio-media-modal" => {
                self.studio_state.media_target = None;
                self.admin_state.media_loading = true;
                effs.push(json!({ "type": "media-list" }));
                effs.push(json!({
                    "type": "modal",
                    "open": true,
                    "wide": true,
                    "title": "Médiathèque",
                    "subtitle": "Importez des images (stockage cloud Firestore + compression automatique) ou copiez leur JSON",
                    "body": render_media_modal(&self.admin_state.media_items, true, &self.root_prefix),
                    "footer": ""
                }));
            }
            "studio-media-upload" => {
                effs.push(json!({ "type": "media-upload", "inputId": "st-media-file" }));
            }
            "studio-media-delete" => {
                let id = data["id"].as_str().unwrap_or("");
                if !id.is_empty() {
                    effs.push(json!({ "type": "media-delete", "id": id }));
                }
            }
            "studio-copy-media" => {
                let url = data["url"].as_str().unwrap_or("");
                if !url.is_empty() {
                    let snippet = serde_json::to_string_pretty(&json!({
                        "src": url,
                        "position": "bottom",
                        "width": "68%",
                        "alt": "",
                        "caption": ""
                    }))
                    .unwrap_or_default();
                    effs.push(json!({ "type": "copy-text", "text": snippet }));
                    effs.push(json!({ "type": "toast", "message": "Extrait JSON média copié", "tone": "ok" }));
                }
            }
            "studio-format" => {
                if let Some(doc) = self.studio_state.draft_doc.clone() {
                    let res = json_engine::studio::op_studio_format(&doc);
                    if let Some(txt) = res["formatted"].as_str() {
                        self.studio_state.push_undo();
                        self.studio_state.update_raw_json(txt);
                        effs.push(json!({ "type": "toast", "message": "JSON formaté et normalisé", "tone": "ok" }));
                        self.render_current_route(effs, "none");
                    }
                }
            }
            "studio-download" => {
                if let Some(ref p) = self.studio_state.current_path {
                    let fname = p.rsplit('/').next().unwrap_or("document.json");
                    effs.push(json!({
                        "type": "download",
                        "filename": fname,
                        "content": self.studio_state.raw_json
                    }));
                }
            }
            "studio-revert" => {
                if let Some(orig) = self.studio_state.original_doc.clone() {
                    if let Some(p) = self.studio_state.current_path.clone() {
                        self.studio_state.open_doc(&p, orig);
                        effs.push(json!({ "type": "toast", "message": "Modifications annulées", "tone": "ok" }));
                        self.render_current_route(effs, "none");
                    }
                }
            }
            "studio-publish" => {
                if let Some(ref err) = self.studio_state.parse_error {
                    effs.push(json!({
                        "type": "toast",
                        "message": format!("Publication impossible : JSON invalide ({err})"),
                        "tone": "err"
                    }));
                    return;
                }
                if let (Some(p), Some(doc)) = (self.studio_state.current_path.clone(), self.studio_state.draft_doc.clone()) {
                    let canon = Self::canonical_path(&p);
                    let title = doc["header"]["title"]
                        .as_str()
                        .or_else(|| doc["title"].as_str())
                        .or_else(|| doc["topic"].as_str())
                        .unwrap_or("Publication Studio")
                        .to_string();
                    let raw = serde_json::to_string_pretty(&doc).unwrap_or_else(|_| doc.to_string());
                    let mut pe = self.store.publish_override(&canon, &raw, &title, self.now_ms);
                    effs.append(&mut pe);
                    if self.studio_state.kind == "quiz" {
                        let q_len = doc["questions"].as_array().map(|a| a.len()).unwrap_or(0);
                        self.sync_studio_quiz_count_for_path(&canon, q_len, effs);
                    }
                    effs.push(json!({ "type": "cloud-push-now", "reason": "publish" }));
                    self.studio_state.original_doc = Some(doc);
                    self.studio_state.dirty = false;
                    effs.push(json!({ "type": "toast", "message": "Publié et synchronisé côté élève !", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            "studio-print" => {
                if self.studio_state.draft_doc.is_some() && self.studio_state.kind == "exercise" {
                    self.print_state.source_kind = "studio".into();
                    self.print_state.scope = "current".into();
                    self.print_state.open = true;
                    self.print_state.mobile_preview = false;
                    self.push_print_modal_effects(effs, true);
                }
            }
            _ => {}
        }
    }
}

fn loading_skeleton(label: &str) -> String {
    format!(
        r#"<main class="page-main"><div class="empty"><div class="skeleton" style="width:180px;height:14px;margin-bottom:10px"></div><div class="body-muted">{}</div></div></main>"#,
        esc(label)
    )
}

fn load_error_card(title: &str, detail: &str, show_classes_btn: bool) -> String {
    let classes_btn = if show_classes_btn {
        r##"<a class="btn" href="#/eleve">Choisir une classe</a>"##
    } else {
        ""
    };
    format!(
        r##"<main class="page-main"><div class="empty" role="alert"><div style="font:600 18px/1.3 var(--display, var(--serif));color:var(--ink);margin-bottom:6px">{t}</div><p class="body-muted" style="max-width:420px;margin:0 auto 16px">{d}</p><div style="display:flex;gap:10px;justify-content:center;flex-wrap:wrap"><button class="btn primary" type="button" data-action="retry-load">Réessayer</button>{classes_btn}</div></div></main>"##,
        t = esc(title),
        d = esc(detail),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::math_html::{render_inline_title, render_math};

    /// App élève authentifiée pour les tests fonctionnels complets.
    fn guest_app() -> App {
        let mut app = App::new();
        let _ = app.store.set_profile_field("loginSkipped", json!(true));
        let _ = app.store.set_student_user(Some(json!({
            "uid": "st-test-01",
            "phone": "+212600000001",
            "firstName": "Amina",
            "lastName": "Test",
            "displayName": "Amina Test",
            "provider": "phone"
        })));
        app
    }

    /// App élève véritablement en mode « Accès sans compte » (non authentifiée).
    fn unauthed_guest_app() -> App {
        let mut app = App::new();
        let _ = app.store.set_profile_field("loginSkipped", json!(true));
        app
    }

    #[test]
    fn login_screen_gates_entry_until_google_or_guest() {
        let mut app = App::new();
        app.classes = vec![json!({ "id": "tronc-commun-sc", "title": "Tronc commun" })];
        let res = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        assert_eq!(app.current_route, Route::Login { mode: "login".into() });
        assert!(!app.current_route.has_sidebar());
        let effs = res["effects"].as_array().unwrap();
        let sync = effs.iter().find(|e| e["type"] == "sync-shell").unwrap();
        assert_eq!(sync["hasSb"], json!(false));
        assert_eq!(sync["view"], json!("login"));
        let html = effs.iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(html.contains("login-screen"));
        assert!(html.contains(r#"data-action="student-phone-submit""#));
        assert!(html.contains(r#"name="phone""#));
        assert!(html.contains(r#"name="password""#));
        assert!(html.contains(r#"data-action="student-google-login""#));
        assert!(html.contains(r#"data-action="student-continue-guest""#));

        // Switch to register mode -> Prénom & Nom fields appear
        let reg = app.handle("event", &json!({ "action": "login-mode", "data": { "mode": "register" }, "now": 1200 }));
        assert_eq!(app.current_route, Route::Login { mode: "register".into() });
        let reg_html = reg["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(reg_html.contains(r#"name="firstName""#));
        assert!(reg_html.contains(r#"name="lastName""#));

        // Phone auth result signs in and redirects away from Route::Login
        let ph_ok = app.handle("student-phone-auth-result", &json!({
            "ok": true,
            "user": {
                "uid": "st-p-1234",
                "phone": "+212612345678",
                "firstName": "Salma",
                "lastName": "Bennani",
                "displayName": "Salma Bennani",
                "provider": "phone"
            },
            "now": 1500
        }));
        assert_eq!(app.current_route, Route::RolePicker);
        let role_html = ph_ok["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(role_html.contains("Votre classe"));
        assert!(role_html.contains("Salma"));

        // Logout returns cleanly to Route::Login with sidebar disabled
        let out = app.handle("event", &json!({ "action": "student-logout", "data": {}, "now": 2000 }));
        assert_eq!(app.current_route, Route::Login { mode: "login".into() });
        assert_eq!(
            out["effects"].as_array().unwrap().iter().find(|e| e["type"] == "sync-shell").unwrap()["hasSb"],
            json!(false)
        );

        // Guest continuation exits Route::Login
        let gst = app.handle("event", &json!({ "action": "student-continue-guest", "data": {}, "now": 2500 }));
        assert_eq!(app.current_route, Route::RolePicker);
        assert!(gst["effects"].as_array().unwrap().iter().any(|e| e["type"] == "set-hash" && e["hash"] == "#/eleve"));
    }

    #[test]
    fn login_screen_omits_welcome_label_and_logo_uses_mathix_badge() {
        let mut app = App::new();
        let res = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/connexion",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let html = res["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["type"] == "mount")
            .unwrap()["html"]
            .as_str()
            .unwrap();
        assert!(!html.contains("Bienvenue sur Mathix"), "Bienvenue sur Mathix must be removed: {html}");
        assert!(!html.contains("mx-logo-svg"), "login SVG icon logo must be removed: {html}");
        assert!(!html.contains("login-mark"), "login-mark logo box must be removed: {html}");
        assert!(!html.contains("mx-art-frame"), "frameless Mathix wordmark must not render an ink box frame: {html}");
        assert!(html.contains("mx-art-badge"), "Mathix wordmark container missing: {html}");
        assert!(html.contains("login-wordmark"), "single Mathix wordmark missing: {html}");
        assert!(html.contains("mx-alpha"), "KaTeX red alpha span missing: {html}");
        assert!(html.contains("mathnormal") && html.contains("α"), "KaTeX alpha symbol missing: {html}");
        assert!(html.contains(r#"aria-label="Mathix""#), "accessible Mathix aria-label missing: {html}");
        assert!(html.contains(r#"class="login-card" data-mode="login""#), "login-card data-mode=login missing: {html}");
        assert!(
            html.contains("Connectez-vous à Mathix pour retrouver tous vos cours, quiz, exercices et scores."),
            "login lead must mention Mathix: {html}"
        );

        let reg_res = app.handle("event", &json!({ "action": "login-mode", "data": { "mode": "register" }, "now": 1100 }));
        let reg_html = reg_res["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["type"] == "mount")
            .unwrap()["html"]
            .as_str()
            .unwrap();
        assert!(reg_html.contains(r#"class="login-card" data-mode="register""#), "login-card data-mode=register missing: {reg_html}");
        assert!(
            reg_html.contains("Créez votre compte Mathix pour débloquer tous les chapitres, quiz, exercices et examens."),
            "register lead must mention Mathix: {reg_html}"
        );
        assert!(reg_html.contains(r#"class="mx-lang-capsule""#), "Futuristic FR/AR lang capsule missing on login: {reg_html}");
        assert!(reg_html.contains(r#"data-action="set-lang" data-lang="ar""#), "Arabic capsule pill missing: {reg_html}");

        let ar_res = app.handle("event", &json!({ "action": "set-lang", "value": "ar", "data": { "lang": "ar" }, "now": 1200 }));
        let ar_html = ar_res["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["type"] == "mount")
            .unwrap()["html"]
            .as_str()
            .unwrap();
        assert!(ar_html.contains("أنشئ حسابك على Mathix"), "Arabic register lead missing after set-lang: {ar_html}");
        assert!(ar_res["effects"].as_array().unwrap().iter().any(|e| {
            e["type"] == "sync-shell" && e["lang"] == "ar" && e["palette"] == "mineral"
        }));
        assert_eq!(app.store.palette(), "mineral");

        // Switching back to FR restores previous palette ("quizlet")
        let fr_res = app.handle("event", &json!({ "action": "set-lang", "data": { "lang": "fr" }, "now": 1350 }));
        assert!(fr_res["effects"].as_array().unwrap().iter().any(|e| {
            e["type"] == "sync-shell" && e["lang"] == "fr" && e["palette"] == "quizlet"
        }));
        assert_eq!(app.store.palette(), "quizlet");
    }

    #[test]
    fn guest_access_allows_any_class_with_flexible_max_one_full_chapter_per_class() {
        let mut app = unauthed_guest_app();
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": { "mathplus:profile": r#"{"classId":"2eme-bac-sc-math","loginSkipped":true}"# },
            "session": {},
            "now": 1000
        }));
        let class_doc_2bac = json!({
            "title": "2e Bac Sciences Mathématiques",
            "chapters": [
                {
                    "id": "mise-a-niveau",
                    "title": "Mise à niveau",
                    "pinned": true,
                    "revisions": [{ "path": "data/2eme-bac-sc-math/mise-a-niveau/rev.json" }],
                    "quizzes": [{ "path": "data/2eme-bac-sc-math/mise-a-niveau/quiz.json" }],
                    "hasExercises": false
                },
                {
                    "id": "limites-continuite",
                    "title": "Limites et continuité",
                    "revisions": [
                        { "path": "data/2eme-bac-sc-math/limites-continuite/rev1.json" },
                        { "path": "data/2eme-bac-sc-math/limites-continuite/rev2.json" }
                    ],
                    "quizzes": [{ "path": "data/2eme-bac-sc-math/limites-continuite/quiz1.json" }],
                    "hasExercises": true
                },
                {
                    "id": "suites-numeriques",
                    "title": "Suites numériques",
                    "revisions": [
                        { "path": "data/2eme-bac-sc-math/suites-numeriques/rev1.json" },
                        { "path": "data/2eme-bac-sc-math/suites-numeriques/rev2.json" }
                    ],
                    "quizzes": [{ "path": "data/2eme-bac-sc-math/suites-numeriques/quiz1.json" }],
                    "hasExercises": true
                }
            ]
        });
        let dash = app.handle("fetch-result", &json!({
            "id": "data/classes/2eme-bac-sc-math.json",
            "ok": true,
            "data": class_doc_2bac
        }));
        let dash_html = dash["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["type"] == "mount")
            .unwrap()["html"]
            .as_str()
            .unwrap();
        // Advanced tabs stay locked for guests
        assert!(dash_html.contains(r#"data-tab="examens" aria-selected="false" data-locked="true""#));
        // No extra banner zone created: tooltip conveys the flexible 1-chapter-per-class rule
        assert!(!dash_html.contains("guest-quota-bar"));
        assert!(dash_html.contains("1 chapitre complet au choix dans cette classe"));
        assert!(dash_html.contains("#/eleve/2eme-bac-sc-math/revision/limites-continuite/data/2eme-bac-sc-math/limites-continuite/rev1.json"));
        assert!(dash_html.contains("#/eleve/2eme-bac-sc-math/revision/suites-numeriques/data/2eme-bac-sc-math/suites-numeriques/rev1.json"));
        assert!(!dash_html.contains("is-guest-locked"));

        // Clicking Examens tab as guest redirects to login with a real toast message
        let ex_tab = app.handle("event", &json!({ "action": "dash-tab", "data": { "tab": "examens" }, "now": 1200 }));
        assert_eq!(app.current_route, Route::Login { mode: "login".into() });
        assert!(ex_tab["effects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["type"] == "toast" && e["message"].as_str().map(|s| !s.is_empty()).unwrap_or(false)));

        // Guest freely chooses Chapter 3 ("suites-numeriques") instead of Chapter 1!
        let claim_res = app.handle("hashchange", &json!({
            "hash": "#/eleve/2eme-bac-sc-math/revision/suites-numeriques/data/2eme-bac-sc-math/suites-numeriques/rev1.json"
        }));
        assert!(matches!(app.current_route, Route::Revision { ref chapter_id, .. } if chapter_id == "suites-numeriques"));
        // Persists mathplus:guest-quota and shows activation toast
        let claim_effs = claim_res["effects"].as_array().unwrap();
        assert!(claim_effs.iter().any(|e| e["type"] == "storage-set" && e["key"] == KEY_GUEST_QUOTA));
        assert!(claim_effs.iter().any(|e| e["type"] == "toast" && e["message"].as_str().unwrap_or("").contains("Suites numériques")));

        // Inside the claimed chapter ("suites-numeriques"): ALL revisions, quiz, and ALL exercises work!
        let _ = app.handle("hashchange", &json!({
            "hash": "#/eleve/2eme-bac-sc-math/revision/suites-numeriques/data/2eme-bac-sc-math/suites-numeriques/rev2.json"
        }));
        assert!(matches!(app.current_route, Route::Revision { ref path, .. } if path.ends_with("rev2.json")));

        let _ = app.handle("hashchange", &json!({
            "hash": "#/eleve/2eme-bac-sc-math/quiz/suites-numeriques/data/2eme-bac-sc-math/suites-numeriques/quiz1.json"
        }));
        assert!(matches!(app.current_route, Route::Quiz { ref chapter_id, .. } if chapter_id == "suites-numeriques"));

        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/suites-numeriques/manifest.json",
            "ok": true,
            "data": {
                "title": "Suites numériques",
                "exercises": [
                    { "id": "e1", "number": 1, "path": "data/2eme-bac-sc-math/suites-numeriques/ex1.json" },
                    { "id": "e2", "number": 2, "path": "data/2eme-bac-sc-math/suites-numeriques/ex2.json" }
                ]
            }
        }));
        let _ = app.handle("hashchange", &json!({
            "hash": "#/eleve/2eme-bac-sc-math/exercices/suites-numeriques?ex=data/2eme-bac-sc-math/suites-numeriques/ex2.json"
        }));
        assert!(matches!(app.current_route, Route::ExerciseDetail { ref ex_path, .. } if ex_path.ends_with("ex2.json")));

        // Path-spoofing another chapter's file under the claimed chapter ID is blocked!
        let _ = app.handle("hashchange", &json!({
            "hash": "#/eleve/2eme-bac-sc-math/revision/suites-numeriques/data/2eme-bac-sc-math/limites-continuite/rev1.json"
        }));
        assert_eq!(app.current_route, Route::Login { mode: "login".into() });

        // Returning to 2eme-bac dashboard shows Offert badge & tooltip on Suites numériques and locks other chapters
        let dash_after = app.handle("hashchange", &json!({ "hash": "#/eleve/2eme-bac-sc-math" }));
        let dash_after_html = dash_after["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["type"] == "mount")
            .unwrap()["html"]
            .as_str()
            .unwrap();
        assert!(!dash_after_html.contains("guest-quota-bar"));
        assert!(dash_after_html.contains("Chapitre offert actif : « Suites numériques »"));
        assert!(dash_after_html.contains("is-guest-claimed"));
        assert!(dash_after_html.contains("is-guest-locked"));
        assert!(!dash_after_html.contains("#/eleve/2eme-bac-sc-math/revision/limites-continuite/"));
        assert!(dash_after_html.contains("#/eleve/2eme-bac-sc-math/revision/suites-numeriques/"));

        // Direct navigation to another chapter in the SAME class bounces to login with message
        let blk = app.handle("hashchange", &json!({
            "hash": "#/eleve/2eme-bac-sc-math/revision/limites-continuite/data/2eme-bac-sc-math/limites-continuite/rev1.json"
        }));
        assert_eq!(app.current_route, Route::Login { mode: "login".into() });
        assert!(blk["effects"]
            .as_array()
            .unwrap()
            .iter()
            .any(|e| e["type"] == "toast" && e["message"].as_str().unwrap_or("").contains("Suites numériques")));

        // Resetting progress does NOT bypass the consumed guest quota!
        let _ = app.store.reset_all();
        assert_eq!(
            app.store.guest_claimed_chapter("2eme-bac-sc-math", Some(&class_doc_2bac)).as_deref(),
            Some("suites-numeriques")
        );

        // Switching to ANOTHER class ("1ere-bac-sc-math") gives an independent fresh 0/1 chapter choice!
        let _ = app.handle("hashchange", &json!({ "hash": "#/eleve/1ere-bac-sc-math" }));
        let class_doc_1bac = json!({
            "title": "1re Bac Sciences Mathématiques",
            "chapters": [
                {
                    "id": "logique",
                    "title": "Notions de logique",
                    "revisions": [{ "path": "data/1ere-bac-sc-math/logique/rev1.json" }],
                    "quizzes": [{ "path": "data/1ere-bac-sc-math/logique/quiz1.json" }],
                    "hasExercises": true
                },
                {
                    "id": "ensembles",
                    "title": "Ensembles et applications",
                    "revisions": [{ "path": "data/1ere-bac-sc-math/ensembles/rev1.json" }],
                    "quizzes": [{ "path": "data/1ere-bac-sc-math/ensembles/quiz1.json" }],
                    "hasExercises": true
                }
            ]
        });
        let dash_1bac = app.handle("fetch-result", &json!({
            "id": "data/classes/1ere-bac-sc-math.json",
            "ok": true,
            "data": class_doc_1bac
        }));
        let dash_1bac_html = dash_1bac["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["type"] == "mount")
            .unwrap()["html"]
            .as_str()
            .unwrap();
        assert!(!dash_1bac_html.contains("guest-quota-bar"));
        assert!(!dash_1bac_html.contains("is-guest-locked"));
        assert!(dash_1bac_html.contains("1 chapitre complet au choix dans cette classe"));

        // Guest claims "ensembles" in 1ere-bac; "logique" then locks while "suites-numeriques" stays active in 2eme-bac
        let _ = app.handle("hashchange", &json!({
            "hash": "#/eleve/1ere-bac-sc-math/quiz/ensembles/data/1ere-bac-sc-math/ensembles/quiz1.json"
        }));
        assert!(matches!(app.current_route, Route::Quiz { ref chapter_id, .. } if chapter_id == "ensembles"));
        assert_eq!(app.store.guest_total_claimed_classes(), 2);

        let _ = app.handle("hashchange", &json!({
            "hash": "#/eleve/1ere-bac-sc-math/revision/logique/data/1ere-bac-sc-math/logique/rev1.json"
        }));
        assert_eq!(app.current_route, Route::Login { mode: "login".into() });

        // Signing in unlocks all chapters across all classes immediately
        let _ = app.store.set_student_user(Some(json!({ "uid": "st-99", "provider": "phone" })));
        let _ = app.handle("hashchange", &json!({
            "hash": "#/eleve/2eme-bac-sc-math/revision/limites-continuite/data/2eme-bac-sc-math/limites-continuite/rev1.json"
        }));
        assert!(matches!(app.current_route, Route::Revision { ref chapter_id, .. } if chapter_id == "limites-continuite"));
    }

    #[test]
    fn admin_announcement_emits_native_notify_to_matching_student() {
        let mut st = guest_app();
        let _ = st.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": { "mathplus:profile": r#"{"classId":"2eme-bac-sc-math","loginSkipped":true}"# },
            "session": {},
            "now": 1000
        }));

        // Announcement targeting another class is filtered out
        let other_res = st.handle("cloud-sync-apply", &json!({
            "config": {
                "announcement": {
                    "id": "ntf-10",
                    "title": "Info 1re Bac",
                    "body": "Révision logique",
                    "classId": "1ere-bac-sc-math",
                    "url": "#/eleve/1ere-bac-sc-math",
                    "sentAt": 10
                }
            },
            "manual": false
        }));
        assert!(!other_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "native-notify"));

        // Announcement targeting this student's class emits native-notify effect
        let match_res = st.handle("cloud-sync-apply", &json!({
            "config": {
                "announcement": {
                    "id": "ntf-20",
                    "title": "Examen blanc",
                    "body": "Nouvelle série 2e Bac disponible",
                    "classId": "2eme-bac-sc-math",
                    "url": "#/eleve/2eme-bac-sc-math",
                    "sentAt": 20
                }
            },
            "manual": false
        }));
        assert!(match_res["effects"].as_array().unwrap().iter().any(|e| {
            e["type"] == "native-notify"
                && e["id"] == "ntf-20"
                && e["title"] == "Examen blanc"
                && e["url"] == "#/eleve/2eme-bac-sc-math"
        }));
    }

    #[test]
    fn route_parsing_student() {
        assert_eq!(parse_route("#/connexion", false, None, false), Route::Login { mode: "login".into() });
        assert_eq!(parse_route("#/inscription", false, None, false), Route::Login { mode: "register".into() });
        assert_eq!(parse_route("#/eleve", false, None, true), Route::Login { mode: "login".into() });
        assert_eq!(parse_route("#/eleve", false, None, false), Route::RolePicker);
        assert_eq!(
            parse_route("#/eleve/2eme-bac-sc-math?tab=problemes", false, None, false),
            Route::Dashboard {
                class_id: "2eme-bac-sc-math".into(),
                tab: "problemes".into()
            }
        );
        assert_eq!(
            parse_route("#/eleve/2eme-bac-sc-math/revision/problemes/data/2eme-bac-sc-math/problemes/prob_vote.json", false, None, false),
            Route::Revision {
                class_id: "2eme-bac-sc-math".into(),
                chapter_id: "problemes".into(),
                path: "data/2eme-bac-sc-math/problemes/prob_vote.json".into(),
            }
        );
        assert!(App::has_problemes("1ere-bac-sc-math"));
        assert!(!App::has_problemes("1ere-bac-sc-ex"));
        assert!(App::has_problemes("2eme-bac-sc-math"));
    }

    #[test]
    fn math_html_supports_textbf_setcounter_nested_lists_and_tables() {
        let html = render_math(r"\textbf{Définition} : \begin{enumerate}\setcounter{enumi}{2}\item Premier\begin{enumerate}\item Sous-item\end{enumerate}\end{enumerate}");
        assert!(html.contains("<strong>Définition</strong>"), "got: {html}");
        assert!(!html.contains(r"\textbf"), "literal \\textbf leaked: {html}");
        assert!(html.contains(">3</span>"), "setcounter missing: {html}");
        assert!(html.contains(">a)</span>"), "nested marker missing: {html}");
        assert!(html.contains("Sous-item"), "nested item missing: {html}");

        // \textbf wrapping math and \textbf after \$ escaped dollar
        let mixed = render_math(r"Coût $5\$$ puis \textbf{Théorème $a = b$} et \textbf{Note} : $x \iff y$.");
        assert!(mixed.contains("<strong>Théorème"), "mixed math in textbf failed: {mixed}");
        assert!(mixed.contains("<strong>Note</strong>"), "textbf after escaped dollar failed: {mixed}");
        assert!(!mixed.contains(r"\textbf"), "literal \\textbf leaked in mixed: {mixed}");

        // \textbf on a line with math command must not be wrapped into display math
        let line = render_math("Intro\n\\textbf{A} \\iff B\nSuite");
        assert!(line.contains("<strong>A</strong>"), "mid-line textbf broken: {line}");
        assert!(!line.contains(r"\textbf"), "literal \\textbf leaked on line: {line}");

        let title = render_inline_title(r"Notion de logique : $P \Rightarrow Q$");
        assert!(title.contains("math-tex"), "inline title math missing: {title}");
        assert!(title.contains("Notion de logique"), "inline title text missing: {title}");
    }

    #[test]
    fn store_progressive_unlock_and_backup() {
        let mut st = Store::new();
        assert_eq!(st.unlock_state("1ere-bac-sc-math", "logique", "Logique"), (false, false));
        let _ = st.set_revision_pct("1ere-bac-sc-math", "logique", "rev.json", 15, 1000);
        assert_eq!(st.unlock_state("1ere-bac-sc-math", "logique", "Logique"), (true, false));
        let _ = st.record_quiz_answered("1ere-bac-sc-math", "logique", 2, 10, 2000);
        assert_eq!(st.unlock_state("1ere-bac-sc-math", "logique", "Logique"), (true, true));

        // Mise à niveau follows standard padlock unlock rules unless freeMode is enabled
        assert_eq!(st.unlock_state("2eme-bac-sc-math", "mise-a-niveau", "Mise à niveau"), (false, false));
        let _ = st.set_revision_pct("2eme-bac-sc-math", "mise-a-niveau", "rev.json", 10, 1500);
        assert_eq!(st.unlock_state("2eme-bac-sc-math", "mise-a-niveau", "Mise à niveau"), (true, false));
        let _ = st.record_quiz_answered("2eme-bac-sc-math", "mise-a-niveau", 3, 20, 2500);
        assert_eq!(st.unlock_state("2eme-bac-sc-math", "mise-a-niveau", "Mise à niveau"), (true, true));

        let backup = st.export_backup(3000);
        let mut st2 = Store::new();
        assert!(st2.import_backup(&backup).is_ok());
        assert_eq!(st2.revision_pct("1ere-bac-sc-math", "logique", Some("rev.json")), 15);
    }

    #[test]
    fn quiz_grading_engine() {
        let doc = json!({
            "title": "Logique",
            "questions": [
                { "type": "mcq", "prompt": "$2+2=$", "options": ["3", "4"], "correctIndex": 1 },
                { "type": "input", "prompt": "Calculer $3 \\times 5$", "answer": "15" }
            ]
        });
        let mut qs = QuizState::default();
        qs.init_from_doc("1ere-bac-sc-math", "logique", &doc, false, "", "");
        qs.selected_choice = Some(1);
        assert!(qs.evaluate_current());
        assert!(!qs.advance());
        qs.input_value = " 15 ".into();
        assert!(qs.evaluate_current());
        assert!(qs.advance());
        assert!(qs.finished);
        assert_eq!(qs.score, 2);
    }

    #[test]
    fn app_end_to_end_init_and_render() {
        let mut app = guest_app();
        let res = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        assert_eq!(res["ok"], json!(true));
        let manifest = json!({
            "classes": [
                { "id": "1ere-bac-sc-math", "title": "1ère Bac Sciences Mathématiques", "path": "data/1ere-bac-sc-math/manifest.json" }
            ]
        });
        let r2 = app.handle("fetch-result", &json!({
            "id": "data/manifest.json",
            "ok": true,
            "data": manifest
        }));
        let effs = r2["effects"].as_array().unwrap();
        let mount = effs.iter().find(|e| e["type"] == "mount").unwrap();
        assert!(mount["html"].as_str().unwrap().contains("1ère Bac Sciences Mathématiques"));
    }

    #[test]
    fn dashboard_recovers_from_invalid_class_and_transient_fetch_error() {
        // 1. Stale/invalid classId in localStorage redirects to RolePicker once manifest loads
        let mut app = guest_app();
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": { "mathplus:profile": r#"{"classId":"obsolete-class","loginSkipped":true}"# },
            "session": {},
            "now": 1000
        }));
        let manifest = json!({
            "classes": [
                { "id": "2eme-bac-sc-math", "title": "2ème Bac Sciences Mathématiques", "path": "data/classes/2eme-bac-sc-math.json" }
            ]
        });
        let r = app.handle("fetch-result", &json!({
            "id": "data/manifest.json",
            "ok": true,
            "data": manifest
        }));
        assert_eq!(app.current_route, Route::RolePicker);
        let mount = r["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap();
        assert!(mount["html"].as_str().unwrap().contains("Votre classe"));

        // 2. Transient fetch failure shows error card (not infinite skeleton) and retry-load re-queues fetch
        let _ = app.handle("hashchange", &json!({ "hash": "#/eleve/2eme-bac-sc-math", "now": 2000 }));
        let r_fail = app.handle("fetch-result", &json!({
            "id": "data/classes/2eme-bac-sc-math.json",
            "ok": false,
            "data": null
        }));
        let err_html = r_fail["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(err_html.contains("Réessayer"), "expected retry button, got: {err_html}");
        assert!(!err_html.contains("Chargement du programme"), "should not stay stuck on skeleton");

        let r_retry = app.handle("event", &json!({ "action": "retry-load", "data": {}, "now": 3000 }));
        let has_refetch = r_retry["effects"].as_array().unwrap().iter().any(|e| {
            e["type"] == "fetch" && e["id"] == "data/classes/2eme-bac-sc-math.json"
        });
        assert!(has_refetch, "retry-load must re-queue failed class manifest fetch");
    }

    #[test]
    fn dashboard_hides_cadre_in_learn_tab_and_locks_mise_a_niveau() {
        let mut app = guest_app();
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/manifest.json",
            "ok": true,
            "data": { "classes": [{ "id": "2eme-bac-sc-math", "title": "2ème Bac Sc Math" }] }
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/examen/cadre_referentiel.json",
            "ok": true,
            "data": { "sections": [{ "category": "method", "id": "m1", "title": "Savoir dériver" }] }
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/examen/index.json",
            "ok": true,
            "data": { "examens": [{ "title": "Bac 2024", "year": 2024, "session": "Normale", "path": "data/2eme-bac-sc-math/examen/e1.json" }] }
        }));
        let res = app.handle("fetch-result", &json!({
            "id": "data/classes/2eme-bac-sc-math.json",
            "ok": true,
            "data": {
                "title": "2ème Bac Sc Math",
                "chapters": [
                    {
                        "id": "mise-a-niveau",
                        "title": "Mise à niveau",
                        "revisions": [{ "path": "data/2eme-bac-sc-math/mise-a-niveau/rev.json" }],
                        "quizzes": [{ "path": "data/2eme-bac-sc-math/mise-a-niveau/quiz.json" }],
                        "hasExercises": true
                    }
                ]
            }
        }));
        let learn_html = res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(!learn_html.contains("Cadre référentiel officiel"), "Cadre banner must not appear in Apprendre tab: {learn_html}");
        assert!(!learn_html.contains("cadre-link"), "cadre-link must not appear in Apprendre tab");
        assert!(learn_html.contains("Verrouillé"), "Mise à niveau must start locked with padlock");
        assert!(!learn_html.contains(r#"class="meta""#), "Chapter rows must not display fiche/quiz/exercices metadata subline");

        let ex_tab = app.handle("event", &json!({ "action": "dash-tab", "data": { "tab": "examens" }, "now": 2000 }));
        let ex_html = ex_tab["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| (e["type"] == "patch" && e["selector"] == "#dash-panel") || e["type"] == "mount")
            .unwrap()["html"]
            .as_str()
            .unwrap();
        assert!(ex_html.contains("Cadre ↗"), "Cadre link should remain in Examens tab");
    }

    #[test]
    fn revision_warning_button_and_upgraded_focus_mode() {
        let mut app = guest_app();
        let sheet_path = "data/2eme-bac-sc-math/limites-continuite/revisions/fiche.json";
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": format!("#/eleve/2eme-bac-sc-math/revision/limites-continuite/{sheet_path}"),
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let doc = json!({
            "header": { "title": "Limites" },
            "sections": [{
                "id": "s1",
                "title": "Limites",
                "blocks": [
                    {
                        "type": "definition",
                        "title": "C'est quoi \\mathqst{la continuité}",
                        "content": "Soit $f$ définie au voisinage de $a$.\\par\\smallskip On dit que $f$ est continue en $a$ si $\\lim_{x \\to a} f(x) = f(a)$."
                    },
                    {
                        "type": "application",
                        "content": "\\qst{Calculer $\\lim_{x \\to 1} \\frac{x^2-1}{x-1}$.}\\begin{enumerate}\\item On factorise : $(x-1)(x+1)$.\\item On simplifie et on passe à la limite : $2$.\\end{enumerate}"
                    },
                    {
                        "type": "warning",
                        "content": "Ne pas confondre $\\sqrt{x^2}=|x|$ et $x$ au voisinage de $-\\infty$."
                    }
                ]
            }]
        });
        let r = app.handle("fetch-result", &json!({
            "id": sheet_path,
            "ok": true,
            "data": doc
        }));
        let html = r["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(html.contains(r#"class="warn-btn""#), "warning block must render sticky-note warn-btn");
        assert!(html.contains(r#"data-blk-idx="3""#), "warning trigger must carry block index");
        assert!(html.contains(">Attention</span>"), "warning button must show Attention label");

        // Open Focus on warning block (blk 3)
        let r_warn = app.handle("event", &json!({ "action": "rev-focus", "data": { "blkIdx": "3" }, "now": 2000 }));
        let dlg_w = r_warn["effects"].as_array().unwrap().iter().find(|e| e["type"] == "dialog").unwrap();
        assert_eq!(dlg_w["open"], json!(true));
        assert_eq!(dlg_w["attrs"]["data-k"], json!("a"));
        let w_html = dlg_w["html"].as_str().unwrap();
        assert!(w_html.contains("Point de vigilance"), "warning focus mode should display vigilance context");
        assert!(!w_html.contains("focus-step-hidden"), "single warning card must be immediately legible");

        // Open Focus on application block (blk 2): statement separated + progressive steps
        let r_app = app.handle("event", &json!({ "action": "rev-focus", "data": { "blkIdx": "2" }, "now": 3000 }));
        let dlg_a = r_app["effects"].as_array().unwrap().iter().find(|e| e["type"] == "dialog").unwrap();
        assert_eq!(dlg_a["attrs"]["data-k"], json!("e"));
        let a_html = dlg_a["html"].as_str().unwrap();
        assert!(a_html.contains("focus-stmt"), "application focus must separate statement");
        assert!(a_html.contains("focus-sol"), "application focus must separate solution steps");
        assert!(a_html.contains("Étape 1 / 2"), "step progress indicator should appear");
        assert!(a_html.contains("focus-step-hidden"), "second step should start veiled");

        // Advance via ArrowRight keyboard shortcut
        let r_key = app.handle("event", &json!({ "action": "keydown", "data": { "key": "ArrowRight", "ctrl": false, "shift": false }, "now": 3500 }));
        let dlg_k = r_key["effects"].as_array().unwrap().iter().find(|e| e["type"] == "dialog").unwrap();
        assert!(dlg_k["html"].as_str().unwrap().contains("Étape 2 / 2"));

        // Toggle full view mode
        let r_tog = app.handle("event", &json!({ "action": "focus-toggle-mode", "data": {}, "now": 4000 }));
        let dlg_t = r_tog["effects"].as_array().unwrap().iter().find(|e| e["type"] == "dialog").unwrap();
        let t_html = dlg_t["html"].as_str().unwrap();
        assert!(t_html.contains("Étape par étape"), "full view should offer switching back to step-by-step");
        assert!(!t_html.contains("focus-step-hidden"), "full view must unblur all steps");
    }

    #[test]
    fn examens_unboxed_clean_rows_and_filters() {
        let mut app = guest_app();
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math?tab=examens",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/manifest.json",
            "ok": true,
            "data": { "classes": [{ "id": "2eme-bac-sc-math", "title": "2ème Bac Sc Math" }] }
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/examen/index.json",
            "ok": true,
            "data": {
                "themes": [
                    { "id": "analyse", "name": "Analyse" },
                    { "id": "arithmetique", "name": "Arithmétique" },
                    { "id": "algebre", "name": "Algèbre & Structures" }
                ],
                "themeDistribution": { "analyse": 2, "arithmetique": 1 },
                "examens": [
                    { "title": "Session Normale 2024", "type": "national", "year": 2024, "session": "normale", "exerciseCount": 4, "path": "data/2eme-bac-sc-math/examen/nat_2024_normale.json" },
                    { "title": "Session Rattrapage 2024", "type": "national", "year": 2024, "session": "rattrapage", "exerciseCount": 5, "path": "data/2eme-bac-sc-math/examen/nat_2024_rattrapage.json" }
                ]
            }
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/examen/nat_2024_normale.json",
            "ok": true,
            "data": {
                "exercises": [
                    { "id": "ex1", "number": 1, "theme": "arithmetique", "topic": "Arithmétique dans Z" },
                    { "id": "ex2", "number": 2, "theme": "analyse", "topic": "Étude de fonctions" }
                ]
            }
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/examen/nat_2024_rattrapage.json",
            "ok": true,
            "data": {
                "exercises": [
                    { "id": "ex1", "number": 1, "theme": "analyse", "topic": "Intégrales" }
                ]
            }
        }));
        let res = app.handle("fetch-result", &json!({
            "id": "data/classes/2eme-bac-sc-math.json",
            "ok": true,
            "data": { "title": "2ème Bac Sc Math", "chapters": [] }
        }));
        let html = res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(html.contains(r#"class="flt-dock""#));
        assert!(html.contains(r#"data-action="exam-filter" data-filter="year""#));
        assert!(html.contains(r#"data-action="exam-filter" data-filter="themes""#));
        assert!(html.contains(r#"data-action="exam-filter" data-filter="simulations""#));
        assert!(html.contains(r#"class="idx-yr">2024</span>"#));
        assert!(html.contains("Session rattrapage"));
        assert!(html.contains("5 ex."));
        assert!(html.contains("Session normale"));
        assert!(html.contains("4 ex."));
        assert!(!html.contains(r#"class="it""#), "Examens must not render boxed .it cards");
        assert!(!html.contains(r#"class="tg "#), "Examens must not render .tg badge boxes");
        assert!(!html.contains(r#"type="search""#), "Examens must have zero search inputs");

        // Switch to Thèmes filter -> exposes themes sub-bar & filters exercises
        let th_tab = app.handle("event", &json!({ "action": "exam-filter", "data": { "filter": "themes" }, "now": 1400 }));
        let sub_html = th_tab["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#exam-subbar").unwrap()["html"].as_str().unwrap();
        assert!(sub_html.contains(r#"data-action="exam-theme" data-theme="arithmetique""#));
        assert!(!sub_html.contains(r#"data-theme="algebre""#), "0-count theme must be omitted once exams load");

        let th_filt = app.handle("event", &json!({ "action": "exam-theme", "data": { "theme": "arithmetique" }, "now": 1500 }));
        let th_html = th_filt["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#exam-results").unwrap()["html"].as_str().unwrap();
        assert!(th_html.contains("Session normale"));
        assert!(th_html.contains("Arithmétique dans Z"));
        assert!(!th_html.contains("Session rattrapage"));
        assert!(th_html.contains("?theme=arithmetique"));

        // Switch to Simulations filter
        let sim_filt = app.handle("event", &json!({ "action": "exam-filter", "data": { "filter": "simulations" }, "now": 2000 }));
        let sim_html = sim_filt["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#exam-results").unwrap()["html"].as_str().unwrap();
        assert!(sim_html.contains("Simulation · Session normale"));
        assert!(!sim_html.contains("Session rattrapage"));
    }

    #[test]
    fn concours_school_tabs_filters_and_is_correct_grading() {
        let mut app = guest_app();
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math?tab=concours",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/manifest.json",
            "ok": true,
            "data": {
                "classes": [{ "id": "2eme-bac-sc-math", "title": "2ème Bac Sc Math" }],
                "concours": [
                    { "id": "ensa", "name": "ENSA" },
                    { "id": "ensam", "name": "ENSAM" },
                    { "id": "medecine", "name": "Médecine" }
                ]
            }
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/concours/schools.json",
            "ok": true,
            "data": {
                "schools": [
                    {
                        "id": "ensa", "name": "ENSA", "questionsPerExam": 30, "totalQuestions": 155, "timePerQuestion": 45,
                        "themes": [
                            { "id": "analyse", "name": "Analyse" },
                            { "id": "algebre", "name": "Algèbre & Géométrie" },
                            { "id": "probabilites", "name": "Probabilités" }
                        ],
                        "themeCounts": { "analyse": 72, "algebre": 54, "probabilites": 29 }
                    },
                    {
                        "id": "ensam", "name": "ENSAM", "questionsPerExam": 25, "totalQuestions": 64, "timePerQuestion": 50,
                        "themes": [
                            { "id": "analyse", "name": "Analyse" },
                            { "id": "algebre", "name": "Algèbre" }
                        ],
                        "themeCounts": { "analyse": 33, "algebre": 31 }
                    },
                    {
                        "id": "medecine", "name": "Faculté Médecine", "questionsPerExam": 20, "totalQuestions": 403, "timePerQuestion": 60,
                        "themes": [
                            { "id": "analyse", "name": "Analyse" },
                            { "id": "algebre", "name": "Algèbre" },
                            { "id": "complexes", "name": "Nombres complexes" },
                            { "id": "probabilites", "name": "Probabilités & Statistiques" }
                        ],
                        "themeCounts": { "analyse": 261, "algebre": 28, "complexes": 52, "probabilites": 45 }
                    }
                ]
            }
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/concours/ensa/manifest.json",
            "ok": true,
            "data": {
                "id": "ensa",
                "name": "ENSA",
                "questionsPerExam": 30,
                "timePerQuestion": 45,
                "annales": [
                    { "year": "2025", "path": "data/concours/ensa/ensa_2025.json", "questionsCount": 20 }
                ],
                "quizzes": [
                    { "theme": "analyse", "title": "Analyse", "path": "data/concours/ensa/quiz/ensa_analyse_quiz.json", "questionsCount": 20 },
                    { "theme": "algebre", "title": "Algèbre & Géométrie", "path": "data/concours/ensa/quiz/ensa_algebre_quiz.json", "questionsCount": 15 }
                ]
            }
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/concours/medecine/manifest.json",
            "ok": true,
            "data": {
                "id": "medecine",
                "name": "Faculté Médecine",
                "questionsPerExam": 20,
                "timePerQuestion": 60,
                "annales": [
                    { "year": "2016 · Rabat", "path": "data/concours/medecine/med_rabat_2016.json", "questionsCount": 11 },
                    { "year": "2015", "path": "data/concours/medecine/med_2015.json", "questionsCount": 0 }
                ],
                "quizzes": [
                    { "theme": "analyse", "title": "Analyse", "path": "data/concours/medecine/quiz/med_analyse_quiz.json", "questionsCount": 13 },
                    { "theme": "probabilites", "title": "Probabilités & Statistiques", "path": "data/concours/medecine/quiz/med_probabilites_quiz.json", "questionsCount": 10 }
                ]
            }
        }));
        let res = app.handle("fetch-result", &json!({
            "id": "data/classes/2eme-bac-sc-math.json",
            "ok": true,
            "data": { "title": "2ème Bac Sc Math", "chapters": [] }
        }));
        let html = res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(html.contains(r#"class="cc-school-tab" data-action="conc-school" data-school="ensa" aria-selected="true">ENSA</button>"#));
        assert!(html.contains(r#"class="cc-school-tab" data-action="conc-school" data-school="ensam" aria-selected="false">ENSAM</button>"#));
        assert!(html.contains(r#"class="cc-school-tab" data-action="conc-school" data-school="medecine" aria-selected="false">Médecine</button>"#));
        assert!(html.contains(r#"data-action="conc-kind" data-kind="simulation""#));
        assert!(html.contains("Simulation complète"));
        assert!(html.contains("30 q."));
        assert!(html.contains("Session 2025"));
        assert!(html.contains("29 q."), "Probabilités must keep its min(29, 30) count");
        assert!(html.contains("Algèbre &amp; Géométrie"));
        assert!(!html.contains(r#"class="it""#), "Concours must not render boxed .it cards");

        // Switch via segmented school button `data.school` payload to Médecine
        let med = app.handle("event", &json!({ "action": "conc-school", "data": { "school": "medecine" }, "now": 2000 }));
        let med_patch = med["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#conc-body").unwrap();
        let med_html = med_patch["html"].as_str().unwrap();
        assert!(med_html.contains("Simulation complète"));
        assert!(med_html.contains("20 q."));
        assert!(med_html.contains("Session 2016 · Rabat"));
        assert!(!med_html.contains("Session 2015"), "0-question annales must be filtered out");
        assert!(med_html.contains("Nombres complexes"));

        // Filter by kind "annales"
        let ann = app.handle("event", &json!({ "action": "conc-kind", "data": { "kind": "annales" }, "now": 2500 }));
        let ann_html = ann["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#conc-results").unwrap()["html"].as_str().unwrap();
        assert!(ann_html.contains("Session 2016 · Rabat"));
        assert!(!ann_html.contains("Simulation complète"));
        assert!(!ann_html.contains("Nombres complexes"));

        // Filter by kind "simulation"
        let sim = app.handle("event", &json!({ "action": "conc-kind", "data": { "kind": "simulation" }, "now": 3000 }));
        let sim_html = sim["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#conc-results").unwrap()["html"].as_str().unwrap();
        assert!(sim_html.contains("Simulation complète"));
        assert!(!sim_html.contains("Session 2016 · Rabat"));

        // Route::Concours parses explicit path & thematic bank routes
        let route = parse_route("#/eleve/2eme-bac-sc-math/concours/medecine?mode=simulation&path=data%2Fconcours%2Fmedecine%2Fmed_rabat_2016.json", false, None, false);
        assert_eq!(route, Route::Concours {
            class_id: "2eme-bac-sc-math".into(),
            school_id: "medecine".into(),
            mode: "simulation".into(),
            path: Some("data/concours/medecine/med_rabat_2016.json".into()),
            theme: None,
        });
        let _ = app.handle("hashchange", &json!({ "hash": "#/eleve/2eme-bac-sc-math/concours/medecine?mode=training&theme=complexes", "now": 3500 }));
        let r_ann = app.handle("fetch-result", &json!({
            "id": "data/concours/medecine/med_rabat_2016.json",
            "ok": true,
            "data": {
                "questions": [
                    { "type": "mcq", "theme": "analyse", "prompt": "Lim", "options": ["0", "1"], "correctIndex": 0 },
                    { "type": "mcq", "theme": "complexes", "prompt": "Module de $1+i$", "options": ["1", "$\\sqrt{2}$"], "correctIndex": 1 }
                ]
            }
        }));
        let q_mount = r_ann["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(q_mount.contains("Module de"), "Thematic Concours quiz must aggregate matching theme questions");
        assert!(!q_mount.contains("Lim"), "Non-matching theme questions must be excluded");

        let qdoc = json!({
            "questions": [{
                "type": "mcq",
                "prompt": "Test $1+1$",
                "options": [
                    { "id": "a", "text": "$1$", "isCorrect": false },
                    { "id": "b", "text": "$2$", "isCorrect": true }
                ]
            }]
        });
        let mut qs = QuizState::default();
        qs.init_from_doc_with_opts("2eme-bac-sc-math", "concours", &qdoc, true, "medecine", "simulation", Some("Médecine 2016"), Some(60), false);
        assert_eq!(qs.time_left, 60);
        assert_eq!(qs.title, "Médecine 2016");
        qs.selected_choice = Some(1);
        assert!(qs.evaluate_current(), "isCorrect option flag must grade accurately");
    }

    #[test]
    fn sidebar_only_on_student_dashboard() {
        let mut app = guest_app();
        let has_sb_for = |app: &mut App, hash: &str| -> bool {
            let res = app.handle("hashchange", &json!({ "hash": hash, "now": 1000 }));
            res["effects"]
                .as_array()
                .unwrap()
                .iter()
                .find(|e| e["type"] == "sync-shell")
                .unwrap()["hasSb"]
                .as_bool()
                .unwrap()
        };

        assert!(has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math"));
        assert!(has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math?tab=examens"));
        assert!(has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math?tab=concours"));
        assert!(!has_sb_for(&mut app, "#/eleve"));
        assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/cadre"));
        assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/revision/ch1/data/r.json"));
        assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/quiz/ch1/data/q.json"));
        assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/concours/ensa?mode=training"));
        assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/exercices/ch1"));
        assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/exercices/ch1?ex=data/e.json"));
        assert!(!has_sb_for(&mut app, "#/eleve/2eme-bac-sc-math/examen/data/ex.json"));
    }

    #[test]
    fn orientation_active_class_direct_and_patch_in_place() {
        let mut app = guest_app();
        let init_res = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let init_effs = init_res["effects"].as_array().unwrap();
        assert!(init_effs.iter().any(|e| e["type"] == "fetch" && e["id"] == "data/orientation/index.json"));
        assert!(init_effs.iter().any(|e| e["type"] == "fetch" && e["id"] == "data/orientation/2eme-bac-sc-math.json"));

        let _ = app.handle("event", &json!({ "action": "sb-orient", "data": {}, "now": 1100 }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/orientation/index.json",
            "ok": true,
            "data": {
                "classes": [
                    { "id": "2eme-bac-sc-math", "short": "2e Bac SM", "label": "2ème Bac Sc. Math", "file": "data/orientation/2eme-bac-sc-math.json" }
                ],
                "methodTips": [{ "title": "Fiche", "text": "Synthèse." }],
                "orientationPaths": [{ "name": "CPGE", "badge": "Excellence", "desc": "MPSI", "req": "SM" }]
            }
        }));
        let hyd = app.handle("fetch-result", &json!({
            "id": "data/orientation/2eme-bac-sc-math.json",
            "ok": true,
            "data": {
                "classId": "2eme-bac-sc-math",
                "source": "MEN BIOF — Juin 2015",
                "pdfUrl": "public/assets/aistudio/recommandations_p_dagogiques_bac_biof_ccab4a64.pdf",
                "chapters": [
                    {
                        "id": "limites",
                        "section": "Analyse",
                        "title": "Limites et continuité",
                        "pages": "p. 21-22",
                        "contents": ["Continuité en un point"],
                        "capacities": ["Utiliser le TVI"],
                        "recommendations": ["On admet le TVI."],
                        "horsProgramme": ["La notion de continuité uniforme est hors programme."]
                    },
                    {
                        "id": "arith",
                        "section": "Algèbre",
                        "title": "Arithmétique",
                        "pages": "p. 25",
                        "contents": ["Divisibilité dans Z"],
                        "capacities": ["Utiliser Bézout"],
                        "recommendations": ["Relier au PGCD."],
                        "horsProgramme": []
                    }
                ]
            }
        }));
        let modal_body = hyd["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "modal").unwrap()["body"].as_str().unwrap();
        // Direct student-focused content: both chapters visible, no class picker, no search, no HP/PDF/domain chips/counts
        assert!(modal_body.contains("Limites et continuité"));
        assert!(modal_body.contains("Arithmétique"));
        assert!(modal_body.contains("Continuité en un point"));
        assert!(modal_body.contains(">Contenus</button>"));
        assert!(modal_body.contains(">Capacités</button>"));
        assert!(modal_body.contains(">Conseils</button>"));
        assert!(!modal_body.contains("orient-class-sel"));
        assert!(!modal_body.contains("orient-search"));
        assert!(!modal_body.contains("orient-domains"));
        assert!(!modal_body.contains("Bulletin PDF"));
        assert!(!modal_body.contains("Hors programme"));
        assert!(!modal_body.contains("p. 21-22"));
        assert!(!modal_body.contains("pts</span>"));

        // Switch chapter 1 facet to Conseils -> patches #orient-ch-list-1 cleanly in place
        let rec = app.handle("event", &json!({ "action": "orient-mode", "data": { "ch": "1", "mode": "recommendations" }, "now": 1200 }));
        let rec_patch = rec["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "patch" && e["selector"] == "#orient-ch-list-1").unwrap()["html"].as_str().unwrap();
        assert!(rec_patch.contains("On admet le TVI."));
    }

    #[test]
    fn olympiads_and_problems_smart_facet_filtering_without_search_bar() {
        let mut app = guest_app();
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/1ere-bac-sc-math?tab=olympiades",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/manifest.json",
            "ok": true,
            "data": { "classes": [{ "id": "1ere-bac-sc-math", "title": "1ère Bac Sc Math" }] }
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/1ere-bac-sc-math/olympiad/manifest.json",
            "ok": true,
            "data": {
                "items": [
                    { "year": 2014, "title": "Olympiade Internationale de Mathématiques (IMO) 2014 — Sujet officiel", "badge": "International", "duration": 240, "exerciseCount": 2, "path": "data/1er-bac-sc-math/olympiad/2014.json" },
                    { "year": 2015, "title": "Olympiade Mathématique Marocaine 2015 — Épreuve nationale", "badge": "National", "duration": 180, "exerciseCount": 2, "path": "data/1er-bac-sc-math/olympiad/2015.json" },
                    { "year": 2024, "title": "Olympiade Internationale de Mathématiques (IMO) 2024 — Sujet officiel", "badge": "International", "duration": 240, "exerciseCount": 2, "path": "data/1er-bac-sc-math/olympiad/2024.json" },
                    { "year": 2025, "title": "Olympiade Mathématique Marocaine 2025 — Épreuve nationale", "badge": "National", "duration": 180, "exerciseCount": 2, "path": "data/1er-bac-sc-math/olympiad/2025.json" }
                ]
            }
        }));
        let res = app.handle("fetch-result", &json!({
            "id": "data/classes/1ere-bac-sc-math.json",
            "ok": true,
            "data": { "title": "1ère Bac Sc Math", "chapters": [] }
        }));
        let html = res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(!html.contains(r#"type="search""#), "Olympiades must have zero search inputs");
        assert!(html.contains("IMO · Internationale"), "IMO titles must be concise");
        assert!(html.contains("Olympiade Marocaine"), "Moroccan Olympiad titles must be concise");
        assert!(!html.contains("Sujet officiel"), "Verbose suffix must be stripped");
        assert!(html.find("2025").unwrap() < html.find("2014").unwrap(), "Default order must be newest first");

        // Filter to International -> dims 2015 & 2025 ticks and shows 2/4 reset
        let intl = app.handle("event", &json!({ "action": "oly-scope", "data": { "scope": "international" }, "now": 1200 }));
        let intl_html = intl["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#oly-view").unwrap()["html"].as_str().unwrap();
        assert!(intl_html.contains("2/4 · ×"));
        assert!(intl_html.contains(r#"class="flt-yr is-dim" data-action="oly-year" data-year="2025" aria-pressed="false" disabled"#));
        assert!(intl_html.contains("IMO · Internationale"));
        assert!(!intl_html.contains("Olympiade Marocaine"));

        // Click year 2024 -> narrows to 1/4
        let y24 = app.handle("event", &json!({ "action": "oly-year", "data": { "year": "2024" }, "now": 1300 }));
        let y24_html = y24["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#oly-view").unwrap()["html"].as_str().unwrap();
        assert!(y24_html.contains("1/4 · ×"));
        assert!(y24_html.contains("2024.json"));
        assert!(!y24_html.contains("2014.json"));

        // Reset -> restores all 4 and flips chronological sort
        let rst = app.handle("event", &json!({ "action": "oly-reset", "data": {}, "now": 1400 }));
        let rst_html = rst["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#oly-view").unwrap()["html"].as_str().unwrap();
        assert!(rst_html.contains("Olympiade Marocaine"));
        assert!(rst_html.contains("IMO · Internationale"));

        let flip = app.handle("event", &json!({ "action": "oly-sort", "data": {}, "now": 1500 }));
        let flip_html = flip["effects"].as_array().unwrap().iter().find(|e| e["type"] == "patch" && e["selector"] == "#oly-view").unwrap()["html"].as_str().unwrap();
        assert!(flip_html.contains("↑ Ancien"));
        let res_part = flip_html.split(r#"id="oly-results""#).nth(1).unwrap();
        assert!(res_part.find("2014.json").unwrap() < res_part.find("2025.json").unwrap());
    }

    #[test]
    fn chapter_steps_use_only_padlock_icons() {
        let mut app = guest_app();
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/manifest.json",
            "ok": true,
            "data": { "classes": [{ "id": "2eme-bac-sc-math", "title": "2e Bac SM" }] }
        }));
        let res = app.handle("fetch-result", &json!({
            "id": "data/classes/2eme-bac-sc-math.json",
            "ok": true,
            "data": {
                "title": "2e Bac SM",
                "chapters": [{
                    "id": "limites",
                    "title": "Limites et continuité",
                    "revisions": [{ "path": "data/2eme-bac-sc-math/limites/revision.json" }],
                    "quizzes": [{ "path": "data/2eme-bac-sc-math/limites/quiz.json" }],
                    "exercises": [{ "path": "data/2eme-bac-sc-math/limites/ex1.json" }]
                }]
            }
        }));
        let html = res["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        // Fiche de cours unlocked -> si u + lock-open path; Quiz & Exercices locked -> si l + lock path
        assert!(html.contains(r#"<span class="si u" aria-hidden="true">"#));
        assert!(html.contains(r#"<span class="si l" aria-hidden="true">"#));
        assert!(html.contains("M7.5 10.5V7.25a4.5 4.5 0 0 1 8.4-2.1"), "Unlocked step must use lock-open icon");
        assert!(html.contains("M8 10.5V7.25a4 4 0 0 1 8 0v3.25"), "Locked step must use lock icon");
        assert!(!html.contains("M12 6.5C10.6 5 8.5 4.2"), "Old book-open icon must not appear on steps");
        assert!(!html.contains("M3 13h2.5l2 6.5L12 4h9"), "Old square-root icon must not appear on steps");
        assert!(!html.contains("M8.5 18.5h.01"), "Old calculator icon must not appear on steps");
    }

    #[cfg(feature = "admin")]
    #[test]
    fn admin_login_and_studio_preview() {
        let mut app = guest_app();
        let init_res = app.handle("init", &json!({
            "isAdmin": true,
            "rootPrefix": "../",
            "hash": "#/dashboard",
            "prefersDark": false,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        assert!(init_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "auth-check"));

        let submit = app.handle("event", &json!({
            "action": "admin-login",
            "data": { "pass": "test-server-secret" },
            "now": 2000
        }));
        assert!(!app.store.admin_authed);
        assert!(submit["effects"].as_array().unwrap().iter().any(|e| e["type"] == "auth-submit" && e["action"] == "login"));

        let verified = app.handle("auth-result", &json!({
            "ok": true,
            "mode": "env",
            "now": 2100
        }));
        assert!(app.store.admin_authed);
        let effs = verified["effects"].as_array().unwrap();
        let mount = effs.iter().find(|e| e["type"] == "mount").unwrap();
        assert!(mount["html"].as_str().unwrap().contains("Mathix Admin"));
        assert!(effs.iter().any(|e| e["type"] == "cloud-sync-pull"));
    }

    #[cfg(feature = "admin")]
    #[test]
    fn admin_login_handles_empty_passcode_and_server_lockout() {
        let mut app = guest_app();
        app.handle("init", &json!({
            "isAdmin": true,
            "rootPrefix": "/",
            "hash": "#/dashboard",
            "prefersDark": false,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        app.handle("auth-status", &json!({
            "mode": "exclusive",
            "claimed": true,
            "authenticated": false,
            "now": 1100
        }));

        // Empty passcode rejected locally before hitting server
        let empty = app.handle("event", &json!({
            "action": "admin-login",
            "data": { "pass": "   " },
            "now": 1200
        }));
        assert!(!empty["effects"].as_array().unwrap().iter().any(|e| e["type"] == "auth-submit"));
        let empty_html = empty["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(empty_html.contains("Saisissez votre code"));

        // Lockout feedback from server disables submit button
        let locked = app.handle("auth-result", &json!({
            "ok": false,
            "error": "Accès temporairement bloqué.",
            "remainingAttempts": 0,
            "retryAfterSec": 900,
            "now": 1300
        }));
        let locked_html = locked["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(locked_html.contains("Verrouillage actif"));
    }

    #[test]
    fn dashboard_places_theme_toggle_next_to_changer() {
        let mut app = guest_app();
        app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math",
            "prefersDark": false,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let res = app.handle("fetch-result", &json!({
            "id": "data/classes/2eme-bac-sc-math.json",
            "ok": true,
            "data": { "id": "2eme-bac-sc-math", "title": "2e Bac Sc. Math", "chapters": [{ "id": "limites", "title": "Limites" }] },
            "now": 1100
        }));
        let html = res["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(html.contains(r#"class="hero-actions""#));
        assert!(html.contains("hero-theme-btn"));
        assert!(html.contains(r#"data-action="toggle-theme""#));
        assert!(!html.contains(r#"class="hero-switch""#));
        assert!(!html.contains(r#"data-action="toggle-lang""#));
        assert!(html.contains("Bonjour :"));
        assert!(html.contains("Programme :"));

        // Language & class switching happen through the Paramètres modal in session
        let os = app.handle("event", &json!({ "action": "open-settings", "data": {}, "now": 1150 }));
        let open_eff = os["effects"].as_array().unwrap().iter().find(|e| e["type"] == "open-settings").unwrap();
        assert_eq!(open_eff["currentClassId"], "2eme-bac-sc-math");
        let lang_res = app.handle("event", &json!({ "action": "set-lang", "value": "ar", "data": {}, "now": 1200 }));
        let ar_html = lang_res["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(ar_html.contains("مرحباً :"));
        assert!(ar_html.contains("البرنامج الدراسي :"));
        // Redundant set-lang to the already-active language is a clean no-op
        let noop_lang = app.handle("event", &json!({ "action": "set-lang", "value": "ar", "data": {}, "now": 1210 }));
        assert!(noop_lang["effects"].as_array().unwrap().is_empty());
        // Live theme switch from Paramètres radios updates shell immediately
        let th_res = app.handle("event", &json!({ "action": "set-theme", "value": "dark", "data": {}, "now": 1220 }));
        assert!(th_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "sync-shell" && e["theme"] == "dark"));
        let cls_res = app.handle("event", &json!({ "action": "set-class", "value": "2eme-bac-sc-ex", "data": {}, "now": 1250 }));
        assert!(cls_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "set-hash" && e["hash"] == "#/eleve/2eme-bac-sc-ex"));
    }

    #[test]
    fn config_chapter_unlock_immediately_unlocks_student_steps() {
        let mut st = Store::new();
        assert_eq!(st.unlock_state("2eme-bac-sc-math", "limites", "Limites"), (false, false));
        let _ = st.set_config_unlock_chapter("2eme-bac-sc-math", "limites");
        assert!(st.is_config_chapter_unlocked("2eme-bac-sc-math", "limites"));
        assert_eq!(st.unlock_state("2eme-bac-sc-math", "limites", "Limites"), (true, true));
    }

    #[test]
    fn quiz_hint_and_retry_wrong_only_events() {
        let mut app = guest_app();
        app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math/quiz/limites/data/2eme-bac-sc-math/limites/quiz.json",
            "prefersDark": false,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/limites/quiz.json",
            "ok": true,
            "data": {
                "title": "Limites",
                "questions": [
                    { "type": "input", "prompt": "Calculer $1/2$", "answer": "0.5", "hint": "Diviser 1 par 2" },
                    { "type": "input", "prompt": "Calculer $-3+1$", "answer": "-2" }
                ]
            },
            "now": 1100
        }));
        // Hint toggle reveals inline hint
        let hres = app.handle("event", &json!({ "action": "quiz-hint", "data": {}, "now": 1200 }));
        let hhtml = hres["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(hhtml.contains("Diviser 1 par 2"));

        // Q1 right with French decimal / fraction equivalence
        app.handle("event", &json!({ "action": "quiz-input", "data": {}, "value": "\\frac{1}{2}", "now": 1300 }));
        app.handle("event", &json!({ "action": "quiz-submit", "data": {}, "now": 1400 }));
        assert_eq!(app.quiz_state.score, 1);
        app.handle("event", &json!({ "action": "quiz-next", "data": {}, "now": 1500 }));

        // Q2 wrong with sign error -> diagnostic hint
        app.handle("event", &json!({ "action": "quiz-input", "data": {}, "value": "2", "now": 1600 }));
        let sub = app.handle("event", &json!({ "action": "quiz-submit", "data": {}, "now": 1700 }));
        let sub_html = sub["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(sub_html.contains("Attention au signe"), "missing sign diagnostic: {sub_html}");
        app.handle("event", &json!({ "action": "quiz-next", "data": {}, "now": 1800 }));
        assert!(app.quiz_state.finished);

        // Retry wrong only -> keeps only the missed question
        let retry = app.handle("event", &json!({ "action": "quiz-retry-wrong", "data": {}, "now": 1900 }));
        assert!(!app.quiz_state.finished);
        assert_eq!(app.quiz_state.questions.len(), 1);
        assert!(retry["effects"].as_array().unwrap().iter().any(|e| e["type"] == "timer" && e["active"] == true));
    }

    #[cfg(feature = "admin")]
    #[test]
    fn admin_full_audit_fetches_missing_classes_and_audits_overrides() {
        let mut app = guest_app();
        app.handle("init", &json!({
            "isAdmin": true,
            "rootPrefix": "../",
            "hash": "#/pilotage",
            "prefersDark": false,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        app.handle("auth-result", &json!({
            "ok": true,
            "mode": "claimed",
            "expiresAt": 14_401_000,
            "now": 1100
        }));
        app.handle("fetch-result", &json!({
            "id": "data/manifest.json",
            "ok": true,
            "data": { "classes": [{ "id": "tc-sc", "title": "Tronc Commun", "path": "data/classes/tc-sc.json" }] },
            "now": 1200
        }));
        // Simulate initial prefetch failure so admin-run-audit must actively retry fetching it
        app.handle("fetch-result", &json!({
            "id": "data/classes/tc-sc.json",
            "ok": false,
            "data": null,
            "now": 1220
        }));
        let _ = app.store.publish_override(
            "data/tc-sc/ordre/quiz.json",
            r#"{"title":"Bad","questions":[{"prompt":"$x + 1"}]}"#,
            "Bad",
            1250,
        );

        let run = app.handle("event", &json!({ "action": "admin-run-audit", "data": {}, "now": 1300 }));
        assert!(app.admin_state.audit_pending);
        assert!(run["effects"].as_array().unwrap().iter().any(|e| e["type"] == "fetch" && e["id"] == "data/classes/tc-sc.json"));

        let done = app.handle("fetch-result", &json!({
            "id": "data/classes/tc-sc.json",
            "ok": true,
            "data": { "id": "tc-sc", "title": "Tronc Commun", "chapters": [{ "id": "ordre", "title": "Ordre" }] },
            "now": 1400
        }));
        assert!(!app.admin_state.audit_pending);
        assert_eq!(app.admin_state.audit_reports.len(), 2);
        assert_eq!(app.admin_state.audit_reports[0]["chapters"].as_u64(), Some(1));
        assert_eq!(app.admin_state.audit_reports[1]["kind"].as_str(), Some("override"));
        assert_eq!(app.admin_state.audit_reports[1]["valid"].as_bool(), Some(false));
        assert_eq!(done["effects"].as_array().unwrap().iter().find(|e| e["type"] == "toast").is_some(), true);
    }

    #[test]
    fn direct_exercise_entry_skips_list_and_supports_switcher_keyboard() {
        let mut app = guest_app();
        app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math/exercices/limites",
            "prefersDark": false,
            "storage": {},
            "session": {},
            "now": 1000
        }));

        let man_res = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/limites/manifest.json",
            "ok": true,
            "data": {
                "title": "Limites",
                "exercises": [
                    { "id": "ex1", "path": "data/2eme-bac-sc-math/limites/exercises/ex1.json" },
                    { "id": "ex2", "path": "data/2eme-bac-sc-math/limites/exercises/ex2.json" }
                ]
            },
            "now": 1100
        }));
        let effs = man_res["effects"].as_array().unwrap();
        assert!(effs.iter().any(|e| e["type"] == "set-hash"), "must sync hash directly to ?ex=...");
        assert!(effs.iter().any(|e| e["type"] == "timer" && e["active"] == true));
        assert!(matches!(
            app.current_route,
            Route::ExerciseDetail { ref ex_path, .. } if ex_path == "data/2eme-bac-sc-math/limites/exercises/ex1.json"
        ));

        // Load ex1 and toggle quick-switcher
        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/limites/exercises/ex1.json",
            "ok": true,
            "data": { "id": "ex1", "context": "Test", "questions": [] },
            "now": 1200
        }));
        let sw = app.handle("event", &json!({ "action": "exo-switcher-toggle", "data": {}, "now": 1250 }));
        let sw_html = sw["effects"].as_array().unwrap().iter().find(|e| e["type"] == "mount").unwrap()["html"].as_str().unwrap();
        assert!(sw_html.contains("exo-switcher-pop is-open"));

        // ArrowRight moves directly to ex2 and closes switcher
        let nav = app.handle("event", &json!({ "action": "keydown", "data": { "key": "ArrowRight", "ctrl": false, "shift": false }, "now": 1300 }));
        assert!(matches!(
            app.current_route,
            Route::ExerciseDetail { ref ex_path, .. } if ex_path == "data/2eme-bac-sc-math/limites/exercises/ex2.json"
        ));
        assert!(!app.exo_state.switcher_open);
        assert!(nav["effects"].as_array().unwrap().iter().any(|e| e["type"] == "set-hash"));
    }

    #[test]
    fn print_studio_opens_updates_options_and_emits_print_document() {
        let mut app = guest_app();
        app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-math/exercices/limites?ex=data/2eme-bac-sc-math/limites/exercises/ex1.json",
            "prefersDark": false,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/limites/manifest.json",
            "ok": true,
            "data": {
                "title": "Limites et continuité",
                "exercises": [
                    { "id": "ex1", "number": 1, "path": "data/2eme-bac-sc-math/limites/exercises/ex1.json" },
                    { "id": "ex2", "number": 2, "path": "data/2eme-bac-sc-math/limites/exercises/ex2.json" }
                ]
            },
            "now": 1050
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/2eme-bac-sc-math/limites/exercises/ex1.json",
            "ok": true,
            "data": {
                "id": "ex1",
                "number": 1,
                "context": "Soit $f(x) = x^2$.",
                "questions": [
                    {
                        "id": "q1",
                        "content": "Calculer $f(2)$.",
                        "hint": "Remplacer $x$ par $2$.",
                        "correction": "$f(2) = 4$."
                    }
                ]
            },
            "now": 1100
        }));

        // Tick must NOT emit DOM patch #tm on ExerciseDetail
        let tick_res = app.handle("tick", &json!({ "now": 2100 }));
        let tick_effs = tick_res["effects"].as_array().unwrap();
        assert!(!tick_effs.iter().any(|e| e["selector"] == "#tm"));
        assert_eq!(app.exo_state.elapsed_sec, 1);

        // Open print studio
        let open_res = app.handle("event", &json!({ "action": "exo-print", "data": {}, "now": 2200 }));
        assert!(app.print_state.open);
        let open_effs = open_res["effects"].as_array().unwrap();
        let dlg_eff = open_effs.iter().find(|e| e["type"] == "dialog" && e["selector"] == "#print-dlg").unwrap();
        assert_eq!(dlg_eff["open"], true);
        let dlg_html = dlg_eff["html"].as_str().unwrap();
        assert!(dlg_html.contains("Atelier d’impression A4"));
        assert!(dlg_html.contains(r#"<span class="print-question-number">1.</span>"#));

        // Switch scope to "all" -> prefetches ex2 and refreshes dialog
        let scope_res = app.handle("event", &json!({
            "action": "print-opt",
            "data": { "opt": "scope", "val": "all" },
            "now": 2300
        }));
        let scope_effs = scope_res["effects"].as_array().unwrap();
        assert!(scope_effs.iter().any(|e| e["type"] == "fetch" && e["id"] == "data/2eme-bac-sc-math/limites/exercises/ex2.json"));

        // Switch mode to full and confirm print -> emits print-document
        let _ = app.handle("event", &json!({
            "action": "print-opt",
            "data": { "opt": "mode", "val": "full" },
            "now": 2350
        }));
        let confirm_res = app.handle("event", &json!({ "action": "print-confirm", "data": {}, "now": 2400 }));
        assert!(!app.print_state.open);
        let confirm_effs = confirm_res["effects"].as_array().unwrap();
        let print_eff = confirm_effs.iter().find(|e| e["type"] == "print-document").unwrap();
        let doc_html = print_eff["html"].as_str().unwrap();
        assert!(doc_html.contains("print-surface"));
        assert!(doc_html.contains("print-correction"));
    }

    #[test]
    fn sidebar_contextual_tips_and_modal_states_sync() {
        let mut app = guest_app();
        let init = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-ex",
            "prefersDark": false,
            "viewportWidth": 1440,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let sh = init["effects"].as_array().unwrap().iter().rev().find(|e| e["type"] == "sync-shell").unwrap();
        assert_eq!(sh["sbHomeTip"], "2e Bac Sc. Ex. · Changer de classe");
        assert_eq!(sh["sbOrientTip"], "Orientation · 2e Bac Sc. Ex.");
        assert_eq!(sh["orientOpen"], false);
        assert_eq!(sh["helpOpen"], false);

        // Open Orientation -> orientOpen=true, helpOpen=false
        let r_or = app.handle("event", &json!({ "action": "sb-orient", "data": {}, "now": 1100 }));
        let sh_or = r_or["effects"].as_array().unwrap().iter().rev().find(|e| e["type"] == "sync-shell").unwrap();
        assert_eq!(sh_or["orientOpen"], true);
        assert_eq!(sh_or["helpOpen"], false);

        // Open Help -> helpOpen=true, orientOpen=false
        let r_hp = app.handle("event", &json!({ "action": "sb-help", "data": {}, "now": 1200 }));
        let sh_hp = r_hp["effects"].as_array().unwrap().iter().rev().find(|e| e["type"] == "sync-shell").unwrap();
        assert_eq!(sh_hp["orientOpen"], false);
        assert_eq!(sh_hp["helpOpen"], true);

        // Modal dismissed via Escape/backdrop (modal-closed) -> clears both
        let r_cl = app.handle("event", &json!({ "action": "modal-closed", "data": {}, "now": 1300 }));
        let sh_cl = r_cl["effects"].as_array().unwrap().iter().rev().find(|e| e["type"] == "sync-shell").unwrap();
        assert_eq!(sh_cl["orientOpen"], false);
        assert_eq!(sh_cl["helpOpen"], false);
    }

    #[test]
    fn sidebar_collapse_button_and_resize_stay_in_sync() {
        let mut app = guest_app();
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": "#/eleve/2eme-bac-sc-ex",
            "prefersDark": false,
            "viewportWidth": 1440,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        // Sidebar is collapsed by default
        assert!(app.is_sb_collapsed());

        // Resize while unpinned keeps collapsed default
        let r_tab = app.handle("resize", &json!({ "viewportWidth": 960 }));
        assert!(app.is_sb_collapsed());
        assert!(r_tab["effects"].as_array().unwrap().is_empty());

        // Explicit click on #sb-toggle expands and updates icon + labels
        let exp = app.handle("event", &json!({ "action": "sb-toggle", "data": {}, "now": 1100 }));
        assert!(!app.is_sb_collapsed());
        let sh_exp = exp["effects"].as_array().unwrap().iter().find(|e| e["type"] == "sync-shell").unwrap();
        assert_eq!(sh_exp["sbCollapsed"], false);
        assert_eq!(sh_exp["sbToggleLabel"], "Replier la barre latérale");
        assert_eq!(sh_exp["sbToggleTip"], "Replier (Ctrl+B)");
        assert!(sh_exp["sbToggleIcon"].as_str().unwrap().contains("<svg"));

        // Resize while pinned expanded must NOT override user preference
        let r_pinned = app.handle("resize", &json!({ "viewportWidth": 960 }));
        assert!(!app.is_sb_collapsed());
        assert!(r_pinned["effects"].as_array().unwrap().is_empty());

        // Second click collapses in 1 click
        let col = app.handle("event", &json!({ "action": "sb-toggle", "data": {}, "now": 1200 }));
        assert!(app.is_sb_collapsed());
        let sh_col = col["effects"].as_array().unwrap().iter().find(|e| e["type"] == "sync-shell").unwrap();
        assert_eq!(sh_col["sbCollapsed"], true);
        assert_eq!(sh_col["sbToggleLabel"], "Déplier la barre latérale");
        assert_eq!(sh_col["sbToggleTip"], "Déplier (Ctrl+B)");
        assert_ne!(sh_col["sbToggleIcon"], sh_exp["sbToggleIcon"]);
    }

    #[cfg(feature = "admin")]
    #[test]
    fn admin_sidebar_toggle_updates_aria_and_icon_for_click_and_ctrl_b() {
        let mut app = App::new();
        app.is_admin = true;
        app.admin_state.auth_mode = "ready".into();

        // The admin sidebar starts collapsed; clicking expands it.
        assert!(app.admin_state.collapsed);
        let r1 = app.handle("event", &json!({ "action": "admin-toggle-sb", "data": {}, "now": 1000 }));
        assert!(!app.admin_state.collapsed);
        let e1 = r1["effects"].as_array().unwrap();
        assert!(e1.iter().any(|e| e["type"] == "set-class" && e["selector"] == "#adm-shell" && e["on"] == false));
        assert!(e1.iter().any(|e| e["type"] == "set-attr" && e["selector"] == "#adm-sb-toggle" && e["attr"] == "aria-expanded" && e["value"] == "true"));
        assert!(e1.iter().any(|e| e["type"] == "set-attr" && e["selector"] == "#adm-sb-toggle" && e["attr"] == "aria-label" && e["value"] == "Replier la barre latérale"));
        assert!(e1.iter().any(|e| e["type"] == "patch" && e["selector"] == "#adm-sb-toggle"));
        // Must NOT re-mount whole #app DOM
        assert!(!e1.iter().any(|e| e["type"] == "mount"));

        // Ctrl+B collapses again with updated ARIA & icon.
        let r2 = app.handle("event", &json!({ "action": "keydown", "data": { "key": "b", "ctrl": true, "shift": false }, "now": 1100 }));
        assert!(app.admin_state.collapsed);
        let e2 = r2["effects"].as_array().unwrap();
        assert!(e2.iter().any(|e| e["type"] == "set-class" && e["selector"] == "#adm-shell" && e["on"] == true));
        assert!(e2.iter().any(|e| e["type"] == "set-attr" && e["selector"] == "#adm-sb-toggle" && e["attr"] == "aria-expanded" && e["value"] == "false"));
        assert!(e2.iter().any(|e| e["type"] == "set-attr" && e["selector"] == "#adm-sb-toggle" && e["attr"] == "aria-label" && e["value"] == "Déplier la barre latérale"));
        assert!(e2.iter().any(|e| e["type"] == "patch" && e["selector"] == "#adm-sb-toggle"));
    }

    #[test]
    fn revision_brain_tracks_blanks_blocks_scroll_and_resists_gaming() {
        let mut app = guest_app();
        let sheet_path = "data/2eme-bac-sc-ex/calcul-integral/revisions/fiche.json";
        let doc = json!({
            "header": { "title": "Calcul intégral" },
            "sections": [
                {
                    "title": "Primitives",
                    "blocks": [
                        { "type": "definition", "title": "Primitive", "content": "$F'(x) = \\blank{f(x)}$ et $\\blank{F+C}$." },
                        { "type": "application", "difficulty": 2, "content": "\\qst{Calculer $\\int_0^1 x\\,dx$.} On a $\\blank{\\frac{1}{2}}$ et $\\blank{1}$." }
                    ]
                },
                {
                    "title": "Propriétés",
                    "blocks": [
                        { "type": "theorem", "title": "Linéarité", "content": "$\\int (af+bg) = a\\blank{\\int f} + b\\blank{\\int g}$." }
                    ]
                }
            ]
        });
        let sh = json_engine::pedagogy::sheet_hash(sheet_path);

        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": format!("#/eleve/2eme-bac-sc-ex/revision/calcul-integral/{sheet_path}"),
            "prefersDark": false,
            "viewportWidth": 1440,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": sheet_path,
            "ok": true,
            "data": doc,
            "now": 1050
        }));

        // 1. Initial opening gives 3% (not 15%)
        assert_eq!(app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path)), 3);

        // 2. Whipping scroll to 100% without opening blocks or blanks is strongly capped
        let _ = app.handle("scroll", &json!({ "ratio": 1.0, "sections": [0, 1], "now": 1500 }));
        let after_scroll = app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path));
        assert!(after_scroll <= 25, "scroll alone gave too much: {after_scroll}");

        // 3. Bulk "Révéler les blancs" does NOT cheat the progression score
        let _ = app.handle("event", &json!({ "action": "rev-toggle-blanks", "data": {}, "now": 2000 }));
        assert_eq!(
            app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path)),
            after_scroll,
            "bulk reveal must not cheat progress"
        );
        // Turn bulk reveal off
        let _ = app.handle("event", &json!({ "action": "rev-toggle-blanks", "data": {}, "now": 2100 }));

        // 4. Opening a Socratic block & Focus mode increases progress
        let _ = app.handle("event", &json!({ "action": "rev-toggle-block", "data": { "blkIdx": "1" }, "now": 3000 }));
        let _ = app.handle("event", &json!({ "action": "rev-focus", "data": { "blkIdx": "2" }, "now": 4000 }));
        let after_blocks = app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path));
        assert!(after_blocks > after_scroll && after_blocks <= 36, "blocks alone should stay <= 36 with 0 blanks: {after_blocks}");

        // 5. Deliberately revealing fill-in-the-blanks visibly drives progress up
        let b1 = format!("b:{sh}:1:0");
        let b2 = format!("b:{sh}:1:1");
        let b3 = format!("b:{sh}:2:0");
        let b4 = format!("b:{sh}:2:1");
        let b5 = format!("b:{sh}:3:0");
        let b6 = format!("b:{sh}:3:1");

        let r_b1 = app.handle("event", &json!({ "action": "toggle-blank", "data": { "bid": b1, "revealed": "true" }, "now": 5500 }));
        let pct_b1 = app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path));
        assert!(pct_b1 > after_blocks, "revealing first blank must increase progress ({pct_b1} vs {after_blocks})");
        assert!(r_b1["effects"].as_array().unwrap().iter().any(|e| e["type"] == "patch" && e["selector"] == "#les-pct"));

        // Hiding a blank to self-test never regresses progress
        let _ = app.handle("event", &json!({ "action": "toggle-blank", "data": { "bid": b1, "revealed": "false" }, "now": 6500 }));
        assert_eq!(app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path)), pct_b1);

        // Working all remaining blanks + block 3 reaches 100% organically
        for (i, bid) in [b2, b3, b4, b5, b6].iter().enumerate() {
            let _ = app.handle("event", &json!({
                "action": "toggle-blank",
                "data": { "bid": bid.as_str(), "revealed": "true" },
                "now": 8000 + (i as u64) * 1200
            }));
        }
        // Active dwell ticks (10 seconds while visible)
        for t in 0..10 {
            let _ = app.handle("tick", &json!({ "visible": true, "now": 16000 + t * 1000 }));
        }
        let final_pct = app.store.revision_pct("2eme-bac-sc-ex", "calcul-integral", Some(sheet_path));
        assert_eq!(final_pct, 100, "full active recall + reading should reach 100% organically");
        let (bw, bt) = app.store.chapter_blank_stats("2eme-bac-sc-ex", "calcul-integral");
        assert_eq!((bw, bt), (6, 6));
    }

    #[test]
    fn revision_does_not_remount_on_cloud_sync_auth_storage_or_unrelated_fetch() {
        let mut app = guest_app();
        let sheet_path = "data/2eme-bac-sc-ex/calcul-integral/revisions/fiche.json";
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": format!("#/eleve/2eme-bac-sc-ex/revision/calcul-integral/{sheet_path}"),
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let sheet_doc = json!({
            "title": "Fiche Calcul intégral",
            "sections": [
                {
                    "title": "Intégrale",
                    "blocks": [
                        { "type": "definition", "title": "Déf", "question": "Quelle définition ?", "content": "Contenu $\\fill{F(b)-F(a)}$" }
                    ]
                }
            ]
        });
        let _ = app.handle("fetch-result", &json!({
            "id": sheet_path,
            "ok": true,
            "data": sheet_doc,
            "now": 1100
        }));
        // User opens a question block
        let _ = app.handle("event", &json!({ "action": "rev-toggle-block", "data": { "blkIdx": "1" }, "now": 2000 }));

        // 1. Cloud sync echoes back revision progress (or merges remote progress) -> MUST NOT remount #app
        let cloud_res = app.handle("cloud-sync-apply", &json!({
            "student": {
                "progress-revision": {
                    "2eme-bac-sc-ex::calcul-integral": {
                        "sheets": { (sheet_path): 40 },
                        "lastActiveAt": 3000
                    }
                }
            },
            "manual": false,
            "now": 4800
        }));
        assert!(
            !cloud_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "mount"),
            "cloud-sync-apply must never remount an open revision sheet and collapse <details>"
        );

        // 2. Async Firebase auth resolution -> MUST NOT remount #app
        let auth_res = app.handle("student-auth-state", &json!({ "user": null, "now": 5000 }));
        assert!(
            !auth_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "mount"),
            "student-auth-state must never remount an open revision sheet"
        );

        // 3. Cross-tab storage-sync -> MUST NOT remount #app
        let st_res = app.handle("storage-sync", &json!({
            "key": "mathplus:progress:revision",
            "value": "{}",
            "now": 5500
        }));
        assert!(
            !st_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "mount"),
            "storage-sync must never remount an open revision sheet"
        );

        // 4. Unrelated background fetch finishing -> MUST NOT remount #app
        let fetch_res = app.handle("fetch-result", &json!({
            "id": "data/manifest.json",
            "ok": true,
            "data": { "classes": [] },
            "now": 6000
        }));
        assert!(
            !fetch_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "mount"),
            "unrelated background fetch must never remount an already loaded revision sheet"
        );
    }

    #[test]
    fn published_overrides_refresh_open_revision_quiz_and_exercise_live() {
        // 1. Open Revision sheet updates live when override arrives via cloud-sync-apply
        let mut app = guest_app();
        let rev_path = "data/2eme-bac-sc-math/fonctions-logarithmes/revisions/fiche.json";
        let _ = app.handle("init", &json!({
            "isAdmin": false,
            "rootPrefix": "",
            "hash": format!("#/eleve/2eme-bac-sc-math/revision/fonctions-logarithmes/{rev_path}"),
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": rev_path,
            "ok": true,
            "data": { "header": { "title": "Ancien cours" }, "sections": [{ "title": "S1", "blocks": [{ "type": "text", "content": "Ancien texte" }] }] },
            "now": 1100
        }));
        let ov_rev = json!({
            "header": { "title": "Nouveau cours Studio" },
            "sections": [{ "title": "S1", "blocks": [{ "type": "text", "content": "Texte modifié par admin" }] }]
        }).to_string();
        let sync_rev = app.handle("cloud-sync-apply", &json!({
            "overrides": {
                (rev_path): { "json": ov_rev, "title": "Nouveau cours Studio", "publishedAt": 2000 }
            },
            "now": 2000
        }));
        let rev_html = sync_rev["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount")
            .expect("revision must remount when published override changes")["html"].as_str().unwrap();
        assert!(rev_html.contains("Nouveau cours Studio"));
        assert!(rev_html.contains("Texte modifié par admin"));

        // 2. Open Quiz reloads questions live when override arrives via storage-sync (BroadcastChannel)
        let q_path = "data/2eme-bac-sc-math/fonctions-logarithmes/quiz/q.json";
        let _ = app.handle("hashchange", &json!({
            "hash": format!("#/eleve/2eme-bac-sc-math/quiz/fonctions-logarithmes/{q_path}"),
            "now": 2100
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": q_path,
            "ok": true,
            "data": { "title": "Ancien Quiz", "questions": [{ "id": "q1", "type": "boolean", "prompt": "Ancien énoncé", "isTrue": true }] },
            "now": 2200
        }));
        let ov_map = json!({
            (q_path): {
                "json": json!({ "title": "Quiz Studio Live", "questions": [{ "id": "q1", "type": "boolean", "prompt": "Nouvel énoncé Studio", "isTrue": false }] }).to_string(),
                "title": "Quiz Studio Live",
                "publishedAt": 2300
            }
        }).to_string();
        let sync_qz = app.handle("storage-sync", &json!({
            "key": "mathplus:overrides",
            "value": ov_map,
            "now": 2300
        }));
        let qz_html = sync_qz["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount")
            .expect("quiz must reload and remount when published override changes")["html"].as_str().unwrap();
        assert!(qz_html.contains("Nouvel énoncé Studio"));

        // 3. Open Exercise updates live when override arrives via cloud-sync-apply
        let ex_path = "data/2eme-bac-sc-math/fonctions-logarithmes/exercises/ex_01.json";
        let _ = app.handle("hashchange", &json!({
            "hash": format!("#/eleve/2eme-bac-sc-math/exercices/fonctions-logarithmes?ex={}", crate::html::url_encode(ex_path)),
            "now": 2400
        }));
        let _ = app.handle("fetch-result", &json!({
            "id": ex_path,
            "ok": true,
            "data": { "id": "ex-1", "topic": "Ancien Exo", "questions": [{ "id": "q1", "subQuestions": [{ "id": "a", "content": "Vieille sous-question" }] }] },
            "now": 2500
        }));
        let sync_ex = app.handle("cloud-sync-apply", &json!({
            "overrides": {
                (ex_path): {
                    "json": json!({ "id": "ex-1", "topic": "Exo Studio Live", "questions": [{ "id": "q1", "subQuestions": [{ "id": "a", "content": "Sous-question modifiée Studio" }] }] }).to_string(),
                    "title": "Exo Studio Live",
                    "publishedAt": 2600
                }
            },
            "now": 2600
        }));
        let ex_html = sync_ex["effects"].as_array().unwrap().iter()
            .find(|e| e["type"] == "mount")
            .expect("exercise must remount when published override changes")["html"].as_str().unwrap();
        assert!(ex_html.contains("Sous-question modifiée Studio"));
    }

    #[cfg(feature = "admin")]
    #[test]
    fn admin_studio_editing_portfolio_pilotage_and_notifications_work_end_to_end() {
        let mut app = App::new();
        app.classes = vec![json!({ "id": "2eme-bac-sc-math", "title": "2e Bac SM" })];
        let _ = app.handle("init", &json!({
            "isAdmin": true,
            "rootPrefix": "/",
            "hash": "#/users",
            "prefersDark": false,
            "viewportWidth": 1280,
            "storage": {},
            "session": {},
            "now": 1000
        }));
        let _ = app.handle("auth-result", &json!({ "ok": true, "mode": "exclusive", "now": 1100 }));
        let _ = app.handle("fetch-result", &json!({
            "id": "data/classes/2eme-bac-sc-math.json",
            "ok": true,
            "data": {
                "id": "2eme-bac-sc-math",
                "chapters": [{ "id": "suites", "title": "Suites numériques", "revisions": [{ "path": "data/2eme-bac-sc-math/suites/rev.json", "title": "Cours" }] }]
            },
            "now": 1150
        }));

        // 1. Studio editing: preserve array on cela_permet_de, edit quiz option & exercise subQuestion, publish pushes immediately
        app.studio_state.open_doc("data/2eme-bac-sc-math/suites/rev.json", json!({
            "header": { "title": "Suites" },
            "sections": [{ "title": "S1", "blocks": [{ "type": "cela_permet_de", "content": ["A", "B"] }] }]
        }));
        let _ = app.handle("event", &json!({
            "action": "studio-rev-blk-content",
            "data": { "si": "0", "bi": "0" },
            "value": "Item 1\nItem 2\nItem 3",
            "now": 1200
        }));
        assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0]["content"], json!(["Item 1", "Item 2", "Item 3"]));

        app.studio_state.open_doc("data/2eme-bac-sc-math/suites/quiz.json", json!({
            "title": "Quiz Suites",
            "questions": [{ "id": "q1", "type": "mcq", "question": "Old", "options": [{ "id": "a", "text": "X", "isCorrect": true }, { "id": "b", "text": "Y", "isCorrect": false }] }]
        }));
        let _ = app.handle("event", &json!({ "action": "studio-quiz-prompt", "data": { "qi": "0" }, "value": "New Prompt", "now": 1210 }));
        let _ = app.handle("event", &json!({ "action": "studio-quiz-opt-text", "data": { "qi": "0", "oi": "1" }, "value": "Z", "now": 1220 }));
        let _ = app.handle("event", &json!({ "action": "studio-quiz-opt-correct", "data": { "qi": "0", "oi": "1" }, "now": 1230 }));
        let q0 = &app.studio_state.draft_doc.as_ref().unwrap()["questions"][0];
        assert_eq!(q0["prompt"], "New Prompt");
        assert!(q0.get("question").is_none());
        assert_eq!(q0["options"][1]["text"], "Z");
        assert_eq!(q0["options"][1]["isCorrect"], true);
        assert_eq!(q0["options"][0]["isCorrect"], false);

        app.studio_state.open_doc("data/2eme-bac-sc-math/suites/ex_01.json", json!({
            "id": "ex-1",
            "topic": "Suites",
            "questions": [{ "id": "q1", "content": "Q1", "subQuestions": [{ "id": "a", "content": "Old SQ" }] }]
        }));
        let _ = app.handle("event", &json!({ "action": "studio-exo-sq-content", "data": { "qi": "0", "sqi": "0" }, "value": "Updated SQ", "now": 1240 }));
        assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["questions"][0]["subQuestions"][0]["content"], "Updated SQ");

        let pub_res = app.handle("event", &json!({ "action": "studio-publish", "data": {}, "now": 1250 }));
        assert!(pub_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "cloud-push-now"));
        assert!(app.store.get_override("data/2eme-bac-sc-math/suites/ex_01.json").is_some());

        // 2. Portfolio modal open -> detail result -> switch tabs -> copy report
        let pf_open = app.handle("event", &json!({
            "action": "admin-open-portfolio",
            "data": { "student": "st-42", "class": "2eme-bac-sc-math" },
            "now": 1300
        }));
        assert!(pf_open["effects"].as_array().unwrap().iter().any(|e| e["type"] == "admin-fetch-student-detail" && e["studentId"] == "st-42"));
        let pf_res = app.handle("admin-student-detail-result", &json!({
            "studentId": "st-42",
            "ok": true,
            "found": true,
            "record": {
                "uid": "st-42",
                "displayName": "Adam El Mansouri",
                "profile": { "firstName": "Adam", "lastName": "El Mansouri", "classId": "2eme-bac-sc-math" },
                "progress-revision": { "2eme-bac-sc-math::suites": { "sheets": { "data/2eme-bac-sc-math/suites/rev.json": 85 } } },
                "progress-quiz": { "2eme-bac-sc-math::suites": { "history": [{ "at": 1200, "score": 9, "total": 10, "pct": 90, "durationSec": 180 }] } },
                "progress-exercises": {},
                "progress-core": { "masteredSkills": { "2eme-bac-sc-math": ["sk1"] } }
            },
            "now": 1350
        }));
        let pf_modal = pf_res["effects"].as_array().unwrap().iter().find(|e| e["type"] == "modal").unwrap();
        assert_eq!(pf_modal["portfolio"], true);
        assert!(pf_modal["body"].as_str().unwrap().contains("Suites numériques"));

        let pf_diag = app.handle("event", &json!({ "action": "admin-pf-tab", "data": { "tab": "diagnostic" }, "now": 1360 }));
        assert!(pf_diag["effects"].as_array().unwrap().iter().find(|e| e["type"] == "modal").unwrap()["body"].as_str().unwrap().contains("Comparaison avec la classe"));

        let pf_copy = app.handle("event", &json!({ "action": "admin-pf-copy-report", "data": {}, "now": 1370 }));
        assert!(pf_copy["effects"].as_array().unwrap().iter().any(|e| e["type"] == "copy-text" && e["text"].as_str().unwrap().contains("Adam El Mansouri")));

        // 3. Notifications send + history persistence
        let n_res = app.handle("event", &json!({
            "action": "admin-send-notif",
            "data": { "title": "Devoir", "body": "Préparez les suites", "classId": "2eme-bac-sc-math", "priority": "high" },
            "now": 1400
        }));
        assert!(n_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "cloud-push-now"));
        assert_eq!(app.store.announcement_history().len(), 1);
    }

    #[cfg(feature = "admin")]
    #[test]
    fn studio_revision_crud_media_editor_format_and_batch_import() {
        let mut app = App::new();
        app.is_admin = true;
        app.root_prefix = "../".into();
        app.admin_state.auth_mode = "ready".into();
        app.studio_state.class_id = "2eme-bac-sc-math".into();
        app.current_route = Route::Admin { tab: "studio".into(), query: BTreeMap::new() };
        app.data_cache.insert(
            "data/2eme-bac-sc-math/manifest.json".into(),
            json!({
                "classId": "2eme-bac-sc-math",
                "chapters": [
                    {
                        "id": "suites",
                        "title": "Suites numériques",
                        "revisionPath": "data/2eme-bac-sc-math/suites/rev.json",
                        "quizPath": "data/2eme-bac-sc-math/suites/quiz.json"
                    }
                ]
            }),
        );
        app.data_cache.insert(
            "data/2eme-bac-sc-math/suites/manifest.json".into(),
            json!({ "exercises": [] }),
        );

        // 1. Open Revision, add a block, move it up, undo, redo
        app.studio_state.open_doc("data/2eme-bac-sc-math/suites/rev.json", json!({
            "title": "Révision Suites",
            "sections": [{
                "title": "Définitions",
                "blocks": [
                    { "type": "definition", "title": "Suite", "content": "Une suite réelle." }
                ]
            }]
        }));
        app.studio_state.add_block_type = "theorem".into();
        let _ = app.handle("event", &json!({ "action": "studio-rev-blk-add", "data": { "si": "0" }, "now": 2000 }));
        assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"].as_array().unwrap().len(), 2);
        assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][1]["type"], "theorem");

        let _ = app.handle("event", &json!({ "action": "studio-rev-blk-move", "data": { "si": "0", "bi": "1", "dir": "-1" }, "now": 2010 }));
        assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0]["type"], "theorem");

        // Undo brings definition back to index 0
        let _ = app.handle("event", &json!({ "action": "studio-undo", "data": {}, "now": 2020 }));
        assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0]["type"], "definition");
        // Redo restores move
        let _ = app.handle("event", &json!({ "action": "studio-redo", "data": {}, "now": 2030 }));
        assert_eq!(app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0]["type"], "theorem");

        // 2. Contextual block Media Editor: open -> upload cloud image -> edit caption -> save -> live preview renders /api/media
        let open_m = app.handle("event", &json!({ "action": "studio-open-media-editor", "data": { "kind": "rev-block", "si": "0", "bi": "0" }, "now": 2040 }));
        assert!(open_m["effects"].as_array().unwrap().iter().any(|e| e["type"] == "modal" && e["open"] == true));

        let up_res = app.handle("media-uploaded", &json!({
            "ok": true,
            "target": { "mode": "block-editor" },
            "items": [{ "url": "/api/media?id=deadbeef-courbe.png", "name": "courbe.png", "width": 640, "height": 420 }],
            "now": 2050
        }));
        assert_eq!(app.studio_state.media_draft.len(), 1);
        assert!(up_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "modal" && e["body"].as_str().unwrap().contains("/api/media?id=deadbeef-courbe.png")));

        let _ = app.handle("event", &json!({ "action": "studio-blk-media-field", "data": { "mi": "0", "f": "caption" }, "value": "Courbe représentative", "now": 2060 }));
        let save_m = app.handle("event", &json!({ "action": "studio-blk-media-save", "data": {}, "now": 2070 }));
        let saved_blk = &app.studio_state.draft_doc.as_ref().unwrap()["sections"][0]["blocks"][0];
        assert_eq!(saved_blk["media"]["src"], "/api/media?id=deadbeef-courbe.png");
        assert_eq!(saved_blk["media"]["caption"], "Courbe représentative");
        // Live preview must render the attached image with /api/media src and caption
        let pv_html = save_m["effects"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e.get("html").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n");
        assert!(pv_html.contains("/api/media?id=deadbeef-courbe.png"));
        assert!(pv_html.contains("Courbe représentative"));

        // 3. Fixed studio-format uses `formatted` key without blanking raw_json
        let _ = app.handle("event", &json!({ "action": "studio-json-input", "data": {}, "value": r#"{"title":"Test","sections":[]}"#, "now": 2075 }));
        let _ = app.handle("event", &json!({ "action": "studio-format", "data": {}, "now": 2080 }));
        assert!(app.studio_state.raw_json.contains("\n"));
        assert!(app.studio_state.raw_json.contains("\"title\": \"Test\""));

        // 4. Chapter Resource Manager + Batch JSON Import (paste array with 1 exercise + 1 quiz)
        let _ = app.handle("event", &json!({ "action": "studio-open-res-manager", "data": { "ch": "suites" }, "now": 2090 }));
        let batch_json = serde_json::to_string(&json!([
            {
                "topic": "Limites de suites",
                "difficulty": "Moyen",
                "questions": [{ "id": "q1", "content": "Calculer $\\lim u_n$." }]
            },
            {
                "title": "Quiz Limites",
                "questions": [{
                    "id": "q1",
                    "type": "boolean",
                    "prompt": "Toute suite croissante est bornée.",
                    "isTrue": false
                }]
            }
        ])).unwrap();
        let _ = app.handle("event", &json!({ "action": "studio-import-paste-input", "data": {}, "value": batch_json, "now": 2100 }));
        let _ = app.handle("event", &json!({ "action": "studio-import-analyze", "data": {}, "now": 2110 }));
        assert_eq!(app.studio_state.import_entries.len(), 2);
        assert_eq!(app.studio_state.import_entries[0]["kind"], "exercise");
        assert_eq!(app.studio_state.import_entries[1]["kind"], "quiz");

        let commit_res = app.handle("event", &json!({ "action": "studio-import-commit", "data": {}, "now": 2120 }));
        assert!(commit_res["effects"].as_array().unwrap().iter().any(|e| e["type"] == "cloud-push-now"));
        // Exercise manifest now has 1 imported exercise, and chapter manifest now has quizCount = 1
        let ex_man = app.get_doc("data/2eme-bac-sc-math/suites/manifest.json").unwrap();
        assert_eq!(ex_man["exercises"].as_array().unwrap().len(), 1);
    }

    #[cfg(feature = "admin")]
    #[test]
    fn frontend_ui_never_exposes_rust_or_webassembly_mentions() {
        let mut app = App::new();
        app.is_admin = true;
        app.root_prefix = "../".into();
        app.admin_state.auth_mode = "ready".into();
        app.studio_state.class_id = "2eme-bac-sc-math".into();
        app.data_cache.insert(
            "data/2eme-bac-sc-math/manifest.json".into(),
            json!({
                "classId": "2eme-bac-sc-math",
                "chapters": [{ "id": "suites", "title": "Suites", "revisionPath": "data/2eme-bac-sc-math/suites/rev.json" }]
            }),
        );
        app.studio_state.open_doc("data/2eme-bac-sc-math/suites/rev.json", json!({
            "title": "Révision Suites",
            "sections": [{ "title": "Intro", "blocks": [{ "type": "text", "content": "Cours." }] }]
        }));

        for tab in ["dashboard", "contenu", "studio", "pilotage", "users", "notifications", "journal"] {
            app.current_route = Route::Admin { tab: tab.into(), query: BTreeMap::new() };
            let mut effs = Vec::new();
            app.render_current_route(&mut effs, "none");
            let combined: String = effs
                .iter()
                .filter_map(|e| e.get("html").and_then(Value::as_str))
                .collect::<Vec<_>>()
                .join("\n")
                .to_lowercase();
            assert!(!combined.contains("rust"), "tab {tab} exposed 'rust' in rendered HTML");
            assert!(!combined.contains("wasm"), "tab {tab} exposed 'wasm' in rendered HTML");
            assert!(!combined.contains("webassembly"), "tab {tab} exposed 'webassembly' in rendered HTML");
        }
    }
}

