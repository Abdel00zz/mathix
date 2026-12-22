/* ==========================================================================
   Figures TikZ des fiches express : monte une figure mathix-tikz dans une boîte
   de la page et la relie à la fiche (lectures, trous trouvés, remise à zéro).

   Le code d'une figure est un texte TikZ (`figures/<id>.tikz`, ou le champ `code`
   de la figure). Les commandes `%!` sont celles de la bibliothèque. Quatre
   commentaires de plus, propres aux fiches, que LaTeX et la bibliothèque ignorent :

     % suivre b = x/1.22-2        glisser sur la figure règle le curseur b
     % guide M : Déplacez $M$.    phrase montrée quand on vise le point nommé M
     % aimant M : \p \q si \n     le point M saute en (\p,\q) quand \n est vrai
     % trou f : z_B-z_A           \f vaut 1 quand l'élève a trouvé ce trou, sinon 0

   Lecture : `%! affiche {$valeur$ \\ note}` donne une case (valeur, puis note) ;
   un texte qui commence par `\\` complète la case précédente.
   Dans les textes, trois commandes de plus, à remplir avec \num :
     \val{\num[precision=6]{…}}   « = 1,5 », ou « ≈ 0,67 » si la valeur est arrondie
     \cx{\num{a}}{\num{b}}        a + bi bien écrit ; \cxp ajoute les parenthèses utiles
     \radian{\num{60}}            π/3 (angle entier, en degrés)
   ========================================================================== */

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
export function commentaires(code) {
  const C = { suivre: [], guide: [], aimant: [], trou: [] };
  for (const l of String(code).split('\n')) {
    let m;
    if ((m = /^\s*%\s*suivre\s+\\?([A-Za-z]+)\s*=\s*([xy])\s*(?:\/\s*([\d.]+))?\s*([+-]\s*[\d.]+)?\s*$/.exec(l))) {
      C.suivre.push({ n: m[1], axe: m[2], k: +(m[3] || 1), d: +(m[4] || '0').replace(/\s/g, '') });
    } else if ((m = /^\s*%\s*guide\s+([^:]+?)\s*:\s*(.+)$/.exec(l))) C.guide.push({ noms: m[1].split(/\s+/), t: m[2].trim() });
    else if ((m = /^\s*%\s*aimant\s+([A-Za-z]\w*)\s*:\s*\\([A-Za-z]+)\s+\\([A-Za-z]+)\s+si\s+\\([A-Za-z]+)\s*$/.exec(l))) C.aimant.push({ p: m[1], x: m[2], y: m[3], si: m[4] });
    else if ((m = /^\s*%\s*trou\s+\\?([A-Za-z]+)\s*:\s*(.+)$/.exec(l))) C.trou.push({ n: m[1], rep: m[2].trim() });
  }
  return C;
}

const el = (t, c) => Object.assign(document.createElement(t), { className: c || '' });
const ICON_RAZ = '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M4.5 12a7.5 7.5 0 1 0 2.6-5.7M4.5 4.5V9H9"/></svg>';
const COULEURS = { black: '#1b1818', blue: '#1414c8', red: '#c0392b', gray: '#7A7E8C', darkgray: '#4A4D57', lightgray: '#E1E4EC', white: '#ffffff' };

/**
 * Monte la figure `code` dans `box` (.fig-box) ; `cible` (.xp-tikz) reçoit le dessin.
 * MT : la bibliothèque ; tex(s) : formule → HTML ; fait(rep) : ce trou est-il trouvé ?
 * lectures : les montrer dès le départ, sans attendre le premier geste (atelier du Studio).
 */
export function monterFigure(box, cible, code, { MT, tex = () => null, fait = () => false, lectures = false }) {
  if (box._fig) return box._fig;
  const stage = box.querySelector('.stage'), C = commentaires(code);
  MT.choisisKatex({ renderToString(s) { const h = tex(developpe(s)); if (h === null || h === undefined) throw new Error('KaTeX absent'); return h; } });

  const trouves = () => Object.fromEntries(C.trou.map((t) => [t.n, fait(t.rep) ? 1 : 0]));
  const large = box.clientWidth || cible.clientWidth || 500;
  // Le dessin fixe sa hauteur : le cadre carré d'attente ne reste que si la fiche l'impose.
  if (!/aspect-ratio/.test(stage.getAttribute('style') || '')) stage.classList.add('stage--libre');
  const fig = new MT.Figure(cible, {
    code, theme: 'clair', couleurs: COULEURS, variables: trouves(), description: cible.getAttribute('aria-label') || undefined,
    police: large < 260 ? 14 : innerWidth < 700 ? 15.5 : 17, hauteurMax: 640,
  });
  cible.removeAttribute('role');
  cible.removeAttribute('aria-label');

  /* sous le dessin : réglages, puis lectures et phrase d'accompagnement */
  const pied = box.querySelector('.pied') || box.appendChild(el('div', 'pied'));
  const cmd = el('div', 'xp-cmd');
  cmd.append(fig.commandes, fig.barre, fig.buts);
  stage.after(cmd);
  cmd.classList.toggle('a-regler', !!cmd.querySelector('.mt-curseur,.mt-choix,.mt-bascule,.mt-bouton'));
  fig.lignes.remove();
  const live = el('div', 'live lot'), say = el('p', 'say');
  live.hidden = true;
  live.setAttribute('aria-live', 'polite');
  pied.replaceChildren(live, say);
  pied.classList.toggle('deux', C.guide.length > 0);

  /* état de départ, pour y revenir */
  const D = () => fig.D || { reglages: [], points: [] };
  const depart = () => {
    const v = {};
    for (const r of D().reglages) if (r.n) v[r.n] = fig.variables[r.n];
    if (D().rotation) for (const n of [D().rotation.az, D().rotation.el]) if (n) v[n] = fig.variables[n];
    return { ...v, ...fig.points };
  };
  let s0 = depart(), touchee = false;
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
    const cases = [];
    for (const p of fig.lignes.children) {
      if (p.hidden) continue;
      const [v, ...n] = p.innerHTML.split('<br>');
      if (!v.trim() && cases.length) cases.at(-1)[1] += n.join(' ');
      else cases.push([v, n.join(' ')]);
    }
    const voir = cases.length > 0 && (lectures || touchee || !!box.closest('.app') || !!fig.sim);
    live.hidden = !voir;
    const s = JSON.stringify(cases);
    if (s !== ecrit) {
      ecrit = s;
      live.className = `live lot l${cases.length}`;
      live.replaceChildren(...cases.map(([v, n]) => {
        const d = el('div'), x = el('span');
        x.innerHTML = v;
        d.append(x);
        if (n) d.append(Object.assign(el('small'), { innerHTML: n }));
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
    fig.sur('change', () => { if (cale) return; aimanter(); if (bouge()) { touchee = true; box.classList.add('manipulee'); } }),
    fig.sur('rendu', lire),
  ];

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
    say.replaceChildren(...t.split('$').map((x, i) => {
      if (!(i % 2)) return document.createTextNode(x.replace(/ (?=[:;?!])/g, '\u00a0'));
      const m = el('span'), h = tex(x);
      if (h === null || h === undefined) m.textContent = x; else m.innerHTML = h;
      return m;
    }));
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

  lire();
  box._fig = {
    figure: fig,
    /** Un trou vient d'être trouvé : la figure peut en montrer davantage. */
    maj() { const t = trouves(); if (C.trou.some((x) => fig.V[x.n] !== t[x.n])) { Object.assign(fig.V, t); fig.marque(); } },
    destroy() { for (const f of finis) f(); fig.detruit(); cmd.remove(); raz.remove(); delete box._fig; },
  };
  return box._fig;
}
