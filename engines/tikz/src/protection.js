/* Dernière passe en pixels après projection de la caméra. Le dessin, ses
   points, ses groupes et ses définitions restent strictement inchangés. */
import { cles, lettres, nomPoint, traits } from './coeur.js';
import { nappeFond } from './gpu.js';

function boite(e, i) {
  const a = (e.rot || 0) * Math.PI / 180, c = Math.cos(a), s = Math.sin(a), z = Math.abs(e.z ?? 1);
  const w = e.w * z / 2, h = e.h * z / 2, [haut, bas] = lettres(e); /* l'encre : son milieu et sa demi-hauteur */
  return { i, x: e.x, y: e.y, c, s, w, h, mi: (haut + bas) / 2, encre: (bas - haut) / 2, rx: Math.abs(c) * w + Math.abs(s) * h, ry: Math.abs(s) * w + Math.abs(c) * h };
}

const penche = b => Math.abs(b.s) > 0.02 && Math.abs(b.c) > 0.02;
/* Les boîtes droites d'abord ; deux mots penchés voisins peuvent encore passer l'un à côté de l'autre (axes séparateurs). */
function touche(b, q, x, y) {
  const u = x - q.x, v = y - q.y; if (Math.abs(u) >= b.rx + q.rx + 1 || Math.abs(v) >= b.ry + q.ry + 1) return false;
  if (!penche(b) && !penche(q)) return true;
  const ombre = (e, i, j) => e.w * Math.abs(e.c*i + e.s*j) + e.h * Math.abs(e.c*j - e.s*i);
  return [b, q].every(({ c, s }) => Math.abs(u*c + v*s) < ombre(b,c,s) + ombre(q,c,s) + 1 && Math.abs(v*c - u*s) < ombre(b,-s,c) + ombre(q,-s,c) + 1);
}
const dedans = (b, x, y, [g, h, d, bas]) => x - b.rx >= g && y - b.ry >= h && x + b.rx <= d && y + b.ry <= bas;

const surFond = (b, x, y, [, g, h, d, bas]) => x - b.rx > g - 2 && x + b.rx < d + 2 && y - b.encre > h - 2 && y + b.encre < bas + 2;

/* Axes séparateurs du rectangle de texte et du segment : les deux axes
   du mot et la normale au segment. Inclure le demi-trait et l'arrondi écran. */
function croise(b, x, y, t, air) {
  if (t.rang < b.fond?.[0] && surFond(b, x, y, b.fond)) return false; // sous le fond opaque qui porte le texte, un trait ne se voit pas
  const marge = t.r + air, w = b.w + marge, h = b.encre + marge;
  const u = x - t.x, v = y - t.y;
  if (Math.abs(u) > b.rx + t.ax + marge || Math.abs(v) > b.ry + t.ay + marge) return false;
  const dx = b.c*t.dx + b.s*t.dy, dy = b.c*t.dy - b.s*t.dx;
  const px = b.c*u + b.s*v, py = b.c*v - b.s*u + b.mi;
  return Math.abs(px) <= w + Math.abs(dx) && Math.abs(py) <= h + Math.abs(dy) &&
    Math.abs(px*dy - py*dx) <= w*Math.abs(dy) + h*Math.abs(dx);
}

function obstacles(svg, papier, recueil) {
  const R = [];
  for (const { L, plein, rayon, poids, rang } of traits(svg, papier, true, recueil)) {
    if (plein) continue;
    for (let i = 1; i < L.length; i++) {
      const p = L[i-1], q = L[i], dx = (q[0]-p[0])/2, dy = (q[1]-p[1])/2;
      R.push({ x: p[0]+dx, y: p[1]+dy, dx, dy, ax: Math.abs(dx), ay: Math.abs(dy), r: rayon, poids, rang, seul: L.length === 2 });
    }
  }
  return R;
}

// Une rature volontaire sur un nombre (crible, élimination de candidats).
const nombre = /^(?:\\(?:tiny|scriptsize|small|footnotesize)\s*)?\$?[-+]?\d[\d{},.]*\$?$/;
function rature(b, t, e) {
  return t.seul && Math.min(t.ax, t.ay) > 0.18*e.h && Math.max(t.ax,t.ay) < e.h &&
    Math.hypot(t.x-b.x, t.y-b.y) < 0.2*e.h && nombre.test(e.tx);
}

const directions = Array.from({ length: 16 }, (_, i) => [Math.cos(i*Math.PI/8), Math.sin(i*Math.PI/8)]);

/* Posé en (x, y), ce texte se lirait-il comme le nom du point p ? La même règle que dans le cœur (etiquettes.rs) :
   il a passé le milieu des deux points, et p en est aussi près que le sien. La marque
   la plus proche de l'ancre est la sienne, sauf si un autre nom la serre de plus près. */
function trompeuse(b, e, x, y, { marques, noms }) {
  const a = b.x - e.v[0], c = b.y - e.v[1], loin = (i, j) => Math.hypot(Math.max(0, Math.abs(x-i) - b.rx), Math.max(0, Math.abs(y + b.mi - j) - b.encre));
  let sien = null, pres = 0.48*e.h;
  for (const m of marques) { const d = Math.hypot(m[0]-a, m[1]-c); if (d < pres && !noms.some(n => Math.hypot(n[0]-m[0], n[1]-m[1]) < d-0.01)) { pres = d; sien = m; } }
  const autre = ([p, q]) => {
    const u = p - a, v = q - c, l = u*u + v*v;
    return l > 9 && (x-a)*u + (y-c)*v > 0.4*l && !(sien && Math.hypot(p-sien[0], q-sien[1]) <= 1) && loin(p, q) < loin(a, c) + 1;
  };
  return marques.some(autre) || noms.some(autre);
}

/* Les noms de points voisins sur une droite gardent l'ordre des points.
   Écarter une paire de 8 px revient à déplacer chaque nom de 4 px, quel
   que soit l'ordre d'écriture. Le même raisonnement vaut pour une rangée. */
function repartitNoms(E, B, segments, cadre, points) {
  const rangees = new Map();
  for (const b of B) {
    const e = E[b.i];
    if (e.mv !== 2 || !e.v || e.rot || e.repere || e.op < 1 || !nomPoint.test(e.tx)) continue;
    const v = e.vAuteur || e.v, [dx, dy] = v;
    if ((dx && dy) || (!dx && !dy)) continue;
    const axe = dx ? 1 : 0, ancre = [b.x - e.v[0], b.y - e.v[1]];
    // Respecter un étagement explicite tel que above=15pt puis above.
    const retrait = Math.abs(dx || dy) - (axe ? b.rx : b.ry);
    const cle = [axe, Math.sign(dx || dy), Math.round(2*ancre[1 - axe]), Math.round(2*retrait)].join(':');
    if (!rangees.has(cle)) rangees.set(cle, []);
    rangees.get(cle).push({ b, v, axe, t: ancre[axe], r: axe ? b.ry : b.rx });
  }
  for (const ligne of rangees.values()) {
    if (ligne.length < 2) continue;
    ligne.sort((a,b) => a.t - b.t);
    // En retranchant les largeurs cumulées, il ne reste qu'à rendre les
    // centres croissants. Fusionner les blocs adjacents qui se chevauchent
    // minimise la somme des carrés des écarts aux positions de l'auteur.
    const blocs = [];
    let cumul = 0;
    for (const [i, p] of ligne.entries()) {
      p.decalage = cumul + p.r;
      cumul += 2*p.r + 2;
      const bloc = { debut: i, n: 1, centre: p.t - p.decalage };
      while (blocs.length && blocs.at(-1).centre > bloc.centre) {
        const a = blocs.pop();
        bloc.centre = (a.n*a.centre + bloc.n*bloc.centre) / (a.n + bloc.n);
        bloc.debut = a.debut;
        bloc.n += a.n;
      }
      blocs.push(bloc);
    }
    for (const { debut, n, centre } of blocs) {
      if (n < 2) continue;
      const groupe = ligne.slice(debut, debut+n);
      // Un même sommet nommé plusieurs fois garde le traitement des doublons.
      if (groupe.some((p,i) => i && p.t - groupe[i-1].t < 0.5)) continue;
      const membres = new Set(groupe.map(p => p.b));
      const candidats = [];
      for (const { b, v, axe, t, decalage } of groupe) {
        const e = E[b.i], d = centre + decalage - t;
        const vecteur = v.slice();
        vecteur[axe] = d;
        const x = b.x - e.v[0] + vecteur[0], y = b.y - e.v[1] + vecteur[1];
        if (Math.abs(d) > 0.65*e.h || !dedans(b,x,y,cadre) ||
            B.some(q => !membres.has(q) && touche(b,q,x,y)) ||
            trompeuse(b, e, x, y, points) || segments.some(s => croise(b,x,y,s,1.25))) break;
        candidats.push({ b, e: { ...e, x, y, v: vecteur, vAuteur: v } });
      }
      // Accepter toute la rangée d'un bloc ou conserver le placement global.
      if (candidats.length === n) for (const { b, e } of candidats) {
        E[b.i] = e;
        b.x = e.x;
        b.y = e.y;
      }
    }
  }
}

/* Le centre proposé par le placement global peut déjà avoir traversé le
   point. Le côté demandé par le nœud est indépendant de cette correction.
   Garder l'encre à distance du point même sans pastille explicite. */
function ancrage(b, e) {
  if (e.mv !== 2) return;
  const [x,y] = e.vAuteur || e.v || [0,0], l = Math.hypot(x,y);
  if (l < 1) return;
  const [vx,vy] = e.v;
  const marge = Math.min(l, (Math.abs(x)*b.rx + Math.abs(y)*0.8*b.ry)/l + 1);
  return {
    dx: x-vx, dy: y-vy,
    rayon: Math.max(l, 0.85*e.h) + 0.8*e.h,
    cote: (u,v) => ((vx+u)*x + (vy+v)*y)/l - marge
  };
}

/* Les nombres d'un axe restent alignés, tous du même côté : une courbe qui les traverse passe derrière leur
   liseré (« .mt-gradue »). Seul un autre texte posé au même endroit en écarte un peu, toujours en face de son trait. */
function surSonTrait(b, e, poses, cadre) {
  const [vx,vy] = e.v || [0,0], l = Math.hypot(vx,vy);
  const libre = (u,v) => dedans(b,b.x+u,b.y+v,cadre) && !poses.some(q => touche(b,q,b.x+u,b.y+v));
  if (!l || !poses.some(q => touche(b,q,b.x,b.y))) return;
  for (let r = 1.5; r <= 0.8*e.h; r += 1.5) if (libre(vx/l*r, vy/l*r)) return [vx/l*r, vy/l*r];
}

/* Le côté opposé reste un dernier recours, lorsque ni le glissement
   latéral ni un léger éloignement ne laissent le texte lisible. */
function placeLibre(b, e, poses, segments, cadre, precedent, ancre, statique, points) {
  if (e.repere?.[1] === ':') return statique ? surSonTrait(b, e, poses, cadre) : undefined;
  const { x, y } = b, hauteur = Math.max(12, e.h);
  const conflit = (u, v) => poses.some(q => touche(b, q, u, v));
  const gene = conflit(x, y);
  if (e.fixe || (!e.mv && !gene)) return;
  const barre = segments.some(t => croise(b, x, y, t, 0.75) && !rature(b, t, e));
  const [vx,vy] = e.v || [0,0];
  const deborde = statique && !dedans(b,x,y,cadre) && x-vx >= cadre[0] && y-vy >= cadre[1] &&
    x-vx <= cadre[2] && y-vy <= cadre[3];
  if (!barre && !gene && !deborde && !(ancre?.cote(0,0) < 0)) return;

  const portee = 3*hauteur + b.w;
  const voisins = segments.filter(t => Math.abs(x-t.x) < portee+b.rx+t.ax+t.r && Math.abs(y-t.y) < portee+b.ry+t.ay+t.r && !rature(b, t, e));
  const graduation = e.mv === 2 && (!vx || !vy) && nombre.test(e.tx);
  const libre = (u,v,air) => dedans(b,u,v,cadre) && !conflit(u,v) && !voisins.some(t => croise(b,u,v,t,air));
  let meilleur = Infinity, choix;
  function essaie(dx,dy,air = 1.25) {
    // Au bord, rabattre une lettre sans recouvrir le sommet qu'elle désigne.
    if (statique && ancre && Math.abs(vx+dx) < b.rx+1 && Math.abs(vy+dy) < 0.8*b.ry+1) return;
    const d = Math.hypot(dx,dy), ecart = graduation ? Math.abs(vx ? dy : dx) : 0;
    const proche = Math.hypot(vx+dx,vy+dy);
    const envers = ancre && ancre.cote(dx,dy) < 0;
    let cout = d + 4*ecart + (precedent ? 0.45*Math.hypot(dx-precedent[0],dy-precedent[1]) : 0) +
      (ancre ? 5*Math.max(0, proche-ancre.rayon) + (envers ? 2*hauteur : 0) : 0);
    if (cout >= meilleur || !libre(x+dx,y+dy,air)) return;
    // En face d'un autre point, le nom serait faux : mieux vaut un pas de plus.
    if (ancre && points && trompeuse(b, e, x+dx, y+dy, points)) { cout += 3*hauteur; if (cout >= meilleur) return; }
    meilleur = cout; choix = [dx,dy];
  }
  if (ancre && (ancre.dx || ancre.dy)) {
    if (!barre && !gene) essaie(0,0,0.75);
    essaie(ancre.dx,ancre.dy);
  }
  if (deborde) {
    // Un cadre imposé peut manquer de quelques pixels, même sans aucun
    // trait sous le texte. Essayer la correction exacte avant les rayons.
    const u = Math.min(cadre[2] - b.rx - 1, Math.max(cadre[0] + b.rx + 1, x));
    const v = Math.min(cadre[3] - b.ry - 1, Math.max(cadre[1] + b.ry + 1, y));
    if (Math.hypot(u-x, v-y) <= portee) essaie(u-x, v-y);
  }
  if (graduation) {
    // Contre un filet de grille, placer le nombre juste à côté du trait,
    // avec une ligne de base commune aux graduations de chaque axe.
    const pas = (vx ? b.h*0.8 : b.w) + 2;
    const signe = precedent && (vx ? -precedent[1] : precedent[0]) < 0 ? -1 : 1;
    for (const d of [signe*pas,-signe*pas]) {
      const u = vx ? 0 : d, v = vx ? -d : 0;
      if (!(ancre?.cote(u,v) < 0) && libre(x+u,y+v,1)) return [u,v];
    }
    essaie(-2*vx,-2*vy);
  }
  for (let r = 1.5; r <= portee && r < meilleur; r += 1.5) {
    for (const [u,v] of directions) essaie(r*u,r*v);
  }
  if (choix && Math.hypot(...choix) <= hauteur) return choix;
  // Sur un petit écran, une maille peut être plus étroite que le mot.
  // Ne réduire le texte que si cela évite un déplacement d'une case entière.
  const X = new Set(), Y = new Set();
  for (const t of voisins) {
    if (t.ax < 0.01 && t.ay > hauteur && Math.abs(t.x-x) < 2*hauteur) X.add(t.x);
    if (t.ay < 0.01 && t.ax > hauteur && Math.abs(t.y-y) < 2*hauteur) Y.add(t.y);
  }
  if (X.size >= 2 && Y.size >= 2) {
    const centres = S => {
      const a = [...S].sort((u,v) => u-v);
      return a.slice(1).map((v,i) => (a[i]+v)/2);
    };
    const colonnes = centres(X), lignes = centres(Y);
    for (const z of [1,0.92,0.84,0.78,0.74]) {
      const petit = boite({ ...e, z: (e.z ?? 1)*z }, b.i);
      for (const u of colonnes) for (const v of lignes) {
        const cout = Math.hypot(u-x,v-y) + (1-z)*hauteur;
        if (cout >= meilleur || !dedans(petit,u,v,cadre) || conflit(u,v)) continue;
        if (voisins.some(t => croise(petit,u,v,t,0.45))) continue;
        meilleur = cout; choix = [u-x,v-y,z];
      }
    }
  }
  if (choix) return choix;
  // Une ligne très dense peut ne laisser de place que pour l'encre.
  for (let r = 1; r <= portee && r < meilleur; r += 2) {
    for (const [u,v] of directions) essaie(r*u,r*v,0);
  }
  return choix;
}

/* Mouvement en coordonnées locales : le point suit la projection exactement.
   On amortit seulement la correction de lisibilité. Un filtrage des coordonnées
   écran ferait traîner les lettres derrière leur point à chaque zoom. */
function suit(b, e, poses, segments, cadre, avant, cible, dt, ancre) {
  const [vx,vy] = e.v || [0,0];
  const [x,y] = avant, [a,c] = cible;
  const delta = Math.hypot(a-x,c-y);
  if (delta < 0.03 || cible[2] || avant[2]) return cible;
  // Un chemin plus court de l'autre côté du trait n'est pas une raison
  // de changer de côté. Conserver la pose actuelle tant qu'elle reste proche.
  const rayon = ancre?.rayon ?? Math.max(Math.hypot(vx,vy), 0.85*e.h) + 0.46*e.h;
  // Après un rétrécissement du passage, le texte peut se trouver un peu
  // plus loin. Autoriser son retour progressif sans le téléporter au rayon.
  const limite = Math.max(rayon, Math.hypot(vx+x,vy+y), Math.hypot(vx+a,vy+c));
  const garder = ancre && ancre.cote(x,y) >= 0 && ancre.cote(a,c) >= 0;
  const pres = segments.filter(t => Math.abs(b.x-t.x) < b.rx+t.ax+t.r+Math.max(Math.abs(x),Math.abs(a))+12 &&
    Math.abs(b.y-t.y) < b.ry+t.ay+t.r+Math.max(Math.abs(y),Math.abs(c))+12 && !rature(b,t,e));
  function libre(u,v,air) {
    const X = b.x+u, Y = b.y+v;
    return (!garder || ancre.cote(u,v) >= 0) && Math.hypot(vx+u,vy+v) <= limite + 0.01 && dedans(b,X,Y,cadre) &&
      !poses.some(q => touche(b,q,X,Y)) && !pres.some(t => croise(b,X,Y,t,air));
  }
  // Réponse d'un ressort à amortissement critique, intégrée en temps réel.
  const w = 0.026, frein = Math.exp(-w*dt);
  const avance = (p,q,v) => {
    const h = v + w*(p-q), r = q + (p-q+h*dt)*frein;
    if ((r-q)*(p-q) <= 0) return [q,0];
    return [r,(v-w*h*dt)*frein];
  };
  let [u,du] = avance(x,a,avant.vx || 0), [v,dv] = avance(y,c,avant.vy || 0);
  const k = Math.min(1, 0.095*dt/(Math.hypot(u-x,v-y) || 1));
  u = x+(u-x)*k; v = y+(v-y)*k;
  if (libre(u,v,0.85)) {
    const r = [u,v];
    r.vx = du*k; r.vy = dv*k;
    return r;
  }
  // Au contact, glisser sur le bord libre sans osciller d'un côté à l'autre.
  if (libre(x,y,0.65)) return [x,y];
  let score = Infinity, meilleur;
  for (let r = 0.25; r <= Math.max(2,0.21*dt) && r < score; r += 0.25) {
    for (const [i,j] of directions) {
      const U = x+i*r, V = y+j*r;
      if (!libre(U,V,0.8)) continue;
      const prix = r + 0.25*Math.hypot(U-u,V-v);
      if (prix < score) { meilleur = [U,V]; score = prix; }
    }
  }
  return meilleur || cible;
}

/* Quand un obstacle sépare deux places libres, un bref fondu relie les
   deux poses. La pose sortante reste attachée au point et est contrôlée
   contre le tracé actuel, jamais réutilisée comme une image figée. */
function passage(b, e, avant, d, dt, segments, poses, cadre) {
  const ancienne = avant.sortie;
  const depart = ancienne || avant, duree = 115;
  const t = ancienne ? ancienne.temps + dt : 0;
  if (t >= duree || d[2] || avant[2] || !e.mv || e.part !== undefined) return;
  const [x,y] = depart, [u,v] = d;
  if (Math.hypot(x-u,y-v) < 0.55*e.h) return;
  const [vx,vy] = e.v || [0,0], rayon = Math.max(1.85*e.h, Math.hypot(vx,vy)+14);
  const libre = (a,c) => Math.hypot(a+vx,c+vy) < rayon && dedans(b,b.x+a,b.y+c,cadre)
    && !poses.some(p => touche(b,p,b.x+a,b.y+c))
    && (Math.abs(a-u) > 2*b.rx || Math.abs(c-v) > 1.6*b.ry)
    && !segments.some(l => croise(b,b.x+a,b.y+c,l,0.5) && !rature(b,l,e));
  let p;
  if (libre(x,y)) p = [x,y];
  for (let r = 0.5; !p && r <= Math.max(3,dt*0.3); r += 0.5) {
    for (const [i,j] of directions) {
      if (libre(x+r*i,y+r*j)) { p = [x+r*i,y+r*j]; break; }
    }
  }
  // Toute place est prise : mieux vaut un mot qui s'efface un instant sur un trait qu'un saut. Jamais sur un autre mot.
  if (!p && !poses.some(q => touche(b,q,b.x+x,b.y+y)) && (Math.abs(x-u) > 2*b.rx || Math.abs(y-v) > 1.6*b.ry)) p = [x,y];
  if (!p) return;
  p.temps = t;
  d.sortie = p;
  const f = t/duree;
  return { ...e, x: b.x+p[0], y: b.y+p[1], op: (e.op ?? 1)*(1-f*f*(3-2*f)), sortie: true, sortieDe: b.i };
}

/* Ni place libre en chemin, ni fondu possible : rejoindre vite la nouvelle place, sans sauter. */
function glisse(avant, d, pas) {
  const l = Math.hypot(d[0]-avant[0], d[1]-avant[1]);
  return !(pas > 0) || l <= pas || d[2] || avant[2] ? d : [avant[0]+(d[0]-avant[0])*pas/l, avant[1]+(d[1]-avant[1])*pas/l];
}

export function protege(s, { cadre, papier, mobile, memoire, fixes, statique, dt = 1000/60, suite: continu = true }) {
  if (fixes || !s.etiquettes.length) { memoire?.clear(); return s; }
  const E = s.etiquettes.slice(), B = [];
  E.forEach((e,i) => {
    if (e.op <= 0 || e.part === 0 || e.z === 0 || e.mor || !e.w || !e.h) return;
    const b = boite(e, i);
    if (!mobile || dedans(b,b.x,b.y,cadre)) B.push(b);
  });
  B.sort((a,b) => Number(!!E[a.i].mv) - Number(!!E[b.i].mv));
  const poses = [], suite = new Map(), noms = memoire && cles(E), pas = continu ? 0.28*dt : 0;
  // Une nappe est un fond continu. Tester les traits dessinés par-dessus
  // sans décomposer les facettes ni reconstruire leurs chemins SVG.
  const fonds = [], points = statique ? { marques: [], noms: [], fonds } : null, segments = B.length ? obstacles(nappeFond(s.svg)?.dessus ?? s.svg, papier, points || { fonds }) : [];
  for (const b of B) b.fond = fonds.findLast(f => surFond(b, b.x, b.y, f));
  if (statique) for (const b of B) { const e = E[b.i]; if (e.mv === 2 && e.v && nomPoint.test(e.tx)) points.noms.push([e.x - e.v[0], e.y - e.v[1]]); }
  if (statique && B.length > 1) repartitNoms(E, B, segments, cadre, points);
  for (const b of B) {
    const e = E[b.i], { x, y } = b;
    const q = poses.find(p => !E[p.i].sortie && Math.abs(p.x-x) < 0.5 && Math.abs(p.y-y) < 0.5);
    if (q) {
      const a = E[q.i];
      if (a.tx === e.tx) {
        // Deux couches du même texte (mise en évidence d'une valeur).
        E[b.i] = { ...e, op: 0 };
        if (e.op >= a.op) { E[q.i] = e; Object.assign(q, boite(e, q.i)); }
        continue;
      }
      if (e.op < 1 && a.op < 1 && Math.abs(a.op + e.op - 1) < 0.001) {
        // Fondu au même endroit : finir l'ancien mot avant d'écrire le nouveau.
        E[b.i] = { ...e, op: Math.max(0, 2*e.op-1) };
        E[q.i] = { ...a, op: Math.max(0, 2*a.op-1) };
        if (e.op <= a.op) continue;
        poses.splice(poses.indexOf(q), 1);
      }
    }
    const cle = noms?.[b.i];
    // Une rature centrée appartient au nombre. Ne pas prolonger le glissement
    // de l'étape précédente quand les valeurs ont fini de se ranger.
    const avant = memoire?.get(cle) && !(nombre.test(e.tx) && segments.some(t => rature(b,t,e)))
      ? memoire.get(cle) : null;
    const ancre = ancrage(b,e);
    const cible = placeLibre(b, e, poses, segments, cadre, avant, ancre, statique, points);
    let d = cible;
    if (e.mv && avant && (cible || avant[0] || avant[1] || avant.sortie)) {
      d = suit(b, e, poses, segments, cadre, avant, cible || [0,0], dt, ancre);
      if (avant.sortie) d = glisse(avant, d, pas); // déjà à demi visible
      const sortie = pas > 0 && passage(b, E[b.i], avant, d, dt, segments, poses, cadre);
      if (sortie) {
        E[b.i] = { ...E[b.i], op: (E[b.i].op ?? 1)-sortie.op, original: E[b.i].op ?? 1 };
        poses.push(boite(sortie, E.length));
        E.push(sortie);
      } else d = glisse(avant, d, pas);
    }
    // Un mot fixe qui en laisse passer un autre s'écarte et revient sans sauter.
    if (!e.mv && avant && (cible || avant[0] || avant[1])) d = glisse(avant, cible || [0,0], pas);
    if (memoire) suite.set(cle, d || [0,0]);
    if (d) {
      if (d[2] && d[2] !== 1) {
        E[b.i] = { ...E[b.i], z: (e.z ?? 1)*d[2] };
        Object.assign(b, boite(E[b.i], b.i));
      }
      b.x += d[0]; b.y += d[1];
      E[b.i] = { ...E[b.i], x: b.x, y: b.y, ...(e.v && { v: [e.v[0]+d[0], e.v[1]+d[1]] }) }; // du point au texte, là où il est vraiment
    }
    poses.push(b);
  }
  if (memoire) { memoire.clear(); for (const [k,v] of suite) memoire.set(k,v); }
  return E.some((e,i) => e !== s.etiquettes[i]) ? { ...s, etiquettes: E } : s;
}
