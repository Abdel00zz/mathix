/* Le moteur math (Rust) au service des figures : les commandes que KaTeX ne connaît pas
   (\qty, \ce, \systeme, \polylongdiv, tabular…) s'écrivent aussi dans une étiquette TikZ.
   Chargé seulement si le code de la figure en contient une. */
/* global __MATHS_V__ */
const V = typeof __MATHS_V__ === 'string' ? `?v=${__MATHS_V__}` : '';
/* Les commandes de `math_engine/src/latex.rs` ; `\begin` n'y passe que pour ses propres environnements. */
const A_REECRIRE = /\\(?:num|ang|qty|SI|unit|si|pu|ce|systeme|o?dv|pdv|eval|sideset|prescript|ding|DeclareMathOperator|polylongdiv|opdiv|p?matrix|cases|displaylines|root|buildrel|abs|norm|set|mathds|mathbbm|smashoperator|tensor|parbox|scalebox|resizebox|rotatebox|enclose|cline|cmidrule|cdashline)(?![A-Za-z])|\\begin\s*\{(?:array|tabular|[cd]*ases\*|multline\*?|flalign\*?|eqnarray\*?)\}/;

let moteur = null, pret = null;
const memo = new Map();

/* `\num` d'une étiquette est calculé par le moteur de figures : seul, il ne vaut pas un téléchargement. */
export const aReecrire = (code) => A_REECRIRE.test(code.replace(/\\num(?![A-Za-z])/g, ''));

/** Appelle `math_engine` : une demande JSON, une réponse JSON. */
export function appelle(E, demande) {
  const t = new TextEncoder().encode(JSON.stringify(demande)), p = E.alloc(t.length);
  new Uint8Array(E.memory.buffer, p, t.length).set(t);
  try {
    E.process(p, t.length);
    return JSON.parse(new TextDecoder().decode(new Uint8Array(E.memory.buffer, E.out_ptr(), E.out_len()).slice()));
  } finally {
    E.dealloc(p, t.length);
    E.out_free?.();
  }
}

/** `exports` : le `math_engine.wasm` déjà instancié. */
export const brancherMoteur = (exports) => { moteur = exports; memo.clear(); };

/** Le calcul exact (`%! exact`) : seulement pour une figure enregistrée sans ses réponses (engines/tikz/src/exact.js). */
const preparerCalcul = (code, tikz) => (/^\s*%!\s*exact\b|\\(?:exact|egal)\s*\{/m.test(code)
  ? import(/* @vite-ignore */ new URL(tikz, document.baseURI).href).then((MT) => MT.veutCalcul?.(code) && MT.chargerCalcul()).catch((e) => console.warn('[express] calcul exact', e)) : null);

/** Charge ce dont `code` a besoin avant d'être dessiné ; `tikz` : adresse du moteur de figures. Sans lui, l'étiquette reste telle quelle. */
export const preparerMaths = (code, tikz) => Promise.all([preparerFormules(code, tikz), preparerCalcul(code, tikz)]);
function preparerFormules(code, tikz) {
  if (moteur || !aReecrire(code)) return Promise.resolve();
  pret ??= fetch(new URL(`../../engines/math_engine.wasm${V}`, new URL(tikz, document.baseURI)).href)
    .then((r) => { if (!r.ok) throw new Error(`moteur math : ${r.status}`); return r.arrayBuffer(); })
    .then((b) => WebAssembly.instantiate(b, {}))
    .then(({ instance }) => brancherMoteur(instance.exports))
    .catch((e) => { pret = null; console.warn('[express] moteur math', e); });
  return pret;
}

/** Une formule d'étiquette, réécrite pour KaTeX. */
export function moderniser(tex) {
  if (!moteur || !A_REECRIRE.test(tex)) return tex;
  let r = memo.get(tex);
  if (r === undefined) {
    r = appelle(moteur, { op: 'latex', tex }).tex ?? tex;
    if (memo.size > 400) memo.clear();
    memo.set(tex, r);
  }
  return r;
}
