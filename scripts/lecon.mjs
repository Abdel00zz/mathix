/* Contrôler une leçon filmée avant de la montrer. Rien n'est à construire d'abord : les scènes sont lues telles qu'elles sont écrites.
     node scripts/lecon.mjs mesure <leçon> [scène…]              durée, instant et nombre de mots de chaque phrase, avis du moteur, dans les trois formes d'écran
     node scripts/lecon.mjs images <leçon> [scène…] [--debout] [--milieu] [--sortie dossier]
                                                                 une planche par scène : chaque phrase écrite sous l'image qu'elle porte
     node scripts/lecon.mjs cadres <leçon> [--ecran 1600x900] [--sortie dossier]
                                                                 dans la page construite : tout ce qui s'écrit à côté de l'image (définition, propriété, application, attention), photographié et mesuré
     node scripts/lecon.mjs phrases <leçon> [scène…]             dans la page : chaque phrase en pleine page, telle que la caméra la cadre
     node scripts/lecon.mjs questions <leçon> [scène…]           dans la page : chaque pause et chaque question, posée puis résolue, et l'écran de fin
     Les trois derniers lisent dist/video-<leçon>.html : la construire d'abord avec scripts/video-page.mjs.
   Une scène se désigne par son fichier, sans « .py ». */
import fs from 'node:fs';
import path from 'node:path';
import { photosDuDossier } from './video-page.mjs';
import { RACINE } from './pages/assemble.mjs';
import { chargerManim, ouvrirManim } from '../engines/tikz/src/manim/moteur.js';

const [, , action, id, ...suite] = process.argv, option = n => suite.includes(n), valeur = (n, d) => (suite.includes(n) ? suite[suite.indexOf(n) + 1] : d), sortie = valeur('--sortie', path.join(RACINE, 'dist', `controle-${id}`));
if (!['mesure', 'images', 'phrases', 'cadres', 'questions'].includes(action) || !id) { console.error(fs.readFileSync(import.meta.filename, 'utf8').split('*/')[0].slice(3)); process.exit(1); }
const D = `public/lecons/${id}`, lis = f => fs.readFileSync(path.join(RACINE, D, f), 'utf8'), L = JSON.parse(lis('video.json')), commun = L.commun ? lis(L.commun) : '';
const voulues = suite.filter((s, i) => !s.startsWith('--') && !['--sortie', '--ecran'].includes(suite[i - 1])), scenes = L.chapitres.map(c => c.scene.replace(/\.py$/, '')).filter(s => !voulues.length || voulues.includes(s));
for (const v of voulues) if (!scenes.includes(v)) throw Error(`${id} n'a pas de scène « ${v} ».`);
const wasm = process.env.WASM || path.join(RACINE, 'engines/manim_engine.wasm'), FORMES = [[/^$/, ''], [/^HAUT = \w+$/m, 'HAUT = True'], [/^LARGE = [\d.]+$/m, 'LARGE = 21']];
/** Les mots à lire : une formule compte pour un. */
const mots = s => s.replace(/\$(?:\\.|[^$\\])*\$/g, 'x').replace(/\\[a-z]+\{/g, ' ').split(/\s+/).filter(m => /[\p{L}\d]/u.test(m)).length;

if (action === 'mesure') {
  await chargerManim(fs.readFileSync(wasm));
  let total = 0;
  for (const s of scenes) {
    const code = `${commun}\n${lis(`${s}.py`)}`, { mesures } = photosDuDossier(D, code), films = [];
    try { for (const [a, b] of FORMES) films.push(await ouvrirManim(code.replace(a, b), { sombre: true, photos: mesures })); } catch (e) { console.log(`✗ ${s}, ligne ${e.ligne - commun.split('\n').length} : ${e.message}`); process.exitCode = 1; continue; }
    const [f] = films, n = f.etapes.length; total += f.duree;
    console.log(`\n${s} : ${f.duree.toFixed(1)} s, ${n} phrases${films.every(x => x.duree === f.duree) ? '' : ' · LES FORMES N’ONT PAS LA MÊME DURÉE'}`);
    for (const a of new Set(films.flatMap(x => x.avis).map(a => `ligne ${a.ligne - commun.split('\n').length} : ${a.message}`))) console.log(`  avis, ${a}`);
    f.etapes.forEach((e, i) => { const d = (f.etapes[i + 1]?.t ?? f.duree) - e.t, m = mots(e.texte); console.log(`  ${String(i).padStart(2)}  ${e.t.toFixed(1).padStart(5)} s  ${d.toFixed(1)} s  ${String(m).padStart(2)} mots${m > 20 ? ' LONG' : ''}  ${e.texte}`); });
    films.forEach(x => x.ferme());
  }
  console.log(`\n${scenes.length} scènes, ${Math.floor(total / 60)} min ${Math.round(total % 60)} s`);
} else if (action !== 'images') {
  const { controle } = await import('./lecon-page.mjs'); await controle(action, { id, choisis: L.chapitres.map((c, k) => (scenes.includes(c.scene.replace(/\.py$/, '')) ? k : -1)).filter(k => k >= 0), ecran: valeur('--ecran', '1600x900').split('x').map(Number), sortie });
} else {
  const { build } = await import('esbuild'), { chromium } = await import('playwright-core');
  const { outputFiles: [{ text: moteur }] } = await build({ entryPoints: [path.join(RACINE, 'engines/tikz/src/manim/index.js')], bundle: true, write: false, format: 'iife', globalName: 'M', target: 'es2022' });
  const colonnes = option('--debout') ? 5 : 3, large = option('--debout') ? 380 : 640, nav = await chromium.launch({ channel: 'chrome', args: ['--enable-unsafe-webgpu', '--use-angle=metal', '--enable-gpu'] });
  fs.mkdirSync(sortie, { recursive: true });
  const octets = fs.readFileSync(wasm);
  /** Une planche : les scènes se photographient par trois, chacune dans sa page. */
  async function planche(s) {
    const code = `${commun}\n${lis(`${s}.py`)}`, { photos } = photosDuDossier(D, code), p = await nav.newPage({ viewport: { width: colonnes * (large + 8) + 8, height: 600 } });
    p.on('pageerror', e => console.log(`${s} : ${e.message}`));
    await p.route('https://lecon.invalid/**', r => (r.request().url().endsWith('.wasm') ? r.fulfill({ contentType: 'application/wasm', body: octets }) : r.fulfill({ contentType: 'text/html', body: `<meta charset=utf-8><body style="margin:0;padding:8px;box-sizing:border-box;background:#3a3f4d;display:grid;grid-template-columns:repeat(${colonnes},${large}px);gap:8px;font:14px/1.35 system-ui;color:#fff">` })));
    await p.goto('https://lecon.invalid/'); await p.addScriptTag({ content: moteur });
    const avis = await p.evaluate(async ([code, photos, l, parts]) => {
      const { chargerManim, ouvrirManim, ouvrirCarte, surfaceDeCarte } = globalThis.M ?? M; await chargerManim('/manim_engine.wasm');
      const carte = await ouvrirCarte(), f = await ouvrirManim(code, { sombre: true, soin: true, photos }), h = Math.round(l * f.cadre[1] / f.cadre[0]), fin = i => f.etapes[i + 1]?.t ?? f.duree;
      f.etapes.forEach((e, i) => { for (const q of parts) {
        const t = e.t + (fin(i) - e.t) * q - 0.03, b = document.createElement('figure'), c = Object.assign(document.createElement('canvas'), { width: l, height: h }), d = Object.assign(document.createElement('canvas'), { width: l, height: h }), g = c.getContext('2d');
        g.fillStyle = '#10235A'; g.fillRect(0, 0, l, h); f.dessine(carte ? surfaceDeCarte(carte, d, true) : d.getContext('2d'), t, true); g.drawImage(d, 0, 0);
        b.style.margin = 0; b.append(c, Object.assign(document.createElement('figcaption'), { textContent: `${i} · ${t.toFixed(1)} s · ${e.texte}` })); document.body.append(b);
      } });
      return f.avis.map(a => a.message);
    }, [option('--debout') ? code.replace(/^HAUT = \w+$/m, 'HAUT = True') : code, photos, large, option('--milieu') ? [0.5, 1] : [1]]);
    const f = path.join(sortie, `${s}${option('--debout') ? '-debout' : ''}.png`); await p.screenshot({ path: f, fullPage: true }); await p.close();
    console.log(`${f}${avis.length ? ` · ${avis.join(' | ')}` : ''}`);
  }
  const file = [...scenes]; await Promise.all([0, 1, 2].map(async () => { for (let s; (s = file.shift());) await planche(s); })); await nav.close();
}
