// The longer texts in the reader's language (docs/design/words-i18n.md, section 10): a translation of
// data/<file> is data/i18n/<code>/<file>, laid over the English as the page reads it. The cases are
// the desktop app's too (crates/humanity-core/src/i18n_texts.rs), so the two show the same words.
'use strict';

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..', '..');
const i18n = require(path.join(ROOT, 'web', 'shared', 'i18n.js'));
const tool = require(path.join(ROOT, 'scripts', 'i18n-translate.js'));
const gen = require(path.join(ROOT, 'scripts', 'gen-i18n.js'));
const cases = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'i18n-texts.json'), 'utf8'));
const lines = (a) => a.join('\n');

test('a translated data file is laid over the English, line by line', () => {
  assert.ok(cases.json.length > 1);
  for (const c of cases.json) assert.deepStrictEqual(i18n.layJson(c.translated, JSON.parse(JSON.stringify(c.english))), c.shown, c.why);
});

test('a translated document is laid over the English, section by section', () => {
  assert.ok(cases.markdown.length > 1);
  for (const c of cases.markdown) assert.strictEqual(i18n.layMarkdown(lines(c.translated), lines(c.english)).trim(), lines(c.shown), c.why);
});

test('every translated text keeps its placeholders, tags and line breaks', () => {
  const { en, files } = tool.textsEnglish('all');
  assert.ok(en.size > 1000 && files.includes('glossary.json'), 'the longer texts are found: ' + en.size);
  const bad = tool.codes().flatMap((c) => tool.checkLanguage(en, tool.textsLoad(c, files)).map((b) => c + '/' + b.key + ': ' + b.why));
  assert.deepStrictEqual(bad, [], 'broken translations (node scripts/i18n-translate.js check --texts all):\n' + bad.join('\n'));
});

test('a translated text belongs to an English file that is there', () => {
  // A translation left behind when its English file moved would never show, and no one would know.
  for (const l of gen.languageList()) {
    for (const f of l.texts || []) assert.ok(fs.existsSync(path.join(ROOT, 'data', f)), 'data/i18n/' + l.code + '/' + f + ' translates data/' + f + ', which is gone: move or delete it');
  }
});

test('a page asks only for a translation that is there, and shows English when it cannot be had', async () => {
  const asked = [];
  const answers = { '/data/i18n/zh/a.json': { words: { t: '甲' }, made_from: { t: i18n.fingerprint('A') } } };
  const en = { meta: { language: 'English' } };
  const store = { humanity_language: 'zh' };
  const document = { currentScript: { async: false }, readyState: 'complete', documentElement: { setAttribute() {} }, querySelectorAll: () => [], addEventListener() {}, dispatchEvent() {} };
  const window = { HOS_I18N_EN: en, HOS_I18N_LANGUAGES: [{ code: 'en', name: 'English' }, { code: 'zh', name: '简体中文', texts: ['a.json', 'broken.json'] }], document };
  const fetch = (url) => { asked.push(url); return Promise.resolve(answers[url] ? { ok: true, json: async () => answers[url] } : { ok: false, status: 404 }); };
  class XMLHttpRequest { open() {} send() { this.status = 200; this.responseText = '{"meta":{"language":"简体中文"}}'; } }
  const localStorage = { getItem: (k) => store[k] || null, setItem() {} };
  const src = fs.readFileSync(path.join(ROOT, 'web', 'shared', 'i18n.js'), 'utf8');
  new Function('window', 'document', 'localStorage', 'fetch', 'XMLHttpRequest', 'module', src)(window, document, localStorage, fetch, XMLHttpRequest, undefined);
  assert.strictEqual(window.i18n.getLanguage(), 'zh');
  assert.deepStrictEqual(await window.i18n.texts('a.json', { t: 'A' }), { t: '甲' });
  assert.deepStrictEqual(await window.i18n.texts('none.json', { t: 'A' }), { t: 'A' });
  assert.deepStrictEqual(asked, ['/data/i18n/zh/a.json'], 'nothing is asked for a file no one translated');
  assert.deepStrictEqual(await window.i18n.texts('broken.json', { t: 'A' }), { t: 'A' }, 'a failed answer shows the English');
});
