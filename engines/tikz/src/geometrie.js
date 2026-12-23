/* Géométrie du plan : matrices [a b c d e f], points, courbes de Bézier, boîtes. Aucun état. */
import { DEG, ErreurTikz } from './expression.js';

export const PT = 0.0351460; /* 1 pt en cm */
export const ID = [1, 0, 0, 1, 0, 0];
export const ap = (m, p) => [m[0] * p[0] + m[2] * p[1] + m[4], m[1] * p[0] + m[3] * p[1] + m[5]];
export const lin = (m, p) => [m[0] * p[0] + m[2] * p[1], m[1] * p[0] + m[3] * p[1]];
export const comp = (a, b) => [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]];
export const inv = m => { const d = m[0] * m[3] - m[1] * m[2] || 1e-12; return [m[3] / d, -m[1] / d, -m[2] / d, m[0] / d, (m[2] * m[5] - m[3] * m[4]) / d, (m[1] * m[4] - m[0] * m[5]) / d]; };
export const rot = t => { const c = Math.cos(t * DEG), s = Math.sin(t * DEG); return [c, s, -s, c, 0, 0]; };
export const tr = (x, y) => [1, 0, 0, 1, x, y];
export const mel = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
export const dist = (a, b) => Math.hypot(b[0] - a[0], b[1] - a[1]);
export const angle = (a, b) => Math.atan2(b[1] - a[1], b[0] - a[0]) / DEG;
export const bez = (p, q, r, s, t) => { const u = 1 - t, a = u * u * u, b = 3 * u * u * t, c = 3 * u * t * t, d = t * t * t; return [a * p[0] + b * q[0] + c * r[0] + d * s[0], a * p[1] + b * q[1] + c * r[1] + d * s[1]]; };
export const f2 = x => Math.round(x * 100) / 100;
export const a2 = p => f2(p[0]) + ' ' + f2(p[1]);
export const unionBoite = (a, b) => (!a ? b : !b ? a : [Math.min(a[0], b[0]), Math.min(a[1], b[1]), Math.max(a[2], b[2]), Math.max(a[3], b[3])]);
/* ---------- géométrie ---------- */
/** Arcs de Bézier de l'ellipse U cos t + V sin t, centrée en 0. */
export function arcs(U, V, a0, a1) {
  if (!(Math.abs(a1 - a0) <= 36000)) throw new ErreurTikz('Arc : angles incorrects (100 tours au plus).');
  const n = Math.max(1, Math.ceil(Math.abs(a1 - a0) / 45 - 1e-9)), d = ((a1 - a0) / n) * DEG, k = (4 / 3) * Math.tan(d / 4), R = [];
  const P = t => [U[0] * Math.cos(t) + V[0] * Math.sin(t), U[1] * Math.cos(t) + V[1] * Math.sin(t)], T = t => [-U[0] * Math.sin(t) + V[0] * Math.cos(t), -U[1] * Math.sin(t) + V[1] * Math.cos(t)];
  for (let j = 0; j < n; j++) { const s = a0 * DEG + j * d, e = s + d, p = P(s), q = P(e), u = T(s), v = T(e); R.push({ c1: [p[0] + k * u[0], p[1] + k * u[1]], c2: [q[0] - k * v[0], q[1] - k * v[1]], p: q }); }
  return R;
}
export function metre(L) {
  const c = [0]; for (let i = 1; i < L.length; i++) c.push(c[i - 1] + dist(L[i - 1], L[i]));
  const total = c[c.length - 1];
  return { c, total, en(t) { t = Math.max(0, Math.min(total, t)); let a = 0, b = c.length - 1; while (b - a > 1) { const m = (a + b) >> 1; if (c[m] <= t) a = m; else b = m; } const p = L[a], q = L[b] || p, l = c[b] - c[a] || 1, k = (t - c[a]) / l; return { p: mel(p, q, k), u: [(q[0] - p[0]) / l, (q[1] - p[1]) / l] }; } };
}
export function croise(a, b, c, d) { const r = [b[0] - a[0], b[1] - a[1]], s = [d[0] - c[0], d[1] - c[1]], z = r[0] * s[1] - r[1] * s[0]; if (Math.abs(z) < 1e-12) return null; const t = ((c[0] - a[0]) * s[1] - (c[1] - a[1]) * s[0]) / z; return [a[0] + t * r[0], a[1] + t * r[1]]; }
export function croiseSeg(a, d, p, q) { const s = [q[0] - p[0], q[1] - p[1]], z = d[0] * s[1] - d[1] * s[0]; if (Math.abs(z) < 1e-12) return null; const w = [p[0] - a[0], p[1] - a[1]], t = (w[0] * s[1] - w[1] * s[0]) / z, u = (w[0] * d[1] - w[1] * d[0]) / z; return t > 0 && u >= -1e-9 && u <= 1 + 1e-9 ? t : null; }
export function segments(a, b, c, d) { const r = [b[0] - a[0], b[1] - a[1]], s = [d[0] - c[0], d[1] - c[1]], z = r[0] * s[1] - r[1] * s[0]; if (Math.abs(z) < 1e-14) return null; const w = [c[0] - a[0], c[1] - a[1]], t = (w[0] * s[1] - w[1] * s[0]) / z, u = (w[0] * r[1] - w[1] * r[0]) / z, E = 1e-7; return t >= -E && t <= 1 + E && u >= -E && u <= 1 + E ? [a[0] + t * r[0], a[1] + t * r[1]] : null; }
/** Base de la vue axonométrique (bibliothèque perspective de TikZ). */
export function vue3d(r, az, el) { const A = az * DEG, E = el * DEG; r.x = [Math.cos(A), -Math.sin(A) * Math.sin(E)]; r.y = [Math.sin(A), Math.cos(A) * Math.sin(E)]; r.z = [0, Math.cos(E)]; }
