// How old one must be to join is one sentence under one key, rules.age_line, at every way in and among the rules (GitHub #285,
// 2027-01-01: the new welcome window said nothing, the chat's old entry form said 18, the privacy notice 13).
//
// Run: node --test scripts/tests/age-line-web.test.js
//
//  1. Both ways in on the website, the app's name step and the Rules page show that key, and nobody writes an age of their own.
//  2. The privacy notice and the page for families name the same number.
//
// Seen red 2027-01-01: 1 with the welcome window, and with the entry form, as they were ("web/pages/start.html",
// "web/chat/index.html"); 2 while the line said 18 and the notice 13.
'use strict';
const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');
const read = (f) => fs.readFileSync(path.join(__dirname, '..', '..', f), 'utf8');
const LINE = JSON.parse(read('data/i18n/en.json')).rules.age_line;

test('1. every way in says it, from the one key', () => {
  for (const f of ['web/pages/start.html', 'web/chat/index.html', 'web/pages/rules.html']) assert.ok(read(f).includes('data-i18n="rules.age_line">' + LINE + '<'), f);
  assert.ok(read('src/gui/pages/title.rs').includes('t("rules.age_line")'), "the app's name step");
  assert.ok(JSON.parse(read('data/rules/page.json')).blocks.some((b) => JSON.stringify(b.p || '').includes('rules.age_line')), 'the Rules page of both apps');
  for (const f of ['web/pages/start.html', 'web/chat/index.html']) {
    assert.ok(!/\b\d{2} (years|or older)/.test(read(f).split(LINE).join('')), f + ' has no age of its own');
  }
});

test('2. the privacy notice and the page for families name the same number', () => {
  const age = (LINE.match(/\b(\d{2})\b/) || [])[1];
  assert.ok(age, 'the line names a number');
  for (const f of ['docs/outreach/privacy_policy.md', 'docs/outreach/for_families.md']) {
    assert.deepStrictEqual([...read(f).matchAll(/not meant for\s+(?:children|anyone|people)\s+under\s+(\d{2})/g)].map((m) => m[1]), [age], f);
  }
});
