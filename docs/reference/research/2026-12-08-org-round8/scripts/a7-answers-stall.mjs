// A7': "an honest change never waits behind a want" holds for the WANT, not for what it costs. One want of
// 32 ids from any current member (heads: none) makes the asked phone queue up to ANSWER_PER_PERSON_MAX (512)
// objects as 256 two-object NOTES, and enqueue puts notes in arrival order, so the asked phone's own next
// change goes out after all 256 (one sealed DM a second after a burst of six: about four minutes). The same
// member asks again every ASK_TTL_MS, and every member may ask; the inviter's whole-log send to a newcomer is
// the honest version of the same thing (one note per two objects).
import { mods, world, raw, phone, take, foldOf, idOf, keyOf, MIN, DAY } from './h7.mjs';
const m = await mods();
const { org } = m;
const om = (await import('./h7.mjs')).mail;
const w = await world(m, {});
const O = 0, A = 1, M = 9, V1 = 3;
await w.enrol(O, A, 'admin'); await w.enrol(O, M); await w.enrol(O, V1);
for (let i = 0; i < 600; i++) await w.sign('L' + i, V1, { act: 'listing', name: 'v' + i, level: 'members' }, { prev: i ? [w.id('L' + (i - 1))] : [w.all()[w.all().length - 1]], at: w.clock + 1000 + i });
const subs = w.subsOf(w.all());
const st = await foldOf(w, subs);
const heads = om.haveHeads(st);
console.log('A holds', subs.length - 1, 'entries; have heads', heads.length);
// M (a plain member) asks A for the heads, telling no heads of its own.
const outbox = [];
const answered = new Map();
const now = w.clock + 10 * MIN;
const items = om.answer(st, keyOf(M), heads.slice(0, 32), [], answered, now);
om.enqueue(outbox, items);
const objs = items.reduce((a, x) => a + x.ids.length, 0);
console.log('one want of', Math.min(32, heads.length), 'ids from M: A queues', items.length, 'notes carrying', objs, 'objects');
// A signs a vote right after: where does it go?
om.enqueue(outbox, om.chunked(w.orgId, org.hex(keyOf(O)), ['ab'.repeat(32)]));
const pos = outbox.findIndex((x) => x.ids[0] === 'ab'.repeat(32));
console.log("A's own next change is queued at position", pos, 'of', outbox.length, '-> sent after about', Math.max(0, pos - 6), 'seconds at one a second');
// Ten minutes later, M asks the same again.
const again = om.answer(st, keyOf(M), heads.slice(0, 32), [], answered, now + 10 * MIN + 1);
console.log('ten minutes later the same want queues', again.length, 'notes again');
