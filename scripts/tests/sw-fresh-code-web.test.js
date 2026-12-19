// The service worker never answers from its copy while the network answers (2026-11-20, BUG-331;
// every request since 2026-12-18, BUG-545).
//
// BUG-331: web/shared/sw.js answered same-origin scripts cache-first, though its comment said
// images, fonts and icons; the page scripts moved to /pages/*-app.js carry no ?v= stamp, so a push
// without a version bump could leave fresh HTML (pages are never cached) running a stale script
// ("X is not defined"). Scripts and styles became network-first.
// BUG-545: the worker moved to the site root (web/sw.js), where it is in charge of every page, so
// it has to meet CLAUDE.md's no-caches rule: every request it answers goes to the network first,
// the copy answering only when the network fails (an offline ability, not an optimization), and
// while the reuse switch is on (localStorage humanity_no_reuse = "1", told by the shell) it keeps
// nothing. Pictures, fonts and icons were still cache-first.
//
// Run: node --test scripts/tests/sw-fresh-code-web.test.js
//
// The real sw.js runs in a stand-in worker: its fetch handler is handed requests while the cache
// holds an old copy and the network has a new one (or is down), and what it answers, and in which
// order it asked the network and the cache, is read back.
//
// SEEN RED (2026-11-20) against sw.js before the change (git show 28d1c3596:web/shared/sw.js):
// "/pages/tasks-app.js while online: the network's copy" was answered "old tasks-app.js" (the cached
// copy, with the network up).
// SEEN RED (2026-12-18) against the worker before BUG-545 (git show 995d169a4:web/shared/sw.js,
// put at sw.js): "/assets/icons/star.svg (image) while online: the network's copy" was answered
// "old star.svg", and "turning the switch on deletes every copy, leaving only its mark" failed (it
// knew no switch).
// HOS_WEB_DIR points the test at another copy of web/ (used to see it red).

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const ORIGIN = 'https://site.test';
const SOURCE = fs.readFileSync(path.join(WEB, 'sw.js'), 'utf8');

/** Caches the way the browser keeps them: named caches of url -> body, outliving any one worker. */
function browserCaches(cached = {}) {
  const named = new Map([['humanity-old', new Map(Object.entries(cached).map(([u, b]) => [ORIGIN + u, b]))]]);
  return named;
}

/** A fresh start of the worker over `named` caches, with the network online or not. `log` records
 *  each fetch and cache read, in order, as 'network <path>' or 'cache <path>'. */
function worker(named, { online = true, source = SOURCE } = {}) {
  const listeners = {};
  const log = [];
  const pathOf = (u) => new URL(u).pathname;
  const answer = (body) => ({ ok: true, type: 'basic', body, clone() { return answer(body); } });
  const store = (name) => { if (!named.has(name)) named.set(name, new Map()); return named.get(name); };
  const ctx = {
    self: {
      addEventListener: (type, fn) => { listeners[type] = fn; },
      location: { origin: ORIGIN },
      skipWaiting() {}, clients: { claim() {} }, registration: { showNotification() {} },
    },
    caches: {
      match: async (req) => {
        log.push('cache ' + pathOf(req.url));
        for (const m of named.values()) if (m.has(req.url)) return answer(m.get(req.url));
        return undefined;
      },
      open: async (name) => (store(name), {
        put: async (req, res) => { log.push('kept ' + pathOf(req.url)); store(name).set(req.url, res.body); },
        addAll: async () => {},
      }),
      keys: async () => [...named.keys()],
      has: async (name) => named.has(name),
      delete: async (name) => named.delete(name),
    },
    fetch: async (req) => {
      log.push('network ' + pathOf(req.url));
      if (!online) throw new TypeError('offline');
      return answer('new ' + path.basename(pathOf(req.url)));
    },
    URL, console,
  };
  vm.createContext(ctx);
  vm.runInContext(source, ctx, { filename: 'sw.js' });
  const settle = () => new Promise((r) => setTimeout(r, 0));
  return {
    log,
    /** What the worker answers for `url` (null: it left the request to the browser). */
    async ask(url, destination, { range = false, method = 'GET' } = {}) {
      let reply = null;
      const headers = { has: (h) => range && h === 'range' };
      listeners.fetch({ request: { url: ORIGIN + url, destination, headers, method }, respondWith: (p) => { reply = p; } });
      if (!reply) return null;
      const res = await reply;
      await settle(); // let a copy being kept land
      return res ? res.body : undefined;
    },
    /** A message from a page, waited for. */
    async message(data) {
      let done = Promise.resolve();
      listeners.message({ data, waitUntil: (p) => { done = p; } });
      await done;
    },
    async activate() {
      let done = Promise.resolve();
      listeners.activate({ waitUntil: (p) => { done = p; } });
      await done;
    },
  };
}

// Every kind of same-origin file the worker answers: scripts, styles, pictures, fonts, icons, the
// manifest and data.
const KINDS = [
  ['/pages/tasks-app.js', 'script'],
  ['/shared/safe-markup.js?v=1', 'script'],
  ['/pages/files.css', 'style'],
  ['/assets/icons/star.svg', 'image'],
  ['/shared/icons/icon-192.png', 'image'],
  ['/favicon.svg', 'image'],
  ['/shared/fonts/inter.woff2', 'font'],
  ['/shared/manifest.json', 'manifest'],
  ['/data/how_to/water.json', ''],
];

test('no answer comes from the copy before the network is asked', async () => {
  const cached = Object.fromEntries(KINDS.map(([u]) => [u, 'old ' + path.basename(new URL(ORIGIN + u).pathname)]));
  for (const [url, destination] of KINDS) {
    const w = worker(browserCaches(cached));
    const name = path.basename(new URL(ORIGIN + url).pathname);
    assert.strictEqual(await w.ask(url, destination), 'new ' + name, `${url} (${destination || 'data'}) while online: the network's copy`);
    assert.strictEqual(w.log[0], 'network ' + new URL(ORIGIN + url).pathname, `${url}: the network is asked first`);
    assert.ok(!w.log.some((l) => l.startsWith('cache ')), `${url}: online, the copy is never read`);
    const off = worker(browserCaches(cached), { online: false });
    assert.strictEqual(await off.ask(url, destination), 'old ' + name, `${url} offline: the last copy still answers`);
    assert.strictEqual(off.log[0], 'network ' + new URL(ORIGIN + url).pathname, `${url} offline: the network is still asked first`);
  }
});

test('with the switch on, nothing is kept, and it is remembered across restarts', async () => {
  const named = browserCaches({ '/pages/files.css': 'old files.css' });
  const w = worker(named);
  await w.message({ type: 'reuse', off: true });
  assert.deepStrictEqual([...named.keys()], ['humanity-no-reuse'], 'turning the switch on deletes every copy, leaving only its mark');
  assert.strictEqual(await w.ask('/pages/tasks-app.js', 'script'), 'new tasks-app.js');
  assert.ok(!w.log.some((l) => l.startsWith('kept ')), 'with the switch on, nothing is kept: ' + w.log.join(', '));
  // The browser stops an idle worker; the next start reads the switch from its mark.
  const again = worker(named);
  await again.ask('/pages/files.css', 'style');
  assert.ok(!again.log.some((l) => l.startsWith('kept ')), 'after a restart, still nothing is kept: ' + again.log.join(', '));
  await again.activate();
  assert.ok(named.has('humanity-no-reuse'), 'a new version\'s activation keeps the switch\'s mark');
  await again.message({ type: 'reuse', off: false });
  assert.ok(!named.has('humanity-no-reuse'), 'turning the switch off removes the mark');
  await again.ask('/pages/files.css', 'style');
  assert.ok(again.log.includes('kept /pages/files.css'), 'with the switch off, the offline copy is kept again');
});

test('the worker still leaves pages, other sites, the relay and media to the browser', async () => {
  const w = worker(browserCaches({ '/chat': 'old page' }));
  assert.strictEqual(await w.ask('/chat', 'document'), null, 'a page is never answered from here');
  assert.strictEqual(await w.ask('/api/health', ''), null);
  assert.strictEqual(await w.ask('/ws', ''), null);
  assert.strictEqual(await w.ask('/uploads/a.png', 'image'), null);
  assert.strictEqual(await w.ask('/assets/clip.mp4', 'video'), null);
  assert.strictEqual(await w.ask('/assets/chime.ogg', 'audio'), null);
  assert.strictEqual(await w.ask('/assets/big.bin', '', { range: true }), null, 'a range request');
  let reply = 'none';
  const listeners = {};
  const ctx = { self: { addEventListener: (t, fn) => { listeners[t] = fn; }, location: { origin: ORIGIN } }, caches: {}, URL, console };
  vm.createContext(ctx);
  vm.runInContext(SOURCE, ctx, { filename: 'sw.js' });
  listeners.fetch({ request: { url: 'https://other.example/pic.png', destination: 'image', headers: { has: () => false }, method: 'GET' }, respondWith: () => { reply = 'answered'; } });
  assert.strictEqual(reply, 'none', 'another site\'s picture is left to the browser (BUG-326)');
});

test('the check can fail: a cache-first worker reads its copy before the network', async () => {
  const cacheFirst = "self.addEventListener('fetch', e => e.respondWith(caches.match(e.request).then(c => c || fetch(e.request))));";
  const w = worker(browserCaches({ '/assets/icons/star.svg': 'old star.svg' }), { source: cacheFirst });
  assert.strictEqual(await w.ask('/assets/icons/star.svg', 'image'), 'old star.svg');
  assert.strictEqual(w.log[0], 'cache /assets/icons/star.svg');
});
