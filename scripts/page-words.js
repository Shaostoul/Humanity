#!/usr/bin/env node
/**
 * THE WORDS OF ONE PAGE (docs/design/words-i18n.md section 13; 2027-01-02). data/i18n/en.json holds every word of the app and the website,
 * 27,000 of them, and a page needs a few hundred. This writes, for each page of the website, a list of its own:
 *
 *   shared/words/en/<page>.js      the page's English, which its <script> tag loads (window.HOS_I18N_EN)
 *   shared/words/<code>/<page>.json  the same words in that language, which web/shared/i18n.js reads for somebody who chose it
 *
 * WHICH WORDS. Read from the page's own source: its HTML, every script it names, every script those name (one that is loaded only when
 * somebody opens something is named too), and the data files they read (a menu's rows carry the key of their label). In all of these:
 *   'donate.title'        a key: that word; `.one` and `.other` come with a counted one
 *   'books.kind_' + id    the beginning of keys: every word that begins so, and the list says that it has all of them (`all`)
 *   'tour.steps.food'     a group of two names or more: every word in it
 *   key + '_hint'         an ending: with every key the page names, where there is such a word
 *   /^coin_facts\./       a pattern a key from the server has to fit: every word that begins so
 *
 * A WORD THAT IS MISSING HERE IS NOT MISSING ON THE PAGE: i18n.js then reads the whole list once (web/shared/i18n-en.js) and the word is
 * there, a moment later. scripts/tests/page-words-web.test.js opens every page and fails when that happens, and so does every other test
 * that opens a page (scripts/phone-web.js). The mend is to write the key, or its beginning, where the page asks for it.
 *
 * Nothing of this is in the repository: .github/workflows/deploy.yml makes the lists for the live servers, and the test servers make the
 * one that is asked for. Where there is none (a folder opened by hand), the page reads the whole list, as above.
 *
 *   node scripts/page-words.js --out <folder>   every list, in <folder>/<code>/
 *   node scripts/page-words.js --sizes          what each page's list weighs
 *   node scripts/page-words.js --why <page>     its beginnings and groups, the largest first
 */
'use strict';
const fs = require('node:fs'), path = require('node:path'), zlib = require('node:zlib');
const { languageList } = require('./gen-i18n.js');
const { current } = require('../web/shared/i18n.js');

const ROOT = path.resolve(__dirname, '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const I18N = path.join(ROOT, 'data', 'i18n');

/** Every page: its name here, and its file. The chat is `chat`, a page of pages/ goes by its own name. */
function pages(web = WEB) {
  const out = {};
  for (const dir of ['pages', 'chat', 'home']) {
    const at = path.join(web, dir);
    for (const f of fs.existsSync(at) ? fs.readdirSync(at).filter((f) => f.endsWith('.html')) : []) {
      const name = f.slice(0, -5);
      out[dir === 'pages' ? name : name === 'index' ? dir : dir + '-' + name] = path.join(at, f);
    }
  }
  return out;
}

/** What one reading of the repository knows: the English words, and what each file asks for. */
class Words {
  constructor(web = WEB) {
    this.web = web;
    this.en = JSON.parse(fs.readFileSync(path.join(I18N, 'en.json'), 'utf8'));
    this.keys = new Set();
    this.groups = new Set();
    const walk = (at, of) => {
      for (const [k, v] of Object.entries(of)) {
        if (typeof v === 'string') this.keys.add(at + k);
        else if (v && typeof v === 'object') { this.groups.add(at + k); walk(at + k + '.', v); }
      }
    };
    walk('', this.en);
    this.sorted = [...this.keys].sort();
    this.files = new Map();
    this.begun = new Map();
  }

  /** Every key that begins so. */
  beginning(so) {
    if (!this.begun.has(so)) this.begun.set(so, this.sorted.filter((k) => k.startsWith(so)));
    return this.begun.get(so);
  }

  /** What one file names: keys, beginnings of keys, and other files. */
  read(file) {
    if (this.files.has(file)) return this.files.get(file);
    const out = { keys: new Set(), begins: new Set(), ends: new Set(), files: new Set() };
    this.files.set(file, out);
    const text = fs.existsSync(file) ? fs.readFileSync(file, 'utf8') : '';
    for (const m of text.matchAll(/(["'`])?([a-z]\w*\.(?:[\w-]+\.)*[\w-]*)(?=(["'`]|\$\{)?)/g)) {
      const name = m[2];
      if (this.keys.has(name)) out.keys.add(name);
      else if (!m[1] || !m[3]) continue; // the end of a sentence ("your own files.") is no beginning of keys
      else if (this.groups.has(name)) out.begins.add(name + '.');
      else if (/[._]$/.test(name) && this.beginning(name).length) out.begins.add(name);
      else if (this.beginning(name + '_').length) out.begins.add(name + '_');
    }
    for (const m of text.matchAll(/["'`}]([._][a-z][a-z0-9_]*)["'`]/g)) out.ends.add(m[1]);
    for (const m of text.matchAll(/\/\^((?:[a-z]\w*\\\.)+)/g)) { const so = m[1].replace(/\\/g, ''); if (this.beginning(so).length) out.begins.add(so); }
    if (!file.endsWith('.json')) {
      // A script or a data file by its address, quoted or not (src=/shared/shell.js); a neighbour ('./x.js'); a data file by its place in
      // data/ ('gui/workshop.json', or "data/game_example.json" in the line that says what fills the page).
      const add = (to) => { if (!NEVER.test(to.replace(/\\/g, '/')) && fs.existsSync(to) && fs.statSync(to).isFile()) out.files.add(to); };
      for (const m of text.matchAll(/["'`=](\/?[\w./-]+\.(?:js|json))(?=["'`?\s>])/g)) {
        if (m[1].startsWith('/data/')) add(path.join(ROOT, m[1]));
        else if (m[1].startsWith('/')) add(path.join(this.web, m[1]));
        else if (/^\.\.?\//.test(m[1])) add(path.join(path.dirname(file), m[1]));
        else if (m[1].endsWith('.json')) add(path.join(ROOT, 'data', m[1]));
      }
      for (const m of text.matchAll(/\bdata\/([\w./-]+\.json)\b/g)) add(path.join(ROOT, 'data', m[1]));
      // A folder of the website's own, one file of it opened by its name ('/shared/sheets/' + id + '.json').
      for (const m of text.matchAll(/["'`](\/shared\/[\w/-]+\/)["'`$]/g)) {
        const dir = path.join(this.web, m[1]);
        if (fs.existsSync(dir)) for (const f of fs.readdirSync(dir).filter((n) => n.endsWith('.json'))) add(path.join(dir, f));
      }
    }
    return out;
  }

  /** The words of a page: `{ keys, begins }`, and every file they came from. */
  of(file) {
    const seen = new Set(), ahead = [file], keys = new Set(), begins = new Set(), ends = new Set(['.one', '.other']);
    while (ahead.length) {
      const at = ahead.pop();
      if (seen.has(at)) continue;
      seen.add(at);
      const said = this.read(at);
      for (const k of said.keys) keys.add(k);
      for (const e of said.ends) ends.add(e);
      for (const b of said.begins) { begins.add(b); for (const k of this.beginning(b)) keys.add(k); }
      ahead.push(...said.files);
    }
    for (const k of [...keys]) for (const e of ends) if (this.keys.has(k + e)) keys.add(k + e);
    return { keys, begins, files: seen };
  }

  /** `words` cut down to `keys`, in the shape of the file. */
  only(keys, words) {
    const out = {};
    for (const key of [...keys].sort()) {
      const names = key.split('.'), last = names.pop();
      let from = words, at = out;
      for (const n of names) from = from && typeof from === 'object' ? from[n] : undefined;
      if (!from || typeof from[last] !== 'string') continue;
      for (const n of names) at = at[n] = at[n] || {};
      at[last] = from[last];
    }
    return out;
  }
}
/** The words themselves, and the long texts that no page shows whole. */
const NEVER = /\/shared\/i18n-en\.js$|\/data\/i18n\/|\/data\/library\/|\/data\/glossary\.json$/;

/** A page's English, as the script its tag loads. */
function english(words, page, file) {
  const said = words.of(file);
  for (const k of words.beginning('meta.')) said.keys.add(k);
  return `window.HOS_I18N_PAGE = ${JSON.stringify({ name: page, all: [...said.begins].sort() })};\n` +
    `window.HOS_I18N_EN = ${JSON.stringify(words.only(said.keys, words.en))};\n` +
    `window.HOS_I18N_LANGUAGES = ${JSON.stringify(words.languages = words.languages || languageList())};\n`;
}

/** The same words in another language: what still says what the English says, and nothing else of it. */
function translated(words, file, language) {
  const keys = words.of(file).keys;
  for (const k of words.beginning('meta.')) keys.add(k);
  const own = { ...(language.meta || {}) };
  return JSON.stringify({ ...words.only(keys, language), meta: own }) + '\n';
}

function language(words, code) {
  const data = JSON.parse(fs.readFileSync(path.join(I18N, code + '.json'), 'utf8'));
  return current(data, words.en);
}

/** What a server answers at `/shared/words/...`, or null. The repository is read anew for each page that is opened. */
function answer(at, web = WEB) {
  const m = /^\/shared\/words\/([\w-]+)\/([\w-]+)\.(js|json)$/.exec(at);
  const file = m && pages(web)[m[2]];
  if (!file || (m[3] === 'js') !== (m[1] === 'en') || !fs.existsSync(path.join(I18N, m[1] + '.json'))) return null;
  const words = new Words(web);
  return m[1] === 'en' ? english(words, m[2], file) : translated(words, file, language(words, m[1]));
}

function write(out) {
  const words = new Words(), all = Object.entries(pages());
  let n = 0;
  const put = (code, name, text) => { fs.mkdirSync(path.join(out, code), { recursive: true }); fs.writeFileSync(path.join(out, code, name), text); n++; };
  for (const [page, file] of all) put('en', page + '.js', english(words, page, file));
  for (const { code } of languageList().filter((l) => l.code !== 'en')) {
    const own = language(words, code);
    for (const [page, file] of all) put(code, page + '.json', translated(words, file, own));
  }
  return n;
}

function main(argv) {
  const at = (name) => { const i = argv.indexOf(name); return i < 0 ? null : argv[i + 1]; };
  if (at('--out')) { console.log(`page-words: wrote ${write(path.resolve(at('--out')))} lists to ${at('--out')}`); return; }
  const words = new Words(), all = pages();
  if (at('--why')) {
    const said = words.of(all[at('--why')]);
    console.log(`${said.keys.size} words from ${said.files.size} files`);
    const weigh = (list) => list.reduce((n, k) => n + k.length + 8, 0);
    for (const b of [...said.begins].sort((x, y) => weigh(words.beginning(y)) - weigh(words.beginning(x))).slice(0, 25)) {
      const who = [...said.files].filter((f) => words.read(f).begins.has(b)).map((f) => path.relative(ROOT, f).replace(/\\/g, '/'));
      console.log(`${String(words.beginning(b).length).padStart(5)}  ${b}  (${who.slice(0, 3).join(', ')})`);
    }
    return;
  }
  for (const [page, file] of Object.entries(all)) {
    const text = english(words, page, file);
    console.log(`${page.padEnd(20)} ${String(words.of(file).keys.size).padStart(5)} words  ${String(Math.round(text.length / 1024)).padStart(4)} KB, ${String(Math.round(zlib.gzipSync(text).length / 1024)).padStart(3)} KB packed`);
  }
}
if (require.main === module) main(process.argv.slice(2));
module.exports = { Words, pages, answer, write, english, translated };
