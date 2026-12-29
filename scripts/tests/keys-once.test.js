// A person's whole key comes over a connection once (web/shared/keys-once.js), held to the same file as the server and the
// desktop app (crates/humanity-protocol/src/keys_once.rs).
'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const { connection } = require('../../web/shared/keys-once.js');
const KEY = { A: 'a0'.repeat(1952), B: 'b0'.repeat(1952) };
const filled = (s) => s.replace(/<([AB])>/g, (_, k) => KEY[k]);

test('the website reads what the server writes', () => {
  const pairs = JSON.parse(fs.readFileSync(path.join(ROOT, 'crates/humanity-protocol/tests/keys_once.json'), 'utf8'));
  const keys = connection();
  assert.ok(pairs.length >= 5);
  for (const [plain, wire] of pairs) assert.ok(keys.whole(filled(wire)) === filled(plain), plain);
});

test('a number that never came with a key is nobody, and a key cannot take the place of another', () => {
  const keys = connection();
  assert.equal(keys.whole('{"from":"\u00010\u0001"}'), null);
  assert.equal(keys.whole(`"\u00010=${KEY.A}\u0001"`), `"${KEY.A}"`);
  assert.equal(keys.whole(`"\u00010=${KEY.B}\u0001"`), null);
  assert.equal(keys.whole('"\u00010\u0001"'), `"${KEY.A}"`);
  assert.equal(connection().whole('"\u00010\u0001"'), null, 'another connection knows none of it');
  const says = JSON.stringify({ content: '\u00010\u0001' });
  assert.equal(keys.whole(says), says, 'what a person writes is never one');
});

test('the chat asks for it and reads with it, a new one for each connection', () => {
  const app = fs.readFileSync(path.join(ROOT, 'web/chat/app.js'), 'utf8');
  assert.match(app, /type: 'identify',[^}]*keys_once: true/);
  assert.match(app, /const keys = HosKeysOnce\.connection\(\);[\s\S]{0,6000}?ws\.onmessage = \(event\) => \{[\s\S]{0,200}?keys\.whole\(event\.data\)/);
  assert.match(fs.readFileSync(path.join(ROOT, 'web/chat/index.html'), 'utf8'), /shared\/keys-once\.js/);
});
