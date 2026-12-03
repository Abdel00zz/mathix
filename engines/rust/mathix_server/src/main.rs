//! `mathix-server` v3.0.0 — Backend HTTP/1.1 + HTTP/2 asynchrone natif (Rust Edition 2024)
//!
//! Architecture moderne :
//! - Runtime asynchrone multi-thread `tokio` + routeur `axum 0.8`
//! - Middleware `tower-http 0.7` : compression automatique Brotli / Gzip / Zstd,
//!   limitation de charge (`RequestBodyLimitLayer`), timeout 30s, isolation de panique,
//!   en-têtes de sécurité et traçage structuré (`tracing`)
//! - Client REST asynchrone natif Cloud Firestore v1 (`reqwest` + `rustls` + RS256 Service Account JWT)
//! - Médias cloud unifiés (`/api/media?id=...`) avec cache binaire sans verrou `DashMap`
//! - Flux temps réel Server-Sent Events (`GET /api/stream`) via `tokio::sync::broadcast`
//! - Arrêt gracieux (`Ctrl+C` / `SIGTERM`) et parité complète avec les fonctions Serverless `/api/*`.

mod auth;
mod firestore;
mod http;
mod media;
mod store;

use axum::body::Body;
use axum::extract::{Path as AxumPath, State};
use axum::http::{header, HeaderMap, HeaderName, HeaderValue, Method, Response, StatusCode, Uri};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::routing::{any, get, post};
use axum::Router;
use bytes::Bytes;
use serde_json::{json, Value};
use std::convert::Infallible;
use std::env;
use std::fs;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant, UNIX_EPOCH};
use tokio::sync::broadcast;
use tokio_stream::wrappers::BroadcastStream;
use tokio_stream::StreamExt;
use tower_http::catch_panic::CatchPanicLayer;
use tower_http::compression::CompressionLayer;
use tower_http::limit::RequestBodyLimitLayer;
use tower_http::set_header::SetResponseHeaderLayer;
use tower_http::timeout::TimeoutLayer;
use tower_http::trace::TraceLayer;
use tracing::{info, warn};

use auth::{
    authenticate_passcode, authenticate_student_phone, build_student_cookie_header,
    get_auth_status, get_student_auth_status, refresh_admin_token, refresh_student_token,
    register_student_phone, revoke_admin_request, revoke_student_request, verify_admin_request,
    verify_student_request, RateLimiter,
};
use firestore::FirestoreClient;
use http::{
    compute_weak_etag, etag_matches, is_same_origin_request, mime_for_path, safe_resolve_under,
    HttpRequest,
};
use media::MediaCache;
use store::{
    is_admin_only_read_ns, is_admin_write_ns, is_valid_key, is_valid_ns, is_valid_student_id,
    Store,
};

const SERVER_VERSION: &str = "3.0.0";
const MAX_API_BODY_BYTES: usize = 3 * 1024 * 1024;

#[derive(Clone, Debug)]
struct LiveSignal {
    kind: &'static str,
    payload: String,
}

struct AppState {
    vroot: PathBuf,
    public_dir: PathBuf,
    store: Store,
    firestore: FirestoreClient,
    media_cache: MediaCache,
    rate_limiter: RateLimiter,
    live_tx: broadcast::Sender<LiveSignal>,
    started_at: Instant,
}

impl AppState {
    fn emit_live(&self, kind: &'static str, data: Value) {
        let _ = self.live_tx.send(LiveSignal {
            kind,
            payload: data.to_string(),
        });
    }

    fn persistence_label(&self) -> &'static str {
        if self.firestore.is_configured() {
            "firestore"
        } else {
            "file"
        }
    }
}

/* ── Configuration & chargement `.env` ────────────────────────────────────── */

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

fn load_dotenv(env_file: &Path) {
    let Ok(raw) = fs::read_to_string(env_file) else {
        return;
    };
    for line in raw.lines() {
        if let Some((key, val)) = parse_dotenv_line(line) {
            if env::var_os(&key).is_none() {
                // SAFETY: appelé une seule fois au démarrage avant le spawn de tâches Tokio.
                unsafe { env::set_var(&key, &val) };
            }
        }
    }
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

fn client_ip(req: &HttpRequest) -> String {
    if let Some(fwd) = req.headers.get("x-forwarded-for") {
        if let Some(first) = fwd.split(',').next() {
            let trimmed = first.trim();
            if !trimmed.is_empty() {
                return trimmed.to_string();
            }
        }
    }
    req.headers
        .get("x-real-ip")
        .cloned()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "local".to_string())
}

/* ── Helpers de réponse HTTP ──────────────────────────────────────────────── */

fn json_resp(status: StatusCode, payload: &Value) -> Response<Body> {
    json_str_resp(status, payload.to_string(), &[])
}

fn json_str_resp(status: StatusCode, body: String, extra: &[(&str, &str)]) -> Response<Body> {
    let mut b = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store");
    for &(k, v) in extra {
        if let (Ok(hn), Ok(hv)) = (HeaderName::from_bytes(k.as_bytes()), HeaderValue::from_str(v)) {
            b = b.header(hn, hv);
        }
    }
    b.body(Body::from(body)).unwrap_or_else(|_| Response::new(Body::empty()))
}

fn check_csrf(req: &HttpRequest) -> Option<Response<Body>> {
    if matches!(req.method.as_str(), "POST" | "PUT" | "PATCH" | "DELETE") && !is_same_origin_request(req) {
        return Some(json_resp(
            StatusCode::FORBIDDEN,
            &json!({ "ok": false, "error": "Origine non autorisée" }),
        ));
    }
    None
}

/* ── Handlers API ─────────────────────────────────────────────────────────── */

async fn api_health(State(state): State<Arc<AppState>>) -> Response<Body> {
    let math_info: Value =
        serde_json::from_str(&math_engine::dispatch(r#"{"op":"info"}"#)).unwrap_or_else(|_| json!({}));
    let json_info: Value =
        serde_json::from_str(&json_engine::dispatch(r#"{"op":"info"}"#)).unwrap_or_else(|_| json!({}));
    let (rev, pub_rev) = state.store.revisions();
    let (fs_ok, fs_latency) = state.firestore.ping().await;

    let payload = json!({
        "ok": true,
        "backend": "native",
        "runtime": "tokio-axum",
        "version": SERVER_VERSION,
        "persistence": state.persistence_label(),
        "projectId": state.firestore.project_id().unwrap_or(""),
        "firestoreReachable": fs_ok,
        "latencyMs": fs_latency,
        "rev": rev,
        "pubRev": pub_rev,
        "uptimeSec": state.started_at.elapsed().as_secs(),
        "sseClients": state.live_tx.receiver_count(),
        "compression": ["br", "gzip"],
        "engines": {
            "math": math_info.get("version").and_then(Value::as_str).unwrap_or("math_engine"),
            "json": json_info.get("version").and_then(Value::as_str).unwrap_or("json_engine"),
        }
    });
    json_resp(StatusCode::OK, &payload)
}

async fn api_stream(
    State(state): State<Arc<AppState>>,
) -> Sse<impl tokio_stream::Stream<Item = Result<Event, Infallible>>> {
    let rx = state.live_tx.subscribe();
    let (rev, pub_rev) = state.store.revisions();
    let hello = tokio_stream::once(Ok(Event::default()
        .event("ready")
        .data(json!({ "ok": true, "rev": rev, "pubRev": pub_rev }).to_string())));

    let updates = BroadcastStream::new(rx).filter_map(|msg| match msg {
        Ok(sig) => Some(Ok(Event::default().event(sig.kind).data(sig.payload))),
        Err(_) => None,
    });

    Sse::new(hello.chain(updates)).keep_alive(
        KeepAlive::new()
            .interval(Duration::from_secs(20))
            .text("ping"),
    )
}

async fn api_auth(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }
    let query_scope = req.query.get("scope").map(String::as_str).unwrap_or("");
    let persistence = state.persistence_label();

    match req.method.as_str() {
        "GET" => {
            if query_scope == "student" {
                return json_resp(StatusCode::OK, &get_student_auth_status(&req, &state.store));
            }
            json_resp(StatusCode::OK, &get_auth_status(&req, &state.store))
        }
        "POST" => {
            let ip = client_ip(&req);
            if let Err(retry_sec) = state.rate_limiter.check(&ip) {
                let mins = (retry_sec + 59) / 60;
                return json_resp(
                    StatusCode::TOO_MANY_REQUESTS,
                    &json!({
                        "ok": false,
                        "error": format!("Accès temporairement bloqué. Réessayez dans {mins} min."),
                        "retryAfterSec": retry_sec
                    }),
                );
            }
            let body = match parse_json_body(&req.body) {
                Ok(v) => v,
                Err(msg) => return json_resp(StatusCode::BAD_REQUEST, &json!({ "ok": false, "error": msg })),
            };
            let scope = body
                .get("scope")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(if query_scope.is_empty() { "admin" } else { query_scope });
            let action = body.get("action").and_then(Value::as_str).unwrap_or("login");

            if scope == "student" {
                if action == "refresh" {
                    return match refresh_student_token(&req, &state.store) {
                        Ok((token, expires_at, user)) => {
                            let cookie = build_student_cookie_header(&req, &token, 7 * 24 * 60 * 60);
                            json_str_resp(
                                StatusCode::OK,
                                json!({
                                    "ok": true,
                                    "backend": "native",
                                    "persistence": persistence,
                                    "scope": "student",
                                    "token": token,
                                    "expiresAt": expires_at,
                                    "user": user
                                })
                                .to_string(),
                                &[("Set-Cookie", cookie.as_str())],
                            )
                        }
                        Err((status, msg)) => json_resp(
                            StatusCode::from_u16(status).unwrap_or(StatusCode::UNAUTHORIZED),
                            &json!({ "ok": false, "error": msg }),
                        ),
                    };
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

                return match res {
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
                        let cookie = build_student_cookie_header(&req, &token, 7 * 24 * 60 * 60);
                        json_str_resp(
                            StatusCode::OK,
                            json!({
                                "ok": true,
                                "backend": "native",
                                "persistence": persistence,
                                "scope": "student",
                                "token": token,
                                "expiresAt": expires_at,
                                "user": user
                            })
                            .to_string(),
                            &[("Set-Cookie", cookie.as_str())],
                        )
                    }
                    Err((status, msg)) => {
                        let sc = StatusCode::from_u16(status).unwrap_or(StatusCode::UNAUTHORIZED);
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
                            json_resp(sc, &payload)
                        } else {
                            json_resp(sc, &json!({ "ok": false, "error": msg }))
                        }
                    }
                };
            }

            if action == "refresh" {
                return match refresh_admin_token(&req, &state.store) {
                    Ok((token, expires_at, mode)) => json_resp(
                        StatusCode::OK,
                        &json!({
                            "ok": true,
                            "backend": "native",
                            "persistence": persistence,
                            "mode": mode,
                            "token": token,
                            "expiresAt": expires_at
                        }),
                    ),
                    Err((status, msg)) => json_resp(
                        StatusCode::from_u16(status).unwrap_or(StatusCode::UNAUTHORIZED),
                        &json!({ "ok": false, "error": msg }),
                    ),
                };
            }

            let pass = body
                .get("passcode")
                .or_else(|| body.get("pass"))
                .and_then(Value::as_str)
                .unwrap_or("");
            match authenticate_passcode(pass, &state.store) {
                Ok((token, expires_at, mode)) => {
                    state.rate_limiter.clear(&ip);
                    state.store.log_event("admin-login", "Connexion console administration", "admin");
                    json_resp(
                        StatusCode::OK,
                        &json!({
                            "ok": true,
                            "backend": "native",
                            "persistence": persistence,
                            "mode": mode,
                            "token": token,
                            "expiresAt": expires_at
                        }),
                    )
                }
                Err((status, msg)) => {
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
                    json_resp(StatusCode::from_u16(status).unwrap_or(StatusCode::UNAUTHORIZED), &payload)
                }
            }
        }
        "DELETE" => {
            if query_scope == "student" {
                let revoked = revoke_student_request(&req, &state.store);
                let clear_cookie = build_student_cookie_header(&req, "", 0);
                return json_str_resp(
                    StatusCode::OK,
                    json!({ "ok": true, "scope": "student", "revoked": revoked }).to_string(),
                    &[("Set-Cookie", clear_cookie.as_str())],
                );
            }
            let revoked = revoke_admin_request(&req, &state.store);
            if revoked {
                state.store.log_event("admin-logout", "Déconnexion console administration", "admin");
            }
            json_resp(StatusCode::OK, &json!({ "ok": true, "revoked": revoked }))
        }
        _ => json_resp(StatusCode::METHOD_NOT_ALLOWED, &json!({ "error": "méthode non autorisée" })),
    }
}

async fn api_sync(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }

    match req.method.as_str() {
        "GET" => {
            let scope = req.query.get("scope").map(String::as_str).unwrap_or("student");
            let since = req.query.get("since").and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
            let st_since = req.query.get("stSince").and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
            let student_id = req.query.get("studentId").map(String::as_str).unwrap_or("");

            if scope == "admin" {
                if !verify_admin_request(&req, &state.store) {
                    return json_resp(
                        StatusCode::UNAUTHORIZED,
                        &json!({ "ok": false, "error": "Authentification administrateur requise" }),
                    );
                }
                return json_resp(StatusCode::OK, &state.store.get_admin_sync(since));
            }

            let phone_uid = verify_student_request(&req, &state.store).map(|(uid, _)| uid);
            let effective_student_id = phone_uid.as_deref().unwrap_or(student_id);
            json_resp(StatusCode::OK, &state.store.get_student_sync(effective_student_id, since, st_since))
        }
        "POST" => {
            let body = match parse_json_body(&req.body) {
                Ok(v) => v,
                Err(msg) => return json_resp(StatusCode::BAD_REQUEST, &json!({ "ok": false, "error": msg })),
            };
            let req_scope = body.get("scope").and_then(Value::as_str).unwrap_or("student");
            let touches_admin = body
                .get("namespaces")
                .and_then(Value::as_object)
                .map(|m| m.keys().any(|k| is_admin_write_ns(k)))
                .unwrap_or(false);

            if req_scope == "admin" || touches_admin {
                if !verify_admin_request(&req, &state.store) {
                    return json_resp(
                        StatusCode::FORBIDDEN,
                        &json!({ "ok": false, "error": "Droits administrateur requis" }),
                    );
                }
                let snap = state.store.merge_admin_sync(&body);
                let (rev, pub_rev) = state.store.revisions();
                state.emit_live("sync", json!({ "scope": "admin", "rev": rev, "pubRev": pub_rev }));
                return json_resp(StatusCode::OK, &snap);
            }

            let phone_uid = verify_student_request(&req, &state.store).map(|(uid, _)| uid);
            let raw_student_id = body.get("studentId").and_then(Value::as_str).unwrap_or("").trim();
            let student_id = phone_uid.as_deref().unwrap_or(raw_student_id);
            if !is_valid_student_id(student_id) {
                return json_resp(
                    StatusCode::BAD_REQUEST,
                    &json!({ "ok": false, "error": "Identifiant élève invalide" }),
                );
            }
            let snap = state.store.merge_student_sync(student_id, &body);
            json_resp(StatusCode::OK, &snap)
        }
        _ => json_resp(StatusCode::METHOD_NOT_ALLOWED, &json!({ "error": "méthode non autorisée" })),
    }
}

async fn api_events(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }

    match req.method.as_str() {
        "GET" => {
            if !verify_admin_request(&req, &state.store) {
                return json_resp(
                    StatusCode::UNAUTHORIZED,
                    &json!({ "ok": false, "error": "Authentification administrateur requise" }),
                );
            }
            json_resp(StatusCode::OK, &state.store.list_events())
        }
        "POST" => {
            let body = match parse_json_body(&req.body) {
                Ok(v) => v,
                Err(msg) => return json_resp(StatusCode::BAD_REQUEST, &json!({ "ok": false, "error": msg })),
            };
            let is_admin = verify_admin_request(&req, &state.store);
            let ev_type = body.get("type").and_then(Value::as_str).unwrap_or("info");
            let message = body.get("message").and_then(Value::as_str).unwrap_or("");
            let actor = if is_admin {
                body.get("actor").and_then(Value::as_str).unwrap_or("admin")
            } else {
                "eleve"
            };
            state.store.log_event(ev_type, message, actor);
            state.emit_live("event", json!({ "type": ev_type, "actor": actor }));
            json_resp(
                StatusCode::OK,
                &json!({ "ok": true, "persistence": state.persistence_label() }),
            )
        }
        _ => json_resp(StatusCode::METHOD_NOT_ALLOWED, &json!({ "error": "méthode non autorisée" })),
    }
}

async fn api_media(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }

    match req.method.as_str() {
        "GET" | "HEAD" => {
            // Diffusion binaire publique : GET /api/media?id=<id>
            if let Some(id) = req.query.get("id").filter(|s| !s.trim().is_empty()) {
                return match media::fetch_media_binary(&state.vroot, &state.firestore, &state.media_cache, id).await {
                    Some(hit) => {
                        let body_out = if req.method == "HEAD" {
                            Body::empty()
                        } else {
                            Body::from(hit.bytes)
                        };
                        Response::builder()
                            .status(StatusCode::OK)
                            .header(header::CONTENT_TYPE, hit.mime)
                            .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
                            .header("X-Content-Type-Options", "nosniff")
                            .body(body_out)
                            .unwrap_or_else(|_| Response::new(Body::empty()))
                    }
                    None => json_resp(StatusCode::NOT_FOUND, &json!({ "ok": false, "error": "Image introuvable" })),
                };
            }

            // Inventaire complet (réservé Admin)
            if !verify_admin_request(&req, &state.store) {
                return json_resp(
                    StatusCode::UNAUTHORIZED,
                    &json!({ "ok": false, "error": "Authentification administrateur requise" }),
                );
            }
            let list = media::list_all_media(&state.vroot, &state.public_dir, &state.firestore).await;
            json_resp(StatusCode::OK, &list)
        }
        "POST" => {
            if !verify_admin_request(&req, &state.store) {
                return json_resp(
                    StatusCode::FORBIDDEN,
                    &json!({ "ok": false, "error": "Droits administrateur requis" }),
                );
            }
            if req.body.len() > 2 * 1024 * 1024 {
                return json_resp(StatusCode::PAYLOAD_TOO_LARGE, &json!({ "error": "payload trop volumineux" }));
            }
            let body = match parse_json_body(&req.body) {
                Ok(v) => v,
                Err(msg) => return json_resp(StatusCode::BAD_REQUEST, &json!({ "ok": false, "error": msg })),
            };
            match media::upload_media_cloud(&state.vroot, &state.firestore, &state.media_cache, &body).await {
                Ok((payload, url_path, bytes)) => {
                    let kb = (bytes + 512) / 1024;
                    state.store.log_event("media-upload", &format!("Image importée : {url_path} ({kb} Ko)"), "admin");
                    state.emit_live("media", json!({ "action": "upload", "url": url_path }));
                    json_resp(StatusCode::OK, &payload)
                }
                Err((status, msg)) => json_resp(
                    StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
                    &json!({ "ok": false, "error": msg }),
                ),
            }
        }
        "DELETE" => {
            if !verify_admin_request(&req, &state.store) {
                return json_resp(
                    StatusCode::FORBIDDEN,
                    &json!({ "ok": false, "error": "Droits administrateur requis" }),
                );
            }
            let body = parse_json_body(&req.body).unwrap_or_else(|_| json!({}));
            let raw_id = req
                .query
                .get("id")
                .map(String::as_str)
                .or_else(|| body.get("id").and_then(Value::as_str))
                .unwrap_or("");
            let raw_url = req
                .query
                .get("url")
                .map(String::as_str)
                .or_else(|| body.get("url").and_then(Value::as_str))
                .unwrap_or("");
            match media::delete_media_any(
                &state.vroot,
                &state.public_dir,
                &state.firestore,
                &state.media_cache,
                raw_id,
                raw_url,
            )
            .await
            {
                Ok(deleted) => {
                    state.store.log_event("media-delete", &format!("Image supprimée : {deleted}"), "admin");
                    state.emit_live("media", json!({ "action": "delete", "url": deleted }));
                    json_resp(StatusCode::OK, &json!({ "ok": true, "deleted": deleted }))
                }
                Err((status, msg)) => json_resp(
                    StatusCode::from_u16(status).unwrap_or(StatusCode::BAD_REQUEST),
                    &json!({ "ok": false, "error": msg }),
                ),
            }
        }
        _ => json_resp(StatusCode::METHOD_NOT_ALLOWED, &json!({ "error": "méthode non autorisée" })),
    }
}

async fn api_engine_audit(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }
    if !verify_admin_request(&req, &state.store) {
        return json_resp(
            StatusCode::UNAUTHORIZED,
            &json!({ "ok": false, "error": "Authentification administrateur requise" }),
        );
    }
    let body = match parse_json_body(&req.body) {
        Ok(v) => v,
        Err(msg) => return json_resp(StatusCode::BAD_REQUEST, &json!({ "ok": false, "error": msg })),
    };
    let name = body.get("name").and_then(Value::as_str).unwrap_or("document.json");
    let doc = body.get("doc").or_else(|| body.get("json")).cloned().unwrap_or(Value::Null);
    let audit = json_engine::studio::op_studio_audit(&doc, name);
    json_resp(StatusCode::OK, &audit)
}

async fn api_engine_audit_catalog(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }
    if !verify_admin_request(&req, &state.store) {
        return json_resp(
            StatusCode::UNAUTHORIZED,
            &json!({ "ok": false, "error": "Authentification administrateur requise" }),
        );
    }
    let dir = state.public_dir.join("data");
    let report = tokio::task::spawn_blocking(move || audit_catalog_dir(&dir))
        .await
        .unwrap_or_else(|_| json!({ "ok": false, "error": "Échec de l'audit catalogue" }));
    json_resp(StatusCode::OK, &report)
}

async fn api_engine_math(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }
    if !verify_admin_request(&req, &state.store) {
        return json_resp(
            StatusCode::UNAUTHORIZED,
            &json!({ "ok": false, "error": "Authentification administrateur requise" }),
        );
    }
    let body = match parse_json_body(&req.body) {
        Ok(v) => v,
        Err(msg) => return json_resp(StatusCode::BAD_REQUEST, &json!({ "ok": false, "error": msg })),
    };
    let out = math_engine::dispatch(&body.to_string());
    json_str_resp(StatusCode::OK, out, &[])
}

async fn api_store_ns(
    State(state): State<Arc<AppState>>,
    AxumPath(ns): AxumPath<String>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    api_store_inner(state, ns, None, method, uri, headers, body).await
}

async fn api_store_ns_key(
    State(state): State<Arc<AppState>>,
    AxumPath((ns, key)): AxumPath<(String, String)>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let k = if key.is_empty() { None } else { Some(key) };
    api_store_inner(state, ns, k, method, uri, headers, body).await
}

async fn api_store_inner(
    state: Arc<AppState>,
    ns: String,
    key_opt: Option<String>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }
    if !is_valid_ns(&ns) {
        return json_resp(StatusCode::NOT_FOUND, &json!({ "error": format!("namespace inconnu : {ns}") }));
    }
    if let Some(ref k) = key_opt {
        if !is_valid_key(k) {
            return json_resp(StatusCode::BAD_REQUEST, &json!({ "error": "clé invalide" }));
        }
    }

    match req.method.as_str() {
        "GET" => {
            if is_admin_only_read_ns(&ns) && !verify_admin_request(&req, &state.store) {
                return json_resp(
                    StatusCode::UNAUTHORIZED,
                    &json!({ "ok": false, "error": "Authentification administrateur requise" }),
                );
            }
            json_resp(StatusCode::OK, &state.store.get_store(&ns, key_opt.as_deref()))
        }
        "POST" => {
            if is_admin_write_ns(&ns) && !verify_admin_request(&req, &state.store) {
                return json_resp(
                    StatusCode::FORBIDDEN,
                    &json!({ "ok": false, "error": "Droits administrateur requis" }),
                );
            }
            let body = match parse_json_body(&req.body) {
                Ok(v) => v,
                Err(msg) => return json_resp(StatusCode::BAD_REQUEST, &json!({ "ok": false, "error": msg })),
            };
            let key = body.get("key").and_then(Value::as_str).unwrap_or("");
            if !is_valid_key(key) {
                return json_resp(
                    StatusCode::BAD_REQUEST,
                    &json!({ "error": "champ « key » requis ou invalide" }),
                );
            }
            let val = body.get("value").cloned().unwrap_or(Value::Null);
            let res = state.store.set_store(&ns, key, val);
            if is_admin_write_ns(&ns) {
                let (rev, pub_rev) = state.store.revisions();
                state.emit_live("sync", json!({ "ns": ns, "key": key, "rev": rev, "pubRev": pub_rev }));
            }
            json_resp(StatusCode::OK, &res)
        }
        "DELETE" => {
            if is_admin_write_ns(&ns) && !verify_admin_request(&req, &state.store) {
                return json_resp(
                    StatusCode::FORBIDDEN,
                    &json!({ "ok": false, "error": "Droits administrateur requis" }),
                );
            }
            let Some(ref k) = key_opt else {
                return json_resp(StatusCode::BAD_REQUEST, &json!({ "error": "clé requise" }));
            };
            let res = state.store.delete_store(&ns, k);
            json_resp(StatusCode::OK, &res)
        }
        _ => json_resp(StatusCode::METHOD_NOT_ALLOWED, &json!({ "error": "méthode non autorisée" })),
    }
}

async fn api_intelligence_evaluate(
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }
    let body = match parse_json_body(&req.body) {
        Ok(v) => v,
        Err(msg) => return json_resp(StatusCode::BAD_REQUEST, &json!({ "ok": false, "error": msg })),
    };
    json_resp(StatusCode::OK, &evaluate_math_payload(&body))
}

async fn api_intelligence_mastery(
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Bytes,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, body);
    if let Some(err) = check_csrf(&req) {
        return err;
    }
    let body = match parse_json_body(&req.body) {
        Ok(v) => v,
        Err(msg) => return json_resp(StatusCode::BAD_REQUEST, &json!({ "ok": false, "error": msg })),
    };
    json_resp(StatusCode::OK, &json_engine::exercise::op_chapter_mastery(&body))
}

async fn api_not_found(uri: Uri) -> Response<Body> {
    json_resp(
        StatusCode::NOT_FOUND,
        &json!({ "ok": false, "error": format!("route API inconnue : {}", uri.path()) }),
    )
}

/* ── Service de fichiers statiques asynchrone avec liste blanche stricte ─── */

async fn serve_static(
    State(state): State<Arc<AppState>>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
) -> Response<Body> {
    let req = HttpRequest::from_axum(&method, &uri, &headers, Bytes::new());
    if req.pathname.starts_with("/api/") {
        return api_not_found(uri).await;
    }
    if req.method != "GET" && req.method != "HEAD" {
        return json_resp(StatusCode::METHOD_NOT_ALLOWED, &json!({ "error": "méthode non autorisée" }));
    }

    let lookup_path = if req.pathname == "/admin/" || req.pathname == "/admin" {
        "/admin/index.html"
    } else if req.pathname == "/favicon.ico" {
        "/public/logo.png"
    } else {
        req.pathname.as_str()
    };

    if !is_allowed_static_path(lookup_path) {
        return json_resp(StatusCode::FORBIDDEN, &json!({ "error": "accès interdit" }));
    }

    let resolved = match safe_resolve_under(&state.vroot, lookup_path) {
        Ok(p) if p.is_file() => p,
        Err("traversée de chemin interdite" | "chemin hors racine interdit" | "octet nul interdit") => {
            return json_resp(StatusCode::FORBIDDEN, &json!({ "error": "interdit" }));
        }
        _ => match safe_resolve_under(&state.public_dir, lookup_path) {
            Ok(p) if p.is_file() => p,
            _ => {
                let accept = req.headers.get("accept").map(String::as_str).unwrap_or("");
                if accept.contains("text/html") {
                    if let Ok(bytes) = tokio::fs::read(state.vroot.join("404.html")).await {
                        return Response::builder()
                            .status(StatusCode::NOT_FOUND)
                            .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                            .header(header::CACHE_CONTROL, "no-cache")
                            .body(if req.method == "HEAD" { Body::empty() } else { Body::from(bytes) })
                            .unwrap_or_else(|_| Response::new(Body::empty()));
                    }
                }
                return json_resp(
                    StatusCode::NOT_FOUND,
                    &json!({ "error": format!("fichier introuvable : {}", req.pathname) }),
                );
            }
        },
    };

    let meta = tokio::fs::metadata(&resolved).await.ok();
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
            let mut b = Response::builder()
                .status(StatusCode::NOT_MODIFIED)
                .header(header::CACHE_CONTROL, cache)
                .header(header::ETAG, tag);
            if req.pathname.starts_with("/admin") {
                b = b.header("X-Robots-Tag", "noindex, nofollow");
            }
            if lookup_path == "/sw.js" {
                b = b.header("Service-Worker-Allowed", "/");
            }
            return b.body(Body::empty()).unwrap_or_else(|_| Response::new(Body::empty()));
        }
    }

    let Ok(bytes) = tokio::fs::read(&resolved).await else {
        return json_resp(
            StatusCode::NOT_FOUND,
            &json!({ "error": format!("fichier introuvable : {}", req.pathname) }),
        );
    };

    let mut b = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::CACHE_CONTROL, cache);
    if let Some(tag) = etag.as_deref() {
        b = b.header(header::ETAG, tag);
    }
    if req.pathname.starts_with("/admin") {
        b = b.header("X-Robots-Tag", "noindex, nofollow");
    }
    if lookup_path == "/sw.js" {
        b = b.header("Service-Worker-Allowed", "/");
    }
    b.body(if req.method == "HEAD" { Body::empty() } else { Body::from(bytes) })
        .unwrap_or_else(|_| Response::new(Body::empty()))
}

/* ── Logique métier pure (audit catalogue & évaluation mathématique) ─────── */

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
        let errs = audit["schemaErrors"].as_array().map(|a| a.len()).unwrap_or(0);
        let warns = audit["schemaWarnings"].as_array().map(|a| a.len()).unwrap_or(0);
        total_errors += errs;
        total_warnings += warns;
        if errs > 0 && issues.len() < 100 {
            let first = audit["schemaErrors"][0]["message"]
                .as_str()
                .unwrap_or("Erreur structurelle");
            issues.push(json!({ "file": rel, "severity": "error", "count": errs, "message": first }));
        }
    }

    json!({
        "ok": invalid_json == 0 && total_errors == 0,
        "backend": "native",
        "filesScanned": files.len(),
        "invalidJson": invalid_json,
        "totalErrors": total_errors,
        "totalWarnings": total_warnings,
        "durationMs": started.elapsed().as_millis() as u64,
        "issues": issues
    })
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

/// Liste blanche stricte des ressources statiques publiques.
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

/* ── Assemblage du routeur Axum 0.8 + Middleware Tower-HTTP 0.7 ──────────── */

fn build_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/health", get(api_health))
        .route("/api/stream", get(api_stream))
        .route("/api/auth", any(api_auth))
        .route("/api/sync", any(api_sync))
        .route("/api/events", any(api_events))
        .route("/api/media", any(api_media))
        .route("/api/store/{ns}", any(api_store_ns))
        .route("/api/store/{ns}/{key}", any(api_store_ns_key))
        .route("/api/engine/audit", post(api_engine_audit))
        .route("/api/engine/audit-catalog", post(api_engine_audit_catalog))
        .route("/api/engine/math", post(api_engine_math))
        // Alias rétrocompatibles
        .route("/api/rust/audit", post(api_engine_audit))
        .route("/api/rust/audit-catalog", post(api_engine_audit_catalog))
        .route("/api/rust/math", post(api_engine_math))
        .route("/api/intelligence/evaluate", post(api_intelligence_evaluate))
        .route("/api/intelligence/mastery", post(api_intelligence_mastery))
        .fallback(serve_static)
        .with_state(state)
        .layer(CompressionLayer::new())
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("x-content-type-options"),
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("cross-origin-opener-policy"),
            HeaderValue::from_static("same-origin-allow-popups"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("strict-origin-when-cross-origin"),
        ))
        .layer(SetResponseHeaderLayer::if_not_present(
            HeaderName::from_static("permissions-policy"),
            HeaderValue::from_static("camera=(), microphone=(), geolocation=()"),
        ))
        .layer(RequestBodyLimitLayer::new(MAX_API_BODY_BYTES))
        .layer(TimeoutLayer::with_status_code(
            StatusCode::REQUEST_TIMEOUT,
            Duration::from_secs(30),
        ))
        .layer(CatchPanicLayer::new())
        .layer(TraceLayer::new_for_http())
}

async fn shutdown_signal() {
    let ctrl_c = async {
        let _ = tokio::signal::ctrl_c().await;
    };
    #[cfg(unix)]
    let terminate = async {
        if let Ok(mut sig) = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            sig.recv().await;
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => {},
        _ = terminate => {},
    }
    info!("Signal d'arrêt reçu — fermeture gracieuse en cours…");
}

#[tokio::main]
async fn main() {
    let vroot = resolve_root();
    load_dotenv(&vroot.join(".env"));

    tracing_subscriber::fmt()
        .with_env_filter(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info,tower_http=warn")),
        )
        .with_target(false)
        .compact()
        .init();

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

    let store = Store::open(data_dir);
    let db_display = store.db_path_display();
    let firestore = FirestoreClient::from_env();
    let (live_tx, _) = broadcast::channel::<LiveSignal>(128);

    let state = Arc::new(AppState {
        vroot,
        public_dir,
        store,
        firestore,
        media_cache: MediaCache::new(),
        rate_limiter: RateLimiter::new(),
        live_tx,
        started_at: Instant::now(),
    });

    let addr_str = format!("{host}:{port}");
    let addr: SocketAddr = addr_str.parse().unwrap_or_else(|_| SocketAddr::from(([127, 0, 0, 1], port)));
    let listener = match tokio::net::TcpListener::bind(addr).await {
        Ok(l) => l,
        Err(err) => {
            warn!("Échec d'écoute sur http://{addr} : {err}");
            std::process::exit(1);
        }
    };

    info!(
        version = SERVER_VERSION,
        persistence = state.persistence_label(),
        db = %db_display,
        "Mathix Server (Axum 0.8 + Tokio + Brotli/Zstd/Gzip + SSE) → http://{addr}"
    );

    let app = build_router(state);
    if let Err(err) = axum::serve(listener, app)
        .with_graceful_shutdown(shutdown_signal())
        .await
    {
        warn!("Erreur serveur HTTP : {err}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod static_guard_tests {
    use super::*;
    use axum::http::Request;
    use tower::ServiceExt;

    fn test_app() -> (Router, PathBuf) {
        let root = std::env::temp_dir().join(format!("mathix-axum-test-{}", crate::store::now_ms()));
        let pub_dir = root.join("public");
        let data_dir = root.join("server_data");
        let _ = fs::create_dir_all(&pub_dir);
        let _ = fs::write(root.join("index.html"), "<!doctype html><title>Mathix</title>");
        let (live_tx, _) = broadcast::channel::<LiveSignal>(32);
        let state = Arc::new(AppState {
            vroot: root.clone(),
            public_dir: pub_dir,
            store: Store::open(data_dir),
            firestore: FirestoreClient::from_env(),
            media_cache: MediaCache::new(),
            rate_limiter: RateLimiter::new(),
            live_tx,
            started_at: Instant::now(),
        });
        (build_router(state), root)
    }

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
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join("ok.json"), r#"{"title":"Test","sections":[]}"#).unwrap();
        fs::write(dir.join("broken.json"), r#"{bad json"#).unwrap();

        let report = audit_catalog_dir(&dir);
        assert_eq!(report["filesScanned"], 2);
        assert_eq!(report["invalidJson"], 1);
        assert_eq!(report["ok"], false);
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn evaluates_math_payload_with_bilingual_diagnostics() {
        let ok = evaluate_math_payload(&json!({
            "user": "\\cos(\\frac{\\pi}{3})",
            "expected": "0,5",
            "lang": "fr"
        }));
        assert_eq!(ok["match"], "exact");
        assert_eq!(ok["equivalent"], true);

        let sign = evaluate_math_payload(&json!({
            "user": "-2",
            "expected": "2",
            "lang": "ar"
        }));
        assert_eq!(sign["match"], "sign_error");
        assert_eq!(sign["equivalent"], false);
        assert!(sign["diagnostic"].as_str().unwrap().contains("لإشارة"));
    }

    #[tokio::test]
    async fn axum_health_auth_media_and_csrf_work_end_to_end() {
        let (app, root) = test_app();

        // 1. GET /api/health
        let res = app
            .clone()
            .oneshot(Request::builder().uri("/api/health").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(res.headers().get("x-content-type-options").unwrap(), "nosniff");
        let bytes = axum::body::to_bytes(res.into_body(), 64 * 1024).await.unwrap();
        let health: Value = serde_json::from_str(std::str::from_utf8(&bytes).unwrap()).unwrap();
        assert_eq!(health["ok"], true);
        assert_eq!(health["runtime"], "tokio-axum");
        assert_eq!(health["version"], SERVER_VERSION);

        // 2. CSRF protection blocks cross-origin POST
        let csrf = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/intelligence/evaluate")
                    .header("host", "mathix.example")
                    .header("origin", "https://evil.example")
                    .body(Body::from(r#"{"user":"2","expected":"2"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(csrf.status(), StatusCode::FORBIDDEN);

        // 3. Admin login -> upload PNG -> public GET /api/media?id=... -> DELETE -> 404
        let login_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/auth")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"action":"login","passcode":"00000000"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(login_res.status(), StatusCode::OK);
        let login_bytes = axum::body::to_bytes(login_res.into_body(), 64 * 1024).await.unwrap();
        let login_json: Value = serde_json::from_str(std::str::from_utf8(&login_bytes).unwrap()).unwrap();
        let token = login_json["token"].as_str().unwrap().to_string();

        // Tiny valid 1x1 PNG
        let png_data_url = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
        let up_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/api/media")
                    .header("authorization", format!("Bearer {token}"))
                    .header("content-type", "application/json")
                    .body(Body::from(
                        json!({ "filename": "courbe.png", "dataUrl": png_data_url, "width": 1, "height": 1 }).to_string(),
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(up_res.status(), StatusCode::OK);
        let up_bytes = axum::body::to_bytes(up_res.into_body(), 64 * 1024).await.unwrap();
        let up_json: Value = serde_json::from_str(std::str::from_utf8(&up_bytes).unwrap()).unwrap();
        let media_id = up_json["id"].as_str().unwrap().to_string();
        assert!(up_json["url"].as_str().unwrap().starts_with("/api/media?id="));

        // Public fetch without auth returns binary PNG with immutable caching
        let get_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri(format!("/api/media?id={media_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(get_res.status(), StatusCode::OK);
        assert_eq!(get_res.headers().get("content-type").unwrap(), "image/png");
        let img_bytes = axum::body::to_bytes(get_res.into_body(), 64 * 1024).await.unwrap();
        assert_eq!(&img_bytes[..8], b"\x89PNG\r\n\x1a\n");

        // Admin delete removes media -> subsequent GET returns 404
        let del_res = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("DELETE")
                    .uri(format!("/api/media?id={media_id}"))
                    .header("authorization", format!("Bearer {token}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(del_res.status(), StatusCode::OK);

        let gone = app
            .oneshot(
                Request::builder()
                    .uri(format!("/api/media?id={media_id}"))
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(gone.status(), StatusCode::NOT_FOUND);

        let _ = fs::remove_dir_all(&root);
    }
}
