// v16-decided-closes.mjs: what does a no-book summary say of a question two counting closes decided? (design v16, V5's
// `decided` line and V11's Keep line; the v15 rules review, finding 9)
//
// N2 (no book) counts every counting close in the anchor's past: the result is the count over the union of the votes
// they name. v15's V5: "with that close's id (the one N2 counts where several do) and its result" names one close and
// its result. v16's V5: "every counting close's id and N2's result over the votes they name".
// A question q with electorate {A, B, C}; A votes yes, B and C no. Organiser O1 closes naming A's vote; organiser O2,
// concurrently, closes naming B's and C's. Both closes are in the turn's past. The positive control: one close naming
// all three votes. The check: Sigma's `decided` result equals N2's result in the fold of the same set, on every phone.
// Part two (V11's Keep): S3' keeps one latest entry per device, ranked by depth across roots of one volume number, so
// a person moved to the other turn as a new device is counted where their deepest entry is (E_s), so the old side keeps
// their support only until the new device signs deeper than the old entry; and each move takes one of the person's 16 device places.
// Deterministic. Run from the round-eight folder: node scripts/v16-decided-closes.mjs
const votes = { A: 'yes', B: 'no', C: 'no' };
const count = (names) => { const r = { yes: 0, no: 0 }; for (const n of names) r[votes[n]]++; return `${r.yes} yes, ${r.no} no`; };
function n2(closes) { const u = new Set(); for (const c of closes) for (const v of c.names) u.add(v); return count([...u]); }
function sigmaV15(closes) { // "that close's id (the one N2 counts where several do)": one close, by the smaller id, with its own result
  const c = closes.slice().sort((a, b) => (a.id < b.id ? -1 : 1))[0]; return { ids: [c.id], result: count(c.names) };
}
function sigmaV16(closes) { return { ids: closes.map((c) => c.id).sort(), result: n2(closes) }; }
let reds = 0, greens = 0, controls = 0;
for (const [label, closes, control] of [
  ['Positive control: one close naming all three votes', [{ id: 'c7a1', names: ['A', 'B', 'C'] }], true],
  ['Two counting closes: O1 names A\'s vote (id c1f0), O2 names B\'s and C\'s (id c9e2)', [{ id: 'c1f0', names: ['A'] }, { id: 'c9e2', names: ['B', 'C'] }], false],
  ['The same with the ids the other way round (O1 c9e2, O2 c1f0)', [{ id: 'c9e2', names: ['A'] }, { id: 'c1f0', names: ['B', 'C'] }], false],
]) {
  const truth = n2(closes), a = sigmaV15(closes), b = sigmaV16(closes);
  console.log(`\n${label}\n  N2 in the fold of the turn's past: ${truth}\n  v15 Sigma: close ${a.ids.join(', ')}, ${a.result}${a.result === truth ? '' : ' (DIFFERS from N2: a newcomer starting from the turn shows another result than the members who hold the volume)'}\n  v16 Sigma: closes ${b.ids.join(', ')}, ${b.result}`);
  if (control) { if (a.result === truth && b.result === truth) controls++; } else { if (a.result !== truth) reds++; if (b.result === truth) greens++; }
}
// part two: Keep and S3'
console.log('\nPart two, V11\'s Keep: Ana\'s laptop signed at depth 40 on Ben\'s side of volume 3; she chooses Ana\'s side and her app moves her there as a new device (P1 rule 11)');
const s3 = (entries) => entries.slice().sort((x, y) => y.depth - x.depth)[0];
for (const newDepth of [12, 39, 41, 60]) {
  const latest = s3([{ side: 'Ben\'s turn', depth: 40, dev: 'laptop' }, { side: 'Ana\'s turn', depth: newDepth, dev: 'new device' }]);
  console.log(`  her new device's deepest entry at depth ${newDepth}: S3' ranks ${latest.side === 'Ben\'s turn' ? 'the old-side entry' : 'the new-side entry'} first by depth across the two roots, so her support counts on ${latest.side}${latest.side === 'Ben\'s turn' ? ' (v15\'s "stays counted where it was" holds so far)' : ' (it has moved: v15\'s words are false from here)'}`);
}
console.log('  each move takes one of her 16 device places (S3\'), and past 16 devices her lowest-ranked device\'s entry is dropped; v16 states both.');
console.log(`\nSummary: the one-close control agrees under both (${controls} of 1); v15's Sigma differs from N2 in ${reds} of 2 cases; v16's agrees in ${greens} of 2. Part two shows the Keep wording v16 corrects (no rule changes there).`);
