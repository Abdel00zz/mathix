/* Du chemin à l'image : traits, fonds, pointes, décorations, marques.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. */
import { ap, comp, rot, tr, mel, dist, bez, f2, a2, unionBoite, metre } from './geometrie.js';
import { lisse01, tailleTete, longueurTete, hache } from './etat.js';
import { allerRetour, borne01, metamorphose, portion } from './animation.js';
import { compile, porteUnite, DEG } from './expression.js';
import { programme, nu } from './lecture.js';

export class Trace {
  /* ---------- tracé ---------- */
  P(p) { return [p[0] * this.k, -p[1] * this.k]; }
  ajoute(t, a, e) { const n = { t, a, e }; this.sortie.g.push(n); return n; }
  etend(x0, y0, x1, y1) { if (isFinite(x0 + y0 + x1 + y1)) this.sortie.b = unionBoite(this.sortie.b, [x0, y0, x1, y1]); }
  etendChemin(S, ep) {
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    const v = p => { if (p[0] < x0) x0 = p[0]; if (p[0] > x1) x1 = p[0]; if (p[1] < y0) y0 = p[1]; if (p[1] > y1) y1 = p[1]; };
    for (const q of S) { v(q.p0); let a = q.p0; for (const z of q.g) { if (z.c1) for (const t of [0.25, 0.5, 0.75]) v(bez(a, z.c1, z.c2, z.p, t)); v(z.p); a = z.p; } }
    const k = this.k, m = ep / 2;
    this.etend(x0 * k - m, -y1 * k - m, x1 * k + m, -y0 * k + m);
  }
  def(cle, fait) { const id = `${this.prefixe}-d${hache(cle)}`; this.sortie.defs.push({ ...fait(id), id }); return `url(#${id})`; }
  motif(nom, c) {
    return this.def(nom + c, id => {
      const L = d => ({ t: 'path', a: { d, stroke: c, 'stroke-width': 0.8, fill: 'none' } }), e = [];
      if (/dots|stars/.test(nom)) e.push({ t: 'circle', a: { cx: 3.5, cy: 3.5, r: 0.9, fill: c } });
      else {
        if (/north east|crosshatch/.test(nom)) e.push(L('M-1 8L8 -1M-1 1L1 -1M6 8L8 6'));
        if (/north west|crosshatch/.test(nom)) e.push(L('M-1 -1L8 8M6 -1L8 1M-1 6L1 8'));
        if (/horizontal|^grid|bricks/.test(nom)) e.push(L('M0 3.5H7'));
        if (/vertical|^grid|bricks/.test(nom)) e.push(L('M3.5 0V7'));
      }
      return { t: 'pattern', a: { id, width: 7, height: 7, patternUnits: 'userSpaceOnUse' }, e };
    });
  }
  degrade(s) {
    const blanc = this.pal.couleur('white');
    return this.def(['g', s.g1, s.gm, s.g2, s.gd, s.ga].join('|'), id => {
      const st = [[0, s.g1 || blanc], ...(s.gm ? [[s.gd === 'b!' ? 0.35 : 0.5, s.gm]] : []), [1, s.g2 || blanc]].map(([o, c]) => ({ t: 'stop', a: { offset: o, 'stop-color': c } }));
      if (s.gd === 'i' || s.gd === 'b!') return { t: 'radialGradient', a: s.gd === 'i' ? { id, cx: 0.5, cy: 0.5, r: 0.7 } : { id, cx: 0.36, cy: 0.32, r: 0.72 }, e: st };
      const h = s.gd === 'l';
      return { t: 'linearGradient', a: { id, x1: 0, y1: 0, x2: h ? 1 : 0, y2: h ? 0 : 1, ...(s.ga ? { gradientTransform: `rotate(${-s.ga} .5 .5)` } : {}) }, e: st };
    });
  }
  remplissage(s) { return s.g2 ? this.degrade(s) : s.motif ? this.motif(s.motif, s.mcol || (s.trait && s.trait !== 'none' ? s.trait : s.col)) : s.fond; }
  /** Motif des tirets. Pour un segment immobile de longueur L (px), il est ajusté : un tiret plein à chaque bout. */
  tirets(s, L = 0) {
    if (!s.tir) return null;
    const T = s.tir.map(v => Math.max(v, 0.05) * this.px), P = T.reduce((a, b) => a + b, 0); let z = 1;
    if (L > P && T.length === 2) { const n = Math.max(1, Math.round((L + T[1]) / P)); z = L / (n * P - T[1]); if (z < 0.7 || z > 1.4) z = 1; }
    return T.map(v => (v * z < 0.12 ? f2(v * z) : +(v * z).toFixed(3))).join(' ');
  }

  /* ---------- gestes d'animation ---------- */
  /** État d'un geste : opacité, échelle, décalage (px) ; `de` est la place finale de l'objet, en cm. */
  geste(an, de) {
    let op = 1, z = 1, x = 0, y = 0, r = 0;
    if (an.pousse !== undefined) { const u = Math.max(0, an.pousse); z *= u; op *= borne01(4 * u); }
    if (an.monte !== undefined) { const u = borne01(an.monte); y += (1 - u) * this.police * 0.7; op *= u; }
    if (an.pulse !== undefined) z *= 1 + 0.12 * allerRetour(an.pulse);
    if (an.vient) { const u = an.vient.u, A = this.P(an.vient.p), B = this.P(de); x += (A[0] - B[0]) * (1 - u); y += (A[1] - B[1]) * (1 - u); op *= borne01(5 * u); }
    if (an.suit) { x += an.suit.d[0] * this.k; y -= an.suit.d[1] * this.k; }
    if (an.secoue !== undefined) { const u = borne01(an.secoue); r = 7 * Math.sin(6 * Math.PI * u) * Math.sin(Math.PI * u); }
    return { op, z, x, y, r };
  }
  /** Exécute `dessin` et place ce qu'il ajoute dans un groupe agrandi autour de c et décalé. */
  deplace(q, c, dessin) {
    const r = this.isole(dessin), s = this.sortie, b = r.b || [0, 0, 0, 0], o = c || [(b[0] + b[2]) / 2, (b[1] + b[3]) / 2];
    if (r.g.length) s.g.push({ t: 'g', a: { transform: q.z === 1 && !q.x && !q.y && !q.r ? null : `translate(${f2(o[0] + q.x)} ${f2(o[1] + q.y)})${q.r ? ` rotate(${f2(q.r)})` : ''} scale(${+q.z.toFixed(4)}) translate(${f2(-o[0])} ${f2(-o[1])})` }, e: r.g });
    s.defs.push(...r.defs); s.et.push(...r.et); s.b = unionBoite(s.b, r.b); if (r.cadre) s.cadre = r.cadre;
  }
  trace(S, e, cmd) {
    const an = e.s.an; if (!an) { this.traceNet(S, e, cmd); return; }
    S = S.filter(q => q.g.length); if (!S.length) return;
    this.etendChemin(S, 0); /* le cadre est celui de la figure achevée */
    if (an.def) { const f = an.def.u === 1 ? null : this.deforme(S, { ...an.def, u: 1 }); S = this.deforme(S, an.def); this.etendChemin(f || S, 0); }
    if (an.dev && an.dev.S) S = this.metamorphose(S, an.dev);
    if (an.suit) this.etendSuit(an.suit, () => this.etendChemin(S, 0));
    const q = this.geste(an, S[0].p0), s = { ...e.s, an: null };
    if (q.op < 1) { s.op *= q.op; if (s.of != null) s.of *= q.op; if (s.od != null) s.od *= q.op; }
    if (q.op <= 0 || q.z <= 0) return;
    const f = { ...e, s }, tr = an.tr || (an.ecris !== undefined ? [0, an.ecris] : null), dessin = () => (tr && !(tr[0] <= 0 && tr[1] >= 1) ? this.traceEnCours(S, f, cmd, tr[0], tr[1]) : this.traceNet(S, f, cmd));
    if (q.z !== 1 || q.x || q.y || q.r) this.deplace(q, null, dessin); else dessin();
    if (an.flash > 0 && an.flash < 1) { const b = this.isole(() => this.etendChemin(S, 0)).b; this.eclat([(b[0] + b[2]) / 2 + q.x, (b[1] + b[3]) / 2 + q.y], (b[2] - b[0]) / 2, (b[3] - b[1]) / 2, an.flash, s); }
  }
  /** Image des sous-chemins par (x, y) ↦ (X, Y), au degré u : 0 rien, 1 toute la transformation. */
  deforme(S, d) {
    const { u, B, I, env: w } = d; if (!u) return S;
    const T = p => { const q = ap(I, p); w.v.x = q[0]; w.v.y = q[1]; const a = d.X(w), b = d.Y(w), z = isFinite(a + b) ? ap(B, [q[0] + (a - q[0]) * u, q[1] + (b - q[1]) * u]) : null; return z && Math.abs(z[0]) < 1e4 && Math.abs(z[1]) < 1e4 ? z : null; }, R = [];
    for (const L of this.aplatit(S, 12)) { /* un segment droit peut se courber : on le découpe */
      const P = [L[0]]; for (let i = 1; i < L.length; i++) { const n = Math.max(1, Math.min(48, Math.ceil(dist(L[i - 1], L[i]) / 0.2))); for (let j = 1; j <= n; j++) P.push(mel(L[i - 1], L[i], j / n)); }
      this.compte(P.length); let q = null; const f = dist(P[0], P.at(-1)) < 1e-9; let entier = true;
      for (const p of P) { const z = T(p); if (!z) { q = null; entier = false; continue; } if (!q) R.push((q = { p0: z, g: [] })); else q.g.push({ p: z }); }
      if (f && entier && q) q.ferme = 1;
    }
    return R.filter(q => q.g.length);
  }
  metamorphose(S, d) {
    this.etendChemin(d.S, 0); if (d.u <= 0) return S; if (d.u >= 1) return d.S;
    const A = this.aplatit(S), B = this.aplatit(d.S), fin = L => { const m = L.reduce((s, p) => [s[0] + p[0] / L.length, s[1] + p[1] / L.length], [0, 0]); return [m, m]; };
    return Array.from({ length: Math.max(A.length, B.length) }, (_, i) => metamorphose(A[i] || fin(B[i]), B[i] || fin(A[i]), d.u)).filter(q => q.g.length);
  }
  /* Le cadre contient l'objet à tous les points de sa route. */
  etendSuit(s, f) { const b = this.isole(f).b, k = this.k; if (b) this.etend(b[0] + s.b[0] * k, b[1] - s.b[3] * k, b[2] + s.b[2] * k, b[3] - s.b[1] * k); }
  /** Des rayons partent autour d'un objet, puis s'éteignent. */
  eclat(c, w, h, u, s) {
    const m = 5 * this.px, a = lisse01(borne01(u * 1.4)), b = lisse01(borne01(u * 1.4 - 0.4)), l = 11 * this.px; let d = '';
    for (let i = 0; i < 12; i++) { const t = (i * Math.PI) / 6, x = Math.cos(t), y = Math.sin(t), r = q => [c[0] + x * (w + m + l * q), c[1] + y * (h + m + l * q)]; d += `M${a2(r(b))}L${a2(r(a))}`; }
    this.ajoute('path', { d, fill: 'none', stroke: s.col, 'stroke-width': f2(1.2 * this.px), 'stroke-linecap': 'round' });
  }
  /** Le trait avance, sa pointe au bout ; la surface se colore quand le contour est bien engagé. */
  traceEnCours(S, e, cmd, a, b) {
    const s = e.s, n = e.n || {}, plein = /^(?:fill|filldraw|shade|shadedraw)$/.test(cmd) || (s.fond && s.fond !== 'none') || s.motif || s.g2, trait = /^(?:draw|filldraw|shadedraw)$/.test(cmd) || (s.trait && s.trait !== 'none');
    if (plein) { const m = trait ? borne01((b - 0.4) / 0.6) : borne01(b); if (m > 0) this.traceNet(S, { ...e, n: {}, s: { ...s, trait: 'none', fl: null, op: s.op * m, of: s.of != null ? s.of * m : s.of } }, /^shade/.test(cmd) ? 'shade' : cmd === 'filldraw' ? 'fill' : cmd); }
    if (!trait) return;
    let m = n;
    if (n.deco && n.decorer && n.deco.type) { S = this.decore(S, n.deco, e, s.trait); m = { ...n, deco: { ...n.deco, type: null } }; }
    const r = portion(S, a, b); if (!r.S.length) return;
    const g = { ...s, trait: s.trait && s.trait !== 'none' ? s.trait : s.col, fond: null, motif: null, g2: null, enRoute: true };
    if (s.fl && r.L > 0) { /* une pointe plus longue que le trait déjà tracé grandit avec lui */
      const w = this.epais(s), l = r.L * this.k; g.fl = s.fl.map(t => { const q = t ? Math.min(1, l / (1.5 * longueurTete(t, w) || 1)) : 1; return q < 1 ? { ...t, e: (t.e || 1) * q } : t; });
    }
    this.traceNet(r.S, { ...e, n: m, s: g }, 'draw');
  }

  /** Trace des sous-chemins (en cm) avec le style de l'état e. */
  traceNet(S, e, cmd) {
    S = S.filter(q => q.g.length);
    if (!S.length) return;
    const s = e.s, n = e.n || {};
    let trait = s.trait, fond = s.fond;
    if (cmd === 'draw' || cmd === 'filldraw' || cmd === 'shadedraw') trait = trait || s.col;
    if (cmd === 'fill' || cmd === 'filldraw') fond = fond || s.col;
    if (trait === 'none') trait = null;
    const plein = cmd === 'shade' || cmd === 'shadedraw' || s.g2 ? this.degrade(s.g2 ? s : { ...s, g1: this.pal.couleur('gray'), g2: this.pal.couleur('white'), gd: 't' }) : s.motif ? this.motif(s.motif, s.mcol || trait || s.col) : fond;
    const w = this.epais(s);
    if (n.pre) for (const p of n.pre) this.trace(S, this.applique(p, { ...e, n: {}, s: { ...s, trait: null, fond: null, fl: null } }, this.envC), 'path');
    if (n.cadre) { const b = this.sortie.b; this.sortie.b = null; this.etendChemin(S, 0); this.sortie.cadre = this.sortie.b; this.sortie.b = unionBoite(b, this.sortie.cadre); }
    if (n.deco && n.decorer && n.deco.type) S = this.decore(S, n.deco, e, trait);
    if (!S.length) return;
    this.etendChemin(S, trait ? w : 0);
    if (plein && plein !== 'none') {
      if (s.motif && s.fond) this.ajoute('path', { d: this.d(S, s), fill: s.fond, 'fill-opacity': s.of ?? s.op });
      this.ajoute('path', { d: this.d(S, s), fill: plein, 'fill-opacity': s.of ?? s.op, 'fill-rule': s.er ? 'evenodd' : null });
    }
    if (trait) {
      const op = s.od ?? s.op, der = S[S.length - 1], pr = S[0];
      let rac = null;
      const tetes = [];
      if (!der.ferme && (s.fl || s.sg || s.sd)) {
        const G = der.g[der.g.length - 1], F = pr.g[0];
        const u = (a, b) => { const A = this.P(a), B = this.P(b), L = Math.hypot(B[0] - A[0], B[1] - A[1]) || 1; return [(B[0] - A[0]) / L, (B[1] - A[1]) / L]; };
        const avant = G.c2 && dist(G.c2, G.p) > 1e-6 ? G.c2 : G.c1 && dist(G.c1, G.p) > 1e-6 ? G.c1 : der.g.length > 1 ? der.g[der.g.length - 2].p : der.p0;
        const apres = F.c1 && dist(F.c1, pr.p0) > 1e-6 ? F.c1 : F.c2 && dist(F.c2, pr.p0) > 1e-6 ? F.c2 : F.p;
        const fin = u(avant, G.p), deb = u(apres, pr.p0), [fa, fb] = s.fl || [];
        rac = [s.sg, s.sd];
        const lt = f => (f ? longueurTete(f, w) : 0);
        if (fb) { const q = this.P(G.p); tetes.push([[q[0] - fin[0] * s.sd, q[1] - fin[1] * s.sd], fin, fb]); rac[1] += lt(fb); }
        if (fa) { const q = this.P(pr.p0); tetes.push([[q[0] - deb[0] * s.sg, q[1] - deb[1] * s.sg], deb, fa]); rac[0] += lt(fa); }
        rac.push(deb, fin);
      }
      const rond = s.tir && s.tir[0] === 0, courbe = S.some(q => q.g.length > 6 || q.g.some(z => z.c1)), fixe = !e.s.enRoute && this.immobile(S), seul = fixe && S.length === 1 && !der.ferme && der.g.length === 1 && !courbe;
      const droit = fixe && !courbe && !s.tir && w < 2.6 && S.every(q => q.g.every((z, i) => { const p = i ? q.g[i - 1].p : q.p0; return Math.abs(p[0] - z.p[0]) < 1e-6 || Math.abs(p[1] - z.p[1]) < 1e-6; }));
      const a = { d: this.d(S, s, rac), fill: 'none', stroke: trait, 'stroke-width': f2(rond ? w * 1.5 : w), 'stroke-dasharray': this.tirets(s, seul ? dist(der.p0, der.g[0].p) * this.k - (rac ? rac[0] + rac[1] : 0) : 0), 'stroke-linecap': rond ? 'round' : s.cap || (courbe && !s.tir && !s.fl && !der.ferme ? 'round' : s.cap), 'stroke-linejoin': s.join || (s.rc || courbe ? 'round' : 'miter'), 'shape-rendering': droit && !s.rc ? 'crispEdges' : null, opacity: op < 1 ? op : null };
      if (s.dbl) { const d = s.dbl.d * this.px; this.ajoute('path', { ...a, 'stroke-width': f2(2 * w + d) }); this.ajoute('path', { ...a, stroke: s.dbl.c, 'stroke-width': f2(d) }); } else this.ajoute('path', a);
      for (const [p, d, f] of tetes) this.tete(p, d, f, w, trait, op);
    }
    if (n.post) for (const p of n.post) {
      const f = this.applique(p, { ...e, n: {}, s: { ...s, trait: null, fond: null, motif: null, g2: null, fl: null } }, this.envC);
      if (f.n.deco && (f.n.deco.type === 'markings' || f.n.deco.marques)) this.marques(S, f.n.deco, { ...e, n: {} }); else this.trace(S, f, 'path');
    }
    if (n.deco && n.decorer && n.deco.marques) this.marques(S, n.deco, { ...e, n: {} });
  }
  /** Données SVG d'un ensemble de sous-chemins. rac = [recul début, recul fin, dir. début, dir. fin] */
  d(S, s, rac) {
    let d = '';
    const der = S.length - 1;
    for (let i = 0; i <= der; i++) {
      const q = S[i], G = q.g;
      let p0 = this.P(q.p0), pf = null;
      if (rac) {
        if (i === 0 && rac[0]) p0 = [p0[0] - rac[2][0] * rac[0], p0[1] - rac[2][1] * rac[0]];
        if (i === der && rac[1]) { const z = this.P(G[G.length - 1].p); pf = [z[0] - rac[3][0] * rac[1], z[1] - rac[3][1] * rac[1]]; }
      }
      if (s.rc && G.length > 1 && G.every(z => !z.c1)) { d += this.arrondi(q, s.rc, p0, pf); continue; }
      d += 'M' + a2(p0);
      for (let j = 0; j < G.length; j++) {
        const z = G[j], p = pf && j === G.length - 1 ? pf : this.P(z.p);
        d += z.c1 ? `C${a2(this.P(z.c1))} ${a2(this.P(z.c2))} ${a2(p)}` : 'L' + a2(p);
      }
      if (q.ferme) d += 'Z';
    }
    return d;
  }
  arrondi(q, rc, p0, pf) {
    const V = [p0, ...q.g.map(z => this.P(z.p))];
    if (pf) V[V.length - 1] = pf;
    if (q.ferme && Math.hypot(V[0][0] - V[V.length - 1][0], V[0][1] - V[V.length - 1][1]) < 0.02) V.pop();
    const n = V.length;
    let d = '';
    for (let k = 0; k < n; k++) {
      const a = V[(k - 1 + n) % n], b = V[k], c = V[(k + 1) % n];
      if (!q.ferme && (k === 0 || k === n - 1)) { d += (k ? 'L' : 'M') + a2(b); continue; }
      const la = Math.hypot(a[0] - b[0], a[1] - b[1]) || 1, lc = Math.hypot(c[0] - b[0], c[1] - b[1]) || 1, r = Math.min(rc, la / 2, lc / 2);
      d += (d ? 'L' : 'M') + a2([b[0] + ((a[0] - b[0]) / la) * r, b[1] + ((a[1] - b[1]) / la) * r]) + 'Q' + a2(b) + ' ' + a2([b[0] + ((c[0] - b[0]) / lc) * r, b[1] + ((c[1] - b[1]) / lc) * r]);
    }
    return d + (q.ferme ? 'Z' : '');
  }
  tete(p, u, f, w, c, op) {
    const e = tailleTete(w) * (f.e || 1), [x, y] = p, o = f.inv ? -1 : 1, z = f.inv ? 10 : 0;
    const a = (l, h) => a2([x - u[0] * (l * o + z) * e - u[1] * h * e, y - u[1] * (l * o + z) * e + u[0] * h * e]), q = op < 1 ? op : null, D = Math.min(9, f.d || 1);
    for (let i = 0; i < D; i++) {
      const g = i * 7.5;
      if (f.t === 'B' || f.t === 'SB') this.ajoute('path', { d: `M${a(0, 5)}L${a(0, -5)}`, stroke: c, 'stroke-width': f2(w), fill: 'none', opacity: q });
      if (f.t === 'B') continue;
      if (f.t === 'O') { const r = 3 * e; this.ajoute('circle', { cx: f2(x - u[0] * r), cy: f2(y - u[1] * r), r: f2(r), fill: f.o ? 'none' : c, stroke: c, 'stroke-width': f2(w), opacity: q }); continue; }
      if (f.t === 'H') { const h = 5.6 * (f.cote || 1); this.ajoute('path', { d: `M${a(0, 0)}C${a(-5.6, 0)} ${a(-5.6, h)} ${a(0, h)}`, fill: 'none', stroke: c, 'stroke-width': f2(w), 'stroke-linecap': 'round', opacity: q }); continue; }
      if (f.t === 'T') { this.ajoute('path', { d: `M${a(g + 5, 5)}C${a(g + 3.4, 1.8)} ${a(g + 1.6, 0.5)} ${a(g, 0)}C${a(g + 1.6, -0.5)} ${a(g + 3.4, -1.8)} ${a(g + 5, -5)}`, fill: 'none', stroke: c, 'stroke-width': f2(Math.max(w, 1)), 'stroke-linecap': 'round', opacity: q }); continue; }
      const d = f.t === 'L' ? `M${a(g, 0)}C${a(g + 4, 1)} ${a(g + 8, 2.4)} ${a(g + 11, 4)}L${a(g + 11, -4)}C${a(g + 8, -2.4)} ${a(g + 4, -1)} ${a(g, 0)}Z` : f.t === 'G' ? `M${a(g, 0)}L${a(g + 9, 4.5)}L${a(g + 9, -4.5)}Z` : `M${a(g, 0)}L${a(g + 10.5, 4)}L${a(g + 7.6, 0)}L${a(g + 10.5, -4)}Z`;
      this.ajoute('path', { d, fill: f.o ? this.pal.couleur('white') : c, stroke: f.o ? c : null, 'stroke-width': f.o ? f2(w) : null, opacity: q });
    }
  }

  /* ---------- le long d'un chemin ---------- */
  /** Polyligne en cm, avec les longueurs cumulées. */
  aplatit(S, pas = 24) {
    return S.filter(q => q.g.length).map(q => {
      const L = [q.p0]; let a = q.p0;
      for (const z of q.g) { if (z.c1) for (let i = 1; i <= pas; i++) L.push(bez(a, z.c1, z.c2, z.p, i / pas)); else L.push(z.p); a = z.p; }
      if (q.ferme && dist(a, q.p0) > 1e-9) L.push(q.p0);
      return L;
    });
  }
  decore(S, o, e, trait) {
    const env = this.envC, k = this.k, pt = x => this.lpx(x, env) / k, am = o.amplitude ? pt(o.amplitude) : (2.5 * this.px) / k, seg = o['segment length'] ? pt(o['segment length']) : (10 * this.px) / k, lev = o.raise ? pt(o.raise) : 0, av = o['pre length'] ? pt(o['pre length']) : 0, apr = o['post length'] ? pt(o['post length']) : 0, sens = o.mirror ? -1 : 1, R = [];
    if (/brace/.test(o.type)) {
      for (const q of S) { const b = q.g[q.g.length - 1].p; this.accolade(q.p0, b, (o.amplitude ? am : (5 * this.px) / k) * sens, lev * sens, R); }
      return R;
    }
    if (o.type === 'markings') return S;
    if (o.type === 'texte') { this.leLong(S, o, e, lev); return []; }
    for (const L of this.aplatit(S)) {
      const M = metre(L), T = M.total, N = Math.max(1, Math.round((T - av - apr) / seg)), P = (t, h) => { const { p, u } = M.en(t); return [p[0] - u[1] * h * sens, p[1] + u[0] * h * sens]; };
      const pts = [], fin = T - apr, l = (fin - av) / N;
      this.compte(N * 12);
      if (o.type === 'zigzag') { pts.push(P(0, 0), P(av, 0)); for (let i = 0; i < N; i++) pts.push(P(av + (i + 0.25) * l, am), P(av + (i + 0.75) * l, -am)); pts.push(P(fin, 0), P(T, 0)); } else if (o.type === 'saw') { pts.push(P(0, 0), P(av, 0)); for (let i = 0; i < N; i++) pts.push(P(av + (i + 1) * l, am), P(av + (i + 1) * l, 0)); pts.push(P(T, 0)); } else if (o.type === 'snake') { pts.push(P(0, 0)); for (let i = 0; i <= N * 12; i++) pts.push(P(av + (i / 12) * l, am * Math.sin((i / 12) * 2 * Math.PI))); pts.push(P(T, 0)); } else if (o.type === 'coil') { const asp = o.aspect ? this.num(o.aspect, env) : 0.5; pts.push(P(0, 0)); const D = am * asp; for (let i = 0; i <= N * 20; i++) { const t = i / 20, c = av + D + ((fin - av - 2 * D) * i) / (N * 20); pts.push(P(c - D * Math.cos(t * 2 * Math.PI), am * Math.sin(t * 2 * Math.PI))); } pts.push(P(T, 0)); } else if (o.type === 'bumps') { for (let i = 0; i <= N * 12; i++) pts.push(P(av + (i / 12) * l, am * Math.abs(Math.sin((i / 12) * Math.PI)))); } else if (o.type === 'random steps') { pts.push(P(0, 0)); for (let i = 1; i < N; i++) { const q = P(av + i * l, 0); pts.push([q[0] + (2 * this.alea() - 1) * am, q[1] + (2 * this.alea() - 1) * am]); } pts.push(P(T, 0)); } else if (o.type === 'ticks') { for (let i = 0; i <= N; i++) R.push({ p0: P(i * l, -am), g: [{ p: P(i * l, am) }] }); continue; } else if (o.type === 'border') { const a = (o.angle ? this.num(o.angle, env) : 45) * DEG; for (let i = 0; i <= N; i++) R.push({ p0: P(i * l, 0), g: [{ p: P(i * l + am * Math.cos(a), am * Math.sin(a)) }] }); continue; } else if (o.type === 'lineto' || o.type === 'curveto') { L.forEach((_, i) => pts.push(P(M.c[i], lev))); } else { this.ignores.add('decoration=' + o.type); R.push(...S); return R; }
      if (lev && o.type !== 'lineto') for (let i = 0; i < pts.length; i++) { const { u } = M.en(Math.min(T, (i / (pts.length - 1)) * T)); pts[i] = [pts[i][0] - u[1] * lev, pts[i][1] + u[0] * lev]; }
      R.push({ p0: pts[0], g: pts.slice(1).map(p => ({ p })) });
    }
    return R;
  }
  /** Texte posé lettre à lettre le long du chemin. */
  leLong(S, o, e, lev) {
    const env = this.envC, L = this.aplatit(S)[0]; if (!L) return; const M = metre(L), T = this.texte(nu(o.text || ''), env).replace(/\|[^|]*\|/g, '').replace(/~/g, ' '), al = /center|right/.exec(String(o['text align'] || '')), fmt = { taille: this.police };
    const J = T.match(/\$[^$]*\$|\\[A-Za-z]+|[\s\S]/g) || [], W = J.map(c => (c === ' ' ? this.police * 0.28 : this.mesure(c, fmt).w) / this.k), tot = W.reduce((a, b) => a + b, 0); let t = !al ? 0 : al[0] === 'center' ? (M.total - tot) / 2 : M.total - tot;
    J.forEach((c, i) => { const m = t + W[i] / 2; t += W[i]; if (c === ' ' || m < 0 || m > M.total) return; const { p, u } = M.en(m), h = lev + (this.police * 0.42) / this.k; this.noeud({ tx: c, p: [p[0] - u[1] * h, p[1] + u[0] * h], f: this.etatNoeud({ ...e, n: {} }, `inner sep=0pt,rotate=${f2(Math.atan2(u[1], u[0]) / DEG)}`, env) }, env); });
  }
  accolade(a, b, am, lev, R) {
    const L = dist(a, b) || 1, u = [(b[0] - a[0]) / L, (b[1] - a[1]) / L], n = [-u[1], u[0]], r = Math.min(Math.abs(am), L / 4), h = am / 2, P = (t, y) => [a[0] + u[0] * t + n[0] * (y + lev), a[1] + u[1] * t + n[1] * (y + lev)], c = (x, y, z) => ({ c1: x, c2: y, p: z });
    R.push({ p0: P(0, 0), g: [c(P(0, h), P(r * 0.4, h), P(r, h)), { p: P(L / 2 - r, h) }, c(P(L / 2 - r * 0.4, h), P(L / 2, h), P(L / 2, am)), c(P(L / 2, h), P(L / 2 + r * 0.4, h), P(L / 2 + r, h)), { p: P(L - r, h) }, c(P(L - r * 0.4, h), P(L, h), P(L, 0))] });
  }
  marques(S, o, e) {
    const env = this.envC;
    for (const L of this.aplatit(S)) {
      const M = metre(L);
      for (const brut of o.marques || []) {
        const m = /^(?:at position\s+([\s\S]+?)|between positions\s+([\s\S]+?)\s+and\s+([\s\S]+?)\s+step\s+([\s\S]+?))\s+with\s*\{([\s\S]*)\}$/.exec(brut.trim());
        if (!m) { this.ignores.add('mark'); continue; }
        const v = x => { const y = compile(nu(x))(env); return porteUnite(x, env) ? (y < 0 ? M.total + y : y) : y * M.total; }, T = [];
        if (m[1]) T.push(v(m[1])); else { const a = v(m[2]), b = v(m[3]), p = v(m[4]); for (let t = a; p > 0 && t <= b + 1e-9 && T.length < 2000; t += p) T.push(t); }
        for (const t of T) {
          this.compte();
          const { p, u } = M.en(t), an = Math.atan2(u[1], u[0]) / DEG, code = m[5].trim(), fl = /^\\arrow(?:reversed)?\s*(?:\[([^\]]*)\])?\s*\{([\s\S]*)\}\s*;?$/.exec(code), inverse = /^\\arrowreversed/.test(code);
          if (fl) {
            const f = this.applique(fl[1] || '', e, env), q = this.fleches('-' + (fl[2].includes('[') ? `{${fl[2]}}` : fl[2]), f.s), w = f.s.ep * this.px, d = inverse ? [-u[0], u[1]] : [u[0], -u[1]], z = this.P(p), a = 5 * tailleTete(w);
            const c = f.s.trait && f.s.trait !== 'none' ? f.s.trait : f.s.col;
            if (q && q[1]) this.tete([z[0] + d[0] * a, z[1] + d[1] * a], d, q[1], w, c, f.s.op);
          } else this.bloc(programme(code), { ...e, n: {}, m: comp(tr(p[0], p[1]), rot(an)), x: [1, 0], y: [0, 1], s: { ...e.s, fl: null } }, env.enfant());
        }
      }
    }
  }
}
