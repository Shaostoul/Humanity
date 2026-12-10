// v16-pass-packing.mjs: does every door note stay under the relay's frame limit once forwarded passes ride in it?
// (design v16, D6's packing line and D10's frame-size test; the v15 delivery review, B1, whose orgdel15-pass-frame.mjs
// and orgdel15-entry-note-frame.mjs this builds on: real passes from web/shared/org-door.js buildPass, the note from
// web/shared/org-mail.js bareNote and withPasses, the inner and envelope in the shape web/pages/orgs-app.js sealedPut
// and src/net/dm_pq.rs seal_v2 write. The relay ends a socket whose message passes 131,072 bytes.)
//   v15's D6 (red): "the packer refuses a frame above 131,072 - 8,192" counts the entries; the passes waiting for that
//     recipient are appended afterwards (as both builds do), so nothing bounds the frame once passes ride in it.
//   v16's D6: the packer counts the passes a note carries in its bytes, and passes that do not fit go in a note of
//     their own (bare notes packed the same way), each frame at most 131,072 - 8,192; a pass leaves the waiting list
//     only once the note carrying it is put.
// Cases: the positive control (one pass on a bare note, fits under both); a bare note, a note of today's 19,000
// characters (two entries) and a full D6 note (53,000 bytes of entries), each with 1 to 62 waiting passes (a newcomer's
// forwarder in a 64-member group). Deterministic signatures. Run from the round-eight folder:
// node scripts/v16-pass-packing.mjs <path to the repository root>
import { pathToFileURL } from 'node:url';
import path from 'node:path';
const REPO = process.argv[2] || path.resolve('../../../..');
const imp = (...p) => import(pathToFileURL(path.join(REPO, ...p)).href);
const noble = await imp('web', 'shared', 'vendor', 'noble-pq.bundle.js');
const door = await imp('web', 'shared', 'org-door.js');
const om = await imp('web', 'shared', 'org-mail.js');
const enc = new TextEncoder();
const b64len = (n) => Math.ceil(n / 3) * 4;
const LIMIT = 131072, PACK = 131072 - 8192;
function who(n) {
  const seed = new Uint8Array(32).fill(n);
  const dil = noble.blake3.create({ context: enc.encode('hum/dilithium3/v1'), dkLen: 32 }).update(seed).digest();
  const kp = noble.ml_dsa65.keygen(dil);
  const hex = Buffer.from(kp.publicKey).toString('hex');
  return { hex, keys: door.passKeys(seed, noble.blake3), sign: (b) => noble.ml_dsa65.sign(b, kp.secretKey, { extraEntropy: false }) };
}
const DAY = 20_800, ORG = 'a'.repeat(64);
const F = who(1), N = who(2);
const passes = [];
for (let i = 0; i < 62; i++) {
  const m = who(10 + i);
  const serial = door.serialOf(m.keys, ORG, N.hex, noble.blake3);
  passes.push({ pass: await door.buildPass(m.sign, { aud: 'united-humanity.us', me: m.hex, grantee: N.hex, serial, until: DAY + 180, today: DAY }), from: m.hex });
}
const fPass = passes[0].pass;
function frame(text) {
  const inner = { v: 2, from: F.hex, to: N.hex, ts: 1800000000000, text, sig: 'x'.repeat(b64len(3309)) };
  const bare = enc.encode(JSON.stringify(inner)).length;
  const bucket = [256, 1024, 4096, 16384, 32768, 65536].find((x) => bare + 12 <= x) || (bare + 12);
  inner.pad = ' '.repeat(Math.max(0, bucket - bare - 12));
  const innerLen = enc.encode(JSON.stringify(inner)).length;
  const content = JSON.stringify({ v: 2, ek_ct_b64: 'e'.repeat(b64len(1088)), nonce_b64: 'n'.repeat(b64len(12)), ct_b64: 'c'.repeat(b64len(innerLen + 16)) });
  return JSON.stringify({ type: 'dm_put', to: N.hex, content, org_pass: fPass, carries_pass: true, ref: 'orgs-' + '0'.repeat(24) }).length;
}
const bare = om.bareNote(ORG);
function packV15(entryChars, waiting) { return [frame(door.withPasses(bare, waiting) + 'x'.repeat(entryChars))]; }
function packV16(entryChars, waiting) {
  const frames = []; let rest = waiting.slice(); let first = true;
  while (first || rest.length) {
    const fill = first ? 'x'.repeat(entryChars) : '';
    let take = 0; while (take < rest.length && frame(door.withPasses(bare, rest.slice(0, take + 1)) + fill) <= PACK) take++;
    if (!first && take === 0) throw new Error('one pass does not fit a bare note');
    frames.push(frame(door.withPasses(bare, rest.slice(0, take)) + fill)); rest = rest.slice(take); first = false;
  }
  return frames;
}
console.log(`One pass: ${passes[0].pass.length} characters; frames limited to ${LIMIT} (the relay ends the connection above it); v16 packs to ${PACK}.`);
let reds = 0, greens = 0, control = 0;
const c15 = packV15(0, passes.slice(0, 1)), c16 = packV16(0, passes.slice(0, 1));
console.log(`Positive control, one pass on a bare note: v15 frame ${c15[0]}, v16 frame ${c16[0]}: ${c15[0] <= LIMIT && c16[0] <= LIMIT ? 'both fit' : 'FAILS'}`);
if (c15[0] <= LIMIT && c16[0] <= LIMIT) control++;
for (const [label, chars] of [['a bare note', 0], ['a note of 19,000 characters (today\'s packer, two entries)', 19000 - bare.length], ['a full D6 note (53,000 bytes of entries)', 53000]]) {
  console.log(`\n${label}:`);
  for (const n of [1, 5, 7, 10, 20, 62]) {
    const a = packV15(chars, passes.slice(0, n)), b = packV16(chars, passes.slice(0, n));
    const aOver = a.filter((x) => x > LIMIT).length, bOver = b.filter((x) => x > LIMIT).length;
    console.log(`  ${String(n).padStart(2)} waiting passes: v15 one frame of ${a[0]}${aOver ? ' OVER: the connection ends and the passes are lost' : ''}; v16 ${b.length} frame${b.length > 1 ? 's' : ''}, largest ${Math.max(...b)}${bOver ? ' OVER' : ''}, every pass carried`);
    if (aOver) reds++; if (!bOver) greens++;
  }
}
console.log(`\nSummary: the control fits under both (${control} of 1); v15's packer sends a frame over the limit in ${reds} of 18 cases; v16's keeps every frame under it, carrying every pass, in ${greens} of 18.`);
