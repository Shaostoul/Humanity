// A phone held sideways and the four corners (2026-12-22, docs/design/navigation-redesign.md 13.23). A
// phone turned on its side is wide enough for the corners and only 412 tall, 190 with its keyboard up.
// With every page a button (13.22) the corners took two rows above and two below: 192 of those 190, and
// 232 of the 412 on a page with the strip; the text box being typed in was under them, and the buttons
// were 38 wide for a finger that needs 44. Found by `node scripts/phone-web.js` on the Profile page.
//
// Run: node --test scripts/tests/corners-sideways-web.test.js
//
// What it proves, in a headless browser (skipped, saying so, where there is none; CI has one):
//  1. Sideways each bar is one row, the strip under it, every button of both a finger's size.
//  2. With the keyboard up the bar at the bottom and the strip are gone, and come back after it.
//  3. A computer's window keeps its rows.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';

let server = null, browser = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** Profile (a page with a strip) at `width` by each of `heights` in turn: where the bars stand. */
async function bars(width, touch, heights) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setTouchEmulationEnabled', { enabled: touch }, sessionId);
  const size = (height) => browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: touch }, sessionId);
  await size(heights[0]);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/profile` }, sessionId);
  const out = [];
  for (const height of heights) {
    await size(height);
    out.push(await PW.run(browser.cdp, sessionId, async () => {
      for (let i = 0; i < 80 && !document.querySelector('.hos-part'); i++) await new Promise((r) => setTimeout(r, 100));
      await new Promise((r) => setTimeout(r, 400));
      const tall = (q) => { const e = document.querySelector(q); return e ? Math.round(e.getBoundingClientRect().height) : -1; };
      const small = [...document.querySelectorAll('.hos-corner-page, .hos-part')].map((e) => [e.textContent, e.getBoundingClientRect()]).filter(([, r]) => r.width && (r.width < 43.5 || r.height < 43.5)).map(([w, r]) => `${w} ${Math.round(r.width)} x ${Math.round(r.height)}`);
      return { top: tall('.hub-nav'), strip: tall('.hos-parts'), bottom: tall('#hos-corners-bottom'), rows: Math.max(...[...document.querySelectorAll('.hos-corner-rows')].map((e) => e.children.length)), small };
    }));
  }
  await browser.cdp('Target.closeTarget', { targetId });
  return out;
}

// Seen red 2026-12-22 on the corners as built the day before: "one row in each corner, two before".
test('a phone held sideways keeps most of its screen, and with the keyboard up all but the top bar', { skip }, async () => {
  const [open, typing, after] = await bars(915, true, [412, 190, 412]);
  assert.equal(open.rows, 1, 'one row in each corner, two before');
  assert.deepEqual(open.small, [], "every button a finger's size");
  assert.ok(open.top + open.strip + open.bottom <= 150, 'the bars together: ' + (open.top + open.strip + open.bottom));
  assert.deepEqual([typing.strip, typing.bottom], [0, 0], 'the strip and the bottom bar give way to the keyboard');
  assert.deepEqual([after.strip, after.bottom], [open.strip, open.bottom], 'and come back after it');
});

test("a computer's window keeps its rows and its strip", { skip }, async () => {
  const [d] = await bars(1100, false, [800]);
  assert.equal(d.rows, 2, 'two rows of icons where one does not hold them');
  assert.ok(d.strip > 0 && d.bottom > 0, 'the strip and the bottom bar');
});
