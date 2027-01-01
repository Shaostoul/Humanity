// The website's top bar with the four corners (docs/design/navigation-redesign.md 13.28, 2026-12-23; the
// desktop app's src/gui/pages/menu/parts_strip.rs, bell.rs and language_button.rs). The operator: "Let's
// move the other pages to the top to the right of the back/forward arrows. Make sure to put a diagnol
// border between those." and "We need to add the language selector to the left of the WIP button with a
// darker yellow background. Then to the left of that the notifcation bell with an even dark yellow
// background while there's a new notification. Black background while no new notification." And, of a picture
// of the bar's left end (13.29): "We should have this fade with red like the yellow of the top right corner."
//
// Run: node --test scripts/tests/top-bar-web.test.js
//
// What it proves, in a headless browser (skipped, saying so, where there is none; CI has one):
//  1. The pages folded together are tabs right of Back and Forward, by name, the one on screen marked, each
//     leaning into the next with a line of the realm's colour between them; no strip under the bar.
//     From the clock over Back and Forward to the last tab each is darker than the one before, and an arrow
//     with nowhere to go still stands on its red, unlit under the pointer.
//  2. A narrower window shows them by their icons, a narrower one still the strip under the bar; the clock
//     is there or not whatever page is open; nothing runs past the bar.
//  3. The bell, the language, the size and WIP stand in that order, each a darker yellow than the one after it;
//     the bell black while nothing waits. The language list opens under its button (13.32, 2026-12-25: "Let's
//     add the UI scale button to the right of the language button at the to right to the left of wip").
//  4. The bell opens the chat box at the Notices, and closes it; a notice that comes while the box is closed
//     waits, and is seen as the box opens. For a visitor, whose chat has none, it opens and closes the box.
//  5. On the Chat page it opens the Notices in the page, also when pressed before the chat has loaded, and
//     goes back.

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const path = require('path');
const ROOT = path.join(__dirname, '..', '..');
const PW = require(path.join(ROOT, 'scripts', 'phone-web.js'));
const Browser = require(path.join(ROOT, 'scripts', 'browser-webrtc.js')).findBrowser();
const skip = Browser ? false : 'no browser found here';

let server = null, browser = null;
test.before(async () => { if (Browser) { server = await PW.serve(); browser = await PW.openBrowser(); } });
test.after(async () => { if (browser) await browser.close(); if (server) server.close(); });

/** The page at `where`, `width` wide; `name`: with an identity of its own, else a visitor's. Each with a storage
 *  of its own: the chat of a page before writes its identity's key when it is done making it, and a visitor
 *  opened just then was one no longer (2026-12-23, one run in several). */
async function open(where, width, name) {
  const { browserContextId } = await browser.cdp('Target.createBrowserContext', {});
  const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank', browserContextId });
  const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
  await browser.cdp('Page.enable', {}, sessionId);
  const kept = name ? { humanity_onboarding_done: '1', humanity_name: name, humanity_key: 'x' } : {};
  await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: `if (window.top === window) localStorage.clear(); Object.entries(${JSON.stringify(kept)}).forEach(([k, v]) => localStorage.setItem(k, v));` }, sessionId);
  const size = (w, height = 900) => browser.cdp('Emulation.setDeviceMetricsOverride', { width: w, height, deviceScaleFactor: 1, mobile: false }, sessionId);
  await size(width);
  await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${where}` }, sessionId);
  const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
  await run(async () => {
    for (let i = 0; i < 80 && !document.querySelector('.hos-band-bell'); i++) await new Promise((r) => setTimeout(r, 100));
    await new Promise((r) => setTimeout(r, 400));
    window.B = {
      one: (q) => document.querySelector(q),
      at: (q) => { const e = document.querySelector(q), r = e && e.getBoundingClientRect(); return r && r.width ? { x: r.left, right: r.right, y: r.top, bottom: r.bottom } : null; },
      until: async (fn) => { for (let i = 0; i < 200 && !fn(); i++) await new Promise((r) => setTimeout(r, 100)); return !!fn(); },
      // Two frames on: a new width's resize is told before the frame's own calls, however busy the computer.
      drawn: async () => { for (let i = 0; i < 2; i++) await new Promise((r) => requestAnimationFrame(r)); await new Promise((r) => setTimeout(r, 100)); },
      chat: () => { const f = document.querySelector('#hos-chat-box iframe'); return f && f.contentWindow; },
      box: () => { const b = document.getElementById('hos-chat-box'); return !!b && !b.hidden; },
    };
  });
  return { run, size };
}

test('the pages folded together are slanted tabs right of the arrows, no strip under the bar', { skip }, async () => {
  const { run } = await open('/profile', 1600);
  const d = await run(() => {
    const tabs = [...document.querySelectorAll('.hos-bar-tabs .hos-part')].map((a) => { const r = a.getBoundingClientRect(); return { name: a.textContent.trim(), open: a.getAttribute('aria-current'), x: r.left, right: r.right, top: r.top, bottom: r.bottom, href: a.getAttribute('href') }; });
    const y = (at) => (tabs[0].top + tabs[0].bottom) / 2 + at * 14;
    // Where the two meet at a height of the bar: the line's colour, by what a press would reach.
    const reach = (at) => { for (let x = tabs[1].x; x < tabs[0].right; x++) { const e = document.elementFromPoint(x, y(at)); if (e && !e.closest('.hos-part')) return x; } return null; };
    return { tabs, forward: B.at('.hos-bar-forward'), bell: B.at('.hos-band-bell'), strip: B.at('.hos-parts'), meet: [reach(-1), reach(1)], nav: B.one('.hos-bar-tabs').getAttribute('aria-label') };
  });
  assert.deepEqual(d.tabs.map((t) => [t.name, t.open, t.href]), [['Profile', 'page', '/profile'], ['Wallet', null, '/wallet']]);
  const tall = d.tabs[0].bottom - d.tabs[0].top;
  assert.ok(Math.abs(d.tabs[0].x - (d.forward.right - tall)) <= 4 && d.tabs[1].right < d.bell.x, 'along Forward\'s slanted end, and before the bell: ' + JSON.stringify([d.forward, d.tabs]));
  assert.equal(d.strip, null, 'no strip under the bar');
  assert.ok(d.tabs[1].x < d.tabs[0].right, 'one leans into the next');
  assert.ok(d.meet[0] && d.meet[1] && Math.abs(d.meet[0] - d.meet[1] - 28) <= 2, 'a line between them, at 45 degrees: ' + d.meet);
  assert.ok(d.nav, 'a landmark with a name');
});

test('the top left fades to the right: the clock, Back, Forward and each tab a step darker', { skip }, async () => {
  const T = require(path.join(ROOT, 'web', 'shared', 'theme-values.js')).shades;
  // Life's two and three, seven of System's, and a page that stands alone.
  for (const [where, realm, tabs] of [['/profile', 'life', 2], ['/notes', 'life', 3], ['/dev', 'system', 8], ['/laws', 'society', 2], ['/files', 'life', 0]]) {
    const { run } = await open(where, 2560);
    const d = await run((r) => {
      const seen = (e, part) => getComputedStyle(e, part).backgroundColor;
      // color-mix comes back as color(srgb r g b), a plain colour as rgb(r, g, b).
      const rgb = (c) => { const n = c.match(/[\d.]+/g).slice(0, 3).map(Number); return /^color\(/.test(c) ? n.map((v) => v * 255) : n; };
      const all = ['.hos-band-clock', '.hos-bar-back', '.hos-bar-forward'].map((q) => B.one(q)).concat([...document.querySelectorAll('.hos-bar-tabs .hos-part')]);
      const root = getComputedStyle(document.documentElement), hex = (n) => root.getPropertyValue(n).trim().match(/[0-9a-f]{2}/gi).map((h) => parseInt(h, 16));
      return { life: hex('--realm-life'), own: hex('--realm-' + r), all: all.map((e) => { const b = e.getBoundingClientRect(); return { name: e.getAttribute('aria-label') || e.textContent.trim(), ground: rgb(seen(e, '::before')), x: b.left, right: b.right, tall: b.height, rests: !!e.disabled, edge: rgb(seen(e)) }; }) };
    }, realm);
    assert.equal(d.all.length, 3 + tabs, where + ': its tabs: ' + d.all.map((a) => a.name));
    const want = [0, T.BACK, T.FORWARD].map((by) => T.faded(d.life, by)).concat(Array.from({ length: tabs }, (_, k) => T.faded(d.own, T.tab(k, tabs))));
    d.all.forEach((a, k) => {
      assert.ok(a.ground.every((v, i) => Math.abs(v - want[k][i]) <= 1.5), `${where}: ${a.name} is ${a.ground.map(Math.round)}, not ${want[k]}`);
      if (!k) return;
      const before = d.all[k - 1];
      assert.ok(T.luminance(a.ground) < T.luminance(before.ground), `${where}: ${a.name} is darker than ${before.name}`);
      assert.ok(Math.abs(a.x - (before.right - a.tall)) <= 4, `${where}: ${a.name} lies along the end of ${before.name}: ${JSON.stringify([before, a])}`);
    });
    // Nothing gone forward to: its band is all one red, as dark as it was.
    const forward = d.all[2];
    assert.ok(forward.rests && forward.edge.every((v, i) => Math.abs(v - forward.ground[i]) <= 1), where + ': Forward rests on its red: ' + JSON.stringify(forward));
  }
});

test('narrower, they are icons, then the strip under the bar, and the clock is not theirs to move', { skip }, async () => {
  const widths = [2560, 1600, 1100, 860];
  const seen = async (where) => {
    const { run, size } = await open(where, 1900), out = [];
    for (const w of widths) { await size(w); out.push(await run(look, w)); }
    return out;
  };
  const look = async (w) => { await B.until(() => innerWidth === w); await B.drawn(); const bar = B.one('.hub-nav .hos-bar'); return { tabs: !!B.at('.hos-bar-tabs'), icons: B.one('.hos-bar-tabs').classList.contains('hos-icons'), strip: !!B.at('.hos-parts'), clock: !!B.at('.hos-band-clock'), over: bar.scrollWidth - bar.clientWidth, all: [...document.querySelectorAll('.hos-part')].length }; };
  const how = [], dev = await seen('/dev'), files = await seen('/files');
  for (const [k, w] of widths.entries()) {
    const [d, n] = [dev[k], files[k]];
    assert.equal(d.clock, n.clock, w + ': the clock as on a page with no tabs');
    assert.ok(d.over <= 1 && d.tabs !== d.strip && d.all === 8, w + ': every page of it once, inside the bar: ' + JSON.stringify(d));
    assert.ok(!n.tabs && !n.strip, w + ': a page that stands alone has none');
    how.push(d.strip ? 'strip' : d.icons ? 'icons' : 'names');
  }
  assert.deepEqual(how, ['names', 'icons', 'strip', 'strip']);
});

// Seen red 2026-12-25 five ways: the size left out, the bell level ("everything along the slant"), its numbers against the
// band's end, a zero drawn, the size as light as WIP.
test('the bell, the language, the size and WIP, each a darker yellow than the next, the bell black with nothing new', { skip }, async () => {
  const { run } = await open('/notes', 1600);
  const d = await run(async () => {
    const seen = (e, part) => getComputedStyle(e, part).backgroundColor.match(/\d+/g).slice(0, 3).map(Number);
    const all = () => ['bell', 'lang', 'size', 'wip'].map((k) => { const e = B.one('.hos-band-' + k); return Object.assign(B.at('.hos-band-' + k), { ground: seen(e, '::before'), edge: seen(e), waits: e.textContent.trim() }); });
    const none = all();
    window.dispatchEvent(new CustomEvent('hos-chat-counts', { detail: { unseen: 7, groups: [3, 4], chats: 0 } }));
    const some = all(), chat = B.one('[data-chat-kind="corner"]').textContent.trim();
    // Along the slant: what stands on each band is turned to it, the numbers on either side of the bell.
    const turned = ['.hos-band-wip .hos-slant', '.hos-band-size .hos-slant', '.hos-band-lang .hos-slant', '.hos-band-bell .hos-chat-mark', '.hos-bell-n[data-place="above"]', '.hos-bell-n[data-place="below"]'].map((q) => { const m = new DOMMatrix(getComputedStyle(B.one(q)).transform); return Math.round(Math.atan2(m.b, m.a) * 180 / Math.PI); });
    const mid = (q) => { const r = B.one(q).getBoundingClientRect(); return [r.left + r.width / 2, r.top + r.height / 2]; };
    const places = ['.hos-bell-n[data-place="above"]', '.hos-band-bell .hos-chat-mark', '.hos-bell-n[data-place="below"]'].map(mid);
    // Nothing on a band past its edges: every corner of its words is a point of the band itself.
    const held = ['.hos-band-size .hos-slant', '.hos-band-lang .hos-slant', '.hos-bell-n[data-place="above"]', '.hos-bell-n[data-place="below"]'].map((q) => {
      const e = B.one(q), band = e.closest('.hos-band'), b = band.getBoundingClientRect(), [x, y] = mid(q), s = Math.SQRT1_2, w = e.offsetWidth / 2, h = e.offsetHeight / 2 * 0.62;
      return [[-w, -h], [w, -h], [w, h], [-w, h]].every(([u, v]) => { const px = x + (u - v) * s, py = y + (u + v) * s, off = py - b.top; return off >= 0 && off <= b.height && px >= b.left + off && px <= b.right - b.height + off; });
    });
    B.one('.hos-band-lang').click();
    const list = B.at('#hos-lang-list'), names = [...document.querySelectorAll('#hos-lang-list button')].map((b) => b.textContent.trim());
    B.one('.hos-band-lang').click();
    return { none, some, chat, turned, places, held, list, names, shut: B.at('#hos-lang-list'), bg: getComputedStyle(document.body).getPropertyValue('--bg').trim() };
  });
  const light = ([r, g, b]) => 0.2126 * r + 0.7152 * g + 0.0722 * b;
  for (const row of [d.none, d.some]) row.slice(1).forEach((b, k) => assert.ok(row[k].x < b.x && row[k].right > b.x && Math.abs((row[k].right - row[k].x) - (b.right - b.x)) <= 0.5, 'the bell, the language, the size, WIP, as wide as each other, each leaning into the next: ' + JSON.stringify(row)));
  assert.deepEqual(d.turned, [45, 45, 45, 45, 45, 45], 'everything along the slant');
  assert.ok(d.places.every(([x, y], k) => !k || (x > d.places[k - 1][0] + 6 && y > d.places[k - 1][1] + 6)), 'one number above the bell, one below: ' + JSON.stringify(d.places));
  assert.deepEqual(d.held, [true, true, true, true], 'and none past its band\'s edges');
  const [bell, lang, size, wip] = d.some;
  assert.ok(light(bell.ground) < light(lang.ground) && light(lang.ground) < light(size.ground) && light(size.ground) < light(wip.ground), 'darker each time: ' + JSON.stringify([bell.ground, lang.ground, size.ground, wip.ground]));
  assert.ok(bell.ground[0] > bell.ground[2] + 40, 'the bell a yellow while a notice waits: ' + bell.ground);
  assert.deepEqual([bell.waits, d.none[0].waits, d.chat], ['34', '', 'Chat'], 'the numbers on the bell, and there alone');
  assert.deepEqual([lang.waits, size.waits], ['EN', '100%'], 'each its own choice in short');
  assert.ok(Math.max(...d.none[0].ground) <= 16, 'black with none: ' + d.none[0].ground);
  assert.deepEqual(d.none[0].edge, bell.edge, 'edged in its yellow all the same');
  assert.ok(d.list && d.list.y >= lang.bottom && d.names.length >= 5, 'the languages open under it: ' + d.names);
  assert.equal(d.shut, null, 'and close');
});

test('the bell opens the chat box at the Notices and closes it, and what comes while it is closed waits', { skip }, async () => {
  const { run } = await open('/notes', 1600, 'Tester');
  const d = await run(async () => {
    const bell = B.one('.hos-band-bell'), N = () => B.chat() && B.chat().HosChatNotify;
    const now = () => ({ box: B.box(), lit: bell.getAttribute('aria-expanded'), number: bell.textContent.trim() });
    // A message to you, as the chat takes one in (chat-notify.js decide), with the person's switches held.
    const comes = (who) => {
      N().prefsData({ type: 'notification_prefs_data', dm: true, mentions: true, tasks: true, dnd_start: null, dnd_end: null });
      return N().decide({ kind: 'dm', from_me: false, server: location.origin, room: null, conversation: 'dm:' + who, sender: 'Ben', room_name: '', text: 'x', from_friend: false }, { focused: false, on_screen: false, desktop: true, sound: false }).list;
    };
    bell.click();
    const there = await B.until(() => bell.getAttribute('aria-expanded') === 'true');
    const opened = Object.assign(now(), { notices: N().noticesOpen() });
    bell.click();
    const closed = now();
    // Its rules are a file of their own (notifications.json), which a busy computer brings later.
    let listed = false;
    await B.until(() => (listed = listed || comes('k1')));
    await B.until(() => bell.textContent.trim() === '1');
    const waits = now();
    const chat = B.one('[data-chat-kind="corner"]'), lit = () => chat.classList.contains('hos-lit'), corner = [lit()];
    chat.click();
    await B.until(() => bell.textContent.trim() === '');
    corner.push(lit());
    const again = now();
    comes('k2');
    await new Promise((r) => setTimeout(r, 300));
    return { there, opened, closed, listed, waits, corner, again, shown: now(), list: N().list().length };
  });
  assert.deepEqual(d.opened, { box: true, lit: 'true', number: '', notices: true });
  assert.deepEqual(d.closed, { box: false, lit: 'false', number: '' });
  assert.deepEqual(d.waits, { box: false, lit: 'false', number: '1' }, 'the bell says so');
  assert.deepEqual(d.again, { box: true, lit: 'true', number: '' }, 'open again as it was, it is seen');
  assert.deepEqual(d.corner, [false, true], 'the bottom right corner, the chat button, is lit while the box is open');
  assert.deepEqual([d.listed, d.shown.number, d.list], [true, '', 2], 'one that comes while they show is seen as it comes');
  assert.ok(d.there, 'the Notices showed');
});

test('a visitor, whose chat has no Notices, opens the box and closes it with the bell', { skip }, async () => {
  const { run } = await open('/notes', 1600);
  const d = await run(async () => {
    const bell = B.one('.hos-band-bell');
    bell.click();
    const at = await B.until(() => { try { return /read/.test(B.chat().location.pathname) && B.chat().document.querySelector('.hub-nav'); } catch (e) { return false; } });
    const plain = at && !B.chat().document.querySelector('.hub-nav').getClientRects().length, open = B.box();
    bell.click();
    const why = JSON.stringify([String(B.chat() && B.chat().location), Object.keys(localStorage)]);
    return { at, plain, open, closed: !B.box(), why };
  });
  assert.deepEqual(d, { at: true, plain: true, open: true, closed: true, why: d.why }, 'the page that reads the chat, alone in the box: ' + d.why);
});

test('pressed on the Chat page before the chat has loaded, the bell opens the Notices once it has', { skip }, async () => {
  const { run } = await open('/chat', 1600, 'Tester');
  // The chat not there yet, as on a slow line: nobody hears the bell until it says so with its counts.
  const d = await run(async () => {
    await B.until(() => window.HosChatNotify);
    const tell = window.dispatchEvent, asked = [];
    window.dispatchEvent = (e) => e.type === 'hos-open-notices' ? !!asked.push(1) : tell.call(window, e);
    B.one('.hos-band-bell').click();
    const before = HosChatNotify.noticesOpen();
    window.dispatchEvent = tell;
    HosChatNotify.refreshCounts();
    return { asked: asked.length, before, after: HosChatNotify.noticesOpen(), lit: B.one('.hos-band-bell').getAttribute('aria-expanded') };
  });
  assert.deepEqual(d, { asked: 1, before: false, after: true, lit: 'true' });
});

test('on the Chat page it opens the Notices in the page, and goes back', { skip }, async () => {
  const { run } = await open('/chat', 1600, 'Tester');
  const d = await run(async () => {
    const bell = B.one('.hos-band-bell');
    bell.click();
    const there = await B.until(() => bell.getAttribute('aria-expanded') === 'true');
    const out = { there, notices: HosChatNotify.noticesOpen(), box: B.box() };
    sessionStorage.setItem('hos_chat_from', '/notes');
    setTimeout(() => bell.click(), 50);
    return out;
  });
  assert.deepEqual(d, { there: true, notices: true, box: false });
  let where = '';
  for (let i = 0; i < 40 && where !== '/notes'; i++) { await new Promise((r) => setTimeout(r, 100)); where = await run(() => location.pathname).catch(() => ''); }
  assert.equal(where, '/notes', 'back to the page Chat was opened from');
});
