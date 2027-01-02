// A price over time on the website (web/shared/candle-chart.js, docs/design/price-chart.md), tried on the Theme page's
// made-up price. The app's twin is src/gui/widgets/candle_chart_tests.rs; the sums are held by candles.test.js.
//
// Run: node --test scripts/tests/candle-chart-web.test.js
//
// What it proves:
//  1. On a computer and on a phone all of it is there and nothing stands past the edge; a candle that ended higher is hollow
//     and one that ended lower is filled, in one color; what is not known is hatched and said.
//  2. Pointing and the arrow keys read one candle after the other in words, and leaving goes back to the newest.
//  3. Closer, Further, Whole and dragging go through the time, never past what there is.
//  4. Another stretch brings its own candles, and a line leaves the candles out but not the gap.
//
// Runs the page in a headless browser and skips, saying so, where there is none. CI has one.
// Each was seen red on a copy of web/ (HOS_WEB_DIR): 1 with `.up` filled like `.down`, 2 with leaving changing nothing
// , 3 with the drag's sign turned round, 4 with one polyline through every price.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The Theme page's Maps and charts with the made-up price on screen; returns what runs code in it. */
async function open(width) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/theme#charts` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  await run(() => new Promise((done) => {
    const look = () => (document.querySelector('#price-sample .candle-plot svg text') ? done() : setTimeout(look, 30));
    look();
  }));
  await run(() => document.querySelector('#price-sample .candle-plot').scrollIntoView({ block: 'center' }));
  run.mouse = (type, x, y) => browser.cdp('Input.dispatchMouseEvent', { type, x, y, pointerType: 'mouse', ...(type === 'mouseMoved' ? {} : { button: 'left', clickCount: 1 }) }, sessionId);
  run.key = async (key) => { for (const type of ['keyDown', 'keyUp']) await browser.cdp('Input.dispatchKeyEvent', { type, key, code: key }, sessionId); };
  run.plot = () => run(() => { const r = document.querySelector('#price-sample .candle-plot').getBoundingClientRect(); return { x: r.x, y: r.y, width: r.width, height: r.height }; });
  run.told = () => run(() => document.querySelector('#price-sample .candle-told').textContent);
  /** Press the button that says the words of `key`. */
  run.press = (key) => run((key) => {
    const words = window.i18n.t(key);
    [...document.querySelectorAll('#price-sample button')].find((b) => b.textContent.trim() === words).click();
    return new Promise((done) => setTimeout(done, 60));
  }, key);
  /** What stands under the prices: the marks of the time. */
  run.times = () => run(() => [...document.querySelectorAll('#price-sample .candle-plot .under')].map((t) => t.textContent));
  return run;
}

for (const width of [1280, 412]) {
  test(`at ${width} wide all of it is there, hollow and filled, and nothing stands past the edge`, { skip }, async () => {
    const run = await open(width);
    await run.press('chart.last_0d');
    const d = await run(() => {
      const box = document.querySelector('#price-sample'), edge = box.getBoundingClientRect();
      const t = window.i18n.t, said = box.textContent;
      const fill = (sel) => getComputedStyle(box.querySelector(`.candle-plot ${sel}`));
      return {
        missing: ['candles', 'line', 'one', 'all', 'last_0d', 'last_1d', 'step', 'key_up', 'key_down', 'key_unknown', 'key_last', 'traded', 'closer', 'further', 'whole'].filter((k) => !said.includes(t(`chart.${k}`))),
        past: [...box.querySelectorAll('*')].filter((e) => { const r = e.getBoundingClientRect(); return r.width && !e.closest('.candle-plot') && (r.right > edge.right + 1 || r.left < edge.left - 1); }).map((e) => e.className),
        words: [...box.querySelectorAll('.candle-plot text')].filter((e) => { const r = e.getBoundingClientRect(); return r.right > edge.right + 1 || r.left < edge.left - 1; }).map((e) => e.textContent),
        up: fill('.up').fill, down: fill('.down').fill, upLine: fill('.up').stroke, downLine: fill('.down').stroke,
        sideways: document.documentElement.scrollWidth - innerWidth,
      };
    });
    assert.deepEqual(d.missing, []);
    assert.deepEqual([d.past, d.words, d.sideways > 0], [[], [], false], 'nothing past the edge');
    assert.notEqual(d.up, d.down, 'hollow and filled');
    assert.equal(d.upLine, d.downLine, 'one color for both');
  });
}

test('pointing and the arrow keys read one candle in words, and leaving goes back to the newest', { skip }, async () => {
  const run = await open(1280);
  const newest = await run.told();
  const at = await run.plot();
  await run.mouse('mouseMoved', at.x + at.width * 0.4, at.y + at.height * 0.4);
  const pointed = await run.told();
  assert.notEqual(pointed, newest);
  for (const key of ['first', 'most', 'least', 'end', 'traded']) assert.ok(pointed.includes(await run((k) => window.i18n.t(`chart.${k}`), key)), key);
  await run.mouse('mouseMoved', at.x + at.width / 2, at.y - 200);
  assert.equal(await run.told(), newest, 'the newest again');

  await run(() => document.querySelector('#price-sample .candle-plot').focus());
  await run.key('ArrowLeft');
  const before = await run.told();
  assert.notEqual(before, newest, 'the one before it');
  await run.key('ArrowRight');
  assert.equal(await run.told(), newest);
  await run.key('ArrowRight');
  assert.equal(await run.told(), newest, 'there is none after it');
});

test('closer, whole and dragging go through the time and stop at its ends', { skip }, async () => {
  const run = await open(1280);
  const whole = await run.times();
  await run.press('chart.closer');
  await run.press('chart.closer');
  const close = await run.times();
  assert.notDeepEqual(close, whole);
  const newest = await run.told();

  const at = await run.plot();
  const y = at.y + at.height * 0.4;
  const drag = async (by) => {
    const x = at.x + at.width / 2;
    await run.mouse('mouseMoved', x, y);
    await run.mouse('mousePressed', x, y);
    for (let n = 1; n <= 5; n++) await run.mouse('mouseMoved', x + (by * n) / 5, y);
    await run.mouse('mouseReleased', x + by, y);
    await run.mouse('mouseMoved', x, at.y - 200);
  };
  await drag(-300);
  assert.deepEqual(await run.times(), close, 'nothing lies after the newest');
  await drag(300);
  assert.notDeepEqual(await run.times(), close, 'to the right goes back in time');
  assert.equal(await run.told(), newest, 'the words still tell the newest');
  await run.press('chart.whole');
  assert.deepEqual(await run.times(), whole);
});

test('another stretch has its own candles, and a line leaves the gap open', { skip }, async () => {
  const run = await open(1280);
  const week = await run.told();
  await run.press('chart.last_1d');
  const day = await run.told();
  assert.notEqual(day, week);
  const steps = await run(() => [...document.querySelectorAll('#price-sample .candle-choice button')].map((b) => [b.textContent.trim(), b.getAttribute('aria-pressed')]));
  assert.deepEqual(steps.filter((s) => s[1] === 'true').map((s) => s[0]), ['5 minutes'], JSON.stringify(steps));

  await run.press('chart.last_0d');
  await run.press('chart.line');
  const d = await run(() => ({
    runs: document.querySelectorAll('#price-sample .candle-plot .line').length,
    hollow: document.querySelectorAll('#price-sample .candle-plot .up').length,
    gap: document.querySelectorAll('#price-sample .candle-plot .hatch').length,
  }));
  assert.ok(d.runs > 1 && d.gap > 0, `no line across what is not known: ${JSON.stringify(d)}`);
  assert.equal(d.hollow, 0);
});
