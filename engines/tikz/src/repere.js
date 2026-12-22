/* Repères pgfplots : \begin{axis} … \addplot … \end{axis}
   Première passe : on calcule les courbes et les bornes. Seconde passe : on trace,
   avec une base (x, y) telle que toute coordonnée du corps soit une coordonnée du repère. */
import { compile, porteUnite, ErreurTikz } from './expression.js';
import { options, coupe, nu, liste } from './lecture.js';
import { ap, comp, inv, metre, Chemin } from './interprete.js';

const PT = 0.0351460;
const CYCLE = [['blue', '*'], ['red', 'square*'], ['brown', '*'], ['black', 'triangle*']];

export function repere(it, c, e, env) {
  /* on note les options lues : les autres sont signalées comme non reconnues */
  const lus = new Set(), O = new Proxy({}, { get: (t, k) => (lus.add(k), t[k]), has: (t, k) => (lus.add(k), k in t) }), reste = [];
  const lit = (brut, prof = 0) => { for (const [k, x] of options(it.subst(brut || '', env))) { const st = env.lire('/' + k.replace(/^\/pgfplots\//, '')); if (st !== undefined && prof < 8) { lit(st.replace(/#1/g, x === true ? '' : x), prof + 1); continue; } const n = k.replace(/^\/pgfplots\//, ''); O[n] = x; } };
  lit(env.lire('/every axis')); lit(c.o);
  for (const k of ['xmode', 'ymode']) if (O[k] === 'log') throw new ErreurTikz('Les axes logarithmiques ne sont pas pris en charge.');
  if (O['declare function']) it.option('declare function', O['declare function'], { ...e, s: { ...e.s }, n: {} }, env, false, 0);
  if (O['trig format plots'] === 'rad' || O['trig format'] === 'rad') env.radians = true;
  const v = k => (O[k] === undefined || O[k] === true ? null : compile(O[k])(env));
  const ax = { O, L: [], i: 0, noms: {}, legendes: [], barres: 0, sym: O['symbolic x coords'] ? coupe(O['symbolic x coords'], ',').map(x => x.trim()) : null, style: ['smooth', 'samples', 'domain', 'mark', 'only marks', 'no marks', 'no markers', 'mark size'].filter(k => k in O).map(k => (O[k] === true ? k : `${k}={${O[k]}}`)).join(',') };
  if (O['legend entries']) ax.legendes = coupe(O['legend entries'], ',').map(nu);
  if ('no marks' in O || 'no markers' in O) ax.style = ax.style.replace(/no mark(er)?s/, 'mark=none');
  /* première passe */
  const e1 = { ...e, n: {}, ax: { ...ax, phase: 1 } };
  collecte(it, c.corps, e1, env.enfant(), ax);
  let [x0, x1, y0, y1] = [Infinity, -Infinity, Infinity, -Infinity];
  const by = ax.L.some(l => l.barre);
  for (const l of ax.L) for (const p of l.P) if (p) { x0 = Math.min(x0, p[0]); x1 = Math.max(x1, p[0]); y0 = Math.min(y0, p[1]); y1 = Math.max(y1, p[1]); }
  if (by) y0 = Math.min(y0, 0);
  if (!isFinite(x0)) { x0 = -1; x1 = 1; } if (!isFinite(y0)) { y0 = -1; y1 = 1; }
  const el = O.enlargelimits === 'false' || O.enlargelimits === false ? 0 : O.enlargelimits && O.enlargelimits !== true && !isNaN(+O.enlargelimits) ? +O.enlargelimits : 0.1;
  const dx = (x1 - x0) * el || (x1 === x0 ? 0.5 : 0), dy = (y1 - y0) * el || (y1 === y0 ? 0.5 : 0);
  x0 = v('xmin') ?? x0 - dx; x1 = v('xmax') ?? x1 + dx; y0 = v('ymin') ?? (by && y0 === 0 ? 0 : y0 - dy); y1 = v('ymax') ?? y1 + dy;
  if (!(x1 > x0) || !(y1 > y0)) throw new ErreurTikz('Bornes du repère incorrectes.');
  /* dimensions */
  const seul = 'scale only axis' in O, ech = v('scale') || 1, dim = (k, d) => (O[k] ? it.lon(O[k], env) - (seul ? 0 : 45 * PT) : (d - 45) * PT) * ech;
  let W = Math.max(0.5, dim('width', 240)), H = Math.max(0.5, dim('height', 207)), sx = O.x ? it.lon(O.x, env) : W / (x1 - x0), sy = O.y ? it.lon(O.y, env) : H / (y1 - y0);
  if ('axis equal image' in O) { sx = sy = Math.min(sx, sy); } else if ('axis equal' in O) { const s = Math.min(sx, sy); if (sx > s) { const m = (x0 + x1) / 2, h = W / s / 2; x0 = m - h; x1 = m + h; } else { const m = (y0 + y1) / 2, h = H / s / 2; y0 = m - h; y1 = m + h; } sx = sy = s; }
  W = (x1 - x0) * sx; H = (y1 - y0) * sy;
  let o = [0, 0]; if (O.at) { const p = O.at.trim().replace(/^\(|\)$/g, ''); o = it.coord(it.lireCoord(p), e, env).p; o = ap(inv(e.m), o); }
  if (O.anchor && O.anchor !== 'south west') { const a = O.anchor; if (/east/.test(a)) o[0] -= W; else if (!/west/.test(a) && a !== 'left of south west') o[0] -= W / 2; if (/north/.test(a)) o[1] -= H; else if (!/south/.test(a)) o[1] -= H / 2; }
  const base = { ...e, m: comp(e.m, [1, 0, 0, 1, o[0], o[1]]), x: [1, 0], y: [0, 1], n: {} };
  const f = { ...base, m: comp(base.m, [1, 0, 0, 1, -x0 * sx, -y0 * sy]), x: [sx, 0], y: [0, sy] };
  Object.assign(ax, { x0, x1, y0, y1, sx, sy, W, H, f, base, phase: 2 });
  f.ax = ax;
  const dessus = 'axis on top' in O, cadre = () => dessineAxes(it, ax, env);
  it.ecrisPoint('current axis', { p: ap(base.m, [W / 2, H / 2]), b: { w: W * it.k, h: H * it.k, f: 'rectangle' } });
  it.ecrisPoint('origin', { p: ap(f.m, [0, 0]), b: null });
  if (!dessus) cadre();
  /* seconde passe, découpée au bord du repère */
  const r = it.isole(() => it.bloc(c.corps, f, env.enfant()));
  if (O.clip !== 'false') {
    const id = it.id(c), a = it.P(ap(base.m, [0, H])), m = 2.6;
    it.sortie.defs.push({ t: 'clipPath', id, a: { id }, e: [{ t: 'rect', a: { x: a[0] - m, y: a[1] - m, width: W * it.k + 2 * m, height: H * it.k + 2 * m } }] });
    if (r.g.length) it.ajoute('g', { 'clip-path': `url(#${id})` }, r.g);
    r.g = []; r.b = null;
  }
  it.verse(r);
  if (dessus) cadre();
  dessineLegende(it, ax, env);
  for (const k of Object.keys(O)) if (!lus.has(k) && !/^(?:compat|clip|scaled|minor|tick align|tick style|title style|label style|ticklabel style|.* (?:tick|label|ticklabel) style|every |axis line style|legend (?:pos|style|cell align)|mark|samples|domain|smooth)/.test(k)) it.ignores.add(`axis : ${k}`);
}

function collecte(it, L, e, env, ax) {
  for (const c of L) {
    if (c.c === 'courbe') ax.L.push(donnees(it, c, e, env, ax));
    else if (c.c === 'pour') it.pour(c, env, w => collecte(it, c.corps, e, w, ax));
    else if (c.c === 'def') it.ecrisVar(env, c.n, it.reduit(c.v, env));
    else if (c.c === 'calcul') { const v = compile(c.v)(env); it.ecrisVar(env, c.n, c.entier ? Math.trunc(v) : v); }
    else if (c.c === 'si') collecte(it, compile(c.test)(env) ? c.oui : c.non, e, env, ax);
    else if (c.c === 'scope') collecte(it, c.corps, e, env.enfant(), ax);
    else if (c.c === 'styles') it.definis(c.v, env);
  }
}
/** Points d'une courbe, en coordonnées du repère. */
function donnees(it, c, e, env, ax) {
  const every = env.lire('/every axis plot'), f = it.applique([ax.style, every, c.o].filter(Boolean).join(','), { ...e, s: { ...e.s }, n: {} }, env), n = f.n, g = c.g;
  let P = [];
  const abscisses = d => {
    if (n.en) return it.deplie(liste(it.subst(n.en, env)).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env)));
    const [a, b] = coupe(n.dom || d, ':').map(z => compile(nu(z))(env)), N = Math.max(2, Math.min(4000, Math.round(n.ech_ || 101)));
    return Array.from({ length: N }, (_, i) => a + ((b - a) * i) / (N - 1));
  };
  if (g.t === 'expr') { const y = compile(g.y), w = env.enfant(), X = abscisses(ax.O.domain && ax.O.domain !== true ? ax.O.domain : '-5:5'), v = n.vari || 'x'; it.compte(X.length); P = X.map(x => { w.v[v] = x; const z = y(w); return isFinite(z) ? [x, z] : null; }); } else if (g.t === 'param') { const X = compile(g.x), Y = compile(g.y), w = env.enfant(), T = abscisses('-5:5'), v = n.vari || 'x'; it.compte(T.length); P = T.map(t => { w.v[v] = t; if (v !== 't') w.v.t = t; const a = X(w), b = Y(w); return isFinite(a + b) ? [a, b] : null; }); } else if (g.t === 'points') P = g.l.map(q => [ax.sym ? ax.sym.indexOf(q[0].trim()) : compile(q[0])(env), compile(q[1])(env)]);
  const barre = ('ybar' in ax.O || n.ybar) && g.t === 'points';
  if (barre) ax.barres++;
  if (f.n.np) ax.noms[f.n.np] = P;
  return { P, barre, rang: ax.barres - 1 };
}
export function courbe(it, c, e, env) {
  const ax = e.ax;
  if (!ax) throw new ErreurTikz('\\addplot doit être dans \\begin{axis} … \\end{axis}');
  if (ax.phase !== 2) return;
  const l = ax.L[ax.i], i = ax.i++, O = ax.O, every = env.lire('/every axis plot'), cyc = CYCLE[i % CYCLE.length];
  const defaut = c.o === '' || c.plus ? `${cyc[0]},mark=${c.g.t === 'points' ? cyc[1] : 'none'}` : '';
  const f = it.applique([ax.style, defaut, l.barre && !/fill|pattern/.test(c.o) ? `fill=${cyc[0]}!30` : '', every, c.o].filter(Boolean).join(','), { ...e, n: {}, s: { ...e.s } }, env), n = f.n, F = ax.f, T = p => ap(F.m, [p[0] * ax.sx, p[1] * ax.sy]);
  if (!f.s.trait) f.s.trait = f.s.col;
  ax.traces = ax.traces || []; ax.traces.push(f);
  it.envC = env;
  if (c.g.t === 'entre') { entre(it, c.g.o, f, env, ax, T); return; }
  let P = l.P;
  if (l.barre) {
    const bw = O['bar width'] ? it.lon(O['bar width'], env, PT) : 10 * PT, dec = (l.rang - (ax.barres - 1) / 2) * (bw + 2 * PT), S = [];
    for (const p of P) { const a = T([p[0], Math.max(0, ax.y0)]), b = T(p), x = a[0] + dec; S.push({ p0: [x - bw / 2, a[1]], g: [{ p: [x - bw / 2, b[1]] }, { p: [x + bw / 2, b[1]] }, { p: [x + bw / 2, a[1]] }, { p: [x - bw / 2, a[1]] }], ferme: 1 }); if ('nodes near coords' in O) it.noeud({ tx: `$${it.nombre(p[1])}$`, p: [x, b[1]], f: { ...it.etatNoeud({ ...F, n: {} }, 'above,font=\\small', env) } }, env); }
    it.trace(S, f, 'path'); return;
  }
  /* coupure aux asymptotes : deux points successifs hors du cadre, de part et d'autre */
  const Q = []; P.forEach((p, k) => { const a = P[k - 1]; if (p && a && ((a[1] > ax.y1 && p[1] < ax.y0) || (a[1] < ax.y0 && p[1] > ax.y1))) Q.push(null); Q.push(p); });
  const h = (ax.y1 - ax.y0) * 3, V = Q.map(p => p && T([p[0], Math.max(ax.y0 - h, Math.min(ax.y1 + h, p[1]))]));
  const C = new Chemin(it, { ...f, x: F.x, y: F.y, m: F.m }, env, 'path');
  C.courbePoints(V, n, false);
  const ok = V.filter(Boolean);
  if (c.suite === 'ferme' && ok.length) { const a = P.find(Boolean), b = [...P].reverse().find(Boolean), y = Math.max(ax.y0, Math.min(ax.y1, 0)); C.seg({ p: T([b[0], y]) }); C.seg({ p: T([a[0], y]) }); C.sp.ferme = 1; }
  if (n.marque && n.marque !== 'none') C.marquage = [ok, n, f];
  if (ok.length) { const M = metre(ok); C.f = t => M.en(t * M.total).p; }
  if (c.p) { for (const op of c.p) if (op.op === 'noeud') C.noeudImmediat(op, env, 1); }
  C.termine();
}
function entre(it, O, f, env, ax, T) {
  const o = Object.fromEntries(O), m = /^([\s\S]+?)\s+and\s+([\s\S]+)$/.exec(o.of || '');
  if (!m) throw new ErreurTikz('fill between attend of=A and B');
  const lis = nom => { nom = it.subst(nom, env).trim(); if (ax.noms[nom]) return ax.noms[nom].filter(Boolean); const q = it.lisPoint('§c' + nom); if (!q) throw new ErreurTikz(`Chemin inconnu : ${nom}`); const I = inv(ax.f.m); return q.l.flat().map(p => { const z = ap(I, p); return [z[0] / ax.sx, z[1] / ax.sy]; }); };
  let A = lis(m[1]), B = lis(m[2]);
  const tri = L => (L.length && L[0][0] > L[L.length - 1][0] ? [...L].reverse() : L); A = tri(A); B = tri(B);
  const sc = o['soft clip'] && Object.fromEntries(options(o['soft clip'])).domain, [a, b] = sc ? coupe(sc, ':').map(z => compile(nu(z))(env)) : [Math.max(A[0][0], B[0][0]), Math.min(A[A.length - 1][0], B[B.length - 1][0])];
  const borne = L => { const y = x => { let i = 1; while (i < L.length - 1 && L[i][0] < x) i++; const p = L[i - 1], q = L[i], t = q[0] === p[0] ? 0 : (x - p[0]) / (q[0] - p[0]); return p[1] + t * (q[1] - p[1]); }; return [[a, y(a)], ...L.filter(p => p[0] > a && p[0] < b), [b, y(b)]]; };
  if (!(b > a)) return;
  const P = [...borne(A), ...borne(B).reverse()].map(p => T([p[0], Math.max(ax.y0 - 50, Math.min(ax.y1 + 50, p[1]))]));
  it.trace([{ p0: P[0], g: [...P.slice(1), P[0]].map(p => ({ p })), ferme: 1 }], { ...f, s: { ...f.s, trait: null, fond: f.s.fond || (f.s.motif ? null : f.s.col) } }, 'path');
}
export function legende(it, c, e, env) { if (e.ax && e.ax.phase === 2) e.ax.legendes.push(...c.l.map(x => it.texte(x, env))); }
export const relaxe = (it, c, e, env) => { const a = e.ax; if (!a) throw new ErreurTikz('axis description cs hors d’un repère'); return ap(a.base.m, [compile(c.x)(env) * a.W, compile(c.y)(env) * a.H]); };

/** Pas « rond » : 1, 2 ou 5 fois une puissance de 10. */
export function pasRond(etendue, n) { const b = etendue / Math.max(1, n), p = 10 ** Math.floor(Math.log10(b)), m = b / p; return (m <= 1.0001 ? 1 : m <= 2.0001 ? 2 : m <= 5.0001 ? 5 : 10) * p; }

function dessineAxes(it, ax, env) {
  const { O, x0, x1, y0, y1, W, H, base } = ax, G = (a, b) => ({ p0: ap(base.m, a), g: [{ p: ap(base.m, b) }] }), etat = o => it.applique(o, { ...base, s: { ...base.s } }, env);
  const mode = a => O[`axis ${a} line*`] || O[`axis ${a} line`] || O['axis lines*'] || O['axis lines'] || 'box', mx = mode('x'), my = mode('y'), cache = 'hide axis' in O || mx === 'none', milieu = m => m === 'middle' || m === 'center';
  const X = x => (x - x0) * ax.sx, Y = y => (y - y0) * ax.sy, py = milieu(mx) ? Y(Math.max(y0, Math.min(y1, 0))) : mx === 'top' ? H : 0, px = milieu(my) ? X(Math.max(x0, Math.min(x1, 0))) : my === 'right' ? W : 0;
  const grad = (k, a, b, L) => {
    const s = O[`${k}tick`]; if (s === '\\empty' || s === '' || O.ticks === 'none') return [];
    if (s === 'data') return [...new Set(ax.L.flatMap(l => l.P.filter(Boolean).map(p => p[k === 'x' ? 0 : 1])))];
    if (s && s !== true) return it.deplie(liste(s).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env)));
    if (k === 'x' && ax.sym) return ax.sym.map((_, i) => i);
    const d = O[`${k}tick distance`] ? compile(O[`${k}tick distance`])(env) : pasRond(b - a, L / (35 * PT)), R = [];
    for (let i = Math.ceil(a / d - 1e-6); i * d <= b + d * 1e-6 && R.length < 200; i++) R.push(+(i * d).toPrecision(12)); return R;
  };
  const tx = grad('x', x0, x1, W).filter(x => x >= x0 - 1e-9 && x <= x1 + 1e-9), ty = grad('y', y0, y1, H).filter(y => y >= y0 - 1e-9 && y <= y1 + 1e-9);
  const gm = O.grid || (O.xmajorgrids ? 'x' : '') + (O.ymajorgrids ? 'y' : '');
  if (gm && gm !== 'none') {
    const mn = O['minor tick num'] ? +O['minor tick num'] : 0, gs = O['grid style'] && O['grid style'] !== true ? O['grid style'] : 'gray!35', L = [], l = [];
    if ((gm === 'both' || gm === 'minor') && mn) { const f = (T, a, b, g) => { const d = T.length > 1 ? T[1] - T[0] : 0; if (d) for (let z = T[0] - d; z <= b + 1e-9; z += d / (mn + 1)) if (z >= a - 1e-9 && z <= b + 1e-9) l.push(g(z)); }; f(tx, x0, x1, z => G([X(z), 0], [X(z), H])); f(ty, y0, y1, z => G([0, Y(z)], [W, Y(z)])); it.trace(l, etat('gray!18,very thin'), 'draw'); }
    if (gm !== 'minor') { if (gm !== 'y') tx.forEach(x => L.push(G([X(x), 0], [X(x), H]))); if (gm !== 'x') ty.forEach(y => L.push(G([0, Y(y)], [W, Y(y)]))); it.trace(L, etat('very thin,' + gs), 'draw'); }
  }
  it.etend(...it.P(ap(base.m, [0, H])), ...it.P(ap(base.m, [W, 0])));
  const N = (p, o, t) => t && it.noeud({ tx: t, p: ap(base.m, p), f: it.etatNoeud(base, o, env) }, env);
  const lab = (k, z, i) => { const L = O[`${k}ticklabels`]; if (L === '\\empty' || L === '') return ''; if (L && L !== true) { const q = coupe(L, ',').map(nu); return q[i] === undefined ? '' : it.texte(q[i], env); } if (k === 'x' && ax.sym) return ax.sym[z]; return `$${it.nombre(z, 4)}$`; };
  if (!cache) {
    const st = O['axis line style'] && O['axis line style'] !== true ? O['axis line style'] : '', sans = k => (O[`axis ${k} line*`] || O['axis lines*'] ? '-' : '->');
    if (mx === 'box' && my === 'box') it.trace([{ p0: ap(base.m, [0, 0]), g: [[W, 0], [W, H], [0, H], [0, 0]].map(p => ({ p: ap(base.m, p) })), ferme: 1 }], etat('line width=.4pt,' + st), 'draw');
    else { if (mx !== 'box') it.trace([G([0, py], [W, py])], etat(sans('x') + ',semithick,' + st), 'draw'); if (my !== 'box' && my !== 'none') it.trace([G([px, 0], [px, H])], etat(sans('y') + ',semithick,' + st), 'draw'); }
    const d = 0.075, croix = milieu(mx) && milieu(my), M = [];
    const loin = (z, L) => z > L - 0.12;
    tx.forEach((x, i) => { if (croix && Math.abs(x) < 1e-9 && x0 < 0) return; if (mx !== 'box' && loin(X(x), W)) return; if (O['xtick style'] !== 'draw=none' && !ax.sym) M.push(G([X(x), py - (milieu(mx) ? d : 0)], [X(x), py + d])); N([X(x), py], (mx === 'top' ? 'above' : 'below') + '=1pt,inner sep=2.5pt,font=\\small', lab('x', x, i)); });
    ty.forEach((y, i) => { if (croix && Math.abs(y) < 1e-9 && y0 < 0) return; if (my !== 'box' && loin(Y(y), H)) return; M.push(G([px - (milieu(my) ? d : 0), Y(y)], [px + d, Y(y)])); N([px, Y(y)], (my === 'right' ? 'right' : 'left') + '=1pt,inner sep=2.5pt,font=\\small', lab('y', y, i)); });
    if (M.length) it.trace(M, etat('line width=.4pt'), 'draw');
    const T = k => (O[k] && O[k] !== true ? it.texte(O[k], env) : '');
    if (T('xlabel')) milieu(mx) || mx === 'bottom' ? N([W, py], 'above left=1pt,inner sep=2pt', T('xlabel')) : N([W / 2, 0], 'below=16pt', T('xlabel'));
    if (T('ylabel')) milieu(my) || my === 'left' ? N([px, H], 'below right=1pt,inner sep=2pt', T('ylabel')) : N([0, H / 2], 'rotate=90,above=20pt', T('ylabel'));
  }
  if (O.title && O.title !== true) N([W / 2, H], 'above=4pt', it.texte(O.title, env));
}
function dessineLegende(it, ax, env) {
  const T = ax.legendes, F = ax.traces || []; if (!T.length) return;
  const k = it.k, u = it.px, M = T.map(t => it.mesure(t, { taille: it.police * 0.91 })), lg = 18 * u, w = Math.max(...M.map(m => m.w)) + lg + 14 * u, hl = Math.max(...M.map(m => m.h)) + 2 * u, h = hl * T.length + 6 * u, pos = (ax.O['legend pos'] || 'north east').replace('outer ', ''), W = ax.W * k, H = ax.H * k, m = 7 * u, ext = /outer/.test(ax.O['legend pos'] || '');
  const x = ext ? W + m : /west/.test(pos) ? m : /east/.test(pos) ? W - w - m : (W - w) / 2, y = /north/.test(pos) ? H - m : /south/.test(pos) ? h + m : (H + h) / 2, P = (a, b) => ap(ax.base.m, [(x + a) / k, (y - b) / k]);
  const bord = it.applique('fill=white,draw=gray!60,line width=.4pt' + (ax.O['legend style'] && ax.O['legend style'] !== true ? ',' + ax.O['legend style'].replace(/at=\{[^}]*\},?/, '') : ''), { ...ax.base, s: { ...ax.base.s } }, env);
  it.trace([{ p0: P(0, 0), g: [P(w, 0), P(w, h), P(0, h), P(0, 0)].map(p => ({ p })), ferme: 1 }], bord, 'path');
  T.forEach((t, i) => { const f = F[i]; const yl = 3 * u + hl * (i + 0.5); if (f) { if (f.s.fond) it.trace([{ p0: P(6 * u, yl - 3 * u), g: [P(6 * u + lg * 0.7, yl - 3 * u), P(6 * u + lg * 0.7, yl + 3 * u), P(6 * u, yl + 3 * u)].map(p => ({ p })), ferme: 1 }], { ...f, n: {} }, 'path'); else it.trace([{ p0: P(6 * u, yl), g: [{ p: P(6 * u + lg, yl) }] }], { ...f, n: {}, s: { ...f.s, fl: null, fond: null } }, 'path'); }
    it.noeud({ tx: t, p: P(lg + 9 * u, yl), f: it.etatNoeud(ax.base, 'anchor=west,inner sep=0pt,font=\\small', env) }, env); });
}
