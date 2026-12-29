/* Courbes justes avec peu de points : on ajoute des points là où la courbe tourne, et on la coupe
   là où elle saute (asymptote, valeur interdite) au lieu de joindre les deux bords par un trait. */
const PLI = 0.35, SAUT = 24, PROFOND = 5; /* en pixels ; en découpages */

/** X : abscisses dans l'ordre du tracé ; f(x) → point ou null ; e : [pixels par unité en x, en y]. */
export function echantillonne(X, f, e = [1, 1]) {
  const P = X.map(f), n = X.length;
  if (n < 20) return P; /* peu de points : une ligne brisée voulue */
  const V = P.filter(Boolean); if (V.length < 3) return P;
  let bas = Infinity, haut = -Infinity; for (const p of V) { if (p[1] < bas) bas = p[1]; if (p[1] > haut) haut = p[1]; }
  // Comparer les distances au carré, notamment pour les axes inversés.
  const ex = e[0] ** 2, ey = e[1] ** 2, pli2 = PLI ** 2, saut2 = SAUT ** 2;
  const longueur2 = (a, b) => (b[0] - a[0]) ** 2 * ex + (b[1] - a[1]) ** 2 * ey;
  const visible = p => p && p[1] >= bas && p[1] <= haut;
  const tourne = (a, m, b) => {
    const l = longueur2(a, b);
    if (l < 1e-18) return longueur2(a, m) > pli2;
    const aire = (b[0] - a[0]) * (m[1] - a[1]) - (b[1] - a[1]) * (m[0] - a[0]);
    return aire ** 2 * ex * ey > pli2 * l;
  };
  const R = [];
  /* Au bord d'un domaine, la dernière ordonnée de √x peut sortir du cadre
     initial. Conserver sa limite finie quand les derniers points convergent.
     En revanche, prolonger ln ou 1/x jusqu'à la limite de calcul écraserait le dessin. */
  const bord = (x, y) => {
    const origine = x;
    let p = null;
    for (let i = 0; i < 18; i++) {
      const z = (x + y) / 2, m = f(z);
      if (m) { x = z; p = m; } else y = z;
    }
    const h = 0.15 * (haut - bas);
    if (!p || (p[1] >= bas - h && p[1] <= haut + h)) return p;
    const voisin = f(x + (origine - x) / 2 ** 18);
    return voisin && longueur2(voisin, p) < pli2 ? p : null;
  };
  // Les deux extrémités peuvent être définies et le milieu interdit.
  const trou = (x, z, y) => {
    const a = bord(x, z), b = bord(y, z);
    if (a) R.push(a);
    R.push(null);
    if (b) R.push(b);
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
    const gauche = a, droite = b;
    for (let i = 0; i < 26; i++) {
      const z = (x + y) / 2, m = f(z);
      if (!m) { trou(x, z, y); return true; }
      if (longueur2(a, m) > longueur2(m, b)) { y = z; b = m; } else { x = z; a = m; }
      if (longueur2(a, b) < 1) return false;
    }
    if (a !== gauche && visible(a)) R.push(a);
    R.push(null);
    if (b !== droite && visible(b)) R.push(b);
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
    if (d > 1) affine(x, a, z, m, d - 1);
    R.push(m);
    if (d > 1) affine(z, m, y, b, d - 1);
  };
  for (let i = 0; i < n; i++) {
    const p = P[i], q = P[i + 1]; R.push(p); if (i === n - 1) break;
    if (p && q) {
      const avant = P[i - 1], apres = P[i + 2];
      if (longueur2(p, q) > saut2) {
        const dy = q[1] - p[1];
        const pic = avant && (p[1] - avant[1]) * dy < 0 ? -dy : apres && (q[1] - apres[1]) * dy > 0 ? dy : 0;
        if (pic && pole(X[i], p, X[i + 1], q, pic)) continue;
        if (saut(X[i], p, X[i + 1], q)) continue;
      }
      const t = (avant && tourne(avant, p, q)) || (apres && tourne(p, q, apres));
      if (t) affine(X[i], p, X[i + 1], q, PROFOND);
    } else if (p) { const z = bord(X[i], X[i + 1]); if (z) R.push(z); } else if (q) { const z = bord(X[i + 1], X[i]); if (z) R.push(z); }
  }
  return R;
}
