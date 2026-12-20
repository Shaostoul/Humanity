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
