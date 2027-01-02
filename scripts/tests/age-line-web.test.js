// How old one must be to join is one number, data/rules/age.json, and one sentence, rules.age_line (GitHub #285, 2027-01-02:
// the welcome window said nothing, the chat's old entry form said 18, the privacy notice 13).
//
// Run: node --test scripts/tests/age-line-web.test.js
//
//  1. Every way in on the website, and the Rules page, show that sentence with that number, and so do the scripts that ask;
//     no page, script or word has a number of its own. (What the app shows: src/gui/age_tests.rs.)
//  2. What is written by hand names the same number: the privacy notice, the page for families, the first guide, and the
//     application as a digital public good, with their copies in the Library.
//
// The question before the line for the shared world: world-line-web.test.js. That joining is the yes:
// newcomer-way-back-web.test.js, test 4.
//
// Seen red 2027-01-02: 1 with the number in the file changed to 16 ("run node scripts/gen-rules-html.js"), and with the
// sentence taken from the welcome window ("no longer says how old one must be"); 2 with the privacy notice as it was ("privacy_policy.md says how old one must be").
'use strict';
const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const { spawnSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const read = (f) => fs.readFileSync(path.join(ROOT, f), 'utf8');
const AGE = String(JSON.parse(read('data/rules/age.json')).to_join);

test('1. every way in says it, with the one number', () => {
  const made = spawnSync(process.execPath, [path.join(ROOT, 'scripts', 'gen-rules-html.js'), '--check'], { encoding: 'utf8' });
  assert.equal(made.status, 0, made.stderr);
  const en = JSON.parse(read('data/i18n/en.json'));
  const line = en.rules.age_line.replace('{{age}}', AGE);
  for (const f of ['web/pages/start.html', 'web/chat/index.html', 'web/pages/rules.html']) assert.ok(read(f).includes('>' + line + '<'), f);
  assert.ok(read('web/pages/start.html').indexOf(line) < read('web/pages/start.html').indexOf('id="fd-welcome-join"'), 'it stands above the button');
  // Words with an age of their own, in any language that has them.
  const own = /\b(?:1[2-9]|2[01]) (?:years )?(?:or|and) (?:older|over)\b|\bunder (?:1[2-9]|2[01])\b(?! (?:%|[a-z]{1,3}\b))/;
  const walk = (at, v) => {
    if (typeof v === 'string') assert.ok(!own.test(v), 'data/i18n/en.json ' + at + ': ' + v);
    else for (const [k, one] of Object.entries(v)) walk(at ? at + '.' + k : k, one);
  };
  for (const part of ['rules', 'line', 'chat', 'front_door', 'onboarding', 'settings', 'visitors', 'game']) walk(part, en[part]);
});

test('2. what is written by hand names the same number', () => {
  const says = (f, pattern, times) => {
    const found = [...read(f).replace(/\s+/g, ' ').matchAll(pattern)].map((m) => m[1]);
    assert.ok(found.length >= times, f + ' says how old one must be');
    for (const age of found) assert.equal(age, AGE, f);
  };
  const line = /(\d+) or older/g;
  for (const [f, times] of [['docs/outreach/privacy_policy.md', 1], ['docs/outreach/for_families.md', 1], ['docs/outreach/dpg-application.md', 2], ['docs/user/getting-started.md', 1]]) {
    says(f, line, times);
    // ("18 U.S.C." is a law's title.)
    assert.ok(!/under (?:13|16|18)\b(?! U\.S\.C)/.test(read(f)), f + ' names an age another way');
  }
});
