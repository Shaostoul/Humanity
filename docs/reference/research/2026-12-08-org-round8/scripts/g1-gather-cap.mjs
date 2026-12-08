// G1: org-log.js `gather` (and org.rs `gather`) stop reading at MAX_ENTRIES + 1 entries IN INPUT ORDER, with the
// hard constant (setCaps does not lower it). Above 10,001 entries the store is a function of the ORDER, not
// the set, and a phone whose log reached 10,001 never stores another entry: every new arrival is appended
// after its log and cut off.
// A current member M (no role) floods 512 chains of 20 of their own listing entries: every chain top is a seed
// in M's bucket, closure keeps every chain (10,240 entries, all admitted: M is a member in each one's past).
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY } from './h7.mjs';
const t0 = Date.now();
const m = await mods();
const { org } = m;
console.log('MAX_ENTRIES', org.MAX_ENTRIES, 'CAPS', JSON.stringify(org.CAPS));
const w = await world(m, {});
const O = 0, A = 1, M = 9, V1 = 3;
await w.enrol(O, A, 'admin'); await w.enrol(O, M); await w.enrol(O, V1);
const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt: w.clock + 30 * DAY } });
const base = w.subsOf(w.all());
const head = w.all()[w.all().length - 1];
// The flood: 512 chains x 20.
const CH = 512, LEN = 20;
const flood = [];
let at = w.clock + 1000;
for (let c = 0; c < CH; c++) {
  let prev = [head];
  for (let i = 0; i < LEN; i++) {
    const e = await raw(w, M, { act: 'listing', name: 'c' + c + 'i' + i, level: 'members' }, prev, at++);
    flood.push(e.sub); prev = [e.id];
  }
}
console.log('flood built', flood.length, 'entries in', Date.now() - t0, 'ms');
// An honest vote by V1, built on the base view (as an honest phone that has not yet seen the flood would).
const hv = await raw(w, V1, { act: 'vote', proposal: q, choice: 'yes' }, [head], at++);
// 1. The store is a function of the order: the same set, two orders.
const s1 = await org.store(w.orgId, [...base, ...flood, hv.sub], m.deps);
const s2 = await org.store(w.orgId, [...base, hv.sub, ...flood], m.deps);
const has = (k, id) => k.objects.some((s) => idOf(w, s) === id);
console.log('store(base+flood+vote): kept', k1len(s1), 'honest vote kept:', has(s1, hv.id));
console.log('store(base+vote+flood): kept', k1len(s2), 'honest vote kept:', has(s2, hv.id));
function k1len(k) { return k.objects.length; }
const same = k1len(s1) === k1len(s2) && s1.objects.every((s, i) => idOf(w, s) === idOf(w, s2.objects[i]));
console.log('SAME SET, SAME STORE?', same);
// 2. A phone that took the flood (from M, a current member: the gate lets it in) never stores anything new.
const P = phone(V1 + 100, base);
P.k = A; // admin A's phone
let now = at + 1000;
for (let i = 0; i < flood.length; i += 2000) {
  const r = await take(w, P, [{ from: M, objects: flood.slice(i, i + 2000) }], now += 1000);
  console.log('  take flood batch', i / 2000, 'merged', r.merged, 'log now', P.log.length, 'stores', r.stores, 'folds', r.folds);
}
const r = await take(w, P, [{ from: V1, objects: [hv.sub] }], now += 1000);
console.log('honest vote delivered by its voter V1: merged', r.merged, 'stored:', P.log.some((s) => idOf(w, s) === hv.id), 'parked objects', P.parked.reduce((a, n) => a + n.objects.length, 0));
// Even a new entry by the owner, following the phone's own heads:
const st = await foldOf(w, P.log);
const od = await raw(w, O, { act: 'remove', who: keyOf(M) }, org.buildable(st, keyOf(O), now).slice(-16), now += 1000);
const r2 = await take(w, P, [{ from: O, objects: [od.sub] }], now += 1000);
console.log("owner's removal of M delivered: merged", r2.merged, 'stored:', P.log.some((s) => idOf(w, s) === od.id));
console.log('elapsed', Date.now() - t0, 'ms');
