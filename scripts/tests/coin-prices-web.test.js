// What a coin traded for, in the report of "Check a coin" on the Donate page (web/shared/coin-prices.js,
// docs/design/price-chart.md, rung 3). The desktop's twin is held by src/gui/pages/coin_check_tests.rs; the chart itself by
// candle-chart-web.test.js.
//
// Run: node --test scripts/tests/coin-prices-web.test.js
//
// What it proves:
//  1. On a computer and on a phone the chart stands under the coin's name and over the first answer, with the notice of who
//     earns from the coin above it, and nothing stands past the edge. The server is asked for the coin and a stretch of time.
//  2. Where there is no chart one line says why, and of a coin with no known price the part is not there.
//  3. The first prices come by themselves once the server has read them; prices that do not come later leave the older ones.
//  4. From when every trade was read is told, and from when single prices before that were looked up.
//  5. Prices looked up one by one are dots where there is room for them, else a thin line; one that stands alone keeps its dot.
//  6. Another coin gets a chart of its own.
//
// Runs the page in a headless browser and skips, saying so, where there is none. CI has one. Each was seen red on a copy of
// web/ (HOS_WEB_DIR): 1 with
// the chart's place under the answers, 2 with the part never hidden, 3 without asking again soon and with every answer taken in,
// 4 with the second sentence left out, 5 with a dot for every
// price, 6 with the chart kept when the coin changes.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const REPORT = JSON.parse(fs.readFileSync(path.join(ROOT, 'tests', 'fixtures', 'coins', 'reports', 'pump-fee-to-github.json'), 'utf8'));
const OTHER = '2b1kV6DkPAnxd5ixfnxCpjxmKwqjjaYmCZfHsFu24GXo';

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/**
 * The Donate page with "Check a coin" open on its example. The server is a stand-in in the page: `window.past` is what it
 * says of old prices, { why } or a made-up week; what it was asked stands in `window.asked`.
 */
async function open(width, past) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const source = `(() => {
    window.asked = []; window.past = ${JSON.stringify(past)}; window.fast = false;
    const fetched = window.fetch, wait = window.setTimeout;
    window.setTimeout = (f, ms, ...more) => wait(f, ms === 15000 && window.fast ? 20 : ms, ...more);
    const say = (result) => new Response(JSON.stringify({ result }), { status: 200, headers: { 'Content-Type': 'application/json' } });
    window.fetch = async (url, init) => {
      if (url === '/api/v2/coin/check') return say({ ...${JSON.stringify(REPORT)}, address: JSON.parse(init.body).address });
      if (url !== '/api/v2/coin/prices') return fetched(url, init);
      const body = JSON.parse(init.body);
      window.asked.push(body);
      if (typeof window.past === 'number') return new Response('{}', { status: window.past });
      if (window.past.why) return say(window.past);
      const { from, gathered, madeUp } = await import('/shared/candles.js');
      const now = Math.floor(Date.now() / 1000), all = madeUp(body.step < 3600 ? body.step : 3600, 168, now);
      if (window.past.hours) { // single prices, so many hours of them and one alone
        const prices = Array.from({ length: window.past.hours }, (_, n) => [now - (window.past.hours - n + 1) * 3600, 1 + n % 5]);
        return say({ series: { step: body.step, candles: [], known: [], prices: [[prices[0][0] - 9 * 3600, 2], ...prices], apart: 7200 }, since: prices[0][0] - 9 * 3600, each: null, coins: 1000000 });
      }
      return say({ series: gathered(body.range ? from(all, now - body.range) : all, body.step), since: now - 168 * 3600, each: now - (window.past.each || 168) * 3600, coins: 1000000 });
    };
  })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/donate` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  /** Until `fn` gives something true in the page, which is its answer. */
  run.until = async (fn, arg) => {
    for (let n = 0; n < 300; n++) {
      const got = await run(fn, arg).catch(() => null);
      if (got) return got;
      await new Promise((done) => setTimeout(done, 50));
    }
    throw new Error(`never came: ${fn}`);
  };
  await run.until(() => window.CoinPrices && document.readyState === 'complete');
  await run(() => document.getElementById('coin-bar').click());
  await run.until(() => window.asked.length && document.querySelector('.coin-facts-past > section'));
  run.shot = async (file) => {
    await run(() => { document.querySelector('#coin-report h3').scrollIntoView({ behavior: 'instant' }); return new Promise((done) => setTimeout(done, 300)); });
    fs.writeFileSync(file, Buffer.from((await browser.cdp('Page.captureScreenshot', { format: 'png' }, sessionId)).data, 'base64'));
  };
  return run;
}
const drawn = () => !!document.querySelector('.coin-facts-past .candle-plot svg text');
/** The one line that stands for the chart, or nothing where the part is not shown. */
const line = () => { const p = document.querySelector('.coin-facts-past p'); return p.offsetParent ? p.textContent : ''; };

for (const width of [1280, 412]) {
  test(`at ${width} wide the chart stands under the coin's name, with who earns from it above`, { skip }, async () => {
    const run = await open(width, {});
    await run.until(drawn);
    if (process.env.HOS_SHOT) await run.shot(path.join(process.env.HOS_SHOT, `coin-${width}.png`));
    const d = await run(() => {
      const box = document.querySelector('.coin-facts-past'), edge = document.getElementById('coin-told').getBoundingClientRect();
      const top = (sel) => document.querySelector(`#coin-report ${sel}`).getBoundingClientRect().top;
      const t = window.i18n.t;
      return {
        order: [top('.coin-facts-notice'), top('.coin-facts-ticker'), top('h3'), top('.candle-plot'), top('.coin-facts > section')],
        missing: [t('coin_check.past.title'), t('chart.all'), t('chart.candles'), t('chart.key_last')].filter((w) => !box.textContent.includes(w)),
        since: box.querySelector('.means').textContent.startsWith(t('coin_check.past.since').split('{{')[0]),
        waiting: box.querySelector('p').offsetParent !== null,
        past: [...box.querySelectorAll('*')].filter((e) => { const r = e.getBoundingClientRect(); return r.width && (r.right > edge.right + 1 || r.left < edge.left - 1); }).map((e) => e.outerHTML.slice(0, 80)),
        sideways: document.documentElement.scrollWidth > innerWidth,
        wide: box.querySelector('.candle-plot svg').getBoundingClientRect().width / box.getBoundingClientRect().width,
        asked: window.asked,
      };
    });
    assert.deepStrictEqual(d.order, [...d.order].sort((a, b) => a - b), 'notice, name, chart, answers');
    assert.deepStrictEqual([d.missing, d.since, d.waiting, d.past, d.sideways], [[], true, false, [], false]);
    assert.ok(d.wide > 0.95, `as wide as there is room: ${d.wide}`);
    assert.deepStrictEqual(d.asked, [{ address: REPORT.address, range: 7 * 86400, step: 3600 }], 'the coin and the stretch, and nothing about who asks');
  });
}

test('where there is no chart one line says why, and no known price leaves the part out', { skip }, async () => {
  const run = await open(412, { why: 'no_server' });
  const words = (key) => run((key) => window.i18n.t(key), key);
  for (const [past, key] of [[{ why: 'no_server' }, 'coin_check.past.no_server'], [{ why: 'full' }, 'coin_check.past.full'], [{ why: 'reading' }, 'coin_check.past.reading'], [{ why: 'something newer' }, 'chart.no_answer'], [502, 'chart.no_answer'], [{ why: 'no_price' }, ''], [404, '']]) {
    const before = await run((past) => { window.past = past; CoinPrices.show(document.querySelector('.coin-facts-past'), window.asked[0].address); return window.asked.length; }, past);
    await run.until((before) => window.asked.length > before && !document.querySelector('.candle-chart').hasAttribute('aria-busy'), before - 1);
    assert.deepStrictEqual([await run(line), await run(() => document.querySelector('.candle-chart').offsetParent === null), await run(() => document.querySelector('.coin-facts-past section').hidden)], [key && await words(key), true, !key], JSON.stringify(past));
  }
});

test('the first prices come by themselves, and prices that do not come later leave the older ones', { skip }, async () => {
  const run = await open(1280, { why: 'reading' });
  assert.ok(!(await run(drawn)));
  await run(() => { window.fast = true; CoinPrices.show(document.querySelector('.coin-facts-past'), window.asked[0].address); });
  await run.until(() => window.asked.length > 3); // it goes on asking
  await run(() => { window.past = {}; });
  await run.until(drawn);
  for (const why of ['reading', 'no_price']) {
    const before = await run((why) => { window.past = { why }; window.fast = false; CoinPrices.show(document.querySelector('.coin-facts-past'), window.asked[0].address); return window.asked.length; }, why);
    await run.until((before) => window.asked.length >= before && !document.querySelector('.candle-chart').hasAttribute('aria-busy'), before);
    assert.deepStrictEqual([await run(drawn), await run(line), await run(() => document.querySelector('.candle-chart').offsetParent !== null)], [true, '', true], why);
  }
});

test('from when every trade was read is told, and from when single prices before that were looked up', { skip }, async () => {
  const run = await open(1280, {});
  await run.until(drawn);
  const said = () => document.querySelector('.coin-facts-past .means').textContent;
  const before = (await run(() => window.i18n.t('coin_check.past.before'))).split('{{')[0];
  assert.ok(!(await run(said)).includes(before));
  await run(() => { window.past = { each: 24 }; CoinPrices.show(document.querySelector('.coin-facts-past'), window.asked[0].address); });
  await run.until((before) => document.querySelector('.coin-facts-past .means').textContent.includes(before), before);
  const now = Math.floor(Date.now() / 1000), day = (at) => `${new Date(at * 1000).getDate()} `;
  const words = await run(said);
  assert.ok(words.includes(`since ${day(now - 86400)}`) && words.includes(`back to ${day(now - 168 * 3600)}`), words);
});

test('prices looked up one by one are dots where there is room, else a thin line, and one alone keeps its dot', { skip }, async () => {
  const run = await open(1280, { hours: 20 });
  await run.until(drawn);
  const count = () => run(() => ['circle.dot:not([r="4"])', 'path.between'].map((sel) => document.querySelectorAll(`.coin-facts-past .candle-plot ${sel}`).length));
  assert.deepStrictEqual(await count(), [21, 19]);
  await run(() => { window.past = { hours: 140 }; CoinPrices.show(document.querySelector('.coin-facts-past'), window.asked[0].address); });
  await run.until(() => document.querySelectorAll('.coin-facts-past .candle-plot path.between').length === 139);
  assert.deepStrictEqual(await count(), [1, 139]);
});

test('another coin gets a chart of its own', { skip }, async () => {
  const run = await open(1280, {});
  await run.until(drawn);
  await run((other) => { window.was = document.querySelector('.candle-chart'); window.past = { why: 'full' }; document.getElementById('coin-address').value = other; document.getElementById('coin-go').click(); }, OTHER);
  await run.until((other) => window.asked.at(-1).address === other && document.querySelector('.candle-chart') !== window.was && !document.querySelector('.candle-chart').hasAttribute('aria-busy'), OTHER);
  assert.deepStrictEqual([await run(line), await run(() => document.querySelectorAll('.candle-chart').length)], [await run(() => window.i18n.t('coin_check.past.full')), 1]);
});
