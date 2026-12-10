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

// Seen red 2026-12-09 with lpTwo writing the lengths little-endian: "the serial is the desktop's".
test('the org pass fixture is byte-identical: serial, tag, preimage, pass and its check', async () => {
  const x = await deps();
  const issuer = who(x, FIXTURE.issuer_master_byte);
  const grantee = who(x, FIXTURE.grantee_master_byte);
  assert.equal(issuer.hex, FIXTURE.issuer);
  assert.equal(grantee.hex, FIXTURE.grantee);
  assert.equal(x.door.serialOf(issuer.keys, FIXTURE.org, grantee.hex, x.noble.blake3), FIXTURE.serial, 'the serial is the desktop\'s');
  assert.equal(x.door.serialOf(issuer.keys, FIXTURE.org, x.door.ALL, x.noble.blake3), FIXTURE.serial_all);
  assert.equal(x.door.tagOf(issuer.keys, FIXTURE.keeping_entry, grantee.hex, x.noble.blake3), FIXTURE.tag);
  assert.equal(x.door.preimage(FIXTURE.aud, issuer.hex, grantee.hex, FIXTURE.serial, FIXTURE.until), FIXTURE.preimage);
  const text = await x.door.buildPass(issuer.sign, { aud: FIXTURE.aud, me: issuer.hex, grantee: grantee.hex, serial: FIXTURE.serial, until: FIXTURE.until, today: FIXTURE.today });
  assert.equal(text, FIXTURE.pass_text, 'the pass is the desktop\'s, byte for byte');
  const ok = await x.door.verifyPass(issuer.hex, grantee.hex, FIXTURE.pass_text, FIXTURE.today, x.pqVerify);
  assert.deepEqual(ok, { aud: FIXTURE.aud, serial: FIXTURE.serial, until: FIXTURE.until });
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

/** A small IndexedDB for node (open, one object store, get and put), values kept as structured
 *  clones the way a browser keeps them. */
function fakeIdb() {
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
            tx.objectStore = () => ({ get: (k) => op(() => (store.has(k) ? structuredClone(store.get(k)) : undefined)), put: (v, k) => op(() => { store.set(k, structuredClone(v)); return k; }) });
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

// D10's store lines. Seen red 2026-12-09 with seal returning `Array.from(ct)`: "the ciphertext is
// stored as bytes" failed; with askPersist not consulting persist(): "persist() answered: granted".
test('the copy is kept in IndexedDB as bytes, larger than localStorage allows, and persist() is asked', async () => {
  const x = await deps();
  const key = await crypto.subtle.generateKey({ name: 'AES-GCM', length: 256 }, false, ['encrypt', 'decrypt']);
  const db = await x.store.openDb(fakeIdb());
  // An organisation copy of about 12 MB: past the 5 to 10 MB localStorage gives a site.
  const body = { logs: { ['a'.repeat(64)]: Array.from({ length: 1500 }, (_, i) => ({ n: i, payload_b64: 'x'.repeat(8000) })) }, outbox: [], pins: {}, hw: {} };
  const plain = enc.encode(JSON.stringify(body)).length;
  assert.ok(plain > 10 * 1024 * 1024, 'the copy is larger than localStorage allows');
  await x.store.putPart(db, 'did:hum:me', 'body', await x.store.seal(key, body));
  const box = await x.store.getPart(db, 'did:hum:me', 'body');
  assert.ok(box.ct instanceof Uint8Array && box.iv instanceof Uint8Array, 'the ciphertext is stored as bytes');
  assert.equal(box.ct.byteLength, plain + 16, 'and is the plaintext and its 16-byte tag, no more');
  assert.deepEqual(await x.store.unseal(key, box), body, 'it reads back after a reload');
  const door = x.door.newRecord();
  door.marks.set('ab'.repeat(16), { org: 'o', who: 'w', pending: true, named: ['e1'] });
  await x.store.putPart(db, 'did:hum:me', 'door', await x.store.seal(key, x.door.recordToJson(door)));
  const back = x.door.recordFromJson(await x.store.unseal(key, await x.store.getPart(db, 'did:hum:me', 'door')));
  assert.deepEqual(back.marks.get('ab'.repeat(16)).named, ['e1'], 'marks and named tags survive a reload');
  assert.equal(await x.store.getPart(db, 'did:hum:other', 'body'), null, 'parts are kept per identity');
  const answered = await x.store.askPersist({ storage: { persisted: async () => false, persist: async () => true } });
  console.log(`persist() answered: ${answered}`);
  assert.equal(answered, 'granted', 'persist() answered: granted');
  assert.equal(await x.store.askPersist({ storage: { persist: async () => false } }), 'denied');
  assert.equal(await x.store.askPersist({}), 'unavailable');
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
  const orgs = read('web', 'pages', 'orgs-app.js');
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
