/* Le paquet tikz-3dplot : repère principal, repère tourné, sphériques, arcs de l'espace.
   La plupart de ses commandes se disent avec les mots de TikZ ; seules les matrices se calculent ici. */
import { DEG, compile } from './expression.js';

const net = z => +z.toFixed(6);
/** Rz(a)·Ry(b)·Rz(g), les angles en degrés. */
export function euler(a, b, g) {
  const [A, B, C, D, E, F] = [Math.cos(a * DEG), Math.sin(a * DEG), Math.cos(b * DEG), Math.sin(b * DEG), Math.cos(g * DEG), Math.sin(g * DEG)];
  return [[A * C * E - B * F, -A * C * F - B * E, A * D], [B * C * E + A * F, -B * C * F + A * E, B * D], [-D * E, D * F, C]];
}
/** Les images de i, j, k à l'écran pour \tdplotsetmaincoords{a}{b}. */
export function ecran(a, b) { const [A, B, C, D] = [Math.cos(a * DEG), Math.sin(a * DEG), Math.cos(b * DEG), Math.sin(b * DEG)]; return [[C, -A * D], [D, A * C], [0, B]]; }
export const axes = V => ['x', 'y', 'z'].map((n, i) => `${n}={(${net(V[i][0])}cm,${net(V[i][1])}cm)}`).join(',');
const produit = (M, N) => M.map(l => N[0].map((_, j) => l.reduce((s, x, k) => s + x * N[k][j], 0)));

/** Lit une commande \tdplot… ; `sous` analyse du code TikZ. */
export function tdplot(L, c, sous) {
  const q = c.slice(6), n = k => Array.from({ length: k }, () => L.argument()), fin = r => { if (L.blancs().c === ';') L.i++; return r; }, code = s => ({ c: 'suite', corps: sous(s) }), calcule = (...P) => ({ c: 'suite', corps: P.map(([m, v]) => ({ c: 'calcul', n: m, v })) });
  if (q === 'setrotatedcoords') { const [a, b, g] = n(3); return { c: 'tourne', a, b, g }; }
  if (q === 'setthetaplanecoords' || q === 'setrotatedthetaplanecoords') { const [a] = n(1); return { c: 'tourne', a: `270+(${a})`, b: '270', g: '0', compose: q[3] === 'r', origine: q[3] === 'r' ? undefined : '' }; }
  if (q === 'setrotatedcoordsorigin') return { c: 'tourne', origine: L.argument().trim() };
  if (q === 'resetrotatedcoordsorigin') return { c: 'tourne', origine: '' };
  if (q === 'setcoord') {
    const p = nom(L.argument()), [r, t, f] = n(3), x = `(${r})*sin(${t})*cos(${f})`, y = `(${r})*sin(${t})*sin(${f})`, z = `(${r})*cos(${t})`;
    return fin(code([[p, x, y, z], [p + 'xy', x, y, 0], [p + 'xz', x, 0, z], [p + 'yz', 0, y, z], [p + 'x', x, 0, 0], [p + 'y', 0, y, 0], [p + 'z', 0, 0, z]].map(([m, ...v]) => `\\coordinate (${m}) at (${v.map(w => `{${w}}`).join(',')});`).join('')));
  }
  if (q === 'drawarc') {
    const o = L.option(), [C, r, a, b] = n(4), [l, t] = [0, 0].map(() => (L.blancs().c === '{' ? L.argument() : '')), rep = /tdplot_|canvas/.test(o) ? '' : 'tdplot_main_coords,', c0 = C.trim()[0] === '(' ? C : `(${C})`;
    return fin(code(`\\draw[${rep}${o}] ${c0} ++({${a}}:{${r}}) arc({${a}}:{${b}}:{${r}});${t.trim() ? `\\path[${rep}${o}] ${c0} ++({((${a})+(${b}))/2}:{${r}}) node[${l}] {${t}};` : ''}`));
  }
  if (q === 'getpolarcoords') { const [x, y, z] = n(3); return calcule(['tdplotrestheta', `atan2(veclen(${x},${y}),${z})`], ['tdplotresphi', `atan2(${y},${x})<0?atan2(${y},${x})+360:atan2(${y},${x})`]); }
  if (q === 'crossprod') { const v = () => { L.blancs(); return L.groupe().split(',').map(x => `(${x})`); }, a = v(), b = v(); return calcule(['tdplotresx', `${a[1]}*${b[2]}-${a[2]}*${b[1]}`], ['tdplotresy', `${a[2]}*${b[0]}-${a[0]}*${b[2]}`], ['tdplotresz', `${a[0]}*${b[1]}-${a[1]}*${b[0]}`]); }
  if (q === 'sinandcos') { const [s, d, a] = n(3); return calcule([s.trim().slice(1), `sin(${a})`], [d.trim().slice(1), `cos(${a})`]); }
  if (q === 'mult' || q === 'div') { const [r, a, b] = n(3); return calcule([r.trim().slice(1), `(${a})${q === 'mult' ? '*' : '/'}(${b})`]); }
  if (/^transform(?:mainscreen|rotmain|mainrot|rotscreen)$/.test(q)) { const v = n(3); return { c: 'transforme', de: q.slice(9), v }; }
  if (/^calctransform|^check/.test(q)) { while (L.blancs().c === '{') L.groupe(); return null; }
  if (/polarplotrange$/.test(q)) { while (L.blancs().c === '{') L.groupe(); return null; }
  while (L.blancs().c === '{') L.groupe();
  return fin({ c: 'ignore', n: '\\' + c });
}
const nom = s => s.trim().replace(/^\(|\)$/g, '');

/** \tdplotsetrotatedcoords et l'origine du repère tourné : le style « tdplot_rotated_coords ». */
export function tourne(it, c, env) {
  const v = x => compile(x)(env), lit = n => env.lire(n), garde = (n, x) => it.ecrisVar(env, n, x);
  if (c.a !== undefined) {
    let M = euler(v(c.a), v(c.b), v(c.g));
    if (c.compose) M = produit(JSON.parse(lit('§3rot') || '[[1,0,0],[0,1,0],[0,0,1]]'), M); else { garde('tdplotalpha', v(c.a)); garde('tdplotbeta', v(c.b)); garde('tdplotgamma', v(c.g)); }
    garde('§3rot', JSON.stringify(M));
  }
  if (c.origine !== undefined) garde('§3o', c.origine);
  const M = JSON.parse(lit('§3rot') || '[[1,0,0],[0,1,0],[0,0,1]]'), E = ecran(lit('tdplotmaintheta') ?? 0, lit('tdplotmainphi') ?? 0), o = lit('§3o');
  garde('/tdplot_rotated_coords', (o ? `shift={${o}},` : '') + axes([0, 1, 2].map(j => [0, 1].map(i => M[0][j] * E[0][i] + M[1][j] * E[1][i] + M[2][j] * E[2][i]))));
}
/** \tdplottransform… : les coordonnées d'un point dans un autre repère. */
export function transforme(it, c, env) {
  const p = c.v.map(x => compile(x)(env)), M = JSON.parse(env.lire('§3rot') || '[[1,0,0],[0,1,0],[0,0,1]]'), E = ecran(env.lire('tdplotmaintheta') ?? 0, env.lire('tdplotmainphi') ?? 0), main = c.de.startsWith('rot') ? M.map(l => l[0] * p[0] + l[1] * p[1] + l[2] * p[2]) : p;
  const r = c.de.endsWith('screen') ? [0, 1].map(i => main[0] * E[0][i] + main[1] * E[1][i] + main[2] * E[2][i]).concat(0) : c.de === 'mainrot' ? [0, 1, 2].map(j => M[0][j] * p[0] + M[1][j] * p[1] + M[2][j] * p[2]) : main;
  r.forEach((x, i) => it.ecrisVar(env, 'tdplotres' + 'xyz'[i], x));
}
