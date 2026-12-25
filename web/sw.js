// The website's service worker (web/sw.js, served at /sw.js; docs/design/web-shell.md 2.5).
//
// WHERE IT SITS (2026-12-18, BUG-545). A worker takes charge only of pages under the folder its
// script is in, unless the server widens that with a `Service-Worker-Allowed` header, which ours
// does not send. This file was web/shared/sw.js, so it covered /shared/, where no page is: it
// answered no page's requests, and `navigator.serviceWorker.ready` never resolved, so the chat's
// Web Push subscription and Settings' unsubscribe waited for ever. At the site root it covers every
// page. scripts/sync-web-root.sh copies it there; web/shared/shell.js is the only code that
// registers it (scripts/tests/one-service-worker-web.test.js).
//
// NETWORK FIRST, ALWAYS (2026-12-18, BUG-545). CLAUDE.md's no-caches rule: before launch nothing is
// kept across runs as an optimization, and every reuse obeys the "turn off all reuse" switch. So
// every request this worker answers goes to the network first, and the copy it keeps answers ONLY
// when the network fails. While online it can never serve a stale file, so the copy is an offline
// ability, not an optimization. Pictures, fonts and icons were cache-first until this change (a
// cache only the version bump below wiped, which would have shown yesterday's picture until the
// next release); the worker never ran on a page then, so nobody met it.
//
// THE SWITCH. The website's form of the Dev page's switch is localStorage humanity_no_reuse = "1".
// A worker cannot read localStorage, so the shell tells it on every page load ({type: 'reuse',
// off}). While the switch is on, it keeps nothing: every copy is deleted and no answer is stored.
// The browser stops an idle worker and starts it again for the next request, so the switch is
// remembered as an empty cache named NO_REUSE, read once each time the worker starts.
//
// Never answered here at all, left to the browser: pages (they change with every deploy), other
// sites' files, /api/, /ws and /uploads/, and video, audio and range requests.

// Bumped by scripts/bump-version.js with every version; activate deletes every other copy.
const CACHE_NAME = 'humanity-v2822';
// Present while the reuse switch is on: a mark with no entries, outliving this worker.
const NO_REUSE = 'humanity-no-reuse';

// The switch, read from the mark once each time the worker starts (a promise of true or false).
let reuseOff = null;
function isReuseOff() {
  if (!reuseOff) reuseOff = caches.has(NO_REUSE);
  return reuseOff;
}

self.addEventListener('install', () => self.skipWaiting()); // take control immediately

self.addEventListener('activate', event => {
  event.waitUntil(
    // Delete the copies kept under another version's name (the switch's mark stays)
    caches.keys()
      .then(keys => Promise.all(keys.filter(k => k !== CACHE_NAME && k !== NO_REUSE).map(k => caches.delete(k))))
      .then(() => self.clients.claim()) // claim existing tabs
  );
});

// ── Messages from the pages ──
self.addEventListener('message', event => {
  const data = event.data;
  // The reuse switch, sent by the shell on every page load.
  if (data && data.type === 'reuse') {
    const off = data.off === true;
    reuseOff = Promise.resolve(off);
    event.waitUntil(off
      ? caches.keys()
          .then(keys => Promise.all(keys.filter(k => k !== NO_REUSE).map(k => caches.delete(k))))
          .then(() => caches.open(NO_REUSE))
      : caches.delete(NO_REUSE));
    return;
  }
  // A notice posted by a page.
  if (data && data.type === 'notification') {
    self.registration.showNotification(data.title, {
      body: data.body,
      icon: '/shared/icons/icon-192.png',
      badge: '/shared/icons/icon-192.png',
      tag: data.tag || 'humanity',
      data: { url: data.url || '/chat' }
    });
  }
});

// ── WebPush handler, shows notification when relay sends a push ──
self.addEventListener('push', event => {
  const data = event.data ? event.data.json() : {};
  event.waitUntil(
    self.registration.showNotification(data.title || 'HumanityOS', {
      body: data.body || 'New message',
      icon: '/shared/icons/icon-192.png',
      badge: '/shared/icons/icon-192.png',
      tag: data.tag || 'humanity',
      data: { url: data.url || '/chat' },
      actions: [
        { action: 'reply', title: 'Reply' },
        { action: 'mark-read', title: 'Mark Read' }
      ]
    })
  );
});

self.addEventListener('notificationclick', event => {
  event.notification.close();
  const action = event.action;
  const url = (event.notification.data && event.notification.data.url) || '/chat';

  if (action === 'mark-read') {
    // Mark as read: notify open clients to clear unread badge for this conversation.
    event.waitUntil(
      clients.matchAll({ type: 'window' }).then(cls => {
        cls.forEach(client => {
          client.postMessage({
            type: 'notification-action',
            action: 'mark-read',
            tag: event.notification.tag
          });
        });
      })
    );
    return;
  }

  // Default click or 'reply' action: focus or open the relevant page.
  event.waitUntil(
    clients.matchAll({ type: 'window' }).then(cls => {
      if (cls.length > 0) {
        cls[0].focus();
        // Tell the client to open the reply box if action was 'reply'.
        if (action === 'reply') {
          cls[0].postMessage({
            type: 'notification-action',
            action: 'reply',
            tag: event.notification.tag,
            url: url
          });
        }
        return;
      }
      clients.openWindow(url);
    })
  );
});

self.addEventListener('fetch', event => {
  const url = event.request.url;

  // ── Never intercept these, always go to network ──────────────────────────
  // HTML pages (document navigations): these change with every deploy,
  // stale HTML = broken JS. The browser's HTTP cache handles them via ETag.
  if (event.request.destination === 'document') return;

  // Another site's file (a picture a reader chose to load, an NFT's image): the browser fetches it
  // under the page's own img-src. Fetched from here it would come under connect-src instead, which
  // names no picture hosts, so it failed (2026-11-20, BUG-326); and nothing from another site is
  // ever cached here anyway (only same-origin answers are, below).
  if (new URL(url).origin !== self.location.origin) return;

  // API calls, WebSocket upgrades, uploads
  if (url.includes('/ws') || url.includes('/api/') || url.includes('/uploads/')) return;

  // Video and audio: the browser asks for byte ranges and needs 206 replies
  // (Safari will not play without them). The branch below would keep partial
  // replies, which the Cache API refuses, and offline answer a range with a whole
  // file. Straight to the network (2026-10-02, the homepage clip).
  if (event.request.destination === 'video' || event.request.destination === 'audio' ||
      event.request.headers.has('range')) return;

  // ── Everything else from this site: the network first, always ────────────
  // Scripts, styles, pictures, fonts, icons, the manifest and data such as the how-tos. The
  // network's answer is used whenever there is one (the server sends `no-cache, must-revalidate`,
  // so an unchanged file costs a cheap 304) and kept, unless the reuse switch is on, so that
  // offline the last copy still answers. No path answers from the copy before asking the network
  // (scripts/tests/sw-fresh-code-web.test.js): see "NETWORK FIRST, ALWAYS" at the top.
  event.respondWith(
    fetch(event.request).then(response => {
      // Only a successful answer from this site, to a GET (the only kind the Cache API keeps)
      if (response.ok && response.type === 'basic' && event.request.method === 'GET') {
        const clone = response.clone();
        isReuseOff().then(off => off ? null : caches.open(CACHE_NAME).then(cache => cache.put(event.request, clone)));
      }
      return response;
    }).catch(() => caches.match(event.request))
  );
});
