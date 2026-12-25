/**
 * Contrôle des formules partagé par les scripts de vérification de contenu
 * (check-quiz, check-exercises) : macros KaTeX de l'application, extraction des
 * formules `$…$` / `$$…$$`, compilation KaTeX.
 */
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import vm from 'node:vm';

// Charge le même bundle UMD que les pages élève et Studio.
const vendor = {};
vm.runInNewContext(fs.readFileSync(new URL('../../vendor/katex/katex.min.js', import.meta.url), 'utf8'), vendor);
const katex = vendor.katex;

export const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

// Macros KaTeX de l'application (engines/rust/math_engine/src/macros.rs).
function loadMacros() {
  const src = fs.readFileSync(path.join(ROOT, 'engines/rust/math_engine/src/macros.rs'), 'utf8');
  const macros = {};
  const re = /\(\s*"((?:[^"\\]|\\.)*)"\s*,\s*"((?:[^"\\]|\\.)*)"\s*\)/g;
  for (const m of src.matchAll(re)) macros[JSON.parse(`"${m[1]}"`)] = JSON.parse(`"${m[2]}"`);
  return macros;
}
const MACROS = loadMacros();

/** Formules `$$…$$` puis `$…$` d'un texte ; `null` si un `$` reste ouvert. */
export function formulas(text) {
  const out = [];
  // « \\ » (retour à la ligne) d'abord, pour ne pas lire « \\$$ » comme un « \$ » échappé.
  const BR = '\u0001';
  let rest = text.replace(/\\\\/g, BR).replace(/\\\$/g, '');
  rest = rest.replace(/\$\$([\s\S]*?)\$\$/g, (_, tex) => {
    out.push({ tex: tex.replaceAll(BR, '\\\\'), display: true });
    return ' ';
  });
  rest = rest.replace(/\$([^$]*?)\$/g, (_, tex) => {
    out.push({ tex: tex.replaceAll(BR, '\\\\'), display: false });
    return ' ';
  });
  return rest.includes('$') ? null : out;
}

/** Message d'erreur KaTeX, ou `null` si la formule compile. */
export function katexError(tex, display) {
  try {
    katex.renderToString(tex, { displayMode: display, throwOnError: true, strict: false, trust: true, macros: { ...MACROS } });
    return null;
  } catch (e) {
    return String(e.message || e).replace(/^KaTeX parse error: /, '');
  }
}

/**
 * Erreurs de formules d'un champ texte : `$` non refermé, caractère de contrôle
 * (antislash non doublé dans le JSON, ex. « \to » → tabulation + « o »), KaTeX invalide.
 */
export function texErrors(where, text) {
  if (typeof text !== 'string') return [];
  const errors = [];
  const ctrl = text.match(/[\u0000-\u0009\u000b-\u001f](?=[a-zA-Z])/);
  if (ctrl) errors.push(`${where} : caractère de contrôle (U+${ctrl[0].charCodeAt(0).toString(16).padStart(4, '0')}) — antislash non doublé dans le JSON ?`);
  const list = formulas(text);
  if (!list) return [...errors, `${where} : un « $ » n'est pas refermé`];
  for (const f of list) {
    const err = katexError(f.tex, f.display);
    if (err) errors.push(`${where} : KaTeX « ${f.tex.slice(0, 50)} » — ${err}`);
  }
  return errors;
}

const SIGNES = /[√∛²³⁴⁵⁶ⁿ⁻⁺¹⁰₀₁₂ₙλπθαβωμφΔ∩∪∈∉⊂∅ℝℕℤℚℂ𝒫∘×÷≤≥≠→↦∞∑∫⊥∥]|(?<![\p{L}’'])[a-zA-Z]\s*(?:[=+<>/]|\()\s*[a-zA-Z0-9(-]|(?<!\p{L})(?:ln|exp|sin|cos|tan)(?!\p{L})|\p{L}\^/u;
// Une lettre seule est un nombre ou un point (« 2x », « nx », « la distance R ») ; « à », « a » et « y » sont des mots.
const LETTRES = /(?<![\p{L}\d’'$-])(?:[b-xzB-XZ]|[a-zA-Z]\d|\d+[a-z]|n[xk])(?![\p{L}\d’'$])/u;
const horsFormule = (t) => String(t).replace(/\$[^$]*\$/g, ' ');
/** Vrai si un titre contient une formule écrite hors de `$…$` (« ax³ », « f + λ », « Z/nZ »). */
export const formuleNue = (titre) => SIGNES.test(horsFormule(titre));
/** Même règle pour la question d'une figure, avec les lettres seules (« Que fait 2x ? »). */
export const formuleNueQuestion = (q) => formuleNue(q) || LETTRES.test(horsFormule(q));
