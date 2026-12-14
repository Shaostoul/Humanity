// BUG-517 (2026-12-13): the website reads signed and stored bytes the way the desktop and the relay
// do. The shared fixture scripts/tests/fixtures/signed-object-canonical-v1.json (written by
// scripts/gen-signed-object-canonical-fixture.mjs, every object signed with real ML-DSA-65) holds
// bytes and signed objects the apps used to read differently, with what all three must now say:
// encoding::tests::the_shared_fixture_reads_alike reads it on the desktop and the relay,
// api_v2::tests::a_signed_object_reads_alike_on_the_desktop and
// api_v2_objects::tests::the_relay_door_reads_the_shared_fixture_alike read its objects.
//
// Run: node --test scripts/tests/signed-object-canonical-web.test.js   (in `just rig-tests`)
//
// Red first, 2026-12-13, with canonical-cbor.js, pq-object.js, org-log.js and key-card.js as they
// were at feb0a73f5:
//   - "the one decoder reads the shared payloads alike": 15 of the 28 read otherwise. The plain
//     decodeCanonicalCbor read both repeated keys (keeping the last), the unsorted keys, the longer
//     integer, negative integer and text length, the float that is a whole number (as 1) and the
//     float amount (24.99), the bytes left over, 17 deep, text that is not UTF-8 (as U+FFFD), bytes
//     that end early ("a") and nothing at all (as 0); it stripped the byte-order mark ("Bom") and
//     gave the key named __proto__ to the prototype (an empty map). The indefinite lengths, the
//     half-width float, the tag, undefined and the key that is not text it already refused.
//   - "a signed object is kept or refused alike": 12 of the 21 read otherwise. verifyObjectSubmission
//     kept the payloads with a repeated key, unsorted keys, a float amount and bytes left over (it
//     never read the payload); the encoding the protocol does not define; the objects with no
//     payload_encoding, no protocol_version and no references (it filled defaults); the unpadded
//     base64, the line break and the unused bits set (atob); and the unpaired surrogate.
//   - "one reader of a signed object and one base64 reader, shared": org-log.js had its own
//     submissionFields and b64Strict.

const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const { pathToFileURL } = require('node:url');

const REPO = path.join(__dirname, '..', '..');
const FIXTURE = JSON.parse(fs.readFileSync(path.join(__dirname, 'fixtures', 'signed-object-canonical-v1.json'), 'utf8'));

async function deps() {
  const noble = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'vendor', 'noble-pq.bundle.js')).href);
  const cbor = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'canonical-cbor.js')).href);
  const obj = await import(pathToFileURL(path.join(REPO, 'web', 'shared', 'pq-object.js')).href);
  const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
  const pqVerify = async (pub, msg, sig) => !!noble.ml_dsa65.verify(sig, msg, pub);
  return { cbor, obj, blake3, pqVerify };
}

const hex = (u8) => Buffer.from(u8).toString('hex');
// The tagged form the fixture writes a decoded value in (its generator's header says how).
function tagged(v) {
  if (v === null || v === true || v === false) return v;
  if (typeof v === 'number' || typeof v === 'bigint') return { int: String(v) };
  if (typeof v === 'string') return v;
  if (v instanceof Uint8Array) return { bytes: hex(v) };
  if (Array.isArray(v)) return v.map(tagged);
  return { map: Object.keys(v).map((k) => [k, tagged(v[k])]) };
}

test('BUG-517: the one decoder reads the shared payloads alike', async () => {
  const { cbor } = await deps();
  const wrong = [];
  for (const c of FIXTURE.payloads) {
    let got;
    try { got = tagged(cbor.decodeCanonicalCbor(Buffer.from(c.hex, 'hex'))); } catch (_e) { got = null; }
    if (JSON.stringify(got) !== JSON.stringify(c.read ? c.value : null)) wrong.push(`${c.name}: ${got === null ? 'refused' : 'read ' + JSON.stringify(got)}`);
  }
  assert.deepEqual(wrong, [], 'read otherwise than the record says');
});

test('BUG-517: a signed object is kept or refused alike', async () => {
  const { cbor, obj, blake3, pqVerify } = await deps();
  const wrong = [];
  for (const c of FIXTURE.objects) {
    let sub = null;
    try { sub = JSON.parse(c.text); } catch (_e) { /* not JSON: refused */ }
    const v = sub ? await obj.verifyObjectSubmission(sub, { blake3, pqVerify }) : { ok: false };
    if (v.ok !== c.keep) { wrong.push(`${c.name}: ${v.ok ? 'kept' : 'refused'}`); continue; }
    if (!v.ok) continue;
    if (v.objectId !== c.object_id) wrong.push(`${c.name}: object id ${v.objectId}`);
    const payload = c.payload === null ? null : tagged(cbor.decodeCanonicalCbor(v.payload));
    if (JSON.stringify(payload) !== JSON.stringify(c.payload)) wrong.push(`${c.name}: payload ${JSON.stringify(payload)}`);
  }
  assert.deepEqual(wrong, [], 'kept or refused otherwise than the record says');
});

test('BUG-517: one reader of a signed object and one base64 reader, shared', async () => {
  const { obj } = await deps();
  const orgSrc = fs.readFileSync(path.join(REPO, 'web', 'shared', 'org-log.js'), 'utf8');
  assert.match(orgSrc, /import \{[^}]*\bsubmissionFields\b[^}]*\} from '\.\/pq-object\.js'/, 'org-log.js reads objects with pq-object.js submissionFields');
  assert.doesNotMatch(orgSrc, /function (b64Strict|submissionFields|signatureChecks)\b/, 'no copy in org-log.js');
  // pq-object.js reads base64 and numbers with strict-json.js (canonicalB64, wholeNumber: the
  // signed-JSON half's helpers, twins of strict_json.rs), never a copy of its own.
  const src = fs.readFileSync(path.join(REPO, 'web', 'shared', 'pq-object.js'), 'utf8');
  assert.match(src, /HosStrictJson\.canonicalB64/);
  assert.match(src, /HosStrictJson\.wholeNumber/);
  for (const f of [obj.submissionFields, obj.verifyObjectSubmission]) assert.doesNotMatch(String(f), /atob|_b64d/, 'no second base64 reader for a signed object');
});

// Red first, 2026-12-13, with pq-object.js as it was: `share_history: true` and `share_history: "1"`
// shared history on the website (any truthy value) and not on the desktop (a whole number not 0).
test('BUG-517: a group shares history on the website exactly when it does on the desktop', async () => {
  const { cbor, obj } = await deps();
  const group = (v) => cbor.cborMap([[cbor.cborText('name'), cbor.cborText('Club')], [cbor.cborText('share_history'), v]]);
  const cases = [
    ['1', cbor.cborUint(1), true],
    ['0', cbor.cborUint(0), false],
    ['true', new Uint8Array([0xf5]), false],
    ['the text "1"', cbor.cborText('1'), false],
    ['absent', cbor.cborMap([[cbor.cborText('name'), cbor.cborText('Club')]]), false],
  ];
  const wrong = cases.filter(([, v, want]) => obj.groupSharesHistory(v[0] === 0xa1 ? v : group(v)) !== want).map(([n]) => n);
  assert.deepEqual(wrong, [], 'shared history otherwise than group_e2ee.rs payload_shares_history');
});
