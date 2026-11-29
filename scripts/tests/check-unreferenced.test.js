// The KISS ratchet (scripts/check-unreferenced.js): a pub item whose name appears only at its own
// definition is found, a name used anywhere (another file, a string, a script) is not, and only a
// found item missing from the keep list fails. Run: node --test scripts/tests/
const test = require('node:test');
const assert = require('node:assert');
const { unreferenced, judge } = require('../check-unreferenced.js');

const tree = [
  { rel: 'crates/humanity-x/src/a.rs', text: 'pub fn lonely() {}\npub struct Used;\npub(crate) const ALSO_LONELY: u8 = 1;\n    pub fn indented_lonely(&self) {}\n' },
  { rel: 'src/b.rs', text: 'fn f() { let _ = Used; }\npub fn named_in_js() {}\npub extern "C" fn Java_org_x_App_go() {}\n' },
  { rel: 'web/app.js', text: 'call("named_in_js");\n' },
  // A test or a script naming an item counts as a use; a definition outside src/ and crates/*/src/
  // is never judged.
  { rel: 'tests/t.rs', text: 'pub fn only_in_tests_dir() {}\n' },
];

test('an item named only at its definition is found; one named anywhere else is not', () => {
  const keys = unreferenced(tree).map(f => f.key).sort();
  assert.deepStrictEqual(keys, [
    'crates/humanity-x/src/a.rs::ALSO_LONELY',
    'crates/humanity-x/src/a.rs::indented_lonely',
    'crates/humanity-x/src/a.rs::lonely',
  ]);
});

test('the line and kind are reported for the failure message', () => {
  const f = unreferenced(tree).find(x => x.name === 'indented_lonely');
  assert.strictEqual(f.line, 4);
  assert.strictEqual(f.kind, 'fn');
});

test('a found item not on the keep list fails; a kept one that is used again is only reported', () => {
  const r = judge(['a.rs::x', 'a.rs::y'], { 'a.rs::x': 'kept: dev tool', 'b.rs::gone': 'kept', _comment: 'ignored' });
  assert.deepStrictEqual(r.fresh, ['a.rs::y']);
  assert.deepStrictEqual(r.stale, ['b.rs::gone']);
});

test('everything kept, nothing to say', () => {
  assert.deepStrictEqual(judge(['a.rs::x'], { 'a.rs::x': 'why' }), { fresh: [], stale: [] });
});
