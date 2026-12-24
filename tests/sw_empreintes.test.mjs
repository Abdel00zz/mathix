// Le service worker ne redemande que les fichiers dont l'empreinte a changé.
import test from 'node:test';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import fs from 'node:fs';
import vm from 'node:vm';

const src = fs.readFileSync(new URL('../sw.js', import.meta.url), 'utf8');
const ORIGINE = 'https://example.test';
const empreinte = (t) => crypto.createHash('sha256').update(t).digest('hex').slice(0, 10);

/** Un service worker, son cache et un petit site dont on compte les demandes. */
function monde(site) {
  const boites = new Map(), demandes = [], ecoute = {};
  const cle = (r) => new URL(typeof r === 'string' ? r : r.url, ORIGINE).pathname;
  const boite = () => { const m = new Map(); return { m, match: async (r) => m.get(cle(r))?.clone(), put: async (r, x) => { m.set(cle(r), x); } }; };
  const caches = {
    open: async (n) => boites.get(n) ?? boites.set(n, boite()).get(n),
    match: async (r) => { for (const b of boites.values()) { const x = await b.match(r); if (x) return x; } return undefined; },
  };
  const etat = { enLigne: true };
  const fetch = async (r) => {
    const p = cle(r);
    demandes.push(p);
    if (!etat.enLigne) throw new TypeError('hors ligne');
    const t = p === '/public/data/empreintes/c.json' ? JSON.stringify(Object.fromEntries(Object.entries(site).map(([u, x]) => [u, empreinte(x)]))) : site[p];
    return new Response(t ?? 'absent', { status: t === undefined ? 404 : 200, headers: { 'content-type': p.endsWith('.json') ? 'application/json' : 'text/plain' } });
  };
  const ctx = {
    self: { addEventListener: (n, f) => { ecoute[n] = f; }, registration: { scope: `${ORIGINE}/` }, location: { origin: ORIGINE, hostname: 'example.test' }, clients: { matchAll: async () => [] } },
    URL, console, caches, fetch, Response, TextDecoder, Uint8Array, crypto: globalThis.crypto, Date,
  };
  vm.createContext(ctx);
  vm.runInContext(src, ctx);
  const lire = async (p) => {
    let rep; const suites = [];
    ecoute.fetch({ request: { method: 'GET', url: ORIGINE + p, mode: 'cors', cache: 'default' }, respondWith: (x) => { rep = x; }, waitUntil: (x) => suites.push(x) });
    const t = await (await rep).text();
    await Promise.all(suites);
    return t;
  };
  const compte = async (f) => { demandes.length = 0; await f(); return [...demandes]; };
  return { ctx, etat, lire, compte, neuve: () => vm.runInContext('empreintes.clear()', ctx) };
}

test('un fichier inchangé vient du téléphone, un fichier modifié du réseau', async () => {
  const site = { '/public/data/c/a.json': '{"n":1}' }, m = monde(site);
  assert.deepEqual(await m.compte(() => m.lire('/public/data/c/a.json')), ['/public/data/c/a.json'], 'jamais vu : le réseau, sans attendre la liste');
  await m.neuve();
  assert.deepEqual(await m.compte(async () => assert.equal(await m.lire('/public/data/c/a.json'), '{"n":1}')), ['/public/data/empreintes/c.json']);
  assert.deepEqual(await m.compte(() => m.lire('/public/data/c/a.json')), [], 'ensuite, plus rien');
  site['/public/data/c/a.json'] = '{"n":2}';
  await m.neuve();
  assert.deepEqual(await m.compte(async () => assert.equal(await m.lire('/public/data/c/a.json'), '{"n":2}')), ['/public/data/empreintes/c.json', '/public/data/c/a.json']);
  m.etat.enLigne = false;
  await m.neuve();
  assert.equal(await m.lire('/public/data/c/a.json'), '{"n":2}', 'hors ligne : la dernière copie');
});

test('mettre à jour une classe ne recharge que ce qui a changé, figures comprises', async () => {
  const pack = (v) => JSON.stringify({ version: v, commonFiles: [], classes: { c: { version: v, requiredFiles: ['/public/data/c/a.json', '/public/data/c/b.json', '/public/data/c/figures/f.tikz'] } } });
  const site = { '/public/data/offline-packs.json': pack('1'), '/public/data/c/a.json': '{"n":1}', '/public/data/c/b.json': '{"n":1}', '/public/data/c/figures/f.tikz': '\\draw (0,0) -- (1,1);' }, m = monde(site);
  assert.equal((await m.ctx.cacheClassPack('c')).status, 'ready');
  Object.assign(site, { '/public/data/offline-packs.json': pack('2'), '/public/data/c/b.json': '{"n":2}' });
  const vus = await m.compte(async () => { const r = await m.ctx.cacheClassPack('c'); assert.deepEqual([r.status, r.files], ['ready', 3]); });
  assert.deepEqual(vus.filter((u) => u.startsWith('/public/data/c/')), ['/public/data/c/b.json']);
  m.etat.enLigne = false;
  await m.neuve();
  assert.match(await m.lire('/public/data/c/figures/f.tikz'), /draw/);
});
