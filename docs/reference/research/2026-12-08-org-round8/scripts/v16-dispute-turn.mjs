// v16-dispute-turn.mjs: who starts volumes while ownership is disputed? (design v16, V3's following rule, P1 rule 13,
// V6; the v15 rules review, finding 5, whose trace orgrules15-dispute-stop.mjs this re-runs)
//
// v15: S2 admits a turn by "(during an ownership dispute, whoever owned before it)", but the following rule (owner or
// above member in this app's own state), rule 13 (only the owner's designated device and organisers' devices turn)
// and V6 (a writer who is the owner or above member in Sigma) leave it out: a turn S2 admits that nothing signs or
// follows. In a no-book group with no organisers, Q5's double handover stops the group at the honest ceiling.
// v16 carries the clause into all three: during a dispute the giver (whoever owned before it) counts as above member
// for following, for V6, and for rule 13, where the giver's designated device turns at VOLUME_FILL. Sigma carries the
// dispute and the giver, so the next volume keeps going the same way until the dispute ends.
// Cases: (1) the positive control: a single handover, no dispute (the new owner's device turns under both);
// (2) the critic's trace: a double handover, no organisers; (3) the same with one organiser (alive under both, and
// under v16 the giver turns first, at FILL); (4) the dispute ended (Ana2 declines): the giver no longer turns under
// v16, and case (2) prints what Sigma carries for the next volume (V6). Lowered FILL 64 (organiser rung 68).
// Deterministic. Run from the round-eight folder: node scripts/v16-dispute-turn.mjs
import { makeLog, fold, aboveIn } from './orgrules15-lib.mjs';
const FILL = 64, ORG = 68;
function group({ dispute, organiser, declined }) {
  const { E, add, pastOf } = makeLog(); const heads = new Map();
  const sign = (by, kind, body = {}, targets = [], from = null) => { const own = from !== null ? [from] : heads.has(by) ? [heads.get(by)] : []; const e = add({ kind, by, vol: 0, ...body, prev: [...new Set([...own, ...targets])] }); e.pastSet = pastOf(e.n); heads.set(by, e.n); return e; };
  sign('Ana', 'found'); for (const w of ['Ben', 'Ana2', 'Cara', 'Dev']) sign(w, 'accept', {}, [0]);
  if (organiser) sign('Ana', 'assign', { who: 'Cara', role: 'organiser' });
  const oldCopy = heads.get('Ana');
  sign('Ana', 'handover', { who: 'Ben' });
  if (dispute) sign('Ana', 'handover', { who: 'Ana2' }, [], oldCopy);
  return { E, add, pastOf, sign, heads, declined };
}
// the state a phone reads: the critic's fold, and a dispute that ended when the self-owned taker declined
function state(G, ids) { const st = fold(G.E, ids); if (st.dispute && G.declined) return { ...st, dispute: false, owner: 'Ben' }; return st; }
const above = (rule, st, k) => aboveIn(st, k) || (rule === 'v16' && st.dispute && st.before === k);
// rule 13 thresholds on each person's designated device: the owner's at FILL; organisers' from ORG; v16: during a
// dispute the giver's at FILL
function thresholdOf(rule, st, k) {
  if (k === st.owner) return FILL;
  if (st.role.get(k) === 'organiser') return ORG;
  if (rule === 'v16' && st.dispute && st.before === k) return FILL;
  return null;
}
function run(rule, opts) {
  const G = group(opts); const people = ['Ana', 'Ben', 'Ana2', 'Cara', 'Dev'];
  let T = null;
  for (let i = 0; !T && i < 400; i++) {
    const count = G.E.filter((e) => e.kind !== 'turn').length;
    const st = state(G, new Set(G.E.map((e) => e.n)));
    for (const k of people) { const th = thresholdOf(rule, st, k); if (th !== null && count >= th) { const named = new Set(); for (const e of G.E) for (const p of e.prev) named.add(p); T = G.add({ kind: 'turn', by: k, vol: 0, prev: G.E.filter((e) => !named.has(e.n)).map((e) => e.n) }); break; } }
    if (T) break;
    if (count >= 9488 - 9488 + 120) break; // the honest ceiling, lowered in proportion: the group stops here
    const w = ['Ben', 'Cara', 'Dev', 'Ana2'][i % 4]; G.sign(w, 'merge', {}, [G.heads.get(['Ben', 'Cara', 'Dev', 'Ana2'][(i + 1) % 4])]);
  }
  const all = new Set(G.E.map((e) => e.n)); const st = state(G, all);
  const sigma = T ? state(G, G.pastOf(T.n)) : null;
  const follows = T ? people.filter((k) => above(rule, st, T.by)).length : 0;
  const v6 = T ? above(rule, sigma, T.by) : false;
  return { st, T, follows, v6, sigma, count: G.E.filter((e) => e.kind !== 'turn').length };
}
const say = (r) => r.T ? `${r.T.by} turns at ${r.count} entries; every phone follows: ${r.follows === 5 ? 'yes' : 'NO (' + r.follows + ' of 5)'}; a newcomer starting from it accepts its writer (V6): ${r.v6 ? 'yes' : 'NO'}` : `no device turns; the group stops at the ceiling (${r.count} entries)`;
let reds = 0, greens = 0, controls = 0;
const cases = [
  ['(1) Positive control: a single handover Ana to Ben, no dispute, no organisers', { dispute: false, organiser: false }, 'control'],
  ['(2) The critic\'s trace: Ana hands to Ben, then from an old copy to Ana2 (a dispute while Ana2 will not decline); no organisers', { dispute: true, organiser: false }, 'race'],
  ['(3) The same with Cara an organiser', { dispute: true, organiser: true }, 'alive'],
  ['(4) The dispute ended: Ana2 declined, Ben owns', { dispute: true, organiser: false, declined: true }, 'ended'],
];
for (const [label, opts, kind] of cases) {
  const r15 = run('v15', opts), r16 = run('v16', opts);
  console.log(`\n${label}\n  state on every phone: dispute ${r16.st.dispute}, owner ${r16.st.owner}, the giver before it ${r16.st.before}`);
  console.log(`  v15: ${say(r15)}\n  v16: ${say(r16)}`);
  const ok = (r) => r.T && r.follows === 5 && r.v6;
  if (kind === 'control') { if (ok(r15) && ok(r16) && r15.T.by === 'Ben' && r16.T.by === 'Ben') controls++; }
  if (kind === 'race') { if (!ok(r15)) reds++; if (ok(r16) && r16.T.by === 'Ana') greens++; }
  if (kind === 'alive') { if (ok(r15) && ok(r16)) controls++; }
  if (kind === 'ended') { if (ok(r16) && r16.T.by === 'Ben') greens++; }
  if (kind === 'race' && r16.T) console.log(`  v16: Sigma at Ana's turn carries dispute ${r16.sigma.dispute} and the giver ${r16.sigma.before}, so volume v+1 keeps going the same way (V6) until the dispute ends`);
}
console.log(`\nSummary: controls hold under both rules (${controls} of 2); in the critic's trace v15 stops (red ${reds} of 1) and v16 turns by the giver and every phone follows (green); once the dispute ends v16 leaves the giver out (green); v16 green in ${greens} of 2.`);
