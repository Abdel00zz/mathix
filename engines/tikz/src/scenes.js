/* Scènes : ce que Manim, JSXGraph, Desmos ou D3 savent montrer, écrit en une commande.
   Courbe et région définies par une condition, lignes de courant, lieu d'un point, sécante qui
   devient tangente, barres qui poussent, réseau qui se range seul. Le dessin sort en TikZ ordinaire. */
import { compile, ErreurTikz, FONCTIONS } from './expression.js';
import { coupe, nu } from './lecture.js';
import { N, trait } from './outils-schemas.js';
import { coeurPret } from './coeur.js';

const chemin = (L, ferme) => L.map(p => `(${N(p[0])},${N(p[1])})`).join(' -- ') + (ferme ? ' -- cycle' : '');
/* Une courbe calculée point par point : TikZ ordinaire, que le cœur rend parfaitement lisse. */
const courbe = (L, ferme) => (coeurPret() && L.length >= 12 ? `plot[smooth] coordinates {${[...L, ...(ferme ? [L[0]] : [])].map(p => `(${N(p[0])},${N(p[1])})`).join(' ')}}${ferme ? ' -- cycle' : ''}` : chemin(L, ferme));
/** Une expression de \x et \y. */
function plan(s, texte) {
  const f = compile(nu(texte)), w = s.env.enfant();
  return (x, y) => { w.v.x = x; w.v.y = y; return f(w); };
}
function fonction(s, i) { const f = compile(nu(s.arg(i))), w = s.env.enfant(); return x => { w.v.x = x; return f(w); }; }

/** Ligne de niveau 0 de F, par carrés : des lignes brisées ouvertes ou fermées. `bord` ferme la région F > 0 sur le cadre. */
export function niveau(F, [x0, x1], [y0, y1], n, bord) {
  const o = bord ? 1 : 0, m = n + 2 * o, X = i => x0 + ((x1 - x0) * Math.min(n, Math.max(0, i - o))) / n, Y = j => y0 + ((y1 - y0) * Math.min(n, Math.max(0, j - o))) / n;
  const V = []; for (let i = 0; i <= m; i++) { V.push([]); for (let j = 0; j <= m; j++) { const dehors = bord && (i < 1 || j < 1 || i > n + 1 || j > n + 1); let v = dehors ? -Infinity : F(X(i), Y(j)); if (Number.isNaN(v)) v = bord ? -Infinity : NaN; V[i].push(v === 0 ? 1e-12 : v); } }
  /* où F change de signe sur un côté : interpolation, puis deux corrections */
  const passe = (i, j, k, l) => {
    let [ax, ay, a] = [X(i), Y(j), V[i][j]], [bx, by, b] = [X(k), Y(l), V[k][l]]; if (a === -Infinity) return [bx, by]; if (b === -Infinity) return [ax, ay];
    let p; for (let r = 0; r < 3; r++) { const t = a / (a - b); p = [ax + (bx - ax) * t, ay + (by - ay) * t]; const v = F(p[0], p[1]); if (!Number.isFinite(v) || Math.abs(v) < 1e-10) break; if (v > 0 === a > 0) [ax, ay, a] = [p[0], p[1], v]; else [bx, by, b] = [p[0], p[1], v]; } return p;
  };
  const P = new Map(), voisins = new Map(), lie = (a, b) => { for (const [u, v] of [[a, b], [b, a]]) { if (!voisins.has(u)) voisins.set(u, []); voisins.get(u).push(v); } };
  const cote = (i, j, k, l) => { const c = `${i},${j},${k},${l}`; if (!P.has(c)) P.set(c, passe(i, j, k, l)); return c; };
  for (let i = 0; i < m; i++) for (let j = 0; j < m; j++) {
    const a = V[i][j], b = V[i + 1][j], c = V[i + 1][j + 1], d = V[i][j + 1]; if ([a, b, c, d].some(Number.isNaN)) continue;
    const S = []; if (a > 0 !== b > 0) S.push(['b', cote(i, j, i + 1, j)]); if (b > 0 !== c > 0) S.push(['d', cote(i + 1, j, i + 1, j + 1)]); if (d > 0 !== c > 0) S.push(['h', cote(i, j + 1, i + 1, j + 1)]); if (a > 0 !== d > 0) S.push(['g', cote(i, j, i, j + 1)]);
    if (S.length === 2) lie(S[0][1], S[1][1]);
    else if (S.length === 4) { const z = F((X(i) + X(i + 1)) / 2, (Y(j) + Y(j + 1)) / 2) > 0 === a > 0; if (z) { lie(S[0][1], S[1][1]); lie(S[2][1], S[3][1]); } else { lie(S[0][1], S[3][1]); lie(S[1][1], S[2][1]); } }
  }
  const vus = new Set(), R = [], suis = c => { const L = [c]; vus.add(c); for (;;) { const q = voisins.get(L.at(-1)).find(x => !vus.has(x)); if (q === undefined) return L; vus.add(q); L.push(q); } };
  for (const [c, v] of voisins) if (v.length === 1 && !vus.has(c)) R.push({ L: suis(c), ferme: false });
  for (const c of voisins.keys()) if (!vus.has(c)) R.push({ L: suis(c), ferme: true });
  return R.map(({ L, ferme }) => ({ ferme, L: L.map(c => P.get(c)).filter((p, i, T) => !i || Math.hypot(p[0] - T[i - 1][0], p[1] - T[i - 1][1]) > 1e-9) })).filter(r => r.L.length > 1);
}
const finesse = s => { const n = Math.round(s.opt('finesse', 60)); if (!(n >= 4 && n <= 200)) throw new ErreurTikz(`\\${s.n} : finesse de 4 à 200`); return n; };

export const SCENES = {
  /* \implicite{\x*\x+\y*\y-4}{-3:3}{-3:3} : la courbe F(x ; y) = 0 */
  implicite: { o: ['finesse', 'avance'], f(s) {
    const F = plan(s, s.arg(0)), u = s.O.avance;
    return niveau(F, s.bornes(s.arg(1), 1), s.bornes(s.arg(2), 1), finesse(s), false).map(r => `\\draw[blue,thick${s.plus}${u ? `,trace={${u}}` : ''}] ${courbe(r.L, r.ferme)};`).join('\n');
  } },
  /* \region{\x-\y*\y}{0:4}{-2:2} : là où F(x ; y) est positif. min(F,G) pour « et », max(F,G) pour « ou » */
  region: { o: ['finesse'], f(s) {
    const R = niveau(plan(s, s.arg(0)), s.bornes(s.arg(1), 1), s.bornes(s.arg(2), 1), finesse(s), true).filter(r => r.L.length > 2);
    return R.length ? `\\fill[blue!16,even odd rule${s.plus}] ${R.map(r => chemin(r.L, true)).join(' ')};` : '';
  } },
  /* \courants[avance=\u]{-\y,\x}{-3:3}{-2:2} : lignes de courant d'un champ ; un éclat les parcourt */
  courants: { o: ['ecart', 'avance', 'longueur'], f(s) {
    const q = coupe(s.arg(0), ','), X = s.bornes(s.arg(1), 1), Y = s.bornes(s.arg(2), 1), u = s.O.avance; if (q.length !== 2) throw new ErreurTikz('\\courants attend un champ {P,Q}');
    const P = plan(s, q[0]), Q = plan(s, q[1]), d = s.opt('ecart', Math.min(X[1] - X[0], Y[1] - Y[0]) / 9), max = s.opt('longueur', (X[1] - X[0]) * 1.2), h = d / 4, nx = Math.floor((X[1] - X[0]) / d), ny = Math.floor((Y[1] - Y[0]) / d);
    if (!(d > 0) || nx * ny > 1600) throw new ErreurTikz('\\courants : ecart trop petit');
    const pris = new Map(), cle = (x, y) => `${Math.floor((x - X[0]) / d)},${Math.floor((y - Y[0]) / d)}`, sens = (x, y) => { const a = P(x, y), b = Q(x, y), l = Math.hypot(a, b); return l > 1e-9 && Number.isFinite(l) ? [a / l, b / l] : null; };
    const pas = (p, k) => { const a = sens(...p); if (!a) return null; const b = sens(p[0] + a[0] * k / 2, p[1] + a[1] * k / 2); return b && [p[0] + b[0] * k, p[1] + b[1] * k]; };
    const libre = (p, n) => p[0] >= X[0] && p[0] <= X[1] && p[1] >= Y[0] && p[1] <= Y[1] && [undefined, n].includes(pris.get(cle(...p))), R = [], T = [];
    for (let i = 0; i < nx * ny; i++) T.push([FONCTIONS.hasard(i + 1), i]); T.sort((a, b) => a[0] - b[0]);
    T.forEach(([z, i], n) => {
      const g = [X[0] + ((i % nx) + 0.5) * d, Y[0] + (Math.floor(i / nx) + 0.5) * d]; if (!libre(g, n)) return;
      const bout = k => { const L = []; let p = g; for (let l = 0; l < max / 2; l += h) { p = pas(p, k); if (!p || !libre(p, n)) break; pris.set(cle(...p), n); L.push(p); if (L.length > 8 && Math.hypot(p[0] - g[0], p[1] - g[1]) < h) break; } return L; };
      pris.set(cle(...g), n); const L = [...bout(-h).reverse(), g, ...bout(h)]; if (L.length < 6) return;
      R.push(`\\draw[gray!55,->${s.plus}] ${courbe(L)};`);
      if (u) { const f = `Mod((${u})+${N(z)},1.3)`; R.push(`\\draw[blue,thick,line cap=round,trace={max(0,${f}-.3):min(1,${f})}] ${courbe(L)};`); }
    });
    return R.join('\n');
  } },
  /* \lieu{\t}{0:360}{M}{\coordinate (P) at (\t:2); \coordinate (M) at ($(A)!.5!(P)$);} : la trace de M quand \t varie */
  lieu: { o: ['points', 'avance'], f(s) {
    const v = s.arg(0).trim(), [a, b] = s.bornes(s.arg(1), 1e9), n = Math.round(s.opt('points', 72)), u = s.O.avance, R = []; if (!/^\\[A-Za-z]+$/.test(v)) throw new ErreurTikz('\\lieu : la variable s’écrit \\t'); if (!(n >= 2 && n <= 400)) throw new ErreurTikz('\\lieu : de 2 à 400 points');
    const pose = (t, x) => t.replace(new RegExp(`\\${v}(?![A-Za-z])`, 'g'), `(${N(x)})`), cible = s.arg(2).trim(), prep = s.a[3] || '';
    for (let i = 0; i <= n; i++) { const x = a + ((b - a) * i) / n, c = pose(cible, x); R.push(`${pose(prep, x)}\\coordinate (mt-l${i}) at ${c[0] === '(' ? c : `(${c})`};`); }
    R.push(`\\draw[blue,thick${s.plus}${u ? `,trace={${u}}` : ''}] ${Array.from({ length: n + 1 }, (_, i) => `(mt-l${i})`).join(' -- ')};`); return R.join('\n');
  } },
  /* \secante[longueur=4]{\x*\x/4}{1}{\h} : droite par les points d'abscisses a et a+h ; pour h = 0, la tangente */
  secante: { o: ['longueur', 'sans points'], f(s) {
    const f = fonction(s, 0), a = s.num(s.arg(1)), h = s.a[2] === undefined ? 0 : s.num(s.a[2]), l = s.opt('longueur', 4) / 2, z = Math.abs(h) < 1e-5, y = f(a), b = z ? a : a + h, y2 = f(b), m = z ? (f(a + 1e-5) - f(a - 1e-5)) / 2e-5 : (y2 - y) / h;
    if (![y, y2, m].every(Number.isFinite)) throw new ErreurTikz(`\\${s.n} : la fonction n’existe pas ici`);
    const c = l / Math.hypot(1, m), g = Math.min(a, b), d = Math.max(a, b), en = x => `(${N(x)},${N(y + m * (x - a))})`;
    return `\\draw[blue,thick${s.plus}] ${en(g - c)} -- ${en(d + c)};${'sans points' in s.O ? '' : `\n\\fill (${N(a)},${N(y)}) circle (2pt);${z ? '' : ` \\fill[blue] (${N(b)},${N(y2)}) circle (2pt);`}`}`;
  } },
  /* \barres[avance=\u,marque={1}]{pile/12,face/18} : des barres qui poussent l'une après l'autre */
  barres: { o: ['avance', 'marque', 'hauteur', 'largeur', 'ecart', 'max', 'sans valeurs', 'decimales'], f(s) {
    const L = coupe(s.arg(0), ',').map(x => coupe(x, '/')).map(q => ({ t: nu(q[0]).trim(), v: s.num(q.slice(1).join('/') || '0') })), H = s.opt('hauteur', 3.4), w = s.opt('largeur', 0.6), e = s.opt('ecart', s.O.largeur ? 0.45 : 0.65), M = s.opt('max', Math.max(...L.map(x => Math.abs(x.v))) || 1), u = s.O.avance, q = new Set(coupe(s.txt('marque'), ',').map(x => +x)), R = [], D = Math.round(s.opt('decimales', 2));
    if (L.length > 60) throw new ErreurTikz('\\barres : 60 barres au plus');
    L.forEach((b, i) => {
      const x = i * (w + e), k = u ? `etale(${u},${i},${L.length})` : '1', h = N((H * b.v) / M), haut = `{${h}*${k}}`;
      R.push(`\\fill[blue!${q.has(i + 1) ? 70 : 24}${s.plus}] (${N(x)},0) rectangle (${N(x + w)},${haut});`, `\\node[below=2pt] at (${N(x + w / 2)},0) {${b.t}};`);
      if (!('sans valeurs' in s.O)) R.push(`\\node[above=1pt${u ? `,opacity={borne(4*${k}-3)}` : ''}] at (${N(x + w / 2)},${haut}) {$\\num[${D}]{${N(b.v)}}$};`);
    });
    R.push(`\\draw[gray,semithick] (${N(-e / 2)},0) -- (${N(L.length * (w + e) - e / 2)},0);`); return R.join('\n');
  } },
  /* \reseau[marque={A-B,B-D}]{A-B/3,B-C,C-A,B-D} : un graphe rangé par ressorts, toujours de la même façon */
  reseau: { o: ['largeur', 'hauteur', 'marque', 'avance', 'oriente', 'noeud'], f(s) {
    const arc = x => { const [q, p] = coupe(x, '/'), [a, b] = coupe(q, '-').map(z => z.trim()); return { a, b, p: p ? nu(p).trim() : '' }; }, A = coupe(s.arg(0), ',').filter(x => x.trim()).map(arc), noms = [...new Set(A.flatMap(z => (z.b ? [z.a, z.b] : [z.a])))], n = noms.length, u = s.O.avance;
    if (n > 40) throw new ErreurTikz('\\reseau : 40 sommets au plus');
    const P = noms.map((_, i) => [Math.cos((2 * Math.PI * i) / n), Math.sin((2 * Math.PI * i) / n)]), E = A.filter(z => z.b).map(z => [noms.indexOf(z.a), noms.indexOf(z.b)]), k = 1.6 / Math.sqrt(n);
    for (let r = 0; r < 260; r++) {
      const F = P.map(() => [0, 0]), T = 0.12 * (1 - r / 260), pousse = (i, j, g) => { const dx = P[i][0] - P[j][0], dy = P[i][1] - P[j][1], l = Math.hypot(dx, dy) || 1e-3, f = g(l) / l; F[i][0] += dx * f; F[i][1] += dy * f; F[j][0] -= dx * f; F[j][1] -= dy * f; };
      for (let i = 0; i < n; i++) for (let j = 0; j < i; j++) pousse(i, j, l => (k * k) / l); for (const [i, j] of E) if (i !== j) pousse(i, j, l => (-l * l) / k);
      F.forEach((f, i) => { const l = Math.hypot(...f) || 1; P[i][0] += (f[0] / l) * Math.min(l, T); P[i][1] += (f[1] / l) * Math.min(l, T); });
    }
    const cadre = j => { const v = P.map(p => p[j]), a = Math.min(...v), b = Math.max(...v); return [(a + b) / 2, b - a || 1]; }, [cx, w] = cadre(0), [cy, h] = cadre(1), W = s.opt('largeur', 5), H = s.opt('hauteur', 3.4), R = [], m = new Set(coupe(s.txt('marque'), ',').map(x => x.trim()));
    noms.forEach((z, i) => R.push(`\\node[draw,circle,fill=white,inner sep=2.5pt,minimum size=17pt${s.O.noeud ? ',' + s.txt('noeud') : ''}${s.plus}] (${z}) at (${N(((P[i][0] - cx) / w) * W)},${N(((P[i][1] - cy) / h) * H)}) {$${z}$};`));
    A.filter(z => z.b).forEach((z, i) => { const vu = m.has(`${z.a}-${z.b}`) || m.has(`${z.b}-${z.a}`); R.push(`\\draw[${vu ? 'blue,line width=1.8pt' : 'gray'}${'oriente' in s.O ? ',->' : ''}${trait(u, i)}] (${z.a}) -- (${z.b})${z.p ? ` node[midway,fill=white,inner sep=1.5pt] {$${z.p}$}` : ''};`); });
    return R.join('\n');
  } },
};
SCENES.tangente = { o: SCENES.secante.o, f: SCENES.secante.f };
