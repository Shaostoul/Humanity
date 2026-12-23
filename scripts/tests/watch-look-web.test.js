// The website's Watch looks and works like the app's (2026-12-21, docs/design/web-native-parity.md,
// rung 4). The app's (src/gui/pages/watch.rs): the page's name and one line, the stream being watched
// with Stop watching, what is live now as rows with a Watch button, and Watch by name. The website had
// an empty black box over the list with nothing to watch in it, no way back to the list, no Watch by
// name, no word by key and no hint.
//
// Run: node --test scripts/tests/watch-look-web.test.js
//
// What it proves:
//  1. The frame and the controls are the shared ones, with no bold; the app's words are the website's,
//     by key, and every control has a hint.
//  2. With nothing chosen there is no player; a row says what the app's row says and its Watch opens
//     the stream's own address; Watch by name is off until a name is typed.
//  3. Watching: LIVE, the name, the frames counted, the row's button off, and Stop watching goes back;
//     a stream that is not live says so and keeps saying it when the connection then closes.
//  4. A phone holds the page.
//
// 2, 3 and 4 run the page in a headless browser and skip, saying so, where there is none. CI has one.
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
const HTML = read(WEB, 'pages', 'watch.html'), APP = read(WEB, 'pages', 'watch-app.js');
const CSS = (HTML.match(/<style>([\s\S]*?)<\/style>/) || [, ''])[1].replace(/\/\*[\s\S]*?\*\//g, '');
const EN = JSON.parse(read(ROOT, 'data', 'i18n', 'en.json')).watch;
const { withWords } = require(path.join(ROOT, 'scripts', 'lib', 'app-words.js')); // the app's code with its words in place of their keys
const RUST = withWords(read(ROOT, 'src', 'gui', 'pages', 'watch.rs'));

test("the frame and the controls are the shared ones, and the words are the app's, by key", () => {
  assert.match(HTML, /<main id="page-app" class="hos-page">\s*<h1 data-i18n="watch\.title"/, 'the shared page frame');
  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)|text-transform/, 'no bold, no capitals');
  for (const m of HTML.matchAll(/<(button|input) [^>]*>/g)) assert.match(m[0], /class="hos-(button \w+|text)".*data-i18n-tip=/, m[0].slice(0, 90));
  for (const [key, words] of Object.entries({ title: 'Watch', live: 'LIVE', connecting: 'Connecting...', waiting: 'Waiting for video...', stop: 'Stop watching', live_now: 'Live now',
    nobody: 'Nobody is streaming right now.', watch: 'Watch', watching_now: 'Watching', by_name: 'Watch by name', by_name_placeholder: 'stream name' })) {
    assert.equal(EN[key], words, 'the website: ' + key);
    assert.ok(RUST.includes('"' + words + '"'), 'the app: ' + words);
    assert.ok(HTML.includes('"watch.' + key + '"') || APP.includes("'" + key + "'"), 'the page says it by its key: ' + key);
  }
});

let server = null, browser = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });
/** The page with two live streams; the socket to "ann" sends frames, any other answers "not live". */
async function open(width, query) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `(() => { const real = window.fetch, Real = window.WebSocket;
    window.fetch = (u, i) => /api\\/live/.test(String(u)) ? Promise.resolve(new Response(JSON.stringify({ streams: [{ id: 'ann', title: 'Garden walk', viewers: 3, chat: '#live-ann' }, { id: 'ben', title: '', viewers: 1 }] }))) : real(u, i);
    window.WebSocket = function (url, p) { if (!/ws\\/live\\/sub/.test(url)) return new Real(url, p);
      const s = { close() {} };
      const go = async () => { if (!/\\/ann$/.test(url)) { s.onmessage({ data: '{"ok":false,"error":"not live"}' }); s.onclose({}); return; }
        const c = document.createElement('canvas'); c.width = 640; c.height = 360; c.getContext('2d').fillRect(0, 0, 640, 360);
        const jpeg = new Uint8Array(await (await new Promise((r) => c.toBlob(r, 'image/jpeg'))).arrayBuffer()), f = new Uint8Array(9 + jpeg.length); f[0] = 1; f.set(jpeg, 9);
        s.onmessage({ data: f.buffer }); s.onmessage({ data: f.buffer }); };
      setTimeout(go, 300); return s; }; })()` }, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 1000, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/watch${query || ''}` }, sessionId);
  await PW.run(browser.cdp, sessionId, async () => { 
    const rest = (ms) => new Promise((r) => setTimeout(r, ms));
    for (let i = 0; i < 60 && !document.querySelector('#w-list .hos-button'); i++) await rest(100);
    // Until the stream asked for has said how it is (its two frames counted, or why it can't be seen), up to 10 s: a busy
    // machine took longer than the 0.8 s this used to give it (GitHub, 2026-12-23). Then a moment more, so what is said has to stay said.
    const said = () => !new URLSearchParams(location.search).get('s') || document.querySelector('#w-msg').offsetHeight > 0 && !/\.\.\.$/.test(document.querySelector('#w-msg').textContent)
      || /^2 /.test(document.querySelector('#s-frames').textContent) && /\d/.test(document.querySelector('#s-res').textContent);
    for (let i = 0; i < 100 && !said(); i++) await rest(100);
    await rest(400);
  });
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  if (process.env.HOS_SHOTS) fs.writeFileSync(path.join(process.env.HOS_SHOTS, `watch-${width}${(query || '').replace(/\W/g, '-')}.png`), Buffer.from((await browser.cdp('Page.captureScreenshot', { format: 'png' }, sessionId)).data, 'base64'));
  return run;
}
const skip = Browser ? false : 'no browser found here';
const look = () => {
  const text = (q) => document.querySelector(q).textContent, shown = (q) => document.querySelector(q).offsetHeight > 0;
  return { player: shown('#w-player'), status: text('#w-status'), name: text('#w-name'), frames: text('#s-frames'), size: text('#s-res'), message: shown('#w-msg') ? text('#w-msg') : '', stop: document.querySelector('#w-player .hos-button').getAttribute('href'),
    rows: [...document.querySelectorAll('#w-list .watch-line')].map((r) => { const b = r.querySelector('.hos-button'); return [...[...r.children].map((c) => c.textContent), b.getAttribute('href') || (b.disabled ? 'off' : 'on'), !!b.dataset.tipDesc]; }) };
};

test("nothing chosen: no player, the app's rows, and Watch by name", { skip }, async () => {
  const run = await open(1280), d = await run(look);
  assert.equal(d.player, false, 'no empty box');
  assert.deepEqual(d.rows, [['Garden walk', '3 watching, chat #live-ann', 'Watch', '/watch?s=ann', true], ['ben', '1 watching', 'Watch', '/watch?s=ben', true]]);
  const by = await run(async () => {
    const box = document.getElementById('w-by'), b = document.querySelector('#w-by-name button'), was = b.disabled;
    box.value = 'cat'; box.dispatchEvent(new Event('input', { bubbles: true }));
    const f = document.getElementById('w-by-name'); return { was, now: b.disabled, to: new URL(f.action).pathname + '?' + new URLSearchParams(new FormData(f)) };
  });
  assert.deepEqual(by, { was: true, now: false, to: '/watch?s=cat' });
});

test('watching: live, counted, and a way back; not live: said, and it stays said', { skip }, async () => {
  const d = await (await open(1280, '?s=Ann'))(look);
  assert.deepEqual([d.player, d.status, d.name, d.frames, d.size, d.message, d.stop], [true, 'LIVE', 'ann', '2 frames received', '640 x 360', '', '/watch']);
  assert.deepEqual(d.rows[0], ['Garden walk', '3 watching, chat #live-ann', 'Watching', 'off', true], 'the one being watched');
  const none = await (await open(1280, '?s=cat'))(look);
  assert.deepEqual([none.player, none.status, none.message], [true, 'cat is not streaming right now.', 'cat is not streaming right now.'], 'the reason, not only that it ended');
});

test('a phone holds the page', { skip }, async () => {
  const run = await open(412, '?s=ann');
  // 412 and not innerWidth: a phone's page grows to hold what runs past the screen.
  assert.deepEqual(await run(() => [...document.querySelectorAll('#page-app *')].filter((e) => e.offsetWidth && e.getBoundingClientRect().right > 413).map((e) => e.tagName + '.' + e.className)), []);
});
