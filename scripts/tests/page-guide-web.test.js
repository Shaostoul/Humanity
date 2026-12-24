// Every page's guide stands on the page (2026-12-24, docs/design/page-guides.md). The operator: "Does everything
// have their guide/tutorial built into them? I imagine most should be always visible since we have so much
// screen real estate." The website's half (web/shared/page-guide.js); the app's: src/gui/widgets/page_guide_tests.rs.
//
//   node --test scripts/tests/page-guide-web.test.js
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const ROOT = path.join(__dirname, '..', '..');
const { place, route } = require(path.join(ROOT, 'web', 'shared', 'page-guide.js'));
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const { findBrowser } = require(path.join(ROOT, 'scripts', 'browser-webrtc.js'));
const skip = findBrowser() ? false : 'no Chrome, Edge or Chromium installed';
const SIZES = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'help', 'page_guides.json'), 'utf8'));
const TOPICS = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'help', 'topics.json'), 'utf8'));

test('1. the sizes file names real pages, and an address is read as topics.json writes it', () => {
  for (const p of SIZES.start_folded) assert.ok(TOPICS.pages[p], p + ' in start_folded has no topics');
  assert.deepStrictEqual(['/mission', '/mission/', '/pages/x.html', '/', '/index.html'].map(route), ['/mission', '/mission', '/pages/x', '/', '/']);
});

test('2. beside the column, down the side, over the page or folded, by the room there is', () => {
  const room = { left: 50, right: 2510 };
  assert.strictEqual(place(SIZES, room, { right: 1710 }, true, false).kind, 'strip');
  assert.strictEqual(place(SIZES, room, null, true, false).kind, 'side');
  assert.strictEqual(place(SIZES, room, null, false, false).kind, 'folded');
  assert.strictEqual(place(SIZES, { left: 50, right: 1230 }, { right: 1070 }, true, false).kind, 'folded');
  assert.strictEqual(place(SIZES, { left: 50, right: 1230 }, { right: 1070 }, true, true).kind, 'over');
});

/** Run in the page: where the guide, the column and the page's own room are. */
function MEASURE() {
  const g = document.getElementById('page-guide'), c = document.querySelector('.hos-page.column');
  const r = (e) => { const b = e.getBoundingClientRect(); return [Math.round(b.left), Math.round(b.right)]; };
  const side = [...document.querySelectorAll('.hos-col')].map((e) => e.getBoundingClientRect()).filter((b) => b.width && b.left > innerWidth / 2).map((b) => b.left);
  return { kind: document.documentElement.dataset.guide || '', guide: g && !g.hidden ? r(g) : null, column: c ? r(c) : null,
    foot: g && !g.hidden ? Math.round(g.getBoundingClientRect().bottom - document.getElementById('hos-corners-bottom').getBoundingClientRect().top) : 0,
    menu: Math.round(Math.min(document.documentElement.clientWidth, ...side)), sideways: document.documentElement.scrollWidth - document.documentElement.clientWidth };
}

// Seen red 2026-12-24. With the strip started a guide's width before the column's end: "mission at 2560: the guide
// starts at 1367, on the column that ends at 1713". Hung from the window's edge, not the menu's: "library at 2560: the
// guide ends at 2554, the menu starts at 2506". Placed from the left, the browser's scroll bar put it under the menu:
// "library at 2560: the guide ends at 2512, the menu starts at 2506". Down to the window's foot: "mission at 2560: the
// guide runs 48 over the bottom bar".
test('3. drawn: clear of the column and the menus, the column still in the middle, and a press folds it', { skip }, async () => {
  const server = await PW.serve(), browser = await PW.openBrowser(), faults = [];
  try {
    const cases = [['mission', 1280, 'folded'], ['mission', 1920, 'strip'], ['mission', 2560, 'strip'], ['donate', 2560, 'strip'],
      ['colony', 1280, 'folded'], ['colony', 1920, 'side'], ['library', 2560, 'side'], ['maps', 2560, 'folded']];
    // All at once, each in a tab of its own. The choice is kept for the whole browser, so the presses wait for every
    // tab to have been measured.
    const measured = [];
    const one = async ([name, width, kind], i) => {
      const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
      const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
      const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
      await browser.cdp('Page.enable', {}, sessionId);
      await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1410, deviceScaleFactor: 1, mobile: false }, sessionId);
      await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/${name}` }, sessionId);
      let now = null, last = '';
      for (let i = 0; i < 600; i++) {
        try {
          now = await run(MEASURE);
          if (now.kind && JSON.stringify(now) === last) break;
          last = JSON.stringify(now);
        } catch (e) { /* not there yet */ }
        await new Promise((r) => setTimeout(r, 150));
      }
      const say = (what) => faults.push(`${name} at ${width}: ${what}`);
      if (now.kind !== kind) say(`the guide is ${now.kind || 'never placed'}, not ${kind}`);
      if (now.foot > 0) say(`the guide runs ${now.foot} over the bottom bar`);
      if (now.sideways > 0) say(`it scrolls sideways by ${now.sideways}`);
      measured[i]();
      await everyone;
      if (kind !== 'folded' && now.guide) {
        if (now.guide[1] > now.menu) say(`the guide ends at ${now.guide[1]}, the menu starts at ${now.menu}`);
        if (now.column && now.guide[0] < now.column[1]) say(`the guide starts at ${now.guide[0]}, on the column that ends at ${now.column[1]}`);
        if (now.column && Math.abs(now.column[0] + now.column[1] - width) > 8) say(`the column at ${now.column} is not in the middle`);
        // The Guide button in the top bar folds it, and brings it back.
        const button = () => { const b = document.querySelector('.hos-band-guide'); const was = b.getAttribute('aria-pressed'); b.click(); return [was, b.getAttribute('aria-pressed'), document.getElementById('page-guide').hidden]; };
        const pressed = [await run(button), await run(button)];
        if (JSON.stringify(pressed) !== '[["true","false",true],["false","true",false]]') say('the Guide button: ' + JSON.stringify(pressed));
      }
    };
    const everyone = Promise.all(cases.map((c, i) => new Promise((r) => { measured[i] = r; })));
    await Promise.all(cases.map(one));
  } finally { await browser.close(); server.close(); }
  assert.deepStrictEqual(faults, []);
});
