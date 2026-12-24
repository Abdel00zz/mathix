// Diagrammes de flèches (tikz-cd, xy-pic), schémas d'algèbre, et moteur math des étiquettes.
import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import * as MT from '../vendor/mathix-tikz/mathix-tikz.js';
import { appelle, aReecrire } from '../assets/js/express/maths.js';
import { verifie } from '../assets/js/express/tikz-verif.js';

const R = String.raw;
const dessine = (code) => { const r = verifie(MT, code, { complet: true }); assert.deepEqual(r.erreurs, [], code); assert.deepEqual(r.ignores, [], code); };

test('tikz-cd : toutes les écritures de flèches', () => {
  for (const c of [
    R`\begin{tikzcd} G \arrow[r,"\varphi"] \arrow[d,two heads,"\pi"'] & \operatorname{im}\varphi \\ G/\ker\varphi \arrow[ur,hook,dashed,"\tilde\varphi"'] & \end{tikzcd}`,
    R`\begin{tikzcd}[row sep=scriptsize] & A \arrow[dl] \arrow[rr] \arrow[dd] & & B \arrow[dl] \arrow[dd] \\ C \arrow[rr, crossing over] \arrow[dd] & & D \\ & U \arrow[dl] \arrow[rr] & & V \arrow[dl] \\ M \arrow[rr] & & N \arrow[from=uu, crossing over]\\ \end{tikzcd}`,
    R`\[\begin{tikzcd} A && B \\ C && D \arrow["f", color={rgb,255:red,92;green,92;blue,214}, from=1-1, to=1-3] \arrow[""{name=0}, "g"', curve={height=18pt}, from=1-1, to=2-1] \arrow[""{name=1}, curve={height=-18pt}, from=1-1, to=2-1] \arrow[Rightarrow, from=0, to=1] \arrow["k"{description}, from=2-1, to=2-3]\end{tikzcd}\]`,
    R`\begin{tikzcd}[column sep=small] 0\rar & N \rar[hook,"i"] & G \rar[two heads,"p"] \arrow[loop above,"\sigma"] & G/N \rar \lar[bend left=40,dashed,"s"] & 0\end{tikzcd}`,
    R`\begin{tikzcd}[ampersand replacement=\&] A \arrow[r, shift left=2, "f"] \arrow[r, shift right=2, "g"'] \&[2em] B \\[1em] C \arrow[ru, maps to, "h" near start] \& \end{tikzcd}`,
  ]) dessine(c);
});

test('xy-pic : \\xymatrix et ses flèches coupées', () => {
  dessine(R`\xymatrix@C=1.6em@R=1.6em{ & K' \ar[rr] \ar[dl] \ar'[d][dd]^{e'} & & K \ar[dl] \ar[dd]|\hole \\ L' \ar[rr] \ar[dd]_{F'} & & L \ar[dd]^(.3){F} & \\ & P' \ar'[r][rr] \ar[dl] & & P \ar[dl] \\ Q' \ar[rr] & & Q & }`);
  dessine(R`\xymatrix{ A \ar@{->>}[r]^f \ar@/_1pc/[r]_g \ar@{=}[d] & B \ar@{^(->}[d]^-{i} \ar@(ur,dr) \\ C \ar@<1ex>[r] \ar@{.>}[r] & D }`);
});

test('export LaTeX : le code d’origine et ses extensions', () => {
  const cube = R`\xymatrix{ A \ar[dr]^f & B \ar'[dl][dl] \\ C & D }`, t = MT.versLatex(cube, {}, {}, { document: true });
  assert.ok(t.includes('\\usepackage[all]{xy}') && t.includes(`$${cube}$`) && !t.includes('tikzpicture'), t);
  assert.ok(!MT.versLatex(R`\[\begin{tikzcd} A \arrow[r] & B \end{tikzcd}\]`).includes('tikzpicture'));
  assert.match(MT.versLatex(R`\node {$\qty{3}{\metre}$};`), /siunitx/);
});

test('schémas d’algèbre et d’arithmétique', () => {
  for (const c of [R`\tableloi[nom=$\times$,modulo=5,classes,marque=1]{1,2,3,4}{\x*\y}`, R`\horloge[pas=3]{7}`, R`\horloge[fois=2,classes]{9}`, R`\treillis[marque={1,2,6,12}]{12}`, R`\crible{50}`, R`\pavage{21}{15}`, R`\produitmatrices[case=1-2]{1,2;3,4}{5,6;7,8}`, R`\application[nom=$f$,marque=1]{$e$,$a$}{$1$,$2$}{1/1,2/1}`]) dessine(c);
  assert.ok(verifie(MT, R`\produitmatrices{1,2}{1,2}`).erreurs.length, 'tailles incompatibles signalées');
});

test('repère gradué : axes nommés, unités, quadrillage', () => {
  for (const c of [R`\repere[complexe]{-1:5}{-1:4}`, R`\repere[pas=.5,sans grille]{0:3}{0:2}`, R`\repere[x=$t$,y=$v$,sans valeurs]{-2:2}{-2:2}`]) dessine(c);
  assert.ok(verifie(MT, R`\repere[pas=0]{0:3}{0:2}`).erreurs.length, 'pas nul signalé');
});

test('étiquettes : le moteur math réécrit ce que KaTeX ne connaît pas', async () => {
  const { instance } = await WebAssembly.instantiate(fs.readFileSync(new URL('../engines/math_engine.wasm', import.meta.url)), {});
  const lis = (tex) => appelle(instance.exports, { op: 'latex', tex }).tex;
  assert.notEqual(lis(R`\qty{3.5}{\metre\per\second}`), R`\qty{3.5}{\metre\per\second}`);
  assert.match(lis(R`\systeme{x+y=1,x-y=3}`), /array|cases|aligned/);
  assert.equal(lis('x^2'), 'x^2');
  // Toute commande que Rust réécrit fait charger le moteur, sauf celles sans objet dans une étiquette
  // et `\num`, que le moteur de figures écrit lui-même.
  const src = fs.readFileSync(new URL('../engines/rust/math_engine/src/latex.rs', import.meta.url), 'utf8');
  const L = [...src.slice(src.indexOf('COMMANDES'), src.indexOf('ENVIRONNEMENTS')).matchAll(/"(\w+)"/g)].map((m) => m[1]);
  const hors = ['num', 'label', 'ref', 'eqref', 'newcommand', 'renewcommand', 'intertext', 'shortintertext', 'begin', 'mathbb', 'vspace', 'hfill'];
  assert.deepEqual(L.filter((n) => !aReecrire(`\\${n}{a}`)), hors.filter((n) => L.includes(n)).sort((a, b) => L.indexOf(a) - L.indexOf(b)));
});
