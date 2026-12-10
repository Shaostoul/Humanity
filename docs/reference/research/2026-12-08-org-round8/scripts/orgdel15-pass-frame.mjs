// orgdel15: how big is a door note carrying N organisation passes, as both apps build it?
// Real passes from web/shared/org-door.js buildPass (deterministic ML-DSA-65 via noble), the note
// from web/shared/org-mail.js bareNote/noteTexts + withPasses, the inner and envelope in the shape
// web/pages/orgs-app.js sealedPut and src/net/dm_pq.rs seal_v2 write (AES-256-GCM adds 16 bytes,
// ML-KEM-768 ciphertext 1,088 bytes, nonce 12, all base64). The relay ends a socket whose message is
// over 131,072 bytes (src/relay/mod.rs:1853-1854) and refuses content over 131,072 (msg_handlers.rs:409).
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
  const hex = Buffer.from(kp.publicKey).toString('hex');
  return { hex, keys: door.passKeys(seed, noble.blake3), sign: (b) => noble.ml_dsa65.sign(b, kp.secretKey, { extraEntropy: false }) };
}
const DAY = 20_800;
const ORG = 'a'.repeat(64);
const F = who(1), N = who(2);
const passes = [];
for (let i = 0; i < 70; i++) {
  const m = who(10 + i);
  const serial = door.serialOf(m.keys, ORG, N.hex, noble.blake3);
  const p = await door.buildPass(m.sign, { aud: 'united-humanity.us', me: m.hex, grantee: N.hex, serial, until: DAY + 180, today: DAY });
  passes.push({ pass: p, from: m.hex });
}
console.log('one pass:', passes[0].pass.length, 'characters; a key in hex:', N.hex.length);
const fPass = passes[0].pass; // the recipient's pass for the sender, on the frame as org_pass
function frame(text) {
  const inner = { v: 2, from: F.hex, to: N.hex, ts: 1800000000000, text, sig: 'x'.repeat(b64len(3309)) };
  const bare = enc.encode(JSON.stringify(inner)).length;
  const bucket = [256, 1024, 4096, 16384, 32768, 65536].find((x) => bare + 12 <= x) || (bare + 12);
  inner.pad = ' '.repeat(Math.max(0, bucket - bare - 12));
  const innerLen = enc.encode(JSON.stringify(inner)).length;
  const content = JSON.stringify({ v: 2, ek_ct_b64: 'e'.repeat(b64len(1088)), nonce_b64: 'n'.repeat(b64len(12)), ct_b64: 'c'.repeat(b64len(innerLen + 16)) });
  const put = { type: 'dm_put', to: N.hex, content, org_pass: fPass, carries_pass: true, ref: 'orgs-' + '0'.repeat(24) };
  return { content: content.length, frame: JSON.stringify(put).length };
}
let firstOver = null;
for (const n of [0, 1, 5, 10, 15, 16, 17, 18, 19, 20, 25, 40, 62]) {
  const text = door.withPasses(om.bareNote(ORG), passes.slice(0, n));
  const f = frame(text);
  const over = f.frame > 131072;
  if (over && firstOver == null) firstOver = n;
  console.log(`bare note + ${String(n).padStart(2)} passes: content ${f.content}, frame ${f.frame}${over ? '  OVER 131,072: the relay ends the connection' : ''}`);
}
let lo = 0; for (let n = 0; n <= 70; n++) { if (frame(door.withPasses(om.bareNote(ORG), passes.slice(0, n))).frame > 131072) { lo = n; break; } }
console.log('smallest number of passes on a bare note that ends the sender\'s connection:', lo);
