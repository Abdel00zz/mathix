/* Schémas d'arithmétique et d'algèbre : tables de lois, classes modulo n, diviseurs, crible,
   algorithme d'Euclide, produit de matrices, applications. Les valeurs sont calculées ici ;
   le dessin sort en TikZ ordinaire, comme les autres schémas. */
import { compile, ErreurTikz } from './expression.js';
import { coupe, nu } from './lecture.js';

const N = x => String(+(+x).toFixed(4)), etape = (u, i) => `max(0,min(1,(${u})-${i}))`, mod = (a, n) => ((a % n) + n) % n;
const entier = (s, i, a, b) => { const x = Math.round(s.num(s.arg(i))); if (!(x >= a && x <= b)) throw new ErreurTikz(`\\${s.n} : un entier entre ${a} et ${b}`); return x; };
const monte = (u, i) => (u ? `,opacity={${etape(u, i)}}` : ''), trait = (u, i) => (u ? `,trace={${etape(u, i)}}` : '');
export const facteurs = n => { const F = []; for (let p = 2; p * p <= n; p++) if (n % p === 0) { let e = 0; while (n % p === 0) { n /= p; e++; } F.push([p, e]); } if (n > 1) F.push([n, 1]); return F; };

export const ALGEBRE = {
  /* \tableloi[nom=$\times$,modulo=5,classes,marque=1,avance=\u]{0,1,2,3,4}{\x*\y}   ou, écrite : {e,a}{e,a;a,e} */
  tableloi: { o: ['nom', 'modulo', 'classes', 'marque', 'diagonale', 'ligne', 'colonne', 'cote', 'avance'], f(s) {
    const E = coupe(s.arg(0), ',').map(z => nu(z).trim()), n = E.length, m = s.O.modulo ? Math.round(s.opt('modulo', 0)) : 0, ecrite = /;/.test(s.arg(1)), u = s.O.avance, cl = 'classes' in s.O, R = [];
    if (n > 16) throw new ErreurTikz('\\tableloi : 16 éléments au plus.');
    const val = ecrite ? coupe(s.arg(1), ';').map(l => coupe(l, ',').map(z => nu(z).trim())) : (() => { const f = compile(nu(s.arg(1))), w = s.env.enfant(), V = E.map(z => s.num(z)); return V.map(x => V.map(y => { w.v.x = x; w.v.y = y; const r = f(w); return String(m ? mod(Math.round(r), m) : +r.toFixed(6)); })); })();
    if (val.length !== n || val.some(l => l.length !== n)) throw new ErreurTikz(`\\tableloi : il faut ${n} lignes de ${n} valeurs`);
    const t = z => (cl ? `$\\overline{${z}}$` : /\$/.test(z) ? z : `$${String(z).replace('.', '{,}')}$`), c = s.opt('cote', Math.max(...[...E, ...val.flat()].map(z => s.largeur(t(z)))) + 15 * s.u), M = s.O.marque === undefined ? [] : coupe(nu(s.txt('marque')), ',').map(z => nu(z).trim()), P = (i, j) => `(${N(j * c)},${N(-i * c)})`;
    const case_ = (i, j, st) => `\\fill[${st}] (${N((j - 0.5) * c)},${N(-(i - 0.5) * c)}) rectangle (${N((j + 0.5) * c)},${N(-(i + 0.5) * c)});`;
    if (s.O.ligne) R.push(case_(+s.opt('ligne', 1), 0, 'blue!22')); if (s.O.colonne) R.push(case_(0, +s.opt('colonne', 1), 'blue!22'));
    for (let i = 1; i <= n; i++) for (let j = 1; j <= n; j++) if (M.includes(val[i - 1][j - 1])) R.push(case_(i, j, `blue!16${monte(u, i)}`)); else if ('diagonale' in s.O && i === j) R.push(case_(i, j, 'blue!8'));
    for (let k = 1; k <= n; k++) R.push(`\\draw[gray!40,very thin] (${N(c / 2)},${N(-(k + 0.5) * c)}) -- (${N((n + 0.5) * c)},${N(-(k + 0.5) * c)}); \\draw[gray!40,very thin] (${N((k + 0.5) * c)},${N(-c / 2)}) -- (${N((k + 0.5) * c)},${N(-(n + 0.5) * c)});`);
    R.push(`\\draw[semithick${s.plus}] (${N(-c / 2)},${N(-c / 2)}) -- (${N((n + 0.5) * c)},${N(-c / 2)}) (${N(c / 2)},${N(c / 2)}) -- (${N(c / 2)},${N(-(n + 0.5) * c)});`, `\\node at ${P(0, 0)} {${s.txt('nom')}};`);
    E.forEach((z, i) => R.push(`\\node at ${P(i + 1, 0)} {${t(z)}}; \\node at ${P(0, i + 1)} {${t(z)}};`));
    val.forEach((l, i) => l.forEach((z, j) => R.push(`\\node[${M.includes(z) ? 'blue' : 'darkgray'}${monte(u, i + 1)}] (mt-c-${i + 1}-${j + 1}) at ${P(i + 1, j + 1)} {${t(z)}};`)));
    return R.join('\n');
  } },
  /* \horloge[pas=3]{7} : on ajoute 3 ; \horloge[fois=2,depart=1]{7} : on multiplie par 2 */
  horloge: { o: ['pas', 'fois', 'depart', 'rayon', 'classes', 'avance', 'centre'], f(s) {
    const n = entier(s, 0, 2, 60), r = s.opt('rayon', Math.max(1.5, n * 0.17)), k = Math.round(s.opt('fois', s.opt('pas', 0))), u = s.O.avance, d = mod(Math.round(s.opt('depart', s.O.fois !== undefined ? 1 : 0)), n), a = i => 90 - (360 * i) / n, R = [`\\draw[gray!45${s.plus}] (0,0) circle (${N(r)});`], suivant = x => mod(s.O.fois !== undefined ? x * k : x + k, n);
    const pt = (i, e = 0) => { const t = (a(i) * Math.PI) / 180; return [(r + e) * Math.cos(t), (r + e) * Math.sin(t)]; }, vus = new Set();
    if (k || s.O.fois !== undefined) { let x = d; for (let i = 0; i < n + 1 && !vus.has(x); i++) { vus.add(x); const y = suivant(x); if (x !== y) { const [p, q] = [pt(x), pt(y)], l = Math.hypot(q[0] - p[0], q[1] - p[1]), g = Math.min(0.12, l * 0.2), v = [(q[0] - p[0]) / l * g, (q[1] - p[1]) / l * g]; R.push(`\\draw[->,blue,thick${trait(u, i)}] (${N(p[0] + v[0])},${N(p[1] + v[1])}) -- (${N(q[0] - v[0])},${N(q[1] - v[1])});`); } x = y; } }
    for (let i = 0; i < n; i++) { const p = pt(i), q = pt(i, 13 * s.u); R.push(`\\fill[${vus.has(i) ? 'blue' : 'black'}] (${N(p[0])},${N(p[1])}) circle (${i === d && k ? 2.6 : 1.7}pt); \\node${vus.has(i) || !k ? '' : '[gray]'} at (${N(q[0])},${N(q[1])}) {$${'classes' in s.O ? `\\overline{${i}}` : i}$}; \\coordinate (h${i}) at (${N(p[0])},${N(p[1])});`); }
    if (s.txt('centre')) R.push(`\\node[fill=white,inner sep=3pt] at (0,0) {${s.txt('centre')}};`);
    return R.join('\n');
  } },
  /* \treillis[etiquette={$\d\mathbb{Z}$}]{12} : diviseurs reliés quand le quotient est premier */
  treillis: { o: ['etiquette', 'marque', 'avance', 'largeur', 'hauteur'], f(s) {
    const n = entier(s, 0, 2, 100000), F = facteurs(n).sort((a, b) => b[1] - a[1] || a[0] - b[0]), k = F.length; if (k > 4) throw new ErreurTikz('\\treillis : quatre facteurs premiers au plus.');
    const dx = s.opt('largeur', 1.25), dy = s.opt('hauteur', 1.15), V = k === 1 ? [0] : k === 2 ? [-1, 1] : k === 3 ? [-1, 1, 0] : [-1.5, 1.5, -0.5, 0.5], u = s.O.avance, M = s.O.marque ? coupe(nu(s.txt('marque')), ',').map(z => Math.round(s.num(z))) : []; let D = [{ d: 1, e: [] }];
    F.forEach(([p, m], i) => { D = D.flatMap(x => Array.from({ length: m + 1 }, (_, e) => ({ d: x.d * p ** e, e: [...x.e, e] }))); }); if (D.length > 60) throw new ErreurTikz('\\treillis : trop de diviseurs.');
    const g = x => x.e.reduce((a, b) => a + b, 0), xy = x => [x.e.reduce((a, e, i) => a + e * V[i], 0) * dx, g(x) * dy], id = d => `mt-d${d}`, R = [];
    for (const x of D) { const p = xy(x), t = s.O.etiquette ? s.txt('etiquette').replace(/\\d(?![A-Za-z])/g, String(x.d)) : `$${x.d}$`; R.push(`\\node[inner sep=3.5pt${M.includes(x.d) ? ',blue' : ''}${s.plus}${monte(u, g(x))}] (${id(x.d)}) at (${N(p[0])},${N(p[1])}) {${t}};`); }
    for (const x of D) for (const [p] of F) if (D.some(y => y.d === x.d * p)) R.push(`\\draw[${M.includes(x.d) && M.includes(x.d * p) ? 'blue,thick' : 'gray'}${trait(u, g(x) + 0.4)}] (${id(x.d)}) -- (${id(x.d * p)});`);
    return R.join('\n');
  } },
  /* \crible[avance=\u]{50} : chaque temps barre les multiples d'un nombre premier */
  crible: { o: ['colonnes', 'cote', 'avance'], f(s) {
    const n = entier(s, 0, 4, 200), m = Math.round(s.opt('colonnes', 10)), c = s.opt('cote', 0.72), u = s.O.avance, P = [], par = Array(n + 1).fill(0), R = [], pos = i => [((i - 1) % m) * c, -Math.floor((i - 1) / m) * c];
    for (let i = 2; i <= n; i++) if (!par[i]) { P.push(i); for (let j = i * i; j <= n; j += i) if (!par[j]) par[j] = i; }
    const temps = P.filter(p => p * p <= n);
    for (let i = 1; i <= n; i++) {
      const [x, y] = pos(i), k = par[i] ? temps.indexOf(par[i]) : -1, premier = i > 1 && !par[i], w = premier && temps.includes(i) ? temps.indexOf(i) : temps.length;
      if (premier) R.push(`\\fill[blue!14${monte(u, w)}] (${N(x)},${N(y)}) circle (${N(c * 0.42)});`);
      R.push(`\\node[${premier ? 'black' : 'gray'}${i === 1 || (par[i] && u) ? `,opacity={${i === 1 ? 0.4 : `1-0.62*${etape(u, k)}`}}` : ''}] at (${N(x)},${N(y)}) {\\small $${i}$};`);
      if (par[i]) R.push(`\\draw[gray${trait(u, k)}] (${N(x - c * 0.27)},${N(y - c * 0.27)}) -- (${N(x + c * 0.27)},${N(y + c * 0.27)});`);
    }
    return R.join('\n');
  } },
  /* \pavage[largeur=8]{21}{6} : l'algorithme d'Euclide pose les plus grands carrés possibles */
  pavage: { o: ['largeur', 'avance', 'sans valeurs'], f(s) {
    let a = entier(s, 0, 1, 100000), b = entier(s, 1, 1, 100000); const A = a, B = b, w = s.opt('largeur', 6) / Math.max(a, b), u = s.O.avance, R = [], L = []; let x = 0, y = 0, k = 0;
    while (b && a) { const large = a >= b, q = Math.floor(large ? a / b : b / a), c = large ? b : a, r = large ? a % b : b % a; if (L.length + q > 80) throw new ErreurTikz('\\pavage : trop de carrés.'); for (let i = 0; i < q; i++) L.push({ x: x + (large ? i * c : 0), y: y + (large ? 0 : i * c), c, k, der: r === 0 }); if (large) { x += q * c; a = r; } else { y += q * c; b = r; } k++; }
    for (const z of L) { R.push(`\\filldraw[fill=${z.der ? 'blue!30' : 'blue!6'},draw=${z.der ? 'blue' : 'gray'}${s.plus}${monte(u, z.k)}] (${N(z.x * w)},${N(-z.y * w)}) rectangle (${N((z.x + z.c) * w)},${N(-(z.y + z.c) * w)});`); if (!('sans valeurs' in s.O) && z.c * w > 0.42) R.push(`\\node[${z.der ? 'blue' : 'darkgray'}${monte(u, z.k)}] at (${N((z.x + z.c / 2) * w)},${N(-(z.y + z.c / 2) * w)}) {$${z.c}$};`); }
    R.push(`\\draw[semithick] (0,0) rectangle (${N(A * w)},${N(-B * w)}); \\node[above=2pt] at (${N((A * w) / 2)},0) {$${A}$}; \\node[left=2pt] at (0,${N((-B * w) / 2)}) {$${B}$};`);
    return R.join('\n');
  } },
  /* \produitmatrices[case=1-2,avance=\u]{1,2;3,4}{5,6;7,8} : une ligne fois une colonne */
  produitmatrices: { o: ['case', 'avance', 'cote', 'jusque'], f(s) {
    const lis = t => coupe(t, ';').map(l => coupe(l, ',').map(z => nu(z).trim())), A = lis(s.arg(0)), B = lis(s.arg(1)), p = A.length, q = B.length, r = B[0].length, u = s.O.avance;
    if (A.some(l => l.length !== q) || B.some(l => l.length !== r)) throw new ErreurTikz('\\produitmatrices : autant de colonnes à gauche que de lignes à droite.');
    const nb = [...A, ...B].flat().every(z => /^-?[\d.]+$/.test(z)), C = s.a[2] ? lis(s.a[2]) : A.map((l, i) => B[0].map((_, j) => (nb ? String(+l.reduce((t, x, k) => t + x * B[k][j], 0).toFixed(6)) : l.map((x, k) => `${x}${B[k][j]}`).join('+')))), W = Math.max(...[...A, ...B, ...C].flat().map(z => s.largeur(`$${z}$`))) + 16 * s.u, c = s.opt('cote', Math.max(W, 0.75)), h = 0.78, R = [], cas = /^(\d+)-(\d+)$/.exec(s.txt('case', '')), [ci, cj] = cas ? [+cas[1], +cas[2]] : [0, 0], X = c * q + 0.5, Y = h * q + 0.45;
    const M = (T, x, y, n, st) => { const L = T[0].length, H = T.length, g = 0.13; T.forEach((l, i) => l.forEach((z, j) => R.push(`\\node[${st(i + 1, j + 1)}] (${n}-${i + 1}-${j + 1}) at (${N(x + (j + 0.5) * c)},${N(y - (i + 0.5) * h)}) {$${z.replace('.', '{,}')}$};`))); R.push(`\\draw[semithick] (${N(x + g)},${N(y)}) to[bend right=12] (${N(x + g)},${N(y - H * h)}) (${N(x + L * c - g)},${N(y)}) to[bend left=12] (${N(x + L * c - g)},${N(y - H * h)});`); };
    if (cas) R.push(`\\fill[blue!12,rounded corners=4pt${monte(u, 0)}] (0.06,${N(-Y - (ci - 1) * h - 0.05)}) rectangle (${N(c * q - 0.06)},${N(-Y - ci * h + 0.05)});`, `\\fill[blue!12,rounded corners=4pt${monte(u, 1)}] (${N(X + (cj - 1) * c + 0.08)},-0.03) rectangle (${N(X + cj * c - 0.08)},${N(-h * q + 0.03)});`, `\\fill[blue!26,rounded corners=4pt${monte(u, 2)}] (${N(X + (cj - 1) * c + 0.08)},${N(-Y - (ci - 1) * h - 0.05)}) rectangle (${N(X + cj * c - 0.08)},${N(-Y - ci * h + 0.05)});`);
    M(A, 0, -Y, 'mt-a', i => (i === ci ? 'blue' : 'black')); M(B, X, 0, 'mt-b', (_, j) => (j === cj ? 'blue' : 'black')); M(C, X, -Y, 'mt-c', (i, j) => (cas ? (i === ci && j === cj ? `blue${monte(u, 2)}` : 'gray!70') : `black${monte(u, (i - 1) * r + j - 1)}`));
    return R.join('\n');
  } },
  /* \application[depart=$G$,arrivee=$G'$,nom=$f$]{$a$,$b$,$c$}{$1$,$2$}{1/1,2/1,3/2} */
  application: { o: ['depart', 'arrivee', 'nom', 'marque', 'ecart', 'avance'], f(s) {
    const E = coupe(s.arg(0), ',').map(z => nu(z)), F = coupe(s.arg(1), ',').map(z => nu(z)), L = coupe(s.arg(2), ',').map(z => coupe(z, '/').map(v => Math.round(s.num(v)))), u = s.O.avance, d = s.opt('ecart', 4), M = s.O.marque ? coupe(nu(s.txt('marque')), ',').map(z => Math.round(s.num(z))) : [], h = 0.72, R = [];
    const y = (i, n) => ((n - 1) / 2 - i) * h, H = Math.max(E.length, F.length) * h * 0.5 + 0.45, l = T => Math.max(0.85, Math.max(...T.map(z => s.largeur(z))) / 2 + 0.55), a = l(E), b = l(F);
    if (L.some(([i, j]) => !E[i - 1] || !F[j - 1])) throw new ErreurTikz('\\application : une flèche part ou arrive hors des ensembles.');
    R.push(`\\filldraw[fill=blue!5,draw=gray${s.plus}] (0,0) ellipse (${N(a)} and ${N(H)}); \\filldraw[fill=blue!5,draw=gray${s.plus}] (${N(d)},0) ellipse (${N(b)} and ${N(H)});`);
    E.forEach((z, i) => R.push(`\\node[left=2pt${M.includes(L.find(([p]) => p === i + 1)?.[1]) ? ',blue' : ''}] at (${N(a * 0.32)},${N(y(i, E.length))}) {${z}}; \\fill (${N(a * 0.32)},${N(y(i, E.length))}) circle (1.6pt);`)); F.forEach((z, i) => R.push(`\\node[right=2pt${M.includes(i + 1) ? ',blue' : ''}] at (${N(d - b * 0.32)},${N(y(i, F.length))}) {${z}}; \\fill (${N(d - b * 0.32)},${N(y(i, F.length))}) circle (1.6pt);`));
    L.forEach(([i, j], k) => { const p = [a * 0.32, y(i - 1, E.length)], q = [d - b * 0.32, y(j - 1, F.length)], g = Math.hypot(q[0] - p[0], q[1] - p[1]), v = [((q[0] - p[0]) / g) * 0.1, ((q[1] - p[1]) / g) * 0.1]; R.push(`\\draw[->,${M.includes(j) ? 'blue,thick' : 'black'}${trait(u, k)}] (${N(p[0] + v[0])},${N(p[1] + v[1])}) -- (${N(q[0] - v[0])},${N(q[1] - v[1])});`); });
    R.push(`\\node at (0,${N(H + 0.35)}) {${s.txt('depart')}}; \\node at (${N(d)},${N(H + 0.35)}) {${s.txt('arrivee')}};`); if (s.txt('nom')) R.push(`\\draw[->] (${N(a * 0.5)},${N(H + 0.42)}) to[bend left=14] node[above] {${s.txt('nom')}} (${N(d - b * 0.5)},${N(H + 0.42)});`);
    return R.join('\n');
  } },
};
