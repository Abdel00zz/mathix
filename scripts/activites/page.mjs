/* La page des activités : un accueil par chapitre, puis une activité à la fois. Rien n'est enregistré : tout s'efface en fermant la page. */
import * as MT from '../../engines/tikz/src/index.js';

export async function demarre({ liste, katex, coeur, calcul }) {
  MT.choisisKatex(katex);
  await Promise.all([MT.chargerCoeur(coeur).catch(() => {}), MT.chargerCalcul(calcul).catch(() => {}), ...['500 16px Jakarta', 'italic 500 16px Jakarta', '700 16px Jakarta', '800 16px Jakarta', '500 16px JakartaMaths', 'italic 500 16px JakartaMaths', '16px KaTeX_Main', 'italic 16px KaTeX_Math', '16px KaTeX_AMS', '16px KaTeX_Size1'].map(f => document.fonts.load(f, 'aB1,x').catch(() => {}))]);
  const page = document.getElementById('page'), faits = new Set(), figs = (globalThis.figs = {});
  const cree = (t, c, p, x) => { const e = document.createElement(t); if (c) e.className = c; if (x !== undefined) e.innerHTML = x; p?.append(e); return e; };
  const bouton = (c, p, x, f) => { const b = cree('button', c, p, x); b.type = 'button'; b.addEventListener('click', f); return b; };
  const trait = d => `<svg viewBox="0 0 24 24" width="22" height="22" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${d}"/></svg>`;
  const vide = () => { for (const k in figs) { figs[k].detruit(); delete figs[k]; } page.replaceChildren(); };
  let retour = 0;

  function accueil() {
    vide(); page.className = 'accueil';
    const n = liste.chapitres.reduce((s, c) => s + c.activites.length, 0);
    cree('h1', '', page, `Les maths se <span>manipulent</span>`); cree('p', '', page, `${liste.titre} : ${liste.chapitres.length} chapitres, ${n} activités à toucher, glisser, relier et écrire.`);
    const L = cree('ul', 'chapitres', page);
    liste.chapitres.forEach((c, i) => {
      const b = bouton('chapitre', cree('li', '', L), '', () => { retour = scrollY; ouvre(i + 1); }), v = cree('span', 'vignette', b), t = cree('span', '', b);
      v.setAttribute('aria-hidden', 'true'); new MT.Figure(v, { code: c.code, theme: 'clair', police: 7.6, fixe: true });
      cree('small', '', t, `Chapitre ${i + 1}`); cree('strong', '', t, c.titre);
      const P = cree('span', 'points', t); for (const a of c.activites) cree('i', faits.has(a.id) ? 'fait' : '', P);
      P.setAttribute('role', 'img'); P.setAttribute('aria-label', `${c.activites.filter(a => faits.has(a.id)).length} activités réussies sur ${c.activites.length}`);
    });
    scrollTo(0, retour);
  }

  function ouvre(ch, id) {
    const C = liste.chapitres[ch - 1], k = Math.max(0, C.activites.findIndex(a => a.id === id)), A = C.activites[k];
    vide(); page.className = 'lecon'; scrollTo(0, 0);
    const T = cree('header', 'tete', page); bouton('rond', T, trait('M15 5l-7 7 7 7'), accueil).setAttribute('aria-label', 'Tous les chapitres');
    const J = cree('nav', 'jauge', T); J.setAttribute('aria-label', C.titre);
    C.activites.forEach((a, i) => { const b = bouton(faits.has(a.id) ? 'fait' : '', J, '', () => ouvre(ch, a.id)); b.setAttribute('aria-label', a.titre); if (i === k) b.setAttribute('aria-current', 'true'); });
    const S = cree('section', 'activite', page); S.id = A.id;
    cree('span', `sorte ${A.type}`, S, A.type === 'comprendre' ? 'Comprendre' : 'S’exercer'); const h = cree('h2', '', S, MT.ecritTexte(A.titre)); h.tabIndex = -1;
    cree('p', 'consigne', S, MT.ecritTexte(A.consigne));
    const scene = cree('div', 'scene', S), f = (figs[A.id] = new MT.Figure(scene, { code: A.code, theme: 'clair', police: 15 }));
    bouton('rond', T, trait('M20 11a8 8 0 1 0-2.3 6M20 5v6h-6'), () => ouvre(ch, A.id)).setAttribute('aria-label', 'Recommencer cette activité');
    f.sur('erreur', e => { S.dataset.err = e.message; }); if (f.scene?.ignores?.length) S.dataset.ign = f.scene.ignores.join();
    // Le verdict se pose sur le bas du dessin : une croix le retire, le geste suivant aussi.
    const V = scene.querySelector('.mt-missions'), X = V && bouton('', cree('li', 'fermer', V), trait('M7 7l10 10M17 7L7 17'), () => { V.classList.add('vu'); scene.querySelector('.mt-cle,.mt-figure [tabindex="0"]')?.focus({ preventScroll: true }); });
    X?.setAttribute('aria-label', 'Fermer le conseil');
    f.sur('verdict', v => { V?.classList.remove('vu'); if (v.juste) gagne(ch, k, S, f); });
    h.focus({ preventScroll: true });
  }

  function gagne(ch, k, S, f) {
    const C = liste.chapitres[ch - 1], A = C.activites[k], neuf = C.activites[k + 1], apres = liste.chapitres[ch];
    faits.add(A.id); f.fige(); page.querySelector('.jauge [aria-current]').classList.add('fait');
    const B = cree('div', 'bilan', S); B.setAttribute('role', 'status'); cree('h3', '', B, 'À retenir'); cree('p', '', B, MT.ecritTexte(A.retenir));
    bouton('suite', B, neuf ? 'Continuer' : apres ? 'Chapitre suivant' : 'Tous les chapitres', () => (neuf ? ouvre(ch, neuf.id) : apres ? ouvre(ch + 1) : accueil()));
    if (document.documentElement.scrollHeight > innerHeight + 40) scrollTo({ top: document.documentElement.scrollHeight, behavior: matchMedia('(prefers-reduced-motion:reduce)').matches ? 'auto' : 'smooth' });
    const F = cree('div', 'fete', document.body), T = ['#4338f5', '#8b3dff', '#ff7a1a', '#ffc145', '#ff5c9a'];
    for (let i = 0; i < 26; i++) { const a = (i / 26) * 2 * Math.PI, r = 7 + ((i * 7) % 9), p = cree('i', '', F); p.style.cssText = `--x:${(r * Math.cos(a)).toFixed(1)}rem;--y:${(r * Math.sin(a) - 2).toFixed(1)}rem;--r:${i * 47}deg;--c:${T[i % 5]};--b:${i % 3 ? '3px' : '50%'};--d:${(i % 4) * 25}ms`; }
    setTimeout(() => F.remove(), 1500);
  }
  Object.assign(globalThis, { ouvre, accueil });
  accueil(); document.body.dataset.pret = 1;
}
