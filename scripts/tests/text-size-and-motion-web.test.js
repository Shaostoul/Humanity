// A text size chosen on the website's Theme page, and a device set to reduce motion (2026-12-23; docs/BUGS.md, "a text
// size chosen on the website was gone at the next page" and "a device set to reduce motion was not followed by the
// website"). In a real browser: the size holds on the page itself and on the next one, a browser's own larger text is
// kept while nobody chose a size, and one attribute on <html> says whether things may move: the person's choice, or the
// device's own setting while none is made.
// Seen red 2026-12-23 on the tree before: 16px for 22, "100%" written over the browser's own, [false, false] for
// [true, true], ten files that asked the device themselves, seven pages that did not load settings.js.
'use strict';
const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = path.join(ROOT, 'web');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const skip = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser() ? false : 'no browser found here';

let server = null, browser = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** A browser nobody has used yet, on `where`; `still`: its device is set to reduce motion. */
async function open(where, { still = false } = {}) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  await browser.cdp('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: still ? 'reduce' : 'no-preference' }] }, sessionId);
  const run = (fn, ...args) => PW.run(browser.cdp, sessionId, fn, ...args);
  run.goTo = async (at) => {
    await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` }, sessionId);
    await run(async () => { for (let i = 0; i < 4800 && !(document.readyState === 'complete' && window.a11y && !document.querySelector('#theme-app:not([data-made])')); i++) await new Promise((r) => setTimeout(r, 25)); await new Promise((r) => setTimeout(r, 150)); });
  };
  await run.goTo(where);
  return run;
}
const size = () => getComputedStyle(document.documentElement).fontSize;
const still = () => document.documentElement.hasAttribute('data-reduced-motion');

test('a text size chosen on the Theme page holds on the page and on the next one', { skip }, async () => {
  const run = await open('/theme#text');
  assert.equal(await run(size), '16px', 'as the browser has it');
  const chosen = await run(() => { const e = document.getElementById('look-sizePercent'); e.value = 140; e.dispatchEvent(new Event('input', { bubbles: true })); return getComputedStyle(document.documentElement).fontSize; });
  assert.equal(chosen, '22.4px', 'at once');
  await run.goTo('/tasks');
  assert.equal(await run(size), '22.4px', 'on another page');
  await run.goTo('/theme#text');
  assert.deepEqual([await run(size), await run(() => document.getElementById('look-sizePercent').value)], ['22.4px', '140'], 'and back here');
  await run(() => { const e = document.getElementById('look-sizePercent'); e.value = 100; e.dispatchEvent(new Event('input', { bubbles: true })); });
  await run.goTo('/tasks');
  assert.equal(await run(() => document.documentElement.style.fontSize), '', "back at 100% nothing is written over the browser's own size");
});

// Seven pages with the menu, Settings among them, did not load the script that puts the choices on a page.
test('every page with the menu shows the look a person chose', () => {
  const without = [];
  (function walk(dir) {
    for (const e of fs.readdirSync(path.join(WEB, dir), { withFileTypes: true })) {
      if (e.isDirectory()) { walk(dir + e.name + '/'); continue; }
      const text = e.name.endsWith('.html') ? fs.readFileSync(path.join(WEB, dir, e.name), 'utf8') : '';
      const at = (name) => text.search(new RegExp('<script src="?/shared/' + name + '\\.js'));
      if (at('shell') >= 0 && !(at('shell') < at('settings') && at('defaults') >= 0 && at('defaults') < at('settings'))) without.push(dir + e.name);
    }
  })('');
  assert.deepEqual(without, []);
});

test('a browser set to larger text keeps it while nobody chose a size here', { skip }, async () => {
  const run = await open('/tasks');
  assert.equal(await run(() => document.documentElement.style.fontSize), '');
});

test('a device set to reduce motion is followed until the person chooses', { skip }, async () => {
  const run = await open('/settings', { still: true });
  const read = () => [document.documentElement.hasAttribute('data-reduced-motion'), document.getElementById('pref-reduce-motion').checked];
  assert.deepEqual(await run(read), [true, true], 'as the device says');
  // Another choice on the same card says nothing about this one.
  await run(() => document.getElementById('pref-high-contrast').click());
  assert.equal(await run(() => localStorage.getItem('a11y_reduced_motion')), null, 'high contrast alone was chosen');
  await run(() => document.getElementById('pref-reduce-motion').click());
  assert.equal(await run(still), false, 'the person says otherwise');
  await run.goTo('/tasks');
  assert.equal(await run(still), false, 'and that holds on another page');
  await run.goTo('/settings');
  assert.deepEqual(await run(read), [false, false], 'and back here');
});

test('a device that is not set to reduce motion moves, until the person chooses', { skip }, async () => {
  const run = await open('/tasks');
  assert.equal(await run(still), false);
  await run(() => window.a11y.setReducedMotion(true));
  await run.goTo('/library');
  assert.equal(await run(still), true);
});

// A person who chose to see things move found some of them still, on a device set otherwise.
test('one attribute says what may move: no page asks the device itself', () => {
  const asks = [];
  (function walk(dir) {
    for (const e of fs.readdirSync(path.join(WEB, dir), { withFileTypes: true })) {
      const at = dir + e.name;
      if (e.isDirectory()) walk(at + '/');
      else if (/\.(html|js|css)$/.test(e.name) && /prefers-reduced-motion/.test(fs.readFileSync(path.join(WEB, at), 'utf8'))) asks.push(at);
    }
  })('');
  // The home's technical page has no menu and no settings: the device is all it can go by.
  assert.deepEqual(asks.sort(), ['home/technical.html', 'shared/accessibility.js', 'shared/shell.js']);
});
