// node scripts/verifie-largeur.mjs [fichier.html] avec Chrome local.
import assert from 'node:assert/strict';
import { dirname, resolve } from 'node:path';
import { readFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright-core';

const fichier = resolve(process.argv[2] || 'dist/largeur-constante.html');
const dir = dirname(fichier);
const chrome = await chromium.launch({ channel: 'chrome', headless: true });
try {
  const page = await chrome.newPage({ viewport: { width: 1280, height: 940 }, offline: true });
  page.setDefaultTimeout(5000);
  const erreurs = [];
  page.on('pageerror', e => { erreurs.push(e.message); console.error(e.message); });
  page.on('request', r => { if (/^https?:/.test(r.url())) erreurs.push(r.url()); });
  const capture = nom => page.screenshot({ path: resolve(dir, nom + '.png'), fullPage: true });
  const poser = async valeur => {
    await page.locator('#position').evaluate((e, v) => {
      e.value = v;
      e.dispatchEvent(new Event('input'));
    }, valeur);
    await page.evaluate(() => new Promise(f => requestAnimationFrame(() => requestAnimationFrame(f))));
  };
  await page.goto(pathToFileURL(fichier).href);
  await page.waitForFunction(() => document.querySelector('#imprimer').onclick || !document.querySelector('#erreur').hidden);
  assert.equal(await page.innerText('#erreur'), '');
  await page.evaluate(() => Promise.all([document.fonts.ready, ...Array.from(document.images, im => im.decode())]));
  await capture('apercu');
  await page.pdf({ path: fichier.replace(/\.html$/, '.pdf'), printBackground: true, preferCSSPageSize: true });
  if (process.argv.includes('--video')) {
    const telechargement = page.waitForEvent('download', { timeout: 300000 });
    await page.click('#video');
    const mp4 = await telechargement;
    await mp4.saveAs(fichier.replace(/\.html$/, '.mp4'));
    console.log('Vidéo enregistrée.');
  }
  if (process.argv.includes('--video') || process.argv.includes('--lire-video')) {
    const controle = await chrome.newPage({ viewport: { width: 960, height: 540 }, offline: true });
    await controle.goto(pathToFileURL(fichier.replace(/\.html$/, '.mp4')).href);
    await controle.waitForSelector('video');
    const dimensions = await controle.locator('video').evaluate(v => {
      v.pause();
      v.controls = false;
      return [v.videoWidth, v.videoHeight, v.duration];
    });
    console.log('Vidéo lue dans Chrome', dimensions);
    assert.deepEqual(dimensions.slice(0, 2), [2560, 1440]);
    for (const t of [3, 39, 73, 94]) {
      await controle.locator('video').evaluate((v, x) => new Promise(ok => {
        v.onseeked = () => requestAnimationFrame(() => requestAnimationFrame(ok));
        v.currentTime = x;
      }), t);
      await controle.screenshot({ path: resolve(dir, 'projection-' + t + '.png') });
    }
    await controle.close();
  }
  await page.click('#courbes summary');
  await page.waitForSelector('#graphe svg');
  await poser(45);
  const trace = await page.locator('#graphe svg').first().innerHTML();
  await capture('graphe');
  await poser(180);
  assert.notEqual(await page.locator('#graphe svg').first().innerHTML(), trace);
  await page.click('#courbes summary');
  await page.click('#retour');
  await page.click('#apres');
  assert.equal(await page.innerText('output'), '90°');
  await page.click('#avant');
  assert.equal(await page.innerText('output'), '0°');
  await page.click('#jouer');
  await page.waitForFunction(() => document.querySelector('#position').valueAsNumber > 0.5);
  await page.click('#jouer');
  assert.equal(await page.getAttribute('#jouer', 'aria-label'), 'Lire');
  for (let pas = 1; pas < 14; pas++) {
    await page.click('#apres');
    await page.waitForSelector('#dessin canvas');
    if (pas === 13) assert.ok(await page.locator('#apres').isDisabled());
  }
  for (const [i, poses] of [[1, [2.1, 7.25, 15.25, 23.05]], [2, [3, 16.1, 22]], [3, [11, 19]]]) {
    await page.locator('nav button').nth(i).click();
    await page.waitForSelector('#dessin canvas');
    for (const t of poses) {
      await poser(t);
      await page.locator('#scene').screenshot({ path: resolve(dir, 'scene-' + i + '-' + t + '.png') });
    }
  }
  await page.setViewportSize({ width: 390, height: 844 });
  for (const i of [0, 1, 2, 3]) {
    await page.locator('nav button').nth(i).click();
    await page.waitForSelector('#dessin canvas');
    if (!i) await page.click('#courbes summary');
    await page.click('#preuve summary');
    await capture('mobile-' + i);
    assert.equal(await page.evaluate(() => document.documentElement.scrollWidth), 390);
  }
  assert.equal(await page.locator('.katex-error,.mt-erreur:visible,#erreur:visible').count(), 0);
  if (process.argv.includes('--atelier')) {
    // Vérifier le module et le WASM réellement distribués dans le Studio.
    await page.addStyleTag({ path: 'assets/min/app.min.css' });
    await page.addScriptTag({ path: 'vendor/katex/katex.min.js' });
    const cartes = await page.evaluate(async ({ code, wasm }) => {
      const { ouvreManim } = await import('data:text/javascript;base64,' + code);
      const dlg = await ouvreManim('data:application/wasm;base64,' + wasm);
      return Array.from(dlg.querySelectorAll('.atl-carte'))
        .filter(b => b.title.includes('Largeur constante') && b.querySelector('.atl-mini svg'))
        .map(b => b.dataset.n);
    }, {
      code: readFileSync('assets/min/atelier-manim.min.js').toString('base64'),
      wasm: readFileSync('vendor/mathix-tikz/manim_engine.wasm').toString('base64'),
    });
    assert.equal(cartes.length, 4);
    for (const [i, n] of cartes.entries()) {
      await page.locator(`.atl-carte[data-n="${n}"]`).evaluate(b => b.click());
      await page.waitForFunction(id => document.querySelector('.atl-texte').value.includes('class ' + id + '('), ['Largeur', 'ConstructionReuleaux', 'ReuleauxCarre', 'Barbier'][i]);
      await page.waitForSelector('.atm-scene canvas');
      await page.locator('.atm-scene .piste').scrollIntoViewIfNeeded();
      await page.waitForTimeout(250);
      if (!i) {
        const angle = page.locator('.atm-scene input[type=range]');
        await angle.fill('180');
        await page.waitForSelector('.atm-scene math');
        await angle.fill('45');
        assert.equal(await page.innerText('.atm-scene output'), '45');
        assert.equal(await page.getAttribute('.atm-scene .piste', 'aria-valuenow'), '3.0');
        assert.equal(await page.getAttribute('.atm-scene .joue', 'aria-label'), 'Lire la scène');
      } else {
        await page.locator('.atm-scene .piste').click({ position: { x: 150, y: 22 } });
      }
      await page.waitForTimeout(120);
      assert.equal(await page.locator('#atm-etat.faux').count(), 0);
      await page.screenshot({ path: resolve(dir, `studio-${i}.png`) });
    }
    console.log('Studio vérifié avec les quatre modèles.');
  }
  assert.deepEqual(erreurs, []);
  console.log('Lecture, navigation, courbe TikZ, formules, impression et largeur de 390 px vérifiées hors ligne.');
} finally { await chrome.close(); }
