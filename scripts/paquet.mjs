// node scripts/paquet.mjs [dossier] : réunit le moteur de scènes dans un dossier autonome, dist/mathix-scene par défaut.
// Rien n'est publié : le paquet est marqué « private » et ne porte aucune licence tant que le propriétaire ne l'a pas décidé.
import fs from 'node:fs';
import path from 'node:path';
import { gzipSync } from 'node:zlib';
import esbuild from 'esbuild';

const ici = 'engines/tikz/paquet', vers = process.argv[2] ?? 'dist/mathix-scene', wasm = process.env.MANIM_WASM ?? 'engines/manim_engine.wasm';
const version = JSON.parse(fs.readFileSync(path.join(ici, 'package.json'), 'utf8')).version;
fs.rmSync(vers, { recursive: true, force: true });
fs.cpSync(ici, vers, { recursive: true });
await esbuild.build({ entryPoints: ['engines/tikz/src/manim/balise.js'], bundle: true, format: 'esm', minify: true, target: 'es2022', legalComments: 'none', banner: { js: `/* mathix-scene ${version} */` }, outfile: path.join(vers, 'mathix-scene.js') });
fs.copyFileSync(wasm, path.join(vers, 'manim_engine.wasm'));
const poids = (f) => { const o = fs.readFileSync(path.join(vers, f)); return `${f} : ${(o.length / 1024).toFixed(0)} Ko, ${(gzipSync(o, { level: 9 }).length / 1024).toFixed(0)} Ko compressé`; };
console.log(`${vers}, version ${version}\n${['mathix-scene.js', 'manim_engine.wasm'].map(poids).join('\n')}`);
