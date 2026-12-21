//! Sessions isolées du moteur applicatif Rust côté serveur (`mathix_backend::engine`).
//!
//! Exécute `mathix_frontend::App`, `json_engine` et `math_engine` 100 % côté backend :
//! - Le moteur distant reste natif. Les deux WASM d’interface permettent le repli hors ligne.
//! - Chaque onglet dispose de sa propre instance `App` isolée par `X-Mathix-Session` (TTL 2 h).
//! - Cloisonnement cryptographique Élève / Admin : une session élève ne peut jamais activer
//!   `isAdmin` ni appeler une opération Admin ; une session Admin ne peut passer `admin_authed`
//!   à `true` que si l'en-tête HTTP `Authorization: Bearer <token>` est vérifié par le serveur.
//! - Résolution directe des effets `"fetch"` (`public/data/**`) en mémoire Rust sur le serveur
//!   (zéro aller-retour HTTP intermédiaire pour charger les manifestes, leçons, quiz ou examens).

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, RwLock};
use std::time::SystemTime;

use serde_json::{json, Value};

use crate::auth::{now_ms, random_hex};
use mathix_frontend::App;

const SESSION_TTL_MS: u64 = 2 * 60 * 60 * 1000;
const MAX_SESSIONS: usize = 2048;
const MAX_SERVER_FETCH_PASSES: usize = 10;

const ADMIN_ONLY_OPS: &[&str] = &[
    "auth-status",
    "auth-result",
    "health-result",
    "media-result",
    "media-uploaded",
    "studio-import-files-loaded",
    "admin-student-detail-result",
    "admin-class-sensors-result",
    "admin-user-mutate-result",
];

#[derive(Clone)]
struct CachedDoc {
    mtime: Option<SystemTime>,
    size: u64,
    value: Arc<Value>,
}

pub struct DataCatalog {
    public_dir: PathBuf,
    cache: RwLock<HashMap<String, CachedDoc>>,
}

impl DataCatalog {
    pub fn new(root_dir: &Path) -> Self {
        let p1 = root_dir.join("public");
        let p2 = root_dir.join("dist").join("public");
        let public_dir = if p1.is_dir() {
            p1
        } else if p2.is_dir() {
            p2
        } else {
            p1
        };
        Self {
            public_dir,
            cache: RwLock::new(HashMap::new()),
        }
    }

    /// Lit un document JSON du corpus `public/data/...` avec revalidation `mtime` + `size` O(1).
    pub fn load_doc(&self, raw_id: &str) -> Option<Arc<Value>> {
        let clean = raw_id.trim().trim_start_matches('/');
        let rel = clean.strip_prefix("public/").unwrap_or(clean);
        if rel.is_empty()
            || !rel.starts_with("data/")
            || rel.split('/').any(|s| s.is_empty() || s == "." || s == ".." || s.starts_with('.'))
        {
            return None;
        }
        let full = self.public_dir.join(rel);
        let meta = fs::metadata(&full).ok()?;
        if !meta.is_file() {
            return None;
        }
        let mtime = meta.modified().ok();
        let size = meta.len();

        if let Some(hit) = self.cache.read().unwrap().get(rel)
            && hit.size == size
            && hit.mtime == mtime
        {
            return Some(hit.value.clone());
        }

        let bytes = fs::read(&full).ok()?;
        let parsed: Arc<Value> = Arc::new(serde_json::from_slice(&bytes).ok()?);
        self.cache.write().unwrap().insert(
            rel.to_string(),
            CachedDoc {
                mtime,
                size,
                value: parsed.clone(),
            },
        );
        Some(parsed)
    }
}

struct SessionSlot {
    is_admin: bool,
    last_used_ms: u64,
    app: App,
}

pub struct EngineHub {
    catalog: DataCatalog,
    sessions: RwLock<HashMap<String, Arc<Mutex<SessionSlot>>>>,
}

impl EngineHub {
    pub fn new(root_dir: &Path) -> Self {
        Self {
            catalog: DataCatalog::new(root_dir),
            sessions: RwLock::new(HashMap::new()),
        }
    }

    pub fn active_sessions_count(&self) -> usize {
        self.sessions.read().unwrap().len()
    }

    fn prune_sessions(&self, now: u64) {
        let mut map = self.sessions.write().unwrap();
        map.retain(|_, slot| {
            slot.try_lock()
                .map(|g| now.saturating_sub(g.last_used_ms) < SESSION_TTL_MS)
                .unwrap_or(true)
        });
        if map.len() >= MAX_SESSIONS {
            let mut oldest_key: Option<(String, u64)> = None;
            for (k, slot) in map.iter() {
                if let Ok(g) = slot.try_lock() {
                    match &oldest_key {
                        None => oldest_key = Some((k.clone(), g.last_used_ms)),
                        Some((_, ts)) if g.last_used_ms < *ts => {
                            oldest_key = Some((k.clone(), g.last_used_ms));
                        }
                        _ => {}
                    }
                }
            }
            if let Some((k, _)) = oldest_key {
                map.remove(&k);
            }
        }
    }

    pub fn dispatch(
        &self,
        session_id_opt: Option<&str>,
        scope_is_admin: bool,
        admin_token_verified: bool,
        mut req: Value,
    ) -> (String, Value) {
        let now = req
            .get("now")
            .and_then(Value::as_u64)
            .filter(|&n| n > 0)
            .unwrap_or_else(now_ms);
        req["now"] = json!(now);

        let op = req
            .get("op")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();

        if op == "macros" {
            let sid = session_id_opt
                .filter(|s| is_valid_session_id(s))
                .map(str::to_string)
                .unwrap_or_else(|| format!("mxs-{}", random_hex(16)));
            return (
                sid,
                json!({
                    "ok": true,
                    "sessionId": session_id_opt,
                    "macros": mathix_frontend::math_html::katex_macros_json(),
                }),
            );
        }

        let sid = session_id_opt
            .filter(|s| is_valid_session_id(s))
            .map(str::to_string)
            .unwrap_or_else(|| format!("mxs-{}", random_hex(16)));

        if op == "init" {
            self.prune_sessions(now);
            let is_admin = scope_is_admin
                && req
                    .get("isAdmin")
                    .and_then(Value::as_bool)
                    .unwrap_or(false);
            req["isAdmin"] = json!(is_admin);
            let mut app = App::new();
            let mut resp = self.run_and_resolve_fetches(&mut app, "init", &req, now);
            let slot = Arc::new(Mutex::new(SessionSlot {
                is_admin,
                last_used_ms: now,
                app,
            }));
            self.sessions.write().unwrap().insert(sid.clone(), slot);
            if let Some(obj) = resp.as_object_mut() {
                obj.insert("sessionId".into(), json!(sid));
            }
            return (sid, resp);
        }

        let slot_opt = self.sessions.read().unwrap().get(&sid).cloned();
        let Some(slot) = slot_opt else {
            return (
                sid.clone(),
                json!({
                    "ok": false,
                    "reinit": true,
                    "sessionId": sid,
                    "error": "Session moteur expirée ou redémarrée",
                    "effects": [],
                }),
            );
        };

        let mut guard = slot.lock().unwrap();
        guard.last_used_ms = now;

        // Cloisonnement strict Élève vs Admin côté serveur Rust
        if !guard.is_admin {
            if ADMIN_ONLY_OPS.contains(&op.as_str()) {
                return (
                    sid,
                    json!({
                        "ok": false,
                        "error": "Opération réservée à l'administration",
                        "effects": [],
                    }),
                );
            }
            if op == "event"
                && let Some(act) = req.get("action").and_then(Value::as_str)
                && (act.starts_with("admin-") || act.starts_with("studio-"))
            {
                return (
                    sid,
                    json!({
                        "ok": false,
                        "error": "Action réservée à l'administration",
                        "effects": [],
                    }),
                );
            }
        } else {
            // Session Admin : le serveur vérifie cryptographiquement le jeton Bearer HMAC
            if op == "auth-status"
                && req.get("authenticated").and_then(Value::as_bool) == Some(true)
                && !admin_token_verified
            {
                req["authenticated"] = json!(false);
            }
            if op == "auth-result"
                && req.get("ok").and_then(Value::as_bool) == Some(true)
                && !admin_token_verified
            {
                req["ok"] = json!(false);
                req["error"] = json!("Jeton administrateur invalide ou absent.");
            }
            if guard.app.store.admin_authed && !admin_token_verified && op == "event" {
                let act = req.get("action").and_then(Value::as_str).unwrap_or("");
                if act != "admin-login" && act != "admin-logout" {
                    let expire_req = json!({
                        "op": "auth-result",
                        "ok": false,
                        "error": "Session expirée. Reconnectez-vous.",
                        "now": now,
                    });
                    let mut resp =
                        self.run_and_resolve_fetches(&mut guard.app, "auth-result", &expire_req, now);
                    if let Some(obj) = resp.as_object_mut() {
                        obj.insert("sessionId".into(), json!(sid));
                    }
                    return (sid, resp);
                }
            }
        }

        let mut resp = self.run_and_resolve_fetches(&mut guard.app, &op, &req, now);
        if let Some(obj) = resp.as_object_mut() {
            obj.insert("sessionId".into(), json!(sid));
        }
        (sid, resp)
    }

    fn run_and_resolve_fetches(&self, app: &mut App, op: &str, req: &Value, now: u64) -> Value {
        let mut resp = app.handle(op, req);
        let Some(Value::Array(initial_effects)) = resp.get_mut("effects").map(Value::take) else {
            return resp;
        };

        let mut accumulated: Vec<Value> = Vec::with_capacity(initial_effects.len() + 8);
        let mut current_batch = initial_effects;

        for _pass in 0..MAX_SERVER_FETCH_PASSES {
            let mut local_fetches: Vec<String> = Vec::new();
            for eff in std::mem::take(&mut current_batch) {
                if eff.get("type").and_then(Value::as_str) == Some("fetch")
                    && let Some(id) = eff.get("id").and_then(Value::as_str)
                {
                    let clean = id.trim().trim_start_matches('/');
                    let rel = clean.strip_prefix("public/").unwrap_or(clean);
                    if rel.starts_with("data/") {
                        local_fetches.push(id.to_string());
                        continue;
                    }
                }
                accumulated.push(eff);
            }

            if local_fetches.is_empty() {
                break;
            }

            let mut next_batch = Vec::new();
            for fid in local_fetches {
                let doc_opt = self.catalog.load_doc(&fid);
                let mut fetch_req = json!({
                    "op": "fetch-result",
                    "id": fid,
                    "ok": doc_opt.is_some(),
                    "now": now,
                });
                fetch_req["data"] = doc_opt.map_or(Value::Null, |d| Value::clone(&d));
                let mut sub_resp = app.handle("fetch-result", &fetch_req);
                if let Some(Value::Array(arr)) = sub_resp.get_mut("effects").map(Value::take) {
                    next_batch.extend(arr);
                }
            }
            current_batch = next_batch;
        }

        // Si après MAX_SERVER_FETCH_PASSES il reste encore des effets, on les conserve tels quels.
        accumulated.extend(current_batch);

        resp["effects"] = Value::Array(coalesce_turn_effects(accumulated));
        resp
    }
}

fn is_valid_session_id(s: &str) -> bool {
    let len = s.len();
    (8..=96).contains(&len)
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// Coalesce les effets intermédiaires générés lors de la résolution synchrone des `fetch` :
/// - Un seul `mount` final sur `#app` (qui hérite du premier `navKind` non-`none` du tour pour
///   préserver les View Transitions fluides sans flasher l'écran squelette intermédiaire).
/// - Un seul `sync-shell` et un seul `sync-blanks` (les plus récents), placés juste avant le
///   `mount` final afin que `deferShellIntoNav` et `hydrateMath` disposent de l'état exact.
/// - Les `patch` visant l'intérieur de `#app` émis *avant* un `mount(#app)` complet sont purgés.
/// - `hide-splash` est placé tout à la fin du tour une fois le HTML final prêt.
fn coalesce_turn_effects(effects: Vec<Value>) -> Vec<Value> {
    if effects.len() <= 1 {
        return effects;
    }

    let mut last_app_mount_idx: Option<usize> = None;
    let mut first_nav_kind: Option<String> = None;
    let mut first_nav_dir: String = String::new();
    let mut last_sync_shell: Option<Value> = None;
    let mut last_sync_blanks: Option<Value> = None;
    let mut has_hide_splash = false;

    for (idx, e) in effects.iter().enumerate() {
        let etype = e.get("type").and_then(Value::as_str).unwrap_or("");
        match etype {
            "mount" => {
                let sel = e.get("selector").and_then(Value::as_str).unwrap_or("#app");
                if sel == "#app" {
                    last_app_mount_idx = Some(idx);
                    let nk = e
                        .get("navKind")
                        .or_else(|| e.get("transition"))
                        .and_then(Value::as_str)
                        .unwrap_or("none");
                    if first_nav_kind.is_none() && nk != "none" {
                        first_nav_kind = Some(nk.to_string());
                        first_nav_dir = e
                            .get("navDir")
                            .and_then(Value::as_str)
                            .unwrap_or("")
                            .to_string();
                    }
                }
            }
            "sync-shell" => {
                last_sync_shell = Some(e.clone());
            }
            "sync-blanks" => {
                last_sync_blanks = Some(e.clone());
            }
            "hide-splash" => {
                has_hide_splash = true;
            }
            _ => {}
        }
    }

    let mut out = Vec::with_capacity(effects.len());
    for (idx, mut e) in effects.into_iter().enumerate() {
        let etype = e.get("type").and_then(Value::as_str).unwrap_or("");
        match etype {
            "hide-splash" | "sync-shell" | "sync-blanks" => {
                // Réinsérés dans le bon ordre autour du mount final (ou en fin de liste).
            }
            "mount" => {
                let sel = e.get("selector").and_then(Value::as_str).unwrap_or("#app");
                if sel == "#app" && Some(idx) != last_app_mount_idx {
                    continue;
                }
                if sel == "#app" {
                    if let Some(bs) = last_sync_blanks.take() {
                        out.push(bs);
                    }
                    if let Some(sh) = last_sync_shell.take() {
                        out.push(sh);
                    }
                    let cur_nk = e
                        .get("navKind")
                        .or_else(|| e.get("transition"))
                        .and_then(Value::as_str)
                        .unwrap_or("none");
                    if cur_nk == "none"
                        && let Some(ref nk) = first_nav_kind
                        && let Some(obj) = e.as_object_mut()
                    {
                        obj.insert("navKind".into(), json!(nk));
                        if !first_nav_dir.is_empty() {
                            obj.insert("navDir".into(), json!(first_nav_dir));
                        }
                    }
                }
                out.push(e);
            }
            "patch" => {
                // Tout patch émis avant un remplacement complet de `#app` est obsolète.
                if let Some(last_m) = last_app_mount_idx
                    && idx < last_m
                {
                    let sel = e.get("selector").and_then(Value::as_str).unwrap_or("");
                    if sel != "#adm-sb-toggle" {
                        continue;
                    }
                }
                out.push(e);
            }
            _ => out.push(e),
        }
    }

    if let Some(bs) = last_sync_blanks {
        out.push(bs);
    }
    if let Some(sh) = last_sync_shell {
        out.push(sh);
    }
    if has_hide_splash {
        out.push(json!({ "type": "hide-splash" }));
    }
    out
}
