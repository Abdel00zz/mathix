// Dessine les mêmes instants d'une scène Manim avec la carte graphique et sur un canevas ordinaire, puis les compare.
// À l'instant où ils diffèrent le plus, chacun est aussi mesuré contre une image idéale : la même, huit fois plus grande, puis moyennée.
// node scripts/compare-carte.mjs [--sortie dossier] [--module dossier de manim.js et manim_engine.wasm] scene.py…
import { chromium } from 'playwright-core';
import fs from 'node:fs';
import path from 'node:path';

const args = process.argv.slice(2), prends = (n, d) => { const k = args.indexOf(n); return k < 0 ? d : args.splice(k, 2)[1]; };
const module = path.resolve(prends('--module', 'vendor/mathix-tikz')), sortie = prends('--sortie', null), largeur = +prends('--largeur', 1170);
const nav = await chromium.launch({ channel: process.env.CHROME_CHANNEL || 'chrome', headless: true, args: ['--enable-unsafe-webgpu', '--use-angle=metal', '--enable-gpu'] });
let ecarts = 0;
try {
  const page = await nav.newPage();
  page.on('console', (m) => { if (m.type() === 'error' || m.type() === 'warning') console.error('  page :', m.text().slice(0, 600)); });
  await page.route('**/*', (r) => {
    const p = new URL(r.request().url()).pathname;
    if (p === '/') return r.fulfill({ contentType: 'text/html', body: '<!doctype html><meta charset="utf-8"><main style="width:390px"></main>' });
    if (/^\/manim(\.js|_engine\.wasm)$/.test(p)) return r.fulfill({ path: module + p });
    return r.abort();
  });
  await page.goto('https://mathix.invalid/');
  const pret = await page.evaluate(async () => {
    globalThis.M = await import('/manim.js');
    await M.chargerManim('/manim_engine.wasm');
    globalThis.carte = await M.ouvrirCarte();
    return !!carte;
  });
  if (!pret) throw new Error('Ce Chrome n’offre pas WebGPU.');
  if (sortie) fs.mkdirSync(sortie, { recursive: true });
  for (const f of args) {
    const nom = path.basename(f, '.py');
    const r = await page.evaluate(async ({ source, largeur, images }) => {
      let film;
      try { film = await M.ouvrirManim(source); } catch (e) { return { faute: e.message }; }
      const h = Math.round((largeur * film.cadre[1]) / film.cadre[0]), neuf = () => Object.assign(document.createElement('canvas'), { width: largeur, height: h });
      const g = neuf(), s = M.surfaceDeCarte(carte, g, false), a = neuf().getContext('2d', { alpha: false, willReadFrequently: true }), b = neuf().getContext('2d', { alpha: false, willReadFrequently: true });
      let pire = { part: -1 };
      const T = film.duree ? [0.13, 0.37, 0.5, 0.71, 0.93, 1].map((x) => x * film.duree) : [0];
      try {
        for (const t of T) {
          carte.appareil.pushErrorScope('validation');
          film.dessine(s, t);
          a.drawImage(g, 0, 0);
          const faute = await carte.appareil.popErrorScope();
          if (faute) return { faute: faute.message };
          film.dessine(b, t);
          const A = a.getImageData(0, 0, largeur, h).data, B = b.getImageData(0, 0, largeur, h).data;
          let max = 0, somme = 0, loin = 0;
          for (let k = 0; k < A.length; k += 4) { const d = Math.max(Math.abs(A[k] - B[k]), Math.abs(A[k + 1] - B[k + 1]), Math.abs(A[k + 2] - B[k + 2])); if (d > max) max = d; somme += d; if (d > 48) loin++; }
          const part = (1e4 * loin) / (largeur * h);
          if (part > pire.part) pire = { part, t, max, moyen: somme / (largeur * h), images: images ? [a.canvas.toDataURL().split(',')[1], b.canvas.toDataURL().split(',')[1]] : null };
        }
        // L'image idéale : chaque pixel y est la moyenne de soixante-quatre autres.
        const Z = 8, g8 = Object.assign(document.createElement('canvas'), { width: largeur * Z, height: h * Z }).getContext('2d', { alpha: false, willReadFrequently: true }), ideal = new Float64Array(largeur * h * 3);
        film.dessine(g8, pire.t);
        for (let y = 0; y < h * Z; y += Z) { const d = g8.getImageData(0, y, largeur * Z, Z).data; for (let k = 0, i = 0; k < d.length; k += 4, i++) { const j = 3 * ((y / Z) * largeur + Math.floor((i % (largeur * Z)) / Z)); for (let c = 0; c < 3; c++) ideal[j + c] += d[k + c] / Z / Z; } }
        film.dessine(s, pire.t); a.drawImage(g, 0, 0); film.dessine(b, pire.t);
        [pire.carte, pire.canevas] = [a, b].map((x) => { const D = x.getImageData(0, 0, largeur, h).data; let e2 = 0; for (let k = 0; k < largeur * h; k++) { let e = 0; for (let c = 0; c < 3; c++) e = Math.max(e, Math.abs(D[4 * k + c] - ideal[3 * k + c])); e2 += e * e; } return Math.sqrt(e2 / largeur / h); });
        // Temps complet d'une image, la carte ou le canevas ayant fini. `pose` : la part du moteur, la même des deux côtés.
        const n = 40, c = neuf().getContext('2d', { alpha: false }), milieu = (l) => l.sort((x, y) => x - y)[n >> 1];
        const mesure = async (fait, fin) => { const l = []; for (let k = 0; k < n; k++) { const x = performance.now(); fait((film.duree * k) / n); const y = performance.now(); await fin?.(); l.push([y - x, performance.now() - x]); } return [milieu(l.map((x) => x[0])), milieu(l.map((x) => x[1]))]; };
        const [pose] = await mesure((t) => film.image(t, largeur)), [cpu, tout] = await mesure((t) => film.dessine(s, t), () => carte.appareil.queue.onSubmittedWorkDone()), [cpu2, tout2] = await mesure((t) => film.dessine(c, t), () => c.getImageData(0, 0, 1, 1));
        return { ...pire, pose, cpu, tout, cpu2, tout2 };
      } catch (e) { return { faute: e.message }; } finally { s.ferme(); film.ferme(); }
    }, { source: fs.readFileSync(f, 'utf8'), largeur, images: !!sortie });
    if (r.faute) { ecarts++; console.log(`${nom.padEnd(26)} FAUTE ${r.faute.slice(0, 300)}`); continue; }
    // Au-delà du seuil, une scène n'est à regarder que si la carte est la moins juste des deux.
    const juste = r.carte <= r.canevas;
    if (r.part > 5 && !juste) ecarts++;
    console.log(`${nom.padEnd(26)} pixels très différents ${r.part.toFixed(2).padStart(7)} ‱, écart max ${String(r.max).padStart(3)}, moyen ${r.moyen.toFixed(3)}, à ${r.t.toFixed(2)} s | loin de l'idéal : carte ${r.carte.toFixed(2)}, canevas ${r.canevas.toFixed(2)} | moteur ${r.pose.toFixed(2)} ms ; carte ${r.cpu.toFixed(2)}, fini ${r.tout.toFixed(2)} ; canevas ${r.cpu2.toFixed(2)}, fini ${r.tout2.toFixed(2)}`);
    if (sortie) r.images.forEach((x, k) => fs.writeFileSync(path.join(sortie, `${nom}-${k ? 'canevas' : 'carte'}.png`), Buffer.from(x, 'base64')));
  }
} finally { await nav.close(); }
console.log(ecarts ? `${ecarts} scène(s) à regarder.` : 'Les deux dessins se confondent, ou celui de la carte est le plus juste.');
process.exitCode = ecarts ? 1 : 0;
