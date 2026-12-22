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
 * Usage:
 *   node scripts/gen-i18n.js           # write web/shared/i18n-en.js
 *   node scripts/gen-i18n.js --check   # exit 1 when it is out of date
 */

const fs = require('fs');
const path = require('path');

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

/** Every language file's code and own name, English first, then by code. */
function languageList(dir) {
  dir = dir || I18N_DIR;
  const out = [];
  for (const file of fs.readdirSync(dir).filter((f) => f.endsWith('.json')).sort()) {
    let meta;
    try { meta = JSON.parse(fs.readFileSync(path.join(dir, file), 'utf8')).meta || {}; } catch (_) { continue; }
    const code = file.slice(0, -'.json'.length);
    const row = { code, name: meta.language || code };
    // The game's own tables (items.csv.json) are the desktop app's: the website reads none of them.
    const texts = textsOf(path.join(dir, code)).filter((f) => !/\.(csv|ron)\.json$/.test(f));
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
module.exports = { build, languageList, textsOf, EN_PATH, OUT_PATH };
