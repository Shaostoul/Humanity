// The website's Download page (web/pages/download.html, download-app.js): it looks like the app, offers each
// device its own file, and never says a file is there that the newest release does not carry.
//
// Run: node --test scripts/tests/download-web.test.js
//
// What it proves:
//  1. The page is on the shared widgets, nothing bold, every link hinted, every word by key.
//  2. Each kind of device gets its own card: a Mac with an Apple chip the Apple file (Chrome answers "arm";
//     until 2026-12-22 it was given the Intel one), a Mac that will not say both, an iPad the website though
//     it calls itself a Macintosh, a Linux computer with an Arm processor the website and why.
//  3. With no script the phone app is "not published yet": its parts are hidden in the markup.
//  4. In a browser, with this server's list of releases: the big button is that device's own file with its
//     size, its steps are open, and the phone app shows only when the release carries it by its exact name
//     (docs/design/platforms.md; never a test-signed one).
//  5. A release list that will not load leaves every button on the newest release on GitHub.
//  6. On the smallest common phone the button shows without scrolling, clear of the notice at the bottom.
//
// 4 to 6 run the page in a headless browser and skip, saying so, where there is none. CI has one.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(WEB, ...p), 'utf8').replace(/\r\n/g, '\n');
const HTML = read('pages', 'download.html'), JS = read('pages', 'download-app.js');

// Seen red 2026-12-22 on the page before it (HOS_WEB_DIR): "nothing bold".
test('the page is on the shared widgets, nothing bold, its words by key and its links hinted', () => {
  const page = HTML.replace(/<!--[\s\S]*?-->/g, ''), main = page.slice(page.indexOf('<main'), page.indexOf('</main>'));
  assert.doesNotMatch(page, /font-weight:\s*(500|600|700|800|900|bold)|<strong|<b[ >]/, 'nothing bold');
  assert.match(main, /<main class="hos-page column" id="page-app">/);
  for (const m of main.matchAll(/<(a|summary)\b[^>]*>/g)) assert.match(m[0], /data-i18n-tip="/, 'hinted: ' + m[0].slice(0, 90));
  for (const m of main.matchAll(/<(h1|h2|h3|p|li|summary)\b([^>]*)>([^<]+)/g)) assert.ok(/data-i18n="/.test(m[2]) || !m[3].trim(), 'by key: ' + m[0].slice(0, 90));
  assert.doesNotMatch(JS, /innerHTML/);
});

// Seen red 2026-12-22 with the old rule (`arch === 'arm64'` alone meant an Apple chip).
test('each kind of device gets its own card', () => {
  const start = JS.indexOf('function deviceOf('), ctx = vm.createContext({});
  vm.runInContext(JS.slice(start, JS.indexOf('\n  }\n', start) + 5) + ';globalThis.deviceOf = deviceOf;', ctx);
  const MAC = 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/605.1.15 Version/18.0 Safari/605.1.15';
  const rows = [
    ['Windows', 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', {}, 0, { card: 'card-windows' }],
    ['a Mac, asked: Apple', MAC, { platform: 'macos', architecture: 'arm' }, 0, { card: 'card-macos-arm' }],
    ['a Mac, asked: Intel', MAC, { platform: 'macos', architecture: 'x86' }, 0, { card: 'card-macos-intel' }],
    ['a Mac that will not say', MAC, {}, 0, { card: 'card-macos-arm', or: 'card-macos-intel' }],
    ['an iPad', MAC, {}, 5, { card: 'card-ios' }],
    ['an iPhone', 'Mozilla/5.0 (iPhone; CPU iPhone OS 18_0 like Mac OS X)', {}, 5, { card: 'card-ios' }],
    ['Linux', 'Mozilla/5.0 (X11; Linux x86_64; rv:140.0)', {}, 0, { card: 'card-linux' }],
    ['Linux on Arm', 'Mozilla/5.0 (X11; Linux aarch64; rv:140.0)', {}, 0, { card: 'card-web', arm: true }],
    ['Android', 'Mozilla/5.0 (Linux; Android 14; OnePlus) Mobile', {}, 5, { card: 'card-android' }],
    ['a Chromebook', 'Mozilla/5.0 (X11; CrOS x86_64 14541.0.0)', {}, 0, { card: 'card-web' }],
    ['anything else', '', {}, 0, { card: 'card-web' }],
  ];
  for (const [name, ua, seen, touches, want] of rows) {
    assert.deepEqual({ ...ctx.deviceOf(ua, seen, touches) }, want, name);
    assert.ok(HTML.includes(`id="${want.card}"`), name + ': the page has ' + want.card);
  }
});

test('with no script the phone app is there, as every other file is', () => {
  const parts = [...HTML.matchAll(/<[a-z0-9]+[^>]*\bdata-when="(there|none)"[^>]*>/g)];
  assert.ok(parts.length >= 8, 'the two states are in the markup');
  for (const m of parts) assert.equal(/\shidden[\s>]/.test(m[0]), m[1] === 'none', m[0].slice(0, 100));
});

let server = null, browser = null, last = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

const PHONE = { ua: 'Mozilla/5.0 (Linux; Android 14; OnePlus) Mobile', size: [375, 667] };
const PC = { ua: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64)', size: [1280, 900] };
const SAFARI = { ua: 'Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) Version/18.0 Safari/605.1.15', size: [1280, 900] };
const release = (...names) => ({ releases: [{ tag: 'v9.9.9', assets: names.map((name) => ({ name, size: 640.5e6 })) }] });
const FILE = 'https://github.com/Shaostoul/Humanity/releases/download/v9.9.9/';

/** A release with a small first download and everything in one file (2027-01-01). */
const inTwo = (label) => ({ releases: [{ tag: 'v9.9.9', assets: [{ name: `HumanityOS-${label}.zip`, size: 141e6 }, { name: `HumanityOS-${label}-whole.zip`, size: 750e6 }] }] });

/** What the page shows on `device` with `list` as this server's releases (null: it will not load). */
async function shown(device, list) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  if (last) await browser.cdp('Target.closeTarget', { targetId: last });
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  last = targetId;
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const source = `(() => {
    Object.defineProperty(navigator, 'userAgent', { get: () => ${JSON.stringify(device.ua)} }); Object.defineProperty(navigator, 'userAgentData', { get: () => undefined }); Object.defineProperty(navigator, 'maxTouchPoints', { get: () => ${device === PHONE ? 5 : 0} });
    const real = window.fetch, list = ${JSON.stringify(list)}; window.asked = [];
    window.fetch = (u, i) => { const at = new URL(u, location.href); window.asked.push(at.host + at.pathname);
      return at.pathname !== '/releases/manifest.json' ? real(u, i) : list ? Promise.resolve(new Response(JSON.stringify(list))) : Promise.reject(new Error('offline')); };
  })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  const [width, height] = device.size;
  if (width < 768) await PW.emulate(browser.cdp, sessionId, width, height);
  else await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/download` }, sessionId);
  const ready = () => !!document.querySelector('#dl-this .dl-get') && window.asked.some((a) => a.endsWith('/releases/manifest.json'));
  for (let i = 0; ; i++) {
    try { if (await PW.run(browser.cdp, sessionId, ready)) break; } catch (e) { if (i > 1200) throw e; }
    if (i > 1200) throw new Error('the page never drew this device');
    await new Promise((r) => setTimeout(r, 100));
  }
  return PW.run(browser.cdp, sessionId, async () => {
    await document.fonts.ready; await new Promise((r) => setTimeout(r, 600));
    const box = document.getElementById('dl-this'), seen = (e) => !!e && e.getClientRects().length > 0, first = box.querySelector('.dl-get'), r = first.getBoundingClientRect(), hit = document.elementFromPoint(r.left + r.width / 2, r.bottom - 4);
    return {
      name: box.querySelector('h2').textContent, buttons: [...box.querySelectorAll('.dl-get')].filter(seen).map((b) => [b.textContent.trim(), b.href]), size: (box.querySelector('.dl-size') || {}).textContent || '',
      said: [...box.querySelectorAll('.dl-size')].filter(seen).map((p) => p.textContent.trim()), whole: (box.querySelector('.dl-whole') || {}).href || null,
      steps: [...box.querySelectorAll('li')].filter(seen).length, phone: [...document.querySelectorAll('[data-when="there"]')].filter(seen).length, none: [...document.querySelectorAll('[data-when="none"]')].filter(seen).length,
      apk: document.querySelector('#card-android .dl-get[data-when="there"]').href, intel: document.querySelector('#card-macos-intel .dl-get').href, asked: window.asked.filter((a) => !a.startsWith(location.host)),
      first: ((w, g) => w.top >= box.getBoundingClientRect().bottom && w.bottom <= g.top)(document.getElementById('dl-first').getBoundingClientRect(), document.getElementById('dl-cards').getBoundingClientRect()),
      bold: [...document.querySelectorAll('#page-app *')].filter((e) => seen(e) && Number(getComputedStyle(e).fontWeight) > 400).length, bottom: r.bottom, tall: r.height, hit: !!hit && first.contains(hit), wide: document.documentElement.scrollWidth,
    };
  });
}

test('a small first download says what comes after it, and everything in one file is the second choice', { skip }, async () => {
  const d = await shown(PC, inTwo('windows-x64'));
  assert.deepEqual(d.buttons, [['Download for Windows', FILE + 'HumanityOS-windows-x64.zip']], 'the small one is the button');
  assert.match(d.said[0], /^141 MB/);
  assert.match(d.said[1], /609 MB/, 'how much comes after it: ' + d.said[1]);
  assert.match(d.said[2], /750 MB/);
  assert.equal(d.whole, FILE + 'HumanityOS-windows-x64-whole.zip');
  assert.equal(d.bold, 0);
  const old = await shown(PC, release('HumanityOS-windows-x64.zip'));
  assert.deepEqual([old.said.length, old.whole], [1, null], 'a release with one file says nothing of a second');
});

test("a computer's own file is the big button, with its size and its steps; the phone app is not there", { skip }, async () => {
  const d = await shown(PC, release('HumanityOS-windows-x64.zip', 'HumanityOS-windows-x64.exe', 'HumanityOS-android-arm64-test-signed.apk'));
  assert.deepEqual([d.name, d.buttons], ['Windows', [['Download for Windows', FILE + 'HumanityOS-windows-x64.zip']]]);
  assert.equal(d.size, '641 MB · version 9.9.9 · from GitHub');
  assert.equal(d.steps, 3, 'the steps are open');
  assert.equal(d.phone, 0, 'a test-signed phone app does not count');
  assert.ok(d.none >= 3 && !d.bold, JSON.stringify(d));
  assert.deepEqual(d.asked, [], 'only this server is asked (BUG-281)');
});

test('a Mac that will not say its chip is offered both; with no list, from the newest release', { skip }, async () => {
  const d = await shown(SAFARI, null), at = 'https://github.com/Shaostoul/Humanity/releases/latest/download/';
  assert.deepEqual(d.buttons, [['Download for Mac with an Apple chip', at + 'HumanityOS-macos-arm64.zip'], ['My Mac has an Intel chip', at + 'HumanityOS-macos-x64.zip']]);
  assert.equal(d.intel, at + 'HumanityOS-macos-x64.zip', "the card's own button is untouched");
  assert.equal(d.steps, 3);
});

// Seen red 2026-12-31 on the page before it: "Use the website", and that no release carried the phone app (issue 232).
test('a server with no list does not say the phone app is missing: its button goes to the newest release', { skip }, async () => {
  const d = await shown(PHONE, null);
  assert.deepEqual(d.buttons, [['Download the phone app', 'https://github.com/Shaostoul/Humanity/releases/latest/download/HumanityOS-android-arm64.apk']]);
  assert.ok(d.phone >= 5 && d.none === 0, 'its card and its install steps show: ' + d.phone + ', ' + d.none);
});

test('on an Android phone the big button is the phone app, in reach without scrolling', { skip }, async () => {
  const d = await shown(PHONE, release('HumanityOS-windows-x64.zip', 'HumanityOS-android-arm64.apk'));
  assert.deepEqual(d.buttons, [['Download the phone app', FILE + 'HumanityOS-android-arm64.apk']]);
  assert.equal(d.apk, FILE + 'HumanityOS-android-arm64.apk');
  assert.ok(d.phone >= 5 && d.none === 0, 'its card and its install steps show: ' + d.phone + ', ' + d.none);
  assert.ok(d.hit && d.bottom < 667 && d.tall >= 44 && d.wide <= 375, JSON.stringify(d));
  assert.ok(d.first, "what the desktop app does, and what not yet, stands over the computers' cards");
});
