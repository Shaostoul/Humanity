// Finding words in every writing system on the website (2026-12-08, gap C12 of
// docs/design/mobile-pilot.md): web/shared/text-find.js against the SAME cases as the desktop and
// phone app's crates/humanity-core/src/text_find.rs (tests/fixtures/text-find-cases.json), so the
// two apps find the same words in the same messages.
//  1. Every shared case: case, accents ignored and kept, Thai, Chinese, Japanese, Korean, Arabic,
//     Hebrew, Hindi, Greek, Vietnamese, emoji; a match never splits a letter from its marks.
//  2. A snippet cuts on characters, keeps the marks on the found words, and is one line.
//  3. The accent marks dropped are the same blocks as the app's (the list in text_find.rs is read
//     and compared, so a block added to one and not the other fails here).
//
// Run: node --test scripts/tests/text-find-web.test.js   (in `just rig-tests`)
//
// Red first, 2026-12-08: with the letter-edge check taken out of `places` (`if (true || ...)`), case
// "Thai: a match never cuts a letter from its tone mark" failed (found ["ไม่"]), and so did "an emoji
// joined to another is not found alone" (found ["👩‍💻"]). Test 2 failed with the snippet's line
// breaks kept, and test 3 with one block (U+1DC0 to U+1DFF) dropped from `isAccentMark`.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const TF = require(path.join(ROOT, 'web', 'shared', 'text-find.js'));
const cases = JSON.parse(fs.readFileSync(path.join(ROOT, 'tests', 'fixtures', 'text-find-cases.json'), 'utf8')).cases;

function found(q, text, ignore) {
  const query = TF.query(q, ignore);
  const marks = TF.find(query, text);
  return marks ? marks.map(([a, b]) => text.slice(a, b)) : null;
}

test('every shared case matches as the app does', () => {
  assert.ok(cases.length >= 30, 'the shared cases are all there');
  const wrong = [];
  for (const c of cases) {
    const got = found(c.query, c.text, c.ignore_accents);
    if (JSON.stringify(got) !== JSON.stringify(c.found)) {
      wrong.push(`${c.why}: ${JSON.stringify(c.query)} in ${JSON.stringify(c.text)} (accents ignored: ${c.ignore_accents}) found ${JSON.stringify(got)}, wanted ${JSON.stringify(c.found)}`);
    }
  }
  assert.deepStrictEqual(wrong, [], wrong.length + ' case(s) wrong');
});

test('a snippet cuts on characters, keeps the marks on the words, and is one line', () => {
  const text = 'ก'.repeat(80) + 'ภาษาไทย' + 'ข'.repeat(80);
  const marks = TF.find(TF.query('ภาษา', true), text);
  const s = TF.snippet(text, marks, 10, 40);
  assert.ok(s.text.startsWith('…') && s.text.endsWith('…'), 'cut at both ends');
  assert.strictEqual(s.marks.length, 1);
  assert.strictEqual(s.text.slice(s.marks[0][0], s.marks[0][1]), 'ภาษา');
  const t = 'first line\nthe well';
  const s2 = TF.snippet(t, TF.find(TF.query('well', true), t), 30, 100);
  assert.strictEqual(s2.text, 'first line the well');
  assert.strictEqual(s2.text.slice(s2.marks[0][0], s2.marks[0][1]), 'well');
  // An emoji (two UTF-16 units) is never cut in half.
  const e = '😀'.repeat(50) + ' well';
  const s3 = TF.snippet(e, TF.find(TF.query('well', true), e), 5, 10);
  assert.ok(!/[\uD800-\uDBFF](?![\uDC00-\uDFFF])/.test(s3.text), 'no lone half of an emoji');
});

test('the accent marks dropped are the same blocks as the app', () => {
  const rs = fs.readFileSync(path.join(ROOT, 'crates', 'humanity-core', 'src', 'text_find.rs'), 'utf8');
  const fn = rs.slice(rs.indexOf('fn is_accent_mark'), rs.indexOf('fn unstroked'));
  const blocks = [...fn.matchAll(/0x([0-9A-F]{4})(?:\.\.=0x([0-9A-F]{4}))?/g)].map((m) => [parseInt(m[1], 16), parseInt(m[2] || m[1], 16)]);
  assert.ok(blocks.length >= 10, 'the app\'s blocks were read');
  // Every mark in the app's blocks is dropped here, and the marks just outside them are not.
  for (const [lo, hi] of blocks) {
    for (let u = lo; u <= hi; u++) {
      const c = String.fromCodePoint(u);
      if (/^\p{M}$/u.test(c)) assert.ok(TF.isAccentMark(c), 'U+' + u.toString(16) + ' is dropped on both');
    }
  }
  for (const u of [0x0E48, 0x093F, 0x3099, 0x0E31]) {
    assert.ok(!TF.isAccentMark(String.fromCodePoint(u)), 'U+' + u.toString(16) + ' (Thai, Hindi, Japanese) is never dropped');
  }
});
