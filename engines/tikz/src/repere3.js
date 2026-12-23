/* Repères de pgfplots au-delà du plan : surfaces, courbes de l'espace, lignes de niveau,
   champs de vecteurs, repère polaire. */
import { compile, ErreurTikz, DEG } from './expression.js';
import { options, coupe, nu, liste } from './lecture.js';
import { ap, comp } from './geometrie.js';
import { Chemin } from './chemin.js';
import { pasRond } from './repere.js';

const f2 = x => Math.round(x * 100) / 100, PT = 0.0351460;
const rgb = c => (/(\d+),\s*(\d+),\s*(\d+)/.exec(c) || [0, 0, 0, 0]).slice(1, 4).map(Number), css = q => `rgb(${q.map(Math.round).join(',')})`;
/** Dégradés : celui du site va du bleu pâle au bleu ; les autres portent leur nom de pgfplots. */
const CARTES = { viridis: ['68,1,84', '59,82,139', '33,145,140', '94,201,98', '253,231,37'], hot: ['0,0,255', '255,255,0', '255,128,0', '255,0,0'], hot2: ['0,0,0', '230,0,0', '255,210,0', '255,255,255'], cool: ['255,255,255', '0,128,255', '255,0,255'], blackwhite: ['0,0,0', '255,255,255'], greenyellow: ['0,128,0', '255,255,0'], redyellow: ['255,0,0', '255,255,0'], jet: ['0,0,128', '0,0,255', '0,255,255', '255,255,0', '255,0,0', '128,0,0'] };
export function carte(it, O, n) {
  const cle = Object.keys(CARTES).find(k => `colormap/${k}` in O || n[`colormap/${k}`]) || (n['colormap name'] ?? O['colormap name']), base = it.pal.couleur('blue') || 'rgb(20,20,200)';
  const C = CARTES[cle] ? CARTES[cle].map(x => x.split(',').map(Number)) : [rgb(it.pal.couleur('blue!12')), rgb(it.pal.couleur('blue!45')), rgb(it.pal.couleur('blue!80') || base)];
  return t => { const x = Math.max(0, Math.min(1, t || 0)) * (C.length - 1), i = Math.min(C.length - 2, Math.floor(x)), u = x - i; return C[i].map((a, j) => a + (C[i + 1][j] - a) * u); };
}

/** Points d'un \addplot3 : une grille nu × nv, ou une courbe (nv = 1). */
export function donnees3(it, c, env, ax, f) {
  const n = f.n, g = c.g, O = ax.O, w = env.enfant(), val = (e, d) => (e === undefined || e === true ? d : e);
  if (g.t === 'points') { const P = g.l.map(q => q.map(z => compile(z)(env))).map(q => (q.every(isFinite) ? [q[0], q[1], q[2] ?? 0] : null)); let m = 1; while (m < P.length && P[m] && P[0] && P[m][1] === P[0][1]) m++; const nv = P.length / m; return { P, nu: nv > 1 && Number.isInteger(nv) && m > 1 && (n.surf || n.mesh || contourDe(n)) ? m : P.length, nv: nv > 1 && Number.isInteger(nv) && m > 1 && (n.surf || n.mesh || contourDe(n)) ? nv : 1 }; }
  if (g.t !== 'expr' && g.t !== 'param') throw new ErreurTikz('\\addplot3 : courbe non reconnue.');
  const vx = n.vari || 'x', vy = String(val(n['variable y'], 'y')).trim().replace('\\', ''), dx = n.dom || val(O.domain, '-5:5'), dy = val(n['y domain'], val(n['domain y'], val(O['y domain'], val(O['domain y'], dx)))), N = Math.max(2, Math.min(120, Math.round(n.ech_ || 25)));
  const X = g.t === 'param' ? compile(g.x) : null, Y = g.t === 'param' ? compile(g.y) : null, Z = compile(g.t === 'param' ? g.z ?? '0' : g.y), t3 = g.t === 'param' ? [g.x, g.y, g.z || ''].join(' ') : 'y', sy = n['samples y'] === undefined ? null : Math.round(it.num(n['samples y'], env)), courbe = sy !== null ? sy <= 1 : !new RegExp(`(^|[^A-Za-z])\\\\?${vy}(?![A-Za-z(])`).test(t3);
  const T = (d, m) => { const [a, b] = coupe(d, ':').map(z => compile(nu(z))(env)); return Array.from({ length: m }, (_, i) => a + ((b - a) * i) / (m - 1)); }, U = T(dx, courbe ? Math.max(N, n.ech_ || 100) : N), V = courbe ? [0] : T(dy, Math.max(2, Math.min(120, sy || N))), P = [], RZ = ['restrict z to domain'].map(k => n[k] ?? O[k]).filter(z => z && z !== true).map(z => coupe(z, ':').map(q => compile(nu(q))(env)))[0];
  it.compte(U.length * V.length);
  for (const v of V) for (const u of U) { w.v[vx] = u; w.v[vy] = v; const p = [X ? X(w) : u, Y ? Y(w) : v, Z(w)]; P.push(isFinite(p[0] + p[1] + p[2]) && !(RZ && (p[2] < RZ[0] || p[2] > RZ[1])) ? p : null); }
  return { P, nu: U.length, nv: V.length };
}
const contourDe = n => ['contour gnuplot', 'contour filled', 'contour lua', 'contour'].find(k => n[k] !== undefined);

/** Dessine une courbe ou une surface ; T(p) projette (x, y, z), prof(p) donne la profondeur. */
export function dessine3(it, l, c, f, env, ax, T, prof) {
  const n = f.n, { P, nu: m, nv } = l, z0 = ax.z0, dz = ax.z1 - ax.z0 || 1, C = carte(it, ax.O, n), S = 0.35 * it.px;
  if (n.quiver) { champ(it, l, f, env, T); return; }
  const k = contourDe(n);
  if (nv > 1 && k) { niveaux(it, l, f, env, ax, T, C, n[k], k); return; }
  if (nv > 1 && !n['only marks'] && !n.scatter) {
    const Q = [], q = (i, j) => P[j * m + i], plein = n.surf !== undefined || n.patch !== undefined, lisse = /interp|flat/.test(String(n.shader)) && !/faceted/.test(String(n.shader)), uni = !plein && n.mesh === undefined;
    for (let j = 0; j < nv - 1; j++) for (let i = 0; i < m - 1; i++) { const a = [q(i, j), q(i + 1, j), q(i + 1, j + 1), q(i, j + 1)]; if (a.every(Boolean)) Q.push([a, a.reduce((s, p) => s + prof(p), 0)]); }
    Q.sort((a, b) => a[1] - b[1]); it.compte(Q.length);
    for (const [a] of Q) {
      const z = a.reduce((s, p) => s + p[2], 0) / 4, col = C((z - z0) / dz), R = a.map(T), sub = [{ p0: R[0], g: [R[1], R[2], R[3], R[0]].map(p => ({ p })), ferme: 1 }]; it.etendChemin(sub, 0);
      const bord = plein ? (lisse ? css(col) : css(col.map(x => x * 0.78))) : uni ? f.s.trait : css(col.map(x => x * 0.9));
      it.ajoute('path', { d: it.d(sub, {}), fill: plein ? (f.s.fond && n.surf === undefined ? f.s.fond : css(col)) : 'none', 'fill-opacity': f.s.of ?? (f.s.op < 1 ? f.s.op : null), stroke: bord, 'stroke-width': f2(lisse ? 0.6 : S * (plein ? 0.8 : 1.5)), 'stroke-linejoin': 'round', 'stroke-opacity': f.s.op < 1 ? f.s.op : null });
    }
    return;
  }
  const V = P.map(p => p && T(p)), ok = V.filter(Boolean), H = new Chemin(it, f, env, 'path'); if (n.scatter !== undefined) { n['only marks'] = true; n.marque = n.marque || '*'; }
  H.courbePoints(V, n, false); if (n.marque && n.marque !== 'none') H.marquage = [ok, n, f];
  H.termine();
}
/** Lignes de niveau par carrés marchants, une couleur par niveau. */
function niveaux(it, { P, nu: m, nv }, f, env, ax, T, C, o, genre) {
  const O = Object.fromEntries(options(o === true ? '' : o)), N = O.number ? Math.round(it.num(O.number, env)) : 9, dz = ax.z1 - ax.z0 || 1, L = O.levels ? it.deplie(liste(it.subst(O.levels, env)).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env))) : Array.from({ length: N }, (_, i) => ax.z0 + ((i + 0.5) * dz) / N), q = (i, j) => P[j * m + i], plat = ax.plat, V = (p, z) => T([p[0], p[1], z]);
  it.compte(m * nv);
  if (genre === 'contour filled') for (let j = 0; j < nv - 1; j++) for (let i = 0; i < m - 1; i++) { const a = [q(i, j), q(i + 1, j), q(i + 1, j + 1), q(i, j + 1)]; if (!a.every(Boolean)) continue; const z = a.reduce((s, p) => s + p[2], 0) / 4, col = css(C((L.filter(x => x < z).length) / L.length)), s = [{ p0: V(a[0], plat ? 0 : ax.z0), g: [1, 2, 3, 0].map(k => ({ p: V(a[k], plat ? 0 : ax.z0) })), ferme: 1 }]; it.ajoute('path', { d: it.d(s, {}), fill: col, stroke: col, 'stroke-width': 0.6 }); }
  for (const z of L) {
    const S = [];
    for (let j = 0; j < nv - 1; j++) for (let i = 0; i < m - 1; i++) {
      const a = [q(i, j), q(i + 1, j), q(i + 1, j + 1), q(i, j + 1)]; if (!a.every(Boolean)) continue; const X = [];
      for (let k = 0; k < 4; k++) { const p = a[k], r = a[(k + 1) % 4]; if ((p[2] < z) !== (r[2] < z)) { const t = (z - p[2]) / (r[2] - p[2]); X.push([p[0] + (r[0] - p[0]) * t, p[1] + (r[1] - p[1]) * t]); } }
      for (let k = 0; k + 1 < X.length; k += 2) S.push([X[k], X[k + 1]]);
    }
    const s = joint(S).map(l => ({ p0: V(l[0], z), g: l.slice(1).map(p => ({ p: V(p, z) })) })); if (!s.length) continue;
    it.trace(s, { ...f, n: {}, s: { ...f.s, trait: O['draw color'] ? it.couleur(O['draw color'], env) : genre === 'contour filled' ? it.pal.couleur('white') : css(C(0.25 + 0.75 * (z - ax.z0) / dz)), fond: null, join: 'round' } }, 'draw');
    if (genre !== 'contour filled' && O.labels !== 'false' && s[0].g.length > 6) { const g = s.reduce((a, b) => (b.g.length > a.g.length ? b : a)).g, p = g[Math.floor(g.length * 0.3)].p; it.noeud({ tx: `$${it.nombre(z, 2)}$`, p, f: it.etatNoeud({ ...f, n: {} }, 'fill=white,inner sep=1pt,font=\\scriptsize', env) }, env); }
  }
}
/* Les petits segments se suivent : on les recolle en longues lignes. */
function joint(S) {
  const cle = p => `${Math.round(p[0] * 1e6)},${Math.round(p[1] * 1e6)}`, M = new Map(), R = [], pris = new Set(); S.forEach((s, i) => s.forEach(p => { const k = cle(p); if (!M.has(k)) M.set(k, []); M.get(k).push(i); }));
  for (let i = 0; i < S.length; i++) { if (pris.has(i)) continue; pris.add(i); const l = [...S[i]]; for (const bout of [1, 0]) for (;;) { const p = bout ? l.at(-1) : l[0], j = (M.get(cle(p)) || []).find(x => !pris.has(x)); if (j === undefined) break; pris.add(j); const o = cle(S[j][0]) === cle(p) ? S[j][1] : S[j][0]; if (bout) l.push(o); else l.unshift(o); } R.push(l); }
  return R;
}
/** quiver={u=…, v=…, scale arrows=…} : une flèche par point. */
export function champ(it, { P }, f, env, T) {
  const O = Object.fromEntries(options(f.n.quiver === true ? '' : f.n.quiver)), U = compile(O.u ?? '0'), V = compile(O.v ?? '0'), W = compile(O.w ?? '0'), e = O['scale arrows'] ? it.num(O['scale arrows'], env) : 1, w = env.enfant();
  it.compte(P.length);
  for (const p of P) { if (!p) continue; w.v.x = p[0]; w.v.y = p[1]; w.v.z = p[2] || 0; const d = [U(w) * e, V(w) * e, W(w) * e]; if (!isFinite(d[0] + d[1] + d[2]) || Math.hypot(...d) < 1e-9) continue; it.trace([{ p0: T(p), g: [{ p: T([p[0] + d[0], p[1] + d[1], (p[2] || 0) + d[2]]) }] }], { ...f, n: {}, s: { ...f.s, trait: f.s.trait || f.s.col, fond: null, fl: f.s.fl || [null, { t: 'S', e: 0.8 }] } }, 'draw'); }
}

/** Repère de l'espace : trois faces du fond, graduations sur les arêtes, puis les courbes. */
export function repere3(it, c, e, env, ax, outils) {
  const { O } = ax, { v, bornes, base, W, H, reste } = outils;
  const [vue, ele] = (() => { const s = O.view; if (!s || s === true) return [25, 30]; const m = /^\{?\s*([^{}]+?)\s*\}?\s*(?:\{\s*([^{}]+?)\s*\}|,\s*(.+))$/.exec(s.replace(/^\{([^{}]*)\}\{([^{}]*)\}$/, '$1}{$2')) || []; return m[1] === undefined ? [25, 30] : [compile(m[1])(env), compile(m[2] ?? m[3])(env)]; })();
  const a = vue * DEG, h = ele * DEG, R = [Math.cos(a), Math.sin(a), 0], U = [Math.sin(a) * Math.sin(h), -Math.cos(a) * Math.sin(h), Math.cos(h)].map((x, i) => (i < 2 ? -x : x)), D = [Math.sin(a) * Math.cos(h), -Math.cos(a) * Math.cos(h), Math.sin(h)];
  const [x0, x1, y0, y1, z0, z1] = bornes, E = [x1 - x0, y1 - y0, z1 - z0], egal = 'axis equal' in O || 'axis equal image' in O || O['unit vector ratio'] === '1 1 1', mx = Math.max(...E), B = (egal ? E.map(x => x / mx) : (O['plot box ratio'] ? coupe(O['plot box ratio'], ' ').filter(Boolean).map(Number) : [1, 1, 1])).slice();
  const larg = [0, 1, 2].reduce((s, i) => s + Math.abs(R[i]) * B[i], 0), haut = [0, 1, 2].reduce((s, i) => s + Math.abs(U[i]) * B[i], 0), k = Math.min(W / larg, H / haut), u = B.map((b, i) => (k * b) / E[i]), pr = (q, i) => [R[i] * q, U[i] * q];
  const g = { ...base, x: pr(u[0], 0), y: pr(u[1], 1), z: pr(u[2], 2) }, brut = p => [p[0] * g.x[0] + p[1] * g.y[0] + p[2] * g.z[0], p[0] * g.x[1] + p[1] * g.y[1] + p[2] * g.z[1]], coins = [x0, x1].flatMap(x => [y0, y1].flatMap(y => [z0, z1].map(z => brut([x, y, z])))), o = [Math.min(...coins.map(p => p[0])), Math.min(...coins.map(p => p[1]))];
  g.m = comp(base.m, [1, 0, 0, 1, -o[0], -o[1]]); g.ax = ax; Object.assign(ax, { x0, x1, y0, y1, z0, z1, f: g, base, W: k * larg, H: k * haut, phase: 2, sx: 1, sy: 1, nl: null });
  const T = p => ap(g.m, brut(p)), prof = p => D[0] * p[0] * u[0] + D[1] * p[1] * u[1] + D[2] * p[2] * u[2]; ax.T3 = T; ax.prof = prof;
  const etat = q => it.applique(q, { ...base, s: { ...base.s } }, env), G = (p, q) => ({ p0: T(p), g: [{ p: T(q) }] });
  const xf = D[0] > 0 ? x0 : x1, xa = D[0] > 0 ? x1 : x0, yf = D[1] > 0 ? y0 : y1, ya = D[1] > 0 ? y1 : y0, zf = D[2] >= 0 ? z0 : z1; /* f : au fond, a : devant */
  it.ecrisPoint('current axis', { p: ap(base.m, [ax.W / 2, ax.H / 2]), b: { w: ax.W * it.k, h: ax.H * it.k, f: 'rectangle' } });
  const mode = O['axis lines*'] || O['axis lines'] || 'box', cache = 'hide axis' in O || mode === 'none', centre = /middle|center/.test(mode), L = [x1 - x0, y1 - y0, z1 - z0];
  const grad = (n, i, p, q) => { const s = O[`${n}tick`]; if (s === '\\empty' || s === '' || O.ticks === 'none') return []; if (s && s !== true && s !== 'data') return it.deplie(liste(s).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env))); const d = pasRond(q - p, Math.max(2, (Math.hypot(R[i], U[i]) * k * B[i]) / (30 * PT))), T = []; for (let j = Math.ceil(p / d - 1e-6); j * d <= q + d * 1e-6; j++) T.push(+(j * d).toPrecision(10)); return T; };
  const X = grad('x', 0, x0, x1), Y = grad('y', 1, y0, y1), Z = grad('z', 2, z0, z1);
  if (!cache) {
    if (!centre) {
      if (O.grid && O.grid !== 'none') { const l = []; for (const x of X) l.push(G([x, ya, zf], [x, yf, zf]), G([x, yf, z0], [x, yf, z1])); for (const y of Y) l.push(G([xa, y, zf], [xf, y, zf]), G([xf, y, z0], [xf, y, z1])); for (const z of Z) l.push(G([xf, y0, z], [xf, y1, z]), G([x0, yf, z], [x1, yf, z])); it.trace(l, etat('gray!35,very thin'), 'draw'); }
      it.trace([G([x0, ya, zf], [x1, ya, zf]), G([x0, yf, zf], [x1, yf, zf]), G([xa, y0, zf], [xa, y1, zf]), G([xf, y0, zf], [xf, y1, zf]), G([xf, yf, z0], [xf, yf, z1]), G([xf, ya, z0], [xf, ya, z1]), G([xa, yf, z0], [xa, yf, z1]), G([xf, y0, z1], [xf, y1, z1]), G([x0, yf, z1], [x1, yf, z1])], etat('gray!70,line width=.4pt'), 'draw');
    } else { const z = [x0, x1, y0, y1, z0, z1], q = (a, b) => Math.max(a, Math.min(b, 0)), O3 = [q(z[0], z[1]), q(z[2], z[3]), q(z[4], z[5])]; it.trace([G([x0, O3[1], O3[2]], [x1, O3[1], O3[2]])], etat('->,semithick'), 'draw'); it.trace([G([O3[0], y0, O3[2]], [O3[0], y1, O3[2]])], etat('->,semithick'), 'draw'); it.trace([G([O3[0], O3[1], z0], [O3[0], O3[1], z1])], etat('->,semithick'), 'draw'); }
    const N = (p, q, t, loin, st = '\\small') => { if (!t) return; const [A, C] = [T(p), T(q)], d = Math.hypot(A[0] - C[0], A[1] - C[1]) || 1, w = [(A[0] - C[0]) / d, (A[1] - C[1]) / d], F = it.etatNoeud(base, `inner sep=${loin}pt,font=${st}`, env); F.n.vers = w; it.noeud({ tx: t, p: A, f: F }, env); }, nb = z => `$${it.nombre(z, 3)}$`, M = [], tir = (p, q) => { const [A, C] = [T(p), T(q)], d = Math.hypot(A[0] - C[0], A[1] - C[1]) || 1; M.push({ p0: A, g: [{ p: [A[0] + ((C[0] - A[0]) / d) * 0.09, A[1] + ((C[1] - A[1]) / d) * 0.09] }] }); }, titre = n => (O[`${n}label`] && O[`${n}label`] !== true ? it.texte(O[`${n}label`], env) : '');
    /* l'axe vertical gradué est l'arête la plus à gauche */
    const gauche = T([xf, ya, z0])[0] < T([xa, yf, z0])[0], zx = gauche ? xf : xa, zy = gauche ? ya : yf, vx = gauche ? xf : xf, vy = yf;
    if (!centre) {
      if (Math.abs(ele) < 89) for (const x of X) { N([x, ya, zf], [x, yf, zf], nb(x), 2.5); tir([x, ya, zf], [x, yf, zf]); } else for (const x of X) N([x, y0, zf], [x, y1, zf], nb(x), 2.5);
      for (const y of Y) { N([xa, y, zf], [xf, y, zf], nb(y), 2.5); tir([xa, y, zf], [xf, y, zf]); }
      if (Math.abs(ele) < 80) for (const z of Z) { const q = gauche ? [zx, vy, z] : [vx, zy, z], A = T([zx, zy, z]), F = it.etatNoeud(base, 'inner sep=3pt,font=\\small', env); F.n.vers = [-1, 0]; it.noeud({ tx: nb(z), p: A, f: F }, env); tir([zx, zy, z], q); }
      it.trace(M, etat('line width=.4pt'), 'draw');
      N([(x0 + x1) / 2, ya, zf], [(x0 + x1) / 2, yf, zf], titre('x'), 15, '\\normalsize'); N([xa, (y0 + y1) / 2, zf], [xf, (y0 + y1) / 2, zf], titre('y'), 15, '\\normalsize');
      if (titre('z') && Math.abs(ele) < 80) it.noeud({ tx: titre('z'), p: T([zx, zy, z1]), f: it.etatNoeud(base, 'above=2pt', env) }, env);
    } else { N([x1, 0, 0], [x1 - L[0], 0, 0], titre('x') || '$x$', 3); N([0, y1, 0], [0, y1 - L[1], 0], titre('y') || '$y$', 3); N([0, 0, z1], [0, 0, z1 - L[2]], titre('z') || '$z$', 3); }
  }
  it.etend(...it.P(ap(base.m, [0, ax.H])), ...it.P(ap(base.m, [ax.W, 0])));
  it.bloc(c.corps, g, env.enfant());
  if (O.title && O.title !== true) it.noeud({ tx: it.texte(O.title, env), p: ap(base.m, [ax.W / 2, ax.H]), f: it.etatNoeud(base, 'above=4pt', env) }, env);
  reste();
}

/** Cercles, rayons et angles d'un repère polaire. */
export function polaire(it, ax, env, Rm) {
  const { O, base, f } = ax, s = f.x[0], C = ap(f.m, [0, 0]), etat = o => it.applique(o, { ...base, s: { ...base.s } }, env), P = (t, r) => { const p = [r * s * Math.cos(t * DEG), r * s * Math.sin(t * DEG)]; return [C[0] + p[0], C[1] + p[1]]; }, cercle = r => ({ p0: P(0, r), g: Array.from({ length: 8 }, (_, i) => { const a = i * 45, k = 0.265216; const u = (t, q) => { const p = P(t, r), d = [-Math.sin(t * DEG), Math.cos(t * DEG)]; return [p[0] + d[0] * k * r * s * q, p[1] + d[1] * k * r * s * q]; }; return { c1: u(a, 1), c2: u(a + 45, -1), p: P(a + 45, r) }; }), ferme: 1 });
  const lis = (k, d) => { const x = O[k]; if (x === '\\empty' || x === '') return []; return x && x !== true && x !== 'data' ? it.deplie(liste(x).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env))) : d(); };
  const pas = pasRond(Rm, 4), Rs = lis('ytick', () => Array.from({ length: Math.floor(Rm / pas + 1e-6) }, (_, i) => +((i + 1) * pas).toPrecision(8))), As = lis('xtick', () => Array.from({ length: 12 }, (_, i) => i * 30)), L = O.xticklabels && O.xticklabels !== true ? coupe(O.xticklabels, ',').map(nu) : null;
  if ('hide axis' in O) return;
  it.trace([...Rs.filter(r => r < Rm * 0.999).map(cercle), ...As.map(a => ({ p0: C, g: [{ p: P(a, Rm) }] }))], etat('gray!35,very thin'), 'draw'); it.trace([cercle(Rm)], etat('gray!70,line width=.4pt'), 'draw');
  As.forEach((a, i) => { if (a >= 360) return; const F = it.etatNoeud(base, 'inner sep=2.5pt,font=\\small', env); F.n.vers = [Math.cos(a * DEG), Math.sin(a * DEG)]; it.noeud({ tx: L ? it.texte(L[i] ?? '', env) : `$${it.nombre(a)}^\\circ$`, p: P(a, Rm), f: F }, env); });
  Rs.forEach(r => { if (r < Rm * 0.999) it.noeud({ tx: `$${it.nombre(r)}$`, p: P(0, r), f: it.etatNoeud(base, 'below left=0pt,inner sep=1.5pt,font=\\scriptsize,text=gray', env) }, env); });
}
