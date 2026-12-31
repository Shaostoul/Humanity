/*
 * The website's privacy page (/privacy, 2026-11-07, docs/design/privacy-notice.md).
 *
 * It draws data/library/privacy_policy.md, the same file the desktop app's Library shows on its
 * "Your Privacy" shelf (the source is docs/outreach/privacy_policy.md; scripts/build-library.js
 * copies it), with the website Library's markdown renderer (/shared/markdown.js). One text, two
 * windows onto it: the policy can only be true in one place.
 *
 * Above it (2026-11-30), THIS server's own section, #server-operator: who runs it, as its owner
 * said it, and what it keeps in its own numbers, from GET /api/server-operator, drawn by
 * /shared/server-operator.js (loaded before this script; it draws on its own once the page is
 * ready, and says in words when the owner has said nothing or the server did not answer). The text
 * below was written for united-humanity.us; the section ends by saying so.
 */
(function () {
  'use strict';
  var SRC = '/data/library/privacy_policy.md';
  var box = document.getElementById('privacy-text');
  if (!box) return;
  var t = function (key) { return window.i18n && window.i18n.t ? window.i18n.t(key) : key; };

  function failed() {
    box.textContent = '';
    var p = document.createElement('p');
    p.className = 'pp-note';
    p.textContent = t('privacy_page.load_failed') + ' ';
    var a = document.createElement('a');
    a.href = 'https://github.com/Shaostoul/Humanity/blob/main/docs/outreach/privacy_policy.md';
    a.target = '_blank';
    a.rel = 'noopener';
    a.textContent = t('privacy_page.on_github');
    a.setAttribute('data-tip-desc', t('privacy_page.on_github_hint'));
    p.appendChild(a);
    box.appendChild(p);
  }

  fetch(SRC, { cache: 'no-cache' })
    .then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.text(); })
    // In the reader's language where it is translated, with the note that the English one counts.
    .then(function (md) { return window.i18n && window.i18n.texts ? window.i18n.texts('library/privacy_policy.md', md) : md; })
    .then(function (md) {
      if (!window.hosMarkdown || !window.hosMarkdown.render) throw new Error('no renderer');
      // Trusted text: a repo-committed file, never anything a visitor wrote (markdown.js's header).
      box.innerHTML = window.hosMarkdown.render(md);
      // On a phone each row stands as a card (privacy.html), so every cell carries its column's name.
      for (const table of box.querySelectorAll('table')) {
        const names = [...table.querySelectorAll('th')].map((th) => th.textContent);
        for (const row of table.querySelectorAll('tr')) [...row.querySelectorAll('td')].forEach((td, i) => { td.dataset.column = names[i] || ''; });
      }
    })
    .catch(failed);
})();
