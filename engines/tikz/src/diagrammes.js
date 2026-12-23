/* La bibliothèque graphs : « \graph { a -> {b, c} -> d }; » devient du TikZ ordinaire dès la
   lecture ; l'export garde le code d'origine. */
import { ErreurTikz } from './expression.js';
import { options, coupe, nu, groupe } from './lecture.js';

const par = (o, k, d) => { const x = o.find(e => e[0] === k); return x ? x[1] : d; };
const N = x => String(+x.toFixed(4));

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
