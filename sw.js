const CACHE_NAME = 'mx-shell-20261206';
const SHELL_ASSETS = [
  '/',
  '/index.html',
  '/manifest.webmanifest?v=20261206',
  '/icone.png?v=20261206',
  '/public/icon-192.png?v=20261206',
  '/public/apple-touch-icon.png?v=20261206',
  '/public/icon-maskable-512.png?v=20261206',
];

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches
      .open(CACHE_NAME)
      .then((cache) => cache.addAll(SHELL_ASSETS).catch(() => {}))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches
      .keys()
      .then((keys) =>
        Promise.all(
          keys
            .filter((k) => k.startsWith('mx-shell-') && k !== CACHE_NAME)
            .map((k) => caches.delete(k))
        )
      )
      .then(() => self.clients.claim())
  );
});

self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET') return;
  const url = new URL(request.url);
  if (url.origin !== self.location.origin) return;
  if (url.pathname.startsWith('/api/') || url.pathname.startsWith('/admin')) return;

  // Network-first with cache fallback so updates are immediate and offline still works
  event.respondWith(
    fetch(request)
      .then((res) => {
        if (res.ok && (url.pathname.endsWith('.png') || url.pathname.endsWith('.webmanifest'))) {
          const clone = res.clone();
          caches.open(CACHE_NAME).then((cache) => cache.put(request, clone)).catch(() => {});
        }
        return res;
      })
      .catch(() => caches.match(request))
  );
});

self.addEventListener('message', (event) => {
  const msg = event.data || {};
  if (msg.type === 'PACK_STATUS' && event.source) {
    event.source.postMessage({ type: 'PACK_STATUS', state: {} });
  }
});
