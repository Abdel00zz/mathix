// /api/lecons écrit dans public/lecons : cet ordinateur seulement, l'administrateur seulement, jamais hors du dossier, jamais par-dessus le travail d'un autre.
import test from 'node:test';
import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { Readable } from 'node:stream';

const R = mkdtempSync(join(tmpdir(), 'lecons-')), L = join(R, 'public/lecons'), code = randomUUID();
Object.assign(process.env, { MATHIX_ROOT: R, AUTH_SECRET: randomUUID(), ADMIN_PASSCODE_HASH: createHash('sha256').update(code).digest('hex'), FIREBASE_PROJECT_ID: ' ' });
for (const k of ['KV_REST_API_URL', 'UPSTASH_REDIS_REST_URL', 'FIREBASE_CLIENT_EMAIL']) delete process.env[k];
mkdirSync(join(L, 'un-essai'), { recursive: true });
const video = JSON.stringify({ titre: 'Un essai', sous: 'Pour voir', chapitres: [{ scene: 'a' }] });
writeFileSync(join(L, 'un-essai/video.json'), video); writeFileSync(join(L, 'un-essai/a.py'), 'x = 1\n'); writeFileSync(join(L, 'un-essai/notes.txt'), 'à moi');
writeFileSync(join(R, 'secret.py'), 'secret');
test.after(() => rmSync(R, { recursive: true, force: true }));

const { default: lecons } = await import('./lecons.mjs'), { authenticateAdminPasscode } = await import('../api/_auth.js');
const entree = await authenticateAdminPasscode(code), jeton = typeof entree === 'string' ? entree : entree.token;
assert.ok(jeton);
async function demande(method, query, corps, { ici = '127.0.0.1', session = jeton } = {}) {
  const o = corps === undefined ? [] : [Buffer.isBuffer(corps) ? corps : Buffer.from(typeof corps === 'string' ? corps : JSON.stringify(corps))];
  const req = Object.assign(Readable.from(o), { method, query, headers: session ? { authorization: `Bearer ${session}` } : {}, socket: { remoteAddress: ici } });
  const r = { etat: 200, entetes: {} }, res = { headersSent: false, setHeader: (k, v) => { r.entetes[k] = v; }, status(n) { r.etat = n; return this; }, json(x) { r.corps = x; this.headersSent = true; }, send(x) { r.corps = x; this.headersSent = true; } };
  await lecons(req, res); return r;
}
const empreintes = async () => (await demande('GET', { id: 'un-essai' })).corps.empreintes;

test('une autre machine et un visiteur sans session sont refusés, même pour lire', async () => {
  assert.equal((await demande('GET', {}, undefined, { ici: '192.168.1.20' })).etat, 403);
  for (const session of ['', 'faux', jeton.slice(0, -2) + 'zz']) for (const m of ['GET', 'PUT', 'POST']) assert.equal((await demande(m, { id: 'un-essai' }, {}, { session })).etat, 401, `${m} ${session}`);
  assert.equal(readFileSync(join(L, 'un-essai/a.py'), 'utf8'), 'x = 1\n');
});
test('la liste et la lecture rendent la leçon, sans les fichiers étrangers', async () => {
  assert.deepEqual((await demande('GET', {})).corps.lecons, [{ id: 'un-essai', titre: 'Un essai', sous: 'Pour voir', chapitres: 1, voix: false }]);
  const { corps } = await demande('GET', { id: 'un-essai' });
  assert.deepEqual(Object.keys(corps.fichiers).sort(), ['a.py', 'video.json']);
  assert.equal((await demande('GET', { id: 'absente' })).etat, 404);
});
test('aucun nom ne sort du dossier des leçons', async () => {
  for (const id of ['..', '../..', 'un-essai/..', '/etc', 'Un-Essai', '.', 'a'.repeat(61), 'un--essai', 'un-essai\0']) for (const m of ['GET', 'PUT', 'POST']) assert.equal((await demande(m, { id }, { fichiers: {} })).etat, 400, `${m} ${JSON.stringify(id)}`);
  for (const f of ['../a.py', '../../secret.py', '/tmp/a.py', 'a.sh', '.a.py', 'a.py/../../b.py', 'notes.txt', 'video.json.py\n']) assert.equal((await demande('PUT', { id: 'un-essai' }, { fichiers: { [f]: 'x' }, force: true })).etat, 400, f);
  for (const prise of ['../../secret', 'a', '0123456789abcdeg', '0123456789abcdef0']) for (const m of ['GET', 'PUT', 'DELETE']) assert.equal((await demande(m, { id: 'un-essai', prise }, 'RIFF')).etat, 400, prise);
  assert.equal(readFileSync(join(R, 'secret.py'), 'utf8'), 'secret');
  assert.deepEqual(readdirSync(join(L, 'un-essai')).sort(), ['a.py', 'notes.txt', 'video.json']);
});
test('un fichier changé ailleurs n’est pas écrasé, et rien n’est écrit à moitié', async () => {
  const lu = await empreintes();
  writeFileSync(join(L, 'un-essai/a.py'), 'x = 2\n'); // une autre personne
  const r = await demande('PUT', { id: 'un-essai' }, { fichiers: { 'b.py': 'y = 1\n', 'a.py': 'x = 3\n' }, empreintes: lu });
  assert.equal(r.etat, 409); assert.deepEqual(r.corps.ailleurs, ['a.py']);
  assert.equal(readFileSync(join(L, 'un-essai/a.py'), 'utf8'), 'x = 2\n'); assert.ok(!existsSync(join(L, 'un-essai/b.py')));
  const q = await demande('PUT', { id: 'un-essai' }, { fichiers: { 'a.py': 'x = 3\n' }, empreintes: await empreintes() });
  assert.equal(q.etat, 200); assert.equal(readFileSync(join(L, 'un-essai/a.py'), 'utf8'), 'x = 3\n'); assert.deepEqual(q.corps.empreintes, { 'a.py': (await empreintes())['a.py'] });
});
test('un envoi illisible est refusé avec un message, et laisse la leçon intacte', async () => {
  for (const c of ['{', '', '[]', '{"fichiers":3}', { fichiers: { 'video.json': '{' } }, { fichiers: { 'video.json': '{}' } }, { fichiers: { 'a.py': 5 } }]) { const r = await demande('PUT', { id: 'un-essai' }, c); assert.equal(r.etat, 400, JSON.stringify(c)); assert.ok(r.corps.error); }
  assert.equal(readFileSync(join(L, 'un-essai/video.json'), 'utf8'), video);
  assert.equal((await demande('PUT', { id: 'un-essai' }, { neuve: true, fichiers: { 'video.json': video } })).etat, 409);
  assert.equal((await demande('PUT', { id: 'pas-encore' }, { fichiers: { 'video.json': video } })).etat, 404);
  assert.equal((await demande('PUT', { id: 'pas-encore' }, { neuve: true, fichiers: { 'video.json': video } })).etat, 200);
  for (const [m, q, n] of [['DELETE', { id: 'un-essai' }, 405], ['POST', {}, 405], ['POST', { id: 'un-essai', action: 'rm' }, 400]]) assert.equal((await demande(m, q)).etat, n);
});
test('une prise de voix se pose, se relit et se retire', async () => {
  const prise = '0123456789abcdef', son = Buffer.from('RIFF0000WAVE'), q = { id: 'un-essai', prise };
  assert.equal((await demande('GET', q)).etat, 404);
  assert.equal((await demande('PUT', q, Buffer.from('pas un son'))).etat, 400);
  assert.equal((await demande('PUT', q, son)).etat, 200);
  const r = await demande('GET', q); assert.equal(r.entetes['Content-Type'], 'audio/wav'); assert.deepEqual(r.corps, son);
  assert.deepEqual((await demande('GET', { id: 'un-essai' })).corps.prises, [prise]);
  assert.equal((await demande('PUT', q, Buffer.alloc(24 * 1024 * 1024 + 1))).etat, 413);
  assert.equal((await demande('DELETE', q)).etat, 200); assert.equal((await demande('GET', q)).etat, 404);
});
