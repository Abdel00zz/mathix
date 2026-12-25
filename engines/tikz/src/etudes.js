/* Schémas d'analyse et de nombres complexes : suite récurrente, aire par des rectangles,
   racines n-ièmes. Le moteur calcule les points ; le dessin sort en TikZ ordinaire. */
import { compile, ErreurTikz } from './expression.js';
import { nu } from './lecture.js';
import { N, entier, monte, trait } from './outils-schemas.js';

/** La fonction écrite dans l'argument i, avec \x pour variable. */
function fonction(s, i) {
  const f = compile(nu(s.arg(i))), w = s.env.enfant();
  return x => { w.v.x = x; return f(w); };
}
/** La courbe de f sur [a ; b] ; elle s'interrompt là où f n'existe pas. */
function courbe(f, a, b, st, borne = 1e4) {
  const R = []; let L = [];
  const finit = () => { if (L.length > 1) R.push(`\\draw[${st}] ${L.join(' -- ')};`); L = []; };
  for (let i = 0; i <= 120; i++) { const x = a + ((b - a) * i) / 120, y = f(x); if (Number.isFinite(y) && Math.abs(y) < borne) L.push(`(${N(x)},${N(y)})`); else finit(); }
  finit(); return R.join('\n');
}

export const ETUDES = {
  /* \escalier[termes=6,avance=\u]{sqrt(\x+2)}{0:3}{0.4} : u_{n+1}=f(u_n), entre la courbe et y=x */
  escalier: { o: ['termes', 'avance', 'nom', 'sans noms'], f(s) {
    const f = fonction(s, 0), [a, b] = s.bornes(s.arg(1), 1), n = Math.round(s.opt('termes', 5)), u = s.O.avance, nom = s.txt('nom', 'u'), R = [];
    if (!(n >= 1 && n <= 40)) throw new ErreurTikz('\\escalier : de 1 à 40 termes');
    const U = [s.num(s.arg(2))]; for (let i = 0; i < n; i++) U.push(f(U[i]));
    if (U.some(x => !Number.isFinite(x))) throw new ErreurTikz('\\escalier : un terme de la suite n’existe pas');
    R.push(`\\draw[gray,densely dashed] (${N(a)},${N(a)}) -- (${N(b)},${N(b)});`, courbe(f, a, b, `thick${s.plus}`, Math.abs(b - a) * 4));
    for (let i = 0; i < n; i++) {
      const x = N(U[i]), y = N(U[i + 1]);
      R.push(`\\draw[blue,thick${trait(u, i)}] (${x},${i ? x : 0}) -- (${x},${y}) -- (${y},${y});`, `\\draw[gray,dotted${monte(u, i)}] (${y},${y}) -- (${y},0);`);
    }
    /* deux noms trop proches ne s'écrivent pas l'un sur l'autre */
    const poses = [];
    U.forEach((x, i) => {
      R.push(`\\fill[blue${i ? monte(u, i - 1) : ''}] (${N(x)},0) circle (${N(1.8 * s.u)});`);
      if ('sans noms' in s.O || poses.some(p => Math.abs(p - x) < 17 * s.u)) return;
      poses.push(x); R.push(`\\node[below=2pt${i ? monte(u, i - 1) : ''}] at (${N(x)},0) {$${nom}_{${i}}$};`);
    });
    return R.join('\n');
  } },
  /* \rectangles[n=8,cote=gauche]{\x*\x/4+1}{0:4} : somme des aires, qui approche l'intégrale */
  rectangles: { o: ['n', 'cote', 'avance', 'sans courbe'], f(s) {
    const f = fonction(s, 0), [a, b] = s.bornes(s.arg(1), 1), n = Math.round(s.opt('n', 6)), k = { gauche: 0, droite: 1, milieu: 0.5 }[s.txt('cote', 'gauche').trim()], u = s.O.avance, h = (b - a) / n, R = [];
    if (!(n >= 1 && n <= 200)) throw new ErreurTikz('\\rectangles : de 1 à 200 rectangles');
    if (k === undefined) throw new ErreurTikz('\\rectangles : cote=gauche, droite ou milieu');
    for (let i = 0; i < n; i++) { const y = f(a + (i + k) * h); if (Number.isFinite(y)) R.push(`\\filldraw[fill=blue!14,draw=blue!60,thin${monte(u, i)}] (${N(a + i * h)},0) rectangle (${N(a + (i + 1) * h)},${N(y)});`); }
    if (!('sans courbe' in s.O)) R.push(courbe(f, a, b, `thick${s.plus}`));
    return R.join('\n');
  } },
  /* \racinesunite[module=2,argument=30,avance=\u]{5} : les solutions de z^n = a, sommets d'un polygone régulier */
  racinesunite: { o: ['module', 'argument', 'avance', 'nom', 'sans noms'], f(s) {
    const n = entier(s, 0, 2, 24), r = s.opt('module', 2), t0 = s.opt('argument', 0), u = s.O.avance, nom = s.txt('nom', 'z'), P = [], R = [];
    if (!(r > 0)) throw new ErreurTikz('\\racinesunite : module strictement positif');
    for (let i = 0; i < n; i++) { const d = t0 + (360 * i) / n, t = (d * Math.PI) / 180; P.push([r * Math.cos(t), r * Math.sin(t), d]); }
    R.push(`\\draw[gray!70] (0,0) circle (${N(r)});`);
    P.forEach((p, i) => { const q = P[(i + 1) % n]; R.push(`\\draw[blue,thick${s.plus}${trait(u, i + 1)}] (${N(p[0])},${N(p[1])}) -- (${N(q[0])},${N(q[1])});`); });
    P.forEach((p, i) => {
      R.push(`\\draw[gray!60,thin${monte(u, i)}] (0,0) -- (${N(p[0])},${N(p[1])});`, `\\fill[blue${monte(u, i)}] (${N(p[0])},${N(p[1])}) circle (${N(1.8 * s.u)});`);
      if (!('sans noms' in s.O)) R.push(`\\node[inner sep=0pt${monte(u, i)}] at (${N(p[2])}:${N(r + 11 * s.u)}) {$${nom}_{${i}}$};`);
    });
    return R.join('\n');
  } },
};
