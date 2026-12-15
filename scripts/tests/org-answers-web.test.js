// Answers to an organisation's events on the website (organisations rung 3e, 2026-12-13,
// docs/design/organisations.md section 8c.2): web/shared/org-answers.js, the twin of the desktop's
// crates/humanity-protocol/src/org_answers.rs.
//
// Run: node --test scripts/tests/org-answers-web.test.js   (in `just rig-tests`)
//
// The `answers` part of scripts/tests/fixtures/org-note-v1.json (scripts/gen-org-note-fixture.mjs,
// signed with real ML-DSA-65) holds notes carrying answers and the strict reader's cases; this test
// takes them through the website's rules, src/gui/org_mail_tests.rs
// `the_notes_with_answers_are_taken_as_recorded` and org_answers::tests through the desktop's. The
// rest holds the acceptance rules the desktop's org_answers_tests.rs holds, each seen red first
// (recorded at the test).

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const REPO = path.join(__dirname, '..', '..');
const FIXTURE = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'org-note-v1.json'), 'utf8'));
const key = (b64) => Uint8Array.from(Buffer.from(b64, 'base64'));
const EVENT = 'e1'.repeat(16);

async function deps() {
  const noble = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
  const org = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-log.js')).href);
  const mail = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-mail.js')).href);
  const ans = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-answers.js')).href);
  const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
  const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
  return { org, mail, ans, blake3, d: { blake3, pqVerify } };
}

const r = (say, at, n = 0) => ({ event: EVENT, n, say, at });

/** A stand-in fold for the counting rules: members (did, key, role, listing), roles, directory. */
function stateOf(people, directory = 'members') {
  const members = new Map(people.map((p) => [p.did, { did: p.did, key: p.key, role: p.role, listing: p.listing || 'members', name: p.name || null }]));
  return {
    members, directory,
    roles: [{ id: 'owner', perms: ['directory.see_all'] }, { id: 'admin', perms: ['directory.see_all'] }, { id: 'member', perms: [] }],
    did: (k) => (people.find((p) => p.key.every((x, i) => x === k[i])) || { did: 'did:hum:none' }).did,
  };
}

/**
 * THE STRICT READER, from the fixture: each JSON text read by this browser's own reader, then the
 * answers' reader, as recorded (the desktop reads the same texts in
 * org_answers::tests::the_fixtures_answer_lists_read_as_recorded).
 * Red first, 2026-12-13: with fromJson's key count unchecked, "a key too many" failed (the list read);
 * with NOTE_MAX unchecked, "513 answers refuse the list" failed.
 */
test('the fixture\'s answer lists read as recorded', async () => {
  const { ans } = await deps();
  assert.ok(FIXTURE.answers.reads.length >= 8);
  for (const c of FIXTURE.answers.reads) {
    const got = ans.readList(JSON.parse(c.text));
    assert.deepStrictEqual(got && got.map(ans.rsvpJson), c.read, c.why);
  }
  // Past NOTE_MAX the list is refused whole; at it, read.
  const one = r('yes', 1);
  assert.equal(ans.readList(Array(ans.NOTE_MAX + 1).fill(one)), null, '513 answers refuse the list');
  assert.equal(ans.readList(Array(ans.NOTE_MAX).fill(one)).length, ans.NOTE_MAX);
});

/**
 * THE NOTES WITH ANSWERS, from the fixture: after the notes of the delivery, each note taken through
 * judge and the merge, then the answers' rule; each app keeps what is recorded (the answer of someone
 * invited who has not joined dropped though their note is taken, a stranger's note set aside and its
 * answer never kept, a refused list dropped, my own other device's answer taken, the larger `at`
 * winning).
 * Red first, 2026-12-13: with `take` keeping answers from any key, "b keeps what is recorded" failed
 * (the answer of the invitee who has not joined kept); with `keep` keeping the last answer to
 * arrive, "a keeps what is recorded" failed (the older answer kept); with fromJson's key count
 * unchecked, "b keeps what is recorded" failed (the refused list's answer kept).
 */
test('the notes with answers are taken as recorded', async () => {
  const { org, mail, ans, blake3, d } = await deps();
  const logs = { a: mail.parseNote(FIXTURE.notes[0].text).objects.slice(), b: [] };
  for (const n of FIXTURE.notes) {
    const p = mail.parseNote(n.text);
    if (await mail.judge(FIXTURE.org, logs[n.to], p.objects, key(FIXTURE.keys[n.to]), key(FIXTURE.keys[n.from]), FIXTURE.now, d) === 'merge') org.merge(FIXTURE.org, logs[n.to], p.objects, blake3);
  }
  const keys = Object.assign({}, FIXTURE.keys, FIXTURE.answers.keys);
  const books = { a: ans.newBook(), b: ans.newBook() };
  for (const n of FIXTURE.answers.notes) {
    const p = mail.parseNote(n.text);
    assert.ok(p, `a note reads: ${n.why}`);
    const v = await mail.judge(FIXTURE.org, logs[n.to], p.objects, key(keys[n.to]), key(keys[n.from]), FIXTURE.now, d);
    assert.equal(v.split(':')[0], n.verdict, `the arrival rule: ${n.why}`);
    if (v !== 'merge') continue;
    org.merge(FIXTURE.org, logs[n.to], p.objects, blake3);
    const { state } = await org.fold(FIXTURE.org, logs[n.to], FIXTURE.now, d);
    ans.take(books[n.to], state, key(keys[n.to]), key(keys[n.from]), ans.ofNote(n.text), blake3);
  }
  assert.deepStrictEqual(ans.bookToJson(books.a), FIXTURE.answers.expect.a, 'a keeps what is recorded');
  assert.deepStrictEqual(ans.bookToJson(books.b), FIXTURE.answers.expect.b, 'b keeps what is recorded');
  const { state } = await org.fold(FIXTURE.org, logs.b, FIXTURE.now, d);
  assert.ok(state.events.has(FIXTURE.answers.event), 'the event rode in the note with the answer');
});

/**
 * THE LARGER `at` WINS whatever the order; on the same `at` the larger word; a later answer in a
 * waiting item takes the earlier one's place.
 * Red first, 2026-12-13: with `beats` comparing only `at`, "the same answers in any order keep the
 * same" failed for the tie; with `keep` keeping the last answer to arrive, it failed too.
 */
test('the larger at wins whatever the order', async () => {
  const { ans } = await deps();
  const answers = [r('yes', 10), r('no', 30), r('maybe', 20), r('maybe', 30)];
  for (const order of [[0, 1, 2, 3], [3, 2, 1, 0], [1, 3, 0, 2], [2, 0, 3, 1]]) {
    const book = ans.newBook();
    for (const i of order) ans.keep(book, 'did:hum:a', answers[i]);
    assert.deepStrictEqual(ans.of(book, 'did:hum:a', EVENT, 0), { say: 'no', at: 30 }, 'the same answers in any order keep the same');
  }
  const book = ans.newBook();
  assert.ok(ans.keep(book, 'did:hum:a', r('yes', 10)));
  assert.ok(!ans.keep(book, 'did:hum:a', r('no', 9)), 'an older answer changes nothing');
  assert.ok(!ans.keep(book, 'did:hum:a', r('yes', 10)), 'a repeat changes nothing');
  assert.deepStrictEqual(ans.merged([r('yes', 10)], [r('maybe', 11), r('no', 1, 1)]), [r('maybe', 11), r('no', 1, 1)]);
});

/**
 * TAKEN FROM MEMBERS AND MY OWN KEY ONLY.
 * Red first, 2026-12-13: with `take` keeping answers from any key, "a stranger's answer is dropped"
 * failed.
 */
test('answers are taken from members and my own key only', async () => {
  const { ans, org, blake3 } = await deps();
  const me = new Uint8Array(1952).fill(1);
  const bo = new Uint8Array(1952).fill(2);
  const stranger = new Uint8Array(1952).fill(4);
  const st = stateOf([{ did: org.didFor(me, blake3), key: me, role: 'owner' }, { did: 'did:hum:bo', key: bo, role: 'member' }]);
  const book = ans.newBook();
  assert.equal(ans.take(book, st, me, bo, [r('yes', 1)], blake3), 1, 'a member\'s answer is taken');
  assert.equal(ans.take(book, st, me, stranger, [r('yes', 1)], blake3), 0, 'a stranger\'s answer is dropped');
  assert.equal(ans.take(book, null, me, me, [r('maybe', 2)], blake3), 1, 'my own key\'s answer is taken');
  assert.deepStrictEqual(ans.of(book, org.didFor(me, blake3), EVENT, 0), { say: 'maybe', at: 2 });
  assert.equal(book.answers.size, 2);
});

/**
 * COUNTED AND NAMED BY THE DIRECTORY'S RULES: an organisers-only member counted, not named, to a
 * member, named to an organiser; a former member's answer not counted; a directory for organisers
 * only names nobody to a member.
 * Red first, 2026-12-13: with `tally` naming everyone, "the shy member is counted, not named, to a
 * member" failed.
 */
test('an organisers-only member is counted, not named', async () => {
  const { ans } = await deps();
  const k = (n) => new Uint8Array(4).fill(n);
  const people = [
    { did: 'did:hum:admin', key: k(2), role: 'admin' },
    { did: 'did:hum:bo', key: k(3), role: 'member', name: 'Bo' },
    { did: 'did:hum:shy', key: k(4), role: 'member', name: 'Shy', listing: 'organisers' },
  ];
  const book = ans.newBook();
  for (const [did, say] of [['did:hum:bo', 'yes'], ['did:hum:shy', 'yes'], ['did:hum:admin', 'maybe'], ['did:hum:gone', 'no']]) ans.keep(book, did, r(say, 1));
  const st = stateOf(people);
  const names = (t) => t.who.map((w) => (w.shown.private ? 'a member' : w.shown.name || w.shown.did)).sort();
  const asBo = ans.tally(st, book, EVENT, 0, k(3));
  assert.deepStrictEqual([asBo.yes, asBo.maybe, asBo.no], [2, 1, 0], 'a former member\'s answer no longer counts');
  assert.deepStrictEqual(names(asBo), ['Bo', 'a member', 'did:hum:admin'], 'the shy member is counted, not named, to a member');
  assert.ok(names(ans.tally(st, book, EVENT, 0, k(2))).includes('Shy'), 'an organiser sees the name');
  const hidden = ans.tally(stateOf(people, 'organisers'), book, EVENT, 0, k(3));
  assert.deepStrictEqual([hidden.yes, hidden.maybe], [2, 1], 'still counted');
  assert.ok(hidden.who.every((w) => w.shown.private), 'a member who may not read the directory names nobody');
});

/**
 * AT MOST 512 KEPT PER MEMBER, the oldest dropped first; the kept shape reads back the same; answers
 * ride after a note's passes and read back.
 * Red first, 2026-12-13: with the pruning left out of `keep`, "513 answers keep 512" failed.
 */
test('a member keeps at most 512 answers and a note carries them', async () => {
  const { ans } = await deps();
  const book = ans.newBook();
  for (let n = 0; n <= ans.PER_MEMBER_MAX; n++) ans.keep(book, 'did:hum:a', r('yes', 100 + n, n));
  ans.keep(book, 'did:hum:b', r('no', 1));
  assert.equal(ans.answersOf(book, 'did:hum:a').length, ans.PER_MEMBER_MAX, '513 answers keep 512');
  assert.equal(ans.of(book, 'did:hum:a', EVENT, 0), null, 'the oldest went');
  assert.deepStrictEqual(ans.bookToJson(ans.bookFromJson(ans.bookToJson(book))), ans.bookToJson(book));
  const note = '[[hum:org:v1]]{"hum_org":1,"org":"ab","objects":[],"passes":[{"pass":"p"}]}';
  const list = [r('yes', 5), { event: 'ab'.repeat(16), n: 3, say: 'no', at: 6 }];
  const text = ans.withAnswers(note, list);
  assert.ok(text.endsWith('"passes":[{"pass":"p"}],"rsvp":[{"at":5,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"yes"},{"at":6,"event":"abababababababababababababababab","n":3,"say":"no"}]}'), text);
  assert.deepStrictEqual(ans.ofNote(text), list);
  assert.deepStrictEqual(ans.ofNote(note), []);
});

/**
 * ANSWERS COUNTED IN THE NOTE'S BYTES: real signed objects (the fixture's), real-sized passes and
 * 1,500 answers packed together: every note within NOTE_BYTES_MAX as the sealed payload carries it,
 * at most NOTE_MAX answers a note, every answer once and in order, the objects and passes as before;
 * a step of one note takes the first answers and the rest wait. The desktop's
 * gui::org_mail::tests::answers_are_counted_in_the_notes_bytes.
 * Red first, 2026-12-13: with each answer's size left out of packStep's count, "a note carrying
 * answers stays within the limit" failed (a note of 95,397 carried bytes).
 */
test('answers are counted in the note\'s bytes', async () => {
  const { mail, ans } = await deps();
  const door = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-door.js')).href);
  const objects = [...FIXTURE.notes, ...FIXTURE.answers.notes].flatMap((n) => mail.parseNote(n.text).objects);
  const passes = [0, 1, 2].map((i) => ({ pass: '{"v":1,"serial":"' + i.toString(16).padStart(32, '0') + '","sig":"' + 'S'.repeat(4412) + '"}' }));
  const answers = Array.from({ length: 1500 }, (_, n) => ({ event: Math.floor(n / 3).toString(16).padStart(32, '0'), n: n % 3, say: ans.SAYS[n % 3], at: 1_800_000_000_000 + n }));
  const step = mail.packStep(FIXTURE.org, objects, passes, answers);
  const got = { objects: [], passes: [], answers: [] };
  for (const n of step.notes) {
    const bytes = mail.carriedBytes(n.text);
    const rs = ans.ofNote(n.text);
    assert.ok(bytes <= mail.NOTE_BYTES_MAX, `a note carrying answers stays within the limit: ${bytes} bytes`);
    assert.ok(rs.length <= ans.NOTE_MAX, 'at most NOTE_MAX answers a note, as the reader takes them');
    assert.deepStrictEqual(rs, n.rsvp, 'the note carries the answers the step says');
    got.objects.push(...mail.parseNote(n.text).objects);
    got.passes.push(...door.passesOf(n.text).map((p) => p.pass));
    got.answers.push(...rs);
  }
  assert.deepStrictEqual(got.objects, objects, 'the objects read back in order');
  assert.deepStrictEqual(got.passes, passes.map((p) => p.pass), 'every pass goes once');
  assert.deepStrictEqual(got.answers, answers, 'every answer goes once, in order');
  assert.deepStrictEqual([step.objects, step.passes, step.rsvp], [objects.length, passes.length, answers.length]);
  const one = mail.packStep(FIXTURE.org, [], [], answers, [], 1);
  assert.equal(one.notes.length, 1);
  assert.ok(one.rsvp > 0 && one.rsvp < answers.length, 'the answers past the burst wait');
  assert.deepStrictEqual(one.notes[0].rsvp, answers.slice(0, one.rsvp));
  assert.ok(!one.notes[0].carries, 'answers alone do not mark a note as carrying passes');
});

/**
 * RIDING ON THE PASS NOTE: the answers that go to a newcomer are mine to occurrences not ended (a
 * weekly event three weeks in: its fourth occurrence on), none to an event called off, none to one my
 * copy does not hold, none to one that is over. The desktop's
 * org_answers::tests::only_answers_to_what_is_not_over_ride_to_a_newcomer.
 * Red first, 2026-12-13: with `coming` taking every answer to an event the copy holds, "answers to
 * occurrences that are over stay behind" failed.
 */
test('only answers to what is not over ride to a newcomer', async () => {
  const { ans } = await deps();
  const ev = (id, day, repeat, cancelled) => ({ event: { id: id.repeat(16), title: 'Choir', day, repeat, cancelled } });
  const st = { events: new Map([ev('a1', '2027-01-02', 'weekly', false), ev('b2', '2027-01-02', 'weekly', true), ev('c3', '2026-12-01', undefined, false)].map((r) => [r.event.id, r])) };
  const book = ans.newBook();
  for (const [event, n] of [['a1', 0], ['a1', 2], ['a1', 3], ['a1', 9], ['b2', 5], ['c3', 0], ['d4', 0]]) ans.keep(book, 'did:hum:me', { event: event.repeat(16), n, say: 'yes', at: 1 });
  ans.keep(book, 'did:hum:someone-else', { event: 'a1'.repeat(16), n: 4, say: 'yes', at: 1 });
  const utc = () => 0;
  const day = (y, m, d) => Date.UTC(y, m - 1, d, 12);
  assert.equal(ans.firstOpen(st.events.get('a1'.repeat(16)).event, day(2027, 1, 24), utc), 4);
  assert.deepStrictEqual(ans.coming(st, book, 'did:hum:me', day(2027, 1, 24), utc).map((r) => [r.event.slice(0, 2), r.n]), [['a1', 9]], 'answers to occurrences that are over stay behind, and to an event called off, over, or not held');
  assert.deepStrictEqual(ans.coming(st, book, 'did:hum:me', day(2027, 1, 23), utc).map((r) => r.n), [3, 9], 'on the day itself it is not over');
});
