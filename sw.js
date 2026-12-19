// Mathix Service Worker — App Shell hors ligne, cache intelligent et packs par classe.
const SHELL_CACHE = 'mathix-shell-v3';
const ASSET_CACHE = 'mathix-assets-v3';
const PACK_CACHE = 'mathix-packs-v1';
const META_KEY = '/__mx_pack_meta__';

const SHELL_URLS = [
  '/',
  '/index.html',
  '/manifest.webmanifest',
  '/public/icon-192.png',
  '/public/icon-512.png',
  '/public/apple-touch-icon.png',
  '/vendor/katex/katex.min.css',
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(SHELL_CACHE)
      .then((cache) => Promise.allSettled(SHELL_URLS.map((u) => cache.add(u))))
      .finally(() => self.skipWaiting()),
  );
});

self.addEventListener('activate', (event) => {
  const keep = new Set([SHELL_CACHE, ASSET_CACHE, PACK_CACHE]);
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => !keep.has(k)).map((k) => caches.delete(k))))
      .then(() => self.clients.claim()),
  );
});

async function readPackState() {
  try {
    const cache = await caches.open(PACK_CACHE);
    const resp = await cache.match(META_KEY);
    return resp ? await resp.json() : {};
  } catch {
    return {};
  }
}

async function writePackState(state) {
  try {
    const cache = await caches.open(PACK_CACHE);
    await cache.put(META_KEY, new Response(JSON.stringify(state), { headers: { 'Content-Type': 'application/json' } }));
  } catch {}
}

async function broadcast(msg) {
  const clients = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
  for (const c of clients) c.postMessage(msg);
}

async function cacheClassPack(classId) {
  if (!classId) return;
  const cache = await caches.open(PACK_CACHE);
  const urls = new Set([`/public/data/manifest.json`, `/public/data/classes/${classId}.json`]);
  try {
    const clsResp = await fetch(`/public/data/classes/${classId}.json`);
    if (clsResp.ok) {
      await cache.put(`/public/data/classes/${classId}.json`, clsResp.clone());
      const clsData = await clsResp.json();
      const chapters = Array.isArray(clsData?.chapters) ? clsData.chapters : [];
      for (const ch of chapters) {
        const slug = ch?.slug || ch?.id;
        if (slug) urls.add(`/public/data/${classId}/${slug}/manifest.json`);
        if (typeof ch?.manifest === 'string') urls.add(ch.manifest.startsWith('/') ? ch.manifest : `/${ch.manifest}`);
      }
    }
  } catch {}

  const list = [...urls];
  let done = 0;
  let failed = 0;
  let bytes = 0;
  for (const url of list) {
    try {
      const resp = await fetch(url);
      if (resp.ok) {
        const buf = await resp.clone().arrayBuffer();
        bytes += buf.byteLength;
        await cache.put(url, resp);
      } else {
        failed += 1;
      }
    } catch {
      failed += 1;
    }
    done += 1;
    await broadcast({ type: 'PACK_PROGRESS', classId, done, total: list.length });
  }
  const state = await readPackState();
  state[classId] = { at: Date.now(), files: done - failed, bytes };
  await writePackState(state);
  await broadcast({ type: 'PACK_DONE', classId, ok: failed === 0, failed });
  await broadcast({ type: 'PACK_STATUS', state });
}

self.addEventListener('message', (event) => {
  const data = event.data || {};
  if (data.type === 'SKIP_WAITING') {
    self.skipWaiting();
  } else if (data.type === 'PACK_STATUS') {
    event.waitUntil(readPackState().then((state) => broadcast({ type: 'PACK_STATUS', state })));
  } else if (data.type === 'CACHE_PACK' && data.classId) {
    event.waitUntil(cacheClassPack(String(data.classId)));
  } else if (data.type === 'PACK_CHECK') {
    event.waitUntil(readPackState().then((state) => broadcast({ type: 'PACK_STATUS', state })));
  }
});

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;
  const url = new URL(req.url);
  if (url.origin !== self.location.origin) return;
  if (url.pathname.startsWith('/api/')) return;

  // Navigation HTML : réseau d'abord avec repli instantané sur le cache hors ligne.
  if (req.mode === 'navigate') {
    event.respondWith(
      fetch(req)
        .then((resp) => {
          if (resp.ok) {
            const copy = resp.clone();
            caches.open(SHELL_CACHE).then((c) => c.put('/index.html', copy)).catch(() => {});
          }
          return resp;
        })
        .catch(() => caches.match('/index.html')),
    );
    return;
  }

  // Ressources immuables (WASM, polices, icônes) : cache d'abord puis réseau.
  if (/\.(wasm|woff2?|png|webp|ico)$/i.test(url.pathname)) {
    event.respondWith(
      caches.match(req).then((hit) => {
        if (hit) return hit;
        return fetch(req).then((resp) => {
          if (resp.ok) {
            const copy = resp.clone();
            caches.open(ASSET_CACHE).then((c) => c.put(req, copy)).catch(() => {});
          }
          return resp;
        });
      }),
    );
    return;
  }

  // CSS, JS, JSON : réseau avec repli cache (données et styles toujours à jour).
  event.respondWith(
    fetch(req)
      .then((resp) => {
        if (resp.ok) {
          const copy = resp.clone();
          caches.open(ASSET_CACHE).then((c) => c.put(req, copy)).catch(() => {});
        }
        return resp;
      })
      .catch(() => caches.match(req)),
  );
});
