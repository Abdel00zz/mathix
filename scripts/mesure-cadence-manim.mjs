// node scripts/mesure-cadence-manim.mjs [dist/video-largeur-constante.html] [--sans-webgpu]
// Une seule page visible à la fois, aucune capture pendant la mesure.
import assert from 'node:assert/strict';
import { chromium } from 'playwright-core';
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { createHash } from 'node:crypto';
import os from 'node:os';

const sansWebGPU = process.argv.includes('--sans-webgpu');
const chemin = process.argv.slice(2).find(s=>s!=='--sans-webgpu');
const source = chemin ? pathToFileURL(chemin) : new URL('../dist/video-largeur-constante.html', import.meta.url);
const fichier = new URL(sansWebGPU ? '../dist/audit-cadence-canvas.json' : '../dist/audit-cadence.json', import.meta.url);
const html = readFileSync(source, 'utf8');
// L'artefact est autonome. Nous n'utilisons ni la version de travail du WASM ni les sources de la leçon.
const chapitres = [...html.slice(html.lastIndexOf('video:{titre:')).matchAll(/duree:([\d.]+)/g)].map(m=>Number(m[1]));
assert.equal(chapitres.length, 5, "L'artefact ne correspond pas aux cinq chapitres de Largeur constante.");
const duree = chapitres.reduce((s, x)=>s+x, 0);
const fenetres = [
  { nom:'rouleaux', debut:19.1, fin:24.7, chapitre:0 },
  { nom:'graphique', debut:9.25, fin:14.6, chapitre:1 },
];
const arrondi = n=>Number(n.toFixed(3));
function resume(liste) {
  const t = liste.slice().sort((a,b)=>a-b);
  assert.ok(t.length);
  return { n:t.length, moyenneMs:arrondi(t.reduce((s,x)=>s+x,0)/t.length),
    p50Ms:arrondi(t[Math.ceil(t.length*.5)-1]), p95Ms:arrondi(t[Math.ceil(t.length*.95)-1]),
    maxMs:arrondi(t.at(-1)) };
}
function intervalles(t) {
  const delta = t.slice(1).map((x,i)=>x-t[i]);
  return { ...resume(delta), hzMoyens:arrondi(delta.length*1000/(t.at(-1)-t[0])),
    plusDe25Ms:delta.filter(x=>x>25).length, plusDe33Ms:delta.filter(x=>x>33).length, plusDe50Ms:delta.filter(x=>x>50).length,
    dureesMs:delta.map(arrondi) };
}
function instrumente(sansWebGPU) {
  if (sansWebGPU) Object.defineProperty(navigator,'gpu',{ value:undefined });
  // Autoriser la navigation dans les chapitres, sans changer les scripts du lecteur.
  localStorage.setItem('mathix-video-largeur-constante',JSON.stringify({'rouleaux-0':1}));
  localStorage.setItem('mathix-video-largeur-constante-son','0');
  const contextes = new WeakMap(), original=HTMLCanvasElement.prototype.getContext;
  HTMLCanvasElement.prototype.getContext=function(type,...options) {
    const ctx=original.call(this,type,...options);
    if (ctx) contextes.set(this,type);
    return ctx;
  };
  let observations;
  const instancie = WebAssembly.instantiate;
  WebAssembly.instantiate = async function(...args) {
    const instance = await instancie.apply(WebAssembly,args);
    const e=instance.exports;
    if (!e?.manim_pose) return instance;
    window.versionMesuree=e.manim_version();
    // L'application utilise uniquement .exports. Les fonctions natives sont inchangées
    // à l'exception de l'horodatage de la préparation d'une pose.
    return {exports:{...e, manim_pose(t,l) {
      if (!observations) return e.manim_pose(t,l);
      const avant=performance.now(), r=e.manim_pose(t,l);
      observations.push([t,l,avant,performance.now()-avant]);
      return r;
    }}};
  };
  window.mesure = (attente, duree) => new Promise(resolve=>{
    const raf=[], entree=[];
    let init;
    const f = stamp=>{
      const maintenant=performance.now();
      init ??= maintenant;
      if (maintenant-init >= attente) {
        observations ??= [];
        raf.push(stamp);
        entree.push(maintenant);
        if (maintenant-entree[0]>=duree) {
          const c=Array.from(document.querySelectorAll('.film.la canvas')).at(-1);
          const poses=observations;
          observations=null;
          const date = t=>new Date(performance.timeOrigin+t).toISOString();
          resolve({raf,entree,poses, debutUTC:date(entree[0]), finUTC:date(entree.at(-1)),
            dpr:devicePixelRatio, contexte:contextes.get(c), surface:[c.width,c.height],
            abi:window.versionMesuree, voix:document.querySelector('#page').dataset.voix, cache:document.hidden});
          return;
        }
      }
      requestAnimationFrame(f);
    };
    requestAnimationFrame(f);
  });
}

const navigateur = await chromium.launch({channel:'chrome',headless:true});
const rapport = {
  dateUTC: new Date().toISOString(), fichier:source.pathname.split('/').at(-1), octets:Buffer.byteLength(html),
  sha256:createHash('sha256').update(html).digest('hex'), chrome:navigateur.version(), systeme:[os.platform(),os.release(),os.arch()], processeur:os.cpus()[0]?.model,
  parametres:{ chromeSansFenetre:true, horsConnexion:true, mouvementsReduits:false, sansWebGPU, chauffeMs:500, fenetreMs:3600 },
  protocole:[
    "La lecture interactive utilise la voix et les transitions normales. Les deux fenêtres sont prises dans les phases de mouvement continu.",
    "rAF mesure les horodatages du navigateur. entree mesure les intervalles réels entre les rappels sur le fil principal. Dans les deux cas, le nombre de rappels est n + 1.",
    "wasmPose mesure uniquement les appels manim_pose, hors dessin Canvas, traitement GPU, composition, décodage audio ou présentation. La précision dépend de performance.now().",
    "La résolution de la page vient de la taille du PNG capturé après la mesure. Le canevas de la scène a un rapport différent car le texte et les commandes sont en HTML.",
    "Cette session sans fenêtre ne prouve ni le nombre d’images physiquement présentées ni la performance sur un autre appareil. Canvas 2D peut utiliser une accélération interne.",
  ],
  mesures:[]
};
try {
  for (const [width,height] of [[1920,1080],[3840,2160]]) {
    const p=await navigateur.newPage({offline:true,viewport:{width,height},deviceScaleFactor:1,reducedMotion:'no-preference'});
    const erreurs=[];
    p.on('pageerror',e=>erreurs.push(e.message));
    await p.addInitScript(instrumente,sansWebGPU);
    // Une copie en mémoire évite qu'une recompilation en parallèle change l'artefact entre les résolutions.
    await p.route('https://audit.invalid/lecon.html',route=>route.fulfill({contentType:'text/html; charset=utf-8',body:html}));
    await p.goto('https://audit.invalid/lecon.html');
    await p.waitForSelector('html[data-pret]');
    await p.locator('.affiche .suite').click();
    await p.waitForSelector('.astre[data-icone=pause]');
    const bascule=()=>p.locator('.astre').evaluate(e=>e.click());
    await bascule();
    for (const {nom,debut,fin,chapitre} of fenetres) {
      const t=chapitres.slice(0,chapitre).reduce((s,x)=>s+x,0)+debut;
      await p.locator('.piste').evaluate((e,[t,total])=>{
        const r=e.getBoundingClientRect(), m=26*parseFloat(getComputedStyle(document.documentElement).fontSize)/16;
        e.dispatchEvent(new PointerEvent('pointerup',{clientX:r.left + m+(r.width-2*m)*t/total,bubbles:true}));
      }, [t,duree]);
      await p.waitForTimeout(900);
      await bascule();
      const {raf,entree,poses,...etat} = await p.evaluate(({chauffeMs,fenetreMs})=>window.mesure(chauffeMs,fenetreMs),rapport.parametres);
      await bascule();
      assert.equal(etat.cache,false);
      if (sansWebGPU) assert.equal(etat.contexte,'2d');
      assert.ok(etat.surface[0]>=3840 && etat.surface[1]>=2160);
      assert.equal(etat.voix,'oui');
      assert.ok(poses.length>3 && poses[0][0]>=debut-.1 && poses.at(-1)[0]<=fin && poses.at(-1)[0]>poses[0][0],JSON.stringify([nom,poses.length,poses[0],poses.at(-1)]));
      assert.deepEqual(erreurs,[]);
      const png=await p.screenshot();
      const page=[png.readUInt32BE(16),png.readUInt32BE(20)];
      assert.deepEqual(page,[width,height]);
      const r={page, nom, ...etat, tempsSceneSec:[poses[0][0],poses.at(-1)[0]].map(arrondi),
        largeursCalculees:[...new Set(poses.map(x=>x[1]))], raf:intervalles(raf), entree:intervalles(entree),
        wasmPose:resume(poses.map(x=>x[3])), appelsPose:intervalles(poses.map(x=>x[2]))};
      rapport.mesures.push(r);
      rapport.finUTC = new Date().toISOString();
      console.log(page.join('×'),nom,etat.contexte,etat.surface.join('×'),r.raf.hzMoyens,'Hz',r.raf.p95Ms,'ms p95',r.wasmPose.p95Ms,'ms WASM p95');
      writeFileSync(fichier,JSON.stringify(rapport,null,2)+'\n');
    }
    await p.close();
  }
} finally {
  await navigateur.close();
}
