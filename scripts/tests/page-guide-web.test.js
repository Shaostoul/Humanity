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
  const g = document.getElementById('page-guide'), b = document.getElementById('page-guide-tab'), c = document.querySelector('.hos-page.column');
  const r = (e) => { const b = e.getBoundingClientRect(); return [Math.round(b.left), Math.round(b.right)]; };
  const side = [...document.querySelectorAll('.hos-col')].map((e) => e.getBoundingClientRect()).filter((b) => b.width && b.left > innerWidth / 2).map((b) => b.left);
  return { kind: document.documentElement.dataset.guide || '', guide: g && !g.hidden ? r(g) : null, tab: b && !b.hidden ? r(b) : null, column: c ? r(c) : null,
    foot: g && !g.hidden ? Math.round(g.getBoundingClientRect().bottom - document.getElementById('hos-corners-bottom').getBoundingClientRect().top) : 0,
    menu: Math.round(Math.min(document.documentElement.clientWidth, ...side)), sideways: document.documentElement.scrollWidth - document.documentElement.clientWidth };
}

// Seen red 2026-12-24. With the strip started a guide's width before the column's end: "mission at 2560: the guide
// starts at 1367, on the column that ends at 1713". Hung from the window's edge, not the menu's: "library at 2560: the
// guide ends at 2554, the menu starts at 2506". Placed from the left, the browser's scroll bar put it under the menu:
// "library at 2560: the guide ends at 2512, the menu starts at 2506". Down to the window's foot: "mission at 2560: the
// guide runs 48 over the bottom bar". With Fold kept as open: "mission at 1920: pressed twice it shows: guide, guide, guide".
test('3. drawn: clear of the column and the menus, the column still in the middle; Fold leaves the tab, which opens it again', { skip }, async () => {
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
      let last = '';
      const now = await PW.until(() => run(MEASURE), (m) => { const before = last; last = JSON.stringify(m); return m.kind && last === before; }, { every: 150 });
      const say = (what) => faults.push(`${name} at ${width}: ${what}`);
      if (now.kind !== kind) say(`the guide is ${now.kind || 'never placed'}, not ${kind}`);
      if (now.foot > 0) say(`the guide runs ${now.foot} over the bottom bar`);
      if (now.sideways > 0) say(`it scrolls sideways by ${now.sideways}`);
      measured[i]();
      await everyone;
      const middle = (at, when) => { if (at.column && Math.abs(at.column[0] + at.column[1] - width) > 8) say(`the column at ${at.column} is not in the middle${when}`); };
      const clear = (at, part) => {
        if (at[part][1] > at.menu) say(`the ${part} ends at ${at[part][1]}, the menu starts at ${at.menu}`);
        if (at.column && at[part][0] < at.column[1]) say(`the ${part} starts at ${at[part][0]}, on the column that ends at ${at.column[1]}`);
      };
      if (!now.guide === !now.tab) say('the guide and its tab: one of them shows, never both or neither');
      else clear(now, now.guide ? 'guide' : 'tab');
      middle(now, '');
      // Fold folds it and its tab opens it again, whichever shows first, and the keyboard goes along.
      const press = () => {
        const shows = () => { const g = document.getElementById('page-guide'), b = document.getElementById('page-guide-tab'); return g.hidden && !b.hidden ? 'tab' : b.hidden && !g.hidden ? 'guide' : 'neither or both'; };
        const all = [shows()];
        for (let i = 0; i < 2; i++) {
          document.querySelector(all[i] === 'tab' ? '#page-guide-tab' : '#page-guide .hos-button').click();
          all.push(shows());
          if (!document.activeElement.matches('#page-guide-tab, #page-guide .hos-button')) all.push('the keyboard is left behind');
        }
        return all.join(', ');
      };
      const pressed = await run(press), expected = kind === 'folded' ? 'tab, guide, tab' : 'guide, tab, guide';
      if (pressed !== expected) say('pressed twice it shows: ' + pressed);
    };
    const everyone = Promise.all(cases.map((c, i) => new Promise((r) => { measured[i] = r; })));
    await Promise.all(cases.map(one));
  } finally { await browser.close(); server.close(); }
  assert.deepStrictEqual(faults, []);
});

/** Run in the page: whatever has words in the strip the folded guide's tab stands in, all the way down the page. */
function UNDER_THE_TAB() {
  const tab = document.getElementById('page-guide-tab');
  if (!tab || tab.hidden) return ['no tab'];
  const at = tab.getBoundingClientRect(), found = new Set();
  const walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  for (let n = walk.nextNode(); n; n = walk.nextNode()) {
    const e = n.parentElement;
    // Not the page's: the tab itself, the menus along the window's edges and what opens over a page.
    if (!n.data.trim() || !e.checkVisibility({ opacityProperty: true, visibilityProperty: true })) continue;
    if (e.closest('#page-guide-tab, .hub-nav, .hos-col, [class*="hos-corner"], .site-footer, dialog, [popover], [role="dialog"], #hos-error-banner, script, style, noscript')) continue;
    // Words cut off by a box that scrolls sideways or hides what does not fit are not there to be covered.
    let end = Infinity;
    for (let b = e; b && b !== document.body; b = b.parentElement) if (getComputedStyle(b).overflowX !== 'visible') end = Math.min(end, b.getBoundingClientRect().right);
    const range = document.createRange();
    range.selectNodeContents(n);
    for (const r of range.getClientRects()) if (r.width > 1 && Math.min(r.right, end) > at.left + 1 && r.left < at.right - 1) found.add(n.data.trim().slice(0, 40));
  }
  return [...found].slice(0, 3);
}

// Seen red 2026-12-24 with no strip for the tab: six pages, "/market: Refresh" and "/tasks: 0 of 5" among them.
test('4. the tab covers no words, on any page that has a guide', { skip }, async () => {
  const server = await PW.serve(), browser = await PW.openBrowser(), faults = [], seen = [];
  const site = `http://127.0.0.1:${server.address().port}`;
  try {
    const waiting = Object.keys(TOPICS.pages).filter((p) => p !== '/');
    const next = async () => {
      for (let page = waiting.shift(); page; page = waiting.shift()) {
        if (!(await fetch(site + page)).ok) continue; // a page only the app has
        const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
        const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
        const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
        await browser.cdp('Page.enable', {}, sessionId);
        await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 720, deviceScaleFactor: 1, mobile: false }, sessionId);
        // Folded, and with a key, as Chat sends a visitor with none to its read-only page.
        await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `localStorage.setItem('hos_page_guides', '{"${page}":false}'); localStorage.setItem('humanity_key_backup', '{}')` }, sessionId);
        await browser.cdp('Page.navigate', { url: site + page }, sessionId);
        // Until the page says the same three times: its own words come after the menus.
        let last = '';
        const [under] = await PW.until(async () => [await run(UNDER_THE_TAB), await run(() => document.readyState === 'complete' && document.body.innerText.length)],
          (now) => { const before = last; last = JSON.stringify(now); return now[1] && last === before && !last.includes('no tab'); }, { every: 300, limit: 300000 });
        if (under.length) faults.push(`${page}: ${under.join(' | ')}`);
        seen.push(page);
        await browser.cdp('Target.closeTarget', { targetId });
      }
    };
    await Promise.all(Array.from({ length: 6 }, next));
  } finally { await browser.close(); server.close(); }
  assert.ok(seen.length >= 40, 'only these pages were looked at: ' + seen.join(' '));
  assert.deepStrictEqual(faults, []);
});

// Seen red 2027-01-02 on the website before it: the guide was worked out on a phone too ('none' where 'none yet' belongs).
test('5. a phone, which has no room for it, reads nothing of it, until the window is wide (a tablet turned)', { skip }, async () => {
  const server = await PW.serve(), browser = await PW.openBrowser(), asked = [];
  server.on('request', (req) => { if (req.url.startsWith('/data/help/page_guides.json')) asked.push(req.url); });
  try {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    const wide = (width) => browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 915, deviceScaleFactor: 1, mobile: false }, sessionId);
    await browser.cdp('Page.enable', {}, sessionId);
    await wide(412);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/donate` }, sessionId);
    const kind = () => PW.run(browser.cdp, sessionId, () => (document.readyState === 'complete' && document.querySelector('.hub-nav') ? document.documentElement.dataset.guide || 'none yet' : ''));
    assert.strictEqual(await PW.until(kind, (k) => k), 'none yet');
    await new Promise((r) => setTimeout(r, 500));
    assert.deepStrictEqual(asked, [], 'a phone reads the guide it never shows');
    await wide(1280);
    assert.strictEqual(await PW.until(kind, (k) => k !== 'none yet'), 'folded', 'wider, it is there');
  } finally { await browser.close(); server.close(); }
});

// The browser lays the whole page out on the spot before it answers `document.fonts.ready`: on the chat that was a second of a slow
// phone's start (traced 2027-01-02, the menu's mountPhoneBar). The fonts' own event `loadingdone` says the same for nothing.
test('6. nothing that every page loads asks for the fonts in the way that lays the page out', () => {
  for (const dir of ['shared', 'chat']) {
    for (const f of fs.readdirSync(path.join(ROOT, 'web', dir)).filter((n) => n.endsWith('.js'))) {
      const code = fs.readFileSync(path.join(ROOT, 'web', dir, f), 'utf8').replace(/^\s*\/\/.*$/gm, '');
      assert.doesNotMatch(code, /fonts\.ready/, dir + '/' + f);
    }
  }
});
