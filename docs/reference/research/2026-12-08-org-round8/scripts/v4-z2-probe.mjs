import path from 'node:path'; import { pathToFileURL } from 'node:url'; import { REPO, laws } from './h7.mjs';
const imp = (p) => import(pathToFileURL(path.join(REPO, ...p.split('/'))).href);
const noble = await imp('web/shared/vendor/noble-pq.bundle.js'); const org = await imp('web/shared/org-log.js');
const blake3 = (d) => noble.blake3.create({ dkLen: 32 }).update(d).digest();
const kp = noble.ml_dsa65.keygen(new Uint8Array(32).fill(7)); const sign = async (m) => noble.ml_dsa65.sign(m, kp.secretKey);
const M = await laws.load(REPO);
const f = await org.buildFounding({ name: 'Z', about: '', directory: 'members', roles: M.book.roles, decisions: M.kinds }, { authorPublicKey: kp.publicKey, sign, blake3, createdAt: 1e12 });
const b = await org.buildEntry(f.objectId, { act: 'vote', proposal: 'a'.repeat(64), choice: 'yes' }, { authorPublicKey: kp.publicKey, sign, blake3, createdAt: 1e12, prev: [f.objectId] });
for (const [k, v] of Object.entries(b.submission)) console.log(k, typeof v === 'string' ? v.length + ' chars: ' + v.slice(0, 40) : JSON.stringify(v).slice(0, 80));
const kind = M.kinds[0].id;
for (const body of [String.fromCharCode(34).repeat(2000), String.fromCharCode(92).repeat(2000), String.fromCharCode(0x4e2d).repeat(2000)]) {
  try { const q = await org.buildEntry(f.objectId, { act: 'propose', proposal_type: kind, title: 'T', body, closes_at: 2e12 }, { authorPublicKey: kp.publicKey, sign, blake3, createdAt: 1e12, prev: [f.objectId] });
    const s = JSON.stringify(q.submission); console.log('question body of 2,000 x', JSON.stringify(body[0]), '-> object JSON', s.length, 'chars,', Buffer.byteLength(s), 'bytes'); }
  catch (e) { console.log('question build failed:', e.message); }
}
