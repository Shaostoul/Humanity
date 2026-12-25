// The Widget Playground's press-and-hold samples (/widgets): each fires a line of words and nothing
// else. window.holdConfirm and window.holdToConfirm are /shared/hold-confirm.js's.
(function () {
  'use strict';
  var note = document.getElementById('wg-hold-note');
  var T = function (key, vars) { return window.i18n.t(key, vars); };
  function say(words, held) {
    note.textContent = words;
    note.classList.toggle('ok', !!held);
  }
  function fired(what) { say(T('theme_page.controls.bench_fired', { what: what }), true); }
  [3, 5].forEach(function (seconds) {
    document.getElementById('wg-modal-' + seconds).addEventListener('click', async function () {
      var held = await window.holdConfirm(T('widgets_page.hold_says'), { seconds: seconds, confirmLabel: T('widgets_page.hold_label') });
      if (held) fired(T('widgets_page.hold_dialog_' + seconds));
      else say(T('widgets_page.hold_cancelled'));
    });
  });
  window.holdToConfirm(document.getElementById('wg-inline'), { seconds: 3, onConfirm: function () { fired(T('widgets_page.hold_row')); } });
})();
