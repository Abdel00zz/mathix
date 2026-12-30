// Assemble l'exposé autonome après npm run build:rust. Aucune requête en file://.
import { build } from 'esbuild';
import { mkdirSync, readFileSync, writeFileSync } from 'node:fs';
import { dirname, resolve } from 'node:path';

const sortie = resolve(process.argv[2] || 'dist/largeur-constante.html');
const base = 'engines/tikz/exposes/largeur/';
const lire = fichier => readFileSync(fichier, 'utf8');
const base64 = fichier => readFileSync(fichier).toString('base64');
const { outputFiles } = await build({
  entryPoints: [base + 'expose.js'], loader: { '.py': 'text', '.tikz': 'text' },
  write: false, bundle: true, format: 'esm', minify: true, target: 'es2020',
});
const maths = lire('vendor/katex/katex.min.css').replace(
  /url\(fonts\/([\w-]+\.woff2)\) format\("woff2"\)[^;}]+/g,
  (_, police) => `url(data:font/woff2;base64,${base64('vendor/katex/fonts/' + police)}) format("woff2")`,
);
// Le texte dit sous les figures : les lettres de LaTeX, accents compris.
const latin = [[400, 'regular'], [700, 'bold']].map(([g, nom]) => `@font-face{font-family:"Latin Modern";font-weight:${g};src:url(data:font/woff2;base64,${base64(`assets/fonts/lm-roman-${nom}.woff2`)}) format("woff2")}`).join('');
const style = [maths, latin, lire('engines/tikz/src/style.css'), lire(base + 'expose.css')].join('\n');
const scripts = ['manim', 'figure'].map(id =>
  `<script id="${id}" type="application/wasm">${base64('engines/' + id + '_engine.wasm')}</script>`,
).join('\n') + `\n<script type="module">${outputFiles[0].text.replace(/<\/script/gi, '<\\/script')}</script>`;
mkdirSync(dirname(sortie), { recursive: true });
writeFileSync(sortie, lire(base + 'page.html').replace('/* STYLE */', () => style).replace('<!-- MOTEURS -->', () => scripts));
console.log(sortie);
