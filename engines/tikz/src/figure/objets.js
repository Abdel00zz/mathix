/* Ce que l'élève prend en main dans le dessin : un objet à toucher (`touche=a`), une tuile à poser (`tuile=A`), un trait à
   tirer d'une prise à une cible, une réponse à écrire (`saisie=K`).
   Chaque objet reçoit, au-dessus de la figure, une copie transparente de sa forme : elle garde le doigt, le focus du
   clavier et le nom lu par un lecteur d'écran, même quand le dessin en dessous est refait à chaque image. */
import { compile } from '../expression.js';
import { JEU, ancres, caseSous, declaration, lisTableau, ordonneRangs, range, tableau } from '../tuiles.js';
import { calculsDe } from '../saisie.js';
import { active, clavierSaisie } from './pave.js';
import { rouvre } from './verdict.js';
import { NS, borne, calme } from './outils.js';

const DOIGT = 44; // la plus petite cible confortable, en pixels
const GLISSE = 190; // une tuile lâchée rejoint sa place, en ms
const FORME = ['d', 'cx', 'cy', 'r', 'rx', 'ry', 'x', 'y', 'width', 'height', 'points', 'x1', 'y1', 'x2', 'y2', 'transform', 'clip-path', 'fill-rule'];
const cree = (t, a = {}, p) => {
  const e = document.createElementNS(NS, t);
  for (const k in a) if (a[k] !== null && a[k] !== undefined) e.setAttribute(k, a[k]);
  if (p) p.appendChild(e);
  return e;
};
const parle = (s) => s.replace(/\\[a-z]*frac\s*\{([^{}]*)\}\s*\{([^{}]*)\}/g, '$1 sur $2').replace(/\\(?:times|cdot)(?![A-Za-z])/g, ' fois ').replace(/\\[,;: ]|[$\\{}]/g, '').replace(/\s+/g, ' ').trim();

/* ---------- valeurs ---------- */
/** Valeurs de départ des objets, et calculs que l'auteur peut lire : \pn, \K, \Kn. */
export function prepareObjets(figure, avant) {
  const { D, V, calc, env } = figure, lis = (s) => compile(s)(env);
  for (const T of D.touches) {
    const x = avant?.[T.n];
    if (T.fois) {
      const L = T.v.length > 1 ? T.v.map(lis) : Array(T.fois).fill(lis(T.v[0]));
      V[T.n] = typeof x === 'string' && lisTableau(x).length === T.fois ? x : tableau(L);
      calc[T.n + 'n'] = () => lisTableau(figure.V[T.n]).filter(Boolean).length;
    } else V[T.n] = typeof x === 'number' ? x : lis(T.v[0]);
  }
  figure.T = {};
  for (const t of D.tuiles) {
    figure.T[t.n] = { d: t, p: [0, 0], vise: undefined, de: null, t0: 0 };
    V[t.n] = typeof avant?.[t.n] === 'number' ? avant[t.n] : V[t.n] || 0;
  }
  D.cases.forEach((c, i) => {
    const posee = () => D.tuiles.findIndex((t) => figure.V[t.n] === i + 1);
    calc[c.n] = () => { const j = posee(); return j < 0 ? 0 : compile(D.tuiles[j].vaut)(figure.env); };
    calc[c.n + 'n'] = () => posee() + 1;
  });
  for (const z of D.saisies) {
    const n = `${z.n}ecrit`;
    V[n] = typeof avant?.[n] === 'string' ? avant[n] : typeof V[n] === 'string' ? V[n] : '';
    Object.assign(calc, calculsDe(z, () => String(figure.V[n] || '')));
  }
  figure.liens = D.relie ? ancres(D) : null;
  figure.choisie = null;
  figure.tenue = null;
  figure.rangs = null;
}
/** Avant chaque dessin : tableaux complets, une tuile par case, et la place de chaque tuile à cet instant. */
export function placeObjets(figure) {
  const { D, V } = figure;
  if (!D) return;
  for (const T of D.touches) if (T.fois && typeof V[T.n] !== 'string') V[T.n] = tableau(Array(T.fois).fill(+V[T.n] || 0));
  if (!D.tuiles.length) return;
  const lis = (s) => compile(s)(figure.env), R = ordonneRangs(D, V, figure.rangs), H = figure.tenue, t = performance.now();
  for (const c of D.cases) c.p = [lis(c.x), lis(c.y)];
  let bouge = false;
  const N = figure.liens;
  for (const [i, { n, x, y }] of D.tuiles.entries()) {
    const T = figure.T[n];
    V[n] = R[n];
    if (H?.n === n) { T.p = H.p; T.vise = null; T.de = null; } else {
      const k = H ? H.rangs[n] : R[n], q = N ? (k ? N.arr[k - 1] : N.dep[i]) : k ? D.cases[k - 1].p : [lis(x), lis(y)];
      if (T.vise !== undefined && T.vise !== k && !calme() && !figure.o.fixe) { T.de = T.p; T.t0 = t; }
      T.vise = k;
      if (T.de) {
        const u = borne((t - T.t0) / GLISSE, 0, 1), v = 1 - (1 - u) ** 3;
        T.p = [T.de[0] + (q[0] - T.de[0]) * v, T.de[1] + (q[1] - T.de[1]) * v];
        if (u < 1) bouge = true; else T.de = null;
      } else T.p = q;
    }
    V[n + 'x'] = T.p[0];
    V[n + 'y'] = T.p[1];
  }
  figure.rangs = R;
  if (bouge) figure.manipule();
}
/** Points nommés du dessin : points mobiles, tuiles et cases. */
export function lieux(figure) {
  const r = {};
  for (const n in figure.P) r[n] = figure.P[n].p;
  for (const n in figure.T) r[n] = figure.T[n].p;
  for (const c of [...(figure.D?.cases || []), ...(figure.D?.saisies || [])]) if (c.p) r[c.n] = c.p;
  return r;
}

/* ---------- actions ---------- */
function change(figure) {
  figure.arrete();
  figure.manipule();
  figure.emet('change', figure.variables);
}
/** L'objet touché passe à l'état suivant ; `touche={m:2}` donne la valeur 2 à \m. */
export function touche(figure, n, i = null) {
  const T = figure.D.touches.find((x) => x.n === n), V = figure.V;
  if (!T || figure.fige_) return false;
  if (T.fois) { const L = lisTableau(V[n]); L[i] = (L[i] + 1) % T.sur; V[n] = tableau(L); }
  else if (i !== null) { if (V[n] === i) return false; V[n] = i; }
  else V[n] = ((Math.round(V[n]) || 0) + 1) % T.sur;
  change(figure);
  return true;
}
/** La page donne une case à une tuile : même règle que le geste, tout de suite, même hors écran. */
export function fixeRang(figure, n, k) {
  const { D, V } = figure, avant = figure.rangs || ordonneRangs(D, V, null);
  figure.rangs = range(avant, n, ordonneRangs(D, { [n]: k }, null)[n]);
  for (const m in figure.rangs) V[m] = figure.rangs[m];
}
/** Pose la tuile n dans la case k ; 0 la rend à la réserve. */
export function posee(figure, n, k) {
  const R = range(figure.rangs, n, k, figure.D.relie), V = figure.V;
  if (!Object.keys(R).some((m) => R[m] !== V[m])) { figure.manipule(); return false; }
  for (const m in R) V[m] = R[m];
  figure.rangs = R;
  change(figure);
  return true;
}
/** Relier sans glisser : on touche la prise, puis la cible, dans l'ordre que l'on veut. */
function choisis(figure, o) {
  const c = figure.choisie;
  figure.choisie = null;
  if (c && c.genre !== o.genre) { const [a, b] = o.genre === 'cible' ? [c, o] : [o, c]; posee(figure, a.n, figure.D.cases.findIndex((x) => x.n === b.n) + 1); }
  else { if (c?.n !== o.n) figure.choisie = o; figure.marque(); }
}
/** Une tuile simplement touchée va dans la première case libre, ou revient en réserve. */
function tape(figure, n) {
  const R = figure.rangs, libre = figure.D.cases.findIndex((_, i) => !Object.values(R).includes(i + 1)) + 1;
  if (R[n] || libre) posee(figure, n, R[n] ? 0 : libre);
}

/** La tuile en main se peint par-dessus les autres. */
export function auDessus(figure, scene) {
  const n = figure.tenue?.n, G = n && new Set(scene.prises.filter((q) => q.n === n && q.genre === 'tuile').flatMap((q) => q.g));
  if (!G?.size) return scene;
  const tenu = (x) => G.has(x) || (x.t === 'g' && x.e?.length > 0 && x.e.every(tenu));
  return { ...scene, svg: [...scene.svg.filter((x) => !tenu(x)), ...scene.svg.filter(tenu)] };
}

/* ---------- zones à prendre ---------- */
const lieu = (figure, e) => {
  const b = figure.r.svg.getBoundingClientRect(), z = b.width / figure.W || 1;
  return [(e.clientX - b.left) / z + figure.ox, (e.clientY - b.top) / z + figure.oy];
};
const enCm = (figure, p) => [p[0] / figure.k, -p[1] / figure.k / figure.D.ey];
/* La marge d'un petit objet peut couvrir son voisin : c'est le plus proche du doigt qui répond. */
function proche(figure, o, e) {
  const p = lieu(figure, e);
  let r = o, d = Infinity;
  for (const x of figure.objets.values()) {
    const q = Math.hypot(Math.max(x.b[0] - p[0], 0, p[0] - x.b[2]), Math.max(x.b[1] - p[1], 0, p[1] - x.b[3]));
    if (q < d - 0.01 && q < DOIGT / 2) { d = q; r = x; }
  }
  return r;
}
const agit = (figure, o) => (o.genre === 'saisie' ? active(figure, o.n) : o.genre === 'cible' || (o.genre === 'tuile' && figure.D.relie) ? choisis(figure, o) : o.genre === 'tuile' ? tape(figure, o.n) : touche(figure, o.n, o.i));

function ecoute(figure, o, el, marge) {
  const cible = (e) => (marge ? proche(figure, o, e) : o);
  el.addEventListener('click', (e) => {
    const c = cible(e);
    if (c.genre !== 'tuile' && !figure.fige_) agit(figure, c);
    if (c.genre === 'saisie') c.el.focus({ preventScroll: true });
  });
  let d = null;
  el.addEventListener('touchstart', (e) => { if (!figure.fige_ && e.cancelable && cible(e.changedTouches[0]).genre === 'tuile') e.preventDefault(); }, { passive: false });
  el.addEventListener('pointerdown', (e) => {
    if (figure.fige_ || e.button || figure.tenue) return;
    const c = cible(e);
    if (c.genre !== 'tuile') return;
    const p = enCm(figure, lieu(figure, e)), q = figure.T[c.n].p;
    d = { id: e.pointerId, c, dec: figure.D.relie ? [0, 0] : [q[0] - p[0], q[1] - p[1]], x: e.clientX, y: e.clientY, part: false };
    try { el.setPointerCapture(e.pointerId); } catch (_) { /* pointeur déjà relâché */ }
    e.preventDefault();
    c.el.focus({ preventScroll: true });
  });
  el.addEventListener('pointermove', (e) => {
    if (!d || d.id !== e.pointerId) return;
    if (!d.part) {
      if (Math.hypot(e.clientX - d.x, e.clientY - d.y) < 4) return; // un doigt qui tremble n'a pas encore glissé
      d.part = true;
      figure.arrete();
      d.c.el.classList.add('mt-tenu');
      if (figure.D.verifie) rouvre(figure);
    }
    const p = enCm(figure, lieu(figure, e)).map((v, i) => v + d.dec[i]), n = d.c.n, k = caseSous(figure.D.cases, figure.T[n].d, p, figure.D.ey);
    figure.tenue = { n, p, k, rangs: range(figure.rangs, n, k, figure.D.relie) };
    figure.choisie = null;
    figure.manipule();
  });
  const lache = (e) => {
    if (!d || d.id !== e.pointerId) return;
    const { c, part } = d, t = figure.tenue;
    d = null;
    figure.tenue = null;
    c.el.classList.remove('mt-tenu');
    if (e.type !== 'pointerup') figure.manipule();
    else if (part && t) posee(figure, c.n, t.k);
    else agit(figure, c);
  };
  for (const t of ['pointerup', 'pointercancel', 'lostpointercapture']) el.addEventListener(t, lache);
}
function clavier(figure, o) {
  o.el.addEventListener('keydown', (e) => {
    if (figure.fige_ || e.ctrlKey || e.metaKey || e.altKey) return;
    if (o.genre === 'saisie') { if (clavierSaisie(figure, o.n, e)) e.preventDefault(); return; }
    if (e.key === 'Enter' || e.key === ' ') agit(figure, o);
    else if (o.genre === 'tuile' && /^Arrow|^Escape$/.test(e.key)) {
      const N = figure.D.cases.length + 1, pas = e.key === 'ArrowRight' || e.key === 'ArrowDown' ? 1 : -1;
      posee(figure, o.n, e.key === 'Escape' ? 0 : (figure.rangs[o.n] + pas + N) % N);
    } else return;
    e.preventDefault();
  });
}
const cleDe = (q) => `${q.genre} ${q.n} ${q.i ?? ''}`;
function dessine(o) {
  const F = [];
  const copie = (n, p) => {
    const a = {};
    for (const k of FORME) if (n.a?.[k] !== undefined) a[k] = n.a[k];
    // Un trait ouvert n'a pas d'intérieur : on l'épaissit pour le doigt.
    if (n.t === 'path' && !/Z\s*$/i.test(n.a?.d || '')) a['stroke-width'] = 24;
    const e = cree(n.t, a, p);
    for (const x of n.e || []) copie(x, e);
  };
  for (const e of o.el.querySelectorAll('.mt-zone')) e.remove();
  const z = cree('g', { class: 'mt-zone' }, o.el);
  o.b = [Infinity, Infinity, -Infinity, -Infinity];
  for (const q of o.liste) {
    for (const n of q.g) copie(n, z);
    for (const l of q.et) if (l.w && l.h) F.push([l.x - l.w / 2, l.y - l.h / 2, l.w, l.h, !q.g.length]);
    if (!q.g.length && !q.et.length) F.push([q.b[0], q.b[1], q.b[2] - q.b[0], q.b[3] - q.b[1], true]);
    for (const i of [0, 1]) { o.b[i] = Math.min(o.b[i], q.b[i]); o.b[i + 2] = Math.max(o.b[i + 2], q.b[i + 2]); }
  }
  for (const [x, y, width, height, seul] of F) cree('rect', { x, y, width, height, class: seul ? null : 'mt-mot' }, z);
  const [x0, y0, x1, y1] = o.b, w = Math.max(DOIGT, x1 - x0), h = Math.max(DOIGT, y1 - y0), petit = w > x1 - x0 || h > y1 - y0;
  const pose = (e, x, y, l, t) => { for (const [k, v] of [['x', x], ['y', y], ['width', l], ['height', t]]) e.setAttribute(k, +v.toFixed(2)); };
  pose(o.cerne, x0 - 3, y0 - 3, x1 - x0 + 6, y1 - y0 + 6);
  o.marge.toggleAttribute('hidden', !petit);
  if (petit) pose(o.marge, (x0 + x1 - w) / 2, (y0 + y1 - h) / 2, w, h);
}
function nomme(figure, o) {
  const d = o.d, nom = (i) => (d.noms.length > 1 ? d.noms[i] : d.noms[0] && `${d.noms[0]} ${i + 1}`) || `${o.n} ${i + 1}`;
  let t, etat = null;
  if (o.genre === 'saisie') t = `${parle(d.texte || '') || 'Réponse'}, ${parle(String(figure.V[`${o.n}ecrit`] || '')) || 'à écrire'}`;
  else if (o.genre === 'cible') t = parle(d.texte || '') || o.n;
  else if (o.genre === 'tuile') { const k = figure.rangs[o.n], c = k && (parle(figure.D.cases[k - 1].texte || '') || `case ${k}`); t = `${parle(d.texte) || o.n}, ${figure.D.relie ? (k ? `relié à ${c}` : 'à relier') : c || 'en réserve'}`; }
  else {
    const v = d.fois ? lisTableau(figure.V[o.n])[o.i] : figure.V[o.n];
    t = parle(d.fois ? nom(o.i) : o.i !== null ? nom(o.i - 1) : d.noms[0] || o.n);
    if (d.sur > 2 && o.i === null) t += `, état ${v}`;
    else etat = String(o.i !== null && !d.fois ? v === o.i : !!v);
  }
  if (o.t !== t) o.el.setAttribute('aria-label', (o.t = t));
  if (o.etat !== etat) { o.etat = etat; if (etat === null) o.el.removeAttribute('aria-pressed'); else o.el.setAttribute('aria-pressed', etat); }
}
/** Après chaque dessin : une zone par objet, à la place de l'objet. */
export function poseObjets(figure) {
  const r = figure.r, L = figure.scene.prises || [];
  for (const q of L) declaration(figure.D, q);
  if (figure.o.fixe || (!L.length && !figure.objets?.size)) return;
  if (!r.objets) {
    r.objets = cree('g', { class: 'mt-objets', fill: 'none', stroke: 'none' });
    r.svg.insertBefore(r.objets, r.mains);
    r.cible = cree('rect', { class: 'mt-visee', rx: 10, hidden: '' }, r.objets);
    r.marges = cree('g', {}, r.objets);
    r.zones = cree('g', {}, r.objets);
  }
  figure.objets ||= new Map();
  const G = new Map();
  for (const q of L) { const c = cleDe(q); if (!G.has(c)) G.set(c, []); G.get(c).push(q); }
  for (const [c, o] of figure.objets) if (!G.has(c)) { o.el.remove(); o.marge.remove(); figure.objets.delete(c); }
  for (const [c, liste] of G) {
    let o = figure.objets.get(c);
    if (!o) {
      const { genre, n, i } = liste[0];
      o = { genre, n, i, liste: [], el: cree('g', { class: `mt-objet mt-${genre}`, tabindex: 0, role: 'button' }, r.zones), marge: cree('rect', { class: `mt-objet mt-${genre}` }, r.marges) };
      o.cerne = cree('rect', { class: 'mt-cerne', rx: 11 }, o.el);
      ecoute(figure, o, o.el, false);
      ecoute(figure, o, o.marge, true);
      clavier(figure, o);
      figure.objets.set(c, o);
      r.svg.setAttribute('role', 'group');
    }
    o.d = declaration(figure.D, liste[0]);
    if (liste.length !== o.liste.length || liste.some((q, i) => q !== o.liste[i])) { o.liste = liste; dessine(o); }
    nomme(figure, o);
    o.el.classList.toggle('mt-choisi', figure.choisie?.genre === o.genre && figure.choisie.n === o.n || (o.genre === 'saisie' && figure.ecrit === o.n));
  }
  poseBarre(figure, r);
  const H = figure.tenue, q = H?.k ? figure.D.cases[H.k - 1] : null, k = figure.k;
  r.cible.toggleAttribute('hidden', !q);
  if (q) for (const [a, v] of [['x', (q.p[0] - (q.w - JEU) / 2) * k - 2], ['y', (-q.p[1] * figure.D.ey - (q.h - JEU) / 2) * k - 2], ['width', (q.w - JEU) * k + 4], ['height', (q.h - JEU) * k + 4]]) r.cible.setAttribute(a, v.toFixed(2));
}
/** Le trait qui clignote après le dernier signe tapé. */
function poseBarre(figure, r) {
  const o = figure.ecrit && figure.objets.get(`saisie ${figure.ecrit} `);
  r.barre ||= cree('rect', { class: 'mt-barre-texte', width: 2, rx: 1, height: 20 }, r.objets);
  r.barre.toggleAttribute('hidden', !o);
  if (!o) return;
  const l = o.liste[0].et[0], b = o.b;
  r.barre.setAttribute('x', (l?.w ? l.x + l.w / 2 + 2 : (b[0] + b[2]) / 2 - 1).toFixed(1));
  r.barre.setAttribute('y', ((b[1] + b[3]) / 2 - 10).toFixed(1));
}
/** Un nouveau code repart sans aucune zone. */
export function oublieObjets(figure) {
  for (const o of figure.objets?.values() || []) { o.el.remove(); o.marge.remove(); }
  figure.objets = new Map();
}
