// The Roadmap as a path to fly along, on the website (2026-12-25, docs/design/roadmap-flight.md): its numbers
// against the app's, and the page itself in a headless browser.
//
// scripts/tests/fixtures/roadmap-path.json holds the answers both give: src/gui/pages/roadmap_tests.rs reads the
// same file. `node scripts/tests/roadmap-path-web.test.js --write` writes it from the website's numbers after a
// change to both; the app's test then says whether they still agree.
//
// Run: node --test scripts/tests/roadmap-path-web.test.js   (in `just rig-tests`)
// 3 to 6 skip, saying so, where there is no browser. CI has one. HOS_WEB_DIR points the numbers at another copy.
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const F = require(path.join(WEB, 'shared', 'roadmap-flight.js'));
const FIXTURE = path.join(__dirname, 'fixtures', 'roadmap-path.json');
const json = (...p) => JSON.parse(fs.readFileSync(path.join(ROOT, 'data', ...p), 'utf8'));
const MAP = json('roadmap.json'), WORDS = json('i18n', 'en.json').roadmap;

/** Rooms of every shape: the operator's TV, half of it, a small window, a phone, and two with no room at all. */
const ROOMS = [[2464, 1130, 16.5], [1920, 760, 16.5], [1184, 450, 16.5], [700, 500, 16.5], [412, 580, 16], [412, 330, 16], [1200, 400, 32], [240, 300, 16.5], [900, 200, 16.5]];
const round = (v) => Math.round(v * 100) / 100 + 0; // never -0
function answers() {
  return ROOMS.map(([w, h, body]) => {
    const p = F.makePath(w, h, body), room = { w, h, body };
    if (!p) return { ...room, none: true };
    const places = [];
    for (let at = -1; at <= p.n; at += 0.5) places.push([at, ...F.place(p, at).slice(0, 2).map(round)]);
    const moves = [];
    for (const [now, world] of [[0, 3], [0, 60], [20, 21], [20, 20], [20, 4], [100, 130]]) moves.push([now, world, F.show(p, now, world, 131), F.windowAt(p, world, Math.floor(p.rows / 2), 131)]);
    const straight = [];
    for (let at = 0; at < p.n; at++) straight.push([F.across(p, 40, at, true), F.across(p, 40, at, false)]);
    return { ...room, cols: p.cols, rows: p.rows, font: round(p.font), radius: round(p.radius), places, moves, straight };
  });
}
if (process.argv.includes('--write')) {
  fs.writeFileSync(FIXTURE, '[\n' + answers().map((a) => JSON.stringify(a)).join(',\n') + '\n]\n');
  console.log('written: ' + path.relative(ROOT, FIXTURE));
  process.exit(0);
}

// Seen red 2026-12-25 with a phone's rows 7 words high, not 6.5: a phone's first world at 83.81, 72.5 where the
// app has it at 67.05, 58.
test('1. the path has the same places, moves and straight lines as the app\'s', () => {
  assert.deepStrictEqual(answers(), JSON.parse(fs.readFileSync(FIXTURE, 'utf8')));
});

// Seen red 2026-12-25 with the themes' own order kept: "the stretches in their order", + 1 where a 0 was.
test('2. what is done comes first, the oldest of it before the rest, then now, next and later', () => {
  const all = F.worlds(MAP);
  assert.strictEqual(all.length, MAP.summary.total);
  assert.strictEqual(all.filter((w) => w.part === 0).length, MAP.summary.done);
  const parts = all.map((w) => w.part);
  assert.deepStrictEqual(parts, parts.slice().sort(), 'the stretches in their order');
  const shipped = all.filter((w) => w.part === 0).map((w) => { const m = /v0\.(\d+)/.exec(w.item.version || ''); return m ? +m[1] : 0; });
  assert.deepStrictEqual(shipped, shipped.slice().sort((a, b) => a - b), 'the oldest first');
});

const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
let server = null, browser = null;
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page at a size, as a person who has not chosen anything: `text` the size of its words, `still` Reduce motion. */
async function open({ width, height, text = 16, still = false, list = false }) {
  if (!server) server = await PW.serve();
  if (!browser) browser = await PW.openBrowser();
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  const cdp = (m, a = {}) => browser.cdp(m, a, sessionId);
  await cdp('Page.enable');
  await cdp('Page.addScriptToEvaluateOnNewDocument', { source: `localStorage.setItem('humanity_settings', JSON.stringify({ sizePercent: ${text / 16 * 100} }));
    ${still ? "localStorage.setItem('a11y_reduced_motion', 'true');" : "localStorage.setItem('a11y_reduced_motion', 'false');"} ${list ? "localStorage.setItem('hos_roadmap_list', '1');" : "localStorage.removeItem('hos_roadmap_list');"}` });
  await cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: width < 768 });
  await cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/roadmap` });
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  await run(async () => {
    // The page, and its guide's tab, which takes its room from it.
    const there = () => document.querySelector('.rm-world, #page-app:not([hidden]) .tier-header') && document.documentElement.dataset.guide;
    for (let i = 0; i < 1200 && !there(); i++) await new Promise((r) => setTimeout(r, 100));
    await document.fonts.ready;
    await new Promise((r) => setTimeout(r, 300));
    window.shown = () => [...document.querySelectorAll('.rm-world')].filter((e) => +e.style.opacity === 1);
    window.titled = () => document.querySelector('.rm-chosen h2').textContent;
    // At rest: the same over some frames, however slowly a busy computer draws them.
    const frame = window.requestAnimationFrame.bind(window);
    window.settle = async () => { let was = ''; for (let i = 0; i < 100; i++) { for (let n = 0; n < 3; n++) await new Promise((r) => frame(r)); const now = shown().map((e) => e.style.transform + e.textContent).join(); if (now === was) return; was = now; } };
    window.key = async (k) => { (document.activeElement || document.body).dispatchEvent(new KeyboardEvent('keydown', { key: k, bubbles: true, cancelable: true })); await settle(); };
  });
  return run;
}

// Seen red 2026-12-25 with the path's room not ending above the card: "2560x1440: Voice rooms's label is
// under the card", and every other of the bottom row.
test('3. every world, its name and the card stand clear of each other, from a TV to a phone and at 200% text', { skip }, async () => {
  const faults = [];
  for (const size of [{ width: 2560, height: 1440 }, { width: 1280, height: 720 }, { width: 2560, height: 1440, text: 32 }, { width: 412, height: 915 }, { width: 360, height: 780 }]) {
    const run = await open({ ...size, still: true });
    faults.push(...await run(async (at) => {
      const out = [], box = document.getElementById('rm-path'), r = (e) => e.getBoundingClientRect();
      if (box.hidden) return [at + ': no path'];
      const inside = (a, b) => a.left >= b.left - 1 && a.right <= b.right + 1 && a.top >= b.top - 1 && a.bottom <= b.bottom + 1;
      const meet = (a, b) => a.left < b.right - 1 && b.left < a.right - 1 && a.top < b.bottom - 1 && b.top < a.bottom - 1;
      const whole = r(box), head = r(document.querySelector('.rm-head')), card = r(document.querySelector('.rm-chosen'));
      const step = Math.max(1, shown().length - 1), count = +document.querySelector('.rm-count').textContent.match(/of (\d+)/)[1];
      // The whole path, a page at a time.
      document.querySelector('[data-part="done"]').click();
      await key('Home');
      for (let page = 0; page <= Math.ceil(count / step); page++) {
        const names = shown().map((e) => ({ words: e.textContent, label: r(e.querySelector('.rm-label')), ball: r(e.querySelector('.rm-hit')) }));
        names.forEach((a, i) => {
          for (const part of ['label', 'ball']) {
            if (!inside(a[part], whole)) out.push(`${at}: ${a.words}'s ${part} leaves the page`);
            if (meet(a[part], head)) out.push(`${at}: ${a.words}'s ${part} is under the page's top`);
            if (meet(a[part], card)) out.push(`${at}: ${a.words}'s ${part} is under the card`);
          }
          for (const b of names.slice(i + 1)) if (meet(a.label, b.label) || meet(a.label, b.ball) || meet(a.ball, b.label)) out.push(`${at}: ${a.words} and ${b.words} meet`);
        });
        const line = document.querySelector('.rm-line'), said = r(document.querySelector('.rm-said'));
        if (r(line).bottom > said.bottom + 1) out.push(`${at}: ${titled()}'s line is cut off`);
        if (r(document.querySelector('.rm-chosen')).height !== card.height) out.push(`${at}: the card changes size at ${titled()}`);
        await key('PageDown');
      }
      if (document.documentElement.scrollWidth > innerWidth || document.documentElement.scrollHeight > innerHeight) out.push(at + ': the page scrolls');
      return [...new Set(out)];
    }, `${size.width}x${size.height}${size.text ? ' at 200%' : ''}`));
  }
  assert.deepStrictEqual(faults.slice(0, 12), []);
});

// Seen red 2026-12-25 with a press on a world only moving the keyboard to it: 'Constant copies' stayed in the card,
// 'The first minutes' was pressed.
test('4. a press shows a world\'s line, Read more its whole text, and the wheel, the keys and the buttons fly along', { skip }, async () => {
  const run = await open({ width: 1280, height: 900 });
  const all = F.worlds(MAP), title = (i) => WORDS.items[all[i].item.id].name, first = (part) => F.first(all, part);
  const seen = await run(async () => {
    const d = { start: titled() };
    const press = (sel) => document.querySelector(sel);
    press('.rm-parts [data-part="next"]').click(); await settle(); d.next = titled();
    press('.rm-parts [data-part="done"]').click(); await settle(); d.done = titled();
    const other = shown().find((e) => !e.hasAttribute('aria-current')); d.pressed = other.querySelector('.rm-label').textContent;
    other.click(); await settle(); d.got = titled();
    d.line = document.querySelector('.rm-line').textContent; d.held = document.activeElement.classList.contains('rm-world') && document.activeElement.hasAttribute('aria-current');
    const more = document.querySelector('.rm-more'); more.click(); d.open = [more.getAttribute('aria-expanded'), document.querySelector('.rm-all').textContent];
    await key('Escape'); d.shut = [more.getAttribute('aria-expanded'), document.querySelector('.rm-all').textContent];
    await key('Home'); d.home = titled(); await key('ArrowRight'); d.right = titled(); await key('ArrowLeft'); d.left = titled(); await key('End'); d.end = titled();
    await key('Home');
    const top = shown()[0].textContent;
    document.querySelector('.rm-worlds').dispatchEvent(new WheelEvent('wheel', { deltaY: 100, bubbles: true, cancelable: true }));
    await settle(); d.wheel = [top, shown()[0].textContent];
    d.tabs = [...document.querySelectorAll('.rm-world')].filter((e) => e.tabIndex === 0).length;
    d.label = document.querySelector('.rm-world[aria-current]').getAttribute('aria-label');
    return d;
  });
  assert.strictEqual(seen.start, title(first(1)), 'it opens on what is being built');
  assert.strictEqual(seen.next, title(first(2)));
  assert.strictEqual(seen.done, title(first(1) - 1), 'Done shows the newest of it');
  assert.strictEqual(seen.got, seen.pressed);
  const got = all.find((w) => WORDS.items[w.item.id].name === seen.got);
  assert.strictEqual(seen.line, WORDS.items[got.item.id].line);
  assert.ok(seen.held, 'the keyboard is on the pressed world');
  assert.strictEqual(seen.open[0], 'true');
  assert.ok(seen.open[1].includes(got.item.text), 'the whole text');
  assert.deepStrictEqual(seen.shut, ['false', '']);
  assert.deepStrictEqual([seen.home, seen.right, seen.left, seen.end], [title(0), title(1), title(0), title(all.length - 1)]);
  assert.deepStrictEqual(seen.wheel, [title(0), title(1)], 'a notch of the wheel is one world');
  assert.strictEqual(seen.tabs, 1, 'the Tab key stops once on the path');
  assert.strictEqual(seen.label, title(1) + ', ' + WORDS.status_done);
});

// Seen red 2026-12-25 with the glide kept under Reduce motion: "Reduce motion: no glide", [ 0, false, true ].
test('5. it moves only when it is asked to, and at once with Reduce motion', { skip }, async () => {
  const frames = async () => {
    let n = 0;
    const real = window.requestAnimationFrame;
    window.requestAnimationFrame = (fn) => { n++; return real.call(window, fn); };
    await new Promise((r) => setTimeout(r, 500));
    const idle = n;
    document.querySelector('.rm-parts [data-part="later"]').click();
    const now = shown().length ? shown()[0].textContent : '';
    await settle();
    return { idle, at_once: now === shown()[0].textContent, moved: n > idle };
  };
  const a = await (await open({ width: 1280, height: 900 }))(frames), b = await (await open({ width: 1280, height: 900, still: true }))(frames);
  assert.deepStrictEqual([a.idle, a.at_once, a.moved], [0, false, true], 'it glides, and rests when it is there');
  assert.deepStrictEqual([b.idle, b.at_once, b.moved], [0, true, false], 'Reduce motion: no glide');
});

// Seen red 2026-12-25 with the choice not kept: "the choice is kept", null !== '1'.
test('6. the list is one press away and stays chosen; a window with no room for the path is the list', { skip }, async () => {
  const look = () => ({ path: !document.getElementById('rm-path').hidden, list: !document.getElementById('page-app').hidden, back: !document.getElementById('rm-as-path').hidden, items: document.querySelectorAll('.rm-item.folds').length });
  const run = await open({ width: 1280, height: 900 });
  const first = await run(look);
  assert.deepStrictEqual([first.path, first.list], [true, false]);
  await run(() => { document.querySelector('.rm-to-list').click(); });
  const then = await run(look);
  assert.deepStrictEqual([then.path, then.list, then.back], [false, true, true]);
  assert.ok(then.items >= MAP.summary.total, 'every item is in the list');
  assert.strictEqual(await run(() => localStorage.getItem('hos_roadmap_list')), '1', 'the choice is kept');
  await run(() => { document.getElementById('rm-as-path').click(); });
  assert.deepStrictEqual([(await run(look)).path, await run(() => localStorage.getItem('hos_roadmap_list'))], [true, null]);
  const chosen = await (await open({ width: 1280, height: 900, list: true }))(look);
  assert.deepStrictEqual([chosen.path, chosen.list, chosen.back], [false, true, true], 'the list where it was chosen');
  const small = await (await open({ width: 900, height: 400 }))(look);
  assert.deepStrictEqual([small.path, small.list, small.back], [false, true, false], 'no room: the list, and nothing that leads nowhere');
});
