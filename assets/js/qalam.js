// Écrans d'attente « Qalam » : monte la calligraphie, la prolonge d'un écran à l'autre,
// l'achève quand la page est prête. Dessin : assets/js/qalam-encre.js. Style : assets/css/qalam.css.
/* global __QALAM__ */
const SOURCE = typeof __QALAM__ === 'string' ? __QALAM__ : '/assets/js/qalam-encre.js';
const calme = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const horloge = () => performance.timeOrigin + performance.now();

let plume = null; // promesse : un fil prêt, ou null s'il n'est pas disponible
function filPret() {
  plume ??= new Promise((ok) => {
    if (typeof HTMLCanvasElement.prototype.transferControlToOffscreen !== 'function') { ok(null); return; }
    try {
      const fil = new Worker(SOURCE, { type: 'module' });
      fil.onmessage = () => ok(fil);
      fil.onerror = () => { fil.terminate(); ok(null); };
    } catch { ok(null); }
  });
  return plume;
}

/** À lancer dans un moment libre : le premier écran d'attente n'aura rien à charger. */
export function prechauffe() {
  filPret();
  for (const f of ['italic 16px Qalam', '16px Qalam', '16px "Qalam Source"']) document.fonts?.load(f, 'Say').catch(() => {});
  document.fonts?.load('16px "Qalam Maghribi"', 'جار').catch(() => {});
}

let suite = 0; // les écrans d'une même attente partagent leur début
let debut = 0;
let vuJusqua = 0;
const scenes = new WeakMap();

/** Un écran d'attente en remplace un autre : la plume continue où elle en était. */
export function monteQalam(root, retard = 0) {
  const el = root.matches?.('.mx-qalam') ? root : root.querySelector?.('.mx-qalam');
  if (!el || scenes.has(el)) return;
  const encore = [...document.querySelectorAll('.mx-qalam')].some((x) => x !== el && scenes.has(x));
  if (!encore && horloge() - vuJusqua > 400) debut = horloge() + retard;
  const passe = horloge() - debut;
  for (const a of el.getAnimations?.({ subtree: true }) || []) {
    // Les boucles partent toutes de l'origine des temps ; une entrée déjà jouée ne se rejoue pas.
    if (a.effect?.getTiming().iterations === Infinity) a.startTime = 0;
    else if (passe > 0) a.currentTime = passe;
  }
  const toile = el.querySelector('canvas');
  const etroit = el.dataset.q === 'zumar' && getComputedStyle(el).getPropertyValue('--qm-etroit').trim() === '1';
  const [r, g, b] = getComputedStyle(toile).color.match(/[\d.]+/g).map(Number);
  const choix = { nom: el.dataset.q + (etroit ? '-tel' : ''), sombre: r + g + b > 380, calme: calme() };
  const dpr = Math.min(devicePixelRatio || 1, 2.5);
  toile.width = Math.round(toile.clientWidth * dpr);
  toile.height = Math.round(toile.clientHeight * dpr);
  if (!toile.width || !toile.height) return;
  const id = ++suite, depart = debut;
  const scene = { ordre: null, envoie: null, dit(ordre) { this.ordre = ordre; this.envoie?.(ordre); } };
  scenes.set(el, scene);
  filPret().then(async (fil) => {
    if (scene.ordre === 'arrete') return;
    if (fil) {
      const off = toile.transferControlToOffscreen();
      fil.postMessage({ id, toile: off, debut: depart, ...choix }, [off]);
      scene.envoie = (ordre) => fil.postMessage({ id, ordre });
    } else {
      const { ecris } = await import(SOURCE);
      const dessin = ecris(toile, choix, () => horloge() - depart);
      scene.envoie = (ordre) => dessin[ordre]();
    }
    if (scene.ordre) scene.envoie(scene.ordre);
  }).catch((err) => console.warn('[Mathix] calligraphie', err));
}

/** Temps écoulé depuis le début de l'attente en cours. */
export const attenteDepuis = () => horloge() - debut;

/** La page est prête : la plume termine d'un trait et les sept tesselles se remplissent. */
export function acheveQalam(root) {
  const el = root.querySelector?.('.mx-qalam');
  if (!el) return;
  scenes.get(el)?.dit('acheve');
  avanceQalam(root, 1);
}

/** L'écran s'en va. */
export function retireQalam(root) {
  const el = root.querySelector?.('.mx-qalam');
  if (el) scenes.get(el)?.dit('arrete');
  vuJusqua = horloge();
}

/** Avancement réel, de 0 à 1 : les tesselles se remplissent dans le sens de l'écriture arabe. */
export function avanceQalam(root, part) {
  const jauge = root.querySelector?.('.qm-jauge');
  if (!jauge) return;
  jauge.dataset.reel = '';
  [...jauge.children].forEach((c, k) => c.style.setProperty('--part', String(Math.max(0, Math.min(1, part * 7 - k)))));
}
