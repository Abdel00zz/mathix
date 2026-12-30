/* ==========================================================================
   Ce que partagent les figures d'une fiche, qu'elles soient en TikZ (tikz-kit.js) ou en Manim (manim-kit.js) :
   le thème, le tour de rôle (une seule figure s'anime à la fois) et le récit sous le dessin.
   ========================================================================== */
export const el = (t, c) => Object.assign(document.createElement(t), { className: c || '' });

/* ---------- thème ---------- */
export const estSombre = () => {
  if (typeof document === 'undefined') return false;
  const t = document.documentElement?.dataset?.theme;
  if (t === 'dark') return true;
  if (t === 'light') return false;
  return typeof matchMedia === 'function' && matchMedia('(prefers-color-scheme: dark)').matches;
};
/** Appelle `f` quand la page change de thème ; rend de quoi cesser. */
export function surTheme(f) {
  if (typeof document === 'undefined') return () => {};
  const mo = new MutationObserver(f);
  mo.observe(document.documentElement, { attributes: true, attributeFilter: ['data-theme'] });
  const mq = typeof matchMedia === 'function' ? matchMedia('(prefers-color-scheme: dark)') : null;
  mq?.addEventListener?.('change', f);
  return () => { mo.disconnect(); mq?.removeEventListener?.('change', f); };
}

/* ---------- tour de rôle : la première figure visible qui n'a pas encore été vue ---------- */
const films = new Set();
let actif = null;
/** Tant que la page se prépare sous son voile, aucune figure ne joue. */
let rideau = false;
export function baisserRideau(oui) { rideau = oui; if (!oui) releve(); }
export function releve() {
  if (rideau || actif || document.hidden) return;
  const f = [...films].find((x) => x.voulu && !x.joue);
  if (f) { actif = f; f.lancer(); }
}
if (typeof document !== 'undefined') document.addEventListener('visibilitychange', () => { if (document.hidden) actif?.arreter(); else releve(); });

const ICON_PAUSE = '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6.500v11M15 6.500v11"/></svg>';
const ICON_JOUER = '<svg class="ic" viewBox="0 0 24 24" aria-hidden="true"><path d="M8.500 6v12l9.500-6z"/></svg>';

/**
 * Une figure qui se joue : elle part quand on la voit, s'arrête quand elle sort de l'écran, et obéit à `bouton`.
 * `jouer()` lance ou reprend le mouvement ; `suspendre()` le fige.
 */
export function creerFilm(stage, bouton, { jouer, suspendre }) {
  const film = {
    joue: false, voulu: !matchMedia('(prefers-reduced-motion: reduce)').matches,
    peindre() {
      const b = film.joue;
      bouton.innerHTML = b ? ICON_PAUSE : ICON_JOUER;
      bouton.setAttribute('aria-label', b ? 'Mettre l’animation en pause' : 'Lancer l’animation');
    },
    lancer() {
      film.joue = true;
      film.peindre();
      jouer();
    },
    arreter() {
      suspendre();
      film.joue = false;
      film.peindre();
      if (actif === film) actif = null;
      releve();
    },
    /** Arrêtée pour de bon : elle ne repart que si l'élève le demande. */
    laisser() { film.voulu = false; film.arreter(); },
    /** À appeler quand la figure est en place : elle attend d'être vue. */
    observer() {
      film.io = new IntersectionObserver(([e]) => {
        if (e.isIntersecting) films.add(film); else { films.delete(film); if (film.joue) film.arreter(); }
        releve();
      }, { threshold: 0.6 });
      film.io.observe(stage);
    },
    detruis() { film.io?.disconnect(); films.delete(film); film.laisser(); },
  };
  bouton.addEventListener('click', () => {
    if (film.joue) { film.laisser(); return; }
    film.voulu = true;
    if (actif && actif !== film) actif.laisser(); // l'élève choisit cette figure
    if (!film.joue) { actif = film; film.lancer(); }
  });
  return film;
}

/** Le temps de lire une phrase (ms), sans se presser. Une formule se lit plus lentement qu'un mot. */
export function tempsDeLire(t) {
  const f = (t.match(/\$[^$]*\$/g) || []).length;
  return Math.max(1900, Math.min(8500, 1700 + 52 * t.replace(/\\[a-z]+|[{}$]/gi, '').length + 350 * f));
}

/**
 * Le récit d'une figure : sous le dessin, une phrase à la fois et un trait par étape ; en haut à droite, lecture/pause.
 * `phrases` : une fonction par étape, qui écrit la phrase dans l'élément reçu ; la dernière est le bilan si `bilan`.
 */
export function monterRecit(stage, phrases, { bilan = () => false, surEtape } = {}) {
  const pas = el('ol', 'recit-t'), pts = el('div', 'recit-p'), bouton = el('button', 'jouer');
  bouton.type = 'button';
  const T = phrases.map((ecris, i) => {
    const li = el('li', bilan(i) ? 'fin' : ''), b = el('button');
    b.type = 'button';
    ecris(b);
    li.append(b);
    pas.append(li);
    const q = el('button');
    q.type = 'button';
    q.setAttribute('aria-label', `Revoir la phrase ${i + 1} sur ${phrases.length}`);
    pts.append(q);
    for (const x of [b, q]) x.addEventListener('click', () => surEtape(i));
    return li;
  });
  const Q = [...pts.children];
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
  let largeurs = null;
  return {
    bouton,
    /** Pose le récit. Le bouton tient dans la marge au-dessus du dessin, les étapes dessous : rien ne le recouvre. */
    poser() {
      stage.after(bouton, ...(T.length ? [pas] : []), pts);
      tenir();
      largeurs = new ResizeObserver(tenir);
      largeurs.observe(pas);
    },
    montrer(ici) {
      T.forEach((p, i) => {
        p.classList.toggle('vu', i < ici);
        p.classList.toggle('ici', i === ici);
        Q[i].className = i < ici ? 'vu' : i === ici ? 'ici' : '';
        if (i === ici) Q[i].setAttribute('aria-current', 'step'); else Q[i].removeAttribute('aria-current');
      });
    },
    detruis() { largeurs?.disconnect(); bouton.remove(); pas.remove(); pts.remove(); },
  };
}
