// Les problèmes des classes de sciences mathématiques : 25 en 1re bac, 24 en 2e bac, au format
// express, chacun avec ses questions, ses indices, sa correction et au moins une figure.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import vm from 'node:vm';
import * as MT from '../vendor/mathix-tikz/mathix-tikz.js';
import { verifie } from '../assets/js/express/tikz-verif.js';

const k = { exports: {} };
vm.runInNewContext(fs.readFileSync(path.resolve('vendor/katex/katex.min.js'), 'utf8'), { module: k, exports: k.exports, console });
const katex = k.exports;

const lis = (f) => JSON.parse(fs.readFileSync(f, 'utf8'));
const CLASSES = { '1ere-bac-sc-math': 25, '2eme-bac-sc-math': 24 };
const dossier = (c) => `public/data/${c}/problemes`;
const INDEX = Object.fromEntries(Object.keys(CLASSES).map((c) => [c, lis(`${dossier(c)}/index.json`)]));
const EXPRESS = Object.keys(CLASSES).flatMap((c) => INDEX[c].problemes.map((p) => ({ c, p, d: lis(`public/${p.path}`) })).filter((x) => x.d.format === 'express'));
const textes = (o) => (typeof o === 'string' ? [o] : o && typeof o === 'object' ? Object.entries(o).filter(([n]) => !['ref', 'src', 'id', 'kind'].includes(n)).flatMap(([, v]) => textes(v)) : []);
const blocs = (d) => d.sections.flatMap((s) => s.blocks);
const corps = (b) => [...(b.body ?? []), ...(b.enonce ?? []), ...(b.etapes ?? []).flatMap((e) => e.body)];

test('chaque index mène à des problèmes qui existent, avec un thème et une difficulté connus', () => {
  for (const [c, n] of Object.entries(CLASSES)) {
    const themes = new Set(INDEX[c].themes.map((t) => t.id)), L = INDEX[c].problemes;
    assert.equal(EXPRESS.filter((x) => x.c === c).length, n, c);
    for (const cle of ['id', 'path', 'title']) assert.equal(new Set(L.map((p) => p[cle])).size, L.length, `${c} : ${cle} répété`);
    for (const p of L) {
      assert.ok(themes.has(p.theme), `${p.id} : thème « ${p.theme} »`);
      assert.ok(['facile', 'moyen', 'difficile'].includes(p.difficulty), p.id);
      assert.ok(p.path.startsWith(`data/${c}/problemes/`), p.path);
    }
    assert.deepEqual(fs.readdirSync(dossier(c)).filter((f) => f.endsWith('.json') && f !== 'index.json').sort(), L.map((p) => path.basename(p.path)).sort(), `${c} : fichier hors de la liste`);
    for (const f of INDEX[c].figures) assert.ok(f.title && fs.existsSync(`public/${f.path}`), `${c} : figure ${f.id}`);
    for (const t of themes) assert.ok(L.some((p) => p.theme === t), `${c} : thème vide « ${t} »`);
  }
});

test('un problème a une introduction, des questions corrigées une à une, des indices et un résumé', () => {
  for (const { p, d } of EXPRESS) {
    assert.equal(d.header.title, p.title, p.id);
    assert.ok(d.accueil.intro.length >= 2, `${p.id} : introduction`);
    const Q = blocs(d).filter((b) => b.type === 'question');
    assert.ok(d.sections.length >= 2 && Q.length >= 6, `${p.id} : ${Q.length} questions`);
    assert.ok(!blocs(d).some((b) => b.type === 'application'), `${p.id} : les questions se déclarent une à une`);
    assert.ok(blocs(d).some((b) => b.type === 'cadre'), `${p.id} : résumé`);
    for (const q of Q) {
      assert.ok(q.enonce.length && q.etapes.length, `${p.id} : question sans énoncé ou sans correction`);
      for (const e of q.etapes) assert.ok(e.titre && e.body.length, `${p.id} : étape vide`);
    }
    assert.ok(Q.filter((q) => q.indice).length >= 2, `${p.id} : indices`);
    const trous = [...JSON.stringify(d).matchAll(/\\\\blank\[(\w+)\]\{/g)].map((m) => m[1]);
    assert.ok(trous.length >= 4 && new Set(trous).size === trous.length, `${p.id} : trous`);
  }
});

test('chaque figure existe, se dessine et décrit ce qu’elle montre', () => {
  for (const { c, p, d } of EXPRESS) {
    const F = blocs(d).flatMap(corps).filter((x) => x.t === 'figure');
    assert.ok(F.length >= 1, `${p.id} : aucune figure`);
    for (const f of F) {
      assert.ok(f.alt && f.legend, `${f.ref} : légende`);
      const r = verifie(MT, fs.readFileSync(`${dossier(c)}/figures/${f.ref}.tikz`, 'utf8'), { complet: true });
      assert.deepEqual([r.erreurs, r.ignores], [[], []], f.ref);
    }
  }
});

test('toutes les formules des problèmes se composent', () => {
  let n = 0;
  for (const { c, p, d } of EXPRESS) {
    const F = blocs(d).flatMap(corps).filter((x) => x.t === 'figure').flatMap((f) => fs.readFileSync(`${dossier(c)}/figures/${f.ref}.tikz`, 'utf8').split('\n').filter((l) => /^% (etape|bilan)/.test(l)).map((l) => l.replace(/\} :.*$/, '')));
    for (const x of blocs(d).flatMap(corps).filter((y) => y.t === 'calc')) for (const r of x.rows) assert.ok(r.length >= 4 && ['=', '<', '>', '\\approx', '\\le', '\\ge', '\\equiv'].includes(r[2]), `${p.id} : ligne de calcul ${JSON.stringify(r).slice(0, 80)}`);
    for (const t of [...textes(d), ...F]) {
      assert.ok(!t.includes('$$'), `${p.id} : $$ dans « ${t.slice(0, 60)} »`);
      assert.equal((t.replace(/\\\$/g, '').match(/\$/g) || []).length % 2, 0, `${p.id} : $ seul dans « ${t.slice(0, 80)} »`);
      for (const [, f] of t.matchAll(/\$([^$]+)\$/g)) {
        n++;
        katex.renderToString(f.replace(/\\blank(\[\w+\])?\{/g, '{').replace(/\\(bleu|orange)\{/g, '{'), { throwOnError: true, strict: false });
      }
    }
  }
  assert.ok(n > 2000, `${n} formules`);
});
