/* Calcul des graphes cartésiens par le cœur Rust. */
import { traduit, avecValeurs } from './programme.js';
import { comp } from './geometrie.js';
import { grapheRust } from './coeur.js';

const programmes = new WeakMap();

export function graphe(c, e, env, variable, n, a, b, k) {
  if (c.t !== 'xy' || c.z != null || c.x !== '\\' + variable || e.ax?.nl || env.radians) return null;
  // L'abscisse figure dans c.x, donc la clé identifie aussi la variable locale.
  if (!programmes.has(c)) programmes.set(c, traduit(c.y, [variable], 128));
  const p = programmes.get(c);
  if (!p) return null;
  const code = avecValeurs(p, env);
  if (!code) return null;
  const m = comp(e.m, [e.x[0], e.x[1], e.y[0], e.y[1], 0, 0]);
  return grapheRust(n, a, b, k, m, code);
}
