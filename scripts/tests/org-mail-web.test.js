// Organisations rung 2 on the website: changes delivered as sealed notes are taken and applied the
// same as on the desktop (docs/design/organisations.md, section 3; 2026-11-15).
//
// Run: node --test scripts/tests/org-mail-web.test.js   (in `just rig-tests`)
//
// scripts/tests/fixtures/org-note-v1.json holds the very note texts of one delivery (an invitation,
// the acceptance, the whole log from the inviter, a change), written and signed by the website
// (scripts/gen-org-note-fixture.mjs). This test takes them through web/shared/org-mail.js `judge`
// and the merge, and folds; src/gui/org_mail_tests.rs `the_notes_of_one_delivery_apply_as_recorded`
// takes the same texts through the desktop's rules. One set of bytes, one answer.
//
// Red first, 2026-11-15: with `judge` answering 'merge' for every sender, "a stranger's note is not
// taken" failed; with the `!v.ok` drop taken out of org-log.js `foldAs`, "a note whose signature
// was broken on the way is never applied" failed (the forged rename applied).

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
  const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
  const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
  return { org, mail, noble, blake3, d: { blake3, pqVerify } };
}

test('the marker and the note limits are the desktop app\'s', async () => {
  const { mail } = await deps();
  const rs = fs.readFileSync(path.join(REPO, 'src', 'net', 'dm_pq.rs'), 'utf8');
  assert.equal(rs.match(/pub const CTL_ORG: &str = "([^"]+)";/)[1], mail.CTL_ORG);
  const om = fs.readFileSync(path.join(REPO, 'src', 'gui', 'org_mail.rs'), 'utf8');
  const num = (name) => om.match(new RegExp(`pub const ${name}: usize = ([0-9_ +-]+);`))[1].replace(/_/g, '').split(/\s*-\s*/).map(Number).reduce((a, b) => a - b);
  assert.equal(num('NOTE_BYTES_MAX'), mail.NOTE_BYTES_MAX, 'NOTE_BYTES_MAX');
  assert.equal(num('FRAME_MAX'), mail.FRAME_MAX, 'FRAME_MAX');
  assert.ok(!/pub const CHUNK_IDS/.test(om), 'no count of ids chunks deliveries on the desktop either (BUG-511)');
  assert.equal(num('PARKED_MAX'), mail.PARKED_MAX, 'PARKED_MAX');
  const chat = fs.readFileSync(path.join(REPO, 'web', 'chat', 'crypto.js'), 'utf8');
  assert.equal(chat.match(/const CTL_ORG = '([^']+)';/)[1], mail.CTL_ORG, 'the chat swallows the same marker');
});

/** Take every fixture note (or those `pick` keeps) into fresh logs; the logs and each verdict. */
async function replay(pick = () => true, change = (t) => t) {
  const { org, mail, blake3, d } = await deps();
  // The inviter's own log starts with what it signed itself: the founding and the invitation.
  const logs = { a: mail.parseNote(FIXTURE.notes[0].text).objects.slice(), b: [] };
  const verdicts = [];
  for (const n of FIXTURE.notes.filter(pick)) {
    const parsed = mail.parseNote(change(n.text, n));
    assert.ok(parsed, 'a note reads');
    assert.equal(parsed.org, FIXTURE.org);
    const v = await mail.judge(FIXTURE.org, logs[n.to], parsed.objects, key(FIXTURE.keys[n.to]), key(FIXTURE.keys[n.from]), FIXTURE.now, d);
    verdicts.push(v);
    if (v === 'merge') org.merge(FIXTURE.org, logs[n.to], parsed.objects, blake3);
  }
  return { logs, verdicts, org, mail, d };
}

test('the notes of one delivery are taken and applied as recorded', async () => {
  const { logs, verdicts, org, d } = await replay();
  assert.ok(verdicts.every((v) => v === 'merge'), JSON.stringify(verdicts));
  const { state } = await org.fold(FIXTURE.org, logs.b, FIXTURE.now, d);
  const e = FIXTURE.expect;
  assert.equal(state.name, e.name);
  assert.deepEqual(Object.fromEntries([...state.members.values()].map((m) => [m.did, m.role]).sort()), e.members);
  assert.equal(state.held, e.held);
  assert.deepEqual(state.log.slice(1).filter((l) => !l.refused).map((l) => l.entryId), e.entries);
});

test('a stranger\'s note is not taken', async () => {
  const { mail, noble, d } = await deps();
  const stranger = noble.ml_dsa65.keygen(new Uint8Array(32).fill(69)).publicKey;
  const invitation = mail.parseNote(FIXTURE.notes[0].text).objects;
  // To an organisation B does not hold: only an invitation from its inviter is taken.
  assert.equal(await mail.judge(FIXTURE.org, [], invitation, key(FIXTURE.keys.b), stranger, FIXTURE.now, d), 'drop:not_invited');
  // To one B holds: parked for a log that proves them, never merged.
  assert.equal(await mail.judge(FIXTURE.org, invitation, invitation, key(FIXTURE.keys.b), stranger, FIXTURE.now, d), 'park');
});

test('a note whose signature was broken on the way is never applied', async () => {
  const { logs, org, d } = await replay(() => true, (text, n) => {
    if (n.why !== 'a change') return text;
    const v = JSON.parse(text.slice('[[hum:org:v1]]'.length));
    const sig = Buffer.from(v.objects[0].signature_b64, 'base64');
    sig[30] ^= 0xff;
    v.objects[0].signature_b64 = sig.toString('base64');
    return '[[hum:org:v1]]' + JSON.stringify(v);
  });
  const { state } = await org.fold(FIXTURE.org, logs.b, FIXTURE.now, d);
  assert.equal(state.name, 'Cart crew', 'the forged rename did not apply');
  assert.equal(state.dropped, 1);
});

test('a change goes in whole notes no longer than the limit', async () => {
  const { mail } = await deps();
  const all = FIXTURE.notes.flatMap((n) => mail.parseNote(n.text).objects);
  const notes = mail.noteTexts(FIXTURE.org, all);
  for (const t of notes) {
    const objs = mail.parseNote(t).objects;
    assert.ok(objs.length >= 1);
    // Counted as it is carried: the bytes of its JSON string, quotes and escapes included (D6).
    assert.ok(mail.carriedBytes(t) <= mail.NOTE_BYTES_MAX || objs.length === 1);
  }
  assert.equal(notes.flatMap((t) => mail.parseNote(t).objects).length, all.length);
});

// ── BUG-466: a note skipped on the way (web/shared/org-engine.js since rung 3w; web/pages/orgs-app.js before) ──────────────────────────────────
// A socket that falls behind the relay's broadcast channel skips the live mail it missed
// (src/relay/relay.rs recv_skipping_lag). Until 2026-12-08 the page moved its read position to a
// live note's own number, so when note N was skipped and N+1 came, N was never fetched, not even on
// the next connection. Now live mail moves it only to the very next number; one past that fetches
// the mailbox again from the read position (the desktop's net/mailbox_fetch.rs MailboxFetch::live,
// the chat's handleDmNew, the Tasks page's mineTakeLive). org-engine.js keeps them inside its closure, with no
// exports, so its fetchMail, takeBatch and takeLive are taken from the file as written (from their
// line to their closing brace, as dm-padding-web.test.js takes sealedPut) and run on one shared
// state, the relay played by the test.
// Seen red 2026-12-08 against takeLive as it was: "the read position does not pass the skipped
// note" failed (actual n0 + 2), and "the day's first note does not move the read position by
// itself" (actual the day's base).

const vm = require('node:vm');

/** org-engine.js's function (the delivery code moved there from orgs-app.js in rung 3w) starting `head`, as written, compiled in `ctx`. */
function orgsFunction(ctx, head) {
  const src = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8').replace(/\r\n/g, '\n');
  const start = src.indexOf('  ' + head);
  assert.ok(start >= 0, 'org-engine.js has ' + head);
  const end = src.indexOf('\n  }\n', start);
  assert.ok(end > start, 'and its end');
  return vm.runInContext(`(${src.slice(start, end + 4).trim()})`, ctx);
}

/** The page's mailbox state with its real fetchMail, takeBatch and takeLive; the relay recorded. */
function orgsMailbox(hw) {
  const host = 'chat.example';
  const sent = [];
  const taken = [];
  let refs = 0;
  let pumped = 0;
  const ctx = {
    Number,
    Map,
    location: { host },
    kept: { hw: { [host]: hw } },
    mail: { ref: null, after: 0, session: { send: (f) => sent.push(f) } },
    newRef: () => 'orgs-ref-' + ++refs,
    takeEnvelope: async (content) => { taken.push(content); return true; },
    door: { today: null, budget: null },
    mods: {},
    saveBody: async () => {},
    saveNow: async () => {},
    render: () => {},
    pump: () => { pumped++; },
  };
  vm.createContext(ctx);
  ctx.fetchMail = orgsFunction(ctx, 'function fetchMail(');
  const takeBatch = orgsFunction(ctx, 'async function takeBatch(');
  const takeLive = orgsFunction(ctx, 'async function takeLive(');
  return { ctx, taken, takeBatch, takeLive, hw: () => ctx.kept.hw[host], fetches: () => sent.filter((f) => f.type === 'dm_fetch'), pumped: () => pumped };
}

test('BUG-466: a note skipped on the way is fetched, and the read position never passes it', async () => {
  const n0 = 20430 * 2 ** 20 + 4; // a mailbox number: the day shifted up by DAY_SHIFT (src/relay/storage/dms.rs), plus its place
  const p = orgsMailbox(n0);
  // Note n0 + 1 never reaches this socket; n0 + 2 does.
  await p.takeLive({ id: n0 + 2, content: 'note-2' });
  assert.deepEqual(p.taken, ['note-2'], 'the live note is taken at once');
  assert.equal(p.hw(), n0, 'the read position does not pass the skipped note');
  assert.deepEqual(p.fetches().map((f) => f.after_id), [n0], 'the mailbox is fetched again from the read position');
  const ref = p.fetches()[0].ref;

  await p.takeLive({ id: n0 + 3, content: 'note-3' });
  assert.equal(p.fetches().length, 1, 'live mail while that fetch waits starts no second one');
  assert.equal(p.hw(), n0, 'nor moves the read position');

  await p.takeBatch({ type: 'dm_batch', ref, done: true, messages: [1, 2, 3].map((i) => ({ id: n0 + i, content: 'note-' + i })) });
  assert.ok(p.taken.includes('note-1'), 'the skipped note is taken from the page');
  assert.equal(p.hw(), n0 + 3, 'and the read position moves past every note the page brought');
  assert.equal(p.ctx.mail.ref, null, 'the fetch is done');

  await p.takeLive({ id: n0 + 4, content: 'note-4' });
  assert.equal(p.hw(), n0 + 4, 'the very next number moves it');
  assert.equal(p.fetches().length, 1, 'and fetches nothing');
});

test("BUG-466: the day's first note costs one fetch, and a duplicate none", async () => {
  const n0 = 20430 * 2 ** 20 + 7;
  const morning = 20431 * 2 ** 20; // the next day's base: every mailbox's first envelope that day
  const p = orgsMailbox(n0);
  await p.takeLive({ id: morning, content: 'morning' });
  assert.equal(p.hw(), n0, "the day's first note does not move the read position by itself");
  assert.deepEqual(p.fetches().map((f) => f.after_id), [n0], 'one fetch from the read position');
  await p.takeBatch({ type: 'dm_batch', ref: p.fetches()[0].ref, done: true, messages: [{ id: morning, content: 'morning' }] });
  assert.equal(p.hw(), morning, 'its page moves the position to it');

  await p.takeLive({ id: morning, content: 'morning' });
  assert.equal(p.hw(), morning, 'a duplicate moves nothing');
  assert.equal(p.fetches().length, 1, 'and fetches nothing');
  await p.takeLive({ id: morning + 1, content: 'and again' });
  assert.equal(p.hw(), morning + 1, 'then the next number moves it');
  assert.equal(p.fetches().length, 1, 'with no fetch');
});

// THE RELAY'S `resync` (BUG-466): the page's socket fell behind and the relay skipped what it
// missed, the last note too (no later one reveals it) or a put's answer. The page fetches its
// mailbox again from the read position, and each note on its way goes back in the queue, to go
// again once that fetch is read (a member's page keeps an object once), as the desktop's
// engine/org_mail.rs `unanswered`. Seen red 2026-12-08 against orgs-app.js with no `resync`:
// "orgs-app.js has function resync(" failed.
test('BUG-466: a resync fetches the mailbox again, and a note on its way goes back in the queue', async () => {
  const n0 = 20430 * 2 ** 20 + 5;
  const p = orgsMailbox(n0);
  const item = { org: 'org-1', to: 'b2'.repeat(32), ids: ['obj-1'] };
  p.ctx.kept.outbox = [];
  p.ctx.mail.sent = new Map([['orgs-ref-a', { it: item, at: 0 }], ['orgs-ref-b', { it: item, at: 0 }]]); // one item, two notes
  p.ctx.queue = orgsFunction(p.ctx, 'function queue(');
  p.ctx.unanswered = orgsFunction(p.ctx, 'function unanswered(');
  const resync = orgsFunction(p.ctx, 'function resync(');
  resync();
  assert.deepEqual(p.fetches().map((f) => f.after_id), [n0], 'the mailbox is fetched again from the read position');
  assert.equal(p.ctx.mail.sent.size, 0, 'no answer is awaited any more');
  assert.deepEqual(p.ctx.kept.outbox, [item], 'the note waits to go again, once');
  await p.takeBatch({ type: 'dm_batch', ref: p.fetches()[0].ref, done: true, messages: [] });
  assert.equal(p.pumped(), 1, 'and goes once that fetch is read');
  const src = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.match(src, /msg\.type === 'resync'\) inOrder\(\(\) => resync\(\)\)/, "the page's socket hands `resync` to it, in order with the mail");
});

// ── The organisation door's delivery on the page (BUG-491, BUG-492, BUG-493; D4, D6 and D10 of
// docs/reference/research/2026-12-08-org-round8/design.md, v16). The page's own pump, sealedPut,
// doorFields, queue, unanswered and answer, taken from org-engine.js as written, as above. ──────────

const DOOR_DAY = 20_800;
const T_DOOR = 1_800_000_000_000;

/** A person from a 32-byte seed, derived as /chat/pq.js pqDeriveIdentity derives. */
function person(x, n) {
  const enc = new TextEncoder();
  const seed = new Uint8Array(32).fill(n);
  const dil = x.noble.blake3.create({ context: enc.encode('hum/dilithium3/v1'), dkLen: 32 }).update(seed).digest();
  const kp = x.noble.ml_dsa65.keygen(dil);
  // Hedged, as /chat/pq.js pqSignMessage signs (passes need no byte identity, v16).
  const sign = (b) => x.noble.ml_dsa65.sign(b, kp.secretKey);
  return { seed, pub: kp.publicKey, secret: kp.secretKey, hex: Buffer.from(kp.publicKey).toString('hex'), keys: x.door.passKeys(seed, x.noble.blake3), sign };
}

/** The page's pump for `fa` writing to `nu` (whose pass `fa` holds), the relay played by the test:
 *  every frame sent, and each opened (ML-KEM-768 and AES-256-GCM, the real primitives at their real
 *  sizes; the key derivation, which changes no size, is left out). */
function doorPump(x, fa, nu, logs, nuPass) {
  const enc = new TextEncoder();
  const kyber = x.noble.ml_kem768.keygen(new Uint8Array(64).fill(2));
  const b64 = (u8) => Buffer.from(u8).toString('base64');
  const frames = [];
  const ctx = {
    Date, console, TextEncoder, btoa, setTimeout,
    mail: { session: { send: (f) => { frames.push(JSON.stringify(f)); return true; } }, bound: true, ref: null, sent: new Map(), asked: new Set(), unreachable: new Set(), pumping: false },
    kept: { outbox: [], logs, pins: {} },
    door: { today: DOOR_DAY, rec: x.door.newRecord(), spent: [DOOR_DAY, 0], budget: null },
    mods: { om: x.mail, door: x.door },
    deps: async () => ({ org: x.org, om: x.mail, blake3: x.blake3 }),
    me: async () => ({ hex: fa.hex, pub: fa.pub, id: { dilithiumSecret: fa.secret } }),
    dmKeys: async () => ({ kyberPublicB64: 'mine' }),
    window: {
      HosKeyCard: { sealingKey: (_pins, to) => (to === nu.hex ? b64(kyber.publicKey) : null) },
      pqSignMessage: async (sk, bytes) => x.noble.ml_dsa65.sign(bytes, sk),
      pqDmSeal: async (pubB64, plaintext) => {
        const { cipherText, sharedSecret } = x.noble.ml_kem768.encapsulate(Buffer.from(pubB64, 'base64'));
        const key = await crypto.subtle.importKey('raw', sharedSecret, { name: 'AES-GCM' }, false, ['encrypt']);
        const iv = crypto.getRandomValues(new Uint8Array(12));
        const ct = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv }, key, enc.encode(plaintext)));
        return { ek_ct_b64: b64(cipherText), nonce_b64: b64(iv), ct_b64: b64(ct) };
      },
    },
    waitsForReserve: () => false,
    passesFor: async (_m, it) => (Array.isArray(it.passes) ? it.passes.slice() : []),
    rsvpFor: async (_m, it) => (Array.isArray(it.rsvp) ? it.rsvp.slice() : []),
    doorTick: () => {},
    pause: async () => {},
    saveBody: async () => {},
    render: () => {},
    BURST: 6,
    ANSWER_WAIT_MS: 120000,
  };
  let refs = 0;
  ctx.newRef = () => 'orgs-' + String(++refs).padStart(24, '0');
  vm.createContext(ctx);
  ctx.b64 = b64; // the page's b64 is a one-line btoa of the bytes
  ctx.queue = orgsFunction(ctx, 'function queue(');
  ctx.unanswered = orgsFunction(ctx, 'function unanswered(');
  ctx.sealedPut = orgsFunction(ctx, 'async function sealedPut(');
  ctx.doorFields = orgsFunction(ctx, 'function doorFields(');
  ctx.pump = orgsFunction(ctx, 'async function pump(');
  const open = async (frame) => {
    const env = JSON.parse(JSON.parse(frame).content);
    const shared = x.noble.ml_kem768.decapsulate(Buffer.from(env.ek_ct_b64, 'base64'), kyber.secretKey);
    const key = await crypto.subtle.importKey('raw', shared, { name: 'AES-GCM' }, false, ['decrypt']);
    const plain = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: Buffer.from(env.nonce_b64, 'base64') }, key, Buffer.from(env.ct_b64, 'base64'));
    return JSON.parse(new TextDecoder().decode(plain)).text;
  };
  return { ctx, frames, open, held: () => x.door.keepHeld(ctx.door.rec, Object.keys(logs)[0], nu.hex, fa.hex, nuPass, DOOR_DAY, x.pqVerify) };
}

async function doorDeps() {
  const base = await deps();
  const door = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-door.js')).href);
  const pqVerify = async (pub, msg, sig) => !!base.noble.ml_dsa65.verify(sig, msg, pub);
  return { ...base, door, pqVerify };
}

// D10'S FRAME-SIZE TEST, website (BUG-491; D6; rung 0's acceptance, v16): a delivery of 62 waiting
// passes and no changes (a forwarder's week, as v16-pass-packing models it), then one of 7 real
// changes (a full note) with 10 passes, signed by the production signer and sealed: every frame
// the page sends is at most FRAME_MAX (131,072 less 8,192 of room: the relay ends the connection of
// a socket whose message passes 131,072 bytes), and every pass and change arrives. A note left
// unanswered two minutes goes again.
// Seen red 2026-12-09 with packNotes putting every pass in the first note (the build's packing):
// "every pass arrives" (actual 0 of 62: each over-limit frame held back by the send guard; before
// the guard, the relay ended the connection).
test('BUG-491: no frame the page sends passes the limit, however many passes wait', async () => {
  const x = await doorDeps();
  const [fa, nu] = [person(x, 1), person(x, 2)];
  const roles = x.org.roleBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'roles.json'), 'utf8'))).roles;
  const f = await x.org.buildFounding({ name: 'Cart crew', about: '', directory: 'members', roles }, { authorPublicKey: fa.pub, sign: fa.sign, blake3: x.blake3, createdAt: T_DOOR });
  const orgId = f.objectId;
  const subs = [f.submission];
  for (let i = 1; i < 7; i++) {
    const st = (await x.org.fold(orgId, subs, T_DOOR + i * 1000, x.d)).state;
    const e = await x.org.buildEntry(orgId, { act: 'settings', about: 'Saturday cans, week ' + i + '. ' + 'x'.repeat(900) }, { authorPublicKey: fa.pub, sign: fa.sign, blake3: x.blake3, createdAt: T_DOOR + i * 1000, prev: st.heads });
    subs.push(e.submission);
  }
  const ids = subs.map((s) => x.org.objectIdOf(s, x.blake3));
  const passFor = async (issuer, grantee) => x.door.buildPass(issuer.sign, { aud: 'united-humanity.us', me: issuer.hex, grantee: grantee.hex, serial: x.door.serialOf(issuer.keys, orgId, grantee.hex, x.noble.blake3), until: DOOR_DAY + 180, today: DOOR_DAY });
  const members = [];
  for (let i = 0; i < 62; i++) members.push(person(x, 10 + i));
  const waiting = [];
  for (const m of members) waiting.push({ pass: await passFor(m, nu), from: m.hex });
  const p = doorPump(x, fa, nu, { [orgId]: subs }, await passFor(nu, fa));
  assert.ok(await p.held(), 'set up: the page holds the recipient\'s pass');
  const arrived = async (from) => {
    const got = { passes: [], ids: [] };
    for (const fr of p.frames.slice(from)) {
      assert.ok(fr.length <= x.mail.FRAME_MAX, `a frame of ${fr.length} bytes stays under the relay's limit`);
      const put = JSON.parse(fr);
      assert.equal(typeof put.org_pass, 'string', 'each note goes through the door');
      const text = await p.open(fr);
      const carried = x.door.passesOf(text);
      assert.equal(put.carries_pass === true, carried.length > 0, 'marked as carrying passes exactly when it does');
      got.passes.push(...carried.map((c) => c.pass));
      got.ids.push(...x.mail.parseNote(text).objects.map((s) => x.org.objectIdOf(s, x.blake3)));
    }
    return got;
  };
  p.ctx.queue([{ org: orgId, to: nu.hex, ids: [], passes: waiting }]);
  await p.ctx.pump();
  let got = await arrived(0);
  assert.equal(got.passes.length, 62, 'every pass arrives');
  assert.ok(waiting.every((w) => got.passes.includes(w.pass)), 'each one');
  assert.equal(p.ctx.kept.outbox.length, 0, 'nothing waits');
  console.log(`62 passes: ${p.frames.length} frames, the largest ${Math.max(...p.frames.map((fr) => fr.length))} bytes`);
  const before = p.frames.length;
  p.ctx.queue([{ org: orgId, to: nu.hex, ids, passes: waiting.slice(0, 10) }]);
  await p.ctx.pump();
  got = await arrived(before);
  assert.equal(got.passes.length, 10, 'with seven changes, every pass arrives');
  assert.ok(ids.every((id) => got.ids.includes(id)), 'and every change');
  console.log(`7 changes and 10 passes: ${p.frames.length - before} frames of ${p.frames.slice(before).map((fr) => fr.length).join(', ')} bytes`);
  // No answer in two minutes: the note goes again.
  const [ref, sent] = [...p.ctx.mail.sent][0];
  sent.at = Date.now() - 120_001;
  const again = p.frames.length;
  await p.ctx.pump();
  assert.ok(p.frames.length > again && !p.ctx.mail.sent.has(ref), 'a note left unanswered two minutes goes again');
});

// PASSES JOIN A WAITING DELIVERY (BUG-493): passes routed to a forwarder whose delivery waits ride
// on it; none is dropped, none repeated. The critic's orgdel15-queue-dedup.js routed 62 passes and
// found one delivery carrying one.
// Seen red 2026-12-09 with queue as the build had it (a delivery for the same recipient and entries
// dropped whole): "every pass rides on the waiting delivery, once" (actual 1, expected 62).
test('BUG-493: passes routed to a waiting delivery ride on it, never dropped', () => {
  const ctx = { kept: { outbox: [] } };
  vm.createContext(ctx);
  const queue = orgsFunction(ctx, 'function queue(');
  const to = 'b2'.repeat(32);
  for (let i = 0; i < 62; i++) queue([{ org: 'o1', to, ids: [], passes: [{ pass: 'p' + i, from: 'a' + i }] }]);
  queue([{ org: 'o1', to, ids: [], passes: [{ pass: 'p0', from: 'a0' }] }]);
  assert.equal(ctx.kept.outbox.length, 1, 'one delivery');
  assert.equal(ctx.kept.outbox[0].passes.length, 62, 'every pass rides on the waiting delivery, once');
  queue([{ org: 'o1', to, ids: ['e1'], passes: [] }]);
  assert.equal(ctx.kept.outbox.length, 2, 'a delivery of entries is its own');
});

// A REFUSED DOOR NOTE (BUG-492; D4): while the pass I hold is within the relay's day, a reach
// refusal means they withdrew it: the note does not go round by the ordinary way, they are listed
// as not reachable, and the passes it forwarded go back on the waiting list (a pass leaves it only
// once its note is put). Once the pass ran out by the relay's day, the refusal forgets it and the
// note goes again.
// Seen red 2026-12-09 with answer as the build had it (every reach refusal forgetting the pass and
// queueing the note): "a withdrawn pass sends nothing round the ordinary way" (actual 1).
test('BUG-492: a refused door note does not go round by the ordinary way, and its passes wait again', async () => {
  const x = await doorDeps();
  const ctx = {
    kept: { outbox: [] },
    mail: { sent: new Map(), unreachable: new Set() },
    door: { today: DOOR_DAY, rec: x.door.newRecord() },
    mods: { door: x.door, om: x.mail },
    render: () => {}, saveDoor: async () => {}, setTimeout: () => {}, pump: () => {},
  };
  vm.createContext(ctx);
  ctx.queue = orgsFunction(ctx, 'function queue(');
  const answer = orgsFunction(ctx, 'function answer(');
  const [o, to] = ['o1', 'b2'.repeat(32)];
  const k = x.door.pairKey(o, to);
  ctx.door.rec.held.set(k, { pass: 'theirs', serial: 's', until: DOOR_DAY + 20 });
  const forwarded = [{ pass: 'p1', from: 'a1'.repeat(32) }, { pass: 'p2', to: 'c3'.repeat(32) }];
  ctx.mail.sent.set('r1', { it: { org: o, to, ids: ['e1'], passes: [...forwarded, { pass: 'mine' }] }, at: 0 });
  answer({ type: 'dm_put_refused', ref: 'r1', reason: 'reach' });
  assert.equal(ctx.kept.outbox.length, 0, 'a withdrawn pass sends nothing round the ordinary way');
  assert.ok(ctx.mail.unreachable.has(o + '|' + to), 'they are listed as not reachable');
  assert.ok(ctx.door.rec.held.has(k), 'the pass is kept');
  assert.deepEqual(ctx.door.rec.forward.get(k).map((q) => q.pass), ['p1', 'p2'], 'the passes it forwarded wait again; mine waits in given');
  ctx.door.today = DOOR_DAY + 21; // the day after its last (BUG-506: on its last day it still holds)
  ctx.mail.sent.set('r2', { it: { org: o, to, ids: ['e1'], passes: [] }, at: 0 });
  answer({ type: 'dm_put_refused', ref: 'r2', reason: 'reach' });
  assert.ok(!ctx.door.rec.held.has(k), 'a pass that ran out by the relay\'s day is forgotten');
  assert.equal(ctx.kept.outbox.length, 1, 'and the note goes again the ordinary way');
  const src = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.match(src, /if \(!bound && mail\.bound && kept\) \{ unanswered\(\); saveBody\(\); \}/, 'a connection that ended sends its unanswered notes again');
});

// ── The v16 delivery critic's review (2026-12-10, docs/reference/research/2026-12-08-org-round8/
// reviews/org-round8-v16-delivery-review.md): findings 3, 4, 6 and 7 on the page. ──────────────────

// PACKING IS LINEAR IN THE PASSES WAITING; A STEP PACKS ONLY THE NOTES IT CAN SEND (finding 6,
// BUG-513; D6): 1,000 waiting passes of the real size (4,500-byte passes, keys of 3,904 characters)
// pack in well under a second, and one step packs its 6 notes and stops, every note within the
// limit, the passes it took the first ones in order. The desktop's
// gui::org_mail::tests::a_thousand_waiting_passes_pack_in_linear_time.
// Seen red 2026-12-10 with the build's packer (first-fit, re-serialising a whole note for every pass
// it tries): "1,000 waiting passes packed in 14262 ms".
test('BUG-513: 1,000 waiting passes pack in linear time; a step packs only the notes it can send', async () => {
  const x = await doorDeps();
  const ORG = 'a'.repeat(64);
  const ps = Array.from({ length: 1000 }, (_, i) => ({ pass: '{"v":1,"aud":"united-humanity.us","serial":"' + i.toString(16).padStart(32, '0') + '","until":20980,"sig":"' + 'S'.repeat(4412) + '"}', from: 'k'.repeat(3904) }));
  const t0 = performance.now();
  const all = x.mail.packNotes(ORG, [], ps);
  const ms = performance.now() - t0;
  assert.ok(ms < 1000, `1,000 waiting passes packed in ${ms.toFixed(0)} ms`);
  const step = x.mail.packStep(ORG, [], ps, [], [], 6);
  assert.equal(step.notes.length, 6, 'a step packs only the notes it can send');
  assert.deepEqual(step.notes.flatMap((n) => n.passes), ps.slice(0, step.passes), 'the step took the first passes, in order');
  for (const n of [...step.notes, ...all]) assert.ok(x.mail.carriedBytes(n.text) <= x.mail.NOTE_BYTES_MAX && n.carries, 'every note within the limit');
  assert.equal(all.reduce((a, n) => a + x.door.passesOf(n.text).length, 0), 1000, 'every pass goes once');
  const src = fs.readFileSync(path.join(REPO, 'web', 'pages', 'orgs-app.js'), 'utf8') + fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.doesNotMatch(src, /passesWithin/, 'the page packs each step once');
});

// A JOIN STREAMS BY BYTES, ABOUT 6 REAL ENTRIES A NOTE (finding 7, BUG-511; findings 3: the outbox
// holds a join as one stream item per newcomer, BUG-510): the frozen real log goes as one outbox
// item, and streamed a burst of 6 notes at a time it takes exactly the notes one packing of the
// whole log takes, never chunks of 7 ids that each split in two.
// Seen red 2026-12-10 before the stream existed (the build chunked by 7 ids): "mail.joinStream is not
// a function".
test('BUG-511: a join streams by bytes as one outbox item', async () => {
  const { mail, org } = await deps();
  const b = org.parseBundle(fs.readFileSync(path.join(__dirname, 'fixtures', 'org-log-v1.json'), 'utf8'));
  const to = 'b2'.repeat(32);
  assert.deepEqual(mail.joinStream(b.org, to), { org: b.org, to, ids: [], from: 0 }, 'one item for the whole log');
  let from = 0; let notes = 0;
  while (from < b.objects.length) { const s = mail.packStep(b.org, b.objects.slice(from), [], [], [], 6); from += s.objects; notes += s.notes.length; }
  const whole = mail.packNotes(b.org, b.objects).length;
  assert.equal(notes, whole, 'streamed a burst at a time, it takes the notes one packing takes');
  let sevens = 0;
  for (let i = 0; i < b.objects.length; i += 7) sevens += mail.packNotes(b.org, b.objects.slice(i, i + 7)).length;
  assert.ok(notes < sevens, `fewer notes than chunks of 7 ids (${notes} against ${sevens})`);
  assert.equal(mail.CHUNK_IDS, undefined, 'no count of ids is left');
  const src = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-engine.js'), 'utf8');
  assert.match(src, /mods\.door\.streamsJoin\(door\.rec, orgId, j\.invite, after, m\.pub, now\)\) queue\(\[om\.joinStream\(orgId, org\.hex\(j\.key\)\)\]\)/, 'the page queues a join as its stream, from the device that signed the invitation');
});

// A NOTE REFUSED FOR ANY REASON BUT ITS SIZE PUTS ITS PASSES BACK (finding 4, BUG-512; D4): the page's
// answer, taken from org-engine.js as written. Refused as `other` (the member muted the forwarder, say),
// the passes it forwarded wait again; refused for its size, it is dropped.
// Seen red 2026-12-10 with the build (other and size fell through answer, no onRefused):
// "x.mail.onRefused is not a function".
test('BUG-512: a note refused for any reason but its size puts its passes back', async () => {
  const x = await doorDeps();
  assert.deepEqual(['door_budget', 'rate', 'reach', 'reach', 'size', 'other', 'mute'].map((r, i) => x.mail.onRefused(r, i === 2)),
    ['budget_out', 'again', 'again', 'passes_back', 'drop', 'passes_back', 'passes_back'], 'what each refusal means');
  const ctx = {
    kept: { outbox: [] },
    mail: { sent: new Map(), unreachable: new Set() },
    door: { today: DOOR_DAY, rec: x.door.newRecord() },
    mods: { door: x.door, om: x.mail },
    render: () => {}, saveDoor: async () => {}, setTimeout: () => {}, pump: () => {},
  };
  vm.createContext(ctx);
  ctx.queue = orgsFunction(ctx, 'function queue(');
  const answer = orgsFunction(ctx, 'function answer(');
  const [o, to] = ['o1', 'b2'.repeat(32)];
  const k = x.door.pairKey(o, to);
  const forwarded = [{ pass: 'p1', from: 'a1'.repeat(32) }, { pass: 'p2', to: 'c3'.repeat(32) }];
  ctx.mail.sent.set('r1', { it: { org: o, to, ids: ['e1'], passes: [...forwarded, { pass: 'mine' }] }, at: 0 });
  answer({ type: 'dm_put_refused', ref: 'r1', reason: 'other' });
  assert.deepEqual((ctx.door.rec.forward.get(k) || []).map((q) => q.pass), ['p1', 'p2'], 'refused as other, the forwarded passes wait again');
  ctx.mail.sent.set('r2', { it: { org: o, to, ids: [], passes: [{ pass: 'p3', from: 'a3'.repeat(32) }] }, at: 0 });
  answer({ type: 'dm_put_refused', ref: 'r2', reason: 'size' });
  assert.ok(!ctx.door.rec.forward.get(k).some((q) => q.pass === 'p3'), 'refused for its size, it is dropped');
});
