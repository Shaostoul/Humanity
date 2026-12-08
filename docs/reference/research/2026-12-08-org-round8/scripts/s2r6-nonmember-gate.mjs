// Round six S2 re-run: "the A1 gate was false on a non-member device". The design (A1'): "A device that is not
// yet a member takes notes only from the signer of the invitation it accepted." gateOf's non-member branch also
// lets in anyone whose OWN note carries an invitation naming this device that they signed ("read, not checked:
// the store and the fold check it"), so any stranger who writes one costs this device a store and a
// foldInvitation of everything it holds, per note. A removed member's device holds the whole log.
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY, HOUR, mail } from './h7.mjs';
const m = await mods();
const { org } = m;
const w = await world(m, {});
const O = 0, R = 8;
await w.enrol(O, R);
const N = Number(process.env.N ?? 3000);
for (let i = 0; i < N; i++) await raw(w, O, { act: 'listing', name: 'o' + i, level: 'members' }, [w.all()[w.all().length - 1]], w.clock + i).then((e) => { w.rows.push({ id: e.id, k: O, at: w.clock + i, sub: e.sub, act: null, aside: false }); });
w.clock += N + 1000;
await w.sign('O removes R', O, { act: 'remove', who: keyOf(R) });
const D = phone(R, w.subsOf(w.all()));
D.view = await foldOf(w, D.log);
console.log("R's device holds", D.log.length - 1, 'entries; R a member there:', !!org.memberOf(D.view, keyOf(R)));
for (let s = 0; s < 3; s++) {
  const S = 200 + s;
  const fakeInv = await raw(w, S, { act: 'invite', who: keyOf(R), role: 'member', until: w.clock + DAY }, [w.all()[w.all().length - 1]], w.clock + 10);
  const junk = await raw(w, S, { act: 'listing', name: 'junk', level: 'members' }, [fakeInv.id], w.clock + 11);
  const t = performance.now();
  const r = await mail.takeNotes(w.orgId, D.log, [{ from: keyOf(S), objects: [fakeInv.sub, junk.sub] }], D.parked, keyOf(R), w.clock + HOUR, m.deps, D.view);
  console.log(`stranger ${s}'s note with an invitation it wrote for R: stores ${r.stores} folds ${r.folds} merged ${r.merged} | ${(performance.now() - t).toFixed(0)} ms`);
  D.parked = mail.trimParked(r.parked, w.clock + HOUR);
}
