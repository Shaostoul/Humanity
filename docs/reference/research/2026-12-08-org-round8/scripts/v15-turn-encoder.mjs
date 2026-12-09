// v15-turn-encoder.mjs: is a turn ONE object when two devices of its writer build it through the entry encoder,
// with the `dev` field every ordinary entry carries? (design v15, V1, V3, V4, P1 rule 11; law LV2; the v14 delivery
// review's finding on `dev`, and its request that the turn be built through a real entry encoder)
//
// Round eight's entry encoder does not exist yet (it lands with the volumes rung). This builds entries exactly as
// round seven's encoder does (branch commit f466b3ba7, web/shared/org-log.js: actPayload at lines 162-189, buildEntry
// at 222-226: `buildSignedObject({ objectType: 'org_entry_v1', payload: actPayload(act), references: [orgId,
// ...sorted prev], ... })`) through the house builder (web/shared/pq-object.js buildSignedObject) and canonical CBOR
// (web/shared/canonical-cbor.js), adding round eight's payload fields: `vol` on every entry, `dev` on every entry
// that is not a turn (BLAKE3 of the organisation id keyed by the install secret, P1 rule 11 and S3'), and `turn`
// {volume, summary} on a turn. LV2 re-runs these checks through round eight's encoder when it is written.
// Checks, for a book turn (a page: `minute` with seq and after) and a no-book turn (`turn`):
//   v15: no `dev` on a turn, deterministic ML-DSA-65 (noble, extraEntropy: false), created_at fixed by the rule:
//        two devices of one writer make one object id;
//   red: an encoder that puts `dev` on turns too: two ids;  red: hedged signing (noble's default): two ids;
//   the decoded payloads: the turn has no `dev` key, an ordinary entry has one; the submission verifies with
//   verifyObjectSubmission, and a turn with one payload byte changed does not (that check's own red).
// Deterministic (fixed key seed and install secrets). Run from the round-eight folder: node scripts/v15-turn-encoder.mjs
import { blake3, ml_dsa65 } from '../../../../../web/shared/vendor/noble-pq.bundle.js';
import { cborText, cborBytes, cborMap, cborUint, decodeCanonicalCbor } from '../../../../../web/shared/canonical-cbor.js';
import { buildSignedObject, verifyObjectSubmission } from '../../../../../web/shared/pq-object.js';

const enc = new TextEncoder();
const hex = (u) => Buffer.from(u).toString('hex');
const kp = ml_dsa65.keygen(new Uint8Array(32).fill(0x0e));
const signDet = async (b) => ml_dsa65.sign(b, kp.secretKey, { extraEntropy: false });
const signHedged = async (b) => ml_dsa65.sign(b, kp.secretKey);
const pqVerify = async (pub, msg, sig) => ml_dsa65.verify(sig, msg, pub);

const orgId = hex(blake3(enc.encode('founding of a test organisation')));
const root = orgId; // volume 1's root is the founding
const installA = new Uint8Array(32).fill(0xa1), installB = new Uint8Array(32).fill(0xb2); // two devices of one key
const devOf = (secret) => blake3(enc.encode(orgId), { key: secret });

// the payload as round seven's actPayload lays it out (map pairs; cborMap sorts keys canonically), with round
// eight's fields added. `opts.devOnTurns` is the red encoder.
function payload(act, { vol, dev, devOnTurns }) {
  const e = [[cborText('act'), cborText(act.act)]];
  switch (act.act) {
    case 'minute': e.push([cborText('seq'), cborUint(act.seq)]); if (act.after != null) e.push([cborText('after'), cborText(act.after)]); break;
    case 'vote': e.push([cborText('proposal'), cborText(act.proposal)], [cborText('choice'), cborText(act.choice)]); break;
    case 'turn': break;
    default: throw new Error('unknown act ' + act.act);
  }
  e.push([cborText('vol'), cborText(vol)]);
  const isTurn = act.turn != null;
  if (isTurn) e.push([cborText('turn'), cborMap([[cborText('volume'), cborUint(act.turn.volume)], [cborText('summary'), cborBytes(act.turn.summary)]])]);
  if (!isTurn || devOnTurns) e.push([cborText('dev'), cborBytes(dev)]);
  return cborMap(e);
}
async function buildEntry(act, { prev, createdAt, dev, sign, devOnTurns }) {
  const after = [...new Set(prev)].sort();
  return buildSignedObject({ objectType: 'org_entry_v1', payload: payload(act, { vol: root, dev, devOnTurns }), references: [orgId, ...after], authorPublicKey: kp.publicKey, sign, blake3, createdAt });
}

// a crossing page P (its id stands in; the turn names it) and its created_at, and a summary hash
const P = hex(blake3(enc.encode('page 41, the crossing page')));
const P_CREATED_AT = 1765280000000;
const sigma = blake3(enc.encode('the summary bytes of world(T)'));
const bookTurn = { act: 'minute', seq: 42, after: P, turn: { volume: 2, summary: sigma } };
const heads = [P, hex(blake3(enc.encode('another head'))), hex(blake3(enc.encode('a third head')))];
const noBookTurn = { act: 'turn', turn: { volume: 2, summary: sigma } };

async function twoDevices(label, act, prev, createdAt, { sign = signDet, devOnTurns = false } = {}) {
  const a = await buildEntry(act, { prev, createdAt, dev: devOf(installA), sign, devOnTurns });
  const b = await buildEntry(act, { prev, createdAt, dev: devOf(installB), sign, devOnTurns });
  const ids = sign === signDet ? ' ' + a.objectId.slice(0, 16) + (a.objectId === b.objectId ? '' : ' / ' + b.objectId.slice(0, 16)) : ' (fresh randomness: the ids change every run)';
  console.log(`  ${label.padEnd(66)} ${a.objectId === b.objectId ? 'ONE object' : 'TWO objects'}${ids}`);
  return a;
}
console.log(`ML-DSA-65 key from a fixed seed; organisation ${orgId.slice(0, 16)}; two devices of one writer, dev ${hex(devOf(installA)).slice(0, 12)} and ${hex(devOf(installB)).slice(0, 12)}`);
console.log('\nA book turn (a page: minute, seq 42, after P, prev [P], created_at P\'s own), built on both devices:');
const bt = await twoDevices('v15 encoder (no dev on a turn), deterministic signing', bookTurn, [P], P_CREATED_AT);
await twoDevices('red: dev on turns too', bookTurn, [P], P_CREATED_AT, { devOnTurns: true });
await twoDevices('red: hedged signing (noble\'s default; web/chat/pq.js:100 today)', bookTurn, [P], P_CREATED_AT, { sign: signHedged });
console.log('\nA no-book turn (turn, prev every head the phone stores, created_at the newest in its past):');
const nt = await twoDevices('v15 encoder (no dev on a turn), deterministic signing', noBookTurn, heads, P_CREATED_AT + 5000);
await twoDevices('red: dev on turns too', noBookTurn, heads, P_CREATED_AT + 5000, { devOnTurns: true });
await twoDevices('red: hedged signing', noBookTurn, heads, P_CREATED_AT + 5000, { sign: signHedged });
console.log('\nAn ordinary entry (a vote) from the two devices, for contrast (dev is what tells devices apart, S3\'):');
const vote = await twoDevices('v15 encoder, deterministic signing', { act: 'vote', proposal: P, choice: 'yes' }, [P], P_CREATED_AT + 9000);

const keysOf = (built) => Object.keys(decodeCanonicalCbor(Buffer.from(built.submission.payload_b64, 'base64'))).sort().join(', ');
console.log('\nDecoded payload keys:');
console.log(`  book turn:     ${keysOf(bt)}`);
console.log(`  no-book turn:  ${keysOf(nt)}`);
console.log(`  ordinary vote: ${keysOf(vote)}`);
console.log('\nVerification as a peer runs it (verifyObjectSubmission):');
for (const [label, built] of [['book turn', bt], ['no-book turn', nt]]) {
  const v = await verifyObjectSubmission(built.submission, { blake3, pqVerify });
  const bad = { ...built.submission }; const pb = Buffer.from(bad.payload_b64, 'base64'); pb[pb.length - 1] ^= 1; bad.payload_b64 = pb.toString('base64');
  const vb = await verifyObjectSubmission(bad, { blake3, pqVerify });
  console.log(`  ${label.padEnd(13)} verifies: ${v.ok} (id recomputed ${v.objectId === built.objectId ? 'equal' : 'DIFFERENT'}); with one payload byte changed: ${vb.ok}`);
}
