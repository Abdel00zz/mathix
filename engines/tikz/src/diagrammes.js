/* Diagrammes écrits en abrégé dans LaTeX : tikz-cd et la bibliothèque graphs.
   Chacun devient du TikZ ordinaire dès la lecture ; l'export garde le code d'origine. */
import { ErreurTikz } from './expression.js';
import { options, coupe, nu, groupe } from './lecture.js';

const par = (o, k, d) => { const x = o.find(e => e[0] === k); return x ? x[1] : d; };
const N = x => String(+x.toFixed(4));

/* ---------- tikz-cd ---------- */
const LIGNE = { tiny: 0.45, small: 0.9, scriptsize: 1.35, normal: 1.8, large: 2.7, huge: 3.6 }, COLONNE = { tiny: 0.6, small: 1.2, scriptsize: 1.8, normal: 2.4, large: 3.6, huge: 4.8 };
let rang = 0;
/** « \arrow[r, "f"] » et l'ancienne forme « \arrow{r}{f} », retirées de la cellule. */
function fleches(cel) {
  const F = []; let t = '', i = 0, m; const re = /\\(?:arrow|ar)(?![A-Za-z])/g;
  while ((m = re.exec(cel))) {
    let k = re.lastIndex, o = ''; const saute = () => { while (/\s/.test(cel[k] || '')) k++; };
    t += cel.slice(i, m.index); saute();
    if (cel[k] === '[') { const f = groupe(cel, k); o = cel.slice(k + 1, f); k = f + 1; }
    for (let n = 0; saute(), cel[k] === '{'; n++) { const f = groupe(cel, k), x = cel.slice(k + 1, f); o += (o ? ',' : '') + (n ? `"${x}"` : x); k = f + 1; }
    F.push(o); i = re.lastIndex = k;
  }
  return [t + cel.slice(i), F];
}
export function commutatif(o, corps) {
  const O = options(o), nom = `mtcd${++rang % 1e6}`, sep = par(O, 'sep'), em = (T, x) => (T[x] ? `${T[x]}em` : x || `${T.normal}em`), F = [];
  const L = corps.split(/\\\\(?:\s*\[[^\]]*\])?/).map(l => coupe(l, '&')); if (L.length > 1 && !L.at(-1).join('').trim()) L.pop();
  const M = L.map((l, i) => l.map((c, j) => { const [t, f] = fleches(c); f.forEach(x => F.push([i + 1, j + 1, x])); return t.trim() || '\\;'; }));
  const autres = O.filter(([k]) => !/^(?:row sep|column sep|sep|cramped|ampersand replacement|arrows|cells|nodes)$/.test(k)).map(([k, x]) => (x === true ? k : `${k}={${x}}`)).join(',');
  const T = F.map(([i, j, x]) => {
    let li = i, co = j, bouts = ['', '>'], style = [], lien = [], E = [], dec = 0, mm;
    for (const [k, v] of options(x)) {
      if (v === true && /^[rlud]+$/.test(k)) { for (const c of k) if (c === 'r') co++; else if (c === 'l') co--; else if (c === 'd') li++; else li--; } else if (k === 'to' && (mm = /^(\d+)-(\d+)$/.exec(v))) { li = +mm[1]; co = +mm[2]; } else if (k === 'from' && (mm = /^(\d+)-(\d+)$/.exec(v))) { if (li === i && co === j) { li += +mm[1] - i; co += +mm[2] - j; } i = +mm[1]; j = +mm[2]; } else if (k[0] === '"') { const f = k.lastIndexOf('"'); E.push([k.slice(1, f), nu(k.slice(f + 1).trim() || ' ').replace(/^'\s*/, 'swap,') + (v === true ? '' : `={${v}}`)]); } else if (/^(?:shift left|shift right)$/.test(k)) dec += (k === 'shift left' ? 1 : -1) * (v === true ? 0.56 : /ex/.test(v) ? parseFloat(v) * 0.56 : /pt/.test(v) ? parseFloat(v) / 7.7 : parseFloat(v) * 0.56 || 0.56);
      else if (k === 'hook') bouts[0] = '{Hooks[right]}'; else if (k === "hook'") bouts[0] = '{Hooks[left]}'; else if (k === 'two heads') bouts[1] = '>>'; else if (k === 'tail' || k === 'rightarrowtail') bouts[0] = '>'; else if (k === 'mapsto') bouts[0] = '|'; else if (k === 'leftrightarrow') bouts[0] = '<'; else if (k === 'leftarrow') bouts = ['<', '']; else if (k === 'no head' || k === 'dash') bouts[1] = ''; else if (k === 'no tail') bouts[0] = ''; else if (k === 'Rightarrow') { style.push('double', 'double distance=1.6pt'); bouts[1] = '{Implies}'; } else if (k === 'Leftrightarrow') { style.push('double', 'double distance=1.6pt'); bouts = ['{Implies}', '{Implies}']; } else if (k === 'equal' || k === 'equals') { style.push('double', 'double distance=1.6pt'); bouts = ['', '']; } else if (k === 'squiggly') style.push('decorate', 'decoration={snake,amplitude=1pt,segment length=5pt,post length=5pt}'); else if (k === 'dashrightarrow') style.push('dashed');
      else if (/^(?:bend left|bend right|in|out|looseness|loop|loop above|loop below|loop left|loop right|relative)$/.test(k)) lien.push(v === true ? k : `${k}={${v}}`); else if (!/^(?:rightarrow|crossing over|phantom|start anchor|end anchor|pos|near start|near end|name)$/.test(k)) style.push(v === true ? k : `${k}={${v}}`); else if (k === 'phantom') style.push('draw=none');
    }
    if (!M[li - 1] || M[li - 1][co - 1] === undefined) throw new ErreurTikz(`tikzcd : la flèche « ${x} » sort du diagramme`);
    const A = `${nom}-${i}-${j}`, B = `${nom}-${li}-${co}`, dx = co - j, dy = i - li, h = Math.hypot(dx, dy) || 1, u = [N(-dy / h * dec * 0.27), N(dx / h * dec * 0.27)];
    const bord = (x, y) => (Math.abs(x) >= Math.abs(y) ? (x > 0 ? 'east' : 'west') : y > 0 ? 'north' : 'south'), P = (n, x, y) => (dec ? `($(${n}.${bord(x, y)})+(${u[0]}cm,${u[1]}cm)$)` : `(${n})`);
    const mots = E.map(([t, q]) => `node[${/description/.test(q) ? 'midway,fill=white,inner sep=1.5pt,' : 'auto,inner sep=2.6pt,'}${q.replace(/\bdescription\b,?/, '')}] {\\small $${t.replace(/^\$|\$$/g, '')}$}`).join(' ');
    return `\\draw[${bouts[0]}-${bouts[1]}${style.length ? ',' + style.join(',') : ''}] ${P(A, dx, dy)} to[${lien.join(',')}] ${mots} ${P(B, -dx, -dy)};`;
  });
  return `\\begin{scope}[>=To${autres ? ',' + autres : ''}]\n\\matrix (${nom}) [matrix of math nodes,row sep=${em(LIGNE, par(O, 'row sep', sep))},column sep=${em(COLONNE, par(O, 'column sep', sep))}] {${M.map(l => l.join(' & ')).join(' \\\\ ')}};\n${T.join('\n')}\n\\end{scope}`;
}

/* ---------- \graph { a -> {b, c} -> d } ---------- */
const LIENS = /^(<->|->|<-|--|-!-)/;
export function graphe(o, corps) {
  const O = options(o), sommets = new Map(), aretes = [], dist = (k, d) => { const x = par(O, k); return x === undefined || x === true ? d : parseFloat(x) * (/mm/.test(x) ? 0.1 : 1) || d; };
  const cercle = O.some(([k]) => /^(?:clockwise|counterclockwise|circular placement|spring layout|spring electrical layout|simple necklace layout)$/.test(k)), sens = O.some(([k]) => k === 'counterclockwise') ? 1 : -1;
  const bas = O.some(([k]) => /^grow down/.test(k)), haut = O.some(([k]) => /^grow up/.test(k)), pas = [dist('grow right', 0) || dist('grow right sep', 0) || dist('grow down', 0) || dist('grow up', 0) || 1.4, dist('branch down', 0) || dist('branch right', 0) || dist('branch up', 0) || 1.1];
  const style = k => O.filter(e => e[0] === k).map(e => e[1]).join(','), math = O.some(([k]) => k === 'math nodes'), vide = O.some(([k]) => k === 'empty nodes'), complet = O.some(([k]) => k === 'complete bipartite');
  const sommet = (n, t, q, x, y) => { if (!sommets.has(n)) sommets.set(n, { t: t ?? n, q, x, y, i: sommets.size }); else if (q) sommets.get(n).q += ',' + q; return n; };
  /* une chaîne : renvoie ses premiers et derniers sommets, et sa largeur */
  const chaine = (s, x, y) => {
    let i = 0, prem = null, der = null, lien = null, larg = 1; const blancs = () => { while (/\s/.test(s[i] || '')) i++; }, opt = () => { blancs(); if (s[i] !== '[') return ''; const f = groupe(s, i), r = s.slice(i + 1, f); i = f + 1; return r; };
    for (blancs(); i < s.length; blancs()) {
      const m = LIENS.exec(s.slice(i)); if (m) { i += m[0].length; lien = [m[0], opt()]; continue; }
      let g;
      if (s[i] === '{') { const f = groupe(s, i); g = suite(s.slice(i + 1, f), x, y); i = f + 1; opt(); } else {
        const q = /^(?:subgraph\s+([KCPI])_(?:n(?:,m)?)|"([^"]*)"|([^\s\-<>[\]{},;/"]+(?:\s[^\s\-<>[\]{},;/"]+)*))\s*(?:\/\s*(?:"([^"]*)"|(\{[^{}]*\}|[^\s\-<>[\]{},;]+)))?/.exec(s.slice(i)); if (!q) throw new ErreurTikz(`\\graph illisible : « ${s.slice(i, i + 24)} »`);
        i += q[0].length; const oo = opt();
        if (q[1]) {
          const n = parseInt(par(options(oo), 'n', par(O, 'n', '4')), 10), L = Array.from({ length: Math.min(40, n) }, (_, j) => sommet(String(sommets.size + 1), undefined, '', x + j, y));
          L.forEach((a, j) => L.forEach((b, l) => { if (l > j && (q[1] === 'K' || (q[1] !== 'I' && l === j + 1) || (q[1] === 'C' && j === 0 && l === n - 1 && n > 2))) aretes.push([a, b, '--', '']); })); g = { prem: L, der: L, larg: 1 };
        } else { const n = (q[2] ?? q[3]).trim(), lx = par(options(oo), 'x'), ly = par(options(oo), 'y'); g = { larg: 1 }; g.prem = g.der = [sommet(n, q[4] ?? (q[5] && nu(q[5])), oo.split(',').filter(z => !/^\s*[xy]\s*=/.test(z)).join(','), x, y)]; if (lx !== undefined || ly !== undefined) Object.assign(sommets.get(n), { fx: parseFloat(lx ?? 0), fy: parseFloat(ly ?? 0) }); }
      }
      if (lien && der) { const A = der, B = g.prem; if (lien[0] !== '-!-') { if (complet) A.forEach(a => B.forEach(b => aretes.push([a, b, ...lien]))); else for (let j = 0; j < Math.max(A.length, B.length); j++) aretes.push([A[Math.min(j, A.length - 1)], B[Math.min(j, B.length - 1)], ...lien]); } }
      prem = prem || g.prem; der = g.der; lien = null; larg = Math.max(larg, g.larg); x++;
    }
    return { prem: prem || [], der: der || [], larg };
  };
  const suite = (s, x, y) => { const R = { prem: [], der: [], larg: 0 }; for (const c of coupe(s, ';').flatMap(z => coupe(z, ','))) { if (!c.trim()) continue; const g = chaine(c, x, y + R.larg); R.prem.push(...g.prem); R.der.push(...g.der); R.larg += g.larg; } return R; };
  suite(corps, 0, 0);
  const n = sommets.size, rayon = dist('radius', Math.max(1.1, n * 0.28)), id = k => 'mtg ' + k.replace(/[.,:()$]/g, ' ');
  const P = [...sommets].map(([k, s]) => { const a = (90 + (sens * 360 * s.i) / n) * Math.PI / 180, [x, y] = s.fx !== undefined ? [s.fx, s.fy] : cercle ? [rayon * Math.cos(a), rayon * Math.sin(a)] : bas ? [s.y * pas[1], -s.x * pas[0]] : haut ? [s.y * pas[1], s.x * pas[0]] : [s.x * pas[0], -s.y * pas[1]], t = vide ? '' : math && !/\$/.test(s.t) ? `$${s.t}$` : s.t; return `\\node[${[style('nodes'), s.q].filter(Boolean).join(',')}] (${id(k)}) at (${N(x)},${N(y)}) {${t}}; \\coordinate (${k.replace(/[.,:()$]/g, ' ')}) at (${id(k)});`; });
  return `${P.join('\n')}\n${aretes.map(([a, b, l, q]) => `\\draw[${[l === '--' ? '-' : l, style('edges'), q].filter(Boolean).join(',')}] (${id(a)}) to[${q}] (${id(b)});`).join('\n')}`;
}
