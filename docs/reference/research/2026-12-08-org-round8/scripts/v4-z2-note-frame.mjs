// v4-Z2 (from v3-z2): v4 D6 adds a 65,536 bucket, an org_pass field in the dm_put frame (a real pass is about
// 4,550 bytes; D6 budgets 8,192), and a packer ceiling of 131,072 - 8,192 = 122,880. Original v3 header:
// v3-Z2: does X0's 12-entry note fit what the relay and the DM padding actually allow?
// Builds REAL entries with the worktree's org-log.js (real ML-DSA-65 signatures), wraps them exactly as
// web/pages/orgs-app.js sealedPut does (inner {v,from,to,ts,text,sig} + pad bucket; envelope {v,ek_ct_b64,
// nonce_b64,ct_b64}; dm_put frame {type,to,content}), and computes the byte sizes the relay checks:
//   DM_ENVELOPE_MAX 131,072 on `content` (msg_handlers.rs:409) and the websocket max_message_size 131,072
//   on the whole frame (relay/mod.rs:1851). Padding buckets [256,1024,4096,16384,32768] (dm_pq.rs:415):
//   above the largest, a DM goes UNPADDED (the 2026-10-12 defect the 32,768 bucket was added to close).
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { REPO, laws } from './h7.mjs';
const imp = (p) => import(pathToFileURL(path.join(REPO, ...p.split('/'))).href);
const noble = await imp('web/shared/vendor/noble-pq.bundle.js');
const org = await imp('web/shared/org-log.js');
const mail = await imp('web/shared/org-mail.js');
const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(7));
const sign = async (msg) => noble.ml_dsa65.sign(msg, kp.secretKey);
const M = await laws.load(REPO);
const f = await org.buildFounding({ name: 'Z', about: '', directory: 'members', roles: M.book.roles, decisions: M.kinds }, { authorPublicKey: kp.publicKey, sign, blake3, createdAt: 1e12 });
const orgId = f.objectId;
const fakeId = (i) => blake3(new TextEncoder().encode('x' + i)).reduce((s, b) => s + b.toString(16).padStart(2, '0'), '');
async function entries(n, prevCount) {
  const out = [];
  for (let i = 0; i < n; i++) {
    const prev = [orgId, ...Array.from({ length: prevCount - 1 }, (_, j) => fakeId(i * 1000 + j))];
    const b = await org.buildEntry(orgId, { act: 'vote', proposal: 'a'.repeat(64), choice: 'yes' }, { authorPublicKey: kp.publicKey, sign, blake3, createdAt: 1e12 + i, prev });
    out.push(b.submission);
  }
  return out;
}
const B64 = (n) => 4 * Math.ceil(n / 3);
const enc = new TextEncoder();
function frame(text) {
  const inner = { v: 2, from: 'f'.repeat(3904), to: 'e'.repeat(3904), ts: 1765000000000, text, sig: 'A'.repeat(B64(3309)) };
  const bare = enc.encode(JSON.stringify(inner)).length;
  const bucket = [256, 1024, 4096, 16384, 32768, 65536].find((x) => bare + 12 <= x) || (bare + 12);
  const padded = bucket > bare + 12 || bucket === 32768 ? bucket : null;
  inner.pad = ' '.repeat(Math.max(0, bucket - bare - 12));
  const innerLen = enc.encode(JSON.stringify(inner)).length;
  const env = JSON.stringify({ v: 2, ek_ct_b64: 'A'.repeat(B64(1088)), nonce_b64: 'A'.repeat(B64(12)), ct_b64: 'A'.repeat(B64(innerLen + 16)) });
  const pass = JSON.stringify({ v: 3, aud: 'united-humanity.us', serial: 'a'.repeat(32), may: 'org', sig: 'A'.repeat(4412) });
  const fr = JSON.stringify({ type: 'dm_put', to: 'e'.repeat(3904), content: env, ref: 'r'.repeat(16), org_pass: pass });
  const frMax = fr.length - JSON.stringify(pass).length + 8192 + 2;
  return { innerLen, padded: bare + 12 <= 65536, env: env.length, frame: fr.length, frMax };
}
for (const [label, prevCount] of [['vote, 1 parent (G\z1 shape)', 1], ['entry at PREV_MAX (16 parents: own head + absorbed heads + targets)', 16]]) {
  const subs = await entries(12, prevCount);
  const one = JSON.stringify(subs[0]).length;
  console.log(`\n${label}: one entry ${one} bytes as JSON`);
  let maxFit = 0;
  for (let n = 1; n <= 12; n++) {
    const text = mail.CTL_ORG + org.bundleText(orgId, subs.slice(0, n));
    const r = frame(text);
    const fits = r.padded && r.frame <= 122880;
    if (fits) maxFit = n;
    console.log(`  ${String(n).padStart(2)} entries: note text ${String(text.length).padStart(6)} | inner ${String(r.innerLen).padStart(6)} ${r.padded ? 'padded  ' : 'UNPADDED'} | envelope ${String(r.env).padStart(6)} | frame ${String(r.frame).padStart(6)} (pass at its 8,192 max: ${r.frMax}) ${fits ? 'packed' : 'the packer refuses (not padded or > 122,880)'}`);
  }
  console.log(`  most entries one note can carry: ${maxFit}; every packed note padded to a bucket`);
  const joinNotes = Math.ceil(10000 / maxFit);
  console.log(`  a full 10,000-entry join at that size: ${joinNotes} notes (v4 section 6 says 1,429)`);
}
