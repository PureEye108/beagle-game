/* Joins the Rust games to the web page: language, saved progress, names, start and leave.
   play.js = the macroquad loader (mq_js_bundle.js) followed by this file. */
(function () {
  var KEY = 'game-' + document.body.dataset.game;
  var enc = new TextEncoder(), dec = new TextDecoder();
  function read(k) { try { return localStorage.getItem(k) || ''; } catch (e) { return ''; } }
  function write(k, v) { try { localStorage.setItem(k, v); } catch (e) {} }
  function put(text, ptr, max) {
    var b = enc.encode(text);
    if (b.length > max) return 0;
    new Uint8Array(wasm_memory.buffer).set(b, ptr);
    return b.length;
  }
  function take(ptr, n) { return dec.decode(new Uint8Array(wasm_memory.buffer).slice(ptr, ptr + n)); }

  miniquad_add_plugin({
    name: 'cart',
    version: 1,
    register_plugin: function (o) {
      o.env.cart_load = function (p, max) { return put(read(KEY), p, max); };
      o.env.cart_save = function (p, n) { write(KEY, take(p, n)); };
      o.env.cart_vi = function () { return Page.lang() === 'vn' ? 1 : 0; };
      o.env.cart_lang = function (vi) { Page.setLang(vi ? 'vn' : 'en'); };
      // language for the games that know more than English and Vietnamese: the visitor's own choice on this site, or the browser's
      o.env.cart_locale = function (p, max) {
        var own = read('site-lang'), nav = navigator.language || 'en';
        // the site itself has only EN VN ES ZH: for a visitor with another language "en" is no real choice
        if (own === 'en' && !/^(vi|es|zh)/.test(nav)) own = '';
        return put(own ? (own === 'vn' ? 'vi' : own) : nav, p, max);
      };
      o.env.cart_ready = function () { document.body.classList.add('ready'); canvas.focus(); };
      o.env.cart_quit = function () { location.href = './'; };
      o.env.cart_ask = function (p, n, out, max) {
        var r = window.prompt(Page.text('ask'), take(p, n));
        canvas.focus();
        return r === null ? -1 : put(r.normalize('NFC').trim().slice(0, 12), out, max);
      };
    }
  });

  // The games make plain 16-bit WAV sounds. They are read here directly: quicker than the browser's decoder,
  // and the game cannot get stuck on a device where that decoder never answers.
  var native = AudioContext.prototype.decodeAudioData;
  AudioContext.prototype.decodeAudioData = function (b, ok, no) {
    var v = new DataView(b);
    if (b.byteLength < 44 || v.getUint32(0) !== 0x52494646 || v.getUint32(36) !== 0x64617461 || v.getUint16(20, true) !== 1 || v.getUint16(34, true) !== 16) return native.call(this, b, ok, no);
    var ch = v.getUint16(22, true), n = Math.floor((b.byteLength - 44) / 2 / ch), out = this.createBuffer(ch, Math.max(n, 1), v.getUint32(24, true)), pcm = new Int16Array(b, 44, n * ch);
    for (var c = 0; c < ch; c++) {
      var d = out.getChannelData(c);
      for (var i = 0; i < n; i++) d[i] = pcm[i * ch + c] / 32768;
    }
    setTimeout(function () { ok(out); }, 0);
    return Promise.resolve(out);
  };

  // sound: phones only allow it after a touch, and it should stop when the page is hidden
  function wake() { if (typeof audio_context !== 'undefined' && audio_context && audio_context.state !== 'running' && !document.hidden) audio_context.resume(); }
  ['touchend', 'pointerup', 'mousedown', 'keydown'].forEach(function (e) { document.addEventListener(e, wake, true); });
  document.addEventListener('visibilitychange', function () {
    if (typeof audio_context === 'undefined' || !audio_context) return;
    if (document.hidden) audio_context.suspend(); else audio_context.resume();
  });
  canvas.addEventListener('contextmenu', function (e) { e.preventDefault(); });

  var started = false;
  window.startGame = function () {
    if (started) return;
    started = true;
    document.body.classList.add('playing');
    var touch = window.matchMedia('(pointer: coarse)').matches;
    if (touch && !Page.app && document.documentElement.requestFullscreen) {
      document.documentElement.requestFullscreen({ navigationUI: 'hide' })
        .then(function () {
          // The Beagle Game may be held as you like
          if (/\b(flower|beagle)\b/.test(document.body.className)) return;
          return screen.orientation && screen.orientation.lock && screen.orientation.lock('landscape');
        })
        .catch(function () {});
    }
    load(document.body.dataset.wasm);
  };
  document.getElementById('play').addEventListener('click', window.startGame);
})();
