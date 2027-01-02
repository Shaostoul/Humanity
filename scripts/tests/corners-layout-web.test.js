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
//     own between the columns, past the bar's edge, over neither. Hints off: the names alone. Where the name stands under
//     the icon already (13.36) the line leaves it out, and with the hints off nothing opens but the question mark's name.
//  3. A tablet keeps the corners, every icon a finger's size, with its keyboard up too.
//  5. The question mark at the end of System's column (13.33, web/shared/every-name.js) shows every name at once,
//     hints off or not: each icon's line inside its own row, a bar's icon named by its picture and name, none over
//     another or over a button, all in the window; its key does the same; Escape and a press anywhere take them away.
//     Seen red 2026-12-28 with each name put at its first place whatever stands there ("1920 wide: Back lies on
//     nothing"), and with Escape left alone.
//  6. On Chat a name several buttons have (Mute room) shows once, the buttons there is one of keep theirs, and none
//     hides a room's name (issue 210). Seen red 2026-12-28 on every-name.js as it was: Mute room eight times.
//  7. One key does one thing (issue 212): ? shows the names, F1 opens the page's help, each closes the other, and one
//     Escape closes what is open; the help's own list says both keys. Seen red 2026-12-28 on shell.js as it was: ?
//     opened the names and the help.
//  8. EACH NAME UNDER ITS ICON (13.36, 2026-12-28, the operator: "Yes, make it normal"): whole, inside its button and under
//     its icon, one size of button in all four columns, in English, Spanish and Chinese, at the sizes people have, the text
//     as usual and twice as large; where a window is too low for that, the icons alone in all four.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const ICON = 44; // a button's usual height (realm_buttons.rs ROW_USUAL), which a window 1280 wide has (13.40)
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';

let server = null, browser = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** A page of its own, with its own saved settings: pages side by side would hear of each other's (the shell follows them). */
async function page() {
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  return browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
}

/** Tasks (a page with a strip: Calendar and Notes beside it) in each of `sizes` ([width, height, the screen's own height]) in turn: where the bars and columns stand. */
async function bars(touch, sizes) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await page();
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setTouchEmulationEnabled', { enabled: touch }, sessionId);
  const size = ([width, height, screenHeight]) => browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, screenWidth: width, screenHeight: screenHeight || height, deviceScaleFactor: 1, mobile: touch }, sessionId);
  await size(sizes[0]);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/tasks` }, sessionId);
  const out = [];
  for (const s of sizes) {
    await size(s);
    out.push(await PW.run(browser.cdp, sessionId, async () => {
      for (let i = 0; i < 1200 && !document.querySelector('.hos-part'); i++) await new Promise((r) => setTimeout(r, 100));
      // A page hears of its new size with the next frame it draws, which on a busy computer came after the 400 ms (2026-12-31).
      await Promise.race([new Promise((r) => requestAnimationFrame(() => requestAnimationFrame(r))), new Promise((r) => setTimeout(r, 15000))]);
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
  const [full, low, least] = await bars(false, [[1280, 1000], [1280, 720], [1280, 480]]);
  const all = Object.fromEntries(Object.entries(full.cols).map(([k, c]) => [k, c.pages]));
  assert.deepEqual(Object.values(all).map((n) => n >= 2), [true, true, true, true], 'every corner has its column');
  assert.deepEqual([...new Set(Object.values(full.cols).flatMap((c) => c.icons))], [ICON], 'room: its usual height');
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

/** What opens with the pointer resting on each of the corners' controls in turn, hints `mode`, the buttons as `show` says. */
async function lines(mode, show) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await page();
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1920, height: 1080, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: "localStorage.setItem('humanity_settings', JSON.stringify({ hint_display: '" + mode + "', nav_display_mode: '" + show + "' }))" }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/settings` }, sessionId);
  const spots = await PW.run(browser.cdp, sessionId, async () => {
    for (let i = 0; i < 1200 && !document.querySelector('.hos-corners-bottom .hos-corner'); i++) await new Promise((r) => setTimeout(r, 100));
    // Its letters in place first: a column is as wide as its longest name asks.
    await document.fonts.ready;
    await new Promise((r) => setTimeout(r, 600));
    return [...document.querySelectorAll('.hos-col .hos-corner-page, .hos-corner, .hos-band, .hos-bar-btn')].filter((e) => e.offsetWidth).map((e) => {
      const r = e.getBoundingClientRect(), c = e.closest('.hos-col');
      const word = e.querySelector('.hos-corner-page-word');
      return { named: !!word && word.offsetWidth > 1, name: e.getAttribute('data-tip'), says: e.getAttribute('data-tip-desc'), column: c && c.dataset.corner, x: r.left, y: r.top, right: r.right, bottom: r.bottom };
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
  const [icons, named] = [await lines('always', 'icon'), await lines('always', 'both')], all = icons.concat(named);
  assert.ok(!icons.some((p) => p.named) && named.filter((p) => p.named).length === named.filter((p) => p.column).length - 1, 'the names under every icon but the question mark, or under none');
  assert.ok(all.filter((p) => p.column).length > 20 && all.filter((p) => !p.column).length >= 8, 'the columns\' icons and the bars\' controls: ' + all.length);
  for (const p of all) {
    assert.ok(p.tip, p.name + ': something opens');
    assert.ok(!p.other, p.name + ': one hint, not two');
    assert.ok(p.tip.x >= 0 && p.tip.right <= p.wide, p.name + ': inside the window');
    if (p.column) {
      const right = /right$/.test(p.column);
      assert.deepEqual([p.bold, p.rest], [p.named ? null : p.name, p.says], p.name + ': its name in bold unless it stands on it, then what it does');
      assert.ok(p.rows === 1, p.name + ': on one line, not ' + p.rows);
      assert.ok(p.named || (right ? p.s.right <= p.b.x : p.b.right <= p.s.x), p.name + ': the name next to its icon');
      assert.ok(Math.abs(right ? p.x - p.tip.right : p.tip.x - p.right) <= 4, p.name + ': it goes on from the icon: ' + JSON.stringify([p.x, p.right, p.tip]));
      assert.ok(Math.abs((p.tip.y + p.tip.bottom) / 2 - (p.y + p.bottom) / 2) <= 1.5, p.name + ': in its own row');
    } else {
      assert.ok(p.tip.y >= p.bottom - 1 || p.tip.bottom <= p.y + 1, p.name + ': past its bar\'s edge');
      assert.ok(p.tip.x >= 47 && p.tip.right <= p.wide - 47, p.name + ': over neither column');
    }
  }
});

test('with the hints off an icon still says its name', { skip }, async () => {
  for (const p of (await lines('off', 'icon')).filter((q) => q.column)) assert.deepEqual([p.bold, p.rest], [p.name, null], p.name);
  const named = (await lines('off', 'both')).filter((q) => q.column);
  assert.deepEqual(named.filter((p) => p.tip).map((p) => p.bold), ['Show every name'], 'with its name under it nothing opens, but the question mark, whose word says what it is for');
});

// 13.34 (2026-12-28, the operator: "Let's make the question mark ... the animated rgb effect like the channeling", "Maybe we
// should also include text below it? Like \"help\"?" and "Those black bars shouldn't be there. That area should be space/stars").
// LIFE'S AND PLAY'S CORNERS ARE PICTURES (2026-12-28, navigation-redesign.md 13.35): the sunflower ship and the helmet's
// seal. Each is really fetched, stands in the very corner and is as large as the triangle holds. Seen red the same day on
// the web as it was (a house), and with Play's the helmet in lines.
test("Life's and Play's corners are round pictures, whole, a little off the window's edges", { skip }, async () => {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await page();
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 720, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/tasks` }, sessionId);
  await PW.settled(browser.cdp, sessionId);
  const seen = await PW.run(browser.cdp, sessionId, async () => {
    const tri = (c) => document.querySelector('.hos-corner[data-corner="' + c + '"] > .hos-corner-tri');
    const look = async (corner) => {
      const pic = tri(corner).querySelector('image');
      if (!pic) return null;
      const at = pic.getBoundingClientRect(), side = tri(corner).getBoundingClientRect(), name = pic.getAttribute('href');
      const file = await fetch(name).then((r) => r.ok && r.blob()).then((b) => createImageBitmap(b));
      return { name: name.split('/').pop(), left: at.left, off: corner === 'top_left' ? at.top : Math.round(side.bottom - at.bottom), rest: [side.width - at.width, side.height - at.height], cut: getComputedStyle(tri(corner)).clipPath, word: tri(corner).parentNode.querySelector('.hos-corner-word').getBoundingClientRect().left - at.right, square: file.width === file.height && file.width >= 192 };
    };
    return [await look('top_left'), await look('bottom_left')];
  });
  for (const [k, name] of ['sunflower-ship.webp', 'helmet-seal.webp'].entries()) {
    const p = seen[k];
    assert.ok(p, name + ': its corner has a picture: ' + JSON.stringify(seen));
    assert.deepEqual([p.name, p.left, p.off, p.square], [name, 4, 4, true], 'clear of the window\'s two edges: ' + JSON.stringify(p));
    assert.deepEqual([p.rest, p.cut], [[8, 8], 'none'], name + ': the bar\'s height less that room on both sides, nothing of it cut off: ' + JSON.stringify(p));
    assert.ok(p.word >= 6, name + ': clear of its word: ' + p.word);
  }
});

/** The columns of /profile at each of `sizes` ([width, height, text size in px]) in language `lang`. */
async function named(lang, sizes) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await page();
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const out = [];
  for (const [width, height, px] of sizes) {
    await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }, sessionId);
    const { identifier } = await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `localStorage.setItem('humanity_language', '${lang}'); localStorage.setItem('humanity_settings', JSON.stringify({ sizePercent: ${px * 6.25} }))` }, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/profile` }, sessionId);
    await PW.settled(browser.cdp, sessionId);
    out.push(Object.assign({ who: [lang, width, height, px].join(' ') }, await PW.run(browser.cdp, sessionId, async () => {
      for (let i = 0; i < 1200 && !document.querySelector('.hos-corners-bottom .hos-corner'); i++) await new Promise((r) => setTimeout(r, 100));
      await new Promise((r) => setTimeout(r, 600));
      const box = (e) => { const r = e.getBoundingClientRect(); return { x: r.left, y: r.top, right: r.right, bottom: r.bottom }; };
      const cols = [...document.querySelectorAll('.hos-col')];
      const buttons = cols.flatMap((c) => [...c.querySelectorAll('.hos-corner-page')]).filter((e) => e.offsetHeight).map((e) => {
        const w = [...e.querySelectorAll('.hos-corner-page-word, .hos-corner-under')].find((q) => q.offsetWidth > 1);
        return { name: e.getAttribute('data-tip'), mark: e.classList.contains('hos-corner-names'), at: box(e), icon: box(e.querySelector('.hos-i')), word: w && Object.assign(box(w), { text: w.textContent, rows: Math.round(w.offsetHeight / parseFloat(getComputedStyle(w).lineHeight)), size: parseFloat(getComputedStyle(w).fontSize), cut: w.scrollWidth > w.clientWidth + 1 }) };
      });
      const body = document.body.getBoundingClientRect(), pad = getComputedStyle(document.body);
      return { buttons, pages: cols.length, sides: cols.map((c) => [c.dataset.corner, box(c)]), main: [body.left + parseFloat(pad.paddingLeft), body.right - parseFloat(pad.paddingRight)], more: document.documentElement.scrollWidth - document.documentElement.clientWidth };
    })));
    await browser.cdp('Page.removeScriptToEvaluateOnNewDocument', { identifier }, sessionId);
  }
  await browser.cdp('Target.closeTarget', { targetId });
  return out;
}

test('each name stands under its icon, whole, at the sizes people have, or none does', { skip }, async () => {
  const room = [[1366, 650, 16], [1536, 730, 16], [1280, 1290, 16], [1920, 1080, 16], [2560, 1440, 16], [1920, 1080, 32], [2560, 1440, 32]];
  const none = [[1366, 600, 16], [960, 1080, 16], [1366, 650, 32]];
  const all = (await Promise.all(['en', 'es', 'zh'].map((lang) => named(lang, room.concat(none))))).flat();
  for (const p of all) {
    const low = none.some((n) => p.who.endsWith(' ' + n.join(' '))), under = p.buttons.filter((b) => b.word);
    assert.ok(p.pages === 4 && p.buttons.length >= 20, p.who + ': four columns: ' + p.buttons.length);
    // Icons alone: the question mark keeps its word where its button is tall.
    const most = low ? (p.buttons[0].at.bottom - p.buttons[0].at.y >= 40 ? 1 : 0) : p.buttons.length;
    assert.equal(under.length, most, p.who + (low ? ': the icons alone, in all four' : ': a name under every icon'));
    if (low) continue;
    const heights = p.buttons.map((b) => b.at.bottom - b.at.y);
    assert.ok(Math.max(...heights) - Math.min(...heights) < 0.6, p.who + ': all as tall: ' + heights);
    for (const b of under) {
      const w = b.word, is = p.who + ': ' + w.text;
      assert.ok(w.x >= b.at.x + 1 && w.right <= b.at.right - 1 && w.bottom <= b.at.bottom + 0.5 && !w.cut, is + ' is whole and inside its button: ' + JSON.stringify([b.at, w]));
      assert.ok(w.y >= b.icon.bottom - 1 && b.icon.y >= b.at.y - 0.5 && b.icon.bottom - b.icon.y >= (b.mark ? 10 : 14), is + ' is under its icon: ' + JSON.stringify([b.icon, w]));
      assert.ok(!b.mark || w.bottom <= b.at.bottom - 3.5, is + ' stands clear of its frame: ' + JSON.stringify([b.at, w]));
      assert.ok(Math.abs((w.x + w.right) / 2 - (b.icon.x + b.icon.right) / 2) < 1, is + ' is centred under it');
      assert.ok(w.size >= 9.5, is + ' can be read: ' + w.size);
    }
    // One of several words, too long for the column, stands on two rows where the button is tall enough; else on one.
    const two = under.filter((b) => b.word.rows !== 1).map((b) => [b.word.text, b.word.rows, Math.round(b.word.size)]);
    const size = { 'es 1280 1290 16': 12, 'es 1920 1080 16': 14, 'es 2560 1440 16': 16 }[p.who]; // larger on a larger screen (13.40)
    assert.deepEqual(two, size ? [['Planos de casa', 2, size]] : [], p.who + ': on two rows');
    for (const [corner, c] of p.sides) assert.ok(/left$/.test(corner) ? c.right <= p.main[0] + 0.5 : c.x >= p.main[1] - 0.5, p.who + ': the page starts where the column ends: ' + JSON.stringify([corner, c, p.main]));
    assert.ok(p.more <= 0, p.who + ': nothing runs past the side: ' + p.more);
  }
});

test('the question mark calls in moving colours with its word, and the sky goes on into the bars', { skip }, async () => {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const look = async (height, motion, show) => {
    const { targetId } = await page();
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: motion }] }, sessionId);
    await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: "localStorage.setItem('humanity_settings', JSON.stringify({ nav_display_mode: '" + show + "' }))" }, sessionId);
    await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height, deviceScaleFactor: 1, mobile: false }, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/tasks` }, sessionId);
    return PW.run(browser.cdp, sessionId, async () => {
      const wait = (ms) => new Promise((r) => setTimeout(r, ms));
      for (let i = 0; i < 1200 && !(document.querySelector('.hos-corner-names') && document.querySelector('#hos-corners-ground .hos-space img')); i++) await wait(100);
      await wait(500);
      const mark = document.querySelector('.hos-corner-names'), word = mark.querySelector('.hos-corner-under'), box = (e) => e.getBoundingClientRect();
      const m = box(mark), w = box(word), bar = document.getElementById('hos-corners-ground');
      const pic = (q) => { const all = [...document.querySelectorAll(q + ' .hos-space-img img')]; return all.length && all[all.length - 1].getAttribute('src'); };
      const drift = (e) => { const a = e.getAnimations()[0]; return a ? a.startTime : null; };
      return { moves: getComputedStyle(mark).animationName, ring: getComputedStyle(mark).boxShadow, word: w.height ? word.textContent : '', inside: w.left >= m.left && w.right <= m.right && w.top >= m.top && w.bottom <= m.bottom,
        sky: pic('#hos-space-bg'), bars: pic('#hos-corners-ground'), cut: getComputedStyle(bar).clipPath.startsWith('polygon(evenodd'), together: drift(document.getElementById('hos-space-bg')) === drift(bar.querySelector('.hos-space')) };
    });
  };
  const [tall, low, still] = await Promise.all([look(1080, 'no-preference', 'icon'), look(600, 'no-preference', 'icon'), look(1080, 'reduce', 'both')]);
  assert.equal(tall.moves, 'hos-lit-word', 'its colour moves');
  assert.equal(still.moves, 'none', 'with less motion asked for it holds still');
  for (const p of [tall, low, still]) assert.match(p.ring, /inset/, 'its ring is there');
  assert.deepEqual([tall.word, tall.inside, still.word, still.inside, low.word], ['Help', true, 'Help', true, ''], 'the word stands inside the button, and is left out where a button is low');
  for (const p of [tall, low, still]) assert.ok(p.sky && p.bars === p.sky && p.cut && p.together, 'the bars show the same sky, cut to the bars, in step with the page\'s: ' + JSON.stringify(p));
});

test('the question mark shows every name at once, none over another', { skip }, async () => {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const all = await Promise.all([[1920, 1080, 'both'], [1366, 650, 'both'], [1280, 720, 'icon'], [1024, 768, 'icon']].map(async ([width, height, show]) => {
    const { targetId } = await page();
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    await browser.cdp('Page.enable', {}, sessionId);
    await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }, sessionId);
    await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: "localStorage.setItem('humanity_settings', JSON.stringify({ hint_display: 'off', nav_display_mode: '" + show + "' }))" }, sessionId);
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/tasks` }, sessionId);
    const out = await PW.run(browser.cdp, sessionId, async () => {
      const wait = (ms) => new Promise((r) => setTimeout(r, ms));
      const until = async (f) => { for (let i = 0; i < 1200 && !f(); i++) await wait(100); return f(); };
      const names = () => document.querySelectorAll('.hos-every-name > *').length;
      const mark = await until(() => document.querySelector('.hos-corner-names'));
      await wait(600);
      // The names are placed beside the columns as they stand: first the letters are in and the columns have stopped growing (on
      // a busy computer a font came between the press and the look, and a column 4 px wider lay on its lines, 2026-12-31).
      await document.fonts.ready;
      const wide = () => [...document.querySelectorAll('.hos-col .hos-corner-page, .hos-band')].map((e) => e.offsetWidth).join();
      for (let was = '', same = 0; same < 5; ) { const now = wide(); same = now === was ? same + 1 : 0; was = now; await wait(100); }
      const box = (e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom]; };
      const key = (code, shiftKey) => document.body.dispatchEvent(new KeyboardEvent('keydown', { key: code === 'Slash' ? '?' : code, code, shiftKey, bubbles: true, cancelable: true }));
      const before = names();
      mark.click();
      await until(names);
      const seen = [...document.querySelectorAll('.hos-tip-line, .hos-tip-name')].map((e) => ({ name: e.querySelector('b') ? e.querySelector('b').textContent : e.classList.contains('hos-tip-line') ? '' : e.textContent, line: e.classList.contains('hos-tip-line'), says: (e.querySelector('span') || {}).textContent, at: box(e) }));
      const icons = [...document.querySelectorAll('.hos-col .hos-corner-page')].filter((e) => e.offsetHeight).map((e) => ({ name: e.getAttribute('data-tip'), says: e.getAttribute('data-tip-desc'), mark: e === mark, at: box(e) }));
      const bars = [...document.querySelectorAll('.hos-band, .hos-corner')].filter((e) => e.offsetWidth && !e.closest('.hos-col')).map((e) => ({ name: e.getAttribute('data-tip'), at: box(e) }));
      const gone = [];
      const shows = async (want) => { await until(() => names() > 0 === want); gone.push(names() > 0); };
      mark.click(); await shows(false);
      key('Slash', true); await shows(true);
      key('Escape'); await shows(false);
      mark.click(); await shows(true);
      document.body.click(); await shows(false);
      return { before, seen, icons, bars, gone, wide: document.documentElement.clientWidth, high: innerHeight };
    });
    await browser.cdp('Target.closeTarget', { targetId });
    return { who: width + ' wide', show, ...out };
  }));
  const over = (a, b) => Math.min(a[2], b[2]) - Math.max(a[0], b[0]) > 1.5 && Math.min(a[3], b[3]) - Math.max(a[1], b[1]) > 1.5;
  for (const p of all) {
    assert.equal(p.before, 0, p.who + ': nothing before it is pressed');
    assert.deepEqual(p.gone, [false, true, false, true, false], p.who + ': the question mark, its key, Escape, the question mark, a press on the page');
    assert.ok(p.icons.length >= 28, p.who + ': the columns: ' + p.icons.length);
    for (const i of p.icons) {
      const l = p.seen.find((s) => s.line && Math.abs(s.at[1] - i.at[1]) < 1 && s.at[0] < p.wide / 2 === i.at[0] < p.wide / 2 && s.name === (p.show === 'icon' || i.mark ? i.name : ''));
      // Its name on it already: the line says what the button does (13.36).
      assert.ok(l && l.says && i.says.startsWith(l.says) && l.at[3] <= i.at[3] + 1, p.who + ': ' + i.name + ' has its line in its own row: ' + JSON.stringify([i.at, l]));
    }
    for (const n of ['Back', 'Forward', 'Language', 'Size of everything', 'Unfinished software warning', 'Notices']) assert.ok(p.seen.some((s) => !s.line && (s.name === n || s.name.startsWith(n + ': '))), p.who + ': ' + n + ' is named');
    assert.ok(!p.seen.some((s) => !s.line && (s.name === 'Download' || s.name === 'Chat')), p.who + ': Download and the corner Chat show their own words');
    p.seen.forEach((a, k) => {
      assert.ok(a.at[0] >= 0 && a.at[1] >= 0 && a.at[2] <= p.wide + 0.5 && a.at[3] <= p.high, p.who + ': ' + a.name + ' is in the window');
      const hit = p.seen.slice(k + 1).concat(p.icons, p.bars).find((b) => over(a.at, b.at));
      assert.ok(!hit, p.who + ': ' + a.name + ' lies on nothing: ' + JSON.stringify([a, hit]));
    });
  }
});

test('a name several buttons have shows once, and none hides the rooms', { skip }, async () => {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await page();
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false }, sessionId);
  // "#joined": the chat itself, not the page a visitor reads it on (web/chat/index-preflight.js).
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/chat#joined` }, sessionId);
  await PW.settled(browser.cdp, sessionId);
  const p = await PW.run(browser.cdp, sessionId, async () => {
    const until = async (f) => { for (let i = 0; i < 1200 && !f(); i++) await new Promise((r) => setTimeout(r, 100)); return f(); };
    const box = (e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom]; };
    document.getElementById('login-screen').style.display = 'none';
    document.getElementById('chat-screen').style.display = 'flex';
    const rooms = ['general', 'announcements', 'feedback', 'bugs', 'crypto', 'ship', 'ring-1', 'homes', 'gardens', 'music', 'cooking', 'help'];
    handleMessage({ type: 'channel_list', channels: rooms.map((id, position) => ({ id, name: id, description: '', category_id: null, position })) });
    await until(() => document.querySelectorAll('.srv-chan .row-mute').length === rooms.length);
    (await until(() => document.querySelector('.hos-corner-names'))).click();
    await until(() => document.querySelector('.hos-tip-name'));
    const names = [...document.querySelectorAll('.hos-tip-name')].map((e) => ({ name: e.textContent, at: box(e) }));
    const part = document.createRange(), words = [];
    document.querySelectorAll('.srv-chan').forEach((row) => {
      const walk = document.createTreeWalker(row, NodeFilter.SHOW_TEXT);
      while (walk.nextNode()) if (/\w/.test(walk.currentNode.data)) { part.selectNodeContents(walk.currentNode); words.push({ name: walk.currentNode.data.trim(), at: box(part) }); }
    });
    const bells = [...document.querySelectorAll('.srv-chan .row-mute')].filter((e) => getComputedStyle(e).opacity === '1').length;
    document.querySelector('.hos-corner-names').click();
    // What the header's buttons open at the window's right (issue 223: System's column lay on the fingerprint).
    const menus = ['identity-menu', 'sound-menu'].map((id) => { const e = document.getElementById(id), was = e.style.display; e.style.display = 'block'; const at = box(e); e.style.display = was; return [id, at]; });
    const column = Math.min(...[...document.querySelectorAll('.hos-col[data-corner$="right"]')].map((e) => box(e)[0]));
    return { names, words, bells, menus, column, keys: ['Alt+KeyC', 'Shift+Slash', 'F1', 'Control+Comma'].map(hosKeyName), after: [...document.querySelectorAll('.srv-chan .row-mute')].filter((e) => getComputedStyle(e).opacity === '1').length };
  });
  await browser.cdp('Target.closeTarget', { targetId });
  const said = p.names.map((n) => n.name);
  assert.equal(said.filter((n) => n === 'Mute room').length, 1, 'Mute room is there once: ' + said.join(', '));
  for (const n of ['Add Server', 'Commands and quick actions', 'Search Messages', 'Pinned Messages', 'Help & Shortcuts']) assert.ok(said.includes(n), n + ' is named: ' + said.join(', '));
  assert.ok(p.words.length >= 12, 'the rooms are there: ' + p.words.length);
  const over = (a, b) => Math.min(a[2], b[2]) - Math.max(a[0], b[0]) > 1 && Math.min(a[3], b[3]) - Math.max(a[1], b[1]) > 1;
  for (const n of p.names) assert.ok(!p.words.some((w) => over(n.at, w.at)), n.name + ' hides no room: ' + JSON.stringify([n, p.words.find((w) => over(n.at, w.at))]));
  assert.deepEqual([p.bells, p.after], [1, 0], 'the named bell is in sight while its name is');
  for (const [id, at] of p.menus) assert.ok(at[0] >= 0 && at[2] > at[0] && at[2] <= p.column, id + ' stands clear of the columns: ' + at + ', ' + p.column);
  assert.deepEqual(p.keys, ['Alt + C', '?', 'F1', 'Ctrl + ,'], 'keys as people call them (issue 213)');
});

test('one key does one thing: ? the names, F1 the help, one Escape closes', { skip }, async () => {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await page();
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: 1280, height: 800, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/tasks` }, sessionId);
  await PW.settled(browser.cdp, sessionId);
  const p = await PW.run(browser.cdp, sessionId, async () => {
    const names = () => !!document.querySelector('.hos-every-name > *');
    const panel = document.getElementById('hos-help-panel');
    const open = async (key, code, shiftKey) => {
      document.body.dispatchEvent(new KeyboardEvent('keydown', { key, code, shiftKey: !!shiftKey, bubbles: true, cancelable: true }));
      // The first press of ? loads the names' script. No other key brings them: a moment for what would come.
      for (let i = 0; i < (key === '?' ? 2400 : 5) && !names(); i++) await new Promise((r) => setTimeout(r, 50));
      return [names() && 'names', getComputedStyle(panel).display !== 'none' && 'help'].filter(Boolean).join(' and ');
    };
    const out = {};
    out.mark = await open('?', 'Slash', true);
    out.f1 = await open('F1', 'F1');
    out.keys = [...panel.querySelectorAll('td.k')].map((e) => [e.textContent, e.nextElementSibling.textContent]);
    out.markOverHelp = await open('?', 'Slash', true);
    out.escape = await open('Escape', 'Escape');
    out.f1Again = [await open('F1', 'F1'), await open('F1', 'F1')];
    out.helpEscape = [await open('F1', 'F1'), await open('Escape', 'Escape')];
    // On a German keyboard ? is Shift and the key beside 0.
    out.german = [await open('?', 'Minus', true), await open('Escape', 'Escape')];
    return out;
  });
  await browser.cdp('Target.closeTarget', { targetId });
  assert.equal(p.mark, 'names', '? shows the names alone');
  assert.equal(p.f1, 'help', 'F1 opens the help and takes the names away');
  assert.equal(p.markOverHelp, 'names', '? with the help open: the names alone');
  assert.equal(p.escape, '', 'one Escape closes them');
  assert.deepEqual(p.f1Again, ['help', ''], 'F1 opens the help and closes it');
  assert.deepEqual(p.helpEscape, ['help', ''], 'Escape closes the help');
  assert.deepEqual(p.german, ['names', ''], '? on another key of the keyboard');
  const says = (key) => p.keys.filter((k) => k[0] === key).map((k) => k[1]);
  assert.match(says('?').join(), /^Show every button's name/, "the help's list: " + JSON.stringify(p.keys));
  assert.match(says('F1').join(), /^Open or close the help/, "the help's list: " + JSON.stringify(p.keys));
});
