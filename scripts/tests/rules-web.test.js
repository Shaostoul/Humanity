// The Rules page on both apps (2026-12-17): one file, data/rules/page.json, with its words in
// data/i18n/en.json. The desktop draws it (src/gui/pages/rules.rs); the website's /rules is the same
// file written out as plain HTML by scripts/gen-rules-html.js (a rules page must read with JavaScript
// off and by a person who is banned), each element carrying its key.
//
// Run: node --test scripts/tests/rules-web.test.js
//
// What it proves:
//  1. web/pages/rules.html is exactly what the file and en.json make it, so the two apps say the
//     same words in the same order (a page.json or en.json change without the script run fails).
//  2. Every word the file names is an en.json key, and every link goes somewhere real: a Library
//     page that ships, an app page the website has, or an https address.
//  3. The scripts the page needs (the takedown log, who runs this server) load after the words.
//
// SEEN RED (2026-12-17): with rules.html's rule 1 edited by hand in a copy of web/ (HOS_WEB_DIR),
// check 1 failed with "web/pages/rules.html is not what data/rules/page.json and en.json make it".
const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const GEN = require(path.join(ROOT, 'scripts', 'gen-rules-html.js'));

const json = (rel) => JSON.parse(fs.readFileSync(path.join(ROOT, rel), 'utf8'));
const PAGE = json('data/rules/page.json');
const EN = json('data/i18n/en.json');
const HTML = fs.readFileSync(path.join(WEB, 'pages', 'rules.html'), 'utf8');

/** Every key and every link target the file names, in order. */
function walk(blocks, keys, links) {
  const part = (p) => {
    if (typeof p === 'string') keys.push(p);
    else if (p.b) keys.push(p.b);
    else { keys.push(p.link, p.hint); links.push(p.to); }
  };
  for (const b of blocks) {
    if (b.h1 || b.h2 || b.h3) keys.push(b.h1 || b.h2 || b.h3);
    else if (b.p || b.note) (b.p || b.note).forEach(part);
    else if (b.rule) keys.push(...b.rule);
    else if (b.list) b.list.flat().forEach(part);
    else if (b.callout) walk(b.blocks, keys, links);
    else if (b.powers) b.powers.forEach((r) => keys.push(r.action, r.who, r.does, r.undo));
  }
}

test('1. web/pages/rules.html is data/rules/page.json written out, word for word', () => {
  const next = GEN.rewrite(HTML, PAGE, EN);
  assert.ok(next.replace(/\r\n/g, '\n') === HTML.replace(/\r\n/g, '\n'), 'web/pages/rules.html is not what data/rules/page.json and en.json make it: run node scripts/gen-rules-html.js');
  assert.ok(HTML.includes(GEN.BEGIN) && HTML.includes(GEN.END), 'the generated part is marked');
});

test('2. every word is an en.json key and every link goes somewhere real', () => {
  const keys = [];
  const links = [];
  walk(PAGE.blocks, keys, links);
  assert.ok(keys.length > 80 && links.length >= 6, 'the page is nearly empty');
  const has = (k) => typeof k.split('.').reduce((o, x) => (o && typeof o === 'object' ? o[x] : undefined), EN) === 'string';
  for (const k of keys) assert.ok(has(k), k + ' is not a key of data/i18n/en.json');
  const catalog = fs.readdirSync(path.join(ROOT, 'data', 'library')).filter((f) => f.endsWith('.md')).map((f) => f.replace(/\.md$/, '').replace(/_/g, '-').toLowerCase());
  for (const to of links) {
    const href = GEN.hrefOf(to);
    if (to.startsWith('library:')) assert.ok(catalog.includes(to.slice(8)), to + ': the Library ships no such page');
    else if (to.startsWith('page:')) assert.ok(fs.existsSync(path.join(WEB, 'pages', to.slice(5) + '.html')), to + ': the website has no ' + href);
    else assert.ok(/^https:\/\//.test(href), to);
  }
  assert.throws(() => GEN.hrefOf('javascript:alert(1)'), /goes nowhere/, 'anything else is refused');
});

test('3. the takedown log and who runs this server load after the words', () => {
  const at = (s) => HTML.indexOf(s);
  assert.ok(at('src="/shared/i18n.js"') > 0, 'the words');
  assert.ok(at('src="/pages/files-takedown.js') > at('src="/shared/i18n.js"'), 'the takedown log after them');
  assert.ok(at('src="/shared/server-operator.js') > at('src="/shared/i18n.js"'), 'who runs this server after them');
});
