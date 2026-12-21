import assert from 'node:assert/strict';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import test from 'node:test';
import { checkShell } from '../scripts/lib/shell.mjs';
import { buildOfflinePacks } from '../scripts/offline-packs.mjs';

test('La coque refuse un tableau absent, vide ou un fichier manquant', () => {
  const shell = urls => 'const SHELL_URLS = /* @build-assets */ ' + JSON.stringify(urls) + ' /* @end-build-assets */;';
  assert.throws(() => checkShell('.', ''), /vide/);
  assert.throws(() => checkShell('.', shell([])), /vide/);
  assert.throws(() => checkShell('.', shell(['/absent.js'])), /absent.js/);
  assert.equal(checkShell('.', shell(['/', '/index.html?v=test'])), 2);
});

test('Un pack incomplet ne remplace jamais la version valide', t => {
  const root = fs.mkdtempSync(path.join(os.tmpdir(), 'mathix-packs-'));
  t.after(() => fs.rmSync(root, { recursive: true, force: true }));
  const dir = path.join(root, 'public/data');
  fs.mkdirSync(path.join(dir, 'classes'), { recursive: true });
  const write = (name, value) => fs.writeFileSync(path.join(dir, name), JSON.stringify(value));
  const build = () => buildOfflinePacks({ root, quiet: true });
  write('offline-packs.json', { version: 'initiale' });
  write('manifest.json', { classes: [{ id: 'cl' }] });
  assert.throws(build, /consignes.json/);
  write('consignes.json', {});
  assert.throws(build, /cl.json/);
  write('classes/cl.json', { chapters: [{ manifestPath: 'data/chapitre.json' }] });
  assert.throws(build, /chapitre.json/);
  write('chapitre.json', { quizzes: [{ path: 'data/quiz.json' }] });
  assert.throws(build, /quiz.json/);
  assert.equal(JSON.parse(fs.readFileSync(path.join(dir, 'offline-packs.json'))).version, 'initiale');
  write('quiz.json', {});
  assert.equal(build().classes.cl.fileCount, 5);
});
