// Lecteur d'une scène Manim : un canevas, la phrase de l'étape, et les commandes d'un film.
// L'image ne dépend que de l'instant : on va d'un bout à l'autre sans rien rejouer.
import { ouvrirCarte, surfaceDeCarte } from './carte.js';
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
/** Un écran 5K se dessine point pour point. Au-delà, la mémoire de la carte coûte plus que l'œil ne gagne. */
const POINTS_MAX = 16e6, COTE_MAX = 8192;
const mn = (t) => `${Math.floor(t / 60)}:${String(Math.floor(t % 60)).padStart(2, '0')}`;

/**
 * L'image d'une scène et son horloge, sans aucune commande : ce que partagent le lecteur de l'Atelier et une fiche.
 * Options : sombre, soin (bouts et angles ronds pour les traits dont la scène n'a rien dit), depart (secondes), nu (le fond ordinaire laisse voir la page), tenue(n) (secondes où la phrase `n` reste
 * au moins à l'écran avant l'étape suivante ; Infinity : tant qu'une voix parle), surSon(nom, force) (un `self.add_sound` que la lecture vient d'atteindre), densite (points du dessin par point de la page, au moins : 2 adoucit les courbes sur un écran ordinaire ; la lecture y renonce si l'appareil peine),
 * largeurMin (largeur de calcul en pixels à conserver en mouvement, dans les limites de la toile),
 * photos ({ nom: adresse } des images que la scène montre avec ImageMobject), carte (faux : sans la carte graphique), surEtat() (à chaque changement), surFin() (la lecture est arrivée au bout), surFaute(e).
 */
export async function monterImage(hote, source, { sombre = false, soin = false, depart = 0, nu = false, carte = true, densite = 1, largeurMin = 0, module, photos, tenue, surSon, surEtat, surFin, surFaute } = {}) {
  const [film, gpu] = await Promise.all([ouvrirManim(source, { sombre, soin, photos, ...(module && { module }) }), carte ? ouvrirCarte() : null]);
  const toile = document.createElement('canvas');
  const { duree, cadre, etapes } = film;
  const fixe = film.type === 'figure'; // rien ne bouge : l'image finale, sans lecture
  let t = fixe ? duree : Math.min(depart, duree), regle = false, joue = false, avant = 0, rendez = 0, peint = -1, ferme = false, borne = duree, vu = 0, finesse = 1, rythme = 0, lourd = false, fois = 1;

  const rang = (x = t) => { let i = etapes.length; while (i && etapes[i - 1].t > x + 1e-6) i--; return i - 1; };
  /** Dernier instant de l'étape `i` : juste avant que la suivante ne commence. */
  const bout = (i) => (etapes[i + 1] ? etapes[i + 1].t - 1e-4 : duree);
  // Une étiquette garde sa taille à l'écran quand la page agrandit ou réduit la toile.
  let zoom = 1, suivi = 0, tour = 0;
  function ajuste() {
    const l = toile.offsetWidth, z = l ? Math.round(200 * Math.max(0.8, Math.min(1.5, toile.getBoundingClientRect().width / l))) / 200 : zoom;
    if (z === zoom) return false;
    return film.agrandi(zoom = z);
  }
  /** La page déplace la toile : tant que dure le mouvement, l'image arrêtée suit. Une image en lecture se redessine déjà. */
  function suis() { suivi = requestAnimationFrame(suis); if (!joue && !ferme) peins(); }
  const bouge = (e) => e.propertyName === 'transform' && e.target.contains?.(hote); // c'est un parent de la toile qui se déplace
  const part = (e) => { if (!suivi && bouge(e)) suis(); };
  const arrive = (e) => { if (bouge(e)) { cancelAnimationFrame(suivi); suivi = 0; if (!ferme) peins(); } };
  const ecoute = (f) => { for (const [n, g] of [['transitionrun', part], ['transitionend', arrive], ['transitioncancel', arrive]]) document[f](n, g); };
  ecoute('addEventListener');
  function peins(force) {
    if ((!joue || suivi || tour++ % 12 === 0) && ajuste()) force = true;
    if (regle) { if (force) film.dessineReglee(ctx, nu); return; }
    if (!force && peint >= 0 && (peint === t || film.repos(peint, t))) { peint = t; return; }
    try { film.dessine(ctx, t, nu); peint = t; } catch (e) { pause(); surFaute?.(e); }
  }
  let prepare = 0;
  /** Une simulation se rejoue jusqu'à l'instant voulu : vrai quand elle y est. Le calcul se fait par morceaux, la page reste libre. */
  function prete() { try { return film.approche(t) === 0; } catch (e) { pause(); surFaute?.(e); return true; } }
  function attends() {
    prepare = 0;
    if (ferme || joue || regle) return;
    if (prete()) { toile.removeAttribute('aria-busy'); peins(true); return; }
    toile.setAttribute('aria-busy', 'true');
    prepare = requestAnimationFrame(attends);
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
    const de = t;
    t = Math.min(borne, t + dt, tenue && vu < tenue(i) ? Math.max(t, bout(i)) : duree);
    // Une simulation trop lourde pour cet appareil ralentit le film : aucune image ne manque.
    if (!prete()) { if (joue) { t = de; rendez = requestAnimationFrame(image); } return; }
    if (surSon) for (const s of film.sons ?? []) if (s.t >= de && s.t < t) surSon(s.nom, s.force);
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
    joue = true; avant = 0; rythme = 0;
    if (lourd) taille();
    surEtat?.();
    rendez = requestAnimationFrame(image);
  }
  /** Un appareil trop lent joue avec un peu moins de pixels ; l'image arrêtée retrouve toute sa netteté. */
  function allege(dt) {
    if (ctx.canvas.width <= largeurMin) return;
    if (dt > 0) rythme += (dt - rythme) * 0.08;
    // D'abord les points en plus, que l'œil voit à peine en mouvement ; ensuite seulement ceux de l'écran.
    if (fois > 1 ? rythme < 0.021 : rythme < 0.03 || finesse < 0.5) return;
    if (fois > 1) lourd = true; else finesse *= 0.75;
    rythme = 0;
    taille();
  }
  /** La carte graphique est partie. Si aucune ne la remplace, un canevas ordinaire se pose sur la toile, qui garde les gestes. */
  function reprise(vivante) {
    if (ferme) return;
    if (!vivante) {
      ctx.ferme();
      const c = document.createElement('canvas');
      c.setAttribute('aria-hidden', 'true');
      toile.after(c);
      ctx = c.getContext('2d', { alpha: nu });
      taille();
    }
    peins(true);
  }
  // Une image fixe ne se dessine qu'une fois : elle ne réveille pas la carte.
  let ctx = (gpu && !(fixe && !film.reglages.length) && surfaceDeCarte(gpu, toile, nu, reprise)) || toile.getContext('2d', { alpha: nu, willReadFrequently: !!fixe }); // une image fixe est peinte une fois, par le processeur : ses bords sont plus fins
  function nette() { finesse = 1; if (!ferme) taille(); }
  function pause() { joue = false; nette(); cancelAnimationFrame(rendez); rendez = 0; surEtat?.(); }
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
  function va(x) { quitte(); t = Math.max(0, Math.min(duree, x)); avant = 0; vu = 0; if (prete()) peins(); else if (!prepare) prepare = requestAnimationFrame(attends); surEtat?.(); }
  let exacte = 0; // largeur en points de l'écran, donnée par le navigateur
  function taille() {
    // Un nombre entier de points du dessin pour un point de l'écran : ni flou, ni travail perdu.
    // Le compte exact du navigateur corrige l'arrondi, jamais plus : certains le donnent sans la densité de l'écran.
    const dpr = devicePixelRatio || 1, large = toile.clientWidth * dpr, juste = Math.abs(exacte - large) < 3 ? exacte : large, haute = cadre[1] / cadre[0];
    fois = joue && lourd ? 1 : Math.max(1, Math.ceil(densite / dpr - 0.01));
    while (fois > 1 && ((fois * juste) ** 2 * haute > POINTS_MAX || fois * juste > COTE_MAX)) fois--;
    // Un hôte masqué ne réserve pas de surface UHD tant qu'il n'a pas de largeur.
    if (!juste) return;
    // Au-delà de deux points calculés par point de l'écran, le navigateur en saute quand il réduit l'image : les courbes reprennent des marches.
    const l = Math.round(Math.min(Math.max(Math.min(largeurMin, 2 * juste), juste * fois * finesse), COTE_MAX, Math.sqrt(POINTS_MAX / haute)));
    const c = ctx.canvas;
    if (c !== toile) c.style.cssText = `position:absolute;left:${toile.offsetLeft}px;top:${toile.offsetTop}px;width:${toile.offsetWidth}px;height:${toile.offsetHeight}px;pointer-events:none`;
    if (!l || c.width === l) return;
    c.width = l;
    c.height = Math.round((l * cadre[1]) / cadre[0]);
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
    detruis() { ferme = true; joue = false; cancelAnimationFrame(rendez); cancelAnimationFrame(prepare); cancelAnimationFrame(suivi); ecoute('removeEventListener'); mesure.disconnect(); ctx.ferme?.(); if (ctx.canvas !== toile) ctx.canvas.remove(); film.ferme(); toile.remove(); },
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
  // Un point se déplace quand le film est fini, ou arrêté sur une pause qui le demande (`V.libre`). Un film amené à sa fin par un calcul peut s'arrêter à un arrondi près.
  const fini = () => !V.joue && (V.libre === true || V.temps >= film.duree - 1e-6);
  function deplace(touche) {
    const d = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] }[touche], [p] = points;
    if (!d || !p || !fini()) return false;
    const u = Math.max(0.02, (p.pas || 0) / film.cadre[0]);
    change(p.k, p.x + d[0] * u, p.y + (d[1] * u * film.cadre[0]) / film.cadre[1]);
    return true;
  }
  if (points.length) {
    const place = (e) => { const b = toile.getBoundingClientRect(); return [(e.clientX - b.left) / b.width, (e.clientY - b.top) / b.height, b]; };
    /** Point le plus proche du doigt, à portée d'un pouce ; pendant le film, rien ne s'attrape. */
    const attrape = (e) => {
      if (!fini()) return null;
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
    toile.addEventListener('keydown', e => {
      if (!deplace(e.key)) return;
      e.preventDefault();
      e.stopPropagation();
    });
  }
  return { actualise, change, deplace, tenu() { const x = tenu; tenu = false; return x; } };
}

/** Les mots des commandes, dans la langue de la page. */
export const MOTS = {
  fr: { lire: 'Lire la scène', pause: 'Mettre en pause', revoir: 'Revoir la scène', suite: 'Passage suivant', moment: 'Moment de la scène', scene: 'Scène animée', sur: 'sur', ligne: 'Ligne' },
  en: { lire: 'Play', pause: 'Pause', revoir: 'Play again', suite: 'Next step', moment: 'Position', scene: 'Animated scene', sur: 'of', ligne: 'Line' },
  ar: { lire: 'تشغيل', pause: 'إيقاف مؤقت', revoir: 'إعادة العرض', suite: 'المقطع التالي', moment: 'موضع العرض', scene: 'مشهد متحرك', sur: 'من', ligne: 'السطر' },
};
/** Une feuille de style posée sans balise : une page à la politique de sécurité stricte l'accepte. */
const feuilles = new Map();
export function habille(ombre, css) {
  try {
    let f = feuilles.get(css);
    if (!f) { f = new CSSStyleSheet(); f.replaceSync(css); feuilles.set(css, f); }
    ombre.adoptedStyleSheets = [...ombre.adoptedStyleSheets, f];
  } catch { (ombre.head ?? ombre).prepend(Object.assign(document.createElement('style'), { textContent: css })); }
}

/**
 * Monte le lecteur dans `hote`. Options : sombre, auto (lecture dès l'ouverture), depart (secondes), langue (fr, en, ar),
 * commandes (faux : l'image seule), nu (fond transparent), photos ({ nom: adresse }), surEtat(), surFin(), surFaute(e).
 */
export async function monterManim(hote, source, { sombre = false, auto = true, depart = 0, langue = 'fr', commandes: montre = true, nu = false, module, photos, surEtat, surFin, surFaute } = {}) {
  const mots = MOTS[langue] ?? MOTS.fr;
  const boite = document.createElement('div'), ombre = boite.attachShadow({ mode: 'open' });
  habille(ombre, STYLE);
  ombre.innerHTML = `<div class="image"></div><div class="regles" hidden></div><p class="phrase" aria-live="polite"><span></span></p>
<div class="barre"><button type="button" class="joue"></button><button type="button" class="etape" aria-label="${mots.suite}">${icone('M5 4.5v15a1 1 0 0 0 1.5.86L17 13.4V19a1 1 0 0 0 2 0V5a1 1 0 0 0-2 0v5.6L6.5 3.64A1 1 0 0 0 5 4.5z')}</button>
<div class="piste" role="slider" tabindex="0" aria-label="${mots.moment}" aria-valuemin="0"><div class="rail"><div class="fait"></div></div></div><span class="temps"></span></div>`;
  const q = (s) => ombre.querySelector(s), bouton = q('.joue'), piste = q('.piste'), fait = q('.fait'), phrase = q('.phrase span'), temps = q('.temps');
  let V = null; // une faute dès la première image arrive avant les commandes
  V = await monterImage(q('.image'), source, { sombre, depart, nu, module, photos, surFaute, surFin, surEtat: () => { if (V) { commandes(); surEtat?.(); } } });
  const { film, toile, pause, va, rang } = V, { duree, cadre, etapes } = film, fin = Math.max(duree, 0.001), lis = () => V.lis();
  toile.setAttribute('role', 'img');
  piste.setAttribute('aria-valuemax', duree.toFixed(1));
  q('.phrase').hidden = !etapes.length;
  q('.etape').hidden = etapes.length < 2;
  for (const e of etapes) if (e.t > 0.05) { const b = Object.assign(document.createElement('i'), { className: 'borne' }); b.style.left = `${(100 * e.t) / fin}%`; q('.rail').append(b); }
  // Une figure fixe n'a pas de commandes ; une figure dynamique ajoute les siennes sous l'image.
  const filme = film.type !== 'figure' && duree > 0;
  if (nu) toile.style.background = 'none'; // la page se voit à travers
  q('.barre').hidden = !filme || !montre;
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
    if (toile.ariaLabel !== (dit || mots.scene)) toile.setAttribute('aria-label', dit || mots.scene);
    fait.style.width = `${(100 * t) / fin}%`;
    piste.setAttribute('aria-valuenow', t.toFixed(1));
    piste.setAttribute('aria-valuetext', `${mn(t)} ${mots.sur} ${mn(duree)}${dit ? `, ${dit}` : ''}`);
    temps.textContent = `${mn(t)} / ${mn(duree)}`;
    const [d, n] = V.joue ? [PAUSE, mots.pause] : t >= duree ? [REPRISE, mots.revoir] : [JOUE, mots.lire];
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
        const v = await filmer(film, { largeur, surAvance, arret: () => V.ferme, carte: gpu });
        return v ?? await enDirect();
      } finally { V.repeins(); }
    },
    ferme() { oeil.disconnect(); V.detruis(); boite.remove(); },
  };
}
