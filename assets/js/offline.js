// offline.js — Kit hors ligne de l'espace élève & sauvegardes locales sûres :
//   1. File d'envoi persistante (IndexedDB) avec propriétaire (`ownerId`), `opId` et lot `inFlight`.
//   2. Contenu hors ligne par classe piloté par `/public/data/offline-packs.json` avec états fidèles
//      (downloading, ready, updatePending, incomplete + reprise ciblée, quota).
//   3. Sauvegarde de brouillons Studio (IndexedDB) même lorsque le JSON est temporairement invalide.
//   4. Stockage persistant (`navigator.storage.persist`) et écriture localStorage tolérante au quota.

import { createStore, get as idbGet, set as idbSet, del as idbDel, keys as idbKeys } from 'idb-keyval';

const DB_NAME = 'mathix-offline';
const STORE = 'outbox';

const idb = typeof indexedDB === 'undefined' ? null : createStore(DB_NAME, STORE);

const LS_FALLBACK = 'mathplus:outbox';
const DRAFT_PREFIX = 'studio-draft:';

/**
 * Enregistre l'état complet de la file d'envoi (namespaces, événements, lot en cours `inFlight`,
 * identifiant du propriétaire `ownerId` et identifiant d'opération `opId`).
 */
export async function outboxSave(scope, { namespaces, events, inFlight = null, ownerId = '', opId = '', body = null, anonymous = false }) {
  const hasPending = Boolean(Object.keys(namespaces || {}).length || (events || []).length);
  const hasInFlight = Boolean(inFlight && (Object.keys(inFlight.namespaces || {}).length || (inFlight.events || []).length));
  const empty = !hasPending && !hasInFlight;
  const entry = empty
    ? null
    : {
        seq: Date.now() + Math.random(),
        updatedAt: Date.now(),
        ownerId: String(ownerId || ''),
        opId: String(opId || ''),
        namespaces: namespaces || {},
        events: Array.isArray(events) ? events : [],
        inFlight: hasInFlight ? inFlight : null,
        body: body || null,
        anonymous: Boolean(anonymous),
      };
  try {
    if (!idb) throw new Error('indexedDB indisponible');
    await (entry ? idbSet(scope, entry, idb) : idbDel(scope, idb));
  } catch {
    safeLocalSet(`${LS_FALLBACK}:${scope}`, entry ? JSON.stringify(entry) : null);
  }
}

export async function outboxLoad(scope) {
  try {
    const v = idb ? await idbGet(scope, idb) : null;
    if (v) return v;
  } catch {}
  try {
    const raw = localStorage.getItem(`${LS_FALLBACK}:${scope}`);
    return raw ? JSON.parse(raw) : null;
  } catch {
    return null;
  }
}

export async function outboxClear(scope) {
  try {
    if (idb) await idbDel(scope, idb);
  } catch {}
  safeLocalSet(`${LS_FALLBACK}:${scope}`, null);
}

/* ── Brouillons locaux Studio (IndexedDB, survit aux rechargements) ────── */

export async function studioDraftSave(docKey, { ownerId = '', raw = '', docPath = '', title = '', valid = true } = {}) {
  if (!docKey) return false;
  const key = `${DRAFT_PREFIX}${String(docKey)}`;
  const entry = {
    ownerId: String(ownerId || ''),
    docPath: String(docPath || ''),
    title: String(title || ''),
    raw: String(raw ?? ''),
    valid: Boolean(valid),
    updatedAt: Date.now(),
  };
  try {
    if (!idb) throw new Error('indexedDB indisponible');
    await idbSet(key, entry, idb);
    return true;
  } catch {
    return safeLocalSet(`mathplus:${key}`, JSON.stringify(entry));
  }
}

export async function studioDraftLoad(docKey) {
  if (!docKey) return null;
  const key = `${DRAFT_PREFIX}${String(docKey)}`;
  try {
    const v = idb ? await idbGet(key, idb) : null;
    if (v) return v;
  } catch {}
  try {
    const raw = localStorage.getItem(`mathplus:${key}`);
    return raw ? JSON.parse(raw) : null;
  } catch {
    return null;
  }
}

export async function studioDraftClear(docKey) {
  if (!docKey) return;
  const key = `${DRAFT_PREFIX}${String(docKey)}`;
  try {
    if (idb) await idbDel(key, idb);
  } catch {}
  safeLocalSet(`mathplus:${key}`, null);
}

export async function studioDraftList(ownerId = '') {
  const out = [];
  try {
    if (idb) {
      const allKeys = await idbKeys(idb);
      for (const k of allKeys) {
        if (typeof k === 'string' && k.startsWith(DRAFT_PREFIX)) {
          const val = await idbGet(k, idb);
          if (val && (!ownerId || !val.ownerId || val.ownerId === ownerId)) {
            out.push({ key: k.slice(DRAFT_PREFIX.length), ...val });
          }
        }
      }
    }
  } catch {}
  return out.sort((a, b) => (b.updatedAt || 0) - (a.updatedAt || 0));
}

/* ── localStorage tolérant au quota ──────────────────────────────────── */

const EVICTABLE_PREFIXES = ['mathplus:activity', 'mathplus:notif-seen', 'mathplus:studio:history'];

export function safeLocalSet(key, value, store = localStorage) {
  try {
    if (value === null || value === undefined) store.removeItem(key);
    else store.setItem(key, String(value));
    return true;
  } catch (err) {
    if (!isQuotaError(err)) return false;
    for (let i = store.length - 1; i >= 0; i--) {
      const k = store.key(i);
      if (k && k !== key && EVICTABLE_PREFIXES.some((p) => k.startsWith(p))) store.removeItem(k);
    }
    try {
      store.setItem(key, String(value));
      return true;
    } catch {
      return false;
    }
  }
}

function isQuotaError(err) {
  return err && (err.name === 'QuotaExceededError' || err.code === 22 || err.code === 1014);
}

/* ── Stockage persistant ─────────────────────────────────────────────── */

export async function requestPersistentStorage() {
  try {
    if (!navigator.storage?.persist) return false;
    if (await navigator.storage.persisted()) return true;
    return await navigator.storage.persist();
  } catch {
    return false;
  }
}

/* ── Boîte « Application Mathix » (Paramètres) ───────────────────────── */

const T = {
  fr: {
    sub: 'Accès rapide et hors ligne',
    subNoInstall: 'Classe utilisable sans connexion',
    ready: (mb) => `Classe disponible hors ligne · ${mb} Mo`,
    updatePending: (mb) => `Disponible hors ligne (${mb} Mo) · mise à jour en attente`,
    incomplete: (n) => `Incomplet · ${n} fichier(s) manquant(s)`,
    quota: 'Stockage insuffisant pour le pack hors ligne',
    progress: (d, t) => `Préparation hors ligne… ${d}/${t}`,
    install: 'Installer',
    download: 'Hors ligne',
    resume: 'Reprendre',
    update: 'Mettre à jour',
    retry: 'Réessayer',
    done: 'Classe disponible hors ligne',
    partial: (n) => `Téléchargement incomplet (${n} manquant(s)) : reprenez en ligne`,
    quotaToast: 'Stockage insuffisant sur cet appareil pour terminer le téléchargement hors ligne',
    offline: 'Hors ligne : vos progrès sont enregistrés sur cet appareil',
    iosHint: 'iPhone : Partager → « Sur l’écran d’accueil »',
  },
  ar: {
    sub: 'وصول سريع وعمل دون إنترنت',
    subNoInstall: 'المستوى متاح دون اتصال',
    ready: (mb) => `المستوى متاح دون إنترنت · ${mb} م.ب`,
    updatePending: (mb) => `متاح دون إنترنت (${mb} م.ب) · تحديث قيد الانتظار`,
    incomplete: (n) => `غير مكتمل · ${n} ملف(ات) مفقودة`,
    quota: 'المساحة غير كافية لحفظ المستوى دون إنترنت',
    progress: (d, t) => `التحضير دون إنترنت… ${d}/${t}`,
    install: 'تثبيت',
    download: 'دون إنترنت',
    resume: 'متابعة',
    update: 'تحديث',
    retry: 'إعادة المحاولة',
    done: 'المستوى متاح دون إنترنت',
    partial: (n) => `تنزيل غير مكتمل (${n} مفقود): أعد المحاولة عند الاتصال`,
    quotaToast: 'المساحة غير كافية على هذا الجهاز لإتمام التنزيل دون إنترنت',
    offline: 'دون اتصال: يتم حفظ تقدمك على هذا الجهاز',
    iosHint: 'iPhone: مشاركة ← «إضافة إلى الشاشة الرئيسية»',
  },
};

const lang = () => (document.documentElement.lang === 'ar' ? 'ar' : 'fr');
const t = () => T[lang()];

function currentClassId() {
  const sel = document.getElementById('set-class-select');
  if (sel && sel.value) return sel.value;
  try {
    const p = JSON.parse(localStorage.getItem('mathplus:profile') || '{}');
    if (p?.classId) return p.classId;
    if (p?.cls) return p.cls;
  } catch {}
  const hashMatch = String(location.hash || '').match(/^#\/eleve\/([^/?#]+)/);
  return hashMatch ? decodeURIComponent(hashMatch[1]) : '';
}

function isPackReady(entry) {
  if (!entry || typeof entry !== 'object') return false;
  if (entry.status) return entry.status === 'ready';
  // Compatibilité avec un éventuel état hérité sans champ `status`
  return Boolean(entry.files > 0 && !(entry.missing?.length));
}

const hasSW = () => typeof navigator !== 'undefined' && 'serviceWorker' in navigator && location.protocol !== 'file:';
let packState = {};
let packProgress = null;
let installPrompt = null;
let toast = () => {};
let packManual = false;

function isIos() {
  const ua = navigator.userAgent || '';
  return /iphone|ipad|ipod/i.test(ua) || (ua.includes('Macintosh') && navigator.maxTouchPoints > 1);
}

function isStandalone() {
  return Boolean(
    window.matchMedia?.('(display-mode: fullscreen)').matches
    || window.matchMedia?.('(display-mode: standalone)').matches
    || navigator.standalone === true,
  );
}

function postToSW(msg) {
  if (!hasSW()) return;
  navigator.serviceWorker.ready.then((reg) => reg.active?.postMessage(msg)).catch(() => {});
}

function startPack(classId = currentClassId(), { onlyMissing = false } = {}) {
  if (!classId || !hasSW() || (packProgress && packProgress.classId === classId)) return;
  const saved = packState[classId];
  const missingList = onlyMissing && Array.isArray(saved?.missing) ? saved.missing : null;
  packProgress = { classId, done: 0, total: missingList ? missingList.length : (saved?.total || 0) };
  renderPwaBox();
  requestPersistentStorage();
  if (missingList && missingList.length) {
    postToSW({ type: 'RETRY_MISSING', classId, urls: missingList });
  } else {
    postToSW({ type: 'CACHE_PACK', classId });
  }
  navigator.serviceWorker.ready
    .then((reg) => reg.periodicSync?.register('mx-packs', { minInterval: 24 * 3600 * 1000 }))
    .catch(() => {});
}

/** Met à jour la boîte existante `#set-pwa-box` (visibilité, sous-titre, bouton). */
export function renderPwaBox() {
  const box = document.getElementById('set-pwa-box');
  if (!box) return;
  const sub = document.getElementById('set-pwa-sub');
  const btn = document.getElementById('btn-pwa-install');
  const L = t();
  const cid = currentClassId();
  const saved = cid ? packState[cid] : null;
  const ready = isPackReady(saved);
  const updatePending = Boolean(ready && saved?.updatePending);
  const incomplete = Boolean(saved && saved.status === 'incomplete');
  const quotaHit = Boolean(saved && saved.status === 'quota');
  const busy = packProgress && packProgress.classId === cid;
  const promptEv = installPrompt || window.__mxInstall || null;

  if (!hasSW()) {
    box.hidden = true;
    return;
  }

  const iosInstallable = isIos() && !isStandalone() && !promptEv;
  const needsAction = Boolean(promptEv || iosInstallable || busy || !cid || !ready || updatePending || incomplete || quotaHit);
  box.hidden = !needsAction && ready;

  const mb = Math.max(0.1, (saved?.bytes || 0) / 1048576).toFixed(1);
  let subText = promptEv ? L.sub : L.subNoInstall;
  if (busy) subText = L.progress(packProgress.done || 0, packProgress.total || 0);
  else if (quotaHit) subText = L.quota;
  else if (incomplete) subText = L.incomplete((saved?.missing || []).length || Math.max(1, (saved?.total || 0) - (saved?.files || 0)));
  else if (updatePending) subText = L.updatePending(mb);
  else if (ready) subText = L.ready(mb);
  else if (iosInstallable) subText = L.iosHint;
  if (sub) sub.textContent = subText;

  if (btn) {
    if (promptEv || iosInstallable) btn.textContent = L.install;
    else if (quotaHit) btn.textContent = L.retry;
    else if (incomplete) btn.textContent = L.resume;
    else if (updatePending) btn.textContent = L.update;
    else btn.textContent = L.download;

    btn.hidden = !promptEv && !iosInstallable && (!cid || (ready && !updatePending && !incomplete && !quotaHit));
    btn.disabled = Boolean(busy) && !promptEv && !iosInstallable;
  }
}

/** Mémorise (ou oublie) l'invite d'installation native `beforeinstallprompt`. */
export function setInstallPrompt(ev) {
  installPrompt = ev || null;
  renderPwaBox();
}

/** Clic sur le bouton de la boîte : installer si possible, sinon préparer/reprendre la classe hors ligne. */
export function handlePwaButton() {
  packManual = true;
  const ev = installPrompt || window.__mxInstall || null;
  if (ev) {
    installPrompt = null;
    window.__mxInstall = null;
    renderPwaBox();
    import('./pwa-display.js').then((m) => m.setDeferredInstallPrompt?.(null)).catch(() => {});
    Promise.resolve(ev.prompt?.())
      .then(() => ev.userChoice)
      .then((choice) => {
        if (choice?.outcome === 'accepted') startPack();
      })
      .catch(() => {});
    return;
  }
  if (isIos() && !isStandalone()) {
    import('./pwa-display.js').then((m) => m.triggerInAppInstall?.()).catch(() => {});
    return;
  }
  const cid = currentClassId();
  const saved = cid ? packState[cid] : null;
  const onlyMissing = Boolean(saved && saved.status === 'incomplete' && Array.isArray(saved.missing) && saved.missing.length > 0);
  startPack(cid, { onlyMissing });
}

/**
 * Branche le kit hors ligne sur la page élève. `showToast(message, tone)` est fourni par l'hôte.
 */
export function initOfflineKit({ showToast }) {
  toast = showToast;
  window.addEventListener('offline', () => toast(t().offline, 'warn'));
  window.addEventListener('online', () => postToSW({ type: 'PACK_CHECK' }));
  window.addEventListener('hashchange', () => {
    renderPwaBox();
    const cid = currentClassId();
    if (isStandalone() && cid && !isPackReady(packState[cid])) startPack(cid);
  });
  window.addEventListener('appinstalled', () => {
    installPrompt = null;
    window.__mxInstall = null;
    startPack();
  });
  new MutationObserver(renderPwaBox).observe(document.documentElement, { attributes: true, attributeFilter: ['lang'] });
  document.addEventListener('change', (e) => {
    if (e.target instanceof Element && e.target.id === 'set-class-select') renderPwaBox();
  });

  if (!hasSW()) return;

  navigator.serviceWorker.addEventListener('message', (ev) => {
    const d = ev.data || {};
    if (d.type === 'PACK_STATUS') {
      packState = d.state || {};
      renderPwaBox();
      const cid = currentClassId();
      if (isStandalone() && cid && !isPackReady(packState[cid]) && packState[cid]?.status !== 'quota') {
        startPack(cid, { onlyMissing: packState[cid]?.status === 'incomplete' });
      }
    } else if (d.type === 'PACK_PROGRESS') {
      packProgress = d;
      renderPwaBox();
    } else if (d.type === 'PACK_DONE') {
      packProgress = null;
      if (packManual) {
        if (d.ok) toast(t().done, 'ok');
        else if (d.quota) toast(t().quotaToast, 'err');
        else if (d.failed) toast(t().partial(d.failed), 'warn');
      }
      packManual = false;
      postToSW({ type: 'PACK_STATUS' });
    }
  });

  if (isStandalone()) requestPersistentStorage();
  navigator.serviceWorker.ready.then(() => postToSW({ type: 'PACK_STATUS' })).catch(() => {});
}
