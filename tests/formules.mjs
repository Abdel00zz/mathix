/* Les formules des figures comme dans la page : KaTeX, les commandes du site et le moteur math (Rust). */
import fs from 'node:fs';
import path from 'node:path';
import katex from 'katex';
import { appelle, brancherMoteur } from '../assets/js/express/maths.js';
import { brancherFormules } from '../assets/js/express/tikz-kit.js';

const octets = fs.readFileSync(path.resolve(import.meta.dirname, '../engines/math_engine.wasm'));
const { instance } = await WebAssembly.instantiate(octets, {});
const { macros } = appelle(instance.exports, { op: 'macros' });

export function brancher(MT) {
  brancherMoteur(instance.exports);
  brancherFormules(MT, (s) => katex.renderToString(s, { throwOnError: false, strict: false, trust: true, macros: { ...macros } }));
}
