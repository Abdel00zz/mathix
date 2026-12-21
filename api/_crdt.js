import { run } from './_json-engine.js';

export const ADMIN_WRITE_NS = new Set(['users', 'overrides', 'config', 'history']);
export const STUDENT_NS = new Set([
  'progress-core',
  'progress-quiz',
  'progress-exercises',
  'progress-revision',
  'profile',
]);

export const VALID_NS = new Set([...ADMIN_WRITE_NS, ...STUDENT_NS]);
const FORBIDDEN_KEYS = new Set(['__proto__', 'constructor', 'prototype']);
const KEY_RE = /^[a-zA-Z0-9_.:/-]{1,160}$/;
const STUDENT_ID_RE = /^[a-zA-Z0-9_-]{3,48}$/;

export function isPlainObject(v) {
  return Boolean(v) && typeof v === 'object' && !Array.isArray(v);
}

export function isValidKey(key) {
  return typeof key === 'string' && KEY_RE.test(key) && !FORBIDDEN_KEYS.has(key);
}

export function isValidStudentId(id) {
  return typeof id === 'string' && STUDENT_ID_RE.test(id) && !FORBIDDEN_KEYS.has(id);
}

export function sanitizeStr(val, maxLen = 200) {
  if (typeof val !== 'string') return '';
  return Array.from(val.replace(/[\u0000-\u001f\u007f]/g, '').trim()).slice(0, maxLen).join('');
}

export function canonicalStringify(v) {
  if (Array.isArray(v)) return `[${v.map(canonicalStringify).join(',')}]`;
  if (isPlainObject(v)) {
    return `{${Object.keys(v).sort().map((k) => `${JSON.stringify(k)}:${canonicalStringify(v[k])}`).join(',')}}`;
  }
  return JSON.stringify(v);
}

export const syncEngine = 'rust-wasm';

export function mergeProgress(namespace, local, remote) {
  if (!STUDENT_NS.has(namespace)) return isPlainObject(remote) ? remote : {};
  return run({ op: 'merge-progress', namespace, local, remote }).merged;
}

export function mergeOverrides(local, remote, { now = Date.now(), pruneTombstones = true } = {}) {
  return run({ op: 'merge-overrides', local, remote, now, pruneTombstones }).merged;
}

export function mergeSignals(local, remote) {
  return run({ op: 'merge-signals', local, remote }).merged;
}

export function summarizeStudent(studentId, record) {
  return run({ op: 'summarize-student', studentId, record }).summary;
}
