// The website's Profile page looks like the app's (2026-12-21, docs/design/web-native-parity.md,
// rung 4). The operator: "The app is how the web should look with its widgets, styling, elements,
// etc." The app's Profile (src/gui/pages/profile_page.rs, profile.rs, profile_links.rs) is a side
// list in its groups' colours and the part it opens: the title at the title size, where its words go
// small and muted, then cards of rows, each its words in a column 140 wide and the box after them.
// The website's was a column 1,400 wide in the middle, the list as boxed buttons in colours of its
// own, each part's title in a tinted band, uppercase grey labels over boxes edged red, green or blue,
// a Public or Friends button with an emoji for each field, and a Height hint cut at "e.g. 5\".
//
// Run: node --test scripts/tests/profile-look-web.test.js
//
// What it proves:
//  1. The side list is the app's: its width and colour, the title, the groups in their colours in the
//     shared side list, the open part marked for a screen reader too.
//  2. A part is the app's: its title at the title size, cards with titles, rows of 140 and 220, two
//     columns from 760 wide, every box the shared one with its words as its label.
//  3. Pronouns, location and website each have the app's Friends only box, which keeps the choice.
//  4. Social links and Streaming draw a link as the app does: its line, then its two boxes and Remove;
//     the links marked I stream here listed under I'm live.
//  5. No field was lost, and the page has no bold, no colour of its own, no style in its markup, and
//     every hint is whole.
//  6. The card of yourself (2027-01-01): what you keep for friends is on it only where a friend looks, as
//     the_page_opens_on_you_as_others_see_you has it for the app.
//
// HOS_WEB_DIR points the web checks at another copy of web/ (used to see each one red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (p) => fs.readFileSync(p, 'utf8').replace(/\r\n/g, '\n');
const strip = (css) => css.replace(/\/\*[\s\S]*?\*\//g, '');

/** The body of the first rule whose selector list is exactly `sel` in `css`. */
function rule(css, sel) {
  const re = /([^{}]+)\{([^{}]*)\}/g;
  let m;
  while ((m = re.exec(css))) if (m[1].trim().replace(/\s+/g, ' ') === sel) return m[2];
  return '';
}

const PAGE = read(path.join(WEB, 'pages', 'profile.html'));
const CSS = strip((/<style>([\s\S]*?)<\/style>/.exec(PAGE) || [, ''])[1]);
const BODY = PAGE.slice(PAGE.indexOf('<body>')).replace(/<!--[\s\S]*?-->/g, '');
const APP = read(path.join(WEB, 'pages', 'profile-app.js'));
const THEME = strip(read(path.join(WEB, 'shared', 'theme.css')));

/** The start tag of the element with this id in the page. */
function tag(id) {
  const m = new RegExp('<[a-z0-9]+\\b[^>]*\\bid="' + id + '"[^>]*>').exec(BODY);
  assert.ok(m, 'the page has #' + id);
  return m[0];
}
const classes = (t) => ((/\bclass="([^"]*)"/.exec(t) || [, ''])[1]).split(/\s+/);
/** One part's markup, from its box to the next part's. */
function part(id) {
  const i = BODY.indexOf('id="tab-' + id + '"');
  assert.ok(i > 0, 'the page has the part ' + id);
  const j = BODY.indexOf('class="prof-tab"', i);
  return BODY.slice(i, j < 0 ? undefined : j);
}

test("the side list is the app's: its panel, the title, the groups in their colours, the open part marked", () => {
  const side = rule(CSS, '#profile-sidebar');
  assert.match(side, /width:\s*210px/, 'the app\'s side panel is 210 points wide');
  assert.match(side, /padding:\s*12px 8px/, 'with its margin');
  assert.match(side, /background:\s*var\(--bg-sidebar\)/, 'in the side panel colour');
  assert.match(BODY, /<div id="profile-sidebar">\s*<h1 data-i18n="nav\.profile">Profile<\/h1>/, 'its title is the page\'s');
  assert.match(rule(CSS, '#profile-sidebar > h1'), /font-size:\s*var\(--text-xl\)/, 'at the heading size');

  const groups = [...BODY.matchAll(/<div class="hos-section-nav (\w+)">\s*<div class="hos-section-nav-group"[^>]*>(\w+)<\/div>([\s\S]*?)<\/div>/g)];
  assert.deepEqual(groups.map((g) => [g[2], g[1]]), [['PUBLIC', 'success'], ['PRIVATE', 'danger']], 'the app\'s groups in its colours');
  const parts = groups.map((g) => [...g[3].matchAll(/data-tab="([^"]+)"/g)].map((m) => m[1]));
  assert.deepEqual(parts, [['you', 'social', 'streaming'], ['interests', 'skills', 'personal-details', 'notes', 'body']], 'what others see first, measurements last');

  // The shared side list (widgets::section_nav).
  assert.match(rule(THEME, '.hos-section-nav.danger'), /--nav-tint:\s*var\(--nav-red\)/, 'private in the app\'s red');
  assert.match(rule(THEME, '.hos-section-nav.success'), /--nav-tint:\s*var\(--success\)/, 'public in green');
  const row = rule(THEME, '.hos-section-nav > button');
  assert.match(row, /min-height:\s*28px/, 'a row 28 tall');
  assert.match(row, /color:\s*var\(--text-muted\)/, 'muted until open');
  const open = rule(THEME, '.hos-section-nav > button.active');
  assert.match(open, /background:\s*color-mix\(in srgb-linear, var\(--nav-tint\) 11\.8%, var\(--bg-sidebar\)\)/, 'open: 30 of 255 of its group\'s colour');
  assert.match(open, /border-color:\s*color-mix\(in srgb-linear, var\(--nav-tint\) 39\.2%, var\(--bg-sidebar\)\)/, 'edged at 100 of 255');

  // Pressing a row opens its part alone and marks the row, for a screen reader too.
  const made = {};
  const el = (key, cls) => made[key] || (made[key] = { attrs: {}, _c: new Set(cls), classList: { add(c) { made[key]._c.add(c); }, remove(c) { made[key]._c.delete(c); } }, setAttribute(a, v) { this.attrs[a] = v; }, removeAttribute(a) { delete this.attrs[a]; } });
  const tabs = ['body', 'notes'].map((id) => el('tab-' + id, id === 'body' ? ['active'] : [])), rows = ['body', 'notes'].map((id) => el('row-' + id, id === 'body' ? ['active'] : []));
  rows[0].attrs['aria-current'] = 'true';
  const ctx = { document: { querySelectorAll: (q) => (q === '.prof-tab' ? tabs : rows), getElementById: (id) => made[id], querySelector: (q) => made['row-' + /data-tab="([^"]+)"/.exec(q)[1]] } };
  vm.createContext(ctx);
  vm.runInContext(APP.slice(APP.indexOf('function showTab'), APP.indexOf('// ── Field map')), ctx);
  ctx.showTab('notes');
  assert.deepEqual([tabs[0]._c.has('active'), tabs[1]._c.has('active')], [false, true], 'only the part pressed shows');
  assert.deepEqual([rows[0].attrs['aria-current'], rows[1].attrs['aria-current']], [undefined, 'true'], 'and its row alone is marked');
});

test("a part is the app's: the title at the title size, cards of rows, two columns where they fit, every box the shared one", () => {
  assert.match(rule(CSS, '.prof-title'), /font-size:\s*var\(--text-3xl\)/, 'a part\'s title at the title size');
  assert.match(rule(CSS, '.prof-small'), /font-size:\s*var\(--text-sm\);\s*color:\s*var\(--text-muted\)/, 'where its words go, small and muted');
  assert.match(rule(CSS, '#profile-main'), /padding:\s*var\(--card-padding\);\s*background:\s*var\(--bg-panel\)/, 'in the panel colour with the card padding');
  for (const id of ['you', 'social', 'streaming', 'interests', 'skills', 'personal-details', 'notes', 'body']) {
    assert.match(part(id), /<h2 class="prof-title"/, id + ' has its title');
  }
  assert.deepEqual([...part('body').matchAll(/<h3 class="hos-card-title"[^>]*>([^<]+)<\/h3>/g)].map((m) => m[1]), ['General', 'Hair', 'Clothing Measurements'], 'Body & Measurements\' cards are the app\'s');
  assert.equal((part('body').match(/class="prof-column"/g) || []).length, 2, 'in two columns');
  assert.match(CSS, /@container \(min-width: 760px\) \{\s*\.prof-columns \{ flex-direction: row;/, 'from 760 wide, as the app\'s');

  // form_row (.hos-form-row, shared-widgets-web): a box 220 wide.
  assert.match(rule(CSS, '.hos-form-row > .hos-text'), /width:\s*220px/, 'the box');

  // Every box is a shared widget, and every one but the add row's has words that name it.
  const boxes = [...BODY.matchAll(/<(?:input|select|textarea)\b[^>]*>/g)].map((m) => m[0]);
  assert.ok(boxes.length > 60, 'the page has its boxes: ' + boxes.length);
  for (const b of boxes) {
    assert.ok(classes(b).includes(/type="checkbox"/.test(b) ? 'hos-check' : 'hos-text'), 'a shared box: ' + b);
    const id = (/\bid="([^"]+)"/.exec(b) || [])[1];
    const named = BODY.includes('for="' + id + '"') || /aria-label=/.test(b) || new RegExp('<label class="prof-check"><input[^>]*id="' + id + '"').test(BODY);
    assert.ok(named, 'its words name it: ' + b);
  }
  assert.doesNotMatch(BODY, /<button\b(?![^>]*(hos-button|prof-section-btn))[^>]*>/, 'every button is the shared one');
});

test('pronouns, location and website each have the app\'s Friends only box, and pressing it keeps the choice', () => {
  for (const f of ['pronouns', 'location', 'website']) {
    const t = tag('privacy-' + f);
    assert.match(t, /type="checkbox"/, f + ' has a box');
    assert.match(t, /data-on-change="togglePrivacy\('/, 'that changes who sees it');
    assert.match(t, /data-i18n-tip="profile\.friends_field_hint"/, 'and says what it does');
    assert.match(BODY, new RegExp('id="privacy-' + f + '"[^>]*><span data-i18n="profile\\.friends_only">Friends only</span>'), 'its words are the app\'s');
  }
  const kept = {}, boxes = {};
  const ctx = {
    document: { getElementById: (id) => boxes[id] || (boxes[id] = { checked: null, classList: { toggle() {} }, setAttribute() {} }) },
    localStorage: { getItem: (k) => kept[k] || null, setItem: (k, v) => { kept[k] = v; } },
  };
  vm.createContext(ctx);
  vm.runInContext(APP.slice(APP.indexOf('var PRIVACY_KEY'), APP.indexOf('// ── Bio character counter')), ctx);
  ctx.loadPrivacy();
  assert.deepEqual(['pronouns', 'location', 'website'].map((f) => boxes['privacy-' + f].checked), [false, true, false], 'a location starts as friends only');
  ctx.togglePrivacy('pronouns');
  assert.equal(boxes['privacy-pronouns'].checked, true, 'pressed, it is ticked');
  assert.equal(JSON.parse(kept.humanity_profile_privacy).pronouns, 'private', 'and the choice is kept');
});

/** renderLinks and renderLive over a stand-in page with the real link rules and `links`. */
function linksPage(links) {
  const make = (tagName) => {
    const e = { tagName, className: '', children: [], attrs: {}, textContent: '', checked: false, disabled: false,
      get firstChild() { return this.children[0] || null; },
      appendChild(c) { this.children.push(c); return c; }, removeChild(c) { this.children.splice(this.children.indexOf(c), 1); },
      setAttribute(a, v) { this.attrs[a] = v; }, addEventListener() {}, classList: { toggle() {} } };
    return e;
  };
  const els = {};
  const ctx = { document: { createElement: make, getElementById: (id) => els[id] || (els[id] = make('div')) }, URL, TextEncoder };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(read(path.join(WEB, 'shared', 'profile-links.js')), ctx);
  vm.runInContext('var SITES = [], TILE = null, pageLive = null, pageLinks = ' + JSON.stringify(links) + '; function linkWord(k) { return k; } function saveAll() {}', ctx);
  vm.runInContext(APP.slice(APP.indexOf('    /** One checkbox with its words and hint'), APP.indexOf('    /** The site picker:')), ctx);
  vm.runInContext(APP.slice(APP.indexOf('    /** The switch and its line:'), APP.indexOf('    /** The switch turned:')), ctx);
  ctx.renderLinks();
  ctx.renderLive();
  const all = (e, f, out = []) => { if (f(e)) out.push(e); e.children.forEach((c) => all(c, f, out)); return out; };
  return { els, all };
}

test("a link is drawn as the app's: its line, then its two boxes and Remove; the stream links listed under I'm live", () => {
  const { els, all } = linksPage([{ url: 'https://example.org/a', friends: false, stream: false }, { url: 'https://example.net/b', friends: true, stream: true }]);
  const rows = els['links-list'].children;
  assert.equal(rows.length, 2, 'a row for each link');
  for (const r of rows) {
    assert.deepEqual(r.children.map((c) => c.className), ['link-line', 'link-line'], 'the link\'s line, then its choices');
    assert.equal(all(r.children[0], (e) => e.tagName === 'a').length, 1, 'the link on the first');
    assert.deepEqual(all(r.children[1], (e) => e.className === 'hos-check').length, 2, 'two shared boxes on the second');
    assert.deepEqual(all(r.children[1], (e) => /hos-button/.test(e.className)).map((e) => e.textContent), ['profile_links.remove'], 'and Remove');
  }
  const streams = all(els['live-streams'], (e) => e.tagName === 'a').map((e) => e.textContent);
  assert.deepEqual(streams, ['https://example.net/b'], 'only the link marked I stream here');
  assert.equal(els['live-note'].className, 'prof-small', 'off: the line is muted');

  const none = linksPage([{ url: 'https://example.org/a', friends: false, stream: false }]);
  assert.deepEqual(none.all(none.els['live-streams'], (e) => e.tagName === 'p').map((e) => e.textContent), ['profile_links.no_streams'], 'none marked: it says so');
  assert.equal(none.els['live-note'].className, 'prof-small warn', 'and why I\'m live is off, in the warning colour');
});

test('no field was lost, and the page has no bold, no colour of its own, no style in its markup, and whole hints', () => {
  const fields = [...(/var FIELDS = \[([\s\S]*?)\];/.exec(APP) || [, ''])[1].matchAll(/'([^']+)'/g)].map((m) => m[1]);
  assert.ok(fields.length > 50, 'the script names its fields: ' + fields.length);
  for (const f of fields) tag('f-' + f);
  assert.match(tag('f-height'), /placeholder="e\.g\. 5'10&quot; or 178 cm"/, 'the Height hint is whole (it was cut at a backslash)');
  for (const p of BODY.matchAll(/placeholder="([^"]*)"/g)) assert.doesNotMatch(p[1], /\\$/, 'a hint cut short: ' + p[1]);

  assert.doesNotMatch(CSS, /font-weight:\s*(500|600|700|800|bold)/, 'no bold in the page\'s style');
  assert.doesNotMatch(CSS, /text-transform:\s*uppercase/, 'no uppercase labels');
  assert.doesNotMatch(CSS, /#[0-9a-fA-F]{3,8}\b(?=[^{}]*[;}])|rgba?\(/, 'no colour of the page\'s own: theme tokens only');
  assert.doesNotMatch(BODY.replace(/<script[\s\S]*?<\/script>/g, ''), /\sstyle="/, 'no style written into the markup');
  const drawn = APP.replace(/^\s*(\/\/|\*|\/\*).*$/gm, '');
  assert.doesNotMatch(drawn, /style="(?!width:' \+ pct)/, 'nor by the script, but a bar\'s own length');
  assert.doesNotMatch(drawn, /\.style\.|cssText/, 'nor set on an element');
  assert.doesNotMatch(drawn, /#[0-9a-fA-F]{3,6}['"]/, 'and no colour');
});

test('the checks can fail', () => {
  assert.equal(rule('.a { x: 1 }', '.b'), '', 'a rule the page lacks is not found');
  assert.throws(() => tag('no-such-element-here'), 'an element the page lacks fails');
  assert.throws(() => part('no-such-part'), 'a part the page lacks fails');
});

// Seen red 2027-01-01 with `open` giving every field: "everyone: no place kept for friends".
test('6. the card shows what is kept for friends only where a friend looks', () => {
  const src = read(path.join(WEB, 'pages', 'profile-card.js'));
  const seen = (now, kept, links, friend) => vm.runInNewContext('(' + /function seen\(forFriend\) \{[\s\S]*?\n  \}/.exec(src)[0] + ')(friend)',
    { field: (n) => now[n] || '', privacyWord: (n) => (kept.includes(n) ? 'friends' : 'public'), pageLinks: links, friend });
  const now = { pronouns: 'they/them', location: 'Silverdale', website: 'https://example.org' };
  const links = [{ url: 'https://example.org/a', friends: false }, { url: 'https://example.org/b', friends: true }];
  const everyone = seen(now, ['location'], links, false), friend = seen(now, ['location'], links, true);
  assert.equal(everyone.location, '', 'everyone: no place kept for friends');
  assert.deepEqual([everyone.pronouns, everyone.website, everyone.links.length], ['they/them', 'https://example.org', 1], 'and the rest');
  assert.deepEqual([friend.location, friend.links.length], ['Silverdale', 2], 'a friend sees both');
  assert.equal(seen({ website: 'ftp://half' }, [], [], true).website, '', 'an address the server refuses is not shown');
  assert.match(read(path.join(WEB, 'pages', 'profile.html')), /id="seen-card"/, 'and the page has the card');
});
