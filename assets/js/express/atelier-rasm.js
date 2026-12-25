/* L'atelier, côté Rasm : coloration, blocs, aide et propositions pendant la frappe. */
const ech = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const net = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();

/** Un programme neuf : assez pour voir un dessin et une animation. */
export const NEUF = `titre "Ma figure"
vue -1..7, -1..5
A = (0, 0)
B = (6, 0)
C = (2, 4)

étape "Un triangle." :
    trace ABC
    place A, B, C
bilan "Son centre de gravité." :
    place gravité(A, B, C) en bleu nommé "$G$"`;

/* ---------- coloration ---------- */
const JETON = /(#.*$)|("[^"]*"?|«[^»]*»?)|(\d+(?:\.\d+)?°?)|([\p{L}_][\p{L}\d_']*)|(\s+)|(.)/gu;
let mots = null;
function classe(m, V) {
  mots ??= { cle: new Set(V.mots.flatMap((x) => net(x).split(/[ -]/))), fct: new Set([...V.fonctions, ...V.schemas].map((f) => net(f.nom))), teinte: new Set(V.couleurs.map(net)) };
  const k = net(m);
  return mots.fct.has(k) ? 'cmd' : mots.cle.has(k) && !/^[A-Z]/.test(m) ? 'dir' : mots.teinte.has(k) ? 'num' : '';
}
/** Une ligne colorée ; les passages visés par un avis sont soulignés. */
export function coloreRasm(l, V, avis = []) {
  if (!V) return ech(l);
  const C = [];
  for (const m of l.matchAll(JETON)) { const c = m[1] ? 'com' : m[2] ? 'txt' : m[3] ? 'num' : m[4] ? classe(m[4], V) : ''; for (const x of m[0]) C.push([x, c]); }
  for (const a of avis) for (let i = a.col - 1; i < Math.min(a.fin - 1, C.length); i += 1) C[i][1] += a.grave ? ' vague' : ' doute';
  let r = '', c = '', t = '';
  const pose = () => { r += c.trim() ? `<span class="${c.trim()}">${ech(t)}</span>` : ech(t); t = ''; };
  for (const [x, k] of C) { if (k !== c) { pose(); c = k; } t += x; }
  pose();
  return r;
}

/* ---------- blocs prêts et aide ---------- */
const BASE = [
  ['Étape', 'étape "Une phrase courte." :\n    trace [(0, 0), (3, 0)]'], ['Bilan', 'bilan "Ce qu’il faut retenir." :\n    attends 0.3 s'],
  ['Curseur', 'curseur k = 1 de 0 à 5 pas 0.1 "$k$"'], ['Choix', 'choix m = 1 "un", "deux"'], ['Case à cocher', 'bascule v = 1 "Afficher la hauteur"'],
  ['Point à déplacer', 'mobile M = (1, 1)'], ['Repère', 'repère -3..3, -2..4'], ['Boucle', 'pour k de 0 à 4 :\n    place (k, k/2) sans nom'],
  ['Condition', 'si k > 2 :\n    écris "grand" en (0, 1)'], ['Lecture', 'affiche "$k={=k}$"'], ['Mission', 'mission "Placez $k$ sur 3." : k == 3'],
  ['Outil à soi', 'outil flèche_unité(O, a) :\n    donne vecteur(O, polaire(1, a, O))'], ['Bloc TikZ', 'tikz :\n    \\draw (0,0) -- (1,1);'],
];
/** [groupe, nom, texte] */
export const BLOCS_RASM = (V) => [
  ...BASE.map(([n, t]) => ['Structure', n, t]),
  ...V.fonctions.map((f) => [f.famille, f.nom, f.exemple]),
  ...V.schemas.map((f) => ['Schémas', f.nom.replace(/_/g, ' '), f.exemple]),
];
export const AIDE_RASM = (V) => [
  ['Écrire', [
    ['A = (2, 1)', 'Un point. Un nom, un signe égal, une valeur.'],
    ['[AB]  (AB)  [AB)  ABC', 'Segment, droite, demi-droite, triangle, comme au tableau.'],
    ['f(x) = x^2 - 1', 'Une fonction ; f\' est sa dérivée.'],
    ['60°  2pi/3', 'Un angle se donne en degrés avec °, sinon en radians.'],
    ['"$AB={=AB:2}$"', 'Un texte, ses formules LaTeX et une valeur calculée.'],
  ]],
  ['Montrer et animer', [
    ['trace, place, écris', 'Dessiner un trait, un point, un texte.'],
    ['bouge A vers (3, 2)', 'Déplacer un point ; tout ce qui en dépend suit.'],
    ['k vers 5 pendant 2 s', 'Faire varier un nombre.'],
    ['transforme F en G', 'Une forme ou une formule en devient une autre.'],
    ['signale, entoure, souligne', 'Attirer l’œil un instant.'],
    ['cache, colore, zoome sur, dézoome', 'Effacer, changer de couleur, approcher.'],
    ['… en bleu épais tirets', 'Couleur et style, à la fin de la ligne.'],
    ['… en cascade, en rebond', 'Le rythme du geste.'],
  ]],
  ...[...new Set(V.fonctions.map((f) => f.famille))].map((g) => [g, V.fonctions.filter((f) => f.famille === g).map((f) => [f.signe, f.effet, f.exemple])]),
  ['Schémas', V.schemas.map((f) => [`${f.nom}(…)${f.reglages ? `  ${f.reglages.split(',').filter((x) => x !== 'avance').join(', ')}` : ''}`, f.effet, f.exemple])],
];

/* ---------- propositions ---------- */
/**
 * Sous l'éditeur : la suite des mots commencés (Tab prend la première) et, dans une
 * parenthèse, la signature de la fonction. Rien ne couvre le code.
 */
export function assistant({ zone, boite, ecris, actif, vocabulaire: V }) {
  const connus = V ? [...V.mots.map((nom) => ({ nom })), ...V.couleurs.map((nom) => ({ nom })), ...V.fonctions, ...V.schemas.map((s) => ({ ...s, signe: s.exemple.split('\n').find((l) => l.includes(`${s.nom}(`)) }))] : [];
  let debut = 0, liste = [];
  const cache = () => { liste = []; boite.hidden = true; boite.replaceChildren(); };
  const prend = (nom) => { zone.focus(); zone.setSelectionRange(debut, zone.selectionEnd); ecris(nom); cache(); };
  function suit() {
    cache();
    if (!actif() || !V || zone.selectionStart !== zone.selectionEnd) return;
    const p = zone.selectionStart, l = zone.value.slice(0, p).split('\n').pop(), apres = zone.value[p] ?? '';
    if ((l.match(/"/g) || []).length % 2 || /#/.test(l)) return;
    const m = /[\p{L}_][\p{L}\d_']*$/u.exec(l)?.[0] ?? '';
    if (m.length >= 2 && !/[\p{L}\d_]/u.test(apres)) {
      const k = net(m), siens = [...new Set([...zone.value.matchAll(/^\s*(?:mobile |curseur |choix |bascule |outil )?([\p{L}_][\p{L}\d_']*)\s*(?:\([^)]*\)\s*)?[=:]/gmu)].map((x) => x[1]))].map((nom) => ({ nom }));
      liste = [...siens, ...connus].filter((f, i, a) => f.nom !== m && net(f.nom).startsWith(k) && a.findIndex((g) => g.nom === f.nom) === i).slice(0, 6);
      debut = p - m.length;
    }
    if (liste.length) {
      boite.replaceChildren(...liste.map((f, i) => Object.assign(document.createElement('button'), { type: 'button', className: 'atl-idee', title: f.effet || '', innerHTML: `${ech(f.nom)}${i ? '' : ' <kbd>Tab</kbd>'}`, onclick: () => prend(f.nom) })));
      boite.hidden = false;
      return;
    }
    /* dans quelle parenthèse est le curseur ? */
    let n = 0, i = l.length - 1;
    for (; i >= 0; i -= 1) { if (l[i] === ')') n += 1; else if (l[i] === '(' && n-- === 0) break; }
    const nom = i > 0 ? /[\p{L}_][\p{L}\d_]*$/u.exec(l.slice(0, i))?.[0] : null, f = nom && connus.find((x) => x.signe && net(x.nom) === net(nom));
    if (f) { boite.innerHTML = `<code>${ech(f.signe)}</code> <span>${ech(f.effet)}</span>`; boite.hidden = false; }
  }
  return { suit, cache, accepte: () => { if (!liste.length) return false; prend(liste[0].nom); return true; } };
}
