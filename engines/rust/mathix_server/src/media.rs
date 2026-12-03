//! Gestionnaire de médias asynchrone unifié :
//! - Cache binaire concurrent sans verrou (`DashMap`, 64 entrées)
//! - Persistance Cloud Firestore (`media/{id}`) + repli local `.data/media/{id}.json`
//! - Inventaire fusionné (cloud + local + statique `public/`)
//! - Décodage base64, validation par octets magiques réels (`json_engine::domain`) et ID SHA-256 déterministe.

use base64::engine::general_purpose::STANDARD;
use base64::Engine as _;
use bytes::Bytes;
use dashmap::DashMap;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};

use crate::firestore::FirestoreClient;
use crate::store::now_ms;

const MAX_UPLOAD_BYTES: usize = 750 * 1024;
const MAX_CACHE_ITEMS: usize = 64;
const IMG_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "svg", "gif"];

#[derive(Clone, Debug)]
pub struct CachedMedia {
    pub bytes: Bytes,
    pub mime: String,
    pub touched_ms: u64,
}

pub struct MediaCache {
    entries: DashMap<String, CachedMedia>,
}

impl MediaCache {
    pub fn new() -> Self {
        Self {
            entries: DashMap::new(),
        }
    }

    pub fn get(&self, id: &str) -> Option<CachedMedia> {
        self.entries.get(id).map(|e| e.value().clone())
    }

    pub fn put(&self, id: String, mime: String, bytes: Bytes) {
        if self.entries.len() >= MAX_CACHE_ITEMS {
            if let Some(oldest_key) = self
                .entries
                .iter()
                .min_by_key(|e| e.value().touched_ms)
                .map(|e| e.key().clone())
            {
                self.entries.remove(&oldest_key);
            }
        }
        self.entries.insert(
            id,
            CachedMedia {
                bytes,
                mime,
                touched_ms: now_ms(),
            },
        );
    }

    pub fn remove(&self, id: &str) {
        self.entries.remove(id);
    }
}

pub fn is_valid_media_id(id: &str) -> bool {
    let s = id.trim();
    if s.len() < 4 || s.len() > 120 {
        return false;
    }
    if s.contains('/') || s.contains('\\') || s.contains("..") || s.bytes().any(|b| b == 0) {
        return false;
    }
    s.bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'))
}

fn local_media_dir(vroot: &Path) -> PathBuf {
    vroot.join(".data").join("media")
}

pub fn decode_base64(input: &str) -> Result<Vec<u8>, &'static str> {
    let cleaned: String = input.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    STANDARD
        .decode(cleaned.as_bytes())
        .map_err(|_| "encodage base64 invalide")
}

fn parse_data_url(data_url: &str) -> Result<(&'static str, &'static str, &'static str, Vec<u8>), (u16, &'static str)> {
    let rest = data_url
        .strip_prefix("data:")
        .ok_or((400, "dataUrl image invalide (WebP, PNG, JPEG ou GIF attendu)"))?;
    let (meta, b64) = rest
        .split_once(";base64,")
        .ok_or((400, "dataUrl image invalide (WebP, PNG, JPEG ou GIF attendu)"))?;

    let (expected_fmt, mime, ext) = match meta {
        "image/webp" => ("webp", "image/webp", "webp"),
        "image/png" => ("png", "image/png", "png"),
        "image/jpeg" => ("jpeg", "image/jpeg", "jpg"),
        "image/gif" => ("gif", "image/gif", "gif"),
        _ => return Err((400, "dataUrl image invalide (WebP, PNG, JPEG ou GIF attendu)")),
    };

    let raw_bytes = decode_base64(b64).map_err(|_| (400, "encodage base64 invalide"))?;
    if raw_bytes.is_empty() || raw_bytes.len() > MAX_UPLOAD_BYTES {
        return Err((413, "Image trop volumineuse (max 750 Ko après compression)"));
    }

    let detected = json_engine::domain::sniff_format_bytes(&raw_bytes);
    if detected != Some(expected_fmt) {
        return Err((400, "Signature binaire incohérente avec le format image déclaré"));
    }

    Ok((expected_fmt, mime, ext, raw_bytes))
}

/// Résout une image cloud/locale par son identifiant (`GET /api/media?id=...`).
pub async fn fetch_media_binary(
    vroot: &Path,
    firestore: &FirestoreClient,
    cache: &MediaCache,
    id: &str,
) -> Option<CachedMedia> {
    if !is_valid_media_id(id) {
        return None;
    }
    if let Some(hit) = cache.get(id) {
        return Some(hit);
    }

    // 1. Cloud Firestore `media/{id}`
    if firestore.is_configured() {
        if let Ok(Some(doc)) = firestore.get_doc(&format!("media/{id}")).await {
            if let Some(du) = doc.get("dataUrl").and_then(Value::as_str) {
                if let Ok((_, mime, _, raw)) = parse_data_url(du) {
                    let bytes = Bytes::from(raw);
                    cache.put(id.to_string(), mime.to_string(), bytes.clone());
                    return Some(CachedMedia {
                        bytes,
                        mime: mime.to_string(),
                        touched_ms: now_ms(),
                    });
                }
            }
        }
    }

    // 2. Repli disque local `.data/media/{id}.json`
    let local_path = local_media_dir(vroot).join(format!("{id}.json"));
    if let Ok(raw_text) = tokio::fs::read_to_string(&local_path).await {
        if let Ok(doc) = serde_json::from_str(&raw_text) {
            if let Some(du) = doc.get("dataUrl").and_then(Value::as_str) {
                if let Ok((_, mime, _, raw)) = parse_data_url(du) {
                    let bytes = Bytes::from(raw);
                    cache.put(id.to_string(), mime.to_string(), bytes.clone());
                    return Some(CachedMedia {
                        bytes,
                        mime: mime.to_string(),
                        touched_ms: now_ms(),
                    });
                }
            }
        }
    }

    None
}

/// Liste fusionnée des médias cloud Firestore, locaux `.data/media/` et statiques `public/`.
pub async fn list_all_media(vroot: &Path, public_dir: &Path, firestore: &FirestoreClient) -> Value {
    let mut merged: Vec<Value> = Vec::new();
    let mut seen_ids = std::collections::BTreeSet::new();

    // 1. Médias Cloud Firestore
    if firestore.is_configured() {
        if let Ok(cloud_items) = firestore.list_media_meta(120).await {
            for item in cloud_items {
                if let Some(id) = item.get("id").and_then(Value::as_str) {
                    seen_ids.insert(id.to_string());
                }
                merged.push(item);
            }
        }
    }

    // 2. Médias locaux `.data/media/*.json`
    let ldir = local_media_dir(vroot);
    if let Ok(entries) = fs::read_dir(&ldir) {
        for ent in entries.flatten() {
            let p = ent.path();
            if p.extension().and_then(|e| e.to_str()) != Some("json") {
                continue;
            }
            if let Ok(raw) = fs::read_to_string(&p) {
                if let Ok(doc) = serde_json::from_str(&raw) {
                    let id = doc.get("id").and_then(Value::as_str).unwrap_or("").to_string();
                    if id.is_empty() || !seen_ids.insert(id.clone()) {
                        continue;
                    }
                    let size = doc.get("bytes").and_then(Value::as_u64).unwrap_or(0);
                    merged.push(json!({
                        "id": id,
                        "url": format!("/api/media?id={id}"),
                        "name": doc.get("name").and_then(Value::as_str).unwrap_or(&id),
                        "folder": doc.get("folder").and_then(Value::as_str).unwrap_or("cloud"),
                        "size": size,
                        "bytes": size,
                        "width": doc.get("width").and_then(Value::as_u64).unwrap_or(0),
                        "height": doc.get("height").and_then(Value::as_u64).unwrap_or(0),
                        "cloud": true
                    }));
                }
            }
        }
    }

    // 3. Médias statiques dans `public/`
    let mut static_files: Vec<(String, String, String, u64)> = Vec::new();
    walk_media(public_dir, public_dir, &mut static_files);
    static_files.sort_by(|a, b| a.2.cmp(&b.2).then_with(|| a.1.cmp(&b.1)));
    for (url, name, folder, size) in static_files {
        merged.push(json!({
            "url": url,
            "name": name,
            "folder": folder,
            "size": size,
            "cloud": false
        }));
    }

    json!({ "ok": true, "files": merged })
}

fn walk_media(public_root: &Path, dir: &Path, out: &mut Vec<(String, String, String, u64)>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for ent in entries.flatten() {
        let path = ent.path();
        if path.is_dir() {
            if path.file_name().and_then(|n| n.to_str()) == Some("aistudio") {
                continue;
            }
            walk_media(public_root, &path, out);
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        let lower_name = name.to_ascii_lowercase();
        if lower_name.starts_with("favicon")
            || lower_name.starts_with("icon-")
            || lower_name.starts_with("logo")
        {
            continue;
        }
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .map(|s| s.to_ascii_lowercase())
            .unwrap_or_default();
        if !IMG_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let Ok(rel_path) = path.strip_prefix(public_root) else {
            continue;
        };
        let rel = rel_path.to_string_lossy().replace('\\', "/");
        let folder = rel_path
            .parent()
            .map(|p| {
                let s = p.to_string_lossy().replace('\\', "/");
                if s.is_empty() { ".".to_string() } else { s }
            })
            .unwrap_or_else(|| ".".to_string());
        let size = fs::metadata(&path).map(|m| m.len()).unwrap_or(0);
        out.push((format!("/{rel}"), name.to_string(), folder, size));
    }
}

/// Upload défensif d'une image : validation magic-bytes, ID SHA-256, persistance Cloud Firestore + cache `DashMap`.
pub async fn upload_media_cloud(
    vroot: &Path,
    firestore: &FirestoreClient,
    cache: &MediaCache,
    body: &Value,
) -> Result<(Value, String, usize), (u16, &'static str)> {
    let data_url = body.get("dataUrl").and_then(Value::as_str).unwrap_or("");
    let (_fmt, mime, ext, raw_bytes) = parse_data_url(data_url)?;

    let raw_name = body.get("filename").and_then(Value::as_str).unwrap_or("figure");
    let stem = raw_name.rsplit_once('.').map(|(s, _)| s).unwrap_or(raw_name);
    let slug_res = json_engine::studio::op_studio_slugify(&json!({ "text": stem }));
    let mut slug = slug_res
        .get("slug")
        .and_then(Value::as_str)
        .unwrap_or("figure")
        .to_string();
    if slug.len() > 44 {
        slug.truncate(44);
    }
    if slug.is_empty() || slug == "nouveau" {
        slug = "figure".to_string();
    }

    let mut hasher = Sha256::new();
    hasher.update(&raw_bytes);
    let hash_bytes = hasher.finalize();
    let hex14: String = hash_bytes[..7].iter().map(|b| format!("{b:02x}")).collect();
    let id = format!("{hex14}-{slug}.{ext}");
    let url_path = format!("/api/media?id={id}");
    let folder = body
        .get("folder")
        .and_then(Value::as_str)
        .filter(|s| !s.trim().is_empty())
        .unwrap_or("studio")
        .to_string();
    let width = body.get("width").and_then(Value::as_u64).unwrap_or(0);
    let height = body.get("height").and_then(Value::as_u64).unwrap_or(0);
    let created_at = now_ms();

    let record = json!({
        "id": id,
        "name": format!("{slug}.{ext}"),
        "folder": folder,
        "mime": mime,
        "bytes": raw_bytes.len(),
        "width": width,
        "height": height,
        "createdAt": created_at,
        "dataUrl": data_url
    });

    let mut cloud_saved = false;
    if firestore.is_configured() {
        if firestore.set_doc(&format!("media/{id}"), &record).await.is_ok() {
            cloud_saved = true;
        }
    }

    // Toujours conserver une copie locale `.data/media/{id}.json` en mode serveur local
    if !cloud_saved || cfg!(debug_assertions) {
        let ldir = local_media_dir(vroot);
        if tokio::fs::create_dir_all(&ldir).await.is_ok() {
            let _ = tokio::fs::write(ldir.join(format!("{id}.json")), record.to_string()).await;
        }
    }

    cache.put(id.clone(), mime.to_string(), Bytes::from(raw_bytes.clone()));

    let mut payload = Map::new();
    payload.insert("ok".into(), Value::Bool(true));
    payload.insert("id".into(), Value::String(id));
    payload.insert("url".into(), Value::String(url_path.clone()));
    payload.insert("name".into(), Value::String(format!("{slug}.{ext}")));
    payload.insert("folder".into(), Value::String(folder));
    payload.insert("bytes".into(), json!(raw_bytes.len()));
    payload.insert("cloud".into(), Value::Bool(true));
    if width > 0 {
        payload.insert("width".into(), json!(width));
    }
    if height > 0 {
        payload.insert("height".into(), json!(height));
    }

    Ok((Value::Object(payload), url_path, raw_bytes.len()))
}

/// Supprime un média par `id` (cloud Firestore + `.data/media/` + cache) ou par `url` héritée (`/images/uploads/...`).
pub async fn delete_media_any(
    vroot: &Path,
    public_dir: &Path,
    firestore: &FirestoreClient,
    cache: &MediaCache,
    raw_id: &str,
    raw_url: &str,
) -> Result<String, (u16, &'static str)> {
    let id = raw_id.trim();
    if !id.is_empty() {
        if !is_valid_media_id(id) {
            return Err((400, "Identifiant média invalide"));
        }
        cache.remove(id);
        let mut removed = false;
        if firestore.is_configured() {
            if let Ok(true) = firestore.delete_doc(&format!("media/{id}")).await {
                removed = true;
            }
        }
        let local_file = local_media_dir(vroot).join(format!("{id}.json"));
        if tokio::fs::remove_file(&local_file).await.is_ok() {
            removed = true;
        }
        if removed {
            return Ok(format!("/api/media?id={id}"));
        }
        return Err((404, "Média introuvable"));
    }

    delete_legacy_upload(public_dir, raw_url)
}

/// Supprime de façon strictement confinée un média importé dans `public/images/uploads/`.
pub fn delete_legacy_upload(public_dir: &Path, raw_url: &str) -> Result<String, (u16, &'static str)> {
    let trimmed = raw_url.trim();
    let Some(file_name) = trimmed.strip_prefix("/images/uploads/") else {
        return Err((403, "Suppression autorisée uniquement dans /images/uploads/"));
    };
    if file_name.is_empty()
        || file_name.contains('/')
        || file_name.contains('\\')
        || file_name.contains("..")
        || file_name.bytes().any(|b| b == 0)
    {
        return Err((400, "Nom de fichier média invalide"));
    }

    let upload_dir = public_dir.join("images").join("uploads");
    let upload_canon = fs::canonicalize(&upload_dir).map_err(|_| (404, "Média introuvable"))?;
    let target = upload_canon.join(file_name);
    let target_canon = fs::canonicalize(&target).map_err(|_| (404, "Média introuvable"))?;
    if target_canon.parent() != Some(upload_canon.as_path()) || !target_canon.is_file() {
        return Err((403, "Chemin média interdit"));
    }

    fs::remove_file(&target_canon).map_err(|_| (500, "Suppression du média impossible"))?;
    Ok(format!("/images/uploads/{file_name}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_base64_and_rejects_fake_png_magic() {
        let b = decode_base64("SGVsbG8=").unwrap();
        assert_eq!(b, b"Hello");
        let bad = parse_data_url("data:image/png;base64,SGVsbG8=");
        assert!(matches!(bad, Err((400, _))));
    }

    #[test]
    fn deletes_uploaded_media_and_blocks_traversal() {
        let root = std::env::temp_dir().join(format!("mathix-media-del-test-{}", now_ms()));
        let uploads = root.join("images").join("uploads");
        fs::create_dir_all(&uploads).unwrap();
        let sample = uploads.join("sample.png");
        fs::write(&sample, b"\x89PNG\r\n\x1a\n").unwrap();

        assert!(matches!(delete_legacy_upload(&root, "/images/uploads/../secret.txt"), Err((400, _))));
        assert!(matches!(delete_legacy_upload(&root, "/favicon.svg"), Err((403, _))));
        assert!(matches!(delete_legacy_upload(&root, "/images/uploads/missing.png"), Err((404, _))));

        let deleted = delete_legacy_upload(&root, "/images/uploads/sample.png").expect("delete ok");
        assert_eq!(deleted, "/images/uploads/sample.png");
        assert!(!sample.exists());
        let _ = fs::remove_dir_all(&root);
    }
}
