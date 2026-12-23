/* Couleurs xcolor (blue!30!black) adaptées au thème : le noir devient l'encre,
   le blanc devient le papier. Un mélange « !20 » reste donc lisible en thème sombre. */

const CLAIR = {
  black: '#16161a', white: '#ffffff', red: '#c4261c', green: '#1b7a3d', blue: '#14308f', cyan: '#0086a8',
  magenta: '#b0207c', yellow: '#e0b400', orange: '#c25f00', violet: '#6b2aa8', purple: '#8f2360', brown: '#7d4b1c',
  teal: '#00756b', gray: '#80828c', darkgray: '#464852', lightgray: '#cdcfd6', lime: '#7ea800', olive: '#74740f', pink: '#e0809c',
};
const SOMBRE = {
  black: '#eceef4', white: '#15171d', red: '#ff8a80', green: '#6fd08c', blue: '#8fb0ff', cyan: '#5fd0ea',
  magenta: '#f08cc8', yellow: '#f0d060', orange: '#ffb066', violet: '#c6a0f5', purple: '#e39ac0', brown: '#d8a878',
  teal: '#5fcfc2', gray: '#9a9eab', darkgray: '#bcc0cc', lightgray: '#4a4e5a', lime: '#bfe060', olive: '#c8c860', pink: '#ffb0c4',
};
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
    const p = s.split('!'), nom = p[0].trim();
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
      const v = valeur.split(',').map(Number);
      noms[nom] = modele === 'HTML' ? enRVB('#' + valeur.trim()) : modele === 'RGB' ? v : modele === 'rgb' ? v.map(x => x * 255) : modele === 'gray' ? [v[0] * 255, v[0] * 255, v[0] * 255] : noms[nom];
      memo.clear();
    },
    signature: JSON.stringify(noms),
  };
}
