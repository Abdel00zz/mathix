// pwa-display.js — Mécanisme d'affichage natif avancé Android & iOS :
//   1. Détection temps réel de la plateforme (android / ios / desktop) et du mode
//      d'affichage (fullscreen / standalone / browser) sur <html data-pwa-os data-pwa-mode>.
//   2. Synchronisation dynamique de <meta name="theme-color"> avec le fond exact (--bg)
//      de la palette et du thème clair/sombre actifs (barre système Android & Dynamic Island iOS).
//   3. Gestion avancée du viewport dynamique (visualViewport → --app-vh, --kb-inset)
//      pour clavier virtuel iOS/Android sans saut de mise en page.
//   4. Mode plein écran immersif natif sur Android/tablette (navigationUI: 'hide') +
//      bouton d'installation intégré (#sb-install) et guide visuel iOS Safari (#pwa-ios-dlg),
//      automatiquement masqués dès que l'application tourne en standalone ou fullscreen.

const COPY = {
  fr: {
    installLabel: 'Installer',
    installTip: 'Installer l’application plein écran',
    fsEnter: 'Plein écran',
    fsExit: 'Quitter plein écran',
    iosTitle: 'Installer Mathix en plein écran',
    iosLead: 'Ajoutez Mathix sur votre écran d’accueil pour l’ouvrir sans barre Safari, comme une application native.',
    iosStep1: 'Touchez le bouton Partager dans la barre Safari.',
    iosStep2: 'Faites défiler puis choisissez « Sur l’écran d’accueil ».',
    iosStep3: 'Touchez « Ajouter » puis ouvrez Mathix depuis l’écran d’accueil.',
    iosClose: 'Compris',
  },
  ar: {
    installLabel: 'تثبيت',
    installTip: 'تثبيت التطبيق بملء الشاشة',
    fsEnter: 'ملء الشاشة',
    fsExit: 'إنهاء ملء الشاشة',
    iosTitle: 'تثبيت Mathix بملء الشاشة',
    iosLead: 'أضف Mathix إلى الشاشة الرئيسية لفتحه بملء الشاشة دون شريط المتصفح مثل التطبيقات الأصلية.',
    iosStep1: 'اضغط على زر المشاركة في شريط Safari.',
    iosStep2: 'مرّر للأسفل واختر «إضافة إلى الشاشة الرئيسية».',
    iosStep3: 'اضغط «إضافة» ثم افتح Mathix من الشاشة الرئيسية.',
    iosClose: 'حسناً',
  },
};

const getLang = () => (document.documentElement.lang === 'ar' ? 'ar' : 'fr');

export function detectPwaOs() {
  const ua = navigator.userAgent || '';
  if (/iphone|ipad|ipod/i.test(ua) || (ua.includes('Macintosh') && navigator.maxTouchPoints > 1)) {
    return 'ios';
  }
  if (/android/i.test(ua)) return 'android';
  return 'desktop';
}

export function isPwaInstalled() {
  return Boolean(
    window.matchMedia?.('(display-mode: fullscreen)').matches
    || window.matchMedia?.('(display-mode: standalone)').matches
    || window.navigator?.standalone === true,
  );
}

export function getDisplayMode() {
  if (document.fullscreenElement || window.matchMedia?.('(display-mode: fullscreen)').matches) {
    return 'fullscreen';
  }
  if (window.matchMedia?.('(display-mode: standalone)').matches || window.navigator?.standalone === true) {
    return 'standalone';
  }
  return 'browser';
}

let colorProbeCtx = null;
function cssColorToHex(rawColor) {
  if (!rawColor) return null;
  try {
    if (!colorProbeCtx) {
      const c = document.createElement('canvas');
      c.width = 1;
      c.height = 1;
      colorProbeCtx = c.getContext('2d', { willReadFrequently: true });
    }
    if (!colorProbeCtx) return null;
    colorProbeCtx.clearRect(0, 0, 1, 1);
    colorProbeCtx.fillStyle = '#f6f7fb';
    colorProbeCtx.fillStyle = rawColor;
    colorProbeCtx.fillRect(0, 0, 1, 1);
    const [r, g, b] = colorProbeCtx.getImageData(0, 0, 1, 1).data;
    return `#${((1 << 24) | (r << 16) | (g << 8) | b).toString(16).slice(1)}`;
  } catch {
    return null;
  }
}

let colorProbeEl = null;
function resolveTargetBgColor() {
  if (!colorProbeEl || !colorProbeEl.isConnected) {
    colorProbeEl = document.createElement('span');
    colorProbeEl.setAttribute('aria-hidden', 'true');
    colorProbeEl.style.cssText = 'position:fixed;width:0;height:0;opacity:0;pointer-events:none;transition:none!important;background-color:var(--bg);';
    document.body.appendChild(colorProbeEl);
  }
  return getComputedStyle(colorProbeEl).backgroundColor || getComputedStyle(document.documentElement).getPropertyValue('--bg').trim();
}

let lastThemeHex = '';
export function syncSystemBarTheme() {
  const targetBg = resolveTargetBgColor();
  const hex = cssColorToHex(targetBg);
  if (!hex || hex === lastThemeHex) return;
  lastThemeHex = hex;

  // Remplace les balises media statiques par une balise <meta name="theme-color"> unique et exacte
  // afin qu'Android (barre d'état + barre de gestes) et iOS (Dynamic Island) suivent instantanément
  // le thème clair/sombre et la palette sélectionnés, sans attendre la transition CSS de body.
  let live = document.getElementById('meta-theme-live');
  if (!live) {
    for (const old of document.querySelectorAll('meta[name="theme-color"]')) {
      if (old.id !== 'meta-theme-live') old.remove();
    }
    live = document.createElement('meta');
    live.id = 'meta-theme-live';
    live.name = 'theme-color';
    document.head.appendChild(live);
  }
  live.setAttribute('content', hex);
}

function syncViewportMetrics() {
  const root = document.documentElement;
  const vv = window.visualViewport;
  const vh = vv ? Math.round(vv.height) : window.innerHeight;
  const kb = vv ? Math.max(0, Math.round(window.innerHeight - vv.height - vv.offsetTop)) : 0;
  root.style.setProperty('--app-vh', `${vh}px`);
  root.style.setProperty('--kb-inset', `${kb}px`);
  root.classList.toggle('is-kb-open', kb > 110);
}

function canUseFullscreenApi() {
  if (detectPwaOs() === 'ios') return false;
  if (window.self !== window.top) return false;
  return Boolean(document.fullscreenEnabled && document.documentElement.requestFullscreen);
}

let autoFsArmed = false;
let userExitedFs = false;
let wasInFs = false;

function shouldAutoFullscreen() {
  if (!canUseFullscreenApi()) return false;
  if (userExitedFs) return false;
  if (document.fullscreenElement || window.matchMedia?.('(display-mode: fullscreen)').matches) return false;
  // Déclenchement automatique sur Android (navigateur ou PWA standalone) et sur toute PWA installée.
  return detectPwaOs() === 'android' || isPwaInstalled();
}

function isEditableTarget(target) {
  if (!(target instanceof Element)) return false;
  return Boolean(target.closest('input, textarea, select, [contenteditable="true"]'));
}

async function tryEnterAutoFullscreen() {
  if (!shouldAutoFullscreen()) return false;
  try {
    await document.documentElement.requestFullscreen({ navigationUI: 'hide' });
    return true;
  } catch {
    return false;
  }
}

let fsRequestInFlight = false;

function disarmAutoFullscreen() {
  if (!autoFsArmed) return;
  autoFsArmed = false;
  window.removeEventListener('click', onFirstGestureForFs, true);
  window.removeEventListener('touchend', onFirstGestureForFs, true);
}

function onFirstGestureForFs(ev) {
  if (!shouldAutoFullscreen()) {
    disarmAutoFullscreen();
    return;
  }
  if (fsRequestInFlight || isEditableTarget(ev.target)) return;
  fsRequestInFlight = true;
  tryEnterAutoFullscreen()
    .then((entered) => {
      if (entered) disarmAutoFullscreen();
    })
    .finally(() => {
      fsRequestInFlight = false;
    });
}

function armAutoFullscreen() {
  if (!shouldAutoFullscreen()) return;
  // Tentative directe si le contexte (WebAPK / TWA) l'autorise déjà sans geste.
  tryEnterAutoFullscreen().then((entered) => {
    if (entered || autoFsArmed || !shouldAutoFullscreen()) return;
    autoFsArmed = true;
    window.addEventListener('click', onFirstGestureForFs, { capture: true, passive: true });
    window.addEventListener('touchend', onFirstGestureForFs, { capture: true, passive: true });
  });
}

let deferredInstall = null;
let onPromptConsumed = () => {};

function openIosGuideModal() {
  let dlg = document.getElementById('pwa-ios-dlg');
  const L = COPY[getLang()];
  if (!dlg) {
    dlg = document.createElement('dialog');
    dlg.id = 'pwa-ios-dlg';
    dlg.className = 'pwa-ios-dlg';
    dlg.setAttribute('aria-labelledby', 'pwa-ios-title');
    dlg.addEventListener('click', (ev) => {
      if (ev.target === dlg) dlg.close();
    });
    document.body.appendChild(dlg);
  }
  dlg.innerHTML =
    `<div class="pwa-ios-head">` +
      `<h2 id="pwa-ios-title">${L.iosTitle}</h2>` +
      `<p class="pwa-ios-lead">${L.iosLead}</p>` +
    `</div>` +
    `<ol class="pwa-ios-steps">` +
      `<li>` +
        `<span class="pwa-ios-ico" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M12 3v12M8 7l4-4 4 4M5 12v6a3 3 0 0 0 3 3h8a3 3 0 0 0 3-3v-6"/></svg></span>` +
        `<span>${L.iosStep1}</span>` +
      `</li>` +
      `<li>` +
        `<span class="pwa-ios-ico" aria-hidden="true"><svg viewBox="0 0 24 24"><rect x="4" y="4" width="16" height="16" rx="4"/><path d="M12 8v8M8 12h8"/></svg></span>` +
        `<span>${L.iosStep2}</span>` +
      `</li>` +
      `<li>` +
        `<span class="pwa-ios-ico" aria-hidden="true"><svg viewBox="0 0 24 24"><path d="M5 12.5l4.2 4.2L19 7"/></svg></span>` +
        `<span>${L.iosStep3}</span>` +
      `</li>` +
    `</ol>` +
    `<div class="pwa-ios-actions">` +
      `<button type="button" class="btn pwa-ios-close" id="pwa-ios-close">${L.iosClose}</button>` +
    `</div>`;
  dlg.querySelector('#pwa-ios-close')?.addEventListener('click', () => dlg.close());
  if (!dlg.open) dlg.showModal();
}

export function setDeferredInstallPrompt(ev) {
  deferredInstall = ev || null;
  syncPwaChrome();
}

export function syncPwaChrome() {
  const root = document.documentElement;
  const os = detectPwaOs();
  const mode = getDisplayMode();
  const installed = isPwaInstalled();
  const L = COPY[getLang()];

  root.dataset.pwaOs = os;
  root.dataset.pwaMode = mode;

  // Bouton d'installation intégré dans la barre latérale (masqué automatiquement en mode installé)
  const installBtn = document.getElementById('sb-install');
  if (installBtn) {
    const canInstallNow = !installed && (Boolean(deferredInstall || window.__mxInstall) || os === 'ios');
    installBtn.hidden = !canInstallNow;
    installBtn.setAttribute('data-tip', L.installTip);
    installBtn.setAttribute('aria-label', L.installTip);
    const lbl = installBtn.querySelector('.sn-lbl');
    if (lbl) lbl.textContent = L.installLabel;
  }
}

export function triggerInAppInstall() {
  if (isPwaInstalled()) return;
  const ev = deferredInstall || window.__mxInstall || null;
  if (ev) {
    deferredInstall = null;
    window.__mxInstall = null;
    syncPwaChrome();
    Promise.resolve(ev.prompt?.())
      .then(() => ev.userChoice)
      .then((choice) => {
        if (choice?.outcome === 'accepted') onPromptConsumed();
      })
      .catch(() => {});
    return;
  }
  if (detectPwaOs() === 'ios') {
    openIosGuideModal();
  }
}

export function initPwaDisplay({ onInstalled } = {}) {
  if (typeof onInstalled === 'function') onPromptConsumed = onInstalled;

  // Voile supérieur translucide derrière la barre d'état iOS / Dynamic Island & Android edge-to-edge
  if (!document.getElementById('pwa-status-veil')) {
    const veil = document.createElement('div');
    veil.id = 'pwa-status-veil';
    veil.className = 'pwa-status-veil no-print';
    veil.setAttribute('aria-hidden', 'true');
    document.body.prepend(veil);
  }

  const installBtn = document.getElementById('sb-install');
  installBtn?.addEventListener('click', triggerInAppInstall);

  syncPwaChrome();
  syncViewportMetrics();
  requestAnimationFrame(syncSystemBarTheme);
  armAutoFullscreen();

  // Réagit aux changements de thème, palette, langue, mode d'affichage et clavier virtuel
  new MutationObserver(() => {
    syncPwaChrome();
    requestAnimationFrame(syncSystemBarTheme);
  }).observe(document.documentElement, {
    attributes: true,
    attributeFilter: ['data-theme', 'data-palette', 'lang', 'dir'],
  });

  for (const mqStr of ['(display-mode: fullscreen)', '(display-mode: standalone)', '(prefers-color-scheme: dark)']) {
    window.matchMedia?.(mqStr)?.addEventListener?.('change', () => {
      syncPwaChrome();
      requestAnimationFrame(syncSystemBarTheme);
    });
  }

  document.addEventListener('fullscreenchange', () => {
    const inFs = Boolean(document.fullscreenElement);
    if (inFs) {
      wasInFs = true;
      userExitedFs = false;
      disarmAutoFullscreen();
    } else if (wasInFs) {
      // L'utilisateur a volontairement quitté le plein écran : on respecte ce choix jusqu'au retour en premier plan.
      wasInFs = false;
      userExitedFs = true;
    }
    syncPwaChrome();
    syncViewportMetrics();
    requestAnimationFrame(syncSystemBarTheme);
  });

  window.visualViewport?.addEventListener('resize', syncViewportMetrics, { passive: true });
  window.visualViewport?.addEventListener('scroll', syncViewportMetrics, { passive: true });
  window.addEventListener('resize', syncViewportMetrics, { passive: true });
  window.addEventListener('orientationchange', () => {
    setTimeout(() => {
      syncViewportMetrics();
      syncSystemBarTheme();
    }, 120);
  }, { passive: true });

  document.addEventListener('visibilitychange', () => {
    if (!document.hidden) {
      userExitedFs = false;
      syncPwaChrome();
      syncViewportMetrics();
      requestAnimationFrame(syncSystemBarTheme);
      armAutoFullscreen();
    }
  });
}
