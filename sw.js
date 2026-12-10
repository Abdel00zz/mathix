// sw.js — Service Worker de Mathix.
//   • Coque (HTML, JS, CSS, WASM, icônes) : réseau d'abord, copie locale pour le hors ligne.
//     `SW_VERSION` est remplacée au build (scripts/build.mjs) par l'empreinte de la coque :
//     un nouveau déploiement de la coque crée un nouveau cache et supprime l'ancien.
//   • Contenu éditorial (public/data : révisions, exercices, quiz…) : jamais servi depuis le
//     cache quand le réseau répond, donc une modification déployée est vue au chargement suivant.
//   • Packs hors ligne par classe (public/data/offline-packs.json) : téléchargés à la demande
//     (`CACHE_PACK`), puis re-téléchargés automatiquement dès que la `version` d'un pack
//     installé change, c'est-à-dire dès qu'un fichier JSON de la classe a été modifié.

const SW_VERSION = 'ee898584ff';
const SHELL_CACHE = `mx-shell-${SW_VERSION}`;
const PACK_CACHE = 'mx-packs-v1';
const PACK_INDEX = 'public/data/offline-packs.json';
const PACK_STATE = '__mx/packs-state.json';
const PACK_CHECK_EVERY_MS = 10 * 60 * 1000;
const PACK_CONCURRENCY = 6;

const SHELL_ASSETS = [
  '',
  'index.html',
  'manifest.webmanifest?v=20261209',
  'public/favicon.ico?v=20261209',
  'public/favicon-32.png?v=20261209',
  'public/icon-192.png?v=20261209',
  'public/icon-384.png?v=20261209',
  'public/icon-512.png?v=20261209',
  'public/apple-touch-icon.png?v=20261209',
  'public/icon-maskable-512.png?v=20261209',
  'public/brand/mark-ink.png',
  'public/brand/mark-alpha.png',
  'public/brand/mark-dot.png',
  'public/notif-badge-96.png',
];

const SHELL_EXT = /\.(?:html|js|mjs|css|wasm|woff2?|ttf|png|svg|ico|webp|jpe?g|webmanifest)$/i;

const scoped = (p) => new URL(p, self.registration.scope).href;
const scopePath = () => new URL(self.registration.scope).pathname;

/* ── Cycle de vie ─────────────────────────────────────────────────────── */

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(SHELL_CACHE)
      .then((cache) => cache.addAll(SHELL_ASSETS.map(scoped)).catch(() => {}))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(keys.filter((k) => k.startsWith('mx-shell-') && k !== SHELL_CACHE).map((k) => caches.delete(k)))
      )
      .then(() => self.clients.claim())
      .then(() => broadcast({ type: 'SW_ACTIVATED', version: SW_VERSION }))
  );
});

/* ── Requêtes ─────────────────────────────────────────────────────────── */

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  const rel = url.pathname.slice(scopePath().length - 1);
  if (rel.startsWith('/api/') || rel.startsWith('/admin')) return;

  const isData = rel.startsWith('/public/data/');
  const isShell = !isData && (request.mode === 'navigate' || SHELL_EXT.test(url.pathname));

  event.respondWith(
    fetch(request)
      .then((res) => {
        if (res.ok && res.status === 200 && res.type === 'basic') {
          if (isShell) {
            const copy = res.clone();
            event.waitUntil(caches.open(SHELL_CACHE).then((c) => c.put(request, copy)).catch(() => {}));
          } else if (isData) {
            // Fichier d'un pack installé : on garde sa copie hors ligne à jour au fil de la navigation.
            const copy = res.clone();
            event.waitUntil(
              caches
                .open(PACK_CACHE)
                .then(async (c) => ((await c.match(request, { ignoreSearch: true })) ? c.put(url.origin + url.pathname, copy) : null))
                .catch(() => {})
            );
          }
        }
        return res;
      })
      .catch(async () => {
        const hit = (await caches.match(request)) || (isData ? await caches.match(url.origin + url.pathname) : null);
        if (hit) return hit;
        if (request.mode === 'navigate') {
          return (await caches.match(scoped('index.html'))) || (await caches.match(scoped(''))) || Response.error();
        }
        return Response.error();
      })
  );
});

/* ── Messages de la page (assets/js/offline.js) ───────────────────────── */

self.addEventListener('message', (event) => {
  const msg = event.data || {};
  if (msg.type === 'PACK_STATUS') {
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
    msg = { title: 'Math en pratique', body: event.data ? event.data.text() : '' };
  }
  event.waitUntil(
    self.registration.showNotification(String(msg.title || 'Math en pratique').slice(0, 120), {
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
