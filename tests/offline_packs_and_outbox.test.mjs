import assert from 'node:assert/strict';
import fs from 'node:fs';
import path from 'node:path';
import test from 'node:test';

import {
  createOpId,
  prepareSyncBatch,
  dedupeEvents,
  isOwnerMatch,
  isPackReady,
  isValidOpId,
  recoverOutboxEntry,
  restoreFailedBatch,
} from '../assets/js/outbox-logic.js';
import { buildOfflinePacks } from '../scripts/offline-packs.mjs';

test('createOpId produces valid idempotency tokens', () => {
  const id = createOpId(1700000000000, 0.42);
  assert.ok(isValidOpId(id), `expected valid opId, got ${id}`);
  assert.equal(isValidOpId('bad id!'), false);
});

test('isOwnerMatch enforces shared-tablet isolation', () => {
  assert.equal(isOwnerMatch('uid_alice', 'uid_alice'), true);
  assert.equal(isOwnerMatch('uid_alice', 'uid_bob'), false);
  assert.equal(isOwnerMatch('uid_alice', ''), false);
  assert.equal(isOwnerMatch('', 'st-0123456789abcdef'), true);
  assert.equal(isOwnerMatch('', 'uid_bob'), false);
});

test('recoverOutboxEntry folds interrupted inFlight underneath newer pending writes', () => {
  const saved = {
    ownerId: 'uid_alice',
    namespaces: { quiz: { q1: 'new' } },
    events: [{ at: 2, type: 'quiz', message: 'm2' }],
    inFlight: {
      opId: 'op_old_123456',
      namespaces: { quiz: { q1: 'old' }, progress: { ch1: 1 } },
      events: [
        { at: 1, type: 'progress', message: 'm1' },
        { at: 2, type: 'quiz', message: 'm2' },
      ],
    },
  };

  const res = recoverOutboxEntry(saved, 'uid_alice');
  assert.equal(res.allowed, true);
  assert.equal(res.isolated, false);
  assert.equal(res.recoveredInFlight, true);
  assert.deepEqual(res.namespaces, { quiz: { q1: 'new' }, progress: { ch1: 1 } });
  assert.equal(res.events.length, 2);

  const blocked = recoverOutboxEntry(saved, 'uid_bob');
  assert.equal(blocked.allowed, false);
  assert.equal(blocked.isolated, true);
  assert.deepEqual(blocked.namespaces, {});
});

test('restoreFailedBatch preserves newer in-memory writes and dedupes events', () => {
  const pendingNs = new Map([['quiz', { score: 9 }]]);
  const pendingEv = [{ at: 2, type: 'quiz', message: 'later' }];
  restoreFailedBatch(
    pendingNs,
    pendingEv,
    { quiz: { score: 5 }, notes: { n1: 'hi' } },
    [{ at: 1, type: 'note', message: 'earlier' }, { at: 2, type: 'quiz', message: 'later' }],
  );
  assert.deepEqual(pendingNs.get('quiz'), { score: 9 });
  assert.deepEqual(pendingNs.get('notes'), { n1: 'hi' });
  assert.equal(pendingEv.length, 2);
});

test('dedupeEvents caps queue size at limit', () => {
  const many = Array.from({ length: 30 }, (_, i) => ({ at: i, type: 'ev', message: `m${i}` }));
  assert.equal(dedupeEvents(many, [], 20).length, 20);
});

test('isPackReady rejects incomplete, downloading, and quota entries', () => {
  assert.equal(isPackReady({ status: 'ready', files: 20, missing: [] }), true);
  assert.equal(isPackReady({ status: 'incomplete', files: 19, missing: ['/x.json'] }), false);
  assert.equal(isPackReady({ status: 'downloading', files: 5, total: 20 }), false);
  assert.equal(isPackReady({ status: 'quota', files: 5, missing: ['/x.json'] }), false);
  assert.equal(isPackReady({ files: 12, missing: ['/y.json'] }), false);
  assert.equal(isPackReady({ files: 12 }), true);
});

test('offline-packs.json covers all 4 classes with existing files', () => {
  const root = process.cwd();
  const packs = JSON.parse(fs.readFileSync(path.join(root, 'public/data/offline-packs.json'), 'utf8'));
  const manifest = JSON.parse(fs.readFileSync(path.join(root, 'public/data/manifest.json'), 'utf8'));
  assert.equal(packs.schemaVersion, 1);
  assert.ok(packs.version && packs.version.length >= 8);
  for (const cls of manifest.classes) {
    const p = packs.classes[cls.id];
    assert.ok(p, `missing pack for ${cls.id}`);
    assert.ok(p.requiredFiles.length > 0, `empty pack for ${cls.id}`);
    assert.ok(p.totalBytes > 0, `zero bytes for ${cls.id}`);
    for (const u of p.requiredFiles) {
      assert.ok(fs.existsSync(path.join(root, u.replace(/^\//, ''))), `missing file ${u}`);
    }
  }
});

test('scripts/offline-packs.mjs exports buildOfflinePacks and builds valid packs', () => {
  assert.equal(typeof buildOfflinePacks, 'function');
  const tmpOut = path.join(process.cwd(), 'public/data/.offline-packs.test.tmp.json');
  try {
    const res = buildOfflinePacks({ outFile: tmpOut, quiet: true });
    assert.ok(res && res.payload && res.version);
    assert.ok(Object.keys(res.classes).length >= 4);
    assert.ok(fs.existsSync(tmpOut));
  } finally {
    if (fs.existsSync(tmpOut)) fs.unlinkSync(tmpOut);
  }
});

test('Rejeu hors ligne : même compte et même charge conservent opId et sincePub', () => {
  const ns = { profile: { firstName: 'Amina' } };
  const events = [{ message: 'Quiz' }];
  const first = prepareSyncBatch('owner', ns, events, 7);
  const persisted = JSON.parse(JSON.stringify(first));
  assert.deepEqual(prepareSyncBatch('owner', ns, events, 10, persisted), first);
  for (const next of [
    prepareSyncBatch('other', ns, events, 10, persisted),
    prepareSyncBatch('owner', {}, events, 10, persisted),
    prepareSyncBatch('owner', ns, [], 10, persisted),
  ]) {
    assert.notEqual(next.opId, first.opId);
    assert.equal(next.sincePub, 10);
  }
});
