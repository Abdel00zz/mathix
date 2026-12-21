// Mesure locale sans réseau ni écriture dans le magasin.
import { execFileSync } from 'node:child_process';
import { readFileSync } from 'node:fs';
import { gzipSync } from 'node:zlib';
import { build } from 'esbuild';

const root = new URL('../', import.meta.url);
const sample = `
  const start = performance.now();
  await import('./api/sync.js');
  const { mergeProgress } = await import('./api/_crdt.js');
  const input = { c: { answeredPct: 50, history: [{ at: 1, pct: 50, score: 1, total: 2 }] } };
  function merge() {
    if (!mergeProgress('progress-quiz', {}, input).c.isSubmitted) throw Error('Fusion invalide');
  }
  const ready = performance.now();
  merge();
  const first = performance.now();
  for (let i = 0; i < 1000; i++) merge();
  console.log(JSON.stringify([ready - start, first - ready, performance.now() - first]));
`;
const median = values => values.sort((a, b) => a - b)[Math.floor(values.length / 2)].toFixed(3);
console.log(process.version, process.platform, process.arch);
const samples = Array.from({ length: 11 }, () => JSON.parse(
  execFileSync(process.execPath, ['--input-type=module', '-e', sample], {
    cwd: root, encoding: 'utf8',
  }).trim().split('\n').at(-1)
));
const [imports, first, warm] = [0, 1, 2].map(i => median(samples.map(row => row[i])));
console.log('rust-wasm', { importMs: imports, firstMergeMs: first, warmMergeUs: warm });
const { outputFiles } = await build({
  entryPoints: [new URL('api/sync.js', root).pathname], platform: 'node',
  target: 'node20', format: 'esm', bundle: true, write: false,
});
const js = outputFiles[0].contents;
const wasm = readFileSync(new URL('engines/json_engine.wasm', root));
console.log('Estimation locale en octets', {
  js: js.length, wasm: wasm.length, total: js.length + wasm.length,
  gzip: gzipSync(js).length + gzipSync(wasm).length,
});
