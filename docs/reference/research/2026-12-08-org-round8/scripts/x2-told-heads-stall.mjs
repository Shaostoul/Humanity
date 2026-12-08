// X2 (round-eight design): a want tells only the asker's first WANT_IDS_MAX (32) heads, sorted by id
// (org-mail.js wants/onHave: haveHeads(view).slice(0, 32)), and the answer sends the asked entry's past MINUS
// the past of those told heads, oldest first, up to the answer cap. Round eight deletes A6, so every stored
// entry nobody follows is a head, refused acts included, and P1 never builds on a refused act: they stay
// heads for ever. One member signs 32 refused acts on their own acceptance alone, ids ground to sort first: every
// phone's want now tells only those, every answer is the oldest entries of the organisation, which the asker
// already holds, and the entry it asked for never comes. Round seven's A6 would hide refused heads, so this
// script stands VALID listings (counted, unfollowed) in for them; the exchange code is round seven's own.
import { mods, keyOf } from './h7.mjs';
const m = await mods();
const { org } = m;
const om = (await import('./h7.mjs')).mail;
const reg = (await import('./h7.mjs')).regress;
const CAP = Number(process.env.CAP || om.ANSWER_PER_PERSON_MAX); // round seven 512; round eight 64
const N = CAP + 40;
const O = 0, V1 = 3, V2 = 4, X = 6;
const w = await reg.world(m, {});
await w.enrol(O, V1); await w.enrol(O, V2); await w.enrol(O, X);
let prev = w.all().slice(-1);
let t = w.clock;
for (let i = 0; i < N; i++) { prev = [await w.sign('h' + i, [V1, V2][i % 2], { act: 'listing', name: 'h' + i, level: 'members' }, { prev, at: (t += 1000) })]; }
const x = prev[0];
const xParent = w.rows.find((r) => r.id === x);
// X's junk: on X's own acceptance alone (a past of a few entries), ids ground to start with "00".
const xAcc = w.id('P6 accepts');
const junk = [];
let at = t + 10_000;
while (junk.length < 32) {
  at++;
  const b = await org.buildEntry(w.orgId, { act: 'listing', name: 'j' + at, level: 'members' }, { authorPublicKey: keyOf(X), sign: async () => new Uint8Array(3309), blake3: m.blake3, createdAt: at, prev: [xAcc] });
  if (b.objectId.startsWith('00')) { w.rows.push({ id: b.objectId, k: X, at, sub: b.submission, act: null, aside: true }); junk.push(b.objectId); }
}
const all = w.all();
const fold = async (ids) => (await org.fold(w.orgId, w.subsOf(ids), m.deps)).state;
const B = await fold([...all, ...junk]);
const run = async (label, aIds) => {
  const A = await fold(aIds);
  const told = om.haveHeads(A).slice(0, om.WANT_IDS_MAX);
  const r = om.onHave(A, keyOf(V2), om.haveHeads(B), new Map(), t + 99_000);
  const want = r.wants.find((it) => it.ids.includes(x));
  const items = om.answer(B, keyOf(V1), want.ids, want.heads, new Map(), t + 99_000);
  const sent = items.flatMap((it) => it.ids);
  const held = new Set(aIds);
  console.log(label.padEnd(36), '| A heads', om.haveHeads(A).length, '| told', told.length, '(junk among them', told.filter((h) => junk.includes(h)).length + ')', '| answer', sent.length, 'objects, new to A', sent.filter((id) => !held.has(id)).length, '| carries x', sent.includes(x));
};
console.log('honest log', N, 'entries; answer cap', CAP, '; A lacks only the newest entry x');
await run('control: A without X\'s junk', all.filter((id) => id !== x));
await run('A holding X\'s 32 junk heads', [...all.filter((id) => id !== x), ...junk]);
