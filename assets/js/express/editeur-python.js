/* L'éditeur d'une scène Python : un champ de texte sous son calque coloré, avec la ligne en faute. Le même dans l'Atelier des figures
   et dans l'onglet « Animations & voix » de l'admin. */
export const ech = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const MOTS = /^(?:and|as|break|class|continue|def|elif|else|False|for|from|if|import|in|is|lambda|None|not|or|pass|return|True|while|with)$/;
const JETON = /(#.*$)|([rfb]{0,2}(?:"""[\s\S]*?(?:"""|$)|"(?:\\.|[^"\\])*"?|'(?:\\.|[^'\\])*'?))|(\d+(?:\.\d+)?)|([A-Za-z_À-ÿ][\wÀ-ÿ]*)|([\s\S])/g;
export function colore(l) {
  return l.replace(JETON, (m, com, txt, num, nom) => {
    const c = com ? 'com' : txt ? 'txt' : num ? 'num' : nom ? (MOTS.test(nom) ? 'dir' : /^[A-Z]/.test(nom) ? 'cmd' : '') : '';
    return c ? `<span class="${c}">${ech(m)}</span>` : ech(m);
  });
}
/** Remplace la sélection en gardant le Ctrl-Z du navigateur. */
function ecris(zone, t) { if (!document.execCommand('insertText', false, t)) { zone.setRangeText(t, zone.selectionStart, zone.selectionEnd, 'end'); zone.dispatchEvent(new Event('input')); } }

/** Branche l'éditeur sur `boite`, qui contient `.atl-ecran` et `.atl-texte`. `surSortie` : Échap quitte le champ. */
export function monteEditeur(boite, { surSortie } = {}) {
  const ecran = boite.querySelector('.atl-ecran'), zone = boite.querySelector('.atl-texte');
  let faute = 0, largeur = 0;
  function peins() {
    ecran.innerHTML = zone.value.split('\n').map((l, i) => `<span class="ln${faute === i + 1 ? ' faux' : ''}" data-n="${i + 1}">${colore(l) || '\u200b'}</span>`).join('');
    zone.style.height = 'auto';
    zone.style.height = `${Math.max(ecran.offsetHeight, zone.scrollHeight)}px`;
  }
  zone.addEventListener('keydown', (e) => {
    const met = (t) => { e.preventDefault(); ecris(zone, t); };
    if (e.key === 'Enter' && !e.ctrlKey && !e.metaKey && !e.shiftKey) { const l = zone.value.slice(0, zone.selectionStart).split('\n').pop(); met(`\n${/^\s*/.exec(l)[0]}${/:\s*$/.test(l) ? '    ' : ''}`); }
    if (e.key === 'Tab' && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey) met('    ');
    if (e.key === 'Escape') { e.preventDefault(); surSortie?.(); }
  });
  const mesure = new ResizeObserver(([e]) => { if (e.contentRect.width !== largeur) { largeur = e.contentRect.width; peins(); } });
  mesure.observe(boite);
  return {
    zone, peins,
    get faute() { return faute; },
    set faute(n) { faute = n; peins(); },
    /** Remplace tout le texte, comme une frappe : on peut l'annuler. */
    remplace(t) { zone.focus(); zone.select(); ecris(zone, t); },
    montre(n) { ecran.children[n - 1]?.scrollIntoView({ block: 'center' }); },
    ferme() { mesure.disconnect(); },
  };
}
