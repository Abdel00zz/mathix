/* Tuiles et cases, sans navigateur : le dessin par défaut, et la règle « une tuile par case ».
   Une tuile A retient le numéro de sa case dans \A (0 : en réserve). Une case K rend dans \K la valeur
   de la tuile posée, et dans \Kn son numéro (0 : case vide). */
import { ErreurTikz } from './expression.js';
import { nu } from './lecture.js';

const TAILLE = [1.2, 0.9];
/** Le jeu entre une case et sa tuile, en cm : la case se dessine à la taille de la tuile, qui la recouvre. */
export const JEU = 0.14;
const TRANCHE = 0.075; // l'épaisseur visible sous une tuile, en cm
const cm = x => `${+x.toFixed(3)}cm`;
/** Tailles en cm : une case sans taille prend celle de la précédente ; une tuile tient dans la première case, une prise a la sienne. */
export function tailles(D) {
  const suit = L => { let der = TAILLE; for (const c of L) { if (c.w === null) [c.w, c.h] = der; der = [c.w, c.h]; } };
  suit(D.cases); suit(D.saisies); if (D.relie) { suit(D.tuiles); return; }
  const [w, h] = D.cases.length ? [D.cases[0].w, D.cases[0].h] : TAILLE;
  for (const t of D.tuiles) if (t.w === null) { t.w = Math.max(0.3, w - JEU); t.h = Math.max(0.3, h - JEU); }
}
/** Une couleur par trait : on suit chacun des yeux, même quand ils se croisent. */
const TRAITS = ['blue', 'orange', 'violet', 'cyan', 'magenta', 'red'];
/** D'où part un trait et où il arrive : au bord de la prise et de la cible, l'un vers l'autre. */
export function ancres(D) {
  const M = L => [0, 1].map(i => L.reduce((s, z) => s + +(i ? z.y : z.x), 0) / L.length), a = M(D.tuiles), b = M(D.cases), h = Math.abs(b[0] - a[0]) >= Math.abs(b[1] - a[1]), s = Math.sign(h ? b[0] - a[0] : b[1] - a[1]) || 1;
  const bord = (z, u) => (h ? [+z.x + (u * z.w) / 2, +z.y] : [+z.x, +z.y + (u * z.h) / 2]); return { h, dep: D.tuiles.map(t => bord(t, s)), arr: D.cases.map(c => bord(c, -s)) };
}
/** Le code de l'auteur, suivi des cases, des tuiles, des traits et des réponses qu'il n'a pas dessinés lui-même. */
export function complete(code, D) {
  if (!D.cases.length && !D.saisies.length) return code;
  tailles(D);
  const net = code.replace(/(^|[^\\])%[^\n]*/g, '$1'), R = [], sien = (g, n) => new RegExp(`\\b${g}\\s*=\\s*\\{?\\s*\\\\?${n}\\b`).test(net);
  const boite = (w, h, j = JEU) => `rounded corners=6pt,inner sep=0pt,minimum width=${cm(Math.max(0.3, w - j))},minimum height=${cm(Math.max(0.3, h - j))}`;
  if (D.relie) {
    const { h, dep, arr } = ancres(D);
    for (const c of D.cases) if (!sien('cible', c.n)) R.push(c.nue ? `\\path[cible=${c.n}] ({${c.x}-${c.w / 2}},{${c.y}-${c.h / 2}}) rectangle ++(${c.w},${c.h});` : `\\node[cible=${c.n},draw=black!22!white,fill=white,line width=.9pt,${boite(c.w, c.h, 0)}] at (${c.x},${c.y}) {${c.texte || ''}};`);
    for (const t of D.tuiles) if (!sien('tuile', t.n)) R.push(`\\node[tuile=${t.n},draw=black!22!white,fill=white,line width=.9pt,${boite(t.w, t.h, 0)}] at (${t.x},${t.y}) {${t.texte}};`);
    for (const p of arr) R.push(`\\fill[black!28!white] (${p[0]},${p[1]}) circle (.075);`);
    D.tuiles.forEach((t, i) => {
      const [x, y] = dep[i], c = TRAITS[i % TRAITS.length], v = h ? `.45*(\\${t.n}x-(${x}))` : `.45*(\\${t.n}y-(${y}))`, u = s => (h ? [`{${s === 1 ? x : `\\${t.n}x`}${s === 1 ? '+' : '-'}${v}}`, s === 1 ? y : `\\${t.n}y`] : [s === 1 ? x : `\\${t.n}x`, `{${s === 1 ? y : `\\${t.n}y`}${s === 1 ? '+' : '-'}${v}}`]).join(',');
      R.push(`\\draw[${c},line width=2.4pt,line cap=round] (${x},${y}) .. controls (${u(1)}) and (${u(-1)}) .. (\\${t.n}x,\\${t.n}y);`, `\\fill[${c}] (${x},${y}) circle (.1) (\\${t.n}x,\\${t.n}y) circle (.1);`);
    });
  } else {
    for (const c of D.cases) if (!c.nue) R.push(`\\node[draw=blue!45!white,fill=blue!5!white,dash pattern=on 3.4pt off 2.6pt,line width=.9pt,${boite(c.w, c.h)}] at ({${c.x}},{${c.y}}) {};`);
    for (const t of D.tuiles) if (!sien('tuile', t.n)) {
      R.push(`\\node[fill=blue!34!white,tuile=${t.n},${boite(t.w, t.h, 0)}] at ({\\${t.n}x},{\\${t.n}y-${TRANCHE}}) {};`);
      R.push(`\\node[tuile=${t.n},draw=blue!34!white,fill=white,line width=.9pt,${boite(t.w, t.h, 0)}] at (\\${t.n}x,\\${t.n}y) {${t.texte}};`);
    }
  }
  for (const z of D.saisies) if (!sien('saisie', z.n)) R.push(`\\node[saisie=${z.n},draw=blue!45!white,fill=blue!5!white,line width=.9pt,${boite(z.w, z.h)}] at ({${z.x}},{${z.y}}) {$\\${z.n}latex$};`);
  if (!R.length) return code;
  const i = code.lastIndexOf('\\end{tikzpicture}');
  return i < 0 ? `${code}\n${R.join('\n')}` : `${code.slice(0, i)}\n${R.join('\n')}\n${code.slice(i)}`;
}
/** Où va chaque tuile si l'on pose n dans la case k (0 : la réserve). L'occupante prend la place laissée libre ; un trait, lui, s'efface.
    Plus de prises que de cibles : une même cible reçoit plusieurs traits. */
export function range(rangs, n, k, D = null) {
  const R = { ...rangs }, avant = D?.relie ? 0 : R[n] || 0;
  if (k && !D?.partage) for (const m in R) if (m !== n && R[m] === k) R[m] = avant;
  R[n] = k; return R;
}
/** Remet de l'ordre après une affectation libre : numéros entiers, une tuile par case. La dernière arrivée garde la place. */
export function ordonneRangs(D, rangs, avant) {
  const R = {}, pris = new Set(), N = D.cases.length;
  for (const t of D.tuiles) { const r = Math.round(+rangs[t.n]) || 0; R[t.n] = r > 0 && r <= N ? r : 0; }
  if (D.partage) return R;
  for (const neuve of [true, false]) for (const t of D.tuiles) {
    const r = R[t.n]; if (!r || (r !== avant?.[t.n]) !== neuve) continue;
    if (pris.has(r)) R[t.n] = 0; else pris.add(r);
  }
  return R;
}
/** La case visée par une tuile dont le centre est en p : la plus proche de celles qu'elle recouvre ; 0 sinon. */
export function caseSous(cases, t, p, ey = 1) {
  let k = 0, d = Infinity;
  cases.forEach((c, i) => {
    const x = Math.abs(p[0] - c.p[0]), y = Math.abs(p[1] - c.p[1]) * ey, e = Math.hypot(x, y);
    if ((t.lien ? x < 0.5 * c.w + 0.2 && y < 0.5 * c.h + 0.2 : x < 0.4 * (c.w + t.w) && y < 0.4 * (c.h + t.h)) && e < d) { d = e; k = i + 1; }
  });
  return k;
}
/** Valeurs d'un « touche … fois n », écrites comme un tableau de TikZ : \p[0], \p[1]… */
export const tableau = L => `{${L.join(',')}}`;
export const lisTableau = s => nu(String(s)).split(',').map(x => +x || 0);
/** La déclaration d'un objet dessiné avec `touche=` ou `tuile=` ; sinon, l'auteur lit la ligne fautive. */
export function declaration(D, q) {
  const faute = m => { throw Object.assign(new ErreurTikz(m), { ligne: q.ligne }); };
  if (q.genre === 'saisie') return D.saisies.find(z => z.n === q.n) || faute(`saisie=${q.n} : ajoutez « %! saisie ${q.n} = (0,0) ».`);
  if (q.genre === 'cible') return D.cases.find(c => c.lien && c.n === q.n) || faute(`cible=${q.n} : ajoutez « %! cible ${q.n} = (0,0) {texte} ».`);
  if (q.genre === 'tuile') return D.tuiles.find(t => t.n === q.n) || faute(`tuile=${q.n} : ajoutez « %! tuile ${q.n} = (0,0) {texte} ».`);
  const T = D.touches.find(x => x.n === q.n) || faute(`touche=${q.n} : ajoutez « %! touche ${q.n} = 0 {texte} ».`);
  if (T.fois && !(q.i >= 0 && q.i < T.fois)) faute(`touche={${q.n}:…} : le numéro va de 0 à ${T.fois - 1}.`);
  if (q.i !== null && !T.fois && !(q.i >= 0)) faute(`touche={${q.n}:…} : écrivez un nombre après les deux points.`);
  return T;
}
