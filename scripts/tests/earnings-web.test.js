// Your earnings: what somebody earned, sold and paid, on their own device only (docs/design/earnings.md). The
// website's half (web/shared/earnings.js) against the same list as the app's
// (crates/humanity-protocol/src/earnings_tests.rs).
//
// Run: node --test scripts/tests/earnings-web.test.js

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const { pathToFileURL } = require('url');

const ROOT = path.join(__dirname, '..', '..');
const SAVED = JSON.parse(fs.readFileSync(path.join(ROOT, 'scripts/tests/fixtures/earnings-v1.json'), 'utf8'));
const record = () => import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'earnings.js')));

// Red with empty fields written too.
test('a record is written as the app writes it, and read back whole', async () => {
  const R = await record();
  assert.equal(JSON.stringify(R.body(SAVED.items)), SAVED.written);
  assert.deepEqual(R.itemsOf(JSON.parse(SAVED.written)), SAVED.items);
  assert.equal(R.itemsOf({ v: 2, items: [] }), null);
});

// Red with a cut above the whole let through, and with 24:00 taken for a time.
test('an entry counts once it is whole, and says what it lacks until then', async () => {
  const R = await record();
  assert.deepEqual(SAVED.items.map((e) => { const v = R.value(e, SAVED.money); return v.lacks || v.cents; }), SAVED.values);
});

// Red with gifts counted as income, and with the cut left out of what was paid.
test('a year is summed with gifts apart and the service\'s cut as a cost', async () => {
  const R = await record();
  assert.deepEqual(R.years(SAVED.items), SAVED.years);
  for (const [year, want] of Object.entries(SAVED.sums)) assert.deepEqual(R.sums(SAVED.items, year, SAVED.money), want, year);
});

// Red with the time of day left out, and with those without a day last.
test('the newest stand first, and those without a day before them', async () => {
  const R = await record();
  for (const [year, want] of Object.entries(SAVED.order)) assert.deepEqual(R.ofYear(SAVED.items, year).map((e) => e.id[0]), want, year);
});

// Red with any 32 letters taken for an id.
test('an id that is none is left out, and words are cut to their length', async () => {
  const R = await record();
  const e = { id: 'a'.repeat(32), kind: 'in', who: 'x'.repeat(R.WHO_MAX + 9), why: 'one\ntwo\u0007', zone: 99999 };
  assert.equal(R.clamped({ ...e, id: 'A'.repeat(32) }), null);
  assert.equal(R.clamped({ ...e, id: 'a'.repeat(31) }), null);
  assert.equal(R.clamped({ ...e, kind: 'gift' }), null);
  const kept = R.clamped(e);
  assert.deepEqual([kept.who.length, kept.why, kept.zone], [R.WHO_MAX, 'one\ntwo', 1440]);
});

// ── The page, in a headless browser, with an identity of the test's own ──

const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const SAYS = JSON.parse(fs.readFileSync(path.join(ROOT, 'data/i18n/en.json'), 'utf8')).earnings;
let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page for the identity whose seed is `seed` times 32 (none where it is 0), and what it asked of any server. */
async function open(seed, width = 1280) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const source = `(() => { const own = (n, v) => Object.defineProperty(window, n, { get: () => v, set() {}, configurable: false });
    own('HosKey', { load: async () => ${seed ? `new Uint8Array(32).fill(${seed})` : 'null'}, state: () => 'open' });
    own('getPqIdentity', async () => (${seed} ? { dilithiumPublicHex: 'ab'.repeat(39) + '0${seed}' } : null)); })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  const go = () => browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/earnings` }, sessionId);
  await go();
  const run = async (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  return Object.assign(run, { sid: sessionId, again: go, shot: async () => (await browser.cdp('Page.captureScreenshot', { format: 'png' }, sessionId)).data });
}

/** Does `steps` in order ([id] presses, [id, words] types, ['=words'] presses a button by its words) and tells what the page shows. */
const DO = async (steps) => {
  const wait = async (ok) => { for (let i = 0; i < 100 && !ok(); i++) await new Promise((r) => setTimeout(r, 50)); };
  const $ = (id) => document.getElementById(id);
  await wait(() => $('ea-open') && (!$('ea-open').hidden || !$('ea-locked').hidden));
  for (const [id, words] of steps) {
    if (id[0] === '=') [...document.querySelectorAll('#ea-open button')].find((b) => b.textContent === id.slice(1)).click();
    else if (words === undefined) $(id).click();
    else { $(id).value = words; $(id).dispatchEvent(new Event('input', { bubbles: true })); }
  }
  await new Promise((r) => setTimeout(r, 400));
  const shown = (sel) => [...document.querySelectorAll(sel)].filter((e) => e.offsetParent).map((e) => e.textContent.replace(/\s+/g, ' ').trim());
  return {
    locked: !$('ea-locked').hidden, sums: shown('#ea-sums .n'), list: shown('#ea-list .entry'), says: shown('#ea-list > p'), lacks: shown('#ea-lacks')[0] || '',
    unfinished: shown('#ea-unfinished')[0] || '', fields: shown('#ea-form label'), day: $('ea-day') ? $('ea-day').value : '', years: shown('#ea-years button'),
    wide: Math.max(0, document.documentElement.scrollWidth - document.documentElement.clientWidth), unhinted: [...document.querySelectorAll('#ea-open button, #ea-open input, #ea-open textarea')].filter((e) => !e.closest('[data-i18n-tip]')).length,
  };
};

// Red with a change not written, with a deletion that did not ask, and with one record for every identity.
test('an entry counts as it is typed, and is there again when the page is opened again, under its own key only', { skip }, async () => {
  for (const width of [1280, 412]) {
    const page = await open(1, width);
    const empty = await page(DO, []);
    if (width === 1280) assert.deepEqual([empty.sums, empty.says], [['$0', '$0', '$0', '$0'], [SAYS.empty]]);
    const begun = await page(DO, [['ea-add-in']]);
    assert.ok(begun.day.startsWith(begun.years[0]), 'today');
    assert.equal(begun.lacks, SAYS.lacks_amount);
    assert.ok(!begun.fields.includes(SAYS.worth), 'dollars need no second value');
    const coins = await page(DO, [['ea-who', 'Example Launcher'], ['ea-amount', ' 0.25 '], ['ea-unit', 'sol']]);
    assert.equal(coins.lacks, SAYS.lacks_worth);
    assert.ok(coins.fields.includes(SAYS.worth) && coins.fields.includes(SAYS.read_at));
    const whole = await page(DO, [['ea-worth', '50.01'], ['ea-cut', '1']]);
    assert.deepEqual([whole.lacks, whole.sums, whole.unfinished], ['', ['$50.01', '$0', '$1', '$0'], '']);
    const done = await page(DO, [['=' + SAYS.done]]);
    assert.match(done.list[0], /^Example Launcher\$50\.01 \(0\.25 SOL\)came in/);
    assert.deepEqual([done.wide, done.unhinted], [0, 0]);
    await page.again();
    const later = await page(DO, []);
    assert.deepEqual([later.list, later.sums], [done.list, done.sums]);
    assert.deepEqual((await (await open(2, width))(DO, [])).list, [], 'another identity sees none of it');
    await page.again();
    assert.deepEqual((await page(DO, [])).list, done.list, 'and leaves it where it was');
    await page(DO, [['=Example Launcher'], ['=' + SAYS.delete]]);
    assert.equal((await page(DO, [['=' + SAYS.keep], ['=' + SAYS.delete]])).sums[0], '$50.01', 'asked first');
    const gone = await page(DO, [['=' + SAYS.delete_yes]]);
    assert.deepEqual([gone.list, gone.sums[0]], [[], '$0']);
  }
});

test('without an identity it says it is locked and shows nothing else', { skip }, async () => {
  const told = await (await open(0))(DO, []);
  assert.deepEqual([told.locked, told.sums], [true, []]);
});
