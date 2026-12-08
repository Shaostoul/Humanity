// E3 (round-eight design, no book): the same S3' eviction removes an organiser's own unfollowed CLOSE from
// every store. N2's "closes are a union" shrinks, and a re-close from an old view becomes the only close: the
// votes the first close counted stop counting. Round eight's list of "what can change a closed result
// without a book" (section 5) does not include it; L8 forbids it.
import { mods, keyOf, MIN } from './h7.mjs';
const m = await mods();
const { org, deps, decision } = m;
const reg = (await import('./h7.mjs')).regress;
const laws = (await import('./h7.mjs')).laws;
const SM = Number(process.env.SM || 8);
const O = 0, V1 = 3, V2 = 4, M = 9;
const w = await reg.world(m, {});
await w.enrol(O, V1); await w.enrol(O, V2); await w.enrol(O, M);
const closesAt = w.clock + 30 * MIN;
const q = await w.sign('Q', O, { act: 'propose', motion: { kind: 'everyday', title: 'Q', body: '', closesAt } });
await w.sign('M no', M, { act: 'vote', proposal: q, choice: 'no' });
const before = w.all().slice();
await w.sign('V1 yes', V1, { act: 'vote', proposal: q, choice: 'yes' });
await w.sign('V2 yes', V2, { act: 'vote', proposal: q, choice: 'yes' });
const c1 = await w.sign('O closes', O, { act: 'close', proposal: q });
const H = w.all().slice();
const show = async (label, ids) => {
  const raw = w.subsOf(ids);
  const s = await laws.withCaps(m, { signerMax: SM }, () => org.store(w.orgId, raw, deps));
  const kept = new Set(s.objects.map((x) => org.objectIdOf(x, m.blake3)));
  const st = (await org.fold(w.orgId, s.objects, deps)).state;
  const r = st.proposals.get(q).result;
  console.log(label.padEnd(52), '| first close stored', kept.has(c1), '| Q', r.outcome, r.yes + '-' + r.no, r.finality || '');
};
console.log('SIGNER_MAX =', SM);
await show('H: O closed Q (names M no, V1 yes, V2 yes)', H);
const vb = await w.fold(before);
let prev = org.buildable(vb, keyOf(O), closesAt + 6 * MIN); const chain = [];
for (let i = 0; i < SM + 6; i++) { const id = await w.sign('O c' + i, O, { act: 'listing', name: 'c' + i, level: 'members' }, { prev, at: closesAt + 6 * MIN + i, aside: true }); chain.push(id); prev = [id]; }
const votes = (decision.closeAct(vb, q) || { votes: [] }).votes;
const c2 = await w.sign('O closes again (old view)', O, { act: 'close', proposal: q, votes }, { prev, at: closesAt + 7 * MIN, aside: true });
await show("H': + O's old-view chain of " + chain.length + ' + a second close', [...H, ...chain, c2]);
await show('control: the second close with no chain', [...H, c2]);
