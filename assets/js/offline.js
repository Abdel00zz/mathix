// offline.js — Kit hors ligne de l'espace élève :
//   1. File d'envoi persistante (IndexedDB) : les écritures de synchronisation survivent à la
//      fermeture de l'onglet et à une coupure réseau ; rejouées au retour en ligne (Background Sync).
//   2. Packs hors ligne par classe : téléchargement/suppression du corpus d'une classe via le SW.
//   3. Stockage persistant (`navigator.storage.persist`) et écriture localStorage tolérante au quota.
//   4. Indicateur de connectivité et aide à l'installation sur iOS (pas de `beforeinstallprompt`).

const DB_NAME = 'mathix-offline';
const STORE = 'outbox';

/* ── IndexedDB minimal (sans dépendance) ─────────────────────────────── */

let dbPromise = null;
function openDb() {
  if (dbPromise) return dbPromise;
  dbPromise = new Promise((resolve, reject) => {
    if (typeof indexedDB === 'undefined') {
      reject(new Error('indexedDB indisponible'));
      return;
    }
    const req = indexedDB.open(DB_NAME, 1);
    req.onupgradeneeded = () => {
      if (!req.result.objectStoreNames.contains(STORE)) req.result.createObjectStore(STORE);
    };
    req.onsuccess = () => resolve(req.result);
    req.onerror = () => reject(req.error);
  }).catch((err) => {
    dbPromise = null;
    throw err;
  });
  return dbPromise;
}

function tx(mode, fn) {
  return openDb().then((db) => new Promise((resolve, reject) => {
    const t = db.transaction(STORE, mode);
    let out;
    Promise.resolve(fn(t.objectStore(STORE), (v) => { out = v; })).catch(reject);
    t.oncomplete = () => resolve(out);
    t.onerror = () => reject(t.error);
    t.onabort = () => reject(t.error);
  }));
}

const LS_FALLBACK = 'mathplus:outbox';

/**
 * Enregistre l'état complet de la file d'envoi (namespaces + événements en attente).
 * `anonymous` indique que l'envoi ne nécessite pas de jeton : le SW peut alors le rejouer seul.
 */
export async function outboxSave(scope, { namespaces, events, body, anonymous }) {
  const empty = !Object.keys(namespaces || {}).length && !(events || []).length;
  const entry = empty ? null : { seq: Date.now() + Math.random(), namespaces, events, body, anonymous: Boolean(anonymous) };
  try {
    await tx('readwrite', (store) => {
      if (entry) store.put(entry, scope);
      else store.delete(scope);
    });
    if (entry && anonymous) registerBackgroundSync('mx-outbox');
  } catch {
    // IndexedDB indisponible (navigation privée Firefox ancienne…) : repli localStorage.
    safeLocalSet(`${LS_FALLBACK}:${scope}`, entry ? JSON.stringify(entry) : null);
  }
}

export async function outboxLoad(scope) {
  try {
    const v = await tx('readonly', (store, done) => {
      const r = store.get(scope);
      r.onsuccess = () => done(r.result || null);
    });
    if (v) return v;
  } catch {}
  try {
    const raw = localStorage.getItem(`${LS_FALLBACK}:${scope}`);
    return raw ? JSON.parse(raw) : null;
  } catch {
    return null;
  }
}

function registerBackgroundSync(tag) {
  if (!('serviceWorker' in navigator)) return;
  navigator.serviceWorker.ready
    .then((reg) => reg.sync?.register(tag))
    .catch(() => {});
}

/* ── localStorage tolérant au quota ──────────────────────────────────── */

// Clés reconstructibles qu'on peut sacrifier pour libérer de la place (jamais la progression).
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

/* ── Packs hors ligne (UI Paramètres) ────────────────────────────────── */

const T = {
  fr: {
    title: 'Hors ligne',
    none: 'Téléchargez la classe pour réviser sans connexion.',
    noClass: 'Choisissez d’abord une classe.',
    ready: (mb, d) => `Disponible hors ligne · ${mb} Mo · ${d}`,
    stale: 'Nouvelle version du contenu : mise à jour automatique en cours.',
    progress: (d, t) => `Téléchargement… ${d}/${t}`,
    dl: 'Télécharger',
    del: 'Retirer',
    done: 'Classe disponible hors ligne',
    partial: (n) => `Téléchargement incomplet (${n} fichier(s)) : réessayez en ligne`,
    offline: 'Hors ligne : vos progrès sont enregistrés sur cet appareil',
    online: 'De retour en ligne : synchronisation…',
    update: 'Nouvelle version de Mathix installée : elle s’appliquera à la prochaine ouverture.',
    iosHint: 'Sur iPhone : Partager → « Sur l’écran d’accueil »',
  },
  ar: {
    title: 'دون إنترنت',
    none: 'حمّل المستوى للمراجعة دون اتصال.',
    noClass: 'اختر المستوى الدراسي أولاً.',
    ready: (mb, d) => `متاح دون إنترنت · ${mb} م.ب · ${d}`,
    stale: 'نسخة جديدة من المحتوى: يجري التحديث تلقائياً.',
    progress: (d, t) => `جارٍ التحميل… ${d}/${t}`,
    dl: 'تحميل',
    del: 'حذف',
    done: 'المستوى متاح دون إنترنت',
    partial: (n) => `تحميل غير مكتمل (${n} ملف): أعد المحاولة عند الاتصال`,
    offline: 'دون اتصال: يتم حفظ تقدمك على هذا الجهاز',
    online: 'عاد الاتصال: جارٍ المزامنة…',
    update: 'تم تثبيت نسخة جديدة من Mathix: ستُطبَّق عند الفتح القادم.',
    iosHint: 'على iPhone: مشاركة ← «إضافة إلى الشاشة الرئيسية»',
  },
};

const lang = () => (document.documentElement.lang === 'ar' ? 'ar' : 'fr');
const t = () => T[lang()];

function currentClassId() {
  const sel = document.getElementById('set-class-select');
  if (sel && sel.value) return sel.value;
  try {
    return JSON.parse(localStorage.getItem('mathplus:profile') || '{}').classId || '';
  } catch {
    return '';
  }
}

let packState = {};
let packIndex = null;
let packProgress = null;

function fmtDate(ts) {
  try {
    return new Date(ts).toLocaleDateString(lang() === 'ar' ? 'ar-MA' : 'fr-FR', { day: 'numeric', month: 'short' });
  } catch {
    return '';
  }
}

function renderPackBox() {
  const box = document.getElementById('set-offline-box');
  if (!box) return;
  box.hidden = false;
  const status = document.getElementById('set-offline-status');
  const bar = document.getElementById('set-offline-progress');
  const dl = document.getElementById('btn-offline-dl');
  const del = document.getElementById('btn-offline-del');
  const title = box.querySelector('[data-offline-title]');
  const L = t();
  if (title) title.textContent = L.title;
  if (dl) dl.textContent = L.dl;
  if (del) del.textContent = L.del;

  const cid = currentClassId();
  const saved = cid ? packState[cid] : null;
  const latest = cid && packIndex ? packIndex[cid] : null;
  if (bar) bar.hidden = !packProgress || packProgress.classId !== cid;
  if (packProgress && packProgress.classId === cid) {
    if (bar) { bar.max = packProgress.total || 1; bar.value = packProgress.done || 0; }
    if (status) status.textContent = L.progress(packProgress.done || 0, packProgress.total || 0);
    if (dl) dl.disabled = true;
    if (del) del.hidden = true;
    return;
  }
  if (dl) dl.disabled = !cid;
  if (!cid) {
    if (status) status.textContent = L.noClass;
    if (del) del.hidden = true;
    return;
  }
  if (saved) {
    const mb = ((saved.bytes || 0) / 1048576).toFixed(1);
    if (status) status.textContent = latest && latest.version !== saved.version ? L.stale : L.ready(mb, fmtDate(saved.savedAt));
    if (dl) dl.hidden = true;
    if (del) del.hidden = false;
  } else {
    if (status) status.textContent = L.none;
    if (dl) dl.hidden = false;
    if (del) del.hidden = true;
  }
}

function postToSW(msg) {
  if (!('serviceWorker' in navigator)) return false;
  navigator.serviceWorker.ready.then((reg) => reg.active?.postMessage(msg)).catch(() => {});
  return true;
}

function isIos() {
  const ua = navigator.userAgent || '';
  return /iphone|ipad|ipod/i.test(ua) || (ua.includes('Macintosh') && navigator.maxTouchPoints > 1);
}

function isStandalone() {
  return window.matchMedia?.('(display-mode: standalone)').matches || navigator.standalone === true;
}

/**
 * Branche le kit hors ligne sur la page élève. `showToast(message, tone)` est fourni par l'hôte.
 */
export function initOfflineKit({ showToast, onBackOnline }) {
  const hasSW = 'serviceWorker' in navigator && location.protocol !== 'file:';

  // Indicateur de connectivité (classe CSS + toasts discrets).
  const applyNet = () => document.documentElement.toggleAttribute('data-offline', !navigator.onLine);
  applyNet();
  window.addEventListener('offline', () => {
    applyNet();
    showToast(t().offline, 'warn');
  });
  window.addEventListener('online', () => {
    applyNet();
    showToast(t().online, 'ok');
    onBackOnline?.();
  });

  if (!hasSW) return;

  navigator.serviceWorker.addEventListener('message', (ev) => {
    const d = ev.data || {};
    if (d.type === 'PACK_STATUS') {
      packState = d.state || {};
      packIndex = d.index || packIndex;
      renderPackBox();
    } else if (d.type === 'PACK_PROGRESS') {
      packProgress = d;
      renderPackBox();
    } else if (d.type === 'PACK_DONE') {
      packProgress = null;
      if (d.ok) showToast(t().done, 'ok');
      else if (d.failed) showToast(t().partial(d.failed), 'warn');
      postToSW({ type: 'PACK_STATUS' });
    } else if (d.type === 'SW_ACTIVATED' && navigator.serviceWorker.controller) {
      // Une nouvelle version a pris le contrôle d'une page déjà ouverte.
      showToast(t().update, 'ok');
    }
  });

  document.addEventListener('click', (e) => {
    const target = e.target instanceof Element ? e.target : null;
    if (!target) return;
    if (target.closest('#btn-offline-dl')) {
      const cid = currentClassId();
      if (!cid) return;
      packProgress = { classId: cid, done: 0, total: 0 };
      renderPackBox();
      requestPersistentStorage();
      postToSW({ type: 'CACHE_PACK', classId: cid });
      // Mise à jour périodique des packs (Chrome Android installé uniquement).
      navigator.serviceWorker.ready
        .then((reg) => reg.periodicSync?.register('mx-packs', { minInterval: 24 * 3600 * 1000 }))
        .catch(() => {});
    } else if (target.closest('#btn-offline-del')) {
      const cid = currentClassId();
      if (cid) postToSW({ type: 'DELETE_PACK', classId: cid });
    } else if (target.closest('#av')) {
      // Ouverture des Paramètres : rafraîchir l'état des packs.
      postToSW({ type: 'PACK_STATUS' });
    }
  });
  document.addEventListener('change', (e) => {
    if (e.target instanceof Element && e.target.id === 'set-class-select') renderPackBox();
  });

  // Aide à l'installation iOS (Safari n'émet pas `beforeinstallprompt`).
  if (isIos() && !isStandalone()) {
    const pwaBox = document.getElementById('set-pwa-box');
    const btn = document.getElementById('btn-pwa-install');
    const sub = pwaBox?.querySelector('small');
    if (pwaBox && btn && sub) {
      pwaBox.hidden = false;
      btn.hidden = true;
      sub.textContent = t().iosHint;
    }
  }

  // Les installations existantes réclament un stockage persistant (évite l'éviction iOS/Chrome).
  if (isStandalone()) requestPersistentStorage();
  navigator.serviceWorker.ready.then(() => postToSW({ type: 'PACK_STATUS' })).catch(() => {});
}
