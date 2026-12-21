#!/usr/bin/env node
// Fond des pages : lignes de niveau d'une somme de gaussiennes, le même relief que la
// scène « ridges » de la connexion, vu du dessus. La fonction est périodique : la tuile
// se raccorde sans couture. Écrit --courbes-mask dans assets/css/tokens.css.
// Usage : node scripts/courbes-niveau.mjs
import fs from 'node:fs';

const W = 2400, H = 1500, STEP = 12.5, PAD = 75, PAS = 104;
const LEVELS = [-0.62, -0.44, -0.26, -0.08, 0.1, 0.28, 0.46, 0.64, 0.82];
// [x, y, hauteur, étalement horizontal, étalement vertical]
const BUMPS = [
  [240, 250, 1.1, 250, 170], [760, 150, -0.8, 230, 180], [1290, 330, 0.9, 240, 220], [1830, 180, -0.9, 260, 170],
  [2210, 520, 1, 190, 230], [420, 780, -0.95, 270, 190], [980, 760, 0.85, 220, 170], [1600, 800, -0.75, 230, 200],
  [120, 1190, 0.9, 210, 180], [700, 1240, 0.7, 230, 160], [1240, 1210, -0.85, 240, 190], [1880, 1210, 1, 260, 200], [2330, 1130, -0.6, 170, 170],
];
// Somme sur les images voisines : f est exactement périodique, donc sans raccord visible.
const bump = (d, size, s) => [-1, 0, 1].reduce((t, k) => t + Math.exp(-(((d + k * size) / s) ** 2) / 2), 0);
const f = (x, y) => BUMPS.reduce((s, [a, b, h, sx, sy]) => s + h * bump(x - a, W, sx) * bump(y - b, H, sy), 0);

/** Segments du niveau `c` (carrés marchants), reliés en lignes par leurs arêtes. */
function contour(c) {
  const next = new Map();
  const link = (a, b) => { for (const [p, q] of [[a, b], [b, a]]) next.set(p.k, [...(next.get(p.k) ?? []), q]); };
  const cut = (x1, y1, x2, y2) => {
    const [v1, v2] = [f(x1, y1) - c, f(x2, y2) - c];
    if (v1 > 0 === v2 > 0) return null;
    const t = v1 / (v1 - v2);
    return { k: `${x1},${y1},${x2},${y2}`, x: x1 + t * (x2 - x1), y: y1 + t * (y2 - y1) };
  };
  for (let y = -PAD; y < H + PAD; y += STEP) {
    for (let x = -PAD; x < W + PAD; x += STEP) {
      const [r, b] = [x + STEP, y + STEP];
      const p = [cut(x, y, r, y), cut(r, y, r, b), cut(x, b, r, b), cut(x, y, x, b)].filter(Boolean);
      if (p.length >= 2) link(p[0], p[1]);
      if (p.length === 4) link(p[2], p[3]);
    }
  }
  const lines = [];
  const walk = (k) => {
    const line = [];
    let p = null;
    for (;;) {
      const q = next.get(k)?.pop();
      if (!q) break;
      next.set(q.k, next.get(q.k).filter((z) => z.k !== k));
      line.push(p = q);
      k = q.k;
    }
    return p ? line : null;
  };
  for (const [k, l] of next) if (l.length === 1) { const w = walk(k); if (w) lines.push({ pts: w, closed: false }); }
  for (const k of next.keys()) { const w = walk(k); if (w) lines.push({ pts: w, closed: true }); }
  return lines;
}

const n = (v) => Math.round(v * 10) / 10;
/** Ramène un point sur le niveau exact : l'interpolation de la grille le laisse à côté. */
function onLevel(p, c) {
  let { x, y } = p;
  for (let k = 0; k < 3; k++) {
    const gx = f(x + 0.5, y) - f(x - 0.5, y), gy = f(x, y + 0.5) - f(x, y - 0.5), g2 = gx * gx + gy * gy;
    if (g2 < 1e-9) break;
    const e = (c - f(x, y)) / g2;
    x += gx * e; y += gy * e;
  }
  return { ...p, x, y };
}
/** Direction de la courbe en un point : perpendiculaire au gradient de f. */
function tangent(p, sign) {
  const e = 0.5;
  const gx = f(p.x + e, p.y) - f(p.x - e, p.y), gy = f(p.x, p.y + e) - f(p.x, p.y - e);
  const len = Math.hypot(gx, gy) || 1;
  return { x: (-gy / len) * sign, y: (gx / len) * sign };
}
// Un point tous les PAS pixels environ, relié au suivant par une cubique qui suit la
// vraie tangente : la courbe est lisse et identique de part et d'autre d'un raccord.
function path({ pts, closed }, c) {
  pts = pts.map((p) => onLevel(p, c));
  if (closed) pts = [...pts, pts[0]];
  const at = [0];
  for (let i = 1; i < pts.length; i++) at.push(at[i - 1] + Math.hypot(pts[i].x - pts[i - 1].x, pts[i].y - pts[i - 1].y));
  const total = at.at(-1);
  if (total < 260) return '';
  const parts = Math.max(6, Math.round(total / PAS));
  const idx = Array.from({ length: parts + 1 }, (_, k) => at.findIndex((d) => d >= (k / parts) * total - 1e-6));
  const mid = idx[1];
  const t0 = tangent(pts[mid], 1);
  const sign = t0.x * (pts[mid + 1].x - pts[mid - 1].x) + t0.y * (pts[mid + 1].y - pts[mid - 1].y) > 0 ? 1 : -1;
  let d = `M${n(pts[0].x)} ${n(pts[0].y)}`;
  for (let k = 0; k < parts; k++) {
    const [p, q, h] = [pts[idx[k]], pts[idx[k + 1]], (at[idx[k + 1]] - at[idx[k]]) / 3];
    const [u, v] = [tangent(p, sign), tangent(q, sign)];
    d += `C${n(p.x + u.x * h)} ${n(p.y + u.y * h)} ${n(q.x - v.x * h)} ${n(q.y - v.y * h)} ${n(q.x)} ${n(q.y)}`;
  }
  return d;
}

// Un niveau qui passe par un col se croise lui-même : on écarte chacun des points critiques.
const critical = [];
for (let y = 0; y < H; y += 10) for (let x = 0; x < W; x += 10) {
  if (Math.hypot(f(x + 1, y) - f(x - 1, y), f(x, y + 1) - f(x, y - 1)) / 2 < 0.0003) critical.push(f(x, y));
}
const away = (c) => {
  const free = (v) => critical.every((k) => Math.abs(k - v) > 0.016);
  for (let d = 0; d < 0.08; d += 0.004) for (const v of [c + d, c - d]) if (free(v)) return v;
  throw new Error(`Niveau ${c} : aucun écart libre`);
};

const thin = [], bold = [];
LEVELS.map(away).forEach((c, i) => (i % 4 === 0 ? bold : thin).push(...contour(c).map((l) => path(l, c))));
const stroke = (list, w) => `%3Cpath stroke-width='${w}' d='${list.join('')}'/%3E`;
const svg = `%3Csvg xmlns='http://www.w3.org/2000/svg' width='${W}' height='${H}' fill='none' stroke='%23000'%3E${stroke(thin, 1)}${stroke(bold, 1.7)}%3C/svg%3E`;

const file = 'assets/css/tokens.css';
const css = fs.readFileSync(file, 'utf8');
const out = css.replace(/--courbes-mask: url\("[^"]*"\);/, () => `--courbes-mask: url("data:image/svg+xml,${svg}");`);
if (!out.includes(svg)) throw new Error('--courbes-mask introuvable dans ' + file);
fs.writeFileSync(file, out);
console.log(`--courbes-mask : ${(svg.length / 1024).toFixed(1)} Ko`);
