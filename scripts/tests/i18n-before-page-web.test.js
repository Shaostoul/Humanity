// A page's words are there before its own scripts run (BUG-586, GitHub #56).
//
// Run: node --test scripts/tests/i18n-before-page-web.test.js
//
// web/shared/i18n.js says it at its top: a page that builds with i18n.t() loads its own words
// (/shared/words/en/<page>.js, made by scripts/page-words.js) and i18n.js itself, before its own script.
// Until 2027-01-02 shell.js loaded both on every page that did not, as scripts it adds, which run whenever they arrive:
// after the page's own scripts on the chat page, every time (BUG-586). Each page script's word
// helper gives the key while i18n.js is not there, so whatever a page built then showed the key,
// and kept it: the chat page's storage card read "storage_card.title" for good, and a returning
// person's panels, drawn while "Connecting…", showed notifications.channel,
// chat.right_panel.no_users and the rest.
//
// What it proves, for every page in web/ (its <script> tags in order, inline ones too):
//  1. A script that asks for words (i18n.t, tn, hint, fill, html or apply) comes after
//     the page's own words and then /shared/i18n.js, both plain scripts (no async, no defer, so each
//     runs before the next). shell.js is not counted: it carries its own English for the moment
//     before the words arrive (its `word`).
//     Every page with the shell loads both before it, and a page's list is its own, not another's.
//  2. The chat page, where #56 was found, loads them after its preflight and before shell.js.
//  3. shell.js, which draws the bar and the warning strip as the page loads on every page, carries
//     the English of every key it names in script (NAV_WORDS, from gen-navigation.js BAR_KEYS),
//     unless its markup writes the English beside the key.
//  4. No page loads a script twice, and no tag carries an attribute twice (a browser keeps the first and
//     drops the second without a word). Two branches joined on 2026-12-22 left four pages loading the
//     words two or three times and eight tags with two word keys, and nothing else noticed.
//  5. Each check can fail: a page with the words after its script, without them, or with them the
//     wrong way round or deferred is caught, and so is a shell key with no English.
//
// HOS_WEB_DIR points it at another copy of web/ (used to see it red).

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const WEB = process.env.HOS_WEB_DIR || path.join(__dirname, '..', '..', 'web');

/** A script that asks for words by key at some point. */
const ASKS = /\bi18n\.(t|tn|hint|fill|html|apply)\s*\(/;
/** Scripts that carry their own English for the moment before i18n.js is there. */
const OWN_ENGLISH = new Set(['/shared/shell.js']);

/** Every .html under `dir` (the bundled vendor folders left out). */
function pages(dir, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) {
      if (e.name !== 'vendor' && e.name !== 'node_modules') pages(p, out);
    } else if (e.name.endsWith('.html')) out.push(p);
  }
  return out;
}

/** A page's scripts in order: { src (path, no query), late (async or defer), text (inline) }. */
function scripts(html) {
  const out = [];
  for (const m of html.matchAll(/<script\b([^>]*)>([\s\S]*?)<\/script>/g)) {
    const attrs = m[1];
    const src = /\bsrc\s*=\s*"([^"]*)"|\bsrc\s*=\s*'([^']*)'|\bsrc\s*=\s*([^\s>]+)/.exec(attrs);
    const type = /\btype\s*=\s*"?([^"\s>]+)/.exec(attrs);
    if (type && !/javascript|module/.test(type[1])) continue; // data blocks (application/ld+json)
    out.push({
      src: src ? (src[1] || src[2] || src[3]).split('?')[0] : null,
      late: /\b(async|defer)\b/.test(attrs) || (type && type[1] === 'module'),
      text: src ? '' : m[2],
    });
  }
  return out;
}

/** A page's own words (scripts/page-words.js). */
const WORDS = /^\/shared\/words\/en\/([\w-]+)\.js$/;

/** What is wrong with one page's order, in words, or [] (`read`: a script's text by its path). */
function problems(html, read) {
  const list = scripts(html);
  const en = list.findIndex((s) => WORDS.test(s.src));
  const i18n = list.findIndex((s) => s.src === '/shared/i18n.js');
  const out = [];
  list.forEach((s, i) => {
    if (s.src && (s.src.startsWith('/shared/i18n') || OWN_ENGLISH.has(s.src))) return;
    const text = s.src ? read(s.src) : s.text;
    if (text === null || !ASKS.test(text)) return;
    const who = s.src || 'an inline script';
    if (en < 0 || i18n < 0) out.push(who + ' asks for words, and the page does not load ' + (en < 0 ? 'its own list of them' : '/shared/i18n.js') + ' itself');
    else if (!(en < i18n && i18n < i)) out.push(who + ' asks for words before the page\'s own list and then /shared/i18n.js have run');
    else if (list[en].late || list[i18n].late) out.push('the words load async or deferred, so ' + who + ' can run first');
  });
  return out;
}

/** What a page has twice, in words, or []: a script it loads twice, an attribute twice on one tag. */
function twice(html) {
  const out = [], page = html.replace(/<!--[\s\S]*?-->/g, '');
  const srcs = scripts(page).map((s) => s.src).filter(Boolean);
  for (const s of new Set(srcs.filter((x, i) => srcs.indexOf(x) !== i))) out.push('loads ' + s + ' twice');
  const markup = page.replace(/(<(script|style)\b[^>]*>)[\s\S]*?<\/\2>/g, '$1');
  for (const [tag] of markup.matchAll(/<[a-z][a-z0-9-]*(?:\s+[^\s=>"']+(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>"']+))?)*\s*\/?>/g)) {
    const names = [...tag.matchAll(/\s([^\s=>"'/]+)(?:\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>"']+))?/g)].map((m) => m[1]);
    for (const n of new Set(names.filter((x, i) => names.indexOf(x) !== i))) out.push(n + ' twice on ' + tag.slice(0, 90));
  }
  return out;
}

/** A script's text by its site path, or null when it is not a file of this site. */
function reader(root) {
  return (src) => {
    if (!src.startsWith('/') || src.startsWith('//')) return null;
    const f = path.join(root, src);
    return fs.existsSync(f) && fs.statSync(f).isFile() ? fs.readFileSync(f, 'utf8') : null;
  };
}

test('every page loads its words before the scripts that ask for them (BUG-586, GitHub #56)', () => {
  const read = reader(WEB);
  const bad = [];
  for (const page of pages(WEB)) {
    for (const p of problems(fs.readFileSync(page, 'utf8'), read)) bad.push(path.relative(WEB, page).replace(/\\/g, '/') + ': ' + p);
  }
  assert.deepStrictEqual(bad, [], 'a page builds with words it has not loaded yet:\n' + bad.join('\n'));
});

test('every page with the menu loads its own list of words, and that before the menu', () => {
  const bad = [];
  for (const [name, file] of Object.entries(require('../page-words.js').pages(WEB))) {
    const list = scripts(fs.readFileSync(file, 'utf8')).map((s) => s.src);
    const shell = list.indexOf('/shared/shell.js'), at = list.indexOf('/shared/words/en/' + name + '.js'), i18n = list.indexOf('/shared/i18n.js');
    if (shell >= 0 && !(at >= 0 && at < i18n && i18n < shell)) bad.push(name + ': /shared/words/en/' + name + '.js, then /shared/i18n.js, then /shared/shell.js');
    for (const s of list) if (WORDS.test(s) && WORDS.exec(s)[1] !== name) bad.push(name + ' loads the words of ' + WORDS.exec(s)[1]);
  }
  assert.deepStrictEqual(bad, []);
});

test('no page loads a script twice or gives a tag one attribute twice', () => {
  const bad = pages(WEB).flatMap((page) => twice(fs.readFileSync(page, 'utf8')).map((p) => path.relative(WEB, page).replace(/\\/g, '/') + ': ' + p));
  assert.deepStrictEqual(bad, [], 'written twice:\n' + bad.join('\n'));
  // It can fail: as the joined pages had it.
  assert.deepStrictEqual(twice('<h1 data-i18n="a.b" data-i18n="a.c">x</h1>'), ['data-i18n twice on <h1 data-i18n="a.b" data-i18n="a.c">']);
  assert.deepStrictEqual(twice('<script src="/shared/i18n.js"></script>\n<script src="/shared/i18n.js?v=2"></script>'), ['loads /shared/i18n.js twice']);
  assert.deepStrictEqual(twice('<!-- <p id="a" id="b"> --><a href="/x?a=1&b=2" title="id id=3" hidden>y</a><script>if (a < b && c > d) x = "<p id=1 id=2>";</script>'), [], 'a comment, a value and a script are not markup');
});

test('the chat page itself loads the words before its scripts (the page #56 was found on)', () => {
  const list = scripts(fs.readFileSync(path.join(WEB, 'chat', 'index.html'), 'utf8'));
  const at = (src) => list.findIndex((s) => s.src === src);
  assert.ok(at('/shared/words/en/chat.js') >= 0 && at('/shared/words/en/chat.js') < at('/shared/i18n.js'), 'the English, then i18n.js');
  for (const src of ['/chat/chat-storage-card.js', '/chat/chat-notify.js', '/chat/chat-ui.js', '/chat/chat-voice-rooms.js', '/chat/app.js']) {
    assert.ok(at(src) > at('/shared/i18n.js'), src + ' runs after the words are there');
  }
  // Before the shell, so the shell finds i18n there and only loads the person's language.
  assert.ok(at('/shared/i18n.js') < at('/shared/shell.js'), 'before shell.js');
  // After the preflight, so a visitor with no account is sent on to /chat/read without first
  // fetching every word.
  assert.ok(at('/chat/index-preflight.js') < at('/shared/words/en/chat.js'), 'after the preflight that sends a visitor to /chat/read');
});

/** Every key of data/i18n/en.json, dotted. */
function englishKeys() {
  const en = JSON.parse(fs.readFileSync(path.join(__dirname, '..', '..', 'data', 'i18n', 'en.json'), 'utf8'));
  const out = new Set();
  (function walk(o, p) {
    for (const k of Object.keys(o)) {
      const v = o[k], q = p ? p + '.' + k : k;
      if (typeof v === 'string') out.add(q);
      else if (v && typeof v === 'object' && !Array.isArray(v)) walk(v, q);
    }
  })(en, '');
  return out;
}

/** The keys shell.js names in script, outside its generated block, that have no English of their
 *  own there: not in NAV_WORDS (gen-navigation.js BAR_KEYS), not a markup attribute
 *  (data-i18n…="key", or set in script) written beside its English, and not a phone menu link, whose
 *  English stands before its key (mobileLink(path, 'English', key)). Each as "key (line n)". */
function shellKeysWithoutEnglish(shell, keys) {
  const lines = shell.split('\n');
  const from = lines.findIndex((l) => l.includes('BEGIN GENERATED NAVIGATION'));
  const to = lines.findIndex((l) => l.includes('END GENERATED NAVIGATION'));
  assert.ok(from >= 0 && to > from, 'shell.js still marks its generated block');
  const carried = new Set();
  for (const l of lines.slice(from, to)) {
    const m = /^\s+"([\w.]+)": "/.exec(l);
    if (m) carried.add(m[1]);
  }
  assert.ok(carried.has('nav.back_hint'), 'NAV_WORDS read');
  const out = [];
  lines.forEach((l, i) => {
    if (i >= from && i <= to) return;
    for (const m of l.matchAll(/(data-i18n[\w-]*(?:=|', )|mobileLink\('[^']*',\s*'[^']+', )?(['"])([a-z_]+(?:\.[a-z0-9_]+)+)\2/g)) {
      const key = m[3];
      if (!keys.has(key) || carried.has(key) || m[1]) continue;
      out.push(key + ' (line ' + (i + 1) + ')');
    }
  });
  return out;
}

// shell.js draws the menu, the phone's bar and the unfinished-software strip as the page loads,
// on every page, before i18n.js has run on the pages that leave it to the shell: the words it
// draws then are carried in its own English (NAV_WORDS), or written in its markup beside the key.
// Found with BUG-586: Back's and Forward's "nothing to go back to" hints, added to the bar later,
// were never added to NAV_WORDS, so their hint said nav.back_none_hint on the live chat and Settings.
test('shell.js carries the English of every word it draws before i18n.js (BUG-586)', () => {
  const shell = fs.readFileSync(path.join(WEB, 'shared', 'shell.js'), 'utf8');
  assert.deepStrictEqual(shellKeysWithoutEnglish(shell, englishKeys()), [],
    'add each to BAR_KEYS in scripts/gen-navigation.js, then run node scripts/gen-navigation.js');
  // A phone menu link's English is the key's own.
  const en = JSON.parse(fs.readFileSync(path.join(WEB, '..', 'data', 'i18n', 'en.json'), 'utf8'));
  const links = [...shell.matchAll(/mobileLink\('[^']*',\s*'([^']+)', '([\w.]+)'\)/g)];
  assert.ok(links.length > 30, 'the phone menu read');
  assert.deepStrictEqual(links.filter((m) => m[2].split('.').reduce((o, k) => o && o[k], en) !== m[1]).map((m) => m[2] + ': ' + m[1]), [], "its words are the key's");
  // The check can fail: a key named in script with no English, and one in markup, which has its own.
  const block = '// BEGIN GENERATED NAVIGATION\n  var NAV_WORDS = {\n    "nav.back_hint": "Goes back."\n  };\n// END GENERATED NAVIGATION\n';
  const keys = new Set(['nav.back_hint', 'nav.back_none_hint', 'footer.privacy']);
  assert.deepStrictEqual(shellKeysWithoutEnglish(block + "navWord('nav.back_none_hint');\nnavWord('nav.back_hint');\n'<a data-i18n=\"footer.privacy\">Privacy</a>'\n", keys), ['nav.back_none_hint (line 6)']);
});

test('the check can fail', () => {
  const read = (src) => ({ '/a.js': 'el.textContent = i18n.t("x.y");', '/b.js': 'var n = 1;' })[src] || null;
  const words = '<script src="/shared/words/en/a.js"></script><script src="/shared/i18n.js"></script>';
  assert.deepStrictEqual(problems(words + '<script src="/a.js?v=2"></script>', read), [], 'in order: nothing to say');
  assert.deepStrictEqual(problems('<script src="/b.js"></script>', read), [], 'a script that asks for no words needs none');
  assert.match(problems('<script src="/a.js"></script>' + words, read)[0], /before the page's own list/, 'after the script');
  assert.match(problems('<script src="/a.js"></script>', read)[0], /does not load its own list/, 'not at all');
  assert.match(problems('<script src="/shared/i18n.js"></script><script src="/shared/words/en/a.js"></script><script src="/a.js"></script>', read)[0], /before/, 'the wrong way round');
  assert.match(problems('<script src="/shared/words/en/a.js" defer></script><script src="/shared/i18n.js"></script><script src="/a.js"></script>', read)[0], /async or deferred/, 'deferred');
  assert.match(problems('<script>i18n.hint(b, "k");</script>', read)[0], /an inline script/, 'an inline script counts');
  assert.deepStrictEqual(problems('<script src="/shared/shell.js"></script>', () => 'i18n.t("k")'), [], 'shell.js carries its own English');
  assert.deepStrictEqual(problems('<script type="application/ld+json">{"i18n.t(": 1}</script>', read), [], 'a data block is no script');
});
