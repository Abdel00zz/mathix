// Comptes élèves sur Firestore, avec un faux serveur : rien n'est perdu quand deux élèves
// s'inscrivent ensemble, et une panne ne fait jamais croire qu'un compte n'existe pas.
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import test from 'node:test';

const { privateKey } = crypto.generateKeyPairSync('rsa', { modulusLength: 2048 });
process.env.FIREBASE_CLIENT_EMAIL = 'test@example.com';
process.env.FIREBASE_PRIVATE_KEY = privateKey.export({ type: 'pkcs8', format: 'pem' });

const docs = new Map();
let down = null;
globalThis.fetch = async (input, init = {}) => {
  const url = new URL(input);
  const reply = (status, body) => new Response(JSON.stringify(body), { status });
  if (url.hostname !== 'firestore.googleapis.com') return reply(200, { access_token: 'x', expires_in: 3600 });
  const path = url.pathname.split('/documents')[1].slice(1);
  if (down?.(path, init.method)) return reply(503, { error: 'panne' });
  await new Promise((r) => setTimeout(r, 2));
  if (url.pathname.includes(':')) return reply(200, []);
  if (init.method === 'DELETE') return docs.delete(path), reply(200, {});
  if (init.method !== 'PATCH') return docs.has(path) ? reply(200, { name: path, fields: docs.get(path) }) : reply(404, {});
  if (url.searchParams.get('currentDocument.exists') === 'false' && docs.has(path)) {
    return reply(409, { error: { status: 'ALREADY_EXISTS' } });
  }
  const { fields = {} } = JSON.parse(init.body);
  const mask = url.searchParams.getAll('updateMask.fieldPaths');
  if (!mask.length) docs.set(path, fields);
  else {
    const next = structuredClone(docs.get(path) || {});
    for (const f of mask) {
      const [, map, key] = f.match(/^(\w+)\.`(.+)`$/) || [];
      if (map) delete next[map]?.mapValue.fields[key];
      else if (fields[f]) next[f] = fields[f];
      else delete next[f];
    }
    docs.set(path, next);
  }
  return reply(200, { name: path, fields: docs.get(path) });
};

const { toFirestoreFields } = await import('../api/_firebase.js');
const auth = await import('../api/_auth.js');
const store = await import('../api/_store.js');
const signup = (phone, firstName) =>
  auth.registerStudentPhone(auth.readPhone(phone), { firstName, lastName: 'Test', password: 'algebre7' });

test('vingt inscriptions simultanées : vingt comptes', async () => {
  const phones = Array.from({ length: 20 }, (_, i) => `06${String(10000000 + i)}`);
  const made = await Promise.all(phones.map((p, i) => signup(p, `Élève${i}`)));
  assert.ok(made.every((r) => r.ok && r.created));
  for (const p of phones) assert.equal((await auth.authenticateStudentPhone(auth.readPhone(p), 'algebre7')).ok, true, p);
});

test('un compte de l’ancien stockage entre, puis passe dans son document', async () => {
  const hash = auth.hashPasscode('ancien-code');
  const phone = '+212677777777';
  const account = { studentId: store.studentIdOfPhone(phone), phone, firstName: 'Ancien', lastName: 'Compte', classId: '', ...hash, createdAt: 1, updatedAt: 1 };
  docs.set('platform_admin/state', { ...docs.get('platform_admin/state'), ...toFirestoreFields({ studentAccounts: { [phone]: account } }) });
  const num = auth.readPhone('0677777777');
  assert.equal((await auth.lookupStudentPhone(num)).exists, true);
  assert.equal((await auth.authenticateStudentPhone(num, 'ancien-code')).ok, true);
  assert.equal((await auth.registerStudentPhone(num, { firstName: 'Un', lastName: 'Autre', password: 'pris-1234' })).code, 'exists');

  assert.equal((await store.adminSetStudentPassword({ accountId: account.studentId, newPassword: 'nouveau-1', hashFn: auth.hashPasscode })).ok, true);
  assert.ok(docs.has(`student_accounts/${account.studentId}`));
  assert.equal((await auth.authenticateStudentPhone(num, 'ancien-code')).code, 'password-wrong');
  assert.equal((await auth.authenticateStudentPhone(num, 'nouveau-1')).ok, true);

  assert.equal((await store.adminDeleteUser({ accountId: account.studentId })).ok, true);
  assert.equal((await auth.lookupStudentPhone(num)).exists, false);
});

test('une panne se voit : ni compte inventé, ni dossier effacé', async () => {
  down = (path) => path.startsWith('student_accounts/') || path === 'platform_admin/state';
  await assert.rejects(auth.lookupStudentPhone(auth.readPhone('0610000000')));
  await assert.rejects(signup('0688888888', 'Panne'));
  down = null;
  assert.equal((await auth.lookupStudentPhone(auth.readPhone('0688888888'))).exists, false);

  const made = await signup('0699999999', 'Salma');
  const phoneUser = { ...made.user, name: made.user.displayName };
  const quiz = { 'progress-quiz': { c: { answeredPct: 90 } } };
  await store.mergeStudentSync(made.user.uid, quiz, [], { phoneUser });
  down = (path, method) => path.startsWith('students/') && method !== 'PATCH';
  await assert.rejects(store.mergeStudentSync(made.user.uid, { profile: {} }, [], { phoneUser }));
  down = null;
  const after = await store.mergeStudentSync(made.user.uid, {}, [], { phoneUser });
  assert.equal(after.student['progress-quiz'].c.answeredPct, 90);
});

test('la session se prolonge, et s’arrête si le mot de passe change', async () => {
  const made = await signup('0644444444', 'Yassine');
  const req = { headers: { cookie: `mathix_student_session=${made.token}` } };
  assert.equal((await auth.resumeStudentSession(req)).issued, null);
  const real = Date.now;
  try {
    Date.now = () => real() + 2 * 86400000;
    assert.ok((await auth.resumeStudentSession(req)).issued.token);
    await store.adminSetStudentPassword({ accountId: made.user.uid, newPassword: 'nouveau-2', hashFn: auth.hashPasscode });
    assert.equal((await auth.resumeStudentSession(req)).user, null);
  } finally {
    Date.now = real;
  }
});
