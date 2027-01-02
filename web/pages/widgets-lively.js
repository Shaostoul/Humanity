// The Widget Playground's lively controls (/widgets): what makes the sound level, the ring and the number move. The
// app's twin is Testing > Controls (src/gui/pages/testing/controls.rs); nothing here is kept or sent.
(function () {
  'use strict';
  var $ = function (id) { return document.getElementById(id); };
  var t = function (key, vars) { return window.i18n.t(key, vars); };
  var STEPS = 5, SOUND_S = 4, done = 3, count = 1250, soundAt = -Infinity;

  /** A made-up sound, s seconds after it began: four beats that die away. */
  function sampleLevel(s) {
    if (!(s >= 0 && s < SOUND_S)) return 0;
    return (0.95 - 0.15 * s) * Math.exp(-2.6 * (s % 1)) + 0.08 * (1 + Math.sin(9 * s));
  }
  function meter() {
    var s = performance.now() / 1000 - soundAt;
    if (window.HosLively.meter($('wg-meter'), sampleLevel(s), s >= 0 && s < SOUND_S)) requestAnimationFrame(meter);
  }
  function ring() { window.HosLively.ring($('wg-ring'), done / STEPS, t('lively.ring_of', { n: done, of: STEPS })); }
  function number() { window.HosLively.count($('wg-count'), count, function (n) { return t('lively.counted_n', { n: Math.round(n) }); }); }

  $('wg-sound').addEventListener('click', function () {
    var moving = performance.now() / 1000 - soundAt < SOUND_S + 2;
    soundAt = performance.now() / 1000;
    if (!moving) meter();
  });
  $('wg-ring-more').addEventListener('click', function () { done = done === STEPS ? 0 : done + 1; ring(); });
  $('wg-count-more').addEventListener('click', function () { count += 480; number(); });
  $('wg-own-color').addEventListener('input', function () {
    document.querySelectorAll('input[name="wg-color"]').forEach(function (r) { r.checked = false; });
  });
  window.addEventListener('languagechange', function () { ring(); number(); });
  meter();
  ring();
  number();
})();
