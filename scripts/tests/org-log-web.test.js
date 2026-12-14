// Organisations on the website fold the same as on the desktop (rung 1, 2026-11-14,
// docs/design/organisations.md, section 8).
//
// Run: node --test scripts/tests/org-log-web.test.js   (in `just rig-tests`)
//
// The frozen log scripts/tests/fixtures/org-log-v1.json was built and signed by the website's
// code (scripts/gen-org-fixture.mjs, real ML-DSA-65 from the vendored noble bundle) with what its
// fold must say written by hand. This test folds it with web/shared/org-log.js and the REAL
// signature check; org::tests::the_frozen_log_folds_as_recorded folds the same file on the
// desktop. Together they hold the two apps to one answer.
//
// Red first, 2026-11-14: with the `not_the_invitee` check taken out of org-log.js `apply`, "the
// frozen log folds as recorded" failed (Mo's acceptance of x's invitation was refused for the
// wrong reason, `already_member`, where the record says `not_the_invitee`); with the `!v.ok` drop
// taken out of `fold`, "a broken signature is dropped" failed (`0 == 1`: the forged entry counted).
// Rung 2, 2026-11-15 (the log rebuilt with `prev`, a handover, a voided change and a held entry):
// with the voiding pass returning after the first fold, "the frozen log folds as recorded" failed
// (the old owner's unseen rename applied); with holding switched off, it failed on `held`.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const REPO = path.join(__dirname, '..', '..');
const FIXTURE = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'org-log-v1.json'), 'utf8'));

async function deps() {
  const noble = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
  const org = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-log.js')).href);
  const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
  const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
  return { org, blake3, pqVerify };
}

const key = (b64) => Uint8Array.from(Buffer.from(b64, 'base64'));

test('the frozen log folds as recorded', async () => {
  const { org, blake3, pqVerify } = await deps();
  const { state, error } = await org.fold(FIXTURE.org, FIXTURE.objects, FIXTURE.now, { blake3, pqVerify });
  assert.equal(error, undefined);
  const e = FIXTURE.expect;
  assert.equal(state.name, e.name);
  assert.equal(state.directory, e.directory);
  assert.deepEqual(state.roles.map((r) => r.id), e.roles);
  const members = Object.fromEntries([...state.members.values()].map((m) => [m.did, { role: m.role, name: m.name, listing: m.listing }]).sort());
  assert.deepEqual(members, e.members);
  assert.deepEqual(org.openInvites(state, FIXTURE.now).map((i) => i.id), e.open_invites);
  assert.deepEqual(state.log.map((l) => ({ entry: l.entryId, refused: l.refused })), e.log);
  const asMember = org.directoryFor(state, key(FIXTURE.reader_keys.member));
  assert.deepEqual({ named: asMember.named.length, private: asMember.private }, e.directory_as_member);
  const asAdmin = org.directoryFor(state, key(FIXTURE.reader_keys.admin));
  assert.deepEqual({ named: asAdmin.named.length, private: asAdmin.private }, e.directory_as_admin);
  assert.equal(org.directoryFor(state, key(FIXTURE.reader_keys.stranger)).refused, e.stranger_refused);
  assert.equal(state.held, e.held, 'the entry following one this log does not hold waits');
  assert.equal(org.auditLogFor(state, key(FIXTURE.reader_keys.stranger)).refused, 'not_a_member', 'a stranger reads no audit log');
  // Every applied change in the log is signed by its actor (the entry's own author key).
  const byId = new Map(FIXTURE.objects.map((s) => [org.objectIdOf(s, blake3), s]));
  for (const l of state.log.slice(1)) {
    assert.deepEqual(Buffer.from(l.actor).toString('base64'), byId.get(l.entryId).author_public_key_b64);
  }
});

// The entry ids of the frozen log's objects, in the order they were made.
async function ids() {
  const { org, blake3 } = await deps();
  return FIXTURE.objects.map((s) => org.objectIdOf(s, blake3));
}

// Rung 2: a forged acceptance of the handover (its signature broken) is dropped, so the owner role
// does not move, and the old owner's change it would have voided stands. Red first, 2026-11-15:
// with the `!v.ok` drop taken out of `foldAs`, the forged acceptance was applied (the owner moved).
test('a forged entry is dropped: the handover does not happen', async () => {
  const { org, blake3, pqVerify } = await deps();
  const objs = FIXTURE.objects.map((s) => ({ ...s }));
  const all = await ids();
  const i = all.indexOf(FIXTURE.expect.log[FIXTURE.expect.log.length - 1].entry); // "admin takes it"
  const sig = Buffer.from(objs[i].signature_b64, 'base64');
  sig[20] ^= 0xff;
  objs[i].signature_b64 = sig.toString('base64');
  const { state } = await org.fold(FIXTURE.org, objs, FIXTURE.now, { blake3, pqVerify });
  assert.equal(state.dropped, 1);
  assert.equal(state.log.length, FIXTURE.expect.log.length - 1);
  assert.deepEqual(Buffer.from(org.ownerOf(state)).toString('base64'), FIXTURE.objects[0].author_public_key_b64, 'the founder is still the owner');
  assert.ok(org.openTransfer(state, FIXTURE.now), 'the handover is still only offered');
});

// Rung 2: an entry delivered before an entry it follows is held (never applied, never refused) and
// is applied once that entry arrives. Red first, 2026-11-15: with the held loop disabled
// (`more = hold` set to false), "nothing that follows it is refused" failed (Mo's later changes
// were refused as not_a_member instead of waiting).
test('an entry that arrives before what it follows waits, then applies', async () => {
  const { org, blake3, pqVerify } = await deps();
  const all = await ids();
  const moAccepts = FIXTURE.expect.log[4].entry; // "mo accepts"
  const without = FIXTURE.objects.filter((_, n) => all[n] !== moAccepts);
  const early = (await org.fold(FIXTURE.org, without, FIXTURE.now, { blake3, pqVerify })).state;
  assert.ok(early.held > FIXTURE.expect.held, 'what follows the missing acceptance waits');
  assert.ok(early.log.every((l) => l.refused !== 'not_a_member'), 'nothing that follows it is refused');
  const later = (await org.fold(FIXTURE.org, [...without, FIXTURE.objects[all.indexOf(moAccepts)]], FIXTURE.now, { blake3, pqVerify })).state;
  assert.equal(later.held, FIXTURE.expect.held);
  assert.deepEqual(later.log.map((l) => ({ entry: l.entryId, refused: l.refused })), FIXTURE.expect.log);
});

test('the invitation carries only its proof chain', async () => {
  const { org, blake3, pqVerify } = await deps();
  const { state } = await org.fold(FIXTURE.org, FIXTURE.objects, FIXTURE.now, { blake3, pqVerify });
  const [inv] = FIXTURE.expect.open_invites;
  const text = org.inviteBundle(state, FIXTURE.objects, inv, blake3);
  const parsed = org.parseBundle('Join us: ' + text);
  assert.equal(parsed.org, FIXTURE.org);
  // The founding, the admin's invite and acceptance, and x's invite: nobody else's entries.
  assert.equal(parsed.objects.length, 4);
  // A member's fold holds what follows entries an invitation leaves out; the invitee's fold places
  // them by what is there, so the invitation shows.
  assert.ok(!(await org.fold(parsed.org, parsed.objects, FIXTURE.now, { blake3, pqVerify })).state.invites.has(inv));
  const theirs = (await org.foldInvitation(parsed.org, parsed.objects, FIXTURE.now, { blake3, pqVerify })).state;
  assert.equal(theirs.members.size, 2, 'the invitee sees the owner and the inviter only');
  assert.ok(theirs.invites.has(inv));
});

test('opening the same text twice adds nothing', async () => {
  const { org, blake3 } = await deps();
  const log = [];
  assert.equal(org.merge(FIXTURE.org, log, FIXTURE.objects, blake3), FIXTURE.objects.length);
  assert.equal(org.merge(FIXTURE.org, log, FIXTURE.objects.slice().reverse(), blake3), 0);
});

// ── Rung 3c (2026-12-10, docs/design/organisations.md section 8c.2): events and announcements ──

// The frozen log's events and announcements, folded here, are the hand-written record, as
// org::tests::the_frozen_log_folds_as_recorded folds them on the desktop: a member's event refused
// and the admin's applied (the log's lines, checked above), the cart day replaced by Mo's later
// entry in every field, the picnic kept and marked cancelled, an announcement edited and one kept
// withdrawn, Ed's event voided because the owner removed Ed without seeing it, and the count the
// Settings line shows. Red first, 2026-12-10: with the `need(PERM.CALENDAR)` check taken out of
// org-log.js `apply`, the generator refused to write the log (Shy's event applied where the record
// says lacks_permission); with `st.events.set` keeping the first version, "the cart day is Mo's
// version, every field replaced" failed.
test('rung 3c: the frozen log\'s events and announcements fold as recorded', async () => {
  const { org, blake3, pqVerify } = await deps();
  const { state } = await org.fold(FIXTURE.org, FIXTURE.objects, FIXTURE.now, { blake3, pqVerify });
  const did = (k) => org.didFor(k, blake3);
  const events = Object.fromEntries([...state.events.values()].map((e) => [e.event.id, { event: e.event, by: did(e.by) }]));
  assert.deepEqual(events, FIXTURE.expect.events, 'the cart day is Mo\'s version, every field replaced; the picnic kept, cancelled');
  const anns = Object.fromEntries([...state.announcements.values()].map((a) => [a.id, { text: a.text, withdrawn: a.withdrawn, by: did(a.by) }]));
  assert.deepEqual(anns, FIXTURE.expect.announcements, 'an announcement edited by its id, one kept withdrawn');
  assert.equal(org.changesUsed(state), FIXTURE.expect.changes_used, 'every entry the log holds counts');
  assert.equal(FIXTURE.expect.changes_used, FIXTURE.objects.length - 1, 'which is every object but the founding');
  const refusals = new Set(state.log.map((l) => l.refused));
  for (const r of ['lacks_permission', 'over_limit', 'malformed', 'voided']) assert.ok(refusals.has(r), `the log holds a change refused as ${r}`);
});

// What data/orgs/roles.json says about when each permission is enforced is what the fold does (the
// twin of org::tests::the_catalogue_says_what_the_fold_enforces). Red first, 2026-12-10: with PERM
// back at rung 1's six, "calendar.edit is enforced from rung 3" failed.
test('rung 3c: the catalogue says what the fold enforces', async () => {
  const { org } = await deps();
  const roles = JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'roles.json'), 'utf8'));
  for (const p of roles.permissions) {
    assert.equal(org.ENFORCED.includes(p.id), p.enforced_from <= org.FOLD_RUNG, `${p.id} is enforced from rung ${p.enforced_from}; the fold is rung ${org.FOLD_RUNG}`);
  }
  assert.equal(roles.permissions.filter((p) => p.enforced_from <= org.FOLD_RUNG).length, org.ENFORCED.length);
});

// A small organisation signed here with real ML-DSA-65: the owner and an admin.
async function rung3World() {
  const noble = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
  const { org, blake3, pqVerify } = await deps();
  const person = (n) => { const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(n)); return { pub: kp.publicKey, sign: async (m) => noble.ml_dsa65.sign(m, kp.secretKey) }; };
  const [owner, admin] = [1, 2].map(person);
  const roles = org.roleBookFrom(JSON.parse(fs.readFileSync(path.join(REPO, 'data', 'orgs', 'roles.json'), 'utf8'))).roles;
  let clock = 1_800_000_000_000;
  const f = await org.buildFounding({ name: 'Cart crew', about: '', directory: 'members', roles }, { authorPublicKey: owner.pub, sign: owner.sign, blake3, createdAt: clock });
  const subs = [f.submission];
  const fold = async () => (await org.fold(f.objectId, subs, clock + 1000, { blake3, pqVerify })).state;
  let heads = [];
  const sign = async (who, act, keepHeads = true) => {
    clock += 1000;
    const e = await org.buildEntry(f.objectId, act, { authorPublicKey: who.pub, sign: who.sign, blake3, createdAt: clock, prev: heads });
    subs.push(e.submission);
    if (keepHeads) heads = (await fold()).heads;
    return e.objectId;
  };
  const inv = await sign(owner, { act: 'invite', who: admin.pub, role: 'admin', until: clock + 86_400_000 });
  await sign(admin, { act: 'accept', invite: inv });
  return { org, blake3, owner, admin, sign, fold, subs, orgId: f.objectId };
}

const evAt = (n, title, more = {}) => ({ id: n.toString(16).padStart(2, '0').repeat(16), title, day: '2027-01-23', ...more });
const wide = (n) => '\u{1F96B}'.repeat(n); // a tin can: one character, four bytes in UTF-8

// The twin of org::tests::over_limit_fields_are_refused_by_name, case for case: over a limit is
// refused by name, at the limit applied, a wrong shape malformed. Red first, 2026-12-10: with the
// `eventLimitProblem` check taken out of org-log.js `apply`, "a title of 121 characters" failed (it
// was applied); with `eventShapeProblem` taken out of `eventFrom`, "an id that is not 32 hex digits"
// failed.
test('rung 3c: over-limit fields are refused by name; an unreadable event is malformed', async () => {
  const w = await rung3World();
  const T0 = 1_800_000_000_000;
  const L = w.org.ITEM_LIMITS;
  const over = [
    ['a title of 121 characters', { act: 'event', event: evAt(1, wide(L.title + 1)) }],
    ['an empty title', { act: 'event', event: evAt(1, '') }],
    ['a place of 201', { act: 'event', event: evAt(1, 'x', { place: wide(L.place + 1) }) }],
    ['details of 2,001', { act: 'event', event: evAt(1, 'x', { details: wide(L.details + 1) }) }],
    ['an announcement of 4,001', { act: 'announce', id: '02'.repeat(16), text: wide(L.announce + 1) }],
    ['an empty announcement', { act: 'announce', id: '02'.repeat(16), text: '' }],
  ];
  const timed = (at, until, more = {}) => evAt(5, 'x', { day: undefined, at, until, ...more });
  const malformed = [
    ['an id that is not 32 hex digits', evAt(5, 'x', { id: 'ab'.repeat(15) })],
    ['an id in capitals', evAt(5, 'x', { id: 'AB'.repeat(16) })],
    ['both a day and a start', evAt(5, 'x', { at: T0, until: T0 + 1 })],
    ['neither a day nor a start', evAt(5, 'x', { day: undefined })],
    ['an end not after its start', timed(T0, T0)],
    ['a start with no end', timed(T0, undefined)],
    ['a time past what both apps count exactly', timed(w.org.TIME_MAX, w.org.TIME_MAX + 1)],
    ['a date that does not exist', evAt(5, 'x', { day: '2027-02-29' })],
    ['a last day before the first', evAt(5, 'x', { last_day: '2027-01-22' })],
    ['a last day on a timed event', timed(T0, T0 + 1, { last_day: '2027-01-24' })],
    ['repeat_until without repeat', evAt(5, 'x', { repeat_until: '2027-03-01' })],
    ['repeat_until before the first day', evAt(5, 'x', { repeat: 'daily', repeat_until: '2027-01-01' })],
    ['a colour not #rrggbb', evAt(5, 'x', { color: 'blue' })],
    ['a line break in a title', evAt(5, 'two\nlines')],
    ['a control character in a place', evAt(5, 'x', { place: 'a\u0007b' })],
  ];
  const want = new Map();
  for (const [what, act] of over) want.set(await w.sign(w.admin, act, false), [what, 'over_limit']);
  const atLimits = evAt(3, wide(L.title), { place: wide(L.place), details: wide(L.details) });
  want.set(await w.sign(w.admin, { act: 'event', event: atLimits }, false), ['the event at the limits', null]);
  want.set(await w.sign(w.admin, { act: 'announce', id: '04'.repeat(16), text: wide(L.announce) }, false), ['the announcement at the limit', null]);
  for (const [what, ev] of malformed) {
    const clean = Object.fromEntries(Object.entries(ev).filter(([, v]) => v !== undefined));
    want.set(await w.sign(w.admin, { act: 'event', event: clean }, false), [what, 'malformed']);
  }
  want.set(await w.sign(w.admin, { act: 'announce', id: 'nope', text: 'Hello' }, false), ['an announcement whose id is not 32 hex digits', 'malformed']);
  want.set(await w.sign(w.admin, { act: 'event', event: evAt(6, 'Fine', { details: 'Line one\n\tLine two' }) }, false), ['details with lines', null]);
  const st = await w.fold();
  for (const l of st.log) {
    if (!want.has(l.entryId)) continue;
    const [what, refused] = want.get(l.entryId);
    assert.equal(l.refused, refused, what);
  }
  assert.deepEqual([...st.events.keys()].sort(), [atLimits.id, evAt(6, '').id].sort(), 'only the event at the limits and the one with lines');
  assert.deepEqual(st.events.get(atLimits.id).event, { ...atLimits, cancelled: false });
  assert.deepEqual([...st.announcements.keys()], ['04'.repeat(16)]);
  for (const d of ['2028-02-29', '2000-02-29', '2027-12-31']) assert.ok(w.org.isDate(d), d);
  for (const d of ['1900-02-29', '2027-13-01', '2027-00-10', '2027-04-31', '27-01-01', '2027/01/01', '2027-1-01x']) assert.ok(!w.org.isDate(d), d);
});

// An event at its field limits, and an announcement at its limit, each following the most entries an
// entry may (16), packs into one organisation note within NOTE_BYTES_MAX (web/shared/org-mail.js
// packNotes; delivery itself unchanged), as src/gui/org_mail_tests.rs checks the desktop's packer.
// Red first, 2026-12-10: with ITEM_LIMITS.details raised to 12,000 (and the event built at it), "the
// event at its limits packs into one note within the limit" failed (one note of 74,502 carried bytes).
test('rung 3c: an event at the field limits packs into one note', async () => {
  const w = await rung3World();
  const mail = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'org-mail.js')).href);
  const L = w.org.ITEM_LIMITS;
  const prev = Array.from({ length: w.org.PREV_MAX }, (_, i) => i.toString(16).padStart(2, '0').repeat(32));
  const noble = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
  const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(2));
  const signer = { authorPublicKey: kp.publicKey, sign: async (m) => noble.ml_dsa65.sign(m, kp.secretKey), blake3: w.blake3, createdAt: 1_800_000_000_000, prev };
  const full = { id: 'ff'.repeat(16), title: wide(L.title), at: 1_800_000_000_000, until: 1_800_003_600_000, repeat: 'monthly', repeat_until: '2099-12-31', place: wide(L.place), details: wide(L.details), color: '#abcdef', cancelled: true };
  assert.equal(w.org.eventProblem(full), null, 'the event is at its limits, not over them');
  const ev = await w.org.buildEntry(w.orgId, { act: 'event', event: full }, signer);
  const an = await w.org.buildEntry(w.orgId, { act: 'announce', id: 'fe'.repeat(16), text: wide(L.announce), withdrawn: true }, signer);
  for (const [what, e] of [['the event at its limits', ev], ['the announcement at its limit', an]]) {
    const notes = mail.packNotes(w.orgId, [e.submission]);
    assert.equal(notes.length, 1, `${what} packs into one note`);
    const bytes = mail.carriedBytes(notes[0].text);
    assert.ok(bytes <= mail.NOTE_BYTES_MAX, `${what} packs into one note within the limit (${bytes} carried bytes)`);
  }
});

// ── BUG-516 (2026-12-10): both apps read the same signed bytes the same way, or neither reads them ──
// scripts/tests/fixtures/org-canonical-v1.json (scripts/gen-org-canonical-fixture.mjs) holds objects
// whose bytes the two apps used to read differently, each with what both must say; the desktop reads
// the same file (org::tests::a_payload_not_in_its_one_form_is_refused_by_name and its neighbours).

const CANON = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'org-canonical-v1.json'), 'utf8'));
// What a state shows, as the desktop's test writes it.
const summary = (org, st) => ({ name: st.name, about: st.about, roles: st.roles.map((r) => r.id), events: [...st.events.keys()].sort(), handover: !!org.openTransfer(st, CANON.now) });
// The refusal of `entry` (null when applied) and the state, once `extra` is folded after the base log.
async function verdictOf(extra, entry) {
  const { org, blake3, pqVerify } = await deps();
  const { state } = await org.fold(CANON.org, [...CANON.base, ...extra], CANON.now, { blake3, pqVerify });
  const line = state.log.find((l) => l.entryId === entry);
  return { refused: line ? line.refused : 'not in the log', state: summary(org, state) };
}

// Red first, 2026-12-10, with org-log.js and canonical-cbor.js as they were (payloadOf on the plain
// decodeCanonicalCbor, String.prototype.trim, verifyObjectSubmission), 11 of the 14 read otherwise:
// the repeated key applied, naming the organisation "Beta" (the desktop, unfixed, "Alpha"); the event
// with a repeated key, unsorted keys ("Gamma"), the longer integer (the role "crew") and bytes left
// over ("Epsilon") applied, as on the unfixed desktop; the float start and the float handover end
// applied here and were malformed there; the empty payload was dropped (not in the log) where the
// desktop called it malformed; a __proto__ key gave the name "Proto" through the prototype; the
// byte-order mark was stripped ("Bom"); a name of only that mark was malformed. The indefinite map,
// the key that is not text and the number directory were already malformed here, applied there.
test('BUG-516: a payload not in its one form is refused by name; the rest read alike', async () => {
  const { org, blake3, pqVerify } = await deps();
  const base = (await org.fold(CANON.org, CANON.base, CANON.now, { blake3, pqVerify })).state;
  assert.deepEqual(summary(org, base), CANON.base_state);
  const wrong = [];
  for (const c of CANON.entries) {
    const got = await verdictOf([c.object], c.entry);
    if (got.refused !== c.refused || JSON.stringify(got.state) !== JSON.stringify(c.state)) wrong.push(`${c.name}: refused ${got.refused}, state ${JSON.stringify(got.state)}`);
  }
  assert.deepEqual(wrong, [], 'read otherwise than the record says');
});

// Red first, 2026-12-10, with org-log.js as it was: both founded one, "Beta" and "Alpha" (the
// desktop, unfixed, founded "Alpha" twice).
test('BUG-516: a founding not in its one form founds nothing', async () => {
  const { org, blake3, pqVerify } = await deps();
  const wrong = [];
  for (const c of CANON.foundings) {
    const { state, error } = await org.fold(c.org, [c.object], CANON.now, { blake3, pqVerify });
    if (error !== 'no_founding') wrong.push(`${c.name}: founded ${JSON.stringify(state && state.name)}`);
  }
  assert.deepEqual(wrong, [], 'founded what the record says founds nothing');
});

// Red first, 2026-12-10, with org-log.js as it was (atob, defaults, no word for an unreadable object,
// no check of what serde_json refuses), 10 of the 13 read otherwise: the time past 2^53 - 1, the
// missing payload_encoding and the number space_id opened and were dropped; the unpadded, broken and
// odd-bit base64, the unpaired surrogate, the number past a double's range and both nestings opened
// and applied. The time and versions written 1.0 and the field written twice already read as
// recorded here.
test('BUG-516: a carried text reads the same in both apps', async () => {
  const { org } = await deps();
  const wrong = [];
  for (const c of CANON.texts) {
    const p = org.parseBundle(c.text);
    if ((p.error || null) !== c.error) { wrong.push(`${c.name}: ${p.error ? 'refused as ' + p.error : 'opened'}` + (p.error ? '' : `, refused ${(await verdictOf(p.objects, c.entry)).refused}`)); continue; }
    if (p.error) continue;
    assert.equal(p.org, CANON.org);
    const got = await verdictOf(p.objects, c.entry);
    if (got.refused !== c.refused || JSON.stringify(got.state) !== JSON.stringify(c.state)) wrong.push(`${c.name}: opened, refused ${got.refused}, state ${JSON.stringify(got.state)}`);
  }
  assert.deepEqual(wrong, [], 'read otherwise than the record says');
});

// The decoder itself refuses each prohibited encoding the rules name (the twin of encoding::tests::
// the_decoder_refuses_every_prohibited_encoding). Red first, 2026-12-10: with canonical-cbor.js as it
// was, "decodeCanonicalCborStrict is not a function"; with the round-trip comparison taken out of
// decodeCanonicalCborStrict, "Missing expected exception: unsorted keys". (A repeated key is refused
// twice over here: the object keeps one value, so the round trip is shorter than the bytes too.)
// BUG-517 (2026-12-13) removed the plain decoder the strict read stood beside and gave the strict one
// its name, decodeCanonicalCbor: a float and a repeated key, which the plain one read, are refused by
// the one decoder, and the shared fixture signed-object-canonical-v1.json holds the rest
// (signed-object-canonical-web.test.js). Red first for that, 2026-12-13, with canonical-cbor.js as
// it was at feb0a73f5: "Missing expected exception: a repeated key already in order".
test('BUG-516, BUG-517: the one decoder refuses every prohibited encoding', async () => {
  const cbor = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'canonical-cbor.js')).href);
  const good = cbor.cborMap([[cbor.cborText('a'), cbor.cborUint(1)], [cbor.cborText('bb'), cbor.cborText('x')]]);
  assert.deepEqual({ ...cbor.decodeCanonicalCbor(good) }, { a: 1, bb: 'x' });
  let deep = cbor.cborUint(1);
  for (let i = 0; i < cbor.STRICT_MAX_NESTING; i++) deep = cbor.cborArray([deep]);
  assert.doesNotThrow(() => cbor.decodeCanonicalCbor(deep), `${cbor.STRICT_MAX_NESTING} arrays deep is read`);
  const cases = [
    ['a repeated key already in order', [0xa2, 0x61, 0x61, 0x01, 0x61, 0x61, 0x02]],
    ['unsorted keys', [0xa2, 0x62, 0x62, 0x62, 0x01, 0x61, 0x61, 0x02]],
    ['a longer integer than needed', [0xa1, 0x61, 0x61, 0x18, 0x05]],
    ['a longer text length than needed', [0xa1, 0x61, 0x61, 0x78, 0x01, 0x78]],
    ['an indefinite-length map', [0xbf, 0x61, 0x61, 0x01, 0xff]],
    ['a float', [0xa1, 0x61, 0x61, 0xfb, 0x3f, 0xf0, 0, 0, 0, 0, 0, 0]],
    ['a tag', [0xc1, 0x01]],
    ['bytes left over', [0xa1, 0x61, 0x61, 0x01, 0x00]],
    ['a key that is not text', [0xa1, 0x01, 0x02]],
    ['nested too deep', [...cbor.cborArray([deep])]],
    ['text that is not UTF-8', [0x61, 0xff]],
    ['bytes that end early', [0x62, 0x61]],
  ];
  for (const [what, bytes] of cases) assert.throws(() => cbor.decodeCanonicalCbor(new Uint8Array(bytes)), undefined, what);
  // No plain read is left: the float an offering's amount was and two repeated keys are refused.
  assert.throws(() => cbor.decodeCanonicalCbor(new Uint8Array([0xa1, 0x61, 0x61, 0xfb, 0x3f, 0xf8, 0, 0, 0, 0, 0, 0])), undefined, 'a float amount');
  assert.equal(cbor.decodeCanonicalCborStrict, undefined, 'no second decoder');
  // A byte-order mark is kept, as Rust keeps it.
  assert.equal(cbor.decodeCanonicalCbor(cbor.cborText('﻿x')), '﻿x');
});
