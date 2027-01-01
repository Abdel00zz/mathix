/* Mesurer dans la même typographie que le calque HTML. Les coordonnées et la
   taille des cadres SVG sont déduites de ces mesures, avant tout placement. */
import { html, htmlTermes } from './texte.js';

const communes = new Map(), polices = new WeakSet();
let generation = 0, routes = new WeakMap();

export function oublieMesures(pret) {
  if (pret && polices.has(pret)) return;
  if (pret) polices.add(pret);
  communes.clear();
  routes = new WeakMap();
  generation++;
}

export function format(s, f) {
  const st = s.style;
  st.fontSize = f.taille + 'px';
  st.fontWeight = f.gras ? '700' : '';
  st.fontStyle = f.ital ? 'italic' : '';
  st.fontFamily = f.sans ? 'inherit' : '';
  st.width = f.largeur ? f.largeur + 'px' : '';
  st.textAlign = f.align || '';
  st.lineHeight = f.interligne ? f.interligne + 'px' : '';
  s.classList.toggle('mt-paragraphe', !!f.largeur);
  s.classList.toggle('mt-centre', !!f.largeur && f.align === 'center');
}

export const memeFormat = (a, b) => a.taille === b.taille && a.gras === b.gras &&
  a.ital === b.ital && a.sans === b.sans && a.largeur === b.largeur &&
  a.align === b.align && a.interligne === b.interligne;

const cleFormat = f => `${f.taille}|${+!!f.gras}${+!!f.ital}${+!!f.sans}|${f.largeur || ''}|${f.align || ''}|${f.interligne || ''}|`;

// Les chiffres de KaTeX ont une chasse fixe. Les espacements TeX explicites,
// comme \\[2pt], ont en revanche une incidence sur les dimensions.
const longueur = /\d\s*(?:pt|bp|px|em|ex|mm|cm|in)\b/;
function cleMesure(tx, f) {
  const chiffre = !f.sans && /\d/.test(tx) && !longueur.test(tx);
  return cleFormat(f) + (chiffre ? tx.replace(/\d/g, '0') : tx);
}

function boite(jauge, f, contenu) {
  const s = jauge.ownerDocument.createElement('span');
  format(s, f);
  s.innerHTML = contenu;
  return s;
}

/* L'encre : du haut des plus hautes lettres au bas des plus basses, comptés en pixels depuis le milieu de la ligne.
   Une ligne garde toujours la place d'un « l » et d'un « g » : au-dessus d'un trait, un « a » en paraît deux fois
   plus loin qu'un « b » posé à côté. KaTeX écrit la hauteur et la profondeur de chaque formule dans son montant
   (« strut ») ; un mot se mesure avec sa police. Rien n'est écrit dans la page : aucune mise en page de plus. */
let pinceau;
function encre(s, h) {
  const q = s.getBoundingClientRect?.(); if (!q) return;
  const z = q.height / h || 1, mi = q.top + q.height / 2;
  let a = Infinity, b = -Infinity;
  const note = (x, y) => { a = Math.min(a, x); b = Math.max(b, y); };
  for (const m of s.querySelectorAll('.strut')) { const r = m.getBoundingClientRect(); if (r.height) note(r.top, r.bottom); }
  const doc = s.ownerDocument, L = doc.createTreeWalker(s, 4, n => (n.parentElement.closest('.katex') || !n.data.trim() ? 2 : 1));
  for (let n; (n = L.nextNode());) {
    const c = (pinceau ??= doc.createElement('canvas').getContext('2d')); if (!c) return;
    const f = getComputedStyle(n.parentElement), g = `${f.fontStyle} ${f.fontWeight} ${f.fontSize} ${f.fontFamily}`, R = doc.createRange(); if (c.dit !== g) c.font = c.dit = g;
    const m = c.measureText(n.data); if (m.fontBoundingBoxAscent === undefined) return;
    R.selectNodeContents(n); for (const r of R.getClientRects()) { const y = r.top + m.fontBoundingBoxAscent * z; note(y - m.actualBoundingBoxAscent * z, y + m.actualBoundingBoxDescent * z); }
  }
  return a < b ? [(a - mi) / z, (b - mi) / z] : undefined;
}

function releve(s, cache, cle) {
  const m = { w: s.offsetWidth, h: s.offsetHeight };
  if (m.h) m.e = encre(s, m.h);
  if (m.w || m.h) {
    // Éviter de jeter plusieurs milliers de mesures lors d'une animation.
    if (cache.size >= (cache === communes ? 4096 : 512)) cache.delete(cache.keys().next().value);
    cache.set(cle, m);
  }
  return m;
}

export class Jauge {
  constructor(hote) {
    this.hote = hote;
    this.locales = new Map();
    this.generation = generation;
    this.mesure = this.mesure.bind(this);
  }

  mesure(tx, f) {
    // La police sans empattements est héritée de la page entourant la figure.
    if (this.generation !== generation) {
      this.locales.clear();
      this.generation = generation;
    }
    const cle = cleMesure(tx, f), cache = f.sans ? this.locales : communes;
    const m = cache.get(cle);
    if (m) return m;
    if (this.attend) {
      if (!this.attend.has(cle)) this.attend.set(cle, { cache, s: boite(this.hote, f, html(tx)) });
      return { w: f.largeur || f.taille * .5 * Math.min(12, tx.length), h: f.interligne || f.taille * 1.2 };
    }
    const s = boite(this.hote, f, html(tx));
    this.hote.appendChild(s);
    const resultat = releve(s, cache, cle);
    this.hote.removeChild(s);
    return resultat;
  }

  /** Le tour à blanc rassemble les demandes. Une insertion, puis toutes les
      lectures de géométrie, sans écriture intermédiaire. */
  prevoit(tour) {
    const lot = this.attend = new Map();
    try { tour(); } catch (_) { /* le dessin signalera l'erreur */ } finally { this.attend = null; }
    if (!lot.size) return;
    this.hote.append(...Array.from(lot.values(), q => q.s));
    for (const [cle, { cache, s }] of lot) releve(s, cache, cle);
    this.hote.replaceChildren();
  }

  /** Les positions des termes animés dépendent des retours à la ligne. */
  routes(r, f) {
    const cle = cleFormat(f);
    let C = routes.get(r);
    if (!C) routes.set(r, C = new Map());
    if (C.has(cle)) return C.get(cle);
    const a = boite(this.hote, f, htmlTermes(r.A)), b = boite(this.hote, f, htmlTermes(r.B));
    this.hote.append(a, b);
    const pa = positions(a), pb = positions(b);
    this.hote.replaceChildren();
    const R = r.P.map(([i, j, saute]) => ({ i, j, saute,
      d: pa[i] && pb[j] ? [pa[i][0] - pb[j][0], pa[i][1] - pb[j][1]] : [0, 0] }));
    if (C.size >= 32) C.delete(C.keys().next().value);
    C.set(cle, R);
    return R;
  }
}

function positions(s) {
  const q = s.getBoundingClientRect();
  const x = q.left + q.width / 2, y = q.top + q.height / 2, M = [];
  for (const e of s.querySelectorAll('[data-p]')) {
    const p = e.getBoundingClientRect();
    M[e.dataset.p] = [p.left - x, p.top - y];
  }
  return M;
}
