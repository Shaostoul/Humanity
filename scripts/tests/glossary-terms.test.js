// The glossary on every page (the ELI5 mandate, docs/PRIORITIES.md TIER 3, 2026-10-23): a word a
// newcomer may not know is marked where it is written, and the mark opens its entry in
// data/glossary.json, on both apps. This proves every mark names an entry that exists, and that
// every mark is drawn somewhere a person can rest the pointer on it.
//
// Run: node --test scripts/tests/glossary-terms.test.js
//      GLOSSARY_REPORT=1 node --test scripts/tests/glossary-terms.test.js   (marks per page)
//
// The marks it reads:
//  - [[term]] and [[shown|term]] in every data/i18n/<language>.json. The desktop app draws them
//    through widgets::glossary_words (t_marked keeps the marks, t strips them); the website through
//    data-i18n, i18n.fill and i18n.html, which build each mark as a <span data-term>.
//  - data-term="term" written straight into a web page or script;
//  - a term named in Rust: widgets::definition_text(ui, shown, "term").
// Lookup is case-insensitive, as both glossary readers are (src/gui/glossary.rs, glossary.js).

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const W = require(path.join(ROOT, 'scripts', 'i18n-web.js'));

const glossary = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'glossary.json'), 'utf8'));
const TERMS = new Set(Object.keys(glossary.terms).map((k) => k.toLowerCase()));
const i18n = require(path.join(ROOT, 'web', 'shared', 'i18n.js'));
const english = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const EN = W.flatten(english);
const MARKED = new Set(Object.keys(EN).filter((k) => EN[k].includes('[[')));
// The two readers themselves: their doc comments show data-term examples, not marks on a page.
const OVERLAY_DOCS = /[\\/]shared[\\/](glossary|i18n)\.js$/;

function walk(dir, ext, out = []) {
  for (const e of fs.readdirSync(dir, { withFileTypes: true })) {
    const p = path.join(dir, e.name);
    if (e.isDirectory()) walk(p, ext, out);
    else if (ext.test(e.name)) out.push(p);
  }
  return out;
}

/** Every [[...]] mark in a string: [{shown, term}]. */
function marks(s) {
  return W.segments(s).filter((x) => x.term !== undefined);
}

/** The problems with the marks in one flat language table. */
function badMarks(file, flat) {
  const bad = [];
  for (const [key, val] of Object.entries(flat)) {
    for (const m of marks(val)) {
      if (!TERMS.has(m.term.toLowerCase().trim())) {
        bad.push(file + ' ' + key + ': [[' + (m.shown === m.term ? m.term : m.shown + '|' + m.term) + ']]');
      }
    }
    // A half-written mark shows its brackets to a person.
    if ((val.match(/\[\[/g) || []).length !== (val.match(/\]\]/g) || []).length) bad.push(file + ' ' + key + ': unbalanced [[ ]]');
  }
  return bad;
}

/** Rust key reads in a source: [{key, marked}] (t_marked keeps marks; t, t_dyn, tf, tn strip them,
 *  and so does every hint reader: `.hint("key")`, `.hint_dyn("key")`, `.hint_below(y, "key")`,
 *  `.hint_dyn_below(y, "key")` and `with_hint(ui, "key", ..)` show the key's words with t() in a
 *  hover tip, src/gui/widgets/hint.rs, where a mark cannot be rested on). Before 2026-11-28 this
 *  read only the t family, so three pack download hints kept marks no one could ever see. */
function rustReads(src) {
  const out = [];
  const at = (i) => src.slice(0, i).split('\n').length;
  const re = /\b(t_marked|t_dyn|tf|tn|t)\(\s*"([a-z0-9_.]+)"/g;
  let m;
  while ((m = re.exec(src)) !== null) out.push({ key: m[2], marked: m[1] === 't_marked', line: at(m.index) });
  // The hint readers: the key is the call's first string literal (after `y` in the _below forms,
  // after `ui` in with_hint).
  const hint = /(\.hint(?:_dyn)?(?:_below)?|\bwith_hint)\(([^"\n;]*?)"([a-z0-9_.]+)"/g;
  while ((m = hint.exec(src)) !== null) out.push({ key: m[3], marked: false, line: at(m.index), how: m[1].replace(/^\./, '') });
  // A button's words and its hint chosen together, `(t("words"), "hint")`, then `.hint(key)` (the
  // pack rows in settings/instruments.rs and settings/furniture.rs pick Download, Update or Try again).
  const pair = /\(\s*t\(\s*"[a-z0-9_.]+"\s*\)\s*,\s*"([a-z0-9_.]+)"\s*\)/g;
  while ((m = pair.exec(src)) !== null) out.push({ key: m[1], marked: false, line: at(m.index), how: 'a (words, hint) pair' });
  return out;
}

/** Web key reads that strip marks: i18n.t / i18n.tn in script, and the hint and label attributes. */
function webPlainReads(file) {
  const src = fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n');
  const out = [];
  for (const u of W.keysUsed(src, file.endsWith('.html'))) {
    if (u.call === 't' || u.call === 'tn') out.push({ key: u.key, line: u.line, how: 'i18n.' + u.call });
  }
  const attr = /data-i18n-(title|placeholder|aria-label|alt|tip|tip-title|content)\s*=\s*["']([^"'{}]+)["']/g;
  let m;
  while ((m = attr.exec(src)) !== null) out.push({ key: m[2], line: src.slice(0, m.index).split('\n').length, how: 'data-i18n-' + m[1] });
  return out;
}

/** Web reads that draw marks: data-i18n="key", i18n.fill(el, key), i18n.html(key). */
function webMarkedReads(file) {
  const src = fs.readFileSync(file, 'utf8').replace(/\r\n/g, '\n');
  const out = [];
  const attr = /data-i18n\s*=\s*["']([^"'{}]+)["']/g;
  let m;
  while ((m = attr.exec(src)) !== null) out.push(m[1]);
  for (const u of W.keysUsed(src, file.endsWith('.html'))) if (u.call === 'fill' || u.call === 'html' || u.call === 'tMarked') out.push(u.key);
  return out;
}

test('every [[term]] mark in every language file names a glossary entry', () => {
  const bad = [];
  for (const f of fs.readdirSync(path.join(ROOT, 'data', 'i18n')).filter((n) => n.endsWith('.json'))) {
    const data = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', f), 'utf8'));
    // A translation whose English has changed since shows in English (i18n.current), so a glossary
    // entry renamed in English and the glossary never fails on the old translation.
    bad.push(...badMarks(f, W.flatten(f === 'en.json' ? data : i18n.current(data, english))));
  }
  assert.deepStrictEqual(bad, [], 'marks whose term data/glossary.json lacks (add the entry, or fix the mark):\n' + bad.join('\n'));
});

test('every data-term on the website names a glossary entry', () => {
  const bad = [];
  for (const f of W.webFiles().filter((x) => !OVERLAY_DOCS.test(x))) {
    const src = fs.readFileSync(f, 'utf8');
    const re = /data-term\s*=\s*["']([^"'{}$+]+)["']/g;
    let m;
    while ((m = re.exec(src)) !== null) {
      if (!TERMS.has(m[1].toLowerCase().trim())) bad.push(W.relWeb(f) + ': data-term="' + m[1] + '"');
    }
  }
  assert.deepStrictEqual(bad, [], bad.join('\n'));
});

test('every glossary term the desktop code names exists', () => {
  const bad = [];
  for (const f of walk(path.join(ROOT, 'src', 'gui'), /\.rs$/)) {
    const src = fs.readFileSync(f, 'utf8');
    const re = /definition_text\([^,]+,\s*[^,]+,\s*"([^"]+)"\)/g;
    let m;
    while ((m = re.exec(src)) !== null) {
      if (!TERMS.has(m[1].toLowerCase())) bad.push(path.relative(ROOT, f).replace(/\\/g, '/') + ': "' + m[1] + '"');
    }
  }
  assert.deepStrictEqual(bad, [], bad.join('\n'));
});

// A mark is only worth writing where it shows. t("key") on the desktop and i18n.t('key') or a
// hint attribute on the website give the plain words, so a marked key read that way loses its
// glossary link without anyone noticing. Read it with t_marked + widgets::glossary_words (desktop)
// or data-i18n / i18n.fill / i18n.html (website); a hint that needs the same words takes a key of
// its own without marks.
test('a key that marks glossary terms is drawn with its marks on both apps', () => {
  const bad = [];
  for (const f of walk(path.join(ROOT, 'src'), /\.rs$/)) {
    const rel = path.relative(ROOT, f).replace(/\\/g, '/');
    if (rel === 'crates/humanity-core/src/i18n.rs') continue; // the reader itself and its tests
    for (const r of rustReads(fs.readFileSync(f, 'utf8'))) {
      if (r.marked || !MARKED.has(r.key)) continue;
      if (r.how) bad.push(rel + ':' + r.line + ' shows "' + r.key + '" as a hint (' + r.how + '), a hover tip whose marks cannot be rested on: give the hint words without marks');
      else bad.push(rel + ':' + r.line + ' reads "' + r.key + '" without its marks (use t_marked + widgets::glossary_words)');
    }
  }
  for (const f of W.webFiles()) {
    for (const r of webPlainReads(f)) {
      if (MARKED.has(r.key)) bad.push(W.relWeb(f) + ':' + r.line + ' reads "' + r.key + '" with ' + r.how + ', which drops its marks (use data-i18n, i18n.fill or i18n.html)');
    }
  }
  assert.deepStrictEqual(bad, [], bad.join('\n'));
});

test('the glossary checks can fail', () => {
  assert.deepStrictEqual(marks('a [[relay]] and [[peers|peer]]').map((x) => x.term), ['relay', 'peer']);
  assert.ok(TERMS.has('relay'), 'the glossary holds relay');
  assert.deepStrictEqual(badMarks('x.json', { 'a.b': 'see [[relay]]' }), []);
  assert.deepStrictEqual(badMarks('x.json', { 'a.b': 'see [[zzz-not-a-term]]' }), ['x.json a.b: [[zzz-not-a-term]]']);
  assert.deepStrictEqual(badMarks('x.json', { 'a.b': 'see [[relay' }), ['x.json a.b: unbalanced [[ ]]']);
  const reads = rustReads('t("a.b") t_marked("c.d") tf("e.f", &[])');
  assert.deepStrictEqual(reads.map((r) => [r.key, r.marked]), [['a.b', false], ['c.d', true], ['e.f', false]]);
  // The hint readers are plain reads too (each was missed before 2026-11-28).
  const hints = rustReads([
    'Button::primary(t_marked("g.h")).hint("p.download_hint").show(ui, theme);',
    'resp.hint_dyn("q.r");',
    'resp.hint_below(rows_height(ui.ctx(), theme), "s.t");',
    'resp.hint_dyn_below(rows_height(ui.ctx(), theme), "u.v");',
    'with_hint(ui, "w.x", |ui| widgets::toggle(ui, theme, label, &mut v));',
    'resp.hint(key);',
    '(t("y.download"), "y.download_hint")',
  ].join('\n'));
  assert.deepStrictEqual(hints.filter((r) => r.how).map((r) => [r.key, r.how]), [['p.download_hint', 'hint'], ['q.r', 'hint_dyn'], ['s.t', 'hint_below'], ['u.v', 'hint_dyn_below'], ['w.x', 'with_hint'], ['y.download_hint', 'a (words, hint) pair']]);
});

test('Define words finds a term inside Chinese text, as the desktop app does', async () => {
  // The same terms and lines as src/gui/glossary.rs terms_are_found_in_text_written_without_spaces.
  const terms = Object.fromEntries([['lever', '杠杆'], ['lever arm', '杠杆臂'], ['au', '天文单位（AU）'], ['iron', '铁'], ['system (ecs)', '系统（ECS）'], ['spawn', '抬起（在世界里出现）'], ['relay', 'relay']]
    .map(([key, term]) => [key, { term, definition: 'd' }]));
  const none = () => {};
  const window = { addEventListener: none };
  const document = { readyState: 'complete', head: { appendChild: none }, body: {}, createElement: () => ({}), querySelectorAll: () => [], addEventListener: none };
  class XMLHttpRequest {
    open() {}
    send() { Object.assign(this, { readyState: 4, status: 200, responseText: JSON.stringify({ terms }) }); this.onreadystatechange(); }
  }
  class MutationObserver { observe() {} }
  new Function('window', 'document', 'XMLHttpRequest', 'MutationObserver', fs.readFileSync(path.join(ROOT, 'web', 'shared', 'glossary.js'), 'utf8'))(window, document, XMLHttpRequest, MutationObserver);
  const g = window.glossary;
  const cut = (text) => g.cut(text).map((p) => (p.term ? '[' + p.text + ']' : p.text)).join('');
  assert.strictEqual(cut('用杠杆臂抬起铁路系统，再用杠杆。'), '用[杠杆臂]抬起铁路系统，再用[杠杆]。');
  assert.strictEqual(cut('一天文单位'), '一[天文单位]');
  assert.strictEqual(cut('a relay and a lever'), 'a relay and a lever');
  assert.strictEqual(g.getEntry('杠杆臂').term, '杠杆臂');
  assert.strictEqual(g.getEntry('Relay').term, 'relay');
  assert.strictEqual(g.getEntry('铁路'), null);
});

test('marks per page (GLOSSARY_REPORT=1 prints them)', () => {
  const native = {};
  for (const f of walk(path.join(ROOT, 'src', 'gui', 'pages'), /\.rs$/)) {
    const src = fs.readFileSync(f, 'utf8');
    let n = 0;
    for (const r of rustReads(src)) if (r.marked && MARKED.has(r.key)) n += marks(EN[r.key]).length;
    n += (src.match(/definition_text\(/g) || []).length;
    if (n) native[path.basename(f, '.rs')] = n;
  }
  const htmlPages = new Set(W.webFiles().filter((f) => /web[\\/]pages[\\/][^\\/]+\.html$/.test(f)).map((f) => path.basename(f, '.html')));
  const web = {};
  for (const f of W.webFiles().filter((x) => !OVERLAY_DOCS.test(x))) {
    const page = W.webPageOf(W.relWeb(f), htmlPages);
    let n = 0;
    for (const k of webMarkedReads(f)) if (MARKED.has(k)) n += marks(EN[k]).length;
    n += (fs.readFileSync(f, 'utf8').match(/data-term\s*=\s*["'][^"'{}$+]+["']/g) || []).length;
    if (n) web[page] = (web[page] || 0) + n;
  }
  if (process.env.GLOSSARY_REPORT) {
    console.log('desktop pages with glossary marks: ' + JSON.stringify(native, null, 1));
    console.log('web pages with glossary marks: ' + JSON.stringify(web, null, 1));
  }
  assert.ok(Object.keys(native).length > 0 && Object.keys(web).length > 0);
});
