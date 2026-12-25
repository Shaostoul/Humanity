#!/usr/bin/env node
/**
 * i18n-translate.js: write a translation of the app's and the website's words, and keep it current
 * (docs/design/words-i18n.md, section 9). English is data/i18n/en.json; a translation is
 * data/i18n/<code>.json, and beside its words it keeps `made_from`: for each key, the fingerprint of
 * the English its words were made from (web/shared/i18n.js `fingerprint`; the desktop app's twin is
 * humanity_core::i18n::fingerprint). When the English changes, the fingerprints differ: that line is
 * OUTDATED, both apps show the English until it is translated again, and `status` counts it. Nothing
 * here ever fails because English changed, so a translation never stops another lane's push.
 *
 *   node scripts/i18n-translate.js status [zh] [--list]     what is translated, outdated and missing
 *   node scripts/i18n-translate.js check [zh]               fails on a broken translation (below)
 *   node scripts/i18n-translate.js batch zh --out <dir>     write what needs translating into files
 *        [--groups chat,settings] [--not dev,ops] [--area "first run"] [--words 4500] [--name <stem>]
 *   node scripts/i18n-translate.js merge zh <answers.txt> [...] [--partial] [--dry]
 *                                                           --partial: a file of corrections; --dry: check, write nothing
 *   node scripts/i18n-translate.js pairs zh --out <dir> [--groups ..] [--area ..] [--careful] [--words 4500]
 *                                                           English and translation side by side, to review
 *   node scripts/i18n-translate.js set zh nav.home "首页"   one corrected line, by hand
 *   node scripts/i18n-translate.js terms zh                 lines that do not use the terms list's word
 *   node scripts/i18n-translate.js labels zh                lines that name a button by another name than the button's
 *   node scripts/i18n-translate.js starter [zh]             the starter set: its words, and how far a language is with it
 *   node scripts/i18n-translate.js doubts zh [--list]       lines a script finds odd: a number, a length, a word to avoid
 *        batch and pairs take [--starter "<part>" | all] and [--not-careful]; words-i18n.md, section 11
 *
 * A BATCH is two files: <name>.en.txt, `<number>|<key without its group>|<what it is>|<English>` a line
 * under a line naming the group (a line break in
 * the words is written \n), for whoever translates; and <name>.json, which keeps each line's key and exact
 * English for `merge`. The answer is <name>.zh.txt beside them: `<number>|<translation>` a line.
 * `merge` refuses a line that breaks a rule, says why, and merges the rest. The person or agent
 * translating reads data/i18n/translating/<code>-terms.json first: the rules and the terms.
 * Beside them stands <name>.sheet.md: the one page to read first, with the rules, the words of that
 * batch and ten examples (scripts/lib/translation-help.js). A line whose English is translated
 * elsewhere offers that translation; the answer `<number>|=` takes it.
 * What a line is (a button, a hint, a heading) is read off the key and the code that shows it
 * (scripts/lib/word-places.js); above the lines of each area stand who reads them and in what mood
 * (data/i18n/translating/areas.json, and `voice` in the language's terms file).
 *
 * THE LONGER TEXTS (the dictionary, the help, the how-tos: words that live in a data file of their
 * own) are listed in data/i18n/translating/texts.json. Every command takes `--texts <name>` for one of
 * them, or `--texts all`: a line's key is then `<file>#<the way to it>`, and the translation of
 * data/<file> is data/i18n/<code>/<file> (docs/design/words-i18n.md, section 10). A Library document goes
 * by sections: its key is `library/water.md#Boiling`, and a batch or an answer file holds each section
 * as Markdown under a line `<!-- 3 -->` with its number, in place of `3|...`.
 *
 * WHAT `check` FAILS ON (scripts/tests/i18n-translate.test.js runs it): a translation whose English
 * is unchanged and that lost, gained or altered a {{placeholder}}, a [[term]] mark, an HTML tag or a
 * line break; an empty one; one half of a .one / .other pair; and a key English never had. In a document,
 * a section that lost a heading, a link, a list item or a table row, or that holds a line of an answer
 * file (`2|...`). A key whose English changed or went away is outdated, never an error. It reads the words
 * and the longer texts; `--texts <name>` reads only those.
 */
'use strict';

const fs = require('fs');
const path = require('path');
const { fingerprint, places, sections } = require('../web/shared/i18n.js');
const { layTable, kindsOf } = require('./lib/data-tables.js');
const { wordPlaces } = require('./lib/word-places.js');
const { starterOf, repeatsOf, doubtsOf, sheet } = require('./lib/translation-help.js');

const ROOT = path.resolve(__dirname, '..');
const DIR = process.env.HOS_I18N_DIR || path.join(ROOT, 'data', 'i18n');
const NOTES = path.join(DIR, 'translating');
const DATA = path.dirname(DIR);

// ── Reading and writing the files ───────────────────────────────────────────

const read = (file) => JSON.parse(fs.readFileSync(file, 'utf8'));
const langFile = (code) => path.join(DIR, code + '.json');

/** Every word of a language file by its dotted key, in the file's order (`meta` and `made_from` aside). */
function flatten(obj, prefix = '', out = new Map()) {
  for (const [k, v] of Object.entries(obj)) {
    if (!prefix && (k === 'meta' || k === 'made_from')) continue;
    const key = prefix ? prefix + '.' + k : k;
    if (typeof v === 'string') out.set(key, v);
    else if (v && typeof v === 'object') flatten(v, key, out);
  }
  return out;
}

function put(obj, key, value) {
  const parts = key.split('.');
  const last = parts.pop();
  let at = obj;
  for (const p of parts) at = at[p] && typeof at[p] === 'object' ? at[p] : (at[p] = {});
  at[last] = value;
}

/** A translation as { meta, words: Map, made: Map }. */
function load(code) {
  const file = langFile(code);
  if (!fs.existsSync(file)) return { meta: { language: code, code, direction: 'ltr' }, words: new Map(), made: new Map(), keepsMade: true };
  const data = read(file);
  return { meta: data.meta || {}, words: flatten(data), made: flatten(data.made_from || {}), keepsMade: !!data.made_from };
}

/** The file's text: meta, the words in English's order, then what each was made from. A key English
 *  no longer has is left out. */
function serialize(lang, en) {
  const words = {};
  const made = {};
  for (const key of en.keys()) {
    if (!lang.words.has(key)) continue;
    put(words, key, lang.words.get(key));
    if (lang.made.has(key)) put(made, key, lang.made.get(key));
  }
  const out = { meta: lang.meta, ...words };
  if (Object.keys(made).length) out.made_from = made;
  return JSON.stringify(out, null, 2) + '\n';
}

// ── The longer texts ────────────────────────────────────────────────────────

/** The files under data/ that match `pattern` (* for any one name), with forward slashes, sorted. */
function filesLike(pattern) {
  let found = [''];
  for (const part of pattern.split('/')) {
    const re = new RegExp('^' + part.split('*').map(escapeRe).join('[^/]*') + '$');
    found = found.flatMap((at) => {
      const dir = path.join(DATA, at);
      if (!fs.statSync(dir).isDirectory()) return [];
      return fs.readdirSync(dir).filter((n) => re.test(n)).sort().map((n) => (at ? at + '/' : '') + n);
    });
  }
  return found.filter((f) => fs.statSync(path.join(DATA, f)).isFile());
}

/** A field of texts.json as a test of a place: * is one step of the way, ** any number of them. */
const fieldRe = (f) => new RegExp('^' + f.split('/').map((p) => (p === '**' ? '(?:.*)' : p.split('*').map(escapeRe).join('[^/]+'))).join('/') + '$');

const isDoc = (file) => file.endsWith('.md');
/** A CSV or RON file of the game's (items, quests): its lines are kept by their field and English. */
const isTable = (file) => /\.(csv|ron)$/.test(file);
/** The JSON files of texts.json's `tables`: lists too, whose short words come again in each other. */
const lists = new Set();
const isList = (file) => isTable(file) || lists.has(file);
/** Where the translation of data/<file> is: the same path under the language, a table's as JSON. */
const translated = (dir, code, file) => path.join(dir, code, isTable(file) ? file + '.json' : file);

/** A document's sections by name: the heading's words, or "top" for what stands before the first. */
function docSections(text) {
  const out = new Map();
  for (const s of sections(text)) {
    const name = s.startsWith('## ') ? s.slice(3).split('\n')[0].trim() : 'top';
    let key = name;
    for (let n = 2; out.has(key); n++) key = name + ' (' + n + ')';
    out.set(key, s);
  }
  return out;
}

/** The longer texts called `name` ("all" for every one) in the shape of the words' file:
 *  { en: Map(file#place -> English), files }. */
function textsEnglish(name) {
  const list = read(path.join(NOTES, 'texts.json')).texts;
  if (name !== 'all' && !list[name]) throw new Error('texts.json lists ' + Object.keys(list).join(', ') + ', not ' + name);
  const en = new Map();
  const files = [];
  for (const [n, t] of Object.entries(list)) {
    if (name !== 'all' && n !== name) continue;
    for (const file of t.documents || []) {
      files.push(file);
      for (const [at, s] of docSections(fs.readFileSync(path.join(DATA, file), 'utf8'))) en.set(file + '#' + at, s);
    }
    // Words, not a number, a lone {placeholder} or what `not` leaves out.
    const words = (s) => /\p{L}/u.test(s.replace(/\{[^{}]*\}/g, '')) && !(t.not && new RegExp(t.not).test(s));
    for (const [pattern, shown] of [...Object.entries(t.tables || {}), ...(t.files ? [[t.files, t.fields]] : [])]) {
      const fields = shown.map(fieldRe);
      for (const file of filesLike(pattern)) {
        if ((t.skip || []).includes(file)) continue;
        files.push(file);
        if (t.tables) lists.add(file);
        const keep = (at, s, key) => { if (words(s) && fields.some((re) => re.test(at))) en.set(file + '#' + key, s); };
        if (isTable(file)) layTable(file, fs.readFileSync(path.join(DATA, file), 'utf8'), (field, s) => keep(field, s, field + '/' + s));
        else places(read(path.join(DATA, file)), (at, s) => keep(at, s, at));
      }
    }
  }
  return { en, files };
}

/** Their translation (under `dir`), every file's together, as `load` gives the words' file. */
function textsLoad(code, files, dir = DIR) {
  const lang = { meta: load(code).meta, words: new Map(), made: new Map(), keepsMade: true };
  for (const file of files) {
    const f = translated(dir, code, file);
    if (!fs.existsSync(f)) continue;
    if (isDoc(file)) {
      for (const part of fs.readFileSync(f, 'utf8').replace(/\r\n/g, '\n').split('<!-- made_from ').slice(1)) {
        const end = part.indexOf('-->');
        const [, made, at] = /^(\S+) ?(.*)$/.exec(part.slice(0, end).trim());
        lang.words.set(file + '#' + at, part.slice(end + 3).trim());
        lang.made.set(file + '#' + at, made);
      }
      continue;
    }
    const data = read(f);
    for (const [at, s] of Object.entries(data.words || {})) {
      lang.words.set(file + '#' + at, s);
      // A table's key holds the English itself, so it needs no fingerprint kept beside it.
      if (isTable(file)) lang.made.set(file + '#' + at, fingerprint(at.slice(at.indexOf('/') + 1)));
    }
    for (const [at, s] of Object.entries(data.made_from || {})) lang.made.set(file + '#' + at, s);
  }
  return lang;
}

/**
Write `text` to `f`, unless it already says that apart from its line ends. On Windows git hands files out
with CRLF, and one corrected line rewrote thirty other files with LF (2026-12-23).
*/
function writeIfChanged(f, text) {
  if (fs.existsSync(f) && fs.readFileSync(f, 'utf8').replace(/\r\n/g, '\n') === text) return;
  fs.writeFileSync(f, text);
}

/** Write each file that has a translated line, and leave alone those whose words did not change. */
function textsSave(code, lang, en, files, dir = DIR) {
  for (const file of files) {
    const out = { words: {}, made_from: {} };
    for (const key of en.keys()) {
      if (!key.startsWith(file + '#') || !lang.words.has(key)) continue;
      const at = key.slice(file.length + 1);
      out.words[at] = lang.words.get(key);
      if (lang.made.has(key)) out.made_from[at] = lang.made.get(key);
    }
    if (!Object.keys(out.words).length) continue;
    if (isTable(file)) delete out.made_from;
    const f = translated(dir, code, file);
    fs.mkdirSync(path.dirname(f), { recursive: true });
    writeIfChanged(f, isDoc(file)
      ? Object.entries(out.words).map(([at, s]) => '<!-- made_from ' + out.made_from[at] + ' ' + at + ' -->\n' + s + '\n').join('\n')
      : JSON.stringify(out, null, 2) + '\n');
  }
}

/** The page a word is on: a key's first part, or a longer text's file. */
const groupOf = (key) => (key.includes('#') ? key.split('#')[0] : key.split('.')[0]);

// ── What a translation must keep ────────────────────────────────────────────

const all = (s, re) => (s.match(re) || []).sort();
const same = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);

/** The glossary terms a string marks, sorted; null when a mark is half written. */
function terms(s) {
  if (all(s, /\[\[/g).length !== all(s, /\]\]/g).length) return null;
  return (s.match(/\[\[[^[\]]*\]\]/g) || []).map((m) => m.slice(2, -2).split('|').pop()).sort();
}

const list = (a) => (a.length ? a.join(' ') : 'none');

/** What is wrong with a translated section of a document: it keeps the shape the page draws, and
 *  every link, picture and code sample. */
function sectionProblems(en, text) {
  if (!text.trim()) return ['it is empty'];
  const out = [];
  const keep = (what, re) => {
    const a = [...en.matchAll(re)].map((m) => m[1]).sort();
    const b = [...text.matchAll(re)].map((m) => m[1]).sort();
    if (!same(a, b)) out.push(what + ': the English has ' + list(a.filter((x) => !b.includes(x))) + ', this has ' + list(b.filter((x) => !a.includes(x))) + ' (' + a.length + ' and ' + b.length + ')');
  };
  keep('headings', /^(#{1,6}) /gm);
  keep('links', /\]\(([^)\s]+)/g);
  keep('code samples', /```([\s\S]*?)```/g);
  keep('list items', /^( *(?:[-*]|\d+\.)) /gm);
  keep('table rows', /^(\|)/gm);
  keep('quotes', /(?:^(>) .*(?:\n|$))+/gm); // a quote, however many lines it is broken over
  if (/<!--/.test(text)) out.push('a comment mark <!--');
  // An answer in the other form (`2|...`) after a document's section is read as part of it (issue 104).
  const stray = /^\s*(\d+\|)/m.exec(text);
  if (stray) out.push('a line that starts "' + stray[1] + '": the answer to another line of the batch');
  return out;
}

/** What is wrong with `text` as a translation of `en`: a list of plain sentences, empty when fine. */
function problems(en, text, key = '') {
  if (isDoc(key.split('#')[0])) return sectionProblems(en, text);
  const out = [];
  if (!text.trim() && en.trim()) return ['it is empty'];
  const ph = /\{\{[^{}]*\}\}|\{[a-z_]+\}/g;
  const a = all(en, ph);
  const b = all(text, ph);
  if (!same(a, b)) out.push('placeholders: the English has ' + list(a) + ', this has ' + list(b));
  const doubles = b.filter((x) => x.startsWith('{{')).length;
  if (all(text, /\{\{/g).length !== doubles || all(text, /\}\}/g).length !== doubles) out.push('a half-written {{placeholder}}');
  const ta = terms(en);
  const tb = terms(text);
  if (tb === null) out.push('a half-written [[mark]]');
  else if (ta && !same(ta, tb)) out.push('glossary marks: the English marks ' + list(ta) + ', this marks ' + list(tb));
  const tag = /<\/?[a-z][^<>]*>/gi;
  if (!same(all(en, tag), all(text, tag))) out.push('tags: the English has ' + list(all(en, tag)) + ', this has ' + list(all(text, tag)));
  const nl = /\n/g;
  if (all(en, nl).length !== all(text, nl).length) out.push('line breaks: the English has ' + all(en, nl).length + ', this has ' + all(text, nl).length);
  return out;
}

/** 'current', 'outdated' (its English changed or went away), or 'unknown' (no fingerprint kept). */
function state(key, en, lang) {
  const made = lang.made.get(key);
  if (made === undefined) return 'unknown';
  return en.has(key) && fingerprint(en.get(key)) === made ? 'current' : 'outdated';
}

/** Every broken line of a translation: [{ key, why }]. */
function checkLanguage(en, lang) {
  const bad = [];
  for (const [key, text] of lang.words) {
    const st = state(key, en, lang);
    if (st === 'outdated') continue; // shown in English; never an error
    if (!en.has(key)) { bad.push({ key, why: 'English has no such key' }); continue; }
    if (st === 'unknown' && lang.keepsMade) {
      bad.push({ key, why: 'it does not say which English it was made from: write it with `node scripts/i18n-translate.js set ' + lang.meta.code + ' ' + key + ' "..."`' });
    }
    for (const why of problems(en.get(key), text, key)) bad.push({ key, why });
    const pair = /\.(one|other)$/.exec(key);
    if (pair) {
      const twin = key.slice(0, -pair[1].length) + (pair[1] === 'one' ? 'other' : 'one');
      if (en.has(twin) && !lang.words.has(twin)) bad.push({ key, why: 'its pair ' + twin + ' is not translated' });
    }
  }
  return bad;
}

/**
 * A line of a longer text is known by its place ("topics/identity/body/2"), so one new paragraph
 * moves every line after it. Give each line that only moved the translation its English had before,
 * found by the English's fingerprint in the same file; returns the keys it filled.
 */
function followMoves(en, lang) {
  const were = new Map();
  for (const [key, made] of lang.made) {
    const at = groupOf(key) + '#' + made;
    if (lang.words.has(key) && !were.has(at)) were.set(at, lang.words.get(key));
  }
  const moved = [];
  for (const [key, english] of en) {
    if (lang.words.has(key) && state(key, en, lang) !== 'outdated') continue;
    const made = fingerprint(english);
    const text = were.get(groupOf(key) + '#' + made);
    if (text === undefined) continue;
    lang.words.set(key, text);
    lang.made.set(key, made);
    moved.push(key);
  }
  return moved;
}

/**
 * The game's lists say many names twice: an item, the recipe that makes it, the plant it comes
 * from. One English name takes one translation: give each untranslated line of a list the words
 * another line with the same English has, and return the lines still to do, each English once.
 *
 * One English name can be two things: walnut the nut and walnut the wood, a furnace that heats a
 * home and one that melts ore. `others` (the languages already translated) say where: when one of
 * them has a different word in each place, the line is asked for. Spanish got the nut for the wood
 * on 2026-12-25; the Chinese had told the two apart.
 */
function sameEnglish(keys, en, lang, others = []) {
  const oneThing = (a, b) => others.every((o) => !o.words.has(a) || !o.words.has(b) || o.words.get(a) === o.words.get(b));
  const find = (map, key) => (map.get(en.get(key)) || []).find((k) => oneThing(k, key));
  const add = (map, key) => map.set(en.get(key), [...(map.get(en.get(key)) || []), key]);
  const known = new Map();
  for (const key of lang.words.keys()) {
    if (isList(groupOf(key)) && state(key, en, lang) === 'current') add(known, key);
  }
  const asked = new Map();
  const filled = [];
  const left = keys.filter((key) => {
    if (!isList(groupOf(key))) return true;
    const from = find(known, key);
    if (from) {
      lang.words.set(key, lang.words.get(from));
      lang.made.set(key, fingerprint(en.get(key)));
      filled.push(key);
      return false;
    }
    return !find(asked, key) && add(asked, key);
  });
  return { left, filled };
}

/** Counts per group: { total, current, outdated, missing } and the keys of the last two. */
function statusOf(en, lang) {
  const groups = new Map();
  const sum = { total: 0, done: 0, outdated: [], missing: [], gone: [] };
  for (const key of en.keys()) {
    const g = groupOf(key);
    if (!groups.has(g)) groups.set(g, { total: 0, done: 0, outdated: 0, missing: 0 });
    const row = groups.get(g);
    row.total++; sum.total++;
    if (!lang.words.has(key)) { row.missing++; sum.missing.push(key); }
    else if (state(key, en, lang) === 'outdated') { row.outdated++; sum.outdated.push(key); }
    else { row.done++; sum.done++; }
  }
  for (const key of lang.words.keys()) if (!en.has(key)) sum.gone.push(key);
  return { groups, sum };
}

// ── Batches and answers ─────────────────────────────────────────────────────

const oneLine = (s) => s.replace(/\n/g, '\\n');
const wordsIn = (s) => s.split(/\s+/).filter(Boolean).length;

/** Is `key` in one of `picks` (a group such as "chat", or the start of a key such as "settings.account")? */
const inside = (key, picks) => picks.some((p) => key === p || key.startsWith(p + '.') || key.startsWith(p + '#') || key.startsWith(p + '/'));

/**
 * Who reads each key and in what mood (data/i18n/translating/areas.json): Map(key -> area). The closest
 * `keys` or `texts` decides, then the files that show the words, then the first area.
 */
function areasOf(keys, shownBy, areas) {
  const closest = (key) => {
    let best = null;
    for (const a of areas) for (const k of [...a.keys, ...a.texts]) if (inside(key, [k]) && (!best || k.length > best.k.length)) best = { a, k };
    return best && best.a;
  };
  const byFiles = (files) => {
    let best = null;
    for (const a of areas) {
      const n = files.filter((f) => a.files.some((s) => f.startsWith(s))).length;
      if (n * 2 > files.length && (!best || n > best.n)) best = { a, n };
    }
    return best && best.a;
  };
  return new Map(keys.map((k) => [k, closest(k) || byFiles((shownBy.get(k) || { files: [] }).files) || areas[0]]));
}

/** An area as a translator reads it above its lines; `voice` is the language's own word on the mood. */
const areaLine = (area, voice) => 'Area: ' + area.name + '. Read by ' + area.who + '. Mood: ' + area.mood +
  (voice && voice[area.name] ? ' In this language: ' + voice[area.name] : '');

/** What a line is, and the file that shows it when its English is too short to say. */
function placeWords(place, english) {
  if (!place) return '';
  const file = wordsIn(english) <= 3 && place.files.length ? path.basename(place.files[0]) : '';
  return [place.kind, file].filter(Boolean).join(', ');
}

/** Split keys into runs of about `limit` words, never inside a group unless the group is bigger. */
function split(keys, en, limit) {
  const byGroup = new Map();
  for (const k of keys) {
    const g = groupOf(k);
    if (!byGroup.has(g)) byGroup.set(g, []);
    byGroup.get(g).push(k);
  }
  const out = [];
  let cur = [];
  let n = 0;
  const flush = () => { if (cur.length) out.push(cur); cur = []; n = 0; };
  for (const list of byGroup.values()) {
    const size = list.reduce((a, k) => a + wordsIn(en.get(k)) + 1, 0);
    if (n && n + size > limit) flush();
    for (const k of list) {
      cur.push(k);
      n += wordsIn(en.get(k)) + 1;
      if (n >= limit) flush();
    }
  }
  flush();
  return out;
}

/** An answer file's lines as Map(number -> text). */
function readAnswers(text) {
  const out = new Map();
  if (/^<!-- \d+ -->\s*$/m.test(text)) {
    const parts = text.replace(/^\uFEFF/, '').replace(/\r\n/g, '\n').split(/^<!-- (\d+) -->[ \t]*$/m);
    for (let i = 1; i < parts.length; i += 2) out.set(Number(parts[i]), parts[i + 1].trim());
    return out;
  }
  for (const line of text.replace(/^﻿/, '').split(/\r?\n/)) {
    const m = /^\s*(\d+)\|(.*)$/.exec(line);
    if (m) out.set(Number(m[1]), m[2].replace(/\\n/g, '\n'));
  }
  return out;
}

/** Merge one batch's answers into `lang` in place: { merged, refused: [{ key, why }], absent: [key] }.
 *  With `en`, the English the command read, a line it does not hold is refused: saving would drop it. */
function mergeAnswers(lang, batch, answers, en) {
  const res = { merged: 0, refused: [], absent: [], done: [] };
  batch.forEach((row, i) => {
    let text = answers.get(i + 1);
    if (text === undefined) { res.absent.push(row.key); return; }
    if (text.trim() === '=') {
      // "Say it as it is said elsewhere": the translation offered, or the answer to the line it repeats.
      text = row.offer !== undefined ? row.offer : row.like ? answers.get(row.like) : undefined;
      if (text === undefined) { res.refused.push({ key: row.key, line: i + 1, why: '"=" takes what the batch offers, and it offers nothing here' }); return; }
    }
    const why = en && !en.has(row.key)
      ? ['the English read has no such line: merge with the --texts the batch was made with, or it is gone since']
      : problems(row.en, text, row.key);
    if (why.length) { res.refused.push({ key: row.key, line: i + 1, why: why.join('; ') }); return; }
    lang.words.set(row.key, text);
    lang.made.set(row.key, fingerprint(row.en));
    res.merged++;
    res.done.push({ key: row.key, line: i + 1, en: row.en, text });
  });
  return res;
}

// ── Reports for a reviewer (they never fail) ────────────────────────────────

const plain = (s) => s.replace(/\[\[([^\]|]*)(\|[^\]]*)?\]\]/g, '$1');
const escapeRe = (s) => s.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

/** Lines whose English uses a term and whose translation uses none of the term's words. */
function termReport(en, lang, list) {
  const out = [];
  for (const [name, entry] of Object.entries(list.terms)) {
    const forms = name.replace(/\(.*?\)/g, '').split(',').map((s) => s.trim()).filter(Boolean);
    const re = new RegExp('\\b(' + forms.map(escapeRe).join('|') + ')s?\\b', /[A-Z]{2}|^[A-Z]/.test(forms[0]) ? '' : 'i');
    const words = [].concat(entry[lang.meta.code] || []); // the list's words in the language being read
    const lines = [];
    let uses = 0;
    for (const [key, text] of lang.words) {
      if (!en.has(key) || !re.test(plain(en.get(key)))) continue;
      uses++;
      if (!words.some((w) => text.toLowerCase().includes(w.toLowerCase()))) lines.push(key);
    }
    if (lines.length) out.push({ name, words, uses, lines });
  }
  return out;
}

/** Lines that name another control by its English label and not by that label's translation. */
function labelReport(en, lang) {
  const labels = new Map();
  for (const [key, e] of en) {
    const s = plain(e);
    if (!lang.words.has(key) || !/^[A-Z]/.test(s) || s.length < 5 || /[.:!?{]/.test(s)) continue;
    const n = wordsIn(s);
    if (n < 2 || n > 5) continue;
    if (!labels.has(s)) labels.set(s, new Set());
    labels.get(s).add(plain(lang.words.get(key)));
  }
  const out = [];
  for (const [key, text] of lang.words) {
    if (!en.has(key)) continue;
    const s = plain(en.get(key));
    for (const [label, zh] of labels) {
      const at = s.indexOf(label);
      if (at < 0 || s === label || /\w/.test(s[at + label.length] || '')) continue;
      // Named inside a sentence ("press Try again"), not merely how a sentence begins ("Try again later").
      if (/(^|[.:!?\n(])\s*$/.test(s.slice(0, at))) continue;
      if (![...zh].some((w) => plain(text).includes(w))) out.push({ key, label, zh: [...zh] });
    }
  }
  return out;
}

// ── The command line ────────────────────────────────────────────────────────

function options(args) {
  const o = { _: [] };
  for (let i = 0; i < args.length; i++) {
    const m = /^--(out|groups|not|words|name|texts|area|starter)$/.exec(args[i]);
    if (m) o[m[1]] = args[++i];
    else if (args[i].startsWith('--')) o[args[i].slice(2)] = true;
    else o._.push(args[i]);
  }
  o.pick = o.groups ? o.groups.split(',') : null;
  o.skip = o.not ? o.not.split(',') : [];
  return o;
}

const codes = () => fs.readdirSync(DIR).filter((f) => f.endsWith('.json') && f !== 'en.json').map((f) => f.slice(0, -5)).sort();

/** A language's own list of what to look for in an answer: `checks` in its terms file. */
function checksOf(code) {
  const f = path.join(NOTES, code + '-terms.json');
  return (fs.existsSync(f) && read(f).checks) || {};
}

/** The keys a mistake in costs someone something (data/i18n/translating/careful.json). */
function carefulKeys(en) {
  const f = path.join(NOTES, 'careful.json');
  if (!fs.existsSync(f)) return [];
  const c = read(f);
  const said = new RegExp(c.words.map(escapeRe).join('|'), 'i');
  return [...en.keys()].filter((k) => inside(k, c.keys) || said.test(en.get(k)));
}

/** The starter set (data/i18n/translating/starter.json) and which part each of these keys is in. */
function starter(keys) {
  const s = read(path.join(NOTES, 'starter.json'));
  return { ...s, of: starterOf(keys, s) };
}

/** [key, English, translation] of every current line, the words' and the longer texts'. */
function pairsOf(code) {
  const out = [];
  const take = (en, lang) => { for (const [k, v] of lang.words) if (state(k, en, lang) === 'current') out.push([k, en.get(k), v]); };
  take(flatten(read(langFile('en'))), load(code));
  if (fs.existsSync(path.join(NOTES, 'texts.json'))) {
    const long = textsEnglish('all');
    take(long.en, textsLoad(code, long.files));
  }
  return out;
}

function writeBatch(dir, stem, keys, en, line, top = '', extra = () => ({})) {
  fs.writeFileSync(path.join(dir, stem + '.json'), JSON.stringify(keys.map((k, i) => ({ key: k, en: en.get(k), ...extra(k, i + 1) })), null, 1));
  fs.writeFileSync(path.join(dir, stem + '.en.txt'), top + keys.map((k, i) => line(k, i + 1)).join('\n') + '\n');
  console.log(stem + '.en.txt: ' + keys.length + ' lines, ' + keys.reduce((a, k) => a + wordsIn(en.get(k)), 0) + ' words, ' + [...new Set(keys.map(groupOf))].join(' '));
}

function main() {
  const [cmd, ...rest] = process.argv.slice(2);
  const o = options(rest);
  const code = o._[0];
  const texts = o.texts ? textsEnglish(o.texts) : null;
  const en = texts ? texts.en : flatten(read(langFile('en')));
  const loadOne = (c) => (texts ? textsLoad(c, texts.files) : load(c));

  if (cmd === 'status') {
    for (const c of code ? [code] : codes()) {
      const lang = loadOne(c);
      const { groups, sum } = statusOf(en, lang);
      console.log((lang.meta.language || c) + ' (' + c + '): ' + sum.done + ' of ' + sum.total + ' lines translated, ' +
        sum.outdated.length + ' outdated (their English changed; shown in English), ' + sum.missing.length + ' missing' +
        (sum.gone.length ? ', ' + sum.gone.length + ' for words English no longer has' : ''));
      if (code) {
        for (const [g, r] of groups) if (r.outdated || r.missing) console.log('  ' + g + ': ' + r.done + ' of ' + r.total + (r.outdated ? ', ' + r.outdated + ' outdated' : ''));
      }
      if (o.list) for (const k of sum.outdated) console.log('  OUTDATED ' + k + '\n    English now: ' + oneLine(en.get(k)) + '\n    was: ' + oneLine(lang.words.get(k)));
    }
    return 0;
  }

  if (cmd === 'check') {
    // The words and the longer texts, unless `--texts` names some: a check that passed over the texts
    // and said "every translation" let a leftover line reach the site (issue 104).
    const long = texts || textsEnglish('all');
    let n = 0;
    for (const c of code ? [code] : codes()) {
      const bad = checkLanguage(long.en, textsLoad(c, long.files)).map((b) => 'data/i18n/' + c + '/' + b.key + ': ' + b.why);
      if (!texts) bad.push(...checkLanguage(en, load(c)).map((b) => 'data/i18n/' + c + '.json ' + b.key + ': ' + b.why));
      n += bad.length;
      for (const line of bad) console.log(line);
    }
    console.log(n ? 'FAILED: ' + n + ' broken line(s)' : 'every translation keeps its placeholders, marks, tags, line breaks and pairs');
    return n ? 1 : 0;
  }

  if (cmd === 'starter') {
    const long = textsEnglish('all');
    const all = flatten(read(langFile('en')));
    for (const [k, v] of long.en) all.set(k, v);
    const set = starter(all.keys());
    const short = code ? load(code) : null;
    const texts = code ? textsLoad(code, long.files) : null;
    let sum = 0;
    let left = 0;
    for (const p of set.parts) {
      const keys = [...all.keys()].filter((k) => set.of.get(k) === p.name);
      const n = keys.reduce((a, k) => a + wordsIn(all.get(k)), 0);
      const todo = code ? keys.filter((k) => { const l = k.includes('#') ? texts : short; return !l.words.has(k) || state(k, all, l) !== 'current'; }) : [];
      const t = todo.reduce((a, k) => a + wordsIn(all.get(k)), 0);
      console.log(p.name + (p.smallest ? ' (the smallest useful set)' : '') + ': ' + keys.length + ' lines, ' + n + ' words' + (code ? ', still to do ' + todo.length + ' lines, ' + t + ' words' : ''));
      sum += n; left += t;
    }
    console.log('the starter set: ' + sum + ' words' + (code ? ', still to do ' + left : ''));
    return 0;
  }

  if (!cmd || !code) {
    console.log(fs.readFileSync(__filename, 'utf8').split('*/')[0].replace(/^.*\n\/\*\*\n/, '').replace(/^ \* ?/gm, ''));
    return 2;
  }

  const lang = loadOne(code);
  const save = () => (texts ? textsSave(code, lang, en, texts.files) : writeIfChanged(langFile(code), serialize(lang, en)));

  if (cmd === 'batch' || cmd === 'pairs') {
    if (!o.out) throw new Error('--out <dir> says where the files go');
    fs.mkdirSync(o.out, { recursive: true });
    const moved = texts && cmd === 'batch' ? followMoves(en, lang) : [];
    if (moved.length) {
      save();
      console.log(moved.length + ' line(s) had only moved within their file: their translation moved with them');
    }
    let wanted = cmd === 'batch'
      ? [...en.keys()].filter((k) => !lang.words.has(k) || state(k, en, lang) === 'outdated')
      : (o.careful ? carefulKeys(en) : [...en.keys()]).filter((k) => lang.words.has(k) && state(k, en, lang) !== 'outdated');
    if (texts && cmd === 'batch') {
      const same = sameEnglish(wanted, en, lang, codes().filter((c) => c !== code).map(loadOne));
      wanted = same.left;
      if (same.filled.length) {
        save();
        console.log(same.filled.length + ' line(s) of the tables took the words another line with the same English has');
      }
    }
    const shownBy = texts ? new Map() : wordPlaces(en);
    const note = (name) => (fs.existsSync(path.join(NOTES, name)) ? read(path.join(NOTES, name)) : {});
    const areas = note('areas.json').areas || [];
    if (o.area && !areas.some((a) => a.name === o.area)) throw new Error('no area is called ' + o.area + ': ' + areas.map((a) => a.name).join(', '));
    const area = areasOf(wanted, shownBy, areas);
    const first = o.starter ? starter(wanted).of : null;
    const careful = new Set(carefulKeys(en));
    const keys = wanted.filter((k) => (!o.pick || inside(k, o.pick)) && !inside(k, o.skip) && (!o.area || area.get(k).name === o.area) &&
      (!first || (o.starter === 'all' ? first.has(k) : first.get(k) === o.starter)) && !(o['not-careful'] && careful.has(k)));
    const notes = note(code + '-terms.json');
    const voice = notes.voice;
    const known = pairsOf(code);
    const again = repeatsOf(known);
    // A name in a table says what kind of thing it is.
    const kinds = new Map([...new Set(keys.map(groupOf).filter(isTable))].map((f) => [f, kindsOf(f, fs.readFileSync(path.join(DATA, f), 'utf8'))]));
    split(keys, en, Number(o.words) || 4500).forEach((run, i) => {
      const stem = (o.name || (cmd === 'batch' ? 'batch' : 'pairs')) + '-' + String(i + 1).padStart(2, '0');
      // One form for the whole file: a file in both was answered in both, and the answer to a short line
      // became the end of the document's section before it (issue 104).
      const asBlocks = run.some((k) => isDoc(groupOf(k)));
      let last = null;
      let group = null;
      const top = asBlocks ? '' : '# number|key|what it is|English. Answer with number|translation, one line each.\n';
      // What the English already is elsewhere: translated before, or a line above in this file.
      const offers = new Map();
      if (cmd === 'batch' && !asBlocks) {
        const above = new Map();
        run.forEach((k, at) => {
          const english = en.get(k);
          const before = again.line(english).find((t) => t.key !== k && !problems(english, t.text, k).length);
          if (before) offers.set(k, { offer: before.text });
          else if (above.has(english)) offers.set(k, { like: above.get(english) });
          else above.set(english, at + 1);
        });
      }
      if (cmd === 'batch') {
        fs.writeFileSync(path.join(o.out, stem + '.sheet.md'), sheet({
          language: lang.meta.language || code, notes, lines: run.map((k) => en.get(k)), groups: [...new Set(run.map(groupOf))],
          pairs: known, careful: run.some((k) => careful.has(k)),
        }));
      }
      writeBatch(o.out, stem, run, en, (k, n) => {
        // An area is said once, above its first line.
        const said = !area.get(k) || area.get(k) === last ? '' : areaLine(area.get(k), voice);
        last = area.get(k);
        if (asBlocks) {
          const was = lang.words.get(k);
          const theirs = cmd === 'pairs' ? '\n<!-- ' + n + ' = -->\n' + was + '\n' : was ? '\n<!-- ' + n + ' was translated, before the English changed -->\n' + was + '\n' : '';
          return '<!-- ' + n + ' | ' + k + (said ? ' | ' + said : '') + ' -->\n' + en.get(k) + '\n' + theirs;
        }
        // A table's key holds its English: the file and the field say where the line is.
        const at = isTable(groupOf(k)) ? k.slice(0, k.indexOf('/', groupOf(k).length)) : k;
        // The group stands once above its lines: repeated on each, it was a tenth of what a translator reads.
        const inIt = groupOf(k) === group ? '' : '# In ' + groupOf(k) + '\n';
        group = groupOf(k);
        const line = (said ? '# ' + said + '\n' : '') + inIt + n + '|' + at.slice(group.length + 1) + '|' + (kinds.has(group) ? kinds.get(group).get(k.slice(group.length + 1)) || '' : placeWords(shownBy.get(k), en.get(k))) + '|' + oneLine(en.get(k));
        if (cmd === 'pairs') return line + '\n   = ' + oneLine(lang.words.get(k));
        const off = offers.get(k);
        const seen = !off ? again.sentencesIn(en.get(k)).map(([a, b]) => '\n   (said before: ' + a + ' = ' + b + ')').join('')
          : off.like ? '\n   (the same English as ' + off.like + ')' : '\n   = ' + oneLine(off.offer);
        return (lang.words.has(k) ? line + '\n   (was translated, before the English changed: ' + oneLine(lang.words.get(k)) + ')' : line) + seen;
      }, top, (k) => offers.get(k) || {});
    });
    return 0;
  }

  if (cmd === 'merge') {
    let bad = 0;
    const shownBy = texts ? new Map() : wordPlaces(en);
    const odd = checksOf(code);
    for (const file of o._.slice(1)) {
      const stem = file.replace(/\.[a-zA-Z-]+\.txt$/, '');
      const res = mergeAnswers(lang, read(stem + '.json'), readAnswers(fs.readFileSync(file, 'utf8')), en);
      const absent = o.partial ? [] : res.absent;
      console.log(path.basename(file) + ': ' + res.merged + ' merged, ' + res.refused.length + ' refused, ' + absent.length + ' unanswered');
      for (const r of res.refused) console.log('  line ' + r.line + ' ' + r.key + ': ' + r.why);
      for (const r of res.done) for (const why of doubtsOf(r.en, r.text, odd, (shownBy.get(r.key) || {}).kind)) console.log('  look at line ' + r.line + ' ' + r.key + ': ' + why);
      if (absent.length) console.log('  unanswered: ' + absent.slice(0, 20).join(', ') + (absent.length > 20 ? ' ...' : ''));
      bad += res.refused.length + absent.length;
    }
    if (!o.dry) save();
    return bad ? 1 : 0;
  }

  if (cmd === 'set') {
    const [, key, text] = o._;
    if (!en.has(key)) throw new Error('English has no key ' + key);
    const value = String(text).replace(/\\n/g, '\n');
    const why = problems(en.get(key), value, key);
    if (why.length) { console.error('NOT WRITTEN: ' + why.join('; ')); return 1; }
    lang.words.set(key, value);
    lang.made.set(key, fingerprint(en.get(key)));
    save();
    console.log(key + ' is now ' + JSON.stringify(value));
    return 0;
  }

  if (cmd === 'terms') {
    for (const r of termReport(en, lang, read(path.join(NOTES, code + '-terms.json')))) {
      console.log(r.name + ' (' + r.words.join(', ') + '): ' + r.lines.length + ' of ' + r.uses + ' lines use another word');
      if (o.list) for (const k of r.lines) console.log('    ' + k + ' | ' + oneLine(en.get(k)) + '\n      = ' + oneLine(lang.words.get(k)));
    }
    return 0;
  }

  if (cmd === 'doubts') {
    const shownBy = texts ? new Map() : wordPlaces(en);
    const odd = checksOf(code);
    const count = new Map();
    for (const [k, text] of lang.words) {
      if (state(k, en, lang) !== 'current') continue;
      for (const why of doubtsOf(en.get(k), text, odd, (shownBy.get(k) || {}).kind)) {
        const what = why.split(':')[0];
        count.set(what, (count.get(what) || 0) + 1);
        if (o.list) console.log(k + ': ' + why + '\n    ' + oneLine(en.get(k)) + '\n  = ' + oneLine(text));
      }
    }
    for (const [what, n] of count) console.log(n + ' ' + what);
    if (!count.size) console.log('nothing odd');
    return 0;
  }

  if (cmd === 'labels') {
    const rows = labelReport(en, lang);
    for (const r of rows) console.log(r.key + ': "' + r.label + '" is ' + r.zh.join(' or ') + '\n    ' + oneLine(en.get(r.key)) + '\n  = ' + oneLine(lang.words.get(r.key)));
    console.log(rows.length + ' line(s) name a control by another name than its own');
    return 0;
  }
  throw new Error('unknown command ' + cmd);
}

if (require.main === module) {
  try { process.exitCode = main(); } catch (e) { console.error(e.message); process.exitCode = 2; }
}
module.exports = { areasOf, areaLine, placeWords, followMoves, sameEnglish, textsEnglish, textsLoad, textsSave, docSections, flatten, load, serialize, problems, state, checkLanguage, statusOf, split, readAnswers, mergeAnswers, termReport, labelReport, inside, codes, carefulKeys, starter, pairsOf, DIR };
