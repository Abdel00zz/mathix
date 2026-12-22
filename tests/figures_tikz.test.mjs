// Figures TikZ des fiches express : chaque figure se dessine dans tous ses réglages, et chaque
// référence d'une fiche mène à un fichier.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import { Interprete, palette, directives, compile } from '../vendor/mathix-tikz/mathix-tikz.js';
import { commentaires, developpe } from '../assets/js/express/tikz-kit.js';

const DATA = path.resolve(import.meta.dirname, '../public/data');
const chapitres = fs.readdirSync(DATA, { withFileTypes: true }).filter((d) => d.isDirectory())
  .flatMap((c) => fs.readdirSync(path.join(DATA, c.name)).map((h) => path.join(DATA, c.name, h)))
  .filter((d) => fs.existsSync(path.join(d, 'manifest.json')));

/** Dessine la figure dans chaque état utile et lève une erreur au premier défaut. */
function controle(code) {
  const D = directives(code), C = commentaires(code), V = {}, pts = {}, calc = {};
  for (const t of C.trou) V[t.n] = 0;
  for (const [n, s] of D.calculs) calc[n] = compile(s);
  const lire = (n) => (n in V ? V[n] : calc[n] ? calc[n](env) : undefined);
  const env = { lire, fonction: () => undefined, alea: () => 0.5, radians: false };
  const ev = (s) => compile(s)(env);
  const it = new Interprete({ palette: palette('clair'), mesure: (t) => ({ w: t.length * 7, h: 14 }) });
  const net = (t, etat) => {
    assert.doesNotMatch(t, /\\num|NaN/, etat);
    for (const m of t.matchAll(/\\([A-Za-z]+)/g)) assert.equal(lire(m[1]), undefined, `${etat} : \\${m[1]} non remplacé dans ${t}`);
  };
  const essai = (etat) => {
    const v = { ...V };
    for (const n in calc) v[n] = lire(n);
    const s = it.rend(code, { k: 50, variables: v, points: pts });
    assert.doesNotMatch(JSON.stringify(s.svg), /NaN|Infinity/, etat);
    assert.deepEqual(s.ignores, [], etat);
    for (const e of s.etiquettes) net(e.tx || '', etat);
    for (const a of D.affiche) if (!a.si || ev(a.si)) net(it.texte(a.t, { lire }), etat);
  };
  const place = (n, [x, y]) => { pts[n] = [x, y]; V[n + 'x'] = x; V[n + 'y'] = y; };
  if (D.rotation) { V[D.rotation.az] = 30; V[D.rotation.el] = 20; }
  for (const p of D.points) place(p.n, [ev(p.x), ev(p.y)]);
  for (const c of [...D.choix, ...D.bascules, ...D.curseurs]) V[c.n] = ev(c.v);
  essai('départ');
  const reglages = [
    ...D.curseurs.map((c) => {
      const [a, b, p] = [ev(c.min), ev(c.max), ev(c.pas || '0.1')];
      return { n: c.n, l: Array.from({ length: Math.round((b - a) / p) + 1 }, (_, i) => +(a + i * p).toFixed(8)) };
    }),
    ...D.choix.map((c) => ({ n: c.n, l: c.noms.map((_, i) => i + 1) })),
  ];
  for (const r of reglages) {
    const r0 = V[r.n];
    for (const x of r.l) {
      V[r.n] = x;
      essai(`${r.n}=${x}`);
      for (const q of reglages) {
        if (q === r) continue;
        const q0 = V[q.n];
        for (const y of [q.l[0], q.l.at(-1)]) { V[q.n] = y; essai(`${r.n}=${x} ${q.n}=${y}`); }
        V[q.n] = q0;
      }
    }
    V[r.n] = r0;
  }
  for (const p of D.points) {
    const p0 = pts[p.n], b = p.dans?.map(ev);
    const l = b ? [[b[0], b[2]], [b[0], b[3]], [b[1], b[2]], [b[1], b[3]]] : Array.from({ length: 24 }, (_, i) => [Math.cos(i * Math.PI / 12), Math.sin(i * Math.PI / 12)]);
    for (const q of l) { place(p.n, q); essai(`${p.n}=${q}`); }
    place(p.n, p0);
  }
  if (D.rotation) for (const az of [-150, -60, 0, 75, 160]) for (const el of [-30, 5, 40, 85]) { V[D.rotation.az] = az; V[D.rotation.el] = el; essai(`az=${az} el=${el}`); }
  for (const t of C.trou) { V[t.n] = 1; essai(`trou ${t.n} trouvé`); }
}

for (const dir of chapitres) {
  const d = path.join(dir, 'figures');
  if (!fs.existsSync(d)) continue;
  test(`figures TikZ : ${path.relative(DATA, dir)}`, () => {
    for (const f of fs.readdirSync(d).filter((x) => x.endsWith('.tikz'))) {
      try { controle(fs.readFileSync(path.join(d, f), 'utf8')); } catch (e) { e.message = `${f} : ${e.message}`; throw e; }
    }
  });
}

test('chaque figure d’une fiche express est déclarée et présente, chaque trou cité existe', () => {
  const refs = (v, out) => {
    if (Array.isArray(v)) v.forEach((x) => refs(x, out));
    else if (v && typeof v === 'object') { if (['tikz', 'jsxgraph'].includes(v.kind) && v.ref && !v.code) out.push(v.ref); Object.values(v).forEach((x) => refs(x, out)); }
    return out;
  };
  for (const dir of chapitres) {
    const rev = path.join(dir, 'revisions');
    if (!fs.existsSync(rev)) continue;
    const man = JSON.parse(fs.readFileSync(path.join(dir, 'manifest.json'), 'utf8'));
    const chemins = new Map((man.figures || []).map((f) => [f.id, f.path.replace(/\.js$/, '.tikz')])); // ancien chemin : lu en .tikz, comme dans l'app;
    for (const p of chemins.values()) assert.ok(fs.existsSync(path.join(DATA, '..', p)), p);
    for (const f of fs.readdirSync(rev).filter((x) => x.endsWith('.json'))) {
      const brut = fs.readFileSync(path.join(rev, f), 'utf8');
      const doc = JSON.parse(brut);
      if (doc.format !== 'express') continue;
      for (const r of refs(doc, [])) {
        assert.ok(chemins.has(r), `${f} : ${r} absente du manifeste`);
        const code = fs.readFileSync(path.join(DATA, '..', chemins.get(r)), 'utf8');
        for (const t of commentaires(code).trou) assert.ok(brut.includes(JSON.stringify(t.rep).slice(1, -1)), `${f} : le trou « ${t.rep} » de ${r} n'existe pas`);
      }
    }
  }
});

test('textes : valeur exacte ou arrondie, complexes, radians', () => {
  assert.equal(developpe('x\\val{1{,}5}'), 'x=1{,}5');
  assert.equal(developpe('x\\val{0{,}666667}'), 'x\\approx 0{,}67');
  assert.equal(developpe('\\cx{2}{-1}'), '2-i');
  assert.equal(developpe('\\cx{0}{1{,}5}'), '1{,}5i');
  assert.equal(developpe('\\cxp{2}{3}-\\cxp{4}{0}'), '(2+3i)-4');
  assert.equal(developpe('\\radian{-60}'), '-\\frac{\\pi}{3}');
  assert.equal(developpe('\\radian{180}'), '\\pi');
});
