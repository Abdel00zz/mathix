#!/usr/bin/env node
// Logo gravé « Mathix » en vectoriel : suit le contour des trois calques PNG (demi-opacité,
// position interpolée au centième de pixel), puis l'ajuste par des cubiques lisses en gardant
// les angles vifs. Écrit --mk-ink, --mk-alpha et --mk-dot dans assets/css/stage.css.
// Usage : node scripts/logo-vectoriel.mjs
import fs from 'node:fs';
import zlib from 'node:zlib';

/** Canal alpha d'un PNG RVBA 8 bits non entrelacé. */
function alpha(file) {
  const b = fs.readFileSync(file);
  const [W, H] = [b.readUInt32BE(16), b.readUInt32BE(20)];
  if (b[24] !== 8 || b[25] !== 6 || b[28] !== 0) throw new Error(`${file} : PNG RVBA 8 bits attendu`);
  const idat = [];
  for (let p = 8; p < b.length;) {
    const len = b.readUInt32BE(p);
    if (b.toString('latin1', p + 4, p + 8) === 'IDAT') idat.push(b.subarray(p + 8, p + 8 + len));
    p += len + 12;
  }
  const raw = zlib.inflateSync(Buffer.concat(idat)), bpl = W * 4, px = Buffer.alloc(bpl * H);
  for (let y = 0; y < H; y++) {
    const filter = raw[y * (bpl + 1)];
    for (let i = 0; i < bpl; i++) {
      const a = i >= 4 ? px[y * bpl + i - 4] : 0, up = y ? px[(y - 1) * bpl + i] : 0, c = i >= 4 && y ? px[(y - 1) * bpl + i - 4] : 0;
      const p = a + up - c, [pa, pb, pc] = [Math.abs(p - a), Math.abs(p - up), Math.abs(p - c)];
      const add = [0, a, up, (a + up) >> 1, pa <= pb && pa <= pc ? a : pb <= pc ? up : c][filter];
      px[y * bpl + i] = raw[y * (bpl + 1) + 1 + i] + add;
    }
  }
  return { W, H, at: (x, y) => (x < 0 || y < 0 || x >= W || y >= H ? 0 : px[y * bpl + x * 4 + 3]) };
}

/** Contours fermés au niveau 127,5, l'intérieur toujours du même côté. */
function contours({ W, H, at }) {
  const L = 127.5, next = new Map(), pos = new Map();
  const cut = (x1, y1, x2, y2) => {
    const k = x1 + x2 + ',' + (y1 + y2), [a, b] = [at(x1, y1), at(x2, y2)], t = (L - a) / (b - a);
    pos.set(k, [x1 + t * (x2 - x1) + 0.5, y1 + t * (y2 - y1) + 0.5]);
    return k;
  };
  for (let y = -1; y < H; y++) for (let x = -1; x < W; x++) {
    const c = [[x, y], [x + 1, y], [x + 1, y + 1], [x, y + 1]], on = c.map((p) => at(...p) > L);
    const out = [], into = [];
    for (let i = 0; i < 4; i++) {
      const j = (i + 1) % 4;
      if (on[i] === on[j]) continue;
      (on[i] ? out : into).push({ i, k: cut(...c[i], ...c[j]) });
    }
    for (const o of out) {
      const e = into.length === 1 ? into[0] : into.find((q) => q.i === (o.i + 1) % 4);
      next.set(o.k, e.k);
    }
  }
  const loops = [];
  while (next.size) {
    const loop = [];
    let k = next.keys().next().value;
    while (next.has(k)) { loop.push(pos.get(k)); const n = next.get(k); next.delete(k); k = n; }
    loops.push(loop);
  }
  return loops.filter((l) => l.length > 12);
}

const sub = (a, b) => [a[0] - b[0], a[1] - b[1]], add = (a, b, s = 1) => [a[0] + b[0] * s, a[1] + b[1] * s];
const dot = (a, b) => a[0] * b[0] + a[1] * b[1], len = (a) => Math.hypot(...a), unit = (a) => { const l = len(a) || 1; return [a[0] / l, a[1] / l]; };
const bez = (c, t) => { const u = 1 - t; return [0, 1].map((i) => u * u * u * c[0][i] + 3 * u * u * t * c[1][i] + 3 * u * t * t * c[2][i] + t * t * t * c[3][i]); };

/** Angles vifs : le trait change de direction de plus de 70° en quelques pixels. */
function corners(p) {
  const n = p.length, R = 4;
  const turn = p.map((q, i) => Math.acos(Math.max(-1, Math.min(1, dot(unit(sub(q, p[(i - R + n) % n])), unit(sub(p[(i + R) % n], q)))))));
  return p.map((_, i) => i).filter((i) => turn[i] > 1.25 && Array.from({ length: 2 * R + 1 }, (_, k) => turn[(i + k - R + n) % n]).every((v) => v <= turn[i]))
    .filter((i, k, l) => !k || i - l[k - 1] > R);
}

/** Efface les facettes de l'image d'origine sans toucher aux extrémités (angles vifs). */
function calm(p) {
  const m = p.length - 1;
  for (let k = 0; k < 9; k++) p = p.map((q, i) => (i && i < m ? [0, 1].map((a) => (p[i - 1][a] + 2 * q[a] + p[i + 1][a]) / 4) : q));
  return p;
}

/** Schneider : une cubique par portion, coupée là où l'écart dépasse la tolérance. */
function fit(p, t1, t2, tol, out) {
  const n = p.length - 1, d = [0];
  for (let i = 1; i <= n; i++) d.push(d[i - 1] + len(sub(p[i], p[i - 1])));
  let u = d.map((v) => v / d[n]);
  if (n < 3) { const h = d[n] / 3; out.push([p[0], add(p[0], t1, h), add(p[n], t2, h), p[n]]); return; }
  let worst = 0, at = n >> 1, c;
  for (let it = 0; it < 12; it++) {
    let [a, b, e, x, y] = [0, 0, 0, 0, 0];
    u.forEach((t, i) => {
      const s = 1 - t, b1 = 3 * s * s * t, b2 = 3 * s * t * t, A1 = [t1[0] * b1, t1[1] * b1], A2 = [t2[0] * b2, t2[1] * b2];
      const q = sub(p[i], [0, 1].map((k) => p[0][k] * (s * s * s + b1) + p[n][k] * (b2 + t * t * t)));
      a += dot(A1, A1); b += dot(A1, A2); e += dot(A2, A2); x += dot(A1, q); y += dot(A2, q);
    });
    const det = a * e - b * b, h = d[n] / 3;
    let [l1, l2] = det ? [(x * e - y * b) / det, (a * y - b * x) / det] : [h, h];
    if (l1 < h * 0.05 || l2 < h * 0.05 || l1 > h * 6 || l2 > h * 6) l1 = l2 = h;
    c = [p[0], add(p[0], t1, l1), add(p[n], t2, l2), p[n]];
    worst = 0;
    p.forEach((q, i) => { const g = len(sub(bez(c, u[i]), q)); if (g > worst) { worst = g; at = i; } });
    if (worst < tol) { out.push(c); return; }
    u = u.map((t, i) => {
      const e1 = [0, 1].map((k) => 3 * ((1 - t) ** 2 * (c[1][k] - c[0][k]) + 2 * (1 - t) * t * (c[2][k] - c[1][k]) + t * t * (c[3][k] - c[2][k])));
      const e2 = [0, 1].map((k) => 6 * ((1 - t) * (c[2][k] - 2 * c[1][k] + c[0][k]) + t * (c[3][k] - 2 * c[2][k] + c[1][k])));
      const g = sub(bez(c, t), p[i]), den = dot(e1, e1) + dot(g, e2);
      return den ? Math.max(0, Math.min(1, t - dot(g, e1) / den)) : t;
    });
  }
  at = Math.max(1, Math.min(n - 1, at));
  const m = unit(sub(p[Math.max(0, at - 7)], p[Math.min(n, at + 7)]));
  fit(p.slice(0, at + 1), t1, m, tol, out);
  fit(p.slice(at), [-m[0], -m[1]], t2, tol, out);
}

const r = (v) => String(Math.round(v * 10) / 10);
function trace(loop) {
  const n = loop.length;
  let k = corners(loop);
  const smooth = !k.length;
  if (smooth) k = [0];
  const segs = [];
  k.forEach((s, i) => {
    const e = k[(i + 1) % k.length] + (i + 1 >= k.length ? n : 0);
    const p = calm(Array.from({ length: e - s + 1 }, (_, j) => loop[(s + j) % n])), m = p.length - 1, w = Math.min(4, m);
    let [t1, t2] = [unit(sub(p[w], p[0])), unit(sub(p[m - w], p[m]))];
    if (smooth) { t1 = unit(sub(p[4], p[m - 4])); t2 = [-t1[0], -t1[1]]; }
    fit(p, t1, t2, 0.3, segs);
  });
  return `M${segs[0][0].map(r).join(' ')}` + segs.map((c) => `C${c.slice(1).flat().map(r).join(' ')}`).join('') + 'Z';
}

const file = 'assets/css/stage.css';
let css = fs.readFileSync(file, 'utf8');
for (const name of ['ink', 'alpha', 'dot']) {
  const img = alpha(`public/brand/mark-${name}.png`);
  const d = contours(img).map(trace).join('');
  const url = `url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 ${img.W} ${img.H}' preserveAspectRatio='none'%3E%3Cpath fill-rule='evenodd' d='${d}'/%3E%3C/svg%3E")`;
  const re = new RegExp(`(\\.mx-glyph-${name} \\{ --mk: )url\\("[^"]*"\\)`);
  if (!re.test(css)) throw new Error(`.mx-glyph-${name} introuvable dans ${file}`);
  css = css.replace(re, (_, a) => a + url);
  console.log(`${name} : ${(url.length / 1024).toFixed(1)} Ko, ${d.split('C').length - 1} courbes`);
}
fs.writeFileSync(file, css);
