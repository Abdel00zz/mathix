/* Une nappe partage ses sommets et son ordre de profondeur entre WebGL, le
   SVG et l'export LaTeX. Chaque consommateur ne paie que ce qu'il lit. */
import { a2, f2 } from './geometrie.js';
import { noteNappe } from './gpu.js';

function ordonne({ V, F }, vue) {
  const faces = F.map(f => {
    const [i, j, k, l] = f.i, a = V[i], b = V[j], c = V[k], d = V[l];
    const x = a[0] + b[0] + c[0] + d[0], y = a[1] + b[1] + c[1] + d[1], z = a[2] + b[2] + c[2] + d[2];
    return { f, z: (x * vue[0] + y * vue[1] + z * vue[2]) / 4 };
  });
  return faces.sort((a,b) => a.z - b.z);
}

// Produit vectoriel des diagonales, équivalent à la somme des normales
// des deux triangles. Le shader emploie la même convention d'éclairage.
function eclaire(V, ordre, vue, soleil, fond, ombrage) {
  const rvb = fond?.match(/[\d.]+/g)?.map(Number);
  if (!ombrage || rvb?.length !== 3) {
    for (const face of ordre) face.couleur = fond;
    return ordre;
  }
  for (const face of ordre) {
    const [i, j, k, l] = face.f.i, a = V[i], b = V[j], c = V[k], d = V[l];
    const u = c[0]-a[0], v = c[1]-a[1], w = c[2]-a[2];
    const p = d[0]-b[0], q = d[1]-b[1], r = d[2]-b[2];
    const x = v*r-w*q, y = w*p-u*r, z = u*q-v*p;
    const signe = x*vue[0] + y*vue[1] + z*vue[2] < 0 ? -1 : 1;
    const lumiere = signe * (x*soleil[0] + y*soleil[1] + z*soleil[2]) / (Math.hypot(x,y,z) || 1);
    const blanc = lumiere > .55, cible = blanc ? 255 : 0, t = blanc ? (lumiere-.55)*.75 : (.55-lumiere)*.16;
    face.couleur = 'rgb(' + rvb.map(x => Math.round(x + (cible-x)*t)).join() + ')';
  }
  return ordre;
}

function chemins(q) {
  const D = q.sommets.map(a2), s = q.style;
  return q.faces.map(({ f, couleur }) => {
    const [a,b,c,d] = f.i;
    return { t: 'path', a: {
      d: 'M' + D[a] + 'L' + D[b] + 'L' + D[c] + 'L' + D[d] + 'Z',
      fill: couleur || 'none', 'fill-opacity': s.of ?? s.op, 'fill-rule': s.er ? 'evenodd' : null,
      stroke: (q.traits ? q.trait : couleur) || 'none', 'stroke-opacity': s.od ?? s.op,
      'stroke-width': f2(q.largeur), 'stroke-linejoin': 'round',
    } };
  });
}

function exporte(q, P) {
  return q.faces.map(({ f, couleur }) => {
    const [a,b,c,d] = f.i;
    const S = [{ p0: P[a], g: [{ p: P[b] }, { p: P[c] }, { p: P[d] }, { p: P[a] }], ferme: 1 }];
    const s = { ...q.style, fl: null, fond: couleur, trait: q.traits ? q.trait : couleur, ep: q.ep, join: 'round' };
    return [S, { s }];
  });
}

// Ne retient ni l'interprète ni la figure dans les fermetures mémorisées.
function maillage(V, ordre, P, k, q) {
  let faces, ecran;
  return {
    ...q, n: ordre.length, V, ordre,
    get faces() { return faces ??= eclaire(V, ordre, q.vue, q.soleil, q.fond, q.ombrage); },
    get sommets() { return ecran ??= P.map(p => [p[0]*k, -p[1]*k]); },
  };
}

function groupeGPU(q) {
  let enfants;
  const groupe = { t: 'g', a: {}, get e() {
    if (!enfants) { enfants = chemins(q); noteNappe(enfants,q); }
    return enfants;
  } };
  noteNappe(groupe,q);
  return groupe;
}

export function peintNappe(solide, M, traits) {
  const { it, fond, trait, v: vue, L: soleil, O, f } = solide;
  if (!M.F.length || (!fond && !(traits && trait))) return;
  const { s, x, y, z, m } = f, k = it.k;
  const ep = traits ? s.ep : .3, largeur = it.epais({ ep });
  const P = M.V.map(p => solide.P(p)), ordre = ordonne(M, vue);
  // Le cadrage n'a besoin que des sommets utilisés, sans les milliers
  // d'objets intermédiaires de l'export et de la sérialisation SVG.
  let x0=Infinity, y0=Infinity, x1=-Infinity, y1=-Infinity;
  for (const face of M.F) for (const j of face.i) {
    const p = P[j];
    x0 = Math.min(x0,p[0]); x1 = Math.max(x1,p[0]); y0 = Math.min(y0,p[1]); y1 = Math.max(y1,p[1]);
  }
  const r = (traits ? trait : fond) ? largeur/2 : 0;
  it.etend(x0*k-r,-y1*k-r,x1*k+r,-y0*k+r);
  const ligne = (a,b,c) => [...[x,y,z].map(p => (a*p[0]+b*p[1])*k), c*k];
  const q = maillage(M.V, ordre, P, k, {
    vue, soleil, fond, trait, traits, ep, largeur, style: s,
    ombrage: O.ombrage !== 'non' && O.ombrage !== 'false',
    projX: ligne(m[0],m[2],m[4]), projY: ligne(-m[1],-m[3],-m[5]),
  });
  if (q.n >= 225 && traits && trait?.startsWith('rgb(') && fond?.startsWith('rgb(') &&
      (s.of ?? s.op) === 1 && (s.od ?? s.op) === 1) {
    it.sortie.g.push(groupeGPU(q));
  } else {
    it.sortie.g.push(...chemins(q));
  }
  return () => exporte(q,P);
}
