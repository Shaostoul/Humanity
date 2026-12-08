// S4b: a REMOVED member spends the organisation's lifetime through A1''s exception. X was asked question Q,
// then removed by the owner. X sends notes holding only X's own votes on Q (each following the one before,
// from X's old view, dated before the closing time): the gate takes every one, the store admits them (X is a
// member in each one's own past), every one is a valid vote (refused null: counted, so A6 relays them, and
// buildable, so P1 builds on X's last). The next honest entry follows X's last vote, its own past holds the
// whole chain, and S4 refuses it on every phone: nothing honest is ever stored again.
// Caps lowered (setCaps, the test build's own knob) so it runs in seconds; at the real caps it is the same
// with a chain of about 10,000 votes (about 5,000 sealed notes, to ONE member: A6 carries them to the rest).
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY } from './h7.mjs';
const m = await mods();
const { org } = m;
const om = (await import('./h7.mjs')).mail;
org.setCaps({ signerMax: 8, maxEntries: 96 });
const w = await world(m, {});
const O = 0, A = 1, X = 9, V1 = 3, V2 = 4;
await w.enrol(O, A, 'admin'); await w.enrol(O, X); await w.enrol(O, V1); await w.enrol(O, V2);
const closesAt = w.clock + 30 * DAY;
const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt } });
const oldHead = q; const qAt = w.clock;
await w.sign('O removes X', O, { act: 'remove', who: keyOf(X) });
const base = w.subsOf(w.all());
// X's chain of votes, from the old view.
const chain = []; let prev = [oldHead]; let at = qAt + 100;
for (let i = 0; i < 96; i++) { const e = await raw(w, X, { act: 'vote', proposal: q, choice: i % 2 ? 'yes' : 'no' }, prev, at++); chain.push(e); prev = [e.id]; }
const Ph = phone(A, base);
let now = w.clock + 1000;
const r = await take(w, Ph, [{ from: X, objects: chain.map((e) => e.sub) }], now);
const st = Ph.view;
const stored = chain.filter((e) => Ph.log.some((s) => idOf(w, s) === e.id));
const lastStored = stored[stored.length - 1];
const line = st.log.find((l) => l.entryId === lastStored.id);
console.log('X a member here:', !!org.memberOf(st, keyOf(X)), '| X\'s votes stored', stored.length, 'of', chain.length, '| the last one\'s verdict', line.refused, '| counted heads include it:', om.haveHeads(st).includes(lastStored.id));
const bl = org.buildable(st, keyOf(V1), now);
console.log('P1 (buildable) for V1 follows X\'s last vote:', bl.includes(lastStored.id));
// V1 signs a vote on its own phone (holding what A holds) and it is delivered to A.
const mine = Ph.log.slice();
const sk = await org.signKept(w.orgId, mine, { act: 'vote', proposal: q, choice: 'yes' }, { authorPublicKey: keyOf(V1), sign: async () => new Uint8Array(3309), blake3: m.blake3, pqVerify: m.deps.pqVerify, heads: bl, createdAt: now + 500 });
console.log("V1's own phone signs a vote: refused =", sk.refused);
const hv = await raw(w, V1, { act: 'vote', proposal: q, choice: 'yes' }, bl, now += 1000);
const r2 = await take(w, Ph, [{ from: V1, objects: [hv.sub] }], now += 1000);
console.log("V1's vote delivered to A: merged", r2.merged, '| stored', Ph.log.some((s) => idOf(w, s) === hv.id));
const od = await raw(w, O, { act: 'listing', name: 'owner', level: 'members' }, org.buildable(st, keyOf(O), now), now += 1000);
const r3 = await take(w, Ph, [{ from: O, objects: [od.sub] }], now += 1000);
console.log("the owner's next entry delivered: merged", r3.merged, '| stored', Ph.log.some((s) => idOf(w, s) === od.id));
