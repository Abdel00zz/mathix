// Mathix Service Worker — App Shell hors ligne, packs par classe et rappels natifs.
const SW_VERSION = 'mathix-v4-b68f995523';
const SHELL_CACHE = 'mathix-shell-v4';
const ASSET_CACHE = 'mathix-assets-v4';
const PACK_CACHE = 'mathix-packs-v2';
const NUDGE_CACHE = 'mx-nudge-v1';
const META_KEY = '/__mx_pack_meta__';

const VERSIONED_SHELL_ASSETS = [
  'assets/min/host.min.js?v=b4fbdf6f72',
  'assets/min/app.min.css?v=b68f995523',
  'engines/mathix_app.wasm?v=9a6805cd2c',
];

const SHELL_URLS = [
  '/',
  '/index.html',
  '/manifest.webmanifest?v=20261219b',
  '/public/icon-192.png',
  '/public/icon-512.png',
  '/public/apple-touch-icon.png',
  '/public/notif-badge-96.png',
  '/public/brand/mark-ink.png',
  '/public/brand/mark-alpha.png',
  '/public/brand/mark-dot.png',
  '/vendor/katex/katex.min.css',
  '/vendor/katex/katex.min.js',
  '/assets/min/app.min.css?v=b68f995523',
  '/assets/min/host.min.js?v=b4fbdf6f72',
  '/assets/min/fleck-worklet.js?v=c97d7e2f3c',
  '/engines/mathix_app.wasm?v=9a6805cd2c',
  '/public/data/manifest.json',
  '/public/data/consignes.json',
];

const PACK_CONCURRENCY = 6;
const PACK_STALE_MS = 24 * 3600 * 1000;

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(SHELL_CACHE)
      .then((cache) => Promise.allSettled(SHELL_URLS.map((u) => cache.add(u))))
      .finally(() => self.skipWaiting()),
  );
});

self.addEventListener('activate', (event) => {
  // Préserve impérativement NUDGE_CACHE (mx-nudge-v1) afin de ne jamais perdre les rappels planifiés.
  const keep = new Set([SHELL_CACHE, ASSET_CACHE, PACK_CACHE, NUDGE_CACHE]);
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(keys.filter((k) => !keep.has(k)).map((k) => caches.delete(k))))
      .then(() => self.clients.claim())
      .then(() => broadcast({ type: 'SW_ACTIVATED', version: SW_VERSION, assets: VERSIONED_SHELL_ASSETS })),
  );
});

/* ── Utilitaires cache & diffusion ──────────────────────────────────────── */

async function broadcast(msg) {
  const clients = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
  for (const c of clients) c.postMessage(msg);
}

async function matchAnyCache(req) {
  const exact = await caches.match(req);
  if (exact) return exact;
  return caches.match(req, { ignoreSearch: true });
}

function toPublicDataUrl(raw) {
  if (typeof raw !== 'string') return '';
  const clean = raw.trim().replace(/^\.?\//, '');
  if (!clean) return '';
  if (clean.startsWith('public/')) return `/${clean}`;
  if (clean.startsWith('data/')) return `/public/${clean}`;
  return `/${clean}`;
}

function collectPathsFromEntries(list, targetSet) {
  if (!Array.isArray(list)) return;
  for (const item of list) {
    if (!item || typeof item !== 'object') continue;
    const u = toPublicDataUrl(item.path || item.url || item.file);
    if (u && /\.json(\?.*)?$/i.test(u)) targetSet.add(u);
  }
}

/* ── Packs hors ligne par classe ────────────────────────────────────────── */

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
    await cache.put(
      META_KEY,
      new Response(JSON.stringify(state), { headers: { 'Content-Type': 'application/json' } }),
    );
  } catch {}
}

async function fetchAndCacheJson(cache, url) {
  try {
    const resp = await fetch(url);
    if (!resp.ok) return { ok: false, status: resp.status, data: null, bytes: 0 };
    const buf = await resp.clone().arrayBuffer();
    await cache.put(url, resp);
    const text = new TextDecoder().decode(buf);
    let data = null;
    try { data = JSON.parse(text); } catch {}
    return { ok: true, status: resp.status, data, bytes: buf.byteLength };
  } catch {
    return { ok: false, status: 0, data: null, bytes: 0 };
  }
}

const activePackJobs = new Map();

async function cacheClassPack(classId, { silent = false } = {}) {
  if (!classId) return;
  if (activePackJobs.has(classId)) return activePackJobs.get(classId);

  const job = (async () => {
    const cache = await caches.open(PACK_CACHE);
    const fetched = new Set();
    const contentUrls = new Set();
    const manifestUrls = new Set();
    let cachedFiles = 0;
    let failed = 0;
    let bytes = 0;

    // 1. Métadonnées globales + manifeste de classe
    for (const coreUrl of ['/public/data/manifest.json', '/public/data/consignes.json']) {
      fetched.add(coreUrl);
      const r = await fetchAndCacheJson(cache, coreUrl);
      if (r.ok) { cachedFiles += 1; bytes += r.bytes; }
    }

    const clsUrl = `/public/data/classes/${encodeURIComponent(classId)}.json`;
    fetched.add(clsUrl);
    const clsRes = await fetchAndCacheJson(cache, clsUrl);
    if (!clsRes.ok || !clsRes.data) {
      failed += 1;
    } else {
      cachedFiles += 1;
      bytes += clsRes.bytes;
      const chapters = Array.isArray(clsRes.data.chapters) ? clsRes.data.chapters : [];
      for (const ch of chapters) {
        const slug = ch?.slug || ch?.id;
        const mUrl = toPublicDataUrl(ch?.manifestPath || ch?.manifest)
          || (slug ? `/public/data/${classId}/${slug}/manifest.json` : '');
        if (mUrl) manifestUrls.add(mUrl);
        collectPathsFromEntries(ch?.revisions, contentUrls);
        collectPathsFromEntries(ch?.quizzes, contentUrls);
        collectPathsFromEntries(ch?.exercises, contentUrls);
      }
    }

    // 2. Index optionnels de la classe (Examens nationaux, Cadre référentiel, Problèmes)
    const optionalIndices = [
      `/public/data/${classId}/examen/cadre_referentiel.json`,
      `/public/data/${classId}/examen/index.json`,
      `/public/data/${classId}/problemes/index.json`,
    ];
    for (const optUrl of optionalIndices) {
      fetched.add(optUrl);
      const r = await fetchAndCacheJson(cache, optUrl);
      if (r.ok) {
        cachedFiles += 1;
        bytes += r.bytes;
        if (r.data) {
          collectPathsFromEntries(r.data.examens, contentUrls);
          collectPathsFromEntries(r.data.problemes, contentUrls);
        }
      }
    }

    // 3. Manifestes de chaque chapitre -> découverte de toutes les fiches, exercices et quiz
    const mList = [...manifestUrls].filter((u) => !fetched.has(u));
    for (let i = 0; i < mList.length; i += PACK_CONCURRENCY) {
      const slice = mList.slice(i, i + PACK_CONCURRENCY);
      const results = await Promise.all(slice.map(async (u) => {
        fetched.add(u);
        return fetchAndCacheJson(cache, u);
      }));
      for (const r of results) {
        if (r.ok) {
          cachedFiles += 1;
          bytes += r.bytes;
          if (r.data) {
            collectPathsFromEntries(r.data.revisions, contentUrls);
            collectPathsFromEntries(r.data.lessons, contentUrls);
            collectPathsFromEntries(r.data.fiches, contentUrls);
            collectPathsFromEntries(r.data.exercises, contentUrls);
            collectPathsFromEntries(r.data.quizzes, contentUrls);
            collectPathsFromEntries(r.data.problemes, contentUrls);
          }
        } else if (r.status !== 404) {
          failed += 1;
        }
      }
    }

    // 4. Téléchargement par lots de tous les contenus découverts
    const list = [...contentUrls].filter((u) => !fetched.has(u));
    const total = list.length + cachedFiles;
    let done = cachedFiles;
    if (!silent) {
      await broadcast({ type: 'PACK_PROGRESS', classId, done, total });
    }

    for (let i = 0; i < list.length; i += PACK_CONCURRENCY) {
      const slice = list.slice(i, i + PACK_CONCURRENCY);
      const results = await Promise.all(slice.map(async (u) => {
        fetched.add(u);
        try {
          const resp = await fetch(u);
          if (resp.ok) {
            const buf = await resp.clone().arrayBuffer();
            await cache.put(u, resp);
            return { ok: true, bytes: buf.byteLength };
          }
          return { ok: false, status: resp.status, bytes: 0 };
        } catch {
          return { ok: false, status: 0, bytes: 0 };
        }
      }));
      for (const r of results) {
        if (r.ok) {
          cachedFiles += 1;
          bytes += r.bytes;
        } else if (r.status !== 404) {
          failed += 1;
        }
        done += 1;
      }
      if (!silent) {
        await broadcast({ type: 'PACK_PROGRESS', classId, done, total });
      }
    }

    const state = await readPackState();
    state[classId] = { at: Date.now(), files: cachedFiles, bytes };
    await writePackState(state);
    if (!silent) {
      await broadcast({ type: 'PACK_DONE', classId, ok: failed === 0, failed, files: cachedFiles, bytes });
    }
    await broadcast({ type: 'PACK_STATUS', state });
    return { ok: failed === 0, failed, files: cachedFiles, bytes };
  })().finally(() => {
    activePackJobs.delete(classId);
  });

  activePackJobs.set(classId, job);
  return job;
}

async function refreshSavedPacks({ force = false } = {}) {
  const state = await readPackState();
  const now = Date.now();
  for (const [cid, info] of Object.entries(state)) {
    if (force || !info?.at || now - info.at > PACK_STALE_MS) {
      await cacheClassPack(cid, { silent: true }).catch(() => {});
    }
  }
  const nextState = await readPackState();
  await broadcast({ type: 'PACK_STATUS', state: nextState });
}

/* ── Rappels d'étude natifs (mx-nudge-v1) ───────────────────────────────── */

function localDateKey(d = new Date()) {
  const y = d.getFullYear();
  const m = String(d.getMonth() + 1).padStart(2, '0');
  const day = String(d.getDate()).padStart(2, '0');
  return `${y}-${m}-${day}`;
}

function isInNudgeWindow(winName, d = new Date()) {
  const mins = d.getHours() * 60 + d.getMinutes();
  if (winName === 'matin') return mins >= 390 && mins <= 540;      // 06:30 – 09:00
  if (winName === 'soir') return mins >= 1140 && mins <= 1320;     // 19:00 – 22:00
  return mins >= 960 && mins <= 1230;                              // apres : 16:00 – 20:30
}

async function checkAndDispatchNudge({ force = false } = {}) {
  try {
    const cache = await caches.open(NUDGE_CACHE);
    const planKey = new URL('__mx/nudge-plan.json', self.registration.scope).href;
    const sentKey = new URL('__mx/nudge-sent.json', self.registration.scope).href;

    const planResp = await cache.match(planKey);
    if (!planResp) return { sent: false, reason: 'no-plan' };
    const rec = await planResp.json();
    if (!rec?.enabled || !Array.isArray(rec.candidates) || !rec.candidates.length) {
      return { sent: false, reason: 'disabled-or-empty' };
    }

    const nowDate = new Date();
    const now = nowDate.getTime();
    if (!force && !isInNudgeWindow(rec.window || 'apres', nowDate)) {
      return { sent: false, reason: 'outside-window' };
    }

    // Ne dérange jamais un élève déjà actif sur Mathix au premier plan.
    if (!force) {
      const wins = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
      if (wins.some((w) => w.visibilityState === 'visible')) {
        return { sent: false, reason: 'app-visible' };
      }
    }

    let sentLog = { lastDay: '', lastAt: 0, byKind: {} };
    try {
      const sResp = await cache.match(sentKey);
      if (sResp) sentLog = { ...sentLog, ...(await sResp.json()) };
    } catch {}

    const today = localDateKey(nowDate);
    if (!force && sentLog.lastDay === today) {
      return { sent: false, reason: 'already-sent-today' };
    }

    // Sélectionne le premier candidat éligible (respect de notBefore & cooldownH).
    const candidate = rec.candidates.find((c) => {
      if (!c || !c.title) return false;
      const nb = Number(c.notBefore || 0);
      const nbMs = nb > 0 && nb < 1e12 ? nb * 1000 : nb;
      if (!force && nbMs > now) return false;
      const kindKey = String(c.id || c.kind || c.title);
      const cooldownMs = Math.max(0, Number(c.cooldownH || 0)) * 3600 * 1000;
      const lastKindAt = Number(sentLog.byKind?.[kindKey] || 0);
      if (!force && cooldownMs > 0 && lastKindAt > 0 && now - lastKindAt < cooldownMs) {
        return false;
      }
      return true;
    });

    if (!candidate) return { sent: false, reason: 'no-eligible-candidate' };

    const kindKey = String(candidate.id || candidate.kind || 'mathix-nudge');
    const cleanTitle = String(candidate.title || 'Mathix').slice(0, 120);
    const cleanBody = String(candidate.body || '').slice(0, 240);
    const cleanUrl = String(candidate.url || './');

    await self.registration.showNotification(cleanTitle, {
      body: cleanBody,
      icon: '/public/icon-192.png',
      badge: '/public/notif-badge-96.png',
      vibrate: [120, 40, 120],
      silent: false,
      tag: `mx-nudge-${kindKey}`,
      renotify: false,
      data: { url: cleanUrl, kind: kindKey },
    });

    sentLog.lastDay = today;
    sentLog.lastAt = now;
    sentLog.byKind = { ...(sentLog.byKind || {}), [kindKey]: now };
    await cache.put(
      sentKey,
      new Response(JSON.stringify(sentLog), { headers: { 'Content-Type': 'application/json' } }),
    );
    return { sent: true, kind: kindKey };
  } catch (err) {
    return { sent: false, reason: String(err?.message || 'error') };
  }
}

/* ── Événements SW : messages, sync périodique, push, clic notification ─── */

self.addEventListener('message', (event) => {
  const data = event.data || {};
  const port = event.ports && event.ports[0];

  if (data.type === 'SKIP_WAITING') {
    self.skipWaiting();
  } else if (data.type === 'UPDATE_STATUS') {
    port?.postMessage({ version: SW_VERSION, assets: VERSIONED_SHELL_ASSETS });
  } else if (data.type === 'UPDATE_PREPARE') {
    event.waitUntil(
      caches.open(SHELL_CACHE)
        .then((cache) => Promise.all(VERSIONED_SHELL_ASSETS.map((a) => cache.match(`/${a}`))))
        .then((hits) => {
          const ready = hits.every(Boolean);
          port?.postMessage({ version: SW_VERSION, ready, assets: VERSIONED_SHELL_ASSETS });
        })
        .catch(() => port?.postMessage({ version: SW_VERSION, ready: false, assets: VERSIONED_SHELL_ASSETS })),
    );
  } else if (data.type === 'PACK_STATUS') {
    event.waitUntil(readPackState().then((state) => broadcast({ type: 'PACK_STATUS', state })));
  } else if (data.type === 'CACHE_PACK' && data.classId) {
    event.waitUntil(cacheClassPack(String(data.classId)));
  } else if (data.type === 'PACK_CHECK') {
    event.waitUntil(refreshSavedPacks({ force: false }));
  } else if (data.type === 'NUDGE_CHECK') {
    event.waitUntil(
      checkAndDispatchNudge({ force: Boolean(data.force) }).then((res) => {
        port?.postMessage(res);
      }),
    );
  }
});

self.addEventListener('periodicsync', (event) => {
  if (event.tag === 'mx-nudge') {
    event.waitUntil(checkAndDispatchNudge());
  } else if (event.tag === 'mx-packs') {
    event.waitUntil(refreshSavedPacks({ force: true }));
  }
});

self.addEventListener('push', (event) => {
  let payload = { title: 'Mathix', body: '', url: './', tag: 'mathix-push' };
  try {
    if (event.data) {
      const parsed = event.data.json();
      if (parsed && typeof parsed === 'object') payload = { ...payload, ...parsed };
    }
  } catch {
    try {
      const txt = event.data?.text();
      if (txt) payload.body = txt;
    } catch {}
  }
  event.waitUntil(
    self.registration.showNotification(String(payload.title || 'Mathix').slice(0, 120), {
      body: String(payload.body || '').slice(0, 240),
      icon: '/public/icon-192.png',
      badge: '/public/notif-badge-96.png',
      vibrate: [120, 40, 120],
      tag: String(payload.tag || 'mathix-push'),
      data: { url: String(payload.url || './') },
    }),
  );
});

self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  const rawUrl = String(event.notification?.data?.url || './').trim() || './';
  const targetUrl = new URL(rawUrl, self.registration.scope).href;

  event.waitUntil((async () => {
    const clients = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
    const existing = clients.find((c) => c.url && new URL(c.url).origin === self.location.origin);
    if (existing) {
      await existing.focus().catch(() => {});
      if (rawUrl.startsWith('#')) {
        existing.postMessage({ type: 'OPEN_HASH', hash: rawUrl });
      } else {
        const parsed = new URL(targetUrl);
        if (parsed.hash) existing.postMessage({ type: 'OPEN_HASH', hash: parsed.hash });
      }
      return;
    }
    if (self.clients.openWindow) {
      await self.clients.openWindow(targetUrl).catch(() => {});
    }
  })());
});

/* ── Stratégie réseau & hors ligne ──────────────────────────────────────── */

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;
  const url = new URL(req.url);

  // Polices Google Fonts : cache persistant pour une typographie fidèle hors ligne.
  if (url.origin === 'https://fonts.googleapis.com' || url.origin === 'https://fonts.gstatic.com') {
    event.respondWith(
      caches.match(req).then((hit) => {
        const net = fetch(req).then((resp) => {
          if (resp.ok || resp.type === 'opaque') {
            const copy = resp.clone();
            caches.open(ASSET_CACHE).then((c) => c.put(req, copy)).catch(() => {});
          }
          return resp;
        }).catch(() => hit);
        return hit || net;
      }),
    );
    return;
  }

  if (url.origin !== self.location.origin) return;
  if (url.pathname.startsWith('/api/')) return;

  // Navigation HTML : réseau d'abord avec repli instantané sur la coque hors ligne.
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
        .catch(async () => (await caches.match('/index.html')) || (await caches.match('/'))),
    );
    return;
  }

  // Ressources immuables (WASM, polices, icônes, SVG) : cache d'abord puis réseau.
  if (/\.(wasm|woff2?|ttf|png|webp|ico|svg)$/i.test(url.pathname)) {
    event.respondWith(
      matchAnyCache(req).then((hit) => {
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

  // Données pédagogiques (/public/data/...) : réseau avec repli immédiat sur PACK_CACHE / ASSET_CACHE.
  if (url.pathname.startsWith('/public/data/')) {
    event.respondWith(
      fetch(req)
        .then((resp) => {
          if (resp.ok) {
            const copy = resp.clone();
            caches.open(PACK_CACHE).then((c) => c.put(url.pathname, copy)).catch(() => {});
          }
          return resp;
        })
        .catch(() => matchAnyCache(req)),
    );
    return;
  }

  // CSS, JS, manifeste : réseau d'abord avec repli cache (tolérant aux paramètres ?v=).
  event.respondWith(
    fetch(req)
      .then((resp) => {
        if (resp.ok) {
          const copy = resp.clone();
          caches.open(ASSET_CACHE).then((c) => c.put(req, copy)).catch(() => {});
        }
        return resp;
      })
      .catch(() => matchAnyCache(req)),
  );
});
