// Vérifier la page HTML produite par node scripts/video-page.mjs largeur-constante.
import { chromium } from 'playwright-core';
import { mkdirSync, readFileSync } from 'node:fs';
import assert from 'node:assert/strict';
import { lisVideo } from './video-page.mjs';

const id = 'largeur-constante';
const url = new URL(`../dist/video-${id}.html`, import.meta.url);
const dossier = 'dist/controle-voix-largeur';
mkdirSync(dossier, { recursive:true });
const V = await lisVideo(id);
const html = readFileSync(url, 'utf8');
const total = V.chapitres.reduce((n,c)=> n+c.duree,0);
const erreurs = [];
const chrome = await chromium.launch({channel:'chrome',headless:true});
try {
  for (const [width,height,deviceScaleFactor] of [[3840,2160,1],[1920,1080,2],[1250,780,1],[390,844,1]]) {
    const p = await chrome.newPage({offline:true,reducedMotion:'reduce',viewport:{width,height},deviceScaleFactor});
    const uhd = width*deviceScaleFactor===3840;
    p.setDefaultTimeout(7000);
    p.on('pageerror', e => { console.error(e.message); erreurs.push(e.message); });
    await p.addInitScript(({id,faits})=>{
      if (!sessionStorage.getItem('questions')) localStorage.setItem('mathix-video-'+id,JSON.stringify(faits));
      const debut = AudioBufferSourceNode.prototype.start;
      window.plages = [];
      AudioBufferSourceNode.prototype.start = function(...args) {
        if (args.length===3 && this.buffer.duration>10) window.plages.push([args[1],args[2],this.buffer.duration]);
        return debut.apply(this,args);
      };
      speechSynthesis.speak = () => {throw Error("Synthèse système inattendue");};
    },{id,faits:Object.fromEntries(V.chapitres.flatMap(c=>c.questions.map((_,i)=>[c.id+'-'+i,1])))});
    await p.goto(url.href);
    await p.waitForSelector('html[data-pret]');
    assert.equal(await p.locator('#page').getAttribute('data-voix'),'oui');
    const prise = n => p.waitForFunction(j=>window.plages.length>=j,n);
    const bascule = () => p.locator('.astre').evaluate(e=>e.click());
    const verifieToile = async () => {
      const [l,h,affichee] = await p.locator('.film.la canvas').last().evaluate(c =>
        [c.width, c.height, c.getBoundingClientRect().width * devicePixelRatio]);
      assert.ok(l >= (width===390?2160:3840) && h>=2160,`Toile ${l}×${h} trop petite`);
      assert.ok(l>=affichee-1,`Agrandissement de ${l} à ${affichee}px`);
      assert.ok(l*h<=16.01e6 && l<=8192);
      return [l,h];
    };
    const photo = async nom => {
      await p.waitForTimeout(190);
      const r = await verifieToile();
      if (nom==='affiche') console.log(`Écran ${width}×${height} @${deviceScaleFactor}, scène ${r.join('×')}`);
      const png = await p.screenshot({path:`${dossier}/${width}-${nom}.png`});
      if (uhd) assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[3840,2160]);
      assert.equal(await p.locator('.katex-error').count(),0);
    };
    const vise = async t => {
      await p.locator('.piste').evaluate((e,[t,total])=>{
        const b=e.getBoundingClientRect(), m=26*parseFloat(getComputedStyle(document.documentElement).fontSize)/16;
        const clientX=b.left+m+(b.width-2*m)*t/total;
        e.dispatchEvent(new PointerEvent('pointerup',{clientX,bubbles:true}));
      },[t,total]);
      await p.waitForTimeout(220);
    };
    await photo('affiche');
    await p.locator('.affiche .suite').click();
    await prise(1);
    await p.waitForTimeout(600);
    await verifieToile();
    await bascule();
    await p.waitForTimeout(100);
    await bascule();
    await prise(2);
    const [a,b] = await p.evaluate(()=>plages);
    assert.ok(b[0]>0.1 && b[1]<a[1]);
    await bascule();
    let t=0;
    for (const [k,c] of V.chapitres.entries()) {
      assert.ok(html.includes(c.narration.src));
      await vise(t+[20,12,6,6,8][k]);
      await photo(c.id);
      await bascule();
      await prise(3+k);
      await verifieToile();
      await bascule();
      const [debut,duree,limite]=await p.evaluate(()=>plages.at(-1));
      const fin = c.narration.reperes.at(-1);
      assert.ok(limite >= fin[0]+fin[1],c.id);
      assert.ok(c.narration.reperes.some(([x,d])=>Math.abs(x-debut)<0.001 && Math.abs(d-duree)<0.001));
      console.log(width,c.id,limite.toFixed(2),'s', c.narration.reperes.length,'phrases');
      if (k===2) {await vise(t+c.duree-.01);await photo('arc');}
      if (k===4) {await vise(t+24);await photo('piece');}
      t+=c.duree;
    }
    await p.locator('.pied .menu:not(.plein)').first().click();
    assert.equal(await p.locator('#page').getAttribute('data-voix'),'non');
    if (width===390) {
      // Les deux premiers chapitres ont été validés. Une avance rapide doit
      // s'arrêter sur la première question du troisième et la lire une fois.
      await p.evaluate(()=>{
        sessionStorage.setItem('questions','1');
        localStorage.clear();
        localStorage.setItem('mathix-video-largeur-constante',JSON.stringify({'rouleaux-0':1,'largeur-0':1,'largeur-1':1}));
      });
      await p.reload();
      await p.waitForSelector('html[data-pret]');
      await p.locator('.affiche .suite').click();
      await prise(1);
      await bascule();
      await vise(total-.1);
      await bascule();
      await p.waitForSelector('.question.image');
      await prise(2);
      await photo('question');
      const lectures = await p.evaluate(()=>plages);
      assert.equal(lectures.length,2);
      assert.equal(lectures[1][0],V.chapitres[2].narration.reperes.at(-2)[0]);
      console.log('Question sur l’arc doré lue une fois.');
    }
    await p.close();
  }
  assert.deepEqual(erreurs,[]);
} finally { await chrome.close(); }

