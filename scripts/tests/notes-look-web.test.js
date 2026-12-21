// The website's Notes page looks like the app's (2026-12-21, docs/design/web-native-parity.md,
// rung 4, Life's first page). The operator: "The app is how the web should look with its widgets,
// styling, elements, etc." The app's Notes (src/gui/pages/notes.rs) is a side panel and the editor:
// the side panel's title at the title size, the "+ New Note" primary button, "Search:" and its box,
// the notes as cards (the open one in the card colour inside a 1 px accent line, the title at the
// body size, when it changed and its first line small and muted), the count under them; the editor's
// title box at the heading size with "Saved" or "Unsaved changes" at its right in their colours, B
// and I, the counts and when it changed, the text box filling the panel, and "Delete Note", which
// asks "Delete this note?" in its own row. The website's drew an uppercase grey "NOTES" beside a
// small bold "+ New", rows with lines between them and a 3 px bar, a bold borderless title among
// grey buttons, a borderless text area, the counts and the save words in a strip at the bottom, a
// trash icon that asked in a pop-up, and page colours of its own.
//
// Run: node --test scripts/tests/notes-look-web.test.js
//
// What it proves:
//  1. The side panel is the app's: its width and colour, the title at the title size, the shared
//     primary button, "Search:" before the shared text box, the notes as cards, the count under them.
//  2. A note's card says what the app's says, in its order: the title, when it changed in the app's
//     words ("Just now", "5m ago"), its first line; and the count is the app's.
//  3. The editor is the app's: the title box at the heading size, Saved or Unsaved changes at its
//     right in their colours, B and I, the counts and when it changed, the shared text box, and
//     Delete Note asking in its own row (Yes, Delete; Cancel), as the app's.
//  4. B and I add their marks at the end of the note, as the app's do (and as their hints say).
//  5. The website's own parts (the Notes and Log tabs, the order of the list, Preview, Export, the
//     lock, the log, the passphrase box) wear the same shared widgets, and the page has no bold, no
//     colour of its own, and no style written into its markup.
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

/** The body of the rule whose selector list is exactly `sel` in `css`. */
function rule(css, sel) {
  const re = /([^{}]+)\{([^{}]*)\}/g;
  let m;
  while ((m = re.exec(css))) if (m[1].trim().replace(/\s+/g, ' ') === sel) return m[2];
  return null;
}

const PAGE = read(path.join(WEB, 'pages', 'notes.html'));
const CSS = strip((/<style>([\s\S]*?)<\/style>/.exec(PAGE) || [, ''])[1]);
const BODY = PAGE.slice(PAGE.indexOf('<body>'));
const APP = read(path.join(WEB, 'pages', 'notes-app.js'));
const EN = JSON.parse(read(path.join(ROOT, 'data', 'i18n', 'en.json')));
const word = (k) => { const v = k.split('.').reduce((o, p) => (o && typeof o === 'object' ? o[p] : undefined), EN); return v; };

/** The start tag of the element with this id in the page. */
function tag(id) {
  const m = new RegExp('<[a-z0-9]+\\b[^>]*\\bid="' + id + '"[^>]*>').exec(BODY);
  assert.ok(m, 'the page has #' + id);
  return m[0];
}
const classes = (t) => ((/\bclass="([^"]*)"/.exec(t) || [, ''])[1]).split(/\s+/);

/**
 * Boot notes-app.js as the browser does (node:vm, a stand-in DOM, the real words) with a store
 * holding `notes`; the elements it wrote and the page's own functions.
 */
async function bootNotes(notes) {
  const t = (k, vars) => {
    const v = word(k);
    let s = typeof v === 'string' ? v : k;
    for (const [n, x] of Object.entries(vars || {})) s = s.split('{{' + n + '}}').join(String(x));
    return s;
  };
  const tn = (k, n, vars) => t(k + (n === 1 ? '.one' : '.other'), Object.assign({ n }, vars || {}));
  const els = {};
  const el = (id) => els[id] || (els[id] = {
    id, value: '', hidden: false, textContent: '', innerHTML: '', disabled: false, checked: false, readOnly: false,
    placeholder: '', style: {}, dataset: {}, className: '', selectionStart: 0, selectionEnd: 0,
    classList: { _s: new Set(), add(c) { this._s.add(c); }, remove(c) { this._s.delete(c); }, toggle(c, on) { if (on === undefined ? !this._s.has(c) : on) this._s.add(c); else this._s.delete(c); }, contains(c) { return this._s.has(c); } },
    addEventListener() {}, setAttribute(a, v) { this['@' + a] = String(v); }, getAttribute(a) { return this['@' + a] === undefined ? null : this['@' + a]; },
    querySelector: () => null, querySelectorAll: () => [], focus() {}, blur() {}, appendChild() {}, setSelectionRange(a, b) { this.selectionStart = a; this.selectionEnd = b; },
  });
  const doc = { getElementById: el, querySelector: () => null, querySelectorAll: () => [], addEventListener() {}, activeElement: null, documentElement: { style: { setProperty() {} } }, createElement: () => el('_made') };
  const store = { notes, log: [], load: async () => {}, problem: () => null, failed: () => null, refresh: async () => {}, save: async () => true };
  const ctx = {
    document: doc, console: { log() {}, info() {}, warn() {}, error() {} },
    localStorage: { getItem: () => null, setItem() {}, removeItem() {} },
    i18n: { t, tn }, setTimeout: () => 0, clearTimeout() {}, crypto: globalThis.crypto, Date,
    holdConfirm: async () => { throw new Error('Delete asks in its own row, never a pop-up'); },
    HosNotes: { openStore: async () => store },
    getPqIdentity: async () => ({ dilithiumPublicHex: 'abc123' }),
    getPqNotesKey: async () => ({}),
    indexedDB: {},
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  for (const f of ['shared/safe-markup.js', 'shared/icons.js', 'pages/notes-app.js']) {
    vm.runInContext(read(path.join(WEB, f)), ctx, { filename: f });
  }
  for (let i = 0; i < 10; i++) await new Promise((r) => setImmediate(r));
  return { el, ctx, store, t, tn };
}

const note = (id, title, content, ago) => ({ id, title, content, encrypted: false, createdAt: Date.now() - ago, updatedAt: Date.now() - ago });

test("the side panel is the app's: its width and colour, the title, the primary button, Search: and its box, cards, the count", () => {
  const side = rule(CSS, '#notes-sidebar, #log-sidebar') || '';
  assert.match(side, /width:\s*220px/, 'the app\'s side panel is 220 points wide');
  assert.match(side, /background:\s*var\(--bg-sidebar\)/, 'in the side panel colour');
  assert.match(side, /padding:\s*8px/, 'with its 8 point margin inside');
  assert.match(side, /border-right:\s*1px solid var\(--border\)/, 'and the line egui draws at its edge');

  // The title: the page's own, at the title size (font_size_title), regular, in the text colour.
  assert.match(tag('notes-heading'), /^<h1\b/, 'the side panel\'s title is the page\'s title');
  assert.match(tag('notes-heading'), /data-i18n="notes\.title"/);
  const title = rule(CSS, '.side-title') || '';
  assert.match(title, /font-size:\s*var\(--text-3xl\)/, 'at the title size');
  assert.match(title, /color:\s*var\(--text\)/, 'in the text colour');
  assert.doesNotMatch(CSS, /text-transform:\s*uppercase/, 'no uppercase title');

  // + New Note: widgets::Button::primary(t("notes.new_note")).
  const add = tag('btn-new-note');
  assert.ok(classes(add).includes('hos-button') && classes(add).includes('primary'), 'the shared primary button: ' + add);
  assert.match(add, /data-i18n="notes\.new_note"/, 'its words "+ New Note", as the app\'s');

  // Search: widgets::search_bar, the label "Search:" before the box.
  assert.match(BODY, /<label for="search-input"[^>]*data-i18n="common\.search_label"[^>]*>Search:<\/label>\s*<input [^>]*id="search-input"/, '"Search:" labels the box, before it');
  assert.ok(classes(tag('search-input')).includes('hos-text'), 'the shared text box');

  // The cards: no fill or line until open, then the card colour inside a 1 px accent line.
  const card = rule(CSS, '.note-item, .log-entry-item') || '';
  assert.match(card, /padding:\s*8px/, 'a card\'s 8 point margin');
  assert.match(card, /border:\s*1px solid transparent/, 'no line until open');
  assert.match(card, /border-radius:\s*var\(--radius\)/, 'the card\'s 4 point corner');
  const open = rule(CSS, '.note-item.active') || '';
  assert.match(open, /background:\s*var\(--bg-card\)/, 'the open note in the card colour');
  assert.match(open, /border-color:\s*var\(--accent\)/, 'inside the accent line');
  assert.doesNotMatch(card + open + (rule(CSS, '.log-entry-item.active') || ''), /border-left/, 'no bar at a card\'s left');
  assert.match(rule(CSS, '.note-item-title, .log-item-title') || '', /font-size:\s*var\(--text-base\)/, 'a card\'s title at the body size');
  assert.match(rule(CSS, '.note-item-date, .note-item-preview, .log-item-date, .log-item-preview') || '', /font-size:\s*var\(--text-sm\);\s*color:\s*var\(--text-muted\)/, 'the rest small and muted');

  // The count: tn("notes.count") small and muted under the list.
  assert.match(BODY, /<div id="note-list"><\/div>\s*<p id="note-count" class="side-count"/, 'the count right under the list');
  assert.match(rule(CSS, '.side-count') || '', /font-size:\s*var\(--text-sm\);\s*color:\s*var\(--text-muted\)/, 'small and muted');
});

test("a note's card says what the app's says, in its order, and the count is the app's", async () => {
  const { el, tn } = await bootNotes([
    note('n1', 'Garden plan', 'Tower A: greens. Tower B: herbs.\nTower C: later.', 5 * 60 * 1000),
    note('n2', 'Mining route', 'M-12 then S-7.', 3 * 3600 * 1000),
  ]);
  const html = el('note-list').innerHTML;
  const garden = html.slice(html.indexOf('Garden plan'), html.indexOf('Mining route'));
  const at = (s) => garden.indexOf(s);
  assert.ok(at('Garden plan') >= 0 && at('5m ago') > at('Garden plan'), 'the title, then when it changed in the app\'s words: ' + garden.slice(0, 300));
  assert.ok(at('Tower A: greens. Tower B: herbs.') > at('5m ago'), 'then its first line');
  assert.ok(!garden.includes('Tower C'), 'only its first line, as the app\'s');
  assert.ok(html.includes('3h ago'), 'hours as the app says them');
  assert.equal(el('note-count').textContent, tn('notes.count', 2), 'the count under the list: "2 notes"');
});

test("the editor is the app's: the title box, Saved or Unsaved changes, B and I, the counts, the text box, Delete Note asking in its row", async () => {
  assert.match(BODY, /<div id="note-head"[^>]*>\s*<input [^>]*id="note-title-input"[^>]*>\s*<span id="status-msg"/, 'the title box, then the save words at its right');
  assert.ok(classes(tag('note-title-input')).includes('hos-text'), 'the title box is the shared text box');
  const titleBox = rule(CSS, '#note-title-input') || '';
  assert.match(titleBox, /font-size:\s*var\(--text-xl\)/, 'at the heading size');
  assert.match(titleBox, /flex:\s*0 1 300px/, 'the app\'s 300 points wide, narrower where the panel is');
  assert.match(rule(CSS, '#status-msg') || '', /margin-left:\s*auto/, 'the save words at the right');
  // An id's colour outranks a class's: Unsaved changes drew muted while this rule had one (seen in
  // the browser 2026-12-21, rgb(148, 148, 159) where the warning colour belonged).
  assert.doesNotMatch(rule(CSS, '#status-msg') || '', /color:/, 'with no colour of its own over Saved\'s and Unsaved\'s');
  assert.match(rule(CSS, '.note-saved') || '', /color:\s*var\(--success\)/, 'Saved in the success colour');
  assert.match(rule(CSS, '.note-unsaved') || '', /color:\s*var\(--warning\)/, 'Unsaved changes in the warning colour');

  // B and I, a line, the counts, a line, Modified: (notes.rs's formatting row).
  assert.match(BODY, /<div id="note-toolbar"[^>]*>\s*<button class="hos-button secondary"[^>]*data-i18n-tip="notes\.bold_hint"[^>]*>B<\/button>\s*<button class="hos-button secondary"[^>]*data-i18n-tip="notes\.italic_hint"[^>]*>I<\/button>\s*<span class="note-sep"[^>]*><\/span>\s*<span id="word-count" class="note-small"><\/span>\s*<span class="note-sep"[^>]*><\/span>\s*<span id="note-modified" class="note-small"><\/span>/, 'B, I, a line, the counts, a line, when it changed');
  assert.match(rule(CSS, '.note-small') || '', /font-size:\s*var\(--text-sm\);\s*color:\s*var\(--text-muted\)/, 'the counts and Modified: small and muted');
  assert.ok(classes(tag('note-content')).includes('hos-text'), 'the text box is the shared one');
  const panel = rule(CSS, '#note-panel, #log-main') || '';
  assert.match(panel, /padding:\s*var\(--page-margin\)/, 'the editor\'s 16 point margin');
  assert.match(panel, /background:\s*var\(--bg-panel\)/, 'in the panel colour');

  // Delete Note, then its question in a row of its own.
  const del = tag('btn-delete-note');
  assert.ok(classes(del).includes('hos-button') && classes(del).includes('danger'), 'Delete Note is the danger button');
  assert.match(del, /data-i18n="notes\.delete_note"/);
  assert.match(BODY, /<span id="delete-confirm" hidden>\s*<span class="note-danger" data-i18n="notes\.delete_question">[^<]*<\/span>\s*<button class="hos-button danger"[^>]*data-i18n="notes\.yes_delete"[^>]*>[^<]*<\/button>\s*<button class="hos-button secondary"[^>]*data-i18n="common\.cancel"[^>]*>/, 'its question, Yes, Delete and Cancel');
  assert.match(rule(CSS, '.note-danger') || '', /color:\s*var\(--danger\)/, 'the question in the danger colour');

  // Opened, the note says Saved, its counts and when it changed; typed into, Unsaved changes;
  // Delete Note asks, Cancel keeps it, Yes, Delete takes it away (no pop-up: holdConfirm throws).
  const { el, ctx, store, t } = await bootNotes([note('n1', 'Garden plan', 'Tower A: greens. Tower B: herbs.', 2 * 86400 * 1000)]);
  ctx.openNote('n1');
  assert.equal(el('status-msg').textContent, t('notes.saved'), 'an opened note says Saved');
  assert.ok(el('status-msg').classList.contains('note-saved'), 'in the success colour');
  assert.equal(el('word-count').textContent, t('notes.word_char_count', { words: 6, chars: 32 }), 'its counts');
  assert.equal(el('note-modified').textContent, t('notes.modified', { when: t('notes.days_ago', { n: 2 }) }), 'when it changed, in the app\'s words');
  ctx.scheduleAutoSave();
  assert.equal(el('status-msg').textContent, t('notes.unsaved'), 'typed into, it says Unsaved changes');
  assert.ok(el('status-msg').classList.contains('note-unsaved') && !el('status-msg').classList.contains('note-saved'), 'in the warning colour');
  ctx.askDeleteNote();
  assert.equal(el('delete-confirm').hidden, false, 'Delete Note asks in its row');
  assert.equal(el('btn-delete-note').hidden, true, 'in the button\'s place');
  ctx.cancelDeleteNote();
  assert.equal(el('delete-confirm').hidden, true, 'Cancel closes the question');
  assert.equal(store.notes.length, 1, 'and keeps the note');
  ctx.askDeleteNote();
  await ctx.deleteActiveNote();
  assert.equal(store.notes.length, 0, 'Yes, Delete takes it away');
});

test('B and I add their marks at the end of the note, as the app\'s do', async () => {
  const { el, ctx } = await bootNotes([note('n1', 'Garden plan', 'Tower A', 1000)]);
  ctx.openNote('n1');
  ctx.addMark('**');
  assert.equal(el('note-content').value, 'Tower A**', 'B adds ** at the end (notes.bold_hint says so)');
  ctx.addMark('_');
  assert.equal(el('note-content').value, 'Tower A**_', 'I adds _ at the end');
  assert.equal(el('status-msg').textContent, word('notes.unsaved'), 'and the note is to be saved');
  assert.match(BODY, /data-on-click="addMark\('\*\*'\)"/, 'B adds **');
  assert.match(BODY, /data-on-click="addMark\('_'\)"/, 'I adds _');
});

test("the website's own parts wear the shared widgets, and the page has no bold, no colour of its own and no style in its markup", () => {
  // The Notes and Log tabs: widgets::tab_bar (ghost buttons, the current one looking primary).
  assert.match(tag('journal-tabs'), /class="hos-tabs"[^>]*role="tablist"/, 'the tabs are the shared tab row');
  for (const id of ['tab-notes', 'tab-log']) {
    const t = tag(id);
    assert.ok(classes(t).includes('hos-button') && classes(t).includes('ghost') && /role="tab"/.test(t), id + ' is a shared tab');
  }
  assert.match(APP, /setAttribute\('aria-selected', isNotes \? 'true' : 'false'\)/, 'the open tab is marked as the shared tab row reads it');

  // Preview, Export, the lock, the log's buttons, the passphrase box's: shared buttons.
  for (const id of ['btn-md-toggle', 'btn-export', 'btn-encrypt-toggle', 'new-entry-btn', 'log-delete-btn', 'unlock-btn', 'log-first-entry']) {
    assert.ok(classes(tag(id)).includes('hos-button'), id + ' is a shared button: ' + tag(id));
  }
  assert.doesNotMatch(APP, /active-toggle|encrypt-on/, 'a button that is on looks like the shared active one');
  for (const id of ['log-search', 'log-entry-title-input', 'log-tag-input', 'log-textarea', 'unlock-pass']) {
    assert.ok(classes(tag(id)).includes('hos-text'), id + ' is the shared text box');
  }
  assert.match(rule(CSS, '#log-entry-title-input') || '', /font-size:\s*var\(--text-xl\)/, 'the log\'s title box at the heading size too');
  assert.match(rule(CSS, '.side-select') || '', /border:\s*1px solid var\(--text-muted\)/, 'the order of the list is a list box with egui\'s outline');
  assert.ok(classes(tag('sort-select')).includes('side-select'));
  assert.match(tag('log-heading'), /^<h1\b[^>]*class="side-title"/, 'the log\'s title as the notes\' title');

  // No bold (egui has no bold face), no colour written in the page, no style in its markup.
  assert.doesNotMatch(CSS, /font-weight:\s*(600|700|bold)/, 'no bold in the page\'s style');
  assert.doesNotMatch(CSS, /#[0-9a-fA-F]{3,8}\b|rgba?\(/, 'no colour of the page\'s own: theme tokens only');
  assert.doesNotMatch(BODY.replace(/<script[\s\S]*?<\/script>/g, ''), /\sstyle="(?!display:\s*none;?")/, 'no style written into the markup but hiding');
  const drawn = APP.replace(/\/\/[^\n]*/g, '');
  assert.doesNotMatch(drawn, /style="/, 'the script writes no style into the markup');
  assert.doesNotMatch(drawn, /'#[0-9a-fA-F]{3,6}'/, 'and no colour: a tag\'s colour is a theme token');
});

test('the checks can fail', () => {
  assert.equal(rule('.a { x: 1 }', '.b'), null, 'a rule the page lacks is not found');
  assert.throws(() => tag('no-such-element-here'), 'an element the page lacks fails');
  assert.deepEqual(classes('<b class="hos-button primary">'), ['hos-button', 'primary']);
});
