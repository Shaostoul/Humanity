// My own events between my own devices on the website (docs/design/organisations.md section 8c.6,
// rung 3b, 2026-12-14).
//
// Run: node --test scripts/tests/calendar-notes-web.test.js   (in `just rig-tests`)
//
// Until this rung my events stayed in the browser that made them (and before rung 3a they rode the
// chat's old device-to-device "Sync" bundle in plain localStorage). Now each change goes to my other
// devices exactly as my own tasks do (docs/design/tasks.md sections 2 to 4): an ordinary signed,
// sealed DM from me to me, `[[hum:cal:v1]]{"events":[...]}`, into my own mailbox; my other devices
// merge it. web/shared/calendar-mine.js is the website's half (isNote, noteTexts, parseNote, the
// `unsent` and `hw` lists of its sealed record, and the driver notesOn), the twin of
// src/gui/calendar_mine.rs and src/engine/calendar_notes.rs.
//
// The devices here run calendar-mine.js as calendar.html loads it, each in a context of its own
// (node:vm), with the REAL /chat/pq.js (its `import(` of the vendored noble bundle pointed at the
// same bundle): the identity is real, and the notes are really signed and sealed. The relay is a
// stand-in that keeps one mailbox per key and answers `dm_fetch` with `dm_batch` (the ref echoed)
// and a put with `dm_new` to each socket of the key. HOS_WEB_DIR points the test at another copy
// of web/ (used to see each test red).
//
// What it proves:
//  1. The note is the desktop's, byte for byte (scripts/tests/fixtures/calendar-note-v1.json, which
//     src/gui/calendar_mine_tests.rs holds the desktop to), packing included; the sealed text with
//     the ids waiting to go is the desktop's too; the marker is the desktop's and Chat's.
//  2. Notes read as the shared fixture says (strict JSON, exactly `events`, each record exactly the
//     event's fields, none null, then the record's rules).
//  3. The words never reach a server: making and deleting an event sends only sealed `dm_put`s to
//     my own mailbox, and no frame holds a word of it; a change made with no connection waits in the
//     sealed record and goes on the next sign-in, and a page opened again still sends it.
//  4. An event made on one device arrives on my other device, live and from the mailbox, its change
//     and its deletion too; someone else cannot open the note, a calendar note they write to me is
//     dropped, and they cannot sign one as me. Only the events travel: the ticks, the reminder
//     choices and what rang stay.
//  5. BUG-466's rule: the read position moves on live mail only to the very next number, and a
//     note skipped on the way, or after a resync, is fetched.
//  6. The chat never shows a calendar note, whoever sent it (chat-social.js ingestDmControl).
//  7. The Calendar page starts it: one relay session, handed to the organisation engine too; the
//     line saying my events travel (with the 30 days) shows once they are open; saving an event
//     sends its note to me.
//
// Red first, 2026-12-14: see the end of this file for each deliberate break and what it tripped.

'use strict';

const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const vm = require('node:vm');

const ROOT = path.join(__dirname, '..', '..');
const WEB = process.env.HOS_WEB_DIR || path.join(ROOT, 'web');
const F = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'calendar-note-v1.json'), 'utf8'));
const EN = JSON.parse(fs.readFileSync(path.join(ROOT, 'data', 'i18n', 'en.json'), 'utf8'));
const { fakeIdb, calendarPage, settle, fill } = require('./calendar-page-harness.js');
const HOST = 'localhost';
const hex = (u8) => Buffer.from(u8).toString('hex');

// ── The vendored noble bundle and the people ────────────────────────────

let NOBLE = null;
async function noble() {
  if (NOBLE) return NOBLE;
  const src = fs.readFileSync(path.join(WEB, 'shared', 'vendor', 'noble-pq.bundle.js'));
  NOBLE = await import('data:text/javascript;base64,' + Buffer.from(src).toString('base64'));
  return NOBLE;
}

// A person from a 32-byte seed: the Dilithium3 identity as the relay derives it, and the Kyber768
// pair every device derives from the same seed (as scripts/tests/tasks-mine-web.test.js).
async function person(fill) {
  const n = await noble();
  const seed = new Uint8Array(32).fill(fill);
  const dilSeed = n.blake3.create({ context: new TextEncoder().encode('hum/dilithium3/v1'), dkLen: 32 }).update(seed).digest();
  const kp = n.ml_dsa65.keygen(dilSeed);
  const kseed = n.blake3.create({ context: new TextEncoder().encode('hum/kyber768/v1'), dkLen: 64 }).update(seed).digest();
  const kem = n.ml_kem768.keygen(kseed);
  return { seed, sk: kp.secretKey, key: hex(kp.publicKey), kyberPub: Buffer.from(kem.publicKey).toString('base64'), kyberSecret: kem.secretKey };
}
const idsOf = (p) => ({ me: p.key, dilithiumSecret: p.sk, kyberPublicB64: p.kyberPub, kyberSecret: p.kyberSecret });

// ── The relay stand-in and the sessions ─────────────────────────────────

/** One mailbox per key; every session of a key hears its live mail. */
function fakeRelay() {
  const boxes = new Map();
  const sessions = [];
  let nextId = 1;
  const relay = {
    sessions,
    box: (key) => { if (!boxes.has(key)) boxes.set(key, []); return boxes.get(key); },
    /** A put from `from` (as the relay takes it): kept in the recipient's box, heard live unless `quiet`. */
    put(frame, quiet = false) {
      const row = { id: nextId++, from: frame.from, content: frame.content };
      relay.box(frame.to).push(row);
      if (!quiet) for (const s of sessions) if (s.key === frame.to && s.state.status === 'bound') s.hear({ type: 'dm_new', id: row.id, from: row.from, content: row.content });
      return row;
    },
  };
  return relay;
}

/** A /shared/relay-session.js session's surface (state, send, subscribe), on the relay stand-in. */
function fakeSession(relay, key) {
  const subs = new Set();
  const s = {
    key,
    state: { status: 'idle' },
    sent: [],
    send(frame) {
      if (s.state.status !== 'bound') return false;
      const f = JSON.parse(JSON.stringify(frame));
      s.sent.push(f);
      if (f.type === 'dm_put') relay.put({ ...f, from: key }, s.quietPuts);
      if (f.type === 'dm_fetch' && !s.holdFetch) {
        const rows = relay.box(key).filter((r) => r.id > f.after_id);
        setImmediate(() => s.hear({ type: 'dm_batch', ref: f.ref, messages: rows, done: true }));
      }
      return true;
    },
    subscribe(fn) { subs.add(fn); return () => subs.delete(fn); },
    bind() { s.state.status = 'bound'; for (const fn of [...subs]) fn({ type: 'state' }, s.state); },
    drop() { s.state.status = 'closed'; for (const fn of [...subs]) fn({ type: 'state' }, s.state); },
    hear(msg) { for (const fn of [...subs]) fn({ type: 'frame', msg }, s.state); },
  };
  relay.sessions.push(s);
  return s;
}

// ── A device: calendar-mine.js as calendar.html loads it, with the real pq.js ──

async function device(who, relay, { idb = fakeIdb(), bind = true } = {}) {
  const n = await noble();
  const ctx = {
    console: { log() {}, warn() {}, error() {}, info() {}, debug() {} },
    crypto: globalThis.crypto, TextEncoder, TextDecoder, btoa, atob, setTimeout, clearTimeout, setImmediate,
    __testImport: async (spec) => {
      if (spec !== '/shared/vendor/noble-pq.bundle.js') throw new Error('no module ' + spec);
      return n;
    },
  };
  ctx.window = ctx;
  ctx.self = ctx;
  vm.createContext(ctx);
  const run = (rel, rewrite) => {
    let src = fs.readFileSync(path.join(WEB, rel), 'utf8');
    if (rewrite) src = rewrite(src);
    vm.runInContext(src, ctx, { filename: rel });
  };
  run('chat/pq.js', (s) => s.replace(/\bimport\(/g, '__testImport('));
  for (const rel of ['shared/calendar-event.js', 'shared/calendar-remind.js', 'shared/calendar-mine.js', 'shared/mine-tasks.js', 'shared/strict-json.js']) run(rel);
  const M = ctx.HosCalendarMine;
  const store = await M.openStore(who.key, await M.keyFromSeed(who.seed), idb);
  await store.load();
  const session = fakeSession(relay, who.key);
  const changes = [];
  const notes = M.notesOn(store, { session, ids: idsOf(who), host: HOST, onChange: () => changes.push(Date.now()) });
  if (bind) session.bind();
  await quiet();
  return { ctx, M, store, session, notes, changes, idb };
}

/** Let the stand-ins' turns and the real crypto run out. Enough for a check that something did
 *  NOT happen; a check that something ARRIVED waits for it with arrived() instead. */
async function quiet() {
  for (let i = 0; i < 6; i++) await new Promise((r) => setTimeout(r, 15));
}

/** Wait until `cond()` holds, up to 10 s, for a check that something arrived: the real ML-KEM opens
 *  and signature checks can outlast quiet()'s 90 ms on a loaded machine (2026-12-14: "fetched after
 *  the resync" read null once in a full rig-tests run beside a build, and passed alone). The assert
 *  after it still decides, with its own words. `cond` may be async (a re-read of the stored copy). */
async function arrived(cond, ms = 10000) {
  const end = Date.now() + ms;
  while (!(await cond()) && Date.now() < end) await new Promise((r) => setTimeout(r, 10));
}

/** One of my own events: timed, at the garden, with a reminder. */
function garden(id, title) {
  return { id: id.repeat(32), title, at: 1797703200000, until: 1797710400000, place: 'Allotment 14, Mill Lane', details: 'Bring the seedling trays', remind: 60 };
}

/** Open a dm_put with `who`'s keys, through the one strict DM reader: the inner payload, verified. */
async function openPut(dev, who, put) {
  const S = dev.ctx.HosStrictJson;
  const env = S.dmEnvelope(put.content);
  const innerJson = await dev.ctx.pqDmOpen(who.kyberSecret, env.ek, env.nonce, env.ct);
  if (!innerJson) return null;
  const read = await S.dmVerify(innerJson, (pub, msg, sig) => dev.ctx.pqVerifyMessage(pub, msg, sig));
  return read.ok ? read.inner : null;
}

function nativeMarker() {
  const src = fs.readFileSync(path.join(ROOT, 'src', 'net', 'dm_pq.rs'), 'utf8');
  const m = src.match(/pub const CTL_CAL: &str = "([^"]+)";/);
  assert.ok(m, 'src/net/dm_pq.rs declares CTL_CAL');
  return m[1];
}
function chatMarker() {
  const src = fs.readFileSync(path.join(WEB, 'chat', 'crypto.js'), 'utf8');
  const m = src.match(/const CTL_CAL = '([^']+)';/);
  assert.ok(m, 'web/chat/crypto.js declares CTL_CAL');
  return m[1];
}

// ── 1. The desktop's bytes ───────────────────────────────────────────────

test('the note is the desktop\'s, byte for byte, with its marker and Chat\'s', () => {
  const M = require(path.join(WEB, 'shared', 'calendar-mine.js'));
  assert.equal(F.marker, M.CTL_CAL);
  assert.equal(nativeMarker(), M.CTL_CAL, 'the desktop\'s marker');
  assert.equal(chatMarker(), M.CTL_CAL, 'Chat\'s marker');
  assert.equal(F.note_text_max, require(path.join(WEB, 'shared', 'mine-tasks.js')).NOTE_TEXT_MAX);
  assert.deepEqual(M.noteTexts(F.records), [F.text], 'one note, the desktop\'s bytes');
  assert.deepEqual(M.parseNote(F.text), F.records, 'and it reads back whole');
  const texts = M.noteTexts(F.pack.records);
  assert.deepEqual(texts, F.pack.texts, 'packed as the desktop packs them, counted in bytes');
  assert.ok(texts.every((t) => Buffer.byteLength(t, 'utf8') <= F.note_text_max), 'every note within the limit');
  assert.deepEqual(texts.flatMap((t) => M.parseNote(t)), F.pack.records, 'every record carried once, in order');
  assert.equal(M.bodyText(F.body_parts.events, { unsent: F.body_parts.unsent }), F.body, 'the sealed text with the ids waiting to go');
  assert.ok(M.isNote(F.marker + 'anything') && !M.isNote('I wrote ' + F.marker + ' in a message'));
});

test('calendar notes read as the shared fixture says', () => {
  const M = require(path.join(WEB, 'shared', 'calendar-mine.js'));
  assert.ok(F.notes.length >= 15, 'the fixture\'s cases are all here');
  for (const n of F.notes) assert.deepEqual(M.parseNote(n.text), n.records, n.name);
});

// ── 3. The words never reach a server ────────────────────────────────────

test('the words never reach a server: only sealed notes to my own mailbox, kept until they go', async () => {
  const me = await person(51);
  const relay = fakeRelay();
  const idb = fakeIdb();
  const laptop = await device(me, relay, { idb });
  laptop.session.sent.length = 0;

  assert.ok(laptop.store.saveEvent(garden('a', 'Plant the leeks'), 1000));
  await laptop.store.save();
  await laptop.notes.sendKept();
  assert.ok(laptop.store.remove('a'.repeat(32), 2000));
  await laptop.store.save();
  await laptop.notes.sendKept();
  await quiet();
  const out = laptop.session.sent;
  assert.equal(out.length, 2, 'one note a change');
  for (const f of out) {
    const text = JSON.stringify(f);
    for (const word of ['leeks', 'Allotment', 'Mill Lane', 'seedling', 'trays', 'remind', 'events']) assert.ok(!text.includes(word), `a frame carries ${word}`);
    assert.equal(f.type, 'dm_put', 'only sealed notes go out');
    assert.equal(f.to, me.key, 'to my own mailbox only');
    assert.equal(JSON.parse(f.content).v, 2, 'a sealed v2 envelope');
  }
  const first = await openPut(laptop, me, out[0]);
  assert.equal(first.from, me.key);
  assert.equal(first.to, me.key);
  const [rec] = laptop.M.parseNote(first.text);
  assert.equal(rec.title, 'Plant the leeks');
  assert.equal(rec.place, 'Allotment 14, Mill Lane');
  const gone = laptop.M.parseNote((await openPut(laptop, me, out[1])).text);
  assert.deepEqual(Object.keys(gone[0]).sort(), ['deleted', 'id', 'updated_at'], 'a deletion carries no words');
  assert.deepEqual([...laptop.store.unsent], [], 'the marks cleared once they went');
  const stored = JSON.stringify([...idb.dbs.get('humanity_dms').get('meta').values()]);
  assert.ok(!stored.includes('leeks') && !stored.includes(me.key), 'the stored bytes hold no word of it');

  // No connection: kept in the sealed record, and sent on the next sign-in, even by a page opened again.
  laptop.session.drop();
  assert.ok(laptop.store.saveEvent(garden('b', 'Cart day'), 3000));
  await laptop.store.save();
  assert.equal(await laptop.notes.sendKept(), false, 'nothing goes with no connection');
  assert.deepEqual([...laptop.store.unsent], ['b'.repeat(32)], 'it waits');
  const again = await device(me, relay, { idb, bind: false });
  assert.deepEqual([...again.store.unsent], ['b'.repeat(32)], 'a page opened again still knows it waits');
  again.session.bind();
  await quiet();
  await arrived(() => again.session.sent.filter((f) => f.type === 'dm_put').length >= 1 && again.store.unsent.length === 0);
  const puts = again.session.sent.filter((f) => f.type === 'dm_put');
  assert.equal(puts.length, 1, 'it went on the sign-in');
  assert.equal(again.M.parseNote((await openPut(again, me, puts[0])).text)[0].title, 'Cart day');
  assert.deepEqual([...again.store.unsent], [], 'and the mark cleared');
});

test('two open pages lose no waiting change: a page that never touches the marks writes them back as it found them', async () => {
  const me = await person(57);
  const relay = fakeRelay();
  const idb = fakeIdb();
  const cal = await device(me, relay, { idb, bind: false });
  const M = cal.M;
  const reread = async () => { const s = await M.openStore(me.key, await M.keyFromSeed(me.seed), idb); await s.load(); return [...s.unsent]; };
  // The chat tab keeps my events too (it saves what rang), and never sends.
  const chat = await M.openStore(me.key, await M.keyFromSeed(me.seed), idb);
  await chat.load();
  assert.ok(cal.store.saveEvent(garden('a', 'Waits for a connection'), 1000));
  await cal.store.save();
  chat.noteRang({ cal: 'mine', event: 'a'.repeat(32), n: 0, start: 5 });
  await chat.save();
  assert.deepEqual(await reread(), ['a'.repeat(32)], 'the chat tab\'s save kept the waiting id');
  cal.session.bind();
  await quiet();
  await arrived(async () => (await reread()).length === 0);
  assert.deepEqual(await reread(), [], 'it went on the sign-in');
  chat.noteRang({ cal: 'mine', event: 'a'.repeat(32), n: 1, start: 6 });
  await chat.save();
  assert.deepEqual(await reread(), [], 'and the chat tab, which last read it waiting, does not bring it back');
});

// ── 4. My other device, and nobody else's ────────────────────────────────

test('an event made on one device arrives on my other device and never on anyone else\'s', async () => {
  const me = await person(52);
  const eve = await person(53);
  const relay = fakeRelay();
  const laptop = await device(me, relay);
  const phone = await device(me, relay);
  const evesPhone = await device(eve, relay);
  const id = 'a'.repeat(32);

  // Live: the phone is signed in while the laptop sends.
  assert.ok(laptop.store.saveEvent(garden('a', 'Renew the passport'), 1000));
  await laptop.store.save();
  await laptop.notes.sendKept();
  await quiet();
  await arrived(() => (phone.store.get(id) || {}).title === 'Renew the passport' && phone.changes.length > 0);
  assert.equal((phone.store.get(id) || {}).title, 'Renew the passport', 'my phone has it');
  assert.ok(phone.changes.length > 0, 'and the page was told to draw again');
  assert.equal(evesPhone.store.get(id), null, 'not Eve\'s');
  assert.equal(phone.session.sent.filter((f) => f.type === 'dm_put').length, 0, 'what arrived is not sent back');

  // Its change, then its deletion.
  assert.ok(laptop.store.saveEvent(garden('a', 'Renew the passport at the post office'), 2000));
  await laptop.store.save();
  await laptop.notes.sendKept();
  await quiet();
  await arrived(() => (phone.store.get(id) || {}).title === 'Renew the passport at the post office');
  assert.equal(phone.store.get(id).title, 'Renew the passport at the post office', 'the change too');
  assert.ok(laptop.store.remove(id, 3000));
  await laptop.store.save();
  await laptop.notes.sendKept();
  await quiet();
  await arrived(() => phone.store.get(id) === null);
  assert.equal(phone.store.get(id), null, 'the deletion reached my phone too');
  assert.ok(phone.store.record(id).deleted, 'kept as its marker');

  // From the mailbox: a tablet that was off reads all of it on its sign-in, and the first note again
  // cannot bring the event back.
  const tablet = await device(me, relay);
  await arrived(() => tablet.store.hw[HOST] === relay.box(me.key).length);
  assert.equal(tablet.store.get(id), null, 'read from my mailbox in order: deleted');
  assert.ok(tablet.store.record(id) && tablet.store.record(id).deleted);
  assert.equal(tablet.store.hw[HOST], relay.box(me.key).length, 'the read position is past what it read');

  // Eve cannot open my note.
  const put = laptop.session.sent.find((f) => f.type === 'dm_put');
  assert.equal(await openPut(evesPhone, eve, put), null, 'someone else cannot open it');
  // A calendar note Eve seals to my key is dropped unread.
  const evesText = laptop.M.noteTexts([{ ...garden('e', 'Planted by Eve'), updated_at: 9 }])[0];
  assert.equal(laptop.M.parseNote(evesText).length, 1, 'her note reads: only who sent it keeps it out');
  const evePut = await evesPhone.ctx.HosMineTasks.sealSelfNote(evesText, 9, { me: eve.key, dilithiumSecret: eve.sk, kyberPublicB64: me.kyberPub });
  relay.put({ ...evePut, to: me.key, from: eve.key });
  await quiet();
  assert.equal(phone.store.record('e'.repeat(32)), null, 'a calendar note from someone else changes nothing');
  // And she cannot sign one as me: the signature check refuses it.
  const forged = await evesPhone.ctx.HosMineTasks.sealSelfNote(evesText, 10, { me: me.key, dilithiumSecret: eve.sk, kyberPublicB64: me.kyberPub });
  relay.put({ ...forged, from: eve.key });
  await quiet();
  assert.equal(phone.store.record('e'.repeat(32)), null, 'a note signed by someone else as me changes nothing');
});

test('only the events travel: the ticks, the reminder choices and what rang stay on each device', async () => {
  const me = await person(54);
  const relay = fakeRelay();
  const laptop = await device(me, relay);
  const phone = await device(me, relay);
  const org = '1'.repeat(64);
  const ev = 'c'.repeat(32);
  laptop.session.sent.length = 0;
  laptop.store.setShown(org, false);
  assert.ok(laptop.store.setOrgRemind(org, ev, 10));
  laptop.store.noteRang({ cal: org, event: ev, n: 0, start: 5 });
  await laptop.store.save();
  await laptop.notes.sendKept();
  assert.equal(laptop.session.sent.length, 0, 'a tick, a reminder choice or a ring sends nothing');

  assert.ok(laptop.store.saveEvent(garden('a', 'Cart day'), 1000));
  await laptop.store.save();
  await laptop.notes.sendKept();
  await quiet();
  await arrived(() => laptop.session.sent.length > 0 && phone.store.get('a'.repeat(32)));
  const text = (await openPut(laptop, me, laptop.session.sent[0])).text;
  assert.deepEqual(Object.keys(JSON.parse(text.slice(laptop.M.CTL_CAL.length))), ['events'], 'the note holds events alone');
  assert.ok(!text.includes(org), 'no organisation\'s id rides in it');
  assert.ok(phone.store.get('a'.repeat(32)), 'the event arrived');
  assert.ok(phone.store.shows(org), 'the phone\'s ticks are its own');
  assert.equal(phone.store.orgRemindOf(org, ev), undefined, 'its reminder choices too');
  assert.ok(!phone.store.hasRung({ cal: org, event: ev, n: 0, start: 5 }), 'and what rang there');
});

// ── 5. BUG-466 ───────────────────────────────────────────────────────────

test('BUG-466: a note skipped on the way, or after a resync, is fetched, and the read position never passes it', async () => {
  const me = await person(55);
  const relay = fakeRelay();
  const laptop = await device(me, relay);
  const phone = await device(me, relay);
  // A note the phone's socket never heard (it fell behind the relay's broadcast channel).
  laptop.session.quietPuts = true;
  assert.ok(laptop.store.saveEvent(garden('a', 'Skipped on the way'), 1000));
  await laptop.store.save();
  await laptop.notes.sendKept();
  laptop.session.quietPuts = false;
  await quiet();
  assert.equal(phone.store.get('a'.repeat(32)), null, 'not heard');
  const hw = phone.store.hw[HOST] || 0;
  // The next one is heard live: one past the read position, so the mailbox is read again first.
  assert.ok(laptop.store.saveEvent(garden('b', 'Heard live'), 2000));
  await laptop.store.save();
  await laptop.notes.sendKept();
  await quiet();
  await arrived(() => phone.store.get('b'.repeat(32)) && phone.store.get('a'.repeat(32)) && phone.store.hw[HOST] === hw + 2);
  assert.ok(phone.store.get('b'.repeat(32)), 'the live note was taken');
  assert.ok(phone.store.get('a'.repeat(32)), 'and the skipped one fetched');
  assert.equal(phone.store.hw[HOST], hw + 2, 'the read position past both, and never past one unread');

  // A resync: the last note, which no later one would reveal, is fetched.
  laptop.session.quietPuts = true;
  assert.ok(laptop.store.saveEvent(garden('c', 'The last note'), 3000));
  await laptop.store.save();
  await laptop.notes.sendKept();
  laptop.session.quietPuts = false;
  await quiet();
  assert.equal(phone.store.get('c'.repeat(32)), null);
  phone.session.hear({ type: 'resync' });
  await quiet();
  await arrived(() => phone.store.get('c'.repeat(32)));
  assert.ok(phone.store.get('c'.repeat(32)), 'fetched after the resync');
});

// ── 6. The chat never shows one ──────────────────────────────────────────

test('the chat swallows a calendar note, whoever sent it', async () => {
  const src = fs.readFileSync(path.join(WEB, 'chat', 'chat-social.js'), 'utf8').replace(/\r\n/g, '\n');
  const at = src.indexOf('async function ingestDmControl(inner)'), start = src.indexOf('function isUnknownNote(inner)');
  assert.ok(start >= 0 && at > start, 'chat-social.js has ingestDmControl after what it asks');
  const end = src.indexOf('\n}\n', at);
  const ctx = {
    CTL_PERMIT: '[[hum:permit:v1]]', CTL_TASK: '[[hum:task:v1]]', CTL_ORG: '[[hum:org:v1]]', CTL_FILES: '[[hum:files:v1]]',
    CTL_CAL: chatMarker(),
    CTL_FOLLOW: '[[hum:follow]]', CTL_UNFOLLOW: '[[hum:unfollow]]', CTL_FRIEND_CERT: '[[hum:friend-cert]]',
    window: {}, myKey: 'me',
  };
  vm.createContext(ctx);
  vm.runInContext(src.slice(start, end + 3), ctx);
  assert.equal(await ctx.ingestDmControl({ text: F.text, from: 'me', to: 'me' }), true, 'my own note is consumed');
  assert.equal(await ctx.ingestDmControl({ text: F.text, from: 'someone', to: 'me' }), true, 'one from anyone else is consumed too, never shown');
  assert.equal(await ctx.ingestDmControl({ text: 'hello', from: 'someone', to: 'me' }), false, 'an ordinary message is not');
  // Both of the chat's ways in (live mail and a mailbox page) pass through it before the store.
  const app = fs.readFileSync(path.join(WEB, 'chat', 'app.js'), 'utf8');
  assert.ok((app.match(/ingestDmControl\(/g) || []).length >= 2, 'app.js screens live mail and mailbox pages');
});

// ── 7. The Calendar page starts it ───────────────────────────────────────

test('the Calendar page starts it: one session, shared with the organisation engine; the line; a save sends', async () => {
  const me = await person(56);
  const relay = fakeRelay();
  const sessions = [];
  const engineStarts = [];
  const engine = {
    subscribe() {}, start: async (o) => { engineStarts.push(o); }, me: async () => null, keepsHere: async () => true, moveHere() {},
  };
  const n = await noble();
  const page = await calendarPage(fakeIdb(), {
    me: me.key,
    engine,
    identityObject: { dilithiumPublicHex: me.key, dilithiumSecret: me.sk },
    extra: {
      getPqDmKeys: async () => ({ kyberPublicB64: me.kyberPub, kyberSecret: me.kyberSecret }),
      createRelaySession: (opts) => { const s = fakeSession(relay, me.key); s.opts = opts; s.start = () => { s.started = true; s.bind(); }; sessions.push(s); return s; },
      __testImport: async () => n,
    },
    pq: true,
  });
  await quiet();
  assert.equal(sessions.length, 1, 'one relay session');
  assert.ok(sessions[0].started, 'which the page starts');
  assert.equal(engineStarts.length, 1);
  assert.equal(engineStarts[0] && engineStarts[0].session, sessions[0], 'handed to the organisation engine');
  assert.equal(page.el('cal-travel').hidden, false, 'the line saying my events travel shows');
  assert.ok(/30 days/.test(EN.calendar.travel), 'and it says what a device away longer misses');
  const html = fs.readFileSync(path.join(WEB, 'pages', 'calendar.html'), 'utf8');
  assert.ok(html.includes('id="cal-travel"') && html.includes('data-i18n="calendar.travel"'), 'by key');
  const order = ['/shared/calendar-mine.js', '/shared/mine-tasks.js', '/shared/relay-session.js', '/shared/strict-json.js', '/pages/calendar-app.js'];
  const at = order.map((s) => html.indexOf(s));
  assert.ok(at.every((i) => i > 0), 'the page loads mine-tasks.js and the session');
  assert.equal((html.match(/\/shared\/mine-tasks\.js/g) || []).length, 1, 'once');

  sessions[0].sent.length = 0;
  page.run('openAddEvent("2026-05-02")');
  fill(page, { 'ef-title': 'Seed swap', 'ef-place': 'Library' });
  await page.run('saveEvent()');
  await settle();
  await quiet();
  await arrived(() => sessions[0].sent.some((f) => f.type === 'dm_put') && page.run('store.unsent').length === 0);
  const puts = sessions[0].sent.filter((f) => f.type === 'dm_put');
  assert.equal(puts.length, 1, 'saving an event sends its note');
  assert.equal(puts[0].to, me.key, 'to me');
  assert.ok(!JSON.stringify(puts[0]).includes('Seed swap'), 'sealed');
  assert.deepEqual([...page.run('store.unsent')], [], 'and its mark cleared');
});

// Red first, 2026-12-14, each by a deliberate break of the real file (run, then restored byte for
// byte), what it tripped:
//  - noteTexts packing the field "event": "one note, the desktop's bytes".
//  - parseNote without its "none written null" check: "a field written null leaves its record out".
//  - bodyText leaving "unsent" out: "the sealed text with the ids waiting to go".
//  - notesOn sending the note's text unsealed: "a frame carries leeks".
//  - the record's "unsent" not read back: "one note a change" (the deletion's mark, taken in by a
//    save of the live mail before it, was lost with it).
//  - openSelfNote (mine-tasks.js) without its from = to = me check: "a calendar note from someone
//    else changes nothing".
//  - notesOn sending the whole sealed body (ticks and all) as the note: "my phone has it" (the
//    strict reader refused it) and, in its own test, "the note holds events alone".
//  - live mail moving the read position past a gap, with no fetch: "and the skipped one fetched".
//  - `resync` not handled: "fetched after the resync".
//  - chat-social.js without its CTL_CAL line: "my own note is consumed".
//  - calendar-app.js starting the engine without the page's session: "handed to the organisation
//    engine".
//  - takeUnsent keeping only this page's own list: "a page opened again still knows it waits" and
//    "the chat tab's save kept the waiting id".
// (scripts/tests/p2p-sync-own-devices.test.js has the calendar-out breaks.)
