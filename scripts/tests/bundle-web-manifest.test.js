// The app's web bundle lists each file once (2026-12-18, BUG-546).
//
// scripts/bundle-web.js copied web/pages/index.html (the homepage) to app/web/index.html, listed
// it, then wrote a redirect to the chat over the same file and listed that too: the manifest named
// /index.html twice, once with the hash of a file no longer there, and the bundle's homepage was a
// redirect the live site stopped serving long ago (nginx's `location = /` serves the homepage).
// The redirect is gone: /index.html is the homepage, as on the site, listed once.
//
// Run: node --test scripts/tests/bundle-web-manifest.test.js
// HOS_APP_WEB points the test at another bundle (used to see it red).
//
// SEEN RED (2026-12-18) against main at 995d169a4: "each file is listed once; listed more often:
// /index.html (2 times)", and the homepage check found the redirect.

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const BUNDLE = process.env.HOS_APP_WEB || path.join(ROOT, 'app', 'web');
const manifest = JSON.parse(fs.readFileSync(path.join(BUNDLE, 'manifest.json'), 'utf8'));

test('each file is listed once', () => {
  const seen = new Map();
  for (const f of manifest.files) seen.set(f.path, (seen.get(f.path) || 0) + 1);
  const twice = [...seen].filter(([, n]) => n > 1).map(([p, n]) => `${p} (${n} times)`);
  assert.deepStrictEqual(twice, [], 'each file is listed once; listed more often: ' + twice.join(', '));
});

test('every listed file is in the bundle, and the totals add up', () => {
  const missing = manifest.files.filter((f) => !fs.existsSync(path.join(BUNDLE, f.path)));
  assert.deepStrictEqual(missing.map((f) => f.path), [], 'every listed file is in the bundle');
  assert.strictEqual(manifest.file_count, manifest.files.length, 'file_count is the number of files listed');
  assert.strictEqual(manifest.total_size, manifest.files.reduce((a, f) => a + f.size, 0),
    'total_size is the sum of the listed sizes');
});

test('the bundle\'s /index.html is the homepage, not a redirect to the chat', () => {
  const index = fs.readFileSync(path.join(BUNDLE, 'index.html'), 'utf8');
  assert.ok(!/http-equiv=["']?refresh/i.test(index), 'app/web/index.html is the homepage (web/pages/index.html), not a redirect');
});
