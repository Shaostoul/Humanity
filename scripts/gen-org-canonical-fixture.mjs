// Writes scripts/tests/fixtures/org-canonical-v1.json (BUG-516, 2026-12-10): organisation objects
// whose signed bytes the two apps used to read differently, each signed with real ML-DSA-65 by the
// organisation's owner (who holds every permission) and what both apps must now say about it
// written by hand beside it. Both apps read the frozen file: org::tests::
// a_payload_not_in_its_one_form_is_refused_by_name and its neighbours on the desktop,
// scripts/tests/org-log-web.test.js on the website.
//
// Three kinds of case, each folded on its own after the small base log (the founding, an invitation
// and its acceptance, so a handover has someone to name):
//   - entries: a change whose payload bytes are not the canonical encoding of what they hold (a
//     repeated key, a float where a whole number goes, unsorted keys, a longer integer than needed,
//     an indefinite length, bytes left over, a key that is not text, no bytes at all) is refused as
//     malformed in both; and a few the two apps read differently for other reasons (a key named
//     __proto__, a byte-order mark, a directory that is a number) read the one way in both;
//   - foundings: a founding whose payload is not canonical founds nothing in either app;
//   - texts: carried texts whose JSON the two apps read differently (a number written 1.0, a time past
//     2^53 - 1, base64 not in its one form, a missing field, an unpaired surrogate, a number past a
//     double's range, nesting too deep) open, or are refused with the same word, in both.
//
// Run once: node scripts/gen-org-canonical-fixture.mjs. It refuses to write unless the website's own
// reading agrees with every hand-written expectation. Never regenerate a committed fixture to make a
// test pass: the file is the contract between the two apps.

import { fileURLToPath, pathToFileURL } from 'node:url';
import { join } from 'node:path';
import { writeFileSync, readFileSync } from 'node:fs';

const REPO = join(fileURLToPath(import.meta.url), '..', '..');
const noble = await import(pathToFileURL(join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
const org = await import(pathToFileURL(join(REPO, 'web', 'shared', 'org-log.js')).href);
const cbor = await import(pathToFileURL(join(REPO, 'web', 'shared', 'canonical-cbor.js')).href);
const { buildSignedObject } = await import(pathToFileURL(join(REPO, 'web', 'shared', 'pq-object.js')).href);

const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
const deps = { blake3, pqVerify };
const person = (n) => {
  const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(n));
  return { pub: kp.publicKey, sign: async (m) => noble.ml_dsa65.sign(m, kp.secretKey) };
};
const [owner, heir] = [1, 2].map(person);

// ── CBOR written by hand: what the canonical encoder never writes ──
const cat = (...parts) => { const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0)); let o = 0; for (const p of parts) { out.set(p, o); o += p.length; } return out; };
const t = (s) => cbor.cborText(s);
const u = (n) => cbor.cborUint(n);
const raw = (...b) => new Uint8Array(b);
// A map with its pairs in the order given, repeats kept (fewer than 24 pairs).
const asWritten = (pairs) => cat(raw(0xa0 | pairs.length), ...pairs.flat());
// A map of indefinite length.
const indefinite = (pairs) => cat(raw(0xbf), ...pairs.flat(), raw(0xff));
// A canonical map.
const map = (pairs) => cbor.cborMap(pairs);
// A float64 (CBOR 0xfb).
const f64 = (x) => { const b = new Uint8Array(9); b[0] = 0xfb; new DataView(b.buffer).setFloat64(1, x); return b; };
const roleCbor = (r) => map([[t('id'), t(r.id)], [t('name'), t(r.name)], [t('perms'), cbor.cborArray(r.perms.map(t))], [t('rank'), u(r.rank)]]);

const T0 = 1_800_000_000_000;
const HOUR = 3_600_000;
let clock = T0;
const book = org.roleBookFrom(JSON.parse(readFileSync(join(REPO, 'data', 'orgs', 'roles.json'), 'utf8')));
const NAME = 'Cart crew';
const ABOUT = 'Saturdays';
const founding = await org.buildFounding({ name: NAME, about: ABOUT, directory: 'members', roles: book.roles }, { authorPublicKey: owner.pub, sign: owner.sign, blake3, createdAt: clock });
const orgId = founding.objectId;
const base = [founding.submission];
async function step(who, act) {
  clock += 1000;
  const prev = (await org.fold(orgId, base, clock, deps)).state.heads;
  const e = await org.buildEntry(orgId, act, { authorPublicKey: who.pub, sign: who.sign, blake3, createdAt: clock, prev });
  base.push(e.submission);
  return e.objectId;
}
const inv = await step(owner, { act: 'invite', who: heir.pub, role: 'member', until: T0 + 30 * 86_400_000 });
await step(heir, { act: 'accept', invite: inv });
const prev = (await org.fold(orgId, base, clock, deps)).state.heads;

// One change by the owner, after the base log, whose payload is exactly `payload`.
async function signed(payload, opts = {}) {
  clock += 1000;
  return buildSignedObject({ objectType: org.ENTRY_TYPE, payload, references: [orgId, ...prev], authorPublicKey: owner.pub, sign: owner.sign, blake3, createdAt: opts.createdAt ?? clock, spaceId: opts.spaceId });
}

// What a state shows, the same in both apps' tests: the name, the About, the role ids, the event ids
// and whether a handover is open.
const baseRoles = book.roles.map((r) => r.id);
const unchanged = { name: NAME, about: ABOUT, roles: baseRoles, events: [], handover: false };
const EV1 = 'e1'.repeat(16);
const EV2 = 'e2'.repeat(16);
const AT = T0 + 8 * 86_400_000;

const entryCases = [
  // The required cases: refused as malformed, the same in both apps.
  ['a repeated key in the payload', asWritten([[t('act'), t('settings')], [t('name'), t('Alpha')], [t('name'), t('Beta')]]), 'malformed', unchanged],
  ['a repeated key inside the event', map([[t('act'), t('event')], [t('event'), asWritten([[t('id'), t(EV1)], [t('day'), t('2027-01-23')], [t('title'), t('First')], [t('title'), t('Second')]])]]), 'malformed', unchanged],
  ['a float where an event\'s start goes', map([[t('act'), t('event')], [t('event'), asWritten([[t('at'), f64(AT)], [t('id'), t(EV2)], [t('title'), t('Float start')], [t('until'), u(AT + HOUR)]])]]), 'malformed', unchanged],
  ['a float where a handover\'s end goes', asWritten([[t('act'), t('transfer')], [t('who'), cbor.cborBytes(heir.pub)], [t('until'), f64(T0 + 9 * 86_400_000)]]), 'malformed', unchanged],
  ['unsorted keys', asWritten([[t('name'), t('Gamma')], [t('act'), t('settings')]]), 'malformed', unchanged],
  ['an integer longer than it needs', map([[t('act'), t('role_set')], [t('role'), asWritten([[t('id'), t('crew')], [t('name'), t('Crew')], [t('rank'), raw(0x18, 10)], [t('perms'), cbor.cborArray([])]])]]), 'malformed', unchanged],
  ['an indefinite-length map', indefinite([[t('act'), t('settings')], [t('name'), t('Delta')]]), 'malformed', unchanged],
  ['bytes left over', cat(map([[t('act'), t('settings')], [t('name'), t('Epsilon')]]), raw(0x00)), 'malformed', unchanged],
  ['a key that is not text', map([[u(1), t('x')], [t('act'), t('settings')], [t('about'), t('Keyed')]]), 'malformed', unchanged],
  ['no payload at all', new Uint8Array(0), 'malformed', unchanged],
  // Read differently for other reasons, the same now.
  ['a directory that is a number', map([[t('act'), t('settings')], [t('name'), t('Zeta')], [t('directory'), u(5)]]), 'malformed', unchanged],
  ['a key named __proto__ is an ordinary key', map([[t('act'), t('settings')], [t('about'), t('Plain')], [t('__proto__'), map([[t('name'), t('Proto')]])]]), null, { ...unchanged, about: 'Plain' }],
  ['a name that begins with a byte-order mark keeps it', map([[t('act'), t('settings')], [t('name'), t('﻿Bom')]]), null, { ...unchanged, name: '﻿Bom' }],
  ['a name of only a byte-order mark is a name', map([[t('act'), t('settings')], [t('name'), t('﻿')]]), null, { ...unchanged, name: '﻿' }],
];
const entries = [];
for (const [name, payload, refused, state] of entryCases) {
  const e = await signed(payload);
  entries.push({ name, entry: e.objectId, refused, state, object: e.submission });
}

// Foundings whose payload is not canonical: each would be its own organisation; neither app founds it.
const rolesBytes = cbor.cborArray(book.roles.map(roleCbor));
const foundingCases = [
  ['a founding with a repeated key', asWritten([[t('name'), t('Alpha')], [t('name'), t('Beta')], [t('about'), t('')], [t('roles'), rolesBytes], [t('directory'), t('members')]])],
  ['a founding with unsorted keys', asWritten([[t('about'), t('')], [t('name'), t('Alpha')], [t('roles'), rolesBytes], [t('directory'), t('members')]])],
];
const foundings = [];
for (const [name, payload] of foundingCases) {
  clock += 1000;
  const f = await buildSignedObject({ objectType: org.FOUNDING_TYPE, payload, authorPublicKey: owner.pub, sign: owner.sign, blake3, createdAt: clock });
  foundings.push({ name, org: f.objectId, object: f.submission });
}

// Carried texts: one object each, written as JSON by hand where the case needs it.
const settings = (about) => map([[t('act'), t('settings')], [t('about'), t(about)]]);
const bundle = (objJson, hum = '1') => `{"hum_org":${hum},"org":"${orgId}","objects":[${objJson}]}`;
const once = (s, a, b) => { if (s.split(a).length !== 2) throw new Error(`not exactly once: ${a}`); return s.replace(a, b); };
const textCases = [];
async function text(name, about, edit, expect, opts = {}) {
  const e = await signed(settings(about), opts);
  const sub = { ...e.submission };
  if (typeof sub.created_at === 'bigint') sub.created_at = 0; // written by `edit`
  textCases.push({ name, text: edit(JSON.stringify(sub)), entry: e.objectId, ...expect });
}
const opens = (about) => ({ error: null, refused: null, state: { ...unchanged, about } });
const refused = (word) => ({ error: word, refused: null, state: null });
await text('a time written with .0 is that whole number', 'Float time', (j) => bundle(j.replace(/"created_at":(\d+)/, '"created_at":$1.0')), opens('Float time'));
await text('versions written 1.0 and 1e0 are 1', 'Written as 1.0', (j) => bundle(once(once(j, '"protocol_version":1', '"protocol_version":1e0'), '"payload_schema_version":1', '"payload_schema_version":1.0'), '1.0'), opens('Written as 1.0'));
await text('a field written twice: the last counts', 'Twice', (j) => bundle('{"created_at":1,' + j.slice(1)), opens('Twice'));
const PAST = 9007199254740993n; // 2^53 + 1: a double holds 2^53 there
await text('a time past 2^53 - 1', 'Too late', (j) => bundle(once(j, '"created_at":0', `"created_at":${PAST}`)), refused('unreadable'), { createdAt: PAST });
await text('base64 without its padding', 'Unpadded', (j) => { const s = JSON.parse(j).payload_b64; if (!s.endsWith('=')) throw new Error('pick an about that pads'); return bundle(once(j, s, s.replace(/=+$/, ''))); }, refused('unreadable'));
await text('a line break inside base64', 'Broken line', (j) => { const s = JSON.parse(j).author_public_key_b64; return bundle(once(j, s, s.slice(0, 76) + '\\n' + s.slice(76))); }, refused('unreadable'));
await text('base64 with the unused bits set', 'Spare bits', (j) => {
  const s = JSON.parse(j).payload_b64;
  if (!s.endsWith('==')) throw new Error('pick an about whose payload leaves four unused bits');
  const A = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  const last = s[s.length - 3];
  return bundle(once(j, s, s.slice(0, -3) + A[A.indexOf(last) ^ 1] + '=='));
}, refused('unreadable'));
await text('no payload_encoding', 'No encoding', (j) => bundle(once(j, ',"payload_encoding":"cbor_canonical_v1"', '')), refused('unreadable'));
await text('a space_id that is a number', 'Numbered', (j) => bundle(once(j, '{', '{"space_id":5,')), refused('unreadable'));
await text('an unpaired surrogate', 'Surrogate', (j) => bundle(once(j, '"space_id":"�"', '"space_id":"\\ud800"')), refused('no_bundle'), { spaceId: '�' });
await text('a number past a double\'s range', 'Huge', (j) => bundle(once(j, '{', '{"note":1e400,')), refused('no_bundle'));
await text('nested 130 deep', 'Deep', (j) => bundle(once(j, '{', `{"note":${'['.repeat(130)}${']'.repeat(130)},`)), refused('no_bundle'));
await text('nested 40 deep', 'Deeper than 32', (j) => bundle(once(j, '{', `{"note":${'['.repeat(40)}${']'.repeat(40)},`)), refused('no_bundle'));

const now = clock + 1000;

// What the website now says, against the hand-written expectations.
const summary = (st) => ({ name: st.name, about: st.about, roles: st.roles.map((r) => r.id), events: [...st.events.keys()].sort(), handover: !!org.openTransfer(st, now) });
const problems = [];
const baseState = (await org.fold(orgId, base, now, deps)).state;
if (JSON.stringify(summary(baseState)) !== JSON.stringify(unchanged)) problems.push(['the base log', summary(baseState)]);
async function verdict(objects, entry) {
  const { state, error } = await org.fold(orgId, [...base, ...objects], now, deps);
  if (error) return { error };
  const line = state.log.find((l) => l.entryId === entry);
  return { refused: line ? line.refused : 'not in the log', state: summary(state) };
}
for (const c of entries) {
  const got = await verdict([c.object], c.entry);
  if (got.refused !== c.refused || JSON.stringify(got.state) !== JSON.stringify(c.state)) problems.push([c.name, got]);
}
for (const c of foundings) {
  const { error } = await org.fold(c.org, [c.object], now, deps);
  if (error !== 'no_founding') problems.push([c.name, error]);
}
for (const c of textCases) {
  const p = org.parseBundle(c.text);
  if ((p.error || null) !== c.error) { problems.push([c.name, p.error]); continue; }
  if (p.error) continue;
  const got = await verdict(p.objects, c.entry);
  if (got.refused !== c.refused || JSON.stringify(got.state) !== JSON.stringify(c.state)) problems.push([c.name, got]);
}
if (problems.length) {
  console.error('the website disagrees with the hand-written expectation:');
  console.error(JSON.stringify(problems, (k, v) => (typeof v === 'bigint' ? String(v) : v), 1));
  process.exit(1);
}

const out = {
  _purpose: 'BUG-516: organisation objects whose signed bytes the two apps read differently, signed by the website (scripts/gen-org-canonical-fixture.mjs), with what both apps must say. Each case is folded after `base` on its own. Never regenerate it to make a test pass.',
  org: orgId,
  now,
  base,
  base_state: unchanged,
  entries,
  foundings,
  texts: textCases,
};
const path = join(REPO, 'scripts', 'tests', 'fixtures', 'org-canonical-v1.json');
// Written as ASCII: the byte-order marks the cases hold are escapes, never characters an editor could drop.
writeFileSync(path, JSON.stringify(out, null, 1).replace(/[\u007f-\uffff]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`) + '\n');
console.log(`wrote ${path}: ${entries.length} changes, ${foundings.length} foundings, ${textCases.length} texts, org ${orgId}`);
