//! Entrée des élèves : `lookup` (ce numéro a-t-il un compte ?), `login`, `register`.
//!
//! Mêmes réponses et mêmes codes que `api/auth.js`. Les règles viennent de
//! [`json_engine::account`]. Google se vérifie sur le serveur en ligne : ici, l'écran propose
//! d'entrer avec le numéro.

use axum::http::{HeaderMap, StatusCode};
use axum::response::Response;
use json_engine::account::{self, Phone, SessionStep, SESSION_TTL_MS};
use json_engine::exercise::sanitize_str;
use serde_json::{json, Value};

use crate::auth::{
    build_student_cookie_header, decode_student_headers, hash_passcode, issue_student_token, now_ms,
    student_id_of_phone, verify_scrypt, StudentAccount,
};
use crate::{json_response, BackendState};

/// Refus : état HTTP et code stable.
type Refusal = (StatusCode, &'static str);

/// Session au démarrage ; ouverte depuis plus d'un jour, elle est prolongée.
pub fn resume(state: &BackendState, headers: &HeaderMap, secret: &str) -> Response {
    let mut reply = json!({
        "ok": true, "backend": "rust", "persistence": state.store.persistence_mode(), "scope": "student",
        "authenticated": false, "expiresAt": null, "user": null,
    });
    let mut cookies = Vec::new();
    if let Some((payload, student)) = decode_student_headers(headers, secret, &state.auth_guard) {
        let iat = payload["iat"].as_u64().unwrap_or(0);
        let mut session = Some((student.exp, student.to_public_json()));
        if account::session_step(iat, student.exp, now_ms()) == SessionStep::Renew {
            // Compte supprimé, ou mot de passe changé depuis : la session s'arrête.
            session = state
                .store
                .get_student_account_by_id(&student.uid)
                .filter(|acc| acc.password_at <= iat)
                .map(|acc| {
                    let (token, exp) = issue_student_token(secret, &acc);
                    cookies.push(("Set-Cookie", build_student_cookie_header(headers, &token, SESSION_TTL_MS / 1000)));
                    (exp, acc.public_json())
                });
        }
        if let Some((exp, user)) = session {
            reply["authenticated"] = json!(true);
            reply["expiresAt"] = json!(exp);
            reply["user"] = user;
        }
    }
    json_response(StatusCode::OK, &reply, &cookies)
}

pub fn post(state: &BackendState, headers: &HeaderMap, secret: &str, body: &Value, action: &str) -> Response {
    let text = |key: &str| body[key].as_str().unwrap_or("");
    let arabic = text("lang") == "ar";
    let phone = account::parse_phone(text("phone"));
    let key = phone.as_ref().map_or("google", |p| p.e164.as_str()).to_string();
    let guard = &state.auth_guard;

    let fail = |(status, code): Refusal, retry: Option<u64>, left: Option<usize>| {
        let minutes = retry.map_or(0, |s| s.div_ceil(60));
        let mut reply = json!({
            "ok": false, "code": code, "minutes": minutes, "error": account::message(code, arabic, minutes),
        });
        if let Some(s) = retry {
            reply["retryAfterSec"] = json!(s);
        }
        if let Some(n) = left {
            reply["remainingAttempts"] = json!(n);
        }
        json_response(status, &reply, &[])
    };
    let locked = (StatusCode::TOO_MANY_REQUESTS, "locked");
    if let Err(retry) = guard.check_student(headers, &key) {
        return fail(locked, Some(retry), None);
    }
    if action == "google" {
        return fail((StatusCode::NOT_IMPLEMENTED, "google-failed"), None, None);
    }
    let Some(phone) = phone else {
        return fail((StatusCode::BAD_REQUEST, "phone-invalid"), None, None);
    };

    if action == "lookup" {
        if let Err(retry) = guard.count_lookup(headers) {
            return fail(locked, Some(retry), None);
        }
        let found = state.store.find_student_account(&phone);
        if found.is_none() && !phone.registrable {
            return fail((StatusCode::BAD_REQUEST, "phone-invalid"), None, None);
        }
        let exists = found.is_some();
        let known = found.map_or(phone.e164, |acc| acc.phone);
        return json_response(
            StatusCode::OK,
            &json!({ "ok": true, "scope": "student", "exists": exists, "phone": known }),
            &[],
        );
    }

    let outcome = if action == "register" {
        register(state, &phone, body)
    } else {
        sign_in(state, &phone, text("password")).map(|acc| (acc, false))
    };
    match outcome {
        Ok((acc, created)) => {
            guard.clear_student(&key);
            let user = acc.public_json();
            let name = user["displayName"].as_str().unwrap_or("");
            if created {
                state.store.append_event("student-register", &format!("Nouveau compte élève ({name})"), "eleve");
            } else {
                state.store.append_event("student-login", &format!("Connexion élève ({name})"), "eleve");
            }
            let (token, exp) = issue_student_token(secret, &acc);
            let cookie = build_student_cookie_header(headers, &token, SESSION_TTL_MS / 1000);
            json_response(
                StatusCode::OK,
                &json!({
                    "ok": true, "backend": "rust", "persistence": state.store.persistence_mode(), "scope": "student",
                    "created": created, "token": token, "expiresAt": exp, "user": user,
                }),
                &[("Set-Cookie", cookie)],
            )
        }
        Err(refusal @ (_, "password-wrong" | "exists")) => match guard.fail_student(headers, &key) {
            (_, Some(retry)) => fail(locked, Some(retry), None),
            (left, None) => fail(refusal, None, Some(left)),
        },
        Err(refusal) => fail(refusal, None, None),
    }
}

fn sign_in(state: &BackendState, phone: &Phone, password: &str) -> Result<StudentAccount, Refusal> {
    if password.is_empty() {
        return Err((StatusCode::BAD_REQUEST, "password-required"));
    }
    let acc = state.store.find_student_account(phone).ok_or((StatusCode::NOT_FOUND, "no-account"))?;
    if verify_scrypt(password, &acc.salt, &acc.hash) {
        Ok(acc)
    } else {
        Err((StatusCode::UNAUTHORIZED, "password-wrong"))
    }
}

/// Rend le compte et `true` s'il vient d'être créé.
fn register(state: &BackendState, phone: &Phone, body: &Value) -> Result<(StudentAccount, bool), Refusal> {
    let text = |key: &str| body[key].as_str().unwrap_or("");
    let password = text("password");
    if state.store.find_student_account(phone).is_none() {
        if !phone.registrable {
            return Err((StatusCode::BAD_REQUEST, "phone-invalid"));
        }
        let (first_name, last_name) = account::check_registration(text("firstName"), text("lastName"), password)
            .map_err(|code| (StatusCode::BAD_REQUEST, code))?;
        let (salt, hash) = hash_passcode(password, None);
        let now = now_ms();
        let record = StudentAccount {
            student_id: student_id_of_phone(&phone.e164),
            phone: phone.e164.clone(),
            first_name,
            last_name,
            class_id: sanitize_str(text("classId"), 60),
            salt,
            hash,
            created_at: now,
            updated_at: now,
            password_at: 0,
        };
        if let Ok(saved) = state.store.create_student_account(record) {
            return Ok((saved, true));
        }
    }
    // Demande répétée (réponse perdue, double appui) : le bon mot de passe ouvre le compte.
    sign_in(state, phone, password).map(|acc| (acc, false)).map_err(|_| (StatusCode::CONFLICT, "exists"))
}
