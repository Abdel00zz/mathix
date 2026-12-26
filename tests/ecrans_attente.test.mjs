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

test('le verset change à chaque attente, et tous passent avant qu’un premier ne revienne', async (t) => {
  const range = new Map();
  const avant = Object.getOwnPropertyDescriptor(globalThis, 'localStorage');
  Object.defineProperty(globalThis, 'localStorage', { configurable: true, value: { getItem: (k) => range.get(k) ?? null, setItem: (k, v) => range.set(k, v) } });
  t.after(() => (avant ? Object.defineProperty(globalThis, 'localStorage', avant) : delete globalThis.localStorage));
  const { passeVerset } = await import('../assets/js/qalam.js');
  const versets = JSON.parse(lis('assets/js/qalam-versets.json')).map((v) => v.nom);
  const tour = versets.map(() => passeVerset());
  assert.deepEqual([...tour].sort(), [...versets].sort());
  assert.equal(passeVerset(), tour[0], 'puis la suite recommence');
  // Une liste ouverte avant que son écran ne se montre : son verset passe la fois suivante.
  const vu = passeVerset();
  passeVerset(-1);
  assert.equal(passeVerset(), vu);
  for (const abime of ['', 'abc', '-50', '99999']) { range.set('mathplus:verset', abime); assert.ok(versets.includes(passeVerset())); }
});

test('sous la jauge : ce qui se charge, la part réelle et la fin', () => {
  const js = lis('assets/js/qalam.js'), html = lis('engines/rust/mathix_frontend/src/html.rs');
  assert.match(html, /<p class="qm-quoi" dir="ltr"><span>\{label\}<\/span><b>0 %<\/b><\/p>/);
  assert.match(js, /Math\.round\(montre \* 100\)/, 'le pourcentage est celui de la jauge');
  // Sur un réseau lent, l'écran peut se redessiner : ce n'est pas la page attendue, la jauge ne doit pas s'achever.
  assert.match(lis('assets/js/wasm-host.js'), /const encore = \(e\.html \|\| ''\)\.includes\('class="mx-loader'\);\s*const since = releaseLoader\([^;]*encore \}\);/);
  assert.match(lis('assets/js/stage.js'), /if \(encore\) \{ entry\.go\(\); return since; \}\s*(\/\/[^\n]*\s*)*let prete/);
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
  assert.ok(css.includes(`[data-lieu="fiche"] { color-scheme: light; --dark: 0; background: ${papier}; }`), 'une fiche attend sur son propre papier');
});
