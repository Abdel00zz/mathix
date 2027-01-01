import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';
import { canApply, isOutdated, isWorkRoute } from '../assets/js/app-update.js';

const home = { ready: true, held: false, engaged: false, hash: '#/eleve/2eme-bac-sc-ex', hidden: false, hiddenMs: 0, idleMs: 60_000 };

test('update: applies on a resting screen once idle, or in the background', () => {
  assert.equal(canApply(home), true);
  assert.equal(canApply({ ...home, hash: '#/eleve/2eme-bac-sc-ex?tab=examens' }), true);
  for (const hash of ['#/classes', '#/2eme-bac-sc-ex', '#/2eme-bac-sc-ex/examens', '#/2eme-bac-sc-ex/concours']) {
    assert.equal(canApply({ ...home, hash }), true, hash);
  }
  assert.equal(canApply({ ...home, idleMs: 500 }), false);
  assert.equal(canApply({ ...home, hidden: true, idleMs: 0, hiddenMs: 10_000 }), true);
  assert.equal(canApply({ ...home, hidden: true, hiddenMs: 1000 }), false);
});

test('update: never interrupts work, login, typing or a pending sign-in', () => {
  for (const hash of [
    '#/connexion',
    '#/eleve/c/quiz/limites/data/q.json',
    '#/eleve/c/exercices/limites?ex=a',
    '#/eleve/c/examen/data/c/examen/nat_2020.json',
    '#/eleve/c/revision/limites/data/r.json',
    '#/eleve/c/concours/ensa?mode=annales',
    '#/c/limites/fiche',
    '#/c/limites/lecon',
    '#/c/limites/quiz-2',
    '#/c/limites/exercices/3',
    '#/c/examens/2023-normale?theme=suites',
    '#/c/problemes/base-douze',
    '#/c/olympiades/2024',
    '#/c/concours/ensa/simulation/2024',
  ]) {
    assert.equal(isWorkRoute(hash), true, hash);
    assert.equal(canApply({ ...home, hash, hidden: true, hiddenMs: 1e7 }), false, hash);
  }
  assert.equal(canApply({ ...home, engaged: true }), false);
  assert.equal(canApply({ ...home, held: true }), false);
  assert.equal(canApply({ ...home, ready: false }), false);
});

test('update: a page already running the active files is not outdated', () => {
  const shell = ['a.css?v=2', 'b.js?v=2', 'c.wasm?v=2'];
  assert.equal(isOutdated(['a.css?v=2', 'b.js?v=2'], shell), false);
  assert.equal(isOutdated(['a.css?v=1', 'b.js?v=2'], shell), true);
  assert.equal(isOutdated([], shell), false);
  assert.equal(isOutdated(['a.css?v=1'], undefined), false);
});

/* Service Worker dans un bac à sable, avec un cache en mémoire. */
function loadSW(files) {
  const on = {};
  const store = new Map(files);
  const cache = { match: async (u) => (store.has(u) ? new Response(store.get(u)) : undefined), put: async () => {} };
  const ctx = {
    self: { addEventListener: (t, f) => (on[t] = f), registration: { scope: 'https://x.test/' }, location: { origin: 'https://x.test' } },
    caches: { open: async () => cache, match: cache.match, keys: async () => [], delete: async () => true },
    fetch: async () => new Response('réseau'),
    URL, Response, console, setTimeout, clearTimeout,
  };
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(new URL('../sw.js', import.meta.url), 'utf8'), ctx);
  const ask = async (type) => {
    let reply;
    const waits = [];
    on.message({ data: { type }, ports: [{ postMessage: (m) => (reply = m) }], waitUntil: (p) => waits.push(p) });
    await Promise.all(waits);
    return reply;
  };
  const navigate = async () => {
    let res;
    on.fetch({
      request: { method: 'GET', mode: 'navigate', url: 'https://x.test/', headers: new Headers() },
      preloadResponse: Promise.resolve(undefined), waitUntil() {}, respondWith: (p) => (res = p),
    });
    return (await res).text();
  };
  return { ask, navigate };
}

test('update: the service worker swaps from cache only when the new version is complete', async () => {
  const { assets } = await loadSW([]).ask('UPDATE_STATUS');
  assert.ok(assets.length >= 3);
  const index = ['https://x.test/index.html', assets.join('\n')];
  const all = [index, ...assets.map((a) => [`https://x.test/${a}`, 'ok'])];

  const full = loadSW(all);
  assert.equal((await full.ask('UPDATE_PREPARE')).ready, true);
  assert.equal(await full.navigate(), assets.join('\n'), 'first navigation: cached page');
  assert.equal(await full.navigate(), 'réseau', 'then network first again');

  const partial = loadSW(all.slice(0, -1));
  assert.equal((await partial.ask('UPDATE_PREPARE')).ready, false);
  assert.equal(await partial.navigate(), 'réseau');
});

test('update: refuses a stale cached index even with all new assets', async () => {
  const { assets } = await loadSW([]).ask('UPDATE_STATUS');
  const sw = loadSW([['https://x.test/index.html', 'ancienne version'], ...assets.map(a => ['https://x.test/' + a, 'ok'])]);
  assert.equal((await sw.ask('UPDATE_PREPARE')).ready, false);
  assert.equal(await sw.navigate(), 'réseau');
});
