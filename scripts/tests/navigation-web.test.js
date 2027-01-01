// The website's top menu is drawn from data/gui/navigation.json (docs/design/navigation.md, rung 1,
// 2026-11-03): the parity pair's website half. The desktop half is src/gui/navigation_tests.rs
// (`the_desktop_row_is_drawn_from_the_file`), which holds the desktop's row to the same file.
//
// Run: node --test scripts/tests/navigation-web.test.js
//
// What it proves:
//  1. The menu written into web/shared/shell.js is what scripts/gen-navigation.js writes from the
//     file and data/i18n/en.json today (a file edited without running it fails here).
//  2. The row web/shared/shell.js draws, run whole as a page loads it (wip-shell-harness.js), is
//     the file's today_row.web: its groups' classes in order, each tab's address, words and icon,
//     and the tab a page lights (web_active's older keys), and the words a tab still shows where
//     they differ from its entry's (web_label: the own-life category is "Life" on the desktop since
//     rung 2, and the website's tab, which opens its Home page, still says Home until rung 5). Read
//     from the file here, not through the generator, so a generator that wrote the wrong thing fails
//     too.
//  3. A file the website cannot draw is refused, naming the entry.
//
// HOS_WEB_DIR points the shell at another copy of web/ (how test 2 was seen red).

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const GEN = require(path.join(ROOT, 'scripts', 'gen-navigation.js'));
const { loadShell, EN, WEB } = require('./wip-shell-harness.js');

const NAV_TEXT = fs.readFileSync(GEN.NAV_PATH, 'utf8');
const NAV = JSON.parse(NAV_TEXT);

/** en.json's words for a dotted key. */
function words(key) {
  const w = GEN.word(EN, key);
  assert.ok(w !== undefined, key + ' is a key in data/i18n/en.json');
  return w;
}

/** web/shared/icons.js's drawing of an icon, as the shell asks for it. */
const ICONS = (() => {
  const ctx = { localStorage: { getItem: () => null, setItem() {} }, document: { documentElement: { style: { setProperty() {} } } } };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, 'shared', 'icons.js'), 'utf8'), ctx);
  return ctx;
})();

/** Every entry of the file by id. */
function byId(nav) {
  const m = new Map();
  for (const c of nav.categories) {
    m.set(c.id, c);
    for (const i of c.items || []) m.set(i.id, i);
  }
  for (const o of nav.outside || []) m.set(o.id, o);
  return m;
}

/** The row in the shell's markup: [{ cls, tabs: [{ href, active, tip, icon, label }] }]. */
function drawnRow(html) {
  const pieces = html.split('<div class="nav-divider"></div>');
  pieces.shift(); // the front door, which the shell draws itself
  pieces[pieces.length - 1] = pieces[pieces.length - 1].split('<div class="spacer"></div>')[0];
  return pieces.map((piece) => {
    const g = /^<span class="([^"]+)">/.exec(piece);
    assert.ok(g, 'a group starts with its class: ' + piece.slice(0, 80));
    const tabs = [];
    const re = /<a href="([^"]*)" class="tab( active)?" data-tip="([^"]*)"><span class="tab-icon"[^>]*>([\s\S]*?)<\/span><span class="tab-label">([^<]*)<\/span><\/a>/g;
    let m;
    while ((m = re.exec(piece))) tabs.push({ href: m[1], active: !!m[2], tip: m[3], icon: m[4], label: m[5] });
    return { cls: g[1], tabs };
  });
}

// Seen red 2026-11-03 with the file's Onboarding and Tasks swapped and the block not written again:
// "web/shared/shell.js's menu is out of date: run node scripts/gen-navigation.js".
test('the menu written into web/shared/shell.js is current with data/gui/navigation.json', () => {
  const have = fs.readFileSync(GEN.SHELL_PATH, 'utf8');
  assert.strictEqual(have, GEN.wanted(), 'web/shared/shell.js\'s menu is out of date: run node scripts/gen-navigation.js');
});

// Seen red 2026-11-03 with the hand-written shell.js of the commit before (HOS_WEB_DIR at a copy
// of it, where it passed with the shipped file) and the file's Onboarding and Tasks swapped: "the
// website's row is the file's (groups and addresses), on /pages/notes.html", the sixth group
// "+ '/onboarding', '/tasks', - '/onboarding'"; with the row drawn from the file (and the block
// written again) the same swap passes. Rung 2 (2026-11-03): seen red with the own-life category's
// words changed to "Life" and this test not yet reading web_label: "own_life's words are en.json's
// Life", 'Home' !== 'Life' (the website's tab, which the generator kept on Home).
test('the row shell.js draws is the file\'s today_row.web, words, icons and lit tab included', () => {
  const entries = byId(NAV);
  const activeOf = NAV.today_row.web_active || {};
  const labelOf = NAV.today_row.web_label || {};
  const want = NAV.today_row.web.map((g) => ({
    cls: g.class,
    tabs: g.items.map((id) => {
      const e = entries.get(id);
      return { id, href: e.web, label: words(labelOf[id] || e.label), icon: e.icon, active: activeOf[id] || id };
    }),
  }));
  // A page for each tab, lighting it the way its page does (its script tag's data-active, the key
  // web_active gives), and one page with no tab: the right tab, and only it, is lit.
  const pages = [
    ['/pages/notes.html', 'notes', null],
    ...want.flatMap((g) => g.tabs.map((t) => [t.href, t.active, t.href])),
  ];
  for (const [page, key, litHref] of pages) {
    const { navHtml } = loadShell({ path: page, active: key, icons: true });
    assert.ok(navHtml, 'the shell wrote its menu on ' + page);
    const drawn = drawnRow(navHtml);
    assert.deepStrictEqual(
      drawn.map((g) => [g.cls, g.tabs.map((t) => t.href)]),
      want.map((g) => [g.cls, g.tabs.map((t) => t.href)]),
      'the website\'s row is the file\'s (groups and addresses), on ' + page,
    );
    want.forEach((g, gi) => g.tabs.forEach((t, ti) => {
      const d = drawn[gi].tabs[ti];
      assert.strictEqual(d.label, t.label, t.id + '\'s words are en.json\'s ' + t.label);
      assert.strictEqual(d.tip, t.label, t.id + '\'s hover words');
      const icon = t.icon === 'humanity' ? 'H' : ICONS.hosIcon(t.icon, 15);
      assert.strictEqual(d.icon, icon, t.id + '\'s icon is icons.js\'s ' + t.icon);
    }));
    const lit = drawn.flatMap((g) => g.tabs).filter((t) => t.active).map((t) => t.href);
    assert.deepStrictEqual(lit, litHref ? [litHref] : [], 'the lit tab on ' + page + ' (data-active ' + key + ')');
  }
});

// Seen red 2026-11-03 with webRow's rules switched off (it returned before checking): all ten
// "was read" ("an id twice: was read", "a word key en.json lacks: was read", ...).
test('a file the website cannot draw is refused, naming the entry', () => {
  const en = fs.readFileSync(GEN.EN_PATH, 'utf8');
  const icons = fs.readFileSync(GEN.ICONS_PATH, 'utf8');
  const entry = (v, id) => byId(v).get(id);
  const cases = [
    ['an id twice', (v) => { entry(v, 'tasks').id = 'maps'; }, 'the entry `maps` is in the file twice'],
    ['a word key en.json lacks', (v) => { entry(v, 'tasks').label = 'nav.taks'; }, 'the entry `tasks`: its label `nav.taks` is not a key in data/i18n/en.json'],
    ['an icon icons.js lacks', (v) => { entry(v, 'tasks').icon = 'tasklistt'; }, 'the entry `tasks`: its icon `tasklistt` is not in web/shared/icons.js'],
    ['an address without its slash', (v) => { entry(v, 'tasks').web = 'tasks'; }, 'the website address `tasks` does not start with /'],
    ['an address twice', (v) => { entry(v, 'tasks').web = '/maps'; }, 'the website address `/maps` is another entry\'s already'],
    ['a row naming no entry', (v) => { v.today_row.web[0].items[0] = 'plya'; }, 'today\'s website row names `plya`, which is no entry'],
    ['a row naming a page with no address', (v) => { v.today_row.web[0].items[0] = 'studio'; }, 'today\'s website row names `studio`, which has no website address'],
    ['a tab twice', (v) => { v.today_row.web[1].items[0] = 'play'; }, 'today\'s website row shows `play` twice'],
    ['a group with no class', (v) => { v.today_row.web[0].class = ' '; }, 'today\'s website row has a group with no class'],
    ['web_active for a tab not in the row', (v) => { v.today_row.web_active.studio = 'studio'; }, 'web_active names `studio`'],
    ['web_label for a tab not in the row', (v) => { v.today_row.web_label.studio = 'nav.studio'; }, 'web_label names `studio`'],
    ['web_label with a key en.json lacks', (v) => { v.today_row.web_label.own_life = 'nav.hoem'; }, 'the key `nav.hoem`, which is not in data/i18n/en.json'],
  ];
  const letThrough = [];
  for (const [what, breakIt, says] of cases) {
    const v = JSON.parse(NAV_TEXT);
    breakIt(v);
    try {
      GEN.webRow(JSON.stringify(v), en, icons);
      letThrough.push(what + ': was read');
    } catch (e) {
      if (!String(e.message).includes(says)) letThrough.push(what + ': refused, but saying ' + JSON.stringify(e.message));
    }
  }
  assert.throws(() => GEN.webRow('{ "categories": [', en, icons), 'a file cut short is refused');
  assert.deepStrictEqual(letThrough, [], 'every breakage refused, naming it');
});

// THE PHONE'S ONE-ROW BAR AND THE MENU PAGE (docs/design/navigation-redesign.md section 11,
// 2026-12-01): the path shell.js works out is the app's (src/gui/pages/menu/crumbs.rs, its test
// cases ported from menu_tests.rs `every_pages_path_starts_at_home_and_ends_at_the_page`), over every
// page the file gives a website address.
// Seen red 2026-12-01 with navCrumbs pushing the parent under Home's own category too (the
// `best.c !== home` test taken out): "under Home's own category, Home is the parent",
// [home humanity, parent humanity, current governance] where [home humanity, current governance] was expected.
test('the breadcrumb\'s path is the app\'s, on every page with a website address', () => {
  const { ctx } = loadShell({ path: '/pages/notes.html', active: 'notes', icons: true });
  const nav = ctx.hosNav;
  assert.ok(nav && typeof nav.crumbs === 'function', 'shell.js gives the Menu page window.hosNav.crumbs');
  // Through Array.from: the shell's arrays are its realm's (deepStrictEqual compares prototypes).
  const roles = (p, h) => Array.from(nav.crumbs(p, h || ''), (l) => l.role + ' ' + l.e.id);
  assert.deepStrictEqual(roles('/humanity'), ['current-home humanity'], 'Home is the H alone, and it is the current page');
  assert.deepStrictEqual(roles('/notes'), ['home humanity', 'parent apps', 'current notes']);
  assert.deepStrictEqual(roles('/pages/notes.html'), ['home humanity', 'parent apps', 'current notes'], 'the page\'s file address is the page');
  assert.deepStrictEqual(roles('/apps'), ['home humanity', 'current apps']);
  assert.deepStrictEqual(roles('/governance'), ['home humanity', 'current governance'], 'under Home\'s own category, Home is the parent');
  assert.deepStrictEqual(roles('/dev', '#claude'), ['home humanity', 'parent dev', 'current claude'], 'a Dev part is a page of the Dev row');
  assert.deepStrictEqual(roles('/dev'), ['home humanity', 'current dev']);
  assert.deepStrictEqual(roles('/menu'), ['home humanity', 'current menu'], 'a page outside the rows with words of its own');
  assert.deepStrictEqual(roles('/chat/read'), ['home humanity', 'current chat'], 'a page under a page\'s address is that page');
  assert.deepStrictEqual(roles('/'), ['home humanity'], 'the front page: the H alone, a link (its words are for System\'s table of contents, 13.39)');
  // Every page with a website address: starts at Home, ends at the page, never names a page twice,
  // at most three levels. Every such page is in the tree, so the Menu page lists it.
  const home = NAV.breadcrumb.home;
  const pages = [];
  for (const c of NAV.categories) {
    if (c.web) pages.push(c);
    for (const i of c.items || []) if (i.web) pages.push(i);
  }
  for (const o of NAV.outside) if (o.web && o.label && o.web !== '/') pages.push(o);
  assert.ok(pages.length > 30, 'sanity: ' + pages.length + ' pages with an address');
  for (const p of pages) {
    const [pathPart, hashPart] = p.web.split('#');
    const levels = nav.crumbs(pathPart, hashPart ? '#' + hashPart : '');
    const ids = levels.map((l) => l.e.id);
    assert.strictEqual(ids[0], home, p.web + ': the path starts at Home: ' + ids);
    assert.strictEqual(ids[ids.length - 1], p.id, p.web + ': the path ends at the page itself: ' + ids);
    assert.ok(ids.every((id, i) => ids.indexOf(id) === i), p.web + ': the path names a page twice: ' + ids);
    assert.ok(levels.length <= 3, p.web + ': at most Home, a parent and the page: ' + ids);
  }
  const listed = new Set(nav.tree.flatMap((c) => [c.id, ...c.items.map((i) => i.id)]));
  const missing = pages.filter((p) => !NAV.outside.includes(p) && !listed.has(p.id)).map((p) => p.id);
  assert.deepStrictEqual(missing, [], 'the Menu page lists every page of the rows that has a website address');
});

// The bar's structure for screen readers (section 11, item 3): a nav named "Where you are" holding
// an ol, the H a link named Home, the parent a link, the current page marked aria-current="page"
// and named with the whole path, each separator hidden from screen readers; Back, Forward and Menu
// buttons named by their words.
// Seen red 2026-12-01 with the current level written as a link (no aria-current): "the current
// page is marked aria-current=page", 0 !== 1.
test('the bar is a named nav holding an ol, the current page marked, the separators hidden', () => {
  // The two rows' bar, chosen: the website's own is the four corners since 2026-12-19 (13.21).
  const { appended } = loadShell({ path: '/notes', active: 'notes', icons: true, local: { humanity_settings: { nav_top_bar: 'rows' } } });
  const tag = (t) => appended.filter((e) => e && e.tagName === t);
  const navs = tag('NAV').filter((e) => e.attrs['aria-label'] === words('nav.breadcrumb_name'));
  assert.strictEqual(navs.length, 1, 'one nav named ' + words('nav.breadcrumb_name'));
  assert.strictEqual(tag('OL').length, 1, 'the path is an ordered list');
  assert.strictEqual(tag('LI').filter((e) => /hos-crumb-(home|parent|current)/.test(e.className)).length, 3, 'H, Apps, Notes: three levels');
  const current = appended.filter((e) => e && e.attrs && e.attrs['aria-current'] === 'page');
  assert.strictEqual(current.length, 1, 'the current page is marked aria-current=page');
  const sep = NAV.breadcrumb.separators.find((s) => s.id === NAV.breadcrumb.default_separator).text;
  assert.strictEqual(current[0].attrs['aria-label'], words('nav.breadcrumb_current').replace('{{page}}', words('nav.notes'))
    .replace('{{path}}', [words('nav.breadcrumb_home'), words('nav.apps'), words('nav.notes')].join(' ' + sep + ' ')), 'its name carries the whole path');
  const links = tag('A').filter((e) => /hos-crumb-face/.test(e.className));
  assert.deepStrictEqual(links.map((a) => [String(a.attrs.href), String(a.attrs['aria-label'])]), [['/humanity', words('nav.breadcrumb_home')], ['/apps', words('nav.apps')]], 'the H and the parent are links');
  const seps = tag('SPAN').filter((e) => e.className === 'hos-crumb-sep');
  assert.ok(seps.length >= 2 && seps.every((s) => s.attrs['aria-hidden'] === 'true' && s.textContent === sep), 'each separator is the middle dot, hidden from screen readers');
  const buttons = tag('BUTTON').map((b) => b.attrs['aria-label']);
  for (const k of ['nav.back', 'nav.forward', 'nav.menu_name']) assert.ok(buttons.includes(words(k)), 'a button named ' + words(k));
});

// The words the path gives a page are the website's (web_label), except where they are the path's
// own Home: the own-life category keeps its own word, Life, as on the phone app, so the path never
// says Home for two places. Play is Play on the website too since 2026-12-19 (/avatar: the website's
// items, equipment and recipe book, beside the download), no longer Download.
test('the path never says Home for two places, and Play is Play on the website', () => {
  const web = GEN.webNav(NAV_TEXT, fs.readFileSync(GEN.EN_PATH, 'utf8'));
  const cat = (id) => web.tree.find((c) => c.id === id);
  assert.strictEqual(cat('own_life').label, words('nav.own_life'), 'own_life keeps its own word');
  assert.notStrictEqual(cat('own_life').label, words('nav.breadcrumb_home'));
  assert.strictEqual(cat('play').label, words('nav.play'));
  assert.strictEqual(cat('play').href, '/avatar');
});

// A DESKTOP-ONLY CATEGORY (Cheats, 2026-12-11; the operator: "Let's add a dedicated cheats button
// between dev and settings"): the game runs on the desktop, so the website's Menu page lists it
// dimmed with "In the desktop app", opening /download, and no breadcrumb path ever names it (its
// /download is the Download page here, outside the rows, since the website's Play opened /avatar
// on 2026-12-19).
// Seen red 2026-12-11 with gen-navigation.js still dropping categories without a website address:
// "Cheats is in the website's tree", undefined.
test('a desktop-only category is listed dimmed, opens /download, and is never in a path', () => {
  const web = GEN.webNav(NAV_TEXT, fs.readFileSync(GEN.EN_PATH, 'utf8'));
  const cheats = web.tree.find((c) => c.id === 'cheats');
  assert.ok(cheats, 'Cheats is in the website\'s tree');
  assert.strictEqual(cheats.desktop, true, 'marked as the desktop app\'s');
  assert.strictEqual(cheats.href, '/download', 'it opens the Download page');
  assert.deepStrictEqual(cheats.items, [], 'no row of its own');
  assert.strictEqual(cheats.label, words('nav.cheats'));
  assert.ok(!web.tree.some((c) => c.id !== 'cheats' && c.desktop), 'only the desktop-only categories are marked');
  const ids = web.tree.map((c) => c.id);
  assert.deepStrictEqual(ids.slice(-3), ['dev', 'cheats', 'settings'], 'between Dev and Settings, as the operator asked');
  const { ctx } = loadShell({ path: '/download', active: 'play', icons: true });
  const roles = Array.from(ctx.hosNav.crumbs('/download', ''), (l) => l.role + ' ' + l.e.id);
  assert.deepStrictEqual(roles, ['home humanity', 'current download'], '/download is the Download page in a path, never Cheats');
  assert.strictEqual(words('nav.in_desktop_app'), 'In the desktop app');
  const broken = JSON.parse(NAV_TEXT);
  broken.categories.find((c) => c.id === 'cheats').web = '/cheats';
  assert.throws(() => GEN.webNav(JSON.stringify(broken), fs.readFileSync(GEN.EN_PATH, 'utf8')), /on the desktop only/, 'a desktop-only category with an address is refused');
});
