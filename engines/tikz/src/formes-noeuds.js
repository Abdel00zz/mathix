/* Dimensions en pixels dans le repère du contour. Le texte conserve son angle
   lors d'une rotation du bord seul. */
import { DEG, ErreurTikz } from './expression.js';
import { arcs, a2 } from './geometrie.js';

function tangente(angle) {
  if (!(angle > 0 && angle < 180)) throw new ErreurTikz('Angle de la forme hors de ]0°, 180°[.');
  return Math.tan(angle * DEG);
}

export function dimensionsForme(forme, n, w, h, minW, minH) {
  const a = (n.rotForme || 0) * DEG, cos = Math.abs(Math.cos(a)), sin = Math.abs(Math.sin(a));
  [w, h] = [w * cos + h * sin, w * sin + h * cos];
  const aspect = n.aspect ?? 1;
  if (!(aspect > 0 && Number.isFinite(aspect))) throw new ErreurTikz('Le rapport de forme doit être positif.');
  switch (forme) {
    case 'cylinder': {
      const r = h * aspect / 2, bh = Math.max(h, minW);
      n.aspect = bh ? 2 * r / bh : aspect;
      return [Math.max(minH, w + 4 * r), bh, null];
    }
    case 'cloud': {
      const bh = Math.max(Math.hypot(w / aspect, h), minH, minW / aspect);
      return [bh * aspect, bh, null];
    }
    case 'diamond': {
      const bh = Math.max(h + w / aspect, minH, minW / aspect), bw = bh * aspect;
      return [bw, bh, [[0,bh/2],[-bw/2,0],[0,-bh/2],[bw/2,0]]];
    }
    case 'isosceles triangle': {
      const angle = n.sommet ?? 45;
      if (!(angle < 180)) throw new ErreurTikz('L’angle au sommet doit être inférieur à 180°.');
      const pente = tangente(angle / 2);
      const bw = Math.max(w + h / pente, minW, minH / (2 * pente)), demi = bw * pente;
      return [bw, 2 * demi, [[bw/2,0],[-bw/2,demi],[-bw/2,-demi]]];
    }
    case 'signal': { /* un panneau : pointu vers « signal to », creusé du côté de « signal from » ; le texte reste au milieu du rectangle */
      const a = (n.signalAngle ?? 90) / 2, bw = Math.max(w, minW), bh = Math.max(h, minH), lx = bh / 2 / tangente(a), ly = bw / 2 / tangente(a), x = bw / 2, y = bh / 2;
      if (!(a > 0 && a < 90)) throw new ErreurTikz('signal pointer angle attend un angle entre 0° et 180°.');
      const cotes = (s, d) => new Set(String(s ?? d).replace(/above/g, 'north').replace(/below/g, 'south').replace(/right/g, 'east').replace(/left/g, 'west').match(/north|south|east|west/g) || []), V = cotes(n.signalVers, 'east'), D = cotes(n.signalDe, 'nowhere');
      const de = (c, l) => (D.has(c) && !V.has(c) ? l : 0), e = de('east', lx), o = de('west', lx), N = de('north', ly), S = de('south', ly), P = [];
      P.push([x + e, y + N]); if (V.has('north')) P.push([0, y + ly]); else if (N) P.push([0, y]);
      P.push([-x - o, y + N]); if (V.has('west')) P.push([-x - lx, 0]); else if (o) P.push([-x, 0]);
      P.push([-x - o, -y - S]); if (V.has('south')) P.push([0, -y - ly]); else if (S) P.push([0, -y]);
      P.push([x + e, -y - S]); if (V.has('east')) P.push([x + lx, 0]); else if (e) P.push([x, 0]);
      return [2 * Math.max(...P.map(p => Math.abs(p[0]))), 2 * Math.max(...P.map(p => Math.abs(p[1]))), P];
    }
    case 'trapezium': {
      let bh = Math.max(h, minH);
      const g = 1 / tangente(n.gauche ?? 60), d = 1 / tangente(n.droite ?? 60);
      let l = bh * g, r = bh * d, bw = w + Math.abs(l) + Math.abs(r);
      if (!n.etire && bw && minW > bw) {
        const k = minW / bw;
        l *= k; r *= k; bh *= k;
      }
      bw = Math.max(bw, minW);
      return [bw, bh, [[bw/2-Math.max(0,r),bh/2],[-bw/2+Math.max(0,l),bh/2],
        [-bw/2-Math.min(0,l),-bh/2],[bw/2+Math.min(0,r),-bh/2]]];
    }
  }
}

// Chaque renflement est un arc de cercle passant par deux points de l'ellipse.
export function contourNuage(c, w, h, n) {
  const nombre = Math.min(120, Math.max(3, Math.round(n.ondes ?? 10)));
  const arc = Math.min(270, Math.max(1, n.arcNuage ?? 135));
  const point = i => [c[0] + w / 2 * Math.cos(i * Math.PI * 2 / nombre), c[1] + h / 2 * Math.sin(i * Math.PI * 2 / nombre)];
  let p = point(0), d = 'M' + a2(p);
  for (let i = 1; i <= nombre; i++) {
    const q = point(i), k = .5 / Math.tan(arc * DEG / 2);
    const x = (p[0]+q[0])/2 - (q[1]-p[1])*k, y = (p[1]+q[1])/2 + (q[0]-p[0])*k;
    const u = p[0]-x, v = p[1]-y, proj = b => a2([x+b[0], y+b[1]]);
    for (const b of arcs([u,v], [-v,u], 0, arc)) d += 'C' + proj(b.c1) + ' ' + proj(b.c2) + ' ' + proj(b.p);
    p = q;
  }
  return d + 'Z';
}
