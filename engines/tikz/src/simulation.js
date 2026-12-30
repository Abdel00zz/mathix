/* Simulation : équations différentielles, événements localisés par dichotomie, mises à jour
   discrètes. Indépendante de l'affichage.
   Méthode de Dormand et Prince, d'ordre 5(4) : deux estimations à chaque pas, leur écart mesure
   l'erreur. Tant qu'elle dépasse TOL, le pas est coupé : un passage au ras d'une planète ou un
   ressort très raide se calculent aussi juste qu'une chute libre. */
import { compile, ErreurTikz } from './expression.js';

const TOL = 1e-9, ESSAIS = 500;
const A = [[], [1 / 5], [3 / 40, 9 / 40], [44 / 45, -56 / 15, 32 / 9], [19372 / 6561, -25360 / 2187, 64448 / 6561, -212 / 729], [9017 / 3168, -355 / 33, 46732 / 5247, 49 / 176, -5103 / 18656], [35 / 384, 0, 500 / 1113, 125 / 192, -2187 / 6784, 11 / 84]];
const C = [0, 1 / 5, 3 / 10, 4 / 5, 8 / 9, 1, 1], E = [71 / 57600, 0, -71 / 16695, 71 / 1920, -17253 / 339200, 22 / 525, -1 / 40];

export class Simulation {
  /** env : { lire, fonction, alea } ; V : variables partagées avec la figure. */
  constructor(D, V, env) {
    this.V = V; this.env = env; this.D = D;
    this.initial = D.etat.map(([n, s]) => [n, compile(s)]);
    this.f = D.derive.map(([n, s]) => ({ n, f: compile(s) }));
    this.ev = D.evenements.map(e => ({ c: compile(e.c), a: e.a.map(([n, s]) => [n, compile(s)]), av: false }));
    this.ch = D.chaque.map(c => ({ dt: compile(c.dt), a: c.a.map(([n, s]) => [n, compile(s)]), reste: 0 }));
    this.fin = D.fin && compile(D.fin);
    this.h = D.pas || 1 / 240; const vide = () => new Float64Array(this.f.length); this.y = vide(); this.u = vide(); this.z = vide(); this.k = C.map(vide);
    /** Pas calculés, pas coupés, et plus grande erreur acceptée sur un pas. */
    this.bilan = { pas: 0, coupes: 0, erreur: 0 };
    if (!Number.isFinite(this.h) || this.h <= 1e-12) throw new ErreurTikz('Le pas de simulation doit être positif et fini.');
    this.reste = 0; this.finie = false;
  }
  init() {
    this.V.t = 0; this.affecte(this.initial);
    this.reste = 0; this.finie = false; for (const c of this.ch) c.reste = 0; for (const e of this.ev) e.av = !!e.c(this.env);
  }
  affecte(a) {
    // Toutes les expressions lisent le même état initial, même pour permuter deux valeurs.
    for (const action of a) action[2] = action[1](this.env);
    for (const action of a) this.V[action[0]] = action[2];
  }
  /** Un pas de longueur h depuis l'état y : l'arrivée est dans z, la réponse est l'erreur rapportée à la tolérance. */
  essaie(y, t, h) {
    const { V, f, k, z, env } = this, N = f.length;
    for (let s = 0; s < 7; s++) {
      V.t = t + C[s] * h;
      for (let i = 0; i < N; i++) { let d = 0; for (let j = 0; j < s; j++) d += A[s][j] * k[j][i]; V[f[i].n] = z[i] = y[i] + h * d; }
      for (let i = 0; i < N; i++) k[s][i] = f[i].f(env);
    }
    let e = 0;
    for (let i = 0; i < N; i++) { let d = 0; for (let j = 0; j < 7; j++) d += E[j] * k[j][i]; e = Math.max(e, Math.abs(h * d) / (1 + Math.max(Math.abs(y[i]), Math.abs(z[i])))); if (z[i] !== z[i]) e = Infinity; }
    return e / TOL;
  }
  /** Mène l'état de y0 (instant t0) à t0 + h, en autant de pas que la précision le demande. */
  pas(y0, t0, h) {
    const { V, f, u, z, bilan } = this;
    // Le pas trouvé la dernière fois sert de départ ; après une saccade, on n'insiste pas.
    let max = this.saccade ? 8 : ESSAIS, d = Math.min(h, this.saccade ? h : (this.dernier || h) * 2), n = 0; this.saccade = false;
    u.set(y0);
    for (let t = 0; t < h;) {
      const reste = h - t; if (d > reste * (1 - 1e-9)) d = reste;
      const e = this.essaie(u, t0 + t, d);
      // Un frottement qui change de sens sans cesse demanderait des pas infimes sans fin : le reste se fait d'un trait.
      if (++n === max && t + d < h) { this.saccade = true; d = reste; continue; }
      if (e > 1 && n < max) { bilan.coupes++; d *= Math.max(0.1, 0.9 * e ** -0.2); continue; }
      bilan.pas++; if (e <= 1) bilan.erreur = Math.max(bilan.erreur, e * TOL);
      u.set(z); if (d === reste) t = h; else { t += d; this.dernier = d; } d *= Math.min(5, 0.9 * Math.max(e, 1e-4) ** -0.2);
    }
    V.t = t0 + h; for (let i = 0; i < f.length; i++) V[f[i].n] = u[i];
  }
  /** Avance de dt secondes de simulation. apres() est appelé après chaque pas. */
  avance(dt, apres) {
    if (this.finie) return false;
    if (!Number.isFinite(dt) || dt < 0) throw new ErreurTikz('Durée de simulation invalide.');
    this.reste += dt;
    let garde = 0;
    while (this.reste >= this.h - 1e-12 && garde++ < 4000) {
      this.reste -= this.h; this.unPas(this.h); if (apres) apres();
      if (this.fin && this.fin(this.env)) { this.finie = true; return false; }
    }
    if (garde >= 4000) this.reste = 0;
    return true;
  }
  unPas(h) {
    const { V, f, env } = this, t0 = V.t;
    if (f.length) {
      // Un choc modifie la trajectoire restante. Repartir de ce nouvel état
      // évite d'appliquer un second choc devenu impossible, même si sa directive est la première.
      const fin = t0 + h, y0 = this.y;
      let debut = t0, reste = h;
      for (let tour = 0; ; tour++) {
        for (let i = 0; i < f.length; i++) y0[i] = V[f[i].n];
        this.pas(y0, debut, reste);
        if (!this.ev.length) break;
        let premier = null, instant = reste;
        for (const e of this.ev) {
          if (e.av || !e.c(env)) continue;
          let a = 0, b = reste;
          for (let i = 0; i < 24; i++) {
            const m = (a + b) / 2;
            this.pas(y0, debut, m);
            if (e.c(env)) b = m; else a = m;
          }
          if (!premier || b < instant) { premier = e; instant = b; }
          // Chaque test suivant doit lire la fin du même pas.
          if (this.ev.length > 1) this.pas(y0, debut, reste);
        }
        if (!premier) break;
        this.pas(y0, debut, instant);
        for (const e of this.ev) e.active = !e.av && !!e.c(env);
        for (const e of this.ev) if (e.active) this.affecte(e.a);
        debut += instant;
        reste = fin - debut;
        for (const e of this.ev) e.av = !!e.c(env);
        if (reste <= 1e-12) break;
        // Limiter le nombre de rebonds dans un même pas (objet au repos).
        if (tour >= 15) {
          for (let i = 0; i < f.length; i++) y0[i] = V[f[i].n];
          this.pas(y0, debut, reste);
          for (const e of this.ev) if (!e.av && e.c(env)) this.affecte(e.a);
          break;
        }
      }
      V.t = fin;
      for (const e of this.ev) e.av = !!e.c(env);
    } else { V.t = t0 + h; for (const e of this.ev) { const ici = !!e.c(env); if (ici && !e.av) this.affecte(e.a); e.av = !!e.c(env); } }
    for (const c of this.ch) { c.reste += h; const d = c.dt(env); let g = 0; while (d > 0 && c.reste >= d - 1e-12 && g++ < 200) { c.reste -= d; this.affecte(c.a); if (this.surDiscret) this.surDiscret(); } }
  }
}
