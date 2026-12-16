import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

import authHandler from '../api/auth.js';
import eventsHandler from '../api/events.js';
import healthHandler from '../api/health.js';
import mediaHandler from '../api/media.js';
import syncHandler from '../api/sync.js';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
export const ROOT_DIR = path.resolve(__dirname, '..');

process.env.MATHIX_LOCAL_NODE = '1';
if (!process.env.MATHIX_ROOT) {
  process.env.MATHIX_ROOT = ROOT_DIR;
}

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.htm': 'text/html; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.mjs': 'application/javascript; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.webmanifest': 'application/manifest+json; charset=utf-8',
  '.wasm': 'application/wasm',
  '.svg': 'image/svg+xml',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.jpeg': 'image/jpeg',
  '.webp': 'image/webp',
  '.gif': 'image/gif',
  '.ico': 'image/x-icon',
  '.woff2': 'font/woff2',
  '.woff': 'font/woff',
  '.ttf': 'font/ttf',
  '.otf': 'font/otf',
  '.pdf': 'application/pdf',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml; charset=utf-8',
};

const API_ROUTES = new Map([
  ['/api/health', healthHandler],
  ['/api/auth', authHandler],
  ['/api/sync', syncHandler],
  ['/api/events', eventsHandler],
  ['/api/media', mediaHandler],
]);

const BLOCKED_TOP_DIRS = new Set([
  '.git',
  '.data',
  '.playwright-cli',
  'api',
  'server',
  'scripts',
  'node_modules',
  'doc',
]);

export function getMimeType(filePath) {
  const ext = path.extname(String(filePath || '')).toLowerCase();
  return MIME_TYPES[ext] || 'application/octet-stream';
}

function isWithinDir(baseDir, targetPath) {
  const rel = path.relative(baseDir, targetPath);
  return rel === '' || (!rel.startsWith('..') && !path.isAbsolute(rel));
}

export function resolveStaticPath(urlPathname, rootDir = ROOT_DIR) {
  let decoded;
  try {
    decoded = decodeURIComponent(urlPathname || '/');
  } catch {
    return null;
  }

  if (decoded.includes('\0')) return null;

  const clean = decoded.replace(/\\/g, '/');
  const trimmed = clean.replace(/^\/+/, '');

  // Serve /vendor/katex/* from installed katex package (fallback to local vendor/katex)
  if (trimmed.startsWith('vendor/katex/')) {
    const sub = trimmed.slice('vendor/katex/'.length);
    const katexDist = path.join(rootDir, 'node_modules', 'katex', 'dist');
    const candidatePkg = path.resolve(katexDist, sub);
    if (isWithinDir(katexDist, candidatePkg) && fs.existsSync(candidatePkg) && fs.statSync(candidatePkg).isFile()) {
      return candidatePkg;
    }
    const localVendor = path.join(rootDir, 'vendor', 'katex');
    const candidateLocal = path.resolve(localVendor, sub);
    if (isWithinDir(localVendor, candidateLocal) && fs.existsSync(candidateLocal) && fs.statSync(candidateLocal).isFile()) {
      return candidateLocal;
    }
    return null;
  }

  // Block hidden dotfiles, Rust sources, and server/API internals
  const segments = trimmed.split('/').filter(Boolean);
  if (segments.some((seg) => seg === '..' || seg === '.' || seg.startsWith('.'))) {
    return null;
  }
  if (segments.length > 0 && BLOCKED_TOP_DIRS.has(segments[0])) {
    return null;
  }
  if (segments[0] === 'engines' && segments[1] === 'rust') {
    return null;
  }
  if (segments.length === 1 && (segments[0] === 'package.json' || segments[0] === 'package-lock.json' || segments[0] === 'firestore.rules' || segments[0] === 'firestore.indexes.json' || segments[0] === 'firebase.json')) {
    return null;
  }

  let relPath = trimmed;
  if (relPath === '' || relPath === '/') {
    relPath = 'index.html';
  } else if (relPath === 'admin' || relPath === 'admin/') {
    relPath = 'admin/index.html';
  } else if (relPath === 'favicon.ico') {
    relPath = 'public/favicon.ico';
  }

  const direct = path.resolve(rootDir, relPath);
  if (!isWithinDir(rootDir, direct)) return null;

  if (fs.existsSync(direct)) {
    const st = fs.statSync(direct);
    if (st.isFile()) return direct;
    if (st.isDirectory()) {
      const idx = path.join(direct, 'index.html');
      if (fs.existsSync(idx) && fs.statSync(idx).isFile()) return idx;
    }
  }

  // Fallback /data/... -> /public/data/... et /fiches/... -> /public/fiches/...
  if (relPath.startsWith('data/') || relPath.startsWith('fiches/')) {
    const publicFile = path.resolve(rootDir, 'public', relPath);
    if (isWithinDir(path.join(rootDir, 'public'), publicFile) && fs.existsSync(publicFile) && fs.statSync(publicFile).isFile()) {
      return publicFile;
    }
  }

  return null;
}

export function decorateResponse(res) {
  res.status = function status(code) {
    res.statusCode = code;
    return res;
  };
  res.json = function json(payload) {
    if (!res.headersSent) {
      res.setHeader('Content-Type', 'application/json; charset=utf-8');
    }
    res.end(JSON.stringify(payload));
    return res;
  };
  res.send = function send(body) {
    if (Buffer.isBuffer(body)) {
      res.end(body);
      return res;
    }
    if (typeof body === 'object' && body !== null) {
      return res.json(body);
    }
    res.end(body === undefined ? '' : String(body));
    return res;
  };
  return res;
}

function buildQueryObject(searchParams) {
  const query = {};
  for (const [k, v] of searchParams.entries()) {
    if (Object.prototype.hasOwnProperty.call(query, k)) {
      if (Array.isArray(query[k])) query[k].push(v);
      else query[k] = [query[k], v];
    } else {
      query[k] = v;
    }
  }
  return query;
}

export function createMathixServer({ rootDir = ROOT_DIR } = {}) {
  return http.createServer(async (req, res) => {
    try {
      const host = req.headers.host || 'localhost:3000';
      const parsedUrl = new URL(req.url || '/', `http://${host}`);
      const pathname = parsedUrl.pathname;

      // Redirect /admin -> /admin/ so relative paths resolve properly
      if (pathname === '/admin') {
        res.statusCode = 301;
        res.setHeader('Location', `/admin/${parsedUrl.search}`);
        res.setHeader('X-Robots-Tag', 'noindex, nofollow');
        res.end();
        return;
      }

      // API routes
      const apiHandler = API_ROUTES.get(pathname);
      if (apiHandler) {
        req.query = buildQueryObject(parsedUrl.searchParams);
        decorateResponse(res);
        await apiHandler(req, res);
        return;
      }

      if (pathname.startsWith('/api/')) {
        decorateResponse(res);
        res.status(404).json({ ok: false, error: 'Endpoint API introuvable' });
        return;
      }

      if (req.method !== 'GET' && req.method !== 'HEAD') {
        res.statusCode = 405;
        res.setHeader('Content-Type', 'text/plain; charset=utf-8');
        res.end('Method Not Allowed');
        return;
      }

      const filePath = resolveStaticPath(pathname, rootDir);
      if (!filePath) {
        const accept = String(req.headers.accept || '');
        const notFoundHtml = path.join(rootDir, '404.html');
        if (accept.includes('text/html') && fs.existsSync(notFoundHtml)) {
          res.statusCode = 404;
          res.setHeader('Content-Type', 'text/html; charset=utf-8');
          if (req.method === 'HEAD') res.end();
          else fs.createReadStream(notFoundHtml).pipe(res);
          return;
        }
        res.statusCode = 404;
        res.setHeader('Content-Type', 'text/plain; charset=utf-8');
        res.end('Not Found');
        return;
      }

      const mime = getMimeType(filePath);
      const stat = fs.statSync(filePath);
      res.statusCode = 200;
      res.setHeader('Content-Type', mime);
      res.setHeader('Content-Length', stat.size);
      res.setHeader('X-Content-Type-Options', 'nosniff');

      if (pathname.startsWith('/admin/')) {
        res.setHeader('X-Robots-Tag', 'noindex, nofollow');
      }

      if (pathname === '/sw.js') {
        res.setHeader('Cache-Control', 'no-cache');
        res.setHeader('Service-Worker-Allowed', '/');
      } else if (pathname.endsWith('.wasm') || pathname.startsWith('/vendor/katex/')) {
        res.setHeader('Cache-Control', 'public, max-age=3600');
      } else if (pathname.endsWith('.html') || pathname === '/' || pathname === '/admin/') {
        res.setHeader('Cache-Control', 'no-cache');
      } else if (pathname.startsWith('/public/data/')) {
        // Contenu éditorial (révisions, exercices, quiz) : revalidé à chaque lecture,
        // pour qu'une modification faite dans le dossier soit visible au prochain chargement.
        res.setHeader('Cache-Control', 'no-cache');
      } else {
        res.setHeader('Cache-Control', 'public, max-age=60');
      }

      // Revalidation peu coûteuse : l'empreinte change dès que le fichier est modifié sur disque.
      const etag = `W/"${stat.size.toString(16)}-${Math.trunc(stat.mtimeMs).toString(16)}"`;
      res.setHeader('ETag', etag);
      res.setHeader('Last-Modified', stat.mtime.toUTCString());
      if (req.headers['if-none-match'] === etag) {
        res.statusCode = 304;
        res.removeHeader('Content-Length');
        res.removeHeader('Content-Type');
        res.end();
        return;
      }

      if (req.method === 'HEAD') {
        res.end();
        return;
      }

      const stream = fs.createReadStream(filePath);
      stream.on('error', () => {
        if (!res.headersSent) {
          res.statusCode = 500;
          res.end('Internal Server Error');
        } else {
          res.destroy();
        }
      });
      stream.pipe(res);
    } catch (err) {
      if (!res.headersSent) {
        res.statusCode = 500;
        res.setHeader('Content-Type', 'application/json; charset=utf-8');
        res.end(JSON.stringify({ ok: false, error: 'Internal Server Error' }));
      }
    }
  });
}

const isMain = Boolean(process.argv[1]) && path.resolve(process.argv[1]) === __filename;
if (isMain) {
  const PORT = Number(process.env.PORT) || 3000;
  const HOST = process.env.HOST || '0.0.0.0';
  const server = createMathixServer();
  server.listen(PORT, HOST, () => {
    console.log(`Mathix server listening on http://${HOST}:${PORT}`);
  });
}
