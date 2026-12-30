// The /add page (2026-11-30, web/pages/add.html): who a My code link belongs to, and Add.
//
// A phone's camera app opens https://<server>/add#<code> (web/shared/add-link.js). This page asks
// the server whose code it is (GET /api/v2/did/did:hum:<code>, src/relay/api_v2_did.rs), holds the
// key it answers to the code (a server cannot answer with someone else's key), then reads the name
// the server holds for that key (GET /api/members/<key>), and offers "Add in the website chat":
// /chat#add=<code>, where the person's card opens and Add sends the request only when tapped
// (web/chat/chat-people.js). Nothing is sent from this page. With the HumanityOS app installed, the
// link opens in the app through this page's Open in the HumanityOS app on Android (appLink: the
// app's router takes humanityos://add, since an app cannot claim https links of servers it does not
// know in advance; docs/design/notifications.md section 13).
//
// Words by key (add_page.*). Held by scripts/tests/chat-people-web.test.js.
(function (root) {
  'use strict';

  /** What the page shows for a lookup's outcome: {name, what, chatHref, pending} (pure, for the
   *  test). `found` is {key, name} or null; `why` is 'no_code', 'not_here' or 'failed' when not
   *  found. `hasKey`: this browser holds an identity for this site. Without one, Add goes through the
   *  welcome step first (choose a name), and the code waits in this browser (`pending`) for the chat
   *  to open once it has made the identity (chat-people.js): the chat's own redirect for a visitor
   *  with no key would drop a #add= link. */
  function view(T, code, found, why, server, hasKey) {
    if (found) {
      const name = String(found.name || '').trim() || String(found.key).slice(0, 8);
      return { name, initial: [...name][0].toUpperCase(), what: T('add_page.found', { name, server }), chatHref: hasKey ? '/chat#add=' + code : '/start?welcome=1&return=/chat', pending: hasKey ? '' : code };
    }
    return { name: T('add_page.someone'), initial: '?', what: T('add_page.' + (why || 'failed')), chatHref: '', pending: '' };
  }

  /** Look `code` up on this server: {key, name}, or throws 'not_here' / 'failed'. */
  async function lookUp(code, links, blake3, fetchFn) {
    const r = await fetchFn('/api/v2/did/' + encodeURIComponent(links.didOf(code)));
    if (r.status === 404) throw new Error('not_here');
    if (!r.ok) throw new Error('failed');
    const key = links.keyOfResolution(await r.json());
    if (!key || links.codeOfKey(key, blake3) !== code) throw new Error('failed');
    let name = '';
    try {
      const m = await fetchFn('/api/members/' + key);
      if (m.ok) name = String((await m.json()).name || '');
    } catch (e) { /* the name is optional: the key's start stands in */ }
    return { key, name };
  }

  /** The app's link for this code on this server, in Chrome's intent:// form (chatreach's router,
   *  2026-11-30: data/links/kinds.json's `add` kind, humanityos://add?server=..&code=..), falling
   *  back to `fallback` when the app is not on the phone. Android's app takes no https link of a
   *  server it cannot know in advance, so on Android this page offers the app's own (a custom scheme
   *  opened from a website page: docs/design/notifications.md section 13). */
  function appLink(origin, code, fallback) {
    return 'intent://add?server=' + encodeURIComponent(origin) + '&code=' + encodeURIComponent(code) +
      '#Intent;scheme=humanityos;package=us.united_humanity.humanityos;S.browser_fallback_url=' + encodeURIComponent(fallback) + ';end';
  }

  if (typeof module === 'object' && module && module.exports) {
    module.exports = { view, lookUp, appLink, PENDING: 'humanity_pending_add' };
    return;
  }

  const doc = root.document;
  /** Where a code waits for the chat while the visitor chooses a name (chat-people.js reads it). */
  const PENDING = 'humanity_pending_add';
  const T = (k, v) => (root.i18n && root.i18n.t ? root.i18n.t(k, v) : k);

  /** Whether this browser holds an identity for this site (the keys web/chat/index-preflight.js reads). */
  function hasKey() {
    try {
      return ['humanity_key_backup', 'humanity_key', 'humanity_key_wrapped'].some((k) => !!root.localStorage.getItem(k));
    } catch (e) { return false; }
  }

  function show(v) {
    doc.getElementById('add-name').textContent = v.name;
    doc.getElementById('add-face').textContent = v.initial;
    doc.getElementById('add-what').textContent = v.what;
    const chat = doc.getElementById('add-chat');
    if (v.chatHref) {
      chat.href = v.chatHref;
      chat.hidden = false;
      chat.onclick = () => {
        try {
          if (v.pending) root.localStorage.setItem(PENDING, v.pending);
        } catch (e) { /* no storage: the welcome step still works, the code is asked again */ }
      };
    } else {
      chat.hidden = true;
    }
  }

  async function run() {
    const links = root.HosAddLink;
    const server = root.location.host;
    const code = links ? links.codeOfHash(root.location.hash) : '';
    if (!code) { show(view(T, '', null, 'no_code', server, false)); return; }
    // On Android, the app opens this code on this server (it asks before anything is sent).
    if (/Android/i.test(root.navigator.userAgent || '')) {
      const open = doc.getElementById('add-open-app');
      open.href = appLink(root.location.origin, code, new URL('/download', root.location.origin).toString());
      open.hidden = false;
    }
    try {
      show(view(T, code, await lookUp(code, links, root.HosBlake3.hash, root.fetch.bind(root)), '', server, hasKey()));
    } catch (e) {
      show(view(T, code, null, e.message === 'not_here' ? 'not_here' : 'failed', server, false));
    }
  }

  if (doc.readyState === 'loading') doc.addEventListener('DOMContentLoaded', run);
  else run();
  root.addEventListener('hashchange', run);
})(typeof globalThis !== 'undefined' ? globalThis : this);
