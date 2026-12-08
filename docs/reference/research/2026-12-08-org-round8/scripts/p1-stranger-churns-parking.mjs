// P1: "a stranger's note costs nothing" (A1') is about stores and folds; it still changes what is parked, and
// both apps save on that. One stranger key, one note at a time: each note pushes its own oldest out of its
// 32-object share, so the parked list changes on EVERY note. The desktop's set_parked then rewrites the
// whole organisations file (every log: about 70 MB and 0.5 s at 10,000 entries, rs-save-cost.out.txt); the
// website's takeFor rewrites its page record (the parked notes, up to 256 objects) on every take anyway.
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY, HOUR, mail } from './h7.mjs';
const m = await mods();
const w = await world(m, {});
await w.enrol(0, 8);
const base = w.subsOf(w.all());
const P = phone(8, base);
P.view = await foldOf(w, base);
let now = w.clock + MIN, changes = 0, stores = 0, folds = 0;
const ids = (list) => JSON.stringify(list.map((n) => [mail.trimParked ? 0 : 0, n.objects.map((s) => idOf(w, s))]));
const NOTES = 40;
for (let i = 0; i < NOTES; i++) {
  const objs = []; for (let j = 0; j < 4; j++) objs.push((await raw(w, 99, { act: 'listing', name: 's' + i + 'x' + j, level: 'members' }, [base[base.length - 1].object_type ? idOf(w, base[base.length - 1]) : ''], now)).sub);
  const before = ids(P.parked);
  const r = await mail.takeNotes(w.orgId, P.log, [{ from: keyOf(99), objects: objs }], P.parked, keyOf(8), now, m.deps, P.view);
  stores += r.stores; folds += r.folds;
  P.parked = mail.trimParked(r.parked.map((p) => ({ ...p })), now);
  if (ids(P.parked) !== before) changes++;
  now += 1000;
}
console.log(`one stranger, ${NOTES} notes of 4 objects: stores ${stores}, folds ${folds}, parked list changed on ${changes} of ${NOTES} notes (each change = one whole-file save on the desktop)`);
