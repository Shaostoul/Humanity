// S4c: an INVITEE (not yet a member) spends the organisation's lifetime through its acceptance's past. A1'
// takes "their acceptance and the entries it rests on" (acceptanceOnly walks every object, any signer) and
// S2 now admits whatever is in the past of an admitted entry, so a chain of junk the invitee signed (or any
// stranger signed) before joining rides in under the acceptance, is kept by closure, and travels with it (A6:
// the acceptance counts, so it is relayed with its whole past). P1 then builds on the acceptance and the
// next honest entry's own past is over S4's cap on every phone. Caps lowered with the test build's knob.
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY } from './h7.mjs';
const m = await mods();
const { org } = m;
const om = (await import('./h7.mjs')).mail;
org.setCaps({ signerMax: 8, maxEntries: 96 });
const w = await world(m, {});
const O = 0, A = 1, N = 12, V1 = 3;
await w.enrol(O, A, 'admin'); await w.enrol(O, V1);
const inv = await w.sign('invite N', A, { act: 'invite', who: keyOf(N), role: 'member', until: w.clock + 30 * DAY });
const base = w.subsOf(w.all());
// N's junk: a chain of N's own listings (refused: N is no member) and, beside it, a stranger's chain.
const junk = []; let prev = [inv]; let at = w.clock + 1000;
for (let i = 0; i < 45; i++) { const e = await raw(w, N, { act: 'listing', name: 'j' + i, level: 'members' }, prev, at++); junk.push(e); prev = [e.id]; }
let sprev = [inv];
for (let i = 0; i < 45; i++) { const e = await raw(w, 40, { act: 'listing', name: 's' + i, level: 'members' }, sprev, at++); junk.push(e); sprev = [e.id]; }
const acc = await raw(w, N, { act: 'accept', invite: inv }, [prev[0], sprev[0]], at++);
const Ph = phone(O, base);
const r = await take(w, Ph, [{ from: N, objects: [...junk.map((e) => e.sub), acc.sub] }], at + 1000);
const st = Ph.view;
const kept = junk.filter((e) => Ph.log.some((s) => idOf(w, s) === e.id)).length;
console.log('N a member now:', !!org.memberOf(st, keyOf(N)), '| junk kept under the acceptance:', kept, 'of', junk.length, '| acceptance counted head:', om.haveHeads(st).includes(acc.id));
const bl = org.buildable(st, keyOf(V1), at + 2000);
console.log('P1 for V1 follows the acceptance:', bl.includes(acc.id));
const hv = await raw(w, V1, { act: 'listing', name: 'v1', level: 'members' }, bl, at + 3000);
const r2 = await take(w, Ph, [{ from: V1, objects: [hv.sub] }], at + 4000);
console.log("V1's next entry delivered: merged", r2.merged, '| stored', Ph.log.some((s) => idOf(w, s) === hv.id));
