// J2 (round six s2/s2b by another attacker): STRANGERS still share parking with honest notes the gate could
// not let in yet. A newcomer V's vote reaches member P before V's acceptance does (the inviter forwards the
// acceptance only after the whole log it sends V). At P, V is an open invitee: V's note is cut to nothing and
// parked whole (waits: false), competing by age with every stranger's note within 64 notes / 256 objects.
// 64 throwaway keys, one note each, sent earlier, keep it out. When V's acceptance arrives, `wants` asks only
// for what a stored entry follows, so P never asks for V's vote.
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY, HOUR } from './h7.mjs';
const m = await mods();
const { org } = m;
const om = (await import('./h7.mjs')).mail;
const w = await world(m, {});
const O = 0, I = 1, P = 8, V = 4;
await w.enrol(O, I, 'admin'); await w.enrol(O, P);
const invV = await w.sign('invV', I, { act: 'invite', who: keyOf(V), role: 'member', until: w.clock + 7 * DAY });
const base = w.all().slice();
const accV = await w.sign('accV', V, { act: 'accept', invite: invV }, { prev: [invV] });
const q = await w.sign('Q2', O, { act: 'propose', motion: { kind: 'everyday', title: 'Fix the pump?', body: '', closesAt: w.clock + 2 * HOUR } });
const vV = await w.sign('vV', V, { act: 'vote', proposal: q, choice: 'yes' });
const sub = (id) => w.rows.find((r) => r.id === id).sub;
const Ph = phone(P, w.subsOf(base));
let now = w.clock + MIN;
const STR = Number(process.env.STRANGERS ?? 64);
for (let s = 0; s < STR; s++) {
  const objs = []; for (let j = 0; j < 4; j++) objs.push((await raw(w, 100 + s, { act: 'listing', name: 's' + s + j, level: 'members' }, [base[base.length - 1]], now)).sub);
  await take(w, Ph, [{ from: 100 + s, objects: objs }], now); now += 1000;
}
console.log(`${STR} strangers' notes parked: ${Ph.parked.length} notes, ${Ph.parked.reduce((a, n) => a + n.objects.length, 0)} objects`);
const r1 = await take(w, Ph, [{ from: V, objects: [sub(vV)] }], now += 1000);
console.log("V's vote reaches P (V an open invitee there): merged", r1.merged, "| parked:", Ph.parked.some((n) => n.objects.some((s) => idOf(w, s) === vV)));
// O's question arrives; it waits for V's acceptance, which P asks of O and gets.
await take(w, Ph, [{ from: O, objects: [sub(q)] }], now += 1000);
await take(w, Ph, [{ from: O, objects: [sub(accV)] }], now += 1000);
const st = await foldOf(w, Ph.log);
console.log('V a member at P:', !!org.memberOf(st, keyOf(V)), '| Q2 held:', Ph.log.some((s) => idOf(w, s) === q), "| V's vote stored:", Ph.log.some((s) => idOf(w, s) === vV));
const asks = om.wants(st, keyOf(P), new Map(), Ph.parked, now, m.blake3).flatMap((it) => it.ids);
console.log("P's wants ask for V's vote:", asks.includes(vV));
const r = st.proposals.get(q).result;
console.log(`P shows Q2 ${r.yes}-${r.no}-${r.abstain} of ${r.electorate} (V's yes missing)`);
