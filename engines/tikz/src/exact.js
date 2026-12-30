/* Calcul exact dans une figure (engines/rust/calcul, calcul.wasm).

     %! exact f(x) = x^3 - 3x              une fonction, à tracer avec f(\x)
     %! exact df(x) = derive(f(x), x)      sa dérivée, trouvée par le calcul
     %! exact A = integre(f(x), x, 0, a)   une valeur : \A ; \a peut être un curseur
     %! exact R = resous(df(x) = 0, x)     une liste : \foreach \r in \R
     \exact{A}   ce que vaut A, écrit en LaTeX ;   \egal{A}   avec « = », ou « ≈ » si la valeur est approchée

   L'auteur calcule une fois : l'atelier garde les réponses dans une ligne « %= » de la figure. L'élève la
   relit, sans charger le calcul. Le module ne se charge que pour une figure qui n'a pas ses réponses. */
import { ErreurTikz } from './expression.js';

let C = null, charge = null;
/** `exports` : calcul.wasm déjà instancié. */
export const brancherCalcul = exports => { C = exports; };
export const calculPret = () => !!C;
/** Charge le calcul une fois ; sans adresse, le fichier posé à côté du moteur. */
export function chargerCalcul(source) {
  if (C) return Promise.resolve(true);
  return (charge ??= Promise.resolve(source ?? new URL('calcul.wasm', import.meta.url).href).then(s => (typeof s === 'string' ? fetch(s) : s)).then(r => { if (!r.ok) throw new Error(`calcul : ${r.status}`); return r.arrayBuffer(); })
    .then(b => WebAssembly.instantiate(b, {})).then(({ instance }) => { brancherCalcul(instance.exports); return true; }).catch(e => { charge = null; throw e; }));
}
/** Un programme, une ligne par question → [{ nom, args, genre, exact, valeur, erreur, note, latex, texte, figure, liste, faute }] */
export const calcule = programme => passe(programme);
/** Juge une réponse écrite par l'élève : { lisible, valeur, juste, vaut, reduit, factorise, irreductible, scientifique, faute }. */
export const juge = (reponse, attendu = '', erreurs = []) => passe(['juge', reponse, attendu, ...erreurs].map(s => s.replace(/[\t\n]/g, ' ')).join('\t'));
function passe(programme) {
  if (!C) throw new ErreurTikz('Le calcul exact n’est pas chargé.');
  const o = new TextEncoder().encode(programme), p = C.alloc(o.length);
  new Uint8Array(C.memory.buffer, p, o.length).set(o);
  C.process(p, o.length); C.dealloc(p, o.length);
  return JSON.parse(new TextDecoder().decode(new Uint8Array(C.memory.buffer, C.out_ptr(), C.out_len())));
}

const LIGNE = /^\s*%!\s*exact\b\s*(.*)$/, SCEAU = /^%= ([0-9a-f]{8}) (.*)$/, ECRIT = /\\(exact|egal)\s*\{((?:[^{}]|\{[^{}]*\})*)\}/g;
const lignesDe = code => String(code ?? '').split('\n');
/** Une figure sans calcul exact ne passe par rien de ce qui suit. */
const parle = code => /^\s*%!\s*exact\b|\\(?:exact|egal)\s*\{/m.test(code);
const empreinte = s => { let h = 0x811c9dc5; for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193) >>> 0; return h.toString(16).padStart(8, '0'); };

/** Les questions d'une figure : ses lignes « exact », puis les expressions écrites directement dans un texte. */
function questions(code) {
  const L = lignesDe(code), Q = [], noms = new Set();
  L.forEach((l, i) => { const m = LIGNE.exec(l); if (!m) return; const s = m[1].trim(), n = /^\\?([A-Za-z]+)\s*(?:\(([^()]*)\))?\s*=(?!=)/.exec(s); if (!n) throw Object.assign(new ErreurTikz('exact attend « nom = calcul » ou « f(x) = calcul », avec un nom en lettres'), { ligne: i + 1 }); noms.add(n[1]); Q.push({ i, s: s.replace(/^\\/, ''), nom: n[1] }); });
  const vus = new Set();
  L.forEach((l, i) => { if (LIGNE.test(l) || SCEAU.test(l)) return; for (const m of l.matchAll(ECRIT)) { const s = m[2].trim().replace(/^\\(?=[A-Za-z]+$)/, ''); if (!noms.has(s) && !vus.has(s)) { vus.add(s); Q.push({ i, s, texte: true }); } } });
  return Q;
}
const programmeDe = Q => Q.map(q => q.s).join('\n');
function sceau(code, cle) { for (const l of lignesDe(code)) { const m = SCEAU.exec(l); if (m && m[1] === cle) try { return JSON.parse(m[2]); } catch { return null; } } return null; }

/** Faut-il charger le calcul avant de dessiner ? */
export function veutCalcul(code) { if (C || !parle(code)) return false; try { const Q = questions(code); return !!Q.length && !sceau(code, empreinte(programmeDe(Q))); } catch { return false; } }
/** Le code sans ses réponses gardées. */
export const sansSceau = code => (/^%= [0-9a-f]{8} /m.test(code) ? lignesDe(code).filter(l => !SCEAU.test(l)).join('\n') : code);
/** Le code avec ses réponses, prêt à enregistrer. Une figure sans calcul, ou fausse, revient telle quelle. */
export function scelle(code) {
  const nu = sansSceau(code); if (!parle(nu)) return nu;
  const Q = questions(nu), p = programmeDe(Q); if (!Q.length) return nu;
  const R = calcule(p); if (R.some(r => r.faute)) return nu;
  const utile = R.map(({ nom, args, exact, latex, figure, liste }) => ({ nom, args, exact, latex, figure, liste: liste?.map(({ latex, figure, valeur, periode, pas }) => ({ latex, figure, valeur, periode, pas })) }));
  return `${nu.trimEnd()}\n%= ${empreinte(p)} ${JSON.stringify(utile)}`;
}

const memo = new Map();
/** Remplace les lignes « exact » par du TikZ ordinaire, chacune à sa place : les numéros de ligne ne bougent pas. */
export function deploie(code) {
  if (!parle(code)) return code;
  if (memo.has(code)) return memo.get(code);
  const Q = questions(code), p = programmeDe(Q), R = sceau(code, empreinte(p)) || calcule(p), L = lignesDe(sansSceau(code)), rep = new Map();
  // Un réglage de la figure reste un réglage ; toute autre lettre est l'inconnue d'une fonction.
  const reglages = new Set(); for (const l of L) { const m = /^\s*%!\s*(?:curseur|bascule|choix|touche|case|tuile|prise|cible|saisie|etat|calcule|derive)\s+(.*)$/.exec(l); if (m) for (const x of m[1].replace(/\{[^{}]*\}/g, ' ').matchAll(/(?:^|,|\s)\\?([A-Za-z]+)\s*(?:=|$)/g)) reglages.add(x[1]); }
  const vue = /^\s*%!\s*vue\s+(-?[\d.]+)\s*:\s*(-?[\d.]+)/m.exec(code), [a, b] = vue ? [+vue[1], +vue[2]] : [-20, 20];
  Q.forEach((q, k) => {
    const r = R[k]; if (!r || r.faute) throw Object.assign(new ErreurTikz(`Calcul : ${r?.faute || 'réponse absente'}`), { ligne: q.i + 1 });
    rep.set(q.s, r); if (q.texte) return; rep.set(q.nom, r);
    const lettres = [...new Set([...(r.figure || '').matchAll(/\\([^\W\d_]+[\w']*)/g)].map(m => m[1]))], impossible = lettres.find(x => !/^[A-Za-z]+$/.test(x)); if (impossible) throw Object.assign(new ErreurTikz(`Calcul : « ${impossible} » ne peut pas servir dans la figure, un nom s’écrit en lettres.`), { ligne: q.i + 1 });
    if (r.liste) {
      // Une solution qui se répète est donnée partout où elle tombe dans la vue.
      const V = []; for (const s of r.liste) { if (!s.pas) { V.push(s.figure); continue; } for (let n = Math.ceil((a - s.valeur) / s.pas - 1e-9), c = 0; s.valeur + n * s.pas <= b + 1e-9 && c < 60; n++, c++) V.push(String(s.valeur + n * s.pas)); }
      L[q.i] = `\\def\\${q.nom}{${V.join(',')}}`; reglages.add(q.nom); return;
    }
    const args = r.args?.length ? r.args : lettres.filter(x => !reglages.has(x));
    if (args.length) L[q.i] = `\\tikzset{declare function={${q.nom}(${args.map(x => '\\' + x).join(',')})=${r.figure};}}`; else { L[q.i] = `%! calcule ${q.nom} = ${r.figure}`; reglages.add(q.nom); }
  });
  const ecrit = (genre, s) => {
    const r = rep.get(s.trim().replace(/^\\(?=[A-Za-z]+$)/, '')); if (!r) throw new ErreurTikz(`Calcul : « ${s} » n’est pas défini.`);
    const t = r.liste ? (r.liste.length ? r.liste.map(x => (x.periode ? `${x.latex}+k\\,${x.periode}` : x.latex)).join('\\ ;\\ ') : '\\varnothing') : r.latex;
    return genre === 'egal' ? `${r.exact ? '=' : '\\approx '}${/^[A-Za-z]/.test(t) && r.exact ? ' ' : ''}${t}` : t;
  };
  const N = L.map(l => l.replace(ECRIT, (_, g, s) => ecrit(g, s))).join('\n');
  if (memo.size > 60) memo.clear(); memo.set(code, N); return N;
}
