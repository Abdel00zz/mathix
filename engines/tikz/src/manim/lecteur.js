// Lecteur d'une scène Manim : un canevas, la phrase de l'étape, et les commandes d'un film.
// L'image ne dépend que de l'instant : on va d'un bout à l'autre sans rien rejouer.
import { ouvrirManim } from './moteur.js';
import { ecrisPhrase, nue } from './phrase.js';
import { filmer } from './video.js';

const icone = (d, plein = true) => `<svg width="18" height="18" viewBox="0 0 24 24" aria-hidden="true" ${plein ? 'fill="currentColor"' : 'fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"'}><path d="${d}"/></svg>`;
const JOUE = icone('M7 4.5v15a1 1 0 0 0 1.5.86l12-7.5a1 1 0 0 0 0-1.72l-12-7.5A1 1 0 0 0 7 4.5z'), PAUSE = icone('M6 4h4v16H6zM14 4h4v16h-4z'), REPRISE = icone('M4 4v6h6M4.5 14a8 8 0 1 0 1.4-7.3L4 10', false);
const STYLE = `
:host{display:block;font:15px/1.5 inherit;color:var(--ink,#19243a);container-type:inline-size}
*{box-sizing:border-box}[hidden]{display:none!important}
canvas{border-radius:10px;background:#fff;cursor:pointer;touch-action:manipulation}
.phrase{min-height:3em;margin:10px 2px 6px;display:flex;align-items:center;justify-content:center;text-align:center;text-wrap:balance;font-size:clamp(14px,2.6cqw,17px)}
.dit-rouge{color:var(--dit-rouge,#c32f3c)}.dit-bleu{color:var(--dit-bleu,#1c4688)}
.barre{display:flex;align-items:center;gap:8px}
button{flex:none;display:grid;place-items:center;width:44px;height:44px;padding:0;border:1px solid var(--line,#dfe5ee);border-radius:50%;background:var(--surface,#fff);color:inherit;cursor:pointer}
button:hover{border-color:var(--accent,#2850c0)}
button.joue{background:var(--accent,#2850c0);border-color:transparent;color:#fff}
:focus-visible{outline:2px solid var(--accent,#2850c0);outline-offset:2px}
.piste{position:relative;flex:1;height:44px;touch-action:none;cursor:pointer;border-radius:8px}
.rail{position:absolute;inset:20px 0;border-radius:2px;background:color-mix(in srgb,currentColor 16%,transparent)}
.fait{position:absolute;inset:0 auto 0 0;border-radius:2px;background:var(--accent,#2850c0)}
.borne{position:absolute;top:-4px;width:3px;height:12px;margin-left:-1.5px;border-radius:2px;background:color-mix(in srgb,currentColor 55%,var(--surface,#fff))}
.temps{flex:none;min-width:5.6em;text-align:right;font-size:13px;font-variant-numeric:tabular-nums;opacity:.75}
.regles{display:grid;gap:4px;margin:8px 2px 0}
.regles label{display:grid;grid-template-columns:minmax(4em,auto) 1fr 3.4em;align-items:center;gap:10px;min-height:44px}
.regles output{text-align:right;font-variant-numeric:tabular-nums}
input{width:100%;height:44px;margin:0;background:none;accent-color:var(--accent,#2850c0);cursor:pointer}
@container(max-width:420px){.temps{display:none}}`;
/** Au-delà de cette largeur (4K), l'œil ne gagne plus rien. */
const LARGEUR_MAX = 3840;
const mn = (t) => `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, '0')}`;

/**
 * L'image d'une scène et son horloge, sans aucune commande : ce que partagent le lecteur de l'Atelier et une fiche.
 * Options : sombre, depart (secondes), nu (le fond ordinaire laisse voir la page), tenue(n) (secondes où la phrase `n` reste
 * au moins à l'écran avant l'étape suivante), surEtat() (à chaque changement), surFin() (la lecture est arrivée au bout), surFaute(e).
 */
export async function monterImage(hote, source, { sombre = false, depart = 0, nu = false, module, tenue, surEtat, surFin, surFaute } = {}) {
  const film = await ouvrirManim(source, { sombre, ...(module && { module }) });
  const toile = document.createElement('canvas'), ctx = toile.getContext('2d', { alpha: nu });
  const { duree, cadre, etapes } = film;
  const fixe = film.type === 'figure'; // rien ne bouge : l'image finale, sans lecture
  let t = fixe ? duree : Math.min(depart, duree), regle = false, joue = false, avant = 0, rendez = 0, peint = -1, ferme = false, borne = duree, vu = 0, finesse = 1, rythme = 0;

  const rang = (x = t) => { let i = etapes.length; while (i && etapes[i - 1].t > x + 1e-6) i--; return i - 1; };
  /** Dernier instant de l'étape `i` : juste avant que la suivante ne commence. */
  const bout = (i) => (etapes[i + 1] ? etapes[i + 1].t - 1e-4 : duree);
  function peins(force) {
    if (regle) { if (force) film.dessineReglee(ctx, nu); return; }
    if (!force && peint >= 0 && (peint === t || film.repos(peint, t))) { peint = t; return; }
    try { film.dessine(ctx, t, nu); peint = t; } catch (e) { pause(); surFaute?.(e); }
  }
  function image(x) {
    rendez = 0;
    if (ferme || !joue) return;
    // Un onglet qui revient au premier plan ne saute pas une partie du film.
    const dt = Math.min(0.1, (x - (avant || x)) / 1000), i = rang();
    allege(dt);
    avant = x;
    vu += dt;
    // Une phrase reste le temps d'être lue : le film attend à la fin de son étape.
    t = Math.min(borne, t + dt, tenue && vu < tenue(i) ? Math.max(t, bout(i)) : duree);
    if (rang() !== i) vu = 0;
    if (t >= borne) { joue = false; nette(); }
    peins();
    surEtat?.();
    if (joue) rendez = requestAnimationFrame(image); else if (t >= borne) surFin?.();
  }
  /** Joue jusqu'à la fin, ou jusqu'au bout de l'étape `seule`. */
  function lis(seule = -1) {
    if (ferme || fixe) return;
    quitte();
    borne = seule < 0 ? duree : bout(seule);
    if (joue) return;
    if (t >= duree) { t = 0; vu = 0; } else if (t >= bout(rang()) - 1e-6) vu = Infinity; // l'élève relance : il a lu
    joue = true; avant = 0;
    surEtat?.();
    rendez = requestAnimationFrame(image);
  }
  /** Un appareil trop lent joue avec un peu moins de pixels ; l'image arrêtée retrouve toute sa netteté. */
  function allege(dt) {
    if (dt > 0) rythme += (dt - rythme) * 0.08;
    if (rythme < 0.03 || finesse < 0.5) return;
    finesse *= 0.75;
    rythme = 0;
    taille();
  }
  function nette() { if (finesse < 1) { finesse = 1; taille(); } }
  function pause() { nette(); joue = false; cancelAnimationFrame(rendez); rendez = 0; surEtat?.(); }
  /** L'élève a réglé la figure ; le film reprend ses droits dès qu'on le relance. */
  function quitte() { if (regle) { regle = false; peint = -1; } }
  /** Un curseur de lecture parcourt le film. Les autres réglages agissent sur la pose finale. */
  function change(k, x, y) {
    if (ferme) return;
    if (joue) pause();
    const r = film.reglages[k];
    if (r?.lecture && duree > 0) { va(duree * (x - r.min) / (r.max - r.min)); return; }
    t = duree;
    const neuf = !regle;
    regle = true;
    try { film.regle(ctx, k, x, y, nu); } catch (e) { surFaute?.(e); }
    if (neuf) surEtat?.();
  }
  function va(x) { quitte(); t = Math.max(0, Math.min(duree, x)); avant = 0; vu = 0; peins(); surEtat?.(); }
  let exacte = 0; // largeur en points de l'écran, donnée par le navigateur
  function taille() {
    // Un point du dessin pour un point de l'écran : ni flou, ni travail perdu.
    // Le compte exact du navigateur corrige l'arrondi, jamais plus : certains le donnent sans la densité de l'écran.
    const large = toile.clientWidth * (devicePixelRatio || 1), l = Math.round(Math.min(LARGEUR_MAX, (Math.abs(exacte - large) < 3 ? exacte : large) * finesse));
    if (!l || toile.width === l) return;
    toile.width = l;
    toile.height = Math.round((l * cadre[1]) / cadre[0]);
    peins(true);
  }
  toile.style.cssText = `display:block;width:100%;aspect-ratio:${cadre[0]}/${cadre[1]}`;
  hote.append(toile);
  const mesure = new ResizeObserver(([e]) => { exacte = e?.devicePixelContentBoxSize?.[0].inlineSize ?? 0; taille(); });
  try { mesure.observe(toile, { box: 'device-pixel-content-box' }); } catch { mesure.observe(toile); }
  taille();
  return {
    film, toile, lis, pause, va, rang, change,
    get temps() { return t; },
    get joue() { return joue; },
    get ferme() { return ferme; },
    repeins() { if (!ferme) peins(true); },
    detruis() { ferme = true; joue = false; cancelAnimationFrame(rendez); mesure.disconnect(); film.ferme(); toile.remove(); },
  };
}

/* ---------- figure dynamique : ce que l'élève règle ---------- */
const lit = (x) => (Math.round(x * 1000) / 1000).toLocaleString('fr-FR');
/** Points à tirer sur l'image `V`, et curseurs ajoutés à `hote`. Rend `tenu()` : vrai si le dernier clic finissait un geste. */
export function monterReglages(V, hote) {
  const { film, toile } = V, L = film.reglages.map((r, k) => ({ ...r, k })), points = L.filter((r) => r.genre === 'point');
  const change = (k, x, y) => {
    V.change(k, x, y);
    if (L[k].lecture && film.duree > 0) { actualise(); return; }
    const v = film.valeurs();
    for (const r of L) { if (r.champ) { r.champ.value = v[r.k][0]; r.sortie.textContent = lit(v[r.k][0]); } else [r.x, r.y] = v[r.k]; }
  };
  for (const r of L.filter((x) => x.genre === 'curseur')) {
    const ligne = document.createElement('label'), nom = document.createElement('span');
    r.champ = Object.assign(document.createElement('input'), { type: 'range', min: r.min, max: r.max, step: r.pas, value: r.valeur });
    r.sortie = document.createElement('output');
    nom.textContent = r.texte;
    r.champ.oninput = () => change(r.k, +r.champ.value);
    r.sortie.textContent = lit(r.valeur);
    ligne.append(nom, r.champ, r.sortie);
    hote.append(ligne);
  }
  const lies = L.filter(r => r.lecture && film.duree > 0);
  function actualise() {
    for (const r of lies) {
      const x = r.min + V.temps / film.duree * (r.max - r.min);
      const valeur = Math.min(r.max, r.min + Math.round((x - r.min) / r.pas) * r.pas);
      if (valeur !== r.affiche) {
        r.affiche = valeur;
        r.champ.value = valeur;
        r.sortie.textContent = lit(valeur);
      }
    }
  }
  actualise();
  let tire = null, tenu = false;
  if (points.length) {
    const place = (e) => { const b = toile.getBoundingClientRect(); return [(e.clientX - b.left) / b.width, (e.clientY - b.top) / b.height, b]; };
    /** Point le plus proche du doigt, à portée d'un pouce ; pendant le film, rien ne s'attrape. */
    const attrape = (e) => {
      if (V.joue || V.temps < film.duree) return null;
      const [x, y, b] = place(e);
      return points.map((p) => [Math.hypot((p.x - x) * b.width, (p.y - y) * b.height), p]).filter(([d]) => d < 28).sort((a, c) => a[0] - c[0])[0]?.[1] ?? null;
    };
    toile.tabIndex = 0;
    toile.style.touchAction = 'pan-y pinch-zoom';
    toile.addEventListener('pointerdown', (e) => { tire = attrape(e); tenu = !!tire; if (tire) { toile.setPointerCapture(e.pointerId); e.preventDefault(); } });
    toile.addEventListener('pointermove', (e) => { if (tire) { const [x, y] = place(e); change(tire.k, x, y); } else if (e.pointerType === 'mouse') toile.style.cursor = attrape(e) ? 'grab' : ''; });
    for (const n of ['pointerup', 'pointercancel']) toile.addEventListener(n, () => { tire = null; });
    // Un doigt posé sur un point le tire ; ailleurs, la page défile.
    toile.addEventListener('touchstart', (e) => { if (attrape(e.touches[0])) e.preventDefault(); }, { passive: false });
    // Sans souris, les flèches déplacent le premier point.
    toile.addEventListener('keydown', (e) => {
      const d = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[e.key], [p] = points, u = Math.max(0.02, (p.pas || 0) / film.cadre[0]);
      if (!d) return;
      e.preventDefault();
      e.stopPropagation();
      change(p.k, p.x + d[0] * u, p.y + (d[1] * u * film.cadre[0]) / film.cadre[1]);
    });
  }
  return { actualise, tenu() { const x = tenu; tenu = false; return x; } };
}

/** Monte le lecteur dans `hote`. Options : sombre, auto (lecture dès l'ouverture), depart (secondes), surFaute(e). */
export async function monterManim(hote, source, { sombre = false, auto = true, depart = 0, module, surFaute } = {}) {
  const boite = document.createElement('div'), ombre = boite.attachShadow({ mode: 'open' });
  ombre.innerHTML = `<style>${STYLE}</style><div class="image"></div><div class="regles" hidden></div><p class="phrase" aria-live="polite"><span></span></p>
<div class="barre"><button type="button" class="joue"></button><button type="button" class="etape" aria-label="Étape suivante">${icone('M5 4.5v15a1 1 0 0 0 1.5.86L17 13.4V19a1 1 0 0 0 2 0V5a1 1 0 0 0-2 0v5.6L6.5 3.64A1 1 0 0 0 5 4.5z')}</button>
<div class="piste" role="slider" tabindex="0" aria-label="Moment de la scène" aria-valuemin="0"><div class="rail"><div class="fait"></div></div></div><span class="temps"></span></div>`;
  const q = (s) => ombre.querySelector(s), bouton = q('.joue'), piste = q('.piste'), fait = q('.fait'), phrase = q('.phrase span'), temps = q('.temps');
  let V = null; // une faute dès la première image arrive avant les commandes
  V = await monterImage(q('.image'), source, { sombre, depart, module, surFaute, surEtat: () => { if (V) commandes(); } });
  const { film, toile, pause, va, rang } = V, { duree, cadre, etapes } = film, fin = Math.max(duree, 0.001), lis = () => V.lis();
  toile.setAttribute('role', 'img');
  piste.setAttribute('aria-valuemax', duree.toFixed(1));
  q('.phrase').hidden = !etapes.length;
  q('.etape').hidden = etapes.length < 2;
  q('.rail').insertAdjacentHTML('beforeend', etapes.filter((e) => e.t > 0.05).map((e) => `<i class="borne" style="left:${(100 * e.t) / fin}%"></i>`).join(''));
  // Une figure fixe n'a pas de commandes ; une figure dynamique ajoute les siennes sous l'image.
  const filme = film.type !== 'figure' && duree > 0;
  q('.barre').hidden = !filme;
  const main = film.reglages.length ? monterReglages(V, q('.regles')) : null;
  q('.regles').hidden = !q('.regles').childElementCount;
  const calme = matchMedia('(prefers-reduced-motion: reduce)').matches;
  let visible = true;

  function commandes() {
    const t = V.temps, ecrit = etapes[rang()]?.texte ?? '', dit = nue(ecrit);
    main?.actualise();
    if (phrase.dataset.dit !== ecrit) {
      phrase.dataset.dit = ecrit;
      // Le DOM fantôme ne reçoit pas la feuille KaTeX de l'Atelier. MathML y reste autonome.
      ecrisPhrase(phrase, ecrit, (el, tex) => {
        if (globalThis.katex) globalThis.katex.render(tex, el, { output: 'mathml', throwOnError: false });
        else el.textContent = tex;
      });
    }
    if (toile.ariaLabel !== (dit || 'Scène animée')) toile.setAttribute('aria-label', dit || 'Scène animée');
    fait.style.width = `${(100 * t) / fin}%`;
    piste.setAttribute('aria-valuenow', t.toFixed(1));
    piste.setAttribute('aria-valuetext', `${mn(t)} sur ${mn(duree)}${dit ? `, ${dit}` : ''}`);
    temps.textContent = `${mn(t)} / ${mn(duree)}`;
    const [d, n] = V.joue ? [PAUSE, 'Mettre en pause'] : t >= duree ? [REPRISE, 'Revoir la scène'] : [JOUE, 'Lire la scène'];
    if (bouton.ariaLabel !== n) { bouton.innerHTML = d; bouton.ariaLabel = n; }
  }
  const suivante = (s) => { const t = V.temps, i = rang(); va(s > 0 ? etapes[i + 1]?.t ?? duree : etapes[t - (etapes[i]?.t ?? 0) > 0.6 ? i : i - 1]?.t ?? 0); };

  bouton.onclick = () => (V.joue ? pause() : lis());
  toile.onclick = () => { if (filme && !main?.tenu()) bouton.onclick(); };
  if (!filme) toile.style.cursor = 'default';
  q('.etape').onclick = () => suivante(1);
  const vise = (e) => { const r = piste.getBoundingClientRect(); va(((e.clientX - r.left) / r.width) * duree); };
  let reprend = false;
  // Une manipulation hors cadre annule la reprise automatique au retour dans la fenêtre.
  q('.regles').addEventListener('input', () => { reprend = false; });
  piste.onpointerdown = (e) => { reprend = V.joue; pause(); piste.setPointerCapture(e.pointerId); vise(e); };
  piste.onpointermove = (e) => { if (piste.hasPointerCapture(e.pointerId)) vise(e); };
  piste.onpointerup = piste.onpointercancel = () => { if (reprend && V.temps < duree) lis(); reprend = false; };
  ombre.addEventListener('keydown', (e) => {
    if (!filme || e.target.matches('input')) return;
    const s = { ArrowRight: () => va(V.temps + 1), ArrowLeft: () => va(V.temps - 1), Home: () => va(0), End: () => va(duree), PageDown: () => suivante(1), PageUp: () => suivante(-1), ' ': () => (V.joue ? pause() : lis()) }[e.key];
    if (s && !(e.key === ' ' && e.target.matches('button'))) { e.preventDefault(); s(); }
  });
  hote.replaceChildren(boite);
  // Hors de l'écran, le film s'arrête ; il reprend où il en était.
  const oeil = new IntersectionObserver(([e]) => { if (visible === e.isIntersecting) return; visible = e.isIntersecting; if (!visible && V.joue) { pause(); reprend = true; } else if (visible && reprend) { reprend = false; lis(); } });
  oeil.observe(boite);
  if (calme && !depart) va(duree);
  commandes();
  if (auto && !calme) lis();

  /** Filme le canevas pendant que la scène se joue : pour un navigateur qui ne code pas image par image. */
  async function enDirect() {
    const type = ['video/mp4;codecs=avc1.640028', 'video/webm;codecs=vp9', 'video/webm'].find((x) => globalThis.MediaRecorder?.isTypeSupported(x));
    if (!type) throw new Error('Ce navigateur ne sait pas enregistrer une vidéo.');
    const c = Object.assign(document.createElement('canvas'), { width: 1920, height: Math.round((1920 * cadre[1]) / cadre[0] / 2) * 2 }), g = c.getContext('2d', { alpha: false });
    film.dessine(g, 0);
    const e = new MediaRecorder(c.captureStream(60), { mimeType: type, videoBitsPerSecond: 16e6 }), l = [];
    e.ondataavailable = (x) => l.push(x.data);
    const fini = new Promise((ok) => { e.onstop = ok; });
    e.start();
    const t0 = performance.now();
    await new Promise((ok) => { const f = () => { const x = (performance.now() - t0) / 1000; if (V.ferme) return ok(); film.dessine(g, Math.min(x, duree)); if (x > duree + 0.4) ok(); else requestAnimationFrame(f); }; f(); });
    e.stop();
    await fini;
    return { fichier: new Blob(l, { type: type.split(';')[0] }), largeur: c.width, hauteur: c.height };
  }

  return {
    film, toile, lis, pause, va,
    get temps() { return V.temps; },
    get joue() { return V.joue; },
    /**
     * Enregistre la scène entière. Rend { fichier, largeur, hauteur }. Image par image quand le navigateur sait coder du MP4 ;
     * sinon en temps réel, en 1920 points de large.
     */
    async video({ largeur = 3840, surAvance } = {}) {
      pause();
      try {
        const v = await filmer(film, { largeur, surAvance, arret: () => V.ferme });
        return v ?? await enDirect();
      } finally { V.repeins(); }
    },
    ferme() { oeil.disconnect(); V.detruis(); boite.remove(); },
  };
}
