// The website's footer (web/shared/shell.js, .site-footer: the licence, GitHub, the mirror, Privacy,
// the content policy) never stands over a page it was not asked to (2026-12-20).
//
// Seen on a phone: its band, 151 px tall at 412 wide, lay over the bottom of the Menu and Settings
// pages. Two causes, both in the shell, so both on every page:
//  - it was built OPEN and folded a moment later, on a timer, so it stood over the page while the
//    page loaded (longest where the page had most to do);
//  - opened on purpose, the page kept room for the warning strip only, so the end of a page, and
//    every window-tall page box, ran on under it.
// Now it is built folded (or open, as the person left it), and while open its height is
// --hos-foot-h, part of --hos-bottom-h, the room every page keeps clear
// (scripts/tests/wip-strip-room-web.test.js holds every rule to it). The browser's own measure of it
// at 412 px is scripts/phone-web.js's COVER (`just verify-phone-web`).
//
// Run: node --test scripts/tests/site-footer-web.test.js   (listed in `just rig-tests`)
// HOS_WEB_DIR points it at another copy of web/: how it was seen red, on the website as it stood
// (e446067dc), all four failing: "no timer folds the footer later", "its tab says it is open and folds
// it" (built open with a folded tab, folded a moment later), the blocked storage's footer built open,
// and "once the page is read, one spacer goes at its end" (the spacer was the strip's alone).

const test = require('node:test');
const assert = require('node:assert');
const H = require('./wip-shell-harness.js');
const PW = require('../phone-web.js');
const skip = require('../browser-webrtc.js').findBrowser() ? false : 'no browser found here';

/** Load the shell on a phone's screen (412 px: matchMedia answers the phone width), as a page does. */
function phone(opts = {}) {
  const page = H.loadShell(Object.assign({ phone: true, path: '/pages/menu.html' }, opts));
  const footer = page.appended.find((c) => c && c.id === 'site-footer');
  assert.ok(footer, 'the shell builds the footer');
  const tab = footer.querySelector('#footer-toggle');
  const press = () => (tab.listeners.click || []).forEach((f) => f({ type: 'click' }));
  return { page, footer, tab, press };
}

test('1. a new visitor\'s footer is built folded, before anything else runs (a phone, 412 px)', () => {
  const { page, footer } = phone();
  // Nothing has run but the shell itself: no timer, no event. The footer must already be folded.
  assert.strictEqual(page.timers.filter((t) => String(t.f).includes('collapsed')).length, 0, 'no timer folds the footer later');
  assert.deepStrictEqual(String(footer.className).split(/\s+/).sort(), ['collapsed', 'site-footer'], 'a new visitor\'s footer is built folded');
  assert.match(String(footer.innerHTML), /id="footer-toggle"[^>]*aria-expanded="false">▲<\/button>/, 'its tab says it is folded and opens it');
  assert.strictEqual(page.rootStyle['--hos-foot-h'], '0px', 'folded, it takes no room');
});

test('2. one the person opened is built open and keeps its room; its tab folds and opens it', () => {
  const { page, footer, tab, press } = phone({ local: { footer_collapsed: 'false' } });
  assert.strictEqual(String(footer.className), 'site-footer', 'built open, as it was left');
  assert.match(String(footer.innerHTML), /aria-expanded="true">▼<\/button>/, 'its tab says it is open and folds it');
  // The stand-in's elements are 26.4 px tall: the room is the footer's height, whole pixels up.
  assert.strictEqual(page.rootStyle['--hos-foot-h'], '27px', 'open, the page keeps the footer\'s height clear');
  press();
  assert.strictEqual(page.rootStyle['--hos-foot-h'], '0px', 'folded, the room goes');
  assert.strictEqual(page.local.get('footer_collapsed'), 'true', 'and folded is kept');
  assert.strictEqual(tab.textContent, '▲');
  assert.strictEqual(tab.attrs['aria-expanded'], 'false');
  press();
  assert.strictEqual(page.rootStyle['--hos-foot-h'], '27px', 'opened again, the room comes back');
  assert.strictEqual(page.local.get('footer_collapsed'), 'false');
  assert.strictEqual(tab.textContent, '▼');
  assert.strictEqual(tab.attrs['aria-expanded'], 'true');
});

test('3. with storage blocked it is folded, and its tab still works', () => {
  const { page, footer, press } = phone({ blocked: true });
  assert.deepStrictEqual(String(footer.className).split(/\s+/).sort(), ['collapsed', 'site-footer']);
  assert.strictEqual(page.rootStyle['--hos-foot-h'], '0px');
  press();
  assert.strictEqual(page.rootStyle['--hos-foot-h'], '27px', 'it opens though nothing can be kept');
});

test('4. the spacer goes last on every page, the warning strip or not', () => {
  for (const version of ['0.1547.0', '1.0.0']) {
    const { page } = phone({ version });
    const spacers = () => page.appended.filter((c) => c && c.className === 'hos-bottom-spacer');
    assert.strictEqual(spacers().length, 0, version + ': the spacer waits until the page has been read');
    page.readDone();
    assert.strictEqual(spacers().length, 1, version + ': once the page is read, one spacer goes at its end');
    assert.strictEqual(page.appended[page.appended.length - 1], spacers()[0], version + ': the spacer is the last thing on the page');
  }
});

test('5. on a phone the folded footer\'s tab stands in the warning strip, over no words and nothing of the page', { skip }, async () => {
  // 2026-12-22: in the middle of the screen, on top of the strip, it lay over two of the homepage's choices at
  // 375 x 812. Seen red on that page: "inside the strip, 320". And with one rule taken out at a time: "no slit of
  // the page between the strip and what stands on it", "/chat#joined keeps its buttons clear of the tab".
  const server = await PW.serve();
  const browser = await PW.openBrowser();
  const look = async (width, at, mute, beside) => {
    const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
    const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
    await browser.cdp('Page.enable', {}, sessionId);
    await PW.emulate(browser.cdp, sessionId, width, 812);
    // Kept across the page's loads: what the browser reports as an error, which the shell shows in a red bar.
    await browser.cdp('Page.addScriptToEvaluateOnNewDocument', { source: "window.__wrong = []; addEventListener('error', (e) => { if (e.message) window.__wrong.push(e.message); });" }, sessionId);
    const go = async () => {
      await browser.cdp('Page.navigate', { url: 'about:blank' }, sessionId); // an address that differs by its # alone loads nothing
      await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}${at}` }, sessionId);
      for (let i = 0; i < 100; i++) { try { if (await run(() => document.readyState === 'complete' && !!document.getElementById('footer-toggle'))) return; } catch (e) { /* not there yet */ } await new Promise((r) => setTimeout(r, 100)); }
      throw new Error('the footer was never built');
    };
    await go();
    if (beside) await run(() => { localStorage.setItem('humanity_name', 'Tester'); localStorage.setItem('humanity_onboarding_done', '1'); }); // past the chat's welcome step
    if (beside && !mute) await go();
    if (mute) { await run(() => localStorage.setItem('hos_wip_mute', JSON.stringify({ version: String(window.__HOS_WEB_VERSION), until: Date.now() + 86400000 }))); await go(); }
    if (beside) for (let i = 0; i < 100 && !(await run((s) => !!document.querySelector(s), beside)); i++) await new Promise((r) => setTimeout(r, 100));
    const got = await run(async (beside) => {
      const footer = document.getElementById('site-footer');
      // The slide, waited out rather than timed: a busy computer starts it late.
      const still = async () => { for (let i = 0; i < 3; i++) await new Promise((r) => requestAnimationFrame(() => setTimeout(r, 30))); await Promise.all(footer.getAnimations().map((a) => a.finished.catch(() => {}))); };
      await document.fonts.ready; await still();
      const tab = document.getElementById('footer-toggle'), strip = document.getElementById('hos-wip-strip'), box = (e) => { const r = e.getBoundingClientRect(); return { l: Math.round(r.left), t: Math.round(r.top), r: Math.round(r.right), b: Math.round(r.bottom) }; };
      const hit = (a, b) => a.l < b.r && b.l < a.r && a.t < b.b && b.t < a.b;
      const onTop = () => { const r = box(tab); return tab.contains(document.elementFromPoint((r.l + r.r) / 2, (r.t + r.b) / 2)); };
      const words = [], walk = document.createTreeWalker(strip, NodeFilter.SHOW_TEXT);
      while (walk.nextNode()) { const range = document.createRange(); range.selectNodeContents(walk.currentNode); for (const r of range.getClientRects()) if (r.width && walk.currentNode.data.trim()) words.push({ l: r.left, t: r.top, r: r.right, b: r.bottom }); }
      const folded = box(tab), out = { width: innerWidth, bar: document.documentElement.dataset.topbar, folded, strip: strip.hidden ? null : box(strip), foldedOnTop: onTop(), words: words.filter((w) => hit(folded, w)).length };
      if (beside) out.beside = [...document.querySelectorAll(beside)].map((e) => ({ id: e.id || e.textContent.trim(), box: box(e), under: hit(folded, box(e)) }));
      tab.click(); await still();
      out.slit = strip.hidden ? 0 : strip.getBoundingClientRect().top - (innerHeight - parseFloat(getComputedStyle(document.documentElement).getPropertyValue('--hos-wip-h')));
      Object.assign(out, { open: box(tab), footer: box(footer), openOnTop: onTop(), links: getComputedStyle(footer.querySelector('.footer-links')).visibility });
      tab.click(); await still();
      return Object.assign(out, { again: box(tab), wrong: window.__wrong });
    }, beside);
    await browser.cdp('Target.closeTarget', { targetId });
    // Seen red 2026-12-22 when a script in the strip's own size watcher made it whole pixels tall: "ResizeObserver loop
    // completed with undelivered notifications.", a red bar over the chat.
    assert.deepStrictEqual(got.wrong, [], at + ' at ' + width + ' reports no error');
    return got;
  };
  try {
    for (const width of [320, 375, 412]) {
      const d = await look(width, '/');
      const says = width + ': ' + JSON.stringify(d);
      assert.strictEqual(d.bar, 'menu', says);
      assert.ok(d.strip && d.folded.t >= d.strip.t && d.folded.b <= d.strip.b && d.folded.r <= width, 'inside the strip, ' + says);
      assert.ok(d.words === 0 && d.foldedOnTop, 'over none of its words, and it can be pressed, ' + says);
      assert.ok(d.folded.r - d.folded.l >= 44 && d.folded.b - d.folded.t >= 44, 'a finger\'s size, ' + says);
      assert.ok(Math.abs(d.open.b - d.footer.t) <= 1 && Math.abs(d.footer.b - d.strip.t) <= 1 && d.openOnTop && d.links === 'visible', 'open, it stands on the footer, and the footer on the strip, ' + says);
      assert.ok(Math.abs(d.slit) < 0.01, 'no slit of the page between the strip and what stands on it, ' + says);
      assert.deepStrictEqual(d.again, d.folded, 'folded again, back in the strip, ' + says);
    }
    for (const mute of [false, true]) for (const [at, beside] of [['/settings', '#settings-action-bar button'], ['/chat#joined', '#send-btn']]) {
      const d = await look(375, at, mute, beside);
      assert.ok(d.beside.length && d.beside.every((b) => !b.under && b.box.b > b.box.t), at + ' keeps its buttons clear of the tab: ' + JSON.stringify(d));
    }
    const muted = await look(375, '/how-to', true);
    assert.ok(muted.strip === null && muted.folded.r === 375 && muted.folded.b === 812 && muted.foldedOnTop, 'with the strip muted, the bottom right corner: ' + JSON.stringify(muted));
  } finally { await browser.close(); server.close(); }
});

test('6. on a wide window the footer\'s tab stands in the bottom bar, folded and open, over none of the page', { skip }, async () => {
  // 2026-12-23, the operator's picture of Mission: standing on the bar's top edge, the tab lay over the words in the
  // middle of the page's end ("poverty, an[...]on"). Seen red with that rule put back, and with the open footer's and
  // the touch size's taken out: "inside the bottom bar, 1280", the same with the tab moving 103 px, "1024 by touch".
  const server = await PW.serve(), browser = await PW.openBrowser();
  try {
    for (const [width, touch] of [[1280, false], [1920, false], [2560, false], [1024, true], [800, false]]) {
      const { targetId } = await browser.cdp('Target.createTarget', { url: 'about:blank' });
      const { sessionId } = await browser.cdp('Target.attachToTarget', { targetId, flatten: true });
      const run = (fn, arg) => PW.run(browser.cdp, sessionId, fn, arg);
      await browser.cdp('Page.enable', {}, sessionId);
      if (touch) await PW.emulate(browser.cdp, sessionId, width, 900);
      else await browser.cdp('Emulation.setDeviceMetricsOverride', { width, height: 900, deviceScaleFactor: 1, mobile: false }, sessionId);
      const go = async () => {
        await browser.cdp('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/mission` }, sessionId);
        for (let i = 0; i < 600; i++) { try { if (await run(() => document.readyState === 'complete' && !!document.getElementById('footer-toggle'))) return; } catch (e) { /* not there yet */ } await new Promise((r) => setTimeout(r, 100)); }
        throw new Error('the footer was never built');
      };
      await go();
      const d = await run(async () => {
        const footer = document.getElementById('site-footer'), tab = document.getElementById('footer-toggle'), bar = document.getElementById('hos-corners-bottom');
        const box = (e) => { const r = e.getBoundingClientRect(); return { l: r.left, t: r.top, r: r.right, b: r.bottom }; };
        const hit = (a, b) => a.l < b.r && b.l < a.r && a.t < b.b && b.t < a.b;
        const frame = () => new Promise((r) => requestAnimationFrame(r));
        const still = async () => { for (let i = 0; i < 3; i++) { await frame(); await new Promise((r) => setTimeout(r, 30)); } await Promise.all([...footer.getAnimations(), ...tab.getAnimations({ subtree: true })].filter((a) => a.transitionProperty).map((a) => a.finished.catch(() => {}))); };
        const onTop = () => { const r = box(tab); return tab.contains(document.elementFromPoint((r.l + r.r) / 2, (r.t + r.b) / 2)); };
        const beside = () => [...bar.children].filter((e) => !e.classList.contains('hos-bar-gap') && e.offsetWidth && hit(box(tab), box(e))).map((e) => e.className);
        await document.fonts.ready; await still();
        const out = { topbar: document.documentElement.dataset.topbar, bar: box(bar), folded: box(tab), foldedOnTop: onTop(), beside: beside(), links: box(footer.querySelector('.footer-links')).t >= innerHeight };
        tab.click();
        out.moved = 0; // how far the tab goes while the footer slides
        for (let i = 0; i < 40; i++) { await frame(); out.moved = Math.max(out.moved, Math.abs(box(tab).t - out.folded.t)); }
        await still();
        Object.assign(out, { open: box(tab), openOnTop: onTop(), footer: box(footer) });
        localStorage.removeItem('footer_collapsed'); // the next width starts as a new visitor does
        return out;
      });
      const says = width + (touch ? ' by touch' : '') + ': ' + JSON.stringify(d);
      assert.strictEqual(d.topbar, 'corners', says);
      for (const at of [d.folded, d.open]) assert.ok(at.t >= d.bar.t && at.b <= d.bar.b, 'inside the bottom bar, ' + says);
      assert.ok(Math.abs((d.folded.t + d.folded.b) - (d.bar.t + d.bar.b)) <= 1, 'in the middle of it, ' + says);
      assert.deepStrictEqual(d.beside, [], 'over nothing else in the bar, ' + says);
      assert.ok(d.foldedOnTop && d.openOnTop, 'it can be pressed, ' + says);
      assert.ok(!touch || d.folded.b - d.folded.t >= 44, 'a finger\'s size, ' + says);
      assert.ok(d.links, 'folded, the footer is out of the window, ' + says);
      assert.ok(Math.abs(d.footer.b - d.bar.t) <= 1, 'open, the footer stands on the bar, ' + says);
      assert.ok(d.moved <= 1, 'the tab holds still while the footer slides, ' + says);
      await browser.cdp('Target.closeTarget', { targetId });
    }
  } finally { await browser.close(); server.close(); }
});
