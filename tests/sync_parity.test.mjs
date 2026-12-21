import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { mergeProgress, mergeOverrides } from '../api/_crdt.js';

const fixtures = JSON.parse(readFileSync(new URL('./fixtures/sync.json', import.meta.url)));

function merge(input) {
  const { namespace, local, remote } = input;
  return input.op === 'merge-overrides'
    ? mergeOverrides(local, remote, input)
    : mergeProgress(namespace, local, remote);
}

for (const { name, input, expected } of fixtures) {
  test('Contrat Node et WASM · ' + name, () => {
    const original = structuredClone(input);
    assert.deepEqual(merge(input), expected, 'Node');
    assert.deepEqual(input, original, 'entrées intactes');
    const replay = { ...input, local: expected, remote: expected };
    assert.deepEqual(merge(replay), expected, 'rejeu Node');
  });
}

test('Les 20 tentatives les plus récentes restent distinctes entre quiz', () => {
  const history = Array.from({ length: 24 }, (_, i) => ({ at: Math.floor(i/2), quizId: String(i%2), pct: 50 }));
  const input = { op: 'merge-progress', namespace: 'progress-quiz', local: {}, remote: { c: { history } } };
  const result = merge(input);
  assert.equal(result.c.history.length, 20);
  assert.deepEqual(result.c.history.map(({ at, quizId }) => [at, quizId]),
    history.slice(-20).map(({ at, quizId }) => [at, quizId]));
});
