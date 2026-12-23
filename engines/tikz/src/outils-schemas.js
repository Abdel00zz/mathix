/* Ce que tous les schémas partagent : nombres écrits court, entiers vérifiés, apparition par étapes. */
import { ErreurTikz } from './expression.js';

export const N = x => String(+(+x).toFixed(4));
/** Part de l'étape i quand l'avancement global est u : 0 avant, 1 après. */
export const etape = (u, i) => `max(0,min(1,(${u})-${i}))`;
export const mod = (a, n) => ((a % n) + n) % n;
export const entier = (s, i, a, b) => { const x = Math.round(s.num(s.arg(i))); if (!(x >= a && x <= b)) throw new ErreurTikz(`\\${s.n} : un entier entre ${a} et ${b}`); return x; };
/** Le morceau i apparaît, ou se trace, quand l'avancement arrive à lui. Sans avancement, il est là. */
export const monte = (u, i) => (u ? `,opacity={${etape(u, i)}}` : '');
export const trait = (u, i) => (u ? `,trace={${etape(u, i)}}` : '');
