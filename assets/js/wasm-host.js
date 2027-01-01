// Minimal browser-host shim for Mathix 100% Rust/WebAssembly frontend.
// All routing, state, rendering, LaTeX preprocessing, quiz grading, and studio logic live in Rust WASM.

import {
  handlePwaButton,
  initOfflineKit,
  outboxClear,
  outboxLoad,
  outboxSave,
  renderPwaBox,
  safeLocalSet,
  setInstallPrompt,
  studioDraftClear,
  studioDraftLoad,
  studioDraftSave,
} from './offline.js';
import {
  prepareSyncBatch,
  dedupeEvents,
  recoverOutboxEntry,
  restoreFailedBatch,
} from './outbox-logic.js';
import { hasRemoteEngine } from './engine-capabilities.js';
import { holdUpdate, initAppUpdate, settleAnimations } from './app-update.js';
import { initPwaDisplay, setDeferredInstallPrompt, syncSystemBarTheme } from './pwa-display.js';
import { enhanceHelpModalBody } from './help-colophon.js';
import { flushHeldLoaders, imagesPretes, mountLoaders, pageOuverte, pleinEcran, releaseLoader, runScene } from './stage.js';
import { acheveJauge, prechauffe, suis } from './qalam.js';
import { fitMedia } from './media-fit.js';
import { mountExpress, montrerFigures, syncExpress, showExpressSection } from './express/runtime.js';
import { monteAnimation } from './animation.js';
import { evaluateStepBatch } from './dashboard-progress.js';
import { computeFormulaFitRatio } from './print-range.js';

const enc = new TextEncoder();
const dec = new TextDecoder();

const metaScript = document.querySelector('script[data-wasm]');
const IS_ADMIN = metaScript?.dataset.admin === '1' || document.body?.dataset.v === 'admin';
const ROOT_PREFIX = IS_ADMIN ? '/' : '';
const WASM_URL = metaScript?.dataset.wasm || (IS_ADMIN ? '/engines/mathix_admin.wasm' : 'engines/mathix_app.wasm');

if (typeof window !== 'undefined' && !window.__mxFleckLoaded && window.CSS && 'paintWorklet' in window.CSS) {
  window.__mxFleckLoaded = true;
  try {
    window.CSS.paintWorklet.addModule(`${ROOT_PREFIX}assets/min/fleck-worklet.js?v=20261203ac`);
  } catch {
    // Graceful fallback handled in CSS when Paint Worklet is unavailable
  }
}

let wasm = null;
let useServerEngine = false;
let serverSessionId = '';
let engineQueue = Promise.resolve();
let MACROS = {};
let muted = false;
let timerId = null;
let ignoreHash = false;
let audioCtx = null;
let mountSeq = 0;
// Passage d'un exercice à l'autre dans une série (rail, ← →, balayage) : l'écran
// d'attente intermédiaire ne garde pas sa durée minimale, il s'efface dès que
// l'exercice est prêt.
let quickNavAt = -1e9;
const markQuickNav = () => { quickNavAt = performance.now(); };
let activeVT = null;
// Dernier point touché (clic, doigt) : origine du dévoilement de la page suivante.
let navOrigin = null;
document.addEventListener('pointerdown', (ev) => {
  if (ev.isPrimary) navOrigin = { x: ev.clientX, y: ev.clientY, t: performance.now() };
}, { capture: true, passive: true });

/** La navigation montée par `e` passe-t-elle par une View Transition ? */
function navUsesVT(e) {
  return (e.navKind || e.transition || 'none') !== 'none'
    && !document.hidden
    && performance.now() - quickNavAt >= 6000
    && typeof document.startViewTransition === 'function';
}

/**
 * Navigation animée : la vue (`body[data-v]`), la section (couleur), la barre latérale
 * et le titre changent DANS la transition et non avant la capture de l'ancien écran,
 * sans quoi fond et couleurs basculeraient d'un coup avant l'animation.
 * Les effets concernés sont mis de côté et rejoués par le montage.
 */
function deferShellIntoNav(effects) {
  const mount = effects.find((e) => e.type === 'mount' && navUsesVT(e));
  if (!mount || window.__mxThemeOrigin) return null;
  const body = document.body;
  const deferred = effects.filter(
    (e) => e.type === 'sync-shell' || (e.type === 'set-attr' && e.selector === 'body'),
  );
  if (!deferred.length) return null;
  let reveal = false;
  let sb = '';
  for (const e of deferred) {
    if (e.type === 'sync-shell') {
      if (e.view && e.view !== body.dataset.v) reveal = true;
      if (!IS_ADMIN && typeof e.hasSb === 'boolean') {
        const next = e.hasSb ? '1' : '0';
        if ((body.dataset.hasSb || '') !== next) sb = next === '1' ? 'in' : 'out';
      }
    }
    // Changement de section (onglet) : simple fondu de la scène, pas de dévoilement.
  }
  mount.deferred = deferred;
  mount.reveal = reveal || Boolean(sb);
  mount.sb = sb;
  return new Set(deferred);
}

/** Téléphone ou tablette : profil de transition court (CSS), sans clip-path. */
const navLiteMq = window.matchMedia?.('(max-width: 1024px), (pointer: coarse)');
/** Tiroir latéral mobile (<= 720px) : même requête que components.css, base.css et dashboard.css. */
const sbDrawerMq = window.matchMedia?.('(max-width: 720px)');
let closeSbDrawerFn = () => {};
let hideSbTipFn = () => {};

/**
 * Dévoilement circulaire du nouveau fond depuis le point touché (bureau seulement).
 * Seuls clip-path (nouvelle page) et transform (ancienne) sont animés : aucun filtre.
 */
function playNavReveal(vt, navKind) {
  if (navLiteMq?.matches) return;
  const root = document.documentElement;
  const w = window.innerWidth;
  const h = window.innerHeight;
  const o = navOrigin && performance.now() - navOrigin.t < 2500
    ? navOrigin
    : { x: w / 2, y: navKind === 'drill-out' ? 0 : h * 0.3 };
  const r = Math.ceil(Math.hypot(Math.max(o.x, w - o.x), Math.max(o.y, h - o.y)));
  vt.ready
    .then(() => {
      const ease = 'cubic-bezier(0.65, 0, 0.25, 1)';
      root.animate(
        { clipPath: [`circle(0px at ${o.x}px ${o.y}px)`, `circle(${r}px at ${o.x}px ${o.y}px)`] },
        { duration: 440, easing: ease, pseudoElement: '::view-transition-new(root)' },
      );
      root.animate(
        { transform: ['scale(1)', 'scale(0.98)'], opacity: [1, 0.6] },
        { duration: 440, easing: ease, pseudoElement: '::view-transition-old(root)' },
      );
    })
    .catch(() => {});
}
let activeSheetHash = '';
let revealedBlanksSet = new Set();
let revealAllBlanks = false;
let isBulkDetailsToggle = false;

// Single-flight JSON fetch deduplication & in-memory cache
const jsonCache = new Map();
const inFlightFetches = new Map();

// Bidirectional Cloud Sync & Server Auth (adminToken & studentToken stay strictly in JS memory)
let adminToken = null;
let adminTokenExpiresAt = 0;
let studentToken = null;
let sessionPending = false;
let activeStudentUid = null;
let lastSyncRev = 0;
let lastStRev = 0;
let lastPullAt = 0;
let syncPollId = null;
let pushTimerId = null;
let pullInFlight = false;
let pushInFlight = false;
let pushRetryNeeded = false;
// Envoi refusé (401/403) : la file attend la reconnexion de l'élève pour repartir.
let authBlockedPush = false;
const pendingNamespaces = new Map();
// Dernière valeur de chaque espace acceptée par le serveur (texte JSON exact). Une écriture
// identique n'est pas renvoyée : le serveur l'a déjà, et la renvoyer créerait une boucle
// d'envois si sa fusion et celle du poste divergeaient sur un détail.
const ackedNamespaces = new Map();
const pendingEvents = [];
const sentEventKeys = new Set();
let lastSettingsAuth = { account: null, expired: false };
let settingsLookBefore = null;
let storageFullWarned = false;

function syncLangControl(rootEl, lang) {
  const nextLang = lang === 'ar' ? 'ar' : 'fr';
  const scope = rootEl || document;
  const deck = scope.querySelector('#set-lang-chips');
  if (deck) deck.dataset.lang = nextLang;
  const langVal = scope.querySelector('#set-lang-val');
  if (langVal instanceof HTMLInputElement) langVal.value = nextLang;
  for (const btn of scope.querySelectorAll('.mx-lang-card[data-lang]')) {
    const active = btn.dataset.lang === nextLang;
    btn.classList.toggle('is-active', active);
    btn.setAttribute('aria-checked', String(active));
  }
  for (const cap of document.querySelectorAll('[data-lang-capsule]')) {
    cap.dataset.lang = nextLang;
    for (const pill of cap.querySelectorAll('.mx-lang-pill[data-lang]')) {
      const active = pill.dataset.lang === nextLang;
      pill.classList.toggle('is-active', active);
      pill.setAttribute('aria-checked', String(active));
    }
  }
}

function renderSettingsGoogleBox(lang) {
  const gBox = document.getElementById('set-google-box');
  if (!gBox) return;
  const isAr = lang === 'ar';
  const { account, expired } = lastSettingsAuth;
  let title = isAr ? 'حساب التلميذ' : 'Compte élève';
  let sub = isAr ? 'الهاتف أو Google لحفظ تقدمك' : 'Téléphone ou Google, pour garder votre progression';
  if (account) {
    title = account.displayName || account.phone || account.email || title;
    sub = expired
      ? isAr ? 'انتهت الجلسة' : 'Session terminée'
      : account.phone || account.email || (isAr ? 'متزامن عبر الإنترنت' : 'Synchronisé en ligne');
  }
  const [action, label] = !account
    ? ['go-login', isAr ? 'تسجيل الدخول' : 'Se connecter']
    : expired
      ? ['go-login', isAr ? 'سجل الدخول' : 'Se reconnecter']
      : ['student-logout', isAr ? 'خروج' : 'Déconnexion'];
  gBox.innerHTML =
    (account ? '<span class="set-avatar" aria-hidden="true"></span>' : '') +
    '<div class="set-row__text"><span class="set-row__title ar-auto"></span><span class="set-row__sub ar-auto"></span></div>' +
    `<button type="button" class="btn sm ar-auto" data-action="${action}">${label}</button>`;
  if (account) gBox.querySelector('.set-avatar').textContent = (Array.from(title.trim())[0] || '•').toUpperCase();
  gBox.querySelector('.set-row__title').textContent = title;
  const subEl = gBox.querySelector('.set-row__sub');
  subEl.textContent = sub;
  if (account?.phone && !expired) subEl.dir = 'ltr';
}

function syncStudentDialogsLang(isAr) {
  const nextLang = isAr ? 'ar' : 'fr';
  const setDlg = document.getElementById('set');
  if (setDlg) {
    const dict = isAr
      ? {
          title: 'الإعدادات',
          identity: 'الملف الشخصي',
          firstName: 'الاسم الشخصي',
          lastName: 'الاسم العائلي',
          school: 'المؤسسة',
          class: 'المستوى الدراسي',
          appearance: 'المظهر',
          lang: 'اللغة',
          theme: 'الوضع',
          thAuto: 'تلقائي',
          thLight: 'فاتح',
          thDark: 'داكن',
          palette: 'الألوان',
          palSauge: 'مريمية',
          palAurore: 'شفق',
          palGraphite: 'غرافيت',
          palOcean: 'محيط',
          preferences: 'التفضيلات',
          sounds: 'الأصوات',
          soundsSub: 'مؤثرات صوتية أثناء التمارين',
          notif: 'الإشعارات',
          notifSub: 'تذكيرات مراجعة ذكية وإعلانات الأستاذ',
          notifWhen: 'وقت التذكيرات',
          notifWhenSub: 'تذكير واحد في اليوم على الأكثر، فقط عندما يفيدك',
          nwApres: 'بعد الدراسة · 16:00 – 20:30',
          nwSoir: 'في المساء · 19:00 – 22:00',
          nwMatin: 'في الصباح · 6:30 – 9:00',
          freeMode: 'وصول حر',
          freeModeSub: 'فتح كل الدروس دون شروط',
          data: 'الحساب والبيانات',
          pwaTitle: 'تطبيق Mathix',
          backupTitle: 'نسخة احتياطية',
          backupSub: 'ملف التقدم على هذا الجهاز',
          backup: 'تصدير',
          restore: 'استيراد',
          syncTitle: 'المزامنة',
          syncSub: 'إرسال واسترجاع التقدم عبر الإنترنت',
          sync: 'مزامنة',
          resetTitle: 'إعادة ضبط التقدم',
          resetSub: 'لا يمكن التراجع · نقرتان للتأكيد',
          reset: 'إعادة ضبط',
          cancel: 'إلغاء',
          save: 'حفظ',
          closeAria: 'إغلاق الإعدادات',
          closeTitle: 'إغلاق',
        }
      : {
          title: 'Paramètres',
          identity: 'Profil',
          firstName: 'Prénom',
          lastName: 'Nom',
          school: 'Établissement',
          class: 'Classe',
          appearance: 'Apparence',
          lang: 'Langue',
          theme: 'Thème',
          thAuto: 'Auto',
          thLight: 'Clair',
          thDark: 'Sombre',
          palette: 'Couleurs',
          palSauge: 'Sauge',
          palAurore: 'Aurore',
          palGraphite: 'Graphite',
          palOcean: 'Océan',
          preferences: 'Préférences',
          sounds: 'Sons',
          soundsSub: 'Retours audio pendant les exercices',
          notif: 'Notifications',
          notifSub: 'Rappels d’étude intelligents et annonces du professeur',
          notifWhen: 'Moment des rappels',
          notifWhenSub: 'Un rappel par jour au plus, seulement s’il t’aide',
          nwApres: 'Après les cours · 16 h – 20 h 30',
          nwSoir: 'En soirée · 19 h – 22 h',
          nwMatin: 'Le matin · 6 h 30 – 9 h',
          freeMode: 'Accès libre',
          freeModeSub: 'Tout débloquer, sans prérequis',
          data: 'Compte et données',
          pwaTitle: 'Application Mathix',
          backupTitle: 'Sauvegarde',
          backupSub: 'Fichier de progression sur cet appareil',
          backup: 'Exporter',
          restore: 'Importer',
          syncTitle: 'Synchronisation',
          syncSub: 'Envoyer et récupérer la progression en ligne',
          sync: 'Synchroniser',
          resetTitle: 'Réinitialiser la progression',
          resetSub: 'Action irréversible · deux clics pour confirmer',
          reset: 'Réinitialiser',
          cancel: 'Annuler',
          save: 'Enregistrer',
          closeAria: 'Fermer les paramètres',
          closeTitle: 'Fermer',
        };
    for (const el of setDlg.querySelectorAll('[data-set-i18n]')) {
      const k = el.getAttribute('data-set-i18n');
      if (k && dict[k]) el.textContent = dict[k];
    }
    const closeBtn = setDlg.querySelector('.close-x');
    if (closeBtn) {
      closeBtn.setAttribute('aria-label', dict.closeAria);
      closeBtn.setAttribute('title', dict.closeTitle);
    }
    const clsSel = setDlg.querySelector('#set-class-select');
    if (clsSel) clsSel.removeAttribute('aria-label');
    const syncBtn = setDlg.querySelector('#btn-cloud-sync');
    if (syncBtn) syncBtn.setAttribute('title', dict.sync);
    const fnInp = setDlg.querySelector('input[name="fn"]');
    if (fnInp) fnInp.placeholder = dict.firstName;
    const lnInp = setDlg.querySelector('input[name="ln"]');
    if (lnInp) lnInp.placeholder = dict.lastName;
    const scInp = setDlg.querySelector('input[name="sc"]');
    if (scInp) scInp.placeholder = dict.school;
    const langGroup = setDlg.querySelector('#set-lang-chips');
    if (langGroup) langGroup.setAttribute('aria-label', dict.lang);
    const palGroup = setDlg.querySelector('#pal-grid');
    if (palGroup) palGroup.setAttribute('aria-label', dict.palette);
    syncLangControl(setDlg, nextLang);
    renderSettingsGoogleBox(nextLang);
  }
  const evalDlg = document.getElementById('dlg');
  if (evalDlg) {
    const evalDict = isAr
      ? {
          title: 'هل أنهيت التمرين؟',
          prompt: 'كيف كان مستواك في هذا التمرين؟',
          hard: 'صعب',
          hardSub: 'للمراجعة',
          medium: 'متوسط',
          mediumSub: 'في تطور',
          easy: 'سهل',
          easySub: 'متقن',
          closeAria: 'إغلاق',
          closeTitle: 'إغلاق',
        }
      : {
          title: 'Exercice terminé ?',
          prompt: 'As-tu réussi cet exercice ?',
          hard: 'Difficile',
          hardSub: 'À revoir',
          medium: 'Moyen',
          mediumSub: 'En progrès',
          easy: 'Facile',
          easySub: 'Maîtrisé',
          closeAria: 'Fermer',
          closeTitle: 'Fermer',
        };
    for (const el of evalDlg.querySelectorAll('[data-dlg-i18n]')) {
      const k = el.getAttribute('data-dlg-i18n');
      if (k && evalDict[k]) el.textContent = evalDict[k];
    }
    const evalCloseBtn = evalDlg.querySelector('.close-x');
    if (evalCloseBtn) {
      evalCloseBtn.setAttribute('aria-label', evalDict.closeAria);
      evalCloseBtn.setAttribute('title', evalDict.closeTitle);
    }
  }
}

const channel = typeof BroadcastChannel !== 'undefined' ? new BroadcastChannel('mathplus-sync') : null;

const STUDENT_KEY_TO_NS = {
  'mathplus:profile': 'profile',
  'mathplus:progress:revision': 'progress-revision',
  'mathplus:progress:quiz': 'progress-quiz',
  'mathplus:progress:exercises': 'progress-exercises',
  'mathplus:progress:core': 'progress-core',
};

const ADMIN_KEY_TO_NS = {
  'mathplus:overrides': 'overrides',
  'mathplus:config': 'config',
  'mathplus:admin:users': 'users',
  'mathplus:studio:history': 'history',
};

function getOrCreateStudentId() {
  const key = 'mathplus:student-id';
  try {
    const existing = localStorage.getItem(key);
    if (existing && /^[a-zA-Z0-9_-]{3,48}$/.test(existing)) return existing;
    const bytes = new Uint8Array(8);
    if (typeof crypto !== 'undefined' && crypto.getRandomValues) {
      crypto.getRandomValues(bytes);
    } else {
      for (let i = 0; i < bytes.length; i++) bytes[i] = Math.floor(Math.random() * 256);
    }
    const id = 'st-' + Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
    localStorage.setItem(key, id);
    return id;
  } catch {
    return 'st-session';
  }
}

const STUDENT_ID = IS_ADMIN ? '' : getOrCreateStudentId();

function apiUrl(path) {
  return `${ROOT_PREFIX}${path.replace(/^\/+/, '')}`;
}

function getEffectiveStudentId() {
  if (IS_ADMIN) return '';
  return activeStudentUid || STUDENT_ID;
}

function authHeaders(extra = {}) {
  const h = { ...extra };
  if (IS_ADMIN && adminToken) h.Authorization = `Bearer ${adminToken}`;
  else if (!IS_ADMIN && studentToken) h.Authorization = `Bearer ${studentToken}`;
  return h;
}

function queueCloudFromStorage(key, rawValue) {
  if (location.protocol === 'file:') return;
  if (key === 'mathplus:activity' && rawValue) {
    try {
      const list = JSON.parse(rawValue);
      if (Array.isArray(list) && list.length) {
        const latest = list[0];
        const expectedActor = IS_ADMIN ? 'admin' : 'eleve';
        if (latest && latest.message && (latest.actor === expectedActor || IS_ADMIN)) {
          const evKey = `${latest.at}:${latest.type}:${latest.message}`;
          if (!sentEventKeys.has(evKey)) {
            sentEventKeys.add(evKey);
            if (sentEventKeys.size > 120) {
              const first = sentEventKeys.values().next().value;
              sentEventKeys.delete(first);
            }
            pendingEvents.push(latest);
            if (pendingEvents.length > 20) pendingEvents.splice(0, pendingEvents.length - 20);
            scheduleCloudPush(IS_ADMIN ? 300 : 2800);
          }
        }
      }
    } catch {}
    return;
  }

  const map = IS_ADMIN ? ADMIN_KEY_TO_NS : STUDENT_KEY_TO_NS;
  const ns = map[key];
  if (!ns) return;
  if (IS_ADMIN && !adminToken) return;
  try {
    const parsed = rawValue ? JSON.parse(rawValue) : null;
    if (parsed !== null) {
      if (!pendingNamespaces.has(ns) && ackedNamespaces.get(ns) === JSON.stringify(parsed)) return;
      pendingNamespaces.set(ns, parsed);
      const urgent = ns === 'overrides' || ns === 'config' || ns === 'users';
      scheduleCloudPush(urgent ? 250 : 2800);
    }
  } catch {}
}

// File d'envoi persistante : la file mémoire (pendingNamespaces/pendingEvents) ET le lot en
// cours (`inFlight`) sont recopiés dans IndexedDB avec `ownerId` et `opId` pour survivre à une
// fermeture d'onglet hors ligne et éviter toute fuite entre comptes sur tablette partagée.
const OUTBOX_SCOPE = IS_ADMIN ? 'admin' : 'student';
let outboxTimerId = null;
let activeInFlightBatch = null;
let retryBatch = null;
let pushFailureCount = 0;

function getOutboxOwnerId() {
  return IS_ADMIN ? 'admin' : String(getEffectiveStudentId() || '');
}

function persistOutbox({ immediate = false } = {}) {
  if (location.protocol === 'file:') return;
  if (outboxTimerId) {
    clearTimeout(outboxTimerId);
    outboxTimerId = null;
  }
  const write = () => {
    const namespaces = Object.fromEntries(pendingNamespaces.entries());
    const events = pendingEvents.slice(0, 20);
    const ownerId = getOutboxOwnerId();
    const studentId = IS_ADMIN ? '' : ownerId;
    const anonymous = !IS_ADMIN && !activeStudentUid && /^st-[0-9a-f]{16}$/.test(studentId);
    outboxSave(OUTBOX_SCOPE, {
      ownerId,
      opId: activeInFlightBatch?.opId || retryBatch?.opId || '',
      retry: retryBatch?.ownerId === ownerId ? retryBatch : null,
      namespaces,
      events,
      inFlight: activeInFlightBatch,
      anonymous,
      body: anonymous ? { scope: 'student', studentId, sincePub: 0, namespaces, events } : null,
    }).catch(() => {});
  };
  if (immediate) write();
  else outboxTimerId = setTimeout(write, 150);
}

async function restoreOutbox() {
  if (location.protocol === 'file:') return;
  const saved = await outboxLoad(OUTBOX_SCOPE).catch(() => null);
  if (!saved) return;
  const ownerId = getOutboxOwnerId();
  const recovered = recoverOutboxEntry(saved, ownerId);
  if (!recovered.allowed && recovered.isolated) {
    // Tablette partagée : on refuse de rejouer la file d'un autre compte.
    await outboxClear(OUTBOX_SCOPE).catch(() => {});
    return;
  }
  retryBatch = saved.inFlight || saved.retry || null;
  for (const [k, v] of Object.entries(recovered.namespaces || {})) {
    if (!pendingNamespaces.has(k)) pendingNamespaces.set(k, v);
  }
  const mergedEv = dedupeEvents(pendingEvents, recovered.events || [], 20);
  pendingEvents.length = 0;
  pendingEvents.push(...mergedEv);
  for (const ev of pendingEvents) {
    sentEventKeys.add(`${ev.at}:${ev.type}:${ev.message}`);
  }
  if (recovered.recoveredInFlight) persistOutbox({ immediate: true });
  if (pendingNamespaces.size || pendingEvents.length) scheduleCloudPush(1200);
}

/** Après une (re)connexion élève réussie : renvoie ce qui attendait une session valide. */
function resumeBlockedPush() {
  if (!authBlockedPush) return;
  authBlockedPush = false;
  pushFailureCount = 0;
  if (pendingNamespaces.size || pendingEvents.length) scheduleCloudPush(600);
}

function scheduleCloudPush(delayMs = 2800) {
  persistOutbox();
  if (pushTimerId) clearTimeout(pushTimerId);
  pushTimerId = setTimeout(() => {
    pushTimerId = null;
    flushCloudPush({ keepalive: false });
  }, delayMs);
}

async function flushCloudPush({ keepalive = false, notifyError = false } = {}) {
  if (location.protocol === 'file:') return false;
  if (IS_ADMIN && !adminToken) return false;
  if (pendingNamespaces.size === 0 && pendingEvents.length === 0) return false;
  if (pushInFlight) {
    pushRetryNeeded = true;
    return false;
  }

  const namespaces = Object.fromEntries(pendingNamespaces.entries());
  const events = pendingEvents.splice(0, 20);
  pendingNamespaces.clear();

  const batch = prepareSyncBatch(getOutboxOwnerId(), namespaces, events, lastSyncRev, retryBatch);
  retryBatch = null;
  const { opId, sincePub } = batch;
  const effStudentId = getEffectiveStudentId();
  const body = IS_ADMIN
    ? { scope: 'admin', opId, namespaces, events }
    : { scope: 'student', opId, studentId: effStudentId, sincePub, resetAt: knownResetAt(), namespaces, events };
  const serialized = JSON.stringify(body);
  // Chrome/Edge rejettent silencieusement `keepalive: true` au-delà de 64 Ko
  const safeKeepalive = Boolean(keepalive && serialized.length < 58000);

  activeInFlightBatch = { ...batch, startedAt: Date.now() };
  persistOutbox({ immediate: true });

  pushInFlight = true;
  try {
    const headers = authHeaders({ 'Content-Type': 'application/json' });
    const res = await fetch(apiUrl('api/sync'), {
      method: 'POST',
      headers,
      body: serialized,
      keepalive: safeKeepalive,
      cache: 'no-store',
      priority: notifyError ? 'auto' : 'low',
    });
    if (!res.ok) {
      if (res.status === 401 || res.status === 403) {
        restoreFailedBatch(pendingNamespaces, pendingEvents, namespaces, events);
        activeInFlightBatch = null;
        authBlockedPush = true;
        persistOutbox({ immediate: true });
        if (IS_ADMIN) {
          adminToken = null;
          adminTokenExpiresAt = 0;
          send({ op: 'auth-result', ok: false, error: 'Session expirée. Reconnectez-vous.' });
        } else {
          checkStudentSession();
        }
        return false;
      }
      const errData = await res.json().catch(() => ({}));
      throw new Error(errData?.error || `HTTP ${res.status}`);
    }
    const data = await res.json();
    pushFailureCount = 0;
    activeInFlightBatch = null;
    for (const [k, v] of Object.entries(namespaces)) ackedNamespaces.set(k, JSON.stringify(v));
    if (typeof data.rev === 'number') lastSyncRev = Math.max(lastSyncRev, data.rev);
    if (typeof data.stRev === 'number') lastStRev = Math.max(lastStRev, data.stRev);
    persistOutbox({ immediate: true });
    if (!IS_ADMIN && (data.overrides || data.config || data.student)) {
      send({
        op: 'cloud-sync-apply',
        overrides: data.overrides,
        config: data.config,
        student: data.student,
        manual: false,
      });
    } else if (IS_ADMIN && data.changed) {
      send({
        op: 'cloud-sync-apply',
        overrides: data.overrides,
        config: data.config,
        users: data.users,
        history: data.history,
        events: data.events,
        studentsSummary: data.studentsSummary,
        manual: false,
      });
    }
    return true;
  } catch (err) {
    pushFailureCount += 1;
    retryBatch = batch;
    restoreFailedBatch(pendingNamespaces, pendingEvents, namespaces, events);
    activeInFlightBatch = null;
    persistOutbox({ immediate: true });
    if (notifyError || pushFailureCount === 3) {
      showToast(
        pushFailureCount >= 3
          ? 'Synchronisation retardée : vos modifications restent sauvegardées sur cet appareil.'
          : `Synchronisation Cloud échouée : ${err?.message || 'vérifiez la connexion'}`,
        pushFailureCount >= 3 ? 'warn' : 'err',
      );
    }
    return false;
  } finally {
    pushInFlight = false;
    if (pushRetryNeeded || (pendingNamespaces.size > 0 && !keepalive)) {
      const hadRetry = pushRetryNeeded;
      pushRetryNeeded = false;
      if (hadRetry) scheduleCloudPush(120);
    }
  }
}

async function pullCloudSync({ force = false, manual = false } = {}) {
  if (location.protocol === 'file:') {
    if (manual) showToast('Synchronisation disponible sur serveur / Vercel', 'warn');
    return;
  }
  if (IS_ADMIN && !adminToken) return;
  if (pullInFlight) return;
  const now = Date.now();
  if (!force && !manual && now - lastPullAt < 4000) return;

  pullInFlight = true;
  lastPullAt = now;
  try {
    const qs = new URLSearchParams();
    qs.set('scope', IS_ADMIN ? 'admin' : 'student');
    qs.set('since', String(force ? 0 : lastSyncRev));
    if (!IS_ADMIN) {
      qs.set('studentId', getEffectiveStudentId());
      qs.set('stSince', String(force ? 0 : lastStRev));
    }
    const headers = authHeaders();
    const res = await fetch(`${apiUrl('api/sync')}?${qs.toString()}`, {
      method: 'GET',
      headers,
      cache: 'no-store',
      priority: manual ? 'auto' : 'low',
    });
    if (res.status === 401 || res.status === 403) {
      if (IS_ADMIN) {
        adminToken = null;
        adminTokenExpiresAt = 0;
        send({ op: 'auth-result', ok: false, error: 'Session expirée. Reconnectez-vous.' });
      }
      return;
    }
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    if (typeof data.rev === 'number') lastSyncRev = Math.max(lastSyncRev, data.rev);
    if (typeof data.stRev === 'number') lastStRev = Math.max(lastStRev, data.stRev);
    // Un tirage relit l'état du serveur (peut-être remis à zéro ailleurs) : une valeur
    // déjà acceptée peut de nouveau devoir partir, une seule fois par tirage.
    if (data.changed) ackedNamespaces.clear();

    if (data.changed) {
      send({
        op: 'cloud-sync-apply',
        overrides: data.overrides,
        config: data.config,
        student: data.student,
        users: data.users,
        history: data.history,
        events: data.events,
        studentsSummary: data.studentsSummary,
        manual,
      });
    } else if (manual) {
      showToast('Synchronisation Cloud à jour', 'ok');
    }
  } catch {
    if (manual) showToast('Mode hors ligne : vos données restent sauvegardées localement', 'warn');
  } finally {
    pullInFlight = false;
  }
}

async function runAuthCheck() {
  if (location.protocol === 'file:') {
    send({ op: 'auth-status', mode: 'env', claimed: true, authenticated: false });
    return;
  }
  try {
    const res = await fetch(apiUrl('api/auth'), { headers: authHeaders(), cache: 'no-store' });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    if (typeof data.expiresAt === 'number') adminTokenExpiresAt = data.expiresAt;
    else if (!data.authenticated) adminTokenExpiresAt = 0;
    send({
      op: 'auth-status',
      mode: data.mode || 'env',
      claimed: !!data.claimed,
      authenticated: !!data.authenticated,
      expiresAt: typeof data.expiresAt === 'number' ? data.expiresAt : null,
      backend: data.backend || null,
      persistence: data.persistence || null,
    });
  } catch {
    send({ op: 'auth-status', mode: 'env', claimed: true, authenticated: false });
  }
}

async function runAuthSubmit(action, passcode) {
  try {
    const res = await fetch(apiUrl('api/auth'), {
      method: 'POST',
      headers: { 'Content-Type': 'application/json' },
      body: JSON.stringify({ action: action || 'login', passcode }),
      cache: 'no-store',
    });
    const data = await res.json().catch(() => ({}));
    if (!res.ok || !data.ok || !data.token) {
      adminToken = null;
      adminTokenExpiresAt = 0;
      send({
        op: 'auth-result',
        ok: false,
        error: data.error || 'Code d’accès incorrect.',
        remainingAttempts: typeof data.remainingAttempts === 'number' ? data.remainingAttempts : null,
        retryAfterSec: typeof data.retryAfterSec === 'number' ? data.retryAfterSec : null,
      });
      return;
    }
    adminToken = data.token;
    adminTokenExpiresAt = typeof data.expiresAt === 'number' ? data.expiresAt : 0;
    lastSyncRev = 0;
    send({
      op: 'auth-result',
      ok: true,
      mode: data.mode || 'env',
      expiresAt: adminTokenExpiresAt || null,
      backend: data.backend || null,
      persistence: data.persistence || null,
    });
    startCloudHeartbeat();
  } catch {
    adminToken = null;
    adminTokenExpiresAt = 0;
    send({ op: 'auth-result', ok: false, error: 'Serveur d’authentification inaccessible.' });
  }
}

async function runAuthRefresh(manual = false) {
  if (!IS_ADMIN || !adminToken || location.protocol === 'file:') return;
  try {
    const res = await fetch(apiUrl('api/auth'), {
      method: 'POST',
      headers: authHeaders({ 'Content-Type': 'application/json' }),
      body: JSON.stringify({ action: 'refresh' }),
      cache: 'no-store',
    });
    const data = await res.json().catch(() => ({}));
    if (res.status === 401 || res.status === 403 || !res.ok || !data.ok || !data.token) {
      adminToken = null;
      adminTokenExpiresAt = 0;
      send({ op: 'auth-result', ok: false, error: data.error || 'Session expirée. Reconnectez-vous.' });
      return;
    }
    adminToken = data.token;
    adminTokenExpiresAt = typeof data.expiresAt === 'number' ? data.expiresAt : 0;
    send({
      op: 'auth-result',
      ok: true,
      mode: data.mode || 'env',
      expiresAt: adminTokenExpiresAt || null,
      silent: !manual,
      manual: !!manual,
    });
  } catch {
    if (manual) showToast('Impossible de prolonger la session hors ligne', 'warn');
  }
}

/** Demande au serveur des comptes. Rend toujours un `code` en cas de refus. */
async function askAccount(method, body) {
  if (location.protocol === 'file:' || navigator.onLine === false) return { ok: false, code: 'offline' };
  try {
    const res = await fetch(apiUrl('api/auth?scope=student'), {
      method,
      headers: authHeaders(body ? { 'Content-Type': 'application/json' } : {}),
      body: body && JSON.stringify({ scope: 'student', ...body }),
      cache: 'no-store',
      signal: AbortSignal.timeout?.(20_000),
    });
    const data = await res.json().catch(() => ({}));
    return res.ok && data.ok ? data : { ok: false, code: data.code || 'server', minutes: data.minutes };
  } catch {
    return { ok: false, code: navigator.onLine === false ? 'offline' : 'server' };
  }
}

/** Le compte connecté change : la file d'envoi de l'élève précédent ne part pas sous ce nom. */
function setStudentUid(uid) {
  if (activeStudentUid && activeStudentUid !== uid) {
    pendingNamespaces.clear();
    pendingEvents.length = 0;
    retryBatch = null;
    persistOutbox({ immediate: true });
  }
  if (activeStudentUid !== uid) {
    ackedNamespaces.clear();
    lastStRev = 0;
  }
  activeStudentUid = uid;
}

async function openStudentAccount(data, extra = {}) {
  studentToken = data.token || null;
  setStudentUid(data.user.uid);
  await send({ op: 'account-result', ok: true, user: data.user, created: !!data.created, ...extra });
  authBlockedPush = false;
  pushFailureCount = 0;
  if (pendingNamespaces.size || pendingEvents.length) scheduleCloudPush(600);
}

async function runAccountRequest({ type, ...request }) {
  const data = await askAccount('POST', request);
  if (data.user?.uid) await openStudentAccount(data);
  else send({ op: 'account-result', ...data });
}

// Module Google : fichier du site, chargé quand l'écran de connexion s'ouvre pour que la
// fenêtre parte directement du clic. Un échec de chargement n'est pas gardé en mémoire.
let googleModule = null;
function loadGoogle() {
  googleModule ??= import(__ENTREE_G__).catch((err) => {
    googleModule = null;
    throw err;
  });
  return googleModule;
}

async function runGoogleSignIn() {
  const refuse = (code) => send({ op: 'account-result', ok: false, code });
  // Google refuse les navigateurs intégrés aux applications (Facebook, Instagram, TikTok…).
  if (/FBAN|FBAV|Instagram|musical_ly|TikTok|Snapchat|; wv\)/i.test(navigator.userAgent)) return refuse('google-app');
  // La fenêtre de Google met l'app en arrière-plan : aucun remplacement pendant ce temps.
  holdUpdate(10 * 60 * 1000);
  let result;
  try {
    result = await (await loadGoogle()).ouvrir(document.documentElement.lang === 'ar' ? 'ar' : 'fr');
  } catch {
    return refuse(navigator.onLine === false ? 'offline' : 'google-failed');
  }
  if (!result.preuve) return refuse(result.code);
  return runAccountRequest({ action: 'google', firebaseIdToken: result.preuve });
}

let sessionCheck = null;
/**
 * Demande au serveur qui est connecté. Seule une réponse claire change quelque chose :
 * une panne ou l'absence de réseau laisse l'élève connecté et retente au retour du réseau.
 */
function checkStudentSession() {
  if (IS_ADMIN || location.protocol === 'file:') return null;
  sessionCheck ??= (async () => {
    let data = await askAccount('GET');
    sessionPending = !data.ok;
    if (!data.ok) return;
    if (!data.user && storedAccount()?.provider === 'google') {
      // Compte Google ouvert par une ancienne version : on l'échange une fois, sans rien demander.
      const token = await loadGoogle().then((g) => g.reprendre()).catch(() => null);
      if (token) data = await askAccount('POST', { action: 'google', firebaseIdToken: token });
    }
    if (data.user?.uid) await openStudentAccount(data, { silent: true });
    else if (activeStudentUid) await send({ op: 'account-result', ok: false, silent: true, code: 'session-expired' });
  })().finally(() => {
    sessionCheck = null;
  });
  return sessionCheck;
}

function storedAccount() {
  try {
    const user = JSON.parse(localStorage.getItem('mathplus:student-user') || 'null');
    return user?.uid ? user : null;
  } catch {
    return null;
  }
}

/** Remise à zéro déjà connue ici ; `undefined` si ce compte n'a jamais été synchronisé. */
function knownResetAt() {
  try {
    const raw = localStorage.getItem('mathplus:reset-at');
    return raw === null ? undefined : Number(raw) || 0;
  } catch {
    return undefined;
  }
}

// Même étape redessinée (langue, couleurs) : ce que l'élève a déjà écrit reste.
function captureLogin(root) {
  const page = root.querySelector?.('#login-page');
  return page && { step: page.dataset.step, values: Object.fromEntries(new FormData(page.querySelector('.login-form'))) };
}
function restoreLogin(root, saved) {
  const page = root.querySelector?.('#login-page');
  if (!saved || page?.dataset.step !== saved.step) return;
  for (const input of page.querySelectorAll('.login-form input')) if (saved.values[input.name]) input.value = saved.values[input.name];
}

/** Message et bouton de l'écran de connexion, sans reconstruire la page. */
function applyLoginStatus({ busy, error, field }) {
  const page = document.getElementById('login-page');
  if (!page) return;
  const err = page.querySelector('#login-err');
  err.textContent = error || '';
  err.hidden = !error;
  page.querySelector('.login-form').toggleAttribute('aria-busy', !!busy);
  for (const btn of page.querySelectorAll('.login-submit, .login-google')) btn.disabled = !!busy;
  for (const input of page.querySelectorAll('.login-form input')) input.removeAttribute('aria-invalid');
  if (busy || !error) return;
  const names = field === 'firstName' ? ['firstName', 'lastName'] : [field];
  const inputs = names.map((n) => page.querySelector(`input[name="${n}"]`)).filter(Boolean);
  const target = inputs.find((i) => i.value.trim().length < 2) || inputs[0];
  target?.setAttribute('aria-invalid', 'true');
  target?.focus();
  if (target?.type === 'password') target.select();
}

async function fetchHealth() {
  if (location.protocol === 'file:') return;
  try {
    const res = await fetch(apiUrl('api/health'), { headers: authHeaders(), cache: 'no-store', priority: 'low' });
    if (!res.ok) throw new Error(`HTTP ${res.status}`);
    const data = await res.json();
    send({ op: 'health-result', ok: true, data: { ...data, remoteEngine: hasRemoteEngine(data) } });
  } catch {
    send({ op: 'health-result', ok: false, data: null });
  }
}

async function fetchMediaList() {
  if (!IS_ADMIN || !adminToken || location.protocol === 'file:') {
    send({ op: 'media-result', ok: false, files: [], error: 'Session administrateur requise.' });
    return;
  }
  try {
    const res = await fetch(apiUrl('api/media'), { headers: authHeaders(), cache: 'no-store' });
    const data = await res.json().catch(() => ({}));
    if (res.status === 401 || res.status === 403) {
      adminToken = null;
      adminTokenExpiresAt = 0;
      send({ op: 'auth-result', ok: false, error: 'Session expirée. Reconnectez-vous.' });
      return;
    }
    if (!res.ok || !data.ok) {
      send({ op: 'media-result', ok: false, files: [], error: data.error || 'Erreur médiathèque.' });
      return;
    }
    send({ op: 'media-result', ok: true, files: Array.isArray(data.files) ? data.files : [] });
  } catch {
    send({ op: 'media-result', ok: false, files: [], error: 'Médiathèque inaccessible.' });
  }
}

let lastStudioTextarea = null;

function sniffBrowserImageFormat(bytes) {
  if (!bytes || bytes.length < 12) return null;
  if (bytes[0] === 0x89 && bytes[1] === 0x50 && bytes[2] === 0x4e && bytes[3] === 0x47) return 'png';
  if (bytes[0] === 0xff && bytes[1] === 0xd8 && bytes[2] === 0xff) return 'jpeg';
  if (bytes[0] === 0x47 && bytes[1] === 0x49 && bytes[2] === 0x46) return 'gif';
  if (
    bytes[0] === 0x52 && bytes[1] === 0x49 && bytes[2] === 0x46 && bytes[3] === 0x46 &&
    bytes[8] === 0x57 && bytes[9] === 0x45 && bytes[10] === 0x42 && bytes[11] === 0x50
  ) return 'webp';
  const head = new TextDecoder('utf-8', { fatal: false }).decode(bytes.subarray(0, Math.min(bytes.length, 1024))).toLowerCase();
  if (head.includes('<svg')) return 'svg';
  return null;
}

async function compressImageFile(file) {
  if (!file || file.size === 0) throw new Error('Fichier image vide.');
  if (file.size > 25 * 1024 * 1024) throw new Error('Fichier trop lourd (max 25 Mo).');
  const buf = await file.arrayBuffer();
  const fmt = sniffBrowserImageFormat(new Uint8Array(buf));
  if (!fmt) throw new Error('Format non reconnu (PNG, JPEG, WebP, GIF ou SVG attendu).');

  const blobToUrl = (blob) => new Promise((resolve, reject) => {
    const r = new FileReader();
    r.onload = () => resolve(String(r.result || ''));
    r.onerror = () => reject(new Error('Lecture impossible'));
    r.readAsDataURL(blob);
  });

  // GIF animé ou petite image raster déjà sous 420 Ko (hors SVG toujours rastérisé)
  if (fmt === 'gif' && file.size <= 680 * 1024) {
    const dataUrl = await blobToUrl(new Blob([buf], { type: 'image/gif' }));
    return { dataUrl, width: 0, height: 0, bytes: buf.byteLength, filename: file.name };
  }

  const decodeBlob = new Blob([buf], { type: fmt === 'svg' ? 'image/svg+xml' : `image/${fmt}` });
  const objUrl = URL.createObjectURL(decodeBlob);
  let img;
  try {
    img = await new Promise((resolve, reject) => {
      const el = new Image();
      el.crossOrigin = 'anonymous';
      el.onload = () => resolve(el);
      el.onerror = () => reject(new Error('Image illisible ou corrompue.'));
      el.src = objUrl;
    });
  } finally {
    URL.revokeObjectURL(objUrl);
  }
  const srcW = img.naturalWidth || 1024;
  const srcH = img.naturalHeight || 768;
  const maxBytes = 480 * 1024;
  const maxEdge = 1600;

  if (fmt !== 'svg' && buf.byteLength <= maxBytes && Math.max(srcW, srcH) <= maxEdge) {
    const dataUrl = await blobToUrl(decodeBlob);
    return { dataUrl, width: srcW, height: srcH, bytes: buf.byteLength, filename: file.name };
  }

  const canvas = document.createElement('canvas');
  const ctx = canvas.getContext('2d', { alpha: true });
  if (!ctx) throw new Error('Canvas indisponible.');
  ctx.imageSmoothingEnabled = true;
  ctx.imageSmoothingQuality = 'high';
  const hasAlpha = fmt !== 'jpeg';
  const edges = [1, 0.85, 0.7, 0.55, 0.4];
  const quals = [0.88, 0.76, 0.64, 0.52];
  let best = null;

  for (const ef of edges) {
    const scale = Math.min(1, (maxEdge * ef) / Math.max(srcW, srcH));
    const w = Math.max(1, Math.round(srcW * scale));
    const h = Math.max(1, Math.round(srcH * scale));
    canvas.width = w;
    canvas.height = h;
    ctx.clearRect(0, 0, w, h);
    ctx.drawImage(img, 0, 0, w, h);
    for (const q of quals) {
      const mimes = hasAlpha ? ['image/webp', 'image/png'] : ['image/webp', 'image/jpeg'];
      for (const mime of mimes) {
        const outBlob = await new Promise((res) => canvas.toBlob(res, mime, q));
        if (!outBlob || outBlob.size === 0 || outBlob.type !== mime) continue;
        if (!best || outBlob.size < best.blob.size) best = { blob: outBlob, width: w, height: h };
        if (outBlob.size <= maxBytes) {
          const dataUrl = await blobToUrl(outBlob);
          return { dataUrl, width: w, height: h, bytes: outBlob.size, filename: file.name };
        }
      }
    }
  }
  if (best && best.blob.size <= 700 * 1024) {
    const dataUrl = await blobToUrl(best.blob);
    return { dataUrl, width: best.width, height: best.height, bytes: best.blob.size, filename: file.name };
  }
  throw new Error('Image trop complexe pour tenir sous 700 Ko.');
}

/** Fichiers `.tikz` et `.tex` choisis avec les images : leur code va dans le contenu, rien n'est téléversé. */
async function poseFiguresLocales(files) {
  for (const f of files) {
    const code = (await f.text()).trimEnd();
    if (!/\\(?:draw|fill|node|path|begin\{(?:tikzpicture|circuitikz|axis)\}|tkz|repere)/.test(code)) { showToast(`${f.name} : aucune figure TikZ dans ce fichier`, 'err'); continue; }
    const val = JSON.stringify({ code, alt: /^%!\s*description\s*\{(.*)\}\s*$/m.exec(code)?.[1] || f.name.replace(/\.\w+$/, ''), recit: (code.match(/^\s*%\s*etape\b/gm) || []).length > 1 || null });
    send({ op: 'event', action: 'studio-blk-media-tikz', data: { mi: '', val }, value: '' });
  }
}
async function uploadMediaFile(inputId, target = null, folder = '') {
  if (!IS_ADMIN) return;
  const inp = document.getElementById(inputId || 'st-media-file');
  let files = inp instanceof HTMLInputElement && inp.files ? Array.from(inp.files) : [];
  const figures = target?.mode === 'block-editor' ? files.filter((f) => /\.(?:tikz|tex)$/i.test(f.name)) : [];
  if (figures.length) {
    files = files.filter((f) => !figures.includes(f));
    await poseFiguresLocales(figures);
    if (!files.length) return;
  }
  if (!adminToken || location.protocol === 'file:') {
    showToast('Session administrateur requise', 'err');
    return;
  }
  if (!files.length) {
    showToast('Sélectionnez une image à importer', 'warn');
    return;
  }
  const uploaded = [];
  const errors = [];
  for (const file of files) {
    try {
      const prepared = await compressImageFile(file);
      const res = await fetch(apiUrl('api/media'), {
        method: 'POST',
        headers: authHeaders({ 'Content-Type': 'application/json' }),
        body: JSON.stringify({
          dataUrl: prepared.dataUrl,
          filename: prepared.filename,
          width: prepared.width,
          height: prepared.height,
          folder: folder || 'uploads',
        }),
        cache: 'no-store',
      });
      const data = await res.json().catch(() => ({}));
      if (!res.ok || !data.ok || !data.url) {
        errors.push(`${file.name}: ${data.error || 'Import refusé'}`);
        continue;
      }
      uploaded.push({
        id: data.id || '',
        url: data.url,
        name: data.name || file.name,
        width: data.width || prepared.width || 0,
        height: data.height || prepared.height || 0,
        bytes: data.bytes || prepared.bytes || 0,
      });
    } catch (err) {
      errors.push(`${file.name}: ${err?.message || 'Erreur'}`);
    }
  }
  if (inp instanceof HTMLInputElement) inp.value = '';
  if (uploaded.length) {
    showToast(
      uploaded.length === 1
        ? `Image importée (${uploaded[0].name})`
        : `${uploaded.length} images importées`,
      'ok',
    );
    send({ op: 'media-uploaded', ok: true, items: uploaded, target: target || null });
    await fetchMediaList();
  }
  if (errors.length) {
    showToast(errors[0], 'err');
  }
}

async function deleteCloudMedia(id) {
  if (!IS_ADMIN || !adminToken || !id) return;
  try {
    const res = await fetch(apiUrl(`api/media?id=${encodeURIComponent(id)}`), {
      method: 'DELETE',
      headers: authHeaders(),
      cache: 'no-store',
    });
    const data = await res.json().catch(() => ({}));
    if (!res.ok || !data.ok) {
      showToast(data.error || 'Suppression impossible', 'err');
      return;
    }
    showToast('Image supprimée du cloud', 'ok');
    await fetchMediaList();
  } catch {
    showToast('Échec de suppression média', 'err');
  }
}

function insertStudioLatex(before = '', after = '', placeholder = 'texte') {
  let el = document.activeElement;
  if (!(el instanceof HTMLTextAreaElement) || !el.closest('#studio-shell')) {
    el = lastStudioTextarea && document.contains(lastStudioTextarea) ? lastStudioTextarea : null;
  }
  if (!(el instanceof HTMLTextAreaElement)) {
    el = document.querySelector('#studio-shell textarea[data-action^="studio-"]');
  }
  if (!(el instanceof HTMLTextAreaElement)) {
    showToast('Cliquez d’abord dans un champ texte du Studio', 'warn');
    return;
  }
  const start = el.selectionStart ?? el.value.length;
  const end = el.selectionEnd ?? el.value.length;
  const selected = el.value.slice(start, end);
  const inner = selected || placeholder;
  const inserted = `${before}${inner}${after}`;
  el.value = el.value.slice(0, start) + inserted + el.value.slice(end);
  el.focus();
  const innerStart = start + before.length;
  el.setSelectionRange(innerStart, innerStart + inner.length);
  el.dispatchEvent(new Event('input', { bubbles: true }));
}

async function readStudioImportFiles(inputId) {
  const inp = document.getElementById(inputId || 'st-import-files');
  const files = inp instanceof HTMLInputElement && inp.files ? Array.from(inp.files) : [];
  if (!files.length) return;
  const loaded = [];
  for (const file of files) {
    const text = await file.text().catch(() => '');
    loaded.push({ name: file.name, text });
  }
  if (inp instanceof HTMLInputElement) inp.value = '';
  send({ op: 'studio-import-files-loaded', files: loaded });
}

async function fetchAdminStudentDetail(studentId) {
  if (!IS_ADMIN || !adminToken || location.protocol === 'file:') {
    send({
      op: 'admin-student-detail-result',
      studentId: String(studentId || ''),
      ok: false,
      found: false,
      record: null,
      error: 'Session administrateur ou serveur requis.',
    });
    return;
  }
  const sid = String(studentId || '').trim();
  try {
    const qs = new URLSearchParams({ scope: 'admin', action: 'student-detail', studentId: sid });
    const res = await fetch(`${apiUrl('api/sync')}?${qs.toString()}`, {
      method: 'GET',
      headers: authHeaders(),
      cache: 'no-store',
    });
    if (res.status === 401 || res.status === 403) {
      adminToken = null;
      adminTokenExpiresAt = 0;
      send({ op: 'auth-result', ok: false, error: 'Session expirée. Reconnectez-vous.' });
      return;
    }
    const data = await res.json().catch(() => ({}));
    if (!res.ok || !data.ok) {
      send({
        op: 'admin-student-detail-result',
        studentId: sid,
        ok: false,
        found: false,
        record: null,
        error: data.error || 'Chargement du dossier élève impossible.',
      });
      return;
    }
    send({
      op: 'admin-student-detail-result',
      studentId: sid,
      ok: true,
      found: !!data.found,
      record: data.record || null,
    });
  } catch {
    send({
      op: 'admin-student-detail-result',
      studentId: sid,
      ok: false,
      found: false,
      record: null,
      error: 'Serveur inaccessible (mode hors ligne).',
    });
  }
}

async function fetchAdminClassSensors(classId, chapterId) {
  if (!IS_ADMIN || !adminToken || location.protocol === 'file:') {
    send({
      op: 'admin-class-sensors-result',
      classId: String(classId || ''),
      chapterId: String(chapterId || ''),
      ok: false,
      records: [],
      error: 'Session administrateur requise.',
    });
    return;
  }
  const cid = String(classId || '').trim();
  const chid = String(chapterId || '').trim();
  try {
    const qs = new URLSearchParams({ scope: 'admin', action: 'class-sensors', classId: cid, chapterId: chid });
    const res = await fetch(`${apiUrl('api/sync')}?${qs.toString()}`, {
      method: 'GET',
      headers: authHeaders(),
      cache: 'no-store',
    });
    if (res.status === 401 || res.status === 403) {
      adminToken = null;
      adminTokenExpiresAt = 0;
      send({ op: 'auth-result', ok: false, error: 'Session expirée. Reconnectez-vous.' });
      return;
    }
    const data = await res.json().catch(() => ({}));
    if (!res.ok || !data.ok) {
      send({
        op: 'admin-class-sensors-result',
        classId: cid,
        chapterId: chid,
        ok: false,
        records: [],
        error: data.error || 'Chargement des capteurs impossible.',
      });
      return;
    }
    send({
      op: 'admin-class-sensors-result',
      classId: cid,
      chapterId: chid,
      ok: true,
      records: Array.isArray(data.records) ? data.records : [],
    });
  } catch {
    send({
      op: 'admin-class-sensors-result',
      classId: cid,
      chapterId: chid,
      ok: false,
      records: [],
      error: 'Serveur inaccessible.',
    });
  }
}

async function runAdminUserMutate(e) {
  if (!IS_ADMIN || !adminToken || location.protocol === 'file:') {
    showToast('Session administrateur serveur requise', 'warn');
    return;
  }
  try {
    const res = await fetch(apiUrl('api/sync'), {
      method: 'POST',
      headers: authHeaders({ 'Content-Type': 'application/json' }),
      body: JSON.stringify({
        scope: 'admin',
        adminAction: e.adminAction,
        accountId: e.accountId,
        patch: e.patch,
        phone: e.phone,
        newPassword: e.newPassword,
      }),
      cache: 'no-store',
    });
    if (res.status === 401 || res.status === 403) {
      adminToken = null;
      adminTokenExpiresAt = 0;
      send({ op: 'auth-result', ok: false, error: 'Session expirée. Reconnectez-vous.' });
      return;
    }
    const data = await res.json().catch(() => ({}));
    if (!res.ok || !data.ok) {
      showToast(data.error || 'Modification refusée', 'err');
      send({
        op: 'admin-user-mutate-result',
        ok: false,
        adminAction: e.adminAction || '',
        error: data.error || 'Modification refusée',
      });
      return;
    }
    if (typeof data.rev === 'number') lastSyncRev = Math.max(lastSyncRev, data.rev);
    if (data.users || data.studentsSummary || data.events) {
      send({
        op: 'cloud-sync-apply',
        overrides: data.overrides,
        config: data.config,
        users: data.users,
        history: data.history,
        events: data.events,
        studentsSummary: data.studentsSummary,
        manual: false,
      });
    }
    send({
      op: 'admin-user-mutate-result',
      ok: true,
      adminAction: e.adminAction || '',
      accountId: e.accountId || '',
    });
  } catch {
    showToast('Impossible de joindre le serveur', 'err');
  }
}

// Cadence adaptative : 20 s quand l'utilisateur interagit, puis 1 min après 2 min
// d'inactivité et 3 min après 10 min (moins de requêtes et de batterie, même onglet ouvert).
// Une écriture en attente est toujours envoyée au prochain battement.
let lastUserActivity = Date.now();
let heartbeatTick = 0;
function markUserActivity() {
  lastUserActivity = Date.now();
}

// ── Scène de la page de connexion ──
// Connexion : lignes de crête (scène « ridges ») ; inscription : rosace (« rings »).
// Fondu enchaîné entre les deux quand on change d'étape (moteur : stage.js).
const loginStage = { m: -1, step: null, introAt: null, stop: null };
function mountLoginStage(root = document) {
  const page = root.querySelector?.('#login-page') || (root.id === 'login-page' ? root : null);
  if (!page) return;
  const stage = page.querySelector('#login-stage');
  const [cr, cs] = page.querySelectorAll('.mx-cv');
  if (!stage || !cr || !cs) return;
  const mode = page.dataset.mode === 'register' ? 'register' : 'login';
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;

  // Entrée du logo et du formulaire : une seule fois, à la première ouverture. Si la page
  // est re-rendue pendant l'entrée (démarrage), l'animation reprend où elle en était.
  const now = performance.now();
  if (loginStage.introAt == null) loginStage.introAt = now;
  const introEl = now - loginStage.introAt;
  if (!reduce && introEl < 2600) {
    page.classList.add('is-intro');
    page.style.setProperty('--lg-el', `${Math.round(introEl)}ms`);
  }

  // Changement d'étape : le titre et le texte se remplacent en douceur.
  const step = page.dataset.step;
  if (loginStage.step && loginStage.step !== step && !reduce) {
    for (const el of page.querySelectorAll('.login-title, .login-lead, .login-form')) {
      el.animate([{ opacity: 0, transform: 'translateY(4px)' }, { opacity: 1, transform: 'none' }], {
        duration: 320,
        easing: 'cubic-bezier(.22, 1, .36, 1)',
      });
    }
  }
  loginStage.step = step;
  // La fenêtre de Google doit partir du clic : son module est prêt avant.
  if (page.querySelector('.login-google') && location.protocol !== 'file:') {
    (window.requestIdleCallback || setTimeout)(() => loadGoogle().catch(() => {}));
  }

  const target = mode === 'register' ? 1 : 0;
  if (loginStage.m < 0) loginStage.m = target;
  loginStage.stop?.();
  const stop = runScene(stage, [cr, cs], ['ridges', 'rings'], (t, [ridges, rings]) => {
    loginStage.m = reduce ? target : loginStage.m + (target - loginStage.m) * 0.05;
    const m = loginStage.m;
    cr.style.opacity = (1 - m).toFixed(3);
    cs.style.opacity = m.toFixed(3);
    if (m < 0.995) ridges(t);
    if (m > 0.005) rings(t);
  }, { onStop: () => { if (loginStage.stop === stop) loginStage.stop = null; } });
  loginStage.stop = stop;
}

// Étapes de chapitre : l'effet de progression ne se déclenche QUE lorsqu'un
// avancement réel (passage d'état ou hausse de score/compteur) est constaté,
// jamais au premier affichage, ni au changement de langue ou d'état inchangé.
const STEP_SEEN_KEY = 'mx:step-seen';
const pendingStepAdvanceKeys = new Set();

function triggerStepAdvancement(li, btn) {
  if (!li || !btn || li.classList.contains('is-advanced')) return;
  li.classList.add('is-advanced');
  const clear = () => {
    li.classList.remove('is-advanced');
  };
  li.addEventListener('animationend', (ev) => {
    if (ev.target === li || ev.target === btn) clear();
  }, { once: true });
  setTimeout(clear, 900);
}

function flushPendingStepAdvancement(chapterEl) {
  if (!chapterEl || !pendingStepAdvanceKeys.size) return;
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
    pendingStepAdvanceKeys.clear();
    return;
  }
  const btns = chapterEl.querySelectorAll('.stp[data-kind] > .stp-btn[href]');
  for (const btn of btns) {
    const key = btn.getAttribute('href');
    if (!key || !pendingStepAdvanceKeys.has(key)) continue;
    pendingStepAdvanceKeys.delete(key);
    const li = btn.parentElement;
    setTimeout(() => {
      if (chapterEl.classList.contains('open')) triggerStepAdvancement(li, btn);
    }, 150);
  }
}

function markStepProgress(root = document) {
  const steps = root.querySelectorAll('.stp[data-kind] > .stp-btn[href]');
  if (!steps.length) return;
  let seen = {};
  try { seen = JSON.parse(localStorage.getItem(STEP_SEEN_KEY) || '{}') || {}; } catch { seen = {}; }
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;

  const byKey = new Map();
  const entries = [];
  for (const btn of steps) {
    const li = btn.parentElement;
    const key = btn.getAttribute('href');
    if (!li || !key) continue;
    byKey.set(key, { li, btn });
    entries.push({
      key,
      state: li.dataset.state || '',
      subtitle: li.querySelector('small')?.textContent?.trim() || '',
    });
  }

  const { advancedKeys, nextSeen } = evaluateStepBatch(seen, entries, 400);
  if (!reduce && advancedKeys.length) {
    for (const key of advancedKeys) {
      const target = byKey.get(key);
      if (!target) continue;
      const ch = target.li.closest('.ch');
      if (!ch || ch.classList.contains('open')) {
        pendingStepAdvanceKeys.delete(key);
        triggerStepAdvancement(target.li, target.btn);
      } else {
        pendingStepAdvanceKeys.add(key);
      }
    }
  }
  try { localStorage.setItem(STEP_SEEN_KEY, JSON.stringify(nextSeen)); } catch { /* quota */ }
}

// Tableau de bord : la trame de points s'éclaire autour du pointeur (souris seulement).
// Un seul écouteur passif, une écriture de style par image, rien hors de la vue « learn ».
function initPointerAura() {
  if (!matchMedia('(hover: hover) and (pointer: fine)').matches) return;
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) return;
  const body = document.body;
  const sheet = document.querySelector('.sheet');
  if (!body || !sheet) return;
  let x = 0;
  let y = 0;
  let queued = false;
  const paint = () => {
    queued = false;
    sheet.style.setProperty('--mx', `${x}px`);
    sheet.style.setProperty('--my', `${y}px`);
  };
  window.addEventListener('pointermove', (ev) => {
    if (ev.pointerType !== 'mouse' || body.dataset.v !== 'learn') return;
    x = ev.clientX;
    y = ev.clientY;
    if (!body.classList.contains('is-pointer')) body.classList.add('is-pointer');
    if (!queued) {
      queued = true;
      requestAnimationFrame(paint);
    }
  }, { passive: true });
  document.documentElement.addEventListener('pointerleave', () => body.classList.remove('is-pointer'));
}

function startCloudHeartbeat() {
  if (syncPollId || location.protocol === 'file:') return;
  for (const type of ['pointerdown', 'keydown', 'wheel', 'touchstart']) {
    window.addEventListener(type, markUserActivity, { passive: true, capture: true });
  }
  syncPollId = setInterval(() => {
    if (document.hidden || !navigator.onLine) return;
    if (IS_ADMIN && !adminToken) return;
    heartbeatTick += 1;
    if (IS_ADMIN && adminToken && adminTokenExpiresAt > 0 && adminTokenExpiresAt - Date.now() < 30 * 60 * 1000) {
      runAuthRefresh(false);
    }
    if (sessionPending) checkStudentSession();
    if (pendingNamespaces.size > 0 || pendingEvents.length > 0) {
      flushCloudPush({ keepalive: false });
      return;
    }
    const idle = Date.now() - lastUserActivity;
    const every = idle > 10 * 60 * 1000 ? 9 : idle > 2 * 60 * 1000 ? 3 : 1;
    if (heartbeatTick % every === 0) pullCloudSync({ force: false, manual: false });
  }, 20000);
}

function callWasm(payload) {
  if (!wasm) return { ok: false, effects: [] };
  const bytes = enc.encode(JSON.stringify(payload));
  const ptr = wasm.alloc(bytes.length);
  new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
  wasm.process(ptr, bytes.length);
  wasm.dealloc(ptr, bytes.length);
  const outPtr = wasm.out_ptr();
  const outLen = wasm.out_len();
  const text = outLen > 0 ? dec.decode(new Uint8Array(wasm.memory.buffer, outPtr, outLen)) : '{}';
  wasm.out_free();
  try {
    return JSON.parse(text);
  } catch {
    return { ok: false, effects: [] };
  }
}

// Page reprise après une mise à jour silencieuse (app-update.js) : index.html a déjà reposé
// l'écran ; il reste en place jusqu'à ce que la vraie page soit prête.
let resume = window.__mxResume || null;
let resumeLoader = null;
let settleUntil = 0;
const RESUME_WAIT_MS = 5000;

/** Écran d'attente pendant une reprise : l'écran gardé reste affiché à sa place. */
function holdResumeLoader(target, html) {
  if (!resume || !html.includes('class="mx-loader')) return false;
  if (resumeLoader === null) {
    setTimeout(() => {
      if (!resume) return;
      resume = null;
      target.innerHTML = resumeLoader;
      mountLoaders(target);
    }, RESUME_WAIT_MS);
  }
  resumeLoader = html;
  return true;
}

/** Vraie page montée : même défilement, sans rejouer les animations d'entrée. */
function finishResume() {
  if (resume) {
    const { y } = resume;
    resume = null;
    settleUntil = performance.now() + 1500;
    window.scrollTo({ top: y, behavior: 'instant' });
  }
  // Les documents qui arrivent juste après remontent la page : même discrétion.
  if (performance.now() < settleUntil) settleAnimations();
}

function buildInitPayload() {
  return {
    op: 'init',
    isAdmin: IS_ADMIN,
    rootPrefix: ROOT_PREFIX,
    hash: location.hash,
    prefersDark: !!window.matchMedia?.('(prefers-color-scheme: dark)').matches,
    tzOffsetMin: -new Date().getTimezoneOffset(),
    storage: readAllStorage(localStorage),
    session: readAllStorage(sessionStorage),
    resume: resume?.view || null,
  };
}

async function detectRemoteEngine() {
  if (location.protocol === 'file:') return false;
  try {
    const ac = typeof AbortController === 'function' ? new AbortController() : null;
    const tid = ac ? setTimeout(() => ac.abort(), 1800) : null;
    const resp = await fetch(`${ROOT_PREFIX}api/health`, {
      method: 'GET',
      cache: 'no-store',
      headers: { Accept: 'application/json' },
      signal: ac?.signal,
    });
    if (tid) clearTimeout(tid);
    if (!resp.ok) return false;
    const data = await resp.json().catch(() => null);
    return hasRemoteEngine(data);
  } catch {
    return false;
  }
}

async function postServerEngine(payload, allowReinit = true) {
  const headers = {
    'Content-Type': 'application/json',
    'X-Mathix-Scope': IS_ADMIN ? 'admin' : 'student',
  };
  if (serverSessionId) headers['X-Mathix-Session'] = serverSessionId;
  if (IS_ADMIN && adminToken) headers.Authorization = `Bearer ${adminToken}`;
  const resp = await fetch(`${ROOT_PREFIX}api/engine`, {
    method: 'POST',
    credentials: 'same-origin',
    cache: 'no-store',
    headers,
    body: JSON.stringify(payload),
  });
  const nextSid = resp.headers.get('X-Mathix-Session');
  if (nextSid) serverSessionId = nextSid;
  const data = await resp.json().catch(() => ({ ok: false, effects: [] }));
  if (data?.sessionId && !serverSessionId) serverSessionId = String(data.sessionId);
  if (data?.reinit && allowReinit && payload?.op !== 'init') {
    const initRes = await postServerEngine({ ...buildInitPayload(), now: Date.now() }, false);
    if (initRes?.macros) MACROS = initRes.macros;
    return postServerEngine(payload, false);
  }
  return data;
}

function send(payload) {
  const body = { ...payload, now: Date.now() };
  if (useServerEngine) {
    const job = engineQueue.then(async () => {
      const res = await postServerEngine(body);
      if (res?.macros) MACROS = res.macros;
      if (res && Array.isArray(res.effects)) runEffects(res.effects);
      return res;
    });
    engineQueue = job.catch(() => {});
    return job;
  }
  const res = callWasm(body);
  if (res && Array.isArray(res.effects)) runEffects(res.effects);
  return res;
}

function enhanceLessonUI(root) {
  if (!root || typeof root.querySelectorAll !== 'function') return;
  setupWhyCards(root);
  restoreAppGuides(root);
}

/* ── Correction guidée, étape par étape ─────────────────────────────────────────────
   Ouverte au crayon, la résolution d'une application se lit une étape à la fois : les
   étapes déjà vues restent visibles en retrait, des points marquent l'avancée, ← et →
   naviguent, ✓ referme. Le reste de la fiche s'atténue pendant ce temps (segmentation,
   focalisation de l'attention). Les étapes sont celles de la solution (`.app-step`) ;
   une solution d'un seul bloc est découpée à chaque phrase et à chaque formule centrée.
   Ouverte autrement (« tout déplier », impression), la résolution reste entière. */
const SENTENCE_RE = /([.;:!?])\s+(?=[A-ZÀÂÉÈÊÎÔÛÇ(]|$)/;

function chunkStepNodes(container) {
  const groups = [[]];
  const push = (n) => groups[groups.length - 1].push(n);
  const cut = () => { if (groups[groups.length - 1].length) groups.push([]); };
  for (const node of [...container.childNodes]) {
    if (node.nodeType === 3) {
      let text = node;
      let m = SENTENCE_RE.exec(text.data);
      while (m) {
        const at = m.index + m[1].length;
        const rest = text.splitText(at);
        push(text);
        cut();
        text = rest;
        m = SENTENCE_RE.exec(text.data);
      }
      push(text);
    } else if (node.nodeType === 1 && node.matches('.math-display-shell, .math-display-node, ul, ol, table, .media-stack, figure')) {
      push(node);
      cut();
    } else {
      push(node);
    }
  }
  // Un morceau qui n'est qu'espace ou ponctuation rejoint le précédent.
  const real = groups.filter((g) => g.some((n) => (n.nodeType === 1) || n.data.replace(/[\s.,;:]/g, '')));
  return real;
}

function buildAppSteps(det) {
  const list = det.querySelector('.app-steps-list');
  if (!list) return [];
  if (list.dataset.stepsBuilt === '1') return [...list.querySelectorAll('[data-step]')];
  list.dataset.stepsBuilt = '1';
  let steps = [...list.querySelectorAll(':scope > .app-step')];
  if (steps.length === 1) {
    const host = steps[0].querySelector(':scope > .math-renderer') || steps[0];
    const groups = chunkStepNodes(host);
    if (groups.length >= 2) {
      steps = groups.map((g) => {
        const wrap = document.createElement('div');
        wrap.className = 'app-chunk';
        g[0].parentNode.insertBefore(wrap, g[0]);
        for (const n of g) wrap.appendChild(n);
        return wrap;
      });
    }
  }
  if (steps.length < 2) return [];
  steps.forEach((el, k) => { el.dataset.step = String(k + 1); });
  return steps;
}

/* ── « Pourquoi cette section ? » : badge repliable ─────────────────────────────
   L'introduction de section se présente comme un badge ; un clic déplie la fiche,
   et elle se replie d'elle-même une fois dépassée en descendant. Le replis d'un
   bloc au-dessus de l'écran compense le défilement : la lecture ne saute pas. */
const whyWatch = typeof IntersectionObserver === 'function'
  ? new IntersectionObserver((entries) => {
    for (const e of entries) {
      const top = e.rootBounds ? e.rootBounds.top : 0;
      if (!e.isIntersecting && e.boundingClientRect.bottom <= top + 1) foldWhyCard(e.target, true);
    }
  })
  : null;

function foldWhyCard(blk, keepPlace) {
  if (blk.classList.contains('is-folded')) return;
  const ref = blk.nextElementSibling || blk.parentElement;
  const y0 = ref?.getBoundingClientRect().top ?? 0;
  blk.classList.add('is-folded');
  blk.querySelector(':scope > .why-badge')?.setAttribute('aria-expanded', 'false');
  whyWatch?.unobserve(blk);
  if (keepPlace && ref) {
    const y1 = ref.getBoundingClientRect().top;
    if (Math.abs(y1 - y0) > 0.5) window.scrollBy({ top: y1 - y0, behavior: 'instant' });
  }
}

function unfoldWhyCard(blk) {
  blk.classList.remove('is-folded');
  blk.querySelector(':scope > .why-badge')?.setAttribute('aria-expanded', 'true');
  if (whyWatch) setTimeout(() => { if (!blk.classList.contains('is-folded')) whyWatch.observe(blk); }, 400);
}

function setupWhyCards(root) {
  const ar = document.documentElement.lang === 'ar';
  for (const blk of root.querySelectorAll('.ls-zone .blk[data-t="intro"]')) {
    if (blk.dataset.why === '1' || blk.querySelector('.media-fig')) continue;
    blk.dataset.why = '1';
    blk.classList.add('why-card', 'is-folded');
    const btn = document.createElement('button');
    btn.type = 'button';
    btn.className = 'why-badge';
    btn.setAttribute('aria-expanded', 'false');
    btn.innerHTML = `<span class="why-badge__q" aria-hidden="true">?</span><span>${ar ? 'لماذا هذا الجزء؟' : 'Pourquoi cette section ?'}</span>`;
    blk.prepend(btn);
  }
}

document.addEventListener('click', (ev) => {
  const btn = ev.target instanceof Element ? ev.target.closest('#les .why-badge') : null;
  if (!btn) return;
  const blk = btn.closest('.why-card');
  if (!blk) return;
  if (blk.classList.contains('is-folded')) unfoldWhyCard(blk);
  else foldWhyCard(blk, false);
});

const appGuide = { det: null, steps: [], cur: 1 };

/* Mémoire des corrections : l'étape atteinte est retenue par fiche et par bloc
   (localStorage). Si l'élève passe à autre chose, la correction reste ouverte sur
   la dernière étape affichée ; au retour, elle reprend là où il s'était arrêté. */
const GUIDE_MEM_KEY = 'mathix:guide-steps';
const guideMem = (() => {
  try { return JSON.parse(localStorage.getItem(GUIDE_MEM_KEY) || '{}') || {}; } catch { return {}; }
})();

// Nom durable de la page ouverte (`sync-shell`) : il ne change pas avec l'adresse affichée.
let pageKey = '';

// Clé figée au premier calcul (au rendu de la fiche) : un changement de page
// ultérieur ne doit pas ranger l'étape sous la nouvelle adresse.
function guideKeyOf(det) {
  if (!det) return '';
  if (det.dataset.guideKey) return det.dataset.guideKey;
  const blk = det.closest('[data-blk-idx]');
  if (!blk) return '';
  const path = (pageKey || location.hash.replace(/^#/, '')).split('?')[0];
  det.dataset.guideKey = `${path}::${blk.dataset.blkIdx}`;
  return det.dataset.guideKey;
}

function guideRemember(det, n) {
  const key = guideKeyOf(det);
  if (!key) return;
  if (n > 1) guideMem[key] = { s: n, t: Date.now() };
  else delete guideMem[key];
  const keys = Object.keys(guideMem);
  if (keys.length > 160) {
    keys.sort((a, b) => guideMem[a].t - guideMem[b].t).slice(0, keys.length - 160).forEach((k) => delete guideMem[k]);
  }
  try { localStorage.setItem(GUIDE_MEM_KEY, JSON.stringify(guideMem)); } catch { /* quota */ }
}

function guideRecall(det) {
  return guideMem[guideKeyOf(det)]?.s || 0;
}

// En-tête (barre de progression + compteur) et pied (← →/✓) logés dans le cadre.
function appGuideParts(det) {
  const panel = det.querySelector('.app-steps-list') || det;
  let head = panel.querySelector(':scope > .app-guide-head');
  let foot = panel.querySelector(':scope > .app-guide');
  if (head && foot) return { head, foot };
  head = document.createElement('div');
  head.className = 'app-guide-head';
  head.innerHTML = '<span class="app-guide__dots" aria-hidden="true"></span><span class="app-guide__lbl" aria-hidden="true"></span><span class="sr-only" aria-live="polite"></span>';
  panel.prepend(head);
  foot = document.createElement('div');
  foot.className = 'app-guide';
  foot.innerHTML = '<button type="button" class="app-guide__prev" aria-label="Étape précédente"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6l-6 6 6 6"/></svg></button>'
    + '<button type="button" class="app-guide__next" aria-label="Étape suivante"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6"/></svg></button>';
  panel.appendChild(foot);
  foot.addEventListener('click', (ev) => {
    const t = ev.target instanceof Element ? ev.target : null;
    const prev = t?.closest('.app-guide__prev');
    const next = t?.closest('.app-guide__next');
    if (!prev && !next) return;
    // Une correction laissée en attente reprend le premier plan au premier geste.
    if (appGuide.det !== det) openAppGuide(det, { center: false });
    if (prev) appGuideGo(appGuide.cur - 1);
    else if (appGuide.cur >= appGuide.steps.length) finishAppGuide();
    else appGuideGo(appGuide.cur + 1);
  });
  return { head, foot };
}

const APP_CHECK_SVG = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>';
const APP_NEXT_SVG = '<svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6"/></svg>';

// Affiche les étapes 1..cur d'une correction et met à jour sa barre.
function renderAppSteps(det, steps, cur) {
  for (const el of steps) {
    const k = Number(el.dataset.step);
    el.hidden = k > cur;
    el.classList.toggle('is-past', k < cur);
    el.classList.toggle('is-now', k === cur);
  }
  const { head, foot } = appGuideParts(det);
  head.querySelector('.app-guide__dots').innerHTML = steps.map((_, k) => `<i class="${k < cur ? 'on' : ''}"></i>`).join('');
  const title = steps[cur - 1]?.dataset.title || '';
  head.querySelector('.app-guide__lbl').textContent = `${cur} / ${steps.length}`;
  head.querySelector('.sr-only').textContent = `Étape ${cur} sur ${steps.length}${title ? ` : ${title}` : ''}`;
  foot.querySelector('.app-guide__prev').disabled = cur === 1;
  const next = foot.querySelector('.app-guide__next');
  const last = cur === steps.length;
  if (next.classList.contains('is-done') !== last || !next.dataset.drawn) {
    next.dataset.drawn = '1';
    next.innerHTML = last ? APP_CHECK_SVG : APP_NEXT_SVG;
  }
  next.setAttribute('aria-label', last ? 'Terminer la correction' : 'Étape suivante');
  next.classList.toggle('is-done', last);
  return foot;
}

function appGuideGo(n) {
  const { det, steps } = appGuide;
  if (!det || !steps.length) return;
  appGuide.cur = Math.max(1, Math.min(steps.length, n));
  const cur = appGuide.cur;
  const foot = renderAppSteps(det, steps, cur);
  guideRemember(det, cur);
  // L'étape qui arrive et les boutons doivent rester visibles : on ne fait défiler
  // que le nécessaire, sans jamais pousser le début de l'étape sous la barre du haut.
  const now = steps[cur - 1];
  if (now && cur > 1) {
    const r = now.getBoundingClientRect();
    const head = (document.querySelector('#les .top')?.getBoundingClientRect().bottom || 56) + 16;
    // Le pied colle au bas de l'écran : l'étape doit finir au-dessus de lui.
    const need = r.bottom + foot.offsetHeight + 28;
    let delta = 0;
    if (r.top < head) delta = r.top - head;
    else if (need > window.innerHeight) delta = Math.min(need - window.innerHeight, r.top - head);
    if (delta) window.scrollBy({ top: delta, behavior: 'smooth' });
  }
}

// Tactile : un glissement horizontal net sur la boîte change d'étape. Un geste
// commencé dans une formule qui défile en largeur garde son défilement.
function setupAppGuideSwipe() {
  let start = null;
  const scrollsX = (el) => {
    for (let n = el; n && n.id !== 'les'; n = n.parentElement) {
      if (n.scrollWidth > n.clientWidth + 2 && /auto|scroll/.test(getComputedStyle(n).overflowX)) return true;
    }
    return false;
  };
  document.addEventListener('touchstart', (ev) => {
    const t = ev.target instanceof Element ? ev.target : null;
    const box = t?.closest('#les .is-app-focus .app-steps-list');
    if (!box || !appGuide.det || ev.touches.length !== 1 || scrollsX(t)) { start = null; return; }
    start = { x: ev.touches[0].clientX, y: ev.touches[0].clientY, at: Date.now() };
  }, { passive: true });
  document.addEventListener('touchend', (ev) => {
    if (!start || !appGuide.det) return;
    const p = ev.changedTouches[0];
    const dx = p.clientX - start.x;
    const dy = p.clientY - start.y;
    const quick = Date.now() - start.at < 700;
    start = null;
    if (!quick || Math.abs(dx) < 56 || Math.abs(dx) < Math.abs(dy) * 1.6) return;
    if (dx < 0) {
      if (appGuide.cur < appGuide.steps.length) appGuideGo(appGuide.cur + 1);
    } else if (appGuide.cur > 1) {
      appGuideGo(appGuide.cur - 1);
    }
    navigator.vibrate?.(8);
  }, { passive: true });
}

// Bloc au premier plan sorti de l'écran : l'élève est passé à autre chose.
const guideViewWatch = typeof IntersectionObserver === 'function'
  ? new IntersectionObserver((entries) => {
    for (const e of entries) {
      if (!e.isIntersecting && appGuide.det && e.target.contains(appGuide.det)) parkAppGuide();
    }
  })
  : null;

function openAppGuide(det, { center = true } = {}) {
  if (appGuide.det && appGuide.det !== det) parkAppGuide();
  const steps = buildAppSteps(det);
  const blk = det.closest('.blk');
  appGuide.det = det;
  appGuide.steps = steps;
  delete det.dataset.guideParked;
  document.getElementById('les')?.classList.add('app-focus-on');
  blk?.classList.add('is-app-focus');
  if (steps.length) {
    appGuide.cur = Math.max(1, Math.min(steps.length, guideRecall(det) || 1));
    renderAppSteps(det, steps, appGuide.cur);
  }
  if (center) setTimeout(() => blk?.scrollIntoView({ behavior: 'smooth', block: 'center' }), 60);
  if (blk && guideViewWatch) setTimeout(() => { if (appGuide.det === det) guideViewWatch.observe(blk); }, 900);
}

// Quitter le premier plan sans rien perdre : la correction reste ouverte, arrêtée
// sur la dernière étape affichée, et la fiche retrouve son éclat.
function parkAppGuide() {
  const { det, cur, steps } = appGuide;
  if (!det) return;
  appGuide.det = null;
  appGuide.steps = [];
  const blk = det.closest('.blk');
  if (blk) guideViewWatch?.unobserve(blk);
  document.getElementById('les')?.classList.remove('app-focus-on');
  blk?.classList.remove('is-app-focus');
  if (steps.length && det.isConnected) {
    det.dataset.guideParked = '1';
    guideRemember(det, cur);
  }
}

function resetAppStepsDom(det) {
  delete det.dataset.guideParked;
  for (const el of det.querySelectorAll('[data-step]')) {
    el.hidden = false;
    el.classList.remove('is-past', 'is-now');
  }
  det.querySelectorAll('.app-guide, .app-guide-head').forEach((el) => el.remove());
}

// Fermeture au crayon : on retient l'étape pour reprendre au même endroit.
function closeAppGuide(collapse) {
  const { det, cur, steps } = appGuide;
  if (!det) return;
  if (steps.length) guideRemember(det, cur);
  appGuide.det = null;
  appGuide.steps = [];
  const blk = det.closest('.blk');
  if (blk) guideViewWatch?.unobserve(blk);
  document.getElementById('les')?.classList.remove('app-focus-on');
  blk?.classList.remove('is-app-focus');
  resetAppStepsDom(det);
  if (collapse && det.open) {
    det.dataset.guideClosing = '1';
    det.open = false;
    det.querySelector('summary')?.focus({ preventScroll: true });
  }
}

// ✓ : correction terminée, la prochaine ouverture repart de la première étape.
function finishAppGuide() {
  const det = appGuide.det;
  closeAppGuide(true);
  if (det) guideRemember(det, 0);
}

// Après chaque rendu : rouvrir les corrections laissées en cours sur leur étape,
// et rendre le premier plan au bloc qui l'avait si le rendu l'a remplacé.
function restoreAppGuides(root) {
  const active = appGuide.det && !appGuide.det.isConnected ? guideKeyOf(appGuide.det) : '';
  const activeCur = appGuide.cur;
  if (active) { appGuide.det = null; appGuide.steps = []; }
  for (const det of root.querySelectorAll('#les details.app-sol, details.app-sol')) {
    if (det.dataset.guideRestored === '1') continue;
    det.dataset.guideRestored = '1';
    const key = guideKeyOf(det);
    if (active && key === active) {
      det.open = true;
      openAppGuide(det, { center: false });
      appGuideGo(activeCur);
      continue;
    }
    const n = guideRecall(det);
    if (!n) continue;
    const steps = buildAppSteps(det);
    if (!steps.length) continue;
    det.open = true;
    det.dataset.guideParked = '1';
    renderAppSteps(det, steps, Math.min(n, steps.length));
  }
}

function setupAppGuide() {
  document.addEventListener('click', (ev) => {
    const t = ev.target instanceof Element ? ev.target : null;
    const sum = t?.closest('#les details.app-sol > summary');
    if (sum) {
      const det = sum.parentElement;
      // Correction en attente : le crayon la remet au premier plan au lieu de la fermer.
      if (det.open && det.dataset.guideParked === '1' && appGuide.det !== det) {
        ev.preventDefault();
        openAppGuide(det);
        return;
      }
      // Un clic sur le crayon marque l'ouverture comme volontaire : seule celle-ci guide.
      det.dataset.userToggle = '1';
      return;
    }
    // Un clic ailleurs que dans le bloc au premier plan : l'élève passe à autre chose.
    if (appGuide.det && t && !appGuide.det.closest('.blk')?.contains(t)
      && !t.closest('.blank-pop, dialog, [role="tooltip"], .lex-tip, #les .top')) {
      parkAppGuide();
    }
  }, true);
  document.addEventListener('toggle', (ev) => {
    const det = ev.target;
    if (!(det instanceof HTMLDetailsElement) || !det.matches('#les details.app-sol')) return;
    const sum = det.querySelector(':scope > summary.app-sol-summary');
    if (sum) {
      const lbl = det.open ? 'Masquer la solution' : 'Voir la solution';
      sum.setAttribute('aria-label', lbl);
      sum.title = lbl;
    }
    const user = det.dataset.userToggle === '1';
    delete det.dataset.userToggle;
    if (det.dataset.guideClosing === '1') { delete det.dataset.guideClosing; return; }
    if (det.open && user) openAppGuide(det);
    else if (!det.open) {
      if (appGuide.det === det) closeAppGuide(false);
      else if (det.dataset.guideParked === '1') resetAppStepsDom(det);
    }
  }, true);
  window.addEventListener('keydown', (ev) => {
    if (!appGuide.det || ev.defaultPrevented) return;
    if (ev.key === 'Escape' && !document.querySelector('dialog[open]')) {
      const sum = appGuide.det.querySelector('summary');
      parkAppGuide();
      sum?.focus({ preventScroll: true });
      return;
    }
    const tag = document.activeElement?.tagName;
    if (tag === 'INPUT' || tag === 'TEXTAREA') return;
    if (ev.key === 'ArrowRight' && appGuide.steps.length) { ev.preventDefault(); ev.stopPropagation(); appGuideGo(appGuide.cur + 1); }
    else if (ev.key === 'ArrowLeft' && appGuide.steps.length) { ev.preventDefault(); ev.stopPropagation(); appGuideGo(appGuide.cur - 1); }
  }, true);
  // Changement de page : l'étape est retenue, la correction sera rouverte au retour.
  window.addEventListener('hashchange', () => parkAppGuide());
}

const EMOJI_STRIP_RE = /[\u{1F300}-\u{1FAFF}\u{2600}-\u{27BF}\uFE0F]/gu;

function enhanceFocusDialog(dlg) {
  if (!dlg || dlg.id !== 'focus-dlg') return;
  // Keep the compact view-toggle icon and place it with the footer controls.
  const viewToggle = dlg.querySelector('.focus-pill-btn[data-action="focus-toggle-mode"]');
  const controls = dlg.querySelector('.focus-foot-controls');
  if (viewToggle && controls && viewToggle.parentElement !== controls) controls.prepend(viewToggle);
  // Clean decorative icons and emojis inside the Focus modal.
  for (const el of dlg.querySelectorAll('.focus-badge-ico')) {
    el.remove();
  }
  for (const el of dlg.querySelectorAll('.focus-dlg__badge span, .focus-dlg__mode-tag, .focus-section-eyebrow')) {
    if (el.textContent && EMOJI_STRIP_RE.test(el.textContent)) {
      el.textContent = el.textContent.replace(EMOJI_STRIP_RE, '').replace(/\s+/g, ' ').trim();
    }
  }
  const closeBtn = dlg.querySelector('.focus-close-btn');
  if (closeBtn) {
    closeBtn.setAttribute('aria-label', 'Fermer');
    closeBtn.setAttribute('title', 'Fermer');
  }
  // Clean Notion-style labels on remaining footer controls
  for (const btn of dlg.querySelectorAll('.focus-foot-controls button')) {
    const act = btn.dataset.action || '';
    if (act === 'focus-prev') btn.textContent = 'Précédent';
    else if (act === 'focus-next') btn.textContent = 'Suivant';
    else if (act === 'focus-nav-block') {
      const txt = (btn.textContent || '').replace(/[←→]/g, '').trim();
      if (txt) btn.textContent = txt;
    }
  }
  // Hide footer completely when no actionable step/block controls are visible (X is in header)
  const foot = dlg.querySelector('.focus-dlg__foot');
  if (foot) {
    const visibleBtns = Array.from(foot.querySelectorAll('.focus-foot-controls button')).filter((b) => {
      const act = b.dataset.action || '';
      return act !== 'focus-close' && !b.classList.contains('focus-ghost-btn');
    });
    const hasDots = !!foot.querySelector('.focus-dot');
    foot.hidden = visibleBtns.length === 0 && !hasDots;
  }
}

const lexiconRestoreTimers = new WeakMap();
const lexiconWordChar = /[\p{L}\p{N}]/u;

function foldLexiconText(value) {
  return String(value || '')
    .normalize('NFD')
    .replace(/\p{M}/gu, '')
    .toLowerCase()
    .replace(/œ/g, 'oe')
    .replace(/æ/g, 'ae')
    .replace(/[’‘‛`´]/g, "'")
    .replace(/[‐‑‒–—−]/g, '-');
}

function lexiconKey(value) {
  return foldLexiconText(value).replace(/\s+/g, ' ').trim();
}

function normalizeLexiconNodeText(value) {
  let normalized = '';
  const starts = [];
  const ends = [];
  for (let i = 0; i < value.length;) {
    const cp = value.codePointAt(i);
    const char = String.fromCodePoint(cp);
    const next = i + char.length;
    const folded = foldLexiconText(char);
    if (!folded && /\p{M}/u.test(char) && ends.length) {
      ends[ends.length - 1] = next;
    } else {
      for (let j = 0; j < folded.length; j++) {
        normalized += folded[j];
        starts.push(i);
        ends.push(next);
      }
    }
    i = next;
  }
  return { normalized, starts, ends };
}

function lexiconCharBefore(value, index) {
  if (index <= 0) return '';
  const low = value.charCodeAt(index - 1);
  const start = low >= 0xdc00 && low <= 0xdfff && index > 1 ? index - 2 : index - 1;
  return value.slice(start, index);
}

function lexiconCharAt(value, index) {
  if (index >= value.length) return '';
  const cp = value.codePointAt(index);
  return String.fromCodePoint(cp);
}

function lexiconEntriesFrom(lesson) {
  const entries = new Map();
  for (const item of lesson.querySelectorAll('.lex-item[data-lex-term][data-lex-ar]')) {
    const term = (item.dataset.lexTerm || '').trim();
    const arabic = (item.dataset.lexAr || '').trim();
    if (!term || !arabic) continue;
    let variants = [];
    try {
      const parsed = JSON.parse(item.dataset.lexVariants || '[]');
      if (Array.isArray(parsed)) variants = parsed.filter((variant) => typeof variant === 'string');
    } catch {}
    for (const candidate of [term, ...variants]) {
      const key = lexiconKey(candidate);
      if (key && !entries.has(key)) entries.set(key, { term, arabic });
    }
  }
  const terms = [...entries.keys()].sort((a, b) => b.length - a.length);
  if (!terms.length) return null;
  const patterns = terms.map((term) => term.split(' ').map((part) => part.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('\\s+'));
  return { entries, matcher: new RegExp(patterns.join('|'), 'giu') };
}

function makeLexiconTerm(displayText, entry) {
  const span = document.createElement('span');
  span.className = 'lexicon-term';
  span.dataset.lexiconTerm = '1';
  span.dataset.lexFr = displayText;
  span.dataset.lexAr = entry.arabic;
  span.setAttribute('role', 'button');
  span.setAttribute('tabindex', '0');
  span.setAttribute('aria-pressed', 'false');
  span.setAttribute('aria-label', `Traduire « ${displayText} » en arabe`);
  span.setAttribute('title', 'Cliquer pour voir la traduction en arabe');
  span.textContent = displayText;
  return span;
}

function highlightLexiconTextNode(node, lexicon) {
  const source = node.nodeValue || '';
  if (!source.trim()) return;
  const mapped = normalizeLexiconNodeText(source);
  const matches = [];
  lexicon.matcher.lastIndex = 0;
  let match;
  while ((match = lexicon.matcher.exec(mapped.normalized))) {
    const start = match.index;
    const end = start + match[0].length;
    if (lexiconWordChar.test(lexiconCharBefore(mapped.normalized, start)) || lexiconWordChar.test(lexiconCharAt(mapped.normalized, end))) continue;
    const entry = lexicon.entries.get(lexiconKey(match[0]));
    const originalStart = mapped.starts[start];
    const originalEnd = mapped.ends[end - 1];
    if (entry && Number.isInteger(originalStart) && Number.isInteger(originalEnd)) {
      matches.push({ start: originalStart, end: originalEnd, entry });
    }
  }
  if (!matches.length || !node.parentNode) return;
  const fragment = document.createDocumentFragment();
  let cursor = 0;
  for (const item of matches) {
    if (item.start < cursor) continue;
    fragment.appendChild(document.createTextNode(source.slice(cursor, item.start)));
    fragment.appendChild(makeLexiconTerm(source.slice(item.start, item.end), item.entry));
    cursor = item.end;
  }
  fragment.appendChild(document.createTextNode(source.slice(cursor)));
  node.parentNode.replaceChild(fragment, node);
}

function highlightLessonLexicon(root) {
  if (!root || typeof root.querySelectorAll !== 'function') return;
  const lesson = root.id === 'les' ? root : root.querySelector('#les') || document.getElementById('les');
  if (!lesson) return;
  const isFocus = root.id === 'focus-dlg' || root.closest?.('#focus-dlg');
  const scope = isFocus ? root : lesson;
  // Fast-path: Rust WASM `lexicon.rs` already highlighted terms at render time (0ms JS overhead).
  if (scope.dataset?.lexReady === '1' || scope.querySelector?.('[data-lex-ready="1"]')) return;
  const lexicon = lexiconEntriesFrom(lesson);
  if (!lexicon) return;
  const containers = isFocus
    ? [...(scope.matches?.('.focus-dlg__content') ? [scope] : []), ...scope.querySelectorAll('.focus-dlg__content')]
    : [...scope.querySelectorAll('.blk .bx, .revision-purpose-list')];
  const excluded = '.math-tex, .math-inline-rendered, .math-display-shell, .katex, .math-blank, .lex-item, .lexicon-term, button, a, input, textarea, select, code, pre, [role="button"]';
  for (const container of containers) {
    const walker = document.createTreeWalker(container, NodeFilter.SHOW_TEXT, {
      acceptNode(node) {
        const parent = node.parentElement;
        if (!parent || parent.closest(excluded)) return NodeFilter.FILTER_REJECT;
        return NodeFilter.FILTER_ACCEPT;
      },
    });
    const nodes = [];
    while (walker.nextNode()) nodes.push(walker.currentNode);
    for (const node of nodes) highlightLexiconTextNode(node, lexicon);
  }
}

function setLexiconTranslation(term, translated) {
  const previous = lexiconRestoreTimers.get(term);
  if (previous) clearTimeout(previous);
  const french = term.dataset.lexFr || '';
  if (translated) {
    term.textContent = term.dataset.lexAr || french;
    term.classList.add('is-translated');
    term.setAttribute('lang', 'ar');
    term.setAttribute('dir', 'rtl');
    term.setAttribute('aria-pressed', 'true');
    term.setAttribute('aria-label', `Afficher en français : ${french}`);
    term.setAttribute('title', 'Cliquer pour revenir au français');
    lexiconRestoreTimers.set(term, setTimeout(() => setLexiconTranslation(term, false), 5000));
  } else {
    term.textContent = french;
    term.classList.remove('is-translated');
    term.removeAttribute('lang');
    term.removeAttribute('dir');
    term.setAttribute('aria-pressed', 'false');
    term.setAttribute('aria-label', `Traduire « ${french} » en arabe`);
    term.setAttribute('title', 'Cliquer pour voir la traduction en arabe');
    lexiconRestoreTimers.delete(term);
  }
}

function toggleLexiconTranslation(term) {
  setLexiconTranslation(term, term.getAttribute('aria-pressed') !== 'true');
}

// Exécute `fn` une fois la transition de page en cours terminée : un rendu lourd
// pendant son démarrage figerait l'image au moment du clic.
function afterNavSettled(fn) {
  const vt = activeVT;
  if (!vt?.finished) return fn();
  vt.finished.then(fn, fn);
}

// Rendu KaTeX mémorisé : les mêmes expressions reviennent d'une fiche à l'autre
// (et à chaque retour sur la même fiche) ; seule l'insertion HTML est refaite.
const katexCache = new Map();
function renderTexSlot(el) {
  const tex = el.dataset.tex || '';
  const displayMode = el.dataset.display === '1';
  const key = (displayMode ? 'D' : 'I') + tex;
  let html = katexCache.get(key);
  if (html === undefined) {
    try {
      html = window.katex.renderToString(tex, {
        displayMode,
        output: 'htmlAndMathml',
        throwOnError: false,
        strict: false,
        trust: true,
        macros: MACROS,
      });
    } catch {
      html = null;
    }
    if (katexCache.size > 6000) katexCache.clear();
    katexCache.set(key, html);
  }
  if (html === null) el.textContent = tex;
  else el.innerHTML = html;
  el.dataset.rendered = '1';
}
function renderTexIn(scope, skip) {
  let n = 0;
  for (const el of scope.querySelectorAll('.math-tex[data-tex]:not([data-rendered="1"])')) {
    if (skip && skip(el)) continue;
    renderTexSlot(el);
    n += 1;
  }
  return n;
}

// Fiche longue : les formules des feuilles hors écran sont rendues plus tard — à
// l'approche (IntersectionObserver, 1,5 écran d'avance) ou pendant les temps morts —,
// au lieu de bloquer l'ouverture de la fiche (≈ 1 s sur un téléphone moyen).
const MATH_EAGER_BUDGET = 60;
const lazyMathZones = new Set();
let lazyMathIO = null;
let lazyMathIdle = 0;
function renderLazyZone(zone) {
  if (!lazyMathZones.delete(zone)) return;
  lazyMathIO?.unobserve(zone);
  delete zone.dataset.mathLazy;
  if (!zone.isConnected || typeof window.katex === 'undefined') return;
  renderTexIn(zone);
  fitDisplayMath(zone);
  scheduleBlankHydrate();
}
// Les trous d'une feuille différée n'existent qu'une fois ses formules rendues : on
// (ré)attribue alors les identifiants, regroupés pour ne pas recompter à chaque feuille.
let blankHydrateTimer = 0;
function scheduleBlankHydrate() {
  clearTimeout(blankHydrateTimer);
  blankHydrateTimer = setTimeout(() => {
    const les = document.getElementById('les');
    if (les) hydrateBlanks(les);
  }, 120);
}
function pumpLazyMath() {
  lazyMathIdle = 0;
  const idle = window.requestIdleCallback || ((fn) => setTimeout(() => fn({ timeRemaining: () => 8 }), 32));
  lazyMathIdle = idle((dl) => {
    lazyMathIdle = 0;
    for (const zone of lazyMathZones) {
      renderLazyZone(zone);
      if (dl.timeRemaining() < 6) break;
    }
    if (lazyMathZones.size) pumpLazyMath();
  }, { timeout: 900 });
}
/** Rend tout de suite les formules encore différées (impression, recherche). */
function flushLazyMath() {
  for (const zone of [...lazyMathZones]) renderLazyZone(zone);
}
window.addEventListener('beforeprint', flushLazyMath);
/** Imprime la page une fois toutes ses formules rendues ET leurs polices chargées : sans
    cela, les grands délimiteurs (KaTeX_Size1…4) manquent sur la feuille. */
async function printPage() {
  flushLazyMath();
  await Promise.race([mathFontsReady(), new Promise((r) => setTimeout(r, 3000))]);
  window.print();
}
function mathFontsReady() {
  const polices = ['Size1', 'Size2', 'Size3', 'Size4', 'AMS'].map((n) => document.fonts?.load(`1em KaTeX_${n}`));
  return Promise.allSettled([...polices, document.fonts?.ready]);
}
document.addEventListener('keydown', (e) => {
  if (!(e.ctrlKey || e.metaKey) || e.altKey || e.shiftKey || e.key.toLowerCase() !== 'p') return;
  // Fenêtre d'impression ouverte : le raccourci vaut le bouton « Imprimer ».
  const dlg = document.getElementById('print-dlg');
  if (dlg?.open) {
    e.preventDefault();
    dlg.querySelector('[data-action="print-confirm"]')?.click();
    return;
  }
  // La fiche express prépare elle-même ses figures (runtime.js) ; le Studio a son atelier.
  if (e.defaultPrevented || document.body.dataset.v === 'admin' || document.getElementById('xp')) return;
  e.preventDefault();
  // Un exercice ou une épreuve : on passe par la fenêtre de réglages.
  if (document.querySelector('#exo [data-action="exo-print"], #exo-menu [data-action="exo-print"]')) {
    send({ op: 'event', action: 'exo-print', data: {} });
    return;
  }
  printPage();
});
function deferZoneMath(zones) {
  if (typeof IntersectionObserver === 'function' && !lazyMathIO) {
    lazyMathIO = new IntersectionObserver((entries) => {
      for (const en of entries) if (en.isIntersecting) renderLazyZone(en.target);
    }, { rootMargin: '150% 0px 150% 0px' });
  }
  for (const zone of zones) {
    zone.dataset.mathLazy = '1';
    lazyMathZones.add(zone);
    lazyMathIO?.observe(zone);
  }
  if (!lazyMathIdle) pumpLazyMath();
}

// Fiche « Révision express » : KaTeX avec les macros de l'app, événements vers le moteur.
const EXPRESS_HOST = {
  send: (payload) => send(payload),
  profileId: () => activeStudentUid || '',
  tex(tex, display = false) {
    if (typeof window.katex === 'undefined') return null;
    try {
      return window.katex.renderToString(tex, { displayMode: display, output: 'htmlAndMathml', throwOnError: false, strict: false, trust: true, macros: MACROS });
    } catch {
      return null;
    }
  },
};

// Studio : atelier TikZ (choix, code et aperçu d'une figure), chargé au premier clic.
/* global __ATELIER_TIKZ__ */
async function ouvreAtelierTikz(btn) {
  if (btn.getAttribute('aria-busy') === 'true') return;
  btn.setAttribute('aria-busy', 'true');
  try {
    const { atelier: mode, ptr, tpl, ref, code, alt, sorte, sortie, mi, url, src } = btn.dataset;
    const commun = JSON.parse(document.getElementById(sortie === 'media' ? 'st-tikz-media' : 'st-tikz')?.textContent || '{}');
    const { ouvreAtelier } = await import(__ATELIER_TIKZ__);
    await ouvreAtelier({
      figures: [],
      ...commun,
      mode,
      ptr,
      tpl,
      ref,
      code,
      alt,
      sorte,
      sortie,
      mi,
      fichier: url,
      origine: src,
      tex: EXPRESS_HOST.tex,
      envoie: (action, data) => send({ op: 'event', action, data, value: '' }),
    });
  } catch (e) {
    console.warn('[atelier]', e);
    showToast('Atelier des figures indisponible : vérifiez la connexion, puis réessayez.', 'err');
  } finally {
    btn.removeAttribute('aria-busy');
  }
}

// Admin : l'onglet « Animations & voix », chargé à sa première ouverture. L'hôte peut redessiner la page, l'onglet garde son état.
/* global __ATELIER_LECONS__, __LECONS__ */
let onglet = null;
function monteOngletLecons() {
  const hote = document.getElementById('adm-lecons');
  if (!hote) { onglet?.then((x) => x.quitte(), () => {}); return; }
  if (onglet) { onglet.then((x) => { if (hote.isConnected) x.place(hote); }, () => {}); return; }
  onglet = import(__ATELIER_LECONS__).then(({ monteLecons }) => monteLecons(hote, { wasm: __MANIM_WASM__, lecons: __LECONS__, autorise: authHeaders, tex: EXPRESS_HOST.tex, avise: showToast }));
  onglet.catch((e) => {
    console.warn('[lecons]', e);
    onglet = null;
    if (hote.isConnected) hote.innerHTML = '<p class="lec-attente" role="alert">Les animations n’ont pas pu s’ouvrir. Vérifiez la connexion, puis revenez sur cet onglet.</p>';
  });
}

function hydrateMath(root) {
  if (!root) return;
  if (IS_ADMIN) monteOngletLecons();
  monteAnimation(root, (url) => jsonCache.get(url), (path, pct) => send({ op: 'event', action: 'lesson-progress', data: { path, pct } }));
  enhanceLessonUI(root);
  highlightLessonLexicon(root);
  fitMedia(root);
  if (typeof window.katex === 'undefined') {
    mountExpress(root, EXPRESS_HOST);
    return;
  }
  const zones = root.querySelectorAll?.('.ls-zone:not([data-math-lazy])') || [];
  if (zones.length > 1) {
    let budget = MATH_EAGER_BUDGET;
    const later = [];
    for (const zone of zones) {
      if (budget > 0) budget -= renderTexIn(zone);
      else later.push(zone);
    }
    // Hors feuilles (en-tête, sommaire) : toujours tout de suite.
    renderTexIn(root, (el) => !!el.closest('.ls-zone'));
    if (later.length) deferZoneMath(later);
  } else {
    renderTexIn(root);
  }
  hydrateBlanks(root);
  fitDisplayMath(root);
  mountExpress(root, EXPRESS_HOST);
  // Figures TikZ d'un exercice ou d'un quiz ; sur une feuille, on attend qu'elles soient dessinées.
  root._figures = root.querySelector?.('.media-fig--tikz') ? montrerFigures(root, { tex: EXPRESS_HOST.tex }) : null;
}

function applyBlankVisualState(el) {
  const bid = el.dataset.bid || '';
  const isRevealed = revealAllBlanks || (bid !== '' && revealedBlanksSet.has(bid));
  el.classList.toggle('revealed', isRevealed);
  el.setAttribute('aria-pressed', String(isRevealed));
  el.setAttribute('aria-expanded', String(isRevealed));
  const outcome = isRevealed ? blankOutcome.get(bid) : undefined;
  el.classList.toggle('is-found', outcome === 'found');
  el.classList.toggle('is-given', outcome === 'given');
}

/* ── Trous : révélation ou liste de réponses candidates ─────────────────────────────
   La plupart des trous se révèlent d'un clic. Environ un sur cinq propose une courte
   liste : la bonne réponse et des leurres plausibles fournis par le moteur. Le moteur
   juge le choix et qualifie l'écart : juste → trou « trouvé » ; premier écart → indice
   ciblé ; second → réponse donnée. L'attendu est lu dans la source LaTeX de la formule
   (n-ième \blank{…}) ou, hors formule, dans le texte du trou. */
const blankOutcome = new Map();
const ESC_MAP = { '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' };
const esc = (v) => String(v).replace(/[&<>"']/g, (c) => ESC_MAP[c]);
const BLANK_MACROS = ['\\htmlClass{math-blank}{', '\\blank{', '\\blanck{', '\\balck{'];

function texBlankContents(tex) {
  const found = [];
  let i = 0;
  while (i < tex.length) {
    let hit = null;
    for (const m of BLANK_MACROS) {
      if (tex.startsWith(m, i)) { hit = m; break; }
    }
    if (!hit) { i += tex[i] === '\\' ? 2 : 1; continue; }
    const open = i + hit.length - 1;
    let depth = 0;
    let j = open;
    for (; j < tex.length; j += 1) {
      const c = tex[j];
      if (c === '\\') { j += 1; continue; }
      if (c === '{') depth += 1;
      else if (c === '}') { depth -= 1; if (depth === 0) break; }
    }
    found.push(tex.slice(open + 1, j));
    // Les trous imbriqués restent comptés, dans l'ordre du document.
    i = open + 1;
  }
  return found;
}

function blankExpected(blank) {
  const slot = blank.closest('.math-tex[data-tex]');
  if (slot) {
    const idx = [...slot.querySelectorAll('.math-blank')].indexOf(blank);
    const bodies = texBlankContents(slot.dataset.tex || '');
    if (idx >= 0 && bodies[idx] != null) return bodies[idx].trim();
    const ann = blank.closest('.katex')?.querySelector('annotation[encoding="application/x-tex"]');
    if (ann && idx >= 0) {
      const alt = texBlankContents(ann.textContent || '')[idx];
      if (alt != null) return alt.trim();
    }
  }
  return (blank.textContent || '').replace(/\s+/g, ' ').trim();
}

function setBlankRevealed(blank, revealed, outcome) {
  const bid = blank.dataset.bid || '';
  if (outcome && revealed) blankOutcome.set(bid, outcome);
  else if (!revealed) blankOutcome.delete(bid);
  if (bid) {
    if (revealed) revealedBlanksSet.add(bid);
    else revealedBlanksSet.delete(bid);
    for (const peer of document.querySelectorAll(`.math-blank[data-bid="${CSS.escape(bid)}"]`)) applyBlankVisualState(peer);
  } else {
    blank.classList.toggle('revealed', revealed);
    blank.setAttribute('aria-pressed', String(revealed));
    blank.setAttribute('aria-expanded', String(revealed));
  }
  send({ op: 'event', action: 'toggle-blank', data: { bid, revealed: String(revealed) } });
}

const blankPop = { el: null, blank: null, raf: 0, closeTimer: 0 };

// Un trou éligible sur cinq, dans l'ordre de la fiche, se complète par une liste de
// réponses candidates (20 %) ; les autres se révèlent d'un clic (80 %). Les réponses
// longues (tableaux, lignes entières) restent à révéler. Le choix ne dépend que du
// contenu : il est le même à chaque ouverture et sur chaque appareil.
const choiceBlankCache = { key: '', ids: new Set() };
function isChoiceBlank(blank) {
  const bid = blank.dataset.bid || '';
  if (!bid) return false;
  const all = document.querySelectorAll('#les .math-blank[data-bid]');
  const key = `${activeSheetHash}:${all.length}`;
  if (choiceBlankCache.key !== key) {
    const ids = new Set();
    let n = 0;
    for (const b of all) {
      const e = blankExpected(b);
      if (!e || e.length > 70 || /\\begin|\\\\/.test(e)) continue;
      if (n % 5 === 2) ids.add(b.dataset.bid);
      n += 1;
    }
    choiceBlankCache.key = key;
    choiceBlankCache.ids = ids;
  }
  return choiceBlankCache.ids.has(bid);
}

function blankPool(blank) {
  const math = !!blank.closest('.math-tex[data-tex]');
  // Les trous les plus proches d'abord : leurs réponses parlent du même sujet.
  const all = [...document.querySelectorAll('#les .math-blank')];
  const at = all.indexOf(blank);
  const order = all.map((b, k) => [Math.abs(k - at), b]).sort((x, y) => x[0] - y[0]);
  const seen = new Set();
  const pool = [];
  for (const [, b] of order) {
    if (b === blank || !!b.closest('.math-tex[data-tex]') !== math) continue;
    const e = blankExpected(b);
    if (!e || e.length > 70 || seen.has(e)) continue;
    seen.add(e);
    pool.push(e);
    if (pool.length >= 60) break;
  }
  return { math, pool };
}

function blankPopEl() {
  if (blankPop.el) return blankPop.el;
  const el = document.createElement('div');
  el.className = 'blank-pop';
  el.hidden = true;
  el.setAttribute('role', 'dialog');
  el.setAttribute('aria-label', 'Choisir la bonne réponse');
  el.innerHTML = '<p class="blank-pop__lbl">Choisis la bonne réponse</p>'
    + '<div class="blank-pop__opts" role="group"></div>'
    + '<p class="blank-pop__msg" aria-live="polite"></p>';
  el.addEventListener('click', (ev) => {
    const opt = ev.target instanceof Element ? ev.target.closest('.blank-pop__opt') : null;
    const blank = blankPop.blank;
    if (!opt || !blank || opt.disabled || el.classList.contains('is-given')) return;
    blankPop.lastOpt = opt;
    send({ op: 'event', action: 'check-blank', data: { bid: blank.dataset.bid || '', answer: opt.dataset.answer || '', expected: blankExpected(blank) } });
  });
  el.addEventListener('keydown', (ev) => {
    if (ev.key === 'Escape') { ev.preventDefault(); ev.stopPropagation(); closeBlankPop(true); }
  });
  document.body.appendChild(el);
  blankPop.el = el;
  return el;
}

function placeBlankPop() {
  const { el, blank } = blankPop;
  if (!el || el.hidden || !blank?.isConnected) return;
  const r = blank.getBoundingClientRect();
  const vv = window.visualViewport;
  const vw = vv?.width || window.innerWidth;
  const vh = vv?.height || window.innerHeight;
  const w = el.offsetWidth;
  const h = el.offsetHeight;
  let left = r.left + r.width / 2 - w / 2;
  left = Math.max(8, Math.min(left, vw - w - 8));
  let top = r.bottom + 10;
  const above = top + h > vh - 8 && r.top - h - 10 > 8;
  if (above) top = r.top - h - 10;
  el.classList.toggle('is-above', above);
  el.style.setProperty('--bp-x', `${Math.round(left)}px`);
  el.style.setProperty('--bp-y', `${Math.round(top)}px`);
  el.style.setProperty('--bp-arrow', `${Math.round(Math.max(14, Math.min(w - 14, r.left + r.width / 2 - left)))}px`);
}

function onBlankPopMove() {
  if (blankPop.raf) return;
  blankPop.raf = requestAnimationFrame(() => { blankPop.raf = 0; placeBlankPop(); });
}

function renderChoice(text, math) {
  if (!math || !window.katex) return esc(text);
  try {
    return window.katex.renderToString(text, { output: 'htmlAndMathml', throwOnError: false, strict: false, trust: true, macros: MACROS });
  } catch {
    return esc(text);
  }
}

function openBlankChoices(blank, options, math) {
  const el = blankPopEl();
  clearTimeout(blankPop.closeTimer);
  if (blankPop.blank && blankPop.blank !== blank) blankPop.blank.classList.remove('is-asking');
  blankPop.blank = blank;
  blank.classList.add('is-asking');
  el.classList.remove('is-given');
  el.querySelector('.blank-pop__msg').textContent = '';
  el.querySelector('.blank-pop__opts').innerHTML = options
    .map((o) => `<button type="button" class="blank-pop__opt${math ? ' is-math' : ''}" data-answer="${esc(o)}">${renderChoice(o, math)}</button>`)
    .join('');
  el.hidden = false;
  placeBlankPop();
  window.addEventListener('scroll', onBlankPopMove, { capture: true, passive: true });
  window.addEventListener('resize', onBlankPopMove, { passive: true });
  window.visualViewport?.addEventListener('resize', onBlankPopMove, { passive: true });
  el.querySelector('.blank-pop__opt')?.focus({ preventScroll: true });
}

function closeBlankPop(restoreFocus) {
  const { el, blank } = blankPop;
  clearTimeout(blankPop.closeTimer);
  if (!el || el.hidden) return;
  el.hidden = true;
  blank?.classList.remove('is-asking');
  blankPop.blank = null;
  window.removeEventListener('scroll', onBlankPopMove, { capture: true });
  window.removeEventListener('resize', onBlankPopMove);
  window.visualViewport?.removeEventListener('resize', onBlankPopMove);
  if (restoreFocus && blank?.isConnected) blank.focus({ preventScroll: true });
}

function onBlankChoices(e) {
  const blank = blankPop.pending;
  blankPop.pending = null;
  if (!blank || (blank.dataset.bid || '') !== e.bid) return;
  if (!Array.isArray(e.options) || e.options.length < 3) {
    setBlankRevealed(blank, true);
    return;
  }
  openBlankChoices(blank, e.options, !!e.math);
}

function onBlankVerdict(e) {
  const { el, blank } = blankPop;
  if (!el || !blank || (blank.dataset.bid || '') !== e.bid) return;
  const msg = el.querySelector('.blank-pop__msg');
  const opt = blankPop.lastOpt;
  if (e.state === 'ok') {
    opt?.classList.add('is-right');
    closeBlankPop(true);
    setBlankRevealed(blank, true, 'found');
    return;
  }
  msg.textContent = e.hint || '';
  if (opt) {
    opt.classList.add('is-wrong');
    opt.disabled = true;
  }
  if (e.state === 'retry') {
    placeBlankPop();
    el.querySelector('.blank-pop__opt:not(:disabled)')?.focus({ preventScroll: true });
    return;
  }
  // Second écart : la réponse s'affiche dans le trou, la liste reste un instant.
  el.classList.add('is-given');
  setBlankRevealed(blank, true, 'given');
  placeBlankPop();
  blankPop.closeTimer = setTimeout(() => closeBlankPop(false), 2400);
}

// Clic sur un trou masqué : liste de candidats (un trou sur cinq) ou révélation directe.
// Clic sur un trou révélé : il se remasque.
function onBlankActivate(blank) {
  const hidden = !blank.classList.contains('revealed');
  if (hidden && !revealAllBlanks && isChoiceBlank(blank)) {
    if (blankPop.blank === blank && !blankPop.el?.hidden) { closeBlankPop(true); return; }
    const { math, pool } = blankPool(blank);
    blankPop.pending = blank;
    send({ op: 'event', action: 'blank-choices', data: { bid: blank.dataset.bid || '', expected: blankExpected(blank), math: math ? '1' : '0', pool: JSON.stringify(pool) } });
    return;
  }
  closeBlankPop(false);
  setBlankRevealed(blank, hidden);
}

function syncBlanksInDom() {
  for (const b of document.querySelectorAll('#les .math-blank, #focus-dlg .math-blank')) {
    if (b.dataset.bid) applyBlankVisualState(b);
  }
}

function hydrateBlanks(root) {
  if (!root || typeof root.querySelectorAll !== 'function') return;
  const lesEl = root.id === 'les' ? root : root.querySelector?.('#les') || document.getElementById('les');
  const sh = lesEl?.dataset?.sheetHash || activeSheetHash || '';
  if (!sh) return;
  activeSheetHash = sh;

  // 1. Focus dialog blanks map to the exact same data-bid as their source block
  const focusContent = root.id === 'focus-dlg'
    ? root.querySelector('.focus-dlg__content[data-focus-blk-idx]')
    : root.matches?.('.focus-dlg__content[data-focus-blk-idx]')
      ? root
      : null;
  if (focusContent) {
    const fBlk = focusContent.dataset.focusBlkIdx || '0';
    let localIdx = 0;
    for (const b of focusContent.querySelectorAll('.math-blank')) {
      const bid = `b:${sh}:${fBlk}:${localIdx++}`;
      b.dataset.bid = bid;
      b.setAttribute('role', 'button');
      b.setAttribute('tabindex', '0');
      if (!b.hasAttribute('aria-label')) b.setAttribute('aria-label', 'Réponse à révéler');
      applyBlankVisualState(b);
    }
    return;
  }

  // 2. Lesson sheet blanks indexed deterministically by [data-blk-idx]
  if (!lesEl || (root !== lesEl && !root.contains?.(lesEl))) return;
  const counts = {};
  const seen = new Set();
  for (const blk of lesEl.querySelectorAll('[data-blk-idx]')) {
    const blkIdx = blk.dataset.blkIdx;
    if (!blkIdx) continue;
    // Feuille aux formules encore différées : ses trous en formule n'existent pas encore,
    // numéroter maintenant décalerait les identifiants. Elle sera traitée après rendu.
    if (blk.closest('[data-math-lazy]')) {
      for (const b of blk.querySelectorAll('.math-blank')) seen.add(b);
      continue;
    }
    let localIdx = 0;
    for (const b of blk.querySelectorAll('.math-blank')) {
      if (seen.has(b)) continue;
      seen.add(b);
      const bid = `b:${sh}:${blkIdx}:${localIdx++}`;
      b.dataset.bid = bid;
      b.setAttribute('role', 'button');
      b.setAttribute('tabindex', '0');
      if (!b.hasAttribute('aria-label')) b.setAttribute('aria-label', 'Réponse à révéler');
      applyBlankVisualState(b);
    }
    if (localIdx > 0) counts[blkIdx] = localIdx;
  }
  // Fallback for any blank outside [data-blk-idx] (e.g. section intro)
  let orphanIdx = 0;
  for (const b of lesEl.querySelectorAll('.math-blank')) {
    if (seen.has(b)) continue;
    seen.add(b);
    const bid = `b:${sh}:0:${orphanIdx++}`;
    b.dataset.bid = bid;
    b.setAttribute('role', 'button');
    b.setAttribute('tabindex', '0');
    if (!b.hasAttribute('aria-label')) b.setAttribute('aria-label', 'Réponse à révéler');
    applyBlankVisualState(b);
  }
  if (orphanIdx > 0) counts['0'] = orphanIdx;

  const sigKey = `${sh}:${JSON.stringify(counts)}`;
  if (lesEl.dataset.blanksSynced !== sigKey) {
    lesEl.dataset.blanksSynced = sigKey;
    send({ op: 'event', action: 'rev-sync-dom', data: { blankCounts: JSON.stringify(counts) } });
  }
}

/* Aperçu d'impression fidèle : la page garde sa vraie largeur A4 (mise en page
   identique à l'impression), elle est réduite à l'écran par une transformation,
   et les sauts de page estimés sont tracés avec le nombre de pages. */
/* ── Aperçu avant impression ──────────────────────────────────────────────────
   Les réglages, la page affichée et le format viennent du moteur Rust. Ici : la
   feuille est coupée en pages par des colonnes CSS (mêmes règles de coupure qu'à
   l'impression), on compte ces pages et on montre celle que le moteur demande. */
const PX_PER_MM = 96 / 25.4;

function showPrintPage(dlg, page, pages) {
  const sheet = dlg.querySelector('.st-pv-page');
  if (!sheet) return;
  const p = Math.min(Math.max(1, page), pages);
  sheet.dataset.page = String(p);
  sheet.style.setProperty('--pv-i', String(p - 1));
  const num = dlg.querySelector('[data-pv-pages]');
  if (num) num.textContent = `Page ${p} sur ${pages}`;
  const foot = sheet.querySelector('[data-pv-foot-num]');
  if (foot) foot.textContent = `${p} / ${pages}`;
  for (const btn of dlg.querySelectorAll('[data-action="print-nav"]')) {
    btn.disabled = btn.dataset.to === 'prev' ? p <= 1 : p >= pages;
  }
}

function countPrintPages(surface) {
  const doc = surface.querySelector('.print-document');
  if (!doc) return 1;
  const parts = doc.getClientRects().length;
  if (parts > 1) return parts;
  const gap = parseFloat(getComputedStyle(surface).columnGap) || 0;
  return Math.max(1, Math.round((surface.scrollWidth + gap) / (surface.clientWidth + gap)));
}

function layoutPrintPreview(dlg) {
  dlg._pvObs?.disconnect();
  const vp = dlg.querySelector('.st-pv-viewport');
  const holder = dlg.querySelector('.st-pv-holder');
  const sheet = holder?.querySelector('.st-pv-page');
  const surface = sheet?.querySelector('.print-surface');
  if (!surface) return;
  const w = (parseFloat(sheet.dataset.w) || 210) * PX_PER_MM;
  const h = (parseFloat(sheet.dataset.h) || 297) * PX_PER_MM;
  let frame = 0;
  const run = () => {
    frame = 0;
    if (!vp.clientWidth) return; // réglages seuls affichés (téléphone)
    const cs = getComputedStyle(vp);
    const fitW = (vp.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight)) / w;
    const fitH = (vp.clientHeight - parseFloat(cs.paddingTop) - parseFloat(cs.paddingBottom)) / h;
    const scale = vp.dataset.zoom === 'width' ? Math.min(1.5, fitW) : Math.min(1.25, fitW, fitH);
    sheet.style.transform = `scale(${scale.toFixed(4)})`;
    holder.style.width = `${Math.floor(w * scale)}px`;
    holder.style.height = `${Math.floor(h * scale)}px`;
    fitDisplayMath(surface);
    const pages = countPrintPages(surface);
    showPrintPage(dlg, Number(sheet.dataset.page) || 1, pages);
    if (dlg._pvPages !== pages) {
      dlg._pvPages = pages;
      send({ op: 'event', action: 'print-nav', data: { to: 'measure', pages } });
    }
  };
  const schedule = () => { if (!frame) frame = requestAnimationFrame(run); };
  dlg._pvRun = schedule;
  if (typeof ResizeObserver === 'function') {
    const obs = new ResizeObserver(schedule);
    obs.observe(vp);
    for (const el of surface.querySelectorAll('.print-head, .print-exercises')) obs.observe(el);
    dlg._pvObs = obs;
  }
  surface.addEventListener('load', schedule, true); // une figure qui arrive décale les pages
  schedule();
  document.fonts?.ready?.then(schedule);
}

/** Une figure en chargement différé, hors de l'écran, resterait vide sur la feuille. */
function loadPrintFigures(root) {
  for (const img of root.querySelectorAll('.print-surface img[loading="lazy"]')) img.loading = 'eager';
}

/** Reconstruit la fenêtre d'impression sans perdre le champ actif, le défilement
    ni les exercices déjà composés quand ils n'ont pas changé. */
function refreshPrintDialog(dlg, html) {
  const live = dlg.open;
  const act = live && dlg.contains(document.activeElement) ? document.activeElement : null;
  const same = act?.dataset?.action
    ? ['action', 'opt', 'val', 'preset', 'to']
        .filter((k) => act.dataset[k] !== undefined && !(k === 'val' && act.matches('input')))
        .map((k) => `[data-${k}="${CSS.escape(act.dataset[k])}"]`).join('')
    : '';
  const caret = act instanceof HTMLInputElement && act.type === 'text' ? [act.selectionStart, act.selectionEnd] : null;
  const scroll = live ? [dlg.querySelector('.st-pv-viewport')?.scrollTop || 0, dlg.querySelector('.st-pr-panel')?.scrollTop || 0] : [0, 0];
  const tab = dlg.querySelector('.st-pr-panel')?.dataset.tab;
  const done = live ? dlg.querySelector('.print-exercises[data-key]') : null;
  if (!live) dlg._pvPages = 0;

  dlg.innerHTML = html;

  const fresh = dlg.querySelector('.print-exercises[data-key]');
  if (done && fresh?.dataset.key === done.dataset.key) fresh.replaceWith(done);
  loadPrintFigures(dlg);
  hydrateMath(dlg);
  const panel = dlg.querySelector('.st-pr-panel');
  if (panel && panel.dataset.tab === tab) panel.scrollTop = scroll[1];
  dlg._figures?.then(() => dlg._pvRun?.()); // les figures dessinées décalent les pages
  if (same) {
    const next = dlg.querySelector(same);
    next?.focus({ preventScroll: true });
    if (caret && next instanceof HTMLInputElement) next.setSelectionRange(...caret);
  }
  // La feuille retrouve son échelle avant l'affichage : pas de saut d'une image à l'autre.
  dlg._pvScroll = scroll[0];
}

function fitDisplayMath(root) {
  if (!root || typeof root.querySelectorAll !== 'function') return;
  // Trois passes groupées (réinitialiser → mesurer → écrire) : alterner écriture et
  // lecture par formule forçait une mise en page complète à chaque nœud
  // (≈ 400 ms sur une fiche longue). Ici, une seule mise en page est calculée.
  // Zones hors écran (content-visibility: auto) : les mesurer forcerait la mise en
  // page de toute la fiche. Une vérification par zone (pas par formule) ; les zones
  // sautées sont ajustées quand elles deviennent visibles.
  const deferred = new Set();
  if (typeof Element.prototype.checkVisibility === 'function') {
    const zones = root.matches?.('.ls-zone') ? [root] : root.querySelectorAll('.ls-zone');
    for (const zone of zones) {
      if (zone.checkVisibility() && !zone.firstElementChild?.checkVisibility({ contentVisibilityAuto: true })) {
        deferred.add(zone);
      }
    }
  }
  const skipped = (el) => {
    if (!deferred.size) return false;
    const zone = el.closest('.ls-zone');
    return !!zone && deferred.has(zone);
  };
  const maths = [];
  for (const node of root.querySelectorAll('.math-display-node')) {
    if (skipped(node)) continue;
    const blk = node.querySelector('.katex-display');
    const katexEl = blk?.querySelector('.katex');
    if (!blk || !katexEl) continue;
    if (node.classList.contains('math-display-fitted')) {
      node.classList.remove('math-display-fitted');
      node.style.removeProperty('--fit-ratio');
    }
    if (node.classList.contains('is-math-overflow')) {
      node.classList.remove('is-math-overflow');
    }
    const printSurface = node.closest('.print-surface, #prof-studio-print-job');
    const isPrint = !!printSurface;
    const columns = Number.parseInt(printSurface?.getAttribute('data-columns') || '1', 10) || 1;
    maths.push({ node, blk, katexEl, isPrint, columns, ratio: 1, fitted: false, overflows: false });
  }
  // Tableaux \begin{array} : comme un \resizebox, un tableau plus large que sa
  // colonne est réduit proportionnellement (corps, marges et formules sont en em),
  // jamais sous 80 % ; au-delà, il défile horizontalement. Les filets restent à 1 px.
  // Les tableaux de variations et de signes (tkz-tab) suivent la même règle,
  // avec un plancher un peu plus bas (70 %) : ils sont plus larges par nature.
  const tables = [];
  for (const scroll of root.querySelectorAll('.art-table-scroll, .tkz-tab-scroll')) {
    if (skipped(scroll)) continue;
    const frame = scroll.querySelector('.art-table-frame, table.tkz-tab');
    if (!frame) continue;
    if (frame.style.fontSize) frame.style.removeProperty('font-size');
    tables.push({ scroll, frame, size: '', edge: null });
  }
  // Mesures (lecture seule — en pixels de mise en page non déformés par transform: scale).
  for (const m of maths) {
    const blkW = m.blk.clientWidth;
    const parentW = m.node.parentElement?.clientWidth || blkW;
    const avail = blkW > 0 && parentW > 0 ? Math.min(blkW, parentW) : (blkW || parentW);
    const needed = Math.max(m.katexEl.scrollWidth, m.katexEl.offsetWidth);
    const fit = computeFormulaFitRatio({
      availWidth: avail,
      naturalWidth: needed,
      isPrint: m.isPrint,
      columns: m.columns,
    });
    m.ratio = fit.ratio;
    m.fitted = fit.fitted;
    m.overflows = fit.overflows;
  }
  for (const t of tables) {
    const cs = getComputedStyle(t.scroll);
    const avail = t.scroll.clientWidth - parseFloat(cs.paddingLeft) - parseFloat(cs.paddingRight) - 4;
    const needed = t.frame.scrollWidth;
    let scale = 1;
    if (avail > 60 && needed > avail) {
      const floor = t.frame.classList.contains('tkz-tab') ? 0.7 : 0.8;
      scale = Math.max(floor, avail / needed);
      t.size = `${scale.toFixed(3)}em`;
    }
    // Débord restant déduit des mesures (pas de relecture après l'écriture).
    const rest = needed * scale - avail;
    const left = Math.abs(t.scroll.scrollLeft);
    t.edge = { end: rest > 6 && left < rest - 2, start: rest > 6 && left > 2 };
  }
  // Écritures.
  for (const m of maths) {
    if (m.fitted) {
      m.node.style.setProperty('--fit-ratio', m.ratio.toFixed(3));
      m.node.classList.add('math-display-fitted');
    }
    if (m.overflows) {
      m.node.classList.add('is-math-overflow');
      m.blk.setAttribute('tabindex', '0');
      m.blk.setAttribute('role', 'region');
      m.blk.setAttribute('aria-label', 'Formule mathématique');
    } else if (m.blk.getAttribute('role') === 'region') {
      m.blk.removeAttribute('tabindex');
      m.blk.removeAttribute('role');
      m.blk.removeAttribute('aria-label');
    }
  }
  for (const t of tables) if (t.size) t.frame.style.fontSize = t.size;
  for (const t of tables) applyEdge(t.scroll, t.edge);
  for (const zone of deferred) zone.dataset.fitPending = '1';
}

if (typeof window !== 'undefined' && !window.__mxBeforePrintBound) {
  window.__mxBeforePrintBound = true;
  let savedLessonDetails = [];
  window.addEventListener('beforeprint', () => {
    const app = document.getElementById('app');
    if (app && document.body.dataset.studioPrinting !== '1') {
      savedLessonDetails = [];
      for (const det of app.querySelectorAll('#les details')) {
        savedLessonDetails.push([det, det.open]);
        det.open = true;
      }
      fitDisplayMath(app);
    }
  });
  window.addEventListener('afterprint', () => {
    for (const [det, wasOpen] of savedLessonDetails) {
      if (det.isConnected) det.open = wasOpen;
    }
    savedLessonDetails = [];
  });
}

document.addEventListener('contentvisibilityautostatechange', (ev) => {
  const zone = ev.target;
  if (ev.skipped || !(zone instanceof Element) || zone.dataset.fitPending !== '1') return;
  delete zone.dataset.fitPending;
  fitDisplayMath(zone);
}, true);

function edgeState(scroll) {
  const rest = scroll.scrollWidth - scroll.clientWidth;
  const left = Math.abs(scroll.scrollLeft);
  return { end: rest > 2 && left < rest - 2, start: rest > 2 && left > 2 };
}
function applyEdge(scroll, st) {
  scroll.classList.toggle('is-more-end', st.end);
  scroll.classList.toggle('is-more-start', st.start);
}

// Fondu au bord du tableau qui défile encore : il indique la suite, puis s'efface.
function syncArtTableEdge(scroll) {
  applyEdge(scroll, edgeState(scroll));
}
document.addEventListener('scroll', (ev) => {
  const t = ev.target;
  if (t instanceof Element && (t.classList.contains('art-table-scroll') || t.classList.contains('tkz-tab-scroll'))) syncArtTableEdge(t);
}, { capture: true, passive: true });

function playSound(name) {
  if (muted) return;
  try {
    const Ctx = window.AudioContext || window.webkitAudioContext;
    if (!Ctx) return;
    if (!audioCtx) audioCtx = new Ctx();
    if (audioCtx.state === 'suspended') audioCtx.resume();
    const ctx = audioCtx;
    const now = ctx.currentTime;

    // Filtre passe-bas velouté pour éliminer toute dureté numérique.
    const master = ctx.createBiquadFilter();
    master.type = 'lowpass';
    master.frequency.setValueAtTime(name === 'ko' ? 1150 : 3800, now);
    master.Q.setValueAtTime(0.65, now);
    master.connect(ctx.destination);

    const tone = (freq, start, dur, peak, type = 'sine', slideTo = null) => {
      const osc = ctx.createOscillator();
      const gain = ctx.createGain();
      osc.type = type;
      osc.frequency.setValueAtTime(freq, start);
      if (slideTo) osc.frequency.exponentialRampToValueAtTime(slideTo, start + dur * 0.78);
      gain.gain.setValueAtTime(0.0001, start);
      gain.gain.linearRampToValueAtTime(peak, start + Math.min(0.012, dur * 0.25));
      gain.gain.exponentialRampToValueAtTime(0.0001, start + dur);
      osc.connect(gain);
      gain.connect(master);
      osc.start(start);
      osc.stop(start + dur + 0.015);
    };

    if (name === 'ok') {
      // Carillon cristallin ascendant (Mi5 → Si5 + harmonique douce)
      tone(659.25, now, 0.24, 0.068, 'sine');
      tone(1318.5, now, 0.16, 0.018, 'sine');
      tone(987.77, now + 0.068, 0.34, 0.072, 'sine');
      tone(1975.5, now + 0.068, 0.22, 0.016, 'sine');
    } else if (name === 'ko') {
      // Double note feutrée de marimba (Ré4 → La3), douce et non agressive
      tone(293.66, now, 0.17, 0.065, 'triangle');
      tone(220.0, now + 0.088, 0.27, 0.07, 'sine', 207.65);
    } else if (name === 'timeout') {
      // Sablier doux à deux temps (Sol4 → Mi4)
      tone(392.0, now, 0.18, 0.055, 'sine');
      tone(329.63, now + 0.11, 0.3, 0.058, 'triangle');
    } else if (name === 'tick') {
      // Tic horloger ultra-discret pour les 5 dernières secondes
      tone(1160, now, 0.032, 0.022, 'sine', 780);
    } else if (name === 'hint') {
      // Scintillement curieux léger (La4 → Mi5)
      tone(440.0, now, 0.16, 0.04, 'sine');
      tone(659.25, now + 0.055, 0.24, 0.042, 'sine');
    } else if (name === 'finish-hi') {
      // Arpège lumineux de réussite (Do5 · Mi5 · Sol5 · Si5 · Ré6)
      [523.25, 659.25, 783.99, 987.77, 1174.66].forEach((f, i) => {
        tone(f, now + i * 0.072, i === 4 ? 0.56 : 0.28, i === 4 ? 0.068 : 0.052, 'sine');
      });
    } else if (name === 'finish-mid') {
      // Cadence encourageante (Do5 · Mi5 · Sol5)
      [523.25, 659.25, 783.99].forEach((f, i) => {
        tone(f, now + i * 0.085, i === 2 ? 0.44 : 0.26, 0.056, 'sine');
      });
    } else if (name === 'finish-low') {
      // Résolution apaisante (La4 · Do5 · Mi5)
      [440.0, 523.25, 659.25].forEach((f, i) => {
        tone(f, now + i * 0.095, i === 2 ? 0.42 : 0.24, 0.048, 'triangle');
      });
    } else if (name === 'step') {
      // Passage fluide entre questions
      tone(460, now, 0.055, 0.032, 'sine', 540);
    } else if (name === 'pick') {
      // Clic tactile organique sur une carte de choix
      tone(590, now, 0.048, 0.042, 'sine', 430);
    } else {
      // Tap discret par défaut
      tone(620, now, 0.048, 0.034, 'sine', 480);
    }
  } catch {}
}

function showToast(message, tone = 'ok') {
  let host = document.getElementById('mp-toasts');
  if (!host) {
    host = document.createElement('div');
    host.id = 'mp-toasts';
    host.className = 'toast-stack';
    host.setAttribute('role', 'status');
    host.setAttribute('aria-live', 'polite');
    host.setAttribute('popover', 'manual');
    document.body.appendChild(host);
  }
  const el = document.createElement('div');
  el.className = `toast is-${tone}`;
  el.textContent = message;
  host.appendChild(el);
  // Réaffiché à chaque toast : reste au-dessus du dernier <dialog> ouvert.
  if (host.hidePopover && host.matches(':popover-open')) host.hidePopover();
  host.showPopover?.();
  setTimeout(() => {
    el.classList.add('is-out');
    setTimeout(() => {
      el.remove();
      if (!host.childElementCount && host.matches(':popover-open')) host.hidePopover();
    }, 260);
  }, 2800);
}

// Quiz : une nouvelle question entre en cascade ; la validation révèle le verdict
// (tracé lumineux autour de la bonne réponse, secousse calme du choix faux) une
// seule fois, jamais aux simples re-rendus (choix d'une option, indice).
// Odomètre vertical soyeux (.mx-timer__val) : ne fait glisser que les chiffres qui changent.
function renderTimerDigitRoll(el, rawText, animate) {
  if (!el) return;
  const text = String(rawText || '').replace(/<[^>]*>/g, '').trim();
  if (!/^\d+(?::\d{2})+$/.test(text)) {
    el.classList.remove('is-odometer');
    el.textContent = text;
    return;
  }
  const reduced = !!window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
  const shouldAnim = animate && !reduced;
  const prev = el.dataset.mxClock || '';
  if (!el.classList.contains('is-odometer') || prev.length !== text.length) {
    el.classList.add('is-odometer');
    el.innerHTML = Array.from(text)
      .map((ch) =>
        ch === ':'
          ? '<span class="mx-colon" aria-hidden="true">:</span>'
          : `<span class="mx-digit-slot"><span class="mx-digit-val">${ch}</span></span>`,
      )
      .join('');
    el.dataset.mxClock = text;
    return;
  }
  if (prev === text) return;
  const slots = el.querySelectorAll('.mx-digit-slot');
  let si = 0;
  for (let i = 0; i < text.length; i++) {
    const ch = text[i];
    if (ch === ':') continue;
    const slot = slots[si++];
    if (!slot) continue;
    if (prev[i] === ch) continue;
    if (!shouldAnim) {
      slot.innerHTML = `<span class="mx-digit-val">${ch}</span>`;
      continue;
    }
    const cur = slot.querySelector('.mx-digit-val:not(.is-out)');
    const next = document.createElement('span');
    next.className = 'mx-digit-val is-in';
    next.textContent = ch;
    slot.appendChild(next);
    if (cur) {
      cur.classList.add('is-out');
      setTimeout(() => { if (cur.parentNode === slot) cur.remove(); }, 360);
    }
    setTimeout(() => next.classList.remove('is-in'), 360);
  }
  el.dataset.mxClock = text;
}

function parseClockSeconds(text) {
  const clean = String(text || '').replace(/<[^>]*>/g, '').trim();
  const parts = clean.split(':').map((n) => Number(n));
  if (!parts.length || parts.some((n) => !Number.isFinite(n) || n < 0)) return null;
  if (parts.length === 2) return parts[0] * 60 + parts[1];
  if (parts.length === 3) return parts[0] * 3600 + parts[1] * 60 + parts[2];
  return null;
}

function buildPillContourPath(w, h, strokeW = 2.8) {
  const half = strokeW / 2;
  const r = Math.max(4, h / 2 - half);
  const xR = Math.max(w / 2, w - half - r);
  const xL = Math.min(w / 2, half + r);
  const yB = h - half;
  const xM = w / 2;
  return `M${xM.toFixed(2)} ${half.toFixed(2)}H${xR.toFixed(2)}A${r.toFixed(2)} ${r.toFixed(2)} 0 0 1 ${xR.toFixed(2)} ${yB.toFixed(2)}H${xL.toFixed(2)}A${r.toFixed(2)} ${r.toFixed(2)} 0 0 1 ${xL.toFixed(2)} ${half.toFixed(2)}H${xM.toFixed(2)}`;
}

function ensureTimerRing(timerEl) {
  if (!timerEl) return null;
  let svg = timerEl.querySelector(':scope > .mx-timer__frame');
  const inQuiz = Boolean(timerEl.closest('#quiz'));
  const strokeW = inQuiz ? 2.85 : 2.65;
  const rect = timerEl.getBoundingClientRect();
  const w = Math.max(60, Math.round(rect.width || (inQuiz ? 72 : 78)));
  const h = Math.max(25, Math.round(rect.height || (inQuiz ? 29 : 31)));
  const sizeKey = `${w}x${h}x${strokeW}`;
  if (!svg) {
    svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
    svg.classList.add('mx-timer__frame');
    svg.setAttribute('focusable', 'false');
    svg.setAttribute('aria-hidden', 'true');
    const track = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    track.classList.add('mx-timer__track');
    track.setAttribute('pathLength', '100');
    const bar = document.createElementNS('http://www.w3.org/2000/svg', 'path');
    bar.classList.add('mx-timer__bar');
    bar.setAttribute('pathLength', '100');
    svg.appendChild(track);
    svg.appendChild(bar);
    timerEl.insertBefore(svg, timerEl.firstChild);
  }
  if (svg.dataset.sz !== sizeKey) {
    svg.dataset.sz = sizeKey;
    svg.setAttribute('viewBox', `0 0 ${w} ${h}`);
    const d = buildPillContourPath(w, h, strokeW);
    svg.querySelector('.mx-timer__track')?.setAttribute('d', d);
    svg.querySelector('.mx-timer__bar')?.setAttribute('d', d);
  }
  return svg;
}

function updateTimerRing(timerEl, rawText) {
  if (!timerEl) return;
  ensureTimerRing(timerEl);
  const sec = parseClockSeconds(rawText);
  if (sec === null) return;
  if (timerEl.id === 'quiz-timer') {
    const qKey = document.getElementById('quiz')?.dataset.q ?? 'q';
    if (timerEl.dataset.tmQ !== qKey) {
      timerEl.dataset.tmQ = qKey;
      timerEl.dataset.tmMax = String(Math.max(sec, 1));
    }
    const maxSec = Math.max(Number(timerEl.dataset.tmMax) || sec || 1, sec, 1);
    timerEl.dataset.tmMax = String(maxSec);
    const p = timerEl.classList.contains('is-out') || sec <= 0 ? 0 : Math.min(1, Math.max(0, sec / maxSec));
    timerEl.style.setProperty('--tm-p', p.toFixed(4));
    timerEl.classList.toggle('is-urgent', sec > 0 && sec <= 10);
  } else {
    // Chronomètre écoulé : révolution douce du contour toutes les 60 s
    const rem = 60 - (sec % 60);
    const p = timerEl.classList.contains('is-done') ? 1 : Math.min(1, Math.max(0, (sec === 0 ? 60 : rem) / 60));
    timerEl.style.setProperty('--tm-p', p.toFixed(4));
  }
}

let quizSeen = { q: null, state: '' };
function syncQuizMotion() {
  for (const tm of document.querySelectorAll('.mx-timer')) {
    const tv = tm.querySelector('.mx-timer__val');
    if (tv && !tv.classList.contains('is-odometer')) {
      renderTimerDigitRoll(tv, tv.textContent, false);
    }
    updateTimerRing(tm, tv?.dataset.mxClock || tv?.textContent || '');
  }
  const quiz = document.getElementById('quiz');
  if (!quiz) { quizSeen = { q: null, state: '' }; return; }
  const q = quiz.dataset.q ?? 'end';
  const state = quiz.dataset.state || '';
  const prev = quizSeen;
  quizSeen = { q, state };
  const cls = prev.q !== q ? 'is-entering' : prev.state === 'open' && state === 'answered' ? 'is-revealing' : '';
  if (!cls) return;
  if (cls === 'is-entering') {
    const prevN = Number(prev.q);
    const curN = Number(q);
    quiz.classList.toggle('is-back', prev.q !== null && Number.isFinite(prevN) && Number.isFinite(curN) && curN < prevN);
  }
  quiz.classList.add(cls);
  setTimeout(() => quiz.classList.remove(cls), 1500);
}

function syncLessonScrollUI() {
  const y = window.scrollY || 0;
  const exoTop = document.querySelector('#exo .top');
  if (exoTop) exoTop.classList.toggle('is-scrolled', y > 24);
  const quizTop = document.querySelector('#quiz .qz-bar');
  if (quizTop) quizTop.classList.toggle('is-scrolled', y > 24);
  // Pied du quiz : voile de fond seulement quand il recouvre le contenu.
  const quizFoot = document.querySelector('#quiz .qz-foot');
  const quizStage = quizFoot && document.querySelector('#quiz .qz-stage');
  if (quizStage) quizFoot.classList.toggle('is-stuck', quizStage.getBoundingClientRect().bottom > quizFoot.getBoundingClientRect().top + 1);
  const les = document.getElementById('les');
  if (!les) return;
  const top = les.querySelector('.top');
  if (top) top.classList.toggle('is-scrolled', y > 96);
  const fab = document.getElementById('les-top-fab');
  if (fab) fab.classList.toggle('is-visible', y > 420);
  const tocBtns = document.querySelectorAll('#toc button[data-target]');
  if (tocBtns.length) {
    let activeTarget = tocBtns[0].dataset.target || '';
    for (const btn of tocBtns) {
      const sec = btn.dataset.target ? document.querySelector(btn.dataset.target) : null;
      if (sec && sec.getBoundingClientRect().top <= 148) {
        activeTarget = btn.dataset.target;
      }
    }
    for (const btn of tocBtns) {
      btn.classList.toggle('is-active', btn.dataset.target === activeTarget);
    }
  }
}

function bindDialogLightDismiss(dlg, closeValue) {
  if (!dlg) return;
  if (!dlg.hasAttribute('closedby')) dlg.setAttribute('closedby', 'any');
  if ('closedBy' in HTMLDialogElement.prototype) return;
  if (dlg.dataset.mxDismissBound === '1') return;
  dlg.dataset.mxDismissBound = '1';
  let startedOutside = false;
  const isOutside = (ev) => {
    const r = dlg.getBoundingClientRect();
    return ev.clientX < r.left || ev.clientX > r.right || ev.clientY < r.top || ev.clientY > r.bottom;
  };
  dlg.addEventListener('pointerdown', (ev) => {
    startedOutside = ev.target === dlg && isOutside(ev);
  });
  dlg.addEventListener('pointerup', (ev) => {
    if (startedOutside && isOutside(ev)) {
      if (closeValue !== undefined) dlg.close(closeValue);
      else dlg.close();
    }
    startedOutside = false;
  });
}

function ensureModal() {
  let dlg = document.getElementById('mp-modal');
  if (!dlg) {
    dlg = document.createElement('dialog');
    dlg.id = 'mp-modal';
    dlg.className = 'modal';
    dlg.setAttribute('aria-labelledby', 'mp-modal-t');
    dlg.innerHTML =
      '<header class="modal__header"><div><h2 class="modal__title" id="mp-modal-t"></h2><p class="body-muted" id="mp-modal-s" style="margin:2px 0 0;font-size:12.5px"></p></div>' +
      '<button type="button" class="ib close-x" data-action="modal-close" aria-label="Fermer"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M18 6L6 18M6 6l12 12"/></svg></button></header>' +
      '<div class="modal__body" id="mp-modal-b"></div>' +
      '<footer class="modal__footer" id="mp-modal-f"></footer>';
    bindDialogLightDismiss(dlg);
    dlg.addEventListener('close', () => {
      send({ op: 'event', action: 'modal-closed', data: {} });
    });
    document.body.appendChild(dlg);
  }
  return dlg;
}

function ensureLightbox() {
  let dlg = document.getElementById('media-lb');
  if (!dlg) {
    dlg = document.createElement('dialog');
    dlg.id = 'media-lb';
    dlg.className = 'media-lightbox';
    dlg.setAttribute('aria-label', 'Aperçu média');
    bindDialogLightDismiss(dlg);
    document.body.appendChild(dlg);
  }
  return dlg;
}

/**
 * Saisie en cours (recherche, filtre…) : un re-rendu complet remplace le champ ; sans
 * précaution, le focus et le curseur sont perdus après la première lettre.
 */
// ── Studio : éditeur et aperçu liés ─────────────────────────────────────────
// Chaque section et chaque bloc porte la même clé `data-sync` dans les deux panneaux
// (s-<section>, b-<section>-<bloc>, q-<question>). Le panneau réellement manipulé
// entraîne l'autre : chaque écriture programmée pose un verrou bref par panneau
// (locks) afin que l'événement scroll asynchrone ne rebondisse jamais en boucle.
const studioSync = { src: null, raf: 0, outlineKey: '', xpSec: null, locks: new WeakMap() };

function studioLockPane(pane, ms = 140) {
  if (!pane) return;
  const until = performance.now() + ms;
  const cur = studioSync.locks.get(pane) || 0;
  if (until > cur) studioSync.locks.set(pane, until);
}

function studioIsPaneLocked(pane) {
  return !!pane && performance.now() < (studioSync.locks.get(pane) || 0);
}

function studioPanes() {
  const shell = document.getElementById('studio-shell');
  if (!shell) return null;
  const edit = shell.querySelector('.st-pane--edit');
  const prev = shell.querySelector('.st-pane--preview');
  return { shell, edit, prev };
}

/** Hauteur de l'en-tête collant d'un panneau (barre d'outils, titre « Aperçu »). */
function studioPaneHead(pane) {
  const hd = pane.querySelector(':scope > .st-cmdbar, :scope > .st-pane__hd, :scope > .st-ed-body > .st-cmdbar');
  return hd ? hd.offsetHeight : 0;
}

function studioAnchors(pane) {
  const top = pane.getBoundingClientRect().top - pane.scrollTop;
  const out = [];
  for (const el of pane.querySelectorAll('[data-sync]')) {
    if (!el.offsetParent && el.getClientRects().length === 0) continue;
    out.push({ key: el.dataset.sync, y: el.getBoundingClientRect().top - top, el });
  }
  return out;
}

function studioExpressSectionOfKey(key) {
  const m = /^(?:[sb]-(\d+)|(acc))/.exec(String(key || ''));
  if (!m) return null;
  return m[2] ? -1 : Number(m[1]);
}

function studioReadExpressSection(pane) {
  const xp = pane?.querySelector('#xp');
  if (!xp) return null;
  const chaps = [...xp.querySelectorAll('.chap')];
  const cur = chaps.find((c) => c.classList.contains('vue'));
  if (!cur) return null;
  if (!cur.dataset.k) return -1;
  const secs = chaps.filter((c) => c.dataset.k);
  const idx = secs.indexOf(cur);
  return idx >= 0 ? idx : -1;
}

function studioSyncFrom(src, dst) {
  if (!src || !dst) return;
  const srcMax = src.scrollHeight - src.clientHeight;
  if (srcMax <= 2) return;
  const a = studioAnchors(src);
  const line = src.scrollTop + studioPaneHead(src) + 8;

  // Aperçu « Révision express » (#xp) : affiche d'abord la section survolée dans l'éditeur.
  if (dst.querySelector('#xp') && a.length) {
    let activeKey = a[0].key;
    for (let k = 0; k < a.length; k++) {
      if (a[k].y <= line) activeKey = a[k].key;
      else break;
    }
    const sec = studioExpressSectionOfKey(activeKey);
    if (sec !== null) {
      studioSync.xpSec = sec;
      showExpressSection(sec);
    }
  }

  const dstMax = dst.scrollHeight - dst.clientHeight;
  if (dstMax <= 0) return;
  let target;
  if (src.scrollTop <= 2) target = 0;
  else if (src.scrollTop >= srcMax - 2) target = dstMax;
  else {
    const b = new Map(studioAnchors(dst).map((x) => [x.key, x.y]));
    let i = -1;
    for (let k = 0; k < a.length; k++) {
      if (a[k].y <= line) i = k;
      else break;
    }
    // Premier repère présent dans les deux panneaux, au-dessus puis au-dessous de la ligne.
    let lo = i;
    while (lo >= 0 && !b.has(a[lo].key)) lo--;
    let hi = i + 1;
    while (hi < a.length && !b.has(a[hi].key)) hi++;
    const sY0 = lo >= 0 ? a[lo].y : 0;
    const dY0 = lo >= 0 ? b.get(a[lo].key) : 0;
    const sY1 = hi < a.length ? a[hi].y : src.scrollHeight;
    const dY1 = hi < a.length ? b.get(a[hi].key) : dst.scrollHeight;
    const t = sY1 > sY0 ? Math.min(1, Math.max(0, (line - sY0) / (sY1 - sY0))) : 0;
    target = dY0 + t * (dY1 - dY0) - studioPaneHead(dst) - 8;
  }
  target = Math.max(0, Math.min(dstMax, Math.round(target)));
  if (Math.abs(dst.scrollTop - target) > 1) {
    studioLockPane(dst, 140);
    dst.scrollTop = target;
  }
}

/** Section du plan correspondant au haut visible de l'éditeur. */
function studioSyncOutline(edit) {
  const shell = document.getElementById('studio-shell');
  const list = shell?.querySelector('.st-outline__list');
  if (!list || !edit) return;
  const items = [...list.querySelectorAll('.st-outline__item')];
  if (!items.length) return;
  const line = edit.scrollTop + studioPaneHead(edit) + 24;
  let si = '';
  for (const x of studioAnchors(edit)) {
    if (x.y > line) break;
    const m = /^[sb]-(\d+)/.exec(x.key);
    if (m) si = m[1];
  }
  if (!si) si = items[0].dataset.si || '';
  if (!si || si === studioSync.outlineKey) return;
  studioSync.outlineKey = si;
  for (const it of items) {
    const on = it.dataset.si === si;
    it.classList.toggle('is-active', on);
    if (on) {
      it.setAttribute('aria-current', 'true');
      // Garde l'entrée visible dans la liste du plan, sans faire défiler autre chose.
      const lr = list.getBoundingClientRect();
      const ir = it.getBoundingClientRect();
      const r = ir.top - lr.top + list.scrollTop;
      if (r < list.scrollTop) list.scrollTop = Math.max(0, r - 4);
      else if (r + it.offsetHeight > list.scrollTop + list.clientHeight) {
        list.scrollTop = r + it.offsetHeight - list.clientHeight + 4;
      }
    } else {
      it.removeAttribute('aria-current');
    }
  }
}

/** Fait défiler un panneau (ou la fenêtre sur petit écran) jusqu'à un élément. */
function studioScrollPaneTo(pane, el, { smooth = true, align = 'start' } = {}) {
  if (!pane || !el) return;
  const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
  const paneScrolls = pane.scrollHeight > pane.clientHeight + 2;
  if (!paneScrolls) {
    el.scrollIntoView({ behavior: smooth && !reduced ? 'smooth' : 'auto', block: align === 'center' ? 'center' : 'start' });
    return;
  }
  const top = el.getBoundingClientRect().top - pane.getBoundingClientRect().top + pane.scrollTop;
  const head = studioPaneHead(pane);
  const y = align === 'center'
    ? top - head - Math.max(0, (pane.clientHeight - head - el.offsetHeight) / 2)
    : top - head - 10;
  // Au-delà de deux hauteurs de panneau, un défilement doux traîne et se dispute avec la synchro.
  const far = Math.abs(y - pane.scrollTop) > pane.clientHeight * 2;
  const useSmooth = smooth && !reduced && !far;
  studioLockPane(pane, useSmooth ? 460 : 140);
  pane.scrollTo({ top: Math.max(0, y), behavior: useSmooth ? 'smooth' : 'auto' });
}

function studioFindAnchor(pane, key) {
  if (!pane || !key) return null;
  // Aperçu « Révision express » : une section à la fois, on affiche d'abord la bonne.
  if (pane.querySelector('#xp')) {
    const sec = studioExpressSectionOfKey(key);
    if (sec !== null) {
      studioSync.xpSec = sec;
      showExpressSection(sec);
    }
  }
  let el = pane.querySelector(`[data-sync="${CSS.escape(key)}"]`);
  // L'introduction n'a pas de titre dans l'aperçu : on vise son premier bloc.
  if (!el && key.startsWith('s-')) el = pane.querySelector(`[data-sync^="b-${CSS.escape(key.slice(2))}-"]`);
  return el;
}

/** Aperçu : montre le bloc édité (sans bouger s'il est déjà entièrement visible). */
function studioRevealInPreview(key, { smooth = true, flash = true } = {}) {
  const p = studioPanes();
  const el = studioFindAnchor(p?.prev, key);
  if (!el) return;
  const pr = p.prev.getBoundingClientRect();
  const er = el.getBoundingClientRect();
  const head = studioPaneHead(p.prev);
  const visible = er.top >= pr.top + head && er.bottom <= pr.bottom;
  if (!visible) studioScrollPaneTo(p.prev, el, { smooth, align: er.height < pr.height * 0.7 ? 'center' : 'start' });
  if (flash) {
    for (const old of p.prev.querySelectorAll('.is-sync-focus')) old.classList.remove('is-sync-focus');
    el.classList.add('is-sync-focus');
  }
}

function studioOnScroll(ev) {
  const pane = ev.target;
  if (!(pane instanceof Element) || !pane.classList.contains('st-pane')) return;
  const p = studioPanes();
  if (!p || !p.edit) return;
  if (studioIsPaneLocked(pane)) return;
  studioSync.src = pane;
  if (pane === p.edit) {
    cancelAnimationFrame(studioSync.raf);
    studioSync.raf = requestAnimationFrame(() => {
      studioSyncOutline(p.edit);
      if (p.prev) studioSyncFrom(p.edit, p.prev);
    });
  } else if (pane === p.prev) {
    cancelAnimationFrame(studioSync.raf);
    studioSync.raf = requestAnimationFrame(() => {
      studioSyncFrom(p.prev, p.edit);
      studioSyncOutline(p.edit);
    });
  }
}

/** Repli de `field-sizing: content` (Safari, anciens navigateurs) pour les champs du Studio. */
const STUDIO_FIELD_SIZING = typeof CSS !== 'undefined' && CSS.supports?.('field-sizing', 'content');
function studioAutosize(root) {
  if (STUDIO_FIELD_SIZING || !IS_ADMIN || !root?.querySelectorAll) return;
  for (const ta of root.querySelectorAll('.st-pane--edit textarea.st-json-ta')) {
    ta.style.height = 'auto';
    ta.style.height = `${ta.scrollHeight + 2}px`;
  }
}

function setupStudioSync() {
  if (!IS_ADMIN) return;
  document.addEventListener('scroll', studioOnScroll, { capture: true, passive: true });
  // Le panneau sous le doigt ou la souris mène ; l'autre suit.
  const lead = (ev) => {
    const pane = ev.target instanceof Element ? ev.target.closest('#studio-shell .st-pane') : null;
    if (pane) studioSync.src = pane;
  };
  for (const type of ['pointerover', 'pointerdown', 'wheel', 'touchstart']) {
    document.addEventListener(type, lead, { capture: true, passive: true });
  }
  if (!STUDIO_FIELD_SIZING) {
    document.addEventListener('input', (ev) => {
      const ta = ev.target;
      if (ta instanceof HTMLTextAreaElement && ta.matches('.st-pane--edit textarea.st-json-ta')) {
        const pane = ta.closest('.st-pane');
        const keep = pane?.scrollTop;
        ta.style.height = 'auto';
        ta.style.height = `${ta.scrollHeight + 2}px`;
        if (pane && keep !== undefined) pane.scrollTop = keep;
      }
    }, { capture: true, passive: true });
  }
  document.addEventListener('focusin', (ev) => {
    const t = ev.target instanceof Element ? ev.target : null;
    const host = t?.closest('#studio-shell .st-pane--edit [data-sync]');
    if (!host) return;
    studioSync.src = host.closest('.st-pane');
    // Le bloc le plus précis (bloc plutôt que section) qui contient le champ.
    studioRevealInPreview(host.dataset.sync);
  });
}

// Zones à défilement propre (panneaux du Studio, listes) : une reconstruction sur place
// de la page les recrée à 0. Chacune porte `data-scroll-key` ; on rend sa position à
// l'élément de même clé (la clé inclut le fichier ouvert : changer de fichier repart du haut).
function captureScrollKeys(root) {
  const out = new Map();
  for (const el of root.querySelectorAll('[data-scroll-key]')) {
    if (el.scrollTop > 0 || el.scrollLeft > 0) out.set(el.dataset.scrollKey, [el.scrollTop, el.scrollLeft]);
  }
  return out.size ? out : null;
}

function restoreScrollKeys(root, saved) {
  for (const el of root.querySelectorAll('[data-scroll-key]')) {
    const pos = saved.get(el.dataset.scrollKey);
    if (pos) {
      if (el.classList.contains('st-pane')) studioLockPane(el, 160);
      el.scrollTop = pos[0];
      el.scrollLeft = pos[1];
    }
  }
}

function captureTyping(root) {
  const el = document.activeElement;
  if (!(el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement) || !root.contains(el)) return null;
  if (el instanceof HTMLInputElement && !/^(text|search|email|tel|url|number|password)$/.test(el.type)) return null;
  let sel = null;
  if (el.id) sel = `#${CSS.escape(el.id)}`;
  else if (el.dataset.action) sel = `${el.tagName.toLowerCase()}[data-action="${CSS.escape(el.dataset.action)}"]`;
  else if (el.name) sel = `${el.tagName.toLowerCase()}[name="${CSS.escape(el.name)}"]`;
  if (!sel) return null;
  let start = null;
  let end = null;
  try { start = el.selectionStart; end = el.selectionEnd; } catch {}
  return { sel, value: el.value, start, end, scroll: el.scrollTop };
}

function restoreTyping(root, t) {
  const el = root.querySelector(t.sel);
  if (!(el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement)) return;
  // La frappe a pu continuer pendant le rendu : la valeur locale fait foi.
  if (el.value !== t.value) el.value = t.value;
  el.focus({ preventScroll: true });
  try {
    if (t.start != null) el.setSelectionRange(t.start, t.end ?? t.start);
  } catch {}
  el.scrollTop = t.scroll || 0;
}

function runEffects(effects) {
  const heldForNav = deferShellIntoNav(effects);
  for (const e of effects) {
    if (heldForNav?.has(e)) continue;
    switch (e.type) {
      case 'init-icons': {
        for (const el of document.querySelectorAll('[data-sb-icon]')) {
          const name = el.dataset.sbIcon;
          if (e.icons && e.icons[name]) el.innerHTML = e.icons[name];
        }
        break;
      }
      case 'sync-shell': {
        if (typeof e.page === 'string') pageKey = e.page;
        const root = document.documentElement;
        const nextTheme = e.theme || '';
        const nextPalette = e.palette === 'quizlet' ? '' : e.palette || 'manuscrit';
        const nextHasSb = !IS_ADMIN && typeof e.hasSb === 'boolean' ? (e.hasSb ? '1' : '0') : null;
        const hasSbChanged = nextHasSb !== null && (document.body.dataset.hasSb || '') !== nextHasSb;
        const themeOnlyChanged = (root.dataset.theme || '') !== nextTheme;
        const themeChanged =
          themeOnlyChanged ||
          (root.dataset.palette || '') !== nextPalette ||
          hasSbChanged;
        const applyRootThemeAttrs = () => {
          if (e.view) {
            document.body.dataset.v = e.view;
            root.dataset.vue = e.view;
          }
          if (nextHasSb !== null) {
            document.body.dataset.hasSb = nextHasSb;
            const sbEl = document.getElementById('sidebar');
            if (sbEl) sbEl.hidden = nextHasSb === '0';
            const mobBtn = document.getElementById('sb-mob-open');
            if (mobBtn) mobBtn.hidden = nextHasSb === '0';
            if (nextHasSb === '0') {
              closeSbDrawerFn(true);
              hideSbTipFn();
            }
          }
          if (e.title) document.title = e.title;
          if (nextTheme) root.dataset.theme = nextTheme;
          else delete root.dataset.theme;
          if (nextPalette) root.dataset.palette = nextPalette;
          else delete root.dataset.palette;
          const activePal = nextPalette || 'quizlet';
          for (const btn of document.querySelectorAll('#pal-grid [data-pal]')) {
            btn.setAttribute('aria-pressed', String(btn.dataset.pal === activePal));
          }
          if (typeof e.isDark === 'boolean') {
            for (const btn of document.querySelectorAll('[data-theme-toggle]')) {
              btn.dataset.dark = String(e.isDark);
              btn.setAttribute('aria-pressed', String(e.isDark));
            }
          }
          requestAnimationFrame(syncSystemBarTheme);
        };
        const origin = window.__mxThemeOrigin || null;
        window.__mxThemeOrigin = null;
        const reducedMotion = window.matchMedia && window.matchMedia('(prefers-reduced-motion: reduce)').matches;
        if (themeOnlyChanged && origin && typeof document.startViewTransition === 'function' && !reducedMotion) {
          if (window.__mxActiveThemeVt && typeof window.__mxActiveThemeVt.skipTransition === 'function') {
            try { window.__mxActiveThemeVt.skipTransition(); } catch {}
          }
          const x = origin.x;
          const y = origin.y;
          const maxR = Math.ceil(
            Math.hypot(Math.max(x, window.innerWidth - x), Math.max(y, window.innerHeight - y)),
          );
          root.classList.add('is-theme-vt', 'is-theme-vt-snap');
          try {
            const vt = document.startViewTransition(() => {
              applyRootThemeAttrs();
            });
            window.__mxActiveThemeVt = vt;
            vt.ready
              .then(() => {
                if (window.__mxActiveThemeVt !== vt) return;
                root.classList.remove('is-theme-vt-snap');
                root.animate(
                  {
                    clipPath: [
                      `circle(0px at ${x}px ${y}px)`,
                      `circle(${maxR}px at ${x}px ${y}px)`,
                    ],
                  },
                  {
                    duration: 360,
                    easing: 'cubic-bezier(0.22, 1, 0.36, 1)',
                    pseudoElement: '::view-transition-new(root)',
                  },
                );
              })
              .catch(() => {});
            vt.finished
              .catch(() => {})
              .finally(() => {
                if (window.__mxActiveThemeVt === vt) {
                  window.__mxActiveThemeVt = null;
                  root.classList.remove('is-theme-vt', 'is-theme-vt-snap');
                }
              });
          } catch {
            window.__mxActiveThemeVt = null;
            root.classList.remove('is-theme-vt', 'is-theme-vt-snap');
            applyRootThemeAttrs();
          }
        } else {
          if (themeChanged) {
            root.classList.add('is-theme-switching');
            void root.offsetHeight;
          }
          applyRootThemeAttrs();
          if (themeChanged) {
            requestAnimationFrame(() => root.classList.remove('is-theme-switching'));
          }
        }
        const wasCollapsed = root.dataset.sb === 'collapsed';
        const nextCollapsed = !!e.sbCollapsed;
        // FLIP : la page glisse avec la barre en transform, sans animer sa marge.
        const flipApp = wasCollapsed !== nextCollapsed && document.body.dataset.hasSb !== '0'
          && !window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
          ? document.getElementById('app') : null;
        const fromLeft = flipApp ? flipApp.getBoundingClientRect().left : 0;
        if (nextCollapsed) {
          root.dataset.sb = 'collapsed';
        } else {
          delete root.dataset.sb;
        }
        if (flipApp) {
          const dx = fromLeft - flipApp.getBoundingClientRect().left;
          if (Math.abs(dx) > 1) {
            flipApp.animate(
              [{ transform: `translate3d(${dx}px, 0, 0)` }, { transform: 'translate3d(0, 0, 0)' }],
              { duration: 280, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' },
            );
          }
        }
        if (wasCollapsed !== nextCollapsed) {
          const reflowMain = () => {
            const app = document.getElementById('app');
            if (app) fitDisplayMath(app);
          };
          requestAnimationFrame(reflowMain);
          setTimeout(reflowMain, 290);
        }
        const orientBtn = document.getElementById('sb-orient');
        if (orientBtn) {
          orientBtn.classList.toggle('is-open', !!e.orientOpen);
          orientBtn.setAttribute('aria-pressed', String(!!e.orientOpen));
          if (e.sbOrientTip) {
            orientBtn.setAttribute('data-tip', e.sbOrientTip);
          }
        }
        const helpBtn = document.getElementById('sb-help');
        if (helpBtn) {
          helpBtn.classList.toggle('is-open', !!e.helpOpen);
          helpBtn.setAttribute('aria-pressed', String(!!e.helpOpen));
          if (e.sbHelpTip) {
            helpBtn.setAttribute('data-tip', e.sbHelpTip);
          }
        }
        const avTipBtn = document.getElementById('av');
        if (avTipBtn && e.sbSettingsTip) {
          avTipBtn.setAttribute('data-tip', e.sbSettingsTip);
        }
        if (e.lang && !IS_ADMIN) {
          const isAr = e.lang === 'ar';
          root.lang = e.lang;
          root.dataset.lang = e.lang;
          root.dir = isAr ? 'rtl' : 'ltr';
          syncStudentDialogsLang(isAr);
          const mobBtn = document.getElementById('sb-mob-open');
          if (mobBtn) mobBtn.setAttribute('aria-label', isAr ? 'فتح القائمة' : 'Ouvrir le menu');
        }
        const orientLblEl = document.querySelector('#sb-orient .sn-lbl');
        if (orientLblEl && e.sbOrientLabel) {
          orientLblEl.textContent = e.sbOrientLabel;
          orientLblEl.classList.toggle('ar-auto', e.lang === 'ar');
        }
        const helpLblEl = document.querySelector('#sb-help .sn-lbl');
        if (helpLblEl && e.sbHelpLabel) {
          helpLblEl.textContent = e.sbHelpLabel;
          helpLblEl.classList.toggle('ar-auto', e.lang === 'ar');
        }
        const setLblEl = document.querySelector('#av .sn-lbl');
        if (setLblEl && e.sbSettingsLabel) {
          setLblEl.textContent = e.sbSettingsLabel;
          setLblEl.classList.toggle('ar-auto', e.lang === 'ar');
        }
        if (e.themeLabel) {
          for (const btn of document.querySelectorAll('[data-theme-toggle]')) {
            btn.setAttribute('aria-label', e.themeLabel);
            btn.setAttribute('title', e.themeLabel);
          }
        }
        if (e.themeIcon) {
          for (const el of document.querySelectorAll('[data-theme-icon]')) {
            el.innerHTML = e.themeIcon;
          }
        }
        const sbBtn = document.getElementById('sb-toggle');
        if (sbBtn) {
          sbBtn.setAttribute('aria-expanded', String(!nextCollapsed));
          if (e.sbToggleLabel) sbBtn.setAttribute('aria-label', e.sbToggleLabel);
          if (e.sbToggleTip) {
            sbBtn.setAttribute('data-tip', e.sbToggleTip);
          }
        }
        hideSbTipFn();
        break;
      }
      case 'mount': {
        const target = document.querySelector(e.selector || '#app');
        if (!target) break;
        const seq = ++mountSeq;
        const navKind = e.navKind || e.transition || 'none';
        const navDir = e.navDir || '';
        // Série d'exercices : l'écran d'attente intermédiaire n'est pas monté ;
        // l'exercice affiché reste en place jusqu'à l'arrivée du suivant.
        if (performance.now() - quickNavAt < 6000 && document.querySelector('#exo .exo-rail')
          && (e.html || '').includes('class="mx-loader') && !(e.html || '').includes('exo-sheet')) break;
        // Une navigation de l'élève ouvre les voiles encore retenus ; la page qui
        // remplace un écran d'attente (navKind « none ») le laisse finir sa durée.
        if (navKind !== 'none') flushHeldLoaders();
        let deferred = e.deferred || null;
        const apply = () => {
          // Vue, couleur de section, barre latérale : appliquées dans le nouvel état capturé.
          if (deferred) {
            const d = deferred;
            deferred = null;
            runEffects(d);
          }
          if (seq !== mountSeq) return;
          target.hidden = false;
          if (holdResumeLoader(target, e.html || '')) return;
          const quick = performance.now() - quickNavAt < 6000;
          if (navKind === 'none') quickNavAt = -1e9;
          // Le voile d'une fiche prolonge l'attente : l'écran intermédiaire lui passe la main tout de suite.
          const voile = (e.html || '').includes('class="mx-voile"');
          // Une page d'attente redessinée n'est pas la page attendue : la même attente continue.
          const encore = (e.html || '').includes('class="mx-loader');
          const since = releaseLoader(target, { hold: navKind === 'none' && !quick && !voile, pret: voile ? null : imagesPretes, encore });
          const typing = navKind === 'none' ? captureTyping(target) : null;
          const login = captureLogin(target);
          const scrolls = navKind === 'none' ? captureScrollKeys(target) : null;
          const prevXpSec = IS_ADMIN && navKind === 'none' ? studioReadExpressSection(target.querySelector('.st-pane--preview')) : null;
          target.innerHTML = e.html || '';
          if (typing) restoreTyping(target, typing);
          if (IS_ADMIN) studioAutosize(target);
          hydrateMath(target);
          if (prevXpSec !== null && target.querySelector('#st-live-preview #xp')) {
            showExpressSection(prevXpSec);
          }
          if (scrolls) restoreScrollKeys(target, scrolls);
          if (IS_ADMIN) {
            studioSync.outlineKey = '';
            const sp = studioPanes();
            if (sp?.edit) {
              requestAnimationFrame(() => {
                if (scrolls) restoreScrollKeys(target, scrolls);
                studioSyncOutline(sp.edit);
              });
            }
          }
          syncLessonScrollUI();
          syncQuizMotion();
          markStepProgress(target);
          restoreLogin(target, login);
          mountLoginStage(target);
          mountLoaders(target, { since });
          pleinEcran();
          finishResume();
        };
        const clearNav = () => {
          const rs = document.documentElement;
          delete rs.dataset.navKind;
          delete rs.dataset.navDir;
          delete rs.dataset.sbVt;
          rs.classList.remove('is-nav-reveal');
        };
        // Série d'exercices : la bande du rail porte le mouvement ; pas de transition
        // de page, qui capterait le geste suivant pendant son animation.
        const quickSeries = performance.now() - quickNavAt < 6000;
        if (!document.hidden && navKind !== 'none' && !quickSeries && typeof document.startViewTransition === 'function') {
          if (activeVT) {
            try { activeVT.skipTransition(); } catch {}
          }
          const rs = document.documentElement;
          rs.dataset.navKind = navKind;
          if (navDir) rs.dataset.navDir = navDir;
          else delete rs.dataset.navDir;
          if (e.sb) rs.dataset.sbVt = e.sb;
          else delete rs.dataset.sbVt;
          rs.classList.toggle('is-nav-reveal', Boolean(e.reveal));
          const vt = document.startViewTransition(apply);
          activeVT = vt;
          if (e.reveal && !window.matchMedia?.('(prefers-reduced-motion: reduce)').matches) playNavReveal(vt, navKind);
          vt.ready?.catch(() => {});
          vt.updateCallbackDone?.catch(() => {});
          vt.finished
            ?.catch(() => {})
            .finally(() => {
              if (activeVT === vt) {
                activeVT = null;
                clearNav();
              }
            });
        } else if (activeVT && navKind === 'none') {
          // Le contenu arrive pendant la transition qui affiche l'écran d'attente :
          // l'interrompre ferait sauter l'image. Le nouvel état est monté une fois la
          // capture faite ; la transition se poursuit sur l'état réel.
          activeVT.updateCallbackDone?.then(apply, apply) ?? apply();
        } else {
          if (activeVT) {
            try { activeVT.skipTransition(); } catch {}
            activeVT = null;
            clearNav();
          }
          apply();
        }
        if (
          navKind === 'drill-in' ||
          navKind === 'drill-out' ||
          navKind === 'peer' ||
          navKind === 'forward' ||
          navKind === 'back' ||
          navKind === 'root'
        ) {
          window.scrollTo({ top: 0, behavior: 'instant' });
        }
        break;
      }
      case 'patch': {
        const el = document.querySelector(e.selector);
        if (el) {
          if (e.selector === '#quiz-timer-val' || e.selector === '#tm') {
            const valEl = el.classList?.contains('mx-timer__val') ? el : (el.querySelector?.('.mx-timer__val') || el);
            renderTimerDigitRoll(valEl, e.html || '', true);
            const timerEl = el.closest?.('.mx-timer') || (el.classList?.contains('mx-timer') ? el : null);
            updateTimerRing(timerEl, e.html || '');
            break;
          }
          if (e.selector === '#les-pct' && el.textContent === e.html) break;
          const typing = captureTyping(el);
          const isLivePrev = e.selector === '#st-live-preview';
          const prevPane = isLivePrev ? el.closest('.st-pane--preview') : null;
          const savedPrevTop = prevPane ? prevPane.scrollTop : 0;
          const savedXpSec = isLivePrev ? (studioReadExpressSection(prevPane) ?? studioSync.xpSec) : null;
          el.innerHTML = e.html || '';
          if (typing) restoreTyping(el, typing);
          hydrateMath(el);
          markStepProgress(el);
          if (isLivePrev) {
            // Aperçu reconstruit pendant la frappe : reste sur le bloc édité ou la position exacte.
            const key = document.activeElement?.closest?.('#studio-shell .st-pane--edit [data-sync]')?.dataset.sync;
            if (key) {
              studioRevealInPreview(key, { smooth: false, flash: true });
            } else {
              if (savedXpSec !== null && el.querySelector('#xp')) showExpressSection(savedXpSec);
              if (prevPane && savedPrevTop > 0) {
                studioLockPane(prevPane, 160);
                prevPane.scrollTop = savedPrevTop;
              }
            }
          }
          if (
            e.animate &&
            typeof el.animate === 'function' &&
            !window.matchMedia?.('(prefers-reduced-motion: reduce)').matches
          ) {
            try {
              el.getAnimations?.().forEach((a) => a.cancel());
              const dx = e.dir === 'right' ? 12 : e.dir === 'left' ? -12 : 0;
              const dy = dx === 0 ? 5 : 0;
              el.animate(
                [
                  { opacity: 0, transform: `translate3d(${dx}px, ${dy}px, 0)` },
                  { opacity: 1, transform: 'translate3d(0, 0, 0)' },
                ],
                { duration: 190, easing: 'cubic-bezier(0.22, 1, 0.36, 1)' }
              );
            } catch {}
          }
        }
        break;
      }
      case 'focus': {
        // À l'image suivante : sinon la touche Entrée qui a demandé le curseur presserait
        // aussitôt le bouton qui vient de le recevoir.
        requestAnimationFrame(() => document.querySelector(e.selector)?.focus());
        break;
      }
      case 'set-attr': {
        const el = document.querySelector(e.selector);
        // Écrire la même valeur relancerait le calcul des styles : on ne touche que ce qui change.
        if (el) {
          if (e.value === null || e.value === undefined) el.removeAttribute(e.attr);
          else if (el.getAttribute(e.attr) !== String(e.value)) el.setAttribute(e.attr, String(e.value));
        }
        break;
      }
      case 'set-class': {
        const el = document.querySelector(e.selector);
        if (el) {
          el.classList.toggle(e.class, !!e.on);
          if (e.class === 'open' && e.on && el.classList.contains('ch')) {
            flushPendingStepAdvancement(el);
          }
        }
        break;
      }
      case 'set-style': {
        const el = document.querySelector(e.selector);
        if (el && e.prop) {
          if (String(e.prop).startsWith('--')) {
            const v = String(e.value ?? '');
            if (el.style.getPropertyValue(e.prop) !== v) el.style.setProperty(e.prop, v);
          }
          else el.style[e.prop] = e.value;
        }
        break;
      }
      case 'studio-sync-to': {
        const sp = studioPanes();
        if (!sp) break;
        studioSync.src = sp.edit || sp.prev;
        studioSync.outlineKey = '';
        requestAnimationFrame(() => {
          const ed = studioFindAnchor(sp.edit, e.key);
          const pv = studioFindAnchor(sp.prev, e.key);
          if (ed) studioScrollPaneTo(sp.edit, ed);
          if (pv) studioScrollPaneTo(sp.prev, pv);
          if (sp.edit) setTimeout(() => studioSyncOutline(sp.edit), 120);
          if (!ed && !pv) document.querySelector(`#st-sec-${CSS.escape(String(e.key).slice(2))}`)?.scrollIntoView({ block: 'start' });
        });
        break;
      }
      case 'scroll-to': {
        const sel = e.selector;
        const block = e.block || 'start';
        const reduced = window.matchMedia?.('(prefers-reduced-motion: reduce)').matches;
        requestAnimationFrame(() => {
          const el = sel ? document.querySelector(sel) : null;
          if (el) el.scrollIntoView({ behavior: reduced ? 'auto' : 'smooth', block });
        });
        break;
      }
      case 'popover-hide': {
        const el = document.querySelector(e.selector);
        if (el && typeof el.hidePopover === 'function') {
          try { el.hidePopover(); } catch {}
        }
        break;
      }
      case 'fit-math': {
        const el = e.selector ? document.querySelector(e.selector) : document;
        if (el) fitDisplayMath(el);
        break;
      }
      case 'toggle-all-details': {
        const open = !!e.open;
        isBulkDetailsToggle = true;
        try {
          for (const d of document.querySelectorAll('#les details:not([data-bulk-exclude="1"])')) {
            if (d.closest('.blk[data-t="application"]')) continue;
            d.open = open;
          }
        } finally {
          setTimeout(() => { isBulkDetailsToggle = false; }, 0);
        }
        if (open) {
          const les = document.getElementById('les');
          if (les) requestAnimationFrame(() => fitDisplayMath(les));
        }
        break;
      }
      case 'sync-blanks': {
        if (typeof e.sheetHash === 'string' && e.sheetHash) {
          activeSheetHash = e.sheetHash;
        }
        if (Array.isArray(e.revealed)) {
          revealedBlanksSet = new Set(e.revealed);
          syncExpress(revealedBlanksSet);
        }
        if (typeof e.revealAll === 'boolean') {
          revealAllBlanks = e.revealAll;
        }
        syncBlanksInDom();
        break;
      }
      case 'toggle-all-blanks': {
        revealAllBlanks = !!e.revealed;
        for (const b of document.querySelectorAll('#les .math-blank')) {
          applyBlankVisualState(b);
        }
        break;
      }
      case 'set-hash': {
        if (location.hash !== e.hash) {
          if (e.silent) ignoreHash = true;
          history.replaceState(null, '', e.hash);
          if (e.silent) setTimeout(() => { ignoreHash = false; }, 0);
        }
        break;
      }
      case 'storage-set': {
        const store = e.session ? sessionStorage : localStorage;
        if (e.key === 'mathplus:muted') muted = e.value === '1';
        if (!safeLocalSet(e.key, e.value, store) && !storageFullWarned) {
          storageFullWarned = true;
          showToast(
            document.documentElement.lang === 'ar'
              ? 'ذاكرة المتصفح ممتلئة: احفظ نسخة احتياطية من تقدمك'
              : 'Stockage du navigateur plein : faites une sauvegarde de votre progression',
            'err'
          );
        }
        if (!e.session && !e.fromCloud) {
          if (channel) {
            try { channel.postMessage({ key: e.key, value: e.value }); } catch {}
          }
          queueCloudFromStorage(e.key, e.value);
        }
        break;
      }
      case 'auth-check': {
        runAuthCheck();
        break;
      }
      case 'auth-submit': {
        runAuthSubmit(e.action, e.passcode);
        break;
      }
      case 'auth-logout': {
        const headers = authHeaders();
        adminToken = null;
        adminTokenExpiresAt = 0;
        lastSyncRev = 0;
        retryBatch = null;
        pendingNamespaces.clear();
        pendingEvents.length = 0;
        if (channel) {
          try { channel.postMessage({ type: 'admin-logout' }); } catch {}
        }
        fetch(apiUrl('api/auth'), { method: 'DELETE', headers, cache: 'no-store' }).catch(() => {});
        break;
      }
      case 'auth-refresh': {
        runAuthRefresh(!!e.manual);
        break;
      }
      case 'health-fetch': {
        fetchHealth();
        break;
      }
      case 'media-list': {
        fetchMediaList();
        break;
      }
      case 'media-upload': {
        uploadMediaFile(e.inputId, e.target || null, e.folder || '');
        break;
      }
      case 'media-delete': {
        deleteCloudMedia(e.id);
        break;
      }
      case 'studio-insert-latex': {
        insertStudioLatex(e.before || '', e.after || '', e.placeholder || 'texte');
        break;
      }
      case 'studio-read-import-files': {
        readStudioImportFiles(e.inputId || 'st-import-files');
        break;
      }
      case 'admin-fetch-student-detail': {
        fetchAdminStudentDetail(e.studentId);
        break;
      }
      case 'admin-fetch-class-sensors': {
        fetchAdminClassSensors(e.classId, e.chapterId);
        break;
      }
      case 'admin-user-mutate': {
        runAdminUserMutate(e);
        break;
      }
      case 'copy-text': {
        if (typeof e.text === 'string') {
          navigator.clipboard?.writeText(e.text).catch(() => {});
        }
        break;
      }
      case 'cloud-sync-pull': {
        pullCloudSync({ force: !!e.force, manual: false });
        break;
      }
      case 'cloud-push-now': {
        if (pushTimerId) {
          clearTimeout(pushTimerId);
          pushTimerId = null;
        }
        flushCloudPush({ keepalive: false, notifyError: true });
        break;
      }
      case 'cloud-sync-now': {
        (async () => {
          await flushCloudPush({ keepalive: false });
          await pullCloudSync({ force: true, manual: true });
        })();
        break;
      }
      case 'account-request': {
        runAccountRequest(e);
        break;
      }
      case 'account-google': {
        runGoogleSignIn();
        break;
      }
      case 'login-status': {
        applyLoginStatus(e);
        break;
      }
      case 'account-logout': {
        const google = e.provider === 'google';
        const token = authHeaders();
        studentToken = null;
        setStudentUid(null);
        if (location.protocol !== 'file:') {
          fetch(apiUrl('api/auth?scope=student'), { method: 'DELETE', headers: token, cache: 'no-store' }).catch(() => {});
        }
        if (google) loadGoogle().then((g) => g.fermer()).catch(() => {});
        break;
      }
      case 'cloud-reset': {
        if (!IS_ADMIN) {
          (async () => {
            retryBatch = null;
            pendingNamespaces.clear();
            const headers = authHeaders({ 'Content-Type': 'application/json' });
            const res = await fetch(apiUrl('api/sync'), {
              method: 'POST',
              headers,
              body: JSON.stringify({
                scope: 'student',
                studentId: getEffectiveStudentId(),
                reset: true,
                namespaces: {},
              }),
              cache: 'no-store',
            }).catch(() => null);
            const data = res?.ok ? await res.json().catch(() => null) : null;
            if (data?.student) send({ op: 'cloud-sync-apply', student: data.student });
          })();
        }
        break;
      }
      case 'fetch': {
        if (jsonCache.has(e.url)) {
          const cached = jsonCache.get(e.url);
          queueMicrotask(() => afterNavSettled(() => send({ op: 'fetch-result', id: e.id, ok: cached !== null, data: cached })));
          break;
        }
        let promise = inFlightFetches.get(e.url);
        if (!promise) {
          promise = (async () => {
            for (let attempt = 0; attempt < 3; attempt++) {
              const ctrl = typeof AbortController === 'function' ? new AbortController() : null;
              const timer = ctrl ? setTimeout(() => ctrl.abort(), 12000) : null;
              try {
                const r = await fetch(e.url, { signal: ctrl?.signal });
                if (timer) clearTimeout(timer);
                if (r.ok) {
                  const data = await r.json();
                  if (data !== null) jsonCache.set(e.url, data);
                  return { ok: data !== null, data };
                }
                if (r.status === 404) return { ok: false, data: null };
              } catch {
                if (timer) clearTimeout(timer);
              }
              if (attempt < 2) {
                await new Promise((res) => setTimeout(res, attempt === 0 ? 300 : 850));
              }
            }
            return { ok: false, data: null };
          })().finally(() => inFlightFetches.delete(e.url));
          inFlightFetches.set(e.url, promise);
          suis(promise);
        }
        // Livré dès réception (après la transition en cours, pour qu'elle reste fluide) :
        // la page est rendue sous l'écran d'attente, qui reste affiché jusqu'à sa durée
        // minimale (releaseLoader … hold) puis s'efface en fondu.
        promise.then((res) => afterNavSettled(() => send({ op: 'fetch-result', id: e.id, ok: res.ok, data: res.data })));
        break;
      }
      case 'timer': {
        if (e.active && !timerId) {
          timerId = setInterval(() => send({ op: 'tick', visible: !document.hidden }), 1000);
        } else if (!e.active && timerId) {
          clearInterval(timerId);
          timerId = null;
        }
        break;
      }
      case 'blank-verdict':
        onBlankVerdict(e);
        break;
      case 'blank-choices':
        onBlankChoices(e);
        break;
      case 'toast': {
        showToast(e.message || e.msg || '', e.tone || 'ok');
        break;
      }
      case 'native-notify': {
        handleNativeNotifyEffect(e);
        break;
      }
      case 'sound': {
        playSound(e.name || 'tap');
        break;
      }
      case 'modal': {
        const dlg = ensureModal();
        if (!e.open) {
          if (dlg.open) dlg.close();
          break;
        }
        const b = dlg.querySelector('#mp-modal-b');
        const prevBodyScroll = e.preserveScroll ? (b?.scrollTop || 0) : 0;
        const prevRailScroll = e.preserveScroll ? (b?.querySelector('.adm-pf-rail')?.scrollTop || 0) : 0;
        dlg.classList.toggle('modal--wide', !!e.wide);
        dlg.classList.toggle('modal--portfolio', !!e.portfolio);
        dlg.querySelector('#mp-modal-t').textContent = e.title || '';
        const s = dlg.querySelector('#mp-modal-s');
        s.textContent = e.subtitle || '';
        s.hidden = !e.subtitle;
        b.innerHTML = enhanceHelpModalBody(e, document.documentElement.lang || 'fr');
        hydrateMath(b);
        const f = dlg.querySelector('#mp-modal-f');
        f.innerHTML = e.footer || '';
        f.hidden = !e.footer;
        const openDialogClean = (d) => {
          if (!d || d.open) return;
          if (!d.hasAttribute('tabindex')) d.setAttribute('tabindex', '-1');
          d.showModal();
          try { d.focus({ preventScroll: true }); } catch {}
        };
        if (!dlg.open) openDialogClean(dlg);
        if (e.preserveScroll) {
          if (b) b.scrollTop = prevBodyScroll;
          const rail = b?.querySelector('.adm-pf-rail');
          if (rail) rail.scrollTop = prevRailScroll;
        }
        break;
      }
      case 'lightbox': {
        const dlg = ensureLightbox();
        if (!e.open) {
          if (dlg.open) dlg.close();
          break;
        }
        dlg.innerHTML = e.html || '';
        hydrateMath(dlg);
        if (!dlg.open) {
          if (!dlg.hasAttribute('tabindex')) dlg.setAttribute('tabindex', '-1');
          dlg.returnValue = '';
          dlg.showModal();
          try { dlg.focus({ preventScroll: true }); } catch {}
        }
        break;
      }
      case 'dialog': {
        let dlg = document.querySelector(e.selector);
        if (!dlg && e.selector === '#print-dlg') {
          dlg = document.createElement('dialog');
          dlg.id = 'print-dlg';
          dlg.className = 'st-print-modal';
          document.body.appendChild(dlg);
        }
        if (!dlg) break;
        if (!dlg.dataset.backdropBound) {
          dlg.dataset.backdropBound = '1';
          bindDialogLightDismiss(dlg);
          if (dlg.id === 'focus-dlg') {
            dlg.addEventListener('close', () => {
              send({ op: 'event', action: 'focus-closed', data: {} });
            });
          } else if (dlg.id === 'print-dlg') {
            dlg.addEventListener('close', () => {
              dlg._pvObs?.disconnect();
              send({ op: 'event', action: 'print-closed', data: {} });
            });
          }
        }
        if (e.attrs && typeof e.attrs === 'object') {
          for (const [k, v] of Object.entries(e.attrs)) {
            if (v === null || v === undefined) dlg.removeAttribute(k);
            else dlg.setAttribute(k, String(v));
          }
        }
        if (e.html !== undefined && dlg.id === 'print-dlg') {
          refreshPrintDialog(dlg, e.html);
        } else if (e.html !== undefined) {
          dlg.innerHTML = e.html;
          hydrateMath(dlg);
          if (dlg.id === 'focus-dlg') enhanceFocusDialog(dlg);
        }
        if (e.open && !dlg.open) {
          if (!dlg.hasAttribute('tabindex')) dlg.setAttribute('tabindex', '-1');
          dlg.showModal();
          try { dlg.focus({ preventScroll: true }); } catch {}
        }
        else if (!e.open && dlg.open) dlg.close();
        if (e.open) {
          if (dlg.id === 'print-dlg') {
            layoutPrintPreview(dlg);
            const pv = dlg.querySelector('.st-pv-viewport');
            if (pv && dlg._pvScroll) requestAnimationFrame(() => { pv.scrollTop = dlg._pvScroll; });
          } else {
            fitDisplayMath(dlg);
          }
          const curStep = dlg.querySelector('.is-focus-current');
          const bodyEl = dlg.querySelector('.focus-dlg__body');
          if (curStep) {
            requestAnimationFrame(() => {
              if (!curStep.previousElementSibling && bodyEl) {
                bodyEl.scrollTop = 0;
              } else {
                curStep.scrollIntoView({ behavior: 'smooth', block: 'nearest' });
              }
            });
          } else if (bodyEl) {
            bodyEl.scrollTop = 0;
          }
        }
        break;
      }
      case 'open-settings': {
        const dlg = document.getElementById('set');
        const form = document.getElementById('sf');
        if (!dlg || !form) break;
        const p = e.profile || {};
        if (form.elements.fn) form.elements.fn.value = p.firstName || '';
        if (form.elements.ln) form.elements.ln.value = p.lastName || '';
        if (form.elements.sc) form.elements.sc.value = p.school || '';
        const th = p.theme || 'auto';
        const r = form.querySelector(`input[name="th"][value="${th}"]`);
        if (r) r.checked = true;
        const lang = p.lang === 'ar' ? 'ar' : 'fr';
        lastSettingsAuth = { account: e.account || null, expired: !!e.sessionExpired };
        syncStudentDialogsLang(lang === 'ar');
        const clsSel = document.getElementById('set-class-select');
        if (clsSel instanceof HTMLSelectElement) {
          const curId = e.currentClassId || p.classId || '';
          const classes = Array.isArray(e.classes) ? e.classes : [];
          clsSel.replaceChildren();
          if (classes.length === 0) {
            const opt = document.createElement('option');
            opt.value = curId;
            opt.textContent = curId || (lang === 'ar' ? 'اختر المستوى…' : 'Choisir une classe…');
            clsSel.appendChild(opt);
          } else {
            for (const c of classes) {
              const cid = c && c.id ? String(c.id) : '';
              if (!cid) continue;
              const opt = document.createElement('option');
              opt.value = cid;
              opt.textContent = (c && c.title) ? String(c.title) : cid;
              if (cid === curId) opt.selected = true;
              clsSel.appendChild(opt);
            }
          }
        }
        const pal = p.palette || 'manuscrit';
        for (const btn of dlg.querySelectorAll('[data-pal]')) {
          btn.setAttribute('aria-pressed', String(btn.dataset.pal === pal));
        }
        const swS = document.getElementById('sw-sound');
        if (swS) {
          const on = !e.muted;
          swS.setAttribute('aria-checked', String(on));
          swS.classList.toggle('is-on', on);
        }
        const swN = document.getElementById('sw-notif');
        if (swN) {
          const on = isNativeNotifEnabled();
          swN.setAttribute('aria-checked', String(on));
          swN.classList.toggle('is-on', on);
          const nwRow = document.getElementById('set-row-notif-when');
          if (nwRow) nwRow.hidden = !on;
          const nwSel = document.getElementById('set-notif-when');
          if (nwSel) nwSel.value = nudgeWindow();
        }
        const swF = document.getElementById('sw-free');
        if (swF) {
          const on = !!p.freeMode;
          swF.setAttribute('aria-checked', String(on));
          swF.classList.toggle('is-on', on);
        }
        renderPwaBox();
        if (!dlg.open) {
          settingsLookBefore = { lang, theme: th, pal };
          if (!dlg.hasAttribute('tabindex')) dlg.setAttribute('tabindex', '-1');
          dlg.returnValue = '';
          dlg.showModal();
          try { dlg.focus({ preventScroll: true }); } catch {}
          const avBtn = document.getElementById('av');
          if (avBtn) {
            avBtn.classList.add('is-open');
            avBtn.setAttribute('aria-pressed', 'true');
          }
        }
        break;
      }
      case 'open-eval': {
        const dlg = document.getElementById('dlg');
        const dt = document.getElementById('dt');
        const dtLbl = document.getElementById('dt-lbl');
        const dtVal = document.getElementById('dt-val');
        if (dt) {
          const sec = Number(e.elapsedSec ?? 0);
          const tone = e.tone || (sec < 300 ? 'fast' : sec < 900 ? 'mid' : 'long');
          dt.dataset.tone = tone;
          if (dtLbl && dtVal && e.duration) {
            dtLbl.textContent = e.timeLabel || (document.documentElement.lang === 'ar' ? 'الوقت المستغرق' : 'Temps passé');
            dtVal.textContent = e.duration;
          } else if (dtVal) {
            dtVal.textContent = e.timeText || '';
          } else {
            dt.textContent = e.timeText || '';
          }
        }
        if (dlg && !dlg.open) {
          if (!dlg.hasAttribute('tabindex')) dlg.setAttribute('tabindex', '-1');
          dlg.returnValue = '';
          dlg.showModal();
          try { dlg.focus({ preventScroll: true }); } catch {}
        }
        break;
      }
      case 'download': {
        const blob = new Blob([e.content || ''], { type: 'application/json;charset=utf-8' });
        const a = document.createElement('a');
        a.href = URL.createObjectURL(blob);
        a.download = e.filename || 'export.json';
        document.body.appendChild(a);
        a.click();
        setTimeout(() => { URL.revokeObjectURL(a.href); a.remove(); }, 100);
        break;
      }
      case 'print': {
        printPage();
        break;
      }
      case 'print-page': {
        const dlg = document.getElementById('print-dlg');
        if (dlg?.open) {
          showPrintPage(dlg, e.page, e.pages);
          dlg._pvRun?.();
        }
        break;
      }
      case 'print-document': {
        let job = document.getElementById('prof-studio-print-job');
        if (!job) {
          job = document.createElement('div');
          job.id = 'prof-studio-print-job';
          job.className = 'prof-studio-print-job';
          document.body.appendChild(job);
        }
        job.innerHTML = e.html || '';
        job.style.setProperty('--job-w', `${e.widthMm || 178}mm`);
        loadPrintFigures(job);
        job.classList.add('is-measuring');
        hydrateMath(job);
        fitDisplayMath(job);
        document.body.dataset.studioPrinting = '1';
        let cleaned = false;
        const cleanup = () => {
          if (cleaned) return;
          cleaned = true;
          job.classList.remove('is-measuring');
          delete document.body.dataset.studioPrinting;
          window.removeEventListener('afterprint', cleanup);
          job.remove();
        };
        window.addEventListener('afterprint', cleanup, { once: true });
        setTimeout(cleanup, 120000);
        // On n'imprime qu'une fois polices et figures prêtes : pas de texte de repli ni d'image vide.
        const ready = [mathFontsReady(), job._figures, ...Array.from(job.querySelectorAll('img')).map((img) => img.decode?.())]
          .filter(Boolean)
          .map((p) => Promise.resolve(p).catch(() => {}));
        Promise.race([Promise.all(ready), new Promise((r) => setTimeout(r, 2500))]).then(() => {
          flushLazyMath();
          fitDisplayMath(job);
          job.classList.remove('is-measuring');
          requestAnimationFrame(() => requestAnimationFrame(() => window.print()));
        });
        break;
      }
      case 'hide-splash': {
        const app = document.getElementById('app');
        if (app) app.hidden = false;
        const sp = document.getElementById('splash-screen');
        if (sp) {
          etapeOuverture('cours');
          pageOuverte(app || document.body, { page: () => etapeOuverture('page'), prete: () => acheveJauge(sp) }).then(() => {
            sp.classList.add('fade-out');
            setTimeout(() => {
              sp.remove();
              pleinEcran();
              // L'attente a déjà été vécue sous l'écran de démarrage : pas de second délai.
              mountLoaders(app || document, { since: 0 });
            }, 420);
          });
        }
        break;
      }
    }
  }
}

const STORAGE_NOTIF_PREF = 'mathplus:notif';
const STORAGE_NOTIF_SEEN = 'mathplus:notif-seen';

function isNativeNotifEnabled() {
  if (typeof Notification === 'undefined' || Notification.permission !== 'granted') return false;
  try {
    return localStorage.getItem(STORAGE_NOTIF_PREF) !== '0';
  } catch {
    return true;
  }
}

function hasSeenNotifId(id) {
  if (!id) return false;
  try {
    const arr = JSON.parse(localStorage.getItem(STORAGE_NOTIF_SEEN) || '[]');
    return Array.isArray(arr) && arr.includes(id);
  } catch {
    return false;
  }
}

function markSeenNotifId(id) {
  if (!id) return;
  try {
    const raw = JSON.parse(localStorage.getItem(STORAGE_NOTIF_SEEN) || '[]');
    const arr = Array.isArray(raw) ? raw.filter((x) => x !== id) : [];
    arr.unshift(id);
    if (arr.length > 30) arr.length = 30;
    localStorage.setItem(STORAGE_NOTIF_SEEN, JSON.stringify(arr));
  } catch {}
}

async function dispatchNativeNotification({ id, title, body, url } = {}) {
  if (!isNativeNotifEnabled()) return false;
  const cleanTitle = String(title || 'Mathix').slice(0, 120);
  const cleanBody = String(body || '').slice(0, 240);
  const cleanUrl = String(url || './');
  const tag = String(id || 'mathix-alert');
  try {
    if ('serviceWorker' in navigator) {
      const reg = await navigator.serviceWorker.ready;
      if (reg && typeof reg.showNotification === 'function') {
        await reg.showNotification(cleanTitle, {
          body: cleanBody,
          icon: `${ROOT_PREFIX}public/icon-192.png`,
          // Android : petite icône de la barre d'état, silhouette blanche sur fond transparent.
          badge: `${ROOT_PREFIX}public/notif-badge-96.png`,
          vibrate: [120, 40, 120],
          silent: false,
          tag,
          renotify: true,
          data: { url: cleanUrl },
        });
        return true;
      }
    }
    if (typeof Notification !== 'undefined') {
      new Notification(cleanTitle, {
        body: cleanBody,
        icon: `${ROOT_PREFIX}public/icon-192.png`,
        badge: `${ROOT_PREFIX}public/notif-badge-96.png`,
        tag,
      });
      return true;
    }
  } catch {}
  return false;
}

function handleNativeNotifyEffect(e) {
  const id = String(e.id || '').trim();
  if (id && hasSeenNotifId(id)) return;
  if (id) markSeenNotifId(id);
  const title = String(e.title || 'Mathix').trim();
  const body = String(e.body || '').trim();
  const combined = body ? `${title} · ${body}` : title;
  if (combined) showToast(combined, 'info');
  if (isNativeNotifEnabled()) {
    dispatchNativeNotification({ id, title, body, url: e.url || '' });
  }
}

function setNotifWhenRow(on) {
  const row = document.getElementById('set-row-notif-when');
  if (row) row.hidden = !on;
  const sel = document.getElementById('set-notif-when');
  if (sel) sel.value = nudgeWindow();
}

document.addEventListener('change', (ev) => {
  const sel = ev.target;
  if (!(sel instanceof HTMLSelectElement) || sel.id !== 'set-notif-when') return;
  if (!NUDGE_WINDOWS.includes(sel.value)) return;
  try { localStorage.setItem(STORAGE_NOTIF_WINDOW, sel.value); } catch {}
  syncNudgePlan();
  const isAr = document.documentElement.lang === 'ar';
  showToast(isAr ? 'تم حفظ وقت التذكيرات' : 'Moment des rappels enregistré', 'ok');
});

async function toggleNativeNotifications(swBtn) {
  const isAr = document.documentElement.lang === 'ar';
  if (typeof Notification === 'undefined') {
    showToast(
      isAr
        ? 'على iPhone/iPad، ثبّت Mathix على الشاشة الرئيسية لتفعيل إشعارات الهاتف.'
        : 'Sur iPhone/iPad, installez Mathix sur l’écran d’accueil pour activer les notifications.',
      'info'
    );
    return;
  }
  const currentlyOn = isNativeNotifEnabled();
  if (currentlyOn) {
    try { localStorage.setItem(STORAGE_NOTIF_PREF, '0'); } catch {}
    if (swBtn) {
      swBtn.setAttribute('aria-checked', 'false');
      swBtn.classList.remove('is-on');
    }
    setNotifWhenRow(false);
    showToast(isAr ? 'تم إيقاف الإشعارات' : 'Notifications désactivées', 'ok');
    syncNudgePlan();
    syncNudgeSchedule();
    return;
  }
  let perm = Notification.permission;
  if (perm === 'default') {
    try {
      perm = await Notification.requestPermission();
    } catch {
      perm = 'denied';
    }
  }
  if (perm === 'granted') {
    try { localStorage.setItem(STORAGE_NOTIF_PREF, '1'); } catch {}
    if (swBtn) {
      swBtn.setAttribute('aria-checked', 'true');
      swBtn.classList.add('is-on');
    }
    setNotifWhenRow(true);
    showToast(isAr ? 'تم تفعيل الإشعارات' : 'Notifications activées', 'ok');
    dispatchNativeNotification({
      id: `welcome-${Date.now()}`,
      title: isAr ? 'التذكيرات مفعّلة' : 'Rappels activés',
      body: isAr
        ? 'تذكير واحد في اليوم على الأكثر، في الوقت الذي اخترته، وفقط عندما يفيدك: ملخص لإنهائه، اختبار لإعادته، درس لمراجعته قبل أن يُنسى. وإعلانات الأستاذ أيضًا.'
        : 'Au plus un rappel par jour, au moment que tu choisis, et seulement s’il t’aide : une fiche à finir, un quiz à refaire, un chapitre à réviser avant qu’il ne s’efface. Et les annonces du professeur.',
      url: location.hash || './',
    });
    syncNudgePlan();
    syncNudgeSchedule();
  } else {
    if (swBtn) {
      swBtn.setAttribute('aria-checked', 'false');
      swBtn.classList.remove('is-on');
    }
    showToast(
      isAr
        ? 'الإشعارات محظورة في إعدادات المتصفح.'
        : 'Notifications bloquées dans les réglages du navigateur.',
      'warn'
    );
  }
}

/* ── Rappels d'étude : plan écrit pour le Service Worker ───────────────────
   Le moteur (`nudge-plan`) transforme la progression en rappels datés et priorisés ;
   la page les dépose dans le cache `mx-nudge-v1`, que lit sw.js quand Android le réveille
   (synchronisation périodique de l'appli installée) ou quand la page, restée en arrière-plan,
   lui demande de vérifier. Le Service Worker choisit alors au plus un rappel. */
const STORAGE_NOTIF_WINDOW = 'mathplus:notif-window';
const NUDGE_WINDOWS = ['apres', 'soir', 'matin'];
const NUDGE_CACHE = 'mx-nudge-v1';

function nudgeWindow() {
  try {
    const v = localStorage.getItem(STORAGE_NOTIF_WINDOW);
    return NUDGE_WINDOWS.includes(v) ? v : 'apres';
  } catch {
    return 'apres';
  }
}

let nudgeSyncing = null;
function syncNudgePlan() {
  if (IS_ADMIN || !('caches' in window) || !('serviceWorker' in navigator)) return Promise.resolve();
  if (nudgeSyncing) return nudgeSyncing;
  nudgeSyncing = (async () => {
    const reg = await navigator.serviceWorker.getRegistration();
    if (!reg) return;
    const key = new URL('__mx/nudge-plan.json', reg.scope).href;
    const cache = await caches.open(NUDGE_CACHE);
    let prev = null;
    try {
      prev = await (await cache.match(key))?.json();
    } catch {}
    const enabled = isNativeNotifEnabled();
    const now = Date.now();
    const d = new Date(now);
    let plan = null;
    if (enabled) {
      const nudgePayload = { op: 'nudge-plan', now, month: d.getMonth() + 1, day: d.getDate() };
      const res = useServerEngine ? await postServerEngine(nudgePayload) : callWasm(nudgePayload);
      plan = res && res.plan && Array.isArray(res.plan.candidates) ? res.plan : null;
    }
    const rec = {
      enabled,
      window: nudgeWindow(),
      lang: document.documentElement.lang === 'ar' ? 'ar' : 'fr',
      visitAt: now,
      generatedAt: plan ? now : prev?.generatedAt || now,
      lastStudyAt: plan ? plan.lastStudyAt || 0 : prev?.lastStudyAt || 0,
      candidates: plan ? plan.candidates : Array.isArray(prev?.candidates) ? prev.candidates : [],
    };
    await cache.put(key, new Response(JSON.stringify(rec), { headers: { 'Content-Type': 'application/json' } }));
  })()
    .catch(() => {})
    .finally(() => {
      nudgeSyncing = null;
    });
  return nudgeSyncing;
}

async function syncNudgeSchedule() {
  if (IS_ADMIN || !('serviceWorker' in navigator)) return;
  try {
    const reg = await navigator.serviceWorker.ready;
    if (!reg.periodicSync) return;
    if (!isNativeNotifEnabled()) {
      await reg.periodicSync.unregister('mx-nudge');
      return;
    }
    const perm = await navigator.permissions?.query({ name: 'periodic-background-sync' });
    // Accordée par Android à l'application installée sur l'écran d'accueil.
    if (!perm || perm.state === 'granted') {
      await reg.periodicSync.register('mx-nudge', { minInterval: 3 * 3600 * 1000 });
    }
  } catch {}
}

let nudgeBgTimer = 0;
function onNudgeVisibility() {
  if (IS_ADMIN) return;
  if (document.hidden) {
    syncNudgePlan();
    if (!nudgeBgTimer && isNativeNotifEnabled()) {
      // Page restée ouverte en arrière-plan : on demande au SW de vérifier régulièrement.
      nudgeBgTimer = setInterval(() => {
        navigator.serviceWorker?.controller?.postMessage({ type: 'NUDGE_CHECK' });
      }, 15 * 60 * 1000);
    }
  } else if (nudgeBgTimer) {
    clearInterval(nudgeBgTimer);
    nudgeBgTimer = 0;
  }
}

function readAllStorage(store) {
  const out = {};
  try {
    for (let i = 0; i < store.length; i++) {
      const k = store.key(i);
      if (k && k.startsWith('mathplus:')) out[k] = store.getItem(k);
    }
  } catch {}
  return out;
}

function bindEvents() {
  const idActions = {
    'sb-toggle': 'sb-toggle',
    'sb-orient': 'sb-orient',
    'sb-help': 'sb-help',
    av: 'open-settings',
    'sw-sound': 'toggle-sound',
    'sw-free': 'toggle-free',
    'btn-exp-prog': 'export-backup',
    'btn-cloud-sync': 'cloud-sync',
    rst: 'reset-progress',
  };

  document.addEventListener('click', (ev) => {
    const t = ev.target;
    if (!(t instanceof Element)) return;

    const lexiconTerm = t.closest('.lexicon-term[data-lexicon-term="1"]');
    if (lexiconTerm) {
      toggleLexiconTranslation(lexiconTerm);
      return;
    }

    // Scroll-to-top FAB in lesson view
    if (t.closest('#les-top-fab')) {
      window.scrollTo({ top: 0, behavior: 'smooth' });
      // Le bouton disparaît en haut de page : le focus passe au titre de la leçon.
      const head = document.querySelector('#les h1, #les .lh');
      if (head) {
        if (!head.hasAttribute('tabindex')) head.setAttribute('tabindex', '-1');
        head.focus({ preventScroll: true });
      }
      return;
    }

    // Interactive \blank{} reveal (synchronized across #les and #focus-dlg)
    if (blankPop.el && !blankPop.el.hidden && !t.closest('.blank-pop') && !t.closest('.math-blank')) closeBlankPop(false);
    const blank = t.closest('.math-blank');
    if (blank) {
      onBlankActivate(blank);
      return;
    }

    // Palette buttons in #set
    const palBtn = t.closest('[data-pal]');
    if (palBtn) {
      for (const b of document.querySelectorAll('[data-pal]')) {
        b.setAttribute('aria-pressed', String(b === palBtn));
      }
      send({ op: 'event', action: 'set-palette', data: { pal: palBtn.dataset.pal } });
      return;
    }

    // Backup file trigger
    if (t.closest('#btn-imp-prog')) {
      document.getElementById('inp-imp-prog')?.click();
      return;
    }

    // PWA native install trigger inside Paramètres
    if (t.closest('#btn-pwa-install')) {
      handlePwaButton();
      return;
    }

    // Native phone notification switch inside Paramètres
    const swNotif = t.closest('#sw-notif');
    if (swNotif) {
      toggleNativeNotifications(swNotif);
      return;
    }

    // En mode tiroir mobile : le bouton hamburger interne ou un item ferme le tiroir.
    if (sbDrawerMq?.matches && t.closest('#sb-toggle')) {
      closeSbDrawerFn();
      return;
    }

    // Static sidebar / settings IDs
    for (const [id, act] of Object.entries(idActions)) {
      if (t.closest(`#${id}`)) {
        if (sbDrawerMq?.matches && t.closest('#sidebar')) closeSbDrawerFn(true);
        send({ op: 'event', action: act, data: {} });
        return;
      }
    }

    // Password visibility toggle on admin login / setup
    const passToggle = t.closest('[data-toggle-pass]');
    if (passToggle) {
      const targetId = passToggle.getAttribute('data-toggle-pass');
      const inp = targetId ? document.getElementById(targetId) : null;
      if (inp instanceof HTMLInputElement) {
        const revealing = inp.type === 'password';
        inp.type = revealing ? 'text' : 'password';
        passToggle.setAttribute('aria-pressed', String(revealing));
        const lblShow = passToggle.getAttribute('data-label-show') || 'Afficher le code';
        const lblHide = passToggle.getAttribute('data-label-hide') || 'Masquer le code';
        passToggle.setAttribute('aria-label', revealing ? lblHide : lblShow);
        const showEl = passToggle.querySelector('.adm-eye-show');
        const hideEl = passToggle.querySelector('.adm-eye-hide');
        if (showEl) showEl.hidden = revealing;
        if (hideEl) hideEl.hidden = !revealing;
        inp.focus();
      }
      return;
    }

    const atl = t.closest('[data-atelier]');
    if (atl) {
      ouvreAtelierTikz(atl);
      return;
    }

    // Declarative data-action clicks (ignore form/input/select where submit/input/change handles it)
    const actEl = t.closest('[data-action]');
    if (actEl) {
      const tag = actEl.tagName;
      if (tag === 'FORM' || tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
      const action = actEl.dataset.action;
      if (action === 'sb-theme' || action === 'toggle-theme' || action === 'admin-theme') {
        const rect = actEl.getBoundingClientRect();
        window.__mxThemeOrigin = {
          x: Math.round(rect.left + rect.width / 2),
          y: Math.round(rect.top + rect.height / 2),
        };
      }
      if (action === 'set-lang' && actEl.dataset.lang) {
        syncLangControl(actEl.closest('#set') || document, actEl.dataset.lang);
      }
      if (sbDrawerMq?.matches && actEl.closest('#sidebar')) {
        closeSbDrawerFn(true);
      }
      send({ op: 'event', action, data: { ...actEl.dataset }, value: actEl.dataset.lang || '' });
    }
  });

  // Keyboard arrow navigation for futuristic language selectors (#set & #/connexion)
  document.addEventListener('keydown', (ev) => {
    const t = ev.target;
    if (t instanceof Element && (ev.key === 'Enter' || ev.key === ' ')) {
      const lexiconTerm = t.closest('.lexicon-term[data-lexicon-term="1"]');
      if (lexiconTerm) {
        ev.preventDefault();
        toggleLexiconTranslation(lexiconTerm);
        return;
      }
    }
    // Onglets (role="tablist") : flèches, Début et Fin déplacent le focus,
    // Entrée ou Espace activent l'onglet (activation manuelle, sens RTL respecté).
    if (t instanceof Element && t.getAttribute('role') === 'tab' && !ev.altKey && !ev.ctrlKey && !ev.metaKey) {
      const list = t.closest('[role="tablist"]');
      if (list && ['ArrowLeft', 'ArrowRight', 'Home', 'End'].includes(ev.key)) {
        const tabs = [...list.querySelectorAll('[role="tab"]')].filter((x) => !x.disabled && x.getClientRects().length);
        const i = tabs.indexOf(t);
        if (i >= 0 && tabs.length > 1) {
          const rtl = getComputedStyle(list).direction === 'rtl';
          const fwd = rtl ? 'ArrowLeft' : 'ArrowRight';
          let j = i;
          if (ev.key === 'Home') j = 0;
          else if (ev.key === 'End') j = tabs.length - 1;
          else j = (i + (ev.key === fwd ? 1 : -1) + tabs.length) % tabs.length;
          ev.preventDefault();
          tabs[j].focus();
          tabs[j].scrollIntoView({ block: 'nearest', inline: 'nearest' });
          return;
        }
      }
    }
    if (ev.key !== 'ArrowLeft' && ev.key !== 'ArrowRight') return;
    if (!(t instanceof Element)) return;
    const grp = t.closest('#set-lang-chips, [data-lang-capsule]');
    if (!grp) return;
    ev.preventDefault();
    const nextLang = ev.key === 'ArrowRight' ? 'ar' : 'fr';
    syncLangControl(grp.closest('#set') || document, nextLang);
    grp.querySelector(`[data-action="set-lang"][data-lang="${nextLang}"]`)?.focus();
    send({ op: 'event', action: 'set-lang', data: { lang: nextLang }, value: nextLang });
  });

  // CapsLock detection on admin passcode input
  const syncCapsWarn = (ev) => {
    const el = ev.target;
    if (!(el instanceof HTMLInputElement) || el.id !== 'adm-pass') return;
    const warn = document.getElementById('adm-caps-warn');
    if (!warn || typeof ev.getModifierState !== 'function') return;
    warn.hidden = !ev.getModifierState('CapsLock');
  };
  document.addEventListener('keydown', syncCapsWarn);
  document.addEventListener('keyup', syncCapsWarn);

  // Re-fit display formulas and credit genuine block exploration when any <details> opens
  document.addEventListener('toggle', (ev) => {
    const el = ev.target;
    if (!(el instanceof HTMLDetailsElement) || !el.open) return;
    if (!isBulkDetailsToggle && el.closest('#les')) {
      const blk = el.closest('[data-blk-idx]');
      const blkIdx = blk?.dataset?.blkIdx;
      if (blkIdx) {
        send({ op: 'event', action: 'rev-toggle-block', data: { blkIdx } });
      }
    }
    requestAnimationFrame(() => {
      fitDisplayMath(el);
      setTimeout(() => { if (el.open) fitDisplayMath(el); }, 90);
    });
  }, true);

  // Barre latérale style Google Gemini :
  // 1) Tiroir coulissant mobile (popover="manual" + scroll-snap + IntersectionObserver + inert)
  // 2) Infobulle native popover="hint" sur le rail replié bureau (CSS Anchor Positioning + fallback)
  {
    const sb = document.getElementById('sidebar');
    const scroller = sb?.querySelector('.sb-scroller');
    const sheet = sb?.querySelector('.sb-sheet');
    const mobOpen = document.getElementById('sb-mob-open');
    const appMain = document.getElementById('app');
    const tipEl = document.getElementById('sb-tip');

    // --- 1. Tiroir mobile scroll-snap (Modern Web Guidance: navigation-drawer) ---
    if (sb && scroller && sheet && mobOpen) {
      const hasPopoverApi = typeof sb.showPopover === 'function';
      const isDrawerOpen = () => sb.hasAttribute('aria-modal');
      const getClosedLeft = () => (document.documentElement.dir === 'rtl' ? -scroller.offsetWidth : scroller.offsetWidth);

      const syncDrawerRole = () => {
        const toggleBtn = sb.querySelector('#sb-toggle');
        const isAr = document.documentElement.dir === 'rtl';
        if (sbDrawerMq?.matches) {
          sb.setAttribute('role', 'dialog');
          if (toggleBtn) toggleBtn.setAttribute('aria-label', isAr ? 'إغلاق القائمة' : 'Fermer le menu');
        } else {
          if (isDrawerOpen()) closeSbDrawerFn(true);
          sb.removeAttribute('role');
        }
      };

      const onDrawerOpened = () => {
        mobOpen.setAttribute('aria-expanded', 'true');
      };

      const onDrawerClosed = (restoreFocus = true) => {
        if (!isDrawerOpen()) return;
        if (hasPopoverApi) {
          try { if (sb.matches(':popover-open')) sb.hidePopover(); } catch {}
        }
        sb.classList.remove(':popover-open');
        if (appMain) appMain.inert = false;
        sb.removeAttribute('aria-modal');
        mobOpen.setAttribute('aria-expanded', 'false');
        if (restoreFocus && !document.querySelector('dialog[open]')) {
          mobOpen.focus({ preventScroll: true });
        }
      };

      const openSbDrawer = async () => {
        if (!sbDrawerMq?.matches || sb.hidden) return;
        hideSbTipFn();
        if (hasPopoverApi) {
          try { if (!sb.matches(':popover-open')) sb.showPopover(); } catch {}
        } else {
          sb.classList.add(':popover-open');
        }
        if (appMain) appMain.inert = true;
        sb.setAttribute('aria-modal', 'true');
        mobOpen.setAttribute('aria-expanded', 'true');

        if (!CSS.supports('scroll-initial-target', 'nearest')) {
          scroller.scrollTo({ left: getClosedLeft(), behavior: 'instant' });
          await new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
        }
        scroller.scrollTo({ left: 0, behavior: 'auto' });
        sb.querySelector('#sb-toggle')?.focus({ preventScroll: true });
      };

      closeSbDrawerFn = (instant = false) => {
        if (!isDrawerOpen()) return;
        if (instant || !sbDrawerMq?.matches) {
          onDrawerClosed(false);
          return;
        }
        scroller.scrollTo({ left: getClosedLeft(), behavior: 'auto' });
      };

      mobOpen.addEventListener('click', openSbDrawer);

      sb.addEventListener('click', (ev) => {
        if (!sbDrawerMq?.matches || !isDrawerOpen()) return;
        if (!sheet.contains(ev.target)) {
          closeSbDrawerFn();
        } else if (ev.target instanceof Element && ev.target.closest('a[href]')) {
          closeSbDrawerFn(true);
        }
      });

      document.addEventListener('keydown', (ev) => {
        if (ev.key === 'Escape' && sbDrawerMq?.matches && isDrawerOpen()) {
          ev.preventDefault();
          closeSbDrawerFn();
        }
      });

      const visThreshold = 1 / Math.max(window.innerWidth || 360, 1);
      if ('IntersectionObserver' in window) {
        const io = new IntersectionObserver(
          (entries) => {
            if (!sbDrawerMq?.matches || !isDrawerOpen()) return;
            const entry = entries.at(-1);
            if (!entry) return;
            if (entry.intersectionRatio < visThreshold) onDrawerClosed(true);
            else if (entry.intersectionRatio >= 0.99) onDrawerOpened();
          },
          { root: sb, threshold: [visThreshold, 1] },
        );
        io.observe(sheet);
      }

      // Fallback du fondu de fond sans scroll-driven animations
      if (!CSS.supports('animation-timeline: scroll()')) {
        scroller.addEventListener('scroll', () => {
          if (!sbDrawerMq?.matches || !sheet.offsetWidth) return;
          const ratio = Math.max(0, Math.min(1, 1 - Math.abs(scroller.scrollLeft) / sheet.offsetWidth));
          sb.style.setProperty('--drawer-backdrop', ratio.toFixed(3));
        }, { passive: true });
      }

      syncDrawerRole();
      sbDrawerMq?.addEventListener?.('change', syncDrawerRole);
    }

    // --- 2. Infobulle native popover="hint" sur le rail replié bureau ---
    if (sb && tipEl) {
      const hasNativeAnchor = CSS.supports('position-area: inline-end');
      const hasTipPopover = typeof tipEl.showPopover === 'function';
      let tipAnchor = null;

      hideSbTipFn = () => {
        if (tipAnchor) {
          tipAnchor.style.removeProperty('anchor-name');
          tipAnchor = null;
        }
        if (hasTipPopover) {
          try { if (tipEl.matches(':popover-open')) tipEl.hidePopover(); } catch {}
        }
        tipEl.classList.remove(':popover-open');
      };

      const showSbTip = (el) => {
        if (sbDrawerMq?.matches || document.documentElement.dataset.sb !== 'collapsed') {
          hideSbTipFn();
          return;
        }
        const text = el.getAttribute('data-tip') || el.getAttribute('aria-label') || '';
        if (!text) return;
        if (tipAnchor && tipAnchor !== el) tipAnchor.style.removeProperty('anchor-name');
        tipAnchor = el;
        tipEl.textContent = text;
        if (hasNativeAnchor) {
          el.style.setProperty('anchor-name', '--sb-tip-anchor');
          tipEl.style.removeProperty('top');
          tipEl.style.removeProperty('left');
          tipEl.style.removeProperty('right');
        } else {
          const r = el.getBoundingClientRect();
          const rtl = document.documentElement.dir === 'rtl';
          tipEl.style.inset = 'auto';
          tipEl.style.top = `${Math.round(r.top + r.height / 2 - 14)}px`;
          if (rtl) {
            tipEl.style.right = `${Math.round(window.innerWidth - r.left + 16)}px`;
          } else {
            tipEl.style.left = `${Math.round(r.right + 16)}px`;
          }
        }
        if (hasTipPopover) {
          try { if (!tipEl.matches(':popover-open')) tipEl.showPopover(); } catch {}
        } else {
          tipEl.classList.add(':popover-open');
        }
      };

      for (const ctrl of sb.querySelectorAll('.sb-menu-btn, .sn')) {
        ctrl.addEventListener('pointerenter', (ev) => {
          if (ev.pointerType === 'mouse') showSbTip(ctrl);
        });
        ctrl.addEventListener('focusin', () => {
          if (ctrl.matches(':focus-visible')) showSbTip(ctrl);
        });
        ctrl.addEventListener('pointerleave', hideSbTipFn);
        ctrl.addEventListener('focusout', hideSbTipFn);
      }
      sb.addEventListener('pointerleave', hideSbTipFn);
      document.addEventListener('keydown', (ev) => {
        if (ev.key === 'Escape') hideSbTipFn();
      });
    }
  }

  // Feuille d'exercice (série) : un balayage horizontal franc suit les flèches
  // ‹ › de la barre du haut. Ignoré dans une zone qui défile horizontalement
  // (formule large, tableau), sur un contrôle, ou pendant une sélection de texte.
  let exoSwipe = null;
  document.addEventListener('touchstart', (ev) => {
    exoSwipe = null;
    if (ev.touches.length !== 1) return;
    const t = ev.target;
    if (!(t instanceof Element) || !t.closest('#exo .exo-sheets')) return;
    if (!document.querySelector("#exo .exo-rail [data-swipe]")) return;
    if (t.closest('input, textarea, select, button, a, [contenteditable="true"], dialog, [popover]')) return;
    for (let el = t; el && el.id !== 'exo'; el = el.parentElement) {
      if (el.scrollWidth > el.clientWidth + 2) {
        const ox = getComputedStyle(el).overflowX;
        if (ox === 'auto' || ox === 'scroll') return;
      }
    }
    const p = ev.touches[0];
    exoSwipe = { x: p.clientX, y: p.clientY, at: Date.now() };
  }, { passive: true });
  document.addEventListener('touchcancel', () => { exoSwipe = null; }, { passive: true });
  document.addEventListener('touchend', (ev) => {
    const s = exoSwipe;
    exoSwipe = null;
    if (!s || ev.changedTouches.length !== 1) return;
    const p = ev.changedTouches[0];
    const dx = p.clientX - s.x;
    const dy = p.clientY - s.y;
    if (Date.now() - s.at > 700 || Math.abs(dx) < 72 || Math.abs(dy) > Math.abs(dx) * 0.5) return;
    const sel = window.getSelection ? String(window.getSelection() || '') : '';
    if (sel.trim()) return;
    const rtl = document.documentElement.dir === 'rtl';
    const goNext = rtl ? dx > 0 : dx < 0;
    const link = document.querySelector(`#exo .exo-rail a[data-swipe="${goNext ? 'next' : 'prev'}"]`);
    if (link instanceof HTMLElement) link.click();
  }, { passive: true });

  // Rail de série (sélecteur). Une seule valeur, --rp (position de la bille en
  // numéros), pilote la bande, la bille et la profondeur de champ (exercise.css).
  // Doigt : glissé vertical (vers le haut = exercices suivants) ou horizontal (la
  // bille suit le doigt) ; souris : glissé ou molette. Relâchée, la bille se cale
  // (avec l'élan du geste), pose une onde et ouvre l'exercice. Un appui reste un lien.
  let railDrag = null;
  let railWheel = null;
  const railOf = (groove) => {
    const nav = groove.closest('.exo-rail');
    const nums = [...groove.querySelectorAll('.exo-rail__num')];
    const ballNum = groove.querySelector('.exo-rail__ball-num');
    if (!nav || !nums.length || !ballNum) return null;
    const cur = Math.max(0, nums.findIndex((a) => a.classList.contains('is-cur')));
    const cell = nums[0].getBoundingClientRect().width || 32;
    const rtl = getComputedStyle(nav).direction === 'rtl';
    return { nav, nums, ballNum, cur, cell, rtl, pos: cur, live: cur, t: 0 };
  };
  const railPaint = (r, pos, t = performance.now()) => {
    const n = r.nums.length;
    const prev = r.pos;
    r.pos = Math.max(-0.25, Math.min(n - 0.75, pos));
    r.nav.style.setProperty('--rp', r.pos.toFixed(3));
    // La bille s'étire avec la vitesse (numéros par ms), sans dépasser 16 %.
    const dt = Math.max(8, t - r.t);
    r.t = t;
    r.nav.style.setProperty('--stretch', Math.min(0.16, (Math.abs(r.pos - prev) / dt) * 9).toFixed(3));
    const k = Math.max(0, Math.min(n - 1, Math.round(r.pos)));
    if (k === r.live) return;
    r.live = k;
    r.ballNum.textContent = r.nums[k].textContent || '';
    navigator.vibrate?.(3);
  };
  const railSettle = (r, momentum = 0) => {
    const n = r.nums.length;
    const k = Math.max(0, Math.min(n - 1, Math.round(r.pos + momentum)));
    r.nav.removeAttribute('data-drag');
    r.nav.setAttribute('data-settle', '');
    r.nav.setAttribute('data-moved', '');
    railPaint(r, k);
    r.nav.style.setProperty('--stretch', '0');
    // Onde de pose et reflet : relancés à chaque calage.
    r.nav.removeAttribute('data-land');
    void r.nav.offsetWidth;
    r.nav.setAttribute('data-land', '');
    if (k === r.cur) {
      setTimeout(() => r.nav.removeAttribute('data-settle'), 360);
      return;
    }
    // La bande est déjà calée : la page suivante ne rejoue pas son trajet.
    const href = r.nums[k].getAttribute('href') || '';
    markQuickNav();
    setTimeout(() => {
      document.documentElement.classList.add('mx-rail-settled');
      setTimeout(() => document.documentElement.classList.remove('mx-rail-settled'), 2500);
      location.hash = href;
    }, 220);
  };
  // Numéro du rail ou flèche (clavier, balayage) : navigation rapide dans la série.
  document.addEventListener('click', (ev) => {
    if (ev.target instanceof Element && ev.target.closest('#exo .exo-rail a[href]')) markQuickNav();
  }, true);
  document.addEventListener('pointerdown', (ev) => {
    if (!ev.isPrimary || ev.button !== 0 || !(ev.target instanceof Element)) return;
    const groove = ev.target.closest('#exo .exo-rail__groove');
    const r = groove && railOf(groove);
    if (!r) return;
    railDrag = { r, groove, id: ev.pointerId, x: ev.clientX, y: ev.clientY, axis: '', start: r.cur, trail: [] };
  });
  document.addEventListener('pointermove', (ev) => {
    const d = railDrag;
    if (!d || ev.pointerId !== d.id) return;
    const dx = ev.clientX - d.x;
    const dy = ev.clientY - d.y;
    if (!d.axis) {
      if (Math.hypot(dx, dy) < 6) return;
      // Axe verrouillé au premier mouvement franc ; le vertical n'existe qu'au doigt.
      d.axis = ev.pointerType === 'mouse' || Math.abs(dx) >= Math.abs(dy) ? 'x' : 'y';
      d.r.nav.setAttribute('data-drag', '');
      d.r.nav.removeAttribute('data-settle');
      try { d.groove.setPointerCapture(d.id); } catch {}
    }
    const delta = d.axis === 'x' ? (d.r.rtl ? -dx : dx) : -dy;
    railPaint(d.r, d.start + delta / d.r.cell, ev.timeStamp);
    d.trail.push([ev.timeStamp, d.r.pos]);
    if (d.trail.length > 6) d.trail.shift();
  });
  const railRelease = (ev, cancel) => {
    const d = railDrag;
    if (!d || ev.pointerId !== d.id) return;
    railDrag = null;
    if (!d.axis) return;
    // Le clic qui suit le relâchement ne doit pas ouvrir le numéro de départ.
    const stopClick = (e) => { e.preventDefault(); e.stopPropagation(); };
    document.addEventListener('click', stopClick, { capture: true, once: true });
    setTimeout(() => document.removeEventListener('click', stopClick, { capture: true }), 400);
    if (cancel) {
      railPaint(d.r, d.start);
      railSettle(d.r);
      return;
    }
    // Élan : vitesse des 100 dernières ms (numéros par ms), projetée sur 110 ms
    // (150 ms au doigt, dont le trajet est court), seulement si le doigt bougeait
    // encore au relâcher. Deux crans au plus sur une série courte, quatre sur une
    // longue (les butées « 1… » / « …n » mènent aux extrémités).
    const recent = d.trail.filter(([t]) => ev.timeStamp - t < 100);
    const [t0, p0] = recent[0] || [0, 0];
    const [t1, p1] = recent[recent.length - 1] || [0, 0];
    const v = recent.length > 1 && t1 > t0 && ev.timeStamp - t1 < 50 ? (p1 - p0) / Math.max(16, t1 - t0) : 0;
    const reach = Math.max(2, Math.min(4, Math.round(d.r.nums.length / 6)));
    const throwMs = ev.pointerType === 'mouse' ? 110 : 150;
    railSettle(d.r, Math.max(-reach, Math.min(reach, v * throwMs)));
  };
  document.addEventListener('pointerup', (ev) => railRelease(ev, false));
  document.addEventListener('pointercancel', (ev) => railRelease(ev, true));
  document.addEventListener('wheel', (ev) => {
    if (!(ev.target instanceof Element)) return;
    const groove = ev.target.closest('#exo .exo-rail__groove');
    if (!groove) return;
    ev.preventDefault();
    if (!railWheel || railWheel.groove !== groove) {
      const r = railOf(groove);
      if (!r) return;
      railWheel = { groove, r, timer: 0 };
      r.nav.setAttribute('data-drag', '');
    }
    const w = railWheel;
    const unit = ev.deltaMode === 1 ? 16 : ev.deltaMode === 2 ? 400 : 1;
    const raw = Math.abs(ev.deltaY) >= Math.abs(ev.deltaX) ? ev.deltaY : ev.deltaX * (w.r.rtl ? -1 : 1);
    railPaint(w.r, w.r.pos + (raw * unit) / (w.r.cell * 1.6), ev.timeStamp);
    clearTimeout(w.timer);
    w.timer = setTimeout(() => {
      railWheel = null;
      railSettle(w.r);
    }, 170);
  }, { passive: false });

  document.addEventListener('focusin', (ev) => {
    const el = ev.target;
    if (el instanceof HTMLTextAreaElement && el.closest('#studio-shell')) {
      lastStudioTextarea = el;
    }
  });

  document.addEventListener('mousedown', (ev) => {
    const t = ev.target;
    if (t instanceof Element && t.closest('[data-action="studio-latex-fmt"]')) {
      ev.preventDefault();
    }
  });

  document.addEventListener('input', (ev) => {
    const el = ev.target;
    if (!(el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement)) return;
    const action = el.dataset.action;
    if (!action) return;
    send({ op: 'event', action, data: { ...el.dataset }, value: el.value, checked: !!el.checked });
  });

  document.addEventListener('change', (ev) => {
    const el = ev.target;
    if (!(el instanceof Element)) return;
    if (el.id === 'inp-imp-prog' && el instanceof HTMLInputElement && el.files?.[0]) {
      const reader = new FileReader();
      reader.onload = () => send({ op: 'file-import', text: String(reader.result || '') });
      reader.readAsText(el.files[0]);
      el.value = '';
      return;
    }
    if (el.id === 'st-import-files' && el instanceof HTMLInputElement && el.files?.length) {
      readStudioImportFiles('st-import-files');
      return;
    }
    if (el.id === 'st-blk-media-file' && el instanceof HTMLInputElement && el.files?.length) {
      uploadMediaFile('st-blk-media-file', { mode: 'block-editor' }, el.dataset.folder || '');
      return;
    }
    const action = el.dataset.action;
    if (!action) return;
    if (el instanceof HTMLSelectElement) {
      send({ op: 'event', action, data: { ...el.dataset }, value: el.value });
    } else if (el instanceof HTMLInputElement && (el.type === 'checkbox' || el.type === 'radio')) {
      send({ op: 'event', action, data: { ...el.dataset }, value: el.value, checked: el.checked });
    }
  });

  document.addEventListener('submit', (ev) => {
    const form = ev.target;
    if (!(form instanceof HTMLFormElement)) return;
    const action = form.dataset.action;
    if (!action) return;
    ev.preventDefault();
    const fd = new FormData(form);
    const data = {};
    for (const [k, v] of fd.entries()) {
      const sv = typeof v === 'string' ? v : '';
      if (Object.prototype.hasOwnProperty.call(data, k)) {
        data[k] = data[k] ? `${data[k]},${sv}` : sv;
      } else {
        data[k] = sv;
      }
    }
    send({ op: 'event', action, data });
  });

  const setDlgEl = document.getElementById('set');
  // Langue, thème et couleurs s'appliquent dès le clic : « Annuler » remet ceux d'avant.
  // La croix et Échap ferment simplement, en gardant ce qui est à l'écran.
  const restoreSettingsLook = () => {
    const { lang, theme, pal } = settingsLookBefore || {};
    if (!lang) return;
    const root = document.documentElement;
    if ((root.lang || 'fr') !== lang) send({ op: 'event', action: 'set-lang', data: { lang } });
    if ((root.dataset.palette || 'quizlet') !== pal) send({ op: 'event', action: 'set-palette', data: { pal } });
    if ((root.dataset.theme || 'auto') !== theme) send({ op: 'event', action: 'set-theme', data: { theme } });
  };
  if (setDlgEl) {
    bindDialogLightDismiss(setDlgEl);
    setDlgEl.addEventListener('close', (ev) => {
      const avBtn = document.getElementById('av');
      if (avBtn) {
        avBtn.classList.remove('is-open');
        avBtn.setAttribute('aria-pressed', 'false');
        if (document.activeElement === avBtn) avBtn.blur();
      }
      const dlg = ev.target;
      const rv = dlg.returnValue;
      dlg.returnValue = '';
      if (rv === 'cancel') restoreSettingsLook();
      if (rv !== 'ok') return;
      const form = document.getElementById('sf');
      if (!form) return;
      const data = Object.fromEntries(new FormData(form).entries());
      send({ op: 'event', action: 'settings-save', data });
    });
  }

  const evalDlgEl = document.getElementById('dlg');
  if (evalDlgEl) {
    bindDialogLightDismiss(evalDlgEl, 'no');
    evalDlgEl.addEventListener('click', (ev) => {
      const btn = ev.target instanceof Element ? ev.target.closest('[data-eval-lv]') : null;
      if (!btn) return;
      const lv = btn.getAttribute('data-eval-lv');
      if (!lv) return;
      evalDlgEl.close(`save:${lv}`);
    });
    evalDlgEl.addEventListener('close', (ev) => {
      const dlg = ev.target;
      const rv = String(dlg.returnValue || '');
      dlg.returnValue = '';
      if (!rv.startsWith('save:')) return;
      const lv = rv.slice(5);
      if (!lv) return;
      send({ op: 'event', action: 'eval-save', data: { lv } });
    });
  }

  window.addEventListener('hashchange', () => {
    if (ignoreHash) return;
    send({ op: 'hashchange', hash: location.hash });
  });

  // Bouton Retour (Android, geste système, Alt+←) : un <dialog> modal ouvert se
  // ferme au lieu de quitter la page, comme une feuille native. Chaque ouverture
  // empile une entrée d'historique à URL identique (aucun hashchange) ; une
  // fermeture par l'interface la retire, sauf si l'URL a changé entre-temps.
  if (!HTMLDialogElement.prototype.showModal.__mxBack) {
    const nativeShowModal = HTMLDialogElement.prototype.showModal;
    let skipPop = 0;
    const patched = function showModal() {
      const opener = document.activeElement instanceof HTMLElement ? document.activeElement : null;
      nativeShowModal.call(this);
      const restoreFocus = () => {
        if (opener && opener.isConnected && (document.activeElement === document.body || !document.activeElement)) {
          try { opener.focus({ preventScroll: true }); } catch {}
        }
      };
      if (this.dataset.noBack === '1') {
        this.addEventListener('close', restoreFocus, { once: true });
        return;
      }
      const href = location.href;
      try { history.pushState({ mxDlg: true }, '', href); } catch {
        this.addEventListener('close', restoreFocus, { once: true });
        return;
      }
      this.addEventListener('close', () => {
        if (history.state?.mxDlg && location.href === href) {
          skipPop += 1;
          history.back();
        }
        requestAnimationFrame(restoreFocus);
      }, { once: true });
    };
    patched.__mxBack = true;
    HTMLDialogElement.prototype.showModal = patched;
    window.addEventListener('popstate', () => {
      if (skipPop > 0) { skipPop -= 1; return; }
      const open = [...document.querySelectorAll('dialog[open]')];
      const top = open[open.length - 1];
      if (!top) {
        // Entrée laissée par un dialogue fermé via une navigation : on la saute
        // pour qu'aucun appui sur Retour ne reste sans effet.
        if (history.state?.mxDlg) { skipPop += 1; history.back(); }
        return;
      }
      // Même chemin que la touche Échap : `cancel` puis `close`.
      const cancel = new Event('cancel', { cancelable: true });
      if (top.dispatchEvent(cancel)) top.close('cancel');
      else history.pushState({ mxDlg: true }, '', location.href);
    });
  }

  window.addEventListener('keydown', (ev) => {
    if (ev.defaultPrevented) return;
    const active = document.activeElement;
    if (active instanceof Element && active.classList.contains('math-blank') && (ev.key === 'Enter' || ev.key === ' ')) {
      ev.preventDefault();
      onBlankActivate(active);
      return;
    }
    const tag = active?.tagName;
    if (IS_ADMIN && (ev.ctrlKey || ev.metaKey) && (ev.key === 's' || ev.key === 'S')) {
      ev.preventDefault();
      send({
        op: 'event',
        action: 'keydown',
        data: { key: ev.key, ctrl: true, shift: ev.shiftKey },
      });
      return;
    }
    if (tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT') return;
    // Quiz, choix de la certitude : ← / → passent d'un bouton à l'autre au lieu de changer de question.
    if ((ev.key === 'ArrowLeft' || ev.key === 'ArrowRight') && active instanceof Element && active.closest('#quiz-sur')) {
      ev.preventDefault();
      const suit = (ev.key === 'ArrowRight') !== (document.documentElement.dir === 'rtl');
      const voisin = suit ? active.nextElementSibling : active.previousElementSibling;
      if (voisin instanceof HTMLButtonElement) voisin.focus();
      return;
    }
    // Exercice ou examen (thème) : ← / → suivent les mêmes liens ‹ › que le balayage.
    if ((ev.key === 'ArrowLeft' || ev.key === 'ArrowRight') && !ev.ctrlKey && !ev.metaKey && !ev.altKey && !ev.shiftKey
      && !document.querySelector('dialog[open]') && !(active instanceof Element && active.closest('[contenteditable="true"]'))) {
      const goNext = (ev.key === 'ArrowRight') !== (document.documentElement.dir === 'rtl');
      const link = document.querySelector(`#exo .exo-rail a[data-swipe="${goNext ? 'next' : 'prev'}"]`);
      if (link instanceof HTMLElement) { ev.preventDefault(); link.click(); return; }
    }
    if (ev.key === 'Escape' && !document.querySelector('dialog[open]')
      && window.innerWidth <= 1024 && !sbDrawerMq?.matches
      && document.body.dataset.hasSb !== '0'
      && document.documentElement.dataset.sb !== 'collapsed') {
      ev.preventDefault();
      send({ op: 'event', action: 'sb-toggle', data: {} });
      return;
    }
    const focusOpen = !!document.getElementById('focus-dlg')?.hasAttribute('open');
    if ((tag === 'BUTTON' || active?.getAttribute?.('role') === 'button') && (ev.key === ' ' || ev.key === 'Enter')) {
      return;
    }
    if (focusOpen && (ev.key === ' ' || ev.key === 'ArrowLeft' || ev.key === 'ArrowRight')) {
      ev.preventDefault();
    }
    if ((ev.ctrlKey || ev.metaKey) && (ev.key === 'b' || ev.key === 'B' || ev.key === 'z' || ev.key === 'Z' || ev.key === 'y' || ev.key === 'Y')) {
      ev.preventDefault();
    }
    send({
      op: 'event',
      action: 'keydown',
      data: { key: ev.key, ctrl: ev.ctrlKey || ev.metaKey, shift: ev.shiftKey },
    });
  });

  // Progression de lecture : le moteur est prévenu quand le défilement se pose (ou une fois
  // par seconde pendant une longue lecture), jamais à chaque image.
  let scrollTicking = false;
  let lecture = null, lectureTimer = 0, lectureDernier = 0;
  const envoyerLecture = () => {
    clearTimeout(lectureTimer);
    lectureTimer = 0;
    if (!lecture) return;
    const { chemin, ratio, sections } = lecture;
    lecture = null;
    lectureDernier = performance.now();
    if (chemin === location.href) send({ op: 'scroll', ratio, sections: [...sections] });
  };
  window.addEventListener('pagehide', envoyerLecture);
  window.addEventListener('scroll', () => {
    if (scrollTicking) return;
    scrollTicking = true;
    requestAnimationFrame(() => {
      scrollTicking = false;
      syncLessonScrollUI();
      const doc = document.documentElement;
      const max = doc.scrollHeight - window.innerHeight;
      const ratio = max > 0 ? Math.min(1, Math.max(0, window.scrollY / max)) : 1;
      if (lecture?.chemin !== location.href) lecture = { chemin: location.href, ratio: 0, sections: new Set() };
      lecture.ratio = Math.max(lecture.ratio, ratio);
      const lesEl = document.getElementById('les');
      if (lesEl) {
        const threshold = window.innerHeight * 0.84;
        for (const sec of lesEl.querySelectorAll('section[id^="sec-"]')) {
          const idx = Number(sec.id.slice(4));
          if (!Number.isNaN(idx) && sec.getBoundingClientRect().top <= threshold) {
            lecture.sections.add(idx);
          }
        }
      }
      if (performance.now() - lectureDernier > 1000 && lectureTimer) envoyerLecture();
      else {
        clearTimeout(lectureTimer);
        lectureTimer = setTimeout(envoyerLecture, 160);
      }
    });
  }, { passive: true });

  window.addEventListener('resize', () => {
    requestAnimationFrame(() => {
      const app = document.getElementById('app');
      if (app) fitDisplayMath(app);
      syncLessonScrollUI();
    });
  }, { passive: true });

  window.addEventListener('storage', (ev) => {
    if (ev.key && ev.key.startsWith('mathplus:')) {
      // Entrée ou sortie dans un autre onglet : celui-ci change de compte avec lui.
      if (ev.key === 'mathplus:student-user' && !IS_ADMIN) {
        studentToken = null;
        setStudentUid(storedAccount()?.uid || null);
      }
      send({ op: 'storage-sync', key: ev.key, value: ev.newValue });
    }
  });
  if (channel) {
    channel.onmessage = (ev) => {
      if (IS_ADMIN && ev.data?.type === 'admin-logout') {
        adminToken = null;
        adminTokenExpiresAt = 0;
        send({ op: 'auth-result', ok: false, error: 'Session fermée depuis un autre onglet.' });
        return;
      }
      if (ev.data?.key) send({ op: 'storage-sync', key: ev.data.key, value: ev.data.value });
    };
  }

  window.matchMedia?.('(prefers-color-scheme: dark)').addEventListener?.('change', (mq) => {
    send({ op: 'media-change', prefersDark: mq.matches });
  });

  document.addEventListener('visibilitychange', () => {
    onNudgeVisibility();
    if (document.hidden) {
      flushCloudPush({ keepalive: true });
    } else {
      markUserActivity();
      pullCloudSync({ force: false, manual: false });
    }
  });

  window.addEventListener('pagehide', () => {
    flushCloudPush({ keepalive: true });
    syncNudgePlan();
  });

  window.addEventListener('online', () => {
    if (sessionPending) checkStudentSession();
    flushCloudPush({ keepalive: false }).finally(() => pullCloudSync({ force: false, manual: false }));
  });
}

async function instantiateWasm(url) {
  const resp = await fetch(url, { priority: 'high' });
  if (!resp.ok) throw new Error(`Failed to load ${url}: ${resp.status}`);
  if (typeof WebAssembly.instantiateStreaming === 'function') {
    try {
      const { instance } = await WebAssembly.instantiateStreaming(resp.clone(), {});
      return instance;
    } catch {}
  }
  const bytes = await resp.arrayBuffer();
  const { instance } = await WebAssembly.instantiate(bytes, {});
  return instance;
}

/** Ce que l'écran d'ouverture attend vraiment, dit en une ligne. */
const ETAPES = {
  fr: { cours: 'Chargement de vos cours', page: 'Mise en page' },
  ar: { espace: 'تحضير فضائك', cours: 'تحميل دروسك', page: 'ترتيب الصفحة' },
};
function etapeOuverture(nom) {
  const label = document.querySelector('#splash-screen .mx-loader-label');
  const ar = document.documentElement.lang === 'ar';
  const texte = ETAPES[ar ? 'ar' : 'fr'][nom];
  if (!label || !texte) return;
  label.lang = ar ? 'ar' : 'fr';
  label.textContent = texte;
}

async function boot() {
  mountLoaders(document);
  etapeOuverture('espace');
  // Sonde du serveur Rust natif et compilation du moteur en parallèle : sur Vercel la sonde
  // répond « vercel » et le moteur est déjà prêt, au lieu d'attendre la sonde (jusqu'à 1,8 s)
  // avant même de commencer. Le WASM est de toute façon préchargé par index.html.
  const wasmReady = suis(instantiateWasm(WASM_URL)).then((instance) => ({ instance }), (error) => ({ error }));
  useServerEngine = await detectRemoteEngine();
  if (!useServerEngine) {
    const { instance, error } = await wasmReady;
    if (error) throw error;
    wasm = instance.exports;
    const macroRes = callWasm({ op: 'macros' });
    if (macroRes?.macros) MACROS = macroRes.macros;
  }

  const initPayload = buildInitPayload();
  const storage = initPayload.storage;
  muted = storage['mathplus:muted'] === '1';

  bindEvents();
  (window.requestIdleCallback || setTimeout)(prechauffe);
  if (!IS_ADMIN) {
    initOfflineKit({ showToast });
    initPwaDisplay({
      onInstalled: () => {
        setInstallPrompt(null);
        const isAr = document.documentElement.lang === 'ar';
        showToast(isAr ? 'تم تثبيت تطبيق Mathix' : 'Mathix installé sur votre appareil', 'ok');
      },
    });
    initAppUpdate({ view: () => (useServerEngine ? null : callWasm({ op: 'view-state' }).view || null) });
    initPointerAura();
  } else {
    setupStudioDraftBackup();
  }

  await send(initPayload);

  if (!IS_ADMIN) {
    activeStudentUid = storedAccount()?.uid || null;
    restoreOutbox();
    checkStudentSession();
    // Premier pull immédiat non bloquant + heartbeat visible-only (publications Studio en temps réel)
    (async () => {
      await pullCloudSync({ force: true, manual: false });
      startCloudHeartbeat();
    })();
  }

  if (!IS_ADMIN && location.protocol !== 'file:') {
    // Invite déjà émise pendant le chargement (gardée par index.html).
    if (window.__mxInstall) {
      setInstallPrompt(window.__mxInstall);
      setDeferredInstallPrompt(window.__mxInstall);
    }
    window.addEventListener('beforeinstallprompt', (ev) => {
      ev.preventDefault();
      window.__mxInstall = ev;
      setInstallPrompt(ev);
      setDeferredInstallPrompt(ev);
    });
    window.addEventListener('appinstalled', () => {
      window.__mxInstall = null;
      setInstallPrompt(null);
      setDeferredInstallPrompt(null);
      const isAr = document.documentElement.lang === 'ar';
      showToast(isAr ? 'تم تثبيت تطبيق Mathix' : 'Mathix installé sur votre appareil', 'ok');
    });
  }

  if (!IS_ADMIN && 'serviceWorker' in navigator && location.protocol !== 'file:') {
    navigator.serviceWorker.addEventListener('message', (ev) => {
      if (ev.data?.type === 'OPEN_HASH' && typeof ev.data.hash === 'string' && ev.data.hash.startsWith('#')) {
        if (location.hash !== ev.data.hash) {
          location.hash = ev.data.hash;
        }
      }
    });
    navigator.serviceWorker
      .register(`${ROOT_PREFIX}sw.js`, { scope: `${ROOT_PREFIX || './'}`, updateViaCache: 'none' })
      .then((reg) => reg.update().catch(() => {}))
      .catch(() => {});
    // Une fois le programme chargé : plan de rappels à jour et réveil périodique (Android).
    setTimeout(() => {
      syncNudgePlan();
      syncNudgeSchedule();
    }, 8000);
  }
}

// Sauvegarde locale automatique des brouillons Studio (IndexedDB) même si le JSON est invalide.
function setupStudioDraftBackup() {
  if (!IS_ADMIN || location.protocol === 'file:') return;
  let timer = null;
  const draftKeyFor = () => {
    const h = String(location.hash || '').replace(/^#/, '') || 'studio';
    const pathAttr = document.querySelector('[data-doc-path]')?.getAttribute('data-doc-path') || '';
    return pathAttr || h;
  };
  document.addEventListener('input', (ev) => {
    const ta = ev.target;
    if (!(ta instanceof HTMLTextAreaElement) || !ta.classList.contains('st-json-ta')) return;
    if (timer) clearTimeout(timer);
    timer = setTimeout(() => {
      let valid = true;
      try { JSON.parse(ta.value); } catch { valid = false; }
      studioDraftSave(draftKeyFor(), {
        ownerId: 'admin',
        docPath: draftKeyFor(),
        raw: ta.value,
        valid,
      }).catch(() => {});
    }, 350);
  });
  document.addEventListener('click', (ev) => {
    const btn = ev.target instanceof Element ? ev.target.closest('button') : null;
    if (!btn) return;
    const act = btn.dataset?.act || btn.getAttribute('data-st-act') || '';
    if (act === 'publish' || act === 'discard-draft') {
      studioDraftClear(draftKeyFor()).catch(() => {});
    }
  });
  window.addEventListener('hashchange', async () => {
    const key = draftKeyFor();
    const ta = document.querySelector('textarea.st-json-ta');
    if (!ta) return;
    const draft = await studioDraftLoad(key).catch(() => null);
    if (draft && draft.raw && draft.raw !== ta.value) {
      showToast('Brouillon local récupérable dans ce navigateur (JSON conservé).', 'info');
    }
  });
}

setupStudioSync();
setupAppGuide();
setupAppGuideSwipe();
boot().catch((err) => {
  console.error('[Mathix]', err);
  const label = document.querySelector('#splash-screen .mx-loader-label');
  if (label) label.textContent = 'Erreur de chargement de l’application';
});
