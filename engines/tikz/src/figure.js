/* Figure interactive : relie le code TikZ, les réglages, les points mobiles et le temps. */
import { compile, FONCTIONS, ErreurTikz } from './expression.js';
import { palette, NOMS_COULEURS } from './couleurs.js';
import { Interprete } from './interprete.js';
import { Env } from './etat.js';
import { Rendu, oublieMesures } from './rendu.js';
import { directives } from './directives.js';
import { scenario, chronologie } from './animation.js';
import { objectif, trajetCamera, parcoursCamera } from './camera.js';
import { Simulation } from './simulation.js';
import { html } from './texte.js';
import { versLatex, equivalents } from './latex.js';
import { protege } from './protection.js';
import { cles, coeurPret, lisibilite, place } from './coeur.js';

let compteur = 0;
const NS = 'http://www.w3.org/2000/svg';
const h = (t, c, p, x) => { const e = document.createElement(t); if (c) e.className = c; if (x !== undefined) e.innerHTML = x; if (p) p.appendChild(e); return e; };
const calme = () => typeof matchMedia === 'function' && matchMedia('(prefers-reduced-motion: reduce)').matches;
const borne = (x, a, b) => Math.max(a, Math.min(b, x));
const lumi = c => { const m = /rgba?\(([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:[,\s/]+([\d.]+))?/.exec(c || ''); return m && m[4] !== '0' ? (0.299 * m[1] + 0.587 * m[2] + 0.114 * m[3]) / 255 : null; };

export class Figure {
  constructor(hote, o = {}) {
    if (typeof o === 'string') o = { code: o };
    this.o = { police: 14, hauteurMax: 460, theme: 'auto', commandes: true, pauseHorsEcran: true, ...o };
    this.hote = hote; this.ecouteurs = new Map(); this.V = Object.create(null); this.P = {}; this.prefixe = 'mt' + ++compteur;
    this.racine = h('div', 'mt', hote); this.r = new Rendu(this.racine, o.description); this.r.acceleration = o.gpu;
    this.message = h('p', 'mt-erreur', this.racine); this.message.hidden = true; this.message.setAttribute('role', 'alert');
    this.lignes = h('div', 'mt-affichage', this.racine); this.commandes = h('div', 'mt-commandes', this.racine); this.barre = h('div', 'mt-barre', this.racine); this.buts = h('ul', 'mt-missions', this.racine);
    this.it = new Interprete({ palette: palette('clair'), mesure: this.r.mesure, police: this.o.police, prefixe: this.prefixe });
    this.env = { lire: n => this.lire(n), fonction: () => undefined, alea: () => this.alea(), radians: false };
    this.visible = true; this.enMarche = false; this.temps = { rendu: 0, images: 0, fps: 0, support: 'svg' }; this.pile = 0;
    for (const t of ['change', 'mission', 'fin', 'erreur', 'rendu']) { const f = o['on' + t[0].toUpperCase() + t.slice(1)]; if (f) this.sur(t, f); }
    this.lisTheme();
    this.remplace(this.o.code || '');
    this.observe();
  }

  /* ---------- code ---------- */
  /** Change le code. Les réglages et points de même nom gardent leur valeur. */
  remplace(code) {
    const avant = { V: this.V, P: this.P }, premier = this.code === undefined;
    this.code = code; clearTimeout(this.finGeste); this.geste = false; this.pause(true); this.arrete();
    try {
      this.D = directives(code);
      this.base = null;
      this.decalages = new Map(); this.instantPose = null;
      this.objectif = this.D.camera ? objectif(this.D.camera) : null;
      this.cadrage = null;
      this.V = Object.create(null); this.P = {}; this.calc = Object.create(null); this.actif = new Set();
      this.semence = this.D.graine >>> 0; this.graineFigure = this.D.graine;
      for (const n in this.o.variables || {}) this.V[n] = this.o.variables[n];
      for (const [n, s] of this.D.calculs) this.calc[n] = compile(s);
      for (const c of [...this.D.bascules, ...this.D.choix, ...this.D.curseurs]) { this.V[c.n] = compile(c.v)(this.env); this.defaut = this.defaut || {}; if (!premier && typeof avant.V[c.n] === 'number' && this.dernieres && this.dernieres.includes(c.n)) this.V[c.n] = avant.V[c.n]; }
      this.dernieres = [...this.D.bascules, ...this.D.choix, ...this.D.curseurs].map(c => c.n);
      for (const p of this.D.points) { this.P[p.n] = { d: p, p: [0, 0] }; const v = !premier && avant.P[p.n] ? avant.P[p.n].p : [compile(p.x)(this.env), compile(p.y)(this.env)]; this.contraint(p.n, v, true); }
      this.sim = this.D.simulation ? new Simulation(this.D, this.V, this.env) : null;
      if (this.sim) { this.sim.init(); this.sim.surDiscret = () => this.echantillonne(true); }
      this.traces = this.D.traces.map(t => ({ ...t, fx: t.x && compile(t.x), fy: t.y && compile(t.y), fs: t.si && compile(t.si), p: [], dessine: 0 }));
      this.echantillonne();
      if (this.D.description) this.r.svg.setAttribute('aria-label', this.D.description);
      this.construis();
      this.boite = null;
    } catch (e) { return this.erreur(e); }
    this.taille(true);
    if (this.D.depart && !calme()) this.joue();
    return this;
  }

  /* ---------- variables ---------- */
  lire(n) {
    const v = this.V[n]; if (v !== undefined) return v;
    const f = this.calc && this.calc[n], m = this.memo;
    if (!f) return undefined;
    if (m && n in m) return m[n];
    if (this.actif.has(n)) throw new ErreurTikz(`Calcul circulaire : ${n}`);
    this.actif.add(n); try { const r = f(this.env); if (m) m[n] = r; return r; } finally { this.actif.delete(n); }
  }
  /** Le temps d'une lecture d'ensemble, chaque calcul ne se fait qu'une fois. */
  ensemble(f) { const m = this.memo; this.memo = Object.create(null); try { return f(); } finally { this.memo = m; } }
  alea() { let a = (this.semence = (this.semence + 0x6D2B79F5) | 0), t = Math.imul(a ^ (a >>> 15), 1 | a); t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t; return ((t ^ (t >>> 14)) >>> 0) / 4294967296; }
  /** Valeurs actuelles, calculs compris. */
  get variables() { return this.ensemble(() => { const r = { ...this.V }; for (const n in this.calc) r[n] = this.lire(n); return r; }); }
  get points() { const r = {}; for (const n in this.P) r[n] = this.P[n].p.slice(); return r; }
  /** Fixe des variables ou des points : fig.regle({ a: 2, M: [1, 3] }). */
  regle(v) { for (const n in v) { if (Array.isArray(v[n])) { if (this.P[n]) this.contraint(n, v[n]); } else this.V[n] = v[n]; } this.manipule(); this.emet('change', this.variables); return this; }
  /**
   * Anime vers de nouvelles valeurs ; renvoie une promesse, tenue à l'arrivée ou à l'arrêt.
   * v : { a: 5 }, ou une suite de temps « u=1, v=1 ~cascade | k=2 ~rebond 0.8s ».
   */
  anime(v, ms) {
    const suite = typeof v === 'string' ? scenario(v) : Array.isArray(v) ? v : [{ v, duree: ms ?? 700 }], noms = new Set(suite.flatMap(s => Object.keys(s.v || {}))), a = {};
    this.arrete();
    for (const n of noms) { if (this.P[n]) a[n] = this.P[n].p.slice(); else { const x = suite.find(s => s.v && n in s.v).v[n]; if (!Array.isArray(x)) a[n] = +this.V[n] || 0; } }
    const c = chronologie(suite, a, ms ?? 1200);
    if (calme() || ms <= 0 || !c.duree) { this.regle(c.fin); return Promise.resolve(this); }
    return this.lance(c);
  }
  lance(c, cadrer) {
    return new Promise(ok => { this.film = { c, cadrer, t: 0, ok, marche: false }; this.reprend(); });
  }
  /** Suspend le mouvement en cours, à l'instant près. */
  suspend() {
    const f = this.film;
    if (f && f.marche) {
      f.marche = false; cancelAnimationFrame(f.image); clearTimeout(f.delai);
      if (f.repos != null) { f.t += Math.min(f.c.repos(f.t), performance.now() - f.repos); f.repos = null; }
      this.mouvement();
    }
    return this;
  }
  /** Reprend un mouvement suspendu ; faux s'il n'y en a pas. */
  reprend() {
    const f = this.film; if (!f || this.mort) return false; if (f.marche) return true; f.marche = true; f.der = 0; this.mouvement();
    const pas = t => {
      if (!f.marche) return; if (f.der) f.t += Math.min(64, Math.max(0, t - f.der)); f.der = t; /* un ralentissement ne fait pas sauter la figure */
      if (!this.passe(f)) return;
      const r = f.c.repos(f.t);
      if (r > 80) {
        f.repos = performance.now();
        f.delai = setTimeout(() => { f.repos = null; f.t += r; f.der = 0; f.image = requestAnimationFrame(pas); }, r);
      } else f.image = requestAnimationFrame(pas);
    };
    f.image = requestAnimationFrame(pas); return true;
  }
  /* Dessine l'instant du film ; faux quand il est terminé. */
  passe(f) {
    const fini = f.t >= f.c.duree, v = fini ? f.c.fin : f.c.a(f.t); let change = false;
    if (f.cadrer) { f.cadrer(v.u); change = true; }
    else for (const n in v) { if (Array.isArray(v[n])) { if (this.P[n]) change = this.contraint(n, v[n]) || change; } else if (this.V[n] !== v[n]) { this.V[n] = v[n]; change = true; } }
    if (change) this.dessine();
    if (this.film !== f || !f.marche) return false;
    if (!fini && this.message.hidden) return true;
    this.arrete(); this.emet('change', this.variables); return false;
  }
  /** Abandonne le mouvement en cours : la figure reste où elle est. */
  arrete() { const f = this.film; if (!f) return this; this.suspend(); this.film = null; f.ok(this); return this; }

  /* ---------- caméra ---------- */
  get vueCamera() {
    if (!this.base) return null;
    const r = this.D.rotation, p = { x: (this.ox + this.W / 2) / this.k, y: -(this.oy + this.H / 2) / this.k, zoom: this.k / this.base.k };
    if (r) p.azimut = this.V[r.az];
    if (r?.el) p.elevation = this.V[r.el];
    return p;
  }
  /** Travelling et orbite partagent la chronologie du film, y compris pause et reprise.
      Une cible nulle rend la main au cadrage du code. */
  camera(cible, ms = 800) {
    if (!this.base || this.mort) return Promise.resolve(this);
    if (!Number.isFinite(ms)) throw new ErreurTikz('Durée de caméra incorrecte.');
    const depart = this.vueCamera, r = this.D.rotation;
    const plans = Array.isArray(cible);
    const trajet = plans ? parcoursCamera(depart, cible, Math.max(0, ms))
      : trajetCamera(depart, cible ?? (this.objectif ? this.objectif(this.env) : this.base));
    this.arrete();
    const cadrer = u => {
      const p = trajet(u);
      if (p.azimut !== undefined) this.V[r.az] = p.azimut;
      if (p.elevation !== undefined) this.V[r.el] = p.elevation;
      this.cadrage = u === 1 && cible == null ? null : p;
    };
    if (calme() || ms <= 0) { cadrer(1); this.dessine(); this.emet('change', this.variables); return Promise.resolve(this); }
    return this.lance(chronologie([{ v: { u: 1 }, duree: ms, allure: plans ? "lineaire" : "lisse" }], { u: 0 }), cadrer);
  }
  /** Reprojection à l'échelle finale. Les fontes, tracés et poignées restent en pixels CSS. */
  projette() {
    const b = this.base, p = this.cadrage || (this.objectif && this.objectif(this.env));
    const k = p ? b.k * p.zoom : b.k, x = p ? p.x * k - this.W / 2 : b.ox, y = p ? -p.y * k - this.H / 2 : b.oy;
    if (this.r.mobile !== !!p) {
      this.r.mobile = !!p; this.r.replacer = true;
      this.r.boite.classList.toggle('mt-camera', !!p);
    }
    if (this.k === k && this.ox === x && this.oy === y) return;
    this.k = k; this.ox = x; this.oy = y; this.effaceToile = true;
    this.r.vise(x, y, this.W, this.H);
    const [g, h, d, bas] = this.marge;
    if (g + h + d + bas > 0) this.r.fenetre([x + g, y + h, this.W - g - d, this.H - h - bas]);
  }

  /* ---------- points contraints ---------- */
  repere(s) { s = s.trim(); if (s[0] === '(') { const i = s.slice(1, -1).split(','); return [compile(i[0])(this.env), compile(i[1])(this.env)]; } if (this.P[s]) return this.P[s].p; const q = this.scene && this.scene.points.get(s); if (q) return q.p; return [0, 0]; }
  contraint(n, p, init) {
    const Q = this.P[n], d = Q.d, c = d.c; let [x, y] = p;
    const pas = d.pas ? compile(d.pas)(this.env) : 0, cran = v => (pas ? Math.round(v / pas) * pas : v);
    if (c) {
      if (c.t === 'cercle') { const o = this.repere(c.a), R = Math.abs(compile(c.r)(this.env)); let a = Math.atan2(y - o[1], x - o[0]); if (d.angles) { const s = (2 * Math.PI) / d.angles; a = Math.round(a / s) * s; } Q.u = a; x = o[0] + R * Math.cos(a); y = o[1] + R * Math.sin(a); } else if (c.t === 'segment' || c.t === 'droite') { const a = this.repere(c.a), b = this.repere(c.b), u = [b[0] - a[0], b[1] - a[1]], n2 = u[0] ** 2 + u[1] ** 2 || 1; let t = ((x - a[0]) * u[0] + (y - a[1]) * u[1]) / n2; if (c.t === 'segment') t = borne(t, 0, 1); Q.u = t; x = a[0] + t * u[0]; y = a[1] + t * u[1]; } else if (c.t === 'courbe') { x = cran(x); if (d.dans) x = borne(x, compile(d.dans[0])(this.env), compile(d.dans[1])(this.env)); Q.u = x; const g = this.V.x; this.V.x = x; y = compile(c.f)(this.env); if (g === undefined) delete this.V.x; else this.V.x = g; } else if (c.t === 'axe') { const B = d.dans && (c.a === 'y' && d.dans[2] !== undefined ? d.dans.slice(2) : d.dans).slice(0, 2).map(s => compile(s)(this.env)), dansB = v => (B ? borne(v, B[0], B[1]) : v); if (c.a === 'x') { x = dansB(cran(x)); y = 0; } else { x = 0; y = dansB(cran(y)); } Q.u = c.a === 'x' ? x : y; }
    } else { x = cran(x); y = cran(y); }
    if (d.dans && !c) { x = borne(x, compile(d.dans[0])(this.env), compile(d.dans[1])(this.env)); if (d.dans[2] !== undefined) y = borne(y, compile(d.dans[2])(this.env), compile(d.dans[3])(this.env)); }
    if (!init && this.vue && !c) { const [a, b, e, f] = this.vue; x = borne(x, a, b); y = borne(y, e, f); }
    if (!isFinite(x) || !isFinite(y)) return false;
    const change = Q.p[0] !== x || Q.p[1] !== y; Q.p = [x, y]; this.V[n + 'x'] = x; this.V[n + 'y'] = y; return change;
  }
  /* Un point lié suit son support quand celui-ci change. */
  resous() {
    for (const n in this.P) { const Q = this.P[n], c = Q.d.c; if (!c || Q.u === undefined) continue; let p = Q.p; if (c.t === 'cercle') { const o = this.repere(c.a), R = Math.abs(compile(c.r)(this.env)); p = [o[0] + R * Math.cos(Q.u), o[1] + R * Math.sin(Q.u)]; } else if (c.t === 'segment' || c.t === 'droite') { const a = this.repere(c.a), b = this.repere(c.b); p = [a[0] + Q.u * (b[0] - a[0]), a[1] + Q.u * (b[1] - a[1])]; } else if (c.t === 'courbe') p = [Q.u, 0]; else continue; const m = Q.u; this.contraint(n, p, true); if (c.t !== 'courbe') Q.u = m; }
  }

  /* ---------- dessin ---------- */
  /** Le film, la simulation et le geste peuvent se chevaucher. On ne recale
      les glyphes sur la grille de pixels qu'une fois tous les mouvements finis. */
  mouvement() {
    const actif = !!(this.geste || this.enMarche || this.film?.marche);
    this.r.mouvement(actif);
    if (!actif && this.scene?.etiquettes.at(-1)?.sortie) {
      // Garder la pose qui domine à la pause, y compris dans la mémoire du suivi.
      const etiquettes = this.scene.etiquettes.filter(e => !e.sortie), C = cles(etiquettes);
      for (const q of this.scene.etiquettes.slice(etiquettes.length)) {
        const i = q.sortieDe, e = etiquettes[i], d = this.decalages.get(C[i]);
        const visible = q.op > e.op ? q : e;
        etiquettes[i] = { ...e, x: visible.x, y: visible.y, op: e.original, original: undefined };
        if (d) this.decalages.set(C[i], [d[0] + visible.x - e.x, d[1] + visible.y - e.y]);
      }
      this.scene = { ...this.scene, etiquettes };
      this.r.affiche(this.scene);
    }
    if (!actif) { this.debutMesure = null; this.temps.support = 'svg'; }
  }
  mesureCadence(t) {
    if (!this.r.enMouvement) return;
    if (this.debutMesure == null || t - this.dernierRendu > 250) {
      this.debutMesure = t; this.nbRendus = 0;
    } else if (t > this.dernierRendu) {
      this.nbRendus++;
      if (t - this.debutMesure >= 250) {
        this.temps.fps = Math.round(10000 * this.nbRendus / (t - this.debutMesure)) / 10;
        this.debutMesure = t; this.nbRendus = 0;
      }
    }
    this.dernierRendu = t;
    this.temps.support = this.r.enGPU ? 'webgl2' : 'svg';
  }
  manipule() {
    if (this.mort) return;
    if (calme()) { this.marque(); return; }
    this.geste = true; this.mouvement(); this.marque();
    clearTimeout(this.finGeste);
    this.finGeste = setTimeout(() => { this.geste = false; this.mouvement(); }, 100);
  }
  /** Demande un dessin à la prochaine image. Plusieurs demandes n'en font qu'une. */
  marque() { if (this.attente || this.mort) return; this.attente = requestAnimationFrame(() => { this.attente = 0; this.dessine(); }); }
  /* ---------- étiquettes ---------- */
  /** Les états à montrer : ceux que donne la page (ses étapes), sinon les réglages au départ, à leurs deux bouts. */
  lesEtats() {
    const E = [...(this.o.etats || [])], fin = E.at(-1) || {};
    if (!E.length) E.push({});
    for (const c of this.D.curseurs.slice(0, 3)) for (const b of [c.min, c.max]) { try { E.push({ ...fin, [c.n]: compile(b)(this.env) }); } catch (_) { /* borne qui dépend d'un autre réglage */ } }
    if (this.D.simulation || (this.D.rotation && !this.o.etats?.length)) E.length = 1;
    return E.slice(0, 12);
  }
  /** Dessine à blanc chaque état, puis remet la figure comme elle était. */
  scenes(k) {
    const V = this.V, P = {}, g = this.semence, R = []; for (const n in this.P) P[n] = { p: this.P[n].p, u: this.P[n].u };
    try {
      for (const e of this.lesEtats()) {
        this.V = Object.assign(Object.create(null), V); for (const n in P) Object.assign(this.P[n], P[n]);
        for (const n in e) if (!Array.isArray(e[n])) this.V[n] = e[n]; else if (this.P[n]) this.contraint(n, e[n], true);
        try { this.resous(); R.push(this.it.rend(this.code, { k, variables: this.variables, points: Object.fromEntries(Object.entries(this.P).map(([n, q]) => [n, q.p])), graine: this.graineFigure })); } catch (_) { /* un réglage extrême peut être impossible : le vrai dessin dira l'erreur */ }
      }
    } finally { this.V = V; for (const n in P) Object.assign(this.P[n], P[n]); this.semence = g; this.resous(); }
    return R;
  }
  /* Le coin haut droit que la page garde pour un bouton (`reserve`, en px), dans le repère de la figure. */
  coin(L, v, k, m) { const c = this.o.reserve && this.o.reserve(); if (!c || !(c.w > 0 && c.h > 0)) return null; const x = v[1] * k + m[2] + Math.max(0, (L - (v[1] - v[0]) * k - m[0] - m[2]) / 2), y = -v[3] * k - m[1]; return [x - c.w, y - 40, x + 40, y + c.h]; }
  clarteFond() { return lumi(this.pal.couleur('white')) ?? 1; }
  /**
   * Cherche une place lisible à chaque étiquette, la même à toutes les étapes. S'il en reste une
   * coupée par le bord, la figure rétrécit un peu et le cadre s'agrandit : un mot n'est jamais coupé.
   */
  arrange(L, Hm) {
    if (!coeurPret() || this.o.etiquettes === 'fixes' || this.D.etiquettes === 'fixes' || !this.vue) return;
    const v = this.vue, w = v[1] - v[0], q = v[3] - v[2], k0 = this.k, police = this.o.police, papier = this.clarteFond(); let k = k0, m = [0, 0, 0, 0], r = null;
    for (let tour = 0; tour < 4; tour++) {
      const S = this.scenes(k); if (!S.length || !S.some(s => s.etiquettes.length)) break;
      r = place(S, [v[0] * k, -v[3] * k, v[1] * k, -v[2] * k], this.it.police, papier, this.coin(L, v, k, m)); if (!r) return;
      m = r.marges.map(x => (x > 1 ? Math.ceil(x + 2) : 0));
      const z = Math.min((L - m[0] - m[2]) / (w * k), (Math.max(Hm, q * k0) - m[1] - m[3]) / (q * k)); if (z >= 0.997 || tour === 3) break;
      /* un peu sur la figure, un peu sur le texte ; jamais un texte trop petit pour être lu */
      const p = Math.max(Math.min(police, 13), this.it.police * Math.max(0.9, Math.sqrt(z))); if (z < 0.95 && p < this.it.police - 0.2) { this.it.police = p; this.it.oublie(); }
      k = Math.max(0.68 * k0, k * z * 0.998);
    }
    if (!r) return;
    this.poses = r.poses.size ? r.poses : null; this.k = k;
    const [g, h, d, b] = m; if (k !== k0 || g + h + d + b > 0) {
      this.marge = m; this.ox = v[0] * k - g; this.oy = -v[3] * k - h; this.W = Math.min(L, w * k + g + d); this.H = q * k + h + b;
      this.r.cadre(this.ox, this.oy, this.W, this.H); if (g + h + d + b > 0) this.r.fenetre([v[0] * k, -v[3] * k, w * k, q * k]);
    }
  }
  /* La scène dessinée, chaque étiquette à la place trouvée par le cœur. */
  pose(s) {
    if (!this.poses) return s;
    const C = cles(s.etiquettes), M = (this.deplacees ||= new WeakMap());
    return { ...s, etiquettes: s.etiquettes.map((e, i) => { const p = this.poses.get(C[i]); if (!p) return e; let r = M.get(e); if (!r || r.p !== p) M.set(e, (r = { p, e: { ...e, x: e.x + p.x, y: e.y + p.y, vAuteur: e.v, v: e.v && [e.v[0] + p.x, e.v[1] + p.y] } })); return r.e; }) };
  }
  finition(s, instant) {
    const dt = this.instantPose == null ? 16.67 : instant - this.instantPose;
    return protege(this.pose(s), {
      cadre: [this.ox, this.oy, this.ox + this.W, this.oy + this.H],
      papier: this.clarteFond(), mobile: this.r.mobile,
      fixes: this.o.etiquettes === 'fixes' || this.D.etiquettes === 'fixes',
      memoire: instant == null ? null : this.decalages,
      dt: this.r.enMouvement ? borne(dt, 1, 40) : 0
    });
  }
  /** Ce qu'un élève voit, toutes étapes comprises : { traits, etiquettes, coupees, superposees, barrees }. Null sans le cœur. */
  lisibilite() { if (!this.k) return null; return lisibilite(this.scenes(this.k).map(s => this.finition(s)), [this.ox, this.oy, this.ox + this.W, this.oy + this.H], this.it.police, this.clarteFond()); }

  /* Hors écran, un changement attend ; une nouvelle taille non : le cadre a déjà changé (impression, rotation). */
  dessine(force) {
    if (!this.k || !this.base || this.mort) return;
    if (!force && !this.visible && this.scene) { this.enRetard = true; return; }
    const t0 = performance.now();
    try {
      this.resous();
      this.projette();
      const pts = {}; for (const n in this.P) pts[n] = this.P[n].p;
      this.scene = this.finition(this.it.rend(this.code, { k: this.k, variables: this.variables, points: pts, graine: this.graineFigure }), t0);
      this.instantPose = t0;
      this.r.affiche(this.scene);
      this.poseMains(); this.dessineTraces(); this.metsAJour();
      if (!this.message.hidden) this.message.hidden = true;
    } catch (e) { this.erreur(e); return; }
    const d = performance.now() - t0; this.temps.rendu = this.temps.images ? this.temps.rendu * 0.9 + d * 0.1 : d; this.temps.images++;
    this.mesureCadence(t0);
    this.emet('rendu', this.scene);
  }
  erreur(e) {
    const connue = e && e.name === 'ErreurTikz', m = connue ? e.message : e instanceof RangeError ? 'Une définition s’appelle elle-même.' : 'Figure impossible à dessiner.';
    if (!connue && !(e instanceof RangeError) && typeof console !== 'undefined') console.error(e);
    this.message.textContent = connue && e.ligne && this.code.includes('\n') ? `Ligne ${e.ligne} : ${m}` : m; this.message.hidden = false; this.pause(true);
    try { if (this.k && this.maj) { this.poseMains(); this.ensemble(() => { for (const f of this.maj) f(); }); } } catch (_) { /* les réglages suivront au prochain dessin réussi */ }
    this.emet('erreur', e); return this;
  }
  lisTheme() {
    let th = this.o.theme; const st = getComputedStyle(this.hote), remplace = { ...(this.o.couleurs || {}) };
    if (th === 'auto') { const l = lumi(st.color); th = l !== null && l > 0.6 ? 'sombre' : 'clair'; }
    for (const n of NOMS_COULEURS) { const v = st.getPropertyValue('--mt-' + n).trim(); if (v && !remplace[n]) remplace[n] = v; }
    const enc = st.getPropertyValue('--mt-encre').trim(), pap = st.getPropertyValue('--mt-papier').trim(); if (enc && !remplace.black) remplace.black = enc;
    if (!remplace.white) { let f = pap; for (let e = this.hote; !f && e; e = e.parentElement) { const c = getComputedStyle(e).backgroundColor; if (lumi(c) !== null) f = c; } if (f) remplace.white = f; }
    const p = palette(th, remplace); if (this.pal && this.pal.signature === p.signature) return false;
    this.pal = p; this.it.pal = p; this.it.oublie(); this.racine.dataset.theme = th; this.racine.style.setProperty('--mt-accent', p.couleur('blue')); this.racine.style.setProperty('--mt-lisere', p.couleur('white')); return true;
  }
  /** Relit le thème de la page, ou en impose un : 'clair', 'sombre', 'auto'. */
  theme(t) { if (t) this.o.theme = t; if (this.lisTheme()) { for (const c of this.traces || []) c.dessine = 0; this.effaceToile = true; this.marque(); } return this; }

  /* ---------- taille ---------- */
  taille(force) {
    const L = this.racine.clientWidth; if (!L || this.mort) return;
    if (!force && L === this.largeur) return;
    this.largeur = L; this.poses = null; this.marge = [0, 0, 0, 0]; this.r.fenetre(null); if (this.it.police !== this.o.police) { this.it.police = this.o.police; this.it.oublie(); } const Hm = Math.max(140, Math.min(this.o.hauteurMax, (globalThis.innerHeight || 900) * 0.72)), D = this.D; if (!D) return;
    const v = this.o.vue || D.vue;
    if (v) { const w = v[1] - v[0], q = v[3] - v[2]; this.k = Math.min(L / w, Hm / q, this.o.echelleMax || Infinity); this.vue = v; this.r.cadre(v[0] * this.k, -v[3] * this.k, w * this.k, q * this.k); this.W = w * this.k; this.H = q * this.k; this.ox = v[0] * this.k; this.oy = -v[3] * this.k; this.prevoit(this.k); this.arrange(L, Hm); this.recadre(); this.dessine(true); return; }
    /* vue automatique : l'échelle de LaTeX, réduite si la figure est trop large */
    let k = this.o.police * 2.845 * (this.o.echelle || 1); const m = 6;
    try {
      const mes = k0 => { const pts = {}; for (const n in this.P) pts[n] = this.P[n].p; this.resous(); return this.it.rend(this.code, { k: k0, variables: this.variables, points: pts, graine: this.graineFigure }); };
      this.prevoit(k); let b = mes(k).boite || [0, 0, 60, 40];
      for (const n in this.P) { const p = this.P[n].p; b = [Math.min(b[0], p[0] * k - 14), Math.min(b[1], -p[1] * k - 14), Math.max(b[2], p[0] * k + 14), Math.max(b[3], -p[1] * k + 14)]; }
      for (let i = 0; i < 5; i++) { const w = b[2] - b[0] + 2 * m, q = b[3] - b[1] + 2 * m, r = Math.min((L - 1) / w, Hm / q); if (r >= 1 && (i || r < 1.02 || this.o.agrandir === false)) break; const z = r >= 1 ? Math.min(r, 1.25) : r * 0.985; k *= z; b = mes(k).boite || b; if (r >= 1) { const w2 = b[2] - b[0] + 2 * m; if (w2 <= L) break; } }
      this.k = k; this.ox = Math.floor(b[0] - m); this.oy = Math.floor(b[1] - m); this.W = Math.min(L, Math.ceil(b[2] - b[0] + 2 * m)); this.H = Math.ceil(b[3] - b[1] + 2 * m);
      this.vue = [this.ox / k, (this.ox + this.W) / k, -(this.oy + this.H) / k, -this.oy / k]; this.r.cadre(this.ox, this.oy, this.W, this.H); this.arrange(L, Hm); this.recadre();
    } catch (e) { this.erreur(e); return; }
    this.dessine(true);
  }
  /* Avant le premier dessin, un tour à blanc relève les textes à mesurer. */
  prevoit(k) {
    if (this.scene) return;
    this.r.prevoit(() => { this.resous(); const pts = {}; for (const n in this.P) pts[n] = this.P[n].p; this.it.rend(this.code, { k, variables: this.variables, points: pts, graine: this.graineFigure }); });
    this.it.oublie();
  }
  recadre() {
    this.base = { k: this.k, ox: this.ox, oy: this.oy, x: (this.ox + this.W / 2) / this.k, y: -(this.oy + this.H / 2) / this.k, zoom: 1 };
    if (this.traces?.length || this.peintre) this.r.canevas(this.W, this.H);
    for (const t of this.traces || []) t.dessine = 0;
    this.effaceToile = true;
  }

  /* ---------- traces ---------- */
  echantillonne(discret) {
    const aDiscret = this.D.chaque.length > 0 && !this.D.derive.length;
    if (aDiscret && !discret && this.sim && this.V.t > 0) return;
    for (const t of this.traces || []) {
      if (!t.fx) continue; if (t.fs && !t.fs(this.env)) { if (!t.points) t.coupe = true; continue; }
      const x = t.fx(this.env), y = t.fy(this.env); if (!isFinite(x + y)) { t.coupe = true; continue; } this.ajoutePoint(t, x, y);
    }
  }
  ajoutePoint(t, x, y) {
    const p = t.p, n = p.length; if (t.coupe && n && !t.points) { p.push(NaN, NaN); t.coupe = false; } else if (n && !t.points) { const d = this.k ? 0.6 / this.k : 0.01; if (Math.abs(p[n - 2] - x) < d && Math.abs(p[n - 1] - y) < d) return; }
    p.push(x, y); const max = 2 * (t.max || 60000); if (p.length > max) { const e = t.max ? p.length - max : max / 4; p.splice(0, e); t.dessine = t.max ? -1 : 0; if (!t.max) this.effaceToile = true; }
  }
  dessineTraces() {
    const T = this.traces || []; for (const t of T) if (t.nom && this.scene) { if (t.fs && !t.fs(this.env)) { t.coupe = true; continue; } const q = this.scene.points.get(t.nom), n = t.p.length; if (q && q.p && !(t.points && n && t.p[n - 2] === q.p[0] && t.p[n - 1] === q.p[1])) this.ajoutePoint(t, q.p[0], q.p[1]); }
    if (!T.length && !this.peintre) return;
    if (this.r.canevas(this.W, this.H)) this.effaceToile = true;
    const c = this.r.toile.getContext('2d'), ex = this.r.toile.width / this.W, ey = this.r.toile.height / this.H, k = this.k;
    if (this.effaceToile || this.peintre || T.some(t => t.dessine < 0)) { c.setTransform(1, 0, 0, 1, 0, 0); c.clearRect(0, 0, this.r.toile.width, this.r.toile.height); for (const t of T) t.dessine = 0; this.effaceToile = false; }
    c.setTransform(ex, 0, 0, ey, -this.ox * ex, -this.oy * ey);
    for (const t of T) {
      const p = t.p, n = p.length / 2; if (t.dessine >= n) continue;
      const s = this.it.applique(t.o, { ...this.it.e0, n: {} }, this.it.sortie ? new Env(this.it, this.it.racine) : this.env).s, w = this.it.epais(s); c.strokeStyle = c.fillStyle = s.col; c.globalAlpha = s.op; c.lineWidth = Math.max(0.6, w); c.lineJoin = c.lineCap = 'round';
      if (t.points) { const r = Math.max(1.1, w * 1.05); c.beginPath(); for (let i = t.dessine; i < n; i++) { const x = p[2 * i] * k, y = -p[2 * i + 1] * k; c.moveTo(x + r, y); c.arc(x, y, r, 0, 6.2832); } c.fill(); } else { if (s.tir) c.setLineDash(s.tir.map(v => v * this.it.px)); c.beginPath(); let haut = true; for (let i = Math.max(0, t.dessine - 1); i < n; i++) { const x = p[2 * i]; if (x !== x) { haut = true; continue; } if (haut) { c.moveTo(x * k, -p[2 * i + 1] * k); haut = false; } else c.lineTo(x * k, -p[2 * i + 1] * k); } c.stroke(); c.setLineDash([]); }
      c.globalAlpha = 1; t.dessine = n;
    }
    if (this.peintre) { c.save(); this.peintre(c, { X: x => x * k, Y: y => -y * k, k, V: this.variables, couleur: n => this.pal.couleur(n), t: this.V.t }); c.restore(); }
  }
  /** Dessin libre sur la toile, à chaque image : f(contexte, { X, Y, k, V, couleur }). */
  peint(f) { this.peintre = f; this.marque(); return this; }

  /* ---------- temps ---------- */
  joue() {
    if (!this.sim || this.enMarche || this.fige_) return this; if (this.sim.finie) this.recommence(); this.enMarche = true; this.mouvement(); this.dernier = 0; this.majBarre();
    const f = t => { if (!this.enMarche || this.mort) return; if (!this.visible) { this.dernier = 0; this.image = requestAnimationFrame(f); return; }
      const dt = this.dernier ? Math.min(0.1, (t - this.dernier) / 1000) : 1 / 60; this.dernier = t; try { this.avance(dt * this.D.vitesse * (this.allure || 1)); } catch (e) { this.erreur(e); return; }
      if (this.enMarche) this.image = requestAnimationFrame(f); };
    this.image = requestAnimationFrame(f); return this;
  }
  pause(muet) { this.enMarche = false; this.mouvement(); if (this.image) cancelAnimationFrame(this.image); if (!muet || this.bLecture) this.majBarre(); return this; }
  /** Avance la simulation de dt secondes, puis dessine. */
  avance(dt) {
    if (!this.sim) return this; let i = 0;
    const continue_ = this.sim.avance(dt, () => { if (++i % 2 === 0) this.echantillonne(); });
    if (this.D.boucle && this.V.t >= this.D.boucle) { this.remet(); }
    this.dessine(); if (!continue_) { this.pause(); this.emet('fin', this.variables); } return this;
  }
  remet() { this.sim.init(); for (const t of this.traces) { t.p = []; t.dessine = 0; t.coupe = false; } this.effaceToile = true; this.semence = this.D.graine >>> 0; this.echantillonne(); }
  recommence() { if (!this.sim) return this; this.remet(); this.marque(); this.emet('change', this.variables); return this; }

  /* ---------- commandes ---------- */
  construis() {
    this.commandes.innerHTML = ''; this.barre.innerHTML = ''; this.lignes.innerHTML = ''; this.buts.innerHTML = ''; this.maj = []; this.bLecture = null;
    const D = this.D, C = this.o.commandes;
    for (const a of D.affiche) { const e = h('p', '', this.lignes); let der; const env = new Env({ lisVar: (v, n) => this.lire(n), alea: () => this.alea() }, {}), si = a.si && compile(a.si); this.maj.push(() => { const vis = !si || !!si(this.env); if (e.hidden === vis) e.hidden = !vis; if (!vis) return; const t = this.it.texte(a.t, env); if (t !== der) { der = t; e.innerHTML = html(t); } }); }
    if (C) for (const c of D.reglages) {
      if (c.t === 'curseur') {
        const l = h('label', 'mt-curseur', this.commandes), min = compile(c.min)(this.env), max = compile(c.max)(this.env), pas = c.pas ? compile(c.pas)(this.env) : (max - min) / 200; h('span', 'mt-nom', l, html(c.nom)); const i = h('input', '', l), v = h('output', '', l); i.type = 'range'; i.min = 0; i.max = Math.round((max - min) / pas); i.step = 1; i.setAttribute('aria-label', c.nom.replace(/[$\\{}]/g, ''));
        const dec = Math.min(4, Math.max(0, Math.ceil(-Math.log10(pas) - 1e-9) + (/[1-9]$/.test(String(+(pas * 10 ** Math.ceil(-Math.log10(pas))).toFixed(6))) && +(pas * 10 ** Math.ceil(-Math.log10(pas) - 1e-9)).toFixed(6) % 1 ? 1 : 0)));
        i.addEventListener('input', () => { this.arrete(); this.V[c.n] = +(min + +i.value * pas).toFixed(10); this.manipule(); this.emet('change', this.variables); });
        this.maj.push(() => { const q = Math.round((this.V[c.n] - min) / pas); if (+i.value !== q) i.value = q; i.style.setProperty('--q', borne((this.V[c.n] - min) / (max - min || 1), 0, 1)); const t = `$${this.it.nombre(this.V[c.n], dec)}$`; if (v._t !== t) { v._t = t; v.innerHTML = html(t); } });
      } else if (c.t === 'bascule') { const l = h('label', 'mt-bascule', this.commandes), i = h('input', '', l); i.type = 'checkbox'; h('span', '', l, html(c.nom)); i.addEventListener('change', () => { this.V[c.n] = i.checked ? 1 : 0; this.marque(); this.emet('change', this.variables); }); this.maj.push(() => { const q = !!this.V[c.n]; if (i.checked !== q) i.checked = q; }); } else if (c.t === 'choix') { const g = h('div', 'mt-choix', this.commandes); g.setAttribute('role', 'group'); const B = c.noms.map((n, j) => { const b = h('button', '', g, html(n)); b.type = 'button'; b.addEventListener('click', () => { this.V[c.n] = j + 1; this.marque(); this.emet('change', this.variables); }); return b; }); this.maj.push(() => B.forEach((b, j) => b.setAttribute('aria-pressed', this.V[c.n] === j + 1))); } else { const b = h('button', 'mt-bouton', this.commandes, html(c.nom)), a = c.a.map(([n, s]) => [n, compile(s)]); b.type = 'button'; b.addEventListener('click', () => { const L = a.map(([n, f]) => [n, f(this.env)]); for (const [n, x] of L) this.V[n] = x; for (const t of this.traces) t.coupe = true; this.marque(); this.emet('change', this.variables); }); }
    }
    if (C && this.sim) {
      const B = (c, t, f) => { const b = h('button', 'mt-bouton ' + c, this.barre, t); b.type = 'button'; b.addEventListener('click', f); return b; };
      this.bLecture = B('mt-lecture', 'Lancer', () => { this.touchee = true; this.enMarche ? this.pause() : this.joue(); }); B('', 'Pas à pas', () => { this.pause(); this.avance(0.05 * this.D.vitesse); }); B('', 'Recommencer', () => { const m = this.enMarche; this.pause(); this.recommence(); if (m) this.joue(); });
    }
    this.missions = D.missions.map(m => { const l = h('li', '', this.buts, html(m.t)); return { ...m, f: compile(m.c), l, ok: false }; });
    /* poignées */
    this.r.mains.innerHTML = ''; for (const n in this.P) this.poignee(n);
    this.r.boite.classList.toggle('mt-orbite', !!D.rotation); this.orbite(D.rotation);
  }
  majBarre() { if (this.bLecture) { this.bLecture.textContent = this.enMarche ? 'Pause' : this.sim && this.sim.finie ? 'Relancer' : 'Lancer'; } }
  metsAJour() {
    this.ensemble(() => { for (const f of this.maj) f(); });
    for (const m of this.missions) if (!m.ok && this.touchee && m.f(this.env)) { m.ok = true; m.l.classList.add('mt-fait'); this.emet('mission', { texte: m.t, reste: this.missions.filter(x => !x.ok).length }); }
  }
  poignee(n) {
    const Q = this.P[n], g = document.createElementNS(NS, 'g'), c = (r, cl) => { const e = document.createElementNS(NS, 'circle'); e.setAttribute('r', r); e.setAttribute('class', cl); g.appendChild(e); };
    c(22, 'mt-prise'); c(10, 'mt-halo'); c(4, 'mt-point'); g.setAttribute('class', 'mt-main'); g.setAttribute('tabindex', '0'); g.setAttribute('role', 'slider'); g.setAttribute('aria-label', `Point ${n}`); this.r.svg.setAttribute('role', 'group'); this.r.mains.appendChild(g); Q.g = g;
    let dec = null; const lit = e => { const b = this.r.svg.getBoundingClientRect(), z = b.width / this.W || 1; return [((e.clientX - b.left) / z + this.ox) / this.k, -((e.clientY - b.top) / z + this.oy) / this.k]; };
    g.addEventListener('touchstart', e => { if (!this.fige_) e.preventDefault(); }, { passive: false });
    g.addEventListener('pointerdown', e => { if (this.fige_ || e.button) return; const p = lit(e); dec = [Q.p[0] - p[0], Q.p[1] - p[1]]; try { g.setPointerCapture(e.pointerId); } catch (_) { /* pointeur déjà relâché */ } g.classList.add('mt-tenu'); this.arrete(); e.preventDefault(); g.focus({ preventScroll: true }); });
    g.addEventListener('pointermove', e => { if (!dec) return; const p = lit(e); if (this.contraint(n, [p[0] + dec[0], p[1] + dec[1]])) { this.touchee = true; this.manipule(); this.emet('change', this.variables); } });
    for (const t of ['pointerup', 'pointercancel', 'lostpointercapture']) g.addEventListener(t, () => { dec = null; g.classList.remove('mt-tenu'); });
    g.addEventListener('keydown', e => { const u = { ArrowRight: [1, 0], ArrowLeft: [-1, 0], ArrowUp: [0, 1], ArrowDown: [0, -1] }[e.key]; if (!u || this.fige_) return; e.preventDefault(); const d = Q.d, s = d.pas ? compile(d.pas)(this.env) : e.shiftKey ? 0.5 : 0.1; let p = [Q.p[0] + u[0] * s, Q.p[1] + u[1] * s]; if (d.c && d.c.t === 'cercle') { const o = this.repere(d.c.a), a = Q.u + (u[0] ? -u[0] : u[1]) * (d.angles ? (2 * Math.PI) / d.angles : 0.05); p = [o[0] + Math.cos(a), o[1] + Math.sin(a)]; } if (this.contraint(n, p)) { this.touchee = true; this.manipule(); this.emet('change', this.variables); } });
  }
  poseMains() { for (const n in this.P) { const { g, p } = this.P[n]; if (!g) continue; const t = `translate(${(p[0] * this.k).toFixed(2)} ${(-p[1] * this.k).toFixed(2)})`; if (g._t !== t) { g._t = t; g.setAttribute('transform', t); g.setAttribute('aria-valuetext', p.map(v => this.it.nombre(v).replace('{,}', ',')).join(' ; ')); g.setAttribute('aria-valuenow', p[0].toFixed(2)); } } }
  /* tourner la figure en glissant */
  orbite(R) {
    const s = this.r.boite; if (this.finOrbite) { this.finOrbite(); this.finOrbite = null; } if (!R) return; if (this.V[R.az] === undefined) this.V[R.az] = 30; if (R.el && this.V[R.el] === undefined) this.V[R.el] = 20;
    let d = null;
    const bas = e => {
      if (this.fige_ || d || e.button || e.target.closest('.mt-main')) return;
      d = { id: e.pointerId, x: e.clientX, y: e.clientY };
      s.setPointerCapture(e.pointerId);
    };
    const va = e => {
      if (!d || d.id !== e.pointerId || this.fige_) return;
      const dx = e.clientX - d.x, dy = e.clientY - d.y;
      if (d.az === undefined) {
        // Un simple clic ne doit pas interrompre le film.
        if (Math.hypot(dx,dy) < 2) return;
        if (this.film?.cadrer) this.arrete();
        d.az = this.V[R.az]; d.el = this.V[R.el];
      }
      this.V[R.az] = d.az - dx * 0.5;
      if (R.el) this.V[R.el] = borne(d.el + dy * 0.4, -89, 89);
      this.manipule(); this.emet('change', this.variables);
    };
    const haut = e => { if (d?.id === e.pointerId) d = null; };
    const actions = { pointerdown: bas, pointermove: va, pointerup: haut, pointercancel: haut, lostpointercapture: haut };
    for (const t in actions) s.addEventListener(t, actions[t]);
    this.finOrbite = () => { for (const t in actions) s.removeEventListener(t, actions[t]); };
  }
  /** Bloque (true) ou rend (false) les manipulations. */
  fige(b = true) { this.fige_ = b; if (b) this.pause(); this.racine.classList.toggle('mt-fige', b); this.racine.querySelectorAll('input,button').forEach(i => { i.disabled = b; }); return this; }

  /* ---------- vie de la figure ---------- */
  observe() {
    this.O = [];
    // Le déplacement de la fenêtre vers un autre écran peut changer la densité sans redimensionner la figure.
    if (typeof matchMedia === 'function') {
      let mq;
      const surveille = () => {
        mq?.removeEventListener?.('change', change);
        mq = matchMedia('(resolution: ' + (globalThis.devicePixelRatio || 1) + 'dppx)');
        mq.addEventListener?.('change', change);
      };
      const change = () => { if (this.mort) return; surveille(); this.r.cale(); this.marque(); };
      surveille(); this.O.push({ disconnect: () => mq.removeEventListener?.('change', change) });
    }
    if (typeof ResizeObserver !== 'undefined') { const r = new ResizeObserver(() => { if (this.at) return; this.at = requestAnimationFrame(() => { this.at = 0; this.taille(); }); }); r.observe(this.racine); this.O.push(r); }
    if (typeof IntersectionObserver !== 'undefined' && this.o.pauseHorsEcran) { const i = new IntersectionObserver(l => { this.visible = l[l.length - 1].isIntersecting; if (this.visible && this.enRetard) { this.enRetard = false; this.marque(); } }, { rootMargin: '120px' }); i.observe(this.racine); this.O.push(i); }
    if (this.o.theme === 'auto' && typeof MutationObserver !== 'undefined') { const f = () => { this.theme(); clearTimeout(this.tth); this.tth = setTimeout(() => !this.mort && this.theme(), 380); }, m = new MutationObserver(f), q = { attributes: true, attributeFilter: ['class', 'style', 'data-theme', 'data-mode', 'data-palette', 'data-color-scheme'] }; m.observe(document.documentElement, q); if (document.body) m.observe(document.body, q); this.O.push(m); if (typeof matchMedia === 'function') { const mq = matchMedia('(prefers-color-scheme: dark)'); mq.addEventListener && mq.addEventListener('change', f); this.O.push({ disconnect: () => mq.removeEventListener && mq.removeEventListener('change', f) }); } }
    if (document.fonts && document.fonts.status !== 'loaded' && !['16px KaTeX_Main', 'italic 16px KaTeX_Math'].every(f => document.fonts.check(f))) document.fonts.ready.then(() => { if (!this.mort) { oublieMesures(document.fonts.ready); this.it.oublie(); this.taille(true); } });
  }
  sur(t, f) { if (!this.ecouteurs.has(t)) this.ecouteurs.set(t, new Set()); this.ecouteurs.get(t).add(f); return () => this.ecouteurs.get(t).delete(f); }
  emet(t, x) { if (t === 'change') this.touchee = true; const l = this.ecouteurs.get(t); if (l) for (const f of l) f(x, this); }
  /** Code LaTeX de la figure dans son état actuel. { document: true } pour un fichier complet. */
  latex(o = {}) { return versLatex(this.code, this.variables, this.points, { vue: this.o.vue || (this.D && this.D.vue), ...o, traces: this.traces, equivalents: equivalents(this.code) }); }
  detruit() { this.mort = true; clearTimeout(this.finGeste); cancelAnimationFrame(this.attente); cancelAnimationFrame(this.at); this.geste = false; this.finOrbite?.(); this.arrete(); this.pause(true); for (const o of this.O || []) o.disconnect(); clearTimeout(this.tth); this.r.gpu?.detruit(); this.racine.remove(); }
}
export const creerFigure = (hote, o) => new Figure(hote, o);
/** Noms réservés aux fonctions de calcul. */
export const nomsFonctions = () => Object.keys(FONCTIONS);
