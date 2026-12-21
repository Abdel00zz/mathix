import test from 'node:test';
import assert from 'node:assert/strict';
import fs from 'node:fs';
import vm from 'node:vm';

// Charge sw.js dans un bac à sable : seules les fonctions pures nous intéressent ici.
const src = fs.readFileSync(new URL('../sw.js', import.meta.url), 'utf8');
const ctx = {
  self: { addEventListener() {}, registration: { scope: 'https://example.test/' }, location: { origin: 'https://example.test' } },
  URL,
  console,
};
vm.createContext(ctx);
vm.runInContext(src, ctx);
const { pickNudge } = ctx;

const H = 3600 * 1000;
const NOW = Date.UTC(2026, 10, 3, 17, 0);
const AT_17H = 17 * 60;

const plan = (over = {}) => ({
  enabled: true,
  window: 'apres',
  generatedAt: NOW - 2 * 24 * H,
  visitAt: NOW - 2 * 24 * H,
  lastStudyAt: NOW - 2 * 24 * H,
  candidates: [
    { id: 'sheet:a', kind: 'sheet', title: 'Ta fiche', body: '…', url: '#/a', notBefore: NOW - H, priority: 70, cooldownH: 48 },
    { id: 'next:b', kind: 'next', title: 'Prochaine étape', body: '…', url: '#/b', notBefore: NOW - H, priority: 50, cooldownH: 72 },
    { id: 'due:c', kind: 'due', title: 'Révision', body: '…', url: '#/c', notBefore: NOW + 3 * 24 * H, priority: 85, cooldownH: 72 },
  ],
  ...over,
});

test('nudge: picks the most useful ripe reminder in the chosen time window', () => {
  const r = pickNudge(plan(), {}, NOW, AT_17H);
  assert.equal(r.cand.id, 'sheet:a');
  // Le rappel de révision espacée n'est pas encore mûr : il attend son échéance.
  const later = pickNudge(plan(), {}, NOW + 3 * 24 * H, AT_17H);
  assert.equal(later.cand.id, 'due:c');
});

test('nudge: silent outside the window, when disabled, or right after studying', () => {
  assert.equal(pickNudge(plan(), {}, NOW, 23 * 60), null);
  assert.equal(pickNudge(plan(), {}, NOW, 7 * 60), null);
  assert.ok(pickNudge(plan({ window: 'matin' }), {}, NOW, 7 * 60));
  assert.equal(pickNudge(plan({ enabled: false }), {}, NOW, AT_17H), null);
  assert.equal(pickNudge(plan({ lastStudyAt: NOW - 3 * H }), {}, NOW, AT_17H), null);
  assert.equal(pickNudge(plan({ visitAt: NOW - 5 * H }), {}, NOW, AT_17H), null);
  assert.equal(pickNudge(plan({ generatedAt: NOW - 40 * 24 * H }), {}, NOW, AT_17H), null);
});

test('nudge: at most one a day, then spaced out when ignored, paused after five', () => {
  const p = plan({ visitAt: NOW - 5 * 24 * H, lastStudyAt: NOW - 5 * 24 * H });
  assert.equal(pickNudge(p, { lastShownAt: NOW - 10 * H, ignored: 1 }, NOW, AT_17H), null);
  // Deux rappels ignorés : l'intervalle passe à 80 h.
  assert.equal(pickNudge(p, { lastShownAt: NOW - 50 * H, ignored: 2 }, NOW, AT_17H), null);
  assert.ok(pickNudge(p, { lastShownAt: NOW - 81 * H, ignored: 2 }, NOW, AT_17H));
  const old = plan({ generatedAt: NOW - 26 * 24 * H, visitAt: NOW - 26 * 24 * H, lastStudyAt: NOW - 26 * 24 * H });
  assert.equal(pickNudge(old, { lastShownAt: NOW - 8 * 24 * H, ignored: 5 }, NOW, AT_17H), null);
  assert.ok(pickNudge(old, { lastShownAt: NOW - 8 * 24 * H, ignored: 4 }, NOW, AT_17H));
  // Une visite après le dernier rappel remet le compteur à zéro.
  const back = pickNudge(plan({ visitAt: NOW - 20 * H, lastStudyAt: NOW - 20 * H }), { lastShownAt: NOW - 21 * H, ignored: 4 }, NOW, AT_17H);
  assert.equal(back.ignored, 0);
});

test('nudge: respects cooldowns, snooze and varies the message', () => {
  const p = plan();
  const r = pickNudge(p, { shown: { 'sheet:a': NOW - 30 * H }, lastShownAt: NOW - 30 * H, lastId: 'sheet:a', ignored: 0 }, NOW, AT_17H);
  assert.equal(r.cand.id, 'next:b');
  assert.equal(pickNudge(p, { snoozeUntil: NOW + H }, NOW, AT_17H), null);
});

test('nudge: concurrent checks dispatch once and the next check respects the daily limit', async () => {
  const records = new Map([['https://example.test/__mx/nudge-plan.json', plan()]]);
  const notifications = [];
  const cache = {
    match: async k => records.has(k) ? Response.json(records.get(k)) : undefined,
    put: async (k, r) => records.set(k, await r.json()),
  };
  const env = {
    URL, Response, console, caches: { open: async () => cache },
    Date: class extends Date {
      constructor() { super(NOW); }
      getHours() { return 17; }
      getMinutes() { return 0; }
    },
    self: {
      addEventListener() {},
      registration: { scope: 'https://example.test/', showNotification: async title => notifications.push(title) },
      clients: { matchAll: async () => [] },
    },
  };
  vm.runInNewContext(src, env);
  await Promise.all([env.checkAndDispatchNudge(), env.checkAndDispatchNudge()]);
  assert.deepEqual(notifications, ['Ta fiche']);
  assert.equal((await env.checkAndDispatchNudge()).reason, 'already-sent-today');
});
