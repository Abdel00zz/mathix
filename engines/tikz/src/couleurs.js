/* Couleurs xcolor (blue!30!black) adaptées au thème : le noir devient l'encre,
   le blanc devient le papier. Un mélange « !20 » reste donc lisible en thème sombre. */

export const CLAIR = Object.freeze({
  black: '#19243a', white: '#ffffff', red: '#b53230', green: '#1f7551', blue: '#294ec1', cyan: '#007792',
  magenta: '#ac2769', yellow: '#e0b400', orange: '#ad4b04', violet: '#6a3d9a', purple: '#8f2360', brown: '#7d4b1c',
  teal: '#00756b', gray: '#5b657a', darkgray: '#35445a', lightgray: '#d3d9e5', lime: '#78a000', olive: '#74740f', pink: '#da7592',
});
const SOMBRE = {
  black: '#eceef4', white: '#15171d', red: '#ff8a80', green: '#6fd08c', blue: '#8fb0ff', cyan: '#5fd0ea',
  magenta: '#f08cc8', yellow: '#f0d060', orange: '#ffb066', violet: '#c6a0f5', purple: '#e39ac0', brown: '#d8a878',
  teal: '#5fcfc2', gray: '#9a9eab', darkgray: '#bcc0cc', lightgray: '#363a44', lime: '#bfe060', olive: '#c8c860', pink: '#ffb0c4',
};
/** Les couleurs d'origine de xcolor, pour un code LaTeX repris tel quel. Sur fond sombre, celles du thème restent plus lisibles. */
export const NATIVES = Object.freeze({
  black: '#000000', white: '#ffffff', red: '#ff0000', green: '#00ff00', blue: '#0000ff', cyan: '#00ffff',
  magenta: '#ff00ff', yellow: '#ffff00', orange: '#ff8000', violet: '#800080', purple: '#bf0040', brown: '#bf8040',
  teal: '#008080', gray: '#808080', darkgray: '#404040', lightgray: '#bfbfbf', lime: '#bfff00', olive: '#808000', pink: '#ffbfbf',
});
export const NOMS_COULEURS = Object.keys(CLAIR);

// Même approximation sans profil ICC pour les encres nommées et \definecolor.
// Garder les fractions jusqu'au dernier mélange évite les arrondis successifs.
function cmjn(c, m, j, n) {
  return [c, m, j].map(x => (255 - 255 * x) * (1 - n));
}

// Les noms dvips sont sensibles à la casse. Cette table commune ne fait pas
// partie des variables CSS du thème, ni de la signature de chaque figure.
// Valeurs CMJN de https://github.com/latex3/latex2e/blob/main/required/graphics/drivers.dtx
const DVIPS = Object.assign(Object.create(null), {
  Apricot: cmjn(0, .32, .52, 0), Aquamarine: cmjn(.82, 0, .3, 0), Bittersweet: cmjn(0, .75, 1, .24),
  Black: cmjn(0, 0, 0, 1), Blue: cmjn(1, 1, 0, 0), BlueGreen: cmjn(.85, 0, .33, 0),
  BlueViolet: cmjn(.86, .91, 0, .04), BrickRed: cmjn(0, .89, .94, .28), Brown: cmjn(0, .81, 1, .6),
  BurntOrange: cmjn(0, .51, 1, 0), CadetBlue: cmjn(.62, .57, .23, 0), CarnationPink: cmjn(0, .63, 0, 0),
  Cerulean: cmjn(.94, .11, 0, 0), CornflowerBlue: cmjn(.65, .13, 0, 0), Cyan: cmjn(1, 0, 0, 0),
  Dandelion: cmjn(0, .29, .84, 0), DarkOrchid: cmjn(.4, .8, .2, 0), Emerald: cmjn(1, 0, .5, 0),
  ForestGreen: cmjn(.91, 0, .88, .12), Fuchsia: cmjn(.47, .91, 0, .08), Goldenrod: cmjn(0, .1, .84, 0),
  Gray: cmjn(0, 0, 0, .5), Green: cmjn(1, 0, 1, 0), GreenYellow: cmjn(.15, 0, .69, 0),
  JungleGreen: cmjn(.99, 0, .52, 0), Lavender: cmjn(0, .48, 0, 0), LimeGreen: cmjn(.5, 0, 1, 0),
  Magenta: cmjn(0, 1, 0, 0), Mahogany: cmjn(0, .85, .87, .35), Maroon: cmjn(0, .87, .68, .32),
  Melon: cmjn(0, .46, .5, 0), MidnightBlue: cmjn(.98, .13, 0, .43), Mulberry: cmjn(.34, .9, 0, .02),
  NavyBlue: cmjn(.94, .54, 0, 0), OliveGreen: cmjn(.64, 0, .95, .4), Orange: cmjn(0, .61, .87, 0),
  OrangeRed: cmjn(0, 1, .5, 0), Orchid: cmjn(.32, .64, 0, 0), Peach: cmjn(0, .5, .7, 0),
  Periwinkle: cmjn(.57, .55, 0, 0), PineGreen: cmjn(.92, 0, .59, .25), Plum: cmjn(.5, 1, 0, 0),
  ProcessBlue: cmjn(.96, 0, 0, 0), Purple: cmjn(.45, .86, 0, 0), RawSienna: cmjn(0, .72, 1, .45),
  Red: cmjn(0, 1, 1, 0), RedOrange: cmjn(0, .77, .87, 0), RedViolet: cmjn(.07, .9, 0, .34),
  Rhodamine: cmjn(0, .82, 0, 0), RoyalBlue: cmjn(1, .5, 0, 0), RoyalPurple: cmjn(.75, .9, 0, 0),
  RubineRed: cmjn(0, 1, .13, 0), Salmon: cmjn(0, .53, .38, 0), SeaGreen: cmjn(.69, 0, .5, 0),
  Sepia: cmjn(0, .83, 1, .7), SkyBlue: cmjn(.62, 0, .12, 0), SpringGreen: cmjn(.26, 0, .76, 0),
  Tan: cmjn(.14, .42, .56, 0), TealBlue: cmjn(.86, 0, .34, .02), Thistle: cmjn(.12, .59, 0, 0),
  Turquoise: cmjn(.85, 0, .2, 0), Violet: cmjn(.79, .88, 0, 0), VioletRed: cmjn(0, .81, 0, 0),
  White: cmjn(0, 0, 0, 0), WildStrawberry: cmjn(0, .96, .39, 0), Yellow: cmjn(0, 0, 1, 0),
  YellowGreen: cmjn(.44, 0, .74, 0), YellowOrange: cmjn(0, .42, 1, 0),
});
export const NOMS_DVIPS = Object.keys(DVIPS);

const enRVB = s => {
  s = s.trim();
  let m = /^#([0-9a-f]{3})$/i.exec(s);
  if (m) return [...m[1]].map(c => parseInt(c + c, 16));
  m = /^#([0-9a-f]{6})/i.exec(s);
  if (m) return [0, 2, 4].map(i => parseInt(m[1].slice(i, i + 2), 16));
  m = /^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)/i.exec(s);
  return m ? [+m[1], +m[2], +m[3]] : null;
};

/** De a vers b : 0 donne a, 1 donne b. */
export const melange = (a, b, t) => { const [p, q] = [a, b].map(enRVB); return p && q ? `rgb(${p.map((x, i) => Math.round(x + (q[i] - x) * t)).join()})` : a; };

/** La couleur d'une lumière de longueur d'onde l, en nanomètres (modèle « wave » de xcolor). */
function onde(l) {
  const [r, g, b] = l < 440 ? [(440 - l) / 60, 0, 1] : l < 490 ? [0, (l - 440) / 50, 1] : l < 510 ? [0, 1, (510 - l) / 20] : l < 580 ? [(l - 510) / 70, 1, 0] : l < 645 ? [1, (645 - l) / 65, 0] : [1, 0, 0];
  const f = l < 380 || l > 780 ? 0 : l < 420 ? 0.3 + 0.7 * (l - 380) / 40 : l > 700 ? 0.3 + 0.7 * (780 - l) / 80 : 1;
  return [r, g, b].map(x => 255 * (Math.min(1, Math.max(0, x)) * f) ** 0.8);
}

/** Construit une palette : theme 'clair' ou 'sombre', puis remplacements éventuels. */
export function palette(theme = 'clair', remplace = {}) {
  const noms = Object.create(DVIPS), base = theme === 'sombre' ? SOMBRE : CLAIR;
  for (const n in base) noms[n] = enRVB(base[n]);
  for (const n in remplace) { const c = remplace[n] && enRVB(remplace[n]); if (c) noms[n] = c; }
  if (theme === 'sombre') {
    if (!Object.hasOwn(noms, 'Black')) noms.Black = noms.black;
    if (!Object.hasOwn(noms, 'White')) noms.White = noms.white;
  }
  const memo = new Map();
  const lis = brut => {
    const s = brut.trim();
    if (s === 'none' || /^rgb\(/.test(s)) return s;
    const xc = /^\{?rgb\s*,\s*([\d.]+)\s*:\s*red\s*,\s*([\d.]+)\s*;\s*green\s*,\s*([\d.]+)\s*;\s*blue\s*,\s*([\d.]+)\}?$/.exec(s); if (xc) return `rgb(${[2, 3, 4].map(i => Math.round((255 * xc[i]) / xc[1])).join()})`; /* xcolor : rgb,255:red,92;green,92;blue,214 */
    if (s[0] === '#') { const c = enRVB(s); return c && `rgb(${c.join()})`; }
    if (s === '.') return undefined;
    const p = s.replace(/!+$/, '').split('!'), nom = p[0].trim();
    let c = noms[nom];
    if (!c) return null;
    for (let i = 1; i < p.length; i += 2) {
      const t = parseFloat(p[i]) / 100, d = noms[(p[i + 1] || 'white').trim()];
      if (isNaN(t) || !d) return null;
      c = c.map((v, k) => v * t + d[k] * (1 - t));
    }
    return `rgb(${c.map(Math.round).join()})`;
  };
  return {
    theme,
    /** Couleur CSS, ou null si le nom est inconnu. */
    couleur(s) { let c = memo.get(s); if (c === undefined) { c = lis(s); memo.set(s, c ?? null); } return c ?? null; },
    /** Une boule : sa lumière, sa couleur, son ombre. L'ombre garde la teinte, sans le bleu de l'encre ni le gris du papier sombre. */
    boule(s) {
      const c = this.couleur(s), v = c && enRVB(c); if (!v) return null;
      const jour = theme === 'sombre' ? 0.12 + 0.3 * (v[0] + v[1] + v[2]) / 765 : 0.66, nuit = theme === 'sombre' ? [0.54, 1.45] : [0.56, 1.15];
      return [v.map(x => x + (255 - x) * jour), v, v.map(x => 255 * nuit[0] * (x / 255) ** nuit[1])].map(z => `rgb(${z.map(Math.round).join()})`);
    },
    definis(nom, modele, valeur) {
      if (modele === 'wave') { noms[nom] = onde(parseFloat(valeur)); memo.clear(); return; }
      if (modele === 'cmyk') { noms[nom] = cmjn(...valeur.split(',', 4).map(Number)); memo.clear(); return; }
      if (modele === 'hsb' || modele === 'Hsb') { const [h, s, b] = valeur.split(',').map(Number), H = (modele === 'Hsb' ? h / 60 : h * 6); noms[nom] = [5, 3, 1].map(n => { const k = (n + H) % 6; return 255 * (b - b * s * Math.max(0, Math.min(k, 4 - k, 1))); }); memo.clear(); return; }
      const v = valeur.split(',').map(Number);
      noms[nom] = modele === 'HTML' ? enRVB('#' + valeur.trim()) : modele === 'RGB' ? v : modele === 'rgb' ? v.map(x => x * 255) : modele === 'gray' ? [v[0] * 255, v[0] * 255, v[0] * 255] : noms[nom];
      memo.clear();
    },
    signature: JSON.stringify(noms),
  };
}
