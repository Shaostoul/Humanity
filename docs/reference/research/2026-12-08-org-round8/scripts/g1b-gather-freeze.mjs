// G1b: the freeze. MODE=member (default): a current member M with no role; MODE=former: X, removed by the owner
// after a question X was asked, sending only votes on it (the A1' exception).
// 256 chains of the sender's own entries, delivered level by level, so every prefix the gather cap leaves is
// kept whole by S3' (all chain tops are seeds) and the phone's log reaches exactly MAX_ENTRIES + 1 entries.
// Then nothing new is ever stored on that phone: an honest vote, the owner's removal of the flooder, nothing.
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY } from './h7.mjs';
const MODE = process.env.MODE || 'member';
const t0 = Date.now();
const m = await mods();
const { org } = m;
const w = await world(m, {});
const O = 0, A = 1, F = 9, V1 = 3;
await w.enrol(O, A, 'admin'); await w.enrol(O, F); await w.enrol(O, V1);
const closesAt = w.clock + 30 * DAY;
const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt } });
const oldHead = w.all()[w.all().length - 1];
if (MODE === 'former') await w.sign('O removes F', O, { act: 'remove', who: keyOf(F) });
const base = w.subsOf(w.all());
const st0 = await foldOf(w, base);
console.log('MODE', MODE, '| F a member in the phone\'s view:', !!org.memberOf(st0, keyOf(F)), '| F in Q\'s electorate:', !!st0.proposals.get(q).electorate?.has?.(org.hex(keyOf(F))));
const CH = 256;
const room = org.MAX_ENTRIES + 1 - (base.length - 1);
const levels = Math.ceil(room / CH);
const tops = new Array(CH).fill(oldHead);
const flood = [];
let at = MODE === 'former' ? closesAt - 10 * DAY : w.clock + 1000;
for (let l = 0; l < levels && flood.length < room; l++) {
  for (let c = 0; c < CH && flood.length < room; c++) {
    const act = MODE === 'former' ? { act: 'vote', proposal: q, choice: (l + c) % 2 ? 'yes' : 'no' } : { act: 'listing', name: 'c' + c + 'l' + l, level: 'members' };
    const e = await raw(w, F, act, [tops[c]], at++);
    flood.push(e.sub); tops[c] = e.id;
  }
}
console.log('flood', flood.length, 'entries (room', room, ') built in', Date.now() - t0, 'ms');
const P = phone(A, base);
let now = Math.max(at, w.clock) + 1000;
for (let i = 0; i < flood.length; i += 2500) {
  const r = await take(w, P, [{ from: F, objects: flood.slice(i, i + 2500) }], now += 1000);
  console.log('  take batch', i / 2500, 'merged', r.merged, 'log entries now', P.log.length - 1, 'stores', r.stores, 'folds', r.folds);
}
const st = await foldOf(w, P.log);
console.log('fold of the phone\'s log: entries read', st.log.length - 1, '(the log holds', P.log.length - 1, ')');
const hv = await raw(w, V1, { act: 'vote', proposal: q, choice: 'yes' }, org.buildable(st, keyOf(V1), now).slice(-16), now += 1000);
const r1 = await take(w, P, [{ from: V1, objects: [hv.sub] }], now += 1000);
console.log("V1's honest vote, from V1: merged", r1.merged, '| stored', P.log.some((s) => idOf(w, s) === hv.id), '| parked', P.parked.length);
const od = await raw(w, O, MODE === 'former' ? { act: 'listing', name: 'owner', level: 'members' } : { act: 'remove', who: keyOf(F) }, org.buildable(st, keyOf(O), now).slice(-16), now += 1000);
const r2 = await take(w, P, [{ from: O, objects: [od.sub] }], now += 1000);
console.log("the owner's next entry, from O: merged", r2.merged, '| stored', P.log.some((s) => idOf(w, s) === od.id));
// The phone's own change: org.signKept as orgs-app.js signs it.
const mine = P.log.slice();
const sk = await org.signKept(w.orgId, mine, { act: 'listing', name: 'me', level: 'members' }, { authorPublicKey: keyOf(A), sign: async () => new Uint8Array(3309), blake3: m.blake3, pqVerify: m.deps.pqVerify, heads: org.buildable(st, keyOf(A), now) });
console.log("the phone's own change (signKept): refused =", sk.refused);
console.log('elapsed', Date.now() - t0, 'ms');
