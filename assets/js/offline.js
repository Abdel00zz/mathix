// offline.js — Kit hors ligne de l'espace élève :
//   1. File d'envoi persistante (IndexedDB) : les écritures de synchronisation survivent à la
//      fermeture de l'onglet et à une coupure réseau ; rejouées au retour en ligne (Background Sync).
//   2. Contenu hors ligne par classe, piloté depuis la boîte existante « Application Mathix »
//      des Paramètres (installer → la classe est aussi téléchargée ; sans invite d'installation,
//      le même bouton télécharge la classe). Aucun nouvel élément d'interface.
//   3. Stockage persistant (`navigator.storage.persist`) et écriture localStorage tolérante au quota.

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

/* ── Boîte « Application Mathix » (Paramètres) ───────────────────────── */

const T = {
  fr: {
    sub: 'Accès rapide et hors ligne',
    subNoInstall: 'Classe utilisable sans connexion',
    ready: (mb) => `Classe disponible hors ligne · ${mb} Mo`,
    progress: (d, t) => `Préparation hors ligne… ${d}/${t}`,
    install: 'Installer',
    download: 'Hors ligne',
    done: 'Classe disponible hors ligne',
    partial: (n) => `Préparation hors ligne incomplète (${n} fichier(s)) : réessayez en ligne`,
    offline: 'Hors ligne : vos progrès sont enregistrés sur cet appareil',
    update: 'Nouvelle version de Math en pratique installée : elle s’appliquera à la prochaine ouverture.',
    iosHint: 'iPhone : Partager → « Sur l’écran d’accueil »',
  },
  ar: {
    sub: 'وصول سريع وعمل دون إنترنت',
    subNoInstall: 'المستوى متاح دون اتصال',
    ready: (mb) => `المستوى متاح دون إنترنت · ${mb} م.ب`,
    progress: (d, t) => `التحضير دون إنترنت… ${d}/${t}`,
    install: 'تثبيت',
    download: 'دون إنترنت',
    done: 'المستوى متاح دون إنترنت',
    partial: (n) => `تحضير غير مكتمل (${n} ملف): أعد المحاولة عند الاتصال`,
    offline: 'دون اتصال: يتم حفظ تقدمك على هذا الجهاز',
    update: 'تم تثبيت نسخة جديدة من Math en pratique: ستُطبَّق عند الفتح القادم.',
    iosHint: 'iPhone: مشاركة ← «إضافة إلى الشاشة الرئيسية»',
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

const hasSW = () => typeof navigator !== 'undefined' && 'serviceWorker' in navigator && location.protocol !== 'file:';
let packState = {};
let packProgress = null;
let installPrompt = null;
let toast = () => {};

function isIos() {
  const ua = navigator.userAgent || '';
  return /iphone|ipad|ipod/i.test(ua) || (ua.includes('Macintosh') && navigator.maxTouchPoints > 1);
}

function isStandalone() {
  return window.matchMedia?.('(display-mode: standalone)').matches || navigator.standalone === true;
}

function postToSW(msg) {
  if (!hasSW()) return;
  navigator.serviceWorker.ready.then((reg) => reg.active?.postMessage(msg)).catch(() => {});
}

function startPack(classId = currentClassId()) {
  if (!classId || !hasSW() || (packProgress && packProgress.classId === classId)) return;
  packProgress = { classId, done: 0, total: 0 };
  renderPwaBox();
  requestPersistentStorage();
  postToSW({ type: 'CACHE_PACK', classId });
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
  const busy = packProgress && packProgress.classId === cid;

  if (!hasSW()) {
    box.hidden = true;
    return;
  }
  // Rien à proposer : application installée ou non installable, et classe déjà disponible.
  box.hidden = !installPrompt && !busy && (Boolean(saved) || !cid) && !(isIos() && !isStandalone());

  let subText = installPrompt ? L.sub : L.subNoInstall;
  if (busy) subText = L.progress(packProgress.done || 0, packProgress.total || 0);
  else if (saved) subText = L.ready(((saved.bytes || 0) / 1048576).toFixed(1));
  else if (isIos() && !isStandalone()) subText = L.iosHint;
  if (sub) sub.textContent = subText;

  if (btn) {
    btn.textContent = installPrompt ? L.install : L.download;
    btn.hidden = !installPrompt && (Boolean(saved) || !cid);
    btn.disabled = Boolean(busy) && !installPrompt;
  }
}

/** Mémorise (ou oublie) l'invite d'installation native `beforeinstallprompt`. */
export function setInstallPrompt(ev) {
  installPrompt = ev || null;
  renderPwaBox();
}

/** Clic sur le bouton de la boîte : installer si possible, sinon préparer la classe hors ligne. */
export function handlePwaButton() {
  if (installPrompt) {
    const ev = installPrompt;
    installPrompt = null;
    renderPwaBox();
    Promise.resolve(ev.prompt?.())
      .then(() => ev.userChoice)
      .then((choice) => {
        if (choice?.outcome === 'accepted') startPack();
      })
      .catch(() => {});
    return;
  }
  startPack();
}

/**
 * Branche le kit hors ligne sur la page élève. `showToast(message, tone)` est fourni par l'hôte.
 */
export function initOfflineKit({ showToast }) {
  toast = showToast;
  window.addEventListener('offline', () => toast(t().offline, 'warn'));
  window.addEventListener('online', () => postToSW({ type: 'PACK_CHECK' }));
  window.addEventListener('appinstalled', () => {
    installPrompt = null;
    startPack();
  });
  // Les libellés suivent la langue de l'interface.
  new MutationObserver(renderPwaBox).observe(document.documentElement, { attributes: true, attributeFilter: ['lang'] });
  document.addEventListener('change', (e) => {
    if (e.target instanceof Element && e.target.id === 'set-class-select') renderPwaBox();
  });

  if (!hasSW()) return;

  // Première visite : le SW prend le contrôle (clients.claim) puis annonce son activation ;
  // ce n'est pas une mise à jour, donc pas de message « nouvelle version ».
  const hadController = Boolean(navigator.serviceWorker.controller);
  navigator.serviceWorker.addEventListener('message', (ev) => {
    const d = ev.data || {};
    if (d.type === 'PACK_STATUS') {
      packState = d.state || {};
      renderPwaBox();
      // Application installée : la classe choisie est préparée hors ligne sans action de l'élève.
      if (isStandalone() && currentClassId() && !packState[currentClassId()]) startPack();
    } else if (d.type === 'PACK_PROGRESS') {
      packProgress = d;
      renderPwaBox();
    } else if (d.type === 'PACK_DONE') {
      packProgress = null;
      if (d.ok) toast(t().done, 'ok');
      else if (d.failed) toast(t().partial(d.failed), 'warn');
      postToSW({ type: 'PACK_STATUS' });
    } else if (d.type === 'SW_ACTIVATED' && hadController) {
      toast(t().update, 'ok');
    }
  });

  if (isStandalone()) requestPersistentStorage();
  navigator.serviceWorker.ready.then(() => postToSW({ type: 'PACK_STATUS' })).catch(() => {});
}
