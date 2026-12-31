import { compile } from '../expression.js';
import { borne } from './outils.js';
import { placeObjets } from './objets.js';
import { lieu, vu } from '../point-espace.js';

/* ---------- points contraints ---------- */
export function repere(figure, s) {
  s = s.trim();
  if (s[0] === '(') {
    const i = s.slice(1, -1).split(',');
    return [compile(i[0])(figure.env), compile(i[1])(figure.env)];
  }
  if (figure.P[s]) return figure.P[s].p;
  const q = figure.scene && figure.scene.points.get(s);
  if (q) return [q.p[0], q.p[1] / figure.D.ey];
  return [0, 0];
}
/** Un point de l'espace : p donne ses réglages sur son support (x et y, un paramètre, ou deux angles). */
function dansEspace(figure, Q, n, p) {
  const R = figure.D.rotation,
    { M, q, plus } = lieu(Q.d, p, figure.env);
  if (!M.every(isFinite)) return false;
  const s = vu(M, figure.V[R.az], figure.V[R.el]),
    change = !Q.q || q.some((v, i) => v !== Q.q[i]) || s[0] !== Q.p[0] || s[1] !== Q.p[1];
  Q.q = q;
  Q.p = s;
  ['x', 'y', 'z'].forEach((k, i) => (figure.V[n + k] = M[i]));
  for (const k in plus) figure.V[n + k] = plus[k];
  return change;
}
export function contraint(figure, n, p, init) {
  const Q = figure.P[n],
    d = Q.d,
    c = d.c;
  if (d.espace) return dansEspace(figure, Q, n, p);
  let [x, y] = p;
  const pas = d.pas ? compile(d.pas)(figure.env) : 0,
    cran = (v) => (pas ? Math.round(v / pas) * pas : v);
  if (c) {
    if (c.t === 'cercle') {
      const o = repere(figure, c.a),
        R = Math.abs(compile(c.r)(figure.env));
      let a = Math.atan2(y - o[1], x - o[0]);
      if (d.angles) {
        const s = (2 * Math.PI) / d.angles;
        a = Math.round(a / s) * s;
      }
      Q.u = a;
      x = o[0] + R * Math.cos(a);
      y = o[1] + R * Math.sin(a);
    } else if (c.t === 'segment' || c.t === 'droite') {
      const a = repere(figure, c.a),
        b = repere(figure, c.b),
        u = [b[0] - a[0], b[1] - a[1]],
        n2 = u[0] ** 2 + u[1] ** 2 || 1;
      let t = ((x - a[0]) * u[0] + (y - a[1]) * u[1]) / n2;
      if (c.t === 'segment') t = borne(t, 0, 1);
      Q.u = t;
      x = a[0] + t * u[0];
      y = a[1] + t * u[1];
    } else if (c.t === 'courbe') {
      x = cran(x);
      if (d.dans) x = borne(x, compile(d.dans[0])(figure.env), compile(d.dans[1])(figure.env));
      Q.u = x;
      const g = figure.V.x;
      figure.V.x = x;
      y = compile(c.f)(figure.env);
      if (g === undefined) delete figure.V.x;
      else figure.V.x = g;
    } else if (c.t === 'axe') {
      const B =
          d.dans &&
          (c.a === 'y' && d.dans[2] !== undefined ? d.dans.slice(2) : d.dans)
            .slice(0, 2)
            .map((s) => compile(s)(figure.env)),
        dansB = (v) => (B ? borne(v, B[0], B[1]) : v);
      if (c.a === 'x') {
        x = dansB(cran(x));
        y = 0;
      } else {
        x = 0;
        y = dansB(cran(y));
      }
      Q.u = c.a === 'x' ? x : y;
    }
  } else {
    x = cran(x);
    y = cran(y);
  }
  if (d.dans && !c) {
    x = borne(x, compile(d.dans[0])(figure.env), compile(d.dans[1])(figure.env));
    if (d.dans[2] !== undefined) y = borne(y, compile(d.dans[2])(figure.env), compile(d.dans[3])(figure.env));
  }
  if (!init && figure.vue && !c) {
    const { ey, explore } = figure.D, V = figure.V, [a, b, e, f] = explore ? [V.xmin, V.xmax, V.ymin * ey, V.ymax * ey] : figure.vue;
    x = borne(x, a, b);
    y = borne(y, e / ey, f / ey);
  }
  if (!isFinite(x) || !isFinite(y)) return false;
  const change = Q.p[0] !== x || Q.p[1] !== y;
  Q.p = [x, y];
  figure.V[n + 'x'] = x;
  figure.V[n + 'y'] = y;
  return change;
}
/* Un point lié suit son support quand celui-ci change. */
export function resous(figure) {
  for (const n in figure.P) {
    const Q = figure.P[n],
      c = Q.d.c;
    if (Q.d.espace) {
      contraint(figure, n, Q.q, true);
      continue;
    }
    if (!c || Q.u === undefined) continue;
    let p = Q.p;
    if (c.t === 'cercle') {
      const o = repere(figure, c.a),
        R = Math.abs(compile(c.r)(figure.env));
      p = [o[0] + R * Math.cos(Q.u), o[1] + R * Math.sin(Q.u)];
    } else if (c.t === 'segment' || c.t === 'droite') {
      const a = repere(figure, c.a),
        b = repere(figure, c.b);
      p = [a[0] + Q.u * (b[0] - a[0]), a[1] + Q.u * (b[1] - a[1])];
    } else if (c.t === 'courbe') p = [Q.u, 0];
    else continue;
    const m = Q.u;
    contraint(figure, n, p, true);
    if (c.t !== 'courbe') Q.u = m;
  }
  placeObjets(figure);
}
