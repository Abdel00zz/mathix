//! Moteur de persistance, synchronisation CRDT bidirectionnelle Élève ↔ Admin,
//! validation Rust des publications Studio et capteurs de pilotage (`mathix_backend::store`).
//!
//! S'appuie directement sur `json_engine` et `math_engine` en Rust natif :
//! - `json_engine::exercise::op_merge_progress` pour la fusion CRDT des 5 namespaces élèves.
//! - `json_engine::exercise::merge_overrides_with_ttl` pour la fusion par chemin + tombstones 30 j.
//! - `json_engine::studio` / `json_engine::schemas` pour vérifier la validité des publications Studio.
//! - `json_engine::exercise::summarize_student_record` & `extract_chapter_sensor_slice` pour l'Admin.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};

use crate::auth::{
    hash_passcode, is_valid_admin_lookup_id, is_valid_student_id, legacy_derived_secret,
    normalize_phone, now_ms, random_hex, StudentAccount, VerifiedStudent,
};
use json_engine::exercise::{
    extract_chapter_sensor_slice, is_forbidden_key, is_override_tombstone,
    merge_overrides_with_ttl, op_merge_progress, sanitize_str, summarize_student_record,
};

pub const ADMIN_WRITE_NS: &[&str] = &["users", "overrides", "config", "history"];
pub const STUDENT_NS: &[&str] = &[
    "progress-core",
    "progress-quiz",
    "progress-exercises",
    "progress-revision",
    "profile",
];
const MAX_EVENTS: usize = 200;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StoreDb {
    pub rev: u64,
    pub pub_rev: u64,
    pub overrides: Value,
    pub config: Value,
    pub users: Value,
    pub history: Value,
    pub students: HashMap<String, Value>,
    pub students_meta: HashMap<String, Value>,
    pub st_rev: HashMap<String, u64>,
    pub events: Vec<Value>,
    pub student_accounts: HashMap<String, StudentAccount>,
    pub token_secret: Option<String>,
}

impl Default for StoreDb {
    fn default() -> Self {
        Self {
            rev: 1,
            pub_rev: 1,
            overrides: json!({}),
            config: json!({}),
            users: json!([]),
            history: json!({}),
            students: HashMap::new(),
            students_meta: HashMap::new(),
            st_rev: HashMap::new(),
            events: Vec::new(),
            student_accounts: HashMap::new(),
            token_secret: None,
        }
    }
}

pub struct StoreState {
    db: RwLock<StoreDb>,
    store_file: Option<PathBuf>,
}

impl StoreState {
    pub fn new(data_dir: Option<&Path>) -> Self {
        let store_file = data_dir.map(|d| d.join("mathix-store.json"));
        let mut initial = StoreDb::default();
        if let Some(ref path) = store_file
            && path.is_file()
            && let Ok(raw) = fs::read_to_string(path)
            && let Ok(parsed) = serde_json::from_str::<StoreDb>(&raw)
        {
            initial = parsed;
        }
        Self {
            db: RwLock::new(initial),
            store_file,
        }
    }

    pub fn persistence_mode(&self) -> &'static str {
        if self.store_file.is_some() {
            "rust-disk"
        } else {
            "rust-memory"
        }
    }

    fn persist_locked(&self, db: &StoreDb) {
        let Some(ref path) = self.store_file else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let tmp = path.with_extension("json.tmp");
        if let Ok(serialized) = serde_json::to_vec(db)
            && fs::write(&tmp, serialized).is_ok()
        {
            let _ = fs::rename(&tmp, path);
        }
    }

    pub fn signing_secret(&self) -> String {
        if let Ok(env_sec) = std::env::var("AUTH_SECRET") {
            let trimmed = env_sec.trim();
            if trimmed.len() >= 16 {
                return trimmed.to_string();
            }
        }
        let legacy = legacy_derived_secret();
        {
            let db = self.db.read().unwrap();
            if let Some(ref s) = db.token_secret
                && s.len() >= 32
                && s != &legacy
            {
                return s.clone();
            }
        }
        let mut db = self.db.write().unwrap();
        if let Some(ref s) = db.token_secret
            && s.len() >= 32
            && s != &legacy
        {
            return s.clone();
        }
        let generated = random_hex(32);
        db.token_secret = Some(generated.clone());
        self.persist_locked(&db);
        generated
    }

    pub fn ping(&self) -> Value {
        let db = self.db.read().unwrap();
        json!({
            "ok": true,
            "persistence": self.persistence_mode(),
            "rev": db.rev,
            "pubRev": db.pub_rev,
            "studentsCount": db.students.len(),
            "accountsCount": db.student_accounts.len(),
            "latencyMs": 0,
        })
    }

    pub fn get_student_account_by_phone(&self, normalized_phone: &str) -> Option<StudentAccount> {
        if normalized_phone.is_empty() {
            return None;
        }
        self.db
            .read()
            .unwrap()
            .student_accounts
            .get(normalized_phone)
            .cloned()
    }

    pub fn create_student_account(&self, record: StudentAccount) -> Result<StudentAccount, &'static str> {
        if record.phone.is_empty() {
            return Err("invalid");
        }
        {
            let mut db = self.db.write().unwrap();
            if db.student_accounts.contains_key(&record.phone) {
                return Err("duplicate");
            }
            db.student_accounts
                .insert(record.phone.clone(), record.clone());

            // Ajoute ou met à jour l'entrée dans l'annuaire utilisateurs Admin (`users`)
            let mut list = db.users.as_array().cloned().unwrap_or_default();
            let full_name = format!("{} {}", record.first_name, record.last_name)
                .trim()
                .to_string();
            let entry = json!({
                "id": record.student_id,
                "name": if full_name.is_empty() { record.phone.clone() } else { full_name },
                "phone": record.phone,
                "classId": sanitize_str(&record.class_id, 60),
                "role": "student",
                "status": "approved",
                "authProvider": "phone",
                "createdAt": if record.created_at > 0 { record.created_at } else { now_ms() },
            });
            if let Some(existing) = list.iter_mut().find(|u| {
                u.get("id").and_then(Value::as_str) == Some(record.student_id.as_str())
                    || u.get("phone").and_then(Value::as_str) == Some(record.phone.as_str())
            }) {
                if let (Some(dst), Some(src)) = (existing.as_object_mut(), entry.as_object()) {
                    for (k, v) in src {
                        dst.insert(k.clone(), v.clone());
                    }
                }
            } else {
                list.insert(0, entry);
            }
            db.users = Value::Array(list);
            db.rev += 1;
            self.persist_locked(&db);
        }

        // Initialise le dossier élève CRDT avec son profil téléphone
        let mut profile = Map::new();
        profile.insert("firstName".into(), json!(record.first_name));
        profile.insert("lastName".into(), json!(record.last_name));
        profile.insert("phone".into(), json!(record.phone));
        profile.insert("authProvider".into(), json!("phone"));
        if !record.class_id.is_empty() {
            profile.insert("classId".into(), json!(record.class_id));
        }
        let verified = VerifiedStudent {
            uid: record.student_id.clone(),
            phone: record.phone.clone(),
            first_name: record.first_name.clone(),
            last_name: record.last_name.clone(),
            name: format!("{} {}", record.first_name, record.last_name)
                .trim()
                .to_string(),
            exp: now_ms() + 3_600_000,
        };
        let _ = self.merge_student_sync(
            &record.student_id,
            &json!({ "profile": Value::Object(profile) }),
            &[],
            Some(&verified),
            false,
        );

        Ok(record)
    }

    pub fn list_events(&self, limit: usize) -> Vec<Value> {
        let n = limit.clamp(1, MAX_EVENTS);
        let db = self.db.read().unwrap();
        db.events.iter().take(n).cloned().collect()
    }

    pub fn append_events(&self, items: &[Value], default_actor: &str) -> usize {
        let now = now_ms();
        let mut clean = Vec::new();
        for item in items.iter().take(25) {
            let msg = item
                .get("message")
                .and_then(Value::as_str)
                .map(|s| sanitize_str(s, 240))
                .unwrap_or_default();
            if msg.is_empty() {
                continue;
            }
            let id = item
                .get("id")
                .and_then(Value::as_str)
                .map(|s| sanitize_str(s, 64))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("e-{now}-{}", &random_hex(3)));
            let at = item
                .get("at")
                .and_then(Value::as_u64)
                .filter(|&n| n > 0)
                .unwrap_or(now);
            let ev_type = item
                .get("type")
                .and_then(Value::as_str)
                .map(|s| sanitize_str(s, 40))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "sync".to_string());
            let actor = item
                .get("actor")
                .and_then(Value::as_str)
                .map(|s| sanitize_str(s, 24))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| default_actor.to_string());
            clean.push(json!({
                "id": id,
                "at": at,
                "type": ev_type,
                "message": msg,
                "actor": actor,
            }));
        }
        if clean.is_empty() {
            return 0;
        }
        let count = clean.len();
        let mut db = self.db.write().unwrap();
        for ev in clean.into_iter().rev() {
            db.events.insert(0, ev);
        }
        db.events.truncate(MAX_EVENTS);
        db.rev += 1;
        self.persist_locked(&db);
        count
    }

    pub fn append_event(&self, ev_type: &str, message: &str, actor: &str) -> bool {
        self.append_events(
            &[json!({ "type": ev_type, "message": message, "actor": actor })],
            actor,
        ) > 0
    }

    fn empty_student_record(uid: &str, phone_user: Option<&VerifiedStudent>) -> Value {
        json!({
            "uid": uid,
            "email": "",
            "phone": phone_user.map(|u| u.phone.as_str()).unwrap_or(""),
            "authProvider": if phone_user.is_some_and(|u| !u.phone.is_empty()) { "phone" } else { "local" },
            "displayName": phone_user.map(|u| u.name.as_str()).unwrap_or(""),
            "photoURL": "",
            "stRev": 0,
            "resetAt": 0,
            "updatedAt": 0,
            "profile": {},
            "progress-revision": {},
            "progress-quiz": {},
            "progress-exercises": {},
            "progress-core": {},
        })
    }

    pub fn merge_student_sync(
        &self,
        student_id: &str,
        namespaces: &Value,
        events: &[Value],
        phone_user: Option<&VerifiedStudent>,
        reset: bool,
    ) -> Result<Value, String> {
        let effective_id = phone_user
            .map(|u| u.uid.as_str())
            .unwrap_or(student_id)
            .trim();
        if !is_valid_student_id(effective_id) {
            return Err("Identifiant élève invalide".into());
        }

        let now = now_ms();
        let mut db = self.db.write().unwrap();
        let current = db
            .students
            .get(effective_id)
            .cloned()
            .unwrap_or_else(|| Self::empty_student_record(effective_id, phone_user));
        let prev_st_rev = current
            .get("stRev")
            .and_then(Value::as_u64)
            .or_else(|| db.st_rev.get(effective_id).copied())
            .unwrap_or(0);
        let next_st_rev = prev_st_rev + 1;

        let next_phone = phone_user
            .map(|u| u.phone.as_str())
            .filter(|s| !s.is_empty())
            .or_else(|| current.get("phone").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();
        let next_provider = if !next_phone.is_empty() {
            "phone"
        } else {
            current
                .get("authProvider")
                .and_then(Value::as_str)
                .unwrap_or("local")
        }
        .to_string();
        let display_name = phone_user
            .map(|u| u.name.as_str())
            .filter(|s| !s.is_empty())
            .or_else(|| current.get("displayName").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();

        let mut next = current.clone();
        if let Some(obj) = next.as_object_mut() {
            obj.insert("uid".into(), json!(effective_id));
            obj.insert("phone".into(), json!(next_phone));
            obj.insert("authProvider".into(), json!(next_provider));
            obj.insert("displayName".into(), json!(display_name));
            obj.insert("stRev".into(), json!(next_st_rev));
            obj.insert("updatedAt".into(), json!(now));
            if reset {
                obj.insert("resetAt".into(), json!(now));
                obj.insert("progress-revision".into(), json!({}));
                obj.insert("progress-quiz".into(), json!({}));
                obj.insert("progress-exercises".into(), json!({}));
                obj.insert("progress-core".into(), json!({}));
            }
        }

        let mut updated: u64 = if reset { 4 } else { 0 };
        if let Some(ns_map) = namespaces.as_object() {
            if reset {
                if let Some(prof_in) = ns_map.get("profile").filter(|v| v.is_object()) {
                    let merged_prof = op_merge_progress(&json!({
                        "namespace": "profile",
                        "local": current.get("profile").cloned().unwrap_or_else(|| json!({})),
                        "remote": prof_in,
                    }));
                    if let Some(m) = merged_prof.get("merged") {
                        next["profile"] = m.clone();
                    }
                }
            } else {
                for &ns in STUDENT_NS {
                    let Some(incoming) = ns_map.get(ns).filter(|v| v.is_object()) else {
                        continue;
                    };
                    let res = op_merge_progress(&json!({
                        "namespace": ns,
                        "local": current.get(ns).cloned().unwrap_or_else(|| json!({})),
                        "remote": incoming,
                    }));
                    if let Some(m) = res.get("merged") {
                        next[ns] = m.clone();
                        updated += 1;
                    }
                }
            }
        }

        // Enrichit automatiquement le profil élève depuis le compte téléphone authentifié
        if let Some(pu) = phone_user
            && let Some(prof_obj) = next.get_mut("profile").and_then(Value::as_object_mut)
        {
            if prof_obj
                .get("firstName")
                .and_then(Value::as_str)
                .unwrap_or("")
                .is_empty()
            {
                prof_obj.insert("firstName".into(), json!(sanitize_str(&pu.first_name, 60)));
            }
            if prof_obj
                .get("lastName")
                .and_then(Value::as_str)
                .unwrap_or("")
                .is_empty()
            {
                prof_obj.insert("lastName".into(), json!(sanitize_str(&pu.last_name, 60)));
            }
            if !pu.phone.is_empty() {
                prof_obj.insert("phone".into(), json!(pu.phone));
            }
            prof_obj.insert("authProvider".into(), json!("phone"));
        }

        // Fusion et journalisation des événements élèves
        for ev in events.iter().take(15) {
            let msg = ev
                .get("message")
                .and_then(Value::as_str)
                .map(|s| sanitize_str(s, 240))
                .unwrap_or_default();
            if msg.is_empty() {
                continue;
            }
            let id = ev
                .get("id")
                .and_then(Value::as_str)
                .map(|s| sanitize_str(s, 64))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| format!("e-{now}-{}", &random_hex(3)));
            let at = ev.get("at").and_then(Value::as_u64).unwrap_or(now);
            let ev_type = ev
                .get("type")
                .and_then(Value::as_str)
                .map(|s| sanitize_str(s, 40))
                .filter(|s| !s.is_empty())
                .unwrap_or_else(|| "eleve".to_string());
            db.events.insert(
                0,
                json!({
                    "id": id,
                    "at": at,
                    "type": ev_type,
                    "message": msg,
                    "actor": "eleve",
                }),
            );
        }
        db.events.truncate(MAX_EVENTS);

        let summary = summarize_student_record(effective_id, &next);
        db.students.insert(effective_id.to_string(), next.clone());
        db.students_meta.insert(effective_id.to_string(), summary);
        db.st_rev.insert(effective_id.to_string(), next_st_rev);
        db.rev += 1;
        let pub_rev = db.pub_rev;
        self.persist_locked(&db);

        Ok(json!({
            "updated": updated,
            "rev": db.rev,
            "pubRev": pub_rev,
            "stRev": next_st_rev,
            "student": next,
        }))
    }

    pub fn get_student_sync_snapshot(
        &self,
        student_id: &str,
        since_pub: u64,
        since_st: u64,
        phone_user: Option<&VerifiedStudent>,
    ) -> Value {
        let effective_id = phone_user
            .map(|u| u.uid.as_str())
            .unwrap_or(student_id)
            .trim();
        let valid_st = phone_user.is_some() || is_valid_student_id(effective_id);
        let db = self.db.read().unwrap();
        let pub_rev = db.pub_rev;
        let st_rev = if valid_st {
            db.st_rev.get(effective_id).copied().unwrap_or(0)
        } else {
            0
        };
        if since_pub > 0 && pub_rev <= since_pub && st_rev <= since_st && (since_st > 0 || st_rev == 0)
        {
            return json!({
                "changed": false,
                "rev": pub_rev,
                "stRev": st_rev,
                "syncedAt": now_ms(),
            });
        }
        let student = if valid_st {
            db.students.get(effective_id).cloned()
        } else {
            None
        };
        json!({
            "changed": true,
            "rev": pub_rev,
            "stRev": st_rev,
            "overrides": db.overrides,
            "config": db.config,
            "student": student,
            "syncedAt": now_ms(),
        })
    }

    pub fn get_admin_sync_snapshot(&self, since: u64) -> Value {
        let db = self.db.read().unwrap();
        if since > 0 && db.rev <= since {
            return json!({
                "changed": false,
                "rev": db.rev,
                "pubRev": db.pub_rev,
                "syncedAt": now_ms(),
            });
        }
        let mut students_summary: Vec<Value> = db.students_meta.values().cloned().collect();
        students_summary.sort_by(|a, b| {
            let ba = b.get("lastActiveAt").and_then(Value::as_u64).unwrap_or(0);
            let aa = a.get("lastActiveAt").and_then(Value::as_u64).unwrap_or(0);
            ba.cmp(&aa)
        });
        let events: Vec<Value> = db.events.iter().take(120).cloned().collect();
        json!({
            "changed": true,
            "rev": db.rev,
            "pubRev": db.pub_rev,
            "overrides": db.overrides,
            "config": db.config,
            "users": db.users,
            "history": db.history,
            "events": events,
            "studentsSummary": students_summary,
            "syncedAt": now_ms(),
        })
    }

    /// Valide les overrides Studio côté backend via `json_engine` avant persistance.
    fn validate_incoming_overrides(incoming: &Value) -> Result<Value, String> {
        let Some(obj) = incoming.as_object() else {
            return Ok(json!({}));
        };
        let mut out = Map::new();
        for (path, entry) in obj {
            if is_forbidden_key(path) || !entry.is_object() {
                continue;
            }
            if is_override_tombstone(entry) {
                out.insert(path.clone(), entry.clone());
                continue;
            }
            let Some(raw_json) = entry.get("json").and_then(Value::as_str) else {
                return Err(format!("Publication invalide sur {path} : champ json manquant"));
            };
            let parsed_doc: Value = serde_json::from_str(raw_json)
                .map_err(|e| format!("JSON invalide dans la publication {path} : {e}"))?;
            let audit = json_engine::studio::op_studio_audit(&parsed_doc, path);
            let mut enriched = entry.clone();
            if let Some(m) = enriched.as_object_mut() {
                m.insert("rustValidated".into(), json!(true));
                if let Some(valid) = audit.get("valid").and_then(Value::as_bool) {
                    m.insert("schemaValid".into(), json!(valid));
                }
            }
            out.insert(path.clone(), enriched);
        }
        Ok(Value::Object(out))
    }

    pub fn merge_admin_sync(&self, namespaces: &Value, events: &[Value]) -> Result<Value, String> {
        let now = now_ms();
        let validated_ov = if let Some(ov) = namespaces.get("overrides").filter(|v| v.is_object()) {
            Some(Self::validate_incoming_overrides(ov)?)
        } else {
            None
        };

        {
            let mut db = self.db.write().unwrap();
            let mut updated: u64 = 0;
            let mut bump_pub_rev = false;

            if let Some(ns_obj) = namespaces.as_object() {
                if let Some(ref incoming_ov) = validated_ov {
                    db.overrides = merge_overrides_with_ttl(&db.overrides, incoming_ov, now, true);
                    bump_pub_rev = true;
                    updated += 1;
                }
                if let Some(incoming_cfg) = ns_obj.get("config").and_then(Value::as_object) {
                    let mut merged_cfg = db.config.as_object().cloned().unwrap_or_default();
                    for (k, v) in incoming_cfg {
                        if !is_forbidden_key(k) {
                            merged_cfg.insert(k.clone(), v.clone());
                        }
                    }
                    // Fusion fine de `unlockedChapters`
                    if db.config.get("unlockedChapters").is_some_and(Value::is_object)
                        || incoming_cfg
                            .get("unlockedChapters")
                            .is_some_and(Value::is_object)
                    {
                        let mut unlocked = db
                            .config
                            .get("unlockedChapters")
                            .and_then(Value::as_object)
                            .cloned()
                            .unwrap_or_default();
                        if let Some(inc_u) = incoming_cfg
                            .get("unlockedChapters")
                            .and_then(Value::as_object)
                        {
                            for (k, v) in inc_u {
                                if !is_forbidden_key(k) {
                                    unlocked.insert(k.clone(), v.clone());
                                }
                            }
                        }
                        merged_cfg.insert("unlockedChapters".into(), Value::Object(unlocked));
                    }
                    // Fusion fine de `pilotage` (`null` retire le suivi de la classe)
                    if db.config.get("pilotage").is_some_and(Value::is_object)
                        || incoming_cfg.get("pilotage").is_some_and(Value::is_object)
                    {
                        let mut next_pilot = db
                            .config
                            .get("pilotage")
                            .and_then(Value::as_object)
                            .cloned()
                            .unwrap_or_default();
                        if let Some(inc_p) =
                            incoming_cfg.get("pilotage").and_then(Value::as_object)
                        {
                            for (cid, val) in inc_p {
                                if is_forbidden_key(cid) {
                                    continue;
                                }
                                if val.is_null() {
                                    next_pilot.remove(cid);
                                } else if val.is_object() {
                                    next_pilot.insert(cid.clone(), val.clone());
                                }
                            }
                        }
                        merged_cfg.insert("pilotage".into(), Value::Object(next_pilot));
                    }
                    if let Some(hist) = merged_cfg
                        .get("announcementHistory")
                        .and_then(Value::as_array)
                    {
                        let capped: Vec<Value> = hist.iter().take(50).cloned().collect();
                        merged_cfg.insert("announcementHistory".into(), Value::Array(capped));
                    }
                    db.config = Value::Object(merged_cfg);
                    bump_pub_rev = true;
                    updated += 1;
                }
                if let Some(users_arr) = ns_obj.get("users").filter(|v| v.is_array()) {
                    db.users = users_arr.clone();
                    updated += 1;
                }
                if let Some(hist_obj) = ns_obj.get("history").filter(|v| v.is_object()) {
                    db.history = hist_obj.clone();
                    updated += 1;
                }
            }

            let mut ev_added = 0usize;
            for ev in events.iter().take(20) {
                let msg = ev
                    .get("message")
                    .and_then(Value::as_str)
                    .map(|s| sanitize_str(s, 240))
                    .unwrap_or_default();
                if msg.is_empty() {
                    continue;
                }
                let id = ev
                    .get("id")
                    .and_then(Value::as_str)
                    .map(|s| sanitize_str(s, 64))
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| format!("e-{now}-{}", &random_hex(3)));
                let at = ev.get("at").and_then(Value::as_u64).unwrap_or(now);
                let ev_type = ev
                    .get("type")
                    .and_then(Value::as_str)
                    .map(|s| sanitize_str(s, 40))
                    .filter(|s| !s.is_empty())
                    .unwrap_or_else(|| "admin".to_string());
                db.events.insert(
                    0,
                    json!({
                        "id": id,
                        "at": at,
                        "type": ev_type,
                        "message": msg,
                        "actor": "admin",
                    }),
                );
                ev_added += 1;
            }
            db.events.truncate(MAX_EVENTS);

            if updated > 0 || ev_added > 0 {
                db.rev += 1;
                if bump_pub_rev {
                    db.pub_rev += 1;
                }
                self.persist_locked(&db);
            }
        }

        let mut snap = self.get_admin_sync_snapshot(0);
        if let Some(obj) = snap.as_object_mut() {
            obj.insert("updated".into(), json!(1));
        }
        Ok(snap)
    }

    pub fn get_admin_student_detail(&self, student_id: &str) -> Value {
        let sid = student_id.trim();
        if !is_valid_admin_lookup_id(sid) {
            return json!({
                "found": false,
                "studentId": sid,
                "record": null,
                "summary": null,
            });
        }
        let db = self.db.read().unwrap();
        let dir_entry = db.users.as_array().and_then(|arr| {
            arr.iter().find(|u| {
                u.get("id").and_then(Value::as_str) == Some(sid)
                    || u.get("studentId").and_then(Value::as_str) == Some(sid)
            })
        });

        let Some(rec) = db.students.get(sid) else {
            let phone = dir_entry
                .and_then(|d| d.get("phone"))
                .and_then(Value::as_str)
                .filter(|&p| p != "—")
                .unwrap_or("");
            let email = dir_entry
                .and_then(|d| d.get("email"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let class_id = dir_entry
                .and_then(|d| d.get("classId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let school = dir_entry
                .and_then(|d| d.get("school"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let name = dir_entry
                .and_then(|d| d.get("name"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let auth_provider = dir_entry
                .and_then(|d| d.get("authProvider"))
                .and_then(Value::as_str)
                .unwrap_or(if !phone.is_empty() { "phone" } else { "local" });
            let created_at = dir_entry
                .and_then(|d| d.get("createdAt"))
                .and_then(Value::as_u64)
                .unwrap_or(0);
            return json!({
                "found": false,
                "studentId": sid,
                "record": {
                    "uid": sid,
                    "displayName": name,
                    "phone": phone,
                    "email": email,
                    "authProvider": auth_provider,
                    "stRev": 0,
                    "updatedAt": created_at,
                    "profile": {
                        "firstName": "",
                        "lastName": "",
                        "classId": class_id,
                        "phone": phone,
                        "email": email,
                        "school": school,
                    },
                    "progress-revision": {},
                    "progress-quiz": {},
                    "progress-exercises": {},
                    "progress-core": {},
                },
                "summary": null,
            });
        };

        let summary = summarize_student_record(sid, rec);
        json!({
            "found": true,
            "studentId": sid,
            "record": rec,
            "summary": summary,
        })
    }

    pub fn get_admin_class_sensors(&self, class_id: &str, chapter_id: &str) -> Vec<Value> {
        let cid = sanitize_str(class_id, 64);
        let chid = sanitize_str(chapter_id, 96);
        if cid.is_empty() || chid.is_empty() {
            return Vec::new();
        }
        let key = format!("{cid}::{chid}");
        let db = self.db.read().unwrap();
        let users_list = db.users.as_array().cloned().unwrap_or_default();
        let mut users_by_id = HashMap::new();
        for u in &users_list {
            if let Some(id) = u.get("id").and_then(Value::as_str) {
                users_by_id.insert(id.to_string(), u);
            }
        }
        let is_eligible = |sid: &str| -> bool {
            let Some(u) = users_by_id.get(sid) else {
                return true;
            };
            let role = u.get("role").and_then(Value::as_str).unwrap_or("student");
            let status = u.get("status").and_then(Value::as_str).unwrap_or("approved");
            role != "prof" && role != "admin" && status == "approved"
        };

        let mut by_id: HashMap<String, Value> = HashMap::new();
        for (sid, rec) in &db.students {
            let p_cid = rec
                .get("profile")
                .and_then(|p| p.get("classId"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let has_ch = rec
                .get("progress-revision")
                .and_then(|m| m.get(&key))
                .is_some()
                || rec
                    .get("progress-quiz")
                    .and_then(|m| m.get(&key))
                    .is_some()
                || rec
                    .get("progress-exercises")
                    .and_then(|m| m.get(&key))
                    .is_some();
            if is_eligible(sid) && (p_cid == cid || (p_cid.is_empty() && has_ch)) {
                by_id.insert(
                    sid.clone(),
                    extract_chapter_sensor_slice(sid, rec, &cid, &chid),
                );
            }
        }

        for u in &users_list {
            let Some(uid) = u.get("id").and_then(Value::as_str) else {
                continue;
            };
            if by_id.contains_key(uid) || !is_eligible(uid) {
                continue;
            }
            if u.get("classId").and_then(Value::as_str) != Some(cid.as_str()) {
                continue;
            }
            let phone = u
                .get("phone")
                .and_then(Value::as_str)
                .filter(|&p| p != "—")
                .unwrap_or("");
            let email = u.get("email").and_then(Value::as_str).unwrap_or("");
            let name = u
                .get("name")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(if !phone.is_empty() { phone } else { uid });
            let provider = u
                .get("authProvider")
                .and_then(Value::as_str)
                .unwrap_or(if !phone.is_empty() { "phone" } else { "local" });
            by_id.insert(
                uid.to_string(),
                json!({
                    "studentId": uid,
                    "name": name,
                    "phone": phone,
                    "email": email,
                    "authProvider": provider,
                    "revPct": 0,
                    "quizBest": null,
                    "quizAttempts": 0,
                    "quizAnsweredPct": 0,
                    "exercises": {},
                    "exercisesDone": 0,
                    "lastActiveAt": 0,
                }),
            );
        }

        by_id.into_values().collect()
    }

    pub fn admin_update_user(&self, account_id: &str, patch: &Value) -> Result<(), (u16, String)> {
        let uid = account_id.trim();
        if !is_valid_admin_lookup_id(uid) {
            return Err((400, "Identifiant compte invalide".into()));
        }
        let now = now_ms();
        let mut clean = Map::new();
        if let Some(name) = patch.get("name").and_then(Value::as_str)
            && !name.trim().is_empty()
        {
            clean.insert("name".into(), json!(sanitize_str(name, 100)));
        }
        if let Some(cid) = patch.get("classId").and_then(Value::as_str) {
            clean.insert("classId".into(), json!(sanitize_str(cid, 60)));
        }
        if let Some(role) = patch.get("role").and_then(Value::as_str)
            && matches!(role, "prof" | "student")
        {
            clean.insert("role".into(), json!(role));
        }
        if let Some(status) = patch.get("status").and_then(Value::as_str)
            && matches!(status, "approved" | "pending" | "rejected")
        {
            clean.insert("status".into(), json!(status));
        }
        if let Some(prof_id) = patch.get("profId").and_then(Value::as_str) {
            clean.insert("profId".into(), json!(sanitize_str(prof_id, 80)));
        }
        if let Some(school) = patch.get("school").and_then(Value::as_str) {
            clean.insert("school".into(), json!(sanitize_str(school, 100)));
        }
        if let Some(phone) = patch.get("phone").and_then(Value::as_str) {
            clean.insert("phone".into(), json!(sanitize_str(phone, 40)));
        }

        let label_for_event = clean
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or(uid)
            .to_string();

        {
            let mut db = self.db.write().unwrap();
            let mut list = db.users.as_array().cloned().unwrap_or_default();
            if let Some(existing) = list
                .iter_mut()
                .find(|u| u.get("id").and_then(Value::as_str) == Some(uid))
            {
                if let Some(obj) = existing.as_object_mut() {
                    for (k, v) in &clean {
                        obj.insert(k.clone(), v.clone());
                    }
                    obj.insert("updatedAt".into(), json!(now));
                }
            } else {
                list.insert(
                    0,
                    json!({
                        "id": uid,
                        "name": clean.get("name").and_then(Value::as_str).unwrap_or("Compte"),
                        "phone": clean.get("phone").and_then(Value::as_str).unwrap_or("—"),
                        "classId": clean.get("classId").and_then(Value::as_str).unwrap_or(""),
                        "role": clean.get("role").and_then(Value::as_str).unwrap_or("student"),
                        "status": clean.get("status").and_then(Value::as_str).unwrap_or("approved"),
                        "profId": clean.get("profId").and_then(Value::as_str).unwrap_or(""),
                        "school": clean.get("school").and_then(Value::as_str).unwrap_or(""),
                        "createdAt": now,
                        "updatedAt": now,
                    }),
                );
            }
            db.users = Value::Array(list);

            // Synchronise `student_accounts` téléphone si présent
            let new_cid = clean.get("classId").and_then(Value::as_str);
            let new_name = clean.get("name").and_then(Value::as_str);
            if new_cid.is_some() || new_name.is_some() {
                for acc in db.student_accounts.values_mut() {
                    if acc.student_id == uid {
                        acc.updated_at = now;
                        if let Some(c) = new_cid {
                            acc.class_id = c.to_string();
                        }
                        if let Some(nm) = new_name {
                            let mut parts = nm.split_whitespace();
                            if let Some(first) = parts.next() {
                                acc.first_name = first.to_string();
                            }
                            let rest: Vec<&str> = parts.collect();
                            if !rest.is_empty() {
                                acc.last_name = rest.join(" ");
                            }
                        }
                    }
                }
            }

            // Synchronise `students[uid].profile.classId` et `students_meta[uid]`
            if let Some(c) = new_cid
                && let Some(rec) = db.students.get_mut(uid)
            {
                let next_st_rev = rec.get("stRev").and_then(Value::as_u64).unwrap_or(0) + 1;
                rec["updatedAt"] = json!(now);
                rec["stRev"] = json!(next_st_rev);
                if !rec["profile"].is_object() {
                    rec["profile"] = json!({});
                }
                rec["profile"]["classId"] = json!(c);
                let rec_snapshot = rec.clone();
                let next_summary = summarize_student_record(uid, &rec_snapshot);
                db.students_meta.insert(uid.to_string(), next_summary);
                db.st_rev.insert(uid.to_string(), next_st_rev);
            }

            db.rev += 1;
            self.persist_locked(&db);
        }

        self.append_event(
            "user-config",
            &format!("Compte {label_for_event} mis à jour"),
            "admin",
        );
        Ok(())
    }

    pub fn admin_set_student_password(
        &self,
        account_id: &str,
        phone: &str,
        new_password: &str,
    ) -> Result<(), (u16, String)> {
        if !(6..=128).contains(&new_password.len()) {
            return Err((
                400,
                "Le mot de passe doit contenir au moins 6 caractères.".into(),
            ));
        }
        let target_phone = {
            let mut db = self.db.write().unwrap();
            let mut key: Option<String> = db
                .student_accounts
                .iter()
                .find(|(_, acc)| acc.student_id == account_id)
                .map(|(ph, _)| ph.clone());
            if key.is_none()
                && !phone.is_empty()
                && let Some((norm_ph, _)) = normalize_phone(phone)
                && db.student_accounts.contains_key(&norm_ph)
            {
                key = Some(norm_ph);
            }
            let Some(ph_key) = key else {
                return Err((
                    404,
                    "Aucun compte téléphone associé à cet utilisateur (les comptes Google se gèrent via Google)."
                        .into(),
                ));
            };
            let (salt, hash) = hash_passcode(new_password, None);
            if let Some(acc) = db.student_accounts.get_mut(&ph_key) {
                acc.salt = salt;
                acc.hash = hash;
                acc.updated_at = now_ms();
            }
            db.rev += 1;
            self.persist_locked(&db);
            ph_key
        };
        self.append_event(
            "user-password",
            &format!("Mot de passe réinitialisé pour {target_phone}"),
            "admin",
        );
        Ok(())
    }

    pub fn admin_delete_user(&self, account_id: &str) -> Result<(), (u16, String)> {
        let uid = account_id.trim();
        if !is_valid_admin_lookup_id(uid) {
            return Err((400, "Identifiant compte invalide".into()));
        }
        {
            let mut db = self.db.write().unwrap();
            if let Some(arr) = db.users.as_array_mut() {
                arr.retain(|u| u.get("id").and_then(Value::as_str) != Some(uid));
            }
            db.student_accounts.retain(|_, acc| acc.student_id != uid);
            db.students.remove(uid);
            db.students_meta.remove(uid);
            db.st_rev.remove(uid);
            db.rev += 1;
            self.persist_locked(&db);
        }
        self.append_event("user-delete", &format!("Compte {uid} supprimé"), "admin");
        Ok(())
    }
}
