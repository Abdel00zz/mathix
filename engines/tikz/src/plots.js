/* Tracés de chemins TikZ. Les marques, escaliers et cycles restent
   attachés aux abscisses choisies par l'auteur. */
import { ap, inv, metre, PT } from './geometrie.js';
import { compile, ErreurTikz } from './expression.js';
import { coupe, nu, liste as decoupeListe } from './lecture.js';
import { echantillonne } from './echantillons.js';
import { coeurPret, lisse } from './coeur.js';
import { graphe } from './graphe.js';
import { lisGnuplot, niveauxExacts, niveauxGrille } from './niveaux.js';

function discret(n) {
  return n.en || n.smooth || n['smooth cycle'] || n['sharp cycle'] || n['only marks']
    || n.ycomb || n.xcomb || n.ybar || n.xbar || n['const plot'] || (n.marque && n.marque !== 'none');
}

function abscisses(a, b, n) {
  const X = new Array(n);
  for (let i=0; i<n; i++) X[i] = a + ((b-a)*i)/(n-1);
  return X;
}

// Le parcours en longueur n'est utile que pour un nœud positionné sur le tracé.
function position(points) {
  let m;
  return t => {
    m ??= parcours(points());
    return m.en(t * m.total).p;
  };
}

// Une coupure n'ajoute aucune distance au tracé. En particulier, un nœud
// à mi-chemin de 1/x doit rester sur une branche, même avec deux arcs symétriques.
function parcours(L) {
  if (!L.includes(null)) return metre(L);
  const morceaux = [];
  let total = 0;
  for (let i = 0; i < L.length;) {
    if (!L[i]) { i++; continue; }
    const debut = i++;
    while (L[i]) i++;
    if (i - debut < 2) continue;
    const m = metre(L.slice(debut, i));
    morceaux.push({ m, avant: total });
    total += m.total;
  }
  if (!morceaux.length) return metre([L.find(Boolean)]);
  return { total, en(d) {
    const { m, avant } = morceaux.find(q => d <= q.avant + q.m.total) || morceaux.at(-1);
    return m.en(d - avant);
  } };
}

export class Traces {
  plot(o, env) {
    const it = this.it, e = this.e, f = it.applique(o.o, e, env), n = f.n, sonde = it.sonde;
    it.sonde = !o.l; try { this.tracePlot(o, env, f, n); } finally { it.sonde = sonde; }
    this.e = { ...e, n: { ...e.n } };
  }
  tracePlot(o, env, f, n) {
    const it = this.it, e = this.e;
    let L, fine = false;
    if (o.niveaux) { this.niveaux(o.niveaux, env); return; }
    if (o.l) L = o.l.map(c => it.coord(c, e, env).p);
    else {
      const v = n.vari || 'x', w = env.enfant();
      const point = x => {
        w.v[v] = Math.abs(x) < 1e-12 ? 0 : x;
        const p = it.coord(o.c, e, w).p;
        return isFinite(p[0]) && isFinite(p[1]) && Math.abs(p[1]) < 1e5 ? p : null;
      };
      let X;
      if (n.en) {
        X = it.deplie(decoupeListe(it.subst(n.en, env)).l, env).map(z => typeof z === 'number' ? z : compile(z)(env));
        it.compte(X.length);
      } else {
        const [a, b] = coupe(n.dom || '-5:5', ':').map(z => compile(nu(z))(env));
        const N = Math.max(2, Math.min(4000, Math.round(n.ech_ || 25)));
        it.compte(N);
        // Sous vingt points, une ligne brisée peut être voulue.
        fine = N >= 20 && !discret(n) && coeurPret();
        if (fine) {
          const r = graphe(o.c, e, env, v, N, a, b, it.k);
          if (r) {
            this.ajouteArcs(r, o.relie);
            this.f = position(() => abscisses(a,b,N).map(point));
            return;
          }
        }
        X = abscisses(a, b, N);
      }
      const k = fine ? 1.5*it.k : it.k;
      const graine = it.pts.get('§alea'), P = X.map(point);
      // Une courbe tirée au sort n'a pas d'autre valeur entre ses points : ni point de plus, ni coupure.
      L = discret(n) || it.pts.get('§alea') !== graine ? P : echantillonne(X, point, [k,k], P);
      it.compte(Math.max(0, L.length - X.length));
    }
    this.courbePoints(L, n, o.relie, fine);
    const V = L.filter(Boolean);
    if (n.marque && n.marque !== 'none') this.marquage = [V, n, f];
    if (V.length) this.f = position(() => L);
  }
  /** Lignes de niveau d'un petit programme gnuplot : « set cntrparam levels discrete … ; splot f(x,y) ». */
  niveaux(brut, env) {
    const it = this.it, G = lisGnuplot(it.subst(brut, env), env); if (!G) throw new ErreurTikz('plot[raw gnuplot] : « splot f(x,y) » attendu');
    const { m, x, y } = this.e, vue = (a, b) => ap(m, [a * x[0] + b * y[0], a * x[1] + b * y[1]]), d = [...G.x, ...G.y];
    let P = null; const N = 97, grille = () => { if (P) return P; const f = compile(G.f), w = env.enfant(); P = []; it.compte(N * N); for (let j = 0; j < N; j++) for (let i = 0; i < N; i++) { w.v.x = d[0] + ((d[1] - d[0]) * i) / (N - 1); w.v.y = d[2] + ((d[3] - d[2]) * j) / (N - 1); const z = f(w); P.push(isFinite(z) ? [w.v.x, w.v.y, z] : null); } return P; };
    const V = G.L || (() => { const Z = grille().filter(Boolean).map(p => p[2]), a = Math.min(...Z), b = Math.max(...Z); return Array.from({ length: G.n }, (_, i) => a + ((i + 1) * (b - a)) / (G.n + 1)); })();
    const S = niveauxExacts(G.f, ['x', 'y'], d, V, vue, it.k, env, 160) || V.flatMap(z => niveauxGrille(grille(), N, N, z).map(l => ({ p0: vue(...l[0]), g: l.slice(1).map(p => ({ p: vue(...p) })) })));
    for (const q of S) { this.nouv(q.p0); q.g.forEach(z => this.seg(z)); if (q.ferme) this.sp.ferme = 1; }
    this.sp = null;
  }
  /** Un morceau de courbe sans coupure, en arcs de Bézier. */
  arcs(L, relie, coin) {
    const k = this.it.k, r = lisse(L.map(p => [p[0] * k, p[1] * k]), coin);
    if (!r) return false;
    this.ajouteArcs(r, relie, L[0], L.at(-1));
    return true;
  }
  ajouteArcs(r, relie, premier, dernier) {
    const k = this.it.k, v = p => [p[0]/k, p[1]/k], debut = premier || v(r.p0);
    if (relie && this.sp) this.seg({ p: debut }); else this.nouv(debut);
    for (const z of r.g) this.seg({ c1: v(z.c1), c2: v(z.c2), p: v(z.p), trace: 1 });
    if (dernier) this.sp.g.at(-1).p = this.cu = dernier;
  }
  courbePoints(L, n, relie, fine) {
    if (n['only marks']) return;
    const V = L.filter(Boolean);
    if (n.ycomb || n.xcomb) { V.forEach(p => { const q = ap(inv(this.e.m), p); this.nouv(ap(this.e.m, n.xcomb ? [0, q[1]] : [q[0], 0])); this.seg({ p }); }); return; }
    if (n.ybar || n.xbar) { /* une barre de 10 pt, centrée sur sa valeur */
      const l = (n['bar width'] && n['bar width'] !== true ? this.it.lon(n['bar width'], this.env, PT) : 10 * PT) / 2, o = n['bar shift'] && n['bar shift'] !== true ? this.it.lon(n['bar shift'], this.env, PT) : 0;
      for (const p of V) { const q = ap(inv(this.e.m), p), C = n.ybar ? [[q[0] + o - l, 0], [q[0] + o - l, q[1]], [q[0] + o + l, q[1]], [q[0] + o + l, 0]] : [[0, q[1] + o - l], [q[0], q[1] + o - l], [q[0], q[1] + o + l], [0, q[1] + o + l]], [a, ...r] = C.map(z => ap(this.e.m, z)); this.nouv(a); for (const z of r) this.seg({ p: z }); this.sp.ferme = 1; }
      return;
    }
    let deb = !relie;
    if (n.smooth && !n['smooth cycle'] && V.length >= 12 && V.length === L.length && this.arcs(V, relie, 50)) return;
    if (fine) {
      const M = [[]]; for (const p of L) if (p) M.at(-1).push(p); else if (M.at(-1).length) M.push([]);
      let r = relie; for (const m of M) { if (m.length < 2) continue; if (!this.arcs(m, r)) { if (r && this.sp) this.seg({ p: m[0] }); else this.nouv(m[0]); m.slice(1).forEach(p => this.seg({ p })); } r = false; }
      return;
    }
    if ((n.smooth || n['smooth cycle']) && V.length > 2 && V.length === L.length) {
      const cy = !!n['smooth cycle'], N = V.length, g = j => (cy ? V[(j + N) % N] : V[Math.max(0, Math.min(N - 1, j))]), u = (n.tension ?? 0.55) * 0.2775;
      if (relie && this.sp) this.seg({ p: V[0] }); else this.nouv(V[0]);
      for (let j = 0; j < (cy ? N : N - 1); j++) { const p = g(j - 1), q = g(j), r = g(j + 1), s = g(j + 2); this.seg({ c1: [q[0] + (r[0] - p[0]) * u, q[1] + (r[1] - p[1]) * u], c2: [r[0] - (s[0] - q[0]) * u, r[1] - (s[1] - q[1]) * u], p: r }); }
      if (cy) this.sp.ferme = 1;
      return;
    }
    let av = null;
    for (const p of L) { if (!p) { deb = true; av = null; continue; } if (deb) { this.nouv(p); deb = false; } else { if (n['const plot'] && av) this.seg({ p: [p[0], av[1]] }); this.seg({ p }); } av = p; }
    if (n['sharp cycle'] && this.sp) this.sp.ferme = 1;
  }
}
