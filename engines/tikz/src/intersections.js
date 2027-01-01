/* Où deux chemins se rencontrent (bibliothèque intersections). Les lignes brisées donnent les endroits à regarder ; la place exacte
   vient ensuite des droites et des arcs eux-mêmes. Un contact sans traversée, droite tangente ou cercles tangents, compte pour un
   seul point : sur des lignes brisées il disparaît, ou se dédouble. */
import { bez, dist, segments } from './geometrie.js';

const PAS = 40, MEME = 1e-3; /* découpage d'un arc, comme aplatit(S, 40) ; deux points plus proches, en cm, n'en font qu'un */
/* Jeu d'un contact, en pixels : à côté, ou d'un peu de trop. Un graphe est déjà arrondi à 0,12 px près (courbes.rs). */
const JEU = { net: [0.03, 0.004], trace: [0.12, 0.05] };
const vec = (a, b) => a[0] * b[1] - a[1] * b[0], sca = (a, b) => a[0] * b[0] + a[1] * b[1], moins = (a, b) => [a[0] - b[0], a[1] - b[1]];

/** Un trait droit ou un arc : sa place, sa vitesse et son accélération en t, sa ligne brisée, et son rang dans le chemin. */
function element(a, z, rang, bouts) {
  const b = z.p, [p, q] = [z.c1, z.c2], n = p ? PAS : 1, L = Array.from({ length: n + 1 }, (_, i) => (i === 0 ? a : i === n ? b : bez(a, p, q, b, i / n)));
  const m = (u, v, w) => [0, 1].map(j => 3 * (u * (p[j] - a[j]) + v * (q[j] - p[j]) + w * (b[j] - q[j]))), d = moins(b, a);
  const E = { n, L, rang, bouts, net: !z.trace, en: p ? t => bez(a, p, q, b, t) : t => [a[0] + t * d[0], a[1] + t * d[1]],
    d1: p ? t => m((1 - t) ** 2, 2 * t * (1 - t), t * t) : () => d, d2: p ? t => m(2 * t - 2, 2 - 4 * t, 2 * t) : () => [0, 0] };
  E.fleche = p ? Math.max(...[0.1, 0.3, 0.5, 0.7, 0.9].map(t => Math.hypot(...E.d2(t)))) / 8 / n ** 2 : 0;
  E.boite = [0, 1].map(j => [Math.min(...L.map(x => x[j])), Math.max(...L.map(x => x[j]))]);
  return E;
}
function elements(S) {
  const R = []; let rang = 0;
  for (const s of S) {
    const G = s.ferme && dist(s.g.at(-1).p, s.p0) > 1e-9 ? [...s.g, { p: s.p0 }] : s.g; let a = s.p0;
    G.forEach((z, i) => { if (dist(a, z.p) > 1e-9 || z.c1) { const E = element(a, z, rang, [!s.ferme && i === 0, !s.ferme && i === G.length - 1]); R.push(E); rang += E.n; } a = z.p; });
  }
  return R;
}
const dans = t => t > -1e-6 && t < 1 + 1e-6, borne = t => Math.min(1, Math.max(0, t));
const loinDe = ([a, b], [c, d], j) => a - j > d || c - j > b;

/** Newton à deux inconnues : F(t, u) → [valeurs, dérivées en t, dérivées en u]. */
function newton(F, t, u) {
  for (let i = 0; i < 24; i++) {
    const [f, a, b] = F(t, u), det = vec(a, b); if (!(Math.abs(det) > 1e-14 * (Math.hypot(...a) * Math.hypot(...b) + 1e-300))) return null;
    const dt = vec(b, f) / det, du = vec(f, a) / det; t += Math.max(-0.5, Math.min(0.5, dt)); u += Math.max(-0.5, Math.min(0.5, du));
    if (!(Math.abs(t) < 3 && Math.abs(u) < 3)) return null;
    if (Math.abs(dt) + Math.abs(du) < 1e-12) return [t, u];
  }
  return null;
}
/** Le croisement proche de (t, u), ou null. */
function croisement(E, F, t, u) {
  const r = newton((t, u) => [moins(E.en(t), F.en(u)), E.d1(t), F.d1(u).map(x => -x)], t, u);
  if (!r || !dans(r[0]) || !dans(r[1]) || dist(E.en(r[0]), F.en(r[1])) > 1e-9) return null;
  const a = E.d1(r[0]), b = F.d1(r[1]); return Math.abs(vec(a, b)) > 1e-6 * Math.hypot(...a) * Math.hypot(...b) ? r.map(borne) : null; /* confondus : ils ne se croisent pas */
}
/** Là où les deux tracés sont parallèles, l'un en face de l'autre : { t, u, ecart, rayon } ; `rayon` : où ils se croiseraient de part et d'autre. */
function face(E, F, t, u) {
  const r = newton((t, u) => { const d = moins(E.en(t), F.en(u)), a = E.d1(t), b = F.d1(u), a2 = E.d2(t), b2 = F.d2(u); return [[sca(d, a), vec(a, b)], [sca(a, a) + sca(d, a2), vec(a2, b)], [-sca(b, a), vec(a, b2)]]; }, t, u);
  if (!r || !dans(r[0]) || !dans(r[1])) return null;
  [t, u] = r.map(borne); const a = E.d1(t), b = F.d1(u), la = Math.hypot(...a), lb = Math.hypot(...b), ecart = dist(E.en(t), F.en(u));
  const courbure = Math.abs(vec(a, E.d2(t)) / la ** 3 - (Math.sign(sca(a, b)) * vec(b, F.d2(u))) / lb ** 3);
  return courbure > 1e-3 ? { t, u, ecart, rayon: Math.sqrt((2 * ecart) / courbure), la, lb: lb * Math.sign(sca(a, b)) } : null;
}
/** La distance d'un point à un élément : [u, écart]. */
function pied(F, p) {
  let u = 0, m = Infinity; for (let i = 0; i <= F.n; i++) { const d = dist(p, F.L[i]); if (d < m) { m = d; u = i / F.n; } }
  if (F.n === 1) { const d = F.d1(0); u = borne(sca(moins(p, F.L[0]), d) / sca(d, d)); } else for (let i = 0; i < 6; i++) { const d = moins(F.en(u), p), a = F.d1(u), q = sca(a, a) + sca(d, F.d2(u)); if (q > 1e-14) u = borne(u - sca(d, a) / q); }
  return [u, dist(p, F.en(u))];
}

/** Les points communs de deux chemins, dans l'ordre du premier : { p, a, b }, a et b étant leur avancée sur chacun. k : pixels par cm. */
export function rencontres(SA, SB, k) {
  const A = elements(SA), B = elements(SB), X = [], T = [], jeu = (E, F) => JEU[E.net && F.net ? 'net' : 'trace'].map(x => x / k);
  const note = (L, E, F, t, u, plus) => { const p = E.en(t); if (!L.some(z => dist(z.p, p) < MEME)) L.push({ p, a: E.rang + t * E.n, b: F.rang + u * F.n, ...plus }); };
  for (const E of A) for (const F of B) {
    const [cote, trop] = jeu(E, F), j = E.fleche + F.fleche + cote; if (loinDe(E.boite[0], F.boite[0], j) || loinDe(E.boite[1], F.boite[1], j)) continue;
    const vus = new Set();
    for (let i = 0; i < E.n; i++) {
      const p = E.L[i], q = E.L[i + 1], x = [Math.min(p[0], q[0]), Math.max(p[0], q[0])], y = [Math.min(p[1], q[1]), Math.max(p[1], q[1])];
      for (let l = 0; l < F.n; l++) {
        const r = F.L[l], s = F.L[l + 1]; if (loinDe(x, [Math.min(r[0], s[0]), Math.max(r[0], s[0])], j) || loinDe(y, [Math.min(r[1], s[1]), Math.max(r[1], s[1])], j)) continue;
        const z = segments(p, q, r, s), d = moins(q, p), e = moins(s, r), t0 = (i + (z ? dist(p, z) / dist(p, q) : 0.5)) / E.n, u0 = (l + (z ? dist(r, z) / dist(r, s) : 0.5)) / F.n;
        if (z) { const c = E.n + F.n === 2 ? [t0, u0] : croisement(E, F, t0, u0); if (c) note(X, E, F, ...c); }
        if (E.n + F.n > 2 && Math.abs(vec(d, e)) < 0.2 * Math.hypot(...d) * Math.hypot(...e)) {
          const c = face(E, F, t0, u0); if (!c || c.ecart > j) continue;
          const cle = Math.round(c.t * 1e5); if (vus.has(cle)) continue; vus.add(cle);
          /* un peu trop : les deux croisements sont plus serrés que le découpage */
          if (c.ecart > trop) for (const s of [-1, 1]) { const w = croisement(E, F, c.t + (s * c.rayon) / c.la, c.u + (s * c.rayon) / c.lb); if (w) note(X, E, F, ...w); }
          if (c.ecart <= cote) note(T, E, F, c.t, c.u, c);
        }
      }
    }
  }
  for (const c of T) {
    const pres = X.filter(z => dist(z.p, c.p) <= 1.2 * c.rayon + MEME);
    if (c.ecart <= jeu(c, c)[1] || !pres.length) { for (const z of pres) X.splice(X.indexOf(z), 1); X.push(c); }
  }
  /* un segment qui s'arrête sur l'autre chemin, aux arrondis de l'auteur près */
  for (const [P, Q, dos] of [[A, B, false], [B, A, true]]) for (const E of P) E.bouts.forEach((libre, t) => {
    if (!libre) return; const p = E.en(t);
    for (const F of Q) { const [cote] = jeu(E, F); if (loinDe([p[0], p[0]], F.boite[0], cote) || loinDe([p[1], p[1]], F.boite[1], cote)) continue; const [u, e] = pied(F, p); if (e <= cote && !X.some(z => dist(z.p, p) < Math.max(MEME, 5 * cote))) { if (dos) note(X, F, E, u, t); else note(X, E, F, t, u); } }
  });
  /* l'ordre de TikZ : morceau par morceau du premier chemin, puis du second */
  const rang = x => Math.max(0, Math.ceil(x - 1e-6) - 1);
  return X.sort((z, w) => rang(z.a) - rang(w.a) || rang(z.b) - rang(w.b) || z.a - w.a);
}
