// Une scène Manim verticale, au format 9:16. Rendu hors ligne en 1440 × 2560.
// node scripts/lecons/portrait.mjs complexes unite-imaginaire [--images 4,7,18,24]
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { build } from 'esbuild';
import { chromium } from 'playwright-core';

const [id, nom, option, liste] = process.argv.slice(2);
if (![id, nom].every(s => /^[a-z0-9-]+$/.test(s || '')) || (option && option !== '--images')) {
  throw new Error('Usage : node scripts/lecons/portrait.mjs <leçon> <scène> [--images 4,7,18,24]');
}
const source = readFileSync(`public/lecons/${id}/${nom}.py`, 'utf8');
const fichier = `dist/${id}-${nom}`;
const octets = p => readFileSync(p).toString('base64');
const { outputFiles } = await build({
  stdin: { resolveDir: process.cwd(), contents: `
    import { chargerManim, ouvrirManim } from './engines/tikz/src/manim/moteur.js';
    import { filmer } from './engines/tikz/src/manim/video.js';
    import { nue } from './engines/tikz/src/manim/phrase.js';
    Object.assign(globalThis, { chargerManim, ouvrirManim, filmer, nue });` },
  write: false, bundle: true, format: 'iife', target: 'es2022',
});
mkdirSync('dist', { recursive: true });
const chrome = await chromium.launch({ channel: 'chrome' });
try {
  const page = await chrome.newPage({ offline: true });
  // WebCodecs requiert une origine sûre, même sans accès réseau.
  await page.goto(new URL('../../engines/tikz/src/manim/video.js', import.meta.url).href);
  await page.addScriptTag({ content: outputFiles[0].text });
  await page.addStyleTag({ content: `@font-face{font-family:Latin;src:url(data:font/woff2;base64,${octets('assets/fonts/lm-roman-regular.woff2')})}` });
  const duree = await page.evaluate(async ([code, wasm]) => {
    await document.fonts.load('62px Latin');
    await chargerManim(Uint8Array.from(atob(wasm), c => c.charCodeAt(0)));
    const film = await ouvrirManim(code, { sombre: true });
    if (film.avis.length) throw new Error(JSON.stringify(film.avis));
    if (Math.abs(film.cadre[0] / film.cadre[1] - 9 / 16) > 1e-6) throw new Error('Prévoir un cadre 9:16.');
    const W = 1440, H = 2560;
    function plan() {
      const toile = Object.assign(document.createElement('canvas'), { width: W, height: H });
      return toile.getContext('2d');
    }
    const fond = plan(), g = plan();
    let graine = 47;
    const alea = () => ((graine = (Math.imul(graine, 1664525) + 1013904223) >>> 0) / 4294967296);
    const tache = (ctx, x, y, r, c) => {
      const degrade = ctx.createRadialGradient(x, y, 0, x, y, r);
      degrade.addColorStop(0, c); degrade.addColorStop(1, c.slice(0, 7) + '00');
      ctx.fillStyle = degrade; ctx.fillRect(x-r, y-r, 2*r, 2*r);
    };
    // Additionner les lumières en flottants et ne quantifier qu'une fois.
    // L'empilement de dégradés de faible opacité produit une trame en petit format.
    const pixels = fond.createImageData(W, H);
    const lueur = x => Math.exp(-x*x);
    for (let y = 0; y < H; y++) {
      const v = y/H;
      const bleu = lueur((v-0.40)/0.48);
      for (let x = 0; x < W; x++) {
        const u = x/W, p = (y*W+x)*4;
        const brume = lueur((v-0.19-0.07*Math.cos(3.3*u+0.4))/0.26)*lueur((u-0.42)/0.68);
        const mauve = lueur((u-0.82)/0.52)*lueur((v-0.11)/0.26);
        const nuit = bleu*lueur((u-0.51)/0.8);
        const bruit = alea()-0.5;
        pixels.data[p] = 7 + 14*nuit + 26*brume + 19*mauve + bruit;
        pixels.data[p+1] = 15 + 27*nuit + 23*brume + 8*mauve + bruit;
        pixels.data[p+2] = 32 + 44*nuit + 26*brume + 17*mauve + bruit;
        pixels.data[p+3] = 255;
      }
    }
    fond.putImageData(pixels, 0, 0);
    const points = Array.from({ length: 113 }, () => [alea()*W, alea()*H, 0.65+alea()*1.8, alea()*Math.PI*2]);
    const ease = p => { const a = Math.max(0, Math.min(p, 1)); return a*a*(3-2*a); };
    // Les mots restent sous le graphique. Coupure au plus près du milieu, si possible entre deux phrases.
    const etapes = film.etapes.map(e => {
      const texte = nue(e.texte).replace(/ ([?!])/g, '\u202f$1');
      const mots = texte.split(' ');
      fond.font = '64px Latin';
      const largeur = t => fond.measureText(t).width;
      if (largeur(texte) <= W-188) return { t: e.t, lignes: [texte] };
      const paires = mots.slice(1).map((_, i) => [mots.slice(0, i+1).join(' '), mots.slice(i+1).join(' ')]);
      const cout = ([a, b]) => Math.max(largeur(a), largeur(b)) - (/[.?!]$/.test(a) ? 180 : 0);
      const lignes = paires.sort((a, b) => cout(a) - cout(b))[0];
      if (lignes.some(l => largeur(l) > W-125)) throw new Error('Légende trop longue : ' + texte);
      return { t: e.t, lignes };
    });
    function dessine(ctx, t) {
      if (ctx.canvas.width !== W || ctx.canvas.height !== H) throw new Error('Résolution QHD requise.');
      ctx.drawImage(fond.canvas, 0, 0);
      for (const [x, y, r, phase] of points) {
        ctx.globalAlpha = 0.16+0.10*Math.sin(t*0.63+phase);
        ctx.fillStyle = '#cde6ff'; ctx.beginPath();
        ctx.arc(x+7*Math.sin(phase+t/6), y-1.4*t, r, 0, 2*Math.PI); ctx.fill();
      }
      ctx.globalAlpha = ease((t-15.45)/2.0);
      tache(ctx, 425, 640, 535, '#0cbeff22');
      ctx.globalAlpha = 1;
      film.dessine(g, t, true);
      ctx.drawImage(g.canvas, 0, 0);
      const i = etapes.findLastIndex(e => t+1e-6 >= e.t);
      if (i < 0) return;
      const { lignes, t: debut } = etapes[i];
      const apparition = ease((t-debut)/0.24);
      const fin = etapes[i+1]?.t;
      ctx.globalAlpha = apparition*(fin ? ease((fin-t)/0.16) : 1);
      ctx.fillStyle = '#f3f4ff'; ctx.font = '64px Latin'; ctx.textAlign = 'center';
      const y = 2210 + 12*(1-apparition);
      lignes.forEach((l, j) => ctx.fillText(l, W/2, y+(j-(lignes.length-1)/2)*87));
      ctx.globalAlpha = 1;
    }
    globalThis.projection = { cadre: film.cadre, duree: film.duree, dessine };
    return film.duree;
  }, [source, octets('engines/manim_engine.wasm')]);
  if (option === '--images') {
    for (const t of liste.split(',').map(Number)) {
      const png = await page.evaluate(t => {
        const canvas = Object.assign(document.createElement('canvas'), { width: 1440, height: 2560 });
        projection.dessine(canvas.getContext('2d'), t);
        return canvas.toDataURL().split(',')[1];
      }, t);
      writeFileSync(`${fichier}-${t}.png`, Buffer.from(png, 'base64'));
    }
  } else {
    const recu = page.waitForEvent('download', { timeout: 0 });
    await page.evaluate(async () => {
      const r = await filmer(projection, { largeur: 1440, cadence: 60 });
      if (!r) throw new Error('Encodeur H.264 indisponible.');
      Object.assign(document.createElement('a'), { href: URL.createObjectURL(r.fichier), download: 'film.mp4' }).click();
    });
    await (await recu).saveAs(fichier + '.mp4');
    console.log(`${fichier}.mp4 · 1440 × 2560 · 60 i/s · ${(duree+0.5).toFixed(2)} s`);
  }
} finally { await chrome.close(); }
