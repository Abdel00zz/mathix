#!/usr/bin/env node
/**
 * Compose les calligraphies des écrans d'attente.
 *   node scripts/qalam.mjs                      refait les dessins
 *   node scripts/qalam.mjs --planche f.html     et une planche à regarder, lettre par lettre, avant de publier
 *
 * Entrée : assets/js/qalam-versets.json, dans l'ordre où l'élève les voit. `ar` est le texte arabe entièrement
 * vocalisé, ligne par ligne ; `tel`, d'autres lignes pour un écran étroit ; `sens` et `source`, ce qui s'affiche dessous.
 * Sortie : assets/js/qalam-traces.json, et la taille de chaque dessin (`boite`) dans le premier fichier.
 * Les quatre calligraphies d'origine (taha, iqra, ilm, zumar) ont été fournies : elles ne sont jamais refaites.
 *
 * Écriture maghribie : le qaf a un point au-dessus, le fa un point au-dessous. Les lettres viennent de
 * Bouazzi Maghribi (assets/fonts/QALAM-LICENCE.txt). Il manque ص ض, ainsi que ع س ه ة finals et ق ف ط
 * au milieu d'un mot : un texte qui en a besoin est refusé.
 */
import fs from 'node:fs';

const TEXTES = 'assets/js/qalam-versets.json', TRACES = 'assets/js/qalam-traces.json';
const FOURNIS = new Set(['taha', 'iqra', 'ilm', 'zumar']), FORMES_FOURNIES = 98;

// Une lettre : [forme, avance, trajet de la plume, son épaisseur, sa longueur, sa durée,
//   voyelle au-dessus [x, bas], voyelle au-dessous [x, haut], points au-dessus [x, y], points au-dessous [x, y]]
// Repère d'un glyphe : la ligne d'écriture est y = 0, vers le bas ; x = 0 est le bord gauche.
const L = {
  'ا s': [16, 199, 17, 143, 732, 220, [66, -695], [100, 45], [66, -758], [100, 142]],
  'ا f': [48, 209, 49, 157, 962, 220, [80, -695], [100, 45], [80, -758], [100, 142]],
  'ٮ i': [6, 133, 7, 154, 366, 138, [57, -300], [57, 45], [56, -355], [56, 100]],
  'ٮ m': [10, 180, 0, 0, 0, 0, [100, -195], [100, 45], [100, -262], [100, 100]],
  'ٮ f': ['beh_f', 661, 0, 0, 0, 0, [330, -645], [330, 45], [330, -300], [330, 114]],
  'ٮ s': [70, 621, 0, 0, 0, 0, [320, -645], [320, 45], [328, -300], [328, 114]],
  'ح i': [61, 437, 0, 0, 0, 0, [234, -370], [230, 45], [233, -390], [230, 100]],
  'ح m': [96, 440, 0, 0, 0, 0, [234, -370], [230, 45], [233, -390], [230, 100]],
  'د s': [73, 396, 0, 0, 0, 0, [200, -460], [150, 90], [254, -422], null],
  'د f': [20, 391, 0, 0, 0, 0, [200, -460], [140, 92], [254, -422], null],
  'ر s': [54, 383, 0, 0, 0, 0, [300, -262], [200, 250], [287, -307], null],
  'ر f': [46, 385, 0, 0, 0, 0, [230, -100], [200, 300], [230, -160], null],
  'س i': [50, 394, 0, 0, 0, 0, [183, -264], [190, 45], null, null],
  'س m': [8, 455, 0, 0, 0, 0, [228, -235], [228, 45], null, null],
  'ط i': [85, 418, 0, 0, 0, 0, [84, -343], [210, 45], [392, -392], null],
  'ع i': [77, 311, 0, 0, 0, 0, [190, -425], [190, 60], null, null],
  'ع m': [35, 406, 0, 0, 0, 0, [203, -299], [203, 42], null, null],
  'ڡ i': [0, 266, 0, 0, 0, 0, [130, -355], [130, 45], [160, -409], [125, 100]],
  'ك i': ['kaf_i', 504, 0, 0, 0, 0, [200, -480], [230, 60], null, null],
  'ك f': [56, 600, 0, 0, 0, 0, [328, -366], [300, 45], null, null],
  'ل i': [18, 156, 0, 0, 0, 0, [84, -701], [84, 45], null, null],
  'ل m': [37, 262, 0, 0, 0, 0, [81, -695], [131, 42], null, null],
  'ل f': [2, 711, 0, 0, 0, 0, [351, -607], [330, 345], null, null],
  'ل s': ['lam_s', 643, 0, 0, 0, 0, [330, -330], [330, 345], null, null],
  'م i': [90, 236, 0, 0, 0, 0, [110, -236], [103, 42], null, null],
  'م m': [39, 253, 0, 0, 0, 0, [134, -237], [126, 42], null, null],
  'م f': [52, 405, 0, 0, 0, 0, [235, -233], [237, 99], null, null],
  'م s': ['meem_s', 397, 0, 0, 0, 0, [235, -250], [237, 99], null, null],
  'ں s': [41, 653, 0, 0, 0, 0, [327, -229], [330, 345], [326, -167], null],
  'ں f': [22, 675, 0, 0, 0, 0, [327, -229], [330, 345], [326, -167], null],
  'ه i': [4, 346, 0, 0, 0, 0, [127, -470], [170, 45], null, null],
  'ه m': [92, 338, 0, 0, 0, 0, [150, -383], [170, 45], null, null],
  'و s': [42, 383, 0, 0, 0, 0, [283, -232], [290, 189], null, null],
  'و f': [12, 437, 0, 0, 0, 0, [290, -232], [347, 189], null, null],
  'ى s': [14, 1084, 0, 0, 0, 0, [900, -260], [600, 380], null, [612, 359]],
  'ى f': [75, 888, 0, 0, 0, 0, [780, -190], [600, 380], null, [613, 373]],
  'لا s': [44, 522, 0, 0, 0, 0, [430, -660], [200, 45], [122, -690], [170, 142]],
  'لا f': ['lamalef_f', 360, 0, 0, 0, 0, [430, -660], [200, 45], [105, -690], [170, 142]],
  'ـ m': [87, 100, 88, 0, 0, 0, null, null, null, null],
};
// Les cinq lettres qui n'étaient dans aucune des calligraphies fournies : contour de la police, trajet et épaisseur de la plume.
const NOUVELLES = {
  kaf_i: {
    contour: 'M447 36Q430 36 391 22Q360 12 336 6Q312 0 286 0H0L-10 -26L0 -52H359Q405 -52 428 -64Q450 -75 450 -92Q450 -111 426 -126Q403 -141 369 -141L147 -142Q107 -142 84 -160Q62 -177 62 -205Q62 -237 90 -269L316 -522L320 -570L390 -578L397 -573V-535L128 -235Q113 -219 113 -208Q113 -194 147 -194L369 -193Q424 -193 459 -164Q494 -136 494 -83Q494 -69 491 -52L481 0Q476 36 447 36Z',
    boite: [-10, -578, 504, 614],
    trajet: 'M382 -606L352 -546L96 -262Q52 -200 104 -172Q126 -166 150 -167L366 -167Q474 -162 471 -80Q464 4 392 -14L300 -26L-26 -26',
    large: 128,
  },
  beh_f: {
    contour: 'M575 -66Q546 -36 486 -18Q425 0 329 0Q239 0 166 -36Q94 -72 52 -138Q10 -203 10 -289Q10 -383 54 -454Q98 -524 168 -562Q239 -599 317 -599Q412 -599 484 -545L479 -537Q410 -582 328 -582Q255 -582 192 -548Q129 -514 90 -448Q52 -382 52 -289Q52 -216 90 -162Q127 -108 190 -80Q254 -51 329 -51Q458 -51 514 -87Q500 -96 492 -111Q485 -126 485 -143Q485 -170 500 -189Q516 -208 543 -208Q567 -208 586 -186Q605 -163 605 -133Q605 -113 597 -98Q604 -73 617 -62Q630 -52 650 -52H661L671 -26L661 0H650Q620 0 602 -16Q584 -33 575 -66Z',
    boite: [10, -599, 661, 599],
    trajet: 'M686 -26Q600 -20 586 -92Q560 -170 545 -132Q500 -30 330 -25Q36 -30 32 -289Q36 -590 318 -591Q410 -590 500 -534',
    large: 150,
  },
  lamalef_f: {
    contour: 'M293 -38Q280 -17 260 -6Q239 5 215 5Q182 5 156 -17Q129 -39 117 -80L14 -70L10 -85Q151 -137 248 -243Q226 -351 188 -433Q150 -515 105 -515Q41 -515 41 -423Q41 -381 55 -313L43 -310Q21 -386 21 -449Q21 -505 42 -536Q62 -567 105 -567Q169 -567 216 -488Q263 -409 290 -295Q381 -420 424 -607L468 -619L476 -613Q479 -580 479 -548Q479 -517 478 -503L446 -494Q396 -336 304 -229Q315 -160 315 -123Q315 -104 312 -87Q316 -52 354 -52H360L370 -26L360 0H354Q331 0 316 -8Q302 -17 293 -38ZM202 -47Q263 -47 263 -123Q263 -143 258 -180Q205 -128 134 -89Q145 -68 163 -58Q181 -47 202 -47Z',
    boite: [10, -619, 469, 624],
    trajet: 'M456 -646Q420 -400 270 -236Q150 -116 -4 -76L124 -90Q150 -10 226 -18Q300 -20 384 -26Q296 -30 290 -130Q270 -300 214 -440Q150 -572 92 -542Q14 -520 40 -400L52 -296',
    large: 118,
  },
  lam_s: {
    contour: 'M20 21Q20 6 24 -30H35Q34 -19 34 2Q34 128 111 188Q188 249 308 249Q384 249 446 212Q509 176 545 112Q581 48 581 -30V-427Q581 -445 580 -455Q516 -516 516 -564Q516 -608 567 -645H577Q604 -607 618 -548Q633 -490 633 -427V-30Q633 60 590 136Q546 212 472 256Q397 301 308 301Q234 301 168 268Q102 236 61 172Q20 109 20 21Z',
    boite: [20, -645, 613, 946],
    trajet: 'M570 -643Q516 -566 608 -476L607 -40Q588 280 304 275Q40 262 27 -46',
    large: 151,
  },
  meem_s: {
    contour: 'M321 295Q151 295 80 220Q10 145 10 42Q10 -20 34 -76Q59 -131 112 -166Q164 -201 244 -201Q299 -201 330 -174Q360 -148 360 -103Q360 -67 338 -44Q315 -20 274 -20Q227 -20 199 -51Q171 -82 170 -136Q116 -116 89 -68Q62 -19 62 42Q62 274 362 274Q444 274 545 257L547 266Q419 295 321 295ZM274 -72Q308 -72 308 -103Q308 -127 293 -138Q278 -149 244 -149Q229 -149 222 -148V-143Q222 -72 274 -72Z',
    boite: [10, -201, 537, 496],
    trajet: 'M196 -148Q200 -44 276 -46Q344 -56 334 -110Q318 -178 240 -175Q58 -166 36 42Q52 290 330 285Q450 284 572 254',
    large: 112,
  },
};
// Lettre écrite → [squelette, points] : un nombre positif au-dessus, négatif au-dessous, 'ء' une hamza.
const LETTRES = {
  ا: ['ا'], أ: ['ا', 'ء'], إ: ['ا', '-ء'], ب: ['ٮ', -1], ت: ['ٮ', 2], ث: ['ٮ', 3], ج: ['ح', -1], ح: ['ح'], خ: ['ح', 1], د: ['د'], ذ: ['د', 1],
  ر: ['ر'], ز: ['ر', 1], س: ['س'], ط: ['ط'], ظ: ['ط', 1], ع: ['ع'], غ: ['ع', 1], ف: ['ڡ', -1], ق: ['ڡ', 1], ك: ['ك'], ل: ['ل'], م: ['م'],
  ن: ['ں', 1], ه: ['ه'], و: ['و'], ي: ['ى', -2], ى: ['ى'], ئ: ['ى', 'ء'], ـ: ['ـ'],
};
const SANS_SUITE = new Set(['ا', 'د', 'ر', 'و', 'لا']); // ces lettres ne se lient pas à la suivante
const VOYELLES = /[ً-ْ]/;
const [FATHATAN, DAMMATAN, , FATHA, DAMMA, KASRA, CHADDA, SOUKOUN] = 'ًٌٍَُِّْ';
const ESPACE = 200, ENTRE = 1120, JEU = 84, MARGE = 26; // écart des mots, écart minimal des lignes d'écriture, blanc entre deux encres

const d = JSON.parse(fs.readFileSync(TRACES, 'utf8'));
const textes = JSON.parse(fs.readFileSync(TEXTES, 'utf8'));
const { formes, versets } = d;
formes.length = FORMES_FOURNIES;
for (const nom of Object.keys(versets)) if (!FOURNIS.has(nom.replace(/-tel$/, ''))) delete versets[nom];
const forme = (p) => { const k = formes.indexOf(p); return k < 0 ? formes.push(p) - 1 : k; };
const boites = {}; // boîte de chaque forme, reprise des versets fournis
for (const v of Object.values(versets)) for (const it of v.i) boites[it[5]] ??= { boite: it[6], ...(it[0] === 0 ? { t: it[8], trajet: it[9], large: it[10], long: it[11] } : {}) };

/** Déplace un tracé (commandes absolues). */
const glisse = (p, dx, dy) => p.replace(/([A-Z])([^A-Z]*)/g, (_, c, n) => {
  const v = (n.match(/-?[\d.]+/g) || []).map(Number);
  return c + (c === 'H' ? v.map((x) => x + dx) : c === 'V' ? v.map((y) => y + dy) : v.map((x, k) => x + (k % 2 ? dy : dx))).join(' ');
});
const [CHADDA_SEULE] = formes[29].split('Z');
const [bx, by, bl, bh] = [66, -680, 147, 108]; // la damma
const SIGNES = {
  [FATHA]: [24], [KASRA]: [27], [SOUKOUN]: [32], [DAMMA]: [33], [FATHATAN]: [84], [CHADDA + FATHA]: [29], [CHADDA + KASRA]: [58],
  [CHADDA + DAMMA]: [forme(`${CHADDA_SEULE}Z${glisse(formes[33], 3, -92)}`), [60, -772, 158, 190]],
  [DAMMATAN]: [forme(formes[33] + glisse(formes[33], -84, -46)), [bx - 84, by - 46, bl + 84, bh + 46]],
};
const point = (n) => { // le point d'encre, une, deux ou trois fois, centré en (0, 0)
  const un = glisse(formes[34], -160.5, 409);
  if (n === 1) return [forme(un), [-41, -41, 81, 82]];
  if (n === 2) return [forme(glisse(un, -42, 0) + glisse(un, 42, 0)), [-83, -41, 165, 82]];
  return [forme(glisse(un, -42, 0) + glisse(un, 42, 0) + glisse(un, 0, -86)), [-83, -127, 165, 168]];
};
const HAMZA = [forme(glisse(formes[60], -66.5, 758)), [-65, -76, 129, 151]];

/** Longueur d'un trajet M, L, Q. */
function longueur(p) {
  let s = 0, x = 0, y = 0;
  for (const [, c, n] of p.matchAll(/([MLQ])([^A-Z]*)/g)) {
    const v = n.match(/-?[\d.]+/g).map(Number);
    if (c === 'M') { [x, y] = v; continue; }
    const [cx, cy, fx, fy] = c === 'Q' ? v : [(x + v[0]) / 2, (y + v[1]) / 2, ...v];
    let ax = x, ay = y;
    for (let k = 1; k <= 24; k++) {
      const t = k / 24, u = 1 - t, qx = u * u * x + 2 * u * t * cx + t * t * fx, qy = u * u * y + 2 * u * t * cy + t * t * fy;
      s += Math.hypot(qx - ax, qy - ay); ax = qx; ay = qy;
    }
    [x, y] = [fx, fy];
  }
  return Math.round(s);
}
function lettre(cle) {
  const l = L[cle];
  if (!l) throw new Error(`forme absente : ${cle}`);
  if (typeof l[0] === 'number') {
    const b = boites[l[0]];
    return { f: l[0], ...b, avance: l[1], haut: l[6], bas: l[7], sur: l[8], sous: l[9] };
  }
  const { contour, boite, trajet, large } = NOUVELLES[l[0]], long = longueur(trajet);
  return { f: forme(contour), boite, trajet: forme(trajet), large, long, t: Math.round(100 + long * 0.125), avance: l[1], haut: l[6], bas: l[7], sur: l[8], sous: l[9] };
}

/** Une ligne de texte : des lettres placées de droite à gauche, et leur largeur. */
function ligne(texte) {
  const items = [];
  let x = 0, avant = null;
  for (const mot of texte.split(' ')) {
    const T = [];
    for (const c of mot) {
      if (VOYELLES.test(c)) { T.at(-1).v += c; continue; }
      const [sq, signe] = LETTRES[c] || [];
      if (!sq) throw new Error(`lettre inconnue : ${c} (${mot})`);
      const p = T.at(-1);
      if (sq === 'ا' && p?.sq === 'ل') { p.sq = 'لا'; p.signe = signe; p.va = T.length; p.alef = { v: '' }; T.push({ sq: '', v: '' }); continue; }
      T.push({ sq, signe, v: '' });
    }
    // Les voyelles posées sur l'alef d'une ligature « لا » restent à l'alef.
    const lettres = [];
    for (const u of T) { if (u.sq === '') lettres.at(-1).va = u.v; else { u.va = ''; lettres.push(u); } }
    lettres.forEach((u, k) => {
      const lie = k > 0 && !SANS_SUITE.has(lettres[k - 1].sq), suit = k < lettres.length - 1 && !SANS_SUITE.has(u.sq);
      let { sq } = u;
      if (suit && 'ںى'.includes(sq)) sq = 'ٮ';
      const g = lettre(`${sq} ${sq === 'ـ' ? 'm' : lie ? (suit ? 'm' : 'f') : suit ? 'i' : 's'}`);
      // Le corps d'un ر ou d'un و passe sous la lettre suivante, quand elle ne descend pas.
      const sousLigne = u.signe < 0 || u.signe === '-ء';
      const serre = !avant || !'رو'.includes(avant) ? 0 : sousLigne ? -30 : ['ر', 'و', 'ں', 'ى', 'م'].includes(u.sq) ? 0 : 90;
      x -= g.avance - (k === 0 && items.length ? serre * 0.6 : serre);
      if (k === 0 && items.length && u.sq === 'ع') x -= 90; // sa tête déborde à droite
      if (avant === 'ا' && u.sq === 'لا') x -= 40;
      items.push({ g, x, u, sq });
      avant = u.sq;
    });
    x -= ESPACE;
    avant = avant && 'رو'.includes(avant) ? avant : null;
  }
  return { items, large: -x - ESPACE };
}

/** Ce qu'un élément occupe sur le dessin : gauche, haut, droite, bas. */
const cadre = ([, e, , x, y, , [a, b, w, h]]) => [x + a * e, y + b * e, x + (a + w) * e, y + (b + h) * e];

/** Un verset entier : ses lignes ont la même largeur (à 20 % près), ses signes suivent leur lettre. */
function compose(lignes) {
  const R = lignes.map(ligne), large = Math.max(...R.map((r) => r.large));
  const vus = [], rangs = [];
  let at = 60;
  R.forEach((r, n) => {
    const e = Math.min(1.2, large / r.large), y = 0, x0 = (r.large * e) / 2;
    const signes = [], voyelles = [], debut = vus.length;
    for (const [rang, { g, x, u }] of r.items.entries()) {
      const apresAlef = r.items[rang - 1]?.u.sq === 'ا';
      const X = Math.round(x0 + x * e), ajoute = (k, [f, boite], cx, cy, ancre, t) => {
        // ancre : 0 au centre, -1 posé dessus (son bas en cy), 1 dessous (son haut en cy)
        const [a, b, w, h] = boite;
        const dx = cx - (a + w / 2), dy = ancre === 0 ? cy - (b + h / 2) : ancre < 0 ? cy - (b + h) : cy - b;
        const it = [k, e, e, Math.round(X + dx * e), Math.round(y + dy * e), f, boite, Math.round(t)];
        if (k === 1) voyelles.push([it, ancre]); else signes.push(it);
      };
      vus.push([0, +e.toFixed(3), +e.toFixed(3), X, y, g.f, g.boite, Math.round(at), g.t, g.trajet, g.large, g.long]);
      let haut = g.haut && [...g.haut], bas = g.bas && [...g.bas];
      const t = at + g.t * 0.68;
      const pose = (signe, hx, bx2) => {
        if (typeof signe === 'number') {
          const p = signe > 0 ? g.sur : g.sous, s = point(Math.abs(signe));
          if (!p) throw new Error(`points sans place : ${u.sq}`);
          ajoute(2, s, p[0], p[1], 0, t);
          if (signe > 0) hx[1] = Math.min(hx[1], p[1] + s[1][1] - 34); else bx2[1] = Math.max(bx2[1], p[1] + 71);
        } else if (signe === 'ء') { ajoute(2, HAMZA, ...g.sur, 0, t); hx[1] = g.sur[1] - 120; hx[0] = g.sur[0]; }
        else if (signe === '-ء') { ajoute(2, HAMZA, ...g.sous, 0, t); bx2[1] = g.sous[1] + 116; bx2[0] = g.sous[0]; }
      };
      const voyelle = (v, h, b) => {
        if (!v) return;
        const c = [...v].sort((a, z) => (z === CHADDA) - (a === CHADDA)).join('');
        const s = SIGNES[c];
        if (!s) throw new Error(`voyelle inconnue sur ${u.sq}`);
        const dessous = c === KASRA;
        const [cx, cy] = dessous ? b : g.f === 6 && apresAlef ? [h[0] - 34, h[1]] : h;
        ajoute(1, [s[0], s[1] || boites[s[0]].boite], cx, cy, dessous ? 1 : -1, t + 54);
      };
      if (u.sq === 'لا') {
        const ha = g.sur ? [g.sur[0], -620] : null, ba = [g.sous[0], 45];
        pose(u.signe, ha, ba);
        voyelle(u.v, haut, bas);
        voyelle(u.va, ha, ba);
      } else { pose(u.signe, haut, bas); voyelle(u.v, haut, bas); }
      at += g.t * 0.704;
    }
    at += 94;
    // Une voyelle qui toucherait un point ou sa voisine s'écarte : un peu de côté, sinon plus loin de la ligne.
    for (const [it, sens] of voyelles) {
      const [x, z] = [it[3], it[4]];
      const libre = () => signes.every((o) => { const P = cadre(it), Q = cadre(o); return P[0] + 8 > Q[2] || Q[0] + 8 > P[2] || P[1] > Q[3] + 10 || Q[1] > P[3] + 10; });
      essais: for (const loin of [0, 24, 48, 72, 96, 130, 170]) for (const cote of [0, -26, 26, -48]) {
        it[3] = Math.round(x + cote * e); it[4] = Math.round(z + sens * loin * e);
        if (libre()) break essais;
      }
      signes.push(it);
    }
    vus.push(...signes.map((s) => [s[0], +e.toFixed(3), +e.toFixed(3), ...s.slice(3)]));
    rangs.push(vus.slice(debut));
  });
  // Chaque ligne descend juste assez pour que son encre ne touche pas celle du dessus.
  for (let n = 1; n < rangs.length; n++) {
    const pas = Math.max(ENTRE, ...rangs[n - 1].flatMap((p) => rangs[n].map((q) => {
      const P = cadre(p), Q = cadre(q);
      return P[0] < Q[2] + 40 && Q[0] < P[2] + 40 ? P[3] - Q[1] + (p[0] && q[0] ? 2 * JEU : JEU) : 0; // deux signes l'un sur l'autre se liraient ensemble
    })));
    for (const q of rangs[n]) q[4] += Math.round(pas); // la ligne du dessus est déjà à sa place
  }
  let [x1, y1, x2, y2] = [1e9, 1e9, -1e9, -1e9];
  for (const [, e, , x, y, , [a, b, w, h]] of vus) { x1 = Math.min(x1, x + a * e); y1 = Math.min(y1, y + b * e); x2 = Math.max(x2, x + (a + w) * e); y2 = Math.max(y2, y + (b + h) * e); }
  const v = [Math.floor(x1 - MARGE), Math.floor(y1 - MARGE), Math.ceil(x2 - x1 + 2 * MARGE), Math.ceil(y2 - y1 + 2 * MARGE)];
  return { v, i: vus };
}

for (const t of textes) {
  if (!FOURNIS.has(t.nom)) {
    versets[t.nom] = compose(t.ar);
    if (t.tel) versets[`${t.nom}-tel`] = compose(t.tel);
  }
}
fs.writeFileSync(TRACES, JSON.stringify(d));
for (const t of textes) {
  t.boite = versets[t.nom].v.slice(2);
  if (versets[`${t.nom}-tel`]) t.boiteTel = versets[`${t.nom}-tel`].v.slice(2);
}
const enLigne = (t) => `  { ${Object.entries(t).map(([c, v]) => `${JSON.stringify(c)}: ${Array.isArray(v) ? `[${v.map((x) => JSON.stringify(x)).join(', ')}]` : JSON.stringify(v)}`).join(', ')} }`;
fs.writeFileSync(TEXTES, `[\n${textes.map(enLigne).join(',\n')}\n]\n`);
console.log(`${Object.keys(versets).length} dessins, ${formes.length} formes, ${Math.round(fs.statSync(TRACES).size / 1024)} Ko`);

const p = process.argv.indexOf('--planche');
if (p > 0) {
  const vue = ([nom, { v, i }]) => `<figure><svg viewBox="${v.join(' ')}">${i.map(([k, ex, ey, x, y, f]) => `<path transform="translate(${x} ${y}) scale(${ex} ${ey})" d="${formes[f]}" fill="${k === 1 ? '#bd5228' : k === 2 ? '#13818a' : '#132f66'}"/>`).join('')}</svg><figcaption>${nom} · ${(v[2] / v[3]).toFixed(2)}</figcaption></figure>`;
  fs.writeFileSync(process.argv[p + 1], `<!doctype html><meta charset="utf-8"><style>body{margin:0;display:grid;grid-template-columns:repeat(3,1fr);gap:14px;padding:14px;font:14px sans-serif}figure{margin:0;border:1px solid #ddd;padding:12px;text-align:center}svg{width:100%;height:340px}</style>${Object.entries(versets).map(vue).join('')}`);
}
