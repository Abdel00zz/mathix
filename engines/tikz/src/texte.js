/* Étiquettes : texte TeX → HTML sûr. Tout texte est échappé ; les formules passent par KaTeX. */
const echappe = s => s.replace(/[&<>"]/g, c => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const memo = new Map();
let katexGlobal = null;
export const choisisKatex = k => { katexGlobal = k; memo.clear(); };
const leKatex = () => katexGlobal || (typeof globalThis !== 'undefined' && globalThis.katex) || null;

function formule(s, bloc) {
  const K = leKatex();
  if (!K) return `<i>${echappe(s)}</i>`;
  try { return K.renderToString((bloc ? '\\displaystyle ' : '') + s, { throwOnError: false, strict: 'ignore', trust: false, output: 'html' }); } catch (_) { return `<i>${echappe(s)}</i>`; }
}
function brut(s) {
  let t = echappe(s);
  t = t.replace(/\{,\}/g, ',').replace(/\\\\(?:\[[^\]]*\])?/g, '<br>').replace(/~/g, '\u00a0').replace(/\\([%&#_{}])/g, '$1').replace(/\\(?:,|;|:| )/g, '\u2009').replace(/\\q?quad\b\s*/g, '\u2003').replace(/\\(?:og|fg)\b\s*(?:\{\})?/g, m => (m.includes('og') ? '«\u00a0' : '\u00a0»')).replace(/---/g, '—').replace(/--/g, '–').replace(/\\(?:l?dots)\b/g, '…');
  for (let i = 0; i < 5; i++) t = t.replace(/\\text(bf|it|rm|sf|tt|sc|up)?\s*\{([^{}]*)\}|\\(emph|underline|mbox)\s*\{([^{}]*)\}/g, (_, a, b, c, d) => (a === 'bf' ? `<b>${b}</b>` : a === 'it' ? `<em>${b}</em>` : c === 'emph' ? `<em>${d}</em>` : c === 'underline' ? `<u>${d}</u>` : b ?? d));
  return t.replace(/\\(?:tiny|scriptsize|footnotesize|small|normalsize|large|Large|LARGE|huge|Huge|bfseries|itshape|centering|strut)\b\s*/g, '').replace(/[{}]/g, '');
}
/** Formule dont chaque terme se retrouve par son rang (`data-p`) ; l'espacement de TeX ne change pas. */
export function htmlTermes(T) {
  const K = leKatex(), s = T.map((x, i) => x.muet ?? `\\htmlData{p=${i}}{${x.t}}`).join(' ');
  return K ? K.renderToString(s, { throwOnError: false, strict: 'ignore', trust: c => c.command === '\\htmlData', output: 'html' }) : `<i>${echappe(T.map(x => x.t ?? '').join(''))}</i>`;
}
export function html(tx) {
  let h = memo.get(tx);
  if (h !== undefined) return h;
  h = '';
  let i = 0;
  const re = /\$\$([\s\S]+?)\$\$|\$((?:\\.|[^$\\])+)\$|\\\(([\s\S]+?)\\\)/g;
  let m;
  while ((m = re.exec(tx))) { h += brut(tx.slice(i, m.index)) + formule(m[1] ?? m[2] ?? m[3], m[1] !== undefined); i = m.index + m[0].length; }
  h += brut(tx.slice(i));
  if (memo.size > 3000) memo.clear();
  memo.set(tx, h);
  return h;
}
