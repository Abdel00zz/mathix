//! Couche d'authentification et de sécurité cryptographique 100 % Rust (`mathix_backend::auth`).
//!
//! - Vérification à temps constant du code administrateur (SHA-256 ou hash scrypt `ADMIN_PASSCODE_HASH`).
//! - Jetons Bearer HMAC-SHA256 sans état (4 h pour la console ; élèves : `json_engine::account`),
//!   rotation automatique des anciennes clés dérivées publiques, révocation JTI avec purge.
//! - Comptes élèves téléphone (`st-p-<sha256_16>` du numéro international, hachage `scrypt`
//!   N=16384, r=8, p=1, dklen=32 compatible octet par octet avec les comptes existants).
//! - Protection anti-force-brute (fenêtre glissante 5 min, verrouillage 15 min) : par adresse pour
//!   la console, par numéro pour les élèves, car une salle partage souvent la même adresse.

use std::collections::HashMap;
use std::sync::RwLock;
use std::time::{SystemTime, UNIX_EPOCH};

use axum::http::HeaderMap;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use hmac::{Hmac, Mac};
use scrypt::Params as ScryptParams;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use json_engine::account::{LOOKUPS_PER_ADDRESS, SESSION_TTL_MS, TRIES_PER_ADDRESS, TRIES_PER_PHONE};
use json_engine::exercise::{is_forbidden_key, sanitize_str};

type HmacSha256 = Hmac<Sha256>;

const EXCLUSIVE_ADMIN_SHA256_HEX: &str =
    "7e071fd9b023ed8f18458a73613a0834f6220bd5cc50357ba3493c6040a9ea8c";
pub const ADMIN_TOKEN_TTL_MS: u64 = 4 * 60 * 60 * 1000;
pub const STUDENT_COOKIE_NAME: &str = "mathix_student_session";

const RATE_WINDOW_MS: u64 = 5 * 60 * 1000;
const RATE_LOCKOUT_MS: u64 = 15 * 60 * 1000;
const RATE_MAX_ATTEMPTS: usize = 6;

#[inline]
pub fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

pub fn random_hex(num_bytes: usize) -> String {
    let mut buf = vec![0u8; num_bytes];
    let _ = getrandom::getrandom(&mut buf);
    hex::encode(buf)
}

pub fn is_anonymous_device_id(id: &str) -> bool {
    let Some(rest) = id.strip_prefix("st-") else {
        return false;
    };
    rest.len() == 16 && rest.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

pub fn is_valid_student_id(id: &str) -> bool {
    let len = id.len();
    (3..=48).contains(&len)
        && !is_forbidden_key(id)
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
}

pub fn is_valid_admin_lookup_id(id: &str) -> bool {
    let s = id.trim();
    let len = s.len();
    (2..=128).contains(&len)
        && !is_forbidden_key(s)
        && s.bytes().all(|b| {
            b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b':' | b'@' | b'-')
        })
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct StudentAccount {
    #[serde(rename = "studentId")]
    pub student_id: String,
    pub phone: String,
    #[serde(rename = "firstName")]
    pub first_name: String,
    #[serde(rename = "lastName")]
    pub last_name: String,
    #[serde(rename = "classId", default)]
    pub class_id: String,
    pub salt: String,
    pub hash: String,
    #[serde(rename = "createdAt", default)]
    pub created_at: u64,
    #[serde(rename = "updatedAt", default)]
    pub updated_at: u64,
    /// Dernier changement de mot de passe : ferme les sessions ouvertes avant.
    #[serde(rename = "passwordAt", default)]
    pub password_at: u64,
}

impl StudentAccount {
    pub fn public_json(&self) -> Value {
        VerifiedStudent {
            uid: self.student_id.clone(),
            phone: self.phone.clone(),
            first_name: self.first_name.clone(),
            last_name: self.last_name.clone(),
            name: String::new(),
            exp: 0,
        }
        .to_public_json()
    }
}

#[derive(Clone, Debug)]
pub struct VerifiedStudent {
    pub uid: String,
    pub phone: String,
    pub first_name: String,
    pub last_name: String,
    pub name: String,
    pub exp: u64,
}

impl VerifiedStudent {
    pub fn to_public_json(&self) -> Value {
        let fn_clean = sanitize_str(&self.first_name, 60);
        let ln_clean = sanitize_str(&self.last_name, 60);
        let disp = {
            let s = sanitize_str(
                if self.name.trim().is_empty() {
                    format!("{fn_clean} {ln_clean}")
                } else {
                    self.name.clone()
                }
                .as_str(),
                120,
            );
            if s.is_empty() {
                if self.phone.is_empty() {
                    "Élève".to_string()
                } else {
                    self.phone.clone()
                }
            } else {
                s
            }
        };
        json!({
            "uid": self.uid,
            "phone": sanitize_str(&self.phone, 40),
            "email": "",
            "provider": "phone",
            "firstName": fn_clean,
            "lastName": ln_clean,
            "displayName": disp,
            "photoURL": "",
        })
    }
}

#[derive(Clone, Debug, Default)]
struct RateEntry {
    failures: Vec<u64>,
    locked_until: u64,
}

pub struct AuthGuard {
    rate_state: RwLock<HashMap<String, RateEntry>>,
    revoked_jtis: RwLock<HashMap<String, u64>>,
}

impl Default for AuthGuard {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthGuard {
    pub fn new() -> Self {
        Self {
            rate_state: RwLock::new(HashMap::new()),
            revoked_jtis: RwLock::new(HashMap::new()),
        }
    }

    pub fn client_ip(headers: &HeaderMap) -> String {
        if let Some(fwd) = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok()) {
            let first = fwd.split(',').next().unwrap_or("").trim();
            if !first.is_empty() {
                return first.to_string();
            }
        }
        "local".to_string()
    }

    /// Secondes d'attente si ce compteur est bloqué.
    fn locked(&self, bucket: &str) -> Option<u64> {
        let now = now_ms();
        let mut map = self.rate_state.write().unwrap();
        map.retain(|_, e| {
            if e.locked_until <= now {
                if e.locked_until > 0 {
                    e.failures.clear();
                    e.locked_until = 0;
                }
                e.failures.retain(|&t| now.saturating_sub(t) < RATE_WINDOW_MS);
            }
            e.locked_until > 0 || !e.failures.is_empty()
        });
        let until = map.get(bucket)?.locked_until;
        (until > now).then(|| (until - now).div_ceil(1000).max(1))
    }

    fn fail(&self, bucket: String, max: usize) -> (usize, Option<u64>) {
        let now = now_ms();
        let mut map = self.rate_state.write().unwrap();
        let entry = map.entry(bucket).or_default();
        entry.failures.push(now);
        let left = max.saturating_sub(entry.failures.len());
        if left == 0 {
            entry.locked_until = now + RATE_LOCKOUT_MS;
        }
        (left, (left == 0).then_some(RATE_LOCKOUT_MS / 1000))
    }

    fn console(headers: &HeaderMap) -> String {
        format!("console:{}", Self::client_ip(headers))
    }

    pub fn check_rate_limit(&self, headers: &HeaderMap) -> Result<(), u64> {
        self.locked(&Self::console(headers)).map_or(Ok(()), Err)
    }

    pub fn record_failure(&self, headers: &HeaderMap) -> (usize, Option<u64>) {
        self.fail(Self::console(headers), RATE_MAX_ATTEMPTS)
    }

    pub fn clear_failures(&self, headers: &HeaderMap) {
        self.rate_state.write().unwrap().remove(&Self::console(headers));
    }

    /// Élèves : le numéro d'abord, puis un plafond large pour l'adresse de la salle.
    pub fn check_student(&self, headers: &HeaderMap, phone: &str) -> Result<(), u64> {
        self.locked(&format!("eleve:{phone}"))
            .or_else(|| self.locked(&format!("salle:{}", Self::client_ip(headers))))
            .map_or(Ok(()), Err)
    }

    pub fn fail_student(&self, headers: &HeaderMap, phone: &str) -> (usize, Option<u64>) {
        let (left, retry) = self.fail(format!("eleve:{phone}"), TRIES_PER_PHONE);
        let (_, room) = self.fail(format!("salle:{}", Self::client_ip(headers)), TRIES_PER_ADDRESS);
        (left, retry.or(room))
    }

    /// Compte une recherche de numéro ; secondes d'attente si l'adresse en a trop fait.
    pub fn count_lookup(&self, headers: &HeaderMap) -> Result<(), u64> {
        let bucket = format!("recherche:{}", Self::client_ip(headers));
        if let Some(retry) = self.locked(&bucket) {
            return Err(retry);
        }
        self.fail(bucket, LOOKUPS_PER_ADDRESS + 1).1.map_or(Ok(()), Err)
    }

    pub fn clear_student(&self, phone: &str) {
        self.rate_state.write().unwrap().remove(&format!("eleve:{phone}"));
    }

    pub fn revoke_jti(&self, jti: &str, exp: u64) {
        let now = now_ms();
        let mut map = self.revoked_jtis.write().unwrap();
        map.retain(|_, &mut e| e > now);
        if exp > now && !jti.is_empty() {
            map.insert(jti.to_string(), exp);
        }
    }

    pub fn is_jti_revoked(&self, jti: &str) -> bool {
        let now = now_ms();
        let mut map = self.revoked_jtis.write().unwrap();
        map.retain(|_, &mut e| e > now);
        map.contains_key(jti)
    }
}

pub fn legacy_derived_secret() -> String {
    let admin_bytes = hex::decode(EXCLUSIVE_ADMIN_SHA256_HEX).unwrap_or_default();
    let mut mac = HmacSha256::new_from_slice(b"mathix-signing-key-v3").expect("HMAC key");
    mac.update(&admin_bytes);
    hex::encode(mac.finalize().into_bytes())
}

pub fn hash_passcode(passcode: &str, salt_hex: Option<&str>) -> (String, String) {
    let salt = salt_hex
        .filter(|s| !s.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| random_hex(16));
    let params = ScryptParams::new(14, 8, 1, 32).expect("valid scrypt params");
    let mut out = [0u8; 32];
    scrypt::scrypt(passcode.as_bytes(), salt.as_bytes(), &params, &mut out)
        .expect("scrypt derive");
    (salt, hex::encode(out))
}

pub fn verify_scrypt(passcode: &str, salt: &str, expected_hex: &str) -> bool {
    if salt.is_empty() || expected_hex.is_empty() {
        return false;
    }
    let Ok(expected) = hex::decode(expected_hex) else {
        return false;
    };
    if expected.len() != 32 {
        return false;
    }
    let Ok(params) = ScryptParams::new(14, 8, 1, 32) else {
        return false;
    };
    let mut derived = [0u8; 32];
    if scrypt::scrypt(passcode.as_bytes(), salt.as_bytes(), &params, &mut derived).is_err() {
        return false;
    }
    derived.ct_eq(&expected).into()
}

pub fn verify_admin_passcode_raw(passcode: &str) -> bool {
    let clean = passcode.trim();
    if clean.is_empty() {
        return false;
    }
    if let Ok(env_hash) = std::env::var("ADMIN_PASSCODE_HASH") {
        let trimmed = env_hash.trim();
        if let Some((salt, hash)) = trimmed.split_once(':') {
            return verify_scrypt(clean, salt, hash);
        }
        if trimmed.len() == 64
            && let Ok(expected) = hex::decode(trimmed)
        {
            let cand = Sha256::digest(clean.as_bytes());
            return cand.as_slice().ct_eq(&expected).into();
        }
        // Variable définie mais illisible : refus, jamais de repli sur l'empreinte publique.
        if !trimmed.is_empty() {
            eprintln!("[auth] ADMIN_PASSCODE_HASH illisible : attendu « sel:hash » (scrypt) ou SHA-256 hexadécimal.");
            return false;
        }
    }
    let Ok(expected) = hex::decode(EXCLUSIVE_ADMIN_SHA256_HEX) else {
        return false;
    };
    let candidate = Sha256::digest(clean.as_bytes());
    candidate.as_slice().ct_eq(&expected).into()
}

pub fn student_id_of_phone(e164: &str) -> String {
    format!("st-p-{}", &hex::encode(Sha256::digest(e164.as_bytes()))[..16])
}

fn sign_hmac(secret: &str, payload_b64: &str) -> String {
    let mut mac = HmacSha256::new_from_slice(secret.as_bytes()).expect("HMAC secret");
    mac.update(payload_b64.as_bytes());
    URL_SAFE_NO_PAD.encode(mac.finalize().into_bytes())
}

pub fn issue_admin_token(secret: &str) -> (String, u64) {
    let iat = now_ms();
    let exp = iat + ADMIN_TOKEN_TTL_MS;
    let jti = random_hex(16);
    let payload = json!({
        "role": "admin",
        "iat": iat,
        "exp": exp,
        "jti": jti,
    });
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload.to_string().as_bytes());
    let sig = sign_hmac(secret, &payload_b64);
    (format!("{payload_b64}.{sig}"), exp)
}

pub fn issue_student_token(secret: &str, account: &StudentAccount) -> (String, u64) {
    let iat = now_ms();
    let exp = iat + SESSION_TTL_MS;
    let jti = random_hex(16);
    let display_name = format!("{} {}", account.first_name, account.last_name)
        .trim()
        .to_string();
    let payload = json!({
        "role": "student",
        "sub": account.student_id,
        "provider": "phone",
        "phone": account.phone,
        "firstName": account.first_name,
        "lastName": account.last_name,
        "name": display_name,
        "iat": iat,
        "exp": exp,
        "jti": jti,
    });
    let payload_b64 = URL_SAFE_NO_PAD.encode(payload.to_string().as_bytes());
    let sig = sign_hmac(secret, &payload_b64);
    (format!("{payload_b64}.{sig}"), exp)
}

pub fn extract_bearer_token(headers: &HeaderMap) -> Option<String> {
    let raw = headers.get("authorization")?.to_str().ok()?.trim();
    let tok = raw.strip_prefix("Bearer ")?.trim();
    if (16..=1024).contains(&tok.len())
        && tok
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
    {
        Some(tok.to_string())
    } else {
        None
    }
}

fn extract_cookie_token(headers: &HeaderMap, cookie_name: &str) -> Option<String> {
    let raw = headers.get("cookie")?.to_str().ok()?;
    for part in raw.split(';') {
        let Some((k, v)) = part.split_once('=') else {
            continue;
        };
        if k.trim() == cookie_name {
            let tok = v.trim().replace("%2E", ".");
            if (16..=1024).contains(&tok.len())
                && tok
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-'))
            {
                return Some(tok);
            }
        }
    }
    None
}

fn verify_signed_jwt(token: &str, secret: &str, guard: &AuthGuard) -> Option<Value> {
    let (payload_b64, sig_b64) = token.split_once('.')?;
    if sig_b64.contains('.') {
        return None;
    }
    let expected_sig = sign_hmac(secret, payload_b64);
    if sig_b64.len() != expected_sig.len()
        || !bool::from(sig_b64.as_bytes().ct_eq(expected_sig.as_bytes()))
    {
        return None;
    }
    let decoded = URL_SAFE_NO_PAD.decode(payload_b64).ok()?;
    let payload: Value = serde_json::from_slice(&decoded).ok()?;
    let exp = payload.get("exp").and_then(Value::as_u64)?;
    if now_ms() > exp {
        return None;
    }
    if let Some(jti) = payload.get("jti").and_then(Value::as_str)
        && guard.is_jti_revoked(jti)
    {
        return None;
    }
    Some(payload)
}

pub fn decode_admin_headers(
    headers: &HeaderMap,
    secret: &str,
    guard: &AuthGuard,
) -> Option<Value> {
    let tok = extract_bearer_token(headers)?;
    let payload = verify_signed_jwt(&tok, secret, guard)?;
    if payload.get("role").and_then(Value::as_str) == Some("admin") {
        Some(payload)
    } else {
        None
    }
}

pub fn decode_student_headers(
    headers: &HeaderMap,
    secret: &str,
    guard: &AuthGuard,
) -> Option<(Value, VerifiedStudent)> {
    let tok = extract_bearer_token(headers)
        .or_else(|| extract_cookie_token(headers, STUDENT_COOKIE_NAME))?;
    let payload = verify_signed_jwt(&tok, secret, guard)?;
    if payload.get("role").and_then(Value::as_str) != Some("student") {
        return None;
    }
    let sub = payload
        .get("sub")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())?
        .to_string();
    let phone = payload
        .get("phone")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let first_name = payload
        .get("firstName")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let last_name = payload
        .get("lastName")
        .and_then(Value::as_str)
        .unwrap_or("")
        .to_string();
    let name = payload
        .get("name")
        .and_then(Value::as_str)
        .map(str::to_string)
        .unwrap_or_else(|| format!("{first_name} {last_name}").trim().to_string());
    let exp = payload.get("exp").and_then(Value::as_u64).unwrap_or(0);
    Some((
        payload,
        VerifiedStudent {
            uid: sub,
            phone,
            first_name,
            last_name,
            name,
            exp,
        },
    ))
}

pub fn build_student_cookie_header(headers: &HeaderMap, token: &str, max_age_sec: u64) -> String {
    let is_https = headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|p| p.eq_ignore_ascii_case("https"));
    let mut parts = vec![
        format!("{STUDENT_COOKIE_NAME}={token}"),
        "Path=/api".to_string(),
        "HttpOnly".to_string(),
        "SameSite=Lax".to_string(),
        format!("Max-Age={max_age_sec}"),
    ];
    if is_https {
        parts.push("Secure".to_string());
    }
    parts.join("; ")
}
