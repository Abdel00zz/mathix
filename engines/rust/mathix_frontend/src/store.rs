//! Client-side state store (localStorage namespaces, progressive unlock, CRDT merge, backup/restore).

use serde_json::{json, Map, Value};

pub const KEY_PROFILE: &str = "mathplus:profile";
pub const KEY_REVISION: &str = "mathplus:progress:revision";
pub const KEY_QUIZ: &str = "mathplus:progress:quiz";
pub const KEY_EXERCISES: &str = "mathplus:progress:exercises";
pub const KEY_CORE: &str = "mathplus:progress:core";
pub const KEY_OVERRIDES: &str = "mathplus:overrides";
pub const KEY_CONFIG: &str = "mathplus:config";
pub const KEY_USERS: &str = "mathplus:admin:users";
pub const KEY_ACTIVITY: &str = "mathplus:activity";
pub const KEY_HISTORY: &str = "mathplus:studio:history";
pub const KEY_SB_COLLAPSED: &str = "mathplus:sb-collapsed";
pub const KEY_MUTED: &str = "mathplus:muted";
pub const KEY_GOOGLE_USER: &str = "mathplus:google-user";
pub const KEY_STUDENT_USER: &str = "mathplus:student-user";
pub const KEY_GUEST_QUOTA: &str = "mathplus:guest-quota";

pub const QUIZ_UNLOCK_THRESHOLD: u64 = 10;
pub const EXERCISE_UNLOCK_THRESHOLD: u64 = 15;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GuestClassQuota {
    pub claimed_ch_id: Option<String>,
    pub claimed_ch_title: Option<String>,
    pub total_claimed_classes: usize,
}

/// Relation entre une publication Studio et la version déployée de son fichier source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OverrideSource {
    /// Le fichier déployé est celui sur lequel la publication a été faite.
    InSync,
    /// Le fichier déployé a été modifié (dans le dossier) depuis la publication : conflit à arbitrer.
    Drifted,
    /// Le fichier déployé contient déjà le contenu publié.
    Merged,
}

pub struct Store {
    pub profile: Value,
    pub revision: Value,
    pub quiz: Value,
    pub exercises: Value,
    pub core: Value,
    pub overrides: Value,
    pub config: Value,
    pub users: Value,
    pub activity: Value,
    pub history: Value,
    pub students_summary: Value,
    pub google_user: Option<Value>,
    pub student_user: Option<Value>,
    pub guest_quota: Value,
    pub muted: bool,
    pub sb_collapsed: Option<bool>,
    pub admin_authed: bool,
    /// Empreintes (FNV-1a 64) des documents de base déployés, indexées par chemin canonique.
    /// Non persistées : alimentées à chaque `fetch-result` pour détecter la dérive
    /// entre une publication Studio et la version déployée du fichier source.
    pub base_hashes: std::collections::BTreeMap<String, String>,
    /// Horloge de la dernière opération (ms), pour les calculs dépendants du temps (rétention).
    pub clock_ms: u64,
}

impl Default for Store {
    fn default() -> Self {
        Self::new()
    }
}

impl Store {
    pub fn new() -> Self {
        Self {
            profile: json!({
                "classId": null,
                "theme": "auto",
                "lang": "fr",
                "palette": "quizlet",
                "paletteVer": 2,
                "firstName": "",
                "lastName": "",
                "phone": "",
                "school": "",
                "freeMode": false
            }),
            revision: json!({}),
            quiz: json!({}),
            exercises: json!({}),
            core: json!({}),
            overrides: json!({}),
            config: json!({}),
            users: default_users(),
            activity: json!([]),
            history: json!({}),
            students_summary: json!([]),
            google_user: None,
            student_user: None,
            guest_quota: json!({ "v": 1, "chapters": {} }),
            muted: false,
            sb_collapsed: None,
            admin_authed: false,
            base_hashes: std::collections::BTreeMap::new(),
            clock_ms: 0,
        }
    }

    pub fn load_from_storage(&mut self, storage: &Value, _session: &Value) -> bool {
        let mut migrated = false;
        if let Some(s) = storage.get(KEY_PROFILE).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() {
                    migrated = v.get("paletteVer").and_then(Value::as_u64) != Some(2);
                    self.profile = merge_profile_defaults(v);
                }
        if let Some(s) = storage.get(KEY_REVISION).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() { self.revision = v; }
        if let Some(s) = storage.get(KEY_QUIZ).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() { self.quiz = v; }
        if let Some(s) = storage.get(KEY_EXERCISES).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() { self.exercises = v; }
        if let Some(s) = storage.get(KEY_CORE).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() { self.core = v; }
        if let Some(s) = storage.get(KEY_OVERRIDES).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() { self.overrides = v; }
        if let Some(s) = storage.get(KEY_CONFIG).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() { self.config = v; }
        if let Some(s) = storage.get(KEY_USERS).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_array() { self.users = v; }
        if let Some(s) = storage.get(KEY_ACTIVITY).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_array() { self.activity = v; }
        if let Some(s) = storage.get(KEY_HISTORY).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() { self.history = v; }
        if let Some(s) = storage.get(KEY_MUTED).and_then(Value::as_str) {
            self.muted = s == "1" || s == "true";
        }
        if let Some(s) = storage.get(KEY_SB_COLLAPSED).and_then(Value::as_str) {
            self.sb_collapsed = Some(s == "1" || s == "true");
        }
        if let Some(s) = storage.get(KEY_GOOGLE_USER).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.get("uid").and_then(Value::as_str).map(|u| !u.is_empty()).unwrap_or(false) {
                    self.google_user = Some(v);
                }
        if let Some(s) = storage.get(KEY_STUDENT_USER).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.get("uid").and_then(Value::as_str).map(|u| !u.is_empty()).unwrap_or(false) {
                    self.student_user = Some(v);
                }
        if let Some(s) = storage.get(KEY_GUEST_QUOTA).and_then(Value::as_str)
            && let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() {
                    self.guest_quota = normalize_guest_quota(v);
                }
        migrated
    }

    pub fn apply_storage_sync(&mut self, key: &str, raw_val: Option<&str>) {
        if key == KEY_GOOGLE_USER {
            self.google_user = raw_val
                .and_then(|s| serde_json::from_str::<Value>(s).ok())
                .filter(|v| v.get("uid").and_then(Value::as_str).map(|u| !u.is_empty()).unwrap_or(false));
            return;
        }
        if key == KEY_STUDENT_USER {
            self.student_user = raw_val
                .and_then(|s| serde_json::from_str::<Value>(s).ok())
                .filter(|v| v.get("uid").and_then(Value::as_str).map(|u| !u.is_empty()).unwrap_or(false));
            return;
        }
        let Some(s) = raw_val else { return };
        match key {
            KEY_PROFILE => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_object() { self.profile = merge_profile_defaults(v); },
            KEY_REVISION => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_object() { self.revision = v; },
            KEY_QUIZ => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_object() { self.quiz = v; },
            KEY_EXERCISES => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_object() { self.exercises = v; },
            KEY_CORE => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_object() { self.core = v; },
            KEY_OVERRIDES => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_object() { self.overrides = merge_overrides(&self.overrides, &v); },
            KEY_CONFIG => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_object() { self.config = v; },
            KEY_USERS => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_array() { self.users = v; },
            KEY_ACTIVITY => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_array() { self.activity = v; },
            KEY_HISTORY => if let Ok(v) = serde_json::from_str::<Value>(s) && v.is_object() { self.history = v; },
            KEY_GUEST_QUOTA => if let Ok(v) = serde_json::from_str::<Value>(s)
                && v.is_object() {
                    merge_guest_quota(&mut self.guest_quota, &normalize_guest_quota(v));
                },
            _ => {}
        }
    }

    pub fn class_id(&self) -> Option<&str> {
        self.profile.get("classId").and_then(Value::as_str).filter(|s| !s.is_empty())
    }

    pub fn theme(&self) -> &str {
        self.profile.get("theme").and_then(Value::as_str).unwrap_or("auto")
    }

    pub fn lang(&self) -> &str {
        match self.profile.get("lang").and_then(Value::as_str) {
            Some("ar") => "ar",
            _ => "fr",
        }
    }

    pub fn is_ar(&self) -> bool {
        self.lang() == "ar"
    }

    pub fn palette(&self) -> &str {
        self.profile.get("palette").and_then(Value::as_str).unwrap_or("quizlet")
    }

    pub fn first_name(&self) -> &str {
        self.profile.get("firstName").and_then(Value::as_str).unwrap_or("")
    }

    pub fn free_mode(&self) -> bool {
        self.profile.get("freeMode").and_then(Value::as_bool).unwrap_or(false)
            || self.config.get("freeMode").and_then(Value::as_bool).unwrap_or(false)
    }

    pub fn set_config_free_mode(&mut self, enabled: bool) -> Value {
        if let Some(m) = self.config.as_object_mut() {
            m.insert("freeMode".into(), json!(enabled));
        }
        storage_effect(KEY_CONFIG, &self.config)
    }

    pub fn set_config_unlock_chapter(&mut self, class_id: &str, chapter_id: &str) -> Value {
        let k = Self::chap_key(class_id, chapter_id);
        let unlocked = ensure_obj(&mut self.config, "unlockedChapters");
        if let Some(m) = unlocked.as_object_mut() {
            m.insert(k, json!(true));
        }
        storage_effect(KEY_CONFIG, &self.config)
    }

    pub fn is_config_chapter_unlocked(&self, class_id: &str, chapter_id: &str) -> bool {
        let k = Self::chap_key(class_id, chapter_id);
        self.config
            .get("unlockedChapters")
            .and_then(|u| u.get(&k))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    /// Diffuse une annonce / notification native Admin → Élèves (stockée dans `config.announcement`
    /// et historisée dans `config.announcementHistory`, 50 dernières).
    pub fn set_config_announcement(
        &mut self,
        title: &str,
        body: &str,
        class_id: &str,
        url: &str,
        now_ms: u64,
    ) -> Value {
        self.set_config_announcement_ext(title, body, class_id, "", "high", url, now_ms)
    }

    pub fn set_config_announcement_ext(
        &mut self,
        title: &str,
        body: &str,
        class_id: &str,
        target_student: &str,
        priority: &str,
        url: &str,
        now_ms: u64,
    ) -> Value {
        if !self.config.is_object() {
            self.config = json!({});
        }
        let id = format!("ntf-{now_ms}");
        let prio = if priority == "normal" { "normal" } else { "high" };
        let entry = json!({
            "id": id,
            "title": title.trim(),
            "body": body.trim(),
            "classId": class_id.trim(),
            "targetStudent": target_student.trim(),
            "priority": prio,
            "url": url.trim(),
            "sentAt": now_ms,
        });
        if let Some(m) = self.config.as_object_mut() {
            m.insert("announcement".into(), entry.clone());
            let mut hist = m
                .get("announcementHistory")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            hist.insert(0, entry);
            if hist.len() > 50 {
                hist.truncate(50);
            }
            m.insert("announcementHistory".into(), Value::Array(hist));
        }
        storage_effect(KEY_CONFIG, &self.config)
    }

    pub fn announcement_history(&self) -> Vec<Value> {
        self.config
            .get("announcementHistory")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default()
    }

    pub fn clear_config_announcement(&mut self) -> Value {
        if let Some(m) = self.config.as_object_mut() {
            m.insert("announcement".into(), Value::Null);
        }
        storage_effect(KEY_CONFIG, &self.config)
    }

    /// Définit ou retire le chapitre piloté (en cours en classe) pour une classe donnée.
    pub fn set_config_pilot(&mut self, class_id: &str, pilot: Value) -> Value {
        if !self.config.is_object() {
            self.config = json!({});
        }
        let pil = ensure_obj(&mut self.config, "pilotage");
        if let Some(m) = pil.as_object_mut() {
            m.insert(class_id.to_string(), pilot);
        }
        storage_effect(KEY_CONFIG, &self.config)
    }

    pub fn remove_config_pilot(&mut self, class_id: &str) -> Value {
        if !self.config.is_object() {
            self.config = json!({});
        }
        let pil = ensure_obj(&mut self.config, "pilotage");
        if let Some(m) = pil.as_object_mut() {
            m.insert(class_id.to_string(), Value::Null);
        }
        storage_effect(KEY_CONFIG, &self.config)
    }

    pub fn class_pilot(&self, class_id: &str) -> Option<&Value> {
        self.config
            .get("pilotage")
            .and_then(|p| p.get(class_id))
            .filter(|v| v.is_object() && v.get("chapterId").and_then(Value::as_str).map(|s| !s.is_empty()).unwrap_or(false))
    }

    /// Retourne l'annonce active ciblant l'élève courant (toutes classes, classe ou élève précis).
    pub fn active_announcement_for_student(&self) -> Option<&Value> {
        let ann = self.config.get("announcement").filter(|v| v.is_object())?;
        let id = ann.get("id").and_then(Value::as_str).unwrap_or("").trim();
        let body = ann.get("body").and_then(Value::as_str).unwrap_or("").trim();
        let title = ann.get("title").and_then(Value::as_str).unwrap_or("").trim();
        if id.is_empty() || (title.is_empty() && body.is_empty()) {
            return None;
        }
        let target_st = ann.get("targetStudent").and_then(Value::as_str).unwrap_or("").trim();
        if !target_st.is_empty() {
            let my_uid = self
                .active_user()
                .and_then(|u| u.get("uid"))
                .and_then(Value::as_str)
                .unwrap_or("");
            if my_uid != target_st {
                return None;
            }
        }
        let target_cls = ann.get("classId").and_then(Value::as_str).unwrap_or("").trim();
        if !target_cls.is_empty() {
            let cur_cls = self.class_id().unwrap_or("");
            if !cur_cls.is_empty() && cur_cls != target_cls {
                return None;
            }
        }
        Some(ann)
    }

    pub fn active_user(&self) -> Option<&Value> {
        self.google_user.as_ref().or(self.student_user.as_ref())
    }

    pub fn is_authenticated(&self) -> bool {
        self.active_user().is_some()
    }

    /// Trouve un chapitre par son identifiant dans le manifeste de classe.
    pub fn find_chapter<'a>(class_doc: &'a Value, chapter_id: &str) -> Option<&'a Value> {
        class_doc
            .get("chapters")
            .and_then(Value::as_array)?
            .iter()
            .find(|ch| ch.get("id").and_then(Value::as_str) == Some(chapter_id))
    }

    fn infer_guest_chapter_from_progress(
        &self,
        class_id: &str,
        class_doc: Option<&Value>,
    ) -> Option<String> {
        let prefix = format!("{class_id}::");
        let mut best: Option<(u64, String)> = None;
        let mut consider = |ch_id: &str, ts: u64| {
            if ch_id.is_empty() {
                return;
            }
            if let Some(doc) = class_doc
                && Self::find_chapter(doc, ch_id).is_none() {
                    return;
                }
            let rank = if ts == 0 { u64::MAX } else { ts };
            match &best {
                None => best = Some((rank, ch_id.to_string())),
                Some((b_rank, b_id)) => {
                    if rank < *b_rank || (rank == *b_rank && ch_id < b_id.as_str()) {
                        best = Some((rank, ch_id.to_string()));
                    }
                }
            }
        };

        if let Some(map) = self.revision.as_object() {
            for (k, v) in map {
                if let Some(ch_id) = k.strip_prefix(&prefix) {
                    let pct = v.get("pct").and_then(Value::as_u64).unwrap_or(0);
                    let has_sheets = v
                        .get("sheets")
                        .and_then(Value::as_object)
                        .map(|m| !m.is_empty())
                        .unwrap_or(false);
                    if pct > 0 || has_sheets {
                        let ts = v.get("lastAt").and_then(Value::as_u64).unwrap_or(0);
                        consider(ch_id, ts);
                    }
                }
            }
        }
        if let Some(map) = self.quiz.as_object() {
            for (k, v) in map {
                if let Some(ch_id) = k.strip_prefix(&prefix) {
                    let att = v.get("attempts").and_then(Value::as_u64).unwrap_or(0);
                    let best_p = v.get("bestPct").and_then(Value::as_u64).unwrap_or(0);
                    let ans_p = v.get("answeredPct").and_then(Value::as_u64).unwrap_or(0);
                    if att > 0 || best_p > 0 || ans_p > 0 {
                        let ts = v.get("lastAt").and_then(Value::as_u64).unwrap_or(0);
                        consider(ch_id, ts);
                    }
                }
            }
        }
        if let Some(map) = self.exercises.as_object() {
            for (k, v) in map {
                if let Some(ch_id) = k.strip_prefix(&prefix)
                    && let Some(exs) = v.as_object()
                        && !exs.is_empty() {
                            let ts = exs
                                .values()
                                .filter_map(|e| e.get("lastAt").and_then(Value::as_u64))
                                .filter(|t| *t > 0)
                                .min()
                                .unwrap_or(0);
                            consider(ch_id, ts);
                        }
            }
        }
        best.map(|(_, id)| id)
    }

    /// Retourne le chapitre actif (unique) choisi en mode « Accès sans compte » pour cette classe.
    /// Tant qu'aucun chapitre n'est ouvert dans cette classe, renvoie `None` (libre choix parmi tous les chapitres).
    pub fn guest_claimed_chapter(
        &self,
        class_id: &str,
        class_doc: Option<&Value>,
    ) -> Option<String> {
        if class_id.trim().is_empty() {
            return None;
        }
        if let Some(ch_id) = self
            .guest_quota
            .get("chapters")
            .and_then(|c| c.get(class_id))
            .and_then(|e| e.get("chapterId"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        {
            if let Some(doc) = class_doc {
                if Self::find_chapter(doc, ch_id).is_some() {
                    return Some(ch_id.to_string());
                }
            } else {
                return Some(ch_id.to_string());
            }
        }
        self.infer_guest_chapter_from_progress(class_id, class_doc)
    }

    pub fn guest_total_claimed_classes(&self) -> usize {
        self.guest_quota
            .get("chapters")
            .and_then(Value::as_object)
            .map(|m| {
                m.values()
                    .filter(|e| {
                        e.get("chapterId")
                            .and_then(Value::as_str)
                            .map(|s| !s.is_empty())
                            .unwrap_or(false)
                    })
                    .count()
            })
            .unwrap_or(0)
    }

    /// Synthèse du quota invité pour une classe donnée (chapitre actif, titre).
    pub fn guest_class_quota(&self, class_id: &str, class_doc: &Value) -> GuestClassQuota {
        let claimed_ch_id = self.guest_claimed_chapter(class_id, Some(class_doc));
        let claimed_ch_title = claimed_ch_id.as_deref().and_then(|cid| {
            Self::find_chapter(class_doc, cid)
                .and_then(|ch| ch.get("title"))
                .and_then(Value::as_str)
                .map(|s| s.to_string())
        });
        GuestClassQuota {
            claimed_ch_id,
            claimed_ch_title,
            total_claimed_classes: self.guest_total_claimed_classes(),
        }
    }

    /// Enregistre le choix du chapitre offert (max 1 par classe) en mode « Accès sans compte ».
    /// Renvoie `(effet_stockage, nouvellement_activé)`.
    pub fn claim_guest_chapter(
        &mut self,
        class_id: &str,
        chapter_id: &str,
        class_doc: Option<&Value>,
        now_ms: u64,
    ) -> (Option<Value>, bool) {
        if self.is_authenticated() || class_id.trim().is_empty() || chapter_id.trim().is_empty() {
            return (None, false);
        }
        if let Some(doc) = class_doc
            && Self::find_chapter(doc, chapter_id).is_none() {
                return (None, false);
            }
        let stored_valid = self
            .guest_quota
            .get("chapters")
            .and_then(|c| c.get(class_id))
            .and_then(|e| e.get("chapterId"))
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .filter(|cid| {
                class_doc
                    .map(|doc| Self::find_chapter(doc, cid).is_some())
                    .unwrap_or(true)
            })
            .map(|s| s.to_string());
        if stored_valid.is_some() {
            return (None, false);
        }
        let inferred = self.infer_guest_chapter_from_progress(class_id, class_doc);
        let newly_claimed = match inferred.as_deref() {
            Some(inf) if inf != chapter_id => return (None, false),
            Some(_) => false,
            None => true,
        };
        if !self.guest_quota.is_object() {
            self.guest_quota = json!({ "v": 1, "chapters": {} });
        }
        let chapters_map = ensure_obj(&mut self.guest_quota, "chapters");
        if let Some(m) = chapters_map.as_object_mut() {
            m.insert(
                class_id.to_string(),
                json!({
                    "chapterId": chapter_id,
                    "claimedAt": now_ms
                }),
            );
        }
        (Some(storage_effect(KEY_GUEST_QUOTA, &self.guest_quota)), newly_claimed)
    }

    pub fn is_guest_chapter_allowed(
        &self,
        class_id: &str,
        class_doc: Option<&Value>,
        chapter_id: &str,
    ) -> bool {
        if self.is_authenticated() {
            return true;
        }
        if class_id.trim().is_empty() || chapter_id.trim().is_empty() {
            return false;
        }
        if let Some(doc) = class_doc
            && Self::find_chapter(doc, chapter_id).is_none() {
                return false;
            }
        match self.guest_claimed_chapter(class_id, class_doc) {
            None => true,
            Some(claimed) => claimed == chapter_id,
        }
    }

    fn norm_guest_path(p: &str) -> &str {
        p.trim().trim_start_matches("./").trim_start_matches('/')
    }

    pub fn is_guest_allowed_revision(
        &self,
        class_id: &str,
        class_doc: &Value,
        chapter_id: &str,
        sheet_path: &str,
    ) -> bool {
        if self.is_authenticated() {
            return true;
        }
        if !self.is_guest_chapter_allowed(class_id, Some(class_doc), chapter_id) {
            return false;
        }
        let target = Self::norm_guest_path(sheet_path);
        if target.is_empty() {
            return false;
        }
        Self::find_chapter(class_doc, chapter_id)
            .and_then(|ch| ch.get("revisions"))
            .and_then(Value::as_array)
            .map(|revs| {
                revs.iter().any(|r| {
                    r.get("path")
                        .and_then(Value::as_str)
                        .map(|p| Self::norm_guest_path(p) == target)
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    }

    pub fn is_guest_allowed_quiz(
        &self,
        class_id: &str,
        class_doc: &Value,
        chapter_id: &str,
        quiz_path: &str,
    ) -> bool {
        if self.is_authenticated() {
            return true;
        }
        if !self.is_guest_chapter_allowed(class_id, Some(class_doc), chapter_id) {
            return false;
        }
        let target = Self::norm_guest_path(quiz_path);
        if target.is_empty() {
            return false;
        }
        Self::find_chapter(class_doc, chapter_id)
            .and_then(|ch| ch.get("quizzes"))
            .and_then(Value::as_array)
            .map(|qs| {
                qs.iter().any(|q| {
                    q.get("path")
                        .and_then(Value::as_str)
                        .map(|p| Self::norm_guest_path(p) == target)
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    }

    pub fn is_guest_allowed_exercise_chapter(
        &self,
        class_id: &str,
        class_doc: &Value,
        chapter_id: &str,
    ) -> bool {
        if self.is_authenticated() {
            return true;
        }
        if !self.is_guest_chapter_allowed(class_id, Some(class_doc), chapter_id) {
            return false;
        }
        Self::find_chapter(class_doc, chapter_id)
            .map(|ch| ch.get("hasExercises").and_then(Value::as_bool).unwrap_or(true))
            .unwrap_or(false)
    }

    pub fn is_guest_allowed_exercise_path(&self, ex_manifest: &Value, ex_path: &str) -> bool {
        if self.is_authenticated() {
            return true;
        }
        let target = Self::norm_guest_path(ex_path);
        if target.is_empty() {
            return false;
        }
        ex_manifest
            .get("exercises")
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter().any(|ex| {
                    ex.get("path")
                        .and_then(Value::as_str)
                        .map(|p| Self::norm_guest_path(p) == target)
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false)
    }

    pub fn set_google_user(&mut self, user: Option<Value>) -> Vec<Value> {
        let valid_user = user.filter(|u| {
            u.get("uid")
                .and_then(Value::as_str)
                .map(|s| !s.is_empty())
                .unwrap_or(false)
        });
        let mut effs = Vec::new();
        if let Some(ref u) = valid_user {
            let cur_fn = self.first_name().trim().to_string();
            let cur_ln = self.profile.get("lastName").and_then(Value::as_str).unwrap_or("").trim().to_string();
            if cur_fn.is_empty() && cur_ln.is_empty()
                && let Some(dn) = u.get("displayName").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
                    let mut parts = dn.split_whitespace();
                    let first = parts.next().unwrap_or("");
                    let rest: String = parts.collect::<Vec<_>>().join(" ");
                    if let Some(m) = self.profile.as_object_mut() {
                        m.insert("firstName".into(), json!(first));
                        if !rest.is_empty() {
                            m.insert("lastName".into(), json!(rest));
                        }
                    }
                    effs.push(storage_effect(KEY_PROFILE, &self.profile));
                }
        }
        self.google_user = valid_user;
        effs
    }

    pub fn set_student_user(&mut self, user: Option<Value>) -> Vec<Value> {
        let valid_user = user.filter(|u| {
            u.get("uid")
                .and_then(Value::as_str)
                .map(|s| !s.is_empty())
                .unwrap_or(false)
        });
        let mut effs = Vec::new();
        if let Some(ref u) = valid_user {
            let serialized = u.to_string();
            effs.push(storage_str_effect(KEY_STUDENT_USER, Some(&serialized), false));
            let mut prof_changed = false;
            if let Some(m) = self.profile.as_object_mut() {
                if let Some(fn_s) = u.get("firstName").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
                    && m.get("firstName").and_then(Value::as_str).unwrap_or("").trim().is_empty() {
                        m.insert("firstName".into(), json!(fn_s));
                        prof_changed = true;
                    }
                if let Some(ln_s) = u.get("lastName").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
                    && m.get("lastName").and_then(Value::as_str).unwrap_or("").trim().is_empty() {
                        m.insert("lastName".into(), json!(ln_s));
                        prof_changed = true;
                    }
                if let Some(ph_s) = u.get("phone").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty())
                    && m.get("phone").and_then(Value::as_str).unwrap_or("") != ph_s {
                        m.insert("phone".into(), json!(ph_s));
                        prof_changed = true;
                    }
                if m.get("authProvider").and_then(Value::as_str) != Some("phone") {
                    m.insert("authProvider".into(), json!("phone"));
                    prof_changed = true;
                }
            }
            if prof_changed {
                effs.push(storage_effect(KEY_PROFILE, &self.profile));
            }
        } else if self.student_user.is_some() {
            effs.push(storage_str_effect(KEY_STUDENT_USER, None, false));
        }
        self.student_user = valid_user;
        effs
    }

    pub fn apply_cloud_student(&mut self, payload: &Value) -> (bool, Vec<Value>) {
        let mut changed = false;
        let mut effs = Vec::new();

        if let Some(ov) = payload.get("overrides").filter(|v| v.is_object())
            && self.overrides != *ov {
                self.overrides = ov.clone();
                effs.push(storage_effect_cloud(KEY_OVERRIDES, &self.overrides));
                changed = true;
            }

        if let Some(cfg) = payload.get("config").filter(|v| v.is_object()) {
            if self.config != *cfg {
                self.config = cfg.clone();
                effs.push(storage_effect_cloud(KEY_CONFIG, &self.config));
                changed = true;
            }
            if let Some(unlocked) = cfg.get("unlockedChapters").and_then(Value::as_object) {
                for (chap_key, flag) in unlocked {
                    if flag.as_bool() == Some(true)
                        && let Some((cid, chid)) = chap_key.split_once("::") {
                            if self.mark_sticky(cid, chid, "quiz").is_some() {
                                changed = true;
                            }
                            if self.mark_sticky(cid, chid, "exercises").is_some() {
                                changed = true;
                            }
                        }
                }
                if changed {
                    effs.push(storage_effect_cloud(KEY_CORE, &self.core));
                }
            }
        }

        if let Some(st) = payload.get("student").filter(|v| v.is_object()) {
            if let Some(rprof) = st.get("profile").and_then(Value::as_object) {
                let mut prof_changed = false;
                if let Some(lprof) = self.profile.as_object_mut() {
                    for k in ["firstName", "lastName", "school", "phone"] {
                        let local_empty = lprof.get(k).and_then(Value::as_str).map(|s| s.trim().is_empty()).unwrap_or(true);
                        if local_empty
                            && let Some(rv) = rprof.get(k).and_then(Value::as_str).filter(|s| !s.trim().is_empty()) {
                                lprof.insert(k.to_string(), json!(rv));
                                prof_changed = true;
                            }
                    }
                    let local_cid_empty = lprof.get("classId").and_then(Value::as_str).map(|s| s.is_empty()).unwrap_or(true);
                    if local_cid_empty
                        && let Some(rcid) = rprof.get("classId").and_then(Value::as_str).filter(|s| !s.is_empty()) {
                            lprof.insert("classId".into(), json!(rcid));
                            prof_changed = true;
                        }
                }
                if prof_changed {
                    effs.push(storage_effect_cloud(KEY_PROFILE, &self.profile));
                    changed = true;
                }
            }
            // Fusion par élève : la progression du poste n'est jamais perdue. Si le serveur
            // est en retard (progression faite en invité, hors ligne ou session expirée),
            // la fusion est ré-émise comme écriture normale pour repartir vers le cloud.
            let mut merge_ns = |ns_name: &str, current: &mut Value, storage_key: &str| {
                let local_has = current.as_object().is_some_and(|m| !m.is_empty());
                match st.get(ns_name).filter(|v| v.is_object()) {
                    Some(remote) => {
                        let res = json_engine::exercise::op_merge_progress(&json!({
                            "namespace": ns_name,
                            "local": &*current,
                            "remote": remote,
                        }));
                        if let Some(merged) = res.get("merged").filter(|v| v.is_object()) {
                            let local_changed = *current != *merged;
                            if local_changed {
                                *current = merged.clone();
                                changed = true;
                            }
                            // Comparaison sur formes normalisées (la fusion complète les champs
                            // par défaut des clés présentes des deux côtés) : un état identique
                            // ne doit pas repartir en boucle vers le cloud.
                            let norm = |v: &Value| {
                                json_engine::exercise::op_merge_progress(&json!({ "namespace": ns_name, "local": v, "remote": v }))
                                    .get("merged")
                                    .cloned()
                                    .unwrap_or(Value::Null)
                            };
                            let behind = norm(merged) != norm(remote);
                            if behind {
                                effs.push(storage_effect(storage_key, current));
                            } else if local_changed {
                                effs.push(storage_effect_cloud(storage_key, current));
                            }
                        }
                    }
                    None if local_has => effs.push(storage_effect(storage_key, current)),
                    None => {}
                }
            };
            merge_ns("progress-revision", &mut self.revision, KEY_REVISION);
            merge_ns("progress-quiz", &mut self.quiz, KEY_QUIZ);
            merge_ns("progress-exercises", &mut self.exercises, KEY_EXERCISES);
            merge_ns("progress-core", &mut self.core, KEY_CORE);
        }

        (changed, effs)
    }

    pub fn apply_cloud_admin(&mut self, payload: &Value) -> (bool, Vec<Value>) {
        let mut changed = false;
        let mut effs = Vec::new();

        if let Some(ov) = payload.get("overrides").filter(|v| v.is_object()) {
            // Fusion par clé (LWW sur `publishedAt` + tombstones) : une publication locale encore
            // en file d'envoi, ou faite depuis un autre poste, n'est jamais écrasée par un pull.
            let merged = merge_overrides(&self.overrides, ov);
            if merged != self.overrides {
                self.overrides = merged;
                changed = true;
            }
            if self.overrides != *ov {
                // Le serveur est en retard sur ce poste : ré-émettre pour pousser la fusion.
                effs.push(storage_effect(KEY_OVERRIDES, &self.overrides));
            } else if changed {
                effs.push(storage_effect_cloud(KEY_OVERRIDES, &self.overrides));
            }
        }
        if let Some(cfg) = payload.get("config").filter(|v| v.is_object())
            && self.config != *cfg {
                self.config = cfg.clone();
                effs.push(storage_effect_cloud(KEY_CONFIG, &self.config));
                changed = true;
            }
        if let Some(users) = payload.get("users").and_then(Value::as_array)
            && !users.is_empty() && self.users != Value::Array(users.clone()) {
                self.users = Value::Array(users.clone());
                effs.push(storage_effect_cloud(KEY_USERS, &self.users));
                changed = true;
            }
        if let Some(hist) = payload.get("history").filter(|v| v.is_object())
            && !hist.as_object().map(|m| m.is_empty()).unwrap_or(true) && self.history != *hist {
                self.history = hist.clone();
                effs.push(storage_effect_cloud(KEY_HISTORY, &self.history));
                changed = true;
            }
        if let Some(events) = payload.get("events").and_then(Value::as_array)
            && !events.is_empty() && self.activity != Value::Array(events.clone()) {
                self.activity = Value::Array(events.clone());
                effs.push(storage_effect_cloud(KEY_ACTIVITY, &self.activity));
                changed = true;
            }
        if let Some(summary) = payload.get("studentsSummary").filter(|v| v.is_array())
            && self.students_summary != *summary {
                self.students_summary = summary.clone();
                changed = true;
            }

        (changed, effs)
    }

    pub fn set_profile_field(&mut self, key: &str, val: Value) -> Value {
        if let Some(m) = self.profile.as_object_mut() {
            m.insert(key.to_string(), val);
        }
        storage_effect(KEY_PROFILE, &self.profile)
    }

    pub fn chap_key(class_id: &str, chapter_id: &str) -> String {
        format!("{class_id}::{chapter_id}")
    }

    pub fn is_mise_a_niveau(chapter_id: &str, title: &str) -> bool {
        let id = chapter_id.to_lowercase();
        let t = title.to_lowercase();
        id.contains("mise") || id.contains("niveau") || t.contains("mise à niveau") || t.contains("mise a niveau")
    }

    pub fn revision_pct(&self, class_id: &str, chapter_id: &str, sheet_path: Option<&str>) -> u64 {
        let k = Self::chap_key(class_id, chapter_id);
        let Some(rec) = self.revision.get(&k) else { return 0 };
        let Some(sheets) = rec.get("sheets").and_then(Value::as_object) else { return 0 };
        if let Some(sp) = sheet_path {
            return sheets.get(sp).and_then(Value::as_u64).unwrap_or(0).min(100);
        }
        sheets.values().filter_map(Value::as_u64).max().unwrap_or(0).min(100)
    }

    pub fn set_revision_pct(&mut self, class_id: &str, chapter_id: &str, sheet_path: &str, pct: u64, now: u64) -> Vec<Value> {
        let k = Self::chap_key(class_id, chapter_id);
        let clamped = pct.min(100);
        let prev = self.revision_pct(class_id, chapter_id, Some(sheet_path));
        if clamped <= prev {
            return Vec::new();
        }
        let rec = ensure_obj(&mut self.revision, &k);
        let sheets = ensure_obj(rec, "sheets");
        if let Some(m) = sheets.as_object_mut() {
            m.insert(sheet_path.to_string(), json!(clamped));
        }
        if let Some(m) = rec.as_object_mut() {
            m.insert("lastActiveAt".into(), json!(now));
        }
        let mut effs = vec![storage_effect(KEY_REVISION, &self.revision)];
        if clamped >= QUIZ_UNLOCK_THRESHOLD
            && let Some(e) = self.mark_sticky(class_id, chapter_id, "quiz") {
                effs.push(e);
            }
        effs
    }

    pub fn set_blank_revealed(&mut self, class_id: &str, chapter_id: &str, blank_id: &str, revealed: bool, now: u64) -> Value {
        let k = Self::chap_key(class_id, chapter_id);
        let rec = ensure_obj(&mut self.revision, &k);
        let blanks = ensure_obj(rec, "blanks");
        if let Some(m) = blanks.as_object_mut() {
            if revealed {
                m.insert(blank_id.to_string(), json!(true));
            } else {
                m.remove(blank_id);
            }
        }
        if let Some(m) = rec.as_object_mut() {
            m.insert("lastActiveAt".into(), json!(now));
        }
        storage_effect(KEY_REVISION, &self.revision)
    }

    pub fn is_blank_revealed(&self, class_id: &str, chapter_id: &str, blank_id: &str) -> bool {
        let k = Self::chap_key(class_id, chapter_id);
        self.revision
            .get(&k)
            .and_then(|r| r.get("blanks"))
            .and_then(|b| b.get(blank_id))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn revealed_blanks_for_sheet(
        &self,
        class_id: &str,
        chapter_id: &str,
        sheet_path: &str,
    ) -> std::collections::BTreeSet<String> {
        let k = Self::chap_key(class_id, chapter_id);
        let prefix = json_engine::pedagogy::blank_prefix(&json_engine::pedagogy::sheet_hash(sheet_path));
        let mut set = std::collections::BTreeSet::new();
        if let Some(blanks) = self
            .revision
            .get(&k)
            .and_then(|r| r.get("blanks"))
            .and_then(Value::as_object)
        {
            for (bid, v) in blanks {
                if v.as_bool() == Some(true) && bid.starts_with(&prefix) {
                    set.insert(bid.clone());
                }
            }
        }
        set
    }

    pub fn revision_signals(
        &self,
        class_id: &str,
        chapter_id: &str,
        sheet_path: &str,
    ) -> json_engine::pedagogy::RevisionSignals {
        let k = Self::chap_key(class_id, chapter_id);
        let sig_val = self
            .revision
            .get(&k)
            .and_then(|r| r.get("signals"))
            .and_then(|s| s.get(sheet_path));
        json_engine::pedagogy::RevisionSignals::from_value(sig_val)
    }

    pub fn has_revision_signals(&self, class_id: &str, chapter_id: &str, sheet_path: &str) -> bool {
        let k = Self::chap_key(class_id, chapter_id);
        self.revision
            .get(&k)
            .and_then(|r| r.get("signals"))
            .and_then(|s| s.get(sheet_path))
            .map(Value::is_object)
            .unwrap_or(false)
    }

    pub fn save_revision_brain_state(
        &mut self,
        class_id: &str,
        chapter_id: &str,
        sheet_path: &str,
        signals: &json_engine::pedagogy::RevisionSignals,
        blanks_total: usize,
        pct: u64,
        now: u64,
    ) -> Vec<Value> {
        let k = Self::chap_key(class_id, chapter_id);
        let clamped = pct.min(100);
        let mut sig_json = signals.to_value();
        if let Some(m) = sig_json.as_object_mut() {
            m.insert("blanksTotal".into(), json!(blanks_total));
        }

        let prev_pct = self.revision_pct(class_id, chapter_id, Some(sheet_path));
        let prev_sig = self
            .revision
            .get(&k)
            .and_then(|r| r.get("signals"))
            .and_then(|s| s.get(sheet_path))
            .cloned();

        let next_pct = clamped.max(prev_pct).min(100);
        if prev_sig.as_ref() == Some(&sig_json) && next_pct == prev_pct && prev_pct > 0 {
            return Vec::new();
        }

        let rec = ensure_obj(&mut self.revision, &k);
        {
            let sheets = ensure_obj(rec, "sheets");
            if let Some(m) = sheets.as_object_mut() {
                m.insert(sheet_path.to_string(), json!(next_pct));
            }
        }
        {
            let sigs = ensure_obj(rec, "signals");
            if let Some(m) = sigs.as_object_mut() {
                m.insert(sheet_path.to_string(), sig_json);
            }
        }
        if let Some(m) = rec.as_object_mut() {
            m.insert("lastActiveAt".into(), json!(now));
        }

        let mut effs = vec![storage_effect(KEY_REVISION, &self.revision)];
        if next_pct >= QUIZ_UNLOCK_THRESHOLD
            && let Some(e) = self.mark_sticky(class_id, chapter_id, "quiz") {
                effs.push(e);
            }
        effs
    }

    pub fn quiz_best_pct(&self, class_id: &str, chapter_id: &str) -> Option<u64> {
        let k = Self::chap_key(class_id, chapter_id);
        let hist = self.quiz.get(&k)?.get("history")?.as_array()?;
        hist.iter().filter_map(|h| h.get("pct").and_then(Value::as_u64)).max()
    }

    /// Rétention estimée d'un chapitre (courbe d'oubli + répétition espacée), à partir des
    /// traces quiz / exercices / révision. `None` si l'horloge n'est pas encore connue.
    pub fn chapter_retention(&self, class_id: &str, chapter_id: &str) -> Option<json_engine::retention::RetentionEstimate> {
        if self.clock_ms == 0 {
            return None;
        }
        let k = Self::chap_key(class_id, chapter_id);
        let reviews = json_engine::retention::reviews_for_chapter(
            self.revision.get(&k),
            self.quiz.get(&k),
            self.exercises.get(&k),
        );
        Some(json_engine::retention::estimate(&reviews, self.clock_ms))
    }

    pub fn quiz_answered_pct(&self, class_id: &str, chapter_id: &str) -> u64 {
        let k = Self::chap_key(class_id, chapter_id);
        self.quiz
            .get(&k)
            .and_then(|r| r.get("answeredPct"))
            .and_then(Value::as_u64)
            .unwrap_or(0)
    }

    /// Tentative de quiz en cours (non terminée) : `(questions traitées, total)`.
    pub fn quiz_attempt_progress(&self, class_id: &str, chapter_id: &str) -> Option<(u64, u64)> {
        let a = self.quiz_attempt(class_id, chapter_id)?;
        let answered = a.get("answered").and_then(Value::as_u64).unwrap_or(0);
        let total = a.get("n").and_then(Value::as_u64).unwrap_or(0);
        (answered > 0 && total > 0 && answered < total).then_some((answered, total))
    }

    pub fn quiz_attempt(&self, class_id: &str, chapter_id: &str) -> Option<&Value> {
        self.quiz
            .get(Self::chap_key(class_id, chapter_id))
            .and_then(|r| r.get("attempt"))
            .filter(|a| a.is_object())
    }

    pub fn record_quiz_answered(&mut self, class_id: &str, chapter_id: &str, answered: usize, total: usize, attempt: Option<Value>, now: u64) -> Vec<Value> {
        let pct = if total > 0 { ((answered * 100) / total) as u64 } else { 0 };
        let k = Self::chap_key(class_id, chapter_id);
        let prev = self.quiz_answered_pct(class_id, chapter_id);
        let rec = ensure_obj(&mut self.quiz, &k);
        if let Some(m) = rec.as_object_mut() {
            m.insert("answeredPct".into(), json!(pct.max(prev)));
            m.insert("lastActiveAt".into(), json!(now));
            if let Some(a) = attempt {
                m.insert("attempt".into(), a);
            }
        }
        let mut effs = vec![storage_effect(KEY_QUIZ, &self.quiz)];
        if pct >= EXERCISE_UNLOCK_THRESHOLD
            && let Some(e) = self.mark_sticky(class_id, chapter_id, "exercises") {
                effs.push(e);
            }
        effs
    }

    pub fn record_quiz_attempt(&mut self, class_id: &str, chapter_id: &str, score: usize, total: usize, duration_sec: u64, now: u64) -> Vec<Value> {
        self.record_quiz_attempt_detail(class_id, chapter_id, score, total, duration_sec, &Value::Null, now)
    }

    /// Essai de quiz avec son détail (points d'étude) : `detail` vient de
    /// `QuizState::outcome()` — `{ quiz, ok[], ko[], byDiff{f,m,d:[réussies,posées]}, hints, retry }`.
    /// Les questions réussies et manquées s'accumulent par fichier de quiz (`okIds`,
    /// `koIds`, unions) : une question n'est payée qu'à sa première réussite.
    #[allow(clippy::too_many_arguments)]
    pub fn record_quiz_attempt_detail(
        &mut self,
        class_id: &str,
        chapter_id: &str,
        score: usize,
        total: usize,
        duration_sec: u64,
        detail: &Value,
        now: u64,
    ) -> Vec<Value> {
        let pct = if total > 0 { ((score * 100) / total) as u64 } else { 0 };
        let k = Self::chap_key(class_id, chapter_id);
        let rec = ensure_obj(&mut self.quiz, &k);
        let quiz_key = detail.get("quiz").and_then(Value::as_str).filter(|s| !s.is_empty()).unwrap_or("quiz").to_string();
        if detail.is_object()
            && let Some(m) = rec.as_object_mut() {
                for (field, src) in [("okIds", "ok"), ("koIds", "ko")] {
                    let ids: Vec<&str> = detail.get(src).and_then(Value::as_array).map(|a| a.iter().filter_map(Value::as_str).collect()).unwrap_or_default();
                    if ids.is_empty() {
                        continue;
                    }
                    let map = m.entry(field).or_insert_with(|| json!({}));
                    if !map.is_object() {
                        *map = json!({});
                    }
                    let list = map.as_object_mut().unwrap().entry(quiz_key.clone()).or_insert_with(|| json!([]));
                    if !list.is_array() {
                        *list = json!([]);
                    }
                    let arr = list.as_array_mut().unwrap();
                    for id in ids {
                        if arr.len() < QUIZ_IDS_CAP && !arr.iter().any(|v| v.as_str() == Some(id)) {
                            arr.push(json!(id));
                        }
                    }
                }
            }
        let mut entry = json!({ "at": now, "score": score, "total": total, "pct": pct, "durationSec": duration_sec });
        if detail.is_object() {
            entry["quiz"] = json!(quiz_key);
            if let Some(bd) = detail.get("byDiff").filter(|v| v.is_object()) {
                entry["byDiff"] = bd.clone();
            }
            let hints = detail.get("hints").and_then(Value::as_u64).unwrap_or(0);
            if hints > 0 {
                entry["hints"] = json!(hints);
            }
            if detail.get("retry").and_then(Value::as_bool) == Some(true) {
                entry["retry"] = json!(true);
            }
        }
        let hist = rec.as_object_mut().unwrap().entry("history").or_insert_with(|| json!([]));
        if let Some(arr) = hist.as_array_mut() {
            arr.push(entry);
            if arr.len() > 20 {
                let drop_n = arr.len() - 20;
                arr.drain(0..drop_n);
            }
        }
        if let Some(m) = rec.as_object_mut() {
            m.insert("answeredPct".into(), json!(100));
            m.insert("lastActiveAt".into(), json!(now));
            // La tentative est terminée : plus rien à reprendre.
            m.remove("attempt");
        }
        let mut effs = vec![storage_effect(KEY_QUIZ, &self.quiz)];
        if let Some(e) = self.mark_sticky(class_id, chapter_id, "exercises") {
            effs.push(e);
        }
        effs.push(self.push_activity("quiz-complete", &format!("Quiz {chapter_id} : {score}/{total} ({pct}%)"), "eleve", now));
        effs
    }

    /// Vrai si l'élève a déjà ouvert au moins un exercice de ce chapitre (ou sujet « exam-… »).
    pub fn has_exercise_activity(&self, class_id: &str, chapter_id: &str) -> bool {
        self.exercises
            .get(Self::chap_key(class_id, chapter_id))
            .and_then(|r| r.get("exercises"))
            .and_then(Value::as_object)
            .map(|m| !m.is_empty())
            .unwrap_or(false)
    }

    pub fn get_exercise(&self, class_id: &str, chapter_id: &str, ex_id: &str) -> Option<&Value> {
        let k = Self::chap_key(class_id, chapter_id);
        self.exercises.get(&k)?.get("exercises")?.get(ex_id)
    }

    pub fn set_exercise(&mut self, class_id: &str, chapter_id: &str, ex_id: &str, patch: Map<String, Value>, now: u64) -> Vec<Value> {
        let k = Self::chap_key(class_id, chapter_id);
        let rec = ensure_obj(&mut self.exercises, &k);
        let exs = ensure_obj(rec, "exercises");
        let item = ensure_obj(exs, ex_id);
        let evaluated_label = patch.get("evaluated").and_then(Value::as_str).map(|s| s.to_string());
        if let Some(m) = item.as_object_mut() {
            // Historique des auto-évaluations (points d'étude : « retour gagnant », rejeux
            // sans progrès). L'évaluation précédente, d'avant l'historique, y est reprise.
            if let Some(ev) = evaluated_label.as_deref() {
                let prev = exercise_history_entry(m, None);
                let entry = exercise_history_entry(&patch, Some((ev, now)));
                let hist = m.entry("history").or_insert_with(|| json!([]));
                if !hist.is_array() {
                    *hist = json!([]);
                }
                if let Some(arr) = hist.as_array_mut() {
                    if arr.is_empty()
                        && let Some(p) = prev {
                            arr.push(p);
                        }
                    arr.extend(entry);
                    if arr.len() > EXERCISE_HISTORY_CAP {
                        let drop_n = arr.len() - EXERCISE_HISTORY_CAP;
                        arr.drain(0..drop_n);
                    }
                }
            }
            for (pk, pv) in patch {
                m.insert(pk, pv);
            }
            m.insert("lastActiveAt".into(), json!(now));
        }
        if let Some(m) = rec.as_object_mut() {
            m.insert("lastActiveAt".into(), json!(now));
        }
        let mut effs = vec![storage_effect(KEY_EXERCISES, &self.exercises)];
        if let Some(ev) = evaluated_label {
            effs.push(self.push_activity("exercise-eval", &format!("Exercice {ex_id} évalué ({ev})"), "eleve", now));
        }
        effs
    }

    /// Séance d'épreuve (examen complet ou mode thème) : une entrée par ouverture de
    /// l'épreuve, mise à jour à chaque auto-évaluation. Sert aux bonus « épreuve
    /// complète » et « conditions réelles » (durée, indices) du barème de récompense.
    #[allow(clippy::too_many_arguments)]
    pub fn record_exam_session(
        &mut self,
        class_id: &str,
        exam_ch: &str,
        start: u64,
        elapsed_sec: u64,
        evaluated: &[String],
        hints: usize,
        all_hints: bool,
        theme: bool,
        now: u64,
    ) -> Value {
        let k = Self::chap_key(class_id, exam_ch);
        let rec = ensure_obj(&mut self.exercises, &k);
        if let Some(m) = rec.as_object_mut() {
            let list = m.entry("sessions").or_insert_with(|| json!([]));
            if !list.is_array() {
                *list = json!([]);
            }
            if let Some(arr) = list.as_array_mut() {
                let pos = arr.iter().position(|s| s.get("start").and_then(Value::as_u64) == Some(start));
                let mut ids: Vec<String> = pos
                    .and_then(|i| arr[i].get("evals").and_then(Value::as_array))
                    .map(|a| a.iter().filter_map(|v| v.as_str().map(str::to_string)).collect())
                    .unwrap_or_default();
                for id in evaluated {
                    if !ids.contains(id) {
                        ids.push(id.clone());
                    }
                }
                let prev_hints = pos.and_then(|i| arr[i].get("hints").and_then(Value::as_u64)).unwrap_or(0);
                let prev_all = pos.and_then(|i| arr[i].get("all").and_then(Value::as_bool)).unwrap_or(false);
                let mut entry = json!({
                    "start": start,
                    "end": now,
                    "sec": elapsed_sec,
                    "evals": ids,
                    "hints": prev_hints.max(hints as u64),
                });
                if all_hints || prev_all {
                    entry["all"] = json!(true);
                }
                if theme {
                    entry["theme"] = json!(true);
                }
                match pos {
                    Some(i) => arr[i] = entry,
                    None => arr.push(entry),
                }
                if arr.len() > EXAM_SESSIONS_CAP {
                    let drop_n = arr.len() - EXAM_SESSIONS_CAP;
                    arr.drain(0..drop_n);
                }
            }
            m.insert("lastActiveAt".into(), json!(now));
        }
        storage_effect(KEY_EXERCISES, &self.exercises)
    }

    pub fn count_exercises_done(&self, class_id: &str, chapter_id: &str) -> usize {
        let k = Self::chap_key(class_id, chapter_id);
        self.exercises
            .get(&k)
            .and_then(|r| r.get("exercises"))
            .and_then(Value::as_object)
            .map(|m| m.values().filter(|v| v.get("evaluated").and_then(Value::as_str).is_some()).count())
            .unwrap_or(0)
    }

    pub fn chapter_exercises_map(&self, class_id: &str, chapter_id: &str) -> Value {
        let k = Self::chap_key(class_id, chapter_id);
        self.exercises
            .get(&k)
            .and_then(|r| r.get("exercises"))
            .filter(|v| v.is_object())
            .cloned()
            .unwrap_or_else(|| json!({}))
    }

    pub fn is_sticky(&self, class_id: &str, chapter_id: &str, stage: &str) -> bool {
        let k = Self::chap_key(class_id, chapter_id);
        self.core
            .get("sticky")
            .and_then(|s| s.get(&k))
            .and_then(|c| c.get(stage))
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }

    pub fn mark_sticky(&mut self, class_id: &str, chapter_id: &str, stage: &str) -> Option<Value> {
        if self.is_sticky(class_id, chapter_id, stage) {
            return None;
        }
        let k = Self::chap_key(class_id, chapter_id);
        let sticky = ensure_obj(&mut self.core, "sticky");
        let ch = ensure_obj(sticky, &k);
        if let Some(m) = ch.as_object_mut() {
            m.insert(stage.to_string(), json!(true));
        }
        Some(storage_effect(KEY_CORE, &self.core))
    }

    pub fn unlock_state(&self, class_id: &str, chapter_id: &str, _chapter_title: &str) -> (bool, bool) {
        if self.free_mode() || self.is_config_chapter_unlocked(class_id, chapter_id) {
            return (true, true);
        }
        let rev_pct = self.revision_pct(class_id, chapter_id, None);
        let quiz_unlocked = rev_pct >= QUIZ_UNLOCK_THRESHOLD || self.is_sticky(class_id, chapter_id, "quiz");
        let q_best = self.quiz_best_pct(class_id, chapter_id).unwrap_or(0);
        let q_ans = self.quiz_answered_pct(class_id, chapter_id);
        let ex_unlocked = q_best >= EXERCISE_UNLOCK_THRESHOLD
            || q_ans >= EXERCISE_UNLOCK_THRESHOLD
            || self.is_sticky(class_id, chapter_id, "exercises");
        (quiz_unlocked, ex_unlocked)
    }

    pub fn is_skill_mastered(&self, class_id: &str, skill_id: &str) -> bool {
        self.core
            .get("masteredSkills")
            .and_then(|ms| ms.get(class_id))
            .and_then(Value::as_array)
            .map(|arr| arr.iter().any(|v| v.as_str() == Some(skill_id)))
            .unwrap_or(false)
    }

    pub fn mastered_count(&self, class_id: &str) -> usize {
        self.core
            .get("masteredSkills")
            .and_then(|ms| ms.get(class_id))
            .and_then(Value::as_array)
            .map(|a| a.len())
            .unwrap_or(0)
    }

    pub fn toggle_skill_mastered(&mut self, class_id: &str, skill_id: &str) -> (bool, Value) {
        let ms = ensure_obj(&mut self.core, "masteredSkills");
        let arr = ms.as_object_mut().unwrap().entry(class_id.to_string()).or_insert_with(|| json!([]));
        let now_on = if let Some(list) = arr.as_array_mut() {
            if let Some(pos) = list.iter().position(|v| v.as_str() == Some(skill_id)) {
                list.remove(pos);
                false
            } else {
                list.push(json!(skill_id));
                true
            }
        } else {
            false
        };
        (now_on, storage_effect(KEY_CORE, &self.core))
    }

    pub fn record_concours_attempt(&mut self, school_id: &str, mode: &str, score: usize, total: usize, now: u64) -> Vec<Value> {
        let pct = if total > 0 { ((score * 100) / total) as u64 } else { 0 };
        let conc = ensure_obj(&mut self.core, "concours");
        let sch = ensure_obj(conc, school_id);
        let rec = ensure_obj(sch, mode);
        let prev_att = rec.get("attempts").and_then(Value::as_u64).unwrap_or(0);
        let prev_best = rec.get("bestPct").and_then(Value::as_u64).unwrap_or(0);
        if let Some(m) = rec.as_object_mut() {
            m.insert("attempts".into(), json!(prev_att + 1));
            m.insert("bestPct".into(), json!(pct.max(prev_best)));
            m.insert("lastAt".into(), json!(now));
        }
        vec![
            storage_effect(KEY_CORE, &self.core),
            self.push_activity("concours", &format!("Concours {school_id} ({mode}) : {score}/{total} ({pct}%)"), "eleve", now),
        ]
    }

    fn canonical_override_key(path: &str) -> String {
        let s = path.trim().trim_start_matches("./").trim_start_matches('/');
        if let Some(rest) = s.strip_prefix("public/") {
            rest.to_string()
        } else {
            s.to_string()
        }
    }

    pub fn get_override(&self, path: &str) -> Option<&Value> {
        let clean = Self::canonical_override_key(path);
        self.overrides
            .get(&clean)
            .or_else(|| self.overrides.get(format!("public/{clean}")))
            .or_else(|| self.overrides.get(format!("/{clean}")))
            .filter(|v| !is_override_tombstone(v))
    }

    /// Publications actives uniquement (sans tombstones de suppression), pour l'affichage et l'audit.
    pub fn live_overrides(&self) -> Value {
        let mut out = Map::new();
        if let Some(m) = self.overrides.as_object() {
            for (k, v) in m {
                if !is_override_tombstone(v) {
                    out.insert(k.clone(), v.clone());
                }
            }
        }
        Value::Object(out)
    }

    /// Nombre de publications actives.
    pub fn live_override_count(&self) -> usize {
        self.overrides
            .as_object()
            .map(|m| m.values().filter(|v| !is_override_tombstone(v)).count())
            .unwrap_or(0)
    }

    /// Indique si la version déployée du fichier source a changé depuis la publication
    /// (`Some(true)`), est identique (`Some(false)`) ou n'est pas encore connue (`None`).
    /// Un fichier source devenu identique au contenu publié n'est pas une dérive.
    pub fn override_base_drift(&self, path: &str) -> Option<bool> {
        self.override_source_state(path).map(|s| s == OverrideSource::Drifted)
    }

    /// Relation entre une publication Studio et le fichier source déployé (`None` : inconnu).
    /// Les empreintes portent sur le JSON analysé (clés triées) : reformater un fichier
    /// ou changer l'ordre de ses clés ne crée pas de faux conflit.
    pub fn override_source_state(&self, path: &str) -> Option<OverrideSource> {
        let clean = Self::canonical_override_key(path);
        let ov = self.get_override(&clean)?;
        let current = self.base_hashes.get(&clean)?;
        // Le fichier déployé contient déjà exactement le contenu publié (publication recopiée
        // dans le dossier) : aucun conflit, la publication peut être retirée sans effet visible.
        if let Some(published) = ov
            .get("json")
            .and_then(Value::as_str)
            .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
            && doc_fingerprint(&published) == *current {
                return Some(OverrideSource::Merged);
            }
        let published_base = ov.get("baseHash").and_then(Value::as_str)?;
        Some(if current == published_base { OverrideSource::InSync } else { OverrideSource::Drifted })
    }

    pub fn publish_override(&mut self, path: &str, json_str: &str, title: &str, now: u64) -> Vec<Value> {
        let clean = Self::canonical_override_key(path);
        let mut rec = json!({
            "json": json_str,
            "title": title,
            "publishedAt": now,
            "validated": true
        });
        if let Some(h) = self.base_hashes.get(&clean) {
            rec["baseHash"] = json!(h);
        } else if let Some(prev) = self.overrides.get(&clean).and_then(|p| p.get("baseHash")) {
            rec["baseHash"] = prev.clone();
        }
        if let Some(m) = self.overrides.as_object_mut() {
            m.remove(&format!("public/{clean}"));
            m.remove(&format!("/{clean}"));
            m.insert(clean.clone(), rec);
        }
        if !self.history.is_object() {
            self.history = json!({});
        }
        let Some(hist_map) = self.history.as_object_mut() else { return Vec::new() };
        let h_arr = hist_map.entry(clean.clone()).or_insert_with(|| json!([]));
        if !h_arr.is_array() {
            *h_arr = json!([]);
        }
        if let Some(arr) = h_arr.as_array_mut() {
            arr.insert(0, json!({ "at": now, "json": json_str, "note": if title.is_empty() { "Publication" } else { title } }));
            if arr.len() > 15 { arr.truncate(15); }
        }
        vec![
            storage_effect(KEY_OVERRIDES, &self.overrides),
            storage_effect(KEY_HISTORY, &self.history),
            self.push_activity("override-publish", &format!("Publication active : {clean}"), "admin", now),
        ]
    }

    pub fn remove_override(&mut self, path: &str, now: u64) -> Vec<Value> {
        let clean = Self::canonical_override_key(path);
        if let Some(m) = self.overrides.as_object_mut() {
            m.remove(&format!("public/{clean}"));
            m.remove(&format!("/{clean}"));
            // Tombstone : la suppression se propage aux autres postes au lieu d'être
            // « ressuscitée » par la fusion par clé côté serveur.
            m.insert(clean.clone(), override_tombstone(now));
        }
        vec![
            storage_effect(KEY_OVERRIDES, &self.overrides),
            self.push_activity("override-remove", &format!("Publication retirée : {clean}"), "admin", now),
        ]
    }

    pub fn clear_overrides(&mut self, now: u64) -> Vec<Value> {
        let mut out = Map::new();
        if let Some(m) = self.overrides.as_object() {
            for k in m.keys() {
                out.insert(Self::canonical_override_key(k), override_tombstone(now));
            }
        }
        self.overrides = Value::Object(out);
        vec![
            storage_effect(KEY_OVERRIDES, &self.overrides),
            self.push_activity("override-clear", "Toutes les publications annulées", "admin", now),
        ]
    }

    pub fn push_activity(&mut self, kind: &str, msg: &str, actor: &str, now: u64) -> Value {
        if let Some(arr) = self.activity.as_array_mut() {
            arr.insert(0, json!({ "at": now, "type": kind, "message": msg, "actor": actor }));
            if arr.len() > 120 { arr.truncate(120); }
        }
        storage_effect(KEY_ACTIVITY, &self.activity)
    }

    pub fn export_backup(&self, now: u64) -> String {
        let doc = json!({
            "version": 1,
            "exportedAt": now,
            "profile": self.profile,
            "revision": self.revision,
            "quiz": self.quiz,
            "exercises": self.exercises,
            "core": self.core
        });
        serde_json::to_string_pretty(&doc).unwrap_or_else(|_| doc.to_string())
    }

    pub fn import_backup(&mut self, raw: &str) -> Result<Vec<Value>, String> {
        let clean = raw.strip_prefix('\u{feff}').unwrap_or(raw);
        let parsed: Value = serde_json::from_str(clean).map_err(|_| "Fichier JSON invalide".to_string())?;
        if !parsed.is_object() {
            return Err("Format de sauvegarde invalide".into());
        }
        let mut effs = Vec::new();
        if let Some(p) = parsed.get("profile").filter(|v| v.is_object()) {
            self.profile = merge_profile_defaults(p.clone());
            effs.push(storage_effect(KEY_PROFILE, &self.profile));
        }
        if let Some(r) = parsed.get("revision").filter(|v| v.is_object()) {
            self.revision = r.clone();
            effs.push(storage_effect(KEY_REVISION, &self.revision));
        }
        if let Some(q) = parsed.get("quiz").filter(|v| v.is_object()) {
            self.quiz = q.clone();
            effs.push(storage_effect(KEY_QUIZ, &self.quiz));
        }
        if let Some(e) = parsed.get("exercises").filter(|v| v.is_object()) {
            self.exercises = e.clone();
            effs.push(storage_effect(KEY_EXERCISES, &self.exercises));
        }
        if let Some(c) = parsed.get("core").filter(|v| v.is_object()) {
            self.core = c.clone();
            effs.push(storage_effect(KEY_CORE, &self.core));
        }
        Ok(effs)
    }

    pub fn reset_all(&mut self) -> Vec<Value> {
        self.revision = json!({});
        self.quiz = json!({});
        self.exercises = json!({});
        self.core = json!({});
        vec![
            storage_effect(KEY_REVISION, &self.revision),
            storage_effect(KEY_QUIZ, &self.quiz),
            storage_effect(KEY_EXERCISES, &self.exercises),
            storage_effect(KEY_CORE, &self.core),
        ]
    }
}

fn ensure_obj<'a>(root: &'a mut Value, key: &str) -> &'a mut Value {
    if !root.is_object() {
        *root = json!({});
    }
    let Some(map) = root.as_object_mut() else { unreachable_obj() };
    let entry = map.entry(key.to_string()).or_insert_with(|| json!({}));
    // Donnée locale abîmée (chaîne, tableau…) : remplacée par un objet vide plutôt
    // que de faire échouer l'enregistrement qui suit.
    if !entry.is_object() {
        *entry = json!({});
    }
    entry
}

#[cold]
fn unreachable_obj() -> ! {
    // `root` vient d'être forcé en objet juste au-dessus.
    unreachable!("ensure_obj: racine non objet")
}

fn normalize_guest_quota(v: Value) -> Value {
    let mut clean_chapters = Map::new();
    let src = v
        .get("chapters")
        .and_then(Value::as_object)
        .or_else(|| v.as_object());
    if let Some(map) = src {
        for (class_id, entry) in map {
            if class_id == "v" || class_id == "chapters" || class_id.trim().is_empty() {
                continue;
            }
            if let Some(ch_id) = entry.as_str().filter(|s| !s.trim().is_empty()) {
                clean_chapters.insert(
                    class_id.clone(),
                    json!({ "chapterId": ch_id.trim(), "claimedAt": 0 }),
                );
            } else if let Some(ch_id) = entry
                .get("chapterId")
                .and_then(Value::as_str)
                .filter(|s| !s.trim().is_empty())
            {
                let claimed_at = entry.get("claimedAt").and_then(Value::as_u64).unwrap_or(0);
                clean_chapters.insert(
                    class_id.clone(),
                    json!({ "chapterId": ch_id.trim(), "claimedAt": claimed_at }),
                );
            }
        }
    }
    json!({ "v": 1, "chapters": Value::Object(clean_chapters) })
}

/// Taille maximale de l'historique d'auto-évaluation d'un exercice.
const EXERCISE_HISTORY_CAP: usize = 12;
/// Séances d'épreuve conservées par sujet.
const EXAM_SESSIONS_CAP: usize = 10;
/// Questions réussies / manquées mémorisées par fichier de quiz.
const QUIZ_IDS_CAP: usize = 600;

/// Entrée d'historique d'auto-évaluation : `{ at, ev, sec?, hints?, all? }`.
/// Sans `fresh`, décrit l'évaluation déjà enregistrée sur l'exercice (s'il y en a une).
fn exercise_history_entry(src: &Map<String, Value>, fresh: Option<(&str, u64)>) -> Option<Value> {
    let (ev, at) = match fresh {
        Some((ev, at)) => (ev.to_string(), at),
        None => (
            src.get("evaluated").and_then(Value::as_str)?.to_string(),
            src.get("lastActiveAt").and_then(Value::as_u64).unwrap_or(0),
        ),
    };
    let mut e = json!({ "at": at, "ev": ev });
    if let Some(sec) = src.get("durationSec").and_then(Value::as_u64).filter(|s| *s > 0) {
        e["sec"] = json!(sec);
    }
    if let Some(h) = src.get("hintsUsed").and_then(Value::as_u64).filter(|h| *h > 0) {
        e["hints"] = json!(h);
    }
    if src.get("hintsAll").and_then(Value::as_bool) == Some(true) {
        e["all"] = json!(true);
    }
    Some(e)
}

fn merge_guest_quota(target: &mut Value, incoming: &Value) {
    let dst = ensure_obj(target, "chapters");
    let Some(dst_map) = dst.as_object_mut() else {
        return;
    };
    let Some(src_map) = incoming.get("chapters").and_then(Value::as_object) else {
        return;
    };
    for (class_id, entry) in src_map {
        let Some(inc_ch) = entry
            .get("chapterId")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let inc_ts = entry.get("claimedAt").and_then(Value::as_u64).unwrap_or(0);
        match dst_map.get(class_id) {
            None => {
                dst_map.insert(
                    class_id.clone(),
                    json!({ "chapterId": inc_ch, "claimedAt": inc_ts }),
                );
            }
            Some(cur) => {
                let cur_ts = cur.get("claimedAt").and_then(Value::as_u64).unwrap_or(0);
                // Keep earliest valid claim across tabs (strictly monotonic anti-bypass)
                if inc_ts > 0 && (cur_ts == 0 || inc_ts < cur_ts) {
                    dst_map.insert(
                        class_id.clone(),
                        json!({ "chapterId": inc_ch, "claimedAt": inc_ts }),
                    );
                }
            }
        }
    }
}

fn merge_profile_defaults(mut v: Value) -> Value {
    if let Some(m) = v.as_object_mut() {
        m.entry("theme").or_insert_with(|| json!("auto"));
        m.entry("lang").or_insert_with(|| json!("fr"));
        if m.get("paletteVer").and_then(Value::as_u64) != Some(2) {
            m.insert("palette".into(), json!("quizlet"));
            m.insert("paletteVer".into(), json!(2));
        } else {
            let pal = m.get("palette").and_then(Value::as_str).unwrap_or("quizlet");
            if pal.is_empty() || pal == "botanique" {
                m.insert("palette".into(), json!("quizlet"));
            }
        }
        m.entry("firstName").or_insert_with(|| json!(""));
        m.entry("lastName").or_insert_with(|| json!(""));
        m.entry("phone").or_insert_with(|| json!(""));
        m.entry("school").or_insert_with(|| json!(""));
        m.entry("freeMode").or_insert_with(|| json!(false));
    }
    v
}

/// Durée de conservation des tombstones de publication (30 jours).
pub const OVERRIDE_TOMBSTONE_TTL_MS: u64 = 30 * 24 * 3600 * 1000;

pub fn override_tombstone(now: u64) -> Value {
    json!({ "deleted": true, "publishedAt": now })
}

pub fn is_override_tombstone(v: &Value) -> bool {
    v.get("deleted").and_then(Value::as_bool).unwrap_or(false)
}

fn override_stamp(v: &Value) -> u64 {
    v.get("publishedAt").and_then(Value::as_u64).unwrap_or(0)
}

/// Fusion déterministe des publications Studio, clé par clé (Last-Writer-Wins sur `publishedAt`).
/// Commutative et idempotente : `merge(a, b) == merge(b, a)` et `merge(a, a) == a`.
/// En cas d'égalité stricte d'horodatage, la tombstone l'emporte, puis le contenu le plus grand
/// lexicographiquement (départage stable, indépendant de l'ordre d'arrivée).
pub fn merge_overrides(local: &Value, remote: &Value) -> Value {
    let mut out = local.as_object().cloned().unwrap_or_default();
    if let Some(r) = remote.as_object() {
        for (k, rv) in r {
            if !rv.is_object() {
                continue;
            }
            let take_remote = match out.get(k) {
                None => true,
                Some(lv) => {
                    let (ls, rs) = (override_stamp(lv), override_stamp(rv));
                    if rs != ls {
                        rs > ls
                    } else if is_override_tombstone(rv) != is_override_tombstone(lv) {
                        is_override_tombstone(rv)
                    } else {
                        // Départage déterministe (même résultat sur tous les appareils) :
                        // `Value` n'est pas ordonné, on compare sa forme sérialisée.
                        #[allow(clippy::cmp_owned)]
                        let remote_wins = rv.to_string() > lv.to_string();
                        remote_wins
                    }
                }
            };
            if take_remote {
                out.insert(k.clone(), rv.clone());
            }
        }
    }
    Value::Object(out)
}

/// Empreinte FNV-1a 64 bits d'un document JSON (sérialisation canonique à clés triées).
pub fn doc_fingerprint(v: &Value) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in v.to_string().as_bytes() {
        h ^= *b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{h:016x}")
}

pub fn storage_effect(key: &str, val: &Value) -> Value {
    json!({
        "type": "storage-set",
        "key": key,
        "value": val.to_string(),
        "session": false
    })
}

pub fn storage_effect_cloud(key: &str, val: &Value) -> Value {
    json!({
        "type": "storage-set",
        "key": key,
        "value": val.to_string(),
        "session": false,
        "fromCloud": true
    })
}

pub fn storage_str_effect(key: &str, val: Option<&str>, session: bool) -> Value {
    json!({
        "type": "storage-set",
        "key": key,
        "value": val,
        "session": session
    })
}

fn default_users() -> Value {
    json!([
        { "id": "u-1", "name": "Yasmine El Idrissi", "phone": "06 12 34 56 78", "classId": "2eme-bac-sc-math", "role": "student", "status": "approved" },
        { "id": "u-2", "name": "Adam Benali", "phone": "06 23 45 67 89", "classId": "1ere-bac-sc-math", "role": "student", "status": "approved" },
        { "id": "u-3", "name": "Salma Chraibi", "phone": "06 34 56 78 90", "classId": "2eme-bac-sc-ex", "role": "student", "status": "pending" },
        { "id": "u-4", "name": "Prof. Karim Tazi", "phone": "06 45 67 89 01", "classId": "2eme-bac-sc-math", "role": "prof", "status": "approved" }
    ])
}

#[cfg(test)]
mod override_merge_tests {
    use super::*;

    fn rec(json: &str, at: u64) -> Value {
        json!({ "json": json, "title": "t", "publishedAt": at, "validated": true })
    }

    #[test]
    fn merge_is_per_key_commutative_and_idempotent() {
        // Deux postes admin publient des chapitres différents : aucune perte.
        let a = json!({ "data/a.json": rec("{\"v\":1}", 10), "data/c.json": rec("{\"c\":1}", 30) });
        let b = json!({ "data/b.json": rec("{\"v\":2}", 20), "data/c.json": rec("{\"c\":2}", 40) });
        let ab = merge_overrides(&a, &b);
        let ba = merge_overrides(&b, &a);
        assert_eq!(ab, ba);
        assert_eq!(merge_overrides(&ab, &ab), ab);
        assert!(ab.get("data/a.json").is_some());
        assert!(ab.get("data/b.json").is_some());
        assert_eq!(ab["data/c.json"]["publishedAt"], 40);
    }

    #[test]
    fn tombstone_wins_over_older_publication_and_hides_override() {
        let mut st = Store::new();
        st.publish_override("data/a.json", "{\"v\":1}", "x", 100);
        assert!(st.get_override("data/a.json").is_some());
        st.remove_override("data/a.json", 200);
        assert!(st.get_override("data/a.json").is_none());
        assert_eq!(st.live_override_count(), 0);

        // Un poste en retard renvoie l'ancienne publication : la suppression tient.
        let stale = json!({ "data/a.json": rec("{\"v\":1}", 100) });
        let merged = merge_overrides(&st.overrides, &stale);
        assert!(is_override_tombstone(&merged["data/a.json"]));

        // Une republication plus récente l'emporte sur la tombstone.
        let newer = json!({ "data/a.json": rec("{\"v\":3}", 300) });
        let merged = merge_overrides(&merged, &newer);
        assert!(!is_override_tombstone(&merged["data/a.json"]));
    }

    #[test]
    fn cloud_pull_never_drops_pending_local_publication() {
        let mut st = Store::new();
        st.publish_override("data/local.json", "{\"l\":1}", "x", 500);
        let server = json!({ "data/remote.json": rec("{\"r\":1}", 400) });
        let (changed, effs) = st.apply_cloud_admin(&json!({ "overrides": server }));
        assert!(changed);
        assert!(st.get_override("data/local.json").is_some());
        assert!(st.get_override("data/remote.json").is_some());
        // Le serveur est en retard : l'effet doit relancer un push (pas `fromCloud`).
        let ov_eff = effs.iter().find(|e| e["key"] == KEY_OVERRIDES).unwrap();
        assert!(ov_eff.get("fromCloud").is_none());
    }

    #[test]
    fn drift_detected_when_deployed_source_changes() {
        let mut st = Store::new();
        let base_v1 = json!({ "title": "v1" });
        st.base_hashes.insert("data/a.json".into(), doc_fingerprint(&base_v1));
        st.publish_override("public/data/a.json", "{\"title\":\"edit\"}", "x", 10);
        assert_eq!(st.override_base_drift("data/a.json"), Some(false));
        st.base_hashes.insert("data/a.json".into(), doc_fingerprint(&json!({ "title": "v2" })));
        assert_eq!(st.override_base_drift("data/a.json"), Some(true));
    }

    #[test]
    fn source_equal_to_publication_is_merged_not_drift() {
        let mut st = Store::new();
        st.base_hashes.insert("data/a.json".into(), doc_fingerprint(&json!({ "title": "v1" })));
        st.publish_override("data/a.json", "{\"title\":\"edit\",\"n\":1}", "x", 10);
        // La publication est recopiée dans le dossier (autre ordre de clés, autre mise en forme).
        st.base_hashes.insert("data/a.json".into(), doc_fingerprint(&json!({ "n": 1, "title": "edit" })));
        assert_eq!(st.override_source_state("data/a.json"), Some(OverrideSource::Merged));
        assert_eq!(st.override_base_drift("data/a.json"), Some(false));
        // Puis le fichier est modifié autrement : conflit.
        st.base_hashes.insert("data/a.json".into(), doc_fingerprint(&json!({ "title": "autre" })));
        assert_eq!(st.override_source_state("data/a.json"), Some(OverrideSource::Drifted));
        // Base inconnue (pas encore chargée) : pas de verdict.
        st.base_hashes.clear();
        assert_eq!(st.override_source_state("data/a.json"), None);
    }

    #[test]
    fn clear_overrides_writes_tombstones() {
        let mut st = Store::new();
        st.publish_override("data/a.json", "{}", "x", 1);
        st.publish_override("data/b.json", "{}", "x", 2);
        st.clear_overrides(10);
        assert_eq!(st.live_override_count(), 0);
        assert_eq!(st.overrides.as_object().unwrap().len(), 2);
    }
}

#[cfg(test)]
mod cloud_pull_tests {
    use super::*;

    fn quiz_keys(effs: &[Value]) -> Vec<(bool, String)> {
        effs.iter()
            .filter(|e| e["key"] == KEY_QUIZ)
            .map(|e| (e.get("fromCloud").and_then(Value::as_bool).unwrap_or(false), e["value"].as_str().unwrap_or("").to_string()))
            .collect()
    }

    #[test]
    fn local_progress_missing_in_cloud_is_pushed_back() {
        // Quiz fait en invité puis connexion : le compte cloud n'a rien → on renvoie.
        let mut st = Store::new();
        st.quiz = json!({ "c::ch": { "answeredPct": 100, "lastActiveAt": 5 } });
        let (_, effs) = st.apply_cloud_student(&json!({ "student": { "profile": {} } }));
        let q = quiz_keys(&effs);
        assert_eq!(q.len(), 1, "{effs:?}");
        assert!(!q[0].0, "must be a normal write (queued for the cloud), not a cloud echo");
    }

    #[test]
    fn cloud_behind_device_gets_the_merge_and_equal_state_stays_quiet() {
        let mut st = Store::new();
        st.quiz = json!({ "c::a": { "answeredPct": 100, "lastActiveAt": 5 } });
        let remote = json!({ "student": { "progress-quiz": { "c::b": { "answeredPct": 40, "lastActiveAt": 7 } } } });
        let (changed, effs) = st.apply_cloud_student(&remote);
        assert!(changed);
        let q = quiz_keys(&effs);
        assert_eq!(q.len(), 1);
        assert!(!q[0].0, "merged state differs from the cloud: push it");
        assert!(st.quiz.get("c::a").is_some() && st.quiz.get("c::b").is_some());

        // Le cloud a déjà tout : rien ne repart vers le serveur (pas de boucle).
        let same = json!({ "student": { "progress-quiz": st.quiz.clone() } });
        let (_, effs2) = st.apply_cloud_student(&same);
        assert!(quiz_keys(&effs2).iter().all(|(cloud, _)| *cloud), "{effs2:?}");
        let (_, effs3) = st.apply_cloud_student(&json!({ "student": { "progress-quiz": st.quiz.clone() } }));
        assert!(quiz_keys(&effs3).is_empty(), "stable after one round: {effs3:?}");
    }
}

#[cfg(test)]
mod reward_data_tests {
    use super::*;

    fn patch(ev: &str, sec: u64) -> Map<String, Value> {
        json!({ "evaluated": ev, "durationSec": sec }).as_object().unwrap().clone()
    }

    #[test]
    fn exercise_history_keeps_previous_evaluation_and_is_capped() {
        let mut st = Store::new();
        // Évaluation d'avant l'historique (données existantes).
        st.exercises = json!({ "c::ch": { "exercises": { "e1": { "evaluated": "hard", "lastActiveAt": 10 } } } });
        st.set_exercise("c", "ch", "e1", patch("medium", 120), 20);
        let h = st.get_exercise("c", "ch", "e1").unwrap()["history"].as_array().unwrap().clone();
        assert_eq!(h.len(), 2, "{h:?}");
        assert_eq!(h[0]["ev"], "hard");
        assert_eq!(h[1]["ev"], "medium");
        assert_eq!(h[1]["at"], 20);
        for t in 0..20 {
            st.set_exercise("c", "ch", "e1", patch("easy", 60), 100 + t);
        }
        let h = st.get_exercise("c", "ch", "e1").unwrap()["history"].as_array().unwrap().len();
        assert_eq!(h, EXERCISE_HISTORY_CAP);
        // Un patch sans évaluation (ouverture, indice) n'ajoute rien.
        let open = json!({ "hintsSeen": 1 }).as_object().unwrap().clone();
        st.set_exercise("c", "ch", "e1", open, 500);
        assert_eq!(st.get_exercise("c", "ch", "e1").unwrap()["history"].as_array().unwrap().len(), EXERCISE_HISTORY_CAP);
    }

    #[test]
    fn quiz_detail_unions_ids_and_records_breakdown() {
        let mut st = Store::new();
        let d1 = json!({ "quiz": "quiz", "ok": ["q1", "q2"], "ko": ["q3"], "byDiff": { "f": [2, 2], "d": [0, 1] }, "hints": 2 });
        st.record_quiz_attempt_detail("c", "ch", 2, 3, 40, &d1, 10);
        let d2 = json!({ "quiz": "quiz", "ok": ["q3", "q1"], "ko": [], "byDiff": { "d": [1, 1] }, "retry": true });
        st.record_quiz_attempt_detail("c", "ch", 1, 1, 9, &d2, 20);
        let rec = &st.quiz["c::ch"];
        assert_eq!(rec["okIds"]["quiz"], json!(["q1", "q2", "q3"]));
        assert_eq!(rec["koIds"]["quiz"], json!(["q3"]));
        let h = rec["history"].as_array().unwrap();
        assert_eq!(h[0]["byDiff"], json!({ "f": [2, 2], "d": [0, 1] }));
        assert_eq!(h[0]["hints"], 2);
        assert!(h[0].get("retry").is_none());
        assert_eq!(h[1]["retry"], true);
        assert!(h[1].get("hints").is_none());
    }

    #[test]
    fn quiz_without_detail_stays_as_before() {
        let mut st = Store::new();
        st.record_quiz_attempt_detail("c", "ch", 1, 2, 5, &Value::Null, 10);
        let rec = &st.quiz["c::ch"];
        assert!(rec.get("okIds").is_none());
        assert!(rec["history"][0].get("quiz").is_none());
    }

    #[test]
    fn exam_session_upserts_by_start() {
        let mut st = Store::new();
        st.record_exam_session("c", "exam-x", 1000, 300, &["x1".into()], 0, false, false, 1300);
        st.record_exam_session("c", "exam-x", 1000, 900, &["x2".into()], 1, false, false, 1900);
        st.record_exam_session("c", "exam-x", 5000, 60, &["x1".into()], 0, true, true, 5060);
        let s = st.exercises["c::exam-x"]["sessions"].as_array().unwrap();
        assert_eq!(s.len(), 2);
        assert_eq!(s[0]["evals"], json!(["x1", "x2"]));
        assert_eq!(s[0]["end"], 1900);
        assert_eq!(s[0]["sec"], 900);
        assert_eq!(s[0]["hints"], 1);
        assert_eq!(s[1]["all"], true);
        assert_eq!(s[1]["theme"], true);
        for i in 0..15u64 {
            st.record_exam_session("c", "exam-x", 10_000 + i, 1, &[], 0, false, false, 20_000 + i);
        }
        assert_eq!(st.exercises["c::exam-x"]["sessions"].as_array().unwrap().len(), EXAM_SESSIONS_CAP);
    }
}
