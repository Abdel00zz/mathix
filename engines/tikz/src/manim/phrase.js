// Une phrase dite sous la scène : du texte, des formules `$…$`, des mots clés `\textbf{…}`, une mise en garde
// `\rouge{…}` et une réflexion `\bleu{…}`. Les commandes s'emboîtent ; une accolade oubliée laisse le texte tel quel.
const COMMANDE = /\\(textbf|rouge|bleu)\s*\{/g;
/** Découpe `s` en morceaux { t, tex, gras, ton } ; `tex` : le morceau est une formule, sans ses dollars. */
export function decoupe(s, gras = false, ton = '') {
  const out = [], ecrit = (x) => { for (const p of x.split(/(\$[^$]+\$)/)) if (p) out.push(p.length > 2 && p[0] === '$' ? { t: p.slice(1, -1), tex: true, gras, ton } : { t: p, tex: false, gras, ton }); };
  let ici = 0;
  COMMANDE.lastIndex = 0;
  for (let m; (m = COMMANDE.exec(s));) {
    const dans = m.index + m[0].length;
    let k = dans, d = 1;
    for (; k < s.length && d; k++) if (s[k] === '{') d++; else if (s[k] === '}') d--;
    if (d) break;
    ecrit(s.slice(ici, m.index));
    out.push(...decoupe(s.slice(dans, k - 1), gras || m[1] === 'textbf', m[1] === 'textbf' ? ton : m[1]));
    COMMANDE.lastIndex = ici = k;
  }
  ecrit(s.slice(ici));
  return out;
}
/** La même phrase, sans mise en forme : pour une voix, un titre ou une mesure. */
export const nue = (s) => decoupe(s).map((p) => p.t).join('');
/** Écrit la phrase dans `hote` ; `formule(el, tex)` compose une formule. */
export function ecrisPhrase(hote, s, formule = (e, tex) => { e.textContent = tex; }) {
  hote.replaceChildren(...decoupe(s).map((p) => {
    const e = document.createElement(p.gras ? 'b' : 'span');
    if (p.ton) e.className = `dit-${p.ton}`;
    if (p.tex) formule(e, p.t); else e.textContent = p.t.replace(/ (?=[:;?!»])/g, '\u202f');
    return e;
  }));
}
