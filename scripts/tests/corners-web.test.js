// The website's four corners (docs/design/navigation-redesign.md 13.8 rung 8, built 2026-12-17):
// the mirror of the desktop app's src/gui/pages/menu/corners.rs, drawn by web/shared/shell.js from
// the realms of data/gui/navigation.json (scripts/gen-navigation.js writes them in as NAV_REALMS).
//
// Run: node --test scripts/tests/corners-web.test.js
//
// What it proves, with shell.js run whole as a page loads it (wip-shell-harness.js):
//  1. The choice: "corners" (or the desktop's "Corners") draws them on a computer's screen; a phone's
//     screen keeps its Menu bar, as the desktop app does on a phone (prefs.rs `top_bar`).
//  2. The realms are the file's, in its corners and colours, each group's pages the desktop's: those
//     with a website address as they are, those the desktop has and the website does not opening
//     /download marked as such, those neither app has built left out (as the desktop does).
//  3. Each corner is a link to its realm's own page (13.22: Life's Profile, System's Settings,
//     Play's Avatar, Society's Humanity), named and hinted from en.json (its corner hint); the realm of
//     the page on screen is lit (aria-current), and on the Menu the one its #part names.
//  4. The clock's words are the language's form (realm.clock_format), in this computer's time or UTC
//     as Settings > Appearance > Time zone says.
//  5. The door opens /download with the website's own hint (the world is in the desktop app).
//  7. A corner opens its realm's own page, never a submenu (13.22, 2026-12-21, the operator: "Instead
//     of clicking on life and going to a submenu, just go to the life page with its data and what
//     not"); with the words slanted (no row in the bar), its table of contents, or its one page.
// 10. With the words level (the shipped style), every realm's pages stand as buttons in its section
//     after its corner (13.22: "Let's add all the buttons for the four corners menus to their
//     respective spot"), in the file's order (the operator's for Play's: "Avatar · Home · Colony ·
//     Market"), More after them where the realm holds the Menu's chapters (System) or not every page
//     fits; in up to realms.rows_up_to rows, the names giving way to the icons alone before the rest
//     go to More (hosNav.cornerBlock, the arithmetic, as corners.rs's); the door on Play's end leans
//     as Play's end does ("it's flipped wrong"). Play holds three for the order (`playHolding`: its
//     own pages first, then Life's, the second argument turning them round so no alphabet gives it).
//  8. Life's section holds Back and Forward alone (13.19, the operator, 2026-12-18: "the life menu is
//     still showing redundant buttons"): no Menu button and no path with the corners (the one-row bar
//     keeps both), the arrows half as wide again as they are tall; the Menu's chapters close System's
//     table of contents, so System's buttons always end in More, which opens it
//     (menu-chapters-web.test.js runs the Menu page itself).
// 12. A page others are folded into (13.23, the operator, 2026-12-21, of the 45 buttons made 27: "Fold
//     them all") has a strip across it, a link for each by its own name; and the corners' buttons are
//     their icons alone unless "How buttons show" says otherwise ("I actually like the one with the
//     with small texture"), a choice of their own.
// 11. A bar's two corners share its width (hosNav.shareBar): names for both where they fit, the
//     cheaper giving way first, the clock keeping its room until a page would lose its button; in the
//     app's own numbers (corners_tests.rs a_bars_two_corners_share_its_width).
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
// computer: the four corners", 'rows' !== 'corners'. 10 seen red 2026-12-20 on main's shell: "Play's
// pages stand in its section" (no .hos-corner-pages). 7 and 10 as they are now seen red 2026-12-20 on
// main's shell (Play's corner a list, or its triangle a mark with its word left out): "a corner
// holding few pages says no list", "Play's corner is a link, as Life's". 3, 7, 10, 11, 8 and 6 as
// they are now (13.22) seen red 2026-12-21 on main's shell: "life: opens its own page, profile"
// ('/menu#life'), "life's 16 pages stand in its section", no hosNav.cornerBlock or shareBar,
// "System's corner opens Settings", "the corners' bar is what it stands on, as many rows tall as its
// taller section".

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
 * `play_holding`; `reversed`, Z to A (an order no alphabet gives, as the operator's for Play's).
 */
function playHolding(n, reversed) {
  function held(realms, count, back) {
    var byWord = function (a, b) { return a.label.localeCompare(b.label); };
    var pagesOf = function (r) { return [].concat.apply([], r.groups.map(function (g) { return g.items; })).sort(byWord); };
    var play = realms.filter(function (r) { return r.corner === 'bottom_left'; })[0];
    var life = realms.filter(function (r) { return r.corner === 'top_left'; })[0];
    var own = pagesOf(play).slice(0, count);
    var lent = pagesOf(life).slice(0, count - own.length);
    life.groups.forEach(function (g) { g.items = g.items.filter(function (p) { return lent.indexOf(p) < 0; }); });
    var items = own.concat(lent);
    if (back) items.reverse();
    play.groups = [{ id: 'held', label: play.groups[0].label, key: play.groups[0].key, items: items }];
  }
  return (src) => {
    const at = /\n  var NAV_REALMS = \[[\s\S]*?\n  \];/;
    assert.ok(at.test(src), 'shell.js declares NAV_REALMS where playHolding looks for it');
    return src.replace(at, (whole) => whole + '\n  (' + held.toString() + ')(NAV_REALMS, ' + n + ', ' + !!reversed + ');');
  };
}

/** The shell with the words slanted (the file's `realms.label_style` "diagonal"). */
const slanted = (src) => src.replace(/var NAV_REALM_STYLE = "level";/, 'var NAV_REALM_STYLE = "diagonal";');

/**
 * Whether `e` was made into `box` (a corner's .hos-corner-pages): the harness keeps no tree, only
 * the order things were appended in, and a box is appended after everything made into it, so its
 * own are those after the box before it.
 */
function inside(shell, box, e) {
  const at = (x) => shell.appended.indexOf(x);
  const i = at(box);
  const before = made(shell, 'hos-corner-pages').map(at).filter((k) => k < i);
  const k = at(e);
  return k < i && k > Math.max(-1, ...before);
}

/** Each corner's link (.hos-corner), a realm whose pages stand in its section's too. */
const cornerEls = (shell) => made(shell, 'hos-corner');

/** The shell's own most rows of buttons, `n` in place of the file's. */
const rowsUpTo = (n) => (src) => src.replace(/var NAV_REALM_ROWS_UP_TO = \d+;/, 'var NAV_REALM_ROWS_UP_TO = ' + n + ';');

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
        // The button, and each page folded into it (13.23).
        for (const p of i.parts || [i]) {
          const entry = byId.get(p.id);
          assert.ok(entry, r.id + ': `' + p.id + '` is an entry of the file');
          if (entry.web) assert.strictEqual(p.href, entry.web, p.id + ': its website address');
          else assert.deepStrictEqual([p.href, p.desktop], ['/download', true], p.id + ': a page the desktop has and the website does not opens /download, marked');
        }
      }
      // The desktop's pages (navigation.rs desktop_realms: every entry with a desktop page), and those
      // with a website address: a page neither app has built is in neither (2026-12-20: the website's
      // Play showed Worlds, which the desktop has not built, and not the desktop's Your home).
      const file = NAV.realms.list.find((x) => x.id === r.id).groups.find((x) => x.id === g.id);
      const has = (id) => byId.get(id).page || byId.get(id).web;
      const want = file.items.map((it) => (typeof it === 'string' ? [it] : [it.id].concat(it.parts || [])).filter(has)).filter((x) => x.length);
      assert.deepStrictEqual(g.items.map((i) => (i.parts || [i]).map((p) => p.id)), want, r.id + '/' + g.id + ': the desktop\'s pages, and the website\'s');
    }
  }
});

test('each corner opens its realm, named and hinted, the page\'s realm lit', () => {
  // Notes is Life's (13.7).
  const shell = cornersOn({ path: '/notes' });
  const corners = cornerEls(shell);
  assert.deepStrictEqual(corners.map((c) => c.attrs['data-corner']).sort(), ['bottom_left', 'bottom_right', 'top_left', 'top_right'], 'four corners, one in each of the window\'s');
  for (const c of corners) {
    const r = shell.ctx.hosNav.realms.find((x) => x.corner === c.attrs['data-corner']);
    assert.strictEqual(c.attrs['aria-label'], t(r.key), r.id + ': named by its word');
    const lit = String(c.className).includes('hos-lit');
    assert.strictEqual(lit, r.id === 'life', r.id + ': lit only where the page is (Notes is Life\'s)');
    const own = NAV.realms.list.find((x) => x.id === r.id).page;
    const page = r.groups.flatMap((g) => g.items).find((p) => p.id === own);
    assert.ok(page, r.id + ': its own page (the file\'s `page`, ' + own + ') is one of its pages');
    assert.strictEqual(c.attrs.href, page.href, r.id + ': opens its own page, ' + own);
    assert.strictEqual(c.attrs['data-tip-desc'], t(r.cornerHintKey), r.id + ': its corner\'s hint, which says so');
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
 * A CORNER OPENS ITS REALM'S OWN PAGE, NEVER A SUBMENU (13.22, 2026-12-21, the operator: "Instead of
 * clicking on life and going to a submenu, just go to the life page with its data and what not. Life
 * could be a combination of things, including profile."), as the desktop's realm_buttons.rs `opens`:
 * each corner a link to the file's `page` for its realm (Life's Profile, System's Settings, Play's
 * Avatar, Society's Humanity), and a press lets the link go there. With the words slanted (no row in
 * the bar) the corner is a link to its table of contents, and a press goes there; one page opens at
 * once; none, the table of contents. The number of rows is the file's, written in by gen-navigation.js.
 */
test('a corner opens its realm\'s own page, never a submenu', () => {
  const shipped = cornersOn({ path: '/notes' });
  assert.strictEqual(shipped.ctx.hosNav.realmRowsUpTo, NAV.realms.rows_up_to, 'the file\'s number of rows is written in');
  for (const r of shipped.ctx.hosNav.realms) {
    const own = NAV.realms.list.find((x) => x.id === r.id).page;
    const opens = shipped.ctx.hosNav.realmOpens(r);
    assert.deepStrictEqual([opens.kind, opens.pages[0] && opens.pages[0].id], ['page', own], r.id + ': its own page, ' + own);
    const corner = made(shipped, 'hos-corner').find((c) => c.attrs['data-corner'] === r.corner);
    const ev = press(corner, false);
    assert.ok(!ev.prevented, r.id + ': the press lets the link go to ' + corner.attrs.href);
  }
  assert.strictEqual(made(shipped, 'hos-realm-pop').length, 0, 'no list beside any corner');
  assert.deepStrictEqual(NAV.realms.list.map((r) => r.page), ['profile', 'settings', 'play', 'humanity'], 'Life\'s Profile, System\'s Settings, Play\'s Avatar, Society\'s Humanity');
  // With the words slanted: the table of contents.
  const tilted = cornersOn({ path: '/settings', edit: (src) => slanted(playHolding(3)(src)) });
  const play = tilted.ctx.hosNav.realms.find((r) => r.corner === 'bottom_left');
  const corner = made(tilted, 'hos-corner').find((c) => c.attrs['data-corner'] === 'bottom_left');
  assert.strictEqual(corner.attrs.href, '/menu#' + play.id, 'slanted: a link to Play\'s table of contents');
  assert.strictEqual(corner.attrs['data-tip-desc'], t(play.hintKey), 'slanted: the realm\'s own hint');
  const ev = press(corner, true);
  assert.ok(ev.prevented && !ev.stopped, 'the press goes to the table of contents itself');
  assert.strictEqual(tilted.ctx.location.href, '/menu#' + play.id, 'the press opens Play\'s table of contents');
  assert.strictEqual(tilted.ctx.hosNav.realmOpens(play).kind, 'contents', 'slanted, three pages: the table of contents');
  // One page opens at once; none, the table of contents.
  const one = { groups: [{ items: [{ id: 'play', href: '/avatar', key: 'nav.play', label: 'Play' }] }] };
  assert.strictEqual(tilted.ctx.hosNav.realmOpens(one).kind, 'page', 'one page: at once');
  assert.strictEqual(tilted.ctx.hosNav.inSection(one), null, 'one page: no row (its corner opens it)');
  assert.strictEqual(tilted.ctx.hosNav.realmOpens({ groups: [] }).kind, 'contents', 'none: the table of contents');
});

/**
 * EVERY REALM'S PAGES STAND AS BUTTONS IN ITS SECTION (13.22, 2026-12-21, the operator: "Let's add
 * all the buttons for the four corners menus to their respective spot"), as the desktop's corners.rs
 * `corner` and realm_buttons.rs `row`. With the words level (the shipped style): each corner, then a
 * link for each of its pages in the file's order (so Tab goes from the corner along them), each its
 * icon and name, named for a screen reader whatever the window's width, its hint, the page on screen's
 * marked, a page the desktop has and the website does not saying so; More after them where the realm
 * holds the Menu's chapters (System), a link to its table of contents. Play holding three pages in an
 * order no alphabet gives (`playHolding` reversed) keeps that order; the door on Play's end leans as
 * that end does. No button says its corner's word again. With the words slanted, no pages in the bar.
 */
test('every realm\'s pages stand as buttons in its section, More after them where it holds the chapters', () => {
  const shipped = cornersOn({ path: '/notes' });
  const has = (e, cls) => String(e.className || '').split(/\s+/).includes(cls);
  for (const r of shipped.ctx.hosNav.realms) {
    const pages = r.groups.flatMap((g) => g.items);
    const box = made(shipped, 'hos-corner-pages').find((b) => b.attrs['data-corner'] === r.corner);
    assert.ok(box, r.id + '\'s ' + pages.length + ' pages stand in its section');
    const corner = made(shipped, 'hos-corner').find((c) => c.attrs['data-corner'] === r.corner);
    assert.ok(inside(shipped, box, corner), r.id + ': its corner first in the box');
    const rows = made(shipped, 'hos-corner-rows').filter((x) => inside(shipped, box, x));
    assert.strictEqual(rows.length, 1, r.id + ': its buttons in one block after its corner');
    assert.ok(shipped.appended.indexOf(rows[0]) > shipped.appended.indexOf(corner), r.id + ': after the corner, so Tab goes from it along them');
    assert.deepStrictEqual([rows[0].attrs.role, rows[0].attrs['aria-label']], ['group', t(r.key)], r.id + ': a group named for the realm');
    const links = made(shipped, 'hos-corner-page').filter((a) => inside(shipped, box, a));
    const pageLinks = links.filter((a) => !has(a, 'hos-corner-more'));
    assert.deepStrictEqual(pageLinks.map((a) => a.attrs['data-page']), Array.from(pages, (p) => p.id), r.id + ': a button for every page, in the file\'s order');
    for (const a of pageLinks) {
      const p = pages.find((x) => x.id === a.attrs['data-page']);
      assert.strictEqual(a.tagName, 'A', p.id + ': a link');
      assert.strictEqual(a.attrs.href, p.href, p.id + ' opens its page');
      assert.strictEqual(a.attrs['data-tip-desc'], p.desktop ? t('nav.in_desktop_app_hint') : t(p.hintKey), p.id + ': its hint');
      assert.strictEqual(a.attrs['aria-label'], p.desktop ? t(p.key) + ', ' + t('nav.in_desktop_app') : t(p.key), p.id + ': named whatever the width, a desktop page saying where it is');
      assert.strictEqual(has(a, 'hos-corner-page-desktop'), !!p.desktop, p.id + ': a desktop page\'s name muted');
      const holds = (p.parts || [p]).some((x) => !x.desktop && x.href === '/notes');
      assert.strictEqual(a.attrs['aria-current'] === 'page', holds, p.id + ': marked only as the page on screen, or the one it is folded into');
    }
    const chapters = NAV.menu.chapters_after.some((c) => c.realm === r.id);
    const more = links.filter((a) => has(a, 'hos-corner-more'));
    assert.strictEqual(more.length, chapters ? 1 : 0, r.id + ': More only where it holds the Menu\'s chapters (every page fits here)');
    if (more.length) {
      assert.strictEqual(links[links.length - 1], more[0], r.id + ': More after its pages');
      assert.deepStrictEqual([more[0].attrs.href, more[0].attrs['aria-label'], more[0].attrs['data-tip-desc']], ['/menu#' + r.id, t('nav.more'), t('realm.more_hint')], r.id + ': More opens its table of contents, named and hinted');
      const ev = press(more[0], false);
      assert.ok(ev.prevented, 'More goes to the table of contents itself');
      assert.strictEqual(shipped.ctx.location.href, '/menu#' + r.id, 'More opens ' + r.id + '\'s table of contents');
    }
    // No button says its corner's word again (the Play category's page is Avatar, and Play's realm
    // gives it Avatar's words, as Life's gives Home plans theirs).
    for (const p of pages) assert.notStrictEqual(t(p.key), t(r.key), r.id + ': its page ' + p.id + ' does not say "' + t(r.key) + '" a second time');
  }
  // The file's order, not an alphabet's.
  const held = cornersOn({ path: '/notes', edit: playHolding(3, true) });
  const play = held.ctx.hosNav.realms.find((r) => r.corner === 'bottom_left');
  const fileOrder = Array.from(play.groups.flatMap((g) => g.items), (p) => t(p.key) || p.label);
  assert.notDeepStrictEqual(fileOrder, fileOrder.slice().sort((x, y) => x.localeCompare(y)), 'the test\'s Play holds its pages in an order no alphabet gives');
  const playBox = made(held, 'hos-corner-pages').find((b) => b.attrs['data-corner'] === 'bottom_left');
  const words = made(held, 'hos-corner-page').filter((a) => inside(held, playBox, a)).map((a) => a.attrs['data-tip']);
  assert.deepStrictEqual(words, fileOrder, 'the file\'s order: ' + words.join(', '));
  const door = made(held, 'hos-band-door')[0];
  assert.ok(door && held.appended.indexOf(door) > held.appended.indexOf(playBox), 'then the door, on the section\'s end');
  // The door leans as Play's end does: the section ends "\\" (its top short of its bottom by its own
  // height), and the door's left edge runs the same way, overlapping it (corners.rs sliver).
  const css = require('node:fs').readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8').replace(/\r\n/g, '\n');
  const back = 'polygon(0 0, calc(100% - var(--hos-sh)) 0, 100% 100%, var(--hos-sh) 100%)';
  assert.ok(css.includes('.hos-sec[data-corner="bottom_left"] { flex: none; padding-right: var(--hos-sh); clip-path: polygon(0 0, calc(100% - var(--hos-sh)) 0, 100% 100%, 0 100%); }'), 'Play\'s section ends leaning "\\", its slant as long as it is tall');
  assert.ok(css.includes('.hos-band-wip, .hos-band-door { clip-path: ' + back + '; }'), 'the door leans the same way: ' + back);
  assert.ok(css.includes('.hos-sec, .hos-band { --hos-sh: calc(var(--hos-cb-h) * var(--hos-rows, 1)); }'), 'a section and its band are their rows tall');
  assert.ok(css.includes('.hos-corner-pages.hos-icons .hos-corner-page-word { display: none; }'), 'where the names do not fit, the icons alone');
  assert.ok(css.includes('.hos-corner-pages[data-corner$="right"] { flex-direction: row-reverse;'), 'a right-hand corner\'s rows stand before it, the corner at the window\'s edge');
  // With the words slanted, its corner alone.
  const tilted = cornersOn({ path: '/notes', edit: slanted });
  assert.strictEqual(made(tilted, 'hos-corner-pages').length, 0, 'slanted: no pages in any section');
});

/**
 * HOW A CORNER'S BUTTONS STAND (13.22; corners.rs `block`, the same arithmetic): its pages with
 * their names in the fewest rows up to the file's number, the first rows the fuller, in the file's
 * order; where the names would need more, the icons alone; where even those would, every row full
 * of icons, the last place More (-1). More counts as one more button where the realm holds the
 * chapters.
 */
test('a page others are folded into has a strip across it, a link for each', () => {
  // Each strip as the shell filled it: [the strip's button, its links].
  const strip = (opts) => {
    const shell = cornersOn(opts);
    return { shell, of: shell.html.attrs['data-parts'], links: made(shell, 'hos-part') };
  };
  let folded = 0;
  for (const r of cornersOn().ctx.hosNav.realms) {
    for (const item of r.groups.flatMap((g) => g.items)) {
      for (const p of (item.parts || [item]).filter((x) => !x.desktop && x.href.indexOf('#') < 0)) {
        const s = strip({ path: p.href });
        if (!item.parts) {
          assert.deepStrictEqual([s.of, s.links.length], [undefined, 0], p.id + ' stands alone: no strip');
          continue;
        }
        folded += 1;
        assert.strictEqual(s.of, item.id, p.id + ': the strip of the button it is folded into');
        assert.deepStrictEqual(s.links.map((a) => a.attrs['data-part']), Array.from(item.parts, (x) => x.id), p.id + ': a link for each, the button\'s own page first');
        assert.deepStrictEqual(s.links.filter((a) => a.attrs['aria-current'] === 'page').map((a) => a.attrs['data-part']), [p.id], p.id + ': the page on screen marked, and only it');
        s.links.forEach((a, k) => {
          const x = item.parts[k];
          assert.deepStrictEqual([a.tagName, a.attrs.href], ['A', x.href], x.id + ': a link to its page');
          assert.strictEqual(a.attrs['data-tip'], t(x.key), x.id + ': by its own name');
          assert.strictEqual(a.attrs['data-tip-desc'], x.desktop ? t('nav.in_desktop_app_hint') : t(x.hintKey), x.id + ': its hint');
          assert.strictEqual(a.attrs['aria-label'], x.desktop ? t(x.key) + ', ' + t('nav.in_desktop_app') : t(x.key), x.id + ': a page of the desktop app says so');
        });
      }
    }
  }
  assert.ok(folded >= 12, 'the file folds pages: ' + folded + ' of them opened here');
  // On a phone too, whose Menu lists the buttons alone; never with the rows, which list every page.
  assert.strictEqual(loadShell({ icons: true, path: '/calendar', phone: true }).html.attrs['data-parts'], 'tasks', 'a phone showing the realms has the strip');
  assert.strictEqual(cornersOn({ path: '/calendar', local: { [SETTINGS]: { nav_top_bar: 'rows' } } }).html.attrs['data-parts'], undefined, 'the two rows have none');
});

test('the corners\' buttons are their icons alone unless chosen otherwise', () => {
  const boxes = (shell) => made(shell, 'hos-corner-pages').map((b) => String(b.className).split(/\s+/).filter((c) => /^hos-(icons|texts)$/.test(c)).join());
  const kept = (mode, more) => cornersOn({ local: { [SETTINGS]: Object.assign({ nav_top_bar: 'Corners', corner_display_mode: mode }, more) } });
  const none = cornersOn();
  assert.strictEqual(none.ctx.hosNav.cornerDisplay(), 'icon', 'nothing chosen: the icons alone');
  assert.deepStrictEqual(boxes(none), ['hos-icons', 'hos-icons', 'hos-icons', 'hos-icons'], 'in every corner');
  assert.deepStrictEqual(boxes(kept('both')), ['', '', '', ''], 'icon and text chosen');
  assert.deepStrictEqual(boxes(kept('text')), ['hos-texts', 'hos-texts', 'hos-texts', 'hos-texts'], 'text only chosen');
  assert.deepStrictEqual(boxes(kept(undefined, { nav_display_mode: 'both' })), ['hos-icons', 'hos-icons', 'hos-icons', 'hos-icons'], 'the other bars\' choice is not theirs');
  // The names are never laid out with the icons alone chosen, whatever the room.
  const c = { name: [90, 90, 90], icon: [38, 38, 38], moreName: 90, moreIcon: 38, chapters: false };
  const plain = (b) => JSON.parse(JSON.stringify([b.icons, b.rows]));
  const block = none.ctx.hosNav.cornerBlock;
  assert.deepStrictEqual(plain(block(c, 900)), [false, [[0, 1, 2]]], 'room for the names: the names');
  assert.deepStrictEqual(plain(block(Object.assign({ names: false }, c), 900)), [true, [[0, 1, 2]]], 'the icons alone chosen: the icons');
});

test('a corner\'s buttons take the fewest rows, then the icons alone, then More', () => {
  const shell = cornersOn({ path: '/notes', edit: rowsUpTo(2) });
  const block = (c, room) => JSON.parse(JSON.stringify(shell.ctx.hosNav.cornerBlock(c, room)));
  const corner = (n, chapters) => ({ name: Array(n).fill(100), icon: Array(n).fill(40), moreName: 90, moreIcon: 40, chapters: !!chapters });
  assert.deepStrictEqual(block(corner(4), 400), { icons: false, rows: [[0, 1, 2, 3]], width: 400 }, 'four names in one row');
  assert.deepStrictEqual(block(corner(16), 800), { icons: false, rows: [[0, 1, 2, 3, 4, 5, 6, 7], [8, 9, 10, 11, 12, 13, 14, 15]], width: 800 }, 'sixteen names in two rows of eight');
  assert.deepStrictEqual(block(corner(5), 300).rows, [[0, 1, 2], [3, 4]], 'five in two rows, the first the fuller');
  assert.deepStrictEqual(block(corner(16), 700), { icons: true, rows: [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15]], width: 640 }, 'no room for the names in two rows: the icons alone, one row');
  assert.deepStrictEqual(block(corner(16), 320).rows, [[0, 1, 2, 3, 4, 5, 6, 7], [8, 9, 10, 11, 12, 13, 14, 15]], 'the icons in two rows');
  assert.deepStrictEqual(block(corner(16), 200), { icons: true, rows: [[0, 1, 2, 3, 4], [5, 6, 7, 8, -1]], width: 200 }, 'not even the icons: every row full, the last place More (-1)');
  assert.deepStrictEqual(block(corner(14, true), 800).rows, [[0, 1, 2, 3, 4, 5, 6, 7], [8, 9, 10, 11, 12, 13, -1]], 'More counts as a button where the realm holds the chapters, last');
  const one = cornersOn({ path: '/notes', edit: rowsUpTo(1) });
  assert.strictEqual(JSON.parse(JSON.stringify(one.ctx.hosNav.cornerBlock(corner(16), 800))).icons, true, 'one row at most: the icons sooner');
});

test('a bar\'s two corners share its width, the clock keeping its room while it can', () => {
  // The app's numbers (corners_tests.rs a_bars_two_corners_share_its_width).
  const shell = cornersOn({ path: '/notes', edit: rowsUpTo(2) });
  const corner = (n) => ({ name: Array(n).fill(100), icon: Array(n).fill(40), moreName: 90, moreIcon: 40, chapters: false });
  const share = (a, b, free, clock) => JSON.parse(JSON.stringify(shell.ctx.hosNav.shareBar(a && corner(a), b && corner(b), free, clock)));
  const shapes = (a, b, free, clock) => share(a, b, free, clock).map((x) => [x.icons ? 'icons' : 'names', ...x.rows.map((r) => r.length)]);
  assert.deepStrictEqual(shapes(4, 12, 1600, 0), [['names', 4], ['names', 12]], 'both in one row of names');
  assert.deepStrictEqual(shapes(4, 12, 1000, 0), [['names', 4], ['names', 6, 6]], 'the longer one takes the second row');
  assert.deepStrictEqual(shapes(4, 12, 700, 0), [['names', 2, 2], ['icons', 12]], 'four names in two rows, the twelve in icons');
  assert.deepStrictEqual(shapes(4, 12, 1000, 200), [['names', 2, 2], ['names', 6, 6]], 'the clock keeps its room: both in two rows');
  assert.deepStrictEqual(shapes(4, 12, 320, 200), [['icons', 2, 2], ['icons', 6, 6]], 'it gives way before a page does');
  share(4, 12, 200, 0).forEach((x) => assert.strictEqual(x.rows[x.rows.length - 1].slice(-1)[0], -1, 'no pair fits: each ends in More'));
  assert.deepStrictEqual(share(4, 0, 400, 0).map((x) => x && x.width), [400, null], 'a bar holding one corner gives it all');
});

test('the clock gives way where the buttons leave it no room', () => {
  const { shareBar, clockFits } = cornersOn().ctx.hosNav;
  const corner = (n) => ({ name: Array(n).fill(100), icon: Array(n).fill(40), moreName: 90, moreIcon: 40, chapters: false });
  // 13.14 and clock.rs `fits`: it keeps its room while the buttons can leave it, and never covers one.
  for (const [free, fits] of [[1000, true], [320, false]]) {
    assert.strictEqual(clockFits(shareBar(corner(4), corner(12), free, 200), free, 200), fits, free + ' wide: the clock ' + (fits ? 'shows' : 'gives way'));
  }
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
  // System holds the chapters: its corner opens Settings, its pages stand in its section, and More
  // after them opens its table of contents, where Help and How buttons show are.
  const realm = (id) => shell.ctx.hosNav.realms.find((r) => r.id === id);
  assert.strictEqual(shell.ctx.hosNav.realmOpens(realm('system')).pages[0].id, 'settings', 'System\'s corner opens Settings');
  assert.ok(shell.ctx.hosNav.inSection(realm('system')), 'System\'s pages stand in its section');
  const sysBox = made(shell, 'hos-corner-pages').find((b) => b.attrs['data-corner'] === 'top_right');
  assert.ok(made(shell, 'hos-corner-more').some((a) => inside(shell, sysBox, a)), 'More after them, to Help and How buttons show');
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
  assert.match(rule('    :root[data-topbar="corners"]'), /--hos-wip-h:\s*var\(--hos-cb-bottom\)/, 'the corners\' bar is what it stands on, as many rows tall as its taller section');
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
  assert.strictEqual(cornerEls(own).length, 4, 'all four');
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
