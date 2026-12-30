/* Assemble une page autonome : un seul fichier HTML, qui s'ouvre sans serveur et sans réseau.
   Le moteur, KaTeX, les polices et les cœurs Rust voyagent dedans. Sert aux activités et aux leçons. */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import * as esbuild from 'esbuild';

export const RACINE = path.join(path.dirname(fileURLToPath(import.meta.url)), '../..');
export const texte = f => fs.readFileSync(path.join(RACINE, f), 'utf8');
const donnee = (type, f) => `data:${type};base64,${fs.readFileSync(path.join(RACINE, f)).toString('base64')}`;
const net = s => s.replace(/<\/script/gi, '<\\/script');

/** titre : celui de l'onglet ; module : le fichier qui exporte demarre(options) ; options : ce qu'il reçoit, avec katex, coeur et calcul ;
    styles : les feuilles de la page ; sortie : le fichier écrit dans dist/. Rend le poids en octets. */
export async function assemble({ titre, module, options, styles, sortie }) {
  const wasm = f => JSON.stringify(donnee('application/wasm', `engines/${f}.wasm`));
  const entree = `import { demarre } from ${JSON.stringify(path.join(RACINE, module))};
demarre({ ...${JSON.stringify(options)}, katex: globalThis.katex, coeur: ${wasm('figure_engine')}, calcul: ${wasm('calcul')} });`;
  const js = await esbuild.build({ stdin: { contents: entree, resolveDir: RACINE, loader: 'js' }, bundle: true, format: 'esm', minify: true, write: false, charset: 'utf8', external: ['*.wasm'], logLevel: 'error' });
  const css = [
    texte('vendor/katex/katex.min.css').replace(/url\((fonts\/[^)]+\.woff2)\)/g, (_, f) => `url(${donnee('font/woff2', `vendor/katex/${f}`)})`).replace(/,url\(fonts\/[^)]+\) format\("(?:woff|truetype)"\)/g, ''),
    texte('engines/tikz/src/style.css'),
    texte('scripts/pages/base.css').replace(/url\((jakarta[^)]*\.woff2)\)/g, (_, f) => `url(${donnee('font/woff2', `scripts/pages/${f}`)})`),
    ...styles.map(texte),
  ];
  const page = `<!doctype html>
<html lang="fr">
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1,viewport-fit=cover">
<title>${titre}</title>
${css.map(c => `<style>${c}</style>`).join('\n')}
<body class="act">
<main id="page"></main>
<script>${net(texte('vendor/katex/katex.min.js'))}</script>
<script type="module">${net(js.outputFiles[0].text)}</script>
</body>
</html>
`;
  fs.mkdirSync(path.join(RACINE, 'dist'), { recursive: true });
  fs.writeFileSync(path.join(RACINE, 'dist', sortie), page);
  return page.length;
}
