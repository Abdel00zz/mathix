// /api/lecons : les leçons animées du dossier public/lecons, lues et écrites par l'onglet « Animations & voix » de l'admin.
// Sur cet ordinateur seulement : la route n'existe pas en ligne, et elle refuse toute autre machine du réseau.
import crypto from 'node:crypto';
import fs from 'node:fs';
import path from 'node:path';
import { execFile } from 'node:child_process';
import { promisify } from 'node:util';
import { verifyAdminRequest } from '../api/_auth.js';

const ROOT = process.env.MATHIX_ROOT, LECONS = path.join(ROOT, 'public/lecons'), lance = promisify(execFile);
const ID = /^[a-z0-9]+(?:-[a-z0-9]+)*$/, FICHIER = /^(?:video\.json|[a-z0-9][a-z0-9_-]*\.py)$/, PRISE = /^[0-9a-f]{16}$/;
const MAX = 24 * 1024 * 1024;

class Refus extends Error { constructor(code, message, plus) { super(message); this.code = code; this.plus = plus; } }
const empreinte = (s) => crypto.createHash('sha256').update(s).digest('hex').slice(0, 16);
const dossier = (id) => { if (!ID.test(id ?? '') || id.length > 60) throw new Refus(400, 'Nom de leçon invalide.'); return path.join(LECONS, id); };
const prises = (id) => path.join(ROOT, `dist/voix-${id}/prises`);
/** Un fichier n'est jamais vu à moitié écrit. */
function pose(f, contenu) {
  fs.mkdirSync(path.dirname(f), { recursive: true });
  const t = `${f}.${process.pid}.tmp`;
  fs.writeFileSync(t, contenu);
  fs.renameSync(t, f);
}
async function corps(req) {
  const l = []; let n = 0;
  for await (const m of req) { n += m.length; if (n > MAX) throw new Refus(413, 'Envoi trop lourd.'); l.push(m); }
  return Buffer.concat(l);
}
const json = async (req) => { try { return JSON.parse((await corps(req)).toString('utf8')); } catch (e) { throw e instanceof Refus ? e : new Refus(400, 'Envoi illisible.'); } };

function liste() {
  return fs.readdirSync(LECONS, { withFileTypes: true }).filter((d) => d.isDirectory() && ID.test(d.name) && fs.existsSync(path.join(LECONS, d.name, 'video.json'))).map(({ name: id }) => {
    try {
      const J = JSON.parse(fs.readFileSync(path.join(LECONS, id, 'video.json'), 'utf8'));
      return { id, titre: J.titre, sous: J.sous, chapitres: J.chapitres.length, voix: J.chapitres.every((c) => c.narration) };
    } catch { return { id, titre: id, sous: 'video.json est illisible', chapitres: 0, voix: false }; }
  }).sort((a, b) => a.titre.localeCompare(b.titre, 'fr'));
}
function lis(id) {
  const D = dossier(id);
  if (!fs.existsSync(path.join(D, 'video.json'))) throw new Refus(404, 'Cette leçon n’existe pas.');
  const fichiers = Object.fromEntries(fs.readdirSync(D).filter((f) => FICHIER.test(f)).map((f) => [f, fs.readFileSync(path.join(D, f), 'utf8')]));
  const P = prises(id);
  return { id, fichiers, empreintes: Object.fromEntries(Object.entries(fichiers).map(([f, s]) => [f, empreinte(s)])), prises: fs.existsSync(P) ? fs.readdirSync(P).filter((f) => f.endsWith('.wav')).map((f) => f.slice(0, -4)) : [] };
}
/** Enregistre les fichiers changés. Un fichier modifié ailleurs entre-temps arrête tout : rien n'est écrasé sans le savoir. */
function ecris(id, { fichiers, empreintes = {}, neuve = false, force = false }) {
  const D = dossier(id), existe = fs.existsSync(D);
  if (!fichiers || typeof fichiers !== 'object') throw new Refus(400, 'Aucun fichier à enregistrer.');
  if (neuve && existe) throw new Refus(409, 'Une leçon porte déjà ce nom.');
  if (!neuve && !existe) throw new Refus(404, 'Cette leçon n’existe pas.');
  const L = Object.entries(fichiers), ailleurs = [];
  for (const [f, s] of L) {
    if (!FICHIER.test(f) || typeof s !== 'string') throw new Refus(400, `Nom de fichier invalide : ${f}`);
    if (f === 'video.json') { let J; try { J = JSON.parse(s); } catch { /* dit plus bas */ } if (!Array.isArray(J?.chapitres)) throw new Refus(400, 'video.json est illisible.'); }
    const cible = path.join(D, f), la = fs.existsSync(cible) ? empreinte(fs.readFileSync(cible, 'utf8')) : undefined;
    if (!force && la !== empreintes[f]) ailleurs.push(f);
  }
  if (ailleurs.length) throw new Refus(409, `${ailleurs.join(', ')} : ce fichier a changé sur le disque depuis son ouverture.`, { ailleurs });
  for (const [f, s] of L) pose(path.join(D, f), s);
  return { empreintes: Object.fromEntries(L.map(([f, s]) => [f, empreinte(s)])) };
}
/** Un outil du dépôt, dans son propre processus : sa faute n'arrête pas le serveur. */
async function outil(...a) {
  try { return (await lance(process.execPath, a, { cwd: ROOT, timeout: 180e3, maxBuffer: 8e6 })).stdout.trim(); }
  catch (e) { throw new Refus(422, /(?:^|\n)(?:\w*Error): (.+)/.exec(e.stderr ?? '')?.[1] ?? (e.killed ? 'L’opération a duré trop longtemps.' : 'L’opération a échoué.')); }
}

export default async function lecons(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  try {
    if (!['127.0.0.1', '::1', '::ffff:127.0.0.1'].includes(req.socket.remoteAddress)) throw new Refus(403, 'Les leçons ne se modifient que depuis cet ordinateur.');
    if (!await verifyAdminRequest(req)) throw new Refus(401, 'Session administrateur requise.');
    const { id, prise, action } = req.query;
    if (!id) { if (req.method !== 'GET') throw new Refus(405, 'Méthode non autorisée.'); res.status(200).json({ ok: true, lecons: liste() }); return; }
    const D = dossier(id);
    if (prise !== undefined) {
      if (!PRISE.test(prise)) throw new Refus(400, 'Nom de prise invalide.');
      if (!fs.existsSync(D)) throw new Refus(404, 'Cette leçon n’existe pas.');
      const f = path.join(prises(id), `${prise}.wav`);
      if (req.method === 'PUT') { const o = await corps(req); if (o.toString('latin1', 0, 4) !== 'RIFF') throw new Refus(400, 'Le son doit être un fichier wav.'); pose(f, o); res.status(200).json({ ok: true }); }
      else if (req.method === 'DELETE') { fs.rmSync(f, { force: true }); res.status(200).json({ ok: true }); }
      else if (req.method === 'GET') { if (!fs.existsSync(f)) throw new Refus(404, 'Cette prise n’existe pas.'); res.setHeader('Content-Type', 'audio/wav'); res.send(fs.readFileSync(f)); }
      else throw new Refus(405, 'Méthode non autorisée.');
      return;
    }
    if (req.method === 'GET') { res.status(200).json({ ok: true, ...lis(id) }); return; }
    if (req.method === 'PUT') { res.status(200).json({ ok: true, ...ecris(id, await json(req)) }); return; }
    if (req.method !== 'POST') throw new Refus(405, 'Méthode non autorisée.');
    if (!fs.existsSync(D)) throw new Refus(404, 'Cette leçon n’existe pas.');
    if (action === 'voix') { const dit = await outil('scripts/voix.mjs', 'monte', id); res.status(200).json({ ok: true, dit, ...lis(id) }); return; }
    if (action === 'page') {
      await outil('scripts/video-page.mjs', id);
      res.setHeader('Content-Type', 'text/html; charset=utf-8');
      res.send(fs.readFileSync(path.join(ROOT, `dist/video-${id}.html`)));
      return;
    }
    throw new Refus(400, 'Action inconnue.');
  } catch (e) {
    if (!(e instanceof Refus)) console.error('[lecons]', e);
    if (!res.headersSent) res.status(e.code && e instanceof Refus ? e.code : 500).json({ ok: false, error: e instanceof Refus ? e.message : 'Erreur du serveur local.', ...e.plus });
  }
}
