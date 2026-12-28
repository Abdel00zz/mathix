// node scripts/demo-scene-mixte.mjs [fichier.html] après la construction Rust.
// Le même Atelier s'ouvre hors ligne depuis un seul fichier, y compris en file://.
import { build } from 'esbuild';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { resolve, dirname } from 'node:path';

const sortie = resolve(process.argv[2] || 'dist/scene-mixte.html');
const base64 = chemin => readFileSync(chemin).toString('base64');
const { outputFiles } = await build({
  stdin: {
    contents: `import { atelierMixte } from './assets/js/express/atelier-mixte.js';
      import { monterSceneMixte } from './engines/tikz/src/mixte/lecteur.js';
      const octets = Uint8Array.from(atob(document.getElementById('moteur').textContent), c => c.charCodeAt(0));
      atelierMixte(document.querySelector('main'), { monterSceneMixte }, { wasm: octets });`,
    resolveDir: process.cwd(),
  },
  write: false, bundle: true, format: 'esm', minify: true, target: 'es2020', legalComments: 'none',
});
mkdirSync(dirname(sortie), { recursive: true });
writeFileSync(sortie, `<!doctype html>
<html lang="fr"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Un point sur un segment · TikZ-Dyna 3.8</title>
<style>
@font-face{font-family:KaTeX_Math;font-style:italic;src:url('data:font/woff2;base64,${base64('vendor/katex/fonts/KaTeX_Math-Italic.woff2')}') format('woff2')}
body{margin:0;background:#f4f7fc}main{display:block;max-width:1060px;margin:0 auto}
</style></head><body><main></main>
<script id="moteur" type="application/wasm">${base64('engines/scene_mixte.wasm')}</script>
<script type="module">${outputFiles[0].text.replace(/<\/script/gi, '<\\/script')}</script></body></html>`);
console.log(sortie);
