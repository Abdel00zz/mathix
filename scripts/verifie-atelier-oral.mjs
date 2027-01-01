// Contrôle local après assemblage. Aucun serveur ni service vocal.
import { chromium } from 'playwright-core';
import { readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
const exemples = JSON.parse(readFileSync('public/lecons/atelier-oral/exemples.json'));
const chrome = await chromium.launch({channel:'chrome',headless:true});
const erreurs=[];
try {
  for (const width of [1350,390]) {
    const p = await chrome.newPage({offline:true,viewport:{width,height:850}});
    p.setDefaultTimeout(6500);
    p.on('pageerror',e=>erreurs.push(e.message));
    await p.addInitScript(()=>{
      window.lectures=[];
      const lire=HTMLMediaElement.prototype.play;
      HTMLMediaElement.prototype.play = function(...args){ window.lectures.push(this);return lire.apply(this,args); };
      speechSynthesis.speak=()=>{throw Error('Voix du système inattendue');};
    });
    await p.goto(new URL('../dist/atelier-oral.html',import.meta.url).href);
    await p.waitForSelector('html[data-pret]');
    await p.evaluate(()=>document.fonts.ready);
    await p.screenshot({path:`dist/atelier-${width}.png`});
    for(const [i,ex] of exemples.entries()) {
      await p.selectOption('#exemple',String(i));
      assert.ok(await p.locator('#formule .katex').count(),ex.tex);
      assert.ok(await p.isVisible('#explication'),ex.tex);
      assert.equal(await p.isVisible('#audio'),!!ex.fichier,ex.tex);
      assert.ok(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1),ex.tex);
      if (ex.fichier) {
        await p.click('#ecouter');
        await p.waitForFunction(()=>lectures.at(-1)?.currentTime>0.03);
        assert.ok(await p.evaluate(()=>lectures.slice(0,-1).every(v=>v.paused)));
      }
    }
    await p.fill('#tex','P_{C}(D)');
    await p.waitForFunction(()=>document.querySelector('#lecture').textContent.includes('D sachant C'));
    assert.equal(await p.isVisible('#audio'),false);
    for (const cherche of ['derivee','محيط']) {
      await p.fill('#recherche',cherche);
      assert.ok(await p.isVisible('#entrees details[open] p[lang=ar]'));
    }
    await p.fill('#tex','\\commandeInconnue{x}');
    await p.waitForFunction(()=>document.querySelector('#message').textContent.includes('Vérifiez'));
    await p.click('#reset');
    assert.ok(await p.isVisible('#lecture'));
    console.log(width,'px ·',exemples.length,'exemples ·',await p.evaluate(()=>lectures.length),'pistes · saisie et lexique OK');
    await p.close();
  }
  assert.deepEqual(erreurs,[]);
} finally {await chrome.close();}

