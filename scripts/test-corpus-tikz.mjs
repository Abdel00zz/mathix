// node scripts/test-corpus-tikz.mjs entrees.json rapport.json [--chrome]
// Entrée locale [{page,bloc,type,code}]. Ne lance ni TeX, ni commande externe.
// Un programme lent ne doit pas interrompre le reste du corpus.
import { readFile, writeFile } from 'node:fs/promises';
import { Worker, isMainThread, parentPort } from 'node:worker_threads';
import { Interprete, brancherCoeur, palette, version } from '../engines/tikz/src/index.js';

function dessine(code, tolerant) {
  const it = new Interprete({ palette: palette('clair'), police: 14, mesure: t => ({ w: t.length * 7, h: 16 }) });
  it.tolerant = tolerant;
  const s = it.rend(code, { k: 40 });
  const visible = l => l.some(q => q.t === 'g' ? visible(q.e) : q.t !== 'defs');
  const vide = !s.etiquettes.length && !visible(s.svg);
  if (s.boite?.some(n => !Number.isFinite(n)) || /(?:NaN|Infinity)/.test(JSON.stringify(s.svg))) throw Error('Coordonnée non finie');
  return { etat: vide ? 'vide' : s.fautes.length ? 'partiel' : s.ignores.length ? 'options' : 'lu',
    ignores: s.ignores, fautes: s.fautes.length, etiquettes: s.etiquettes.length };
}

if (!isMainThread) {
  const wasm = await readFile(new URL('../engines/figure_engine.wasm', import.meta.url));
  if (!brancherCoeur((await WebAssembly.instantiate(wasm)).instance.exports)) throw Error('WASM indisponible');
  parentPort.on('message', code => {
    try {
      parentPort.postMessage(dessine(code, false));
    } catch (e) {
      let recupere = false;
      try { recupere = dessine(code, true).etat !== 'vide'; } catch { /* illisible même en mode tolérant */ }
      parentPort.postMessage({ etat: 'erreur', ligne: e.ligne, message: e.message?.slice(0, 120), recupere });
    }
  });
} else {
  const [entree, sortie] = process.argv.slice(2);
  const corpus = JSON.parse(await readFile(entree, 'utf8'));
  let worker;
  async function lecture(code) {
    worker ??= new Worker(new URL(import.meta.url), { resourceLimits: { maxOldGenerationSizeMb: 256 } });
    return new Promise(resolve => {
      const termine = resultat => {
        clearTimeout(timer);
        worker.off('message', termine);
        worker.off('error', echec);
        if (resultat.etat === 'interrompu') { worker.terminate(); worker = null; }
        resolve(resultat);
      };
      const echec = e => termine({ etat: 'interrompu', message: e.message });
      const timer = setTimeout(() => echec(Error('Durée supérieure à 4 s')), 4000);
      worker.once('message', termine);
      worker.once('error', echec);
      worker.postMessage(code);
    });
  }
  const resultats = [], bilan = {};
  try {
    for (const { page, bloc, type, code } of corpus) {
      const ligne = await lecture(code);
      const texte = code.replace(/(^|[^\\])%[^\n]*/g, '$1');
      const image = /\\includegraphics\b|\\addplot\w*\s*(?:\[[^\]]*\])?\s*graphics\b/.test(texte);
      const donnees = /(?:\bfile\s*(?:\[[^\]]*\])?\s*\{|\{[^{}]*\.(?:dat|csv|txt)\})/.test(texte);
      resultats.push({ page, bloc, type, ...ligne, image, donnees });
      const compte = bilan[type] ??= {};
      compte[ligne.etat] = (compte[ligne.etat] || 0) + 1;
    }
  } finally { await worker?.terminate(); }
  console.log(version, bilan);
  if (process.argv.includes('--chrome')) {
    const { controle } = await import('./controle-corpus-tikz.mjs');
    await controle(corpus, resultats, version);
  }
  await writeFile(sortie, JSON.stringify({ version, bilan, resultats }, null, 2) + '\n');
}
