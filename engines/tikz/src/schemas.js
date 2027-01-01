/* Schémas tout prêts : chaque commande s'écrit en TikZ ordinaire, que le moteur dessine et que
   l'export LaTeX reprend tel quel. */
import { compile, ErreurTikz } from './expression.js';
import { EXPERIENCES } from './experiences.js';
import { ALGEBRE } from './algebre.js';
import { ETUDES } from './etudes.js';
import { SCENES } from './scenes.js';
import { PEDAGOGIE } from './pedagogie.js';
import { MOUVEMENT } from './mouvement.js';
import { PHYSIQUE } from './physique.js';
import { SURFACES } from './surfaces.js';
import { GROUPES } from './groupes.js';
import { FRACTALES } from './fractales.js';
import { N, etape } from './outils-schemas.js';
import { divise, largeurNombres, longueurNombre, nombreAxe, pasAxe, rond } from './graduations.js';
import { analyse, options, coupe, nu, groupe, coordonnee } from './lecture.js';
import { inv, ap } from './geometrie.js';

const par = s => { s = s.trim(); return s[0] === '(' ? s : `(${s})`; };

/** Trie les options : celles du schéma d'un côté, le style TikZ de l'autre. */
class Schema {
  constructor(it, c, e, env, propres) {
    this.it = it; this.e = e; this.env = env; this.a = c.a; this.n = c.n; this.O = {}; const reste = [];
    for (const [k, x] of options(it.subst(c.o, env))) if (propres.includes(k)) this.O[k] = x; else reste.push(x === true ? k : `${k}={${x}}`);
    this.style = reste.join(','); this.plus = this.style ? ',' + this.style : ''; this.u = it.px / it.k; /* 1 pt de texte, en cm */
  }
  arg(i) { if (this.a[i] === undefined) throw new ErreurTikz(`\\${this.n} : il manque un argument`); return this.a[i]; }
  num(x) { return compile(nu(x))(this.env); }
  opt(k, d) { const x = this.O[k]; return x === undefined || x === true ? d : this.num(x); }
  txt(k, d = '') { const x = this.O[k]; return x === undefined ? d : x === true ? d : x; }
  bornes(s, pas) { const q = coupe(s, ':').map(z => this.num(z)); if (q.length < 2 || q.some(z => !isFinite(z))) throw new ErreurTikz(`\\${this.n} : écrivez {début:fin:pas}`); const p = q[2] || pas; if (!(p > 0) || (q[1] - q[0]) / p > 400) throw new ErreurTikz(`\\${this.n} : pas incorrect`); return [q[0], q[1], p]; }
  /** Un point, écrit (1,2), (A) ou A, dans l'unité du repère en cours. */
  point(t) {
    t = nu(t).trim(); const e = this.e, p = ap(inv(e.m), this.it.coord(coordonnee(t[0] === '(' ? t.slice(1, -1) : t), e, this.env).p), d = e.x[0] * e.y[1] - e.x[1] * e.y[0] || 1;
    return [(p[0] * e.y[1] - p[1] * e.y[0]) / d, (p[1] * e.x[0] - p[0] * e.x[1]) / d];
  }
  largeur(t) { return this.it.mesure(this.it.texte(t, this.env), { taille: this.it.police }).w / this.it.k; }
  suite([a, b, p]) { const L = []; for (let i = 0; a + i * p <= b + p * 1e-6; i++) L.push(N(a + i * p)); return L; }
}

const S = {
  ...ALGEBRE,
  ...EXPERIENCES,
  ...ETUDES,
  ...SCENES,
  ...PEDAGOGIE,
  ...MOUVEMENT,
  ...PHYSIQUE,
  ...SURFACES,
  ...GROUPES,
  ...FRACTALES,
  droitegraduee: { o: ['nom', 'sans valeurs', 'marge'], f(s) {
    const B = s.bornes(s.arg(0), 1), m = s.opt('marge', 0.5), h = N(2.6 * s.u), L = s.suite(B);
    return `\\draw[->${s.plus}] (${N(B[0] - m)},0) -- (${N(B[1] + m)},0)${s.txt('nom') ? ` node[right] {${s.txt('nom')}}` : ''};
\\foreach \\mtx in {${L.join(',')}} \\draw (\\mtx,${h}) -- (\\mtx,-${h})${'sans valeurs' in s.O ? '' : ' node[below=1pt] {$\\pgfmathprintnumber{\\mtx}$}'};`;
  } },
  /* Repère gradué : quadrillage léger, axes, unités. `complexe` nomme les axes Re et Im.
     Sans `pas` (ni {début:fin:pas}), chaque axe choisit le sien : 1 tant que les nombres ont la place, sinon 2, 5, 10, 20…
     `fine` : la grille des figures racontées, avec une ligne pâle à mi-chemin des unités (`fine=5` en met quatre).
     `valeurs x={1,2}` : seuls ces nombres s'écrivent ; les graduations restent toutes.
     `classique` : le repère d'un manuel. Axes noirs, filets très fins, x et y au bout des flèches, hors du dessin.
     `O=above left` : la place du « O », quand une courbe passe par son coin habituel. */
  repere: { o: ['complexe', 'x', 'y', 'pas', 'pas x', 'pas y', 'sans grille', 'sans valeurs', 'valeurs au bord', 'valeurs x', 'valeurs y', 'fine', 'classique', 'O'], f(s) {
    const [a, b, qx] = s.bornes(s.arg(0), Infinity), [c, d, qy] = s.bornes(s.arg(1), Infinity), C = 'complexe' in s.O, V = !('sans valeurs' in s.O);
    // 1 pt de texte, compté dans l'unité de chaque axe : les deux peuvent avoir leur propre échelle.
    const { x: vx, y: vy, m } = s.e, long = ([p, q]) => Math.hypot(m[0] * p + m[2] * q, m[1] * p + m[3] * q) || 1, zx = s.u / long(vx), zy = s.u / long(vy);
    const voulu = (k, q) => (isFinite(q) ? q : 'pas ' + k in s.O ? s.opt('pas ' + k, 1) : 'pas' in s.O ? s.opt('pas', 1) : null), libre = [voulu('x', qx), voulu('y', qy)];
    if (libre.some(p => p !== null && !(p > 0)) || (b - a) / (libre[0] ?? 1e9) + (d - c) / (libre[1] ?? 1e9) > 200) throw new ErreurTikz('\\repere : pas incorrect');
    const px = libre[0] ?? pasAxe(a, b, s.it.explore, (p, l) => (V ? 4.6 * largeurNombres(a, b, p) + (l ? 16 : 7) : 9) * zx), py = libre[1] ?? pasAxe(c, d, s.it.explore, (p, l) => (V ? (l ? 21 : 12.5) : 9) * zy);
    const L = (u, v, q, p) => { const R = []; for (let i = Math.ceil(u / p - 1e-9); i * p <= v - q + p * 1e-9; i++) if (i) R.push(rond(i * p)); return R; };
    const X = L(a, b, 14 * zx, px), Y = L(c, d, 14 * zy, py), nx = s.txt('x', C ? '$\\mathrm{Re}$' : '$x$'), ny = s.txt('y', C ? '$\\mathrm{Im}$' : '$y$'), un = k => `\\scriptsize $${nombreAxe(k)}$`, R = [], P = (x, y) => `(${rond(x)},${rond(y)})`;
    const K = 'classique' in s.O, axe = K ? 'black!88,line width=.6pt' : 'darkgray!88,semithick', encre = K ? 'black!78' : 'gray', fb = K ? b - 9 * zx : b, fd = K ? d - 9 * zy : d; // la grille s'arrête avant la pointe des flèches
    const F = 'fine' in s.O, sous = F ? Math.round(s.opt('fine', 2)) || 2 : 1, G = [], choisis = (cle, T) => (cle in s.O ? T.filter(t => coupe(s.txt(cle), ',').some(z => z.trim() && Math.abs(s.num(z) - t) < 1e-9)) : T), bord = V && 'valeurs au bord' in s.O,
      // Le premier nombre négatif s'efface s'il tombe sur le « O » : déplacé, il ne dirait plus la bonne valeur.
      loinDeO = (p, z) => t => bord || +t > 0 || Math.abs(+t + p) > p * 1e-6 || p > 17 * z, VX = V ? choisis('valeurs x', X).filter(loinDeO(px, zx)) : []; let VY = V ? choisis('valeurs y', Y).filter(loinDeO(py, zy)) : [];
    // Quand un axe sort de la vue, ses nombres restent au bord : on sait toujours où l'on est.
    const dedans = (z, u, v) => z >= u - 1e-12 && z <= v + 1e-12, E = s.it.explore, axeX = dedans(0, c, d), axeY = dedans(0, a, b);
    const oy = bord ? c : E || !axeX ? Math.min(d, Math.max(c + 17 * zy, 0)) : 0, ox = bord ? a : E || !axeY ? Math.min(b, Math.max(a + (9 + 4.8 * Math.max(0, ...VY.map(longueurNombre))) * zx, 0)) : 0;
    if (!bord && (oy || ox)) VY = VY.filter(y => y > oy + 5 * zy || y < oy - 18 * zy); // au coin, une seule des deux rangées
    // Le filet s'interrompt derrière le nombre, au plus près, et reprend de l'autre côté jusqu'à l'axe.
    const haut = [3.6 * zy, 14 * zy], large = t => [3.4 * zx, (7.4 + 4.8 * longueurNombre(t)) * zx];
    const filet = (u, v, t, z, T, o) => (!t || bord || u >= o || v < o ? [T(u, v)] : [...(u < o - t[1] - 3 * z ? [T(u, o - t[1])] : []), ...(v > o - t[0] ? [T(o - t[0], v)] : [])]);
    if (F && !(sous >= 1 && sous <= 10)) throw new ErreurTikz('\\repere : « fine » va de 1 à 10');
    // Les lignes pâles vont d'un bord à l'autre ; celles des unités passent dessus.
    if (F) for (const [u, v, p, T] of [[a, b, px, t => `${P(t, c)} -- ${P(t, fd)}`], [c, d, py, t => `${P(a, t)} -- ${P(fb, t)}`]]) for (let i = Math.ceil(u / p * sous - 1e-9); i * p / sous <= v + p * 1e-9; i++) if (i % sous) G.push(T(i * p / sous));
    if (G.length && !('sans grille' in s.O)) R.push(`\\draw[lightgray!90,very thin] ${G.join(' ')};`);
    if (!('sans grille' in s.O)) R.push(`\\draw[${K ? 'black!13,line width=.35pt' : `${F ? 'lightgray!86!gray' : 'lightgray!84'},thin`}] ${[...X.flatMap(x => filet(c, fd, VX.includes(x) && haut, zy, (u, v) => `${P(x, u)} -- ${P(x, v)}`, oy)), ...Y.flatMap(y => filet(a, fb, VY.includes(y) && large(y), zx, (u, v) => `${P(u, y)} -- ${P(v, y)}`, ox))].join(' ')};`);
    // Une graduation posée sur le bout de l'axe ferait un « T » : l'axe la dépasse un peu.
    const debut = (u, T, z) => (T.some(t => Math.abs(t - u) < 4 * z) ? u - 6 * z : u);
    if (axeX) R.push(`\\draw[->,${axe}${s.plus}] ${P(debut(a, X, zx), 0)} -- ${P(b, 0)};`);
    if (axeY) R.push(`\\draw[->,${axe}${s.plus}] ${P(0, debut(c, Y, zy))} -- ${P(0, d)};`);
    // Entre deux nombres éloignés, de petits traits redonnent l'unité.
    const fins = (u, v, p, z) => { const n = !F && libre[0] === null && p !== 1 ? divise(p) : 0, T = []; if (n && p / n > 4 * z) for (let i = Math.ceil((u + 2 * z) / p * n); i * p / n <= v - 14 * z; i++) if (i % n) T.push(i * p / n); return T; };
    const petits = [...(axeX ? fins(a, b, px, zx) : []).map(x => `${P(x, zy)} -- ${P(x, -zy)}`), ...(axeY ? fins(c, d, py, zy) : []).map(y => `${P(zx, y)} -- ${P(-zx, y)}`)];
    if (petits.length) R.push(`\\draw[gray!70,very thin] ${petits.join(' ')};`);
    const TX = axeX ? X : [], TY = axeY ? Y : [];
    if (TX.length + TY.length) R.push(`\\draw[${K ? 'black!88,line width=.5pt' : 'gray'}] ${[...TX.map(x => `${P(x, 1.6 * zy)} -- ${P(x, -1.6 * zy)}`), ...TY.map(y => `${P(1.6 * zx, y)} -- ${P(-1.6 * zx, y)}`)].join(' ')};`);
    // Les lignes du programme généré se décalent quand un zoom révèle
    // une graduation. Identifier chaque nombre par sa valeur et son axe.
    // Dans un graphique animé, les courbes peuvent balayer les deux axes.
    // Ranger les nombres au bout des lignes de grille hors du tracé.
    const bas = rond(oy), gauche = rond(ox), origine = bord || (axeX && axeY && !oy && !ox);
    s.reperes = [...VX.map(x => 'x:'+x), ...VY.map(y => 'y:'+y)];
    s.reperes.push(...(origine ? ['O'] : []), ...(axeX ? ['x'] : []), ...(axeY ? ['y'] : []));
    R.push(...VX.map(x => `\\node[${encre},below=2pt] at (${x},${bas}) {${un(x)}};`), ...VY.map(y => `\\node[${encre},left=2pt] at (${gauche},${y}) {${un(y)}};`));
    if (origine) R.push(bord ? `\\node[gray,below=2pt] at (0,${bas}) {\\scriptsize $0$};`
      : `\\node[${K ? 'black!88' : 'darkgray'},${s.txt('O', 'below left')}=1pt] at (0,0) {\\small $O$};`);
    if (K) { if (axeX && nx) R.push(`\\node[black!88,right=1pt] at ${P(b, 0)} {\\small ${nx}};`); if (axeY && ny) R.push(`\\node[black!88,above=1pt] at ${P(0, d)} {\\small ${ny}};`); return R.join('\n'); }
    if (axeX) R.push(`\\node[darkgray,above left=2pt,yshift=${F ? -1.5 : -4}pt] at ${P(b, 0)} {\\small ${nx}};`);
    if (axeY) R.push(`\\node[darkgray,below right=2pt] at ${P(0, d)} {\\small ${ny}};`);
    return R.join('\n');
  } },
  intervalle: { o: ['limites', 'hauteur'], f(s) {
    const t = s.it.subst(s.arg(0), s.env).trim(), m = /^([[\]])([\s\S]+);([\s\S]+)([[\]])$/.exec(t); if (!m) throw new ErreurTikz('\\intervalle attend {[a;b[}');
    const [g, d] = s.O.limites ? s.bornes(s.O.limites, 1) : [-5, 5], inf = x => /\\infty/.test(x), a = inf(m[2]) ? g : s.num(m[2]), b = inf(m[3]) ? d : s.num(m[3]), h = N(s.opt('hauteur', 5 * s.u)), k = 2.6 * s.u, C = (x, q, z) => `\\draw[thick${s.plus}] (${N(x + z * k)},${h}) -- (${N(x)},${h}) -- (${N(x)},-${h}) -- (${N(x + z * k)},-${h});\n`;
    if (!(b >= a)) throw new ErreurTikz('\\intervalle : la borne de gauche est la plus petite.');
    return `\\draw[very thick${s.plus}] (${N(a)},0) -- (${N(b)},0);\n${inf(m[2]) ? '' : C(a, m[1], m[1] === '[' ? 1 : -1)}${inf(m[3]) ? '' : C(b, m[4], m[4] === ']' ? -1 : 1)}`;
  } },
  accolade: { o: ['ecart'], f(s) {
    const [A, B] = [par(s.arg(0)), par(s.arg(1))], e = s.opt('ecart', 3 * s.u);
    return `\\draw[decorate,decoration={brace,amplitude=5pt,raise=${N(e)}cm}${s.plus}] ${A} -- ${B};
\\coordinate (mt-milieu) at ($${A}!.5!${B}$);
\\node at ($(mt-milieu)!${N(e + 15 * s.u)}cm!90:${B}$) {${s.a[2] || ''}};`;
  } },
  cote: { o: ['decalage'], f(s) {
    const [A, B] = [par(s.arg(0)), par(s.arg(1))], d = s.opt('decalage', -0.5), D = z => `{${N(z)}cm}`;
    return `\\coordinate (mt-a) at ($${A}!${D(d)}!90:${B}$); \\coordinate (mt-b) at ($${B}!${D(-d)}!90:${A}$);
\\draw[gray,very thin] ${A} -- ($${A}!${D(d * 1.2)}!90:${B}$) ${B} -- ($${B}!${D(-d * 1.2)}!90:${A}$);
\\draw[<->${s.plus}] (mt-a) -- (mt-b) node[midway,fill=white,inner sep=2pt] {${s.a[2] || ''}};`;
  } },
  cercletrigo: { o: ['rayon', 'valeurs', 'nom'], f(s) {
    const r = s.opt('rayon', 2), a = s.num(s.arg(0)), R = N(r), b = N(r * 1.3), c = Math.cos(a * Math.PI / 180), i = Math.sin(a * Math.PI / 180), n = s.txt('nom', '$M$'), T = [[0, '0'], [30, '\\frac{\\pi}{6}'], [45, '\\frac{\\pi}{4}'], [60, '\\frac{\\pi}{3}'], [90, '\\frac{\\pi}{2}'], [120, '\\frac{2\\pi}{3}'], [135, '\\frac{3\\pi}{4}'], [150, '\\frac{5\\pi}{6}'], [180, '\\pi'], [210, '\\frac{7\\pi}{6}'], [225, '\\frac{5\\pi}{4}'], [240, '\\frac{4\\pi}{3}'], [270, '\\frac{3\\pi}{2}'], [300, '\\frac{5\\pi}{3}'], [315, '\\frac{7\\pi}{4}'], [330, '\\frac{11\\pi}{6}']];
    const q = Math.abs(a) < 1e-6 ? '' : `\\draw[blue,thick] (${N(r * 0.28)},0) arc (0:${N(a)}:${N(r * 0.28)});\n`;
    return `\\draw[->,gray] (-${b},0) -- (${b},0); \\draw[->,gray] (0,-${b}) -- (0,${b});
\\draw[thick${s.plus}] (0,0) circle (${R});
${'valeurs' in s.O ? T.map(([t, x]) => { const z = t % 90 ? 0 : 8 * s.u; return `\\fill (${t}:${R}) circle (1pt); \\node[shift={(${t + 90}:${N(z)})}] at (${t}:${N(r + 12 * s.u)}) {\\small $${x}$};`; }).join('\n') : ''}
\\draw[dashed,gray] (${N(r * c)},0) -- (${N(a)}:${R}) -- (0,${N(r * i)});
\\draw[blue,very thick] (0,0) -- (${N(r * c)},0) node[midway,${i >= 0 ? 'below' : 'above'}] {$\\cos\\theta$};
\\draw[blue,very thick,densely dashed] (0,0) -- (0,${N(r * i)}) node[midway,${c >= 0 ? 'left' : 'right'}] {$\\sin\\theta$};
${q}\\draw (0,0) -- (${N(a)}:${R}); \\fill[blue] (${N(a)}:${R}) circle (2pt) node[shift={(${N('valeurs' in s.O ? a + 140 : a)}:${N(('valeurs' in s.O ? 14 : 10) * s.u)})}] {${n}};
\\coordinate (M) at (${N(a)}:${R});`;
  } },
  chaine: { o: ['vertical', 'ecart', 'avance', 'boite'], f(s) {
    const L = coupe(s.arg(0), ',').map(x => coupe(x, '/').map(z => nu(z))), v = 'vertical' in s.O, e = s.O.ecart ? s.opt('ecart', 1) : 0, u = s.O.avance, R = []; let x = 0;
    if (L.length > 30) throw new ErreurTikz('\\chaine : 30 étapes au plus.');
    const w = L.map(z => s.largeur(z[0]) + 14 * s.u), anim = (k, i) => (u ? `,${k}={${etape(u, i)}}` : '');
    L.forEach(([t], i) => {
      if (i) x += v ? e || 1.4 : w[i - 1] / 2 + (e || Math.max(1, Math.max(s.largeur(L[i - 1][1] || ''), s.largeur(L[i - 1][2] || '')) + 12 * s.u)) + w[i] / 2;
      R.push(`\\node[draw,rounded corners=4pt,inner xsep=7pt,inner ysep=5pt${s.plus}${s.O.boite ? ',' + s.txt('boite') : ''}${i ? anim('ecris', 2 * i - 1) : ''}] (mt-e${i + 1}) at (${v ? `0,${N(-x)}` : `${N(x)},0`}) {${t}};`);
    });
    L.forEach(([, f, g], i) => {
      if (i === L.length - 1) return; const a = `mt-e${i + 1}`, b = `mt-e${i + 2}`, t = anim('trace', 2 * i), [p, q] = v ? ['right', 'left'] : ['above', 'below'];
      R.push(g ? `\\draw[->,blue${t}] (${a}) to[bend ${v ? 'right=-30' : 'left=30'}] node[${p}] {${f}} (${b});\n\\draw[->,gray${t}] (${b}) to[bend left=30] node[${q}] {${g}} (${a});` : `\\draw[->,blue${t}] (${a}) -- (${b})${f ? ` node[midway,${p}${anim('ecris', 2 * i)}] {${f}}` : ''};`);
    });
    return R.join('\n');
  } },
  arbre: { o: ['largeur', 'hauteur', 'avance', 'nom', 'racine'], f(s) {
    const dx = s.opt('largeur', 2.6), dy = s.opt('hauteur', 0.85), u = s.O.avance, nom = s.txt('nom', 'N'), R = [], T = []; let y = 0, total = 0;
    const lis = (t, p, k) => coupe(t, ',').filter(x => x.trim()).map((x, i) => {
      x = x.trim(); let fils = []; if (++total > 200) throw new ErreurTikz('\\arbre : 200 branches au plus.');
      if (x.at(-1) === '}') for (let j = 0; j < x.length; j++) { if (x[j] === '\\') { j++; continue; } if (x[j] !== '{') continue; const f = groupe(x, j); if (f === x.length - 1 && /\s/.test(x[j - 1] || ' ')) { fils = lis(x.slice(j + 1, f), `${p}-${i + 1}`, k + 1); x = x.slice(0, j).trim(); break; } j = f; }
      const q = coupe(x, ':'), z = { t: nu(q[0]), p: q[1] ? nu(q.slice(1).join(':')) : '', id: `${p}-${i + 1}`, k, y: fils.length ? (fils[0].y + fils.at(-1).y) / 2 : -(y++) * dy, fils }; T.push(z); return z;
    });
    const L = lis(s.arg(0), nom, 1), c = L.length ? (L[0].y + L.at(-1).y) / 2 : 0, anim = (k, i) => (u ? `,${k}={${etape(u, i)}}` : '');
    R.push(`\\node[inner sep=2pt] (${nom}) at (0,0) {${s.txt('racine')}};`);
    T.sort((a, b) => a.k - b.k).forEach(z => R.push(`\\node[inner sep=4pt${anim('ecris', z.k - 1)}] (${z.id}) at (${N(z.k * dx)},${N(z.y - c)}) {${z.t}};`));
    T.forEach(z => { const p = z.id.replace(/-\d+$/, ''); R.push(`\\draw[${('' + s.style).trim() || 'gray'}${anim('trace', z.k - 1)}] (${p}.east) -- (${z.id}.west)${z.p ? ` node[midway,fill=white,inner sep=1.5pt${anim('ecris', z.k - 1)}] {\\small ${z.p}}` : ''};`); });
    return R.join('\n');
  } },
  pie: { o: ['radius', 'rayon', 'sum', 'text', 'color', 'rotate', 'hide number', 'avance', 'after number', 'explode', 'pos'], f(s) {
    const L = coupe(s.arg(0), ',').map(x => coupe(x, '/')).map(q => ({ v: Math.max(0, s.num(q[0])), t: nu(q.slice(1).join('/')) }));
    if (L.length > 60) throw new ErreurTikz('\\pie : 60 parts au plus.');
    const r = s.opt('radius', s.opt('rayon', 2)), somme = L.reduce((a, x) => a + x.v, 0);
    const tot = s.O.sum && s.O.sum !== 'auto' ? s.opt('sum', 100) : somme;
    if (!somme) return '';
    if (!(tot > 0)) throw new ErreurTikz('\\pie : somme positive attendue.');
    // Un pourcentage arrondi au centième peut perdre jusqu'à 0,005 par part.
    const pourcent = s.O.sum === undefined ? Math.abs(somme - 100) <= L.length * 0.005 + 1e-9 : s.O.sum !== 'auto' && tot === 100;
    const suffixe = s.txt('after number', pourcent ? '\\,\\%' : ''), texte = s.txt('text');
    const C = s.O.color ? coupe(s.txt('color'), ',').map(x => x.trim()) : null;
    const ecarts = coupe(s.txt('explode', '0'), ',').map(x => s.num(x));
    const R = [], legende = [], u = s.u, pos = s.txt('pos');
    const bord = r + ecarts.reduce((m, x) => Math.max(m, Math.abs(x)), 0) + 9 * u;
    let a = s.opt('rotate', 0);
    const fin = a + 360 * Math.max(0, Math.min(1, s.opt('avance', 1)));
    L.forEach((x, i) => {
      const b = a + (360 * x.v) / tot, z = Math.min(b, fin);
      if (z > a + 1e-6) {
        // Un décalage unique vaut pour toutes les parts. Une liste se répète comme les couleurs.
        const ex = ecarts[i % ecarts.length], m = (a + b) / 2, d = ex ? `[shift={(${N(m)}:${N(ex)})}]` : '';
        const c = C ? C[i % C.length] : `blue!${Math.round(58 - (48 * i) / Math.max(1, L.length - 1))}`;
        R.push(`\\begin{scope}${d}\n\\filldraw[draw=white,line width=1pt,fill=${c}${s.plus}] ${b - a >= 359.999 && z === b ? `(0,0) circle (${N(r)})` : `(0,0) -- (${N(a)}:${N(r)}) arc (${N(a)}:${N(z)}:${N(r)}) -- cycle`};`);
        if (Math.abs(z - b) < 1e-8) {
          const w = !C && i === 0 && L.length > 1 ? 'white' : 'black';
          const nombre = 'hide number' in s.O ? '' : `$\\pgfmathprintnumber{${N(x.v)}}${suffixe}$`;
          const dedans = texte === 'inside' ? [x.t, nombre].filter(Boolean).join('\\\\') : nombre;
          if (dedans) R.push(`\\node[text=${w},align=center] at (${N(m)}:${N(r * 0.62)}) {${dedans}};`);
          if (x.t && texte === 'legend') {
            const y = (L.length - 1 - 2 * i) * 8 * u;
            legende.push(`\\fill[fill=${c}] (${N(bord)},${N(y - 4 * u)}) rectangle (${N(bord + 8 * u)},${N(y + 4 * u)});
\\node[anchor=west] at (${N(bord + 10 * u)},${N(y)}) {${x.t}};`);
          } else if (x.t && texte !== 'inside') R.push(`\\node[anchor=${N(m + 180)}] at (${N(m)}:${N(r + 5 * u)}) {${x.t}};`);
        }
        R.push('\\end{scope}');
      } a = b;
    });
    const code = R.concat(legende).join('\n');
    return pos ? `\\begin{scope}[shift={${par(pos)}}]\n${code}\n\\end{scope}` : code;
  } },
  champ: { o: ['pente', 'taille'], f(s) {
    const X = s.bornes(s.arg(1), 0.5), Y = s.bornes(s.arg(2), 0.5), q = coupe(s.arg(0), ',').map(nu), p = 'pente' in s.O || q.length === 1, l = s.opt('taille', 0.38 * Math.min(X[2], Y[2]) * (p ? 1 : 2)), [P, Q] = p ? ['1', q[0]] : q; if (((X[1] - X[0]) / X[2]) * ((Y[1] - Y[0]) / Y[2]) > 2500) throw new ErreurTikz('\\champ : pas trop petit.');
    return `\\foreach \\x in {${s.suite(X).join(',')}} \\foreach \\y in {${s.suite(Y).join(',')}} {
  \\pgfmathsetmacro{\\mtp}{${P}}\\pgfmathsetmacro{\\mtq}{${Q}}\\pgfmathsetmacro{\\mtn}{max(.0001,sqrt(\\mtp*\\mtp+\\mtq*\\mtq))}
  \\draw[${p ? '' : '->,'}blue${s.plus}] (${p ? `{\\x-${N(l)}*\\mtp/\\mtn},{\\y-${N(l)}*\\mtq/\\mtn}` : '\\x,\\y'}) -- ({\\x+${N(l)}*\\mtp/\\mtn},{\\y+${N(l)}*\\mtq/\\mtn});
}`;
  } },
  venn: { o: ['region', 'univers', 'rayon', 'ecart'], f(s) {
    const r = s.opt('rayon', 1.4), d = s.opt('ecart', 0.8), A = `(-${N(d)},0) circle (${N(r)})`, B = `(${N(d)},0) circle (${N(r)})`, W = N(d + r + 0.5), H = N(r + 0.55), C = `(-${W},-${H}) rectangle (${W},${H})`, f = `fill=blue!25${s.plus}`, g = s.txt('region'), clip = (z, t) => `\\begin{scope}\\clip ${z}; ${t}\\end{scope}\n`;
    const Z = { '': '', A: `\\fill[${f}] ${A};`, B: `\\fill[${f}] ${B};`, union: `\\fill[${f}] ${A} ${B};`, inter: clip(A, `\\fill[${f}] ${B};`), diff: clip(A, `\\fill[${f},even odd rule] ${A} ${B};`), sym: `\\fill[${f},even odd rule] ${A} ${B};`, hors: `\\fill[${f}] ${C}; \\fill[white] ${A} ${B};` }[g]; if (Z === undefined) throw new ErreurTikz(`\\venn : région inconnue « ${g} »`);
    return `${Z}\n${s.O.univers ? `\\draw[gray,rounded corners=4pt] ${C}; \\node[below right] at (-${W},${H}) {${s.txt('univers', '$\\Omega$')}};` : ''}
\\draw[thick] ${A} ${B};
\\node at (-${N(d + r * 0.72)},${N(r * 0.95)}) {${s.arg(0)}}; \\node at (${N(d + r * 0.72)},${N(r * 0.95)}) {${s.arg(1)}};${s.a[2] ? `\n\\node at (-${N(d + r * 0.3)},0) {${s.a[2]}};` : ''}${s.a[3] ? ` \\node at (0,0) {${s.a[3]}};` : ''}${s.a[4] ? ` \\node at (${N(d + r * 0.3)},0) {${s.a[4]}};` : ''}`;
  } },
  moustache: { o: ['hauteur', 'sans valeurs'], f(s) {
    const q = coupe(s.arg(0), ',').map(x => s.num(x)), h = s.opt('hauteur', 0.4); if (q.length !== 5 || q.some((x, i) => i && x < q[i - 1])) throw new ErreurTikz('\\moustache attend {min, Q1, médiane, Q3, max} dans l’ordre.'); const [a, b, m, c, d] = q.map(N), H = N(h), P = N(h / 2);
    return `\\draw (${a},0) -- (${b},0) (${c},0) -- (${d},0) (${a},-${P}) -- (${a},${P}) (${d},-${P}) -- (${d},${P});
\\filldraw[fill=blue!12,draw=blue,semithick${s.plus}] (${b},-${H}) rectangle (${c},${H}); \\draw[blue,thick] (${m},-${H}) -- (${m},${H});
${'sans valeurs' in s.O ? '' : [[a, 'min'], [b, 'Q_1'], [m, 'M_e'], [c, 'Q_3'], [d, 'max']].map(([x, t]) => `\\node[above] at (${x},${H}) {\\small $${t.length > 2 && t[1] !== '_' && t[0] === 'm' ? `\\${t}` : t}$};`).join(' ')}`;
  } },
  modeleaire: { o: [], f(s) {
    const lis = i => coupe(s.arg(i), ',').map(x => { const q = coupe(x, '/'); return { t: nu(q[0]), l: q[1] ? s.num(q[1]) : 1.5 }; }), A = lis(0), B = lis(1), R = [], cadre = `rounded corners=0pt${s.plus}`, X = [0], Y = [0]; A.forEach(z => X.push(X.at(-1) + z.l)); B.forEach(z => Y.push(Y.at(-1) - z.l));
    const net = t => t.replace(/^\$|\$$/g, ''), prod = (a, b) => (a === b ? `${/^\w$/.test(a) ? a : `(${a})`}^2` : /^-?[\d.]+$/.test(b) && !/^-?[\d.]+$/.test(a) ? `${b}${a}` : /^[A-Za-z]{2}$/.test(a + b) ? [a, b].sort().join('') : /^\w+$/.test(a + b) && !/^\d/.test(b) ? a + b : `${a}\\times ${b}`);
    B.forEach((b, j) => A.forEach((a, i) => R.push(`\\filldraw[fill=blue!${i === j ? 18 : 7},draw=blue!60,${cadre}] (${N(X[i])},${N(Y[j])}) rectangle (${N(X[i + 1])},${N(Y[j + 1])}); \\node at (${N((X[i] + X[i + 1]) / 2)},${N((Y[j] + Y[j + 1]) / 2)}) {${s.a[2] ? nu(coupe(coupe(s.a[2], ';')[j] || '', ',')[i] || '') : `$${prod(net(a.t), net(b.t))}$`}};`)));
    A.forEach((a, i) => R.push(`\\node[above=2pt] at (${N((X[i] + X[i + 1]) / 2)},0) {${a.t}};`)); B.forEach((b, j) => R.push(`\\node[left=2pt] at (0,${N((Y[j] + Y[j + 1]) / 2)}) {${b.t}};`)); return R.join('\n');
  } },
};
export const SCHEMAS = new Set(Object.keys(S));

const memo = new Map();
/** Le code TikZ d'un schéma, puis son programme (gardé tant que le texte ne change pas). `cases` : un tableau, dont les textes restent alignés. */
export function schema(it, c, e, env) {
  it.envC = env; const d = S[c.n], s = new Schema(it, c, e, env, d.o), code = d.f(s); c.equivalent = { t: 'code', code: s.effet ?? code }; if (!code) return;
  let p = memo.get(code); if (!p) { p = analyse(code); if (memo.size > 80) memo.clear(); memo.set(code, p); }
  c.equivalent.prog = p; // un schéma peut contenir un solide : l'export le remplace à son tour
  /* comme dans une boucle : rien n'est retenu instruction par instruction, le schéma entier l'est déjà */
  const l = it.ligne, k = it.cases, debut = it.sortie.et.length, traits = it.sortie.g.length;
  it.cases = k || d.cases; it.boucle++;
  const local = env.enfant();
  if (s.variables) Object.assign(local.v, s.variables);
  try { it.bloc(p, e, local); }
  finally { it.boucle--; it.ligne = l; it.cases = k; }
  if (c.n === 'repere') {
    const n = traits + ('sans grille' in s.O ? 0 : 'fine' in s.O && +s.O.fine !== 1 ? 2 : 1);
    it.sortie.g.slice(n).forEach(n => { n.axe = 1; });
    // Le quadrillage gêne une étiquette autant dans les deux thèmes, quelle que soit sa teinte.
    if (!('classique' in s.O)) it.sortie.g.slice(traits, n).forEach((q, i) => { q.filet = traits + i < n - 1 ? 0.06 : 0.0845; });
  }
  if (s.reperes && it.sortie.et.length - debut === s.reperes.length) {
    s.reperes.forEach((nom, i) => Object.assign(it.sortie.et[debut+i], { li: l, repere: nom }, nom[1] === ':' ? { mv: 0 } : null)); // un nombre reste en face de son trait
  }
}
