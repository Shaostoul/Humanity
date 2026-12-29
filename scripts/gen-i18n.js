#!/usr/bin/env node
/**
 * gen-i18n.js
 *
 * Writes web/shared/i18n-en.js from data/i18n/en.json, so the website has its
 * English words the moment a page loads (web/shared/i18n.js reads
 * window.HOS_I18N_EN) instead of after a fetch. data/i18n/en.json is the one
 * source: the desktop app reads it directly (crates/humanity-core/src/i18n.rs), the website
 * through this generated copy. Never edit i18n-en.js by hand; edit en.json and
 * run this (scripts/tests/i18n-web.test.js fails while the two differ).
 *
 * It also lists the languages there are, each by its own name, read from the
 * language files themselves (data/i18n/<code>.json, `meta.language`), English
 * first: window.HOS_I18N_LANGUAGES, which i18n.languages() hands to the first
 * run's language step and to Settings (2026-12-08). A new language file is
 * offered once this runs again, with no other change; the desktop app reads
 * the same files (`humanity_core::i18n::languages`).
 *
 * And it writes each language's data/i18n/<code>/how_to/index.json: the How-to list the website
 * shows and searches (data/how_to/index.json is itself made from the how-tos), put together from
 * that language's translated how-tos, so it is never translated twice.
 *
 * Usage:
 *   node scripts/gen-i18n.js           # write web/shared/i18n-en.js
 *   node scripts/gen-i18n.js --check   # exit 1 when it is out of date
 */

const fs = require('fs');
const path = require('path');
const { fingerprint } = require('../web/shared/i18n.js');
const { layTable } = require('./lib/data-tables.js');

const ROOT = path.resolve(__dirname, '..');
const I18N_DIR = path.join(ROOT, 'data', 'i18n');
const EN_PATH = path.join(I18N_DIR, 'en.json');
const OUT_PATH = path.join(ROOT, 'web', 'shared', 'i18n-en.js');

/** The longer texts a language has (data/i18n/<code>/...), by their path under data/, so the
 *  website asks only for a translation that is there (web/shared/i18n.js `texts`). */
function textsOf(dir, at = '') {
  if (!fs.existsSync(dir)) return [];
  return fs.readdirSync(dir, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1)).flatMap((e) =>
    e.isDirectory() ? textsOf(path.join(dir, e.name), at + e.name + '/') : [at + e.name]);
}

/** The website's How-to list in one language: each how-to's title and summary, the words its search
 *  reads, and the names of the things they need, from the translations there are. The search words
 *  are the language's own, so they carry no fingerprint and always stand. Null without any. */
function howToIndex(dir, code) {
  const read = (at) => { try { return JSON.parse(fs.readFileSync(at, 'utf8')); } catch (_) { return {}; } };
  const own = (file) => read(path.join(dir, code, file));
  const out = { words: {}, made_from: {} };
  const put = (at, words, made) => { out.words[at] = words; if (made) out.made_from[at] = made; };
  for (const file of textsOf(path.join(dir, code, 'how_to')).filter((f) => f.includes('/'))) {
    const { words, made_from: made } = own('how_to/' + file);
    const at = 'how_tos/' + path.basename(file, '.json') + '/';
    for (const field of ['title', 'summary']) if (words[field]) put(at + field, words[field], made[field]);
    put(at + 'search', Object.keys(words).filter((k) => /^(title|summary|for|steps\/[^/]+\/text|problems\/[^/]+\/(sign|fix))$/.test(k)).map((k) => words[k]).join(' ').toLowerCase());
  }
  if (!Object.keys(out.words).length) return null;
  const laws = own('laws/laws.json');
  for (const [at, words] of Object.entries(laws.words || {})) {
    if (/^jurisdictions\/[^/]+\/(name|level)$/.test(at)) put(at.replace('jurisdictions', 'places'), words, (laws.made_from || {})[at]);
  }
  const names = read(path.join(dir, '..', 'how_to', 'index.json')).names || {};
  const items = own('items.csv.json').words || {};
  const skills = read(path.join(dir, code + '.json')).skills || {};
  const topics = own('curriculum/syllabus.json').words || {};
  const words = {
    items: (_, name) => items['name/' + name],
    skills: (id) => skills[id] && skills[id].name,
    topics: (id) => topics['topics/' + id + '/title'],
  };
  for (const [kind, find] of Object.entries(words)) {
    for (const [id, name] of Object.entries(names[kind] || {})) {
      const said = find(id, name);
      if (said) put('names/' + kind + '/' + id, said, fingerprint(name));
    }
  }
  return out;
}

/** The files the Library's catalog of things reads: its lists of columns, and every file a row of
 *  data/things/categories.csv names. */
function thingsTables(dataDir) {
  const list = path.join(dataDir, 'things', 'categories.csv');
  if (!fs.existsSync(list)) return [];
  const files = new Set(['things/columns.csv']);
  layTable('things/categories.csv', fs.readFileSync(list, 'utf8'), (column, value) => { if (column === 'file') files.add(value); });
  return [...files];
}

/** Every language file's code, own name and short name ("EN"), English first, then by code. */
function languageList(dir) {
  dir = dir || I18N_DIR;
  const out = [];
  for (const file of fs.readdirSync(dir).filter((f) => f.endsWith('.json')).sort()) {
    let meta;
    try { meta = JSON.parse(fs.readFileSync(path.join(dir, file), 'utf8')).meta || {}; } catch (_) { continue; }
    const code = file.slice(0, -'.json'.length);
    const row = { code, name: meta.language || code, short: meta.short || code.toUpperCase() };
    // The game's own tables are the desktop app's, but for those the website names things from
    // (web/shared/i18n.js `table`): its recipe book's six, the homes a server offers, and the lists
    // the Library's catalog of things shows.
    const tables = new Set(['items.csv', 'recipes.csv', 'asteroids/rock.ron', 'printing/printers.ron', 'printing/put_together.ron', 'feedstock/forms.ron', 'machines/catalog.ron', 'homes/starts.ron', ...thingsTables(path.dirname(dir))].map((f) => f + '.json'));
    const texts = textsOf(path.join(dir, code)).filter((f) => !/\.(csv|ron)\.json$/.test(f) || tables.has(f));
    if (texts.length) row.texts = texts;
    out.push(row);
  }
  return out.filter((l) => l.code === 'en').concat(out.filter((l) => l.code !== 'en'));
}

function build(enText, languages) {
  const en = JSON.parse(enText);
  const langs = languages || languageList();
  return (
    '// GENERATED from data/i18n/en.json by scripts/gen-i18n.js. Do not edit by hand:\n' +
    '// edit data/i18n/en.json and run `node scripts/gen-i18n.js`.\n' +
    '// The website\'s English words, here at once so a page can use i18n.t() while it\n' +
    '// builds (web/shared/i18n.js). Load it before i18n.js.\n' +
    'window.HOS_I18N_EN = ' + JSON.stringify(en, null, 2) + ';\n' +
    '// The languages there are, each by its own name, English first (data/i18n/*.json).\n' +
    'window.HOS_I18N_LANGUAGES = ' + JSON.stringify(langs) + ';\n'
  );
}

function main() {
  // Written, never checked: an index behind its how-tos shows those lines in English until this runs again.
  if (!process.argv.includes('--check')) {
    for (const code of fs.readdirSync(I18N_DIR).filter((f) => /^[\w-]+\.json$/.test(f)).map((f) => f.slice(0, -5))) {
      const index = howToIndex(I18N_DIR, code);
      if (index) fs.writeFileSync(path.join(I18N_DIR, code, 'how_to', 'index.json'), JSON.stringify(index, null, 2) + '\n');
    }
  }
  const want = build(fs.readFileSync(EN_PATH, 'utf8'));
  if (process.argv.includes('--check')) {
    const have = fs.existsSync(OUT_PATH) ? fs.readFileSync(OUT_PATH, 'utf8').replace(/\r\n/g, '\n') : '';
    if (have !== want) {
      console.error('web/shared/i18n-en.js is out of date: run node scripts/gen-i18n.js');
      process.exit(1);
    }
    console.log('web/shared/i18n-en.js is current');
    return;
  }
  fs.writeFileSync(OUT_PATH, want);
  console.log('wrote ' + path.relative(ROOT, OUT_PATH));
}

if (require.main === module) main();
module.exports = { build, languageList, howToIndex, textsOf, thingsTables, EN_PATH, OUT_PATH };
