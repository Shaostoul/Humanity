// The Widget Playground's pop-up notices (/widgets): one of each kind, and nothing else happens.
// window.hosNotice is /shared/notices.js's.
(function () {
  'use strict';
  [['success', 'bench_notice_ok_says'], ['info', 'bench_notice_read_says'], ['error', 'bench_notice_wrong_says']].forEach(function (k) {
    document.getElementById('wg-notice-' + k[0]).addEventListener('click', function () { window.hosNotice(window.i18n.t('theme_page.controls.' + k[1]), k[0]); });
  });
})();
