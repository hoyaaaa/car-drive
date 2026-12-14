// Caches the whole app so it also opens offline (no tunnel/Wi-Fi). When you change and deploy index.html or the audio, always bump VER (and APP_VER in index.html too), otherwise phones keep using the old version.
const VER = 'v21';
const FILES = ['./', 'index.html', 'manifest.webmanifest', 'icon-192.png', 'icon-512.png', 'icon-maskable-512.png', 'apple-touch-icon.png',
  'audio/start.wav', ...[0, 1, 2, 3, 4, 5].map(i => `audio/loop${i}.wav`)];
self.addEventListener('install', e => { e.waitUntil(caches.open(VER).then(c => Promise.all(FILES.map(f => c.add(new Request(f, { cache: 'reload' }))))).then(() => self.skipWaiting())); });
self.addEventListener('activate', e => { e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== VER).map(k => caches.delete(k)))).then(() => self.clients.claim())); });
self.addEventListener('fetch', e => { if (e.request.method === 'GET') e.respondWith(caches.match(e.request).then(r => r || fetch(e.request))); });
