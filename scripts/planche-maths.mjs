// node scripts/planche-maths.mjs <dossier> après npm run build
import { mkdir, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import assert from 'node:assert/strict';
import { avecPage } from './figure-navigateur.mjs';
import { ALGEBRE } from '../engines/tikz/exemples-algebre.js';
import { ANALYSE } from '../engines/tikz/exemples-analyse.js';
import { DIFFERENTIELLE } from '../engines/tikz/exemples-differentielle.js';

const dossier = resolve(process.argv[2] || 'dist/figures');
await mkdir(dossier, { recursive: true });
const r = String.raw;
const themes = [
  ['Groupes de Galois', 'Comment les symétries des racines révèlent-elles les corps intermédiaires ?',
    ['galois-cubique', r`\alpha=\sqrt[3]{2},\quad\omega=e^{2\pi i/3}`,
      'Sur les trois racines, σ agit par rotation de 120° et fixe ω. La conjugaison complexe τ échange les deux racines non réelles et fixe α.',
      'Le cycle et la transposition engendrent les six permutations. Le groupe de Galois du corps de décomposition est donc isomorphe à S₃.',
      r`\operatorname{Gal}(\mathbb Q(\alpha,\omega)/\mathbb Q)\simeq S_3`],
    ['galois-corps-fixes', r`K=\mathbb Q(\sqrt{2},\sqrt{3})`,
      'Dans chaque cadre, le sous-groupe du bas fixe le corps du haut point par point. Les automorphismes σ₂ et σ₃ changent le signe de √2 et de √3 respectivement.',
      'Au centre, le double changement de signe laisse le produit √6 inchangé. En montant dans le diagramme, les corps grandissent et les sous-groupes diminuent.',
      r`K^{\langle\sigma_2\sigma_3\rangle}=\mathbb Q(\sqrt{6})`]],
  ['Groupes quotients', 'Comment reconnaître deux éléments qui représentent la même classe ?',
    ['quotient-cadran', r`H=\{\bar 0,\bar 3,\bar 6,\bar 9\}`,
      'Sur le cadran, ajouter 3 fait avancer d’un quart de tour. Partir de 0 donne les quatre sommets du carré bleu. Deux autres carrés apparaissent en partant de 1 et de 2.',
      'Deux sommets du même carré ont le même reste modulo 3. Chaque carré représente un élément du quotient. Le reste identifie cet élément dans ℤ/3ℤ.',
      r`(\mathbb Z/12\mathbb Z)/H\simeq\mathbb Z/3\mathbb Z`],
    ['quotient-reseau', r`\pi(x,y)=y-x`,
      'Sur le quadrillage, un pas vers la droite suivi d’un pas vers le haut conserve la différence des coordonnées. Chaque diagonale de points entiers forme une classe.',
      'Tous les entiers sont atteints. La diagonale verte est le noyau de la projection. Le quotient a donc un élément pour chaque entier.',
      r`\mathbb Z^2/\langle(1,1)\rangle\simeq\mathbb Z`]],
  ['Fonctions de deux variables', 'Comment reconnaître un point selle sur la surface et sur sa carte de niveaux ?',
    ['selle-directions', r`f(x,y)=\frac{xy}{2}`,
      'À l’origine, les deux dérivées partielles sont nulles. En suivant la courbe orange, on monte de part et d’autre de O. En suivant la bleue, on descend.',
      'Aussi près de l’origine que l’on veut, la fonction prend des valeurs positives et négatives. Le point O est un point selle.',
      r`f(t,t)=\frac{t^2}{2},\qquad f(t,-t)=-\frac{t^2}{2}`],
    ['selle-niveaux', r`C_c=\{(x,y)\mid xy=2c\}`,
      'Vue de dessus, chaque coupe horizontale donne une courbe de niveau. Les traits forts montrent les niveaux 1 et −1. Les traits fins correspondent aux valeurs absolues ½ et 2.',
      'Lorsque le niveau change de signe, les deux branches passent dans les quadrants voisins. À la hauteur zéro, la coupe se réduit aux deux axes.',
      r`C_0=\{x=0\}\cup\{y=0\}`]],
  ['Géométrie différentielle', 'Comment mesurer la courbure d’une courbe puis celle d’une surface ?',
    ['osculateur-parabole', r`y=\frac{x^2}{2},\quad P=(1,\tfrac12)`,
      'Le cercle vert et la parabole bleue partagent en P la tangente orange et la même courbure. Le centre C du cercle osculateur se situe sur la normale N.',
      'En P, la dérivée et la dérivée seconde valent 1. Le rayon est l’inverse de la courbure. On obtient ρ = 2√2 et C = (−1, 5/2).',
      r`\kappa(P)=\frac{|f''(1)|}{(1+f'(1)^2)^{3/2}}=\frac{1}{2\sqrt2}`],
    ['triangle-geodesique', r`R=3,\qquad K=1/R^2`,
      'Chaque côté est un quart de grand cercle. Le triangle couvre un huitième de la sphère. Chacun des angles vaut π/2. Leur somme dépasse donc de π/2 celle d’un triangle du plan.',
      'Le théorème de Gauss–Bonnet relie cet excès à la courbure de Gauss K. Ici K est constante. L’excès vaut K fois l’aire du triangle.',
      r`\mathcal A=R^2\left(\frac{3\pi}{2}-\pi\right)=\frac{9\pi}{2}`]],
];
const modeles = [...ALGEBRE, ...ANALYSE, ...DIFFERENTIELLE];
const contenu = themes.map(([titre, question, ...parties], i) => `
<article>
  <header><span>Mathix &nbsp; / &nbsp; Figures mathématiques</span><span>0${i+1} &nbsp; / &nbsp; 04</span></header>
  <h1>${titre}</h1><p class="question">${question}</p>
  ${parties.map(([id, formule, p, q, resultat], j) => `
  <section>
    <h2><b>0${i*2+j+1}</b>${modeles.find(f => f.id === id).titre}</h2>
    <div class="grille">
      <figure id="${id}"></figure>
      <aside><div class="math">${formule}</div><p>${p}</p><p>${q}</p>
      <div class="math resultat">${resultat}</div></aside>
    </div>
  </section>`).join('')}
</article>`).join('');
const html = `<!doctype html><html lang="fr"><meta charset="utf-8">
<title>Mathix · Huit figures mathématiques</title>
<link rel="stylesheet" href="/katex/katex.min.css"><link rel="stylesheet" href="/mathix-tikz/mathix-tikz.css">
<script src="/katex/katex.min.js"></script>
<style>
@page{size:A4;margin:0}*{box-sizing:border-box}
body{margin:0;background:white;font:15px/1.52 'Helvetica Neue',Arial,sans-serif;color:#182e45;print-color-adjust:exact}
article{padding:43px 46px 0;max-width:793px;margin:auto;break-after:page}article:last-child{break-after:auto}
header{border-top:2px solid #14746e;display:flex;justify-content:space-between;padding-top:12px}
header,b{color:#126862;font-size:11px;font-weight:650;letter-spacing:1.6px;text-transform:uppercase}
h1{font:40px/1.15 Georgia,serif;letter-spacing:-.75px;margin:23px 0 8px}
p{margin:12px 0;color:#344e66;text-wrap:pretty}
.question{font-size:16px;margin:0 0 31px}
section{border-top:1px solid #bbcfd4;margin-bottom:24px;break-inside:avoid}
h2{font:23px/1.2 Georgia,serif;margin:18px 0 6px}
h2 b{font:600 13px 'Helvetica Neue',Arial;letter-spacing:.2px;vertical-align:3px;margin-right:12px}
.grille{display:grid;grid-template-columns:360px 1fr;align-items:center;gap:26px;min-height:363px}
figure{min-width:0;margin:0}aside{padding:10px 0;min-width:0}
.math{color:#145772;font-size:16px}.resultat{padding-top:13px;margin-top:17px;border-top:1px solid #d4e0e4;color:#126862}
@media screen and (max-width:715px){
article{padding:21px 18px}header{letter-spacing:.4px;font-size:10px}
h1{font-size:29px}h2{font-size:21px}.grille{grid-template-columns:100%;gap:8px}figure{margin-top:12px}
}
</style>${contenu}</html>`;

await avecPage(html, async page => {
  await page.evaluate(async modeles => {
    for (const item of document.querySelectorAll('.math')) katex.render(item.textContent, item);
    const figures = modeles.map(({ id, code }) => new MT.Figure(document.getElementById(id), {
      code, fixe: true, theme: 'clair', police: 15, hauteurMax: 347,
    }));
    window.controle = async () => {
      await document.fonts.ready;
      return figures.map(f => {
        f.taille(true);
        const { superposees, barrees, coupees } = f.lisibilite() || {};
        return { exemple: f.hote.id, erreur: f.message.textContent, ignores: f.scene?.ignores.join(', '), superposees, barrees, coupees };
      });
    };
  }, modeles);
  const rapports = await page.evaluate(() => window.controle());
  await page.pdf({ path: resolve(dossier, 'mathematiques.pdf'), printBackground: true, preferCSSPageSize: true, tagged: true });
  await page.setViewportSize({ width: 390, height: 844 });
  rapports.push(...await page.evaluate(() => window.controle()));
  await page.screenshot({ path: resolve(dossier, 'atlas-mobile.png'), fullPage: true, scale: 'css' });
  for (const f of modeles) await writeFile(resolve(dossier, f.id + '.tikz'), f.code + '\n');
  console.table(rapports);
  for (const f of rapports) {
    assert.equal(f.erreur || f.ignores, '', f.exemple);
    assert.equal(f.barrees + f.coupees + f.superposees, 0, f.exemple);
  }
});
