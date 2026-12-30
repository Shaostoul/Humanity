// The website's first run asks the language first (2026-12-08, gap C10 (b) of
// docs/design/mobile-pilot.md): the chat's guide (web/chat/chat-onboarding.js) opens on every
// language there is, each by its own name, from the language files themselves; a tap uses the
// language and keeps it; the browser's language is preselected on a first run. Settings' language
// list is the same files'. The desktop app's twin is src/gui/pages/title_language_tests.rs.
//
// Run: node --test scripts/tests/first-run-language-web.test.js
// HOS_WEB_DIR points it at another copy of web/ (how it was seen red).
//
// What it proves:
//  1. i18n.matchLanguage picks the file the desktop picks, for every case in
//     scripts/tests/fixtures/language-match.json (the Rust test reads the same file).
//  2. web/shared/i18n-en.js lists every data/i18n/*.json by its own name, English first, and
//     i18n.languages() hands that list on.
//  3. The guide, run in node:vm over web/shared/i18n-en.js, i18n.js and chat-onboarding.js with
//     the real language files behind fetch: it opens on the language step (heading, the line about
//     English, a button per language by its own name, each a finger's size, no welcome yet); a tap
//     on Español uses Spanish, keeps it for every page (`humanity_language`) and draws the step in
//     Spanish; Continue goes on to the welcome, and Back returns.
//  4. A browser that names French opens a first run in French; a guide reopened from Help keeps
//     the language as it was.
//  5. Settings' language list (web/pages/settings-app.js reflectLanguagePref) holds every language
//     file by its own name, and the page's markup no list of its own.
//  6. Each held phone check in phone-path.json reaches the guide step its name promises.
//
// RED FIRST (2026-12-08), against web/ as it was before (HOS_WEB_DIR on a copy of it):
// "i18n.js has no matchLanguage", "i18n-en.js lists no languages", "the guide does not open on the
// language step", "a browser naming French did not open the first run in French" and "Settings'
// list is the markup's: 5 options written in settings.html".

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const I18N_DIR = path.join(ROOT, 'data', 'i18n');
const FIXTURE = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'language-match.json'), 'utf8'));
const read = (rel) => fs.readFileSync(path.join(WEB, rel), 'utf8');
const en = JSON.parse(fs.readFileSync(path.join(I18N_DIR, 'en.json'), 'utf8'));
const es = JSON.parse(fs.readFileSync(path.join(I18N_DIR, 'es.json'), 'utf8'));
const files = fs.readdirSync(I18N_DIR).filter((f) => f.endsWith('.json'));
const unescape = (s) => String(s).replace(/&quot;/g, '"').replace(/&#39;/g, "'").replace(/&lt;/g, '<').replace(/&gt;/g, '>').replace(/&amp;/g, '&');
const settle = async () => { for (let i = 0; i < 20; i++) await new Promise((r) => setImmediate(r)); };

/** A page in node:vm with the website's words loaded (i18n-en.js, then i18n.js), the real language
 *  files behind fetch, and `languages` as the browser's. */
function page(languages) {
  const store = new Map();
  const ctx = {
    console,
    Promise,
    setTimeout: (f) => setImmediate(f),
    localStorage: { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) },
    navigator: { languages, language: languages[0] },
    CustomEvent: class { constructor(type, init) { this.type = type; this.detail = init && init.detail; } },
    dispatchEvent() {},
    fetch: async (url) => {
      const m = /^\/data\/i18n\/([\w-]+)\.json$/.exec(url);
      const file = m && path.join(I18N_DIR, m[1] + '.json');
      if (!file || !fs.existsSync(file)) return { ok: false };
      return { ok: true, json: async () => JSON.parse(fs.readFileSync(file, 'utf8')) };
    },
    document: {
      documentElement: { setAttribute() {} },
      body: { appendChild: (el) => el },
      createElement: () => overlay(),
      getElementById: () => null,
    },
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  vm.runInContext(read('shared/i18n-en.js'), ctx, { filename: 'i18n-en.js' });
  vm.runInContext(read('shared/i18n.js'), ctx, { filename: 'i18n.js' });
  return { ctx, store };
}

/** A stand-in for the guide's overlay: finds its buttons in the markup it was given, by id and by
 *  the language buttons' class, and keeps their click handlers. */
function overlay() {
  const clicks = {};
  const el = {
    style: {},
    innerHTML: '',
    removed: false,
    remove() { el.removed = true; },
    querySelector(sel) {
      const id = sel.replace(/^#/, '');
      if (!new RegExp('id="' + id + '"').test(el.innerHTML)) return null;
      return { style: {}, removeAttribute() {}, addEventListener: (type, f) => { clicks[id] = f; } };
    },
    querySelectorAll(sel) {
      if (sel !== '.ob-lang') return [];
      return [...el.innerHTML.matchAll(/class="ob-lang" data-lang="([^"]+)"/g)].map((m) => ({
        getAttribute: (a) => (a === 'data-lang' ? m[1] : null),
        addEventListener: (type, f) => { clicks['lang:' + m[1]] = f; },
      }));
    },
  };
  el.clicks = clicks;
  return el;
}

/** The guide opened as the chat opens it for a new identity (or reopened from Help). */
async function guide(languages, how) {
  const p = page(languages);
  const shown = [];
  p.ctx.document.createElement = () => { const o = overlay(); shown.push(o); return o; };
  Object.assign(p.ctx, {
    hosOn: require(path.join(WEB, 'shared', 'safe-markup.js')),
    protectedActionLocked: () => false,
    protectedCurrent: () => null,
    generateMnemonic: async () => 'abandon '.repeat(23) + 'art',
  });
  // app.js's own helpers, which the guide's sentences with markup in them use.
  const app = read('chat/app.js');
  for (const from of ['\nfunction esc(', '\nfunction wordsWithMarkup(']) {
    const at = app.indexOf(from);
    vm.runInContext(app.slice(at, app.indexOf('\n}', at) + 2), p.ctx, { filename: 'app.js' });
  }
  vm.runInContext(read('chat/chat-onboarding.js'), p.ctx, { filename: 'chat-onboarding.js' });
  if (how === 'reopened') vm.runInContext('reopenOnboardingWizard', p.ctx)();
  else await vm.runInContext('showOnboardingWizard', p.ctx)('abandon '.repeat(23) + 'art');
  await settle();
  assert.strictEqual(shown.length, 1, 'the guide opened');
  return { ...p, o: shown[0], i18n: p.ctx.i18n };
}

/** The language buttons drawn, as { code: { name, style } }. */
function languageButtons(html) {
  const out = {};
  for (const m of String(html).matchAll(/<button type="button" class="ob-lang" data-lang="([^"]+)"([^>]*)>([^<]*)<\/button>/g)) {
    out[m[1]] = { name: unescape(m[3]), style: (/style="([^"]*)"/.exec(m[2]) || [])[1] || '' };
  }
  return out;
}

test('i18n.matchLanguage picks what the desktop picks, for every shared case', () => {
  const { ctx } = page(['en']);
  assert.strictEqual(typeof ctx.i18n.matchLanguage, 'function', 'i18n.js has no matchLanguage');
  assert.ok(FIXTURE.cases.length >= 10, 'the shared cases');
  for (const c of FIXTURE.cases) {
    assert.strictEqual(ctx.i18n.matchLanguage(c.wanted, FIXTURE.codes), c.want, JSON.stringify(c.wanted));
  }
});

test('every language file is listed by its own name, English first', () => {
  const { ctx } = page(['en']);
  const listed = ctx.HOS_I18N_LANGUAGES;
  assert.ok(Array.isArray(listed), 'i18n-en.js lists no languages');
  assert.strictEqual(listed[0].code, 'en', 'English first');
  assert.strictEqual(listed.length, files.length, 'one entry per data/i18n file');
  for (const f of files) {
    const meta = JSON.parse(fs.readFileSync(path.join(I18N_DIR, f), 'utf8')).meta;
    const entry = listed.find((l) => l.code === f.replace(/\.json$/, ''));
    assert.ok(entry, f + ' is not listed');
    assert.strictEqual(entry.name, meta.language, f + ' by its own name');
  }
  // Each by code and name; the list's `texts` (which longer files a language has) is the loader's own.
  assert.deepStrictEqual(JSON.parse(JSON.stringify(ctx.i18n.languages())), JSON.parse(JSON.stringify(listed.map((l) => ({ code: l.code, name: l.name, short: l.short })))), 'i18n.languages() hands the list on');
});

test('the guide opens on the language step; a tap uses the language and keeps it', async () => {
  const g = await guide(['tl-PH']);
  const html = g.o.innerHTML;
  const buttons = languageButtons(html);
  assert.ok(html.includes(en.onboarding.language_title), 'the guide does not open on the language step');
  assert.ok(unescape(html).includes(en.onboarding.language_untranslated), 'the line about untranslated words');
  assert.ok(!html.includes(en.onboarding.wizard.welcome), 'the welcome waits for the language');
  for (const l of g.i18n.languages()) {
    assert.ok(buttons[l.code], l.code + ' has no button');
    assert.strictEqual(buttons[l.code].name, l.name, l.code + ' by its own name');
    assert.ok(/min-height:var\(--touch-target\)/.test(buttons[l.code].style), l.code + ' a finger\'s size');
  }
  assert.ok(/id="ob-next"[^>]*min-height:var\(--touch-target\)/.test(html.replace(/\s+/g, ' ')), 'Continue a finger\'s size');
  assert.strictEqual(g.i18n.getLanguage(), 'en', 'Tagalog has no file yet: English stays');

  g.o.clicks['lang:es']();
  await settle();
  assert.strictEqual(g.i18n.getLanguage(), 'es', 'the tapped language is not the one in use');
  assert.strictEqual(g.store.get('humanity_language'), 'es', 'it is kept for every page');
  assert.ok(g.o.innerHTML.includes(es.onboarding.language_title), 'the step is drawn again in Spanish');
  assert.ok(g.o.innerHTML.includes(es.onboarding.language_continue), 'its Continue too');

  g.o.clicks['ob-next']();
  assert.ok(g.o.innerHTML.includes(es.onboarding.wizard.welcome), 'Continue goes on to the welcome, in Spanish');
  assert.strictEqual(g.i18n.getLanguage(), 'es', 'and the language stays');
  g.o.clicks['ob-prev']();
  assert.ok(g.o.innerHTML.includes(es.onboarding.language_title), 'Back returns to the language');
});

test('each phone check opens the named step of the first-run guide', async () => {
  const { pages } = require('../lib/phone-path.json');
  const g = await guide(['en']);
  const w = en.onboarding.wizard;
  const titles = {
    first_run_language: en.onboarding.language_title,
    first_run_key: w.welcome,
    first_run_phrase: w.phrase_title,
    first_run_what: w.what,
    first_run_people: w.people,
    first_run_ready: w.ready,
  };
  const count = g.ctx.onboardSteps().length;
  for (let i = 0; i < count; i++) {
    if (i) g.o.clicks['ob-next']();
    const page = pages.find((p) => p.then === 'wizard:' + i);
    assert.ok(page && page.held, 'missing phone check for step ' + (i + 1));
    assert.ok(titles[page.name] && unescape(g.o.innerHTML).includes(titles[page.name]),
      page.name + ' opens the wrong step (' + (i + 1) + ')');
    assert.strictEqual(g.o.innerHTML.includes('id="ob-skip"'), i < count - 1, 'Skip only before the last step');
  }
});

test('a browser naming French opens a first run in French; a reopened guide keeps the language', async () => {
  const first = await guide(['fr-CA', 'en-US']);
  assert.strictEqual(first.i18n.getLanguage(), 'fr', 'a browser naming French did not open the first run in French');
  const fr = JSON.parse(fs.readFileSync(path.join(I18N_DIR, 'fr.json'), 'utf8'));
  assert.ok(first.o.innerHTML.includes(fr.onboarding.language_title), 'the step is drawn in French');

  const again = await guide(['fr-CA', 'en-US'], 'reopened');
  assert.strictEqual(again.i18n.getLanguage(), 'en', 'a guide reopened from Help changed the language by itself');
});

test('Settings offers every language file by its own name, its markup no list of its own', () => {
  const html = read('pages/settings.html');
  const select = /<select[^>]*id="pref-language"[^>]*>([\s\S]*?)<\/select>/.exec(html);
  assert.ok(select, 'the page has its language list');
  const written = [...select[1].matchAll(/<option value="([^"]+)"/g)].map((m) => m[1]);
  assert.deepStrictEqual(written, ['en'], 'Settings\' list is the markup\'s: ' + written.length + ' options written in settings.html');

  const { ctx } = page(['en']);
  const options = written.map((v) => ({ value: v, textContent: 'English' }));
  const sel = { options, value: 'en', appendChild: (o) => options.push(o) };
  ctx.document.getElementById = (id) => (id === 'pref-language' ? sel : null);
  ctx.document.createElement = () => ({});
  const src = read('pages/settings-app.js').replace(/\r\n/g, '\n');
  const start = src.indexOf('function reflectLanguagePref');
  vm.runInContext(src.slice(start, src.indexOf('\n}\n', start) + 3), ctx, { filename: 'settings-app.js#reflectLanguagePref' });
  vm.runInContext('reflectLanguagePref', ctx)();
  for (const l of ctx.i18n.languages()) {
    const o = options.find((x) => x.value === l.code);
    assert.ok(o, 'Settings offers ' + l.code + ' as nothing');
    assert.strictEqual(o.textContent, l.name, l.code + ' by its own name');
  }
});
