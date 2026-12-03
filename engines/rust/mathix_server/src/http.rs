//! Utilitaires HTTP pour le backend asynchrone Axum + confinement strict des chemins & défense CSRF.

use axum::http::{HeaderMap, Method, Uri};
use bytes::Bytes;
use std::collections::BTreeMap;
use std::path::{Component, Path, PathBuf};

#[allow(dead_code)]
pub const MAX_HEADER_BYTES: usize = 64 * 1024;
#[allow(dead_code)]
pub const MAX_BODY_BYTES: usize = 4 * 1024 * 1024;

pub struct HttpRequest {
    pub method: String,
    pub pathname: String,
    pub query: BTreeMap<String, String>,
    pub headers: BTreeMap<String, String>,
    pub body: Vec<u8>,
}

impl HttpRequest {
    pub fn from_axum(method: &Method, uri: &Uri, headers: &HeaderMap, body: Bytes) -> Self {
        let mut hmap = BTreeMap::new();
        for (k, v) in headers {
            if let Ok(s) = v.to_str() {
                hmap.insert(k.as_str().to_ascii_lowercase(), s.to_string());
            }
        }
        Self {
            method: method.as_str().to_ascii_uppercase(),
            pathname: percent_decode(uri.path()),
            query: parse_query(uri.query().unwrap_or("")),
            headers: hmap,
            body: body.to_vec(),
        }
    }
}

fn hex_val(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub fn percent_decode(raw: &str) -> String {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            if let (Some(h), Some(l)) = (hex_val(bytes[i + 1]), hex_val(bytes[i + 2])) {
                out.push((h << 4) | l);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

pub fn parse_query(raw: &str) -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    for pair in raw.split('&') {
        if pair.is_empty() {
            continue;
        }
        let (k, v) = pair.split_once('=').unwrap_or((pair, ""));
        let key = percent_decode(&k.replace('+', " "));
        let val = percent_decode(&v.replace('+', " "));
        if !key.is_empty() {
            map.insert(key, val);
        }
    }
    map
}

pub fn mime_for_path(path: &Path) -> &'static str {
    let ext = path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "html" => "text/html; charset=utf-8",
        "js" | "mjs" => "text/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "wasm" => "application/wasm",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "svg" => "image/svg+xml",
        "woff" => "font/woff",
        "woff2" => "font/woff2",
        "ttf" => "font/ttf",
        "ico" => "image/x-icon",
        "txt" => "text/plain; charset=utf-8",
        "webmanifest" => "application/manifest+json; charset=utf-8",
        "md" => "text/markdown; charset=utf-8",
        _ => "application/octet-stream",
    }
}

/// Résout un chemin relatif de façon strictement confinée dans `root_canon`.
/// Rejette tout segment `..`, octet nul, chemin absolu ou lien symbolique sortant.
pub fn safe_resolve_under(root_canon: &Path, pathname: &str) -> Result<PathBuf, &'static str> {
    if pathname.bytes().any(|b| b == 0) {
        return Err("octet nul interdit");
    }
    let trimmed = pathname.trim_start_matches('/');
    let rel = if trimmed.is_empty() { "index.html" } else { trimmed };

    let mut clean = PathBuf::new();
    for comp in Path::new(rel).components() {
        match comp {
            Component::Normal(part) => clean.push(part),
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err("traversée de chemin interdite");
            }
        }
    }

    let candidate = root_canon.join(clean);
    let canon = std::fs::canonicalize(&candidate).map_err(|_| "introuvable")?;
    if !canon.starts_with(root_canon) {
        return Err("chemin hors racine interdit");
    }
    Ok(canon)
}

/// Calcule un ETag faible déterministe à partir de la taille et de la date de modification.
pub fn compute_weak_etag(len: u64, mtime_secs: u64, mtime_nanos: u32) -> String {
    format!("W/\"{len:x}-{mtime_secs:x}-{mtime_nanos:x}\"")
}

/// Vérifie si l'en-tête `If-None-Match` correspond à l'ETag calculé.
pub fn etag_matches(if_none_match: &str, current_etag: &str) -> bool {
    fn norm(s: &str) -> &str {
        let t = s.trim();
        t.strip_prefix("W/").unwrap_or(t)
    }
    let cur = norm(current_etag);
    for candidate in if_none_match.split(',') {
        let trimmed = candidate.trim();
        if trimmed == "*" || norm(trimmed) == cur {
            return true;
        }
    }
    false
}

fn extract_origin_host(origin: &str) -> Option<&str> {
    let rest = origin
        .strip_prefix("https://")
        .or_else(|| origin.strip_prefix("http://"))?;
    let host = rest.split('/').next().unwrap_or("");
    if host.is_empty() {
        None
    } else {
        Some(host)
    }
}

fn is_loopback_host(host: &str) -> bool {
    let h = host.split(':').next().unwrap_or(host);
    matches!(h, "localhost" | "127.0.0.1" | "::1" | "[::1]")
}

/// Défense CSRF : si l'en-tête `Origin` est présent sur une mutation (`POST`/`PUT`/`PATCH`/`DELETE`),
/// son hôte doit correspondre à `X-Forwarded-Host` ou `Host` (avec tolérance loopback local).
pub fn is_same_origin_request(req: &HttpRequest) -> bool {
    let Some(origin) = req.headers.get("origin") else {
        return true;
    };
    let origin = origin.trim();
    if origin.is_empty() || origin == "null" {
        return false;
    }
    let Some(origin_host) = extract_origin_host(origin) else {
        return false;
    };
    let expected_host = req
        .headers
        .get("x-forwarded-host")
        .or_else(|| req.headers.get("host"))
        .map(|s| s.split(',').next().unwrap_or(s).trim())
        .unwrap_or("");
    if expected_host.is_empty() {
        return false;
    }
    if origin_host.eq_ignore_ascii_case(expected_host) {
        return true;
    }
    // Tolère localhost <-> 127.0.0.1 sur le même port en développement local
    if is_loopback_host(origin_host) && is_loopback_host(expected_host) {
        let o_port = origin_host.rsplit_once(':').map(|(_, p)| p);
        let e_port = expected_host.rsplit_once(':').map(|(_, p)| p);
        return o_port == e_port;
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_percent_encoding_and_blocks_traversal() {
        assert_eq!(percent_decode("/data/a%20b%2Fc.json"), "/data/a b/c.json");
        let root = std::env::temp_dir().canonicalize().unwrap();
        assert!(safe_resolve_under(&root, "/../etc/passwd").is_err());
        assert!(safe_resolve_under(&root, "/foo\0bar").is_err());
    }

    #[test]
    fn etag_matching_handles_weak_lists_and_wildcards() {
        let tag = compute_weak_etag(1024, 1_700_000_000, 123);
        assert!(etag_matches(&tag, &tag));
        assert!(etag_matches(&format!("\"other\", {}", tag), &tag));
        assert!(etag_matches("*", &tag));
        assert!(!etag_matches("\"mismatch\"", &tag));
    }

    #[test]
    fn validates_same_origin_for_mutations() {
        let mk = |origin: Option<&str>, host: &str| {
            let mut headers = BTreeMap::new();
            headers.insert("host".into(), host.into());
            if let Some(o) = origin {
                headers.insert("origin".into(), o.into());
            }
            HttpRequest {
                method: "POST".into(),
                pathname: "/api/sync".into(),
                query: BTreeMap::new(),
                headers,
                body: Vec::new(),
            }
        };
        assert!(is_same_origin_request(&mk(None, "mathix.example")));
        assert!(is_same_origin_request(&mk(Some("https://mathix.example"), "mathix.example")));
        assert!(is_same_origin_request(&mk(Some("http://127.0.0.1:3000"), "localhost:3000")));
        assert!(!is_same_origin_request(&mk(Some("https://evil.example"), "mathix.example")));
        assert!(!is_same_origin_request(&mk(Some("null"), "mathix.example")));
    }
}
