/* Ce qui complète le tronc commun : contours svg.path, systèmes de Lindenmayer,
   délimiteurs de matrices, et les courbes de tkz-fct. */
import { compile, ErreurTikz, DEG } from './expression.js';
import { options, coupe, nu, gnuplot } from './lecture.js';

const f2 = x => Math.round(x * 100) / 100, N = x => String(+(+x).toFixed(5));

/** Données d'un attribut « d » de SVG → sous-chemins (en points, y vers le haut comme dans TikZ). */
export function contourSvg(d) {
  const J = d.match(/[MmLlHhVvCcSsQqTtZz]|-?(?:\d+\.?\d*|\.\d+)(?:[eE][-+]?\d+)?/g) || [], S = [];
  let i = 0, c = '', p = [0, 0], q = null, prec = null; const n = () => +J[i++], point = r => { const x = n(), y = n(); return r ? [p[0] + x, p[1] + y] : [x, y]; };
  const quad = (a, b) => ({ c1: [p[0] + (a[0] - p[0]) * 2 / 3, p[1] + (a[1] - p[1]) * 2 / 3], c2: [b[0] + (a[0] - b[0]) * 2 / 3, b[1] + (a[1] - b[1]) * 2 / 3], p: b }), pose = z => { if (!q) S.push((q = { p0: p, g: [] })); q.g.push(z); p = z.p; };
  while (i < J.length) {
    if (/[A-Za-z]/.test(J[i])) c = J[i++]; else if (c === 'M') c = 'L'; else if (c === 'm') c = 'l';
    const r = c === c.toLowerCase(), C = c.toUpperCase();
    if (C === 'M') { p = point(r); S.push((q = { p0: p, g: [] })); prec = null; continue; }
    if (C === 'Z') { if (q) { q.g.push({ p: q.p0 }); q.ferme = 1; p = q.p0; } q = null; c = ''; prec = null; if (i < J.length && !/[A-Za-z]/.test(J[i])) throw new ErreurTikz('Contour svg illisible.'); continue; }
    if (C === 'L') { pose({ p: point(r) }); prec = null; } else if (C === 'H') { const x = n(); pose({ p: [r ? p[0] + x : x, p[1]] }); prec = null; } else if (C === 'V') { const y = n(); pose({ p: [p[0], r ? p[1] + y : y] }); prec = null; } else if (C === 'C') { const a = point(r), b = point(r), z = point(r); pose({ c1: a, c2: b, p: z }); prec = b; } else if (C === 'S') { const a = prec ? [2 * p[0] - prec[0], 2 * p[1] - prec[1]] : p, b = point(r), z = point(r); pose({ c1: a, c2: b, p: z }); prec = b; } else if (C === 'Q') { const a = point(r), z = point(r); pose(quad(a, z)); prec = a; } else if (C === 'T') { const a = prec ? [2 * p[0] - prec[0], 2 * p[1] - prec[1]] : p, z = point(r); pose(quad(a, z)); prec = a; } else throw new ErreurTikz('Contour svg illisible.');
    if (!isFinite(p[0] + p[1])) throw new ErreurTikz('Contour svg incomplet.');
  }
  return S;
}

/** l-system={rule set={F -> F-F++F-F}, axiom=F, step=3pt, order=3, angle=60} : lignes brisées, en cm. */
export function lindenmayer(it, brut, env) {
  const O = Object.fromEntries(options(it.subst(brut, env))), R = {}, D = Object.keys(O).map(k => env.lire('§systeme ' + k)).find(Boolean); if (D) O['rule set'] = [...D.matchAll(/\\rule\s*\{([^{}]*)\}/g)].map(m => m[1]).join(',');
  const trait = new Set('F'), saut = new Set('f'); if (D) for (const [, c, a] of D.matchAll(/\\symbol\s*\{(.)\}\s*\{([^{}]*)\}/g)) (/drawforward/.test(a) ? trait : /moveforward/.test(a) ? saut : new Set()).add(c); const v = (k, d) => (O[k] === undefined ? d : compile(O[k])(env));
  for (const r of coupe(O['rule set'] || '', ',')) { const m = /^\s*(\S)\s*->\s*([\s\S]*)$/.exec(r); if (m) R[m[1]] = m[2].replace(/\s/g, ''); }
  let s = (O.axiom || 'F').trim(); const n = Math.round(v('order', 3));
  for (let i = 0; i < n; i++) { let t = ''; for (const c of s) t += R[c] ?? c; s = t; if (s.length > 90000) throw new ErreurTikz('l-system trop long : réduisez « order ».'); }
  it.compte(s.length);
  const pas = O.step ? it.lon(O.step, env, 0.0351460) : 0.17573, g = v('left angle', v('angle', 90)), d = v('right angle', v('angle', 90)); let p = [0, 0], a = v('initial angle', 0), L = [p]; const T = [L], pile = [];
  for (const c of s) {
    if (trait.has(c) || saut.has(c)) { p = [p[0] + pas * Math.cos(a * DEG), p[1] + pas * Math.sin(a * DEG)]; if (trait.has(c)) L.push(p); else T.push((L = [p])); } else if (c === '+') a += g; else if (c === '-') a -= d; else if (c === '[') pile.push([p, a]); else if (c === ']' && pile.length) { [p, a] = pile.pop(); T.push((L = [p])); }
  }
  return T.filter(l => l.length > 1);
}

/** Parenthèse, crochet, accolade ou barre à la hauteur d'une matrice. cote : -1 à gauche, 1 à droite. */
export function delimiteur(it, z, x, y0, y1, cote, c) {
  const u = it.px, h = y1 - y0, w = 4.2 * u * cote, X = x + 1.5 * u * cote, m = (y0 + y1) / 2, r = Math.min(7 * u, h / 4), P = (...q) => q.map(f2).join(' '), s = z.replace(/\\[lr]brace/, '{').replace(/\\[lr]paren/, '(').replace(/\\[lr]brack/, '[').replace(/\\l?r?vert/, '|').replace(/\\[lr]?Vert|\\\|/, '‖').replace('\\', '').trim();
  let d; if (s === '.') return;
  if (s === '(' || s === ')') d = `M${P(X, y0)}C${P(X + w, y0 + h * 0.28)} ${P(X + w, y1 - h * 0.28)} ${P(X, y1)}`; else if (s === '[' || s === ']') d = `M${P(X, y0)}H${f2(X + w * 0.8)}V${f2(y1)}H${f2(X)}`; else if (s === '{' || s === '}') { const a = X + w * 0.55, b = X + w * 1.15; d = `M${P(X, y0)}C${P(a, y0)} ${P(a, y0)} ${P(a, y0 + r)}V${f2(m - r)}C${P(a, m)} ${P(a, m)} ${P(b, m)}C${P(a, m)} ${P(a, m)} ${P(a, m + r)}V${f2(y1 - r)}C${P(a, y1)} ${P(a, y1)} ${P(X, y1)}`; } else if (s === '|') d = `M${P(X, y0)}V${f2(y1)}`; else if (s === '‖') d = `M${P(X, y0)}V${f2(y1)}M${P(X + 2.6 * u * cote, y0)}V${f2(y1)}`; else { const q = s === 'langle' || s === '<' || s === 'rangle' || s === '>'; d = q ? `M${P(X, y0)}L${P(X + w, m)}L${P(X, y1)}` : `M${P(X, y0)}V${f2(y1)}`; }
  it.ajoute('path', { d, fill: 'none', stroke: c, 'stroke-width': f2(0.75 * u), 'stroke-linecap': 'round', 'stroke-linejoin': 'round' });
  it.etend(Math.min(X, X + w * 1.2) - u, y0, Math.max(X, X + w * 1.2) + u, y1);
}

/* ---------- tkz-fct : repère et courbes ---------- */
const FCT = new Set(['tkzInit', 'tkzGrid', 'tkzAxeXY', 'tkzAxeX', 'tkzAxeY', 'tkzDrawX', 'tkzDrawY', 'tkzDrawXY', 'tkzLabelX', 'tkzLabelY', 'tkzFct', 'tkzDefPointByFct', 'tkzDrawTangentLine', 'tkzDrawArea', 'tkzArea', 'tkzClip', 'tkzText', 'tkzRep', 'tkzHLine', 'tkzVLine']);
/** Code TikZ d'une commande de tkz-fct ; null si la commande n'en est pas une. */
export function tkzFonctions(it, c, env) {
  const nom = c.n; if (!FCT.has(nom)) return null;
  const A = c.a, etat = env.lire('§fct'); if (!etat && !/^tkz(?:Init|Fct|Grid|Axe|DrawX|DrawY|Rep|HLine|VLine)/.test(nom)) return null; /* tkzClip, tkzText… restent à tkz-euclide */
  const o = options(it.subst((A.find(a => a[0] === '[') || ['', ''])[1], env)), O = Object.fromEntries(o), v = (k, d) => (O[k] === undefined || O[k] === true ? d : compile(O[k])(env)), E = etat || { a: 0, b: 10, c: 0, d: 10, px: 1, py: 1, f: [] }, reste = L => o.filter(([k]) => !L.includes(k)).map(([k, x]) => (x === true ? k : `${k}={${x}}`)).join(','), arg = z => (A.find(a => a[0] === z) || [])[1];
  if (nom === 'tkzInit') { it.ecrisVar(env, '§fct', { a: v('xmin', 0), b: v('xmax', 10), c: v('ymin', 0), d: v('ymax', 10), px: v('xstep', 1), py: v('ystep', 1), f: [] }); return ''; }
  const x0 = E.a / E.px, x1 = E.b / E.px, y0 = E.c / E.py, y1 = E.d / E.py, X = x => N(x / E.px), Y = y => N(y / E.py), S = reste([]);
  const axeX = `\\draw[->,semithick] (${N(x0)},0) -- (${N(x1 + 0.35)},0) node[right=1pt] {$x$};`, axeY = `\\draw[->,semithick] (0,${N(y0)}) -- (0,${N(y1 + 0.35)}) node[above=1pt] {$y$};`;
  const gradX = `\\foreach \\mti in {${suite(Math.ceil(x0), Math.floor(x1))}} {\\pgfmathsetmacro{\\mtv}{\\mti*${E.px}} \\draw (\\mti,.06) -- (\\mti,-.06) node[below=1pt] {\\small$\\pgfmathprintnumber{\\mtv}$};}`, gradY = `\\foreach \\mti in {${suite(Math.ceil(y0), Math.floor(y1))}} {\\pgfmathsetmacro{\\mtv}{\\mti*${E.py}} \\draw (.06,\\mti) -- (-.06,\\mti) node[left=1pt] {\\small$\\pgfmathprintnumber{\\mtv}$};}`;
  switch (nom) {
    case 'tkzGrid': return `\\draw[gray!30,very thin${S && !/^sub/.test(S) ? ',' + reste(['sub', 'subxstep', 'subystep']) : ''}] (${N(x0)},${N(y0)}) grid (${N(x1)},${N(y1)});`;
    case 'tkzAxeXY': return [axeX, axeY, gradX, gradY].join('\n');
    case 'tkzAxeX': return axeX + gradX; case 'tkzAxeY': return axeY + gradY;
    case 'tkzDrawX': return axeX; case 'tkzDrawY': return axeY; case 'tkzDrawXY': return axeX + axeY;
    case 'tkzLabelX': return gradX; case 'tkzLabelY': return gradY;
    case 'tkzRep': return `\\draw[->,very thick] (0,0) -- (1,0) node[midway,below] {$\\vec{\\imath}$}; \\draw[->,very thick] (0,0) -- (0,1) node[midway,left] {$\\vec{\\jmath}$};`;
    case 'tkzHLine': return `\\draw[${S}] (${N(x0)},${Y(it.num(nu(arg('{')), env))}) -- (${N(x1)},${Y(it.num(nu(arg('{')), env))});`;
    case 'tkzVLine': return `\\draw[${S}] (${X(it.num(nu(arg('{')), env))},${N(y0)}) -- (${X(it.num(nu(arg('{')), env))},${N(y1)});`;
    case 'tkzText': return `\\node[${S}] at (${arg('(')}) {${arg('{')}};`;
    case 'tkzClip': return `\\clip (${N(x0)},${N(y0)}) rectangle (${N(x1)},${N(y1)});`;
    default:
  }
  const der = E.f.at(-1), val = (f, x) => compile(`(${f.replace(/\\mtx/g, `(${N(x)})`)})/${E.py}`)(env);
  if (nom === 'tkzFct') {
    const f = gnuplot(it.subst(arg('{') || '', env).trim()); it.ecrisVar(env, '§fct', { ...E, f: [...E.f, f] });
    const [a, b] = coupe(O.domain && O.domain !== true ? O.domain : `${E.a}:${E.b}`, ':').map(z => compile(nu(z))(env)), n = Math.min(600, v('samples', 200));
    /* la courbe s'arrête au bord du repère */
    return `\\begin{scope}\\clip (${N(x0)},${N(y0)}) rectangle (${N(x1)},${N(y1)});\\draw[thick,${reste(['domain', 'samples', 'id'])}] plot[domain=${N(a)}:${N(b)},samples=${n},variable=\\mtx] ({\\mtx/${E.px}},{(${f})/${E.py}});\\end{scope}`;
  }
  if (!der) throw new ErreurTikz(`\\${nom} : tracez d’abord une courbe avec \\tkzFct.`);
  if (nom === 'tkzDefPointByFct') { const x = it.num(arg('('), env), y = val(der, x); return `\\coordinate (${O.with || 'tkzPointResult'}) at (${X(x)},${N(y)});\\coordinate (tkzFirstPointResult) at (${X(x)},${N(y)});${'draw' in O ? `\\fill (${X(x)},${N(y)}) circle (1.6pt);` : ''}`; }
  if (nom === 'tkzDrawTangentLine') { const x = it.num(arg('('), env), h = 1e-4, m = (val(der, x + h) - val(der, x - h)) / (2 * h) * E.px, y = val(der, x), g = v('kl', 1), d = v('kr', 1), z = 1 / Math.hypot(1, m), X0 = x / E.px; return `\\draw[<->,semithick,${reste(['kl', 'kr', 'draw'])}] (${N(X0 - g * z)},${N(y - g * z * m)}) -- (${N(X0 + d * z)},${N(y + d * z * m)});${'draw' in O ? `\\fill (${N(X0)},${N(y)}) circle (1.6pt);` : ''}`; }
  /* tkzDrawArea, tkzArea : aire entre la courbe et l'axe */
  const [a, b] = coupe(O.domain && O.domain !== true ? O.domain : `${E.a}:${E.b}`, ':').map(z => compile(nu(z))(env));
  const teinte = typeof O.color === 'string' && !/fill|pattern/.test(S) ? `fill={${O.color}},` : /fill|pattern/.test(S) ? '' : 'fill=blue!30,fill opacity=.5,'; // « color= » est la couleur de l'aire
  return `\\path[${teinte}${reste(['domain', 'color'])}] (${X(a)},0) -- plot[domain=${N(a)}:${N(b)},samples=120,variable=\\mtx] ({\\mtx/${E.px}},{(${der})/${E.py}}) -- (${X(b)},0) -- cycle;`;
}
const suite = (a, b) => Array.from({ length: Math.max(0, Math.min(60, b - a + 1)) }, (_, i) => a + i).filter(i => i).join(',');
