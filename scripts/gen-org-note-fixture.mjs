// Builds scripts/tests/fixtures/org-note-v1.json: the organisation notes (rung 2,
// docs/design/organisations.md) of one delivery between two people, written and signed by the
// WEBSITE's code (web/shared/org-log.js, web/shared/org-mail.js, real ML-DSA-65 from the vendored
// noble bundle). Both apps take these very note texts through their arrival rules
// (scripts/tests/org-mail-web.test.js and src/gui/org_mail_tests.rs) and must reach the state
// written by hand below: the same bytes, the same state.
//
// Run: node scripts/gen-org-note-fixture.mjs   (only on purpose: never to make a test pass)
import { fileURLToPath, pathToFileURL } from 'node:url';
import { join } from 'node:path';
import { writeFileSync, readFileSync } from 'node:fs';

const REPO = join(fileURLToPath(import.meta.url), '..', '..');
const noble = await import(pathToFileURL(join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
const org = await import(pathToFileURL(join(REPO, 'web', 'shared', 'org-log.js')).href);
const mail = await import(pathToFileURL(join(REPO, 'web', 'shared', 'org-mail.js')).href);

const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
const deps = { blake3, pqVerify };
const person = (n) => {
  const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(n));
  return { pub: kp.publicKey, sign: async (m) => noble.ml_dsa65.sign(m, kp.secretKey) };
};
const [a, b] = [61, 62].map(person);
const T0 = 1_800_000_000_000;
let clock = T0;
const book = org.roleBookFrom(JSON.parse(readFileSync(join(REPO, 'data', 'orgs', 'roles.json'), 'utf8')));

// Each person's log, as their browser keeps it.
const logs = { a: [], b: [] };
const keys = { a, b };
const notes = [];
const idOf = (s) => org.objectIdOf(s, blake3);
async function heads(who, invitation = false) {
  const r = invitation ? await org.foldInvitation(orgId, logs[who], clock, deps) : await org.fold(orgId, logs[who], clock, deps);
  return r.state.heads;
}
// `from` sends the objects `subs` to `to`: the notes, and the receiver's app taking them.
async function send(from, to, subs, why) {
  for (const text of mail.noteTexts(orgId, subs)) {
    const n = mail.parseNote(text);
    const verdict = await mail.judge(orgId, logs[to], n.objects, keys[to].pub, keys[from].pub, clock, deps);
    if (verdict !== 'merge') throw new Error(`${why}: ${to} would not take it (${verdict})`);
    org.merge(orgId, logs[to], n.objects, blake3);
    notes.push({ from, to, why, text });
  }
}

const founding = await org.buildFounding({ name: 'Cart crew', about: 'Saturday cans', directory: 'members', roles: book.roles }, { authorPublicKey: a.pub, sign: a.sign, blake3, createdAt: clock });
const orgId = founding.objectId;
logs.a.push(founding.submission);
clock += 1000;
const invite = await org.buildEntry(orgId, { act: 'invite', who: b.pub, role: 'member', until: clock + 86_400_000 }, { authorPublicKey: a.pub, sign: a.sign, blake3, createdAt: clock, prev: await heads('a') });
logs.a.push(invite.submission);
await send('a', 'b', [founding.submission, invite.submission], 'the invitation');
clock += 1000;
const accept = await org.buildEntry(orgId, { act: 'accept', invite: invite.objectId }, { authorPublicKey: b.pub, sign: b.sign, blake3, createdAt: clock, prev: await heads('b', true) });
logs.b.push(accept.submission);
await send('b', 'a', [accept.submission], 'the acceptance');
clock += 1000;
await send('a', 'b', logs.a.slice(), 'the whole log, from the inviter');
const rename = await org.buildEntry(orgId, { act: 'settings', name: 'Cart crew of Kitsap', about: null, directory: null }, { authorPublicKey: a.pub, sign: a.sign, blake3, createdAt: clock, prev: await heads('a') });
logs.a.push(rename.submission);
await send('a', 'b', [rename.submission], 'a change');

const now = clock + 1000;
const did = (k) => org.didFor(k, blake3);
const expect = {
  name: 'Cart crew of Kitsap',
  members: Object.fromEntries([[did(a.pub), 'owner'], [did(b.pub), 'member']].sort()),
  held: 0,
  entries: [invite.objectId, accept.objectId, rename.objectId],
};
for (const who of ['a', 'b']) {
  const { state } = await org.fold(orgId, logs[who], now, deps);
  const got = { name: state.name, members: Object.fromEntries([...state.members.values()].map((m) => [m.did, m.role]).sort()), held: state.held, entries: state.log.slice(1).filter((l) => !l.refused).map((l) => l.entryId) };
  if (JSON.stringify(got) !== JSON.stringify(expect)) throw new Error(`${who}'s fold disagrees: ${JSON.stringify(got)}`);
}
// ── Rung 3e (2026-12-13, docs/design/organisations.md section 8c.2): answers to an event, the
// `rsvp` light item riding in the note. The owner adds an event and answers it in the same note; the
// member answers three times (the last older than the one before, arriving after it: it changes
// nothing); someone invited who has not joined answers (the arrival rule takes their note, as it
// takes an invitee's, and the answers' rule drops the answer: answers count only from members); a
// stranger's answer is dropped (the note is set aside, its answer never kept); the member's own other
// device answers (taken); and a note whose list holds an item with a key too many is refused whole. Both apps take these notes through
// their arrival rule (judge, merge, then org-answers take) and must keep `answers.expect`.
const answersModule = await import(pathToFileURL(join(REPO, 'web', 'shared', 'org-answers.js')).href);
const c = person(63);
keys.c = c;
const EVENT = 'e1'.repeat(16);
const cartDay = await org.buildEntry(orgId, { act: 'event', event: { id: EVENT, title: 'Cart day', day: '2027-01-23', place: 'The corner of Fifth and Main', cancelled: false } }, { authorPublicKey: a.pub, sign: a.sign, blake3, createdAt: clock, prev: await heads('a') });
logs.a.push(cartDay.submission);
const inviteC = await org.buildEntry(orgId, { act: 'invite', who: c.pub, role: 'member', until: clock + 86_400_000 }, { authorPublicKey: a.pub, sign: a.sign, blake3, createdAt: clock, prev: await heads('a') });
logs.a.push(inviteC.submission);
const d = person(64);
keys.d = d;
const answerNotes = [];
const books = { a: answersModule.newBook(), b: answersModule.newBook() };
// `from` sends `subs` and `answers` (or a hand-made text) to `to`; the receiver's app takes them.
async function answer(from, to, subs, answers, why, text) {
  const note = text || answersModule.withAnswers(mail.noteTexts(orgId, subs)[0] || mail.bareNote(orgId), answers);
  const n = mail.parseNote(note);
  const verdict = await mail.judge(orgId, logs[to], n.objects, keys[to].pub, keys[from].pub, clock, deps);
  if (verdict === 'merge') {
    org.merge(orgId, logs[to], n.objects, blake3);
    const { state } = await org.fold(orgId, logs[to], clock, deps);
    answersModule.take(books[to], state, keys[to].pub, keys[from].pub, answersModule.ofNote(note), blake3);
  }
  answerNotes.push({ from, to, why, verdict: verdict.split(':')[0], text: note });
}
const A0 = clock + 500;
await answer('a', 'b', [cartDay.submission, inviteC.submission], [{ event: EVENT, n: 0, say: 'yes', at: A0 }], 'the event and an invitation, and the organiser\'s answer with them');
await answer('b', 'a', [], [{ event: EVENT, n: 0, say: 'maybe', at: A0 + 1000 }], 'a member\'s answer');
await answer('b', 'a', [], [{ event: EVENT, n: 0, say: 'no', at: A0 + 3000 }], 'a later answer wins');
await answer('b', 'a', [], [{ event: EVENT, n: 0, say: 'yes', at: A0 + 2000 }], 'an older answer arriving after it changes nothing');
await answer('c', 'b', [], [{ event: EVENT, n: 0, say: 'yes', at: A0 + 4000 }], 'someone invited who has not joined: the note is taken, the answer dropped');
await answer('d', 'b', [], [{ event: EVENT, n: 0, say: 'yes', at: A0 + 4500 }], 'a stranger\'s answer is dropped');
await answer('b', 'b', [], [{ event: EVENT, n: 0, say: 'no', at: A0 + 5000 }], 'my own other device\'s answer is taken');
const refusedList = answersModule.withAnswers(mail.bareNote(orgId), [{ event: EVENT, n: 0, say: 'no', at: A0 + 6000 }]).replace('"say":"no"}', '"say":"no","why":"busy"}');
await answer('a', 'b', [], [], 'a list with a key too many is refused whole', refusedList);
const answersExpect = {
  a: answersModule.bookToJson(books.a),
  b: answersModule.bookToJson(books.b),
};
const wantA = [{ at: A0 + 3000, event: EVENT, n: 0, say: 'no', who: org.didFor(b.pub, blake3) }];
const wantB = [{ at: A0, event: EVENT, n: 0, say: 'yes', who: org.didFor(a.pub, blake3) }, { at: A0 + 5000, event: EVENT, n: 0, say: 'no', who: org.didFor(b.pub, blake3) }].sort((x, y) => (x.who < y.who ? -1 : 1));
const verdicts = answerNotes.map((n) => n.verdict).join(',');
if (verdicts !== 'merge,merge,merge,merge,merge,park,merge,merge') throw new Error('the arrival rule took other notes than written by hand: ' + verdicts);
if (JSON.stringify(answersExpect) !== JSON.stringify({ a: wantA, b: wantB })) throw new Error('the website keeps other answers than written by hand: ' + JSON.stringify(answersExpect));
// The strict reader's cases, as JSON texts (so `1.0` and a repeated key stay as written), each read
// by both apps' own JSON reader and then the answers' reader; `read` null: refused whole.
const ONE = '{"at":1800000000000,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":2,"say":"maybe"}';
const ONE_READ = [{ at: 1800000000000, event: EVENT, n: 2, say: 'maybe' }];
const reads = [
  { why: 'in its one form', text: '[' + ONE + ']', read: ONE_READ },
  { why: 'an empty list', text: '[]', read: [] },
  { why: 'n and at written with a point', text: '[{"at":1800000000000.0,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":2.0,"say":"maybe"}]', read: ONE_READ },
  { why: 'at written with an exponent', text: '[{"at":1.8e12,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":2,"say":"maybe"}]', read: ONE_READ },
  { why: 'a repeated key: the last, in both', text: '[{"at":5,"at":1800000000000,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":2,"say":"maybe"}]', read: ONE_READ },
  { why: 'a key too many', text: '[{"at":1,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no","why":"busy"}]', read: null },
  { why: 'a key named __proto__', text: '[{"__proto__":{"x":1},"at":1,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no"}]', read: null },
  { why: 'a key missing', text: '[{"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no"}]', read: null },
  { why: 'an event id in capitals', text: '[{"at":1,"event":"E1E1E1E1E1E1E1E1E1E1E1E1E1E1E1E1","n":0,"say":"no"}]', read: null },
  { why: 'an answer word in capitals', text: '[{"at":1,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"Yes"}]', read: null },
  { why: 'an occurrence that is not whole', text: '[{"at":1,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":1.5,"say":"no"}]', read: null },
  { why: 'a time before 1970', text: '[{"at":-1,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no"}]', read: null },
  { why: 'a time past 2^53 - 1', text: '[{"at":9007199254740992,"event":"e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1e1","n":0,"say":"no"}]', read: null },
  { why: 'one good answer beside a bad one', text: '[' + ONE + ',{"at":1,"event":"e1","n":0,"say":"no"}]', read: null },
  { why: 'not a list', text: '{"at":1}', read: null },
  { why: 'null', text: 'null', read: null },
];
for (const r of reads) {
  const got = answersModule.readList(JSON.parse(r.text));
  if (JSON.stringify(got && got.map(answersModule.rsvpJson)) !== JSON.stringify(r.read)) throw new Error(`the website reads "${r.why}" otherwise: ${JSON.stringify(got)}`);
}

// ── Rung 3g (2026-12-14, docs/design/organisations.md section 8c.2): the organisation's chat, the
// `say` light item riding in the note, after the answers above. The owner writes a line; the member
// answers it with two lines in one note, and the same note arrives again (nothing new); someone
// invited who has not joined writes (the arrival rule takes their note, the chat's rule drops the
// line: lines count only from members); a stranger's note is set aside, its line never kept; the
// member's own other device writes (taken); a note whose list holds a line with a key too many is
// refused whole; a line keeps its line breaks and tab. Both apps take these notes through their
// arrival rule (judge, merge, then org-chat take) and must keep `say.expect`.
const chatModule = await import(pathToFileURL(join(REPO, 'web', 'shared', 'org-chat.js')).href);
const chats = { a: chatModule.newChat(), b: chatModule.newChat() };
const sayNotes = [];
async function say(from, to, lines, why, text) {
  const note = text || chatModule.withLines(mail.bareNote(orgId), lines);
  const n = mail.parseNote(note);
  const verdict = await mail.judge(orgId, logs[to], n.objects, keys[to].pub, keys[from].pub, clock, deps);
  if (verdict === 'merge') {
    org.merge(orgId, logs[to], n.objects, blake3);
    const { state } = await org.fold(orgId, logs[to], clock, deps);
    chatModule.take(chats[to], state, keys[to].pub, keys[from].pub, chatModule.ofNote(note), clock, blake3);
  }
  sayNotes.push({ from, to, why, verdict: verdict.split(':')[0], text: note });
}
const S0 = clock + 700;
const LINE = (n) => String(n).padStart(2, '0').repeat(16);
const first = { id: LINE(1), text: 'Cans at nine, the corner of Fifth and Main', ts: S0 };
await say('a', 'b', [first], 'the organiser\'s line');
const answerLines = [{ id: LINE(2), re: LINE(1), text: 'On my way', ts: S0 + 1000 }, { id: LINE(3), text: 'Bringing the cart \u{1F6D2}', ts: S0 + 1500 }];
await say('b', 'a', answerLines, 'a member\'s two lines in one note, the first answering a line');
await say('b', 'a', answerLines, 'the same note again: nothing new');
await say('c', 'b', [{ id: LINE(4), text: 'Can I come?', ts: S0 + 2000 }], 'someone invited who has not joined: the note is taken, the line dropped');
await say('d', 'b', [{ id: LINE(5), text: 'Cheap cans here', ts: S0 + 2500 }], 'a stranger\'s line is dropped');
await say('b', 'b', [{ id: LINE(6), text: 'From my phone', ts: S0 + 3000 }], 'my own other device\'s line is taken');
const refusedLines = chatModule.withLines(mail.bareNote(orgId), [{ id: LINE(7), text: 'x', ts: S0 + 3500 }]).replace('"ts":' + (S0 + 3500) + '}', '"ts":' + (S0 + 3500) + ',"by":"me"}');
await say('a', 'b', [], 'a list with a key too many is refused whole', refusedLines);
await say('a', 'b', [{ id: LINE(8), text: 'Bring:\n\tgloves\n\tbags', ts: S0 + 4000 }], 'line breaks and a tab are kept');
const kept = (c) => c.lines.map((k) => ({ from: k.from, line: chatModule.lineJson(k.line) }));
const sayExpect = { a: kept(chats.a), b: kept(chats.b) };
const didA = org.didFor(a.pub, blake3); const didB = org.didFor(b.pub, blake3);
const wantSayA = answerLines.map((l) => ({ from: didB, line: chatModule.lineJson(l) }));
const wantSayB = [{ from: didA, line: first }, { from: didB, line: { id: LINE(6), text: 'From my phone', ts: S0 + 3000 } }, { from: didA, line: { id: LINE(8), text: 'Bring:\n\tgloves\n\tbags', ts: S0 + 4000 } }];
const sayVerdicts = sayNotes.map((n) => n.verdict).join(',');
if (sayVerdicts !== 'merge,merge,merge,merge,park,merge,merge,merge') throw new Error('the arrival rule took other notes than written by hand: ' + sayVerdicts);
if (JSON.stringify(sayExpect) !== JSON.stringify({ a: wantSayA, b: wantSayB })) throw new Error('the website keeps other lines than written by hand: ' + JSON.stringify(sayExpect));
// The strict reader's cases, as JSON texts both apps read; `read` null: refused whole.
const L1 = '{"id":"' + LINE(1) + '","text":"Cans at nine","ts":1800000000000}';
const L1_READ = [{ id: LINE(1), text: 'Cans at nine', ts: 1800000000000 }];
const sayReads = [
  { why: 'in its one form', text: '[' + L1 + ']', read: L1_READ },
  { why: 'an empty list', text: '[]', read: [] },
  { why: 'answering a line', text: '[{"id":"' + LINE(2) + '","re":"' + LINE(1) + '","text":"Yes","ts":5}]', read: [{ id: LINE(2), re: LINE(1), text: 'Yes', ts: 5 }] },
  { why: 'ts written with a point', text: '[{"id":"' + LINE(1) + '","text":"Cans at nine","ts":1800000000000.0}]', read: L1_READ },
  { why: 'ts written with an exponent', text: '[{"id":"' + LINE(1) + '","text":"Cans at nine","ts":1.8e12}]', read: L1_READ },
  { why: 'a repeated key: the last, in both', text: '[{"id":"' + LINE(1) + '","text":"old","text":"Cans at nine","ts":1800000000000}]', read: L1_READ },
  { why: 'line breaks and a tab', text: '[{"id":"' + LINE(1) + '","text":"a\\nb\\tc","ts":1}]', read: [{ id: LINE(1), text: 'a\nb\tc', ts: 1 }] },
  { why: '2,000 characters, four bytes each', text: '[{"id":"' + LINE(1) + '","text":"' + '\u{1F6D2}'.repeat(2000) + '","ts":1}]', read: [{ id: LINE(1), text: '\u{1F6D2}'.repeat(2000), ts: 1 }] },
  { why: '2,001 characters', text: '[{"id":"' + LINE(1) + '","text":"' + 'a'.repeat(2001) + '","ts":1}]', read: null },
  { why: 'an empty line', text: '[{"id":"' + LINE(1) + '","text":"","ts":1}]', read: null },
  { why: 'a control character', text: '[{"id":"' + LINE(1) + '","text":"a\\u0007b","ts":1}]', read: null },
  { why: 'a carriage return', text: '[{"id":"' + LINE(1) + '","text":"a\\rb","ts":1}]', read: null },
  { why: 'an unpaired surrogate', text: '[{"id":"' + LINE(1) + '","text":"a\\ud800b","ts":1}]', read: null },
  { why: 'a key too many', text: '[{"by":"me","id":"' + LINE(1) + '","text":"x","ts":1}]', read: null },
  { why: 'a key named __proto__', text: '[{"__proto__":{"x":1},"id":"' + LINE(1) + '","text":"x","ts":1}]', read: null },
  { why: 'a key missing', text: '[{"id":"' + LINE(1) + '","text":"x"}]', read: null },
  { why: 'an id in capitals', text: '[{"id":"' + 'AB'.repeat(16) + '","text":"x","ts":1}]', read: null },
  { why: 'an answer to no line id', text: '[{"id":"' + LINE(1) + '","re":"nope","text":"x","ts":1}]', read: null },
  { why: 're written as null', text: '[{"id":"' + LINE(1) + '","re":null,"text":"x","ts":1}]', read: null },
  { why: 'text that is not words', text: '[{"id":"' + LINE(1) + '","text":5,"ts":1}]', read: null },
  { why: 'a time that is not whole', text: '[{"id":"' + LINE(1) + '","text":"x","ts":1.5}]', read: null },
  { why: 'a time before 1970', text: '[{"id":"' + LINE(1) + '","text":"x","ts":-1}]', read: null },
  { why: 'a time past 2^53 - 1', text: '[{"id":"' + LINE(1) + '","text":"x","ts":9007199254740992}]', read: null },
  { why: 'one good line beside a bad one', text: '[' + L1 + ',{"id":"01","text":"x","ts":1}]', read: null },
  { why: 'not a list', text: '{"id":"x"}', read: null },
  { why: 'null', text: 'null', read: null },
];
for (const r of sayReads) {
  let got = null;
  try { got = chatModule.readList(JSON.parse(r.text)); } catch (_e) { got = null; }
  if (JSON.stringify(got && got.map(chatModule.lineJson)) !== JSON.stringify(r.read)) throw new Error(`the website reads "${r.why}" otherwise: ${JSON.stringify(got)}`);
}

const out = {
  _purpose: 'The organisation notes of one delivery (docs/design/organisations.md, rung 2), built and signed by the website (scripts/gen-org-note-fixture.mjs). Both apps take these texts through their arrival rules and must reach `expect`. Never regenerate it to make a test pass.',
  org: orgId,
  now,
  keys: { a: Buffer.from(a.pub).toString('base64'), b: Buffer.from(b.pub).toString('base64') },
  expect,
  notes,
  answers: {
    _purpose: 'Rung 3e: notes carrying answers (the rsvp light item) after the notes above, each taken by the receiving app through its arrival rule and the answers\' rule (crates/humanity-protocol/src/org_answers.rs, web/shared/org-answers.js); `expect` is what each keeps, written by hand in the generator. `reads`: the strict reader\'s cases, each a JSON text both apps read.',
    event: EVENT,
    keys: { c: Buffer.from(c.pub).toString('base64'), d: Buffer.from(d.pub).toString('base64') },
    notes: answerNotes,
    expect: answersExpect,
    reads,
  },
  say: {
    _purpose: 'Rung 3g: notes carrying an organisation\'s chat lines (the say light item) after the answers above, each taken by the receiving app through its arrival rule and the chat\'s rule (crates/humanity-protocol/src/org_chat.rs, web/shared/org-chat.js); `expect` is what each keeps, oldest first, written by hand in the generator. `reads`: the strict reader\'s cases, each a JSON text both apps read (a text the desktop\'s JSON reader refuses reads as refused).',
    notes: sayNotes,
    expect: sayExpect,
    reads: sayReads,
  },
};
const path = join(REPO, 'scripts', 'tests', 'fixtures', 'org-note-v1.json');
writeFileSync(path, JSON.stringify(out, null, 1) + '\n');
console.log(`wrote ${path}: ${notes.length} notes, ${answerNotes.length} with answers, ${sayNotes.length} with lines`);
