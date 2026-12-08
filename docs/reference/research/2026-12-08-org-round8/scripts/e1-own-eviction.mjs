// E1 (round-eight design): S3' is a function of the set but NOT monotone in inclusion: a signer's own
// unfollowed entry is evicted from every store once that signer has SIGNER_MAX deeper entries. Round eight
// keeps S3' unchanged (only the number, 64) and says "the count reads exactly the store". So:
//  part 1: the keeper evicts his own closing page (no one followed it yet): the Final result's only
//          candidate leaves every store (B6's "by construction" proof assumes the page stays stored);
//  part 2: a base member evicts their own support for a fork page: supporters SHRINK, the canonical book
//          moves back with no page added (B5 "supporters only ever grow", L7);
//  part 3: one member supports both pages: a settled 1-0 fork becomes a 1-1 stop with no page added (L7).
// Runs on round seven's store and fold (S3', supporters and K5 are the parts round eight keeps).
import { mods, keyOf, MIN } from './h7.mjs';
const m = await mods();
const { org, deps } = m;
const reg = (await import('./h7.mjs')).regress;
const laws = (await import('./h7.mjs')).laws;
const SM = Number(process.env.SM || 8);
const O = 0, C = 2, V1 = 3, V2 = 4, M = 9;
const name = (w, x, names) => names[x] || x.slice(0, 6);
async function base() {
  const w = await reg.world(m, { book: true });
  await w.enrol(O, C); await w.enrol(O, V1); await w.enrol(O, V2); await w.enrol(O, M);
  await w.sign('O names C clerk', O, { act: 'clerk', who: keyOf(C) });
  const closesAt = w.clock + 30 * MIN;
  const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt } });
  await w.sign('V1 yes', V1, { act: 'vote', proposal: q, choice: 'yes' });
  await w.sign('V2 yes', V2, { act: 'vote', proposal: q, choice: 'yes' });
  await w.sign('page 1', C, { act: 'minute' });
  w.clock = closesAt + 10 * MIN;
  return { w, q, p1: w.id('page 1') };
}
async function judge(w, ids, q, names, label) {
  const raw = w.subsOf(ids);
  const s = await laws.withCaps(m, { signerMax: SM }, () => org.store(w.orgId, raw, deps));
  const keptIds = new Set(s.objects.map((x) => org.objectIdOf(x, m.blake3)));
  const st = (await org.fold(w.orgId, s.objects, deps)).state;
  const r = st.proposals.get(q);
  const res = r ? r.result.outcome + ' ' + r.result.yes + '-' + r.result.no + ' ' + r.result.finality : 'ABSENT';
  console.log(label.padEnd(58), '| stored', String(keptIds.size).padStart(3), 'of', String(raw.length).padStart(3), '| book', JSON.stringify(st.book.pages.map((x) => name(w, x, names))), st.book.stopped ? 'stopped ' + st.book.stopped.supporters.join('-') : '', '| Q', res);
  return { keptIds, st };
}
console.log('SIGNER_MAX =', SM);
// ---- part 1
{
  const { w, q, p1 } = await base();
  const viewIds = w.all().slice();
  const heads = org.buildable(await w.fold(viewIds), keyOf(C), w.clock);
  const p2 = await w.sign('page 2', C, { act: 'minute', seq: 2, after: p1 }, { prev: heads, at: w.clock + 1 });
  const honest = w.all().slice();
  const names = { [p1]: 'p1', [p2]: 'p2' };
  console.log('\npart 1: the keeper evicts his own closing page');
  await judge(w, honest, q, names, 'every phone after page 2 (the closing page)');
  // C: e1 with page 2's own prev (same depth as page 2, does not follow it), then SM siblings on e1.
  const e1 = await w.sign('C e1', C, { act: 'listing', name: 'e1', level: 'members' }, { prev: heads, at: w.clock + 2, aside: true });
  const sib = [];
  for (let i = 0; i < SM; i++) sib.push(await w.sign('C s' + i, C, { act: 'listing', name: 's' + i, level: 'members' }, { prev: [e1], at: w.clock + 3 + i, aside: true }));
  const r = await judge(w, [...honest, e1, ...sib], q, names, 'after C signs ' + (SM + 1) + ' entries not following page 2');
  console.log('   page 2 still stored:', r.keptIds.has(p2));
  // Control: V1 signed one entry following page 2 before C's entries arrived.
  const f = await w.sign('V1 follows p2', V1, { act: 'listing', name: 'v', level: 'members' }, { prev: [p2], at: w.clock + 50, aside: true });
  const r2 = await judge(w, [...honest, f, e1, ...sib], q, names, 'control: V1 followed page 2 first');
  console.log('   page 2 still stored:', r2.keptIds.has(p2));
}
// ---- parts 2 and 3
{
  const { w, q, p1 } = await base();
  const viewIds = w.all().slice();
  const heads = org.buildable(await w.fold(viewIds), keyOf(C), w.clock);
  const pa = await w.sign('page 2a', C, { act: 'minute', seq: 2, after: p1 }, { prev: heads, at: w.clock + 1 });
  const pb = await w.sign('page 2b', C, { act: 'minute', seq: 2, after: p1 }, { prev: heads, at: w.clock + 2 });
  const honest = w.all().slice();
  const names = { [p1]: 'p1', [pa]: 'p2a', [pb]: 'p2b' };
  console.log('\npart 2: a base member evicts their own support');
  await judge(w, honest, q, names, 'clerk forked page 2 (0-0)');
  const e = await w.sign('M supports 2a (refused act)', M, { act: 'remove', who: keyOf(V1) }, { prev: [pa], at: w.clock + 3, aside: true });
  await judge(w, [...honest, e], q, names, 'M signs one entry following 2a only');
  // M: m1 on the pre-fork heads (depth of the pages), m2 on m1, then SM siblings on m2: all deeper than e.
  const m1 = await w.sign('M m1', M, { act: 'listing', name: 'm1', level: 'members' }, { prev: heads, at: w.clock + 4, aside: true });
  const m2 = await w.sign('M m2', M, { act: 'listing', name: 'm2', level: 'members' }, { prev: [m1], at: w.clock + 5, aside: true });
  const ms = [];
  for (let i = 0; i < SM; i++) ms.push(await w.sign('M s' + i, M, { act: 'listing', name: 'ms' + i, level: 'members' }, { prev: [m2], at: w.clock + 6 + i, aside: true }));
  const r = await judge(w, [...honest, e, m1, m2, ...ms], q, names, 'M signs ' + (SM + 2) + ' entries following neither page');
  console.log('   M\'s support entry still stored:', r.keptIds.has(e));
  console.log('\npart 3: one member supports both pages');
  const e2 = await w.sign('M supports 2b too', M, { act: 'remove', who: keyOf(V2) }, { prev: [pb], at: w.clock + 40, aside: true });
  await judge(w, [...honest, e, e2], q, names, 'M signs a second entry following 2b only');
}
