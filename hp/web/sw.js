// Simpan halamannya di HP supaya tetap terbuka tanpa internet. Datanya sendiri tidak lewat sini.
const NAMA = 'kerjain-__VERSI__';
const ISI = ['/', '/app.css', '/tema.js', '/app.js', '/inti.js', '/halaman.js', '/ikon.js', '/inter-500.woff2', '/inter-700.woff2', '/sinkron.js', '/manifest.webmanifest', '/ikon-192.png'];
self.addEventListener('install', e => e.waitUntil(caches.open(NAMA).then(c => c.addAll(ISI.map(u => new Request(u, { cache: 'reload' })))).then(() => self.skipWaiting())));
self.addEventListener('activate', e => e.waitUntil(caches.keys().then(k => Promise.all(k.filter(x => x !== NAMA).map(x => caches.delete(x)))).then(() => self.clients.claim())));
self.addEventListener('fetch', e => {
  const u = new URL(e.request.url);
  if (e.request.method !== 'GET' || u.origin !== location.origin || u.pathname.startsWith('/api/')) return;
  e.respondWith(caches.match(e.request, { ignoreSearch: true }).then(r => r || fetch(e.request)));
});
