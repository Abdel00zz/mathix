import assert from 'node:assert/strict';
import { createHash, randomUUID } from 'node:crypto';
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { pathToFileURL } from 'node:url';
import { once } from 'node:events';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';
import { chromium } from 'playwright-core';

if (!isMainThread) {
  globalThis.fetch = () => { throw Error('Accès externe interdit en préproduction locale'); };
  const { createMathixServer } = await import(workerData);
  const server = createMathixServer();
  server.listen(0, '127.0.0.1', () => parentPort.postMessage(server.address().port));
} else {
  const root = mkdtempSync(join(tmpdir(), 'mathix-preview-'));
  let browser;
  try {
    cpSync('dist', root, { recursive: true });
    for (const path of ['api', 'vercel.json', 'server/server.mjs']) cpSync(path, join(root, path), { recursive: true });
    writeFileSync(join(root, 'package.json'), '{"type":"module"}');
    browser = await chromium.launch({
      channel: process.env.MATHIX_BROWSER || 'msedge',
      headless: true,
      args: ['--proxy-server=http://127.0.0.1:1', '--proxy-bypass-list=127.0.0.1'],
    });
    let snapshot;
    for (const restart of [false, true]) {
      const pass = randomUUID();
      const worker = new Worker(new URL(import.meta.url), {
        workerData: pathToFileURL(join(root, 'server/server.mjs')).href,
        env: {
          FIREBASE_PROJECT_ID: ' ', AUTH_SECRET: randomUUID(),
          ADMIN_PASSCODE_HASH: createHash('sha256').update(pass).digest('hex'),
        },
      });
      try {
        const [port] = await once(worker, 'message');
        const base = 'http://127.0.0.1:' + port;
        if (restart) await restoreSnapshot(base, pass, snapshot);
        else snapshot = await scenario(browser, base, pass, root);
      } finally {
        await worker.terminate();
      }
    }
  } finally {
    await browser?.close();
    rmSync(root, { recursive: true, force: true });
  }
}

async function scenario(browser, base, pass, root) {
  const context = await browser.newContext({ baseURL: base, locale: 'fr-FR' });
  context.setDefaultTimeout(15000);
  await context.route('**/*', route => new URL(route.request().url()).origin === base
    ? route.continue() : route.abort());
  const student = await context.newPage();
  const studio = await browser.newContext({ baseURL: base, locale: 'fr-FR' });
  studio.setDefaultTimeout(15000);
  await studio.route('**/*', route => new URL(route.request().url()).origin === base
    ? route.continue() : route.abort());
  const admin = await studio.newPage();
  const errors = [];
  for (const p of [student, admin]) p.on('pageerror', e => errors.push(e.message));
  const health = await (await context.request.get('/api/health')).json();
  assert.equal(health.syncEngine, 'rust-wasm');
  assert.equal(health.persistence, 'memory');
  assert.equal(health.remoteEngine, false);
  console.log('rust-wasm', '· stockage éphémère');
  await Promise.all([student.goto('/'), admin.goto('/admin/')]);
  const act = (p, key) => p.locator('[data-action="' + key + '"]:visible').first();
  const field = (p, name) => p.locator('[name="' + name + '"]:visible');
  await field(admin, 'pass').fill(pass);
  const auth = admin.waitForResponse(r => r.url().includes('/api/auth') && r.request().method() === 'POST');
  await field(admin, 'pass').press('Enter');
  assert.equal((await auth).status(), 200);
  const refresh = admin.waitForResponse(r => r.url().includes('/api/auth') && r.request().postDataJSON()?.action === 'refresh');
  await act(admin, 'admin-refresh-session').click();
  const { token } = await (await refresh).json();
  assert.ok(token, 'renouvellement de la session Studio');
  const headers = {authorization: 'Bearer ' + token};
  const setup = await studio.request.post('/api/sync', { headers, data: { scope: 'admin', namespaces: {config: { freeMode: true }} } });
  assert.equal(setup.status(), 200);
  await student.getByText('Créer un compte', { exact: true }).click();
  const account = { firstName: 'Inès', lastName: 'Test', phone: '0600000000', password: randomUUID() };
  for (const [key, value] of Object.entries(account)) await field(student, key).fill(value);
  await field(student, 'password').press('Enter');
  await admin.locator('[data-tab="studio"]').first().click();
  const path = 'data/1ere-bac-sc-math/rotation/quiz/rotation_quiz.json';
  await admin.goto('/admin/#/studio?path=' + encodeURIComponent(path));
  await student.getByText('1ère Bac Sciences Mathématiques', {exact:true}).first().click();
  const marker = 'Question de démonstration Mathix ';
  await act(admin, 'studio-quiz-prompt').waitFor();
  await admin.locator('[data-m="json"]').click();
  const editor = act(admin, 'studio-json-input');
  const doc = JSON.parse(await editor.inputValue());
  doc.questions = doc.questions.slice(0, 2);
  doc.questions[0].prompt = marker;
  doc.questions[1].prompt = 'Seconde question de démonstration';
  await editor.fill(JSON.stringify(doc));
  await editor.blur();
  await admin.locator('[data-m="render"]').click();
  await admin.getByText(marker, {exact:false}).first().waitFor();
  const published = admin.waitForResponse(r => r.url().includes('/api/sync') && r.request().method() === 'POST' && r.request().postData()?.includes(marker));
  await act(admin, 'studio-publish').click();
  assert.equal((await published).status(), 200);
  await student.getByText('La rotation dans le plan',{exact:true}).first().click();
  await student.locator('a[href*="/revision/rotation/"]:visible').first().click();
  await student.waitForFunction(() => navigator.serviceWorker.controller !== null);
  await student.locator('[data-xp-go="a"]:visible').first().click();
  await student.reload();
  await student.goto('/#/eleve/1ere-bac-sc-math/quiz/rotation/' + path);
  await student.getByText(marker, {exact:false}).first().waitFor();
  const read = async () => (await context.request.get('/api/sync?scope=student')).json();
  const before = await read();
  assert.equal(before.authenticated, true);
  assert.equal(JSON.parse(before.overrides[path].json).questions.length, 2);
  console.log('rust-wasm', '· compte élève, fiche Express, publication et lecture du quiz');
  await context.setOffline(true);
  await act(student, 'quiz-pick').click();
  await act(student, 'quiz-submit').click();
  const pending = async () => {
    const db = await new Promise((resolve, reject) => {
      const req = indexedDB.open('mathix-offline');
      req.onsuccess = () => resolve(req.result);
      req.onerror = () => reject(req.error);
    });
    try {
      return await new Promise((resolve, reject) => {
        const req = db.transaction('outbox').objectStore('outbox').get('student');
        req.onsuccess = () => resolve(req.result);
        req.onerror = () => reject(req.error);
      });
    } finally { db.close(); }
  };
  const wait = async (condition, message) => {
    for (let i = 0; i < 60; i++) {
      if (await condition()) return;
      await new Promise(resolve => setTimeout(resolve, 200));
    }
    throw Error(message);
  };
  await wait(async () => JSON.stringify((await student.evaluate(pending))?.namespaces || {}).includes('answeredPct'), 'file hors ligne');
  const queued = await student.evaluate(pending);
  assert.equal(queued.ownerId, before.uid);
  const key = '1ere-bac-sc-math::rotation';
  const progress = data => data.student?.['progress-quiz']?.[key];
  assert.equal(queued.namespaces['progress-quiz'][key].answeredPct, 50);
  assert.equal(progress(await read())?.answeredPct || 0, 0);
  const page = await student.reload();
  assert.ok(page.fromServiceWorker());
  assert.equal(await student.evaluate(() => navigator.onLine), false);
  await student.getByText(doc.questions[1].prompt, {exact:false}).first().waitFor();
  assert.equal((await student.evaluate(pending)).ownerId, before.uid);
  await context.setOffline(false);
  await wait(async () => progress(await read())?.answeredPct === 50, 'synchronisation après rechargement');
  await wait(async () => !(await student.evaluate(pending)), 'vidage de la file');
  console.log('rust-wasm', '· reprise hors ligne, IndexedDB et synchronisation à 50 %');

  // Perdre uniquement la réponse du serveur après validation de la tentative.
  let lost;
  await student.route('**/api/sync', async route => {
    const body = route.request().postDataJSON();
    if (!lost && body?.namespaces?.['progress-quiz']?.[key]?.history?.length) {
      const response = await route.fetch();
      lost = await response.json();
      return route.abort();
    }
    return route.continue();
  });
  await act(student, 'quiz-pick').click();
  await act(student, 'quiz-submit').click();
  await act(student, 'quiz-next').click();
  await wait(async () => lost && (await student.evaluate(pending))?.retry?.opId === lost.opId, 'accusé perdu');
  await context.setOffline(true);
  const replay = student.waitForResponse(r => r.url().endsWith('/api/sync') && r.request().postDataJSON()?.opId === lost.opId);
  await context.setOffline(false);
  assert.deepEqual(await (await replay).json(), lost);
  await wait(async () => !(await student.evaluate(pending)), 'file après rejeu');
  const final = await read();
  assert.equal(final.stRev, lost.stRev);
  assert.equal(progress(final).history.length, 1);
  assert.equal(progress(final).history[0].pct, 100);
  const detail = await (await studio.request.get('/api/sync?scope=admin&action=student-detail&studentId=' + before.uid, {headers})).json();
  assert.equal(detail.summary.quizAttempts, 1);
  assert.equal(detail.summary.chapters.find(c => c.key === key).quizBest, 100);
  // Changer seulement la version du service worker dans la copie éphémère.
  const script = join(root, 'sw.js');
  const version = randomUUID();
  writeFileSync(script, readFileSync(script, 'utf8').replace(/const SW_VERSION = '[^']+';/,
    "const SW_VERSION = '" + version + "';"));
  const update = await student.evaluate(async () => {
    const reg = await navigator.serviceWorker.ready;
    return new Promise((resolve, reject) => {
      const timeout = setTimeout(() => reject(Error('Activation PWA trop longue')), 20000);
      navigator.serviceWorker.addEventListener('controllerchange', () => {
        const channel = new MessageChannel();
        channel.port1.onmessage = ({ data }) => {
          clearTimeout(timeout);
          resolve(data);
        };
        navigator.serviceWorker.controller.postMessage({ type: 'UPDATE_PREPARE' }, [channel.port2]);
      }, { once: true });
      reg.update().catch(reject);
    });
  });
  assert.equal(update.version, version);
  assert.equal(update.ready, true);
  assert.deepEqual(progress(await read()), progress(final));
  console.log('rust-wasm', '· nouveau service worker activé et ressources préparées');
  const logout = await context.request.delete('/api/auth?scope=student');
  assert.equal(logout.status(), 200);
  assert.equal((await read()).authenticated, false);
  const login = await context.request.post('/api/auth', { data: { scope: 'student', action: 'login',
    phone: account.phone, password: account.password } });
  assert.equal(login.status(), 200);
  const restored = await read();
  assert.equal(restored.uid, before.uid);
  assert.deepEqual(progress(restored), progress(final));
  assert.deepEqual(errors, []);
  console.log('rust-wasm', '· quiz terminé, réponse perdue, rejeu unique et suivi Studio');
  await studio.close();
  await context.close();
  return { quiz: final.student['progress-quiz'], overrides: final.overrides };
}

// Chaque serveur dispose de sa propre RAM. Transférer uniquement les contenus
// et les résultats du scénario précédent, jamais les sessions ni les comptes.
async function restoreSnapshot(base, pass, snapshot) {
  async function request(path, body, token) {
    const response = await fetch(base + '/api/' + path, {
      method: body ? 'POST' : 'GET',
      headers: { 'content-type': 'application/json', ...(token ? { authorization: 'Bearer ' + token } : {}) },
      body: body && JSON.stringify(body),
      redirect: 'error',
    });
    assert.equal(response.status, 200, path);
    return response.json();
  }
  assert.equal((await request('health')).syncEngine, 'rust-wasm');
  const { token } = await request('auth', { passcode: pass });
  await request('sync', { scope: 'admin', namespaces: { overrides: snapshot.overrides } }, token);
  const studentId = 'st-0123456789abcdef';
  const body = { scope: 'student', studentId, opId: 'op_lot4_restore', namespaces: { 'progress-quiz': snapshot.quiz } };
  const first = await request('sync', body);
  assert.deepEqual(await request('sync', body), first);
  const saved = await request('sync?scope=student&studentId=' + studentId);
  assert.deepEqual(saved.student['progress-quiz'], snapshot.quiz);
  assert.deepEqual(saved.overrides, snapshot.overrides);
  assert.equal(saved.stRev, 1);
  console.log('rust-wasm', '· redémarrage et reprise de la publication et des résultats après réimportation HTTP');
}
