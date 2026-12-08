// E2 (round-eight design, B6 + S3'): after evicting his own closing page (e1 part 1), the keeper writes a new
// closing page at the same number from an old view that leaves out two yes votes. It is now the first page
// in its chain to close Q and the only candidate stored anywhere: Final(passed) becomes Final(not passed).
// Round seven's store and fold; round eight keeps S3' and reads the result off the closing page's own past,
// so the second page's result is what K5 counts in ITS past (shown here by round seven's fold too).
import { mods, keyOf, MIN } from './h7.mjs';
const m = await mods();
const { org, deps } = m;
const reg = (await import('./h7.mjs')).regress;
const laws = (await import('./h7.mjs')).laws;
const SM = Number(process.env.SM || 8);
const O = 0, C = 2, V1 = 3, V2 = 4, M = 9;
const w = await reg.world(m, { book: true });
await w.enrol(O, C); await w.enrol(O, V1); await w.enrol(O, V2); await w.enrol(O, M);
await w.sign('O names C clerk', O, { act: 'clerk', who: keyOf(C) });
const closesAt = w.clock + 30 * MIN;
const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt } });
await w.sign('page 1', C, { act: 'minute' });
const p1 = w.id('page 1');
const mNo = await w.sign('M no', M, { act: 'vote', proposal: q, choice: 'no' });
const before = w.all().slice(); // the view with M's no and without the yes votes
await w.sign('V1 yes', V1, { act: 'vote', proposal: q, choice: 'yes' });
await w.sign('V2 yes', V2, { act: 'vote', proposal: q, choice: 'yes' });
w.clock = closesAt + 10 * MIN;
const heads = org.buildable(await w.fold(w.all()), keyOf(C), w.clock);
const p2 = await w.sign('page 2', C, { act: 'minute', seq: 2, after: p1 }, { prev: heads, at: w.clock + 1 });
const H = w.all().slice();
const show = async (label, ids) => {
  const raw = w.subsOf(ids);
  const s = await laws.withCaps(m, { signerMax: SM }, () => org.store(w.orgId, raw, deps));
  const kept = new Set(s.objects.map((x) => org.objectIdOf(x, m.blake3)));
  const st = (await org.fold(w.orgId, s.objects, deps)).state;
  const r = st.proposals.get(q).result;
  const nm = (x) => (x === p1 ? 'p1' : x === p2 ? 'p2' : 'p2\'');
  console.log(label.padEnd(50), '| page 2 stored', kept.has(p2), '| book', JSON.stringify(st.book.pages.map(nm)), '| Q', r.outcome, r.yes + '-' + r.no, r.finality);
};
console.log('SIGNER_MAX =', SM);
await show('H: page 2 closes Q', H);
// C: a chain of his own entries from the OLD view (no yes votes in it), deeper than page 2, and the new page 2
// on its tip. C's SIGNER_MAX deepest entries are now the chain's tip and the new page: page 2 is evicted.
const oldHeads = org.buildable(await w.fold(before), keyOf(C), w.clock);
let prev = oldHeads; const chain = [];
for (let i = 0; i < SM + 6; i++) { const id = await w.sign('C c' + i, C, { act: 'listing', name: 'c' + i, level: 'members' }, { prev, at: w.clock + 2 + i, aside: true }); chain.push(id); prev = [id]; }
const p2b = await w.sign('page 2 again', C, { act: 'minute', seq: 2, after: p1 }, { prev, at: w.clock + 100, aside: true });
const e1 = chain[0], sib = chain.slice(1);

await show("H': + C's old-view chain of " + chain.length + ' + a new page 2 on it', [...H, ...chain, p2b]);
await show('control: the same new page 2 with no chain', [...H, p2b]);
