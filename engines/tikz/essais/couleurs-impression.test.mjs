import test from 'node:test';
import assert from 'node:assert/strict';
import { palette, NOMS_DVIPS } from '../src/couleurs.js';
import { Interprete } from '../src/interprete.js';
import { versLatex } from '../src/latex.js';

test('les encres dvips et leurs mélanges arrivent dans le SVG', () => {
  const it = new Interprete({ palette: palette(), police: 15 });
  const s = it.rend(String.raw`\filldraw[draw=Rhodamine,fill=Goldenrod!35!SeaGreen] (0,0) circle (1);
    \draw[SpringGreen] (-1,0) -- (1,0);`, { k: 40 });
  assert.deepEqual(s.ignores, []);
  assert.equal(s.svg[0].a.stroke, 'rgb(255,46,255)');
  assert.equal(s.svg[0].a.fill, 'rgb(141,246,97)');
  assert.equal(s.svg[1].a.stroke, 'rgb(189,255,61)');
});

test('une encre CMJN peut être redéfinie localement sans modifier le thème', () => {
  const p = palette('sombre', { blue: '#123456' });
  p.definis('encre', 'cmyk', '.98,.13,0,.43');
  assert.equal(p.couleur('MidnightBlue!35'), p.couleur('encre!35!White'));
  assert.equal(p.couleur('Black'), p.couleur('black'));
  assert.equal(p.couleur('blue'), 'rgb(18,52,86)');
  assert.equal(p.couleur('Blue'), 'rgb(0,0,255)');
  p.definis('MidnightBlue', 'HTML', '123456');
  assert.equal(p.couleur('MidnightBlue!35'), p.couleur('blue!35'));
  assert.equal(palette().couleur('MidnightBlue'), 'rgb(3,126,145)');
});

test('l’export déclare dvipsnames avant TikZ uniquement si nécessaire', () => {
  const option = '\\PassOptionsToPackage{dvipsnames}{xcolor}';
  const code = '\\begin{tikzpicture}[draw=NavyBlue!45]\\draw (0,0) -- (1,1);\\end{tikzpicture}';
  const tex = versLatex(code, {}, {}, { document: true });
  assert.equal(NOMS_DVIPS.length, 68);
  assert.ok(tex.includes(option) && tex.indexOf(option) < tex.indexOf('\\usepackage{tikz}'));
  assert.ok(versLatex(code).includes('% ' + option));
  assert.doesNotMatch(versLatex('% NavyBlue\n' + code.replace('NavyBlue', 'blue')), /dvipsnames/);
});
