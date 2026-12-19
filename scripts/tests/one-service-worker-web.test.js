// One service worker, registered once, and in charge of every page (2026-12-18, BUG-545).
//
// The chat page registered `/sw.js`, which no file answered (the live site gave 404 text/html, so
// every chat load logged "SW failed"), and the shell registered `/shared/sw.js`. A worker's scope
// is the folder its script sits in unless the server widens it, and ours sends no
// `Service-Worker-Allowed`, so the shell's worker covered `/shared/` only: no page sits there, so
// it answered no page's requests, kept no offline copy, and `navigator.serviceWorker.ready` never
// resolved, which left the chat's Web Push subscription and Settings' unsubscribe waiting for ever.
// Now the worker is `web/sw.js`, copied to the web root by scripts/sync-web-root.sh, and the shell
// is the only page code that registers it, as `/sw.js`.
//
// Run: node --test scripts/tests/one-service-worker-web.test.js
// HOS_WEB_DIR points the test at another copy of web/ (used to see it red).
//
// SEEN RED (2026-12-18) against main at 995d169a4: the first four tests. "exactly one place
// registers a service worker" found two (web/chat/chat-ui.js registering /sw.js and
// web/shared/shell.js registering /shared/sw.js). The fifth, added with the move, fails against
// main's scripts/bump-version.js, which named web/shared/sw.js.

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');

/** Every .js and .html file under `dir`. */
function files(dir) {
  const out = [];
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) out.push(...files(p));
    else if (/\.(js|html)$/.test(e.name)) out.push(p);
  }
  return out;
}

/** Each `serviceWorker.register(...)` call in web/: the file and the address it registers. */
function registrations() {
  const found = [];
  for (const f of files(WEB)) {
    const text = fs.readFileSync(f, 'utf8');
    for (const m of text.matchAll(/serviceWorker\s*\.\s*register\s*\(\s*(['"`])([^'"`]*)\1/g)) {
      found.push({ file: path.relative(WEB, f).replace(/\\/g, '/'), url: m[2], options: text.slice(m.index, m.index + 200) });
    }
  }
  return found;
}

test('exactly one place registers a service worker: the shell', () => {
  const regs = registrations();
  assert.deepStrictEqual(regs.map((r) => r.file), ['shared/shell.js'],
    'exactly one place registers a service worker; found: ' + regs.map((r) => `${r.file} (${r.url})`).join(', '));
});

test('the worker sits at the site root, so its scope covers every page', () => {
  const [reg] = registrations().filter((r) => r.file === 'shared/shell.js');
  assert.ok(reg, 'the shell registers a service worker');
  assert.strictEqual(reg.url, '/sw.js',
    'the shell registers /sw.js: a worker covers only the folder its script sits in, and the server sends no Service-Worker-Allowed');
  assert.ok(fs.existsSync(path.join(WEB, 'sw.js')), 'web/sw.js exists');
  assert.ok(!fs.existsSync(path.join(WEB, 'shared', 'sw.js')), 'no second copy of the worker in web/shared/');
});

test('the deploy puts the worker at the web root', () => {
  const sync = fs.readFileSync(path.join(ROOT, 'scripts', 'sync-web-root.sh'), 'utf8');
  assert.ok(/^cp "\$SRC\/web\/sw\.js" "\$DST\/sw\.js"$/m.test(sync),
    'sync-web-root.sh copies web/sw.js to the web root, as /sw.js');
});

test('the shell tells the worker the reuse switch, which a worker cannot read', () => {
  const shell = fs.readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8');
  const at = shell.search(/serviceWorker\s*\.\s*register\s*\(/);
  const after = shell.slice(at, at + 1500);
  assert.ok(/localStorage\.getItem\(\s*'humanity_no_reuse'\s*\)\s*===\s*'1'/.test(after),
    'after registering, the shell reads the website\'s reuse switch (localStorage humanity_no_reuse = "1")');
  assert.ok(/postMessage\(\s*\{\s*type:\s*'reuse',\s*off:/.test(after), 'and posts it to the worker as {type: \'reuse\', off}');
});

test('the release bump finds the worker, so each version still clears the old copies', () => {
  // scripts/bump-version.js skips a worker it cannot find without a word, so a move must take it along.
  const bump = fs.readFileSync(path.join(ROOT, 'scripts', 'bump-version.js'), 'utf8');
  const named = bump.match(/const swPath = path\.join\(ROOT, '([^']+)'\)/);
  assert.ok(named, 'bump-version.js names the worker it bumps');
  assert.strictEqual(named[1], 'web/sw.js', 'bump-version.js bumps CACHE_NAME in web/sw.js');
  assert.ok(/const CACHE_NAME = 'humanity-v\d+';/.test(fs.readFileSync(path.join(WEB, 'sw.js'), 'utf8')),
    'web/sw.js holds the CACHE_NAME the bump rewrites');
});
