// An organisation's chat on the website (organisations rung 3g, 2026-12-14,
// docs/design/organisations.md section 8c.2): web/shared/org-chat.js, the twin of the desktop's
// crates/humanity-protocol/src/org_chat.rs.
//
// Run: node --test scripts/tests/org-chat-web.test.js   (in `just rig-tests`)
//
// The `say` part of scripts/tests/fixtures/org-note-v1.json (scripts/gen-org-note-fixture.mjs,
// signed with real ML-DSA-65) holds notes carrying chat lines and the strict reader's cases; this
// test takes them through the website's rules, src/gui/org_mail_tests.rs
// `the_notes_with_lines_are_taken_as_recorded` and org_chat_tests.rs through the desktop's. The rest
// holds the rules the desktop's tests hold, each seen red first (recorded at the test).

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const REPO = path.join(__dirname, '..', '..');
const FIXTURE = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'org-note-v1.json'), 'utf8'));
const key = (b64) => Uint8Array.from(Buffer.from(b64, 'base64'));

async function deps() {
  const noble = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
  const org = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-log.js')).href);
  const mail = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-mail.js')).href);
  const ch = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-chat.js')).href);
  const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
  const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
  return { org, mail, ch, blake3, d: { blake3, pqVerify } };
}

const hexOf = (n) => n.toString(16).padStart(2, '0').repeat(16);
const line = (n, ts, text, re) => (re ? { id: hexOf(n), ts, text, re } : { id: hexOf(n), ts, text });

/** A stand-in fold for the naming rules: members (did, key, role, listing, name), roles, directory. */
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
 * chat's reader, as recorded (the desktop reads the same texts in
 * org_chat_tests.rs `the_fixtures_line_lists_read_as_recorded`).
 * Red first, 2026-12-14: with fromJson's key list unchecked, "a key too many" failed (the list read);
 * with NOTE_MAX unchecked, "513 lines refuse the list" failed.
 */
test('the fixture\'s line lists read as recorded', async () => {
  const { ch } = await deps();
  assert.ok(FIXTURE.say.reads.length >= 20);
  for (const c of FIXTURE.say.reads) {
    const got = ch.readList(JSON.parse(c.text));
    assert.deepStrictEqual(got && got.map(ch.lineJson), c.read, c.why);
  }
  const one = line(1, 1, 'x');
  assert.equal(ch.readList(Array(ch.NOTE_MAX + 1).fill(one)), null, '513 lines refuse the list');
  assert.equal(ch.readList(Array(ch.NOTE_MAX).fill(one)).length, ch.NOTE_MAX);
});

/**
 * THE NOTES WITH LINES, from the fixture: after the notes of the delivery and of the answers, each
 * note taken through judge and the merge, then the chat's rule; each browser keeps exactly the lines
 * recorded, oldest first (the organiser's line and a member's two, the same note twice once; an
 * invitee who has not joined has their note taken and their line dropped; a stranger's note set
 * aside; my own other device's line taken; a list with a key too many refused whole; line breaks and
 * a tab kept).
 * Red first, 2026-12-14: with `take` keeping lines from any key, "b keeps what is recorded" failed
 * (the invitee's line kept); with `keep`'s seen check taken out, "a keeps what is recorded" failed
 * (the same note's lines kept twice); with fromJson's key list unchecked, "b keeps what is recorded"
 * failed (the refused list's line kept).
 */
test('the notes with lines are taken as recorded', async () => {
  const { org, mail, ch, blake3, d } = await deps();
  const keys = Object.assign({}, FIXTURE.keys, FIXTURE.answers.keys);
  const logs = { a: mail.parseNote(FIXTURE.notes[0].text).objects.slice(), b: [] };
  const chats = { a: ch.newChat(), b: ch.newChat() };
  let again = null;
  for (const n of [...FIXTURE.notes, ...FIXTURE.answers.notes, ...FIXTURE.say.notes]) {
    const p = mail.parseNote(n.text);
    assert.ok(p, `a note reads: ${n.why}`);
    const v = await mail.judge(FIXTURE.org, logs[n.to], p.objects, key(keys[n.to]), key(keys[n.from]), FIXTURE.now, d);
    if (n.verdict) assert.equal(v.split(':')[0], n.verdict, `the arrival rule: ${n.why}`);
    if (v !== 'merge') continue;
    org.merge(FIXTURE.org, logs[n.to], p.objects, blake3);
    const { state } = await org.fold(FIXTURE.org, logs[n.to], FIXTURE.now, d);
    const kept = ch.take(chats[n.to], state, key(keys[n.to]), key(keys[n.from]), ch.ofNote(n.text), FIXTURE.now, blake3);
    if (n.why === 'the same note again: nothing new') again = kept.length;
  }
  const shape = (c) => c.lines.map((k) => ({ from: k.from, line: ch.lineJson(k.line) }));
  assert.deepStrictEqual(shape(chats.a), FIXTURE.say.expect.a, 'a keeps what is recorded');
  assert.deepStrictEqual(shape(chats.b), FIXTURE.say.expect.b, 'b keeps what is recorded');
  assert.equal(again, 0, 'the same note again keeps nothing new');
});

/**
 * TAKEN FROM MEMBERS AND MY OWN KEY ONLY; KEPT ONCE BY SENDER AND ID; ONE ORDER ON EVERY DEVICE
 * (the writer's date, then sender, then id, whatever the arrival order); the kept shape reads back.
 * Red first, 2026-12-14: with `take` keeping lines from any key, "a stranger's line is dropped"
 * failed; with `keep`'s seen check taken out, "a line kept once" failed; with `keep` appending in
 * arrival order, "the same lines in any order list the same" failed.
 */
test('lines are taken from members and my own key only, kept once, in one order', async () => {
  const { ch, org, blake3 } = await deps();
  const me = new Uint8Array(1952).fill(1);
  const bo = new Uint8Array(1952).fill(2);
  const stranger = new Uint8Array(1952).fill(4);
  const st = stateOf([{ did: org.didFor(me, blake3), key: me, role: 'owner' }, { did: 'did:hum:bo', key: bo, role: 'member' }]);
  const chat = ch.newChat();
  assert.equal(ch.take(chat, st, me, bo, [line(1, 10, 'Cans at nine')], 100, blake3).length, 1, 'a member\'s line is taken');
  assert.equal(ch.take(chat, st, me, stranger, [line(2, 11, 'Buy my cans')], 100, blake3).length, 0, 'a stranger\'s line is dropped');
  assert.equal(ch.take(chat, null, me, me, [line(3, 12, 'From my phone')], 100, blake3).length, 1, 'my own key\'s line is taken');
  assert.equal(ch.take(chat, st, me, bo, [line(1, 10, 'Cans at nine')], 200, blake3).length, 0, 'a line kept once');
  assert.equal(chat.lines.length, 2);
  const lines = [line(5, 30, 'c'), line(4, 30, 'b'), line(6, 20, 'a'), line(7, 40, 'd')];
  const listed = (order) => {
    const c = ch.newChat();
    for (const i of order) ch.keep(c, { from: i % 2 ? 'did:hum:bo' : 'did:hum:me', line: lines[i], got: 1 });
    return c.lines.map((k) => k.line.id);
  };
  const first = listed([0, 1, 2, 3]);
  for (const order of [[3, 2, 1, 0], [1, 3, 0, 2], [2, 0, 3, 1]]) assert.deepStrictEqual(listed(order), first, 'the same lines in any order list the same');
  for (const k of chat.lines) assert.deepStrictEqual(ch.keptFromJson(JSON.parse(JSON.stringify(ch.keptJson('ab', k)))), { org: 'ab', kept: k });
});

/**
 * THE WRITER NAMED BY THE DIRECTORY'S OWN RULES: a member listed for members named; an
 * organisers-only member is "a member" to a member and named to an organiser; a directory for
 * organisers only names nobody to a member, but me to myself; a former member by their id alone.
 * Red first, 2026-12-14: with `writer` naming every member, "the shy member is not named to a
 * member" failed.
 */
test('a line\'s writer is named by the directory\'s rules', async () => {
  const { ch } = await deps();
  const k = (n) => new Uint8Array(4).fill(n);
  const people = [
    { did: 'did:hum:admin', key: k(2), role: 'admin', name: 'Ana' },
    { did: 'did:hum:bo', key: k(3), role: 'member', name: 'Bo' },
    { did: 'did:hum:shy', key: k(4), role: 'member', name: 'Shy', listing: 'organisers' },
  ];
  const st = stateOf(people);
  assert.equal(ch.writer(st, k(3), 'did:hum:admin').name, 'Ana', 'a listed member is named');
  assert.deepStrictEqual(ch.writer(st, k(3), 'did:hum:shy'), { private: true }, 'the shy member is not named to a member');
  assert.equal(ch.writer(st, k(2), 'did:hum:shy').name, 'Shy', 'an organiser sees the name');
  const closed = stateOf(people, 'organisers');
  assert.deepStrictEqual(ch.writer(closed, k(3), 'did:hum:admin'), { private: true }, 'a member who may not read the directory sees no name');
  assert.equal(ch.writer(closed, k(3), 'did:hum:bo').name, 'Bo', 'but their own');
  assert.deepStrictEqual(ch.writer(st, k(3), 'did:hum:gone'), { did: 'did:hum:gone', name: null, role: null }, 'a former member by their id');
});

/**
 * LINES COUNTED IN THE NOTE'S BYTES: five short lines share one note; 600 lines of the most
 * characters a line holds (four bytes each), with real signed objects and real-sized passes: every
 * note within NOTE_BYTES_MAX as the sealed payload carries it, at most NOTE_MAX lines a note, every
 * line once and in order; a step of one note takes the first lines and the rest wait. The desktop's
 * gui::org_mail::tests::lines_are_counted_in_the_notes_bytes.
 * Red first, 2026-12-14: with each line's size left out of packStep's count, "a note carrying lines
 * stays within the limit: 4184568 bytes" failed.
 */
test('lines are counted in the note\'s bytes', async () => {
  const { mail, ch } = await deps();
  const five = mail.packStep(FIXTURE.org, [], [], [], [0, 1, 2, 3, 4].map((n) => line(n, n, 'Line ' + n)));
  assert.deepStrictEqual([five.notes.length, five.say], [1, 5], 'five lines share one note');
  const objects = FIXTURE.notes.flatMap((n) => mail.parseNote(n.text).objects);
  const passes = [0, 1, 2].map((i) => ({ pass: '{"v":1,"serial":"' + i.toString(16).padStart(32, '0') + '","sig":"' + 'S'.repeat(4412) + '"}' }));
  const wide = '\u{1F96B}'.repeat(ch.TEXT_MAX);
  const lines = Array.from({ length: 600 }, (_, n) => ({ id: n.toString(16).padStart(8, '0') + '0'.repeat(24), ts: 1_800_000_000_000 + n, text: wide }));
  const step = mail.packStep(FIXTURE.org, objects, passes, [], lines);
  const got = [];
  let objs = 0;
  for (const n of step.notes) {
    const bytes = mail.carriedBytes(n.text);
    const ls = ch.ofNote(n.text);
    assert.ok(bytes <= mail.NOTE_BYTES_MAX, `a note carrying lines stays within the limit: ${bytes} bytes`);
    assert.ok(ls.length <= ch.NOTE_MAX, 'at most NOTE_MAX lines a note, as the reader takes them');
    assert.deepStrictEqual(ls, n.say, 'the note carries the lines the step says');
    objs += mail.parseNote(n.text).objects.length;
    got.push(...ls);
  }
  assert.equal(objs, objects.length, 'the entries still go');
  assert.deepStrictEqual(got, lines, 'every line goes once, in order');
  assert.deepStrictEqual([step.objects, step.passes, step.say], [objects.length, passes.length, lines.length]);
  const one = mail.packStep(FIXTURE.org, [], [], [], lines, 1);
  assert.equal(one.notes.length, 1);
  assert.ok(one.say > 0 && one.say < lines.length, 'the lines past the burst wait');
  assert.deepStrictEqual(one.notes[0].say, lines.slice(0, one.say));
  assert.ok(!one.notes[0].carries, 'lines alone do not mark a note as carrying passes');
});
