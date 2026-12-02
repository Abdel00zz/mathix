//! `mathix-server` — serveur HTTP + API persistante + moteurs Rust intégrés
//! (zéro dépendance externe, multi-thread `std::net::TcpListener`).
//! Aligne 1:1 ses routes `/api/auth`, `/api/sync`, `/api/events`, `/api/store/*`, `/api/health`
//! avec les fonctions Serverless Vercel + Upstash Redis (`/api/*`).

mod auth;
mod http;
mod media;
mod pool;
mod store;

use serde_json::{json, Value};
use std::env;
use std::fs;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Instant, UNIX_EPOCH};

use auth::{
    authenticate_passcode, authenticate_student_phone, build_student_cookie_header,
    get_auth_status, get_student_auth_status, refresh_admin_token, refresh_student_token,
    register_student_phone, revoke_student_request, verify_admin_request, verify_student_request,
    RateLimiter,
};
use http::{
    compute_weak_etag, etag_matches, is_same_origin_request, mime_for_path, read_request,
    safe_resolve_under, write_json, write_json_with_headers, write_response, HttpRequest,
    ReadError,
};
use pool::ThreadPool;
use store::{
    is_admin_only_read_ns, is_admin_write_ns, is_valid_key, is_valid_ns, is_valid_student_id,
    Store,
};

const SERVER_VERSION: &str = "2.4.0";

struct AppState {
    vroot: PathBuf,
    public_dir: PathBuf,
    store: Store,
    rate_limiter: RateLimiter,
    pool: Arc<ThreadPool>,
    started_at: Instant,
}

/// Parse une ligne `.env` (clé=valeur) en ignorant les commentaires et en déquotant les chaînes.
fn parse_dotenv_line(raw_line: &str) -> Option<(String, String)> {
    let line = raw_line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let line = line.strip_prefix("export ").map(str::trim).unwrap_or(line);
    let (raw_key, raw_val) = line.split_once('=')?;
    let key = raw_key.trim();
    if key.is_empty() || !key.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') {
        return None;
    }
    let mut val = raw_val.trim();
    if (val.starts_with('"') && val.ends_with('"') && val.len() >= 2)
        || (val.starts_with('\'') && val.ends_with('\'') && val.len() >= 2)
    {
        val = &val[1..val.len() - 1];
    }
    Some((key.to_string(), val.to_string()))
}

/// Charge `.env` dans les variables d'environnement sans jamais écraser une variable déjà définie.
fn load_dotenv(env_file: &Path) {
    let Ok(raw) = fs::read_to_string(env_file) else {
        return;
    };
    for line in raw.lines() {
        if let Some((key, val)) = parse_dotenv_line(line) {
            if env::var_os(&key).is_none() {
                // SAFETY: appelé une seule fois dans `main()` avant la création du pool de threads.
                unsafe { env::set_var(&key, &val) };
            }
        }
    }
}

fn resolve_worker_count() -> usize {
    if let Ok(raw) = env::var("MATHIX_WORKERS") {
        if let Ok(n) = raw.trim().parse::<usize>() {
            return n.clamp(2, 64);
        }
    }
    std::thread::available_parallelism()
        .map(|n| (n.get() * 2).clamp(4, 32))
        .unwrap_or(8)
}

fn resolve_port() -> u16 {
    let parse_port = |key: &str| -> Option<u16> {
        env::var(key)
            .ok()
            .and_then(|s| s.trim().parse::<u16>().ok())
            .filter(|&p| p > 0)
    };
    if let Some(p) = parse_port("MATHIX_PORT") {
        return p;
    }
    let env_port = env::var("PORT").ok();
    let nginx_port = env::var("NGINX_PORT").ok();
    if let Some(ep) = env_port {
        if nginx_port.as_deref() != Some(ep.as_str()) {
            if let Ok(p) = ep.trim().parse::<u16>() {
                if p > 0 {
                    return p;
                }
            }
        }
    }
    parse_port("DEFAULT_APP_PORT").unwrap_or(3000)
}

fn resolve_root() -> PathBuf {
    if let Ok(custom) = env::var("MATHIX_ROOT") {
        let p = PathBuf::from(custom);
        if let Ok(c) = fs::canonicalize(&p) {
            return c;
        }
    }
    if let Ok(cwd) = env::current_dir() {
        if cwd.join("index.html").is_file() {
            return fs::canonicalize(&cwd).unwrap_or(cwd);
        }
    }
    if let Ok(exe) = env::current_exe() {
        if let Some(parent) = exe.parent().and_then(Path::parent) {
            if parent.join("index.html").is_file() {
                return fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
            }
        }
    }
    env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

fn parse_json_body(body: &[u8]) -> Result<Value, &'static str> {
    if body.is_empty() {
        return Ok(json!({}));
    }
    let text = std::str::from_utf8(body).map_err(|_| "corps UTF-8 invalide")?;
    if text.trim().is_empty() {
        return Ok(json!({}));
    }
    serde_json::from_str(text).map_err(|_| "corps JSON invalide")
}

fn client_ip(stream: &TcpStream, req: &HttpRequest) -> String {
    if let Some(fwd) = req.headers.get("x-forwarded-for") {
        if let Some(first) = fwd.split(',').next() {
            let trimmed = first.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    stream
        .peer_addr()
        .map(|a| a.ip().to_string())
        .unwrap_or_else(|_| "local".to_string())
}

fn serve_static(stream: &mut TcpStream, req: &HttpRequest, state: &AppState) {
    let lookup_path = if req.pathname == "/admin/" || req.pathname == "/admin" {
        "/admin/index.html"
    } else if req.pathname == "/favicon.ico" {
        "/public/logo.png"
    } else {
        req.pathname.as_str()
    };

    if !is_allowed_static_path(lookup_path) {
        write_json(stream, &req.method, 403, &json!({ "error": "accès interdit" }).to_string());
        return;
    }

    let resolved = match safe_resolve_under(&state.vroot, lookup_path) {
        Ok(p) if p.is_file() => p,
        Err("traversée de chemin interdite" | "chemin hors racine interdit" | "octet nul interdit") => {
            write_json(stream, &req.method, 403, &json!({ "error": "interdit" }).to_string());
            return;
        }
        _ => match safe_resolve_under(&state.public_dir, lookup_path) {
            Ok(p) if p.is_file() => p,
            _ => {
            let accept = req.headers.get("accept").map(String::as_str).unwrap_or("");
            if accept.contains("text/html") {
                let nf = state.vroot.join("404.html");
                if let Ok(bytes) = fs::read(&nf) {
                    write_response(
                        stream,
                        &req.method,
                        404,
                        Some("text/html; charset=utf-8"),
                        &bytes,
                        &[("Cache-Control", "no-cache")],
                    );
                    return;
                }
            }
            write_json(
                stream,
                &req.method,
                404,
                &json!({ "error": format!("fichier introuvable : {}", req.pathname) }).to_string(),
            );
            return;
            }
        },
    };

    let meta = fs::metadata(&resolved).ok();
    let etag = meta.as_ref().and_then(|m| {
        let dur = m.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
        Some(compute_weak_etag(m.len(), dur.as_secs(), dur.subsec_nanos()))
    });

    let mime = mime_for_path(&resolved);
    let ext = resolved
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    let cache = if ext == "woff2" || ext == "wasm" || lookup_path.starts_with("/vendor/") {
        "public, max-age=31536000, immutable"
    } else if lookup_path == "/sw.js"
        || lookup_path == "/manifest.webmanifest"
        || lookup_path == "/index.html"
        || lookup_path == "/"
    {
        "public, max-age=0, must-revalidate"
    } else if lookup_path == "/public/logo.png" || lookup_path == "/public/icon-192.png" {
        "public, max-age=604800, stale-while-revalidate=2592000"
    } else {
        "no-cache"
    };

    if let (Some(tag), Some(inm)) = (etag.as_deref(), req.headers.get("if-none-match")) {
        if etag_matches(inm, tag) {
            let mut extra = vec![("Cache-Control", cache), ("ETag", tag)];
            if req.pathname.starts_with("/admin") {
                extra.push(("X-Robots-Tag", "noindex, nofollow"));
            }
            if lookup_path == "/sw.js" {
                extra.push(("Service-Worker-Allowed", "/"));
            }
            write_response(stream, &req.method, 304, None, &[], &extra);
            return;
        }
    }

    let Ok(bytes) = fs::read(&resolved) else {
        write_json(
            stream,
            &req.method,
            404,
            &json!({ "error": format!("fichier introuvable : {}", req.pathname) }).to_string(),
        );
        return;
    };

    let mut extra = vec![("Cache-Control", cache)];
    if let Some(tag) = etag.as_deref() {
        extra.push(("ETag", tag));
    }
    if req.pathname.starts_with("/admin") {
        extra.push(("X-Robots-Tag", "noindex, nofollow"));
    }
    if lookup_path == "/sw.js" {
        extra.push(("Service-Worker-Allowed", "/"));
    }

    write_response(stream, &req.method, 200, Some(mime), &bytes, &extra);
}

fn audit_catalog_dir(data_dir: &Path) -> Value {
    let started = Instant::now();
    let mut files = Vec::new();
    fn collect_json(dir: &Path, out: &mut Vec<PathBuf>) {
        let Ok(entries) = fs::read_dir(dir) else {
            return;
        };
        for ent in entries.flatten() {
            let path = ent.path();
            if path.is_dir() {
                collect_json(&path, out);
            } else if path.extension().and_then(|e| e.to_str()) == Some("json") {
                out.push(path);
            }
        }
    }
    collect_json(data_dir, &mut files);
    files.sort();

    let mut invalid_json = 0usize;
    let mut total_errors = 0usize;
    let mut total_warnings = 0usize;
    let mut issues: Vec<Value> = Vec::new();

    for path in &files {
        let rel = path
            .strip_prefix(data_dir)
            .unwrap_or(path)
            .to_string_lossy()
            .replace('\\', "/");
        let Ok(raw) = fs::read_to_string(path) else {
            invalid_json += 1;
            total_errors += 1;
            if issues.len() < 100 {
                issues.push(json!({ "file": rel, "severity": "error", "message": "Lecture impossible" }));
            }
            continue;
        };
        let doc: Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(_) => {
                invalid_json += 1;
                total_errors += 1;
                if issues.len() < 100 {
                    issues.push(json!({ "file": rel, "severity": "error", "message": "JSON invalide" }));
                }
                continue;
            }
        };
        let audit = json_engine::studio::op_studio_audit(&doc, &rel);
        let errs = audit["errors"].as_array().map(|a| a.len()).unwrap_or(0);
        let warns = audit["warnings"].as_array().map(|a| a.len()).unwrap_or(0);
        total_errors += errs;
        total_warnings += warns;
        if errs > 0 && issues.len() < 100 {
            let first = audit["errors"][0]
                .as_str()
                .unwrap_or("Erreur structurelle");
            issues.push(json!({ "file": rel, "severity": "error", "count": errs, "message": first }));
        }
    }

    json!({
        "ok": invalid_json == 0 && total_errors == 0,
        "backend": "rust",
        "filesScanned": files.len(),
        "invalidJson": invalid_json,
        "totalErrors": total_errors,
        "totalWarnings": total_warnings,
        "durationMs": started.elapsed().as_millis() as u64,
        "issues": issues
    })
}

fn handle_api(stream: &mut TcpStream, req: &HttpRequest, state: &AppState) {
    let method = req.method.as_str();
    let pathname = req.pathname.as_str();

    // Défense CSRF : bloque toute mutation cross-origin déclarée
    if matches!(method, "POST" | "PUT" | "PATCH" | "DELETE") && !is_same_origin_request(req) {
        write_json(
            stream,
            method,
            403,
            &json!({ "ok": false, "error": "Origine non autorisée" }).to_string(),
        );
        return;
    }

    // 1. Santé du serveur Rust + versions des moteurs intégrés + métriques pool + révisions
    if pathname == "/api/health" && (method == "GET" || method == "HEAD") {
        let math_info: Value = serde_json::from_str(&math_engine::dispatch(r#"{"op":"info"}"#))
            .unwrap_or_else(|_| json!({}));
        let json_info: Value = serde_json::from_str(&json_engine::dispatch(r#"{"op":"info"}"#))
            .unwrap_or_else(|_| json!({}));
        let (rev, pub_rev) = state.store.revisions();
        let pm = state.pool.metrics();
        let payload = json!({
            "ok": true,
            "backend": "rust",
            "version": SERVER_VERSION,
            "persistence": "file",
            "rev": rev,
            "pubRev": pub_rev,
            "latencyMs": 0,
            "uptimeSec": state.started_at.elapsed().as_secs(),
            "pool": {
                "workers": pm.workers,
                "queueCapacity": pm.queue_capacity,
                "active": pm.active,
                "requestsTotal": pm.total_requests,
                "rejected": pm.rejected_requests,
            },
            "engines": {
                "math": math_info.get("version").and_then(Value::as_str).unwrap_or("math_engine"),
                "json": json_info.get("version").and_then(Value::as_str).unwrap_or("json_engine"),
            }
        });
        write_json(stream, method, 200, &payload.to_string());
        return;
    }

    // 2. Authentification administrateur & élève (/api/auth)
    if pathname == "/api/auth" {
        let query_scope = req.query.get("scope").map(String::as_str).unwrap_or("");
        if method == "GET" {
            if query_scope == "student" {
                let status = get_student_auth_status(req, &state.store);
                write_json(stream, method, 200, &status.to_string());
                return;
            }
            let status = get_auth_status(req, &state.store);
            write_json(stream, method, 200, &status.to_string());
            return;
        }
        if method == "POST" {
            let ip = client_ip(stream, req);
            if let Err(retry_sec) = state.rate_limiter.check(&ip) {
                let mins = (retry_sec + 59) / 60;
                write_json(
                    stream,
                    method,
                    429,
                    &json!({
                        "ok": false,
                        "error": format!("Accès temporairement bloqué. Réessayez dans {mins} min."),
                        "retryAfterSec": retry_sec
                    })
                    .to_string(),
                );
                return;
            }
            let body = match parse_json_body(&req.body) {
                Ok(v) => v,
                Err(msg) => {
                    write_json(stream, method, 400, &json!({ "ok": false, "error": msg }).to_string());
                    return;
                }
            };
            let scope = body
                .get("scope")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(if query_scope.is_empty() { "admin" } else { query_scope });
            let action = body.get("action").and_then(Value::as_str).unwrap_or("login");
            if scope == "student" {
                if action == "refresh" {
                    match refresh_student_token(req, &state.store) {
                        Ok((token, expires_at, user)) => {
                            let cookie = build_student_cookie_header(req, &token, 7 * 24 * 60 * 60);
                            write_json_with_headers(
                                stream,
                                method,
                                200,
                                &json!({
                                    "ok": true,
                                    "backend": "rust",
                                    "persistence": "file",
                                    "scope": "student",
                                    "token": token,
                                    "expiresAt": expires_at,
                                    "user": user
                                })
                                .to_string(),
                                &[("Set-Cookie", cookie.as_str())],
                            );
                        }
                        Err((status, msg)) => {
                            write_json(stream, method, status, &json!({ "ok": false, "error": msg }).to_string());
                        }
                    }
                    return;
                }
                let phone = body.get("phone").and_then(Value::as_str).unwrap_or("");
                let password = body.get("password").and_then(Value::as_str).unwrap_or("");
                let res = if action == "register" {
                    let first_name = body.get("firstName").and_then(Value::as_str).unwrap_or("");
                    let last_name = body.get("lastName").and_then(Value::as_str).unwrap_or("");
                    let class_id = body.get("classId").and_then(Value::as_str).unwrap_or("");
                    register_student_phone(phone, first_name, last_name, password, class_id, &state.store)
                } else {
                    authenticate_student_phone(phone, password, &state.store)
                };
                match res {
                    Ok((token, expires_at, user)) => {
                        state.rate_limiter.clear(&ip);
                        let dn = user["displayName"].as_str().unwrap_or("Téléphone");
                        state.store.log_event(
                            if action == "register" { "student-register" } else { "student-login" },
                            &format!(
                                "{} ({dn})",
                                if action == "register" { "Nouveau compte élève" } else { "Connexion élève" }
                            ),
                            "eleve",
                        );
                        let cookie = build_student_cookie_header(req, &token, 7 * 24 * 60 * 60);
                        write_json_with_headers(
                            stream,
                            method,
                            200,
                            &json!({
                                "ok": true,
                                "backend": "rust",
                                "persistence": "file",
                                "scope": "student",
                                "token": token,
                                "expiresAt": expires_at,
                                "user": user
                            })
                            .to_string(),
                            &[("Set-Cookie", cookie.as_str())],
                        );
                    }
                    Err((status, msg)) => {
                        if status == 401 {
                            let (rem, lock_sec) = state.rate_limiter.record_failure(&ip);
                            let mut payload = json!({
                                "ok": false,
                                "error": msg,
                                "remainingAttempts": rem
                            });
                            if let Some(sec) = lock_sec {
                                if let Some(m) = payload.as_object_mut() {
                                    m.insert("retryAfterSec".into(), json!(sec));
                                }
                            }
                            write_json(stream, method, status, &payload.to_string());
                        } else {
                            write_json(stream, method, status, &json!({ "ok": false, "error": msg }).to_string());
                        }
                    }
                }
                return;
            }
            if action == "refresh" {
                match refresh_admin_token(req, &state.store) {
                    Ok((token, expires_at, mode)) => {
                        write_json(
                            stream,
                            method,
                            200,
                            &json!({
                                "ok": true,
                                "backend": "rust",
                                "persistence": "file",
                                "mode": mode,
                                "token": token,
                                "expiresAt": expires_at
                            })
                            .to_string(),
                        );
                    }
                    Err((status, msg)) => {
                        write_json(stream, method, status, &json!({ "ok": false, "error": msg }).to_string());
                    }
                }
                return;
            }
            let pass = body
                .get("passcode")
                .or_else(|| body.get("pass"))
                .and_then(Value::as_str)
                .unwrap_or("");
            match authenticate_passcode(pass, &state.store) {
                Ok((token, expires_at, mode)) => {
                    state.rate_limiter.clear(&ip);
                    state.store.log_event(
                        "admin-login",
                        "Connexion console administration",
                        "admin",
                    );
                    write_json(
                        stream,
                        method,
                        200,
                        &json!({
                            "ok": true,
                            "backend": "rust",
                            "persistence": "file",
                            "mode": mode,
                            "token": token,
                            "expiresAt": expires_at
                        })
                        .to_string(),
                    );
                }
                Err((status, msg)) => {
                    let (rem, lock_sec) = state.rate_limiter.record_failure(&ip);
                    let payload = if let Some(sec) = lock_sec {
                        json!({
                            "ok": false,
                            "error": msg,
                            "remainingAttempts": rem,
                            "retryAfterSec": sec
                        })
                    } else {
                        json!({
                            "ok": false,
                            "error": msg,
                            "remainingAttempts": rem
                        })
                    };
                    write_json(stream, method, status, &payload.to_string());
                }
            }
            return;
        }
        if method == "DELETE" {
            if query_scope == "student" {
                let revoked = revoke_student_request(req, &state.store);
                let clear_cookie = build_student_cookie_header(req, "", 0);
                write_json_with_headers(
                    stream,
                    method,
                    200,
                    &json!({ "ok": true, "scope": "student", "revoked": revoked }).to_string(),
                    &[("Set-Cookie", clear_cookie.as_str())],
                );
                return;
            }
            let revoked = auth::revoke_admin_request(req, &state.store);
            if revoked {
                state.store.log_event("admin-logout", "Déconnexion console administration", "admin");
            }
            write_json(stream, method, 200, &json!({ "ok": true, "revoked": revoked }).to_string());
            return;
        }
        write_json(stream, method, 405, &json!({ "error": "méthode non autorisée" }).to_string());
        return;
    }

    // 3. Synchronisation bidirectionnelle (CRDT + révisions + séparation rôles)
    if pathname == "/api/sync" {
        if method == "GET" {
            let scope = req.query.get("scope").map(String::as_str).unwrap_or("student");
            let since = req
                .query
                .get("since")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let st_since = req
                .query
                .get("stSince")
                .and_then(|s| s.parse::<u64>().ok())
                .unwrap_or(0);
            let student_id = req.query.get("studentId").map(String::as_str).unwrap_or("");

            if scope == "admin" {
                if !verify_admin_request(req, &state.store) {
                    write_json(
                        stream,
                        method,
                        401,
                        &json!({ "ok": false, "error": "Authentification administrateur requise" }).to_string(),
                    );
                    return;
                }
                let snap = state.store.get_admin_sync(since);
                write_json(stream, method, 200, &snap.to_string());
                return;
            }

            let phone_uid = verify_student_request(req, &state.store).map(|(uid, _)| uid);
            let effective_student_id = phone_uid.as_deref().unwrap_or(student_id);
            let snap = state.store.get_student_sync(effective_student_id, since, st_since);
            write_json(stream, method, 200, &snap.to_string());
            return;
        }
        if method == "POST" {
            let body = match parse_json_body(&req.body) {
                Ok(v) => v,
                Err(msg) => {
                    write_json(stream, method, 400, &json!({ "ok": false, "error": msg }).to_string());
                    return;
                }
            };
            let req_scope = body.get("scope").and_then(Value::as_str).unwrap_or("student");
            let touches_admin = body
                .get("namespaces")
                .and_then(Value::as_object)
                .map(|m| m.keys().any(|k| is_admin_write_ns(k)))
                .unwrap_or(false);

            if req_scope == "admin" || touches_admin {
                if !verify_admin_request(req, &state.store) {
                    write_json(
                        stream,
                        method,
                        403,
                        &json!({ "ok": false, "error": "Droits administrateur requis" }).to_string(),
                    );
                    return;
                }
                let snap = state.store.merge_admin_sync(&body);
                write_json(stream, method, 200, &snap.to_string());
                return;
            }

            let phone_uid = verify_student_request(req, &state.store).map(|(uid, _)| uid);
            let raw_student_id = body
                .get("studentId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let student_id = phone_uid.as_deref().unwrap_or(raw_student_id);
            if !is_valid_student_id(student_id) {
                write_json(
                    stream,
                    method,
                    400,
                    &json!({ "ok": false, "error": "Identifiant élève invalide" }).to_string(),
                );
                return;
            }
            let snap = state.store.merge_student_sync(student_id, &body);
            write_json(stream, method, 200, &snap.to_string());
            return;
        }
        write_json(stream, method, 405, &json!({ "error": "méthode non autorisée" }).to_string());
        return;
    }

    // 4. Journal d'événements
    if pathname == "/api/events" {
        if method == "GET" {
            if !verify_admin_request(req, &state.store) {
                write_json(
                    stream,
                    method,
                    401,
                    &json!({ "ok": false, "error": "Authentification administrateur requise" }).to_string(),
                );
                return;
            }
            write_json(stream, method, 200, &state.store.list_events().to_string());
            return;
        }
        if method == "POST" {
            let body = match parse_json_body(&req.body) {
                Ok(v) => v,
                Err(msg) => {
                    write_json(stream, method, 400, &json!({ "ok": false, "error": msg }).to_string());
                    return;
                }
            };
            let is_admin = verify_admin_request(req, &state.store);
            let ev_type = body.get("type").and_then(Value::as_str).unwrap_or("info");
            let message = body.get("message").and_then(Value::as_str).unwrap_or("");
            let actor = if is_admin {
                body.get("actor").and_then(Value::as_str).unwrap_or("admin")
            } else {
                "eleve"
            };
            state.store.log_event(ev_type, message, actor);
            write_json(stream, method, 200, &json!({ "ok": true, "persistence": "file" }).to_string());
            return;
        }
        write_json(stream, method, 405, &json!({ "error": "méthode non autorisée" }).to_string());
        return;
    }

    // 5. Médiathèque & import défensif natif Rust (écriture réservée Admin)
    if pathname == "/api/media" {
        if method == "GET" {
            if !verify_admin_request(req, &state.store) {
                write_json(
                    stream,
                    method,
                    401,
                    &json!({ "ok": false, "error": "Authentification administrateur requise" }).to_string(),
                );
                return;
            }
            let list = media::list_media(&state.public_dir);
            write_json(stream, method, 200, &list.to_string());
            return;
        }
        if method == "POST" {
            if !verify_admin_request(req, &state.store) {
                write_json(
                    stream,
                    method,
                    403,
                    &json!({ "ok": false, "error": "Droits administrateur requis" }).to_string(),
                );
                return;
            }
            if req.body.len() > 2 * 1024 * 1024 {
                write_json(stream, method, 413, &json!({ "error": "payload trop volumineux" }).to_string());
                return;
            }
            let body = match parse_json_body(&req.body) {
                Ok(v) => v,
                Err(msg) => {
                    write_json(stream, method, 400, &json!({ "ok": false, "error": msg }).to_string());
                    return;
                }
            };
            match media::upload_media(&state.public_dir, &body) {
                Ok((payload, url_path, bytes)) => {
                    let kb = (bytes + 512) / 1024;
                    state.store.log_event(
                        "media-upload",
                        &format!("Image importée : {url_path} ({kb} Ko)"),
                        "admin",
                    );
                    write_json(stream, method, 200, &payload.to_string());
                }
                Err((status, msg)) => {
                    write_json(stream, method, status, &json!({ "error": msg }).to_string());
                }
            }
            return;
        }
        if method == "DELETE" {
            if !verify_admin_request(req, &state.store) {
                write_json(
                    stream,
                    method,
                    403,
                    &json!({ "ok": false, "error": "Droits administrateur requis" }).to_string(),
                );
                return;
            }
            let body = parse_json_body(&req.body).unwrap_or_else(|_| json!({}));
            let raw_url = req
                .query
                .get("url")
                .map(String::as_str)
                .or_else(|| body.get("url").and_then(Value::as_str))
                .unwrap_or("");
            match media::delete_media(&state.public_dir, raw_url) {
                Ok(deleted_url) => {
                    state.store.log_event(
                        "media-delete",
                        &format!("Image supprimée : {deleted_url}"),
                        "admin",
                    );
                    write_json(
                        stream,
                        method,
                        200,
                        &json!({ "ok": true, "deleted": deleted_url }).to_string(),
                    );
                }
                Err((status, msg)) => {
                    write_json(stream, method, status, &json!({ "ok": false, "error": msg }).to_string());
                }
            }
            return;
        }
        write_json(stream, method, 405, &json!({ "error": "méthode non autorisée" }).to_string());
        return;
    }

    // 6. Moteurs Rust natifs serveur (in-process, réservés Admin)
    if pathname == "/api/rust/audit" && method == "POST" {
        if !verify_admin_request(req, &state.store) {
            write_json(
                stream,
                method,
                401,
                &json!({ "ok": false, "error": "Authentification administrateur requise" }).to_string(),
            );
            return;
        }
        let body = match parse_json_body(&req.body) {
            Ok(v) => v,
            Err(msg) => {
                write_json(stream, method, 400, &json!({ "ok": false, "error": msg }).to_string());
                return;
            }
        };
        let name = body.get("name").and_then(Value::as_str).unwrap_or("document.json");
        let doc = body.get("doc").or_else(|| body.get("json")).cloned().unwrap_or(Value::Null);
        let audit = json_engine::studio::op_studio_audit(&doc, name);
        write_json(stream, method, 200, &audit.to_string());
        return;
    }

    if pathname == "/api/rust/audit-catalog" && method == "POST" {
        if !verify_admin_request(req, &state.store) {
            write_json(
                stream,
                method,
                401,
                &json!({ "ok": false, "error": "Authentification administrateur requise" }).to_string(),
            );
            return;
        }
        let report = audit_catalog_dir(&state.public_dir.join("data"));
        write_json(stream, method, 200, &report.to_string());
        return;
    }

    if pathname == "/api/rust/math" && method == "POST" {
        if !verify_admin_request(req, &state.store) {
            write_json(
                stream,
                method,
                401,
                &json!({ "ok": false, "error": "Authentification administrateur requise" }).to_string(),
            );
            return;
        }
        let body = match parse_json_body(&req.body) {
            Ok(v) => v,
            Err(msg) => {
                write_json(stream, method, 400, &json!({ "ok": false, "error": msg }).to_string());
                return;
            }
        };
        let out = math_engine::dispatch(&body.to_string());
        write_json(stream, method, 200, &out);
        return;
    }

    // 7. Store clé-valeur /api/store/:ns(/:key)
    if let Some(rest) = pathname.strip_prefix("/api/store/") {
        let mut parts = rest.splitn(2, '/');
        let ns = parts.next().unwrap_or("");
        let key_opt = parts.next().filter(|k| !k.is_empty());

        if !is_valid_ns(ns) {
            write_json(
                stream,
                method,
                404,
                &json!({ "error": format!("namespace inconnu : {ns}") }).to_string(),
            );
            return;
        }
        if let Some(k) = key_opt {
            if !is_valid_key(k) {
                write_json(stream, method, 400, &json!({ "error": "clé invalide" }).to_string());
                return;
            }
        }

        match method {
            "GET" => {
                if is_admin_only_read_ns(ns) && !verify_admin_request(req, &state.store) {
                    write_json(
                        stream,
                        method,
                        401,
                        &json!({ "ok": false, "error": "Authentification administrateur requise" }).to_string(),
                    );
                    return;
                }
                let res = state.store.get_store(ns, key_opt);
                write_json(stream, method, 200, &res.to_string());
                return;
            }
            "POST" => {
                if is_admin_write_ns(ns) && !verify_admin_request(req, &state.store) {
                    write_json(
                        stream,
                        method,
                        403,
                        &json!({ "ok": false, "error": "Droits administrateur requis" }).to_string(),
                    );
                    return;
                }
                let body = match parse_json_body(&req.body) {
                    Ok(v) => v,
                    Err(msg) => {
                        write_json(stream, method, 400, &json!({ "ok": false, "error": msg }).to_string());
                        return;
                    }
                };
                let key = body.get("key").and_then(Value::as_str).unwrap_or("");
                if !is_valid_key(key) {
                    write_json(stream, method, 400, &json!({ "error": "champ « key » requis ou invalide" }).to_string());
                    return;
                }
                let val = body.get("value").cloned().unwrap_or(Value::Null);
                let res = state.store.set_store(ns, key, val);
                write_json(stream, method, 200, &res.to_string());
                return;
            }
            "DELETE" => {
                if is_admin_write_ns(ns) && !verify_admin_request(req, &state.store) {
                    write_json(
                        stream,
                        method,
                        403,
                        &json!({ "ok": false, "error": "Droits administrateur requis" }).to_string(),
                    );
                    return;
                }
                let Some(k) = key_opt else {
                    write_json(stream, method, 400, &json!({ "error": "clé requise" }).to_string());
                    return;
                };
                let res = state.store.delete_store(ns, k);
                write_json(stream, method, 200, &res.to_string());
                return;
            }
            _ => {
                write_json(stream, method, 405, &json!({ "error": "méthode non autorisée" }).to_string());
                return;
            }
        }
    }

    // 6. Intelligence native Rust (évaluation mathématique & maîtrise adaptative)
    if pathname == "/api/intelligence/evaluate" {
        if method != "POST" {
            write_json(stream, method, 405, &json!({ "error": "méthode non autorisée" }).to_string());
            return;
        }
        let body = match parse_json_body(&req.body) {
            Ok(v) => v,
            Err(msg) => {
                write_json(stream, method, 400, &json!({ "ok": false, "error": msg }).to_string());
                return;
            }
        };
        let payload = evaluate_math_payload(&body);
        write_json(stream, method, 200, &payload.to_string());
        return;
    }

    if pathname == "/api/intelligence/mastery" {
        if method != "POST" {
            write_json(stream, method, 405, &json!({ "error": "méthode non autorisée" }).to_string());
            return;
        }
        let body = match parse_json_body(&req.body) {
            Ok(v) => v,
            Err(msg) => {
                write_json(stream, method, 400, &json!({ "ok": false, "error": msg }).to_string());
                return;
            }
        };
        let payload = json_engine::exercise::op_chapter_mastery(&body);
        write_json(stream, method, 200, &payload.to_string());
        return;
    }

    write_json(
        stream,
        method,
        404,
        &json!({ "error": format!("route API inconnue : {pathname}") }).to_string(),
    );
}

fn evaluate_math_payload(body: &Value) -> Value {
    let user = body.get("user").and_then(Value::as_str).unwrap_or("");
    let expected = body.get("expected").and_then(Value::as_str).unwrap_or("");
    let is_ar = body.get("lang").and_then(Value::as_str) == Some("ar");
    let matched = math_engine::answer::check_math_answer(user, expected);
    let (status, equivalent, diagnostic) = match matched {
        math_engine::answer::AnswerMatch::Exact => (
            "exact",
            true,
            if is_ar { "إجابة صحيحة ومكافئة رياضياً" } else { "Réponse exacte et mathématiquement équivalente" },
        ),
        math_engine::answer::AnswerMatch::SignError => (
            "sign_error",
            false,
            if is_ar { "انتبه للإشارة (+ / −)" } else { "Attention au signe (+ / −)" },
        ),
        math_engine::answer::AnswerMatch::NearNumeric => (
            "near_numeric",
            false,
            if is_ar { "قيمة مقربة — راجع الدقة أو الكسر المضبوط" } else { "Valeur proche — vérifiez la précision ou la forme exacte" },
        ),
        math_engine::answer::AnswerMatch::Mismatch => (
            "mismatch",
            false,
            if is_ar { "إجابة مختلفة عن النتيجة المنتظرة" } else { "Réponse différente du résultat attendu" },
        ),
    };
    json!({
        "ok": true,
        "engine": "math",
        "match": status,
        "equivalent": equivalent,
        "diagnostic": diagnostic,
    })
}

fn handle_client(mut stream: TcpStream, state: Arc<AppState>) {
    let req = match read_request(&mut stream) {
        Ok(r) => r,
        Err(ReadError::Empty) => return,
        Err(ReadError::BadRequest(msg)) => {
            write_json(&mut stream, "GET", 400, &json!({ "error": msg }).to_string());
            return;
        }
        Err(ReadError::PayloadTooLarge) => {
            write_json(&mut stream, "GET", 413, &json!({ "error": "payload trop volumineux" }).to_string());
            return;
        }
    };

    if req.pathname.starts_with("/api/") {
        handle_api(&mut stream, &req, &state);
        return;
    }

    if req.method != "GET" && req.method != "HEAD" {
        write_json(&mut stream, &req.method, 405, &json!({ "error": "méthode non autorisée" }).to_string());
        return;
    }

    serve_static(&mut stream, &req, &state);
}

fn main() {
    let vroot = resolve_root();
    load_dotenv(&vroot.join(".env"));
    let public_dir = vroot.join("public");
    let data_dir = env::var("MATHIX_DATA_DIR")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .map(PathBuf::from)
        .unwrap_or_else(|| vroot.join("server").join("data"));
    let host = env::var("MATHIX_HOST")
        .or_else(|_| env::var("HOST"))
        .unwrap_or_else(|_| "0.0.0.0".to_string());
    let port = resolve_port();
    let workers = resolve_worker_count();
    let queue_cap = (workers * 16).max(64);
    let pool = Arc::new(ThreadPool::new(workers, queue_cap));

    let store = Store::open(data_dir);
    let db_display = store.db_path_display();
    let state = Arc::new(AppState {
        vroot,
        public_dir,
        store,
        rate_limiter: RateLimiter::new(),
        pool: Arc::clone(&pool),
        started_at: Instant::now(),
    });

    let addr = format!("{host}:{port}");
    let listener = match TcpListener::bind(&addr) {
        Ok(l) => l,
        Err(err) => {
            eprintln!("[mathix-server] échec d'écoute sur http://{addr} : {err}");
            std::process::exit(1);
        }
    };

    println!("Mathix backend Rust ({SERVER_VERSION}) · {workers} workers + static → http://{addr}");
    println!("persistance : {db_display}");

    for incoming in listener.incoming() {
        let Ok(stream) = incoming else { continue };
        let st = Arc::clone(&state);
        if let Err(mut busy_stream) = pool.try_dispatch(stream, move |conn| handle_client(conn, st)) {
            write_json(
                &mut busy_stream,
                "GET",
                503,
                &json!({ "ok": false, "error": "Serveur momentanément saturé, réessayez." }).to_string(),
            );
        }
    }
}

/// Liste blanche stricte des ressources statiques publiques (bloque /server/*, .env, sources Rust, scripts).
fn is_allowed_static_path(pathname: &str) -> bool {
    if pathname.contains("/.") || pathname.starts_with("/.") {
        return false;
    }
    if matches!(
        pathname,
        "/" | "/index.html"
            | "/404.html"
            | "/sw.js"
            | "/manifest.webmanifest"
            | "/robots.txt"
            | "/favicon.svg"
            | "/icon-maskable.svg"
            | "/logo.png"
            | "/icon-192.png"
            | "/admin/index.html"
            | "/engines/mathix_app.wasm"
            | "/engines/mathix_admin.wasm"
    ) {
        return true;
    }
    pathname.starts_with("/assets/")
        || pathname.starts_with("/public/")
        || pathname.starts_with("/vendor/")
        || pathname.starts_with("/data/")
        || pathname.starts_with("/images/")
}

#[cfg(test)]
mod static_guard_tests {
    use super::{audit_catalog_dir, is_allowed_static_path, parse_dotenv_line};

    #[test]
    fn blocks_sensitive_server_and_dotfile_paths() {
        assert!(!is_allowed_static_path("/server/data/db.json"));
        assert!(!is_allowed_static_path("/.env"));
        assert!(!is_allowed_static_path("/package.json"));
        assert!(!is_allowed_static_path("/engines/rust/mathix_server/src/auth.rs"));
        assert!(!is_allowed_static_path("/api/_auth.js"));
        assert!(is_allowed_static_path("/"));
        assert!(is_allowed_static_path("/admin/index.html"));
        assert!(is_allowed_static_path("/assets/min/app.min.css"));
        assert!(is_allowed_static_path("/engines/mathix_app.wasm"));
        assert!(is_allowed_static_path("/public/data/manifest.json"));
    }

    #[test]
    fn parses_dotenv_lines_safely() {
        assert_eq!(parse_dotenv_line("# comment"), None);
        assert_eq!(parse_dotenv_line("   "), None);
        assert_eq!(
            parse_dotenv_line("MATHIX_PORT=\"3000\""),
            Some(("MATHIX_PORT".into(), "3000".into()))
        );
        assert_eq!(
            parse_dotenv_line("export FOO='bar=baz'"),
            Some(("FOO".into(), "bar=baz".into()))
        );
        assert_eq!(parse_dotenv_line("INVALID KEY=123"), None);
    }

    #[test]
    fn audits_catalog_directory_and_detects_broken_json() {
        let dir = std::env::temp_dir().join(format!(
            "mathix-catalog-audit-{}",
            crate::store::now_ms()
        ));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("ok.json"), r#"{"title":"Test","sections":[]}"#).unwrap();
        std::fs::write(dir.join("broken.json"), r#"{bad json"#).unwrap();

        let report = audit_catalog_dir(&dir);
        assert_eq!(report["filesScanned"], 2);
        assert_eq!(report["invalidJson"], 1);
        assert_eq!(report["ok"], false);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn evaluates_math_payload_with_bilingual_diagnostics() {
        let ok = super::evaluate_math_payload(&serde_json::json!({
            "user": "\\cos(\\frac{\\pi}{3})",
            "expected": "0,5",
            "lang": "fr"
        }));
        assert_eq!(ok["match"], "exact");
        assert_eq!(ok["equivalent"], true);

        let sign = super::evaluate_math_payload(&serde_json::json!({
            "user": "-2",
            "expected": "2",
            "lang": "ar"
        }));
        assert_eq!(sign["match"], "sign_error");
        assert_eq!(sign["equivalent"], false);
        assert!(sign["diagnostic"].as_str().unwrap().contains("لإشارة"));
    }
}
