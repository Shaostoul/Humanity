// The website's Stuff looks like the app's (2026-12-22, docs/design/web-native-parity.md, rung 4): one
// column on the shared widgets, a thing a card, the open one edged in the accent (src/gui/pages/stuff.rs).
// It had grey buttons of its own size, bold names, a chosen filter told only by its edge, and the keyboard
// fell out of the page at every press, because the list is drawn anew.
//
// Run: node --test scripts/tests/stuff-look-web.test.js
//
// What it proves:
//  1. The page has the shared frame and widgets, and nothing bold.
//  2. On the screen the title, a filter, a thing and its fields have the app's sizes and colours, the
//     page's one column.
//  3. The keyboard stays: opening, choosing, asking to delete, keeping, and Done each leave it on the
//     control that takes the pressed one's place.
//  4. A phone holds the page with a thing open.
//
// 2 to 4 run the page in a headless browser with an identity of the test's own, and skip, saying so, where
// there is none. CI has one. HOS_WEB_DIR points 1 at another copy of web/ (used to see it red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const HTML = fs.readFileSync(path.join(WEB, 'pages', 'stuff.html'), 'utf8').replace(/\r\n/g, '\n');

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "the shared page frame".
test('the page has the shared frame and widgets, and nothing bold', () => {
  assert.match(HTML, /<main class="hos-page dense column" id="page-app">/, 'the shared page frame');
  assert.match(HTML, /<section class="hos-sign-in" id="sf-locked" hidden>/, 'a locked list shows the way to open it (sign-in-web.test.js)');
  assert.equal([...HTML.matchAll(/class="hos-button secondary[^"]*" aria-pressed="(?:true|false)" data-filter=/g)].length, 4, 'the four filters');
  assert.doesNotMatch(HTML, /font-weight:\s*(500|600|700|800|bold)|\.sf button/, 'nothing bold, no button of its own');
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
/** The page with a list of the test's own: the identity and the key it asks for are made here. */
async function open(width, who) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const source = `(() => { const own = (n, v) => Object.defineProperty(window, n, { get: () => v, set() {}, configurable: false });
    own('getPqIdentity', async () => ({ dilithiumPublicHex: '${who}'.repeat(40) }));
    own('getPqStuffKey', () => crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt'])); })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/stuff` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => {
    const wait = async (ok) => { for (let i = 0; i < 1200 && !ok(); i++) await new Promise((r) => setTimeout(r, 100)); }, $ = (id) => document.getElementById(id);
    await wait(() => $('sf-open') && !$('sf-open').hidden);
    const type = (e, v) => { e.value = v; e.dispatchEvent(new Event('input', { bubbles: true })); };
    for (const [name, place, lent] of [['Cordless drill', 'Garage, shelf 3', 'Marcus'], ['Rice', 'Pantry', '']]) {
      type($('sf-new'), name); $('sf-add').click();
      const field = (which) => document.querySelector(`[id^="sf-${which}-"]`);
      type(field('place'), place); type(field('lent_to'), lent);
      if (name === 'Rice') $('sf-runs-out').click();
      [...document.querySelectorAll('.fields .hos-button.primary')].pop().click();
    }
  });
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

// Seen red 2026-12-22 with the open thing edged as the others: "the open one edged in the accent".
test("the title, a filter, a thing and its fields have the app's sizes and colours", { skip }, async () => {
  const d = await (await open(1280, 'ab'))(() => {
    const token = (css) => { const p = document.createElement('p'); p.style.cssText = css; document.body.append(p); const s = getComputedStyle(p), out = [s.fontSize, s.color]; p.remove(); return out; };
    const at = (sel) => { const s = getComputedStyle(document.querySelector(sel)); return [s.fontSize, s.color, s.backgroundColor, s.borderTopColor]; };
    document.querySelector('.thing .name').click();
    return {
      size: Object.fromEntries(['sm', 'base', '3xl'].map((n) => [n, token(`font-size:var(--text-${n})`)[0]])),
      hue: Object.fromEntries(['text', 'text-secondary', 'text-muted', 'accent', 'text-on-accent', 'info', 'warning', 'danger'].map((n) => [n, token(`color:var(--${n})`)[1]])),
      title: at('h1'), chosen: at('[data-filter="all"]'), place: at('#sf-list h2'), name: at('.thing .name'), lent: at('.tag.lent'), runs: at('.tag.runs-out'),
      open: at('.thing.open'), shut: at('.thing:not(.open)'), label: at('.fields label'), kind: at('#sf-lasts'), del: at('#sf-delete'),
      wide: Math.round(document.querySelector('.thing').getBoundingClientRect().width), count: document.getElementById('sf-count').textContent,
      bold: [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && parseInt(getComputedStyle(e).fontWeight, 10) > 400).map((e) => e.tagName + '.' + e.className),
    };
  });
  assert.deepEqual([d.title[0], d.chosen[0], d.place[0], d.name[0], d.lent[0], d.label[0]], [d.size['3xl'], d.size.base, d.size.base, d.size.base, d.size.sm, d.size.base], 'the sizes');
  assert.deepEqual([d.chosen[2], d.chosen[1], d.kind[2], d.del[2]], [d.hue.accent, d.hue['text-on-accent'], d.hue.accent, d.hue.danger], 'what is chosen filled in the accent, Delete in the danger colour');
  assert.deepEqual([d.place[1], d.name[1], d.lent[1], d.runs[1], d.label[1]], [d.hue.text, d.hue['text-secondary'], d.hue.info, d.hue.warning, d.hue['text-secondary']], 'the colours of the words');
  assert.equal(d.open[3], d.hue.accent, 'the open one edged in the accent');
  assert.notEqual(d.shut[3], d.hue.accent, 'and a shut one not');
  assert.deepEqual([d.wide, d.count], [860, '2 things'], "the page's one column (theme.ron column_width)");
  assert.deepEqual(d.bold, [], 'nothing bold');
});

// Seen red 2026-12-22 with render() not told what to hold: "opening it".
test('the keyboard stays on what takes the pressed control\'s place', { skip }, async () => {
  const d = await (await open(1280, 'cd'))(() => {
    const held = () => { const e = document.activeElement; return e === document.body ? 'nothing' : e.textContent || e.id; }, press = (id) => { document.getElementById(id).click(); return held(); };
    const name = document.querySelector('.thing .name'), out = {};
    name.click(); out.open = [held(), document.activeElement.getAttribute('aria-expanded')];
    out.kind = press('sf-runs-out'); out.ask = press('sf-delete'); out.keep = press('sf-keep');
    document.querySelector('.fields .hos-button.primary').click(); out.done = held();
    return out;
  });
  assert.deepEqual(d.open, ['Cordless drill', 'true'], 'opening it');
  assert.deepEqual([d.kind, d.ask, d.keep, d.done], ['Runs out', 'Keep it', 'Delete', 'Cordless drill'], 'choosing, asking, keeping, Done');
});

// Seen red 2026-12-22 with the notice's long name kept in one piece: "within the phone: 547".
test('a phone holds the page with a thing open, and the notice that names where a list was kept', { skip }, async () => {
  await open(412, 'ef');
  // The same person again with another key: the list does not open, is kept aside, and the page says so.
  const d = await (await open(412, 'ef'))(() => {
    document.querySelector('.thing .name').click();
    const p = document.getElementById('sf-problem');
    return { notice: !p.hidden && p.className, wide: Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth).map((e) => Math.ceil(e.getBoundingClientRect().right))) };
  });
  assert.equal(d.notice, 'hos-alert warning', 'the notice, a warning as in the app');
  assert.ok(d.wide <= 413, 'within the phone: ' + d.wide);
});
