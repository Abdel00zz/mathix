// ── Scènes de marque animées ──────────────────────────────────────────────────
// Un seul moteur de canevas pour la page de connexion et l'écran de démarrage. Chaque scène est une abstraction
// mathématique sans symbole ni texte : on dessine des objets, pas des formules.
//   ridges   · lignes de crête de courbes de Gauss (l'une rouge, comme l'icône)
//   rings    · rosace de cercles concentriques qui respirent autour du logo
// Les couleurs sont lues sur la scène elle-même (fond, encre) et sur le α rouge du
// logo : tout reste accordé au thème clair / sombre sans table de couleurs en JS.

import { acheveJauge, acheveQalam, ATTENTE_MS, monteQalam, retireQalam, suis, suisJauge } from './qalam.js';

const TAU = Math.PI * 2;

// Générateur pseudo-aléatoire déterministe : même scène, même dessin à chaque montage.
function rng(seed) {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let x = Math.imul(s ^ (s >>> 15), 1 | s);
    x ^= x + Math.imul(x ^ (x >>> 7), 61 | x);
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}

/** @typedef {{ W: number, H: number, cx: number, cy: number, col: { bg: string, ink: string, red: string }, narrow: boolean }} Frame */

const SCENES = {
  ridges(g, S) {
    return (t) => {
      const { W, H, cx, col } = S;
      g.clearRect(0, 0, W, H);
      g.lineJoin = 'round';
      const N = S.narrow ? 13 : 17;
      const RED = N - 5;
      const step = 3;
      // Le massif garde ses proportions sous le logo ; ses lignes filent jusqu'aux bords.
      const L = Math.min(W, 2.1 * Math.min(cx, W - cx));
      for (let r = 0; r < N; r++) {
        const u = r / (N - 1);
        const yb = H * (0.3 + 0.7 * u);
        const amp = H * (0.1 + 0.17 * u);
        const mu = cx + Math.sin(t * 0.35 + r * 0.45) * L * 0.09;
        const sg = L * (0.12 + 0.04 * Math.sin(t * 0.22 + r * 0.7));
        const red = r === RED;
        const line = new Path2D();
        for (let x = -10; x <= W + 10; x += step) {
          const y = yb - amp * Math.exp(-((x - mu) ** 2) / (2 * sg * sg)) * (1 + 0.12 * Math.sin(x * 0.045 + t * 0.9 + r)) + Math.sin(x * 0.013 + r * 2 + t * 0.4) * 3;
          x === -10 ? line.moveTo(x, y) : line.lineTo(x, y);
        }
        const area = new Path2D(line);
        area.lineTo(W + 10, H + 10);
        area.lineTo(-10, H + 10);
        g.fillStyle = col.bg;
        g.fill(area);
        g.globalAlpha = red ? 1 : 0.16 + 0.46 * u;
        g.strokeStyle = red ? col.red : col.ink;
        g.lineWidth = red ? 2.2 : 1;
        // Halo de la courbe rouge : trois traits larges et pâles, sans flou à calculer.
        if (red) {
          for (const [w, o] of [[14, 0.05], [9, 0.08], [5, 0.14]]) {
            g.globalAlpha = o;
            g.lineWidth = w;
            g.stroke(line);
          }
          g.globalAlpha = 1;
          g.lineWidth = 2.2;
        }
        g.stroke(line);
        g.globalAlpha = 1;
      }
    };
  },

  rings(g, S) {
    return (t) => {
      const { W, H, cx, cy, col } = S;
      g.clearRect(0, 0, W, H);
      const maxR = Math.hypot(W, H) * 0.6;
      const gap = Math.max(24, Math.min(W, H) / 10);
      const n = Math.ceil(maxR / gap) + 1;
      const ph = (t * 0.02) % 1;
      g.strokeStyle = col.ink;
      for (let k = 0; k < n; k++) {
        const r = (k + ph) * gap;
        const fade = Math.min(1, r / (gap * 3)) * (1 - r / maxR);
        if (fade <= 0) continue;
        const major = k % 6 === 0;
        g.globalAlpha = Math.min(1, fade * (major ? 0.7 : 0.36));
        g.lineWidth = major ? 1.5 : 0.9;
        g.beginPath();
        for (let q = 0; q <= 128; q++) {
          const th = (q / 128) * TAU;
          const rr = r * (1 + 0.014 * Math.sin(6 * th + t * 0.3 + k * 0.4) + 0.009 * Math.sin(3 * th - t * 0.22));
          const px = cx + Math.cos(th) * rr, py = cy + Math.sin(th) * rr;
          q ? g.lineTo(px, py) : g.moveTo(px, py);
        }
        g.stroke();
      }
      g.globalAlpha = 1;
    };
  },

  // Harmonographe : chaque trace est la course d'un double pendule amorti ; les
  // phases glissent lentement, la figure se reforme sans jamais se répéter.
};


/**
 * Anime une scène de marque : canevas à la densité réelle de l'écran (≤ 3), couleurs
 * relues au changement de thème, une seule boucle rAF suspendue quand l'onglet est
 * caché, arrêt complet dès que la scène quitte le DOM.
 * `paint(t, layers)` reçoit pour chaque canevas sa fonction de scène.
 */
export function runScene(stage, canvases, names, paint, { onStop } = {}) {
  const reduce = matchMedia('(prefers-reduced-motion: reduce)').matches;
  const ctxs = canvases.map((c) => c.getContext('2d'));
  if (ctxs.some((c) => !c)) return () => {};
  const S = { W: 0, H: 0, D: 1, cx: 0, cy: 0, col: {}, narrow: false };
  const brand = stage.querySelector('.login-brand, .mx-loader-brand');
  const red = stage.querySelector('.mx-glyph-alpha');
  let layers = [];
  const colors = () => {
    const st = getComputedStyle(stage);
    S.col.bg = st.backgroundColor || '#eef1f8';
    S.col.ink = st.color || '#151c2b';
    S.col.red = (red && getComputedStyle(red).backgroundColor) || '#d32f2f';
  };
  const size = () => {
    S.W = stage.clientWidth;
    S.H = stage.clientHeight;
    // Densité réelle, plafonnée à 9 millions de pixels par canevas (très grands écrans).
    S.D = Math.max(1, Math.min(3, devicePixelRatio || 1, Math.sqrt(9e6 / Math.max(1, S.W * S.H))));
    // Le relief et la rosace sont centrés sur le logo, gravé dans la scène.
    const box = stage.getBoundingClientRect(), mark = brand?.getBoundingClientRect();
    S.cx = mark ? mark.left + mark.width / 2 - box.left : S.W / 2;
    S.cy = mark ? mark.top + mark.height / 2 - box.top : S.H * 0.48;
    stage.style.setProperty('--veil-x', `${Math.round(S.cx)}px`);
    stage.style.setProperty('--veil-y', `${Math.round(S.cy)}px`);
    S.narrow = S.W < 700;
    canvases.forEach((c, i) => {
      c.width = Math.max(1, Math.round(S.W * S.D));
      c.height = Math.max(1, Math.round(S.H * S.D));
      ctxs[i].setTransform(S.D, 0, 0, S.D, 0, 0);
    });
    colors();
    // Les scènes à mémoire (particules) repartent proprement à la nouvelle taille.
    layers = names.map((n, i) => (SCENES[n] || SCENES.ridges)(ctxs[i], S));
  };
  const still = () => paint(reduce ? 40 : 3, layers);
  size();

  let raf = 0;
  const ro = new ResizeObserver(() => {
    if (stage.clientWidth !== S.W || Math.abs(stage.clientHeight - S.H) > 2) {
      size();
      if (reduce) still();
    }
  });
  ro.observe(stage);
  // Polices chargées : le logo a pu bouger.
  document.fonts?.ready.then(() => { if (stage.isConnected) { size(); if (reduce) still(); } });
  const mq = matchMedia('(prefers-color-scheme: dark)');
  const onScheme = () => requestAnimationFrame(() => { size(); if (reduce) still(); });
  mq.addEventListener('change', onScheme);
  const themeObs = new MutationObserver(onScheme);
  themeObs.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme', 'data-palette'] });
  const poll = setInterval(() => { if (!stage.isConnected) stop(); }, 1000);
  function stop() {
    cancelAnimationFrame(raf);
    clearInterval(poll);
    ro.disconnect();
    themeObs.disconnect();
    mq.removeEventListener('change', onScheme);
    onStop?.();
  }
  if (reduce) {
    // Mouvement réduit : une image fixe (le champ de flux a besoin de quelques pas).
    for (let k = 0; k < (names.includes('flow') ? 90 : 1); k++) still();
    return stop;
  }
  const loop = (ms) => {
    if (!stage.isConnected) return stop();
    if (!document.hidden) paint(ms / 1000, layers);
    raf = requestAnimationFrame(loop);
  };
  raf = requestAnimationFrame(loop);
  return stop;
}

// ── Écrans de chargement ─────────────────────────────────────────────────────
// <div class="mx-loader"> : démarrage (#splash-screen, scène sur canevas) et pages
// intermédiaires rendues par le moteur pendant qu'un document arrive (assets/js/qalam.js).
// Un écran visible reste au moins ATTENTE_MS, et jusqu'à ce que la page soit prête : son
// contenu, ses polices, ses images. Sa jauge suit ce travail (assets/js/qalam.js).
// Une fiche, un quiz, un exercice : l'écran vient tout de suite. Une liste (`data-doux`)
// reste invisible pendant LOADER_DELAY_MS (CSS, même valeur) : déjà en mémoire, elle
// s'ouvre sans écran d'attente. Une page déjà ouverte se rouvre aussi sans attendre.
export const LOADER_DELAY_MS = 200;
const PRET_MAX_MS = 2500;
const retardDe = (el) => (el.hasAttribute('data-doux') ? LOADER_DELAY_MS : 0);
/** Temps qu'un écran d'attente doit encore rester affiché, mesuré depuis son montage. */
function holdLeft(el) {
  const since = Number(el.dataset.since || 0);
  const shown = performance.now() - since;
  if (since === 0) return 0; // attente déjà vécue sous l'écran d'ouverture
  const retard = retardDe(el);
  if (shown < retard) return 0;
  return Math.max(0, retard + ATTENTE_MS - shown);
}
const reducedMotion = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

/** `html[data-plein]` : une scène plein écran (connexion, attente) occupe la page. */
export function pleinEcran() {
  document.documentElement.toggleAttribute('data-plein', !!document.querySelector('#login-stage, .mx-loader:not([data-leaving])'));
}

/** Images d'une page : celles des deux premiers écrans sont prêtes avant l'ouverture, les autres suivent. */
/** Une image arrivée, ou refusée : `decode()` ne finit jamais si l'image est retirée de la page. */
export const imagePrete = (i) => new Promise((ok) => {
  i.loading = 'eager';
  if (i.complete) { ok(); return; }
  for (const t of ['load', 'error']) i.addEventListener(t, ok, { once: true });
});
export function imagesPretes(root) {
  const L = [...root.querySelectorAll('img')], haut = innerHeight * 2;
  const pres = L.filter((i) => i.getBoundingClientRect().top < haut);
  const attend = Promise.all(pres.map(imagePrete));
  attend.then(() => { for (const i of L) i.loading = 'eager'; });
  return attend;
}

export function mountLoaders(root = document, { since } = {}) {
  const splash = document.getElementById('splash-screen');
  for (const el of root.querySelectorAll?.('.mx-loader:not([data-live])') || []) {
    // Sous l'écran de démarrage, inutile d'animer une seconde scène invisible.
    if (splash && el !== splash && splash.isConnected) continue;
    el.dataset.live = '1';
    if (el !== splash) monteQalam(el, retardDe(el));
    // L'écran d'ouverture compte depuis sa première image, pas depuis l'arrivée du programme.
    const vu = el === splash ? performance.getEntriesByType('paint')[0]?.startTime || performance.now() : since ?? performance.now();
    if (el === splash) suisJauge(el, performance.timeOrigin + vu);
    el.dataset.since = String(vu);
    const cv = el.querySelector('.mx-cv');
    if (cv) runScene(el, [cv], ['ridges'], (t, [draw]) => draw(t));
  }
}

// Quand la page attendue remplace un écran de chargement, celui-ci ne disparaît pas
// d'un coup : il est sorti du flux (position fixe, inchangée) et la page est montée
// dessous. Avec `hold`, le voile reste jusqu'à sa durée minimale (holdLeft) : le
// travail lourd (rendu, formules, mesures) se fait sous l'animation, et la fin n'est
// plus qu'un fondu sur le compositeur, sans à-coup.
const held = new Set();

function liftToBody(el) {
  // moveBefore conserve les animations en cours (pas de rejeu du logo) ; sinon
  // les animations d'entrée sont figées à leur état final.
  if (typeof document.body.moveBefore === 'function') {
    try {
      document.body.moveBefore(el, null);
      return;
    } catch {}
  }
  el.dataset.snap = '1';
  document.body.append(el);
}

/** `encore` : ce qui arrive est un autre écran d'attente. Il prend la suite, jauge comprise ; rend son début. */
export function releaseLoader(target, { hold = false, pret, encore = false } = {}) {
  const el = target?.querySelector?.(':scope > .mx-loader, :scope > * > .mx-loader');
  if (!el) return;
  el.dataset.leaving = '1';
  el.removeAttribute('role');
  el.setAttribute('aria-hidden', 'true');
  liftToBody(el);
  // Pas encore visible (délai CSS non écoulé) : retiré tout de suite, sans fondu.
  const since = Number(el.dataset.since || 0);
  if (el.id !== 'splash-screen' && since > 0 && performance.now() - since < retardDe(el)) {
    retireQalam(el);
    el.remove();
    return;
  }
  const splash = el.id === 'splash-screen';
  const left = hold && !encore ? holdLeft(el) : 0;
  const entry = { timer: 0, go: null };
  entry.go = () => {
    if (!held.delete(entry)) return;
    clearTimeout(entry.timer);
    // Deux frames : la page montée dessous est peinte avant que le voile ne s'ouvre.
    requestAnimationFrame(() => requestAnimationFrame(() => {
      // Une fiche garde la même calligraphie sur son voile : elle continue dessous.
      const suite = encore || document.querySelector('.mx-voile') !== null;
      if (!suite) acheveQalam(el);
      const fin = () => { retireQalam(el); el.remove(); };
      const calme = reducedMotion();
      el.animate([{ opacity: getComputedStyle(el).opacity }, { opacity: 0 }], { duration: calme ? 0 : 260, delay: calme || suite || splash ? 0 : 160, easing: 'cubic-bezier(.4, 0, .2, 1)', fill: 'forwards' })
        .finished.then(fin, fin);
    }));
  };
  held.add(entry);
  if (encore) { entry.go(); return since; }
  // `pret(target)` : ce que la nouvelle page doit avoir avant de se montrer. Demandé dès qu'elle
  // est montée dessous, pendant l'attente ; au-delà de la durée, sans dépasser PRET_MAX_MS.
  let prete = null;
  if (pret) setTimeout(() => { prete = suis(Promise.resolve(pret(target)).catch(() => {})).then(() => acheveJauge(el)); }, 0);
  else acheveJauge(el);
  entry.timer = setTimeout(() => {
    if (!prete) { entry.go(); return; }
    Promise.race([prete, new Promise((r) => setTimeout(r, PRET_MAX_MS))]).then(entry.go, entry.go);
  }, left);
}

// Une vraie navigation ouvre tout de suite les voiles encore retenus.
export function flushHeldLoaders() {
  for (const entry of [...held]) entry.go();
}

/** Écran d'ouverture : il s'en va quand la première vraie page est prête dessous, jamais avant ATTENTE_MS. */
const OUVERTURE_MAX_MS = 10000; // connexion très lente : la page montre alors son propre écran d'attente
export function pageOuverte(app, quand = {}) {
  const attend = () => app.querySelector('.mx-loader, .qm-pied') !== null || document.documentElement.hasAttribute('data-attente') || document.querySelector('.mx-voile') !== null;
  return new Promise((ok) => {
    const vois = () => {
      if (attend() && performance.now() < OUVERTURE_MAX_MS) { setTimeout(vois, 60); return; }
      quand.page?.();
      const pretes = suis(Promise.all([imagesPretes(app), document.fonts?.ready]).catch(() => {}));
      Promise.race([pretes, new Promise((r) => setTimeout(r, PRET_MAX_MS))]).then(() => {
        quand.prete?.();
        afterLoaderHold(ok);
      });
    };
    vois();
  });
}

// Temps qu'un écran d'attente visible doit encore rester affiché (0 s'il n'y en a pas).
export function loaderHold() {
  let wait = 0;
  for (const el of document.querySelectorAll('.mx-loader[data-live]:not([data-leaving])')) {
    wait = Math.max(wait, holdLeft(el));
  }
  return wait;
}

// Exécute `fn` une fois la durée minimale de l'écran d'attente écoulée. Revérifie au
// réveil : une nouvelle navigation a pu afficher un autre écran entre-temps.
export function afterLoaderHold(fn) {
  const go = () => {
    const wait = loaderHold();
    if (wait > 0) setTimeout(go, wait);
    else fn();
  };
  go();
}
