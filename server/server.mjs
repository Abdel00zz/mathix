import http from 'node:http';
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const __filename = fileURLToPath(import.meta.url);
const __dirname = path.dirname(__filename);
const ROOT = path.resolve(__dirname, '..');

process.env.MATHIX_LOCAL_NODE = '1';
process.env.MATHIX_ROOT = ROOT;

import authHandler from '../api/auth.js';
import syncHandler from '../api/sync.js';
import eventsHandler from '../api/events.js';
import mediaHandler from '../api/media.js';
import healthHandler from '../api/health.js';
import figureHandler from '../api/figure-engine.js';

const PORT = Number(process.env.PORT) || 3000;
const HOST = process.env.HOST || '0.0.0.0';

const API_ROUTES = new Map([
  ['/api/auth', authHandler],
  ['/api/sync', syncHandler],
  ['/api/events', eventsHandler],
  ['/api/media', mediaHandler],
  ['/api/health', healthHandler],
  ['/api/figure-engine', figureHandler],
]);

/** Les leçons animées s'écrivent depuis l'admin, sur cet ordinateur seulement. Une copie du serveur sans cet outil s'en passe. */
async function outilLocal(route) {
  if (route !== '/api/lecons' || !fs.existsSync(path.join(ROOT, 'server', 'lecons.mjs'))) return undefined;
  return (await import('./lecons.mjs')).default;
}

// Rejouer localement les anciennes URL de fiches, avec ou sans extension.
const ficheRedirects = new Map();
const config = JSON.parse(fs.readFileSync(path.join(ROOT, 'vercel.json'), 'utf8'));
for (const rule of config.redirects) {
  const suffix = String.raw`(\.html)?`;
  if (!rule.source.startsWith('/fiches/') || !rule.source.endsWith(suffix)) continue;
  const base = rule.source.slice(0, -suffix.length);
  ficheRedirects.set(base, rule);
  ficheRedirects.set(base + '.html', rule);
}

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.htm': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'text/javascript; charset=utf-8',
  '.mjs': 'text/javascript; charset=utf-8',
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
  '.woff': 'font/woff',
  '.woff2': 'font/woff2',
  '.ttf': 'font/ttf',
  '.otf': 'font/otf',
  '.txt': 'text/plain; charset=utf-8',
  '.tikz': 'text/plain; charset=utf-8',
  '.py': 'text/plain; charset=utf-8',
  '.xml': 'application/xml; charset=utf-8',
  '.map': 'application/json; charset=utf-8',
};

const VENDOR_MOUNTS = [
  {
    prefix: '/vendor/katex/',
    dir: fs.existsSync(path.join(ROOT, 'vendor', 'katex', 'katex.min.css'))
      ? path.join(ROOT, 'vendor', 'katex')
      : path.join(ROOT, 'node_modules', 'katex', 'dist'),
  },
];

const FALLBACK_ICON = fs.existsSync(path.join(ROOT, 'public', 'apple-touch-icon.png'))
  ? path.join(ROOT, 'public', 'apple-touch-icon.png')
  : path.join(ROOT, 'icone.png');

function safeResolve(baseDir, relPath) {
  const clean = relPath.replace(/^\/+/, '');
  const resolved = path.resolve(baseDir, clean);
  if (resolved !== baseDir && !resolved.startsWith(baseDir + path.sep)) {
    return null;
  }
  return resolved;
}

function attachResponseHelpers(res) {
  res.status = (code) => {
    res.statusCode = code;
    return res;
  };
  res.json = (data) => {
    if (!res.headersSent) {
      res.setHeader('Content-Type', 'application/json; charset=utf-8');
    }
    res.end(JSON.stringify(data));
    return res;
  };
  res.send = (body) => {
    if (body === null || body === undefined) {
      res.end();
      return res;
    }
    if (Buffer.isBuffer(body) || body instanceof Uint8Array) {
      res.end(body);
      return res;
    }
    if (typeof body === 'object') {
      return res.json(body);
    }
    if (!res.headersSent && !res.getHeader('Content-Type')) {
      res.setHeader('Content-Type', 'text/plain; charset=utf-8');
    }
    res.end(String(body));
    return res;
  };
  return res;
}

function parseQuery(searchParams) {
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

function sendFile(res, filePath, { method = 'GET', status = 200, ifNoneMatch, cacheControl = 'no-cache' } = {}) {
  const ext = path.extname(filePath).toLowerCase();
  const mime = MIME_TYPES[ext] || 'application/octet-stream';
  let stat;
  try {
    stat = fs.statSync(filePath);
  } catch {
    res.statusCode = 404;
    res.end('Not Found');
    return;
  }
  const etag = `W/"${stat.size}-${stat.mtimeMs}"`;
  res.setHeader('ETag', etag);
  if (ifNoneMatch === etag) {
    res.writeHead(304, { 'Cache-Control': cacheControl });
    res.end();
    return;
  }
  res.statusCode = status;
  res.setHeader('Content-Type', mime);
  res.setHeader('Content-Length', stat.size);
  res.setHeader('Cache-Control', cacheControl);
  res.setHeader('X-Content-Type-Options', 'nosniff');
  if (method === 'HEAD') {
    res.end();
    return;
  }
  const stream = fs.createReadStream(filePath);
  stream.on('error', () => {
    if (!res.headersSent) res.statusCode = 500;
    res.end();
  });
  stream.pipe(res);
}

async function handleRequest(req, res) {
  attachResponseHelpers(res);
  let url;
  try {
    url = new URL(req.url || '/', `http://${req.headers.host || 'localhost'}`);
  } catch {
    res.status(400).json({ ok: false, error: 'URL invalide' });
    return;
  }

  let pathname;
  try {
    pathname = decodeURIComponent(url.pathname);
  } catch {
    res.status(400).json({ ok: false, error: 'Chemin invalide' });
    return;
  }

  if (pathname === '/favicon.ico') pathname = '/public/favicon.ico';

  // API routes
  const apiKey = pathname.replace(/\/+$/, '');
  const apiHandler = API_ROUTES.get(apiKey) ?? await outilLocal(apiKey);
  if (apiHandler) {
    req.query = parseQuery(url.searchParams);
    try {
      await apiHandler(req, res);
    } catch (err) {
      if (!res.headersSent) {
        res.status(500).json({ ok: false, error: String(err?.message || 'Erreur serveur') });
      }
    }
    return;
  }

  if (req.method !== 'GET' && req.method !== 'HEAD') {
    res.status(405).json({ ok: false, error: 'Méthode non autorisée' });
    return;
  }

  const redirect = ficheRedirects.get(pathname);
  if (redirect) {
    res.writeHead(redirect.permanent ? 308 : 307, { Location: redirect.destination });
    res.end();
    return;
  }

  // Normalize /admin redirect
  if (pathname === '/admin') {
    res.statusCode = 301;
    res.setHeader('Location', '/admin/');
    res.end();
    return;
  }

  // Vendor mounts served directly from node_modules
  for (const mount of VENDOR_MOUNTS) {
    if (pathname.startsWith(mount.prefix)) {
      const rel = pathname.slice(mount.prefix.length);
      const target = safeResolve(mount.dir, rel);
      if (target && fs.existsSync(target) && fs.statSync(target).isFile()) {
        sendFile(res, target, { method: req.method, cacheControl: 'public, max-age=3600' });
        return;
      }
      res.status(404).send('Not Found');
      return;
    }
  }

  // Reject private/sensitive paths
  if (pathname.split('/').some(part => part.startsWith('.')) ||
      /^\/(api|server|scripts|tests|doc|engines\/rust|node_modules|dist)(\/|$)/.test(pathname) ||
      /^\/(package(-lock)?\.json|bun\.lock)$/.test(pathname)) {
    res.status(403).send('Forbidden');
    return;
  }

  // Resolve static file under ROOT (or /fiches/* -> public/fiches/* to mirror dist/)
  let target = safeResolve(ROOT, pathname === '/' ? 'index.html' : pathname);
  if ((!target || !fs.existsSync(target)) && (pathname === '/fiches' || pathname.startsWith('/fiches/'))) {
    const ficheRel = pathname === '/fiches' || pathname === '/fiches/' ? 'index.html' : pathname.slice('/fiches/'.length);
    target = safeResolve(path.join(ROOT, 'public', 'fiches'), ficheRel);
    if (target && !fs.existsSync(target) && !path.extname(target) && fs.existsSync(`${target}.html`)) {
      target = `${target}.html`;
    }
  }
  if (target && fs.existsSync(target) && fs.statSync(target).isDirectory()) {
    target = path.join(target, 'index.html');
  }

  if (target && fs.existsSync(target) && fs.statSync(target).isFile()) {
    const ext = path.extname(target).toLowerCase();
    const isImmutable = ext === '.wasm' || ext === '.woff2' || ext === '.woff';
    const cacheControl = isImmutable ? 'public, max-age=3600' : 'no-cache';
    sendFile(res, target, { method: req.method, cacheControl, ifNoneMatch: req.headers['if-none-match'] });
    return;
  }

  // Fallback for missing favicon / PWA icon PNGs omitted during import
  if (/^\/public\/(favicon|icon-|logo)/.test(pathname) && fs.existsSync(FALLBACK_ICON)) {
    sendFile(res, FALLBACK_ICON, { method: req.method, cacheControl: 'public, max-age=3600' });
    return;
  }

  // SPA fallback for HTML navigations vs 404 for missing assets/data
  const acceptsHtml = (req.headers.accept || '').includes('text/html');
  const notFoundPage = path.join(ROOT, '404.html');
  if (acceptsHtml && !path.extname(pathname) && fs.existsSync(notFoundPage)) {
    sendFile(res, notFoundPage, { method: req.method, status: 404, cacheControl: 'no-store' });
    return;
  }

  res.status(404).send('Not Found');
}

export function createMathixServer() {
  return http.createServer(handleRequest);
}

if (process.argv[1] && path.resolve(process.argv[1]) === __filename) {
  createMathixServer().listen(PORT, HOST, () => {
    console.log(`[mathix] server listening on http://${HOST}:${PORT}`);
  });
}
