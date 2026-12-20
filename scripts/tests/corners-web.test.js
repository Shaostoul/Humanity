// The website's four corners (docs/design/navigation-redesign.md 13.8 rung 8, built 2026-12-17):
// the mirror of the desktop app's src/gui/pages/menu/corners.rs, drawn by web/shared/shell.js from
// the realms of data/gui/navigation.json (scripts/gen-navigation.js writes them in as NAV_REALMS).
//
// Run: node --test scripts/tests/corners-web.test.js
//
// What it proves, with shell.js run whole as a page loads it (wip-shell-harness.js):
//  1. The choice: "corners" (or the desktop's "Corners") draws them on a computer's screen; a phone's
//     screen keeps its Menu bar, as the desktop app does on a phone (prefs.rs `top_bar`).
//  2. The realms are the file's, in its corners and colours, each group's pages the ones with a
//     website address, desktop-only pages opening /download marked as such.
//  3. Each corner is a link to its realm's table of contents (/menu#life), named and hinted from
//     en.json; the realm of the page on screen is lit (aria-current), and on the Menu the one its
//     #part names.
//  4. The clock's words are the language's form (realm.clock_format), in this computer's time or UTC
//     as Settings > Appearance > Time zone says.
//  5. The door opens /download with the website's own hint (the world is in the desktop app).
//  7. A realm holding few pages (realms.buttons_up_to, 13.18) shows them as buttons beside its
//     corner, A to Z, the desktop-only ones saying so, the keyboard going on into them; one page
//     opens at once; more keep the table of contents. Play holds three for it (`playHolding`: its own
//     pages first, then Life's), as the app's realm_buttons.rs `play_holding`: Play's lane folds its
//     own pages into one, which opens at once.
//  8. Life's section holds Back and Forward alone (13.19, the operator, 2026-12-18: "the life menu is
//     still showing redundant buttons"): no Menu button and no path with the corners (the one-row bar
//     keeps both), the arrows half as wide again as they are tall; the Menu's chapters close System's
//     table of contents, and a realm holding them keeps it however few pages it holds
//     (menu-chapters-web.test.js runs the Menu page itself).
//  9. Nothing chosen, the website's own is the four corners (13.21, the operator, 2026-12-19: "The app
//     is how the web should look"), and a phone's screen keeps the one-row bar with the realms in their
//     colours: the page's realm colour along the screen's edges (the tint, under the bar) and on the
//     line under the bar, and the Menu button opening the Menu on the page's realm (/menu#life). With
//     the rows or the one-row bar chosen, neither.
//  6. The folded footer leaves the window whole (2026-12-18, seen live in a browser: folded, it
//     showed through the bottom bar between Play and Society, its links cut by the window's edge),
//     its fold tab staying on the bar's top edge. The harness lays nothing out, so this reads the
//     stylesheet's own rules; the result was looked at in a browser.
//
// Its layout (the sections' slants, the bands, the tint) is CSS, checked by eye in a browser at the
// widths 13.8 names; HOS_WEB_DIR points the shell at another copy of web/ (how each part was seen red).
//
// Seen red 2026-12-17 on the shell as it stood before the corners (HOS_WEB_DIR at main's copy): all
// five, the first with "chosen on a computer: the four corners". 6 seen red 2026-12-18 on the shell
// before its fix ("no rule for :root[data-topbar=\"corners\"] .site-footer.collapsed"). 8 seen red
// 2026-12-18 on main's shell before 13.19: "no Menu button with the corners", 1 !== 0.
// 7's one page at the number 0 seen red 2026-12-19 on main's shell: "one page: at once, the number 0".
// 9 seen red 2026-12-19 on main's shell (the rows were the website's own): "nothing chosen, a
// computer: the four corners", 'rows' !== 'corners'.

const { test } = require('node:test');
const assert = require('node:assert');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const GEN = require(path.join(ROOT, 'scripts', 'gen-navigation.js'));
const { loadShell, EN, t } = require('./wip-shell-harness.js');

const NAV = JSON.parse(require('node:fs').readFileSync(GEN.NAV_PATH, 'utf8'));
const SETTINGS = 'humanity_settings';

/** Every element the shell made with `cls` among its classes. */
function made(shell, cls) {
  return shell.appended.filter((e) => String(e.className || '').split(/\s+/).includes(cls));
}

/**
 * Play holding `n` pages, for a test of a corner holding several: an `edit` for loadShell that
 * reshapes the realms shell.js was given (NAV_REALMS) before anything draws them. Its own pages first,
 * A to Z, then Life's to make up the number, moved out of Life, as the app's realm_buttons.rs
 * `play_holding`.
 */
function playHolding(n) {
  function held(realms, count) {
    var byWord = function (a, b) { return a.label.localeCompare(b.label); };
    var pagesOf = function (r) { return [].concat.apply([], r.groups.map(function (g) { return g.items; })).sort(byWord); };
    var play = realms.filter(function (r) { return r.corner === 'bottom_left'; })[0];
    var life = realms.filter(function (r) { return r.corner === 'top_left'; })[0];
    var own = pagesOf(play).slice(0, count);
    var lent = pagesOf(life).slice(0, count - own.length);
    life.groups.forEach(function (g) { g.items = g.items.filter(function (p) { return lent.indexOf(p) < 0; }); });
    play.groups = [{ id: 'held', label: play.groups[0].label, key: play.groups[0].key, items: own.concat(lent) }];
  }
  return (src) => {
    const at = /\n  var NAV_REALMS = \[[\s\S]*?\n  \];/;
    assert.ok(at.test(src), 'shell.js declares NAV_REALMS where playHolding looks for it');
    return src.replace(at, (whole) => whole + '\n  (' + held.toString() + ')(NAV_REALMS, ' + n + ');');
  };
}

/** The shell's own number of pages shown as buttons, `n` in place of the file's. */
const upTo = (n) => (src) => src.replace(/var NAV_REALM_BUTTONS_UP_TO = \d+;/, 'var NAV_REALM_BUTTONS_UP_TO = ' + n + ';');

/** A computer's page with the corners chosen (the desktop's spelling, as config.json keeps it). */
function cornersOn(opts = {}) {
  return loadShell(Object.assign({ icons: true, local: { [SETTINGS]: { nav_top_bar: 'Corners' } } }, opts));
}

test('the corners show on a computer when chosen, and never on a phone', () => {
  const shell = cornersOn();
  assert.strictEqual(shell.ctx.hosNav.topBar(), 'corners', 'chosen on a computer: the four corners');
  const phone = cornersOn();
  phone.ctx.matchMedia = () => ({ matches: true, addEventListener() {} });
  assert.strictEqual(phone.ctx.hosNav.topBar(), 'menu', 'chosen, on a phone\'s screen: the Menu bar (13.6)');
  const rows = loadShell({ local: { [SETTINGS]: { nav_top_bar: 'rows' } } });
  assert.strictEqual(rows.ctx.hosNav.topBar(), 'rows', 'the two rows stay the two rows');
  assert.strictEqual(made(rows, 'hos-corner').length, 0, 'no corners without the choice');
});

test('the realms are the file\'s, in its corners and colours', () => {
  const shell = cornersOn();
  // Plain data (the shell's arrays are another realm's, node:vm).
  const realms = JSON.parse(JSON.stringify(shell.ctx.hosNav.realms));
  assert.deepStrictEqual(
    realms.map((r) => [r.id, r.corner, r.colour]),
    NAV.realms.list.map((r) => [r.id, r.corner, '--' + r.colour.replace(/_/g, '-')]),
    'each realm in its corner, its colour the theme token\'s custom property'
  );
  const byId = new Map();
  for (const c of NAV.categories) { byId.set(c.id, c); for (const i of c.items || []) byId.set(i.id, i); }
  for (const o of NAV.outside || []) byId.set(o.id, o);
  for (const r of realms) {
    assert.strictEqual(r.label, GEN.word(EN, NAV.realms.list.find((x) => x.id === r.id).label), r.id + ': its words are en.json\'s');
    for (const g of r.groups) {
      assert.ok(g.items.length > 0, r.id + '/' + g.id + ': a group with no website page is left out');
      for (const i of g.items) {
        const entry = byId.get(i.id);
        assert.ok(entry, r.id + ': `' + i.id + '` is an entry of the file');
        if (entry.desktop_only) assert.deepStrictEqual([i.href, i.desktop], ['/download', true], i.id + ': a desktop page opens /download, marked');
        else assert.strictEqual(i.href, entry.web, i.id + ': its website address');
      }
    }
  }
});

test('each corner opens its realm, named and hinted, the page\'s realm lit', () => {
  // Notes is Life's (13.7).
  const shell = cornersOn({ path: '/notes' });
  const corners = made(shell, 'hos-corner');
  assert.deepStrictEqual(corners.map((c) => c.attrs['data-corner']).sort(), ['bottom_left', 'bottom_right', 'top_left', 'top_right'], 'four corners, one in each of the window\'s');
  for (const c of corners) {
    const r = shell.ctx.hosNav.realms.find((x) => x.corner === c.attrs['data-corner']);
    assert.strictEqual(c.attrs.href, '/menu#' + r.id, r.id + ': opens its table of contents');
    assert.strictEqual(c.attrs['aria-label'], t(r.key), r.id + ': named by its word');
    assert.strictEqual(c.attrs['data-tip-desc'], t(r.hintKey), r.id + ': its hint');
    const lit = String(c.className).includes('hos-lit');
    assert.strictEqual(lit, r.id === 'life', r.id + ': lit only where the page is (Notes is Life\'s)');
    assert.strictEqual(c.attrs['aria-current'] === 'true', r.id === 'life', r.id + ': said lit to a screen reader only there');
  }
  assert.strictEqual(shell.rootStyle['--hos-lit'], 'var(--realm-life)', 'the window\'s edges take Life\'s colour');
  // On the Menu, the realm its #part names; with none, no realm is lit (every page is listed).
  assert.strictEqual(cornersOn({ path: '/menu', hash: '#society' }).ctx.hosNav.litRealm(), 'society');
  assert.strictEqual(cornersOn({ path: '/menu' }).ctx.hosNav.litRealm(), '');
  // Settings is System's.
  assert.strictEqual(cornersOn({ path: '/settings' }).ctx.hosNav.litRealm(), 'system');
});

test('the clock says the date and time in the language\'s form, in this computer\'s time or UTC', () => {
  const at = new Date(Date.UTC(2026, 11, 17, 3, 4, 5));
  const utc = cornersOn({ local: { [SETTINGS]: { nav_top_bar: 'corners', timestamp_zone: 'utc' } } });
  const words = t('realm.clock_format', { year: '2026', month: '12', day: '17', hour: '03', minute: '04', second: '05' });
  assert.strictEqual(words, '2026:12:17:03:04:05', 'the operator\'s YYYY:MM:DD:HH:MM:SS in English');
  // In UTC it says so (2026-12-17: the operator\'s zone was UTC and nothing on the clock said why it read the next day).
  assert.strictEqual(utc.ctx.hosNav.clockWords(at), t('realm.clock_utc', { time: words }), 'in UTC, UTC after the time');
  assert.strictEqual(utc.ctx.hosNav.clockWords(at), '2026:12:17:03:04:05 UTC');
  const local = cornersOn();
  const two = (n) => String(n).padStart(2, '0');
  assert.strictEqual(local.ctx.hosNav.clockWords(at), [at.getFullYear(), two(at.getMonth() + 1), two(at.getDate()), two(at.getHours()), two(at.getMinutes()), two(at.getSeconds())].join(':'), 'this computer\'s time by default');
  const clock = made(local, 'hos-band-clock')[0];
  assert.ok(clock, 'the clock stands on Life\'s end');
  assert.deepStrictEqual([clock.attrs.href, clock.attrs['data-tip-desc']], ['/calendar', t('realm.clock_hint')], 'it opens the Calendar, and says so');
});

test('the door opens the download page, with the website\'s own hint', () => {
  const shell = cornersOn();
  const door = made(shell, 'hos-band-door')[0];
  assert.ok(door, 'the door stands on Play\'s end');
  assert.strictEqual(door.attrs.href, '/download', 'the world is in the desktop app');
  assert.strictEqual(door.attrs['aria-label'], t('realm.door_label'));
  assert.strictEqual(door.attrs['data-tip-desc'], t('realm.door_hint_web'));
  assert.notStrictEqual(t('realm.door_hint_web'), t('realm.door_hint'), 'not the desktop\'s words, which promise the world itself');
});

/** A click on a corner as a pointer makes it (`keys`: as Enter on the link makes it, no pointer). */
function press(el, keys) {
  const ev = { button: 0, detail: keys ? 0 : 1, prevented: false, stopped: false, preventDefault() { this.prevented = true; }, stopPropagation() { this.stopped = true; } };
  (el.listeners.click || []).forEach((f) => f(ev));
  return ev;
}

/**
 * A REALM HOLDING FEW PAGES SHOWS THEM AS BUTTONS BESIDE ITS CORNER (13.18, the operator, 2026-12-18:
 * "just have two to four buttons on the play button"). The number is the file's, written in by
 * gen-navigation.js. With Play holding three pages (`playHolding`) and a number that takes them in,
 * a press shows them beside the corner, over the bottom
 * bar, A to Z, desktop-only pages saying so, and from the keyboard the first takes it. One page opens
 * at once. Seen red 2026-12-18 on the shell without its realm buttons: "the file's number is written
 * in" (NAV_REALM_BUTTONS_UP_TO undefined).
 */
test('a realm holding few pages shows them as buttons beside its corner', () => {
  const shipped = cornersOn({ path: '/notes' });
  assert.strictEqual(shipped.ctx.hosNav.realmButtonsUpTo, NAV.realms.buttons_up_to, 'the file\'s number is written in');
  const playCorner = (shell) => made(shell, 'hos-corner').find((c) => c.attrs['data-corner'] === 'bottom_left');
  // Play holding three, and a number that takes them in.
  const three = (src) => upTo(3)(playHolding(3)(src));
  const play = cornersOn({ path: '/notes', edit: three }).ctx.hosNav.realms.find((r) => r.corner === 'bottom_left');
  const pages = play.groups.flatMap((g) => g.items);
  assert.strictEqual(pages.length, 3, 'Play holds the three it was given');
  const onScreen = pages.find((p) => !p.desktop && p.href !== '/download') || pages.find((p) => !p.desktop);
  const here = onScreen ? onScreen.href : '/notes';
  const few = cornersOn({ path: here, edit: three });
  const corner = playCorner(few);
  assert.strictEqual(corner.attrs['aria-haspopup'], 'true', 'said to a screen reader as opening a list');
  assert.strictEqual(corner.attrs['aria-expanded'], 'false', 'closed until pressed');
  const ev = press(corner, true);
  assert.ok(ev.prevented && ev.stopped, 'the press opens the list, not the table of contents');
  const pop = made(few, 'hos-realm-pop').pop();
  assert.ok(pop && pop.hidden === false, 'the list is open');
  assert.strictEqual(pop.attrs['data-realm'], play.id);
  assert.strictEqual(corner.attrs['aria-expanded'], 'true', 'said open');
  assert.ok(pop.style.bottom && pop.style.left, 'over the bottom bar, along the window\'s left edge: ' + JSON.stringify(pop.style));
  const items = made(few, 'hos-realm-pop-item');
  assert.strictEqual(items.length, pages.length, 'every page of Play, once');
  const words = items.map((i) => i.attrs['data-tip']);
  assert.deepStrictEqual(words, words.slice().sort((a, b) => a.localeCompare(b)), 'A to Z: ' + words.join(', '));
  for (const i of items) {
    const p = pages.find((x) => t(x.key) === i.attrs['data-tip'] || x.label === i.attrs['data-tip']);
    assert.ok(p, i.attrs['data-tip'] + ' is one of Play\'s pages');
    assert.strictEqual(i.attrs.href, p.href, i.attrs['data-tip'] + ' opens its page');
    assert.strictEqual(i.attrs['data-tip-desc'], p.desktop ? t('nav.in_desktop_app_hint') : t(p.hintKey), i.attrs['data-tip'] + ': its hint');
    // A desktop-only page opens /download, which is no page of its own (shell.js marks only a website page).
    assert.strictEqual(i.attrs['aria-current'] === 'page', !p.desktop && p.href === here, i.attrs['data-tip'] + ': marked only as the page on screen');
  }
  const where = made(few, 'hos-realm-pop-where');
  assert.strictEqual(where.length, pages.filter((p) => p.desktop).length, 'each desktop-only page says where it is');
  // One page opens at once; none, or more than the number, the table of contents.
  const one = { groups: [{ items: [{ href: '/play', key: 'nav.play', label: 'Play' }] }] };
  assert.strictEqual(few.ctx.hosNav.realmOpens(one).kind, 'page', 'one page: at once');
  assert.strictEqual(few.ctx.hosNav.realmOpens({ groups: [] }).kind, 'contents', 'none: the table of contents');
  // Whatever the number (2026-12-19): one page still opens at once with buttons off.
  const off = cornersOn({ path: '/notes', edit: (src) => upTo(0)(playHolding(3)(src)) });
  assert.strictEqual(off.ctx.hosNav.realmOpens(one).kind, 'page', 'one page: at once, the number 0');
  assert.strictEqual(off.ctx.hosNav.realmOpens(off.ctx.hosNav.realms.find((r) => r.corner === 'bottom_left')).kind, 'contents', 'the number 0: more than one page keeps the table of contents');
});

test('Life\'s section holds Back and Forward alone, and System holds the Menu\'s chapters', () => {
  const shell = cornersOn({ path: '/notes' });
  assert.strictEqual(made(shell, 'hos-bar-back').length, 1, 'Back');
  assert.strictEqual(made(shell, 'hos-bar-forward').length, 1, 'Forward');
  assert.strictEqual(made(shell, 'hos-bar-menu').length, 0, 'no Menu button with the corners');
  assert.strictEqual(made(shell, 'hos-crumbs').length, 0, 'no path with the corners');
  const row = loadShell({ icons: true, path: '/notes', local: { [SETTINGS]: { nav_top_bar: 'menu' } } });
  assert.strictEqual(made(row, 'hos-bar-menu').length, 1, 'the one-row bar keeps its Menu button');
  assert.strictEqual(made(row, 'hos-crumbs').length, 1, 'and its path');
  const css = require('node:fs').readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8').replace(/\r\n/g, '\n');
  assert.match(css, /\.hos-sec\[data-corner="top_left"\] \.hos-bar-back, \.hos-sec\[data-corner="top_left"\] \.hos-bar-forward \{ min-width: calc\(\(var\(--hos-cb-h\) - 12px\) \* 1\.5\); \}/, 'the arrows half as wide again as they are tall (bar.rs ARROW_WIDE)');
  for (const c of NAV.menu.chapters_after) {
    const mine = shell.ctx.hosNav.chapters.find((x) => x.id === c.id);
    assert.strictEqual(mine.realm, c.realm || '', c.id + ': the file\'s realm is written in');
  }
  const many = cornersOn({ path: '/notes', edit: (s) => s.replace(/var NAV_REALM_BUTTONS_UP_TO = \d+;/, 'var NAV_REALM_BUTTONS_UP_TO = 1000;') });
  const realm = (id) => many.ctx.hosNav.realms.find((r) => r.id === id);
  assert.strictEqual(many.ctx.hosNav.realmOpens(realm('system')).kind, 'contents', 'System holds the chapters: it keeps its table of contents');
  assert.strictEqual(many.ctx.hosNav.realmOpens(realm('life')).kind, 'buttons', 'Life holds none: with room for its pages, buttons');
});

test('the folded footer leaves the window whole, its fold tab on the bottom bar', () => {
  const css = require('node:fs').readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8').replace(/\r\n/g, '\n');
  /** The declarations of the rule written exactly as `sel { ... }` in the shell's stylesheet. */
  const rule = (sel) => {
    const i = css.indexOf(sel + ' {');
    assert.ok(i >= 0, 'no rule for ' + sel);
    return css.slice(i + sel.length, css.indexOf('}', i));
  };
  // The footer stands on the bar along the bottom: --hos-wip-h, which the corners set to the bar's
  // height. In the rows the opaque warning strip covers it folded; here the bar's middle is
  // see-through, so folded it must go down its own height AND the bar's.
  assert.match(rule('    .site-footer'), /bottom:\s*var\(--hos-wip-h/, 'the footer stands on the bottom bar');
  assert.match(rule('    :root[data-topbar="corners"]'), /--hos-wip-h:\s*var\(--hos-cb-h\)/, 'the corners\' bar is what it stands on');
  const folded = rule(':root[data-topbar="corners"] .site-footer.collapsed');
  assert.match(folded, /transform:\s*translateY\(calc\(100% \+ var\(--hos-wip-h(, 0px)?\)\)\)/,
    'folded: its top at the window\'s bottom edge, nothing of it in the bar\'s gap');
  const tab = rule(':root[data-topbar="corners"] .site-footer.collapsed .footer-toggle');
  assert.match(tab, /bottom:\s*calc\(100% \+ var\(--hos-wip-h(, 0px)?\)\)/, 'its fold tab stays on the bar\'s top edge, to unfold it');
});

test('nothing chosen: the corners on a computer, the realms in their colours on a phone', () => {
  const own = loadShell({ icons: true, path: '/notes' });
  assert.strictEqual(own.ctx.hosNav.topBar(), 'corners', 'nothing chosen, a computer: the four corners');
  assert.strictEqual(own.html.attrs['data-topbar'], 'corners', 'and drawn');
  assert.strictEqual(made(own, 'hos-corner').length, 4, 'all four');
  const phone = loadShell({ icons: true, path: '/notes', phone: true });
  assert.strictEqual(phone.ctx.hosNav.topBar(), 'menu', 'nothing chosen, a phone: the one-row bar (13.6)');
  assert.ok(phone.ctx.hosNav.realmsOn(), 'with the realms');
  assert.strictEqual(phone.html.attrs['data-realms'], 'on', 'marked for the stylesheet');
  assert.strictEqual(made(phone, 'hos-corner').length, 0, 'no corners on a phone');
  assert.strictEqual(made(phone, 'hos-corners-ground').length + made(phone, 'hos-corners-bottom').length, 0, 'nor their ground or bottom bar');
  const tints = made(phone, 'hos-corners-tint');
  assert.ok(tints.length && tints.every((x) => !x.hidden), 'the page\'s tint, shown');
  assert.strictEqual(phone.rootStyle['--hos-lit'], 'var(--realm-life)', 'in Life\'s colour on Notes');
  assert.strictEqual(phone.html.attrs['data-realm-lit'], 'life', 'the line under the bar too');
  // The Menu button opens the Menu on the page's realm.
  phone.ctx.hosNav.openMenu();
  assert.strictEqual(phone.ctx.location.href, '/menu#life', 'the Menu opens on Life');
  // The rules that place the tint under the bar and colour the line.
  const css = require('node:fs').readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8').replace(/\r\n/g, '\n');
  assert.match(css, /:root\[data-topbar="menu"\]\[data-realms\] \.hos-corners-tint \{ top: var\(--hos-nav-h/, 'the tint starts under the bar');
  assert.match(css, /:root\[data-topbar="menu"\]\[data-realm-lit\] \.nav-separator \{ animation: none; background: var\(--hos-lit\)/, 'the line in the realm\'s colour');
  for (const bar of ['rows', 'menu']) {
    const chosen = loadShell({ icons: true, path: '/notes', phone: true, local: { [SETTINGS]: { nav_top_bar: bar } } });
    assert.ok(!chosen.ctx.hosNav.realmsOn(), bar + ' chosen: no realms');
    assert.strictEqual(chosen.html.attrs['data-realms'], undefined, bar + ' chosen: not marked');
    assert.strictEqual(made(chosen, 'hos-corners-tint').length, 0, bar + ' chosen: no tint');
    chosen.ctx.hosNav.openMenu();
    assert.strictEqual(chosen.ctx.location.href, '/menu', bar + ' chosen: the Menu with every page');
  }
});
