/* Affichage SVG incrémental : seuls les éléments et attributs modifiés sont touchés.
   Une branche de scène identique (même objet) est sautée sans être parcourue. */
import { accelere, densite, nappeFond } from './gpu.js';
import { html, htmlTermes } from './texte.js';
import { Jauge, format, memeFormat } from './typographie.js';
export { oublieMesures } from './typographie.js';
import { borne01 } from './animation.js';
import { f2 } from './geometrie.js';
import { NET } from './etat.js';
const NS = 'http://www.w3.org/2000/svg';
const creeSvg = t => document.createElementNS(NS, t);
let volets = 0;

function attributs(el, av, ap) {
  for (const k in ap) { const v = ap[k]; if (av[k] !== v) { if (v === null || v === undefined) { if (av[k] !== null && av[k] !== undefined) el.removeAttribute(k); } else el.setAttribute(k, v); } }
  for (const k in av) if (!(k in ap) && av[k] !== null && av[k] !== undefined) el.removeAttribute(k);
}
/** Un trait horizontal ou vertical posé sur des pixels entiers : à cheval sur deux, il serait pâle et large. « crispEdges » n'y
    suffit plus, Chrome ne l'applique qu'aux fonds. Un trait ne glisse que de côté, d'un demi-pixel d'écran au plus.
    `grille` : [ox, oy, d], l'origine des pixels et leur nombre par unité. Renvoie le chemin et le glissement de son départ. */
export function surPixels(chemin, w, [ox, oy, d]) {
  if (/[^MLZ\d\s.e-]/.test(chemin)) return { d: chemin, x: 0, y: 0 };
  const t = Math.max(1, Math.round(w * d)) % 2 ? 0.5 : 0, pose = (v, o) => +((Math.round((v - o) * d - t) + t) / d + o).toFixed(3), pres = (a, b) => Math.abs(a - b) < 0.011; let g = null;
  const r = chemin.split('M').slice(1).map(q => {
    const V = q.replace('Z', '').split('L').map(p => p.trim().split(/\s+/).map(Number)), n = V.length, ferme = q.endsWith('Z');
    const voisin = (i, s) => { for (let j = i + s, c = 1; c < n; j += s, c++) { const z = ferme ? V[(j + n) % n] : V[j]; if (!z || !(pres(z[0], V[i][0]) && pres(z[1], V[i][1]))) return z; } };
    return 'M' + V.map((p, i) => {
      const L = [voisin(i, -1), voisin(i, 1)].filter(Boolean), z = [L.some(z => pres(z[0], p[0])) ? pose(p[0], ox) : p[0], L.some(z => pres(z[1], p[1])) ? pose(p[1], oy) : p[1]];
      g ??= { x: z[0] - p[0], y: z[1] - p[1] }; return z.join(' ');
    }).join('L') + (ferme ? 'Z' : '');
  }).join('');
  return { d: r, ...(g || { x: 0, y: 0 }) };
}
let grille = null, glisse = false; /* ceux de la figure affichée : `grille` est nulle quand la caméra bouge, `glisse` vaut vrai quand la figure bouge */
/** Cale un trait, ou la pointe qui le suit. Celui qui bouge glisse à sa vraie place et se pose à l'arrêt, comme une étiquette. */
function ajuste(r) {
  const n = r.n, q = grille && NET.get(n), m = q && (q.fixe || !glisse), suit = m && !!q.fut, a = suit ? q.fut : n.a, cle = m ? `${suit}|${a.d}|${a['stroke-width']}|${grille}` : '';
  if ((r.cle || '') === cle) return;
  const p = m && surPixels(a.d, +a['stroke-width'], grille);
  if (!suit && (m || !r.suit)) r.el.setAttribute('d', m ? p.d : a.d);
  if (suit && (p.x || p.y)) r.el.setAttribute('transform', `translate(${f2(p.x)} ${f2(p.y)})`); else if (r.suit) r.el.removeAttribute('transform');
  r.cle = cle; r.suit = suit;
}
const ajusteTout = R => { for (const r of R) { ajuste(r); ajusteTout(r.e); } };
function monte(n) {
  const el = creeSvg(n.t), r = { n, el, e: [] };
  attributs(el, {}, n.a);
  if (n.e) for (const x of n.e) { const q = monte(x); r.e.push(q); el.appendChild(q.el); }
  ajuste(r); return r;
}
function compare(parent, R, L) {
  const c = Math.min(R.length, L.length);
  for (let i = 0; i < c; i++) {
    const r = R[i], n = L[i];
    if (r.n === n) continue;
    if (r.n.t !== n.t) { const q = monte(n); parent.replaceChild(q.el, r.el); R[i] = q; continue; }
    attributs(r.el, r.n.a, n.a);
    if (n.e || r.e.length) compare(r.el, r.e, n.e || []);
    r.n = n; ajuste(r);
  }
  for (let i = R.length - 1; i >= c; i--) { parent.removeChild(R[i].el); R.length--; }
  for (let i = c; i < L.length; i++) { const q = monte(L[i]); R.push(q); parent.appendChild(q.el); }
}

export class Rendu {
  constructor(hote, description) {
    const d = document;
    this.boite = d.createElement('div'); this.boite.className = 'mt-figure';
    this.toile = null;
    this.svg = creeSvg('svg'); this.svg.setAttribute('role', 'img'); this.svg.setAttribute('aria-label', description || 'Figure');
    this.svg.setAttribute('stroke-miterlimit', 10); /* un angle aigu reste pointu, comme en TikZ ; SVG le couperait dès 29° */
    this.defs = creeSvg('defs'); this.fond = creeSvg('g'); this.mains = creeSvg('g');
    this.svg.append(this.defs, this.fond, this.mains);
    this.et = d.createElement('div'); this.et.className = 'mt-etiquettes'; this.et.setAttribute('aria-hidden', 'true');
    this.jauge = d.createElement('div'); this.jauge.className = 'mt-jauge'; this.jauge.setAttribute('aria-hidden', 'true');
    this.boite.append(this.svg, this.et, this.jauge); hote.appendChild(this.boite);
    this.R = []; this.D = new Map(); this.L = []; this.x0 = this.y0 = this.fx = this.fy = 0; this.d = 1;
    this.typographie = new Jauge(this.jauge);
    this.mesure = this.typographie.mesure;
  }
  prevoit(tour) { this.typographie.prevoit(tour); }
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
    this.decoupe = v;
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
    if (!oui) { this.retourSVG(); this.viseGrille(); }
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
  /** La grille de pixels de l'écran, vue de la figure : le navigateur pose lui-même le cadre SVG sur un pixel entier.
      Les traits déjà posés suivent quand elle change. */
  viseGrille() {
    grille = this.mobile ? null : [this.x0, this.y0, this.d]; glisse = !!this.enMouvement; const cle = `${grille}|${glisse}`;
    if (this.grille !== cle) { this.grille = cle; ajusteTout(this.R); if (this.devant) ajusteTout(this.devant); }
  }
  retourSVG() {
    if (!this.enGPU) return; this.viseGrille();
    compare(this.fond, this.R, this.enGPU);
    if (this.dessus) { this.dessus.remove(); this.dessus = null; this.devant = null; }
    this.enGPU = null; this.fond.removeAttribute('visibility'); this.gpu.toile.hidden = true;
  }
  /** Garder les traits devant la nappe, sous les points manipulables et le texte.
      Le groupe SVG complet reste en réserve pour la pause et l'impression. */
  afficheDessus(liste) {
    if (!this.dessus) {
      if (!liste.length) return;
      this.dessus = creeSvg('g'); this.devant = [];
      this.svg.insertBefore(this.dessus, this.mains);
    }
    const clip = this.fond.getAttribute('clip-path');
    if (clip !== this.dessus.getAttribute('clip-path')) {
      if (clip) this.dessus.setAttribute('clip-path', clip);
      else this.dessus.removeAttribute('clip-path');
    }
    compare(this.dessus, this.devant, liste);
  }
  afficheFond(svg) {
    const plan = this.enMouvement && this.acceleration !== false && this.gpu !== null && nappeFond(svg);
    if (plan) {
      try {
        if (!this.gpu) this.gpu = accelere(this.boite, this.acceleration === true, () => {
          this.retourSVG(); this.gpu?.detruit(); this.gpu = null;
        }, () => this.retourSVG());
        if (this.gpu?.dessine(plan.nappe, this)) {
          if (!this.enGPU) { this.gpu.toile.hidden = false; this.fond.setAttribute('visibility', 'hidden'); }
          this.enGPU = svg;
          this.afficheDessus(plan.dessus);
          return;
        }
      } catch {
        this.retourSVG(); this.gpu?.detruit(); this.gpu = null;
      }
    }
    if (this.enGPU) { this.enGPU = svg; this.retourSVG(); }
    else compare(this.fond, this.R, svg);
  }
  affiche(scene) {
    const vus = new Set(); this.viseGrille();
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
      if (a.repere !== e.repere) s.classList.toggle('mt-gradue', e.repere?.[1] === ':');
      if (a.lisere !== e.lisere) { s.classList.toggle('mt-detache', !!e.lisere); s.style.setProperty('--mt-lisere', e.lisere || ''); }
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
  /* Les termes communs glissent (en passant au-dessus s'ils changent de côté) ; les autres se fondent. */
  glisse(E, { r, c, u }, f) {
    const R = this.typographie.routes(r, f), M = new Map(R.map(q => [c ? q.j : q.i, q])), op = c ? borne01(1.6 * u - 0.6) : borne01(1 - 1.6 * u);
    for (const e of E) {
      const q = M.get(+e.dataset.p); if (!q || !c) { e.style.opacity = q ? 0 : op; continue; }
      const h = q.saute ? Math.sin(Math.PI * u) * f.taille * 1.1 : 0; e.style.left = f2(q.d[0] * (1 - u)) + 'px'; e.style.top = f2(q.d[1] * (1 - u) - h) + 'px';
    }
  }
  efface() { const c = this.toile?.getContext('2d'); if (c) { c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, this.toile.width, this.toile.height); } }
  /** Toile pour les traces, les images et les dessins libres, placée derrière la figure. */
  canevas(w, h) {
    if (!this.toile) { this.toile = document.createElement('canvas'); this.toile.className = 'mt-toile'; this.boite.insertBefore(this.toile, this.gpu?.toile || this.svg); }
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
