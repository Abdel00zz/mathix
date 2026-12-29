// Après npm run build, compare la sortie du navigateur à celle de l'interprète.
// Le navigateur ne lit que la copie des bibliothèques située dans vendor.
import { avecPage } from './figure-navigateur.mjs';

const html = `<!doctype html><meta charset="utf-8">
<link rel="stylesheet" href="/katex/katex.min.css">
<link rel="stylesheet" href="/mathix-tikz/mathix-tikz.css">
<script src="/katex/katex.min.js"></script><main style="width:500px"></main>`;

export async function controle(corpus, resultats, version) {
  await avecPage(html, async page => {
    if (await page.evaluate(() => MT.version) !== version) throw Error('Reconstruire le moteur avec npm run build.');
    for (const [i, item] of corpus.entries()) {
      // Un fragment n'est pas toujours prévu pour être dessiné seul. Un bloc
      // qui dépasse le délai dans le worker ne passe pas au navigateur.
      if (item.type !== 'figure' || resultats[i].etat === 'interrompu') continue;
      resultats[i].chrome = await page.evaluate(async code => {
        let f;
        try {
          f = new MT.Figure(document.querySelector('main'), { code, theme: 'clair', fixe: true, police: 14, hauteurMax: 580 });
          if (!f.message.hidden || !f.scene) return { etat: 'erreur' };
          await document.fonts.ready;
          f.taille(true);
          if (!f.message.hidden || !f.scene) return { etat: 'erreur' };
          const svg = f.r.svg, cadre = svg.getBoundingClientRect();
          const vide = !svg.querySelector('g path,g rect,g circle,g ellipse,g polygon,g polyline,g line') && !f.scene.etiquettes.length;
          const hors = [...f.racine.querySelectorAll('.mt-etiquettes>span')].filter(e => {
            const a = e.getBoundingClientRect();
            return a.x < cadre.x - 2 || a.y < cadre.y - 2 || a.right > cadre.right + 2 || a.bottom > cadre.bottom + 2;
          }).length;
          return { etat: vide ? 'vide' : f.scene.ignores.length ? 'options' : 'lu', hors,
            formules: f.racine.querySelectorAll('.katex-error').length };
        } catch (e) {
          return { etat: 'erreur', message: e.message.slice(0, 100) };
        } finally {
          f?.detruit();
        }
      }, item.code);
    }
  });
  const vus = resultats.filter(r => r.chrome);
  console.log('Chrome', { figures: vus.length, ecarts: vus.filter(r => r.chrome.etat !== r.etat).length,
    debordements: vus.filter(r => r.chrome.hors).length, erreursKatex: vus.filter(r => r.chrome.formules).length });
}
