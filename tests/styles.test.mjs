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
  assert.match(fs.readFileSync('engines/rust/mathix_frontend/src/html.rs', 'utf8'), /<div class="qm-zellige"><span><i><\/i><i><\/i><b><\/b><\/span><\/div>/);
  for (const nom of ['qm-mene', 'qm-suit', 'qm-pivot']) {
    const angles = [...new RegExp(`@keyframes ${nom} \\{.*`).exec(css)[0].matchAll(/rotate\((-?\d+)deg\)/g)].map((m) => Number(m[1]));
    assert.equal(angles.length, 3);
    assert.ok((angles[2] - angles[0]) % 90 === 0, `${nom} : un carré revient sur lui-même tous les 90°`);
  }
});
