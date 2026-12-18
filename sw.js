// sw.js — Service Worker de Mathix.
//   • Coque (HTML, JS, CSS, WASM, polices KaTeX, icônes) : précachée dès l'installation, pour
//     que l'application s'ouvre hors ligne dès la première visite. `SW_VERSION` (empreinte de
//     la coque) et `BUILD_ASSETS` (URL versionnées lues dans index.html) sont écrits au build
//     par scripts/build.mjs : un nouveau déploiement crée un nouveau cache, ne retélécharge
//     que les fichiers dont l'URL a changé et supprime l'ancien cache.
//   • Fichiers versionnés (`?v=`) et KaTeX : servis depuis le cache (immuables).
//   • Pages et coque non versionnée : réseau d'abord, copie locale si le réseau échoue ou
//     traîne (connexion faible) ; préchargement de navigation activé.
//   • Contenu éditorial (public/data) : réseau d'abord, donc une modification déployée est vue
//     au chargement suivant ; copie locale si hors ligne. Les derniers contenus consultés
//     restent lisibles hors ligne, même sans pack installé.
//   • Packs hors ligne par classe (public/data/offline-packs.json) : téléchargés à la demande
//     (`CACHE_PACK`), puis re-téléchargés automatiquement dès que la `version` d'un pack
//     installé change, c'est-à-dire dès qu'un fichier JSON de la classe a été modifié.
//   • Polices Google : copie locale renouvelée en arrière-plan.

const SW_VERSION = 'f1bf61d0aa';
const SHELL_CACHE = `mx-shell-${SW_VERSION}`;
const PACK_CACHE = 'mx-packs-v1';
const RECENT_CACHE = 'mx-recent-v1';
const FONT_CACHE = 'mx-fonts-v1';
const PACK_INDEX = 'public/data/offline-packs.json';
const PACK_STATE = '__mx/packs-state.json';
const PACK_CHECK_EVERY_MS = 10 * 60 * 1000;
const PACK_CONCURRENCY = 6;
const RECENT_MAX = 120;
const NAV_TIMEOUT_MS = 3500;
const DATA_TIMEOUT_MS = 6000;
const FONT_HOSTS = new Set(['fonts.googleapis.com', 'fonts.gstatic.com']);

const SHELL_ASSETS = [
  '',
  'index.html',
  'manifest.webmanifest?v=20261211',
  'public/favicon.ico?v=20261211',
  'public/favicon-32.png?v=20261211',
  'public/icon-192.png?v=20261211',
  'public/icon-384.png?v=20261211',
  'public/icon-512.png?v=20261211',
  'public/apple-touch-icon.png?v=20261211',
  'public/icon-maskable-512.png?v=20261211',
  'public/brand/mark-ink.png',
  'public/brand/mark-alpha.png',
  'public/brand/mark-dot.png',
  'public/notif-badge-96.png',
  'public/data/manifest.json',
];

// Écrit par scripts/build.mjs (bundles, moteur WASM, KaTeX) — ne pas éditer à la main.
const BUILD_ASSETS = /* @build-assets */ [
  "assets/min/app.min.css?v=6cc32af358",
  "assets/min/fleck-worklet.js?v=c97d7e2f3c",
  "assets/min/host.min.js?v=acfd85d81b",
  "engines/mathix_app.wasm?v=9a6805cd2c",
  "vendor/katex/fonts/KaTeX_AMS-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Caligraphic-Bold.woff2",
  "vendor/katex/fonts/KaTeX_Caligraphic-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Fraktur-Bold.woff2",
  "vendor/katex/fonts/KaTeX_Fraktur-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Main-Bold.woff2",
  "vendor/katex/fonts/KaTeX_Main-BoldItalic.woff2",
  "vendor/katex/fonts/KaTeX_Main-Italic.woff2",
  "vendor/katex/fonts/KaTeX_Main-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Math-BoldItalic.woff2",
  "vendor/katex/fonts/KaTeX_Math-Italic.woff2",
  "vendor/katex/fonts/KaTeX_SansSerif-Bold.woff2",
  "vendor/katex/fonts/KaTeX_SansSerif-Italic.woff2",
  "vendor/katex/fonts/KaTeX_SansSerif-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Script-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Size1-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Size2-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Size3-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Size4-Regular.woff2",
  "vendor/katex/fonts/KaTeX_Typewriter-Regular.woff2",
  "vendor/katex/katex.min.css",
  "vendor/katex/katex.min.js"
] /* @end-build-assets */;

// Programme, styles et moteur : la page compare ces URL aux siennes pour savoir si elle est en retard.
const VERSIONED = BUILD_ASSETS.filter((a) => a.includes('?v='));
// Remplacement silencieux en cours (assets/js/app-update.js) : la page vient du cache, sans attendre le réseau.
let instantUntil = 0;

const SHELL_EXT = /\.(?:html|js|mjs|css|wasm|woff2?|ttf|png|svg|ico|webp|jpe?g|webmanifest)$/i;

const scoped = (p) => new URL(p, self.registration.scope).href;
const scopePath = () => new URL(self.registration.scope).pathname;
const cacheable = (res) => Boolean(res) && res.ok && res.status === 200 && (res.type === 'basic' || res.type === 'cors');
// Contenu dont l'URL change à chaque modification : la copie locale ne vieillit jamais.
const isImmutable = (url) => url.searchParams.has('v') || url.pathname.includes('/vendor/katex/');

/* ── Cycle de vie ─────────────────────────────────────────────────────── */

self.addEventListener('install', (event) => {
  event.waitUntil(
    (async () => {
      const cache = await caches.open(SHELL_CACHE);
      const urls = [...new Set([...SHELL_ASSETS, ...BUILD_ASSETS])];
      // Fichier par fichier (addAll est atomique : un seul échec viderait toute la coque).
      // Une URL versionnée déjà présente dans l'ancien cache est recopiée sans téléchargement.
      let next = 0;
      const worker = async () => {
        while (next < urls.length) {
          const rel = urls[next++];
          const url = scoped(rel);
          try {
            const old = isImmutable(new URL(url)) ? await caches.match(url) : null;
            if (old) {
              await cache.put(url, old);
              continue;
            }
            const res = await fetch(url, { cache: isImmutable(new URL(url)) ? 'default' : 'no-cache' });
            if (!cacheable(res)) continue;
            // Les données vont parmi les contenus récents (servis hors ligne par matchData).
            await (rel.startsWith('public/data/') ? caches.open(RECENT_CACHE) : Promise.resolve(cache)).then((c) => c.put(url, res));
          } catch {}
        }
      };
      await Promise.all(Array.from({ length: PACK_CONCURRENCY }, worker));
      await self.skipWaiting();
    })()
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    (async () => {
      const keys = await caches.keys();
      await Promise.all(keys.filter((k) => k.startsWith('mx-shell-') && k !== SHELL_CACHE).map((k) => caches.delete(k)));
      // La requête de page part pendant le démarrage du SW : la navigation n'attend plus son réveil.
      await self.registration.navigationPreload?.enable().catch(() => {});
      await self.clients.claim();
      await broadcast({ type: 'SW_ACTIVATED', version: SW_VERSION, assets: VERSIONED });
    })()
  );
});

/* ── Requêtes ─────────────────────────────────────────────────────────── */

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET' || request.headers.has('range')) return;
  const url = new URL(request.url);
  if (FONT_HOSTS.has(url.hostname)) {
    event.respondWith(staleWhileRevalidate(event, request, FONT_CACHE));
    return;
  }
  if (url.origin !== self.location.origin) return;
  const rel = url.pathname.slice(scopePath().length - 1);
  if (rel.startsWith('/api/') || rel.startsWith('/admin')) return;

  if (rel.startsWith('/public/data/')) {
    event.respondWith(networkFirst(event, request, DATA_TIMEOUT_MS, storeData(event, request, url), () => matchData(request, url)));
  } else if (request.mode === 'navigate' && Date.now() < instantUntil) {
    instantUntil = 0;
    event.waitUntil(Promise.resolve(event.preloadResponse).catch(() => {}));
    event.respondWith(cachedIndex().then((hit) => hit || fetch(request)));
  } else if (request.mode === 'navigate') {
    event.respondWith(
      networkFirst(event, request, NAV_TIMEOUT_MS, storeShell(event, request), async () => {
        const shell = await caches.open(SHELL_CACHE);
        return (
          (await shell.match(request, { ignoreSearch: true })) ||
          (await shell.match(scoped('index.html'))) ||
          (await shell.match(scoped('')))
        );
      })
    );
  } else if (SHELL_EXT.test(url.pathname)) {
    if (isImmutable(url)) event.respondWith(cacheFirst(event, request));
    else event.respondWith(networkFirst(event, request, NAV_TIMEOUT_MS, storeShell(event, request), () => caches.match(request)));
  }
});

async function cachedIndex() {
  return (await caches.open(SHELL_CACHE)).match(scoped('index.html'));
}

/** Vrai si la page et tout son programme sont en cache, et de la même version. */
async function shellComplete() {
  const shell = await caches.open(SHELL_CACHE);
  const index = await shell.match(scoped('index.html'));
  if (!index) return false;
  const html = await index.text();
  const hits = await Promise.all(VERSIONED.map((a) => html.includes(a) && shell.match(scoped(a))));
  return hits.every(Boolean);
}

function timeout(promise, ms) {
  return new Promise((resolve, reject) => {
    const t = setTimeout(() => reject(new Error('timeout')), ms);
    promise.then(
      (v) => {
        clearTimeout(t);
        resolve(v);
      },
      (e) => {
        clearTimeout(t);
        reject(e);
      }
    );
  });
}

/**
 * Réseau d'abord. S'il échoue, ou traîne alors qu'une copie locale existe, la copie est servie ;
 * la réponse réseau, quand elle arrive, met tout de même le cache à jour.
 */
async function networkFirst(event, request, ms, store, fallback) {
  const net = (async () => {
    const pre = request.mode === 'navigate' ? await event.preloadResponse : null;
    return store(pre || (await fetch(request)));
  })();
  event.waitUntil(net.catch(() => {}));
  let cached = null;
  try {
    return await timeout(net, ms);
  } catch {
    cached = await fallback();
  }
  if (cached) return cached;
  // Pas de copie : on attend le réseau jusqu'au bout.
  return net.catch(() => Response.error());
}

function storeShell(event, request) {
  return (res) => {
    if (cacheable(res)) {
      const copy = res.clone();
      event.waitUntil(caches.open(SHELL_CACHE).then((c) => c.put(request, copy)).catch(() => {}));
    }
    return res;
  };
}

/** Données : la copie d'un pack installé est tenue à jour ; sinon, rangée parmi les récentes. */
function storeData(event, request, url) {
  return (res) => {
    if (cacheable(res)) {
      const key = url.origin + url.pathname;
      const copy = res.clone();
      event.waitUntil(
        (async () => {
          const pack = await caches.open(PACK_CACHE);
          if (await pack.match(key)) return pack.put(key, copy);
          const recent = await caches.open(RECENT_CACHE);
          await recent.delete(key); // réinsertion en fin de liste : ordre = dernière consultation
          await recent.put(key, copy);
          const keys = await recent.keys();
          for (let i = 0; i < keys.length - RECENT_MAX; i++) await recent.delete(keys[i]);
        })().catch(() => {})
      );
    }
    return res;
  };
}

async function matchData(request, url) {
  const key = url.origin + url.pathname;
  return (
    (await (await caches.open(PACK_CACHE)).match(key)) ||
    (await (await caches.open(RECENT_CACHE)).match(key)) ||
    (await caches.match(request))
  );
}

async function cacheFirst(event, request) {
  const shell = await caches.open(SHELL_CACHE);
  const hit = await shell.match(request);
  if (hit) return hit;
  try {
    return storeShell(event, request)(await fetch(request));
  } catch {
    return (await caches.match(request, { ignoreSearch: true })) || Response.error();
  }
}

async function staleWhileRevalidate(event, request, cacheName) {
  const cache = await caches.open(cacheName);
  const hit = await cache.match(request);
  const net = fetch(request).then((res) => {
    if (cacheable(res)) {
      const copy = res.clone();
      event.waitUntil(cache.put(request, copy).catch(() => {}));
    }
    return res;
  });
  if (hit) {
    event.waitUntil(net.catch(() => {}));
    return hit;
  }
  return net.catch(() => Response.error());
}

/* ── Messages de la page (assets/js/offline.js) ───────────────────────── */

self.addEventListener('message', (event) => {
  const msg = event.data || {};
  if (msg.type === 'UPDATE_STATUS') {
    event.ports[0]?.postMessage({ version: SW_VERSION, assets: VERSIONED });
  } else if (msg.type === 'UPDATE_PREPARE') {
    event.waitUntil(
      shellComplete()
        .catch(() => false)
        .then((ready) => {
          if (ready) instantUntil = Date.now() + 8000;
          event.ports[0]?.postMessage({ version: SW_VERSION, ready });
        })
    );
  } else if (msg.type === 'PACK_STATUS') {
    event.waitUntil(
      readState()
        .then((state) => event.source?.postMessage({ type: 'PACK_STATUS', state }))
        .then(() => refreshPacks(false))
        .catch(() => {})
    );
  } else if (msg.type === 'PACK_CHECK') {
    // Retour en ligne : vérifier tout de suite si un pack installé a changé.
    event.waitUntil(refreshPacks(true).catch(() => {}));
  } else if (msg.type === 'CACHE_PACK' && msg.classId) {
    event.waitUntil(cachePack(String(msg.classId)).catch(() => {}));
  } else if (msg.type === 'NUDGE_CHECK') {
    event.waitUntil(maybeNudge().catch(() => {}));
  }
});

self.addEventListener('periodicsync', (event) => {
  if (event.tag === 'mx-packs') event.waitUntil(Promise.all([refreshPacks(true).catch(() => {}), maybeNudge().catch(() => {})]));
  else if (event.tag === 'mx-nudge') event.waitUntil(maybeNudge().catch(() => {}));
});

/* ── Rappels d'étude (notifications natives) ──────────────────────────────
   La page écrit un plan (assets/js/wasm-host.js → moteur `nudge`) : rappels candidats
   datés et priorisés. Quand Android réveille le Service Worker (synchronisation
   périodique de l'application installée, ou vérification envoyée par la page restée en
   arrière-plan), on montre AU PLUS UN rappel, et seulement s'il est utile maintenant :
   · dans le créneau choisi par l'élève (après les cours, en soirée ou le matin) ;
   · pas si l'élève a déjà ouvert l'appli dans les 12 dernières heures ;
   · un rappel par jour au plus, puis de plus en plus espacés s'ils restent sans suite
     (20 h → 40 h → 80 h…, au plus une semaine, pause après 5 rappels ignorés) ;
   · un même rappel ne revient pas avant son délai de répit (cooldownH). */

const NUDGE_CACHE = 'mx-nudge-v1';
const NUDGE_PLAN = '__mx/nudge-plan.json';
const NUDGE_STATE = '__mx/nudge-state.json';
const HOUR = 3600 * 1000;
const NUDGE_WINDOWS = {
  apres: [16 * 60, 20 * 60 + 30],
  soir: [19 * 60, 22 * 60],
  matin: [6 * 60 + 30, 9 * 60],
};
const NUDGE_BASE_GAP_H = 20;
const NUDGE_MAX_GAP_H = 7 * 24;
const NUDGE_MAX_IGNORED = 5;
const NUDGE_PLAN_TTL = 30 * 24 * HOUR;

/** Choix pur (testé dans tests/sw_nudge.test.mjs) : le rappel à montrer maintenant, ou null. */
function pickNudge(plan, state, now, minutes) {
  if (!plan || !plan.enabled || !Array.isArray(plan.candidates) || !plan.candidates.length) return null;
  if (now - (plan.generatedAt || 0) > NUDGE_PLAN_TTL) return null;
  const win = NUDGE_WINDOWS[plan.window] || NUDGE_WINDOWS.apres;
  if (minutes < win[0] || minutes > win[1]) return null;
  const st = state || {};
  if ((st.snoozeUntil || 0) > now) return null;
  const engagedAt = Math.max(plan.visitAt || 0, plan.lastStudyAt || 0, st.clickedAt || 0);
  if (now - engagedAt < 12 * HOUR) return null;
  const lastShown = st.lastShownAt || 0;
  const ignored = engagedAt > lastShown ? 0 : st.ignored || 0;
  if (ignored >= NUDGE_MAX_IGNORED) return null;
  const gapH = Math.min(NUDGE_BASE_GAP_H * 2 ** ignored, NUDGE_MAX_GAP_H);
  if (lastShown && now - lastShown < gapH * HOUR) return null;
  const shown = st.shown || {};
  const ripe = plan.candidates.filter(
    (c) => c && c.id && c.title && (c.notBefore || 0) <= now && now - (shown[c.id] || 0) >= (c.cooldownH || 48) * HOUR
  );
  if (!ripe.length) return null;
  // Varier : on évite de répéter le dernier rappel montré si un autre est mûr.
  const fresh = ripe.filter((c) => c.id !== st.lastId);
  const pool = fresh.length ? fresh : ripe;
  pool.sort((a, b) => (b.priority || 0) - (a.priority || 0) || (a.notBefore || 0) - (b.notBefore || 0));
  return { cand: pool[0], ignored };
}

async function readJson(cacheName, key) {
  try {
    const res = await (await caches.open(cacheName)).match(scoped(key));
    const v = res ? await res.json() : null;
    return v && typeof v === 'object' ? v : null;
  } catch {
    return null;
  }
}

async function writeJson(cacheName, key, value) {
  const cache = await caches.open(cacheName);
  await cache.put(scoped(key), new Response(JSON.stringify(value), { headers: { 'Content-Type': 'application/json' } }));
}

let nudgeBusy = null;
function maybeNudge() {
  if (nudgeBusy) return nudgeBusy;
  nudgeBusy = (async () => {
    if (typeof Notification !== 'undefined' && Notification.permission !== 'granted') return;
    const plan = await readJson(NUDGE_CACHE, NUDGE_PLAN);
    const state = (await readJson(NUDGE_CACHE, NUDGE_STATE)) || {};
    const now = Date.now();
    const d = new Date(now);
    const pick = pickNudge(plan, state, now, d.getHours() * 60 + d.getMinutes());
    if (!pick) return;
    const { cand, ignored } = pick;
    const ar = plan.lang === 'ar';
    await self.registration.showNotification(String(cand.title).slice(0, 120), {
      body: String(cand.body || '').slice(0, 240),
      icon: scoped('public/icon-192.png'),
      badge: scoped('public/notif-badge-96.png'),
      tag: 'mx-nudge',
      renotify: false,
      vibrate: [60, 40, 60],
      lang: ar ? 'ar' : 'fr',
      dir: ar ? 'rtl' : 'ltr',
      timestamp: now,
      data: { url: cand.url || './', nudgeId: cand.id, kind: cand.kind },
      actions: [
        { action: 'open', title: ar ? 'ابدأ الآن' : 'J’y vais' },
        { action: 'later', title: ar ? 'لاحقًا' : 'Plus tard' },
      ],
    });
    const shown = { ...(state.shown || {}), [cand.id]: now };
    for (const k of Object.keys(shown)) if (now - shown[k] > 30 * 24 * HOUR) delete shown[k];
    await writeJson(NUDGE_CACHE, NUDGE_STATE, {
      ...state,
      shown,
      lastId: cand.id,
      lastShownAt: now,
      ignored: ignored + 1,
    });
  })().finally(() => {
    nudgeBusy = null;
  });
  return nudgeBusy;
}

async function openAppAt(url) {
  const target = new URL(url || './', self.registration.scope);
  const wins = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
  const sameApp = wins.find((w) => new URL(w.url).origin === target.origin);
  if (sameApp) {
    if (target.hash) sameApp.postMessage({ type: 'OPEN_HASH', hash: target.hash });
    return sameApp.focus();
  }
  return self.clients.openWindow(target.href);
}

self.addEventListener('notificationclick', (event) => {
  const n = event.notification;
  const data = n.data || {};
  n.close();
  event.waitUntil(
    (async () => {
      const state = (await readJson(NUDGE_CACHE, NUDGE_STATE)) || {};
      if (event.action === 'later') {
        // « Plus tard » : on se tait jusqu'au lendemain, sans compter le rappel comme ignoré.
        await writeJson(NUDGE_CACHE, NUDGE_STATE, { ...state, snoozeUntil: Date.now() + 18 * HOUR, ignored: Math.max(0, (state.ignored || 1) - 1) });
        return;
      }
      if (data.nudgeId) await writeJson(NUDGE_CACHE, NUDGE_STATE, { ...state, clickedAt: Date.now(), ignored: 0 });
      await openAppAt(data.url);
    })().catch(() => {})
  );
});

// Web Push : prêt pour un envoi serveur (annonces du professeur) ; sans abonnement, inactif.
self.addEventListener('push', (event) => {
  let msg = {};
  try {
    msg = event.data ? event.data.json() : {};
  } catch {
    msg = { title: 'Mathix', body: event.data ? event.data.text() : '' };
  }
  event.waitUntil(
    self.registration.showNotification(String(msg.title || 'Mathix').slice(0, 120), {
      body: String(msg.body || '').slice(0, 240),
      icon: scoped('public/icon-192.png'),
      badge: scoped('public/notif-badge-96.png'),
      tag: String(msg.id || 'mx-push'),
      data: { url: msg.url || './' },
    })
  );
});

/* ── Packs hors ligne ─────────────────────────────────────────────────── */

async function broadcast(msg) {
  const clients = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
  for (const c of clients) c.postMessage(msg);
}

async function readState() {
  try {
    const res = await (await caches.open(PACK_CACHE)).match(scoped(PACK_STATE));
    const state = res ? await res.json() : {};
    return state && typeof state === 'object' ? state : {};
  } catch {
    return {};
  }
}

async function writeState(state) {
  const cache = await caches.open(PACK_CACHE);
  await cache.put(
    scoped(PACK_STATE),
    new Response(JSON.stringify(state), { headers: { 'Content-Type': 'application/json' } })
  );
}

async function loadIndex() {
  const res = await fetch(scoped(PACK_INDEX), { cache: 'no-store' });
  if (!res.ok) throw new Error(`offline-packs.json : ${res.status}`);
  return res.json();
}

const packFiles = (index, classId) => [
  ...new Set([...(index.common?.files || []), ...(index.classes?.[classId]?.files || [])]),
];

const jobs = new Map();

/** Télécharge (ou met à jour) le pack d'une classe et le déclare disponible hors ligne. */
function cachePack(classId, index = null) {
  if (jobs.has(classId)) return jobs.get(classId);
  const job = (async () => {
    let failed = 0;
    try {
      const idx = index || (await loadIndex());
      const pack = idx.classes?.[classId];
      if (!pack) {
        await broadcast({ type: 'PACK_DONE', classId, ok: false, failed: 0 });
        return;
      }
      const files = packFiles(idx, classId);
      const cache = await caches.open(PACK_CACHE);
      let done = 0;
      let next = 0;
      const total = files.length;
      await broadcast({ type: 'PACK_PROGRESS', classId, done, total });
      const worker = async () => {
        while (next < files.length) {
          const url = scoped(files[next++]);
          try {
            // `no-cache` : revalide auprès du serveur, pour ne jamais figer une ancienne version.
            const res = await fetch(url, { cache: 'no-cache' });
            if (res.ok) await cache.put(url, res);
            else failed++;
          } catch {
            failed++;
          }
          done++;
          if (done % 10 === 0 || done === total) await broadcast({ type: 'PACK_PROGRESS', classId, done, total });
        }
      };
      await Promise.all(Array.from({ length: PACK_CONCURRENCY }, worker));

      if (failed === 0) {
        const state = await readState();
        state[classId] = {
          version: pack.version,
          common: idx.common?.version || '',
          bytes: (pack.bytes || 0) + (idx.common?.bytes || 0),
          files: total,
          at: Date.now(),
        };
        await writeState(state);
        await prune(idx, state);
      }
      await broadcast({ type: 'PACK_DONE', classId, ok: failed === 0, failed });
    } catch {
      await broadcast({ type: 'PACK_DONE', classId, ok: false, failed: failed || 1 });
    }
  })().finally(() => jobs.delete(classId));
  jobs.set(classId, job);
  return job;
}

let lastCheck = 0;

/**
 * Compare les packs installés à l'index déployé : un pack dont la version (empreinte de ses
 * fichiers) a changé est re-téléchargé ; un pack retiré de l'index est supprimé.
 */
async function refreshPacks(force) {
  const now = Date.now();
  if (!force && now - lastCheck < PACK_CHECK_EVERY_MS) return;
  lastCheck = now;
  const state = await readState();
  const installed = Object.keys(state);
  if (!installed.length) return;
  let idx;
  try {
    idx = await loadIndex();
  } catch {
    lastCheck = 0; // hors ligne : on réessaiera au prochain message
    return;
  }
  let changed = false;
  for (const cid of installed) {
    if (!idx.classes?.[cid]) {
      delete state[cid];
      changed = true;
    }
  }
  if (changed) {
    await writeState(state);
    await prune(idx, state);
  }
  for (const cid of Object.keys(state)) {
    const cur = state[cid];
    if (cur.version !== idx.classes[cid].version || cur.common !== (idx.common?.version || '')) {
      await cachePack(cid, idx);
    }
  }
}

/** Retire du cache les fichiers qui n'appartiennent plus à aucun pack installé. */
async function prune(idx, state) {
  const keep = new Set([scoped(PACK_STATE)]);
  for (const cid of Object.keys(state)) for (const f of packFiles(idx, cid)) keep.add(scoped(f));
  const cache = await caches.open(PACK_CACHE);
  for (const req of await cache.keys()) {
    if (!keep.has(req.url)) await cache.delete(req);
  }
}
