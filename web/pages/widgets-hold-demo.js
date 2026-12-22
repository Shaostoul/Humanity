// Moved out of web/pages/widgets.html (2026-11-20) so the site's Content-Security-Policy can refuse
// inline script (docs/PRIORITIES.md item 6b). It runs at the same place in the page as before.
    // Wire the inert hold-confirm demos. window.holdConfirm / holdToConfirm come
    // from /shared/hold-confirm.js; here they fire nothing but a status note.
    (function () {
      var note = document.getElementById('wg-hold-note');
      function say(msg, ok) {
        note.textContent = msg;
        note.classList.toggle('ok', !!ok);
      }
      async function demoModal(seconds) {
        if (!window.holdConfirm) return;
        var held = await window.holdConfirm(
          i18n.t('widgets_page.hold_demo_question'),
          { seconds: seconds, confirmLabel: i18n.t('widgets_page.hold_demo_button') });
        if (held) say(i18n.t('widgets_page.hold_demo_held'), true);
        else say(i18n.t('widgets_page.hold_demo_cancelled'), false);
      }
      document.getElementById('wg-modal-3').addEventListener('click', function () { demoModal(3); });
      document.getElementById('wg-modal-5').addEventListener('click', function () { demoModal(5); });
      if (window.holdToConfirm) {
        window.holdToConfirm(document.getElementById('wg-inline'), {
          seconds: 3,
          onConfirm: function () { say(i18n.t('widgets_page.hold_demo_inline'), true); },
        });
      }
    })();
