import assert from 'node:assert/strict';
import test from 'node:test';
import { createHash, randomUUID } from 'node:crypto';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { createInterface } from 'node:readline';
import { readFileSync } from 'node:fs';

async function startRust(t, binary) {
  const child = spawn(binary, [], {
    env: { ...process.env, HOST: '127.0.0.1', PORT: '0', MATHIX_EPHEMERAL: '1', MATHIX_ROOT: process.cwd() },
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  t.after(async () => {
    if (child.exitCode === null && child.signalCode === null) {
      child.kill();
      await once(child, 'exit');
    }
  });
  const lines = createInterface({ input: child.stdout });
  const [line] = await Promise.race([
    once(lines, 'line', { signal: AbortSignal.timeout(15000) }),
    once(child, 'exit').then(() => { throw new Error('Arrêt du serveur Rust au démarrage'); }),
  ]);
  const base = line.match(/http:\/\/127\.0\.0\.1:\d+$/)?.[0];
  assert.ok(base, line);
  return base;
}

// Contrat HTTP partagé. Sans URL explicite, lancer Node sans services externes.
test('HTTP élève, administration, ressources, API et cache', async (t) => {
  let base = process.env.MATHIX_TEST_BASE_URL?.replace(/\/$/, '');
  const passcode = randomUUID();
  if (!base) {
    process.env.AUTH_SECRET = randomUUID();
    process.env.ADMIN_PASSCODE_HASH = createHash('sha256').update(passcode).digest('hex');
    process.env.FIREBASE_PROJECT_ID = ' ';
    for (const key of ['KV_REST_API_URL', 'UPSTASH_REDIS_REST_URL', 'FIREBASE_CLIENT_EMAIL']) delete process.env[key];
    if (process.env.MATHIX_TEST_RUST) base = await startRust(t, process.env.MATHIX_TEST_RUST);
  }
  if (!base) {
    const { createMathixServer } = await import('./server.mjs');
    const server = createMathixServer();
    await new Promise((resolve, reject) => server.once('error', reject).listen(0, '127.0.0.1', resolve));
    t.after(() => new Promise(resolve => {
      server.close(resolve);
      server.closeAllConnections();
    }));
    base = `http://127.0.0.1:${server.address().port}`;
  }
  // Les deux serveurs locaux doivent produire le même tirage que le lecteur hors ligne.
  if (!process.env.MATHIX_TEST_BASE_URL) {
    const { brancherCoeur } = await import('../engines/tikz/src/coeur.js');
    const { calculLocal } = await import('../engines/tikz/src/statistiques.js');
    const wasm = readFileSync('engines/figure_engine.wasm');
    brancherCoeur(new WebAssembly.Instance(new WebAssembly.Module(wasm)).exports);
    const simule = (p) => fetch(base + '/api/figure-engine', {
      method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify(p),
    });
    const urne = { n: 6, k: 2, seuil: 4, mode: 'simultane', essais: 10007, graine: 42 };
    for (const mode of ['simultane', 'remise', 'successif']) {
      const p = { ...urne, mode };
      const res = await simule(p);
      assert.equal(res.status, 200);
      assert.deepEqual(await res.json(), { ...calculLocal(p), moteur: process.env.MATHIX_TEST_RUST ? 'rust' : 'wasm' });
    }
    for (const invalide of [{ k: 7 }, { mode: 'test' }, { essais: 250001 }, { autre: true }]) {
      assert.equal((await simule({ ...urne, ...invalide })).status, 400);
    }
    assert.equal((await simule({ ...urne, mode: 'x'.repeat(1100) })).status, 413);
  }
  for (const name of ['package.json', '.env.example', 'server/server.mjs', 'api/_auth.js', 'engines/rust/Cargo.toml']) {
    const response = await fetch(`${base}/${name}`, { method: 'HEAD' });
    assert.ok([403, 404].includes(response.status), name);
  }
  for (const [file, type] of [['assets/min/app.min.css', 'text/css'], ['assets/min/host.min.js', 'javascript'],
      ['public/data/manifest.json', 'application/json'], ['vendor/katex/fonts/KaTeX_Main-Regular.woff2', 'font/woff2']]) {
    const response = await fetch(`${base}/${file}`, { method: 'HEAD' });
    assert.equal(response.status, 200, file);
    assert.ok(response.headers.get('content-type').includes(type), file);
  }
  if (!process.env.MATHIX_TEST_BASE_URL) {
    await t.test('Contrats de synchronisation en mémoire', () => checkSync(base, passcode));
    await t.test('Comptes élèves : inscription, retour, session', () => checkAccounts(base, passcode));
    const config = JSON.parse(readFileSync(new URL('../vercel.json', import.meta.url), 'utf8'));
    for (const { source, destination, permanent } of config.redirects) {
      const prefix = source.split('(')[0];
      for (const ext of ['', '.html']) {
        const redirect = await fetch(base + prefix + ext, { method: 'HEAD', redirect: 'manual' });
        assert.equal(redirect.status, permanent ? 308 : 307, source);
        assert.equal(redirect.headers.get('location'), destination);
      }
      const target = await fetch(base + destination, { method: 'HEAD', redirect: 'manual' });
      assert.equal(target.status, 200, destination);
    }
  }

  const home = await fetch(`${base}/`);
  assert.equal(home.status, 200);
  assert.match(home.headers.get('content-type') || '', /text\/html/);
  const homeHtml = await home.text();
  assert.match(homeHtml, /Mathix/);

  const adminRedirect = await fetch(`${base}/admin`, { redirect: 'manual' });
  assert.equal(adminRedirect.status, 301);
  assert.equal(adminRedirect.headers.get('location'), '/admin/');

  const admin = await fetch(`${base}/admin/`);
  assert.equal(admin.status, 200);
  assert.match(await admin.text(), /Administration/);

  const katexJs = await fetch(`${base}/vendor/katex/katex.min.js`);
  assert.equal(katexJs.status, 200);
  assert.match(katexJs.headers.get('content-type') || '', /javascript/);

  const health = await fetch(`${base}/api/health`);
  assert.equal(health.status, 200);
  const healthJson = await health.json();
  assert.equal(healthJson.ok, true);
  assert.ok(['rust', 'node+firestore', 'vercel'].includes(healthJson.backend));
  if (!process.env.MATHIX_TEST_BASE_URL) {
    const native = Boolean(process.env.MATHIX_TEST_RUST);
    assert.equal(healthJson.remoteEngine, native);
    assert.equal(healthJson.syncEngine, native ? 'rust-native' : 'rust-wasm');
  }
  for (const name of ['mathix_app', 'mathix_admin']) {
    const wasm = await fetch(`${base}/engines/${name}.wasm`, { method: 'HEAD' });
    assert.equal(wasm.status, 200);
    assert.equal(wasm.headers.get('content-type'), 'application/wasm');
  }
  assert.equal((await fetch(base + '/fiches/')).status, 200);
  const slug = '/fiches/1ere-bac-sc-math/rotation/fiche-rotation-express';
  const [bare, html] = await Promise.all([slug, slug + '.html'].map(url => fetch(base + url)));
  assert.equal(bare.status, 200);
  assert.equal(html.status, 200);
  const digest = async response => createHash('sha256').update(await response.text()).digest('hex');
  assert.equal(await digest(bare), await digest(html));

  const auth = await fetch(`${base}/api/auth`);
  assert.equal(auth.status, 200);
  const authJson = await auth.json();
  assert.equal(authJson.ok, true);
  assert.equal(authJson.authenticated, false);

  const sync = await fetch(`${base}/api/sync?scope=student&since=0`);
  assert.equal(sync.status, 200);
  const syncJson = await sync.json();
  assert.equal(syncJson.ok, true);

  const icon = await fetch(`${base}/icone.png`);
  assert.equal(icon.status, 200);
  assert.equal(icon.headers.get('content-type'), 'image/png');

  const fav = await fetch(`${base}/favicon.ico`);
  assert.equal(fav.status, 200);
  assert.equal(fav.headers.get('content-type'), 'image/x-icon');

  const manifestRes = await fetch(`${base}/manifest.webmanifest`);
  assert.equal(manifestRes.status, 200);
  const manifest = await manifestRes.json();
  assert.ok(Array.isArray(manifest.icons) && manifest.icons.length >= 3);
  assert.ok(manifest.icons.some((i) => i.src.startsWith('/public/icon-512.png') && i.sizes === '512x512'));
  for (const ic of manifest.icons) {
    const r = await fetch(`${base}${ic.src}`);
    assert.equal(r.status, 200, `Manifest icon ${ic.src} must return 200`);
    assert.equal(r.headers.get('content-type'), 'image/png');
  }

  const swRes = await fetch(`${base}/sw.js`);
  assert.equal(swRes.status, 200);
  assert.match(swRes.headers.get('content-type') || '', /javascript/);
  assert.match(await swRes.text(), /const SW_VERSION = '[^']*';/, 'scripts/build.mjs versionne le SW via SW_VERSION');

  // Contenu éditorial : revalidé à chaque lecture, 304 tant que le fichier n'a pas changé.
  const data = await fetch(`${base}/public/data/manifest.json`);
  assert.equal(data.status, 200);
  assert.equal(data.headers.get('cache-control'), 'no-cache');
  const etag = data.headers.get('etag');
  assert.ok(etag);
  await data.arrayBuffer();
  const again = await fetch(`${base}/public/data/manifest.json`, { headers: { 'If-None-Match': etag } });
  assert.equal(again.status, 304);
});

// Exclusivement sur les serveurs éphémères démarrés ci-dessus.
async function checkSync(base, passcode) {
  const request = async (path, body, token, status = 200) => {
    const response = await fetch(base + '/api/' + path, {
      method: body ? 'POST' : 'GET',
      headers: { 'content-type': 'application/json', ...(token ? { authorization: 'Bearer ' + token } : {}) },
      body: body && JSON.stringify(body),
    });
    assert.equal(response.status, status, path);
    const data = await response.json();
    assert.equal(data.ok, status === 200);
    return data;
  };
  const { token } = await request('auth', { passcode });
  assert.ok(token);
  const journal = async () => (await request('events', null, token)).events;
  assert.ok(Array.isArray((await request('media', null, token)).files));
  const studentId = 'st-0123456789abcdef';
  const event = { id: 'event-fixture', type: 'quiz', at: 1234, message: 'Quiz de test' };
  const body = {
    scope: 'student', studentId, opId: 'op_lot2_000001',
    namespaces: {
      'progress-quiz': { c: { answeredPct: 50, history: [{ at: 1, score: 1, total: 2, pct: 50 }] } },
      'progress-exercises': { c: { exercises: { e: { evaluated: 'easy' } } } },
    },
    events: [event],
  };
  const [first, concurrent] = await Promise.all([request('sync', body), request('sync', body)]);
  assert.deepEqual(concurrent, first);
  assert.equal(first.opId, body.opId);
  assert.equal(first.stRev, 1);
  assert.equal(first.updated, 2);
  assert.deepEqual(first.student['progress-quiz'].c, {
    answeredPct: 50, isSubmitted: true, lastActiveAt: 0,
    history: [{ at: 1, score: 1, total: 2, pct: 50, durationSec: 0 }],
  });
  assert.deepEqual(first.student['progress-exercises'].c.exercises.e,
    { evaluated: 'easy', lastActiveAt: 0, correctionsViewed: false });
  const before = await request('health');
  const retry = await request('sync', { events: body.events, ...body });
  assert.deepEqual(retry, first);
  await request('sync', { ...body, reset: true }, null, 409);
  const after = await request('health');
  assert.equal(after.rev, before.rev);
  assert.equal(after.pubRev, before.pubRev);
  assert.equal((await journal()).filter(e => e.message === event.message).length, 1);
  const other = await request('sync', { ...body, studentId: 'st-fedcba9876543210', events: [] });
  assert.equal(other.student.uid, 'st-fedcba9876543210');
  const next = await request('sync', { ...body, opId: 'op_lot2_000002', events: [] });
  assert.equal(next.stRev, 2);
  assert.deepEqual(next.student['progress-quiz'], first.student['progress-quiz']);
  const read = await request('sync?scope=student&studentId=' + studentId);
  assert.equal(read.stRev, 2);
  const reset = { scope: 'student', studentId, reset: true, opId: 'op_reset_0001' };
  const cleared = await request('sync', reset);
  assert.equal(cleared.stRev, 3);
  assert.deepEqual(cleared.student['progress-quiz'], {});
  assert.deepEqual(await request('sync', reset), cleared);
  // Un appareil resté sur l'état d'avant ne défait pas la remise à zéro ; un nouvel appareil apporte son travail.
  const late = await request('sync', { ...body, opId: 'op_lot2_000003', events: [], resetAt: 0 });
  assert.deepEqual(late.student['progress-quiz'], {});
  const fresh = await request('sync', { ...body, opId: 'op_lot2_000004', events: [], resetAt: late.student.resetAt });
  assert.equal(fresh.student['progress-quiz'].c.answeredPct, 50);
  const admin = { scope: 'admin', opId: body.opId, namespaces: { config: { freeMode: true } },
    events: [{ type: 'admin', message: 'Publication de test' }] };
  const publication = await request('sync', admin, token);
  assert.equal(publication.opId, body.opId);
  assert.deepEqual(await request('sync', admin, token), publication);
  assert.equal((await journal()).filter(e => e.message === 'Publication de test').length, 1);
}

async function checkAccounts(base, passcode) {
  const ask = async (body, headers = {}) => {
    const res = await fetch(`${base}/api/auth`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', ...headers },
      body: JSON.stringify({ scope: 'student', ...body }),
    });
    return { status: res.status, cookie: res.headers.get('set-cookie') || '', ...(await res.json()) };
  };
  const phone = '06 11 22 33 44';
  const signup = { action: 'register', phone, firstName: 'Aya', lastName: 'Bennani', password: 'algebre7' };

  // Le numéro décide du chemin.
  assert.equal((await ask({ action: 'lookup', phone })).exists, false);
  assert.equal((await ask({ action: 'lookup', phone: '0611' })).code, 'phone-invalid');
  assert.equal((await ask({ action: 'login', phone, password: 'algebre7' })).code, 'no-account');
  assert.equal((await ask({ ...signup, password: 'abc' })).code, 'password-short');
  assert.equal((await ask({ ...signup, firstName: 'A' })).code, 'name-short');

  // Deux appuis simultanés : un seul compte, deux sessions valables.
  const [a, b] = await Promise.all([ask(signup), ask(signup)]);
  assert.deepEqual([a.status, b.status], [200, 200]);
  assert.equal(a.user.uid, b.user.uid);
  assert.equal([a, b].filter((r) => r.created).length, 1);
  assert.equal(a.user.displayName, 'Aya Bennani');
  assert.match(a.cookie, /HttpOnly/);
  assert.match(a.cookie, /Max-Age=155\d{5}/);

  // Le même numéro écrit autrement retrouve le même compte.
  const found = await ask({ action: 'lookup', phone: '+212 (0)6 11 22 33 44' });
  assert.equal(found.exists, true);
  assert.equal('firstName' in found || 'user' in found, false);
  assert.equal((await ask({ action: 'login', phone: '٠٦١١٢٢٣٣٤٤', password: 'algebre7' })).user.uid, a.user.uid);
  assert.equal((await ask({ ...signup, password: 'autre-code' })).code, 'exists');

  // La session du navigateur suffit pour reprendre et synchroniser.
  const cookie = a.cookie.split(';')[0];
  const session = await (await fetch(`${base}/api/auth?scope=student`, { headers: { cookie } })).json();
  assert.equal(session.user.uid, a.user.uid);
  const synced = await fetch(`${base}/api/sync`, {
    method: 'POST',
    headers: { 'content-type': 'application/json', cookie },
    body: JSON.stringify({ scope: 'student', studentId: 'st-0123456789abcdef', namespaces: { 'progress-quiz': { c: { answeredPct: 40 } } } }),
  });
  assert.equal((await synced.json()).student.uid, a.user.uid);

  // Un élève bloqué ne bloque pas son voisin de classe, à la même adresse.
  const other = { action: 'register', phone: '0655667788', firstName: 'Adam', lastName: 'Tazi', password: 'geometrie3' };
  assert.equal((await ask(other)).status, 200);
  let last;
  for (let i = 0; i < 6; i += 1) last = await ask({ action: 'login', phone, password: 'faux-code', lang: 'ar' });
  assert.equal(last.code, 'locked');
  assert.match(last.error, /[\u0600-\u06ff]/);
  assert.equal((await ask({ action: 'login', phone, password: 'algebre7' })).code, 'locked');
  assert.equal((await ask({ ...other, action: 'login' })).status, 200);

  // Un robot ne peut pas sonder les numéros ; se connecter reste possible.
  // Par paquets de 70 : macOS refuse au-delà de 128 connexions en attente, avant que le serveur les voie.
  const probes = [];
  for (let d = 0; d < 210; d += 70) probes.push(...await Promise.all(Array.from({ length: 70 }, (_, i) => ask({ action: 'lookup', phone: `06${20000000 + d + i}` }))));
  assert.ok(probes.some((r) => r.status === 200) && probes.some((r) => r.code === 'locked'));
  assert.equal((await ask({ ...other, action: 'login' })).status, 200);

  // Sortie : la session ne sert plus.
  await fetch(`${base}/api/auth?scope=student`, { method: 'DELETE', headers: { cookie } });
  const closed = await (await fetch(`${base}/api/auth?scope=student`, { headers: { cookie } })).json();
  assert.equal(closed.authenticated, false);

  // Mot de passe oublié : l'enseignant en pose un nouveau depuis l'administration.
  const { token } = await (await fetch(`${base}/api/auth`, {
    method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ passcode }),
  })).json();
  const changed = await fetch(`${base}/api/sync`, {
    method: 'POST',
    headers: { 'content-type': 'application/json', authorization: `Bearer ${token}` },
    body: JSON.stringify({ scope: 'admin', adminAction: 'user-set-password', accountId: '', phone: '655667788', newPassword: 'nouveau-code' }),
  });
  assert.equal(changed.status, 200, await changed.text());
  assert.equal((await ask({ ...other, action: 'login' })).code, 'password-wrong');
  assert.equal((await ask({ ...other, action: 'login', password: 'nouveau-code' })).status, 200);
}
