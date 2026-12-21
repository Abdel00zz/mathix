import test from 'node:test';
import assert from 'node:assert/strict';
import { copyFileSync, mkdirSync, mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { build } from 'esbuild';
import { execFileSync } from 'node:child_process';
import { mergeProgress, mergeOverrides, summarizeStudent, syncEngine } from '../api/_crdt.js';
import { run } from '../api/_json-engine.js';
import { hasRemoteEngine } from '../assets/js/engine-capabilities.js';

test('La capacité de session distante est indépendante du langage', () => {
  assert.equal(hasRemoteEngine({ backend: 'rust', remoteEngine: false }), false);
  assert.equal(hasRemoteEngine({ backend: 'node', remoteEngine: true }), true);
  for (const value of [null, {}, { backend: 'rust' }, { remoteEngine: 'true' }]) {
    assert.equal(hasRemoteEngine(value), false);
  }
});

test('Le module prévu dans la fonction est disponible et compatible', () => {
  const config = JSON.parse(readFileSync(new URL('../vercel.json', import.meta.url)));
  assert.equal(config.functions['api/**/*.js'].includeFiles, 'engines/json_engine.wasm');
  assert.equal(run({ op: 'info' }).engine, 'json');
  assert.equal(syncEngine, 'rust-wasm');
});

test('Chargement différé et erreur visible quand le module est indisponible', () => {
  const source = `
    import assert from 'node:assert/strict';
    WebAssembly.Module = class { constructor() { throw new Error('WASM indisponible'); } };
    const { mergeProgress, syncEngine } = await import('./api/_crdt.js');
    assert.equal(syncEngine, 'rust-wasm');
    assert.throws(() => mergeProgress('progress-quiz', {}, { c: {} }), /WASM indisponible/);
  `;
  execFileSync(process.execPath, ['--input-type=module', '-e', source], { cwd: new URL('../', import.meta.url) });
});

test('Résumé élève UTF-8, coordonnées du profil et total avant limite des 40 chapitres', () => {
  const quiz = Object.fromEntries(Array.from({ length: 45 }, (_, i) =>
    ['bac::ch' + i, { history: [{ pct: 80 }], lastActiveAt: i }]));
  const result = summarizeStudent('st-exemple', {
    profile: { firstName: 'Inès', lastName: 'رياض', phone: '0600000000' },
    phone: '', 'progress-quiz': quiz,
  });
  assert.equal(result.name, 'Inès رياض');
  assert.equal(result.authProvider, 'phone');
  assert.equal(result.chaptersCount, 45);
  assert.equal(result.chapters.length, 40);
  assert.equal(result.quizAttempts, 45);
  assert.equal(result.lastActiveAt, 44);
});

test('Mémoire WASM après croissance, erreur puis appels successifs isolés', () => {
  const json = 'Équation π'.repeat(120000);
  assert.equal(run({ op: 'merge-overrides', remote: { a: { json } } }).merged.a.json, json);
  assert.throws(() => run({ op: 'merge-progress', namespace: 'absent' }), /namespace/);
  for (let i = 1; i <= 100; i++) {
    assert.deepEqual(run({ op: 'merge-overrides', local: { b: { publishedAt: i } } }).merged,
      { b: { publishedAt: i } });
  }
});

test('Compatibilité des espaces inconnus et conservation explicite des suppressions', () => {
  assert.deepEqual(mergeProgress('inconnu', { a: true }, { b: true }), { b: true });
  assert.deepEqual(mergeProgress('inconnu', {}, null), {});
  const deleted = { a: { deleted: true, publishedAt: 1 } };
  assert.deepEqual(mergeOverrides(deleted, {}, { pruneTombstones: false }), deleted);
  assert.deepEqual(mergeOverrides(deleted, {}), {});
});

test('Fonction sync assemblée avec le seul WASM déclaré, sans accès au dépôt', async t => {
  const dir = mkdtempSync(join(tmpdir(), 'mathix-sync-'));
  t.after(() => rmSync(dir, { recursive: true, force: true }));
  const config = JSON.parse(readFileSync(new URL('../vercel.json', import.meta.url)));
  const file = config.functions['api/**/*.js'].includeFiles;
  mkdirSync(join(dir, 'engines'));
  copyFileSync(new URL('../' + file, import.meta.url), join(dir, file));
  await build({
    entryPoints: ['api/sync.js'], platform: 'node', format: 'esm', target: 'node20',
    bundle: true, outfile: join(dir, 'api/sync.mjs'),
  });
  const script = `
    import sync from './api/sync.mjs';
    import assert from 'node:assert/strict';
    const body = { scope: 'student', studentId: 'st-0123456789abcdef',
      namespaces: { 'progress-quiz': { c: { history: [{ at: 1 }] } } } };
    const res = { setHeader() {}, status(code) { this.code = code; return this; }, json(data) { return data; } };
    const result = await sync({ method: 'POST', headers: {}, body }, res);
    assert.equal(res.code, 200);
    assert.equal(result.student['progress-quiz'].c.isSubmitted, true);
  `;
  execFileSync(process.execPath, ['--input-type=module', '-e', script], {
    cwd: dir, env: { FIREBASE_PROJECT_ID: ' ' },
  });
});
