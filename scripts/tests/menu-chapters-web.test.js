// The website's Menu page with the four corners (docs/design/navigation-redesign.md 13.19, 2026-12-18):
// web/pages/menu-app.js run whole on the shell's own window.hosNav (wip-shell-harness.js), as the
// /menu page loads them. The corners have no Menu button (the operator: "the life menu is still
// showing redundant buttons"), so the Menu's chapters after the pages, Help and How buttons show,
// close the table of contents of the realm data/gui/navigation.json gives them (System's), as the
// desktop's src/gui/pages/menu/mod.rs `list` does.
//
// Run: node --test scripts/tests/menu-chapters-web.test.js
//
// What it proves:
//  1. On System's table of contents (/menu#system) Help and How buttons show are there; on Life's they
//     are hidden; on /menu with no realm both show; moving between them by the address's #part
//     (hashchange) shows and hides them in place.
//  2. Without the corners (the one-row bar's Menu page) both show on every page of the Menu.
//  3. With the corners the page has no "You are here" line (its heading names the realm, its corner
//     is lit; the operator's screen read "You are here: Humanity · Chat" over Play's pages); without
//     them it says where you were.
//
// Seen red 2026-12-18 with HOS_WEB_DIR at main's copy of web/ (every chapter on every realm): "on
// Life's, neither", actual { help: false, how_buttons_show: false }.
// 3 seen red 2026-12-19 on main's menu-app.js (the line naming the page it was opened over): "#play:
// no line with the corners".
//  4. On a phone showing the realms (13.21, the operator, 2026-12-19: "even when using the mobile menu
//     so the four corners is at least partly on the web"): the list stands under the four realms as
//     buttons in the corners' order, the one listed lit; a button lists its realm in place (the
//     address's #part replaced, not added to the history); with the rows chosen, or on a computer,
//     no buttons. Seen red 2026-12-19 on main's menu-app.js: "a phone: four realm buttons", 0 !== 4.

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const { loadShell } = require('./wip-shell-harness.js');
const vm = require('node:vm');

const SETTINGS = 'humanity_settings';
const NAV = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'gui', 'navigation.json'), 'utf8'));

/** The Menu page at `hash` with the top bar `bar` (none chosen when undefined): the shell, then
 *  menu-app.js in the same window. `phone`: on a screen as narrow as a phone's. */
function menuPage(bar, hash, phone) {
  const local = bar === undefined ? {} : { [SETTINGS]: { nav_top_bar: bar } };
  const shell = loadShell({ icons: true, path: '/menu', hash, phone, local });
  const doc = shell.ctx.document;
  const own = { 'menu-chapters': doc.createElement('div'), 'menu-here': doc.createElement('p'), 'menu-back': doc.createElement('button') };
  doc.getElementById = (id) => own[id] || null;
  vm.runInContext(fs.readFileSync(path.join(WEB, 'pages', 'menu-app.js'), 'utf8'), shell.ctx, { filename: 'menu-app.js' });
  /** Each chapter after the pages, by its id, with whether it is hidden now. */
  const after = () => Object.fromEntries(NAV.menu.chapters_after.map((c) => {
    const sec = shell.appended.find((e) => e.id === 'menu-' + c.id);
    assert.ok(sec, c.id + ': its chapter is drawn');
    return [c.id, !!sec.hidden];
  }));
  const go = (h) => { shell.ctx.location.hash = h; shell.fire('hashchange'); };
  // A replaced address: the #part changed in place, as the realm buttons do (not a new history step).
  const replaced = [];
  shell.ctx.location.replace = (h) => { replaced.push(h); go(h); };
  shell.replaced = replaced;
  return { shell, after, go, here: own['menu-here'] };
}

test('with the corners, Help and How buttons show close System\'s table of contents alone', () => {
  const ids = NAV.menu.chapters_after.map((c) => c.id);
  assert.deepStrictEqual(NAV.menu.chapters_after.map((c) => c.realm), ids.map(() => 'system'), 'the file gives both to System');
  const page = menuPage('Corners', '#system');
  const shown = (hidden) => Object.fromEntries(ids.map((id) => [id, hidden]));
  assert.deepStrictEqual(page.after(), shown(false), 'on System\'s table of contents both show');
  page.go('#life');
  assert.deepStrictEqual(page.after(), shown(true), 'on Life\'s, neither');
  page.go('');
  assert.deepStrictEqual(page.after(), shown(false), 'with every realm listed, both');
  page.go('#system');
  assert.deepStrictEqual(page.after(), shown(false), 'and back on System\'s, both again');
  assert.deepStrictEqual(menuPage('Corners', '#play').after(), shown(true), 'opened on Play\'s, neither');
});

test('without the corners every chapter shows', () => {
  const ids = NAV.menu.chapters_after.map((c) => c.id);
  assert.deepStrictEqual(menuPage('menu', '#life').after(), Object.fromEntries(ids.map((id) => [id, false])), 'the one-row bar\'s Menu shows them all');
});

test('with the corners no "You are here" line; without them it says where you were', () => {
  for (const hash of ['#play', '#system', '']) {
    const here = menuPage('Corners', hash).here;
    assert.ok(here.hidden && !here.textContent, hash + ': no line with the corners');
  }
  for (const bar of ['menu', 'rows']) {
    const here = menuPage(bar, '').here;
    assert.ok(!here.hidden && /^You are here: /.test(here.textContent), bar + ': the line says where you were, got ' + JSON.stringify(here.textContent));
  }
});

test('on a phone showing the realms the Menu opens under the four realms, in the corners\' order', () => {
  const buttons = (page) => page.shell.appended.filter((e) => String(e.className || '').split(/\s+/).includes('menu-realm-btn'));
  for (const bar of [undefined, 'Corners']) {
    const page = menuPage(bar, '#life', true);
    const four = buttons(page);
    assert.strictEqual(four.length, 4, (bar || 'nothing chosen') + ', a phone: four realm buttons');
    assert.deepStrictEqual(four.map((b) => [b.attrs['data-corner'], b.href]), [['top_left', '#life'], ['top_right', '#system'], ['bottom_left', '#play'], ['bottom_right', '#society']], 'in the corners\' order');
    assert.deepStrictEqual(four.map((b) => b.className.includes('menu-realm-lit')), [true, false, false, false], 'Life, the realm listed, lit');
    assert.strictEqual(four[0].attrs['aria-current'], 'true', 'and said so');
    assert.ok(four.every((b) => b.style['--realm'] && b.attrs['data-tip-desc']), 'each in its realm\'s colour, with its hint');
    // Play's pressed: Play listed in place, its button lit now.
    four[2].listeners.click.forEach((f) => f({ button: 0, preventDefault() {} }));
    assert.deepStrictEqual(page.shell.replaced, ['#play'], 'a button lists its realm in place');
    const again = buttons(page).slice(-4);
    assert.deepStrictEqual(again.map((b) => b.className.includes('menu-realm-lit')), [false, false, true, false], 'Play lit now');
  }
  assert.strictEqual(buttons(menuPage('rows', '#life', true)).length, 0, 'the rows chosen on a phone: no realm buttons');
  assert.strictEqual(buttons(menuPage('Corners', '#life', false)).length, 0, 'a computer: its corners, no buttons');
});
