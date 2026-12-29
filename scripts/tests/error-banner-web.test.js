// The website's error note says what failed, in dev mode (2026-12-20, BUG-589, GitHub #52).
//
// Run: node --test scripts/tests/error-banner-web.test.js
//
// web/shared/shell.js catches a throw nobody else caught and shows a note at the foot of the page
// instead of a dead page. In #52 the note said "Something went wrong. Try refreshing." and nothing
// else, so a canvas IndexSizeError on the Maps page reached the tester as those words alone. This
// runs shell.js's [error-banner] lines on their own and proves:
//  1. Anyone sees the plain note, its words and its Dismiss button's by key (error_banner.*), and
//     no technical line.
//  2. With Show Expert Details on (hos_show_expert), the note also names the error and the file
//     and line it came from.
//  3. On a developer's own computer (localhost and the like), it does that without the setting.
//  4. A promise nobody caught names its reason the same way.
//  5. The first failure stays on the note; a later one does not replace it.
//  6. The browser's own note that it measures the rest in its next frame is no failure: no note (2026-12-25;
//     every page at 200% on a phone said "Something went wrong").
// Seen red: see the record at the end of this file.

'use strict';

const { test } = require('node:test');
const assert = require('node:assert/strict');
const fs = require('fs');
const path = require('path');
const vm = require('vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const SHELL = path.join(WEB, 'shared', 'shell.js');
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));

/** en.json's words for a dotted key, with {{name}} filled in. */
function enWord(key, vars) {
  let w = key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), EN);
  if (typeof w !== 'string') return key;
  for (const [k, v] of Object.entries(vars || {})) w = w.split('{{' + k + '}}').join(v);
  return w;
}

/** A small element: enough of the DOM for the note. */
function element(tag) {
  const el = {
    tagName: tag.toUpperCase(),
    id: '',
    className: '',
    type: '',
    textContent: '',
    style: {},
    attrs: {},
    children: [],
    parent: null,
    onclick: null,
    setAttribute(k, v) { this.attrs[k] = String(v); },
    getAttribute(k) { return k in this.attrs ? this.attrs[k] : null; },
    appendChild(c) { c.parent = this; this.children.push(c); return c; },
    remove() { if (this.parent) { this.parent.children = this.parent.children.filter((c) => c !== this); this.parent = null; } },
  };
  return el;
}

/** Every element under el, el included. */
function all(el) { return [el, ...el.children.flatMap(all)]; }

/** shell.js's [error-banner] lines, run in a page at `host` with Show Expert Details on or off. */
function page({ host = 'united-humanity.us', expert = false } = {}) {
  const text = fs.readFileSync(SHELL, 'utf8');
  const start = text.indexOf('// [error-banner]');
  const end = text.indexOf('// [/error-banner]');
  assert.ok(start >= 0 && end > start, 'shell.js has the [error-banner] lines');
  const body = element('body');
  const logged = [];
  const sandbox = {
    document: {
      body,
      createElement: element,
      getElementById: (id) => all(body).find((e) => e.id === id) || null,
    },
    location: { hostname: host },
    localStorage: { getItem: (k) => (k === 'hos_show_expert' && expert ? '1' : null) },
    console: { error: (...a) => logged.push(a.map(String).join(' ')), log() {}, warn() {} },
    navWord: enWord,
    String, RegExp, JSON, Object, Array,
  };
  sandbox.window = sandbox;
  vm.createContext(sandbox);
  vm.runInContext(text.slice(start, end), sandbox, { filename: 'shell.js [error-banner]' });
  const note = () => sandbox.document.getElementById('hos-error-banner');
  return { sandbox, body, note, logged };
}

/** The error the Maps page threw in #52, as the browser hands it to window.onerror. */
function mapsThrow(win) {
  const e = new Error("Failed to execute 'addColorStop' on 'CanvasGradient': The provided value (1.0000000000000002) is outside the range (0.0, 1.0).");
  e.name = 'IndexSizeError';
  return win.onerror('Uncaught IndexSizeError: ' + e.message, 'https://united-humanity.us/pages/maps-app.js?v=1', 762, 16, e);
}

/** The note's words, line by line, and its button. */
function read(note) {
  const els = all(note);
  const button = els.find((e) => e.tagName === 'BUTTON');
  const lines = els.filter((e) => e.tagName !== 'BUTTON' && e.children.length === 0 && e.textContent).map((e) => e.textContent);
  return { els, button, lines };
}

test('anyone sees the plain note, its words by key, and no technical line', () => {
  const p = page();
  const handled = mapsThrow(p.sandbox.window);
  assert.equal(handled, true, 'the browser\'s own error report is held back');
  assert.ok(p.note(), 'the note is shown');
  const { els, button, lines } = read(p.note());
  assert.deepEqual(lines, [enWord('error_banner.line')], 'the plain line alone');
  assert.ok(els.some((e) => e.getAttribute('data-i18n') === 'error_banner.line'), 'the line carries its key');
  assert.ok(button, 'the note has a Dismiss button');
  assert.equal(button.textContent, enWord('error_banner.dismiss'));
  assert.equal(button.getAttribute('data-i18n'), 'error_banner.dismiss');
  assert.equal(button.getAttribute('data-i18n-tip'), 'error_banner.dismiss_hint', 'Dismiss has its hint by key');
  assert.equal(button.getAttribute('data-tip-desc'), enWord('error_banner.dismiss_hint'));
  assert.ok(p.logged.some((l) => l.includes('IndexSizeError')), 'the console still gets the whole error');
  button.onclick();
  assert.equal(p.note(), null, 'Dismiss takes the note away');
});

// BUG-877, 2026-12-28: a page whose size watcher moves something the watcher sees again gets this from the browser, which
// then tells it a frame later. Nothing failed. Seen red the same day on the files page.
test('the browser\'s word on a late size change is no failure', () => {
  const p = page();
  for (const said of ['ResizeObserver loop completed with undelivered notifications.', 'ResizeObserver loop limit exceeded']) p.sandbox.window.onerror(said, '', 0, 0, undefined);
  assert.equal(p.note(), null, 'no note');
  mapsThrow(p.sandbox.window);
  assert.ok(p.note(), 'a real failure still has its note');
});

test('with Show Expert Details on, the note names the error and where it came from', () => {
  const p = page({ expert: true });
  mapsThrow(p.sandbox.window);
  const { lines } = read(p.note());
  assert.equal(lines.length, 2, 'the plain line and what failed');
  assert.equal(lines[0], enWord('error_banner.line'));
  assert.equal(lines[1], enWord('error_banner.what_failed_at', {
    what: "IndexSizeError: Failed to execute 'addColorStop' on 'CanvasGradient': The provided value (1.0000000000000002) is outside the range (0.0, 1.0).",
    file: 'maps-app.js',
    line: '762',
  }));
  const detail = all(p.note()).find((e) => e.textContent === lines[1]);
  assert.equal(detail.getAttribute('data-tip-desc'), enWord('error_banner.why_shown'), 'it says why it is shown');
});

test('on a developer\'s own computer the note names what failed without the setting', () => {
  for (const host of ['localhost', '127.0.0.1', 'app.localhost', 'humanity.test']) {
    const p = page({ host });
    mapsThrow(p.sandbox.window);
    assert.equal(read(p.note()).lines.length, 2, host + ' shows what failed');
  }
  const live = page({ host: 'united-humanity.us' });
  mapsThrow(live.sandbox.window);
  assert.equal(read(live.note()).lines.length, 1, 'the live site does not, with the setting off');
});

test('a promise nobody caught names its reason the same way', () => {
  const p = page({ expert: true });
  p.sandbox.window.onunhandledrejection({ reason: new TypeError('relay is not defined') });
  assert.deepEqual(read(p.note()).lines, [enWord('error_banner.line'), enWord('error_banner.what_failed', { what: 'TypeError: relay is not defined' })]);
  const q = page({ expert: true });
  q.sandbox.window.onunhandledrejection({ reason: 'the server said no' });
  assert.deepEqual(read(q.note()).lines, [enWord('error_banner.line'), enWord('error_banner.what_failed', { what: 'the server said no' })]);
});

test('the first failure stays on the note', () => {
  const p = page({ expert: true });
  mapsThrow(p.sandbox.window);
  p.sandbox.window.onerror('later', 'https://united-humanity.us/shared/shell.js', 5, 1, new Error('later'));
  const { lines } = read(p.note());
  assert.ok(lines[1].includes('IndexSizeError'), 'the first error is still the one named');
  assert.equal(all(p.body).filter((e) => e.id === 'hos-error-banner').length, 1, 'one note');
});

// Seen red 2026-12-25 without shell.js's line for it: a note where there is none to show.
test('the browser measuring on in its next frame is no failure', () => {
  const p = page({ expert: true });
  for (const said of ['ResizeObserver loop completed with undelivered notifications.', 'ResizeObserver loop limit exceeded']) {
    assert.equal(p.sandbox.window.onerror(said, 'https://united-humanity.us/tasks', 0, 0, undefined), true);
    assert.equal(p.note(), null, said);
  }
  p.sandbox.window.onerror('ResizeObserver loop', 'https://united-humanity.us/shared/shell.js', 5, 1, new Error('ResizeObserver loop of our own'));
  assert.ok(p.note(), 'one that was thrown is still told');
});

// SEEN RED 2026-12-20, against web/shared/shell.js as it was, with the two marker lines added
// around its old error lines (HOS_WEB_DIR at that copy): all five failed.
//  1: "the line carries its key" (the words were written into the code).
//  2: "the plain line and what failed" (one line: nothing named the error).
//  3: "localhost shows what failed".
//  4: the expected "What failed: TypeError: relay is not defined" was missing.
//  5: no second line to read: "Cannot read properties of undefined (reading 'includes')".
