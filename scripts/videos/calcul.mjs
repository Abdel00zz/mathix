/* Une correction rédigée comme au tableau : « On a », « or », « alors », « donc » se lisent dans la marge, et ce qu'ils annoncent se pose en retrait.
   Le premier passage reste sur la ligne de départ : `x + 2 = 0 ⇔ x = -2`, `A = 4πr² = 4π × 12²`.
   Les suivants descendent, leur signe sous le premier. Une ligne ne finit jamais par un signe, et le résultat est en couleur, sans cadre.
   Tout prend sa place dès le début : rien ne bouge quand un passage paraît. */
import { cree, calme } from './outils.mjs';
import { termes } from './redaction.mjs';

const PIEGE = /^(?:cependant|mais|attention|pourtant)/i;
/** Range les lignes lues par `ligne()` en énoncés. Chacun a un axe, `=` ou `⇔`, et des passages { i, signe, tex, resultat }. */
export function range(lignes) {
  const E = [];
  lignes.forEach((l, i) => {
    const e = E.at(-1), passe = { i, resultat: l.resultat };
    if (l.phrase) E.push({ axe: 'phrase', mot: l.mot, tete: { ...passe, phrase: l.phrase }, passages: [] });
    else if (e && !l.mot && e.axe !== 'phrase' && l.lien) {
      // Un nouveau lien ouvre un passage ; ce qui le suivra dira « = » dans le même membre.
      e.passages.push({ ...passe, genre: 'lien', signe: l.lien, tex: `${l.gauche}${l.signe}${l.droite}`, entier: true });
      e.axe = 'lien'; e.membre = l.gauche;
    } else if (e && !l.mot && e.axe !== 'phrase' && l.signe && (!l.gauche || l.gauche === e.membre)) e.passages.push({ ...passe, genre: 'egal', signe: l.signe, tex: l.droite });
    else E.push({ axe: 'egal', mot: l.mot, membre: l.gauche, tete: { ...passe, lien: l.lien, gauche: l.gauche, signe: l.signe, tex: l.droite }, passages: [] });
  });
  return E;
}

/** Les rangs d'un énoncé, `tient(rang)` disant si un passage de plus entre sur la ligne. Un rang : { avant, signe, suite }. */
function rangs({ axe, tete, passages }) {
  const debut = [{ ...tete, tete: true }], R = [];
  if (axe !== 'lien') {
    R.push({ avant: [], signe: null, suite: debut });
    passages.forEach((p, n) => { if (n) R.push({ avant: [], signe: p, suite: [p] }); else R[0].suite.push({ ...p, enLigne: true }); });
    return R;
  }
  let r = { avant: debut, signe: null, suite: [] }; R.push(r);
  for (const p of passages) {
    if (p.genre === 'egal') (r.signe ? r.suite : r.avant).push({ ...p, enLigne: true });
    else { if (r.signe) R.push(r = { avant: [], signe: null, suite: [] }); r.signe = p; r.suite.push(p); }
  }
  return R;
}

/** lignes : [{ mot, lien, gauche, signe, droite, phrase, voix, resultat }], lues par `ligne()` ; formule(el, tex) compose ; dis(el, s) écrit une phrase. */
export function monteCalcul(hote, lignes, { formule, dis }) {
  const B = cree('div', 'lignes', hote), P = lignes.map(() => []); // P[i] : ce que le passage `i` fait paraître
  const TEX = new Map(), compose = (e, tex) => formule(e, /\\(?:int|sum|lim|prod)(?![a-z])/.test(tex) ? `\\displaystyle ${tex}` : tex);
  const pose = (c, h, tex, p) => { const e = cree('span', c, h); if (tex) { compose(e, tex); if (c === 'membre') TEX.set(e, tex); } if (/^\\text/.test(tex)) e.classList.add('mot-lien'); if (p) { e.classList.add('pas'); if (p.resultat && c !== 'signe') e.classList.add('resultat'); P[p.i].push(e); } return e; };
  const ecris = (h, L) => { for (const p of L) { const e = cree('span', 'passage', h); if (p.enLigne) pose('signe', e, p.signe, p); if (p.phrase) dis(pose('membre phrase', e, '', p), p.phrase); else pose('membre', e, p.tex, p); } };
  let grille = null, avantEgal = false;
  const G = [], R = [];
  for (const e of range(lignes)) {
    // Des égalités qui se suivent partagent la même verticale ; une chaîne d'équivalences et une idée nouvelle ont la leur.
    if (!grille || e.axe !== 'egal' || !avantEgal || (e.mot && !/^et\b/i.test(e.mot))) { grille = cree('div', 'enonce', B); grille.dataset.axe = e.axe; G.push(grille); }
    avantEgal = e.axe === 'egal';
    rangs(e).forEach((r, n) => {
      const d = cree('div', n ? 'rang' : 'rang debut', grille), m = cree('span', 'liaison', d), a = cree('span', 'gauche', d), t = r.suite[0]?.tete ? r.suite[0] : null;
      if (e.mot && !n) { const x = pose(PIEGE.test(e.mot) ? 'piege' : 'mot-cle', m, '', { i: e.tete.i }); dis(x, e.mot); }
      if (t) { if (t.gauche) pose('membre', a, t.gauche, t).classList.remove('resultat'); }
      else ecris(a, r.avant.map(p => (p.tete ? { ...p, tex: `${p.gauche}${p.signe}${p.tex}` } : p)));
      pose('signe', d, t ? t.signe : r.signe?.signe, t ?? r.signe);
      const suite = cree('span', 'suite', d); ecris(suite, r.suite); R.push({ d, m, a, suite, grille, debut: !n });
      if (t && !t.signe) d.classList.add('libre');
      if (t && t.resultat && t.gauche) for (const x of [a.firstChild, d.children[2]]) x.classList.add('resultat');
    });
  }
  const note = cree('p', 'glose', hote);
  /** La marge prend la largeur du plus long mot. Un passage qui déborde descend à la ligne suivante, son signe en tête. */
  function mesure() {
    B.style.fontSize = ''; hote.style.removeProperty('--retrait');
    for (const e of B.querySelectorAll('.coupe')) { e.classList.remove('coupe'); e.closest('.suite').style.maxWidth = ''; e.replaceChildren(); compose(e, TEX.get(e)); }
    const marge = Math.max(0, ...R.map(r => r.m.firstChild?.getBoundingClientRect().width ?? 0)), large = hote.clientWidth, coin = B.getBoundingClientRect().left;
    hote.style.setProperty('--retrait', marge ? `calc(${Math.ceil(marge)}px + .95em)` : '0px'); hote.style.setProperty('--large', `${large}px`);
    const deborde = e => e.getBoundingClientRect().left - coin + e.scrollWidth > large + 1;
    // Une équivalence trop longue pour tenir à côté du départ passe dessous, avec toutes celles qui la suivent.
    for (const g of G) g.classList.remove('descend');
    for (const r of R) if (r.debut && r.grille.dataset.axe === 'lien' && r.a.textContent && r.suite.childElementCount && deborde(r.suite)) r.grille.classList.add('descend');
    for (const { suite } of R) {
      for (const p of suite.children) p.classList.remove('dessous');
      if (suite.children.length > 1 && deborde(suite)) [...suite.children].slice(1).forEach(p => p.classList.add('dessous'));
    }
    // Un membre encore trop long se coupe devant un signe ; le reste passe dessous, son signe en tête.
    for (const { suite } of R) for (const e of suite.querySelectorAll('.membre')) {
      const T = e.scrollWidth || e.getBoundingClientRect().width ? termes(TEX.get(e) ?? '') : [], place = large - (e.getBoundingClientRect().left - coin);
      if (T.length < 2 || e.getBoundingClientRect().width <= place + 1) continue;
      e.replaceChildren(); e.classList.add('coupe'); suite.style.maxWidth = `${large - (suite.getBoundingClientRect().left - coin)}px`; T.forEach((t, i) => compose(cree('span', 'terme', e), i ? `{}${t}` : t));
    }
    // En dernier recours, une ligne insécable plus longue que la colonne réduit un peu tout le calcul.
    const plus = Math.max(0, ...R.map(r => r.suite.getBoundingClientRect().left - coin + r.suite.scrollWidth));
    if (plus > large + 1) B.style.fontSize = `${Math.max(.78, large / plus)}em`;
  }
  let vue = -1; mesure();
  return {
    mesure, nombre: lignes.length,
    /** Le bord droit de la plus longue ligne, en pixels de l'écran. */
    bout: () => Math.max(0, ...R.map(r => r.suite.getBoundingClientRect().left + r.suite.scrollWidth)),
    /** La place que demande la plus longue explication, retrait compris. */
    dit: () => { const s = note.cloneNode(false), h = hote.getBoundingClientRect().left; s.style.cssText = 'width:max-content;max-width:none;visibility:hidden;position:absolute;transform:none'; hote.append(s); const w = Math.max(0, ...lignes.map(l => { dis(s, l.voix ?? ''); return s.textContent ? s.getBoundingClientRect().right - h : 0; })); s.remove(); return w; },
    /** Montre les passages jusqu'au `n`-ième, de 0 au dernier ; -1 les cache tous. */
    va(n) {
      if (n === vue) return; const suit = n === vue + 1, fini = n === lignes.length - 1; vue = n;
      P.forEach((l, i) => { for (const e of l) { e.classList.toggle('la', i <= n); e.classList.toggle('ici', i === n || fini); e.setAttribute('aria-hidden', i > n); } });
      dis(note, lignes[n]?.voix ?? '');
      // L'explication se tient sous la ligne qu'elle explique, pas au bas des lignes à venir.
      const rang = P[n]?.at(-1)?.closest('.rang'); note.style.transform = rang ? `translateY(${Math.min(0, rang.getBoundingClientRect().bottom - B.getBoundingClientRect().bottom)}px)` : '';
      if (!suit || n < 0 || calme()) return;
      let retard = 0;
      for (const e of P[n]) {
        e.style.setProperty('--retard', `${retard}s`); e.classList.add('ecrit');
        e.addEventListener('animationend', x => { if (x.target === e && (x.animationName === 'allume' || !e.classList.contains('resultat'))) e.classList.remove('ecrit'); });
        retard += e.classList.contains('signe') ? .22 : e.parentNode.classList.contains('liaison') ? .34 : .5;
      }
    },
  };
}
