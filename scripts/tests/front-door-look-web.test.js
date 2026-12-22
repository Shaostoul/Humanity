// The front door looks like the app's title screen (2026-12-22, docs/design/web-native-parity.md, rung 4).
//
// Run: node --test scripts/tests/front-door-look-web.test.js
//
// What it proves, in a headless browser (it skips, saying so, where there is none; CI has one):
//  1. The app's title screen (src/gui/pages/title.rs draw_hub) in its order and sizes: the name in the title
//     size and the accent, the mission under it, the facts small, one button 300 wide in the heading size.
//     Nothing on the page is bold, and its cards, buttons and boxes are the shared widgets.
//  2. Start here, once pressed, shows its question right under the button with every goal, and a goal its answer.
//  3. A phone holds the page and the welcome step, whose name box does not cover its own Join button.
//  4. A tile's hint is titled by the tile's name, not its two lines run together.
//  5. The address united-humanity.us/#start opens the question, loaded fresh or typed with the page already open.
//
// Seen red 2026-12-22 on the front door before it (HOS_WEB_DIR): 1 "the name comes first", 3 "the hint covers Join",
// 4 "Grow foodOn a balcony or a doorstep", 5 (BUG-668) "typed with the page open: the question is open".

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
const en = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const goals = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'front_door', 'goals.json'), 'utf8')).goals;
const word = (k) => k.split('.').reduce((o, p) => o[p], en);

let server = null, browser = null, last = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page at `at` in a window `width` x `height`, its menu drawn. Returns run(fn, arg) in the page. */
async function open(width, height, at = '/') {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  if (last) await browser.cdp('Target.closeTarget', { targetId: last });
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  last = targetId;
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  if (width < 768) await PW.emulate(browser.cdp, sessionId, width, height);
  else await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false }, sessionId);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` }, sessionId);
  for (let i = 0; ; i++) {
    try { if (await PW.run(browser.cdp, sessionId, () => !!document.querySelector('.fd-goal') && !!document.querySelector('#fd-menu .fd-tile') && !!document.getElementById('hos-rich-tooltip'))) break; } catch (e) { if (i > 100) throw e; }
    if (i > 100) throw new Error('the front door never drew');
    await new Promise((r) => setTimeout(r, 100));
  }
  return (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
}

test('the title is the app\'s: its order, its sizes, nothing bold, the shared widgets', { skip }, async () => {
  const d = await (await open(1280, 900))(async () => {
    await document.fonts.ready;
    const probe = document.body.appendChild(document.createElement('i'));
    const px = (v) => { probe.style.fontSize = `var(${v})`; return getComputedStyle(probe).fontSize; };
    const ink = (v) => { probe.style.color = `var(${v})`; return getComputedStyle(probe).color; };
    const at = (s) => { const e = document.querySelector(s), c = getComputedStyle(e), r = e.getBoundingClientRect(); return { size: c.fontSize, ink: c.color, top: r.top, w: Math.round(r.width) }; };
    const out = {
      name: at('.fd-brand'), mission: at('.fd-mission'), what: at('.fd-what'), facts: at('.fd-facts'), start: at('.fd-start'), h2: at('.fd-head h2'),
      sizes: { title: px('--text-3xl'), body: px('--text-base'), small: px('--text-sm'), heading: px('--text-xl') }, inks: { accent: ink('--accent'), second: ink('--text-secondary'), muted: ink('--text-muted') },
      bold: [...document.querySelectorAll('main.fd *')].filter((e) => e.offsetWidth && parseInt(getComputedStyle(e).fontWeight, 10) > 400 && [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim())).map((e) => e.className),
      cards: [...document.querySelectorAll('.fd-tile')].every((e) => e.matches('.hos-card.clickable')), box: document.getElementById('fd-q').matches('.hos-text'),
      plain: [...document.querySelectorAll('main.fd button, .fd-welcome button')].filter((e) => !e.matches('.hos-button, .hos-card')).length,
    };
    probe.remove();
    return out;
  });
  assert.ok(d.name.top < d.mission.top && d.mission.top < d.what.top && d.what.top < d.facts.top && d.facts.top < d.start.top, 'the name comes first: ' + JSON.stringify(d));
  assert.deepEqual([d.name.size, d.mission.size, d.what.size, d.facts.size, d.start.size, d.h2.size], [d.sizes.title, d.sizes.body, d.sizes.body, d.sizes.small, d.sizes.heading, d.sizes.heading]);
  assert.deepEqual([d.name.ink, d.mission.ink, d.facts.ink], [d.inks.accent, d.inks.second, d.inks.muted]);
  assert.equal(d.start.w, 300, 'as wide as Enter World');
  assert.deepEqual(d.bold, [], 'nothing bold');
  assert.ok(d.cards && d.box, 'the shared card and text box');
  assert.equal(d.plain, 0, 'every button is the shared one or a card');
});

test('Start here shows its question under the button, and a goal its answer; a tile\'s hint has its name', { skip }, async () => {
  const d = await (await open(1280, 900))(async () => {
    const at = (s) => document.querySelector(s).getBoundingClientRect();
    document.getElementById('fd-start').click();
    const names = [...document.querySelectorAll('.fd-goal .fd-tile-name')].map((e) => e.textContent), order = at('#fd-start').bottom <= at('#start').top && at('#start').bottom <= at('#fd-menu').top;
    const tile = document.querySelector('.fd-goal');
    tile.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, pointerType: 'mouse' }));
    tile.dispatchEvent(new MouseEvent('mouseover', { bubbles: true, clientX: 200, clientY: 500 }));
    const tip = document.getElementById('hos-rich-tooltip').firstElementChild.textContent.trim();
    const sick = [...document.querySelectorAll('.fd-goal')].find((b) => b.dataset.goal === 'care');
    sick.click();
    const answer = document.getElementById('fd-answer');
    return { names, order, tip, chosen: document.querySelectorAll('.fd-goal[aria-pressed="true"]').length, shown: answer.getClientRects().length > 0, open: !!answer.querySelector('a.hos-button.primary') };
  });
  assert.deepEqual(d.names, goals.map((g) => word(g.name)));
  assert.ok(d.order, 'under the button, over the menu');
  assert.equal(d.tip, word(goals[0].name), 'the hint is titled by the name');
  assert.ok(d.shown && d.open && d.chosen === 1, JSON.stringify(d));
});

test('the address /#start opens the question, its heading clear of the menu', { skip }, async () => {
  const look = async () => {
    await new Promise((r) => setTimeout(r, 1200)); // the smooth scroll
    const sec = document.getElementById('start'), nav = document.querySelector('.hub-nav').getBoundingClientRect(), h = document.getElementById('fd-start-h').getBoundingClientRect();
    return { open: !sec.hidden && h.height > 0, clear: h.top >= nav.bottom && h.bottom <= innerHeight, goals: sec.querySelectorAll('.fd-goal').length, ring: getComputedStyle(sec).outlineStyle };
  };
  for (const [w, tall] of [[1280, 900], [412, 915]]) {
    await (await open(w, tall))(() => localStorage.clear()); // a goal another test chose would open it by itself
    const fresh = await (await open(w, tall, '/#start'))(look);
    assert.ok(fresh.open && fresh.clear && fresh.goals === goals.length, w + ' loaded fresh: ' + JSON.stringify(fresh));
    assert.equal(fresh.ring, 'none', w + ': no focus ring round the whole question');
    const run = await open(w, tall);
    assert.ok(!(await run(() => !document.getElementById('start').hidden)), w + ': shut until asked for');
    await run(() => { location.hash = '#start'; });
    const typed = await run(look);
    assert.ok(typed.open, w + ' typed with the page open: the question is open');
    assert.ok(typed.clear, w + ' typed with the page open: ' + JSON.stringify(typed));
  }
});

test('a phone holds the page and the welcome step, and its Join button can be seen', { skip }, async () => {
  const d = await (await open(375, 667, '/?welcome=1&return=/chat'))(async () => {
    await document.fonts.ready; await new Promise((r) => setTimeout(r, 500));
    const join = document.getElementById('fd-welcome-join'); join.scrollIntoView({ block: 'center' });
    const box = document.getElementById('fd-welcome-name'); box.blur(); box.focus({ preventScroll: true });
    const r = join.getBoundingClientRect(), tip = document.getElementById('hos-rich-tooltip');
    return { focused: document.activeElement.id, wide: document.documentElement.scrollWidth, tip: tip.style.display, join: Math.round(r.height), box: Math.round(box.getBoundingClientRect().height), search: Math.round(document.getElementById('fd-q').getBoundingClientRect().height) };
  });
  assert.equal(d.focused, 'fd-welcome-name', 'the cursor is in the name box');
  assert.notEqual(d.tip, 'block', 'the hint covers Join');
  assert.ok(d.wide <= 375 && Math.min(d.join, d.box, d.search) >= 44, JSON.stringify(d));
});
