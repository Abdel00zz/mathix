/* Le clavier de l'élève, sous la figure : il n'appelle jamais celui du téléphone, qui cacherait le dessin.
   Une seule case s'écrit à la fois ; le clavier d'un ordinateur marche aussi, dès que la case a le focus. */
import { calculPret, chargerCalcul } from '../exact.js';
import { frappe, touchesDe, veutJuge } from '../saisie.js';
import { html } from '../texte.js';
import { h } from './outils.js';

const DIT = { '−': 'moins', '+': 'plus', '×': 'fois', '/': 'barre de fraction', ',': 'virgule', '²': 'au carré', '^': 'puissance', '√': 'racine carrée', '(': 'ouvrir la parenthèse', ')': 'fermer la parenthèse' };
const ECRIT = { '/': '$\\frac{\\square}{\\square}$', '²': '$\\square^2$', '^': '$\\square^{\\square}$', '√': '$\\sqrt{\\square}$' };
const EFFACE = '<svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M9 5.5h10a2 2 0 0 1 2 2v9a2 2 0 0 1-2 2H9L3 12zM12 9.5l5 5M17 9.5l-5 5"/></svg>';
const SUITE = '<svg viewBox="0 0 24 24" width="24" height="24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="M5 12h14M13 6l6 6-6 6"/></svg>';
const pose = (figure, n, s) => { figure.V[`${n}ecrit`] = s; figure.arrete(); figure.manipule(); figure.emet('change', figure.variables); };

/** Ajoute un signe à la réponse n (la case active par défaut) ; « efface » retire le dernier. */
export function tape(figure, k, n = figure.ecrit) {
  const z = figure.D.saisies.find(x => x.n === n); if (!z || figure.fige_) return false;
  const s = frappe(String(figure.V[`${n}ecrit`] || ''), k); if (s === null) return false;
  charge(figure, z); pose(figure, n, s); return true;
}
/** La réponse entière, en une fois : la page restaure un travail commencé. */
export function ecris(figure, n, s) { const z = figure.D.saisies.find(x => x.n === n); if (!z) return false; charge(figure, z); pose(figure, n, String(s)); return true; }
function charge(figure, z) { if (veutJuge(z) && !calculPret()) chargerCalcul(figure.o.calcul).then(() => figure.mort || figure.marque(), () => {}); }

/** La case où l'on écrit : son clavier apparaît. */
export function active(figure, n) {
  const z = figure.D.saisies.find(x => x.n === n); if (!z || figure.fige_) return;
  figure.ecrit = n; charge(figure, z);
  if (figure.pave) dessine(figure, z);
  figure.marque();
}
export function suivante(figure) {
  const L = figure.D.saisies, i = L.findIndex(z => z.n === figure.ecrit), T = [...L.slice(i + 1), ...L.slice(0, i)];
  active(figure, (T.find(z => !figure.V[`${z.n}ecrit`]) || T[0] || L[i]).n);
}
export function construisPave(figure) {
  figure.pave?.remove(); figure.pave = null; figure.ecrit = null;
  const L = figure.D.saisies; if (!L.length || figure.o.fixe) return;
  figure.pave = h('div', 'mt-pave'); figure.barre.before(figure.pave); figure.pave.setAttribute('role', 'group'); figure.pave.setAttribute('aria-label', 'Clavier de réponse');
  figure.pave.addEventListener('pointerdown', e => { if (e.target.closest('button')) e.preventDefault(); }); // la case garde le focus
  active(figure, L[0].n);
}
function dessine(figure, z) {
  const P = figure.pave, { plus, rangs } = touchesDe(z), une = figure.D.saisies.length < 2, cle = plus.join('') + une; if (P.dataset.cle === cle) return;
  P.dataset.cle = cle; P.innerHTML = '';
  const touche = (k, c, dit, contenu) => { const b = h('button', `mt-cle${c}`, P, contenu ?? html(ECRIT[k] || (/^[a-z]$/i.test(k) ? `$${k}$` : k))); b.type = 'button'; b.setAttribute('aria-label', dit || DIT[k] || k); b.addEventListener('click', () => (k === 'suite' ? suivante(figure) : tape(figure, k))); return b; };
  if (plus.length) { const R = h('div', 'mt-plus', P); R.style.setProperty('--n', plus.length); for (const k of plus) R.append(touche(k, ' mt-signe')); }
  const cote = [['−', ' mt-signe'], ['/', ' mt-signe'], [',', ' mt-signe']];
  rangs.forEach((L, i) => { for (const k of L) touche(k, ''); touche(...cote[i]); });
  touche('efface', ' mt-outil', 'effacer', EFFACE); touche('0', une ? ' mt-large' : ''); if (!une) touche('suite', ' mt-outil mt-large', 'case suivante', SUITE); else P.lastChild.classList.add('mt-large');
}
/** Clavier d'un ordinateur, quand la case a le focus. */
export function clavierSaisie(figure, n, e) {
  if (e.key === 'Backspace' || e.key === 'Delete') tape(figure, e.key === 'Delete' ? 'vide' : 'efface', n);
  else if (e.key === 'Enter') { if (figure.bVerifier && !figure.bVerifier.disabled) figure.bVerifier.click(); else suivante(figure); }
  else if (e.key === ' ') active(figure, n);
  else if (e.key.length !== 1 || !tape(figure, e.key, n)) return false;
  return true;
}
