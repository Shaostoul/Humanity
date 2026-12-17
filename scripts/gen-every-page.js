#!/usr/bin/env node
/**
 * gen-every-page.js: the page list in docs/user/every-page.md, from data/gui/navigation.json and the
 * words in data/i18n/en.json (2026-12-16).
 *
 * The page list is the user's map of the app: every page, what it is for, and whether it is on the
 * desktop app, the website or both. navigation.json is the one menu both apps draw, and en.json
 * holds each page's name and hint, so a hand-kept list would drift the day a page is added,
 * renamed or moved. This script writes the list between the BEGIN and END GENERATED lines of the
 * doc; the prose around it is written by hand and kept as it is. Never edit the block by hand:
 * edit the data file (or a word in en.json) and run this.
 *
 * What it writes, per category in the menu's own order: the category's page, then its other pages,
 * each with its words, where it is (desktop, website, both) and its website address. Pages the menu
 * design names but has not built (`new`) go in a "Planned" line under their category, so a reader
 * never looks for a page that is not there; a `new` page the website already has is listed as
 * website only, its desktop page planned. The `outside` entries that have words of their own
 * (the title screen, the servers you run, the Menu page) close the list.
 *
 * Usage:
 *   node scripts/gen-every-page.js           # rewrite the block in docs/user/every-page.md
 *   node scripts/gen-every-page.js --check   # exit 1 when it is out of date (preflight and CI)
 */
'use strict';

const fs = require('fs');
const path = require('path');

const ROOT = path.resolve(__dirname, '..');
const NAV_PATH = path.join(ROOT, 'data', 'gui', 'navigation.json');
const EN_PATH = path.join(ROOT, 'data', 'i18n', 'en.json');
const DOC_PATH = path.join(ROOT, 'docs', 'user', 'every-page.md');

const BEGIN = '<!-- BEGIN GENERATED PAGE LIST: node scripts/gen-every-page.js -->';
const END = '<!-- END GENERATED PAGE LIST -->';

/** en.json's words for a dotted key, or undefined. */
function word(en, key) {
  let v = en;
  for (const part of String(key).split('.')) v = v && typeof v === 'object' ? v[part] : undefined;
  return typeof v === 'string' ? v : undefined;
}

/** The words for a key as plain Markdown: a glossary mark `[[term]]` or `[[term|shown]]` becomes its words. */
function plain(text) {
  return text
    .replace(/\[\[([^\]|]+)\|([^\]]+)\]\]/g, '$2')
    .replace(/\[\[([^\]]+)\]\]/g, '$1')
    .replace(/\|/g, '\\|');
}

function words(en, key, who) {
  const w = word(en, key);
  if (w === undefined) throw new Error(who + ': `' + key + '` is not a key in data/i18n/en.json');
  return plain(w);
}

/** Where a page is: the desktop app, the website, or both. */
function where(entry, isCategory) {
  const desktop = entry.page !== null && entry.page !== undefined && !entry.web_only && !entry.new;
  const web = typeof entry.web === 'string' && !(isCategory && entry.web === '/download');
  if (desktop && web) return 'Desktop and website';
  if (desktop) return 'Desktop only';
  if (web && entry.new) return 'Website only (desktop planned)';
  if (web) return 'Website only';
  return 'Not built yet';
}

function address(entry) {
  return typeof entry.web === 'string' && entry.web !== '/download' ? '`' + entry.web + '`' : '';
}

function render(nav, en) {
  const out = [BEGIN, ''];
  for (const cat of nav.categories) {
    const who = 'category `' + cat.id + '`';
    const name = words(en, cat.label, who);
    out.push('### ' + name, '');
    // A `new` page with a website address is built on the website and planned on the desktop.
    const built = (cat.items || []).filter((i) => !i.new || typeof i.web === 'string');
    const planned = (cat.items || []).filter((i) => i.new && typeof i.web !== 'string');
    out.push('| Page | What it is for | Where | Website address |');
    out.push('|---|---|---|---|');
    out.push('| **' + name + '** (the category\'s own page) | ' + words(en, cat.hint, who) + ' | '
      + where(cat, true) + ' | ' + address(cat) + ' |');
    for (const item of built) {
      const iw = 'item `' + item.id + '`';
      out.push('| ' + words(en, item.label, iw) + ' | ' + words(en, item.hint, iw) + ' | '
        + where(item, false) + ' | ' + address(item) + ' |');
    }
    out.push('');
    if (planned.length) {
      const names = planned.map((i) => words(en, i.label, 'item `' + i.id + '`'));
      out.push('Planned, not built yet: ' + names.join(', ') + '.', '');
    }
  }
  const outside = (nav.outside || []).filter((o) => o.label && o.hint);
  if (outside.length) {
    out.push('### Outside the menu', '');
    out.push('Pages you reach another way than the two rows.', '');
    out.push('| Page | What it is for | Where | Website address |');
    out.push('|---|---|---|---|');
    for (const o of outside) {
      const ow = 'outside `' + o.id + '`';
      out.push('| ' + words(en, o.label, ow) + ' | ' + words(en, o.hint, ow) + ' | '
        + where(o, false) + ' | ' + address(o) + ' |');
    }
    out.push('');
  }
  out.push(END);
  return out.join('\n');
}

function main() {
  const check = process.argv.includes('--check');
  const nav = JSON.parse(fs.readFileSync(NAV_PATH, 'utf8'));
  const en = JSON.parse(fs.readFileSync(EN_PATH, 'utf8'));
  // Compared and built with LF line ends: a Windows checkout (core.autocrlf) holds the doc with CRLF,
  // which is the same text to git, and a write keeps the file's own line ends (2026-12-16).
  const raw = fs.readFileSync(DOC_PATH, 'utf8');
  const crlf = raw.includes('\r\n');
  const doc = raw.replace(/\r\n/g, '\n');
  const a = doc.indexOf(BEGIN);
  const b = doc.indexOf(END);
  if (a < 0 || b < a) {
    console.error('gen-every-page: docs/user/every-page.md lacks the BEGIN and END GENERATED PAGE LIST lines');
    process.exit(1);
  }
  const next = doc.slice(0, a) + render(nav, en) + doc.slice(b + END.length);
  if (check) {
    if (next !== doc) {
      console.error('gen-every-page: docs/user/every-page.md is out of date with data/gui/navigation.json or en.json; run `node scripts/gen-every-page.js`, then `node scripts/build-library.js` (the Library ships a copy)');
      process.exit(1);
    }
    console.log('gen-every-page: docs/user/every-page.md matches the menu');
    return;
  }
  if (next !== doc) fs.writeFileSync(DOC_PATH, crlf ? next.replace(/\n/g, '\r\n') : next);
  console.log('gen-every-page: wrote the page list in docs/user/every-page.md');
}

main();
