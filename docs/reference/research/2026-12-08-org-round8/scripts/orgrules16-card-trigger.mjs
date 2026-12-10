// orgrules16-card-trigger.mjs (v16 rules critic): does V11's display line ask every phone whose followed turn's writer is
// no longer a leader? v16's trigger (V11, line "On storing a removal or demotion of the followed turn's writer that the
// turn did not see, or a second turn it would follow, the app shows ... and asks") is a LIST of events. A leader can
// stop being one by other entries: a handover completion the turn did not see (5.4 (x): "a former owner ... on the
// phones that have not heard of ... the handover"), or a decline that ends a dispute (P1 rule 13's v16 dispute line).
// And a second turn stored BEFORE the entry that makes its writer a leader is not "a second turn it would follow" when
// stored. Model: each phone stores events in a given order and evaluates (a) v16's event trigger and (b) a state
// trigger: after every batch, ask whenever the followed turn's writer is not a leader in the current state, or some other
// stored turn is one it would follow. Leaders: the owner, or during a dispute the giver (no organisers here).
const scenarios = {
  'handover (Ana completes to Ben, then turns from a copy before it; Ben turns)': {
    init: { owner: 'Ana', dispute: false },
    events: { TA: { turn: 'Ana' }, TB: { turn: 'Ben' }, c1: { set: { owner: 'Ben', dispute: false } } },
  },
  'dispute ended by a decline (Ana hands to Ben and, from an old copy, to Cara; Ana turns; Cara declines; Ben turns)': {
    init: { owner: null, dispute: true, giver: 'Ana' },
    events: { TA: { turn: 'Ana' }, TB: { turn: 'Ben' }, d: { set: { owner: 'Ben', dispute: false } } },
  },
};
const leader = (st, k) => k === st.owner || (st.dispute && st.giver === k);
const perms = (a) => (a.length <= 1 ? [a] : a.flatMap((x, i) => perms([...a.slice(0, i), ...a.slice(i + 1)]).map((p) => [x, ...p])));
for (const [label, sc] of Object.entries(scenarios)) {
  console.log(`\n${label}`);
  for (const order of perms(Object.keys(sc.events))) {
    let st = { ...sc.init }; let followed = null; const turns = []; let askedV16 = false, askedState = false;
    for (const ev of order) {
      const e = sc.events[ev];
      if (e.set) { st = { ...st, ...e.set }; } // a completion or decline: neither a removal nor a demotion, so no v16 trigger
      if (e.turn) {
        turns.push(e.turn);
        if (!followed && leader(st, e.turn)) followed = e.turn;
        else if (followed && leader(st, e.turn) && e.turn !== followed) askedV16 = true; // "a second turn it would follow"
      }
      if (!followed) { const f = [...new Set(turns)].filter((t) => leader(st, t)); if (f.length === 1) followed = f[0]; } // following re-judged after every batch (the fair reading)
      if (followed && (!leader(st, followed) || turns.some((t) => t !== followed && leader(st, t)))) askedState = true;
    }
    const stale = followed && !leader(st, followed);
    console.log(`  order ${order.join(' > ').padEnd(12)}: follows ${followed ? 'turn by ' + followed : 'none'}${stale ? ' (its writer is no longer a leader here)' : ''}; v16 trigger asks: ${askedV16 ? 'yes' : stale ? 'NO, SILENT SPLIT' : 'no (nothing to ask)'}; state trigger asks: ${askedState ? 'yes' : 'no'}`);
  }
}
