// J1: an honest newcomer's first vote is dropped by every phone that has not yet got the newcomer's
// acceptance, and nothing ever asks for it again. A1' takes from an open invitee "only their acceptance and its
// past"; the vote's note carries only the vote (deliveries send the new ids), so it is cut to nothing and
// dropped, not parked. The acceptance reaches the other members only through the inviter's forward, which the
// inviter queues AFTER the whole log it sends the newcomer (orgs-app.js 381-386, engine/org_mail.rs
// forward_joins: two objects a note, one note a second: 500 notes for a 1,000-entry log). Once the acceptance
// arrives, `wants` asks only for what a stored entry follows, and nothing follows the vote: the phone never
// asks for it. It comes back only if a have that names it happens to reach this phone.
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY, HOUR } from './h7.mjs';
const m = await mods();
const { org } = m;
const om = (await import('./h7.mjs')).mail;
const w = await world(m, {});
const O = 0, I = 1, P = 8, V = 4;
await w.enrol(O, I, 'admin'); await w.enrol(O, P);
for (let i = 0; i < 1000; i++) await w.sign('L' + i, P, { act: 'listing', name: 'p' + i, level: 'members' }, { prev: [w.all()[w.all().length - 1]], at: w.clock + 1000 + i });
w.clock += 2000;
const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Fix the pump?', body: '', closesAt: w.clock + 2 * HOUR } });
const invV = await w.sign('invV', I, { act: 'invite', who: keyOf(V), role: 'member', until: w.clock + 7 * DAY });
const before = w.all().slice();
// V accepts on its phone; the inviter's phone takes it and queues the whole log for V, then the forwards.
const accV = await w.sign('accV', V, { act: 'accept', invite: invV }, { prev: [invV] });
const stI0 = await foldOf(w, w.subsOf(before)); const stI1 = await foldOf(w, w.subsOf(w.all()));
const outbox = [];
for (const j of om.joinedByMyInvitation(stI0, stI1, keyOf(I))) {
  om.enqueue(outbox, om.chunked(w.orgId, org.hex(j.key), w.subsOf(w.all()).map((s) => idOf(w, s))));
  for (const x of stI1.members.values()) { const k = org.hex(x.key); if (k !== org.hex(j.key) && k !== org.hex(keyOf(I))) om.enqueue(outbox, om.chunked(w.orgId, k, [j.accept])); }
}
const toP = outbox.findIndex((it) => it.to === org.hex(keyOf(P)));
console.log("the inviter's outbox:", outbox.length, "notes; V's acceptance goes to P as note", toP, '(at one a second after a burst of six: about', toP - 6, 's)');
// V, holding the log, votes; V's own delivery reaches P first.
const vV = await w.sign('vV', V, { act: 'vote', proposal: q, choice: 'yes' });
const sub = (id) => w.rows.find((r) => r.id === id).sub;
const Ph = phone(P, w.subsOf(before));
let now = w.clock + MIN;
const r1 = await take(w, Ph, [{ from: V, objects: [sub(vV)] }], now);
console.log("V's vote at P before the acceptance: merged", r1.merged, '| parked', Ph.parked.length);
const r2 = await take(w, Ph, [{ from: I, objects: [sub(accV)] }], now += (toP - 6) * 1000);
const st = Ph.view;
console.log('after the forward: V a member at P', !!org.memberOf(st, keyOf(V)), "| V's vote stored", Ph.log.some((s) => idOf(w, s) === vV));
const asks = om.wants(st, keyOf(P), new Map(), Ph.parked, now, m.blake3).flatMap((it) => it.ids);
console.log("P's wants ask for V's vote:", asks.includes(vV), '| ask', asks.length, 'ids');
console.log('Q closes at', new Date(w.acts.get(q).motion.closesAt).toISOString().slice(11, 16), '| P without the vote shows', (() => { const r = st.proposals.get(q).result; return `${r.yes}-${r.no}-${r.abstain}`; })());
