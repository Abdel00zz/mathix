/* Les commandes que l'auteur se donne : \def, \newcommand, \NewDocumentCommand.
   On retient ce que chacune attend, pour lire ses appels comme TeX : arguments sans accolades,
   facultatifs, ou fermés par un signe (« \lien[bleu](A)!0.5!(B) »). Une commande « ouverte »
   (« \draw … » sans point-virgule) est complétée par la fin de la ligne qui l'appelle. */
import { ErreurTikz } from './expression.js';

let numero = 0;
/** Les commandes connues d'une figure. Chaque table a son numéro : il entre dans les clés de mémoire. */
export const nouvelleTable = () => ({ n: ++numero, L: new Map(), si: new Set(), registres: new Map() });

/** « [#1](#2)!#3 » → { debut: '[', l: [{ fin: '](' }, { fin: ')!' }, { fin: '' }] }. */
export function motif(s) {
  const p = s.split(/#\d/), l = p.slice(1).map(fin => ({ fin: fin.replace(/\s+/g, ' ').replace(/^ | $/g, fin.trim() ? '' : ' ').trim() }));
  return { debut: p[0].trim(), l };
}
/** \newcommand{\a}[3][défaut] : le premier argument peut être facultatif. */
export const simple = (k, d) => ({ debut: '', l: Array.from({ length: k }, (_, i) => (i === 0 && d !== undefined ? { d } : { fin: '' })) });
/** \NewDocumentCommand : s (étoile), o, O{défaut}, m, r(), d(), D(){défaut}. */
export function document(s) {
  const l = []; let i = 0; const accolades = () => { let p = 0, k = i; for (; k < s.length; k++) if (s[k] === '{') p++; else if (s[k] === '}' && !--p) break; const r = s.slice(i + 1, k); i = k + 1; return r; }, blancs = () => { while (/\s/.test(s[i] || '')) i++; };
  while (i < s.length) {
    const c = s[i++];
    if (c === 'm') l.push({ fin: '' }); else if (c === 's') l.push({ etoile: 1 }); else if (c === 'o') l.push({ d: '' });
    else if (c === 'O') { blancs(); l.push({ d: accolades() }); }
    else if (c === 'r' || c === 'd' || c === 'D' || c === 'R') { blancs(); const q = s[i] + s[i + 1]; i += 2; blancs(); l.push({ entre: q, d: c === 'D' || c === 'R' ? accolades() : '' }); }
  }
  return { debut: '', l };
}

const TRACE = /^(?:draw|fill|filldraw|path|clip|shade|shadedraw|pattern|useasboundingbox|node|coordinate|pic|matrix)$/;
/** Le corps se termine-t-il par un tracé inachevé ? Ce qui suit l'appel le complète. */
export function ouverte(v, table) {
  let p = 0, ouvert = false;
  for (let i = 0; i < v.length; i++) {
    const c = v[i];
    if (c === '\\') {
      const m = /^\\([A-Za-z@]+)/.exec(v.slice(i, i + 40)); if (!m) { i++; continue; }
      if (!p) { if (TRACE.test(m[1])) ouvert = true; else if (table?.L.get(m[1])?.ouvert) ouvert = true; }
      i += m[0].length - 1; continue;
    }
    if (c === '{') p++; else if (c === '}') p--; else if (c === ';' && !p) ouvert = false;
  }
  return ouvert;
}

/** Lit les arguments d'un appel. L est un curseur { s, i } placé juste après le nom. */
export function arguments_(L, m, nom) {
  const s = L.s, A = [];
  const blancs = () => { while (/\s/.test(s[L.i] || '')) L.i++; };
  const ferme = (i, o, f) => { let p = 0; for (let k = i; k < s.length; k++) { const c = s[k]; if (c === '\\') { k++; continue; } if (o !== '{' && c === '{') { const q = ferme(k, '{', '}'); if (q > 0) { k = q; continue; } } if (c === o) p++; else if (c === f && !--p) return k; } return -1; };
  const manque = () => { throw new ErreurTikz(`\\${nom} attend ${m.l.length} argument${m.l.length > 1 ? 's' : ''}${m.debut || m.l.some(x => x.fin) ? `, écrits « ${m.debut}${m.l.map((x, i) => `#${i + 1}${x.fin || ''}`).join('')} »` : ''}`); };
  const litteral = t => { for (const c of t) { if (/\s/.test(c)) { blancs(); continue; } if (s[L.i] !== c) blancs(); if (s[L.i] !== c) manque(); L.i++; } };
  if (m.debut) { blancs(); litteral(m.debut); }
  for (const x of m.l) {
    if (x.etoile) { blancs(); if (s[L.i] === '*') { L.i++; A.push('*'); } else A.push(''); continue; }
    if (x.entre || x.d !== undefined) {
      const [o, f] = x.entre || '[]'; blancs();
      if (s[L.i] === o) { const q = ferme(L.i, o, f); if (q < 0) manque(); A.push(s.slice(L.i + 1, q)); L.i = q + 1; } else A.push(x.d);
      continue;
    }
    if (x.reste) { A.push(s.slice(L.i).trim()); L.i = s.length; continue; }
    if (x.fin) { /* jusqu'au signe qui le ferme, hors des accolades */
      const deb = L.i; let k = L.i, p = 0; for (; k < s.length; k++) { const c = s[k]; if (!p && s.startsWith(x.fin, k)) break; if (c === '\\') { k++; continue; } if (c === '{') p++; else if (c === '}' && --p < 0) manque(); }
      if (k >= s.length) manque();
      let t = s.slice(deb, k).trim(); if (t[0] === '{' && ferme(0 + deb + s.slice(deb).indexOf('{'), '{', '}') === deb + s.slice(deb, k).trimEnd().length - 1) t = t.slice(1, -1);
      A.push(t); L.i = k + x.fin.length; continue;
    }
    blancs(); const c = s[L.i];
    if (c === undefined) manque();
    if (c === '{') { const q = ferme(L.i, '{', '}'); if (q < 0) manque(); A.push(s.slice(L.i + 1, q)); L.i = q + 1; }
    else if (c === '\\') { const q = /^\\(?:[A-Za-z@]+|.)/.exec(s.slice(L.i, L.i + 60))[0]; A.push(q); L.i += q.length; }
    else { A.push(c); L.i++; }
  }
  return A;
}
/** Le corps d'une commande, ses arguments mis en place. « ##1 » attend l'appel suivant. */
export const developpe = (v, a) => (v.includes('#') ? v.replace(/##|#(\d)/g, (m, i) => (m === '##' ? '#' : a[i - 1] ?? '')) : v);
