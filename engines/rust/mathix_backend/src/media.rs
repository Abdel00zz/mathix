//! Médiathèque 100 % Rust (`mathix_backend::media`) :
//! vérification des signatures binaires (PNG, JPEG, WebP, GIF), lecture des dimensions,
//! empreinte SHA-256 adressée par le contenu, cache RAM LRU borné et index des images `public/`.

use std::collections::{HashMap, VecDeque};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::RwLock;

use base64::engine::general_purpose::STANDARD as BASE64_STD;
use base64::Engine;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

use crate::auth::now_ms;

const MAX_UPLOAD_BYTES: usize = 720 * 1024;
const IMG_EXTS: &[&str] = &["png", "jpg", "jpeg", "webp", "svg", "gif"];

#[derive(Clone)]
pub struct CachedMedia {
    pub mime: String,
    pub bytes: Vec<u8>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct MediaRecord {
    id: String,
    name: String,
    mime: String,
    size: usize,
    width: u32,
    height: u32,
    folder: String,
    #[serde(rename = "uploadedAt")]
    uploaded_at: u64,
    #[serde(rename = "dataUrl")]
    data_url: String,
}

pub struct MediaStore {
    public_dir: PathBuf,
    media_dir: PathBuf,
    cache: RwLock<(VecDeque<String>, HashMap<String, CachedMedia>)>,
}

impl MediaStore {
    pub fn new(root_dir: &Path, data_dir: Option<&Path>) -> Self {
        let public_dir = {
            let p1 = root_dir.join("public");
            let p2 = root_dir.join("dist").join("public");
            if p1.is_dir() {
                p1
            } else if p2.is_dir() {
                p2
            } else {
                p1
            }
        };
        // Mode éphémère (pas de data_dir) : jamais d'écriture dans le dépôt,
        // un dossier temporaire propre au processus suffit.
        let media_dir = data_dir.map(|d| d.join("media")).unwrap_or_else(|| {
            std::env::temp_dir()
                .join(format!("mathix-media-{}", std::process::id()))
        });
        Self {
            public_dir,
            media_dir,
            cache: RwLock::new((VecDeque::new(), HashMap::new())),
        }
    }

    pub fn is_safe_media_id(id: &str) -> bool {
        let len = id.len();
        (4..=120).contains(&len)
            && id
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'_' | b'.' | b'-'))
            && !id.contains("..")
    }

    fn put_cache(&self, id: &str, entry: CachedMedia) {
        let mut guard = self.cache.write().unwrap();
        let (order, map) = &mut *guard;
        if !map.contains_key(id) {
            if map.len() >= 64
                && let Some(oldest) = order.pop_front()
            {
                map.remove(&oldest);
            }
            order.push_back(id.to_string());
        }
        map.insert(id.to_string(), entry);
    }

    pub fn read_binary(&self, id: &str) -> Option<CachedMedia> {
        if !Self::is_safe_media_id(id) {
            return None;
        }
        if let Some(hit) = self.cache.read().unwrap().1.get(id).cloned() {
            return Some(hit);
        }
        let file_path = self.media_dir.join(format!("{id}.json"));
        let raw = fs::read_to_string(file_path).ok()?;
        let rec: MediaRecord = serde_json::from_str(&raw).ok()?;
        let (mime, b64) = parse_data_url(&rec.data_url)?;
        let bytes = BASE64_STD.decode(b64).ok()?;
        let entry = CachedMedia { mime, bytes };
        self.put_cache(id, entry.clone());
        Some(entry)
    }

    pub fn list_all(&self) -> Vec<Value> {
        let mut cloud_files = Vec::new();
        if let Ok(entries) = fs::read_dir(&self.media_dir) {
            for ent in entries.flatten() {
                let path = ent.path();
                if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("json") {
                    continue;
                }
                if let Ok(raw) = fs::read_to_string(&path)
                    && let Ok(rec) = serde_json::from_str::<MediaRecord>(&raw)
                {
                    cloud_files.push(json!({
                        "id": rec.id,
                        "url": format!("/api/media?id={}", rec.id),
                        "name": rec.name,
                        "folder": if rec.folder.is_empty() { "uploads".into() } else { rec.folder },
                        "size": rec.size,
                        "width": rec.width,
                        "height": rec.height,
                        "uploadedAt": rec.uploaded_at,
                        "cloud": true,
                    }));
                }
            }
        }
        cloud_files.sort_by(|a, b| {
            let ba = b.get("uploadedAt").and_then(Value::as_u64).unwrap_or(0);
            let aa = a.get("uploadedAt").and_then(Value::as_u64).unwrap_or(0);
            ba.cmp(&aa)
        });

        let mut static_files = Vec::new();
        walk_static_media(&self.public_dir, &self.public_dir, &mut static_files);
        static_files.sort_by(|a, b| {
            let fa = a.get("folder").and_then(Value::as_str).unwrap_or("");
            let fb = b.get("folder").and_then(Value::as_str).unwrap_or("");
            let na = a.get("name").and_then(Value::as_str).unwrap_or("");
            let nb = b.get("name").and_then(Value::as_str).unwrap_or("");
            fa.cmp(fb).then_with(|| na.cmp(nb))
        });

        cloud_files.extend(static_files);
        cloud_files
    }

    pub fn upload(&self, body: &Value) -> Result<(Value, String), (u16, String)> {
        let data_url = body
            .get("dataUrl")
            .and_then(Value::as_str)
            .unwrap_or("")
            .trim();
        let Some((raw_mime, b64)) = parse_data_url(data_url) else {
            return Err((
                400,
                "Image invalide (WebP, PNG, JPEG ou GIF attendu)".into(),
            ));
        };
        let Ok(buf) = BASE64_STD.decode(&b64) else {
            return Err((400, "Encodage Base64 invalide".into()));
        };
        if buf.is_empty() || buf.len() > MAX_UPLOAD_BYTES {
            return Err((
                413,
                "Image trop volumineuse (max 720 Ko après compression)".into(),
            ));
        }

        let (expected_fmt, ext) = match raw_mime.as_str() {
            "image/webp" => ("webp", "webp"),
            "image/png" => ("png", "png"),
            "image/jpeg" => ("jpeg", "jpg"),
            "image/gif" => ("gif", "gif"),
            _ => return Err((400, "Format image non pris en charge".into())),
        };
        if sniff_image_format(&buf) != Some(expected_fmt) {
            return Err((
                400,
                "Signature binaire incohérente avec le format image déclaré".into(),
            ));
        }

        let (probed_w, probed_h) = probe_dimensions(&buf, expected_fmt);
        let width = body
            .get("width")
            .and_then(Value::as_u64)
            .filter(|&w| w > 0)
            .map(|w| w as u32)
            .unwrap_or(probed_w);
        let height = body
            .get("height")
            .and_then(Value::as_u64)
            .filter(|&h| h > 0)
            .map(|h| h as u32)
            .unwrap_or(probed_h);

        let slug = slugify_name(body.get("filename").and_then(Value::as_str).unwrap_or("figure"));
        let digest = &hex::encode(Sha256::digest(&buf))[..14];
        let id = format!("{digest}-{slug}.{ext}");
        let name = format!("{slug}.{ext}");
        let folder = sanitize_folder(body.get("folder").and_then(Value::as_str).unwrap_or("uploads"));
        let normalized_data_url = format!("data:{raw_mime};base64,{b64}");

        let record = MediaRecord {
            id: id.clone(),
            name: name.clone(),
            mime: raw_mime.clone(),
            size: buf.len(),
            width,
            height,
            folder: folder.clone(),
            uploaded_at: now_ms(),
            data_url: normalized_data_url,
        };

        let _ = fs::create_dir_all(&self.media_dir);
        let json_bytes = serde_json::to_vec(&record)
            .map_err(|_| (500, "Erreur de sérialisation média".to_string()))?;
        fs::write(self.media_dir.join(format!("{id}.json")), json_bytes)
            .map_err(|_| (500, "Écriture disque média impossible".to_string()))?;

        let size = buf.len();
        self.put_cache(
            &id,
            CachedMedia {
                mime: raw_mime,
                bytes: buf,
            },
        );
        let kb = ((size + 512) / 1024).max(1);
        let url_path = format!("/api/media?id={id}");
        let event_msg = format!("Image importée (Rust local) : {name} ({kb} Ko)");
        Ok((
            json!({
                "ok": true,
                "id": id,
                "url": url_path,
                "name": name,
                "folder": folder,
                "bytes": size,
                "size": size,
                "width": width,
                "height": height,
                "cloud": true,
            }),
            event_msg,
        ))
    }

    pub fn delete(&self, id: &str) -> Result<(), (u16, String)> {
        if !Self::is_safe_media_id(id) {
            return Err((400, "Identifiant média invalide".into()));
        }
        {
            let mut guard = self.cache.write().unwrap();
            guard.1.remove(id);
            guard.0.retain(|k| k != id);
        }
        let p = self.media_dir.join(format!("{id}.json"));
        if p.is_file() {
            let _ = fs::remove_file(p);
        }
        Ok(())
    }
}

fn parse_data_url(raw: &str) -> Option<(String, String)> {
    let rest = raw.strip_prefix("data:")?;
    let (meta, b64_raw) = rest.split_once(";base64,")?;
    let mime_low = meta.trim().to_ascii_lowercase();
    let normalized_mime = match mime_low.as_str() {
        "image/jpg" | "image/jpeg" => "image/jpeg",
        "image/png" => "image/png",
        "image/webp" => "image/webp",
        "image/gif" => "image/gif",
        _ => return None,
    };
    let clean_b64: String = b64_raw.chars().filter(|c| !c.is_ascii_whitespace()).collect();
    if clean_b64.is_empty() {
        return None;
    }
    Some((normalized_mime.to_string(), clean_b64))
}

fn sniff_image_format(buf: &[u8]) -> Option<&'static str> {
    if buf.len() < 12 {
        return None;
    }
    if buf.starts_with(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]) {
        return Some("png");
    }
    if buf.starts_with(&[0xff, 0xd8, 0xff]) {
        return Some("jpeg");
    }
    if &buf[0..4] == b"RIFF" && &buf[8..12] == b"WEBP" {
        return Some("webp");
    }
    if &buf[0..4] == b"GIF8" && (buf[4] == b'7' || buf[4] == b'9') && buf[5] == b'a' {
        return Some("gif");
    }
    None
}

fn probe_dimensions(buf: &[u8], fmt: &str) -> (u32, u32) {
    match fmt {
        "png" if buf.len() >= 24 => {
            let w = u32::from_be_bytes([buf[16], buf[17], buf[18], buf[19]]);
            let h = u32::from_be_bytes([buf[20], buf[21], buf[22], buf[23]]);
            (w, h)
        }
        "gif" if buf.len() >= 10 => {
            let w = u16::from_le_bytes([buf[6], buf[7]]) as u32;
            let h = u16::from_le_bytes([buf[8], buf[9]]) as u32;
            (w, h)
        }
        "jpeg" => {
            let mut i = 2usize;
            while i + 9 < buf.len() {
                if buf[i] != 0xff {
                    break;
                }
                let marker = buf[i + 1];
                if matches!(marker, 0xc0..=0xc2) {
                    let h = u16::from_be_bytes([buf[i + 5], buf[i + 6]]) as u32;
                    let w = u16::from_be_bytes([buf[i + 7], buf[i + 8]]) as u32;
                    return (w, h);
                }
                let seg_len = u16::from_be_bytes([buf[i + 2], buf[i + 3]]) as usize;
                if seg_len < 2 {
                    break;
                }
                i += 2 + seg_len;
            }
            (0, 0)
        }
        _ => (0, 0),
    }
}

fn slugify_name(raw_name: &str) -> String {
    let stem = raw_name
        .rsplit_once('.')
        .map(|(s, _)| s)
        .unwrap_or(raw_name);
    let folded = json_engine::helpers::norm_text(stem);
    let mut slug = String::new();
    let mut prev_dash = false;
    for ch in folded.chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch);
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
        if slug.len() >= 44 {
            break;
        }
    }
    let trimmed = slug.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "figure".to_string()
    } else {
        trimmed
    }
}

fn sanitize_folder(raw: &str) -> String {
    let mut out = String::new();
    let mut prev_slash = false;
    for ch in raw.chars() {
        if ch.is_ascii_alphanumeric() || ch == '_' || ch == '-' {
            out.push(ch);
            prev_slash = false;
        } else if ch == '/' && !prev_slash && !out.is_empty() {
            out.push('/');
            prev_slash = true;
        }
        if out.len() >= 120 {
            break;
        }
    }
    let clean = out.trim_matches('/').to_string();
    if clean.is_empty() {
        "uploads".into()
    } else {
        clean
    }
}

fn walk_static_media(public_root: &Path, dir: &Path, out: &mut Vec<Value>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for ent in entries.flatten() {
        let full = ent.path();
        if full.is_dir() {
            walk_static_media(public_root, &full, out);
            continue;
        }
        let Some(fname) = full.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let lower = fname.to_ascii_lowercase();
        if lower.starts_with("favicon") || lower.starts_with("icon-") || lower.starts_with("logo")
        {
            continue;
        }
        let ext = full
            .extension()
            .and_then(|e| e.to_str())
            .map(|e| e.to_ascii_lowercase())
            .unwrap_or_default();
        if !IMG_EXTS.contains(&ext.as_str()) {
            continue;
        }
        let Ok(rel_path) = full.strip_prefix(public_root) else {
            continue;
        };
        let rel = rel_path.to_string_lossy().replace('\\', "/");
        let folder = rel_path
            .parent()
            .map(|p| p.to_string_lossy().replace('\\', "/"))
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| ".".to_string());
        let size = fs::metadata(&full).map(|m| m.len()).unwrap_or(0);
        out.push(json!({
            "url": format!("/{rel}"),
            "name": fname,
            "folder": folder,
            "size": size,
            "cloud": false,
        }));
    }
}
