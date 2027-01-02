// The website's How-to page looks like the app's (2026-12-22, docs/design/web-native-parity.md, rung 4).
// The app's (src/gui/pages/how_to.rs and how_to/): the title at the heading size, three panes, the
// category tree with a picture beside each category, buttons and ticks as everywhere else, nothing bold.
// The website had the same panes and rules with looks of its own: bold headings and buttons, pills with
// edges, lines between the steps, typed arrows and triangles, and a tree with no pictures. What the page
// does is how-to-web.test.js's.
//
// Run: node --test scripts/tests/how-to-look-web.test.js
//
// What it proves:
//  1. The frame, buttons, ticks and text boxes are the shared ones, nothing is bold, and every category's
//     picture is one the website draws.
//  2. On the screen the title, a pane's title, a row and a step have the app's sizes; each category has its
//     picture and its count; the open how-to's card is edged in the accent; a chosen answer is filled with it.
//  3. The page is drawn afresh on a press, and the keyboard stays on the button pressed.
//  4. A phone holds the page, with a finger's height for each row and tick.
//
// 2 to 4 run the page in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points 1 at another copy of web/ (used to see it red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(...p), 'utf8').replace(/\r\n/g, '\n');
const HTML = read(WEB, 'pages', 'how-to.html'), APP = read(WEB, 'pages', 'how-to-app.js'), ICONS = read(WEB, 'shared', 'icons.js');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const FILE = JSON.parse(read(ROOT, 'data', 'how_to', 'categories.json')).categories.sort((a, b) => a.order - b.order);

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "the shared page frame".
test('the frame, buttons, ticks and boxes are the shared ones, nothing is bold, every category has its picture', () => {
  assert.match(HTML, /<main id="howto-root" class="hos-page"/, 'the shared page frame');
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  const own = [...APP.matchAll(/h\('button', \{ type: 'button', className: '([^']*)'/g)].map((m) => m[1]);
  assert.deepEqual([...new Set(own)].sort(), ['hos-button ', 'howto-card', 'howto-card howto-planned', 'howto-row'], 'a button is the shared one, a row of the tree or a card');
  for (const m of APP.matchAll(/type: 'checkbox', ([^}]*)/g)) assert.match(m[1], /className: 'hos-check'/, 'a tick is the shared one');
  for (const m of APP.matchAll(/type: '(?:text|search)', ([^}]*)/g)) assert.match(m[1], /className: 'hos-text/, 'a text box is the shared one');
  assert.doesNotMatch(APP, /'[→▾▸]'/, 'arrows and triangles are drawn, not typed');
  for (const c of FILE) assert.match(ICONS, new RegExp(`^    ${c.icon}: '`, 'm'), `${c.id}'s picture, ${c.icon}`);
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
/** The page at a how-to of its own with a question in it, started; `run(fn, arg)` runs in it. */
async function open(width) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  if (width < 768) await browser.cdp('Emulation.setTouchEmulationEnabled', { enabled: true, maxTouchPoints: 5 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/how-to#test_jar_seals` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 1200 && !document.querySelector('.howto-step'); i++) await new Promise((r) => setTimeout(r, 100)); });
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

// Seen red 2026-12-22 with the tree drawn without its pictures: "a picture beside each category".
test("the title, the panes, a row and a step have the app's sizes, each category its picture, the choice its colour", { skip }, async () => {
  const d = await (await open(1600))(() => {
    const token = (css) => { const p = document.createElement('p'); p.style.cssText = css; document.body.append(p); const s = getComputedStyle(p), out = [s.fontSize, s.color]; p.remove(); return out; };
    const at = (sel) => { const s = getComputedStyle(document.querySelector(sel)); return [s.fontSize, s.fontWeight]; };
    const answer = [...document.querySelectorAll('.howto-controls [aria-pressed]')][0];
    answer.click();
    const chosen = document.querySelector('.howto-controls [aria-pressed="true"]');
    return {
      size: Object.fromEntries(['sm', 'base', 'xl'].map((n) => [n, token(`font-size:var(--text-${n})`)[0]])), accent: token('color:var(--accent)')[1],
      title: at('h1'), pane: at('.howto-view h2'), list: at('.howto-list h2'), row: at('.howto-row'), step: at('.howto-text'), line: at('.howto-line'),
      tree: [...document.querySelectorAll('.howto-row')].slice(1).filter((r) => r.style.paddingLeft.includes('0 *')).map((r) => [r.querySelector('.howto-title').textContent, r.querySelectorAll('.howto-icon svg').length, /^\d+( \/ \d+)?$/.test(r.querySelector('.howto-count').textContent)]),
      card: getComputedStyle(document.querySelector('.howto-card[aria-current="true"]')).borderTopColor, chosen: getComputedStyle(chosen).backgroundColor, mark: document.querySelector('.howto-stop svg').getBoundingClientRect().width,
      bold: [...document.querySelectorAll('#howto-root *')].filter((e) => e.offsetWidth && parseInt(getComputedStyle(e).fontWeight, 10) > 400).map((e) => e.className),
    };
  });
  const of = (n) => [d.size[n], '400'];
  assert.deepEqual([d.title, d.pane, d.list], [of('xl'), of('xl'), of('xl')], 'the titles at the heading size');
  assert.deepEqual([d.row, d.step], [of('base'), of('base')], 'a row and a step at the body size');
  assert.deepEqual(d.line, of('sm'), 'the line under the title small');
  assert.deepEqual(d.tree, FILE.map((c) => [c.title, 1, true]), 'a picture beside each category, and its count');
  assert.equal(d.card, d.accent, "the open how-to's card is edged in the accent");
  assert.equal(d.chosen, d.accent, 'a chosen answer is filled with it');
  assert.ok(d.mark < 24, 'the warning mark is the size of its words: ' + d.mark);
  assert.deepEqual(d.bold, [], 'nothing on the page is bold');
});

// Seen red 2026-12-22 without the focus put back: "the keyboard stays on the tick".
test('the keyboard stays on what it pressed', { skip }, async () => {
  const d = await (await open(1600))(() => {
    const out = {}, press = (e) => { e.focus(); e.click(); return document.activeElement; };
    const tick = press(document.querySelectorAll('.howto-step .hos-check')[1]);
    out.tick = [tick.id === document.querySelectorAll('.howto-step .hos-check')[1].id, tick.checked];
    const no = press([...document.querySelectorAll('.howto-controls [aria-pressed]')].filter((b) => b.textContent === 'No')[1]);
    out.no = [...document.querySelectorAll('.howto-controls [aria-pressed]')].filter((b) => b.textContent === 'No').indexOf(no);
    out.sort = press([...document.querySelectorAll('.howto-list .hos-tabs button')][1]).textContent;
    out.row = press(document.querySelectorAll('.howto-row')[2]).querySelector('.howto-title')?.textContent;
    out.wanted = document.querySelectorAll('.howto-list .hos-tabs button')[1].textContent;
    return out;
  });
  assert.deepEqual(d.tick, [true, true], 'the keyboard stays on the tick');
  assert.equal(d.no, 1, 'and on the second question\'s No, not the first\'s');
  assert.equal(d.sort, d.wanted, 'and on a way to sort');
  assert.equal(d.row, FILE[1].title, 'and on a category');
});

// Seen red 2026-12-22 with the rows at their desktop height: "a finger's height".
test("a phone holds the page, a finger's height for each row and tick", { skip }, async () => {
  const d = await (await open(412))(() => ({
    wide: Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#howto-root *')].filter((e) => e.offsetWidth).map((e) => Math.ceil(e.getBoundingClientRect().right))),
    low: Math.min(...[...document.querySelectorAll('.howto-row, .howto-step .hos-check, #howto-root .hos-button')].filter((e) => e.offsetWidth).map((e) => Math.round(e.getBoundingClientRect().height))),
  }));
  assert.ok(d.wide <= 413, 'within the phone: ' + d.wide);
  assert.ok(d.low >= 44, "a finger's height: " + d.low);
});
