/* Keeps the games on the device, so they open without internet after the first visit. Raise V with every new version. */
var V = 'games-VERSION';
var FILES = ['./', PAGES, 'games.css?v=VERSION', 'page.js?v=VERSION', 'play.js?v=VERSION',
  'img/baloo2.woff2', 'img/baloo2-500.woff2', 'img/icon-192.png', 'img/beagle-192.png', 'img/beagle-180.png'];
self.addEventListener('install', function (e) {
  e.waitUntil(caches.open(V).then(function (c) { return c.addAll(FILES); }).then(function () { return self.skipWaiting(); }));
});
self.addEventListener('activate', function (e) {
  e.waitUntil(caches.keys().then(function (k) { return Promise.all(k.filter(function (n) { return n.indexOf('games-') === 0 && n !== V; }).map(function (n) { return caches.delete(n); })); }).then(function () { return self.clients.claim(); }));
});
self.addEventListener('fetch', function (e) {
  var u = new URL(e.request.url);
  if (e.request.method !== 'GET' || u.origin !== location.origin || u.pathname.indexOf('/games/') !== 0 || u.pathname.indexOf('/download/') > 0) return;
  if (e.request.mode === 'navigate') {
    // pages: newest from the internet; the saved copy when there is no internet or it takes longer than 4 seconds
    var saved = function () { return caches.match(u.pathname.replace(/\.html$/, ''), { ignoreSearch: true }).then(function (r) { return r || caches.match('./'); }); };
    e.respondWith(new Promise(function (done) {
      var late = setTimeout(function () { saved().then(function (r) { if (r) done(r); }); }, 4000);
      fetch(e.request).then(function (r) { clearTimeout(late); done(r); }, function () { clearTimeout(late); saved().then(function (r) { done(r || Response.error()); }); });
    }));
  } else {
    e.respondWith(caches.match(e.request).then(function (r) { return r || fetch(e.request); }));
  }
});
