// Caches the whole app so it also opens offline (no tunnel/Wi-Fi). When you change and deploy index.html or the audio, always bump VER (and APP_VER in index.html too), otherwise phones keep using the old version.
const VER = 'v36';
const FILES = ['./', 'index.html', 'manifest.webmanifest', 'icon-192.png', 'icon-512.png', 'icon-maskable-512.png', 'apple-touch-icon.png',
  'audio/start.wav', 'audio/s2000/orders.json', 'audio/gt86/orders.json', 'audio/supra/orders.json', ...[...Array(12).keys()].map(i => `audio/s2000/loop${i}.wav`), ...[...Array(8).keys()].map(i => `audio/gt86/loop${i}.wav`), ...[...Array(8).keys()].map(i => `audio/supra/loop${i}.wav`)]; // per-engine loop sets (counts = ENGINES[...].loops.length in index.html)
self.addEventListener('install', e => { e.waitUntil(caches.open(VER).then(c => Promise.all(FILES.map(f => c.add(new Request(f, { cache: 'reload' }))))).then(() => self.skipWaiting())); });
self.addEventListener('activate', e => { e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== VER).map(k => caches.delete(k)))).then(() => self.clients.claim())); });
self.addEventListener('fetch', e => { if (e.request.method === 'GET') e.respondWith(caches.match(e.request, { ignoreSearch: true }).then(r => r || fetch(e.request))); });
