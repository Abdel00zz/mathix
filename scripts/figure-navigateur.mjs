// Rendu local du moteur compilé avec les polices de l'application.
import { chromium } from 'playwright-core';
import { resolve } from 'node:path';

export async function avecPage(pageHTML, action, echelle = 1) {
  const navigateur = await chromium.launch({ channel: process.env.CHROME_CHANNEL || 'chrome', headless: true });
  try {
    const page = await navigateur.newPage({ viewport: { width: 794, height: 1122 }, deviceScaleFactor: echelle });
    page.on('pageerror', e => { throw e; });
    await page.route('**/*', route => {
      const chemin = new URL(route.request().url()).pathname;
      if (chemin === '/') return route.fulfill({ contentType: 'text/html', body: pageHTML });
      if (/^\/(mathix-tikz|katex)(\/fonts)?\/[\w.-]+\.(js|css|woff2?|wasm)$/.test(chemin)) {
        return route.fulfill({ path: resolve('vendor' + chemin) });
      }
      return route.abort();
    });
    await page.goto('https://mathix.invalid/');
    await page.evaluate(async () => {
      const MT = await import('/mathix-tikz/mathix-tikz.js');
      if (!await MT.chargerCoeur()) throw Error('Calcul Rust indisponible');
      MT.choisisKatex(katex, MT.CLAIR);
      window.MT = MT;
    });
    return await action(page);
  } finally {
    await navigateur.close();
  }
}
