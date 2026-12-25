/** Le compilateur Rasm (engines/rasm.wasm) pour Node : ligne de commande, essais, vérifications. */
import fs from 'node:fs';
import { brancherRasm } from '../../assets/js/express/rasm.js';

const octets = fs.readFileSync(new URL('../../engines/rasm.wasm', import.meta.url));
brancherRasm(new WebAssembly.Instance(new WebAssembly.Module(octets), {}).exports);
export * from '../../assets/js/express/rasm.js';
