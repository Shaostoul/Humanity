// "Find a setting" on the website's Settings page (2026-12-24, web/pages/settings-find.js), the app's own
// (src/gui/pages/settings/find.rs). The operator: "Where's the GUI scale slider?" It was there, named
// "Font Size"; it is "Size of everything" now, and found by every word people have for it.
//
// Run: node --test scripts/tests/settings-find-web.test.js   (HOS_WEB_DIR points it at another copy of web/)
//
//  1. The size is found first by each of those words, and the sections give way to what is found.
//  2. A press goes to the setting: its section open, its row in sight, ringed, and the ring goes. Enter
//     goes to the first one, Escape gives the sections back.
//  3. Every setting on the page is found by its name; a word nothing has says so.
//  4. In Chinese the Chinese words find it, and "GUI scale" still does.
//  5. Every key in data/gui/settings_find.json has words, and every section of the page has other words.
// 1 to 4 run the page in a headless browser and skip, saying so, where there is none. CI has one.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const FILE = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'gui', 'settings_find.json'), 'utf8'));
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const words = (key) => key.split('.').reduce((o, k) => o && o[k], EN);

let server = null, browser = null;
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page in a browser context of its own; returns what runs code in it. */
async function open({ width = 1280, lang = 'en' } = {}) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 800, deviceScaleFactor: 1, mobile: width < 768 }, sessionId);
  await browser.cdp('Emulation.setLocaleOverride', { locale: lang }, sessionId);
  // Somebody who did not ask for less motion: the website's scrolling glides for them (theme.css).
  await browser.cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'no-preference' }] }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/settings` }, sessionId);
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  await run(async (lang) => {
    const until = async (is) => { for (let i = 0; i < 2400 && !is(); i++) await new Promise((r) => setTimeout(r, 50)); };
    await until(() => document.readyState === 'complete' && window.i18n);
    if (lang !== 'en') await window.i18n.setLanguage(lang);
    const box = document.getElementById('settings-find');
    window.lookFor = async (typed) => {
      box.focus(); box.value = typed; box.dispatchEvent(new Event('input', { bubbles: true }));
      return window.results();
    };
    window.results = () => [...document.querySelectorAll('#settings-found .s-nav')].map((b) => b.firstChild.textContent);
    // The other words are in once a word only they have finds something.
    await until(() => { box.value = 'DPI'; box.dispatchEvent(new Event('focus')); box.dispatchEvent(new Event('input')); return window.results().length > 0; });
    await window.lookFor('');
  }, lang);
  return run;
}

const SIZE = words('settings.font_size');

// Seen red 2026-12-25, each break made in a copy of web/ (HOS_WEB_DIR): the other words left out of a setting (1,
// "scale: ", and 4); the sections left showing (1, "the sections give way to it"); no ring, a ring that stays, a row not
// brought into sight, or gliding there (2, on the phone) and an Escape that does nothing (2); nothing said when nothing is found (3); and 5
// with a setting and a section misspelt in the data file ("graphics.vsink", "[ 'wallet' ]").
test('1. the size is found first by every word people have for it', { skip }, async () => {
  const run = await open();
  for (const typed of ['scale', 'GUI scale', 'ui scale', 'font', 'text size', 'zoom', 'bigger', SIZE]) {
    const d = await run(async (typed) => ({ found: await window.lookFor(typed), sections: document.getElementById('settings-sections').offsetHeight }), typed);
    assert.equal(d.found[0], SIZE, `${typed}: ${d.found}`);
    assert.equal(d.sections, 0, 'the sections give way to it');
  }
});

test('2. a press goes to the setting and rings it, on a computer and on a phone', { skip }, async () => {
  for (const width of [1280, 390]) {
    const run = await open({ width });
    const d = await run(async () => {
      const seen = (row) => { const r = row.getBoundingClientRect(), m = document.querySelector('.s-main').getBoundingClientRect(); return r.height > 0 && r.top >= m.top - 1 && r.bottom <= Math.min(m.bottom, innerHeight) + 1; };
      const at = () => ({ section: document.querySelector('.settings-section.active').id, ringed: [...document.querySelectorAll('.s-marked')].map((r) => r.querySelector('strong, label').textContent), seen: [...document.querySelectorAll('.s-marked')].every(seen) });
      const out = {};
      await window.lookFor('high contrast');
      document.querySelector('#settings-found .s-nav').click();
      out.pressed = at();
      await window.lookFor('scale');
      const box = document.getElementById('settings-find');
      box.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }));
      out.entered = at();
      box.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));
      out.sections = document.getElementById('settings-sections').offsetHeight > 0 && box.value === '';
      await new Promise((r) => setTimeout(r, 5300));
      out.later = at().ringed;
      return out;
    });
    assert.deepEqual(d.pressed, { section: 'sec-accessibility', ringed: ['High Contrast'], seen: true }, `${width} px wide`);
    assert.deepEqual(d.entered, { section: 'sec-basics', ringed: [SIZE], seen: true }, 'Enter goes to the first; one ring at a time');
    assert.equal(d.sections, true, 'Escape gives the sections back');
    assert.deepEqual(d.later, [], 'the ring goes');
  }
});

test('3. every setting is found by its name, and a word nothing has says so', { skip }, async () => {
  const run = await open();
  const d = await run(async () => {
    const names = [...document.querySelectorAll('.settings-section .setting-row')].filter((r) => !r.closest('[hidden]')).map((r) => r.querySelector('.setting-label > strong, .setting-label > label')).filter(Boolean).map((l) => l.textContent.trim());
    const lost = [];
    for (const n of names) if (!(await window.lookFor(n)).includes(n)) lost.push(n);
    await window.lookFor('qwxz');
    return { many: names.length, lost, none: document.querySelector('#settings-found p').textContent, theme: await window.lookFor('dark mode') };
  });
  assert.ok(d.many > 40, `settings on the page: ${d.many}`);
  assert.deepEqual(d.lost, []);
  assert.equal(d.none, words('settings.find.none'));
  assert.deepEqual(d.theme, [words('nav.theme')], 'how it looks is on the Theme page');
});

test('4. in Chinese the Chinese words find it, and GUI scale still does', { skip }, async () => {
  const run = await open({ lang: 'zh' });
  for (const typed of ['缩放', '字号', 'GUI scale']) assert.equal((await run((typed) => window.lookFor(typed), typed))[0], '整体大小', typed);
});

test('5. the data file names real words and every section', () => {
  const page = fs.readFileSync(path.join(WEB, 'pages', 'settings.html'), 'utf8');
  for (const [name, other] of Object.entries(FILE.settings)) assert.ok(words(name) && words(other), `${name}: ${other}`);
  for (const [id, other] of Object.entries(FILE.sections)) assert.ok(words(other), `${id}: ${other}`);
  assert.ok(words(FILE.theme_page));
  const listed = [...page.matchAll(/class="s-nav[^"]*" data-sec="([a-z-]+)"/g)].map((m) => m[1]);
  assert.ok(listed.length > 10, `the sections: ${listed}`);
  assert.deepEqual(listed.filter((id) => !FILE.sections[id]), []);
});
