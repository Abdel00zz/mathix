/* Une formule en devient une autre, terme à terme (TransformMatchingTex de Manim, Magic Move) :
   les termes communs glissent à leur nouvelle place, les autres s'effacent ou apparaissent. */
import { groupe } from './lecture.js';

const DEUX = /^\\[dt]?frac$|^\\[dt]?binom$|^\\textcolor$/, MUETTES = /^\\(?:[,;:! ]|q?quad|displaystyle|textstyle|limits|nolimits)$/;
const memo = new Map();

/** « 2x+\frac{1}{3} » → ['2', 'x', '+', '\\frac{1}{3}'] ; null si la formule ne se découpe pas. `{{…}}` garde un groupe entier. */
export function termes(tex) {
  if (memo.has(tex)) return memo.get(tex);
  const T = []; let i = 0, bon = !/\\begin|\\\\|&/.test(tex);
  const blanc = () => { while (tex[i] === ' ') i++; };
  const atome = argument => {
    blanc(); const d = i;
    if (tex[i] === '{') { const g = groupe(tex, i); if (!(g > i)) throw 0; i = g + 1; return tex.slice(d, i); }
    if (tex[i] !== '\\') { const m = argument ? null : /^\d+(?:\{,\}\d+|[.]\d+)?/.exec(tex.slice(i)); i += m ? m[0].length : 1; return tex.slice(d, i); }
    const m = /^\\(?:[A-Za-z]+|.)/.exec(tex.slice(i)); if (!m) throw 0; i += m[0].length; const c = m[0];
    if (c === '\\left') { let n = 1; const re = /\\(left|right)(?![A-Za-z])\s*(?:\\[A-Za-z]+|\\.|.)/g; re.lastIndex = i; let q; while (n && (q = re.exec(tex))) n += q[1] === 'left' ? 1 : -1; if (n) throw 0; i = re.lastIndex; return tex.slice(d, i); }
    if (MUETTES.test(c)) return c;
    if (DEUX.test(c)) { atome(1); atome(1); return tex.slice(d, i); }
    if (tex[i] === '[') { const f = tex.indexOf(']', i); if (f < 0) throw 0; i = f + 1; }
    while (tex[i] === '{') atome();
    return tex.slice(d, i);
  };
  try {
    while (bon && (blanc(), i < tex.length)) {
      const d = i; let a = atome(); blanc();
      while (tex[i] === '^' || tex[i] === '_' || tex[i] === "'") { if (tex[i++] !== "'") atome(1); blanc(); }
      a = tex.slice(d, i).trim(); T.push(MUETTES.test(a) ? { muet: a } : { t: a });
    }
  } catch (_) { bon = false; }
  const R = bon && T.length ? T : null; if (memo.size > 500) memo.clear(); memo.set(tex, R); return R;
}

/** Paires [i, j] des termes communs : d'abord dans le même ordre, puis ceux qui ont changé de place. */
export function paires(A, B) {
  const n = A.length, m = B.length, c = Array.from({ length: n + 1 }, () => new Uint16Array(m + 1)), P = [], pa = new Set(), pb = new Set();
  const egal = (i, j) => A[i].t !== undefined && A[i].t === B[j].t;
  for (let i = n - 1; i >= 0; i--) for (let j = m - 1; j >= 0; j--) c[i][j] = egal(i, j) ? c[i + 1][j + 1] + 1 : Math.max(c[i + 1][j], c[i][j + 1]);
  for (let i = 0, j = 0; i < n && j < m;) if (egal(i, j)) { P.push([i, j, 0]); pa.add(i++); pb.add(j++); } else if (c[i + 1][j] >= c[i][j + 1]) i++; else j++;
  for (let i = 0; i < n; i++) if (!pa.has(i) && !/^[()[\]]$/.test(A[i].t || '')) { const j = B.findIndex((_, j) => !pb.has(j) && egal(i, j)); if (j >= 0) { P.push([i, j, 1]); pa.add(i); pb.add(j); } }
  return P;
}

const seule = tx => /^\$((?:\\.|[^$\\])+)\$$/.exec(tx.trim());
/** Le passage de tx à ty, s'il peut se faire terme à terme : découpage et paires, partagés par toutes les images. */
export function passage(tx, ty) {
  const cle = tx + '\u0000' + ty; if (memo.has(cle)) return memo.get(cle);
  const a = seule(tx), b = seule(ty), A = a && termes(a[1]), B = b && termes(b[1]), P = A && B ? paires(A, B) : [];
  const r = P.length ? { A, B, P } : null; memo.set(cle, r); return r;
}
