// v16-losses-keeping.mjs: which keeping entries may a device that started from a turn name in a dropped-note write?
// (design v16, V5 `losses`, D5 *Across volumes*; the v15 delivery review, B5 and its item 3: "B5 must be fixed before
// Σ's `losses` copies `keeping_entries`")
//
// v15: Σ lists, for each key lost at any point, "its keeping entries, whether still in force or since undone", and
//   "for matching a tag (*Reconciling*) and for naming keeping entries (the dropped-note write), a device counts an
//   entry its summaries list as one it holds". A dropped-note write names "the newest one this device has not yet
//   named", so it can name a loss entry that has since been undone while an older one keeps the key lost.
// v16: Σ marks each listed keeping entry in force or undone at T. For matching a tag a device counts every listed
//   entry as held; for naming one in a dropped-note write it counts only entries in force in its own state (listed
//   in force at T, and not undone by anything it stores since), as D5 defines a keeping entry. The build's extra
//   entries (a removal undone by a rejoin, the inviter's Remove or Assign, a fallback to anyone's newest Remove or
//   Assign) are none of D5's; that code is being fixed separately.
// The trace: the owner removes Bob (r1, day 10, in force from then on); organiser Cara also removes him (rC, day 12);
// the owner removes Cara (vC, day 14) from a copy that does not hold rC, which voids rC (C4'). Bob stays lost through
// r1. A turn T on day 35. Alice's device D2 starts from T on day 40 (its storage was cleared). Alice's phone D3 holds
// rC and vC but not r1 until day 90 (it missed the owner's earlier mail), so Bob is current in D3's state. Bob keeps
// sending through Alice's old pass, a note a day; D2 drops each (marks the serial, writes at its next read when no row
// holds it). D3 reads cert_list daily (*Reconciling*): for a member current in its state, holding the entry a row's
// tag names, it deletes the row. The positive control: Bob removed once (r1), nothing voided.
// Deterministic. Run from the round-eight folder: node scripts/v16-losses-keeping.mjs
function run(rule, withVoid) {
  const losses = withVoid ? [{ id: 'r1', day: 10 }, { id: 'rC', day: 12 }] : [{ id: 'r1', day: 10 }];
  const voided = withVoid ? new Set(['rC']) : new Set();
  const sigma = losses.map((e) => ({ ...e, inForceAtT: !voided.has(e.id) })); // what T's summary lists for Bob
  const d3Holds = (day) => (withVoid ? (day >= 90 ? ['r1', 'rC', 'vC'] : ['rC', 'vC']) : ['r1']);
  const bobLostInD3 = (day) => d3Holds(day).includes('r1');
  const named = []; let row = null; let open = 0, writes = 0, deletes = 0;
  for (let day = 40; day <= 120; day++) {
    // D2: a dropped note marks the serial; at the read the same day it writes if no row holds it
    if (!row) {
      const pick = sigma.filter((k) => !named.includes(k.id) && (rule === 'v15' || k.inForceAtT)).sort((a, b) => b.day - a.day)[0];
      if (pick) { row = pick.id; named.push(pick.id); writes++; }
    }
    // D3's daily read
    if (row && !bobLostInD3(day) && d3Holds(day).includes(row)) { row = null; deletes++; }
    if (!row) open++;
  }
  return { named, open, writes, deletes };
}
let reds = 0, greens = 0, controls = 0;
for (const [label, v] of [['Positive control: Bob removed once (r1), nothing voided', false], ['Bob removed by the owner (r1) and by Cara (rC); Cara\'s removal voided (vC); D3 behind on r1 until day 90', true]]) {
  console.log(`\n${label}`);
  for (const rule of ['v15', 'v16']) {
    const r = run(rule, v);
    console.log(`  ${rule}: D2's dropped-note writes name ${r.named.join(' then ') || 'nothing'}; rows written ${r.writes}, deleted by D3 ${r.deletes}; Bob's door through Alice's pass open ${r.open} days of 81`);
    if (!v) { if (r.open === 0) controls++; } else { if (rule === 'v15' && (r.open > 0 || r.deletes > 0)) reds++; if (rule === 'v16' && r.open === 0 && r.deletes === 0) greens++; }
  }
}
console.log(`\nSummary: the control keeps the door shut under both (${controls} of 2); v15's listed-entries rule names the voided rC first, D3 (holding rC and its voiding, Bob current there) deletes the row, and the door opens until D2 writes again (red ${reds} of 1); v16 names only r1, which D3 does not hold, and nothing is deleted (green ${greens} of 1). Each wasted write also spends one of D2's once-per-tag writes.`);
