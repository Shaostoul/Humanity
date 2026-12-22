'use strict';
// names.js, the website's twin of crates/humanity-protocol/src/names.rs (docs/design/names.md), on the
// cases both share. Two names looking alike is the server's question alone, so `alike` runs there only.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('fs');
const path = require('path');

const ROOT = path.join(__dirname, '..', '..');
const N = require(path.join(ROOT, 'web/shared/names.js'));
const CASES = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures/names-v1.json'), 'utf8'));
const RUST = fs.readFileSync(path.join(ROOT, 'crates/humanity-protocol/src/names.rs'), 'utf8');

/** Every case at once, so one run shows all that differ. */
function allAs(part, answer) {
  const wrong = CASES[part].map((c) => ({ asked: c.slice(0, -1), want: c[c.length - 1], got: answer(...c) }))
    .filter((r) => JSON.stringify(r.got) !== JSON.stringify(r.want))
    .map((r) => `${JSON.stringify(r.asked)}: ${JSON.stringify(r.got)} and not ${JSON.stringify(r.want)}`);
  assert.deepStrictEqual(wrong, [], part);
}

test('a typed name is tidied as the shared cases say', () => {
  allAs('tidy', (typed) => N.tidy(typed));
  for (const [typed] of CASES.tidy) assert.strictEqual(N.tidy(N.tidy(typed)), N.tidy(typed));
});

test('a name is checked as the shared cases say', () => {
  allAs('check', (name) => N.check(name));
  for (const none of [null, undefined, 7, {}]) assert.strictEqual(N.check(none), 'form');
});

test('the same name in other capitals is the same name', () => allAs('same', (a, b) => N.same(a, b)));

test('a text calls on the people the shared cases say', () => {
  allAs('mentions', (text, people) => {
    const known = new Set(people.map(N.folded));
    const found = N.mentions(text, (n) => known.has(n));
    for (const m of found) assert.strictEqual(text.slice(m.start, m.end), '@' + m.name);
    return found.map((m) => m.name);
  });
});

test('the reserved names and the limits are the ones names.rs holds', () => {
  const list = /pub const RESERVED: &\[&str\] = &\[([^\]]*)\];/.exec(RUST);
  assert.ok(list, 'names.rs lists RESERVED');
  assert.deepStrictEqual(N.RESERVED, [...list[1].matchAll(/"([^"]*)"/g)].map((m) => m[1]));
  for (const limit of ['LETTERS_MAX', 'BYTES_MAX']) {
    assert.ok(RUST.includes(`pub const ${limit}: usize = ${N[limit]};`), limit);
  }
});
