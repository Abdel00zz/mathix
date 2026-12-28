/* Calcul des graphes cartésiens par le cœur Rust. On observe le parseur
   pgfmath existant pour conserver ses priorités et ses conventions d'angle. */
import { analyse } from './expression.js';
import { comp } from './geometrie.js';
import { grapheRust } from './coeur.js';

// Correspondance avec graphe.rs. Le programme est borné des deux côtés.
const binaires = new Map([['+', 2], ['-', 3], ['*', 4], ['/', 5], ['^', 6], ['pow', 6]]);
const unaires = new Map([
  ['-', 7], ['abs', 8], ['sqrt', 9], ['exp', 10], ['ln', 11], ['sinr', 12], ['cosr', 13],
  ['tanr', 14], ['sin', 15], ['cos', 16], ['tan', 17], ['deg', 18], ['rad', 19],
]);
const programmes = new WeakMap();

function traduit(source, variable) {
  // Les conditions, les listes et les factorielles gardent leur sémantique JS.
  if (source.length > 512 || /[!?:[\]]/.test(source)) return null;
  const code = [], parametres = [];
  let admis = true;
  const f = analyse(source, (op, n) => {
    if (op === 'nombre') code.push(0, n);
    else if (op === 'variable') {
      if (n === variable) code.push(1);
      else {
        parametres.push({ nom: n, i: code.length + 1 });
        code.push(0, 0);
      }
    } else {
      const numero = n === 1 ? unaires.get(op) : n === 2 ? binaires.get(op) : undefined;
      if (numero) code.push(numero); else admis = false;
    }
  });
  return admis && !f.unite && code.length <= 128 ? { code, parametres } : null;
}

export function graphe(c, e, env, variable, n, a, b, k) {
  if (c.t !== 'xy' || c.z != null || c.x !== '\\' + variable || e.ax?.nl || env.radians) return null;
  // L'abscisse figure dans c.x, donc la clé identifie aussi la variable locale.
  if (!programmes.has(c)) programmes.set(c, traduit(c.y, variable));
  const p = programmes.get(c);
  if (!p) return null;
  for (const { nom, i } of p.parametres) {
    const x = env.lire(nom); // enregistre la dépendance pour la prochaine image
    if (!Number.isFinite(x)) return null;
    p.code[i] = x;
  }
  const m = comp(e.m, [e.x[0], e.x[1], e.y[0], e.y[1], 0, 0]);
  return grapheRust(n, a, b, k, m, p.code);
}
