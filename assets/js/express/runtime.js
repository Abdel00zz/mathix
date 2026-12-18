/* ==========================================================================
   Révision express — comportement de la page rendue par views/express.rs.
   Une section à la fois, trous (toucher ou choisir), correction guidée pas à pas,
   lexique et mots de consigne au toucher, figures JSXGraph chargées à la demande.

   Progression : les trous du cours sont envoyés au moteur (`toggle-blank`), qui
   tient la progression et la synchronise ; les trous des corrections, les cases
   d'auto-évaluation et la dernière section lue restent sur l'appareil.
   ========================================================================== */
import { mountFigure } from './jxg-kit.js';

let cur = null; // page montée : une seule à la fois dans la SPA
let host = { send() {}, tex: null };
const calme = () => matchMedia('(prefers-reduced-motion:reduce)').matches;
const $$ = (q, r) => [...r.querySelectorAll(q)];

/* ---------- écriture des formules ---------- */
function texHTML(tex, display = false) {
  if (host.tex) return host.tex(tex, display);
  if (!window.katex) return null;
  try { return window.katex.renderToString(tex, { displayMode: display, throwOnError: false, strict: false, trust: true }); } catch { return null; }
}
function putTex(el, tex) {
  const h = texHTML(tex);
  if (h === null) el.textContent = tex; else el.innerHTML = h;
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
    } else el.append(p.replace(/ (?=[:;?!»])/g, ' '));
  }
}
/** Positions `[début, fin]` des `\blank[id]{…}` d'une formule, dans l'ordre (comme json_engine::express::scan_blanks). */
function trousTex(tex) {
  const out = []; let i = 0;
  while ((i = tex.indexOf('\\blank', i)) >= 0) {
    let j = i + 6;
    if (/[a-zA-Z]/.test(tex[j] || '')) { i = j; continue; }
    if (tex[j] === '[') { const k = tex.indexOf(']', j); if (k < 0) break; j = k + 1; }
    while (tex[j] === ' ') j++;
    if (tex[j] !== '{') { i = j; continue; }
    let d = 0, k = j;
    for (; k < tex.length; k++) { const c = tex[k]; if (c === '\\') { k++; continue; } if (c === '{') d++; else if (c === '}' && --d === 0) break; }
    out.push([i, k + 1]); i = k + 1;
  }
  return out;
}
const ecrire = (el, b, s) => (b.dataset.tex === '1' ? putTex(el, '\\displaystyle ' + s) : putText(el, s));
const norme = (s) => String(s).replace(/\\[,;:! ]|\s+/g, '').replace(/[−–]/g, '-');

/* ---------- mémoire locale ---------- */
/* L'aperçu du Studio garde son état en mémoire vive : il survit aux reconstructions
   (une par frappe) sans rien écrire chez l'élève. */
const VIVE = new Map();
function memoire(cle, vive) {
  if (vive) return { lire: () => VIVE.get(cle) || {}, ecrire(o) { VIVE.set(cle, { ...(VIVE.get(cle) || {}), ...o }); } };
  const lire = () => { try { return JSON.parse(localStorage.getItem(cle) || '{}'); } catch { return {}; } };
  return { lire, ecrire(o) { try { localStorage.setItem(cle, JSON.stringify({ ...lire(), ...o })); } catch { /* mémoire indisponible */ } } };
}

/* ---------- bulles (choix et définitions) ---------- */
function poser(el, cible) {
  const r = (cible._ancre?.isConnected ? cible._ancre : cible).getBoundingClientRect();
  el.hidden = false;
  const w = el.offsetWidth, h = el.offsetHeight;
  el.style.left = Math.max(12, Math.min(r.left + r.width / 2 - w / 2, innerWidth - w - 12)) + 'px';
  el.style.top = (r.bottom + 12 + h > innerHeight && r.top - h - 12 > 64 ? r.top - h - 12 : r.bottom + 12) + 'px';
}

const ICON = {
  next: '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M4 12h16M13.5 5.5L20 12l-6.5 6.5"/></svg>',
  done: '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M5 12.5l4.5 4.5L19 7.5"/></svg>',
};

let partages = null; // mots de consigne communs (public/data/consignes.json)
function chargerConsignes(url) {
  if (partages) return partages;
  partages = fetch(url).then((r) => (r.ok ? r.json() : {})).catch(() => ({}));
  return partages;
}

let jxg = null;
function chargerJXG(url) {
  if (window.JXG) return Promise.resolve(window.JXG);
  if (jxg) return jxg;
  jxg = new Promise((ok, ko) => {
    const s = document.createElement('script');
    s.src = url; s.async = true;
    s.onload = () => (window.JXG ? ok(window.JXG) : ko(new Error('JSXGraph absent')));
    s.onerror = () => { jxg = null; ko(new Error('JSXGraph indisponible')); };
    document.head.append(s);
  });
  return jxg;
}

/* ======================================================================== */

function monter(root) {
  const D = JSON.parse(root.querySelector('.xp-data')?.textContent || '{}');
  const apercu = !!D.preview;
  const memo = memoire('xp:' + (D.sheet || ''), apercu);
  const chaps = $$('.chap', root), trous = $$('.blank-input', root);
  const picker = root.querySelector('.xp-picker'), bulle = root.querySelector('.xp-def'), menu = root.querySelector('.xp-menu');
  const barre = root.querySelector('.barre'), ou = root.querySelector('.ou');
  const nom = (b) => b.dataset.id;
  const duCours = (b) => !!b.dataset.bid;
  const P = { root, chaps, picker, bulle, menu, apercu, actif: null, ouverte: null, hautBulle: 0, figs: new Set() };
  root.classList.add('js');

  /* 1 = trouvé, 2 = réponse montrée. Le moteur fait foi pour les trous du cours. */
  const ids = new Set(trous.map(nom));
  const resolus = new Map(Object.entries(memo.lire().reponses || {}).filter(([k, v]) => ids.has(k) && (v === 1 || v === 2)));
  const duMoteur = new Set(D.revealed || []);
  if (!apercu) for (const b of trous) if (duCours(b)) { if (duMoteur.has(nom(b))) { if (!resolus.has(nom(b))) resolus.set(nom(b), 1); } else resolus.delete(nom(b)); }
  const garder = () => memo.ecrire({ reponses: Object.fromEntries(resolus) });
  const signaler = (b, on) => { if (duCours(b) && !apercu) host.send({ op: 'event', action: 'toggle-blank', data: { bid: b.dataset.bid, revealed: String(on) } }); };

  /* ---------- progression par section ---------- */
  const finies = new Set();
  function progres(nouveau) {
    for (const c of chaps) {
      const k = c.dataset.k;
      if (!k) { if (c.classList.contains('vue')) { ou.textContent = ''; barre.style.setProperty('--p', 0); } continue; }
      const t = trous.filter((b) => c.contains(b) && duCours(b)), n = t.filter((b) => resolus.has(nom(b))).length, tout = t.length > 0 && n === t.length;
      for (const e of $$(`[data-prog="${k}"]`, root)) e.textContent = n ? (tout ? 'terminé' : `${n} sur ${t.length}`) : '';
      if (c.classList.contains('vue')) {
        barre.style.setProperty('--p', t.length ? n / t.length : 0);
        ou.textContent = c.dataset.court || '';
        if (nouveau && tout && !finies.has(k)) { ou.textContent = 'Section terminée'; setTimeout(() => { if (c.classList.contains('vue')) ou.textContent = c.dataset.court; }, 2600); }
      }
      if (tout) finies.add(k); else finies.delete(k);
    }
  }

  /* ---------- trous ---------- */
  const surTrou = [];
  /* Formule dont un trou est pris dans un groupe (\boxed, \frac, \left…\right) : rendue d'un bloc,
     chaque trou devient une zone de la formule (« ? », « ··· » ou la réponse) ; son bouton reste
     dans le DOM, caché, et porte l'état comme les autres. */
  const boutons = (f) => $$(':scope>.blank-wrap>.blank-input', f);
  let pret = false;
  function dessiner(f, neuf) {
    const src = f.dataset.tex, bs = boutons(f); let t = '', last = 0;
    trousTex(src).forEach(([a, z], k) => {
      t += src.slice(last, a); last = z;
      const b = bs[k]; if (!b) return;
      if (b.hidden) t += `\\htmlData{xpb=${k},xps=${resolus.get(nom(b)) === 2 ? 'rv' : neuf === b ? 'rn' : 'r'}}{${b.dataset.ans}}`;
      else t += `\\htmlData{xpb=${k},xps=${b.dataset.mode === 'choix' ? 'c' : 'q'}}{\\text{${b.dataset.mode === 'choix' ? '···' : '?'}}}`;
    });
    putTex(f.querySelector('.xp-mk'), t + src.slice(last));
    for (const z of f.querySelectorAll('.xp-mk [data-xpb]')) {
      const b = bs[+z.dataset.xpb]; if (!b) continue;
      b._ancre = z;
      if (b.hidden && (b.dataset.mode !== 'clic' || b.closest('.solution'))) continue;
      z.tabIndex = 0; z.setAttribute('role', 'button');
      z.setAttribute('aria-label', b.hidden ? 'Cacher la réponse' : b.getAttribute('aria-label'));
      if (b.hidden) z.classList.add('repliable');
    }
  }
  const formuleDe = (b) => (b.parentElement?.parentElement?.classList.contains('xp-mf') ? b.parentElement.parentElement : null);
  function montrer(b, neuf) {
    if (b.hidden) return;
    const f = formuleDe(b);
    if (f) { b.hidden = true; if (pret) dessiner(f, neuf ? b : null); return; }
    const r = document.createElement('span');
    r.className = 'rep' + (neuf ? ' neuf' : '') + (resolus.get(nom(b)) === 2 ? ' vue' : '');
    ecrire(r, b, b.dataset.ans);
    b.hidden = true; b.after(r);
    if (b.dataset.mode !== 'clic' || b.closest('.solution')) return;
    /* dans le cours, un second toucher cache la réponse : on peut se tester à nouveau */
    r.tabIndex = 0; r.setAttribute('role', 'button'); r.title = 'Cacher la réponse'; r.classList.add('repliable');
    const cacher = (e) => { e.stopPropagation(); e.preventDefault(); effacer(b); signaler(b, false); garder(); progres(); surTrou.forEach((f) => f()); b.focus({ preventScroll: true }); };
    r.addEventListener('click', cacher);
    r.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') cacher(e); });
  }
  function effacer(b) {
    resolus.delete(nom(b));
    const r = b.nextElementSibling; if (r && r.classList.contains('rep')) r.remove();
    b.hidden = false; delete b.dataset.n; b.classList.remove('faux');
    const f = formuleDe(b); if (f && pret) dessiner(f);
  }
  function juste(b, vue) {
    if (b.hidden) return;
    resolus.set(nom(b), vue ? 2 : 1); garder(); signaler(b, true);
    fermer(); montrer(b, true); progres(true); surTrou.forEach((f) => f());
    if (b.closest('.solution')) apresTrou(b);
  }
  function fermer() { picker.hidden = true; if (P.actif) P.actif.setAttribute('aria-expanded', 'false'); P.actif = null; }
  function indice(t, reveler) {
    const e = picker.querySelector('.indice') || picker.appendChild(Object.assign(document.createElement('p'), { className: 'indice' }));
    e.setAttribute('role', 'status'); putText(e, t + ' ');
    if (reveler) { const v = document.createElement('button'); v.type = 'button'; v.textContent = 'Voir la réponse'; v.onclick = (x) => { x.stopPropagation(); juste(reveler, true); }; e.append(v); }
    if (P.actif) poser(picker, P.actif);
  }
  /* pourquoi ce choix est faux : l'explication prévue, sinon l'indice du trou */
  function expliquer(b, val) {
    let E = {}; try { E = JSON.parse(b.dataset.err || '{}'); } catch { /* réglage illisible */ }
    const v = norme(val), k = Object.keys(E).find((x) => norme(x) === v);
    return k !== undefined ? E[k] : b.dataset.hint || 'Essayez encore.';
  }
  const melange = (i, n) => {
    let s = (i + 11) * 2654435761 >>> 0; const t = [...Array(n).keys()];
    for (let k = n - 1; k > 0; k--) { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; const r = s % (k + 1); [t[k], t[r]] = [t[r], t[k]]; }
    return t;
  };
  function ouvrir(b) {
    if (b.dataset.mode === 'clic') return juste(b);
    if (P.actif === b && !picker.hidden) return;
    fermer(); P.actif = b; b.setAttribute('aria-expanded', 'true'); picker.replaceChildren();
    let ch = []; try { ch = JSON.parse(b.dataset.choices || '[]'); } catch { /* liste illisible */ }
    const bonne = norme(b.dataset.ans);
    for (const j of melange(trous.indexOf(b), ch.length)) {
      const c = document.createElement('button'); c.type = 'button'; c.className = 'choix'; c.setAttribute('aria-label', ch[j]); ecrire(c, b, ch[j]);
      c.addEventListener('click', (e) => {
        e.stopPropagation(); if (norme(ch[j]) === bonne) return juste(b);
        const n = b.dataset.n = +(b.dataset.n || 0) + 1; c.classList.add('non'); c.disabled = true;
        b.classList.remove('faux'); void b.offsetWidth; b.classList.add('faux');
        indice(expliquer(b, ch[j]), n >= 2 ? b : null);
      });
      picker.append(c);
    }
    poser(picker, b);
  }
  for (const b of trous) {
    b.addEventListener('click', (e) => { e.stopPropagation(); bulle.hidden = true; ouvrir(b); if (b.dataset.mode === 'choix' && e.detail === 0) picker.querySelector('button')?.focus({ preventScroll: true }); });
    if (resolus.has(nom(b))) montrer(b);
  }
  pret = true;
  for (const f of $$('.xp-mf', root)) dessiner(f);
  /* zone d'un trou dans une formule entière : elle relaie vers le bouton caché */
  const zone = (e) => {
    const z = e.target.closest?.('.xp-mk [data-xpb]'); if (!z || !root.contains(z)) return null;
    const b = boutons(z.closest('.xp-mf'))[+z.dataset.xpb]; return b ? [z, b] : null;
  };
  root.addEventListener('click', (e) => {
    const zb = zone(e); if (!zb) return;
    const b = zb[1]; e.stopPropagation(); bulle.hidden = true;
    if (!b.hidden) { ouvrir(b); if (b.dataset.mode === 'choix' && e.detail === 0) picker.querySelector('button')?.focus({ preventScroll: true }); return; }
    if (b.dataset.mode !== 'clic' || b.closest('.solution')) return;
    effacer(b); signaler(b, false); garder(); progres(); surTrou.forEach((f) => f());
    b._ancre?.focus({ preventScroll: true });
  });
  root.addEventListener('keydown', (e) => {
    if (e.key !== 'Enter' && e.key !== ' ') return;
    const zb = zone(e); if (!zb) return;
    e.preventDefault(); zb[0].click();
  });

  /* ---------- corrections par étapes : une seule ouverte à la fois ---------- */
  const exos = $$('.app', root).filter((z) => z.querySelector('.solution')).map((z) => {
    const q = (s) => z.querySelector(s);
    const o = { z, carte: q('.solution'), stylo: q('.crayon'), avant: q('.prec'), apres: q('.suiv'), compte: q('.compte'), pas: $$('.etape', z), barres: $$('.step-bars span', z), n: 1, aide: null };
    o.stylo.addEventListener('click', () => correction(o, o.carte.hidden));
    o.avant.addEventListener('click', () => bouger(o, o.n - 1));
    o.apres.addEventListener('click', (e) => { e.stopPropagation(); avancer(o); });
    q('.refaire')?.addEventListener('click', () => refaire(o));
    return o;
  });
  P.exos = exos;
  /* mise en page de manuel : dans une question, les signes =, ≡ et ⟺ partagent le même axe ;
     si la place manque, les raisons passent dessous, puis chaque calcul s'aligne seul, puis se resserre. */
  function aligner(o) {
    const C = $$('.eqs', o.carte); if (!C.length) return;
    const caches = o.pas.filter((p) => p.hidden), voiles = $$('.voile', o.carte);
    caches.forEach((p) => { p.hidden = false; }); voiles.forEach((v) => v.classList.remove('voile'));
    const groupes = Object.values(Object.groupBy(C, (c) => {
      const s = c.querySelector('.r annotation');
      return c.closest('.etape').dataset.q + (s && /iff|arrow/.test(s.textContent) ? s.textContent : '');
    }));
    const pose = (g, note) => {
      const W = ['i', 'g', 'r', 'd', 'n'].map((k) => Math.ceil(Math.max(0, ...g.flatMap((c) => $$(`.l>.${k}`, c).map((x) => x.getBoundingClientRect().width)))));
      if (!note) W[4] = 0; else if (W.reduce((a, b) => a + b, W[4]) <= g[0].clientWidth) W[0] += W[4];
      const tot = W.reduce((a, b) => a + b, 0), large = Math.max(tot, ...g.flatMap((c) => $$('.u', c).map((x) => x.getBoundingClientRect().width)));
      g.forEach((c) => { c.style.gridTemplateColumns = W.map((w) => w + 'px').join(' '); });
      return large <= g[0].clientWidth;
    };
    const gauche = (c) => Math.max(0, ...$$('.l>.g', c).map((x) => x.getBoundingClientRect().width));
    const proches = groupes.flatMap((g) => { const L = g.map(gauche), m = Math.max(...L), gros = g.filter((c, i) => m - L[i] <= 80), loin = g.filter((c, i) => m - L[i] > 80); return loin.length ? [gros, ...loin.map((c) => [c])] : [g]; });
    for (const g of proches) {
      if (!g.length) continue;
      g.forEach((c) => c.classList.remove('bas', 'serre'));
      if (pose(g, true)) continue;
      g.forEach((c) => c.classList.add('bas')); if (pose(g, false)) continue;
      g.forEach((c) => { if (!pose([c], false)) { c.classList.add('serre'); pose([c], false); } });
    }
    caches.forEach((p) => { p.hidden = true; }); voiles.forEach((v) => v.classList.add('voile'));
  }
  P.aligner = () => P.ouverte && aligner(P.ouverte);
  /* la suite d'un raisonnement reste cachée tant que le trou qui la précède n'est pas rempli */
  const morceaux = (p) => [...p.querySelector(':scope>div').children].flatMap((x) => (x.classList.contains('eqs') ? [...x.children] : [x]));
  const attente = (p) => trous.find((b) => p.contains(b) && !resolus.has(nom(b)));
  function voiler(p, neuf) {
    const b = attente(p); let apres = false;
    for (const m of morceaux(p)) {
      const cache = apres, etait = m.classList.contains('voile'); m.classList.toggle('voile', cache);
      if (neuf && etait && !cache) m.classList.add('paru');
      if (b && m.contains(b)) apres = true;
    }
    for (const e of p.querySelectorAll('.eqs')) e.classList.toggle('voile', [...e.children].every((l) => l.classList.contains('voile')));
    p.classList.toggle('attend-rep', !!b);
  }
  function score(o) { const z = o.z.querySelector('.score'); if (z) z.hidden = trous.some((b) => o.carte.contains(b) && !resolus.has(nom(b))); }
  function apresTrou(b) {
    const o = exos.find((x) => x.carte.contains(b)); if (!o) return;
    voiler(b.closest('.etape'), true); score(o); etapes(o);
    const cell = b.nextElementSibling?.closest('.l>span');
    if (cell && cell.scrollWidth > parseFloat(getComputedStyle(cell).width) + 1) aligner(o);
    setTimeout(() => P.ouverte === o && montrerPas(o), 60);
  }
  function avancer(o) {
    const b = attente(o.pas[o.n - 1]);
    if (!b) return bouger(o, o.n + 1);
    if (b.dataset.mode === 'clic') return juste(b);
    if (o.aide === b) { o.aide = null; return juste(b, true); }
    o.aide = b; ouvrir(b); etapes(o);
  }
  function refaire(o) {
    trous.filter((b) => o.carte.contains(b)).forEach(effacer); garder();
    o.aide = null; o.n = 1; o.pas.forEach((p) => voiler(p)); score(o); etapes(o); aligner(o); progres(); montrerPas(o);
  }
  function etapes(o) {
    o.pas.forEach((p, i) => { p.hidden = i >= o.n; p.classList.toggle('passe', i < o.n - 1); });
    o.barres.forEach((b, i) => b.classList.toggle('filled', i < o.n));
    o.compte.textContent = `${o.n} / ${o.pas.length}`; o.avant.disabled = o.n === 1;
    const b = attente(o.pas[o.n - 1]), fin = !b && o.n === o.pas.length;
    const lib = b ? (b.dataset.mode === 'clic' || o.aide === b ? 'Voir la réponse' : 'Choisir une réponse') : fin ? 'Terminer la correction' : 'Étape suivante';
    if (o.apres.dataset.fin !== String(fin)) { o.apres.dataset.fin = String(fin); o.apres.innerHTML = fin ? ICON.done : ICON.next; }
    o.apres.title = lib; o.apres.setAttribute('aria-label', lib);
  }
  function correction(o, on) {
    if (on && P.ouverte && P.ouverte !== o) correction(P.ouverte, false);
    o.carte.hidden = !on; o.z.classList.toggle('ouverte', on); root.classList.toggle('focus-mode', on);
    o.stylo.setAttribute('aria-expanded', String(on));
    o.stylo.title = on ? 'Fermer la correction' : 'Correction pas à pas'; o.stylo.setAttribute('aria-label', o.stylo.title);
    P.ouverte = on ? o : null;
    if (on) { o.n = 1; o.aide = null; o.pas.forEach((p) => voiler(p)); score(o); etapes(o); aligner(o); setTimeout(() => montrerPas(o), 60); } else fermer();
  }
  P.correction = correction;
  /* on ne fait défiler que si l'étape ou les boutons sortent de l'écran */
  function montrerPas(o) {
    const bas = o.z.querySelector('.pas').getBoundingClientRect().bottom + 28, haut = o.pas[o.n - 1].getBoundingClientRect().top - 90;
    if (bas > innerHeight) scrollBy({ top: Math.min(bas - innerHeight, haut), behavior: calme() ? 'auto' : 'smooth' });
  }
  const bouger = (o, n) => { if (n > o.pas.length) return correction(o, false); if (n < 1) return; o.n = n; etapes(o); montrerPas(o); };
  P.clavier = (s) => {
    const o = P.ouverte; if (!o) return false;
    if (s > 0) { if (o.n < o.pas.length || attente(o.pas[o.n - 1])) avancer(o); } else bouger(o, o.n - 1);
    return true;
  };

  /* une figure peut changer de lecture quand le trou correspondant est trouvé */
  const fait = (rep) => trous.some((b) => duCours(b) && norme(b.dataset.ans) === norme(rep) && resolus.has(nom(b)));
  surTrou.push(() => { for (const b of P.figs) b._fig?.maj(); });

  /* ---------- auto-évaluation, portrait ---------- */
  const bil = memo.lire().bilan || {};
  for (const c of chaps) {
    const cases = $$('.eval-check', c), sceau = c.querySelector('.maitrise'); if (!cases.length) continue;
    (bil[c.dataset.k] || []).forEach((v, i) => { if (cases[i]) cases[i].checked = !!v; });
    const maj = () => { if (sceau) sceau.hidden = !cases.every((x) => x.checked); };
    cases.forEach((x) => x.addEventListener('change', () => { maj(); const b = memo.lire().bilan || {}; b[c.dataset.k] = cases.map((y) => y.checked); memo.ecrire({ bilan: b }); }));
    maj();
  }
  const carte = root.querySelector('.gauss'), cit = root.querySelector('#xp-quote');
  carte?.addEventListener('click', () => { if (!cit) return; cit.hidden = !cit.hidden; carte.setAttribute('aria-expanded', String(!cit.hidden)); });

  /* ---------- lexique et mots de consigne ---------- */
  let MOTS = { ...(D.mots || {}) };
  if (D.consignes) chargerConsignes(D.consignes).then((m) => { MOTS = { ...m, ...(D.mots || {}) }; });
  const ouvrirBulle = (t, html) => { bulle.innerHTML = html; for (const k of bulle.querySelectorAll('[data-x]')) { putText(k, k.dataset.x); k.removeAttribute('data-x'); } poser(bulle, t); P.hautBulle = scrollY; };
  const attr = (s) => String(s ?? '').replace(/&/g, '&amp;').replace(/"/g, '&quot;').replace(/</g, '&lt;');
  function definir(t) {
    const e = (D.lex || {})[t.dataset.g]; if (!e) return;
    const [fr, ar, dfr, dar] = e;
    ouvrirBulle(t, `<h4><span data-x="${attr(fr)}"></span><span class="ar" lang="ar" dir="rtl" data-x="${attr(ar)}"></span></h4><p data-x="${attr(dfr)}"></p>${dar ? `<p class="ar" lang="ar" dir="rtl" data-x="${attr(dar)}"></p>` : ''}`);
  }
  function traduire(t) {
    const m = MOTS[t.dataset.m]; if (!m) return;
    ouvrirBulle(t, `<h4 class="ar sens" lang="ar" dir="rtl"><span data-x="${attr(m.ar)}"></span><bdi lang="fr" dir="ltr">${attr(m.fr)}</bdi></h4>${m.sens ? `<p class="ar" lang="ar" dir="rtl" data-x="${attr(m.sens)}"></p>` : ''}`);
  }
  for (const [sel, fn] of [['.terme', definir], ['.mot-ar', traduire]]) {
    for (const t of $$(sel, root)) {
      t.addEventListener('click', (e) => { e.stopPropagation(); fn(t); });
      t.addEventListener('keydown', (e) => { if (e.key === 'Enter' || e.key === ' ') { e.preventDefault(); e.stopPropagation(); fn(t); } });
    }
  }

  /* ---------- sommaire ---------- */
  if (menu) {
    if (!menu.id) menu.id = 'xp-menu';
    menu.setAttribute('closedby', 'any');
    const menuBtn = root.querySelector('[data-xp-menu]');
    if (menuBtn) {
      menuBtn.setAttribute('commandfor', menu.id);
      menuBtn.setAttribute('command', 'show-modal');
      if (!('commandForElement' in HTMLButtonElement.prototype)) {
        menuBtn.addEventListener('click', () => menu.showModal());
      }
    }
    if (!('closedBy' in HTMLDialogElement.prototype)) {
      const outside = (e) => {
        const r = menu.getBoundingClientRect();
        return e.clientX < r.left || e.clientX > r.right || e.clientY < r.top || e.clientY > r.bottom;
      };
      let pressedOutside = false;
      menu.addEventListener('pointerdown', (e) => { pressedOutside = outside(e); });
      menu.addEventListener('pointerup', (e) => { if (pressedOutside && outside(e) && menu.open) menu.close(); pressedOutside = false; });
    }
    menu.addEventListener('click', (e) => { if (e.target.closest('.ferme-d, [data-xp-go]')) menu.close(); });
  }
  function toutEffacer() {
    for (const b of trous) if (resolus.has(nom(b))) { signaler(b, false); effacer(b); }
    resolus.clear(); garder(); progres(); surTrou.forEach((f) => f());
  }

  /* ---------- menu « … » : réglages de lecture et actions sur la fiche ---------- */
  const opts = root.querySelector('#xp-options'), plus = root.querySelector('.barre .plus');
  if (opts && plus) options(opts, plus);
  function options(o, btn) {
    const CLE = 'xp:prefs', Z = [85, 90, 100, 110, 120, 135];
    let pr = {}; try { pr = JSON.parse(localStorage.getItem(CLE) || '{}'); } catch { /* stockage indisponible */ }
    let z = Z.includes(pr.z) ? pr.z : 100, ar = pr.ar !== false;
    const zv = o.querySelector('[data-xo-zv]'), arB = o.querySelector('[data-xo-ar]');
    const [zm, zp] = [o.querySelector('[data-xo-z="-1"]'), o.querySelector('[data-xo-z="1"]')];
    const kbd = o.querySelector('[data-xo-kbd]');
    if (kbd && /Mac|iP(hone|ad)/.test(navigator.platform || navigator.userAgent)) kbd.textContent = '⌘ P';
    const appliquer = () => {
      root.style.setProperty('--xp-z', String(z / 100));
      root.classList.toggle('sans-ar', !ar);
      zv.textContent = `${z} %`; zm.disabled = z === Z[0]; zp.disabled = z === Z[Z.length - 1];
      arB.setAttribute('aria-checked', String(ar));
    };
    const sauver = () => { if (!apercu) try { localStorage.setItem(CLE, JSON.stringify({ z, ar })); } catch { /* idem */ } };
    appliquer();

    /* le libellé d'une action dit brièvement ce qui s'est passé, puis revient */
    const dire = (t, msg, ms = 1800) => {
      const l = t.querySelector('.xo-l'); if (!l) return;
      l.dataset.base ??= l.textContent; l.textContent = msg; clearTimeout(t._dit);
      t._dit = setTimeout(() => { l.textContent = l.dataset.base; t.classList.remove('arme'); delete t.dataset.arme; }, ms);
    };
    async function partager(t) {
      const url = location.href, title = document.title;
      if (navigator.share && matchMedia('(pointer: coarse)').matches) {
        try { await navigator.share({ title, url }); o.hidePopover(); } catch { /* partage annulé */ }
        return;
      }
      try { await navigator.clipboard.writeText(url); dire(t, 'Lien copié'); } catch { dire(t, 'Copie impossible'); }
    }

    o.addEventListener('click', (e) => {
      const t = e.target.closest('button'); if (!t || t.disabled) return;
      if (t.dataset.xoZ) {
        const i = Math.max(0, Math.min(Z.length - 1, Z.indexOf(z) + Number(t.dataset.xoZ)));
        z = Z[i]; appliquer(); sauver(); requestAnimationFrame(() => P.aligner?.());
        if (t.disabled) (t === zm ? zp : zm).focus({ preventScroll: true });
      } else if (t.hasAttribute('data-xo-ar')) {
        ar = !ar; appliquer(); sauver(); requestAnimationFrame(() => P.aligner?.());
      } else if (t.hasAttribute('data-xo-share')) {
        partager(t);
      } else if (t.hasAttribute('data-xo-print')) {
        o.hidePopover(); setTimeout(() => print(), 80);
      } else if (t.hasAttribute('data-xp-reset')) {
        /* geste à confirmer : on perd les réponses trouvées de toute la fiche */
        if (!resolus.size) { dire(t, 'Aucun trou rempli'); return; }
        if (!t.dataset.arme) { t.dataset.arme = '1'; t.classList.add('arme'); dire(t, `Effacer ${resolus.size} réponse${resolus.size > 1 ? 's' : ''} ?`, 3500); return; }
        toutEffacer(); dire(t, 'Trous remis à zéro'); setTimeout(() => o.hidePopover(), 650);
      }
    });

    /* clavier : flèches, Début, Fin ; Échap est géré par le popover lui-même */
    o.addEventListener('keydown', (e) => {
      if (!/^(ArrowDown|ArrowUp|Home|End)$/.test(e.key)) return;
      e.preventDefault(); e.stopPropagation();
      const l = $$('button:not(:disabled)', o), i = l.indexOf(document.activeElement);
      const n = e.key === 'Home' ? 0 : e.key === 'End' ? l.length - 1 : (i + (e.key === 'ArrowDown' ? 1 : -1) + l.length) % l.length;
      l[n]?.focus();
    });

    /* placement : ancrage CSS quand le navigateur le connaît, sinon calculé ici */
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
      if (ouvert) { placer(); requestAnimationFrame(() => o.querySelector('button:not(:disabled)')?.focus({ preventScroll: true })); }
      else if (!document.activeElement || document.activeElement === document.body || o.contains(document.activeElement)) btn.focus({ preventScroll: true });
    });
    addEventListener('resize', () => { if (o.matches(':popover-open')) placer(); });
  }

  /* ---------- une section à la fois ---------- */
  const io = 'IntersectionObserver' in window && !calme()
    ? new IntersectionObserver((E) => E.forEach((e) => { if (e.isIntersecting) { e.target.classList.add('in'); io.unobserve(e.target); } }), { rootMargin: '0px 0px -7% 0px' })
    : null;
  const figIO = 'IntersectionObserver' in window ? new IntersectionObserver((E) => E.forEach((e) => { if (e.isIntersecting) { figIO.unobserve(e.target); figure(e.target); } }), { rootMargin: '200px 0px' }) : null;
  function figure(box) {
    if (P.figs.has(box)) return; P.figs.add(box);
    const stage = box.querySelector('.stage'), cible = box.querySelector('.xp-jxg');
    const note = Object.assign(document.createElement('span'), { className: 'xp-charge', textContent: 'Figure en préparation…' });
    stage.append(note);
    Promise.all([chargerJXG(D.jxg), import(/* @vite-ignore */ new URL(box.dataset.src, document.baseURI).href)])
      .then(([JXG, mod]) => { note.remove(); mountFigure(box, cible, mod.default || mod, { JXG, tex: texHTML, calme: calme(), fait }); })
      .catch((err) => { note.textContent = 'Figure indisponible'; note.classList.add('erreur'); console.warn('[express] figure', box.dataset.fig, err); });
  }
  function observer(c) {
    for (const e of $$('.rv:not(.in)', c)) io ? io.observe(e) : e.classList.add('in');
    for (const b of $$('.fig-box[data-kind="jsxgraph"]', c)) figIO ? figIO.observe(b) : figure(b);
  }
  function aller(k, focus) {
    const c = chaps.find((x) => x.dataset.k === k) || chaps[0];
    if (P.ouverte) correction(P.ouverte, false);
    picker.hidden = bulle.hidden = true; P.actif = null;
    chaps.forEach((x) => x.classList.toggle('vue', x === c));
    for (const b of $$('.plan [data-xp-go]', root)) b.dataset.xpGo === c.dataset.k ? b.setAttribute('aria-current', 'true') : b.removeAttribute('aria-current');
    memo.ecrire({ section: c.dataset.k });
    if (!apercu) {
      document.title = (c.dataset.court ? c.dataset.court + ' · ' : '') + (D.title || 'Révision');
      scrollTo(0, 0);
    }
    if (focus) c.querySelector('h1,h2')?.focus({ preventScroll: true });
    progres(); observer(c);
  }
  /* passage d'une section à l'autre : la lettre se transforme, la page glisse dans le sens de la lecture */
  function passer(k) {
    const de = chaps.findIndex((c) => c.classList.contains('vue')), vers = Math.max(0, chaps.findIndex((c) => c.dataset.k === k));
    if (apercu || !document.startViewTransition || calme() || document.hidden) return aller(k, !apercu);
    const html = document.documentElement;
    html.classList.add('xp-vt'); html.classList.toggle('recule', vers < de);
    const l = de === 0 && vers > 0 ? root.querySelector(`#xp-accueil .plan [data-xp-go="${k}"] b`) : null;
    if (l) l.style.viewTransitionName = 'lettre';
    const t = document.startViewTransition(() => { if (l) l.style.viewTransitionName = ''; aller(k, true); });
    t.finished.catch(() => {}).finally(() => html.classList.remove('xp-vt', 'recule'));
    t.ready.catch(() => {});
  }
  P.passer = passer;
  root.addEventListener('click', (e) => {
    const go = e.target.closest('[data-xp-go]');
    if (go && root.contains(go)) { e.preventDefault(); passer(go.dataset.xpGo); }
  });
  /* Studio : l'aperçu suit la section éditée (indice dans la fiche, -1 = accueil) */
  P.montrer = (i) => {
    const c = i < 0 ? chaps[0] : chaps.filter((x) => x.dataset.k)[i];
    if (c && !c.classList.contains('vue')) aller(c.dataset.k, false);
  };
  P.voisine = (s) => { const i = chaps.findIndex((c) => c.classList.contains('vue')) + s; if (chaps[i]) passer(chaps[i].dataset.k); };

  /* ---------- synchronisation venue du moteur (autre appareil, réinitialisation) ---------- */
  P.sync = (bids) => {
    const vus = new Set([...bids].filter((b) => b.startsWith(`b:${D.sheet}:`)).map((b) => b.split(':').slice(3).join(':')));
    let change = false;
    for (const b of trous) {
      if (!duCours(b)) continue;
      const on = vus.has(nom(b));
      if (on && !resolus.has(nom(b))) { resolus.set(nom(b), 1); montrer(b); change = true; }
      else if (!on && resolus.has(nom(b))) { effacer(b); change = true; }
    }
    if (change) { garder(); progres(); }
  };

  const depart = memo.lire().section;
  aller(chaps.some((c) => c.dataset.k === depart) ? depart : '', false);
  return P;
}

/* ---------- gestes communs (un seul jeu d'écouteurs pour toute la SPA) ---------- */
let ecoute = false;
function ecouter() {
  if (ecoute) return; ecoute = true;
  document.addEventListener('click', (e) => {
    if (!cur?.root.isConnected) return;
    if (!e.target.closest('.xp-def')) cur.bulle.hidden = true;
    if (!e.target.closest('.xp-picker,.blank-input')) { cur.picker.hidden = true; if (cur.actif) cur.actif.setAttribute('aria-expanded', 'false'); cur.actif = null; }
  });
  addEventListener('scroll', () => {
    if (!cur?.root.isConnected) return;
    if (Math.abs(scrollY - cur.hautBulle) > 40) cur.bulle.hidden = true;
    if (!cur.picker.hidden && cur.actif) poser(cur.picker, cur.actif);
  }, { passive: true });
  let retard = 0;
  addEventListener('resize', () => { clearTimeout(retard); retard = setTimeout(() => cur?.root.isConnected && cur.aligner(), 120); });
  document.fonts?.addEventListener?.('loadingdone', () => cur?.root.isConnected && cur.aligner());
  document.addEventListener('keydown', (e) => {
    if (!cur?.root.isConnected) return;
    const optsOuvert = !!cur.root.querySelector('#xp-options:popover-open');
    if (e.key === 'Escape') { cur.picker.hidden = cur.bulle.hidden = true; if (cur.ouverte && !cur.menu.open && !optsOuvert) cur.correction(cur.ouverte, false); return; }
    if (cur.apercu || !/^Arrow(Left|Right)$/.test(e.key) || e.altKey || e.ctrlKey || e.metaKey || cur.menu.open || optsOuvert) return;
    if (e.target.closest?.('input,textarea,select,[contenteditable],.jxgbox,.xp-picker')) return;
    const s = e.key === 'ArrowRight' ? 1 : -1;
    if (!cur.clavier(s)) cur.voisine(s);
  });
}

/** Monte la page express contenue dans `scope` (appelé après chaque rendu de l'hôte). */
export function mountExpress(scope, h) {
  const root = scope?.id === 'xp' ? scope : scope?.querySelector?.('#xp');
  if (!root || root.dataset.xpMounted === '1') return;
  root.dataset.xpMounted = '1';
  if (h) host = h;
  ecouter();
  try { cur = monter(root); } catch (err) { console.error('[express] montage impossible', err); root.classList.remove('js'); }
}

/** Trous révélés connus du moteur (synchronisation entre appareils). */
export function syncExpress(revealed) {
  if (cur?.root.isConnected) cur.sync(revealed);
}

/** Studio : affiche dans l'aperçu la section d'indice `i` (-1 = accueil). */
export function showExpressSection(i) {
  if (cur?.root.isConnected && cur.apercu) cur.montrer(i);
}
