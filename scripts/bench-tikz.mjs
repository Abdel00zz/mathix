// Mesure le même parcours à chaque version. Lancer depuis la racine après npm run build.
// node scripts/bench-tikz.mjs [répertoire contenant le module, la feuille CSS et le WASM]
import { chromium } from 'playwright-core';
import { resolve } from 'node:path';

const moteur = resolve(process.argv[2] || 'vendor/mathix-tikz');
const scenes = {
  courbe: String.raw`%! vue -5:5 -2:3
\draw[gray,->] (-4.5,0) -- (4.5,0);
\draw[blue,domain=-4:4,samples=800] plot (\x,{sin(80*\x+\a)+.1*\x^2});`,
  surface: String.raw`%! vue -4:4 -3.2:3.2
\begin{scope}[3d view={\a}{28}]
\solide[z={(\x*\x-\y*\y)/3},maille=36,fill=blue!25,draw=blue!50,line width=.3pt]{surface}
\draw[->,red] (0,0,0) -- (0,0,2) node[above] {$z$};
\end{scope}`,
  textes: String.raw`%! vue -5:5 -3.6:3.6
\foreach \i in {1,...,7} {
  \node[text width=4cm,align=center] at ({.5*sin(\a+23*\i)},{4-\i}) {Valeur $\i$ et probabilité $\frac{1}{7}$.};
}`,
  urne: String.raw`%! vue -1.5:6.8 -4:1
\issues[mode=simultane,seuil=2,colonnes=3,taille=.7,debut=1,avance={.55+.44*sin(\a)}]{boule}{5}{2}`,
};

const browser = await chromium.launch({ channel: process.env.CHROME_CHANNEL || 'chrome', headless: true });
try {
  const page = await browser.newPage({ viewport: { width: 800, height: 650 }, deviceScaleFactor: 2 });
  page.on('pageerror', (e) => console.error(e.message));
  await page.route('**/*', (route) => {
    const path = new URL(route.request().url()).pathname;
    if (path === '/')
      return route.fulfill({
        contentType: 'text/html',
        body: '<!doctype html><meta charset="utf-8"><link rel="stylesheet" href="/mathix-tikz.css"><link rel="stylesheet" href="/katex/katex.min.css"><script src="/katex/katex.min.js"></script><main style="width:530px"></main>',
      });
    if (/^\/(mathix-tikz\.(js|css)|figure_engine\.wasm)$/.test(path)) return route.fulfill({ path: moteur + path });
    if (/^\/katex\/(katex.min.(css|js)|fonts\/[\w.-]+\.woff2?)$/.test(path))
      return route.fulfill({ path: resolve('vendor' + path) });
    return route.abort();
  });
  await page.goto('https://mathix.invalid/');
  const rapport = await page.evaluate(
    async ({ scenes, gpu }) => {
      const MT = await import('/mathix-tikz.js');
      if (!(await MT.chargerCoeur())) throw Error('Cœur indisponible');
      MT.choisisKatex(katex, MT.CLAIR);
      const lignes = [];
      for (const [nom, code] of Object.entries(scenes)) {
        const f = new MT.Figure(document.querySelector('main'), {
          code,
          variables: { a: 30 },
          commandes: false,
          theme: 'clair',
          gpu,
        });
        try {
          await document.fonts.ready;
          f.r.mouvement(true);
          const cout = [],
            delais = [];
          let avant;
          for (let n = -11; n < 80; n++) {
            const t = await new Promise(requestAnimationFrame);
            f.V.a = 35 + 1.15 * n;
            const debut = performance.now();
            f.dessine(true);
            void f.r.boite.offsetHeight;
            if (n >= 0) {
              cout.push(performance.now() - debut);
              delais.push(t - avant);
            }
            avant = t;
            if (!f.message.hidden || f.scene.ignores.length)
              throw Error(nom + ' ' + f.message.textContent + ' ' + f.scene.ignores);
          }
          const quantile = (v, q) => +v.toSorted((x, y) => x - y)[Math.ceil(q * v.length) - 1].toFixed(2);
          lignes.push({
            nom,
            support: f.r.enGPU ? 'webgl2' : 'svg',
            medianeMs: quantile(cout, 0.5),
            p95Ms: quantile(cout, 0.95),
            intervalleP95Ms: quantile(delais, 0.95),
            fps: +((1000 * delais.length) / delais.reduce((a, b) => a + b)).toFixed(1),
          });
          f.r.mouvement(false);
          if (!f.r.svg.querySelector('path, text') && !f.scene.etiquettes.length) throw Error('Arrêt sans dessin');
        } finally {
          f.detruit();
        }
      }
      const gl = document.createElement('canvas').getContext('webgl2');
      const extension = gl?.getExtension('WEBGL_debug_renderer_info');
      const pilote = extension ? gl.getParameter(extension.UNMASKED_RENDERER_WEBGL) : null;
      return { version: MT.version, dpr: devicePixelRatio, pilote, lignes };
    },
    { scenes, gpu: process.env.TIKZ_GPU === '0' ? false : process.env.TIKZ_GPU === '1' ? true : undefined }
  );
  console.log(JSON.stringify(rapport, null, 2));
} finally {
  await browser.close();
}
