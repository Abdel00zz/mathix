/* ==========================================================================
   Rasm, côté hôte : le compilateur Rust (rasm.wasm) et le format d'une figure enregistrée.

   Une figure écrite en Rasm est enregistrée compilée : du TikZ, suivi du programme en
   commentaires `%~`. L'élève ne charge donc jamais le compilateur, et l'atelier rouvre le
   programme tel qu'il a été écrit. Sert au navigateur, à Node et aux tests.
   ========================================================================== */
let E = null;
/** `exports` : `rasm.wasm` déjà instancié. */
export const brancherRasm = (exports) => { E = exports; };
export async function chargerRasm(url) {
  if (E) return;
  const r = await fetch(url);
  if (!r.ok) throw new Error(`Rasm : ${r.status}`);
  brancherRasm((await WebAssembly.instantiate(await r.arrayBuffer(), {})).instance.exports);
}
function demande(op, texte = '') {
  if (!E) throw new Error('Rasm n’est pas chargé');
  const o = new TextEncoder().encode(op + texte), p = E.alloc(o.length);
  new Uint8Array(E.memory.buffer, p, o.length).set(o);
  E.process(p, o.length);
  const r = new TextDecoder().decode(new Uint8Array(E.memory.buffer, E.out_ptr(), E.out_len()));
  E.dealloc(p, o.length);
  return r;
}
/** { tikz, juste, objets, etapes, reglages, avis: [{ code, grave, ligne, col, fin, texte, aide }] } */
export const compile = (programme) => JSON.parse(demande('c', programme));
/** { version, mots, couleurs, fonctions: [{ nom, famille, signe, effet, exemple }], schemas } */
export const vocabulaire = () => JSON.parse(demande('v'));
/** La grammaire GBNF : elle empêche un modèle d'IA d'écrire une ligne mal formée. */
export const grammaire = () => demande('g');

/** Le programme gardé dans une figure, ou `null` si elle est écrite en TikZ. */
export function programmeDe(code) {
  const l = String(code ?? '').split('\n').filter((x) => /^%~/.test(x));
  return l.length ? l.map((x) => x.replace(/^%~ ?/, '')).join('\n') : null;
}
/** La figure à enregistrer : le TikZ compilé et son programme. */
export const emballe = (programme, tikz) => `${tikz}\n${programme.trimEnd().split('\n').map((l) => `%~ ${l}`.trimEnd()).join('\n')}`;
/** Le TikZ seul, sans le programme ni les réponses du calcul exact. */
export const tikzDe = (code) => String(code ?? '').split('\n').filter((x) => !/^%(?:~|= [0-9a-f]{8} )/.test(x)).join('\n').trimEnd();

/** La correction toute prête d'un avis : [début, fin, texte] dans le programme, ou `null`. */
export function correction(programme, avis) {
  const m = /écrire « ([^»]+) » \?/.exec(avis.aide);
  if (!m) return null;
  const L = programme.split('\n'), ligne = [...(L[avis.ligne - 1] ?? '')];
  const mot = /^[\p{L}_][\p{L}\d_']*/u.exec(ligne.slice(avis.col - 1).join(''));
  if (!mot) return null;
  const debut = L.slice(0, avis.ligne - 1).reduce((n, l) => n + l.length + 1, 0) + ligne.slice(0, avis.col - 1).join('').length;
  return [debut, debut + mot[0].length, m[1]];
}
