/* Géométrie plane, avec les commandes de tkz-euclide : le même code se compile dans LaTeX.
   Une construction range son résultat dans tkzFirstPointResult et tkzSecondPointResult ;
   \tkzGetPoint et \tkzGetPoints lui donnent un nom. Tout se calcule en centimètres absolus. */
import { compile, ErreurTikz, DEG } from './expression.js';
import { options, coupe, nu, coordonnee } from './lecture.js';
import { arcs, dist, mel } from './geometrie.js';

const plus = (a, b, k = 1) => [a[0] + k * b[0], a[1] + k * b[1]];
const vec = (a, b) => [b[0] - a[0], b[1] - a[1]];
const pdt = (u, v) => u[0] * v[0] + u[1] * v[1];
const det = (u, v) => u[0] * v[1] - u[1] * v[0];
const norme = u => Math.hypot(u[0], u[1]);
const unite = u => { const n = norme(u) || 1; return [u[0] / n, u[1] / n]; };
const quart = u => [-u[1], u[0]];
const tourne = (c, p, a) => { const [x, y] = vec(c, p), C = Math.cos(a), S = Math.sin(a); return [c[0] + C * x - S * y, c[1] + S * x + C * y]; };
const pied = (m, a, b) => { const u = vec(a, b); return plus(a, u, pdt(vec(a, m), u) / (pdt(u, u) || 1e-12)); };
const bary = (L, W) => { const s = W.reduce((x, y) => x + y, 0); return [0, 1].map(i => L.reduce((x, p, j) => x + W[j] * p[i], 0) / s); };
const angle = (a, b) => Math.atan2(b[1] - a[1], b[0] - a[0]) / DEG;

export function interDroites(a, b, c, d) {
  const u = vec(a, b), v = vec(c, d), z = det(u, v);
  if (Math.abs(z) < 1e-10 * (norme(u) * norme(v) || 1)) throw new ErreurTikz('Droites parallèles : pas d’intersection.');
  return plus(a, u, det(vec(a, c), v) / z);
}
/** Droite (AB) et cercle (O, r) : dans le sens de A vers B. Liste vide s'ils ne se coupent pas. */
export function interDroiteCercle(a, b, o, r) {
  const h = pied(o, a, b), q = r * r - pdt(vec(o, h), vec(o, h)); if (q < -1e-9) return [];
  const u = unite(vec(a, b)), k = Math.sqrt(Math.max(0, q)); return [plus(h, u, -k), plus(h, u, k)];
}
export function interCercles(o, r, p, s) {
  const d = dist(o, p), x = (d * d + r * r - s * s) / (2 * d || 1e-12), q = r * r - x * x; if (!d || q < -1e-9) return [];
  const u = unite(vec(o, p)), h = plus(o, u, x), k = Math.sqrt(Math.max(0, q)), n = quart(u); return [plus(h, n, k), plus(h, n, -k)];
}
const circonscrit = (a, b, c) => { const m = mel(a, b, 0.5), n = mel(a, c, 0.5); return interDroites(m, plus(m, quart(vec(a, b))), n, plus(n, quart(vec(a, c)))); };

/** Centres d'un triangle, par leurs coordonnées barycentriques. */
export function centre(nom, a, b, c) {
  const x = dist(b, c), y = dist(a, c), z = dist(a, b), s = (x + y + z) / 2, T = [a, b, c];
  switch (nom) {
    case 'circum': return circonscrit(a, b, c);
    case 'in': return bary(T, [x, y, z]);
    case 'ex': return bary(T, [-x, y, z]);
    case 'ortho': case 'orthic': { const o = circonscrit(a, b, c); return [a[0] + b[0] + c[0] - 2 * o[0], a[1] + b[1] + c[1] - 2 * o[1]]; }
    case 'euler': return mel(centre('ortho', a, b, c), circonscrit(a, b, c), 0.5);
    case 'symmedian': case 'lemoine': case 'grebe': return bary(T, [x * x, y * y, z * z]);
    case 'gergonne': return bary(T, [1 / (s - x), 1 / (s - y), 1 / (s - z)]);
    case 'nagel': return bary(T, [s - x, s - y, s - z]);
    case 'spieker': return bary(T, [y + z, x + z, x + y]);
    case 'feuerbach': { const i = bary(T, [x, y, z]), e = centre('euler', a, b, c), r = dist(circonscrit(a, b, c), a) / 2, d = unite(vec(e, i)); return plus(e, d, r); }
    case 'centroid': case 'median': return bary(T, [1, 1, 1]);
    default: throw new ErreurTikz(`Centre de triangle inconnu : ${nom}`);
  }
}

/* ---------- lecture des arguments ---------- */
const PAIRES = /\s+(?![^(]*\))/;
class Appel {
  constructor(it, c, e, env) {
    this.it = it; this.c = c; this.e = e; this.env = env; it.envC = env;
    this.par = c.a.filter(x => x[0] === '(').map(x => x[1]); this.acc = c.a.filter(x => x[0] === '{').map(x => x[1]);
    // Les réglages de \tkzSetUpPoint et \tkzSetUpLine passent avant les options de la commande, qui l'emportent.
    const regle = /^tkzDrawPoints?$/.test(c.n) ? env.lire('§tkz point') : /^tkzDraw(?:Segment|Line|Polygon|PolySeg|Circle|SemiCircle|Ellipse|Arc)/.test(c.n) ? env.lire('§tkz trait') : '';
    this.brut = [regle, ...c.a.filter(x => x[0] === '[').map(x => x[1])].filter(Boolean).join(','); this.O = {};
    for (const [k, x] of options(it.subst(this.brut, env))) this.O[k] = x;
  }
  p(n) { return this.it.pointNomme(n, this.e, this.env).p; }
  /** Noms d'une liste « (A,B,C) ». */
  noms(i = 0) { if (this.par[i] === undefined) throw new ErreurTikz(`Points attendus après \\${this.c.n}`); return coupe(this.it.subst(this.par[i], this.env), ',').map(x => nu(x)).filter(Boolean); }
  pts(i = 0, n = 0) { const L = this.noms(i); if (n && L.length < n) throw new ErreurTikz(`\\${this.c.n} attend ${n} points : (${this.par[i]})`); return L.map(x => this.p(x)); }
  /** Groupes « (A,B C,D) ». */
  groupes(i = 0) { return this.it.subst(this.par[i] || '', this.env).trim().split(PAIRES).filter(Boolean).map(g => coupe(g, ',').map(x => nu(x)).filter(Boolean)); }
  num(x) { return compile(String(x))(this.env); }
  opt(k, d) { return this.O[k] === undefined || this.O[k] === true ? d : this.num(this.O[k]); }
  get ech() { const m = this.e.m; return Math.sqrt(Math.abs(m[0] * m[3] - m[1] * m[2])) * (Math.hypot(...this.e.x) || 1); }
  /** Cercle donné par (O,A), ou par (O,r) avec l'option R. */
  cercle(i) { const [o, a] = this.noms(i), c = this.p(o); return [c, 'R' in this.O || /^-?[\d.]/.test(a) ? this.num(a) * this.ech : dist(c, this.p(a))]; }
  resultat(...P) { ['tkzFirstPointResult', 'tkzSecondPointResult', 'tkzThirdPointResult'].forEach((n, i) => { if (P[i]) this.it.ecrisPoint(n, { p: P[i], b: null }); else if (i < 2) this.it.ecrisPoint(n, undefined); }); }
  nomme(n, p) { this.it.ecrisPoint(this.it.subst(n, this.env).trim(), { p, b: null }); }
  /** État graphique : les options propres à tkz sont retirées, le reste est du TikZ ordinaire. */
  etat(defaut = '', sans = []) {
    const S = new Set(['R', 'add', 'size', 'mark', 'arc', 'mksize', 'mkpos', 'pos', 'dist', 'radius', 'angles', 'rotate', 'towards', 'R with nodes', 'german', 'postaction', ...sans]), o = options(this.it.subst(this.brut, this.env)).filter(([k]) => !S.has(k)).map(([k, x]) => (x === true ? k : `${k}={${x}}`)).join(',');
    return this.it.applique([defaut, o].filter(Boolean).join(','), { ...this.e, s: { ...this.e.s }, n: {} }, this.env);
  }
  ligne(P, f, ferme = 0, cmd = 'draw') { this.it.trace([{ p0: P[0], g: (ferme ? [...P.slice(1), P[0]] : P.slice(1)).map(p => ({ p })), ferme }], f, cmd); }
  arc(o, r, a, b, f, cmd = 'draw', secteur = false) {
    const P = t => [o[0] + r * Math.cos(t * DEG), o[1] + r * Math.sin(t * DEG)], g = arcs([r, 0], [0, r], a, b).map(z => ({ c1: plus(o, z.c1), c2: plus(o, z.c2), p: plus(o, z.p) }));
    if (secteur === 'angle') { const R = this.it.retrait(o, a, b, r), h = arcs([r, 0], [0, r], a + R.d0, b - R.d1).map(z => ({ c1: plus(o, z.c1), c2: plus(o, z.c2), p: plus(o, z.p) })); this.it.trace([{ p0: R.o, g: [{ p: P(a + R.d0) }, ...h], ferme: 1 }], f, cmd); return; }
    this.it.trace([secteur ? { p0: o, g: [{ p: P(a) }, ...g, { p: o }], ferme: 1 } : { p0: P(a), g, ferme: Math.abs(b - a) >= 360 ? 1 : 0 }], f, cmd);
  }
  texte(tx, p, o) { this.it.noeud({ tx: this.it.texte(tx, this.env), p, f: this.it.etatNoeud({ ...this.e, n: {} }, o, this.env) }, this.env); }
  /** Options d'un nœud, sans celles qui ne servent qu'au placement. */
  optNoeud(sans) { return options(this.it.subst(this.brut, this.env)).filter(([k]) => !sans.includes(k)).map(([k, x]) => (x === true ? k : `${k}={${x}}`)).join(','); }
}
const secteurDe = (a, b, c) => { const x = angle(b, a); let y = angle(b, c); while (y <= x + 1e-9) y += 360; while (y > x + 360 + 1e-9) y -= 360; return [x, y]; };
const mot = (s, m) => { const q = new RegExp(`(?:^|\\s)${m}\\s+(\\S+)`).exec(s); if (!q) throw new ErreurTikz(`« ${m} » attendu dans « ${s} »`); return q[1]; };

/* ---------- transformations ---------- */
function transformation(A) {
  const O = A.O, P = n => A.p(n), axe = s => { const m = /(?:over|onto)\s+(.+?)\s*--\s*(.+)$/.exec(s); if (!m) throw new ErreurTikz(`Droite attendue : « ${s} »`); return [P(m[1].trim()), P(m[2].trim())]; };
  if (O.translation) { const s = O.translation, u = vec(P(mot(s, 'from')), P(mot(s, 'to'))); return m => plus(m, u); }
  if (O.reflection) { const [a, b] = axe(O.reflection); return m => { const h = pied(m, a, b); return [2 * h[0] - m[0], 2 * h[1] - m[1]]; }; }
  if (O.projection) { const [a, b] = axe(O.projection); return m => pied(m, a, b); }
  if (O.symmetry || O['central symmetry']) { const o = P(mot(O.symmetry || O['central symmetry'], 'center')); return m => [2 * o[0] - m[0], 2 * o[1] - m[1]]; }
  if (O.homothety) { const s = O.homothety, o = P(mot(s, 'center')), k = A.num(mot(s, 'ratio')); return m => plus(o, vec(o, m), k); }
  for (const [k, u] of [['rotation', DEG], ['rotation in rad', 1]]) if (O[k]) { const s = O[k], o = P(mot(s, 'center')), a = A.num(mot(s, 'angle')) * u; return m => tourne(o, m, a); }
  if (O['rotation with nodes']) { const s = O['rotation with nodes'], o = P(mot(s, 'center')), a = (angle(o, P(mot(s, 'to'))) - angle(o, P(mot(s, 'from')))) * DEG; return m => tourne(o, m, a); }
  if (O.inversion) { const s = O.inversion, o = P(mot(s, 'center')), r = dist(o, P(mot(s, 'through'))); return m => { const v = vec(o, m), d = pdt(v, v); if (d < 1e-12) throw new ErreurTikz('Inversion : le centre n’a pas d’image.'); return plus(o, v, (r * r) / d); }; }
  throw new ErreurTikz(`Transformation inconnue : « ${A.brut} »`);
}

/* ---------- commandes ---------- */
const MARQUES = { '|': 1, '||': 2, '|||': 3, 's|': 1, 's||': 2 };
/** Un ou plusieurs petits traits en travers d'un point, dans la direction u. */
function marque(A, p, u, m, taille, f) {
  const k = A.it.px / A.it.k, t = taille * k, n = quart(u);
  if (m === 'x') { for (const s of [1, -1]) { const v = unite(plus(u, n, s)); A.ligne([plus(p, v, -t), plus(p, v, t)], f); } return; }
  if (m === 'o' || m === 'oo') { (m === 'o' ? [0] : [-1.4, 1.4]).forEach(d => A.arc(plus(p, u, d * t), t * 0.7, 0, 360, f)); return; }
  const q = MARQUES[m]; if (!q) { A.it.ignores.add(`mark=${m}`); return; }
  const inc = m[0] === 's' ? 0.55 : 0, e = 2.4 * k;
  for (let i = 0; i < q; i++) { const c = plus(p, u, (i - (q - 1) / 2) * e), d = plus(n, u, inc); A.ligne([plus(c, d, -t), plus(c, d, t)], f); }
}
const C = {
  tkzDefPoint(A) {
    const n = A.acc[0]; if (!n) throw new ErreurTikz('\\tkzDefPoint attend un nom : \\tkzDefPoint(1,2){A}');
    const f = A.O.shift ? { ...A.e, m: A.e.m } : A.e; let p = A.it.coord(coordonnee(A.par[0]), f, A.env).p;
    if (A.O.shift) { const d = /,/.test(A.O.shift) ? A.it.coord(coordonnee(nu(A.O.shift).replace(/^\(|\)$/g, '')), A.e, A.env).p : A.p(A.O.shift), o = A.it.coord(coordonnee('0,0'), A.e, A.env).p; p = plus(p, vec(o, d)); }
    A.nomme(n, p);
    if (A.O.label) A.it.label(A.O.label, { p, b: { w: 0, h: 0, f: 'rectangle' } }, A.it.etatNoeud({ ...A.e, n: {} }, '', A.env), A.env);
  },
  tkzDefPoints(A) { for (const x of coupe(A.acc[0] || '', ',')) { const q = coupe(x.trim(), '/'); if (q.length < 3) throw new ErreurTikz('\\tkzDefPoints attend {x/y/A, …}'); A.nomme(q[2], A.it.coord(coordonnee(`${q[0]},${q[1]}`), A.e, A.env).p); } },
  tkzDefShiftPoint(A) { const o = A.it.coord(coordonnee('0,0'), A.e, A.env).p; A.nomme(A.acc[0], plus(A.p(A.brut.trim()), vec(o, A.it.coord(coordonnee(A.par[0]), A.e, A.env).p))); },
  tkzDefMidPoint(A) { const [a, b] = A.pts(0, 2); A.resultat(mel(a, b, 0.5)); },
  tkzDefBarycentricPoint(A) { const L = coupe(A.par[0], ',').map(x => x.split('=')); A.resultat(bary(L.map(x => A.p(x[0].trim())), L.map(x => A.num(x[1])))); },
  tkzDefTriangleCenter(A) { const [a, b, c] = A.pts(0, 3); A.resultat(centre(Object.keys(A.O)[0] || 'centroid', a, b, c)); },
  tkzDefPointBy(A) { const f = transformation(A); A.resultat(f(A.pts(0, 1)[0])); },
  tkzDefPointsBy(A) { const f = transformation(A), N = A.noms(), R = coupe(A.acc[0] || '', ',').map(x => x.trim()); N.forEach((n, i) => A.nomme(R[i] || n + "'", f(A.p(n)))); },
  tkzDefPointWith(A) {
    const [a, b] = A.pts(0, 2), u = vec(a, b), K = A.opt('K', 1), O = A.O, n = quart(u), e = A.ech;
    if (O.colinear) A.resultat(plus(A.p(mot(' ' + O.colinear, 'at')), u, K)); else if ('orthogonal normed' in O) A.resultat(plus(a, unite(n), K * e)); else if ('orthogonal' in O) A.resultat(plus(a, n, K)); else if ('linear normed' in O) A.resultat(plus(a, unite(u), K * e)); else A.resultat(plus(a, u, A.opt('K', 1)));
  },
  tkzDefPointOnLine(A) { const [a, b] = A.pts(0, 2); A.resultat(mel(a, b, A.opt('pos', 0.5))); },
  tkzDefPointOnCircle(A) { const s = A.O.through || A.O.R || '', o = A.p(mot(s, 'center')), t = A.num(mot(s, 'angle')) * DEG, r = A.O.through ? dist(o, A.p(mot(s, 'point'))) : A.num(mot(s, 'radius')) * A.ech; A.resultat([o[0] + r * Math.cos(t), o[1] + r * Math.sin(t)]); },
  tkzDefLine(A) {
    const O = A.O, P = A.pts(0, 1), [a, b, c] = P, K = A.opt('K', 1), par = O.perpendicular || O.orthogonal || O.parallel, u = b && vec(a, b);
    if (par) { const p = A.p(mot(par, 'through')); A.resultat(plus(p, O.parallel ? u : quart(u), K)); return; }
    if ('mediator' in O) { const m = mel(a, b, 0.5), n = quart(u), h = Math.sqrt(3) / 2; A.resultat(plus(m, n, h), plus(m, n, -h)); return; }
    if ('bisector' in O || 'bisector out' in O) { if (!c) throw new ErreurTikz('bisector attend trois points (A,B,C)'); const v = plus(unite(vec(b, a)), unite(vec(b, c))), d = norme(v) < 1e-9 ? quart(unite(vec(b, a))) : unite(v); A.resultat(plus(b, 'bisector out' in O ? quart(d) : d, dist(b, a) * K)); return; }
    if (O['tangent at']) { const p = A.p(O['tangent at']); A.resultat(plus(p, quart(vec(a, p)), K)); return; }
    if (O['tangent from']) { const p = A.p(O['tangent from']), r = dist(a, b), L = interCercles(a, r, mel(a, p, 0.5), dist(a, p) / 2); if (!L.length) throw new ErreurTikz('Pas de tangente : le point est dans le cercle.'); A.resultat(...L); return; }
    throw new ErreurTikz(`\\tkzDefLine : option inconnue « ${A.brut} »`);
  },
  tkzDefTangent(A) { const O = A.O, k = O.at ? 'tangent at' : 'tangent from', v = O.at || O.from; if (!v) throw new ErreurTikz('\\tkzDefTangent attend at=A ou from=A'); A.O = { ...O, [k]: v }; C.tkzDefLine(A); },
  tkzInterLL(A) { A.resultat(interDroites(...A.pts(0, 2), ...A.pts(1, 2))); },
  tkzInterLC(A) { const [a, b] = A.pts(0, 2), [o, r] = A.cercle(1); inter(A, interDroiteCercle(a, b, o, r)); },
  tkzInterCC(A) { inter(A, interCercles(...A.cercle(0), ...A.cercle(1))); },
  tkzDefCircle(A) {
    const O = A.O, P = A.pts(0, 1), [a, b, c] = 'R' in O ? [P[0]] : P;
    if ('R' in O) { const [o, r] = A.cercle(0); A.resultat([o[0] + r, o[1]]); return; }
    if ('diameter' in O) { A.resultat(mel(a, b, 0.5), b); return; }
    if ('apollonius' in O) { const k = A.opt('K', 2), i = bary([a, b], [1, k]), j = bary([a, b], [1, -k]); A.resultat(mel(i, j, 0.5), i); return; }
    if (O['orthogonal from'] || O['orthogonal through']) { const p = A.p(O['orthogonal from'] || mot(' ' + O['orthogonal through'], '')), L = interCercles(a, dist(a, b), mel(a, p, 0.5), dist(a, p) / 2); A.resultat(p, L[0]); return; }
    if ('in' in O || 'ex' in O) { const i = centre('ex' in O ? 'ex' : 'in', a, b, c); A.resultat(i, pied(i, b, c)); return; }
    if ('euler' in O || 'nine' in O) { A.resultat(centre('euler', a, b, c), mel(a, b, 0.5)); return; }
    A.resultat(circonscrit(a, b, c), a);
  },
  tkzDefEquilateral(A) { const [a, b] = A.pts(0, 2); A.resultat(tourne(a, b, Math.PI / 3)); },
  tkzDefTriangle(A) {
    const O = A.O, [a, b] = A.pts(0, 2), s = 'swap' in O ? -1 : 1, u = vec(a, b), n = quart(u), deux = (x, y) => interDroites(a, tourne(a, b, s * x * DEG), b, tourne(b, a, -s * y * DEG));
    if (O['two angles']) { const [x, y] = O['two angles'].split(/\s+and\s+/).map(z => A.num(z)); A.resultat(deux(x, y)); } else if ('half' in O) A.resultat(plus(b, n, s / 2)); else if ('pythagore' in O || 'pythagoras' in O) A.resultat(plus(b, n, (3 * s) / 4)); else if ('isosceles right' in O) A.resultat(deux(45, 45)); else if ('school' in O) A.resultat(deux(30, 90)); else if ('gold' in O) A.resultat(plus(b, n, (s * 2) / (1 + Math.sqrt(5)))); else if ('golden' in O || 'sublime' in O) A.resultat(deux(72, 72)); else A.resultat(deux(60, 60));
  },
  tkzDefSquare(A) { const [a, b] = A.pts(0, 2), n = quart(vec(a, b)); A.resultat(plus(b, n), plus(a, n)); },
  tkzDefParallelogram(A) { const [a, b, c] = A.pts(0, 3); A.resultat(plus(a, vec(b, c))); },
  tkzDefRectangle(A) { const [a, c] = A.pts(0, 2); A.resultat([c[0], a[1]], [a[0], c[1]]); },
  tkzDefRegPolygon(A) {
    const O = A.O, [a, b] = A.pts(0, 2), n = Math.round(A.opt('sides', 5)), nom = O.name && O.name !== true ? O.name : 'P'; if (!(n >= 3 && n <= 200)) throw new ErreurTikz('sides : de 3 à 200 côtés.');
    let o = a, p = b; if ('side' in O) { o = plus(mel(a, b, 0.5), quart(vec(a, b)), 0.5 / Math.tan(Math.PI / n)); p = a; }
    for (let i = 0; i < n; i++) A.nomme(nom + (i + 1), tourne(o, p, (2 * Math.PI * i) / n)); A.resultat(o);
  },
  tkzDefSpcTriangle(A) {
    const O = A.O, T = A.pts(0, 3), [a, b, c] = T, N = coupe(A.acc[0] || '_A,_B,_C', ',').map(x => x.trim()), nom = O.name && O.name !== true ? O.name : '';
    let R;
    if ('orthic' in O || 'ortho' in O) R = [pied(a, b, c), pied(b, a, c), pied(c, a, b)];
    else if ('in' in O || 'incentral' in O) { const i = centre('in', a, b, c); R = [interDroites(a, i, b, c), interDroites(b, i, a, c), interDroites(c, i, a, b)]; } else if ('intouch' in O || 'contact' in O) { const i = centre('in', a, b, c); R = [pied(i, b, c), pied(i, a, c), pied(i, a, b)]; } else if ('ex' in O || 'excentral' in O) R = [centre('ex', a, b, c), centre('ex', b, c, a), centre('ex', c, a, b)]; else if ('tangential' in O) { const o = circonscrit(a, b, c), t = p => [p, plus(p, quart(vec(o, p)))]; R = [interDroites(...t(b), ...t(c)), interDroites(...t(a), ...t(c)), interDroites(...t(a), ...t(b))]; } else if ('euler' in O) { const h = centre('ortho', a, b, c); R = T.map(p => mel(p, h, 0.5)); } else R = [mel(b, c, 0.5), mel(a, c, 0.5), mel(a, b, 0.5)];
    R.forEach((p, i) => A.nomme(nom + N[i], p));
  },
  /* résultats */
  tkzGetPoint(A) { A.nomme(A.acc[0], A.p('tkzFirstPointResult')); },
  tkzGetPoints(A) { A.nomme(A.acc[0], A.p('tkzFirstPointResult')); A.nomme(A.acc[1], A.p('tkzSecondPointResult')); },
  tkzGetFirstPoint(A) { A.nomme(A.acc[0], A.p('tkzFirstPointResult')); },
  tkzGetSecondPoint(A) { A.nomme(A.acc[0], A.p('tkzSecondPointResult')); },
  tkzCalcLength(A) { const [a, b] = A.pts(0, 2); A.it.ecrisVar(A.env, 'tkzLengthResult', dist(a, b) / A.ech); },
  tkzGetLength(A) { A.it.ecrisVar(A.env, A.acc[0].trim(), A.env.lire('tkzLengthResult')); },
  tkzFindAngle(A) { const [a, b, c] = A.pts(0, 3), [x, y] = secteurDe(a, b, c); A.it.ecrisVar(A.env, 'tkzAngleResult', y - x); },
  tkzFindSlopeAngle(A) { const [a, b] = A.pts(0, 2); A.it.ecrisVar(A.env, 'tkzAngleResult', angle(a, b)); },
  tkzGetAngle(A) { A.it.ecrisVar(A.env, A.acc[0].trim(), A.env.lire('tkzAngleResult')); },
  tkzGetPointCoord(A) { const p = A.pts(0, 1)[0], o = A.it.coord(coordonnee('0,0'), A.e, A.env).p, k = A.ech, n = A.acc[0].trim(); A.it.ecrisVar(A.env, n + 'x', (p[0] - o[0]) / k); A.it.ecrisVar(A.env, n + 'y', (p[1] - o[1]) / k); },
  /* dessins */
  tkzDrawPoints(A) {
    const f = A.etat(A.O.fill ? '' : `fill=${typeof A.O.color === 'string' ? A.O.color : '.'}`, ['shape', 'cross out']), r = (A.opt('size', 3) / 2) * 1.05 * A.it.px / A.it.k; if (f.s.fond === null) f.s.fond = f.s.col;
    A.groupes().flat().forEach(n => { const p = A.p(n); A.arc(p, r, 0, 360, { ...f, s: { ...f.s, trait: A.O.draw ? f.s.trait : null } }, 'fill'); });
  },
  tkzDrawSegments(A) { const f = A.etat(), [g, d] = ajout(A, 0); A.groupes().forEach(([a, b]) => { const p = A.p(a), q = A.p(b), u = vec(p, q); A.ligne([plus(p, u, -g), plus(q, u, d)], f); }); },
  tkzDrawLines(A) { const f = A.etat(), [g, d] = ajout(A, 0.2); A.groupes().forEach(([a, b]) => { const p = A.p(a), q = A.p(b), u = vec(p, q); A.ligne([plus(p, u, -g), plus(q, u, d)], f); }); },
  tkzDrawPolygons(A) { const f = A.etat(); A.groupes().forEach(g => A.ligne(g.map(n => A.p(n)), f, 1)); },
  tkzFillPolygon(A) { const f = A.etat(); A.groupes().forEach(g => A.ligne(g.map(n => A.p(n)), f, 1, 'fill')); },
  tkzDrawPolySeg(A) { A.ligne(A.pts(0, 2), A.etat()); },
  tkzDrawCircles(A) { const f = A.etat(), k = 'R' in A.O; A.groupes().forEach(([o, a]) => { const c = A.p(o); A.arc(c, k ? A.num(a) * A.ech : dist(c, A.p(a)), 0, 360, f); }); },
  tkzFillCircle(A) { const f = A.etat(); A.groupes().forEach(([o, a]) => { const c = A.p(o); A.arc(c, 'R' in A.O ? A.num(a) * A.ech : dist(c, A.p(a)), 0, 360, f, 'fill'); }); },
  tkzDrawSemiCircles(A) { const f = A.etat(); A.groupes().forEach(([o, a]) => { const c = A.p(o), p = A.p(a), t = angle(c, p); A.arc(c, dist(c, p), t, t + ('swap' in A.O ? -180 : 180), f); }); },
  tkzDrawEllipse(A) { const [o, a, b, t] = A.noms(), c = A.p(o), k = A.ech, z = A.num(t || 0) * DEG, U = [A.num(a) * k * Math.cos(z), A.num(a) * k * Math.sin(z)], V = [-A.num(b) * k * Math.sin(z), A.num(b) * k * Math.cos(z)]; A.it.trace([{ p0: plus(c, U), g: arcs(U, V, 0, 360).map(q => ({ c1: plus(c, q.c1), c2: plus(c, q.c2), p: plus(c, q.p) })), ferme: 1 }], A.etat(), 'draw'); },
  tkzDrawArc(A) { arcDe(A, false, 'draw'); },
  tkzDrawSector(A) { arcDe(A, true, 'draw'); },
  tkzFillSector(A) { arcDe(A, true, 'fill'); },
  tkzMarkAngles(A) {
    const f = A.etat('', ['label']), r = A.opt('size', 1) * A.ech, L = { l: 1, ll: 2, lll: 3 }[A.O.arc] || 1, e = 2 * A.it.px / A.it.k;
    A.groupes().forEach(([a, b, c]) => { const o = A.p(b), [x, y] = secteurDe(A.p(a), o, A.p(c)); for (let i = 0; i < L; i++) A.arc(o, r - i * e, x, y, f); if (A.O.mark && A.O.mark !== 'none') { const m = ((x + y) / 2) * DEG, u = [-Math.sin(m), Math.cos(m)]; marque(A, plus(o, [Math.cos(m), Math.sin(m)], r - ((L - 1) * e) / 2), u, A.O.mark, A.opt('mksize', 4), f); } });
  },
  tkzFillAngles(A) { const f = A.etat(), r = A.opt('size', 1) * A.ech; A.groupes().forEach(([a, b, c]) => { const o = A.p(b), [x, y] = secteurDe(A.p(a), o, A.p(c)); A.arc(o, r, x, y, f, 'fill', 'angle'); }); },
  tkzMarkRightAngles(A) { const f = A.etat(), r = A.opt('size', 0.25) * A.ech; A.groupes().forEach(([a, b, c]) => { const o = A.p(b), u = plus(o, unite(vec(o, A.p(a))), r), v = plus(o, unite(vec(o, A.p(c))), r), w = [u[0] + v[0] - o[0], u[1] + v[1] - o[1]]; if (f.s.fond) A.ligne([o, u, w, v], { ...f, s: { ...f.s, trait: null } }, 1, 'path'); A.ligne([u, w, v], { ...f, s: { ...f.s, fond: null } }); }); },
  tkzMarkSegments(A) { const f = A.etat(), m = A.O.mark === true || !A.O.mark ? '|' : A.O.mark; A.groupes().forEach(([a, b]) => { const p = A.p(a), q = A.p(b); marque(A, mel(p, q, A.opt('pos', 0.5)), unite(vec(p, q)), m, A.opt('size', 4), f); }); },
  tkzLabelPoints(A) { const o = A.optNoeud([]); A.groupes().flat().forEach(n => A.texte(`$${n}$`, A.p(n), /(?:above|below|left|right)/.test(o) ? o : ('below right' + (o ? ',' + o : '')))); },
  tkzLabelPoint(A) { const o = A.optNoeud([]); A.texte(A.acc[0] ?? `$${A.noms()[0]}$`, A.pts()[0], /(?:above|below|left|right|anchor)/.test(o) ? o : ('below right' + (o ? ',' + o : ''))); },
  tkzAutoLabelPoints(A) { const g = A.p(typeof A.O.center === 'string' ? A.O.center : 'tkzFirstPointResult'), d = A.opt('dist', 0.15), o = A.optNoeud(['center', 'dist']); A.groupes().flat().forEach(n => { const p = A.p(n); A.texte(`$${n}$`, plus(p, vec(g, p), d), o); }); },
  tkzLabelSegments(A) { const o = A.optNoeud(['pos']); A.groupes().forEach(([a, b]) => { const p = A.p(a), q = A.p(b); etiquette(A, p, q, A.opt('pos', 0.5), o); }); },
  tkzLabelAngles(A) { const o = A.optNoeud(['pos', 'dist', 'angle']), r = A.opt('pos', A.opt('dist', 1)) * A.ech; A.groupes().forEach(([a, b, c]) => { const q = A.p(b), [x, y] = secteurDe(A.p(a), q, A.p(c)), m = ((x + y) / 2) * DEG; A.texte(A.acc[0] || '', plus(q, [Math.cos(m), Math.sin(m)], r), o); }); },
  tkzLabelCircle(A) { const [o, r] = A.cercle(0), t = A.num(A.par[1] || '0') * DEG; A.texte(A.acc[0] || '', [o[0] + r * Math.cos(t), o[1] + r * Math.sin(t)], A.optNoeud(['R'])); },
  tkzSetUpPoint(A) { A.it.ecrisVar(A.env, '§tkz point', A.brut); },
  tkzSetUpLine(A) { A.it.ecrisVar(A.env, '§tkz trait', A.brut); },
  tkzSetUpStyle(A) { const n = A.acc[0]?.trim(); if (!n) throw new ErreurTikz('\\tkzSetUpStyle attend un nom : \\tkzSetUpStyle[red]{rouge}'); A.it.ecrisVar(A.env, '/' + n, A.brut); },
  tkzInit() {}, tkzClip() {},
};
for (const n of ['Point', 'Segment', 'Line', 'Polygon', 'Circle', 'SemiCircle']) C['tkzDraw' + n] = C['tkzDraw' + n + 's'];
C.tkzFillPolygons = C.tkzFillPolygon; C.tkzFillCircles = C.tkzFillCircle; C.tkzFillAngle = C.tkzFillAngles; C.tkzMarkAngle = C.tkzMarkAngles; C.tkzMarkRightAngle = C.tkzMarkRightAngles; C.tkzMarkSegment = C.tkzMarkSegments; C.tkzLabelSegment = C.tkzLabelSegments; C.tkzLabelAngle = C.tkzLabelAngles; C.tkzLabelLine = C.tkzLabelSegment;

/** Deux intersections ; avec common=A, le point déjà connu vient en premier. */
function inter(A, L) {
  if (!L.length) { A.resultat(); return; }
  if (typeof A.O.common === 'string') { const c = A.p(A.O.common); if (dist(c, L[0]) > dist(c, L[1])) L.reverse(); L[0] = c; }
  if (typeof A.O.near === 'string' || 'near' in A.O) { const c = A.pts(0)[0]; if (dist(c, L[0]) > dist(c, L[1])) L.reverse(); }
  A.resultat(...L);
}
const ajout = (A, d) => (A.O.add && A.O.add !== true ? A.O.add.split(/\s+and\s+/).map(z => A.num(z)) : [d, d]);
function etiquette(A, p, q, t, o) { const N = A.it.etatNoeud({ ...A.e, n: {} }, o || 'above', A.env); A.it.noeud({ tx: A.it.texte(A.acc[0] || '', A.env), p: mel(p, q, t), f: N, inc: N.n.inc ? angle(p, q) : null, trait: t > 0.02 && t < 0.98 ? [p, q] : null }, A.env); }
/** Arc de centre O : de A vers B, de l'angle « rotate », ou entre deux « angles ». */
function arcDe(A, secteur, cmd) {
  const f = A.etat('', ['delta']), O = A.O, L = A.noms(0), o = A.p(L[0]); let r, a, b;
  if ('R' in O || 'angles' in O && /^[-\d.]/.test(L[1])) { r = A.num(L[1]) * A.ech; [a, b] = coupe(A.par[1] || A.acc[0] || '0,90', ',').map(z => A.num(nu(z))); } else { r = dist(o, A.p(L[1])); a = angle(o, A.p(L[1])); if ('rotate' in O) b = a + A.num(A.par[1]); else if ('angles' in O) [a, b] = coupe(A.par[1], ',').map(z => A.num(nu(z))); else b = angle(o, A.p(A.noms(1)[0])); }
  if (!('rotate' in O)) while (b <= a + 1e-9) b += 360;
  const d = A.opt('delta', 0); A.arc(o, r, a - d, b + d, f, cmd, secteur);
}

export function euclide(it, c, e, env) {
  const f = Object.hasOwn(C, c.n) && C[c.n]; if (!f) throw new ErreurTikz(`Commande de tkz-euclide non prise en charge : \\${c.n}`);
  f(new Appel(it, c, e, env));
}
export const COMMANDES_TKZ = Object.keys(C);
