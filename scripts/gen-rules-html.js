#!/usr/bin/env node
// Writes the body of the website's Rules page (web/pages/rules.html, between its rules:begin and
// rules:end marks) from data/rules/page.json and the words of data/i18n/en.json (2026-12-17).
//
// WHY GENERATED: the desktop's Rules page (src/gui/pages/rules.rs) draws data/rules/page.json, and
// the website's page must say exactly the same, in the same order. The website's page stays plain
// HTML rather than drawn by a script, because a rules page must read with JavaScript off, by a search
// engine, and by a person who is banned (rules.gap_ban: "That is why this page exists at a public
// address you can reach while banned"). So one file is the page, and this script writes it out as
// HTML: every element carries its key (data-i18n), so the website's word switcher still works, and
// the English in the HTML is en.json's, so a reader without JavaScript reads the same words.
//
// Usage:
//   node scripts/gen-rules-html.js           write web/pages/rules.html
//   node scripts/gen-rules-html.js --check   exit 1 when the page is not what it would write
// scripts/tests/rules-web.test.js runs the check, so a page.json or en.json change without this
// script run fails the web tests (and preflight).
'use strict';

const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..');
const PAGE = path.join(ROOT, 'data', 'rules', 'page.json');
const EN = path.join(ROOT, 'data', 'i18n', 'en.json');
const HTML = path.join(process.env.HOS_WEB_DIR || path.join(ROOT, 'web'), 'pages', 'rules.html');
const BEGIN = '<!-- rules:begin: written by scripts/gen-rules-html.js from data/rules/page.json and data/i18n/en.json; edit those, then run it -->';
const END = '<!-- rules:end -->';

/** en.json's words for `key`, with [[term]] marks shown as their words (the website's i18n.js marks
 *  them again where it runs). Throws on a missing key: the page must not show a key's name. */
function wordsOf(en, key) {
  const v = key.split('.').reduce((o, k) => (o && typeof o === 'object' ? o[k] : undefined), en);
  if (typeof v !== 'string') throw new Error('data/rules/page.json names ' + key + ', which data/i18n/en.json lacks');
  return v.replace(/\[\[([^\]|]+)(?:\|[^\]]+)?\]\]/g, '$1');
}

// Quotes are escaped in words too, as scripts/i18n-web.js writes a key's words into static HTML.
const text = (s) => s.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');
const attr = text;

/** Where a link's `to` goes on the website: a Library page, an app page (its route is its id), or
 *  the https address itself. The desktop reads the same targets (rules.rs `target_of`). */
function hrefOf(to) {
  if (to.startsWith('library:')) return '/library#' + to.slice('library:'.length);
  if (to.startsWith('page:')) return '/' + to.slice('page:'.length);
  if (to.startsWith('https://')) return to;
  throw new Error('data/rules/page.json links ' + to + ', which goes nowhere (library:, page: or https://)');
}

/** A paragraph's parts as HTML: a space between parts, none before one that starts with
 *  punctuation (rules.rs `parts` does the same). */
function parts(en, list) {
  let out = '';
  list.forEach((p, i) => {
    const key = typeof p === 'string' ? p : p.b || p.link;
    const w = wordsOf(en, key);
    if (i > 0 && !/^[,.;:)]/.test(w)) out += ' ';
    if (typeof p === 'string') out += '<span data-i18n="' + key + '">' + text(w) + '</span>';
    else if (p.b) out += '<span class="strong" data-i18n="' + key + '">' + text(w) + '</span>';
    else {
      const href = hrefOf(p.to);
      out += '<a href="' + attr(href) + '"' + (href.startsWith('https://') ? ' target="_blank" rel="noopener"' : '') +
        ' data-i18n="' + key + '"' + (p.hint ? ' data-i18n-tip="' + p.hint + '" data-tip-desc="' + attr(wordsOf(en, p.hint)) + '"' : '') +
        '>' + text(w) + '</a>';
    }
  });
  return out;
}

/** One element holding a paragraph's parts; a single plain part is the element's own words. */
function para(en, tag, cls, list) {
  const c = cls ? ' class="' + cls + '"' : '';
  if (list.length === 1 && typeof list[0] === 'string') {
    return '<' + tag + c + ' data-i18n="' + list[0] + '">' + text(wordsOf(en, list[0])) + '</' + tag + '>';
  }
  return '<' + tag + c + '>' + parts(en, list) + '</' + tag + '>';
}

function blocks(en, list, pad) {
  const lines = [];
  const add = (s) => lines.push(pad + s);
  for (const b of list) {
    if (b.why) add('<!-- ' + b.why.replace(/--/g, '-') + ' -->');
    const id = b.id ? ' id="' + attr(b.id) + '"' : '';
    if (b.h1 || b.h2 || b.h3) {
      const tag = b.h1 ? 'h1' : b.h2 ? 'h2' : 'h3';
      const key = b.h1 || b.h2 || b.h3;
      add('<' + tag + id + ' data-i18n="' + key + '">' + text(wordsOf(en, key)) + '</' + tag + '>');
    } else if (b.p) {
      add(para(en, 'p', b.class, b.p));
    } else if (b.note) {
      add(para(en, 'p', 'updated', b.note));
    } else if (b.rule) {
      add('<div class="rule"' + id + '><h3 data-i18n="' + b.rule[0] + '">' + text(wordsOf(en, b.rule[0])) + '</h3>');
      add('  <p data-i18n="' + b.rule[1] + '">' + text(wordsOf(en, b.rule[1])) + '</p></div>');
    } else if (b.list) {
      add('<ul>');
      for (const item of b.list) add('  ' + para(en, 'li', null, item));
      add('</ul>');
    } else if (b.callout) {
      add('<div class="hos-card callout ' + attr(b.callout) + '">');
      lines.push(...blocks(en, b.blocks, pad + '  '));
      add('</div>');
    } else if (b.powers) {
      // On a phone each power is a card (rules.css under 600 px, as rules.rs powers_table does), so
      // Who and Reversible carry their heading in the cell too, hidden while the table has a head.
      const cell = (key, cls, head) => '<td' + (cls ? ' class="' + cls + '"' : '') + '>' +
        (head ? '<span class="powers-head"><span data-i18n="' + head + '">' + text(wordsOf(en, head)) + '</span>:</span> ' : '') +
        '<span data-i18n="' + key + '">' + text(wordsOf(en, key)) + '</span></td>';
      add('<table class="powers">');
      add('  <thead><tr>' + ['rules.col_action', 'rules.col_who', 'rules.col_does', 'rules.col_undo'].map((k) => '<th data-i18n="' + k + '">' + text(wordsOf(en, k)) + '</th>').join('') + '</tr></thead>');
      add('  <tbody>');
      for (const p of b.powers) {
        add('    <tr>' + cell(p.action, 'powers-action') + cell(p.who, 'powers-who', 'rules.col_who') + cell(p.does) + cell(p.undo, null, 'rules.col_undo') + '</tr>');
      }
      add('  </tbody>');
      add('</table>');
    } else if (b.takedown_log) {
      add('<div id="takedown-log" class="takedown-log" aria-live="polite">');
      add('  <p class="takedown-log-empty" data-i18n="rules.log_loading">' + text(wordsOf(en, 'rules.log_loading')) + '</p>');
      add('</div>');
    } else if (b.notices) {
      add('<p id="server-operator-notices" aria-live="polite"><span data-i18n="rules.notices_loading">' + text(wordsOf(en, 'rules.notices_loading')) + '</span></p>');
    } else {
      throw new Error('data/rules/page.json has a block this script does not know: ' + JSON.stringify(b).slice(0, 80));
    }
  }
  return lines;
}

/** The page's body, between the marks. */
function render(page, en) {
  return [BEGIN, '<main id="page-app" class="hos-page dense column">', ...blocks(en, page.blocks, '  '), '</main>', END].join('\n');
}

/** rules.html with its body written; throws when the marks are missing. */
function rewrite(html, page, en) {
  const crlf = html.includes('\r\n');
  const lf = html.replace(/\r\n/g, '\n');
  const a = lf.indexOf(BEGIN);
  const b = lf.indexOf(END);
  if (a < 0 || b < a) throw new Error(HTML + ' has no rules:begin and rules:end marks');
  const out = lf.slice(0, a) + render(page, en) + lf.slice(b + END.length);
  return crlf ? out.replace(/\n/g, '\r\n') : out;
}

function main() {
  const page = JSON.parse(fs.readFileSync(PAGE, 'utf8'));
  const en = JSON.parse(fs.readFileSync(EN, 'utf8'));
  const html = fs.readFileSync(HTML, 'utf8');
  const next = rewrite(html, page, en);
  if (process.argv.includes('--check')) {
    if (next.replace(/\r\n/g, '\n') !== html.replace(/\r\n/g, '\n')) {
      console.error('web/pages/rules.html is not what data/rules/page.json and en.json make it: run node scripts/gen-rules-html.js');
      process.exit(1);
    }
    console.log('web/pages/rules.html is current');
    return;
  }
  if (next !== html) fs.writeFileSync(HTML, next);
  console.log(next !== html ? 'web/pages/rules.html written' : 'web/pages/rules.html is current');
}

if (require.main === module) main();
module.exports = { render, rewrite, hrefOf, BEGIN, END };
