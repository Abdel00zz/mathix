// Traverse les pauses par le curseur, puis répond dans l'interface, hors connexion.
import {chromium} from 'playwright-core';
import assert from 'node:assert/strict';
import fs from 'node:fs';
const nav=await chromium.launch({channel:'chrome',headless:true});
const dossier='dist/controle-parcours';
fs.mkdirSync(dossier,{recursive:true});
try{
for(const id of process.argv.slice(2)){
  const V=JSON.parse(fs.readFileSync('public/lecons/'+id+'/video.json','utf8'));
  const p=await nav.newPage({offline:true,viewport:{width:390,height:844},reducedMotion:'reduce'});
  p.setDefaultTimeout(17000);
  const erreurs=[];
  p.on('pageerror',e=>erreurs.push(e.message));p.on('console',e=>{if(e.type()==='error')erreurs.push(e.text().slice(0,120))});
  const shot=async n=>{await p.waitForTimeout(120);await p.screenshot({path:dossier+'/'+id+'-'+n+'.png'})};
  await p.goto(new URL('../dist/video-'+id+'.html',import.meta.url).href);
  const accueil=p.locator('.affiche .suite');
  const commence=async()=>{await p.waitForSelector('html[data-pret]');await accueil.click()};
  await p.waitForSelector('html[data-pret]');await shot('accueil');
  if(V.atelierUrne){
    await p.locator('.affiche .petit').click();
    for(const b of ['sans','avec','ensemble']){
      await p.locator('.regles-urne [value='+b+']').click();
      await p.locator('.labo-urne .actes').first().locator('button').last().click();
      await p.locator('.comparer').click();await shot('labo-'+b);
      assert.match(await p.locator('.experience-mesure').innerText(),/1.000/);
    }
    await p.keyboard.press('Escape');
  }
  await commence();
  let nb=0;
  async function avance(){
    await p.locator('#page[data-mode=film] .lecture[data-icone=pause]').waitFor();
    await p.locator('.piste').evaluate(a=>{let r=a.getBoundingClientRect();for(const type of ['pointerdown','pointerup'])a.dispatchEvent(new PointerEvent(type,{clientX:r.right-1,clientY:r.y+8,pointerId:1,bubbles:true}))});
  }
  async function repond(q,n){
    const zone=p.locator('.question:not(.gagne)');
    await zone.waitFor();
    assert.equal(await zone.evaluate(x=>x.classList.contains('reflexion')),q.apres!==undefined,n);
    await shot(n);
    if(q.type==='ecrire'){
      await zone.locator('input').fill(q.attend);await zone.locator('.va').click();
    }else if(q.type==='pari'){
      await zone.locator('.option').first().click();
    }else if(q.options){
      for(const [i,x] of q.options.entries())if(x.ok)await zone.locator('.option').nth(i).click();
    }else if(q.type==='completer'){
      const libres=q.tuiles.slice();
      for(const x of q.juste){const i=libres.indexOf(x);libres[i]=null;await zone.locator('.mots .mot').nth(i).click()}
    }else if(q.type==='image'){
      const h=await p.locator('.halo').boundingBox(), t=await p.locator('.film.la canvas').first().boundingBox();
      const [x,y,dx,dy]=q.repere,[a,b]=q.cibles[0];
      await p.mouse.move(h.x,h.y);await p.mouse.down();
      await p.mouse.move(t.x+t.width*(.5+(x+a*dx)/8),t.y+t.height*(.5-(y+b*dy)/8.6),{steps:9});await p.mouse.up()
    }
    await p.locator('.question.gagne .suite').click();nb++;
  }
  try {
    for(const c of V.chapitres){
      console.log(c.id,nb);
      for(const q of c.reflexions??[]){
        await avance();await p.locator('.question.reflexion').waitFor();
        if(!nb){
          await p.locator('.arreter').click();await accueil.waitFor();await p.reload();await commence();
          await p.locator('.question.reflexion').waitFor()
        }
        await repond(q,c.id+'-'+q.apres);
      }
      await avance();
      for(const [i,q] of c.questions.entries())await repond(q,c.id+'-fin'+i);
    }
    await p.locator('.bilan').waitFor();await shot('bilan');
    assert.deepEqual(erreurs,[]);console.log(id,nb,'réponses validées');
  }catch(e){await shot('erreur');console.log(erreurs,await p.locator('.texte').innerText());throw e}
  await p.close()
}
}finally{await nav.close()}
