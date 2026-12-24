// The four corners in a low window, and a phone held sideways (docs/design/navigation-redesign.md 13.25).
// A phone turned on its side is wide enough for the corners and only 412 tall, 190 with its keyboard up:
// a column of icons has no room there for a finger's 44 each, so it keeps the phone's one-row bar and its
// Menu, as the desktop app's bar on a phone does (2026-12-22; before that the corners, in one row each).
// Found by `node scripts/phone-web.js` on the Profile page. A computer's low window keeps its corners,
// their icons less tall, then More.
//
// Run: node --test scripts/tests/corners-layout-web.test.js
//
// What it proves, in a headless browser (skipped, saying so, where there is none; CI has one):
//  1. A phone sideways has the one-row bar, the strip under it, a finger's size, and most of its screen; with
//     the keyboard up the strip is gone too, and comes back after it. Never the corners, either way up.
//  2. A computer's window keeps the corners: every page an icon as tall as the file says where there is
//     room, less in a lower window, then More; no column over another, a bar or the page.
//  4. An icon under the pointer says its name, then what it does, on one line out of its own row: rightwards
//     from the left side, leftwards from the right, the name next to the icon; what stands in a bar says its
//     own between the columns, past the bar's edge, over neither. Hints off: the names alone.
//  3. A tablet keeps the corners, every icon a finger's size, with its keyboard up too.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const ICON = require(path.join(ROOT, 'data', 'gui', 'navigation.json')).realms.icon_height;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';

let server = null, browser = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** Profile (a page with a strip) in each of `sizes` ([width, height, the screen's own height]) in turn: where the bars and columns stand. */
async function bars(touch, sizes) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setTouchEmulationEnabled', { enabled: touch }, sessionId);
  const size = ([width, height, screenHeight]) => browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, screenWidth: width, screenHeight: screenHeight || height, deviceScaleFactor: 1, mobile: touch }, sessionId);
  await size(sizes[0]);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/profile` }, sessionId);
  const out = [];
  for (const s of sizes) {
    await size(s);
    out.push(await PW.run(browser.cdp, sessionId, async () => {
      for (let i = 0; i < 80 && !document.querySelector('.hos-part'); i++) await new Promise((r) => setTimeout(r, 100));
      await new Promise((r) => setTimeout(r, 400));
      const box = (e) => { const r = e.getBoundingClientRect(); return { x: r.left, y: r.top, right: r.right, bottom: r.bottom, w: Math.round(r.width), h: Math.round(r.height) }; };
      const tall = (q) => { const e = document.querySelector(q); return e ? box(e).h : 0; };
      const small = [...document.querySelectorAll('.hos-corner-page, .hos-part, .hos-bar button')].map((e) => [e.getAttribute('data-tip') || e.textContent, box(e)]).filter(([, r]) => r.w && (r.w < 43.5 || r.h < 43.5)).map(([w, r]) => `${w} ${r.w} x ${r.h}`);
      const cols = {};
      document.querySelectorAll('.hos-col').forEach((c) => {
        const icons = [...c.querySelectorAll('.hos-corner-page')].filter((e) => box(e).h);
        cols[c.dataset.corner] = Object.assign(box(c), { icons: icons.map((e) => box(e).h), pages: icons.filter((e) => e.dataset.page).length, more: icons.some((e) => e.classList.contains('hos-corner-more')) });
      });
      // The page's own room: the body, less what it keeps free at the sides; and anything of the page
      // a column covers.
      const pad = getComputedStyle(document.body), body = box(document.body);
      const main = { x: body.x + parseFloat(pad.paddingLeft), right: body.right - parseFloat(pad.paddingRight) };
      const under = [...document.querySelectorAll('.hos-col')].flatMap((c) => { const r = box(c); return document.elementsFromPoint((r.x + r.right) / 2, (r.y + r.bottom) / 2).filter((e) => !c.contains(e) && !e.contains(c) && !/^hos-corners-(ground|tint)$/.test(e.id)).map((e) => e.tagName + '.' + e.className); });
      return { bar: document.documentElement.getAttribute('data-topbar'), corners: document.querySelectorAll('.hos-corner').length, top: tall('.hub-nav'), strip: tall('.hos-parts'), tabs: tall('.hos-bar-tabs'), bottom: tall('#hos-corners-bottom'), warning: tall('.hos-wip-strip'), cols, small, main, under, wide: document.documentElement.scrollWidth - document.documentElement.clientWidth, seen: document.documentElement.clientWidth, height: innerHeight };
    }));
  }
  await browser.cdp('Target.closeTarget', { targetId });
  return out;
}

test('a phone held sideways has the one-row bar and most of its screen, with the keyboard up all but the bar', { skip }, async () => {
  const [up, open, typing, after] = await bars(true, [[412, 915], [915, 412], [915, 190, 412], [915, 412]]);
  for (const [name, s] of Object.entries({ up, open, typing, after })) {
    assert.deepEqual([s.bar, s.corners, Object.keys(s.cols).length], ['menu', 0, 0], name + ': the one-row bar, no corners');
    assert.deepEqual(s.small, [], name + ": every button a finger's size");
    assert.ok(s.wide <= 0, name + ': nothing runs past the side');
  }
  assert.ok(open.strip > 0 && open.top + open.strip + open.bottom <= 105, 'sideways, the bars together: ' + (open.top + open.strip + open.bottom));
  assert.deepEqual([typing.strip, typing.warning], [0, 0], 'the strip and the warning give way to the keyboard');
  assert.ok(open.warning > 0, 'the warning, with the keyboard down');
  assert.deepEqual([after.strip, after.warning], [open.strip, open.warning], 'and come back after it');
});

/** The columns of `s` stand clear of the bars, of each other and of the page. */
function clear(s, name) {
  const { top_left: life, bottom_left: play, top_right: system, bottom_right: society } = s.cols;
  for (const [a, b] of [[life, play], [system, society]]) {
    assert.ok(a.y >= s.top - 3 && a.bottom <= b.y && b.bottom <= s.height - s.bottom + 3, name + ': one column over the other: ' + JSON.stringify([a, b]));
  }
  assert.ok(life.right <= s.main.x + 0.5 && system.x >= s.main.right - 0.5, name + ': the page stands between them: ' + JSON.stringify([life.right, s.main, system.x]));
  assert.deepEqual(s.under, [], name + ': nothing of the page under a column');
  assert.ok(system.right <= s.seen + 0.5 && s.wide <= 0, name + ': inside the window');
}

test("a computer's window keeps the corners, its icons less tall in a low one, then More", { skip }, async () => {
  // The right side holds ten (System's four and More, Society's five): 48 a bar, then 38 each at 480 tall,
  // and at 360 not the 28 each needs.
  const [full, low, least] = await bars(false, [[1280, 1000], [1280, 480], [1280, 360]]);
  const all = Object.fromEntries(Object.entries(full.cols).map(([k, c]) => [k, c.pages]));
  assert.deepEqual(Object.values(all).map((n) => n >= 2), [true, true, true, true], 'every corner has its column');
  assert.deepEqual([...new Set(Object.values(full.cols).flatMap((c) => c.icons))], [ICON], 'room: as tall as the file says');
  assert.deepEqual(Object.fromEntries(Object.entries(low.cols).map(([k, c]) => [k, c.pages])), all, 'lower: every page still');
  const [row] = low.cols.top_left.icons;
  assert.ok(row >= 28 && row < ICON && Object.values(low.cols).every((c) => c.icons.every((h) => h === row)), 'less tall, all alike: ' + row);
  assert.ok(Object.entries(least.cols).some(([k, c]) => c.pages < all[k]), 'lowest: not every page fits');
  for (const [k, c] of Object.entries(least.cols)) assert.ok(c.pages === all[k] || c.more, k + ': More where a page is left out');
  clear(full, 'full'); clear(low, 'low'); clear(least, 'least');
  assert.ok(full.bottom > 0, 'the bottom bar');
  assert.deepEqual([full, low, least].map((s) => [s.tabs, s.strip]), [[48, 0], [48, 0], [48, 0]], "the page's tabs in the top bar, no strip under it");
});

test("a tablet keeps the corners, every icon a finger's size, its keyboard up too", { skip }, async () => {
  const [open, typing] = await bars(true, [[1180, 820], [1180, 420, 820]]);
  for (const [name, s] of Object.entries({ open, typing })) {
    assert.equal(s.bar, 'corners', name);
    assert.deepEqual(s.small, [], name + ": every button a finger's size");
    clear(s, name);
  }
});

/** What opens with the pointer resting on each of the corners' controls in turn, hints `mode`. */
async function lines(mode) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1920, height: 1080, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: "localStorage.setItem('humanity_settings', JSON.stringify({ hint_display: '" + mode + "' }))" }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/settings` }, sessionId);
  const spots = await PW.run(browser.cdp, sessionId, async () => {
    for (let i = 0; i < 80 && !document.querySelector('.hos-corners-bottom .hos-corner'); i++) await new Promise((r) => setTimeout(r, 100));
    await new Promise((r) => setTimeout(r, 600));
    return [...document.querySelectorAll('.hos-col .hos-corner-page, .hos-corner, .hos-band, .hos-bar-btn')].filter((e) => e.offsetWidth).map((e) => {
      const r = e.getBoundingClientRect(), c = e.closest('.hos-col');
      return { name: e.getAttribute('data-tip'), says: e.getAttribute('data-tip-desc'), column: c && c.dataset.corner, x: r.left, y: r.top, right: r.right, bottom: r.bottom };
    });
  });
  const out = [];
  for (const p of spots) {
    await browser.cdp('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 960, y: 540, pointerType: 'mouse' }, sessionId);
    await browser.cdp('Input.dispatchMouseEvent', { type: 'mouseMoved', x: (p.x + p.right) / 2, y: (p.y + p.bottom) / 2, pointerType: 'mouse' }, sessionId);
    out.push(Object.assign(p, await PW.run(browser.cdp, sessionId, () => {
      const t = document.getElementById('hos-corner-tip'), box = (e) => { const r = e.getBoundingClientRect(); return { x: r.left, y: r.top, right: r.right, bottom: r.bottom, h: r.height }; };
      if (!t || t.hidden || getComputedStyle(t).display === 'none') return { tip: null };
      const [b, s] = ['b', 'span'].map((q) => t.querySelector(q));
      const text = s && getComputedStyle(s);
      return { tip: box(t), bold: b && b.textContent, b: b && box(b), rest: s && s.textContent, s: s && box(s), rows: s && Math.round(box(s).h / parseFloat(text.lineHeight)), wide: document.documentElement.clientWidth, other: !!(document.getElementById('hos-rich-tooltip') && document.getElementById('hos-rich-tooltip').style.display === 'block') };
    })));
  }
  await browser.cdp('Target.closeTarget', { targetId });
  return out;
}

test('an icon under the pointer says its name, then what it does, on one line out of its own row', { skip }, async () => {
  const all = await lines('full');
  assert.ok(all.filter((p) => p.column).length >= 17 && all.filter((p) => !p.column).length >= 8, 'the columns\' icons and the bars\' controls: ' + all.length);
  for (const p of all) {
    assert.ok(p.tip, p.name + ': something opens');
    assert.ok(!p.other, p.name + ': one hint, not two');
    assert.ok(p.tip.x >= 0 && p.tip.right <= p.wide, p.name + ': inside the window');
    if (p.column) {
      const right = /right$/.test(p.column);
      assert.deepEqual([p.bold, p.rest], [p.name, p.says], p.name + ': its name in bold, then what it does');
      assert.ok(p.rows === 1, p.name + ': on one line, not ' + p.rows);
      assert.ok(right ? p.s.right <= p.b.x : p.b.right <= p.s.x, p.name + ': the name next to its icon');
      assert.ok(Math.abs(right ? p.x - p.tip.right : p.tip.x - p.right) <= 4, p.name + ': it goes on from the icon: ' + JSON.stringify([p.x, p.right, p.tip]));
      assert.ok(Math.abs((p.tip.y + p.tip.bottom) / 2 - (p.y + p.bottom) / 2) <= 1.5, p.name + ': in its own row');
    } else {
      assert.ok(p.tip.y >= p.bottom - 1 || p.tip.bottom <= p.y + 1, p.name + ': past its bar\'s edge');
      assert.ok(p.tip.x >= 47 && p.tip.right <= p.wide - 47, p.name + ': over neither column');
    }
  }
});

test('with the hints off an icon still says its name', { skip }, async () => {
  for (const p of (await lines('off')).filter((q) => q.column)) assert.deepEqual([p.bold, p.rest], [p.name, null], p.name);
});
