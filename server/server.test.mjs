import assert from 'node:assert/strict';
import test from 'node:test';
import { createMathixServer, getMimeType, resolveStaticPath } from './server.mjs';

test('getMimeType maps core Mathix asset extensions', () => {
  assert.equal(getMimeType('engines/mathix_app.wasm'), 'application/wasm');
  assert.equal(getMimeType('assets/min/app.min.css'), 'text/css; charset=utf-8');
  assert.equal(getMimeType('assets/min/host.min.js'), 'application/javascript; charset=utf-8');
  assert.equal(getMimeType('public/data/manifest.json'), 'application/json; charset=utf-8');
  assert.equal(getMimeType('vendor/katex/fonts/KaTeX_Main-Regular.woff2'), 'font/woff2');
});

test('resolveStaticPath blocks traversal and server internals', () => {
  assert.equal(resolveStaticPath('/../package.json'), null);
  assert.equal(resolveStaticPath('/.env.example'), null);
  assert.equal(resolveStaticPath('/server/server.mjs'), null);
  assert.equal(resolveStaticPath('/api/_auth.js'), null);
  assert.equal(resolveStaticPath('/engines/rust/Cargo.toml'), null);
  assert.ok(resolveStaticPath('/index.html')?.endsWith('/index.html'));
  assert.ok(resolveStaticPath('/admin/')?.endsWith('/admin/index.html'));
  assert.ok(resolveStaticPath('/vendor/katex/katex.min.js')?.endsWith('/katex.min.js'));
  assert.ok(resolveStaticPath('/public/data/manifest.json')?.endsWith('/public/data/manifest.json'));
});

test('HTTP server serves student app, admin console, KaTeX, WASM, and API endpoints', async () => {
  const server = createMathixServer();
  await new Promise((resolve) => server.listen(0, '127.0.0.1', resolve));
  const { port } = server.address();
  const base = `http://127.0.0.1:${port}`;

  try {
    const home = await fetch(`${base}/`);
    assert.equal(home.status, 200);
    assert.match(home.headers.get('content-type') || '', /text\/html/);
    const homeHtml = await home.text();
    assert.match(homeHtml, /Math en pratique/);

    const adminRedirect = await fetch(`${base}/admin`, { redirect: 'manual' });
    assert.equal(adminRedirect.status, 301);
    assert.equal(adminRedirect.headers.get('location'), '/admin/');

    const admin = await fetch(`${base}/admin/`);
    assert.equal(admin.status, 200);
    assert.match(await admin.text(), /Administration/);

    const katexJs = await fetch(`${base}/vendor/katex/katex.min.js`);
    assert.equal(katexJs.status, 200);
    assert.match(katexJs.headers.get('content-type') || '', /javascript/);

    const wasm = await fetch(`${base}/engines/mathix_app.wasm`, { method: 'HEAD' });
    assert.equal(wasm.status, 200);
    assert.equal(wasm.headers.get('content-type'), 'application/wasm');

    const health = await fetch(`${base}/api/health`);
    assert.equal(health.status, 200);
    const healthJson = await health.json();
    assert.equal(healthJson.ok, true);
    assert.equal(healthJson.backend, 'node+firestore');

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
  } finally {
    await new Promise((resolve) => server.close(resolve));
  }
});
