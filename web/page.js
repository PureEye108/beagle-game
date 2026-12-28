/* Language and small helpers for every page in /games/. The choice is shared with the rest of pureeye.art (key "site-lang"). */
var Page = (function () {
  var D = JSON.parse(document.getElementById('words').textContent);
  var app = /CartoonGamesApp/.test(navigator.userAgent);
  function read() { try { return localStorage.getItem('site-lang'); } catch (e) { return null; } }
  var q = new URLSearchParams(location.search).get('lang');
  if (q === 'vi') q = 'vn';
  var nav = (navigator.languages || [navigator.language || 'en']).map(function (l) { return { vi: 'vn', en: 'en', es: 'es', zh: 'zh' }[l.slice(0, 2)]; }).filter(Boolean)[0];
  var cur = [q, read(), nav, 'en'].filter(function (l) { return D[l]; })[0];
  function show() {
    var d = D[cur];
    document.documentElement.lang = { en: 'en', vn: 'vi', es: 'es', zh: 'zh' }[cur];
    document.title = d.title;
    document.querySelectorAll('[data-t]').forEach(function (e) { e.textContent = d[e.dataset.t] || ''; });
    document.querySelectorAll('[data-alt]').forEach(function (e) { e.alt = d[e.dataset.alt] || ''; });
    document.querySelectorAll('.lang button').forEach(function (b) { b.setAttribute('aria-pressed', b.dataset.lang === cur); });
  }
  function set(l) { cur = l; try { localStorage.setItem('site-lang', l); } catch (e) {} show(); }
  document.querySelectorAll('.lang button').forEach(function (b) { b.addEventListener('click', function () { set(b.dataset.lang); }); });
  if (app) document.documentElement.classList.add('app');
  if (q) set(q); else show();
  // works without internet after the first visit; can be installed from the browser
  var ok = 'serviceWorker' in navigator && 'caches' in window && (location.protocol === 'https:' || location.hostname === 'localhost');
  if (!app && ok) navigator.serviceWorker.register('sw.js').catch(function () { state('no', 'ono'); });
  // says when the whole game is really on the device
  var line = document.getElementById('saved'), wasm = document.body.dataset.wasm;
  function state(c, k) {
    if (!line) return;
    line.className = c;
    var t = line.querySelector('span');
    t.dataset.t = k;
    t.textContent = D[cur][k];
  }
  function look() {
    Promise.all([caches.match(new URL(wasm, location.href).href), navigator.serviceWorker.ready]).then(function (r) { if (r[0]) state('ok', 'ook'); else setTimeout(look, 1000); }).catch(function () { setTimeout(look, 3000); });
  }
  if (line && !app) { if (ok) look(); else state('no', 'ono'); }
  if (ok && navigator.storage && navigator.storage.persist) navigator.storage.persist().catch(function () {});
  // iPhone and iPad (an iPad says it is a Mac)
  var ios = /iPhone|iPad|iPod/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1);
  var alone = navigator.standalone === true || window.matchMedia('(display-mode: standalone), (display-mode: fullscreen)').matches;
  var steps = document.getElementById('ios'), keep = document.getElementById('keep');
  if (steps && alone) steps.hidden = true;
  if (steps && ios && !alone) { steps.open = true; keep.hidden = false; }
  var ask = null, btn = document.getElementById('install');
  window.addEventListener('beforeinstallprompt', function (e) { e.preventDefault(); ask = e; if (btn) btn.hidden = false; });
  if (btn) btn.addEventListener('click', function () { if (ask) { ask.prompt(); ask = null; btn.hidden = true; } });
  return { lang: function () { return cur; }, setLang: set, text: function (k) { return D[cur][k]; }, app: app };
})();
