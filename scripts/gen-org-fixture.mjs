// Writes scripts/tests/fixtures/org-log-v1.json: an organisation's log built and signed by the
// WEBSITE's code (web/shared/org-log.js over pq-object.js, real ML-DSA-65 from the vendored noble
// bundle), with what its fold must say written by hand beside each step. Both apps then fold the
// frozen file: scripts/tests/org-log-web.test.js (the website) and
// org::tests::the_frozen_log_folds_as_recorded (the desktop, which so checks the website's
// signatures and encoding). docs/design/organisations.md, section 8. Rebuilt on purpose for rung 2
// (2026-11-15: prev, a handover, a voided change, a held entry) and for rung 3c (2026-12-10: events
// and announcements, each permission refused and applied, an event replaced by id, one cancelled, an
// announcement withdrawn, a field over its limit, an unreadable event, a removed admin's unseen event
// voided); the first four entries and the last one ("admin takes it") keep their places, which
// scripts/tests/org-log-web.test.js names.
//
// Run once: node scripts/gen-org-fixture.mjs. It refuses to write unless the website's own fold
// agrees with every hand-written expectation. Never regenerate a committed fixture to make a test
// pass: the file is the contract between the two apps (and the shape a saved log has, so the
// desktop's "a saved log still opens" test reads it too).

import { fileURLToPath, pathToFileURL } from 'node:url';
import { join } from 'node:path';
import { writeFileSync, readFileSync } from 'node:fs';

const REPO = join(fileURLToPath(import.meta.url), '..', '..');
const noble = await import(pathToFileURL(join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
const org = await import(pathToFileURL(join(REPO, 'web', 'shared', 'org-log.js')).href);

const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
const person = (n) => {
  const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(n));
  return { pub: kp.publicKey, sign: async (m) => noble.ml_dsa65.sign(m, kp.secretKey) };
};
const [owner, admin, mo, shy, x, r, ed] = [1, 2, 3, 4, 5, 6, 7].map(person);

const T0 = 1_800_000_000_000;
let clock = T0;
const book = org.roleBookFrom(JSON.parse(readFileSync(join(REPO, 'data', 'orgs', 'roles.json'), 'utf8')));
const founding = await org.buildFounding(
  { name: 'Cart crew', about: 'Saturday cans, Kitsap', directory: 'members', roles: book.roles },
  { authorPublicKey: owner.pub, sign: owner.sign, blake3, createdAt: clock },
);
const orgId = founding.objectId;
const subs = [founding.submission];
const steps = [];
const ids = {};
// The heads of the log so far: what an app signing now names as its `prev` (rung 2).
async function heads() {
  const { state } = await org.fold(orgId, subs, clock, { blake3, pqVerify });
  return state.heads;
}
// Sign `act` one second on, following the heads (or `opts.prev`, dated `opts.at`), and keep it.
async function step(name, who, act, refused = null, opts = {}) {
  clock += 1000;
  const prev = opts.prev || await heads();
  const at = opts.at || clock;
  const { objectId, submission } = await org.buildEntry(orgId, act, { authorPublicKey: who.pub, sign: who.sign, blake3, createdAt: at, prev });
  subs.push(submission);
  ids[name] = objectId;
  steps.push({ name, entry: objectId, refused, at });
  return objectId;
}
const until = () => clock + 7 * 86_400_000;

await step('invite admin', owner, { act: 'invite', who: admin.pub, role: 'admin', until: until() });
await step('admin accepts', admin, { act: 'accept', invite: ids['invite admin'] });
await step('invite mo', admin, { act: 'invite', who: mo.pub, role: 'member', until: until() });
await step('mo accepts', mo, { act: 'accept', invite: ids['invite mo'] });
await step('invite shy', admin, { act: 'invite', who: shy.pub, role: 'member', until: until() });
await step('shy accepts', shy, { act: 'accept', invite: ids['invite shy'] });
await step('shy keeps to organisers', shy, { act: 'listing', name: 'Shy', level: 'organisers' });
await step('mo names herself', mo, { act: 'listing', name: 'Mo', level: 'members' });
await step('invite x', admin, { act: 'invite', who: x.pub, role: 'member', until: until() });
await step('mo accepts for x', mo, { act: 'accept', invite: ids['invite x'] }, 'not_the_invitee');
await step('owner defines driver', owner, { act: 'role_set', role: { id: 'driver', name: 'Driver', rank: 20, perms: ['calendar.edit'] } });
await step('admin makes mo a driver', admin, { act: 'assign', who: mo.pub, role: 'driver' });
await step('mo tries to remove shy', mo, { act: 'remove', who: shy.pub }, 'lacks_permission');
await step('admin tries to define', admin, { act: 'role_set', role: { id: 'boss', name: 'Boss', rank: 5, perms: [] } }, 'lacks_permission');
await step('invite r', admin, { act: 'invite', who: r.pub, role: 'member', until: until() });
await step('r accepts', r, { act: 'accept', invite: ids['invite r'] });
await step('admin removes r', admin, { act: 'remove', who: r.pub });
await step('admin tries to remove owner', admin, { act: 'remove', who: owner.pub }, 'owner_stays');
await step('owner renames', owner, { act: 'settings', name: 'Cart crew of Kitsap', about: null, directory: null });
// Rung 3c (2026-12-10, section 8c.2): events need calendar.edit (the admin has it, and so does Mo as a
// driver), announcements announce.post (the admin only); a later entry with an id replaces every
// field; a cancelled event and a withdrawn announcement stay, marked; a field over its limit is
// refused by name and an unreadable event is malformed; a removed admin's event the owner had not
// seen when removing them is voided by the checkpoint.
const EV = { cart: 'ca'.repeat(16), picnic: 'b1'.repeat(16), long: '0e'.repeat(16), twice: '2e'.repeat(16), ed: 'ed'.repeat(16) };
const AN = { move: 'a0'.repeat(16), old: 'a1'.repeat(16) };
const HOUR = 3_600_000;
const cartDay = { id: EV.cart, title: 'Cart day', at: T0 + 8 * 86_400_000 + HOUR, until: T0 + 8 * 86_400_000 + 4 * HOUR, repeat: 'weekly', repeat_until: '2027-03-27', place: 'Kitsap Mall, north door', details: 'Bring gloves.\nWe meet at the cart.', color: '#2e86c1' };
const cartMoved = { id: EV.cart, title: 'Cart day (moved)', day: '2027-01-30' };
const picnic = { id: EV.picnic, title: 'Picnic', day: '2027-06-12', last_day: '2027-06-13', place: 'The park' };
await step('shy adds an event', shy, { act: 'event', event: { id: EV.cart, title: 'My idea', day: '2027-01-23' } }, 'lacks_permission');
await step('admin adds the cart day', admin, { act: 'event', event: cartDay });
await step('mo moves the cart day', mo, { act: 'event', event: cartMoved });
await step('admin adds the picnic', admin, { act: 'event', event: picnic });
await step('admin cancels the picnic', admin, { act: 'event', event: { ...picnic, cancelled: true } });
await step('admin adds a title too long', admin, { act: 'event', event: { id: EV.long, title: 'x'.repeat(121), day: '2027-02-01' } }, 'over_limit');
await step('admin adds an event with two times', admin, { act: 'event', event: { id: EV.twice, title: 'Both', day: '2027-02-01', at: T0, until: T0 + HOUR } }, 'malformed');
await step('mo announces', mo, { act: 'announce', id: AN.move, text: 'Cart day moves.' }, 'lacks_permission');
await step('admin announces', admin, { act: 'announce', id: AN.move, text: 'Cart day moves to the 30th.' });
await step('admin edits the announcement', admin, { act: 'announce', id: AN.move, text: 'Cart day moves to the 30th.\nSame place, 9 to noon.' });
await step('admin posts old news', admin, { act: 'announce', id: AN.old, text: 'Old news' });
await step('admin withdraws old news', admin, { act: 'announce', id: AN.old, text: 'Old news', withdrawn: true });
await step('owner invites ed as admin', owner, { act: 'invite', who: ed.pub, role: 'admin', until: until() });
await step('ed accepts', ed, { act: 'accept', invite: ids['owner invites ed as admin'] });
const edSeen = await heads();
// Ed signs an event; the owner, not having seen it, removes Ed: the removal is a checkpoint for Ed.
await step('ed adds an event unseen', ed, { act: 'event', event: { id: EV.ed, title: 'Not on the calendar', day: '2027-02-02' } }, 'voided', { prev: edSeen });
await step('owner removes ed', owner, { act: 'remove', who: ed.pub }, null, { prev: edSeen });
// Rung 2 (2026-11-15): the owner offers the organisation to the admin; only the member it names can
// take it, and taking it moves the owner role. A change the old owner signed meanwhile, which the
// new owner had not seen when taking it, is voided (the checkpoint).
await step('owner offers to admin', owner, { act: 'transfer', who: admin.pub, until: until() });
await step('mo takes it', mo, { act: 'accept_transfer', transfer: ids['owner offers to admin'] }, 'not_the_recipient');
const seen = await heads();
await step('owner renames unseen', owner, { act: 'settings', name: 'Not seen', about: null, directory: null }, 'voided', { prev: seen, at: clock + 500 });
await step('admin takes it', admin, { act: 'accept_transfer', transfer: ids['owner offers to admin'] }, null, { prev: seen });
// A held entry: it follows a change this log does not hold (made, never kept), so it waits.
const unkept = await org.buildEntry(orgId, { act: 'listing', name: 'Mo M', level: 'members' }, { authorPublicKey: mo.pub, sign: mo.sign, blake3, createdAt: clock + 100, prev: await heads() });
const heldEntry = await org.buildEntry(orgId, { act: 'listing', name: 'Mo again', level: 'members' }, { authorPublicKey: mo.pub, sign: mo.sign, blake3, createdAt: clock + 200, prev: [unkept.objectId] });
subs.push(heldEntry.submission);
const now = clock + 1000;

const did = (k) => org.didFor(k, blake3);
const expect = {
  name: 'Cart crew of Kitsap',
  directory: 'members',
  roles: ['owner', 'admin', 'member', 'driver'],
  members: Object.fromEntries([
    [did(owner.pub), { role: 'admin', name: null, listing: 'members' }],
    [did(admin.pub), { role: 'owner', name: null, listing: 'members' }],
    [did(mo.pub), { role: 'driver', name: 'Mo', listing: 'members' }],
    [did(shy.pub), { role: 'member', name: 'Shy', listing: 'organisers' }],
  ].sort()),
  open_invites: [ids['invite x']],
  // The directory as Mo (an ordinary member) reads it, and as the admin does.
  directory_as_member: { named: 3, private: 1 },
  directory_as_admin: { named: 4, private: 0 },
  // A stranger (x, who never accepted) reads neither.
  stranger_refused: 'not_a_member',
  held: 1,
  // Rung 3c: each event by its id, as the last applied entry set it, and who signed that entry (every
  // field the earlier entry had and this one leaves out is gone); a cancelled one kept and marked.
  events: {
    [EV.cart]: { event: { ...cartMoved, cancelled: false }, by: did(mo.pub) },
    [EV.picnic]: { event: { ...picnic, cancelled: true }, by: did(admin.pub) },
  },
  // Each announcement by its id; a withdrawn one kept and marked.
  announcements: {
    [AN.move]: { text: 'Cart day moves to the 30th.\nSame place, 9 to noon.', withdrawn: false, by: did(admin.pub) },
    [AN.old]: { text: 'Old news', withdrawn: true, by: did(admin.pub) },
  },
  // Every entry the log holds counts toward its 10,000: each step, and the held entry.
  changes_used: steps.length + 1,
  // Every line of the log, the founding first: the entry id and why it was refused (null = applied).
  log: [{ entry: orgId, refused: null }, ...steps.map((s) => ({ entry: s.entry, refused: s.refused }))],
};

const { state, error } = await org.fold(orgId, subs, now, { blake3, pqVerify });
if (error) throw new Error(error);
const got = {
  name: state.name,
  directory: state.directory,
  roles: state.roles.map((x) => x.id),
  members: Object.fromEntries([...state.members.values()].map((m) => [m.did, { role: m.role, name: m.name, listing: m.listing }]).sort()),
  open_invites: org.openInvites(state, now).map((i) => i.id),
  directory_as_member: (({ named, private: p }) => ({ named: named.length, private: p }))(org.directoryFor(state, mo.pub)),
  directory_as_admin: (({ named, private: p }) => ({ named: named.length, private: p }))(org.directoryFor(state, admin.pub)),
  stranger_refused: org.directoryFor(state, x.pub).refused,
  held: state.held,
  events: Object.fromEntries([...state.events.values()].map((e) => [e.event.id, { event: e.event, by: did(e.by) }])),
  announcements: Object.fromEntries([...state.announcements.values()].map((a) => [a.id, { text: a.text, withdrawn: a.withdrawn, by: did(a.by) }])),
  changes_used: org.changesUsed(state),
  log: state.log.map((l) => ({ entry: l.entryId, refused: l.refused })),
};
if (JSON.stringify(got) !== JSON.stringify(expect)) {
  console.error('the website fold disagrees with the hand-written expectation:');
  console.error(JSON.stringify({ got, expect }, null, 1));
  process.exit(1);
}
const out = {
  _purpose: 'Frozen organisation log (docs/design/organisations.md, section 8), built and signed by the website (scripts/gen-org-fixture.mjs). Both apps fold it to `expect`; it is also the shape a saved log has. Never regenerate it to make a test pass.',
  hum_org: 1,
  org: orgId,
  now,
  readers: { member: did(mo.pub), admin: did(admin.pub), stranger: did(x.pub) },
  reader_keys: { member: Buffer.from(mo.pub).toString('base64'), admin: Buffer.from(admin.pub).toString('base64'), stranger: Buffer.from(x.pub).toString('base64') },
  expect,
  objects: subs,
};
const path = join(REPO, 'scripts', 'tests', 'fixtures', 'org-log-v1.json');
writeFileSync(path, JSON.stringify(out, null, 1) + '\n');
console.log(`wrote ${path}: ${subs.length} objects, org ${orgId}`);
