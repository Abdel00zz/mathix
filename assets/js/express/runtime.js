/* ==========================================================================
   Révision express — comportement de la page rendue par views/express.rs.
   Une leçon continue avec son sommaire, trous (6 états, trouvé vs consulté),
   solutions entières dont les trous restent à compléter, bulles avec panneau bas,
   reprise isolée par profil. Rien n'est mesuré ni écrit pendant le défilement.
   ========================================================================== */
import { baisserRideau } from './figure-commune.js';
import { monterFigure } from './tikz-kit.js';
import { monterScene } from './manim-kit.js';
import { acheveQalam, ATTENTE_MS, attenteDepuis, avanceQalam, monteQalam, retireQalam } from '../qalam.js';
import { imagePrete } from '../stage.js';
import { preparerMaths } from './maths.js';
import {
  plainMathTitle,
  profileStorageKey,
  resolveBlankOutcome,
  computePopoverPlacement,
} from './logic.js';

let cur = null; // page montée : une seule à la fois dans la SPA
let host = { send() {}, tex: null, profileId: null };
const rmMq = typeof matchMedia === 'function' ? matchMedia('(prefers-reduced-motion: reduce)') : null;
const calme = () => !!rmMq?.matches;
const $$ = (q, r) => [...r.querySelectorAll(q)];

/* ---------- écriture des formules ---------- */
function texHTML(tex, display = false) {
  if (host.tex) return host.tex(tex, display);
  if (!window.katex) return null;
  try {
    return window.katex.renderToString(tex, { displayMode: display, output: 'htmlAndMathml', throwOnError: false, strict: false, trust: true });
  } catch {
    return null;
  }
}
function putTex(el, tex) {
  const h = texHTML(tex);
  if (h === null) el.textContent = tex;
  else el.innerHTML = h;
}
/** Texte avec des formules `$…$` : chaque formule passe par KaTeX, le reste reste du texte. */
function putText(el, s) {
  el.replaceChildren();
  const parts = String(s).split(/(\$[^$]+\$)/g);
  for (const p of parts) {
    if (!p) continue;
    if (p.length > 2 && p[0] === '$' && p.at(-1) === '$') {
      const k = document.createElement('span');
      putTex(k, p.slice(1, -1));
      el.append(k);
    } else {
      el.append(p.replace(/ (?=[:;?!»])/g, ' '));
    }
  }
}
/** Positions `[début, fin]` des `\blank[id]{…}` d'une formule, dans l'ordre. */
function trousTex(tex) {
  const out = [];
  let i = 0;
  while ((i = tex.indexOf('\\blank', i)) >= 0) {
    let j = i + 6;
    if (/[a-zA-Z]/.test(tex[j] || '')) { i = j; continue; }
    if (tex[j] === '[') { const k = tex.indexOf(']', j); if (k < 0) break; j = k + 1; }
    while (tex[j] === ' ') j++;
    if (tex[j] !== '{') { i = j; continue; }
    let d = 0, k = j;
    for (; k < tex.length; k++) {
      const c = tex[k];
      if (c === '\\') { k++; continue; }
      if (c === '{') d++;
      else if (c === '}' && --d === 0) break;
    }
    out.push([i, k + 1]);
    i = k + 1;
  }
  return out;
}
const ecrire = (el, b, s) => (b.dataset.tex === '1' ? putTex(el, '\\displaystyle ' + s) : putText(el, s));
const norme = (s) => String(s).replace(/\\[,;:! ]|\s+/g, '').replace(/[−–]/g, '-');

/* ---------- identifiant de profil et mémoire locale ---------- */
export function lireProfilId() {
  try {
    const fromHost = typeof host.profileId === 'function' ? host.profileId() : host.profileId;
    if (fromHost) return String(fromHost);
    const p = JSON.parse(localStorage.getItem('mathplus:profile') || '{}');
    if (p?.uid) return String(p.uid);
    if (p?.phone) return 'tel-' + String(p.phone);
    if (p?.email) return 'mail-' + String(p.email);
    const name = `${p?.fn || ''}_${p?.ln || ''}`.trim();
    if (name && name !== '_') return 'loc-' + name;
  } catch { /* stockage indisponible */ }
  return 'anon';
}

const VIVE = new Map();
function memoire(cle, vive) {
  if (vive) return { lire: () => VIVE.get(cle) || {}, ecrire(o) { VIVE.set(cle, { ...(VIVE.get(cle) || {}), ...o }); } };
  const lire = () => {
    try { return JSON.parse(localStorage.getItem(cle) || '{}'); } catch { return {}; }
  };
  return {
    lire,
    ecrire(o) {
      try { localStorage.setItem(cle, JSON.stringify({ ...lire(), ...o })); } catch { /* mémoire indisponible */ }
    },
  };
}

/* ---------- placement des bulles avec repli en panneau bas ---------- */
function poser(el, cible, barre) {
  const ancre = cible?._ancre?.isConnected ? cible._ancre : cible;
  if (!ancre) return;
  const r = ancre.getBoundingClientRect();
  el.classList.remove('xp-sheet');
  el.style.top = '';
  el.style.left = '';
  el.hidden = false;
  // Couche supérieure du navigateur : aucun panneau (Studio, zoom) ne peut couper ni déplacer la bulle.
  if (el.showPopover && !el.matches(':popover-open')) el.showPopover();
  const barH = barre ? Math.ceil(barre.getBoundingClientRect().height) : 60;
  const vv = window.visualViewport;
  const vw = vv ? vv.width : innerWidth;
  const vh = vv ? vv.height : innerHeight;
  const pos = computePopoverPlacement(
    { left: r.left, top: r.top, width: r.width, bottom: r.bottom },
    { width: el.offsetWidth, height: el.offsetHeight },
    { width: vw, height: vh },
    { safeTop: barH + 4, safeBottom: 14, margin: 12, gap: 10 },
  );
  if (pos.mode === 'sheet') {
    el.classList.add('xp-sheet');
    el.style.left = '';
    el.style.top = '';
  } else {
    el.style.left = `${pos.left}px`;
    el.style.top = `${pos.top}px`;
  }
}

function cacher(el) {
  if (el.hidePopover && el.matches(':popover-open')) el.hidePopover();
  el.hidden = true;
  el.classList.remove('xp-sheet');
}

const ICON = {
  check: '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>',
};

let partages = null;
function chargerConsignes(url) {
  if (partages) return partages;
  partages = fetch(url).then((r) => (r.ok ? r.json() : {})).catch(() => ({}));
  return partages;
}

/* Ouverture d'une fiche : attente maximale des fichiers, puis des dessins (ms). */
const POLICES = ['16px KaTeX_Main', 'italic 16px KaTeX_Math', '16px KaTeX_Size1', '16px KaTeX_Size2', '18px Figtree', '600 18px Figtree', '700 18px Figtree', '600 20px Fraunces', '800 24px Fraunces'];
const IMAGES_MAX = 1500, CHARGE_MAX = 6000, DESSIN_MAX = 900;
const delai = (ms) => new Promise((ok) => { setTimeout(ok, ms); });

/* Moteur de figures (vendor/mathix-tikz), chargé à la première figure de la page. */
let moteur = null;
function styleTikz(href) {
  if (document.getElementById('xp-tikz-css')) return null;
  return new Promise((ok) => {
    const l = Object.assign(document.createElement('link'), { id: 'xp-tikz-css', rel: 'stylesheet', href });
    l.onload = l.onerror = ok; // sans la feuille, la figure reste utilisable
    document.head.prepend(l); // avant celle du site, qui garde le dernier mot
  });
}
function chargerTikz(url) {
  const src = new URL(url, document.baseURI).href;
  // Le cœur Rust (étiquettes, courbes) part en même temps ; sans lui, les figures se dessinent telles qu'elles sont écrites.
  moteur ??= Promise.all([import(/* @vite-ignore */ src), styleTikz(src.replace('.js', '.css')), fetch(src.replace('mathix-tikz.js', 'figure_engine.wasm')).catch(() => null)])
    .then(async ([MT, , noyau]) => { if (noyau) await MT.chargerCoeur(noyau); return MT; })
    .catch((e) => { moteur = null; throw e; });
  return moteur;
}
/* Lecteur des scènes Manim et son moteur Rust, chargés à la première scène de la page (scripts/build.mjs donne leurs adresses). */
/* global __MANIM__, __MANIM_WASM__ */
let lecteurScenes = null;
export function chargerScenes() {
  lecteurScenes ??= (async () => {
    const wasm = fetch(__MANIM_WASM__);
    wasm.catch(() => {}); // une panne se dit une seule fois, plus bas
    const M = await import(/* @vite-ignore */ __MANIM__);
    await M.chargerManim(wasm);
    return M;
  })().catch((e) => { lecteurScenes = null; throw e; });
  return lecteurScenes;
}
const estScene = (box) => box.dataset.kind === 'manim';
/**
 * Un navigateur peut avoir gardé un moteur d'une visite passée, qui ne lit pas les scènes d'aujourd'hui : on l'oublie et on
 * redemande le bon, une seule fois par page. Si le réseau manque, la copie gardée reprend sa place.
 */
let moteurRelu = null;
export function relireMoteurScenes() {
  moteurRelu ??= (async () => {
    const gardes = [];
    for (const nom of (await globalThis.caches?.keys()) ?? []) {
      const boite = await caches.open(nom);
      for (const cle of await boite.keys(__MANIM_WASM__, { ignoreSearch: true })) { gardes.push([boite, cle, await boite.match(cle)]); await boite.delete(cle); }
    }
    const M = await chargerScenes();
    try { await M.chargerManim(fetch(__MANIM_WASM__, { cache: 'reload' }), true); } catch (e) { for (const [boite, cle, r] of gardes) await boite.put(cle, r); throw e; }
    return M;
  })();
  return moteurRelu;
}
const poserScene = (box, cible, code, M) => monterScene(box, cible, code, { M, formule: putTex })
  .catch((e) => relireMoteurScenes().then((neuf) => monterScene(box, cible, code, { M: neuf, formule: putTex }), () => { throw e; }));
/** Un moment où le navigateur n'a rien d'autre à faire. */
const momentLibre = () => new Promise((ok) => { if (window.requestIdleCallback) requestIdleCallback(ok, { timeout: 500 }); else setTimeout(ok, 40); });
/** Rend la main au navigateur entre deux dessins, sans attendre l'image suivante. */
const souffle = () => (globalThis.scheduler?.yield ? scheduler.yield() : new Promise((ok) => { setTimeout(ok, 0); }));
/** Code d'une figure : écrit dans la fiche, sinon lu dans le fichier .tikz du chapitre. */
const codeFigure = (box) => (box._code ??= lireCode(box).catch((e) => { box._code = null; throw e; }));
async function lireCode(box) {
  if (box.dataset.code) return box.dataset.code;
  const r = await fetch(new URL(box.dataset.src, document.baseURI).href);
  if (!r.ok || /text\/html/.test(r.headers.get('content-type') || '')) throw new Error(`figure ${box.dataset.fig} introuvable (${r.status})`);
  return r.text();
}

/* ======================================================================== */

const voileDe = (root) => { const v = root.previousElementSibling; return v?.matches('.mx-voile') ? v : null; };

function monter(root) {
  const D = JSON.parse(root.querySelector('.xp-data')?.textContent || '{}');
  const apercu = !!D.preview;
  const memo = memoire(profileStorageKey(D.sheet || '', lireProfilId()), apercu);
  const chaps = $$('.chap', root);
  const sections = chaps.filter((c) => !!c.dataset.k);
  const trous = $$('.blank-input', root);
  const picker = root.querySelector('.xp-picker');
  const bulle = root.querySelector('.xp-def');
  const menu = root.querySelector('.xp-menu');
  const barre = root.querySelector('.barre');
  const ou = root.querySelector('.ou');
  const marque = root.querySelector('.barre .marque');
  const pctEl = root.querySelector('.barre .pct');
  /* Le voile posé par la vue (views/express.rs) : il se lève quand les figures sont prêtes. */
  let voile = voileDe(root);
  if (voile) {
    baisserRideau(true);
    document.documentElement.dataset.attente = '';
    monteQalam(voile); // après une page d'attente, la même plume continue
    avanceQalam(voile, 0.12);
  }
  const nom = (b) => b.dataset.id;
  const duCours = (b) => !!b.dataset.bid;

  const P = {
    root,
    fiche: D.sheet || '',
    chaps,
    picker,
    bulle,
    menu,
    barre,
    apercu,
    actif: null,
    bulleTrigger: null,
    ouverte: null,
    hautBulle: 0,
    figs: new Set(),
    scrollRaf: 0,
    destroyed: false,
  };
  root.classList.add('js');

  /* Nettoyage des titres courts en texte simple (sans $...$) pour barre & document.title */
  if (marque && marque.textContent.includes('$')) {
    marque.textContent = plainMathTitle(marque.textContent);
  }
  const courtPropre = new Map();
  const titreComplet = new Map();
  sections.forEach((c, idx) => {
    const k = c.dataset.k;
    const h2Text = plainMathTitle(c.querySelector('.ouverture h2')?.textContent || '');
    const rawCourt = c.dataset.court || h2Text;
    const cleanCourt = plainMathTitle(rawCourt) || h2Text;
    courtPropre.set(k, cleanCourt);
    titreComplet.set(k, h2Text || cleanCourt);
    c.dataset.secIndex = String(idx + 1);
  });

  /* Titres complets au survol dans le sommaire si abrégés */
  if (menu) {
    for (const btn of $$('.plan [data-xp-go]', root)) {
      const full = titreComplet.get(btn.dataset.xpGo);
      if (full && btn.textContent.includes('…')) btn.title = full;
    }
  }

  /* 1 = trouvé, 2 = réponse consultée. Le moteur fait foi pour la présence des trous du cours. */
  const ids = new Set(trous.map(nom));
  const saved = memo.lire();
  const resolus = new Map(
    Object.entries(saved.reponses || {}).filter(([k, v]) => ids.has(k) && (v === 1 || v === 2)),
  );
  const duMoteur = new Set(D.revealed || []);
  if (!apercu) {
    for (const b of trous) {
      if (!duCours(b)) continue;
      if (duMoteur.has(nom(b))) {
        if (!resolus.has(nom(b))) {
          // Historique ancien sans origine : un trou `clic` reste marqué consulté (2)
          resolus.set(nom(b), b.dataset.mode === 'clic' ? 2 : 1);
        }
      } else {
        resolus.delete(nom(b));
      }
    }
  }
  const garder = () => memo.ecrire({ reponses: Object.fromEntries(resolus) });
  const signaler = (b, on, origin) => {
    if (duCours(b) && !apercu) {
      host.send({
        op: 'event',
        action: 'toggle-blank',
        data: { bid: b.dataset.bid, revealed: String(on), ...(origin ? { origin } : {}) },
      });
    }
  };

  /* ---------- index précalculé des trous par section (optimisation §5) ---------- */
  const secBlanks = new Map();
  const progTargets = new Map();
  const blankToChap = new Map();
  for (const c of sections) {
    const k = c.dataset.k;
    secBlanks.set(k, []);
    progTargets.set(k, $$(`[data-prog="${k}"]`, root));
  }
  for (const b of trous) {
    const c = b.closest('.chap');
    const k = c?.dataset.k;
    if (k && secBlanks.has(k)) {
      blankToChap.set(b, k);
      if (duCours(b)) secBlanks.get(k).push(b);
    }
  }

  /* ---------- progression par section (O(section) et repère durable sur tous écrans) ---------- */
  function majSectionProgres(c) {
    const k = c.dataset.k;
    if (!k) return;
    const t = secBlanks.get(k) || [];
    const n = t.reduce((acc, b) => acc + (resolus.has(nom(b)) ? 1 : 0), 0);
    const tout = t.length > 0 && n === t.length;

    for (const e of progTargets.get(k) || []) {
      e.textContent = n ? (tout ? 'Terminé' : `${n} / ${t.length}`) : '';
    }

  }

  function progres(onlyKey = null) {
    if (onlyKey) {
      const c = sections.find((x) => x.dataset.k === onlyKey);
      if (c) majSectionProgres(c);
    } else {
      for (const c of chaps) majSectionProgres(c);
    }
    if (pctEl) {
      const totalCourse = [...secBlanks.values()].reduce((a, arr) => a + arr.length, 0);
      const totalDone = [...secBlanks.values()].reduce(
        (a, arr) => a + arr.filter((b) => resolus.has(nom(b))).length,
        0,
      );
      const pct = totalCourse ? Math.round((totalDone / totalCourse) * 100) : 0;
      if (pctEl.textContent !== `${pct}%`) pctEl.textContent = `${pct}%`;
      barre?.style.setProperty('--p', totalCourse ? totalDone / totalCourse : 0);
    }
  }

  /* ---------- trous (6 états distincts, trouvé vs consulté) ---------- */
  const surTrou = [];
  const boutons = (f) => $$(':scope>.blank-wrap>.blank-input', f);
  let pret = false;
  function dessiner(f, neuf) {
    const src = f.dataset.tex;
    const bs = boutons(f);
    let t = '';
    let last = 0;
    trousTex(src).forEach(([a, z], k) => {
      t += src.slice(last, a);
      last = z;
      const b = bs[k];
      if (!b) return;
      if (b.hidden) {
        const isViewed = resolus.get(nom(b)) === 2;
        t += `\\htmlData{xpb=${k},xps=${isViewed ? 'rv' : neuf === b ? 'rn' : 'r'}}{\\rule[-0.4em]{0em}{1.35em}${b.dataset.ans}}`;
      } else {
        t += `\\htmlData{xpb=${k},xps=${b.dataset.mode === 'choix' ? 'c' : 'q'}}{\\rule[-0.4em]{0em}{1.35em}\\text{···}}`;
      }
    });
    putTex(f.querySelector('.xp-mk'), t + src.slice(last));
    for (const z of f.querySelectorAll('.xp-mk [data-xpb]')) {
      const b = bs[+z.dataset.xpb];
      if (!b) continue;
      b._ancre = z;
      if (b.hidden && (b.dataset.mode !== 'clic' || b.closest('.solution'))) {
        z.setAttribute('aria-label', resolus.get(nom(b)) === 2 ? 'Réponse consultée' : 'Réponse trouvée');
        continue;
      }
      z.tabIndex = 0;
      z.setAttribute('role', 'button');
      z.setAttribute(
        'aria-label',
        b.hidden
          ? (resolus.get(nom(b)) === 2 ? 'Réponse consultée — toucher pour masquer de nouveau' : 'Réponse trouvée — toucher pour masquer de nouveau')
          : b.getAttribute('aria-label'),
      );
      if (b.hidden) z.classList.add('repliable');
    }
  }
  const formuleDe = (b) => (b.parentElement?.parentElement?.classList.contains('xp-mf') ? b.parentElement.parentElement : null);

  function montrer(b, neuf) {
    if (b.hidden) return;
    const isViewed = resolus.get(nom(b)) === 2;
    const f = formuleDe(b);
    if (f) {
      b.hidden = true;
      b.dataset.state = isViewed ? 'viewed' : 'found';
      if (pret) dessiner(f, neuf ? b : null);
      return;
    }
    const r = document.createElement('span');
    r.className = 'rep' + (neuf ? ' neuf' : '') + (isViewed ? ' vue' : ' trouve');
    r.dataset.state = isViewed ? 'viewed' : 'found';
    r.setAttribute('aria-label', isViewed ? 'Réponse consultée' : 'Réponse trouvée');
    ecrire(r, b, b.dataset.ans);
    b.hidden = true;
    b.dataset.state = isViewed ? 'viewed' : 'found';
    b.after(r);
    if (b.dataset.mode !== 'clic' || b.closest('.solution')) return;
    r.tabIndex = 0;
    r.setAttribute('role', 'button');
    r.title = 'Masquer la réponse pour se tester de nouveau';
    r.setAttribute('aria-label', 'Réponse consultée — activer pour masquer de nouveau');
    r.classList.add('repliable');
    const cacher = (e) => {
      e.stopPropagation();
      e.preventDefault();
      effacer(b, true);
      signaler(b, false);
      garder();
      progres(blankToChap.get(b));
      surTrou.forEach((fn) => fn());
      b.focus({ preventScroll: true });
    };
    r.addEventListener('click', cacher);
    r.addEventListener('keydown', (e) => {
      if (e.key === 'Enter' || e.key === ' ') cacher(e);
    });
  }

  function effacer(b, remasque = false) {
    resolus.delete(nom(b));
    const r = b.nextElementSibling;
    if (r && r.classList.contains('rep')) r.remove();
    b.hidden = false;
    delete b.dataset.n;
    b.classList.remove('faux');
    b.dataset.state = remasque ? 'hidden-again' : 'idle';
    if (remasque) {
      b.setAttribute('aria-label', 'Trou masqué de nouveau : toucher pour revoir la réponse');
    }
    const f = formuleDe(b);
    if (f && pret) dessiner(f);
  }

  function juste(b, explicitViewed = false) {
    if (b.hidden) return;
    const outcome = resolveBlankOutcome(b.dataset.mode, explicitViewed);
    resolus.set(nom(b), outcome);
    garder();
    signaler(b, true, outcome === 2 ? 'revealed' : 'found');
    fermer(false);
    montrer(b, true);
    progres(blankToChap.get(b));
    surTrou.forEach((fn) => fn());
    if (b.closest('.solution')) apresTrou(b);
  }

  function fermer(restoreFocus = false) {
    if (picker.hidden && !P.actif) return;
    const prev = P.actif;
    cacher(picker);
    if (prev) {
      prev.setAttribute('aria-expanded', 'false');
      if (!prev.hidden && prev.dataset.state === 'open') prev.dataset.state = 'idle';
    }
    P.actif = null;
    if (restoreFocus && prev && !prev.hidden) {
      (prev._ancre?.isConnected ? prev._ancre : prev).focus({ preventScroll: true });
    }
  }
  P.fermer = fermer;

  function fermerBulle(restoreFocus = false) {
    if (bulle.hidden) return;
    const trig = P.bulleTrigger;
    cacher(bulle);
    P.bulleTrigger = null;
    if (restoreFocus && trig?.isConnected) trig.focus({ preventScroll: true });
  }
  P.fermerBulle = fermerBulle;

  function indice(t, reveler) {
    const e = picker.querySelector('.indice') || picker.appendChild(Object.assign(document.createElement('p'), { className: 'indice' }));
    e.setAttribute('role', 'status');
    putText(e, t + ' ');
    if (reveler) {
      const v = document.createElement('button');
      v.type = 'button';
      v.textContent = 'Voir la réponse';
      v.onclick = (x) => {
        x.stopPropagation();
        juste(reveler, true);
      };
      e.append(v);
    }
    if (P.actif) poser(picker, P.actif, barre);
  }

  function expliquer(b, val) {
    let E = {};
    try { E = JSON.parse(b.dataset.err || '{}'); } catch { /* réglage illisible */ }
    const v = norme(val);
    const k = Object.keys(E).find((x) => norme(x) === v);
    return k !== undefined ? E[k] : b.dataset.hint || 'Essayez encore.';
  }

  const melange = (i, n) => {
    let s = ((i + 11) * 2654435761) >>> 0;
    const t = [...Array(n).keys()];
    for (let k = n - 1; k > 0; k--) {
      s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0;
      const r = s % (k + 1);
      [t[k], t[r]] = [t[r], t[k]];
    }
    return t;
  };

  function ouvrir(b) {
    if (b.dataset.mode === 'clic') return juste(b, true);
    if (P.actif === b && !picker.hidden) {
      picker.querySelector('button:not(:disabled)')?.focus({ preventScroll: true });
      return;
    }
    fermer(false);
    fermerBulle(false);
    P.actif = b;
    b.setAttribute('aria-expanded', 'true');
    b.dataset.state = 'open';
    picker.replaceChildren();
    let ch = [];
    try { ch = JSON.parse(b.dataset.choices || '[]'); } catch { /* liste illisible */ }
    const bonne = norme(b.dataset.ans);
    for (const j of melange(trous.indexOf(b), ch.length)) {
      const c = document.createElement('button');
      c.type = 'button';
      c.className = 'choix';
      c.setAttribute('aria-label', plainMathTitle(ch[j]) || ch[j]);
      ecrire(c, b, ch[j]);
      c.addEventListener('click', (e) => {
        e.stopPropagation();
        if (norme(ch[j]) === bonne) return juste(b, false);
        const n = (b.dataset.n = +(b.dataset.n || 0) + 1);
        c.classList.add('non');
        c.disabled = true;
        // Accent de bordure sans lecture forcée de mise en page (pas de offsetWidth)
        b.classList.remove('faux');
        b.dataset.state = 'retry';
        requestAnimationFrame(() => { if (!b.hidden) b.classList.add('faux'); });
        indice(expliquer(b, ch[j]), n >= 2 ? b : null);
      });
      picker.append(c);
    }
    poser(picker, b, barre);
  }

  for (const b of trous) {
    b.dataset.state = 'idle';
    b.addEventListener('click', (e) => {
      e.stopPropagation();
      fermerBulle(false);
      ouvrir(b);
      if (b.dataset.mode === 'choix' && e.detail === 0) {
        picker.querySelector('button:not(:disabled)')?.focus({ preventScroll: true });
      }
    });
    if (resolus.has(nom(b))) montrer(b);
  }
  pret = true;
  for (const f of $$('.xp-mf', root)) dessiner(f);

  const zone = (e) => {
    const z = e.target.closest?.('.xp-mk [data-xpb]');
    if (!z || !root.contains(z)) return null;
    const b = boutons(z.closest('.xp-mf'))[+z.dataset.xpb];
    return b ? [z, b] : null;
  };
  root.addEventListener('click', (e) => {
    const zb = zone(e);
    if (!zb) return;
    const b = zb[1];
    e.stopPropagation();
    fermerBulle(false);
    if (!b.hidden) {
      ouvrir(b);
      if (b.dataset.mode === 'choix' && e.detail === 0) picker.querySelector('button:not(:disabled)')?.focus({ preventScroll: true });
      return;
    }
    if (b.dataset.mode !== 'clic' || b.closest('.solution')) return;
    effacer(b, true);
    signaler(b, false);
    garder();
    progres(blankToChap.get(b));
    surTrou.forEach((fn) => fn());
    b._ancre?.focus({ preventScroll: true });
  });
  root.addEventListener('keydown', (e) => {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    const zb = zone(e);
    if (!zb) return;
    e.preventDefault();
    zb[0].click();
  });

  /* ---------- solutions : dépliées en entier, leurs trous restent à compléter ---------- */
  const exos = $$('.app', root).filter((z) => z.querySelector('.solution')).map((z) => {
    const q = (s) => z.querySelector(s);
    const o = {
      z,
      carte: q('.solution'),
      stylo: q('.crayon'),
      trousCarte: $$('.blank-input', q('.solution')),
    };
    o.stylo.addEventListener('click', () => correction(o, o.carte.hidden));
    q('.refaire')?.addEventListener('click', () => refaire(o));
    return o;
  });
  P.exos = exos;

  function score(o) {
    const z = o.z.querySelector('.score');
    if (z) z.hidden = o.trousCarte.some((b) => !resolus.has(nom(b)));
  }

  function apresTrou(b) {
    const o = exos.find((x) => x.carte.contains(b));
    if (o) score(o);
  }

  function refaire(o) {
    o.trousCarte.forEach((b) => effacer(b, false));
    garder();
    score(o);
    progres(blankToChap.get(o.trousCarte[0]));
    o.z.scrollIntoView({ block: 'nearest', behavior: calme() ? 'auto' : 'smooth' });
  }

  function correction(o, on) {
    fermer(false);
    o.carte.hidden = !on;
    o.z.classList.toggle('ouverte', on);
    o.stylo.setAttribute('aria-expanded', String(on));
    o.stylo.title = on ? 'Masquer la solution' : 'Voir la solution';
    o.stylo.setAttribute('aria-label', o.stylo.title);
    if (on) score(o);
  }

  /* figures : mise à jour quand un trou correspondant est résolu */
  const fait = (rep) => trous.some((b) => duCours(b) && norme(b.dataset.ans) === norme(rep) && resolus.has(nom(b)));
  surTrou.push(() => {
    for (const b of P.figs) b._fig?.maj();
  });

  /* ---------- auto-évaluation, portrait ---------- */
  const bil = saved.bilan || {};
  for (const c of chaps) {
    const cases = $$('.eval-check', c);
    const sceau = c.querySelector('.maitrise');
    if (!cases.length) continue;
    (bil[c.dataset.k] || []).forEach((v, i) => { if (cases[i]) cases[i].checked = !!v; });
    const maj = () => { if (sceau) sceau.hidden = !cases.every((x) => x.checked); };
    cases.forEach((x) => x.addEventListener('change', () => {
      maj();
      const b = memo.lire().bilan || {};
      b[c.dataset.k] = cases.map((y) => y.checked);
      memo.ecrire({ bilan: b });
    }));
    maj();
  }
  const carte = root.querySelector('.gauss');
  // Portrait introuvable ou hors connexion : l'initiale du savant garde la place.
  const photo = root.querySelector('.cliche img');
  const initiale = () => photo.replaceWith(Object.assign(document.createElement('span'), { className: 'initiale', ariaHidden: 'true', textContent: (root.querySelector('.gauss .nom')?.textContent || '').trim()[0] || '' }));
  if (photo?.complete && !photo.naturalWidth && photo.loading !== 'lazy') initiale();
  else photo?.addEventListener('error', initiale, { once: true });
  const cit = root.querySelector('#xp-quote');
  carte?.addEventListener('click', () => {
    if (!cit) return;
    cit.hidden = !cit.hidden;
    carte.setAttribute('aria-expanded', String(!cit.hidden));
  });

  /* ---------- lexique et mots de consigne ---------- */
  let MOTS = { ...(D.mots || {}) };
  if (D.consignes) chargerConsignes(D.consignes).then((m) => { MOTS = { ...m, ...(D.mots || {}) }; });
  const ouvrirBulle = (t, html) => {
    fermer(false);
    P.bulleTrigger = t;
    bulle.innerHTML = html;
    for (const k of bulle.querySelectorAll('[data-x]')) {
      putText(k, k.dataset.x);
      k.removeAttribute('data-x');
    }
    poser(bulle, t, barre);
    P.hautBulle = scrollY;
  };
  const attr = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');
  function definir(t) {
    const e = (D.lex || {})[t.dataset.g];
    if (!e) return;
    const [fr, ar, dfr, dar] = e;
    ouvrirBulle(
      t,
      `<h4><span data-x="${attr(fr)}"></span><span class="ar" lang="ar" dir="rtl" data-x="${attr(ar)}"></span></h4><p data-x="${attr(dfr)}"></p>${dar ? `<p class="ar" lang="ar" dir="rtl" data-x="${attr(dar)}"></p>` : ''}`,
    );
  }
  function traduire(t) {
    const m = MOTS[t.dataset.m];
    if (!m) return;
    ouvrirBulle(
      t,
      `<h4 class="ar sens" lang="ar" dir="rtl"><span data-x="${attr(m.ar)}"></span><bdi lang="fr" dir="ltr">${attr(m.fr)}</bdi></h4>${m.sens ? `<p class="ar" lang="ar" dir="rtl" data-x="${attr(m.sens)}"></p>` : ''}`,
    );
  }
  for (const [sel, fn] of [['.terme', definir], ['.mot-ar', traduire]]) {
    for (const t of $$(sel, root)) {
      t.addEventListener('click', (e) => { e.stopPropagation(); fn(t); });
      t.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); e.stopPropagation(); fn(t); } });
    }
  }

  /* ---------- R5 · sommaire avec centrage immédiat sur la section active ---------- */
  function centrerSommaire() {
    if (!menu) return;
    requestAnimationFrame(() => {
      const active = menu.querySelector('[aria-current="true"]');
      active?.scrollIntoView({ block: 'center', behavior: 'instant' });
    });
  }
  if (menu) {
    if (!menu.id) menu.id = 'xp-menu';
    menu.setAttribute('closedby', 'any');
    const menuBtn = root.querySelector('[data-xp-menu]');
    if (menuBtn) {
      menuBtn.setAttribute('commandfor', menu.id);
      menuBtn.setAttribute('command', 'show-modal');
      menuBtn.addEventListener('click', () => {
        if (!('commandForElement' in HTMLButtonElement.prototype) && !menu.open) menu.showModal();
        centrerSommaire();
      });
    }
    if (!('closedBy' in HTMLDialogElement.prototype)) {
      const outside = (e) => {
        const r = menu.getBoundingClientRect();
        return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
      };
      let pressedOutside = false;
      menu.addEventListener('pointerdown', (e) => { pressedOutside = outside(e); });
      menu.addEventListener('pointerup', (e) => {
        if (pressedOutside && outside(e) && menu.open) menu.close();
        pressedOutside = false;
      });
    }
    menu.addEventListener('click', (e) => {
      if (e.target.closest('.ferme-d, [data-xp-go]')) menu.close();
    });
  }

  function toutEffacer() {
    for (const b of trous) if (resolus.has(nom(b))) { signaler(b, false); effacer(b, false); }
    resolus.clear();
    garder();
    progres();
    surTrou.forEach((fn) => fn());
  }

  /* ---------- menu « … » : réglages de lecture et actions ---------- */
  const opts = root.querySelector('#xp-options');
  const plus = root.querySelector('.barre .plus');
  const cleanups = [];
  if (opts && plus) options(opts, plus);
  function options(o, btn) {
    const CLE = 'xp:prefs';
    const Z = [85, 90, 100, 110, 120, 135];
    let pr = {};
    try { pr = JSON.parse(localStorage.getItem(CLE) || '{}'); } catch { /* stockage indisponible */ }
    let z = Z.includes(pr.z) ? pr.z : 100;
    let ar = pr.ar !== false;
    const zv = o.querySelector('[data-xo-zv]');
    const arB = o.querySelector('[data-xo-ar]');
    const [zm, zp] = [o.querySelector('[data-xo-z="-1"]'), o.querySelector('[data-xo-z="1"]')];
    const kbd = o.querySelector('[data-xo-kbd]');
    if (kbd && /Mac|iP(hone|ad)/.test(navigator.platform || navigator.userAgent)) kbd.textContent = '⌘ P';

    const appliquer = () => {
      root.style.setProperty('--xp-z', String(z / 100));
      root.dataset.zoomHi = z >= 120 ? '1' : '0';
      root.classList.toggle('sans-ar', !ar);
      zv.textContent = `${z} %`;
      zm.disabled = z === Z[0];
      zp.disabled = z === Z[Z.length - 1];
      arB.setAttribute('aria-checked', String(ar));
    };
    const sauver = () => {
      if (!apercu) try { localStorage.setItem(CLE, JSON.stringify({ z, ar })); } catch { /* idem */ }
    };
    appliquer();

    const dire = (t, msg, ms = 1800) => {
      const l = t.querySelector('.xo-l');
      if (!l) return;
      l.dataset.base ??= l.textContent;
      l.textContent = msg;
      clearTimeout(t._dit);
      t._dit = setTimeout(() => {
        l.textContent = l.dataset.base;
        t.classList.remove('arme');
        delete t.dataset.arme;
      }, ms);
    };
    async function partager(t) {
      const url = location.href;
      const title = document.title;
      if (navigator.share && matchMedia('(pointer: coarse)').matches) {
        try { await navigator.share({ title, url }); o.hidePopover(); } catch { /* partage annulé */ }
        return;
      }
      try { await navigator.clipboard.writeText(url); dire(t, 'Lien copié'); } catch { dire(t, 'Copie impossible'); }
    }

    o.addEventListener('click', (e) => {
      const t = e.target.closest('button');
      if (!t || t.disabled) return;
      if (t.dataset.xoZ) {
        const i = Math.max(0, Math.min(Z.length - 1, Z.indexOf(z) + Number(t.dataset.xoZ)));
        z = Z[i];
        appliquer();
        sauver();
        if (t.disabled) (t === zm ? zp : zm).focus({ preventScroll: true });
      } else if (t.hasAttribute('data-xo-ar')) {
        ar = !ar;
        appliquer();
        sauver();
      } else if (t.hasAttribute('data-xo-share')) {
        partager(t);
      } else if (t.hasAttribute('data-xo-print')) {
        dire(t, 'Préparation…', 8000);
        P.imprimer(() => o.matches(':popover-open') && o.hidePopover());
      } else if (t.hasAttribute('data-xp-reset')) {
        if (!resolus.size) { dire(t, 'Aucun trou rempli'); return; }
        if (!t.dataset.arme) {
          t.dataset.arme = '1';
          t.classList.add('arme');
          dire(t, `Effacer ${resolus.size} réponse${resolus.size > 1 ? 's' : ''} ?`, 3500);
          return;
        }
        toutEffacer();
        dire(t, 'Trous remis à zéro');
        setTimeout(() => o.hidePopover(), 650);
      }
    });

    o.addEventListener('keydown', (e) => {
      if (!/^(ArrowDown|ArrowUp|Home|End)$/.test(e.key)) return;
      e.preventDefault();
      e.stopPropagation();
      const l = $$('button:not(:disabled)', o);
      const i = l.indexOf(document.activeElement);
      const n = e.key === 'Home' ? 0 : e.key === 'End' ? l.length - 1 : (i + (e.key === 'ArrowDown' ? 1 : -1) + l.length) % l.length;
      l[n]?.focus();
    });

    const ancre = !!window.CSS?.supports?.('anchor-name: --a');
    const placer = () => {
      if (ancre || matchMedia('(max-width: 700px)').matches) { o.style.top = o.style.left = ''; return; }
      const r = btn.getBoundingClientRect();
      o.style.top = `${Math.round(r.bottom + 8)}px`;
      o.style.left = `${Math.round(Math.max(12, Math.min(innerWidth - o.offsetWidth - 12, r.right - o.offsetWidth)))}px`;
    };
    o.addEventListener('toggle', (e) => {
      const ouvert = e.newState === 'open';
      btn.setAttribute('aria-expanded', String(ouvert));
      if (ouvert) {
        placer();
        requestAnimationFrame(() => o.querySelector('button:not(:disabled)')?.focus({ preventScroll: true }));
      } else if (!document.activeElement || document.activeElement === document.body || o.contains(document.activeElement)) {
        btn.focus({ preventScroll: true });
      }
    });
    const onResize = () => { if (o.matches(':popover-open')) placer(); };
    addEventListener('resize', onResize);
    cleanups.push(() => removeEventListener('resize', onResize));
  }

  /* ---------- figures différées avec bouton « Réessayer » et pulsations uniques ---------- */
  const figIO = 'IntersectionObserver' in window
    ? new IntersectionObserver((E) => E.forEach((e) => {
      if (e.isIntersecting) {
        figIO.unobserve(e.target);
        figure(e.target);
      }
    }), { rootMargin: '900px 0px' })
    : null;

  const figVisIO = 'IntersectionObserver' in window
    ? new IntersectionObserver((E) => E.forEach((e) => {
      if (e.isIntersecting) {
        e.target.classList.add('fig-vue');
        figVisIO.unobserve(e.target);
      }
    }), { threshold: 0.25 })
    : null;

  /** Le code de la figure, avec ce qu'il faut pour écrire ses formules. */
  const codePret = (box) => (estScene(box) ? codeFigure(box) : codeFigure(box).then((code) => preparerMaths(code, D.tikz).then(() => code)));
  function figure(box) {
    if (P.figs.has(box) || P.destroyed) return box._pret;
    P.figs.add(box);
    const stage = box.querySelector('.stage');
    const cible = box.querySelector('.xp-tikz');
    if (!stage || !cible) return;
    stage.querySelector('.xp-charge')?.remove();
    const note = Object.assign(document.createElement('div'), { className: 'xp-charge' });
    const msg = Object.assign(document.createElement('span'), { textContent: 'Figure en préparation…' });
    note.append(msg);
    stage.append(note);

    box._pret = Promise.all([estScene(box) ? chargerScenes() : chargerTikz(D.tikz), codePret(box)])
      .then(async ([MT, code]) => {
        if (P.destroyed || !box.isConnected) return;
        await (voile ? souffle() : momentLibre()); // page ouverte : le dessin attend un moment libre, le défilement reste fluide
        if (P.destroyed || !box.isConnected) return;
        if (estScene(box)) await poserScene(box, cible, code, MT);
        else monterFigure(box, cible, code, { MT, tex: texHTML, fait });
        note.remove();
        if (figVisIO) figVisIO.observe(box);
        else box.classList.add('fig-vue');
      })
      .catch((err) => {
        P.figs.delete(box);
        note.classList.add('erreur');
        msg.textContent = 'Figure indisponible';
        console.warn('[express] figure', box.dataset.fig, err);
      });
    return box._pret;
  }

  /* ---------- ouverture : les figures sont chargées et dessinées sous le voile ---------- */
  // Un téléphone lent n'attend pas tout : au-delà de DESSIN_MAX, les figures du passage à
  // lire suffisent ; les autres se dessinent ensuite, dans les moments libres.
  async function preparer() {
    const boites = $$('.fig-box[data-kind]', root);
    // Toute la page est mise en place une fois : mesurer une étiquette ne recalcule plus sa section.
    root.classList.add('xp-prepare');
    const images = Promise.race([Promise.all($$('img', root).map(imagePrete)), delai(IMAGES_MAX)]);
    const moteurs = [...(boites.some(estScene) ? [chargerScenes()] : []), ...(boites.every(estScene) ? [] : [chargerTikz(D.tikz)])];
    const charge = [...moteurs, ...POLICES.map((f) => document.fonts?.load(f)), images, ...boites.map(codePret)];
    let arrives = 0;
    for (const c of charge) c.finally(() => { if (voile) avanceQalam(voile, 0.12 + (0.55 * ++arrives) / charge.length); }).catch(() => {});
    await Promise.race([Promise.allSettled(charge), delai(CHARGE_MAX)]);
    // D'abord ce que l'élève va voir : la page peut s'ouvrir au milieu de la leçon.
    const loin = new Map(boites.map((b) => [b, Math.abs(b.getBoundingClientRect().top)]));
    boites.sort((a, b) => loin.get(a) - loin.get(b));
    const dessin = performance.now();
    let n = 0;
    for (; n < boites.length && !P.destroyed; n++) {
      // Tant que le voile est là, autant dessiner : la fiche s'ouvre avec le plus de figures prêtes.
      if (n > 1 && performance.now() - dessin > DESSIN_MAX && attenteDepuis() > ATTENTE_MS - 250) break;
      await Promise.race([figure(boites[n]), delai(CHARGE_MAX)]);
      if (voile) avanceQalam(voile, 0.67 + (0.33 * (n + 1)) / (boites.length + 1));
    }
    if (voile) avanceQalam(voile, 1);
    await delai(ATTENTE_MS - attenteDepuis());
    lever();
    for (; n < boites.length && !P.destroyed; n++) await figure(boites[n]);
  }
  /** La plume termine son trait, le voile s'efface, les figures peuvent jouer. */
  function lever() {
    const v = voile;
    if (!v) return;
    voile = null;
    P.pret = true;
    // Chaque section garde sa vraie hauteur quand elle sort de l'écran : la page ne bouge plus.
    const H = chaps.map((x) => x.offsetHeight);
    chaps.forEach((x, k) => { if (x.dataset.k) x.style.containIntrinsicSize = `auto ${H[k]}px`; });
    root.classList.remove('xp-prepare');
    baisserRideau(false);
    v.setAttribute('aria-hidden', 'true');
    acheveQalam(v);
    const calme = matchMedia('(prefers-reduced-motion: reduce)').matches;
    const fin = () => { retireQalam(v); v.remove(); delete document.documentElement.dataset.attente; };
    v.animate([{ opacity: 1 }, { opacity: 0 }], { duration: calme ? 0 : 300, delay: calme ? 0 : 180, easing: 'cubic-bezier(.4,0,.2,1)', fill: 'both' }).finished.then(fin, fin);
  }

  /* ---------- impression : toute la fiche, figures comprises ---------- */
  // Largeur d'une figure sur la feuille (px CSS) selon leur nombre par rangée.
  const LARGEUR_PAPIER = { recit: 400, seule: 330, n1: 270, n2: 250, n3: 208 };
  let titreEcran = null;
  function miseEnPage() {
    for (const b of P.figs) b._fig?.papier(true);
    const titre = plainMathTitle(D.title || 'Révision');
    if (titreEcran === null) { titreEcran = document.title; document.title = titre; }
    if (!document.getElementById('xp-page')) {
      const s = Object.assign(document.createElement('style'), { id: 'xp-page' });
      const police = '"Latin Modern",Georgia,serif';
      s.textContent = `@page{size:A4 portrait;margin:14mm 15mm 17mm;
        @bottom-left{content:"Mathix · ${titre.replace(/["\\]/g, '\\$&')}";font:8.6pt/1.2 ${police};color:#4b4f57;vertical-align:top;padding-top:5mm}
        @bottom-right{content:counter(page) " / " counter(pages);font:8.6pt/1.2 ${police};color:#4b4f57;vertical-align:top;padding-top:5mm}}`;
      document.head.append(s);
    }
    // Une figure garde ses pixels d'écran : la feuille la réduit d'un bloc, étiquettes comprises.
    for (const b of $$('.fig-box[data-kind]', root)) {
      const w = b._fig ? b.offsetWidth : 0;
      b.classList.toggle('prete', w > 0);
      if (!w) continue;
      // Une figure qui dit sa largeur n'emporte pas les marges de sa carte : ses phrases restent lisibles.
      const l = Math.min(w, b._fig.largeur || w);
      if (l < w) {
        b.style.setProperty('--fig-w', `${l}px`);
        b.style.setProperty('--fig-k', String(Math.min(1, (l >= 540 ? LARGEUR_PAPIER.recit : LARGEUR_PAPIER.seule) / l)));
        continue;
      }
      const n = b.classList.contains('recit') && w >= 560 ? 'recit' : b.closest('.fig')?.className.match(/\bn[123]\b/)?.[0] || 'n1';
      b.style.setProperty('--fig-w', `${w}px`);
      b.style.setProperty('--fig-k', String(Math.min(1, LARGEUR_PAPIER[n] / w)));
    }
  }
  function finImpression() {
    for (const b of P.figs) b._fig?.papier(false);
    root.classList.remove('xp-papier', 'xp-planches');
    document.getElementById('xp-page')?.remove();
    if (titreEcran !== null) { document.title = titreEcran; titreEcran = null; }
  }
  const avantImpression = () => {
    if (!root.isConnected) return;
    root.classList.add('xp-papier');
    miseEnPage();
  };
  addEventListener('beforeprint', avantImpression);
  addEventListener('afterprint', finImpression);
  cleanups.push(() => {
    removeEventListener('beforeprint', avantImpression);
    removeEventListener('afterprint', finImpression);
    finImpression();
  });

  let enCours = false;
  P.imprimer = async (pret) => {
    if (enCours) return;
    enCours = true;
    try {
      root.classList.add('xp-papier', 'xp-planches');
      const images = $$('.chap img', root).map((i) => { i.loading = 'eager'; return i.decode?.(); });
      const figures = $$('.fig-box[data-kind]', root).map((b) => figure(b));
      await Promise.race([
        Promise.allSettled([document.fonts?.ready, ...images, ...figures]),
        new Promise((r) => setTimeout(r, 7000)),
      ]);
      await new Promise((r) => setTimeout(r, 260)); // les planches prennent leur taille
      if (P.destroyed) return;
      pret?.();
      print();
    } finally {
      enCours = false;
    }
  };

  /* ---------- navigation : la leçon est continue, le sommaire suit la lecture ---------- */
  let courante = null;
  function marquer(c) {
    if (c === courante) return;
    courante = c;
    const k = c.dataset.k;
    for (const b of $$('.plan [data-xp-go]', root)) {
      if (b.dataset.xpGo === k) b.setAttribute('aria-current', 'true');
      else b.removeAttribute('aria-current');
    }
    if (ou) ou.textContent = k ? courtPropre.get(k) || '' : '';
    memo.ecrire({ section: k });
    if (!apercu) {
      const base = plainMathTitle(D.title || 'Révision');
      document.title = k ? `${courtPropre.get(k)} · ${base}` : base;
    }
  }

  if (!apercu && 'IntersectionObserver' in window) {
    // Section lue : celle qui passe au tiers haut de l'écran.
    const lu = new IntersectionObserver((E) => {
      for (const e of E) if (e.isIntersecting) marquer(e.target);
    }, { rootMargin: '-30% 0px -69% 0px' });
    for (const c of chaps) lu.observe(c);
    cleanups.push(() => lu.disconnect());
  }
  for (const b of $$('.fig-box[data-kind]', root)) {
    if (voile) break; // tout se dessine avant l'ouverture (fn preparer)
    if (figIO) figIO.observe(b);
    else figure(b);
  }

  /** Va à une section. Les sections traversées prennent leur vraie hauteur en route :
      on recale tant que la cible bouge, sauf si l'élève a repris la main. */
  let voyage = 0;
  function aller(k, focus) {
    const c = chaps.find((x) => x.dataset.k === k) || chaps[0];
    fermer(false);
    fermerBulle(false);
    marquer(c);
    if (apercu) {
      chaps.forEach((x) => x.classList.toggle('vue', x === c));
      return;
    }
    const moi = ++voyage;
    if (focus) c.querySelector('h1,h2')?.focus({ preventScroll: true });
    let stable = 0;
    const caler = (n) => {
      if (P.destroyed || moi !== voyage) return;
      const avant = scrollY;
      if (c.dataset.k) c.scrollIntoView({ block: 'start', behavior: 'instant' });
      else scrollTo(0, 0);
      stable = Math.abs(scrollY - avant) < 1 ? stable + 1 : 0;
      if (n > 0 && stable < 3) requestAnimationFrame(() => caler(n - 1));
    };
    caler(20);
  }
  const passer = (k) => aller(k, true);
  P.passer = passer;
  P.lacher = () => { voyage++; };

  root.addEventListener('click', (e) => {
    const go = e.target.closest('[data-xp-go]');
    if (go && root.contains(go)) {
      e.preventDefault();
      passer(go.dataset.xpGo);
    }
  });

  P.montrer = (i) => {
    const c = i < 0 ? chaps[0] : sections[i];
    if (c && c !== courante) aller(c.dataset.k, false);
  };
  P.voisine = (s) => {
    const i = chaps.indexOf(courante) + s;
    if (chaps[i]) passer(chaps[i].dataset.k);
  };

  /* ---------- synchronisation venue du moteur ---------- */
  P.sync = (bids) => {
    const vus = new Set(
      [...bids].filter((b) => b.startsWith(`b:${D.sheet}:`)).map((b) => b.split(':').slice(3).join(':')),
    );
    let change = false;
    for (const b of trous) {
      if (!duCours(b)) continue;
      const on = vus.has(nom(b));
      if (on && !resolus.has(nom(b))) {
        resolus.set(nom(b), b.dataset.mode === 'clic' ? 2 : 1);
        montrer(b);
        change = true;
      } else if (!on && resolus.has(nom(b))) {
        effacer(b, false);
        change = true;
      }
    }
    if (change) {
      garder();
      progres();
    }
  };

  /* ---------- la page porte une fiche : l'application masque son fond décoratif ---------- */
  if (!apercu) {
    document.documentElement.dataset.fiche = 'express';
    cleanups.push(() => { delete document.documentElement.dataset.fiche; });
  }

  /* ---------- nettoyage complet au démontage ---------- */
  P.destroy = () => {
    if (P.destroyed) return;
    P.destroyed = true;
    if (voile) { retireQalam(voile); voile.remove(); delete document.documentElement.dataset.attente; voile = null; baisserRideau(false); }
    figIO?.disconnect();
    figVisIO?.disconnect();
    for (const box of P.figs) {
      try { box._fig?.destroy?.(); } catch { /* ignore */ }
    }
    P.figs.clear();
    for (const fn of cleanups) {
      try { fn(); } catch { /* ignore */ }
    }
  };

  /* ---------- section initiale : ancre explicite prioritaire sur la reprise locale ---------- */
  let hashSec = '';
  try {
    const m = location.hash.match(/xp-s-([a-zA-Z0-9-]+)/);
    if (m) hashSec = m[1];
    else {
      const qs = new URLSearchParams(location.search).get('section');
      if (qs) hashSec = qs;
    }
  } catch { /* ignore */ }

  const reprise = (hashSec && chaps.some((c) => c.dataset.k === hashSec))
    ? hashSec
    : (chaps.some((c) => c.dataset.k === saved.section) ? saved.section : '');

  progres();
  if (reprise || apercu) aller(reprise, false);
  else marquer(chaps[0]);
  if (voile) preparer().catch((e) => { console.warn('[express] ouverture', e); lever(); });
  return P;
}

/* ---------- gestes communs (un seul jeu d'écouteurs pour toute la SPA) ---------- */
let ecoute = false;
function ecouter() {
  if (ecoute) return;
  ecoute = true;

  document.addEventListener('click', (e) => {
    if (!cur?.root.isConnected) return;
    if (!e.target.closest('.xp-def')) cur.fermerBulle(false);
    if (!e.target.closest('.xp-picker,.blank-input')) cur.fermer(false);
  });

  addEventListener('scroll', () => {
    if (!cur?.root.isConnected) return;
    if (Math.abs(scrollY - cur.hautBulle) > 48) cur.fermerBulle(false);
    if (!cur.picker.hidden && cur.actif && !cur.picker.classList.contains('xp-sheet')) {
      poser(cur.picker, cur.actif, cur.barre);
    }
  }, { passive: true });

  // Si l'élève commence à défiler manuellement, on annule le défilement automatique de correction
  const cancelAutoScroll = () => cur?.lacher?.();
  addEventListener('wheel', cancelAutoScroll, { passive: true });
  addEventListener('touchstart', cancelAutoScroll, { passive: true });

  let retard = 0;
  addEventListener('resize', () => {
    clearTimeout(retard);
    retard = setTimeout(() => {
      if (!cur?.root.isConnected) return;
      if (!cur.picker.hidden && cur.actif) poser(cur.picker, cur.actif, cur.barre);
    }, 120);
  });

  document.addEventListener('keydown', (e) => {
    if (!cur?.root.isConnected) return;
    // Ctrl/⌘ P : on dessine d'abord toutes les figures, puis on ouvre l'impression
    if ((e.ctrlKey || e.metaKey) && !e.altKey && !e.shiftKey && e.key.toLowerCase() === 'p' && !cur.apercu) {
      e.preventDefault();
      cur.imprimer();
      return;
    }
    const optsOuvert = !!cur.root.querySelector('#xp-options:popover-open');

    // R4 · Échap progressif : ferme d'abord la bulle (avec retour du focus), puis la correction à la pression suivante
    if (e.key === 'Escape') {
      if (!cur.picker.hidden) {
        e.preventDefault();
        cur.fermer(true);
        return;
      }
      if (!cur.bulle.hidden) {
        e.preventDefault();
        cur.fermerBulle(true);
        return;
      }
      return;
    }

    if (cur.apercu || !/^Arrow(Left|Right)$/.test(e.key) || e.altKey || e.ctrlKey || e.metaKey || cur.menu?.open || optsOuvert) return;
    if (e.target.closest?.('input,textarea,select,[contenteditable],.mt-figure,.xp-cmd,.xp-picker')) return;
    const s = e.key === 'ArrowRight' ? 1 : -1;
    cur.voisine(s);
  });
}

/** Monte la page express contenue dans `scope` (appelé après chaque rendu de l'hôte). */
export function mountExpress(scope, h) {
  const root = scope?.id === 'xp' ? scope : scope?.querySelector?.('#xp');
  if (!root || root.dataset.xpMounted === '1') return;
  // La même fiche remontée sous les yeux de l'élève (réglage, synchronisation) ne se voile pas.
  if (cur && cur.root !== root && cur.pret && cur.fiche === root.dataset.sheet) voileDe(root)?.remove();
  if (cur && cur.root !== root) {
    try { cur.destroy?.(); } catch { /* ignore */ }
    cur = null;
  }
  root.dataset.xpMounted = '1';
  if (h) host = h;
  ecouter();
  try {
    cur = monter(root);
  } catch (err) {
    console.error('[express] montage impossible', err);
    voileDe(root)?.remove();
    root.classList.remove('js');
  }
}

/** Trous révélés connus du moteur (synchronisation entre appareils). */
export function syncExpress(revealed) {
  if (cur?.root.isConnected) cur.sync(revealed);
}

/** Studio : affiche dans l'aperçu la section d'indice `i` (-1 = accueil). */
export function showExpressSection(i) {
  if (cur?.root.isConnected && cur.apercu) cur.montrer(i);
}

/* ---------- figures d'un exercice ou d'un quiz, TikZ ou Manim (math_html/images.rs) ---------- */
const posees = new Set(); // boîtes montées hors d'une fiche express
let arrivee = null;
async function poserFigure(box, tex, papier) {
  const stage = box.querySelector('.stage'), cible = box.querySelector('.xp-tikz'), src = box.dataset.moteur;
  try {
    const scene = estScene(box);
    const [MT, code] = await Promise.all([scene ? chargerScenes() : chargerTikz(src), codeFigure(box).then((c) => (scene ? c : preparerMaths(c, src).then(() => c)))]);
    if (!box.isConnected) return;
    if (!papier) await momentLibre();
    if (scene) await poserScene(box, cible, code, MT);
    else monterFigure(box, cible, code, { MT, tex });
    if (!box._fig) return;
    posees.add(box);
    if (papier) box._fig.papier(true);
  } catch (e) {
    delete box.dataset.monte;
    stage.classList.add('stage--libre');
    cible.textContent = `Figure indisponible : ${cible.getAttribute('aria-label') || ''}`;
    console.warn('[figure]', box.dataset.fig, e);
  }
}
/** Dessine les figures de `scope` : à l'approche de l'écran, ou toutes de suite et achevées sur le papier. */
export function montrerFigures(scope, { tex, papier = false } = {}) {
  for (const b of posees) if (!b.isConnected) { posees.delete(b); b._fig?.destroy(); }
  const boites = $$('.media-fig--tikz .fig-box:not([data-monte])', scope);
  if (!papier) {
    arrivee ??= new IntersectionObserver((E) => {
      for (const e of E) if (e.isIntersecting) { arrivee.unobserve(e.target); poserFigure(e.target, e.target._tex, false); }
    }, { rootMargin: '700px 0px' });
  }
  return Promise.all(boites.map((b) => {
    b.dataset.monte = '1';
    if (papier || b.closest('.print-surface')) return poserFigure(b, tex, true);
    b._tex = tex;
    arrivee.observe(b);
    return null;
  }));
}
