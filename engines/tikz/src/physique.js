/* Physique : ressort, support, forces, champ de charges, ondes, lumière, circuit, gaz, noyaux.
   Chaque commande calcule ses positions avec la loi du cours ; le dessin sort en TikZ ordinaire. */
import { ErreurTikz, FONCTIONS } from './expression.js';
import { coupe, nu } from './lecture.js';
import { N, etape, monte, trait } from './outils-schemas.js';
import { niveau } from './scenes.js';

const { hasard } = FONCTIONS, RAD = Math.PI / 180;
const P = p => `(${N(p[0])},${N(p[1])})`, ligne = L => L.map(P).join(' -- ');
const borne = (x, a = 0, b = 1) => Math.min(b, Math.max(a, x));
/* « 1/(-1,0), -2/(1,0) » : les virgules entre parenthèses ne séparent pas */
const morceaux = t => { const R = []; let p = 0, d = 0; for (let i = 0; i <= t.length; i++) { const c = t[i]; if (c === '\\') { i++; continue; } if (c === undefined || (c === ',' && !p)) { if (t.slice(d, i).trim()) R.push(t.slice(d, i).trim()); d = i + 1; } else if ('({['.includes(c)) p++; else if (')}]'.includes(c)) p--; } return R; };
const paire = (s, t) => { t = nu(t).trim(); const q = coupe(t[0] === '(' ? t.slice(1, -1) : t, ','); if (q.length !== 2) throw new ErreurTikz(`\\${s.n} : deux nombres attendus dans « ${t} »`); return q.map(x => s.num(x)); };
/** Le repère d'un segment : along le long de AB, écart à gauche. */
function axe(s) { const A = s.point(s.arg(0)), B = s.point(s.arg(1)), l = Math.hypot(B[0] - A[0], B[1] - A[1]) || 1e-9, u = [(B[0] - A[0]) / l, (B[1] - A[1]) / l]; return { A, B, l, u, en: (x, y) => [A[0] + x * u[0] - y * u[1], A[1] + x * u[1] + y * u[0]] }; }
/** Un cadre {xmin:xmax}{ymin:ymax} et ce qui en dépasse. */
const cadre = (s, i) => { const [x0, x1] = s.bornes(s.arg(i), 1e9), [y0, y1] = s.bornes(s.arg(i + 1), 1e9); return { x0, x1, y0, y1, clip: `\\clip (${N(x0)},${N(y0)}) rectangle (${N(x1)},${N(y1)});`, dans: (p, m = 0) => p[0] >= x0 - m && p[0] <= x1 + m && p[1] >= y0 - m && p[1] <= y1 + m }; };

/* ---------- composants d'un circuit : dessinés le long de x, centrés en 0 ; `e` = état de 0 à 1 ---------- */
const COMPOSANTS = {
  pile: { a: 0.09, f: t => [t.trait('very thick', [0.09, 0.32], [0.09, -0.32]), t.trait('line width=3.4pt', [-0.09, 0.17], [-0.09, -0.17])] },
  resistance: { a: 0.46, f: t => [t.boite(0.46, 0.17)] },
  condensateur: { a: 0.11, f: (t, e) => [t.trait('very thick', [-0.11, 0.34], [-0.11, -0.34]), t.trait('very thick', [0.11, 0.34], [0.11, -0.34]), ...(e === null ? [] : [-0.22, 0.22].flatMap(y => [t.texte([-0.27, y], '+', 'blue', Math.abs(e)), t.texte([0.27, y], '-', 'orange', Math.abs(e))]))] },
  bobine: { a: 0.52, f: t => [t.courbe(Array.from({ length: 65 }, (_, i) => { const z = i / 16, k = Math.floor(Math.min(3.999, z)), a = Math.PI * (z - k); return [-0.52 + 0.26 * k + 0.13 * (1 - Math.cos(a)), 0.2 * Math.sin(a)]; }))] },
  interrupteur: { a: 0.36, f: (t, e) => { const a = 32 * RAD * (1 - (e ?? 1)); return [t.trait('very thick', [-0.36, 0], [-0.36 + 0.72 * Math.cos(a), 0.72 * Math.sin(a)]), t.point([-0.36, 0]), t.point([0.36, 0])]; } },
  lampe: { a: 0.26, f: (t, e) => { const c = 0.26 * Math.SQRT1_2; return [...(e ? [t.rond(0.26 + 0.22 * borne(e), `orange,opacity=${N(0.3 * borne(e))}`)] : []), t.cercle(0.26, e ? `orange!${Math.round(60 * borne(e))}` : 'white'), t.trait('thick', [-c, -c], [c, c]), t.trait('thick', [-c, c], [c, -c])]; } },
  diode: { a: 0.2, f: t => [t.forme([[-0.2, 0.2], [-0.2, -0.2], [0.16, 0]]), t.trait('very thick', [0.18, 0.22], [0.18, -0.22])] },
  amperemetre: { a: 0.27, f: t => [t.cercle(0.27, 'white'), t.texte([0, 0], '\\mathrm A', 'black', 1)] },
  voltmetre: { a: 0.27, f: t => [t.cercle(0.27, 'white'), t.texte([0, 0], '\\mathrm V', 'black', 1)] },
  moteur: { a: 0.27, f: t => [t.cercle(0.27, 'white'), t.texte([0, 0], '\\mathrm M', 'black', 1)] },
};

export const PHYSIQUE = {
  /* \ressort[spires=9]{(0,0)}{(3,0)} : il s'étire et se tasse, le nombre de spires reste */
  ressort: { o: ['spires', 'largeur', 'bouts'], f(s) {
    const { A, B, l, en } = axe(s), n = Math.round(s.opt('spires', 9)), r = s.opt('largeur', 0.44) / 2, b = Math.min(s.opt('bouts', 0.25), l / 5), L = [A]; if (!(n >= 1 && n <= 40)) throw new ErreurTikz('\\ressort : de 1 à 40 spires');
    for (let i = 0; i <= 14 * n; i++) { const a = (2 * Math.PI * i) / 14; L.push(en(b + ((l - 2 * b) * i) / (14 * n) + 0.28 * r * (1 - Math.cos(a)), r * Math.sin(a))); }
    return `\\draw[thick,line join=round${s.plus}] ${ligne([...L, B])};`;
  } },
  /* \support{(0,0)}{(0,2)} : un mur, un plafond ou un sol ; la matière est à droite quand on va de A vers B */
  support: { o: ['pas', 'epaisseur'], f(s) {
    const { A, B, l, en } = axe(s), d = s.opt('pas', 0.2), h = s.opt('epaisseur', 0.2), R = []; if (!(d > 0) || l / d > 400) throw new ErreurTikz('\\support : pas trop petit');
    for (let x = d / 2; x <= l + 1e-9; x += d) R.push(ligne([en(x, 0), en(Math.max(0, x - h), -h)]));
    return `\\draw[gray] ${R.join(' ')};\n\\draw[very thick${s.plus}] ${ligne([A, B])};`;
  } },
  /* \forces[echelle=.2]{(M)}{(0,-9.8)/$\vec P$,(3,0)/$\vec T$/orange} : des vecteurs partis du même point */
  forces: { o: ['echelle', 'avance'], f(s) {
    const M = s.point(s.arg(0)), k = s.opt('echelle', 1), u = s.O.avance, C = ['blue', 'orange', 'black', 'gray'], R = [];
    morceaux(s.arg(1)).forEach((x, i) => {
      const [v, nom, c] = coupe(x, '/'), [a, b] = paire(s, v).map(z => z * k), l = Math.hypot(a, b), col = c ? nu(c).trim() : C[i % 4]; if (!(l > 0.02)) return; const T = [M[0] + a, M[1] + b], e = 11 * s.u;
      R.push(`\\draw[->,${col},line width=1.8pt${s.plus}${trait(u, i)}] ${ligne([M, T])};`); if (nom && nu(nom).trim()) R.push(`\\node[${col}${monte(u, i)}] at ${P([T[0] + (a / l) * e, T[1] + (b / l) * e])} {${nu(nom).trim()}};`);
    });
    return R.join('\n');
  } },
  /* \lignesdechamp[par=10,potentiels={.5,1}]{1/(-1.5,0),-1/(1.5,0)}{-4:4}{-3:3} : champ électrique de charges ponctuelles */
  lignesdechamp: { o: ['par', 'avance', 'potentiels', 'sans charges'], f(s) {
    const Q = morceaux(s.arg(0)).map(x => { const [q, p] = coupe(x, '/'); if (p === undefined) throw new ErreurTikz('\\lignesdechamp : écrivez charge/(x,y)'); return { q: s.num(q), p: s.point(p) }; }).filter(c => c.q), K = cadre(s, 1), M = Math.max(...Q.map(c => Math.abs(c.q))), par = Math.round(s.opt('par', 10)), u = s.O.avance, R = [`\\begin{scope}${K.clip}`]; if (!Q.length || Q.length > 12) throw new ErreurTikz('\\lignesdechamp : de 1 à 12 charges'); if (!(par >= 2 && par <= 40)) throw new ErreurTikz('\\lignesdechamp : par, de 2 à 40');
    const E = p => { let x = 0, y = 0; for (const c of Q) { const a = p[0] - c.p[0], b = p[1] - c.p[1], d = Math.hypot(a, b) ** 3 || 1e-9; x += (c.q * a) / d; y += (c.q * b) / d; } const l = Math.hypot(x, y); return l > 1e-9 ? [x / l, y / l] : null; };
    for (const v of coupe(s.txt('potentiels'), ',').filter(x => x.trim())) { const c = s.num(v); for (const r of niveau((x, y) => Q.reduce((a, z) => a + z.q / (Math.hypot(x - z.p[0], y - z.p[1]) || 1e-9), -c), [K.x0, K.x1], [K.y0, K.y1], 70, false)) R.push(`\\draw[orange,densely dashed] ${ligne(r.L)}${r.ferme ? ' -- cycle' : ''};`); }
    const h = 0.05, W = 2 * Math.max(K.x1 - K.x0, K.y1 - K.y0), loin = p => !K.dans(p, W);
    for (const c of Q) {
      const n = Math.max(1, Math.round((par * Math.abs(c.q)) / M)), z = Math.sign(c.q);
      for (let i = 0; i < n; i++) {
        const a = (2 * Math.PI * (i + 0.5)) / n; let p = [c.p[0] + 0.12 * Math.cos(a), c.p[1] + 0.12 * Math.sin(a)], fin = null; const L = [c.p, p];
        for (let k = 0; k < 4000 && !fin; k++) { const d = E(p), g = K.dans(p, 1) ? h : 4 * h, m = d && E([p[0] + (z * d[0] * g) / 2, p[1] + (z * d[1] * g) / 2]); if (!m) break; p = [p[0] + z * m[0] * g, p[1] + z * m[1] * g]; L.push(p); if (loin(p)) break; fin = Q.find(o => o !== c && o.q * c.q < 0 && Math.hypot(p[0] - o.p[0], p[1] - o.p[1]) < 0.12) || null; }
        if (z < 0 && fin) continue; /* déjà tracée depuis la charge positive */ if (fin) L.push(fin.p); if (z < 0) L.reverse();
        const V = L.filter(q => K.dans(q, 0.3)), o = `blue${trait(u, 0)}${s.plus}`, j = Math.floor(V.length * (z < 0 ? 0.55 : fin ? 0.5 : 0.45)); if (V.length < 4) continue;
        R.push(`\\draw[${o}] ${ligne(V.filter((_, x) => x % 2 === 0 || x === V.length - 1))};`, `\\draw[->,blue,thick${monte(u, 0)}] ${ligne([V[Math.max(0, j - 1)], V[j]])};`);
      }
    }
    R.push('\\end{scope}'); if (!('sans charges' in s.O)) for (const c of Q) R.push(`\\filldraw[fill=white,draw=${c.q > 0 ? 'blue' : 'orange'},very thick] ${P(c.p)} circle (${N(7.5 * s.u)}); \\node[${c.q > 0 ? 'blue' : 'orange'}] at ${P(c.p)} {$${c.q > 0 ? '+' : '-'}$};`);
    return R.join('\n');
  } },
  /* \ondes[lambda=.6,rayon=\t,vitesse=.5]{(0,0)}{-4:4}{-3:3} : fronts circulaires ; la source peut avancer (effet Doppler) */
  ondes: { o: ['lambda', 'rayon', 'vitesse', 'sans sources'], f(s) {
    const S = morceaux(s.arg(0)).map(x => s.point(x)), K = cadre(s, 1), l = s.opt('lambda', 0.6), v = s.opt('vitesse', 0), D = Math.hypot(K.x1 - K.x0, K.y1 - K.y0), r = s.opt('rayon', D), R = [`\\begin{scope}${K.clip}`]; if (!(l > 0) || D / l > 80) throw new ErreurTikz('\\ondes : longueur d’onde trop petite');
    for (const [i, c] of S.entries()) for (let k = 0; k * l < r - 1e-9 && k < 400; k++) { const q = r - k * l; if (q > D * (v ? 2.2 : 1)) continue; R.push(`\\draw[${i % 2 ? 'orange' : 'blue'},thick,opacity=${N(Math.max(0.25, 0.95 - (0.6 * q) / D))}${s.plus}] ${P([c[0] + v * k * l, c[1]])} circle (${N(q)});`); }
    R.push('\\end{scope}'); if (!('sans sources' in s.O)) for (const [i, c] of S.entries()) { const p = [c[0] + v * r, c[1]]; if (K.dans(p)) R.push(`\\fill[${i % 2 ? 'orange' : 'blue'}] ${P(p)} circle (${N(3 * s.u)});`); }
    return R.join('\n');
  } },
  /* \refraction[n1=1,n2=1.33,avance=\u]{50} : Snell-Descartes, avec le rayon réfléchi et la réflexion totale */
  refraction: { o: ['n1', 'n2', 'avance', 'largeur', 'hauteur', 'sans angles', 'milieux'], f(s) {
    const i = s.num(s.arg(0)), a = s.opt('n1', 1), b = s.opt('n2', 1.33), W = s.opt('largeur', 6) / 2, H = s.opt('hauteur', 4) / 2, u = s.O.avance, z = (a * Math.sin(i * RAD)) / b, R = [], m = coupe(s.txt('milieux'), ',').map(x => nu(x).trim()), bout = t => { const c = Math.abs(Math.cos(t * RAD)), k = Math.abs(Math.sin(t * RAD)); return Math.min(H / Math.max(c, 1e-6), W / Math.max(k, 1e-6)); };
    if (!(a > 0 && b > 0)) throw new ErreurTikz('\\refraction : indices positifs'); if (!(i >= 0 && i < 90)) throw new ErreurTikz('\\refraction : angle de 0 à 90°');
    const total = z >= 1, r = total ? 90 : Math.asin(z) / RAD, ci = Math.cos(i * RAD), cr = Math.cos(r * RAD), Rs = ((a * ci - b * cr) / (a * ci + b * cr)) ** 2, Rp = ((a * cr - b * ci) / (a * cr + b * ci)) ** 2, fort = total ? 1 : (Rs + Rp) / 2, q = 0.62 * Math.min(W, H), l = bout(i);
    R.push(`\\fill[blue!8] (${N(-W)},0) rectangle (${N(W)},${N(-H)});`, `\\draw[thick] (${N(-W)},0) -- (${N(W)},0);`, `\\draw[gray,dashed] (0,${N(-H)}) -- (0,${N(H)});`);
    if (m[0]) R.push(`\\node[gray,anchor=north east] at (${N(W - 0.05)},${N(H - 0.05)}) {${m[0]}};`); if (m[1]) R.push(`\\node[gray,anchor=south east] at (${N(W - 0.05)},${N(0.05 - H)}) {${m[1]}};`);
    const voit = (o, k) => (u ? `,opacity={${N(o)}*${etape(u, k)}}` : o < 1 ? `,opacity=${N(o)}` : ''), rayon = (A, B, k, o) => R.push(`\\draw[orange,very thick${o < 1 ? `,opacity=${N(o)}` : ''}${trait(u, k)}${s.plus}] ${ligne([A, B])};`, `\\draw[->,orange,very thick${voit(o, k)}] ${ligne([A, [A[0] + 0.56 * (B[0] - A[0]), A[1] + 0.56 * (B[1] - A[1])]])};`), d = (t, k) => [k * Math.sin(t * RAD), k * Math.cos(t * RAD)];
    rayon([-d(i, l)[0], d(i, l)[1]], [0, 0], 0, 1); rayon([0, 0], d(i, l), 1, Math.max(0.22, fort));
    const L = bout(r); if (!total) rayon([0, 0], [d(r, L)[0], -d(r, L)[1]], 1, 1);
    if (!('sans angles' in s.O) && i > 4) { const e = q * 0.75, w = [90 + i / 2, 270 + r / 2], g = q * 0.75 + 11 * s.u; R.push(`\\draw[blue,thick${monte(u, 0)}] (90:${N(e)}) arc (90:${N(90 + i)}:${N(e)});`, `\\node[blue${monte(u, 0)}] at (${N(w[0])}:${N(g)}) {$i$};`); if (!total) R.push(`\\draw[blue,thick${monte(u, 1)}] (270:${N(e)}) arc (270:${N(270 + r)}:${N(e)});`, `\\node[blue${monte(u, 1)}] at (${N(w[1])}:${N(g)}) {$r$};`); }
    s.it.ecrisVar(s.env, 'anglerefracte', total ? 90 : r); s.it.ecrisVar(s.env, 'partreflechie', fort); return R.join('\n');
  } },
  /* \lentille[avance=\u]{2}{-3.5}{1.1} : distance focale (négative : divergente), place de l'objet, taille ; les trois rayons et l'image */
  lentille: { o: ['avance', 'largeur', 'hauteur', 'noms'], f(s) {
    const f = s.num(s.arg(0)), o = s.num(s.arg(1)), h = s.num(s.arg(2)), u = s.O.avance, H = s.opt('hauteur', 2), noms = s.O.noms ? coupe(s.txt('noms'), ',').map(x => nu(x).trim()) : ['$A$', '$B$', "$A'$", "$B'$"], R = []; if (!f || !(o < 0) || !h) throw new ErreurTikz('\\lentille : objet à gauche (nombre négatif), distance focale et taille non nulles');
    const k = 1 / f + 1 / o, infini = Math.abs(k) < 1e-3, p = infini ? null : 1 / k, g = infini ? 0 : p / o, W = s.opt('largeur', Math.max(3, Math.abs(f) + 1, infini ? 0 : p > 0 ? p + 1 : 3)), G = Math.max(-o + 0.8, Math.abs(f) + 0.4, p < 0 && !infini ? -p + 0.5 : 0), e = N(4.5 * s.u), t = f > 0 ? -1 : 1;
    R.push(`\\draw[gray,->] (${N(-G)},0) -- (${N(W)},0);`, `\\draw[very thick${s.plus}] (0,${N(-H)}) -- (0,${N(H)});`, ...[1, -1].map(z => `\\draw[very thick${s.plus}] (${N(-6 * s.u)},${N(z * (H + t * 6 * s.u))}) -- (0,${N(z * H)}) -- (${N(6 * s.u)},${N(z * (H + t * 6 * s.u))});`));
    for (const [x, n] of [[-f, 'F'], [f, "F'"]]) R.push(`\\draw[gray,thick] (${N(x)},${e}) -- (${N(x)},-${e}); \\node[gray,below=3pt] at (${N(x)},0) {$${n}$};`); R.push(`\\node[gray,below left=1pt] at (0,0) {$O$};`);
    const rayons = [['blue', h, (0 - h) / -f], ['orange', 0, h / o], ['gray', infini || Math.abs(o + f) < 1e-6 ? null : (h * f) / (o + f), 0]]; /* [couleur, hauteur sur la lentille, pente à la sortie] */
    rayons.forEach(([c, y, m], i) => { if (y === null || Math.abs(y) > H) return; m = i === 0 ? -h / f : m; R.push(`\\draw[${c},thick${trait(u, i)}] (${N(o)},${N(h)}) -- (0,${N(y)}) -- (${N(W)},${N(y + m * W)});`); if (p < 0 && !infini) R.push(`\\draw[${c},dashed${monte(u, i)}] (0,${N(y)}) -- (${N(p)},${N(y + m * p)});`); });
    R.push(`\\draw[->,very thick] (${N(o)},0) -- (${N(o)},${N(h)}); \\node[below=3pt] at (${N(o)},0) {${noms[0] || ''}}; \\node[${h > 0 ? 'above' : 'below'}=2pt] at (${N(o)},${N(h)}) {${noms[1] || ''}};`);
    if (!infini && p < W + 0.01) R.push(`\\draw[->,blue,line width=2pt${p < 0 ? ',densely dashed' : ''}${monte(u, 3)}] (${N(p)},0) -- (${N(p)},${N(g * h)}); \\node[blue,${g * h > 0 ? 'below' : 'above'}=3pt${monte(u, 3)}] at (${N(p)},0) {${noms[2] || ''}}; \\node[blue,${g * h > 0 ? 'above' : 'below'}=2pt${monte(u, 3)}] at (${N(p)},${N(g * h)}) {${noms[3] || ''}};`);
    return R.join('\n');
  } },
  /* \circuit[courant=\q]{pile/$E$;interrupteur/$K$/1,resistance/$R$;condensateur/$C$/.6;} : côtés gauche ; haut ; droite ; bas */
  circuit: { o: ['largeur', 'hauteur', 'courant', 'ecart'], f(s) {
    const W = s.opt('largeur', 5), H = s.opt('hauteur', 2.8), q = s.O.courant, C = coupe(s.arg(0), ';'), D = [[0, 0, 90, H], [0, H, 0, W], [W, H, -90, H], [W, 0, 180, W]], fil = [], R = []; if (C.length > 4) throw new ErreurTikz('\\circuit : quatre côtés, séparés par « ; »');
    D.forEach(([x, y, a, l], c) => {
      const L = coupe(C[c] || '', ',').filter(z => z.trim()), co = Math.cos(a * RAD), si = Math.sin(a * RAD); let fin = 0;
      const en = z => ([X, Y]) => { const d = z + X; return [x + d * co - Y * si, y + d * si + Y * co]; };
      L.forEach((t, i) => {
        const [n, nom, e] = coupe(t, '/').map(z => nu(z).trim()), K = Object.hasOwn(COMPOSANTS, n) && COMPOSANTS[n]; if (!K) throw new ErreurTikz(`\\circuit : composant inconnu « ${n} » (${Object.keys(COMPOSANTS).join(', ')})`);
        const z = (l * (i + 0.5)) / L.length, G = en(z), sty = s.plus, o = { trait: (k, ...p) => `\\draw[${k}${sty}] ${ligne(p.map(G))};`, courbe: p => `\\draw[thick${sty}] ${ligne(p.map(G))};`, forme: p => `\\filldraw[fill=white,draw=black,thick${sty}] ${ligne(p.map(G))} -- cycle;`, boite: (A, B) => `\\filldraw[fill=white,draw=black,thick${sty}] ${ligne([[-A, -B], [A, -B], [A, B], [-A, B]].map(G))} -- cycle;`, cercle: (r, f) => `\\filldraw[fill=${f},draw=black,thick${sty}] ${P(G([0, 0]))} circle (${N(r)});`, rond: (r, f) => `\\fill[${f}] ${P(G([0, 0]))} circle (${N(r)});`, point: p => `\\fill ${P(G(p))} circle (${N(1.8 * s.u)});`, texte: (p, t2, col, op) => `\\node[${col}${op === 1 ? '' : `,opacity=${N(borne(op))}`}] at ${P(G(p))} {\\small $${t2}$};` };
        if (z - K.a > fin) fil.push([en(0)([fin, 0]), en(0)([z - K.a, 0])]); fin = z + K.a; R.push(...K.f(o, e === undefined || e === '' ? null : s.num(e)));
        if (nom) { const d = { pile: 0.36, condensateur: 0.38, lampe: 0.46, bobine: 0.24, resistance: 0.2, interrupteur: 0.42 }[n] || 0.3; R.push(`\\node at ${P(G([0, d + (a % 180 ? 12 : 9) * s.u]))} {${nom}};`); }
      });
      if (l > fin) fil.push([en(0)([fin, 0]), en(0)([l, 0])]);
    });
    const T = [`\\draw[thick${s.plus}] ${fil.map(ligne).join(' ')};`];
    if (q !== undefined) { const d = s.opt('ecart', 0.42), v = s.opt('courant', 0), tour = 2 * (W + H), n = Math.max(1, Math.round(tour / d)), pas = tour / n; for (let i = 0; i < n; i++) { let z = (((i * pas + v) % tour) + tour) % tour, c = 0; while (z > D[c][3] && c < 3) z -= D[c++][3]; const [x, y, a] = D[c], p = [x + z * Math.cos(a * RAD), y + z * Math.sin(a * RAD)]; if (fil.some(([A, B]) => Math.abs(Math.hypot(p[0] - A[0], p[1] - A[1]) + Math.hypot(p[0] - B[0], p[1] - B[1]) - Math.hypot(B[0] - A[0], B[1] - A[1])) < 1e-6)) T.push(`\\fill[blue] ${P(p)} circle (${N(2.3 * s.u)});`); } }
    return [...T, ...R].join('\n');
  } },
  /* \gaz[n=40,vitesse=1,marque]{4}{3}{\t} : des molécules en ligne droite entre deux chocs sur les parois */
  gaz: { o: ['n', 'vitesse', 'rayon', 'graine', 'marque'], f(s) {
    const W = s.num(s.arg(0)), H = s.num(s.arg(1)), t = s.num(s.arg(2)), n = Math.round(s.opt('n', 40)), v = s.opt('vitesse', 1), r = s.opt('rayon', 0.07), g = s.opt('graine', 1), R = []; if (!(W > 2 * r && H > 2 * r)) throw new ErreurTikz('\\gaz : boîte trop petite'); if (!(n >= 1 && n <= 300)) throw new ErreurTikz('\\gaz : de 1 à 300 molécules');
    const va = (x, L) => { const l = L - 2 * r, z = ((x % 2) + 2) % 2; return r + l * (z > 1 ? 2 - z : z); };
    for (let i = 1; i <= n; i++) { const m = Math.sqrt(-2 * Math.log(1 - 0.98 * hasard(i, g + 2))) * v, a = 2 * Math.PI * hasard(i, g + 3); R.push(`\\fill[${'marque' in s.O && i === 1 ? 'orange' : 'blue!70'}${s.plus}] (${N(va(hasard(i, g) + (m * Math.cos(a) * t) / W, W))},${N(va(hasard(i, g + 1) + (m * Math.sin(a) * t) / W, H))}) circle (${N(r)});`); }
    return `\\draw[very thick] (0,0) rectangle (${N(W)},${N(H)});\n${R.join('\n')}`;
  } },
  /* \noyaux[lambda=.3,colonnes=10]{60}{\t} : chaque noyau se désintègre à son heure ; \restants donne le nombre restant */
  noyaux: { o: ['lambda', 'colonnes', 'pas', 'rayon', 'graine'], f(s) {
    const n = Math.round(s.num(s.arg(0))), t = s.num(s.arg(1)), l = s.opt('lambda', 0.3), c = Math.round(s.opt('colonnes', Math.ceil(Math.sqrt(1.6 * n)))), d = s.opt('pas', 0.42), r = s.opt('rayon', 0.15), g = s.opt('graine', 1), R = []; if (!(n >= 1 && n <= 400 && c >= 1)) throw new ErreurTikz('\\noyaux : de 1 à 400 noyaux'); let reste = 0;
    const rang = Array.from({ length: n }, (_, i) => i).sort((a, b) => hasard(a + 1, g) - hasard(b + 1, g)), vie = []; rang.forEach((k, i) => { vie[k] = -Math.log(1 - (i + 0.5) / n) / l; });
    for (let i = 0; i < n; i++) { const x = N((i % c) * d), y = N(-Math.floor(i / c) * d), a = borne((vie[i] - t) / 0.12 + 1); if (vie[i] > t) reste++; R.push(`\\draw[gray!60] (${x},${y}) circle (${N(r)});`); if (a > 0) R.push(`\\fill[blue${a < 1 ? `,opacity=${N(a)}` : ''}${s.plus}] (${x},${y}) circle (${N(r)});`); }
    s.it.ecrisVar(s.env, 'restants', reste); return R.join('\n');
  } },
};
