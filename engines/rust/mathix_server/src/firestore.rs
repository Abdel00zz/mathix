//! Client REST asynchrone natif Cloud Firestore v1 + authentification OAuth2 Service Account (RS256).
//!
//! Utilise `reqwest` (`rustls` + HTTP/2) et signature JWT RSA-SHA256 pur Rust (`rsa` + `sha2` + `base64`),
//! avec mise en cache asynchrone du jeton OAuth2 (55 min) pour minimiser la latence et les quotas Spark.

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine as _;
use reqwest::Client;
use rsa::pkcs1v15::SigningKey;
use rsa::pkcs8::DecodePrivateKey;
use rsa::signature::{SignatureEncoding, Signer};
use rsa::RsaPrivateKey;
use serde_json::{json, Map, Value};
use sha2::Sha256;
use std::env;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;

const OAUTH_TOKEN_URI: &str = "https://oauth2.googleapis.com/token";
const FIRESTORE_SCOPE: &str = "https://www.googleapis.com/auth/datastore";

#[derive(Clone, Debug)]
struct SaCredentials {
    project_id: String,
    client_email: String,
    private_key_pem: String,
}

#[derive(Default)]
struct TokenCache {
    token: String,
    expires_at_sec: u64,
}

pub struct FirestoreClient {
    http: Client,
    creds: Option<SaCredentials>,
    token_cache: RwLock<TokenCache>,
}

fn unix_now_sec() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn normalize_pem(raw: &str) -> String {
    let trimmed = raw.trim();
    let unquoted = if (trimmed.starts_with('"') && trimmed.ends_with('"') && trimmed.len() >= 2)
        || (trimmed.starts_with('\'') && trimmed.ends_with('\'') && trimmed.len() >= 2)
    {
        &trimmed[1..trimmed.len() - 1]
    } else {
        trimmed
    };
    unquoted.replace("\\n", "\n").trim().to_string()
}

impl FirestoreClient {
    pub fn from_env() -> Self {
        let _ = rustls::crypto::ring::default_provider().install_default();
        let project_id = env::var("FIREBASE_PROJECT_ID")
            .unwrap_or_else(|_| "mathix-5a799".to_string())
            .trim()
            .to_string();
        let client_email = env::var("FIREBASE_CLIENT_EMAIL")
            .unwrap_or_default()
            .trim()
            .to_string();
        let private_key_pem = normalize_pem(&env::var("FIREBASE_PRIVATE_KEY").unwrap_or_default());

        let creds = if !project_id.is_empty()
            && !client_email.is_empty()
            && private_key_pem.contains("BEGIN PRIVATE KEY")
        {
            Some(SaCredentials {
                project_id,
                client_email,
                private_key_pem,
            })
        } else {
            None
        };

        let http = Client::builder()
            .timeout(Duration::from_secs(12))
            .connect_timeout(Duration::from_secs(5))
            .pool_max_idle_per_host(8)
            .build()
            .unwrap_or_else(|_| Client::new());

        Self {
            http,
            creds,
            token_cache: RwLock::new(TokenCache::default()),
        }
    }

    pub fn is_configured(&self) -> bool {
        self.creds.is_some()
    }

    pub fn project_id(&self) -> Option<&str> {
        self.creds.as_ref().map(|c| c.project_id.as_str())
    }

    fn docs_base(&self) -> Option<String> {
        let pid = self.project_id()?;
        Some(format!(
            "https://firestore.googleapis.com/v1/projects/{pid}/databases/(default)/documents"
        ))
    }

    fn build_assertion(creds: &SaCredentials, now_sec: u64) -> Result<String, String> {
        let header = URL_SAFE_NO_PAD.encode(r#"{"alg":"RS256","typ":"JWT"}"#);
        let claims = json!({
            "iss": creds.client_email,
            "scope": FIRESTORE_SCOPE,
            "aud": OAUTH_TOKEN_URI,
            "iat": now_sec,
            "exp": now_sec + 3600,
        })
        .to_string();
        let payload = URL_SAFE_NO_PAD.encode(claims.as_bytes());
        let signing_input = format!("{header}.{payload}");

        let key = RsaPrivateKey::from_pkcs8_pem(&creds.private_key_pem)
            .map_err(|e| format!("clé PKCS#8 invalide : {e}"))?;
        let signing_key = SigningKey::<Sha256>::new(key);
        let sig = signing_key.sign(signing_input.as_bytes());
        let sig_b64 = URL_SAFE_NO_PAD.encode(sig.to_bytes());
        Ok(format!("{signing_input}.{sig_b64}"))
    }

    async fn access_token(&self) -> Result<String, String> {
        let Some(creds) = self.creds.as_ref() else {
            return Err("Firestore Service Account non configuré".into());
        };
        let now = unix_now_sec();
        {
            let guard = self.token_cache.read().await;
            if !guard.token.is_empty() && guard.expires_at_sec > now + 120 {
                return Ok(guard.token.clone());
            }
        }

        let assertion = Self::build_assertion(creds, now)?;
        let form = format!(
            "grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer&assertion={assertion}"
        );
        let resp = self
            .http
            .post(OAUTH_TOKEN_URI)
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form)
            .send()
            .await
            .map_err(|e| format!("OAuth2 réseau : {e}"))?;

        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(format!("OAuth2 HTTP {}: {}", status.as_u16(), body));
        }

        let parsed: Value =
            serde_json::from_str(&body).map_err(|_| "Réponse OAuth2 JSON invalide".to_string())?;
        let token = parsed
            .get("access_token")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| "access_token absent".to_string())?
            .to_string();
        let ttl = parsed
            .get("expires_in")
            .and_then(Value::as_u64)
            .unwrap_or(3600)
            .clamp(300, 3600);

        let mut guard = self.token_cache.write().await;
        guard.token = token.clone();
        guard.expires_at_sec = now + ttl.saturating_sub(300);
        Ok(token)
    }

    pub async fn get_doc(&self, doc_path: &str) -> Result<Option<Value>, String> {
        let Some(base) = self.docs_base() else {
            return Ok(None);
        };
        let tok = self.access_token().await?;
        let url = format!("{base}/{}", doc_path.trim_start_matches('/'));
        let resp = self
            .http
            .get(&url)
            .bearer_auth(&tok)
            .send()
            .await
            .map_err(|e| format!("Firestore GET : {e}"))?;

        if resp.status().as_u16() == 404 {
            return Ok(None);
        }
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            return Err(format!("Firestore GET HTTP {}", status.as_u16()));
        }
        let raw: Value = serde_json::from_str(&text).map_err(|_| "JSON Firestore invalide".to_string())?;
        Ok(Some(from_fs_fields(raw.get("fields"))))
    }

    pub async fn set_doc(&self, doc_path: &str, data: &Value) -> Result<(), String> {
        let Some(base) = self.docs_base() else {
            return Ok(());
        };
        let tok = self.access_token().await?;
        let url = format!("{base}/{}", doc_path.trim_start_matches('/'));
        let payload = json!({ "fields": to_fs_fields(data) }).to_string();
        let resp = self
            .http
            .patch(&url)
            .bearer_auth(&tok)
            .header("Content-Type", "application/json")
            .body(payload)
            .send()
            .await
            .map_err(|e| format!("Firestore PATCH : {e}"))?;
        let status = resp.status();
        if !status.is_success() {
            let txt = resp.text().await.unwrap_or_default();
            return Err(format!("Firestore PATCH HTTP {}: {txt}", status.as_u16()));
        }
        Ok(())
    }

    pub async fn delete_doc(&self, doc_path: &str) -> Result<bool, String> {
        let Some(base) = self.docs_base() else {
            return Ok(false);
        };
        let tok = self.access_token().await?;
        let url = format!("{base}/{}", doc_path.trim_start_matches('/'));
        let resp = self
            .http
            .delete(&url)
            .bearer_auth(&tok)
            .send()
            .await
            .map_err(|e| format!("Firestore DELETE : {e}"))?;
        if resp.status().as_u16() == 404 {
            return Ok(false);
        }
        if !resp.status().is_success() {
            return Err(format!("Firestore DELETE HTTP {}", resp.status().as_u16()));
        }
        Ok(true)
    }

    /// Liste les métadonnées des médias cloud en projetant les champs légers (exclut `dataUrl`).
    pub async fn list_media_meta(&self, limit_count: u64) -> Result<Vec<Value>, String> {
        let Some(base) = self.docs_base() else {
            return Ok(Vec::new());
        };
        let tok = self.access_token().await?;
        let url = format!("{base}:runQuery");
        let query = json!({
            "structuredQuery": {
                "from": [{ "collectionId": "media" }],
                "select": {
                    "fields": [
                        { "fieldPath": "id" },
                        { "fieldPath": "name" },
                        { "fieldPath": "folder" },
                        { "fieldPath": "mime" },
                        { "fieldPath": "bytes" },
                        { "fieldPath": "width" },
                        { "fieldPath": "height" },
                        { "fieldPath": "createdAt" }
                    ]
                },
                "limit": limit_count.clamp(1, 200)
            }
        })
        .to_string();

        let resp = self
            .http
            .post(&url)
            .bearer_auth(&tok)
            .header("Content-Type", "application/json")
            .body(query)
            .send()
            .await
            .map_err(|e| format!("Firestore runQuery : {e}"))?;
        if !resp.status().is_success() {
            return Err(format!("Firestore runQuery HTTP {}", resp.status().as_u16()));
        }
        let text = resp.text().await.unwrap_or_default();
        let rows: Value = serde_json::from_str(&text).unwrap_or_else(|_| json!([]));
        let mut out = Vec::new();
        if let Some(arr) = rows.as_array() {
            for row in arr {
                let Some(doc) = row.get("document") else {
                    continue;
                };
                let doc_name = doc.get("name").and_then(Value::as_str).unwrap_or("");
                let fallback_id = doc_name.rsplit('/').next().unwrap_or("").to_string();
                let mut obj = from_fs_fields(doc.get("fields"));
                if let Some(m) = obj.as_object_mut() {
                    if m.get("id").and_then(Value::as_str).unwrap_or("").is_empty() && !fallback_id.is_empty() {
                        m.insert("id".into(), json!(fallback_id));
                    }
                    let id = m.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                    if id.is_empty() {
                        continue;
                    }
                    m.insert("url".into(), json!(format!("/api/media?id={id}")));
                    m.insert("cloud".into(), json!(true));
                    if let Some(b) = m.get("bytes").cloned() {
                        m.entry("size".to_string()).or_insert(b);
                    }
                }
                out.push(obj);
            }
        }
        Ok(out)
    }

    pub async fn ping(&self) -> (bool, u64) {
        if !self.is_configured() {
            return (false, 0);
        }
        let started = Instant::now();
        let ok = self.get_doc("platform/public").await.is_ok();
        (ok, started.elapsed().as_millis() as u64)
    }
}

/* ── Codec bidirectionnel JSON ↔ Firestore Value v1 ──────────────────────── */

pub fn to_fs_fields(val: &Value) -> Value {
    let mut out = Map::new();
    if let Some(map) = val.as_object() {
        for (k, v) in map {
            out.insert(k.clone(), to_fs_value(v));
        }
    }
    Value::Object(out)
}

pub fn to_fs_value(val: &Value) -> Value {
    match val {
        Value::Null => json!({ "nullValue": Value::Null }),
        Value::Bool(b) => json!({ "booleanValue": *b }),
        Value::Number(n) => {
            if let Some(i) = n.as_i64() {
                json!({ "integerValue": i.to_string() })
            } else if let Some(u) = n.as_u64() {
                json!({ "integerValue": u.to_string() })
            } else {
                json!({ "doubleValue": n.as_f64().unwrap_or(0.0) })
            }
        }
        Value::String(s) => json!({ "stringValue": s.as_str() }),
        Value::Array(arr) => {
            let values: Vec<Value> = arr.iter().map(to_fs_value).collect();
            json!({ "arrayValue": { "values": values } })
        }
        Value::Object(map) => {
            let mut fields = Map::new();
            for (k, v) in map {
                fields.insert(k.clone(), to_fs_value(v));
            }
            json!({ "mapValue": { "fields": Value::Object(fields) } })
        }
    }
}

pub fn from_fs_fields(fields: Option<&Value>) -> Value {
    let mut out = Map::new();
    if let Some(map) = fields.and_then(Value::as_object) {
        for (k, v) in map {
            out.insert(k.clone(), from_fs_value(v));
        }
    }
    Value::Object(out)
}

pub fn from_fs_value(val: &Value) -> Value {
    let Some(map) = val.as_object() else {
        return Value::Null;
    };
    if map.contains_key("nullValue") {
        return Value::Null;
    }
    if let Some(b) = map.get("booleanValue").and_then(Value::as_bool) {
        return Value::Bool(b);
    }
    if let Some(s) = map.get("stringValue").and_then(Value::as_str) {
        return Value::String(s.to_string());
    }
    if let Some(i) = map.get("integerValue") {
        if let Some(s) = i.as_str() {
            if let Ok(n) = s.parse::<i64>() {
                return json!(n);
            }
        } else if let Some(n) = i.as_i64() {
            return json!(n);
        }
    }
    if let Some(d) = map.get("doubleValue").and_then(Value::as_f64) {
        return json!(d);
    }
    if let Some(ts) = map.get("timestampValue").and_then(Value::as_str) {
        return Value::String(ts.to_string());
    }
    if let Some(arr) = map.get("arrayValue").and_then(Value::as_object) {
        let items = arr
            .get("values")
            .and_then(Value::as_array)
            .map(|a| a.iter().map(from_fs_value).collect())
            .unwrap_or_default();
        return Value::Array(items);
    }
    if let Some(mv) = map.get("mapValue").and_then(Value::as_object) {
        return from_fs_fields(mv.get("fields"));
    }
    Value::Null
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrips_nested_json_through_firestore_wire_format() {
        let sample = json!({
            "id": "abc-courbe.png",
            "bytes": 1296,
            "cloud": true,
            "tags": ["ln", "courbe"],
            "meta": { "width": 240, "height": 140 }
        });
        let encoded = to_fs_fields(&sample);
        assert_eq!(encoded["id"]["stringValue"], "abc-courbe.png");
        assert_eq!(encoded["bytes"]["integerValue"], "1296");
        assert_eq!(encoded["cloud"]["booleanValue"], true);

        let decoded = from_fs_fields(Some(&encoded));
        assert_eq!(decoded["id"], "abc-courbe.png");
        assert_eq!(decoded["bytes"], 1296);
        assert_eq!(decoded["cloud"], true);
        assert_eq!(decoded["tags"][0], "ln");
        assert_eq!(decoded["meta"]["width"], 240);
    }

    #[test]
    fn normalizes_escaped_pem_newlines_and_quotes() {
        let raw = r#""-----BEGIN PRIVATE KEY-----\nABC\n-----END PRIVATE KEY-----\n""#;
        let clean = normalize_pem(raw);
        assert!(clean.starts_with("-----BEGIN PRIVATE KEY-----\nABC"));
        assert!(clean.ends_with("-----END PRIVATE KEY-----"));
    }
}
