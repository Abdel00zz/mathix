/**
 * sw.js — Service Worker offline-first de la PWA Mathix (espace élève).
 *
 * Caches (séparés pour qu'une mise à jour de l'app n'efface jamais le contenu téléchargé) :
 *   • mx-shell-<version> : coque applicative (HTML, CSS, JS, WASM élève, KaTeX). Remplacé à chaque build.
 *   • mx-data-v1         : contenu pédagogique (JSON, figures) + packs hors ligne par classe. Persistant.
 *   • mx-fonts-v1        : polices Google Fonts (CSS + woff2). Persistant.
 *   • mx-runtime-v1      : images et fiches statiques visitées. Persistant, borné (LRU approximatif).
 *
 * Stratégies :
 *   • Navigation app (/, /index.html)  : réseau avec délai max → coque en cache (jamais écrasée par une autre page).
 *   • Fiches statiques (/fiches/…)     : réseau → cache de l'URL elle-même.
 *   • Données JSON                      : réseau avec délai max (3,5 s) → cache ; le cache est toujours rafraîchi.
 *   • Bundles CSS/JS/WASM               : réseau → cache (tolère ?v=…).
 *   • Polices, images                   : stale-while-revalidate.
 *   • /api/* et /admin/*                : réseau pur (jamais mis en cache).
 *
 * Messages (page → SW) : skipWaiting, SHOW_NOTIFICATION, CACHE_PACK, DELETE_PACK, PACK_STATUS.
 * Messages (SW → page) : SW_ACTIVATED, PACK_PROGRESS, PACK_DONE, PACK_STATUS, OUTBOX_FLUSHED.
 */
// Remplacé automatiquement par scripts/build.mjs (empreinte des fichiers de la coque).
const SW_VERSION = '7b6b9e6517';

const SHELL_CACHE = `mx-shell-${SW_VERSION}`;
const DATA_CACHE = 'mx-data-v1';
const FONT_CACHE = 'mx-fonts-v1';
const RUNTIME_CACHE = 'mx-runtime-v1';
const KEEP_CACHES = new Set([SHELL_CACHE, DATA_CACHE, FONT_CACHE, RUNTIME_CACHE]);
const RUNTIME_MAX_ENTRIES = 250;
const DATA_TIMEOUT_MS = 3500;
const NAV_TIMEOUT_MS = 4000;
const PACKS_META_URL = new URL('./__mx/offline-packs-state.json', self.registration.scope).href;
const PACKS_INDEX_URL = new URL('./public/data/offline-packs.json', self.registration.scope).href;
const SHELL_URL = new URL('./index.html', self.registration.scope).href;

const KATEX_FONTS = [
  'AMS-Regular', 'Caligraphic-Bold', 'Caligraphic-Regular', 'Fraktur-Bold', 'Fraktur-Regular',
  'Main-Bold', 'Main-BoldItalic', 'Main-Italic', 'Main-Regular', 'Math-BoldItalic', 'Math-Italic',
  'SansSerif-Bold', 'SansSerif-Italic', 'SansSerif-Regular', 'Script-Regular', 'Size1-Regular',
  'Size2-Regular', 'Size3-Regular', 'Size4-Regular', 'Typewriter-Regular',
].map((n) => `./vendor/katex/fonts/KaTeX_${n}.woff2`);

const SHELL_ASSETS = [
  './',
  './index.html',
  './404.html',
  './manifest.webmanifest',
  './public/logo.png',
  './public/icon-192.png',
  './public/icon-maskable.svg',
  './public/favicon.svg',
  './assets/min/app.min.css',
  './assets/min/host.min.js',
  './assets/min/fleck-worklet.js',
  './vendor/katex/katex.min.css',
  './vendor/katex/katex.min.js',
  './engines/mathix_app.wasm',
  ...KATEX_FONTS,
];

// Contenu minimal toujours disponible hors ligne (choix de classe + index des packs).
const DATA_BOOTSTRAP = [
  './public/data/manifest.json',
  './public/data/offline-packs.json',
];

const scoped = (p) => new URL(p, self.registration.scope).href;

function withTimeout(promise, ms) {
  return new Promise((resolve, reject) => {
    const t = setTimeout(() => reject(new Error('timeout')), ms);
    promise.then((v) => { clearTimeout(t); resolve(v); }, (e) => { clearTimeout(t); reject(e); });
  });
}

async function matchIn(cacheName, req) {
  const cache = await caches.open(cacheName);
  return (await cache.match(req)) || (await cache.match(req, { ignoreSearch: true }));
}

async function matchAny(req) {
  return (await caches.match(req)) || (await caches.match(req, { ignoreSearch: true }));
}

async function putIn(cacheName, req, res) {
  if (!res || !(res.ok || res.type === 'opaque')) return;
  try {
    const cache = await caches.open(cacheName);
    await cache.put(req, res);
  } catch {
    // Quota dépassé : on libère le cache runtime (non essentiel) puis on abandonne silencieusement.
    await trimCache(RUNTIME_CACHE, Math.floor(RUNTIME_MAX_ENTRIES / 2)).catch(() => {});
  }
}

async function trimCache(cacheName, maxEntries) {
  const cache = await caches.open(cacheName);
  const keys = await cache.keys();
  for (let i = 0; i < keys.length - maxEntries; i++) await cache.delete(keys[i]);
}

/* ── Cycle de vie ──────────────────────────────────────────────────────── */

self.addEventListener('install', (event) => {
  event.waitUntil((async () => {
    const shell = await caches.open(SHELL_CACHE);
    // addAll est atomique : on précharge fichier par fichier pour tolérer un 404 isolé.
    await Promise.all(SHELL_ASSETS.map((u) => shell.add(new Request(u, { cache: 'reload' })).catch((err) => {
      console.warn('[Mathix SW] précache ignoré :', u, err?.message || err);
    })));
    const data = await caches.open(DATA_CACHE);
    await Promise.all(DATA_BOOTSTRAP.map((u) => data.add(new Request(u, { cache: 'reload' })).catch(() => {})));
    await self.skipWaiting();
  })());
});

self.addEventListener('activate', (event) => {
  event.waitUntil((async () => {
    const keys = await caches.keys();
    // Ne supprime que les anciennes coques et les caches hérités (mathix-pwa-v*) :
    // le contenu téléchargé (packs hors ligne) survit aux mises à jour.
    await Promise.all(keys.filter((k) => !KEEP_CACHES.has(k)).map((k) => caches.delete(k)));
    if (self.registration.navigationPreload) {
      await self.registration.navigationPreload.enable().catch(() => {});
    }
    await self.clients.claim();
    const clients = await self.clients.matchAll({ type: 'window' });
    for (const client of clients) client.postMessage({ type: 'SW_ACTIVATED', version: SW_VERSION });
  })());
});

/* ── Routage des requêtes ──────────────────────────────────────────────── */

function isAppShellPath(url) {
  const scopePath = new URL(self.registration.scope).pathname;
  return url.pathname === scopePath || url.pathname === `${scopePath}index.html`;
}

async function handleAppNavigation(event) {
  try {
    const preload = event.preloadResponse ? await event.preloadResponse : null;
    const res = preload || (await withTimeout(fetch(event.request), NAV_TIMEOUT_MS));
    if (res && res.ok) putIn(SHELL_CACHE, SHELL_URL, res.clone());
    return res;
  } catch {
    return (await matchAny(SHELL_URL)) || (await matchAny(scoped('./'))) || Response.error();
  }
}

async function handleOtherNavigation(event) {
  try {
    const res = await withTimeout(fetch(event.request), NAV_TIMEOUT_MS);
    if (res && res.ok) putIn(RUNTIME_CACHE, event.request, res.clone());
    return res;
  } catch {
    return (await matchAny(event.request))
      || (await matchAny(scoped('./404.html')))
      || Response.error();
  }
}

async function handleData(event) {
  const req = event.request;
  const network = fetch(req).then((res) => {
    if (res && res.ok) putIn(DATA_CACHE, req, res.clone());
    return res;
  });
  try {
    return await withTimeout(network, DATA_TIMEOUT_MS);
  } catch {
    const cached = await matchIn(DATA_CACHE, req) || await matchAny(req);
    if (cached) {
      // Le réseau continue en arrière-plan et rafraîchira le cache s'il finit par répondre.
      event.waitUntil(network.catch(() => {}));
      return cached;
    }
    try {
      return await network;
    } catch {
      return new Response(JSON.stringify({ ok: false, offline: true }), {
        status: 503,
        headers: { 'Content-Type': 'application/json' },
      });
    }
  }
}

async function handleBundle(req) {
  try {
    const res = await fetch(req);
    if (res && res.ok) putIn(SHELL_CACHE, req, res.clone());
    return res;
  } catch {
    return (await matchAny(req)) || new Response(null, { status: 503 });
  }
}

async function staleWhileRevalidate(event, cacheName) {
  const req = event.request;
  const cached = await matchIn(cacheName, req) || await matchAny(req);
  const network = fetch(req).then((res) => {
    if (res && (res.ok || res.type === 'opaque')) {
      putIn(cacheName, req, res.clone());
      if (cacheName === RUNTIME_CACHE) trimCache(RUNTIME_CACHE, RUNTIME_MAX_ENTRIES).catch(() => {});
    }
    return res;
  });
  if (cached) {
    event.waitUntil(network.catch(() => {}));
    return cached;
  }
  return network.catch(() => new Response(null, { status: 503 }));
}

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;
  const url = new URL(req.url);

  // Google Fonts : feuilles CSS et fichiers woff2 mis en cache pour l'usage hors ligne.
  if (url.origin === 'https://fonts.googleapis.com' || url.origin === 'https://fonts.gstatic.com') {
    event.respondWith(staleWhileRevalidate(event, FONT_CACHE));
    return;
  }
  if (url.origin !== self.location.origin) return;
  if (url.pathname.startsWith('/api/') || url.pathname.startsWith('/admin')) return;

  if (req.mode === 'navigate') {
    event.respondWith(isAppShellPath(url) ? handleAppNavigation(event) : handleOtherNavigation(event));
    return;
  }
  if (url.pathname.endsWith('.json')) {
    event.respondWith(handleData(event));
    return;
  }
  if (url.pathname.includes('/public/data/')) {
    event.respondWith(staleWhileRevalidate(event, DATA_CACHE));
    return;
  }
  if (/\.(?:css|js|mjs|wasm)$/.test(url.pathname)) {
    event.respondWith(handleBundle(req));
    return;
  }
  event.respondWith(staleWhileRevalidate(event, url.pathname.includes('/vendor/katex/') ? SHELL_CACHE : RUNTIME_CACHE));
});

/* ── Packs hors ligne par classe ───────────────────────────────────────── */

async function readPacksState() {
  const res = await matchIn(DATA_CACHE, PACKS_META_URL);
  if (!res) return {};
  try { return await res.json(); } catch { return {}; }
}

async function writePacksState(state) {
  const cache = await caches.open(DATA_CACHE);
  await cache.put(PACKS_META_URL, new Response(JSON.stringify(state), {
    headers: { 'Content-Type': 'application/json' },
  }));
}

async function loadPacksIndex() {
  try {
    const res = await fetch(PACKS_INDEX_URL, { cache: 'no-cache' });
    if (res.ok) {
      putIn(DATA_CACHE, PACKS_INDEX_URL, res.clone());
      return await res.json();
    }
  } catch {}
  const cached = await matchIn(DATA_CACHE, PACKS_INDEX_URL);
  return cached ? cached.json() : null;
}

async function broadcast(msg) {
  const clients = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
  for (const c of clients) c.postMessage(msg);
}

const activePacks = new Map();

async function cachePack(classId) {
  if (activePacks.has(classId)) return activePacks.get(classId);
  const job = (async () => {
    const index = await loadPacksIndex();
    const pack = index?.classes?.[classId];
    if (!pack) {
      await broadcast({ type: 'PACK_DONE', classId, ok: false, error: 'unknown-class' });
      return;
    }
    const files = [...(index.common?.files || []), ...pack.files];
    const cache = await caches.open(DATA_CACHE);
    let done = 0;
    let failed = 0;
    const queue = files.slice();
    const worker = async () => {
      while (queue.length) {
        const rel = queue.shift();
        const url = scoped(`./${rel}`);
        try {
          const res = await fetch(url, { cache: 'no-cache' });
          if (res.ok) await cache.put(url, res);
          else failed++;
        } catch {
          failed++;
        }
        done++;
        if (done % 8 === 0 || done === files.length) {
          broadcast({ type: 'PACK_PROGRESS', classId, done, total: files.length });
        }
      }
    };
    await Promise.all(Array.from({ length: 6 }, worker));
    const state = await readPacksState();
    state[classId] = {
      version: pack.version,
      bytes: pack.bytes,
      files: files.length,
      failed,
      savedAt: Date.now(),
    };
    await writePacksState(state);
    await broadcast({ type: 'PACK_DONE', classId, ok: failed === 0, failed, total: files.length, bytes: pack.bytes });
  })().finally(() => activePacks.delete(classId));
  activePacks.set(classId, job);
  return job;
}

async function deletePack(classId) {
  const index = await loadPacksIndex();
  const pack = index?.classes?.[classId];
  if (pack) {
    const cache = await caches.open(DATA_CACHE);
    await Promise.all(pack.files.map((rel) => cache.delete(scoped(`./${rel}`))));
  }
  const state = await readPacksState();
  delete state[classId];
  await writePacksState(state);
  await broadcast({ type: 'PACK_STATUS', state, index: index ? summarizeIndex(index) : null });
}

function summarizeIndex(index) {
  const out = {};
  for (const [cid, p] of Object.entries(index.classes || {})) out[cid] = { version: p.version, bytes: p.bytes, files: p.files.length };
  return out;
}

// Rafraîchit en arrière-plan les packs dont le contenu a changé depuis le téléchargement.
async function refreshStalePacks() {
  const state = await readPacksState();
  const ids = Object.keys(state);
  if (!ids.length) return;
  const index = await loadPacksIndex();
  if (!index) return;
  for (const cid of ids) {
    const p = index.classes?.[cid];
    if (p && p.version !== state[cid].version) await cachePack(cid);
  }
}

/* ── File d'envoi hors ligne (Background Sync) ────────────────────────── */
// Les écritures en attente sont déposées par la page dans IndexedDB (`mathix-offline` / `outbox`).
// Seules les entrées « appareil anonyme » (sans jeton) peuvent être rejouées par le SW :
// les autres attendent la prochaine ouverture de l'app (le jeton ne vit qu'en mémoire page).

function idbOpen() {
  return new Promise((resolve, reject) => {
    const r = indexedDB.open('mathix-offline', 1);
    r.onupgradeneeded = () => {
      if (!r.result.objectStoreNames.contains('outbox')) r.result.createObjectStore('outbox');
    };
    r.onsuccess = () => resolve(r.result);
    r.onerror = () => reject(r.error);
  });
}

async function idbGet(key) {
  const db = await idbOpen();
  return new Promise((resolve) => {
    const tx = db.transaction('outbox', 'readonly');
    const q = tx.objectStore('outbox').get(key);
    q.onsuccess = () => resolve(q.result || null);
    q.onerror = () => resolve(null);
  });
}

async function idbDelete(key, expectedSeq) {
  const db = await idbOpen();
  return new Promise((resolve) => {
    const tx = db.transaction('outbox', 'readwrite');
    const store = tx.objectStore('outbox');
    const q = store.get(key);
    q.onsuccess = () => {
      // Ne supprime que si la page n'a rien ajouté entre-temps.
      if (q.result && q.result.seq === expectedSeq) store.delete(key);
    };
    tx.oncomplete = () => resolve(true);
    tx.onerror = () => resolve(false);
  });
}

async function flushOutboxFromSW() {
  const entry = await idbGet('student');
  if (!entry || !entry.anonymous || !entry.body) return;
  const res = await fetch(scoped('./api/sync'), {
    method: 'POST',
    headers: { 'Content-Type': 'application/json' },
    body: JSON.stringify(entry.body),
  });
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  await idbDelete('student', entry.seq);
  await broadcast({ type: 'OUTBOX_FLUSHED' });
}

self.addEventListener('sync', (event) => {
  if (event.tag === 'mx-outbox') event.waitUntil(flushOutboxFromSW());
  if (event.tag === 'mx-packs') event.waitUntil(refreshStalePacks());
});

self.addEventListener('periodicsync', (event) => {
  if (event.tag === 'mx-packs') event.waitUntil(refreshStalePacks());
});

/* ── Messages page → SW ────────────────────────────────────────────────── */

self.addEventListener('message', (event) => {
  const d = event.data || {};
  if (d.action === 'skipWaiting') {
    self.skipWaiting();
    return;
  }
  if (d.type === 'CACHE_PACK' && typeof d.classId === 'string') {
    event.waitUntil(cachePack(d.classId));
    return;
  }
  if (d.type === 'DELETE_PACK' && typeof d.classId === 'string') {
    event.waitUntil(deletePack(d.classId));
    return;
  }
  if (d.type === 'PACK_STATUS') {
    event.waitUntil((async () => {
      const [state, index] = await Promise.all([readPacksState(), loadPacksIndex()]);
      event.source?.postMessage({ type: 'PACK_STATUS', state, index: index ? summarizeIndex(index) : null });
      refreshStalePacks().catch(() => {});
    })());
    return;
  }
  if (d.type === 'SHOW_NOTIFICATION') {
    const p = d.payload || {};
    event.waitUntil(
      self.registration.showNotification(String(p.title || 'Mathix').slice(0, 120), {
        body: String(p.body || '').slice(0, 240),
        icon: './public/icon-192.png',
        badge: './public/icon-192.png',
        vibrate: [120, 40, 120],
        tag: String(p.tag || p.id || 'mathix-alert'),
        renotify: true,
        data: { url: String(p.url || './') },
      }).catch(() => {})
    );
  }
});

/* ── Notifications push ────────────────────────────────────────────────── */

self.addEventListener('push', (event) => {
  let payload = { title: 'Mathix', body: 'Nouvelle mise à jour disponible.', url: './', tag: 'mathix-push' };
  if (event.data) {
    try {
      const parsed = event.data.json();
      if (parsed && typeof parsed === 'object') {
        payload = {
          title: String(parsed.title || 'Mathix').slice(0, 120),
          body: String(parsed.body || parsed.message || '').slice(0, 240),
          url: String(parsed.url || parsed.hash || './'),
          tag: String(parsed.tag || parsed.id || 'mathix-push'),
        };
      }
    } catch {
      const txt = event.data.text?.();
      if (txt) payload.body = String(txt).slice(0, 240);
    }
  }
  event.waitUntil(
    self.registration.showNotification(payload.title, {
      body: payload.body,
      icon: './public/icon-192.png',
      badge: './public/icon-192.png',
      vibrate: [120, 40, 120],
      tag: payload.tag,
      renotify: true,
      data: { url: payload.url },
    })
  );
});

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  const rawTarget = String(event.notification?.data?.url || './').trim() || './';
  const hashOnly = rawTarget.startsWith('#') ? rawTarget : '';
  const targetUrl = new URL(hashOnly ? `./${hashOnly}` : rawTarget, self.registration.scope).href;

  event.waitUntil(
    self.clients.matchAll({ type: 'window', includeUncontrolled: true }).then((windowClients) => {
      for (const client of windowClients) {
        if (client.url.startsWith(self.location.origin) && !client.url.includes('/admin')) {
          if (hashOnly) {
            client.postMessage({ type: 'OPEN_HASH', hash: hashOnly });
          } else if (typeof client.navigate === 'function' && client.url !== targetUrl) {
            client.navigate(targetUrl).catch(() => {});
          }
          return client.focus();
        }
      }
      return self.clients.openWindow ? self.clients.openWindow(targetUrl) : undefined;
    })
  );
});
