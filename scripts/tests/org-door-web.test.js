// The organisation door on the website (rung 0, 2026-12-09; docs/reference/research/2026-12-08-org-round8/
// design.md D1 to D5 and D10): web/shared/org-door.js gives the answers the desktop's
// src/gui/org_door.rs gives (its tests are src/gui/org_door_tests.rs, the same cases), and
// web/shared/org-store.js keeps the copy in IndexedDB as bytes.
//
// Run: node --test scripts/tests/org-door-web.test.js
//
// Each test was seen failing once on purpose; the red message is at the test.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const REPO = path.join(__dirname, '..', '..');
const FIXTURE = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'org-pass-v1.json'), 'utf8'));
const { chatPage } = require('../lib/chat-pq-page.js');
const vm = require('node:vm');
const enc = new TextEncoder();
const hex = (u8) => Buffer.from(u8).toString('hex');

async function deps() {
  const imp = (...p) => import(pathToFileURL(path.join(REPO, ...p)).href);
  const [noble, org, mail, door, store] = await Promise.all([
    imp('web', 'shared', 'vendor', 'noble-pq.bundle.js'), imp('web', 'shared', 'org-log.js'), imp('web', 'shared', 'org-mail.js'),
    imp('web', 'shared', 'org-door.js'), imp('web', 'shared', 'org-store.js'),
  ]);
  const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
  const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
  return { noble, org, mail, door, store, blake3, pqVerify, d: { blake3, pqVerify } };
}

/** A person from a 32-byte seed, derived the way /chat/pq.js pqDeriveIdentity derives (and the
 *  desktop's derive_dilithium_seed): their keys, serial and tag keys, and a deterministic signer. */
function who(x, n) {
  const seed = new Uint8Array(32).fill(n);
  const dil = x.noble.blake3.create({ context: enc.encode('hum/dilithium3/v1'), dkLen: 32 }).update(seed).digest();
  const kp = x.noble.ml_dsa65.keygen(dil);
  return { seed, pub: kp.publicKey, hex: hex(kp.publicKey), keys: x.door.passKeys(seed, x.noble.blake3), sign: (b) => x.noble.ml_dsa65.sign(b, kp.secretKey, { extraEntropy: false }) };
}

const T0 = 1_800_000_000_000;
const DAY = 20_800;
const AUD = 'united-humanity.us';

/** An organisation's objects, signed the way the page signs (each entry following the heads). */
async function found(x, owner) {
  const roles = x.org.roleBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'roles.json'), 'utf8'))).roles;
  const b = await x.org.buildFounding({ name: 'Cart crew', about: '', directory: 'members', roles }, { authorPublicKey: owner.pub, sign: owner.sign, blake3: x.blake3, createdAt: T0 });
  const log = { org: b.objectId, subs: [b.submission], clock: T0 };
  log.state = async () => (await x.org.fold(log.org, log.subs, log.clock, x.d)).state;
  log.sign = async (by, act) => {
    const st = await log.state();
    log.clock += 1000;
    const e = await x.org.buildEntry(log.org, act, { authorPublicKey: by.pub, sign: by.sign, blake3: x.blake3, createdAt: log.clock, prev: st.heads });
    log.subs.push(e.submission);
    return e.objectId;
  };
  log.invite = (by, w) => log.sign(by, { act: 'invite', who: w.pub, role: x.org.MEMBER, until: log.clock + 86_400_000 });
  log.join = async (by, w, role) => {
    const inv = await log.sign(by, { act: 'invite', who: w.pub, role, until: log.clock + 86_400_000 });
    return log.sign(w, { act: 'accept', invite: inv });
  };
  return log;
}

const pass = (x, issuer, grantee, org, until) =>
  x.door.buildPass(issuer.sign, { aud: AUD, me: issuer.hex, grantee: grantee.hex, serial: x.door.serialOf(issuer.keys, org, grantee.hex, x.noble.blake3), until, today: DAY });

// THE PASS FIXTURE (D1; v16: passes stay hedged). The serial, the serial of `all`, the tag and the
// signed text are the desktop's byte for byte. The pass is minted through the page's PRODUCTION
// signer (/chat/pq.js pqSignMessage in a node:vm page, hedged ML-DSA-65, so no two signatures match):
// it is the desktop's pass byte for byte but for its signature, and it checks here; the desktop's
// frozen pass checks here too. noble's hedged signatures verify under the desktop's ML-DSA
// (crates/humanity-protocol/src/pq_cross_tests.rs noble_signatures_verify_in_rust), so with the
// same text and fields the desktop's check accepts the page's pass. Turns, not passes, are what must
// be deterministic (later rungs).
// Seen red 2026-12-09 with lpTwo writing the lengths little-endian: "the serial is the desktop's".
// Until 2026-12-09 this test signed with `extraEntropy: false`, which production never does, and
// claimed a byte identity the page does not have (the delivery review's hedged signer). Signed by
// the production signer, that claim failed: "the pass is the desktop's, byte for byte" (the
// signatures differ).
test('the org pass fixture: serial, tag and signed text identical; the production signer\'s pass checks', async () => {
  const x = await deps();
  const issuer = who(x, FIXTURE.issuer_master_byte);
  const grantee = who(x, FIXTURE.grantee_master_byte);
  assert.equal(issuer.hex, FIXTURE.issuer);
  assert.equal(grantee.hex, FIXTURE.grantee);
  assert.equal(x.door.serialOf(issuer.keys, FIXTURE.org, grantee.hex, x.noble.blake3), FIXTURE.serial, 'the serial is the desktop\'s');
  assert.equal(x.door.serialOf(issuer.keys, FIXTURE.org, x.door.ALL, x.noble.blake3), FIXTURE.serial_all);
  assert.equal(x.door.tagOf(issuer.keys, FIXTURE.keeping_entry, grantee.hex, x.noble.blake3), FIXTURE.tag);
  assert.equal(x.door.preimage(FIXTURE.aud, issuer.hex, grantee.hex, FIXTURE.serial, FIXTURE.until), FIXTURE.preimage, 'the signed text is the desktop\'s');
  const page = await chatPage(FIXTURE.issuer_master_byte);
  assert.equal(page.me.key, issuer.hex, 'the page holds the fixture\'s issuer');
  const sk = page.fn('myDilithiumSecret');
  const sign = (b) => page.fn('pqSignMessage')(sk, b);
  const text = await x.door.buildPass(sign, { aud: FIXTURE.aud, me: issuer.hex, grantee: grantee.hex, serial: FIXTURE.serial, until: FIXTURE.until, today: FIXTURE.today });
  const theirs = JSON.parse(FIXTURE.pass_text);
  const mine = JSON.parse(text);
  assert.equal(text, FIXTURE.pass_text.replace(theirs.sig, mine.sig), 'the pass is the desktop\'s byte for byte but for its signature');
  assert.deepEqual(await x.door.verifyPass(issuer.hex, grantee.hex, text, FIXTURE.today, x.pqVerify), { aud: FIXTURE.aud, serial: FIXTURE.serial, until: FIXTURE.until }, 'the page\'s pass checks');
  const ok = await x.door.verifyPass(issuer.hex, grantee.hex, FIXTURE.pass_text, FIXTURE.today, x.pqVerify);
  assert.deepEqual(ok, { aud: FIXTURE.aud, serial: FIXTURE.serial, until: FIXTURE.until }, 'the desktop\'s pass checks here');
  // The frozen website pass (web_pass_text) is the one the desktop's fixture test checks.
  assert.ok(await x.door.verifyPass(issuer.hex, grantee.hex, FIXTURE.web_pass_text, FIXTURE.today, x.pqVerify), 'the frozen website pass checks here too');
  assert.equal(FIXTURE.web_pass_text, FIXTURE.pass_text.replace(theirs.sig, JSON.parse(FIXTURE.web_pass_text).sig), 'and is the desktop\'s but for its signature');
});

// Seen red 2026-12-09 with verifyPass skipping the window: "a pass past its day does not check".
test('a pass checks only for its grantee and on its days; minting allows no slack', async () => {
  const x = await deps();
  const issuer = who(x, FIXTURE.issuer_master_byte);
  const other = who(x, 77);
  assert.equal(await x.door.verifyPass(issuer.hex, other.hex, FIXTURE.pass_text, FIXTURE.today, x.pqVerify), null, 'made out to someone else');
  assert.equal(await x.door.verifyPass(issuer.hex, FIXTURE.grantee, FIXTURE.pass_text, FIXTURE.until + 1, x.pqVerify), null, 'a pass past its day does not check');
  assert.equal(await x.door.verifyPass(issuer.hex, FIXTURE.grantee, FIXTURE.pass_text, FIXTURE.until - 188, x.pqVerify), null, 'further ahead than 187 days');
  assert.ok(await x.door.verifyPass(issuer.hex, FIXTURE.grantee, FIXTURE.pass_text, FIXTURE.until - 187, x.pqVerify), '180 days and the 7-day slack');
  assert.equal(await x.door.buildPass(issuer.sign, { aud: AUD, me: issuer.hex, grantee: other.hex, serial: FIXTURE.serial, until: DAY + 181, today: DAY }), null, 'minting allows no slack');
});

// Seen red 2026-12-09 with withPasses returning the text unchanged: "the passes read back".
test('passes ride in the note, and rung 2 still reads it (a note of passes alone too)', async () => {
  const x = await deps();
  const owner = who(x, 1);
  const log = await found(x, owner);
  const carried = [{ pass: '{"v":1}', from: null, to: null }, { pass: '{}', from: 'aa', to: 'bb' }];
  const text = x.door.withPasses(x.mail.noteTexts(log.org, log.subs)[0], carried);
  assert.deepEqual(x.door.passesOf(text), carried, 'the passes read back');
  assert.equal(x.mail.parseNote(text).objects.length, 1, 'rung 2 still reads the note');
  const alone = x.door.withPasses(x.mail.bareNote(log.org), carried);
  assert.equal(x.mail.parseNote(alone).objects.length, 0);
  assert.equal(x.door.passesOf(alone).length, 2);
});

// Seen red 2026-12-09 with `left` always false: "a member who left is not lost".
test('removal loses membership, leaving does not, and the removal keeps them out', async () => {
  const x = await deps();
  const [owner, bo, cy, di] = [who(x, 1), who(x, 2), who(x, 3), who(x, 4)];
  const log = await found(x, owner);
  await log.join(owner, bo, x.org.ADMIN);
  await log.join(owner, cy, x.org.MEMBER);
  const invDi = await log.invite(owner, di);
  const before = await log.state();
  const removal = await log.sign(owner, { act: 'remove', who: bo.pub });
  await log.sign(cy, { act: 'leave' });
  await log.sign(owner, { act: 'withdraw', invite: invDi });
  const after = await log.state();
  assert.deepEqual(x.door.turnedLost(before, after, owner.pub).map(hex), [bo.hex], 'a member who left is not lost');
  assert.equal(x.door.keepingEntries(after, bo.pub)[0], removal, 'the removal keeps Bo out');
  await log.join(owner, bo, x.org.MEMBER);
  assert.equal(x.door.isLost(await log.state(), bo.pub), false, 'a member again');
});

// D3's drop test. Seen red 2026-12-09 with the serial check taken out of gate: "a note of
// organisation Q through R's pass is dropped".
test('the gate takes only the organisation and the members its pass was given for', async () => {
  const x = await deps();
  const [me, bo, cy, di] = [who(x, 1), who(x, 2), who(x, 3), who(x, 4)];
  const r = await found(x, me);
  await r.join(me, bo, x.org.ADMIN);
  await r.join(me, cy, x.org.MEMBER);
  const q = await found(x, bo);
  const rec = x.door.newRecord();
  const g = (rec_, st, org, from, ps, as) => x.door.gate(rec_, as.keys, as.hex, org, st, from.hex, ps, r.clock, x.noble.blake3);
  const st = await r.state();
  const boS = x.door.serialOf(me.keys, r.org, bo.hex, x.noble.blake3);
  assert.equal(g(rec, st, r.org, me, null, me), 'take', 'a self-copy');
  assert.deepEqual(g(rec, await q.state(), q.org, bo, boS, me), ['drop', 'another_org'], 'a note of organisation Q through R\'s pass is dropped');
  assert.equal(g(rec, st, r.org, bo, boS, me), 'take', 'a current member');
  assert.deepEqual(g(rec, st, r.org, bo, null, me), ['drop', 'no_pass']);
  const off = x.door.newRecord();
  off.off.add(x.door.pairKey(r.org, bo.hex));
  assert.deepEqual(g(off, st, r.org, bo, boS, me), ['drop', 'switched_off']);
  await r.sign(me, { act: 'remove', who: cy.pub });
  assert.equal(g(rec, await r.state(), r.org, cy, x.door.serialOf(me.keys, r.org, cy.hex, x.noble.blake3), me), 'drop_mark', 'a lost member\'s note marks its serial');
  await r.sign(bo, { act: 'leave' });
  assert.deepEqual(g(rec, await r.state(), r.org, me, x.door.serialOf(bo.keys, r.org, me.hex, x.noble.blake3), bo), ['drop', 'not_a_member'], 'door notes after leaving are dropped');
  await r.invite(me, di);
  assert.equal(g(rec, await r.state(), r.org, me, x.door.serialOf(di.keys, r.org, me.hex, x.noble.blake3), di), 'take', 'before joining, from the inviter');
});

const rows = (list) => list.map(([serial, org, until, tag]) => ({ serial, org, org_until: until, tag: tag || null }));

// Seen red 2026-12-09 with the tag match skipped: "a row whose tag names nothing held stays".
test('reconciling keeps, clears and writes removal rows by their tags', async () => {
  const x = await deps();
  const [me, bo, cy] = [who(x, 1), who(x, 2), who(x, 3)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.ADMIN);
  await log.join(me, cy, x.org.MEMBER);
  const removal = await log.sign(me, { act: 'remove', who: bo.pub });
  await log.join(me, bo, x.org.MEMBER);
  const b3 = x.noble.blake3;
  const [boS, cyS] = [x.door.serialOf(me.keys, log.org, bo.hex, b3), x.door.serialOf(me.keys, log.org, cy.hex, b3)];
  const rec = x.door.newRecord();
  let orgs = [[log.org, await log.state()]];
  let plan = x.door.reconcile(rec, me.keys, me.hex, orgs, rows([[boS, 'removal', DAY + 100, x.door.tagOf(me.keys, removal, bo.hex, b3)]]), DAY, b3);
  assert.deepEqual(plan.restore, [[boS, 'removal']], 'a stale row cleared by the device holding the undoing');
  plan = x.door.reconcile(rec, me.keys, me.hex, orgs, rows([[boS, 'removal', DAY + 100, '0'.repeat(32)]]), DAY, b3);
  assert.deepEqual(plan.restore, [], 'a row whose tag names nothing held stays');
  assert.ok(plan.blocked.has(boS) && !plan.mint.some(([, w]) => w === bo.hex), 'and no pass is renewed under it');
  const cyOut = await log.sign(me, { act: 'remove', who: cy.pub });
  rec.lost.add(x.door.pairKey(log.org, cy.hex));
  orgs = [[log.org, await log.state()]];
  plan = x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY, b3);
  assert.deepEqual(plan.revoke, [[cyS, 'removal', x.door.tagOf(me.keys, cyOut, cy.hex, b3)]], 'a key that turned lost gets its removal row');
  assert.equal(rec.lost.size, 0, 'written once');
  assert.deepEqual(x.door.planFrames(plan), [{ type: 'cert_revoke', serial: cyS, org: 'removal', tag: x.door.tagOf(me.keys, cyOut, cy.hex, b3) }]);
  plan = x.door.reconcile(rec, me.keys, me.hex, orgs, rows([[cyS, 'removal', DAY + 187, 't']]), DAY, b3);
  assert.deepEqual([plan.restore, plan.revoke], [[], []], 'a row for a member lost here stays');
});

// Seen red 2026-12-09 with `named` never consulted: "at most once for each tag".
test('a dropped note writes one row per keeping entry, never with 4,096 rows, and survives a reload', async () => {
  const x = await deps();
  const [me, bo] = [who(x, 1), who(x, 2)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.ADMIN);
  const removal = await log.sign(me, { act: 'remove', who: bo.pub });
  const orgs = [[log.org, await log.state()]];
  const b3 = x.noble.blake3;
  const s = x.door.serialOf(me.keys, log.org, bo.hex, b3);
  const mark = (r) => { const m = r.marks.get(s) || { org: log.org, who: bo.hex, pending: false, named: [] }; m.pending = true; r.marks.set(s, m); };
  let rec = x.door.newRecord();
  mark(rec);
  const full = Array.from({ length: x.door.ROWS_MAX }, (_, i) => ({ serial: i.toString(16).padStart(32, '0'), org: 'switch', org_until: DAY + 100, tag: null }));
  assert.ok(!x.door.reconcile(rec, me.keys, me.hex, orgs, full, DAY, b3).revoke.some(([z]) => z === s), 'never with 4,096 rows on record');
  mark(rec);
  assert.deepEqual(x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY, b3).revoke, [[s, 'removal', x.door.tagOf(me.keys, removal, bo.hex, b3)]]);
  rec = x.door.recordFromJson(JSON.parse(JSON.stringify(x.door.recordToJson(rec))));
  mark(rec);
  assert.deepEqual(x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY, b3).revoke, [], 'at most once for each tag');
  mark(rec);
  assert.deepEqual(x.door.reconcile(rec, me.keys, me.hex, orgs, rows([[s, 'removal', DAY + 9, 't']]), DAY, b3).revoke, []);
  assert.equal(rec.marks.get(s).pending, false, 'a row there clears the mark');
});

// Seen red 2026-12-09 with `confirmed` never set in switchState: "turned back on by another device".
test('switches follow the rows; passes are renewed and sent again until used', async () => {
  const x = await deps();
  const [me, bo] = [who(x, 1), who(x, 2)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.ADMIN);
  const orgs = [[log.org, await log.state()]];
  const b3 = x.noble.blake3;
  const s = x.door.serialOf(me.keys, log.org, bo.hex, b3);
  const k = x.door.pairKey(log.org, bo.hex);
  const rec = x.door.newRecord();
  let plan = x.door.reconcile(rec, me.keys, me.hex, orgs, rows([[s, 'switch', DAY + 80]]), DAY, b3);
  assert.ok(x.door.isOff(rec, log.org, bo.hex), 'another device\'s switch turns the door off here');
  assert.deepEqual(plan.revoke, [[s, 'switch', null]], 'under 90 days left: withdrawn again');
  x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY, b3);
  assert.ok(!x.door.isOff(rec, log.org, bo.hex), 'turned back on by another device');
  plan = x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY, b3);
  assert.deepEqual(plan.mint, [[log.org, bo.hex, x.door.DAYS]], 'a member with no pass of mine');
  rec.given.set(k, { serial: s, until: DAY + 120, pass: 'p', sentDay: DAY - 3, used: false });
  plan = x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY, b3);
  assert.deepEqual([plan.mint, plan.resend], [[], []], 'sent 3 days ago: not yet');
  rec.given.get(k).sentDay = DAY - 7;
  assert.deepEqual(x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY, b3).resend, [[log.org, bo.hex]], '7 days on, unused: again');
  x.door.used(rec, log.org, bo.hex, s, DAY + 120);
  assert.deepEqual(x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY, b3).resend, [], 'used: not again');
});

// Seen red 2026-12-09 with keepHeld skipping the check: "a pass made out to someone else is not kept".
test('held passes are checked before they are kept, and the daily read comes due', async () => {
  const x = await deps();
  const [ann, me, cy] = [who(x, 1), who(x, 2), who(x, 3)];
  const org = 'a'.repeat(64);
  const rec = x.door.newRecord();
  assert.equal(await x.door.keepHeld(rec, org, ann.hex, me.hex, await pass(x, ann, cy, org, DAY + 30), DAY, x.pqVerify), false, 'a pass made out to someone else is not kept');
  assert.ok(await x.door.keepHeld(rec, org, ann.hex, me.hex, await pass(x, ann, me, org, DAY + 30), DAY, x.pqVerify));
  assert.ok(await x.door.keepHeld(rec, org, ann.hex, me.hex, await pass(x, ann, me, org, DAY + 180), DAY, x.pqVerify));
  assert.equal(x.door.heldFor(rec, org, ann.hex, DAY).until, DAY + 180, 'the later pass stands');
  assert.equal(x.door.heldFor(rec, org, ann.hex, DAY + 181), null);
  const live = { askedAt: 1000, ask: false };
  assert.equal(x.door.readDue({ askedAt: 0 }, 5), true, 'not yet read on this connection');
  assert.equal(x.door.readDue(live, 1000 + x.door.READ_EVERY_MS - 1), false);
  assert.equal(x.door.readDue(live, 1000 + x.door.READ_EVERY_MS), true, 'a connection held for days reads daily');
});

/** A small IndexedDB for node (open, one object store, get, put, delete, and getAll and getAllKeys
 *  over a range), values kept as structured clones the way a browser keeps them; every put is
 *  recorded in `written`. */
const KR = { bound: (lo, hi) => ({ lo, hi }) };
function fakeIdb(written = []) {
  const dbs = new Map();
  const later = (f) => setTimeout(f, 0);
  return {
    open(name) {
      const req = {};
      later(() => {
        let data = dbs.get(name);
        const fresh = !data;
        if (fresh) { data = new Map(); dbs.set(name, data); }
        const db = {
          objectStoreNames: { contains: (s) => data.has(s) },
          createObjectStore: (s) => { data.set(s, new Map()); },
          transaction: (s) => {
            const tx = {};
            const store = data.get(s);
            let open = 0;
            const done = () => { if (--open === 0) later(() => tx.oncomplete && tx.oncomplete()); };
            const op = (f) => { const r = {}; open++; later(() => { r.result = f(); if (r.onsuccess) r.onsuccess(); done(); }); return r; };
            // Keys in range, in key order (IndexedDB orders string keys).
            const within = (r) => [...store.keys()].filter((k) => k >= r.lo && k <= r.hi).sort();
            tx.objectStore = () => ({
              get: (k) => op(() => (store.has(k) ? structuredClone(store.get(k)) : undefined)),
              put: (v, k) => op(() => { store.set(k, structuredClone(v)); written.push([k, v]); return k; }),
              delete: (k) => op(() => { store.delete(k); }),
              getAllKeys: (r) => op(() => within(r)),
              getAll: (r) => op(() => within(r).map((k) => structuredClone(store.get(k)))),
            });
            return tx;
          },
        };
        req.result = db;
        if (fresh && req.onupgradeneeded) req.onupgradeneeded();
        if (req.onsuccess) req.onsuccess();
      });
      return req;
    },
  };
}

// D10's store lines (v16, X5 and section 6: the store's unit is one OBJECT). Seen red 2026-12-09 with
// seal returning `Array.from(ct)`: "the ciphertext is stored as bytes" failed; with askPersist not
// consulting persist(): "persist() answered: granted".
test('the copy is kept in IndexedDB as bytes, larger than localStorage allows, and persist() is asked', async () => {
  const x = await deps();
  const key = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  const db = await x.store.openDb(fakeIdb());
  // An organisation copy of about 12 MB: past the 5 to 10 MB localStorage gives a site, one record
  // per object.
  const org = 'a'.repeat(64);
  const logs = { [org]: Array.from({ length: 1500 }, (_, i) => ({ n: i, payload_b64: 'x'.repeat(8000) })) };
  const plain = enc.encode(JSON.stringify(logs)).length;
  assert.ok(plain > 10 * 1024 * 1024, 'the copy is larger than localStorage allows');
  const plan = x.store.recordsToSave(new Map(), logs, () => 'tag', (s) => String(s.n).padStart(6, '0'));
  const puts = [];
  for (const [part, value] of plan.puts) puts.push([part, await x.store.seal(key, value)]);
  await x.store.putParts(db, 'did:hum:me', puts);
  const back = await x.store.getRange(db, 'did:hum:me', 'o:', KR);
  assert.equal(back.length, 1500, 'every object is a record');
  const box = back[0][1];
  assert.ok(box.ct instanceof Uint8Array && box.iv instanceof Uint8Array, 'the ciphertext is stored as bytes');
  assert.equal(box.ct.byteLength, enc.encode(JSON.stringify({ org, sub: logs[org][0] })).length + 16, 'and is the plaintext and its 16-byte tag, no more');
  const subs = [];
  for (const [, b] of back) subs.push((await x.store.unseal(key, b)).sub);
  assert.deepEqual(subs, logs[org], 'it reads back after a reload, in the order stored');
  const door = x.door.newRecord();
  door.marks.set('ab'.repeat(16), { org: 'o', who: 'w', pending: true, named: ['e1'] });
  await x.store.putPart(db, 'did:hum:me', 'door', await x.store.seal(key, x.door.recordToJson(door)));
  const rec = x.door.recordFromJson(await x.store.unseal(key, await x.store.getPart(db, 'did:hum:me', 'door')));
  assert.deepEqual(rec.marks.get('ab'.repeat(16)).named, ['e1'], 'marks and named tags survive a reload');
  assert.equal(await x.store.getPart(db, 'did:hum:other', 'body'), null, 'parts are kept per identity');
  assert.equal((await x.store.getRange(db, 'did:hum:other', 'o:', KR)).length, 0);
  const answered = await x.store.askPersist({ storage: { persisted: async () => false, persist: async () => true } });
  console.log(`persist() answered: ${answered}`);
  assert.equal(answered, 'granted', 'persist() answered: granted');
  assert.equal(await x.store.askPersist({ storage: { persist: async () => false } }), 'denied');
  assert.equal(await x.store.askPersist({}), 'unavailable');
});

// ONE RECORD PER OBJECT, SAVED PER BATCH (BUG-494; X5 and section 6 of the round-8 design, v16):
// the page's save (org-engine.js saveNow, through /shared/org-store.js recordsToSave) puts the
// objects stored since the last write, each once, beside the small state; a note's save writes its
// objects, never the log again. An organisation forgotten takes its records with it. The small state
// is written after a 2-second quiet spell, or 10 s after the first change for a stream that never
// pauses (org-engine.js saveBody, taken from the file as written).
// Seen red 2026-12-09 with recordsToSave putting every object of a changed log (the build's one part
// per organisation, rewritten whole): "one more note writes its one object" (actual 26 records,
// expected 1).
test('a save writes only the objects stored since the last one, and waits for a quiet spell', async () => {
  const x = await deps();
  const key = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  const written = [];
  const db = await x.store.openDb(fakeIdb(written));
  const [a, b] = ['a'.repeat(64), 'b'.repeat(64)];
  const obj = (i) => ({ n: i, payload_b64: 'x'.repeat(7000) });
  const logs = { [a]: Array.from({ length: 24 }, (_, i) => obj(i)), [b]: [obj(100)] };
  const tagOf = (id) => id.slice(0, 24);
  const save = async (saved) => {
    const plan = x.store.recordsToSave(saved, logs, tagOf, (s) => String(s.n).padStart(6, '0'));
    const puts = [];
    for (const [part, value] of plan.puts) puts.push([part, await x.store.seal(key, value)]);
    const from = written.length;
    if (puts.length || plan.gone.length) await x.store.putParts(db, 'did:hum:me', puts, plan.gone);
    return { saved: plan.saved, records: written.length - from, bytes: written.slice(from).reduce((n, [, v]) => n + v.ct.byteLength, 0) };
  };
  let s = await save(new Map());
  assert.equal(s.records, 25, 'the first save writes every object once');
  logs[a].push(obj(24));
  s = await save(s.saved);
  assert.equal(s.records, 1, 'one more note writes its one object');
  assert.equal(s.bytes, enc.encode(JSON.stringify({ org: a, sub: obj(24) })).length + 16, 'and only its bytes');
  assert.equal((await save(s.saved)).records, 0, 'nothing new, nothing written');
  const back = await x.store.getRange(db, 'did:hum:me', 'o:' + tagOf(a), KR);
  const subs = [];
  for (const [, box] of back) subs.push((await x.store.unseal(key, box)).sub.n);
  assert.deepEqual(subs, logs[a].map((o) => o.n), 'the records read back in the order stored');
  delete logs[a];
  s = await save(s.saved);
  assert.equal((await x.store.getRange(db, 'did:hum:me', 'o:' + tagOf(a), KR)).length, 0, 'a forgotten organisation takes its records with it');
  assert.equal((await x.store.getRange(db, 'did:hum:me', 'o:' + tagOf(b), KR)).length, 1, 'the other one stays');
  // The batch: the page's saveBody, its timer recorded.
  let now = 1_000_000;
  const timers = [];
  const ctx = { keptFor: 'did:hum:me', saveTimer: null, firstChange: 0, saveNow: () => {}, Date: { now: () => now }, Math, Promise, setTimeout: (f, ms) => { timers.push(ms); return timers.length; }, clearTimeout: () => {} };
  vm.createContext(ctx);
  const src = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8').replace(/\r\n/g, '\n');
  const start = src.indexOf('  function saveBody(');
  const end = src.indexOf('\n  }\n', start);
  const saveBody = vm.runInContext(`(${src.slice(start, end + 4).trim()})`, ctx);
  saveBody();
  assert.equal(timers.at(-1), 2000, 'a change waits for a 2-second quiet spell');
  now += 9000;
  saveBody();
  assert.equal(timers.at(-1), 1000, 'and a stream that never pauses is written 10 s after its first change');
});

// D3 against every mailbox reader: door mail never reaches chat or the board, and the page keeps
// nothing in localStorage any more. Seen red 2026-12-09 before the chat's drop was added: "the
// chat's live reader drops door mail".
test('every website mailbox reader drops door mail; the organisations copy is not in localStorage', () => {
  const read = (...p) => fs.readFileSync(path.join(REPO, ...p), 'utf8');
  const chat = read('web', 'chat', 'app.js');
  assert.match(chat, /const inner = msg\.door === 'org' \? null : await pqOpenDmEnvelope\(msg\.content\);/, 'the chat\'s live reader drops door mail');
  assert.match(chat, /if \(!item\.content \|\| item\.door === 'org'\) continue;/, 'the chat\'s mailbox pages drop door mail');
  const tasks = read('web', 'pages', 'tasks-app.js');
  assert.match(tasks, /if \(!item\.content \|\| item\.door === 'org'\) continue;/, 'the board\'s mailbox pages drop door mail');
  assert.match(tasks, /m\.door !== 'org' && list\.apply/, 'the board\'s live reader drops door mail');
  const orgs = read('web', 'pages', 'orgs-app.js') + read('web', 'shared', 'org-engine.js');
  assert.match(orgs, /item\.door === 'org' \? takeDoor\(item\)/, 'the organisations page gates door mail');
  assert.doesNotMatch(orgs, /localStorage\.(get|set)Item\(/, 'no organisations copy in localStorage');
});

// The constants are the desktop's. Seen red 2026-12-09 with RESEND_DAYS set to 6 here: "RESEND_DAYS".
test('the door\'s numbers are the desktop\'s', async () => {
  const x = await deps();
  const rs = fs.readFileSync(path.join(REPO, 'crates', 'humanity-protocol', 'src', 'pq_crypto.rs'), 'utf8');
  const gui = fs.readFileSync(path.join(REPO, 'src', 'gui', 'org_door.rs'), 'utf8');
  const num = (src, name) => Number(src.match(new RegExp(`pub const ${name}: [a-z0-9]+ = ([0-9_]+);`))[1].replace(/_/g, ''));
  const str = (src, name) => src.match(new RegExp(`pub const ${name}: &str = "([^"]+)";`))[1];
  assert.equal(str(rs, 'ORG_PASS_DOMAIN'), x.door.DOMAIN);
  assert.equal(str(rs, 'ORG_PASS_SERIAL_CONTEXT'), x.door.SERIAL_CONTEXT);
  assert.equal(str(rs, 'ORG_PASS_TAG_CONTEXT'), x.door.TAG_CONTEXT);
  assert.equal(num(rs, 'ORG_PASS_DAYS'), x.door.DAYS);
  assert.equal(num(rs, 'ORG_PASS_INVITE_DAYS'), x.door.INVITE_DAYS);
  assert.equal(num(rs, 'ORG_PASS_SLACK_DAYS'), x.door.SLACK_DAYS);
  assert.equal(num(gui, 'RESEND_DAYS'), x.door.RESEND_DAYS, 'RESEND_DAYS');
  assert.equal(num(gui, 'ROWS_MAX'), x.door.ROWS_MAX);
});

// ── The round-eight reviews' rules, website twins of src/gui/org_door_tests.rs (BUG-495 to BUG-499,
// BUG-501; D3 to D5 of docs/reference/research/2026-12-08-org-round8/design.md, v16). ──────────────

/** An organisation founded with one more role beside the house ones: "lead", rank 30, which may
 *  remove members (an admin outranks a lead, and a lead a member). */
async function foundWithLead(x, owner) {
  const book = x.org.roleBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'roles.json'), 'utf8')));
  const roles = [...book.roles, { id: 'lead', name: '', rank: 30, perms: ['members.remove'] }];
  const b = await x.org.buildFounding({ name: 'Cart crew', about: '', directory: 'members', roles }, { authorPublicKey: owner.pub, sign: owner.sign, blake3: x.blake3, createdAt: T0 });
  const log = await found(x, owner);
  log.org = b.objectId;
  log.subs = [b.submission];
  log.clock = T0;
  return log;
}

/** An entry signed at `at` following exactly `prev` (made without having seen the others). */
async function signOn(x, log, by, act, prev, at) {
  const e = await x.org.buildEntry(log.org, act, { authorPublicKey: by.pub, sign: by.sign, blake3: x.blake3, createdAt: at, prev });
  log.subs.push(e.submission);
  log.clock = Math.max(log.clock, at);
  return e.objectId;
}

// KEEPING ENTRIES ARE EXACTLY D5'S LIST (BUG-495): a removal since undone by a rejoin is not one, nor
// a reassignment of the inviter while the joining it made stands; the removal in force is.
// Seen red 2026-12-09 with the build's list (every removal or reassignment of the key or of an
// inviter of it): "only the removal in force keeps Bo out" (actual three entries, expected one).
test('BUG-495: keeping entries are exactly the losses in force', async () => {
  const x = await deps();
  const [owner, al, bo] = [who(x, 1), who(x, 2), who(x, 3)];
  const log = await found(x, owner);
  await log.join(owner, al, x.org.ADMIN);
  await log.join(al, bo, x.org.MEMBER);
  await log.sign(owner, { act: 'remove', who: bo.pub });
  await log.join(owner, bo, x.org.MEMBER);
  await log.sign(owner, { act: 'assign', who: al.pub, role: x.org.MEMBER });
  const x2 = await log.sign(owner, { act: 'remove', who: bo.pub });
  assert.deepEqual(x.door.keepingEntries(await log.state(), bo.pub), [x2], 'only the removal in force keeps Bo out');
});

// A VOID OF A VOID (D5, *Removal rows*; D10): Wy (a lead) removes Kai while Vi (an admin) removes Wy
// and Uma (the owner) removes Vi, all three concurrent. With all three Kai is lost, and Kai's keeping
// entries are the loss and the void of its voiding; a device without Uma's removal has Kai current
// and leaves the row naming Uma's removal in place.
// Seen red 2026-12-09 with the void-of-void loop taken out of keepingEntries: "the loss and the void
// of its voiding" (actual [r1]).
test('D5: a void of a void keeps the loss and the row', async () => {
  const x = await deps();
  const [uma, vi, wy, kai] = [who(x, 1), who(x, 2), who(x, 3), who(x, 4)];
  const log = await foundWithLead(x, uma);
  await log.join(uma, vi, x.org.ADMIN);
  await log.join(uma, wy, 'lead');
  await log.join(uma, kai, x.org.MEMBER);
  const h0 = (await log.state()).heads;
  const base = log.clock;
  const r1 = await signOn(x, log, wy, { act: 'remove', who: kai.pub }, h0, base + 1000);
  const c2 = await signOn(x, log, uma, { act: 'remove', who: vi.pub }, h0, base + 2000);
  await signOn(x, log, vi, { act: 'remove', who: wy.pub }, h0, base + 3000);
  const full = await log.state();
  assert.ok(x.door.isLost(full, kai.pub), 'with all three, Kai is lost');
  const ids = log.subs.map((s) => x.org.objectIdOf(s, x.blake3));
  const n = ids.length;
  const stored = [...ids.slice(0, n - 3), ids[n - 3], ids[n - 1], ids[n - 2]]; // this device stored Uma's removal last
  const kept = x.door.keepingEntries(full, kai.pub, stored);
  assert.deepEqual(kept, [c2, r1], 'the loss and the void of its voiding');
  const partial = log.subs.filter((s) => x.org.objectIdOf(s, x.blake3) !== c2);
  const st1 = (await x.org.fold(log.org, partial, log.clock, x.d)).state;
  assert.ok(x.door.isMember(st1, kai.pub), 'without Uma\'s removal, Kai is current');
  const b3 = x.noble.blake3;
  const s = x.door.serialOf(uma.keys, log.org, kai.hex, b3);
  const plan = x.door.reconcile(x.door.newRecord(), uma.keys, uma.hex, [[log.org, st1]], rows([[s, 'removal', DAY + 100, x.door.tagOf(uma.keys, kept[0], kai.hex, b3)]]), DAY, b3);
  assert.deepEqual(plan.restore, [], 'a device behind on the void of the void leaves the row');
});

// JOINED AND LOST IN ONE MERGE (D5, BUG-501): a key whose acceptance and removal arrive together
// turned lost, and its removal row is written at the next read.
// Seen red 2026-12-09 with turnedLost over the earlier state's members only: "a key joined and
// removed in one merge turned lost" (actual []).
test('BUG-501: a key joined and removed in one merge turned lost, and its row is written', async () => {
  const x = await deps();
  const [owner, bo] = [who(x, 1), who(x, 2)];
  const log = await found(x, owner);
  const before = await log.state();
  await log.join(owner, bo, x.org.MEMBER);
  const removal = await log.sign(owner, { act: 'remove', who: bo.pub });
  const after = await log.state();
  assert.deepEqual(x.door.turnedLost(before, after, owner.pub).map(hex), [bo.hex], 'a key joined and removed in one merge turned lost');
  const rec = x.door.newRecord();
  rec.lost.add(x.door.pairKey(log.org, bo.hex));
  const b3 = x.noble.blake3;
  const plan = x.door.reconcile(rec, owner.keys, owner.hex, [[log.org, after]], [], DAY, b3);
  assert.deepEqual(plan.revoke, [[x.door.serialOf(owner.keys, log.org, bo.hex, b3), 'removal', x.door.tagOf(owner.keys, removal, bo.hex, b3)]], 'the row is written');
});

// A SWITCH ROW THAT RAN OUT IS WRITTEN AGAIN (BUG-496): the relay dropped it at its org_until while
// this browser was away; the door stays off here and the row is written again, rather than its
// absence read as another device turning it back on.
// Seen red 2026-12-09 with the row's last day ignored in switchState (a missing row after one was
// seen read as turned back on, the build): "still off here" (actual false).
test('BUG-496: a switch row that ran out is written again', async () => {
  const x = await deps();
  const [me, bo] = [who(x, 1), who(x, 2)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.ADMIN);
  const orgs = [[log.org, await log.state()]];
  const b3 = x.noble.blake3;
  const s = x.door.serialOf(me.keys, log.org, bo.hex, b3);
  const rec = x.door.newRecord();
  x.door.setSwitch(rec, log.org, bo.hex, true);
  x.door.reconcile(rec, me.keys, me.hex, orgs, rows([[s, 'switch', DAY + 120]]), DAY, b3);
  assert.equal(rec.confirmed.get(x.door.pairKey(log.org, bo.hex)), DAY + 120, 'the row\'s last day is kept');
  const plan = x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY + 121, b3);
  assert.ok(x.door.isOff(rec, log.org, bo.hex), 'still off here');
  assert.deepEqual(plan.revoke, [[s, 'switch', null]], 'a switch row that ran out is written again');
  assert.ok(!plan.mint.some(([, w]) => w === bo.hex), 'and no pass is minted for Bo');
});

// "ALL" BACK ON DELETES ONLY THE "ALL" ROW (BUG-497; D5, *Kinds*): Bo off by name, then the whole
// organisation, then the whole organisation back on: Bo stays off and Cy is on; another browser of
// mine reading the rows agrees and writes nothing.
// Seen red 2026-12-09 with turning ALL on clearing every member's switch (the build's loop): "Bo
// stays off".
test('BUG-497: turning all back on keeps a switch turned off by name', async () => {
  const x = await deps();
  const [me, bo, cy] = [who(x, 1), who(x, 2), who(x, 3)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.MEMBER);
  await log.join(me, cy, x.org.MEMBER);
  const org = log.org;
  const rec = x.door.newRecord();
  // (Since BUG-505, 2026-12-10, "all" off also writes each member's own row, from "all": the frames
  // are a list; this test holds what BUG-497 fixed, Bo's switch by name standing.)
  const members = [bo.hex, cy.hex];
  assert.deepEqual(x.door.setSwitch(rec, org, bo.hex, true, members), [[bo.hex, true]]);
  assert.deepEqual(x.door.setSwitch(rec, org, x.door.ALL, true, members)[0], [x.door.ALL, true], 'the whole organisation has its own row');
  assert.ok(x.door.isOff(rec, org, cy.hex));
  assert.ok(!x.door.setSwitch(rec, org, x.door.ALL, false, members).some(([w]) => w === bo.hex), 'and back on deletes nothing of Bo\'s');
  assert.ok(x.door.isOff(rec, org, bo.hex), 'Bo stays off');
  assert.ok(!x.door.isOff(rec, org, cy.hex), 'Cy is back on');
  const b3 = x.noble.blake3;
  const orgs = [[org, await log.state()]];
  const [boS, allS] = [x.door.serialOf(me.keys, org, bo.hex, b3), x.door.serialOf(me.keys, org, x.door.ALL, b3)];
  const other = x.door.newRecord();
  x.door.reconcile(other, me.keys, me.hex, orgs, rows([[boS, 'switch', DAY + 150], [allS, 'switch', DAY + 150]]), DAY, b3);
  assert.ok(x.door.isOff(other, org, cy.hex), 'the other browser holds the organisation off');
  const plan = x.door.reconcile(other, me.keys, me.hex, orgs, rows([[boS, 'switch', DAY + 150]]), DAY, b3);
  assert.ok(x.door.isOff(other, org, bo.hex) && !x.door.isOff(other, org, cy.hex), 'there too, Bo stays off and Cy is on');
  assert.deepEqual([plan.restore, plan.revoke], [[], []], 'and nothing is written');
});

// THE GATE TAKES ONLY WHAT D3 ALLOWS (BUG-498): a member who left is dropped (not marked), a key never
// seen is taken (rung 2's judge parks it), and before I am a member a pass holder is taken only when
// it is my inviter, a member in my copy, or a forwarder whose pass I hold.
// Seen red 2026-12-09 with the build's member branch (any key not lost taken): "a member who left is
// dropped" (actual 'take'); with its invitee branch (any pass holder taken): "a stranger with a pass"
// (actual 'take').
test('BUG-498: the gate drops who left, and strangers before joining', async () => {
  const x = await deps();
  const [me, bo, cy, di, ed] = [who(x, 1), who(x, 2), who(x, 3), who(x, 4), who(x, 5)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.MEMBER);
  await log.sign(bo, { act: 'leave' });
  const b3 = x.noble.blake3;
  const now = log.clock + 60_000;
  const g = (st, from, at, rec) => x.door.gate(rec, at.keys, at.hex, log.org, st, from.hex, x.door.serialOf(at.keys, log.org, from.hex, b3), now, b3);
  const rec = x.door.newRecord();
  let st = await log.state();
  assert.deepEqual(g(st, bo, me, rec), ['drop', 'not_a_member'], 'a member who left is dropped');
  assert.equal(g(st, cy, me, rec), 'take', 'a key never seen is taken');
  await log.invite(me, di);
  st = await log.state();
  assert.equal(g(st, me, di, rec), 'take', 'from the inviter');
  assert.deepEqual(g(st, ed, di, rec), ['drop', 'not_from_the_organisation'], 'a stranger with a pass');
  assert.deepEqual(g(st, bo, di, rec), ['drop', 'not_from_the_organisation'], 'one who left');
  const held = x.door.newRecord();
  held.held.set(x.door.pairKey(log.org, ed.hex), { pass: '', serial: '', until: DAY + 30 });
  assert.equal(g(st, ed, di, held), 'take', 'a forwarder whose pass I hold');
});

// THE ORDINARY PATH OBEYS THE DOOR (BUG-492): an organisation note by the ordinary path from a sender
// I switched off, or one lost in my copy, is dropped (the lost one marked); one from a lost key
// invited back is not; one from a key I do not know goes on to rung 2's judge. The page's
// takeEnvelope applies it.
// Seen red 2026-12-09 with ordinaryGate answering 'take' always (the build had no gate on that path):
// "a switched-off sender's note is dropped on the ordinary path" (actual 'take').
test('BUG-492: the ordinary path drops switched-off and lost senders', async () => {
  const x = await deps();
  const [me, bo, cy, di] = [who(x, 1), who(x, 2), who(x, 3), who(x, 4)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.MEMBER);
  await log.join(me, cy, x.org.MEMBER);
  await log.sign(me, { act: 'remove', who: cy.pub });
  const st = await log.state();
  const rec = x.door.newRecord();
  x.door.setSwitch(rec, log.org, bo.hex, true);
  const now = log.clock + 60_000;
  const og = (r, s, from) => x.door.ordinaryGate(r, me.hex, log.org, s, from.hex, now);
  assert.deepEqual(og(rec, st, bo), ['drop', 'switched_off'], 'a switched-off sender\'s note is dropped on the ordinary path');
  assert.equal(og(rec, st, cy), 'drop_mark', 'a lost sender\'s too, marked');
  assert.equal(og(rec, st, di), 'take', 'a key not known goes on to the judge');
  assert.equal(og(rec, st, me), 'take', 'my own copy');
  await log.invite(me, cy);
  assert.equal(og(rec, await log.state(), cy), 'take', 'a lost key invited back');
  const all = x.door.newRecord();
  x.door.setSwitch(all, log.org, x.door.ALL, true);
  assert.deepEqual(og(all, st, di), ['drop', 'switched_off'], 'an organisation switched off for everyone');
  const src = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.match(src, /const v = dr\.ordinaryGate\(door\.rec, o\.m\.hex, o\.note\.org, st, o\.inner\.from, Date\.now\(\)\);/, 'the page\'s takeEnvelope applies it');
  assert.match(src, /if \(v !== 'take'\) return false;/);
});

// THE RESERVE COUNTS AGAINST THE STATED ALLOWANCE (BUG-499; D4, v16): with door_day_mib stated at 64
// in dm_batch, the reserve is a quarter of it, 16 MiB; at the default 256 it is 64 MiB.
// Seen red 2026-12-09 with the stated budget ignored: "49 MiB spent of a 64 MiB allowance is within
// the reserve".
test('BUG-499: the reserve counts against the stated allowance', async () => {
  const x = await deps();
  const MIB = 1024 * 1024;
  assert.equal(x.door.inReserve({ budget: 64 * MIB, spent: [DAY, 40 * MIB] }, DAY), false, '40 MiB of 64: not yet');
  assert.equal(x.door.inReserve({ budget: 64 * MIB, spent: [DAY, 49 * MIB] }, DAY), true, '49 MiB spent of a 64 MiB allowance is within the reserve');
  assert.equal(x.door.inReserve({ budget: null, spent: [DAY, 150 * MIB] }, DAY), false, 'with none stated, the default stands');
  assert.equal(x.door.inReserve({ budget: null, spent: [DAY, 193 * MIB] }, DAY), true, 'at the default, the reserve is 64 MiB');
  const src = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.match(src, /door\.budget = msg\.door_day_mib \* 1024 \* 1024;/, 'the page reads the stated allowance from dm_batch');
});

// ── The v16 delivery critic's review of the built door (2026-12-10, docs/reference/research/
// 2026-12-08-org-round8/reviews/org-round8-v16-delivery-review.md, findings 1 to 15): the desktop's
// src/gui/org_door_tests.rs holds the same cases. ──────────────────────────────────────────────────

// A VOIDED ACCEPTANCE NAMES ONLY THE LOSSES AFTER IT (finding 14, BUG-503; D5): K joins, is removed,
// rejoins (Accept1), is removed again, and accepts a third invitation (Accept2) while another device
// of the owner, which saw only up to Accept1, removes K dated after Accept2: Accept2 is voided, the
// late removal refused; K's keeping entry is the second removal alone.
// Seen red 2026-12-10 with the build's Voided branch (every applied removal of K in the whole log):
// "only the removal in force keeps K out" (actual [remove1, remove0]).
test('BUG-503: a voided acceptance names only the removals after it', async () => {
  const x = await deps();
  const [owner, k] = [who(x, 1), who(x, 2)];
  const log = await found(x, owner);
  await log.join(owner, k, x.org.MEMBER);
  await log.sign(owner, { act: 'remove', who: k.pub });
  await log.join(owner, k, x.org.MEMBER);
  const seen = (await log.state()).heads;
  const remove1 = await log.sign(owner, { act: 'remove', who: k.pub });
  const inv2 = await log.invite(owner, k);
  const accept2 = await log.sign(k, { act: 'accept', invite: inv2 });
  const late = await signOn(x, log, owner, { act: 'remove', who: k.pub }, seen, log.clock + 5_000);
  log.clock += 10_000;
  const st = await log.state();
  const refused = (id) => st.log.find((l) => l.entryId === id).refused;
  assert.equal(refused(accept2), 'voided', 'set up: the third acceptance is voided');
  assert.equal(refused(late), 'not_a_member', 'set up: the late removal is then refused');
  assert.ok(x.door.isLost(st, k.pub), 'set up: K is lost');
  assert.deepEqual(x.door.keepingEntries(st, k.pub), [remove1], 'only the removal in force keeps K out');
});

// THE FORWARDER LEAVES THE INVITER ONCE A MEMBER ANSWERED (finding 1, BUG-502; D4): Nel, invited by
// Ana, holds Ana's pass: Ana forwards. Once Mo answered (a door note of his came through the pass
// Nel gave him, and Nel holds his), Mo forwards; with Mae answered too, each resend takes the next.
// Seen red 2026-12-10 with the build's forwarder (the inviter whenever her pass is held): "then the
// member who answered" (actual Ana's key).
test('BUG-502: the forwarder leaves the inviter once a member answered', async () => {
  const x = await deps();
  const [ana, mo, mae, nel] = [who(x, 1), who(x, 2), who(x, 3), who(x, 4)];
  const log = await found(x, ana);
  await log.join(ana, mo, x.org.MEMBER);
  await log.join(ana, mae, x.org.MEMBER);
  await log.join(ana, nel, x.org.MEMBER);
  const st = await log.state();
  const org = log.org;
  const rec = x.door.newRecord();
  const held = (w, until) => rec.held.set(x.door.pairKey(org, w.hex), { pass: 'p', serial: 's', until });
  const given = (w, used) => rec.given.set(x.door.pairKey(org, w.hex), { serial: 's', until: DAY + 180, pass: 'p', sentDay: DAY, used, sends: 0 });
  held(ana, DAY + 30);
  assert.equal(x.door.forwarder(rec, org, st, nel.pub, DAY, 0), ana.hex, 'the inviter first');
  held(mo, DAY + 180);
  given(mo, false);
  assert.equal(x.door.forwarder(rec, org, st, nel.pub, DAY, 1), ana.hex, 'a member whose pass I hold who has not answered is not yet one');
  given(mo, true);
  assert.equal(x.door.forwarder(rec, org, st, nel.pub, DAY, 1), mo.hex, 'then the member who answered');
  held(mae, DAY + 180);
  given(mae, true);
  const turns = new Set([0, 1, 2, 3].map((t) => x.door.forwarder(rec, org, st, nel.pub, DAY, t)));
  assert.deepEqual([...turns].sort(), [mo.hex, mae.hex].sort(), 'rotating among those who answered, never back to the inviter');
});

// THE JOIN, THE INVITER GOING OFFLINE RIGHT AFTER THE FIRST ANSWER (finding 1, BUG-502; D10), at
// module level: the door rules of web/shared/org-door.js (forwarder, heldFor, used, the given
// record's sends) with a fake relay that delivers a note only through the door (the sender holds the
// recipient's pass) or between friends (Ana and each of the others). What it covers: who forwards
// each of Nel's passes and each weekly resend, and that every member and Nel end up holding each
// other's passes with Ana offline. What it does not: org-engine.js's pump and its sealing (the
// BUG-491 test in org-mail-web.test.js drives those), and the passes' signatures (held passes are
// recorded, not verified; the desktop's end-to-end test, engine/org_mail_tests.rs, signs and checks
// every one).
// Seen red 2026-12-10 with the build's forwarder (the inviter for every resend): "Nel and Max hold
// each other's passes with Ana offline".
test('BUG-502: the join completes with the inviter offline right after the first answer (module level)', async () => {
  const x = await deps();
  const people = [who(x, 1), who(x, 2), who(x, 3), who(x, 4), who(x, 5)];
  const [ana, mo, mae, max, nel] = people;
  const log = await found(x, ana);
  for (const w of [mo, mae, max, nel]) await log.join(ana, w, x.org.MEMBER);
  const st = await log.state();
  const org = log.org;
  const k = x.door.pairKey;
  const node = new Map(people.map((p) => [p.hex, { p, rec: x.door.newRecord(), online: true, out: [] }]));
  const friends = (a, b) => a === ana.hex || b === ana.hex;
  // Everyone but Nel holds each other's passes already; Nel holds Ana's (the invitation's) and Ana Nel's.
  for (const a of people) for (const b of people) {
    if (a === b || ((a === nel || b === nel) && a !== ana && b !== ana)) continue;
    node.get(a.hex).rec.held.set(k(org, b.hex), { pass: 'p', serial: 's', until: DAY + 180 });
    node.get(b.hex).rec.given.set(k(org, a.hex), { serial: 's', until: DAY + 180, pass: 'p', sentDay: DAY, used: true, sends: 0 });
  }
  // A send of one of my passes: direct when I hold theirs, else through the forwarder (D4), the
  // count of earlier sends choosing the turn.
  const sendPass = (fromHex, toHex, day) => {
    const n = node.get(fromHex);
    const g = n.rec.given.get(k(org, toHex)) || { serial: 's', until: day + 180, pass: 'p', sentDay: day, used: false, sends: -1 };
    g.sends += 1;
    g.sentDay = day;
    n.rec.given.set(k(org, toHex), g);
    if (x.door.heldFor(n.rec, org, toHex, day)) n.out.push({ to: toHex, passes: [{ from: null, to: null }] });
    else {
      const f = x.door.forwarder(n.rec, org, st, n.p.pub, day, g.sends);
      if (f) n.out.push({ to: f, passes: [{ from: null, to: toHex }] });
    }
  };
  // The relay: a note goes when its sender is online and the door (or a friendship) lets it in; it
  // waits for a recipient offline. A kept pass from a member I gave none is answered directly (D4).
  const inbox = [];
  const round = (day, anaLimit = Infinity) => {
    for (const n of node.values()) {
      if (!n.online) continue;
      const go = n.out.splice(0, n.p === ana ? Math.min(anaLimit, n.out.length) : n.out.length);
      for (const note of go) {
        const door = !!x.door.heldFor(n.rec, org, note.to, day);
        if (door || friends(n.p.hex, note.to)) inbox.push({ from: n.p.hex, to: note.to, door, passes: note.passes });
      }
    }
    for (let i = 0; i < inbox.length;) {
      const m = inbox[i];
      const r = node.get(m.to);
      if (!r.online) { i++; continue; }
      inbox.splice(i, 1);
      if (m.door) x.door.used(r.rec, org, m.from, 's', DAY + 180);
      for (const p of m.passes) {
        const issuer = p.from || m.from;
        const grantee = p.to || r.p.hex;
        if (grantee === r.p.hex) {
          const had = r.rec.held.has(k(org, issuer));
          r.rec.held.set(k(org, issuer), { pass: 'p', serial: 's', until: DAY + 180 });
          if (!had && !r.rec.given.has(k(org, issuer))) sendPass(r.p.hex, issuer, day);
        } else r.out.push({ to: grantee, passes: [{ from: issuer, to: null }] });
      }
    }
  };
  for (const m of [mo, mae, max]) sendPass(nel.hex, m.hex, DAY);
  // Ana sends one note a round; right after the first member answered Nel, she goes offline.
  let first = null;
  for (let i = 0; i < 20 && !first; i++) {
    round(DAY, 1);
    first = [mo, mae, max].find((m) => node.get(nel.hex).rec.given.get(k(org, m.hex)).used) || null;
  }
  assert.ok(first, 'set up: a member answered Nel');
  node.get(ana.hex).online = false;
  const stranded = [mo, mae, max].filter((m) => !node.get(m.hex).rec.held.has(k(org, nel.hex)));
  assert.ok(stranded.length > 0, 'set up: Ana went offline with other members\' passes from Nel still waiting');
  for (let i = 0; i < 10; i++) round(DAY); // what was already on its way
  // ONE resend (D4, *Resend until used*: weekly): D10 (v17) asks every other member connected with
  // Nel within it.
  const day = DAY + 7;
  for (const m of [mo, mae, max]) if (!node.get(nel.hex).rec.given.get(k(org, m.hex)).used) sendPass(nel.hex, m.hex, day);
  for (let i = 0; i < 10; i++) round(day);
  for (const [m, name] of [[mo, 'Mo'], [mae, 'Mae'], [max, 'Max']]) {
    const both = !!node.get(nel.hex).rec.held.get(k(org, m.hex)) && !!node.get(m.hex).rec.held.get(k(org, nel.hex));
    assert.ok(both, `Nel and ${name} hold each other's passes with Ana offline`);
  }
});

// A PASS ON ITS LAST DAY HAS NOT RUN OUT (finding 12, BUG-506): the relay takes until == today.
// Seen red 2026-12-10 before ranOut existed (the page compared `held.until <= door.today` inline):
// "x.door.ranOut is not a function".
test('BUG-506: a pass on its last day has not run out', async () => {
  const x = await deps();
  const rec = x.door.newRecord();
  rec.held.set(x.door.pairKey('org', 'bo'), { pass: 'p', serial: 's', until: DAY });
  assert.equal(x.door.ranOut(rec, 'org', 'bo', DAY), false, 'on its last day the relay still takes it');
  assert.equal(x.door.ranOut(rec, 'org', 'bo', DAY + 1), true, 'the day after, it ran out');
  assert.equal(x.door.ranOut(rec, 'org', 'cy', DAY + 1), false, 'none held: nothing ran out');
  const src = fs.readFileSync(path.join(REPO, 'web', 'pages', 'orgs-app.js'), 'utf8') + fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.match(src, /dr\.ranOut\(door\.rec, it\.org, it\.to, door\.today\)/, 'the page asks ranOut');
  assert.doesNotMatch(src, /until <= door\.today/, 'and compares no day of its own');
});

// THE ORDINARY PATH DROPS WHO LEFT, AS THE DOOR DOES (finding 11, BUG-507; D3).
// Seen red 2026-12-10 with ordinaryGate taking any sender not lost (the build): "a member who left is
// dropped on the ordinary path too" (actual 'take').
test('BUG-507: the ordinary path drops who left, as the door does', async () => {
  const x = await deps();
  const [me, bo, cy, di] = [who(x, 1), who(x, 2), who(x, 3), who(x, 4)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.MEMBER);
  await log.join(me, cy, x.org.MEMBER);
  await log.sign(bo, { act: 'leave' });
  const st = await log.state();
  const og = (from) => x.door.ordinaryGate(x.door.newRecord(), me.hex, log.org, st, from.hex, log.clock + 60_000);
  assert.deepEqual(og(bo), ['drop', 'not_a_member'], 'a member who left is dropped on the ordinary path too');
  assert.equal(og(cy), 'take', 'a current member\'s is taken');
  assert.equal(og(di), 'take', 'a key never seen goes on to the judge');
});

// THE RESERVE RECKONS FROM THE RELAY'S COUNT FOR THE KEY, AND ONLY THE INVITING DEVICE STREAMS
// (finding 5, BUG-504; D4, X3).
// Seen red 2026-12-10 before the relay's count was read (the build): "x.door.spentAtRelay is not a
// function".
test('BUG-504: the reserve reckons from the relay\'s count; only the inviting device streams the join', async () => {
  const x = await deps();
  const MIB = 1024 * 1024;
  const live = { budget: null, spent: [DAY, 10 * MIB] };
  assert.equal(x.door.inReserve(live, DAY), false, 'set up: 10 MiB of this browser\'s own');
  x.door.spentAtRelay(live, DAY, 200 * MIB);
  assert.equal(x.door.inReserve(live, DAY), true, '200 MiB spent by the key leaves less than the reserve');
  x.door.spentAtRelay(live, DAY + 1, 0);
  assert.equal(x.door.inReserve(live, DAY + 1), false, 'a new relay day starts at the relay\'s count');
  const [ana, nel] = [who(x, 1), who(x, 4)];
  const log = await found(x, ana);
  const inv = await log.invite(ana, nel);
  await log.sign(nel, { act: 'accept', invite: inv });
  const st = await log.state();
  const now = log.clock + 60_000;
  const [a, b] = [x.door.newRecord(), x.door.newRecord()];
  x.door.noteSigned(a, log.org, inv, now + 86_400_000, now);
  assert.equal(x.door.streamsJoin(a, log.org, inv, st, ana.pub, now), true, 'the browser that signed it streams');
  assert.equal(x.door.streamsJoin(b, log.org, inv, st, ana.pub, now), false, 'another does not while the inviting one signed within a day');
  assert.equal(x.door.streamsJoin(b, log.org, inv, st, ana.pub, now + 2 * 86_400_000), true, 'and does once that one signed nothing for a day');
  const src = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.match(src, /dr\.spentAtRelay\(door, msg\.today, msg\.door_spent\)/, 'the page reads the relay\'s count from dm_batch');
  assert.match(src, /dr\.spentAtRelay\(door, door\.today, msg\.door_spent\)/, 'and from a door note\'s dm_put_ok');
});

// "ALL" OFF WRITES EACH MEMBER'S ROW, MARKED FROM "ALL" (finding 9, BUG-505; D5, *Kinds*): Bo off by
// name, then "all": the "all" row and Cy's (from "all"); back on deletes the "all" row and Cy's, Bo
// stays off; a member joining while "all" is off gets its own row at the next read.
// Seen red 2026-12-10 with "all" writing its own row alone and one frame returned (the build): its
// first assertion, "Expected values to be strictly deep-equal" (actual [<Bo>, true], not [[<Bo>, true]]).
test('BUG-505: turning all off writes each member\'s row, and back on deletes those from all', async () => {
  const x = await deps();
  const [me, bo, cy, di] = [who(x, 1), who(x, 2), who(x, 3), who(x, 4)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.MEMBER);
  await log.join(me, cy, x.org.MEMBER);
  const org = log.org;
  const members = [bo.hex, cy.hex];
  const rec = x.door.newRecord();
  assert.deepEqual(x.door.setSwitch(rec, org, bo.hex, true, members), [[bo.hex, true]]);
  assert.deepEqual(x.door.setSwitch(rec, org, x.door.ALL, true, members), [[x.door.ALL, true], [cy.hex, true]], '"all" off writes Cy\'s row too, from "all"');
  assert.deepEqual(x.door.setSwitch(rec, org, x.door.ALL, false, members), [[x.door.ALL, false], [cy.hex, false]], 'and back on deletes the "all" row and Cy\'s, never Bo\'s');
  assert.ok(x.door.isOff(rec, org, bo.hex) && !x.door.isOff(rec, org, cy.hex), 'Bo stays off, Cy is back on');
  x.door.setSwitch(rec, org, x.door.ALL, true, members);
  await log.join(me, di, x.org.MEMBER);
  const b3 = x.noble.blake3;
  const plan = x.door.reconcile(rec, me.keys, me.hex, [[org, await log.state()]], [], DAY, b3);
  const diS = x.door.serialOf(me.keys, org, di.hex, b3);
  assert.ok(plan.revoke.some(([s, kind]) => s === diS && kind === 'switch'), 'a member joining while "all" is off gets its own row');
  assert.ok(!plan.mint.some(([, w]) => w === di.hex), 'and no pass');
  assert.equal(x.door.setSwitch(rec, org, x.door.ALL, false, [bo.hex, cy.hex, di.hex]).length, 3, 'back on: the "all" row, Cy\'s and Di\'s');
  x.door.setSwitch(rec, org, x.door.ALL, true, [bo.hex, cy.hex, di.hex]);
  const back = x.door.recordFromJson(JSON.parse(JSON.stringify(x.door.recordToJson(rec))));
  assert.deepEqual([...back.fromAll].sort(), [...rec.fromAll].sort(), 'the marks survive a reload');
  assert.ok(back.fromAll.size === 2, 'Cy and Di, never Bo');
});

// THE MEMBERS I CANNOT REACH YET, AND UNTIL WHEN (finding 15, BUG-508; D4, LV14).
// Seen red 2026-12-10 with nothing recorded (the build): "x.door.unreachedUntil is not a function".
test('BUG-508: a member I cannot reach is listed until their pass reaches me', async () => {
  const x = await deps();
  const [me, bo] = [who(x, 1), who(x, 2)];
  const log = await found(x, me);
  await log.join(me, bo, x.org.MEMBER);
  const orgs = [[log.org, await log.state()]];
  const b3 = x.noble.blake3;
  const rec = x.door.newRecord();
  x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY, b3);
  assert.deepEqual(x.door.unreachedUntil(rec, log.org), [[bo.hex, DAY + x.door.RENEW_UNDER_DAYS]], 'Bo is listed from the first read');
  x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY + 5, b3);
  assert.deepEqual(x.door.unreachedUntil(rec, log.org), [[bo.hex, DAY + x.door.RENEW_UNDER_DAYS]], 'a later read keeps the first day');
  rec.held.set(x.door.pairKey(log.org, bo.hex), { pass: 'p', serial: 's', until: DAY + 180 });
  x.door.reconcile(rec, me.keys, me.hex, orgs, [], DAY + 6, b3);
  assert.deepEqual(x.door.unreachedUntil(rec, log.org), [], 'with Bo\'s pass held, Bo is off the list');
});

// "SEND MY PASS AGAIN" (finding 15, BUG-508; D4): with no pass given, or under half its days left, a
// new one is owed for 180 days and minted; otherwise the pass given goes again, its resend counted
// (so the forwarder takes its next turn). The Members page offers it on every member's row, words
// by key with a hint, and the restored device's card lists who it cannot reach yet and until when.
// The desktop's engine::org_mail_tests::send_my_pass_again_reaches_a_member_who_lost_it.
// Seen red 2026-12-10 with the choice made inline in the page (the build): "x.door.passAgain is not a
// function".
test('BUG-508: Send my pass again renews under half its days and otherwise sends it again', async () => {
  const x = await deps();
  const org = 'a'.repeat(64);
  const rec = x.door.newRecord();
  assert.deepEqual(x.door.passAgain(rec, org, 'bo', DAY), { mint: true }, 'no pass given: one is minted');
  assert.equal(rec.owed.get(x.door.pairKey(org, 'bo')), x.door.DAYS, 'owed for 180 days');
  rec.given.set(x.door.pairKey(org, 'cy'), { serial: 's', until: DAY + 100, pass: 'P', sentDay: DAY - 20, used: false, sends: 2 });
  assert.deepEqual(x.door.passAgain(rec, org, 'cy', DAY), { mint: false, pass: 'P' }, '100 days left: the same pass goes again');
  const g = rec.given.get(x.door.pairKey(org, 'cy'));
  assert.deepEqual([g.sentDay, g.sends], [DAY, 3], 'its resend counted, so the forwarder takes its next turn');
  assert.equal(rec.owed.has(x.door.pairKey(org, 'cy')), false, 'nothing owed for it');
  assert.deepEqual(x.door.passAgain(rec, org, 'cy', DAY + 20), { mint: true }, '80 days left: renewed');
  const src = fs.readFileSync(path.join(REPO, 'web', 'pages', 'orgs-app.js'), 'utf8') + fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.match(src, /const again = dr\.passAgain\(door\.rec, orgId, w, door\.today\);/, 'the page makes the module\'s choice');
  assert.match(src, /btn\('orgs\.door\.send_again', 'orgs\.door\.send_again_hint', async \(\) => \{ await sendPassAgain\(st\.orgId, org\.hex\(mem\.key\)\); render\(\); \}\)/, 'the Members page offers it, with a hint');
  assert.match(src, /mods\.door\.unreachedUntil\(door\.rec, st\.orgId\)/, 'and lists who it cannot reach yet');
  const words = JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'i18n', 'en.json'), 'utf8'));
  for (const k of ['send_again', 'send_again_hint', 'unreached_title', 'unreached_intro', 'unreached_line']) assert.ok(words.orgs.door[k], 'orgs.door.' + k + ' has words');
});

// TWO TABS NEVER OVERWRITE EACH OTHER'S OBJECTS (the delivery critic's finding 2, BUG-514; section
// 6): two tabs of one identity, each with its own copy in memory and its own count of what it
// stored, write to one IndexedDB. Tab A signs Y; tab B takes Z from a member, then Y's self-copy; tab
// A then takes Z. A reload finds every object, because a record is named by its object id (a put is
// idempotent). And the page has one writer (X5, v17): the tab holding the Web Locks lock
// `orgs:<identity>` for its whole life reads, writes and delivers; another tab reads and writes
// nothing and says the organisations are open in another tab, with a button that moves them there
// once that tab is closed (so neither tab's outbox item is lost to the other's state record either).
// Seen red 2026-12-10 with records named by position (the build's recordName(tag, n)): "a reload
// finds every object" (the critic's orgdel16-two-tabs.mjs: Y lost).
test('BUG-514: two tabs never overwrite each other\'s objects', async () => {
  const x = await deps();
  const key = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  const db = await x.store.openDb(fakeIdb());
  const org = 'a'.repeat(64);
  const idOf = (s) => x.org.hex(x.blake3(enc.encode(JSON.stringify(s))));
  const obj = (name) => ({ name, payload_b64: 'x'.repeat(100) });
  const tab = () => ({ logs: { [org]: [] }, saved: new Map() });
  const take = (t, name) => { if (!t.logs[org].some((o) => o.name === name)) t.logs[org].push(obj(name)); };
  const save = async (t) => {
    const plan = x.store.recordsToSave(t.saved, t.logs, () => 'tag', idOf);
    const puts = [];
    for (const [part, value] of plan.puts) puts.push([part, await x.store.seal(key, value)]);
    await x.store.putParts(db, 'did:hum:me', puts, plan.gone);
    t.saved = plan.saved;
  };
  const reload = async () => {
    const out = new Set();
    for (const [, box] of await x.store.getRange(db, 'did:hum:me', 'o:', KR)) out.add((await x.store.unseal(key, box)).sub.name);
    return [...out].sort();
  };
  const [a, b] = [tab(), tab()];
  for (const t of [a, b]) { take(t, 'F'); take(t, 'X'); await save(t); }
  take(a, 'Y'); await save(a);
  take(b, 'Z'); await save(b);
  take(b, 'Y'); await save(b);
  take(a, 'Z'); await save(a);
  assert.deepEqual(await reload(), ['F', 'X', 'Y', 'Z'], 'a reload finds every object');
  const src = fs.readFileSync(path.join(REPO, 'web', 'pages', 'orgs-app.js'), 'utf8') + fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.match(src, /recordsToSave\(savedLen, kept\.logs, orgTag, \(s\) => mods\.org\.objectIdOf\(s, mods\.blake3\)\)/, 'naming each record by its object id');
  // One writer: a fake navigator.locks with one holder at a time, as the browser's.
  const locks = () => {
    const held = new Set();
    const waiting = [];
    return {
      request: async (name, opts, fn) => {
        if (held.has(name)) {
          if (opts.ifAvailable) return fn(null);
          await new Promise((r) => waiting.push(r));
        }
        held.add(name);
        return fn({ name });
      },
      release: (name) => { held.delete(name); const w = waiting.shift(); if (w) w(); },
    };
  };
  const browser = locks();
  const nav = { locks: browser };
  assert.equal(x.store.writerLock('did:hum:me'), 'orgs:did:hum:me');
  assert.equal(await x.store.holdWriter(nav, 'orgs:did:hum:me'), true, 'the first tab keeps the organisations');
  assert.equal(await x.store.holdWriter(nav, 'orgs:did:hum:me'), false, 'a second tab does not');
  const moved = x.store.holdWriter(nav, 'orgs:did:hum:me', true);
  browser.release('orgs:did:hum:me'); // the first tab closed
  assert.equal(await moved, true, '"Use this tab" takes them once the other tab is closed');
  assert.equal(await x.store.holdWriter({}, 'orgs:did:hum:me'), true, 'a browser without locks keeps them in its one tab');
  // The page: nothing read, written or delivered unless this tab holds the lock.
  assert.match(src, /if \(writer\.held !== true\) return \{\}; \/\/ another tab keeps them/, 'load reads nothing in another tab');
  assert.match(src, /if \(!keptFor \|\| !kept \|\| writer\.held !== true\) return saving;/, 'saveNow writes nothing there');
  assert.match(src, /if \(!m \|\| !\(await ensureWriter\(m\.did\)\)\) return; \/\/ only the tab that keeps the organisations delivers/, 'and it delivers nothing');
  assert.match(src, /btn\('orgs\.store\.move_here', 'orgs\.store\.move_here_hint', \(\) => moveHere\(m\.did\), 'primary'\)/, 'the other tab offers to move them, with a hint');
  const words = JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'i18n', 'en.json'), 'utf8'));
  for (const k of ['other_tab', 'move_here', 'move_here_hint', 'waiting']) assert.ok(words.orgs.store[k], 'orgs.store.' + k + ' has words');
});
