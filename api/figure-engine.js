// Même calcul Rust que sur le serveur natif. Ce point d'entrée ne reçoit
// ni code TikZ, ni identifiant d'utilisateur, ni expression à évaluer.
import { readFileSync } from 'node:fs';
import { brancherCoeur, coeurPret } from '../engines/tikz/src/coeur.js';
import { calculLocal } from '../engines/tikz/src/statistiques.js';

async function lire(req) {
  if (Number(req.headers?.['content-length']) > 1024) return null;
  if (req.body != null) {
    const brut = typeof req.body === 'string' ? req.body : JSON.stringify(req.body);
    return Buffer.byteLength(brut) > 1024 ? null : brut;
  }
  const buffers = [];
  let taille = 0;
  for await (const chunk of req) {
    taille += chunk.length;
    if (taille > 1024) return null;
    buffers.push(chunk);
  }
  return Buffer.concat(buffers).toString('utf8');
}

export default async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  res.setHeader('X-Content-Type-Options', 'nosniff');
  if (req.method !== 'POST') return res.status(405).json({ error: 'Méthode non autorisée' });
  const brut = await lire(req);
  if (brut === null) return res.status(413).json({ error: 'Requête trop longue' });
  let p;
  try {
    p = JSON.parse(brut);
    const cles = ['n', 'k', 'mode', 'seuil', 'essais', 'graine'];
    if (Object.keys(p).length !== cles.length || !cles.every((k) => Object.hasOwn(p, k))) throw Error();
  } catch {
    return res.status(400).json({ error: 'Expérience incorrecte' });
  }
  if (!coeurPret()) {
    const wasm = readFileSync(new URL('../engines/figure_engine.wasm', import.meta.url));
    brancherCoeur(new WebAssembly.Instance(new WebAssembly.Module(wasm)).exports);
  }
  try {
    return res.status(200).json(calculLocal(p));
  } catch {
    if (!coeurPret()) return res.status(503).json({ error: 'Moteur indisponible' });
    return res.status(400).json({ error: 'Expérience hors limites' });
  }
}
