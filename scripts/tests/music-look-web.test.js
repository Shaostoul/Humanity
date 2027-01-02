// The website's Music looks like the app's (2026-12-22, docs/design/web-native-parity.md, rung 4). The
// app's (src/gui/pages/music/): the title, the keys folded under it, the four tabs, group titles in Apps'
// colour with their tick, cards named at the heading size, and the written pieces in one box beside the
// chosen piece's details, nothing bold. What the page holds and does is music-web.test.js's.
//
// Run: node --test scripts/tests/music-look-web.test.js
//
// What it proves:
//  1. The frame, tabs, buttons, boxes and cards are the shared ones, and nothing is bold.
//  2. On the screen the title, a tab, a group's title, a card's name and a piece's title have the app's
//     sizes, and the piece whose details show is the one marked in the list, also before one is chosen.
//  3. The details' facts stand beside their names, and the four boxes over the list stand level.
//  4. A phone holds each of the four tabs.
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
const HTML = read(WEB, 'pages', 'music.html'), APP = read(WEB, 'pages', 'music-app.js');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "the shared page frame".
test('the frame, tabs, buttons, boxes and cards are the shared ones, and nothing is bold', () => {
  assert.match(HTML, /<main id="page-app" class="hos-page">/, 'the shared page frame');
  assert.match(HTML, /class="hos-tabs" role="tablist"/, 'the shared tabs');
  assert.match(HTML, /<details class="hos-fold" id="mp-keys">/, 'the shared fold');
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  for (const m of HTML.matchAll(/<button [^>]*>/g)) if (!m[0].includes('data-icon=')) assert.match(m[0], /hos-button (primary|secondary|ghost)/, m[0].slice(0, 80));
  for (const m of HTML.matchAll(/<(input|select) [^>]*>/g)) assert.match(m[0], m[1] === 'input' ? /hos-text/ : /hos-select/, m[0].slice(0, 80));
  for (const m of APP.matchAll(/el\('(?:button|a)', '([^']*)'/g)) assert.match(m[1], /hos-button (primary|secondary|ghost)/, m[0]);
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
async function open(width) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/music` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 1200 && !document.querySelector('#mp-w-list .title'); i++) await new Promise((r) => setTimeout(r, 100)); });
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

// Seen red 2026-12-22 with the first piece shown but not marked (as the page was): "the piece shown is
// the one marked"; and with a group's title at the body size: "a group's title at the heading size".
test("the title, a tab, a group's title, a card and a piece have the app's sizes, and the piece shown is marked", { skip }, async () => {
  const d = await (await open(1280))(() => {
    const token = (name) => { const p = document.createElement('p'); p.style.fontSize = `var(--text-${name})`; document.body.append(p); const s = getComputedStyle(p).fontSize; p.remove(); return s; };
    const at = (sel) => { const s = getComputedStyle(document.querySelector(sel)); return [s.fontSize, s.fontWeight]; };
    const marked = () => [[...document.querySelectorAll('#mp-w-list .chosen > .title')].map((b) => b.textContent), document.querySelector('#mp-w-detail h3').textContent];
    const out = { size: Object.fromEntries(['sm', 'base', 'xl', '3xl'].map((n) => [n, token(n)])), title: at('h1'), tab: at('#mp-tab-explore'), group: at('#mp-panel-explore .mp-title'), card: at('#mp-genres h3'), piece: at('#mp-w-list .title') };
    const s = getComputedStyle(document.documentElement), ink = document.createElement('p'); ink.style.color = s.getPropertyValue('--nav-cat-apps'); document.body.append(ink);
    out.ink = [getComputedStyle(document.querySelector('.mp-title')).color, getComputedStyle(ink).color];
    out.first = marked();
    document.querySelectorAll('#mp-w-list .title')[2].click();
    out.third = marked();
    return out;
  });
  const of = (n) => [d.size[n], '400'];
  assert.deepEqual(d.title, of('3xl'), 'the title size');
  assert.deepEqual(d.tab, of('base'), 'a tab at the body size');
  assert.deepEqual(d.group, of('xl'), "a group's title at the heading size");
  assert.equal(d.ink[0], d.ink[1], "a group's title in Apps' colour");
  assert.deepEqual(d.card, of('xl'), "a card's name at the heading size");
  assert.deepEqual(d.piece, of('base'), "a piece's title at the body size");
  for (const [marked, shown] of [d.first, d.third]) assert.deepEqual(marked, [shown], 'the piece shown is the one marked');
  assert.notEqual(d.first[1], d.third[1], 'another piece was chosen');
});

// Seen red 2026-12-22 without the boxes' one height: "the names level: 364,360,360,360".
test("the details' facts stand beside their names, and the boxes over the list stand level", { skip }, async () => {
  const d = await (await open(1280))(() => {
    document.getElementById('mp-tab-written').click();
    const top = (e) => Math.round(e.getBoundingClientRect().top), pair = document.querySelector('#mp-w-detail dl > div');
    return { facts: [top(pair.querySelector('dt')), top(pair.querySelector('dd'))], gap: Math.round(pair.querySelector('dd').getBoundingClientRect().left - pair.querySelector('dt').getBoundingClientRect().right), names: [...document.querySelectorAll('.mp-label > span')].map(top), boxes: [...document.querySelectorAll('.mp-label > input, .mp-label > select')].map(top) };
  });
  assert.equal(d.facts[0], d.facts[1], 'a fact on its name\'s line');
  assert.ok(d.gap >= 0 && d.gap < 12, 'right after it: ' + d.gap);
  // To a pixel: on Linux one name rounds to 362 beside three at 361 (GitHub, 2026-12-22).
  const level = (tops) => Math.max(...tops) - Math.min(...tops) <= 1;
  assert.ok(level(d.names), 'the names level: ' + d.names);
  assert.ok(level(d.boxes), 'the boxes level: ' + d.boxes);
  assert.equal(d.boxes.length, 4);
});

// Seen red 2026-12-22 with the cards 480 across: "explore: 496".
test('a phone holds each of the four tabs', { skip }, async () => {
  const d = await (await open(412))(() => ['now-playing', 'explore', 'written', 'yours'].map((t) => {
    document.getElementById('mp-tab-' + t).click();
    return [t, Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && !e.closest('.sr-only')).map((e) => Math.ceil(e.getBoundingClientRect().right)))];
  }));
  for (const [t, wide] of d) assert.ok(wide <= 413, t + ': ' + wide);
});
