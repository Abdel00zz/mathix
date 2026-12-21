//! Synchronisation réseau/stockage : fetch-result, storage-sync, cloud-sync, auth élève, import JSON & shell sync.

use serde_json::{json, Value};

use crate::html::icon;
use crate::orientation::{orientation_class_path, ORIENTATION_INDEX_PATH};
use crate::router::Route;
use crate::store::KEY_GUEST_QUOTA;
use crate::views::dashboard::render_exams_results;
use crate::views::exercise::pick_smart_exercise_path;
#[cfg(feature = "admin")]
use crate::views::admin::audit_classes_local;
use crate::App;

/// Firebase conserve les noms camelCase. Comme pour /api/sync, le document
/// existant est la base et les valeurs du poste sont les modifications entrantes.
pub(crate) fn merge_firestore(req: &Value) -> Value {
    let device = &req["device"];
    let stored = &req["stored"];
    let device_reset = device["resetAt"].as_u64().unwrap_or_default();
    let stored_reset = stored["resetAt"].as_u64().unwrap_or_default();
    // À la connexion, un poste sans date de remise à zéro peut avoir des
    // exercices invité à importer. En transaction, la date distante fait foi.
    let prefer_stored = stored_reset > device_reset
        && (device_reset > 0 || req["signIn"] != true);
    let (base, incoming) = if prefer_stored { (device, stored) } else { (stored, device) };
    let mut state = json!({});
    for (field, namespace) in [
        ("profile", "profile"),
        ("progressRevision", "progress-revision"),
        ("progressQuiz", "progress-quiz"),
        ("progressExercises", "progress-exercises"),
        ("progressCore", "progress-core"),
    ] {
        // Un appareil antérieur à la remise à zéro ne doit pas restaurer ses scores.
        if field != "profile" && prefer_stored {
            state[field] = stored[field].as_object().cloned().unwrap_or_default().into();
            continue;
        }
        let mut result = json_engine::exercise::op_merge_progress(&json!({
            "namespace": namespace, "local": base[field], "remote": incoming[field],
        }));
        if !result["merged"].is_object() {
            return json!({ "ok": false, "error": "Fusion de progression impossible" });
        }
        state[field] = result["merged"].take();
    }
    json!({ "ok": true, "merged": state })
}

impl App {
    pub(crate) fn push_shell_sync(&self, effs: &mut Vec<Value>) {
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
            "sbToggleIcon": icon(if sb_col { "panel-left-open" } else { "panel-left-close" }, 20, "")
        }));
    }

    pub(crate) fn op_fetch_result(&mut self, req: &Value) -> Value {
        let id = Self::canonical_path(req["id"].as_str().unwrap_or(""));
        let ok = req["ok"].as_bool().unwrap_or(false);
        self.in_flight.remove(&id);

        let mut effs = Vec::new();
        if ok && !req["data"].is_null() {
            let data = req["data"].clone();
            #[cfg(feature = "admin")]
            if self.is_admin {
                self.store.base_hashes.insert(id.clone(), crate::store::doc_fingerprint(&data));
            }
            self.data_cache.insert(id.clone(), data.clone());

            if id == "data/manifest.json"
                && let Some(arr) = data["classes"].as_array() {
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
                    if !self.is_admin && !self.classes.is_empty()
                        && let Route::Dashboard { ref class_id, .. } = self.current_route.clone() {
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
            if let Route::Dashboard { ref class_id, ref tab } = self.current_route.clone()
                && tab == "examens" && id == format!("data/{class_id}/examen/index.json") {
                    self.queue_exam_docs(&mut effs, class_id);
                }

            // If ExamDetail paper arrived with a theme filter, focus matching exercise
            if let Route::ExamDetail { ref class_id, ref path, ref theme, ref ex } = self.current_route.clone() {
                if id == Self::canonical_path(path) {
                    self.apply_exam_theme_focus(&mut effs, path, theme.as_deref(), ex.as_deref());
                }
                let is_sim = crate::views::simulation::simulation_id_from_path(path).is_some();
                if (theme.is_some() || is_sim) && id == format!("data/{class_id}/examen/index.json") {
                    self.queue_exam_docs(&mut effs, class_id);
                }
                if is_sim && id.starts_with(&format!("data/{class_id}/examen/")) {
                    self.ensure_simulation_doc(class_id, path);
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
            if let Route::Revision { ref path, .. } = self.current_route.clone()
                && id == Self::canonical_path(path) {
                    let _ = self.recompute_revision_progress(&mut effs, false, false);
                }

            // Initialize Quiz when quiz JSON arrives
            if let Route::Quiz { ref class_id, ref chapter_id, ref path } = self.current_route.clone() {
                let canon = Self::canonical_path(path);
                let key = format!("quiz::{class_id}::{chapter_id}::{path}");
                if id == canon && self.quiz_loaded_key != key
                    && let Some(doc) = self.get_doc(&canon) {
                        if self.init_chapter_quiz(class_id, chapter_id, &doc, &canon) {
                            effs.push(Self::quiz_resume_toast(&self.quiz_state, self.store.lang() == "ar"));
                        }
                        self.quiz_loaded_key = key;
                    }
            }

            // Directly open first smart exercise when entering a chapter's exercise series
            if let Route::ExerciseList { ref class_id, ref chapter_id } = self.current_route.clone() {
                let man_canon = Self::canonical_path(&format!("data/{class_id}/{chapter_id}/manifest.json"));
                if id == man_canon
                    && let Some(ex_path) = pick_smart_exercise_path(&data, class_id, chapter_id, &self.store) {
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
                        self.exo_state.all_hints = false;
                        self.exo_state.reset_hint_tracking();
                        self.failed_paths.remove(&Self::canonical_path(&ex_path));
                        self.queue_fetch(&mut effs, &ex_path, false);
                        effs.push(json!({ "type": "set-hash", "hash": next_hash, "silent": true }));
                        effs.push(json!({ "type": "timer", "active": true }));
                        self.push_shell_sync(&mut effs);
                    }
            }

            // Admin Pilotage & Studio hooks
            #[cfg(feature = "admin")]
            if self.is_admin {
                if let Some((cid, chid)) = self.admin_state.selected_chapter.clone()
                    && (id == format!("data/{cid}/{chid}/manifest.json")
                        || id == Self::canonical_path(&self.class_manifest_path(&cid)))
                {
                    self.admin_state.selected_manifest = self.admin_chapter_detail(&cid, &chid);
                }
                if self.studio_pending_open.as_deref() == Some(id.as_str()) {
                    if let Some(doc) = self.get_doc(&id) {
                        self.studio_state.open_doc(&id, doc);
                        self.studio_xp_prefetch(&mut effs);
                    }
                    self.studio_pending_open = None;
                }
                // Populate studio chapter_exercises if a chapter manifest just arrived
                let prefix = format!("data/{}/", self.studio_state.class_id);
                if let Some(rest) = id.strip_prefix(&prefix)
                    && let Some(ch_id) = rest.strip_suffix("/manifest.json")
                        && let Some(exs) = data["exercises"].as_array() {
                            self.studio_state.chapter_exercises.insert(ch_id.to_string(), exs.clone());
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
        } else {
            self.failed_paths.insert(id.clone());
        }

        // Portfolio ouvert : chaque document de sa classe arrivé (ou en échec) relance
        // l'investigation (manifestes de chapitre → fiches d'exercices) ; le relevé est
        // redessiné une seule fois, quand plus aucune requête de la classe n'est en cours.
        #[cfg(feature = "admin")]
        if self.is_admin && self.admin_state.portfolio_student_id.is_some() && !self.admin_state.portfolio_loading {
            let in_scope = self.admin_state.portfolio_class_id.as_deref().is_some_and(|pcid| {
                id.starts_with(&format!("data/{pcid}/"))
                    || id == Self::canonical_path(&self.class_manifest_path(pcid))
            }) || self
                .store
                .class_id()
                .is_some_and(|c| self.admin_state.portfolio_student_id.as_deref() == Some("__local__") && id.starts_with(&format!("data/{c}/")));
            if in_scope {
                self.queue_portfolio_investigation(&mut effs);
                if !self.portfolio_fetching() {
                    self.push_admin_portfolio_modal(&mut effs);
                }
            }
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
                    audit_classes_local(&self.classes, &cache, &self.store.live_overrides());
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
                    if tab == "examens" && matches!(self.dash_state.exam_filter.as_str(), "themes" | "simulations") {
                        let exams = self.get_doc(&exam_index);
                        let results_html = render_exams_results(class_id, exams.as_ref(), &self.effective_docs(), &self.dash_state, &self.store);
                        effs.push(json!({ "type": "patch", "selector": "#exam-results", "html": results_html }));
                    } else if tab == "examens" {
                        // Vue Sujets : la progression d'un sujet déjà travaillé n'est connue
                        // qu'une fois ce sujet chargé ; on rafraîchit alors la liste.
                        let worked = self
                            .get_doc(&id)
                            .and_then(|d| d.get("id").and_then(Value::as_str).map(str::to_string))
                            .map(|eid| self.store.has_exercise_activity(class_id, &format!("exam-{eid}")))
                            .unwrap_or(false);
                        if worked {
                            let exams = self.get_doc(&exam_index);
                                let results_html = render_exams_results(class_id, exams.as_ref(), &self.effective_docs(), &self.dash_state, &self.store);
                                effs.push(json!({ "type": "patch", "selector": "#exam-results", "html": results_html }));
                        }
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

    pub(crate) fn maybe_emit_announcement_notify(&self, effs: &mut Vec<Value>) {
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
    pub(crate) fn reload_active_route_for_overrides(&mut self) {
        self.quiz_loaded_key.clear();
        match self.current_route.clone() {
            Route::Quiz { class_id, chapter_id, path } => {
                let canon = Self::canonical_path(&path);
                if let Some(doc) = self.get_doc(&canon) {
                    self.init_chapter_quiz(&class_id, &chapter_id, &doc, &canon);
                    self.quiz_loaded_key = format!("quiz::{class_id}::{chapter_id}::{path}");
                }
            }
            Route::Concours { class_id, school_id, mode, path, theme } => {
                self.try_init_concours_quiz(&class_id, &school_id, &mode, path.as_deref(), theme.as_deref());
            }
            _ => {}
        }
    }

    pub(crate) fn op_storage_sync(&mut self, req: &Value) -> Value {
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
        #[cfg(feature = "admin")]
        if overrides_changed && self.is_admin {
            self.queue_override_base_fetches(&mut effs);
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

    pub(crate) fn op_cloud_sync_apply(&mut self, req: &Value) -> Value {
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
            if overrides_changed {
                self.queue_override_base_fetches(&mut effs);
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

    pub(crate) fn op_student_auth_state(&mut self, req: &Value) -> Value {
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

    pub(crate) fn op_student_phone_auth_result(&mut self, req: &Value) -> Value {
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

    pub(crate) fn op_file_import(&mut self, req: &Value) -> Value {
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
}
