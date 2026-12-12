// One calendar event on the website (docs/design/organisations.md section 8c.2, rung 3a, 2026-12-10).
//
// Run: node --test scripts/tests/calendar-event-web.test.js   (in `just rig-tests`)
//
// web/shared/calendar-event.js is the website's twin of crates/humanity-protocol/src/calendar.rs.
// Both are held to scripts/tests/fixtures/calendar-event-v1.json (calendar_tests.rs holds the
// desktop to it), so this proves the website:
//  1. keeps the fixture's records whole and writes them as its body, byte for byte;
//  2. takes every read case as the desktop does (kept, mended deletion, or refused);
//  3. expands every repeat as written by hand: weekly across both daylight-saving changes, the
//     same occurrences numbered alike from a zone with none, monthly on the 31st, yearly on
//     29 February (2100 skipped), a daily event begun years before, events of several days;
//  4. merges as the desktop does, ending the same in any order (the UTF-8 tie included);
//  5. starts each expansion at the first occurrence that can reach the window and still finds
//     what walking from the first finds;
//  6. has the desktop's limits (read from calendar.rs itself).
// HOS_WEB_DIR points it at another copy of web/ (used to see it red).
//
// Red first, 2026-12-10, each by a deliberate break of a scratch copy of calendar-event.js (through
// HOS_WEB_DIR), the real file untouched:
// - wins() comparing the two JSON texts as JavaScript strings (UTF-16 units): the merge test
//   failed (U+1F600's D83D sorts before U+FF21 there, after it in UTF-8).
// - Repeats stepped in absolute time (the first start plus whole days): the summer-time case put
//   occurrence 1 at 1773075600000, 10:00, where 09:00 (1773072000000) was written.
// - utcOfLocal reading the zone only once: "daily at 05:00 ..." put the morning of the change at
//   1772974800000 (06:00 summer time) where 1772971200000 was written.
// - Monthly and yearly never skipping (the day clamped to the month): n 1 on 2026-02-28, and n 1 on
//   2025-02-28.
// - The daily jump one step late: n 2257 missing, and the jump test failed.
// - The type check on `at` dropped: "a start written as text is refused" kept the record.
// - `color` written before `details`: the body test failed byte for byte.

'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const C = require(path.join(WEB, 'shared', 'calendar-event.js'));
const F = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'calendar-event-v1.json'), 'utf8'));

/** The reader's zone a fixture names: `before` until the first change, each change [from ms, offset]. */
function zone(z) {
  return (ms) => {
    let off = z.before;
    for (const [from, o] of z.changes) if (ms >= from) off = o;
    return off;
  };
}

const show = (o) => {
  const v = { n: o.n, first_day: C.dateString(o.first_day), last_day: C.dateString(o.last_day) };
  if (o.start !== undefined) { v.start = o.start; v.end = o.end; }
  return v;
};

test('the fixture\'s records are kept whole and written as its body, byte for byte', () => {
  for (const r of F.records) assert.deepEqual(C.normalize(r), r, `${r.id} is kept exactly`);
  const kept = F.records.map(C.normalize);
  assert.equal(JSON.stringify({ v: 1, events: kept }), F.body, 'the body');
  for (const r of kept) assert.ok(F.body.includes(C.toJson(r)), `${r.id} is inside the body`);
});

test('each text is read as the fixture says', () => {
  for (const c of F.read) {
    let parsed;
    try { parsed = JSON.parse(c.json); } catch { parsed = null; }
    const got = C.normalize(parsed);
    assert.deepEqual(got, c.record, c.name);
    if (got) assert.equal(C.toJson(got), JSON.stringify(c.record), `${c.name}: written in the desktop's order`);
  }
});

test('each repeat is expanded as the fixture says', () => {
  for (const c of F.expand) {
    const e = C.normalize(c.event);
    assert.ok(e, `${c.name}: the event is kept`);
    const got = C.occurrences(e, C.parseDate(c.from), C.parseDate(c.to), zone(c.zone || F.zone)).map(show);
    assert.deepEqual(got, c.occurrences, c.name);
  }
});

test('each merge goes as the fixture says, and ends the same in any order', () => {
  for (const c of F.merge) assert.equal(C.wins(C.normalize(c.incoming), C.normalize(c.held)), c.wins, c.name);
  const versions = F.merge.flatMap((c) => [c.held, c.incoming]).map(C.normalize);
  const merged = (order) => order.reduce((held, v) => (!held || C.wins(v, held) ? v : held), null);
  const forward = merged(versions);
  assert.deepEqual(merged([...versions].reverse()), forward, 'backwards');
  assert.deepEqual(merged([...versions.slice(5), ...versions.slice(0, 5)]), forward, 'rotated');
});

test('the jump finds what walking from the first finds', () => {
  const z = zone(F.zone);
  const start = C.parseDate('2019-06-01');
  for (const c of F.expand) {
    const e = C.normalize(c.event);
    for (let from = C.parseDate('2024-01-01'); from < C.parseDate('2028-01-01'); from += 23) {
      for (const len of [0, 6, 41]) {
        const walked = C.occurrences(e, start, from + len, z).filter((o) => o.last_day >= from);
        assert.deepEqual(C.occurrences(e, from, from + len, z), walked, `${c.name} from ${C.dateString(from)}`);
      }
    }
  }
});

test('dates go to day numbers and back, as the desktop counts them', () => {
  assert.equal(C.parseDate('1970-01-01'), 0);
  assert.equal(C.parseDate('2026-12-10'), 20797);
  assert.equal(C.parseDate('1900-02-29'), null);
  assert.equal(C.parseDate('2026-13-01'), null);
  for (let day = -800000; day < 2000000; day += 997) {
    const [y, m, d] = C.civilFromDays(day);
    assert.equal(C.daysFromCivil(y, m, d), day);
    if (y >= 0 && y <= 9999) assert.equal(C.parseDate(C.dateString(day)), day);
  }
  // And the browser's own calendar agrees.
  assert.equal(C.dateString(Date.parse('2026-03-08T10:00:00Z') / C.DAY_MS | 0), '2026-03-08');
});

test('the limits are the desktop\'s', () => {
  const rs = fs.readFileSync(path.join(ROOT, 'crates', 'humanity-protocol', 'src', 'calendar.rs'), 'utf8');
  const num = (name) => Number(rs.match(new RegExp(`pub const ${name}: \\w+ = ([0-9_]+);`))[1].replace(/_/g, ''));
  assert.equal(C.TITLE_MAX, num('TITLE_MAX'));
  assert.equal(C.PLACE_MAX, num('PLACE_MAX'));
  assert.equal(C.DETAILS_MAX, num('DETAILS_MAX'));
  assert.equal(C.REMIND_MAX, num('REMIND_MAX'));
  assert.equal(C.TIME_MAX, num('TIME_MAX'));
  assert.equal(C.DAY_MS, num('DAY_MS'));
  assert.ok(rs.includes('const STEPS_MAX: u32 = 100_000;'), 'the same guard on steps');
});
