/**
 * sw.js — Service Worker offline-first haute disponibilité pour Mathix PWA.
 * Conçu pour fonctionner comme le noyau d'une application native Android :
 * - Démarrage instantané hors ligne (0ms cold start)
 * - Mises à jour silencieuses en arrière-plan sans interruption de session
 * - Nettoyage atomique des versions de cache obsolètes
 * - Isolation stricte /api/* et /admin/* (réseau pur)
 */
const CACHE_NAME = 'mathix-pwa-v101';

const CORE_ASSETS = [
  './',
  './index.html',
  './404.html',
  './manifest.webmanifest',
  './public/logo.png',
  './public/icon-192.png',
  './assets/min/app.min.css',
  './assets/min/host.min.js',
  './assets/min/fleck-worklet.js',
  './vendor/katex/katex.min.css',
  './vendor/katex/katex.min.js',
  './vendor/katex/fonts/KaTeX_Main-Regular.woff2',
  './vendor/katex/fonts/KaTeX_Math-Italic.woff2',
  './vendor/katex/fonts/KaTeX_Size1-Regular.woff2',
  './engines/mathix_app.wasm',
  './data/manifest.json',
];

function matchCached(req) {
  return caches.match(req).then((hit) => hit || caches.match(req, { ignoreSearch: true }));
}

self.addEventListener('install', (event) => {
  event.waitUntil(
    caches.open(CACHE_NAME)
      .then((cache) => cache.addAll(CORE_ASSETS).catch((err) => {
        console.warn('[Mathix SW] Pré-mise en cache partielle :', err);
      }))
      .then(() => self.skipWaiting())
  );
});

self.addEventListener('activate', (event) => {
  event.waitUntil(
    caches.keys()
      .then((keys) => Promise.all(
        keys.filter((key) => key !== CACHE_NAME).map((key) => caches.delete(key))
      ))
      .then(() => self.clients.claim())
      .then(async () => {
        const clients = await self.clients.matchAll({ type: 'window' });
        for (const client of clients) {
          client.postMessage({ type: 'SW_ACTIVATED', version: CACHE_NAME });
        }
      })
  );
});

self.addEventListener('fetch', (event) => {
  const req = event.request;
  if (req.method !== 'GET') return;

  const url = new URL(req.url);

  // Domaine externe : réseau normal
  if (url.origin !== self.location.origin) return;

  // Routes d'administration et API dynamique : toujours réseau pur
  if (url.pathname.startsWith('/api/') || url.pathname.startsWith('/admin')) {
    return;
  }

  // Navigation racine / sous-pages : Network-First avec mise à jour du shell et repli hors ligne fiable
  if (req.mode === 'navigate') {
    event.respondWith(
      fetch(req)
        .then((res) => {
          if (res && res.status === 200) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((c) => c.put('./index.html', clone)).catch(() => {});
          }
          return res;
        })
        .catch(() => caches.match('./index.html').then((r) => r || caches.match('./')))
    );
    return;
  }

  // Données pédagogiques JSON : Network-First avec cache automatique pour fonctionnement hors ligne
  if (url.pathname.endsWith('.json')) {
    event.respondWith(
      fetch(req)
        .then((res) => {
          if (res && res.status === 200) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((c) => c.put(req, clone)).catch(() => {});
          }
          return res;
        })
        .catch(() => matchCached(req).then((c) => c || new Response(null, { status: 503 })))
    );
    return;
  }

  // Bundles applicatifs (CSS/JS/WASM) : Network-First avec repli cache (tolérant ?v=...)
  if (url.pathname.startsWith('/assets/min/') || url.pathname.endsWith('.css') || url.pathname.endsWith('.js') || url.pathname.endsWith('.wasm')) {
    event.respondWith(
      fetch(req)
        .then((res) => {
          if (res && res.status === 200) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((c) => c.put(req, clone)).catch(() => {});
          }
          return res;
        })
        .catch(() => matchCached(req).then((c) => c || new Response(null, { status: 503 })))
    );
    return;
  }

  // Assets statiques immuables (Polices KaTeX, Icônes, Images) : Stale-While-Revalidate
  event.respondWith(
    matchCached(req).then((cached) => {
      const netFetch = fetch(req)
        .then((res) => {
          if (res && res.status === 200) {
            const clone = res.clone();
            caches.open(CACHE_NAME).then((c) => c.put(req, clone)).catch(() => {});
          }
          return res;
        })
        .catch(() => cached);

      return cached || netFetch;
    })
  );
});

// Écoute des ordres de maintenance silencieuse et notifications locales depuis l'application
self.addEventListener('message', (event) => {
  if (event.data?.action === 'skipWaiting') {
    self.skipWaiting();
    return;
  }
  if (event.data?.type === 'SHOW_NOTIFICATION') {
    const p = event.data.payload || {};
    const title = String(p.title || 'Mathix').slice(0, 120);
    const body = String(p.body || '').slice(0, 240);
    const url = String(p.url || './');
    const tag = String(p.tag || p.id || 'mathix-alert');
    event.waitUntil(
      self.registration.showNotification(title, {
        body,
        icon: './public/icon-192.png',
        badge: './public/icon-192.png',
        vibrate: [120, 40, 120],
        tag,
        renotify: true,
        data: { url },
      }).catch(() => {})
    );
  }
});

// Réception Web Push natif (Android Chrome / iOS Safari 16.4+ PWA / Desktop)
self.addEventListener('push', (event) => {
  let payload = { title: 'Mathix', body: 'Nouvelle mise à jour disponible.', url: './', tag: 'mathix-push' };
  if (event.data) {
    try {
      const parsed = event.data.json();
      if (parsed && typeof parsed === 'object') {
        payload = {
          title: String(parsed.title || 'Mathix').slice(0, 120),
          body: String(parsed.body || parsed.message || '').slice(0, 240),
          url: String(parsed.url || parsed.hash || './'),
          tag: String(parsed.tag || parsed.id || 'mathix-push'),
        };
      }
    } catch {
      const txt = event.data.text?.();
      if (txt) payload.body = String(txt).slice(0, 240);
    }
  }
  event.waitUntil(
    self.registration.showNotification(payload.title, {
      body: payload.body,
      icon: './public/icon-192.png',
      badge: './public/icon-192.png',
      vibrate: [120, 40, 120],
      tag: payload.tag,
      renotify: true,
      data: { url: payload.url },
    })
  );
});

// Ouverture directe de la PWA et navigation vers la cible au clic sur une notification téléphone
self.addEventListener('notificationclick', (event) => {
  event.notification.close();
  const rawTarget = String(event.notification?.data?.url || './').trim() || './';
  const hashOnly = rawTarget.startsWith('#') ? rawTarget : '';
  const targetUrl = new URL(hashOnly ? `./${hashOnly}` : rawTarget, self.location.origin).href;

  event.waitUntil(
    self.clients.matchAll({ type: 'window', includeUncontrolled: true }).then((windowClients) => {
      for (const client of windowClients) {
        if (client.url.startsWith(self.location.origin) && !client.url.includes('/admin')) {
          if (hashOnly) {
            client.postMessage({ type: 'OPEN_HASH', hash: hashOnly });
          } else if (typeof client.navigate === 'function' && client.url !== targetUrl) {
            client.navigate(targetUrl).catch(() => {});
          }
          return client.focus();
        }
      }
      if (self.clients.openWindow) {
        return self.clients.openWindow(targetUrl);
      }
      return undefined;
    })
  );
});
