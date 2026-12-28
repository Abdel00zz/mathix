// Module partagé, mémoire et journal privés par instance. Une erreur de
// chargement laisse la prochaine tentative libre de relire le fichier.
let moduleLocal;
async function compiler(source) {
  if (source instanceof WebAssembly.Module) return source;
  if (typeof source === 'string' || source instanceof URL) {
    const r = await fetch(source);
    if (!r.ok) throw new Error(`Moteur Manim–TikZ indisponible (HTTP ${r.status}).`);
    if (WebAssembly.compileStreaming && /^application\/wasm\b/i.test(r.headers.get('content-type'))) {
      return WebAssembly.compileStreaming(r);
    }
    source = await r.arrayBuffer();
  }
  return WebAssembly.compile(source);
}

function charger() {
  const js = new URL(import.meta.url);
  const wasm = new URL(js.pathname.endsWith('/src/mixte/moteur.js') ? '../../../scene_mixte.wasm' : 'scene_mixte.wasm', js);
  wasm.search = js.search;
  return moduleLocal ??= compiler(wasm).catch(e => { moduleLocal = null; throw e; });
}

function lire(e, octets) {
  const p = e.alloc(octets.length);
  try {
    new Uint8Array(e.memory.buffer, p, octets.length).set(octets);
    const ok = e.mixte_ouvre(p, octets.length);
    const texte = new TextDecoder().decode(new Uint8Array(e.memory.buffer, e.out_ptr(), e.out_len()));
    const resultat = JSON.parse(texte);
    if (!ok) throw Object.assign(new Error(resultat.message), resultat);
    return resultat;
  } finally {
    e.out_free();
    e.dealloc(p, octets.length);
  }
}

/** Ouvre un document v1 en Rust. wasm facultatif = URL, octets ou module déjà compilé. */
export async function ouvrirSceneMixte(document, wasm) {
  const octets = new TextEncoder().encode(typeof document === 'string' ? document : JSON.stringify(document));
  if (!octets.length || octets.length > 128 * 1024) throw new RangeError('Taille de scène invalide (128 Kio maximum).');
  const module = await (wasm == null ? charger() : compiler(wasm));
  let e = (await WebAssembly.instantiate(module, {})).exports;
  if (e.mixte_version?.() !== 1) throw new Error('Version du moteur Manim–TikZ incompatible.');
  const description = lire(e, octets);
  let vue;
  function calcul(op, ms, x, y) {
    if (!e) throw new Error('Cette scène est fermée.');
    if (!Number.isFinite(ms) || !Number.isFinite(x) || !Number.isFinite(y)) throw new TypeError('Temps et coordonnées finis requis.');
    const p = e.mixte_pose(op, ms, x, y);
    if (!p) throw new Error('Pose Manim–TikZ invalide.');
    if (!vue || vue.buffer !== e.memory.buffer || vue.byteOffset !== p) vue = new Float64Array(e.memory.buffer, p, 4);
    return { point: [vue[0], vue[1]], repos: vue[2], suspendu: !!vue[3] };
  }
  return {
    ...description,
    pose: ms => calcul(0, ms, 0, 0),
    glisse: (ms, [x, y]) => calcul(1, ms, x, y),
    reprend: ms => calcul(2, ms, 0, 0),
    reinitialise: () => calcul(3, 0, 0, 0),
    ferme() { e?.mixte_ferme(); e = null; vue = null; },
  };
}
