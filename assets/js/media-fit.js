// Ajustement intelligent des images au contenu (« autoFit », coché dans le Studio).
//
// Le rendu Rust marque chaque figure concernée par data-fit="auto" (+ data-fit-max,
// data-fit-max-h : la taille saisie devient un plafond). Ce module mesure le texte
// voisin et choisit la taille de l'image selon la mise en page :
//
//  - colonne gauche/droite (.media-side) : équilibre — hauteur de l'image = hauteur
//    du texte, en résolvant (w + r·c)(L − w) = r·A (aire de texte A conservée) ;
//  - habillage gauche/droite (.media-float) : le bloc image occupe ≈ 61,8 % de la
//    hauteur du paragraphe (nombre d'or), le texte reprend ensuite toute la largeur ;
//  - en ligne (.media-inline) : comme la colonne, sur une ligne flexible ;
//  - empilé (.media-stack) : hauteur proportionnée à la longueur du texte.
//
// Les mesures sont groupées dans une frame ; une écriture n'a lieu que si l'écart
// dépasse 2 px, et chaque figure est limitée à quelques passes par largeur de
// conteneur : pas de boucle ResizeObserver ↔ mise en page.

const PHI = 0.618;
const EPS = 2;
const MAX_PASSES = 4;

const state = new WeakMap(); // figure -> { cw, n }
const byContainer = new WeakMap(); // conteneur -> Set<figure>
const live = new Set();
const pending = new Set();
let raf = 0;
let ro = null;

const num = (v) => {
  const n = parseFloat(v);
  return Number.isFinite(n) ? n : 0;
};
const clamp = (v, lo, hi) => Math.min(Math.max(v, lo), Math.max(lo, hi));

function modeOf(el) {
  const c = el.classList;
  if (c.contains('media-side__fig')) return 'side';
  if (c.contains('media-float')) return 'float';
  if (c.contains('media-inline__fig')) return 'inline';
  if (c.contains('media-stack__fig')) return 'stack';
  return '';
}

function ratioOf(el) {
  const img = el.querySelector('img');
  if (img && img.naturalWidth > 0 && img.naturalHeight > 0) return img.naturalWidth / img.naturalHeight;
  const frame = el.querySelector('.media-fig__frame');
  const ar = frame ? getComputedStyle(frame).aspectRatio : '';
  const m = /([\d.]+)\s*\/\s*([\d.]+)/.exec(ar || '');
  if (m && num(m[2]) > 0) return num(m[1]) / num(m[2]);
  return 4 / 3;
}

/** Hauteur hors image : légende + marges internes de la figure. */
function chromeOf(el) {
  const cap = el.querySelector('.media-fig__cap');
  if (!cap) return 0;
  const cs = getComputedStyle(cap);
  return cap.offsetHeight + num(cs.marginTop) + num(cs.marginBottom);
}

/** Plafond de largeur saisi dans le Studio (px ou % du conteneur). */
function maxWidthOf(el, W) {
  const raw = el.dataset.fitMax || '';
  if (raw.endsWith('%')) return (num(raw) / 100) * W;
  if (raw.endsWith('px')) return num(raw);
  return Infinity;
}

function heightCap(el) {
  const vh = window.innerHeight || 800;
  const cap = Math.min(440, vh * 0.7);
  const user = num(el.dataset.fitMaxH);
  return user > 0 ? Math.min(cap, user) : cap;
}

/** Largeur minimale : un portrait peut être plus étroit qu'un paysage (même surface lisible). */
function minWidth(W, r, share = 0.2) {
  const k = clamp(r, 0.6, 1.6); // r = largeur / hauteur
  return Math.max(96, share * W * Math.sqrt(k / 1.33));
}

/** Largeur qui égalise hauteur d'image et hauteur du texte voisin. */
function balancedWidth(L, A, r, c) {
  // (w + r·c)(L − w) = r·A  ⇔  w² − (L − r·c)·w + r·A − r·c·L = 0 — plus petite racine.
  const b = L - r * c;
  const disc = b * b - 4 * (r * A - r * c * L);
  if (disc < 0) return Infinity; // texte trop long : l'image prend sa largeur maximale
  return Math.max(0, (b - Math.sqrt(disc)) / 2);
}

function textArea(body) {
  return body.offsetWidth * body.offsetHeight;
}

function fitSide(el, box, body) {
  const cols = getComputedStyle(box).gridTemplateColumns.trim().split(/\s+/).length;
  if (cols < 2) return fitStacked(el, body ? body.offsetHeight : 0);
  if (el.style.marginInline) el.style.marginInline = '';
  if (el.style.maxWidth) el.style.maxWidth = '';
  const W = box.clientWidth;
  const g = num(getComputedStyle(box).columnGap);
  const r = ratioOf(el);
  const c = chromeOf(el);
  const L = W - g;
  const lo = minWidth(W, r);
  const hi = Math.min(maxWidthOf(el, W), 0.5 * W, L - 240, (heightCap(el) - c) * r);
  const w = Math.round(clamp(balancedWidth(L, textArea(body), r, c), lo, hi));
  const cur = num(box.style.getPropertyValue('--media-w'));
  if (Math.abs(cur - w) > EPS) box.style.setProperty('--media-w', `${w}px`);
}

function fitInline(el, box, body) {
  const W = box.clientWidth;
  // La décision côte à côte / empilé se prend sur la largeur disponible, pas sur
  // l'état initial (une image large commence souvent sous le texte).
  if (!body || W < 480) return fitStacked(el, body ? body.offsetHeight : 0, true);
  const g = num(getComputedStyle(box).columnGap) || 18;
  const r = ratioOf(el);
  const c = chromeOf(el);
  const L = W - g;
  const lo = minWidth(W, r);
  const hi = Math.min(maxWidthOf(el, W), 0.5 * W, L - 220, (heightCap(el) - c) * r);
  // Aire du texte conservée quelle que soit sa largeur courante (pleine ligne ou à côté).
  const w = Math.round(clamp(balancedWidth(L, textArea(body), r, c), lo, hi));
  if (el.style.maxWidth) el.style.maxWidth = '';
  if (el.style.marginInline) el.style.marginInline = '';
  el.style.flex = 'none';
  if (Math.abs(el.offsetWidth - w) > EPS) el.style.width = `${w}px`;
}

function fitFloat(el, box) {
  const cs = getComputedStyle(el);
  if (cs.float === 'none') {
    // Smartphone : la feuille de style empile la figure en pleine largeur (!important) ;
    // un portrait y deviendrait géant. Sa hauteur suit alors la longueur du texte.
    let T = 0;
    for (const k of box.children) if (k !== el) T += k.offsetHeight;
    return fitStacked(el, T, false, true);
  }
  if (el.style.marginInline) el.style.marginInline = '';
  if (el.style.maxWidth) el.style.maxWidth = '';
  const W = box.clientWidth;
  const m = num(el.classList.contains('media-float--left') ? cs.marginRight : cs.marginLeft) || 18;
  const mb = num(cs.marginBottom);
  const r = ratioOf(el);
  const c = chromeOf(el);
  // Aire de texte actuelle : hauteur cumulée × largeur, moins la bande occupée par le flottant.
  let T = 0;
  for (const k of box.children) if (k !== el) T += k.offsetHeight;
  if (T < 8) return;
  const hNow = el.offsetHeight + mb;
  const A = Math.max(0, T * W - (el.offsetWidth + m) * Math.min(hNow, T));
  const lo = minWidth(W, r, 0.18);
  const hi = Math.min(maxWidthOf(el, W), 0.45 * W, W - 260 - m, (heightCap(el) - c) * r);
  if (hi <= lo) return;
  const imgH = (w) => w / r + c + mb;
  const total = (w) => {
    const h = imgH(w);
    const beside = (W - w - m) * h;
    return A <= beside ? h : h + (A - beside) / W;
  };
  const gap = (w) => imgH(w) - PHI * total(w); // croissante en w
  let w;
  if (gap(lo) >= 0) w = lo;
  else if (gap(hi) <= 0) w = hi;
  else {
    let a = lo;
    let b = hi;
    for (let i = 0; i < 24 && b - a > 0.5; i++) {
      const mid = (a + b) / 2;
      if (gap(mid) < 0) a = mid;
      else b = mid;
    }
    w = (a + b) / 2;
  }
  w = Math.round(w);
  if (Math.abs(el.offsetWidth - w) > EPS) el.style.width = `${w}px`;
}

/** Hauteur d'image proportionnée au texte (figure seule sur sa ligne). */
function fitStacked(el, textH, clearWidth = false, important = false) {
  const r = ratioOf(el);
  const c = chromeOf(el);
  const vh = window.innerHeight || 800;
  const hMax = clamp(140 + 0.9 * textH, 180, Math.min(heightCap(el), vh * 0.6));
  const wMax = Math.round((hMax - c) * r);
  if (clearWidth && el.style.width) el.style.width = '';
  if (Math.abs(num(el.style.maxWidth) - wMax) > EPS) {
    el.style.setProperty('max-width', `${wMax}px`, important ? 'important' : '');
  }
  // Une figure réduite sous le texte reste centrée dans sa colonne.
  if (el.style.marginInline !== 'auto') el.style.setProperty('margin-inline', 'auto', important ? 'important' : '');
}

function fitStack(el, box) {
  let T = 0;
  for (const k of box.children) if (k !== el && !k.classList.contains('media-stack__fig')) T += k.offsetHeight;
  if (T < 24) {
    // Figure ancrée à une question : le texte de référence est le bloc qui l'entoure.
    const host = box.parentElement;
    if (host) T = Math.max(0, host.offsetHeight - box.offsetHeight);
  }
  fitStacked(el, T);
}

function containerOf(el, mode) {
  return mode ? el.parentElement : null;
}

function fitOne(el) {
  if (!el.isConnected) return forget(el);
  const mode = modeOf(el);
  const box = containerOf(el, mode);
  if (!box || box.clientWidth === 0) return;
  const st = state.get(el) || { cw: -1, n: 0 };
  if (st.cw !== box.clientWidth) {
    st.cw = box.clientWidth;
    st.n = 0;
  }
  if (st.n >= MAX_PASSES) return;
  st.n += 1;
  state.set(el, st);
  const body = box.querySelector(':scope > .media-body');
  if (mode === 'side') fitSide(el, box, body);
  else if (mode === 'float') fitFloat(el, box);
  else if (mode === 'inline') fitInline(el, box, body);
  else if (mode === 'stack') fitStack(el, box);
}

function flush() {
  raf = 0;
  const batch = [...pending];
  pending.clear();
  for (const el of batch) fitOne(el);
}

function schedule(el, reset = false) {
  if (reset) {
    const st = state.get(el);
    if (st) st.n = 0;
  }
  pending.add(el);
  if (!raf) raf = requestAnimationFrame(flush);
}

function forget(el) {
  live.delete(el);
  pending.delete(el);
  const box = el.parentElement;
  const set = box && byContainer.get(box);
  if (set) {
    set.delete(el);
    if (!set.size && ro) ro.unobserve(box);
  }
}

function observer() {
  if (ro || typeof ResizeObserver === 'undefined') return ro;
  ro = new ResizeObserver((entries) => {
    for (const en of entries) {
      const set = byContainer.get(en.target);
      if (set) for (const el of set) schedule(el);
    }
  });
  return ro;
}

function track(el) {
  if (live.has(el)) return schedule(el, true);
  live.add(el);
  const box = containerOf(el, modeOf(el));
  if (box) {
    let set = byContainer.get(box);
    if (!set) {
      set = new Set();
      byContainer.set(box, set);
      observer()?.observe(box);
    }
    set.add(el);
  }
  const img = el.querySelector('img');
  if (img && !img.complete) img.addEventListener('load', () => schedule(el, true), { once: true });
  schedule(el, true);
}

/** Enregistre (ou réajuste) toutes les figures autoFit sous `root`. */
export function fitMedia(root) {
  if (!root || typeof root.querySelectorAll !== 'function') return;
  for (const el of live) if (!el.isConnected) forget(el);
  if (root.matches?.('[data-fit="auto"]')) track(root);
  for (const el of root.querySelectorAll('[data-fit="auto"]')) track(el);
}

/** Recalcul synchrone (impression : la mise en page change avant le rendu papier). */
export function refitAllNow() {
  for (const el of live) {
    const st = state.get(el);
    if (st) st.n = 0;
    fitOne(el);
  }
}

if (typeof window !== 'undefined') {
  window.addEventListener('beforeprint', refitAllNow);
  document.fonts?.ready?.then(() => {
    for (const el of live) schedule(el, true);
  });
}
