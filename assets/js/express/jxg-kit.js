/* ==========================================================================
   Kit JSXGraph des fiches express — figures manipulables déclaratives.

   Un module de figure (public/data/<classe>/<chapitre>/figures/<id>.js) exporte
   par défaut un objet, ou une fonction (H) => objet qui reçoit les outils H :

     box      [xmin, xmax, ymin, ymax]         fenêtre visible (unités du repère)
     grid     true | pas | false               quadrillage léger (défaut : 1)
     axes     { re, im, origin, unit } | false axes gradués à flèche
     state    { M: [3, 2], k: 2, t: 60 }       état initial (points, nombres, angles)
     handles  { M: { bounds, free, snap }, P: { angle: 't' } }   poignées à déplacer
     sliders  { k: { min, max, step, label: v => tex, aria, fix } }
     ok       s => bool                        état acceptable ?
     scene    K => …                           objets fixes, tracés une fois
     draw     (K, s) => …                      objets qui suivent l'état
     read     s => [tex, …]  names [..]         lectures en direct sous la figure
     say      s => texte                        phrase d'accompagnement
     guide    [['M lM', 'texte' | s => texte]]  sens d'un objet quand on le touche

   K (dessin, chaque objet porte une clé ; un appel crée l'objet puis le met à jour) :
     seg vec path poly circ arc pt lab at tick right show
   Couleurs : 'noir', 'bleu', 'rouge', 'gris', 'clair' ou une couleur CSS.
   ========================================================================== */

import { monterScene } from './jxg-scenes.js';
const { abs, sqrt, cos, sin, atan2, hypot, round, min, max, PI } = Math;
const D = PI / 180;

/* ---------- outils passés aux figures ---------- */
const add = (a, b) => [a[0] + b[0], a[1] + b[1]];
const sub = (a, b) => [a[0] - b[0], a[1] - b[1]];
const mul = (k, a) => [k * a[0], k * a[1]];
const mid = (a, b) => mul(0.5, add(a, b));
const pol = (r, t) => [r * cos(t * D), r * sin(t * D)];
const cmul = (a, b) => [a[0] * b[0] - a[1] * b[1], a[0] * b[1] + a[1] * b[0]];
const deg = (v) => atan2(v[1], v[0]) / D;
const norm = (t) => { t = ((((t + 180) % 360) + 360) % 360) - 180; return t <= -180 + 1e-9 ? 180 : t; };
const len = (v) => hypot(v[0], v[1]);
const inBox = (p, b) => p[0] >= b[0] - 1e-9 && p[0] <= b[1] + 1e-9 && p[1] >= b[2] - 1e-9 && p[1] <= b[3] + 1e-9;
const isR = (v, n = 2) => abs(v - +v.toFixed(n)) < 1e-9;
/** nombre en LaTeX, virgule française */
const num = (v, n = 2) => { const t = String(+(+v).toFixed(n)); return (t === '-0' ? '0' : t).replace('.', '{,}'); };
/** complexe x + iy en LaTeX */
const cx = (z) => {
  const x = num(z[0]), y = num(abs(z[1])), s = z[1] < 0 ? '-' : '+', iy = (y === '1' ? '' : y) + 'i';
  if (y === '0') return x;
  if (x === '0') return (s === '-' ? '-' : '') + iy;
  return x + s + iy;
};
const par = (z) => { const s = cx(z); return /[+-]/.test(s.slice(1)) || s.startsWith('-') ? `(${s})` : s; };
const eq = (...v) => (v.every((x) => isR(x)) ? '=' : '\\approx ');
const gcd = (a, b) => (b ? gcd(b, a % b) : a);
/** angle en degrés → fraction de π en LaTeX */
const piFrac = (d) => {
  d = round(d); if (!d) return '0';
  const g = gcd(abs(d), 180), p = abs(d) / g, q = 180 / g, s = d < 0 ? '-' : '';
  return s + (q === 1 ? (p === 1 ? '' : p) + '\\pi' : `\\frac{${p === 1 ? '' : p}\\pi}{${q}}`);
};
const NOTABLE = [0, 30, 45, 60, 90, 120, 135, 150, 180, -150, -135, -120, -90, -60, -45, -30];
const COS = { 0: '1', 30: '\\frac{\\sqrt3}{2}', 45: '\\frac{\\sqrt2}{2}', 60: '\\frac12', 90: '0' };
const exCos = (d) => { d = abs(norm(d)); return d <= 90 ? COS[d] : '-' + COS[180 - d]; };
const exSin = (d) => exCos(90 - d);
const nearest = (t, tol) => { const n = NOTABLE.find((a) => abs(norm(t - a)) < tol); return n === undefined ? null : n; };
/** aimant : cale la direction de v sur un multiple de 90° de la direction ref */
const magnet = (v, ref, tol = 3.5) => { const a = norm(deg(v) - ref), q = round(a / 90) * 90; return abs(a - q) < tol ? pol(len(v), ref + q) : v; };
const sx = (v) => (v < 0 ? -1 : 1);
const quad = (x, y) => deg([sx(x), sx(y)]);
const snapTo = (v, g = 0.1) => +(round(v / g) * g).toFixed(4);
/** grille : un entier proche attire, sinon pas de 0,1 */
const gridSnap = (p) => p.map((v) => { const n = round(v); return abs(v - n) < 0.12 ? n : snapTo(v); });

export const H = { abs, sqrt, cos, sin, hypot, round, min, max, PI, D, add, sub, mul, mid, pol, cmul, deg, norm, len, inBox, isR, num, cx, par, eq, piFrac, NOTABLE, exCos, exSin, nearest, magnet, sx, quad, snapTo, gridSnap };

/* ---------- couleurs et traits (fond clair restauré) ---------- */
const COUL_LIGHT = { noir: '#14161C', bleu: '#3B4FD8', rouge: '#C62828', gris: '#6E7485', clair: '#B3B8C8', axe: '#333640', grille: '#E3E5EC', fond: '#EEF1FC', label: '#4A4F60' };
const estSombre = () => false;
const palette = () => COUL_LIGHT;
const coul = (c, d = 'noir') => {
  const P = palette();
  return P[c || d] || c || P[d];
};
const DASH = 2; // JSXGraph : tirets courts

const el = (t, c) => Object.assign(document.createElement(t), { className: c || '' });
const ICON_RAZ = '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M4.5 12a7.5 7.5 0 1 0 2.6-5.7M4.5 4.5V9H9"/></svg>';

/** Monte une figure dans `box` (.fig-box) ; `target` reçoit le tableau JSXGraph. */
export function mountFigure(box, target, mod, { JXG, tex, calme, fait = () => false }) {
  // figure « scène » : planche libre, curseurs et lectures (voir jxg-scenes.js)
  if (mod && typeof mod.make === 'function') return monterScene(box, target, mod, { JXG, tex: tex || (() => null) });
  const F = typeof mod === 'function' ? mod({ ...H, fait }) : mod;
  if (!F || box._fig) return box._fig;
  const putTex = (node, s) => { const h = tex ? tex(s) : null; if (h === null || h === undefined) node.textContent = s; else node.innerHTML = h; };
  const [x0, x1, y0, y1] = F.box || [-1, 5, -1, 5];
  if (!target.id) target.id = 'xpj-' + Math.random().toString(36).slice(2, 9);
  target.classList.add('jxgbox');
  const board = JXG.JSXGraph.initBoard(target.id, {
    boundingbox: [x0, y1, x1, y0], keepaspectratio: true, axis: false, grid: false,
    showNavigation: false, showCopyright: false, showFullscreen: false, showScreenshot: false,
    pan: { enabled: false }, zoom: { enabled: false }, keyboard: { enabled: false },
    resize: { enabled: true, throttle: 80 }, renderer: 'svg',
    defaultAxes: {}, text: { display: 'html' },
  });
  const unit = () => (board.canvasWidth ? board.unitX : 0) || 1;
  const stage = box.querySelector('.stage');

  /* ---------- objets à clé ---------- */
  const objs = new Map();
  const tag = (o, k) => { const n = o.rendNode; if (n) { n.setAttribute('data-xpk', k); } return o; };
  const base = { fixed: true, highlight: false, withLabel: false, name: '', showInfobox: false, layer: 5 };
  function curve(k, xs, ys, st = {}) {
    let o = objs.get(k);
    if (!o) {
      const fill = st.fill ? coul(st.fill, 'fond') : 'none';
      o = board.create('curve', [xs, ys], {
        ...base,
        strokeColor: st.stroke === false ? 'none' : coul(st.color, st.arrow ? 'bleu' : 'noir'),
        strokeWidth: st.w ?? (st.fine ? 0.8 : 1.4),
        dash: st.dash ? DASH : 0,
        fillColor: fill, fillOpacity: st.fill ? (st.opacity ?? 1) : 0,
        lastArrow: st.arrow ? { type: 2, size: st.size ?? 6 } : false,
        layer: st.fill ? 2 : st.layer ?? 4, lineCap: 'round',
      });
      objs.set(k, tag(o, k));
    } else { o.dataX = xs; o.dataY = ys; }
    vis(k, true);
    return o;
  }
  const xy = (pts) => [pts.map((p) => p[0]), pts.map((p) => p[1])];
  const vis = (k, on) => { const o = objs.get(k); if (o && o.visProp.visible !== on) o.setAttribute({ visible: on }); };

  const K = {
    seg: (k, p, q, st) => curve(k, ...xy([p, q]), st),
    path: (k, pts, st) => curve(k, ...xy(pts), st),
    vec: (k, p, q, st = {}) => {
      const L = len(sub(q, p)) * unit();
      const o = curve(k, ...xy([p, q]), { ...st, arrow: true });
      // trop court : la pointe seule n'aurait pas de sens (planche pas encore mesurée : on garde)
      vis(k, !board.canvasWidth || L > 9);
      return o;
    },
    poly: (k, pts, st = {}) => curve(k, ...xy([...pts, pts[0]]), { fill: st.fill || 'fond', stroke: st.color ? undefined : false, ...st }),
    circ: (k, c, r, st) => {
      const n = 120, pts = [...Array(n + 1).keys()].map((i) => add(c, pol(r, (360 * i) / n)));
      return curve(k, ...xy(pts), st);
    },
    arc: (k, c, r, a, b, st = {}) => {
      const n = max(8, round(abs(b - a) / 3)), pts = [...Array(n + 1).keys()].map((i) => add(c, pol(r, a + ((b - a) * i) / n)));
      return curve(k, ...xy(pts), { color: 'rouge', w: 1.1, ...st });
    },
    /** point visible (petit disque) */
    pt: (k, p, st = {}) => {
      let o = objs.get(k);
      if (!o) {
        const c = coul(st.color, 'bleu');
        o = board.create('point', p, { ...base, size: st.size ?? 2.6, strokeWidth: 0, fillColor: c, strokeColor: c, layer: 7, frozen: false });
        objs.set(k, tag(o, k));
      } else o.setPositionDirectly(JXG.COORDS_BY_USER, p);
      vis(k, true);
      return o;
    },
    /** étiquette LaTeX posée dans la direction `dir` (degrés) autour de p ; ne sort jamais du cadre */
    lab: (k, p, s, dir = 90, st = {}) => label(k, p, s, dir, st),
    /** étiquette centrée sur p */
    at: (k, p, s, st = {}) => label(k, p, s, null, st),
    /** petit trait perpendiculaire au milieu de [pq] (longueurs égales) */
    tick: (k, p, q, st = {}) => {
      const w = sub(q, p), L = len(w) || 1, n = mul((st.l ?? 0.1) / L, [-w[1], w[0]]), c = mid(p, q);
      return curve(k, ...xy([add(c, n), sub(c, n)]), { w: 1, ...st });
    },
    /** équerre d'angle droit en c, côtés dans les directions u et v */
    right: (k, c, u, v, s = 0.25, st = {}) => {
      const a = mul(s / (len(u) || 1), u), b = mul(s / (len(v) || 1), v);
      return curve(k, ...xy([add(c, a), add(add(c, a), b), add(c, b)]), { w: 0.9, ...st });
    },
    show: (k, on) => { if (objs.has(k)) vis(k, !!on); else pend.set(k, !!on); },
    board, JXG,
  };
  const pend = new Map();

  function label(k, p, s, dir, st) {
    let o = objs.get(k);
    if (!o) {
      o = board.create('text', [p[0], p[1], ''], {
        ...base, display: 'html', parse: false, useKatex: false, useMathJax: false,
        cssClass: 'xp-et' + (st.petit ? ' petit' : ''), highlightCssClass: 'xp-et', anchorX: 'middle', anchorY: 'middle',
        cssStyle: `color:${coul(st.color, 'noir')}`, layer: 9,
      });
      objs.set(k, tag(o, k));
    }
    if (o._tex !== s) { o._tex = s; const tmp = el('span'); putTex(tmp, s); o.setText(tmp.innerHTML); o.updateText?.(); }
    let ax = 'middle', ay = 'middle', q = p;
    if (dir !== null) {
      const sep = (st.sep ?? 5) / unit(), c = cos(dir * D), n = sin(dir * D);
      ax = c > 0.38 ? 'left' : c < -0.38 ? 'right' : 'middle';
      ay = n > 0.38 ? 'bottom' : n < -0.38 ? 'top' : 'middle';
      q = add(p, mul(sep, [c, n]));
      // près du bord : l'étiquette passe de l'autre côté du point
      const W = (o.rendNode?.offsetWidth || 24) / unit(), Hh = (o.rendNode?.offsetHeight || 18) / unit();
      if (ax === 'left' && q[0] + W > x1) { ax = 'right'; q = [p[0] - sep * abs(c), q[1]]; }
      else if (ax === 'right' && q[0] - W < x0) { ax = 'left'; q = [p[0] + sep * abs(c), q[1]]; }
      if (ay === 'bottom' && q[1] + Hh > y1) { ay = 'top'; q = [q[0], p[1] - sep * abs(n)]; }
      else if (ay === 'top' && q[1] - Hh < y0) { ay = 'bottom'; q = [q[0], p[1] + sep * abs(n)]; }
    }
    if (o.visProp.anchorx !== ax || o.visProp.anchory !== ay) o.setAttribute({ anchorX: ax, anchorY: ay });
    o.setCoords(q[0], q[1]);
    vis(k, true);
    return o;
  }

  /* ---------- quadrillage et axes ---------- */
  const g = F.grid === false ? 0 : typeof F.grid === 'number' ? F.grid : 1;
  if (g) {
    for (let x = Math.ceil(x0 / g) * g; x <= x1 + 1e-9; x += g) curve('_gx' + x, [x, x], [y0, y1], { color: 'grille', w: 0.8, layer: 0 });
    for (let y = Math.ceil(y0 / g) * g; y <= y1 + 1e-9; y += g) curve('_gy' + y, [x0, x1], [y, y], { color: 'grille', w: 0.8, layer: 0 });
  }
  if (F.axes !== false) {
    const A = F.axes || {}, m = 0.25 * (x1 - x0) / 10;
    curve('_ax', [x0, x1 - m], [0, 0], { color: 'axe', w: 0.9, arrow: true, size: 5, layer: 1 });
    curve('_ay', [0, 0], [y0, y1 - m], { color: 'axe', w: 0.9, arrow: true, size: 5, layer: 1 });
    const petit = { petit: true, color: 'label' };
    if (A.re !== '') label('_lre', [x1 - m, 0], A.re ?? '\\mathrm{Re}', -60, { ...petit, sep: 6 });
    if (A.im !== '') label('_lim', [0, y1 - m], A.im ?? '\\mathrm{Im}', -30, { ...petit, sep: 6 });
    if (A.origin !== '') label('lO', [0, 0], A.origin ?? 'O', -135, { ...petit, sep: 3 });
    if (A.unit) {
      curve('_t1', [1, 1], [-0.07, 0.07], { color: 'axe', w: 0.9 }); curve('_ti', [-0.07, 0.07], [1, 1], { color: 'axe', w: 0.9 });
      label('u1', [1, 0], '1', -90, { ...petit, sep: 4 }); label('ui', [0, 1], 'i', 180, { ...petit, sep: 4 });
    }
  }
  F.scene?.(K);

  /* ---------- état, poignées, curseurs ---------- */
  const s0 = JSON.stringify(F.state || {});
  let st = JSON.parse(s0);
  const hs = {};
  const pos = (k) => (F.handles[k].angle ? pol(F.handles[k].r ?? 1, st[F.handles[k].angle]) : st[k]);
  function tryMove(k, p, fine) {
    const h = F.handles[k];
    if (h.angle) {
      let t = deg(sub(p, h.center || [0, 0]));
      if (!fine) { const n = nearest(t, 4); if (n !== null) t = n; }
      st = { ...st, [h.angle]: t === -180 ? 180 : +t.toFixed(3) };
      return paint();
    }
    const b = h.bounds || [x0, x1, y0, y1];
    p = [max(b[0], min(b[1], p[0])), max(b[2], min(b[3], p[1]))];
    p = h.snap === 'none' ? p : typeof h.snap === 'number' ? p.map((v) => snapTo(v, h.snap)) : gridSnap(p);
    if (h.free) p = h.free(p, st);
    const n = { ...st, [k]: p };
    if (!F.ok || F.ok(n)) { st = n; paint(); }
  }
  for (const k of Object.keys(F.handles || {})) {
    const h = F.handles[k];
    const o = board.create('point', pos(k), {
      name: '', withLabel: false, showInfobox: false, size: 9, strokeWidth: 0, fillColor: coul(h.color, 'bleu'), fillOpacity: 0.16,
      highlightFillColor: coul(h.color, 'bleu'), highlightFillOpacity: 0.3, highlightStrokeWidth: 0, layer: 8, cssClass: 'xp-hd', highlightCssClass: 'xp-hd',
    });
    hs[k] = o;
    o.on('drag', () => tryMove(k, [o.X(), o.Y()]));
    o.on('up', () => place());
    const n = o.rendNode;
    if (n) {
      n.setAttribute('tabindex', '0'); n.setAttribute('role', 'slider'); n.setAttribute('focusable', 'true');
      n.setAttribute('aria-label', h.aria || `Point ${k} : déplacer avec la souris, le doigt ou les flèches du clavier`);
      n.addEventListener('keydown', (e) => {
        const a = { ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key]; if (!a) return;
        e.preventDefault(); e.stopPropagation();
        if (h.angle) { const i = NOTABLE.indexOf(nearest(st[h.angle], 8) ?? 0), s = a[0] + a[1]; st = { ...st, [h.angle]: NOTABLE[(i + s + 16) % 16] }; return paint(); }
        const from = pos(k);
        for (let i = 1; i <= 6; i++) { tryMove(k, add(from, mul((e.shiftKey ? 0.5 : 0.1) * i, a))); if (len(sub(pos(k), from)) > 0.01) break; }
      });
    }
  }
  const place = () => { for (const k in hs) { const p = pos(k); if (abs(hs[k].X() - p[0]) > 1e-9 || abs(hs[k].Y() - p[1]) > 1e-9) hs[k].setPositionDirectly(JXG.COORDS_BY_USER, p); } };

  /* pied : lectures en direct, phrase, curseurs */
  const pied = box.querySelector('.pied') || box.appendChild(el('div', 'pied'));
  const names = F.names || [];
  pied.classList.toggle('deux', !!F.say); pied.classList.toggle('large', names.length > 0);
  const live = el('div', 'live'), say = el('p', 'say');
  say.setAttribute('aria-live', 'polite');
  pied.replaceChildren(live, say);
  const sl = {};
  if (F.sliders) {
    const ctl = el('div', 'ctl');
    for (const [k, c] of Object.entries(F.sliders)) {
      const l = el('label'), o = el('span'), r = Object.assign(el('input'), { type: 'range', min: c.min, max: c.max, step: c.step });
      r.value = st[k]; r.setAttribute('aria-label', c.aria || k);
      r.addEventListener('input', () => { const v = c.fix ? c.fix(+r.value) : +r.value; st = { ...st, [k]: v }; paint(); });
      l.append(o, r); ctl.append(l); sl[k] = { r, o, c };
    }
    stage.after(ctl);
  }
  const raz = el('button', 'raz'); raz.type = 'button'; raz.title = 'Revenir au départ'; raz.setAttribute('aria-label', 'Revenir au départ'); raz.tabIndex = -1;
  raz.innerHTML = ICON_RAZ;
  raz.addEventListener('click', () => { st = JSON.parse(s0); for (const k in sl) sl[k].r.value = st[k]; now(); place(); });
  stage.append(raz);

  /* ---------- dessin ---------- */
  let raf = 0, vise = null;
  const paint = () => { if (!raf) raf = requestAnimationFrame(now); };
  function dire(t) {
    if (say.dataset.t === t) return;
    say.dataset.t = t; say.classList.toggle('la', !!t);
    if (!t) return;
    say.replaceChildren();
    for (const p of String(t).split(/(\$[^$]+\$)/g)) {
      if (!p) continue;
      if (p.length > 2 && p[0] === '$' && p.at(-1) === '$') { const m = el('span'); putTex(m, p.slice(1, -1)); say.append(m); } else say.append(p.replace(/ (?=[:;?!])/g, ' '));
    }
  }
  function now() {
    raf = 0;
    board.suspendUpdate();
    F.draw?.(K, st);
    for (const [k, on] of pend) { if (objs.has(k)) { vis(k, on); pend.delete(k); } }
    board.unsuspendUpdate();
    place();
    for (const k in hs) {
      const n = hs[k].rendNode, p = pos(k);
      if (n) { n.setAttribute('aria-valuenow', String(+p[0].toFixed(2))); n.setAttribute('aria-valuetext', cx(p).replace(/\{,\}/g, ',')); }
    }
    for (const k in sl) putTex(sl[k].o, sl[k].c.label ? sl[k].c.label(st[k]) : String(st[k]));
    /* le calcul n'apparaît qu'après le geste : au départ, une seule consigne */
    const bouge = JSON.stringify(st) !== s0;
    if (bouge) box.classList.add('manipulee');
    raz.classList.toggle('la', bouge); raz.tabIndex = bouge ? 0 : -1;
    const lus = bouge && F.read ? F.read(st) : [];
    const gardes = lus.map((s, i) => [s, names[i]]).filter((x) => x[0]);
    live.className = `live lot l${gardes.length}`;
    live.replaceChildren(...gardes.map(([s, n]) => {
      const d = el('div'), x = el('span'); putTex(x, s); d.append(x);
      if (n && gardes.length > 1) d.append(Object.assign(el('small'), { textContent: n }));
      return d;
    }));
    live.hidden = !bouge;
    if (!vise) dire(bouge && F.say ? F.say(st) : '');
  }

  /* ---------- guide : le sens d'un objet quand on le touche ---------- */
  const guide = (F.guide || []).map(([ks, t]) => ({ ks: ks.split(/\s+/), t }));
  const rang = (k) => (/^[A-Z]/.test(k) ? 0 : k[0] === 'l' ? 1 : 2);
  function sous(x, y) {
    let mieux = null, d0 = 9;
    for (const gd of guide) {
      for (const k of gd.ks) {
        const o = objs.get(k); if (!o || !o.visProp.visible) continue;
        const r = rang(k);
        if (r < d0 && o.hasPoint && o.hasPoint(x, y)) { d0 = r; mieux = gd; }
        else if (r === 0 && d0 > 0) { const c = o.coords?.scrCoords; if (c && hypot(c[1] - x, c[2] - y) < 14) { d0 = 0; mieux = gd; } }
      }
    }
    return mieux;
  }
  function viser(gd) {
    if (gd === vise) return;
    if (vise) for (const k of vise.ks) objs.get(k)?.rendNode?.classList.remove('vif');
    vise = gd;
    target.classList.toggle('cible', !!gd);
    if (gd) { for (const k of gd.ks) objs.get(k)?.rendNode?.classList.add('vif'); dire(typeof gd.t === 'function' ? gd.t(st) : gd.t); } else now();
  }
  if (guide.length) {
    let image = 0;
    const viseur = (e) => {
      if (image) return;
      const r = target.getBoundingClientRect(), x = e.clientX - r.left, y = e.clientY - r.top;
      image = requestAnimationFrame(() => { image = 0; viser(sous(x, y)); });
    };
    target.addEventListener('pointermove', (e) => { if (e.pointerType === 'mouse' && !e.buttons) viseur(e); });
    target.addEventListener('pointerleave', (e) => { if (e.pointerType === 'mouse') viser(null); });
    target.addEventListener('pointerdown', () => viser(null));
    for (const k in hs) {
      hs[k].rendNode?.addEventListener('focus', () => { if (hs[k].rendNode.matches(':focus-visible')) viser(guide.find((gd) => gd.ks.includes(k)) || null); });
      hs[k].rendNode?.addEventListener('blur', () => viser(null));
    }
  }

  now();
  let traceTimer = 0;
  if (!calme) { target.classList.add('xp-trace'); traceTimer = setTimeout(() => target.classList.remove('xp-trace'), 420); }
  /* planche montée cachée (section repliée) : on redessine quand elle prend sa taille */
  let ro = null;
  if (typeof ResizeObserver === 'function') {
    let w0 = board.canvasWidth;
    ro = new ResizeObserver(() => { const w = target.clientWidth; if (w && w !== w0) { w0 = w; paint(); } });
    ro.observe(target);
  }
  const destroy = () => {
    if (raf) { cancelAnimationFrame(raf); raf = 0; }
    if (traceTimer) { clearTimeout(traceTimer); traceTimer = 0; }
    ro?.disconnect();
    ro = null;
    try { JXG.JSXGraph.freeBoard(board); } catch { /* ignore */ }
    delete box._fig;
  };
  box._fig = { maj: () => now(), get st() { return st; }, board, destroy };
  return box._fig;
}
