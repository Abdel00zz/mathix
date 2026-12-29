/* Couleurs xcolor (blue!30!black) adaptées au thème : le noir devient l'encre,
   le blanc devient le papier. Un mélange « !20 » reste donc lisible en thème sombre. */

export const CLAIR = Object.freeze({
  black: '#19243a', white: '#ffffff', red: '#b53230', green: '#1f7551', blue: '#294ec1', cyan: '#007792',
  magenta: '#ac2769', yellow: '#e0b400', orange: '#ad4b04', violet: '#6a3d9a', purple: '#8f2360', brown: '#7d4b1c',
  teal: '#00756b', gray: '#5b657a', darkgray: '#35445a', lightgray: '#e1e6ef', lime: '#7ea800', olive: '#74740f', pink: '#e0809c',
});
const SOMBRE = {
  black: '#eceef4', white: '#15171d', red: '#ff8a80', green: '#6fd08c', blue: '#8fb0ff', cyan: '#5fd0ea',
  magenta: '#f08cc8', yellow: '#f0d060', orange: '#ffb066', violet: '#c6a0f5', purple: '#e39ac0', brown: '#d8a878',
  teal: '#5fcfc2', gray: '#9a9eab', darkgray: '#bcc0cc', lightgray: '#4a4e5a', lime: '#bfe060', olive: '#c8c860', pink: '#ffb0c4',
};
/** Les couleurs d'origine de xcolor, pour un code LaTeX repris tel quel. Sur fond sombre, celles du thème restent plus lisibles. */
export const NATIVES = Object.freeze({
  black: '#000000', white: '#ffffff', red: '#ff0000', green: '#00ff00', blue: '#0000ff', cyan: '#00ffff',
  magenta: '#ff00ff', yellow: '#ffff00', orange: '#ff8000', violet: '#800080', purple: '#bf0040', brown: '#bf8040',
  teal: '#008080', gray: '#808080', darkgray: '#404040', lightgray: '#bfbfbf', lime: '#bfff00', olive: '#808000', pink: '#ffbfbf',
});
export const NOMS_COULEURS = Object.keys(CLAIR);

const enRVB = s => {
  s = s.trim();
  let m = /^#([0-9a-f]{3})$/i.exec(s);
  if (m) return [...m[1]].map(c => parseInt(c + c, 16));
  m = /^#([0-9a-f]{6})/i.exec(s);
  if (m) return [0, 2, 4].map(i => parseInt(m[1].slice(i, i + 2), 16));
  m = /^rgba?\(\s*([\d.]+)[\s,]+([\d.]+)[\s,]+([\d.]+)/i.exec(s);
  return m ? [+m[1], +m[2], +m[3]] : null;
};

/** La couleur d'une lumière de longueur d'onde l, en nanomètres (modèle « wave » de xcolor). */
function onde(l) {
  const [r, g, b] = l < 440 ? [(440 - l) / 60, 0, 1] : l < 490 ? [0, (l - 440) / 50, 1] : l < 510 ? [0, 1, (510 - l) / 20] : l < 580 ? [(l - 510) / 70, 1, 0] : l < 645 ? [1, (645 - l) / 65, 0] : [1, 0, 0];
  const f = l < 380 || l > 780 ? 0 : l < 420 ? 0.3 + 0.7 * (l - 380) / 40 : l > 700 ? 0.3 + 0.7 * (780 - l) / 80 : 1;
  return [r, g, b].map(x => 255 * (Math.min(1, Math.max(0, x)) * f) ** 0.8);
}

/** Construit une palette : theme 'clair' ou 'sombre', puis remplacements éventuels. */
export function palette(theme = 'clair', remplace = {}) {
  const noms = {}, base = theme === 'sombre' ? SOMBRE : CLAIR;
  for (const n in base) noms[n] = enRVB(base[n]);
  for (const n in remplace) { const c = remplace[n] && enRVB(remplace[n]); if (c) noms[n] = c; }
  const memo = new Map();
  const lis = brut => {
    const s = brut.trim();
    if (s === 'none') return 'none';
    const xc = /^\{?rgb\s*,\s*([\d.]+)\s*:\s*red\s*,\s*([\d.]+)\s*;\s*green\s*,\s*([\d.]+)\s*;\s*blue\s*,\s*([\d.]+)\}?$/.exec(s); if (xc) return `rgb(${[2, 3, 4].map(i => Math.round((255 * xc[i]) / xc[1])).join()})`; /* xcolor : rgb,255:red,92;green,92;blue,214 */
    if (s[0] === '#') { const c = enRVB(s); return c && `rgb(${c.join()})`; }
    if (s === '.') return undefined;
    const p = s.replace(/!+$/, '').split('!'), nom = p[0].trim();
    let c = Object.prototype.hasOwnProperty.call(noms, nom) ? noms[nom] : null;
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
    definis(nom, modele, valeur) {
      if (modele === 'wave') { noms[nom] = onde(parseFloat(valeur)); memo.clear(); return; }
      if (modele === 'cmyk') { const [c, m, y, k] = valeur.split(',').map(Number); noms[nom] = [c, m, y].map(x => 255 * (1 - x) * (1 - k)); memo.clear(); return; }
      if (modele === 'hsb' || modele === 'Hsb') { const [h, s, b] = valeur.split(',').map(Number), H = (modele === 'Hsb' ? h / 60 : h * 6); noms[nom] = [5, 3, 1].map(n => { const k = (n + H) % 6; return 255 * (b - b * s * Math.max(0, Math.min(k, 4 - k, 1))); }); memo.clear(); return; }
      const v = valeur.split(',').map(Number);
      noms[nom] = modele === 'HTML' ? enRVB('#' + valeur.trim()) : modele === 'RGB' ? v : modele === 'rgb' ? v.map(x => x * 255) : modele === 'gray' ? [v[0] * 255, v[0] * 255, v[0] * 255] : noms[nom];
      memo.clear();
    },
    signature: JSON.stringify(noms),
  };
}
