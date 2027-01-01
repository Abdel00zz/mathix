#!/usr/bin/env node
/**
 * scripts/glyphes-manim.mjs — les lettres du moteur Manim, tirées des polices de KaTeX.
 * Écrit engines/rust/manim_engine/src/texte/glyphes.bin (contours et métriques) et symboles.rs
 * (commandes TeX : police, classe, signe). Une formule devient ainsi un dessin vectoriel :
 * le moteur la trace, la déforme et la mesure sans navigateur.
 * À relancer quand KaTeX change de version : node scripts/glyphes-manim.mjs
 */
import fs from 'node:fs';
import path from 'node:path';
import url from 'node:url';
import esbuild from 'esbuild';

const RACINE = path.resolve(path.dirname(url.fileURLToPath(import.meta.url)), '..');
const KATEX = path.join(RACINE, 'node_modules/katex');
const SORTIE = path.join(RACINE, 'engines/rust/manim_engine/src/texte');
const POLICES = ['Main-Regular', 'Math-Italic', 'AMS-Regular', 'Main-Bold', 'Caligraphic-Regular', 'Size1-Regular', 'Size2-Regular',
  'Size3-Regular', 'Size4-Regular', 'SansSerif-Regular', 'SansSerif-Bold', 'Main-Italic', 'Typewriter-Regular', 'Fraktur-Regular', 'SansSerif-Italic'];

const importe = async (fichier) => {
  const { outputFiles } = await esbuild.build({ entryPoints: [path.join(KATEX, 'src', fichier)], bundle: true, write: false, format: 'esm', platform: 'node' });
  return import(`data:text/javascript;base64,${Buffer.from(outputFiles[0].text).toString('base64')}`);
};
const METRIQUES = (await importe('fontMetricsData.js')).default;
const symboles = (await importe('symbols.ts')).default.math;

/* ---------- lecture d'une police TrueType ---------- */
function police(nom) {
  const b = fs.readFileSync(path.join(KATEX, `dist/fonts/KaTeX_${nom}.ttf`)), T = {};
  for (let i = 0; i < b.readUInt16BE(4); i++) { const o = 12 + 16 * i; T[b.toString('latin1', o, o + 4)] = b.readUInt32BE(o + 8); }
  const long = b.readInt16BE(T.head + 50), upm = b.readUInt16BE(T.head + 18), chasses = b.readUInt16BE(T.hhea + 34);
  const debut = (g) => T.glyf + (long ? b.readUInt32BE(T.loca + 4 * g) : 2 * b.readUInt16BE(T.loca + 2 * g));
  const chasse = (g) => b.readUInt16BE(T.hmtx + 4 * Math.min(g, chasses - 1));
  const codes = new Map();
  for (let i = 0; i < b.readUInt16BE(T.cmap + 2); i++) {
    const s = T.cmap + b.readUInt32BE(T.cmap + 8 + 8 * i);
    if (b.readUInt16BE(s) !== 4) continue;
    const k = b.readUInt16BE(s + 6) / 2, f = s + 14, d = f + 2 * k + 2, e = d + 2 * k, r = e + 2 * k;
    for (let j = 0; j < k; j++) {
      const ro = b.readUInt16BE(r + 2 * j), delta = b.readInt16BE(e + 2 * j), premier = b.readUInt16BE(d + 2 * j);
      for (let c = premier; c <= b.readUInt16BE(f + 2 * j) && c < 0xffff; c++) {
        let g = ro ? b.readUInt16BE(r + 2 * j + ro + 2 * (c - premier)) : c;
        if (ro && !g) continue;
        g = (g + delta) & 0xffff;
        if (g) codes.set(c, g);
      }
    }
  }
  /** Contours d'un glyphe : des listes de points [x, y, sur la courbe]. */
  const contours = (g, niveau = 0) => {
    let o = debut(g); if (o === debut(g + 1) || niveau > 4) return [];
    const n = b.readInt16BE(o); o += 10;
    if (n < 0) {
      const L = [];
      for (let suite = true; suite;) {
        const fl = b.readUInt16BE(o), autre = b.readUInt16BE(o + 2); o += 4;
        if (!(fl & 2)) throw Error('composition par points non prévue');
        let dx, dy, m = [1, 0, 0, 1];
        if (fl & 1) { dx = b.readInt16BE(o); dy = b.readInt16BE(o + 2); o += 4; } else { dx = b.readInt8(o); dy = b.readInt8(o + 1); o += 2; }
        const f = () => { o += 2; return b.readInt16BE(o - 2) / 16384; };
        if (fl & 8) { const x = f(); m = [x, 0, 0, x]; } else if (fl & 0x40) m = [f(), 0, 0, f()]; else if (fl & 0x80) m = [f(), f(), f(), f()];
        for (const c of contours(autre, niveau + 1)) L.push(c.map(([x, y, s]) => [m[0] * x + m[2] * y + dx, m[1] * x + m[3] * y + dy, s]));
        suite = !!(fl & 0x20);
      }
      return L;
    }
    const fins = Array.from({ length: n }, (_, i) => b.readUInt16BE(o + 2 * i)); o += 2 * n;
    o += 2 + b.readUInt16BE(o);
    const N = fins.at(-1) + 1, F = [];
    while (F.length < N) { const f = b[o++]; F.push(f); if (f & 8) for (let r = b[o++]; r > 0; r--) F.push(f); }
    const axe = (court, pareil) => { let v = 0; return F.map((f) => { if (f & court) v += f & pareil ? b[o++] : -b[o++]; else if (!(f & pareil)) { v += b.readInt16BE(o); o += 2; } return v; }); };
    const X = axe(2, 16), Y = axe(4, 32);
    return fins.map((fin, i) => { const L = []; for (let j = i ? fins[i - 1] + 1 : 0; j <= fin; j++) L.push([X[j], Y[j], F[j] & 1]); return L; });
  };
  return { codes, contours, chasse, ech: 1000 / upm };
}

/* ---------- écriture ---------- */
const CLASSES = { mathord: 0, textord: 0, 'accent-token': 0, 'op-token': 1, bin: 2, rel: 3, open: 4, close: 5, punct: 6, inner: 7 };
const table = Object.entries(symboles).filter(([n, s]) => /^\\([A-Za-z]+|.)$/.test(n) && s.group in CLASSES && s.replace && [...s.replace].length === 1)
  .map(([n, s]) => [n.slice(1), s.font === 'ams' ? 2 : 0, CLASSES[s.group], s.group === 'mathord' ? 1 : 0, s.replace.codePointAt(0)])
  .filter(([, , , , c]) => c < 0xffff).sort((a, b) => (a[0] < b[0] ? -1 : 1));
const utilesAms = new Set(table.filter((x) => x[1] === 2).map((x) => x[4]));
for (let c = 65; c <= 90; c++) utilesAms.add(c);
// Coins, que KaTeX nomme « \@ulcorner »… : le moteur les nomme lui-même.
for (const c of [0x250c, 0x2510, 0x2514, 0x2518]) utilesAms.add(c);

const tetes = [], corps = [];
let place = 0;
const varint = (L, v) => { while (v > 127) { L.push((v & 127) | 128); v >>>= 7; } L.push(v); };
const zig = (v) => (v < 0 ? -2 * v - 1 : 2 * v);
for (const nom of POLICES) {
  const p = police(nom), M = METRIQUES[nom], G = [];
  for (const [c, g] of [...p.codes].sort((a, b) => a[0] - b[0])) {
    if (nom === 'AMS-Regular' && !utilesAms.has(c)) continue;
    const C = p.contours(g).filter((x) => x.length > 1), L = [];
    let bas = 0, haut = 0;
    varint(L, C.length);
    for (const k of C) {
      let x0 = 0, y0 = 0; varint(L, k.length);
      for (const [X, Y, s] of k) { const x = Math.round(X * p.ech), y = Math.round(Y * p.ech); varint(L, 2 * zig(x - x0) + s); varint(L, zig(y - y0)); x0 = x; y0 = y; if (s) { bas = Math.min(bas, y); haut = Math.max(haut, y); } }
    }
    const m = M[c]; /* profondeur, hauteur, italique, biais, chasse */
    const v = m ? [m[4], m[1], m[0], m[2], m[3]].map((x) => Math.round(1000 * x)) : [Math.round(p.chasse(g) * p.ech), haut, -bas, 0, 0];
    G.push([c, ...v, place]); corps.push(...L); place += L.length;
  }
  tetes.push(G);
}
const tete = Buffer.alloc(1 + tetes.reduce((s, G) => s + 2 + 16 * G.length, 0));
let o = tete.writeUInt8(tetes.length, 0);
for (const G of tetes) {
  o = tete.writeUInt16LE(G.length, o);
  for (const [c, w, h, d, it, biais, ou] of G) { o = tete.writeUInt16LE(c, o); for (const x of [w, h, d, it, biais]) o = tete.writeInt16LE(x, o); o = tete.writeUInt32LE(ou, o); }
}
fs.mkdirSync(SORTIE, { recursive: true });
fs.writeFileSync(path.join(SORTIE, 'glyphes.bin'), Buffer.concat([tete, Buffer.from(corps)]));
const version = JSON.parse(fs.readFileSync(path.join(KATEX, 'package.json'), 'utf8')).version;
fs.writeFileSync(path.join(SORTIE, 'symboles.rs'), `//! Commandes TeX tirées de KaTeX ${version} par \`scripts/glyphes-manim.mjs\`. Ne pas modifier à la main.
//! (nom, police, classe, lettre penchée, signe). Classes : 0 signe, 1 opérateur, 2 binaire, 3 relation,
//! 4 ouvrant, 5 fermant, 6 ponctuation, 7 interne. Polices : ${POLICES.map((p, i) => `${i} ${p}`).join(', ')}.
#![cfg_attr(rustfmt, rustfmt_skip)]
pub static SYMBOLES: &[(&str, u8, u8, u8, u16)] = &[
${table.map(([n, f, c, l, s]) => `(${JSON.stringify(n)},${f},${c},${l},${s})`).join(',').replace(/(.{1,150}\)),/g, '$1,\n')}
];
`);
console.log(`✓ glyphes.bin (${((tete.length + corps.length) / 1024).toFixed(0)} Ko, ${tetes.reduce((s, G) => s + G.length, 0)} signes), symboles.rs (${table.length} commandes, KaTeX ${version})`);
