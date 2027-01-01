/* Les mots qui se traduisent. Un mot du lexique porte un filet de lumière ; touché, il tourne comme une carte et montre l'arabe.
   Il revient seul après quelques secondes, et le film attend qu'il soit revenu. Le lexique : `mots` dans video.json. */
import { cree } from './outils.mjs';

const REVIENT = 6500, PAR_PHRASE = 3; // au-delà de trois, la phrase n'est plus que filets

/** lexique : [[mot ou $formule$, traduction]] ; dis(el, s) écrit un texte et ses formules ; surTour(ouverte) : une carte vient de tourner. */
export function monteCartes(lexique, { dis, surTour }) {
  const F = new Map(), M = [];
  for (const [mot, ar] of lexique) if (/^\$.*\$$/.test(mot)) F.set(mot.slice(1, -1), ar); else M.push([mot, ar]);
  M.sort((a, b) => b[0].length - a[0].length);
  const un = M.length ? new RegExp(`(?<![\\p{L}-])(?:${M.map(([m]) => `(${m})`).join('|')})(?![\\p{L}-])`, 'iu') : null;
  let ouvertes = [];

  function carte(ar) {
    const b = cree('button', 'carte'), tour = cree('span', 'tour', b), recto = cree('span', 'recto', tour), verso = cree('span', 'verso', tour); b.type = 'button';
    dis(verso, ar); verso.lang = 'ar'; verso.dir = 'rtl'; verso.setAttribute('aria-hidden', 'true'); b.setAttribute('aria-pressed', 'false'); b.title = 'Traduire';
    let attente = 0;
    const tourne = oui => {
      clearTimeout(attente); if (oui === b.classList.contains('tournee')) return;
      // La carte prend la largeur du mot qu'elle montre. Si l'arabe, plus long, chasse un mot à la ligne, il se resserre un peu quand cela suffit.
      const l = recto.offsetWidth, bloc = b.closest('p,h2,li,div'), pose = x => { b.style.width = `${x}px`; return bloc?.offsetHeight ?? 0; }, large = () => Math.max(l, verso.offsetWidth);
      if (oui) { b.style.transition = 'none'; verso.style.fontSize = ''; const h = pose(l); if (pose(large()) > h) { verso.style.fontSize = '.84em'; if (pose(large()) > h) verso.style.fontSize = ''; } pose(l); b.style.transition = ''; }
      else pose(l);
      void b.offsetWidth; pose(oui ? large() : l);
      b.classList.toggle('tournee', oui); b.setAttribute('aria-pressed', oui); recto.setAttribute('aria-hidden', oui); verso.setAttribute('aria-hidden', !oui);
      ouvertes = ouvertes.filter(x => x !== tourne); if (oui) { ouvertes.push(tourne); attente = setTimeout(() => tourne(false), REVIENT); } surTour(oui);
    };
    b.addEventListener('click', () => tourne(!b.classList.contains('tournee')));
    return b;
  }
  return {
    /** Souligne les mots du lexique dans `e`, déjà écrit. */
    marque(e) {
      let reste = PAR_PHRASE; const vus = new Set(), pose = (n, ar) => { vus.add(ar); reste--; const b = carte(ar); n.replaceWith(b); b.querySelector('.recto').append(n); };
      for (const f of e.querySelectorAll('[data-tex]')) { const ar = F.get(f.dataset.tex); if (!reste || !ar || vus.has(ar)) continue; pose(f, ar); }
      if (!un) return e;
      const L = [], w = document.createTreeWalker(e, NodeFilter.SHOW_TEXT, n => (n.parentElement.closest('.katex,.carte') ? NodeFilter.FILTER_REJECT : NodeFilter.FILTER_ACCEPT)); while (w.nextNode()) L.push(w.currentNode);
      L.sort((a, b) => !!b.parentElement.closest('b') - !!a.parentElement.closest('b')); // les mots clés passent d'abord
      for (let n of L) for (let m; reste && n && (m = un.exec(n.data));) {
        const ar = M[m.slice(1).findIndex(x => x !== undefined)][1], mot = n.splitText(m.index), suite = mot.splitText(m[0].length); n = suite;
        if (!vus.has(ar)) pose(mot, ar);
      }
      return e;
    },
    get ouverte() { return ouvertes.length > 0; },
    /** La phrase s'en va, et ses cartes avec elle. */
    range() { const l = ouvertes; ouvertes = []; for (const t of l) t(false); },
  };
}
