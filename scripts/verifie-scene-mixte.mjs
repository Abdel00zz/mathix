// Contrôle de l'aperçu autonome créé par demo-scene-mixte.mjs.
// node scripts/verifie-scene-mixte.mjs [fichier.html] [dossier des captures]
import { chromium } from 'playwright-core';
import { pathToFileURL } from 'node:url';
import { resolve } from 'node:path';
import assert from 'node:assert/strict';

const url = pathToFileURL(resolve(process.argv[2] || 'dist/scene-mixte.html')).href;
const dossier = process.argv[3];
const navigateur = await chromium.launch({ channel: process.env.CHROME_CHANNEL || 'chrome', headless: true });
try {
  for (const largeur of [1080, 640, 390, 320]) {
    const p = await navigateur.newPage({ viewport: {width:largeur, height:860}, deviceScaleFactor:2, hasTouch:largeur < 500 });
    const erreurs = [];
    p.on('pageerror', e => erreurs.push(e.message));
    p.on('request', r => { if (r.url().startsWith('http')) erreurs.push(r.url()); });
    await p.context().setOffline(true);
    p.setDefaultTimeout(4500);
    await p.goto(url);
    const q = s => p.locator(s);
    const instant = ms => q('input[type=range]').evaluate((e, t) => {
      e.value = t;
      e.dispatchEvent(new Event('input', {bubbles:true}));
    },ms);
    const photo = async nom => {
      if (dossier) await p.screenshot({path:resolve(dossier,`${nom}-${largeur}.png`), fullPage:true, scale:'css'});
    };
    await q('.point').waitFor();
    await p.evaluate(() => document.fonts.ready);
    assert.equal(await q('.point').count(),1);
    await photo('scene');
    await instant(1000);
    assert.equal(await q('.position span').textContent(),'(2 ; 1)');
    await q('.plus').click();
    await p.waitForTimeout(440);
    assert.equal(await q('.zoom').textContent(),'113 %');
    const centre = await q('.centre').boundingBox(), lettre = await q('.lettre').boundingBox();
    assert.ok(lettre.y + lettre.height < centre.y);
    const x = centre.x + centre.width / 2, y = centre.y + centre.height / 2;
    if (largeur < 500) {
      const devtools = await p.context().newCDPSession(p);
      const tactile = (type,points) => devtools.send('Input.dispatchTouchEvent',{type, touchPoints:points});
      await tactile('touchStart',[{x,y}]);
      await tactile('touchMove',[{x:largeur-2,y:y+65}]);
      await tactile('touchEnd',[]);
    } else {
      await p.mouse.move(x,y);
      await p.mouse.down();
      await p.mouse.move(largeur-2,y+65,{steps:5});
      await p.mouse.up();
    }
    await p.waitForTimeout(90);
    assert.equal(await q('.position span').textContent(),'(4 ; 1)');
    await photo('glissement');
    await q('.jouer').click();
    await p.waitForTimeout(180);
    assert.ok((await q('input').inputValue()) > 1000);
    await q('.moins').click();
    await p.waitForTimeout(210);
    assert.equal(await q('.jouer').getAttribute('aria-label'),'Pause');
    await instant(1500);
    assert.equal(await q('.position span').textContent(),'(3,5 ; 1)');
    assert.equal(await q('.conseil b').textContent(),'Après votre geste');
    await instant(500);
    await q('.centre').click();
    await instant(1000);
    assert.equal(await q('.position span').textContent(),'(4 ; 1)');
    await q('.plus').click();
    await q('.plus').click();
    await p.waitForTimeout(460);
    const haut = await q('.lettre').boundingBox(), camera = await q('.camera').boundingBox();
    assert.ok(haut.y > camera.y + camera.height, 'La lettre doit rester sous les commandes');
    await instant(2100);
    await q('.jouer').click();
    await p.waitForTimeout(230);
    await q('.point').press('Home');
    assert.ok(Number(await q('input').inputValue()) >= 2300, 'Le geste a lieu pendant la pause');
    await q('.retour').click();
    await q('.point').press('End');
    assert.equal(await q('.position span').textContent(),'(4 ; 1)');
    await q('.retour').click();
    await instant(1000);
    assert.equal(await q('.position span').textContent(),'(2 ; 1)');
    await q('.code').click();
    await photo('sources');
    const champ = q('textarea').nth(1);
    const initial = await champ.inputValue();
    await champ.fill(initial + '\nself.remove(p)');
    await q('.appliquer').click();
    await q('.alerte').waitFor();
    assert.match(await q('.info').textContent(), /Manim, ligne 5/);
    assert.equal(await q('.position span').textContent(),'(2 ; 1)');
    await champ.fill(initial.replace('run_time=2','run_time=4'));
    await q('.appliquer').click();
    await q('input[max="5400"]').waitFor({state:'attached'});
    await instant(1000);
    assert.equal(await q('.position span').textContent(),'(1,5 ; 1)');
    assert.ok(await p.evaluate(() => document.documentElement.scrollWidth <= innerWidth));
    assert.deepEqual(erreurs,[]);
    console.log(largeur, 'px, hors ligne — lecture, zoom, saisie, reprise, clavier, édition et diagnostics OK');
    await p.close();
  }
  await verifierAtelier(navigateur);
} finally {
  await navigateur.close();
}

// Essayer le chemin de distribution réel sans compte ni opération de publication.
async function verifierAtelier(navigateur) {
  const p = await navigateur.newPage({viewport:{width:1280,height:840}});
  const erreurs = [], requetes = [];
  p.setDefaultTimeout(8000);
  p.on('pageerror', e => erreurs.push(e.message));
  await p.route('**/*', route => {
    const u = new URL(route.request().url());
    if (u.origin !== 'https://mathix.invalid') return route.abort();
    if (u.pathname === '/') return route.fulfill({contentType:'text/html',body:`<!doctype html>
      <meta charset="utf-8"><link rel="stylesheet" href="/assets/min/app.min.css">
      <link rel="stylesheet" href="/vendor/katex/katex.min.css"><script src="/vendor/katex/katex.min.js"></script>`});
    if (u.pathname.endsWith('scene_mixte.wasm')) requetes.push(u.search);
    if (!/^\/(vendor\/(katex|mathix-tikz)\/|assets\/(min|fonts)\/|engines\/math_engine\.wasm)/.test(u.pathname)) return route.abort();
    return route.fulfill({path:resolve('.' + u.pathname)});
  });
  await p.goto('https://mathix.invalid/');
  await p.evaluate(async () => {
    const { ouvreAtelier } = await import('/assets/min/atelier-tikz.min.js');
    await ouvreAtelier({ mode:'voir', figures:[], code:'\\draw (0,0) -- (1,1);',
      moteur:'/vendor/mathix-tikz/mathix-tikz.js?v=3.8.0',
      tex: s => window.katex.renderToString(s,{throwOnError:false}) });
  });
  assert.deepEqual(requetes,[]);
  const volet = p.locator('dialog[aria-label="Atelier TikZ et Manim"]');
  for (const width of [1280,390]) {
    await p.setViewportSize({width,height:840});
    await p.locator('[data-a=mixte]').click();
    await volet.locator('.point').waitFor();
    assert.equal(await volet.locator('.position span').textContent(),'(1 ; 1)');
    await volet.evaluate(async el => { await Promise.all(el.getAnimations().map(a => a.finished)); });
    if (dossier) await p.screenshot({path:resolve(dossier,`atelier-${width}.png`)});
    await volet.locator('.fermer').click();
    await volet.waitFor({state:'detached'});
  }
  assert.deepEqual(requetes,['?v=3.8.0']);
  assert.deepEqual(erreurs,[]);
  console.log('Atelier — chargement différé du WASM versionné, fermeture et réouverture OK');
  await p.close();
}
