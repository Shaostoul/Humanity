// The start page, /start (the front page until 2026-12-28), looks like the app's title screen (2026-12-22, docs/design/web-native-parity.md, rung 4).
//
// Run: node --test scripts/tests/front-door-look-web.test.js
//
// What it proves, in a headless browser (it skips, saying so, where there is none; CI has one):
//  1. The app's title screen (src/gui/pages/title.rs draw_hub) in its order and sizes: the name in the title
//     size and the accent, the mission under it, the facts small, then the search. Nothing on the page is bold, and its cards, buttons and
//     boxes are the shared widgets.
//  2. "What brought you here?" shows every goal at once, right under the search and over the menu, in the menu's
//     columns, and a goal its answer. On a phone the choices are short but a finger's height each, and pressing
//     one brings its answer into sight (2026-12-22, the operator: "Yeah, let's try that").
//     The eight buttons under them have a heading of their own and more room over it (2026-12-22).
//  3. A phone holds the page and the welcome step, whose name box does not cover its own Join button.
//  4. A tile's hint is titled by the tile's name, not its two lines run together.
//  5. The address united-humanity.us/start#start stops at the question, loaded fresh or typed with the page already open.
//     Its old one, /#start, and the welcome step's, /?welcome=1, still arrive, since the front page sends them on (shell.js).
//
// Seen red 2026-12-22 on the front door before it (HOS_WEB_DIR): 1 "the name comes first", 3 "the hint covers Join",
// 4 "Grow foodOn a balcony or a doorstep", 5 (BUG-668) "typed with the page open: the question is open". And on the
// front door with a button in front of the question: 2 "the choices show at once"; and before the buttons had their
// heading: 2 '"words":null ... "over":18'.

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
const destinations = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'front_door', 'destinations.json'), 'utf8')).destinations;
const word = (k) => k.split('.').reduce((o, p) => o[p], en);

let server = null, browser = null, last = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page at `at` in a window `width` x `height`, its menu drawn. Returns run(fn, arg) in the page. */
async function open(width, height, at = '/start') {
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
    try { if (await PW.run(browser.cdp, sessionId, () => !!document.querySelector('.fd-goal') && !!document.querySelector('#fd-menu .fd-tile') && !!document.getElementById('hos-rich-tooltip'))) break; } catch (e) { if (i > 1200) throw e; }
    if (i > 1200) throw new Error('the front door never drew');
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
      name: at('.fd-brand'), mission: at('.fd-mission'), what: at('.fd-what'), facts: at('.fd-facts'), search: at('#fd-q'), h2: at('.fd-head h2'),
      sizes: { title: px('--text-3xl'), body: px('--text-base'), small: px('--text-sm'), heading: px('--text-xl') }, inks: { accent: ink('--accent'), second: ink('--text-secondary'), muted: ink('--text-muted') },
      bold: [...document.querySelectorAll('main.fd *')].filter((e) => e.offsetWidth && parseInt(getComputedStyle(e).fontWeight, 10) > 400 && [...e.childNodes].some((n) => n.nodeType === 3 && n.data.trim())).map((e) => e.className),
      cards: [...document.querySelectorAll('.fd-tile')].every((e) => e.matches('.hos-card.clickable')), box: document.getElementById('fd-q').matches('.hos-text'),
      plain: [...document.querySelectorAll('main.fd button, .fd-welcome button')].filter((e) => !e.matches('.hos-button, .hos-card')).length,
    };
    probe.remove();
    return out;
  });
  assert.ok(d.name.top < d.mission.top && d.mission.top < d.what.top && d.what.top < d.facts.top && d.facts.top < d.search.top, 'the name comes first: ' + JSON.stringify(d));
  assert.deepEqual([d.name.size, d.mission.size, d.what.size, d.facts.size, d.h2.size], [d.sizes.title, d.sizes.body, d.sizes.body, d.sizes.small, d.sizes.heading]);
  assert.deepEqual([d.name.ink, d.mission.ink, d.facts.ink], [d.inks.accent, d.inks.second, d.inks.muted]);
  assert.deepEqual(d.bold, [], 'nothing bold');
  assert.ok(d.cards && d.box, 'the shared card and text box');
  assert.equal(d.plain, 0, 'every button is the shared one or a card');
});

test('the question shows its choices at once, under the search, and a goal its answer; a tile\'s hint has its name', { skip }, async () => {
  const d = await (await open(1280, 900))(async () => {
    const at = (s) => document.querySelector(s).getBoundingClientRect();
    const names = [...document.querySelectorAll('.fd-goal .fd-tile-name')].map((e) => e.textContent), order = at('#fd-q').bottom <= at('#start').top && at('#start').bottom <= at('#fd-menu').top;
    const seen = [...document.querySelectorAll('.fd-goal')].filter((e) => e.getClientRects().length).length, edges = [at('.fd-goal').left, at('.fd-goal').right, at('#fd-menu .fd-tile').left, at('#fd-menu .fd-tile').right];
    const tile = document.querySelector('.fd-goal');
    tile.dispatchEvent(new PointerEvent('pointermove', { bubbles: true, pointerType: 'mouse' }));
    tile.dispatchEvent(new MouseEvent('mouseover', { bubbles: true, clientX: 200, clientY: 500 }));
    const tip = document.getElementById('hos-rich-tooltip').firstElementChild.textContent.trim();
    const sick = [...document.querySelectorAll('.fd-goal')].find((b) => b.dataset.goal === 'care');
    sick.click();
    const answer = document.getElementById('fd-answer');
    return { names, order, seen, edges, tip, chosen: document.querySelectorAll('.fd-goal[aria-pressed="true"]').length, shown: answer.getClientRects().length > 0, open: !!answer.querySelector('a.hos-button.primary') };
  });
  assert.deepEqual(d.names, goals.map((g) => word(g.name)));
  assert.equal(d.seen, goals.length, 'the choices show at once');
  assert.ok(d.order, 'under the search, over the menu');
  assert.deepEqual(d.edges.slice(0, 2), d.edges.slice(2), 'in the menu\'s columns');
  assert.equal(d.tip, word(goals[0].name), 'the hint is titled by the name');
  assert.ok(d.shown && d.open && d.chosen === 1, JSON.stringify(d));
});

test('the eight buttons have a heading of their own, and stand further from the choices than the choices from each other', { skip }, async () => {
  for (const [w, tall] of [[1280, 900], [375, 812]]) {
    const d = await (await open(w, tall))(async () => {
      await document.fonts.ready;
      const at = (s) => document.querySelector(s).getBoundingClientRect(), all = [...document.querySelectorAll('.fd-goal')];
      const h = document.getElementById('fd-menu-h'), nav = document.getElementById('fd-menu').closest('nav');
      const row = all.find((e) => e.getBoundingClientRect().top > all[0].getBoundingClientRect().top).getBoundingClientRect().top - all[0].getBoundingClientRect().bottom;
      return { words: h && h.textContent, size: h && getComputedStyle(h).fontSize, like: getComputedStyle(document.getElementById('fd-start-h')).fontSize, named: nav.getAttribute('aria-labelledby'), tiles: nav.querySelectorAll('.fd-tile').length,
        over: h ? h.getBoundingClientRect().top - at('#fd-goals').bottom : at('#fd-menu').top - at('#fd-goals').bottom, under: h ? at('#fd-menu').top - h.getBoundingClientRect().bottom : 0, row };
    });
    assert.equal(d.words, word('front_door.menu_title'), w + ': ' + JSON.stringify(d));
    assert.ok(d.size === d.like && d.named === 'fd-menu-h' && d.tiles === destinations.length, w + ': ' + JSON.stringify(d));
    assert.ok(d.over > d.under * 2 && d.over > d.row * 2, w + ': ' + JSON.stringify(d));
  }
});

test('on a phone the choices are short, a finger\'s height each, and a press shows its answer', { skip }, async () => {
  const run = await open(375, 812);
  await run(() => localStorage.clear());
  const d = await run(async () => {
    await document.fonts.ready;
    const goals = [...document.querySelectorAll('.fd-goal')], all = document.getElementById('fd-goals').getBoundingClientRect();
    const before = { tall: Math.round(all.height), least: Math.min(...goals.map((e) => Math.round(e.getBoundingClientRect().height))), across: goals.filter((e) => e.getBoundingClientRect().top === goals[0].getBoundingClientRect().top).length, wide: document.documentElement.scrollWidth };
    goals[0].click();
    await new Promise((r) => setTimeout(r, 1200)); // the smooth scroll
    const button = document.querySelector('#fd-answer .fd-open').getBoundingClientRect();
    return Object.assign(before, { shown: document.elementFromPoint(button.left + 12, button.bottom - 4)?.closest('.fd-open') !== null && button.top > 0 && button.bottom < innerHeight, welcomed: !document.getElementById('fd-back').hidden });
  });
  assert.ok(d.tall <= 230, 'the seven choices take 212 px (446 in one column with their lines): ' + d.tall);
  assert.ok(d.least >= 44 && d.across === 2 && d.wide <= 375, JSON.stringify(d));
  assert.ok(d.shown, 'the answer is in sight after the press: ' + JSON.stringify(d));
  assert.ok(!d.welcomed, 'a fresh choice is not welcomed back');
});

// The welcome step's old address is the next test's own. Seen red 2026-12-28 without shell.js's toStartPage: "the front door never drew".
test('the address /#start stops at the question, its heading clear of the menu', { skip }, async () => {
  const look = async () => {
    await new Promise((r) => setTimeout(r, 1200)); // the smooth scroll
    const sec = document.getElementById('start'), nav = document.querySelector('.hub-nav').getBoundingClientRect(), h = document.getElementById('fd-start-h').getBoundingClientRect();
    return { clear: h.top >= nav.bottom && h.bottom <= innerHeight, goals: sec.querySelectorAll('.fd-goal').length, ring: getComputedStyle(sec).outlineStyle };
  };
  for (const [w, tall] of [[1280, 900], [412, 915]]) {
    await (await open(w, tall))(() => localStorage.clear()); // a goal another test chose would show its answer
    const fresh = await (await open(w, tall, '/#start'))(look);
    assert.ok(fresh.clear && fresh.goals === goals.length, w + ' loaded fresh: ' + JSON.stringify(fresh));
    assert.equal(fresh.ring, 'none', w + ': no focus ring round the whole question');
    const run = await open(w, tall);
    assert.equal(await run(() => scrollY), 0, w + ': the page opens at its top');
    await run(() => { location.hash = '#start'; });
    const typed = await run(look);
    assert.ok(typed.clear, w + ' typed with the page open: ' + JSON.stringify(typed));
    assert.equal(await run(() => location.pathname), '/start');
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
