/* La page d'une leçon : une colonne de chapitres, un texte qui se dévoile morceau par morceau, des figures à manipuler.
   Un morceau est fini quand ses trous sont remplis et que ses figures ont atteint leurs objectifs ; le suivant paraît alors.
   L'avancée reste dans ce navigateur (localStorage) ; rien ne part sur le réseau. */
import * as MT from '../../engines/tikz/src/index.js';

const cree = (t, c, p, x) => { const e = document.createElement(t); if (c) e.className = c; if (x !== undefined) e.innerHTML = x; p?.append(e); return e; };
const bouton = (c, p, x, f) => { const b = cree('button', c, p, x); b.type = 'button'; if (f) b.addEventListener('click', f); return b; };
const dessin = (d, w = 22) => `<svg viewBox="0 0 24 24" width="${w}" height="${w}" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="${d}"/></svg>`;
const calme = () => matchMedia('(prefers-reduced-motion:reduce)').matches;
const glisse = (e, bloc = 'start') => e.scrollIntoView({ behavior: calme() ? 'auto' : 'smooth', block: bloc });
/* Un ordre qui paraît tiré au hasard, mais toujours le même pour une question. */
const melange = (L, cle) => { let h = 7; for (const c of cle) h = (h * 31 + c.charCodeAt(0)) >>> 0; return L.map((x, i) => [Math.imul(h ^ (i * 2654435761), 2246822519) >>> 0, x]).sort((a, b) => a[0] - b[0]).map(q => q[1]); };

export async function demarre({ lecon, katex, coeur, calcul }) {
  MT.choisisKatex(katex);
  await Promise.all([MT.chargerCoeur(coeur).catch(() => {}), MT.chargerCalcul(calcul).catch(() => {}), ...['500 16px Jakarta', 'italic 500 16px Jakarta', '700 16px Jakarta', '800 16px Jakarta', '500 16px JakartaMaths', 'italic 500 16px JakartaMaths', '16px KaTeX_Main', '16px KaTeX_Math'].map(f => document.fonts.load(f).catch(() => {}))]);
  const page = document.getElementById('page'), CLE = `mathix-lecon-${lecon.id}`, N = lecon.chapitres.length;
  document.body.style.setProperty('--accent', lecon.accent[0]); document.body.style.setProperty('--accent2', lecon.accent[1]); document.body.style.setProperty('--accent3', lecon.accent[2]);
  let memoire = {}; try { memoire = JSON.parse(localStorage.getItem(CLE)) || {}; } catch { /* pas de mémoire : la leçon repart du début */ }
  const garde = () => { try { localStorage.setItem(CLE, JSON.stringify(memoire)); } catch { /* rangement fermé */ } };
  const etat = c => (memoire[c.id] ||= { vus: 1, faits: {} });
  const part = c => { const e = memoire[c.id]; return e ? Math.min(1, (e.fini ? c.morceaux.length : e.vus - 1) / c.morceaux.length) : 0; };
  let ici = 0, figs = {}, attentes = [], bulle = null;

  /* ---------- le cadre de la page ---------- */
  const cote = cree('aside', 'cote', page), voile = cree('div', 'voile', page), corps = cree('div', 'corps', page), haut = cree('header', 'haut', corps), fil = cree('article', 'fil', corps);
  const ouvreCote = oui => { document.body.classList.toggle('ouvert', oui); bMenu.setAttribute('aria-expanded', oui); };
  const bMenu = bouton('rond', haut, dessin('M4 7h16M4 12h16M4 17h10'), () => ouvreCote(!document.body.classList.contains('ouvert'))); bMenu.setAttribute('aria-label', 'Chapitres'); bMenu.setAttribute('aria-expanded', 'false');
  const hautTitre = cree('span', 'haut-titre', haut), jauge = cree('i', '', cree('span', 'jauge', haut));
  voile.addEventListener('click', () => ouvreCote(false));
  const enTete = cree('div', 'cote-tete', cote); cree('small', '', enTete, 'Leçon interactive'); cree('strong', '', enTete, lecon.titre);
  const art = cree('div', 'cote-art', enTete); art.setAttribute('aria-hidden', 'true'); new MT.Figure(art, { code: lecon.art, theme: 'clair', police: 12, fixe: true });
  const nav = cree('ol', '', cree('nav', '', cote)); nav.parentNode.setAttribute('aria-label', 'Chapitres');
  const pied = cree('div', 'cote-pied', cote);
  bouton('', pied, 'Tout afficher', () => { const c = lecon.chapitres[ici]; etat(c).vus = c.morceaux.length; garde(); ouvreCote(false); suite(true); });
  bouton('', pied, 'Recommencer le chapitre', () => { delete memoire[lecon.chapitres[ici].id]; garde(); ouvreCote(false); ouvre(ici); });
  const liens = lecon.chapitres.map((c, i) => { const b = bouton('', cree('li', '', nav), `<span class="anneau"><b>${i + 1}</b></span><span>${MT.ecritTexte(c.titre)}</span>`, () => { ouvreCote(false); ouvre(i); }); return b; });
  function avancee() {
    liens.forEach((b, i) => { const p = part(lecon.chapitres[i]); b.style.setProperty('--p', p); b.classList.toggle('fini', p >= 1); if (i === ici) b.setAttribute('aria-current', 'true'); else b.removeAttribute('aria-current'); });
    jauge.style.width = `${100 * part(lecon.chapitres[ici])}%`;
  }

  /* ---------- la bulle : réponses d'un trou, sens d'un mot ---------- */
  function ferme() { if (!bulle) return; bulle.e.remove(); bulle.de.classList.remove('ouverte'); bulle.de.setAttribute('aria-expanded', 'false'); bulle = null; }
  function bulleSur(de, c) {
    if (bulle?.de === de) { ferme(); return null; }
    ferme();
    const e = cree('div', `bulle ${c}`, document.body); bulle = { e, de }; de.classList.add('ouverte'); de.setAttribute('aria-expanded', 'true');
    return e;
  }
  function placeBulle() {
    if (!bulle) return; const { e, de } = bulle, r = de.getBoundingClientRect(), w = e.offsetWidth, m = 12;
    const x = Math.max(m, Math.min(document.documentElement.clientWidth - w - m, r.left + r.width / 2 - w / 2)), dessous = r.bottom + e.offsetHeight + 24 < innerHeight || r.top < e.offsetHeight + 24;
    e.style.left = `${x + scrollX}px`; e.style.top = `${(dessous ? r.bottom + 10 : r.top - e.offsetHeight - 10) + scrollY}px`; e.style.setProperty('--bec', `${r.left + r.width / 2 - x}px`); e.classList.toggle('dessus', !dessous);
  }
  addEventListener('pointerdown', e => { if (bulle && !bulle.e.contains(e.target) && !bulle.de.contains(e.target)) ferme(); });
  addEventListener('keydown', e => { if (e.key === 'Escape') { bulle?.de.focus(); ferme(); ouvreCote(false); } });
  addEventListener('resize', placeBulle);

  /* ---------- les figures ---------- */
  const quand = (nom, f) => { if (figs[nom]) f(figs[nom]); else attentes.push([nom, f]); };
  function figure(b, hote, m, seule) {
    const s = cree('figure', 'scene', hote); s.dataset.fig = b.nom;
    const f = new MT.Figure(s, { code: b.code, theme: 'clair', police: innerWidth < 600 ? 14.5 : 15.5, hauteurMax: b.haut || (seule ? 440 : 500) }); figs[b.nom] = f;
    f.sur('erreur', e => { s.dataset.err = e.message; }); if (f.scene?.ignores?.length) s.dataset.ign = f.scene.ignores.join();
    f.sur('mission', ({ reste }) => { if (!reste) atteint(m, `@${b.nom}`); });
    if (b.buts && etat(lecon.chapitres[ici]).faits[`${m.id}@${b.nom}`]) for (const q of f.missions) { q.ok = true; q.l.classList.add('mt-fait'); }
    attentes = attentes.filter(([n, g]) => { if (n === b.nom) g(f); return n !== b.nom; });
    return s;
  }

  /* ---------- le texte ---------- */
  /* Une phrase est une suite d'atomes. Certains restent collés : la ponctuation à ce qui la précède, « = » à son trou, un trou à la courte formule qui le suit. */
  const atomes = P => P.flatMap(z => (z.t !== 'texte' ? [z] : z.x.split(/(\$(?:\\.|[^$\\])*\$)/).filter(Boolean).map(x => ({ t: x[0] === '$' && x.length > 1 ? 'formule' : 'texte', x }))));
  const operateur = /(?:=|\+|-|\\times|\\approx|\\equiv|,|\()\s*\$$/, estTrou = z => z?.t === 'choix' || z?.t === 'nombre';
  function ecris(P, hote, m) {
    const A = []; // [atome, collé au précédent]
    for (const z of atomes(P)) {
      const a = A.at(-1)?.[0], b = A.at(-2)?.[0], blanc = a?.t === 'texte' && /^ ?$/.test(a.x);
      if (z.t === 'texte' && a && a.t !== 'texte') { const q = /^[.,;:!?)»\u00a0]+/.exec(z.x)?.[0]; if (q) { A.push([{ t: 'texte', x: q }, true]); if (q.length < z.x.length) A.push([{ t: 'texte', x: z.x.slice(q.length) }, false]); continue; } }
      const colle = estTrou(z) ? (blanc && b?.t === 'formule' && operateur.test(b.x)) || (a?.t === 'formule' && operateur.test(a.x)) || (a?.t === 'texte' && /\($/.test(a.x)) : z.t === 'formule' && blanc && estTrou(b) && z.x.length < 16;
      if (colle && blanc) A[A.length - 1] = [{ t: 'texte', x: '\u00a0' }, true];
      A.push([z, colle]);
    }
    A.forEach(([z, colle], i) => {
      const p = colle || A[i + 1]?.[1] ? (colle ? hote.lastElementChild : cree('span', 'colle', hote)) : hote;
      // Un signe au bord d'un trou garde l'espace d'une opération.
      if (z.t === 'texte' || z.t === 'formule') cree('span', '', p, MT.ecritTexte(z.t === 'formule' ? z.x.replace(/([+\-]|\\times)\s*\$$/, '$1{}$$').replace(/^\$\s*([+\-]|\\times)/, colle ? '$${}$1' : '$&') : z.x));
      else if (z.t === 'gras') cree('strong', '', p, MT.ecritTexte(z.x));
      else if (z.t === 'choix' || z.t === 'nombre') trou(z, p, m);
      else if (z.t === 'molette') molette(z, p);
      else if (z.t === 'pastille') pastille(z, p);
      else if (z.t === 'mot') { const b = bouton('mot', p, MT.ecritTexte(z.x), () => { const e = bulleSur(b, 'sens'); if (e) { cree('strong', '', e, MT.ecritTexte(z.x)); cree('p', '', e, MT.ecritTexte(z.def)); placeBulle(); } }); b.setAttribute('aria-expanded', 'false'); }
      else if (z.t === 'geste') bouton('geste', p, `${dessin('M8 5.5v13l11-6.5z', 16)}<span>${MT.ecritTexte(z.x)}</span>`, () => quand(z.fig, f => { f.touchee = true; f.anime(z.film); }));
      else if (z.t === 'vif') { const e = cree('output', 'vif', p); quand(z.fig, f => { let der; const maj = () => { const t = f.avecValeurs(z.x); if (t !== der) e.innerHTML = MT.ecritTexte((der = t)); }; maj(); f.sur('rendu', maj); }); }
    });
    largeurs.observe(hote);
    return hote;
  }
  // Une formule ou un groupe collé plus large que sa ligne redevient libre de passer à la ligne, après un signe.
  const largeurs = new ResizeObserver(L => { for (const { target: h } of L) {
    const st = getComputedStyle(h), large = h.clientWidth - parseFloat(st.paddingLeft) - parseFloat(st.paddingRight); if (!(large > 0) || h.closest('.table')) continue;
    const E = [...h.querySelectorAll('.colle, .katex')]; for (const e of E) e.classList.remove('libre');
    for (const e of E.filter(e => e.offsetWidth > large)) e.classList.add('libre');
  } });
  function pastille(z, p) {
    const b = bouton(`pastille ${z.c}`, p, MT.ecritTexte(z.x)); let t;
    const met = oui => { clearTimeout(t); b.classList.toggle('allume', oui); quand(z.fig, f => f.habille({ [z.n]: oui ? z.v : 0 })); };
    b.addEventListener('pointerenter', e => { if (e.pointerType === 'mouse') met(true); }); b.addEventListener('pointerleave', e => { if (e.pointerType === 'mouse') met(false); });
    b.addEventListener('focus', () => { if (b.matches(':focus-visible')) met(true); }); b.addEventListener('blur', () => met(false));
    b.addEventListener('click', () => { met(true); t = setTimeout(() => met(false), 2200); });
  }
  function molette(z, p) {
    const e = cree('span', 'molette', p), g = cree('i', '', e, '‹'), v = cree('b', '', e), d = cree('i', '', e, '›'); e.tabIndex = 0; e.setAttribute('role', 'spinbutton'); e.setAttribute('aria-valuemin', z.min); e.setAttribute('aria-valuemax', z.max); g.ariaHidden = d.ariaHidden = 'true';
    const lit = () => +figs[z.fig]?.V[z.n], dec = (String(z.pas).split('.')[1] || '').length;
    const pose = x => { const f = figs[z.fig]; if (!f) return; x = Math.max(z.min, Math.min(z.max, z.min + Math.round((x - z.min) / z.pas) * z.pas)); f.arrete(); if (Math.abs(x - lit()) > 1e-9) f.regle({ [z.n]: +x.toFixed(8) }); };
    quand(z.fig, f => { let der; const maj = () => { const x = lit(); if (x !== der) { der = x; v.textContent = x.toFixed(dec).replace('.', ','); e.setAttribute('aria-valuenow', x); } }; maj(); f.sur('rendu', maj); });
    let de = null, bouge = false;
    e.addEventListener('pointerdown', q => { de = { x: q.clientX, v: lit() }; bouge = false; e.setPointerCapture(q.pointerId); e.classList.add('tenue'); });
    e.addEventListener('pointermove', q => { if (!de) return; const dx = q.clientX - de.x; if (Math.abs(dx) > 4) bouge = true; if (bouge) pose(de.v + Math.round(dx / Math.max(3, Math.min(14, 260 / ((z.max - z.min) / z.pas)))) * z.pas); });
    e.addEventListener('pointerup', q => { if (de && !bouge) { const r = e.getBoundingClientRect(); pose(lit() + (q.clientX < r.left + r.width / 2 ? -z.pas : z.pas)); } de = null; e.classList.remove('tenue'); }); e.addEventListener('pointercancel', () => { de = null; e.classList.remove('tenue'); });
    e.addEventListener('keydown', q => { const s = { ArrowRight: 1, ArrowUp: 1, ArrowLeft: -1, ArrowDown: -1 }[q.key]; if (s) { q.preventDefault(); pose(lit() + s * z.pas); } });
  }
  function trou(z, p, m) {
    const c = lecon.chapitres[ici], pret = etat(c).faits[z.id], reponse = z.t === 'choix' ? z.juste : `$${MT.enLatex(z.attend)}$`;
    const e = cree('span', 'trou', p); e.z = z;
    const gagne = neuf => { e.className = `trou trouve${neuf ? ' neuf' : ''}`; e.innerHTML = MT.ecritTexte(reponse); ferme(); if (neuf) atteint(m, z.id.slice(m.id.length)); };
    e.gagne = () => { if (!e.classList.contains('trouve')) gagne(true); };
    if (pret) { gagne(false); return; }
    if (z.t === 'choix') {
      const b = bouton('', e, '?', () => {
        const q = bulleSur(b, 'choix'); if (!q) return; q.setAttribute('role', 'group'); q.setAttribute('aria-label', 'Réponses possibles');
        const L = cree('div', '', q), A = cree('p', 'avis', q); A.hidden = true; A.setAttribute('role', 'status');
        for (const r of melange([{ x: z.juste, ok: true }, ...z.faux], z.id)) {
          const o = bouton('', L, MT.ecritTexte(r.x), () => { if (r.ok) { gagne(true); return; } o.classList.add('faux'); o.disabled = true; A.hidden = !r.avis; A.innerHTML = MT.ecritTexte(r.avis || ''); placeBulle(); });
        }
        placeBulle(); if (b.matches(':focus-visible')) L.firstChild.focus();
      });
      b.setAttribute('aria-label', 'Choisir la réponse'); b.setAttribute('aria-expanded', 'false');
    } else {
      const i = cree('input', '', e); let essais = 0; i.type = 'text'; i.inputMode = 'decimal'; i.autocomplete = 'off'; i.placeholder = '?'; i.style.width = `${Math.max(2.6, 1.5 + 0.72 * z.attend.length)}em`; i.setAttribute('aria-label', 'Écrire la réponse');
      const juge = fin => {
        if (e.classList.contains('trouve')) return; // la case qui disparaît perd le focus : le navigateur annonce un dernier « change »
        const s = i.value.trim(); i.classList.remove('faux'); if (!s) return;
        const a = MT.avis({ n: 'K', attend: z.attend, vaut: [] }, s); if (a.juste) { gagne(true); return; }
        if (!fin) return; i.classList.add('faux'); if (++essais === 3) bouton('aide', e, 'voir', () => gagne(true));
      };
      i.addEventListener('input', () => juge(false)); i.addEventListener('change', () => juge(true)); i.addEventListener('keydown', q => { if (q.key === 'Enter') { q.preventDefault(); juge(true); } });
    }
  }

  /* ---------- les morceaux ---------- */
  const reste = m => { const F = etat(lecon.chapitres[ici]).faits; let n = 0, f = 0; for (let k = 1; k <= m.trous; k++) if (!F[`${m.id}-${k}`]) n++; for (const b of m.L) if (b.t === 'figure' && b.buts && !F[`${m.id}@${b.nom}`]) f++; return { n, f }; };
  function morceau(m) {
    const S = cree('section', `morceau ${m.forme}`); S.id = m.id; const T = m.forme === 'duo' ? cree('div', 'dit', S) : S;
    for (const b of m.L) {
      if (b.t === 'titre') cree('h2', '', T, MT.ecritTexte(b.x));
      else if (b.t === 'texte') ecris(b.P, cree('p', '', T), m);
      else if (b.t === 'liste') { const u = cree('ul', '', T); for (const l of b.L) ecris(l, cree('li', '', u), m); }
      else if (b.t === 'cadre') { const d = cree('div', 'cadre', T); cree('h3', '', d, MT.ecritTexte(b.titre)); for (const l of b.L) ecris(l, cree('p', '', d), m); }
      else if (b.t === 'table') { const t = cree('table', '', cree('div', 'table', T)); b.L.forEach((r, i) => { const q = cree('tr', '', t); for (const x of r) ecris(x, cree(i ? 'td' : 'th', '', q), m); }); }
      else if (b.t === 'figure') { const h = cree('div', 'cadre-fig', m.forme === 'duo' ? S : T); h.b = b; }
    }
    return S;
  }
  /* Une figure se construit une fois sa place dans la page connue. */
  const anime = (S, m) => { for (const h of S.querySelectorAll('.cadre-fig')) figure(h.b, h, m, m.forme === 'duo'); };

  function pose(m, neuf) {
    const S = morceau(m); if (neuf) S.classList.add('neuf'); fil.insertBefore(S, attente); anime(S, m); return S;
  }
  const attente = cree('div', 'attente');
  let phrases, passer, continuer, dernier = null;
  function monteAttente() { attente.replaceChildren(); continuer = bouton('suite', attente, 'Continuer', () => avance(true)); phrases = cree('p', '', attente); passer = bouton('passer', attente, 'Passer', () => avance(true)); }
  function majAttente() {
    const c = lecon.chapitres[ici], e = etat(c), m = c.morceaux[e.vus - 1], r = reste(m), fini = !r.n && !r.f;
    attente.hidden = !!e.fini; continuer.hidden = !fini; phrases.hidden = passer.hidden = fini;
    const L = []; if (r.n) L.push(r.n > 1 ? `${r.n} réponses à trouver` : 'une réponse à trouver'); if (r.f) L.push(r.f > 1 ? `${r.f} figures à manipuler` : 'la figure à manipuler');
    phrases.textContent = `Pour la suite : ${L.join(' et ')}.`;
  }
  /** Un but est atteint : trou « -2 », ou figure « @roue ». */
  function atteint(m, quoi) {
    const c = lecon.chapitres[ici], e = etat(c); if (e.faits[m.id + quoi]) return; e.faits[m.id + quoi] = 1; garde();
    if (c.morceaux[e.vus - 1] !== m || e.fini) return;
    const r = reste(m); if (!r.n && !r.f) avance(false); else majAttente();
  }
  function avance(defile) {
    const c = lecon.chapitres[ici], e = etat(c); if (e.fini) return;
    if (e.vus >= c.morceaux.length) { e.fini = 1; garde(); avancee(); majAttente(); const f = fin(); glisse(f, 'center'); fete(); return; }
    e.vus++; garde(); const S = pose(c.morceaux[e.vus - 1], true); avancee(); majAttente(); dernier = S;
    if (defile) glisse(S); else guette();
  }
  function suite(tout) {
    const c = lecon.chapitres[ici], e = etat(c); while (fil.querySelectorAll('.morceau').length < e.vus) pose(c.morceaux[fil.querySelectorAll('.morceau').length], false);
    if (tout && !e.fini) { e.fini = 1; garde(); fin(); } avancee(); majAttente();
  }
  /* « La suite » : une pastille en bas de l'écran quand le nouveau morceau est plus bas. */
  const appel = bouton('appel', document.body, `<span>La suite</span>${dessin('M6 10l6 6 6-6', 18)}`, () => { if (dernier) glisse(dernier); appel.classList.remove('vu'); });
  function guette() { appel.classList.toggle('vu', !!dernier && dernier.getBoundingClientRect().top > innerHeight - 90); }
  addEventListener('scroll', () => { if (appel.classList.contains('vu')) guette(); }, { passive: true });

  function fin() {
    fil.querySelector('.fin')?.remove(); const F = cree('div', 'fin', fil), s = lecon.chapitres[ici + 1];
    cree('h2', '', F, s ? 'Chapitre terminé' : 'Leçon terminée'); cree('p', '', F, s ? `La suite : ${MT.ecritTexte(s.titre)}.` : 'Vous pouvez revenir sur chaque chapitre quand vous voulez.');
    bouton('suite', F, s ? 'Chapitre suivant' : 'Revoir le premier chapitre', () => ouvre(s ? ici + 1 : 0)); return F;
  }
  function fete() {
    if (calme()) return; const F = cree('div', 'fete', document.body), T = ['var(--accent)', 'var(--accent2)', 'var(--accent3)', '#ffc145', '#ff5c9a'];
    for (let i = 0; i < 26; i++) { const a = (i / 26) * 2 * Math.PI, r = 7 + ((i * 7) % 9); cree('i', '', F).style.cssText = `--x:${(r * Math.cos(a)).toFixed(1)}rem;--y:${(r * Math.sin(a) - 2).toFixed(1)}rem;--r:${i * 47}deg;--c:${T[i % 5]};--b:${i % 3 ? '3px' : '50%'};--d:${(i % 5) * 0.03}s`; }
    setTimeout(() => F.remove(), 1500);
  }

  function ouvre(i) {
    ferme(); for (const n in figs) figs[n].detruit(); figs = {}; attentes = []; dernier = null; appel.classList.remove('vu'); fil.replaceChildren(attente); monteAttente();
    ici = i; const c = lecon.chapitres[i], e = etat(c); memoire.ici = i; garde(); hautTitre.innerHTML = MT.ecritTexte(c.titre);
    const T = cree('header', 'ouverture'); fil.insertBefore(T, attente); const t = cree('div', '', T);
    cree('small', '', t, `Chapitre ${i + 1} sur ${N}, environ ${c.duree} min`); const h = cree('h1', '', t, MT.ecritTexte(c.titre)); h.tabIndex = -1;
    if (c.couverture) { const a = cree('div', 'art', T); a.setAttribute('aria-hidden', 'true'); figs.couverture = new MT.Figure(a, { code: c.couverture.code, theme: 'clair', police: 13 }); }
    e.vus = Math.min(e.vus, c.morceaux.length); suite(false); if (e.fini) fin();
    scrollTo(0, 0); h.focus({ preventScroll: true });
  }
  const cible = /^#(\d+)$/.exec(location.hash); ouvre(Math.min(N - 1, cible ? cible[1] - 1 : memoire.ici || 0));
  /* Pour les essais : remplir, passer, lire l'état. */
  globalThis.lecon = { ouvre, avance: () => avance(false), get figs() { return figs; }, get etat() { return etat(lecon_.chapitres[ici]); }, tout: () => { etat(lecon_.chapitres[ici]).vus = lecon_.chapitres[ici].morceaux.length; suite(false); }, titres: lecon.chapitres.map(c => c.titre), chapitres: lecon.chapitres, ecrit: MT.ecritTexte };
  const lecon_ = lecon; document.body.dataset.pret = 1;
}
