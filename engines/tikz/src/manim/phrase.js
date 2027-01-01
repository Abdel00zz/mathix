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
/** Une phrase entière peut être une définition, une propriété, une application ou une mise en garde : `\definition{…}`. */
export const GENRES = { definition: 'Définition', propriete: 'Propriété', application: 'Application', attention: 'Attention' };
const ENTIERE = new RegExp(`^\\s*\\\\(${Object.keys(GENRES).join('|')})\\s*\\{([\\s\\S]*)\\}\\s*$`);
/** Rend [genre, phrase] ; le genre est vide pour une phrase ordinaire. */
export const genre = (s) => { const m = ENTIERE.exec(s); return m ? [m[1], m[2]] : ['', s]; };
/** Une accolade ouverte en `i` se ferme là où cette fonction le dit ; -1 si elle ne se ferme pas. */
const ferme = (s, i) => { for (let k = i, d = 0; k < s.length; k++) { if (s[k] === '\\') k++; else if (s[k] === '{') d++; else if (s[k] === '}' && !--d) return k; } return -1; };
const LIEN = /^\s*(\\(?:iff|implies|Leftrightarrow|Rightarrow|Longleftrightarrow|Longrightarrow)(?![a-zA-Z]))\s*/, MOT = /^\s*\\text\s*\{\s*(donc|soit|d[’']où)\s*\}\s*/, SIGNE = /^(?:=|<|>|\\(?:approx|simeq|equiv|leqslant|geqslant|leq|geq|le|ge|neq|ne|in|subset|to)(?![a-zA-Z]))/;
/** Une ligne de calcul : `\ligne{A=4\pi r^2}{ce que dit la voix}`, ou `\resultat{…}{…}` pour la dernière. Rend `null` pour toute autre phrase.
    `\ligne[Or]{…}{…}` : le mot qui relie la ligne à la précédente. Un raisonnement peut être une phrase : `\ligne[Or]{les arguments s’ajoutent}{}`, avec ses formules entre dollars.
    Le signe qui s'aligne est le premier qui n'est pas dans une accolade ou une parenthèse ; `&` en désigne un autre, comme en LaTeX. */
export function ligne(s) {
  const m = /^\s*\\(ligne|resultat)\s*(?:\[([^\]]*)\]\s*)?\{/.exec(s); if (!m) return null;
  const a = m[0].length - 1, z = ferme(s, a); if (z < 0) return null;
  let tex = s.slice(a + 1, z).trim(); const reste = s.slice(z + 1).trim(), voix = reste[0] === '{' && ferme(reste, 0) > 0 ? reste.slice(1, ferme(reste, 0)).trim() : '';
  const resultat = m[1] === 'resultat', dit = MOT.exec(tex), mot = m[2]?.trim() || (dit ? dit[1][0].toUpperCase() + dit[1].slice(1) : ''); if (dit) tex = tex.slice(dit[0].length);
  if (/(?<!\\)\$|^(?:\p{L}{2,} |\p{L}+[’'])\p{L}/u.test(tex)) return { lien: '', gauche: '', signe: '', droite: tex, tex, voix, resultat, mot, phrase: tex };
  const l = LIEN.exec(tex), lien = l?.[1] ?? ''; if (l) tex = tex.slice(l[0].length);
  let k = tex.search(/(?<!\\)&/), signe = '', n = 0;
  if (k >= 0) { signe = SIGNE.exec(tex.slice(k + 1).trimStart())?.[0] ?? ''; n = tex.length - tex.slice(k + 1).trimStart().length + signe.length; }
  else for (let i = 0, d = 0; i < tex.length; i++) {
    if (/[{([]/.test(tex[i])) d++; else if (/[})\]]/.test(tex[i])) d--;
    const f = d ? null : SIGNE.exec(tex.slice(i)); if (f) { k = i; signe = f[0]; n = i + signe.length; break; }
    if (tex[i] === '\\') i += /^\\(?:[a-zA-Z]+|.)/.exec(tex.slice(i))[0].length - 1;
  }
  const entier = tex.replace(/(?<!\\)&/g, '');
  return { lien, gauche: k >= 0 ? tex.slice(0, k).trim() : '', signe, droite: (k >= 0 ? tex.slice(n) : tex).trim(), tex: `${lien} ${entier}`.trim(), voix, resultat, ...(mot && { mot }) };
}
/** Hors d'une vidéo, une ligne de calcul se lit comme une phrase : son mot de liaison, puis sa formule. */
export const simple = (s) => { const l = ligne(s); return l ? `${l.mot ? `${l.mot} ` : ''}${l.phrase ?? `$${l.tex}$`}` : s; };
/** La même phrase, sans mise en forme : pour une voix, un titre ou une mesure. */
export const nue = (s) => decoupe(genre(simple(s))[1]).map((p) => p.t).join('');
/** Écrit la phrase dans `hote` ; `formule(el, tex)` compose une formule. */
export function ecrisPhrase(hote, s, formule = (e, tex) => { e.textContent = tex; }) {
  const L = [], [g, dite] = genre(simple(s));
  if (g) { const e = document.createElement('b'); e.className = `dit-genre ${g}`; e.textContent = `${GENRES[g]}. `; L.push(e); }
  let avant = null; // la formule qui vient d'être écrite
  for (const p of decoupe(dite)) {
    const cree = () => { const e = document.createElement(p.gras ? 'b' : 'span'); if (p.ton) e.className = `dit-${p.ton}`; return e; };
    if (p.tex) {
      avant = cree(); formule(avant, p.t);
      // Un nombre ou une lettre ne passe pas seul à la ligne : il reste avec le mot qu'il précise.
      const e = p.t.length < 5 ? L.at(-1) : null, mot = e && e.nodeName === 'SPAN' && !e.firstElementChild ? /\S+ $/.exec(e.textContent)?.[0] : null;
      if (mot && mot.length < 14) { const lie = document.createElement('span'), m = e.cloneNode(); lie.style.whiteSpace = 'nowrap'; m.textContent = mot; e.textContent = e.textContent.slice(0, -mot.length); lie.append(m, avant); L.push(lie); } else L.push(avant);
      continue;
    }
    // « qu'est-ce » ne se coupe pas au trait d'union.
    let t = p.t.replace(/ (?=[:;?!»])/g, '\u202f').replace(/(?<=\p{L})-(?=(?:ce|ils?|elles?|on|t)(?!\p{L}))/gu, '\u2060-\u2060');
    // Une unité, un point ou une virgule ne passe jamais seul à la ligne après une formule.
    const signe = avant && /^(?: (?:[mcdk]?m|km|k?g|c?[lL]|min|°C|%)(?![\p{L}\d]))?[\u202f)]*[.,:;?!»…)]*/u.exec(t)?.[0];
    if (signe) {
      const fin = cree(); fin.textContent = signe; t = t.slice(signe.length);
      if (avant.parentNode) avant.parentNode.append(fin);
      else { const lie = document.createElement('span'); lie.style.whiteSpace = 'nowrap'; L[L.length - 1] = lie; lie.append(avant, fin); }
    }
    avant = null;
    if (t) { const e = cree(); e.textContent = t; L.push(e); }
  }
  hote.replaceChildren(...L);
}
