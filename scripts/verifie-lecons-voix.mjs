// Contrôle hors connexion des pages autonomes et du marque-page local.
import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { mkdirSync } from 'node:fs';

const dossier = 'dist/controle-lecteur';
mkdirSync(dossier, { recursive: true });
const chrome = await chromium.launch({channel:'chrome', headless:true});
try {
  for (const id of process.argv.slice(2)) {
    const source = new URL(`../dist/video-${id}.html`, import.meta.url).href;
    const erreurs = [];
    for (const [width, height] of [[390,844], [1250,780]]) {
      const p = await chrome.newPage({offline: true, viewport:{width,height}, reducedMotion: width === 390 ? 'reduce' : 'no-preference'});
      p.setDefaultTimeout(12000);
      p.on('pageerror', e => erreurs.push(e.message));
      p.on('console', e => {if (e.type() === 'error') erreurs.push(e.text());});
      await p.addInitScript(() => {
        const debut = AudioBufferSourceNode.prototype.start;
        window.voix = [];
        AudioBufferSourceNode.prototype.start = function(...args) {
          if (args.length===3 && this.buffer?.duration>8) { window.voix.push([args[1], args[2]]); window.contexte = this.context; window.debutSon = this.context.currentTime; }
          return debut.apply(this,args);
        };
        speechSynthesis.speak = () => { throw Error('La voix système ne doit pas intervenir'); };
      });
      const image = async nom => {
        await p.waitForTimeout(width === 390 ? 170 : 620);
        await p.screenshot({path: `${dossier}/${id}-${width}-${nom}.png`});
        const hors = await p.evaluate(() => [...document.querySelectorAll('.chapitre,.pied button,.lancement button,.bas-plan .action,.affiche h1')].filter(b => {
          const r = b.getBoundingClientRect();
          return r.width && (r.left < -1 || r.right > innerWidth+1 || b.scrollWidth>b.clientWidth+2);
        }).map(b => b.className));
        assert.deepEqual(hors, []);
      };
      const position = () => p.evaluate(c => JSON.parse(localStorage.getItem(c)), `mathix-video-${id}-position`);
      const menu = p.locator('.sommaire[open]');
      const pret = () => p.waitForSelector('html[data-pret]');
      const accueil = p.locator('.affiche .suite');
      await p.goto(source);
      await pret();
      assert.equal(await p.locator('#page').getAttribute('data-voix'), 'oui');
      await image('accueil');
      await p.locator('.affiche .ouvrir-plan').click();
      const n = await menu.locator('.chapitre').count();
      assert.ok(n >= 5);
      assert.equal(await menu.locator('.chapitre svg,header p').count(), 0);
      assert.equal(await menu.locator('.repere').last().textContent(), String.fromCharCode(64+n)+'.');
      assert.equal(await menu.locator('.chapitre:disabled').count(), n-1);
      await image('sommaire');
      await p.keyboard.press('Escape');
      await menu.waitFor({state:'hidden'});
      await accueil.click();
      await p.waitForFunction(() => window.voix.length === 1);
      await p.waitForFunction(() => window.contexte.currentTime > window.debutSon + .7);
      const lecture = p.locator('.transport .lecture');
      await lecture.click();
      const pause = await position();
      assert.ok(pause.voix.lu>0 && pause.temps>0, JSON.stringify(pause));
      assert.equal(await lecture.getAttribute('data-icone'),'joue');
      await image('pause');
      await p.locator('.pied .ouvrir-plan').click();
      await p.keyboard.press('Escape');
      await menu.waitFor({state:'hidden'});
      assert.equal(await lecture.getAttribute('data-icone'),'joue');
      await p.locator('.arreter').click();
      await accueil.waitFor();
      assert.equal(await accueil.innerText(),'Reprendre');
      assert.deepEqual(await position(),pause);
      await p.reload();
      await pret();
      await image('reprise');
      assert.equal(await accueil.innerText(),'Reprendre');
      await accueil.click();
      await p.waitForFunction(() => window.voix.length>0);
      const offset = await p.evaluate(() => window.voix[0][0]);
      assert.ok(Math.abs(offset-pause.voix.lu)<.05,JSON.stringify([offset,pause]));
      await p.locator('.pied .ouvrir-plan').click();
      await menu.locator('.bas-plan .action').click();
      await p.waitForFunction(() => window.voix.length>1);
      const t = await p.locator('.piste').boundingBox();
      await p.mouse.click(t.x+t.width-4,t.y+t.height/2);
      await p.locator('.question').waitFor();
      await p.locator('.lecture[data-icone=pause]').waitFor();
      await p.waitForTimeout(280);
      await lecture.click();
      const question = await position();
      assert.ok(question.voix.lu > 0);
      assert.equal(await lecture.getAttribute('data-icone'), 'joue');
      await p.locator('.arreter').click();
      await accueil.waitFor();
      await p.reload(); await pret(); await accueil.click();
      await p.locator('.question').waitFor();
      assert.equal((await position()).mode,'question');
      await p.waitForFunction(() => window.voix.length > 0);
      const attendue = await p.evaluate(() => window.voix[0][0]);
      assert.ok(attendue > question.voix.lu);
      if (id === 'nombres-complexes' && width === 390) {
        // Fin de la première image, la voix n'a pas encore fini sa phrase.
        await p.locator('.arreter').click();
        await accueil.waitFor();
        await p.evaluate(({id,pause}) => localStorage.setItem(`mathix-video-${id}-position`,
          JSON.stringify({...pause,temps:5.1999,voix:{numero:0,lu:4.2}})), {id,pause});
        await p.reload(); await pret(); await accueil.click();
        await p.waitForFunction(() => window.voix.length>0);
        await p.waitForTimeout(520);
        assert.deepEqual(await p.evaluate(() => window.voix.map(v=>v[0])),[4.2]);
        await p.waitForFunction(() => window.voix.length===2);
      }
      assert.deepEqual(erreurs, []);
      console.log(id,width,'chapitres',n,'reprise à',offset.toFixed(2),'s, question retrouvée');
      await p.close();
    }
  }
} finally {await chrome.close();}

