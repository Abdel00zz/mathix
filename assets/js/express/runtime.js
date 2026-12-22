/* ==========================================================================
   Révision express — comportement de la page rendue par views/express.rs.
   Une section à la fois, trous (6 états, trouvé vs consulté), correction
   courte/longue sans révélation involontaire, bulles avec panneau bas,
   reprise isolée par profil, animations maîtrisées et nettoyage propre.
   ========================================================================== */
import { monterFigure } from './tikz-kit.js';
import {
  plainMathTitle,
  classifyTrajet,
  profileStorageKey,
  resolveBlankOutcome,
  nextCorrectionAction,
  computePopoverPlacement,
  createTransitionGuard,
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
    return window.katex.renderToString(tex, { displayMode: display, throwOnError: false, strict: false, trust: true });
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
function lireProfilId() {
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

const ICON = {
  next: '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h16M13.5 5.5L20 12l-6.5 6.5"/></svg>',
  done: '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>',
  check: '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>',
};

let partages = null;
function chargerConsignes(url) {
  if (partages) return partages;
  partages = fetch(url).then((r) => (r.ok ? r.json() : {})).catch(() => ({}));
  return partages;
}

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
  moteur ??= Promise.all([import(/* @vite-ignore */ src), styleTikz(src.replace('.js', '.css'))])
    .then(([MT]) => MT)
    .catch((e) => { moteur = null; throw e; });
  return moteur;
}
/** Code d'une figure : écrit dans la fiche, sinon lu dans le fichier .tikz du chapitre. */
async function codeFigure(box) {
  if (box.dataset.code) return box.dataset.code;
  const r = await fetch(new URL(box.dataset.src, document.baseURI).href);
  if (!r.ok || /text\/html/.test(r.headers.get('content-type') || '')) throw new Error(`figure ${box.dataset.fig} introuvable (${r.status})`);
  return r.text();
}

/* ======================================================================== */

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
  const nom = (b) => b.dataset.id;
  const duCours = (b) => !!b.dataset.bid;

  const P = {
    root,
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
  if (calme()) root.classList.add('xp-calme');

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

  /* R2 · Normalisation des blocs « Point de départ / Objectif » (4 combinaisons) */
  for (const tr of $$('.trajet', root)) {
    const depText = tr.querySelector('.borne.dep p')?.textContent || '';
    const objText = tr.querySelector('.borne.but p')?.textContent || '';
    const kind = classifyTrajet(depText, objText);
    tr.classList.remove('trajet--dep-only', 'trajet--obj-only', 'trajet--empty');
    if (kind === 'dep-only') {
      tr.classList.add('trajet--dep-only');
      tr.setAttribute('aria-label', 'Point de départ');
    } else if (kind === 'obj-only') {
      tr.classList.add('trajet--obj-only');
      tr.setAttribute('aria-label', 'Objectif');
    } else if (kind === 'none') {
      tr.classList.add('trajet--empty');
      tr.hidden = true;
    }
  }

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
  const finies = new Set();
  function majSectionProgres(c) {
    const k = c.dataset.k;
    if (!k) {
      if (c.classList.contains('vue')) {
        if (ou) ou.textContent = '';
        barre?.style.setProperty('--p', 0);
      }
      return;
    }
    const t = secBlanks.get(k) || [];
    const n = t.reduce((acc, b) => acc + (resolus.has(nom(b)) ? 1 : 0), 0);
    const tout = t.length > 0 && n === t.length;

    for (const e of progTargets.get(k) || []) {
      e.textContent = n ? (tout ? 'Terminé' : `${n} / ${t.length}`) : '';
    }

    if (c.classList.contains('vue')) {
      barre?.style.setProperty('--p', t.length ? n / t.length : 0);
      if (ou) ou.textContent = courtPropre.get(k) || '';
    }
    if (tout) finies.add(k);
    else finies.delete(k);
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
      pctEl.textContent = `${pct}%`;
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
        t += `\\htmlData{xpb=${k},xps=${isViewed ? 'rv' : neuf === b ? 'rn' : 'r'}}{${b.dataset.ans}}`;
      } else {
        t += `\\htmlData{xpb=${k},xps=${b.dataset.mode === 'choix' ? 'c' : 'q'}}{\\text{${b.dataset.mode === 'choix' ? '···' : '?'}}}`;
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
    const prev = P.actif;
    picker.hidden = true;
    picker.classList.remove('xp-sheet');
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
    const trig = P.bulleTrigger;
    bulle.hidden = true;
    bulle.classList.remove('xp-sheet');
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

  /* ---------- corrections par étapes (contrôles originaux sans bouton ajouté) ---------- */
  const exos = $$('.app', root).filter((z) => z.querySelector('.solution')).map((z) => {
    const q = (s) => z.querySelector(s);
    const pasBar = q('.pas');
    const apres = q('.suiv');

    const o = {
      z,
      carte: q('.solution'),
      stylo: q('.crayon'),
      pasBar,
      avant: q('.prec'),
      apres,
      compte: q('.compte'),
      pas: $$('.etape', z),
      barres: $$('.step-bars span', z),
      trousCarte: $$('.blank-input', q('.solution')),
      n: 1,
    };
    o.stylo.addEventListener('click', () => correction(o, o.carte.hidden, true));
    o.avant.addEventListener('click', () => bouger(o, o.n - 1));
    o.apres.addEventListener('click', (e) => {
      e.stopPropagation();
      avancer(o);
    });
    q('.refaire')?.addEventListener('click', () => refaire(o));
    return o;
  });
  P.exos = exos;

  /* Alignement des signes = : lectures regroupées avant écritures CSS (optimisation §5) */
  function aligner(o) {
    const C = $$('.eqs', o.carte);
    if (!C.length) return;
    const caches = o.pas.filter((p) => p.hidden);
    const voiles = $$('.voile', o.carte);
    caches.forEach((p) => { p.hidden = false; });
    voiles.forEach((v) => v.classList.remove('voile'));

    const groupes = Object.values(Object.groupBy(C, (c) => {
      const s = c.querySelector('.r annotation');
      return c.closest('.etape').dataset.q + (s && /iff|arrow/.test(s.textContent) ? s.textContent : '');
    }));

    // 1. Remise à plat classes avant mesure
    for (const c of C) c.classList.remove('bas', 'serre');

    // 2. Mesure unique des largeurs de cellules pour chaque bloc .eqs
    const dims = new Map();
    for (const c of C) {
      const cols = ['i', 'g', 'r', 'd', 'n'].map((k) =>
        Math.ceil(Math.max(0, ...$$(`.l>.${k}`, c).map((x) => x.getBoundingClientRect().width))),
      );
      const uMax = Math.ceil(Math.max(0, ...$$('.u', c).map((x) => x.getBoundingClientRect().width)));
      dims.set(c, { cols, uMax, cw: c.clientWidth });
    }

    const proches = groupes.flatMap((g) => {
      const L = g.map((c) => dims.get(c).cols[1]);
      const m = Math.max(...L);
      const gros = g.filter((_, i) => m - L[i] <= 80);
      const loin = g.filter((_, i) => m - L[i] > 80);
      return loin.length ? [gros, ...loin.map((c) => [c])] : [g];
    });

    const calcCols = (g, note) => {
      const W = [0, 1, 2, 3, 4].map((idx) => Math.max(0, ...g.map((c) => dims.get(c).cols[idx])));
      const cw = dims.get(g[0]).cw;
      if (!note) W[4] = 0;
      else if (W.reduce((a, b) => a + b, W[4]) <= cw) W[0] += W[4];
      const tot = W.reduce((a, b) => a + b, 0);
      const large = Math.max(tot, ...g.map((c) => dims.get(c).uMax));
      return { W, fits: large <= cw };
    };

    // 3. Phase d'écriture CSS regroupée
    const writes = [];
    for (const g of proches) {
      if (!g.length) continue;
      const r1 = calcCols(g, true);
      if (r1.fits) {
        const tpl = r1.W.map((w) => w + 'px').join(' ');
        g.forEach((c) => writes.push(() => { c.style.gridTemplateColumns = tpl; }));
        continue;
      }
      const r2 = calcCols(g, false);
      if (r2.fits) {
        const tpl = r2.W.map((w) => w + 'px').join(' ');
        g.forEach((c) => writes.push(() => { c.classList.add('bas'); c.style.gridTemplateColumns = tpl; }));
        continue;
      }
      g.forEach((c) => {
        const r3 = calcCols([c], false);
        const tpl = r3.W.map((w) => w + 'px').join(' ');
        writes.push(() => {
          c.classList.add('bas');
          if (!r3.fits) c.classList.add('serre');
          c.style.gridTemplateColumns = tpl;
        });
      });
    }
    for (const w of writes) w();

    caches.forEach((p) => { p.hidden = true; });
    voiles.forEach((v) => v.classList.add('voile'));
  }
  P.aligner = () => P.ouverte && aligner(P.ouverte);

  const morceaux = (p) => [...p.querySelector(':scope>div').children].flatMap((x) => (x.classList.contains('eqs') ? [...x.children] : [x]));
  const attente = (p) => (p ? trous.find((b) => p.contains(b) && !resolus.has(nom(b))) : null);

  function voiler(p, neuf) {
    const b = attente(p);
    let apres = false;
    for (const m of morceaux(p)) {
      const cache = apres;
      const etait = m.classList.contains('voile');
      m.classList.toggle('voile', cache);
      if (neuf && etait && !cache) m.classList.add('paru');
      if (b && m.contains(b)) apres = true;
    }
    for (const e of p.querySelectorAll('.eqs')) {
      e.classList.toggle('voile', [...e.children].every((l) => l.classList.contains('voile')));
    }
    p.classList.toggle('attend-rep', !!b);
  }

  function score(o) {
    const z = o.z.querySelector('.score');
    if (z) z.hidden = o.trousCarte.some((b) => !resolus.has(nom(b)));
  }

  function annulerScroll() {
    if (P.scrollRaf) {
      cancelAnimationFrame(P.scrollRaf);
      P.scrollRaf = 0;
    }
  }
  P.annulerScroll = annulerScroll;

  function planifierScroll(o) {
    annulerScroll();
    P.scrollRaf = requestAnimationFrame(() => {
      P.scrollRaf = requestAnimationFrame(() => {
        P.scrollRaf = 0;
        if (!P.destroyed && P.ouverte === o) montrerPas(o);
      });
    });
  }

  function apresTrou(b) {
    const o = exos.find((x) => x.carte.contains(b));
    if (!o) return;
    voiler(b.closest('.etape'), true);
    score(o);
    etapes(o);
    const cell = b.nextElementSibling?.closest('.l>span');
    if (cell && cell.scrollWidth > parseFloat(getComputedStyle(cell).width) + 1) aligner(o);
    planifierScroll(o);
  }

  function avancer(o) {
    const b = attente(o.pas[o.n - 1]);
    const st = nextCorrectionAction({
      stepIndex: o.n,
      totalSteps: o.pas.length,
      hasPendingBlank: !!b,
      pendingMode: b?.dataset.mode || null,
    });
    if (st.action === 'reveal-clic' && b) return juste(b, true);
    if (st.action === 'choose' && b) return ouvrir(b); // Jamais de révélation accidentelle au double appui !
    if (st.action === 'finish') return correction(o, false, true);
    return bouger(o, o.n + 1);
  }

  function refaire(o) {
    o.trousCarte.forEach((b) => effacer(b, false));
    garder();
    o.n = 1;
    o.pas.forEach((p) => voiler(p));
    score(o);
    etapes(o);
    aligner(o);
    progres(blankToChap.get(o.trousCarte[0]));
    planifierScroll(o);
  }

  function etapes(o) {
    o.pas.forEach((p, i) => {
      p.hidden = i >= o.n;
      p.classList.toggle('passe', i < o.n - 1);
    });
    o.barres.forEach((b, i) => b.classList.toggle('filled', i < o.n));
    const b = attente(o.pas[o.n - 1]);
    const st = nextCorrectionAction({
      stepIndex: o.n,
      totalSteps: o.pas.length,
      hasPendingBlank: !!b,
      pendingMode: b?.dataset.mode || null,
    });

    o.avant.hidden = false;
    o.avant.disabled = o.n <= 1;
    o.compte.textContent = `${o.n} / ${o.pas.length}`;
    o.apres.innerHTML = st.isFinish ? ICON.done : ICON.next;
    o.apres.title = st.label;
    o.apres.setAttribute('aria-label', st.label);
  }

  function correction(o, on, restoreFocus = false) {
    annulerScroll();
    if (on && P.ouverte && P.ouverte !== o) correction(P.ouverte, false, false);
    o.carte.hidden = !on;
    o.z.classList.toggle('ouverte', on);
    root.classList.toggle('focus-mode', on);
    o.stylo.setAttribute('aria-expanded', String(on));
    o.stylo.title = on ? 'Fermer la correction' : 'Correction pas à pas';
    o.stylo.setAttribute('aria-label', o.stylo.title);
    P.ouverte = on ? o : null;
    if (on) {
      o.n = 1;
      o.pas.forEach((p) => voiler(p));
      score(o);
      etapes(o);
      aligner(o);
      planifierScroll(o);
    } else {
      fermer(false);
      if (restoreFocus && o.stylo?.isConnected) o.stylo.focus({ preventScroll: true });
    }
  }
  P.correction = correction;

  function montrerPas(o) {
    const pasEl = o.pasBar;
    if (!pasEl) return;
    const barH = barre ? Math.ceil(barre.getBoundingClientRect().height) : 60;
    const bas = pasEl.getBoundingClientRect().bottom + 24;
    const haut = o.pas[o.n - 1].getBoundingClientRect().top - (barH + 24);
    if (bas > innerHeight) {
      scrollBy({ top: Math.min(bas - innerHeight, Math.max(0, haut)), behavior: calme() ? 'auto' : 'smooth' });
    }
  }

  const bouger = (o, n) => {
    if (n > o.pas.length) return correction(o, false, true);
    if (n < 1) return;
    o.n = n;
    etapes(o);
    planifierScroll(o);
  };

  P.clavier = (s) => {
    const o = P.ouverte;
    if (!o) return false;
    if (s > 0) {
      if (o.n < o.pas.length || attente(o.pas[o.n - 1])) avancer(o);
    } else {
      bouger(o, o.n - 1);
    }
    return true;
  };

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
        requestAnimationFrame(() => P.aligner?.());
        if (t.disabled) (t === zm ? zp : zm).focus({ preventScroll: true });
      } else if (t.hasAttribute('data-xo-ar')) {
        ar = !ar;
        appliquer();
        sauver();
        requestAnimationFrame(() => P.aligner?.());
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
    }), { rootMargin: '200px 0px' })
    : null;

  const figVisIO = 'IntersectionObserver' in window
    ? new IntersectionObserver((E) => E.forEach((e) => {
      if (e.isIntersecting) {
        e.target.classList.add('fig-vue');
        figVisIO.unobserve(e.target);
      }
    }), { threshold: 0.25 })
    : null;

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

    box._pret = Promise.all([chargerTikz(D.tikz), codeFigure(box)])
      .then(([MT, code]) => {
        if (P.destroyed || !box.isConnected) return;
        note.remove();
        monterFigure(box, cible, code, { MT, tex: texHTML, fait });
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

  /* ---------- impression : toute la fiche, figures comprises ---------- */
  // Largeur d'une figure sur la feuille (px CSS) selon leur nombre par rangée.
  const LARGEUR_PAPIER = { n1: 250, n2: 250, n3: 208 };
  let titreEcran = null;
  function miseEnPage() {
    const titre = plainMathTitle(D.title || 'Révision');
    if (titreEcran === null) { titreEcran = document.title; document.title = titre; }
    if (!document.getElementById('xp-page')) {
      const s = Object.assign(document.createElement('style'), { id: 'xp-page' });
      const police = '"Plus Jakarta Sans",system-ui,sans-serif';
      s.textContent = `@page{size:A4 portrait;margin:14mm 15mm 17mm;
        @bottom-left{content:"Mathix · ${titre.replace(/["\\]/g, '\\$&')}";font:500 7.4pt/1.2 ${police};color:#64706a;vertical-align:top;padding-top:5mm}
        @bottom-right{content:counter(page) " / " counter(pages);font:600 7.6pt/1.2 ${police};color:#3b4a42;vertical-align:top;padding-top:5mm}}`;
      document.head.append(s);
    }
    // Une figure garde ses pixels d'écran : la feuille la réduit d'un bloc, étiquettes comprises.
    for (const b of $$('.fig-box[data-kind="tikz"]', root)) {
      const w = b._fig ? b.offsetWidth : 0;
      b.classList.toggle('prete', w > 0);
      if (!w) continue;
      const n = b.closest('.fig')?.className.match(/\bn[123]\b/)?.[0] || 'n1';
      b.style.setProperty('--fig-w', `${w}px`);
      b.style.setProperty('--fig-k', String(Math.min(1, LARGEUR_PAPIER[n] / w)));
    }
  }
  function finImpression() {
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
      const figures = $$('.fig-box[data-kind="tikz"]', root).map((b) => figure(b));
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

  function observer(c) {
    // M1 · Les blocs .rv restent visibles par défaut : on s'assure simplement de .in
    for (const e of $$('.rv:not(.in)', c)) e.classList.add('in');
    for (const b of $$('.fig-box[data-kind="tikz"]', c)) {
      if (figIO) figIO.observe(b);
      else figure(b);
    }
  }

  /* ---------- navigation entre sections avec garde de transition (M3) ---------- */
  const vtGuard = createTransitionGuard();

  function aller(k, focus) {
    const c = chaps.find((x) => x.dataset.k === k) || chaps[0];
    if (P.ouverte) correction(P.ouverte, false, false);
    fermer(false);
    fermerBulle(false);
    chaps.forEach((x) => x.classList.toggle('vue', x === c));
    for (const b of $$('.plan [data-xp-go]', root)) {
      if (b.dataset.xpGo === c.dataset.k) b.setAttribute('aria-current', 'true');
      else b.removeAttribute('aria-current');
    }
    memo.ecrire({ section: c.dataset.k });
    if (!apercu) {
      const court = c.dataset.k ? courtPropre.get(c.dataset.k) : '';
      const baseTitle = plainMathTitle(D.title || 'Révision');
      document.title = (court ? court + ' · ' : '') + baseTitle;
      scrollTo(0, 0);
    }
    if (focus) c.querySelector('h1,h2')?.focus({ preventScroll: true });
    progres(c.dataset.k || null);
    observer(c);
  }

  function passer(k) {
    const de = chaps.findIndex((c) => c.classList.contains('vue'));
    const vers = Math.max(0, chaps.findIndex((c) => c.dataset.k === k));
    const token = vtGuard.next();
    if (apercu || !document.startViewTransition || calme() || document.hidden || de === vers) {
      document.documentElement.classList.remove('xp-vt', 'recule');
      return aller(k, !apercu);
    }
    const html = document.documentElement;
    html.classList.add('xp-vt');
    html.classList.toggle('recule', vers < de);
    const l = de === 0 && vers > 0 ? root.querySelector(`#xp-accueil .plan [data-xp-go="${k}"] b`) : null;
    if (l) l.style.viewTransitionName = 'lettre';
    try {
      const t = document.startViewTransition(() => {
        if (l) l.style.viewTransitionName = '';
        aller(k, true);
      });
      t.finished
        .catch(() => {})
        .finally(() => {
          // Ne nettoie que si aucune transition plus récente n'a démarré entre-temps
          if (vtGuard.isCurrent(token)) {
            html.classList.remove('xp-vt', 'recule');
            if (l) l.style.viewTransitionName = '';
          }
        });
      t.ready.catch(() => {});
    } catch {
      if (l) l.style.viewTransitionName = '';
      html.classList.remove('xp-vt', 'recule');
      aller(k, true);
    }
  }
  P.passer = passer;

  root.addEventListener('click', (e) => {
    const go = e.target.closest('[data-xp-go]');
    if (go && root.contains(go)) {
      e.preventDefault();
      passer(go.dataset.xpGo);
    }
  });

  P.montrer = (i) => {
    const c = i < 0 ? chaps[0] : sections[i];
    if (c && !c.classList.contains('vue')) aller(c.dataset.k, false);
  };
  P.voisine = (s) => {
    const i = chaps.findIndex((c) => c.classList.contains('vue')) + s;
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

  /* ---------- M3 · Réaction en direct à prefers-reduced-motion & onglet masqué ---------- */
  const onReducedMotion = () => {
    const isCalm = calme();
    root.classList.toggle('xp-calme', isCalm);
    if (isCalm) {
      document.documentElement.classList.remove('xp-vt', 'recule');
      for (const e of $$('.rv', root)) e.classList.add('in');
    }
  };
  rmMq?.addEventListener?.('change', onReducedMotion);
  cleanups.push(() => rmMq?.removeEventListener?.('change', onReducedMotion));

  const onVis = () => {
    root.classList.toggle('xp-pause', document.hidden);
  };
  document.addEventListener('visibilitychange', onVis);
  cleanups.push(() => document.removeEventListener('visibilitychange', onVis));

  /* ---------- nettoyage complet au démontage ---------- */
  P.destroy = () => {
    if (P.destroyed) return;
    P.destroyed = true;
    annulerScroll();
    figIO?.disconnect();
    figVisIO?.disconnect();
    document.documentElement.classList.remove('xp-vt', 'recule');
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

  const depart = (hashSec && chaps.some((c) => c.dataset.k === hashSec))
    ? hashSec
    : (chaps.some((c) => c.dataset.k === saved.section) ? saved.section : '');

  progres();
  aller(depart, false);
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
  const cancelAutoScroll = () => cur?.annulerScroll?.();
  addEventListener('wheel', cancelAutoScroll, { passive: true });
  addEventListener('touchstart', cancelAutoScroll, { passive: true });

  let retard = 0;
  addEventListener('resize', () => {
    clearTimeout(retard);
    retard = setTimeout(() => {
      if (!cur?.root.isConnected) return;
      cur.aligner();
      if (!cur.picker.hidden && cur.actif) poser(cur.picker, cur.actif, cur.barre);
    }, 120);
  });

  document.fonts?.addEventListener?.('loadingdone', () => cur?.root.isConnected && cur.aligner());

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
      if (cur.ouverte && !cur.menu?.open && !optsOuvert) {
        e.preventDefault();
        cur.correction(cur.ouverte, false, true);
      }
      return;
    }

    if (cur.apercu || !/^Arrow(Left|Right)$/.test(e.key) || e.altKey || e.ctrlKey || e.metaKey || cur.menu?.open || optsOuvert) return;
    if (e.target.closest?.('input,textarea,select,[contenteditable],.mt-figure,.xp-cmd,.xp-picker')) return;
    const s = e.key === 'ArrowRight' ? 1 : -1;
    if (!cur.clavier(s)) cur.voisine(s);
  });
}

/** Monte la page express contenue dans `scope` (appelé après chaque rendu de l'hôte). */
export function mountExpress(scope, h) {
  const root = scope?.id === 'xp' ? scope : scope?.querySelector?.('#xp');
  if (!root || root.dataset.xpMounted === '1') return;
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
