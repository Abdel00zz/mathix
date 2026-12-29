/* Lignes de niveau f(x, y) = c. Le cœur Rust les suit et les lisse (niveaux.rs) ; sans lui, des
   carrés marchants donnent la même ligne en petits segments. */
import { bez, metre } from './geometrie.js';
import { compile } from './expression.js';
import { coupe, nu } from './lecture.js';
import { niveauxRust } from './coeur.js';
import { traduit, avecValeurs } from './programme.js';

/**
 * Lignes de niveau d'une fonction. `vue(x, y, z)` place un point en cm ; elle est affine.
 * Renvoie [{ i: rang du niveau, ferme, p0, g }], ou null si le cœur ne sait pas la calculer.
 */
export function niveauxExacts(source, noms, [x0, x1, y0, y1], L, vue, k, env, n = 96) {
  const t = traduit(source, noms), code = t && avecValeurs(t, env); if (!code || !L.length || L.length > 64) return null;
  const o = vue(0, 0, 0), d = [[1, 0, 0], [0, 1, 0], [0, 0, 1]].map(q => vue(...q)).map(p => [(p[0] - o[0]) * k, (p[1] - o[1]) * k]);
  const r = niveauxRust([n, n, x0, x1, y0, y1, ...d.flat(), o[0] * k, o[1] * k, L.length, ...L, code.length, ...code]); if (!r?.length) return null;
  const R = [], v = i => [r[i] / k, r[i + 1] / k];
  for (let i = 0; i + 5 <= r.length;) { const m = r[i + 2], q = { i: r[i], ferme: r[i + 1] ? 1 : 0, p0: v(i + 3), g: [] }; i += 5; for (let j = 0; j < m; j++, i += 6) q.g.push({ c1: v(i), c2: v(i + 2), p: v(i + 4) }); R.push(q); }
  return R;
}

/** Une grille de points [x, y, z], m par ligne : la ligne de niveau z, en suites de points. */
export function niveauxGrille(P, m, nv, z) {
  const S = [], q = (i, j) => P[j * m + i];
  for (let j = 0; j < nv - 1; j++) for (let i = 0; i < m - 1; i++) {
    const a = [q(i, j), q(i + 1, j), q(i + 1, j + 1), q(i, j + 1)], X = []; if (!a.every(Boolean)) continue;
    for (let k = 0; k < 4; k++) { const p = a[k], r = a[(k + 1) % 4]; if ((p[2] < z) !== (r[2] < z)) { const t = (z - p[2]) / (r[2] - p[2]); X.push([p[0] + (r[0] - p[0]) * t, p[1] + (r[1] - p[1]) * t]); } }
    for (let k = 0; k + 1 < X.length; k += 2) S.push([X[k], X[k + 1]]);
  }
  return joint(S);
}
/** Les morceaux de la grille où a ≤ z < b : des polygones aux bords exacts, et non des cases entières. */
export function bandeGrille(P, m, nv, a, b) {
  const R = [], q = (i, j) => P[j * m + i], garde = (L, s, z) => { const r = []; L.forEach((p, i) => { const o = L[(i + 1) % L.length], u = s * (p[2] - z), v = s * (o[2] - z); if (u >= 0) r.push(p); if (u >= 0 !== v >= 0) { const t = u / (u - v); r.push(p.map((x, k) => x + (o[k] - x) * t)); } }); return r; };
  for (let j = 0; j < nv - 1; j++) for (let i = 0; i < m - 1; i++) { let L = [q(i, j), q(i + 1, j), q(i + 1, j + 1), q(i, j + 1)]; if (!L.every(Boolean)) continue; if (a > -Infinity) L = garde(L, 1, a); if (L.length > 2 && b < Infinity) L = garde(L, -1, b); if (L.length > 2) R.push(L); }
  return R;
}
/* Les petits segments se suivent : on les recolle en longues lignes. */
function joint(S) {
  const cle = p => `${Math.round(p[0] * 1e6)},${Math.round(p[1] * 1e6)}`, M = new Map(), R = [], pris = new Set(); S.forEach((s, i) => s.forEach(p => { const k = cle(p); if (!M.has(k)) M.set(k, []); M.get(k).push(i); }));
  for (let i = 0; i < S.length; i++) { if (pris.has(i)) continue; pris.add(i); const l = [...S[i]]; for (const bout of [1, 0]) for (;;) { const p = bout ? l.at(-1) : l[0], j = (M.get(cle(p)) || []).find(x => !pris.has(x)); if (j === undefined) break; pris.add(j); const o = cle(S[j][0]) === cle(p) ? S[j][1] : S[j][0]; if (bout) l.push(o); else l.unshift(o); } R.push(l); }
  return R;
}
/** Une place pour écrire la valeur d'une ligne : à 30 % de la plus longue. */
export function placeNom(S) {
  let R = null; for (const s of S) { const L = [s.p0]; let a = s.p0; for (const z of s.g) { if (z.c1) for (let i = 1; i <= 6; i++) L.push(bez(a, z.c1, z.c2, z.p, i / 6)); else L.push(z.p); a = z.p; } const M = metre(L); if (!R || M.total > R.total) R = M; }
  return R && R.total > 0.9 ? R.en(0.3 * R.total).p : null;
}

/* ---------- plot[raw gnuplot] function{ … splot … } ---------- */
const FONCTIONS = s => s.replace(/\*\*/g, '^').replace(/\blog\s*\(/g, 'ln(').replace(/\b(sin|cos|tan)\s*\(/g, '$1r(').replace(/\b(asin|acos|atan)\s*\(/g, '0.017453292519943295*$1(');
/** Le petit programme gnuplot d'un tracé de niveaux : { f, bornes, niveaux }. */
export function lisGnuplot(brut, env) {
  const F = {}, R = { x: [-5, 5], y: [-5, 5], L: null, n: 5, f: null }, val = x => compile(FONCTIONS(x))(env), dans = (s, prof = 0) => (prof > 8 ? s : s.replace(/\b([A-Za-z]\w*)\s*\(([^()]*(?:\([^()]*\)[^()]*)*)\)/g, (m, n, a) => { const g = F[n]; if (!g) return `${n}(${dans(a, prof + 1)})`; const A = coupe(a, ','); return `(${dans(g.c.replace(/\b[A-Za-z]\w*\b/g, w => (g.a.includes(w) ? `(${A[g.a.indexOf(w)]})` : w)), prof + 1)})`; }));
  for (const l of brut.split(/[;\n]/).map(x => x.trim()).filter(Boolean)) {
    let m;
    if ((m = /^([A-Za-z]\w*)\s*\(([^)]*)\)\s*=\s*([\s\S]+)$/.exec(l))) F[m[1]] = { a: m[2].split(',').map(x => x.trim()), c: m[3] };
    else if ((m = /^set\s+([xy])range\s*\[([^:\]]+):([^\]]+)\]/.exec(l))) R[m[1]] = [val(m[2]), val(m[3])];
    else if ((m = /^set\s+cntrparam\s+levels?\s+(?:(discrete|incremental|auto)\s+)?(.+)$/.exec(l))) { const q = coupe(m[2], ',').map(x => val(nu(x))); if (m[1] === 'discrete') R.L = q; else if (m[1] === 'incremental') { R.L = []; for (let z = q[0]; R.L.length < (q[2] === undefined ? 5 : 64) && (q[2] === undefined || z <= q[2] + 1e-9); z += q[1] || 1) R.L.push(z); } else R.n = q[0]; }
    else if ((m = /^splot\s+([\s\S]+)$/.exec(l))) R.f = FONCTIONS(dans(coupe(m[1], ',')[0].replace(/\s+(?:with|w|title|t|notitle|using|u)\b[\s\S]*$/, '')));
  }
  return R.f && R;
}
