import assert from 'node:assert/strict';
import fs from 'node:fs';
import test from 'node:test';

const feuilles = fs.readdirSync('assets/css').filter((f) => f.endsWith('.css'));

test('aucune règle ne surveille toute la page avec :has()', () => {
  // `body:has(#dash)` faisait recalculer 30 000 éléments à chaque figure dessinée : une fiche
  // s'ouvrait deux fois plus lentement. Un attribut posé sur <body> ou <html> suffit.
  for (const f of feuilles) {
    const css = fs.readFileSync(`assets/css/${f}`, 'utf8').replace(/\/\*[\s\S]*?\*\//g, '');
    assert.doesNotMatch(css, /(?:^|[\s,{}])(?::root|html|body|\*|#app)(?:\[(?!data-v="admin")[^\]]*\])*:has\(/m, f); // l'administration est à part
  }
});

test('les écrans d’attente ne bougent que par transform et opacity', () => {
  const css = fs.readFileSync('assets/css/qalam.css', 'utf8');
  for (const [, nom, corps] of css.matchAll(/@keyframes ([\w-]+) \{([\s\S]*?)\n?\}\s*(?=@|$)/g)) {
    for (const [, prop] of corps.matchAll(/[{;]\s*([a-z-]+):/g)) assert.match(prop, /^(transform|opacity)$/, `${nom} : ${prop}`);
  }
});

test('les calligraphies : chaque lettre a sa trajectoire de plume', () => {
  const { formes, versets } = JSON.parse(fs.readFileSync('assets/js/qalam-traces.json', 'utf8'));
  assert.deepEqual(Object.keys(versets).sort(), ['ilm', 'iqra', 'taha', 'zumar', 'zumar-tel']);
  for (const { i } of Object.values(versets)) {
    for (const it of i) {
      assert.ok(formes[it[5]]);
      if (it[0] === 0) assert.ok(it[8] > 0 && formes[it[9]] && it[10] > 0 && it[11] > 0);
    }
  }
});

test('le zellige d’attente tourne autour de son centre, et finit chaque tour comme il commence', () => {
  const css = fs.readFileSync('assets/css/qalam.css', 'utf8');
  const html = fs.readFileSync('engines/rust/mathix_frontend/src/html.rs', 'utf8');
  assert.match(html, /<div class="qm-zellige"><span>\{tesselles\}<b><\/b><\/span><\/div>/);
  assert.match(html, /tesselles: String = \(0\.\.8\)/);
  const image = (nom) => new RegExp(`@keyframes ${nom} \\{.*`).exec(css)[0];
  const angle = (nom) => Number(/rotate\((-?\d+)deg\)/.exec(image(nom))[1]);
  assert.ok(angle('qm-tourne') % 90 === 0, 'deux couleurs alternent : le dessin se répète tous les 90°');
  assert.ok(angle('qm-pivot') % 45 === 0, 'une seule couleur : la petite étoile se répète tous les 45°');
  assert.match(image('qm-ouvre'), /0%[^{]*100% \{ transform: none; \}/, 'les tesselles reviennent à leur place');
});
