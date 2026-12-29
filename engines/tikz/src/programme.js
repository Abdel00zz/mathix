/* Traduit une expression pgfmath en programme pour le cœur Rust (programme.rs). On observe le
   parseur existant pour conserver ses priorités et ses conventions d'angle. */
import { analyse } from './expression.js';

// Mêmes numéros que programme.rs. La taille est bornée des deux côtés.
const binaires = new Map([['+', 2], ['-', 3], ['*', 4], ['/', 5], ['^', 6], ['pow', 6], ['min', 27], ['max', 28]]);
const unaires = new Map([
  ['-', 7], ['abs', 8], ['sqrt', 9], ['exp', 10], ['ln', 11], ['sinr', 12], ['cosr', 13],
  ['tanr', 14], ['sin', 15], ['cos', 16], ['tan', 17], ['deg', 18], ['rad', 19],
  ['sinh', 21], ['cosh', 22], ['tanh', 23], ['asin', 24], ['acos', 25], ['atan', 26],
]);
const VARIABLES = [1, 20];

/** { code, parametres } ou null. `variables` : une ou deux, dans l'ordre. */
export function traduit(source, variables, max = 256) {
  // Les conditions, les listes et les factorielles gardent leur sémantique JS.
  if (source.length > 1024 || /[!?:[\]]/.test(source)) return null;
  const code = [], parametres = [];
  let admis = true;
  const f = analyse(source, (op, n) => {
    if (op === 'nombre') code.push(0, n);
    else if (op === 'variable') {
      const k = variables.indexOf(n);
      if (k >= 0) code.push(VARIABLES[k]);
      else {
        parametres.push({ nom: n, i: code.length + 1 });
        code.push(0, 0);
      }
    } else {
      const numero = n === 1 ? unaires.get(op) : n === 2 ? binaires.get(op) : undefined;
      if (numero) code.push(numero); else admis = false;
    }
  });
  return admis && !f.unite && code.length <= max ? { code, parametres } : null;
}

/** Le programme avec les valeurs actuelles des paramètres, ou null si l'un d'eux n'est pas un nombre. */
export function avecValeurs({ code, parametres }, env) {
  if (!parametres.length) return code;
  const r = code.slice();
  for (const { nom, i } of parametres) {
    const x = env.lire(nom); // enregistre la dépendance pour la prochaine image
    if (typeof x !== 'number' || !Number.isFinite(x)) return null;
    r[i] = x;
  }
  return r;
}
