/* Les façons de répondre : choisir, toucher toutes les bonnes, écrire, compléter un calcul, tirer un point dans l'image.
   Pas de bouton « Vérifier » : chaque geste reçoit sa réponse aussitôt.
   Chaque jeu reçoit { q, V, dis, son, juste, faux, note, onde } et rend { montre, fige }. */
import { juge } from '../../engines/tikz/src/exact.js';
import { cree, bouton, calme } from './outils.mjs';
import { grave } from './signes.mjs';

const secoue = e => { if (!calme()) e.animate([{ transform: 'none' }, { transform: 'translateX(-5px)' }, { transform: 'translateX(5px)' }, { transform: 'translateX(-2px)' }, { transform: 'none' }], { duration: 320 }); };
const rate = (b, faux, avis) => { b.classList.add('non'); secoue(b); faux(avis); };

/* ---------- choisir ---------- */
/** Une carte de réponse. Sa lettre est une capitale gravée dans un médaillon ; la coche ou la croix y prend sa place. */
function option(hote, dis, texte, i, repond) {
  const b = bouton('mot option', hote, '', () => repond(b));
  b.style.setProperty('--i', i);
  const medaillon = cree('span', 'lettre', b);
  cree('span', 'la', medaillon, grave(String.fromCharCode(65 + i))).setAttribute('aria-hidden', 'true');
  cree('span', 'juste', medaillon, grave('juste') + '<span class="sr">Correct. </span>');
  cree('span', 'fausse', medaillon, grave('faux') + '<span class="sr">Incorrect. </span>');
  dis(cree('span', 'proposition', b), texte);
  return b;
}

function choix({ q, dis, juste, faux }, hote) {
  const B = q.options.map((o, i) => option(hote, dis, o.x, i, b => {
    if (o.ok) { b.classList.add('bon'); juste(); }
    else { b.disabled = true; rate(b, faux, o.avis); }
  }));
  return { montre() { B[q.options.findIndex(o => o.ok)].classList.add('bon'); }, fige() { for (const b of B) b.disabled = true; } };
}

/* ---------- toucher toutes les bonnes ---------- */
function toucher({ q, dis, son, juste, faux, note }, hote) {
  let reste = q.options.filter(o => o.ok).length;
  const allume = b => { b.classList.add('bon'); b.disabled = true; b.setAttribute('aria-pressed', 'true'); };
  const B = q.options.map((o, i) => {
    const b = option(hote, dis, o.x, i, bouton => {
      if (!o.ok) { bouton.disabled = true; rate(bouton, faux, o.avis); return; }
      allume(bouton);
      if (--reste) { son.joue(`cloche ${6 + i % 3}`); note(o.avis ?? (reste > 1 ? `Encore ${reste}.` : 'Encore une.')); }
      else juste();
    });
    b.setAttribute('aria-pressed', 'false');
    return b;
  });
  return { montre() { B.forEach((b, i) => { if (q.options[i].ok) allume(b); }); }, fige() { for (const b of B) b.disabled = true; } };
}

/* ---------- écrire ---------- */
function ecrire({ q, dis, juste, faux, note }, hote) {
  const L = cree('div', q.avant.length <= 16 ? 'ligne courte' : 'ligne', hote); dis(cree('span', 'avant', L), q.avant);
  const c = cree('input', 'saisie', L); Object.assign(c, { type: 'text', autocomplete: 'off', spellcheck: false, maxLength: 16, enterKeyHint: 'done' }); c.setAttribute('autocapitalize', 'off'); c.setAttribute('aria-label', 'Votre réponse'); c.style.width = `${Math.max(2.4, 1.3 + 0.62 * q.attend.length)}em`;
  const va = bouton('va action', L, 'Valider', () => verifie()); va.disabled = true;
  // Un signe moins, un π ou un i se cherchent sur un clavier de téléphone : ils sont là, sous le pouce.
  const T = cree('div', 'touches', hote); for (const s of /pi/.test(q.attend) ? ['π'] : /i/.test(q.attend) ? ['−', '+', 'i'] : /-/.test(q.attend) ? ['−', 'i'] : []) { const b = bouton('mot', T, s === 'i' ? '<i>i</i>' : s, () => { c.setRangeText(s, c.selectionStart, c.selectionEnd, 'end'); c.focus(); lu(); }); b.setAttribute('aria-label', { '−': 'moins', '+': 'plus', i: 'i', π: 'pi' }[s]); b.addEventListener('pointerdown', e => e.preventDefault()); }
  const net = () => c.value.replace(/−/g, '-').replace(/π/g, 'pi').replace(/,/g, '.').replace(/²/g, '^2').replace(/\s/g, ''), lu = () => { c.classList.remove('non'); va.disabled = !net(); };
  c.addEventListener('input', () => { if (/pi/i.test(c.value)) c.value = c.value.replace(/pi/gi, 'π'); lu(); }); c.addEventListener('keydown', e => { if (e.key === 'Enter') { e.preventDefault(); if (net()) verifie(); } });
  function verifie() {
    let r; const s = net(); try { r = juge(s, q.attend, (q.erreurs ?? []).map(e => e.vaut)); } catch { r = { lisible: s === q.attend, juste: s === q.attend, vaut: [] }; }
    if (!r.lisible) { note('Cette écriture n’est pas complète.'); c.focus(); return; }
    if (r.juste && /i\^/.test(s)) { note('Il reste à remplacer $i^2$ par $-1$.'); c.focus(); return; }
    if (r.juste) { c.value = c.value.replace(/-/g, '−'); c.classList.add('bon'); juste(); return; }
    const k = (r.vaut ?? []).indexOf(true); rate(c, faux, k < 0 ? q.sinon : q.erreurs[k].avis); c.focus(); c.select();
  }
  if (matchMedia('(pointer:fine)').matches) setTimeout(() => c.focus({ preventScroll: true }), 500);
  return { montre() { c.value = q.attend.replace(/-/g, '−').replace(/pi/g, 'π'); c.classList.remove('non'); c.classList.add('bon'); }, fige() { c.disabled = true; T.remove(); va.remove(); } };
}

/* ---------- compléter un calcul : les trous se remplissent l'un après l'autre ; « & » aligne les signes égal ---------- */
function completer({ q, dis, son, juste, faux }, hote) {
  const S = cree('div', 'calcul', hote), trous = [];
  for (const l of q.lignes) for (const c of l.split(/\s*(?<!\\)&\s*/)) { const d = cree('p', '', S); for (const m of c.trim().split(/(\[\[\d+\]\])/)) { const n = /^\[\[(\d+)\]\]$/.exec(m); if (n) trous[+n[1]] = cree('span', 'trou', d); else if (m) dis(cree('span', '', d), m); } }
  const R = cree('div', 'mots', hote); R.dataset.n = q.tuiles.length; let ici = 0;
  const pose = (t, b) => { dis(trous[t], q.juste[t]); trous[t].classList.add('bon'); b?.classList.add('pris'); if (b) b.disabled = true; }, montreIci = () => trous.forEach((t, i) => t.classList.toggle('ici', i === ici));
  const B = q.tuiles.map(x => { const b = bouton('mot', R, '', () => { if (x !== q.juste[ici]) { rate(b, faux, q.avis[ici]); setTimeout(() => b.classList.remove('non'), 900); return; } pose(ici, b); ici++; montreIci(); if (ici === trous.length) juste(); else son.joue(`cloche ${5 + ici}`); }); dis(b, x); return b; });
  montreIci();
  return { montre() { for (; ici < trous.length; ici++) pose(ici, B[q.tuiles.indexOf(q.juste[ici])]); montreIci(); }, fige() { R.remove(); } };
}

/* ---------- tirer un point dans l'image ---------- */
function image(api) {
  const { q, V, son, juste, faux, onde } = api;
  const { film, toile } = V, n = film.reglages.findIndex(r => r.nom === q.point), [x0, y0, ux, uy] = q.repere, [l, h] = film.cadre, fin = new AbortController(), signal = fin.signal;
  const lit = () => { const [x, y] = film.valeurs()[n]; return { x, y, a: ((x - 0.5) * l - x0) / ux, b: ((0.5 - y) * h - y0) / uy }; };
  const en = (p, [a, b]) => Math.hypot(p.a - a, p.b - b) < 0.12, loin = (p, r) => Math.hypot(p.a - r.a, p.b - r.b) > 0.05;
  let avant = lit(), attente = 0;
  toile.setAttribute('aria-label', 'Déplacez le point avec les flèches du clavier ou faites-le glisser.');
  toile.setAttribute('aria-keyshortcuts', 'ArrowUp ArrowDown ArrowRight ArrowLeft');
  const lache = delai => { son.tire(); clearTimeout(attente); attente = setTimeout(() => {
    const p = lit(); if (signal.aborted || !loin(p, avant)) return; avant = p;
    if (q.cibles.some(c => en(p, c))) { onde(p.x, p.y); juste(); } else faux((q.erreurs ?? []).find(e => en(p, e.en))?.avis ?? q.sinon);
  }, delai); };
  toile.addEventListener('pointermove', e => { if (e.buttons && loin(lit(), avant)) son.tire(1 - lit().y); }, { signal });
  toile.addEventListener('pointerdown', () => clearTimeout(attente), { signal });
  for (const e of ['pointerup', 'pointercancel']) toile.addEventListener(e, () => lache(180), { signal });
  toile.addEventListener('keyup', () => lache(1100), { signal });
  function place(v, a, b) {
    const [largeur, hauteur] = v.film.cadre;
    v.commandes.change(n, 0.5 + (x0 + a * ux) / largeur, 0.5 - (y0 + b * uy) / hauteur);
  }
  const jeu = {
    montre() { place(V, ...q.cibles[0]); const p = lit(); onde(p.x, p.y); },
    deplace(key) {
      if (signal.aborted) return;
      toile.focus({ preventScroll: true });
      if (V.commandes.deplace(key)) lache(1100);
    },
    recompose(v) {
      // La nouvelle toile n'a ni les mêmes pixels ni les mêmes gestionnaires.
      const { a, b } = lit(), fini = signal.aborted;
      jeu.fige();
      place(v, a, b);
      const suivant = image({ ...api, V: v });
      if (fini) suivant.fige();
      return suivant;
    },
    fige() { clearTimeout(attente); son.tire(); fin.abort(); toile.inert = true; },
  };
  return jeu;
}
export const JEUX = { choix, toucher, ecrire, completer, image };
