// The website's single-column pages stand in the middle (2026-12-23). The operator, of Mission in a window 1280
// wide and 1410 tall, its words hard against the left menu: "Can we center the block here? I imagine this'll make
// a lot of the other pages look better too. I guess we'd call this a single column page?"
//
// The rule is .hos-page.column in web/shared/theme.css, its width the theme's --column-width; which pages take
// it is the first table of docs/PAGES.md's "Single-column pages", read here, so a page added to the table is
// measured and one that lost the class fails. The app's half: src/gui/widgets/single_column_tests.rs.
//
//   node --test scripts/tests/single-column-web.test.js
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const { findBrowser } = require(path.join(ROOT, 'scripts', 'browser-webrtc.js'));
const skip = findBrowser() ? false : 'no Chrome, Edge or Chromium installed';

/** The Website column of the table "The pages that are one column" (docs/PAGES.md). */
function pages() {
  const doc = fs.readFileSync(path.join(ROOT, 'docs', 'PAGES.md'), 'utf8').replace(/\r\n/g, '\n');
  const from = doc.indexOf('### The pages that are one column\n'), to = doc.indexOf('### The pages that are not, and why\n');
  assert.ok(from > 0 && to > from, 'docs/PAGES.md has the two tables');
  return doc.slice(from, to).split('\n').filter((l) => /^\| /.test(l) && !/^\| Page /.test(l))
    .map((l) => (l.split('|')[3].match(/`([^`]+)`/) || [])[1]).filter(Boolean);
}

/** Run in the page: where the column stands in the room the corner menus leave it, and what sticks out of it. */
function MEASURE() {
  const n = (v) => Math.round(v * 10) / 10;
  const frame = document.querySelector('.hos-page.column');
  if (!frame) return { missing: true };
  const css = getComputedStyle(frame), f = frame.getBoundingClientRect(), b = document.body.getBoundingClientRect(), bs = getComputedStyle(document.body);
  const room = { l: b.left + parseFloat(bs.paddingLeft) + parseFloat(bs.borderLeftWidth), r: b.right - parseFloat(bs.paddingRight) - parseFloat(bs.borderRightWidth) };
  const col = { l: f.left + parseFloat(css.paddingLeft), r: f.right - parseFloat(css.paddingRight) };
  // The corner menus at the sides, as they are drawn: the column's room must be what they leave.
  const sides = [...document.querySelectorAll('.hos-col')].map((e) => e.getBoundingClientRect()).filter((r) => r.width);
  const menus = { l: Math.max(0, ...sides.filter((r) => r.left < innerWidth / 2).map((r) => r.right)), r: Math.min(document.documentElement.clientWidth, ...sides.filter((r) => r.left > innerWidth / 2).map((r) => r.left)) };
  // A folded guide's tab has a strip of its own, and the page gives as much on the left (shared/page-guide.js).
  const guide = document.getElementById('page-guide-tab');
  if (guide && !guide.hidden) { menus.l += guide.offsetWidth; menus.r -= guide.offsetWidth; }
  // The page's title stands in the column, whether or not the column is where it should be.
  const title = document.querySelector('h1'), t = title && title.offsetWidth ? title.getBoundingClientRect() : null;
  // Words drawn outside the column: anything of the page's own that is not fixed over it.
  const out = [], walk = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  const shell = '.hub-nav, .site-footer, .hos-wip-strip, .hos-corners-bottom, .hos-corners-tint, .hos-corners-ground, .hos-col, #page-tabs, .hos-page-tabs, .hos-skip-link, #hos-help-toggle, script, style, noscript, template';
  while (walk.nextNode()) {
    const e = walk.currentNode.parentElement;
    if (!walk.currentNode.data.trim() || !e || e.closest(shell) || e.closest('[class*="hos-strip"]')) continue; // the row naming the server is the menu's (shared/server-strip.js)
    let fixed = false, hidden = false;
    for (let p = e; p && p !== document.body; p = p.parentElement) { const s = getComputedStyle(p); if (s.position === 'fixed') fixed = true; if (s.visibility === 'hidden' || s.display === 'none' || s.opacity === '0') hidden = true; }
    if (fixed || hidden) continue;
    const range = document.createRange(); range.selectNodeContents(walk.currentNode);
    for (const r of range.getClientRects()) {
      if (r.width < 2 || r.height < 2 || (r.left >= col.l - 1 && r.right <= col.r + 1)) continue;
      // Words an element cuts at its own edge with an ellipsis reach on past it unseen.
      let cut = false; for (let p = e; p && p !== frame; p = p.parentElement) { if (getComputedStyle(p).overflowX !== 'visible') { const c = p.getBoundingClientRect(); if (c.left >= col.l - 1 && c.right <= col.r + 1) cut = true; } }
      if (!cut && out.length < 3) out.push(walk.currentNode.data.trim().slice(0, 40) + ' ' + n(r.left) + ' to ' + n(r.right) + ' in ' + e.tagName + '.' + e.className);
    }
  }
  return { width: innerWidth, client: document.documentElement.clientWidth, bar: document.documentElement.dataset.topbar || '',
    left: n(col.l - room.l), right: n(room.r - col.r), wide: n(col.r - col.l), most: n(parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--column-width')) * parseFloat(getComputedStyle(document.documentElement).fontSize)),
    room: [n(room.l), n(room.r)], menus: [n(menus.l), n(menus.r)], title: t ? [n(t.left), n(t.right)] : null, col: [n(col.l), n(col.r)], sideways: document.documentElement.scrollWidth - document.documentElement.clientWidth, out };
}

/** Each of `names` opened at each of `widths` by `tall`; `phone` answers as a phone does. */
async function look(names, widths, tall, phone) {
  const server = await PW.serve(), browser = await PW.openBrowser(), got = [];
  try {
    for (const name of names) {
      const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
      const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
      const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
      await browser.cdp('Page.enable', {}, sessionId);
      const size = (w) => (phone ? PW.emulate(browser.cdp, sessionId, w, tall) : browser.cdp('Emulation.setDeviceMetricsOverride', { width: w, height: tall, deviceScaleFactor: 1, mobile: false }, sessionId));
      await size(widths[0]);
      await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/${name}` }, sessionId);
      const until = async (fn, what) => {
        for (let i = 0; i < 1200; i++) { try { if (await run(fn)) return; } catch (e) { /* not there yet */ } await new Promise((r) => setTimeout(r, 100)); }
        throw new Error(name + ': ' + what);
      };
      await until(() => document.readyState === 'complete' && !!document.getElementById('footer-toggle'), 'the menus were never built');
      for (const w of widths) {
        await size(w);
        // Settled: the same places twice, so nothing is measured on its way.
        let last = '', now = null;
        for (let i = 0; i < 200; i++) {
          await run(() => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))));
          now = await run(MEASURE);
          // A page too wide for a phone makes the window itself wider, so the width is waited for only so long.
          if (JSON.stringify(now) === last && (now.missing || now.width === w || i > 10)) break;
          last = JSON.stringify(now);
          await new Promise((r) => setTimeout(r, 150));
        }
        got.push(Object.assign({ name, at: w }, now));
      }
      await browser.cdp('Target.closeTarget', { targetId });
    }
    return got;
  } finally { await browser.close(); server.close(); }
}

// Seen red 2026-12-23 with the rule's `margin-inline: auto` taken out: "mission at 1280: the gap left of the column is
// 6, right of it 312", the same at 1920 (952) and 2560 (1592), and so for every page.
test('1. every single-column page stands in the middle of the space between the corner menus', { skip }, async () => {
  const names = pages();
  assert.ok(names.length > 15 && ['mission', 'laws', 'donate', 'privacy'].every((p) => names.includes(p)), 'the table is read: ' + names.join(', '));
  const faults = [];
  for (const d of await look(names, [1280, 1920, 2560], 1410, false)) {
    const say = (what) => faults.push(d.name + ' at ' + d.at + ': ' + what);
    if (d.missing) { say('no element has the classes hos-page and column'); continue; }
    if (Math.abs(d.left - d.right) > 1) say('the gap left of the column is ' + d.left + ', right of it ' + d.right);
    if (Math.abs(d.wide - d.most) > 1) say('the column is ' + d.wide + ' wide, the theme says ' + d.most);
    if (d.bar === 'corners' && (Math.abs(d.room[0] - d.menus[0]) > 1 || Math.abs(d.room[1] - d.menus[1]) > 1)) say('its room is ' + d.room + ', the menus leave ' + d.menus);
    if (d.title && (d.title[0] < d.col[0] - 1 || d.title[1] > d.col[1] + 1)) say('its title stands at ' + d.title + ', outside the column at ' + d.col);
    for (const o of d.out) say('outside the column (' + d.col + '): ' + o);
  }
  assert.deepStrictEqual(faults, []);
});

// Seen red with the width no longer held to the window's (its `min(100%, ...)`): "donate at 412: it scrolls sideways by
// 460", "donate at 800: its margins are 6 and -168".
test('2. on a phone and in a narrow window the column fills the page, and nothing scrolls sideways', { skip }, async () => {
  const faults = [];
  for (const [widths, tall, phone] of [[[412], 915, true], [[800], 900, false]]) {
    for (const d of await look(pages(), widths, tall, phone)) {
      const say = (what) => faults.push(d.name + ' at ' + d.at + ': ' + what);
      if (d.missing) { say('no element has the classes hos-page and column'); continue; }
      if (Math.abs(d.left - d.right) > 1 || d.left > 16) say('its margins are ' + d.left + ' and ' + d.right);
      if (d.sideways > 0) say('it scrolls sideways by ' + d.sideways);
    }
  }
  assert.deepStrictEqual(faults, []);
});

// Seen red with `scrollbar-gutter` taken out: the column went from 194 to 191 when the 6-point scroll bar came.
test('3. the column stays where it is when the page grows longer than the window', { skip }, async () => {
  const server = await PW.serve(), browser = await PW.openBrowser();
  try {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 1410, deviceScaleFactor: 1, mobile: false }, sessionId);
    await browser.cdp('Emulation.setScrollbarsHidden', { hidden: false }, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/404` }, sessionId);
    for (let i = 0; i < 1200; i++) { try { if (await run(() => document.readyState === 'complete' && !!document.getElementById('footer-toggle'))) break; } catch (e) { /* not there yet */ } await new Promise((r) => setTimeout(r, 100)); }
    const got = await run(async () => {
      const still = () => new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r)));
      const at = () => document.querySelector('.hos-page.column').getBoundingClientRect().left;
      await still();
      const short = [at(), document.documentElement.scrollHeight > innerHeight];
      const more = document.createElement('div'); more.style.height = '3000px'; document.querySelector('.hos-page.column').append(more);
      await still();
      return { short, long: [at(), document.documentElement.scrollHeight > innerHeight], bar: innerWidth - document.documentElement.clientWidth, kept: getComputedStyle(document.documentElement).scrollbarGutter };
    });
    assert.ok(!got.short[1] && got.long[1], 'short, then longer than the window: ' + JSON.stringify(got));
    assert.strictEqual(got.kept, 'stable', 'the scroll bar\'s room is kept: ' + JSON.stringify(got));
    assert.strictEqual(got.long[0], got.short[0], 'it did not move: ' + JSON.stringify(got));
  } finally { await browser.close(); server.close(); }
});
