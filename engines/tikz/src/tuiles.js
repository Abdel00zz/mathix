/* Tuiles et cases, sans navigateur : le dessin par défaut, et la règle « une tuile par case ».
   Une tuile A retient le numéro de sa case dans \A (0 : en réserve). Une case K rend dans \K la valeur
   de la tuile posée, et dans \Kn son numéro (0 : case vide). */
import { ErreurTikz } from './expression.js';
import { nu } from './lecture.js';

const TAILLE = [1.2, 0.9];
const cm = x => `${+x.toFixed(3)}cm`;
/** Tailles en cm : une case sans taille prend celle de la précédente ; une tuile tient dans la première case. */
export function tailles(D) {
  let der = TAILLE; for (const c of D.cases) { if (c.w === null) [c.w, c.h] = der; der = [c.w, c.h]; }
  const [w, h] = D.cases.length ? [D.cases[0].w, D.cases[0].h] : TAILLE;
  for (const t of D.tuiles) if (t.w === null) { t.w = Math.max(0.3, w - 0.14); t.h = Math.max(0.3, h - 0.14); }
}
/** Le code de l'auteur, suivi des cases et des tuiles qu'il n'a pas dessinées lui-même. */
export function complete(code, D) {
  if (!D.cases.length) return code;
  tailles(D);
  const net = code.replace(/(^|[^\\])%[^\n]*/g, '$1'), R = [];
  for (const c of D.cases) if (!c.nue) R.push(`\\node[draw=black!42,dash pattern=on 3pt off 2.4pt,line width=.8pt,rounded corners=3pt,inner sep=0pt,minimum width=${cm(c.w)},minimum height=${cm(c.h)}] at ({${c.x}},{${c.y}}) {};`);
  for (const t of D.tuiles) if (!new RegExp(`\\btuile\\s*=\\s*\\{?\\s*\\\\?${t.n}\\b`).test(net)) R.push(`\\node[tuile=${t.n},draw=blue!75!black,fill=blue!7!white,line width=.8pt,rounded corners=3pt,inner sep=1pt,minimum width=${cm(t.w)},minimum height=${cm(t.h)}] at (\\${t.n}x,\\${t.n}y) {${t.texte}};`);
  if (!R.length) return code;
  const i = code.lastIndexOf('\\end{tikzpicture}');
  return i < 0 ? `${code}\n${R.join('\n')}` : `${code.slice(0, i)}\n${R.join('\n')}\n${code.slice(i)}`;
}
/** Où va chaque tuile si l'on pose n dans la case k (0 : la réserve). L'occupante prend la place laissée libre. */
export function range(rangs, n, k) {
  const R = { ...rangs }, avant = R[n] || 0;
  if (k) for (const m in R) if (m !== n && R[m] === k) R[m] = avant;
  R[n] = k; return R;
}
/** Remet de l'ordre après une affectation libre : numéros entiers, une tuile par case. La dernière arrivée garde la place. */
export function ordonneRangs(D, rangs, avant) {
  const R = {}, pris = new Set(), N = D.cases.length;
  for (const t of D.tuiles) { const r = Math.round(+rangs[t.n]) || 0; R[t.n] = r > 0 && r <= N ? r : 0; }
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
    if (x < 0.4 * (c.w + t.w) && y < 0.4 * (c.h + t.h) && e < d) { d = e; k = i + 1; }
  });
  return k;
}
/** Valeurs d'un « touche … fois n », écrites comme un tableau de TikZ : \p[0], \p[1]… */
export const tableau = L => `{${L.join(',')}}`;
export const lisTableau = s => nu(String(s)).split(',').map(x => +x || 0);
/** La déclaration d'un objet dessiné avec `touche=` ou `tuile=` ; sinon, l'auteur lit la ligne fautive. */
export function declaration(D, q) {
  const faute = m => { throw Object.assign(new ErreurTikz(m), { ligne: q.ligne }); };
  if (q.genre === 'tuile') return D.tuiles.find(t => t.n === q.n) || faute(`tuile=${q.n} : ajoutez « %! tuile ${q.n} = (0,0) {texte} ».`);
  const T = D.touches.find(x => x.n === q.n) || faute(`touche=${q.n} : ajoutez « %! touche ${q.n} = 0 {texte} ».`);
  if (T.fois && !(q.i >= 0 && q.i < T.fois)) faute(`touche={${q.n}:…} : le numéro va de 0 à ${T.fois - 1}.`);
  if (q.i !== null && !T.fois && !(q.i >= 0)) faute(`touche={${q.n}:…} : écrivez un nombre après les deux points.`);
  return T;
}
