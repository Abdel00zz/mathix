/* Repères pgfplots : \begin{axis} … \addplot … \end{axis}
   Première passe : on calcule les courbes et les bornes. Seconde passe : on trace,
   avec une base (x, y) telle que toute coordonnée du corps soit une coordonnée du repère. */
import { coeurPret } from './coeur.js';
import { compile, entier, ErreurTikz } from './expression.js';
import { echantillonne } from './echantillons.js';
import { options, coupe, nu, liste, nomCle, suite } from './lecture.js';
import { ap, comp, inv, metre } from './geometrie.js';
import { Chemin } from './chemin.js';
import { largeurNombres, pasProche, pasRond } from './graduations.js';
import { champ, dessine3, donnees3, polaire, repere3 } from './repere3.js';

const PT = 0.0351460;
const CYCLE = [['blue', '*'], ['red', 'square*'], ['brown', '*'], ['black', 'triangle*']];

export function repere(it, c, e, env) {
  /* on note les options lues : les autres sont signalées comme non reconnues */
  const bruts = {}, lus = new Set(), O = new Proxy({}, { get: (t, k) => (lus.add(k), t[k]), has: (t, k) => (lus.add(k), k in t) }), reste = [];
  const lit = (brut, prof = 0) => { for (const [k, x] of options(brut || '')) if (/^(?:\/pgfplots\/)?[xyz]m(?:in|ax)$/.test(k) && x !== true) bruts[k.slice(-4)] = x; /* une borne garde sa valeur exacte : 1e-26 */
    for (const [k, x] of options(it.subst(brut || '', env))) { const st = env.lire('/' + k.replace(/^\/pgfplots\//, '')); if (st !== undefined && prof < 8) { lit(st.replace(/#1/g, x === true ? '' : x), prof + 1); continue; } const n = k.replace(/^\/pgfplots\//, ''); O[n] = x; } };
  lit(env.lire('/every axis')); lit(c.o);
  if (O['declare function']) it.option('declare function', O['declare function'], { ...e, s: { ...e.s }, n: {} }, env, false, 0);
  if (O['trig format plots'] === 'rad' || O['trig format'] === 'rad') env.radians = true;
  const lg = [O.xmode === 'log', O.ymode === 'log'], l10 = x => (x > 0 ? Math.log10(x) : NaN), v = k => { if (O[k] === undefined || O[k] === true) return null; const z = compile(bruts[k] ?? O[k])(env); if (!((lg[0] && /^x(?:min|max)$/.test(k)) || (lg[1] && /^y(?:min|max)$/.test(k)))) return z; if (!(z > 0)) throw new ErreurTikz(`${k} doit être positif sur un axe logarithmique.`); return Math.log10(z); };
  /* (x, y) du code → place dans le repère : logarithme, ou angle et rayon */
  const nl = c.polaire ? ([a, r]) => [r * Math.cos(a * Math.PI / 180), r * Math.sin(a * Math.PI / 180)] : lg[0] || lg[1] ? ([a, b]) => { const q = [lg[0] ? l10(a) : a, lg[1] ? l10(b) : b]; return isFinite(q[0] + q[1]) ? q : null; } : null;
  const ax = { O, lg, nl, polaire: c.polaire, pile: new Map(), sya: O['symbolic y coords'] ? coupe(O['symbolic y coords'], ',').map(x => x.trim()) : null, L: [], i: 0, noms: {}, legendes: [], barres: 0, sym: O['symbolic x coords'] ? coupe(O['symbolic x coords'], ',').map(x => x.trim()) : null, style: ['smooth', 'samples', 'domain', 'mark', 'only marks', 'no marks', 'no markers', 'mark size'].filter(k => k in O).map(k => (O[k] === true ? k : `${k}={${O[k]}}`)).join(',') };
  if (O['legend entries']) ax.legendes = coupe(O['legend entries'], ',').map(nu);
  if ('no marks' in O || 'no markers' in O) ax.style = ax.style.replace(/no mark(er)?s/, 'mark=none');
  const publie = (n, i, x) => { env.v[nomCle('/pgfplots/' + n)] = lg[i] ? 10 ** x : x; }; /* \pgfkeysvalueof{/pgfplots/xmin} */
  for (const [i, n] of [[0, 'xmin'], [0, 'xmax'], [1, 'ymin'], [1, 'ymax']]) { const z = v(n); if (z !== null) publie(n, i, z); }
  /* première passe */
  const e1 = { ...e, n: {}, ax: { ...ax, phase: 1 } };
  collecte(it, c.corps, e1, env.enfant(), ax);
  let [x0, x1, y0, y1, z0, z1] = [Infinity, -Infinity, Infinity, -Infinity, Infinity, -Infinity];
  const by = ax.L.some(l => l.barre && l.barre !== 'x') && !lg[1], bx = ax.L.some(l => l.barre === 'x') && !lg[0], trois = ax.L.some(l => l.nu);
  if (trois) for (const l of ax.L) for (const p of l.P) if (p) { z0 = Math.min(z0, p[2] ?? 0); z1 = Math.max(z1, p[2] ?? 0); }
  for (const l of ax.L) for (const p of l.P) if (p) { const [a, b] = p.err || [0, 0]; x0 = Math.min(x0, p[0] - (a || 0)); x1 = Math.max(x1, p[0] + (a || 0)); y0 = Math.min(y0, p[1] - (b || 0)); y1 = Math.max(y1, p[1] + (b || 0)); }
  if (by) y0 = Math.min(y0, 0); if (bx) x0 = Math.min(x0, 0);
  if (c.polaire) { const R = v('ymax') ?? (Math.max(1e-9, ...ax.L.flatMap(l => l.P.filter(Boolean).map(p => Math.hypot(p[0], p[1])))) || 1), q = pasRond(R, 5); ax.R = v('ymax') ?? Math.ceil(R / q - 1e-6) * q; }
  if (!isFinite(x0)) { x0 = -1; x1 = 1; } if (!isFinite(y0)) { y0 = -1; y1 = 1; }
  const el = O.enlargelimits === 'false' || O.enlargelimits === false ? 0 : O.enlargelimits && O.enlargelimits !== true && !isNaN(+O.enlargelimits) ? +O.enlargelimits : 0.1;
  const elx = O['enlarge x limits'] && !isNaN(+O['enlarge x limits']) ? +O['enlarge x limits'] : trois ? 0 : el, ely = O['enlarge y limits'] && !isNaN(+O['enlarge y limits']) ? +O['enlarge y limits'] : trois ? 0 : el;
  const dx = (x1 - x0) * elx || (x1 === x0 ? 0.5 : 0), dy = (bx && ax.sya ? Math.max(0.5, (y1 - y0) * ely) : (y1 - y0) * ely) || (y1 === y0 ? 0.5 : 0);
  x0 = v('xmin') ?? (bx && x0 === 0 ? 0 : x0 - dx); x1 = v('xmax') ?? x1 + dx; y0 = v('ymin') ?? (by && y0 === 0 ? 0 : y0 - dy); y1 = v('ymax') ?? y1 + dy;
  if (c.polaire) { x0 = y0 = -ax.R; x1 = y1 = ax.R; }
  const ix = (x0 > x1) !== (O['x dir'] === 'reverse'), iy = (y0 > y1) !== (O['y dir'] === 'reverse'); if (x0 > x1) [x0, x1] = [x1, x0]; if (y0 > y1) [y0, y1] = [y1, y0]; /* un axe peut décroître */
  if (!(x1 > x0) || !(y1 > y0)) throw new ErreurTikz('Bornes du repère incorrectes.');
  publie('xmin', 0, x0); publie('xmax', 0, x1); publie('ymin', 1, y0); publie('ymax', 1, y1);
  /* dimensions */
  const seul = 'scale only axis' in O, ech = v('scale') || 1, dim = (k, d) => ((O[k] ? it.lon(O[k], env) : d * PT) - (seul ? 0 : 45 * PT)) * ech;
  let W = Math.max(0.5, dim('width', 240)), H = Math.max(0.5, dim('height', 207)), sx = O.x ? it.lon(O.x, env) : W / (x1 - x0), sy = O.y ? it.lon(O.y, env) : H / (y1 - y0);
  if ('axis equal image' in O || c.polaire) { sx = sy = Math.min(sx, sy); } else if ('axis equal' in O) { const s = Math.min(sx, sy); if (sx > s) { const m = (x0 + x1) / 2, h = W / s / 2; x0 = m - h; x1 = m + h; } else { const m = (y0 + y1) / 2, h = H / s / 2; y0 = m - h; y1 = m + h; } sx = sy = s; }
  W = (x1 - x0) * sx; H = (y1 - y0) * sy;
  let o = [0, 0]; if (O.at) { const p = O.at.trim().replace(/^\(|\)$/g, ''); o = it.coord(it.lireCoord(p), e, env).p; o = ap(inv(e.m), o); }
  if (O.anchor && O.anchor !== 'south west') { const a = O.anchor; if (/east/.test(a)) o[0] -= W; else if (!/west/.test(a) && a !== 'left of south west') o[0] -= W / 2; if (/north/.test(a)) o[1] -= H; else if (!/south/.test(a)) o[1] -= H / 2; }
  const base = { ...e, m: comp(e.m, [1, 0, 0, 1, o[0], o[1]]), x: [1, 0], y: [0, 1], n: {} };
  const reconnues = () => { for (const k of Object.keys(O)) if (!lus.has(k) && !/^(?:compat|clip|scaled|minor|view|z|colorbar|colormap|unbounded|log |area|ybar|xbar|group|every |tick align|tick style|title style|label style|ticklabel style|.* (?:tick|label|ticklabel) style|axis line style|axis (?:line )?on top|max space between ticks|[xyz]minorticks|legend (?:pos|style|cell align)|mark|samples|domain|smooth)/.test(k)) it.ignores.add(`axis : ${k}`); };
  ax.z0 = z0; ax.z1 = z1;
  if (trois) { z0 = v('zmin') ?? z0; z1 = v('zmax') ?? z1; if (!isFinite(z0)) { z0 = 0; z1 = 1; } if (z1 === z0) { z0 -= 0.5; z1 += 0.5; } ax.z0 = z0; ax.z1 = z1; }
  ax.plat = trois && /^\{?\s*0\s*\}?\s*[{,]\s*90\s*\}?$/.test(String(O.view));
  if (trois && !ax.plat) { repere3(it, c, e, env, ax, { v, bornes: [x0, x1, y0, y1, z0, z1], base, W, H, reste: reconnues }); return; }
  if (ix) sx = -sx; if (iy) sy = -sy;
  const f = { ...base, m: comp(base.m, [1, 0, 0, 1, -(ix ? x1 : x0) * sx, -(iy ? y1 : y0) * sy]), x: [sx, 0], y: [0, sy] };
  Object.assign(ax, { x0, x1, y0, y1, sx, sy, W, H, f, base, phase: 2 });
  f.ax = ax;
  const dessus = 'axis on top' in O, cadre = () => (c.polaire ? polaire(it, ax, env, ax.R) : dessineAxes(it, ax, env));
  it.ecrisPoint('current axis', { p: ap(base.m, [W / 2, H / 2]), b: { w: W * it.k, h: H * it.k, f: 'rectangle' } });
  it.ecrisPoint('origin', { p: ap(f.m, [0, 0]), b: null });
  if (!dessus) cadre();
  /* seconde passe, découpée au bord du repère */
  const code = n => ['/.code', '/.append code'].map(q => O[n + q]).filter(z => z && z !== true).join(' ');
  const r = it.isole(() => { it.bloc(c.corps, f, env.enfant()); const z = code('before end axis'); if (z) it.bloc(suite(z), f, env.enfant()); });
  if (O.clip !== 'false' && !c.polaire) {
    const id = it.id(c), a = it.P(ap(base.m, [0, H])), m = 2.6;
    it.sortie.defs.push({ t: 'clipPath', id, a: { id }, e: [{ t: 'rect', a: { x: a[0] - m, y: a[1] - m, width: W * it.k + 2 * m, height: H * it.k + 2 * m } }] });
    if (r.g.length) it.ajoute('g', { 'clip-path': `url(#${id})` }, r.g);
    r.g = []; r.b = null;
  }
  it.verse(r);
  if (dessus) cadre();
  dessineLegende(it, ax, env);
  const apres = code('after end axis'); if (apres) it.bloc(suite(apres), f, env.enfant());
  reconnues();
}
/** \\begin{groupplot} : des repères rangés en tableau. */
export function reperes(it, c, e, env) {
  const O = Object.fromEntries(options(it.subst(c.o, env))), G = Object.fromEntries(options(O['group style'] === true ? '' : O['group style'] || '')), n = parseInt(G['group size'] || '1', 10) || 1, dx = G['horizontal sep'] ? it.lon(G['horizontal sep'], env) : 1, dy = G['vertical sep'] ? it.lon(G['vertical sep'], env) : 1, com = options(c.o).filter(([k]) => k !== 'group style').map(([k, x]) => (x === true ? k : `${k}={${x}}`)).join(','), bord = (k, i) => (G[k] && /edge/.test(G[k]) && i ? true : false);
  let x = 0, y = 0, bas = 0, haut = 0;
  c.l.forEach((a, i) => {
    const j = i % n; if (!j && i) { x = 0; y -= bas + dy; bas = 0; }
    const mt = Math.floor(i / n) < Math.ceil(c.l.length / n) - 1, plus = [bord('y descriptions at', j) || bord('yticklabels at', j) ? 'yticklabels=\\empty,ylabel={}' : '', (bord('x descriptions at', 1) || bord('xticklabels at', 1)) && mt ? 'xticklabels=\\empty,xlabel={}' : ''];
    /* le premier essai donne la taille du repère, le second le pose à sa place */
    const f = q => ({ ...a, o: [com, a.o, ...plus, q].filter(Boolean).join(',') }), t = a.taille && a.taille.o === c.o ? a.taille : (() => { it.isole(() => repere(it, f(''), e, env.enfant())); const q = it.lisPoint('current axis').b; return (a.taille = { o: c.o, w: q.w / it.k, h: q.h / it.k }); })();
    if (!i) haut = t.h; repere(it, f(`at={(${x}cm,${y + haut - t.h}cm)},anchor=south west`), e, env.enfant()); it.ecrisPoint(`group c${j + 1}r${Math.floor(i / n) + 1}`, it.lisPoint('current axis')); x += t.w + dx; bas = Math.max(bas, t.h);
  });
}

function collecte(it, L, e, env, ax) {
  for (const c of L) {
    if (c.c === 'courbe') ax.L.push(donnees(it, c, e, env, ax));
    else if (c.c === 'pour') it.pour(c, env, w => collecte(it, c.corps, e, w, ax));
    else if (c.c === 'def') it.ecrisVar(env, c.n, it.reduit(c.v, env));
    else if (c.c === 'calcul') { const v = compile(c.v)(env); it.ecrisVar(env, c.n, c.entier && typeof v === 'number' ? entier(v) : v); }
    else if (c.c === 'si') collecte(it, it.vrai(c, env) ? c.oui : c.non, e, env, ax);
    else if (c.c === 'scope') collecte(it, c.corps, e, env.enfant(), ax);
    else if (c.c === 'styles') it.definis(c.v, env);
  }
}
/** Points d'une courbe, en coordonnées du repère. */
function donnees(it, c, e, env, ax) {
  const every = env.lire('/every axis plot'), f = it.applique([ax.style, every, c.o].filter(Boolean).join(','), { ...e, s: { ...e.s }, n: {} }, env), n = f.n, g = c.g;
  if (c.trois) { const l = donnees3(it, c, env, ax, f); if (f.n.np) ax.noms[f.n.np] = l.P; return { ...l, barre: false }; }
  let P = [];
  const abscisses = d => {
    if (n.en) return it.deplie(liste(it.subst(n.en, env)).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env)));
    const [a, b] = coupe(n.dom || d, ':').map(z => compile(nu(z))(env)), N = Math.max(2, Math.min(4000, Math.round(n.ech_ || 101)));
    if (ax.lg && ax.lg[0] && a > 0) return Array.from({ length: N }, (_, i) => a * (b / a) ** (i / (N - 1))); /* pas réguliers sur l'axe logarithmique */
    return Array.from({ length: N }, (_, i) => a + ((b - a) * i) / (N - 1));
  };
  if (g.t === 'expr') { const y = compile(g.y), w = env.enfant(), X = abscisses(ax.O.domain && ax.O.domain !== true ? ax.O.domain : ax.polaire ? '0:360' : ax.lg[0] ? '0.1:10' : '-5:5'), v = n.vari || 'x'; it.compte(X.length); const f1 = x => { w.v[v] = x; const z = y(w); return isFinite(z) ? [x, z] : null; }, graine = it.pts.get('§alea'), P0 = X.map(f1), tire = it.pts.get('§alea') !== graine, Y = P0.filter(Boolean).map(p => p[1]), H = Math.max(...Y) - Math.min(...Y); P = n.en || n.marque || n.ybar || ax.lg[0] || ax.polaire || n['const plot'] || !(H > 0) || tire ? P0 : echantillonne(X, f1, [(coeurPret() ? 450 : 300) / (X.at(-1) - X[0]), (coeurPret() ? 330 : 220) / H], P0); } else if (g.t === 'param') { const X = compile(g.x), Y = compile(g.y), w = env.enfant(), T = abscisses('-5:5'), v = n.vari || 'x'; it.compte(T.length); P = T.map(t => { w.v[v] = t; if (v !== 't') w.v.t = t; const a = X(w), b = Y(w); return isFinite(a + b) ? [a, b] : null; }); } else if (g.t === 'points') P = g.l.map(q => { const p = [ax.sym ? ax.sym.indexOf(q[0].trim()) : compile(q[0])(env), ax.sya ? ax.sya.indexOf(q[1].trim()) : /^nan$/i.test(q[1]) ? NaN : compile(q[1])(env)]; if (q.err) p.err = q.err.map(z => compile(z)(env)); return isFinite(p[0] + p[1]) ? p : null; });
  for (const [k, i] of [['restrict x to domain', 0], ['restrict y to domain', 1]]) { const d = n[k] ?? ax.O[k]; if (d && d !== true) { const [a, b] = coupe(d, ':').map(z => compile(nu(z))(env)); P = P.map(p => (p && p[i] >= a && p[i] <= b ? p : null)); } }
  const X = 'xbar' in ax.O || 'xbar stacked' in ax.O || n.xbar, pile = 'ybar stacked' in ax.O || 'xbar stacked' in ax.O || (ax.O['stack plots'] && ax.O['stack plots'] !== 'false'), barre = g.t !== 'points' ? false : 'ybar interval' in ax.O || n['ybar interval'] ? 'i' : X ? 'x' : 'ybar' in ax.O || 'ybar stacked' in ax.O || n.ybar ? 'y' : false;
  let bas = null; if (pile) { const i = X || ax.O['stack plots'] === 'x' ? 0 : 1; bas = P.map(p => (p ? ax.pile.get(p[1 - i]) || 0 : 0)); P = P.map((p, j) => { if (!p) return p; const q = [...p]; q[i] += bas[j]; ax.pile.set(p[1 - i], q[i]); q.val = p[i]; return q; }); }
  if (barre && !pile) ax.barres++; else if (barre) ax.barres = 1;
  if (ax.nl) P = P.map(p => { const q = p && ax.nl(p); if (q && p.err) q.err = p.err; return q; });
  if (f.n.np) ax.noms[f.n.np] = P;
  return { P, barre, bas, rang: ax.barres - 1 };
}
export function courbe(it, c, e, env) {
  const ax = e.ax;
  if (!ax) throw new ErreurTikz('\\addplot doit être dans \\begin{axis} … \\end{axis}');
  if (ax.phase !== 2) return;
  const l = ax.L[ax.i], i = ax.i++, O = ax.O, every = env.lire('/every axis plot'), cyc = CYCLE[i % CYCLE.length];
  const defaut = c.o === '' || c.plus ? `${cyc[0]},mark=${c.g.t === 'points' ? cyc[1] : 'none'}` : '';
  const f = it.applique([ax.style, defaut, l.barre && !/fill|pattern/.test(c.o) ? `fill=${cyc[0]}!30` : '', every, c.o].filter(Boolean).join(','), { ...e, n: {}, s: { ...e.s } }, env), n = f.n, F = ax.f, T = p => ap(F.m, [p[0] * ax.sx, p[1] * ax.sy]);
  if (!f.s.trait) f.s.trait = f.s.col;
  if (l.nu) { ax.traces = ax.traces || []; ax.traces.push(f); it.envC = env; const t = ax.T3 || T, H = ax.prof || (() => 0); dessine3(it, l, c, f, env, ax, t, H); if (c.p) { const q = l.P.filter(Boolean).at(-1); if (q) { const C = new Chemin(it, { ...f, x: F.x, y: F.y, z: F.z, m: F.m }, env, 'path', t(q)); for (const op of c.p) if (op.op === 'noeud') C.noeudImmediat(op, env, null); C.termine(); } } return; }
  ax.traces = ax.traces || []; ax.traces.push(f);
  it.envC = env;
  if (c.g.t === 'entre') { entre(it, c.g.o, f, env, ax, T); return; }
  let P = l.P;
  if (l.barre) {
    const lb = n['bar width'] ?? O['bar width'], bw = lb && lb !== true ? it.lon(lb, env, PT) : 10 * PT, ds = n['bar shift'] ?? O['bar shift'], dec = ds && ds !== true ? it.lon(ds, env, PT) : (l.rang - (ax.barres - 1) / 2) * (bw + 2 * PT), S = [], val = 'nodes near coords' in O || n['nodes near coords'] !== undefined, boite = (a, b) => S.push({ p0: a, g: [{ p: [a[0], b[1]] }, { p: b }, { p: [b[0], a[1]] }, { p: a }], ferme: 1 }), etq = (p, o, z) => it.noeud({ tx: `$${it.nombre(z)}$`, p, f: { ...it.etatNoeud({ ...F, n: {} }, o + ',font=\\small', env) } }, env);
    if (l.barre === 'i') { P.forEach((p, i) => { const q = P[i + 1]; if (p && q) { boite(T([p[0], Math.max(0, ax.y0)]), T([q[0], p[1]])); if (val) etq(T([(p[0] + q[0]) / 2, p[1]]), 'above', p[1]); } }); it.trace(S, f, 'path'); return; }
    if (l.barre === 'x') { P.forEach((p, i) => { if (!p) return; const a = T([l.bas ? l.bas[i] : Math.max(0, ax.x0), p[1]]), b = T(p), y = a[1] - dec; boite([a[0], y - bw / 2], [b[0], y + bw / 2]); if (val) etq(l.bas ? [(a[0] + b[0]) / 2, y] : [b[0], y], l.bas ? 'inner sep=0pt' : 'right', p.val ?? p[0]); }); it.trace(S, f, 'path'); return; }
    if (l.bas) { P.forEach((p, i) => { if (!p) return; const a = T([p[0], l.bas[i]]), b = T(p); boite([a[0] - bw / 2, a[1]], [b[0] + bw / 2, b[1]]); if (val) etq([a[0], (a[1] + b[1]) / 2], 'inner sep=0pt', p.val); }); it.trace(S, f, 'path'); return; }
    for (const p of P) { if (!p) continue; const a = T([p[0], ax.lg[1] ? ax.y0 : Math.max(0, ax.y0)]), b = T(p), x = a[0] + dec; S.push({ p0: [x - bw / 2, a[1]], g: [{ p: [x - bw / 2, b[1]] }, { p: [x + bw / 2, b[1]] }, { p: [x + bw / 2, a[1]] }, { p: [x - bw / 2, a[1]] }], ferme: 1 }); if (val) etq([x, b[1]], 'above', p[1]); if (p.err) erreurs(it, [p], f, T, dec); }
    it.trace(S, f, 'path'); return;
  }
  if (n.quiver) { champ(it, l, f, env, T); return; }
  /* coupure aux asymptotes : deux points successifs hors du cadre, de part et d'autre */
  const Q = []; P.forEach((p, k) => { const a = P[k - 1]; if (p && a && ((a[1] > ax.y1 && p[1] < ax.y0) || (a[1] < ax.y0 && p[1] > ax.y1))) Q.push(null); Q.push(p); });
  const h = (ax.y1 - ax.y0) * 3, V = Q.map(p => p && T([p[0], Math.max(ax.y0 - h, Math.min(ax.y1 + h, p[1]))]));
  const C = new Chemin(it, { ...f, x: F.x, y: F.y, m: F.m }, env, 'path');
  C.courbePoints(V, n, false, coeurPret() && (c.g.t === 'expr' || c.g.t === 'param') && !n.en && !(n.marque && n.marque !== 'none') && !n['const plot'] && !n.ybar && V.length >= 20);
  const ok = V.filter(Boolean); if ('error bars/.cd' in n || 'error bars/.cd' in O) erreurs(it, P.filter(Boolean), f, T, 0);
  if ((n['nodes near coords'] !== undefined || 'nodes near coords' in O) && c.g.t === 'points') P.forEach(p => { if (p) it.noeud({ tx: `$${it.nombre(p[1])}$`, p: T(p), f: it.etatNoeud({ ...F, n: {} }, 'above=1pt,font=\\small', env) }, env); });
  if (c.suite === 'ferme' && ok.length && l.bas) { for (let i = P.length - 1; i >= 0; i--) if (P[i]) C.seg({ p: T([P[i][0], l.bas[i]]) }); C.sp.ferme = 1; } else if (c.suite === 'ferme' && ok.length && ax.polaire) C.sp.ferme = 1; else if (c.suite === 'ferme' && ok.length) { const a = P.find(Boolean), b = [...P].reverse().find(Boolean), y = Math.max(ax.y0, Math.min(ax.y1, 0)); C.seg({ p: T([b[0], y]) }); C.seg({ p: T([a[0], y]) }); C.sp.ferme = 1; }
  if (n.marque && n.marque !== 'none') C.marquage = [ok, n, f];
  if (ok.length) { const M = metre(ok); C.f = t => M.en(t * M.total).p; }
  if (c.p) { for (const op of c.p) if (op.op === 'noeud') C.noeudImmediat(op, env, 1); }
  C.termine();
}
/** Barres d'erreur : « +- (dx,dy) » ou valeur fixe. */
function erreurs(it, P, f, T, dec) {
  const n = f.n, S = [], h = 3 * it.px / it.k, v = (k, p, i) => { if (n[`${k} dir`] === undefined || n[`${k} dir`] === 'none') return 0; const x = n[`${k} fixed`], r = n[`${k} fixed relative`]; return x !== undefined ? it.num(x, it.envC) : r !== undefined ? Math.abs(p[i]) * it.num(r, it.envC) : p.err ? p.err[i] || 0 : 0; };
  for (const p of P) for (const [k, i] of [['x', 0], ['y', 1]]) { const d = v(k, p, i); if (!d) continue; const s = n[`${k} dir`], q = [...p], r = [...p]; if (s !== 'plus') q[i] -= d; if (s !== 'minus') r[i] += d; const A = T(q), B = T(r), z = i ? [h, 0] : [0, h]; A[0] += dec; B[0] += dec; S.push({ p0: A, g: [{ p: B }] }, ...[A, B].map(c => ({ p0: [c[0] - z[0], c[1] - z[1]], g: [{ p: [c[0] + z[0], c[1] + z[1]] }] }))); }
  const g = { ...f, n: {}, s: { ...f.s, trait: f.s.trait && f.s.trait !== 'none' ? f.s.trait : f.s.col, fond: null, fl: null } }, st = n['error bar style'];
  if (S.length) it.trace(S, st && st !== true ? it.applique(st, g, it.envC) : g, 'draw');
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
export const relaxe = (it, c, e, env) => { /* rel axis cs, axis description cs */ const a = e.ax; if (!a) throw new ErreurTikz('axis description cs hors d’un repère'); return ap(a.base.m, [compile(c.x)(env) * a.W, compile(c.y)(env) * a.H]); };

export { pasRond };

function dessineAxes(it, ax, env) {
  const { O, x0, x1, y0, y1, W, H, base } = ax, G = (a, b) => ({ p0: ap(base.m, a), g: [{ p: ap(base.m, b) }] }), etat = o => it.applique(o, { ...base, s: { ...base.s } }, env);
  const mode = a => O[`axis ${a} line*`] || O[`axis ${a} line`] || O['axis lines*'] || O['axis lines'] || 'box', mx = mode('x'), my = mode('y'), cache = 'hide axis' in O || mx === 'none' && my === 'none' || 'hide x axis' in O && 'hide y axis' in O, milieu = m => m === 'middle' || m === 'center';
  const X = x => (x - (ax.sx < 0 ? x1 : x0)) * ax.sx, Y = y => (y - (ax.sy < 0 ? y1 : y0)) * ax.sy, py = milieu(mx) && !ax.lg[1] ? Y(Math.max(y0, Math.min(y1, 0))) : mx === 'top' ? H : 0, px = milieu(my) && !ax.lg[0] ? X(Math.max(x0, Math.min(x1, 0))) : my === 'right' ? W : 0;
  /* Un style propre à un axe suit celui des deux : « ticklabel style », puis « xticklabel style ». Une place `at` se calcule ici. */
  const reglage = (...K) => K.map(k => O[k]).filter(z => z && z !== true).map(z => ',' + String(z).replace(/(?:^|,)\s*(?:at\s*=\s*(?:\{[^{}]*\}|\([^)]*\))|sloped like [xyz] axis|near ticklabel)\s*(?=,|$)/g, '')).join('');
  const sousAxe = k => (k === 'x' ? mx : my) === 'none' || `hide ${k} axis` in O, muetG = k => O[`${k}majorticks`] === 'false' || /draw\s*=\s*none/.test(reglage('tick style', `${k}tick style`)) || O.tickwidth === '0pt' || O['major tick length'] === '0pt';
  const grad = (k, a, b, L) => {
    if (sousAxe(k) || O[`${k}majorticks`] === 'false') return [];
    const s = O[`${k}tick`]; if (s === '\\empty' || s === '' || O.ticks === 'none') return [];
    if (s === 'data') return [...new Set(ax.L.flatMap(l => l.P.filter(Boolean).map(p => p[k === 'x' ? 0 : 1])))];
    const lk = ax.lg[k === 'x' ? 0 : 1];
    if (s && s !== true) return it.deplie(liste(s).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env))).map(z => (lk ? Math.log10(z) : z));
    if (k === 'x' && ax.sym) return ax.sym.map((_, i) => i);
    if (k === 'y' && ax.sya) return ax.sya.map((_, i) => i);
    if (lk) { const p = Math.max(1, Math.ceil((b - a) / Math.max(2, L / (30 * PT)))), R = []; for (let i = Math.ceil(a - 1e-6); i <= b + 1e-6 && R.length < 200; i++) if (i % p === 0) R.push(i); if (R.length < 2) { const D = []; for (let i = Math.floor(a); i <= Math.ceil(b); i++) for (const m of [1, 2, 5]) { const z = Math.log10(m * 10 ** i); if (z >= a - 1e-9 && z <= b + 1e-9) D.push(z); } return D; } return R; }
    let d = O[`${k}tick distance`] ? compile(O[`${k}tick distance`])(env) : pasProche(b - a, L / ((parseFloat(O['max space between ticks']) || 35) * PT)); const R = [];
    // Des nombres longs demandent plus d'écart ; de haut en bas, une ligne suffit.
    const place = p => (k === 'x' ? 4.8 * largeurNombres(a, b, p) + 7 : 12) * it.px / it.k; if (!O[`${k}tick distance`] && !O[`${k}ticklabels`] && !O[`${k}ticklabel`]) for (let i = 0; i < 40 && d * L / (b - a) < place(d); i++) d = pasRond(d * 1.5, 1);
    for (let i = Math.ceil(a / d - 1e-6); i * d <= b + d * 1e-6 && R.length < 200; i++) R.push(+(i * d).toPrecision(12)); return R;
  };
  const tx = grad('x', x0, x1, W).filter(x => x >= x0 - 1e-9 && x <= x1 + 1e-9), ty = grad('y', y0, y1, H).filter(y => y >= y0 - 1e-9 && y <= y1 + 1e-9);
  /* entre deux graduations : n petites, pour les deux axes ou pour un seul */
  const entreDeux = (k, T, a, b) => { const n = +(O[`minor ${k} tick num`] ?? O['minor tick num']) || 0, d = T.length > 1 ? T[1] - T[0] : 0, R = []; if (!n || !d || ax.lg[k === 'x' ? 0 : 1]) return R; for (let i = -n; T[0] + (i * d) / (n + 1) <= b + 1e-9 && R.length < 1000; i++) { const z = T[0] + (i * d) / (n + 1); if (i % (n + 1) && z >= a - 1e-9) R.push(z); } return R; };
  const px_ = entreDeux('x', tx, x0, x1), py_ = entreDeux('y', ty, y0, y1);
  const gm = O.grid || (O.xmajorgrids ? 'x' : '') + (O.ymajorgrids ? 'y' : '');
  if (gm && gm !== 'none') {
    const gs = O['grid style'] && O['grid style'] !== true ? O['grid style'] : 'gray!36', L = [], l = [];
    const fins = (a, b) => { const R = []; for (let i = Math.floor(a); i <= b; i++) for (let m = 2; m < 10; m++) { const z = i + Math.log10(m); if (z > a && z < b) R.push(z); } return R; };
    if ((gm === 'both' || gm === 'minor') && (ax.lg[0] || ax.lg[1])) { if (ax.lg[0]) fins(x0, x1).forEach(z => l.push(G([X(z), 0], [X(z), H]))); if (ax.lg[1]) fins(y0, y1).forEach(z => l.push(G([0, Y(z)], [W, Y(z)]))); it.trace(l, etat('gray!18,very thin'), 'draw'); }
    if ((gm === 'both' || gm === 'minor') && (px_.length || py_.length)) { px_.forEach(z => l.push(G([X(z), 0], [X(z), H]))); py_.forEach(z => l.push(G([0, Y(z)], [W, Y(z)]))); it.trace(l, etat('gray!18,very thin'), 'draw'); }
    if (gm !== 'minor') { if (gm !== 'y') tx.forEach(x => L.push(G([X(x), 0], [X(x), H]))); if (gm !== 'x') ty.forEach(y => L.push(G([0, Y(y)], [W, Y(y)]))); it.trace(L, etat('very thin,' + gs), 'draw'); }
  }
  it.etend(...it.P(ap(base.m, [0, H])), ...it.P(ap(base.m, [W, 0])));
  const N = (p, o, t) => t && it.noeud({ tx: t, p: ap(base.m, p), f: it.etatNoeud(base, o, env) }, env);
  /* Un nombre d'axe reste en face de son trait, comme ceux de \repere. */
  const Ng = (nom, p, o, t) => { const n = it.sortie.et.length; N(p, o, t); for (const l of it.sortie.et.slice(n)) { l.repere = nom; l.mv = 0; } };
  const lab = (k, z, i) => { const L = O[`${k}ticklabels`]; if (L === '\\empty' || L === '') return ''; if (L && L !== true) { const q = coupe(L, ',').map(nu); return q[i] === undefined ? '' : it.texte(q[i], env); } if (k === 'x' && ax.sym) return ax.sym[z]; if (k === 'y' && ax.sya) return ax.sya[z]; const F = O[`${k}ticklabel`], lk = ax.lg[k === 'x' ? 0 : 1]; if (F === '\\empty' || F === '') return ''; if (F && F !== true) { const w = env.enfant(); w.v.tick = lk ? 10 ** z : +z.toPrecision(12); return it.texte(F, w); } if (lk) return Math.abs(z - Math.round(z)) < 1e-9 && !('log ticks with fixed point' in O) ? `$10^{${Math.round(z)}}$` : `$${it.nombre(10 ** z, 4)}$`; return `$${it.nombre(z, 4)}$`; };
  if (!cache) {
    const st = O['axis line style'] && O['axis line style'] !== true ? O['axis line style'] : '', sans = k => (O[`axis ${k} line*`] || O['axis lines*'] ? '-' : '->'), propre = k => reglage(`${k} axis line style`);
    if (mx === 'box' && my === 'box') it.trace([{ p0: ap(base.m, [0, 0]), g: [[W, 0], [W, H], [0, H], [0, 0]].map(p => ({ p: ap(base.m, p) })), ferme: 1 }], etat('line width=.4pt,' + st), 'draw');
    else {
      /* un seul axe « box » : ses deux côtés restent tracés */
      if (!sousAxe('x')) mx === 'box' ? it.trace([G([0, 0], [W, 0]), G([0, H], [W, H])], etat('line width=.4pt,' + st + propre('x')), 'draw') : it.trace([G([0, py], [W, py])], etat(sans('x') + ',semithick,' + st + propre('x')), 'draw');
      if (!sousAxe('y')) my === 'box' ? it.trace([G([0, 0], [0, H]), G([W, 0], [W, H])], etat('line width=.4pt,' + st + propre('y')), 'draw') : it.trace([G([px, 0], [px, H])], etat(sans('y') + ',semithick,' + st + propre('y')), 'draw');
    }
    const d = Math.min(0.25, (parseFloat(O['major tick length'] ?? O.tickwidth) || 0) * PT) || 0.075, croix = milieu(mx) && milieu(my), M = [];
    const dehors = k => ({ outside: 1, center: 2 }[O[`${k}tick align`] || O['tick align']] || 0), chiffres = k => reglage('ticklabel style', 'tick label style', `${k}ticklabel style`, `${k} tick label style`);
    const loin = (z, L) => z > L - 0.12;
    tx.forEach((x, i) => { if (croix && !ax.lg[0] && Math.abs(x) < 1e-9 && x0 < 0) return; if (mx !== 'box' && loin(X(x), W)) return; if (!muetG('x') && !ax.sym) M.push(G([X(x), py - (milieu(mx) || dehors('x') ? d : 0)], [X(x), py + (dehors('x') === 1 ? 0 : d)])); Ng(`x:${x}`, [X(x), py], (mx === 'top' ? 'above' : 'below') + `=${dehors('x') ? 2.5 : 1}pt,inner sep=2.5pt,font=\\small` + chiffres('x'), lab('x', x, i)); });
    ty.forEach((y, i) => { if (croix && !ax.lg[1] && Math.abs(y) < 1e-9 && y0 < 0) return; if (my !== 'box' && loin(Y(y), H)) return; if (!muetG('y')) M.push(G([px - (milieu(my) || dehors('y') ? d : 0), Y(y)], [px + (dehors('y') === 1 ? 0 : d), Y(y)])); Ng(`y:${y}`, [px, Y(y)], (my === 'right' ? 'right' : 'left') + `=${dehors('y') ? 2.5 : 1}pt,inner sep=2.5pt,font=\\small` + chiffres('y'), lab('y', y, i)); });
    const bref = d * 0.62; /* les petites graduations, sans nombre */
    if (!muetG('x')) px_.forEach(x => { if (mx === 'box' || !loin(X(x), W)) M.push(G([X(x), py - (milieu(mx) || dehors('x') ? bref : 0)], [X(x), py + (dehors('x') === 1 ? 0 : bref)])); });
    if (!muetG('y')) py_.forEach(y => { if (my === 'box' || !loin(Y(y), H)) M.push(G([px - (milieu(my) || dehors('y') ? bref : 0), Y(y)], [px + (dehors('y') === 1 ? 0 : bref), Y(y)])); });
    /* extra x ticks, extra y ticks : une valeur remarquable, avec sa ligne au besoin */
    for (const k of ['x', 'y']) { const s = O[`extra ${k} ticks`]; if (!s || s === true) continue; const T = it.deplie(liste(it.subst(s, env)).l, env).map(z => (typeof z === 'number' ? z : compile(z)(env))), L = O[`extra ${k} tick labels`], N1 = L && L !== true ? coupe(L, ',').map(nu) : null, st = O[`extra ${k} tick style`], lig = st && st !== true && /grid/.test(st); T.forEach((t, i) => { const z = ax.lg[k === 'x' ? 0 : 1] ? Math.log10(t) : t, x = k === 'x', a = x ? X(z) : px, b = x ? py : Y(z), tx = N1 ? it.texte(N1[i] ?? '', env) : `$${it.nombre(t, 4)}$`; if (x ? z < x0 || z > x1 : z < y0 || z > y1) return; if (lig) it.trace([x ? G([a, 0], [a, H]) : G([0, b], [W, b])], etat('gray!70,densely dashed'), 'draw'); M.push(x ? G([a, b - d], [a, b + d]) : G([a - d, b], [a + d, b])); N([a, b], (x ? 'below' : 'left') + '=1pt,inner sep=2.5pt,font=\\small', tx); }); }
    if (M.length) it.trace(M, etat('line width=.4pt'), 'draw');
    const T = k => (O[k] && O[k] !== true ? it.texte(O[k], env) : '');
    if (T('xlabel')) milieu(mx) || mx === 'bottom' ? N([W, py], 'above left=1pt,inner sep=2pt' + reglage('label style', 'xlabel style', 'x label style'), T('xlabel')) : N([W / 2, 0], 'below=16pt' + reglage('label style', 'xlabel style', 'x label style'), T('xlabel'));
    if (T('ylabel')) milieu(my) || my === 'left' ? N([px, H], 'below right=1pt,inner sep=2pt' + reglage('label style', 'ylabel style', 'y label style'), T('ylabel')) : N([0, H / 2], 'rotate=90,above=20pt' + reglage('label style', 'ylabel style', 'y label style'), T('ylabel'));
  }
  if (O.title && O.title !== true) N([W / 2, H], 'above=4pt' + reglage('title style'), it.texte(O.title, env));
}
function dessineLegende(it, ax, env) {
  const T = ax.legendes, F = ax.traces || []; if (!T.length) return;
  const k = it.k, u = it.px, M = T.map(t => it.mesure(t, { taille: it.police * 0.91 })), lg = 18 * u, w = Math.max(...M.map(m => m.w)) + lg + 14 * u, hl = Math.max(...M.map(m => m.h)) + 2 * u, h = hl * T.length + 6 * u, pos = (ax.O['legend pos'] || 'north east').replace('outer ', ''), W = ax.W * k, H = ax.H * k, m = 7 * u, ext = /outer/.test(ax.O['legend pos'] || '');
  const x = ext ? W + m : /west/.test(pos) ? m : /east/.test(pos) ? W - w - m : (W - w) / 2, y = /north/.test(pos) ? H - m : /south/.test(pos) ? h + m : (H + h) / 2, P = (a, b) => ap(ax.base.m, [(x + a) / k, (y - b) / k]);
  const bord = it.applique('fill=white,draw=gray!60,line width=.4pt' + (ax.O['legend style'] && ax.O['legend style'] !== true ? ',' + ax.O['legend style'].replace(/at=\{[^}]*\},?/, '') : ''), { ...ax.base, s: { ...ax.base.s } }, env);
  it.trace([{ p0: P(0, 0), g: [P(w, 0), P(w, h), P(0, h), P(0, 0)].map(p => ({ p })), ferme: 1 }], bord, 'path');
  // Le cadre blanc couvre les graduations qu'il rencontre, comme à l'impression.
  const [g, d] = [P(0, 0), P(w, h)].map(p => [p[0] * k, -p[1] * k]), dans = (v, a, b) => v > Math.min(a, b) && v < Math.max(a, b);
  it.sortie.et.forEach(l => { if (dans(l.x, g[0], d[0]) && dans(l.y, g[1], d[1])) l.op = 0; });
  T.forEach((t, i) => { const f = F[i]; const yl = 3 * u + hl * (i + 0.5); if (f) { if (f.s.fond) it.trace([{ p0: P(6 * u, yl - 3 * u), g: [P(6 * u + lg * 0.7, yl - 3 * u), P(6 * u + lg * 0.7, yl + 3 * u), P(6 * u, yl + 3 * u)].map(p => ({ p })), ferme: 1 }], { ...f, n: {} }, 'path'); else it.trace([{ p0: P(6 * u, yl), g: [{ p: P(6 * u + lg, yl) }] }], { ...f, n: {}, s: { ...f.s, fl: null, fond: null } }, 'path'); }
    it.noeud({ fixe: true, tx: t, p: P(lg + 9 * u, yl), f: it.etatNoeud(ax.base, 'anchor=west,inner sep=0pt,font=\\small', env) }, env); });
}
