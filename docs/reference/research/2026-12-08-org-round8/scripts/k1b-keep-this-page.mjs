// K1b: the honest way out of a tie ("Keep this page", a member's merge following one page) does not close the
// gap K1 opens: it keeps the two phones exactly one supporter apart. B (no refused act) sees a 0-0 tie;
// member V2 keeps 2b there. That merge counts and is relayed to A; A still holds M's refused act on 2a.
import { mods, world, raw, foldOf, idOf, keyOf, MIN } from './h7.mjs';
const m = await mods();
const { org } = m;
const w = await world(m, { book: true });
const O = 0, C = 2, V1 = 3, V2 = 4, M = 9;
await w.enrol(O, C); await w.enrol(O, V1); await w.enrol(O, V2); await w.enrol(O, M);
await w.sign('clerk', O, { act: 'clerk', who: keyOf(C) });
const closesAt = w.clock + 30 * MIN;
const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt } });
await w.sign('v1', V1, { act: 'vote', proposal: q, choice: 'yes' });
await w.sign('p1', C, { act: 'minute' });
w.clock = closesAt + 10 * MIN;
const view = w.all().slice();
const p1 = w.id('p1');
const heads = org.buildable(await w.fold(view), keyOf(C), w.clock);
const pa = await w.sign('p2a', C, { act: 'minute', seq: 2, after: p1 }, { prev: heads, at: w.clock + 1 });
const pb = await w.sign('p2b', C, { act: 'minute', seq: 2, after: p1 }, { prev: heads, at: w.clock + 2 });
const e = await w.sign('M refused', M, { act: 'remove', who: keyOf(V1) }, { prev: [pa], at: w.clock + 3, aside: true });
const keep = await w.sign('V2 keeps 2b', V2, { act: 'merge' }, { prev: [pb], at: w.clock + 4 });
const show = async (label, ids) => { const st = await foldOf(w, w.subsOf(ids)); const r = st.proposals.get(q).result; console.log(label.padEnd(46), '| book', st.book.pages.length, st.book.pages.includes(pa) ? '(2a)' : st.book.pages.includes(pb) ? '(2b)' : '', '| stopped', st.book.stopped ? st.book.stopped.supporters.join('-') : '-', '| Q', r.outcome, r.finality, '| keep counted:', st.log.find((l) => l.entryId === keep).refused == null); };
await show('phone B after V2 keeps 2b', w.all());
await show('phone A (holds M\'s refused act) after V2 keeps 2b', [...w.all(), e]);
