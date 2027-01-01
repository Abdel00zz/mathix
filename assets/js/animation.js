/* Une animation ouverte depuis son chapitre. La vue (views/animation.rs) pose une page vide sous un écran d'attente ; ici, on charge
   le moteur, le même que celui des fiches et une seule fois, puis le lecteur commun, et l'animation s'ouvre par-dessus.
   Elle s'arrête d'elle-même quand sa page n'est plus là. */
import { acheveQalam, ATTENTE_MS, attenteDepuis, avanceQalam, monteQalam, retireQalam } from './qalam.js';
import { chargerScenes, lireProfilId, relireMoteurScenes } from './express/runtime.js';

/* global __ANIMATION__, __CALCUL__ */
let lecteur = null;
const chargerLecteur = () => (lecteur ??= import(/* @vite-ignore */ __ANIMATION__).catch((e) => { lecteur = null; throw e; }));
const delai = (ms) => new Promise((ok) => { setTimeout(ok, ms); });
const calme = () => matchMedia('(prefers-reduced-motion: reduce)').matches;

let cur = null; // l'animation ouverte : { page, src, film, partie }

function ferme() {
  const c = cur;
  cur = null;
  if (!c) return;
  c.partie = true;
  c.film?.quitte();
  leve(c);
  delete document.documentElement.dataset.animation;
  document.getElementById('app').inert = false;
}
function leve(c) {
  if (!c.voile) return;
  retireQalam(c.voile);
  c.voile.remove();
  c.voile = null;
}

/** Appelé après chaque rendu de l'hôte. `garde(url)` : un document déjà reçu ; `avance(src, pct)` : l'élève en est là. */
export function monteAnimation(portee, garde, avance) {
  const page = portee.querySelector?.('#anim');
  if (page && cur?.src === page.dataset.src) { // la même page, redessinée par une synchronisation : le film continue
    if (page !== cur.page) { cur.page = page; if (cur.film) voileDe(page)?.remove(); else cur.voile = voileDe(page); }
    return;
  }
  if (cur && (page || !cur.page.isConnected)) ferme();
  if (!page) return;
  cur = { page, src: page.dataset.src, voile: voileDe(page), film: null, partie: false };
  ouvre(cur, garde, avance).catch((e) => echoue(cur?.src === page.dataset.src ? cur : null, e));
}
const voileDe = (page) => { const v = page.previousElementSibling; return v?.matches('.mx-voile') ? v : null; };

async function ouvre(c, garde, avance) {
  document.documentElement.dataset.animation = ''; // plus de barre de défilement : l'attente et le film vont d'un bord à l'autre
  if (c.voile) { monteQalam(c.voile); avanceQalam(c.voile, 0.12); }
  let arrives = 0;
  const lis = garde(c.src) ?? fetch(c.src).then((r) => { if (!r.ok) throw new Error(`animation : ${r.status}`); return r.json(); });
  const charge = [lis, chargerLecteur(), chargerScenes()].map(async (p) => { const r = await p; if (c.voile) avanceQalam(c.voile, 0.12 + 0.18 * ++arrives); return r; });
  const [animation, L] = await Promise.all(charge);
  if (c.partie) return;
  const retour = c.page.querySelector('a');
  const options = {
    animation,
    katex: window.katex,
    formules: document.querySelector('link[rel=stylesheet][href*="katex.min.css"]').href,
    calcul: __CALCUL__,
    cle: `mathix-video-${lireProfilId()}-${animation.id}`,
    sortie: { nom: retour.textContent, va: () => retour.click() },
    surAvancee: (pct) => { if (!c.partie) avance(c.src, pct); },
  };
  // Un moteur gardé d'une visite passée peut ne pas lire la scène d'aujourd'hui : on demande le bon, une fois.
  const film = await L.ouvre(options).catch((e) => relireMoteurScenes().then(() => L.ouvre(options), () => { throw e; }));
  if (c.partie) { film.quitte(); return; }
  c.film = film;
  if (c.voile) { avanceQalam(c.voile, 1); await delai(ATTENTE_MS - attenteDepuis()); }
  if (c.partie) return;
  montre(c);
}

/** La plume finit son trait, et la nuit de l'animation se lève sur la page. */
function montre(c) {
  const { boite } = c.film;
  document.getElementById('app').inert = true;
  if (c.voile) acheveQalam(c.voile);
  boite.animate([{ opacity: 0 }, { opacity: 1 }], { duration: calme() ? 0 : 620, delay: calme() || !c.voile ? 0 : 200, easing: 'cubic-bezier(.4,0,.2,1)', fill: 'backwards' }).finished.then(() => leve(c), () => {});
  boite.style.opacity = '';
  boite.focus({ preventScroll: true });
}

function echoue(c, e) {
  console.warn('[animation]', e);
  if (!c || c.partie) return;
  leve(c);
  cur = null;
  delete document.documentElement.dataset.animation;
  c.page.querySelector('[role=alert]').hidden = false;
}
