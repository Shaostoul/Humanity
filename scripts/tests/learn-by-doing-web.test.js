// The learn-by-doing guides on the website (2026-12-22): Tasks' suggested cards, for someone with no account
// too. They were on a page of their own, Onboarding, until it was folded in (docs/design/web-native-parity.md).
//
// Run: node --test scripts/tests/learn-by-doing-web.test.js
//
// What it proves:
//  1. Every guide in data/onboarding/quests.json says what it is for, and a step's how-to is a written one.
//  2. Nothing on the website still goes to the Onboarding page.
//  3. With no identity in the browser Tasks says My tasks need one, and shows every guide under it: a tick
//     stays after a reload, a step opens with where to do it, and nothing offers to add it to My tasks.
//  4. A phone holds them, each step and its box big enough for a finger.
//
// 3 and 4 run the page in a headless browser and skip, saying so, where there is none. CI has one.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const { chains } = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'onboarding', 'quests.json'), 'utf8'));

test('every guide says what it is for, and its how-tos are written', () => {
  assert.ok(chains.length >= 6, 'the shipped guides');
  const written = new Set();
  const walk = (dir) => { for (const e of fs.readdirSync(dir, { withFileTypes: true })) { if (e.isDirectory()) walk(path.join(dir, e.name)); else written.add(e.name.replace(/\.[a-z]+$/, '')); } };
  walk(path.join(ROOT, 'data', 'how_to'));
  let linked = 0;
  for (const c of chains) {
    assert.ok(c.purpose, c.id + ' has a purpose');
    for (const s of c.steps) if (s.how_to) { assert.ok(written.has(s.how_to), c.id + ':' + s.id + ' names a written how-to: ' + s.how_to); linked++; }
  }
  assert.ok(linked >= 2, 'the shipped guides link their how-tos');
});

// Seen red 2026-12-22 on the website before it: "web/pages/index-app.js goes to the Onboarding page".
test('nothing on the website goes to the Onboarding page', () => {
  const web = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
  const walk = (dir) => {
    for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
      const p = path.join(dir, e.name);
      if (e.isDirectory()) { if (e.name !== 'vendor') walk(p); continue; }
      if (/\.(html|js|xml)$/.test(e.name)) assert.doesNotMatch(fs.readFileSync(p, 'utf8'), /["'(>.a-z]\/onboarding["'#<?]/, path.relative(web, p) + ' goes to the Onboarding page');
    }
  };
  walk(web);
});

let server = null, browser = null, last = null;
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** Tasks in a window `width` x `height` with no identity in the browser. Returns run(fn, arg) in the page. */
async function open(width, height) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  if (last) await browser.cdp('Target.closeTarget', { targetId: last });
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  last = targetId;
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  if (width < 768) await PW.emulate(browser.cdp, sessionId, width, height);
  else await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/tasks` }, sessionId);
  for (let i = 0; ; i++) {
    try { if (await PW.run(browser.cdp, sessionId, () => !!document.querySelector('#mine-start .card-suggested'))) break; } catch (e) { if (i > 1200) throw e; }
    if (i > 1200) throw new Error('the guides never came');
    await new Promise((r) => setTimeout(r, 100));
  }
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

test('someone with no account gets every guide on Tasks, and a tick stays', { skip }, async () => {
  const first = await (await open(1280, 900))(async () => {
    await document.fonts.ready;
    const seen = (e) => !!e && e.getClientRects().length > 0, box = document.getElementById('mine-start');
    const step = box.querySelector('.sg-step-title'); step.click();
    const out = {
      locked: seen(document.getElementById('mine-locked')), says: box.querySelector('p').textContent, titles: [...box.querySelectorAll('.sg-title')].map((e) => e.textContent),
      add: box.querySelectorAll('[data-add]').length, go: [...box.querySelectorAll('.sg-acts a')].map((a) => a.getAttribute('href')), columns: [...document.querySelectorAll('.kanban')].filter(seen).length,
      under: box.getBoundingClientRect().top >= document.getElementById('mine-locked').getBoundingClientRect().bottom, wide: document.documentElement.scrollWidth,
    };
    box.querySelector('[data-tick]').click();
    return out;
  });
  assert.ok(first.locked && first.under && first.says, 'the words that say why come first: ' + JSON.stringify(first));
  assert.deepEqual(first.titles, chains.map((c) => c.title));
  assert.equal(first.add, 0, 'nothing to add them to');
  assert.deepEqual(first.go, [chains[0].steps[0].link], 'the open step says where to do it');
  assert.equal(first.columns, 0, 'the columns wait for My tasks');
  assert.ok(first.wide <= 1280);
  const again = await (await open(1280, 900))(() => ({ count: document.querySelector('#mine-start .sg-count').textContent, tick: document.querySelector('#mine-start [data-tick]').checked }));
  assert.ok(again.tick && again.count.startsWith('1 '), 'after a reload: ' + JSON.stringify(again));
});

test('a phone holds the guides, and a finger the steps', { skip }, async () => {
  const d = await (await open(375, 667))(async () => {
    await document.fonts.ready; await new Promise((r) => setTimeout(r, 400));
    const size = (e) => { const r = e.getBoundingClientRect(); return Math.round(r.height); };
    return { wide: document.documentElement.scrollWidth, least: Math.min(...[...document.querySelectorAll('#mine-start .sg-step-title')].map(size)), cards: new Set([...document.querySelectorAll('#mine-start .card-suggested')].map((e) => Math.round(e.getBoundingClientRect().left))).size };
  });
  assert.ok(d.wide <= 375 && d.cards === 1 && d.least >= 44, JSON.stringify(d));
});
