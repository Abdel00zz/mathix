/**
 * Relit une figure TikZ d'un contenu : le code se lit-il, et les proportions annoncées sont-elles celles du dessin ?
 * Sert aux contrôles des exercices et des quiz. `dessine: false` ne contrôle que les proportions. Renvoie { erreurs, avis }.
 */
import * as MT from '../../engines/tikz/src/index.js';
import { verifie } from '../../assets/js/express/tikz-verif.js';

const VUE = /%!\s*vue\s+(-?[\d.]+):(-?[\d.]+)\s+(-?[\d.]+):(-?[\d.]+)/;

export function relireTikz(code, aspect, { dessine = true } = {}) {
  const avis = [], vue = VUE.exec(code)?.slice(1).map(Number);
  const a = vue && (vue[1] - vue[0]) / (vue[3] - vue[2]);
  if (!vue) avis.push("pas de « %! vue »");
  // Sans « aspect », la page lit elle-même la vue du code.
  else if (aspect !== undefined && !(Math.abs(aspect - a) < 0.02)) avis.push(`« aspect » attendu ${a.toFixed(3)}`);
  // L'élève ne charge pas le moteur de calcul : les réponses sont écrites dans la figure.
  if (MT.veutCalcul(code)) return { erreurs: ['calcul exact sans ses réponses : lancer « node scripts/exact.mjs <fichier> »'], avis };
  if (!dessine) return { erreurs: [], avis };
  const r = verifie(MT, code);
  const erreurs = r.erreurs.map((e) => `${e.ligne ? `ligne ${e.ligne} : ` : ''}${e.message}`);
  avis.push(...r.ignores.map((o) => `option sans effet « ${o} »`));
  return { erreurs, avis };
}
