/** Le compilateur Rasm (engines/rasm.wasm) pour Node : ligne de commande, essais, vérifications. */
import fs from 'node:fs';
import { brancherRasm, vocabulaire } from '../../assets/js/express/rasm.js';

const octets = fs.readFileSync(new URL('../../engines/rasm.wasm', import.meta.url));
brancherRasm(new WebAssembly.Instance(new WebAssembly.Module(octets), {}).exports);
export * from '../../assets/js/express/rasm.js';

/** La référence du guide : chaque fonction et chaque schéma, d'après le compilateur. */
export function reference() {
  const V = vocabulaire(), code = (t) => `\`${t.replace(/\|/g, '\\|')}\``, cite = (t) => t.replace(/\|/g, '\\|');
  const familles = [...new Set(V.fonctions.map((f) => f.famille))];
  const appel = (s) => { const l = s.exemple.split('\n').find((x) => x.includes(`${s.nom}(`)) ?? s.exemple; return l.slice(l.indexOf(`${s.nom}(`)); };
  const reglages = (s) => s.reglages.split(',').filter((r) => r && r !== 'avance');
  return [
    ...familles.flatMap((g) => [`### ${g}`, '', '| On écrit | On obtient |', '|---|---|', ...V.fonctions.filter((f) => f.famille === g).map((f) => `| ${code(f.signe)} | ${cite(f.effet)} |`), '']),
    '### Schémas', '', '| Exemple | On obtient | Réglages |', '|---|---|---|',
    ...V.schemas.map((s) => `| ${code(appel(s))} | ${cite(s.effet)}${s.reglages.split(',').includes('avance') ? ' ; se construit avec `avance`' : ''} | ${reglages(s).map((r) => code(r.replace(/ /g, '_'))).join(', ')} |`),
    '', '### Couleurs', '', V.couleurs.map(code).join(', '),
  ].join('\n');
}
