/* Du chemin à l'image : traits, fonds, pointes, décorations, marques.
   Méthodes de l'interprète (voir interprete.js), `this` est l'interprète. */
import { PT, ap, comp, rot, tr, mel, dist, bez, f2, a2, unionBoite, metre } from './geometrie.js';
import { lisse01, tailleTete, longueurTete, hache, TIRETS, NET } from './etat.js';
import { allerRetour, borne01, metamorphose, portion } from './animation.js';
import { compile, porteUnite, DEG } from './expression.js';
import { suite, nu, options } from './lecture.js';
import { melange } from './couleurs.js';

/* Tous les côtés sont horizontaux ou verticaux. */
const orthogonal = (p, q) => Math.abs(p[0] - q[0]) < 1e-6 || Math.abs(p[1] - q[1]) < 1e-6;
// SVG referme implicitement un fond. La diagonale qui en résulte exige le lissage.
const carre = (S, fond = false) => S.every(q => (!(fond || q.ferme) || orthogonal(q.p0, q.g.at(-1).p)) &&
  q.g.every((z, i) => !z.c1 && orthogonal(i ? q.g[i - 1].p : q.p0, z.p)));

const pointilles = new Set([TIRETS.dotted, TIRETS['densely dotted'], TIRETS['loosely dotted']]);
/* Un bout libre est rond jusqu'à « ultra thick » : il déborde d'un pixel à peine, adoucit le trait et comble le creux entre deux
   traits qui partent du même point. Plus épais, l'arrondi fausserait la longueur : le bout est droit, comme en TikZ. */
const BOUT_ROND = 1.6;
/* Une boule, de la lumière (−1) à sa couleur (0), puis à l'ombre (1). Le bord le plus proche de la lumière est au palier 0,3,
   le plus éloigné à 0,61 : l'ombre ne cesse de croître jusqu'au bord. */
const BOULE = [[0, -1], [0.07, -0.88], [0.14, -0.55], [0.21, -0.22], [0.28, 0], [0.37, 0.2], [0.45, 0.45], [0.53, 0.74], [0.61, 1]];
const MIXTES = new Set(Object.keys(TIRETS).filter(k => /^(?:densely |loosely )?dash ?dot/.test(k)).map(k => TIRETS[k])), mixte = t => MIXTES.has(t);

// Les extrema d'une coordonnée d'une cubique sont les racines de sa
// dérivée. Les tronçons à contrôles monotones n'en ont pas à l'intérieur.
function extrema(p, q, r, s, visite) {
  for (let i = 0; i < 2; i++) {
    const c = q[i] - p[i], m = r[i] - q[i], n = s[i] - r[i];
    if ((c >= 0 && m >= 0 && n >= 0) || (c <= 0 && m <= 0 && n <= 0)) continue;
    const a = c - 2 * m + n, b = m - c, delta = b * b - a * c;
    if (delta <= 0) continue;
    const u = -b - (b < 0 ? -1 : 1) * Math.sqrt(delta);
    const t = c / u, v = a ? u / a : 0;
    if (t > 0 && t < 1) visite(bez(p, q, r, s, t));
    if (v > 0 && v < 1) visite(bez(p, q, r, s, v));
  }
}

export class Trace {
  /* ---------- tracé ---------- */
  P(p) { return [p[0] * this.k, -p[1] * this.k]; }
  ajoute(t, a, e) { const n = { t, a, e }; this.sortie.g.push(n); return n; }
  etend(x0, y0, x1, y1) { if (isFinite(x0 + y0 + x1 + y1)) this.sortie.b = unionBoite(this.sortie.b, [x0, y0, x1, y1]); }
  etendChemin(S, ep) {
    let x0 = Infinity, y0 = Infinity, x1 = -Infinity, y1 = -Infinity;
    const v = p => { if (p[0] < x0) x0 = p[0]; if (p[0] > x1) x1 = p[0]; if (p[1] < y0) y0 = p[1]; if (p[1] > y1) y1 = p[1]; };
    for (const q of S) { v(q.p0); let a = q.p0; for (const z of q.g) { if (z.c1) extrema(a, z.c1, z.c2, z.p, v); v(z.p); a = z.p; } }
    const k = this.k, m = ep / 2;
    this.etend(x0 * k - m, -y1 * k - m, x1 * k + m, -y0 * k + m);
  }
  /** La pointe d'un angle aigu sort du trait. La marge de la figure en contient 3 px ; le cadre s'agrandit pour le reste. */
  etendAngles(S, w, limite) {
    for (const q of S) {
      const V = [q.p0, ...q.g.map(z => z.p)].map(p => this.P(p)).filter((p, i, L) => !i || Math.hypot(p[0] - L[i - 1][0], p[1] - L[i - 1][1]) > 1e-6), n = V.length;
      if (q.ferme && n > 2 && Math.hypot(V[0][0] - V[n - 1][0], V[0][1] - V[n - 1][1]) < 1e-6) V.pop();
      for (let i = q.ferme ? 0 : 1, m = V.length - (q.ferme ? 0 : 1); i < m; i++) {
        const b = V[i], [u, v] = [V.at(i - 1), V[(i + 1) % V.length]].map(a => { const l = Math.hypot(b[0] - a[0], b[1] - a[1]) || 1; return [(b[0] - a[0]) / l, (b[1] - a[1]) / l]; });
        const x = u[0] + v[0], y = u[1] + v[1], c = Math.hypot(x, y), s = Math.sqrt(Math.max(0, 1 - c * c / 4)); /* sinus du demi-angle */
        if (!c || s * limite < 1) continue; /* trop aigu : l'angle est coupé */
        const l = (w / 2 / s - 3) / c; if (l > 0) this.etend(b[0] + x * l, b[1] + y * l, b[0] + x * l, b[1] + y * l);
      }
    }
  }
  def(cle, fait) { const id = `${this.prefixe}-d${hache(cle)}`; this.sortie.defs.push({ ...fait(id), id }); return `url(#${id})`; }
  motif(nom, c) {
    return this.def(nom + c, id => {
      const L = d => ({ t: 'path', a: { d, stroke: c, 'stroke-width': 0.8, fill: 'none' } }), cote = /bricks/.test(nom) ? 10 : 7, e = [];
      if (/stars/.test(nom)) {
        const n = /six/.test(nom) ? 6 : 5, V = Array.from({ length: 2 * n }, (_, i) => { const r = i % 2 ? (n > 5 ? 1.27 : 0.84) : 2.2, a = (i * Math.PI) / n; return a2([3.5 + r * Math.sin(a), 3.5 - r * Math.cos(a)]); });
        e.push({ t: 'path', a: { d: `M${V.join('L')}Z`, fill: c } });
      } else if (/dots/.test(nom)) for (const p of /crosshatch/.test(nom) ? [1.75, 5.25] : [3.5]) e.push({ t: 'circle', a: { cx: p, cy: p, r: 0.9, fill: c } });
      else if (/bricks/.test(nom)) e.push(L('M0 2.5H10M0 7.5H10M2.5 2.5V7.5M7.5 7.5V10M7.5 0V2.5')); /* un rang sur deux est décalé */
      else {
        if (/north east|crosshatch/.test(nom)) e.push(L('M-1 8L8 -1M-1 1L1 -1M6 8L8 6'));
        if (/north west|crosshatch/.test(nom)) e.push(L('M-1 -1L8 8M6 -1L8 1M-1 6L1 8'));
        if (/horizontal|^grid/.test(nom)) e.push(L('M0 3.5H7'));
        if (/vertical|^grid/.test(nom)) e.push(L('M3.5 0V7'));
      }
      return { t: 'pattern', a: { id, width: cote, height: cote, patternUnits: 'userSpaceOnUse' }, e };
    });
  }
  degrade(s) {
    const blanc = this.pal.couleur('white');
    return this.def(['g', s.g1, s.gm, s.g2, s.gd, s.ga, s.gs].join('|'), id => {
      const boule = s.gd === 'b!', tons = s.gs ? s.gs : boule && s.gm
        ? BOULE.map(([o, t]) => [o, melange(s.gm, t < 0 ? s.g1 : s.g2, Math.abs(t))])
        : [[0,s.g1 || blanc], ...(s.gm ? [[0.5,s.gm]] : []), [1,s.g2 || blanc]];
      const st = tons.map(([o,c]) => ({ t: 'stop', a: { offset: o, 'stop-color': c } }));
      if (s.gd === 'i' || boule) return { t: 'radialGradient', a: { id, cx: 0.5, cy: 0.5, ...(boule ? { r: 1, fx: 0.3, fy: 0.3 } : { r: 0.5 }) }, e: st }; /* la lumière de la boule de TikZ */
      const h = s.gd === 'l';
      return { t: 'linearGradient', a: { id, x1: 0, y1: 0, x2: h ? 1 : 0, y2: h ? 0 : 1, ...(s.ga ? { gradientTransform: `rotate(${-s.ga} .5 .5)` } : {}) }, e: st };
    });
  }
  /** Une ombre portée, nette ou floue : la même forme, en noir pâle, un peu décalée. Une copie garde le fond et le trait de l'objet, `soi`. */
  ombre(brut, o, dessin, env, soi = {}) {
    const u = this.px, O = Object.fromEntries(options(brut === true ? '' : brut)), g = String(O.genre || ''), copie = g.endsWith('copy shadow'), rond = g.startsWith('circular'), flou = g === 'blur shadow' || rond;
    const d = (j, v) => (O[j] ? this.lon(O[j], env, PT) * this.k : v), loin = g === 'general shadow' || g === 'circular glow' ? 0 : copie ? 2.15 * u : flou ? 1.4 * u : 1.8 * u;
    const q = O['shadow opacity'] ? this.num(O['shadow opacity'], env) / 100 : O.opacity ? this.num(O.opacity, env) : copie ? 1 : flou ? 0.3 : 0.16, x = d('shadow xshift', loin), y = -d('shadow yshift', copie ? loin : -loin), z = O['shadow scale'] ? this.num(O['shadow scale'], env) : g === 'circular glow' ? 1.25 : rond ? 1.1 : 1;
    const teinte = (c, v) => (c && c !== true && c !== 'none' ? this.couleur(c, env) || (this.ignores.add(`ombre ${c}`), v) : c === 'none' ? 'none' : v), fond = teinte(O.fill, copie ? soi.fill ?? 'none' : '#000'), trait = teinte(O.draw, copie ? soi.stroke : null);
    const r = this.isole(() => dessin({ fill: fond, 'fill-opacity': f2(q * o), stroke: trait, ...(trait ? { 'stroke-width': soi['stroke-width'] ?? f2(0.9) } : {}) })), m = r.b ? [(r.b[0] + r.b[2]) / 2, (r.b[1] + r.b[3]) / 2] : [0, 0];
    for (const fois of g.startsWith('double') ? [2, 1] : [1]) {
      const a = { transform: `translate(${f2(x * fois)} ${f2(y * fois)})${z === 1 ? '' : ` translate(${a2(m)}) scale(${f2(z)}) translate(${a2([-m[0], -m[1]])})`}` };
      if (flou) { const s = f2(Math.max(0.6, (O['shadow blur radius'] ? this.lon(O['shadow blur radius'], env, PT) * this.k : 2.2 * u) * 0.6)); a.filter = this.def('flou' + s, id => ({ t: 'filter', a: { id, x: '-30%', y: '-30%', width: '160%', height: '160%' }, e: [{ t: 'feGaussianBlur', a: { stdDeviation: s } }] })); }
      this.ajoute('g', a, r.g); if (r.b) { const e = [(r.b[2] - r.b[0]) * z / 2, (r.b[3] - r.b[1]) * z / 2]; this.etend(m[0] - e[0] + x * fois, m[1] - e[1] + y * fois, m[0] + e[0] + x * fois, m[1] + e[1] + y * fois); }
    }
  }
  remplissage(s) { return s.g2 ? this.degrade(s) : s.motif ? this.motif(s.motif, s.mcol || (s.trait && s.trait !== 'none' ? s.trait : s.col)) : s.fond; }
  /** Motif des tirets. Pour un tracé immobile, `S` : un tiret plein à chaque bout et à chaque coin, un tour fermé sans reprise. */
  tirets(s, S = null) {
    if (!s.tir) return null;
    if (S && s.rc) S = this.coinsRonds(S, s.rc); /* mesurer le trait tel qu'il est dessiné */
    if (pointilles.has(s.tir) || mixte(s.tir)) {
      // Les deux demi-disques d'un trait rond consomment une épaisseur
      // dans chaque blanc. Préserver le blanc même pour « densely dotted ».
      const simple = pointilles.has(s.tir), diametre = this.epais(s) * (simple ? 1.5 : 1);
      const espace = s.tir[1] * this.px, min = diametre + 0.75;
      let blanc = Math.max(espace, min, diametre + espace * 0.48);
      const point = 0.04, tiret = simple ? 0 : s.tir[0] * this.px, intervalles = s.tir.length / 2, points = simple ? 1 : intervalles - 1; // « dash dot dot » : deux points après le tiret
      if (S?.length === 1) {
        const L = this.aplatit(S)[0];
        let l = 0;
        for (let i = 1; i < L.length; i++) l += dist(L[i - 1], L[i]) * this.k;
        const ferme = S[0].ferme || dist(L[0], L.at(-1)) * this.k < 0.5;
        const reste = ferme ? l : l - (simple ? point : tiret);
        const nb = gap => reste / (points * point + tiret + intervalles * gap);
        const n = Math.min(Math.round(nb(blanc)), Math.floor(nb(min)));
        if (n > 0) blanc = (reste / n - points * point - tiret) / intervalles;
      }
      const g = +blanc.toFixed(5);
      return simple ? `${point} ${g}` : `${+tiret.toFixed(5)} ${g}${` ${point} ${g}`.repeat(points)}`;
    }
    const T = s.tir.map(v => Math.max(v, 0.05) * this.px), ecris = V => V.map(v => (v < 0.12 ? f2(v) : +v.toFixed(3))).join(' ');
    if (!S || S.length !== 1 || T.length !== 2) return ecris(T);
    const [d, g] = T, P = d + g, q = S[0], L = this.aplatit(S)[0], long = (a, b) => dist(a, b) * this.k;
    if (q.g.length > 6 || q.g.some(z => z.c1)) { /* une courbe : un nombre entier de motifs */
      let l = 0; for (let i = 1; i < L.length; i++) l += long(L[i - 1], L[i]);
      const f = q.ferme || long(L[0], L.at(-1)) < 0.5 ? 0 : g, n = Math.round((l + f) / P); if (n < 2) return ecris(T);
      const z = l / (n * P - f); return ecris([d * z, g * z]);
    }
    const C = []; for (let i = 1; i < L.length; i++) { const l = long(L[i - 1], L[i]); if (l > 0.01) C.push(l); }
    const nb = l => Math.max(1, Math.round((l + g) / P));
    if (C.length === 1) { const z = C[0] / (nb(C[0]) * P - g); return ecris(C[0] > P && z > 0.7 && z < 1.4 ? [d * z, g * z] : T); }
    if (C.reduce((a, l) => a + l, 0) > 300 * P) return ecris(T);
    const R = []; let plein = 0; /* un tiret tourne avec le coin : il finit un côté et commence le suivant */
    for (const l of C) { const n = nb(l), z = n > 1 ? l / (n * P - g) : l / d; plein += d * z; for (let i = 1; i < n; i++) { R.push(plein, g * z); plein = d * z; } }
    return ecris([...R, plein, P]);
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
    let s = e.s; const n = e.n || {}, plein = /^(?:fill|filldraw|shade|shadedraw)$/.test(cmd) || (s.fond && s.fond !== 'none') || s.motif || s.g2, trait = /^(?:draw|filldraw|shadedraw)$/.test(cmd) || (s.trait && s.trait !== 'none');
    if (plein) { const m = trait ? borne01((b - 0.4) / 0.6) : borne01(b); if (m > 0) this.traceNet(S, { ...e, n: {}, s: { ...s, trait: 'none', fl: null, op: s.op * m, of: s.of != null ? s.of * m : s.of } }, /^shade/.test(cmd) ? 'shade' : cmd === 'filldraw' ? 'fill' : cmd); }
    if (!trait) return;
    let m = n, T = null; const fixe = n.deco && n.decorer ? 0 : this.immobile(S);
    if (s.rc) { S = this.coinsRonds(S, s.rc); s = { ...s, rc: 0 }; } /* la plume suit le coin rond, elle ne va pas au sommet pour en revenir */
    // Les tirets sont déjà ceux du trait achevé : sinon ils se resserreraient tous à l'arrivée.
    if (s.tir && !plein && fixe === 2) T = (S.at(-1).ferme ? S : this.fut(S, s, this.epais(s), s.col, 1).C).map(q => this.tirets(s, [q]));
    if (n.deco && n.decorer && n.deco.type) { S = this.decore(S, n.deco, e, s.trait); m = { ...n, deco: { ...n.deco, type: null } }; if (S[0]?.plume && !s.tir && !s.dbl) { const w = this.epais(s); this.etendChemin(S, w); this.plume(S, w, s.trait && s.trait !== 'none' ? s.trait : s.col, s.od ?? s.op, a, b); return; } }
    const r = portion(S, a, b); if (!r.S.length) return; if (a > 0 && S.length > 1) T = null;
    const g = { ...s, trait: s.trait && s.trait !== 'none' ? s.trait : s.col, fond: null, motif: null, g2: null, enRoute: true, fixe, motifs: T, passe: s.tir && a > 0 && S.length === 1 ? f2((a * r.L * this.k) / (borne01(b) - a)) : 0 };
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
    if (s.fad?.nom) { this.avecFondu(s.fad, this.envC, () => this.traceNet(S, { ...e, s: { ...s, fad: null } }, cmd), () => this.etendChemin(S, 0)); return; }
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
    const rond = s.tir?.[0] === 0, epaisseur = rond ? w * 1.5 : w;
    const large = s.dbl ? 2 * w + s.dbl.d * this.px : epaisseur, courbe = S.some(q => q.g.length > 6 || q.g.some(z => z.c1)), debut = this.sortie.g.length;
    this.etendChemin(S, trait ? large : 0);
    if (trait && !courbe && !s.rc && (s.join || 'miter') === 'miter') this.etendAngles(S, large, s.ml ?? 10);
    let surface;
    if (n.ombre) this.ombre(n.ombre, s.of ?? s.op, a => this.ajoute('path', { ...a, d: this.d(S, s), 'fill-rule': s.er ? 'evenodd' : null }), this.envC, { fill: plein || 'none', stroke: trait, 'stroke-width': f2(large) });
    if (plein && plein !== 'none') {
      if (s.motif && s.fond) this.ajoute('path', { d: this.d(S, s), fill: s.fond, 'fill-opacity': s.of ?? s.op });
      surface = this.ajoute('path', { d: this.d(S, s), fill: plein, 'fill-opacity': s.of ?? s.op, 'fill-rule': s.er ? 'evenodd' : null, 'shape-rendering': !s.rc && !s.enRoute && S.length < 40 && carre(S, true) && this.immobile(S) ? 'crispEdges' : null }); /* une barre, une bande : des bords nets */
      if (!trait && !s.motif && !s.g2 && S.every(q => q.pastille) && plein !== this.pal.couleur('white')) {
        surface.a.class = 'mt-pastille';
        surface.a['stroke-opacity'] = s.of ?? s.op;
      }
    }
    if (trait) {
      const op = s.od ?? s.op, der = S[S.length - 1];
      // Les côtés droits déjà tracés : la marque d'un angle s'arrête à leur bord.
      if (!s.tir && op === 1) for (const q of S) if (q.g.length < 13) { let a = q.p0; const L = this.sortie.cotes = this.sortie.cotes || []; for (const z of q.g) { if (!z.c1) L.push([a, z.p, w]); a = z.p; } if (L.length > 400) L.splice(0, L.length - 400); }
      if (der.plume && !s.tir && !s.dbl) { this.plume(S, w, trait, op); return; }
      let C = S;
      const fixe = s.enRoute ? s.fixe : this.immobile(S), ajuste = fixe === 2 && !s.enRoute, tetes = [];
      // Sous 1,1 px, seul un trait simple s'arrondit : ailleurs, cela ne se verrait pas.
      let arrondi = !s.cap && !s.tir && !s.dbl && !der.ferme && s.ep <= BOUT_ROND && (w > 1.1 || !s.fl && (courbe || S.length === 1 && der.g.length === 1));
      if (!der.ferme && (s.fl || s.sg || s.sd)) ({ C, arrondi } = this.fut(S, s, w, trait, op, arrondi, tetes));
      // Seuls les traits fins et orthogonaux gagnent à être calés au pixel : l'affichage s'en charge (voir rendu.js).
      const seul = S.length === 1 && der.g.length === 1, net = !courbe && !s.rc && !s.dbl && w < 1.5 && carre(S), droit = net && fixe && !s.enRoute && !s.tir && !s.cap && w >= 0.9 && w <= 1.1;
      // Un fond et un contour de même géométrie utilisent un seul chemin SVG.
      // Deux opacités indépendantes conservent la composition au bord de la forme.
      const d = surface && C === S ? surface.a.d : this.d(C, s);
      const cap = s.cap || (rond || mixte(s.tir) || arrondi ? 'round' : null);
      const a = { d, fill: 'none', stroke: trait, 'stroke-width': f2(epaisseur), 'stroke-dasharray': s.motifs?.[0] ?? this.tirets(s, ajuste ? C : null), 'stroke-linecap': cap, 'stroke-linejoin': s.join || (s.rc || courbe ? 'round' : 'miter'), 'shape-rendering': droit ? 'crispEdges' : null, opacity: op < 1 ? op : null };
      if (s.passe) a['stroke-dashoffset'] = s.passe; /* un éclair parcourt les tirets, il ne les emporte pas */
      if (s.ml != null) a['stroke-miterlimit'] = s.ml;
      if (s.dbl) {
        const marge = s.dbl.d * this.px;
        this.ajoute('path', { ...a, 'stroke-width': f2(large) });
        this.ajoute('path', { ...a, stroke: s.dbl.c, 'stroke-width': f2(marge) });
      } else if (surface && C === S && surface.a['shape-rendering'] === a['shape-rendering']) {
        a.fill = surface.a.fill;
        a['fill-opacity'] = surface.a['fill-opacity'];
        a['fill-rule'] = surface.a['fill-rule'];
        a['stroke-opacity'] = a.opacity;
        a.opacity = null;
        surface.a = a; if (net) NET.set(surface, { fixe });
      } else if (s.tir && C.length > 1 && (s.motifs || ajuste && C.length <= 12)) { /* le motif de chaque morceau est ajusté à sa longueur */
        const M = new Map(); for (const [i, q] of C.entries()) { const t = s.motifs?.[i] ?? this.tirets(s, [q]); M.set(t, [...(M.get(t) || []), q]); }
        for (const [t, L] of M) { const r = this.ajoute('path', { ...a, d: this.d(L, s), 'stroke-dasharray': t }); if (net) NET.set(r, { fixe }); }
      } else { const r = this.ajoute('path', a); if (net) NET.set(r, { fixe }); }
      /* un petit rond au fond de papier : une valeur exclue (voir ordre.js) */
      if (surface && S.length === 1 && der.rond * this.k < 9 && plein === this.pal.couleur('white')) this.sortie.g.at(-1).vide = 1;
      if (net && seul) for (const t of tetes) NET.set(t, { fixe, fut: a }); /* la pointe suit son fût */
      this.sortie.g.push(...tetes);
    }
    this.voile(debut, trait ? s.od ?? s.op : s.of ?? s.op);
    if (n.post) for (const p of n.post) {
      const e1 = { ...e, n: {}, s: { ...s, trait: null, fond: null, motif: null, g2: null, fl: null } }; let f = this.applique(p, e1, this.envC);
      if (f.n.decorer && n.deco && !f.n.deco.type && !f.n.deco.marques) f = this.applique(p, { ...e1, n: { deco: n.deco } }, this.envC); /* « decoration=…, postaction=decorate » */
      if (f.n.deco && (f.n.deco.type === 'markings' || f.n.deco.marques)) this.marques(S, f.n.deco, { ...e, n: {} }); else this.trace(S, f, 'path');
    }
    if (n.deco && n.decorer && n.deco.marques) this.marques(S, n.deco, { ...e, n: {} });
  }
  /** Le trait sans la place de ses pointes ; celles-ci sont ajoutées à `tetes`. */
  fut(S, s, w, trait, op, arrondi = false, tetes = []) {
    // Appliquer shorten sur le chemin avant de déterminer la tangente
    // de la pointe : le retrait peut franchir un coude.
    let C = this.coupeBouts(S, Math.max(0, s.sg), Math.max(0, s.sd));
    if (!s.fl) return { C, arrondi };
    let g = Math.min(0, s.sg), d = Math.min(0, s.sd), lb = 0, la = 0;
    const [fa, fb] = this.ajustePointes(C, s.fl, w, g, d), p = this.sortie.g; this.sortie.g = tetes;
    try {
      if (fb) d += lb = this.pointeAuBout(C.at(-1), true, fb, d, w, trait, op);
      if (fa) g += la = this.pointeAuBout(C[0], false, fa, g, w, trait, op);
    } finally { this.sortie.g = p; }
    // Un fût garde son bout libre rond ; sous la pointe, ce rond s'arrête où finirait un bout droit. Trop court, il ferait une pastille.
    if (fa && fb || this.longueur(C.at(fb ? -1 : 0)) - g - d < 2 * w) arrondi = false; else if (arrondi) { if (lb) d += w / 2; if (la) g += w / 2; }
    C = this.coupeBouts(C, g, d);
    return { C, arrondi };
  }
  /** Un trait et sa pointe, un fond et son contour : un objet translucide pâlit d'un bloc, sans se voir au travers de lui-même. */
  voile(debut, op) {
    const L = this.sortie.g.slice(debut), pareil = ({ t, a }) => t !== 'g' && (a.stroke ? (a.opacity ?? a['stroke-opacity']) === op : a.opacity === op || a['fill-opacity'] === op) && (!a.fill || a.fill === 'none' || a.opacity === op || a['fill-opacity'] === op);
    if (!(op > 0 && op < 1) || !L.every(pareil) || L.length === 1 && !(L[0].a.stroke && L[0].a['fill-opacity'])) return;
    for (const { a } of L) { delete a.opacity; delete a['fill-opacity']; delete a['stroke-opacity']; }
    if (L.length === 1) L[0].a.opacity = op; else { this.sortie.g.length = debut; this.ajoute('g', { opacity: op }, L); }
  }
  /** Données SVG d'un ensemble de sous-chemins. */
  d(S, s) {
    let d = '';
    for (const q of S) {
      if (s.rc && q.g.length > 1 && q.g.every(z => !z.c1)) { d += this.arrondi(q, s.rc); continue; }
      d += 'M' + a2(this.P(q.p0));
      for (const z of q.g) d += z.c1 ? `C${a2(this.P(z.c1))} ${a2(this.P(z.c2))} ${a2(this.P(z.p))}` : 'L' + a2(this.P(z.p));
      if (q.ferme) d += 'Z';
    }
    return d;
  }
  /** Une ligne brisée aux coins arrondis, en pixels : tronçons { p }, ou { b, p } quand le coin b est contourné. */
  coins(q, rc) {
    const V = [q.p0, ...q.g.map(z => z.p)].map(p => this.P(p)), g = [];
    if (q.ferme && Math.hypot(V[0][0] - V[V.length - 1][0], V[0][1] - V[V.length - 1][1]) < 0.02) V.pop();
    const n = V.length;
    for (let k = 0; k < n; k++) {
      const a = V[(k - 1 + n) % n], b = V[k], c = V[(k + 1) % n];
      if (!q.ferme && (k === 0 || k === n - 1)) { g.push({ p: b }); continue; }
      const la = Math.hypot(a[0] - b[0], a[1] - b[1]) || 1, lc = Math.hypot(c[0] - b[0], c[1] - b[1]) || 1, r = Math.min(rc, la / 2, lc / 2);
      g.push({ p: [b[0] + ((a[0] - b[0]) / la) * r, b[1] + ((a[1] - b[1]) / la) * r] }, { b, p: [b[0] + ((c[0] - b[0]) / lc) * r, b[1] + ((c[1] - b[1]) / lc) * r] });
    }
    return { p0: g.shift().p, g };
  }
  arrondi(q, rc) { const { p0, g } = this.coins(q, rc); return 'M' + a2(p0) + g.map(z => (z.b ? `Q${a2(z.b)} ${a2(z.p)}` : 'L' + a2(z.p))).join('') + (q.ferme ? 'Z' : ''); }
  /** Les mêmes coins en courbes de Bézier, en cm : pour suivre le trait ou le mesurer. */
  coinsRonds(S, rc) {
    const cm = p => [p[0] / this.k, -p[1] / this.k];
    return S.map(q => {
      if (!(q.g.length > 1 && q.g.every(z => !z.c1))) return q;
      const { p0, g } = this.coins(q, rc); let a = p0;
      return { ...q, p0: cm(p0), g: g.map(({ b, p }) => { const z = b ? { c1: cm(mel(a, b, 2 / 3)), c2: cm(mel(p, b, 2 / 3)), p: cm(p) } : { p: cm(p) }; a = p; return z; }) };
    });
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
    if (o.type === 'show path construction') { /* chaque morceau du chemin est confié au code de l'auteur */
      const pose = (n, p) => { this.ecrisPoint('mt' + n, { p, b: null }); return 'mt' + n; }, w = env.enfant(), e1 = { ...e, m: [1, 0, 0, 1, 0, 0], x: [1, 0], y: [0, 1], n: {}, s: { ...e.s, fond: null, trait: null, fl: null } };
      const fait = (cle, a, b, z) => { const c = o[cle]; if (!c || c === true) return; for (const [k, p] of [['first', a], ['last', b], ...(z?.c1 ? [['supporta', z.c1], ['supportb', z.c2]] : [])]) this.ecrisVar(w, 'tikzinputsegment' + k, pose('segment' + k, p)); this.bloc(suite(c), e1, w.enfant()); };
      for (const q of S) { fait('moveto code', q.p0, q.p0); let a = q.p0; for (const z of q.g) { fait(z.c1 ? 'curveto code' : 'lineto code', a, z.p, z); a = z.p; } if (q.ferme) fait('closepath code', a, q.p0); }
      return [];
    }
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
    const J = (T.match(/\$[^$]*\$|\\[A-Za-z]+|\{[^{}]*\}|[^{}]/g) || []).flatMap(c => (c[0] === '{' ? [...c.slice(1, -1)] : [c])), W = J.map(c => (c === ' ' ? this.police * 0.28 : this.mesure(c, fmt).w) / this.k), tot = W.reduce((a, b) => a + b, 0); let t = !al ? 0 : al[0] === 'center' ? (M.total - tot) / 2 : M.total - tot;
    J.forEach((c, i) => { const m = t + W[i] / 2; t += W[i]; if (c === ' ' || m < 0 || m > M.total) return; const { p, u } = M.en(m), h = lev + (this.police * 0.42) / this.k; this.noeud({ tx: c, p: [p[0] - u[1] * h, p[1] + u[0] * h], f: this.etatNoeud({ ...e, n: {} }, `inner sep=0pt,rotate=${f2(Math.atan2(u[1], u[0]) / DEG)}`, env) }, env); });
  }
  marques(S, o, e) {
    const env = this.envC;
    for (const L of this.aplatit(S)) {
      const M = metre(L); let rang = 0; /* le numéro d'une marque compte toutes celles du chemin */
      for (const brut of o.marques || []) {
        const m = /^(?:at position\s+([\s\S]+?)|between positions\s+([\s\S]+?)\s+and\s+([\s\S]+?)\s+step\s+([\s\S]+?))\s+with\s*\{([\s\S]*)\}$/.exec(brut.trim());
        if (!m) { this.ignores.add('mark'); continue; }
        const v = x => { const y = compile(nu(x))(env); return porteUnite(x, env) ? (y < 0 ? M.total + y : y) : y * M.total; }, T = [];
        if (m[1]) T.push(v(m[1])); else { const a = v(m[2]), b = v(m[3]), p = v(m[4]); for (let t = a; p > 0 && t <= b + 1e-9 && T.length < 2000; t += p) T.push(t); }
        for (const t of T) {
          this.compte(); rang++;
          const { p, u } = M.en(t), an = Math.atan2(u[1], u[0]) / DEG, code = m[5].trim(), fl = /^\\arrow(?:reversed)?\s*(?:\[([^\]]*)\])?\s*\{([\s\S]*)\}\s*;?$/.exec(code), inverse = /^\\arrowreversed/.test(code);
          if (fl) {
            const f = this.applique(fl[1] || '', e, env), q = this.fleches('-' + (fl[2].includes('[') ? `{${fl[2]}}` : fl[2]), f.s), w = f.s.ep * this.px, d = inverse ? [-u[0], u[1]] : [u[0], -u[1]], z = this.P(p), a = 5 * tailleTete(w);
            const c = f.s.trait && f.s.trait !== 'none' ? f.s.trait : f.s.col;
            if (q && q[1]) {
              const s = inverse ? -1 : 1, A = t + (s * a) / this.k, B = t - (1.4 * s * a) / this.k, ok = Math.min(A, B) > 0 && Math.max(A, B) < M.total, ua = ok && M.en(A).u, ub = ok && M.en(B).u, v = ok ? Math.abs(Math.atan2(ua[0] * ub[1] - ua[1] * ub[0], ua[0] * ub[0] + ua[1] * ub[1])) : 0;
              const rail = v > 0.02 && v < 0.9 ? { en: (l, h) => { const { p, u } = M.en(A - (s * l) / this.k), z = this.P(p); return [z[0] + s * u[1] * h, z[1] + s * u[0] * h]; } } : null; /* sur un cercle, la pointe épouse l'arc */
              this.tete([z[0] + d[0] * a, z[1] + d[1] * a], d, q[1], w, c, f.s.op, rail);
            }
          } else this.bloc(suite(code.replace(/\\cle(?:Q[a-z])?pgfQ[a-z]decorationQ[a-z]markQ[a-z]infoQ[a-z]sequenceQ[a-z]number\b ?/g, rang)), { ...e, n: {}, m: comp(tr(p[0], p[1]), rot(an)), x: [1, 0], y: [0, 1], s: { ...e.s, fl: null } }, env.enfant());
        }
      }
    }
  }
}
