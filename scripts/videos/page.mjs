/* Une vidéo qui interroge, d'une seule pièce : la nuit du film est la page. Le film avance ; à la fin d'un chapitre il s'arrête,
   la phrase devient une question, et une bonne réponse le relance. L'image est dessinée en direct : pendant la pause, elle se manipule.
   L'avancée reste dans ce navigateur (localStorage) ; rien ne part sur le réseau. Le guide : doc/guides/VIDEO.md. */
import { ouvreParole, chargerManim, monterImage, monterReglages, ecrisPhrase, genre, decoupe, ligne, GENRES } from '../../engines/tikz/src/manim/index.js';
import { chargerCalcul } from '../../engines/tikz/src/exact.js';
import { JEUX } from './jeux.mjs';
import { experienceRoulement } from './experience.mjs';
import { monteSommaire } from './sommaire.mjs';
import { monteFil } from './fil.mjs';
import { ouvreNarration } from './narration.mjs';
import { ouvreProgression, retrouvePosition } from './progression.mjs';
import { ouvreSon, ouvreVoix, aDire } from './son.mjs';
import { monteCartes } from './cartes.mjs';
import { monteCalcul } from './calcul.mjs';
import { redige, metEnLignes } from './redaction.mjs';
import { expose, retire, CONTOUR } from './exposition.mjs';
import { cree, bouton, dessin, calme, rem } from './outils.mjs';

const annonce = (hote, nom, balise = 'p') => { const b = cree(balise, 'badge', hote); b.textContent = nom; return b; };
const ZOOM_MAX = 1.28;
// Les textes et les commandes occupent le reste de la page UHD. Le dessin
// conserve son rapport d'aspect et suffisamment de pixels pour le zoom.
// Sur les écrans panoramiques, limiter la surface des marges transparentes.
function resolution(haut, large) {
  const largeurMin = haut ? 2160 : Math.ceil(Math.min(5760, Math.max(3840 * ZOOM_MAX, 2160 * large / 7.2)));
  return { largeurMin };
}
const SONS = ['Voix', 'Musique', 'Silence'], ENCADRE = new Set(['definition', 'propriete']); // ce que l'élève doit retenir, et rien d'autre
/** Monte la vidéo et rend { quitte }, qui arrête tout. `manim` et `calcul` : les modules Rust, ou null s'ils sont déjà là ou inutiles.
    Dans l'application : `hote`, l'élément qui reçoit la page ; `cle`, où ranger l'avancée ; `sortie` : { nom, va }, le retour au chapitre. */
export async function demarre({ video, katex, manim, calcul, fichiers, hote, sortie, cle: CLE = `mathix-video-${video.id}` }) {
  const C = video.chapitres, N = C.length, debut = [], TOTAL = C.reduce((s, c) => (debut.push(s), s + c.duree), 0), fin = new AbortController(), { signal } = fin;
  let prof;
  const formule = (e, tex) => {
    katex.render(tex, e, { throwOnError: false });
    if (/^(?:[-+]?\d+(?:\{?,\}?\d+|\\[,;: ]|\s)*(?:\\,?%)?)+$/.test(tex)) e.querySelector('.katex')?.classList.add('nombre');
    e.dataset.tex = tex;
    const p = prof?.analyse(tex);
    if (p?.complet) {
      e.setAttribute('role', 'math');
      e.setAttribute('aria-label', p.lecture);
      if (p.explication) e.title = p.explication;
    }
  }, dis = (e, s) => { ecrisPhrase(e, s, formule); return e; };
  const cartes = monteCartes(video.mots ?? [], { dis, surTour: oui => { son.eveille(); son.joue(oui ? 'goutte 8' : 'goutte 5'); } }), marque = (e, s, vedette) => redige(cartes.marque(dis(e, s)), vedette ? formule : null);
  const lire = (cle, sinon) => { try { return JSON.parse(localStorage.getItem(cle)) ?? sinon; } catch { return sinon; } }, garde = (cle, v) => { try { localStorage.setItem(cle, JSON.stringify(v)); } catch { /* rangement fermé : la vidéo se souvient le temps de la visite */ } };
  const avancee = ouvreProgression(CLE, C, { signal, surReponses: () => etoiles() });
  let dernier = '', dernierEnregistrement = 0;
  const attend = k => C[k].questions.findIndex((_, i) => !avancee.faits[`${C[k].id}-${i}`]), premiere = () => { const k = C.findIndex((_, i) => attend(i) >= 0); return k < 0 ? N - 1 : k; };

  /* ---------- la page ---------- */
  const page = hote ?? document.getElementById('page'); page.className = 'nuit';
  const explore = video.experience ? experienceRoulement(page, video.experience, dis) : null;
  const nuit = cree('canvas', 'ciel', page); ciel(nuit); cree('div', 'lueur', page); cree('div', 'trame', page); cree('div', 'grain', page).style.background = grain();
  const scene = cree('section', 'scene', page), toile = cree('div', 'toile', scene); scene.setAttribute('aria-label', 'Vidéo');
  const halo = cree('i', 'halo', toile); halo.hidden = true;
  const mots = cree('section', 'texte', page), bas = cree('footer', 'bas', page);
  const son = ouvreSon(fichiers);
  const enregistree = C.every(c => c.narration?.src);
  const voix = enregistree ? ouvreNarration(son, ecrisSon) : ouvreVoix({ surChange: ecrisSon });
  const F = monteFil(bas, {
    durees: C.map(c => c.duree), onde: l => son.onde(l), bascule,
    vise: (t, { debut: d, fin }) => {
      if (mode === 'affiche') return;
      if (d) { tire = enLecture() || mode === 'question'; pause(); }
      const j = tire; if (fin) tire = null;
      survole(fin ? null : t); clearTimeout(repos);
      // Tirer la perle à travers plusieurs chapitres n'ouvre que celui où elle s'arrête.
      if (fin || chapitreDe(t) === V?.n) vise(t, fin && j); else repos = setTimeout(() => vise(t, false), 140);
    },
    survole: t => survole(t),
  });
  const pied = cree('div', 'pied', bas); if (sortie) bouton('menu sort', pied, 'Quitter', sortie.va).setAttribute('aria-label', sortie.nom);
  const horloge = t => `${Math.floor(t / 60)}:${String(t % 60).padStart(2, '0')}`;
  const transport = cree('div', 'transport', pied);
  transport.hidden = true;
  transport.setAttribute('role', 'group');
  transport.setAttribute('aria-label', 'Lecture');
  const icones = {
    pause: dessin('<path d="M8 5v14m8-14v14" stroke-width="3.4"/>'),
    joue: dessin('<path d="M6 4.7a1 1 0 0 1 1.5-.86L20 11.14a1 1 0 0 1 0 1.72L7.5 20.16A1 1 0 0 1 6 19.3Z" fill="currentColor" stroke="none"/>'),
    reprise: dessin('<path d="M3 5v6h6M3 11a9 9 0 1 1 1 6"/>'),
  };
  const lireFilm = bouton('lecture', transport, '', bascule);
  const stop = bouton('arreter', transport, dessin('<rect x="5" y="5" width="14" height="14" rx="2" fill="currentColor" stroke="none"/>'), arrete);
  stop.setAttribute('aria-label', stop.title = 'Arrêter et sauvegarder');
  const boutonPlan = monteSommaire(page, { video, debut, dis, suspend, signal });
  boutonPlan(pied);
  const ou = cree('p', 'ou', pied), bSon = bouton('menu', pied, '<span class="sr">Son : </span><span></span>', () => { son.eveille(); regleSon((reglage + 1) % 3); });
  const duree = cree('span', 'duree', pied);
  pied.insertBefore(duree, bSon);
  const bPlein = bouton('menu plein', pied, dessin('<path d="M4 9V4h5M20 9V4h-5M4 15v5h5M20 15v5h-5"/>', 18), () => (document.fullscreenElement ? document.exitFullscreen() : document.documentElement.requestFullscreen?.())); bPlein.setAttribute('aria-label', 'Plein écran'); bPlein.hidden = !document.documentElement.requestFullscreen;

  let tableau = null; // ce qui se lit à côté de l'image : { a, k, b, C, boite } ; C : le calcul, s'il y en a un
  let V = null, k = 0, mode = 'affiche', prochain = null, venue = null, veut = false, repos = 0, extrait = false, tour = 0, tire = null, dite = null, haut = false, large = 12.8;
  const couleur = g => { page.dataset.genre = g; };

  /* ---------- le son ---------- */
  const cleSon = enregistree ? `${CLE}-son` : 'mathix-video-son';
  let reglage = lire(cleSon, lire('mathix-video-son', 0) === 2 ? 2 : 0);
  function ecrisSon() { page.dataset.voix = voix.existe && reglage === 0 ? 'oui' : 'non'; bSon.lastChild.textContent = SONS[!voix.existe && reglage === 0 ? 1 : reglage]; }
  function regleSon(r) { if (r === 0 && !voix.existe) r = 1; reglage = r; garde(cleSon, r); son.muet = r === 2; if (r) {
      const finDeVoix = !V?.joue && mode === 'film' && voix.parle;
      voix.tais();
      if (finDeVoix) joue(extrait ? V.rang() : -1, false);
    } else if (V?.joue) parle();
    ecrisSon();
    if (mode === 'question') maj(); }
  voix.surParole = oui => {
    son.efface(oui);
    if (!oui && mode === 'film' && C[k].reflexions) respiration = performance.now() + 950;
  };
  function prononce(s, i) {
    if (reglage !== 0) return;
    if (enregistree) {
      voix.dit(C[k].narration, V.film.etapes.length + i);
      maj();
      voix.apres(() => { if (mode === 'question') { maj(); memorise(); } });
    }
    else voix.dit(aDire(genre(s)[1], decoupe, prof));
  }
  function parle() {
    const i = V.rang(), e = V.film.etapes[i];
    if (!e || reglage !== 0) return;
    if (enregistree) return voix.dit(C[k].narration, i);
    const [g, s] = genre(e.texte);
    voix.dit(`${g ? `${video.libelles?.[g] ?? GENRES[g]}. ` : ''}${aDire(s, decoupe, prof)}`);
  }

  /* ---------- la mise en page : l'image prend toute la place que le texte lui laisse ---------- */
  const deboutDe = () => innerWidth < 0.85 * innerHeight;
  const aDroite = () => !haut && (innerWidth > 1.4 * innerHeight || (innerWidth >= 1024 && innerWidth >= 1.25 * innerHeight));
  const reserveDe = h => (h ? Math.max(170, innerHeight * 0.2) : Math.max(6.6 * rem(page), Math.min(11 * rem(page), innerHeight * 0.2)));
  /** La scène se dessine à la forme de l'écran, d'un bord à l'autre : 7,2 unités de haut, et la largeur qu'il faut, de 12,8 à 32. */
  const largeDe = () => { const h = innerHeight - bas.offsetHeight - reserveDe(false); return Math.max(12.8, Math.min(32, Math.ceil(36 * innerWidth / Math.max(h, 1)) / 5)); };
  function compose() {
    const W = innerWidth, H = innerHeight, P = bas.offsetHeight, cadre = haut ? 8 / 8.6 : large / 7.2, film = mode === 'film', fond = mode === 'affiche' || mode === 'bilan', cote = film && tableau && !haut, unite = h0 => h0 / 7.2; // l'image passe derrière les mots, ou à côté d'un résultat
    const reserve = reserveDe(haut), h = haut ? Math.min(W, (H - P - reserve) * cadre) / cadre : H - P - reserve, l = h * cadre;
    const T = film && !(tableau && haut) ? reserve : mots.firstElementChild?.offsetHeight ?? 0, libre = (H - P - T - (haut ? 26 : 34)) / h, cache = mode === 'question' && !mots.querySelector('.image') && (libre < 0.42 || C[k].questions[enonce]?.illustration === false), e = (film && !(tableau && haut)) || fond ? 1 : Math.max(haut ? 0.5 : 0.42, Math.min(1, libre));
    page.classList.toggle('sans-image', cache); // un écran très bas : la question passe seule, sauf si elle se joue dans l'image
    toile.style.width = `${l}px`; toile.style.height = `${h}px`; toile.style.setProperty('--e', e); scene.style.height = `${fond ? 0 : cache ? Math.max(0, 0.42 * (H - P - T)) : h * e}px`; toile.style.setProperty('--x', '0px'); toile.style.setProperty('--y', mode === 'bilan' ? `${Math.max(0, (H - P - h) / 2)}px` : '0px');
    // Certaines scènes réservent le bas du cadre vertical à une courbe qui
    // n'est pas encore apparue sur l'illustration de la question.
    const vue = mode === 'question' && haut && C[k].questions[enonce]?.cadrePortrait;
    if (vue) {
      const [x, y, zoom] = vue, z = Math.min(zoom, ZOOM_MAX), u = h * e / 8.6;
      toile.style.setProperty('--e', e * z);
      toile.style.setProperty('--x', `${-x * u * z}px`);
      toile.style.setProperty('--y', `${(1 - z) * h * e / 2 + y * u * z}px`);
    }
    if (mode === 'affiche' && mots.firstElementChild) {
      // Cadrer la construction dans la place réellement libre, au-dessus du titre.
      const place = Math.max(0, mots.firstElementChild.offsetTop);
      const z = Math.min(1, place / Math.max(1, h));
      toile.style.setProperty('--e', z);
      toile.style.setProperty('--y', `${Math.max(0, (place - h * z) / 2)}px`);
    }
    if (cote) {
      // La caméra cadre ce que montre l'image dans la moitié gauche : elle glisse, et s'approche ou recule un peu.
      const u = unite(h), [x0, x1, y0, y1] = tableau.boite, z = Math.max(0.6, Math.min(ZOOM_MAX, 0.42 * W / ((x1 - x0) * u), 0.8 * (H - P) / ((y1 - y0) * u)));
      toile.style.setProperty('--e', z); toile.style.setProperty('--x', `${-0.255 * W - z * u * (x0 + x1) / 2}px`); toile.style.setProperty('--y', `${(H - P) / 2 - z * (h / 2 - u * (y0 + y1) / 2)}px`);
    }
    page.classList.toggle('cote', !!cote);
  }
  const mesure = new ResizeObserver(compose); mesure.observe(mots);
  let geste = 0;
  addEventListener('resize', () => {
    compose();
    clearTimeout(geste);
    geste = setTimeout(async () => {
      const change = deboutDe() !== haut || (!haut && Math.abs(largeDe() - large) >= 0.3);
      if (!V) return;
      ciel(nuit);
      if (!change) {
        if (mode === 'film') phrase();
        lignes(); compose();
        return;
      }
      haut = deboutDe(); large = largeDe();
      const j = V.joue, t = V.temps;
      pause();
      prochain?.v.then(jette, () => {}); prochain = null;
      if (mode === 'film') dite = null; else lignes();
      if (!await monte(k, t, true)) return;
      if (mode === 'question') {
        if (J?.recompose) J = J.recompose(V);
        else V.toile.inert = true;
      }
      compose();
      if (j) joue(extrait ? V.rang() : -1);
    }, 160);
  }, { signal });
  /** Coupe les phrases entre deux idées. Une question ou une application dit ses données, puis ce qu'elle demande, à la ligne. */
  const lignes = (ou = mots) => { for (const e of ou.querySelectorAll('.dit,.bilan li,.retour')) { if (e.closest('.encadre')) e.style.width = ''; metEnLignes(e, { idees: !!e.closest('.question,.expose') }); } };
  /** Un cadre épouse sa phrase : la largeur de la ligne la plus longue, gardée en `em` pour suivre l'écran. */
  const ajuste = e => { const r = document.createRange(); r.selectNodeContents(e); const l = [...r.getClientRects()].filter(x => x.width), w = Math.max(...l.map(x => x.right)) - Math.min(...l.map(x => x.left)); if (w > 0) e.style.width = `${(w + 2) / parseFloat(getComputedStyle(e).fontSize)}em`; };
  const encadre = b => { b.classList.add('encadre'); cree('span', 'cadre', b, CONTOUR); };
  const pose = m => { transport.hidden = m === 'affiche'; mode = m; page.dataset.mode = m; if (m !== 'film') tableau = null; compose(); };

  /* ---------- le film ---------- */
  // Temps de lecture indépendant du temps de dessin. Une ligne courte de calcul
  // peut réclamer plusieurs secondes même quand sa construction est instantanée.
  let respiration = 0;
  const tenue = (n, i) => {
    if (voix.parle || cartes.ouverte || performance.now() < respiration) return Infinity;
    if (!C[n].reflexions) return 0;
    const texte = V?.film.etapes[i]?.texte ?? '';
    return ligne(texte) ? 4.6 : Math.min(9, Math.max(3.8, texte.split(/\s+/).length * .4));
  };
  const prochaine = () => C[k].reflexions?.find(r => r.apres >= V.rang());
  const ouvre = async (n, depart) => {
    const h = cree('div', 'film', toile), source = C[n].scene.replace(/^HAUT = \w+$/m, `HAUT = ${haut ? 'True' : 'False'}`).replace(/^LARGE = [\d.]+$/m, `LARGE = ${large}`);
    const pixels = video.definition === '4K' ? resolution(haut, large) : { densite: 2 };
    // Le lecteur peut émettre son premier état dès le montage, avant de rendre la vue.
    let v;
    v = await monterImage(h, source, { sombre: true, soin: true, nu: true, ...pixels, depart, tenue: i => tenue(n, i), surSon: (nom, force) => { if (V === v) son.joue(nom, force); }, surEtat: () => { if (V === v) maj(); }, surFin: () => { if (V === v) voix.apres(() => { if (V === v && !V.joue) auBout(); }); }, surFaute: e => console.error(e) });
    v.commandes = monterReglages(v, document.createElement('div')); v.n = n; v.hote = h;
    for (const e of ['pointerdown', 'keydown']) v.toile.addEventListener(e, () => { son.eveille(); halo.hidden = true; });
    v.toile.addEventListener('click', () => { if (mode === 'film' && v === V) bascule(); });
    v.toile.setAttribute('role', 'img');
    return v;
  };
  const jette = v => { v?.detruis(); v?.hote.remove(); };
  const prepare = n => { if (n < N && prochain?.n !== n) { prochain?.v.then(jette, () => {}); prochain = { n, v: ouvre(n, 0) }; prochain.v.catch(() => {}); } };
  const laisse = () => { venue?.v.then(jette, () => {}); venue = null; F.attend(false); };
  /** Met le chapitre `n` à l'écran, à `t` secondes. Rend faux si une autre demande est passée devant : deux demandes du même
      chapitre partagent son ouverture, et un chapitre dépassé se referme sans paraître. */
  async function monte(n, t = 0, force = false) {
    const moi = ++tour;
    if (V?.n === n && !force) { laisse(); V.va(t); k = n; return true; }
    if (venue?.n !== n || force) {
      laisse();
      if (prochain?.n === n && !force) { venue = prochain; prochain = null; } else venue = { n, v: ouvre(n, t) };
      F.attend(true);
    }
    let v; const ici = venue;
    try { v = await ici.v; } catch (e) { if (venue === ici) laisse(); throw e; }
    if (moi !== tour) return false;
    venue = null; F.attend(false); if (Math.abs(v.temps - t) > 1e-6) v.va(t);
    const vieux = V; V = v; k = n; v.hote.classList.add('la');
    if (vieux) { vieux.pause(); vieux.hote.classList.remove('la'); setTimeout(() => jette(vieux), calme() ? 0 : 520); }
    maj(); return true;
  }
  /** Retient l'endroit : à chaque phrase, à chaque pause, et quand la page se cache. */
  function memorise() {
    if (!V || mode === 'affiche' || signal.aborted) return;
    dernier = `${k} ${V.rang()}`;
    dernierEnregistrement = performance.now();
    // Les extraits de correction ramènent à la question, pas au milieu de la démonstration.
    avancee.place({ chapitre: C[k].id, duree: C[k].duree, temps: tempsLecture(), mode: extrait ? 'question' : mode === 'question' && enonce < 0 ? 'reflexion' : mode,
      question: mode === 'question' && enonce >= 0 && !mots.querySelector('.gagne') ? enonce : undefined,
      voix: !extrait && reglage === 0 && enregistree ? voix.position() : undefined });
  }
  const enLecture = () => (venue && mode !== 'affiche' ? veut : !!V && (V.joue || ((mode === 'film' || (mode === 'question' && enregistree)) && voix.parle)));
  function questionEnPause() {
    if (enonce < 0 || !enregistree || mode !== 'question' || reglage !== 0) return false;
    const marque = voix.position(), numero = V.film.etapes.length + enonce;
    return marque?.numero === numero && marque.lu < C[k].narration.reperes[numero][1];
  }
  /** Un seul geste, partout le même : la perle, l'image, la barre d'espace. Pendant qu'un chapitre s'ouvre, il dit ce que l'on veut ensuite. */
  function bascule() {
    son.eveille();
    if (mode === 'affiche') commence();
    else if (venue) { veut = !veut; maj(); }
    else if (enLecture()) pause();
    else lis();
  }
  function pause() {
    veut = false;
    voix.tais(true);
    V?.pause();
    son.film(false);
    memorise();
  }
  function film() { mesure.unobserve(b); ferme(); pose('film'); dite = null; maj(); (hote ? hote.getRootNode().host : window).scrollTo({ top: 0, behavior: calme() ? 'auto' : 'smooth' }); }
  function lis() {
    if (!V) return;
    if (mode === 'bilan') { vise(0, true); return; }
    if (mode === 'film') { joue(extrait ? V.rang() : -1); return; }
    if (questionEnPause()) { prononce(C[k].questions[enonce].texte, enonce); return; }
    if (mode === 'question') { voix.tais(); V.va(0); }
    film(); extrait = false; joue();
  }
  /** Lit la suite. Au bout du chapitre, la suite est sa question. */
  function joue(seule = -1, lireVoix = true) {
    if (seule < 0 && V.temps >= V.film.duree - 1e-3) {
      // La dernière phrase peut finir après la dernière image.
      if (lireVoix && voix.position?.()?.numero === V.rang()) parle();
      maj();
      voix.apres(auBout);
      return;
    }
    son.film(true);
    // La voix peut encore parler sur l'image fixe qui précède la phrase suivante.
    // Relancer l'horloge à cet instant ferait passer directement au repère suivant.
    const i = V.rang(), suivante = V.film.etapes[i + 1];
    if (enregistree && lireVoix && suivante && suivante.t - V.temps < .001) {
      parle();
      maj();
      memorise();
      voix.apres(() => joue(seule, false));
      return;
    }
    V.lis(seule < 0 ? prochaine()?.apres ?? -1 : seule);
    if (V.joue && lireVoix) parle();
    memorise();
  }
  async function suite() {
    if (k + 1 >= N) { conclut(); return; }
    veut = true;
    if (await monte(k + 1)) { film(); if (veut) joue(); else memorise(); if (attend(k) < 0) prepare(k + 1); }
  }
  function auBout() {
    if (extrait) { extrait = false; const i = extraitDe, courant = tour; setTimeout(() => { if (V && courant === tour && mode === 'film' && !V.joue) { V.va(V.film.duree); question(i, true); } }, 500); return; }
    const pause = prochaine();
    if (pause && pause.apres === V.rang() && V.temps < V.film.duree) {
      question(-1, true, pause);
      return;
    }
    // Revoir une leçon doit aussi reposer les questions déjà réussies.
    const i = C[k].reflexions && C[k].questions.length ? 0 : attend(k);
    if (i >= 0) { question(i); prepare(k + 1); } else suite();
  }
  /** Va à l'instant `t` de toute la vidéo ; une question sans réponse ne se saute pas. */
  async function vise(t, joueApres) {
    const m = premiere(), x = Math.max(0, Math.min(t, debut[m] + C[m].duree)); let n = m; while (n && debut[n] > x + 1e-6) n--;
    // Sur le premier parcours, une recherche vers l'avant s'arrête au prochain défi.
    const r = V && n === k && !extrait && mode === 'film' && attend(k) >= 0 ? prochaine() : null;
    const but = r && V.film.etapes[r.apres + 1].t - 1e-4;
    if (mode === 'question' && enonce < 0 && n === k && x >= debut[k]+V.temps) return;
    if (V?.joue) pause();
    extrait = false; veut = !!joueApres;
    voix.tais();
    if (r && x - debut[k] >= but) {
      V.va(but);
      if (tire === null) question(-1, true, r);
      return;
    }
    if (await monte(n, Math.min(x - debut[n], C[n].duree))) {
      if (mode !== 'film') film();
      if (veut) joue();
      else if (tire === null) memorise();
    }
  }
  const nomChapitre = n => C[n].titre, chapitreDe = t => { let n = N - 1; while (n && debut[n] > t + 1e-6) n--; return n; };
  let vu = '', dessus = false; // la souris est sur le fil : le nom annoncé est celui qu'elle montre
  function ecrisOu(n) { const c = `${n}`; if (vu === c) return; vu = c; dis(ou, nomChapitre(n)); }
  function survole(t) { dessus = t !== null; if (t === null || mode === 'affiche') { ecrisOu(k); return; } ecrisOu(chapitreDe(t)); }
  // Une question peut montrer une pose antérieure sans déplacer le curseur du chapitre.
  const tempsLecture = () => mode === 'question' && enonce >= 0 ? V.film.duree : V.temps;
  function maj() {
    const t = tempsLecture();
    const lu = Math.floor(debut[k] + t + 1e-6), total = horloge(Math.round(TOTAL));
    const temps = mode === 'affiche' ? total : `${horloge(lu)} / ${total}`;
    if (duree.textContent !== temps) duree.textContent = temps;
    const actif = enLecture(), affiche = mode === 'affiche';
    const relire = mode === 'question' && !questionEnPause();
    const nom = actif ? 'Mettre en pause' : relire ? 'Revoir ce chapitre' : mode === 'bilan' ? 'Revoir la vidéo' : affiche ? libelle : 'Reprendre la lecture';
    const icone = actif ? 'pause' : relire || mode === 'bilan' ? 'reprise' : 'joue';
    if (lireFilm.dataset.icone !== icone) {
      lireFilm.dataset.icone = icone;
      lireFilm.innerHTML = icones[icone];
    }
    if (lireFilm.title !== nom) lireFilm.setAttribute('aria-label', lireFilm.title = nom);
    F.pose(affiche ? avance : debut[k] + t, { joue: actif, nom, chapitre: C[affiche ? depart : k].titre.replace(/\$/g, '') });
    if (mode === 'film') { phrase(); if (tableau && cadre2(Math.max(t, (V.film.etapes[tableau.a]?.t ?? 0) + 0.7))) compose(); if (!dessus) ecrisOu(k); }
    if (V.joue && (dernier !== `${k} ${V.rang()}` || performance.now() - dernierEnregistrement >= 2000)) memorise();
  }
  /** Ce que l'image va montrer de `t` à `t + d` secondes. */
  const occupe = (t, d) => { const B = C[k].boites.slice(Math.floor(2 * t), Math.floor(2 * (t + d)) + 1).filter(Boolean); return B.length ? [0, 1, 2, 3].map(n => Math[n % 2 ? 'max' : 'min'](...B.map(x => x[n]))) : [-5, 5, -3, 3]; };
  /** La caméra anticipe : elle bouge quand le dessin va sortir de son cadre, ou quand il est devenu bien plus petit que lui. Sinon elle reste immobile. */
  function cadre2(t) {
    const B = tableau.boite, p = occupe(t, 1.2), loin = occupe(t, 3), grand = b => Math.max((b[1] - b[0]) / 1.4, b[3] - b[2]);
    if (B && p.every((x, n) => (n % 2 ? x <= B[n] + 0.12 : x >= B[n] - 0.12)) && grand(B) < 1.5 * grand(loin)) return false;
    tableau.boite = loin; return true;
  }
  /** La phrase dite : ordinaire, elle passe en une ou deux lignes ; définition, application ou mise en garde, elle s'annonce et colore la nuit. */
  function phrase() {
    const E = V.film.etapes, i = V.rang(), cle = `${k} ${i} ${aDroite()}`; if (dite === cle) return; const change = dite !== null; dite = cle;
    // Une phrase suivie de lignes de calcul les annonce : elles se posent ensemble, à côté de l'image.
    const enLigne = n => !!E[n] && !!ligne(E[n].texte); let a = i, z = i; while (a > 0 && enLigne(a)) a--; while (enLigne(z + 1)) z++;
    const large2 = aDroite();
    if (z > a && tableau?.a === a && tableau.k === k && tableau.b.isConnected) { tableau.C?.va(i - a - 1); if (change && V.joue) parle(); return; }
    const [g, s] = genre(E[a]?.texte ?? ''); couleur(g); son.phrase(a + 2 * k, g);
    const aCote = z > a || (g && large2);
    const b = cree('div', `phrase ${g}${aCote ? ' expose' : ''}`), cadre = ENCADRE.has(g) && z === a; cartes.range(); b.setAttribute('aria-live', 'polite');
    const c = cadre && aCote ? cree('div', '', b) : b; if (cadre) encadre(c);
    if (g) annonce(c, C[k].noms[a]); marque(cree('p', 'dit', c), s, ENCADRE.has(g));
    const avant = !!tableau;
    tableau = aCote ? { a, k, b, boite: null, C: z > a ? monteCalcul(b, E.slice(a + 1, z + 1).map(x => ligne(x.texte)), { formule, dis }) : null } : null; tableau?.C?.va(i - a - 1);
    if (tableau) cadre2(Math.max(V.temps, (E[a]?.t ?? 0) + 0.7)); if (avant || tableau) compose();
    // L'ancienne phrase s'efface pendant que la nouvelle arrive, à la même place.
    const vieille = change && !calme() ? mots.querySelector('.phrase:not(.part)') : null, cede = vieille && vieille.classList.contains('expose') !== aCote;
    if (vieille) { retire(vieille, cede ? 180 : 300); for (const x of [...mots.children]) if (x !== vieille) x.remove(); mots.append(b); } else mots.replaceChildren(b);
    lignes(b); tableau?.C?.mesure(); if (cadre) ajuste(b.querySelector('.dit'));
    V.toile.setAttribute('aria-label', aDire(s, decoupe, prof) || 'Animation');
    // La caméra part d'abord ; le texte n'entre que lorsqu'elle lui a fait place.
    const debutPhrase = E[a]?.t ?? 0, finPhrase = E[a + 1]?.t ?? V.film.duree;
    expose(b, { genre: g, attend: aCote && !avant ? 560 : vieille ? 160 : 0, ecoule: 1000 * Math.max(0, V.temps - debutPhrase), duree: 1000 * (finPhrase - debutPhrase) });
    if (change && V.joue) parle();
  }

  // La page de l'application écoute aussi le clavier : tant qu'une vidéo est ouverte, il est à elle seule.
  document.body.addEventListener('keydown', e => {
    if (hote) e.stopPropagation();
    const [cible] = e.composedPath();
    if (!V || mode === 'affiche' || page.querySelector('dialog[open]') || cible.closest?.('input,button') || e.ctrlKey || e.metaKey || e.altKey) return;
    if (mode === 'question' && e.key.startsWith('Arrow') && J?.deplace) {
      e.preventDefault();
      J.deplace(e.key);
      return;
    }
    if (cible === V.toile && mode === 'question') return; // les flèches y déplacent le point
    const f = { ' ': bascule, ArrowRight: () => vise(debut[k] + tempsLecture() + 3, V.joue), ArrowLeft: () => vise(debut[k] + tempsLecture() - 3, V.joue) }[e.key];
    if (f) { e.preventDefault(); son.eveille(); f(); }
  }, { signal });
  document.addEventListener('visibilitychange', () => { if (document.hidden) { pause(); son.dors(); } else { son.eveille(); F.reveille(); } }, { signal });
  addEventListener('pagehide', memorise, { signal });

  /* ---------- les questions ---------- */
  const nombreQuestions = C.reduce((n, c) => n + c.questions.length, 0);
  let extraitDe = 0, enonce = 0, J = null;
  function ferme() { J?.fige?.(); J = null; halo.hidden = true; if (V) V.toile.inert = false; }
  function question(i, deja = false, reflexion = null) {
    const L = C[k].questions, q = reflexion ?? L[i], cle = `${C[k].id}-${i}`; ferme(); son.film(false); couleur('question'); let essais = 0, fini = false;
    enonce = i;
    const b = cree('div', `question ${q.type}`);
    if (reflexion) b.classList.add('reflexion');
    const rang = C.slice(0, k).reduce((n, c) => n + c.questions.length, i + 1);
    cree('p', 'rang-question', b).textContent = reflexion ? 'À vous de jouer' : `Question ${rang} sur ${nombreQuestions}`;
    const h = cree('h2', 'dit', b); cartes.range(); marque(h, q.texte); h.tabIndex = -1;
    const jeu = cree('div', q.type === 'choix' || q.type === 'toucher' ? 'jeu mots' : 'jeu', b), retour = cree('p', 'retour', b), actes = cree('div', 'actes', b); retour.setAttribute('role', 'status'); if (q.options) jeu.dataset.n = q.options.length;
    const dire = (s, ton) => { retour.className = `retour ${ton}`; redige(dis(retour, s)); lignes(b); if (!calme()) retour.animate([{ opacity: 0 }, { opacity: 1 }], { duration: 320 }); };
    const revoir = q.revoir === undefined ? null : bouton('mot petit', actes, 'Revoir', () => { extraitDe = i; film(); extrait = true; V.va(V.film.etapes[q.revoir].t); joue(q.revoir); }), voir = bouton('mot petit', actes, 'Réponse', () => { J.montre(); gagne(true); }); voir.hidden = true; if (revoir) revoir.hidden = !deja;
    const gagne = montree => {
      if (fini) return; fini = true; voix.tais();
      if (!reflexion) {
        if (!avancee.faits[cle]) avancee.note(cle, montree ? 3 : essais ? 2 : 1);
        etoiles();
      }
      maj(); J.fige?.(); halo.hidden = true; b.classList.add('gagne'); if (!montree) { son.joue('accord 6'); eclat(); }
      dire(q.bravo, 'bon'); actes.replaceChildren();
      memorise();
      if (reflexion) {
        bouton('mot suite action principale', actes, 'Voir la suite', () => {
          V.va(V.film.etapes[reflexion.apres + 1].t);
          film(); joue();
        }).focus({ preventScroll: true });
        return;
      }
      const reste = C[k].reflexions ? (i + 1 < L.length ? i + 1 : -1) : attend(k);
      bouton('mot suite action principale', actes, 'Continuer', () => { if (reste >= 0) { V.va(V.film.duree); question(reste); } else suite(); }).focus({ preventScroll: true });
    };
    const api = {
      q, V, dis, son, juste: () => gagne(false), note: s => dire(s, 'lu'),
      faux: s => { essais++; son.joue('grave'); dire(s, 'faux'); if (revoir) revoir.hidden = false; if (essais > 1) voir.hidden = false; },
      onde: (x, y) => { if (calme()) return; const o = cree('i', 'onde', toile); o.style.cssText = `left:${100 * x}%;top:${100 * y}%`; o.addEventListener('animationend', () => o.remove()); },
    };
    J = JEUX[q.type](api, jeu); mots.replaceChildren(b); lignes(b); pose('question');
    if (q.type !== 'image' && Number.isFinite(q.illustration)) {
      V.va(q.illustration);
      V.toile.inert = true;
    }
    // Un point à tirer se signale, tant que personne n'y a touché.
    const n = q.type === 'image' ? V.film.reglages.findIndex(r => r.nom === q.point) : -1;
    if (n >= 0) { const [x, y] = V.film.valeurs()[n]; halo.style.left = `${100 * x}%`; halo.style.top = `${100 * y}%`; halo.hidden = false; }
    if (reflexion) { voix.tais(); V.toile.inert = true; }
    maj(); if (!deja) son.joue('goutte 6');
    if (!calme()) b.animate([{ opacity: 0, transform: 'translateY(18px)', filter: 'blur(6px)' }, { opacity: 1, transform: 'none', filter: 'blur(0)' }], { duration: 560, easing: 'cubic-bezier(.2,.8,.3,1)' });
    h.focus({ preventScroll: true }); if (!deja) prononce(q.texte, i);
    memorise();
  }
  const finis = () => C.map((c, n) => c.questions.length > 0 && attend(n) < 0);
  const etoiles = () => { F.finis(finis()); const m = premiere(); F.borne(debut[m] + C[m].duree); };
  const eclat = () => { page.classList.remove('eclat'); void page.offsetWidth; page.classList.add('eclat'); };

  /* ---------- la fin ---------- */
  function conclut() {
    ferme(); son.film(false); couleur('retenir'); const n = C.reduce((s, c) => s + c.questions.length, 0), bon = Object.values(avancee.faits).filter(x => x === 1).length;
    const b = cree('div', 'bilan'), r = cree('div', '', b); encadre(r); const h = annonce(r, 'À retenir', 'h2'); h.tabIndex = -1;
    const u = cree('ul', '', r); for (const s of video.retenir) marque(cree('li', '', u), s);
    cree('p', 'compte', b).textContent = bon === n ? `Vos ${n} réponses sont justes du premier coup.` : `${bon} ${bon > 1 ? 'réponses justes' : 'réponse juste'} du premier coup, sur ${n}.`;
    if (explore) bouton('mot suite', b, 'Expérience libre', explore);
    const a = cree('div', 'actes', b); bouton('mot petit', a, 'Revoir la vidéo', () => vise(0, true)); bouton('mot petit', a, 'Refaire les questions', () => { avancee.efface(); etoiles(); vise(0, true); }); if (sortie) bouton('mot petit', a, sortie.nom, sortie.va);
    mots.replaceChildren(b); lignes(b); pose('bilan'); maj(); expose(r, { genre: 'retenir', attend: 260, duree: 9000 }); son.joue('accord 4'); h.focus({ preventScroll: true });
    memorise();
  }

  /* ---------- l'affiche ---------- */
  if (calcul) chargerCalcul(calcul).catch(() => {}); // il arrive pendant le film ; sans lui, une réponse se compare telle qu'elle est écrite
  await Promise.all([manim && chargerManim(manim), ...['440 16px Jakarta', '16px KaTeX_Main', '16px KaTeX_Math'].map(f => document.fonts.load(f).catch(() => {}))]);
  // Les pages déjà distribuées peuvent encore utiliser un module sans manim_parole.
  prof = await ouvreParole().catch(() => null);
  haut = deboutDe(); large = largeDe(); regleSon(reglage); etoiles();
  let depart, libelle, avance, reprise;
  const b = cree('div', 'affiche', mots);
  dis(cree('h1', '', b), video.titre);
  cree('p', 'sous', b).textContent = video.sous;
  const detail = cree('p', 'reprise', b);
  const actions = cree('div', 'lancement', b);
  const lance = bouton('mot suite action principale', actions, '', () => { son.eveille(); commence(); });
  const plan = boutonPlan(actions);
  if (explore) {
    b.classList.add('avec-experience');
    bouton('mot petit', b, 'Expérience libre', explore);
  }

  // Consulter le sommaire ne recrée ni le jeu ni le film. Une pause volontaire
  // reste une pause. Une narration en cours reprend au même échantillon.
  function suspend() {
    const actif = mode === 'affiche' ? depart : k;
    const lecture = enLecture(), parole = voix.parle, etat = mode;
    const nom = etat === 'affiche' ? libelle : etat === 'question' ? 'Retour à la question'
      : etat === 'bilan' ? 'Revoir la vidéo' : 'Reprendre';
    pause();
    return {
      actif, faits: avancee.faits, finis: finis(), limite: premiere(), libelle: nom,
      retour(i, action) {
        if (document.hidden) return;
        son.eveille();
        if (etat === 'affiche') {
          if (i !== null || action) commence(i);
        } else if (i !== null) vise(debut[i], true);
        else if (etat === 'bilan' && action) vise(0, true);
        else if (mode === 'question') {
          if (enonce >= 0 && parole && etat === mode) prononce(C[k].questions[enonce].texte, enonce);
        } else if (etat === 'film' && (lecture || action)) joue(extrait ? V.rang() : -1, parole || !lecture);
      },
    };
  }
  let parti = false;
  async function commence(choix = null) {
    if (parti || lance.disabled) return;
    parti = true;
    plan.disabled = lance.disabled = true;
    son.joue('accord 1');
    const n = choix ?? depart, retour = choix === null ? reprise : null;
    try { if (!await monte(n, retour?.temps ?? 0)) return; } catch (e) { parti = false; plan.disabled = lance.disabled = false; throw e; }
    if (enregistree) {
      const numero = retour?.mode === 'question' ? V.film.etapes.length + retour.question : V.rang();
      voix.restaure(C[n].narration, numero, retour?.voix);
    }
    if (retour?.mode === 'reflexion' && prochaine()?.apres === V.rang()) {
      mesure.unobserve(b);
      ecrisOu(n);
      question(-1, true, prochaine());
    } else if (retour?.mode === 'question') {
      mesure.unobserve(b);
      ecrisOu(n);
      question(retour.question);
    } else {
      // Une voix système ne communique pas sa position précise.
      if (retour && !enregistree) V.va(V.film.etapes[V.rang()]?.t ?? 0);
      film(); joue();
    }
    prepare(n + 1);
  }
  async function accueil() {
    const position = retrouvePosition(C, avancee.point, attend), fini = position?.mode === 'bilan';
    reprise = fini ? null : position;
    depart = reprise?.n ?? 0;
    avance = debut[depart] + (reprise?.temps ?? 0);
    libelle = fini ? 'Revoir' : reprise ? 'Reprendre' : 'Commencer';
    lance.textContent = libelle;
    detail.hidden = !reprise;
    if (reprise) dis(detail, `${horloge(Math.floor(avance))} · ${C[depart].titre}`);
    plan.disabled = lance.disabled = true;
    mots.replaceChildren(b);
    pose('affiche');
    mesure.observe(b);
    if (await monte(...(video.affiche ?? [N - 1, C[N - 1].duree]))) {
      compose(); prepare(depart); plan.disabled = lance.disabled = false;
    }
  }
  async function arrete() {
    if (!V || mode === 'affiche') return;
    pause();
    voix.tais();
    clearTimeout(repos);
    tire = null;
    laisse();
    ferme();
    cartes.range();
    extrait = parti = dessus = false;
    couleur('');
    await accueil();
    if (!signal.aborted) lance.focus({ preventScroll: true });
  }
  await accueil();
  if (!hote) document.documentElement.dataset.pret = '1';
  return {
    /** Arrête le film, le son et les écouteurs : la page peut disparaître. */
    quitte() { memorise(); fin.abort(); clearTimeout(geste); mesure.disconnect(); ferme(); pause(); tour++; laisse(); clearTimeout(repos); prochain?.v.then(jette, () => {}); prochain = null; jette(V); V = null; son.ferme(); if (document.fullscreenElement === document.documentElement) document.exitFullscreen().catch(() => {}); },
  };
}

/** Un ciel de nuit, peint une fois : des étoiles rares, qui dérivent lentement. */
/** Un carreau de bruit, clair ou sombre, à peine un niveau sur 255 : l'œil ne le voit pas, les bandes des dégradés disparaissent. */
function grain() {
  const c = document.createElement('canvas'); c.width = c.height = 192; const g = c.getContext('2d'), i = g.createImageData(192, 192); let s = 91;
  for (let k = 0; k < i.data.length; k += 4) { s = (Math.imul(s, 1664525) + 1013904223) >>> 0; i.data[k] = i.data[k + 1] = i.data[k + 2] = s >>> 31 ? 255 : 0; i.data[k + 3] = 1 + ((s >>> 16) % 4); }
  g.putImageData(i, 0, 0); return `url(${c.toDataURL()}) 0 0/${192 / (devicePixelRatio || 1)}px`;
}
function ciel(c) {
  // Peint aux points exacts de l'écran : une étoile reste une étoile, même en 4K.
  const D = devicePixelRatio || 1, W = Math.min(5600, innerWidth * 1.08 * D), H = Math.min(3400, innerHeight * 1.08 * D), E = Math.max(D, H / 1000); Object.assign(c, { width: Math.round(W), height: Math.round(H) }); const g = c.getContext('2d'); let s = 47; const a = () => ((s = (Math.imul(s, 1664525) + 1013904223) >>> 0) / 4294967296);
  for (let i = 0; i < 190; i++) { g.globalAlpha = 0.08 + 0.34 * a() ** 2; g.fillStyle = '#cde6ff'; g.beginPath(); g.arc(W * a(), H * a(), E * (0.45 + a()), 0, 7); g.fill(); }
}
