import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { verifyAdminRequest } from './_auth.js';
import {
  fsDeleteDoc,
  fsGetDoc,
  fsListMediaMeta,
  fsSetDoc,
  isServiceAccountConfigured,
} from './_firebase.js';
import { appendEvent, parseJsonBody, persistenceMode, setCommonHeaders } from './_store.js';

const MAX_UPLOAD_BYTES = 720 * 1024;
const IMG_EXTS = new Set(['png', 'jpg', 'jpeg', 'webp', 'svg', 'gif']);
const SAFE_ID_RE = /^[a-z0-9_.-]{4,120}$/i;

const mediaBinCache =
  globalThis.__MATHIX_MEDIA_BIN_CACHE ||
  (globalThis.__MATHIX_MEDIA_BIN_CACHE = new Map());

function cacheMediaEntry(id, entry) {
  if (mediaBinCache.size >= 64) {
    const firstKey = mediaBinCache.keys().next().value;
    if (firstKey) mediaBinCache.delete(firstKey);
  }
  mediaBinCache.set(id, entry);
}

function resolvePublicDir() {
  const candidates = [
    process.env.MATHIX_ROOT ? path.join(process.env.MATHIX_ROOT, 'public') : '',
    path.join(process.cwd(), 'public'),
    path.join(process.cwd(), 'dist', 'public'),
  ].filter(Boolean);
  for (const dir of candidates) {
    if (fs.existsSync(dir)) return dir;
  }
  return path.join(process.cwd(), 'public');
}

function localMediaDir() {
  return path.join(process.env.MATHIX_ROOT || process.cwd(), '.data', 'media');
}

function walkMedia(publicRoot, dir, out) {
  let entries;
  try {
    entries = fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    return;
  }
  for (const ent of entries) {
    const full = path.join(dir, ent.name);
    if (ent.isDirectory()) {
      walkMedia(publicRoot, full, out);
      continue;
    }
    const lower = ent.name.toLowerCase();
    if (lower.startsWith('favicon') || lower.startsWith('icon-') || lower.startsWith('logo')) continue;
    const ext = path.extname(lower).slice(1);
    if (!IMG_EXTS.has(ext)) continue;
    const rel = path.relative(publicRoot, full).replace(/\\/g, '/');
    const folderRaw = path.dirname(rel).replace(/\\/g, '/');
    const folder = !folderRaw || folderRaw === '.' ? '.' : folderRaw;
    let size = 0;
    try {
      size = fs.statSync(full).size;
    } catch {}
    out.push({ url: `/${rel}`, name: ent.name, folder, size, cloud: false });
  }
}

function listLocalUploadedMedia() {
  const dir = localMediaDir();
  const out = [];
  let entries;
  try {
    entries = fs.readdirSync(dir, { withFileTypes: true });
  } catch {
    return out;
  }
  for (const ent of entries) {
    if (!ent.isFile() || !ent.name.endsWith('.json')) continue;
    try {
      const parsed = JSON.parse(fs.readFileSync(path.join(dir, ent.name), 'utf8'));
      if (parsed?.id) {
        out.push({
          id: parsed.id,
          url: `/api/media?id=${encodeURIComponent(parsed.id)}`,
          name: parsed.name || parsed.id,
          folder: parsed.folder || 'uploads',
          size: Number(parsed.size) || 0,
          width: Number(parsed.width) || 0,
          height: Number(parsed.height) || 0,
          uploadedAt: Number(parsed.uploadedAt) || 0,
          cloud: true,
        });
      }
    } catch {}
  }
  return out;
}

function sniffImageFormat(buf) {
  if (!Buffer.isBuffer(buf) || buf.length < 12) return null;
  if (
    buf[0] === 0x89 &&
    buf[1] === 0x50 &&
    buf[2] === 0x4e &&
    buf[3] === 0x47 &&
    buf[4] === 0x0d &&
    buf[5] === 0x0a &&
    buf[6] === 0x1a &&
    buf[7] === 0x0a
  ) {
    return 'png';
  }
  if (buf[0] === 0xff && buf[1] === 0xd8 && buf[2] === 0xff) {
    return 'jpeg';
  }
  if (
    buf[0] === 0x52 &&
    buf[1] === 0x49 &&
    buf[2] === 0x46 &&
    buf[3] === 0x46 &&
    buf[8] === 0x57 &&
    buf[9] === 0x45 &&
    buf[10] === 0x42 &&
    buf[11] === 0x50
  ) {
    return 'webp';
  }
  if (
    buf[0] === 0x47 &&
    buf[1] === 0x49 &&
    buf[2] === 0x46 &&
    buf[3] === 0x38 &&
    (buf[4] === 0x37 || buf[4] === 0x39) &&
    buf[5] === 0x61
  ) {
    return 'gif';
  }
  return null;
}

function probeDimensions(buf, fmt) {
  try {
    if (fmt === 'png' && buf.length >= 24) {
      return { width: buf.readUInt32BE(16), height: buf.readUInt32BE(20) };
    }
    if (fmt === 'gif' && buf.length >= 10) {
      return { width: buf.readUInt16LE(6), height: buf.readUInt16LE(8) };
    }
    if (fmt === 'jpeg') {
      let i = 2;
      while (i + 9 < buf.length) {
        if (buf[i] !== 0xff) break;
        const marker = buf[i + 1];
        if (marker === 0xc0 || marker === 0xc1 || marker === 0xc2) {
          return { height: buf.readUInt16BE(i + 5), width: buf.readUInt16BE(i + 7) };
        }
        const len = buf.readUInt16BE(i + 2);
        if (len < 2) break;
        i += 2 + len;
      }
    }
  } catch {}
  return { width: 0, height: 0 };
}

function slugifyName(rawName) {
  const stem = String(rawName || 'figure').replace(/\.[^.]+$/, '');
  const slug = stem
    .normalize('NFD')
    .replace(/[\u0300-\u036f]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-+|-+$/g, '')
    .slice(0, 44);
  return slug || 'figure';
}

function sanitizeFolder(rawFolder) {
  return String(rawFolder || 'uploads')
    .replace(/[^a-z0-9_\-/]+/gi, '-')
    .replace(/\/{2,}/g, '/')
    .replace(/^\/+|\/+$/g, '')
    .slice(0, 120) || 'uploads';
}

async function readCloudMedia(id) {
  if (mediaBinCache.has(id)) return mediaBinCache.get(id);
  let doc = null;
  if (isServiceAccountConfigured()) {
    try {
      doc = await fsGetDoc(`media/${id}`);
    } catch {}
  }
  if (!doc) {
    try {
      const p = path.join(localMediaDir(), `${id}.json`);
      if (fs.existsSync(p)) {
        doc = JSON.parse(fs.readFileSync(p, 'utf8'));
      }
    } catch {}
  }
  if (!doc || typeof doc.dataUrl !== 'string') return null;
  const m = doc.dataUrl.match(/^data:(image\/(?:webp|png|jpeg|gif));base64,([A-Za-z0-9+/=\s]+)$/i);
  if (!m) return null;
  const entry = {
    mime: m[1].toLowerCase(),
    buf: Buffer.from(m[2].replace(/\s+/g, ''), 'base64'),
  };
  cacheMediaEntry(id, entry);
  return entry;
}

export default async function handler(req, res) {
  setCommonHeaders(res);
  try {
    if (req.method === 'GET') {
      const id = typeof req.query?.id === 'string' ? req.query.id.trim() : '';
      // 1. Lecture binaire publique d'une image téléversée (/api/media?id=...)
      if (id) {
        if (!SAFE_ID_RE.test(id)) {
          return res.status(400).json({ ok: false, error: 'Identifiant média invalide' });
        }
        const entry = await readCloudMedia(id);
        if (!entry) {
          return res.status(404).json({ ok: false, error: 'Image introuvable' });
        }
        res.setHeader('Content-Type', entry.mime);
        res.setHeader('X-Content-Type-Options', 'nosniff');
        res.setHeader('Cache-Control', 'public, max-age=31536000, immutable');
        res.status(200);
        if (typeof res.send === 'function') {
          res.send(entry.buf);
        } else {
          res.end(entry.buf);
        }
        return;
      }

      // 2. Liste admin (médias cloud Firestore + images statiques public/)
      const isAdmin = await verifyAdminRequest(req);
      if (!isAdmin) {
        return res.status(401).json({ ok: false, error: 'Authentification administrateur requise' });
      }
      const seen = new Set();
      const cloudFiles = [];
      const fsItems = isServiceAccountConfigured() ? await fsListMediaMeta(120) : [];
      for (const item of [...fsItems, ...listLocalUploadedMedia()]) {
        if (!item?.id || seen.has(item.id)) continue;
        seen.add(item.id);
        cloudFiles.push({
          id: item.id,
          url: `/api/media?id=${encodeURIComponent(item.id)}`,
          name: item.name || item.id,
          folder: item.folder || 'uploads',
          size: Number(item.size) || 0,
          width: Number(item.width) || 0,
          height: Number(item.height) || 0,
          uploadedAt: Number(item.uploadedAt) || 0,
          cloud: true,
        });
      }
      cloudFiles.sort((a, b) => (b.uploadedAt || 0) - (a.uploadedAt || 0));

      const publicDir = resolvePublicDir();
      const staticFiles = [];
      walkMedia(publicDir, publicDir, staticFiles);
      staticFiles.sort((a, b) => a.folder.localeCompare(b.folder) || a.name.localeCompare(b.name));

      return res.status(200).json({
        ok: true,
        persistence: persistenceMode,
        files: [...cloudFiles, ...staticFiles],
      });
    }

    if (req.method === 'POST') {
      const isAdmin = await verifyAdminRequest(req);
      if (!isAdmin) {
        return res.status(403).json({ ok: false, error: 'Droits administrateur requis' });
      }
      const body = await parseJsonBody(req);
      const dataUrl = typeof body?.dataUrl === 'string' ? body.dataUrl.trim() : '';
      const m = dataUrl.match(/^data:(image\/(?:webp|png|jpeg|jpg|gif));base64,([A-Za-z0-9+/=\s]+)$/i);
      if (!m) {
        return res.status(400).json({
          ok: false,
          error: 'Image invalide (WebP, PNG, JPEG ou GIF attendu)',
        });
      }
      const rawMime = m[1].toLowerCase() === 'image/jpg' ? 'image/jpeg' : m[1].toLowerCase();
      const b64 = m[2].replace(/\s+/g, '');
      const buf = Buffer.from(b64, 'base64');
      if (!buf.length || buf.length > MAX_UPLOAD_BYTES) {
        return res.status(413).json({
          ok: false,
          error: 'Image trop volumineuse (max 720 Ko après compression)',
        });
      }
      const fmtMap = {
        'image/webp': { fmt: 'webp', ext: 'webp' },
        'image/png': { fmt: 'png', ext: 'png' },
        'image/jpeg': { fmt: 'jpeg', ext: 'jpg' },
        'image/gif': { fmt: 'gif', ext: 'gif' },
      };
      const expected = fmtMap[rawMime];
      if (!expected || sniffImageFormat(buf) !== expected.fmt) {
        return res.status(400).json({
          ok: false,
          error: 'Signature binaire incohérente avec le format image déclaré',
        });
      }

      const dims = probeDimensions(buf, expected.fmt);
      const width = Number(body?.width) > 0 ? Math.round(Number(body.width)) : dims.width;
      const height = Number(body?.height) > 0 ? Math.round(Number(body.height)) : dims.height;
      const slug = slugifyName(body?.filename);
      const digest = crypto.createHash('sha256').update(buf).digest('hex').slice(0, 14);
      const id = `${digest}-${slug}.${expected.ext}`;
      const folder = sanitizeFolder(body?.folder);
      const normalizedDataUrl = `data:${rawMime};base64,${b64}`;
      const record = {
        id,
        name: `${slug}.${expected.ext}`,
        mime: rawMime,
        size: buf.length,
        width,
        height,
        folder,
        uploadedAt: Date.now(),
        dataUrl: normalizedDataUrl,
      };

      let savedCloud = false;
      if (isServiceAccountConfigured()) {
        await fsSetDoc(`media/${id}`, record);
        savedCloud = true;
      } else {
        const dir = localMediaDir();
        fs.mkdirSync(dir, { recursive: true });
        fs.writeFileSync(path.join(dir, `${id}.json`), JSON.stringify(record));
      }

      cacheMediaEntry(id, { mime: rawMime, buf });
      const urlPath = `/api/media?id=${encodeURIComponent(id)}`;
      const kb = Math.max(1, Math.round(buf.length / 1024));
      await appendEvent(
        'media-upload',
        `Image importée (${savedCloud ? 'Firestore' : 'local'}) : ${record.name} (${kb} Ko)`,
        'admin',
      );
      return res.status(200).json({
        ok: true,
        id,
        url: urlPath,
        name: record.name,
        folder,
        bytes: buf.length,
        size: buf.length,
        width,
        height,
        cloud: true,
      });
    }

    if (req.method === 'DELETE') {
      const isAdmin = await verifyAdminRequest(req);
      if (!isAdmin) {
        return res.status(403).json({ ok: false, error: 'Droits administrateur requis' });
      }
      const id = typeof req.query?.id === 'string' ? req.query.id.trim() : '';
      if (!id || !SAFE_ID_RE.test(id)) {
        return res.status(400).json({ ok: false, error: 'Identifiant média invalide' });
      }
      mediaBinCache.delete(id);
      if (isServiceAccountConfigured()) {
        await fsDeleteDoc(`media/${id}`);
      }
      try {
        const p = path.join(localMediaDir(), `${id}.json`);
        if (fs.existsSync(p)) fs.unlinkSync(p);
      } catch {}
      return res.status(200).json({ ok: true, id });
    }

    return res.status(405).json({ ok: false, error: 'Méthode non autorisée' });
  } catch (err) {
    const status = Number(err?.statusCode) || 500;
    return res.status(status).json({
      ok: false,
      error: status >= 500 ? `Erreur médiathèque (${err?.message || 'interne'})` : String(err?.message || err),
    });
  }
}
