/* Simulation : équations différentielles (Runge-Kutta 4 à pas fixe), événements
   localisés par dichotomie, mises à jour discrètes. Indépendante de l'affichage. */
import { compile, ErreurTikz } from './expression.js';

export class Simulation {
  /** env : { lire, fonction, alea } ; V : variables partagées avec la figure. */
  constructor(D, V, env) {
    this.V = V; this.env = env; this.D = D;
    this.initial = D.etat.map(([n, s]) => [n, compile(s)]);
    this.f = D.derive.map(([n, s]) => ({ n, f: compile(s) }));
    this.ev = D.evenements.map(e => ({ c: compile(e.c), a: e.a.map(([n, s]) => [n, compile(s)]), av: false }));
    this.ch = D.chaque.map(c => ({ dt: compile(c.dt), a: c.a.map(([n, s]) => [n, compile(s)]), reste: 0 }));
    this.fin = D.fin && compile(D.fin);
    this.h = D.pas || 1 / 240; this.y = new Float64Array(this.f.length); this.k = [0, 1, 2, 3].map(() => new Float64Array(this.f.length));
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
  pose(y0, q, c) {
    for (let i = 0; i < this.f.length; i++) this.V[this.f[i].n] = y0[i] + (q ? c * q[i] : 0);
  }
  /** Un pas RK4 depuis l'état y0 au temps t0. */
  pas(y0, t0, h) {
    const { V, f, k, env } = this, N = f.length;
    V.t = t0; this.pose(y0, null, 0); for (let i = 0; i < N; i++) k[0][i] = f[i].f(env);
    V.t = t0 + h / 2; this.pose(y0, k[0], h / 2); for (let i = 0; i < N; i++) k[1][i] = f[i].f(env);
    this.pose(y0, k[1], h / 2); for (let i = 0; i < N; i++) k[2][i] = f[i].f(env);
    V.t = t0 + h; this.pose(y0, k[2], h); for (let i = 0; i < N; i++) k[3][i] = f[i].f(env);
    for (let i = 0; i < N; i++) V[f[i].n] = y0[i] + (h / 6) * (k[0][i] + 2 * k[1][i] + 2 * k[2][i] + k[3][i]);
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
