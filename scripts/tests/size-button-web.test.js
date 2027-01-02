// THE SIZE OF EVERYTHING ON THE WEBSITE'S TOP BAR (docs/design/navigation-redesign.md 13.32, 2026-12-25; the
// app's src/gui/pages/menu/size_button.rs and its tests). The operator: "Let's add the UI scale button to the
// right of the language button at the to right to the left of wip", "We can just show a percentage number".
//
// Run: node --test scripts/tests/size-button-web.test.js
//
// What it proves, in a headless browser (skipped, saying so, where there is none; CI has one):
//  1. The button shows the size, a press opens the panel, and minus, plus and the sizes offered change the one
//     setting at once, on this page and the next, the one Settings and the Theme page show. The least and the
//     largest end it. Every bar has the button: the corners, the two rows, and the Menu page on a phone.
//  2. Nothing in the panel moves while it is open and everything else changes its size.
//  3. At the largest size, on every window from a phone to a television, the panel is whole on the window and
//     every control in it can be pressed; on a phone each is a finger wide and tall.
//  4. The keyboard opens it, steps through it and back to the button; Escape or a press outside shuts it.
//  5. What it offers is data/gui/navigation.json's, the app's own.
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const OFFERED = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'gui', 'navigation.json'), 'utf8')).sizes.offered;

let server = null, browser = null;
test.before(async () => { if (Browser) { server = await PW.serve(); browser = await PW.openBrowser(); } });
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page at `where` in a browser nobody has used, with `kept` chosen before. */
async function open(where, width, height, { kept = {}, phone = false } = {}) {
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  const cdp = (m, a = {}) => browser.cdp(m, a, sessionId);
  await cdp('Page.enable');
  if (phone) await PW.emulate(browser.cdp, sessionId, width, height);
  else await cdp('Emulation.setDeviceMetricsOverride', { width, height, deviceScaleFactor: 1, mobile: false });
  await cdp('Page.addScriptToEvaluateOnNewDocument', { source: `if (!localStorage.getItem('humanity_settings')) localStorage.setItem('humanity_settings', ${JSON.stringify(JSON.stringify(kept))});` });
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  const goTo = async (at) => {
    await cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` });
    await run(async () => {
      // The whole page, its own script too: the button is there before the Theme page's slider knows its number, and a slider nobody
      // has set stands in the middle, at 150 (seen on GitHub 2026-12-29; red here with that script two seconds late).
      for (let i = 0; i < 1200 && (document.readyState !== 'complete' || !document.querySelector('.hos-band-size, .hos-size')); i++) await new Promise((r) => setTimeout(r, 100));
      await document.fonts.ready;
      await new Promise((r) => setTimeout(r, 300));
      window.P = {
        shown: () => [...document.querySelectorAll('.hos-band-size, .hos-size')].find((b) => b.getClientRects().length),
        pop: () => { const p = document.getElementById('hos-size-pop'); return p && !p.hidden ? p : null; },
        parts: () => [...document.querySelectorAll('#hos-size-pop, #hos-size-pop *')].map((e) => { const r = e.getBoundingClientRect(); return [r.left, r.top, r.right, r.bottom].map((v) => Math.round(v * 10) / 10); }),
        controls: () => [...document.querySelectorAll('#hos-size-pop button')].map((e) => {
          const r = e.getBoundingClientRect(), hit = document.elementFromPoint(r.left + r.width / 2, r.top + r.height / 2);
          return { name: e.getAttribute('aria-label'), x: r.left, y: r.top, right: r.right, bottom: r.bottom, w: r.width, h: r.height, reached: !!hit && (hit === e || e.contains(hit)), cut: e.scrollWidth > e.clientWidth + 1 || e.scrollHeight > e.clientHeight + 1 };
        }),
        root: () => getComputedStyle(document.documentElement).fontSize,
      };
    });
  };
  await goTo(where);
  /** A real press, where the pointer would make it. */
  const press = async (x, y) => { for (const type of ['mousePressed', 'mouseReleased']) await cdp('Input.dispatchMouseEvent', { type, x, y, button: 'left', clickCount: 1 }); };
  const key = async (k, more = {}) => { for (const type of ['keyDown', 'keyUp']) await cdp('Input.dispatchKeyEvent', Object.assign({ type, key: k, code: k === ' ' ? 'Space' : k, windowsVirtualKeyCode: { Tab: 9, Enter: 13, Escape: 27 }[k], text: type === 'keyDown' && k === 'Enter' ? '\r' : undefined }, more)); };
  return { run, goTo, press, key, cdp };
}

// Seen red 2026-12-25 with a choice kept under another name, with the largest at 300%, and with the language's name hidden in the
// two rows, as it was in the first picture of them.
test('it shows the size and changes the one setting at once, wherever it stands', { skip }, async () => {
  for (const [bar, where, width, phone] of [['corners', '/theme', 1600, false], ['rows', '/theme', 1600, false], ['menu', '/menu', 390, true]]) {
    const { run, goTo } = await open(where, width, 900, { kept: phone ? {} : { nav_top_bar: bar }, phone });
    const d = await run(async () => {
      const b = P.shown(), said = () => [b.textContent.trim(), b.getAttribute('aria-label'), P.root()];
      const out = { at: [said()], words: [b, [...document.querySelectorAll('.hos-band-lang, .hos-lang')].find((l) => l.getClientRects().length)].map((e) => e.innerText.trim()) };
      b.click();
      out.open = [!!P.pop(), b.getAttribute('aria-expanded'), P.pop().getAttribute('role'), P.pop().getAttribute('aria-label')];
      const less = P.pop().querySelector('.hos-size-less'), more = P.pop().querySelector('.hos-size-more'), sizes = [...P.pop().querySelectorAll('.hos-size-picks button')];
      out.sizes = sizes.map((s) => [s.textContent, getComputedStyle(s.querySelector('b')).fontSize]);
      const step = (e) => { e.click(); out.at.push(said().concat(P.pop().querySelector('output').textContent, sizes.filter((s) => s.getAttribute('aria-pressed') === 'true').map((s) => s.value).join())); };
      step(less);
      out.least = less.getAttribute('aria-disabled');
      step(more); step(sizes[2]); step(more); step(sizes[3]); step(more);
      out.most = more.getAttribute('aria-disabled');
      step(sizes[1]); step(less);
      const slider = document.getElementById('look-sizePercent');
      out.slider = slider && slider.value;
      out.kept = JSON.parse(localStorage.getItem('humanity_settings')).sizePercent;
      return out;
    });
    const row = (n, picked = '') => [n + '%', `${EN.settings.font_size}: ${n}%`, 16 * n / 100 + 'px', n + '%', picked];
    // From 125 down it goes to the next ten, as the app's own keys do.
    assert.deepEqual(d.at, [row(100).slice(0, 3), row(100, '100'), row(110), row(150, '150'), row(160), row(200, '200'), row(200, '200'), row(125, '125'), row(120)], bar);
    assert.deepEqual(d.words, ['100%', EN.meta.short], bar + ': its number is seen, and the language beside it by its short name');
    assert.deepEqual(d.open, [true, 'true', 'dialog', EN.settings.font_size], bar + ': the panel, by its name');
    assert.deepEqual([d.least, d.most], ['true', 'true'], bar + ': minus rests at the least, plus at the largest');
    assert.deepEqual(d.sizes, OFFERED.map((n) => [EN.size_button.sample + n + '%', 15 * n / 100 + 'px']), bar + ': the sizes of the file, each at its own size');
    if (where === '/theme') assert.equal(d.slider, '120', bar + ': the Theme page\'s own control goes along');
    assert.equal(d.kept, 120, bar + ': one setting');
    await goTo('/settings');
    assert.deepEqual(await run(() => [P.root(), document.getElementById('pref-sizePercent').value, document.getElementById('pref-sizePercent').getAttribute('aria-valuetext').replace(/\s/g, '')]), ['19.2px', '120', '120%'], bar + ': on the next page, and in Settings');
    if (!phone) assert.equal(await run(() => { const b = P.shown(), s = document.getElementById('pref-sizePercent'); s.value = 170; s.dispatchEvent(new Event('input', { bubbles: true })); s.dispatchEvent(new Event('change', { bubbles: true })); return b.textContent.trim(); }), '170%', bar + ': changed in Settings, the button says so');
  }
});

// Seen red 2026-12-25 with the panel's letters a share of the page's (1rem for 15px): "every part of it where it was"; and with the
// chosen size's border thicker than the others', which moved its neighbours by two pixels.
test('nothing in the panel moves under the pointer while everything changes its size', { skip }, async () => {
  for (const bar of ['corners', 'rows']) {
    const { run } = await open('/notes', 1600, 900, { kept: { nav_top_bar: bar } });
    const d = await run(async () => {
      P.shown().click();
      const was = P.parts(), number = P.pop().querySelector('output'), all = [];
      const of = [...document.querySelectorAll('#hos-size-pop, #hos-size-pop *')];
      const keep = of.map((e, i) => (e === number ? -1 : i)).filter((i) => i >= 0); // the number itself is wider with three digits
      for (const b of P.pop().querySelectorAll('button')) { b.click(); await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 30))); const now = P.parts(); all.push([b.getAttribute('aria-label'), P.root(), keep.every((i) => now[i].every((v, k) => Math.abs(v - was[i][k]) <= 0.6))]); }
      return all;
    });
    assert.ok(new Set(d.map((r) => r[1])).size >= 4, bar + ': the page did change its size: ' + JSON.stringify(d));
    assert.ok(d.every((r) => r[2]), bar + ': every part of it where it was: ' + JSON.stringify(d));
  }
});

// Seen red 2026-12-25 with the panel as large as everything whatever the window: "a small phone: 100% can be pressed, its words
// whole", cut; and with the button on the header's second row, under the warning on a small phone.
test('at the largest size the way back is whole on every window, a finger wide on a phone', { skip }, async () => {
  for (const [name, width, height, bar] of [['a television', 2560, 1440, 'corners'], ['a laptop', 1366, 768, 'corners'], ['a narrow window', 820, 600, 'corners'], ['a low window', 1200, 380, 'rows'], ['a phone', 390, 844, ''], ['a small phone', 320, 568, ''], ['a phone on its side', 740, 340, '']]) {
    const phone = !bar;
    const { run, press } = await open(phone ? '/menu' : '/notes', width, height, { kept: Object.assign({ sizePercent: 200 }, bar ? { nav_top_bar: bar } : {}), phone });
    const at = await PW.until(() => run(() => { const b = P.shown(); b.scrollIntoView({ block: 'nearest' }); const r = b.getBoundingClientRect(); return { x: r.left + r.width / 2, y: r.top + r.height / 2, w: r.width, h: r.height, right: r.right, said: b.textContent.trim() }; }), (a) => a.said === '200%');
    assert.equal(at.said, '200%', name);
    assert.ok(at.right <= width && at.x > 0, name + ': the button is on the window: ' + JSON.stringify(at));
    if (phone) assert.ok(at.w >= 44 && at.h >= 44, name + ': the button a finger wide: ' + JSON.stringify(at));
    await press(at.x, at.y);
    const d = await run(() => ({ all: P.controls(), pop: P.pop() && P.pop().getBoundingClientRect().toJSON() }));
    assert.ok(d.pop, name + ': it opens');
    assert.ok(d.pop.left >= 0 && d.pop.top >= 0 && d.pop.right <= width && d.pop.bottom <= height, name + ': whole on the window: ' + JSON.stringify(d.pop));
    for (const c of d.all) {
      assert.ok(c.reached && !c.cut, `${name}: ${c.name} can be pressed, its words whole: ${JSON.stringify(c)}`);
      if (phone) assert.ok(c.w >= 43.5 && c.h >= 43.5, `${name}: ${c.name} a finger wide: ${JSON.stringify(c)}`);
    }
    const back = d.all.find((c) => c.name === '100%');
    await press(back.x + back.w / 2, back.y + back.h / 2);
    assert.equal(await run(() => P.root()), '16px', name + ': and brings it back');
  }
});

// Seen red 2026-12-25 with the panel shut and the keyboard left nowhere: "past the last it is on the button again".
test('the keyboard opens it, goes through it and back; Escape and a press outside shut it', { skip }, async () => {
  const { run, key, press } = await open('/notes', 1600, 900, { kept: { nav_top_bar: 'corners' } });
  const on = () => run(() => { const e = document.activeElement; return [e === P.shown() ? 'the button' : e.getAttribute('aria-label') || e.tagName, !!P.pop()]; });
  await run(() => P.shown().focus());
  await key('Enter');
  const went = [await on()];
  for (let i = 0; i < 2 + OFFERED.length - 1; i++) { await key('Tab'); went.push(await on()); }
  const all = [EN.size_button.smaller, EN.size_button.larger, ...OFFERED.map((n) => n + '%')];
  assert.deepEqual(went, all.map((n) => [n, true]), 'its controls in order');
  await key('Enter');
  assert.equal(await run(() => P.root()), 16 * OFFERED[OFFERED.length - 1] / 100 + 'px', 'Enter takes the one it is on');
  await key('Tab');
  assert.deepEqual(await on(), ['the button', false], 'past the last it is on the button again, the panel shut');
  await key('Enter');
  await key('Escape');
  assert.deepEqual(await on(), ['the button', false], 'Escape shuts it and goes back to the button');
  await run(() => P.shown().click());
  assert.ok(await run(() => !!P.pop()));
  // On the page's title, where nothing else answers: in the middle stand the large choices of somebody who is not signed in.
  const title = await run(() => { const r = [...document.querySelectorAll('h1')].find((e) => e.offsetWidth).getBoundingClientRect(); return [r.left + 10, r.top + r.height / 2]; });
  await press(...title);
  assert.equal(await run(() => !!P.pop()), false, 'a press outside shuts it');
});

// Seen red 2026-12-25 with the website's largest at 300%.
test('the sizes offered are in what the website offers, the least and the largest the app\'s', () => {
  const app = fs.readFileSync(path.join(ROOT, 'src', 'gui', 'font_size.rs'), 'utf8'), shell = fs.readFileSync(path.join(ROOT, 'web', 'shared', 'shell.js'), 'utf8');
  const [, least, most, step] = /NAV_SIZE_LEAST = (\d+), NAV_SIZE_MOST = (\d+), NAV_SIZE_STEP = (\d+)/.exec(shell).map(Number);
  const says = (name) => { const m = new RegExp('const ' + name + ': \\w+ = ([\\d.]+);').exec(app); assert.ok(m, name + ' is in font_size.rs'); return Number(m[1]); };
  assert.deepEqual([least, most, step], [says('MIN_PERCENT'), says('MAX_PERCENT'), says('KEY_STEP_PERCENT')]);
  assert.ok(OFFERED.every((n) => n >= least && n <= most));
  for (const page of ['settings', 'theme']) assert.match(fs.readFileSync(path.join(ROOT, 'web', 'pages', page + '.html'), 'utf8'), new RegExp(`-sizePercent"[^>]*min="${least}" max="${most}" step="5"`), page + ' offers the same, by steps its marks (125, 175) and the keys\' both stand on');
  assert.equal(step % 5, 0);
});
