//! `mathix_backend` — Serveur HTTP et couches profondes 100 % Rust de Mathix.
//!
//! Regroupe dans un unique binaire natif :
//! - `/api/engine`      : sessions isolées du moteur UI/pédagogie (`mathix_frontend`), mode natif
//! - `/api/json-engine` : point d'entrée direct du moteur Rust `json_engine` (CRDT, schémas, Studio)
//! - `/api/math-engine` : point d'entrée direct du moteur Rust `math_engine` (LaTeX, `tkz-tab`, réponses)
//! - `/api/sync`        : synchronisation bidirectionnelle Élève ↔ Admin (CRDT Rust + tombstones)
//! - `/api/auth`        : authentification HMAC-SHA256 / `scrypt` Admin & Élève téléphone + anti-bruteforce
//! - `/api/media`       : médiathèque binaire (sniffing, dimensions, SHA-256, stockage & cache LRU)
//! - `/api/events`      : journal d'activité administrateur
//! - `/api/health`      : télémétrie temps réel des moteurs Rust et de la persistance
//! - Serveur statique   : coque HTML/CSS/JS/KaTeX/données avec deux WASM publics et sources internes privées

pub mod auth;
pub mod engine;
pub mod http_static;
pub mod media;
mod replay;
pub mod store;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use axum::body::{Body, Bytes};
use axum::extract::{DefaultBodyLimit, Query, Request, State};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::routing::{any, post};
use axum::Router;
use serde_json::{json, Value};

use crate::auth::{
    build_student_cookie_header, decode_admin_headers, decode_student_headers, hash_passcode,
    is_anonymous_device_id, is_valid_student_id, issue_admin_token, issue_student_token,
    normalize_phone, now_ms, verify_admin_passcode_raw, verify_scrypt, AuthGuard, StudentAccount,
};
use crate::engine::EngineHub;
use crate::http_static::{serve_static_request, StaticFiles};
use crate::media::MediaStore;
use crate::store::{StoreState, ADMIN_WRITE_NS};
use json_engine::exercise::sanitize_str;

const MAX_BODY_BYTES: usize = 2 * 1024 * 1024;

pub struct BackendState {
    pub root_dir: PathBuf,
    pub auth_guard: AuthGuard,
    pub store: StoreState,
    pub media: MediaStore,
    pub engine: EngineHub,
    files: StaticFiles,
    replay: replay::ReplayLog,
}

impl BackendState {
    pub fn new(root_dir: PathBuf, data_dir: Option<PathBuf>) -> Self {
        let data_ref = data_dir.as_deref();
        let store = StoreState::new(data_ref);
        let media = MediaStore::new(&root_dir, data_ref);
        let engine = EngineHub::new(&root_dir);
        Self {
            root_dir,
            auth_guard: AuthGuard::new(),
            store,
            media,
            engine,
            files: StaticFiles::default(),
            replay: replay::ReplayLog::default(),
        }
    }

    pub fn is_admin_authenticated(&self, headers: &HeaderMap) -> bool {
        let secret = self.store.signing_secret();
        decode_admin_headers(headers, &secret, &self.auth_guard).is_some()
    }
}

pub fn build_router(state: Arc<BackendState>) -> Router {
    Router::new()
        .route("/api/health", any(handle_health))
        .route("/api/auth", any(handle_auth))
        .route("/api/sync", any(handle_sync))
        .route("/api/events", any(handle_events))
        .route("/api/media", any(handle_media))
        .route("/api/engine", post(handle_engine))
        .route("/api/json-engine", post(handle_json_engine))
        .route("/api/math-engine", post(handle_math_engine))
        .fallback(handle_fallback)
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES + 64 * 1024))
        .with_state(state)
}

/// Disque, scrypt, compression et moteurs bloquent le fil qui les exécute : ils tournent
/// hors des fils réseau, qui restent libres de répondre aux autres.
async fn offload(work: impl FnOnce() -> Response + Send + 'static) -> Response {
    tokio::task::spawn_blocking(work).await.unwrap_or_else(|_| {
        json_response(
            StatusCode::INTERNAL_SERVER_ERROR,
            &json!({ "ok": false, "error": "Erreur interne" }),
            &[],
        )
    })
}

fn json_response(status: StatusCode, payload: &Value, extra_headers: &[(&str, String)]) -> Response {
    let bytes = serde_json::to_vec(payload).unwrap_or_else(|_| b"{\"ok\":false}".to_vec());
    json_bytes(status, bytes, extra_headers)
}

fn json_bytes(status: StatusCode, bytes: Vec<u8>, extra_headers: &[(&str, String)]) -> Response {
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .header("X-Content-Type-Options", "nosniff");
    for (k, v) in extra_headers {
        if let Ok(hv) = HeaderValue::from_str(v) {
            builder = builder.header(*k, hv);
        }
    }
    builder.body(Body::from(bytes)).unwrap()
}

fn parse_json_bytes(bytes: &Bytes) -> Result<Value, Response> {
    if bytes.len() > MAX_BODY_BYTES {
        return Err(json_response(
            StatusCode::PAYLOAD_TOO_LARGE,
            &json!({ "ok": false, "error": "Payload trop volumineux" }),
            &[],
        ));
    }
    if bytes.is_empty() || bytes.iter().all(|b| b.is_ascii_whitespace()) {
        return Ok(json!({}));
    }
    serde_json::from_slice(bytes).map_err(|_| {
        json_response(
            StatusCode::BAD_REQUEST,
            &json!({ "ok": false, "error": "Corps JSON invalide" }),
            &[],
        )
    })
}

/* ── /api/health ────────────────────────────────────────────────────────── */

async fn handle_health(
    method: Method,
    State(state): State<Arc<BackendState>>,
) -> impl IntoResponse {
    if method != Method::GET && method != Method::HEAD {
        return json_response(
            StatusCode::METHOD_NOT_ALLOWED,
            &json!({ "ok": false, "error": "Méthode non autorisée" }),
            &[],
        );
    }
    let mut status = state.store.ping();
    if let Some(obj) = status.as_object_mut() {
        obj.insert("backend".into(), json!("rust"));
        obj.insert("remoteEngine".into(), json!(true));
        obj.insert("syncEngine".into(), json!("rust-native"));
        obj.insert("version".into(), json!(env!("CARGO_PKG_VERSION")));
        obj.insert(
            "activeSessions".into(),
            json!(state.engine.active_sessions_count()),
        );
        obj.insert("wasmExposedToFrontend".into(), json!(true));
        obj.insert(
            "engines".into(),
            json!({
                "math": math_engine::VERSION,
                "json": json_engine::VERSION,
                "app": "mathix_frontend 1.0.0 (native-rust-backend)",
            }),
        );
    }
    if method == Method::HEAD {
        return Response::builder()
            .status(StatusCode::OK)
            .header(header::CACHE_CONTROL, "no-store")
            .header("X-Content-Type-Options", "nosniff")
            .body(Body::empty())
            .unwrap();
    }
    json_response(StatusCode::OK, &status, &[])
}

/* ── /api/engine · /api/json-engine · /api/math-engine ──────────────────── */

async fn handle_engine(headers: HeaderMap, state: State<Arc<BackendState>>, body: Bytes) -> Response {
    offload(move || engine_request(headers, state, body)).await
}

fn engine_request(
    headers: HeaderMap,
    State(state): State<Arc<BackendState>>,
    body_bytes: Bytes,
) -> Response {
    let req = match parse_json_bytes(&body_bytes) {
        Ok(v) => v,
        Err(resp) => return resp,
    };
    let header_sid = headers
        .get("x-mathix-session")
        .and_then(|v| v.to_str().ok())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let body_sid = req
        .get("sessionId")
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned);
    let sid_in = header_sid.or(body_sid);

    let scope_is_admin = headers
        .get("x-mathix-scope")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|s| s.eq_ignore_ascii_case("admin"))
        || req.get("isAdmin").and_then(Value::as_bool) == Some(true);
    let admin_verified = state.is_admin_authenticated(&headers);

    let (sid_out, resp) = state
        .engine
        .dispatch(sid_in.as_deref(), scope_is_admin, admin_verified, req);
    json_response(
        StatusCode::OK,
        &resp,
        &[("X-Mathix-Session", sid_out)],
    )
}

async fn handle_json_engine(body: Bytes) -> Response {
    offload(move || json_engine_request(body)).await
}

fn json_engine_request(body_bytes: Bytes) -> Response {
    if body_bytes.len() > MAX_BODY_BYTES {
        return json_response(
            StatusCode::PAYLOAD_TOO_LARGE,
            &json!({ "ok": false, "error": "Payload trop volumineux" }),
            &[],
        );
    }
    let input = String::from_utf8_lossy(&body_bytes);
    let raw_out = json_engine::dispatch(&input);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .header("X-Content-Type-Options", "nosniff")
        .body(Body::from(raw_out))
        .unwrap()
}

async fn handle_math_engine(body: Bytes) -> Response {
    offload(move || math_engine_request(body)).await
}

fn math_engine_request(body_bytes: Bytes) -> Response {
    if body_bytes.len() > MAX_BODY_BYTES {
        return json_response(
            StatusCode::PAYLOAD_TOO_LARGE,
            &json!({ "ok": false, "error": "Payload trop volumineux" }),
            &[],
        );
    }
    let input = String::from_utf8_lossy(&body_bytes);
    let raw_out = math_engine::dispatch(&input);
    Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
        .header(header::CACHE_CONTROL, "no-store")
        .header("X-Content-Type-Options", "nosniff")
        .body(Body::from(raw_out))
        .unwrap()
}

/* ── /api/auth ──────────────────────────────────────────────────────────── */

async fn handle_auth(method: Method, headers: HeaderMap, query: Query<HashMap<String, String>>, state: State<Arc<BackendState>>, body: Bytes) -> Response {
    offload(move || auth_request(method, headers, query, state, body)).await
}

fn auth_request(
    method: Method,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    State(state): State<Arc<BackendState>>,
    body_bytes: Bytes,
) -> Response {
    let query_scope = query.get("scope").map(String::as_str).unwrap_or("");
    let persistence = state.store.persistence_mode();
    let secret = state.store.signing_secret();

    match method {
        Method::GET => {
            if query_scope == "student" {
                if let Some((_, st)) = decode_student_headers(&headers, &secret, &state.auth_guard) {
                    return json_response(
                        StatusCode::OK,
                        &json!({
                            "ok": true,
                            "backend": "rust",
                            "persistence": persistence,
                            "scope": "student",
                            "authenticated": true,
                            "expiresAt": st.exp,
                            "user": st.to_public_json(),
                        }),
                        &[],
                    );
                }
                return json_response(
                    StatusCode::OK,
                    &json!({
                        "ok": true,
                        "backend": "rust",
                        "persistence": persistence,
                        "scope": "student",
                        "authenticated": false,
                        "expiresAt": null,
                        "user": null,
                    }),
                    &[],
                );
            }

            let admin_payload = decode_admin_headers(&headers, &secret, &state.auth_guard);
            let exp = admin_payload
                .as_ref()
                .and_then(|p| p.get("exp"))
                .and_then(Value::as_u64);
            json_response(
                StatusCode::OK,
                &json!({
                    "ok": true,
                    "backend": "rust",
                    "persistence": persistence,
                    "mode": "exclusive",
                    "claimed": true,
                    "authenticated": admin_payload.is_some(),
                    "expiresAt": exp,
                }),
                &[],
            )
        }
        Method::POST => {
            if let Err(retry_sec) = state.auth_guard.check_rate_limit(&headers) {
                let mins = retry_sec.div_ceil(60).max(1);
                return json_response(
                    StatusCode::TOO_MANY_REQUESTS,
                    &json!({
                        "ok": false,
                        "error": format!("Accès temporairement bloqué. Réessayez dans {mins} min."),
                        "retryAfterSec": retry_sec,
                    }),
                    &[],
                );
            }

            let body = match parse_json_bytes(&body_bytes) {
                Ok(v) => v,
                Err(resp) => return resp,
            };
            let scope = body
                .get("scope")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or(if query_scope.is_empty() {
                    "admin"
                } else {
                    query_scope
                });
            let action = body
                .get("action")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
                .unwrap_or("login");

            if scope == "student" {
                let phone_raw = body.get("phone").and_then(Value::as_str).unwrap_or("");
                let password = body.get("password").and_then(Value::as_str).unwrap_or("");

                if action == "register" {
                    let Some((norm_phone, student_id)) = normalize_phone(phone_raw) else {
                        return json_response(
                            StatusCode::BAD_REQUEST,
                            &json!({
                                "ok": false,
                                "error": "Numéro de téléphone invalide (ex. 06 12 34 56 78).",
                            }),
                            &[],
                        );
                    };
                    let fn_clean = sanitize_str(
                        body.get("firstName").and_then(Value::as_str).unwrap_or(""),
                        60,
                    );
                    let ln_clean = sanitize_str(
                        body.get("lastName").and_then(Value::as_str).unwrap_or(""),
                        60,
                    );
                    if fn_clean.chars().count() < 2 || ln_clean.chars().count() < 2 {
                        return json_response(
                            StatusCode::BAD_REQUEST,
                            &json!({
                                "ok": false,
                                "error": "Saisissez votre prénom et votre nom (2 caractères min.).",
                            }),
                            &[],
                        );
                    }
                    if !(6..=128).contains(&password.len()) {
                        return json_response(
                            StatusCode::BAD_REQUEST,
                            &json!({
                                "ok": false,
                                "error": "Choisissez un mot de passe d’au moins 6 caractères.",
                            }),
                            &[],
                        );
                    }
                    let unique_chars: std::collections::HashSet<char> = password.chars().collect();
                    if unique_chars.len() < 3 {
                        return json_response(
                            StatusCode::BAD_REQUEST,
                            &json!({
                                "ok": false,
                                "error": "Mot de passe trop répétitif : utilisez au moins 3 caractères différents.",
                            }),
                            &[],
                        );
                    }
                    let class_id = sanitize_str(
                        body.get("classId").and_then(Value::as_str).unwrap_or(""),
                        60,
                    );
                    let (salt, hash) = hash_passcode(password, None);
                    let now = now_ms();
                    let account = StudentAccount {
                        student_id,
                        phone: norm_phone,
                        first_name: fn_clean,
                        last_name: ln_clean,
                        class_id,
                        salt,
                        hash,
                        created_at: now,
                        updated_at: now,
                    };
                    let Ok(saved) = state.store.create_student_account(account) else {
                        return json_response(
                            StatusCode::CONFLICT,
                            &json!({
                                "ok": false,
                                "error": "Un compte existe déjà avec ce numéro. Connectez-vous avec votre mot de passe.",
                            }),
                            &[],
                        );
                    };
                    state.auth_guard.clear_failures(&headers);
                    let (token, exp) = issue_student_token(&secret, &saved);
                    let cookie = build_student_cookie_header(&headers, &token, 7 * 24 * 60 * 60);
                    let disp = format!("{} {}", saved.first_name, saved.last_name)
                        .trim()
                        .to_string();
                    state.store.append_event(
                        "student-register",
                        &format!("Nouveau compte élève ({disp})"),
                        "eleve",
                    );
                    let user_json = json!({
                        "uid": saved.student_id,
                        "phone": saved.phone,
                        "email": "",
                        "provider": "phone",
                        "firstName": saved.first_name,
                        "lastName": saved.last_name,
                        "displayName": disp,
                        "photoURL": "",
                    });
                    return json_response(
                        StatusCode::OK,
                        &json!({
                            "ok": true,
                            "backend": "rust",
                            "persistence": persistence,
                            "scope": "student",
                            "token": token,
                            "expiresAt": exp,
                            "user": user_json,
                        }),
                        &[("Set-Cookie", cookie)],
                    );
                }

                // Connexion élève téléphone
                let Some((norm_phone, _)) = normalize_phone(phone_raw) else {
                    return json_response(
                        StatusCode::BAD_REQUEST,
                        &json!({
                            "ok": false,
                            "error": "Numéro de téléphone et mot de passe requis.",
                        }),
                        &[],
                    );
                };
                if password.is_empty() {
                    return json_response(
                        StatusCode::BAD_REQUEST,
                        &json!({
                            "ok": false,
                            "error": "Numéro de téléphone et mot de passe requis.",
                        }),
                        &[],
                    );
                }
                let account_opt = state.store.get_student_account_by_phone(&norm_phone);
                let Some(acc) = account_opt.filter(|a| verify_scrypt(password, &a.salt, &a.hash))
                else {
                    let (rem, retry_opt) = state.auth_guard.record_failure(&headers);
                    let mut err = json!({
                        "ok": false,
                        "error": "Numéro de téléphone ou mot de passe incorrect.",
                        "remainingAttempts": rem,
                    });
                    if let Some(r) = retry_opt {
                        err["retryAfterSec"] = json!(r);
                    }
                    return json_response(StatusCode::UNAUTHORIZED, &err, &[]);
                };

                state.auth_guard.clear_failures(&headers);
                let (token, exp) = issue_student_token(&secret, &acc);
                let cookie = build_student_cookie_header(&headers, &token, 7 * 24 * 60 * 60);
                let disp = format!("{} {}", acc.first_name, acc.last_name)
                    .trim()
                    .to_string();
                state.store.append_event(
                    "student-login",
                    &format!("Connexion élève ({disp})"),
                    "eleve",
                );
                let user_json = json!({
                    "uid": acc.student_id,
                    "phone": acc.phone,
                    "email": "",
                    "provider": "phone",
                    "firstName": acc.first_name,
                    "lastName": acc.last_name,
                    "displayName": if disp.is_empty() { acc.phone } else { disp },
                    "photoURL": "",
                });
                return json_response(
                    StatusCode::OK,
                    &json!({
                        "ok": true,
                        "backend": "rust",
                        "persistence": persistence,
                        "scope": "student",
                        "token": token,
                        "expiresAt": exp,
                        "user": user_json,
                    }),
                    &[("Set-Cookie", cookie)],
                );
            }

            // Rafraîchissement du jeton Admin
            if action == "refresh" {
                let Some(payload) = decode_admin_headers(&headers, &secret, &state.auth_guard)
                else {
                    return json_response(
                        StatusCode::UNAUTHORIZED,
                        &json!({ "ok": false, "error": "Session expirée. Reconnectez-vous." }),
                        &[],
                    );
                };
                if let (Some(jti), Some(exp)) = (
                    payload.get("jti").and_then(Value::as_str),
                    payload.get("exp").and_then(Value::as_u64),
                ) {
                    state.auth_guard.revoke_jti(jti, exp);
                }
                let (token, exp) = issue_admin_token(&secret);
                return json_response(
                    StatusCode::OK,
                    &json!({
                        "ok": true,
                        "backend": "rust",
                        "persistence": persistence,
                        "mode": "exclusive",
                        "token": token,
                        "expiresAt": exp,
                    }),
                    &[],
                );
            }

            // Connexion Admin par code d'accès
            let passcode = body
                .get("passcode")
                .or_else(|| body.get("pass"))
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            if passcode.is_empty() {
                return json_response(
                    StatusCode::BAD_REQUEST,
                    &json!({ "ok": false, "error": "Code d’accès requis." }),
                    &[],
                );
            }
            if !verify_admin_passcode_raw(passcode) {
                let (rem, retry_opt) = state.auth_guard.record_failure(&headers);
                let mut err = json!({
                    "ok": false,
                    "error": "Code d’accès incorrect.",
                    "remainingAttempts": rem,
                });
                if let Some(r) = retry_opt {
                    err["retryAfterSec"] = json!(r);
                }
                return json_response(StatusCode::UNAUTHORIZED, &err, &[]);
            }

            state.auth_guard.clear_failures(&headers);
            state
                .store
                .append_event("admin-login", "Connexion console administration", "admin");
            let (token, exp) = issue_admin_token(&secret);
            json_response(
                StatusCode::OK,
                &json!({
                    "ok": true,
                    "backend": "rust",
                    "persistence": persistence,
                    "mode": "exclusive",
                    "token": token,
                    "expiresAt": exp,
                }),
                &[],
            )
        }
        Method::DELETE => {
            if query_scope == "student" {
                let mut revoked = false;
                if let Some((payload, _)) =
                    decode_student_headers(&headers, &secret, &state.auth_guard)
                    && let (Some(jti), Some(exp)) = (
                        payload.get("jti").and_then(Value::as_str),
                        payload.get("exp").and_then(Value::as_u64),
                    )
                {
                    state.auth_guard.revoke_jti(jti, exp);
                    revoked = true;
                }
                let cookie = build_student_cookie_header(&headers, "", 0);
                return json_response(
                    StatusCode::OK,
                    &json!({ "ok": true, "scope": "student", "revoked": revoked }),
                    &[("Set-Cookie", cookie)],
                );
            }

            let mut revoked = false;
            if let Some(payload) = decode_admin_headers(&headers, &secret, &state.auth_guard)
                && let (Some(jti), Some(exp)) = (
                    payload.get("jti").and_then(Value::as_str),
                    payload.get("exp").and_then(Value::as_u64),
                )
            {
                state.auth_guard.revoke_jti(jti, exp);
                revoked = true;
            }
            if revoked {
                state.store.append_event(
                    "admin-logout",
                    "Déconnexion console administration",
                    "admin",
                );
            }
            json_response(StatusCode::OK, &json!({ "ok": true, "revoked": revoked }), &[])
        }
        _ => json_response(
            StatusCode::METHOD_NOT_ALLOWED,
            &json!({ "ok": false, "error": "Méthode non autorisée" }),
            &[],
        ),
    }
}

/* ── /api/sync ──────────────────────────────────────────────────────────── */

async fn handle_sync(method: Method, headers: HeaderMap, query: Query<HashMap<String, String>>, state: State<Arc<BackendState>>, body: Bytes) -> Response {
    offload(move || sync_request(method, headers, query, state, body)).await
}

fn sync_request(
    method: Method,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    State(state): State<Arc<BackendState>>,
    body_bytes: Bytes,
) -> Response {
    let persistence = state.store.persistence_mode();
    let secret = state.store.signing_secret();

    match method {
        Method::GET => {
            let scope = if query.get("scope").map(String::as_str) == Some("admin") {
                "admin"
            } else {
                "student"
            };
            let since: u64 = query
                .get("since")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            let st_since: u64 = query
                .get("stSince")
                .and_then(|s| s.parse().ok())
                .unwrap_or(0);
            let student_id = query.get("studentId").map(String::as_str).unwrap_or("");

            if scope == "admin" {
                if !state.is_admin_authenticated(&headers) {
                    return json_response(
                        StatusCode::UNAUTHORIZED,
                        &json!({
                            "ok": false,
                            "error": "Authentification administrateur requise",
                        }),
                        &[],
                    );
                }
                let action = query.get("action").map(String::as_str).unwrap_or("");
                if action == "student-detail" {
                    let mut detail = state.store.get_admin_student_detail(student_id);
                    if let Some(obj) = detail.as_object_mut() {
                        obj.insert("ok".into(), json!(true));
                        obj.insert("backend".into(), json!("rust"));
                        obj.insert("persistence".into(), json!(persistence));
                        obj.insert("scope".into(), json!("admin"));
                        obj.insert("action".into(), json!("student-detail"));
                    }
                    return json_response(StatusCode::OK, &detail, &[]);
                }
                if action == "class-sensors" {
                    let cid = query.get("classId").map(String::as_str).unwrap_or("");
                    let chid = query.get("chapterId").map(String::as_str).unwrap_or("");
                    let records = state.store.get_admin_class_sensors(cid, chid);
                    return json_response(
                        StatusCode::OK,
                        &json!({
                            "ok": true,
                            "backend": "rust",
                            "persistence": persistence,
                            "scope": "admin",
                            "action": "class-sensors",
                            "classId": cid,
                            "chapterId": chid,
                            "records": records,
                        }),
                        &[],
                    );
                }

                let mut snap = state.store.get_admin_sync_snapshot(since);
                if let Some(obj) = snap.as_object_mut() {
                    obj.insert("ok".into(), json!(true));
                    obj.insert("backend".into(), json!("rust"));
                    obj.insert("persistence".into(), json!(persistence));
                    obj.insert("scope".into(), json!("admin"));
                }
                return json_response(StatusCode::OK, &snap, &[]);
            }

            let phone_user = decode_student_headers(&headers, &secret, &state.auth_guard)
                .map(|(_, st)| st);
            let readable_id = if phone_user.is_some() || is_anonymous_device_id(student_id) {
                student_id
            } else {
                ""
            };
            let mut snap = state.store.get_student_sync_snapshot(
                readable_id,
                since,
                st_since,
                phone_user.as_ref(),
            );
            if let Some(obj) = snap.as_object_mut() {
                obj.insert("ok".into(), json!(true));
                obj.insert("backend".into(), json!("rust"));
                obj.insert("persistence".into(), json!(persistence));
                obj.insert("scope".into(), json!("student"));
                obj.insert("authenticated".into(), json!(phone_user.is_some()));
                obj.insert(
                    "uid".into(),
                    json!(phone_user.as_ref().map(|u| u.uid.as_str())),
                );
            }
            json_response(StatusCode::OK, &snap, &[])
        }
        Method::POST => {
            let body = match parse_json_bytes(&body_bytes) {
                Ok(v) => v,
                Err(resp) => return resp,
            };
            let namespaces = body
                .get("namespaces")
                .filter(|v| v.is_object())
                .cloned()
                .unwrap_or_else(|| json!({}));
            let events = body
                .get("events")
                .and_then(Value::as_array)
                .cloned()
                .unwrap_or_default();
            let req_scope = if body.get("scope").and_then(Value::as_str) == Some("admin") {
                "admin"
            } else {
                "student"
            };
            let touches_admin_ns = namespaces
                .as_object()
                .is_some_and(|m| m.keys().any(|k| ADMIN_WRITE_NS.contains(&k.as_str())));

            if req_scope == "admin" || touches_admin_ns {
                if !state.is_admin_authenticated(&headers) {
                    return json_response(
                        StatusCode::FORBIDDEN,
                        &json!({
                            "ok": false,
                            "error": "Droits administrateur requis pour publier ou modifier la plateforme",
                        }),
                        &[],
                    );
                }

                return state.replay.run("admin", &body, || {
                    let admin_action = body
                        .get("adminAction")
                        .and_then(Value::as_str)
                        .unwrap_or("");
                    if admin_action == "user-update" {
                        let acc_id = body
                            .get("accountId")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let patch = body.get("patch").cloned().unwrap_or_else(|| json!({}));
                        if let Err((code, msg)) = state.store.admin_update_user(acc_id, &patch) {
                            return Err(json_response(
                                StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST),
                                &json!({ "ok": false, "error": msg }),
                                &[],
                            ));
                        }
                        let mut snap = state.store.get_admin_sync_snapshot(0);
                        if let Some(obj) = snap.as_object_mut() {
                            obj.insert("ok".into(), json!(true));
                            obj.insert("backend".into(), json!("rust"));
                            obj.insert("persistence".into(), json!(persistence));
                            obj.insert("scope".into(), json!("admin"));
                        }
                        return Ok(snap);
                    }
                    if admin_action == "user-set-password" {
                        let acc_id = body
                            .get("accountId")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        let phone = body.get("phone").and_then(Value::as_str).unwrap_or("");
                        let new_pass = body
                            .get("newPassword")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        if let Err((code, msg)) =
                            state.store.admin_set_student_password(acc_id, phone, new_pass)
                        {
                            return Err(json_response(
                                StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST),
                                &json!({ "ok": false, "error": msg }),
                                &[],
                            ));
                        }
                        return Ok(json!({
                            "ok": true,
                            "backend": "rust",
                            "persistence": persistence,
                            "scope": "admin",
                        }));
                    }
                    if admin_action == "user-delete" {
                        let acc_id = body
                            .get("accountId")
                            .and_then(Value::as_str)
                            .unwrap_or("");
                        if let Err((code, msg)) = state.store.admin_delete_user(acc_id) {
                            return Err(json_response(
                                StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST),
                                &json!({ "ok": false, "error": msg }),
                                &[],
                            ));
                        }
                        let mut snap = state.store.get_admin_sync_snapshot(0);
                        if let Some(obj) = snap.as_object_mut() {
                            obj.insert("ok".into(), json!(true));
                            obj.insert("backend".into(), json!("rust"));
                            obj.insert("persistence".into(), json!(persistence));
                            obj.insert("scope".into(), json!("admin"));
                        }
                        return Ok(snap);
                    }

                    match state.store.merge_admin_sync(&namespaces, &events) {
                        Ok(mut snap) => {
                            if let Some(obj) = snap.as_object_mut() {
                                obj.insert("ok".into(), json!(true));
                                obj.insert("backend".into(), json!("rust"));
                                obj.insert("persistence".into(), json!(persistence));
                                obj.insert("scope".into(), json!("admin"));
                            }
                            return Ok(snap);
                        }
                        Err(msg) => {
                            return Err(json_response(
                                StatusCode::BAD_REQUEST,
                                &json!({ "ok": false, "error": msg }),
                                &[],
                            ));
                        }
                    }

                });
            }

            // Synchronisation Élève → Serveur Rust (CRDT)
            let phone_user = decode_student_headers(&headers, &secret, &state.auth_guard)
                .map(|(_, st)| st);
            let raw_sid = body
                .get("studentId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .trim();
            let student_id = phone_user
                .as_ref()
                .map(|u| u.uid.as_str())
                .unwrap_or(raw_sid);

            if phone_user.is_none() && !is_valid_student_id(student_id) {
                return json_response(
                    StatusCode::BAD_REQUEST,
                    &json!({ "ok": false, "error": "Identifiant élève invalide" }),
                    &[],
                );
            }
            if phone_user.is_none() && !is_anonymous_device_id(student_id) {
                return json_response(
                    StatusCode::UNAUTHORIZED,
                    &json!({
                        "ok": false,
                        "error": "Session élève expirée : reconnectez-vous pour synchroniser",
                    }),
                    &[],
                );
            }

            state.replay.run(&format!("student:{student_id}"), &body, || {
                let reset = body.get("reset").and_then(Value::as_bool).unwrap_or(false);
                let merged = match state.store.merge_student_sync(
                    student_id,
                    &namespaces,
                    &events,
                    phone_user.as_ref(),
                    reset,
                ) {
                    Ok(m) => m,
                    Err(e) => {
                        return Err(json_response(
                            StatusCode::BAD_REQUEST,
                            &json!({ "ok": false, "error": e }),
                            &[],
                        ));
                    }
                };

                let since_pub = body.get("sincePub").and_then(Value::as_u64).unwrap_or(0);
                let pub_rev = merged.get("pubRev").and_then(Value::as_u64).unwrap_or(1);
                let st_rev = merged.get("stRev").and_then(Value::as_u64).unwrap_or(1);
                let mut out = json!({
                    "ok": true,
                    "backend": "rust",
                    "persistence": persistence,
                    "scope": "student",
                    "authenticated": phone_user.is_some(),
                    "uid": phone_user.as_ref().map(|u| u.uid.as_str()),
                    "updated": merged.get("updated").cloned().unwrap_or(json!(0)),
                    "rev": pub_rev,
                    "stRev": st_rev,
                    "student": merged.get("student").cloned().unwrap_or(Value::Null),
                    "syncedAt": now_ms(),
                });
                if since_pub < pub_rev {
                    let pub_snap = state.store.get_student_sync_snapshot(
                        student_id,
                        0,
                        st_rev,
                        phone_user.as_ref(),
                    );
                    if pub_snap.get("changed").and_then(Value::as_bool) == Some(true)
                        && let Some(obj) = out.as_object_mut()
                    {
                        if let Some(ov) = pub_snap.get("overrides") {
                            obj.insert("overrides".into(), ov.clone());
                        }
                        if let Some(cfg) = pub_snap.get("config") {
                            obj.insert("config".into(), cfg.clone());
                        }
                    }
                }
                Ok(out)
            })
        }
        _ => json_response(
            StatusCode::METHOD_NOT_ALLOWED,
            &json!({ "ok": false, "error": "Méthode non autorisée" }),
            &[],
        ),
    }
}

/* ── /api/events ────────────────────────────────────────────────────────── */

async fn handle_events(method: Method, headers: HeaderMap, state: State<Arc<BackendState>>, body: Bytes) -> Response {
    offload(move || events_request(method, headers, state, body)).await
}

fn events_request(
    method: Method,
    headers: HeaderMap,
    State(state): State<Arc<BackendState>>,
    body_bytes: Bytes,
) -> Response {
    let persistence = state.store.persistence_mode();
    match method {
        Method::GET => {
            if !state.is_admin_authenticated(&headers) {
                return json_response(
                    StatusCode::UNAUTHORIZED,
                    &json!({ "ok": false, "error": "Authentification administrateur requise" }),
                    &[],
                );
            }
            let events = state.store.list_events(120);
            json_response(
                StatusCode::OK,
                &json!({ "ok": true, "backend": "rust", "persistence": persistence, "events": events }),
                &[],
            )
        }
        Method::POST => {
            if !state.is_admin_authenticated(&headers) {
                return json_response(
                    StatusCode::FORBIDDEN,
                    &json!({ "ok": false, "error": "Droits administrateur requis" }),
                    &[],
                );
            }
            let body = match parse_json_bytes(&body_bytes) {
                Ok(v) => v,
                Err(resp) => return resp,
            };
            let actor = body.get("actor").and_then(Value::as_str).unwrap_or("admin");
            let ev_type = body.get("type").and_then(Value::as_str).unwrap_or("info");
            let message = body.get("message").and_then(Value::as_str).unwrap_or("");
            if !state.store.append_event(ev_type, message, actor) {
                return json_response(
                    StatusCode::BAD_REQUEST,
                    &json!({ "ok": false, "error": "Message d’événement requis" }),
                    &[],
                );
            }
            json_response(
                StatusCode::OK,
                &json!({ "ok": true, "backend": "rust", "persistence": persistence }),
                &[],
            )
        }
        _ => json_response(
            StatusCode::METHOD_NOT_ALLOWED,
            &json!({ "ok": false, "error": "Méthode non autorisée" }),
            &[],
        ),
    }
}

/* ── /api/media ─────────────────────────────────────────────────────────── */

async fn handle_media(method: Method, headers: HeaderMap, query: Query<HashMap<String, String>>, state: State<Arc<BackendState>>, body_bytes: Bytes) -> Response {
    offload(move || media_request(method, headers, query, state, body_bytes)).await
}

fn media_request(
    method: Method,
    headers: HeaderMap,
    Query(query): Query<HashMap<String, String>>,
    State(state): State<Arc<BackendState>>,
    body_bytes: Bytes,
) -> Response {
    let persistence = state.store.persistence_mode();
    match method {
        Method::GET => {
            let id = query.get("id").map(|s| s.trim()).unwrap_or("");
            if !id.is_empty() {
                if !MediaStore::is_safe_media_id(id) {
                    return json_response(
                        StatusCode::BAD_REQUEST,
                        &json!({ "ok": false, "error": "Identifiant média invalide" }),
                        &[],
                    );
                }
                let Some(entry) = state.media.read_binary(id) else {
                    return json_response(
                        StatusCode::NOT_FOUND,
                        &json!({ "ok": false, "error": "Image introuvable" }),
                        &[],
                    );
                };
                return Response::builder()
                    .status(StatusCode::OK)
                    .header(header::CONTENT_TYPE, entry.mime)
                    .header("X-Content-Type-Options", "nosniff")
                    .header(header::CACHE_CONTROL, "public, max-age=31536000, immutable")
                    .body(Body::from(entry.bytes))
                    .unwrap();
            }

            if !state.is_admin_authenticated(&headers) {
                return json_response(
                    StatusCode::UNAUTHORIZED,
                    &json!({ "ok": false, "error": "Authentification administrateur requise" }),
                    &[],
                );
            }
            let files = state.media.list_all();
            json_response(
                StatusCode::OK,
                &json!({
                    "ok": true,
                    "backend": "rust",
                    "persistence": persistence,
                    "files": files,
                }),
                &[],
            )
        }
        Method::POST => {
            if !state.is_admin_authenticated(&headers) {
                return json_response(
                    StatusCode::FORBIDDEN,
                    &json!({ "ok": false, "error": "Droits administrateur requis" }),
                    &[],
                );
            }
            let body = match parse_json_bytes(&body_bytes) {
                Ok(v) => v,
                Err(resp) => return resp,
            };
            match state.media.upload(&body) {
                Ok((payload, event_msg)) => {
                    state.store.append_event("media-upload", &event_msg, "admin");
                    json_response(StatusCode::OK, &payload, &[])
                }
                Err((code, msg)) => json_response(
                    StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST),
                    &json!({ "ok": false, "error": msg }),
                    &[],
                ),
            }
        }
        Method::DELETE => {
            if !state.is_admin_authenticated(&headers) {
                return json_response(
                    StatusCode::FORBIDDEN,
                    &json!({ "ok": false, "error": "Droits administrateur requis" }),
                    &[],
                );
            }
            let id = query.get("id").map(|s| s.trim()).unwrap_or("");
            match state.media.delete(id) {
                Ok(()) => json_response(StatusCode::OK, &json!({ "ok": true, "id": id }), &[]),
                Err((code, msg)) => json_response(
                    StatusCode::from_u16(code).unwrap_or(StatusCode::BAD_REQUEST),
                    &json!({ "ok": false, "error": msg }),
                    &[],
                ),
            }
        }
        _ => json_response(
            StatusCode::METHOD_NOT_ALLOWED,
            &json!({ "ok": false, "error": "Méthode non autorisée" }),
            &[],
        ),
    }
}

/* ── Fallback : routes API inconnues (404 JSON) ou fichiers statiques ──── */

async fn handle_fallback(State(state): State<Arc<BackendState>>, req: Request) -> Response {
    if req.uri().path().starts_with("/api/") {
        return json_response(
            StatusCode::NOT_FOUND,
            &json!({ "ok": false, "error": "Endpoint API introuvable" }),
            &[],
        );
    }
    let (req, _) = req.into_parts();
    offload(move || {
        serve_static_request(&state.files, &req.method, req.uri.path(), req.uri.query(), &req.headers, &state.root_dir)
    })
    .await
}

pub fn resolve_project_root() -> PathBuf {
    if let Ok(env_root) = std::env::var("MATHIX_ROOT") {
        let p = PathBuf::from(env_root);
        if p.is_dir() {
            return p;
        }
    }
    let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
    if let Some(root) = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .and_then(|p| p.parent())
        && root.join("index.html").is_file()
    {
        return root.to_path_buf();
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http_static::resolve_static_path;

    fn test_state() -> Arc<BackendState> {
        let root = resolve_project_root();
        Arc::new(BackendState::new(root, None))
    }

    #[test]
    fn only_frontend_wasm_is_public() {
        let root = resolve_project_root();
        assert!(resolve_static_path("/engines/mathix_app.wasm", &root).is_some());
        assert!(resolve_static_path("/engines/mathix_admin.wasm", &root).is_some());
        assert!(resolve_static_path("/engines/json_engine.wasm", &root).is_none());
        assert!(resolve_static_path("/engines/math_engine.wasm", &root).is_none());
        assert!(resolve_static_path("/engines/rust/Cargo.toml", &root).is_none());
        assert!(resolve_static_path("/../package.json", &root).is_none());
        assert!(resolve_static_path("/api/_auth.js", &root).is_none());
        assert!(resolve_static_path("/server/server.mjs", &root).is_none());
        assert!(resolve_static_path("/index.html", &root).is_some());
        assert!(resolve_static_path("/admin/", &root).is_some());
        assert!(resolve_static_path("/public/data/manifest.json", &root).is_some());
    }

    #[test]
    fn engine_session_resolves_server_fetches_and_isolates_student_from_admin() {
        let state = test_state();
        let (sid, init_resp) = state.engine.dispatch(
            None,
            false,
            false,
            json!({
                "op": "init",
                "isAdmin": true, // Tentative malveillante sur canal student -> forcée à false
                "hash": "#/eleve/2eme-bac-sc-ex",
                "viewportWidth": 1280,
                "prefersDark": false,
                "storage": {
                    "mathplus:profile": "{\"classId\":\"2eme-bac-sc-ex\",\"loginSkipped\":true}"
                },
                "session": {}
            }),
        );
        assert_eq!(init_resp["ok"], true);
        assert!(init_resp["macros"].is_object());
        let effects = init_resp["effects"].as_array().unwrap();
        // Aucun effet fetch ne repart au navigateur : tout a été résolu en Rust côté backend !
        assert!(
            !effects.iter().any(|e| e["type"] == "fetch"),
            "all data/* fetches must be resolved on backend: {effects:?}"
        );
        let mounts: Vec<&Value> = effects.iter().filter(|e| e["type"] == "mount").collect();
        assert_eq!(mounts.len(), 1, "intermediate skeleton mounts must be coalesced");
        let html = mounts[0]["html"].as_str().unwrap_or("");
        assert!(html.contains("Mise à niveau"), "dashboard HTML must be rendered immediately");
        assert!(!html.contains("Pilotage de la plateforme"));

        // Tentative d'opération Admin sur une session Élève -> rejetée
        let (_, bad_admin) = state.engine.dispatch(
            Some(&sid),
            false,
            false,
            json!({ "op": "auth-result", "ok": true }),
        );
        assert_eq!(bad_admin["ok"], false);

        // Tentative de déverrouillage Admin sans jeton HMAC serveur valide -> bloquée
        let (adm_sid, _) = state.engine.dispatch(
            None,
            true,
            false,
            json!({ "op": "init", "isAdmin": true, "hash": "#/dashboard", "storage": {}, "session": {} }),
        );
        let (_, spoof_resp) = state.engine.dispatch(
            Some(&adm_sid),
            true,
            false, // Jeton Bearer absent/invalide !
            json!({ "op": "auth-result", "ok": true }),
        );
        let adm_html = spoof_resp["effects"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["type"] == "mount")
            .and_then(|e| e["html"].as_str())
            .unwrap_or("");
        assert!(
            !adm_html.contains("Studio éditorial"),
            "unverified admin token must never unlock admin shell"
        );
    }

    #[test]
    fn bidirectional_circuits_student_to_admin_and_studio_to_student() {
        let state = test_state();

        // 1. Inscription compte élève téléphone -> création compte + annuaire Admin + dossier CRDT
        let (norm_phone, student_id) = normalize_phone("06 12 34 56 78").unwrap();
        let (salt, hash) = hash_passcode("Secret123!", None);
        let acc = StudentAccount {
            student_id: student_id.clone(),
            phone: norm_phone.clone(),
            first_name: "Amina".into(),
            last_name: "Bennani".into(),
            class_id: "2eme-bac-sc-ex".into(),
            salt: salt.clone(),
            hash: hash.clone(),
            created_at: 1000,
            updated_at: 1000,
        };
        assert!(verify_scrypt("Secret123!", &salt, &hash));
        state.store.create_student_account(acc).unwrap();

        // 2. Circuit Élève -> Serveur -> Admin : progression multi-appareils fusionnée par CRDT Rust
        let verified = crate::auth::VerifiedStudent {
            uid: student_id.clone(),
            phone: norm_phone,
            first_name: "Amina".into(),
            last_name: "Bennani".into(),
            name: "Amina Bennani".into(),
            exp: now_ms() + 60_000,
        };
        state
            .store
            .merge_student_sync(
                &student_id,
                &json!({
                    "progress-quiz": {
                        "2eme-bac-sc-ex::mise-a-niveau": {
                            "answeredPct": 80,
                            "okIds": { "q1": ["a", "b"] },
                            "history": [{ "at": 100, "score": 4, "total": 5, "pct": 80 }]
                        }
                    }
                }),
                &[json!({ "type": "quiz", "message": "Quiz terminé (80 %)" })],
                Some(&verified),
                false,
            )
            .unwrap();
        state
            .store
            .merge_student_sync(
                &student_id,
                &json!({
                    "progress-quiz": {
                        "2eme-bac-sc-ex::mise-a-niveau": {
                            "answeredPct": 60,
                            "okIds": { "q1": ["c"] },
                            "history": [{ "at": 200, "score": 5, "total": 5, "pct": 100 }]
                        }
                    }
                }),
                &[],
                Some(&verified),
                false,
            )
            .unwrap();

        // Côté Admin : résumé, dossier détaillé et capteurs de classe voient la fusion CRDT exacte
        let admin_snap = state.store.get_admin_sync_snapshot(0);
        let summaries = admin_snap["studentsSummary"].as_array().unwrap();
        assert_eq!(summaries.len(), 1);
        assert_eq!(summaries[0]["quizAttempts"], 2);
        let sensors = state
            .store
            .get_admin_class_sensors("2eme-bac-sc-ex", "mise-a-niveau");
        assert_eq!(sensors.len(), 1);
        assert_eq!(sensors[0]["quizBest"], 100);
        let detail = state.store.get_admin_student_detail(&student_id);
        assert_eq!(detail["found"], true);
        assert_eq!(
            detail["record"]["progress-quiz"]["2eme-bac-sc-ex::mise-a-niveau"]["okIds"]["q1"],
            json!(["a", "b", "c"])
        );

        // 3. Circuit Admin Studio -> Serveur (validation Rust) -> Élève : publication & dérive
        let bad_ov = state.store.merge_admin_sync(
            &json!({
                "overrides": {
                    "data/test.json": { "json": "{not valid json", "publishedAt": 500 }
                }
            }),
            &[],
        );
        assert!(bad_ov.is_err(), "broken JSON override must be rejected by Rust backend");

        let good_doc = json!({
            "header": { "title": "Fiche publiée depuis Studio" },
            "sections": [{ "title": "S1", "blocks": [{ "type": "definition", "content": "Soit $x \\in \\mathbb{R}$." }] }]
        });
        let adm_res = state
            .store
            .merge_admin_sync(
                &json!({
                    "overrides": {
                        "data/2eme-bac-sc-ex/mise-a-niveau/revision/f1.json": {
                            "json": good_doc.to_string(),
                            "title": "Fiche publiée",
                            "publishedAt": 500
                        }
                    },
                    "config": {
                        "freeMode": true
                    }
                }),
                &[json!({ "type": "publish", "message": "Publication Studio f1.json" })],
            )
            .unwrap();
        assert!(adm_res["pubRev"].as_u64().unwrap() >= 2);

        // L'élève récupère immédiatement la publication validée par Rust et la configuration
        let st_pull = state
            .store
            .get_student_sync_snapshot(&student_id, 1, 0, Some(&verified));
        assert_eq!(st_pull["changed"], true);
        assert_eq!(st_pull["config"]["freeMode"], true);
        assert_eq!(
            st_pull["overrides"]["data/2eme-bac-sc-ex/mise-a-niveau/revision/f1.json"]["rustValidated"],
            true
        );

        // 4. Circuit Admin Utilisateurs -> Élève : changement de classe répercuté sur compte + profil
        state
            .store
            .admin_update_user(&student_id, &json!({ "classId": "2eme-bac-sc-math" }))
            .unwrap();
        let updated_detail = state.store.get_admin_student_detail(&student_id);
        assert_eq!(
            updated_detail["record"]["profile"]["classId"],
            "2eme-bac-sc-math"
        );
    }
}
