/* ── join-app.js ─────────────────────────────────────────────────────────────
 * The join page (web/pages/join.html, 2026-11-30, docs/design/notifications.md section 13): what
 * a server's join link, https://<server>/join, opens. The server is the page's own (or the
 * `server` parameter's, for a link made on another site), its name the `name` parameter's or its
 * address's host.
 *
 * - On Android, "Open in the HumanityOS app" hands the app humanityos://join?server=..&name=..
 *   through Chrome's intent:// form, whose fallback is the Download page when the app is not on the
 *   phone. The app's router (src/links/mod.rs, data/links/kinds.json) checks the link and ASKS
 *   "Join <name>?" before anything connects. A custom scheme opened from this page, not an https
 *   App Link: the design doc says why (any server's own address works, no verification file).
 * - "Get the HumanityOS app" is the Download page; "Use the website chat" is the server's /chat.
 * - On an iPhone the app button stays hidden and a line says how to get notifications there.
 * - "Invite someone" shows this page's address to copy.
 *
 * Every word by key from data/i18n/en.json (join_page.*). HosJoin.linkFor is what the test reads.
 */
(function () {
  'use strict';

  var SCHEME = 'humanityos';
  var PACKAGE = 'us.united_humanity.humanityos';

  function T(key, vars) {
    return window.i18n ? window.i18n.t(key, vars) : key;
  }

  /** The server this page joins and its name, from the address `href` (a URL string). */
  function serverOf(href) {
    var url = new URL(href);
    var server = url.searchParams.get('server') || url.origin;
    server = server.trim().replace(/\/+$/, '');
    // An address with a login before its host ("village.example@evil.example"), spaces or a
    // fragment is not taken: the page joins its own server instead (src/links/mod.rs checks the same).
    if (!/^https?:\/\/[^\s@\/#?]+(\/[^\s@#]*)?$/i.test(server)) server = url.origin;
    var host = server.replace(/^https?:\/\//i, '').split(/[/?#]/)[0];
    var name = (url.searchParams.get('name') || '').replace(/[\u0000-\u001f\u007f]/g, '').trim().slice(0, 64);
    return { server: server, name: name || host, host: host, named: !!name };
  }

  /** The app's link for `s` (data/links/kinds.json's join kind: path "join", params server, name). */
  function linkFor(s) {
    var q = 'server=' + encodeURIComponent(s.server);
    if (s.named) q += '&name=' + encodeURIComponent(s.name);
    return SCHEME + '://join?' + q;
  }

  /** The same link in Chrome's intent:// form, falling back to `fallback` without the app. */
  function intentFor(s, fallback) {
    var app = linkFor(s).slice(SCHEME.length + 3);
    return 'intent://' + app + '#Intent;scheme=' + SCHEME + ';package=' + PACKAGE +
      ';S.browser_fallback_url=' + encodeURIComponent(fallback) + ';end';
  }

  /** The share address: this page's own, with the parameters it came with. */
  function shareFor(href) {
    var url = new URL(href);
    url.hash = '';
    return url.toString();
  }

  function wire() {
    var s = serverOf(location.href);
    var heading = document.getElementById('join-heading');
    heading.textContent = T('join_page.heading', { name: s.name });
    heading.removeAttribute('data-i18n');
    document.getElementById('join-address').textContent = T('join_page.address', { address: s.server });
    var ua = navigator.userAgent || '';
    var android = /Android/i.test(ua);
    var ios = /iPhone|iPad|iPod/.test(ua) || (navigator.platform === 'MacIntel' && navigator.maxTouchPoints > 1);
    var download = new URL('/download', location.origin).toString();
    var open = document.getElementById('join-open-app');
    if (android) {
      open.href = intentFor(s, download);
      document.getElementById('join-open-way').hidden = false;
    }
    document.getElementById('join-iphone').hidden = !ios;
    document.getElementById('join-web-chat').href = s.server + '/chat';
    var link = document.getElementById('join-link');
    link.value = shareFor(location.href);
    document.getElementById('join-copy').addEventListener('click', function () {
      link.select();
      var done = function () { document.getElementById('join-copy').textContent = T('join_page.copied'); };
      if (navigator.clipboard && navigator.clipboard.writeText) {
        navigator.clipboard.writeText(link.value).then(done, function () { /* selected: the person copies it */ });
      }
    });
  }

  window.HosJoin = { serverOf: serverOf, linkFor: linkFor, intentFor: intentFor, shareFor: shareFor };
  if (document.readyState === 'loading') document.addEventListener('DOMContentLoaded', wire);
  else wire();
})();
