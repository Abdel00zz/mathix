// Mathix Service Worker — App Shell hors ligne, packs par classe et rappels natifs.
const SW_VERSION = '1fe8a0f272';
const SHELL_CACHE = 'mathix-shell-v5';
const ASSET_CACHE = 'mathix-assets-v5';
const PACK_CACHE = 'mathix-packs-v2';
const NUDGE_CACHE = 'mx-nudge-v1';
const META_KEY = '/__mx_pack_meta__';

const VERSIONED_SHELL_ASSETS = /* @versioned-assets */ [
  "engines/mathix_app.wasm?v=18b736bedf",
  "assets/min/host.min.js?v=f72f312895",
  "assets/min/app.min.css?v=57f968df67"
] /* @end-versioned-assets */;

const SHELL_URLS = /* @build-assets */ [
  "/",
  "/assets/fonts/caveat-700.woff2",
  "/assets/fonts/lm-roman-bold.woff2",
  "/assets/fonts/lm-roman-bolditalic.woff2",
  "/assets/fonts/lm-roman-italic.woff2",
  "/assets/fonts/lm-roman-regular.woff2",
  "/assets/fonts/qalam-italique-2.woff2",
  "/assets/fonts/qalam-maghribi.woff2",
  "/assets/fonts/qalam-romain.woff2",
  "/assets/fonts/qalam-source-2.woff2",
  "/assets/min/app.min.css?v=57f968df67",
  "/assets/min/fleck-worklet.js?v=c97d7e2f3c",
  "/assets/min/host.min.js?v=f72f312895",
  "/assets/min/qalam.min.js?v=0082869f26",
  "/engines/mathix_app.wasm?v=18b736bedf",
  "/index.html",
  "/manifest.webmanifest?v=20261219b",
  "/public/apple-touch-icon.png",
  "/public/data/consignes.json",
  "/public/data/manifest.json",
  "/public/icon-192.png",
  "/public/icon-512.png",
  "/public/notif-badge-96.png",
  "/vendor/katex/fonts/KaTeX_AMS-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Caligraphic-Bold.woff2",
  "/vendor/katex/fonts/KaTeX_Caligraphic-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Fraktur-Bold.woff2",
  "/vendor/katex/fonts/KaTeX_Fraktur-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Main-Bold.woff2",
  "/vendor/katex/fonts/KaTeX_Main-BoldItalic.woff2",
  "/vendor/katex/fonts/KaTeX_Main-Italic.woff2",
  "/vendor/katex/fonts/KaTeX_Main-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Math-BoldItalic.woff2",
  "/vendor/katex/fonts/KaTeX_Math-Italic.woff2",
  "/vendor/katex/fonts/KaTeX_SansSerif-Bold.woff2",
  "/vendor/katex/fonts/KaTeX_SansSerif-Italic.woff2",
  "/vendor/katex/fonts/KaTeX_SansSerif-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Script-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Size1-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Size2-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Size3-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Size4-Regular.woff2",
  "/vendor/katex/fonts/KaTeX_Typewriter-Regular.woff2",
  "/vendor/katex/katex.min.css?v=0.16.45",
  "/vendor/katex/katex.min.js?v=0.16.45"
] /* @end-build-assets */;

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

/**
 * Une adresse qui porte sa version (`?v=…`) ne reçoit que cette version : un moteur d'hier ne sait pas lire les figures
 * d'aujourd'hui. Le fichier d'un pack voyage sans version ; son empreinte la dit.
 */
async function memeVersion(req) {
  const exact = await caches.match(req);
  if (exact) return exact;
  const url = new URL(req.url), v = url.searchParams.get('v');
  if (!v) return caches.match(req, { ignoreSearch: true });
  const pack = await (await caches.open(PACK_CACHE)).match(url.pathname);
  return pack?.headers.get(ENTETE) === v ? pack : undefined;
}

/** Garde une ressource, et oublie ses versions précédentes. */
async function range(req, resp) {
  const cache = await caches.open(ASSET_CACHE);
  await cache.put(req, resp);
  if (!new URL(req.url).searchParams.has('v')) return;
  for (const k of await cache.keys(req, { ignoreSearch: true })) if (k.url !== req.url) await cache.delete(k);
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

/* ── Empreintes : ne redemander que ce qui a changé ─────────────────────── */

const EMPREINTES_MS = 5 * 60 * 1000;
const ENTETE = 'X-Mx-Empreinte';
/* En local, les fichiers changent sans être reconstruits : la liste n'y fait pas foi. */
const EN_LOCAL = /^(?:localhost|127\.0\.0\.1|\[::1\])$/.test(self.location?.hostname || '');
const empreintes = new Map();

/** Empreintes publiées de la classe de `url` ; null hors ligne. Relues à chaque ouverture de page. */
function listeEmpreintes(url) {
  const n = /^\/public\/data\/([^/]+)\//.exec(url)?.[1];
  const nom = !n || n === 'classes' ? 'commun' : n;
  let l = empreintes.get(nom);
  if (!l || Date.now() - l.le > EMPREINTES_MS) {
    l = { le: Date.now(), liste: fetch(`/public/data/empreintes/${nom}.json`, { cache: 'no-cache' }).then((r) => (r.ok ? r.json() : null)).catch(() => null) };
    empreintes.set(nom, l);
  }
  return l.liste;
}

/** Range un fichier avec son empreinte, la même que celle de scripts/offline-packs.mjs. */
async function garde(cache, url, buf, type) {
  const h = new Uint8Array(await crypto.subtle.digest('SHA-256', buf));
  const empreinte = [...h.slice(0, 5)].map((x) => x.toString(16).padStart(2, '0')).join('');
  await cache.put(url, new Response(buf, {
    status: 200,
    headers: { 'Content-Type': type, 'Content-Length': String(buf.byteLength), [ENTETE]: empreinte },
  }));
}

/** La copie gardée, si elle est celle qui est publiée. */
async function aJour(cache, url) {
  const hit = await cache.match(url);
  const h = !EN_LOCAL && hit?.headers.get(ENTETE);
  return h && (await listeEmpreintes(url))?.[url] === h ? hit : null;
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

const PACKS_INDEX_URL = '/public/data/offline-packs.json';

function isQuotaErr(err) {
  return Boolean(err && (err.name === 'QuotaExceededError' || err.code === 22 || err.code === 1014));
}

function isLikelyJsonResponse(resp, text) {
  const ct = String(resp.headers.get('content-type') || '').toLowerCase();
  if (ct.includes('text/html')) return false;
  const trimmed = text.trimStart();
  if (!trimmed || trimmed.startsWith('<')) return false;
  return trimmed.startsWith('{') || trimmed.startsWith('[');
}

async function fetchAndCacheJson(cache, url) {
  try {
    const resp = await fetch(url, { cache: 'no-cache' });
    if (!resp.ok) return { ok: false, status: resp.status, data: null, bytes: 0, quota: false, reason: `http-${resp.status}` };
    const buf = await resp.clone().arrayBuffer();
    const type = resp.headers.get('content-type') || '';
    const json = url.endsWith('.json');
    const text = json ? new TextDecoder().decode(buf) : '';
    if (json ? !isLikelyJsonResponse(resp, text) : type.includes('text/html')) {
      return { ok: false, status: resp.status, data: null, bytes: 0, quota: false, reason: 'invalid-content-type' };
    }
    let data = null;
    try {
      if (json) data = JSON.parse(text);
    } catch {
      return { ok: false, status: resp.status, data: null, bytes: 0, quota: false, reason: 'invalid-json' };
    }
    try {
      await garde(cache, url, buf, json ? 'application/json; charset=utf-8' : type || 'text/plain; charset=utf-8');
    } catch (err) {
      return { ok: false, status: 0, data: null, bytes: 0, quota: isQuotaErr(err), reason: isQuotaErr(err) ? 'quota' : 'cache-write' };
    }
    return { ok: true, status: resp.status, data, bytes: buf.byteLength, quota: false, reason: '' };
  } catch (err) {
    return { ok: false, status: 0, data: null, bytes: 0, quota: isQuotaErr(err), reason: isQuotaErr(err) ? 'quota' : 'network' };
  }
}

async function loadPacksContract(cache) {
  const res = await fetchAndCacheJson(cache, PACKS_INDEX_URL);
  if (res.ok && res.data?.classes) return res.data;
  try {
    const cached = await cache.match(PACKS_INDEX_URL);
    if (cached) {
      const parsed = await cached.json();
      if (parsed?.classes) return parsed;
    }
  } catch {}
  return null;
}

async function discoverPackUrlsFallback(cache, classId) {
  const required = new Set(['/public/data/manifest.json', '/public/data/consignes.json']);
  const manifestUrls = new Set();
  const clsUrl = `/public/data/classes/${encodeURIComponent(classId)}.json`;
  required.add(clsUrl);

  const clsRes = await fetchAndCacheJson(cache, clsUrl);
  if (!clsRes.ok || !clsRes.data) {
    return { version: 'crawl', urls: [...required], discoveryError: clsRes.reason || 'class-manifest-failed' };
  }

  const chapters = Array.isArray(clsRes.data.chapters) ? clsRes.data.chapters : [];
  for (const ch of chapters) {
    const slug = ch?.slug || ch?.id;
    const mUrl = toPublicDataUrl(ch?.manifestPath || ch?.manifest)
      || (slug ? `/public/data/${classId}/${slug}/manifest.json` : '');
    if (mUrl) manifestUrls.add(mUrl);
    collectPathsFromEntries(ch?.revisions, required);
    collectPathsFromEntries(ch?.quizzes, required);
    collectPathsFromEntries(ch?.exercises, required);
  }

  for (const mUrl of manifestUrls) {
    const r = await fetchAndCacheJson(cache, mUrl);
    if (r.ok && r.data) {
      required.add(mUrl);
      collectPathsFromEntries(r.data.revisions, required);
      collectPathsFromEntries(r.data.lessons, required);
      collectPathsFromEntries(r.data.fiches, required);
      collectPathsFromEntries(r.data.exercises, required);
      collectPathsFromEntries(r.data.quizzes, required);
      collectPathsFromEntries(r.data.problemes, required);
    }
  }

  return { version: 'crawl', urls: [...required], discoveryError: '' };
}

const activePackJobs = new Map();

async function cacheClassPack(classId, { silent = false, onlyUrls = null } = {}) {
  if (!classId) return;
  if (activePackJobs.has(classId)) return activePackJobs.get(classId);

  const job = (async () => {
    const cache = await caches.open(PACK_CACHE);
    const state = await readPackState();
    const prev = state[classId] && typeof state[classId] === 'object' ? state[classId] : null;
    const hadCompletePrev = Boolean(prev && prev.status === 'ready' && prev.files > 0);

    let targetVersion = prev?.version || 'crawl';
    let targetUrls = [];

    if (Array.isArray(onlyUrls) && onlyUrls.length) {
      targetUrls = [...new Set(onlyUrls.filter((u) => typeof u === 'string' && /^\/(?:public\/data|vendor)\//.test(u)))];
    } else {
      const contract = await loadPacksContract(cache);
      const clsPack = contract?.classes?.[classId];
      if (clsPack && Array.isArray(clsPack.requiredFiles)) {
        targetVersion = String(clsPack.version || contract.version || 'v1');
        const common = Array.isArray(contract.commonFiles) ? contract.commonFiles.map((f) => (typeof f === 'string' ? f : f?.url)).filter(Boolean) : [];
        targetUrls = [...new Set([...common, ...clsPack.requiredFiles])];
      } else {
        const fb = await discoverPackUrlsFallback(cache, classId);
        targetVersion = fb.version;
        targetUrls = fb.urls;
        if (fb.discoveryError) {
          const nextEntry = hadCompletePrev
            ? { ...prev, updatePending: true, lastError: fb.discoveryError, checkedAt: Date.now() }
            : { status: 'incomplete', version: targetVersion, at: Date.now(), files: 0, total: 1, bytes: 0, missing: [`/public/data/classes/${encodeURIComponent(classId)}.json`], lastError: fb.discoveryError };
          state[classId] = nextEntry;
          await writePackState(state);
          if (!silent) {
            await broadcast({ type: 'PACK_DONE', classId, ok: false, status: nextEntry.status, failed: 1, missing: nextEntry.missing || [], files: nextEntry.files || 0, bytes: nextEntry.bytes || 0 });
          }
          await broadcast({ type: 'PACK_STATUS', state });
          return { ok: false, status: nextEntry.status, failed: 1, files: nextEntry.files || 0, bytes: nextEntry.bytes || 0 };
        }
      }
    }

    const total = targetUrls.length;
    let done = 0;
    let okCount = 0;
    let bytes = 0;
    let quotaHit = false;
    const missing = [];

    if (!hadCompletePrev && !onlyUrls) {
      state[classId] = { ...(prev || {}), status: 'downloading', version: targetVersion, files: 0, total, bytes: 0, missing: [], at: Date.now() };
      await writePackState(state);
      await broadcast({ type: 'PACK_STATUS', state });
    }
    if (!silent) {
      await broadcast({ type: 'PACK_PROGRESS', classId, done: 0, total });
    }

    empreintes.clear();
    for (let i = 0; i < targetUrls.length; i += PACK_CONCURRENCY) {
      const slice = targetUrls.slice(i, i + PACK_CONCURRENCY);
      const results = await Promise.all(slice.map(async (u) => {
        const hit = await aJour(cache, u);
        return hit ? { url: u, ok: true, bytes: Number(hit.headers.get('Content-Length')) || 0 } : { url: u, ...(await fetchAndCacheJson(cache, u)) };
      }));
      for (const r of results) {
        done += 1;
        if (r.ok) {
          okCount += 1;
          bytes += r.bytes;
        } else {
          missing.push(r.url);
          if (r.quota) quotaHit = true;
        }
      }
      if (!silent) {
        await broadcast({ type: 'PACK_PROGRESS', classId, done, total });
      }
      if (quotaHit) {
        for (let j = i + PACK_CONCURRENCY; j < targetUrls.length; j += 1) {
          missing.push(targetUrls[j]);
        }
        break;
      }
    }

    // Reprise ciblée : recompte le total complet à partir du cache si possible.
    let finalFiles = okCount;
    let finalBytes = bytes;
    let finalTotal = total;
    if (onlyUrls && prev) {
      finalFiles = Math.max(okCount, (prev.files || 0) + okCount);
      finalBytes = Math.max(bytes, (prev.bytes || 0) + bytes);
      finalTotal = Math.max(finalFiles + missing.length, prev.total || total);
    }

    let nextEntry;
    if (missing.length === 0) {
      nextEntry = {
        status: 'ready',
        version: targetVersion,
        at: Date.now(),
        files: finalFiles,
        total: finalFiles,
        bytes: finalBytes,
        missing: [],
        updatePending: false,
        lastError: '',
      };
    } else if (hadCompletePrev) {
      // Préserve impérativement la version complète précédente en cas d'échec de mise à jour.
      nextEntry = {
        ...prev,
        updatePending: true,
        lastError: quotaHit ? 'quota' : 'incomplete-update',
        pendingMissing: missing.slice(0, 50),
        checkedAt: Date.now(),
      };
    } else {
      nextEntry = {
        status: quotaHit ? 'quota' : 'incomplete',
        version: targetVersion,
        at: Date.now(),
        files: finalFiles,
        total: finalTotal,
        bytes: finalBytes,
        missing: missing.slice(0, 100),
        updatePending: false,
        lastError: quotaHit ? 'quota' : 'missing-files',
      };
    }

    const latestState = await readPackState();
    latestState[classId] = nextEntry;
    await writePackState(latestState);

    const ok = missing.length === 0;
    if (!silent) {
      await broadcast({
        type: 'PACK_DONE',
        classId,
        ok,
        status: nextEntry.status,
        failed: missing.length,
        missing: missing.slice(0, 20),
        files: nextEntry.files,
        bytes: nextEntry.bytes,
        quota: quotaHit,
        updatePending: Boolean(nextEntry.updatePending),
      });
    }
    await broadcast({ type: 'PACK_STATUS', state: latestState });
    return { ok, status: nextEntry.status, failed: missing.length, files: nextEntry.files, bytes: nextEntry.bytes };
  })().finally(() => {
    activePackJobs.delete(classId);
  });

  activePackJobs.set(classId, job);
  return job;
}

async function refreshSavedPacks({ force = false } = {}) {
  const cache = await caches.open(PACK_CACHE);
  const state = await readPackState();
  const contract = await loadPacksContract(cache);
  const now = Date.now();
  for (const [cid, info] of Object.entries(state)) {
    const remoteVer = contract?.classes?.[cid]?.version;
    const versionChanged = Boolean(remoteVer && info?.version && remoteVer !== info.version);
    const needsRetry = info?.status === 'incomplete' && Array.isArray(info.missing) && info.missing.length > 0;
    if (needsRetry) {
      await cacheClassPack(cid, { silent: true, onlyUrls: info.missing }).catch(() => {});
    } else if (force || versionChanged || !info?.at || now - info.at > PACK_STALE_MS) {
      if (info?.status === 'ready' && versionChanged) {
        state[cid] = { ...info, updatePending: true, latestVersion: remoteVer };
        await writePackState(state);
      }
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

const scoped = (path) => new URL(path, self.registration.scope).href;
const sentPath = '__mx/nudge-sent.json';

async function readNudgeState(cache) {
  const res = await cache.match(scoped(sentPath)) || await cache.match(scoped('__mx/nudge-state.json'));
  const state = res ? await res.json() : {};
  return { ...state, shown: state.shown || state.byKind || {}, lastShownAt: state.lastShownAt || state.lastAt || 0 };
}

function saveNudgeState(cache, state) {
  return cache.put(scoped(sentPath), Response.json(state));
}

let pendingNudge;
function checkAndDispatchNudge(options) {
  pendingNudge ??= dispatchNudge(options).finally(() => { pendingNudge = null; });
  return pendingNudge;
}

async function dispatchNudge({ force = false } = {}) {
  try {
    const cache = await caches.open(NUDGE_CACHE);
    const planKey = new URL('__mx/nudge-plan.json', self.registration.scope).href;


    const planResp = await cache.match(planKey);
    if (!planResp) return { sent: false, reason: 'no-plan' };
    const rec = await planResp.json();
    if (!rec?.enabled || !Array.isArray(rec.candidates) || !rec.candidates.length) {
      return { sent: false, reason: 'disabled-or-empty' };
    }

    const nowDate = new Date();
    const now = nowDate.getTime();
    // Ne dérange jamais un élève déjà actif sur Mathix au premier plan.
    if (!force) {
      const wins = await self.clients.matchAll({ type: 'window', includeUncontrolled: true });
      if (wins.some((w) => w.visibilityState === 'visible')) {
        return { sent: false, reason: 'app-visible' };
      }
    }

    const state = await readNudgeState(cache);
    const today = localDateKey(nowDate);
    if (!force && state.lastDay === today) return { sent: false, reason: 'already-sent-today' };
    const pick = force
      ? { cand: rec.candidates.find(c => c?.title), ignored: state.ignored || 0 }
      : pickNudge(rec, state, now, nowDate.getHours() * 60 + nowDate.getMinutes());
    const candidate = pick?.cand;
    if (!candidate) return { sent: false, reason: 'no-eligible-candidate' };
    const kindKey = String(candidate.id || candidate.kind || 'mathix-nudge');
    const ar = rec.lang === 'ar';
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
      data: { url: cleanUrl, nudgeId: kindKey },
      actions: [{ action: 'later', title: ar ? 'لاحقًا' : 'Plus tard' }],
    });

    const shown = { ...state.shown, [kindKey]: now };
    for (const k of Object.keys(shown)) if (now - shown[k] > NUDGE_PLAN_TTL) delete shown[k];
    await saveNudgeState(cache, {
      ...state, shown, lastId: kindKey, lastDay: today, lastShownAt: now, ignored: pick.ignored + 1,
    });
    return { sent: true, kind: kindKey };
  } catch (err) {
    return { sent: false, reason: String(err?.message || 'error') };
  }
}

/* ── Événements SW : messages, sync périodique, push, clic notification ─── */

let preparedPage = null;
async function prepareUpdate() {
  preparedPage = null;
  const cache = await caches.open(SHELL_CACHE);
  const page = await cache.match(scoped('index.html'));
  if (!page || !VERSIONED_SHELL_ASSETS.length) return false;
  const html = await page.clone().text();
  const hits = await Promise.all(VERSIONED_SHELL_ASSETS.map(a => html.includes(a) && cache.match(scoped(a))));
  if (!hits.every(Boolean)) return false;
  preparedPage = { page, until: Date.now() + 8000 };
  return true;
}

self.addEventListener('message', (event) => {
  const data = event.data || {};
  const port = event.ports && event.ports[0];

  if (data.type === 'SKIP_WAITING') {
    self.skipWaiting();
  } else if (data.type === 'UPDATE_STATUS') {
    port?.postMessage({ version: SW_VERSION, assets: VERSIONED_SHELL_ASSETS });
  } else if (data.type === 'UPDATE_PREPARE') {
    event.waitUntil(
      prepareUpdate()
        .then((ready) => {
          port?.postMessage({ version: SW_VERSION, ready, assets: VERSIONED_SHELL_ASSETS });
        })
        .catch(() => port?.postMessage({ version: SW_VERSION, ready: false, assets: VERSIONED_SHELL_ASSETS })),
    );
  } else if (data.type === 'PACK_STATUS') {
    event.waitUntil(readPackState().then((state) => broadcast({ type: 'PACK_STATUS', state })));
  } else if (data.type === 'CACHE_PACK' && data.classId) {
    event.waitUntil(cacheClassPack(String(data.classId)));
  } else if (data.type === 'RETRY_MISSING' && data.classId) {
    const urls = Array.isArray(data.urls) ? data.urls : null;
    event.waitUntil(cacheClassPack(String(data.classId), { onlyUrls: urls }));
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
    if (event.notification.data?.nudgeId) {
      const cache = await caches.open(NUDGE_CACHE);
      const state = await readNudgeState(cache);
      if (event.action === 'later') {
        await saveNudgeState(cache, { ...state, snoozeUntil: Date.now() + 18 * HOUR, ignored: Math.max(0, (state.ignored || 1) - 1) });
        return;
      }
      await saveNudgeState(cache, { ...state, clickedAt: Date.now(), ignored: 0 });
    }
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
    if (url.pathname !== '/' && url.pathname !== '/index.html') return;
    empreintes.clear();
    const prepared = preparedPage;
    preparedPage = null;
    if (prepared && Date.now() < prepared.until) {
      event.respondWith(prepared.page);
      return;
    }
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

  // Ressources immuables (WASM, polices, icônes, SVG) : la bonne version gardée, puis le réseau ; sans réseau, ce qu'on a.
  if (/\.(wasm|woff2?|ttf|png|webp|ico|svg)$/i.test(url.pathname)) {
    event.respondWith(
      memeVersion(req).then((hit) => {
        if (hit) return hit;
        return fetch(req).then((resp) => {
          if (resp.ok) event.waitUntil(range(req, resp.clone()).catch(() => {}));
          return resp;
        }).catch(async (e) => {
          const ancien = await matchAnyCache(req);
          if (ancien) return ancien;
          throw e;
        });
      }),
    );
    return;
  }

  // Données pédagogiques (/public/data/...) : la copie gardée si elle est celle publiée, sans attendre
  // le réseau ; sinon le réseau, et la dernière copie connue s'il manque.
  if (url.pathname.startsWith('/public/data/')) {
    const force = url.search || req.cache === 'reload' || req.cache === 'no-store';
    event.respondWith((async () => {
      const cache = await caches.open(PACK_CACHE);
      const hit = force ? null : await aJour(cache, url.pathname);
      if (hit) return hit;
      try {
        const resp = await fetch(req);
        const type = resp.headers.get('content-type') || '';
        if (resp.ok && !type.includes('text/html')) {
          const copy = resp.clone();
          event.waitUntil(copy.arrayBuffer().then((buf) => garde(cache, url.pathname, buf, type)).catch(() => {}));
        }
        return resp;
      } catch {
        return matchAnyCache(req);
      }
    })());
    return;
  }

  // CSS, JS, manifeste : réseau d'abord avec repli cache (tolérant aux paramètres ?v=).
  event.respondWith(
    fetch(req)
      .then((resp) => {
        if (resp.ok) event.waitUntil(range(req, resp.clone()).catch(() => {}));
        return resp;
      })
      .catch(() => matchAnyCache(req)),
  );
});
