/* ==========================================================================
   Le budget de clarté d'une figure : ce qu'un élève peut suivre d'un coup d'œil.
   Sert à l'atelier (un conseil à l'auteur) et aux tests (une limite à la publication).
   ========================================================================== */

/** `conseil` : au-delà, l'atelier suggère d'alléger. `limite` : au-delà, la figure n'est pas publiée. */
export const BUDGET = {
  traits: { conseil: 45, limite: 80, dit: (n) => `${n} tracés à la fois : gardez ceux qui servent à l’idée` },
  etiquettes: { conseil: 16, limite: 64, dit: (n) => `${n} étiquettes à la fois : effacez celles dont l’étape n’a plus besoin` },
  etapes: { conseil: 5, limite: 5, dit: (n) => `${n} étapes : quatre et un bilan suffisent, ou faites deux figures` },
  temps: { conseil: 4, limite: 6, dit: (n) => `${n} mouvements dans une seule étape : séparez-les` },
  mots: { conseil: 14, limite: 16, dit: (n) => `une phrase de ${n} mots : l’élève lit et regarde en même temps` },
  signes: { conseil: 2600, limite: 4600, dit: (n) => `un code de ${n} signes : une boucle \\foreach ou un schéma tout prêt le raccourcit` },
};

/** Tracés visibles d'une image rendue par le moteur. */
export function tracesVisibles(svg) {
  let n = 0;
  const visite = (l, op) => {
    for (const x of l || []) {
      const o = op * (x.a?.opacity ?? 1);
      if (o < 0.05) continue;
      if (x.t === 'g') { visite(x.e, o); continue; }
      const a = x.a || {};
      if (a.d === '') continue;
      // Un chemin peut porter fond et contour, avec deux fondus distincts.
      if (x.t === 'path') {
        const fond = a.fill !== 'none' ? a['fill-opacity'] ?? 1 : 0;
        const trait = a.stroke && a.stroke !== 'none' ? a['stroke-opacity'] ?? 1 : 0;
        if (o * Math.max(fond, trait) < 0.05) continue;
      }
      n++;
    }
  };
  visite(svg, 1);
  return n;
}
const mots = (t) => t.replace(/\$[^$]*\$/g, 'x').replace(/\\[a-z]+\{([^{}]*)\}/g, '$1').split(/[\s'’]+/).filter((m) => /[\p{L}\d]/u.test(m)).length;

/** `R` : ce que renvoie `verifie`. Chaque mesure est celle de l'étape la plus chargée. */
export function charge(R, code) {
  return {
    traits: R.charge.traits, etiquettes: R.charge.etiquettes, etapes: R.C.etape.length,
    temps: Math.max(0, ...R.C.etape.map((e) => (e.jeu ? e.jeu.split('|').length : 0))),
    mots: Math.max(0, ...R.C.etape.map((e) => mots(e.t))),
    signes: code.replace(/^\s*%.*$/gm, '').trim().length,
  };
}
/** Phrases pour l'auteur, la plus utile d'abord. `niveau` : « conseil » ou « limite ». */
export function alleger(R, code, niveau = 'conseil') {
  const c = charge(R, code);
  return Object.entries(BUDGET).filter(([k, b]) => c[k] > b[niveau])
    .sort(([a, x], [b, y]) => c[b] / y[niveau] - c[a] / x[niveau]).map(([k, b]) => b.dit(c[k]));
}
