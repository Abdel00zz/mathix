/* Animations, dans l'esprit de Manim (3Blue1Brown) : des gestes qui portent sur un objet
   (tracer, écrire, faire pousser, amener, souligner) et une chronologie qui les enchaîne.
   Tout est fonction du temps : une image se calcule seule, sans dépendre de la précédente. */
import { ErreurTikz } from './expression.js';
import { coupe } from './lecture.js';

export const borne01 = x => (x > 0 ? (x < 1 ? x : 1) : 0); /* NaN donne 0 */
const lisse = t => t * t * t * (10 + t * (6 * t - 15));

/** Allures d'un mouvement : temps écoulé (0 à 1) → chemin parcouru. */
export const ALLURES = {
  lisse,
  lineaire: t => t,
  lance: t => 2 * lisse(t / 2), /* part doucement, arrive à pleine vitesse */
  pose: t => 2 * lisse((t + 1) / 2) - 1, /* part vite, se pose doucement */
  elastique: t => 1 - (1 - t) * 2 ** (-8 * t) * Math.cos((2 * Math.PI * t) / 0.32), /* oscille autour de l'arrivée, de moins en moins */
  rebond: t => { const u = t - 1; return 1 + u * u * (2.4 * u + 1.4); }, /* dépasse un peu, puis revient */
};
/** Aller et retour : 0 au début et à la fin, 1 au milieu. */
export const allerRetour = t => { t = borne01(t); return lisse(t < 0.5 ? 2 * t : 2 - 2 * t); };

/* ---------- chronologie ---------- */
/** « u=1, v=1 ~cascade 2s | k=2 ~rebond | 0.5s » → suite de temps joués l'un après l'autre. */
export function scenario(texte) {
  return String(texte).split('|').map(x => x.trim()).filter(Boolean).map(brut => {
    const S = { v: {}, duree: null, allure: 'lisse', cascade: false };
    const reste = brut.replace(/~\s*([A-Za-zéè]+)/g, (_, m) => {
      if (m === 'cascade') S.cascade = true; else if (Object.hasOwn(ALLURES, m)) S.allure = m; else throw new ErreurTikz(`Allure inconnue : ~${m} (${Object.keys(ALLURES).join(', ')}, cascade)`);
      return ' ';
    }).replace(/(^|[\s,])(\d*\.?\d+)\s*s(?=\s|,|$)/g, (_, a, d) => { S.duree = +d * 1000; return a; });
    for (const q of coupe(reste, ',').map(x => x.trim()).filter(Boolean)) {
      const m = /^\\?([A-Za-z]\w*)\s*=\s*(?:\(\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*\)|(-?[\d.]+))$/.exec(q), x = m && (m[4] === undefined ? [+m[2], +m[3]] : +m[4]);
      if (!m || ![].concat(x).every(isFinite)) throw new ErreurTikz(`Mouvement illisible : « ${q} »`);
      S.v[m[1]] = x;
    }
    return S;
  });
}

const RETARD = 0.3; /* en cascade, chaque mouvement part quand le précédent en est à 30 % */
const pareil = (a, b) => (Array.isArray(a) ? a[0] === b[0] && a[1] === b[1] : a === b);
const entre = (a, b, e) => (Array.isArray(a) ? [a[0] + (b[0] - a[0]) * e, a[1] + (b[1] - a[1]) * e] : a + (b - a) * e);

/** Met une suite de temps bout à bout à partir des valeurs `depart` ; une variable absente de `depart` est ignorée. */
export function chronologie(suite, depart, defaut = 1200) {
  const M = [], ici = { ...depart }; let t = 0;
  for (const s of suite) {
    const noms = Object.keys(s.v || {}).filter(n => ici[n] !== undefined && Array.isArray(ici[n]) === Array.isArray(s.v[n]) && [].concat(s.v[n]).every(isFinite)), bouge = noms.filter(n => !pareil(ici[n], s.v[n]));
    if (!bouge.length) { if (!noms.length && s.duree) t += s.duree; continue; } /* sans mouvement : une attente, si elle est demandée */
    const d = Math.max(1, s.duree || defaut), pas = s.cascade ? d * RETARD : 0;
    bouge.forEach((n, i) => { M.push({ n, a: ici[n], b: s.v[n], t0: t + i * pas, d, f: ALLURES[s.allure] || lisse }); ici[n] = s.v[n]; });
    t += d + pas * (bouge.length - 1);
  }
  return {
    duree: t, fin: ici, mouvements: M,
    /** Valeurs à l'instant t. */
    a(t) {
      const r = {};
      for (const m of M) { if (t < m.t0 && m.n in r) continue; const q = borne01((t - m.t0) / m.d); r[m.n] = q <= 0 ? m.a : q >= 1 ? m.b : entre(m.a, m.b, m.f(q)); }
      return r;
    },
    /** Temps mort à partir de t : rien ne bouge avant ce délai. */
    repos(t) { let r = Math.max(0, this.duree - t); for (const m of M) { if (t >= m.t0 && t < m.t0 + m.d) return 0; if (m.t0 > t) r = Math.min(r, m.t0 - t); } return r; },
  };
}

/* ---------- gestes ---------- */
const mel = (a, b, t) => [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t];
const N = 14;
/* Longueur d'un tronçon, et paramètre atteint à une longueur donnée. */
function mesure(p, z) {
  if (!z.c1) { const L = Math.hypot(z.p[0] - p[0], z.p[1] - p[1]); return { p, z, L, en: l => (L ? l / L : 1) }; }
  const C = [0]; let a = p;
  for (let i = 1; i <= N; i++) { const t = i / N, u = 1 - t, k = [u * u * u, 3 * u * u * t, 3 * u * t * t, t * t * t], b = [0, 1].map(j => k[0] * p[j] + k[1] * z.c1[j] + k[2] * z.c2[j] + k[3] * z.p[j]); C.push(C[i - 1] + Math.hypot(b[0] - a[0], b[1] - a[1])); a = b; }
  const L = C[N];
  return { p, z, L, en(l) { if (l <= 0) return 0; if (l >= L) return 1; let i = 1; while (C[i] < l) i++; return (i - 1 + (l - C[i - 1]) / (C[i] - C[i - 1] || 1)) / N; } };
}
/* Morceau d'un tronçon entre deux paramètres (de Casteljau, exact). */
function morceau({ p, z }, t0, t1) {
  if (!z.c1) return { p0: mel(p, z.p, t0), g: { p: t1 >= 1 ? z.p : mel(p, z.p, t1) } };
  const gauche = (a, b, c, d, t) => { const x = mel(a, b, t), y = mel(b, c, t), w = mel(c, d, t), u = mel(x, y, t), v = mel(y, w, t); return [a, x, u, mel(u, v, t), v, w, d]; };
  const g = gauche(p, z.c1, z.c2, z.p, t1), h = gauche(g[0], g[1], g[2], g[3], t1 ? t0 / t1 : 0);
  return { p0: h[3], g: { c1: h[4], c2: h[5], p: h[6] } };
}
/** Portion [a, b] d'un ensemble de sous-chemins, en part de la longueur totale. Renvoie { S, L } (L : longueur gardée). */
export function portion(S, a, b) {
  const M = S.map(q => { let p = q.p0; const R = q.g.map(z => { const m = mesure(p, z); p = z.p; return m; }); if (q.ferme && Math.hypot(p[0] - q.p0[0], p[1] - q.p0[1]) > 1e-9) R.push(mesure(p, { p: q.p0 })); return R; });
  let T = 0; for (const R of M) for (const m of R) T += m.L;
  a = borne01(a); b = borne01(b);
  if (a <= 0 && b >= 1) return { S, L: T };
  const A = a * T, B = b * T, R = []; if (B - A < 1e-6) return { S: R, L: 0 };
  let pos = 0;
  M.forEach((l, i) => {
    const debut = pos, long = l.reduce((x, m) => x + m.L, 0);
    if (A <= debut && B >= debut + long - 1e-9) { R.push(S[i]); pos += long; return; }
    let q = null;
    for (const m of l) { const x = Math.max(A, pos), y = Math.min(B, pos + m.L); if (y - x > 1e-9) { const c = morceau(m, m.en(x - pos), m.en(y - pos)); if (!q) R.push((q = { p0: c.p0, g: [] })); q.g.push(c.g); } pos += m.L; }
  });
  return { S: R, L: B - A };
}

/* ---------- métamorphose ---------- */
/* Une ligne brisée vue comme un parcours : en(t) pour t de 0 à 1, à vitesse constante. */
function parcours(L) {
  const C = [0]; for (let i = 1; i < L.length; i++) C.push(C[i - 1] + Math.hypot(L[i][0] - L[i - 1][0], L[i][1] - L[i - 1][1]));
  const T = C.at(-1) || 1e-9, ferme = L.length > 2 && Math.hypot(L[0][0] - L.at(-1)[0], L[0][1] - L.at(-1)[1]) < 1e-6 * T + 1e-9; let aire = 0;
  for (let i = 1; i < L.length; i++) aire += L[i - 1][0] * L[i][1] - L[i][0] * L[i - 1][1];
  return { ferme, aire, sommets: C.map(c => c / T), en(t) { const l = Math.max(0, Math.min(1, t)) * T; let a = 0, b = C.length - 1; if (!b) return L[0]; while (b - a > 1) { const m = (a + b) >> 1; if (C[m] <= l) a = m; else b = m; } return mel(L[a], L[b], (l - C[a]) / (C[b] - C[a] || 1)); } };
}
const tour = t => t - Math.floor(t);
/** Passe de la ligne A à la ligne B. Deux contours fermés tournent dans le même sens et partent du même côté ; les coins des deux sont gardés. */
export function metamorphose(A, B, u) {
  const a = parcours(A), b = parcours(B), rond = a.ferme && b.ferme; let sens = 1, dec = 0;
  if (rond) {
    if (a.aire * b.aire < 0) sens = -1;
    const milieu = L => L.reduce((s, p) => [s[0] + p[0] / L.length, s[1] + p[1] / L.length], [0, 0]), ca = milieu(A), cb = milieu(B); let min = Infinity;
    for (let j = 0; j < 48; j++) { let s = 0; for (let i = 0; i < 24; i++) { const p = a.en(i / 24), q = b.en(tour(sens * (i / 24) + j / 48)); s += (p[0] - ca[0] - q[0] + cb[0]) ** 2 + (p[1] - ca[1] - q[1] + cb[1]) ** 2; } if (s < min - 1e-9) { min = s; dec = j / 48; } }
  }
  const T = new Set([0, 1]); for (let i = 1; i < 48; i++) T.add(i / 48); a.sommets.forEach(t => T.add(t)); b.sommets.forEach(t => T.add(rond ? tour(sens * (t - dec)) : t));
  const R = []; let der = -1; for (const t of [...T].sort((x, y) => x - y)) { if (t - der < 1e-7) continue; der = t; R.push(mel(a.en(t), b.en(rond ? (sens * t + dec === 1 ? 1 : tour(sens * t + dec)) : t), u)); }
  return { p0: R[0], g: R.slice(1).map(p => ({ p })), ferme: rond ? 1 : 0 };
}
