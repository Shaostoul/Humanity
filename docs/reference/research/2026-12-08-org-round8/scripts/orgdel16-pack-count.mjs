// orgdel16: how many passes the SHIPPED packer (web/shared/org-mail.js packNotes, NOTE_BYTES_MAX 53,000
// counted as carried, JSON-escaped) puts in one note, for the two shapes a forwarder's notes carry:
// a newcomer's pass for member W in its note to the forwarder ({pass, to: W}) and a member's pass the
// forwarder passes on ({pass, from: M}); and the frame each makes in sealedPut's shape. D4 says "about 11 a note".
import { pathToFileURL } from 'node:url';
import path from 'node:path';
const REPO = process.argv[2];
const imp = (...p) => import(pathToFileURL(path.join(REPO, ...p)).href);
const noble = await imp('web', 'shared', 'vendor', 'noble-pq.bundle.js');
const door = await imp('web', 'shared', 'org-door.js');
const om = await imp('web', 'shared', 'org-mail.js');
const enc = new TextEncoder();
const b64len = (n) => Math.ceil(n / 3) * 4;
function who(n) {
  const seed = new Uint8Array(32).fill(n);
  const dil = noble.blake3.create({ context: enc.encode('hum/dilithium3/v1'), dkLen: 32 }).update(seed).digest();
  const kp = noble.ml_dsa65.keygen(dil);
  return { hex: Buffer.from(kp.publicKey).toString('hex'), keys: door.passKeys(seed, noble.blake3), sign: (b) => noble.ml_dsa65.sign(b, kp.secretKey) };
}
const DAY = 20_800, ORG = 'a'.repeat(64);
const F = who(1), N = who(2);
function frameLen(text, orgPass) {
  const inner = { v: 2, from: N.hex, to: F.hex, ts: 1800000000000, text, sig: 'x'.repeat(b64len(3309)) };
  const bare = enc.encode(JSON.stringify(inner)).length;
  const bucket = [256, 1024, 4096, 16384, 32768, 65536].find((x) => bare + 12 <= x) || (bare + 12);
  inner.pad = ' '.repeat(Math.max(0, bucket - bare - 12));
  const innerLen = enc.encode(JSON.stringify(inner)).length;
  const content = JSON.stringify({ v: 2, ek_ct_b64: 'e'.repeat(b64len(1088)), nonce_b64: 'n'.repeat(b64len(12)), ct_b64: 'c'.repeat(b64len(innerLen + 16)) });
  return JSON.stringify({ type: 'dm_put', to: F.hex, content, org_pass: orgPass, carries_pass: true, ref: 'orgs-' + '0'.repeat(24) }).length;
}
const toPasses = [], fromPasses = [];
for (let i = 0; i < 20; i++) {
  const m = who(10 + i);
  toPasses.push({ pass: await door.buildPass(N.sign, { aud: 'united-humanity.us', me: N.hex, grantee: m.hex, serial: door.serialOf(N.keys, ORG, m.hex, noble.blake3), until: DAY + 180, today: DAY }), to: m.hex });
  fromPasses.push({ pass: await door.buildPass(m.sign, { aud: 'united-humanity.us', me: m.hex, grantee: N.hex, serial: door.serialOf(m.keys, ORG, N.hex, noble.blake3), until: DAY + 180, today: DAY }), from: m.hex });
}
const orgPass = fromPasses[0].pass;
console.log('control: a bare note with no passes is one note of', om.carriedBytes(om.bareNote(ORG)), 'carried bytes');
for (const [name, ps] of [['newcomer to forwarder ({pass, to})', toPasses], ['forwarder to member ({pass, from})', fromPasses]]) {
  const notes = om.packNotes(ORG, [], ps);
  const per = notes.map((n) => door.passesOf(n.text).length);
  console.log(`${name}: 20 passes -> ${notes.length} notes carrying ${per.join(', ')}; one pass carried ${om.carriedBytes(door.withPasses(om.bareNote(ORG), [ps[0]])) - om.carriedBytes(om.bareNote(ORG))} bytes; largest frame ${Math.max(...notes.map((n) => frameLen(n.text, orgPass)))} (limit ${om.FRAME_MAX})`);
}
