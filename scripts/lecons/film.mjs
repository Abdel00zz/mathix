// Filme la scène Manim d'une leçon (public/lecons/<id>/film.py) dans l'habit de la leçon : mêmes lettres, mêmes couleurs.
//   node scripts/lecons-page.mjs <id> && node scripts/lecons/film.mjs <id>            → dist/<id>.mp4, en 2K
//   node scripts/lecons/film.mjs <id> --images 3,12.5,40                              → dist/film-<id>-3.png…, pour regarder avant
//   node scripts/lecons/film.mjs continuite-uniforme --scene carre                    → dist/continuite-uniforme-carre.mp4
// Le moteur Manim compilé (npm run build:rust) calcule chaque image ; Chrome la dessine et la code. Aucune requête réseau.
import { build } from 'esbuild';
import { parseArgs } from 'node:util';
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import { chromium } from 'playwright-core';

const { positionals: [id], values: { scene: variante, images: liste, titre: intitule } } = parseArgs({
  allowPositionals: true,
  options: { scene: { type: 'string', default: 'film' }, images: { type: 'string' }, titre: { type: 'string' } },
});
if (![id, variante].every(x => /^[a-z0-9-]+$/.test(x || ''))) {
  throw new Error('Usage : node scripts/lecons/film.mjs <leçon> [--scene nom] [--titre texte] [--images 3,12.5]');
}
const sortie = variante === 'film' ? id : `${id}-${variante}`;
const dossier = `public/lecons/${id}/`, scene = readFileSync(dossier + variante + '.py', 'utf8'), { titre, accent } = JSON.parse(readFileSync(dossier + 'lecon.json', 'utf8'));
const K = 2560 / 1920; // points de vidéo pour un point du cadre 1920 × 1080

const { outputFiles } = await build({
  stdin: { resolveDir: process.cwd(), contents: `
    import { chargerManim, ouvrirManim } from './engines/tikz/src/manim/moteur.js';
    import { filmer } from './engines/tikz/src/manim/video.js';
    Object.assign(globalThis, { chargerManim, ouvrirManim, filmer });` },
  bundle: true, write: false, format: 'iife', target: 'es2022',
});
const chrome = await chromium.launch({ channel: 'chrome' });
try {
  const page = await chrome.newPage({ viewport: { width: 1920, height: 1080 }, deviceScaleFactor: K });
  page.on('pageerror', (e) => { console.error(e.message); process.exitCode = 1; });
  await page.goto(pathToFileURL(`dist/lecon-${id}.html`).href);
  await page.waitForSelector('body[data-pret]');
  await page.evaluate(() => document.fonts.ready);
  await page.addScriptTag({ content: outputFiles[0].text });
  const etapes = await page.evaluate(async ([moteur, code]) => {
    await chargerManim(Uint8Array.from(atob(moteur), (c) => c.charCodeAt(0)));
    globalThis.film = await ouvrirManim(code);
    return film.etapes;
  }, [readFileSync('engines/manim_engine.wasm').toString('base64'), scene]);

  // Les textes sont écrits par la page de la leçon, puis photographiés sur fond transparent.
  await page.addStyleTag({ content: `body>*:not(#texte){display:none!important}html,body{background:transparent!important}
    #texte{position:fixed;inset:0 auto auto 0;width:1920px;box-sizing:border-box;color:#17173f;font-size:43px;line-height:1.42;font-weight:600;text-align:center;padding:14px 150px;text-wrap:balance}
    #texte .katex{display:inline-block;white-space:nowrap}#texte strong{color:${accent[0]}}#texte.titre{text-align:left;font-size:34px;font-weight:800;padding:0 84px;letter-spacing:-.02em}` });
  const photo = async (texte, classe) => {
    await page.evaluate(([t, c]) => { let e = document.getElementById('texte'); if (!e) { e = document.createElement('div'); e.id = 'texte'; document.body.append(e); } e.className = c;
      e.style.fontSize = '';
      const ecris = (x) => { e.innerHTML = lecon.ecrit(x).replace(/\*\*(.+?)\*\*/g, '<strong>$1</strong>'); };
      ecris(t);
      // Deux lignes : on passe à la ligne entre deux phrases plutôt qu'au milieu d'une.
      const coupe = /^(.*?[.?]\}?) (?=\S)([\s\S]+)$/.exec(t);
      if (coupe && e.clientHeight > 110) { ecris(coupe[1]); const un = e.innerHTML; ecris(coupe[2]); e.innerHTML = `${un}<br>${e.innerHTML}`; }
      // Préserver les deux lignes sous la scène, même avec une fraction ou une racine.
      for (let taille = 42; !c && e.offsetHeight > 186 && taille >= 33; taille--) e.style.fontSize = taille + 'px';
      if (e.scrollWidth > e.clientWidth || e.offsetHeight > (c ? 60 : 186)) throw new Error('Texte hors cadre : ' + t);
    }, [texte, classe]);
    return (await page.locator('#texte').screenshot({ omitBackground: true })).toString('base64');
  };
  const textes = [];
  for (const e of etapes) textes.push(await photo(e.texte.replace(/\\textbf\{([^}]*)\}/g, '**$1**'), ''));
  const entete = await photo(intitule || titre, 'titre');

  await page.evaluate(async ([textes, entete, accent]) => {
    const image = async (s) => createImageBitmap(await (await fetch('data:image/png;base64,' + s)).blob());
    const T = await Promise.all(textes.map(image)), E = await image(entete), g = document.createElement('canvas').getContext('2d');
    const debuts = film.etapes.map((e) => e.t), FONDU = 0.3;
    globalThis.projection = { cadre: [16, 9], duree: film.duree, dessine(ctx, t) {
      const { width: l, height: h } = ctx.canvas, k = l / 1920;
      ctx.setTransform(1, 0, 0, 1, 0, 0);
      ctx.globalAlpha = 1; ctx.fillStyle = '#f6f5ff'; ctx.fillRect(0, 0, l, h);
      for (const [x, y, c] of [[0.98, 0, accent[1] + '38'], [0, 1, accent[0] + '1f']]) {
        const fond = ctx.createRadialGradient(l * x, h * y, 0, l * x, h * y, l * 0.6);
        fond.addColorStop(0, c); fond.addColorStop(1, c.slice(0, 7) + '00');
        ctx.fillStyle = fond; ctx.fillRect(0, 0, l, h);
      }
      // La scène est tracée à sa taille dans la vidéo, puis posée sur une feuille blanche aux coins ronds.
      const L = Math.round(1812 * k), H = Math.round((L * film.cadre[1]) / film.cadre[0]), x = Math.round((l - L) / 2), y = Math.round(100 * k), m = 10 * k;
      ctx.save();
      ctx.shadowColor = accent[0] + '26'; ctx.shadowBlur = 46 * k; ctx.shadowOffsetY = 14 * k; ctx.fillStyle = '#ffffff';
      ctx.beginPath(); ctx.roundRect(x - m, y - m, L + 2 * m, H + 2 * m, 34 * k); ctx.fill();
      ctx.restore();
      if (g.canvas.width !== L || g.canvas.height !== H) Object.assign(g.canvas, { width: L, height: H });
      film.dessine(g, t);
      ctx.drawImage(g.canvas, x, y);
      ctx.drawImage(E, 0, Math.round(24 * k));
      const j = debuts.findLastIndex((x) => x <= t + 1e-6), pose = (i, a) => { ctx.globalAlpha = a; ctx.drawImage(T[i], 0, Math.round(978 * k - T[i].height / 2)); ctx.globalAlpha = 1; };
      const a = j ? Math.min(1, (t - debuts[j]) / FONDU) : 1;
      if (a < 0.5) pose(j - 1, 1 - 2 * a); else pose(j, 2 * a - 1);
      const barre = ctx.createLinearGradient(0, 0, l, 0);
      accent.forEach((c, i) => barre.addColorStop(i / (accent.length - 1), c));
      ctx.fillStyle = barre; ctx.fillRect(0, h - Math.round(9 * k), (l * t) / film.duree, Math.round(9 * k));
    } };
  }, [textes, entete, accent]);

  if (liste !== undefined) for (const t of liste.split(',').map(Number)) {
    const png = await page.evaluate((x) => { const c = Object.assign(document.createElement('canvas'), { width: 2560, height: 1440 }); projection.dessine(c.getContext('2d', { alpha: false }), x); return c.toDataURL('image/png').split(',')[1]; }, t);
    writeFileSync(`dist/film-${sortie}-${t}.png`, Buffer.from(png, 'base64'));
  } else {
    const attend = page.waitForEvent('download', { timeout: 0 });
    const taille = await page.evaluate(async (nom) => {
      const r = await filmer(projection, { largeur: 2560, cadence: 60 });
      if (!r) return null;
      Object.assign(document.createElement('a'), { href: URL.createObjectURL(r.fichier), download: nom }).click();
      return [r.largeur, r.hauteur, film.duree];
    }, `${sortie}.mp4`);
    if (!taille) throw new Error('Ce Chrome ne sait pas coder en H.264.');
    await (await attend).saveAs(`dist/${sortie}.mp4`);
    console.log(`dist/${sortie}.mp4 : ${taille[0]} × ${taille[1]}, ${taille[2].toFixed(1)} s`);
  }
} finally { await chrome.close(); }
