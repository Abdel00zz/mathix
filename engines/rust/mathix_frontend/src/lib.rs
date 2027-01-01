//! Mathix Frontend — Moteur SPA WebAssembly & natif (Parcours Élève & Console Admin isolée).
//!
//! Compile en deux binaires WASM strictement isolés :
//! - Features par défaut → `engines/mathix_app.wasm` (SPA Élève, zéro code admin)
//! - `--features admin` → `engines/mathix_admin.wasm` (Console Admin + Studio éditorial)

mod account;
mod adresse;
pub mod actions;
#[cfg(feature = "admin")]
mod admin_ops;
pub mod html;
pub mod lexicon;
pub mod math_html;
pub mod models;
pub mod orientation;
pub mod router;
pub mod store;
mod nudge_host;
mod student;
#[cfg(feature = "admin")]
mod studio_ops;
mod sync;
pub mod views;
#[cfg(test)]
mod app_tests;
#[cfg(test)]
mod bench_tests;

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use maud::html;
use serde_json::{json, Value};

use crate::actions::Action;
use crate::adresse::Destination;
use crate::html::{format_class_short, loader_page, Lieu};
use crate::orientation::{orientation_class_path, ORIENTATION_INDEX_PATH};
use crate::router::{classify_transition, parse_route, Route};
use crate::store::{storage_effect, Store, KEY_PRINT, KEY_PROFILE, storage_str_effect, KEY_ACCOUNT, KEY_GOOGLE_USER, KEY_OWNER};
use crate::views::dashboard::{render_cadre_view, render_dashboard, DashboardData, DashboardState};
use crate::views::exercise::{
    pick_smart_exercise_path, render_exam_detail, render_exercise_detail, render_exercise_list,
    ExerciseState,
};
use crate::views::modals::OrientationModalState;
use crate::views::print_state::PrintStudioState;
use crate::views::animation::render_animation;
use crate::views::quiz::{render_quiz_view, QuizState};
use crate::views::revision::{render_revision_view, RevisionState};
use crate::views::login::{needs_login_screen, render_login_screen};
use crate::views::role::render_role_picker;

#[cfg(feature = "admin")]
use crate::views::admin::{
    render_admin_content, render_admin_dashboard, render_admin_journal, render_admin_login,
    render_admin_pilotage, render_admin_shell, AdminState,
};
#[cfg(feature = "admin")]
use crate::views::studio::{render_studio, StudioState};

#[cfg(target_arch = "wasm32")]
pub use wasm_abi::{alloc, dealloc, out_free, out_len, out_ptr};

#[cfg(target_arch = "wasm32")]
#[unsafe(no_mangle)]
/// # Safety
/// `ptr`/`len` décrivent le tampon d'entrée écrit par l'hôte après `alloc(len)`.
pub unsafe extern "C" fn process(ptr: *const u8, len: u32) {
    // SAFETY: contrat de l'ABI hôte (voir wasm_abi::input_bytes).
    let input = std::str::from_utf8(unsafe { wasm_abi::input_bytes(ptr, len) }).unwrap_or("");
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
    /// Décalage horaire du navigateur (minutes à l'est d'UTC) : jours et heures d'étude locaux.
    pub tz_offset_min: i64,
    pub current_hash: String,
    /// Adresse reçue pour la page ouverte (voir `adresse.rs`).
    pub(crate) adresse: String,
    pub(crate) adresse_approchee: bool,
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
    pub login: account::LoginState,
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
            tz_offset_min: 60,
            current_hash: String::new(),
            adresse: String::new(),
            adresse_approchee: false,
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
            login: account::LoginState::default(),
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
            self.store.clock_ms = n;
        }
        let mut reponse = match op {
            "macros" => json!({ "ok": true, "macros": math_html::katex_macros_json() }),
            "init" => self.op_init(req),
            "hashchange" => self.op_hashchange(req),
            "fetch-result" => self.op_fetch_result(req),
            "event" => self.op_event(req),
            "tick" => self.op_tick(req),
            "scroll" => self.op_scroll(req),
            "storage-sync" => self.op_storage_sync(req),
            "cloud-sync-apply" => self.op_cloud_sync_apply(req),
            "account-result" => self.op_account_result(req),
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
            "nudge-plan" => self.op_nudge_plan(req),
            "view-state" => json!({ "ok": true, "view": &self.dash_state, "effects": [] }),
            "media-change" => {
                self.prefers_dark = req["prefersDark"].as_bool().unwrap_or(self.prefers_dark);
                let mut effs = Vec::new();
                self.push_shell_sync(&mut effs);
                json!({ "ok": true, "effects": effs })
            }
            _ => json!({ "ok": false, "error": format!("Unknown op: {op}"), "effects": [] }),
        };
        if !self.is_admin {
            self.adresses_courtes(&mut reponse);
        }
        reponse
    }

    pub(crate) fn is_dark(&self) -> bool {
        match self.store.theme() {
            "dark" => true,
            "light" => false,
            _ => self.prefers_dark,
        }
    }

    pub(crate) fn is_sb_collapsed(&self) -> bool {
        self.store.sb_collapsed.unwrap_or(true)
    }

    pub(crate) fn canonical_path(path: &str) -> String {
        let s = path.trim().trim_start_matches('/');
        if let Some(rest) = s.strip_prefix("public/") {
            rest.to_string()
        } else {
            s.to_string()
        }
    }

    pub(crate) fn resolve_url(&self, canonical: &str) -> String {
        if canonical.starts_with("http://") || canonical.starts_with("https://") || canonical.starts_with('/') {
            canonical.to_string()
        } else if canonical.starts_with("data/") {
            format!("{}public/{canonical}", self.root_prefix)
        } else {
            format!("{}{canonical}", self.root_prefix)
        }
    }

    pub(crate) fn get_doc(&self, path: &str) -> Option<Value> {
        let key = Self::canonical_path(path);
        if let Some(ov) = self.store.get_override(&key)
            && let Some(raw) = ov["json"].as_str()
                && let Ok(parsed) = serde_json::from_str(raw) {
                    return Some(parsed);
                }
        self.data_cache.get(&key).cloned()
    }

    /// Documents chargés avec les publications Studio appliquées. Une publication prime
    /// toujours sur le fichier déployé : un nouveau commit des JSON ne la remplace pas.
    /// Emprunte `data_cache` tel quel quand aucune publication ne le concerne.
    pub(crate) fn effective_docs(&self) -> std::borrow::Cow<'_, BTreeMap<String, Value>> {
        let live = self.store.live_overrides();
        let Some(ovs) = live.as_object().filter(|m| !m.is_empty()) else {
            return std::borrow::Cow::Borrowed(&self.data_cache);
        };
        let mut docs = self.data_cache.clone();
        for (k, ov) in ovs {
            let key = Self::canonical_path(k);
            if !key.starts_with("data/") {
                continue;
            }
            if let Some(parsed) = ov["json"].as_str().and_then(|raw| serde_json::from_str::<Value>(raw).ok()) {
                docs.insert(key, parsed);
            }
        }
        std::borrow::Cow::Owned(docs)
    }

    /// Préférences de lecture mémorisées (taille du texte, barème).
    pub(crate) fn load_exo_prefs(&mut self) {
        self.exo_state.zoom = self.store.profile["exoZoom"].as_i64().map(|z| z as i32).unwrap_or(100).clamp(80, 140);
        self.exo_state.show_pts = self.store.profile["exoPts"].as_bool().unwrap_or(true);
        // Papier uni par défaut (lecture reposante, comme une page composée) ; quadrillage sur demande.
        self.exo_state.grid_paper = self.store.profile["exoPaper"].as_bool().unwrap_or(false);
    }

    /// Compose (une fois tous les sujets chargés) le document d'une simulation d'épreuve
    /// et le range dans le cache sous son chemin virtuel.
    pub(crate) fn ensure_simulation_doc(&mut self, class_id: &str, path: &str) {
        let key = Self::canonical_path(path);
        let Some(sim_id) = crate::views::simulation::simulation_id_from_path(&key).map(str::to_string) else {
            return;
        };
        if self.data_cache.contains_key(&key) {
            return;
        }
        let index = self.get_doc(&format!("data/{class_id}/examen/index.json"));
        let doc = {
            let docs = self.effective_docs();
            let Some(sims) = crate::views::simulation::build_simulations(index.as_ref(), &docs) else {
                return;
            };
            let Some(sim) = sims.iter().find(|s| s.id == sim_id) else {
                return;
            };
            crate::views::simulation::simulation_doc(sim, index.as_ref(), &docs)
        };
        self.data_cache.insert(key, doc);
    }

    pub(crate) fn queue_fetch(&mut self, effs: &mut Vec<Value>, path: &str, optional: bool) {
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

    /// Admin : charge la version déployée de chaque fichier publié depuis le Studio.
    /// `queue_fetch` saute les chemins couverts par une publication (le document servi est la
    /// publication) ; sans ce chargement, l'empreinte du fichier source n'est jamais connue
    /// après un rechargement et la dérive « fichier modifié depuis la publication » reste muette.
    #[cfg(feature = "admin")]
    pub(crate) fn queue_override_base_fetches(&mut self, effs: &mut Vec<Value>) {
        if !self.is_admin || !self.store.admin_authed {
            return;
        }
        // Seules les publications faites à partir d'un fichier source portent `baseHash` :
        // c'est l'empreinte qui permet de repérer un écart avec la source. Un contenu créé
        // dans le Studio n'a pas de source ; la chercher ne produirait qu'une erreur 404.
        let paths: Vec<String> = self
            .store
            .live_overrides()
            .as_object()
            .map(|m| {
                m.iter()
                    .filter(|(_, rec)| rec.get("baseHash").and_then(Value::as_str).is_some_and(|h| !h.is_empty()))
                    .map(|(k, _)| Self::canonical_path(k))
                    .collect()
            })
            .unwrap_or_default();
        for key in paths {
            if key.is_empty()
                || self.data_cache.contains_key(&key)
                || self.in_flight.contains(&key)
                || self.failed_paths.contains(&key)
            {
                continue;
            }
            self.in_flight.insert(key.clone());
            effs.push(json!({
                "type": "fetch",
                "id": key,
                "url": self.resolve_url(&key),
                "optional": true
            }));
        }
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

    pub(crate) fn class_manifest_path(&self, class_id: &str) -> String {
        for c in &self.classes {
            if c["id"].as_str() == Some(class_id)
                && let Some(p) = c["path"].as_str().filter(|s| !s.is_empty()) {
                    return Self::canonical_path(p);
                }
        }
        format!("data/classes/{class_id}.json")
    }

    pub(crate) fn active_student_class_id(&self) -> Option<&str> {
        if self.is_admin {
            return None;
        }
        let cid = match &self.current_route {
            Route::Dashboard { class_id, .. }
            | Route::EnAttente { class_id, .. }
            | Route::Cadre { class_id }
            | Route::Revision { class_id, .. }
            | Route::Quiz { class_id, .. }
            | Route::Animation { class_id, .. }
            | Route::Concours { class_id, .. }
            | Route::ExerciseList { class_id, .. }
            | Route::ExerciseDetail { class_id, .. }
            | Route::ExamDetail { class_id, .. } => Some(class_id.as_str()),
            _ => self.store.class_id(),
        };
        cid.filter(|s| !s.is_empty())
    }

    pub(crate) fn active_student_class_short(&self) -> Option<String> {
        self.active_student_class_id().map(format_class_short)
    }


    pub(crate) fn op_init(&mut self, req: &Value) -> Value {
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
        self.tz_offset_min = req["tzOffsetMin"].as_i64().unwrap_or(60).clamp(-840, 840);
        let profile_migrated = self.store.load_from_storage(&req["storage"], &req["session"]);
        if let Some(raw) = req["storage"][KEY_PRINT].as_str() {
            self.print_state.restore(raw);
        }
        // Reprise après une mise à jour silencieuse : filtres et chapitre ouvert d'avant.
        if let Ok(view) = serde_json::from_value(req["resume"].clone()) {
            self.dash_state = view;
        }

        let mut effs = Vec::new();
        if profile_migrated {
            effs.push(storage_effect(KEY_PROFILE, &self.store.profile));
        }
        // Compte d'une ancienne version : rangé une fois pour toutes au même endroit.
        if let Some(account) = &self.store.account
            && (req["storage"][KEY_OWNER].is_null() || req["storage"][KEY_GOOGLE_USER].is_string())
        {
            effs.push(storage_str_effect(KEY_ACCOUNT, Some(&account.to_string()), false));
            effs.push(storage_str_effect(KEY_OWNER, Some(&self.store.owner), false));
            effs.push(storage_str_effect(KEY_GOOGLE_USER, None, false));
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
        json!({
            "ok": true,
            "macros": math_html::katex_macros_json(),
            "effects": effs
        })
    }

    pub(crate) fn op_hashchange(&mut self, req: &Value) -> Value {
        let raw_hash = req["hash"].as_str().unwrap_or("");
        let mut effs = Vec::new();
        self.navigate_to(raw_hash, &mut effs, true);
        json!({ "ok": true, "effects": effs })
    }

    pub(crate) fn navigate_to(&mut self, raw_hash: &str, effs: &mut Vec<Value>, with_transition: bool) {
        let recue = raw_hash;
        self.adresse = raw_hash.to_string();
        let interne = match self.destination(raw_hash) {
            Destination::Page { hash, approchee } => {
                self.adresse_approchee = approchee;
                hash
            }
            Destination::Attend { class_id, doc } => {
                self.failed_paths.remove(&doc);
                self.queue_fetch(effs, &doc, false);
                self.current_hash = raw_hash.to_string();
                self.current_route = Route::EnAttente { class_id, adresse: raw_hash.to_string(), doc };
                effs.push(json!({ "type": "timer", "active": false }));
                self.push_shell_sync(effs);
                self.render_current_route(effs, "none");
                return;
            }
        };
        let raw_hash = interne.as_str();
        let prev_hash = self.current_hash.clone();
        let prev_route = self.current_route.clone();
        let require_login = !self.is_admin && needs_login_screen(&self.store);
        let mut route = parse_route(raw_hash, self.is_admin, self.store.class_id(), require_login);
        // Déjà connecté : l'écran de connexion n'a rien à demander.
        if route == Route::Login && self.store.account.is_some() && !self.store.session_expired {
            route = parse_route("", self.is_admin, self.store.class_id(), false);
        }

        // Enforce intelligent per-class guest quota (max 1 chapter/class: revision, quiz & exercises)
        if let Some(gate_msg) = self.guest_gate_route(&route) {
            self.login = account::LoginState::default();
            effs.push(json!({ "type": "toast", "message": gate_msg, "tone": "info" }));
            route = Route::Login;
        } else {
            self.maybe_claim_guest_route(&route, effs);
        }

        // If entering a chapter's exercise series directly without ?ex=..., skip list page when manifest is cached
        let mut auto_resolved_hash = false;
        if let Route::ExerciseList { ref class_id, ref chapter_id } = route {
            let ch_man = format!("data/{class_id}/{chapter_id}/manifest.json");
            if let Some(man) = self.get_doc(&ch_man)
                && let Some(ex_path) = pick_smart_exercise_path(&man, class_id, chapter_id, &self.store) {
                    route = Route::ExerciseDetail {
                        class_id: class_id.clone(),
                        chapter_id: chapter_id.clone(),
                        ex_path,
                    };
                    auto_resolved_hash = true;
                }
        }

        let next_hash = route.canonical_hash();
        let (nav_kind, mut nav_dir) = if with_transition {
            classify_transition(&prev_hash, &next_hash)
        } else {
            ("none".into(), String::new())
        };

        if with_transition
            && let (
                Route::ExerciseDetail { class_id: pc, chapter_id: pch, ex_path: pex },
                Route::ExerciseDetail { class_id: nc, chapter_id: nch, ex_path: nex },
            ) = (&prev_route, &route)
                && pc == nc && pch == nch && pex != nex
                    && let Some(man) = self.get_doc(&format!("data/{nc}/{nch}/manifest.json"))
                        && let Some(arr) = man["exercises"].as_array() {
                            let pi = arr.iter().position(|e| e["path"].as_str() == Some(pex.as_str()));
                            let ni = arr.iter().position(|e| e["path"].as_str() == Some(nex.as_str()));
                            if let (Some(p), Some(n)) = (pi, ni) {
                                nav_dir = if n < p { "back".into() } else { "forward".into() };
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
            Route::Login => {
                effs.push(json!({ "type": "timer", "active": false }));
                if raw_hash.trim() != next_hash {
                    effs.push(json!({ "type": "set-hash", "hash": next_hash, "silent": true }));
                }
            }
            // Traitée plus haut : la page s'ouvre quand sa liste arrive.
            Route::EnAttente { .. } => {}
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
                self.rev_state.zoom = self.store.profile["revZoom"].as_i64().map(|z| z as i32).unwrap_or(100).clamp(80, 140);
                self.rev_state.last_activity_at = self.now_ms;
                if !same_sheet {
                    self.exo_state.reset_hints();
                    self.rev_state.all_blanks = false;
                    self.rev_state.all_open = false;
                    self.rev_state.last_blank_at = 0;
                    self.rev_state.blank_misses.clear();
                    self.rev_state.pending_active_sec = 0;
                    self.rev_state.dom_blank_counts.clear();
                }
                if !self.is_admin {
                    let mp = self.class_manifest_path(class_id);
                    self.queue_fetch(effs, &mp, true);
                }
                self.failed_paths.remove(&Self::canonical_path(path));
                self.queue_fetch(effs, path, false);
                // Manifeste du chapitre : figures TikZ des fiches express (repli : `figures/<id>.tikz`).
                self.queue_fetch(effs, &json_engine::routing::figures_du_chapitre(class_id, chapter_id), true);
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
                if !self.is_admin {
                    let mp = self.class_manifest_path(class_id);
                    self.queue_fetch(effs, &mp, true);
                }
                self.failed_paths.remove(&Self::canonical_path(path));
                self.queue_fetch(effs, path, false);
                if let Some(doc) = self.get_doc(path)
                    && self.quiz_loaded_key != key && self.init_chapter_quiz(class_id, chapter_id, &doc, path) {
                        effs.push(Self::quiz_resume_toast(&self.quiz_state, self.store.lang() == "ar"));
                    }
                effs.push(json!({ "type": "timer", "active": true }));
            }
            Route::Animation { class_id, path, .. } => {
                // La classe dit si cette leçon tient lieu de cours : son avancée compte alors comme celle d'une fiche.
                let mp = self.class_manifest_path(class_id);
                self.queue_fetch(effs, &mp, true);
                self.failed_paths.remove(&Self::canonical_path(path));
                self.queue_fetch(effs, path, false);
                effs.push(json!({ "type": "timer", "active": false }));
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
                self.load_exo_prefs();
                self.exo_state.reset_hints();
                let mp = self.class_manifest_path(class_id);
                let ch_man = format!("data/{class_id}/{chapter_id}/manifest.json");
                self.failed_paths.remove(&Self::canonical_path(&mp));
                self.failed_paths.remove(&Self::canonical_path(&ch_man));
                self.queue_fetch(effs, &mp, false);
                self.queue_fetch(effs, &ch_man, false);
            }
            Route::ExerciseDetail { class_id, chapter_id, ex_path } => {
                self.exo_state.elapsed_sec = 0;
                self.exo_state.session_at = self.now_ms;
                self.load_exo_prefs();
                self.exo_state.reset_hints();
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
            Route::ExamDetail { class_id, path, theme, ex } => {
                self.exo_state.elapsed_sec = 0;
                self.exo_state.session_at = self.now_ms;
                self.load_exo_prefs();
                self.exo_state.active_exam_idx = 0;
                self.exo_state.reset_hints();
                let is_sim = crate::views::simulation::simulation_id_from_path(path).is_some();
                self.failed_paths.remove(&Self::canonical_path(path));
                if !is_sim {
                    self.queue_fetch(effs, path, false);
                }
                if theme.is_some() || is_sim {
                    // Mode thème : l'index et les autres sujets servent à enchaîner les exercices du thème.
                    let idx_path = format!("data/{class_id}/examen/index.json");
                    self.queue_fetch(effs, &idx_path, true);
                    self.queue_exam_docs(effs, class_id);
                }
                if is_sim {
                    self.ensure_simulation_doc(class_id, path);
                }
                self.apply_exam_theme_focus(effs, path, theme.as_deref(), ex.as_deref());
                effs.push(json!({ "type": "timer", "active": true }));
            }
            #[cfg(feature = "admin")]
            Route::Admin { tab, query } => {
                effs.push(json!({ "type": "timer", "active": false }));
                self.admin_state.tab = tab.clone();
                self.admin_state.drawer_open = false;
                self.queue_override_base_fetches(effs);
                if tab == "stats" {
                    self.request_admin_pilot_sensors(effs);
                }
                if tab == "studio" {
                    if let Some(p) = query.get("path").filter(|s| !s.is_empty()) {
                        let clean = Self::canonical_path(p);
                        if let Some(doc) = self.get_doc(&clean) {
                            self.studio_state.open_doc(&clean, doc);
                            self.studio_xp_prefetch(effs);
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

        if !recue.trim_matches(['#', '/']).is_empty() {
            self.poser_adresse(recue, effs);
        }
        self.push_shell_sync(effs);
        self.render_current_route_with_dir(effs, &nav_kind, &nav_dir);
    }


    pub(crate) fn render_current_route(&self, effs: &mut Vec<Value>, transition: &str) {
        self.render_current_route_with_dir(effs, transition, "");
    }

    /// Section de l'espace élève à laquelle appartient la route : chaque section a sa couleur
    /// (Apprendre garde l'accent de la palette ; Examens, Problèmes, Olympiades et Concours
    /// ont la leur), portée par `body[data-section]` et héritée par toute l'interface.
    pub(crate) fn route_section(&self) -> &'static str {
        match &self.current_route {
            Route::Dashboard { class_id, .. } => self.dashboard_section(class_id),
            Route::Cadre { .. } => "examens",
            Route::Concours { .. } => "concours",
            Route::Revision { chapter_id, .. } if chapter_id == "problemes" => "problemes",
            Route::ExamDetail { path, .. } => {
                if path.contains("/olympiad/") { "olympiades" } else { "examens" }
            }
            _ => "cours",
        }
    }

    /// Onglet réellement affiché sur le tableau de bord (verrouillé → Apprendre).
    pub(crate) fn dashboard_section(&self, class_id: &str) -> &'static str {
        if !self.store.is_authenticated() {
            return "cours";
        }
        match self.dash_state.active_tab.as_str() {
            "examens" if Self::has_examens(class_id) => "examens",
            "problemes" if Self::has_problemes(class_id) => "problemes",
            "olympiades" if Self::has_olympiads(class_id) => "olympiades",
            "concours" if Self::has_concours(class_id) => "concours",
            _ => "cours",
        }
    }

    pub(crate) fn render_current_route_with_dir(&self, effs: &mut Vec<Value>, nav_kind: &str, nav_dir: &str) {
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
        effs.push(json!({ "type": "set-attr", "selector": "body", "attr": "data-section", "value": self.route_section() }));
    }

    /// Fiche « Révision express » : progression du cerveau pédagogique, trous déjà
    /// révélés et figures déclarées dans le manifeste du chapitre.
    fn render_express(&self, doc: &Value) -> String {
        let st = &self.rev_state;
        let topo = json_engine::pedagogy::extract_sheet_topology(doc, &st.path, None);
        let signals = self.store.revision_signals(&st.class_id, &st.chapter_id, &st.path);
        let revealed = self.store.revealed_blanks_for_sheet(&st.class_id, &st.chapter_id, &st.path);
        let floor = self.store.revision_pct(&st.class_id, &st.chapter_id, Some(&st.path));
        let a = json_engine::pedagogy::evaluate_revision_progress(&topo, &signals, &revealed, floor);
        let figures = self
            .get_doc(&json_engine::routing::figures_du_chapitre(&st.class_id, &st.chapter_id))
            .and_then(|m| m["figures"].as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|f| Some((f["id"].as_str()?.to_string(), f["path"].as_str()?.to_string())))
            .collect();
        let chapter_num = self
            .get_doc(&self.class_manifest_path(&st.class_id))
            .and_then(|c| {
                let mut n = 0usize;
                for ch in c["chapters"].as_array()? {
                    if ch["pinned"].as_bool() == Some(true) { if ch["id"].as_str() == Some(st.chapter_id.as_str()) { return Some(0); } continue; }
                    n += 1;
                    if ch["id"].as_str() == Some(st.chapter_id.as_str()) { return Some(n); }
                }
                None
            })
            .unwrap_or(0);
        let page = crate::views::express::ExpressPage {
            class_id: &st.class_id,
            chapter_id: &st.chapter_id,
            path: &st.path,
            root_prefix: &self.root_prefix,
            revealed: revealed.into_iter().collect(),
            figures,
            pct: a.pct,
            pct_tip: &a.summary_tooltip,
            stage: a.mastery_stage,
            preview: false,
            indices: self.exo_state.open_hints.clone(),
            chapter_num,
            planche: None,
        };
        crate::views::express::render_express_view(doc, &page)
    }

    pub(crate) fn render_route_html(&self) -> String {
        match &self.current_route {
            Route::EnAttente { doc, .. } => {
                if self.failed_paths.contains(doc) {
                    return load_error_card("Impossible d’ouvrir cette page", "La liste du chapitre n’a pas pu être récupérée.", true);
                }
                loader_page(Lieu::Travail, "Ouverture de la page…")
            }
            Route::Login => render_login_screen(&self.login, &self.store, self.is_dark()),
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
                    return loader_page(Lieu::Liste, "Chargement des classes…");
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
                    return loader_page(Lieu::Liste, "Chargement du programme…");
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
                    exam_docs: &self.effective_docs(),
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
                    return loader_page(Lieu::Liste, "Chargement du cadre référentiel…");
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
                    return loader_page(Lieu::Fiche, "Chargement de la fiche…");
                };
                if json_engine::express::is_express(&doc) {
                    return self.render_express(&doc);
                }
                render_revision_view(&doc, &self.rev_state, &self.store, self.is_dark(), &self.root_prefix)
            }
            Route::Quiz { .. } | Route::Concours { .. } => {
                if self.quiz_loaded_key.is_empty() && !self.in_flight.is_empty() {
                    return loader_page(Lieu::Travail, "Préparation du quiz…");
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
            Route::Animation { class_id, path, .. } => {
                let canon = Self::canonical_path(path);
                if self.get_doc(&canon).is_none() {
                    if self.failed_paths.contains(&canon) || !self.in_flight.contains(&canon) {
                        return load_error_card(
                            "Impossible de charger cette animation",
                            "Le contenu de l’animation n’a pas pu être récupéré.",
                            true,
                        );
                    }
                    return loader_page(Lieu::Travail, "Chargement de l’animation…");
                }
                render_animation(&self.resolve_url(&canon), class_id, self.store.is_ar())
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
                    return loader_page(Lieu::Travail, "Chargement de la série d’exercices…");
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
                    return loader_page(Lieu::Travail, "Chargement de l’exercice…");
                };
                let mut man = self
                    .get_doc(&format!("data/{class_id}/{chapter_id}/manifest.json"))
                    .unwrap_or_else(|| json!({ "exercises": [] }));
                if let Some(arr) = man.get_mut("exercises").and_then(Value::as_array_mut) {
                    for it in arr.iter_mut() {
                        if let Some(p) = it["path"].as_str().map(str::to_string) {
                            let c = Self::canonical_path(&p);
                            if let Some(cached) = self.get_doc(&c)
                                && let Some(obj) = it.as_object_mut() {
                                    for key in ["title", "topic", "theme", "subtitle", "difficulty", "number", "questions", "points"] {
                                        if !obj.contains_key(key) && !cached[key].is_null() {
                                            obj.insert(key.to_string(), cached[key].clone());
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
            Route::ExamDetail { class_id, path, theme, .. } => {
                let canon = Self::canonical_path(path);
                let Some(exam_doc) = self.get_doc(&canon) else {
                    if crate::views::simulation::simulation_id_from_path(&canon).is_some() {
                        return loader_page(Lieu::Travail, "Composition de l’épreuve…");
                    }
                    if self.failed_paths.contains(&canon) || !self.in_flight.contains(&canon) {
                        return load_error_card(
                            "Impossible de charger ce sujet",
                            "Le sujet d’examen n’a pas pu être récupéré.",
                            true,
                        );
                    }
                    return loader_page(Lieu::Travail, "Chargement du sujet…");
                };
                let theme_nav = theme.as_deref().filter(|t| !t.is_empty()).map(|tid| {
                    let idx_doc = self.get_doc(&format!("data/{class_id}/examen/index.json"));
                    crate::views::exercise::ExamThemeNav {
                        theme_id: tid.to_string(),
                        theme_name: crate::views::dashboard::exam_theme_name(idx_doc.as_ref(), tid),
                        items: crate::views::dashboard::theme_exercises(idx_doc.as_ref(), &self.effective_docs(), tid).0,
                    }
                });
                render_exam_detail(
                    class_id,
                    path,
                    &exam_doc,
                    &self.exo_state,
                    &self.store,
                    self.is_dark(),
                    &self.root_prefix,
                    theme_nav.as_ref(),
                )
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
                        &class_cache,
                        self.now_ms,
                    ),
                    "animations" => crate::views::admin::render_admin_animations(),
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
                        let xp = (self.studio_state.kind == "express").then(|| self.xp_studio_ctx());
                        let problemes = Self::has_problemes(&self.studio_state.class_id)
                            .then(|| self.get_doc(&json_engine::routing::index_des_problemes(&self.studio_state.class_id)).unwrap_or_default());
                        render_studio(&self.classes, cdoc, problemes.as_ref(), &self.studio_state, &self.store, &self.root_prefix, xp.as_ref())
                    }
                    _ => render_admin_dashboard(&self.classes, &class_cache, &self.store, &self.admin_state, self.now_ms),
                };
                render_admin_shell(&self.admin_state, &self.store, &panel, self.is_dark(), self.now_ms)
            }
        }
    }


    pub(crate) fn op_tick(&mut self, req: &Value) -> Value {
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
                        effs.push(json!({ "type": "sound", "name": if ok { "ok" } else { "timeout" } }));
                        self.record_quiz_step_progress(&mut effs);
                        self.render_current_route(&mut effs, "none");
                    } else {
                        // Chaque seconde : un nouvel élément, pour que l'animation du chiffre rejoue.
                        let tl = self.quiz_state.time_left;
                        let tm = crate::views::quiz::fmt_clock(tl);
                        effs.push(json!({ "type": "patch", "selector": "#quiz-timer-val", "html": format!("<span>{tm}</span>") }));
                        effs.push(json!({ "type": "set-class", "selector": "#quiz-timer", "class": "is-warn", "on": tl <= 20 && tl > 10 }));
                        effs.push(json!({ "type": "set-class", "selector": "#quiz-timer", "class": "is-low", "on": tl <= 10 }));
                        if tl <= 5 {
                            effs.push(json!({ "type": "sound", "name": "tick" }));
                        }
                    }
                }
            }
            Route::ExerciseDetail { .. } => {
                if !self.exo_state.timer_paused {
                    self.exo_state.elapsed_sec += 1;
                }
            }
            Route::ExamDetail { path, .. }
                if !self.exo_state.timer_paused => {
                    self.exo_state.elapsed_sec += 1;
                    let el = self.exo_state.elapsed_sec;
                    let tm = crate::html::fmt_clock(el);
                    effs.push(json!({ "type": "patch", "selector": "#tm", "html": format!("<span>{tm}</span>") }));
                    if let Some(dur_s) = self.get_doc(&path).and_then(|d| d["duration"].as_u64()).filter(|&m| m > 0).map(|m| m * 60) {
                        effs.push(json!({ "type": "set-class", "selector": "#exam-timer", "class": "is-warn", "on": el * 4 >= dur_s * 3 && el * 10 < dur_s * 9 }));
                        effs.push(json!({ "type": "set-class", "selector": "#exam-timer", "class": "is-low", "on": el * 10 >= dur_s * 9 && el < dur_s }));
                        effs.push(json!({ "type": "set-class", "selector": "#exam-timer", "class": "is-out", "on": el >= dur_s }));
                    }
                }
            _ => {}
        }
        json!({ "ok": true, "effects": effs })
    }

    pub(crate) fn op_scroll(&mut self, req: &Value) -> Value {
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
                    if let Some(si) = v.as_u64()
                        && sig.visited_sections.insert(si as usize) {
                            changed = true;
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
}

fn load_error_card(title: &str, detail: &str, show_classes_btn: bool) -> String {
    html! {
        main class="page-main" {
            div class="empty" role="alert" {
                div style="font:600 18px/1.3 var(--display, var(--serif));color:var(--ink);margin-bottom:6px" {
                    (title)
                }
                p class="body-muted" style="max-width:420px;margin:0 auto 16px" {
                    (detail)
                }
                div style="display:flex;gap:10px;justify-content:center;flex-wrap:wrap" {
                    button class="btn primary" type="button" data-action=(Action::RetryLoad) {
                        "Réessayer"
                    }
                    @if show_classes_btn {
                        a class="btn" href="#/eleve" { "Choisir une classe" }
                    }
                }
            }
        }
    }
    .into_string()
}
