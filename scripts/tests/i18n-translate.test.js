// A translation keeps what the English holds and knows which English it was made from
// (docs/design/words-i18n.md, section 9; scripts/i18n-translate.js, web/shared/i18n.js, 2026-12-21).
//
// Run: node --test scripts/tests/i18n-translate.test.js
//
// What it proves:
//  1. Every language file passes `check`: no placeholder, glossary mark, tag, line break or half of
//     a pair lost, and no key English never had. RED SEEN for each kind: the second test breaks one
//     line at a time and asks `check` to name it.
//  2. English changing, or dropping a line, makes a translation outdated, never broken: another
//     lane's push cannot fail on it.
//  3. The website shows the English for an outdated line, the translation for the rest, and reads no
//     language file for someone reading English; for someone who chose another language the words are
//     there before the page's own scripts run.
//  4. The fingerprint is the desktop app's (both read fixtures/i18n-fingerprint.json).
//  5. A batch goes out and its answers come back: right lines merged, wrong ones refused and named.
//  6. A batch says what each line is, who reads it and in what mood (2026-12-22): read off the key and
//     the code (scripts/lib/word-places.js) and data/i18n/translating/areas.json. RED SEEN: with
//     readAround returning nothing, with the endings table empty, and with areasOf blind to files.
'use strict';

const { test } = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');
const { execFileSync, spawnSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const T = require(path.join(ROOT, 'scripts', 'i18n-translate.js'));
const i18n = require(path.join(ROOT, 'web', 'shared', 'i18n.js'));
const { wordPlaces } = require(path.join(ROOT, 'scripts', 'lib', 'word-places.js'));
const english = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));

/** English and a translation as the tool holds them, from plain objects. */
const EN = new Map([
  ['a.kept', 'Kept {{n}} days on the [[relay]].'],
  ['a.lines', 'One\nTwo'],
  ['a.usage', 'usage: rm <n>'],
  ['a.items.one', '{{n}} item'],
  ['a.items.other', '{{n}} items'],
]);
const ZH = {
  'a.kept': '在[[中继|relay]]上保存 {{n}} 天。',
  'a.lines': '一\n二',
  'a.usage': '用法：rm <n>',
  'a.items.one': '{{n}} 件物品',
  'a.items.other': '{{n}} 件物品',
};
function translation(words, madeFrom = EN) {
  const made = new Map(Object.keys(words).filter((k) => madeFrom.has(k)).map((k) => [k, i18n.fingerprint(madeFrom.get(k))]));
  return { meta: { code: 'zh' }, words: new Map(Object.entries(words)), made, keepsMade: true };
}

test('every language file keeps the placeholders, marks, tags, line breaks and pairs of its English', () => {
  const en = T.flatten(english);
  for (const code of T.codes()) {
    const bad = T.checkLanguage(en, T.load(code)).map((b) => code + '.json ' + b.key + ': ' + b.why);
    assert.deepStrictEqual(bad, [], bad.join('\n'));
  }
});

test('the check names each way a translation can break', () => {
  assert.deepStrictEqual(T.checkLanguage(EN, translation(ZH)), [], 'a good translation passes');
  const broken = (key, text) => T.checkLanguage(EN, translation({ ...ZH, [key]: text })).map((b) => b.key + ': ' + b.why).join('; ');
  assert.match(broken('a.kept', '在[[中继|relay]]上保存。'), /a\.kept: placeholders/, 'a lost placeholder');
  assert.match(broken('a.kept', '在[[中继|relay]]上保存 {{天数}} 天。'), /placeholders/, 'a translated placeholder');
  assert.match(broken('a.kept', '在[[中继|relay]]上保存 {{n} 天。'), /half-written \{\{placeholder/, 'a half-written placeholder');
  assert.match(broken('a.kept', '在中继上保存 {{n}} 天。'), /glossary marks/, 'a lost mark');
  assert.match(broken('a.kept', '在[[中继]]上保存 {{n}} 天。'), /glossary marks/, 'a mark that lost its term');
  assert.match(broken('a.kept', '在[[中继|relay]上保存 {{n}} 天。'), /half-written \[\[mark/, 'a half-written mark');
  assert.match(broken('a.lines', '一二'), /line breaks/, 'a lost line break');
  assert.match(broken('a.usage', '用法：rm'), /tags/, 'a lost tag');
  assert.match(broken('a.lines', '  '), /it is empty/, 'an empty line');
  const { 'a.items.one': _, ...half } = ZH;
  assert.match(T.checkLanguage(EN, translation(half)).map((b) => b.why).join(), /its pair a\.items\.one is not translated/);
  assert.match(broken('a.typo', '错'), /a\.typo: English has no such key/, 'a key English never had');
  const unsaid = translation(ZH);
  unsaid.made.delete('a.lines');
  assert.match(T.checkLanguage(EN, unsaid).map((b) => b.why).join(), /does not say which English it was made from/);
});

test('English that changed or went away makes a line outdated, never broken', () => {
  const now = new Map(EN);
  now.set('a.kept', 'Kept 7 days.'); // no placeholder, no mark: the old line would be broken if it were held to it
  now.delete('a.usage');
  const lang = translation(ZH);
  assert.deepStrictEqual(T.checkLanguage(now, lang), []);
  const { sum } = T.statusOf(now, lang);
  assert.deepStrictEqual([sum.done, sum.outdated, sum.missing, sum.gone], [3, ['a.kept'], [], ['a.usage']]);
  assert.ok(!T.serialize(lang, now).includes('rm <n>'), 'a line English dropped leaves the file the next time it is written');
});

test('the fingerprint is the one the desktop app makes', () => {
  const cases = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'i18n-fingerprint.json'), 'utf8'));
  for (const [text, want] of Object.entries(cases)) assert.strictEqual(i18n.fingerprint(text), want, JSON.stringify(text));
});

// ── The website ─────────────────────────────────────────────────────────────

const FILE = {
  meta: { language: '简体中文', code: 'zh', tag: 'zh-Hans', direction: 'ltr', made_by: 'ai' },
  a: { kept: '保存 30 天', home: '首页' },
  made_from: { a: { kept: i18n.fingerprint('Kept 30 days'), home: i18n.fingerprint('Home') } },
};
const PAGE_EN = { a: { kept: 'Kept 7 days', home: 'Home' } };

/** i18n.js as a page's own script loads it, `stored` the language the person chose. */
function page(stored, tag = { async: false }) {
  const asked = [];
  const attrs = {};
  const ctx = {
    console,
    localStorage: { getItem: () => stored, setItem() {} },
    CustomEvent: class { constructor(type) { this.type = type; } },
    dispatchEvent() {},
    fetch: async (url) => { asked.push('fetch ' + url); return { ok: true, json: async () => FILE }; },
    XMLHttpRequest: class {
      open(how, url, async) { this.line = (async ? 'later ' : 'now ') + url; }
      send() { asked.push(this.line); this.status = 200; this.responseText = JSON.stringify(FILE); }
    },
    document: { currentScript: tag, readyState: 'loading', addEventListener() {}, querySelectorAll: () => [], documentElement: { setAttribute: (k, v) => { attrs[k] = v; } } },
    HOS_I18N_EN: PAGE_EN,
  };
  ctx.window = ctx;
  vm.createContext(ctx);
  const src = fs.readFileSync(path.join(ROOT, 'web', 'shared', 'i18n.js'), 'utf8');
  vm.runInContext(src, ctx);
  return { ctx, asked, attrs, src };
}

test('someone reading English fetches no other language', () => {
  const p = page('en');
  assert.deepStrictEqual(p.asked, []);
  assert.strictEqual(p.ctx.i18n.t('a.kept'), 'Kept 7 days');
  assert.strictEqual(p.ctx.i18n.madeBy(), null);
});

test('a chosen language is there before the page builds, English where the translation is outdated', async () => {
  const p = page('zh');
  assert.deepStrictEqual(p.asked, ['now /data/i18n/zh.json']);
  assert.strictEqual(p.ctx.i18n.t('a.home'), '首页');
  assert.strictEqual(p.ctx.i18n.t('a.kept'), 'Kept 7 days', 'the English changed since: the old translation is not shown');
  assert.strictEqual(p.ctx.i18n.t('made_from.a.home'), 'made_from.a.home', 'a fingerprint is not a word');
  assert.strictEqual(p.ctx.i18n.madeBy(), 'ai');
  assert.deepStrictEqual(p.attrs, { dir: 'ltr', lang: 'zh-Hans' }, 'the tag that has a device draw the simplified forms');
  // The shell adds the file again and loads the language: nothing is read twice or started over.
  const first = p.ctx.i18n;
  vm.runInContext(p.src, p.ctx);
  assert.strictEqual(p.ctx.i18n, first);
  await p.ctx.i18n.load('zh');
  assert.deepStrictEqual(p.asked, ['now /data/i18n/zh.json']);
});

test('added by the shell, the file waits for load() and still leaves outdated lines in English', async () => {
  const p = page('zh', { async: true });
  assert.deepStrictEqual(p.asked, []);
  await p.ctx.i18n.load('zh');
  assert.deepStrictEqual(p.asked, ['fetch /data/i18n/zh.json']);
  assert.deepStrictEqual([p.ctx.i18n.t('a.home'), p.ctx.i18n.t('a.kept')], ['首页', 'Kept 7 days']);
});

// ── Where a line sits, who reads it, in what mood ───────────────────────────

test('what a line is, read off its key and the code that shows it', () => {
  const code = [
    { file: 'src/gui/pages/x.rs', text: 'ui.heading(t("p.top"));\n if widgets::Button::primary(t("p.go")).hint("p.go_hint").show(ui, theme) {}\n widgets::form_row(ui, theme, t("p.size"), |ui| {});\n return Err(tf("p.no", &[("why", &e)]));\n let kind = t(&format!("p.kinds.{}", id));\n let toast = t("p.saved").to_string();\n widgets::form_row(ui, theme, t("p.long"), |ui| {});' },
    { file: 'web/pages/x.html', text: '<button class="b" data-i18n="p.go">Go</button><a href="/" data-i18n="p.link">All</a><input data-i18n-placeholder="p.box" data-i18n-aria-label="p.aloud">' },
    { file: 'web/pages/x-app.js', text: 'el.innerHTML = `<div><button type="button">${esc(i18n.t(\'p.web\'))}</button><p title="${i18n.t(\'p.tip2\')}"></p></div>`;\n btn.textContent = i18n.t("p.stop");\n alert(i18n.t("p.failed"));\n i18n.tn("p.n", count);\n row.push(i18n.t("p.mode_" + mode));' },
  ];
  const en = new Map(Object.entries({
    'p.top': 'Size', 'p.go': 'Go', 'p.go_hint': 'Goes there.', 'p.size': 'Size', 'p.no': 'No: {{why}}', 'p.kinds.iron': 'Iron', 'p.saved': 'Saved',
    'p.long': 'This row is a whole sentence.', 'p.link': 'All', 'p.box': 'your name', 'p.aloud': 'Name', 'p.web': 'Send', 'p.tip2': 'More', 'p.stop': 'Stop',
    'p.failed': 'It failed.', 'p.n.one': '{{n}} file', 'p.n.other': '{{n}} files', 'p.mode_night': 'Night', 'p.tail': ', then {{x}}', 'p.nowhere': 'Open', 'p.far_hint': 'Opens it.',
  }));
  const at = wordPlaces(en, code);
  const kinds = Object.fromEntries([...at].map(([k, p]) => [k.slice(2), p.kind]));
  assert.deepStrictEqual(kinds, {
    top: 'heading', go: 'button', go_hint: 'hint', size: 'label', no: 'notice of a failure', 'kinds.iron': 'one of a list', saved: 'notice', long: 'text',
    link: 'link', box: 'example in an empty box', aloud: 'read aloud by a screen reader', web: 'button', tip2: 'hint', stop: 'button', failed: 'notice',
    'n.one': null, 'n.other': null, mode_night: 'one of a list', tail: 'piece of a longer line', nowhere: null, far_hint: 'hint',
  });
  assert.deepStrictEqual(at.get('p.go').files, ['src/gui/pages/x.rs', 'web/pages/x.html']);
  assert.strictEqual(T.placeWords(at.get('p.go'), 'Go'), 'button, x.rs', 'a short line says which file shows it');
  assert.strictEqual(T.placeWords(at.get('p.long'), en.get('p.long')), 'text');
});

test('the areas say who reads a line and in what mood: the closest key first, then the files that show it', () => {
  const notes = path.join(ROOT, 'data', 'i18n', 'translating');
  const { areas } = JSON.parse(fs.readFileSync(path.join(notes, 'areas.json'), 'utf8'));
  const places = new Map([['brand_new.x', { files: ['src/gui/pages/server_settings/alerts.rs'] }], ['brand_new.y', { files: ['src/gui/pages/calendar.rs'] }]]);
  const of = T.areasOf(['quests.card_hint', 'chat.send', 'chat.warnings.title', 'chat', 'illness.passed', 'skills.first_aid.s1_a', 'skills.pottery.s1_a', 'npc/crew.ron#x/dialog/0', 'items.csv#name/Bread', 'how_to/water/boil_water_safe.json#title', 'how_to/planned.json#title', ...places.keys()], places, areas);
  assert.deepStrictEqual([...of.values()].map((a) => a.name), ['story and quests', 'talking with people', 'safety and first aid', 'talking with people', 'safety and first aid', 'safety and first aid', 'learning', 'story and quests', 'names of things', 'safety and first aid', 'learning', 'running a server', 'menus and settings']);
  for (const a of areas) assert.ok(a.who && a.mood, a.name + ' says who and what mood');
  // A language's own word on a mood names an area there is.
  for (const f of fs.readdirSync(notes).filter((n) => n.endsWith('-terms.json'))) {
    for (const name of Object.keys(JSON.parse(fs.readFileSync(path.join(notes, f), 'utf8')).voice || {})) assert.ok(areas.some((a) => a.name === name), f + ': no area is called ' + name);
  }
});

// ── A batch out and back ────────────────────────────────────────────────────

test('a batch goes out, its answers come back, and a wrong answer is refused by name', () => {
  const dir = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hos-i18n-'));
  try {
    const run = (...args) => {
      try {
        return { code: 0, out: execFileSync(process.execPath, [path.join(ROOT, 'scripts', 'i18n-translate.js'), ...args], { env: { ...process.env, HOS_I18N_DIR: dir }, encoding: 'utf8' }) };
      } catch (e) { return { code: e.status, out: e.stdout + e.stderr }; }
    };
    const write = (o) => fs.writeFileSync(path.join(dir, 'en.json'), JSON.stringify(o));
    write({ meta: { language: 'English', code: 'en' }, a: { save: 'Save', kept: 'Kept {{n}} days', two: 'One\nTwo' } });
    fs.writeFileSync(path.join(dir, 'zh.json'), JSON.stringify({ meta: { language: '简体中文', code: 'zh' } }));
    // `check` reads the longer texts too: this language has none.
    fs.mkdirSync(path.join(dir, 'translating'));
    fs.writeFileSync(path.join(dir, 'translating', 'texts.json'), JSON.stringify({ texts: {} }));
    const out = path.join(dir, 'out');
    assert.strictEqual(run('batch', 'zh', '--out', out).code, 0);
    assert.strictEqual(fs.readFileSync(path.join(out, 'batch-01.en.txt'), 'utf8'), '# number|key|what it is|English. Answer with number|translation, one line each.\n# In a\n1|save||Save\n2|kept||Kept {{n}} days\n3|two||One\\nTwo\n');
    const answers = path.join(out, 'batch-01.zh.txt');
    fs.writeFileSync(answers, '1|保存\n2|保存数天\n3|一\\n二\n');
    const wrong = run('merge', 'zh', answers);
    assert.strictEqual(wrong.code, 1);
    assert.match(wrong.out, /2 merged, 1 refused/);
    assert.match(wrong.out, /line 2 a\.kept: placeholders/);
    fs.writeFileSync(answers, '2|保存 {{n}} 天\n');
    assert.strictEqual(run('merge', 'zh', answers, '--partial').code, 0);
    const zh = JSON.parse(fs.readFileSync(path.join(dir, 'zh.json'), 'utf8'));
    assert.deepStrictEqual(zh.a, { save: '保存', kept: '保存 {{n}} 天', two: '一\n二' });
    assert.strictEqual(zh.made_from.a.save, i18n.fingerprint('Save'));
    assert.match(run('status', 'zh').out, /3 of 3 lines translated, 0 outdated/);
    // Another lane changes the English: reported, checked clean, and the next batch asks for it again.
    write({ meta: { language: 'English', code: 'en' }, a: { save: 'Keep', kept: 'Kept {{n}} days', two: 'One\nTwo' } });
    assert.match(run('status', 'zh', '--list').out, /1 outdated[\s\S]*OUTDATED a\.save\s+English now: Keep\s+was: 保存/);
    assert.strictEqual(run('check').code, 0);
    run('batch', 'zh', '--out', out, '--name', 'again');
    assert.match(fs.readFileSync(path.join(out, 'again-01.en.txt'), 'utf8'), /^#[^\n]*\n# In a\n1\|save\|\|Keep\n/);
  } finally {
    fs.rmSync(dir, { recursive: true, force: true });
  }
});

test('a batch holding a document gives every line in the one form, and is merged only as what it is', () => {
  // A document's section and "2|..." lines in one file were answered so too (issue 104).
  const data = fs.mkdtempSync(path.join(require('../lib/scratch.js').dir(), 'hos-i18n-'));
  try {
    const dir = path.join(data, 'i18n');
    const put = (file, text) => {
      fs.mkdirSync(path.dirname(path.join(data, file)), { recursive: true });
      fs.writeFileSync(path.join(data, file), typeof text === 'string' ? text : JSON.stringify(text));
    };
    put('library/w.md', '# Water\n\nBoil it.\n');
    put('list.json', { a: 'Cover it.' });
    put('i18n/translating/texts.json', { texts: { library: { documents: ['library/w.md'] }, list: { files: 'list.json', fields: ['a'] } } });
    put('i18n/en.json', { meta: { language: 'English', code: 'en' }, a: { save: 'Save' } });
    put('i18n/zh.json', { meta: { language: '简体中文', code: 'zh' } });
    const run = (...args) => {
      const r = spawnSync(process.execPath, [path.join(ROOT, 'scripts', 'i18n-translate.js'), ...args], { env: { ...process.env, HOS_I18N_DIR: dir }, encoding: 'utf8' });
      return { code: r.status, out: r.stdout + r.stderr };
    };
    assert.strictEqual(run('batch', 'zh', '--out', path.join(data, 'out'), '--texts', 'all').code, 0);
    assert.strictEqual(fs.readFileSync(path.join(data, 'out', 'batch-01.en.txt'), 'utf8').replace(/\n+/g, '\n'),
      '<!-- 1 | library/w.md#top -->\n# Water\nBoil it.\n<!-- 2 | list.json#a -->\nCover it.\n');
    // Without the `--texts` it was made with, a merge said "2 merged" and wrote nothing (2026-12-22).
    const answers = path.join(data, 'out', 'batch-01.zh.txt');
    fs.writeFileSync(answers, '<!-- 1 -->\n# 水\n\n煮开。\n\n<!-- 2 -->\n盖好。\n');
    const lost = run('merge', 'zh', answers);
    assert.strictEqual(lost.code, 1, lost.out);
    assert.match(lost.out, /0 merged, 2 refused[\s\S]*--texts/);
    assert.strictEqual(run('merge', 'zh', answers, '--texts', 'all').code, 0);
    assert.match(fs.readFileSync(path.join(dir, 'zh', 'library', 'w.md'), 'utf8'), /煮开。/);
    assert.match(fs.readFileSync(path.join(dir, 'zh', 'list.json'), 'utf8'), /盖好。/);
  } finally {
    fs.rmSync(data, { recursive: true, force: true });
  }
});
