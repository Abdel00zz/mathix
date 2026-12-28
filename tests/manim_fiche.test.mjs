// Une scène Manim dans une fiche : le contrôle avant publication, le lecteur livré et le paquet hors ligne.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { relire, relireScene } from '../scripts/check-revision.mjs';
import { buildOfflinePacks } from '../scripts/offline-packs.mjs';
import { lireManim } from '../engines/tikz/src/manim/moteur.js';

const RACINE = path.resolve(import.meta.dirname, '..');
const fiche = JSON.parse(fs.readFileSync(path.join(RACINE, 'tests/fixtures/fiche-scene-manim.json'), 'utf8'));
const figure = fiche.sections[0].blocks[0].body[1];
const MOTEUR = ['/vendor/mathix-tikz/manim.js', '/vendor/mathix-tikz/manim_engine.wasm'];

test('la fiche d’essai suit le guide, scène comprise', () => {
  assert.equal(figure.kind, 'manim');
  assert.deepEqual([relire(fiche).erreurs, relire(fiche).avis], [[], []]);
});

test('le contrôle refuse une scène fautive et dit la ligne', () => {
  const dit = (f, re) => assert.match(relireScene({ ...figure, ...f }).erreurs.join('\n'), re);
  const change = (a, b) => { assert.ok(figure.code.includes(a), a); return { code: figure.code.replace(a, b) }; };
  dit({ code: '' }, /sans code/);
  dit(change('Create(carre)', 'Create(care)'), /ligne 20 : .*care/);
  dit(change('font_size=50', 'font_size=50, reglage_inconnu=1'), /ligne \d+ : .*reglage_inconnu/);
  dit(change('Donc $(a+b)^2', 'Donc $(a+b}^2'), /phrase de la scène/);
  dit({ code: figure.code.replace(/self\.next_section\(.*\)/g, 'self.wait(0.1)') }, /0 étape/);
  dit({ instant: 99 }, /hors de la scène/);
  dit({ instant: 0 }, /vide/);
  dit({ recit: undefined }, /sans « recit »/);
  dit({ code: `#! type dynamique\n#! curseur k [0:5:1] {k}\n${figure.code.replace('a, b = 2.4, 1.2', 'a, b = 2.4, 1.2\n        k = ValueTracker(1)')}` }, /à régler/);
  const avis = (f, re) => assert.match(relireScene({ ...figure, ...f }).avis.join('\n'), re);
  avis({ aspect: 1 }, /la page bougera/);
  avis({ aspect: undefined, code: figure.code.replace(/config\..*\n/g, '') }, /cadre large/);
  // Dans la fiche, la faute dit aussi son bloc.
  const d = structuredClone(fiche);
  d.sections[0].blocks[0].body[1].code += '\n        self.play(Creat(carre))\n';
  assert.match(relire(d).erreurs.join('\n'), /^A, bloc 1 \(Développement\) : scène Manim, ligne \d+/);
});

test('une figure fixe n’a ni étape ni récit', () => {
  const f = { kind: 'manim', aspect: 4 / 3, code: '#! type figure\nfrom manim import *\n\nconfig.frame_width = 8\nconfig.frame_height = 6\n\n\nclass Disque(Scene):\n    def construct(self):\n        self.add(Circle(radius=2, color=BLUE), MathTex("O"))\n' };
  assert.deepEqual(relireScene(f), { erreurs: [], avis: [] });
  assert.match(relireScene({ ...f, recit: true }).erreurs.join('\n'), /fixe avec « recit »/);
});

test('chaque scène publiée dans une fiche est conforme', () => {
  const lis = (d) => fs.readdirSync(d, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? lis(path.join(d, e.name)) : e.name.endsWith('.json') ? [path.join(d, e.name)] : []));
  const fautes = [];
  for (const f of lis(path.join(RACINE, 'public/data'))) {
    const s = fs.readFileSync(f, 'utf8');
    if (!/"kind"\s*:\s*"manim"/.test(s)) continue;
    JSON.stringify(JSON.parse(s), (_, v) => { if (v?.kind === 'manim') fautes.push(...relireScene(v, path.dirname(f)).erreurs.map((e) => `${path.basename(f)} : ${e}`)); return v; });
  }
  assert.deepEqual(fautes, []);
});

test('l’image du papier est sur fond blanc, même si l’écran est sombre, et le film continue', () => {
  const ouvre = (sombre) => lireManim(new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path.join(RACINE, 'engines/manim_engine.wasm'))), {}).exports, figure.code, { sombre });
  const clair = ouvre(false), sombre = ouvre(true), avant = sombre.image(5, 390).slice();
  assert.equal(sombre.planche(10.5), clair.svg(10.5));
  assert.match(clair.svg(10.5), /<rect[^>]*fill="#ffffff"/);
  assert.notEqual(sombre.svg(10.5), clair.svg(10.5));
  assert.deepEqual(sombre.image(5, 390), avant);
});

test('le lecteur et son moteur ne partent qu’avec les classes qui jouent une scène', () => {
  // Un petit site : deux classes, une seule avec une scène.
  const site = fs.mkdtempSync(path.join(os.tmpdir(), 'mathix-paquets-'));
  try {
    const pose = (f, v) => { const p = path.join(site, f); fs.mkdirSync(path.dirname(p), { recursive: true }); fs.writeFileSync(p, typeof v === 'string' ? v : JSON.stringify(v)); };
    pose('public/data/manifest.json', { classes: ['c1', 'c2'].map((id) => ({ id, title: id, path: `data/classes/${id}.json` })) });
    pose('public/data/consignes.json', {});
    for (const f of MOTEUR) { fs.mkdirSync(path.join(site, 'vendor/mathix-tikz'), { recursive: true }); fs.copyFileSync(path.join(RACINE, f), path.join(site, f)); }
    for (const [id, doc] of [['c1', fiche], ['c2', { format: 'express', sections: [] }]]) {
      pose(`public/data/classes/${id}.json`, { title: id, chapters: [{ id: 'x', revisions: [{ path: `data/${id}/x/revisions/f.json` }] }] });
      pose(`public/data/${id}/x/manifest.json`, { id: 'x' });
      pose(`public/data/${id}/x/revisions/f.json`, doc);
    }
    const { classes, payload } = buildOfflinePacks({ root: site, quiet: true });
    const dans = (l) => MOTEUR.filter((u) => l.includes(u));
    assert.deepEqual(dans(classes.c1.requiredFiles), MOTEUR);
    assert.deepEqual(dans(classes.c2.requiredFiles), []);
    assert.deepEqual(dans(payload.commonFiles.map((f) => f.url)), []);
    // Le service worker compare leurs empreintes dans la liste commune.
    const commun = JSON.parse(fs.readFileSync(path.join(site, 'public/data/empreintes/commun.json'), 'utf8'));
    assert.deepEqual(dans(Object.keys(commun)), MOTEUR);
  } finally { fs.rmSync(site, { recursive: true, force: true }); }
});

test('les pages demandent le lecteur livré, à l’adresse de son contenu', async () => {
  const { createHash } = await import('node:crypto');
  for (const f of ['assets/min/host.min.js', 'assets/min/express-static.min.js']) {
    const js = fs.readFileSync(path.join(RACINE, f), 'utf8');
    for (const u of MOTEUR) {
      const v = createHash('sha256').update(fs.readFileSync(path.join(RACINE, u))).digest('hex').slice(0, 10);
      assert.ok(js.includes(`${u}?v=${v}`), `${f} : ${u}`);
    }
    assert.ok(!js.includes('manim_ouvre'), `${f} : le lecteur reste à part`);
  }
});
