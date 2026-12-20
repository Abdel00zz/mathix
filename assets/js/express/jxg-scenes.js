/* Bibliothèque des figures « scène » (JSXGraph) des fiches express.
   ----------------------------------------------------------------------
   Une figure scène est un module ES placé dans le dossier figures/ de son
   chapitre et déclaré dans le manifeste du chapitre :

     export default {
       sliders: [{ min, max, step, value, aria }],      // un ou deux curseurs
       make: ({ plan, espace, nb, ... }) => (id, c, box, c2) => ({ E, dire, lu }),
     };

   make reçoit cette bibliothèque, puis l'identifiant de la planche, la lecture
   du premier curseur, la boîte de la figure et la lecture du second curseur.
   Elle rend E (la planche : E.b, E.maj), dire (une fonction, ou une par
   curseur : le TeX affiché à côté du curseur) et lu (les lectures en direct,
   [[tex, note]], la note pouvant contenir du $TeX$).

   plan(id, [x0, x1, y0, y1], { sansAxes, nx, ny }) : repère plan.
   espace(id, { az, el, vue, centre }) : scène 3D en projection orthogonale,
   traits vus pleins et cachés en pointillés, rotation au glisser.
   ---------------------------------------------------------------------- */

export function bibliotheque(JXG, tex) {
  const vu = new Map();
  const tx = (s) => { s = String(s); let h = vu.get(s); if (h === undefined) { h = tex(s) ?? s; vu.set(s, h); } return h; };
  const T = (s) => (typeof s === 'function' ? () => tx(s()) : tx(s));
  const TXT = { display: 'html', useKatex: false, useMathJax: false };
  const dark = false;
  const N = '#15171C', B = '#3B4FD8', Rg = '#C62828', AX = '#4A4D57', HALO = '#fff';
  const D = Math.PI / 180, { cos, sin, sqrt, abs, PI, hypot, acos, round, min, max } = Math;
  const add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]], sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]], mul = (k, a) => [k * a[0], k * a[1], k * a[2]], dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  const vec = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], len = a => sqrt(dot(a, a)), uni = a => mul(1 / len(a), a), lin = (...t) => t.reduce((s, [k, a]) => add(s, mul(k, a)), [0, 0, 0]);
  const nb = (v, n = 2) => { const t = (+v).toFixed(n).replace(/\.?0+$/, ''); return (t === '-0' || t === '' ? '0' : t).replace('.', '{,}'); }, eq = v => abs(v - +v.toFixed(2)) < 1e-9 ? '=' : '\\approx ';

  function espace(id, { az, el, vue = 3, centre = [0, 0, 0] }) {
    const b = JXG.JSXGraph.initBoard(id, { boundingbox: [-vue, vue, vue, -vue], keepAspectRatio: true, axis: false, showNavigation: false, showCopyright: false, showInfobox: false, renderer: 'svg', title: '', description: '', pan: { enabled: false }, zoom: { enabled: false }, keyboard: { enabled: false } });
    const cam = { az, el }, E = { b, cam, ecrans: [] }; let r, u, f;
    const viser = () => { const a = cam.az * D, e = cam.el * D; r = [-sin(a), cos(a), 0]; u = [-sin(e) * cos(a), -sin(e) * sin(a), cos(e)]; f = [cos(e) * cos(a), cos(e) * sin(a), sin(e)]; }; viser();
    const pr = P => { const Q = sub(P, centre); return [dot(Q, r), dot(Q, u)]; }; E.pr = pr; E.oeil = () => f;
    /* écrans : un plan (A, e1, e2 demi-côtés), un triangle, une sphère. Rend vrai si X est derrière. */
    const derriere = (X, s) => {
      if (s.test) return s.test(X, f);
      if (s.R) { const w = sub(X, s.c()), p = dot(w, f), q = dot(w, w) - s.R * s.R, d = p * p - q; return d > 1e-6 && -p + sqrt(d) > 2e-2; }
      const [A, p, q] = s.f(), n = vec(p, q), k = dot(f, n); if (abs(k) < 1e-9) return false;
      const t = dot(sub(A, X), n) / k; if (t < 1e-6 * 1e3) return false;
      const Y = sub(add(X, mul(t, f)), A), pp = dot(p, p), qq = dot(q, q), pq = dot(p, q), yp = dot(Y, p), yq = dot(Y, q), g = pp * qq - pq * pq, a = (yp * qq - yq * pq) / g, c = (yq * pp - yp * pq) / g;
      return s.tri ? a > 0 && c > 0 && a + c < 1 : abs(a) < 1 && abs(c) < 1;
    };
    const cache = (X, sauf) => E.ecrans.some(s => (!s.si || s.si()) && !(sauf && sauf.includes(s.nom)) && derriere(X, s));
    /* trait : liste de sommets 3D, vue pleine, cachée en pointillés */
    E.trait = (pts, o = {}) => {
      const { c = N, w = 1.6, sauf, pas = 90, si, layer = 6, net = false } = o; let V = [[], []], H = [[], []];
      const calc = () => {
        V = [[], []]; H = [[], []]; if (si && !si()) return; const P = pts(), m = max(1, round(pas / max(1, P.length - 1)));
        const X = []; P.forEach((p, i) => { if (i) for (let k = 1; k <= m; k++) X.push(lin([1 - k / m, P[i - 1]], [k / m, p])); else X.push(p); });
        let av = null; X.forEach((x, i) => { const q = pr(x), h = !net && cache(i ? lin([.5, X[i - 1]], [.5, x]) : lin([.5, X[0]], [.5, X[1] || X[0]]), sauf); if (h !== av && i) { const z = pr(X[i - 1]), Z = h ? H : V; Z[0].push(NaN, z[0]); Z[1].push(NaN, z[1]); } const Z = h ? H : V; Z[0].push(q[0]); Z[1].push(q[1]); av = h; });
      };
      const mk = (k, e) => { const K = b.create('curve', [[], []], { strokeColor: c, strokeWidth: w, highlight: false, fixed: true, lineCap: 'round', layer, tabindex: null, ...e }); K.updateDataArray = function () { if (!k) calc(); const Z = k ? H : V; this.dataX = Z[0].length ? Z[0] : [NaN]; this.dataY = Z[1].length ? Z[1] : [NaN]; }; return K; };
      mk(0, {}); if (!net) mk(1, { dash: 2, strokeWidth: w * .72, strokeOpacity: .62, lineCap: 'butt' });
    };
    E.seg = (P, Q, o) => E.trait(() => [P(), Q()], o);
    E.face = (pts, o = {}) => { const K = b.create('curve', [[], []], { strokeWidth: 0, strokeOpacity: 0, fillColor: o.c || B, fillOpacity: o.a || .1, highlight: false, fixed: true, layer: o.layer || 2, tabindex: null }); K.updateDataArray = function () { if (o.si && !o.si()) { this.dataX = [NaN]; this.dataY = [NaN]; return; } const P = pts().map(pr); P.push(P[0]); this.dataX = P.map(p => p[0]); this.dataY = P.map(p => p[1]); }; };
    /* flèche : la pointe garde une taille fixe à l'écran */
    E.vect = (P, Q, o = {}) => {
      const t = .052 * vue, bout = () => { const p = pr(P()), q = pr(Q()), l = hypot(q[0] - p[0], q[1] - p[1]); return [p, q, l]; };
      E.trait(() => { const [, , l] = bout(), k = l > 1e-9 ? max(0, 1 - t * 1.1 / l) : 0; return [P(), lin([1 - k, P()], [k, Q()])]; }, { w: 2.3, ...o });
      const K = b.create('curve', [[], []], { strokeWidth: 0, strokeOpacity: 0, fillColor: o.c || N, fillOpacity: 1, highlight: false, fixed: true, layer: 8, tabindex: null });
      K.updateDataArray = function () { const [p, q, l] = bout(); if (l < t * .9 || (o.si && !o.si())) { this.dataX = [NaN]; this.dataY = [NaN]; return; } const x = [(q[0] - p[0]) / l, (q[1] - p[1]) / l], y = [-x[1], x[0]], s = [q, [q[0] - t * 1.5 * x[0] + t * .5 * y[0], q[1] - t * 1.5 * x[1] + t * .5 * y[1]], [q[0] - t * 1.15 * x[0], q[1] - t * 1.15 * x[1]], [q[0] - t * 1.5 * x[0] - t * .5 * y[0], q[1] - t * 1.5 * x[1] - t * .5 * y[1]], q]; this.dataX = s.map(a => a[0]); this.dataY = s.map(a => a[1]); };
    };
    E.pt = (P, o = {}) => b.create('point', [() => pr(P())[0], () => pr(P())[1]], { size: 2.8, strokeWidth: 0, fillColor: o.c || N, strokeColor: o.c || N, withLabel: false, fixed: true, highlight: false, layer: 9, tabindex: null, visible: o.si || true });
    /* étiquette : poussée à l'écart d'un point de référence (le cœur de la figure) */
    E.nom = (P, s, o = {}) => {
      const px = innerWidth < 700 ? 15.5 : 18, dist = (o.e || 17) * 2 * vue / 480, ou = () => { const p = pr(P()), q = pr(o.de ? o.de() : centre); let x = p[0] - q[0], y = p[1] - q[1], l = hypot(x, y); if (l < .05) { x = 0; y = 1; l = 1; } const k = o.sens ? pr(add(P(), o.sens())) : null; if (k) { x = k[0] - p[0]; y = k[1] - p[1]; l = hypot(x, y) || 1; } return [p[0] + x / l * dist, p[1] + y / l * dist]; };
      b.create('text', [() => ou()[0], () => ou()[1], T(s)], { ...TXT, fontSize: px, strokeColor: o.c || N, anchorX: 'middle', anchorY: 'middle', fixed: true, highlight: false, parse: false, layer: 9, tabindex: null, visible: o.si || true });
    };
    E.droit = (S, p, q, o = {}) => E.trait(() => { const s = (o.t || .075) * vue, a = mul(s, uni(p())), c = mul(s, uni(q())); return [add(S(), a), add(add(S(), a), c), add(S(), c)]; }, { w: 1.2, pas: 8, ...o });
    E.plan = (A, p, q, o = {}) => { const s = { f: () => [A(), p(), q()], nom: o.nom, si: o.si }; E.ecrans.push(s); const coins = () => [[-1, -1], [1, -1], [1, 1], [-1, 1]].map(([i, j]) => lin([1, A()], [i, p()], [j, q()])); E.face(coins, { a: o.a || .085, c: o.c, si: o.si }); E.trait(() => [...coins(), coins()[0]], { c: o.c || B, w: 1.1, pas: 160, layer: 4, sauf: [o.nom], si: o.si }); };
    E.cercle = (C, p, q, o) => E.trait(() => Array.from({ length: 97 }, (_, i) => lin([1, C()], [cos(i * PI / 48), p()], [sin(i * PI / 48), q()])), { pas: 96, ...o });
    E.sphere = (C, R, o = {}) => {
      E.ecrans.push({ c: C, R, nom: 'S' }); const tour = () => Array.from({ length: 97 }, (_, i) => lin([1, C()], [R * cos(i * PI / 48), r], [R * sin(i * PI / 48), u]));
      E.face(() => tour().slice(0, 96), { a: .07, c: '#5B6BC9', layer: 3 }); E.trait(tour, { w: 1.5, pas: 96, sauf: ['S'], layer: 5 }); if (o.equateur) E.cercle(C, () => [R, 0, 0], () => [0, R, 0], { w: .9, c: '#8D92A6', layer: 4 });
    };
    E.arc = (S, p, q, ray, o) => E.trait(() => { const a = uni(p()), c = q(), w = sub(c, mul(dot(c, a), a)), t = acos(max(-1, min(1, dot(a, uni(c))))); const e = len(w) > 1e-9 ? uni(w) : uni(vec([0, 0, 1], a)); return Array.from({ length: 25 }, (_, i) => lin([1, S()], [ray * cos(t * i / 24), a], [ray * sin(t * i / 24), e])); }, { c: Rg, w: 1.5, pas: 24, net: true, ...o });
    E.maj = () => { viser(); b.fullUpdate(); };
    /* tourner : glisser sur la figure ; au doigt, le geste vertical fait toujours défiler la page */
    const z = b.containerObj; z.style.touchAction = 'pan-y'; z.style.cursor = 'grab'; z.tabIndex = 0; let g = null, im = 0; const c0 = { ...cam };
    z.addEventListener('pointerdown', e => { g = [e.clientX, e.clientY, cam.az, cam.el]; z.setPointerCapture(e.pointerId); z.style.cursor = 'grabbing'; });
    z.addEventListener('pointermove', e => { if (!g) return; cam.az = g[2] - (e.clientX - g[0]) * .45; if (e.pointerType === 'mouse') cam.el = max(6, min(72, g[3] + (e.clientY - g[1]) * .3)); if (!im) im = requestAnimationFrame(() => { im = 0; E.maj(); }); });
    const fin = () => { g = null; z.style.cursor = 'grab'; }; z.addEventListener('pointerup', fin); z.addEventListener('pointercancel', fin); z.addEventListener('dblclick', () => { Object.assign(cam, c0); E.maj(); });
    z.addEventListener('keydown', e => { const k = { ArrowLeft: [-6, 0], ArrowRight: [6, 0], ArrowUp: [0, 4], ArrowDown: [0, -4] }[e.key]; if (!k) return; e.preventDefault(); e.stopPropagation(); cam.az += k[0]; cam.el = max(6, min(72, cam.el + k[1])); E.maj(); });
    return E;
  }
  const O = () => [0, 0, 0], pi = t => { t = round(t); const g = (a, b) => b ? g(b, a % b) : a, k = g(abs(t), 180) || 180, a = abs(t) / k, q = 180 / k, s = t < 0 ? '-' : ''; return t === 0 ? '0' : s + (q === 1 ? (a === 1 ? '' : a) + '\\pi' : `\\frac{${a === 1 ? '' : a}\\pi}{${q}}`); };

  /* ------------------------------------------------------------------
     CALCUL INTÉGRAL : quatre figures planes et un solide de révolution.
     Les fonctions ont une primitive exacte : chaque nombre affiché est vrai.
     ------------------------------------------------------------------ */
  const petit = () => innerWidth < 700;
  function plan(id, [x0, x1, y0, y1], { sansAxes, nx = 'x', ny = 'y' } = {}) {
    const b = JXG.JSXGraph.initBoard(id, { boundingbox: [x0, y1, x1, y0], keepAspectRatio: false, axis: false, showNavigation: false, showCopyright: false, showInfobox: false, renderer: 'svg', title: '', description: '', pan: { enabled: false }, zoom: { enabled: false }, keyboard: { enabled: false } });
    const dx = (x1 - x0) / 100, dy = (y1 - y0) / 100, v = t => typeof t === 'function' ? t() : t, fixe = { highlight: false, fixed: true, tabindex: null, withLabel: false };
    const trace = (calc, o) => { const K = b.create('curve', [[], []], { ...fixe, lineCap: 'round', ...o }); K.updateDataArray = function () { const P = o.si && !o.si() ? [] : calc(); this.dataX = P.length ? P.map(p => p[0]) : [NaN]; this.dataY = P.length ? P.map(p => p[1]) : [NaN]; }; return K; };
    const pts = (f, p, q, n = 120) => Array.from({ length: n + 1 }, (_, i) => { const x = p + (q - p) * i / n; return [x, f(x)]; });
    const E = { b, dx, dy };
    E.seg = (p, q, o = {}) => trace(() => [p.map(v), q.map(v)], { strokeColor: o.c || N, strokeWidth: o.w || 1.1, dash: o.d ? 2 : 0, layer: 5, ...o });
    E.courbe = (f, p, q, o = {}) => trace(() => pts(f, v(p), v(q)), { strokeColor: o.c || N, strokeWidth: o.w || 2.2, layer: 6, ...o });
    /* surface comprise entre f et g, de p à q */
    E.surface = (f, g, p, q, o = {}) => trace(() => { const A = v(p), Z = v(q); return Z - A < 1e-9 ? [] : [...pts(f, A, Z), ...pts(g, A, Z).reverse()]; }, { strokeWidth: 0, strokeOpacity: 0, fillColor: o.c || B, fillOpacity: o.a || .14, layer: 2, ...o });
    E.fleche = (p, q, o = {}) => { const t = 2.5; E.seg(p, q, o); trace(() => { const P = p.map(v), Q = q.map(v), X = (Q[0] - P[0]) / dx, Y = (Q[1] - P[1]) / dy, l = hypot(X, Y) || 1, a = X / l, c = Y / l, m = (k, s) => [Q[0] - (k * t * a + s * t * .42 * c) * dx, Q[1] - (k * t * c - s * t * .42 * a) * dy]; return [Q, m(1.2, 1), m(.9, 0), m(1.2, -1), Q]; }, { strokeWidth: 0, strokeOpacity: 0, fillColor: o.c || N, fillOpacity: 1, layer: 7, si: o.si }); };
    E.pt = (x, y, o = {}) => b.create('point', [x, y], { size: 3, strokeWidth: 0, fillColor: o.c || N, strokeColor: o.c || N, ...fixe, layer: 8, visible: o.si || true });
    E.nom = (x, y, s, o = {}) => b.create('text', [x, y, T(s)], { ...TXT, fontSize: petit() ? 15.5 : 18, strokeColor: o.c || N, anchorX: o.h || 'middle', anchorY: o.v || 'middle', fixed: true, highlight: false, parse: false, layer: 9, tabindex: null, visible: o.si || true, cssStyle: `text-shadow:0 0 3px ${HALO},0 0 3px ${HALO},0 0 4px ${HALO}` });
    if (!sansAxes) {
    E.fleche([x0 + 2 * dx, 0], [x1 - 2 * dx, 0], { c: AX }); E.fleche([0, y0 + 2 * dy], [0, y1 - 2 * dy], { c: AX });
    E.nom(x1 - 2 * dx, -2 * dy, nx, { h: 'right', v: 'top' }); E.nom(2.2 * dx, y1 - 2 * dy, ny, { h: 'left', v: 'top' }); E.nom(-1.6 * dx, -2 * dy, 'O', { h: 'right', v: 'top' });
    }
    E.borne = (x, s, o = {}) => E.nom(x, o.haut || -2.2 * dy, s, { v: 'top', ...o });
    E.maj = () => b.fullUpdate();
    /* glisser sur la figure revient à déplacer le curseur */
    E.suivre = (cur, axe) => {
      const z = b.containerObj; let g = false; z.style.touchAction = 'pan-y'; z.style.cursor = axe === 'x' ? 'ew-resize' : 'ns-resize';
      const va = e => { if (axe === 'y' && e.pointerType !== 'mouse') return; const r = z.getBoundingClientRect(), t = axe === 'x' ? x0 + (e.clientX - r.left) / r.width * (x1 - x0) : y1 - (e.clientY - r.top) / r.height * (y1 - y0), a = cur.value; cur.value = t; if (cur.value !== a) cur.dispatchEvent(new Event('input', { bubbles: true })); };
      z.addEventListener('pointerdown', e => { g = [e.clientX]; z.setPointerCapture(e.pointerId); if (e.pointerType === 'mouse') va(e); }); z.addEventListener('pointermove', e => { if (g && (e.pointerType === 'mouse' || g[1] || (g[1] = abs(e.clientX - g[0]) > 8))) va(e); }); for (const k of ['pointerup', 'pointercancel']) z.addEventListener(k, () => { g = false; });
    };
    return E;
  }
  const val = v => eq(v) + nb(v), GR = dark ? '#9AA4BE' : '#7A7E8C', CL = dark ? '#3B4562' : '#C3C8D6';
  const cadre = id => plan(id, [0, 10, 0, 10], { sansAxes: 1 });
  /* polygone rempli (les sous-chemins séparés par NaN font un trou) */
  const aire = (E, calc, o = {}) => { const K = E.b.create('curve', [[], []], { strokeWidth: o.w || 0, strokeOpacity: o.w ? 1 : 0, strokeColor: o.b || o.c || N, fillColor: o.c || B, fillOpacity: o.a ?? .16, highlight: false, fixed: true, layer: o.layer || 2, tabindex: null }); K.updateDataArray = function () { const L = !o.si || o.si() ? calc() : []; this.dataX = L.length ? L.map(p => p ? p[0] : NaN) : [NaN]; this.dataY = L.length ? L.map(p => p ? p[1] : NaN) : [NaN]; }; return K; };
  const rect = (x0, y0, x1, y1) => [[x0, y0], [x1, y0], [x1, y1], [x0, y1], [x0, y0]];
  const arcs = (x, y, r, a = 0, z = 2 * PI, n = 90) => Array.from({ length: n + 1 }, (_, i) => [x + r * cos(a + (z - a) * i / n), y + r * sin(a + (z - a) * i / n)]);
  const boule = (E, x, y, o = {}) => E.b.create('point', [x, y], { size: o.r || (petit() ? 4 : 5.5), strokeWidth: o.plein === false ? 1.6 : 0, fillColor: o.plein === false ? HALO : o.c || B, fillOpacity: 1, strokeColor: o.c || B, withLabel: false, fixed: true, highlight: false, layer: 8, tabindex: null, visible: o.si || true });
  /* même objet en deux états : actif (bleu) ou au repos */
  const branche = (E, p, q, on) => { E.seg(p, q, { w: 1.2, c: CL, si: () => !on() }); E.seg(p, q, { w: 2.8, c: B, si: on, layer: 6 }); };
  const nom2 = (E, x, y, s, on, o = {}) => { E.nom(x, y, s, { ...o, c: B, si: on }); E.nom(x, y, s, { ...o, c: o.c || N, si: () => !on() }); };
  const rond = (E, x, y, o = {}) => E.b.create('point', [x, y], { size: 3.4, strokeWidth: 1.8, fillColor: HALO, fillOpacity: 1, strokeColor: o.c || N, withLabel: false, fixed: true, highlight: false, layer: 9, tabindex: null, visible: o.si || true });
  const droite = (E, X, Y, m, g, d, o) => { const n = t => typeof t === 'function' ? t() : t; E.seg([() => X() - n(g), () => Y() - m() * n(g)], [() => X() + n(d), () => Y() + m() * n(d)], o); };

  /* lecture fine : cinq décimales (dichotomie) */
  const eq4 = v => abs(v - +v.toFixed(5)) < 1e-9 ? '' : '\\approx ', val2 = v => eq4(v) + nb(v, 5);
  return { val2, N, B, Rg, D, cos, sin, sqrt, abs, PI, hypot, acos, round, min, max, add, sub, mul, dot, vec, len, uni, lin, nb, eq, espace, O, pi, petit, plan, val, GR, CL, cadre, aire, rect, arcs, boule, branche, nom2, rond, droite };
}

/* ---------- montage d'une figure scène dans une boîte express ---------- */
const el = (t, c) => Object.assign(document.createElement(t), { className: c || '' });
const ICON_RAZ = '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M4.5 12a7.5 7.5 0 1 0 2.6-5.7M4.5 4.5V9H9"/></svg>';

export function monterScene(box, target, mod, { JXG, tex }) {
  if (box._fig) return box._fig;
  const putTex = (node, s) => { const h = tex(s); if (h === null || h === undefined) node.textContent = s; else node.innerHTML = h; };
  const texte = (node, s) => node.replaceChildren(...String(s).split('$').map((t, i) => { if (!(i % 2)) return document.createTextNode(t.replace(/ (?=[:;?!])/g, ' ')); const m = el('span'); putTex(m, t); return m; }));
  if (!target.id) target.id = 'xps-' + Math.random().toString(36).slice(2, 9);
  target.classList.add('jxgbox');
  const stage = box.querySelector('.stage');

  /* curseurs : ils existent avant la figure, qui peut s'y brancher (E.suivre) */
  const defs = (mod.sliders || []).slice(0, 2);
  const curs = defs.map((c) => {
    const ctl = el('div', 'ctl'), l = el('label'), o = el('span');
    const r = Object.assign(el('input'), { type: 'range', min: c.min, max: c.max, step: c.step });
    r.value = c.value; r.setAttribute('aria-label', c.aria || 'Curseur');
    l.append(o, r); ctl.append(l); return { ctl, r, o, c };
  });
  let apres = stage;
  for (const k of curs) { apres.after(k.ctl); apres = k.ctl; }
  const pied = box.querySelector('.pied') || box.appendChild(el('div', 'pied'));
  const live = el('div', 'live lot'); live.hidden = true; live.setAttribute('aria-live', 'polite');
  pied.replaceChildren(live);

  const get = (i) => (curs[i] ? () => +curs[i].r.value : undefined);
  const S = bibliotheque(JXG, tex);
  const F = mod.make(S)(target.id, get(0), box, get(1));
  const b = F.E.b;
  const dires = typeof F.dire === 'function' ? [F.dire] : F.dire || [];
  const dire = () => dires.forEach((g, i) => curs[i] && putTex(curs[i].o, g()));
  const lire = () => {
    const L = F.lu ? F.lu() : [];
    live.className = 'live lot l' + L.length; live.hidden = !L.length;
    live.replaceChildren(...L.map(([s, n]) => { const d = el('div'), x = el('span'), p = el('small'); putTex(x, s); texte(p, n || ''); d.append(x, p); return d; }));
  };

  const raz = el('button', 'raz'); raz.type = 'button'; raz.title = 'Revenir au départ'; raz.setAttribute('aria-label', 'Revenir au départ'); raz.tabIndex = -1;
  raz.innerHTML = ICON_RAZ; stage.append(raz);
  const bouge = () => curs.some((k) => +k.r.value !== +k.c.value);
  let raf = 0;
  const maj = (lu) => { raf = 0; dire(); F.E.maj(); const m = bouge(); if (lu) lire(); if (m) box.classList.add('manipulee'); raz.classList.toggle('la', m); raz.tabIndex = m ? 0 : -1; };
  for (const k of curs) k.r.addEventListener('input', () => { if (!raf) raf = requestAnimationFrame(() => maj(true)); });
  raz.addEventListener('click', () => { for (const k of curs) k.r.value = k.c.value; live.hidden = true; box.classList.remove('manipulee'); maj(false); });

  maj(!!box.closest('.app'));
  document.fonts?.ready.then(() => { if (box._fig) F.E.maj(); });
  /* la planche suit la taille de son cadre (section repliée puis ouverte, panneau Studio) */
  let ro = null;
  if (typeof ResizeObserver === 'function') {
    let w0 = 0, h0 = 0;
    ro = new ResizeObserver(() => {
      const w = target.clientWidth, h = target.clientHeight;
      if (w && h && (w !== w0 || h !== h0)) { w0 = w; h0 = h; b.resizeContainer(w, h, true, true); F.E.maj(); }
    });
    ro.observe(target);
  }
  const destroy = () => {
    if (raf) { cancelAnimationFrame(raf); raf = 0; }
    ro?.disconnect();
    ro = null;
    try { JXG.JSXGraph.freeBoard(b); } catch { /* ignore */ }
    delete box._fig;
  };
  box._fig = { maj: () => F.E.maj(), board: b, destroy };
  return box._fig;
}
