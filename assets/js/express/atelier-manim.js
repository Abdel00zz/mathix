/* ==========================================================================
   Scènes Manim du Studio : on écrit une scène en Python, comme pour Manim, et on la voit jouer aussitôt.
   Le code est lu par le moteur Rust (engines/rust/manim_engine) : ni Python, ni LaTeX, ni attente.

   Chargé à la demande par l'Atelier des figures (bouton « Scènes Manim »), ou depuis une figure « Manim » de la fiche.
   ========================================================================== */
import { chargerManim, ouvrirManim } from '../../../engines/tikz/src/manim/moteur.js';
import { monterManim } from '../../../engines/tikz/src/manim/lecteur.js';
import { sceneAEnregistrer } from './atelier-modeles.js';
import { TYPES, choixDeType } from './types.js';
import paires from '../../../engines/tikz/scenes/paires.py';
import sphere from '../../../engines/tikz/scenes/sphere.py';
import gardien from '../../../engines/tikz/scenes/gardien.py';
import tangente from '../../../engines/tikz/scenes/tangente.py';
import riemann from '../../../engines/tikz/scenes/riemann.py';
import largeur from '../../../engines/tikz/scenes/largeur.py';
import construction from '../../../engines/tikz/scenes/reuleaux-construction.py';
import carre from '../../../engines/tikz/scenes/reuleaux-carre.py';
import barbier from '../../../engines/tikz/scenes/barbier.py';

const NEUVE = `from manim import *


class MaScene(Scene):
    def construct(self):
        self.next_section("Une phrase courte pour l'étape.")
        cercle = Circle(radius=1.5, color=BLUE)
        self.play(Create(cercle))
        self.play(cercle.animate.set_fill(BLUE, opacity=0.4))
        self.wait()
`;
const SCENES = [
  { id: 'nouvelle', titre: 'Nouvelle scène', code: NEUVE, vue: 2 },
  { id: 'paires', titre: 'Trier les paires', code: paires, vue: 13.5 },
  { id: 'sphere', titre: 'Sphère et plan', code: sphere, vue: 17 },
  { id: 'gardien', titre: 'Le gardien', code: gardien, vue: 11 },
  { id: 'tangente', titre: 'De la sécante à la tangente', code: tangente, vue: 6.5 },
  { id: 'riemann', titre: 'Sommes de Riemann', code: riemann, vue: 10.5 },
  { id: 'largeur', titre: 'Largeur constante · Deux mesures', code: largeur, vue: 1.2 },
  { id: 'reuleaux-construction', titre: 'Largeur constante · Le compas', code: construction, vue: 15.25 },
  { id: 'reuleaux-carre', titre: 'Largeur constante · Le carré', code: carre, vue: 16.1 },
  { id: 'barbier', titre: 'Largeur constante · Les périmètres', code: barbier, vue: 19 },
];
const ech = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const MOTS = /^(?:and|as|break|class|continue|def|elif|else|False|for|from|if|import|in|is|lambda|None|not|or|pass|return|True|while|with)$/;
const JETON = /(#.*$)|([rfb]{0,2}(?:"""[\s\S]*?(?:"""|$)|"(?:\\.|[^"\\])*"?|'(?:\\.|[^'\\])*'?))|(\d+(?:\.\d+)?)|([A-Za-z_À-ÿ][\wÀ-ÿ]*)|([\s\S])/g;
function colore(l) {
  return l.replace(JETON, (m, com, txt, num, nom) => {
    const c = com ? 'com' : txt ? 'txt' : num ? 'num' : nom ? (MOTS.test(nom) ? 'dir' : /^[A-Z]/.test(nom) ? 'cmd' : '') : '';
    return c ? `<span class="${c}">${ech(m)}</span>` : ech(m);
  });
}
/** Le brouillon d'une scène libre reste sur l'ordinateur ; celui d'une figure de fiche dure le temps de l'onglet. */
const garde = {
  lis(c) { try { return JSON.parse((c ? sessionStorage : localStorage).getItem(`mathix:manim${c}`)); } catch { return null; } },
  ecris(c, v) { try { (c ? sessionStorage : localStorage).setItem(`mathix:manim${c}`, JSON.stringify(v)); } catch { /* stockage indisponible */ } },
};
async function lisFichier(url) {
  const r = await fetch(new URL(url, document.baseURI).href);
  if (!r.ok || /text\/html/.test(r.headers.get('content-type') || '')) throw new Error(`fichier introuvable (${r.status})`);
  return r.text();
}
function telecharge(nom, blob) {
  const a = Object.assign(document.createElement('a'), { href: URL.createObjectURL(blob), download: nom });
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 2000);
}

const HTML = `
<header class="modal__header"><div><h2 class="modal__title" id="atm-t">Scènes Manim</h2><p class="atl-sous">Écrivez une scène en Python, comme pour Manim. Elle se joue ici, sans rien installer.</p></div>
  <button type="button" class="ib close-x" data-a="ferme" aria-label="Fermer"><svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M18 6L6 18M6 6l12 12"/></svg></button></header>
<div class="atl-corps">
  <nav class="atl-biblio" aria-label="Scènes">${choixDeType()}<div class="atl-liste"></div></nav>
  <section class="atl-code" aria-label="Code de la scène">
    <div class="atl-outils"><button type="button" class="btn sm" data-a="retablir">Rétablir</button><button type="button" class="btn sm" data-a="py">Fichier .py</button></div>
    <div class="atl-zone"><pre class="atl-ecran" aria-hidden="true"></pre><textarea class="atl-texte" spellcheck="false" autocapitalize="off" autocomplete="off" autocorrect="off" aria-label="Code de la scène" aria-describedby="atm-etat"></textarea></div>
    <div class="atl-etat" id="atm-etat" role="status">Chargement du moteur…</div>
  </section>
  <section class="atl-vue" aria-label="Aperçu">
    <div class="atl-outils"><label class="atl-reglages"><input type="checkbox" data-a="sombre" /> Thème sombre</label><button type="button" class="btn sm" data-a="svg">Image SVG</button><button type="button" class="btn sm" data-a="video" data-l="1920">Vidéo HD</button><button type="button" class="btn sm" data-a="video" data-l="3840">Vidéo 4K</button></div>
    <div class="atl-panneau"><div class="atm-scene"></div><p class="st-xp-hint atm-avis"></p></div>
  </section>
</div>
<footer class="modal__footer"><label class="atl-alt" hidden>Texte alternatif<input type="text" placeholder="Ce que montre la scène" /></label><span class="atl-note"></span><button type="button" class="btn" data-a="ferme">Fermer</button><button type="button" class="btn primary" data-a="valider" hidden></button></footer>`;

/**
 * Ouvre la fenêtre des scènes. `wasm` : adresse du moteur.
 * o : ce que reçoit l'Atelier des figures (atelier-tikz.js) : mode, ptr, tpl, ref, code, alt, scenes: [{ id, titre, url }], envoie ;
 *     surEnvoi() est appelé quand la scène est partie dans la fiche. Sans `mode`, la fenêtre sert seulement à écrire.
 */
export async function ouvreManim(wasm, o = {}) {
  document.getElementById('atelier-manim')?.close();
  const retour = document.activeElement;
  const dlg = Object.assign(document.createElement('dialog'), { id: 'atelier-manim', className: 'modal atl', innerHTML: HTML });
  dlg.setAttribute('aria-labelledby', 'atm-t');
  document.body.append(dlg);
  const q = (s) => dlg.querySelector(s), zone = q('.atl-texte'), ecran = q('.atl-ecran'), etat = q('.atl-etat'), avis = q('.atm-avis');
  const alt = q('.atl-alt input'), valider = q('[data-a="valider"]'), dansFiche = !!o.envoie && (o.mode === 'insere' || o.mode === 'modifie');
  const liees = !!o.ref || !!o.code, cle = liees && o.mode !== 'voir' ? `:${o.fiche || ''}:${o.ptr || ''}` : ''; // une figure de la fiche a son propre brouillon
  const groupes = [
    ['Scènes du chapitre', (o.scenes || []).map((x) => ({ type: 'chapitre', ...x }))],
    ['Modèles', SCENES.map((x) => ({ type: 'modele', ...x }))],
  ].filter(([, l]) => l.length), tout = groupes.flatMap(([, l]) => l);
  q('.atl-liste').innerHTML = groupes.map(([g, l]) => `<h3>${ech(g)}</h3><div class="atl-cartes">${l.map((x) => `<button type="button" class="atl-carte" data-n="${tout.indexOf(x)}" title="${ech(x.titre || x.id)}"><span class="atl-mini"></span><span class="atl-nom">${ech(x.titre || x.id)}</span><small class="atl-type"></small></button>`).join('')}</div>`).join('');
  const codeDe = async (x) => (x.code ??= await lisFichier(x.url));
  let choix = tout.find((x) => x.id === 'nouvelle'), lecteur = null, delai = 0, jeton = 0, faute = 0, sombre = false;
  valider.textContent = o.mode === 'modifie' ? 'Mettre à jour la fiche' : 'Insérer dans la fiche';
  valider.hidden = q('.atl-alt').hidden = !dansFiche;
  alt.value = o.alt || '';
  let altEcrit = !!alt.value;
  alt.addEventListener('input', () => { altEcrit = alt.value.trim() !== ''; });

  function peins() {
    ecran.innerHTML = zone.value.split('\n').map((l, i) => `<span class="ln${faute === i + 1 ? ' faux' : ''}" data-n="${i + 1}">${colore(l) || '\u200b'}</span>`).join('');
    zone.style.height = 'auto';
    zone.style.height = `${Math.max(ecran.offsetHeight, zone.scrollHeight)}px`;
  }
  const dis = (t, faux = false) => { etat.textContent = t; etat.classList.toggle('faux', faux); };
  /** Une scène juste, qui se raconte seule, peut entrer dans la fiche. */
  function permets(film) {
    const regle = film?.type === 'dynamique';
    valider.disabled = !film || regle || !zone.value.trim();
    q('.atl-note').textContent = !dansFiche ? '' : regle ? 'Une figure de fiche se raconte seule : retirez curseurs et points à déplacer.' : film?.type === 'animation' && !film.etapes.length ? 'Ajoutez des étapes avec self.next_section("…").' : choix.type === 'chapitre' && zone.value === choix.code ? `Fichier du chapitre « ${choix.id} »` : 'Le code sera écrit dans la fiche';
  }
  const enFaute = (e) => { permets(null); faute = e.ligne || 0; dis(e.ligne ? `Ligne ${e.ligne} : ${e.message}` : e.message, true); peins(); };
  /** Relit la scène. L'instant regardé est gardé : on corrige sans revoir le début. */
  async function joue(depuisDebut = false) {
    const n = ++jeton, t0 = performance.now(), hote = document.createElement('div');
    const depart = depuisDebut || !lecteur ? 0 : lecteur.temps;
    let neuf;
    try { neuf = await monterManim(hote, zone.value, { sombre, depart, auto: false, surFaute: enFaute }); } catch (e) { if (n === jeton) enFaute(e); return; }
    if (n !== jeton || !dlg.isConnected) { neuf.ferme(); return; }
    const lisait = !lecteur || lecteur.joue || depuisDebut;
    lecteur?.ferme();
    lecteur = neuf;
    q('.atm-scene').replaceChildren(hote);
    faute = 0;
    const { type, duree, etapes, objets } = neuf.film, nb = (n, x) => `${n} ${x}${n > 1 ? 's' : ''}`;
    dis([TYPES[type].nom, type === 'animation' ? `${duree.toFixed(1).replace('.', ',')} s, ${nb(etapes.length, 'étape')}` : TYPES[type].dit, nb(objets, 'objet'), `lue en ${Math.round(performance.now() - t0)} ms`].join(' · '));
    permets(neuf.film);
    avis.textContent = neuf.film.avis.map((a) => `Ligne ${a.ligne} : ${a.message}`).join(' ');
    peins();
    if (lisait && !matchMedia('(prefers-reduced-motion: reduce)').matches) neuf.lis();
  }
  async function prends(s, code) {
    try { await codeDe(s); } catch (e) { dis(`${s.titre} : ${e.message}`, true); return; }
    choix = s;
    zone.value = code ?? s.code;
    if (!altEcrit) alt.value = /^\s*#!\s*description\s*\{(.*)\}\s*$/m.exec(zone.value)?.[1] || ''; // la description écrite en tête de la scène
    dlg.querySelectorAll('.atl-carte').forEach((b) => (tout[b.dataset.n] === s ? b.setAttribute('aria-current', 'true') : b.removeAttribute('aria-current')));
    q('.atl-zone').scrollTop = 0;
    peins();
    return joue(true);
  }
  function trie() {
    const type = q('.atl-type-choix').value;
    dlg.querySelectorAll('.atl-cartes').forEach((g) => { for (const b of g.children) b.hidden = !!type && tout[b.dataset.n].genre !== type; g.hidden = g.previousElementSibling.hidden = [...g.children].every((b) => b.hidden); });
  }
  function enregistre() {
    if (!lecteur || valider.disabled) return;
    const val = JSON.stringify(sceneAEnregistrer(choix, zone.value, alt.value.trim(), lecteur.film));
    garde.ecris(cle, null);
    dlg.close();
    o.surEnvoi?.();
    if (o.mode === 'modifie' || o.ptr === '/accueil/figure') o.envoie('studio-xp-set', { ptr: o.ptr, fmt: 'merge', val, rr: '1' });
    else o.envoie('studio-xp-arr', { ptr: o.ptr, op: 'add', idx: '0', tpl: o.tpl, val });
  }
  dlg.addEventListener('close', () => { clearTimeout(delai); jeton++; lecteur?.ferme(); mesure.disconnect(); dlg.remove(); if (retour?.isConnected) retour.focus({ preventScroll: true }); });
  dlg.addEventListener('keydown', (e) => { if (dansFiche && (e.ctrlKey || e.metaKey) && e.key === 'Enter') { e.preventDefault(); clearTimeout(delai); joue().then(enregistre); } e.stopPropagation(); }); // les raccourcis du Studio n'agissent pas derrière la fenêtre
  zone.addEventListener('input', () => { peins(); garde.ecris(cle, { id: choix.id, depart: choix.code, code: zone.value }); valider.disabled = true; clearTimeout(delai); delai = setTimeout(joue, 250); });
  zone.addEventListener('keydown', (e) => {
    const ecris = (t) => { e.preventDefault(); if (!document.execCommand('insertText', false, t)) { zone.setRangeText(t, zone.selectionStart, zone.selectionEnd, 'end'); zone.dispatchEvent(new Event('input')); } };
    if (e.key === 'Enter' && !e.ctrlKey && !e.metaKey && !e.shiftKey) { const l = zone.value.slice(0, zone.selectionStart).split('\n').pop(); ecris(`\n${/^\s*/.exec(l)[0]}${/:\s*$/.test(l) ? '    ' : ''}`); }
    if (e.key === 'Tab' && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey) ecris('    ');
    if (e.key === 'Escape') { e.preventDefault(); etat.tabIndex = -1; etat.focus(); } // quitte le champ ; une seconde fois ferme
  });
  dlg.addEventListener('change', (e) => {
    if (e.target.dataset.a === 'sombre') { sombre = e.target.checked; joue(); }
    if (e.target.matches('.atl-type-choix')) trie();
  });
  dlg.addEventListener('click', async (e) => {
    const c = e.target.closest('.atl-carte');
    if (c) { prends(tout[c.dataset.n]); garde.ecris(cle, null); return; }
    const b = e.target.closest('button[data-a]');
    if (!b) return;
    if (b.dataset.a === 'ferme') dlg.close();
    else if (b.dataset.a === 'valider') enregistre();
    else if (b.dataset.a === 'retablir') { zone.focus(); zone.select(); if (!document.execCommand('insertText', false, choix.code)) prends(choix); }
    else if (b.dataset.a === 'py') telecharge(`${choix.id}.py`, new Blob([zone.value], { type: 'text/x-python;charset=utf-8' }));
    else if (b.dataset.a === 'svg' && lecteur) telecharge(`${choix.id}.svg`, new Blob([lecteur.film.svg(lecteur.temps)], { type: 'image/svg+xml' }));
    else if (b.dataset.a === 'video' && lecteur) {
      const deux = dlg.querySelectorAll('[data-a="video"]');
      deux.forEach((x) => { x.disabled = true; });
      dis('Enregistrement de la vidéo…');
      try {
        const { fichier, largeur: l, hauteur: h } = await lecteur.video({ largeur: +b.dataset.l, surAvance: (p) => dis(`Enregistrement de la vidéo : ${Math.round(100 * p)} %`) });
        telecharge(`${choix.id}.${fichier.type.includes('mp4') ? 'mp4' : 'webm'}`, fichier);
        dis(`Vidéo enregistrée : ${l} × ${h}, ${(fichier.size / 1e6).toFixed(1).replace('.', ',')} Mo.`);
      } catch (x) { dis(x.message, true); }
      deux.forEach((x) => { x.disabled = false; });
    }
  });
  let largeur = 0;
  const mesure = new ResizeObserver(([e]) => { if (e.contentRect.width !== largeur) { largeur = e.contentRect.width; peins(); } });
  mesure.observe(q('.atl-zone'));
  dlg.showModal();
  try { await chargerManim(new URL(wasm, document.baseURI).href); } catch (e) { console.warn('[manim]', e); dis('Le moteur Manim n’a pas pu être chargé. Vérifiez la connexion, puis rouvrez la fenêtre.', true); return dlg; }
  if (!dlg.isConnected) return dlg;
  const v = garde.lis(cle);
  if (liees) { // la figure de la fiche, ou celle du chapitre que l'on regarde
    const f = o.code?.trim() ? { type: 'fiche', id: o.ref || 'scene', titre: 'Scène de la fiche', code: o.code } : tout.find((x) => x.type === 'chapitre' && x.id === o.ref) || { type: 'fiche', id: 'scene', titre: `Scène « ${o.ref} »`, url: `figures/${o.ref}.py` };
    let depart;
    try { depart = await codeDe(f); } catch { /* prends() le dira */ }
    const reprise = v?.code && v.depart === depart && v.code !== depart;
    await prends(f, reprise ? v.code : undefined);
    if (reprise) q('.atl-note').textContent = 'Votre brouillon est repris. « Rétablir » revient au code de départ.';
  } else {
    const s = tout.find((x) => x.id === v?.id && x.type === 'modele');
    await prends(s || choix, s ? v.code : undefined);
  }
  // Vignettes : une image de chaque scène, et son type.
  for (const b of dlg.querySelectorAll('.atl-carte')) {
    const x = tout[b.dataset.n], mini = b.querySelector('.atl-mini');
    try {
      const f = await ouvrirManim(await codeDe(x));
      x.genre = f.type;
      b.querySelector('.atl-type').textContent = TYPES[f.type].nom;
      mini.innerHTML = f.svg(x.vue ?? f.duree, 240).replace('<svg ', '<svg style="width:100%;height:auto" ');
      f.ferme();
    } catch { mini.textContent = 'indisponible'; }
    if (!dlg.isConnected) break;
  }
  if (dlg.isConnected && q('.atl-type-choix').value) trie();
  return dlg;
}
