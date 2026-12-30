/* Une page autonome avec les activités d'une classe : un seul fichier, qui s'ouvre sans serveur et sans réseau.
     node scripts/activites-page.mjs [2eme-annee-college]   →   dist/activites-<classe>.html
   Les activités sont dans public/activites/<classe>/ (liste.json et des .tikz), la page et son habit dans scripts/activites/. */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import * as esbuild from 'esbuild';

const R = path.join(path.dirname(fileURLToPath(import.meta.url)), '..'), lis = f => fs.readFileSync(path.join(R, f)), texte = f => lis(f).toString('utf8');
const donnee = (type, f) => `data:${type};base64,${lis(f).toString('base64')}`, classe = process.argv[2] || '2eme-annee-college', D = `public/activites/${classe}`;

const liste = JSON.parse(texte(`${D}/liste.json`));
for (const c of liste.chapitres) { c.code = texte(`${D}/${c.image}`); for (const a of c.activites) a.code = texte(`${D}/${a.src}`); }
const entree = `import { demarre } from './page.mjs';\ndemarre({ liste: ${JSON.stringify(liste)}, katex: globalThis.katex, coeur: ${JSON.stringify(donnee('application/wasm', 'engines/figure_engine.wasm'))}, calcul: ${JSON.stringify(donnee('application/wasm', 'engines/calcul.wasm'))} });`;
const js = await esbuild.build({ stdin: { contents: entree, resolveDir: path.join(R, 'scripts/activites'), loader: 'js' }, bundle: true, format: 'esm', minify: true, write: false, charset: 'utf8', external: ['*.wasm'], logLevel: 'error' });
const css = [
  texte('vendor/katex/katex.min.css').replace(/url\((fonts\/[^)]+\.woff2)\)/g, (_, f) => `url(${donnee('font/woff2', `vendor/katex/${f}`)})`).replace(/,url\(fonts\/[^)]+\) format\("(?:woff|truetype)"\)/g, ''),
  texte('engines/tikz/src/style.css'),
  texte('scripts/activites/style.css').replace(/url\((jakarta[^)]*\.woff2)\)/g, (_, f) => `url(${donnee('font/woff2', `scripts/activites/${f}`)})`),
];
const net = s => s.replace(/<\/script/gi, '<\\/script');
const page = texte('scripts/activites/page.html').replace('<!--STYLES-->', () => css.map(c => `<style>${c}</style>`).join('\n')).replace('<!--SCRIPTS-->', () => `<script>${net(texte('vendor/katex/katex.min.js'))}</script>\n<script type="module">${net(js.outputFiles[0].text)}</script>`);
fs.mkdirSync(path.join(R, 'dist'), { recursive: true });
const sortie = `dist/activites-${classe}.html`; fs.writeFileSync(path.join(R, sortie), page);
console.log(`${sortie} : ${liste.chapitres.length} chapitres, ${liste.chapitres.reduce((s, c) => s + c.activites.length, 0)} activités, ${(page.length / 1e6).toFixed(2)} Mo`);
