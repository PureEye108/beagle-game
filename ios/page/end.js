// the button "Privacy" of the game opens the page that is inside the app
(function () {
  var box = document.getElementById('privacy');
  document.getElementById('back').addEventListener('click', function () { box.hidden = true; canvas.focus(); });
  document.addEventListener('gesturestart', function (e) { e.preventDefault(); });
  miniquad_add_plugin({ name: 'store', version: 1, register_plugin: function (o) {
    o.env.cart_quit = function () { box.hidden = false; box.scrollTop = 0; Page.post({ log: 'PRIVACY' }); };
    var ready = o.env.cart_ready;
    o.env.cart_ready = function () { ready(); Page.post({ log: 'READY ' + navigator.language + ' ' + innerWidth + 'x' + innerHeight + ' x' + devicePixelRatio }); };
  } });
  window.startGame();
})();
