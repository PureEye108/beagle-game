/* The game page inside the app: what page.js does on the website, without anything that leads out of the app. */
var Page = (function () {
  var post = function (m) { try { window.webkit.messageHandlers.store.postMessage(m); } catch (e) {} };
  // progress: the app keeps its own copy, because the system may clear the storage of a page
  var mem = window.saved || {};
  Storage.prototype.getItem = function (k) { return k in mem ? mem[k] : null; };
  Storage.prototype.setItem = function (k, v) { mem[k] = String(v); post({ key: k, value: mem[k] }); };
  window.addEventListener('error', function (e) { post({ log: 'ERROR ' + e.message + ' ' + e.filename + ':' + e.lineno }); });
  window.addEventListener('unhandledrejection', function (e) { post({ log: 'ERROR ' + e.reason }); });
  var err = console.error;
  console.error = function () { post({ log: 'ERROR ' + [].join.call(arguments, ' ') }); err.apply(console, arguments); };
  return { app: true, lang: function () { return /^vi/.test(navigator.language) ? 'vn' : 'en'; }, setLang: function () {}, text: function () { return ''; }, post: post };
})();
