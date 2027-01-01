/* La finition des traits et des couleurs : angles, bouts, pointes, tirets, transparence, boules, motifs, contrastes, pixels. */
import test from 'node:test';
import assert from 'node:assert/strict';
import { Interprete } from '../src/interprete.js';
import { palette, NOMS_COULEURS } from '../src/couleurs.js';
import { Rendu, surPixels } from '../src/rendu.js';

const R = String.raw, PX = 15 * 0.0964;
const moteur = (theme = 'clair') => new Interprete({ palette: palette(theme), police: 15, mesure: t => ({ w: 6 * t.replace(/[\\${}]/g, '').length, h: 12 }) });
const rend = (code, variables = {}, it = moteur()) => it.rend(code, { k: 40, variables });
const feuilles = n => (n.t === 'g' ? n.e.flatMap(feuilles) : [n.a]);
const traits = (...a) => rend(...a).svg.flatMap(feuilles);
const nombres = d => (d.match(/-?\d*\.?\d+(?:e-?\d+)?/g) || []).map(Number);
const proche = (v, but, marge = 0.02) => assert.ok(Math.abs(v - but) <= marge, `${v} au lieu de ${but}`);
const rvb = c => c.match(/[\d.]+/g).map(Number);
const lumiere = c => { const [r, g, b] = rvb(c).map(x => ((x /= 255) <= 0.04045 ? x / 12.92 : ((x + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
const contraste = (a, b) => { const [u, v] = [lumiere(a), lumiere(b)].sort((x, y) => y - x); return (u + 0.05) / (v + 0.05); };
const clarte = c => { const y = lumiere(c); return y > 0.008856 ? 116 * Math.cbrt(y) - 16 : 903.3 * y; };

/* ---------- angles et bouts ---------- */
test('« miter limit » est lu, et la pointe d’un angle aigu tient dans le cadre', () => {
  const s = rend(R`\draw[line width=5pt,miter limit=3] (0,0) -- (3,0) -- (0,1);`);
  assert.equal(feuilles({ t: 'g', e: s.svg })[0]['stroke-miterlimit'], 3);
  assert.deepEqual(s.ignores || [], []);
  // Angle de 18,4° en (3 ; 0) : la pointe sort de w/2 ÷ sin(9,2°), soit 22,6 px, dans la direction de la bissectrice.
  const aigu = R`\draw[line width=5pt] (0,0) -- (3,0) -- (0,1);`, droit = rend(aigu).boite[2], coupe = s.boite[2];
  assert.ok(droit > coupe + 10, `cadre de ${coupe} à ${droit}`);
  // Un angle droit ne change pas le cadre.
  proche(rend(R`\draw[thick] (0,0) -- (3,0) -- (3,2);`).boite[2], 120 + 0.4 * PX, 0.1);
});

test('un bout libre est rond jusqu’à « ultra thick », droit au-delà : un trait épais a sa vraie longueur', () => {
  const cap = code => traits(code)[0]['stroke-linecap'];
  for (const ep of ['thick', 'very thick', 'ultra thick']) for (const c of ['(0,0) -- (2,0)', '(0,0) -- (2,0) -- (2,1)', '(0,0) to[bend left] (2,1)']) assert.equal(cap(`\\draw[${ep}] ${c};`), 'round', `${ep} ${c}`);
  for (const ep of ['1.7pt', '3pt', '8pt']) for (const c of ['(0,0) -- (2,0)', '(0,0) -- (2,0) -- (2,1)', '(0,0) to[bend left] (2,1)']) assert.equal(cap(`\\draw[line width=${ep}] ${c};`), null, `${ep} ${c}`);
  assert.equal(cap(R`\draw[line width=8pt,line cap=round] (0,0) -- (2,0);`), 'round', 'le choix de l’auteur passe avant');
  assert.equal(cap(R`\draw[thick] (0,0) -- (2,0) -- (2,1) -- cycle;`), null);
});

test('le fût d’une flèche suit la même règle et ne dépasse pas sous sa pointe', () => {
  const fut = code => traits(code)[0], fin = a => nombres(a.d)[2];
  const libre = fut(R`\draw[->,very thick] (0,0) -- (3,0);`), epais = fut(R`\draw[->,line width=3pt] (0,0) -- (3,0);`), double = fut(R`\draw[<->,very thick] (0,0) -- (3,0);`);
  assert.equal(libre['stroke-linecap'], 'round');
  assert.equal(epais['stroke-linecap'], null);
  assert.equal(double['stroke-linecap'], null);
  // L'arrondi est repris sur la longueur : le fût finit au même endroit, arrondi compris.
  proche(fin(libre) + libre['stroke-width'] / 2, fin(double));
  assert.equal(fut(R`\draw[->,very thick] (0,0) -- (.1,0);`)['stroke-linecap'], null, 'un fût trop court serait une pastille');
});

test('un trait double finit ouvert, ses deux bords de même longueur', () => {
  for (const a of traits(R`\draw[double,thick] (0,0) -- (2,1);`)) assert.equal(a['stroke-linecap'], null);
});

/* ---------- pointes ---------- */
test('aucune pointe ne dépasse le point visé', () => {
  // Le point le plus avancé du dessin, moitié de l'épaisseur comprise quand le contour est tracé.
  const avance = a => { const e = a.stroke && a.stroke !== 'none' ? a['stroke-width'] / 2 : 0; if (a.r !== undefined) return a.cx + a.r + e; const N = nombres(a.d); let m = -Infinity; for (let i = 0; i < N.length; i += 2) m = Math.max(m, N[i]); return m + e; };
  for (const ep of ['thin', 'thick', 'line width=2.5pt']) for (const t of ['Circle', 'Circle[open]', 'Circle[reversed]', 'Stealth', 'Stealth[open]', 'Stealth[reversed]', 'Latex[open]', 'Latex[reversed]', 'Triangle[open]', 'Triangle[reversed]']) {
    const T = traits(`\\draw[-{${t}},${ep}] (0,0) -- (3,0);`).slice(1);
    proche(Math.max(...T.map(avance)), 120, 0.1);
  }
  // Le crochet : sa courbe de Bézier avance jusqu'aux trois quarts de ses points de contrôle.
  for (const ep of ['thin', 'line width=2.5pt']) { const a = traits(`\\draw[-{Hooks},${ep}] (0,0) -- (3,0);`).at(-1), [x0, , x1] = nombres(a.d); proche(x0 + 0.75 * (x1 - x0) + a['stroke-width'] / 2, 120, 0.1); }
  assert.equal(traits(R`\draw[-{Stealth[open]}] (0,0) -- (3,0);`).at(-1)['stroke-linejoin'], 'round');
});

/* ---------- traits fins et grilles ---------- */
test('un filet reste plus léger qu’un trait ordinaire sans jamais disparaître, et l’épaisseur ne saute pas', () => {
  const w = pt => traits(`\\draw[line width=${pt}pt] (0,0) -- (2,0);`)[0]['stroke-width'];
  proche(w(0.2), 0.51); proche(w(0.1), 0.26); proche(w(0.4), 0.9);
  for (let p = 0.05, av = 0; p < 1; p += 0.05) { const x = w(p.toFixed(2)); assert.ok(x >= av && x - av < 0.14, `${p} pt : ${av} puis ${x}`); av = x; }
});

test('le quadrillage d’un repère a la même force en clair et en sombre, et n’y déplace aucune étiquette', () => {
  const code = R`\repere{-3:4}{-2:3} \draw[thick,domain=-2:3] plot (\x,{.3*\x*\x-1}) node[right] {$C_f$};`, force = {}, places = {};
  for (const theme of ['clair', 'sombre']) {
    const it = moteur(theme), s = rend(code, {}, it), papier = it.pal.couleur('white'), g = traits(code, {}, moteur(theme))[0];
    force[theme] = Math.abs(clarte(g.stroke) - clarte(papier)); places[theme] = s.etiquettes.map(e => [e.tx, e.x, e.y]);
    assert.ok(contraste(g.stroke, papier) > 1.3 && contraste(g.stroke, papier) < 1.6, `${theme} : ${contraste(g.stroke, papier)}`);
  }
  assert.ok(Math.abs(force.clair - force.sombre) < 5, `écart de clarté ${force.clair} et ${force.sombre}`);
  assert.deepEqual(places.clair, places.sombre);
});

/* ---------- transparence ---------- */
test('un objet translucide pâlit d’un bloc : flèche, fond et contour, trait double', () => {
  for (const code of [R`\draw[->,line width=4pt,opacity=.4] (0,0) -- (3,0);`, R`\draw[<->,opacity=.4] (0,0) -- (3,0);`, R`\draw[double,opacity=.4] (0,0) -- (3,0);`]) {
    const [g, ...reste] = rend(code).svg;
    assert.equal(reste.length, 0); assert.equal(g.t, 'g'); assert.equal(g.a.opacity, 0.4);
    for (const a of feuilles(g)) assert.ok(a.opacity == null && a['stroke-opacity'] == null && a['fill-opacity'] == null);
  }
  const [b] = rend(R`\filldraw[fill=blue!40,draw=blue,line width=5pt,opacity=.5] (0,0) circle (1);`).svg;
  assert.equal(b.a.opacity, 0.5); assert.ok(b.a['fill-opacity'] == null && b.a['stroke-opacity'] == null);
  // Deux opacités différentes restent deux opacités.
  const d = traits(R`\filldraw[fill=blue,draw=red,fill opacity=.3,draw opacity=.8] (0,0) circle (1);`);
  assert.ok(d.some(a => a['fill-opacity'] === 0.3) && d.some(a => a['stroke-opacity'] === 0.8 || a.opacity === 0.8));
  // Un trait plein n'est pas mis dans un groupe pour rien.
  assert.ok(rend(R`\draw[->] (0,0) -- (3,0);`).svg.every(n => n.t !== 'g' || !n.a.opacity));
});

/* ---------- tirets ---------- */
test('les tirets ne bougent pas pendant que le trait avance, ni à son arrivée', () => {
  for (const c of ['dashed,thick,trace=\\u] (0,0) -- (3.13,0)', 'dashed,->,thick,trace=\\u] (0,0) -- (3.13,0)', 'dashed,trace=\\u] (0,0) to[bend left] (3,1)', 'dotted,trace=\\u] (0,0) -- (3,0)', 'dashed,rounded corners=10pt,trace=\\u] (0,0) -- (2,0) -- (2,1.3)']) {
    const it = moteur(), motif = u => traits(`\\draw[${c};`, { u }, it)[0]['stroke-dasharray'], fin = motif(1);
    for (const u of [0.25, 0.5, 0.99, 1, 0.5]) assert.equal(motif(u), fin, `${c} à ${u}`);
  }
});

test('un éclair parcourt les tirets sans les emporter', () => {
  // Le tronçon part quelque part sur le trait : son motif est décalé d'autant, comme si le trait entier était là.
  for (const [a, b] of [[0.25, 0.75], [0.4, 0.6]]) { const [t] = traits(`\\draw[dashed,thick,trace=${a}:${b}] (0,0) -- (4,0);`); proche(nombres(t.d)[0], 160 * a); proche(t['stroke-dashoffset'], 160 * a, 0.1); }
});

test('les tirets d’un contour arrondi sont comptés sur le contour arrondi', () => {
  const a = traits(R`\draw[dashed,rounded corners=12pt] (0,0) rectangle (3,1.6);`)[0], pas = nombres(a['stroke-dasharray']).reduce((x, y) => x + y, 0);
  const r = 12 * PX, quart = r * 1.6232; // longueur d'un coin : une parabole de côtés r et r
  const L = 2 * (120 + 64) - 8 * r + 4 * quart; proche(L / pas, Math.round(L / pas), 0.02);
});

test('la plume suit le coin arrondi au lieu d’aller au sommet', () => {
  for (const u of [0.3, 0.45, 0.5, 0.55, 0.7]) {
    const N = nombres(traits(R`\draw[rounded corners=14pt,trace=\u] (0,0) -- (2,0) -- (2,2);`, { u })[0].d), [x, y] = N.slice(-2);
    assert.ok(x <= 80.01 && (x < 79 || y < -10) && !(x > 79 && y > -5), `à ${u}, la plume est en ${x} ; ${y}`);
  }
});

test('un trait dont le milieu bouge garde le même motif, même si ses bouts sont fixes', () => {
  const it = moteur(), motif = h => traits(R`\draw[dashed] (0,0) .. controls (1,\h) and (2,\h) .. (3,0);`, { h }, it)[0]['stroke-dasharray'];
  motif(1); assert.equal(motif(1.4), motif(1.9));
});

/* ---------- couleurs ---------- */
test('une boule va de la lumière à l’ombre sans revenir en arrière, dans les deux thèmes', () => {
  for (const theme of ['clair', 'sombre']) for (const c of ['red', 'blue', 'yellow', 'gray', 'green!60', 'black!70']) {
    const g = rend(`\\shade[ball color=${c}] (0,0) circle (1);`, {}, moteur(theme)).defs.find(d => d.t === 'radialGradient'), L = g.e.map(s => clarte(s.a['stop-color']));
    for (let i = 1; i < L.length; i++) assert.ok(L[i] <= L[i - 1] + 0.6, `${theme} ${c} : ${L.map(Math.round)}`);
    assert.ok(L[0] - L.at(-1) > 15, `${theme} ${c} : relief de ${L[0] - L.at(-1)}`);
    for (let i = 1; i < L.length; i++) assert.ok(L[i - 1] - L[i] < 30, `${theme} ${c} : un saut, donc une bande`);
    // Le bord le plus éloigné de la lumière touche le dernier palier : pas d'anneau uni.
    const { cx, cy, r, fx, fy } = g.a; proche((0.5 + Math.hypot(cx - fx, cy - fy)) / (r + Math.hypot(cx - fx, cy - fy)), g.e.at(-1).a.offset, 0.02);
  }
});

test('« shading angle » se compte depuis « top color », quelle que soit l’écriture', () => {
  const tour = o => { const a = rend(`\\shade[${o}] (0,0) rectangle (2,2);`).defs.find(d => d.t === 'linearGradient').a, t = a.gradientTransform ? nombres(a.gradientTransform)[0] : 0; return ((a.x2 ? 90 : 0) - t + 360) % 360; };
  assert.equal(tour('top color=red,bottom color=blue'), 0);
  assert.equal(tour('left color=red,right color=blue'), 90);
  assert.equal(tour('left color=red,right color=blue,shading angle=45'), 45);
  assert.equal(tour('top color=red,bottom color=blue,shading angle=45'), 45);
  assert.equal(tour('shading angle=45,left color=red,right color=blue'), 90);
});

test('chaque couleur nommée se voit sur le papier, en clair et en sombre', () => {
  const pales = new Set(['white', 'lightgray']);
  for (const theme of ['clair', 'sombre']) { const p = palette(theme), papier = p.couleur('white');
    for (const n of NOMS_COULEURS) if (!pales.has(n) && !(n === 'yellow' && theme === 'clair')) assert.ok(contraste(p.couleur(n), papier) >= 3, `${n} en ${theme} : ${contraste(p.couleur(n), papier).toFixed(2)}`); }
});

test('mélanges et modèles de couleur donnent les valeurs de xcolor', () => {
  const p = palette('clair'), egal = (c, but) => rvb(p.couleur(c)).forEach((v, i) => proche(v, but[i], 1));
  p.definis('a', 'RGB', '10,200,30'); p.definis('b', 'HTML', 'FF8040'); p.definis('c', 'hsb', '.6,.5,.8'); p.definis('d', 'rgb', '.2,.4,.6'); p.definis('e', 'gray', '.3');
  egal('a', [10, 200, 30]); egal('b', [255, 128, 64]); egal('c', [102, 143, 204]); egal('d', [51, 102, 153]); egal('e', [77, 77, 77]);
  egal('a!30!b', [181.5, 149.6, 53.8]); egal('a!50!b!50!d', [91.8, 133, 100]);
});

test('chaque motif a son dessin : briques décalées, points en quinconce, étoiles', () => {
  const dessin = m => rend(`\\draw[pattern=${m}] (0,0) rectangle (2,2);`).defs.find(d => d.t === 'pattern').e;
  const noms = ['north east lines', 'north west lines', 'crosshatch', 'grid', 'horizontal lines', 'vertical lines', 'dots', 'crosshatch dots', 'bricks', 'fivepointed stars', 'sixpointed stars'];
  assert.equal(new Set(noms.map(m => JSON.stringify(dessin(m)))).size, noms.length);
  assert.equal(dessin('crosshatch dots').length, 2);
  assert.equal(nombres(dessin('fivepointed stars')[0].a.d).length, 20);
  for (const m of noms) assert.equal(JSON.stringify(dessin(m)).replace(/rgb\([^)]*\)/g, ''), JSON.stringify(rend(`\\draw[pattern=${m}] (0,0) rectangle (2,2);`, {}, moteur('sombre')).defs.find(d => d.t === 'pattern').e).replace(/rgb\([^)]*\)/g, ''), `${m} : même densité dans les deux thèmes`);
});

/* ---------- pixels ---------- */
test('un trait horizontal ou vertical se pose sur des pixels entiers, d’un demi-pixel au plus', () => {
  const pose = (d, w, g) => surPixels(d, w, g), coords = (d, k) => nombres(d).filter((_, i) => i % 2 === k);
  // Un point par pixel : au milieu d'un pixel. Deux points par pixel : 0,9 px en couvre deux, le centre tombe entre eux.
  for (const [dens, reste] of [[1, 0.5], [2, 0]]) for (const x of [10, 10.2, 10.5, 10.74, 11.13]) {
    const q = pose(`M${x} 3.3L${x} 40.7`, 0.9, [0.37, 2.2, dens]), [x1, y1, x2, y2] = nombres(q.d);
    assert.equal(x1, x2); proche((((x1 - 0.37) * dens) % 1 + 1) % 1, reste, 0.01); assert.ok(Math.abs(x1 - x) <= 0.5 / dens + 0.001);
    assert.deepEqual([y1, y2], [3.3, 40.7], 'la longueur ne change pas'); proche(q.x, x1 - x, 0.001);
  }
  const r = pose('M0.3 0.2L50 0.2L50 -75.4L0.3 -75.4L0.3 0.2Z', 1, [0, 0, 1]).d;
  assert.deepEqual([...new Set(coords(r, 0))], [0.5, 50.5]); assert.deepEqual([...new Set(coords(r, 1))], [0.5, -75.5]);
  for (const d of ['M0 0L30.2 41.7', 'M0 0C1 2 3 4 5.1 6.2']) assert.equal(pose(d, 1, [0, 0, 1]).d, d, 'un trait oblique ou courbe reste à sa place');
});

test('l’affichage cale les traits à l’arrêt, pointe comprise, et laisse glisser ceux qui bougent', () => {
  // Un document réduit à ce que l'affichage en demande.
  const element = t => ({ t, A: {}, E: [], style: {}, classList: { toggle() {} }, setAttribute(k, v) { this.A[k] = v; }, removeAttribute(k) { delete this.A[k]; }, getAttribute(k) { return this.A[k] ?? null; }, append(...x) { this.E.push(...x); }, appendChild(x) { this.E.push(x); }, insertBefore(x) { this.E.push(x); }, removeChild(x) { this.E = this.E.filter(y => y !== x); }, replaceChild(a, b) { this.E[this.E.indexOf(b)] = a; }, getBoundingClientRect: () => ({ left: 0, top: 0 }) });
  const avant = globalThis.document; globalThis.document = { createElement: element, createElementNS: (_, t) => element(t) };
  try {
    const r = new Rendu(element('div')), it = moteur(), chemins = e => (e.t === 'path' ? [e.A] : e.E.flatMap(chemins)), y = a => nombres(a.d)[1];
    const montre = h => { r.affiche(rend(R`\draw[->] (0,.13) -- (2,.13); \draw (0,\h) -- (2,\h);`, { h }, it)); return chemins(r.fond); };
    assert.equal(r.svg.A['stroke-miterlimit'], 10, 'la limite de TikZ, pas celle de SVG');
    r.cadre(0, -40, 90, 50);
    let [fut, tete, mobile] = montre(1.01);
    proche(y(fut), -5.5); proche(nombres(tete.transform)[1], -0.3); proche(y(mobile), -40.5);
    r.mouvement(true); [fut, tete, mobile] = montre(1.02);
    proche(y(fut), -5.5); proche(y(mobile), -40.8, 0.001);
    r.mouvement(false); [, , mobile] = chemins(r.fond);
    proche(y(mobile), -40.5); assert.equal(y(montre(1.02)[2]), y(mobile), 'à l’arrêt, seul compte l’instant');
    r.mobile = true; [fut, tete] = montre(1.02);
    proche(y(fut), -5.2); assert.equal(tete.transform, undefined, 'la caméra glisse sans à-coups');
  } finally { globalThis.document = avant; }
});
