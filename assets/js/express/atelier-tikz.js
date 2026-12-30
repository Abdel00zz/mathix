/* ==========================================================================
   Atelier du Studio : une fenêtre pour choisir une figure, lire et écrire
   son code, la voir vivre comme chez l'élève, puis l'enregistrer dans la fiche.
   Deux langages : Rasm (rasm.js), compilé en TikZ à chaque frappe, et TikZ lui-même.

   Chargé à la demande par wasm-host.js (bouton `data-atelier`). Rien n'est écrit
   dans la fiche avant le bouton principal ; fermer garde un brouillon.
   ========================================================================== */
import { monterFigure, brancherFormules, commentaires, valeursEtape } from './tikz-kit.js';
import { verifie } from './tikz-verif.js';
import { alleger } from './tikz-clarte.js';
import { preparerMaths } from './maths.js';
import { MODELES, BLOCS, AIDE, aEnregistrer, enMedia } from './atelier-modeles.js';
import { chargerRasm, compile, correction, emballe, programmeDe, tikzDe, vocabulaire } from './rasm.js';
import { AIDE_RASM, BLOCS_RASM, NEUF, assistant, coloreRasm } from './atelier-rasm.js';
import { MODELES_RASM } from './rasm-modeles.js';
import { ouvrirLaboratoire } from './atelier-mixte.js';
import { TYPES, choixDeType, typeTikz } from './types.js';

const ech = (s) => String(s).replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const absolu = (u) => new URL(u, document.baseURI).href;
const CROIX = '<svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" aria-hidden="true"><path d="M18 6L6 18M6 6l12 12"/></svg>';

/* ---------- bibliothèque : moteur, galerie, codes du chapitre ---------- */
let moteur = null;
function charge(url) {
  const src = absolu(url);
  moteur ??= Promise.all([
    import(/* @vite-ignore */ src),
    import(/* @vite-ignore */ src.replace('mathix-tikz.js', 'exemples.js')),
    chargerRasm(src.replace('mathix-tikz.js', 'rasm.wasm')).catch((e) => console.warn('[atelier]', e)), // sans lui, TikZ reste utilisable
    preparerMaths('\\qty', src), // l'auteur peut écrire toutes les commandes dès l'ouverture
    document.getElementById('xp-tikz-css') ? null : new Promise((ok) => {
      const l = Object.assign(document.createElement('link'), { id: 'xp-tikz-css', rel: 'stylesheet', href: src.replace('mathix-tikz.js', 'mathix-tikz.css') });
      l.onload = l.onerror = ok;
      document.head.prepend(l);
    }),
  ]).then(async ([MT, { EXEMPLES }]) => { await Promise.all([MT.chargerCoeur(src.replace('mathix-tikz.js', 'figure_engine.wasm')), MT.chargerCalcul(src.replace('mathix-tikz.js', 'calcul.wasm')).catch((e) => console.warn('[atelier]', e))]); return { MT, EXEMPLES }; }).catch((e) => { moteur = null; throw e; });
  return moteur;
}
async function lisFichier(url) {
  const r = await fetch(absolu(url));
  if (!r.ok || /text\/html/.test(r.headers.get('content-type') || '')) throw new Error(`fichier introuvable (${r.status})`);
  return (await r.text()).trimEnd();
}

/* ---------- brouillons : une fermeture ne perd pas le travail ---------- */
const brouillon = {
  lis(c) { try { return JSON.parse(sessionStorage.getItem(`mathix:atelier:${c}`)); } catch { return null; } },
  ecris(c, v) { try { if (v) sessionStorage.setItem(`mathix:atelier:${c}`, JSON.stringify(v)); else sessionStorage.removeItem(`mathix:atelier:${c}`); } catch { /* stockage indisponible */ } },
};

/* ---------- coloration ---------- */
function colore(l) {
  const d = /^(\s*%!?\s*)([A-Za-zéè]+)(.*)$/.exec(l);
  if (d && (/!/.test(d[1]) || /^(?:suivre|guide|aimant|trou|etape|bilan)$/.test(d[2]))) return `<span class="dir">${d[1]}<b>${d[2]}</b>${ech(d[3])}</span>`;
  return l.replace(/(^|[^\\])(%.*)$|(\\[A-Za-z]+|\\.)|(\d+(?:\.\d+)?)|[&<>]/g, (m, a, c, k, n) => (c ? `${ech(a)}<span class="com">${ech(c)}</span>` : k ? `<span class="cmd">${ech(k)}</span>` : n ? `<span class="num">${n}</span>` : ech(m)));
}

async function copie(b, t) {
  let ok = true;
  try { await navigator.clipboard.writeText(t); } catch { ok = false; }
  b.dataset.nom ??= b.textContent;
  b.textContent = ok ? 'Copié' : 'Copie refusée';
  clearTimeout(b._t);
  b._t = setTimeout(() => { b.textContent = b.dataset.nom; }, 1500);
}
function telecharge(nom, t) {
  const a = Object.assign(document.createElement('a'), { href: URL.createObjectURL(new Blob([t], { type: 'text/plain;charset=utf-8' })), download: nom });
  a.click();
  setTimeout(() => URL.revokeObjectURL(a.href), 2000);
}

const HTML = `
<header class="modal__header"><div><h2 class="modal__title" id="atl-t">Atelier des figures</h2><p class="atl-sous"></p></div>
  <button type="button" class="ib close-x" data-a="ferme" aria-label="Fermer">${CROIX}</button></header>
<div class="atl-corps">
  <nav class="atl-biblio" aria-label="Figures">
    <button type="button" class="btn sm" data-a="manim">Scènes Manim</button>
    <button type="button" class="btn sm" data-a="mixte">Essayer TikZ + Manim</button>
    <input type="search" class="atl-cherche" placeholder="Chercher une figure…" aria-label="Chercher une figure" />
    ${choixDeType()}
    <div class="atl-liste"></div>
  </nav>
  <section class="atl-code" aria-label="Code de la figure">
    <div class="atl-outils"><div class="st-seg atl-langue" role="group" aria-label="Langage"><button type="button" class="st-seg__b" data-langue="rasm">Rasm</button><button type="button" class="st-seg__b" data-langue="tikz">TikZ</button></div><select class="atl-blocs" aria-label="Ajouter un élément"></select><button type="button" class="btn sm" data-a="ouvrir" title="Fichier .tikz ou .tex">Ouvrir…</button><input type="file" class="atl-fichier" accept=".tikz,.tex,.txt" hidden /><button type="button" class="btn sm" data-a="retablir" hidden>Rétablir</button><button type="button" class="btn sm" data-a="copier">Copier le code</button></div>
    <div class="atl-zone"><pre class="atl-ecran" aria-hidden="true"></pre><textarea class="atl-texte" spellcheck="false" autocapitalize="off" autocomplete="off" autocorrect="off" aria-label="Code de la figure" aria-describedby="atl-etat"></textarea></div>
    <div class="atl-idees" role="group" aria-label="Propositions" hidden></div>
    <div class="atl-etat" id="atl-etat" role="status"></div>
    <ul class="atl-rapport" aria-label="À corriger" hidden></ul>
  </section>
  <section class="atl-vue" aria-label="Aperçu et export">
    <div class="atl-outils"><div class="st-seg" role="tablist" aria-label="Panneau">
      <button type="button" role="tab" class="st-seg__b" data-onglet="apercu">Aperçu</button><button type="button" role="tab" class="st-seg__b" data-onglet="latex">LaTeX</button><button type="button" role="tab" class="st-seg__b" data-onglet="aide">Commandes</button></div></div>
    <div class="atl-panneau" data-panneau="apercu">
      <div class="atl-reglages"><label><input type="checkbox" data-a="tel" /> Largeur téléphone</label><label><input type="checkbox" data-a="nuit" /> Thème sombre</label><label class="atl-natives" hidden title="Les couleurs exactes du code, au lieu de celles de l’application"><input type="checkbox" data-a="natives" /> Couleurs de LaTeX</label><label class="atl-trous" hidden><input type="checkbox" data-a="trous" /> Trous trouvés</label><span class="atl-gestes"><button type="button" class="btn sm" data-a="cadrer" hidden title="Écrit la fenêtre du dessin : la page garde sa place avant l’arrivée de la figure">Fixer le cadre</button><button type="button" class="btn sm" data-a="tester">Tester tous les réglages</button></span></div>
      <div class="atl-scene"></div>
      <p class="st-xp-hint atl-apres" hidden>L’élève voit les valeurs sous la figure après son premier geste.</p>
    </div>
    <div class="atl-panneau" data-panneau="latex" hidden>
      <p class="st-xp-hint">Le même dessin, dans son état actuel, prêt à compiler.</p>
      <div class="atl-outils"><button type="button" class="btn sm" data-a="copier-tex">Copier</button><button type="button" class="btn sm" data-a="tex">Fichier .tex</button><button type="button" class="btn sm" data-a="tikz">Fichier .tikz</button></div>
      <pre class="atl-tex" tabindex="0"></pre>
    </div>
    <div class="atl-panneau atl-aide" data-panneau="aide" hidden></div>
  </section>
</div>
<footer class="modal__footer"><label class="atl-alt">Texte alternatif<input type="text" placeholder="Ce que montre la figure" /></label><span class="atl-note"></span><button type="button" class="btn" data-a="ferme">Fermer</button><button type="button" class="btn primary" data-a="valider"></button></footer>`;

/* global __ATELIER_MANIM__, __MANIM_WASM__ */
const EDITEUR = __ATELIER_MANIM__; // une variable : esbuild ne cherche pas à inclure ce fichier
const ouvreScenes = async (o) => (await import(/* @vite-ignore */ EDITEUR)).ouvreManim(__MANIM_WASM__, o);

/**
 * o : { mode: 'insere' | 'modifie' | 'voir', sorte: 'tikz' | 'manim', ptr, tpl, ref, code, alt,
 *       sortie: 'media' (la figure va dans les médias d'un contenu, au rang `mi` ; `fichier` : l'URL de celle qu'on modifie),
 *       figures: [{ id, titre, url, src }], scenes: [{ id, titre, url }], moteur: url, tex(s) → HTML, envoie(action, data) }
 */
export async function ouvreAtelier(o) {
  if (o.sorte === 'manim') return ouvreScenes(o); // une scène a son propre éditeur
  document.getElementById('atelier-tikz')?.close();
  const retour = document.activeElement;
  const dlg = Object.assign(document.createElement('dialog'), { id: 'atelier-tikz', className: 'modal atl', innerHTML: HTML });
  dlg.setAttribute('aria-labelledby', 'atl-t');
  document.body.append(dlg);
  const q = (s) => dlg.querySelector(s), bouton = (a) => q(`[data-a="${a}"]`);
  const versMedia = o.sortie === 'media';
  const zone = q('.atl-texte'), rapport = q('.atl-rapport'), ecran = q('.atl-ecran'), etat = q('.atl-etat'), scene = q('.atl-scene'), alt = q('.atl-alt input');
  const valider = bouton('valider'), cle = `${o.mode}:${o.fiche || ''}:${versMedia ? `media:${o.mi ?? ''}:${o.fichier || ''}` : o.ptr || o.ref || ''}`;
  valider.textContent = versMedia ? (o.mode === 'modifie' ? 'Mettre à jour la figure' : 'Ajouter aux médias') : o.mode === 'modifie' ? 'Mettre à jour la fiche' : 'Insérer dans la fiche';
  valider.hidden = o.mode === 'voir';
  q('.atl-alt').hidden = o.mode === 'voir';
  q('.atl-sous').textContent = { insere: 'Choisissez une figure ou écrivez la vôtre, puis insérez-la.', modifie: versMedia ? 'Le code change ici ; le contenu, au moment de le mettre à jour.' : 'Le code change ici ; la fiche, au moment de la mettre à jour.', voir: 'Aperçu et code d’une figure du chapitre.' }[o.mode];
  alt.value = o.alt || '';

  let MT, EXEMPLES, source = null, boite = null, faux = new Set(), delai = 0, onglet = 'apercu', valide = false, garder = true, langue = 'tikz', compilee = null, initial = { langue: 'tikz', texte: '' }, V = null, jeton = 0, io = null, taille = null, premiere = null, altEcrit = false;
  const depart = { code: '', alt: alt.value };
  const tex = (s) => o.tex(s);
  const prepare = () => brancherFormules(MT, tex);
  const textes = { rasm: '', tikz: '' }; // un langage à la fois ; l'autre garde son texte
  /** La figure telle que la fiche l'enregistre : du TikZ, et le programme Rasm s'il y en a un. */
  const complet = () => (langue === 'rasm' ? emballe(zone.value, compilee?.tikz || '') : zone.value);
  const touche = () => langue !== initial.langue || zone.value !== initial.texte;

  /* ---------- fermeture ---------- */
  const modifie = () => !!source && (zone.value !== depart.code || alt.value !== depart.alt);
  dlg.addEventListener('close', () => {
    clearTimeout(delai);
    io?.disconnect();
    taille?.disconnect();
    boite?._fig?.destroy();
    if (o.mode !== 'voir' && source) brouillon.ecris(cle, garder && modifie() ? { source: { type: source.type, id: source.id }, depart: depart.code, code: complet(), alt: alt.value } : null);
    dlg.remove();
    if (retour?.isConnected) retour.focus({ preventScroll: true });
  });
  // Les raccourcis du Studio (annuler, publier…) ne doivent pas agir derrière la fenêtre.
  dlg.addEventListener('keydown', (e) => {
    if ((e.ctrlKey || e.metaKey) && e.key === 'Enter') { e.preventDefault(); if (!valider.hidden && !valider.disabled) enregistre(); }
    e.stopPropagation();
  });
  dlg.showModal();
  etat.textContent = 'Chargement du moteur…';

  try { ({ MT, EXEMPLES } = await charge(o.moteur)); } catch (e) {
    console.warn('[atelier]', e);
    etat.classList.add('faux');
    etat.textContent = 'Le moteur TikZ n’a pas pu être chargé. Vérifiez la connexion, puis rouvrez l’atelier.';
    valider.disabled = true;
    bouton('ferme').addEventListener('click', () => dlg.close());
    return;
  }
  if (!dlg.isConnected) return;
  prepare();

  /* ---------- catalogue ---------- */
  try { V = vocabulaire(); } catch { q('.atl-langue').hidden = true; } // compilateur non chargé
  const groupes = [
    ['Figures du chapitre', o.figures.map((f) => ({ type: 'chapitre', id: f.id, titre: f.titre || f.id, url: f.url, src: f.src }))],
    ['Modèles Rasm', V ? MODELES_RASM.map((m) => ({ type: 'rasm', ...m })) : []],
    ['Modèles TikZ', MODELES.map((m) => ({ type: 'modele', ...m }))],
    ...[...new Set(EXEMPLES.map((e) => e.groupe))].map((g) => [`Galerie · ${g}`, EXEMPLES.filter((e) => e.groupe === g).map((e) => ({ type: 'galerie', id: e.id, titre: e.titre, code: e.code }))]),
  ].filter(([, l]) => l.length);
  const tout = groupes.flatMap(([, l]) => l);
  const codeDe = async (f) => (f.code ??= f.programme ? emballe(f.programme, compile(f.programme).tikz) : await lisFichier(f.url));
  q('.atl-liste').innerHTML = groupes.map(([g, l]) => `<h3>${ech(g)}</h3><div class="atl-cartes">${l.map((f) => `<button type="button" class="atl-carte" data-n="${tout.indexOf(f)}" title="${ech(f.titre)}"><span class="atl-mini" inert></span><span class="atl-nom">${MT.ecritTexte(f.titre)}</span><small class="atl-type"></small></button>`).join('')}</div>`).join('');

  /** Le type d'une figure se lit dans son code : connu tout de suite pour un modèle, à la première lecture pour un fichier. */
  function classe(f) {
    if (!f.genre && f.code !== undefined) try { f.genre = typeTikz(MT.directives(f.code), commentaires(f.code)); } catch { f.genre = 'figure'; }
    if (f.genre) q(`.atl-carte[data-n="${tout.indexOf(f)}"] .atl-type`).textContent = TYPES[f.genre].nom;
    return f.genre;
  }
  for (const f of tout) { if (f.programme) try { f.code = emballe(f.programme, compile(f.programme).tikz); } catch { /* la vignette le dira */ } classe(f); }

  /* Vignettes : dessinées une à une quand elles arrivent à l'écran, puis figées. */
  const file = [];
  let occupe = false;
  async function vignettes() {
    if (occupe) return;
    occupe = true;
    while (file.length && dlg.isConnected) {
      const b = file.shift(), mini = b.querySelector('.atl-mini');
      try {
        const code = await codeDe(tout[b.dataset.n]);
        classe(tout[b.dataset.n]);
        prepare();
        const grand = document.createElement('div');
        grand.className = 'atl-grand';
        mini.replaceChildren(grand);
        const f = new MT.Figure(grand, { code, theme: 'clair', couleurs: MT.CLAIR, fixe: true, variables: Object.fromEntries(commentaires(code).trou.map((t) => [t.n, 0]).concat(Object.entries(valeursEtape(commentaires(code).etape.at(-1))))), police: 15, hauteurMax: 170 });
        await new Promise((ok) => setTimeout(ok, 30));
        const dessin = grand.querySelector('.mt-figure')?.cloneNode(true);
        const rate = !f.message.hidden;
        f.detruit();
        grand.replaceChildren(...(dessin && !rate ? [dessin] : []));
        if (rate) mini.textContent = 'à corriger';
      } catch { mini.textContent = 'indisponible'; }
    }
    occupe = false;
  }
  io = new IntersectionObserver((E) => { for (const e of E) if (e.isIntersecting) { io.unobserve(e.target); file.push(e.target); } vignettes(); }, { root: q('.atl-biblio'), rootMargin: '120px 0px' });
  dlg.querySelectorAll('.atl-carte').forEach((b) => io.observe(b));

  /* ---------- éditeur ---------- */
  function peins() {
    ecran.innerHTML = zone.value.split('\n').map((l, i) => `<span class="ln${faux.has(i + 1) ? ' faux' : ''}" data-n="${i + 1}">${(langue === 'rasm' ? coloreRasm(l, V, compilee?.avis.filter((a) => a.ligne === i + 1)) : colore(l)) || '\u200b'}</span>`).join('');
    zone.style.height = 'auto';
    zone.style.height = `${Math.max(ecran.offsetHeight, zone.scrollHeight)}px`;
  }
  // Insère sans perdre l'annulation du navigateur.
  function ecris(t) {
    zone.focus();
    if (!document.execCommand('insertText', false, t)) { zone.setRangeText(t, zone.selectionStart, zone.selectionEnd, 'end'); zone.dispatchEvent(new Event('input')); }
  }
  const dis = (t, faux = false) => { etat.textContent = t; etat.classList.toggle('faux', faux); };
  const nb = (n, s) => `${n} ${s}${n > 1 ? 's' : ''}`;

  /** Étiquettes coupées par le cadre : l'élève ne les lirait pas en entier. */
  function coupees() {
    const c = boite?.querySelector('.stage')?.getBoundingClientRect();
    if (!c?.width) return [];
    return [...boite.querySelectorAll('.mt-etiquettes>span')].filter((l) => {
      const r = l.getBoundingClientRect();
      return r.width && (r.left < c.left - 2 || r.right > c.right + 2 || r.top < c.top - 2 || r.bottom > c.bottom + 2);
    }).map((l) => l.querySelector('annotation')?.textContent || l.textContent);
  }
  function bilan(R, partiel) {
    const F = boite?._fig?.figure, hors = coupees(), D = R.D;
    if (F && !F.message.hidden) return dis(F.message.textContent, true);
    if (partiel) {
      dis(`${nb(R.fautes.length, 'ligne')} que le moteur ne lit pas ; le reste est dessiné.`, true);
      return etat.append(' ', Object.assign(document.createElement('button'), { type: 'button', className: 'btn sm', textContent: 'Garder la figure ainsi', title: 'Écrit « %! tolerant » : l’élève voit la figure sans ces lignes', onclick: () => regleDirective('tolerant', '') }));
    }
    if (R.fautes.length) return dis(`Figure acceptée sans ${nb(R.fautes.length, 'ligne')} (« %! tolerant »).`);
    if (hors.length) return dis(`Étiquette coupée par le cadre : ${hors.slice(0, 3).join(', ')}`, true);
    const avis = compilee?.avis[0];
    if (avis) return dis(`Figure correcte · conseil, ligne ${avis.ligne} : ${avis.texte} ${avis.aide}`);
    const lourd = alleger(R, R.code)[0], barrees = F?.lisibilite?.()?.barrees;
    const conseil = barrees ? `${nb(barrees, 'étiquette')} encore sur un trait` : lourd;
    if (conseil) return dis(`Figure correcte · conseil : ${conseil}`);
    const n = D.reglages.length + D.points.length + D.touches.length + D.tuiles.length + (D.rotation ? 1 : 0);
    return dis(`${TYPES[R.type].nom} · ${[R.C.etape?.length && nb(R.C.etape.length, 'étape'), n && nb(n, 'réglage')].filter(Boolean).join(', ') || TYPES[R.type].dit}${R.C.trou.length ? ` · ${nb(R.C.trou.length, 'trou')} de la fiche` : ''}`);
  }

  /** Ce que le moteur n'a pas lu, ligne par ligne, puis les options sans effet. Un clic mène à la ligne. */
  function ecrisRapport(R, partiel) {
    const L = partiel || R.D?.tolerant ? R.fautes : R.erreurs.slice(1);
    const lignes = L.slice(0, 12).map((f) => (f.ligne ? `<li><button type="button" class="atl-faute" data-ligne="${f.ligne}"><b>Ligne ${f.ligne}</b> ${ech(f.message)}</button></li>` : `<li>${ech(f.message)}</li>`));
    if (L.length > 12) lignes.push(`<li>et ${L.length - 12} autres</li>`);
    if (R.ignores.length) lignes.push(`<li>Sans effet ici : ${R.ignores.slice(0, 20).map((x) => `<code>${ech(x)}</code>`).join(' ')}</li>`);
    rapport.innerHTML = lignes.join('');
    rapport.hidden = !lignes.length;
  }
  function vaLigne(n) {
    const L = zone.value.split('\n'), p = L.slice(0, n - 1).join('\n').length + (n > 1 ? 1 : 0);
    zone.focus({ preventScroll: true });
    zone.setSelectionRange(p, p + (L[n - 1] || '').length);
    ecran.children[n - 1]?.scrollIntoView({ block: 'center' });
  }
  /** Écrit, remplace ou retire (`null`) une directive « %! nom valeur », sans perdre l'annulation. */
  function regleDirective(nom, valeur) {
    const L = zone.value.split('\n'), i = L.findIndex((l) => new RegExp(`^\\s*%!\\s*${nom}\\b`).test(l)), t = valeur === null ? '' : `%! ${nom}${valeur ? ` ${valeur}` : ''}`;
    const p = i < 0 ? 0 : L.slice(0, i).join('\n').length + (i ? 1 : 0);
    if (i < 0 && !t) return;
    zone.setSelectionRange(p, i < 0 ? 0 : p + L[i].length + (t ? 0 : 1));
    if (t) ecris(i < 0 ? `${t}\n` : t);
    else { zone.focus(); if (!document.execCommand('delete')) { zone.setRangeText(''); zone.dispatchEvent(new Event('input')); } }
  }
  /** La fenêtre du dessin tel qu'il est, étiquettes comprises. */
  function cadre() {
    const F = boite?._fig?.figure;
    if (!F?.k) return;
    const r = (x) => String(+x.toFixed(2)), { k, ox, oy, W, H } = F;
    regleDirective('vue', `${r(ox / k)}:${r((ox + W) / k)} ${r(-(oy + H) / k)}:${r(-oy / k)}`);
  }
  const LATEX = /\\(?:documentclass|usepackage|begin\{(?:document|tikzpicture|circuitikz|axis|scope)\}|(?:draw|fill|node|path|coordinate|tikzset|tikzmath)(?![A-Za-z]))/;
  /** Un code venu d'ailleurs (collé, déposé, ouvert) prend la place du texte, dans son langage. */
  function reprends(t, nom) {
    const lu = lis(t.replace(/\r\n?/g, '\n').trimEnd());
    if (lu.langue === 'tikz' && !LATEX.test(lu.texte) && !/^\s*%!/m.test(lu.texte)) { dis(`Aucune figure TikZ dans ${nom}.`, true); return; }
    if (lu.langue !== langue) { textes[langue] = zone.value; parle(lu.langue, lu.texte); peins(); dessine(); } else { zone.focus(); zone.select(); ecris(lu.texte); }
    if (!altEcrit) alt.value = /^%!\s*description\s*\{(.*)\}\s*$/m.exec(lu.texte)?.[1] || alt.value;
    q('.atl-zone').scrollTop = 0;
  }
  const ouvre = async (f) => { if (f) reprends(await f.text(), `« ${f.name} »`); };

  /** Remonte la figure ; les réglages déjà bougés gardent leur valeur si leur ligne n'a pas changé. */
  function dessine() {
    compilee = langue === 'rasm' ? compile(zone.value) : null;
    const code = compilee ? compilee.tikz : zone.value, grave = compilee?.avis.find((a) => a.grave);
    let R = grave ? { erreurs: [{ ligne: grave.ligne, message: `${grave.texte} ${grave.aide}` }], fautes: [], ignores: [], C: { trou: [] } } : verifie(MT, code);
    // Du TikZ avec des fautes se dessine quand même : chacune est située, le reste se voit.
    const strict = R.erreurs, essai = !compilee && strict.length ? verifie(MT, code, { tolerant: true }) : null, partiel = !!essai?.fautes.length && !essai.erreurs.length;
    if (partiel) R = essai;
    R.code = code;
    faux = new Set((compilee && !grave ? [] : [...R.erreurs, ...R.fautes]).map((f) => f.ligne));
    valide = !strict.length;
    valider.disabled = !valide;
    boite?.classList.toggle('perimee', !valide && !partiel);
    ecrisRapport(R, partiel);
    bouton('cadrer').hidden = langue !== 'tikz' || !R.D || !!R.D.vue || !(valide || partiel);
    q('.atl-natives').hidden = langue !== 'tikz' || !R.D;
    bouton('natives').checked = R.D?.couleurs === 'natives';
    peins();
    note();
    q('.atl-trous').hidden = !R.C.trou.length;
    if (!valide && !partiel) {
      dis(`${R.erreurs[0].ligne && faux.size ? `Ligne ${R.erreurs[0].ligne} : ` : ''}${R.erreurs[0].message}`, true);
      const c = grave && correction(zone.value, grave);
      if (c) etat.append(' ', Object.assign(document.createElement('button'), { type: 'button', className: 'btn sm', textContent: `Écrire « ${c[2]} »`, onclick: () => { zone.focus(); zone.setSelectionRange(c[0], c[1]); ecris(c[2]); } }));
      return;
    }
    const vieux = boite?._fig?.figure, garde = {};
    if (vieux?.D && boite.classList.contains('manipulee')) {
      const pareil = (a, b) => JSON.stringify(a) === JSON.stringify(b);
      for (const k of ['curseurs', 'choix', 'bascules', 'touches', 'tuiles']) for (const c of R.D[k]) if (vieux.D[k].some((x) => pareil(x, c))) garde[c.n] = vieux.variables[c.n];
      for (const p of R.D.points) if (vieux.D.points.some((x) => pareil(x, p))) garde[p.n] = vieux.points[p.n];
    }
    boite?._fig?.destroy();
    scene.innerHTML = '<div id="xp" class="atl-xp"><div class="fig n1"><div class="fig-box fig-vue" data-kind="tikz"><div class="stage"><div class="xp-tikz" role="img"></div></div><div class="pied"></div></div></div></div>';
    boite = scene.querySelector('.fig-box');
    q('.atl-apres').hidden = !R.D.affiche.length || R.D.simulation;
    const cible = boite.querySelector('.xp-tikz');
    cible.setAttribute('aria-label', alt.value || R.D.description || 'Figure');
    try { monterFigure(boite, cible, code, { MT, tex, fait: () => bouton('trous').checked, lectures: true, tolerant: partiel }); } catch (e) { console.warn('[atelier]', e); dis('Figure impossible à dessiner.', true); return; }
    if (Object.keys(garde).length) boite._fig.figure.regle(garde);
    const j = ++jeton;
    setTimeout(() => { if (j === jeton && dlg.isConnected) bilan(R, partiel); }, 120);
    if (onglet === 'latex') latex();
  }
  function note() {
    const n = q('.atl-note');
    if (o.mode === 'voir' || !source) { n.textContent = ''; return; }
    n.textContent = source.type === 'chapitre' && !touche() ? `Fichier du chapitre « ${source.id} »` : `Le code sera écrit dans ${versMedia ? 'le contenu' : 'la fiche'}`;
    bouton('retablir').hidden = !touche();
  }

  /** Un code enregistré : son langage et le texte que l'auteur avait sous les yeux. */
  const lis = (code) => { const p = V ? programmeDe(code) : null; return p === null ? { langue: 'tikz', texte: tikzDe(code) } : { langue: 'rasm', texte: p }; };
  /** Passe dans un langage avec ce texte : coloration, blocs et aide suivent. */
  function parle(l, texte) {
    langue = l;
    textes[l] = texte;
    zone.value = texte;
    dlg.querySelectorAll('[data-langue]').forEach((b) => { const s = b.dataset.langue === l; b.setAttribute('aria-pressed', String(s)); b.classList.toggle('is-on', s); });
    menus();
    idees.cache();
  }
  /** De Rasm à TikZ : le code compilé. De TikZ à Rasm : le programme d'où il vient, ou un nouveau. */
  function change(l) {
    if (l === langue) return;
    if (l === 'tikz' && !compilee?.juste && !textes.tikz) { dis('Corrigez d’abord le programme : le TikZ vient de lui.', true); return; }
    textes[langue] = zone.value;
    if (l === 'tikz') { if (compilee?.juste) textes.tikz = compilee.tikz; parle('tikz', textes.tikz); dessine(); return; }
    const suit = textes.rasm && tikzDe(compile(textes.rasm).tikz) === textes.tikz.trimEnd();
    parle('rasm', textes.rasm || NEUF);
    dessine();
    if (!suit) setTimeout(() => dis('Rasm ne relit pas le TikZ : voici un programme à part. Votre code TikZ reste sous « TikZ ».'), 200);
  }

  async function prends(f, code) {
    let c;
    try { c = await codeDe(f); } catch (e) { dis(`${f.titre} : ${e.message}`, true); return; }
    if (!dlg.isConnected) return;
    source = f;
    premiere ??= f;
    boite?._fig?.destroy();
    boite = null;
    const complete = code ?? c, lu = lis(complete);
    initial = lis(c);
    textes.rasm = '';
    textes.tikz = tikzDe(complete);
    parle(lu.langue, lu.texte);
    // Le texte alternatif suit la figure choisie, sauf si l'auteur l'a écrit lui-même.
    if (!altEcrit) alt.value = (f === premiere && o.alt) || /^%!\s*description\s*\{(.*)\}\s*$/m.exec(complete)?.[1] || (f.type === 'fiche' ? '' : f.titre);
    dlg.querySelectorAll('.atl-carte').forEach((b) => { if (tout[b.dataset.n] === f) b.setAttribute('aria-current', 'true'); else b.removeAttribute('aria-current'); });
    q('.atl-zone').scrollTop = 0;
    dessine();
  }

  function latex() {
    const F = boite?._fig?.figure;
    let t = '';
    try { t = valide && F ? F.latex({ document: true }) : ''; } catch (e) { console.warn('[atelier] latex', e); }
    q('.atl-tex').textContent = t || 'Corrigez d’abord le code : la figure ne se dessine pas.';
    for (const a of ['copier-tex', 'tex']) bouton(a).disabled = !t;
  }
  function montre(n) {
    onglet = n;
    dlg.querySelectorAll('[data-onglet]').forEach((b) => { const s = b.dataset.onglet === n; b.setAttribute('aria-selected', String(s)); b.tabIndex = s ? 0 : -1; b.classList.toggle('is-on', s); });
    dlg.querySelectorAll('[data-panneau]').forEach((p) => { p.hidden = p.dataset.panneau !== n; });
    if (n === 'latex') latex();
  }

  function enregistre() {
    clearTimeout(delai);
    dessine();
    if (!valide) { zone.focus(); return; }
    const code = touche() ? MT.scelle(complet()) : source.code, f = aEnregistrer(source, code, alt.value.trim());
    garder = false;
    if (versMedia) {
      const val = JSON.stringify(enMedia(source, f, code, MT.directives(code), commentaires(code), o.origine));
      dlg.close();
      o.envoie('studio-blk-media-tikz', { mi: o.mode === 'modifie' ? String(o.mi ?? '') : '', val });
      return;
    }
    const v = JSON.stringify(f);
    dlg.close();
    if (o.mode === 'modifie' || o.ptr === '/accueil/figure') o.envoie('studio-xp-set', { ptr: o.ptr, fmt: 'merge', val: v, rr: '1' });
    else o.envoie('studio-xp-arr', { ptr: o.ptr, op: 'add', idx: '0', tpl: o.tpl, val: v });
  }

  /* ---------- événements ---------- */
  const aide = (L) => L.map(([t, l]) => `<h3>${ech(t)}</h3><dl>${l.map(([a, b, ex]) => `<dt>${ex ? `<button type="button" class="atl-ex" data-ex="${ech(ex)}" title="Ajouter cet exemple"><code>${ech(a)}</code></button>` : `<code>${ech(a)}</code>`}</dt><dd>${ech(b)}</dd>`).join('')}</dl>`).join('');
  let blocs = [];
  function menus() {
    const r = langue === 'rasm';
    blocs = r ? BLOCS_RASM(V) : BLOCS.map((b) => [b[3] || (b[2] ? 'Dessin' : 'Réglages'), ...b]);
    const g = [...new Set(blocs.map((b) => b[0]))], o = (b) => `<option value="${blocs.indexOf(b)}">${ech(b[1])}</option>`;
    q('.atl-blocs').innerHTML = `<option value="">Ajouter…</option>${g.map((n) => { const l = blocs.filter((b) => b[0] === n).map(o).join(''); return n ? `<optgroup label="${ech(n)}">${l}</optgroup>` : l; }).join('')}`;
    q('.atl-aide').innerHTML = aide(r ? AIDE_RASM(V) : AIDE);
  }
  /** Ajoute des lignes sous celle du curseur, sans perdre l'annulation du navigateur. */
  function ajoute(t) {
    const fin = zone.value.indexOf('\n', zone.selectionEnd), p = fin < 0 ? zone.value.length : fin;
    zone.focus();
    zone.setSelectionRange(p, p);
    ecris(`${p && zone.value[p - 1] !== '\n' ? '\n' : ''}${t}`);
  }
  const idees = assistant({ zone, boite: q('.atl-idees'), ecris, actif: () => langue === 'rasm', vocabulaire: V });
  q('.atl-blocs').addEventListener('change', (e) => {
    const n0 = e.target.value;
    if (langue === 'rasm') { e.target.value = ''; if (blocs[n0]) ajoute(blocs[n0][2]); return; }
    const b = BLOCS[n0];
    e.target.value = '';
    if (!b) return;
    // Les réglages vont après la dernière commande d'en-tête ; un tracé, là où est le curseur.
    const L = zone.value.split('\n');
    let n = b[2] ? zone.value.slice(0, zone.selectionStart).split('\n').length : 0;
    if (!b[2]) L.forEach((l, i) => { if (/^\s*%/.test(l) && L.slice(0, i).every((x) => /^\s*(%|$)/.test(x))) n = i + 1; });
    const p = Math.min(zone.value.length, L.slice(0, n).join('\n').length + (n ? 1 : 0));
    zone.setSelectionRange(p, p);
    ecris(`${n >= L.length && zone.value ? '\n' : ''}${b[1]}${n >= L.length ? '' : '\n'}`);
  });
  alt.addEventListener('input', () => { altEcrit = alt.value.trim() !== ''; });
  zone.addEventListener('input', () => { peins(); clearTimeout(delai); delai = setTimeout(dessine, 220); idees.suit(); });
  for (const e of ['click', 'keyup']) zone.addEventListener(e, (x) => { if (e === 'click' || /^(?:Arrow|Home|End)/.test(x.key)) idees.suit(); });
  // Du LaTeX collé dans un programme Rasm : l'atelier passe de lui-même au TikZ.
  zone.addEventListener('paste', (e) => {
    const t = e.clipboardData?.getData('text/plain') || '';
    if (langue === 'rasm' && LATEX.test(t)) { e.preventDefault(); reprends(t, 'le texte collé'); setTimeout(() => dis('Du LaTeX a été collé : il est sous « TikZ ». Votre programme reste sous « Rasm ».'), 260); }
  });
  q('.atl-fichier').addEventListener('change', (e) => { ouvre(e.target.files[0]); e.target.value = ''; });
  q('.atl-code').addEventListener('dragover', (e) => { if ([...e.dataTransfer.types].includes('Files')) e.preventDefault(); });
  q('.atl-code').addEventListener('drop', (e) => { if (e.dataTransfer.files.length) { e.preventDefault(); ouvre(e.dataTransfer.files[0]); } });
  zone.addEventListener('keydown', (e) => {
    if (e.key === 'Tab' && !e.shiftKey && idees.accepte()) { e.preventDefault(); return; }
    if (e.key === 'Enter' && langue === 'rasm' && !e.ctrlKey && !e.metaKey && !e.shiftKey) { // garde le retrait, et l'ouvre après « : »
      const l = zone.value.slice(0, zone.selectionStart).split('\n').pop(), t = /^\s*/.exec(l)[0] + (/:\s*$/.test(l) ? '    ' : '');
      if (t) { e.preventDefault(); ecris(`\n${t}`); return; }
    }
    if (e.key === 'Tab' && !e.shiftKey && !e.ctrlKey && !e.metaKey && !e.altKey) { e.preventDefault(); ecris(langue === 'rasm' ? '    ' : '  '); }
    if (e.key === 'Escape') { e.preventDefault(); etat.tabIndex = -1; etat.focus(); } // quitte le champ ; une seconde fois ferme
  });
  let largeur = 0;
  taille = new ResizeObserver(([e]) => { if (e.contentRect.width !== largeur) { largeur = e.contentRect.width; peins(); } });
  taille.observe(q('.atl-zone'));
  function trie() {
    const net = (s) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase(), m = net(q('.atl-cherche').value.trim()), type = q('.atl-type-choix').value;
    dlg.querySelectorAll('.atl-cartes').forEach((g) => {
      let n = 0;
      for (const b of g.children) { const f = tout[b.dataset.n]; b.hidden = (!!m && !net(`${f.titre} ${f.id}`).includes(m)) || (!!type && f.genre !== type); n += !b.hidden; }
      g.hidden = g.previousElementSibling.hidden = !n;
    });
  }
  q('.atl-cherche').addEventListener('input', trie);
  q('.atl-type-choix').addEventListener('change', async () => {
    trie();
    await Promise.all(tout.filter((f) => !f.genre).map((f) => codeDe(f).then(() => classe(f), () => {}))); // les fichiers du chapitre pas encore lus
    if (dlg.isConnected) trie();
  });
  const onglets = q('[role="tablist"]');
  onglets.addEventListener('keydown', (e) => {
    const l = [...onglets.children], i = l.indexOf(document.activeElement), d = { ArrowRight: 1, ArrowLeft: -1 }[e.key];
    if (d && i >= 0) { e.preventDefault(); const b = l[(i + d + l.length) % l.length]; montre(b.dataset.onglet); b.focus(); }
  });
  dlg.addEventListener('change', (e) => {
    const a = e.target.dataset?.a;
    if (a === 'tel') { scene.classList.toggle('tel', e.target.checked); dessine(); }
    if (a === 'nuit') { scene.classList.toggle('nuit', e.target.checked); dessine(); }
    if (a === 'natives') regleDirective('couleurs', e.target.checked ? 'natives' : 'theme');
    if (a === 'trous') boite?._fig?.maj();
  });
  dlg.addEventListener('click', (e) => {
    const c = e.target.closest('.atl-carte');
    if (c) { prends(tout[c.dataset.n]); return; }
    const fl = e.target.closest('[data-ligne]');
    if (fl) { vaLigne(+fl.dataset.ligne); return; }
    const lg = e.target.closest('[data-langue]');
    if (lg) { change(lg.dataset.langue); return; }
    const ex = e.target.closest('[data-ex]');
    if (ex) { ajoute(ex.dataset.ex); return; }
    const t = e.target.closest('[data-onglet]');
    if (t) { montre(t.dataset.onglet); return; }
    const b = e.target.closest('button[data-a]');
    if (!b) return;
    const nom = (source?.id || 'figure').replace(/[^\w-]/g, '-');
    if (b.dataset.a === 'ferme') dlg.close();
    else if (b.dataset.a === 'manim') ouvreScenes({ ...o, sorte: 'manim', ref: undefined, code: undefined, surEnvoi: () => { garder = false; dlg.close(); } }).catch((x) => { console.warn('[manim]', x); dis('Les scènes Manim n’ont pas pu être chargées. Vérifiez la connexion.', true); });
    else if (b.dataset.a === 'mixte') ouvrirLaboratoire(MT, dlg);
    else if (b.dataset.a === 'valider') enregistre();
    else if (b.dataset.a === 'ouvrir') q('.atl-fichier').click();
    else if (b.dataset.a === 'cadrer') cadre();
    else if (b.dataset.a === 'copier') copie(b, zone.value);
    else if (b.dataset.a === 'copier-tex') copie(b, q('.atl-tex').textContent);
    else if (b.dataset.a === 'tex') telecharge(`${nom}.tex`, q('.atl-tex').textContent);
    else if (b.dataset.a === 'tikz') telecharge(`${nom}.tikz`, `${complet()}\n`);
    else if (b.dataset.a === 'retablir') { if (langue !== initial.langue) { parle(initial.langue, initial.texte); dessine(); } else { zone.focus(); zone.select(); ecris(initial.texte); } }
    else if (b.dataset.a === 'tester') {
      if (!valide) return;
      const R = verifie(MT, compilee ? compilee.tikz : zone.value, { complet: true, max: 1500 }), x = R.erreurs[0];
      if (x) { faux = new Set(compilee ? [] : [x.ligne]); peins(); dis(`${x.etat} : ${x.message}`, true); } else dis(`${nb(R.essais, 'état')} testé${R.essais > 1 ? 's' : ''}, aucune erreur`);
    }
  });

  /* ---------- ouverture ---------- */
  montre('apercu');
  const vieux = o.mode === 'voir' ? null : brouillon.lis(cle);
  const du = (s) => tout.find((f) => f.type === s?.type && f.id === s?.id);
  const fiche = { type: 'fiche', id: o.ref || 'figure', titre: versMedia ? 'Figure du contenu' : 'Figure de la fiche', ...(o.code || !o.fichier ? { code: o.code || '' } : { url: o.fichier }) };
  const chapitre = o.ref ? tout.find((f) => f.type === 'chapitre' && f.id === o.ref) : null;
  if (chapitre || o.code || (versMedia && o.fichier && o.mode === 'modifie')) await prends(chapitre || fiche, o.code || undefined);
  else await prends(tout.find((f) => f.type === (V && !versMedia ? 'rasm' : 'modele')));
  if (!source) await prends(tout.find((f) => f.type === 'modele')); // fichier illisible : on part d'un modèle
  if (!dlg.isConnected) return;
  Object.assign(depart, { code: zone.value, alt: alt.value });
  if (vieux && vieux.depart === depart.code) { // même figure qu'à la fermeture
    await prends(du(vieux.source) || source, vieux.code);
    alt.value = vieux.alt;
    altEcrit = true;
    setTimeout(() => dis('Votre brouillon est repris. « Rétablir » revient au code de départ.'), 200);
  }
  if (o.mode !== 'insere') dlg.querySelector('.atl-carte[aria-current]')?.scrollIntoView({ block: 'nearest' });
  document.fonts?.ready.then(peins);
  return dlg;
}
