// Mise à jour silencieuse de l'application.
//
// Le Service Worker télécharge la nouvelle version en arrière-plan et l'active. La page,
// elle, tourne encore sur l'ancien programme : ce module la remplace sans rien demander,
// à un moment où l'élève ne peut pas en être gêné :
//   · application en arrière-plan depuis quelques secondes ; ou
//   · écran de repos (accueil, listes) sans aucun geste depuis quelques secondes.
// Jamais pendant une fiche, un quiz, un exercice, un examen, une connexion ou une saisie.
//
// Aucune coupure visible : l'écran affiché est gardé tel quel (`mx-resume`), index.html le
// repose avant la première image, sans écran de démarrage ; le moteur reprend l'onglet, les
// filtres et le chapitre ouverts, puis monte la vraie page au même endroit. Tout vient du
// cache : le réseau n'intervient pas, et rien n'est tenté tant que le cache est incomplet.

export const RESUME_KEY = 'mx-resume';
const TRIED_KEY = 'mx-update-tried';
const CHECK_EVERY_MS = 10 * 60 * 1000;
const CHECK_BACK_MS = 2 * 60 * 1000;
const TICK_MS = 2000;
const IDLE_MS = 6000;
const HIDDEN_MS = 4000;
const SNAPSHOT_MAX = 1_500_000;

/** Écran où l'élève travaille : la mise à jour attend qu'il en sorte.
 *  Adresses courtes (`adresse.rs`), puis anciennes adresses. */
export const isWorkRoute = (hash) =>
  /^#\/(?:connexion\b|[^/?]+\/(?:examens|problemes|olympiades|concours)\/[^/?]|[^/?]+\/[^/?]+\/(?:fiche|lecon|animation|quiz|exercices)\b)|\/(?:quiz|exercices|examen|revision|animation|concours)\//i.test(String(hash || ''));

/** Décision pure (tests/app_update.test.mjs) : peut-on remplacer la page maintenant ? */
export function canApply(s) {
  if (!s.ready || s.held || s.engaged || isWorkRoute(s.hash)) return false;
  return s.hidden ? s.hiddenMs >= HIDDEN_MS : s.idleMs >= IDLE_MS;
}

/** La page tourne-t-elle sur d'autres fichiers que ceux de la version active ? */
export function isOutdated(pageAssets, shellAssets) {
  if (!pageAssets.length || !Array.isArray(shellAssets) || !shellAssets.length) return false;
  const shell = new Set(shellAssets);
  return pageAssets.some((a) => !shell.has(a));
}

let current = null; // { version, assets } de la version active, si la page est en retard
let baseline = null; // version active quand la page s'est ouverte
let heldUntil = 0;
let lastInput = Date.now();
let hiddenAt = 0;
let applying = false;
let exportView = () => null;

/** Suspend les remplacements (fenêtre de connexion Google ouverte, par exemple). */
export function holdUpdate(ms) {
  heldUntil = Math.max(heldUntil, Date.now() + ms);
}

function pageAssets() {
  const host = document.querySelector('script[data-wasm]');
  const css = document.getElementById('link-app-css');
  if (!host || !css) return [];
  return [host.getAttribute('src'), css.getAttribute('href'), host.dataset.wasm]
    .filter((a) => a && a.includes('?v='));
}

/** Question au Service Worker actif ; `null` s'il ne répond pas (ancienne version). */
async function askSW(type) {
  const reg = await navigator.serviceWorker.getRegistration();
  const sw = reg?.active;
  if (!sw) return null;
  return new Promise((resolve) => {
    const ch = new MessageChannel();
    const timer = setTimeout(() => resolve(null), 2500);
    ch.port1.onmessage = (ev) => {
      clearTimeout(timer);
      resolve(ev.data || null);
    };
    sw.postMessage({ type }, [ch.port2]);
  });
}

function note(info, activated) {
  if (!info?.version) return;
  if (!activated && baseline === null) {
    baseline = info.version;
    return;
  }
  // Même version active qu'à l'ouverture : une page plus récente que son cache n'est pas en retard.
  if (info.version === baseline) return;
  current = isOutdated(pageAssets(), info.assets) ? info : null;
}

const typing = () => {
  const el = document.activeElement;
  return el instanceof HTMLElement && (el.isContentEditable || el.matches('input:not([type=radio],[type=checkbox],[type=button]), textarea, select'));
};

function engaged() {
  return Boolean(
    document.querySelector('dialog[open]')
    || document.querySelector('#app .mx-loader')
    || document.getElementById('splash-screen')
    || document.fullscreenElement
    || typing()
    || String(window.getSelection?.() || '')
    || [...document.querySelectorAll('video, audio')].some((m) => !m.paused)
  );
}

/** Photographie de l'écran : ce qui est affiché, où il est défilé, et l'état du moteur. */
function snapshot(version) {
  const attrs = (el) => Object.fromEntries([...el.attributes].map((a) => [a.name, a.value]));
  const app = document.getElementById('app');
  const bar = document.getElementById('sidebar');
  return JSON.stringify({
    version,
    at: Date.now(),
    hash: location.hash,
    title: document.title,
    y: Math.round(window.scrollY),
    root: attrs(document.documentElement),
    body: attrs(document.body),
    app: app?.innerHTML || '',
    bar: bar ? { attrs: attrs(bar), html: bar.innerHTML } : null,
    view: exportView(),
  });
}

async function tryApply() {
  if (!current || applying) return;
  const moment = () => canApply({
    ready: Boolean(current),
    held: Date.now() < heldUntil,
    engaged: engaged(),
    hash: location.hash,
    hidden: document.hidden,
    hiddenMs: hiddenAt ? Date.now() - hiddenAt : 0,
    idleMs: Date.now() - lastInput,
  });
  if (!moment()) return;
  applying = true;
  try {
    // Une seule tentative par version et par session : jamais de rechargement en boucle.
    if (sessionStorage.getItem(TRIED_KEY) === current.version) return;
    const info = await askSW('UPDATE_PREPARE');
    if (!info?.ready || info.version !== current.version || !moment()) return;
    const shot = snapshot(info.version);
    if (shot.length > SNAPSHOT_MAX) return;
    sessionStorage.setItem(RESUME_KEY, shot);
    sessionStorage.setItem(TRIED_KEY, info.version);
    location.reload();
  } catch {
    // Stockage plein ou refusé : la nouvelle version s'appliquera au prochain lancement.
    try { sessionStorage.removeItem(RESUME_KEY); } catch {}
  } finally {
    applying = false;
  }
}

/** `view` : renvoie l'état d'affichage du moteur, repris tel quel par la nouvelle version. */
export function initAppUpdate({ view }) {
  if (!('serviceWorker' in navigator) || location.protocol === 'file:') return;
  exportView = view;
  const sw = navigator.serviceWorker;
  const hadController = Boolean(sw.controller);

  const refresh = () => askSW('UPDATE_STATUS').then((info) => note(info, false)).catch(() => {});
  let lastCheck = Date.now();
  const check = (minGap) => {
    if (navigator.onLine === false || Date.now() - lastCheck < minGap) return;
    lastCheck = Date.now();
    sw.getRegistration().then((reg) => reg?.update()).catch(() => {});
  };

  sw.addEventListener('message', (ev) => {
    if (ev.data?.type === 'SW_ACTIVATED' && hadController) note(ev.data, true);
  });
  for (const type of ['pointerdown', 'pointermove', 'keydown', 'wheel', 'touchstart', 'touchmove', 'scroll']) {
    window.addEventListener(type, () => { lastInput = Date.now(); }, { passive: true, capture: true });
  }
  window.addEventListener('hashchange', () => { lastInput = Date.now(); });
  window.addEventListener('online', () => check(0));
  document.addEventListener('visibilitychange', () => {
    if (document.hidden) {
      hiddenAt = Date.now();
      setTimeout(tryApply, HIDDEN_MS + 100);
      return;
    }
    hiddenAt = 0;
    lastInput = Date.now();
    refresh();
    check(CHECK_BACK_MS);
  });
  setInterval(() => {
    if (!document.hidden) check(CHECK_EVERY_MS);
    tryApply();
  }, TICK_MS);
  refresh();
}

/** Coupe les animations d'entrée : l'écran repris ne rejoue pas son arrivée. */
export function settleAnimations() {
  for (const a of document.getAnimations?.() || []) {
    try { a.finish(); } catch {}
  }
}
