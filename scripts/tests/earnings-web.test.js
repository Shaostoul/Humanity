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

// Red with the wallets counted as one, with coins taking their place by the day they were moved, with the anniversary
// itself counted as more than a year, with every piece's cost rounded on its own, and with a gift's gain told.
test('coins that leave a wallet are those first acquired, and say what they had cost', async () => {
  const R = await record();
  const { items, values, origins, sums } = SAVED.coins;
  assert.deepEqual(items.map((e) => { const v = R.value(e, SAVED.money); return v.lacks || v.cents; }), values);
  assert.deepEqual(Object.fromEntries(R.origins(items, SAVED.money)), origins);
  for (const [year, want] of Object.entries(sums)) assert.deepEqual(R.sums(items, year, SAVED.money), want, year);
});

// Red with a name that begins with "=" left as it is, with quotes not doubled, with the clock's minutes added to UTC and not
// taken off, and with a gift's cost told.
test('a year is told to a tax adviser in the same tables as in the app', async () => {
  const T = await import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'earnings-tables.js')));
  const say = (key, vars = {}) => key + Object.entries(vars).map(([k, v]) => `{${k}=${v}}`).join('');
  for (const [name, items] of [['coins', SAVED.coins.items], ['items', SAVED.items]]) assert.deepEqual(T.files(items, '2027', SAVED.money, say), SAVED.files[name], name);
});

// Red with what was written down for that day left out of account, and with the 31st itself counted to the year before.
test('the end of a year asks once what was left unclaimed, where coins were earned', async () => {
  const R = await record();
  const B = await import(pathToFileURL(path.join(ROOT, 'web', 'shared', 'server-books.js')));
  for (const [day, want] of Object.entries(SAVED.coins.year_end)) assert.deepEqual(R.yearEndOpen(SAVED.coins.items, B.parseDate(day), SAVED.money), want, day);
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
const WORDS = JSON.parse(fs.readFileSync(path.join(ROOT, 'data/i18n/en.json'), 'utf8'));
const SAYS = WORDS.earnings;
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
  const wait = async (ok) => { for (let i = 0; i < 2400 && !ok(); i++) await new Promise((r) => setTimeout(r, 50)); };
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
    unfinished: shown('#ea-unfinished')[0] || '', gain: shown('#ea-gain')[0] || '', unknown: shown('#ea-gain-unknown')[0] || '', from: shown('#ea-from p'), yearEnd: shown('#ea-year-end p')[0] || '', fields: shown('#ea-form label'), day: $('ea-day') ? $('ea-day').value : '', years: shown('#ea-years button'),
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

// Red with the lines under the open entry not painted again as it is typed, with the gain left out of the list, and with
// "Nothing was left" kept without its 0.
test('coins sold find the entry they came from, and the end of a year asks what was left unclaimed', { skip }, async () => {
  for (const [seed, width] of [[3, 1280], [4, 412]]) {
    const page = await open(seed, width);
    const last = Number((await page(DO, [])).years[0]) - 1;
    const fee = await page(DO, [['ea-add-in'], ['ea-day', `${last}-03-01`], ['ea-who', 'Example Launcher'], ['=' + WORDS.books.kind_commission], ['ea-amount', '1'], ['ea-unit', 'SOL'], ['ea-worth', '100']]);
    assert.match(fee.yearEnd, /^Was a fee in coins left unclaimed on /);
    const none = await page(DO, [['=' + SAYS.year_end_none]]);
    assert.deepEqual([none.yearEnd, none.list[0], none.fields], ['', `${SAYS.unnamed}0 SOL${SAYS.tag_waiting}31 December ${last}`, []]);
    const sale = await page(DO, [['ea-add-sold'], ['ea-day', `${last}-06-01`], ['ea-who', 'Example Exchange'], ['ea-amount', '0.4'], ['ea-unit', 'sol'], ['ea-worth', '51'], ['ea-cut', '1'], [`=${last}`]]);
    assert.match(sale.from[0], /^0\.4 SOL came from Example Launcher on 1 March \d+, worth \$40 then\.$/);
    assert.equal(sale.from[1], 'gain $10');
    assert.match(sale.gain, /gain \$10\. Of that, .* gain \$0\.$/);
    const more = await page(DO, [['ea-amount', '1.2']]);
    assert.deepEqual([more.from.length, more.from[2].includes('0.2 SOL'), more.unknown], [3, true, SAYS.gain_unknown.one.replace('{{n}}', '1')]);
    const done = await page(DO, [['ea-amount', '0.4'], ['=' + SAYS.done]]);
    assert.ok(done.list.some((e) => /^Example Exchange\$51 \(0\.4 SOL\)soldgain \$10/.test(e)), done.list.join(' | '));
    // The year in one file, as the browser was handed it: its parts are stored as they are, so its words can be read.
    const saved = await page(async () => {
      let blob = null;
      const own = URL.createObjectURL;
      URL.createObjectURL = (b) => { blob = b; return own.call(URL, b); };
      HTMLAnchorElement.prototype.click = function click() { window.pressed = this.download; };
      document.getElementById('ea-save').click();
      while (document.getElementById('ea-saved').hidden) await new Promise((r) => setTimeout(r, 20));
      return { name: window.pressed, text: await blob.text(), says: document.getElementById('ea-saved').textContent, shown: !document.getElementById('ea-saved').hidden };
    });
    assert.deepEqual([saved.name, saved.shown, saved.says], [`earnings-${last}.zip`, true, SAYS.saved.replace('{{path}}', `earnings-${last}.zip`)]);
    for (const words of [SAYS.save_all + '.csv', SAYS.save_coins + '.csv', 'Example Launcher', WORDS.books.kind_commission, '10.00']) assert.ok(saved.text.includes(words), words);
    const moved = await page(DO, [['ea-add-sold'], ['=' + SAYS.kind_moved], ['ea-amount', '0.1'], ['ea-unit', 'SOL']]);
    assert.deepEqual([moved.lacks, moved.fields.includes(SAYS.worth_sold), moved.fields.includes(SAYS.wallet_into)], [SAYS.lacks_wallets, false, true]);
    const named = await page(DO, [['ea-into', 'Exchange']]);
    assert.deepEqual([named.lacks, named.wide, named.unhinted], ['', 0, 0]);
  }
});

// Red with the id not bound into the seal, with the kept file left behind after a yes, with Remove deleting at once, with
// the limit gone, and with the kept files left out of the year's file.
test('a file is kept sealed with its entry, goes into the year\'s file, and is deleted only after a yes', { skip }, async () => {
  const page = await open(6, 412);
  const last = Number((await page(DO, [])).years[0]) - 1;
  await page(DO, [['ea-add-cost'], ['ea-day', `${last}-02-03`], ['ea-who', 'Example Hosting'], ['ea-amount', '24.99'], [`=${last}`]]);
  const got = await page(async () => {
    const $ = (id) => document.getElementById(id);
    const until = async (ok) => { for (let n = 0; n < 6000; n++) { const v = await ok(); if (v) return v; await new Promise((r) => setTimeout(r, 20)); } throw new Error(`waited in vain: ${ok}`); };
    const press = (words) => [...document.querySelectorAll('#ea-files button')].find((b) => b.textContent === words).click();
    const SAYS = window.i18n.t.bind(window.i18n);
    const db = await new Promise((resolve, reject) => { const r = indexedDB.open('humanity_earnings', 1); r.onsuccess = () => resolve(r.result); r.onerror = () => reject(r.error); });
    const rows = () => new Promise((resolve) => { const r = db.transaction('parts').objectStore('parts').getAll(); r.onsuccess = () => resolve(r.result.filter((x) => x.scope.includes(':file-'))); });
    let blob = null;
    const own = URL.createObjectURL;
    URL.createObjectURL = (b) => { blob = b; return own.call(URL, b); };
    HTMLAnchorElement.prototype.click = function click() { window.pressed = this.download; };
    const choose = (...files) => {
      const t = new DataTransfer();
      for (const f of files) t.items.add(f);
      const pick = document.querySelector('#ea-files input[type=file]');
      pick.files = t.files;
      pick.dispatchEvent(new Event('change'));
    };
    const out = {};
    choose(new File(['a bill of 24.99'], 'bill.pdf'), new File([new Uint8Array(25 * 1024 * 1024 + 1)], 'film.mp4'));
    await until(() => document.querySelector('#ea-files .hos-alert'));
    out.files = [...document.querySelectorAll('#ea-files .file')].map((p) => p.textContent);
    out.told = document.querySelector('#ea-files .hos-alert').textContent;
    const kept = await rows();
    out.sealed = [kept.length, new TextDecoder().decode(kept[0].ct).includes('bill')];
    press(SAYS('earnings.file_save'));
    await until(() => blob);
    out.copy = [window.pressed, await blob.text()];
    blob = null;
    $('ea-save').click();
    await until(() => !$('ea-saved').hidden);
    out.zip = await blob.text();
    out.without = $('ea-without').hidden;
    // The same bytes under another id do not open: no kept file can stand in another's place.
    const write = (row) => new Promise((resolve) => { const x = db.transaction('parts', 'readwrite'); x.objectStore('parts').put(row); x.oncomplete = resolve; });
    choose(new File(['another'], 'receipt.jpg'));
    const two = await until(async () => { const r = await rows(); return r.length === 2 && r; });
    await until(() => document.querySelectorAll('#ea-files .file').length === 2);
    await write({ ...kept[0], scope: two.find((r) => r.scope !== kept[0].scope).scope });
    $('ea-save').click();
    await until(() => !$('ea-without').hidden);
    out.missing = $('ea-without').textContent;
    press(SAYS('earnings.file_remove'));
    out.asked = [document.querySelectorAll('#ea-files .row').length, (await rows()).length, $('ea-files').textContent.includes(SAYS('earnings.file_ask', { name: 'bill.pdf' }))];
    press(SAYS('earnings.delete_yes'));
    await until(async () => (await rows()).length === 1);
    out.left = [...document.querySelectorAll('#ea-files .file')].map((p) => p.textContent);
    out.unhinted = [...document.querySelectorAll('#ea-files button, #ea-files input')].filter((b) => !b.dataset.tipDesc).length;
    out.wide = document.documentElement.scrollWidth - document.documentElement.clientWidth;
    return out;
  });
  assert.deepEqual([got.files, got.told], [['bill.pdf'], SAYS.file_too_big.replace('{{name}}', 'film.mp4').replace('{{max}}', '25')]);
  assert.deepEqual([got.sealed, got.copy], [[1, false], ['bill.pdf', 'a bill of 24.99']]);
  assert.ok(got.zip.includes(`${SAYS.save_proofs}/${last}-02-03 bill.pdf`) && got.zip.includes('a bill of 24.99') && got.without);
  assert.equal(got.missing, SAYS.save_without.replace('{{names}}', `${last}-02-03 receipt.jpg`));
  assert.deepEqual([got.asked, got.left, got.unhinted, got.wide], [[2, 2, true], ['receipt.jpg'], 0, 0]);
  await page(DO, [['=' + SAYS.delete]]);
  const end = await page(() => document.getElementById('ea-end').textContent);
  assert.ok(end.includes(SAYS.files_go_too), end);
});

test('without an identity it says it is locked and shows nothing else', { skip }, async () => {
  const told = await (await open(0))(DO, []);
  assert.deepEqual([told.locked, told.sums], [true, []]);
});
