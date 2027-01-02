// Does a translation fit the website? (2026-12-25, with the Spanish; the app's half: src/gui/translation_fit_tests.rs.)
// A line in Spanish is about a quarter longer than in English. Each page of scripts/lib/phone-path.json is opened in
// English and in the other language, in a window 1280 wide with the text at 200% (Theme > Font Size, 32 px) and on a
// phone held upright, and the page is named when the translation has more faults than the English:
//   FIT     something reaches past the side of the screen;
//   CUT     words cut off at their box's edge;
//   BROKEN  a word of a button, link, heading or label that goes on in the next line.
//
// It opens a browser more than two hundred times, so it runs on GitHub; here only when asked:
//   HOS_FIT=1 node --test scripts/tests/translation-fit-web.test.js
//   HOS_FIT=settings,chat_read ...   these pages alone
'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const { findBrowser } = require(path.join(ROOT, 'scripts', 'browser-webrtc.js'));
const ASKED = process.env.HOS_FIT || '';
const skip = !findBrowser() ? 'no Chrome, Edge or Chromium installed' : (process.env.GITHUB_ACTIONS || ASKED) ? false : 'runs on GitHub; HOS_FIT=1 runs it here';

const VIEWS = [
  { name: '1280 wide, text at 200%', width: 1280, height: 720, px: 32 },
  { name: 'a phone upright', width: 412, height: 915, px: 16, phone: true },
];
const TABS = 4;

/** Run in the page: the words of a control or a heading that are broken over two lines. */
function BROKEN() {
  const out = [];
  for (const el of document.querySelectorAll('button, a[href], summary, label, h1, h2, h3, h4, [role=button], [role=tab]')) {
    if (!el.offsetWidth || getComputedStyle(el).visibility === 'hidden') continue;
    const walk = document.createTreeWalker(el, NodeFilter.SHOW_TEXT);
    while (walk.nextNode()) {
      for (const m of walk.currentNode.data.matchAll(/[\p{L}\p{M}]{4,}/gu)) {
        const r = document.createRange(); r.setStart(walk.currentNode, m.index); r.setEnd(walk.currentNode, m.index + m[0].length);
        const rects = [...r.getClientRects()].filter((c) => c.width > 1);
        if (rects.length > 1 && rects[rects.length - 1].top > rects[0].top + rects[0].height / 2) out.push('BROKEN: "' + m[0] + '" in "' + el.innerText.trim().replace(/\s+/g, ' ').slice(0, 50) + '"');
      }
    }
  }
  return [...new Set(out)];
}

/** One page in one language and one view: its faults. */
async function faults(cdp, sessionId, origin, page, view, language) {
  const run = (fn, arg) => PW.run(cdp, sessionId, fn, arg);
  if (view.phone) await PW.emulate(cdp, sessionId, view.width, view.height);
  else {
    await cdp('Emulation.setTouchEmulationEnabled', { enabled: false }, sessionId);
    await cdp('Emulation.setEmulatedMedia', { features: [] }, sessionId);
    await cdp('Emulation.setDeviceMetricsOverride', { width: view.width, height: view.height, deviceScaleFactor: 1, mobile: false }, sessionId);
  }
  await cdp('Storage.clearDataForOrigin', { origin, storageTypes: 'all' }, sessionId);
  await cdp('Page.navigate', { url: origin + '/robots.txt' }, sessionId);
  for (let i = 0; i < 2400 && !(await run(() => location.pathname === '/robots.txt' && document.readyState === 'complete').catch(() => false)); i++) await new Promise((r) => setTimeout(r, 50));
  // A first-run page after the first needs the name its first step kept.
  await run(PW.SETUP, page.setup || (page.then ? 'named' : ''));
  await run((s) => { localStorage.setItem('humanity_language', s.language); if (s.px !== 16) localStorage.setItem('humanity_settings', JSON.stringify({ sizePercent: s.px / 16 * 100 })); }, { language, px: view.px });
  await cdp('Page.navigate', { url: 'about:blank' }, sessionId);
  await cdp('Page.navigate', { url: origin + page.url }, sessionId);
  await PW.settled(cdp, sessionId);
  const spoken = await run(async (l) => { for (let i = 0; i < 1200 && !(document.documentElement.lang || '').startsWith(l); i++) await new Promise((r) => setTimeout(r, 100)); return document.documentElement.lang; }, language);
  assert.ok(spoken.startsWith(language), page.name + ' is drawn in "' + spoken + '", not in ' + language);
  assert.equal(await run(() => getComputedStyle(document.documentElement).fontSize), view.px + 'px', page.name + ' has the text size asked for');
  if (page.then) assert.equal(await run(PW.THEN, page.then), true, page.name + ' opened');
  const { faults: found } = await run(PW.MEASURE, 0);
  // Not a picture: no words move one, and the front page's slowly zoom past the side.
  return found.filter((f) => /^(FIT|CUT)/.test(f) && !/^FIT: <(img|video|canvas)>/.test(f)).concat(await run(BROKEN));
}

test('every page of the website holds in Spanish as it does in English', { skip }, async (t) => {
  const list = JSON.parse(fs.readFileSync(path.join(ROOT, 'scripts', 'lib', 'phone-path.json'), 'utf8'));
  let pages = (list.pages || list).filter((p) => !p.api);
  if (ASKED && ASKED !== '1') pages = PW.pagesOf(pages, ASKED.split(','));
  const browser = await PW.openBrowser(), servers = [], waiting = [...pages], report = [], went = [], all = {}, english = new Map();
  try {
    await Promise.all(Array.from({ length: TABS }, async () => {
      const server = await PW.serve(); servers.push(server); // an origin of its own, so a tab's kept choices are its own
      const origin = 'http://127.0.0.1:' + server.address().port;
      const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
      const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
      await browser.cdp('Page.enable', {}, sessionId);
      await browser.cdp('Runtime.enable', {}, sessionId);
      for (let page = waiting.shift(); page; page = waiting.shift()) {
        for (const view of VIEWS) {
          try {
            const en = await faults(browser.cdp, sessionId, origin, page, view, 'en');
            const es = await faults(browser.cdp, sessionId, origin, page, view, 'es');
            const count = (l) => ['FIT', 'CUT', 'BROKEN'].map((k) => l.filter((f) => f.startsWith(k)).length);
            const [a, b] = [count(en), count(es)];
            const sum = all[view.name] = all[view.name] || [[0, 0, 0], [0, 0, 0]];
            for (const f of new Set(en)) english.set(f, (english.get(f) || 0) + 1);
            a.forEach((n, i) => { sum[0][i] += n; sum[1][i] += b[i]; });
            if (b.some((n, i) => n > a[i])) report.push(page.name + ', ' + view.name + ': FIT, CUT, BROKEN ' + a + ' in English, ' + b + ' in Spanish\n    ' + es.filter((f) => !en.includes(f)).slice(0, 12).join('\n    '));
          } catch (e) { went.push(page.name + ', ' + view.name + ': ' + e.message); }
        }
      }
    }));
  } finally {
    await browser.close();
    for (const s of servers) s.close();
  }
  for (const [view, [en, es]] of Object.entries(all)) t.diagnostic(view + ', all ' + pages.length + ' pages: FIT, CUT, BROKEN ' + en + ' in English, ' + es + ' in Spanish');
  // What is wrong in English too is the layout's: said here, and not this test's to refuse.
  for (const [f, n] of [...english].sort((a, b) => b[1] - a[1]).slice(0, 12)) t.diagnostic('in English, on ' + n + ' pages: ' + f);
  assert.equal(went.length + report.length, 0, went.length + ' not drawn:\n' + went.join('\n') + '\n' + report.length + ' places:\n' + report.join('\n'));
});
