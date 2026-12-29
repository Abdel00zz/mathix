/* Groupes finis et treillis : ici, seulement les noms et le dessin. Le cœur Rust (groupes.rs) donne la
   table, les sous-groupes et leurs générateurs, les classes et la place des points d'un graphe de Cayley ; rangement.rs place un treillis sans croisement inutile. Le dessin sort en TikZ
   ordinaire. Groupes : Z12, D4 (8 éléments), S3, S4, A4, A5, Q8, V4, et les produits comme Z2xZ4. */
import { ErreurTikz } from './expression.js';
import { coupe, nu } from './lecture.js';
import { N, monte, etape } from './outils-schemas.js';
import { cayleyRust, coeurPret, groupeRust, partageRust, rangementRust } from './coeur.js';

const TEINTES = ['blue', 'orange', 'teal', 'violet', 'red', 'olive', 'cyan', 'magenta'];
const teinte = i => TEINTES[i % TEINTES.length];

/* ---------- noms ---------- */
const permutations = n => { const R = [], va = (p, r) => { if (!r.length) R.push(p); r.forEach((x, i) => va([...p, x], [...r.slice(0, i), ...r.slice(i + 1)])); }; va([], Array.from({ length: n }, (_, i) => i)); return R; };
const paire = p => p.reduce((s, x, i) => s + p.slice(i).filter(y => y < x).length, 0) % 2 === 0;
const cycles = p => { const vus = new Set(), C = []; p.forEach((_, i) => { const c = []; for (let j = i; !vus.has(j); j = p[j]) { vus.add(j); c.push(j + 1); } if (c.length > 1) C.push(`(${c.join('\\,')})`); }); return C.join('') || 'e'; };
const puissance = (a, k) => (k === 0 ? '' : k === 1 ? a : `${a}^{${k}}`);
const LETTRES = { Z: 0, C: 0, D: 1, S: 2, A: 3, Q: 4 };
/** Écriture de chaque élément d'un facteur, dans l'ordre du cœur. */
function ecritures(genre, n) {
  if (genre === 0) return Array.from({ length: n }, (_, k) => String(k));
  if (genre === 1) return Array.from({ length: 2 * n }, (_, x) => (puissance('r', x % n) + (x >= n ? 's' : '') || 'e'));
  if (genre === 4) return n === 8 ? ['1', 'i', '-1', '-i', 'j', 'k', '-j', '-k'] : Array.from({ length: n }, (_, x) => puissance('a', x % (n / 2)) + (x >= n / 2 ? 'b' : '') || 'e');
  return permutations(n).filter(p => genre === 2 || paire(p)).map(cycles);
}
const cyclique = n => (n === 1 ? '\\{e\\}' : `\\mathbb{Z}/${n}\\mathbb{Z}`);
/** Type d'un sous-groupe, écrit court : C_n est cyclique d'ordre n. */
function nomType([g, ...q]) {
  if (g === 0) return q.join() === '2,2' ? 'V_4' : q.map(n => `C_{${n}}`).join('\\times ');
  return g === 9 ? `\\text{ordre }${q[0]}` : `${'?DSAQ'[g]}_{${q[0]}}`;
}

const connus = new Map();
/** Un groupe par son nom, avec sa table et ses sous-groupes. */
export function groupe(brut) {
  const nom = nu(brut).trim(); let G = connus.get(nom); if (G) return G;
  const F = nom.split(/\s*(?:x|\*|\\times)\s*/).flatMap(f => {
    const m = /^([ZCDSAQV])_?\{?(\d+)\}?$/.exec(f); if (!m) throw new ErreurTikz(`Groupe inconnu : « ${f} ». Exemples : Z12, D4, S3, A4, Q8, Z2xZ4.`);
    return m[1] === 'V' ? [[0, 2], [0, 2]] : [[LETTRES[m[1]], +m[2]]];
  });
  const demande = [F.length, ...F.flat()], r = groupeRust(demande);
  if (!r) return null;
  let i = 1; const n = r[0], lis = k => Array.from(r.subarray(i, (i += k))), t = lis(n * n), [centre, derive, ns] = lis(3), S = [];
  for (let k = 0; k < ns; k++) { const e = lis(lis(1)[0]), [distingue, classe, l] = lis(3); S.push({ e, distingue: !!distingue, classe, type: lis(l), generateurs: lis(lis(1)[0]) }); }
  const ecrit = F.map(f => ecritures(...f)), chiffres = x => F.map((_, j) => { const m = ecrit.slice(j + 1).reduce((p, l) => p * l.length, 1); return ecrit[j][Math.floor(x / m) % ecrit[j].length]; });
  const additif = F.every(f => f[0] === 0), noms = Array.from({ length: n }, (_, x) => (F.length === 1 ? chiffres(x)[0] : `(${chiffres(x).join(',')})`));
  G = { n, t, demande, centre, derive, S, noms, additif, fois: (a, b) => t[a * n + b], aretes: Array.from({ length: lis(1)[0] }, () => lis(2)),
    nom: nomFacteurs(nom, F) };
  if (connus.size > 30) connus.clear(); connus.set(nom, G); return G;
}
const nomFacteurs = (nom, F) => (nom === 'V4' ? 'V_4' : F.map(([g, n]) => (g === 0 ? cyclique(n) : `${'?DSAQ'[g]}_{${n}}`)).join('\\times '));
const sansMise = t => t.replace(/[\\,{}\s$]/g, '');
function element(G, x, qui) { const k = G.noms.findIndex(m => sansMise(m) === sansMise(x)); if (k < 0) throw new ErreurTikz(`${qui} : « ${x.trim()} » n’est pas un élément du groupe`); return k; }
/** Générateurs d'un sous-groupe désigné par son rang, « centre », « derive » ou ses générateurs. */
function designe(G, x, qui) {
  const t = nu(x).trim(), H = t === 'centre' ? G.S[G.centre] : t === 'derive' ? G.S[G.derive] : /^\d+$/.test(t) && !G.additif ? G.S[+t - 1] : null;
  return H ? H.generateurs : coupe(t, ';').map(z => element(G, z, qui));
}
/** Classes à gauche gH, celle de l'élément neutre en premier. */
function partage(G, h) { const [k, d, n, ...e] = partageRust([...G.demande, h.length, ...h]); return { distingue: !!d, classes: Array.from({ length: n }, (_, i) => e.slice(i * k, (i + 1) * k)) }; }
/** Un seul sous-groupe par classe de conjugaison, avec leur nombre. */
function parClasses(G) {
  const C = [...new Set(G.S.map(H => H.classe))], rang = G.S.map(H => C.indexOf(H.classe)), A = new Map(G.aretes.map(([a, b]) => [`${rang[a]}-${rang[b]}`, [rang[a], rang[b]]]));
  return { ...G, S: C.map(c => { const L = G.S.filter(H => H.classe === c); return { ...L[0], nb: L.length, classe: -1 }; }), aretes: [...A.values()] };
}
function classes(G, H) { const vus = new Set(), C = []; for (let g = 0; g < G.n; g++) if (!vus.has(g)) { const c = H.e.map(h => G.fois(g, h)); c.forEach(x => vus.add(x)); C.push(c); } return C; }

/* ---------- treillis ---------- */
const facteurs = n => { let k = 0; for (let p = 2; n > 1; p++) while (n % p === 0) { n /= p; k++; } return k; };
/** L : [{ id, t, niveau, classe, style }], A : [{ a, b, t }] avec a sous b. */
function treillis(s, L, A) {
  const u = s.O.avance, sens = 'renverse' in s.O ? -1 : 1, large = L.map(z => s.largeur(z.t) + 13 * s.u), pas = s.opt('largeur', 0);
  const x = rangementRust([L.length, A.length, ...L.map(z => z.niveau ?? -1), ...L.map(z => z.classe ?? -1), ...large.map(l => (pas ? pas - 0.12 : l)), ...A.flatMap(z => [z.a, z.b])]);
  if (!x && coeurPret()) throw new ErreurTikz('\\hasse : les relations tournent en rond');
  if (x) L.forEach((z, i) => { z.niveau = x[L.length + i]; });
  else if (L[0].niveau === undefined) { L.forEach(z => { z.niveau = 0; }); for (let r = 0; r < L.length; r++) for (const { a, b } of A) L[b].niveau = Math.max(L[b].niveau, L[a].niveau + 1); }
  const dy = s.opt('hauteur', 1.25), rang = new Map(), nb = n => L.filter(z => z.niveau === n).length, R = [];
  const P = L.map((z, i) => { const k = rang.get(z.niveau) || 0; rang.set(z.niveau, k + 1); return [x ? x[i] : (k - (nb(z.niveau) - 1) / 2) * (pas || 1.4), sens * z.niveau * dy]; });
  if ('conjugues' in s.O) for (const c of new Set(L.map(z => z.classe))) {
    const I = L.map((z, i) => i).filter(i => L[i].classe === c); if (c === undefined || c < 0 || I.length < 2) continue;
    const g = Math.min(...I.map(i => P[i][0] - large[i] / 2)), d = Math.max(...I.map(i => P[i][0] + large[i] / 2)), y = P[I[0]][1], h = 13 * s.u;
    R.push(`\\filldraw[fill=orange!12,draw=orange!45,rounded corners=6pt${monte(u, L[I[0]].niveau)}] (${N(g)},${N(y - h)}) rectangle (${N(d)},${N(y + h)});`);
  }
  L.forEach((z, i) => R.push(`\\node[inner sep=3.4pt,rounded corners=4pt${z.style ? ',' + z.style : ''}${s.plus}${monte(u, z.niveau)}] (${z.id}) at (${N(P[i][0])},${N(P[i][1])}) {${z.t}};`));
  for (const z of A) R.push(`\\draw[${z.style || 'gray'}${u ? `,trace={${etape(u, L[z.a].niveau + 0.4)}}` : ''}] (${L[z.a].id}) -- (${L[z.b].id})${z.t && 'indices' in s.O ? ` node[midway,text=gray,fill=white,inner sep=1.4pt${monte(u, L[z.a].niveau + 0.6)}] {\\scriptsize $${z.t}$}` : ''};`);
  return R.join('\n');
}
const TREILLIS = ['renverse', 'largeur', 'hauteur', 'indices', 'avance', 'marque', 'conjugues'];
const marques = s => new Set(typeof s.O.marque === 'string' ? coupe(nu(s.O.marque), ',').map(z => z.trim()) : []);

/* ---------- commandes ---------- */
export const GROUPES = {
  /* \hasse[indices,marque={Q,L}]{Q/$\mathbb{Q}$,L/$L$,K/$K$}{Q-L/2,L-K/3} : un treillis écrit à la main, le plus petit en bas */
  hasse: { o: TREILLIS, f(s) {
    const L = coupe(s.arg(0), ',').map(z => coupe(z, '/')).map(([id, ...t]) => ({ id: id.trim(), t: t.length ? nu(t.join('/')) : `$${id.trim()}$` })), rang = new Map(L.map((z, i) => [z.id, i])), M = marques(s);
    if (L.length > 60) throw new ErreurTikz('\\hasse : 60 éléments au plus');
    const A = coupe(s.a[1] || '', ',').filter(z => z.trim()).map(z => { const [q, ...t] = coupe(z, '/'), [a, b] = coupe(q, '-').map(x => rang.get(x.trim())); if (a === undefined || b === undefined || a === b) throw new ErreurTikz(`\\hasse : relation illisible « ${z} »`); return { a, b, t: nu(t.join('/')) }; });
    L.forEach(z => { z.style = M.has(z.id) ? 'draw=blue,fill=blue!10,text=blue' : ''; });
    A.forEach(z => { z.style = M.has(L[z.a].id) && M.has(L[z.b].id) ? 'blue,thick' : ''; });
    return treillis(s, L, A);
  } },
  /* \sousgroupes[distingues,conjugues,etiquettes=type]{D4} : tous les sous-groupes, reliés par inclusion ; nœuds sg1, sg2… */
  sousgroupes: { o: [...TREILLIS, 'distingues', 'etiquettes', 'noms', 'classes'], f(s) {
    let G = groupe(s.arg(0)); if (!G) return coeurAbsent(s); if ('classes' in s.O) G = parClasses(G);
    if (G.S.length > 40) throw new ErreurTikz(`\\sousgroupes : ${G.S.length} sous-groupes, c’est trop pour une figure`);
    const M = marques(s), genre = s.txt('etiquettes', 'generateurs'), noms = typeof s.O.noms === 'string' ? coupe(nu(s.O.noms), ',').map(z => nu(z).trim()) : [], neutre = G.additif ? '\\{0\\}' : '\\{e\\}';
    const L = G.S.map((H, i) => {
      const k = H.e.length, t = k === 1 ? neutre : k === G.n ? G.nom : genre === 'type' ? nomType(H.type) : genre === 'ordre' ? String(k) : `\\langle ${H.generateurs.map(g => G.noms[g]).join(',\\,')}\\rangle`, vu = M.has(String(i + 1));
      return { id: `sg${i + 1}`, t: noms[i] || `$${H.nb > 1 ? `${H.nb}\\times ` : ''}${t}$`, niveau: facteurs(k), classe: H.classe, vu, style: vu ? 'draw=blue,fill=blue!14,text=blue,thick' : 'distingues' in s.O && H.distingue ? 'draw=blue!55,fill=blue!8' : '' };
    });
    return treillis(s, L, G.aretes.map(([a, b]) => ({ a, b, t: String(G.S[b].e.length / G.S[a].e.length), style: L[a].vu && L[b].vu ? 'blue,thick' : '' })));
  } },
  /* \tablegroupe[quotient=centre,avance=\a]{D4} : la table, une couleur par classe ; avance de 0 à 1 range les classes, de 1 à 2 les fond en un quotient */
  tablegroupe: { cases: true, o: ['quotient', 'cote', 'avance', 'sans etiquettes'], f(s) {
    const G = groupe(s.arg(0)); if (!G) return coeurAbsent(s); if (G.n > 24) throw new ErreurTikz('\\tablegroupe : 24 éléments au plus');
    const n = G.n, H = s.O.quotient ? partage(G, designe(G, s.txt('quotient'), '\\tablegroupe')) : null, C = H ? H.classes : [Array.from({ length: n }, (_, i) => i)], u = s.O.avance, de = [], pos = [], R = [];
    C.flat().forEach((g, i) => { pos[g] = i; de[g] = Math.floor(i / C[0].length); });
    const c = s.opt('cote', Math.max(0.42, Math.max(...G.noms.map(t => s.largeur(`$${t}$`))) + 7 * s.u)), ecrit = !('sans etiquettes' in s.O), petit = s.O.cote && c < 0.62 ? '\\scriptsize ' : '', h = C[0].length;
    // Le jeu entre les blocs s'ouvre en même temps que les classes se rangent.
    const jeu = H ? 0.1 : 0, fin = g => pos[g] * c + de[g] * jeu, x = g => (u ? `va(${N(g * c)},${N(fin(g))},adoucit(${u}))` : N(fin(g))), fondu = u ? `,opacity={1-${etape(u, 1)}}` : '', bloc = i => i * (h * c + jeu);
    const col = g => (H ? teinte(de[g]) : 'blue'), case_ = (a, b, st, k) => `\\fill[${st}] ({${b}},{-(${a})}) rectangle ++(${N(c * k)},${N(-c * k)});`;
    for (let a = 0; a < n; a++) R.push(case_(x(a), N(-c - 0.12), `${col(a)}!34`, 0.96), case_(N(-c - 0.12), x(a), `${col(a)}!34`, 0.96));
    for (let a = 0; a < n; a++) for (let b = 0; b < n; b++) R.push(case_(x(a), x(b), `${col(G.fois(a, b))}!${H ? 20 : 8}`, 0.96));
    const mot = (a, b, t, st = '') => `\\node[inner sep=0pt${st}${fondu}] at ({${b}+${N(c * 0.48)}},{-(${a})-${N(c * 0.48)}}) {${petit}$${t}$};`;
    if (ecrit) { for (let a = 0; a < n; a++) R.push(mot(x(a), N(-c - 0.12), G.noms[a]), mot(N(-c - 0.12), x(a), G.noms[a])); for (let a = 0; a < n; a++) for (let b = 0; b < n; b++) R.push(mot(x(a), x(b), G.noms[G.fois(a, b)], ',darkgray')); }
    if (H && H.distingue) {
      const v = u ? `,opacity={${etape(u, 1)}}` : ',opacity=0', w = h * c, q = i => `\\overline{${G.noms[C[i][0]]}}`;
      if (u) C.forEach((A, i) => { C.forEach((B, j) => { const p = de[G.fois(A[0], B[0])]; R.push(`\\fill[${teinte(p)}!34${v}] (${N(bloc(j))},${N(-bloc(i))}) rectangle ++(${N(w - 0.02)},${N(-w + 0.02)}); \\node[font=\\large${v}] at (${N(bloc(j) + w / 2)},${N(-bloc(i) - w / 2)}) {$${q(p)}$};`); }); for (const [a, b, l, m] of [[-c - 0.12, bloc(i), c, w], [bloc(i), -c - 0.12, w, c]]) R.push(`\\fill[${teinte(i)}!52${v}] (${N(a)},${N(-b)}) rectangle ++(${N(l - 0.02)},${N(-m + 0.02)}); \\node[${v.slice(1)}] at (${N(a + l / 2)},${N(-b - m / 2)}) {$${q(i)}$};`); });
    }
    return R.join('\n');
  } },
  /* \cayley[classes=centre,contracte=\a]{D4} : une flèche par générateur ; contracte de 0 à 1 fond chaque classe en un point */
  cayley: { o: ['generateurs', 'classes', 'contracte', 'rayon'], f(s) {
    const G = groupe(s.arg(0)); if (!G) return coeurAbsent(s); const n = G.n;
    if (n > 24) throw new ErreurTikz('\\cayley : 24 éléments au plus');
    const g = typeof s.O.generateurs === 'string' ? coupe(nu(s.O.generateurs), ';').map(z => element(G, z, '\\cayley')) : [], h = s.O.classes ? designe(G, s.txt('classes'), '\\cayley') : null;
    const q = Array.from(cayleyRust([...G.demande, g.length, ...g, ...(h ? [h.length, ...h] : [])])), r = s.opt('rayon', n > 8 ? 3 : 2.2), points = k => Array.from({ length: k }, () => q.splice(0, 2).map(x => x * r));
    const E = q.splice(0, q.shift()), P = points(n), but = points(q.shift()), H = h ? { distingue: !!q.shift() } : null, de = q;
    const u = H ? s.O.contracte : null, R = [], id = g => `mt-g${g}`;
    const xy = g => (u ? `({va(${N(P[g][0])},${N(but[de[g]][0])},adoucit(${u}))},{va(${N(P[g][1])},${N(but[de[g]][1])},adoucit(${u}))})` : `(${N(P[g][0])},${N(P[g][1])})`);
    // Une pastille s'allonge avec son nom : (1 2)(3 4) reste dedans.
    for (let g = 0; g < n; g++) { const t = H ? teinte(de[g]) : 'blue'; R.push(`\\node[draw=${t},fill=${t}!${H ? 26 : 10},rounded corners=8.4pt,inner xsep=4pt,inner ysep=2.5pt,minimum size=17pt${u ? `,text opacity={borne(1-2*(${u}))}` : ''}${s.plus}] (${id(g)}) at ${xy(g)} {\\scriptsize $${G.noms[g]}$};`); }
    R.push('\\begin{scope}[on background layer]');
    E.forEach((e, i) => { const seul = G.fois(e, e) === 0, st = `${['darkgray', 'gray', 'violet'][i % 3]},${i ? 'densely dashed,' : ''}semithick`;
      for (let g = 0; g < n; g++) { const h = G.fois(g, e); if (h === g || (seul && h < g)) continue; const dans = H && de[g] === de[h]; R.push(`\\draw[${st}${seul ? '' : ',->'}${dans && u ? `,opacity={borne(1-1.6*(${u}))}` : ''}] (${id(g)}) -- (${id(h)});`); } });
    R.push('\\end{scope}');
    if (u && H.distingue) but.forEach((c, i) => R.push(`\\node[inner sep=0pt,opacity={borne(2*(${u})-1)}] at (${c.map(N).join(',')}) {$\\overline{${G.noms[de.indexOf(i)]}}$};`));
    return R.join('\n');
  } },
};
/* Sans le cœur, un nom vaut mieux qu'une erreur : la figure reste lisible. */
const coeurAbsent = s => `\\node {$${nu(s.arg(0))}$};`;
