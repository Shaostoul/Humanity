// The Widget Playground's "Button states, an earlier idea" (/widgets): a button whose border alone says
// what it is doing. The Ops page's until 2026-12-21; nothing in the app uses it.
(function () {
  'use strict';
  var STATES = ['ready', 'running', 'pressed', 'waiting'];
  var $ = function (id) { return document.getElementById(id); };
  function now(b) { return STATES.filter(function (s) { return b.classList.contains(s); })[0]; }
  function become(b, state) { b.classList.remove(now(b)); b.classList.add(state); }
  $('wg-step').addEventListener('click', function () { become(this, STATES[(STATES.indexOf(now(this)) + 1) % STATES.length]); });
  $('wg-run').addEventListener('click', function () { become(this, now(this) === 'running' ? 'ready' : 'running'); });
  $('wg-wait').addEventListener('click', function () {
    var b = this, left = 5;
    if (now(b) === 'waiting') return;
    become(b, 'waiting');
    b.textContent = left;
    var tick = setInterval(function () {
      left -= 1;
      b.textContent = left || window.i18n.t('widgets_page.state_wait');
      if (!left) { clearInterval(tick); become(b, 'ready'); }
    }, 1000);
  });
})();
