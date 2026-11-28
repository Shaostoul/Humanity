// The website's phone check, its parts that need no browser (scripts/phone-web.js,
// docs/design/phone-tester-path.md). The browser run itself is `just verify-phone-web`.
//
// Run: node --test scripts/tests/phone-web.test.js
//
// Seen red 2026-11-27: before scripts/gen-theme-css.js wrote --touch-target, "theme.css has no
// --touch-target from theme.ron's touch_target" (the touch rules then had no size to read); and the
// browser run's own red, before the touch rules in theme.css: 796 faults in 24 page views, every held
// page failing on the shell's 16 to 33 px controls (the Mute and What this means links, the footer's
// toggle, the header's Aa and More pages buttons).

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const http = require('node:http');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const LIST = JSON.parse(fs.readFileSync(path.join(ROOT, 'scripts', 'lib', 'phone-path.json'), 'utf8'));

function get(port, url) {
  return new Promise((resolve, reject) => {
    http.get({ host: '127.0.0.1', port, path: url }, (res) => {
      res.resume();
      res.on('end', () => resolve(res.statusCode));
    }).on('error', reject);
  });
}

test('every page on the tester path is served as the site serves it', async () => {
  const server = await PW.serve();
  try {
    const port = server.address().port;
    assert.equal(server.address().address, '127.0.0.1', 'the check listens on this computer only');
    for (const page of LIST.pages) {
      const status = await get(port, page.url.split('#')[0]);
      assert.equal(status, 200, `${page.name}: ${page.url} answers ${status}`);
    }
    assert.equal(await get(port, '/api/bugs'), 404, 'no page reaches a server');
  } finally {
    server.close();
  }
});

test('the touch target comes from the one theme', () => {
  const ron = fs.readFileSync(path.join(ROOT, 'data', 'gui', 'theme.ron'), 'utf8');
  const m = /touch_target:\s*([0-9.]+)/.exec(ron);
  assert.ok(m, 'theme.ron has touch_target');
  const css = fs.readFileSync(path.join(ROOT, 'web', 'shared', 'theme.css'), 'utf8');
  const v = /--touch-target:\s*([0-9.]+)px/.exec(css);
  assert.ok(v, "theme.css has no --touch-target from theme.ron's touch_target");
  assert.equal(Number(v[1]), Number(m[1]), 'theme.css --touch-target matches theme.ron (node scripts/gen-theme-css.js)');
  const coarse = css.indexOf('@media (pointer: coarse)');
  assert.ok(coarse > 0, 'theme.css raises the controls on a touch screen');
  assert.ok(css.slice(coarse, coarse + 3000).includes('min-height: var(--touch-target)'), 'the touch rules use the token');
});

test('the views are his phone upright and sideways, with the keyboard each way', () => {
  assert.deepEqual(PW.VIEWS.map((v) => [v.width, v.height]), [[412, 915], [915, 412]]);
  for (const v of PW.VIEWS) assert.ok(v.keyboardHeight < v.height / 1.5, `${v.name}: the keyboard takes a real share`);
  assert.equal(PW.TOUCH, 44);
});
