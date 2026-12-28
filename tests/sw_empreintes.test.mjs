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
  const pleine = (r) => new URL(typeof r === 'string' ? r : r.url, ORIGINE).href;
  const boite = () => {
    const m = new Map(), cles = (r, o) => (o?.ignoreSearch ? [...m.keys()].filter((k) => cle(k) === cle(r)) : m.has(pleine(r)) ? [pleine(r)] : []);
    return { m, match: async (r, o) => m.get(cles(r, o)[0])?.clone(), put: async (r, x) => { m.set(pleine(r), x); }, keys: async (r, o) => cles(r, o).map((url) => ({ url })), delete: async (r) => m.delete(pleine(r)) };
  };
  const caches = {
    open: async (n) => boites.get(n) ?? boites.set(n, boite()).get(n),
    match: async (r, o) => { for (const b of boites.values()) { const x = await b.match(r, o); if (x) return x; } return undefined; },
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
  const gardes = (p) => [...boites.values()].flatMap((b) => [...b.m.keys()]).filter((k) => cle(k) === p).map((k) => k.slice(ORIGINE.length));
  return { ctx, etat, lire, compte, gardes, neuve: () => vm.runInContext('empreintes.clear()', ctx) };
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

test('un moteur demandé avec sa version ne vient jamais d’une version précédente', async () => {
  const W = '/vendor/mathix-tikz/manim_engine.wasm', site = { [W]: 'moteur 1' }, m = monde(site), v = () => `${W}?v=${empreinte(site[W])}`;
  assert.equal(await m.lire(v()), 'moteur 1');
  assert.deepEqual(await m.compte(() => m.lire(v())), [], 'la bonne version est gardée');
  const ancienne = v();
  site[W] = 'moteur 2';
  assert.equal(await m.lire(v()), 'moteur 2', 'en ligne : la nouvelle');
  assert.deepEqual(m.gardes(W), [v()], 'et l’ancienne ne prend plus de place');
  m.etat.enLigne = false;
  assert.equal(await m.lire(ancienne), 'moteur 2', 'hors ligne : ce que l’on a');
});

test('un moteur venu dans le pack de la classe sert sans réseau et sans second téléchargement', async () => {
  const W = '/vendor/mathix-tikz/manim_engine.wasm', site = { [W]: 'moteur 1' }, m = monde(site);
  await m.ctx.garde(await m.ctx.caches.open('mathix-packs-v2'), W, new TextEncoder().encode('moteur 1'), 'application/wasm');
  assert.deepEqual(await m.compte(async () => assert.equal(await m.lire(`${W}?v=${empreinte('moteur 1')}`), 'moteur 1')), []);
  site[W] = 'moteur 2';
  assert.equal(await m.lire(`${W}?v=${empreinte('moteur 2')}`), 'moteur 2', 'le pack n’a pas encore suivi : le réseau');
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
