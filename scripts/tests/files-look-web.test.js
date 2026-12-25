// The website's Files page looks like the app's (2026-12-21, docs/design/web-native-parity.md,
// rung 4). The app's (src/gui/pages/files.rs and files/): the page's name at the title size with its
// buttons beside it, then cards side by side: the places at the top of the left one in the launcher's
// red, green and blue, the list under them, the item, its details. The website had the width of a
// column, boxes, buttons and pills of its own, bold names, its actions in a row of their own, and
// panes that did not start level: a rule meant for a line in an empty pane pushed the empty middle
// and right panes a third of their width down the page (its entry in docs/BUGS.md).
//
// Run: node --test scripts/tests/files-look-web.test.js
//
// What it proves:
//  1. No rule but the panes' own reaches an empty pane's margins: the three start level.
//  2. The heading row is the app's: the name, Add to Files, Suggest a category, Refresh, the view
//     switch and How this page works, in that order; another place shows its name and the fold alone.
//  3. The Gallery and the Admin section sit beside the places, each in a card.
//  4. Every button, box and tick is a shared widget, a small button the small size.
//  5. A tile and an item's details are in the app's order, with its colours.
//  6. No bold, and no colour of the page's own.
//
// HOS_WEB_DIR points the checks at another copy of web/ (used to see each one red).

'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const H = require('./files-web-harness.js');

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, '..', '..', 'web');
const read = (...p) => fs.readFileSync(path.join(WEB, ...p), 'utf8').replace(/\r\n/g, '\n');
const strip = (css) => css.replace(/\/\*[\s\S]*?\*\//g, '');
const FILES = strip(read('shared', 'files.css')), PLACES = strip(read('shared', 'files-places.css')), THEME = strip(read('shared', 'theme.css'));

/** Each rule of `css` as [selector, body]. */
function rules(css) {
  return [...css.matchAll(/([^{}]+)\{([^{}]*)\}/g)].map((m) => [m[1].trim().replace(/\s+/g, ' '), m[2]]);
}
const rule = (css, sel) => (rules(css).find((r) => r[0] === sel) || [, ''])[1];
const classes = (el) => String(el.className || '').split(/\s+/);
const all = (el, f, out = []) => { for (const c of el.children || []) { if (f(c)) out.push(c); all(c, f, out); } return out; };
const { openPage, item, listAnswer, listRoutes, byId, text, ME, fakeSession } = H;

const ITEMS = [
  item({ id: 1, title: 'Dusk', uploader_key: ME, uploader_name: 'Me', description: 'From the ridge.', picks: 7 }),
  item({ id: 2, title: 'Slow spin', kind: 'video', url: '/uploads/2_b.mp4', featured: 'main', picks: 3 }),
];
const open = (over) => openPage(Object.assign({ view: 'panes', routes: listRoutes(listAnswer(ITEMS)) }, over));

test('the three panes start level: nothing but their own rules reaches an empty pane', () => {
  for (const [name, css] of [['files.css', FILES], ['files-places.css', PLACES]]) {
    for (const [sel, body] of rules(css)) {
      for (const one of sel.split(',').map((s) => s.trim())) {
        if (!/^\.(files-pane|files-face-pane|files-details-pane|files-pane-empty)$/.test(one)) continue;
        assert.doesNotMatch(body, /margin(-top)?:/, name + ' ' + one + ' moves a pane: ' + body.trim());
      }
    }
  }
  assert.match(rule(PLACES, '.files-hint.files-pane-empty'), /margin-top:\s*30%/, 'a line in an empty pane keeps its place');
});

test("the heading row is the app's: the name, the list's actions, the view switch, then How this page works", async () => {
  const { doc } = await open();
  const row = byId(doc, 'files-title').parentNode;
  assert.deepEqual(row.children.map((c) => c.id || c.className).slice(0, 2), ['files-title', 'files-actions'], 'the actions beside the name');
  assert.deepEqual(byId(doc, 'files-actions').children.map((c) => c.id), ['files-add-btn', 'files-suggest-btn', 'files-refresh', 'files-view-switch'], "in the app's order");
  assert.ok(classes(byId(doc, 'files-refresh')).includes('ghost'), 'Refresh is the quiet one');
  assert.match(rule(FILES, '.files-head h1'), /font-size:\s*var\(--text-3xl\);\s*font-weight:\s*var\(--text-weight\)/, 'the name at the title size');
  assert.match(rule(FILES, '#files-root'), /max-width:\s*none/, "the page is the window's width");
  byId(doc, 'files-place-shared-files').click();
  assert.equal(byId(doc, 'files-actions').hidden, true, 'Shared files has its own actions');
  byId(doc, 'files-place-shared').click();
  assert.equal(byId(doc, 'files-actions').hidden, false, 'and the list its own again');
});

test('the Gallery and the Admin section sit beside the places, each in a card', async () => {
  const { doc } = await open({ view: 'gallery', session: fakeSession({ role: 'admin' }) });
  assert.deepEqual(byId(doc, 'files-columns').children.map((c) => c.id), ['files-tabs-wrap', 'files-main', 'files-admin-wrap'], 'the places, then what they show');
  assert.equal(byId(doc, 'files-places').parentNode.id, 'files-tabs-wrap', 'in the Gallery the places are in the left card');
  assert.match(FILES, /\.files-columns:has\(> #files-tabs-wrap > \.files-places\) \{ display: grid; grid-template-columns: minmax\(0, 0\.28fr\) minmax\(0, 0\.72fr\)/, 'the left the list pane\'s share of the width');
  const card = rule(FILES, '.files-columns:has(> #files-tabs-wrap > .files-places) > div');
  assert.match(card, /background:\s*var\(--card-ground\);\s*border:\s*var\(--line\)/, 'each a card');
  const nav = byId(doc, 'files-places');
  assert.deepEqual(nav.children.map((g) => g.className), ['hos-section-nav danger', 'hos-section-nav success', 'hos-section-nav info'], 'the places are the shared side list in red, green and blue');
});

test('every button, box and tick is a shared widget; a small button is the small size', async () => {
  const { doc } = await open();
  byId(doc, 'files-add-btn');
  const root = byId(doc, 'files-title').parentNode.parentNode.parentNode;
  const buttons = all(root, (e) => e.tagName === 'BUTTON');
  assert.ok(buttons.length > 8, 'the page has its buttons: ' + buttons.length);
  for (const b of buttons) {
    const own = classes(b).some((c) => /^(hos-button|files-row|files-thumb|how-toggle)$/.test(c)) || classes(b.parentNode).includes('hos-section-nav');
    assert.ok(own, 'a shared button: ' + (b.id || b.className || text(b)));
  }
  for (const b of all(root, (e) => e.tagName === 'SELECT' || (e.tagName === 'INPUT' && e.type !== 'file'))) {
    assert.ok(classes(b).includes(b.type === 'checkbox' ? 'hos-check' : 'hos-text'), 'a shared box: ' + b.id);
  }
  // And in every form the page can open.
  for (const f of ['files-add', 'files-admin', 'files-app', 'files-edit', 'files-item', 'files-shared', 'files-takedown', 'shared-files-upload']) {
    const src = read('pages', f + '.js');
    for (const m of src.matchAll(/\{ type: '(checkbox|radio)',([^}]*)/g)) assert.match(m[2], new RegExp("className: 'hos-" + (m[1] === 'radio' ? 'radio' : 'check')), f + ': a shared ' + m[1]);
    for (const m of src.matchAll(/className: '([^']*files-(?:select|input|search)[^']*)'/g)) assert.match(m[1], /^hos-text /, f + ': a shared box: ' + m[1]);
    assert.doesNotMatch(src, /files-btn(?!-rgb)/, f + ' draws no button of its own');
  }
  assert.match(rule(THEME, '.hos-button.sm'), /font-size:\s*var\(--text-sm\)/, "the app's small button");
});

test("a tile and an item's details are in the app's order, with its colours", async () => {
  const gallery = await open({ view: 'gallery' });
  const tile = all(byId(gallery.doc, 'files-grid'), (e) => e.dataset && e.dataset.id === '2')[0];
  assert.deepEqual(tile.children.slice(1).map((c) => classes(c)[0]), ['files-tile-title', 'files-tile-line', 'files-tile-meta', 'files-badges', 'files-tile-actions'], 'picture, title, by whom, its facts, its buttons');
  assert.ok(classes(tile).includes('files-tile-featured'), 'a featured one edged in the accent');
  assert.match(rule(FILES, '.files-tile-featured'), /border-color:\s*var\(--accent\)/);
  for (const [cls, token] of [['', '--info'], ['-label', '--warning'], ['-kept', '--success'], ['-featured', '--accent']]) {
    const body = rule(FILES, '.files-badge' + cls);
    assert.match(body, new RegExp('color:\\s*var\\(' + token + '\\)'), 'files-badge' + cls + ' in its colour');
    assert.doesNotMatch(body, /border/, 'a word, not a pill');
  }

  const { doc } = await open();
  all(byId(doc, 'files-grid'), (e) => classes(e).includes('files-row'))[0].click();
  const parts = byId(doc, 'files-item-info').children.map((c) => c.id || classes(c).pop());
  const order = ['files-viewer-title', 'files-item-by', 'files-item-counts', 'files-item-buttons', 'files-item-description', 'files-item-licence', 'files-item-files'];
  assert.deepEqual(parts.filter((p) => order.includes(p)), order, 'who and how much, the buttons, what was said, the licence, the files');
  const buttons = all(byId(doc, 'files-item-info'), (e) => e.tagName === 'BUTTON');
  assert.deepEqual(buttons.slice(0, 3).map(text), ['Edit', 'Copy link', 'Remove item'], "its uploader's buttons, Edit first");
  assert.ok(buttons.slice(0, 3).every((b) => !classes(b).includes('sm')), "each a button's own size");
});

test("no bold, and no colour of the page's own", () => {
  for (const [name, css] of [['files.css', FILES], ['files-places.css', PLACES]]) {
    assert.doesNotMatch(css, /font-weight:\s*(500|600|700|800|bold)/, name + ' has no bold');
    assert.doesNotMatch(css, /#[0-9a-fA-F]{3,8}\b(?=[^{}]*[;}])|rgba?\(/, name + ' takes theme tokens only');
  }
});

test('the checks can fail', () => {
  assert.equal(rule(FILES, '.no-such-rule'), '', 'a rule the styles lack is not found');
  assert.deepEqual(rules('.a, .b { margin: 1px }'), [['.a, .b', ' margin: 1px ']], 'a list of selectors is read whole');
});
