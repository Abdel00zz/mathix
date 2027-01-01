/* Le cœur de calcul des figures, écrit en Rust (engines/rust/figure_engine) : placement des
   étiquettes, courbes lisses, lisibilité. On échange des suites de nombres.
   Sans lui (vieux navigateur, fichier absent), chaque fonction rend null : la figure se dessine
   comme l'auteur l'a écrite, étiquettes à leur place et courbes en ligne brisée fine. */
const VERSION = 2;
let E = null;

function demande(T, octets) {
  if (!E) return null;
  const o = new Uint8Array(Float64Array.from(T).buffer), p = E.alloc(o.length);
  try {
    new Uint8Array(E.memory.buffer, p, o.length).set(o);
    E.process(p, o.length);
    const n = E.out_len();
    const S = n ? E.memory.buffer.slice(E.out_ptr(), E.out_ptr() + n) : null;
    return S && (octets ? new Uint8Array(S) : new Float64Array(S));
  } catch (e) { E = null; if (typeof console !== 'undefined') console.warn('[mathix-tikz] cœur Rust arrêté', e); return null; } finally { E?.dealloc(p, o.length); }
}
/** exports : le module WebAssembly déjà instancié. Faux si sa version n'est pas la bonne. */
export function brancherCoeur(exports) { E = exports; if (demande([0])?.[0] !== VERSION) E = null; return !!E; }
export const coeurPret = () => !!E;
let charge = null;
/** Charge le cœur une fois ; la promesse est toujours tenue. `source` : son adresse, ou une réponse déjà demandée. Sans elle, le fichier posé à côté du moteur. */
export function chargerCoeur(source) {
  if (E || typeof WebAssembly === 'undefined') return Promise.resolve(!!E);
  return (charge ??= Promise.resolve(source ?? new URL('figure_engine.wasm', import.meta.url).href).then(s => (typeof s === 'string' ? fetch(s) : s)).then(r => { if (!r.ok) throw new Error(`cœur des figures : ${r.status}`); return r.arrayBuffer(); })
    .then(b => WebAssembly.instantiate(b, {})).then(({ instance }) => brancherCoeur(instance.exports))
    .catch(e => { charge = null; if (typeof console !== 'undefined') console.warn('[mathix-tikz]', e); return false; }));
}

/** Le cœur renvoie le cardinal puis les k numéros de chaque issue retenue.
    Un ancien cœur sans l'opération 4 laisse le relais au moteur local. */
export function tiragesRust(parametres) { return demande([4, ...parametres]); }
export function experienceRust(parametres) { return demande([6, ...parametres]); }

/** R, hauteur signée et deux angles en radians dans le repère du plan. */
export function sectionRust(r, h, elevation, angle) {
  const a = demande([7, r, h, elevation, angle]);
  return a?.length === 10 ? a : null;
}

/* ---------- surfaces, groupes, treillis (surface.rs, groupes.rs, rangement.rs) ---------- */
export const nappeRust = parametres => demande([8, ...parametres]);
export const courbesRust = parametres => demande([9, ...parametres]);
export const repereRust = parametres => demande([10, ...parametres]);
export const groupeRust = parametres => demande([11, ...parametres]);
export const rangementRust = parametres => demande([12, ...parametres]);
export const frenetRust = parametres => demande([13, ...parametres]);
export const peintureRust = parametres => { const q = new Array(parametres.length + 1); q[0] = 14; for (let i = 0; i < parametres.length; i++) q[i + 1] = parametres[i]; return demande(q); };
export const partageRust = parametres => demande([15, ...parametres]);
export const cayleyRust = parametres => demande([16, ...parametres]);
export const niveauxRust = parametres => demande([17, ...parametres]);
/** Un octet par pixel, puis les tracés (fractales.rs). */
export const imageRust = parametres => demande([18, ...parametres], true);
export const fractaleRust = parametres => demande([19, ...parametres]);

/* ---------- courbes ---------- */
const TOL = 0.12, COIN = 24; /* pixels ; degrés */
/** Points en pixels → { p0, g: tronçons de Bézier { c1, c2, p } }, ou null. Au-delà de `coin` degrés, un angle reste un angle. */
export function lisse(L, coin = COIN) {
  if (!E || L.length < 4) return null;
  const T = [2, TOL, coin]; for (const p of L) T.push(p[0], p[1]);
  return decodeCourbe(demande(T));
}

/** Calcul et ajustement des graphes en un seul passage vers le cœur. */
export function grapheRust(n, a, b, k, matrice, code) {
  return decodeCourbe(demande([5, n, a, b, k, ...matrice, ...code]));
}

function decodeCourbe(r) {
  if (!r || r.length < 8 || r.length % 6 !== 2) return null;
  const G = []; for (let i = 2; i + 5 < r.length; i += 6) G.push({ c1: [r[i], r[i + 1]], c2: [r[i + 2], r[i + 3]], p: [r[i + 4], r[i + 5]] });
  return { p0: [r[0], r[1]], g: G };
}

/* ---------- la figure vue par le cœur ---------- */
const NOMBRE = /[-+]?\d+(?:(?:\{,\}|[.,])\d+)?/g;
/** Nom stable d'une étiquette d'une image à l'autre : sa ligne, son texte sans ses valeurs, son rang. */
export function cles(E_) {
  const n = new Map();
  return E_.map(e => { const c = `${e.li}|${e.tx.replace(NOMBRE, '0')}` + (e.repere ? '|'+e.repere : ''), k = (n.get(c) || 0) + 1; n.set(c, k); return `${c}|${k}`; });
}
const MEMO = new WeakMap();
const I = [1, 0, 0, 1, 0, 0];
export const mul = (a, b) => [a[0] * b[0] + a[2] * b[1], a[1] * b[0] + a[3] * b[1], a[0] * b[2] + a[2] * b[3], a[1] * b[2] + a[3] * b[3], a[0] * b[4] + a[2] * b[5] + a[4], a[1] * b[4] + a[3] * b[5] + a[5]];
/* « translate(3 4) rotate(20) scale(1.1) » → matrice */
export function matrice(t) {
  let m = I;
  for (const q of t.matchAll(/(translate|rotate|scale)\(([^)]*)\)/g)) {
    const v = q[2].split(/[\s,]+/).filter(Boolean).map(Number);
    if (q[1] === 'translate') m = mul(m, [1, 0, 0, 1, v[0], v[1] || 0]);
    else if (q[1] === 'scale') m = mul(m, [v[0], 0, 0, v[1] ?? v[0], 0, 0]);
    else { const a = (v[0] * Math.PI) / 180, c = Math.cos(a), s = Math.sin(a), r = [c, s, -s, c, 0, 0]; m = mul(m, v.length > 2 ? mul(mul([1, 0, 0, 1, v[1], v[2]], r), [1, 0, 0, 1, -v[1], -v[2]]) : r); }
  }
  return m;
}
/* Lignes brisées d'un élément SVG, dans son propre repère. */
export function lignes(n) {
  let R = MEMO.get(n); if (R) return R;
  R = []; const a = n.a || {}, rond = (cx, cy, rx, ry) => R.push(Array.from({ length: 21 }, (_, i) => [cx + rx * Math.cos((i * Math.PI) / 10), cy + ry * Math.sin((i * Math.PI) / 10)]));
  if (n.t === 'circle') rond(+a.cx, +a.cy, +a.r, +a.r); else if (n.t === 'ellipse') rond(+a.cx, +a.cy, +a.rx, +a.ry);
  else if (n.t === 'rect') { const [x, y, w, h] = [+a.x || 0, +a.y || 0, +a.width, +a.height]; R.push([[x, y], [x + w, y], [x + w, y + h], [x, y + h], [x, y]]); } else if (n.t === 'path' && a.d) {
    const T = a.d.match(/[A-Za-z]|-?\d*\.?\d+(?:e-?\d+)?/g) || []; let L = null, c = '', p = [0, 0], i = 0; const v = () => +T[i++];
    while (i < T.length) {
      if (/[A-Za-z]/.test(T[i])) c = T[i++];
      if (c === 'M') { p = [v(), v()]; R.push((L = [p])); c = 'L'; } else if (c === 'L') { p = [v(), v()]; L?.push(p); } else if (c === 'h') { p = [p[0] + v(), p[1]]; L?.push(p); } else if (c === 'H') { p = [v(), p[1]]; L?.push(p); } else if (c === 'v') { p = [p[0], p[1] + v()]; L?.push(p); } else if (c === 'V') { p = [p[0], v()]; L?.push(p); } else if (c === 'C') {
        const [x1, y1, x2, y2, x, y] = [v(), v(), v(), v(), v(), v()], d = Math.hypot(x - p[0], y - p[1]), k = d < 12 ? 3 : d < 60 ? 6 : 10;
        for (let j = 1; j <= k; j++) { const t = j / k, u = 1 - t; L?.push([u * u * u * p[0] + 3 * u * u * t * x1 + 3 * u * t * t * x2 + t * t * t * x, u * u * u * p[1] + 3 * u * u * t * y1 + 3 * u * t * t * y2 + t * t * t * y]); } p = [x, y];
      } else if (c === 'Q') { /* coin arrondi */
        const [x1, y1, x, y] = [v(), v(), v(), v()]; for (const t of [1 / 3, 2 / 3, 1]) { const u = 1 - t; L?.push([u * u * p[0] + 2 * u * t * x1 + t * t * x, u * u * p[1] + 2 * u * t * y1 + t * t * y]); } p = [x, y];
      } else if (c === 'Z' || c === 'z') { if (L) { L.push(L[0]); p = L[0]; } c = ''; } else break; /* une commande que le moteur n'écrit pas */
    }
  }
  MEMO.set(n, R); return R;
}
export const lumi = c => { const m = /rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)/.exec(c || ''); return m ? (0.299 * m[1] + 0.587 * m[2] + 0.114 * m[3]) / 255 : null; };
/* Un petit rond, plein ou vide : la marque d'un point. Renvoie son centre, ou null (une pointe de flèche, une croix). */
function pastille(L) {
  let x0 = Infinity, x1 = -Infinity, y0 = Infinity, y1 = -Infinity; for (const p of L) { x0 = Math.min(x0, p[0]); x1 = Math.max(x1, p[0]); y0 = Math.min(y0, p[1]); y1 = Math.max(y1, p[1]); }
  const d = Math.max(x1 - x0, y1 - y0), c = [(x0 + x1) / 2, (y0 + y1) / 2]; if (!(d > 1.5 && d < 16) || L.length < 9) return null;
  for (const p of L) if (Math.abs(Math.hypot(p[0] - c[0], p[1] - c[1]) - d / 2) > 0.12 * d) return null; return c;
}
/* Le rectangle que ce contour rempli couvre à coup sûr : lui-même s'il est droit, le carré inscrit d'un disque ou d'une ellipse. Un triangle n'en donne pas. */
const cadreOpaque = L => {
  let x0 = Infinity, x1 = -Infinity, y0 = Infinity, y1 = -Infinity, A = 0;
  L.forEach((p, i) => { const q = L[i + 1] || L[0]; A += p[0] * q[1] - q[0] * p[1]; x0 = Math.min(x0, p[0]); x1 = Math.max(x1, p[0]); y0 = Math.min(y0, p[1]); y1 = Math.max(y1, p[1]); });
  const w = x1 - x0, h = y1 - y0, plein = Math.abs(A) / 2 / (w * h || 1);
  if (plein > 0.93) return [x0, y0, x1, y1];
  return Math.abs(plein - Math.PI / 4) < 0.02 ? [x0 + 0.146 * w, y0 + 0.146 * h, x1 - 0.146 * w, y1 - 0.146 * h] : null;
};
/** Traits et surfaces visibles : { poids, plein, L }. `papier` : clarté du fond, de 0 à 1. `recueil` : reçoit le centre des points
    marqués, et les fonds opaques avec le nombre de traits qu'ils cachent. */
export function traits(svg, papier = 1, detail = false, recueil = null) {
  const R = [], force = c => { const l = lumi(c); return l === null ? (c === '#000' ? papier : 0) : Math.min(1, Math.abs(papier - l) * 1.25); };
  const visite = (N, m, op) => {
    for (const n of N) {
      const a = n.a || {}, o = op * (a.opacity ?? 1), M = a.transform ? mul(m, matrice(a.transform)) : m; if (o < 0.03) continue;
      if (n.t === 'g') { visite(n.e || [], M, o); continue; }
      const T = n.filet ? n.filet * o : a.stroke && a.stroke !== 'none' ? force(a.stroke) * o * (a['stroke-opacity'] ?? 1) * Math.min(1, 0.45 + 0.4 * (a['stroke-width'] || 1)) : 0;
      const F = a.fill && a.fill !== 'none' ? (a.fill.startsWith('url') ? 0.3 : force(a.fill)) * o * (a['fill-opacity'] ?? 1) : 0; const fond = recueil?.fonds && !n.filet && /^(?:#|rgb\()/.test(a.fill) && o * (a['fill-opacity'] ?? 1) > 0.95; if (T < 0.03 && F < 0.03 && !fond) continue;
      const debut = R.length;
      for (const l of lignes(n)) {
        if (l.length < 2) continue; const L = M === I ? l : l.map(p => [M[0] * p[0] + M[2] * p[1] + M[4], M[1] * p[0] + M[3] * p[1] + M[5]]);
        if (recueil?.marques && (T >= 0.03 || F >= 0.03)) { const c = pastille(L); if (c) recueil.marques.push(c); }
        if (fond) { const c = cadreOpaque(L); if (c) recueil.fonds.push([R.length, ...c]); }
        if (T >= 0.03) R.push({ poids: T, plein: 0, L });
        if (F >= 0.03) {
          let x0 = Infinity, x1 = -Infinity, y0 = Infinity, y1 = -Infinity; for (const p of L) { x0 = Math.min(x0, p[0]); x1 = Math.max(x1, p[0]); y0 = Math.min(y0, p[1]); y1 = Math.max(y1, p[1]); }
          /* un point ou une pointe de flèche gêne comme un trait épais ; une surface, par son bord seulement */
          if (Math.max(x1 - x0, y1 - y0) < 16) { const x = (x0 + x1) / 2, y = (y0 + y1) / 2; R.push({ poids: Math.min(1, F * 1.4), plein: 0, L }, { poids: F, plein: 0, L: [[x0, y], [x1, y]] }, { poids: F, plein: 0, L: [[x, y0], [x, y1]] }); } else R.push({ poids: F, plein: 1, L });
        }
      }
      if (detail) for (let j = debut; j < R.length; j++) {
        R[j].rang = j; R[j].rayon = T ? 0.5 * (+a['stroke-width'] || 1) * Math.hypot(M[0], M[1]) : 0;
      }
    }
  };
  visite(svg, I, 1); return R;
}

/* Une zone interdite [x0, y0, x1, y1], le bouton de lecture par exemple : des barreaux serrés. */
const barreau = ([x0, y0, x1, y1]) => [0, 1, 2, 3].map(i => ({ poids: 1, plein: 0, L: [[x0, y0 + ((y1 - y0) * i) / 3], [x1, y0 + ((y1 - y0) * i) / 3]] }));
/** Le nom d'un point : A, M', C_1, Ω. */
export const nomPoint = /^\$?(?:[A-ZΑ-Ω]|\\(?:Omega|Delta|Gamma|Sigma|Phi|Theta|Psi|Lambda|Xi|Upsilon|Pi))(?:['′]+|_\{?[A-Za-z0-9]+\}?)?\$?$/u;
/** Haut et bas des lettres depuis le centre de l'étiquette, avant rotation : mesurés quand elles débordent, sinon les huit dixièmes de la ligne. */
export const lettres = e => { const z = Math.abs(e.z ?? 1); return e.en ? [e.en[0] * z, e.en[1] * z] : [-0.4 * e.h * z, 0.4 * e.h * z]; };
/* Une demande : cadre, taille du texte, étiquettes, puis chaque état. `fin` : avec l'encre des lettres et les points visibles. */
function decris(op, scenes, cadre, taille, papier, reserve, fin) {
  const num = new Map(), ET = [], K = [], S = scenes.map(s => cles(s.etiquettes));
  scenes.forEach((s, j) => s.etiquettes.forEach((e, i) => {
    const c = S[j][i]; let r = num.get(c); if (r === undefined) { num.set(c, (r = ET.length)); K.push(c); ET.push({ mv: e.mv || 0, axe: fin && e.repere?.[1] === ':', v: e.v || [0, 0], w: 0, h: 0, a: 0, b: 0, nom: nomPoint.test(e.tx) ? 1 : 0 }); }
    const a = e.rot ? (e.rot * Math.PI) / 180 : 0, C = Math.abs(Math.cos(a)), Q = Math.abs(Math.sin(a)), z = e.z ?? 1, t = ET[r]; t.w = Math.max(t.w, (e.w * C + e.h * Q) * z); t.h = Math.max(t.h, (e.w * Q + e.h * C) * z); t.mv = Math.min(t.mv, e.mv || 0);
    if (fin) { const [u, v] = lettres(e), q = 0.4 * e.w * Q * z + 0.5 * (v - u) * C, m = e.rot ? ((u + v) / 2) * Math.cos(a) : 0; t.a = Math.min(t.a, e.rot ? m - q : u); t.b = Math.max(t.b, e.rot ? m + q : v); }
  }));
  /* dans une boucle dont le nombre de tours change, le rang ne désigne plus la même étiquette : elle reste en place */
  const N = new Map(), G = c => c.slice(0, c.lastIndexOf('|')); S.forEach(C => { const n = new Map(); C.forEach(c => n.set(G(c), (n.get(G(c)) || 0) + 1)); for (const [g, x] of n) N.set(g, N.has(g) && N.get(g) !== x ? NaN : x); });
  K.forEach((c, i) => { if (Number.isNaN(N.get(G(c)))) ET[i].mv = 0; });
  /* plusieurs nombres écrits par la même ligne : une graduation, elle reste en face de son trait */
  const NB = /^\$?\s*[-+]?\s*(?:\\[dt]?frac\s*\{[^{}]*\}\s*\{[^{}]*\}|[\d.,{}\s]*\d[\d.,{}\s]*(?:\\pi)?|\\pi)\s*\$?$/, L0 = new Map(); K.forEach((c, i) => { const [li, tx] = c.split('|'); if (NB.test(tx.replace(/^(?:\s*\\(?:tiny|scriptsize|footnotesize|small|normalsize|large)\b)+\s*/, ''))) { if (!L0.has(li)) L0.set(li, []); L0.get(li).push(i); } });
  for (const l of L0.values()) if (l.length > 1) for (const i of l) if (ET[i].mv) ET[i].mv = 3;
  const T = [op, ...cadre, taille, ET.length]; for (const e of ET) { T.push(e.axe && !e.mv ? 4 : e.mv, e.v[0], e.v[1], e.w, e.h); if (fin) T.push(e.a, e.b, e.nom); }
  T.push(scenes.length);
  scenes.forEach((s, j) => {
    T.push(s.etiquettes.length); s.etiquettes.forEach((e, i) => { T.push(num.get(S[j][i]), e.x, e.y, e.mor ? 0 : e.part === 0 ? 0 : (e.op ?? 1), e.w * (e.z ?? 1), e.h * (e.z ?? 1), (e.rot || 0) * Math.PI / 180); if (fin) T.push(...lettres(e)); });
    const P = fin ? { marques: [], fonds: [] } : null, L = traits(s.svg, papier, false, P); if (reserve) L.push(...barreau(reserve)); T.push(L.length); for (const t of L) { T.push(t.poids, t.plein, t.L.length); for (const p of t.L) T.push(p[0], p[1]); }
    if (fin) { T.push(P.marques.length, ...P.marques.flat(), P.fonds.length, ...P.fonds.flat()); }
  });
  return { T, K };
}
/**
 * Cherche une place où chaque étiquette se lit, la même dans toutes les scènes.
 * Renvoie { poses: Map(clé → {x, y, halo, z, rang}), marges: [g, h, d, b], avant, apres }, ou null. `rang` : rangée avec ses voisines,
 * un nom dessus, un nom dessous ; son nouveau côté est voulu. Un cœur d'avant la version 3.19
 * ne connaît pas la demande fine : il reçoit l'ancienne, et la figure garde ses étiquettes d'alors.
 */
export function place(scenes, cadre, taille, papier = 1, reserve = null) {
  if (!E || !scenes.length) return null;
  const lis = fin => { const { T, K } = decris(fin ? 31 : 1, scenes, cadre, taille, papier, reserve, fin), r = demande(T), n = fin ? 4 : 3; return r && r.length >= 6 + n * K.length ? { r, K, n } : null; };
  const q = lis(true) || (E && lis(false)); if (!q) return null;
  const { r, K, n } = q, poses = new Map(); K.forEach((c, i) => { const [x, y, halo, z] = r.subarray(6 + n * i, 6 + n * i + n); if (x || y || halo || (z ?? 1) !== 1) poses.set(c, { x, y, halo: halo % 2 === 1, rang: halo > 1, z: z ?? 1 }); });
  return { poses, marges: [...r.subarray(0, 4)], avant: r[4], apres: r[5] };
}
/** Compte ce que l'élève voit : { traits, etiquettes, coupees, superposees, barrees, ambigues }, ou null. Ambigue : plus proche d'un autre point que du sien. */
export function lisibilite(scenes, cadre, taille, papier = 1) {
  if (!E || !scenes.length) return null;
  const r = demande(decris(33, scenes, cadre, taille, papier, null, true).T) || (E && demande(decris(3, scenes, cadre, taille, papier).T));
  return r && { traits: r[0], etiquettes: r[1], coupees: r[2], superposees: r[3], barrees: r[4], ambigues: r[5] ?? 0 };
}
