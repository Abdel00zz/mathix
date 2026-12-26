// Écrans d'attente « Qalam » : monte la calligraphie, la prolonge d'un écran à l'autre,
// l'achève quand la page est prête. Dessin : assets/js/qalam-encre.js. Style : assets/css/qalam.css.
// Textes, dans l'ordre où ils passent : assets/js/qalam-versets.json (dessinés par scripts/qalam.mjs).
import VERSETS from './qalam-versets.json' with { type: 'json' };
/* global __QALAM__ */
const SOURCE = typeof __QALAM__ === 'string' ? __QALAM__ : '/assets/js/qalam-encre.js';
const calme = () => matchMedia('(prefers-reduced-motion: reduce)').matches;
const horloge = () => performance.timeOrigin + performance.now();

/** Un écran d'attente visible reste au moins ce temps : le verset s'écrit, puis se lit. */
export const ATTENTE_MS = 3500;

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

// ── Le verset : un autre à chaque attente ; tous passent avant que le premier ne revienne ──
const RANG = 'mathplus:verset';
let rang = -1;
export function passeVerset(pas = 1) {
  try { rang = Number.parseInt(localStorage.getItem(RANG) ?? rang, 10); } catch { /* stockage refusé : la suite tient le temps de la visite */ }
  rang = ((rang >= 0 ? rang : -1) + pas + VERSETS.length) % VERSETS.length;
  try { localStorage.setItem(RANG, String(rang)); } catch { /* idem */ }
  return VERSETS[rang].nom;
}

/** Écrit le verset du moment dans un écran : sa taille, sa traduction, sa source. Rend le nom du dessin. */
function poseVerset(el) {
  if (rang < 0) passeVerset();
  const v = VERSETS[rang], etroit = v.boiteTel && getComputedStyle(el).getPropertyValue('--qm-etroit').trim() === '1';
  const [large, haut] = etroit ? v.boiteTel : v.boite;
  el.dataset.q = v.nom;
  el.style.setProperty('--qm-rapport', (large / haut).toFixed(4));
  el.style.setProperty('--qm-ampleur', (large / AMPLEUR).toFixed(4));
  const mot = (nom, texte) => Object.assign(document.createElement(nom), { textContent: texte });
  el.querySelector('.qm-sens').replaceChildren(v.avant || '', mot('em', v.sens));
  el.querySelector('.qm-source').replaceChildren(...v.source.flatMap((s, k) => (k ? [mot('i', ''), mot('span', s)] : [mot('span', s)])));
  return v.nom + (etroit ? '-tel' : '');
}
const AMPLEUR = 2515; // hauteur du premier dessin : un verset court n'est pas écrit plus gros que lui

let suite = 0; // les écrans d'une même attente partagent leur début
let debut = 0;
let vuJusqua = 0;
const scenes = new WeakMap();

/** Un écran d'attente en remplace un autre : la plume continue où elle en était. */
export function monteQalam(root, retard = 0) {
  const el = root.matches?.('.mx-qalam') ? root : root.querySelector?.('.mx-qalam');
  if (!el || scenes.has(el)) return;
  const encore = [...document.querySelectorAll('.mx-qalam')].some((x) => x !== el && scenes.has(x));
  // Sous l'écran d'ouverture, l'attente a déjà commencé.
  if (!document.getElementById('splash-screen') && !encore && horloge() - vuJusqua > 400) {
    debut = horloge() + retard;
    montre = 0;
    passeVerset();
  }
  const nom = poseVerset(el);
  suisJauge(el);
  const passe = horloge() - debut;
  for (const a of el.getAnimations?.({ subtree: true }) || []) {
    // Les boucles partent toutes de l'origine des temps ; une entrée déjà jouée ne se rejoue pas.
    if (a.effect?.getTiming().iterations === Infinity) a.startTime = 0;
    else if (passe > 0) a.currentTime = passe;
  }
  const toile = el.querySelector('canvas');
  const [r, g, b] = getComputedStyle(toile).color.match(/[\d.]+/g).map(Number);
  const choix = { nom, sombre: r + g + b > 380, calme: calme() };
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
  acheveJauge(root);
}

/** L'écran s'en va. */
export function retireQalam(root) {
  const el = root.querySelector?.('.mx-qalam');
  if (el) scenes.get(el)?.dit('arrete');
  if (el && horloge() < debut) { passeVerset(-1); return; } // jamais montré : son verset passera la prochaine fois
  vuJusqua = horloge();
}

// ── La jauge : sept tesselles, remplies dans le sens de l'écriture arabe ──
// Elle suit le travail réel (documents, polices, images, figures) et ne va jamais plus vite que
// la durée de l'écran : pleine, elle annonce toujours la page.
let prevus = 0;
let finis = 0;
let montre = 0; // part déjà montrée pendant cette attente : d'un écran à l'autre, elle ne recule pas
const jauges = new WeakMap();
const jaugeDe = (root) => (root.matches?.('.qm-jauge') ? root : root.querySelector?.('.qm-jauge'));

/** Un chargement dont la page a besoin : il compte dans la jauge. */
export function suis(promesse) {
  prevus++;
  const fini = () => { finis++; };
  promesse.then(fini, fini);
  return promesse;
}

/** Sous la jauge : ce qui se charge, la part réelle, puis la fin. */
const LONG_MS = 12000;
function ditEtat(jauge) {
  const pied = jauge.closest?.('.qm-pied'), quoi = pied?.querySelector('.qm-quoi');
  if (!quoi) return;
  const [nom, part] = quoi.children, texte = `${Math.round(montre * 100)} %`;
  if (part.textContent !== texte) part.textContent = texte;
  if (montre >= 1) pied.querySelector('.qm-etat').textContent = 'اكتمل التحميل';
  else if (attenteDepuis() > LONG_MS && !('long' in quoi.dataset)) {
    quoi.dataset.long = '';
    nom.textContent = 'Encore un instant…';
  }
}

function peinsJauge(jauge) {
  ditEtat(jauge);
  const ici = Math.min(6, Math.floor(montre * 7));
  [...jauge.children].forEach((c, k) => {
    c.style.setProperty('--part', String(Math.max(0, Math.min(1, montre * 7 - k))));
    c.toggleAttribute('data-ici', k === ici && montre < 1);
  });
}

/** Suit l'attente en cours. Sans `avanceQalam`, la part réelle est celle des chargements suivis. */
export function suisJauge(root, depuis = null) {
  const jauge = jaugeDe(root);
  if (!jauge || jauges.has(jauge)) return;
  if (depuis !== null) debut = depuis;
  const etat = { avant: finis, part: null };
  jauges.set(jauge, etat);
  jauge.dataset.reel = '';
  const pas = () => {
    if (!jauge.isConnected) return;
    // Il reste toujours la page elle-même : la dernière part vient avec `acheveJauge`.
    const reel = etat.part ?? (finis - etat.avant) / (prevus - etat.avant + 1);
    montre = Math.max(montre, Math.min(reel, attenteDepuis() / ATTENTE_MS));
    peinsJauge(jauge);
    if (montre < 1) setTimeout(pas, 90);
  };
  pas();
}

/** Avancement réel, de 0 à 1, quand la page le connaît elle-même (une fiche et ses figures). */
export function avanceQalam(root, part) {
  const jauge = jaugeDe(root);
  if (!jauge) return;
  suisJauge(jauge);
  jauges.get(jauge).part = part;
}

/** Tout est prêt : la jauge finit de se remplir, au rythme de ce qui reste d'attente. */
export function acheveJauge(root) {
  avanceQalam(root, 1);
}
