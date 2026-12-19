// Writes scripts/tests/fixtures/signed-object-canonical-v1.json (BUG-517, 2026-12-13): the bytes and
// the signed objects the desktop, the relay and the website used to read differently, with what all
// three must now say about each, written by hand beside it. Every app reads the frozen file:
//   - the desktop and the relay's one decoder: encoding::tests::the_shared_fixture_reads_alike
//     (crates/humanity-protocol), and the desktop's reader of a signed object,
//     api_v2::tests::a_signed_object_reads_alike_on_the_desktop (src/net/api_v2.rs);
//   - the relay's door: api_v2_objects::tests::the_relay_door_reads_the_shared_fixture_alike, which
//     posts every object through the relay's own routes;
//   - the website: scripts/tests/signed-object-canonical-web.test.js (decodeCanonicalCbor and
//     pq-object.js verifyObjectSubmission).
//
// Two kinds of case:
//   - payloads: bytes on their own, refused by the one decoder (a repeated key, unsorted keys, a longer
//     integer or length than needed, an indefinite length, a float, a tag, undefined, bytes left over
//     or missing, a key that is not text, nesting past 16, text that is not UTF-8) or read to the value
//     written beside them (a byte-order mark kept, a key named __proto__ an ordinary key, an integer
//     past 2^53, 16 deep);
//   - objects: signed objects as JSON text, each signed with real ML-DSA-65, kept or refused the same
//     everywhere: a payload not in its one form, an encoding the protocol does not define, a number
//     past 2^53 - 1, a missing field, base64 not in its one form, a field of the wrong kind, an
//     unpaired surrogate and a broken signature are refused; a number written 1.0, a field written
//     twice (the last counts) and a served object's extra fields are kept; the retired label
//     xchacha20poly1305_v1 (GitHub issue 8, 2026-12-17) is refused.
//
// A value is written in one tagged form both apps make from what they decoded: an integer
// {"int": "<decimal>"}, text a JSON string, bytes {"bytes": "<hex>"}, an array a JSON array, a map
// {"map": [[key, value], ...]} in its canonical order, and true, false and null as themselves.
//
// Run once: node scripts/gen-signed-object-canonical-fixture.mjs. It refuses to write unless the
// website's own reading agrees with every hand-written expectation. Never regenerate a committed
// fixture to make a test pass: the file is the contract between the three.

import { fileURLToPath, pathToFileURL } from 'node:url';
import { join } from 'node:path';
import { writeFileSync } from 'node:fs';

const REPO = join(fileURLToPath(import.meta.url), '..', '..');
const noble = await import(pathToFileURL(join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
const cbor = await import(pathToFileURL(join(REPO, 'web', 'shared', 'canonical-cbor.js')).href);
const { buildSignedObject, verifyObjectSubmission } = await import(pathToFileURL(join(REPO, 'web', 'shared', 'pq-object.js')).href);

const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(3));
const sign = async (m) => noble.ml_dsa65.sign(m, kp.secretKey);
const hex = (u8) => [...u8].map((x) => x.toString(16).padStart(2, '0')).join('');

// ── CBOR written by hand: what the canonical encoder never writes ──
const cat = (...parts) => { const out = new Uint8Array(parts.reduce((n, p) => n + p.length, 0)); let o = 0; for (const p of parts) { out.set(p, o); o += p.length; } return out; };
const t = (s) => cbor.cborText(s);
const u = (n) => cbor.cborUint(n);
const raw = (...b) => new Uint8Array(b);
const map = (pairs) => cbor.cborMap(pairs);
// A map with its pairs in the order given, repeats kept (fewer than 24 pairs).
const asWritten = (pairs) => cat(raw(0xa0 | pairs.length), ...pairs.flat());
const f64 = (x) => { const b = new Uint8Array(9); b[0] = 0xfb; new DataView(b.buffer).setFloat64(1, x); return b; };
const nested = (n) => cat(new Uint8Array(n).fill(0x81), raw(0x01));

// The tagged form of a decoded value (the header says how).
function tagged(v) {
  if (v === null || v === true || v === false) return v;
  if (typeof v === 'number' || typeof v === 'bigint') return { int: String(v) };
  if (typeof v === 'string') return v;
  if (v instanceof Uint8Array) return { bytes: hex(v) };
  if (Array.isArray(v)) return v.map(tagged);
  return { map: Object.keys(v).map((k) => [k, tagged(v[k])]) };
}

// ── Payloads ──
const payloadCases = [
  // Refused by the one decoder in every app.
  ['a repeated key already in order', raw(0xa2, 0x61, 0x61, 0x01, 0x61, 0x61, 0x02), false],
  ['a repeated key inside a map', cat(raw(0xa1), t('a'), asWritten([[t('b'), u(1)], [t('b'), u(2)]])), false],
  ['unsorted keys', asWritten([[t('bb'), u(1)], [t('a'), u(2)]]), false],
  ['a longer integer than needed', raw(0xa1, 0x61, 0x61, 0x18, 0x05), false],
  ['a longer negative integer than needed', raw(0x38, 0x05), false],
  ['a longer text length than needed', raw(0xa1, 0x61, 0x61, 0x78, 0x01, 0x78), false],
  ['an indefinite-length map', raw(0xbf, 0x61, 0x61, 0x01, 0xff), false],
  ['an indefinite-length text', raw(0x7f, 0x61, 0x61, 0xff), false],
  ['an indefinite-length array', raw(0x9f, 0x01, 0xff), false],
  ['a float that is a whole number', cat(raw(0xa1), t('a'), f64(1)), false],
  ['a float amount, as offerings were', map([[t('amount'), f64(24.99)]]), false],
  ['a half-width float', raw(0xf9, 0x3c, 0x00), false],
  ['a tag', raw(0xc1, 0x01), false],
  ['the simple value undefined', raw(0xf7), false],
  ['bytes left over', raw(0xa1, 0x61, 0x61, 0x01, 0x00), false],
  ['a key that is not text', raw(0xa1, 0x01, 0x02), false],
  ['nested 17 deep', nested(17), false],
  ['text that is not UTF-8', raw(0x61, 0xff), false],
  ['bytes that end early', raw(0x62, 0x61), false],
  ['nothing at all', new Uint8Array(0), false],
  // Read, to the same value in every app.
  ['a map', map([[t('a'), u(1)], [t('bb'), t('x')]]), true],
  ['text that begins with a byte-order mark keeps it', t('﻿Bom'), true],
  ['a key named __proto__ is an ordinary key', map([[t('__proto__'), map([[t('name'), t('Proto')]])]]), true],
  ['nested 16 deep', nested(16), true],
  ['an integer past 2^53', cbor.cborUint(9007199254740993n), true],
  ['an integer at 2^64 - 1', cbor.cborUint(18446744073709551615n), true],
  ['a negative integer, true, false, null and bytes', cbor.cborArray([raw(0x20), raw(0xf5), raw(0xf4), raw(0xf6), cbor.cborBytes(raw(1, 2))]), true],
  ['an empty map', map([]), true],
];
const payloads = payloadCases.map(([name, bytes, read]) => {
  let value = null;
  try { value = tagged(cbor.decodeCanonicalCbor(bytes)); } catch (_e) { value = null; }
  return { name, hex: hex(bytes), read, value };
});

// ── Objects ──
let clock = 1_800_000_000_000;
async function signed(payload, opts = {}) {
  clock += 1000;
  return buildSignedObject({
    objectType: opts.objectType || 'note_v1',
    payload,
    authorPublicKey: kp.publicKey,
    sign,
    blake3,
    createdAt: opts.createdAt ?? clock,
    references: opts.references || [],
    spaceId: opts.spaceId,
    payloadEncoding: opts.payloadEncoding,
  });
}
const once = (s, a, b) => { if (s.split(a).length !== 2) throw new Error(`not exactly once: ${a}`); return s.replace(a, b); };
const note = (words) => map([[t('words'), t(words)]]);
const objects = [];
// `edit` turns the submission's JSON text into the case's text; `keep` is whether every app keeps it.
async function object(name, payload, keep, edit = (j) => j, opts = {}) {
  const built = await signed(payload, opts);
  const sub = { ...built.submission };
  if (typeof sub.created_at === 'bigint') sub.created_at = 0; // written by `edit`
  const text = edit(JSON.stringify(sub));
  const c = { name, text, keep };
  if (keep) {
    c.object_id = built.objectId;
    c.payload = (opts.payloadEncoding || 'cbor_canonical_v1') === 'cbor_canonical_v1' ? tagged(cbor.decodeCanonicalCbor(payload)) : null;
  }
  objects.push(c);
}
const PAST = 9007199254740993n; // 2^53 + 1: a double holds 2^53 there
await object('a canonical object', note('Plain'), true);
await object('a payload with a repeated key', asWritten([[t('words'), t('Alpha')], [t('words'), t('Beta')]]), false);
await object('a payload with unsorted keys', asWritten([[t('words'), t('Gamma')], [t('at'), u(1)]]), false);
await object('a payload with a float amount', map([[t('amount'), f64(24.99)]]), false);
await object('a payload with bytes left over', cat(note('Epsilon'), raw(0x00)), false);
await object('no payload at all', new Uint8Array(0), false);
await object('the retired encrypted label is refused', new Uint8Array(40).map((_, i) => (i * 37 + 11) & 0xff), false, (j) => j, { payloadEncoding: 'xchacha20poly1305_v1' });
await object('an encoding the protocol does not define', note('Unknown encoding'), false, (j) => j, { payloadEncoding: 'cbor_v2' });
await object('a time past 2^53 - 1', note('Too late'), false, (j) => once(j, '"created_at":0', `"created_at":${PAST}`), { createdAt: PAST });
await object('versions written 1.0 and 1e0 are 1', note('Written as 1.0'), true, (j) => once(once(j, '"protocol_version":1,', '"protocol_version":1.0,'), '"payload_schema_version":1,', '"payload_schema_version":1e0,'));
await object('a field written twice: the last counts', note('Twice'), true, (j) => '{"created_at":1,' + j.slice(1));
await object('no payload_encoding', note('No encoding'), false, (j) => once(j, ',"payload_encoding":"cbor_canonical_v1"', ''));
await object('no protocol_version', note('No version'), false, (j) => once(j, '"protocol_version":1,', ''));
await object('no references', note('No references'), false, (j) => once(j, ',"references":[]', ''));
await object('base64 without its padding', note('Unpadded'), false, (j) => { const s = JSON.parse(j).payload_b64; if (!s.endsWith('=')) throw new Error('pick words that pad'); return once(j, s, s.replace(/=+$/, '')); });
await object('a line break inside base64', note('Broken line'), false, (j) => { const s = JSON.parse(j).author_public_key_b64; return once(j, s, s.slice(0, 76) + '\\n' + s.slice(76)); });
await object('base64 with the unused bits set', note('Spare bits!'), false, (j) => {
  const s = JSON.parse(j).payload_b64;
  if (!s.endsWith('==')) throw new Error('pick words whose payload leaves four unused bits');
  const A = 'ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/';
  const last = s[s.length - 3];
  return once(j, s, s.slice(0, -3) + A[A.indexOf(last) ^ 1] + '==');
});
await object('a space_id that is a number', note('Numbered'), false, (j) => once(j, '{', '{"space_id":5,'));
await object('an unpaired surrogate', note('Surrogate'), false, (j) => once(j, '"space_id":"�"', '"space_id":"\\ud800"'), { spaceId: '�' });
await object('a signature that does not check', note('Retyped'), false, (j) => once(j, '"object_type":"note_v1"', '"object_type":"note_v2"'));
await object('a served object\'s own fields are not read', note('Served'), true, (j) => once(j, '{', '{"object_id":"' + '0'.repeat(64) + '","author_fp":"x","source_server":null,"received_at":5,'));

// What the website now says, against the hand-written expectations.
const problems = [];
for (const c of payloads) {
  if ((c.value !== null) !== c.read) problems.push([c.name, c.value === null ? 'refused' : 'read']);
}
for (const c of objects) {
  let sub;
  try { sub = JSON.parse(c.text); } catch (_e) { sub = null; }
  const v = sub ? await verifyObjectSubmission(sub, { blake3, pqVerify }) : { ok: false };
  if (v.ok !== c.keep) { problems.push([c.name, v.ok ? 'kept' : 'refused']); continue; }
  if (v.ok && v.objectId !== c.object_id) problems.push([c.name, 'object id ' + v.objectId]);
}
if (problems.length) {
  console.error('the website disagrees with the hand-written expectation:');
  console.error(JSON.stringify(problems, null, 1));
  process.exit(1);
}

const out = {
  _purpose: 'BUG-517: bytes and signed objects the desktop, the relay and the website read differently, with what all three must say (scripts/gen-signed-object-canonical-fixture.mjs, signed by the website). A payload with "read": false is refused by the one decoder; one with "read": true decodes to "value" (the tagged form: {"int"}, a string for text, {"bytes"}, an array, {"map"}, true, false, null). An object with "keep": false is refused by every app; one with "keep": true is kept, with this "object_id" and this decoded "payload" (null when the payload is opaque). Never regenerate it to make a test pass.',
  payloads,
  objects,
};
const path = join(REPO, 'scripts', 'tests', 'fixtures', 'signed-object-canonical-v1.json');
// Written as ASCII: the byte-order mark and the stand-in character the cases hold are escapes, never
// characters an editor could drop.
writeFileSync(path, JSON.stringify(out, null, 1).replace(/[\u007f-￿]/g, (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`) + '\n');
console.log(`wrote ${path}: ${payloads.length} payloads, ${objects.length} objects`);
