// Reminders for the Calendar's events on the website (web/shared/calendar-remind.js), held to the
// fixture the desktop app's twin (crates/humanity-protocol/src/calendar_remind.rs, its
// calendar_remind_tests.rs) is held to: scripts/tests/fixtures/calendar-remind-v1.json. So both apps
// ring the same occurrences at the same moments and read the same lists the same way.
// Run: node --test scripts/tests/calendar-remind-web.test.js
//
// Red first, 2026-12-14, by deliberate breaks of calendar-remind.js, run, then put back:
// - isDue ending at the start for a reminder at the start too (`now < start`): "at the start: due
//   from the start for five minutes" found [] where [[0, 1797703200000]] was written.
// - readList keeping the good items around a bad one (`continue` for `return []`): "one with a key
//   missing refuses the list" found the first item.
// - setChoice adding without taking the old choice out: "one kept for the event" found [2, null].
// - clock leaving the reader's offset out: '18:00' where '10:00' was written.
// - startOf taking an all-day event's midnight in UTC (`o.first_day * DAY_MS`): "an all-day event
//   starts at local midnight (08:00 UTC)" found [] where [[0, 1797667200000]] was written.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const R = require(path.join(WEB, 'shared', 'calendar-remind.js'));
const F = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'calendar-remind-v1.json'), 'utf8'));

/** The reader's zone a fixture names: `before` until the first change, each change [from ms, offset]. */
function zone(z) {
  return (ms) => {
    let off = z.before;
    for (const [from, o] of z.changes) if (ms >= from) off = o;
    return off;
  };
}

test('each reminder is due as the fixture says', () => {
  const offset = zone(F.zone);
  for (const c of F.due) {
    const got = R.due(c.event, c.remind, c.now, offset).map((o) => [o.n, R.startOf(o, offset)]);
    assert.deepStrictEqual(got, c.due, c.name);
  }
});

test('the two lists are read strictly, as the fixture says', () => {
  for (const c of F.rang) assert.deepStrictEqual(R.readRang(JSON.parse(c.json)), c.read, c.name);
  for (const c of F.choices) assert.deepStrictEqual(R.readChoices(JSON.parse(c.json)), c.read, c.name);
  for (const c of F.defaults) assert.strictEqual(R.readDefault(JSON.parse(c.json).org_remind_default), c.read, c.name);
  assert.deepStrictEqual([R.readRang(undefined), R.readChoices(undefined)], [[], []], 'absent is none');
  const one = { cal: 'mine', event: 'a'.repeat(32), n: 0, start: 1 };
  assert.strictEqual(R.readRang(Array(R.RANG_MAX).fill(one)).length, R.RANG_MAX, 'the most a list holds');
  assert.deepStrictEqual(R.readRang(Array(R.RANG_MAX + 1).fill(one)), [], 'one past it refuses the list');
});

test('a choice is kept once per event, and what rang is forgotten a day on', () => {
  const org = '1'.repeat(64);
  const ev = 'c'.repeat(32);
  let choices = [];
  assert.strictEqual(R.choiceOf(choices, org, ev), undefined, 'none kept: the default applies');
  choices = R.setChoice(choices, org, ev, 60);
  choices = R.setChoice(choices, org, ev, null);
  assert.ok(choices, 'no reminder is a choice');
  assert.strictEqual(R.setChoice(choices, org, ev, null), null, 'the same choice again changes nothing');
  assert.deepStrictEqual([choices.length, R.choiceOf(choices, org, ev)], [1, null], 'one kept for the event');
  assert.strictEqual(R.setChoice(choices, R.MINE, ev, 10), null, 'my own events keep theirs in the record');
  const day = 86400000;
  const now = 10 * day;
  const r = (start) => ({ cal: R.MINE, event: ev, n: 0, start });
  assert.deepStrictEqual(R.prune([r(now - day - 1), r(now - day), r(now + 60000)], now), [r(now - day), r(now + 60000)], 'only what started over a day ago goes');
});

test('a reminder\'s clock is the reader\'s', () => {
  const offset = zone(F.zone);
  assert.strictEqual(R.clock(1797703200000, offset), '10:00');
  assert.strictEqual(R.clock(1773072000000, offset), '09:00');
});
