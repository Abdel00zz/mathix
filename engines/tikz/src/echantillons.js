/* Courbes justes avec peu de points : on ajoute des points là où la courbe tourne, et on la coupe
   là où elle saute (asymptote, valeur interdite) au lieu de joindre les deux bords par un trait. */
const PLI = 0.35, SAUT = 24, PROFOND = 5; /* en pixels ; en découpages */

/** X : abscisses croissantes ; f(x) → point ou null ; e : [pixels par unité en x, en y]. */
export function echantillonne(X, f, e = [1, 1]) {
  const P = X.map(f), n = X.length;
  if (n < 20) return P; /* peu de points : une ligne brisée voulue */
  const V = P.filter(Boolean); if (V.length < 3) return P;
  let bas = Infinity, haut = -Infinity; for (const p of V) { if (p[1] < bas) bas = p[1]; if (p[1] > haut) haut = p[1]; }
  const L = (a, b) => Math.hypot((b[0] - a[0]) * e[0], (b[1] - a[1]) * e[1]), visible = p => p && p[1] >= bas && p[1] <= haut;
  /* écart de m à la corde [ab] */
  const ecart = (a, m, b) => { const l = L(a, b); return l < 1e-9 ? L(a, m) : Math.abs((b[0] - a[0]) * (m[1] - a[1]) - (b[1] - a[1]) * (m[0] - a[0])) * e[0] * e[1] / l; };
  const R = [];
  const affine = (x, a, y, b, d) => { const z = (x + y) / 2, m = f(z); if (!m) return; const q = ecart(a, m, b); if (q < PLI && d < PROFOND) return; if (d > 1) affine(x, a, z, m, d - 1); R.push(m); if (d > 1) affine(z, m, y, b, d - 1); };
  /* bord d'un intervalle où f existe : ln, racine */
  const bord = (x, y) => { let p = null; for (let i = 0; i < 18; i++) { const z = (x + y) / 2, m = f(z); if (m) { x = z; p = m; } else y = z; } const h = 0.15 * (haut - bas); return p && p[1] >= bas - h && p[1] <= haut + h ? p : null; };
  /* cherche un saut en gardant la moitié où l'écart est le plus grand */
  const saut = (x, a, y, b) => { for (let i = 0; i < 26; i++) { const z = (x + y) / 2, m = f(z); if (!m) return [a, b]; if (L(a, m) > L(m, b)) { y = z; b = m; } else { x = z; a = m; } if (L(a, b) < 1) return null; } return [a, b]; };
  for (let i = 0; i < n; i++) {
    const p = P[i], q = P[i + 1]; R.push(p); if (i === n - 1) break;
    if (p && q) {
      const l = L(p, q);
      if (l > SAUT) { const s = saut(X[i], p, X[i + 1], q); if (s) { if (visible(s[0])) R.push(s[0]); R.push(null); if (visible(s[1])) R.push(s[1]); continue; } }
      const t = (P[i - 1] && ecart(P[i - 1], p, q) > PLI) || (P[i + 2] && ecart(p, q, P[i + 2]) > PLI);
      if (t) affine(X[i], p, X[i + 1], q, PROFOND);
    } else if (p) { const z = bord(X[i], X[i + 1]); if (z) R.push(z); } else if (q) { const z = bord(X[i + 1], X[i]); if (z) R.push(z); }
  }
  return R;
}
