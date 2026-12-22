/* The Humanity page (web/pages/humanity.html, 2026-12-17): one card per page of the Humanity row,
   from data/humanity/cards.json, the file the desktop's Humanity page (src/gui/pages/humanity.rs)
   draws too (tests/page_parity_lint.rs holds both to it). Each card's words and hint by key; it
   opens the card's `web` address, a path on this site only.

   Built with textContent, so nothing in the file can become markup. Works in the browser (it starts
   itself) and under Node for scripts/tests/humanity-web.test.js (module.exports). */
(function (root) {
  'use strict';

  var NODE = typeof module === 'object' && module && module.exports;

  /** env = { document, fetch, t(key), hint(el, key) }. Fills #hum-cards. */
  function fillCards(env) {
    var doc = env.document;
    var box = doc.getElementById('hum-cards');
    if (!box) return Promise.resolve();
    return env.fetch('/data/humanity/cards.json', { cache: 'no-cache' })
      .then(function (r) { if (!r.ok) throw new Error('HTTP ' + r.status); return r.json(); })
      .then(function (j) {
        box.replaceChildren();
        (j.cards || []).forEach(function (c) {
          // A path on this site, never another site or a script address.
          if (!c || typeof c.web !== 'string' || !/^\/[a-z0-9\-\/#]*$/.test(c.web)) return;
          var a = doc.createElement('a');
          a.className = 'hos-card clickable hum-card';
          a.setAttribute('href', c.web);
          a.setAttribute('role', 'listitem');
          a.setAttribute('data-card', c.id);
          env.hint(a, c.hint);
          var name = doc.createElement('div');
          name.className = 'hum-name';
          name.textContent = env.t(c.name);
          var desc = doc.createElement('div');
          desc.className = 'hum-desc';
          desc.textContent = env.t(c.desc);
          a.appendChild(name);
          a.appendChild(desc);
          box.appendChild(a);
        });
      })
      .catch(function () { /* The header still says what the row is; the menu reaches every page. */ });
  }

  function bootInBrowser(win) {
    var doc = win.document;
    var i18n = win.i18n;
    var go = function () {
      var badge = doc.getElementById('hum-badge');
      var hosIcon = win.hosIcon;
      if (badge && hosIcon) badge.insertAdjacentHTML('beforeend', hosIcon('heart', 20));
      fillCards({
        document: doc, fetch: function (u, i) { return win.fetch(u, i); },
        t: function (k) { return i18n ? i18n.t(k) : k; },
        hint: function (e, k) { if (i18n) i18n.hint(e, k); }
      });
    };
    if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', go);
    else go();
  }

  if (NODE) module.exports = { fillCards: fillCards };
  else bootInBrowser(root);
})(typeof window !== 'undefined' ? window : globalThis);
