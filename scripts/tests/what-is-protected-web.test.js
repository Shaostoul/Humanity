// What is protected, and what is not, one press away on the website (2026-12-08, gap F3 of
// docs/design/mobile-pilot.md): docs/user/what_is_protected.md in the Library, linked from the
// first run's welcome step and from the chat's Safety panel. The native twin is
// src/gui/pages/safety_what_is_protected_tests.rs (and title_language_tests.rs for the welcome).
//
// Run: node --test scripts/tests/what-is-protected-web.test.js
// HOS_WEB_DIR points it at another copy of web/ (how it was seen red).
//
// What it proves, each from what the page DRAWS:
//  1. The Library holds the page under the slug every link names (`what-is-protected`, the slug
//     web/pages/library-app.js `slugOf` and the desktop's library_slug_of_file derive), its shipped
//     copy the source document's (scripts/build-library.js was run), on the Your Privacy shelf.
//  2. The page names no algorithm (it is for people new to technology; docs/reference/cryptography.md
//     is where algorithms are named) and uses the account words of CLAUDE.md.
//  3. The chat's Safety panel (web/chat/chat-privacy.js `safetyPanelHtml`, run in node:vm) has the
//     section first: its heading and words from data/i18n/en.json and the link with its hint.
//  4. The first run's welcome step (web/chat/chat-onboarding.js `step0`) links it, words and hint
//     by key, a finger's size.
//
// RED FIRST (2026-12-08), against web/ as it was before (HOS_WEB_DIR on a copy of it): "the panel
// has no what-is-protected section" and "the welcome step does not link /library#what-is-protected".
// Tests 1 and 2 guard the page itself and the Library's copy of it.

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const H = require('./wip-shell-harness.js');
const ROOT = H.ROOT;
const WEB = H.WEB;
const SLUG = 'what-is-protected';
const HREF = '/library#' + SLUG;
const SOURCE = path.join(ROOT, 'docs', 'user', 'what_is_protected.md');

/** The slug a Library file gets, exactly as web/pages/library-app.js `slugOf` derives it. */
const slugOf = (file) => String(file).replace(/\.md$/i, '').replace(/_/g, '-').toLowerCase();

/** The `<a ...>` element in `html` whose href is `href`, with its attributes and its text, or null. */
function linkTo(html, href) {
  const re = /<a\b([^>]*)>([\s\S]*?)<\/a>/g;
  let m;
  while ((m = re.exec(String(html)))) {
    const attrs = {};
    for (const a of m[1].matchAll(/([\w-]+)="([^"]*)"/g)) attrs[a[1]] = a[2];
    if (attrs.href === href) return { attrs, text: m[2].replace(/<[^>]+>/g, '').trim() };
  }
  return null;
}

const unescape = (s) => String(s).replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&');

test('the Library ships the page under the slug the links name, on the Your Privacy shelf', () => {
  const index = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'library', 'index.json'), 'utf8'));
  const shelf = index.categories.find((c) => (c.docs || []).some((d) => slugOf(d.file) === SLUG));
  assert.ok(shelf, 'the Library has no document with the slug ' + SLUG);
  assert.strictEqual(shelf.name, 'Your Privacy', 'it sits with the other privacy pages');
  const doc = shelf.docs.find((d) => slugOf(d.file) === SLUG);
  const shipped = fs.readFileSync(path.join(ROOT, 'data', 'library', doc.file), 'utf8');
  const firstLine = (s) => s.split(/\r?\n/)[0];
  assert.strictEqual(firstLine(shipped), firstLine(fs.readFileSync(SOURCE, 'utf8')), 'the shipped copy is the page (run node scripts/build-library.js)');
});

test('the page is in plain words: no algorithm named, the account words kept', () => {
  const text = fs.readFileSync(SOURCE, 'utf8');
  for (const word of ['Dilithium', 'Kyber', 'ML-DSA', 'ML-KEM', 'AES', 'BLAKE3', 'PBKDF2', 'Ed25519', 'X25519', 'SHA-256', 'BIP39']) {
    assert.ok(!text.includes(word), 'the page names ' + word + ': algorithms belong in docs/reference/cryptography.md');
  }
  assert.ok(!/seed phrase/i.test(text), '"recovery phrase", never "seed phrase"');
  assert.ok(!/no account/i.test(text), '"no sign-up", never "no account"');
  assert.ok(/recovery phrase/.test(text) && /no sign-up/i.test(text), 'it says both');
  // What nobody can protect names which of the three each limit is (CLAUDE.md, 2026-09-18).
  assert.ok(/\*This is a law\.\*/.test(text), 'the court order is named a law');
  assert.ok(/\*This is a platform holder's rule\.\*/.test(text), 'the browsers\' notice services are named a platform holder\'s rule');
});

/** chat-privacy.js run in node:vm with what its Safety panel needs and nothing else. */
function loadSafetyPanel() {
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    document: { getElementById: () => null, querySelector: () => null, querySelectorAll: () => [] },
    setTimeout: () => 0,
    clearTimeout() {},
    handleMessage() {},
    i18n: { t: H.t, has: () => true },
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  for (const rel of ['shared/reach.js', 'chat/chat-privacy.js']) {
    vm.runInContext(fs.readFileSync(path.join(WEB, rel), 'utf8'), ctx, { filename: rel });
  }
  return vm.runInContext('safetyPanelHtml', ctx);
}

test('the chat\'s Safety panel has the section first, words and hint by key', () => {
  const html = loadSafetyPanel()({ known: true, rows: [], chosen: [], ticksInUse: '', requests: [], groupReports: null, blocked: [], blockedUnread: [] });
  assert.ok(html.includes('data-protected-page'), 'the panel has no what-is-protected section');
  assert.ok(html.indexOf('data-protected-page') < html.indexOf('Who can reach me'), 'it comes first, as on the desktop');
  assert.ok(html.includes(H.t('protected_page.heading')), 'the heading is en.json\'s');
  assert.ok(unescape(html).includes(H.t('protected_page.body')), 'the words are en.json\'s');
  const a = linkTo(html, HREF);
  assert.ok(a, 'the section links ' + HREF);
  assert.strictEqual(a.attrs['data-i18n-tip'], 'protected_page.open_hint');
  assert.strictEqual(a.text, H.t('protected_page.open'));
  assert.strictEqual(unescape(a.attrs['data-tip-desc']), H.t('protected_page.open_hint'));
  assert.ok(/min-height:var\(--touch-target\)/.test(a.attrs.style), 'a finger\'s size');
});

test('the first run\'s welcome step links the page, words and hint by key', () => {
  const ctx = { console, i18n: { t: H.t }, wordsWithMarkup: (words) => words }; // app.js's helper, whose sentences this test does not read
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(fs.readFileSync(path.join(WEB, 'chat', 'chat-onboarding.js'), 'utf8'), ctx, { filename: 'chat-onboarding.js' });
  const html = vm.runInContext('step0', ctx)();
  const a = linkTo(html, HREF);
  assert.ok(a, 'the welcome step does not link ' + HREF);
  assert.strictEqual(a.attrs['data-i18n'], 'onboarding.protected_link');
  assert.strictEqual(a.attrs['data-i18n-tip'], 'onboarding.protected_link_hint');
  assert.strictEqual(a.attrs.target, '_blank', 'a new tab, so the guide stays');
  assert.strictEqual(a.text, H.t('onboarding.protected_link'));
  assert.strictEqual(unescape(a.attrs['data-tip-desc']), H.t('onboarding.protected_link_hint'));
  assert.ok(/min-height:var\(--touch-target\)/.test(a.attrs.style), 'a finger\'s size');
});
