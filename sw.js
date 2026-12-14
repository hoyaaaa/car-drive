// 앱 전체를 캐시해서 오프라인(터널·와이파이 없이)에서도 열림. index.html·음원을 바꿔 배포하면 반드시 VER을 올릴 것(index.html 의 APP_VER 도 같이)(안 올리면 폰이 옛 버전을 계속 씀).
const VER = 'v11';
const FILES = ['./', 'index.html', 'manifest.webmanifest', 'icon-192.png', 'icon-512.png', 'icon-maskable-512.png', 'apple-touch-icon.png',
  'audio/start.wav', ...[0, 1, 2, 3, 4, 5].map(i => `audio/loop${i}.wav`)];
self.addEventListener('install', e => { e.waitUntil(caches.open(VER).then(c => Promise.all(FILES.map(f => c.add(new Request(f, { cache: 'reload' }))))).then(() => self.skipWaiting())); });
self.addEventListener('activate', e => { e.waitUntil(caches.keys().then(ks => Promise.all(ks.filter(k => k !== VER).map(k => caches.delete(k)))).then(() => self.clients.claim())); });
self.addEventListener('fetch', e => { if (e.request.method === 'GET') e.respondWith(caches.match(e.request).then(r => r || fetch(e.request))); });
