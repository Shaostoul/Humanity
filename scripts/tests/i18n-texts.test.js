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
  for (const c of cases.markdown) {
    const laid = i18n.layMarkdown(lines(c.translated), lines(c.english));
    assert.strictEqual(laid.trim(), lines(c.shown), c.why);
    // One AI translated says so under its title; one still all in English does not.
    assert.strictEqual(i18n.withNote(laid, lines(c.english), 'By AI.').trim(), lines(c.noted), 'noted: ' + c.why);
  }
});

test('every translated text keeps its placeholders, tags and line breaks', () => {
  const { en, files } = tool.textsEnglish('all');
  assert.ok(en.size > 1000 && files.includes('glossary.json'), 'the longer texts are found: ' + en.size);
  const bad = tool.codes().flatMap((c) => tool.checkLanguage(en, tool.textsLoad(c, files)).map((b) => c + '/' + b.key + ': ' + b.why));
  assert.deepStrictEqual(bad, [], 'broken translations (node scripts/i18n-translate.js check --texts all):\n' + bad.join('\n'));
});

// Seen red 2026-12-23: the four corners' colour names said "{corner}: the corner itself" on the screen,
// because a placeholder is filled in only between two braces.
test('a place to be filled in is written with two braces, in every language', () => {
  const bad = [];
  const words = (v, key) => {
    if (typeof v === 'string') { if (/(^|[^{]){[a-z_]+}([^}]|$)/.test(v)) bad.push(key + ': ' + v.slice(0, 80)); }
    else if (v && typeof v === 'object') for (const k in v) words(v[k], key + '.' + k);
  };
  for (const code of ['en', ...tool.codes()]) words(JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', code + '.json'), 'utf8')), code);
  assert.deepStrictEqual(bad, [], 'write {{name}}, not {name}:\n' + bad.join('\n'));
});

test('a document is translated a section at a time, and one that lost a link is refused', () => {
  const doc = '# Water\n\nBoil it: [how](/library#boil).\n\n## Store\n\n- Cover it.\n';
  const at = [...tool.docSections(doc)].map(([name, s]) => ({ key: 'library/w.md#' + name, en: s }));
  assert.deepStrictEqual(at.map((r) => r.key), ['library/w.md#top', 'library/w.md#Store']);
  const lang = { meta: { code: 'zh' }, words: new Map(), made: new Map(), keepsMade: true };
  const answers = tool.readAnswers('<!-- 1 -->\n# 水\n\n煮开：[方法](/library#boil)。\n\n<!-- 2 -->\n## 保存\n\n- 盖好。\n');
  assert.strictEqual(tool.mergeAnswers(lang, at, answers).merged, 2);
  assert.strictEqual(tool.mergeAnswers(lang, at.slice(0, 1), new Map([[1, '# 水\n\n煮开。']])).refused.length, 1, 'its link is gone');
  // What the tool writes is what the page lays over the English, and what the tool reads back.
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hos-i18n-'));
  const en = new Map(at.map((r) => [r.key, r.en]));
  tool.textsSave('zh', lang, en, ['library/w.md'], dir);
  const written = fs.readFileSync(path.join(dir, 'zh', 'library', 'w.md'), 'utf8');
  assert.strictEqual(i18n.layMarkdown(written, doc).trim(), '# 水\n\n煮开：[方法](/library#boil)。\n\n## 保存\n\n- 盖好。');
  assert.strictEqual(i18n.layMarkdown(written, doc.replace('Cover', 'Always cover')).trim(), '# 水\n\n煮开：[方法](/library#boil)。\n\n## Store\n\n- Always cover it.');
  assert.deepStrictEqual([...tool.textsLoad('zh', ['library/w.md'], dir).words], [...lang.words]);
  fs.rmSync(dir, { recursive: true });
});

test('saving leaves alone each file whose words did not change', () => {
  // On Windows git hands files out with CRLF: one corrected line rewrote thirty other files with LF.
  const key = (file, s) => file + '#name/' + s;
  const en = new Map([[key('items.csv', 'Bread'), 'Bread'], [key('recipes.csv', 'Rope'), 'Rope']]);
  const lang = { meta: { code: 'zh' }, words: new Map([[key('items.csv', 'Bread'), '面包'], [key('recipes.csv', 'Rope'), '绳']]), made: new Map(), keepsMade: true };
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hos-i18n-'));
  const files = ['items.csv', 'recipes.csv'];
  const at = (file) => path.join(dir, 'zh', file + '.json');
  tool.textsSave('zh', lang, en, files, dir);
  for (const file of files) fs.writeFileSync(at(file), fs.readFileSync(at(file), 'utf8').replace(/\n/g, '\r\n'));
  const before = fs.readFileSync(at('items.csv'), 'utf8');
  lang.words.set(key('recipes.csv', 'Rope'), '绳子');
  tool.textsSave('zh', lang, en, files, dir);
  assert.strictEqual(fs.readFileSync(at('items.csv'), 'utf8'), before, 'its words are the same, so it is not written');
  assert.deepStrictEqual(JSON.parse(fs.readFileSync(at('recipes.csv'), 'utf8')).words, { 'name/Rope': '绳子' });
  fs.rmSync(dir, { recursive: true });
});

test('no translated document holds a numbered line of an answer file', () => {
  // Issue 104: a batch answered in both forms left "2|..." at the end of a section, live on the site.
  // Read from the files themselves: `check` passes over a section whose English has changed since.
  let read = 0;
  const found = [];
  for (const l of gen.languageList()) {
    for (const f of gen.textsOf(path.join(ROOT, 'data', 'i18n', l.code)).filter((x) => x.endsWith('.md'))) {
      read++;
      fs.readFileSync(path.join(ROOT, 'data', 'i18n', l.code, f), 'utf8').split(/\r?\n/).forEach((line, i) => {
        if (/^\s*\d+\|/.test(line)) found.push('data/i18n/' + l.code + '/' + f + ':' + (i + 1) + ' ' + line.slice(0, 40));
      });
    }
  }
  assert.ok(read >= 12, 'the translated documents are found: ' + read);
  assert.deepStrictEqual(found, [], 'lines left behind by a translation batch: take them out');
});

test('a section that swallowed the numbered answer after it is refused', () => {
  const lang = { meta: { code: 'zh' }, words: new Map(), made: new Map(), keepsMade: true };
  const at = [{ key: 'library/w.md#top', en: '# Water\n\nBoil it.' }];
  const { merged, refused } = tool.mergeAnswers(lang, at, tool.readAnswers('<!-- 1 -->\n# 水\n\n煮开。\n\n2|盖好。\n'));
  assert.strictEqual(merged, 0);
  assert.match(refused[0].why, /starts "2\|"/);
});

test('a line that only moved keeps its translation, and a line that changed does not', () => {
  const was = ['Boil it.', 'Cover it.', 'Label it.'];
  const zh = ['煮开。', '盖好。', '贴标签。'];
  const made = (s) => i18n.fingerprint(s);
  const lang = { meta: { code: 'zh' }, words: new Map(), made: new Map(), keepsMade: true };
  was.forEach((s, i) => { lang.words.set('help/w.json#body/' + i, zh[i]); lang.made.set('help/w.json#body/' + i, made(s)); });
  // A new first line, "Label it." reworded, and the same words in another file.
  const en = new Map([['help/w.json#body/0', 'Filter it.'], ['help/w.json#body/1', 'Boil it.'], ['help/w.json#body/2', 'Cover it.'], ['help/w.json#body/3', 'Label it well.'], ['help/other.json#body/0', 'Boil it.']]);
  assert.deepStrictEqual(tool.followMoves(en, lang), ['help/w.json#body/1', 'help/w.json#body/2']);
  assert.strictEqual(lang.words.get('help/w.json#body/1'), '煮开。');
  assert.strictEqual(lang.words.get('help/w.json#body/2'), '盖好。');
  const { sum } = tool.statusOf(en, lang);
  assert.deepStrictEqual([sum.outdated, sum.missing], [['help/w.json#body/0'], ['help/w.json#body/3', 'help/other.json#body/0']]);
});

test('a translated text belongs to an English file that is there', () => {
  // A translation left behind when its English file moved would never show, and no one would know.
  for (const l of gen.languageList()) {
    for (const f of gen.textsOf(path.join(ROOT, 'data', 'i18n', l.code))) {
      const english = f.replace(/\.(csv|ron)\.json$/, '.$1');
      assert.ok(fs.existsSync(path.join(ROOT, 'data', english)), 'data/i18n/' + l.code + '/' + f + ' translates data/' + english + ', which is gone: move or delete it');
    }
  }
});

test('a page asks only for a translation that is there, and shows English when it cannot be had', async () => {
  const asked = [];
  const answers = { '/data/i18n/zh/a.json': { words: { t: '甲' }, made_from: { t: i18n.fingerprint('A') } }, '/data/i18n/zh/own.json': { same: [['水']] } };
  const en = { meta: { language: 'English' } };
  const store = { humanity_language: 'zh' };
  const document = { currentScript: { async: false }, readyState: 'complete', documentElement: { setAttribute() {} }, querySelectorAll: () => [], addEventListener() {}, dispatchEvent() {} };
  const window = { HOS_I18N_EN: en, HOS_I18N_LANGUAGES: [{ code: 'en', name: 'English' }, { code: 'zh', name: '简体中文', texts: ['a.json', 'broken.json', 'own.json', 'library/broken.md'] }], document };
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
  assert.deepStrictEqual(await window.i18n.texts('own.json', { same: [['a', 'b']] }), { same: [['水']] }, "a language's own list stands whole");
  // A document shown in English to a reader of another language says why, under its title.
  assert.strictEqual(await window.i18n.texts('library/none.md', '# A\n\nB'), '# A\n\n> library.not_translated\n\nB');
  assert.strictEqual(await window.i18n.texts('library/broken.md', '# A\n\nB'), '# A\n\n> library.translation_not_loaded\n\nB');
});

test('a search written without spaces is cut into its words, and one with spaces stays as it is', () => {
  assert.strictEqual(i18n.spaced('boil water'), 'boil water');
  assert.deepStrictEqual(i18n.spaced('番茄 24 mm水').split(/\s+/).filter(Boolean), ['番茄', '24', 'mm', '水']);
  assert.ok(i18n.spaced('罐头盖鼓起来了').trim().split(/\s+/).length > 2);
});

test('words are counted by character in Chinese and by the spaces elsewhere, as the desktop app counts them', () => {
  // The same lines as crates/humanity-core/src/text.rs words_are_counted_with_and_without_spaces.
  assert.strictEqual(i18n.wordCount('Water the beans - twice.'), 5);
  assert.strictEqual(i18n.wordCount('给豆子浇水。'), 5);
  assert.strictEqual(i18n.wordCount('用 HumanityOS 0.1595 版浇水'), 6);
  assert.strictEqual(i18n.wordCount('把pH调到6'), 5);
  assert.strictEqual(i18n.wordCount('  \n'), 0);
});

test("each language's How-to list is made from its how-tos (node scripts/gen-i18n.js)", () => {
  // The names of things (`names/...`) also follow the English list, which another change may move: those show in English until the script runs again.
  const own = (o) => Object.fromEntries(Object.entries(o.words).filter(([k]) => k.startsWith('how_tos/')));
  let n = 0;
  for (const l of gen.languageList()) {
    const made = gen.howToIndex(path.join(ROOT, 'data', 'i18n'), l.code);
    if (!made) continue;
    n++;
    const at = path.join(ROOT, 'data', 'i18n', l.code, 'how_to', 'index.json');
    assert.deepStrictEqual(own(JSON.parse(fs.readFileSync(at, 'utf8'))), own(made), at + ' is behind its how-tos: run node scripts/gen-i18n.js');
  }
  assert.ok(n >= 1, 'Chinese has one');
});

test("each language's Laws page can be filtered: every rule is in a category of the list", async () => {
  // The page and the app compare the two words, so a rule takes its category's word from the translated
  // list: one nobody has translated yet (2026-12-25, Earth's twelve) stood under no button at all.
  const { inLanguage } = require(path.join(ROOT, 'web', 'shared', 'laws-logic.js'));
  const english = fs.readFileSync(path.join(ROOT, 'data', 'laws', 'laws.json'), 'utf8');
  for (const code of fs.readdirSync(path.join(ROOT, 'data', 'i18n')).filter((d) => d !== 'translating')) {
    const file = path.join(ROOT, 'data', 'i18n', code, 'laws', 'laws.json');
    const laws = JSON.parse(english);
    const shown = await inLanguage(laws, (d) => (fs.existsSync(file) ? i18n.layJson(JSON.parse(fs.readFileSync(file, 'utf8')), d) : d));
    assert.deepStrictEqual(shown.rules.filter((r) => !shown.categories.includes(r.category)).map((r) => r.id + ': ' + r.category), [], code);
  }
});

test('the chat command list is drawn in the language chosen, and does what it did', async () => {
  // The part of chat-ui.js that reads data/commands.json, run with the real file and the real Chinese.
  const src = fs.readFileSync(path.join(ROOT, 'web', 'chat', 'chat-ui.js'), 'utf8').replace(/\r\n/g, '\n');
  const from = src.indexOf('let cmdPaletteEnglish');
  const to = src.indexOf('function getCmdPaletteItems');
  assert.ok(from > 0 && to > from, 'the part is found');
  const english = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'commands.json'), 'utf8'));
  const chinese = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'zh', 'commands.json'), 'utf8'));
  let code = 'zh';
  let chosen = null;
  const page = {
    window: { addEventListener: (name, f) => { if (name === 'languagechange') chosen = f; } },
    fetch: () => Promise.resolve({ ok: true, json: () => Promise.resolve(JSON.parse(JSON.stringify(english))) }),
    i18n: { texts: (file, json) => { assert.strictEqual(file, 'commands.json'); return Promise.resolve(code === 'zh' ? i18n.layJson(chinese, json) : json); } },
  };
  const vm = require('vm');
  vm.createContext(page);
  vm.runInContext('let CMD_PALETTE_DATA = { categories: [] };\n' + src.slice(from, to) + '\nthis.shown = () => CMD_PALETTE_DATA;', page);
  const drawn = async () => { await new Promise((r) => setImmediate(r)); return JSON.parse(JSON.stringify(page.shown())).categories.flatMap((c) => c.items); };
  const all = english.categories.flatMap((c) => c.items);
  const zh = await drawn();
  assert.strictEqual(zh.length, all.length);
  zh.forEach((item, i) => {
    assert.match(item.label, /[\u4e00-\u9fff]/, 'in Chinese: ' + all[i].label);
    const act = (x) => [x.icon, x.cmd, x.prefill, x.action_id, x.nav_url];
    assert.deepStrictEqual(act(item), act(all[i]), 'and does what ' + all[i].label + ' did');
  });
  code = 'en';
  chosen();
  assert.deepStrictEqual((await drawn()).map((x) => x.label), all.map((x) => x.label), 'English again when English is chosen');
});

test("a data table's words are laid over by their field and English, as the desktop app lays them", () => {
  const { layTable } = require(path.join(ROOT, 'scripts', 'lib', 'data-tables.js'));
  assert.ok(cases.tables.length > 1);
  for (const c of cases.tables) assert.strictEqual(layTable(c.file, lines(c.english), (field, s) => c.translated.words[field + '/' + s]), lines(c.shown), c.why);
});

// Red, 2026-12-22, with the generator naming only the recipe book's tables and the homes: "zh:
// data/i18n/zh/things/columns.csv.json" (the Library's lists of things kept their English names).
test("the website is told of every table the Library's things are named from", () => {
  const files = gen.thingsTables(path.join(ROOT, 'data'));
  assert.ok(files.includes('plants.csv') && files.includes('things/columns.csv'), files.join(' '));
  for (const l of gen.languageList().filter((x) => x.texts)) {
    for (const f of files.filter((x) => fs.existsSync(path.join(ROOT, 'data', 'i18n', l.code, x + '.json')))) {
      assert.ok(l.texts.includes(f + '.json'), l.code + ': data/i18n/' + l.code + '/' + f + '.json');
    }
  }
});

// Red, 2026-12-22, with "finds/*/name": "Lift, Your home pod, Lift, Your home" (their ids hold slashes, and
// * is one step of the way; ** is any number of them). Found by a reader of the website, GitHub #99.
test('the ship\'s list to find a place in is offered for translation whole, whatever its ids hold', () => {
  const { finds } = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'maps', 'ship_find.json'), 'utf8'));
  const offered = new Set(tool.textsEnglish('lists in files').en.keys());
  const left = finds.filter((f) => /\p{L}/u.test(f.name) && !offered.has('maps/ship_find.json#finds/' + f.id + '/name'));
  assert.ok(finds.length > 100);
  assert.deepStrictEqual(left.map((f) => f.name).join(', '), '');
});

// The website's recipe book asks each name of the table it comes from, so a name made up from an id
// ("Rock Stony", "Vehicle Assembler") would stay English in every language. Red on both, 2026-12-22.
test('every name in the website\'s recipe book is one its tables hold', () => {
  const en = tool.textsEnglish('things in the game').en;
  const held = (said, ways) => ways.some(([file, field]) => en.has(file + '#' + field + '/' + said));
  const odd = new Set();
  const ask = (said, ...ways) => { if (said && !held(said, ways)) odd.add(said); };
  for (const r of JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'recipes.json'), 'utf8')).recipes) {
    if (r.named) ask(r.named, ['printing/printers.ron', 'name'], ['feedstock/forms.ron', 'name'], ['printing/put_together.ron', 'name']);
    else ask(r.name, ['recipes.csv', 'name'], ['asteroids/rock.ron', 'recipe']);
    assert.ok(!r.named || r.name === r.named.replace('{item}', r.outputs[0].label), r.name + ' is not named from its words and what it makes');
    ask(r.description, ['recipes.csv', 'description'], ['asteroids/rock.ron', 'about'], ['printing/printers.ron', 'about'], ['feedstock/forms.ron', 'about'], ['printing/put_together.ron', 'about']);
    ask(r.station, ['items.csv', 'name'], ['machines/catalog.ron', 'label']);
    for (const x of [...r.inputs, ...r.outputs, ...(r.tools || [])]) ask(x.label, ['items.csv', 'name']);
  }
  assert.deepStrictEqual([...odd], []);
});

// The words over the book's kinds of recipe, in the app and on the website. Red, 2026-12-22: "printing", a
// kind the home's printers make up by themselves, so that no table names it.
test('every kind of recipe in the recipe book has words', () => {
  const { kinds } = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
  const { categories } = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'recipes.json'), 'utf8'));
  assert.ok(categories.length > 5);
  assert.deepStrictEqual(categories.filter((c) => !kinds[c]), []);
});

// Red, 2026-12-25: walnut and cherry the woods were called by the fruit's name in Spanish, and the
// blueprint's furnace that melts ore by the name of the one that heats a home.
test('one English name for two things is asked for twice when another language tells them apart', () => {
  const key = (file, s) => file + '#name/' + s;
  const files = ['items.csv', 'plants.csv', 'materials.csv'];
  const en = new Map(files.flatMap((f) => ['Walnut', 'Bamboo'].map((s) => [key(f, s), s])));
  const made = (code, words) => ({ meta: { code }, words: new Map(words), made: new Map(words.map(([k]) => [k, i18n.fingerprint(en.get(k))])), keepsMade: true });
  const zh = made('zh', files.flatMap((f) => [[key(f, 'Walnut'), f === 'materials.csv' ? '胡桃木' : '核桃'], [key(f, 'Bamboo'), '竹子']]));
  const es = made('es', [[key('items.csv', 'Walnut'), 'Nuez'], [key('items.csv', 'Bamboo'), 'Bambú']]);
  const missing = [...en.keys()].filter((k) => !es.words.has(k));
  assert.deepStrictEqual(tool.sameEnglish(missing, en, es, [zh]).left, [key('materials.csv', 'Walnut')]);
  assert.strictEqual(es.words.get(key('plants.csv', 'Walnut')), 'Nuez');
  assert.strictEqual(es.words.get(key('materials.csv', 'Bamboo')), 'Bambú');
  // Nothing translated yet: both senses are asked for, each once.
  assert.deepStrictEqual(tool.sameEnglish([...en.keys()], en, made('fr', []), [zh]).left, [key('items.csv', 'Walnut'), key('items.csv', 'Bamboo'), key('materials.csv', 'Walnut')]);
});

test('one English name in the tables is translated once', () => {
  const key = (file, field, s) => file + '#' + field + '/' + s;
  const en = new Map([['items.csv', 'Bread'], ['recipes.csv', 'Bread'], ['items.csv', 'Rope'], ['creatures.csv', 'Rope']].map(([f, s]) => [key(f, 'name', s), s]));
  const lang = { meta: { code: 'zh' }, words: new Map([[key('items.csv', 'name', 'Bread'), '面包']]), made: new Map([[key('items.csv', 'name', 'Bread'), i18n.fingerprint('Bread')]]), keepsMade: true };
  const missing = [...en.keys()].filter((k) => !lang.words.has(k));
  assert.deepStrictEqual(tool.sameEnglish(missing, en, lang), { left: [key('items.csv', 'name', 'Rope')], filled: [key('recipes.csv', 'name', 'Bread')] });
  assert.strictEqual(lang.words.get(key('recipes.csv', 'name', 'Bread')), '面包');
  // Written, a table keeps no fingerprints: the key is the English, and reads back as current.
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hos-i18n-'));
  tool.textsSave('zh', lang, en, ['items.csv', 'recipes.csv'], dir);
  assert.deepStrictEqual(JSON.parse(fs.readFileSync(path.join(dir, 'zh', 'items.csv.json'), 'utf8')), { words: { 'name/Bread': '面包' } });
  assert.deepStrictEqual([...tool.textsLoad('zh', ['items.csv', 'recipes.csv'], dir).made], [...lang.made]);
  fs.rmSync(dir, { recursive: true });
});
