// The website's Calculator looks and works like the app's (2026-12-22, docs/design/web-native-parity.md,
// rung 4). The app's (src/gui/pages/calculator.rs): the title, the modes, then one pad with its display,
// functions and keys at the left and the history at the right. The website had two pads, one with the
// functions and one without, in a column down the middle, bold, in colours of its own; its hints said
// angles are in radians (they are in degrees), and its pow key could not be finished: it typed pow(,
// which needs a comma, and no key gave one (BUG-632).
//
// Run: node --test scripts/tests/calculator-look-web.test.js
//
// What it proves:
//  1. The frame, the tabs, the buttons and the boxes are the shared ones, nothing is bold, theme tokens
//     only, and no hint says radians.
//  2. Every key of the pad can be pressed into a sum that works out, pow as the app's square; the
//     history has each, newest first, and a line of it puts its sum back.
//  3. The keyboard types into the pad, and Enter on a button of the page presses that button.
//  4. The units and the money convert, and a rate is never said to be coming.
//  5. A phone holds each of the three.
//
// 2 to 5 run the page in a headless browser and skip, saying so, where there is none. CI has one.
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
const HTML = read(WEB, 'pages', 'calculator.html');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const EN = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json')).calculator;

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "the shared page frame".
test('the frame and the controls are the shared ones, and no hint says radians', () => {
  assert.match(HTML, /<main id="calc-app" class="hos-page">\s*<h1 data-i18n="calculator\.title"/, 'the shared page frame');
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)/, 'no bold');
  assert.doesNotMatch(CSS, /#[0-9a-fA-F]{3,8}\b(?!-)[;\s]|rgba?\(/, 'theme tokens only');
  for (const m of HTML.matchAll(/<button [^>]*>/g)) assert.match(m[0], /class="(hos-button (ghost|secondary|danger)( sm)?|calc-key( fn| op| red| equals)?)".*data-i18n-tip=/, m[0].slice(0, 90));
  for (const m of HTML.matchAll(/<(input|select) [^>]*>/g)) assert.match(m[0], /class="(hos-text( calc-code)?|hos-select)".*data-i18n-tip=/, m[0].slice(0, 90));
  assert.equal((HTML.match(/class="calc-keys"/g) || []).length, 1, 'one pad');
  for (const [k, words] of Object.entries(EN)) if (typeof words === 'string') assert.doesNotMatch(words, /radian|coming soon/i, k);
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
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `try { localStorage.removeItem('hos_calc_history_v1'); } catch (e) {}
    window.__press = (keys) => { for (const k of keys) [...document.querySelectorAll('.calc-key')].find((b) => b.textContent === k).click(); return document.getElementById('calc-result').textContent; };
    window.__past = () => [...document.querySelectorAll('.calc-sum-row')].map((r) => r.textContent);` }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/calculator` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { for (let i = 0; i < 1200 && !document.querySelector('[data-cat]'); i++) await new Promise((r) => setTimeout(r, 100)); });
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

// Seen red 2026-12-22 with the pow key typing pow( as it did: "pow squares", 'Error'.
test('every key works, and the history has each sum and puts one back', { skip }, async () => {
  const d = await (await open(1280))(() => {
    const p = window.__press, s = [p([...'12+3*4', '=']), p(['C', '3', 'pow', '=']), p(['C', 'sin', ...'30', ')', '=']), p(['C', 'sqrt', '9', ')', '^', '2', '=']), p(['C', 'n!', '4', ')', '/', '6', '-', '1', '=']),
      p(['C', ...'50', '%', '=']), p(['C', '7', '8', 'DEL', '.', '5', '=']), p(['C', 'cos', '0', ')', '+', 'tan', '0', ')', '+', 'log', ...'100', ')', '+', 'ln', 'e', ')', '=']), p(['C', '(', 'pi', ')', '=']), p(['C', '2', '+', '='])];
    const past = window.__past(), pad = document.querySelector('.calc-pad').getBoundingClientRect(), side = document.querySelector('.calc-past').getBoundingClientRect();
    const rows = document.querySelectorAll('.calc-sum-row'); rows[rows.length - 1].click();
    const back = [document.getElementById('calc-expr').textContent, document.getElementById('calc-result').textContent];
    document.getElementById('hist-clear').click();
    // A sum too long for one line leaves the keys where they were.
    const gone = () => !document.getElementById('hist-clear').offsetHeight, top = () => document.querySelector('.calc-keys').getBoundingClientRect().top;
    p(['C']); const short = top(); p([...'12345*(6789+987)-25000']); const long = top();
    return { moved: long - short, s, past, back, beside: side.left > pad.right && Math.abs(side.top - pad.top) < 2, after: document.getElementById('hist-list').textContent, clear: gone() };
  });
  assert.equal(d.s[1], '9', 'pow squares');
  assert.deepEqual(d.s, ['24', '9', '0.5', '9', '3', '0.5', '7.5', '4', '3.14159265359', EN.error]);
  assert.equal(d.past.length, 9, 'a sum that cannot be worked out is not kept');
  assert.equal(d.past[8], '12+3*4 = 24', 'the oldest last');
  assert.deepEqual(d.back, ['12+3*4 =', '24'], 'a line puts its sum back');
  assert.equal(d.moved, 0, 'a long sum does not move the keys');
  assert.ok(d.beside, 'the history is beside the pad');
  assert.deepEqual([d.after, d.clear], [EN.no_history, true], 'Clear History empties it and goes');
});

// Seen red 2026-12-22 with Enter always working out the sum: "Enter on Converter opens it".
test('the keyboard types the sum, and Enter on a button presses it', { skip }, async () => {
  const run = await open(1280);
  const d = await run(() => {
    const type = (key, on, more) => (on || document.body).dispatchEvent(new KeyboardEvent('keydown', Object.assign({ key, bubbles: true, cancelable: true }, more)));
    for (const k of ['(', '1', '+', '2', ')', '*', '4', '5', 'Backspace', 'Enter']) type(k);
    const sum = document.getElementById('calc-result').textContent;
    const free = type('1', document.body, { ctrlKey: true });
    document.querySelector('[data-mode=converter]').focus();
    return { sum, free, left: type('Enter', document.querySelector('[data-mode=converter]')) };
  });
  assert.equal(d.sum, '12');
  assert.equal(d.free, true, "the browser's own shortcuts are left alone");
  assert.equal(d.left, true, 'Enter on Converter opens it');
});

// Seen red 2026-12-22 with the second unit left at the first: '1'.
test('units and money convert', { skip }, async () => {
  const d = await (await open(1280))(() => {
    const set = (id, v) => { const e = document.getElementById(id); e.value = v; e.dispatchEvent(new Event(e.tagName === 'SELECT' ? 'change' : 'input', { bubbles: true })); }, of = (id) => document.getElementById(id).value;
    document.querySelector('[data-mode=converter]').click();
    const shown = [...document.querySelectorAll('.calc-mode')].filter((p) => p.offsetHeight).map((p) => p.id), first = of('conv-to-val');
    document.querySelector('[data-cat=temperature]').click(); set('conv-from-val', '100'); const hot = of('conv-to-val');
    document.querySelector('[data-mode=currency]').click(); set('cur-amount', '20'); set('cur-rate', '1.5'); set('cur-to', 'php');
    return { shown, first, hot, money: of('cur-result'), line: document.getElementById('cur-rate-line').textContent };
  });
  assert.deepEqual(d, { shown: ['panel-converter'], first: '0.001', hot: '212', money: '30 PHP', line: '1 USD in PHP' });
});

// Seen red 2026-12-22 with the pad 480 across on a phone: "arithmetic: 496".
test('a phone holds each of the three', { skip }, async () => {
  const d = await (await open(412))(() => Object.fromEntries(['arithmetic', 'converter', 'currency'].map((m) => {
    document.querySelector(`[data-mode=${m}]`).click();
    return [m, Math.max(document.documentElement.scrollWidth, ...[...document.querySelectorAll('#calc-app *')].filter((e) => e.offsetWidth).map((e) => Math.ceil(e.getBoundingClientRect().right)))];
  })));
  for (const [m, wide] of Object.entries(d)) assert.ok(wide <= 413, m + ': ' + wide);
});
