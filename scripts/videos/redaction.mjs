/* La mise en lignes d'une phrase. Le navigateur coupe où la place manque ; ici on coupe entre deux idées : à la fin d'une phrase, après une
   virgule, devant « qui », « donc » ou « pour ». Une formule reste avec le mot qui l'amène, un petit mot avec le suivant. */
import { cree } from './outils.mjs';

const PETIT = /^(?:à|au|aux|avec|ce|ces|cet|cette|chaque|dans|de|des|du|en|entre|et|la|le|les|leur|leurs|mais|ne|on|ou|où|par|pas|plus|moins|aussi|tout|toute|pour|puis|quand|que|quel|quelle|qui|sa|sans|se|ses|si|son|sous|sur|très|un|une|vers|y|[a-z]’(?:un|une)|[a-zà])$/iu;
const COMPLEMENT = /^(?:de|du|des|d’|à|au|aux|en|chez|vers|entre)/iu;
const PROPOSITION = /^(?:car|comme|donc|dont|et|mais|ou|où|par|pour|puis|quand|qu[’e]|qui|sans|si|lorsqu|avec|dans|sur)/iu;
const VERBE = /^(?:a|donne|est|et|fait|font|ou|sont|vaut)$/iu, GRANDE = /\\(?:d?frac|int|sum|sqrt|cdots)|=|\\equiv/;
const taille = tex => tex.replace(/\\[a-zA-Z]+|[{}\\,;:! ^_]/g, '').length + 2 * (tex.match(/\\[a-zA-Z]+/g)?.length ?? 0) / 3;
/** Deux formules reliées par « et » ou « ou », l'une sous l'autre, signes alignés. Rend null si `tex` n'en porte pas deux. */
export function empile(tex) {
  const R = [], egal = s => { let n = 0; for (let i = 0; i < s.length; i++) { if (s[i] === '{') n++; else if (s[i] === '}') n--; else if (!n) { const m = s.slice(i).match(/^(?:=|\\(?:equiv|leqslant|geqslant|leq|geq|approx|Leftrightarrow|iff)(?![a-zA-Z]))/); if (m) return `${s.slice(0, i)}&${s.slice(i)}`; } } return null; };
  let n = 0, d = 0, mot = ''; const pousse = z => { const l = egal(tex.slice(d, z).replace(/^(?:\\q?quad|\\[ ,;:]|\s|~)+|(?:\\q?quad|\\[ ,;:]|\s|~)+$/g, '')); R.push(l && `${mot && `\\text{${mot}}\\quad `}${l}`); };
  for (let i = 0; i < tex.length; i++) {
    const m = !n && tex.slice(i).match(/^\\text\{\s*(et|ou)\s*\}/); if (m) { pousse(i); mot = m[1]; i += m[0].length - 1; d = i + 1; continue; }
    if (tex[i] === '{') n++; else if (tex[i] === '}') n--;
  }
  pousse(tex.length);
  return R.length > 1 && R.every(Boolean) ? `\\begin{aligned}${R.join('\\\\[.35em]')}\\end{aligned}` : null;
}

/** Où une formule trop longue passe à la ligne, comme au tableau : devant un signe `=` ou `≤`, et devant le `+` ou le `−` qui relie deux
    intégrales ou deux crochets. Chaque terme garde son signe en tête ; jamais de coupure dans une parenthèse. */
export function termes(tex) {
  const L = [], grand = /\\(?:int|sum|[Bb]ig|left)(?![a-z])/; let n = 0, d = 0;
  const coupes = []; // [place, relation ?]
  for (let i = 0; i < tex.length; i++) {
    const m = tex.slice(i).match(/^\\(?:[Bb]igg?[lr]?|left|right)\s*([([{|.\])}])|^\\[a-zA-Z]+|^\\./);
    if (m) {
      if (m[1]) n += /[([{]/.test(m[1]) ? 1 : /[\])}]/.test(m[1]) ? -1 : 0;
      else if (!n && i && /^\\(?:equiv|leqslant|geqslant|leq?|geq?|approx)$/.test(m[0])) coupes.push([i, true]);
      i += m[0].length - 1; continue;
    }
    if (/[({]/.test(tex[i])) n++; else if (/[)}]/.test(tex[i])) n--;
    else if (!n && i && tex[i] === '=') coupes.push([i, true]);
    else if (!n && i && /[+-]/.test(tex[i]) && !/[=(,&^_]\s*$/.test(tex.slice(0, i))) coupes.push([i, false]);
  }
  coupes.forEach(([i, relation], k) => { const fin = coupes.slice(k + 1).find(c => c[1])?.[0] ?? tex.length; if (relation || (grand.test(tex.slice(d, i)) && grand.test(tex.slice(i, fin)))) { L.push(tex.slice(d, i)); d = i; } });
  return [...L, tex.slice(d)];
}
/** Une égalité coupée en deux rangs, à l'endroit qui les rend les plus égaux, et devant une relation plutôt que devant un `+`. */
const plie = tex => {
  const T = termes(tex); if (T.length < 2) return null;
  const k = T.slice(1).map((_, i) => i + 1).reduce((a, b) => { const x = j => Math.max(taille(T.slice(0, j).join('')), taille(T.slice(j).join(''))) + (/^[+-]/.test(T[j]) ? 9 : 0); return x(b) < x(a) ? b : a; });
  return `\\begin{gathered}\\displaystyle ${T.slice(0, k).join('')}\\\\[.45em]\\displaystyle {}${T.slice(k).join('')}\\end{gathered}`;
};

const LU = new WeakMap(); // e : [{ el, coupe, forcee }], pour remettre en lignes quand la place change
const RANGS = new WeakMap(); // une formule mise à part : comment l'écrire sur deux rangs
const dresse = (c, haut) => { const r = RANGS.get(c); if (!r || r.haut === haut || (haut && !r.deux)) return; const t = c.dataset.tex; r.formule(c, haut ? r.deux : `\\displaystyle ${t}`); c.dataset.tex = t; r.haut = haut; };

/** Les mots de `e` : { M : ses morceaux { n, b }, s : son texte, tex : sa formule }. Seule une espace ordinaire sépare deux mots. */
function mots(e) {
  const L = [{ M: [], s: '' }];
  const met = (n, s, b, tex) => { const m = L.at(-1); m.M.push({ n, b }); m.s += s; if (tex !== undefined) m.tex = tex; };
  (function visite(n, b) {
    if (n.nodeType === 3) { n.data.split(/([ \n]+)/).forEach(s => { if (/^[ \n]+$/.test(s)) { if (L.at(-1).M.length) L.push({ M: [], s: '' }); } else if (s) met(document.createTextNode(s), s, b); }); return; }
    if (n.nodeType !== 1) return;
    const f = n.matches('[data-tex]') ? n : n.matches('.carte') ? n.querySelector('.recto [data-tex]') : null;
    if (f || n.matches('.carte')) { met(n, f ? '' : n.querySelector('.recto').textContent, b, f?.dataset.tex); return; }
    for (const c of [...n.childNodes]) visite(c, n === e ? null : n.localName === 'b' || n.className ? n : b);
  })(e, null);
  if (!L.at(-1).M.length) L.pop();
  return L;
}

/** Deux mots qui ne se quittent pas. */
function tient(a, m) {
  const d = a.at(-1), long = a.reduce((s, x) => s + x.s.length + (x.tex ? taille(x.tex) : 0), 0) + m.s.length + (m.tex ? taille(m.tex) : 0);
  if (/^[:;?!»%]/.test(m.s)) return true;
  if (long > 26 || /[,.;:!?]$/.test(d.s)) return false;
  if (PETIT.test(d.s) && !d.tex) return true;
  if (m.tex !== undefined) return d.tex === undefined;
  return d.tex !== undefined && !d.s && /^[\d{},\\ ]+$/.test(d.tex) && !VERBE.test(m.s) && !PETIT.test(m.s);
}

/** Recompose `e`, déjà écrit. `formule(el, tex)` : la formule qui conclut une définition passe seule sur sa ligne, comme dans un manuel. */
export function redige(e, formule) {
  const L = mots(e), G = [], unites = [];
  e.replaceChildren();
  const ecris = (h, m) => { for (const { n, b } of m.M) { if (!b) h.append(n); else { const c = b.cloneNode(false); c.append(n); h.append(c); } } };
  // Une phrase finit par un point suivi d'un autre mot.
  let u = []; L.forEach((m, i) => { u.push(m); if (i === L.length - 1 || /[.!?…]$/.test(m.s)) { unites.push(u); u = []; } });
  unites.forEach((U, k) => {
    let n = U.length; while (n && U[n - 1].tex !== undefined && /^\.?$/.test(U[n - 1].s)) n--;
    const fin = U.slice(n), tex = fin.map(m => m.tex).join(' '), amene = U[n - 1]?.s ?? '';
    const vedette = formule && n && fin.length && GRANDE.test(tex) && taille(tex) >= 5 && (/:$/.test(amene) || (/^(?:est|vaut)$/.test(amene) && /\\(?:d?frac|int|sum|sqrt)/.test(tex)));
    const groupes = []; for (const m of vedette ? U.slice(0, n) : U) { const a = groupes.at(-1); if (a && tient(a, m)) a.push(m); else groupes.push([m]); }
    groupes.forEach((g, i) => {
      if (G.length) e.append(' ');
      const el = cree('span', 'lie', e); g.forEach((m, j) => { if (j) el.append(' '); ecris(el, m); });
      const s = g.at(-1).s, suivant = groupes[i + 1]?.[0].s ?? '', dernier = i === groupes.length - 1;
      G.push({ el, phrase: dernier && k < unites.length - 1, coupe: dernier ? -.16 : /[,;:]$/.test(s) ? 0 : PROPOSITION.test(suivant) ? .035 : COMPLEMENT.test(suivant) ? .06 : .11, seule: dernier && vedette });
    });
    if (vedette) { const v = cree('span', 'vedette', e); for (const m of fin) for (const { n: f, b } of m.M) { if (f.nodeType === 3) continue; const c = f.matches('[data-tex]') ? f : f.querySelector('.recto [data-tex]'); if (!/displaystyle/.test(c.dataset.tex)) { const t = c.dataset.tex; formule(c, `\\displaystyle ${t}`); c.dataset.tex = t; RANGS.set(c, { formule, deux: empile(t) ?? plie(t), haut: false }); } const h = b ? b.cloneNode(false) : v; h.append(f); if (b) v.append(h); } }
  });
  LU.set(e, G);
  return e;
}

/** Une formule au fil du texte, plus longue que la place de `e`, se coupe devant un signe : dans une réponse à choisir, dans le bilan. */
export function plieLongues(e, formule, gauche = false) {
  for (const c of e.querySelectorAll('[data-tex]')) {
    const t = c.dataset.tex, nom = c.getAttribute('aria-label'), ecris = x => { formule(c, x); c.dataset.tex = t; if (nom) c.setAttribute('aria-label', nom); };
    if (c.dataset.plie) { ecris(t); delete c.dataset.plie; }
    const T = c.offsetWidth > e.clientWidth + 1 ? termes(t) : []; if (T.length < 2) continue;
    const bord = gauche ? '&' : '', L = []; // autant de termes par rang que la place le permet
    for (const x of T) { ecris([...(L.at(-1) ?? []), x].join('')); if (L.length && c.offsetWidth <= e.clientWidth) L.at(-1).push(x); else L.push([x]); }
    ecris(`\\begin{${gauche ? 'aligned' : 'gathered'}}${L.map((r, i) => `${bord}${i ? '{}' : ''}${r.join('')}`).join('\\\\[.2em]')}\\end{${gauche ? 'aligned' : 'gathered'}}`); c.dataset.plie = '1';
  }
}

/** La largeur d'une espace dans `e`, mesurée : elle change avec la police. */
function largeurEspace(e) { const s = cree('span', '', e); s.textContent = '\u00a0'; const w = s.getBoundingClientRect().width; s.remove(); return w; }
/** La forme d'un cadre : ni une bande, ni une colonne. */
const FORME = 2.5;
/** Met `e` en lignes dans la largeur `large`. `idees` : chaque phrase commence une ligne. `cadre` : { x, y }, les marges d'un cadre qui choisit
    lui-même d'être plus large ou plus haut. À rappeler quand la place change. */
export function metEnLignes(e, { large, idees = false, cadre = null } = {}) {
  const G = LU.get(e); if (!G || !e.isConnected) return;
  for (const b of e.querySelectorAll(':scope>br')) b.remove();
  for (const g of G) g.el.style.whiteSpace = '';
  const W = large ?? e.clientWidth, espace = largeurEspace(e);
  // « Comme » et sa formule se tiennent, sauf si l'écran est trop étroit pour les deux.
  const l = G.map(g => { const w = g.el.offsetWidth; if (w <= W + 1.5) return w; g.el.style.whiteSpace = 'normal'; return W; });
  const tout = l.reduce((a, b) => a + b, 0) + espace * (G.length - 1), V = [...e.querySelectorAll('.vedette')];
  const reste = 1.5; // l'arrondi des mesures
  if (tout <= W + reste && !V.length && !cadre && !(idees && G.some(g => g.phrase))) return;
  // Une formule mise à part, plus longue que sa carte, passe sur deux rangs si elle en porte deux ; sinon elle rapetisse un peu : elle ne sort jamais du cadre.
  const mesure = v => [...v.children].reduce((s, c) => s + c.offsetWidth, 0), rangs = (v, haut) => { for (const c of v.querySelectorAll('[data-tex]')) dresse(c, haut); };
  let formule = 0;
  for (const v of V) {
    v.style.fontSize = ''; rangs(v, false);
    let f = mesure(v); if (f > W + reste) { rangs(v, true); f = mesure(v); }
    if (f > W + reste) { const x = Math.max(.7, W / f); v.style.fontSize = `${(1.1 * x).toFixed(3)}em`; f *= x; }
    formule = Math.max(formule, f);
  }
  // Des blocs à couper à part : entre deux phrases si chacune doit commencer sa ligne, et autour d'une formule mise à part.
  const blocs = []; let d = 0; G.forEach((g, i) => { if (i === G.length - 1 || g.seule || (idees && g.phrase)) { blocs.push([d, i]); d = i + 1; } });
  const w = (i, j) => { let s = (j - i) * espace; for (let x = i; x <= j; x++) s += l[x]; return s; };
  /** Le meilleur découpage de chaque bloc dans la largeur `W` : { sauts, L : les largeurs des lignes, bloc par bloc, coupe : ce que coûtent les sauts }. */
  const decoupe = W => {
    const sauts = [], L = []; let prix = 0;
    for (const [a, z] of blocs) {
      let lignes = 1; for (let i = a, c = -espace; i <= z; i++) { c += espace + l[i]; if (c > W + reste && i > a) { lignes++; c = l[i]; } }
      // En `n` lignes égales si possible, mais coupées au bon endroit d'abord.
      const moyenne = Math.min(W, w(a, z) / lignes), vu = new Map();
      const mieux = (i, n) => {
        const cle = i * 9 + n; if (vu.has(cle)) return vu.get(cle);
        let r = { cout: Infinity, c: [] };
        if (n === 1) { const x = w(i, z); r = { cout: (x > W ? 40 : 0) + ((x - moyenne) / W) ** 2, c: [] }; }
        else for (let j = i; j < z; j++) { const x = w(i, j); if (x > W && j > i) break; const s = mieux(j + 1, n - 1), cout = ((x - moyenne) / W) ** 2 + G[j].coupe + s.cout; if (cout < r.cout) r = { cout, c: [j, ...s.c] }; }
        vu.set(cle, r); return r;
      };
      const c = lignes < 2 ? [] : mieux(a, lignes).c, bouts = [...c, z]; sauts.push(...c); prix += c.reduce((s, j) => s + G[j].coupe, 0);
      L.push(bouts.map((j, n) => w(n ? bouts[n - 1] + 1 : a, j)));
    }
    return { sauts, L, prix };
  };
  let choix = decoupe(W);
  if (cadre) {
    // Plus large, ou plus haut : on essaie des largeurs de plus en plus serrées, et on garde la plus belle forme parmi les bonnes coupes.
    const interligne = parseFloat(getComputedStyle(e).lineHeight), haute = V.reduce((s, v) => { const c = getComputedStyle(v); return s + v.offsetHeight + parseFloat(c.marginTop) + parseFloat(c.marginBottom); }, 0), moins = Math.max(formule, ...l, .34 * W);
    const note = ({ L, prix }) => {
      const T = L.flat(), x = Math.max(formule, ...T), vide = T.reduce((s, t) => s + ((x - t) / x) ** 2, 0) / T.length, seul = L.some(b => b.length > 1 && b.at(-1) < .3 * Math.max(...b));
      return .5 * Math.log((x + cadre.x) / (T.length * interligne + haute + cadre.y) / FORME) ** 2 + 1.5 * prix + .35 * vide + (seul ? .2 : 0);
    };
    let n = note(choix); for (let c = .96 * W; c >= moins - reste; c -= .04 * W) { const d = decoupe(c), x = note(d); if (x < n - 1e-6) { n = x; choix = d; } }
  }
  const saut = i => G[i].el.after(document.createElement('br'));
  blocs.forEach(([a], k) => { if (k && !G[a - 1].seule) saut(a - 1); });
  for (const j of choix.sauts) saut(j);
}
