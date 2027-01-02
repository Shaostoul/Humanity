// The website's Menu page looks like the app's (2026-12-20, docs/design/web-native-parity.md, rung 4,
// its first page). The operator: "The app is how the web should look with its widgets, styling,
// elements, etc." The app's Menu (src/gui/pages/menu/mod.rs) lists each page as a plain row, no card
// round it: its icon, its name at the heading size in the regular weight, its hint under it; a
// chapter's heading over a 3 px line in the chapter's colour; the How buttons show choices as big
// radio rows. The website's drew each row as a bordered card with a bold name, its category chapters
// with no colour, and its choices as native radio buttons inside bordered boxes.
//
// Run: node --test scripts/tests/menu-look-web.test.js
//
// What it proves:
//  1. menu.html's rows carry no border or card colour and no bold, the name and hint at the app's
//     sizes, the page you came from marked with the accent's tint and bar.
//  2. Every chapter heading is the heading size over a 3 px line in its colour, and every category
//     of the website's nav tree carries its colour (navigation.json's nav_cat_*, defined in
//     theme.css), which menu-app.js sets on its chapter.
//  4. The four realms on a phone stand one below the other where a word has no room in half the width (2027-01-02: at 200 %
//     they said "G..." and "S..."; seen red that day on the page as it was).
//  3. The shared choice rows (theme.css .hos-option, the Menu and Theme > Menu and corners) are the
//     app's big radio rows: a drawn ring, the words at the heading size in the regular weight.
//
// HOS_WEB_DIR points the web checks at another copy of web/ (used to see each one red).
// Red first on main at 9d30c29f2 (HOS_WEB_DIR): all three failed (a bordered row with a 600 name;
// no colour in the nav tree; a native radio and a 600 name in .hos-option).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const read = (p) => fs.readFileSync(p, 'utf8').replace(/\r\n/g, '\n');
const strip = (css) => css.replace(/\/\*[\s\S]*?\*\//g, '');

/** The body of the rule whose selector list is exactly `sel` in `css`. */
function rule(css, sel) {
  const re = /([^{}]+)\{([^{}]*)\}/g;
  let m;
  while ((m = re.exec(css))) if (m[1].trim() === sel) return m[2];
  return null;
}

const PAGE = read(path.join(WEB, 'pages', 'menu.html'));
const PAGE_CSS = strip((/<style>([\s\S]*?)<\/style>/.exec(PAGE) || [, ''])[1]);
const THEME = strip(read(path.join(WEB, 'shared', 'theme.css')));

test("the Menu's rows are the app's: no card round them, the name at the heading size in the regular weight", () => {
  const row = rule(PAGE_CSS, '.menu-row');
  assert.ok(row, 'menu.html styles .menu-row');
  assert.doesNotMatch(row, /border\s*:|background\s*:/, 'a row has no border and no card colour of its own');
  assert.doesNotMatch(PAGE_CSS, /font-weight:\s*(600|700|800|900|bold)/, 'nothing on the page is bold (egui has no bold face)');
  assert.match(rule(PAGE_CSS, '.menu-row-name') || '', /font-size:\s*var\(--text-xl\)/, 'the name at the heading size');
  assert.match(rule(PAGE_CSS, '.menu-row-hint') || '', /font-size:\s*var\(--text-base\)/, 'the hint at the body size');
  const here = rule(PAGE_CSS, '.menu-row[aria-current]') || '';
  assert.match(here, /color-mix\(in srgb-linear, var\(--accent\) 16%/, 'the page you came from: the accent tint, mixed in linear light as the app mixes it');
  assert.match(here, /inset 4px 0 0 var\(--accent\)/, 'and its 4 px bar at the left');
});

test('the four realms on a phone are never more than two abreast, and one below the other where the letters are large', () => {
  const grid = rule(PAGE_CSS, '.menu-realm-grid') || '';
  assert.match(grid, /repeat\(auto-fit, minmax\(min\(100%, max\(7em, 50% - var\(--space-sm\)\)\), 1fr\)\)/, 'as wide as a word needs, or the whole row');
  assert.match(grid, /font-size:\s*var\(--text-xl\)/, 'measured in the size of its words');
  assert.match(rule(PAGE_CSS, '.menu-realm-word') || '', /line-height:\s*1\.5/, 'the whole height of the word, the tail of a "y" too');
});

test('every chapter heading is the heading size over a 3 px line in its colour, and every category carries one', () => {
  const h2 = rule(PAGE_CSS, '.menu-chapter > h2') || '';
  assert.match(h2, /font-size:\s*var\(--text-xl\)/, 'the heading size');
  assert.match(h2, /border-bottom:\s*3px solid var\(--realm, var\(--accent\)\)/, 'a 3 px line in the chapter colour, the accent for Help and How buttons show');
  const shell = read(path.join(WEB, 'shared', 'shell.js'));
  const tree = /var NAV_TREE = \[([\s\S]*?)\n {2}\];/.exec(shell);
  assert.ok(tree, 'shell.js has the nav tree');
  const cats = tree[1].split('\n').filter((l) => /^ {4}\{ id:/.test(l));
  assert.ok(cats.length >= 5, 'the nav tree has its categories');
  for (const line of cats) {
    const id = /id: "([^"]+)"/.exec(line)[1];
    const colour = /colour: "(--nav-cat-[a-z-]+)"/.exec(line);
    assert.ok(colour, 'the category ' + id + ' carries its colour');
    assert.match(THEME, new RegExp('\\n\\s*' + colour[1] + ':\\s*#'), 'theme.css defines ' + colour[1]);
  }
  const app = read(path.join(WEB, 'pages', 'menu-app.js'));
  assert.match(app, /if \(c\.colour\) sec\.style\.setProperty\('--realm', 'var\(' \+ c\.colour \+ '\)'\)/, 'menu-app.js sets each category chapter its colour');
});

test("the shared choice rows are the app's big radio rows", () => {
  const input = rule(THEME, '.hos-option input') || '';
  assert.match(input, /appearance:\s*none/, 'a drawn ring, not the browser radio');
  assert.match(input, /border:\s*2px solid var\(--text-muted\)/, 'its 2 px ring in the muted text colour');
  assert.match(rule(THEME, '.hos-option input:checked') || '', /border-color:\s*var\(--accent\)/, 'the accent when chosen');
  const words = rule(THEME, '.hos-option strong') || '';
  assert.match(words, /font-size:\s*var\(--text-xl\)/, 'the words at the heading size');
  assert.match(words, /font-weight:\s*var\(--text-weight\)/, 'in the regular weight');
  const chosen = rule(THEME, '.hos-option:has(input:checked)') || '';
  assert.match(chosen, /inset 4px 0 0 var\(--accent\)/, 'the chosen row with its accent bar');
  assert.match(chosen, /color-mix\(in srgb-linear, var\(--accent\) 16%/, 'and its tint mixed in linear light');
});
