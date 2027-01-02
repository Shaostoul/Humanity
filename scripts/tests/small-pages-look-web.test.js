// The website's small pages look like the app's (2026-12-22, docs/design/web-native-parity.md, rung 4): the
// add and join pages and the front page someone new lands on, Privacy, and the page for an address that is not here. And a
// document is drawn one way everywhere, by /shared/document.css, after the app's widgets/markdown.rs.
//
// Run: node --test scripts/tests/small-pages-look-web.test.js
//
// What it proves:
//  1. Each page is on the shared widgets, with nothing bold and every link and button hinted.
//  2. A document's look is document.css's alone: the Library, Files and Privacy load it and none has its own.
//  3. /accord opens the Library at the Humanity Accord, and /accord#human-needs at that document.
//  4. On the smallest common phone the way in shows without scrolling, clear of the notice at the bottom:
//     Add's and the front page's button (through /hi, the printed cards' address), and Join's website chat.
//  5. On the screen Privacy's own section reads as the document under it: the same sizes and colours.
//
// 3 to 5 run the pages in a headless browser and skip, saying so, where there is none. CI has one.
// HOS_WEB_DIR points 1 and 2 at another copy of web/ (used to see them red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const read = (...p) => fs.readFileSync(path.join(WEB, ...p), 'utf8').replace(/\r\n/g, '\n');

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "add: nothing bold".
test('each small page is on the shared widgets, with nothing bold', () => {
  for (const p of ['add', 'join', 'index', 'privacy', '404']) {
    const html = read('pages', p + '.html').replace(/<!--[\s\S]*?-->/g, '');
    assert.doesNotMatch(html, /font-weight:\s*(500|600|700|800|900|bold)|<strong|<b[ >]/, p + ': nothing bold');
    assert.match(html, /<main [^>]*id="page-app"/, p + ': the page part');
    for (const m of html.matchAll(/<(a|button|input)\b[^>]*>/g)) assert.match(m[0], /data-i18n-tip=/, p + ' hints: ' + m[0].slice(0, 90));
    for (const m of html.matchAll(/<(button|input)\b[^>]*>/g)) assert.match(m[0], /class="hos-(button|text)\b/, p + ': ' + m[0].slice(0, 90));
  }
});

// 2026-12-28: the front page introduces everything, so every place to follow HumanityOS is on it, at the
// address data/devlog/follow.json has (the Devlog's list; its feed is for a feed reader, and GitHub here is the project's home).
test('the front page has every place to follow HumanityOS, and its pictures are there', () => {
  const html = read('pages', 'index.html');
  const links = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'devlog', 'follow.json'), 'utf8')).links;
  for (const l of links) {
    if (l.id !== 'rss') assert.ok(html.includes('href="' + l.url.replace(/\/releases$/, '') + '"'), l.id + ' is on the front page: ' + l.url);
  }
  // And the Devlog's own guide names each of them (issue 216: it said four when the page had five).
  const en = JSON.parse(read('..', 'data', 'i18n', 'en.json'));
  const guide = JSON.stringify(JSON.parse(read('..', 'data', 'help', 'topics.json')).topics.devlog);
  for (const l of links) assert.ok(guide.includes(l.label.split('.').reduce((o, k) => o[k], en)), 'the Devlog guide names ' + l.id);
  const pictures = [...html.matchAll(/<img src="\/shared\/(hi\/[^"]+)"[^>]*alt="[^"]+"[^>]*data-i18n-alt=/g)].map((m) => m[1]);
  assert.equal(pictures.length, 2, 'both halves have a picture, said in words too');
  for (const p of pictures) assert.ok(fs.statSync(path.join(WEB, 'shared', p)).size < 220 * 1024, p + ' is small enough for a phone away from home');
});

// 2026-12-28, on a phone at 1.6 Mbit/s: the words in 1.4 s, where they took 6.3 s behind the scripts (the word lists alone are
// 560 KB). Seen red that day on the /hi page as it was: "the words come before the scripts".
test('the front page shows its words before any script, keeps the pictures\' places, and has its two quiet links', () => {
  const html = read('pages', 'index.html').replace(/<!--[\s\S]*?-->/g, ''), body = html.slice(html.indexOf('<body>'));
  assert.ok(body.indexOf('</main>') < body.indexOf('<script'), 'the words come before the scripts');
  assert.ok(html.indexOf('</main>') < html.indexOf('src="/shared/words/en/index.js"'), 'the list of words (for the menu, and for another language) comes after the words');
  const pictures = [...html.matchAll(/<img [^>]*>/g)].map((m) => m[0]);
  for (const p of pictures) assert.match(p, /width="\d+" height="\d+"/, p.slice(0, 60));
  assert.match(pictures[1], /loading="lazy"/, 'the second picture comes late');
  assert.ok(html.indexOf('hi_page.tomato"') < html.indexOf('href="/start"') && html.indexOf('href="/start"') < html.indexOf('<img'), 'the way to the search, under the tomato');
  assert.match(html, /<a href="\/privacy"/, 'the privacy page in plain sight (docs/design/privacy-notice.md)');
});

// Seen red 2026-12-22 on the website before it (HOS_WEB_DIR): "no such file ... document.css".
test("a document's look is document.css's alone", () => {
  assert.match(read('shared', 'document.css'), /\.md-viewer \{[^}]*font-size:var\(--text-sm\)/, "a document's text: the small size");
  for (const p of ['library', 'files', 'privacy']) assert.ok(read('pages', p + '.html').includes('href="/shared/document.css"'), p + ' loads it');
  for (const dir of ['pages', 'shared']) {
    for (const f of fs.readdirSync(path.join(WEB, dir)).filter((n) => /\.(html|css)$/.test(n) && n !== 'document.css')) {
      assert.doesNotMatch(read(dir, f), /\.md-viewer (h[1-6]|p|li|a|code|pre|strong|blockquote|table)\b[^{]*\{[^}]*(font-size|color|background)/, f + ' draws a document its own way');
    }
  }
});

let server = null, browser = null, last = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** `url` in a window `width` x `height`, once `ready` is there. Returns run(fn, arg) in the page. */
async function open(url, width, height, ready) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  if (last) await browser.cdp('Target.closeTarget', { targetId: last });
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  last = targetId;
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const own = { '/api/server-operator': JSON.parse(fs.readFileSync(path.join(ROOT, 'scripts', 'lib', 'phone-api', 'server-operator-filled.json'), 'utf8')) };
  const source = `(() => { const real = window.fetch, own = ${JSON.stringify(own)}; window.fetch = (u, i) => { const p = new URL(u, location.href).pathname; return own[p] ? Promise.resolve(new Response(JSON.stringify(own[p]), { status: 200, headers: { 'content-type': 'application/json' } })) : real(u, i); }; })()`;
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source }, sessionId);
  if (width < 768) await PW.emulate(browser.cdp, sessionId, width, height);
  else await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${url}` }, sessionId);
  // The page may still be the address that hands over (accord), so asked again until it is the one meant.
  for (let i = 0; ; i++) {
    try { if (await PW.run(browser.cdp, sessionId, (sel) => !!document.querySelector(sel), ready)) break; } catch (e) { if (i > 1200) throw e; }
    if (i > 1200) throw new Error(url + ': never came: ' + ready);
    await new Promise((r) => setTimeout(r, 100));
  }
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

test("the Accord's address opens the Library at the Accord, or at the document it names", { skip }, async () => {
  for (const [from, to, title] of [['/accord', '#humanity-accord', 'The Humanity Accord'], ['/accord#human-needs', '#human-needs', 'Human Needs']]) {
    const at = await (await open(from, 1280, 900, '.md-viewer h1'))(() => ({ path: location.pathname, hash: location.hash, title: document.querySelector('.md-viewer h1').textContent, shelf: document.querySelector('.lib-doc.active').textContent.trim() }));
    assert.deepEqual([at.path, at.hash], ['/library', to], from);
    assert.ok(at.title.includes(title) && at.shelf.length, from + ' shows ' + at.title);
  }
});

test('the way in shows without scrolling on the smallest common phone', { skip }, async () => {
  for (const [url, button] of [['/add#2gbQypG7iyWWdpwEJyFu7e', '#add-app'], ['/hi', '#page-app .hos-button.primary'], ['/join?name=San%20Isidro', '#join-web-chat']]) {
    const d = await (await open(url, 375, 667, button))(async (sel) => {
      await document.fonts.ready; await new Promise((r) => setTimeout(r, 600));
      const r = document.querySelector(sel).getBoundingClientRect(), hit = document.elementFromPoint(r.left + r.width / 2, r.bottom - 4);
      return { bottom: Math.round(r.bottom), tall: Math.round(r.height), hit: !!hit && !!hit.closest(sel), wide: document.documentElement.scrollWidth };
    }, button);
    assert.ok(d.hit && d.bottom < 667 && d.tall >= 44 && d.wide <= 375, url + ': ' + JSON.stringify(d));
  }
});

test("Privacy's own section reads as the document under it", { skip }, async () => {
  const p = await (await open('/privacy', 1280, 900, '#privacy-text h2'))(async () => {
    for (let i = 0; i < 1200 && !document.querySelector('.pp-op-fields'); i++) await new Promise((r) => setTimeout(r, 100));
    const look = (s) => { const c = getComputedStyle(document.querySelector(s)); return [c.fontSize, c.color, c.fontWeight]; };
    const card = document.querySelector('#server-operator').getBoundingClientRect(), li = document.querySelector('#server-operator li').getBoundingClientRect();
    return { own: ['h2', 'h3', 'p'].map((t) => look('#server-operator ' + t)), doc: ['h2', 'h3', 'p'].map((t) => (document.querySelector('#privacy-text ' + t) ? look('#privacy-text ' + t) : null)), inset: Math.round(li.left - card.left) };
  });
  assert.deepEqual(p.own[0], p.doc[0], 'a section title');
  if (p.doc[1]) assert.deepEqual(p.own[1], p.doc[1], 'a title under it');
  assert.deepEqual(p.own[2], p.doc[2], 'the words');
  assert.ok(p.inset > 14, 'the bullets stand inside the card: ' + p.inset);
});
