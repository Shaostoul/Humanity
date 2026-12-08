// Z1: what one stored entry weighs and what one ML-DSA-65 check costs on the website's own code path
// (pq-object.js verifyObjectSubmission with noble's ml_dsa65), to put numbers on round eight's accepted
// residual (one member: SIGNER_MAX x MAX_ENTRIES entries) and on X3's answer cap.
import path from 'node:path';
import { pathToFileURL } from 'node:url';
import { REPO, keyOf } from './h7.mjs';
const imp = (p) => import(pathToFileURL(path.join(REPO, ...p.split('/'))).href);
const noble = await imp('web/shared/vendor/noble-pq.bundle.js');
const org = await imp('web/shared/org-log.js');
const pqo = await imp('web/shared/pq-object.js');
const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(7));
const sign = async (msg) => noble.ml_dsa65.sign(msg, kp.secretKey);
const pqVerify = async (pub, msg, sig) => noble.ml_dsa65.verify(sig, msg, pub);
const L = (await import('./h7.mjs')).laws; const M = await L.load(REPO); const f = await org.buildFounding({ name: 'Z', about: '', directory: 'members', roles: M.book.roles, decisions: M.kinds }, { authorPublicKey: kp.publicKey, sign, blake3, createdAt: 1e12 }).catch((e) => ({ err: e.message }));
if (f.err) { console.log('founding failed:', f.err); }
const orgId = f.objectId;
const subs = [];
let prev = [orgId];
for (let i = 0; i < 40; i++) {
  const b = await org.buildEntry(orgId, { act: 'vote', proposal: 'a'.repeat(64), choice: 'yes' }, { authorPublicKey: kp.publicKey, sign, blake3, createdAt: 1e12 + i, prev });
  subs.push(b.submission); prev = [b.objectId];
}
const bytes = subs.map((s) => JSON.stringify(s).length);
const avg = bytes.reduce((a, b) => a + b, 0) / bytes.length;
console.log('one vote entry as stored/sent JSON:', Math.round(avg), 'bytes');
const t0 = performance.now();
let ok = 0;
for (const s of subs) if ((await pqo.verifyObjectSubmission(s, { blake3, pqVerify })).ok) ok++;
const ms = (performance.now() - t0) / subs.length;
console.log('verified', ok, 'of', subs.length, '| one check:', ms.toFixed(2), 'ms (node, this PC)');
const per = 64 * 10000;
console.log('round eight residual, one member: 64 x 10,000 =', per, 'entries =', (per * avg / 1e9).toFixed(2), 'GB stored per phone,', (per * ms / 1000 / 60).toFixed(1), 'min of signature checks alone (this PC, node)');
console.log('X3 answer cap 64 objects per person per 10 min: a newcomer receives', 64 * 6 * 24, 'objects a day from one answerer;');
console.log('  10,000-entry honest log:', (10000 / 64 * 10 / 60).toFixed(1), 'h; one member\'s residual:', (per / 64 * 10 / 60 / 24).toFixed(0), 'days');
console.log('2,500-member village, lifetime 10,000 entries: invite + accept per member =', 2 * 2500, 'entries; left for everything else:', 10000 - 5000 - 512);
