/* Mouvement : des équations différentielles résolues une fois, puis relues à tout instant.
   \mouvement{\t}{0:12}{y=3,v=0}{y'=\v,v'=-9.8*\y} donne \y et \v à l'instant \t, et les fonctions y(…) et v(…).
   L'animation peut donc avancer, reculer, s'arrêter : l'image ne dépend que de \t. */
import { Simulation } from './simulation.js';
import { compile, ErreurTikz } from './expression.js';
import { coupe, nu } from './lecture.js';

/* « y'=\v, v'=-\y » → [['y', '\v'], ['v', '-\y']] */
function egalites(s, prime) {
  return coupe(nu(s), ',').map(x => x.trim()).filter(Boolean).map(x => {
    const m = /^\\?([A-Za-z]+)\s*('?)\s*=(?!=)\s*([\s\S]+)$/.exec(x);
    if (!m || (m[2] === "'") !== prime) throw new ErreurTikz(`\\mouvement : ${prime ? 'écrivez x\'=…' : 'écrivez x=…'} au lieu de « ${x} »`);
    return [m[1], m[3].trim()];
  });
}
/* « \y<0 : y=0, v=-.8*\v ; … » */
const chocs = s => coupe(s, ';').filter(x => x.trim()).map(x => { const q = coupe(x, ':'); if (q.length !== 2) throw new ErreurTikz('\\mouvement : un choc s’écrit « condition : x=…, v=… »'); return { c: q[0].trim(), a: egalites(q[1], false) }; });

/** Résout et garde toutes les positions. `lu` retient les réglages dont le mouvement dépend. */
function resous(D, env) {
  const W = Object.create(null), lu = new Map(), noms = [...new Set([...D.etat.map(x => x[0]), ...D.derive.map(x => x[0])])], m = noms.length;
  for (const [n] of D.derive) if (!D.etat.some(x => x[0] === n)) throw new ErreurTikz(`\\mouvement : donnez la valeur de départ de ${n}`);
  const lire = n => { if (n === D.temps) return D.t0 + W.t; if (n in W && n !== 't') return W[n]; const v = env.lire(n); lu.set(n, v); return v; };
  const S = new Simulation({ etat: D.etat, derive: D.derive, evenements: D.chocs, chaque: [], fin: null, pas: null }, W, { lire, fonction: n => env.fonction(n), alea: () => 0.5, radians: false });
  const n = D.n, h = (D.t1 - D.t0) / n, Y = new Float64Array((n + 1) * m), pose = i => { for (let j = 0; j < m; j++) { const v = +W[noms[j]]; if (!Number.isFinite(v)) throw new ErreurTikz(`\\mouvement : ${noms[j]} devient infini vers ${D.temps} = ${+(D.t0 + i * h).toFixed(2)}`); Y[i * m + j] = v; } };
  S.init(); pose(0); for (let i = 1; i <= n; i++) { S.unPas(h); W.t = i * h; pose(i); }
  const a = (j, t) => { const x = Math.min(n, Math.max(0, (t - D.t0) / h)) || 0, i = Math.min(n - 1, Math.floor(x)), u = x - i; return Y[i * m + j] * (1 - u) + Y[(i + 1) * m + j] * u; };
  return { ...D, noms, lu, a, f: noms.map((_, j) => (e, q) => a(j, q[0])) };
}

const memo = new Map();
/** La solution, reprise de mémoire tant que les réglages lus n'ont pas changé. */
function solution(cle, D, env) {
  const L = memo.get(cle) || [], S = L.find(s => { for (const [n, v] of s.lu) if (env.lire(n) !== v) return false; return true; });
  if (S) return S;
  const N = resous(D, env); if (memo.size > 40) memo.clear(); memo.set(cle, [N, ...L].slice(0, 6)); return N;
}

export const MOUVEMENT = {
  mouvement: { o: ['chocs', 'pas'], f(s) {
    const v = /^\s*\\([A-Za-z]+)\s*$/.exec(s.arg(0)), b = coupe(s.arg(1), ':').map(z => s.num(z)); if (!v) throw new ErreurTikz('\\mouvement : le temps s’écrit \\t'); if (b.length !== 2 || !(b[1] > b[0])) throw new ErreurTikz('\\mouvement : écrivez la durée {0:10}');
    const T = b[1] - b[0], n = s.O.pas ? Math.ceil(T / s.opt('pas', 0.01)) : Math.min(6000, Math.max(600, Math.ceil(240 * T))); if (!(n >= 1 && n <= 40000)) throw new ErreurTikz('\\mouvement : 40 000 pas au plus');
    const D = { temps: v[1], t0: b[0], t1: b[1], n, etat: egalites(s.arg(2), false), derive: egalites(s.arg(3), true), chocs: chocs(s.txt('chocs')) }, S = solution([...s.a.slice(0, 1), ...b, ...s.a.slice(2), s.txt('chocs'), n].join('§'), D, s.env), it = s.it, brut = s.env.lire(v[1]);
    let t = brut === undefined ? b[1] : typeof brut === 'number' ? brut : compile(String(brut))(s.env); if (brut === undefined) it.ecrisVar(s.env, v[1], t); t = Math.min(b[1], Math.max(b[0], t));
    const R = [`\\def\\${v[1]}{${+t.toFixed(4)}}`];
    S.noms.forEach((x, j) => { const y = S.a(j, t); it.ecrisVar(s.env, x, y); it.ecrisVar(s.env, 'f(' + x, S.f[j]); R.push(`\\def\\${x}{${+y.toFixed(5)}}`); });
    it.ecrisVar(s.env, '§mouvement', S); s.effet = R.join('\n'); return '';
  } },
  /* \trajectoire[de=0,a=\t,releve=.5,estompe]{\x,\y} : le chemin suivi, relu dans la solution */
  trajectoire: { o: ['de', 'a', 'releve', 'estompe', 'points', 'rayon'], f(s) {
    const S = s.env.lire('§mouvement'); if (!S) throw new ErreurTikz('\\trajectoire : écrivez d’abord \\mouvement');
    const q = coupe(nu(s.arg(0)), ',').map(x => compile(x)), w = s.env.enfant(), v = s.env.lire(S.temps), ici = Math.min(S.t1, Math.max(S.t0, typeof v === 'number' ? v : S.t1)), a = Math.max(S.t0, s.opt('de', S.t0)), b = Math.min(S.t1, s.opt('a', ici)), n = Math.round(s.opt('points', 480)); if (q.length < 2 || q.length > 3) throw new ErreurTikz('\\trajectoire attend {x,y}'); if (!(n >= 10 && n <= 3000)) throw new ErreurTikz('\\trajectoire : de 10 à 3000 points');
    const en = t => { w.v[S.temps] = t; S.noms.forEach((x, j) => { w.v[x] = S.a(j, t); }); return `(${q.map(f => +f(w).toFixed(3)).join(',')})`; }, pas = (S.t1 - S.t0) / n, L = [], R = [];
    if (b > a + 1e-9) { L.push(en(a)); for (let i = Math.floor((a - S.t0) / pas) + 1; S.t0 + i * pas < b - 1e-9; i++) L.push(en(S.t0 + i * pas)); L.push(en(b)); }
    const trace = (P, o) => { if (P.length > 1) R.push(`\\draw[blue,thick,line join=round${o}${s.plus}] ${P.join(' -- ')};`); };
    if ('estompe' in s.O) { const k = Math.min(14, L.length - 1); for (let i = 0; i < k; i++) trace(L.slice(Math.floor((i * (L.length - 1)) / k), Math.floor(((i + 1) * (L.length - 1)) / k) + 1), `,opacity=${+((i + 1) / k).toFixed(2)}`); } else trace(L, '');
    if (s.O.releve) { const d = s.opt('releve', 0.5), r = +(s.opt('rayon', 1.8) * s.u).toFixed(4); if (!(d > 0) || (b - a) / d > 300) throw new ErreurTikz('\\trajectoire : releve trop petit'); for (let i = 0; a + i * d <= b + 1e-9; i++) R.push(`\\fill[blue${s.plus}] ${en(a + i * d)} circle (${r});`); }
    return R.join('\n');
  } },
};
