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

test('the marker and the note limit are the desktop app\'s', async () => {
  const { mail } = await deps();
  const rs = fs.readFileSync(path.join(REPO, 'src', 'net', 'dm_pq.rs'), 'utf8');
  assert.equal(rs.match(/pub const CTL_ORG: &str = "([^"]+)";/)[1], mail.CTL_ORG);
  const om = fs.readFileSync(path.join(REPO, 'src', 'gui', 'org_mail.rs'), 'utf8');
  assert.equal(Number(om.match(/pub const NOTE_TEXT_MAX: usize = ([0-9_]+);/)[1].replace(/_/g, '')), mail.NOTE_TEXT_MAX);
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
    assert.ok(t.length <= mail.NOTE_TEXT_MAX || objs.length === 1);
  }
  assert.equal(notes.flatMap((t) => mail.parseNote(t).objects).length, all.length);
});

// ── BUG-466: a note skipped on the way (web/pages/orgs-app.js) ──────────────────────────────────
// A socket that falls behind the relay's broadcast channel skips the live mail it missed
// (src/relay/relay.rs recv_skipping_lag). Until 2026-12-08 the page moved its read position to a
// live note's own number, so when note N was skipped and N+1 came, N was never fetched, not even on
// the next connection. Now live mail moves it only to the very next number; one past that fetches
// the mailbox again from the read position (the desktop's net/mailbox_fetch.rs MailboxFetch::live,
// the chat's handleDmNew, the Tasks page's mineTakeLive). orgs-app.js is a page script with no
// exports, so its fetchMail, takeBatch and takeLive are taken from the file as written (from their
// line to their closing brace, as dm-padding-web.test.js takes sealedPut) and run on one shared
// state, the relay played by the test.
// Seen red 2026-12-08 against takeLive as it was: "the read position does not pass the skipped
// note" failed (actual n0 + 2), and "the day's first note does not move the read position by
// itself" (actual the day's base).

const vm = require('node:vm');

/** orgs-app.js's function starting `head`, as written, compiled in `ctx`. */
function orgsFunction(ctx, head) {
  const src = fs.readFileSync(path.join(REPO, 'web', 'pages', 'orgs-app.js'), 'utf8').replace(/\r\n/g, '\n');
  const start = src.indexOf('  ' + head);
  assert.ok(start >= 0, 'orgs-app.js has ' + head);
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
    saveBody: async () => {},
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
  p.ctx.mail.sent = new Map([['orgs-ref-a', item], ['orgs-ref-b', item]]); // one item, two notes
  p.ctx.queue = orgsFunction(p.ctx, 'function queue(');
  const resync = orgsFunction(p.ctx, 'function resync(');
  resync();
  assert.deepEqual(p.fetches().map((f) => f.after_id), [n0], 'the mailbox is fetched again from the read position');
  assert.equal(p.ctx.mail.sent.size, 0, 'no answer is awaited any more');
  assert.deepEqual(p.ctx.kept.outbox, [item], 'the note waits to go again, once');
  await p.takeBatch({ type: 'dm_batch', ref: p.fetches()[0].ref, done: true, messages: [] });
  assert.equal(p.pumped(), 1, 'and goes once that fetch is read');
  const src = fs.readFileSync(path.join(REPO, 'web', 'pages', 'orgs-app.js'), 'utf8');
  assert.match(src, /msg\.type === 'resync'\) inOrder\(\(\) => resync\(\)\)/, "the page's socket hands `resync` to it, in order with the mail");
});
