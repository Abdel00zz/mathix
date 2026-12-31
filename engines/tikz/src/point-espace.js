/* Un point que l'élève tire dans l'espace : sur un plan, sur une droite ou sur une sphère.
   Le doigt ne donne que deux nombres ; le support donne le troisième. Tout se calcule ici, sans navigateur.
     %! point M = (1,2) dans 0:4 0:4 espace {3-\x+\y}          dans le plan z = 3 − x + y      → \Mx, \My, \Mz
     %! point M = (.5) dans -2:2 espace {1+\t}{2*\t}{3}        sur une droite, au paramètre t   → \Mt en plus
     %! point M = (30,20) espace sphere (0,0,1) 2              longitude, latitude              → \Mlon, \Mlat en plus */
import { compile, ErreurTikz, DEG } from './expression.js';
import { coupe, groupe, nu } from './lecture.js';

const borne = (x, a, b) => Math.max(a, Math.min(b, x));

/** Lit ce qui suit « espace ». */
export function support(s) {
  s = s.trim();
  const q = /^sph[eè]re\s*(?=\()/.exec(s);
  if (q) {
    const r = s.slice(q[0].length), f = groupe(r, 0), C = coupe(r.slice(1, f), ',').map(nu), R = r.slice(f + 1).trim().split(/\s+/)[0];
    if (C.length !== 3 || !R) throw new ErreurTikz('espace sphere attend « (x,y,z) rayon »');
    return { t: 'sphere', C, R };
  }
  const E = [];
  while (s[0] === '{') { const f = groupe(s, 0); E.push(s.slice(1, f)); s = s.slice(f + 1).trim(); }
  if (E.length === 1) return { t: 'plan', z: E[0] };
  if (E.length === 3) return { t: 'ligne', E };
  throw new ErreurTikz('espace attend « {z} », « {x}{y}{z} » ou « sphere (x,y,z) rayon »');
}

/** Les trois directions de l'œil pour « 3d view={az}{el} » : droite, haut, vers l'observateur. */
export function oeil(az, el) {
  const c = Math.cos(az * DEG), s = Math.sin(az * DEG), C = Math.cos(el * DEG), S = Math.sin(el * DEG);
  return { d: [c, s, 0], h: [-s * S, c * S, C], v: [s * C, -c * C, S] };
}
const pdt = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const avec = (env, o, f) => f({ ...env, lire: n => (n in o ? o[n] : env.lire(n)) });
const nombre = (e, env, o = {}) => avec(env, o, w => compile(e)(w));

/** Le point de l'espace aux réglages q du support : { M: [x,y,z], q, plus }. */
export function lieu(d, q, env) {
  const c = d.c, lim = d.dans?.map(e => nombre(e, env)), pas = d.pas ? nombre(d.pas, env) : 0, cran = v => (pas ? Math.round(v / pas) * pas : v);
  let [a, b = 0] = q;
  a = cran(a); b = cran(b);
  if (lim) { a = borne(a, lim[0], lim[1]); if (lim[2] !== undefined) b = borne(b, lim[2], lim[3]); }
  if (c.t === 'plan') return { M: [a, b, nombre(c.z, env, { x: a, y: b })], q: [a, b], plus: {} };
  if (c.t === 'ligne') return { M: c.E.map(e => nombre(e, env, { t: a })), q: [a], plus: { t: a } };
  b = borne(b, -90, 90);
  const R = nombre(c.R, env), C = c.C.map(e => nombre(e, env));
  return { M: [C[0] + R * Math.cos(b * DEG) * Math.cos(a * DEG), C[1] + R * Math.cos(b * DEG) * Math.sin(a * DEG), C[2] + R * Math.sin(b * DEG)], q: [a, b], plus: { lon: a, lat: b } };
}
/** Sa place sur la feuille. */
export const vu = (M, az, el) => { const o = oeil(az, el); return [pdt(M, o.d), pdt(M, o.h)]; };

/** Le doigt est en p sur la feuille : quels réglages du support ? null si le support est vu par la tranche. */
export function vise(d, p, q, env, az, el) {
  const c = d.c, o = oeil(az, el);
  if (c.t === 'plan') { // z est affine : trois valeurs la donnent, puis deux équations à deux inconnues
    const z = (x, y) => nombre(c.z, env, { x, y }), z0 = z(0, 0), a = z(1, 0) - z0, b = z(0, 1) - z0;
    const m = [o.d[0], o.d[1], o.h[0] + a * o.h[2], o.h[1] + b * o.h[2]], D = m[0] * m[3] - m[1] * m[2], Y = p[1] - z0 * o.h[2];
    return Math.abs(D) < 0.1 ? null : [(p[0] * m[3] - m[1] * Y) / D, (m[0] * Y - m[2] * p[0]) / D];
  }
  if (c.t === 'ligne') {
    const A = vu(c.E.map(e => nombre(e, env, { t: 0 })), az, el), B = vu(c.E.map(e => nombre(e, env, { t: 1 })), az, el), u = [B[0] - A[0], B[1] - A[1]], n = u[0] ** 2 + u[1] ** 2;
    return n < 0.01 ? null : [((p[0] - A[0]) * u[0] + (p[1] - A[1]) * u[1]) / n];
  }
  const R = nombre(c.R, env), C = vu(c.C.map(e => nombre(e, env)), az, el);
  let X = p[0] - C[0], Y = p[1] - C[1]; const r = Math.hypot(X, Y);
  if (r > R) { X *= R / r; Y *= R / r; }
  const w = Math.sqrt(Math.max(0, R * R - X * X - Y * Y)), P = [0, 1, 2].map(i => (X * o.d[i] + Y * o.h[i] + w * o.v[i]) / R);
  return [Math.atan2(P[1], P[0]) / DEG, Math.asin(borne(P[2], -1, 1)) / DEG];
}
