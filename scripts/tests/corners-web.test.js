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
//     Game's own page, Society's Humanity), named and hinted from en.json (its corner hint); the realm of
//     the page on screen is lit (aria-current), and on the Menu the one its #part names.
//  4. The clock's words are the language's form (realm.clock_format), in this computer's time or UTC
//     as Settings > Look and language > Time zone says.
//  5. Where the app has its door into the world, Download stands, its word on it (13.33).
//  7. A corner opens its realm's own page, never a submenu (13.22, 2026-12-21, the operator: "Instead
//     of clicking on life and going to a submenu, just go to the life page with its data and what
//     not"); with the words slanted (no row in the bar), its table of contents, or its one page.
// 10. With the words level (the shipped style), every realm's pages stand as icons in a column from its
//     corner (13.25, 2026-12-22, the operator: "Same 4 corners. Icons go vertical from their corner
//     icon with its label. Icons can be by themselves, mouse over shows horizontal text then
//     description continue right."), a link for each in the file's order, the first nearest the corner,
//     with its hint; More after them where the realm holds the Menu's chapters (System). Play holds
//     three for the order (`playHolding`: its own pages first, then Life's, the second argument
//     turning them round so no alphabet gives it).
//  8. Life's section holds its corner alone, then the bar goes on with the clock and Back and Forward
//     (13.25: "The top remains the life button but, after that becomes the clock horizontally"); no
//     Menu button and no path with the corners (the one-row bar keeps both). The Menu's chapters close
//     System's table of contents, so System's column always ends in More, which opens it
//     (menu-chapters-web.test.js runs the Menu page itself).
// 12. A page others are folded into (13.23, the operator, 2026-12-21, of the 45 buttons made 27: "Fold
//     them all") has a strip across it, a link for each by its own name; and the corners' buttons are
//     their icons alone unless "How buttons show" says otherwise ("I actually like the one with the
//     with small texture"), a choice of their own.
// 11. A side's two columns share the window's height (hosNav.columns, the arithmetic, as the app's
//     realm_buttons.rs `columns`, in its test's own numbers): every icon as tall as the file's
//     realms.icon_height where they fit, less on a lower window, then each column's last place is More (in System's, More and the question mark).
//  9. Nothing chosen, the website's own is the four corners (13.21, the operator, 2026-12-19: "The app
//     is how the web should look"), and a phone's screen keeps the one-row bar with the realms in their
//     colours: the page's realm colour along the screen's edges (the tint, under the bar) and on the
//     line under the bar, and the Menu button opening the Menu on the page's realm (/menu#life). With
//     the rows or the one-row bar chosen, neither.
//  6. The folded footer leaves the window whole (2026-12-18, seen live in a browser: folded, it
//     showed through the bottom bar between Play and Society, its links cut by the window's edge),
//     its fold tab staying in the bar (site-footer-web.test.js 6 measures where). The harness lays
//     nothing out, so this reads the stylesheet's own rules.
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
// ('/menu#life'), "life's 16 pages stand in its section", "System's corner opens Settings". 6, 7, 8, 10, 11 and 12 as
// they are now (13.25) seen red 2026-12-22 on main's shell, whose icons stood in rows beside the corners.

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
 * Whether `e` was made into `box` (a corner's column, .hos-col): the harness keeps no tree, only
 * the order things were appended in, and a box is appended after everything made into it, so its
 * own are those after the box before it.
 */
function inside(shell, box, e) {
  const at = (x) => shell.appended.indexOf(x);
  const i = at(box);
  const before = made(shell, 'hos-col').map(at).filter((k) => k < i);
  const k = at(e);
  return k < i && k > Math.max(-1, ...before);
}

/** Each corner's link (.hos-corner). */
const cornerEls = (shell) => made(shell, 'hos-corner');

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
    if (r.chat) {
      // The chat button (13.38; chat-box-web.test.js): no address, and what its corner opened is in its column.
      assert.deepStrictEqual([r.id, c.attrs['data-chat-kind'], c.attrs.href, c.attrs['aria-label']], ['society', 'corner', undefined, t('chat_box.button')]);
      assert.ok(r.groups.flatMap((g) => g.items).some((p) => p.id === r.page), 'Humanity is one of its column\'s');
      continue;
    }
    assert.strictEqual(c.attrs['aria-label'], t(r.key), r.id + ': named by its word');
    const lit = String(c.className).includes('hos-lit');
    assert.strictEqual(lit, r.id === 'life', r.id + ': lit only where the page is (Notes is Life\'s)');
    const own = NAV.realms.list.find((x) => x.id === r.id).page;
    const page = [...r.groups.flatMap((g) => g.items), ...(r.first || [])].find((p) => p.id === own);
    assert.ok(page, r.id + ': its own page (the file\'s `page`, ' + own + ') is one of its pages, or the one its corner alone opens');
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

test('Download stands beside Play, its word on it', () => {
  const shell = cornersOn();
  const download = made(shell, 'hos-band-download')[0];
  assert.ok(download, 'it stands on Play\'s end');
  assert.strictEqual(download.attrs.href, '/download');
  assert.strictEqual(download.attrs['aria-label'], t('nav.download'));
  assert.strictEqual(download.attrs['data-tip-desc'], t('nav.download_hint'));
  const word = made(shell, 'hos-corner-word').find((w) => inside(shell, download, w));
  assert.strictEqual(word && word.textContent, t('nav.download'), 'its word shows');
  assert.strictEqual(made(shell, 'hos-band-door').length, 0, 'and no door');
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
 * Avatar; Society's corner is the chat button, 13.38), and a press lets the link go there. With the words slanted (no columns)
 * the corner is a link to its table of contents, and a press goes there; one page opens at once; none,
 * the table of contents.
 */
test('a corner opens its realm\'s own page, never a submenu', () => {
  const shipped = cornersOn({ path: '/notes' });
  for (const r of shipped.ctx.hosNav.realms) {
    const own = NAV.realms.list.find((x) => x.id === r.id).page;
    const opens = shipped.ctx.hosNav.realmOpens(r);
    assert.deepStrictEqual([opens.kind, opens.pages[0] && opens.pages[0].id], ['page', own], r.id + ': its own page, ' + own);
    if (r.chat) continue; // The chat button opens its box instead (13.38, chat-box-web.test.js).
    const corner = made(shipped, 'hos-corner').find((c) => c.attrs['data-corner'] === r.corner);
    const ev = press(corner, false);
    assert.ok(!ev.prevented, r.id + ': the press lets the link go to ' + corner.attrs.href);
  }
  assert.strictEqual(made(shipped, 'hos-realm-pop').length, 0, 'no list beside any corner');
  assert.deepStrictEqual(NAV.realms.list.map((r) => r.page), ['profile', 'settings', 'play', 'humanity'], 'Life\'s Profile, System\'s Settings, Play\'s Game, Society\'s Humanity');
  // The Game page stands in no column: its corner is its one button, and its table of contents opens with it.
  const game = shipped.ctx.hosNav.realms.find((r) => r.corner === 'bottom_left');
  assert.strictEqual([...game.first, ...game.groups.flatMap((g) => g.items)].map((p) => p.href).join(' '), '/game /avatar /your-home /workshop /colony', 'Avatar nearest the corner, and no second Game');
  const onIt = made(cornersOn({ path: '/game' }), 'hos-corner').find((c) => c.attrs['data-corner'] === 'bottom_left');
  assert.ok(/\bhos-lit\b/.test(onIt.className), 'on the Game page its corner is the lit one: ' + onIt.className);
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
  const one = { groups: [{ items: [{ id: 'avatar', href: '/avatar', key: 'nav.avatar', label: 'Avatar' }] }] };
  assert.strictEqual(tilted.ctx.hosNav.realmOpens(one).kind, 'page', 'one page: at once');
  assert.strictEqual(tilted.ctx.hosNav.inColumn(one), null, 'one page: no column (its corner opens it)');
  assert.strictEqual(tilted.ctx.hosNav.realmOpens({ groups: [] }).kind, 'contents', 'none: the table of contents');
});

/**
 * EVERY REALM'S PAGES STAND AS ICONS IN A COLUMN FROM ITS CORNER (13.25), as the desktop's
 * realm_buttons.rs `column`. With the words level (the shipped style): a link for each of its pages in
 * the file's order, the first nearest its corner, each its icon and name, named for a screen reader
 * whatever shows, its hint, the page on screen's marked, a page the desktop has and the website does not
 * saying so; More after them where the realm holds the Menu's chapters (System), a link to its table of
 * contents. The language button is in none: it stands beside the WIP badge (13.28). Play holding three pages in an order no alphabet
 * gives (`playHolding` reversed) keeps that order. No icon says its corner's word again. With the words
 * slanted, no column.
 */
test('every realm\'s pages stand as icons in a column from its corner, More after them where it holds the chapters', () => {
  const shipped = cornersOn({ path: '/notes' });
  const has = (e, cls) => String(e.className || '').split(/\s+/).includes(cls);
  for (const r of shipped.ctx.hosNav.realms) {
    const pages = r.groups.flatMap((g) => g.items);
    const box = made(shipped, 'hos-col').find((b) => b.attrs['data-corner'] === r.corner);
    assert.ok(box, r.id + '\'s ' + pages.length + ' pages stand in its column');
    assert.deepStrictEqual([box.attrs.role, box.attrs['aria-label']], ['group', t(r.key)], r.id + ': a group named for the realm');
    const links = made(shipped, 'hos-corner-page').filter((a) => inside(shipped, box, a));
    const pageLinks = links.filter((a) => !has(a, 'hos-corner-more') && !has(a, 'hos-corner-names'));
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
    const more = links.filter((a) => has(a, 'hos-corner-more') && !a.hidden);
    assert.strictEqual(more.length, chapters ? 1 : 0, r.id + ': More only where it holds the Menu\'s chapters (every page fits here)');
    // The question mark (13.33) ends the same column, after More.
    const names = links.filter((a) => has(a, 'hos-corner-names'));
    assert.strictEqual(names.length, chapters ? 1 : 0, r.id + ': the question mark ends System\'s column alone');
    if (more.length) {
      assert.deepStrictEqual([links[links.length - 2], links[links.length - 1]], [more[0], names[0]], r.id + ': More after its pages, then the question mark');
      assert.deepStrictEqual([names[0].tagName, names[0].attrs['aria-label'], names[0].attrs['data-tip-desc'], names[0].attrs['aria-pressed']], ['BUTTON', t('nav.show_names'), t('nav.show_names_hint'), 'false'], 'the question mark says what it does');
      assert.deepStrictEqual([more[0].attrs.href, more[0].attrs['aria-label'], more[0].attrs['data-tip-desc']], ['/menu#' + r.id, t('nav.more'), t('realm.more_hint')], r.id + ': More opens its table of contents, named and hinted');
      const ev = press(more[0], false);
      assert.ok(ev.prevented, 'More goes to the table of contents itself');
      assert.strictEqual(shipped.ctx.location.href, '/menu#' + r.id, 'More opens ' + r.id + '\'s table of contents');
    }
    // No button says its corner's word again (the Game page stands in no column, and Life's
    // realm gives Home plans words of its own).
    for (const p of pages) assert.notStrictEqual(t(p.key), t(r.key), r.id + ': its page ' + p.id + ' does not say "' + t(r.key) + '" a second time');
  }
  // The file's order, not an alphabet's.
  const held = cornersOn({ path: '/notes', edit: playHolding(3, true) });
  const play = held.ctx.hosNav.realms.find((r) => r.corner === 'bottom_left');
  const fileOrder = Array.from(play.groups.flatMap((g) => g.items), (p) => t(p.key) || p.label);
  assert.notDeepStrictEqual(fileOrder, fileOrder.slice().sort((x, y) => x.localeCompare(y)), 'the test\'s Play holds its pages in an order no alphabet gives');
  const playBox = made(held, 'hos-col').find((b) => b.attrs['data-corner'] === 'bottom_left');
  const words = made(held, 'hos-corner-page').filter((a) => inside(held, playBox, a) && !has(a, 'hos-corner-more')).map((a) => a.attrs['data-tip']);
  assert.deepStrictEqual(words, fileOrder, 'the file\'s order: ' + words.join(', '));
  // Download leans as Play's end does: the section ends "\\" (its top short of its bottom by its own
  // height), and its left edge runs the same way, overlapping it (corners.rs sliver).
  const css = require('node:fs').readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8').replace(/\r\n/g, '\n');
  const back = 'polygon(0 0, calc(100% - var(--hos-sh)) 0, 100% 100%, var(--hos-sh) 100%)';
  assert.ok(css.includes('.hos-sec[data-corner="bottom_left"] { flex: none; padding-right: var(--hos-sh); clip-path: polygon(0 0, calc(100% - var(--hos-sh)) 0, 100% 100%, 0 100%); }'), 'Play\'s section ends leaning "\\", its slant as long as it is tall');
  assert.ok(css.includes('.hos-band-wip, .hos-band-size, .hos-band-lang, .hos-band-bell, .hos-band-download { clip-path: ' + back + '; }'), 'Download leans the same way: ' + back);
  // A top corner's column runs down from it, a bottom one's up, the first page nearest the corner.
  assert.match(css, /\.hos-col\[data-corner\^="top"\] \{ top: [^}]*\}/, 'down from a top corner');
  assert.match(css, /\.hos-col\[data-corner\^="bottom"\] \{ bottom: [^}]*flex-direction: column-reverse; \}/, 'up from a bottom one');
  // With the words slanted, its corner alone.
  const tilted = cornersOn({ path: '/notes', edit: slanted });
  assert.strictEqual(made(tilted, 'hos-col').length, 0, 'slanted: no column');
});

test('a page others are folded into has a link for each of them (tabs in the bar, or the strip)', () => {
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

test('the corners\' buttons have their names under their icons unless chosen otherwise, one choice for every bar', () => {
  const boxes = (shell) => made(shell, 'hos-col').map((b) => String(b.className).split(/\s+/).filter((c) => /^hos-(icons|named|texts)$/.test(c)).join());
  const kept = (mode) => cornersOn({ local: { [SETTINGS]: { nav_top_bar: 'Corners', nav_display_mode: mode } } });
  const four = (c) => [c, c, c, c];
  const none = cornersOn();
  assert.strictEqual(none.ctx.hosNav.display(), 'both', 'nothing chosen: icon and name');
  assert.deepStrictEqual(boxes(none), four('hos-named'), 'in every corner');
  assert.deepStrictEqual(boxes(kept('both')), four('hos-named'), 'icon and text chosen');
  assert.deepStrictEqual(boxes(kept('icon')), four('hos-icons'), 'icon only chosen');
  assert.deepStrictEqual(boxes(kept('text')), four('hos-texts'), 'text only chosen');
});

/**
 * ROOM FOR EACH NAME UNDER ITS ICON (13.36; the app's realm_buttons.rs `named`, whose test holds these same numbers): the
 * sides' thirteen and seventeen buttons, two slanted ends each, in what a window leaves between its bars.
 */
test('on a lower window the named buttons stand less tall, then the slanted ends get shorter, then the names go', () => {
  const tall = NAV.realms.icon_height, { named } = cornersOn().ctx.hosNav;
  const at = (high, most = 44, least = 29) => JSON.parse(JSON.stringify(named([13, 17].map((n) => ({ buttons: n, columns: 2, room: high - 2 * 48 - 8 })), 24, least, most)));
  assert.deepStrictEqual(at(1440, tall), { slant: 24, row: tall, air: 8 }, 'room: as tall as the file says, the first as clear of its corner');
  assert.deepStrictEqual(at(1080, 57), { slant: 24, row: 53, air: 7 }, 'a screen of 1920 by 1080: as tall as its height allows');
  assert.deepStrictEqual(at(884), { slant: 24, row: 42, air: 6 }, 'lower');
  assert.deepStrictEqual(at(730), { slant: 24, row: 34, air: 0 }, 'a laptop: less tall, the ends whole');
  assert.deepStrictEqual(at(650), { slant: 24, row: 29, air: 0 }, 'a smaller one: as low as a name can be read');
  assert.deepStrictEqual(at(621), { slant: 12, row: 29, air: 0 }, 'the lowest window with the names, the ends shorter');
  assert.strictEqual(at(620), null, 'one point lower: the icons alone');
  assert.deepStrictEqual(at(900, 44, 44), { slant: 24, row: 44, air: 0 }, 'a finger\'s buttons, never less tall than a finger');
  assert.strictEqual(at(730, 44, 44), null, 'nor do they fit there');
});

/**
 * HOW TALL AN ICON STANDS, AND HOW MANY FIT (13.25; the app's realm_buttons.rs `columns`, whose test
 * holds these same numbers): a side's two columns share the window's height by their count of buttons.
 */
test('a side\'s two columns share the window\'s height, then end in More', () => {
  const tall = 44;
  const { columns } = cornersOn().ctx.hosNav;
  const side = (top, bottom, room, least = 28) => JSON.parse(JSON.stringify(columns(top, bottom, room, least)));
  // Life's nine and Play's four; System's six with More and the question mark after them, and Society's nine.
  const life = { pages: 9, chapters: false }, play = { pages: 4, chapters: false };
  const system = { pages: 6, chapters: true }, society = { pages: 9, chapters: false };
  assert.deepStrictEqual(side(life, play, 13 * tall), { row: tall, shown: [9, 4] }, 'room for every icon at its usual height (realm_buttons.rs ROW_USUAL)');
  assert.deepStrictEqual(side(life, play, 5000), { row: tall, shown: [9, 4] }, 'never taller');
  assert.deepStrictEqual(side(life, play, 13 * 30 + 5), { row: 30, shown: [9, 4] }, 'a lower window: every icon, less tall');
  assert.deepStrictEqual(side(system, society, 17 * 28), { row: 28, shown: [6, 9] }, 'as low as they go, every one still');
  // Ten places for thirteen: seven for Life, its last More; three for Play, its last More.
  assert.deepStrictEqual(side(life, play, 280), { row: 28, shown: [6, 2] }, 'lower still: each column\'s last place is More');
  // Ten for seventeen: five for System (three pages, More and the question mark), five for Society.
  assert.deepStrictEqual(side(system, society, 280), { row: 28, shown: [3, 4] }, 'System keeps its More and its question mark');
  assert.deepStrictEqual(side(life, play, 13 * 30, 44), { row: 44, shown: [5, 1] }, 'a finger\'s size on a touch screen, however low');
  assert.deepStrictEqual(side(life, null, 280), { row: 31, shown: [9, 0] }, 'a side with one column gives it all');
});

test('the bar goes on from Life with the clock, Back and Forward, then the bell, the language, the size and WIP before System, which holds the Menu\'s chapters', () => {
  const shell = cornersOn({ path: '/notes' });
  const at = (cls) => made(shell, cls).map((e) => shell.appended.indexOf(e));
  const [life] = made(shell, 'hos-corner').filter((c) => c.attrs['data-corner'] === 'top_left').map((c) => shell.appended.indexOf(c));
  assert.deepStrictEqual([at('hos-band-clock').length, at('hos-bar-back').length, at('hos-bar-forward').length], [1, 1, 1], 'the clock, Back and Forward, once each');
  assert.ok(life < at('hos-band-clock')[0] && at('hos-band-clock')[0] < at('hos-bar-back')[0] && at('hos-bar-back')[0] < at('hos-bar-forward')[0], 'Life, then the clock, then Back and Forward');
  // 13.28: the operator, 2026-12-23: "add the language selector to the left of the WIP button ... Then to
  // the left of that the notifcation bell". 13.32, 2026-12-25: "add the UI scale button to the right of the
  // language button at the to right to the left of wip".
  const [sys] = made(shell, 'hos-corner').filter((c) => c.attrs['data-corner'] === 'top_right').map((c) => shell.appended.indexOf(c));
  const [tabs, gap, bell, lang, size, wip] = ['hos-bar-tabs', 'hos-bar-gap', 'hos-band-bell', 'hos-band-lang', 'hos-band-size', 'hos-band-wip'].map((c) => at(c)[0]);
  assert.ok(at('hos-bar-forward')[0] < tabs && tabs < gap && gap < bell && bell < lang && lang < size && size < wip && wip < sys, 'the tabs, the free middle, the bell, the language, the size, WIP, System');
  const said = (cls) => { const e = made(shell, cls)[0]; return [e.attrs['aria-label'], e.attrs['data-tip'], e.attrs['data-tip-desc']]; };
  assert.deepStrictEqual(said('hos-band-bell'), [t('notifications.channel'), t('notifications.channel'), t('notifications.bell_hint')], 'the bell by its name and its hint');
  const lone = (key, value) => t('common.label_value', { label: t(key), value });
  assert.deepStrictEqual(said('hos-band-lang'), [lone('nav.language', 'English'), lone('nav.language', 'English'), t('nav.language_hint')], 'the language says which');
  assert.deepStrictEqual(said('hos-band-size'), [lone('settings.font_size', '100%'), lone('settings.font_size', '100%'), t('size_button.hint')], 'the size says how much');
  assert.strictEqual(made(shell, 'hos-lang').filter((b) => shell.appended.indexOf(b) > tabs && shell.appended.indexOf(b) < sys).length, 0, 'once in the bar');
  assert.strictEqual(made(shell, 'hos-bar-menu').length, 0, 'no Menu button with the corners');
  assert.strictEqual(made(shell, 'hos-crumbs').length, 0, 'no path with the corners');
  const row = loadShell({ icons: true, path: '/notes', local: { [SETTINGS]: { nav_top_bar: 'menu' } } });
  assert.strictEqual(made(row, 'hos-bar-menu').length, 1, 'the one-row bar keeps its Menu button');
  assert.strictEqual(made(row, 'hos-crumbs').length, 1, 'and its path');
  for (const c of NAV.menu.chapters_after) {
    const mine = shell.ctx.hosNav.chapters.find((x) => x.id === c.id);
    assert.strictEqual(mine.realm, c.realm || '', c.id + ': the file\'s realm is written in');
  }
  // System holds the chapters: its corner opens Settings, its pages stand in its column, and More
  // after them opens its table of contents, where Help and How buttons show are.
  const realm = (id) => shell.ctx.hosNav.realms.find((r) => r.id === id);
  assert.strictEqual(shell.ctx.hosNav.realmOpens(realm('system')).pages[0].id, 'settings', 'System\'s corner opens Settings');
  assert.ok(shell.ctx.hosNav.inColumn(realm('system')), 'System\'s pages stand in its column');
  const sysBox = made(shell, 'hos-col').find((b) => b.attrs['data-corner'] === 'top_right');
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
  assert.match(rule('    :root[data-topbar="corners"]'), /--hos-wip-h:\s*var\(--hos-cb-h\)/, 'the corners\' bar is what it stands on');
  const folded = rule(':root[data-topbar="corners"] .site-footer.collapsed');
  assert.match(folded, /transform:\s*translateY\(calc\(100% \+ var\(--hos-wip-h(, 0px)?\)\)\)/,
    'folded: its top at the window\'s bottom edge, nothing of it in the bar\'s gap');
  assert.match(rule(':root[data-topbar="corners"] .site-footer.collapsed .footer-toggle'), /bottom:\s*calc\(100% \+ /, 'its fold tab does not go down with it');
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
