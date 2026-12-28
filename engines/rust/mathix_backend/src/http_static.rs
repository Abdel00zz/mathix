//! Serveur de fichiers statiques sécurisé en Rust (`mathix_backend::http_static`).
//!
//! Politique de sécurité :
//! - Seuls les deux WASM des interfaces sont servis depuis engines/.
//! - Protection anti-traversée (`..`, dotfiles, octets nuls) et blocage des dossiers internes
//!   (`engines`, `api`, `server`, `scripts`, `node_modules`, `doc`, `tests`, `.data`).
//! - Fichiers gardés en mémoire (64 Mo au plus) et revalidés par taille et date ; textes et WASM
//!   compressés une seule fois, à la première demande.
//! - Support ETag faible (`304 Not Modified`), `HEAD`, `Cache-Control`, `X-Robots-Tag` sur `/admin/`.

use std::collections::HashMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::{Arc, OnceLock, RwLock};
use std::time::{SystemTime, UNIX_EPOCH};

use axum::body::{Body, Bytes};
use axum::http::{header, HeaderMap, HeaderValue, Method, StatusCode};
use axum::response::Response;

const CACHE_MAX_BYTES: usize = 64 * 1024 * 1024;
const CACHE_MAX_FILE: u64 = 8 * 1024 * 1024;

const BLOCKED_TOP_DIRS: &[&str] = &[
    ".git",
    ".data",
    ".agents",
    ".claude",
    ".playwright-cli",
    "engines",
    "api",
    "server",
    "scripts",
    "node_modules",
    "doc",
    "tests",
    "dist",
];

const BLOCKED_ROOT_FILES: &[&str] = &[
    "package.json",
    "package-lock.json",
    "bun.lock",
    "skills-lock.json",
    "firestore.rules",
    "firestore.indexes.json",
    "firebase.json",
    "vercel.json",
    "README.md",
];

pub fn get_mime_type(file_path: &Path) -> &'static str {
    let ext = file_path
        .extension()
        .and_then(|e| e.to_str())
        .map(|s| s.to_ascii_lowercase())
        .unwrap_or_default();
    match ext.as_str() {
        "wasm" => "application/wasm",
        "html" | "htm" => "text/html; charset=utf-8",
        "js" | "mjs" => "application/javascript; charset=utf-8",
        "css" => "text/css; charset=utf-8",
        "json" => "application/json; charset=utf-8",
        "webmanifest" => "application/manifest+json; charset=utf-8",
        "svg" => "image/svg+xml",
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "webp" => "image/webp",
        "gif" => "image/gif",
        "ico" => "image/x-icon",
        "woff2" => "font/woff2",
        "woff" => "font/woff",
        "ttf" => "font/ttf",
        "otf" => "font/otf",
        "pdf" => "application/pdf",
        "txt" | "tikz" | "py" => "text/plain; charset=utf-8",
        "xml" => "application/xml; charset=utf-8",
        _ => "application/octet-stream",
    }
}

fn percent_decode(raw: &str) -> Option<String> {
    let bytes = raw.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' {
            if i + 2 >= bytes.len() {
                return None;
            }
            let hi = (bytes[i + 1] as char).to_digit(16)?;
            let lo = (bytes[i + 2] as char).to_digit(16)?;
            let b = ((hi << 4) | lo) as u8;
            if b == 0 {
                return None;
            }
            out.push(b);
            i += 3;
        } else {
            if bytes[i] == 0 {
                return None;
            }
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8(out).ok()
}

pub fn resolve_static_path(url_pathname: &str, root_dir: &Path) -> Option<PathBuf> {
    let decoded = percent_decode(url_pathname)?;
    let clean = decoded.replace('\\', "/");
    let trimmed = clean.trim_start_matches('/');

    if matches!(trimmed, "engines/mathix_app.wasm" | "engines/mathix_admin.wasm") {
        let wasm = root_dir.join(trimmed);
        return wasm.is_file().then_some(wasm);
    }
    let lower_trimmed = trimmed.to_ascii_lowercase();
    if lower_trimmed.ends_with(".wasm") || lower_trimmed.ends_with(".rs") {
        return None;
    }

    let segments: Vec<&str> = trimmed.split('/').filter(|s| !s.is_empty()).collect();
    if segments
        .iter()
        .any(|seg| *seg == "." || *seg == ".." || seg.starts_with('.'))
    {
        return None;
    }

    // Résolution dédiée `/vendor/katex/*` depuis `vendor/katex` en priorité
    if let Some(sub) = trimmed.strip_prefix("vendor/katex/") {
        if sub.is_empty() {
            return None;
        }
        let local_vendor = root_dir.join("vendor").join("katex");
        let cand_local = local_vendor.join(sub);
        if cand_local.starts_with(&local_vendor) && cand_local.is_file() {
            return Some(cand_local);
        }
        let katex_dist = root_dir.join("node_modules").join("katex").join("dist");
        let cand_pkg = katex_dist.join(sub);
        if cand_pkg.starts_with(&katex_dist) && cand_pkg.is_file() {
            return Some(cand_pkg);
        }
        return None;
    }

    if let Some(&first) = segments.first()
        && BLOCKED_TOP_DIRS.contains(&first)
    {
        return None;
    }
    if segments.len() == 1 && BLOCKED_ROOT_FILES.contains(&segments[0]) {
        return None;
    }

    let rel_path = if trimmed.is_empty() {
        "index.html"
    } else if trimmed == "admin" || trimmed == "admin/" {
        "admin/index.html"
    } else if trimmed == "favicon.ico" {
        "public/favicon.ico"
    } else {
        trimmed
    };

    let direct = root_dir.join(rel_path);
    if !direct.starts_with(root_dir) {
        return None;
    }
    if direct.is_file() {
        return Some(direct);
    }
    if direct.is_dir() {
        let idx = direct.join("index.html");
        if idx.is_file() {
            return Some(idx);
        }
    }

    // Fallback `/data/...` -> `/public/data/...` et `/fiches/...` -> `/public/fiches/...`
    if rel_path.starts_with("data/") || rel_path.starts_with("fiches") {
        let pub_target = root_dir.join("public").join(rel_path);
        if rel_path.starts_with("fiches/") && !pub_target.exists() && pub_target.extension().is_none() {
            let html = pub_target.with_extension("html");
            if html.is_file() {
                return Some(html);
            }
        }
        if pub_target.starts_with(root_dir.join("public")) {
            if pub_target.is_file() {
                return Some(pub_target);
            }
            if pub_target.is_dir() {
                let idx = pub_target.join("index.html");
                if idx.is_file() {
                    return Some(idx);
                }
            }
        }
    }

    None
}

struct CachedFile {
    size: u64,
    mtime: Option<SystemTime>,
    raw: Bytes,
    gzip: OnceLock<Option<Bytes>>,
}

impl CachedFile {
    /// Version compressée, calculée une fois ; `None` si elle ne fait rien gagner.
    fn gzip(&self) -> Option<Bytes> {
        self.gzip
            .get_or_init(|| {
                let mut enc = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::new(6));
                enc.write_all(&self.raw).ok()?;
                let out = enc.finish().ok()?;
                (out.len() < self.raw.len() * 9 / 10).then(|| out.into())
            })
            .clone()
    }
}

struct Redirects {
    mtime: Option<SystemTime>,
    rules: HashMap<String, (String, bool)>,
}

#[derive(Default)]
pub struct StaticFiles {
    files: RwLock<HashMap<PathBuf, Arc<CachedFile>>>,
    redirects: RwLock<Option<Redirects>>,
}

impl StaticFiles {
    fn load(&self, path: &Path, meta: &fs::Metadata) -> std::io::Result<Arc<CachedFile>> {
        let (size, mtime) = (meta.len(), meta.modified().ok());
        if let Some(hit) = self.files.read().unwrap().get(path)
            && hit.size == size
            && hit.mtime == mtime
        {
            return Ok(hit.clone());
        }
        let file = Arc::new(CachedFile { size, mtime, raw: fs::read(path)?.into(), gzip: OnceLock::new() });
        if size <= CACHE_MAX_FILE {
            let mut files = self.files.write().unwrap();
            let used: usize = files.values().map(|f| f.raw.len()).sum();
            if used + file.raw.len() > CACHE_MAX_BYTES {
                files.clear();
            }
            files.insert(path.to_path_buf(), file.clone());
        }
        Ok(file)
    }

    /// Ancienne adresse de fiche → nouvelle, d'après vercel.json (relu seulement s'il change).
    fn redirect(&self, root_dir: &Path, slug: &str) -> Option<(String, bool)> {
        let path = root_dir.join("vercel.json");
        let mtime = fs::metadata(&path).ok()?.modified().ok();
        if let Some(r) = self.redirects.read().unwrap().as_ref()
            && r.mtime == mtime
        {
            return r.rules.get(slug).cloned();
        }
        let config: serde_json::Value = serde_json::from_slice(&fs::read(&path).ok()?).ok()?;
        let mut rules = HashMap::new();
        for r in config["redirects"].as_array().into_iter().flatten() {
            if let (Some(from), Some(to)) = (
                r["source"].as_str().and_then(|s| s.strip_suffix(r"(\.html)?")),
                r["destination"].as_str(),
            ) {
                rules.entry(from.to_string()).or_insert((to.to_string(), r["permanent"] == true));
            }
        }
        let hit = rules.get(slug).cloned();
        *self.redirects.write().unwrap() = Some(Redirects { mtime, rules });
        hit
    }
}

fn accepts_gzip(headers: &HeaderMap) -> bool {
    headers
        .get(header::ACCEPT_ENCODING)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.split(',').any(|part| {
                let mut it = part.split(';').map(str::trim);
                it.next() == Some("gzip") && !it.any(|q| q.strip_prefix("q=").is_some_and(|q| q.parse() == Ok(0.0)))
            })
        })
}

fn is_compressible(mime: &str) -> bool {
    mime.starts_with("text/") || ["json", "javascript", "wasm", "svg", "xml", "font/ttf", "font/otf"].iter().any(|k| mime.contains(k))
}

pub fn serve_static_request(
    files: &StaticFiles,
    method: &Method,
    pathname: &str,
    query: Option<&str>,
    req_headers: &HeaderMap,
    root_dir: &Path,
) -> Response {
    if pathname == "/admin" {
        let loc = match query.filter(|q| !q.is_empty()) {
            Some(q) => format!("/admin/?{q}"),
            None => "/admin/".to_string(),
        };
        return Response::builder()
            .status(StatusCode::MOVED_PERMANENTLY)
            .header(header::LOCATION, loc)
            .header("X-Robots-Tag", "noindex, nofollow")
            .body(Body::empty())
            .unwrap();
    }

    if *method != Method::GET && *method != Method::HEAD {
        return Response::builder()
            .status(StatusCode::METHOD_NOT_ALLOWED)
            .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
            .body(Body::from("Method Not Allowed"))
            .unwrap();
    }

    if pathname.starts_with("/fiches/") {
        let slug = pathname.strip_suffix(".html").unwrap_or(pathname);
        if let Some((location, permanent)) = files.redirect(root_dir, slug) {
            let status = if permanent { StatusCode::PERMANENT_REDIRECT } else { StatusCode::TEMPORARY_REDIRECT };
            return Response::builder().status(status).header(header::LOCATION, location)
                .body(Body::empty()).unwrap();
        }
    }

    let Some(file_path) = resolve_static_path(pathname, root_dir) else {
        let wants_html = req_headers
            .get(header::ACCEPT)
            .and_then(|v| v.to_str().ok())
            .is_some_and(|a| a.contains("text/html"));
        let not_found_html = root_dir.join("404.html");
        if wants_html
            && not_found_html.is_file()
            && let Ok(bytes) = fs::read(&not_found_html)
        {
            let body = if *method == Method::HEAD {
                Body::empty()
            } else {
                Body::from(bytes)
            };
            return Response::builder()
                .status(StatusCode::NOT_FOUND)
                .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
                .header("X-Content-Type-Options", "nosniff")
                .body(body)
                .unwrap();
        }
        return Response::builder()
            .status(StatusCode::NOT_FOUND)
            .header(header::CONTENT_TYPE, "text/plain; charset=utf-8")
            .header("X-Content-Type-Options", "nosniff")
            .body(Body::from("Not Found"))
            .unwrap();
    };

    let Ok(meta) = fs::metadata(&file_path) else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::from("Internal Server Error"))
            .unwrap();
    };
    let size = meta.len();
    let mtime_ms = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0);
    let etag = format!("W/\"{:x}-{:x}\"", size, mtime_ms);

    let cache_control = if pathname == "/sw.js"
        || pathname == "/"
        || pathname == "/admin/"
        || pathname.ends_with(".html")
        || pathname.starts_with("/public/data/")
        || pathname.starts_with("/data/")
    {
        "no-cache"
    } else if pathname.starts_with("/vendor/katex/") {
        "public, max-age=3600"
    } else {
        "public, max-age=60"
    };

    if req_headers
        .get(header::IF_NONE_MATCH)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|inm| inm == etag)
    {
        let mut builder = Response::builder()
            .status(StatusCode::NOT_MODIFIED)
            .header(header::ETAG, &etag)
            .header(header::CACHE_CONTROL, cache_control)
            .header("X-Content-Type-Options", "nosniff");
        if pathname.starts_with("/admin/") {
            builder = builder.header("X-Robots-Tag", "noindex, nofollow");
        }
        return builder.body(Body::empty()).unwrap();
    }

    let mime = get_mime_type(&file_path);
    let Ok(file) = files.load(&file_path, &meta) else {
        return Response::builder()
            .status(StatusCode::INTERNAL_SERVER_ERROR)
            .body(Body::from("Internal Server Error"))
            .unwrap();
    };
    let packed = (is_compressible(mime) && size > 1024 && accepts_gzip(req_headers))
        .then(|| file.gzip())
        .flatten();
    let mut builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, mime)
        .header(header::ETAG, etag)
        .header(header::CACHE_CONTROL, cache_control)
        .header(header::VARY, "Accept-Encoding")
        .header("X-Content-Type-Options", "nosniff");
    if packed.is_some() {
        builder = builder.header(header::CONTENT_ENCODING, "gzip");
    }
    let body = packed.unwrap_or_else(|| file.raw.clone());
    builder = builder.header(header::CONTENT_LENGTH, body.len());

    if pathname.starts_with("/admin/") {
        builder = builder.header("X-Robots-Tag", "noindex, nofollow");
    }
    if pathname == "/sw.js" {
        builder = builder.header("Service-Worker-Allowed", HeaderValue::from_static("/"));
    }
    builder
        .body(if *method == Method::HEAD { Body::empty() } else { Body::from(body) })
        .unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    fn get(files: &StaticFiles, root: &Path, path: &str, encoding: &str) -> Response {
        let mut h = HeaderMap::new();
        h.insert(header::ACCEPT_ENCODING, encoding.parse().unwrap());
        serve_static_request(files, &Method::GET, path, None, &h, root)
    }

    #[tokio::test]
    async fn compressed_file_is_identical_and_refreshed_when_edited() {
        let root = std::env::temp_dir().join(format!("mathix-statique-{}", crate::auth::random_hex(6)));
        fs::create_dir_all(&root).unwrap();
        let files = StaticFiles::default();
        for text in ["bonjour ".repeat(900), "au revoir ".repeat(700)] {
            fs::write(root.join("a.css"), &text).unwrap();
            let r = get(&files, &root, "/a.css", "br, gzip");
            assert_eq!(r.headers()[header::CONTENT_ENCODING], "gzip");
            let packed = axum::body::to_bytes(r.into_body(), 1 << 20).await.unwrap();
            let mut out = String::new();
            flate2::read::GzDecoder::new(&packed[..]).read_to_string(&mut out).unwrap();
            assert_eq!(out, text);
            for refused in ["identity", "gzip;q=0"] {
                let r = get(&files, &root, "/a.css", refused);
                assert!(!r.headers().contains_key(header::CONTENT_ENCODING));
                assert_eq!(r.headers()[header::CONTENT_LENGTH], text.len().to_string().as_str());
            }
        }
        fs::remove_dir_all(&root).unwrap();
    }
}
