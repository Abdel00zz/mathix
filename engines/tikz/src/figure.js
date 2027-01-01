import { planifie, annule, avanceSimulation, finSimulation } from './figure/horloge.js';
import { h, lumi, calme } from './figure/outils.js';
import { observe } from './figure/observation.js';
import { poseMains } from './figure/gestes.js';
import { construis, majBarre, metsAJour } from './figure/commandes.js';
import { auDessus, fixeRang, lieux, oublieObjets, poseObjets, posee, prepareObjets, touche } from './figure/objets.js';
import { ecris, tape } from './figure/pave.js';
import { poseGuide } from './figure/guide.js';
import { rouvre, verifie } from './figure/verdict.js';
import { echantillonne, ajoutePoint, dessineTraces } from './figure/traces.js';
import { taille } from './figure/dimensions.js';
import { clarteFond, lesEtats, scenes, arrange, pose, finition, lisibilite } from './figure/etiquettes.js';
import { mouvement, mesureCadence, manipule, marque } from './figure/cadence.js';
import { repere, contraint, resous } from './figure/contraintes.js';
import { vueCamera, camera, projette } from './figure/camera.js';
import { explore, bords, agrandit, recentre } from './figure/exploration.js';
import { anime, lance, suspend, reprend, arrete } from './figure/lecture.js';
/* Figure interactive : relie le code TikZ, les réglages, les points mobiles et le temps. */
import { compile, FONCTIONS, ErreurTikz } from './expression.js';
import { palette, NOMS_COULEURS, NATIVES } from './couleurs.js';
import { Interprete } from './interprete.js';
import { Env } from './etat.js';
import { Rendu } from './rendu.js';
import { directives } from './directives.js';
import { objectif } from './camera.js';
import { Simulation } from './simulation.js';
import { deploie } from './exact.js';
import { versLatex, equivalents } from './latex.js';
import { complete } from './tuiles.js';

let compteur = 0;
export class Figure {
  constructor(hote, o = {}) {
    if (typeof o === 'string') o = { code: o };
    this.o = { police: 14, hauteurMax: 460, theme: 'auto', commandes: true, pauseHorsEcran: true, ...o };
    if (o.fixe) Object.assign(this.o, { commandes: false, gpu: false, pauseHorsEcran: false });
    this.hote = hote; this.ecouteurs = new Map(); this.V = Object.create(null); this.P = {}; this.prefixe = 'mt' + ++compteur;
    this.racine = h('div', o.fixe ? 'mt mt-fixe' : 'mt', hote); this.r = new Rendu(this.racine, o.description); this.r.acceleration = this.o.gpu;
    this.message = h('p', 'mt-erreur', this.racine); this.message.hidden = true; this.message.setAttribute('role', 'alert');
    this.lignes = h('div', 'mt-affichage', this.racine); this.commandes = h('div', 'mt-commandes', this.racine); this.barre = h('div', 'mt-barre', this.racine); this.buts = h('ul', 'mt-missions', this.racine);
    this.it = new Interprete({ palette: palette('clair'), mesure: this.r.mesure, police: this.o.police, prefixe: this.prefixe });
    this.env = { lire: n => this.lire(n), fonction: () => undefined, alea: () => this.alea(), impossible() {}, radians: false };
    this.visible = true; this.enMarche = false; this.temps = { rendu: 0, images: 0, fps: 0, support: 'svg' }; this.pile = 0;
    for (const t of ['change', 'mission', 'verdict', 'fin', 'erreur', 'rendu']) { const f = o['on' + t[0].toUpperCase() + t.slice(1)]; if (f) this.sur(t, f); }
    this.lisTheme();
    this.remplace(this.o.code || '');
    observe(this);
  }

  /* ---------- code ---------- */
  /** Change le code. Les réglages et points de même nom gardent leur valeur. */
  remplace(code) {
    const avant = { V: this.V, P: this.P }, premier = this.code === undefined;
    this.code = code; clearTimeout(this.finGeste); this.geste = false; this.pause(true); this.arrete();
    annule(this); this.aRedessiner = this.enRetard = false;
    try {
      code = this.code = deploie(code); this.D = directives(code); this.lisTheme(); this.it.ey = this.D.ey; this.it.explore = this.D.explore; this.it.fixes = this.o.etiquettes === 'fixes' || this.D.etiquettes === 'fixes';
      this.it.tolerant = !!(this.o.tolerant || this.D.tolerant); /* une faute n'efface pas toute la figure */
      this.base = null;
      this.decalages = new Map(); this.instantPose = null;
      this.objectif = this.D.camera ? objectif(this.D.camera) : null;
      this.cadrage = null;
      this.source = complete(code, this.D); oublieObjets(this); this.V = Object.create(null); this.P = {}; this.T = {}; bords(this); this.calc = Object.create(null); this.actif = new Set();
      this.semence = this.D.graine >>> 0; this.graineFigure = this.D.graine;
      for (const n in this.o.variables || {}) this.V[n] = this.o.variables[n];
      for (const [n, s] of this.D.calculs) this.calc[n] = compile(s);
      for (const c of [...this.D.bascules, ...this.D.choix, ...this.D.curseurs]) { this.V[c.n] = compile(c.v)(this.env); this.defaut = this.defaut || {}; if (!premier && typeof avant.V[c.n] === 'number' && this.dernieres && this.dernieres.includes(c.n)) this.V[c.n] = avant.V[c.n]; }
      this.dernieres = [...this.D.bascules, ...this.D.choix, ...this.D.curseurs].map(c => c.n);
      if (this.D.rotation) { const { az, el, az0, el0 } = this.D.rotation; this.V[az] ??= (premier ? undefined : avant.V[az]) ?? az0; if (el) this.V[el] ??= (premier ? undefined : avant.V[el]) ?? el0; }
      for (const p of this.D.points) { this.P[p.n] = { d: p, p: [0, 0] }; const v = !premier && avant.P[p.n] ? avant.P[p.n].q || avant.P[p.n].p : [compile(p.x)(this.env), compile(p.y)(this.env)]; this.contraint(p.n, v, true); }
      prepareObjets(this, premier ? null : avant.V);
      this.sim = this.D.simulation ? new Simulation(this.D, this.V, this.env) : null;
      if (this.sim) { this.sim.init(); this.sim.surDiscret = () => this.echantillonne(true); }
      this.traces = this.D.traces.map(t => ({ ...t, fx: t.x && compile(t.x), fy: t.y && compile(t.y), fs: t.si && compile(t.si), p: [], dessine: 0 }));
      this.apresPas = undefined;
      if (this.traces.some(t => t.fx) && (this.D.derive.length || !this.D.chaque.length)) {
        this.pasTrace = 0;
        this.apresPas = () => { if (++this.pasTrace % 2 === 0) this.echantillonne(); };
      }
      this.echantillonne();
      if (this.D.description) this.r.svg.setAttribute('aria-label', this.D.description);
      construis(this); explore(this);
      this.boite = null;
    } catch (e) { return this.erreur(e); }
    this.taille(true);
    if (!this.o.fixe && this.D.depart && !calme()) this.joue();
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
  regle(v) { for (const n in v) { if (Array.isArray(v[n])) { if (this.P[n]) this.contraint(n, v[n]); } else if (this.T[n]) fixeRang(this, n, v[n]); else this.V[n] = v[n]; } this.manipule(); this.emet('change', this.variables); return this; }

  /** Un texte où \num{\x}, \K… prennent leur valeur du moment, encore à mettre en forme (ecritTexte). */
  avecValeurs(t) { this.envTexte ??= new Env({ lisVar: (v, n) => this.lire(n), alea: () => this.alea() }, {}); return this.it.texte(t, this.envTexte); }
  /** Change des variables sans que l'élève y soit pour rien : un mot survolé dans la page éclaire une partie du dessin. */
  habille(v) { for (const n in v) this.V[n] = v[n]; return this.marque(); }

  anime(v, ms) { return anime(this, v, ms); }
  lance(c, cadrer) { return lance(this, c, cadrer); }
  suspend() { return suspend(this); }
  reprend() { return reprend(this); }
  arrete() { return arrete(this); }
  get vueCamera() { return vueCamera(this); }
  camera(cible, ms = 800) { return camera(this, cible, ms); }
  projette() { return projette(this); }
  /** Agrandit la vue d'une figure « %! explore » de f autour du milieu ; sans f, revient au cadrage du code. */
  agrandit(f) { if (this.D?.explore) f ? agrandit(this, f) : recentre(this); return this; }
  repere(s) { return repere(this, s); }
  contraint(n, p, init) { return contraint(this, n, p, init); }
  resous() { return resous(this); }
  mouvement() { return mouvement(this); }
  manipule() { return manipule(this); }
  planifie() { planifie(this); }
  marque() { marque(this); return this; }
  clarteFond() { return clarteFond(this); }
  lesEtats() { return lesEtats(this); }
  scenes(k) { return scenes(this, k); }
  arrange(L, Hm) { return arrange(this, L, Hm); }
  pose(s) { return pose(this, s); }
  finition(s, instant) { return finition(this, s, instant); }
  lisibilite() { return lisibilite(this); }
  taille(force) { return taille(this, force); }
  echantillonne(discret) { return echantillonne(this, discret); }
  ajoutePoint(t, x, y) { return ajoutePoint(this, t, x, y); }
  majBarre() { return majBarre(this); }
  metsAJour() { return metsAJour(this); }
  poseMains() { return poseMains(this); }
  /* Hors écran, un changement attend ; une nouvelle taille non : le cadre a déjà changé (impression, rotation). */
  dessine(force) {
    if (!this.k || !this.base || this.mort) return;
    if (!force && !this.visible && this.scene) { this.enRetard = true; return; }
    const t0 = performance.now();
    try {
      this.resous();
      this.projette(); bords(this);
      this.scene = this.finition(auDessus(this, this.it.rend(this.source, { k: this.k, variables: this.variables, points: lieux(this), graine: this.graineFigure })), t0);
      this.instantPose = t0;
      this.r.affiche(this.scene);
      this.poseMains(); poseObjets(this); poseGuide(this); dessineTraces(this); this.metsAJour();
      if (!this.message.hidden) this.message.hidden = true;
    } catch (e) { this.erreur(e); return; }
    const d = performance.now() - t0; this.temps.rendu = this.temps.images ? this.temps.rendu * 0.9 + d * 0.1 : d; this.temps.images++;
    mesureCadence(this, t0);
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
    if (th === 'clair' && this.D?.couleurs === 'natives') Object.assign(remplace, NATIVES, remplace.white ? { white: remplace.white } : {});
    const p = palette(th, remplace); if (this.pal && this.pal.signature === p.signature) return false;
    this.pal = p; this.it.pal = p; this.it.oublie(); this.racine.dataset.theme = th; this.racine.style.setProperty('--mt-accent', p.couleur('blue')); this.racine.style.setProperty('--mt-lisere', p.couleur('white')); return true;
  }
  /** Relit le thème de la page, ou en impose un : 'clair', 'sombre', 'auto'. */
  theme(t) { if (t) this.o.theme = t; if (this.lisTheme()) { for (const c of this.traces || []) c.dessine = 0; this.effaceToile = true; this.marque(); } return this; }

  /** Dessin libre sur la toile, à chaque image : f(contexte, { X, Y, k, V, couleur }). */
  peint(f) { this.peintre = f; this.marque(); return this; }

  /* ---------- temps ---------- */
  joue() {
    if (!this.sim || this.o.fixe || this.enMarche || this.fige_ || this.mort) return this;
    if (this.sim.finie) this.recommence();
    this.enMarche = true;
    this.mouvement();
    this.dernier = null;
    this.majBarre();
    this.planifie();
    return this;
  }
  pause(muet) {
    this.enMarche = false;
    this.mouvement();
    if (!this.film?.marche && !this.aRedessiner) annule(this);
    if (!muet || this.bLecture) this.majBarre();
    return this;
  }
  avance(dt) {
    if (!this.sim) return this;
    const suite = avanceSimulation(this,dt);
    this.dessine();
    if (!suite) finSimulation(this);
    return this;
  }
  remet() { this.pasTrace=0;this.semence=this.D.graine>>>0;this.sim.init(); for (const t of this.traces) { t.p = []; t.debut = t.dessine = 0; t.coupe = false; } this.effaceToile = true; this.echantillonne(); }
  recommence() { if (!this.sim) return this; this.remet(); this.marque(); this.emet('change', this.variables); return this; }

  /** Bloque (true) ou rend (false) les manipulations. */
  fige(b = true) { this.fige_ = b; if (b) this.pause(); this.racine.classList.toggle('mt-fige', b); this.racine.querySelectorAll('input,button').forEach(i => { i.disabled = b; }); if (!b && this.bVerifier) this.metsAJour(); return this; }

  /* ---------- gestes de l'élève ---------- */
  /** Comme si l'élève touchait l'objet n ; i : le numéro d'un « touche … fois », ou la valeur d'un choix. */
  touche(n, i) { return touche(this, n, i); }
  /** Pose la tuile n dans la case k (1 pour la première) ; 0 la rend à la réserve. */
  posee(n, k) { return posee(this, n, k); }
  /** Tape un signe dans une réponse à écrire : '5', '/', 'x', 'efface'… ; sans n, dans la case active. */
  tape(k, n) { return tape(this, k, n); }
  /** Écrit toute la réponse n d'un coup : fig.ecris('K', '5/3'). */
  ecris(n, s) { return ecris(this, n, s); }
  /** Juge la réponse affichée d'une figure « %! verifie » : { juste, essais, missions }. */
  verifie() { return verifie(this); }

  sur(t, f) { if (!this.ecouteurs.has(t)) this.ecouteurs.set(t, new Set()); this.ecouteurs.get(t).add(f); return () => this.ecouteurs.get(t).delete(f); }
  emet(t, x) { if (t === 'change') { this.touchee = true; if (this.D?.verifie) rouvre(this); } const l = this.ecouteurs.get(t); if (l) for (const f of l) f(x, this); }
  /** Code LaTeX de la figure dans son état actuel. { document: true } pour un fichier complet. */
  latex(o = {}) { return versLatex(this.source || this.code, this.variables, this.points, { lieux: lieux(this), vue: this.o.vue || (this.D && this.D.vue), ey: this.D?.ey, ...o, traces: this.traces, equivalents: equivalents(this.source || this.code) }); }
  detruit() { this.mort = true; clearTimeout(this.finGeste); annule(this); cancelAnimationFrame(this.at); this.geste = false; this.finOrbite?.(); this.finExplore?.(); this.arrete(); this.pause(true); for (const o of this.O || []) o.disconnect(); clearTimeout(this.tth); this.r.gpu?.detruit(); this.racine.remove(); }
}
export const creerFigure = (hote, o) => new Figure(hote, o);
/** Noms réservés aux fonctions de calcul. */
export const nomsFonctions = () => Object.keys(FONCTIONS);
