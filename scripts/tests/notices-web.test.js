// The website's pop-up notices (web/shared/notices.js; the desktop app's src/gui/widgets/toasts.rs;
// docs/design/navigation-redesign.md 13.27, 2026-12-23). The operator: "Oh, what if we have the
// notifications cascade off to the left of the WIP button?"
//
// Run: node --test scripts/tests/notices-web.test.js
//
// What it proves, the last five in a headless browser (skipped, saying so, where there is none; CI has one):
//  1. No script of the website opens the browser's own alert(), which stops the page; and every page that
//     loads a script using hosNotice loads notices.js before it.
//  2. With the four corners a notice stands in the top bar, its end at the bell (13.28), its words whole; a
//     newer one takes that place and the older moves left; gone, the rest close up. No press lands on one.
//  3. One too long for a line stands under the bar, wrapped, on the page; a short one after it still takes
//     its place in the bar.
//  4. The same words are there once, the newest. A narrow window's notices stay on it.
//  5. On a phone they stand at the bottom middle, above what stands there, the newest highest.
//  6. The words are at 4.5 to 1 or more on every kind, in the bar and in a box, dark and light.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';

const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const under = (dir) => fs.readdirSync(dir, { withFileTypes: true }).flatMap((e) => (e.isDirectory() ? under(path.join(dir, e.name)) : [path.join(dir, e.name)]));
const code = (js) => js.replace(/\/\*[\s\S]*?\*\//g, '').replace(/^\s*\/\/.*$/gm, '');

// Seen red 2026-12-23 on the tree before: 55 places in 11 scripts.
test("no script opens the browser's own box, and a page whose scripts say something loads the notices", () => {
  const files = under(WEB), boxes = [], says = [];
  for (const f of files.filter((f) => f.endsWith('.js') && !/vendor|i18n-en/.test(f))) {
    const js = code(fs.readFileSync(f, 'utf8')), name = path.relative(WEB, f).replace(/\\/g, '/');
    if (/(^|[^\w.$=])(window\.)?alert\(/m.test(js)) boxes.push(name);
    if (/\bhosNotice\(/.test(js) && name !== 'shared/notices.js') says.push('/' + name);
  }
  assert.deepEqual(boxes, [], 'alert( in these');
  assert.ok(says.length >= 10, 'the scripts that say something were found: ' + says.length);
  const without = [];
  for (const f of files.filter((f) => f.endsWith('.html'))) {
    const srcs = [...fs.readFileSync(f, 'utf8').matchAll(/<script[^>]*\bsrc="?([^"?\s>]+)/g)].map((m) => m[1]);
    const first = srcs.findIndex((s) => says.includes(s)), at = srcs.indexOf('/shared/notices.js');
    if (first >= 0 && (at < 0 || at > first)) without.push(path.basename(f) + ' loads ' + srcs[first]);
  }
  assert.deepEqual(without, [], 'and not notices.js before it');
});

let server = null, browser = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The Workshop with the notices' script beside it: every page that has them today has tabs, and this one has no tabs of its own (Files shares the bar with Market since 2026-12-24), `width` wide, with the parts of the page the tests read as `N`. */
async function open(width, height = 900, touch = false, still = false) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: touch }, sessionId);
  await browser.cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: still ? 'reduce' : 'no-preference' }] }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/workshop` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => {
    for (let i = 0; i < 80 && document.readyState !== 'complete'; i++) await new Promise((r) => setTimeout(r, 100));
    document.head.appendChild(Object.assign(document.createElement('script'), { src: '/shared/notices.js' }));
    for (let i = 0; i < 80 && !(window.hosNotice && document.querySelector('.hub-nav .hos-bar')); i++) await new Promise((r) => setTimeout(r, 100));
    // The page's letters first: on a busy computer they came after the notice was in its place, and the bar's
    // words, a little wider in them, moved the bell 4 px on (2026-12-23).
    await document.fonts.ready;
    await new Promise((r) => setTimeout(r, 400));
    const box = (e) => { const r = e.getBoundingClientRect(); return { x: r.left, y: r.top, right: r.right, bottom: r.bottom, w: r.width, h: r.height }; };
    window.N = {
      wait: (ms) => new Promise((r) => setTimeout(r, ms)),
      box,
      all: () => [...document.querySelectorAll('.hos-notice')].map((e) => ({ words: e.textContent, bar: e.classList.contains('in-bar'), ...box(e), text: box(e.lastChild) })),
      bell: () => box(document.querySelector('.hos-band-bell')), top: () => box(document.querySelector('.hos-bar')),
    };
  });
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

// Seen red 2026-12-23 with the newest put at the row's far end, and with one there whole at once.
test('they come out beside the bell, the newest next to it, and close up as one goes', { skip }, async () => {
  const run = await open(1600);
  const d = await run(async () => {
    hosNotice('Copied', 'success');
    const start = N.all()[0].w;
    await N.wait(400);
    const one = N.all();
    await N.wait(900);
    hosNotice('Could not save', 'error');
    await N.wait(400);
    const two = N.all(), bell = N.bell(), top = N.top();
    const at = two[1], press = document.elementFromPoint(at.x + at.w / 2, at.y + at.h / 2);
    const landed = !!press && !press.closest('.hos-notice');
    await N.wait(1700);
    return { start, one, two, bell, top, landed, after: N.all() };
  });
  const lean = d.top.h;
  assert.ok(d.start <= lean + 1, 'it starts under the bell: ' + d.start);
  assert.equal(d.one.length, 1);
  assert.deepEqual([d.one[0].bar, d.one[0].y, d.one[0].h], [true, d.top.y, d.top.h], 'as tall as the bar, in it');
  // Its slant runs beside the bell's, 4 px off it.
  assert.ok(Math.abs(d.bell.x + lean - 4 - d.one[0].right) < 1.5, `its end at the bell: ${d.one[0].right} and ${d.bell.x + lean}`);
  assert.deepEqual(d.two.map((n) => n.words), ['Copied', 'Could not save']);
  assert.ok(Math.abs(d.two[1].right - d.one[0].right) < 1.5, 'the newer takes the place beside the bell');
  assert.ok(d.two[0].right < d.two[1].x + lean, 'the older is left of it: ' + d.two[0].right + ', ' + d.two[1].x);
  for (const n of d.two) assert.ok(n.text.x >= n.x + lean && n.text.right <= n.right - lean, 'its words clear of both slants: ' + n.words);
  assert.ok(d.landed, 'a press goes to what is under it');
  assert.deepEqual(d.after.map((n) => n.words), ['Could not save'], 'the first is gone by itself, and what went wrong stays to be read');
});

test('with Reduce Motion they are there at once', { skip }, async () => {
  const run = await open(1600, 900, false, true);
  const d = await run(async () => { hosNotice('Copied', 'success'); const at = N.all()[0]; await N.wait(300); return [at, N.all()[0]]; });
  assert.deepEqual(d[0], d[1], 'whole and in its place from the first');
});

// Seen red 2026-12-23 with every notice put in the bar, and with one said twice kept twice.
test('a long one stands under the bar, whole, and a short one still takes its place in the bar', { skip }, async () => {
  const run = await open(1280);
  const long = 'The backup could not be read: '.concat('the file ends in the middle of a line, which happens when a copy was stopped. '.repeat(4)).trim();
  const d = await run(async (long) => {
    hosNotice(long, 'error');
    hosNotice('Copied', 'success');
    hosNotice('Copied', 'success');
    await N.wait(400);
    return { all: N.all(), top: N.top(), seen: document.documentElement.clientWidth };
  }, long);
  assert.deepEqual(d.all.map((n) => [n.words, n.bar]), [[long, false], ['Copied', true]], 'the same words once');
  const [n] = d.all;
  assert.ok(n.y >= d.top.bottom && n.x >= 0 && n.right <= d.seen, 'under the bar, on the page');
  assert.ok(n.w <= 760.5 && n.h > 40, `wrapped: ${n.w} x ${n.h}`);
  assert.ok(n.text.right <= n.right && n.text.bottom <= n.bottom, 'its words inside it');
});

// Seen red 2026-12-23 with the bar's room not asked for.
test('in a narrower window what does not fit in the bar stands under it', { skip }, async () => {
  const run = await open(1100, 700);
  const d = await run(async () => {
    for (const w of ['Copied', 'Your theme is back as it was', 'Could not reach the server', 'Saved']) hosNotice(w, 'info');
    await N.wait(400);
    return { all: N.all(), arrows: N.box(document.querySelector('.hub-nav .hos-bar-gap')).x, seen: document.documentElement.clientWidth };
  });
  assert.deepEqual([d.all.length, d.all.some((n) => n.bar), d.all.some((n) => !n.bar)], [4, true, true], 'some in the bar, some under it');
  for (const n of d.all) assert.ok(n.bar ? n.x >= d.arrows - 1 : n.x >= 0 && n.right <= d.seen, n.words + ' stays in its room: ' + n.x);
  const boxed = d.all.filter((n) => !n.bar).sort((a, b) => a.y - b.y);
  for (let i = 1; i < boxed.length; i++) assert.ok(boxed[i].y >= boxed[i - 1].bottom, 'one under the other');
});

// Seen red 2026-12-23 with each put at the window's very bottom.
test('on a phone they stand at the bottom middle, the newest highest', { skip }, async () => {
  const run = await open(412, 915, true);
  const d = await run(async () => {
    hosNotice('Copied', 'success');
    hosNotice('Could not reach the server. Check the connection, then try once more.', 'error');
    await N.wait(300);
    const strip = document.querySelector('.hos-wip-strip');
    return { all: N.all(), seen: document.documentElement.clientWidth, floor: strip && N.box(strip).h ? N.box(strip).y : innerHeight };
  });
  const [a, b] = d.all;
  assert.deepEqual([a.bar, b.bar], [false, false]);
  for (const n of d.all) assert.ok(n.x >= 15.5 && n.right <= d.seen - 15.5 && Math.abs((n.x + n.right) / 2 - d.seen / 2) < 1.5, n.words + ' in the middle: ' + n.x + ' to ' + n.right);
  assert.ok(b.bottom <= a.y && a.bottom <= d.floor, 'above what stands at the bottom, the newest highest');
});

// Seen red 2026-12-23 with the bar's words in the kind's own colour.
test('the words read on every kind, dark and light', { skip }, async () => {
  const run = await open(1600);
  const low = await run(async () => {
    const paint = document.createElement('canvas').getContext('2d', { willReadFrequently: true });
    const rgb = (c) => { paint.clearRect(0, 0, 1, 1); paint.fillStyle = c; paint.fillRect(0, 0, 1, 1); return [...paint.getImageData(0, 0, 1, 1).data].slice(0, 3); };
    const lum = (c) => { const [r, g, b] = c.map((v) => { v /= 255; return v <= 0.04045 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
    const ratio = (a, b) => { const [x, y] = [lum(a), lum(b)].sort((p, q) => q - p); return (x + 0.05) / (y + 0.05); };
    const out = [];
    let seen = 0;
    for (const scheme of ['dark', 'light']) {
      hosSettings.change('theme', scheme);
      for (const kind of ['success', 'info', 'error']) for (const words of ['Short ' + scheme + kind, 'Two\nlines ' + scheme + kind]) {
        hosNotice(words, kind);
        const e = [...document.querySelectorAll('.hos-notice')].pop(), bar = e.classList.contains('in-bar');
        const back = rgb(bar ? getComputedStyle(e, '::before').backgroundColor : getComputedStyle(e).backgroundColor);
        const r = ratio(rgb(getComputedStyle(e).color), back), i = ratio(rgb(getComputedStyle(e.firstChild).color), back);
        seen++;
        if (r < 4.5 || i < 3) out.push(`${scheme} ${kind} ${bar ? 'in the bar' : 'in a box'}: words ${r.toFixed(1)}, icon ${i.toFixed(1)}`);
      }
    }
    return { out, seen };
  });
  assert.equal(low.seen, 12);
  assert.deepEqual(low.out, []);
});
