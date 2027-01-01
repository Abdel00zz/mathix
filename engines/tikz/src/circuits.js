/* Circuits électriques, écrits comme avec circuitikz : « \draw (0,0) to[R, l=$R$, i=$i$, v=$u$] (3,0); ».
   Un dipôle se pose au milieu de son fil ; un transistor, une masse ou une porte logique est un nœud qui a ses bornes.
   Les mesures sont données en fraction de la longueur d'un dipôle (1,4 cm, réglable par \ctikzset{bipoles/length=…}). */
import { compile, DEG } from './expression.js';
import { ID, dist } from './geometrie.js';
import { options, nu, suite } from './lecture.js';

const N = x => String(+(+x).toFixed(4)), P = (x, y) => `(${N(x)},${N(y)})`, ligne = L => L.map(p => P(...p)).join(' -- ');
const rond = (r, o = '') => `\\draw${o ? `[${o}]` : ''} (0,0) circle (${N(r)});`, rect = (a, h, o = '') => `\\draw${o ? `[${o}]` : ''} ${P(-a, -h)} rectangle ${P(a, h)};`, trait = (...L) => `\\draw ${ligne(L)};`;
/* `d` reçoit z (la longueur en cm) et t (l'angle à rendre aux lettres pour qu'elles restent droites). */
const lettre = x => ({ a: 0.3, h: 0.3, d: (z, t) => rond(0.3 * z) + `\\node[inner sep=0pt,rotate=${N(-t)}] at (0,0) {$${x}$};` });
const signe = (x, y, r, plus) => trait([x - r, y], [x + r, y]) + (plus ? trait([x, y - r], [x, y + r]) : '');
const plaques = L => z => L.map(([x, h, o = '']) => `\\draw[${o}] ${P(x * z, h * z)} -- ${P(x * z, -h * z)};`).join('');
const fleches = (z, dedans) => [0, 0.14].map(d => { const a = [(-0.02 + d) * z, 0.24 * z], b = [(0.12 + d) * z, 0.44 * z]; return `\\draw[-{Stealth[length=3pt]},thin] ${ligne(dedans ? [b, a] : [a, b])};`; }).join('');
const triangle = (z, plein) => `\\draw${plein ? '[fill]' : ''} ${ligne([[-0.18 * z, 0.21 * z], [-0.18 * z, -0.21 * z], [0.18 * z, 0]])} -- cycle;` + trait([0.18 * z, 0.21 * z], [0.18 * z, -0.21 * z]);
const zigzag = z => trait(...[[-0.4, 0], [-0.333, 0.15], [-0.2, -0.15], [-0.067, 0.15], [0.067, -0.15], [0.2, 0.15], [0.333, -0.15], [0.4, 0]].map(p => [p[0] * z, p[1] * z]));
const biais = z => `\\draw[-{Stealth[length=4pt]}] ${P(-0.28 * z, -0.28 * z)} -- ${P(0.28 * z, 0.28 * z)};`;
export const DIPOLES = {
  short: { a: 0, h: 0 }, open: { a: 0, h: 0, ouvert: true },
  R: { a: 0.4, h: 0.15, d: zigzag }, generic: { a: 0.4, h: 0.15, d: z => rect(0.4 * z, 0.15 * z) },
  vR: { a: 0.4, h: 0.28, d: z => zigzag(z) + biais(z) }, vRe: { a: 0.4, h: 0.28, d: z => rect(0.4 * z, 0.15 * z) + biais(z) },
  pR: { a: 0.4, h: 0.3, borne: [0, 0.42], d: z => zigzag(z) + `\\draw[-{Stealth[length=4pt]}] ${P(0, 0.42 * z)} -- ${P(0, 0.15 * z)};` }, pRe: { a: 0.4, h: 0.3, borne: [0, 0.42], d: z => rect(0.4 * z, 0.15 * z) + `\\draw[-{Stealth[length=4pt]}] ${P(0, 0.42 * z)} -- ${P(0, 0.15 * z)};` },
  phR: { a: 0.4, h: 0.44, d: z => rect(0.4 * z, 0.15 * z) + fleches(z, true) }, thR: { a: 0.4, h: 0.28, d: z => rect(0.4 * z, 0.15 * z) + trait([-0.4 * z, -0.28 * z], [-0.25 * z, -0.28 * z], [0.28 * z, 0.28 * z]) },
  C: { a: 0.08, h: 0.28, d: plaques([[-0.08, 0.28], [0.08, 0.28]]) }, cC: { a: 0.08, h: 0.28, d: z => plaques([[-0.08, 0.28]])(z) + `\\draw ${P(0.14 * z, 0.28 * z)} to[bend right=28] ${P(0.14 * z, -0.28 * z)};` }, eC: { a: 0.08, h: 0.28, d: z => plaques([[-0.08, 0.28], [0.08, 0.28]])(z) + signe(-0.2 * z, 0.18 * z, 0.05 * z, true) }, vC: { a: 0.08, h: 0.3, d: z => plaques([[-0.08, 0.28], [0.08, 0.28]])(z) + biais(z) },
  L: { a: 0.4, h: 0.16, d: z => `\\draw ${P(-0.4 * z, 0)}${` arc (180:0:${N(0.1 * z)})`.repeat(4)};` }, Le: { a: 0.4, h: 0.12, d: z => rect(0.4 * z, 0.12 * z, 'fill') },
  battery1: { a: 0.06, h: 0.3, d: plaques([[-0.06, 0.3], [0.06, 0.15]]) }, battery2: { a: 0.06, h: 0.3, d: plaques([[-0.06, 0.3], [0.06, 0.13, 'line width=3pt']]) }, battery: { a: 0.21, h: 0.3, d: plaques([[-0.21, 0.3], [-0.07, 0.15], [0.07, 0.3], [0.21, 0.15]]) },
  V: { a: 0.3, h: 0.3, d: z => rond(0.3 * z) + trait([-0.3 * z, 0], [0.3 * z, 0]) }, Va: { a: 0.3, h: 0.3, source: true, d: z => rond(0.3 * z) + signe(-0.15 * z, 0, 0.06 * z, true) + trait([0.15 * z, -0.06 * z], [0.15 * z, 0.06 * z]) },
  I: { a: 0.3, h: 0.3, d: z => rond(0.3 * z) + trait([0, -0.3 * z], [0, 0.3 * z]) }, Ia: { a: 0.3, h: 0.3, d: z => rond(0.3 * z) + `\\draw[-{Stealth[length=5pt]}] ${P(-0.18 * z, 0)} -- ${P(0.18 * z, 0)};` },
  sV: { a: 0.3, h: 0.3, d: (z, t) => rond(0.3 * z) + `\\draw[rotate=${N(-t)}] ${P(-0.17 * z, 0)} sin ${P(-0.085 * z, 0.1 * z)} cos (0,0) sin ${P(0.085 * z, -0.1 * z)} cos ${P(0.17 * z, 0)};` },
  cV: { a: 0.32, h: 0.32, d: z => `\\draw ${ligne([[-0.32 * z, 0], [0, 0.32 * z], [0.32 * z, 0], [0, -0.32 * z]])} -- cycle;` + signe(-0.15 * z, 0, 0.055 * z, true) + trait([0.15 * z, -0.055 * z], [0.15 * z, 0.055 * z]) }, cI: { a: 0.32, h: 0.32, d: z => `\\draw ${ligne([[-0.32 * z, 0], [0, 0.32 * z], [0.32 * z, 0], [0, -0.32 * z]])} -- cycle;\\draw[-{Stealth[length=5pt]}] ${P(-0.17 * z, 0)} -- ${P(0.17 * z, 0)};` },
  D: { a: 0.18, h: 0.21, d: z => triangle(z) }, Dp: { a: 0.18, h: 0.21, d: z => triangle(z, true) }, zD: { a: 0.18, h: 0.21, d: z => triangle(z) + trait([0.18 * z, 0.21 * z], [0.1 * z, 0.21 * z]) + trait([0.18 * z, -0.21 * z], [0.26 * z, -0.21 * z]) }, led: { a: 0.18, h: 0.44, d: z => triangle(z) + fleches(z, false) }, pD: { a: 0.18, h: 0.44, d: z => triangle(z) + fleches(z, true) },
  lampe: { a: 0.3, h: 0.3, d: z => { const c = 0.3 * z * Math.SQRT1_2; return rond(0.3 * z) + trait([-c, -c], [c, c]) + trait([-c, c], [c, -c]); } },
  ammeter: lettre('\\mathrm A'), voltmeter: lettre('\\mathrm V'), ohmmeter: lettre('\\Omega'), moteur: lettre('\\mathrm M'), mesure: { a: 0.3, h: 0.3, d: (z, t, O) => rond(0.3 * z) + `\\node[inner sep=0pt,rotate=${N(-t)}] at (0,0) {${O.t && O.t !== true ? O.t : ''}};` },
  ouvert: { a: 0.25, h: 0.24, d: z => trait([-0.25 * z, 0], [0.19 * z, 0.24 * z]) }, ferme: { a: 0.25, h: 0.1, d: z => trait([-0.25 * z, 0], [0.27 * z, 0.05 * z]) + trait([0.25 * z, 0], [0.25 * z, 0.1 * z]) },
  sefermant: { a: 0.25, h: 0.3, d: z => trait([-0.25 * z, 0], [0.19 * z, 0.24 * z]) + `\\draw[-{Stealth[length=4pt]},thin] ${P(0.02 * z, 0.32 * z)} to[bend left=30] ${P(0.14 * z, 0.02 * z)};` }, souvrant: { a: 0.25, h: 0.3, d: z => trait([-0.25 * z, 0], [0.19 * z, 0.24 * z]) + `\\draw[-{Stealth[length=4pt]},thin] ${P(0.14 * z, 0.02 * z)} to[bend right=30] ${P(0.02 * z, 0.32 * z)};` },
  poussoir: { a: 0.2, h: 0.3, d: z => trait([-0.2 * z, 0.12 * z], [0.2 * z, 0.12 * z]) + trait([0, 0.12 * z], [0, 0.3 * z]) + trait([-0.09 * z, 0.3 * z], [0.09 * z, 0.3 * z]) },
  fuse: { a: 0.3, h: 0.1, d: z => rect(0.3 * z, 0.1 * z) + trait([-0.3 * z, 0], [0.3 * z, 0]) }, pont: { a: 0.1, h: 0.1, d: z => `\\draw ${P(-0.1 * z, 0)} arc (180:0:${N(0.1 * z)});` },
};
const NOMS = {
  short: 'short wire', open: '', R: 'resistor,american resistor', generic: 'european resistor,tgeneric', vR: 'variable resistor,variable american resistor', vRe: 'variable european resistor', pR: 'potentiometer,american potentiometer', pRe: 'european potentiometer', phR: 'ldR,photoresistor,thermocouple', thR: 'thermistor,thRp,thRn,varistor',
  C: 'capacitor', cC: 'curved capacitor,pC,polar capacitor', eC: 'ecapacitor,electrolytic capacitor', vC: 'variable capacitor,capacitive sensor', L: 'inductor,american inductor,cute inductor,vL,variable inductor', Le: 'european inductor', battery1: 'battery 1', battery2: 'battery 2', battery: '',
  V: 'voltage source,european voltage source,vsource', Va: 'american voltage source,vsourceAM', I: 'current source,european current source,isource', Ia: 'american current source,isourceAM', sV: 'sinusoidal voltage source,vsourcesin,sI,sinusoidal current source', cV: 'controlled voltage source,cisourceAM,american controlled voltage source,cvsource', cI: 'controlled current source,american controlled current source,cisource',
  D: 'diode,empty diode,Do,sD,schottky diode,tD,stroke diode,D-', Dp: 'D*,full diode', zD: 'zzD,zener diode,empty Zener diode,zDo', led: 'leD,leDo,leD*,empty led,full led', pD: 'photodiode,pDo,empty photodiode,photoD', lampe: 'lamp,bulb,mic', ammeter: 'smeter', voltmeter: '', ohmmeter: '', moteur: 'elmech,motor', mesure: 'rmeter,rmeterwa,qvprobe,vsourceN,square voltage source,oscope',
  ouvert: 'nos,normal open switch,ncos,spst,switch,cspst', ferme: 'ncs,normal closed switch,nccs', sefermant: 'closing switch', souvrant: 'opening switch,ospst', poussoir: 'push button,normally open push button,nopb,normally closed push button,ncpb', fuse: 'afuse,asymmetric fuse', pont: 'crossing,xing,kinky cross,plain crossing',
};
const PAR_NOM = new Map(); for (const k in NOMS) { PAR_NOM.set(k, k); for (const n of NOMS[k].split(',')) if (n) PAR_NOM.set(n, k); }
const EUROPE = { R: 'generic', vR: 'vRe', pR: 'pRe', L: 'Le' }, AMERIQUE = { V: 'Va', I: 'Ia' };
const reglages = env => env.lire('§circuit') || { z: 1.4, ep: 1.6, tension: 'e', source: 'e', resistance: 'a', bobine: 'a', t: {} };
/* Largeur et hauteur d'un dipôle chez circuitikz, en fraction de bipoles/length : \ctikzset{bipoles/diode/height=.3} les change. */
const TAILLES = { resistor: ['R,vR,pR', 0.8, 0.3], generic: ['generic,vRe,pRe,phR,thR', 0.8, 0.3], capacitor: ['C,cC,vC', 0.2, 0.6], ecapacitor: ['eC', 0.2, 0.6], battery: ['battery', 0.4, 0.6], battery1: ['battery1', 0.3, 0.6], battery2: ['battery2', 0.3, 0.6], diode: ['D,Dp,zD,led,pD', 0.4, 0.5], vsourceam: ['Va', 0.6, 0.6], vsource: ['V', 0.6, 0.6], isourceam: ['Ia', 0.6, 0.6], isource: ['I', 0.6, 0.6], americaninductor: ['L', 0.8, 0.3], cuteinductor: ['L', 0.6, 0.3], fuse: ['fuse', 0.5, 0.25] };
const CLASSE = new Map(); for (const [k, [G, w, h]] of Object.entries(TAILLES)) for (const g of G.split(',')) CLASSE.set(g, [...(CLASSE.get(g) || []), [k, w, h]]);
const facteurs = (genre, T) => { let [x, y] = [1, 1]; for (const [k, w, h] of CLASSE.get(genre) || []) { const t = T?.[k]; if (t?.width) x = t.width / w; if (t?.height) y = t.height / h; } return [x, y]; };
/** \ctikzset{…}, « american voltages », « european resistors » : le goût de l'auteur. */
export function regleCircuit(it, env, k, x) {
  const R = { ...reglages(env) }; let m;
  if (k === 'bipoles/length') R.z = compile(x)(env); else if (k === 'bipoles/thickness') R.ep = Math.max(0.6, 0.8 * compile(x)(env));
  else if ((m = /^(american|european|cute)s?\s*(voltage|current|resistor|inductor|port)?s?$/.exec(k)) || (m = /^(voltage|current|resistor|inductor)s?$/.exec(k) && /american|european/.test(x) ? [0, x.trim(), k.replace(/s$/, '')] : null)) {
    const g = m[1][0] === 'e' ? 'e' : 'a', q = m[2]; if (!q || q === 'voltage') R.tension = R.source = g; if (!q || q === 'resistor') R.resistance = g; if (!q || q === 'inductor') R.bobine = g; if (q === 'current') R.courant = g;
  } else if ((m = /^(?:bipoles|quadpoles|tripoles)\/([\w ]+)\/(width|height)(?:\/\.initial)?$/.exec(k))) { const c = m[1].toLowerCase(); R.t = { ...R.t, [c]: { ...R.t?.[c], [m[2]]: compile(x)(env) } };
  } else if ((m = /^inductors\/(coils|width)$/.exec(k))) R.t = { ...R.t, bobine: { ...R.t?.bobine, [m[1]]: compile(x)(env) } };
  else if ((m = /^transformer (L[12])\/\.style$/.exec(k))) { const q = {}; for (const [a, b] of options(x)) { const n = /^inductors\/(coils|width)$/.exec(a); if (n) q[n[1]] = compile(b)(env); } R.t = { ...R.t, [m[1]]: q }; }
  else return false;
  it.ecrisVar(env, '§circuit', R); return true;
}
const UNITE = { ohm: '\\Omega', volt: '\\mathrm V', ampere: '\\mathrm A', farad: '\\mathrm F', henry: '\\mathrm H', watt: '\\mathrm W', hertz: '\\mathrm{Hz}', second: '\\mathrm s', kilo: '\\mathrm k', milli: '\\mathrm m', micro: '\\mu', nano: '\\mathrm n', pico: '\\mathrm p', mega: '\\mathrm M', V: '\\mathrm V', A: '\\mathrm A' };
/* « 10<\kilo\ohm> » → 10 kΩ */
const mot = x => { const m = /^([\s\S]*?)<\s*((?:\\[A-Za-z]+\s*)+)>$/.exec(x.trim()); return m ? `$${m[1].replace('.', '{,}').replace(/\$/g, '')}\\,${m[2].trim().split('\\').filter(Boolean).map(u => UNITE[u.trim()] || `\\mathrm{${u.trim()}}`).join('')}$` : x; };

/* Un style qui cache un dipôle, « lampe/.style={R,l=$R$,thick} », est remplacé par son contenu. */
function deplies(brut, env, it, prof = 0) {
  return options(brut).flatMap(([k, x]) => {
    const n = (k.includes('\\') ? it.subst(k, env) : k).trim(), st = prof < 6 ? env.lire('/' + n) : undefined;
    if (typeof st !== 'string' || PAR_NOM.has(n)) return [[k, x]];
    const L = deplies(st.replace(/#1/g, x === true ? '' : x), env, it, prof + 1); return L.some(([q]) => PAR_NOM.has(q.replace(/\s+/g, ' '))) ? L : [[k, x]];
  });
}
/** Le dipôle décrit par les options d'un « to », ou null. */
export function dipole(brut, env, it) {
  const O = {}; let genre = null, bornes = null, m;
  for (let [k0, x] of deplies(brut, env, it)) {
    if (k0.includes('\\')) k0 = it.subst(k0, env);
    const k = k0.replace(/\s+/g, ' '), g = env.lire('/' + k) === undefined ? PAR_NOM.get(k) : undefined;
    if (g && !genre) { genre = g; if (x !== true) O.l = O.l || x; continue; }
    if (x === true && (m = /^([*od]?)-([*od]?)$/.exec(k)) && (m[1] || m[2])) { bornes = [m[1], m[2]]; continue; }
    O[k] = x;
  }
  if (!genre) { if (!bornes) return null; genre = 'short'; }
  let R = reglages(env); if (O['bipoles/length']) R = { ...R, z: compile(it.subst(O['bipoles/length'], env))(env) }; if (R.resistance === 'e' || (genre === 'L' && R.bobine === 'e')) genre = EUROPE[genre] && (genre !== 'L' || R.bobine === 'e') ? EUROPE[genre] : genre; if (R.source === 'a') genre = AMERIQUE[genre] || genre;
  const [fx, fy] = facteurs(genre, R.t), D = DIPOLES[genre]; return { genre, D: fx === 1 && fy === 1 ? D : { ...D, a: D.a * fx, h: D.h * fy, fx, fy }, O, bornes, R };
}
const RESTE = /^(?:l|a|v|i|f|t)[_^<>]*$|^(?:name|invert|mirror|bipole nodes|label distance|voltage shift|n|bipoles\/.*|label.*|annotation.*|siunitx)$/;
/** Dessine le dipôle entre A et B (cm). Renvoie la demi-longueur occupée sur le fil. */
export function demiDipole({ D, R }, A, B) { const L = dist(A, B); return Math.min(D.a * R.z, 0.46 * L); }
const place = (D, R, A, B) => { const L = dist(A, B) || 1e-9, u = [(B[0] - A[0]) / L, (B[1] - A[1]) / L], n = [-u[1], u[0]], a = demiDipole({ D, R }, A, B), z = D.a ? a / D.a : R.z, M = [(A[0] + B[0]) / 2, (A[1] + B[1]) / 2]; return { L, u, n, a, z, M, t: Math.atan2(u[1], u[0]) / DEG, h: D.h * z, en: (x, y) => [M[0] + x * u[0] + y * n[0], M[1] + x * u[1] + y * n[1]] }; };
const VOLT = /^v([_^<>]*)$/, cotesTension = (m, D, g) => { const c = m[1].includes('^') ? 1 : -1, s = m[1].includes('<') ? -1 : 1, w = D.ouvert ? Math.max(0.2, 0.36 * g.L) : g.a + 0.16, d = D.ouvert ? 0 : g.h + 0.12; return { c, s, w, d, nom: d + (D.ouvert ? 0.03 : 0.12 + 0.12 * w) }; };
const cote = (c, n) => Math.round(Math.atan2(-c * n[1], -c * n[0]) / DEG);
/** Un dipôle nommé se retrouve plus loin : ses bornes, et sa tension (X-Vfrom), (X-Vto), (X-Vlab). */
export function nommeDipole(it, { D, O, R }, A, B, env) {
  if (!O.name || O.name === true) return; const g = place(D, R, A, B), { a, h, z, t, M, en } = g, nom = it.subst(O.name, env).trim(), k = Object.keys(O).find(k => VOLT.test(k));
  it.ecrisPoint(nom, { p: M, b: { w: 2 * a * it.k, h: 2 * h * it.k, f: 'rectangle', rot: t, ancres: { left: [-a, 0], right: [a, 0], ...(D.borne ? { wiper: [0, D.borne[1] * z] } : {}) } } });
  if (k) { const q = cotesTension(VOLT.exec(k), D, g), P = (n, p, x) => it.ecrisPoint(`${nom}-${n}`, { p, b: null, ...x }); P('Vfrom', en(-q.w * q.s, q.c * q.d)); P('Vto', en(q.w * q.s, q.c * q.d)); P('Vlab', en(0, q.c * q.nom), { cote: cote(q.c, g.n) }); }
}
export function dessineDipole(it, { D, O, bornes, R, genre }, A, B, e, env) {
  const g = place(D, R, A, B), { L, u, n, a, z, M, t, h, en } = g;
  const autres = Object.entries(O).filter(([k]) => !RESTE.test(k)).map(([k, x]) => (x === true ? k : `${k}={${x}}`)).join(','), f = it.applique(autres, { ...e, n: {}, m: ID, x: [1, 0], y: [0, 1], s: { ...e.s, trait: null, fond: null, motif: null, g1: null, g2: null, fl: null, rc: 0 } }, env), ep = f.s.ep * R.ep;
  const code = [];
  if (D.d) code.push(`\\begin{scope}[shift={${P(...M)}},rotate=${N(t)}${'invert' in O ? ',xscale=-1' : ''}${'mirror' in O ? ',yscale=-1' : ''}${D.fx ? `,xscale=${N(D.fx)},yscale=${N(D.fy)}` : ''},line width=${N(ep)}pt]${D.d(z, t + ('invert' in O ? 180 : 0), O)}\\end{scope}`);
  /* un mot reste droit : il s'écarte du fil du côté demandé */
  const pose = (x, d, c, tx, o = '') => { const p = en(x, c * d); code.push(`\\node[inner sep=1.5pt,anchor=${cote(c, n)}${o}] at ${P(...p)} {${mot(tx)}};`); };
  let haut = h + 0.06, bas = h + 0.06;
  for (const [k, x] of Object.entries(O)) {
    let m;
    if (x === true || !x) continue;
    if ((m = VOLT.exec(k))) {
      const { c, s, w, d, nom } = cotesTension(m, D, g);
      if (R.tension === 'a') { const y = c * (D.ouvert ? 0 : h + 0.14); for (const [q, plus] of [[-w * s, true], [w * s, false]]) { const p = en(D.ouvert ? q * 1.1 : q, y); code.push(`\\begin{scope}[shift={${P(...p)}}]${signe(0, 0, 0.07, plus)}\\end{scope}`); } pose(0, D.ouvert ? 0 : h + 0.1, c, x, D.ouvert ? ',anchor=center' : ''); } else {
        const p = en(-w * s, c * d), q = en(w * s, c * d); code.push(`\\draw[-{Stealth[length=4.5pt]}] ${P(...p)} to[bend ${c * s > 0 ? 'left' : 'right'}=${D.ouvert ? 0 : 18}] ${P(...q)};`); pose(0, nom, c, x);
      }
      if (c > 0) haut = d + 0.45; else bas = d + 0.45;
    } else if ((m = /^i([_^<>]*)$/.exec(k))) {
      const avant = /^[<>]/.test(m[1]) && m[1].length > 1, s = m[1].includes('<') ? -1 : 1, c = m[1].includes('_') ? -1 : 1, l = L / 2 - a, w = (a ? (avant ? -1 : 1) * (a + l / 2) : 0) + 0.07 * s, p = en(w, 0), q = en(w - 0.17 * s, 0);
      code.push(`\\draw[-{Stealth[length=5.5pt]}] ${P(...q)} -- ${P(...p)};`); pose(w - 0.07 * s, 0.1, c, x);
    }
  }
  for (const [k, x] of Object.entries(O)) { const m = /^(l|a)([_^]?)$/.exec(k); if (m && x !== true && x) { const c = m[2] ? (m[2] === '^' ? 1 : -1) : m[1] === 'l' ? 1 : -1; pose(0, c > 0 ? haut : bas, c, x); } }
  if (bornes) [A, B].forEach((p, i) => { if (bornes[i]) code.push(`\\draw[${bornes[i] === 'o' ? 'fill=white' : 'fill'},line width=0.5pt] ${P(...p)} circle (${bornes[i] === 'o' ? 0.065 : 0.055});`); });
  it.bloc(suite(code.join('\n')), f, env.enfant());
}

/* ---------- symboles posés comme des nœuds : tracé, bornes, encombrement (cm) ---------- */
const terre = [[0.28, -0.35], [0.18, -0.43], [0.08, -0.51]].map(([w, y]) => trait([-w, y], [w, y])).join('');
const transistor = (o, grille) => ({ w: 0.84, h: 1.54, A: { B: [-0.84, 0], G: [-0.84, 0], C: [0, 0.77], D: [0, 0.77], E: [0, -0.77], S: [0, -0.77], collector: [0, 0.77], emitter: [0, -0.77], base: [-0.84, 0], gate: [-0.84, 0], drain: [0, 0.77], source: [0, -0.77] },
  d: trait([-0.84, 0], [grille ? -0.46 : -0.36, 0]) + (grille ? trait([-0.46, -0.24], [-0.46, 0.24]) : '') + `\\draw[very thick] (-0.36,-0.3) -- (-0.36,0.3);` + trait([-0.36, 0.14], [0, 0.4], [0, 0.77]) + (o === 'n' ? `\\draw[-{Stealth[length=5pt]}] (-0.36,-0.14) -- (0,-0.4);` + trait([0, -0.4], [0, -0.77]) : `\\draw[-{Stealth[length=5pt]}] (0,-0.4) -- (-0.36,-0.14);` + trait([0, -0.4], [0, -0.77])) });
const porte = (corps, non, n = 2) => { const E = n === 1 ? [0] : Array.from({ length: n }, (_, i) => 0.28 - (0.56 * i) / (n - 1)), x = non ? 0.52 : 0.4; return { w: 1.7, h: 0.9, texte: [-0.05, 0], A: { out: [0.85, 0], ...Object.fromEntries(E.map((y, i) => [`in ${i + 1}`, [-0.85, y]])), ...(n === 1 ? { in: [-0.85, 0] } : {}) }, d: corps + (non ? '\\draw (0.46,0) circle (0.06);' : '') + E.map(y => trait([-0.85, y], [corps.includes('controls') ? -0.41 : -0.5, y])).join('') + trait([x, 0], [0.85, 0]) }; };
const ET = '\\draw (-0.5,-0.45) -- (-0.05,-0.45) arc (-90:90:0.45) -- (-0.5,0.45) -- cycle;', OU = '\\draw (-0.52,-0.45) .. controls (-0.1,-0.45) and (0.15,-0.4) .. (0.4,0) .. controls (0.15,0.4) and (-0.1,0.45) .. (-0.52,0.45) .. controls (-0.36,0.2) and (-0.36,-0.2) .. (-0.52,-0.45);', TRI = '\\draw (-0.5,-0.42) -- (0.4,0) -- (-0.5,0.42) -- cycle;';
const ampli = haut => { const s = haut ? -1 : 1; return { w: 2.38, h: 1.96, texte: [-0.15, 0], A: { '-': [-1.19, 0.49 * s], '+': [-1.19, -0.49 * s], out: [1.19, 0], up: [0, 0.49], down: [0, -0.49] }, d: '\\draw (-0.85,-0.98) -- (-0.85,0.98) -- (0.85,0) -- cycle;' + trait([-1.19, 0.49], [-0.85, 0.49]) + trait([-1.19, -0.49], [-0.85, -0.49]) + trait([0.85, 0], [1.19, 0]) + signe(-0.64, 0.49 * s, 0.09, false) + signe(-0.64, -0.49 * s, 0.09, true) }; };
/* Deux bobines face à face. A1, A2 : bornes du primaire ; B1, B2 : du secondaire ; (T-L2.midtap) : le milieu d'une bobine. */
const transformateur = (cle, noyau) => R => {
  const T = R.t || {}, w = 1.4 * (T[cle]?.width ?? 1.5), h = 1.4 * (T[cle]?.height ?? 1.5), x = 0.2 * w, sous = {}, A = {}; let d = noyau ? trait([-0.05, -0.36 * h], [-0.05, 0.36 * h]) + trait([0.05, -0.36 * h], [0.05, 0.36 * h]) : '';
  for (const [s, L, a, b] of [[-1, 'L1', 'A1', 'A2'], [1, 'L2', 'B1', 'B2']]) {
    const q = { ...T.bobine, ...T[L] }, n = Math.max(2, Math.round(q.coils ?? 4)), l = Math.min(0.46 * h, 0.7 * (q.width ?? 0.8)), r = l / n, X = s * x;
    A[a] = [s * w / 2, h / 2]; A[b] = [s * w / 2, -h / 2]; sous[L] = { p: [X, 0], w: 2 * r, h: 2 * l, A: { midtap: [n % 2 ? -s * r : 0, 0], a: [0, l], b: [0, -l] } };
    d += trait(A[a], [X, h / 2], [X, l]) + trait(A[b], [X, -h / 2], [X, -l]) + `\\draw ${P(X, l)}${` arc (90:${s > 0 ? 270 : -90}:${N(r)})`.repeat(n)};`;
  }
  return { w, h, A, sous, d };
};
const jfet = p => { const S = transistor('n'), f = p ? `\\draw[-{Stealth[length=5pt]}] (-0.36,0) -- (-0.68,0);` : `\\draw[-{Stealth[length=5pt]}] (-0.7,0) -- (-0.36,0);`; return { ...S, d: trait([-0.84, 0], [-0.36, 0]) + f + `\\draw[very thick] (-0.36,-0.32) -- (-0.36,0.32);` + trait([-0.36, 0.2], [0, 0.2], [0, 0.77]) + trait([-0.36, -0.2], [0, -0.2], [0, -0.77]) }; };
export const SYMBOLES = {
  transformer: transformateur('transformer', false), 'transformer core': transformateur('transformer core', true), njfet: jfet(false), pjfet: jfet(true),
  antenna: { w: 0.5, h: 1.1, haut: true, A: { south: [0, 0], bottom: [0, 0] }, d: trait([0, 0], [0, 1]) + trait([0, 0.55], [-0.28, 1]) + trait([0, 0.55], [0.28, 1]) },
  ground: { w: 0.56, h: 0.5, haut: true, A: {}, d: trait([0, 0], [0, -0.35]) + terre }, rground: { w: 0.56, h: 0.3, haut: true, A: {}, d: trait([0, 0], [0, -0.28]) + '\\draw[very thick] (-0.26,-0.28) -- (0.26,-0.28);' }, sground: { w: 0.5, h: 0.5, haut: true, A: {}, d: trait([0, 0], [0, -0.28]) + '\\draw (-0.24,-0.28) -- (0.24,-0.28) -- (0,-0.52) -- cycle;' }, cground: { w: 0.56, h: 0.4, haut: true, A: {}, d: trait([0, 0], [0, -0.28], [-0.26, -0.28]) + trait([0, -0.28], [0.26, -0.28]) + [-0.26, 0, 0.26].map(x => trait([x, -0.28], [x - 0.12, -0.45])).join('') },
  circ: { w: 0.11, h: 0.11, A: {}, d: '\\draw[fill] (0,0) circle (0.055);' }, ocirc: { w: 0.13, h: 0.13, A: {}, d: '\\draw[fill=white] (0,0) circle (0.065);' }, vcc: { w: 0.3, h: 0.4, A: {}, texte: [0, 0.6], d: '\\draw[-{Stealth[length=5pt]}] (0,0) -- (0,0.4);' }, vee: { w: 0.3, h: 0.4, A: {}, texte: [0, -0.6], d: '\\draw[-{Stealth[length=5pt]}] (0,0) -- (0,-0.4);' },
  /* l'inverseur : une entrée, deux sorties ; le bras touche la première */
  spdt: { w: 0.7, h: 0.7, A: { in: [-0.35, 0], 'out 1': [0.35, 0.28], 'out 2': [0.35, -0.28] }, d: trait([-0.35, 0], [-0.2, 0]) + trait([-0.2, 0], [0.19, 0.25]) + trait([0.2, 0.28], [0.35, 0.28]) + trait([0.2, -0.28], [0.35, -0.28]) + [[-0.2, 0], [0.2, 0.28], [0.2, -0.28]].map(p => `\\draw[fill=white,line width=0.5pt] ${P(...p)} circle (0.05);`).join('') },
  'op amp': ampli(false), 'op amp§haut': ampli(true), npn: transistor('n'), pnp: transistor('p'), nigbt: transistor('n', true), pigbt: transistor('p', true), nmos: transistor('n', true), pmos: transistor('p', true),
  'and port': porte(ET), 'nand port': porte(ET, true), 'or port': porte(OU), 'nor port': porte(OU, true), 'xor port': porte(OU + '\\draw (-0.62,-0.45) .. controls (-0.46,-0.2) and (-0.46,0.2) .. (-0.62,0.45);'), 'xnor port': porte(OU + '\\draw (-0.62,-0.45) .. controls (-0.46,-0.2) and (-0.46,0.2) .. (-0.62,0.45);', true), 'not port': porte(TRI, true, 1), 'buffer port': porte(TRI, false, 1),
};
for (const [k, v] of Object.entries({ tlground: 'rground', nfet: 'nmos', pfet: 'pmos', nigfete: 'nmos', pigfete: 'pmos', nmosd: 'nmos', pmosd: 'pmos', buffer: 'buffer port' })) SYMBOLES[k] = SYMBOLES[v];
/** Un symbole posé en p (cm) par la borne demandée. Renvoie sa pose, bornes comprises. */
export const formeSymbole = (n, env, it) => { const S = SYMBOLES[n.symbole === 'op amp' && n.entreeHaute ? 'op amp§haut' : n.symbole]; return typeof S === 'function' ? S(reglages(env), n, env, it) : S; };
export function symbole(it, N0, env) {
  const { f, tx } = N0, n = f.n, S = formeSymbole(n, env, it);
  const z = n.ech || 1, r = n.rot || 0, c = Math.cos(r * DEG), s = Math.sin(r * DEG), [mx, my] = n.miroir || [1, 1], vers = v => [z * (c * v[0] * mx - s * v[1] * my), z * (s * v[0] * mx + c * v[1] * my)];
  let p = [N0.p[0] + (n.dec?.[0] || 0), N0.p[1] + (n.dec?.[1] || 0)];
  const b = { w: S.w * z * it.k, h: S.h * z * it.k, f: 'rectangle', rot: r, ancres: Object.fromEntries(Object.entries(S.A).map(([k, v]) => [k, vers(v)])), droites: true };
  if (n.anc && !S.haut) { const v = b.ancres[n.anc] || it.ancre({ p: [0, 0], b }, n.anc, env); p = [p[0] - v[0], p[1] - v[1]]; } else if (n.pos && !S.haut) { const u = { left: [-1, 0], right: [1, 0], above: [0, 1], below: [0, -1] }[n.pos] || [0, 0]; p = [p[0] + u[0] * S.w * z / 2, p[1] + u[1] * S.h * z / 2]; }
  const g = { ...f, n: {}, m: ID, x: [1, 0], y: [0, 1], s: { ...f.s, trait: null, fond: null, motif: null, g1: null, g2: null, fl: null, rc: 0 } };
  const t = S.texte ? (q => [p[0] + q[0], p[1] + q[1]])(vers(S.texte)) : null;
  it.bloc(suite(`\\begin{scope}[shift={${P(...p)}},rotate=${N(r)},xscale=${N(z * mx)},yscale=${N(z * my)},line width=${N(f.s.ep * reglages(env).ep * 0.85)}pt]${S.d}\\end{scope}` + (tx && t ? `\\node[inner sep=0pt] at ${P(...t)} {${tx}};` : '')), g, env.enfant());
  if (tx && !t) it.bloc(suite(`\\node[${n.pos || 'above'}] at ${P(...p)} {${tx}};`), g, env.enfant());
  const pose = { p, b: { ...b, o: 0 } };
  if (S.sous) pose.sous = Object.fromEntries(Object.entries(S.sous).map(([k, q]) => { const c = vers(q.p); return [k, { p: [p[0] + c[0], p[1] + c[1]], b: { w: q.w * z * it.k, h: q.h * z * it.k, f: 'rectangle', rot: r, ancres: Object.fromEntries(Object.entries(q.A).map(([a, v]) => [a, vers(v)])), droites: true } }]; }));
  return pose;
}
