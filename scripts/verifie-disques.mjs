// Après node scripts/video-page.mjs disques-roulants, vérifier la page hors ligne.
import { chromium } from 'playwright-core';
import { mkdirSync } from 'node:fs';
import assert from 'node:assert/strict';

const dossier = 'dist/controle-disques';
mkdirSync(dossier, { recursive: true });
const url = new URL('../dist/video-disques-roulants.html', import.meta.url).href;
const navigateur = await chromium.launch({ channel: 'chrome', headless: true });
const erreurs = [];
const cadres = { large: [1360, 800], mobile: [390, 844], tablette: [1024, 768], etroit: [320, 660] };

async function ouvre(format, libre = false) {
  const [width, height] = cadres[format];
  const p = await navigateur.newPage({ viewport: { width, height }, hasTouch: width < 500, offline: true, reducedMotion: 'reduce' });
  p.setDefaultTimeout(5000);
  p.on('pageerror', e => { console.error(e.message); erreurs.push(e.message); });
  p.on('console', msg => { if(msg.type() === 'error') { console.error(msg.text().slice(0, 200)); erreurs.push(msg.text().slice(0, 200)); } });
  await p.addInitScript(libre => {
    localStorage.setItem('mathix-video-son', '2');
    if (libre) localStorage.setItem('mathix-video-disques-roulants', JSON.stringify({'piste-0':1, 'empreinte-0':1, 'centre-0':1, 'pieces-0':1}));
  }, libre);
  await p.goto(url);
  await p.waitForSelector('html[data-pret]');
  return p;
}

async function photo(p, nom) {
  await p.waitForTimeout(135);
  await p.screenshot({ path: `${dossier}/${nom}.png` });
  const info = await p.evaluate(() => [document.body.scrollWidth, document.body.scrollHeight, document.querySelector('#page').dataset.mode, document.querySelector('.badge')?.textContent, document.querySelector('.piste').ariaValueNow, document.querySelector('.katex-error')?.textContent]);
  if(info[5]) erreurs.push(info[5]);
  const coupes = await p.locator('.encadre,.badge,.question .jeu,.lignes').evaluateAll(elements =>
    elements.filter(e => {
      const b = e.getBoundingClientRect();
      return b.right > innerWidth + 1 || b.left < -1;
    }).map(e=>e.className));
  if (coupes.length) erreurs.push(nom + ' hors cadre ' + coupes.join(', '));
  console.log(nom, info.join(' '));
}
async function vise(p, t) {
  await p.locator('.piste').evaluate((e, s) => {
    const r = e.getBoundingClientRect(), d = 26 * parseFloat(getComputedStyle(document.documentElement).fontSize) / 16;
    const clientX = r.left + d + (r.width - 2 * d) * s / 140;
    e.dispatchEvent(new PointerEvent('pointerup', { clientX, bubbles:true }));
  }, t);
  await p.waitForTimeout(85);
}
async function commence(p) {
  await p.locator('.affiche .suite').click();
  await p.waitForSelector('[data-mode=film]');
}
async function planche(format, dates) {
  const p = await ouvre(format,true);
  await photo(p,format+'-debut');
  await commence(p);
  await p.locator('.astre').evaluate(e=>e.click());
  for (const t of dates) { await vise(p,t); await photo(p,format+'-'+t); }
  await p.close();
}
try {
  if (process.argv[2] === 'experience') {
    for (const format of ['mobile','large','etroit']) {
      const p = await ouvre(format);
      await photo(p,format+'-couverture');
      await labo(p, format);
      await p.close();
    }
  } else if (process.argv.length > 2) await planche(process.argv[2], process.argv.slice(3).map(Number));
  else {
    await parcours();
    await planche('etroit', [11, 33, 51, 65, 103, 125, 138]);
    await planche('tablette', [11, 34, 64, 102, 125]);
  }
  assert.deepEqual(erreurs, []);
} finally { await navigateur.close(); }

async function parcours() {
  for (const format of ['large','mobile']) {
    const p = await ouvre(format);
    const scene = p.locator('.film.la canvas[role="img"]');
    const etat = (classe) => p.waitForSelector('.question.' + classe);
    const suite = async () => {
      await p.locator('.gagne .suite').click();
      await p.waitForSelector('[data-mode=film]');
    };
    const fin = async (t, type) => {
      await p.locator('.astre[data-icone="pause"]').evaluate(e=>e.click());
      await vise(p, t - 0.28);
      await p.locator('.astre[data-icone="joue"]').evaluate(e=>e.click());
      await etat(type);
      assert.equal(await p.locator('.piste').getAttribute('aria-valuenow'), String(t));
      await photo(p,format + '-q' + t);
    };
    await photo(p,format+'-couverture');
    await commence(p);
    if (format === 'large') await camera(p);
    await fin(35,'choix');
    await p.locator('.jeu button').first().click();
    await p.waitForSelector('.faux');
    await p.locator('.jeu button').nth(1).click();
    await suite();
    await fin(70,'image');
    if (format === 'large') {
      await p.keyboard.press('ArrowDown');
      await p.waitForSelector('.faux');
      await p.setViewportSize({width:390,height:844});
      await p.waitForTimeout(600);
      await p.setViewportSize({width:1360,height:800});
      await p.waitForTimeout(600);
      await p.keyboard.press('ArrowUp');
      await p.keyboard.press('ArrowUp');
    } else {
      const b = await scene.boundingBox();
      const x = b.x + b.width / 2, y = b.y + b.height * (0.5 + 2.4 / 8.6);
      const client = await p.context().newCDPSession(p);
      const touche = (type, touchPoints) => client.send('Input.dispatchTouchEvent',{ type, touchPoints });
      await touche('touchStart', [{x,y}]);
      for (let i=1;i<=6;i++) await touche('touchMove', [{x,y:y-b.height*i*0.8/(6*8.6)}]);
      await touche('touchEnd', []);
    }
    await p.waitForSelector('.gagne');
    await photo(p,format + '-deplace');
    await suite();
    await fin(105,'completer');
    for (const i of [0,2,3,4]) await p.locator('.jeu .mots button').nth(i).click();
    await suite();
    await fin(140,'ecrire');
    await p.locator('input').fill('2,5');
    await p.keyboard.press('Enter');
    await p.waitForSelector('.faux');
    await p.locator('input').fill(format==='large' ? '7/2' : '3,5');
    await p.keyboard.press('Enter');
    await p.locator('.gagne .suite').click();
    await p.waitForSelector('[data-mode=bilan]');
    await photo(p,format+'-bilan');
    await labo(p, format);
    await p.getByText('Refaire les questions').click();
    await p.waitForSelector('[data-mode=film]');
    await vise(p,138);
    assert.equal(await p.locator('.piste').getAttribute('aria-valuenow'),'35');
    await p.close();
  }
}

async function labo(p, format) {
  await p.getByText('Expérience libre').click();
  const entree = p.locator('.experience input');
  await entree.first().focus();
  await p.keyboard.press('ArrowLeft');
  assert.equal(await entree.first().inputValue(), '1.5');
  assert.equal(await p.locator('.experience-mesure').textContent(),'0 tour');
  await entree.last().focus();
  await p.keyboard.press('End');
  assert.equal(await p.locator('.experience-mesure').textContent(),'2,5 tours');
  await photo(p,format+'-essai');
  await entree.last().focus();
  await p.keyboard.press('Home');
  await p.locator('.experience .suite').click();
  await p.waitForTimeout(580);
  await p.locator('.experience .suite').click();
  assert.ok(+await entree.last().inputValue() > 0);
  await entree.last().focus();
  await p.keyboard.press('End');
  await p.keyboard.press('Escape');
  await p.waitForSelector('.experience',{state:'detached'});
}

async function camera(p) {
  await p.locator('.astre').evaluate(e=>e.click());
  await p.emulateMedia({reducedMotion:'no-preference'});
  await vise(p,5.9);
  const centre = () => p.locator('.toile').evaluate(e => { const r=e.getBoundingClientRect(); return r.x+r.width/2; });
  const avant = await centre();
  await vise(p,10.7);
  await p.waitForTimeout(1340);
  const apres = await centre();
  assert.ok(apres < avant-170, 'La caméra doit libérer la partie droite');
  const badge = p.locator('.phrase:not(.part) .badge');
  assert.equal(await badge.textContent(),'Définition 1');
  assert.equal(await badge.locator('svg, img').count(),0);
  assert.ok((await badge.boundingBox()).x >= 675);
  await photo(p,'large-glissement');
  await vise(p,18.6);
  await p.waitForTimeout(1240);
  assert.ok(Math.abs((await centre())-avant)<1);
  await p.emulateMedia({reducedMotion:'reduce'});
  await p.locator('.astre').evaluate(e=>e.click());
}

