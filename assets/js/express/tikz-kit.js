/* ==========================================================================
   Figures TikZ des fiches express : monte une figure mathix-tikz dans une boîte
   de la page et la relie à la fiche (lectures, trous trouvés, remise à zéro).

   Le code d'une figure est un texte TikZ (`figures/<id>.tikz`, ou le champ `code`
   de la figure). Les commandes `%!` sont celles de la bibliothèque. Cinq
   commentaires de plus, propres aux fiches, que LaTeX et la bibliothèque ignorent :

     % suivre b = x/1.22-2        glisser sur la figure règle le curseur b
     % guide M : Déplacez $M$.    phrase montrée quand on vise le point nommé M
     % aimant M : \p \q si \n     le point M saute en (\p,\q) quand \n est vrai
     % trou f : z_B-z_A           \f vaut 1 quand l'élève a trouvé ce trou, sinon 0
     % etape {On tourne.} : a=90  une étape : sa phrase, et les valeurs où la figure va en douceur

   Étapes : la figure s'ouvre sur la première ; l'élève avance quand il le veut. Une variable
   qui n'est pas un curseur naît à la première étape. Les valeurs s'ajoutent d'étape en étape,
   si bien qu'on peut revenir en arrière. Une barre `|` sépare deux temps joués l'un après l'autre
   (`u=1, v=1 ~cascade | k=2 ~rebond 0.8s`) ; à la première étape, ce qui la précède est l'état de départ. Les missions (`%! mission`) viennent après la dernière.

   Lecture : `%! affiche {$valeur$ \\ note}` donne une case : la valeur seule.
   La note aide l'auteur ; elle ne s'affiche pas. La valeur doit donc se nommer : `$d=2$`.
   Dans les textes, trois commandes de plus, à remplir avec \num :
     \val{\num[precision=6]{…}}   « = 1,5 », ou « ≈ 0,67 » si la valeur est arrondie
     \cx{\num{a}}{\num{b}}        a + bi bien écrit ; \cxp ajoute les parenthèses utiles
     \radian{\num{60}}            π/3 (angle entier, en degrés)
   ========================================================================== */
import { moderniser } from './maths.js';

/* ---------- commandes de texte ---------- */
const ARG = '\\{((?:[^{}]|\\{,\\})*)\\}';
const lis = (s) => parseFloat(String(s).replace('{,}', '.'));
const ecris = (v, n = 2) => { const t = String(+v.toFixed(n)); return (t === '-0' ? '0' : t).replace('.', '{,}'); };
const pgcd = (a, b) => (b ? pgcd(b, a % b) : a);

function complexe(a, b) {
  const x = ecris(lis(a)), v = lis(b), y = ecris(Math.abs(v));
  if (y === '0') return x;
  const im = `${y === '1' ? '' : y}i`, moins = v < 0;
  return x === '0' ? (moins ? '-' : '') + im : x + (moins ? '-' : '+') + im;
}
function radian(d) {
  const t = Math.round(lis(d));
  if (!t) return '0';
  const g = pgcd(Math.abs(t), 180), p = Math.abs(t) / g, q = 180 / g, h = `${p === 1 ? '' : p}\\pi`;
  return (t < 0 ? '-' : '') + (q === 1 ? h : `\\frac{${h}}{${q}}`);
}
/** Développe \val, \cx, \cxp et \radian dans une formule déjà chiffrée. */
export function developpe(s) {
  if (!/\\(?:val|cxp?|radian)\b/.test(s)) return s;
  return s
    .replace(new RegExp(`\\\\val\\s*${ARG}`, 'g'), (_, v) => { const x = lis(v); return (Math.abs(x - +x.toFixed(2)) < 2e-6 ? '=' : '\\approx ') + ecris(x); })
    .replace(new RegExp(`\\\\cxp\\s*${ARG}\\s*${ARG}`, 'g'), (_, a, b) => { const z = complexe(a, b); return /[+-]/.test(z) ? `(${z})` : z; })
    .replace(new RegExp(`\\\\cx\\s*${ARG}\\s*${ARG}`, 'g'), (_, a, b) => complexe(a, b))
    .replace(new RegExp(`\\\\radian\\s*${ARG}`, 'g'), (_, d) => radian(d));
}

/* ---------- commentaires propres aux fiches ---------- */
const valeurs = (t) => Object.fromEntries([...(t || '').matchAll(/\\?([A-Za-z]\w*)\s*=\s*(?:\(\s*(-?[\d.]+)\s*,\s*(-?[\d.]+)\s*\)|(-?[\d.]+))/g)].map((a) => [a[1], a[4] === undefined ? [+a[2], +a[3]] : +a[4]]));
export function commentaires(code) {
  const C = { suivre: [], guide: [], aimant: [], trou: [], etape: [], depart: {} };
  for (const l of String(code).split('\n')) {
    let m;
    if ((m = /^\s*%\s*suivre\s+\\?([A-Za-z]+)\s*=\s*([xy])\s*(?:\/\s*([\d.]+))?\s*([+-]\s*[\d.]+)?\s*$/.exec(l))) {
      C.suivre.push({ n: m[1], axe: m[2], k: +(m[3] || 1), d: +(m[4] || '0').replace(/\s/g, '') });
    } else if ((m = /^\s*%\s*guide\s+([^:]+?)\s*:\s*(.+)$/.exec(l))) C.guide.push({ noms: m[1].split(/\s+/), t: m[2].trim() });
    else if ((m = /^\s*%\s*aimant\s+([A-Za-z]\w*)\s*:\s*\\([A-Za-z]+)\s+\\([A-Za-z]+)\s+si\s+\\([A-Za-z]+)\s*$/.exec(l))) C.aimant.push({ p: m[1], x: m[2], y: m[3], si: m[4] });
    else if ((m = /^\s*%\s*trou\s+\\?([A-Za-z]+)\s*:\s*(.+)$/.exec(l))) C.trou.push({ n: m[1], rep: m[2].trim() });
    else if ((m = /^\s*%\s*(etape|bilan)\s+\{(.*)\}\s*(?::\s*([^{}]*))?$/.exec(l))) {
      // Le premier temps de la première étape est l'état de départ ; tout le reste est joué.
      const temps = (m[3] || '').split('|'), tete = C.etape.length ? '' : temps.shift();
      const v = { ...C.etape.at(-1)?.v, ...valeurs(tete), ...valeurs(temps.join('|')) };
      if (!C.etape.length) C.depart = valeurs(tete);
      C.etape.push({ t: m[2].trim(), v, jeu: temps.join('|').trim(), brut: m[3] || '', ...(m[1] === 'bilan' ? { bilan: true } : {}) });
    }
  }
  // Une variable qui n'apparaît qu'à une étape, et que rien d'autre ne déclare, part de 0.
  const pris = new Set([...String(code).matchAll(/^\s*%!\s*(?:curseur|bascule|choix|point|etat)\b([^\n]*)/gm)].flatMap((m) => [...m[1].matchAll(/([A-Za-z]\w*)\s*(?==|$)/g)].map((x) => x[1])));
  const zeros = Object.fromEntries(Object.entries(C.etape.at(-1)?.v || {}).filter(([n, x]) => !Array.isArray(x) && !pris.has(n)).map(([n]) => [n, 0]));
  C.depart = { ...zeros, ...C.depart };
  for (const e of C.etape) e.v = { ...zeros, ...e.v };
  return C;
}

const el = (t, c) => Object.assign(document.createElement(t), { className: c || '' });
const ICON_PAUSE = '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6.500v11M15 6.500v11"/></svg>';
const ICON_JOUER = '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M8.500 6v12l9.500-6z"/></svg>';
/* Une seule figure s'anime à la fois : la première visible qui n'a pas encore été vue. */
const films = new Set();
let actif = null;
/** Tant que la page se prépare sous son voile, aucune figure ne joue. */
let rideau = false;
export function baisserRideau(oui) { rideau = oui; if (!oui) releve(); }
function releve() {
  if (rideau || actif || document.hidden) return;
  const f = [...films].find((x) => x.voulu && !x.joue);
  if (f) { actif = f; f.lancer(); }
}
if (typeof document !== 'undefined') document.addEventListener('visibilitychange', () => { if (document.hidden) actif?.arreter(); else releve(); });
const ICON_RAZ = '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M4.5 12a7.5 7.5 0 1 0 2.6-5.7M4.5 4.5V9H9"/></svg>';

/** Valeurs simples d'une étape (les points se placent à part). */
export const valeursEtape = (e) => Object.fromEntries(Object.entries(e?.v || {}).filter(([, x]) => !Array.isArray(x)));

/** Seuls les calculs explicitement demandés par \num suivent l'image.
 * Un nom de variable comme « vec » ne doit jamais remplacer la commande LaTeX \vec. */
export function chiffreEtape(t, it, env) {
  return t.replace(/\\num\s*(?:\[[^\]]*\])?\s*\{[^{}]*\}/g, (n) => it.texte(n, env));
}

/** Une phrase de la figure : le même LaTeX que ses étiquettes, et `\bleu{…}`, `\orange{…}`, `\viol{…}` pour la couleur du trait qu'elle explique. */
function phrase(t, MT) {
  const s = el('span');
  s.innerHTML = MT.ecritTexte(t);
  return [...s.childNodes];
}

const estSombre = () => {
  if (typeof document === 'undefined') return false;
  const t = document.documentElement?.dataset?.theme;
  if (t === 'dark') return true;
  if (t === 'light') return false;
  return typeof matchMedia === 'function' && matchMedia('(prefers-color-scheme: dark)').matches;
};
const teintesCharte = (MT, sombre = estSombre()) => (sombre
  ? { ...MT.CLAIR, black: '#e8e8e6', white: '#15181b', blue: '#8fb4f0', orange: '#ff8f6c', red: '#f28b94', green: '#5cd19c', teal: '#6cc7bd' }
  : { ...MT.CLAIR, black: '#222222', white: '#ffffff', blue: '#1c4688', orange: '#bd3a14', red: '#c32f3c', green: '#1f7a54', teal: '#1f706a' });

/** Le moteur écrit ses formules avec le KaTeX de la page, les commandes du moteur math et les couleurs de la charte. */
export const brancherFormules = (MT, tex) => MT.choisisKatex({
  renderToString(s) { const h = tex(developpe(moderniser(s))); if (h === null || h === undefined) throw new Error('KaTeX absent'); return h; },
}, teintesCharte(MT));

/**
 * Monte la figure `code` dans `box` (.fig-box) ; `cible` (.xp-tikz) reçoit le dessin.
 * MT : la bibliothèque ; tex(s) : formule → HTML ; fait(rep) : ce trou est-il trouvé ?
 * lectures : les montrer dès le départ, sans attendre le premier geste (atelier du Studio).
 */
export function monterFigure(box, cible, code, { MT, tex = () => null, fait = () => false, lectures = false }) {
  if (box._fig) return box._fig;
  const stage = box.querySelector('.stage'), C = commentaires(code);
  brancherFormules(MT, tex);

  const trouves = () => Object.fromEntries(C.trou.map((t) => [t.n, fait(t.rep) ? 1 : 0]));
  const recit = C.etape.length > 1;
  if (recit) box.classList.add('recit'); // la carte a sa largeur définitive avant le dessin
  const large = box.clientWidth || cible.clientWidth || 500;
  // Le dessin fixe sa hauteur : le cadre carré d'attente ne reste que si la fiche l'impose.
  if (!/aspect-ratio/.test(stage.getAttribute('style') || '')) stage.classList.add('stage--libre');
  const fig = new MT.Figure(cible, {
    code, theme: 'auto', variables: { ...valeursEtape({ v: C.depart }), ...trouves() }, description: cible.getAttribute('aria-label') || undefined,
    // une étiquette trouve sa place une fois pour toutes les étapes : elle ne saute jamais
    etats: C.etape.length ? [C.depart, ...C.etape.map((e) => e.v)] : [],
    police: large < 260 ? 14 : innerWidth < 700 ? 15.5 : 17, hauteurMax: 640,
  });
  cible.removeAttribute('role');
  cible.removeAttribute('aria-label');

  /* sous le dessin : réglages, puis lectures et phrase d'accompagnement */
  const pied = box.querySelector('.pied') || box.appendChild(el('div', 'pied'));
  const cmd = el('div', 'xp-cmd');
  cmd.append(fig.commandes, fig.barre);
  stage.after(cmd);
  cmd.addEventListener('input', () => { fig.touchee = true; }); // un curseur aussi peut accomplir une mission
  cmd.classList.toggle('a-regler', !!cmd.querySelector('.mt-curseur,.mt-choix,.mt-bascule,.mt-bouton'));
  fig.lignes.remove();
  const live = el('div', 'live lot'), say = el('p', 'say');
  live.hidden = true;
  live.setAttribute('aria-live', 'polite');
  pied.replaceChildren(live, say, fig.buts);
  pied.classList.toggle('deux', C.guide.length > 0);

  /* état de départ, pour y revenir */
  const D = () => fig.D || { reglages: [], points: [] };
  const depart = () => {
    const v = {};
    for (const r of D().reglages) if (r.n) v[r.n] = fig.variables[r.n];
    if (D().rotation) for (const n of [D().rotation.az, D().rotation.el]) if (n) v[n] = fig.variables[n];
    return { ...v, ...fig.points };
  };
  let s0 = depart(), touchee = false, enRoute = false;
  const bouge = () => JSON.stringify(depart()) !== JSON.stringify(s0);
  const raz = el('button', 'raz');
  raz.type = 'button';
  raz.title = 'Revenir au départ';
  raz.setAttribute('aria-label', 'Revenir au départ');
  raz.tabIndex = -1;
  raz.innerHTML = ICON_RAZ;
  raz.addEventListener('click', () => { fig.regle(s0); if (fig.sim) fig.recommence(); touchee = false; box.classList.remove('manipulee'); });
  stage.append(raz);

  /* ---------- lectures : au départ la figure seule, le calcul après le geste ---------- */
  let ecrit = '';
  function lire() {
    if (enRoute) return; // pendant un mouvement, rien ne clignote sous la figure
    const cases = [];
    for (const p of fig.lignes.children) {
      if (p.hidden) continue;
      const v = p.innerHTML.split('<br>')[0].trim();
      if (v) cases.push(v);
    }
    const voir = cases.length > 0 && (lectures || touchee || !!box.closest('.app') || !!fig.sim);
    live.hidden = !voir;
    const s = JSON.stringify(cases);
    if (s !== ecrit) {
      ecrit = s;
      live.className = `live lot l${cases.length}`;
      live.replaceChildren(...cases.map((v) => {
        const d = el('div'), x = el('span');
        x.innerHTML = v;
        d.append(x);
        return d;
      }));
    }
    // Trop large : on resserre, puis on passe à la ligne.
    if (voir) {
      const deborde = () => live.scrollWidth > live.clientWidth + 1 || [...live.children].some((d) => d.scrollWidth > d.clientWidth + 1);
      live.classList.remove('serre', 'plie');
      if (deborde()) live.classList.add('serre');
      if (deborde()) live.classList.add('plie');
    }
    const m = bouge();
    raz.classList.toggle('la', m);
    raz.tabIndex = m ? 0 : -1;
  }

  /* ---------- aimants : un point proche d'une position remarquable s'y cale ---------- */
  let avant = fig.points, cale = false;
  function aimanter() {
    const P = fig.points, V = C.aimant.length ? fig.variables : null;
    for (const a of C.aimant) {
      const p = P[a.p], q = avant[a.p];
      if (!p || (q && p[0] === q[0] && p[1] === q[1]) || !V[a.si]) continue;
      cale = true;
      fig.regle({ [a.p]: [V[a.x], V[a.y]] });
      cale = false;
      break;
    }
    avant = fig.points;
  }
  const finis = [
    fig.sur('change', () => { if (cale || enRoute) return; aimanter(); if (bouge()) { touchee = true; box.classList.add('manipulee'); } }),
    fig.sur('rendu', lire),
  ];
  if (typeof document !== 'undefined') {
    const syncTheme = () => { brancherFormules(MT, tex); fig.theme('auto'); };
    const mo = new MutationObserver(syncTheme);
    mo.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
    const mq = typeof matchMedia === 'function' ? matchMedia('(prefers-color-scheme: dark)') : null;
    mq?.addEventListener?.('change', syncTheme);
    finis.push(() => { mo.disconnect(); mq?.removeEventListener?.('change', syncTheme); });
  }

  /* ---------- glisser sur la figure déplace un curseur ---------- */
  const zone = fig.r.boite;
  const lieu = (e) => { const b = fig.r.svg.getBoundingClientRect(), z = b.width / fig.W || 1; return [((e.clientX - b.left) / z + fig.ox) / fig.k, -((e.clientY - b.top) / z + fig.oy) / fig.k]; };
  const suivi = C.suivre[0], reg = suivi && D().curseurs.find((c) => c.n === suivi.n);
  if (reg) {
    const [a, b, pas] = [reg.min, reg.max, reg.pas || '0.01'].map((s) => MT.compile(s)(fig.env));
    let g = null;
    zone.style.touchAction = 'pan-y';
    zone.style.cursor = suivi.axe === 'x' ? 'ew-resize' : 'ns-resize';
    const va = (e) => {
      const v = lieu(e)[suivi.axe === 'x' ? 0 : 1] / suivi.k + suivi.d;
      const q = +(a + Math.round((Math.max(a, Math.min(b, v)) - a) / pas) * pas).toFixed(8);
      if (q !== fig.variables[suivi.n]) fig.regle({ [suivi.n]: q });
    };
    zone.addEventListener('pointerdown', (e) => {
      if (e.button || e.target.closest('.mt-main')) return;
      if (suivi.axe === 'y' && e.pointerType !== 'mouse') return; // au doigt, la page défile
      g = { x: e.clientX, ok: e.pointerType === 'mouse' };
      try { zone.setPointerCapture(e.pointerId); } catch { /* pointeur déjà relâché */ }
      if (g.ok) va(e);
    });
    zone.addEventListener('pointermove', (e) => { if (g && (g.ok || (g.ok = Math.abs(e.clientX - g.x) > 8))) va(e); });
    for (const t of ['pointerup', 'pointercancel']) zone.addEventListener(t, () => { g = null; });
  }

  /* ---------- figure dans l'espace : les flèches du clavier tournent la vue ---------- */
  if (D().rotation) {
    const { az, el: ht } = D().rotation;
    zone.tabIndex = 0;
    zone.setAttribute('role', 'group');
    zone.setAttribute('aria-label', 'Vue dans l’espace : les flèches du clavier la font tourner');
    zone.addEventListener('keydown', (e) => {
      const k = { ArrowLeft: [-6, 0], ArrowRight: [6, 0], ArrowUp: [0, 4], ArrowDown: [0, -4] }[e.key];
      if (!k || e.target !== zone) return;
      e.preventDefault();
      e.stopPropagation();
      const V = fig.variables;
      fig.regle({ [az]: V[az] + k[0], ...(ht ? { [ht]: Math.max(-89, Math.min(89, V[ht] + k[1])) } : {}) });
    });
  }

  /* ---------- guide : le sens d'un point quand on le vise ---------- */
  let vise = null;
  function dire(t) {
    say.classList.toggle('la', !!t);
    if (!t || say.dataset.t === t) return;
    say.dataset.t = t;
    say.replaceChildren(...phrase(t, MT));
  }
  if (C.guide.length) {
    const viser = (g) => { if (g !== vise) { vise = g; dire(g ? g.t : ''); } };
    const sous = (e) => {
      const p = lieu(e); let d0 = 24 / fig.k, r = null;
      for (const g of C.guide) for (const n of g.noms) { const q = fig.scene?.points.get(n)?.p; if (!q) continue; const d = Math.hypot(q[0] - p[0], q[1] - p[1]); if (d < d0) { d0 = d; r = g; } }
      return r;
    };
    zone.addEventListener('pointermove', (e) => { if (e.pointerType === 'mouse' && !e.buttons) viser(sous(e)); });
    zone.addEventListener('pointerleave', () => viser(null));
    zone.addEventListener('focusin', (e) => { const n = /^Point (\w+)$/.exec(e.target.getAttribute('aria-label') || '')?.[1]; if (n && e.target.matches(':focus-visible')) viser(C.guide.find((g) => g.noms.includes(n)) || null); });
    zone.addEventListener('focusout', () => viser(null));
  }

  /* ---------- étapes : la figure se construit seule, une phrase à la fois ---------- */
  const E = C.etape;
  let ici = 0, pas = null, film = null, largeurs = null, faite = -1, quitter = () => {}; // faite : dernière étape achevée
  const poser = (n) => { // sans mouvement : impression
    for (const [k, x] of Object.entries(n < 0 ? C.depart : E[n].v)) { if (!Array.isArray(x)) fig.V[k] = x; else if (fig.P[k]) fig.contraint(k, x); }
    fig.dessine(true);
  };
  if (recit) {
    raz.remove(); // un seul bouton sur la figure : rejouer remet tout en place
    // Sous le dessin, une phrase à la fois ; des petits traits disent où l'on en est.
    pas = el('ol', 'recit-t');
    const pts = el('div', 'recit-p');
    const mesures = new Map();
    const T = E.map((e, i) => {
      const li = el('li', e.bilan ? 'fin' : ''), b = el('button');
      b.type = 'button';
      if (/\\num\b/.test(e.t)) {
        // Pour l'impression, chaque phrase garde les valeurs de la fin de sa propre étape.
        const V = fig.V;
        let fin;
        try {
          fig.V = { ...V, ...valeursEtape(e) };
          for (const [n, x] of Object.entries(e.v)) if (Array.isArray(x)) [fig.V[n+'x'], fig.V[n+'y']] = x;
          fin = fig.ensemble(() => chiffreEtape(e.t, fig.it, fig.env));
        } catch { fin = e.t; } finally { fig.V = V; }
        let dernier;
        const actualiser = (direct) => {
          let t = fin;
          if (direct) {
            try { t = chiffreEtape(e.t, fig.it, fig.env); }
            catch { /* expression incomplète pendant la saisie dans l'atelier */ }
          }
          if (t === dernier) return;
          dernier = t;
          b.replaceChildren(...phrase(t, MT));
        };
        mesures.set(i, actualiser);
        actualiser(false);
      } else b.append(...phrase(e.t, MT));
      li.append(b);
      pas.append(li);
      const q = el('button');
      q.type = 'button';
      q.setAttribute('aria-label', `Revoir l’étape ${i + 1} sur ${E.length}`);
      pts.append(q);
      return li;
    });
    // Une seule mesure active. Aucun travail supplémentaire pour les récits ordinaires.
    if (mesures.size) finis.push(fig.sur('rendu', () => {
      if (film?.papier) mesures.forEach((actualiser) => actualiser(false));
      else mesures.get(ici)?.(true);
    }));
    const Q = [...pts.children];
    // Le temps de lire une phrase, sans se presser ; une partie s'est déjà écoulée pendant le mouvement. Une formule se lit plus lentement qu'un mot.
    const lecture = (n, vu) => { const t = E[n].t, f = (t.match(/\$[^$]*\$/g) || []).length; return Math.max(1900, Math.min(8500, 1700 + 52 * t.replace(/\\[a-z]+|[{}$]/gi, '').length + 350 * f) - 0.5 * vu); };
    // Une formule plus large que la carte rapetisse un peu, puis passe à la ligne après un signe.
    const tenir = () => {
      const l = pas.clientWidth;
      if (!l) return;
      for (const li of T) {
        li.classList.remove('plie');
        li.style.fontSize = '';
        const w = Math.max(0, ...[...li.querySelectorAll('.katex')].map((k) => k.getBoundingClientRect().width));
        const g = li.classList.contains('fin') ? 1.14 : 1, z = Math.max(0.84, (0.99 * g * l) / w);
        if (w > l) { li.style.fontSize = `${z.toFixed(3)}em`; if ((z / g) * w > l) li.classList.add('plie'); }
      }
    };
    const p0 = Object.entries(C.depart).filter(([, x]) => Array.isArray(x));
    if (p0.length) fig.regle(Object.fromEntries(p0));
    s0 = depart();
    avant = fig.points;
    const origine = { ...s0, ...C.depart };
    const bouton = el('button', 'jouer');
    bouton.type = 'button';
    let tour = null; // la lecture en cours
    const montrer = () => T.forEach((p, i) => {
      mesures.get(i)?.(i === ici);
      p.classList.toggle('vu', i < ici);
      p.classList.toggle('ici', i === ici);
      Q[i].className = i < ici ? 'vu' : i === ici ? 'ici' : '';
      if (i === ici) Q[i].setAttribute('aria-current', 'step'); else Q[i].removeAttribute('aria-current');
    });
    /* Joue l'étape n à partir de la fin de la précédente. Renvoie la durée du mouvement, ou -1 si on l'a quittée. */
    const etape = async (n, moi) => {
      const tient = () => tour === moi;
      ici = n;
      box.classList.remove('manipulee', 'etapes-finies');
      montrer();
      enRoute = true;
      if (faite !== n - 1 || touchee) await fig.anime(n ? E[n - 1].v : origine, 450);
      if (tient()) await fig.anime('0.4s'); // on lit, puis on voit
      if (!tient()) return -1;
      const fin = E[n].jeu ? fig.anime(E[n].jeu, 1500) : null, vu = fig.film?.c.duree || 0;
      await fin;
      if (!tient()) return -1;
      enRoute = false;
      faite = n;
      avant = fig.points;
      s0 = depart();
      touchee = false;
      box.classList.toggle('etapes-finies', n === E.length - 1);
      lire();
      return vu;
    };
    /* D'une étape à la fin (ou une seule), en laissant le temps de lire entre deux. */
    const derouler = async (n, seule) => {
      const moi = (tour = {});
      for (let i = n; i < E.length; i++) {
        const vu = await etape(i, moi);
        if (vu < 0) return;
        if (seule || i === E.length - 1) break;
        await fig.anime(`${(lecture(i, vu) / 1000).toFixed(2)}s`);
        if (tour !== moi) return;
      }
      tour = null;
      if (!seule) { film.voulu = false; film.arreter(); }
    };
    quitter = () => { tour = null; enRoute = false; fig.arrete(); };
    T.forEach((li, i) => { for (const b of [li.firstChild, Q[i]]) b.addEventListener('click', () => { film.voulu = false; film.arreter(); quitter(); derouler(i, true); }); });
    film = {
      vue: false, joue: false, voulu: !matchMedia('(prefers-reduced-motion: reduce)').matches,
      peindre() {
        const b = film.joue;
        bouton.innerHTML = b ? ICON_PAUSE : ICON_JOUER;
        bouton.setAttribute('aria-label', b ? 'Mettre l’animation en pause' : 'Lancer l’animation');
      },
      lancer() {
        film.joue = true;
        film.peindre();
        if (tour && fig.reprend()) return; // elle repart de l'instant où elle s'était arrêtée
        derouler(faite === ici ? (ici + 1) % E.length : ici);
      },
      arreter() {
        fig.suspend();
        film.joue = false;
        film.peindre();
        if (actif === film) actif = null;
        releve();
      },
    };
    bouton.addEventListener('click', () => {
      if (film.joue) { film.voulu = false; film.arreter(); return; }
      film.voulu = true;
      if (actif && actif !== film) { actif.voulu = false; actif.arreter(); } // l'élève choisit cette figure
      if (!film.joue) { actif = film; film.lancer(); }
    });
    // L'élève prend un point ou un curseur en main : la figure est à lui.
    const saisir = (e) => { if (e.target.closest('.mt-main,.mt-curseur') && (film.voulu || film.joue) && e.key !== 'Tab') { film.voulu = false; film.arreter(); quitter(); } };
    box.addEventListener('pointerdown', saisir, true);
    box.addEventListener('keydown', saisir, true);
    if (reg) zone.addEventListener('pointerdown', (e) => { if (e.pointerType === 'mouse' && film.joue) { film.voulu = false; film.arreter(); quitter(); } }, true);
    // Le bouton et les étapes restent hors du dessin, même sur les petits écrans.
    pts.prepend(bouton);
    pied.hidden = !(fig.lignes.childElementCount || fig.buts.childElementCount || C.guide.length);
    stage.after(pas, pts);
    tenir();
    largeurs = new ResizeObserver(tenir);
    largeurs.observe(pas);
    if (film.voulu) montrer();
    else { faite = ici = E.length - 1; poser(ici); s0 = depart(); avant = fig.points; montrer(); box.classList.add('etapes-finies'); } // sans animation : la figure achevée
    film.peindre();
    film.io = new IntersectionObserver(([e]) => {
      film.vue = e.isIntersecting;
      if (film.vue) films.add(film); else { films.delete(film); if (film.joue) film.arreter(); }
      releve();
    }, { threshold: 0.6 });
    film.io.observe(stage);
  } else box.classList.add('etapes-finies');

  lire();
  box._fig = {
    figure: fig,
    /** Sur le papier, la figure est complète ; à l'écran elle revient à l'étape de l'élève. */
    papier(oui) {
      if (E.length < 2) return;
      if (oui && !film.papier) { film.papier = true; const v = film.voulu; film.voulu = false; film.arreter(); film.voulu = v; }
      if (!oui) film.papier = false;
      if (oui) poser(E.length - 1); else if (faite === ici) poser(ici); else poser(ici - 1);
      if (!oui) { film.peindre(); releve(); }
    },
    /** Un trou vient d'être trouvé : la figure peut en montrer davantage. */
    maj() { const t = trouves(); if (C.trou.some((x) => fig.V[x.n] !== t[x.n])) { Object.assign(fig.V, t); fig.marque(); } },
    destroy() { for (const f of finis) f(); fig.detruit(); largeurs?.disconnect(); if (film) { film.io.disconnect(); films.delete(film); film.voulu = false; film.arreter(); quitter(); } cmd.remove(); pas?.remove(); box.querySelector('.recit-p')?.remove(); box.querySelector('.jouer')?.remove(); raz.remove(); delete box._fig; },
  };
  return box._fig;
}
