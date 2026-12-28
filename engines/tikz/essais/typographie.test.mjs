import test from 'node:test';
import assert from 'node:assert/strict';
import katex from 'katex';
import { Interprete, palette, ecritTexte, choisisKatex } from '../src/index.js';
import { Jauge, format, memeFormat, oublieMesures } from '../src/typographie.js';

const tex = String.raw;
const noeud = tex`\node[text width=5.6cm,align=center,font={\fontsize{10pt}{14pt}\selectfont}] at (0,0) {\textbf{Même couleur}\\[3pt]Les boules $1$ et $2$ sont vertes.};`;

test('le corps et le pas des lignes sont identiques à la mesure et au rendu', () => {
  let mesure;
  const it = new Interprete({ palette: palette('clair'), police: 16, mesure: (tx, f) => {
    mesure = f;
    return { w: f.largeur, h: 2 * f.interligne };
  } });
  const r = it.rend(noeud, { k: 40 }), e = r.etiquettes[0];
  assert.deepEqual(r.ignores, []);
  assert.equal(e.fmt, mesure);
  assert.equal(e.fmt.taille, 15.42);
  assert.equal(e.fmt.interligne, 21.59);
  assert.equal(e.w, 224);
  assert.equal(e.h, 43.18);
  const s = span();
  format(s, e.fmt);
  assert.equal(s.style.lineHeight, '21.59px');
  assert.equal(s.style.width, '224px');
  assert.ok(s.classes.has('mt-paragraphe') && s.classes.has('mt-centre'));
  assert.equal(memeFormat(mesure, { ...mesure, interligne: 18 }), false);
  format(s, { taille: 16 });
  assert.equal(s.classes.size, 0);
  assert.equal(s.style.width + s.style.lineHeight + s.style.textAlign, '');
});

test('espaces françaises, groupes insécables et espaces verticaux filtrés', () => {
  assert.equal(ecritTexte('« mon tirage » ?'), '«\u00a0mon tirage\u00a0»\u202f?');
  assert.match(ecritTexte(tex`a\\[3pt]\mbox{deux mots}`), /<br>.*margin-top:3pt.*white-space:nowrap.*deux mots/);
  const tentative = ecritTexte(tex`a\\[4pt;color:red]\mbox{<img src=x>}`);
  assert.doesNotMatch(tentative, /red|<img/);
  assert.match(tentative, /&lt;img/);
  assert.doesNotThrow(() => ecritTexte(tex`\constructor{a}\begin{[}b\end{[}`));
});

test('les légendes changeantes réutilisent leurs formules, jusqu’au changement de compositeur', () => {
  let appels = 0;
  choisisKatex({ renderToString(s, options) {
    assert.equal(options.trust, false);
    appels++;
    return katex.renderToString(s, options);
  } });
  try {
    assert.match(ecritTexte('Étape 1, $x^2$'), /katex-html/);
    assert.match(ecritTexte('Étape 2, $x^2$'), /katex-html/);
    assert.equal(appels, 1);
    assert.doesNotMatch(ecritTexte(tex`$\href{https://example.org}{x}$`), /<a\s/);
    choisisKatex({ renderToString: () => 'autre rendu' });
    assert.equal(ecritTexte('Étape 1, $x^2$'), 'Étape 1, autre rendu');
  } finally { choisisKatex(null); }
});

// Compter les insertions dans la jauge sans faire dépendre les tests du navigateur.
function span() {
  const classes = new Set();
  return { style: {}, classes, classList: { toggle: (k, actif) => actif ? classes.add(k) : classes.delete(k) }, offsetWidth: 64, offsetHeight: 20 };
}
function hote() {
  return {
    ownerDocument: { createElement: span }, lots: [],
    append(...l) { this.lots.push(l.length); }, appendChild(s) { this.append(s); },
    replaceChildren() {}, removeChild() {},
  };
}

test('un lot par figure, sans confondre les interlignes ou les polices héritées', () => {
  oublieMesures();
  const conteneur = hote(), j = new Jauge(conteneur);
  const f = { taille: 16 }, sans = { taille: 16, sans: true };
  const dessine = () => {
    j.mesure('$18$', f);
    j.mesure('$23$', f);
    j.mesure(tex`a\\[3pt]b`, f);
    j.mesure(tex`a\\[5pt]b`, f);
    j.mesure('Texte', sans);
  };
  j.prevoit(dessine);
  dessine();
  assert.deepEqual(conteneur.lots, [4]);
  const second = hote(), autre = new Jauge(second);
  autre.mesure('$11$', f);
  autre.mesure('Texte', sans);
  assert.deepEqual(second.lots, [1]);
  const fontes = Promise.resolve();
  oublieMesures(fontes);
  j.prevoit(dessine);
  oublieMesures(fontes);
  dessine();
  assert.deepEqual(conteneur.lots, [4,4]);
});
