/* L'arrivée d'une définition, d'une propriété, d'un « Attention », d'un énoncé. Un seul ordre, toujours le même : la caméra laisse la place,
   l'annonce paraît, le trait part d'elle par ses deux côtés et se referme, la phrase se lit idée par idée, le mot clé rougit, la formule vient
   en dernier. Tout est en délais depuis le début de la phrase : reprendre au milieu montre l'état exact de cet instant, et une pause
   laisse le geste finir, pour que l'élève puisse lire. */
import { calme } from './outils.mjs';

const DOUX = 'cubic-bezier(.22,.7,.2,1)', TRAIT = 'cubic-bezier(.5,.04,.16,1)';
/** Le contour d'un cadre : deux moitiés qui partent de l'annonce, et la lumière qui marche devant chacune. */
export const CONTOUR = `<i class="nappe"></i><svg aria-hidden="true">${['trait', 'trait', 'pointe', 'pointe'].map(c => `<rect class="${c}" pathLength="1"/>`).join('')}</svg>`;

/** Fait paraître `b`, déjà en place. genre : celui de la phrase ; attend : ms laissées à la caméra ; ecoule : ms depuis le début de la phrase ;
    duree : ms que dure la phrase. Rend la durée du geste, en ms. */
export function expose(b, { genre = '', attend = 0, ecoule = 0, duree = Infinity } = {}) {
  if (calme()) return 0;
  const L = [], joue = (e, images, delay, duration, easing = DOUX, plus) => { if (e) L.push([e, images, { delay, duration, easing, fill: 'backwards', ...plus }]); };
  const q = s => b.querySelector(s), Q = s => [...b.querySelectorAll(s)];
  const lent = genre === 'attention' ? 1.25 : 1, badge = q('.badge'), cadre = q('.cadre'), flou = (y, f) => [{ opacity: 0, transform: `translateY(${y})`, filter: `blur(${f}px)` }, { opacity: 1, transform: 'none', filter: 'blur(0)' }];
  let t = attend;
  if (badge) {
    joue(badge, flou('.55rem', 6), t, 780 * lent);
    // Une mise en garde respire deux fois, puis se calme.
    if (genre === 'attention') joue(badge, [{ opacity: .75, transform: 'scale(1)' }, { opacity: 0, transform: 'scale(1.24,1.7)' }], t + 620, 1500, 'cubic-bezier(.2,.6,.3,1)', { iterations: 2, pseudoElement: '::after', fill: 'none' });
    t += 300 * lent;
  }
  if (cadre) {
    const [a, z, pa, pz] = cadre.querySelectorAll('rect'), d = 1650;
    joue(cadre.querySelector('.nappe'), [{ opacity: 0 }, { opacity: 1 }], t + 120, 1500, 'ease-out');
    joue(a, [{ strokeDashoffset: 1 }, { strokeDashoffset: .5 }], t, d, TRAIT); joue(z, [{ strokeDashoffset: -1 }, { strokeDashoffset: -.5 }], t, d, TRAIT);
    joue(pa, [{ strokeDashoffset: .03, opacity: 0 }, { opacity: 1, offset: .12 }, { opacity: 1, offset: .8 }, { strokeDashoffset: -.47, opacity: 0 }], t, d, TRAIT);
    joue(pz, [{ strokeDashoffset: -1, opacity: 0 }, { opacity: 1, offset: .12 }, { opacity: 1, offset: .8 }, { strokeDashoffset: -.5, opacity: 0 }], t, d, TRAIT);
    t += 460;
  }
  // La phrase se lit : chaque idée attend le temps qu'il faut pour dire la précédente, sans dépasser la moitié de la phrase.
  const G = Q('.dit .lie,.dit .vedette,.bilan li,li .lie'), lu = G.map(e => 90 + 15 * e.textContent.length * (e.querySelector('.katex') ? .5 : 1)), tout = lu.reduce((s, x) => s + x, 0);
  const vite = Math.min(1, Math.max(300, Math.min(2600, .5 * duree - (t - attend))) / Math.max(tout, 1)) * lent;
  G.forEach((e, i) => {
    const mis = e.matches('.vedette');
    if (mis) { t += 120; joue(e, [{ opacity: 0, transform: 'translateY(.18em) scale(.975)', filter: 'blur(8px)' }, { opacity: 1, transform: 'none', filter: 'blur(0)' }], t, 1150); } else joue(e, flou('.26em', 5), t, 820 * lent);
    // Le mot clé arrive avec sa phrase, puis prend sa couleur.
    for (const m of e.querySelectorAll('b')) joue(m, [{ color: '#fff6e2' }, { color: getComputedStyle(m).color }], t + 520, 950, 'ease-in-out');
    t += lu[i] * vite;
  });
  // D'une question, l'énoncé se lit d'abord ; puis viennent les réponses : les cartes l'une après l'autre (style.css), ou la ligne à remplir.
  const jeu = genre === 'question' && q('.jeu');
  if (jeu) { b.style.setProperty('--attente', `${Math.round(t)}ms`); if (!q('.option')) joue(jeu, flou('.6rem', 5), t + 120, 820); }
  const fin = Math.max(0, ...L.map(([, , o]) => o.delay + o.duration * (o.iterations ?? 1)));
  if (ecoule < fin) for (const [e, images, o] of L) e.animate(images, o).currentTime = ecoule;
  return fin;
}

/** Retire une phrase : elle s'éteint sur place, pendant que la suivante se prépare. */
export function retire(e, d = 300) {
  e.removeAttribute('aria-live'); e.setAttribute('aria-hidden', 'true'); e.inert = true; e.classList.add('part');
  e.animate([{ opacity: getComputedStyle(e).opacity, filter: 'blur(0)' }, { opacity: 0, filter: 'blur(4px)' }], { duration: d, easing: 'ease-in', fill: 'forwards' }).finished.then(() => e.remove(), () => e.remove());
}
