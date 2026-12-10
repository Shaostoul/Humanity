// v17-card-trigger.mjs: is every phone whose followed no-book turn's writer is no longer a leader asked? (design v17,
// V11's display line, L14, LV13; the v16 rules review, finding 3, whose trace orgrules16-card-trigger.mjs this re-runs
// and extends).
// v16 (red): a list of triggers: "On storing a removal or demotion of the followed turn's writer that the turn did not
//   see, or a second turn it would follow, the app shows ... and asks". A leader also stops being one by a handover
//   completion, or by a decline that ends a dispute, and a second turn can arrive before the entry that makes its writer
//   a leader; none of those is on the list.
// v17 (the critic's line): after every batch, a phone following a no-book turn whose writer is no longer a leader in the
//   fold of everything of volume v it stores, or holding another turn it would follow, shows the card and asks;
//   following is judged on the state after every batch, not on which kind of entry arrived.
// Each case stores its events in every order (one event a batch), following re-judged after every batch (the fair
// reading, as the critic ran it). Leaders: the owner and organisers; during a dispute v16's giver, or (v17, Q10 option
// 2) its takers. Cases: (0) the positive control, a removal of the followed writer (on v16's list); (1) the critic's
// handover; (2) the critic's decline (v16's dispute rule); (2') the decline under v17's dispute rule (the takers lead);
// (3) a second turn stored before the assignment that makes its writer a leader.
// Deterministic. Run from the round-eight folder: node scripts/v17-card-trigger.mjs
const perms = (a) => (a.length <= 1 ? [a] : a.flatMap((x, i) => perms([...a.slice(0, i), ...a.slice(i + 1)]).map((p) => [x, ...p])));
const leaderV16 = (st, k) => k === st.owner || (st.org || []).includes(k) || (st.dispute && st.giver === k);
const leaderV17 = (st, k) => k === st.owner || (st.org || []).includes(k) || (st.dispute && (st.takers || []).includes(k));
const cases = [
  { label: '(0) Positive control: owner Ana removes organiser Ben, who turned; Ana turns', init: { owner: 'Ana', org: ['Ben'] }, events: { TB: { turn: 'Ben' }, TA: { turn: 'Ana' }, r: { set: { org: [] }, removes: 'Ben' } }, leader: leaderV16, control: true },
  { label: '(1) The critic\'s handover: Ana completes to Ben, then turns from a copy before it; Ben turns', init: { owner: 'Ana' }, events: { TA: { turn: 'Ana' }, TB: { turn: 'Ben' }, c1: { set: { owner: 'Ben' } } }, leader: leaderV16 },
  { label: '(2) The critic\'s decline (v16\'s dispute rule: the giver leads): Ana turns; Cara declines; Ben turns', init: { owner: null, dispute: true, giver: 'Ana', takers: ['Ben', 'Cara'] }, events: { TA: { turn: 'Ana' }, TB: { turn: 'Ben' }, d: { set: { owner: 'Ben', dispute: false } } }, leader: leaderV16 },
  { label: '(2\') The decline under v17\'s dispute rule (the takers lead): Cara turns; Cara declines; Ben turns', init: { owner: null, dispute: true, giver: 'Ana', takers: ['Ben', 'Cara'] }, events: { TC: { turn: 'Cara' }, TB: { turn: 'Ben' }, d: { set: { owner: 'Ben', dispute: false, takers: [] } } }, leader: leaderV17 },
  { label: '(3) A second turn before its writer\'s role: owner Ana turns; Ben turns; Ana\'s earlier assignment making Ben an organiser arrives last', init: { owner: 'Ana', org: [] }, events: { TA: { turn: 'Ana' }, TB: { turn: 'Ben' }, a: { set: { org: ['Ben'] } } }, leader: leaderV16 },
];
let controls = 0, silentV16 = 0, silentV17 = 0, staleOrders = 0;
for (const c of cases) {
  console.log(`\n${c.label}`);
  let cSilent16 = 0, cSilent17 = 0, cStale = 0;
  for (const order of perms(Object.keys(c.events))) {
    let st = { ...c.init }; let followed = null; const turns = []; let ask16 = false, ask17 = false;
    for (const ev of order) {
      const e = c.events[ev];
      if (e.set) st = { ...st, ...e.set };
      if (e.removes && followed === e.removes) ask16 = true;                              // v16's list: a removal or demotion of the followed writer
      if (e.turn) { turns.push(e.turn); if (followed && e.turn !== followed && c.leader(st, e.turn)) ask16 = true; } // v16's list: a second turn it would follow, judged when stored
      if (!followed) { const f = [...new Set(turns)].filter((t) => c.leader(st, t)); if (f.length === 1) followed = f[0]; }
      if (followed && (!c.leader(st, followed) || turns.some((t) => t !== followed && c.leader(st, t)))) ask17 = true; // v17: the state after every batch
    }
    const needs = followed && (!c.leader(st, followed) || turns.some((t) => t !== followed && c.leader(st, t)));
    if (needs) cStale++;
    if (needs && !ask16) cSilent16++; if (needs && !ask17) cSilent17++;
    console.log(`  ${order.join(' > ').padEnd(12)}: follows ${followed ? followed + '\'s turn' : 'none'}${needs ? ' (and should be asked)' : ''}; v16 asks: ${ask16 ? 'yes' : needs ? 'NO, SILENT SPLIT' : 'no (nothing to ask)'}; v17 asks: ${ask17 ? 'yes' : needs ? 'NO' : 'no (nothing to ask)'}`);
  }
  if (c.control) { if (cSilent16 === 0 && cSilent17 === 0 && cStale > 0) controls++; } else { silentV16 += cSilent16; silentV17 += cSilent17; staleOrders += cStale; }
}
console.log(`\nSummary: the control (a removal of the followed writer, on v16's list) is asked in every order under both (${controls} of 1); in the other cases ${staleOrders} orders leave a phone that should be asked: v16 is silent in ${silentV16} of them, v17 in ${silentV17}.`);
