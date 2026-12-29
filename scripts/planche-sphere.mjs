// Après npm run build, node scripts/planche-sphere.mjs <dossier de sortie>.
// Les ressources proviennent exclusivement du moteur et des polices du dépôt.
import { chromium } from 'playwright-core';
import { mkdir, writeFile } from 'node:fs/promises';
import { resolve } from 'node:path';
import assert from 'node:assert/strict';
import { SECTIONS } from '../engines/tikz/exemples-espace.js';

const dossier = resolve(process.argv[2] || 'dist/figures');
await mkdir(dossier, { recursive: true });
const cible = nom => resolve(dossier, nom);
const pageHTML = `<!doctype html>
<html lang="fr"><meta charset="utf-8"><title>Une sphère et un plan</title>
<link rel="stylesheet" href="/katex/katex.min.css">
<link rel="stylesheet" href="/mathix-tikz/mathix-tikz.css">
<script src="/katex/katex.min.js"></script>
<style>
@page{size:A4;margin:0}
*{box-sizing:border-box}
body{font:14px/1.45 "Helvetica Neue",Arial,sans-serif;color:#182e45;margin:auto;max-width:793px;padding:42px 46px;background:white;print-color-adjust:exact}
header{border-top:2px solid #177671;display:flex;justify-content:space-between;padding-top:12px}
header,b{font-size:11.5px;font-weight:650;letter-spacing:1.65px;color:#146965;text-transform:uppercase}
h1{font:39px/1.16 Georgia,serif;margin:23px 0 10px;letter-spacing:-.6px}
p{margin:0;color:#344e66}
main{display:grid;grid-template-columns:1fr 1fr;gap:25px 29px;margin:27px 0 30px}
section{border-top:1px solid #bacdd3;min-width:0}
h2{font:21px/1.2 Georgia,serif;margin:14px 0 5px}
h2 b{display:inline-block;font:600 13px "Helvetica Neue",Arial;letter-spacing:0;margin-right:10px;vertical-align:2px}
.dessin{display:grid;height:242px;align-items:center;grid-template-columns:minmax(0,1fr)}
.resultat{font-size:15px;margin:4px 0;color:#135c76}
section p{font-size:13.5px}
footer{border-top:1.5px solid #177671;padding-top:15px}
footer p{margin:6px 0 10px}
.calcul{font-size:17.5px;color:#162e48}
@media screen and (max-width:680px){
 body{padding:24px 18px}main{grid-template-columns:100%}h1{font-size:30px}header{letter-spacing:1px;font-size:10px}.dessin{height:auto;margin:12px 0}.calcul{font-size:14px}
}
</style>
<header><span>Géométrie dans l’espace</span><span>Mathix</span></header>
<h1>Une sphère et un plan</h1>
<p>La sphère <i>(S)</i> a pour centre <i>Ω</i> et pour rayon <i>R = 2</i>. Le point <i>H</i> est le projeté orthogonal de <i>Ω</i> sur le plan <i>(P)</i>.<br>Pour déterminer leur intersection, on compare la distance <i>d = ΩH</i> au rayon <i>R</i>.</p>
<main></main>
<footer>
<b>Calculer le rayon de la section</b>
<p>Dans la figure 03, <i>M</i> appartient au cercle de section. Le triangle <i>ΩHM</i> est rectangle en <i>H</i>.</p>
<div class="calcul"></div>
</footer></html>`;

const navigateur = await chromium.launch({ channel: process.env.CHROME_CHANNEL || 'chrome', headless: true });
try {
  const page = await navigateur.newPage({ viewport: { width: 794, height: 1122 }, deviceScaleFactor: 3 });
  page.on('pageerror', e => { throw e; });
  await page.route('**/*', route => {
    const chemin = new URL(route.request().url()).pathname;
    if (chemin === '/') return route.fulfill({ contentType: 'text/html', body: pageHTML });
    if (/^\/(mathix-tikz|katex)(\/fonts)?\/[\w.-]+\.(js|css|woff2?|wasm)$/.test(chemin)) {
      return route.fulfill({ path: resolve('vendor' + chemin) });
    }
    return route.abort();
  });
  await page.goto('https://mathix.invalid/');
  await page.evaluate(async modeles => {
    const MT = await import('/mathix-tikz/mathix-tikz.js');
    if (!await MT.chargerCoeur()) throw Error('Calcul Rust indisponible');
    MT.choisisKatex(katex, MT.CLAIR);
    const r = String.raw;
    const textes = [
      [r`d = 2{,}65 > R`, 'Le plan et la sphère n’ont aucun point commun.'],
      [r`d = R = 2`, 'Le plan touche la sphère en un seul point, H.'],
      [r`0 < d = 1{,}2 < R`, 'La section est un cercle de centre H et de rayon 1,6.'],
      [r`d = 0`, 'H et Ω coïncident. La section est un grand cercle de rayon 2.'],
    ];
    const figures = modeles.map(({ code, titre }, i) => {
      const section = document.createElement('section');
      section.innerHTML = `<h2><b>0${i+1}</b>${titre}</h2><div class="dessin"></div><div class="resultat"></div><p>${textes[i][1]}</p>`;
      document.querySelector('main').appendChild(section);
      katex.render(textes[i][0], section.querySelector('.resultat'));
      return new MT.Figure(section.querySelector('.dessin'), { code, fixe: true, police: 14.5, hauteurMax: 240, theme: 'clair' });
    });
    katex.render(r`\Omega M^2 = \Omega H^2 + HM^2 \quad \Longrightarrow\quad r = \sqrt{R^2-d^2} = \sqrt{2^2-1{,}2^2} = 1{,}6.`, document.querySelector('.calcul'));
    window.controle = async () => {
      await document.fonts.ready;
      return figures.map(f => {
        f.taille(true);
        const { superposees, barrees, coupees } = f.lisibilite();
        return { erreurs: f.message.textContent, superposees, barrees, coupees };
      });
    };
    window.grand = () => {
      for (const f of figures) f.detruit();
      document.body.replaceChildren();
      document.body.style.cssText = 'width:780px;padding:0;margin:0';
      const hote = document.createElement('div');
      document.body.appendChild(hote);
      figures.splice(0, figures.length, new MT.Figure(hote, { code: modeles[2].code, fixe: true, police: 25, hauteurMax: 620, theme: 'clair' }));
    };
  }, SECTIONS);
  const rapports = [await page.evaluate(() => window.controle())];
  await page.pdf({ path: cible('sphere-plan.pdf'), printBackground: true, preferCSSPageSize: true, tagged: true });
  await page.setViewportSize({ width: 390, height: 844 });
  rapports.push(await page.evaluate(() => window.controle()));
  await page.screenshot({ path: cible('mobile.png'), fullPage: true, scale: 'css' });
  await page.setViewportSize({ width: 800, height: 640 });
  await page.evaluate(() => window.grand());
  rapports.push(await page.evaluate(() => window.controle()));
  const dessin = page.locator('.mt-figure');
  await dessin.screenshot({ path: cible('sphere-secante.png') });
  await dessin.screenshot({ path: cible('apercu.png'), scale: 'css' });
  for (const f of SECTIONS) await writeFile(cible(f.id + '.tikz'), f.code + '\n');
  console.table(rapports.flat());
  for (const r of rapports.flat()) assert.deepEqual(r, { erreurs: '', superposees: 0, barrees: 0, coupees: 0 });
} finally {
  await navigateur.close();
}
