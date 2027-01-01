/* Une nappe partage ses sommets et son ordre de profondeur entre WebGL, le
   SVG et l'export LaTeX. Chaque consommateur ne paie que ce qu'il lit. */
import { a2, f2 } from './geometrie.js';
import { noteNappe } from './gpu.js';
import { peintureRust } from './coeur.js';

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
    let d = 'M' + D[f.i[0]];
    for (let n = 1; n < f.i.length; n++) d += 'L' + D[f.i[n]];
    return { t: 'path', a: {
      d: d + 'Z',
      fill: couleur || 'none', 'fill-opacity': s.of ?? s.op, 'fill-rule': s.er ? 'evenodd' : null,
      stroke: (q.traits ? q.trait : couleur) || 'none', 'stroke-opacity': s.od ?? s.op,
      'stroke-width': f2(q.largeur), 'stroke-linejoin': 'round',
    } };
  });
}

function exporte(q, P) {
  return q.faces.map(({ f, couleur }) => {
    const S = [{ p0: P[f.i[0]], g: [...f.i.slice(1), f.i[0]].map(j => ({ p: P[j] })), ferme: 1 }];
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

function groupeGPU(q, peint = chemins) {
  let enfants;
  const groupe = { t: 'g', a: {}, get e() {
    if (!enfants) { enfants = peint(q); noteNappe(enfants,q); }
    return enfants;
  } };
  noteNappe(groupe,q);
  return groupe;
}

// Le cadrage n'a besoin que des sommets utilisés, sans les milliers
// d'objets intermédiaires de l'export et de la sérialisation SVG.
function cadre({ it, f: { x, y, z, m } }, P, faces, r) {
  const k = it.k;
  let x0=Infinity, y0=Infinity, x1=-Infinity, y1=-Infinity;
  for (const face of faces) for (const j of face.i) {
    const p = P[j];
    x0 = Math.min(x0,p[0]); x1 = Math.max(x1,p[0]); y0 = Math.min(y0,p[1]); y1 = Math.max(y1,p[1]);
  }
  it.etend(x0*k-r,-y1*k-r,x1*k+r,-y0*k+r);
  const ligne = (a,b,c) => [...[x,y,z].map(p => (a*p[0]+b*p[1])*k), c*k];
  return { projX: ligne(m[0],m[2],m[4]), projY: ligne(-m[1],-m[3],-m[5]) };
}

/** Les taches de couleur, fondues par le cœur : { couleur, boucles } en pixels. */
function taches(q) {
  if (q.taches) return q.taches;
  const [nt, nl] = q.nuances, D = [nt, nl, q.V.length, q.n];
  q.sommets.forEach((p, i) => D.push(p[0], p[1], q.tons[i], q.jour[i], q.cote[i]));
  for (const { f, reste } of q.ordre) {
    D.push(...f.i, reste.length);
    for (const p of reste) D.push(p[0] * q.k, -p[1] * q.k);
  }
  const r = peintureRust(D) || [0], T = [];
  for (let n = 0, i = 1; n < r[0]; n++) {
    const c = q.couleur((r[i] + .5) / nt, 2 * (r[i + 1] + .5) / nl - 1), boucles = [];
    let m = r[i + 2]; i += 3;
    for (; m--;) { const l = []; for (let j = r[i++]; j--; i += 2) l.push([r[i], r[i + 1]]); boucles.push(l); }
    T.push({ couleur: `rgb(${c.map(Math.round).join()})`, boucles });
  }
  return q.taches = T;
}
const cheminsLisses = q => taches(q).map(({ couleur, boucles }) => ({ t: 'path', a: {
  d: boucles.map(l => 'M' + l.map(a2).join('L') + 'Z').join(''), fill: couleur, 'fill-opacity': 1, stroke: couleur, 'stroke-opacity': 1, 'stroke-width': f2(q.largeur), 'stroke-linejoin': 'round',
} }));

/** Facettes déjà rangées par le cœur. `pinceau` : couleur(teinte, lumière), et ce que vaut chaque sommet. */
export function peintFacettes(solide, V, ordre, { couleur, jour, cote, teintes, nuances }) {
  const { it, v: vue, L: soleil, f: { s } } = solide, k = it.k, opacite = s.of ?? s.op;
  if (!ordre.length) return;
  const P = V.map(p => solide.P(p)), largeur = .3 * it.px; /* la couture entre deux taches, de leur couleur */
  const q = { ...cadre(solide, P, ordre.map(o => o.f), largeur/2), n: ordre.length, V, ordre, k, vue, soleil, largeur, ombrage: false,
    sommets: P.map(p => [p[0]*k, -p[1]*k]), couleur, jour, cote, tons: teintes, nuances, teintes: true };
  // Une surface translucide pâlit d'un bloc : ses facettes ne se voient pas l'une à travers l'autre.
  if (opacite < 1) it.sortie.g.push({ t: 'g', a: { opacity: opacite }, e: cheminsLisses(q) });
  else if (q.n >= 225 && !ordre.some(o => o.reste.length)) it.sortie.g.push(groupeGPU(q, cheminsLisses));
  else it.sortie.g.push(...cheminsLisses(q));
  return () => taches(q).map(({ couleur, boucles }) => [
    boucles.map(l => { const L = l.map(p => [p[0]/k, -p[1]/k]); return { p0: L[0], g: [...L.slice(1), L[0]].map(p => ({ p })), ferme: 1 }; }),
    { s: { ...s, op: 1, of: opacite < 1 ? opacite : null, od: null, fl: null, fond: couleur, trait: couleur, ep: .3, join: 'round' } },
  ]);
}

export function peintNappe(solide, M, traits) {
  const { it, fond, trait, v: vue, L: soleil, O, f } = solide;
  if (!M.F.length || (!fond && !(traits && trait))) return;
  const { s } = f, k = it.k;
  const ep = traits ? s.ep : .3, largeur = traits ? it.epais(s) : ep * it.px;
  const P = M.V.map(p => solide.P(p)), ordre = ordonne(M, vue);
  const q = maillage(M.V, ordre, P, k, {
    vue, soleil, fond, trait, traits, ep, largeur, style: s,
    ombrage: O.ombrage !== 'non' && O.ombrage !== 'false',
    ...cadre(solide, P, M.F, (traits ? trait : fond) ? largeur/2 : 0),
  });
  if (q.n >= 225 && traits && trait?.startsWith('rgb(') && fond?.startsWith('rgb(') &&
      (s.of ?? s.op) === 1 && (s.od ?? s.op) === 1) {
    it.sortie.g.push(groupeGPU(q));
  } else {
    it.sortie.g.push(...chemins(q));
  }
  return () => exporte(q,P);
}
