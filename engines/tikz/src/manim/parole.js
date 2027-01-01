// Même module Rust que le dessin. L'instance de lecture est indépendante
// pour que la lecture d'une formule n'interrompe jamais la scène en cours.
import { chargerManim } from './moteur.js';

export async function ouvreParole(source) {
  const module = await chargerManim(source);
  const { exports: e } = await WebAssembly.instantiate(module, {});
  if (typeof e.manim_parole !== 'function') throw Error('Ce module Manim ne contient pas la lecture des formules.');
  const cache = new Map(), encodeur = new TextEncoder(), decodeur = new TextDecoder();
  const vide = Object.freeze({ lecture: '', explication: '', concepts: Object.freeze([]), complet: false });
  function analyse(tex) {
    if (typeof tex !== 'string' || tex.length > 4096) return vide;
    const s = tex.trim();
    if (!s) return vide;
    if (cache.has(s)) return cache.get(s);
    const buf = encodeur.encode(s);
    if (buf.length > 4096) return vide;
    const p = e.alloc(buf.length);
    try {
      new Uint8Array(e.memory.buffer, p, buf.length).set(buf);
      e.manim_parole(p, buf.length);
      const reponse = JSON.parse(decodeur.decode(new Uint8Array(e.memory.buffer, e.out_ptr(), e.out_len())));
      Object.freeze(reponse.concepts);
      if (cache.size >= 256) cache.delete(cache.keys().next().value);
      cache.set(s, Object.freeze(reponse));
      return reponse;
    } finally {
      e.out_free();
      e.dealloc(p, buf.length);
    }
  }
  return { analyse };
}
