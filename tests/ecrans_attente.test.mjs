// Écrans d'attente : la durée, le vrai chargement et le fond (assets/js/qalam.js, stage.js).
import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';

const lis = (f) => fs.readFileSync(new URL(`../${f}`, import.meta.url), 'utf8');

/** Un écran réduit à sa jauge : sept tesselles et leur part remplie. */
function ecran() {
  const cases = Array.from({ length: 7 }, () => {
    const c = { part: 0, ici: false };
    c.style = { setProperty: (_, v) => { c.part = Number(v); } };
    c.toggleAttribute = (_, oui) => { c.ici = oui; };
    return c;
  });
  const jauge = { children: cases, dataset: {}, isConnected: true, matches: (s) => s === '.qm-jauge' };
  return { jauge, part: () => cases.reduce((s, c) => s + c.part, 0) / 7 };
}

test('un écran d’attente reste 3,5 s et sa jauge suit le travail réel', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  let heure = 0;
  t.mock.method(performance, 'now', () => heure);
  const avance = (ms) => { for (let k = 0; k < ms; k += 50) { heure += 50; t.mock.timers.tick(50); } };
  const { acheveJauge, ATTENTE_MS, suis, suisJauge } = await import('../assets/js/qalam.js');
  assert.equal(ATTENTE_MS, 3500);

  const { jauge, part } = ecran();
  let arrive;
  suis(new Promise((ok) => { arrive = ok; }));
  suisJauge(jauge, performance.timeOrigin);
  avance(6000);
  assert.equal(part(), 0, 'rien n’est arrivé : la jauge n’avance pas');
  arrive();
  await Promise.resolve();
  await Promise.resolve();
  avance(200);
  assert.ok(Math.abs(part() - 0.5) < 1e-9, 'le document est là, la page reste à préparer');
  acheveJauge(jauge);
  avance(200);
  assert.ok(Math.abs(part() - 1) < 1e-9);
  jauge.isConnected = false;
});

test('la durée minimale vaut pour l’ouverture, les pages et les fiches', () => {
  const scene = lis('assets/js/stage.js'), fiche = lis('assets/js/express/runtime.js');
  assert.match(scene, /el === splash \? performance\.getEntriesByType\('paint'\)/, 'l’ouverture compte depuis sa première image');
  assert.match(scene, /retard \+ ATTENTE_MS - shown/);
  assert.match(fiche, /await delai\(ATTENTE_MS - attenteDepuis\(\)\);\s*lever\(\);/);
});

test('le fond d’un écran d’attente est celui de la plateforme', () => {
  const css = lis('assets/css/qalam.css'), scene = lis('assets/css/stage.css');
  assert.match(css, /background:\s*radial-gradient\([^;]*var\(--bg\);/);
  assert.match(scene, /\.mx-loader \{\s*--st-bg: var\(--bg\);/);
  const papier = /--papier:(#\w+)/.exec(lis('assets/css/express.css'))[1];
  assert.ok(css.includes(`[data-q="iqra"] { color-scheme: light; --dark: 0; background: ${papier}; }`), 'une fiche attend sur son propre papier');
});
