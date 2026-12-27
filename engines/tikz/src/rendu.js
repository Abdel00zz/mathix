/* Affichage SVG incrémental : seuls les éléments et attributs modifiés sont touchés.
   Une branche de scène identique (même objet) est sautée sans être parcourue. */
import { accelere, densite, nappeSeule } from './gpu.js';
import { html, htmlTermes } from './texte.js';
import { borne01 } from './animation.js';
import { f2 } from './geometrie.js';
const NS = 'http://www.w3.org/2000/svg';
const creeSvg = t => document.createElementNS(NS, t);
let volets = 0;

function attributs(el, av, ap) {
  for (const k in ap) { const v = ap[k]; if (av[k] !== v) { if (v === null || v === undefined) { if (av[k] !== null && av[k] !== undefined) el.removeAttribute(k); } else el.setAttribute(k, v); } }
  for (const k in av) if (!(k in ap) && av[k] !== null && av[k] !== undefined) el.removeAttribute(k);
}
function monte(n) {
  const el = creeSvg(n.t), r = { n, el, e: [] };
  attributs(el, {}, n.a);
  if (n.e) for (const x of n.e) { const q = monte(x); r.e.push(q); el.appendChild(q.el); }
  return r;
}
function compare(parent, R, L) {
  const c = Math.min(R.length, L.length);
  for (let i = 0; i < c; i++) {
    const r = R[i], n = L[i];
    if (r.n === n) continue;
    if (r.n.t !== n.t) { const q = monte(n); parent.replaceChild(q.el, r.el); R[i] = q; continue; }
    attributs(r.el, r.n.a, n.a);
    if (n.e || r.e.length) compare(r.el, r.e, n.e || []);
    r.n = n;
  }
  for (let i = R.length - 1; i >= c; i--) { parent.removeChild(R[i].el); R.length--; }
  for (let i = c; i < L.length; i++) { const q = monte(L[i]); R.push(q); parent.appendChild(q.el); }
}

/* Tailles de texte communes à toutes les figures de la page : une étiquette déjà vue n'est
   plus jamais remesurée. Elles sont oubliées une fois quand les polices arrivent. */
const MESURES = new Map(), ROUTES = new Map(), polices = new WeakSet();
export const oublieMesures = pret => { if (pret && polices.has(pret)) return; if (pret) polices.add(pret); MESURES.clear(); ROUTES.clear(); };

export class Rendu {
  constructor(hote, description) {
    const d = document;
    this.boite = d.createElement('div'); this.boite.className = 'mt-figure';
    this.toile = null;
    this.svg = creeSvg('svg'); this.svg.setAttribute('role', 'img'); this.svg.setAttribute('aria-label', description || 'Figure');
    this.defs = creeSvg('defs'); this.fond = creeSvg('g'); this.mains = creeSvg('g');
    this.svg.append(this.defs, this.fond, this.mains);
    this.et = d.createElement('div'); this.et.className = 'mt-etiquettes'; this.et.setAttribute('aria-hidden', 'true');
    this.jauge = d.createElement('div'); this.jauge.className = 'mt-jauge'; this.jauge.setAttribute('aria-hidden', 'true');
    this.boite.append(this.svg, this.et, this.jauge); hote.appendChild(this.boite);
    this.R = []; this.D = new Map(); this.L = []; this.x0 = this.y0 = this.fx = this.fy = 0; this.d = 1;
    this.mesure = this.mesure.bind(this);
  }
  /** Taille d'un texte. Deux nombres de même longueur partagent la même mesure. */
  mesure(tx, f) {
    const cle = `${f.taille}|${f.gras ? 1 : 0}${f.ital ? 1 : 0}${f.sans ? 1 : 0}|${f.largeur || ''}|${tx.replace(/\d/g, '0')}`;
    let m = f.sans ? null : MESURES.get(cle);
    if (m) return m;
    if (this.attend && !f.sans) { this.attend.set(cle, [tx, f]); return { w: f.taille * 0.5 * Math.min(12, tx.length), h: f.taille * 1.2 }; }
    const s = document.createElement('span'); format(s, f); s.innerHTML = html(tx); this.jauge.appendChild(s);
    m = { w: s.offsetWidth, h: s.offsetHeight }; this.jauge.removeChild(s);
    if (MESURES.size > 4000) MESURES.clear();
    if (!f.sans && (m.w || m.h)) MESURES.set(cle, m);
    return m;
  }
  /** Mesure en une fois tous les textes que demande `tour`, un dessin à blanc : la page n'est
      recalculée qu'une fois par figure, et non une fois par étiquette. */
  prevoit(tour) {
    const M = this.attend = new Map();
    try { tour(); } catch (_) { /* le vrai dessin dira l'erreur */ } finally { this.attend = null; }
    if (!M.size) return;
    const S = [...M].map(([cle, [tx, f]]) => { const s = document.createElement('span'); format(s, f); s.innerHTML = html(tx); return [cle, s]; });
    this.jauge.append(...S.map(x => x[1]));
    for (const [cle, s] of S) { const m = { w: s.offsetWidth, h: s.offsetHeight }; if (m.w || m.h) MESURES.set(cle, m); }
    this.jauge.replaceChildren();
  }
  cadre(x, y, w, h) {
    this.boite.style.width = w + 'px'; this.boite.style.height = h + 'px';
    this.svg.setAttribute('width', w); this.svg.setAttribute('height', h);
    this.vise(x, y, w, h, true);
    this.cale();
  }
  /** Le déplacement de caméra ne provoque aucune lecture de la disposition de la page. */
  vise(x, y, w, h, force = false) {
    if (!force && this.x0 === x && this.y0 === y) return;
    this.svg.setAttribute('viewBox', `${x} ${y} ${w} ${h}`);
    this.x0 = x; this.y0 = y; this.w = w; this.h = h; this.replacer = true;
  }
  /** Le dessin reste dans sa vue ; les marges ajoutées autour ne servent qu'aux étiquettes. */
  fenetre(v) {
    if (!v) { this.fond.removeAttribute('clip-path'); return; }
    if (!this.volet) { const id = `mtv${++volets}`; this.volet = creeSvg('clipPath'); this.volet.id = id; this.volet.append(creeSvg('rect')); this.svg.insertBefore(this.volet, this.fond); }
    const [x, y, w, h] = v, r = this.volet.firstChild; for (const [n, z] of [['x', x - 1], ['y', y - 1], ['width', w + 2], ['height', h + 2]]) r.setAttribute(n, z);
    this.fond.setAttribute('clip-path', `url(#${this.volet.id})`);
  }
  /* Décalage de la figure par rapport à la grille de pixels de l'écran (conteneur centré, zoom…). */
  cale() {
    const b = this.boite.getBoundingClientRect(), d = globalThis.devicePixelRatio || 1, reste = v => +(v - Math.round(v * d) / d).toFixed(3), fx = reste(b.left), fy = reste(b.top);
    if (this.d !== d || this.fx !== fx || this.fy !== fy) { this.d = d; this.fx = fx; this.fy = fy; this.replacer = true; return true; }
    return false;
  }
  /** En mouvement, une étiquette qui bouge glisse sans être arrondie au pixel ; à l'arrêt, elle s'y pose. */
  mouvement(oui) {
    if (this.enMouvement === oui) return; this.enMouvement = oui; this.boite.classList.toggle('mt-vif', oui);
    if (!oui) this.retourSVG();
    if (!oui) for (const l of this.L) if (l.libre) { l.libre = false; this.pose(l.el, l.e); }
  }
  /* Une étiquette se pose sur des pixels entiers : entre deux pixels, le texte serait flou. */
  pose(s, e, libre) {
    const x = e.x - this.x0, y = e.y - this.y0, z = e.z === undefined || e.z === 1 ? '' : ` scale(${e.z})`;
    if (e.rot) { s.style.transform = `translate(${x}px,${y}px) translate(-50%,-50%) rotate(${e.rot}deg)${z}`; return; }
    const m = e.w != null && e.h != null ? e : this.mesure(e.tx, e.fmt), d = this.d;
    if (libre) { s.style.transform = `translate(${(x - m.w / 2).toFixed(2)}px,${(y - m.h / 2).toFixed(2)}px)${z}`; return; }
    const net = (v, f) => +(Math.round((v + f) * d) / d - f).toFixed(3);
    s.style.transform = `translate(${net(x - m.w / 2, this.fx)}px,${net(y - m.h / 2, this.fy)}px)${z}`;
  }
  retourSVG() {
    if (!this.enGPU) return;
    compare(this.fond, this.R, this.enGPU);
    this.enGPU = null; this.fond.removeAttribute('visibility'); this.gpu.toile.hidden = true;
  }
  afficheFond(svg) {
    const nappe = this.enMouvement && this.acceleration !== false && !this.fond.hasAttribute('clip-path') && nappeSeule(svg);
    if (nappe && this.gpu !== null) {
      try {
        if (!this.gpu) this.gpu = accelere(this.boite, this.acceleration === true, () => {
          this.retourSVG(); this.gpu?.detruit(); this.gpu = null;
        });
        if (this.gpu?.dessine(nappe, this)) {
          if (!this.enGPU) { this.gpu.toile.hidden = false; this.fond.setAttribute('visibility', 'hidden'); }
          this.enGPU = svg; return;
        }
      } catch {
        this.retourSVG(); this.gpu?.detruit(); this.gpu = null;
      }
    }
    if (this.enGPU) { this.enGPU = svg; this.retourSVG(); }
    else compare(this.fond, this.R, svg);
  }
  affiche(scene) {
    const vus = new Set();
    for (const n of scene.defs) {
      if (vus.has(n.id)) continue; vus.add(n.id);
      const r = this.D.get(n.id);
      if (!r) { const q = monte(n); this.D.set(n.id, q); this.defs.appendChild(q.el); } else if (r.n !== n) { attributs(r.el, r.n.a, n.a); compare(r.el, r.e, n.e || []); r.n = n; }
    }
    for (const [id, r] of this.D) if (!vus.has(id)) { this.defs.removeChild(r.el); this.D.delete(id); }
    this.afficheFond(scene.svg);
    const E = scene.etiquettes, L = this.L;
    for (let i = 0; i < E.length; i++) {
      const e = E[i]; let l = L[i];
      if (!l) { const el = document.createElement('span'); this.et.appendChild(el); l = L[i] = { el, e: {} }; }
      const a = l.e; if (a === e && !this.replacer) continue; const s = l.el;
      if (a.tx !== e.tx || (a.mor && a.mor.r) !== (e.mor && e.mor.r)) { s.innerHTML = e.mor ? htmlTermes(e.mor.c ? e.mor.r.B : e.mor.r.A) : html(e.tx); l.termes = e.mor ? s.querySelectorAll('[data-p]') : null; }
      if (e.mor && a.mor !== e.mor) this.glisse(l.termes, e.mor, e.fmt);
      const reformate = !a.fmt || !memeFormat(a.fmt, e.fmt);
      if (reformate) format(s, e.fmt);
      if (a.coul !== e.coul) s.style.color = e.coul;
      if (a.tx !== e.tx) {
        s.classList.toggle('mt-nom', /^\$[A-Za-z](?:['′]+|_[0-9a-z])?\$$/.test(e.tx));
        s.classList.toggle('mt-valeur', /^(?:\\(?:small|scriptsize|footnotesize)\s*)?\$[-+]?[\d{},.]+\$$/.test(e.tx));
      }
      // Une caméra qui traverse le dessin laisse disparaître un mot avant de le couper.
      let op = e.op ?? 1;
      if (this.mobile && op > 0) {
        const x = e.x - this.x0, y = e.y - this.y0, z = (e.z ?? 1) / 2;
        const angle = (e.rot || 0) * Math.PI / 180, c = Math.abs(Math.cos(angle)), q = Math.abs(Math.sin(angle));
        const bord = Math.min(Math.min(x, this.w - x) - (e.w * c + e.h * q) * z, Math.min(y, this.h - y) - (e.h * c + e.w * q) * z);
        const u = borne01(bord / Math.max(6, e.h * 0.55));
        op *= u * u * (3 - 2 * u);
      }
      if (l.op !== op) { s.style.opacity = op < 1 ? op : ''; l.op = op; }
      if (a.part !== e.part) s.style.clipPath = e.part === undefined ? '' : ARABE.test(e.tx) ? `inset(-40% -8% -40% ${+(108 - 116 * e.part).toFixed(2)}%)` : `inset(-40% ${+(108 - 116 * e.part).toFixed(2)}% -40% -8%)`;
      if (this.replacer || a.x !== e.x || a.y !== e.y || a.z !== e.z || a.rot !== e.rot || a.tx !== e.tx || reformate || a.w !== e.w || a.h !== e.h) {
        if (this.enMouvement && Number.isFinite(a.x) && (this.replacer || a.x !== e.x || a.y !== e.y)) l.libre = true;
        this.pose(s, e, l.libre);
      }
      l.e = e;
    }
    this.replacer = false;
    while (L.length > E.length) this.et.removeChild(L.pop().el);
  }
  /** Chemin de chaque terme commun, de l'ancienne formule à la nouvelle : mesuré une fois par paire de formules. */
  routes(r, f) {
    const cle = `${f.taille}|${f.gras ? 1 : 0}`; let C = ROUTES.get(r); if (!C) ROUTES.set(r, (C = new Map())); if (C.has(cle)) return C.get(cle);
    const lit = T => { const s = document.createElement('span'); format(s, f); s.innerHTML = htmlTermes(T); this.jauge.appendChild(s); return s; }, a = lit(r.A), b = lit(r.B);
    const centre = s => { const q = s.getBoundingClientRect(); return [q.left + q.width / 2, q.top + q.height / 2]; }, place = s => { const [x, y] = centre(s), M = {}; for (const e of s.querySelectorAll('[data-p]')) { const q = e.getBoundingClientRect(); M[e.dataset.p] = [q.left - x, q.top - y]; } return M; };
    const pa = place(a), pb = place(b), R = r.P.map(([i, j, saute]) => ({ i, j, d: pa[i] && pb[j] ? [pa[i][0] - pb[j][0], pa[i][1] - pb[j][1]] : [0, 0], saute })); this.jauge.replaceChildren(); C.set(cle, R); return R;
  }
  /* Les termes communs glissent (en passant au-dessus s'ils changent de côté) ; les autres se fondent. */
  glisse(E, { r, c, u }, f) {
    const R = this.routes(r, f), M = new Map(R.map(q => [c ? q.j : q.i, q])), op = c ? borne01(1.6 * u - 0.6) : borne01(1 - 1.6 * u);
    for (const e of E) {
      const q = M.get(+e.dataset.p); if (!q || !c) { e.style.opacity = q ? 0 : op; continue; }
      const h = q.saute ? Math.sin(Math.PI * u) * f.taille * 1.1 : 0; e.style.left = f2(q.d[0] * (1 - u)) + 'px'; e.style.top = f2(q.d[1] * (1 - u) - h) + 'px';
    }
  }
  /** Toile pour les traces et les dessins libres, placée derrière la figure. */
  canevas(w, h) {
    if (!this.toile) { this.toile = document.createElement('canvas'); this.toile.className = 'mt-toile'; this.boite.insertBefore(this.toile, this.svg); }
    // Conserver la densité native, avec un plafond mémoire pour les très grands écrans.
    const r = densite(w, h);
    const W = Math.max(1, Math.round(w * r)), H = Math.max(1, Math.round(h * r));
    if (this.cw !== w || this.ch !== h || this.toile.width !== W || this.toile.height !== H) {
      this.cw = w; this.ch = h;
      this.toile.width = W; this.toile.height = H; this.toile.style.width = w + 'px'; this.toile.style.height = h + 'px';
      return true;
    }
    return false;
  }
}
const ARABE = /[\u0600-\u06ff]/;
const format = (s, f) => { s.style.fontSize = f.taille + 'px'; s.style.fontWeight = f.gras ? '700' : ''; s.style.fontStyle = f.ital ? 'italic' : ''; s.style.fontFamily = f.sans ? 'inherit' : ''; s.style.width = f.largeur ? f.largeur + 'px' : ''; s.style.whiteSpace = f.largeur ? 'normal' : ''; s.style.textAlign = f.align || ''; };
const memeFormat = (a, b) => a.taille === b.taille && a.gras === b.gras && a.ital === b.ital && a.sans === b.sans && a.largeur === b.largeur && a.align === b.align;
