// The website's phone check: its parts that need no browser, and its NAME fault in one (scripts/phone-web.js,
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

// Seen red 2026-12-22 with a name the list lacks dropped, as it was: "a page the list lacks".
// Seen red 2027-01-02, with the helper that passed on only the first value: "2, null and the end: 2 undefined undefined".
test('what is run in a page gets every value it is handed', async () => {
  const inPage = async (_, { expression }) => ({ result: { value: await (0, eval)(expression) } });
  const got = await PW.run(inPage, 's', (a, b, c) => [a, b, c].map(String).join(' '), 2, null, 'end');
  assert.equal(got, '2 null end', '2, null and the end: ' + got);
  assert.equal(await PW.run(inPage, 's', (a) => String(a)), 'undefined', 'and nothing when it is handed nothing');
  assert.equal(await PW.run(inPage, 's', (a, b) => a + ' ' + b, undefined, undefined), 'undefined undefined', 'or two times nothing');
});

test('a page asked for by name is opened and held, on the list or not', () => {
  assert.equal(PW.pagesOf(LIST.pages, null), LIST.pages, 'the whole list by itself');
  assert.deepEqual(PW.pagesOf(LIST.pages, ['laws']), [{ name: 'laws', url: '/laws', held: true }], 'a page the list lacks');
  const listed = LIST.pages.find((p) => !p.held);
  assert.deepEqual(PW.pagesOf(LIST.pages, [listed.name]), [{ ...listed, held: true }], 'a page only listed is held when asked for');
  assert.throws(() => PW.pagesOf(LIST.pages, ['lawz']), /no page "lawz"/, 'a slip of the pen is said');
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

// Seen red 2026-12-22 with the NAME check out of MEASURE: actual [], expected ['+', '✕'].
test('a button that shows only a symbol, with no name, is a fault', async (t) => {
  const browser = await PW.openBrowser();
  if (!browser) return t.skip('no Chromium browser on this computer');
  try {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    await browser.cdp('Runtime.enable', {}, sessionId);
    await PW.run(browser.cdp, sessionId, () => {
      document.body.innerHTML = '<button id="plus">+</button><button id="cross" role="button">✕</button>' +
        '<button aria-label="More">+</button><button data-tip-title="Close">✕</button><button>Save</button><a href="#x"><img alt="The app"></a><span data-no-tip><button>?</button></span>';
      document.querySelectorAll('button, a').forEach((b) => { b.style.cssText = 'display:inline-block;width:50px;height:50px'; });
    });
    const { faults } = await PW.run(browser.cdp, sessionId, PW.MEASURE, PW.TOUCH);
    assert.deepEqual(faults.filter((f) => f.startsWith('NAME:')).map((f) => /"(.*)"/.exec(f)[1]), ['+', '✕'], faults.join('\n'));
  } finally {
    await browser.close();
  }
});

// The operator keeps a share of his PC: 214 browser processes at normal priority starved a game on
// 2026-12-23. Seen red with the SystemInfo step out of openBrowser: "gpu-process runs at -7"; and with it
// done once, at the start (2026-12-25): a page opened later drew at normal priority.
test('the test browser and every process it starts run below normal priority', async (t) => {
  const os = require('node:os');
  const browser = await PW.openBrowser();
  if (!browser) return t.skip('no Chromium browser on this computer');
  try {
    await browser.cdp('Target.createTarget', { url: 'about:blank' });
    // A process is lowered within half a second of its start: longer on a busy computer.
    let above = ['not looked yet'];
    for (let i = 0; i < 20 && above.length; i++) {
      await new Promise((r) => setTimeout(r, 750));
      const { processInfo } = await browser.cdp('SystemInfo.getProcessInfo');
      assert.ok(processInfo.some((p) => p.type === 'browser'), 'the browser lists itself');
      above = processInfo.flatMap((p) => {
        let at;
        try { at = os.getPriority(p.id); } catch { return []; } // gone since it was listed
        return at >= os.constants.priority.PRIORITY_BELOW_NORMAL ? [] : [`${p.type} runs at ${at}`];
      });
    }
    assert.deepStrictEqual(above, []);
  } finally {
    await browser.close();
  }
});
