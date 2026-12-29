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

  // iPhone and iPad: the small switch for silent mode also silences the sound of games. A page may say that it
  // plays music like a music app, then it is heard (since iOS 16.4). Older ones: a quiet, empty audio element does the same.
  var hush = null;
  function loud() {
    try {
      if (navigator.audioSession) { if (navigator.audioSession.type !== 'playback') navigator.audioSession.type = 'playback'; return; }
    } catch (e) {}
    if (!(/iPhone|iPad|iPod/.test(navigator.userAgent) || (/Macintosh/.test(navigator.userAgent) && navigator.maxTouchPoints > 1))) return;
    if (!hush) {
      // one second of silence: 8000 samples, 8 bit
      var n = 8000, b = new Uint8Array(44 + n).fill(128), v = new DataView(b.buffer), w = function (p, t) { for (var i = 0; i < t.length; i++) b[p + i] = t.charCodeAt(i); };
      w(0, 'RIFF'); v.setUint32(4, 36 + n, true); w(8, 'WAVEfmt '); v.setUint32(16, 16, true); v.setUint16(20, 1, true); v.setUint16(22, 1, true);
      v.setUint32(24, 8000, true); v.setUint32(28, 8000, true); v.setUint16(32, 1, true); v.setUint16(34, 8, true); w(36, 'data'); v.setUint32(40, n, true);
      hush = document.createElement('audio');
      hush.setAttribute('playsinline', ''); hush.setAttribute('x-webkit-airplay', 'deny'); hush.disableRemotePlayback = true;
      hush.loop = true; hush.src = URL.createObjectURL(new Blob([b], { type: 'audio/wav' }));
    }
    if (hush.paused) { var p = hush.play(); if (p) p.catch(function () {}); }
  }

  // The Valley of Seven Flowers has very soft, low music. The small speaker of a phone cannot play that:
  // on phones it is made louder and brighter, and a limiter keeps the loud moments round.
  function phone() {
    if (!document.body.classList.contains('flower') || !window.matchMedia('(pointer: coarse)').matches) return;
    var c = audio_context, end = c.destination, g = c.createGain(), h = c.createBiquadFilter(), l = c.createDynamicsCompressor();
    g.gain.value = 3.2;
    h.type = 'highshelf'; h.frequency.value = 500; h.gain.value = 6;
    l.threshold.value = -16; l.knee.value = 12; l.ratio.value = 10; l.attack.value = 0.004; l.release.value = 0.25;
    g.connect(h); h.connect(l); l.connect(end);
    Object.defineProperty(c, 'destination', { value: g });
  }

  // sound: phones only allow it after a touch, and it should stop when the page is hidden
  function wake() { if (started) loud(); if (typeof audio_context !== 'undefined' && audio_context && audio_context.state !== 'running' && !document.hidden) audio_context.resume(); }
  ['touchend', 'pointerup', 'mousedown', 'keydown'].forEach(function (e) { document.addEventListener(e, wake, true); });
  document.addEventListener('visibilitychange', function () {
    if (typeof audio_context === 'undefined' || !audio_context) return;
    if (document.hidden) { audio_context.suspend(); if (hush) hush.pause(); } else audio_context.resume();
  });
  canvas.addEventListener('contextmenu', function (e) { e.preventDefault(); });

  var started = false;
  window.startGame = function () {
    if (started) return;
    started = true;
    document.body.classList.add('playing');
    // the sound is opened with the touch on Play itself, not only with the next touch
    loud();
    try { audio_init(); phone(); audio_context.resume(); } catch (e) {}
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
