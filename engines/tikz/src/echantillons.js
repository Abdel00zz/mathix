/* Courbes justes avec peu de points : on ajoute des points là où la courbe tourne, et on la coupe
   là où elle saute (asymptote, valeur interdite) au lieu de joindre les deux bords par un trait. */
const PLI = 0.35, SAUT = 24, PROFOND = 5, POINTE = 12, ECART = 6; /* en pixels ; en découpages, et ceux de plus autour d'une pointe */

/** La courbe monte et descend-elle trop vite pour ses points ? sin(25x), pris tous les 0,25, ressemble à une onde lente : sept
    sondes entre les points le révèlent, quand trois au moins tombent loin du tracé. `ey` : pixels par unité. */
function oscille(X, P, f, ey) {
  const p = P[0], q = P.at(-1), N = P.length - 1;
  if (p && q && P.every((z, i) => z && Math.abs(z[1] - p[1] - ((q[1] - p[1]) * i) / N) * ey < 1e-6)) return false; /* une vraie droite : rien à sonder */
  let loin = 0; for (let k = 1; k < 8 && loin < 3; k++) {
    const t = ((k * 0.6180339887) % 1) * (X.length - 1), i = Math.floor(t), a = P[i], b = P[i + 1], m = a && b && f(X[i] + (X[i + 1] - X[i]) * (t - i));
    if (m && Math.abs(m[1] - a[1] - (b[1] - a[1]) * (t - i)) * ey > ECART) loin++;
  }
  if (loin > 2) return true;
  let sens = 0, n = 0; for (let i = 1; i < P.length; i++) { if (!P[i] || !P[i - 1]) { sens = 0; continue; } const d = Math.sign(P[i][1] - P[i - 1][1]); if (d && sens && d !== sens) n++; if (d) sens = d; }
  return 6 * n > P.length;
}

/** X : abscisses dans l'ordre du tracé ; f(x) → point ou null ; e : [pixels par unité en x, en y] ; P : les points de X, s'ils sont connus. */
export function echantillonne(X, f, e = [1, 1], P = X.map(f)) {
  let n = X.length;
  if (n < 20) return P; /* peu de points : une ligne brisée voulue */
  /* Une oscillation rapide : si la courbe change de sens plus d'une fois tous les six points, ils ne suffisent pas à la
     suivre, et les joindre dessinerait une autre courbe. On en met deux fois plus, jusqu'à seize. */
  for (let tour = 0; tour < 4 && n < 2000 && oscille(X, P, f, e[1]); tour++) {
    const Y = [], Q = []; for (let i = 0; i < n; i++) { Y.push(X[i]); Q.push(P[i]); if (i < n - 1) { const z = (X[i] + X[i + 1]) / 2; Y.push(z); Q.push(f(z)); } }
    X = Y; P = Q; n = X.length;
  }
  const V = P.filter(Boolean); if (V.length < 3) return P;
  let bas = Infinity, haut = -Infinity; for (const p of V) { if (p[1] < bas) bas = p[1]; if (p[1] > haut) haut = p[1]; }
  // Comparer les distances au carré, notamment pour les axes inversés.
  const ex = e[0] ** 2, ey = e[1] ** 2, pli2 = PLI ** 2, saut2 = SAUT ** 2, h = 0.15 * (haut - bas);
  const longueur2 = (a, b) => (b[0] - a[0]) ** 2 * ex + (b[1] - a[1]) ** 2 * ey;
  const visible = p => p && p[1] >= bas && p[1] <= haut;
  const proche = p => p[1] >= 2 * bas - haut && p[1] <= 2 * haut - bas; /* la pointe de √|x| descend sous le dernier point calculé */
  const tourne = (a, m, b) => {
    const l = longueur2(a, b);
    if (l < 1e-18) return longueur2(a, m) > pli2;
    const aire = (b[0] - a[0]) * (m[1] - a[1]) - (b[1] - a[1]) * (m[0] - a[0]);
    return aire ** 2 * ex * ey > pli2 * l;
  };
  const R = [];
  /* Au bord d'un domaine, la dernière ordonnée de √x peut sortir du cadre
     initial. Conserver sa limite finie quand les derniers points convergent.
     En revanche, prolonger ln ou 1/x jusqu'à la limite de calcul écraserait le dessin.
     `p` : le point en x, s'il est connu. Réponse : [abscisse, point], ou null. */
  const limite = (x, p, origine) => {
    if (!p || (p[1] >= bas - h && p[1] <= haut + h)) return p;
    const voisin = f(x + (origine - x) / 2 ** 18);
    return voisin && longueur2(voisin, p) < pli2 ? p : null;
  };
  const bord = (x, y) => {
    const origine = x;
    let p = null;
    for (let i = 0; i < 18; i++) {
      const z = (x + y) / 2, m = f(z);
      if (m) { x = z; p = m; } else y = z;
    }
    p = limite(x, p, origine);
    return p && [x, p];
  };
  /* Une pointe (√|x|) ou une tangente verticale (√x en 0) demande plus de cinq découpages, et seulement autour d'elle.
     Ici l'arc est déjà sans saut : on ne cherche plus que son tournant. */
  let libres = 4000; /* une fonction sans limite, sin(1/x), ne doit pas découper sans fin */
  const courbe = (x, a, y, b, d) => {
    if (d <= 1 - POINTE || libres <= 0) return;
    const z = (x + y) / 2, m = f(z); libres--;
    if (!m) { R.push(null); return; }
    if (!tourne(a, m, b) || (d < 1 && !proche(m))) return;
    courbe(x, a, z, m, d - 1); R.push(m); courbe(z, m, y, b, d - 1);
  };
  const jusquAuBord = (x, p, y) => { const z = bord(x, y); if (!z) return; if (p) courbe(x, p, z[0], z[1], PROFOND - 1); R.push(z[1]); };
  const depuisLeBord = (x, y, q) => { const z = bord(y, x); if (!z) return; R.push(z[1]); if (q) courbe(z[0], z[1], y, q, PROFOND - 1); };
  // Les deux extrémités peuvent être définies et le milieu interdit.
  const trou = (x, z, y) => {
    jusquAuBord(x, null, z);
    R.push(null);
    depuisLeBord(z, y, null);
  };
  // Un pôle double monte des deux côtés. Suivre la plus forte pente
  // peut alors manquer le sommet. Examiner uniquement les pics raides.
  const pole = (x, a, y, b, sens) => {
    const debut = x, fin = y;
    for (let i = 0; i < 20; i++) {
      const z = (x + y) / 2, m = f(z);
      if (!m) { trou(debut, z, fin); return true; }
      if ((a[1] - b[1]) * sens >= 0) { y = z; b = m; } else { x = z; a = m; }
      if (longueur2(a, b) < pli2) return false;
    }
    // Dans un repère PGFPlots, une valeur même gigantesque reste finie.
    // Après vingt divisions, les deux sondes doivent encore diverger et
    // dépasser ensemble un million de fois la hauteur du cadre initial.
    const marge = (haut - bas) * 1e6;
    if ((Math.min(a[1], b[1]) > haut + marge || Math.max(a[1], b[1]) < bas - marge)
      && Math.abs(a[1] - b[1]) > haut - bas) {
      R.push(null);
      return true;
    }
    return false;
  };
  /* cherche un saut en gardant la moitié où l'écart est le plus grand */
  const saut = (x, a, y, b) => {
    const gauche = a, droite = b, x0 = x, y0 = y;
    for (let i = 0; i < 26; i++) {
      const z = (x + y) / 2, m = f(z);
      if (!m) { trou(x, z, y); return true; }
      if (longueur2(a, m) > longueur2(m, b)) { y = z; b = m; } else { x = z; a = m; }
      if (longueur2(a, b) < 1) return false;
    }
    /* Chaque branche va jusqu'au saut si elle y a une limite, même un peu au-delà des points déjà calculés : x − E(x) monte
       jusqu'à 1. Un bord déjà atteint ne laisse pas un point isolé. */
    if (a !== gauche && longueur2(a, gauche) > 1e-6 && limite(x, a, x0)) { courbe(x0, gauche, x, a, PROFOND - 1); R.push(a); }
    R.push(null);
    if (b !== droite && longueur2(b, droite) > 1e-6 && limite(y, b, y0)) { R.push(b); courbe(y, b, y0, droite, PROFOND - 1); }
    return true;
  };
  const affine = (x, a, y, b, d) => {
    const z = (x + y) / 2, m = f(z);
    if (!m) { trou(x, z, y); return; }
    // Si les extrémités sont presque au même niveau, seule la sonde
    // médiane révèle parfois la hauteur du pic.
    if (d === PROFOND && !visible(m) && Math.min(longueur2(a, m), longueur2(m, b)) > saut2
        && pole(x, a, y, b, m[1] - a[1])) return;
    if (d < PROFOND && !tourne(a, m, b)) return;
    // Un petit saut peut être plus court que SAUT. Une pente régulière
    // répartit le déplacement sur les deux moitiés, une marche sur une seule.
    const g = longueur2(a, m), h = longueur2(m, b);
    if (Math.max(g, h) > 1 && Math.max(g, h) > 9 * Math.min(g, h) && saut(x, a, y, b)) return;
    if (d > 1) affine(x, a, z, m, d - 1); else courbe(x, a, z, m, 0);
    R.push(m);
    if (d > 1) affine(z, m, y, b, d - 1); else courbe(z, m, y, b, 0);
  };
  for (let i = 0; i < n; i++) {
    const p = P[i], q = P[i + 1]; R.push(p); if (i === n - 1) break;
    if (p && q) {
      const avant = P[i - 1], apres = P[i + 2];
      const l = longueur2(p, q);
      if (l > saut2) {
        const dy = q[1] - p[1];
        const pic = avant && (p[1] - avant[1]) * dy < 0 ? -dy : apres && (q[1] - apres[1]) * dy > 0 ? dy : 0;
        if (pic && pole(X[i], p, X[i + 1], q, pic)) continue;
        if (saut(X[i], p, X[i + 1], q)) continue;
      /* une petite marche entre des points serrés : bien plus longue que ses voisines */
      } else if (l > 1 && avant && apres && l > 9 * Math.max(longueur2(avant, p), longueur2(q, apres)) && saut(X[i], p, X[i + 1], q)) continue;
      const t = (avant && tourne(avant, p, q)) || (apres && tourne(p, q, apres));
      if (t) affine(X[i], p, X[i + 1], q, PROFOND);
    } else if (p) jusquAuBord(X[i], p, X[i + 1]); else if (q) depuisLeBord(X[i], X[i + 1], q);
  }
  return R;
}
