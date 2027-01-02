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
const { spawn } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const PLAT = require(path.join(ROOT, 'scripts', 'lib', 'platform.js'));
const { findBrowser } = require(path.join(ROOT, 'scripts', 'browser-webrtc.js'));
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

// Seen red 2027-01-01, each on the code of that day: the first "never ended" (two test files on a busy PC did not either), the
// other two waited until the test's own limit.
test('a browser nobody is waiting for any more lets the program end, and ends with it', { timeout: 120000 }, async (t) => {
  if (!findBrowser()) return t.skip('no Chrome or Edge on this machine');
  // Opened and forgotten, as by a test that gave up while its browser was still starting.
  const child = spawn(process.execPath, ['-e', `require(${JSON.stringify(path.join(ROOT, 'scripts', 'phone-web.js'))}).openBrowser().then((b) => b.cdp('SystemInfo.getProcessInfo')).then((i) => console.log(i.processInfo[0].id))`], { stdio: ['ignore', 'pipe', 'inherit'], windowsHide: true });
  let said = '';
  child.stdout.on('data', (b) => { said += b; });
  const ended = await new Promise((r) => { const late = setTimeout(() => r(false), 60000); child.on('exit', () => { clearTimeout(late); r(true); }); });
  if (!ended) PLAT.killTree(child.pid);
  assert.ok(ended, 'never ended');
  const there = () => { try { process.kill(Number(said), 0); return true; } catch { return false; } };
  assert.ok(Number(said) > 0, 'it had a browser: ' + said);
  for (let i = 0; i < 100 && there(); i++) await new Promise((r) => setTimeout(r, 100));
  assert.ok(!there(), 'its browser is still running');
});

test('whoever waits for a browser or a tab that broke is told', { timeout: 60000 }, async (t) => {
  if (!findBrowser()) return t.skip('no Chrome or Edge on this machine');
  const browser = await PW.openBrowser();
  try {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    // Once the tab has answered, its process is there and in the list. Seen hanging without these two waits, 3 of 360 times on GitHub
    // (run 53304792922): the list had no renderer yet, so none was ended and nobody was told.
    assert.strictEqual(await PW.run(browser.cdp, sessionId, () => 1), 1);
    const tabs = await PW.until(async () => (await browser.cdp('SystemInfo.getProcessInfo')).processInfo.filter((p) => p.type === 'renderer'), (list) => list.length);
    const asked = PW.run(browser.cdp, sessionId, () => new Promise(() => {}));
    // Its process is ended from outside: on Linux, Page.crash leaves it busy for minutes before it is gone (2027-01-02, Chrome 159).
    for (const p of tabs) process.kill(p.id, 'SIGKILL');
    await assert.rejects(asked, /Runtime.evaluate: the tab broke/);
    await assert.rejects(browser.cdp('Browser.crash'), /Browser.crash: the browser ended/);
    await assert.rejects(browser.cdp('Browser.getVersion'), /Browser.getVersion: the browser ended/, 'and whoever asks afterwards');
  } finally { await browser.close(); }
});

test('until waits for the state, not for a time, and gives the last one when it never comes', async () => {
  const says = (...list) => { let i = 0; return async () => { const a = list[Math.min(i++, list.length - 1)]; if (a instanceof Error) throw a; return a; }; };
  const quick = { every: 1, limit: 60 };
  assert.strictEqual(await PW.until(says(0, 0, new Error('between two loads'), 3)), 3);
  assert.strictEqual(await PW.until(says('in passing', 'no', 'yes'), (v) => v !== 'no', { every: 1 }), 'yes', 'a state in passing is none');
  assert.strictEqual(await PW.until(says('no'), (v) => v === 'yes', quick), 'no', 'it never came: what was there last');
  await assert.rejects(PW.until(says(new Error('in the page: broken')), Boolean, quick), /in the page: broken/);
  await assert.rejects(PW.until(says(new Error('Runtime.evaluate: the browser ended'))), /the browser ended/, 'and nobody waits for a browser that is gone');
});

// Seen red 2027-01-01 with 62 of them, 2 to 60 seconds long, most of which went on without what they waited for.
test('a website test waits at least two minutes for what it asks about', () => {
  const short = [];
  for (const f of fs.readdirSync(__dirname).filter((n) => n.endsWith('.test.js') && n !== 'phone-web.test.js')) {
    const text = fs.readFileSync(path.join(__dirname, f), 'utf8');
    if (!/phone-web\.js|openBrowser/.test(text)) continue;
    const lines = text.split(/\r?\n/);
    lines.forEach((line, i) => {
      const next = lines.slice(i, i + 6).join(' ');
      // Counted in the loop's head, or in its body.
      const loop = line.match(/for \(let (\w+) = 0;([^;]*);/);
      const tries = loop && Number(((loop[2].trim() ? loop[2] : next).match(new RegExp(`\\b${loop[1]} [<>] (\\d+)`)) || [])[1]);
      const pause = Number((next.match(/(?:setTimeout\(\w+, |wait\()(\d+)\)/) || [])[1]);
      // Three or fewer let something settle; they wait for no state.
      const ms = tries > 3 ? tries * pause : Number((line.match(/end = Date\.now\(\) \+ (\d+)/) || [])[1]);
      if (ms < 120000) short.push(`${f}:${i + 1} gives up after ${ms / 1000} s`);
    });
  }
  assert.deepStrictEqual(short, [], 'use PW.until (scripts/phone-web.js), which waits for the state and says when it never came');
});
