// ── Scènes de marque animées ──────────────────────────────────────────────────
// Un seul moteur de canevas pour la page de connexion et les écrans de chargement
// (démarrage et pages intermédiaires). Chaque scène est une abstraction
// mathématique sans symbole ni texte : on dessine des objets, pas des formules.
//   ridges   · lignes de crête de courbes de Gauss (l'une rouge, comme l'icône)
//   rings    · arcs concentriques qui se lèvent sous le logo
//   orbits   · harmonographe : courbes de Lissajous amorties qui se déphasent
//   flow     · champ de vecteurs : des particules tracent ses lignes de courant
//   surface  · nappe ondulante en maillage filaire, vue en perspective
// Les couleurs sont lues sur la scène elle-même (fond, encre) et sur le α rouge du
// logo : tout reste accordé au thème clair / sombre sans table de couleurs en JS.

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

/** Même couleur, opacité nulle : un dégradé vers « transparent » passerait par le gris. */
const clear = (rgb) => (/^rgb\(/.test(rgb) ? rgb.replace('rgb(', 'rgba(').replace(')', ', 0)') : 'transparent');

/** @typedef {{ W: number, H: number, top: number, cx: number, col: { bg: string, ink: string, red: string, tint: string }, narrow: boolean }} Frame */

const SCENES = {
  // Relief de Gauss : les crêtes montent du bas de la scène et s'arrêtent sous le logo
  // (S.top), jamais derrière lui. Chaque plan couvre le précédent d'une brume qui part
  // de sa crête : la profondeur vient des couches, pas d'un flou.
  ridges(g, S) {
    return (t) => {
      const { W, H, col, top, cx } = S;
      g.clearRect(0, 0, W, H);
      const span = H - top;
      const N = Math.max(5, Math.min(15, Math.round(span / 34)));
      const freq = 0.045 * Math.min(1, 540 / W);
      const RED = Math.round((N - 1) * 0.62);
      // Le massif se tient sous le logo ; au-delà, ses lignes filent jusqu'au bord.
      const reach = Math.min(W, 2.1 * Math.min(cx, W - cx));
      g.lineJoin = 'round';
      for (let r = 0; r < N; r++) {
        const u = r / (N - 1);
        const base = top + span * (0.3 + 0.66 * u);
        // 1,06 : marge de l'ondulation du sommet ; 5 px : houle de la ligne de base.
        const amp = Math.min(span * (0.24 + 0.2 * u), (base - top - 5) / 1.06);
        const mu = cx + reach * (0.2 * Math.sin(r * 0.62 + 0.4) + 0.05 * Math.sin(t * 0.32 + r * 0.45));
        const sg = reach * (0.115 + 0.03 * Math.sin(t * 0.2 + r * 0.7));
        const red = r === RED;
        const line = new Path2D();
        for (let x = -4; x <= W + 4; x += 2) {
          const y = base - amp * Math.exp(-((x - mu) ** 2) / (2 * sg * sg)) * (1 + 0.05 * Math.sin(x * freq + t * 0.7 + r)) + Math.sin(x * 0.011 + r * 2 + t * 0.35) * 3;
          x === -4 ? line.moveTo(x, y) : line.lineTo(x, y);
        }
        const area = new Path2D(line);
        area.lineTo(W + 4, H + 4);
        area.lineTo(-4, H + 4);
        g.fillStyle = col.bg;
        g.fill(area);
        const mist = g.createLinearGradient(0, base - amp, 0, base + span * 0.12);
        mist.addColorStop(0, red ? col.red : col.tint);
        mist.addColorStop(1, clear(red ? col.red : col.tint));
        g.globalAlpha = red ? 0.13 : 0.05 + 0.1 * u;
        g.fillStyle = mist;
        g.fill(area);
        g.globalAlpha = red ? 1 : 0.2 + 0.42 * u;
        g.strokeStyle = red ? col.red : col.ink;
        g.lineWidth = red ? 2 : 1;
        g.stroke(line);
        g.globalAlpha = 1;
      }
    };
  },

  // Rosace d'inscription : arcs concentriques qui se lèvent du bas, eux aussi sous le logo.
  rings(g, S) {
    return (t) => {
      const { W, H, col, top, cx } = S;
      g.clearRect(0, 0, W, H);
      const cy = H * 1.04;
      const maxR = cy - top;
      const gap = Math.max(16, maxR / 13);
      const n = Math.ceil(maxR / gap) + 1;
      const ph = (t * 0.03) % 1;
      const turn = Math.floor(t * 0.03);
      for (let k = 0; k < n; k++) {
        const r = (k + ph) * gap;
        const fade = Math.min(1, r / (gap * 2)) * Math.min(1, (1 - r / maxR) * 3.2);
        if (fade <= 0) continue;
        const id = (((k - turn) % 7) + 7) % 7;
        const red = id === 3;
        g.globalAlpha = fade * (red ? 0.95 : 0.46);
        g.strokeStyle = red ? col.red : col.ink;
        g.lineWidth = red ? 2 : 1;
        g.beginPath();
        for (let q = 0; q <= 180; q++) {
          const th = Math.PI * (1 + q / 180);
          const rr = r * (1 + 0.012 * Math.sin(6 * th + t * 0.3 + (k - turn) * 0.4));
          const px = cx + Math.cos(th) * rr * Math.max(1, (Math.min(cx, W - cx) * 1.72) / H), py = cy + Math.sin(th) * rr;
          q ? g.lineTo(px, py) : g.moveTo(px, py);
        }
        g.stroke();
      }
      g.globalAlpha = 1;
    };
  },

  // Harmonographe : chaque trace est la course d'un double pendule amorti ; les
  // phases glissent lentement, la figure se reforme sans jamais se répéter.
  orbits(g, S) {
    const R = rng(7);
    const traces = Array.from({ length: 6 }, (_, i) => ({
      fx: 2 + Math.floor(R() * 3),
      fy: 3 + Math.floor(R() * 3),
      dp: 0.01 + R() * 0.02,
      ph: R() * TAU,
      damp: 0.0016 + R() * 0.0012,
      sc: 0.78 + i * 0.07,
      red: i === 3,
    }));
    return (t) => {
      const { W, H, col } = S;
      g.clearRect(0, 0, W, H);
      const cx = W / 2, cy = H * 0.5;
      const A = Math.min(W * 0.46, H * 0.62);
      const B = Math.min(H * 0.4, W * 0.36);
      const n = S.narrow ? 700 : 1100;
      for (const o of traces) {
        const p1 = o.ph + t * o.dp * 6;
        const p2 = o.ph * 0.5 - t * o.dp * 4;
        g.beginPath();
        for (let i = 0; i <= n; i++) {
          const s = (i / n) * 60;
          const e = Math.exp(-o.damp * i * 1.2);
          const x = cx + A * o.sc * e * (Math.sin(o.fx * s * 0.18 + p1) * 0.82 + 0.18 * Math.sin(s * 0.09 + p2));
          const y = cy + B * o.sc * e * Math.sin(o.fy * s * 0.18 + p2);
          i ? g.lineTo(x, y) : g.moveTo(x, y);
        }
        g.globalAlpha = o.red ? 0.95 : 0.22;
        g.strokeStyle = o.red ? col.red : col.ink;
        g.lineWidth = o.red ? 1.6 : 0.9;
        g.shadowColor = o.red ? col.red : 'transparent';
        g.shadowBlur = o.red ? 10 : 0;
        g.stroke();
      }
      g.shadowBlur = 0;
      g.globalAlpha = 1;
    };
  },

  // Champ de vecteurs : des particules suivent un champ lisse qui tourne doucement ;
  // la traînée s'efface d'elle-même (voile de fond à chaque image).
  flow(g, S) {
    const R = rng(11);
    const count = Math.min(S.narrow ? 420 : 900, Math.round((S.W * S.H) / 1500));
    const ps = Array.from({ length: count }, (_, i) => ({ x: R() * S.W, y: R() * S.H, life: R() * 200, red: i % 37 === 0 }));
    const field = (x, y, t) => {
      const k = 0.0042;
      return (
        Math.sin(x * k + t * 0.07) * Math.cos(y * k * 1.3 - t * 0.05) * 2.2 +
        Math.sin((x + y) * k * 0.6 + t * 0.03) * 1.1
      );
    };
    return (t) => {
      const { W, H, col } = S;
      // Traînées estompées vers la transparence (et non vers la couleur du fond) :
      // l'arrondi 8 bits laisserait sinon un voile teinté, décalé du vrai fond.
      g.globalCompositeOperation = 'destination-out';
      g.globalAlpha = 0.075;
      g.fillRect(0, 0, W, H);
      g.globalCompositeOperation = 'source-over';
      g.lineCap = 'round';
      for (const p of ps) {
        const a = field(p.x, p.y, t);
        const nx = p.x + Math.cos(a) * 1.4;
        const ny = p.y + Math.sin(a) * 1.4;
        g.globalAlpha = p.red ? 0.9 : 0.34;
        g.strokeStyle = p.red ? col.red : col.ink;
        g.lineWidth = p.red ? 1.5 : 0.8;
        g.beginPath();
        g.moveTo(p.x, p.y);
        g.lineTo(nx, ny);
        g.stroke();
        p.x = nx;
        p.y = ny;
        if (--p.life < 0 || nx < -4 || ny < -4 || nx > W + 4 || ny > H + 4) {
          p.x = R() * W;
          p.y = R() * H;
          p.life = 120 + R() * 220;
        }
      }
      g.globalAlpha = 1;
    };
  },

  // Nappe ondulante : z = onde radiale amortie + houle croisée, projetée en
  // perspective ; une ligne du maillage est tracée en rouge.
  surface(g, S) {
    return (t) => {
      const { W, H, col } = S;
      g.clearRect(0, 0, W, H);
      const nx = S.narrow ? 26 : 38;
      const nz = S.narrow ? 18 : 24;
      const span = 1.25;
      // Écran étroit (portrait) : caméra plus haute et focale élargie pour que la
      // nappe occupe la hauteur au lieu d'un bandeau.
      const camY = S.narrow ? 1.7 : 0.95, camZ = 2.6;
      const f = S.narrow ? W * 0.95 : Math.min(W, H * 1.4) * 0.62;
      const cx = W / 2, cy = H * (S.narrow ? 0.34 : 0.36);
      const P = [];
      for (let j = 0; j < nz; j++) {
        const row = [];
        const z = (j / (nz - 1) - 0.5) * 2 * span;
        for (let i = 0; i < nx; i++) {
          const x = (i / (nx - 1) - 0.5) * 2 * span * 1.5;
          const d = Math.hypot(x * 0.8, z);
          const y = 0.22 * Math.cos(d * 4.2 - t * 0.9) * Math.exp(-d * 0.55) + 0.05 * Math.sin(x * 2.4 + t * 0.5) * Math.cos(z * 2.1 - t * 0.35);
          const dz = z + camZ;
          row.push([cx + (x * f) / dz, cy + ((camY - y) * f) / dz - f * 0.18, dz]);
        }
        P.push(row);
      }
      const depth = (dz) => Math.max(0, Math.min(1, (camZ + span - dz) / (2 * span)));
      const RED = Math.round(nz * 0.42);
      g.lineWidth = 0.9;
      g.strokeStyle = col.ink;
      for (let j = 0; j < nz; j++) {
        if (j === RED) continue;
        g.globalAlpha = 0.1 + 0.42 * (1 - depth(P[j][0][2]));
        g.beginPath();
        P[j].forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
        g.stroke();
      }
      for (let i = 0; i < nx; i++) {
        g.globalAlpha = 0.16;
        g.beginPath();
        for (let j = 0; j < nz; j++) {
          const [x, y] = P[j][i];
          j ? g.lineTo(x, y) : g.moveTo(x, y);
        }
        g.stroke();
      }
      g.globalAlpha = 1;
      g.strokeStyle = col.red;
      g.lineWidth = 2;
      g.shadowColor = col.red;
      g.shadowBlur = 10;
      g.beginPath();
      P[RED].forEach(([x, y], i) => (i ? g.lineTo(x, y) : g.moveTo(x, y)));
      g.stroke();
      g.shadowBlur = 0;
    };
  },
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
  const S = { W: 0, H: 0, D: 1, top: 0, cx: 0, col: {}, narrow: false };
  const brand = stage.querySelector('.login-brand, .mx-loader-brand');
  const red = stage.querySelector('.mx-glyph-alpha');
  let layers = [];
  const colors = () => {
    const st = getComputedStyle(stage);
    S.col.bg = st.backgroundColor || '#eef1f8';
    S.col.ink = st.color || '#151c2b';
    // Teinte des brumes : portée par le canevas, donc déjà résolue pour le thème courant.
    S.col.tint = getComputedStyle(canvases[0]).color || S.col.ink;
    S.col.red = (red && getComputedStyle(red).backgroundColor) || '#d32f2f';
  };
  const size = () => {
    S.W = stage.clientWidth;
    S.H = stage.clientHeight;
    // Densité réelle, plafonnée à 9 millions de pixels par canevas (très grands écrans).
    S.D = Math.max(1, Math.min(3, devicePixelRatio || 1, Math.sqrt(9e6 / Math.max(1, S.W * S.H))));
    // Bas du logo : les courbes commencent en dessous.
    const box = stage.getBoundingClientRect(), mark = brand?.getBoundingClientRect();
    const low = mark ? mark.bottom - box.top : S.H * 0.4;
    S.cx = mark ? mark.left + mark.width / 2 - box.left : S.W / 2;
    S.top = Math.min(S.H * 0.82, low + Math.max(12, S.H * 0.035));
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
  // Polices chargées : le bas du logo a pu bouger.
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
// <div class="mx-loader" data-scene="…"> : démarrage (#splash-screen) et pages
// intermédiaires rendues par le moteur pendant qu'un document arrive.
// L'écran de démarrage reste au moins SPLASH_MIN_MS : le logo a le temps de s'écrire.
// Une page intermédiaire, elle, ne doit pas ralentir la navigation : elle reste
// invisible pendant LOADER_DELAY_MS (CSS, même valeur) et, si le document arrive
// avant, elle disparaît sans avoir été vue. Une fois visible, elle reste au moins
// LOADER_SHOW_MS pour ne pas clignoter.
export const SPLASH_MIN_MS = 2200;
export const LOADER_DELAY_MS = 200;
export const LOADER_SHOW_MS = 480;
/** Temps qu'un écran d'attente doit encore rester affiché, mesuré depuis son montage. */
function holdLeft(el) {
  const since = Number(el.dataset.since || 0);
  const shown = performance.now() - since;
  if (el.id === 'splash-screen' || since === 0) return Math.max(0, SPLASH_MIN_MS - shown);
  if (shown < LOADER_DELAY_MS) return 0;
  return Math.max(0, LOADER_DELAY_MS + LOADER_SHOW_MS - shown);
}
const reducedMotion = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

export function mountLoaders(root = document, { since } = {}) {
  const splash = document.getElementById('splash-screen');
  for (const el of root.querySelectorAll?.('.mx-loader:not([data-live])') || []) {
    // Sous l'écran de démarrage, inutile d'animer une seconde scène invisible.
    if (splash && el !== splash && splash.isConnected) continue;
    const cv = el.querySelector('.mx-cv');
    if (!cv) continue;
    el.dataset.live = '1';
    // Le démarrage compte depuis l'ouverture de la page.
    el.dataset.since = String(el === splash ? 0 : since ?? performance.now());
    const name = SCENES[el.dataset.scene] ? el.dataset.scene : 'ridges';
    runScene(el, [cv], [name], (t, [draw]) => draw(t));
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

export function releaseLoader(target, { hold = false } = {}) {
  const el = target?.querySelector?.(':scope > .mx-loader, :scope > * > .mx-loader');
  if (!el || reducedMotion()) return;
  el.dataset.leaving = '1';
  el.removeAttribute('role');
  el.setAttribute('aria-hidden', 'true');
  liftToBody(el);
  // Pas encore visible (délai CSS non écoulé) : retiré tout de suite, sans fondu.
  const since = Number(el.dataset.since || 0);
  if (el.id !== 'splash-screen' && since > 0 && performance.now() - since < LOADER_DELAY_MS) {
    el.remove();
    return;
  }
  const left = hold ? holdLeft(el) : 0;
  const entry = { timer: 0, go: null };
  entry.go = () => {
    if (!held.delete(entry)) return;
    clearTimeout(entry.timer);
    // Deux frames : la page montée dessous est peinte avant que le voile ne s'ouvre.
    requestAnimationFrame(() => requestAnimationFrame(() => {
      el.animate([{ opacity: getComputedStyle(el).opacity }, { opacity: 0 }], { duration: 220, easing: 'cubic-bezier(.4, 0, .2, 1)', fill: 'forwards' })
        .finished.then(() => el.remove(), () => el.remove());
    }));
  };
  held.add(entry);
  entry.timer = setTimeout(entry.go, left);
}

// Une vraie navigation ouvre tout de suite les voiles encore retenus.
export function flushHeldLoaders() {
  for (const entry of [...held]) entry.go();
}

// Temps qu'un écran d'attente visible doit encore rester affiché (0 s'il n'y en a pas).
export function loaderHold() {
  if (reducedMotion()) return 0;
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
