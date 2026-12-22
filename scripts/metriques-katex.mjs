#!/usr/bin/env node
/**
 * scripts/metriques-katex.mjs — tables de mesure du moteur Rust, tirées de KaTeX.
 * Écrit engines/rust/math_engine/src/metriques.rs : chasse, hauteur, profondeur et correction
 * italique de chaque signe, puis classe et police de chaque commande. À relancer quand la
 * version de KaTeX change : node scripts/metriques-katex.mjs
 */
import fs from 'node:fs';
import path from 'node:path';
import url from 'node:url';
import katex from 'katex';

const RACINE = path.resolve(path.dirname(url.fileURLToPath(import.meta.url)), '..');
const src = fs.readFileSync(path.join(RACINE, 'node_modules/katex/src/fontMetricsData.js'), 'utf8');
const DATA = (await import(`data:text/javascript;base64,${Buffer.from(src).toString('base64')}`)).default;

const POLICES = ['Main-Regular', 'Math-Italic', 'AMS-Regular', 'Main-Bold', 'Caligraphic-Regular'];
const m = (x) => Math.round(x * 1000);
const tables = POLICES.map((p, i) => {
  const L = Object.entries(DATA[p]).map(([c, v]) => [+c, v]).filter(([c]) => c < 0xffff).sort((a, b) => a[0] - b[0]);
  return `/// ${p}\npub static P${i}: &[(u16, i16, i16, i16, i16)] = &[\n${L.map(([c, [d, h, it, , w]]) => `(${c},${m(w)},${m(h)},${m(d)},${m(it)})`).join(',')}\n];`;
});

const NOMS = `alpha beta gamma delta epsilon varepsilon zeta eta theta vartheta iota kappa lambda mu nu xi pi varpi rho varrho sigma varsigma tau upsilon phi varphi chi psi omega
Gamma Delta Theta Lambda Xi Pi Sigma Upsilon Phi Psi Omega
infty partial nabla ell hbar Re Im aleph emptyset varnothing forall exists nexists neg lnot top bot angle triangle square Box blacksquare bigstar prime complement checkmark degree surd dots ldots cdots vdots ddots
times div pm mp cdot ast star circ bullet cap cup vee wedge land lor setminus oplus otimes odot smallsetminus
le leq ge geq ne neq lt gt equiv sim simeq approx cong propto in notin ni subset supset subseteq supseteq subsetneq nsubseteq mid nmid parallel perp ll gg leqslant geqslant models vdash
to rightarrow leftarrow leftrightarrow Rightarrow Leftarrow Leftrightarrow longrightarrow longleftarrow longleftrightarrow Longrightarrow Longleftarrow Longleftrightarrow implies impliedby iff mapsto longmapsto hookrightarrow nearrow searrow uparrow downarrow
langle rangle lfloor rfloor lceil rceil lvert rvert lVert rVert lbrace rbrace lbrack rbrack vert Vert
sum prod int iint iiint oint bigcup bigcap bigoplus bigcirc colon`.split(/\s+/);
const CLASSES = ['mord', 'mop', 'mbin', 'mrel', 'mopen', 'mclose', 'mpunct', 'minner'];
/** Boîtes d'une commande : largeur, hauteur et profondeur mesurées dans l'arbre de KaTeX. */
function lire(nom, display) {
  const arbre = katex.__renderToHTMLTree(`${display ? '\\displaystyle ' : ''}\\${nom}`, { throwOnError: true });
  const base = arbre.children[0];
  let largeur = 0;
  let h = 0;
  let d = 0;
  let classe = 0;
  // Un opérateur binaire isolé devient un simple signe : sa classe se lit entre deux lettres.
  const milieu = katex.__renderToHTMLTree(`x\\${nom} x`).children[0].children.flatMap((b) => b.children);
  const vues = milieu.map((n) => (n.classes || []).find((x) => CLASSES.includes(x))).filter(Boolean);
  classe = Math.max(0, CLASSES.indexOf(vues.slice(1, -1).find((c) => c !== 'mord') || 'mord'));
  const visite = (n, k, nul) => {
    if (n.text !== undefined) {
      if (!nul) largeur += (n.width || 0) + (n.italic || 0);
      h = Math.max(h, n.height || 0);
      d = Math.max(d, n.depth || 0);
      return;
    }
    if ((n.classes || []).includes('mspace')) largeur += parseFloat(n.style?.marginRight || 0) || 0;
    if (n.style?.marginRight && !(n.classes || []).includes('mspace')) largeur += parseFloat(n.style.marginRight) || 0;
    const seul = nul || (n.classes || []).some((x) => /^[rlc]lap$/.test(x));
    for (const x of n.children || []) visite(x, k + 1, seul);
  };
  for (const x of base.children) if (!(x.classes || []).includes('strut')) visite(x, 0, false);
  return [classe, m(largeur), m(Math.max(h, base.height || 0)), m(Math.max(d, base.depth || 0))];
}
const grands = new Set(['sum', 'prod', 'int', 'iint', 'iiint', 'oint', 'bigcup', 'bigcap', 'bigoplus']);
const cmds = [...new Set(NOMS)].sort().map((n) => {
  const [c, w, h, d] = lire(n, false);
  const [, W, H, D] = grands.has(n) ? lire(n, true) : [0, w, h, d];
  return `("${n}",${c},${w},${h},${d},${W},${H},${D})`;
});
fs.writeFileSync(path.join(RACINE, 'engines/rust/math_engine/src/metriques.rs'), `//! Tables de mesure tirées de KaTeX ${katex.version} par \`scripts/metriques-katex.mjs\`. Ne pas modifier à la main.
//! Unité : le millième de cadratin. Signes : (code, chasse, hauteur, profondeur, italique).
//! Commandes : (nom, classe, chasse, hauteur, profondeur, puis les mêmes en grand format).
#![cfg_attr(rustfmt, rustfmt_skip)]

${tables.join('\n')}
pub static COMMANDES: &[(&str, u8, i16, i16, i16, i16, i16, i16)] = &[
${cmds.join(',\n')}
];
`);
console.log(`✓ metriques.rs (${cmds.length} commandes, KaTeX ${katex.version})`);
