/* La couche de base de PGF, telle qu'elle apparaît dans les macros écrites à la main :
   points (\pgfpoint…), mesures (\pgfmathanglebetweenpoints, \pgfextractx), tracés (\pgfpathmoveto … \pgfusepath). */
import { DEG, compile, aPres, porteUnite, ErreurTikz } from './expression.js';
import { coordonnee, groupe } from './lecture.js';
import { ap, inv } from './geometrie.js';

/** Le nombre d'arguments de chaque commande lue ici. */
export const PGF = {
  pgfmathanglebetweenpoints: 2, pgfmathanglebetweenlines: 4, pgfextractx: 2, pgfextracty: 2, pgfgetlastxy: 2, pgfmathroundto: 1, pgfmathroundtozerofill: 1,
  pgfpathmoveto: 1, pgfpathlineto: 1, pgfpathcurveto: 3, pgfpathclose: 0, pgfpathcircle: 2, pgfpathellipse: 3, pgfpathrectangle: 2, pgfpathrectanglecorners: 2, pgfpatharc: 3, pgfusepath: 1, pgfusepathqstroke: 0, pgfusepathqfill: 0,
  pgfsetlinewidth: 1, pgfsetfillcolor: 1, pgfsetstrokecolor: 1, pgfsetcolor: 1, pgfpointanchor: 2, pgfpoint: 2, pgfcoordinate: 2, pgfnode: 5,
};

/** Un point écrit avec \pgfpoint…, \pgfpointanchor… : { p } en cm, dans le repère de la page. */
export function point(it, brut, e, env) {
  const s = brut.trim(), m = /^\\([A-Za-z@]+)/.exec(s);
  if (!m) return it.coord(coordonnee(s.replace(/^\(([^]*)\)$/, '$1')), e, env).p;
  const A = []; for (let i = m[0].length; ;) { while (/\s/.test(s[i] || '')) i++; if (s[i] !== '{') break; const f = groupe(s, i); A.push(s.slice(i + 1, f)); i = f + 1; }
  const P = x => point(it, x, e, env), n = x => compile(x)(env), l = x => (porteUnite(x, env) ? n(x) : n(x) * 0.035146), q = m[1].replace(/^pgf(?:q)?point/, '');
  switch (q) {
    case 'anchor': return it.pointNomme(A[1].trim() === 'center' || !A[1].trim() ? A[0] : `${A[0].trim()}.${A[1].trim()}`, e, env).p;
    case 'origin': return ap(e.m, [0, 0]);
    case '': return ap(e.m, [l(A[0]), l(A[1])]);
    case 'xy': return it.coord(coordonnee(`{${A[0]}},{${A[1]}}`), e, env).p;
    case 'xyz': return it.coord(coordonnee(`{${A[0]}},{${A[1]}},{${A[2]}}`), e, env).p;
    case 'polar': { const a = n(A[0]) * DEG, r = l(A[1]); return ap(e.m, [r * Math.cos(a), r * Math.sin(a)]); }
    case 'polarxy': return it.coord(coordonnee(`{${A[0]}}:{${A[1]}}`), e, env).p;
    case 'add': { const a = P(A[0]), b = P(A[1]); return [a[0] + b[0], a[1] + b[1]]; }
    case 'diff': { const a = P(A[0]), b = P(A[1]); return [b[0] - a[0], b[1] - a[1]]; }
    case 'scale': { const a = P(A[1]), k = n(A[0]); return [k * a[0], k * a[1]]; }
    case 'lineattime': { const t = n(A[0]), a = P(A[1]), b = P(A[2]); return [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]; }
    case 'normalised': { const a = P(A[0]), d = Math.hypot(...a) || 1; return [a[0] / d * 0.035146, a[1] / d * 0.035146]; }
    default: {
      const c = /\(([^]*)\)/.exec(s); if (c) return it.coord(coordonnee(c[1]), e, env).p; // \tikz@scan@one@point … (A)\relax
      const v = env.lire(m[1]); if (typeof v === 'string') return point(it, v, e, env);
      throw new ErreurTikz(`Point inconnu : \\${m[1]}`);
    }
  }
}

export function anglePgf(it, c, e, env) {
  const A = c.a, P = x => point(it, x, e, env), rends = (n, v) => it.ecrisVar(env, n, v), nom = x => x.trim().replace(/^\\/, ''), T = p => ap(inv(e.m), p), cm = v => `(${+v.toFixed(6)}cm)`;
  const tour = (a, b) => ((Math.atan2(b[1] - a[1], b[0] - a[0]) / DEG) % 360 + 360) % 360, dit = p => `(${p.map(v => `${+v.toFixed(6)}cm`).join(',')})`, trait = s => { it.cheminPgf = (it.cheminPgf || '') + s; };
  switch (c.n) {
    case 'pgfmathanglebetweenpoints': rends('pgfmathresult', +tour(P(A[0]), P(A[1])).toFixed(8)); return;
    case 'pgfmathanglebetweenlines': rends('pgfmathresult', +(((tour(P(A[2]), P(A[3])) - tour(P(A[0]), P(A[1]))) % 360 + 360) % 360).toFixed(8)); return;
    case 'pgfextractx': rends(nom(A[0]), cm(T(P(A[1]))[0])); return;
    case 'pgfextracty': rends(nom(A[0]), cm(T(P(A[1]))[1])); return;
    case 'pgfpointanchor': case 'pgfpoint': it.dernierPgf = point(it, `\\${c.n}{${A.join('}{')}}`, e, env); return;
    case 'pgfgetlastxy': { const p = T(it.dernierPgf || it.dernierPoint || [0, 0]); rends(nom(A[0]), cm(p[0])); rends(nom(A[1]), cm(p[1])); return; }
    case 'pgfmathroundto': case 'pgfmathroundtozerofill': { const v = aPres(compile(A[0])(env), 2); rends('pgfmathresult', c.n.endsWith('fill') ? v.toFixed(2) : +v.toFixed(2)); return; }
    case 'pgfcoordinate': it.ecrisPoint(it.subst(A[0], env).trim(), { p: P(A[1]), b: null }); return;
    case 'pgfpathmoveto': trait(` ${dit(P(A[0]))}`); return;
    case 'pgfpathlineto': trait(` -- ${dit(P(A[0]))}`); return;
    case 'pgfpathcurveto': trait(` .. controls ${dit(P(A[0]))} and ${dit(P(A[1]))} .. ${dit(P(A[2]))}`); return;
    case 'pgfpathclose': trait(' -- cycle'); return;
    case 'pgfpathcircle': trait(` ${dit(P(A[0]))} circle (${A[1]})`); return;
    case 'pgfpathellipse': { const a = P(A[0]), u = P(A[1]), v = P(A[2]), o = ap(e.m, [0, 0]); trait(` ${dit(a)} ellipse (${Math.hypot(u[0] - o[0], u[1] - o[1])}cm and ${Math.hypot(v[0] - o[0], v[1] - o[1])}cm)`); return; }
    case 'pgfpathrectangle': { const a = P(A[0]), d = P(A[1]), o = ap(e.m, [0, 0]); trait(` ${dit(a)} rectangle ${dit([a[0] + d[0] - o[0], a[1] + d[1] - o[1]])}`); return; }
    case 'pgfpathrectanglecorners': trait(` ${dit(P(A[0]))} rectangle ${dit(P(A[1]))}`); return;
    case 'pgfpatharc': trait(` arc(${A[0]}:${A[1]}:${A[2]})`); return;
    case 'pgfsetlinewidth': rends('§pgf-ep', A[0]); return;
    case 'pgfsetfillcolor': rends('§pgf-fond', A[0]); return;
    case 'pgfsetstrokecolor': rends('§pgf-trait', A[0]); return;
    case 'pgfsetcolor': rends('§pgf-fond', A[0]); rends('§pgf-trait', A[0]); return;
    case 'pgfusepathqstroke': case 'pgfusepathqfill': case 'pgfusepath': {
      const q = c.n === 'pgfusepath' ? A[0] : c.n.slice(12), d = it.cheminPgf, o = [], l = k => env.lire('§pgf-' + k); it.cheminPgf = ''; if (!d) return;
      if (/stroke|draw/.test(q)) o.push(l('trait') ? `draw=${l('trait')}` : 'draw'); if (/fill/.test(q)) o.push(l('fond') ? `fill=${l('fond')}` : 'fill'); if (l('ep')) o.push(`line width=${l('ep')}`);
      it.bloc(it.suitePgf(`\\${/clip/.test(q) ? 'clip' : 'path'}[reset cm,${o.join(',')}]${d};`), e, env); return;
    }
    case 'pgfnode': { // forme, ancre, texte, nom, tracé du contour ; le nœud se pose à l'origine du moment
      const o = [`shape=${A[0].trim()}`, `anchor=${A[1].trim()}`]; if (/stroke|draw/.test(A[4])) o.push('draw'); if (/fill/.test(A[4])) o.push('fill');
      it.bloc(it.suitePgf(`\\node[${o.join(',')}]${A[3].trim() ? ` (${A[3].trim()})` : ''} at (0,0) {${A[2]}};`), e, env); return;
    }
    default: it.ignores.add('\\' + c.n);
  }
}
