import test from 'node:test';
import assert from 'node:assert/strict';
import { mergeOverrides, isOverrideTombstone, OVERRIDE_TOMBSTONE_TTL_MS } from '../api/_crdt.js';

const rec = (json, at) => ({ json, title: 't', publishedAt: at, validated: true });

test('overrides: two admins publishing different files never overwrite each other', () => {
  const a = { 'data/a.json': rec('{"v":1}', 10), 'data/c.json': rec('{"c":1}', 30) };
  const b = { 'data/b.json': rec('{"v":2}', 20), 'data/c.json': rec('{"c":2}', 40) };
  const now = 1000;
  const ab = mergeOverrides(a, b, { now });
  const ba = mergeOverrides(b, a, { now });
  assert.deepEqual(ab, ba);
  assert.deepEqual(mergeOverrides(ab, ab, { now }), ab);
  assert.ok(ab['data/a.json'] && ab['data/b.json']);
  assert.equal(ab['data/c.json'].publishedAt, 40);
});

test('overrides: tombstone beats an older stale publication, newer republication beats tombstone', () => {
  const server = { 'data/a.json': { deleted: true, publishedAt: 200 } };
  const stale = { 'data/a.json': rec('{"v":1}', 100) };
  const merged = mergeOverrides(server, stale, { now: 300 });
  assert.ok(isOverrideTombstone(merged['data/a.json']));
  const newer = mergeOverrides(merged, { 'data/a.json': rec('{"v":3}', 400) }, { now: 500 });
  assert.ok(!isOverrideTombstone(newer['data/a.json']));
});

test('overrides: equal timestamps resolve deterministically (tombstone first)', () => {
  const live = { 'data/a.json': rec('{"v":1}', 100) };
  const dead = { 'data/a.json': { deleted: true, publishedAt: 100 } };
  assert.ok(isOverrideTombstone(mergeOverrides(live, dead, { now: 101 })['data/a.json']));
  assert.ok(isOverrideTombstone(mergeOverrides(dead, live, { now: 101 })['data/a.json']));
});

test('overrides: old tombstones are pruned, prototype keys rejected', () => {
  const now = OVERRIDE_TOMBSTONE_TTL_MS + 10_000;
  const out = mergeOverrides({ 'data/old.json': { deleted: true, publishedAt: 1 } }, JSON.parse('{"__proto__":{"x":1}}'), { now });
  assert.deepEqual(Object.keys(out), []);
  assert.equal({}.x, undefined);
});
