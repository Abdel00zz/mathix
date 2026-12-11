//! Console d'administration (`#[cfg(feature = "admin")]`) : auth serveur, pilotage, utilisateurs, portfolio, notifications & audit.

use std::collections::{BTreeMap, BTreeSet};
use serde_json::{json, Value};

use crate::actions::{data_action, Action};
use crate::html::{esc, esc_attr, icon};
use crate::router::Route;
use crate::store::storage_effect;
use crate::views::admin::audit_classes_local;
use crate::App;

impl App {
    /// Détail d'un chapitre pour le pilotage : l'entrée du manifeste de classe
    /// (fiches, quiz, titre) complétée par le manifeste du chapitre (exercices).
    /// Disponible dès que l'un des deux est chargé ; `None` tant qu'aucun ne l'est.
    pub(crate) fn admin_chapter_detail(&self, cid: &str, chid: &str) -> Option<Value> {
        let entry = self
            .get_doc(&self.class_manifest_path(cid))
            .and_then(|d| d["chapters"].as_array()?.iter().find(|c| c["id"].as_str() == Some(chid)).cloned());
        let man_path = format!("data/{cid}/{chid}/manifest.json");
        let man = self.get_doc(&man_path);
        let failed = self.failed_paths.contains(&Self::canonical_path(&man_path));
        let mut out = match (entry, &man) {
            (Some(e), _) if e.is_object() => e,
            (_, Some(m)) if m.is_object() => m.clone(),
            _ if failed => json!({ "id": chid, "title": chid }),
            _ => return None,
        };
        if let Some(m) = man.as_ref().filter(|m| m.is_object()) {
            for key in ["revisions", "quizzes", "exercises"] {
                if m[key].as_array().is_some_and(|a| !a.is_empty()) {
                    out[key] = m[key].clone();
                }
            }
            if out["title"].as_str().unwrap_or("").is_empty()
                && let Some(t) = m["title"].as_str()
            {
                out["title"] = json!(t);
            }
        }
        Some(out)
    }

    pub(crate) fn toggle_admin_sidebar(&mut self, effs: &mut Vec<Value>) {
        self.admin_state.collapsed = !self.admin_state.collapsed;
        let col = self.admin_state.collapsed;
        let lbl = if col { "Déplier la barre latérale" } else { "Replier la barre latérale" };
        let tip = if col { "Déplier (Ctrl+B)" } else { "Replier (Ctrl+B)" };
        let ico = icon(if col { "panel-left-open" } else { "panel-left-close" }, 20, "");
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

    pub(crate) fn build_admin_class_cache(&self) -> BTreeMap<String, Value> {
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

    /// Classe dont le portfolio est ouvert (dossier élève, sinon classe demandée).
    fn portfolio_class(&self) -> Option<String> {
        self.admin_state
            .portfolio_record
            .as_ref()
            .and_then(|r| r["profile"]["classId"].as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_string)
            .or_else(|| self.admin_state.portfolio_class_id.clone())
            .or_else(|| {
                (self.admin_state.portfolio_student_id.as_deref() == Some("__local__"))
                    .then(|| self.store.class_id().map(str::to_string))
                    .flatten()
            })
    }

    /// Chapitres (id, chemin du manifeste) du programme de la classe du portfolio.
    fn portfolio_chapter_manifests(&self, cid: &str) -> Vec<(String, String)> {
        self.get_doc(&self.class_manifest_path(cid))
            .and_then(|d| d["chapters"].as_array().cloned())
            .unwrap_or_default()
            .iter()
            .filter_map(|ch| {
                let chid = ch["id"].as_str().filter(|s| !s.is_empty())?;
                let mp = ch["manifestPath"]
                    .as_str()
                    .map(Self::canonical_path)
                    .unwrap_or_else(|| format!("data/{cid}/{chid}/manifest.json"));
                Some((chid.to_string(), mp))
            })
            .collect()
    }

    /// Requêtes du portfolio : manifeste de classe, manifestes de chapitre (catalogue
    /// d'exercices réel), puis fiches d'exercices des chapitres travaillés ou consultés
    /// (difficulté, énoncé). Chaque document n'est demandé qu'une fois (cache + in-flight).
    pub(crate) fn queue_portfolio_investigation(&mut self, effs: &mut Vec<Value>) {
        let Some(cid) = self.portfolio_class() else { return };
        let mp = self.class_manifest_path(&cid);
        if self.get_doc(&mp).is_none() {
            self.queue_fetch(effs, &mp, false);
            return;
        }
        let chapters = self.portfolio_chapter_manifests(&cid);
        for (_, path) in &chapters {
            self.queue_fetch(effs, path, true);
        }
        // Chapitres à détailler : celui consulté + ceux où l'élève a une trace d'exercice.
        let mut wanted: BTreeSet<String> = BTreeSet::new();
        if let Some(k) = self.admin_state.portfolio_chapter_key.as_deref()
            && let Some((_, chid)) = k.split_once("::")
        {
            wanted.insert(chid.to_string());
        }
        let ex_map = if self.admin_state.portfolio_student_id.as_deref() == Some("__local__") {
            Some(self.store.exercises.clone())
        } else {
            self.admin_state.portfolio_record.as_ref().map(|r| r["progress-exercises"].clone())
        };
        if let Some(m) = ex_map.as_ref().and_then(Value::as_object) {
            for k in m.keys() {
                if let Some((c, chid)) = k.split_once("::")
                    && c == cid
                {
                    wanted.insert(chid.to_string());
                }
            }
        }
        let mut budget = 80usize;
        for (chid, path) in &chapters {
            if !wanted.contains(chid) {
                continue;
            }
            let Some(man) = self.get_doc(path) else { continue };
            for ex in man["exercises"].as_array().map(Vec::as_slice).unwrap_or_default() {
                let Some(p) = ex["path"].as_str() else { continue };
                if budget == 0 {
                    return;
                }
                if self.get_doc(p).is_none() {
                    budget -= 1;
                    self.queue_fetch(effs, p, true);
                }
            }
        }
    }

    /// Une requête du portfolio est encore en cours pour cette classe.
    pub(crate) fn portfolio_fetching(&self) -> bool {
        self.portfolio_class()
            .is_some_and(|cid| {
                let pre = format!("data/{cid}/");
                let mp = Self::canonical_path(&self.class_manifest_path(&cid));
                self.in_flight.iter().any(|p| p.starts_with(&pre) || *p == mp)
            })
    }

    /// Contexte du portfolio : programme enrichi des catalogues d'exercices chargés,
    /// métadonnées des exercices (difficulté, énoncé abrégé) et fuseau du navigateur.
    pub(crate) fn portfolio_context(&self) -> (BTreeMap<String, Value>, Value) {
        let mut cache = self.build_admin_class_cache();
        let mut meta = serde_json::Map::new();
        if let Some(cid) = self.portfolio_class() {
            let chapters = self.portfolio_chapter_manifests(&cid);
            if let Some(doc) = cache.get_mut(&cid)
                && let Some(chs) = doc["chapters"].as_array_mut()
            {
                for ch in chs.iter_mut() {
                    let chid = ch["id"].as_str().unwrap_or("").to_string();
                    let Some((_, path)) = chapters.iter().find(|(c, _)| *c == chid) else { continue };
                    let Some(man) = self.get_doc(path) else { continue };
                    let Some(exs) = man["exercises"].as_array() else { continue };
                    ch["exercises"] = json!(exs);
                    for ex in exs {
                        let (Some(id), Some(p)) = (ex["id"].as_str(), ex["path"].as_str()) else { continue };
                        let Some(d) = self.get_doc(p) else { continue };
                        let ctx = d["context"].as_str().or_else(|| d["statement"].as_str()).unwrap_or("");
                        let mut summary = math_engine::analyze::plain_title(ctx);
                        if summary.chars().count() > 110 {
                            summary = summary.chars().take(107).collect::<String>().trim_end().to_string() + "…";
                        }
                        meta.insert(id.to_string(), json!({
                            "difficulty": d["difficulty"].as_str().unwrap_or(""),
                            "summary": summary,
                        }));
                    }
                }
            }
        }
        (cache, json!({ "exerciseMeta": meta, "tzOffsetMin": self.tz_offset_min }))
    }

    pub(crate) fn request_admin_pilot_sensors(&mut self, effs: &mut Vec<Value>) {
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

    pub(crate) fn op_auth_status(&mut self, req: &Value) -> Value {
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

    pub(crate) fn op_auth_result(&mut self, req: &Value) -> Value {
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
                self.queue_override_base_fetches(&mut effs);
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

    pub(crate) fn op_health_result(&mut self, req: &Value) -> Value {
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

    pub(crate) fn push_admin_portfolio_modal(&self, effs: &mut Vec<Value>) {
        let (class_cache, extra) = self.portfolio_context();
        let (title, subtitle, body, footer, _) = crate::views::admin_portfolio::render_student_portfolio_modal(
            &self.admin_state,
            &self.store,
            &class_cache,
            &extra,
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

    pub(crate) fn op_admin_student_detail_result(&mut self, req: &Value) -> Value {
        let sid = req["studentId"].as_str().unwrap_or("");
        if self.admin_state.portfolio_student_id.as_deref() != Some(sid) {
            return json!({ "ok": true, "effects": [] });
        }
        self.admin_state.portfolio_loading = false;
        let mut effs = Vec::new();
        if req["ok"].as_bool().unwrap_or(false) {
            let rec = req.get("record").filter(|v| v.is_object()).cloned();
            if let Some(ref r) = rec
                && let Some(rcid) = r["profile"]["classId"].as_str().filter(|s| !s.is_empty()) {
                    self.admin_state.portfolio_class_id = Some(rcid.to_string());
                }
            self.admin_state.portfolio_record = rec;
            self.admin_state.portfolio_error = None;
            self.queue_portfolio_investigation(&mut effs);
        } else {
            self.admin_state.portfolio_record = None;
            self.admin_state.portfolio_error = Some(
                req["error"].as_str().unwrap_or("Dossier élève indisponible.").to_string(),
            );
        }
        self.push_admin_portfolio_modal(&mut effs);
        json!({ "ok": true, "effects": effs })
    }

    pub(crate) fn op_admin_class_sensors_result(&mut self, req: &Value) -> Value {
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

    pub(crate) fn op_admin_user_mutate_result(&mut self, req: &Value) -> Value {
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

    pub(crate) fn handle_admin_action(
        &mut self,
        action: Action,
        data: &Value,
        value: &str,
        checked: bool,
        effs: &mut Vec<Value>,
    ) {
        match action {
            Action::AdminLogin => {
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
            Action::AdminLogout => {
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
            Action::AdminRefreshSession => {
                effs.push(json!({ "type": "auth-refresh", "manual": true }));
            }
            Action::AdminTab => {
                let tab = data["tab"].as_str().unwrap_or("dashboard").to_string();
                self.admin_state.tab = tab.clone();
                self.admin_state.drawer_open = false;
                self.current_route = Route::Admin { tab: tab.clone(), query: BTreeMap::new() };
                self.queue_override_base_fetches(effs);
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
            Action::AdminPilotClass => {
                self.admin_state.pilot_class_id = value.trim().to_string();
                self.admin_state.pilot_chapter_id.clear();
                self.admin_state.pilot_sensors_records.clear();
                self.admin_state.pilot_sensors_updated_at = None;
                self.request_admin_pilot_sensors(effs);
                self.render_current_route(effs, "none");
            }
            Action::AdminPilotChapter => {
                self.admin_state.pilot_chapter_id = value.trim().to_string();
                self.admin_state.pilot_sensors_records.clear();
                self.admin_state.pilot_sensors_updated_at = None;
                self.request_admin_pilot_sensors(effs);
                self.render_current_route(effs, "none");
            }
            Action::AdminPilotRefreshSensors => {
                self.request_admin_pilot_sensors(effs);
                self.render_current_route(effs, "none");
            }
            Action::AdminPilotSave => {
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
            Action::AdminPilotRemove => {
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
            Action::AdminToggleSb => {
                self.toggle_admin_sidebar(effs);
            }
            Action::AdminToggleDrawer => {
                self.admin_state.drawer_open = !self.admin_state.drawer_open;
                self.render_current_route(effs, "none");
            }
            Action::AdminCloseDrawer => {
                self.admin_state.drawer_open = false;
                self.render_current_route(effs, "none");
            }
            Action::AdminTheme => {
                self.toggle_theme(effs);
            }
            Action::AdminOpenClass => {
                let cid = data["class"].as_str().unwrap_or("").to_string();
                if !cid.is_empty() {
                    // Accordéon : seule la classe demandée reste ouverte.
                    self.admin_state.open_classes = vec![cid.clone()];
                    let mp = self.class_manifest_path(&cid);
                    if self.get_doc(&mp).is_none() {
                        self.failed_paths.remove(&Self::canonical_path(&mp));
                        self.queue_fetch(effs, &mp, false);
                    }
                }
                self.admin_state.tab = "pilotage".into();
                self.current_route = Route::Admin { tab: "pilotage".into(), query: BTreeMap::new() };
                self.current_hash = "#/pilotage".into();
                effs.push(json!({ "type": "set-hash", "hash": "#/pilotage", "silent": true }));
                self.render_current_route(effs, "none");
            }
            Action::AdminTreeClass => {
                let cid = data["class"].as_str().unwrap_or("").to_string();
                if cid.is_empty() {
                    return;
                }
                if let Some(pos) = self.admin_state.open_classes.iter().position(|x| x == &cid) {
                    self.admin_state.open_classes.remove(pos);
                } else {
                    // Accordéon hors recherche : ouvrir une classe referme les autres.
                    if self.admin_state.tree_search.trim().is_empty() {
                        self.admin_state.open_classes.clear();
                    }
                    self.admin_state.open_classes.push(cid.clone());
                    let mp = self.class_manifest_path(&cid);
                    if self.get_doc(&mp).is_none() {
                        // Un échec antérieur ne doit pas bloquer un nouvel essai explicite.
                        self.failed_paths.remove(&Self::canonical_path(&mp));
                        self.queue_fetch(effs, &mp, false);
                    }
                }
                self.render_current_route(effs, "none");
            }
            Action::AdminTreeCh => {
                let cid = data["class"].as_str().unwrap_or("").to_string();
                let chid = data["ch"].as_str().unwrap_or("").to_string();
                if cid.is_empty() || chid.is_empty() {
                    return;
                }
                let man_path = format!("data/{cid}/{chid}/manifest.json");
                if self.get_doc(&man_path).is_none() {
                    self.failed_paths.remove(&Self::canonical_path(&man_path));
                    self.queue_fetch(effs, &man_path, false);
                }
                self.admin_state.selected_manifest = self.admin_chapter_detail(&cid, &chid);
                self.admin_state.selected_chapter = Some((cid, chid));
                self.render_current_route(effs, "none");
            }
            Action::AdminTreeSearch => {
                self.admin_state.tree_search = value.to_string();
                self.render_current_route(effs, "none");
            }
            Action::AdminRunAudit => {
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
                        audit_classes_local(&self.classes, &cache, &self.store.live_overrides());
                    effs.push(json!({ "type": "toast", "message": "Audit complet terminé", "tone": "ok" }));
                    self.render_current_route(effs, "none");
                }
            }
            Action::AdminOvDel => {
                let p = data["path"].as_str().unwrap_or("");
                let mut oe = self.store.remove_override(p, self.now_ms);
                effs.append(&mut oe);
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(json!({ "type": "toast", "message": "Publication supprimée", "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            Action::AdminOvClear => {
                let mut oe = self.store.clear_overrides(self.now_ms);
                effs.append(&mut oe);
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(json!({ "type": "toast", "message": "Toutes les publications annulées", "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            Action::AdminUsersSearch => {
                self.admin_state.user_search = value.to_string();
                self.render_current_route(effs, "none");
            }
            Action::AdminUsersRole => {
                self.admin_state.user_role_filter = data["role"].as_str().unwrap_or("all").to_string();
                self.render_current_route(effs, "none");
            }
            Action::AdminUsersClass => {
                self.admin_state.user_class_filter = value.to_string();
                self.render_current_route(effs, "none");
            }
            Action::AdminUsersSort => {
                self.admin_state.user_sort_key = value.to_string();
                self.admin_state.user_sort_dir = if value == "name" { "asc".into() } else { "desc".into() };
                self.render_current_route(effs, "none");
            }
            Action::AdminUserStatus => {
                let id = data["id"].as_str().unwrap_or("");
                let status = data["status"].as_str().unwrap_or("approved");
                if let Some(arr) = self.store.users.as_array_mut() {
                    for u in arr.iter_mut() {
                        if u["id"].as_str() == Some(id)
                            && let Some(m) = u.as_object_mut() {
                                m.insert("status".into(), json!(status));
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
            Action::AdminOpenUserConfig => {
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
                let rows = unified["rows"].as_array().map(Vec::as_slice).unwrap_or_default();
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
            Action::AdminUserConfigSave => {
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
            Action::AdminUserSetPassword => {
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
            Action::AdminOpenPortfolio => {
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
                self.queue_portfolio_investigation(effs);
                if sid != "__local__" {
                    effs.push(json!({ "type": "admin-fetch-student-detail", "studentId": sid }));
                }
                self.push_admin_portfolio_modal(effs);
            }
            Action::AdminPfRefresh => {
                if let Some(sid) = self.admin_state.portfolio_student_id.clone().filter(|s| s != "__local__") {
                    self.admin_state.portfolio_loading = true;
                    self.admin_state.portfolio_error = None;
                    effs.push(json!({ "type": "admin-fetch-student-detail", "studentId": sid }));
                    self.push_admin_portfolio_modal(effs);
                }
            }
            Action::AdminPfTab => {
                self.admin_state.portfolio_tab = data["tab"].as_str().unwrap_or("cours").to_string();
                self.push_admin_portfolio_modal(effs);
            }
            Action::AdminPfCh => {
                self.admin_state.portfolio_chapter_key = data["key"].as_str().map(str::to_string);
                self.admin_state.portfolio_tab = "cours".to_string();
                self.queue_portfolio_investigation(effs);
                self.push_admin_portfolio_modal(effs);
            }
            Action::AdminPfCopyReport => {
                let (cache, extra) = self.portfolio_context();
                if let Some(pf) = crate::views::admin_portfolio::compute_active_portfolio(
                    &self.admin_state, &self.store, &cache, &extra, self.now_ms,
                ) {
                    let text = pf["reportText"].as_str().unwrap_or("");
                    if !text.is_empty() {
                        effs.push(json!({ "type": "copy-text", "text": text }));
                        effs.push(json!({ "type": "toast", "message": "Relevé copié dans le presse-papiers", "tone": "ok" }));
                    }
                }
            }
            Action::AdminPfNotify => {
                let sid = data["student"].as_str().unwrap_or("");
                let name = data["name"].as_str().unwrap_or("Élève");
                let cid = data["class"].as_str().unwrap_or("");
                let body = format!(
                    r##"<form {act_send} class="adm-cfg-form">
                      <input type="hidden" name="targetStudent" value="{sid}" />
                      <input type="hidden" name="classId" value="{cid}" />
                      <label class="fld">Titre<input class="inp" name="title" maxlength="90" value="Suivi de votre progression" required /></label>
                      <label class="fld">Message<textarea class="inp" name="body" rows="4" maxlength="260" placeholder="Votre professeur vous adresse un message…" required></textarea></label>
                      <label class="fld">Priorité<select class="inp" name="priority"><option value="normal">Normale</option><option value="high">Prioritaire</option></select></label>
                      <div class="adm-modal-actions"><button type="button" class="btn" {act_close}>Annuler</button><button class="btn primary" type="submit">Envoyer à {name}</button></div>
                    </form>"##,
                    act_send = data_action(Action::AdminSendNotif),
                    act_close = data_action(Action::ModalClose),
                    sid = esc_attr(sid),
                    cid = esc_attr(cid),
                    name = esc(name),
                );
                effs.push(json!({ "type": "modal", "open": true, "wide": false, "portfolio": false, "title": "Écrire à l’élève", "subtitle": name, "body": body, "footer": "" }));
            }
            Action::AdminUserDel => {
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
            Action::AdminAddUserModal => {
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
                    r##"<form id="adm-new-user" {act_sub} class="adm-cfg-form">
                      <label class="fld">Nom complet<input class="inp" name="name" required placeholder="Ex. Nadia Bennani" /></label>
                      <label class="fld">Téléphone<input class="inp" name="phone" placeholder="06 00 00 00 00" /></label>
                      <div class="adm-cfg-grid">
                        <label class="fld">Classe<select class="inp" name="classId">{cls_opts}</select></label>
                        <label class="fld">Rôle<select class="inp" name="role"><option value="student">Élève</option><option value="prof">Professeur</option></select></label>
                      </div>
                      <div class="row" style="margin-top:16px">
                        <button type="button" class="btn" {act_close}>Annuler</button>
                        <button type="submit" class="btn primary">Créer</button>
                      </div>
                    </form>"##,
                    act_sub = data_action(Action::AdminAddUserSubmit),
                    act_close = data_action(Action::ModalClose),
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
            Action::AdminAddUserSubmit => {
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
            Action::AdminFreeMode => {
                effs.push(self.store.set_config_free_mode(checked));
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(self.store.push_activity("free-mode", if checked { "Mode libre global activé" } else { "Mode libre global désactivé" }, "admin", self.now_ms));
                self.render_current_route(effs, "none");
            }
            Action::AdminNotifSubtab => {
                self.admin_state.notif_subtab = data["sub"].as_str().unwrap_or("send").to_string();
                self.render_current_route(effs, "none");
            }
            Action::AdminNotifClearTarget => {
                self.admin_state.notif_target_student.clear();
                self.admin_state.notif_target_student_name.clear();
                self.render_current_route(effs, "none");
            }
            Action::AdminNotifReuse => {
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
            Action::AdminSendNotif => {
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
            Action::AdminClearNotif => {
                effs.push(self.store.clear_config_announcement());
                effs.push(json!({ "type": "cloud-push-now" }));
                effs.push(self.store.push_activity("announcement", "Annonce active effacée", "admin", self.now_ms));
                effs.push(json!({ "type": "toast", "message": "Annonce effacée", "tone": "ok" }));
                self.render_current_route(effs, "none");
            }
            Action::AdminUnlockCh => {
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
            Action::AdminJournalFilter => {
                self.admin_state.journal_filter = data["af"].as_str().unwrap_or("all").to_string();
                self.render_current_route(effs, "none");
            }
            other => self.handle_studio_action(other, data, value, effs),
        }
    }
}
