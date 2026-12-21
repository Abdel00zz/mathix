import { readFileSync } from 'node:fs';

// Une instance par processus, initialisée au premier calcul. Les appels sont
// synchrones car le moteur partage son tampon de sortie entre les opérations.
let instance;

function load() {
  const bytes = readFileSync(new URL('../engines/json_engine.wasm', import.meta.url));
  return new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports;
}

export function run(input) {
  const bytes = Buffer.from(JSON.stringify(input));
  const wasm = instance ??= load();
  let output;
  try {
    const ptr = wasm.alloc(bytes.length);
    try {
      new Uint8Array(wasm.memory.buffer, ptr, bytes.length).set(bytes);
      wasm.process(ptr, bytes.length);
      // Le calcul peut agrandir la mémoire et invalider la vue d'entrée.
      output = Buffer.from(wasm.memory.buffer, wasm.out_ptr(), wasm.out_len()).toString('utf8');
    } finally {
      wasm.dealloc(ptr, bytes.length);
      wasm.out_free();
    }
  } catch (error) {
    instance = undefined;
    throw error;
  }
  const result = JSON.parse(output);
  if (result.ok !== true) throw new Error(result.error || 'Échec du moteur JSON Rust');
  return result;
}
