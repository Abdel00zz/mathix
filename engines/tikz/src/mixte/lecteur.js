import { ouvrirSceneMixte } from './moteur.js';
import { construire, coordonnees } from './dessin.js';
import { interfaceMixte, lecture, pause } from './interface.js';
import { trajetCamera } from '../camera.js';

const actif = new WeakMap();
const secondes = ms => (ms / 1000).toFixed(2).replace('.', ',');

/** Conserve la dernière scène valide si une édition ne passe pas le lecteur Rust. */
export async function monterSceneMixte(hote, source, options = {}) {
  const scene = await ouvrirSceneMixte(source, options.wasm);
  if (options.signal?.aborted) {
    scene.ferme();
    throw new DOMException('Édition annulée', 'AbortError');
  }
  actif.get(hote)?.detruit();
  const lecteur = monter(hote, scene, options);
  actif.set(hote, lecteur);
  return lecteur;
}

function monter(hote, scene, options) {
  const bloc = document.createElement('div');
  const racine = bloc.attachShadow({ mode: 'open' });
  racine.innerHTML = interfaceMixte;
  hote.replaceChildren(bloc);
  const q = s => racine.querySelector(s);
  const svg = q('.dessin'), dessin = construire(svg, scene.construction);
  const jouer = q('.jouer'), curseur = q('input'), vitesse = q('.vitesse');
  const temps = q('.temps'), avance = q('.avance'), coord = q('.position span');
  const ecouteurs = new AbortController();
  const sur = (cible, type, action) => cible.addEventListener(type, action, { signal: ecouteurs.signal });
  let ms = 0, debut = 0, facteur = 1, marche = false, detruit = false;
  let raf, attente, geste, plan, zoom = 1, cible = 1, etat = scene.pose(0);
  let precedent, animationBarre;
  let premierGeste = Infinity;

  curseur.max = scene.duree;
  q('.position i').textContent = scene.construction.nom;
  q('.duree').textContent = ' / ' + secondes(scene.duree) + ' s';
  const lireTemps = t => Math.min(scene.duree, Math.max(ms, (t - debut) * facteur));
  function affiche() {
    const p = etat.point;
    if (!precedent || p[0] !== precedent[0] || p[1] !== precedent[1]) {
      dessin.affiche(p);
      coord.textContent = coordonnees(p);
      precedent = p;
    }
    curseur.value = ms;
    curseur.setAttribute('aria-valuetext', secondes(ms) + ' secondes');
    temps.textContent = marche && etat.repos && !plan ? 'Attente' : secondes(ms);
    avance.style.width = (100 * ms / scene.duree) + '%';
    const texte = marche ? 'Pause' : ms >= scene.duree ? 'Rejouer' : ms > 0 || etat.suspendu ? 'Reprendre' : 'Lire';
    if (jouer.title !== texte) {
      jouer.innerHTML = marche ? pause : lecture;
      jouer.title = texte;
      jouer.setAttribute('aria-label', texte);
    }
    options.change?.({ ms, duree: scene.duree, marche, intervention: ms >= premierGeste, ...etat });
  }

  function cadrer() {
    dessin.cadre(zoom);
    dessin.affiche(etat.point);
    q('.zoom').textContent = Math.round(100 * zoom) + ' %';
    q('.moins').disabled = cible <= 0.75;
    q('.plus').disabled = cible >= 1.25;
  }

  function annulerReveil() {
    cancelAnimationFrame(raf);
    clearTimeout(attente);
    animationBarre?.cancel();
    animationBarre = null;
  }
  // Une seule horloge pour le zoom et le déplacement. Pendant self.wait,
  // l'horloge dort. Seul le navigateur fait avancer le témoin de lecture.
  function reveil() {
    annulerReveil();
    if (detruit) return;
    if (plan || (marche && !etat.repos)) raf = requestAnimationFrame(image);
    else if (marche) {
      const delai = etat.repos / facteur;
      const fin = (ms + etat.repos) * 100 / scene.duree;
      animationBarre = avance.animate?.([{ width: avance.style.width }, { width: fin + '%' }], { duration: delai, fill: 'forwards' });
      attente = setTimeout(() => image(performance.now()), delai);
    }
  }
  function image(t) {
    if (detruit) return;
    if (marche) {
      ms = lireTemps(t);
      etat = scene.pose(ms);
      if (ms === scene.duree) marche = false;
      affiche();
    }
    if (plan) {
      const u = Math.max(0, Math.min(1, (t - plan.debut) / 380));
      zoom = plan.vol(u * u * u * (10 + u * (6 * u - 15))).zoom;
      if (u === 1) plan = null;
      cadrer();
    }
    reveil();
  }
  function camera(z) {
    if (geste || detruit || !Number.isFinite(z)) return;
    cible = Math.max(.75, Math.min(1.25, z));
    if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
      plan = null;
      zoom = cible;
      cadrer();
    } else plan = { debut: performance.now(), vol: trajetCamera({ x: 0, y: 0, zoom }, { zoom: cible }) };
    image(performance.now());
  }
  function arreter(saisie = false) {
    if (marche) {
      // En mouvement, saisir l'image visible. En repos, la pose reste la
      // même mais le temps réel a avancé depuis le dernier dessin.
      if (!saisie || etat.repos) ms = lireTemps(performance.now());
      etat = scene.pose(ms);
      marche = false;
      affiche();
      reveil();
    }
  }
  function lire() {
    if (marche || geste || detruit) return;
    if (ms >= scene.duree) ms = 0;
    etat = scene.reprend(ms);
    debut = performance.now() - ms / facteur;
    marche = true;
    affiche();
    reveil();
  }
  function aller(t) {
    if (!Number.isFinite(t) || geste || detruit) return;
    marche = false;
    ms = Math.min(scene.duree, Math.max(0, t));
    etat = scene.pose(ms);
    affiche();
    reveil();
  }
  function reinitialise() {
    if (geste || detruit) return;
    marche = false;
    ms = 0;
    premierGeste = Infinity;
    etat = scene.reinitialise();
    affiche();
    reveil();
  }

  sur(jouer, 'click', () => marche ? arreter() : lire());
  sur(q('.retour'), 'click', reinitialise);
  sur(q('.moins'), 'click', () => camera(cible - .125));
  sur(q('.plus'), 'click', () => camera(cible + .125));
  sur(q('.zoom'), 'click', () => camera(1));
  sur(curseur, 'input', () => aller(curseur.valueAsNumber));
  sur(vitesse, 'change', () => {
    const reprendre = marche;
    arreter();
    facteur = Number(vitesse.value);
    if (reprendre) lire();
  });
  sur(document, 'visibilitychange', () => { if (document.hidden) arreter(); });

  const bouton = dessin.poignee;
  function deplacer(p) {
    premierGeste = Math.min(ms, premierGeste);
    etat = scene.glisse(ms, p);
    affiche();
  }
  sur(bouton, 'pointerdown', e => {
    if (geste || e.button !== 0) return;
    e.preventDefault();
    // Suspendre sur l'image effectivement saisie, sans saut au centre du doigt.
    arreter(true);
    plan = null;
    cible = zoom;
    annulerReveil();
    bouton.setPointerCapture(e.pointerId);
    const p = dessin.position(e);
    geste = { id: e.pointerId, dx: etat.point[0] - p[0], dy: etat.point[1] - p[1],
      x: e.clientX, y: e.clientY, actif: false };
  });
  sur(bouton, 'pointermove', e => {
    if (geste?.id !== e.pointerId) return;
    // Un simple appui met en pause sans réécrire les gestes futurs.
    if (!geste.actif && Math.hypot(e.clientX - geste.x, e.clientY - geste.y) < 1) return;
    geste.actif = true;
    const [x,y] = dessin.position(e);
    deplacer([x + geste.dx, y + geste.dy]);
  });
  for (const type of ['pointerup', 'pointercancel', 'lostpointercapture']) {
    sur(bouton, type, e => { if (geste?.id === e.pointerId) geste = null; });
  }
  sur(bouton, 'keydown', e => {
    const p = dessin.clavier(etat.point, e.key, e.shiftKey ? .1 : .025);
    if (!p) return;
    e.preventDefault();
    arreter(true);
    deplacer(p);
    reveil();
  });

  const dimensions = () => { dessin.taille(); cadrer(); };
  const taille = new ResizeObserver(dimensions);
  taille.observe(svg);
  dimensions();
  affiche();
  if (options.lecture && !matchMedia('(prefers-reduced-motion: reduce)').matches) lire();
  return {
    aller, lire, pause: arreter, reinitialise, camera,
    get etat() {
      const t = marche && etat.repos ? lireTemps(performance.now()) : ms;
      return { ms: t, duree: scene.duree, marche, zoom, ...(t === ms ? etat : scene.pose(t)) };
    },
    detruit() {
      if (detruit) return;
      detruit = true;
      marche = false;
      annulerReveil();
      taille.disconnect();
      ecouteurs.abort();
      scene.ferme();
      actif.delete(hote);
      bloc.remove();
    },
  };
}
