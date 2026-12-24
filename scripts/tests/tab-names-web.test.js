// The website's four corners with Tab held: every name at once (docs/design/navigation-redesign.md 13.31,
// 2026-12-23; the desktop app's src/gui/widgets/hint/all.rs). The operator: "let's make it so when we're in
// that menu we can press/hold tab and see all the titles/description stuff. Like how in the game world tab
// reveal interactable GUI elements."
//
// Run: node --test scripts/tests/tab-names-web.test.js
//
// What it proves, in a headless browser (skipped, saying so, where there is none; CI has one):
//  1. Held, every control in the corners has its name and what it does on the screen: each icon's line beside
//     it, a row for each of the bars' controls in its corner's list; at the operator's TV, at 1920 x 1080 and at
//     1280 x 720, on the window, none over another and none over a control. On the TV no words are cut short.
//     Each list stands where the operator put it (2026-12-24: "The bottom left of the tooltip is the tip of the
//     green arrow. Do the same for blue and gray. Keep red top middle."); at 1280 x 720 the right side is too
//     low for two, so they are in the middle by their bars.
//  2. The key's first press moves the keyboard as ever and its repeats move nothing; let go, they are gone.
//  3. A quick press, Shift with Tab, and a box that keeps Tab for itself show nothing; another key, and the
//     window losing the keyboard, put them away.
//  4. With hints off they show all the same: the person asked.
//  5. Each line under the pointer, each icon's line and each row of a list with Tab held is in its button's own
//     colours, by the theme's own values, and its words read on it (13.34, 2026-12-24, the operator: "Color
//     code the tooltips to its button.").

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';

let server = null, browser = null;
test.before(async () => { if (Browser) { server = await PW.serve(); browser = await PW.openBrowser(); } });
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The Calendar (a page with tabs) in a window `w` by `h`; `key`: a press of Tab as a person makes one. */
async function open(w, h) {
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setFocusEmulationEnabled', { enabled: true }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width: w, height: h, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/calendar` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  const key = (type, autoRepeat) => browser.cdp('Input.dispatchKeyEvent', { type, key: 'Tab', code: 'Tab', windowsVirtualKeyCode: 9, autoRepeat: !!autoRepeat }, sessionId);
  const point = (x, y) => browser.cdp('Input.dispatchMouseEvent', { type: 'mouseMoved', x, y, pointerType: 'mouse' }, sessionId);
  await run(async () => {
    const wait = (ms) => new Promise((r) => setTimeout(r, ms));
    for (let i = 0; i < 80 && !document.querySelector('[data-chat-kind="corner"]'); i++) await wait(100);
    await wait(400);
    window.N = {
      wait,
      shown: () => document.getElementById('hos-names'),
      until: async (fn) => { for (let i = 0; i < 100 && !fn(); i++) await wait(50); return !!fn(); },
      // A key as the page hears it, all within one task: how fast a computer is does not come into it.
      press: (type, more, on) => (on || document.body).dispatchEvent(new KeyboardEvent(type, Object.assign({ key: 'Tab', code: 'Tab', bubbles: true, cancelable: true }, more))),
      focus: () => document.activeElement.outerHTML.slice(0, 120),
    };
  });
  return { run, key, point };
}

/** What shows, and what lies over what. */
function look() {
  const at = (e) => { const r = e.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom, name: e.getAttribute('data-tip') || e.getAttribute('data-tip-title') || e.textContent.slice(0, 30) }; };
  const own = [...document.querySelectorAll('.hos-bar [data-tip-desc], .hos-corners-bottom [data-tip-desc]')].filter((e) => e.offsetWidth);
  const cards = [...N.shown().children].map(at), over = (a, b) => a.l < b.r - 1 && b.l < a.r - 1 && a.t < b.b - 1 && b.t < a.b - 1;
  const bad = [];
  cards.forEach((a, i) => {
    if (a.l < 0 || a.t < 0 || a.r > innerWidth + 1 || a.b > innerHeight + 1) bad.push(`${a.name}: off the window`);
    cards.slice(i + 1).forEach((c) => { if (over(a, c)) bad.push(`${a.name} lies over ${c.name}`); });
    own.map(at).forEach((c) => { if (over(a, c)) bad.push(`${a.name} covers the control ${c.name}`); });
  });
  const lines = [...document.querySelectorAll('#hos-names .hos-tip-col')], icons = own.filter((e) => e.closest('.hos-col')), bars = own.filter((e) => !e.closest('.hos-col'));
  const rows = [...document.querySelectorAll('#hos-names .hos-names-list b')].map((b) => ({ name: b.textContent, words: b.nextElementSibling.textContent, x: 0 }));
  // Each corner's list: its first name, and how far its own corner is from the tip of its column.
  const lists = [...document.querySelectorAll('#hos-names .hos-names-list')].map((e) => {
    const r = e.getBoundingClientRect(), side = /hos-names-tip/.test(e.className) ? (/hos-tip-right/.test(e.className) ? 'right' : 'left') : 'middle', first = e.querySelector('b').textContent;
    if (side === 'middle') return { side, first, off: Math.round(Math.abs((r.left + r.right) / 2 - innerWidth / 2) / innerWidth * 100), top: r.top < innerHeight / 2 };
    const top = side === 'right' && first === 'System';
    const col = document.querySelector('.hos-col[data-corner="' + (top ? 'top' : 'bottom') + '_' + side + '"]').getBoundingClientRect();
    return { side, first, off: Math.max(Math.abs(side === 'left' ? r.left : innerWidth - r.right), Math.abs(top ? r.top - col.bottom : r.bottom - col.top)) };
  });
  return {
    bad,
    lists,
    icons: icons.length,
    // Each icon's line starts at its column's inner side, level with it, and says its name and its words.
    lines: icons.map((e, i) => {
      const a = at(e), l = lines[i] && at(lines[i]), c = e.closest('.hos-col').getBoundingClientRect(), right = /right$/.test(e.closest('.hos-col').getAttribute('data-corner'));
      return { name: a.name, ok: !!l && Math.abs(right ? l.r - c.left : l.l - c.right) < 1.5 && Math.abs((l.t + l.b) / 2 - (a.t + a.b) / 2) < 2 && lines[i].querySelector('b').textContent === a.name && lines[i].querySelector('span').textContent === e.getAttribute('data-tip-desc') };
    }).filter((x) => !x.ok).map((x) => x.name),
    bars: bars.map((e) => e.getAttribute('data-tip-desc')).sort(),
    rows,
    cut: [...document.querySelectorAll('#hos-names span:not(.hos-i)')].filter((e) => e.scrollHeight > e.clientHeight + 2 || e.scrollWidth > e.clientWidth + 1).map((e) => e.textContent),
    quiet: N.shown().getAttribute('aria-hidden'),
  };
}

test('held, every control in the corners has its name and its words, none over another', { skip }, async () => {
  for (const [w, h] of [[2560, 1440], [1920, 1080], [1280, 720]]) {
    const { run, key } = await open(w, h);
    await key('rawKeyDown');
    assert.ok(await run(() => N.until(() => N.shown())), `${w} x ${h}: the names show`);
    const d = await run(look), who = `${w} x ${h}`;
    assert.ok(d.icons >= 16, `${who}: the columns' icons are there: ${d.icons}`);
    assert.deepStrictEqual(d.lines, [], `${who}: these icons' lines are not beside them with their names and words`);
    assert.deepStrictEqual(d.bad, [], who);
    assert.deepStrictEqual(d.rows.map((r) => r.words).sort(), d.bars, `${who}: a row for each control in the bars`);
    for (const r of d.rows) assert.ok(r.name && r.words, `${who}: a name and its words: ${JSON.stringify(r)}`);
    for (const want of ['Life', 'Clock', 'Back', 'Forward', 'Calendar', 'Notices', 'Language', 'System', 'Play', 'Chat']) assert.ok(d.rows.some((r) => r.name === want), `${who}: ${want}: ${d.rows.map((r) => r.name)}`);
    const at = (side, first) => d.lists.find((l) => l.side === side && l.first === first);
    assert.ok(at('left', 'Play') && at('left', 'Play').off < 1, `${who}: Play's list has its bottom left on the tip of the green: ${JSON.stringify(d.lists)}`);
    assert.ok(at('middle', 'Life') && at('middle', 'Life').top && at('middle', 'Life').off < 6, `${who}: Life's hangs in the middle: ${JSON.stringify(d.lists)}`);
    if (h > 900) {
      for (const first of ['System', 'Chat']) assert.ok(at('right', first) && at('right', first).off < 1, `${who}: ${first}'s list is on the tip of its column: ${JSON.stringify(d.lists)}`);
      assert.equal(d.lists.length, 4, `${who}: a list for each corner: ${JSON.stringify(d.lists)}`);
    } else assert.deepStrictEqual(d.lists.map((l) => l.side).sort(), ['left', 'middle', 'middle'], `${who}: no room for two at the right side`);
    if (w === 2560) assert.deepStrictEqual(d.cut, [], `${who}: words cut short`);
    assert.equal(d.quiet, 'true', `${who}: a screen reader has these words from the controls themselves`);
  }
});

test('the first press moves the keyboard, its repeats move nothing, and letting go puts the names away', { skip }, async () => {
  const { run, key } = await open(1600, 900);
  const before = await run(() => N.focus());
  await key('rawKeyDown');
  const first = await run(() => N.focus());
  assert.notEqual(first, before, 'Tab moves the keyboard as ever');
  assert.ok(await run(() => N.until(() => N.shown())), 'held, the names show');
  for (let i = 0; i < 5; i++) await key('rawKeyDown', true);
  assert.equal(await run(() => N.focus()), first, 'the repeats of the held key leave the keyboard where it is');
  assert.ok(await run(() => !!N.shown()), 'and the names stay');
  await key('keyUp');
  assert.ok(await run(() => N.until(() => !N.shown())), 'let go, they are gone');
});

test('a quick press, Shift with Tab and a box that keeps Tab show nothing; another key and losing the window put them away', { skip }, async () => {
  const { run } = await open(1600, 900);
  const d = await run(async () => {
    const out = {}, later = async () => { await N.wait(700); return !!N.shown(); };
    N.press('keydown'); out.at_once = !!N.shown(); N.press('keyup');
    out.quick = await later();
    N.press('keydown', { shiftKey: true });
    out.shift = await later();
    N.press('keyup');
    const box = document.body.appendChild(document.createElement('textarea'));
    box.addEventListener('keydown', (e) => e.preventDefault());
    N.press('keydown', {}, box);
    out.box = await later();
    N.press('keyup', {}, box);
    N.press('keydown'); out.held = await later();
    N.press('keydown', { key: 'a', code: 'KeyA' }); out.other = !!N.shown();
    N.press('keyup');
    N.press('keydown'); out.again = await later();
    window.dispatchEvent(new Event('blur')); out.blur = !!N.shown();
    N.press('keyup');
    // Hints off: asked for this plainly, the words show.
    document.documentElement.setAttribute('data-hints', 'off');
    N.press('keydown'); out.off = await later() && [...document.querySelectorAll('#hos-names .hos-tip-col')].every((l) => l.querySelector('b') && l.querySelector('span'));
    N.press('keyup');
    return out;
  });
  assert.deepStrictEqual(d, { at_once: false, quick: false, shift: false, box: false, held: true, other: false, again: true, blur: false, off: true });
});

/** Every control of the corners with the colour it stands on, from the theme's own values; and, `held`, that of
 *  its line or its row, else of the line that is open. */
function colours(held) {
  const root = getComputedStyle(document.documentElement), hex = (n) => root.getPropertyValue(n).trim().match(/[0-9a-f]{2}/gi).map((h) => parseInt(h, 16));
  const rgb = (c) => { const n = c.match(/[\d.]+/g).slice(0, 3).map(Number); return /^color\(/.test(c) ? n.map((v) => v * 255) : n; };
  const S = HosTheme.shades, REALM = { top_left: 'life', top_right: 'system', bottom_left: 'play', bottom_right: 'society' };
  const tabs = [...document.querySelectorAll('.hos-bar-tabs .hos-part')];
  const ground = (e) => {
    const under = !held && e.matches(':hover'), at = e.closest('[data-corner]'), r = at && '--realm-' + REALM[at.getAttribute('data-corner')];
    if (e.classList.contains('hos-corner-page')) return hex(e.hasAttribute('aria-current') ? r : under ? r + '-under' : r + '-column');
    if (e.classList.contains('hos-corner')) return hex(under ? r + '-under' : r + '-deep');
    if (tabs.includes(e)) return under && !e.hasAttribute('aria-current') ? hex('--realm-life-under') : S.faded(hex('--realm-life'), S.tab(tabs.indexOf(e), tabs.length));
    const kind = ['clock', 'back', 'forward', 'wip', 'lang', 'bell', 'door'].find((k) => e.classList.contains('hos-band-' + k));
    return hex({ clock: '--realm-life', back: '--realm-life-back', forward: '--realm-life-forward', wip: '--warning', lang: '--warning-dark', bell: '--bg', door: '--realm-play' }[kind]);
  };
  const own = [...document.querySelectorAll('.hos-bar [data-tip-desc], .hos-corners-bottom [data-tip-desc]')].filter((e) => e.offsetWidth && !e.closest('.hos-wip-pop, .hos-lang-list'));
  const rows = [...document.querySelectorAll('#hos-names .hos-names-row')], lines = [...document.querySelectorAll('#hos-names .hos-tip-col')];
  const icons = own.filter((e) => e.closest('.hos-col'));
  const of = (e) => (!held ? document.getElementById('hos-corner-tip') : icons.includes(e) ? lines[icons.indexOf(e)] : rows.find((r) => r.lastChild.textContent === e.getAttribute('data-tip-desc')));
  return own.map((e) => {
    const card = of(e), want = ground(e), r = e.getBoundingClientRect(), here = { name: e.getAttribute('data-tip') || e.getAttribute('aria-label'), want, x: (r.left + r.right) / 2, y: (r.top + r.bottom) / 2, own: S.contrast(rgb(getComputedStyle(e).color), want) };
    if (!card || card.hidden) return here;
    const is = rgb(getComputedStyle(card).backgroundColor), words = [...card.querySelectorAll('b, span:not(.hos-i)')].filter((w) => w.textContent);
    const plain = (x) => x.textContent.trim().replace(/\d/g, '0'), b = card.querySelector('b');
    here.twice = !!b && [...e.querySelectorAll('*')].some((x) => !x.children.length && x.offsetWidth > 1 && plain(x) === plain(b));
    return Object.assign(here, { is, reads: Math.min(...words.map((w) => S.contrast(rgb(getComputedStyle(w).color), is))), edge: getComputedStyle(card).borderTopColor });
  });
}

test('a tooltip is in its button\'s own colours, under the pointer and with Tab held', { skip }, async () => {
  const { run, key, point } = await open(1920, 1080);
  const right = (who, c) => {
    assert.ok(c.is, `${who}: ${c.name}: something is open`);
    assert.ok(c.is.every((v, i) => Math.abs(v - c.want[i]) <= 1.5), `${who}: ${c.name}'s is ${c.is.map(Math.round)}, its button ${c.want}`);
    assert.ok(c.reads >= 4.45, `${who}: ${c.name}'s words are ${c.reads.toFixed(2)} to 1`);
  };
  const all = await run(colours, false), seen = new Set();
  assert.ok(all.length >= 26, 'every control is looked at: ' + all.length);
  for (const [k, c] of all.entries()) {
    await point(960, 540);
    await point(c.x, c.y);
    const now = (await run(colours, false))[k];
    right('under the pointer', now);
    // 2026-12-24, seen in a picture: the clock's figures went a link's orange on its red.
    assert.ok(now.own >= 4.45, `under the pointer: what is on ${now.name} itself is ${now.own.toFixed(2)} to 1`);
    // The name only where the button does not show it already, as in the app: not the clock's time a second time.
    assert.ok(!now.twice, `under the pointer: ${now.name}'s tooltip says again what its button shows`);
    seen.add(now.want.join());
  }
  assert.ok(seen.size >= 12, 'of many colours: ' + [...seen].join(' | '));
  await point(960, 540);
  await key('rawKeyDown');
  assert.ok(await run(() => N.until(() => N.shown())), 'the names show');
  for (const c of await run(colours, true)) right('with Tab held', c);
});
