//! Accusés de réception locaux. Les autorisations sont vérifiées avant chaque appel.
use std::collections::VecDeque;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use axum::http::StatusCode;
use axum::response::Response;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::json_response;

const WINDOW: Duration = Duration::from_secs(600);
const MAX_BYTES: usize = 16 * 1024 * 1024;

struct Receipt {
    at: Instant,
    owner: String,
    id: String,
    digest: [u8; 32],
    bytes: Vec<u8>,
}

#[derive(Default)]
pub struct ReplayLog {
    log: Mutex<VecDeque<Receipt>>,
    // Deux envois du même élève passent l'un après l'autre ; deux élèves ne s'attendent pas.
    owners: [Mutex<()>; 32],
}

impl ReplayLog {
    pub fn run(
        &self,
        owner: &str,
        body: &Value,
        apply: impl FnOnce() -> Result<Value, Response>,
    ) -> Response {
        let id = body.get("opId").and_then(Value::as_str).unwrap_or("").trim();
        let valid = id.strip_prefix("op_").is_some_and(|s| {
            (4..=40).contains(&s.len()) && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        });
        if !valid {
            return match apply() {
                Ok(v) => json_response(StatusCode::OK, &v, &[]),
                Err(err) => err,
            };
        }
        let digest: [u8; 32] = Sha256::digest(body.to_string()).into();
        let slot = owner.bytes().fold(0usize, |h, b| h.wrapping_mul(31).wrapping_add(b.into()));
        let _turn = self.owners[slot % self.owners.len()].lock().unwrap();
        let mut log = self.log.lock().unwrap();
        while log.front().is_some_and(|r| r.at.elapsed() >= WINDOW) {
            log.pop_front();
        }
        if let Some(old) = log.iter().find(|r| r.owner == owner && r.id == id) {
            if old.digest != digest {
                return json_response(StatusCode::CONFLICT, &json!({"ok":false,"error":"opId déjà utilisé pour un autre lot"}), &[]);
            }
            return super::json_bytes(StatusCode::OK, old.bytes.clone(), &[]);
        }
        drop(log);
        let mut value = match apply() {
            Ok(v) => v,
            Err(err) => return err,
        };
        value["opId"] = json!(id);
        let bytes = serde_json::to_vec(&value).unwrap();
        let mut log = self.log.lock().unwrap();
        let mut size = bytes.len() + log.iter().map(|r| r.bytes.len()).sum::<usize>();
        while log.len() >= 256 || size > MAX_BYTES {
            let Some(old) = log.pop_front() else { break };
            size -= old.bytes.len();
        }
        if bytes.len() <= MAX_BYTES {
            log.push_back(Receipt {
                at: Instant::now(), owner: owner.into(), id: id.into(), digest, bytes: bytes.clone(),
            });
        }
        super::json_bytes(StatusCode::OK, bytes, &[])
    }
}
