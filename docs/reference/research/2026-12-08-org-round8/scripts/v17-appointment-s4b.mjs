// v17-appointment-s4b.mjs: does S4b' admit the owner's appointment after a keeper outage? (design v17, S4b', P1 rule 5's
// appointment line; the v16 rules review, finding 5, whose trace orgrules16-appointment-s4b.mjs this re-runs at the
// design level.) Real caps: MAX_ENTRIES 10,000, OWN_UNRECORDED_MAX 128, RECORD_DAY 128.
// A keeper outage: page P-1 holds 8,000; the owner keeps using the app, each entry naming `after` P-1, until S4b' stops
// him at 129 of his own entries P-1 does not hold; the keeper comes back, writes the crossing page P recording up to
// 128 of the owner's entries, and stops. The owner appoints a new keeper; the appointment names P's `after` (P-1).
// v16 (red): S4b' counts the appointment's own-signer entries against its `after`, P-1.
// v17: "S4b' judges that appointment against P, the crossing page it names in its payload, not its `after`."
const OUM = 128, MAX = 10000;
let control = 0, reds = 0, greens = 0, cases = 0;
for (const own of [40, 100, 128, 129]) {
  const signed = Math.min(own, OUM + 1), recordedOnP = Math.min(signed, 128), past = 8000 + signed + 1;
  const v16 = signed <= OUM && past < MAX, v17 = signed - recordedOnP <= OUM && past < MAX;
  console.log(`owner signed ${String(signed).padStart(3)} entries since P-1, P recorded ${recordedOnP}: v16 ${v16 ? 'admits the appointment' : 'REFUSES it (no keeper, no appointment: the group stops)'}; v17 counts ${signed - recordedOnP} unrecorded against P -> ${v17 ? 'admits it' : 'refuses it'}`);
  if (own === 40) { if (v16 && v17) control++; } else { cases++; if (!v16) reds++; if (v17) greens++; }
}
console.log(`\nSummary: the control (40 entries, v16-appointment-after's case) is admitted under both (${control} of 1); v16 refuses the appointment in ${reds} of ${cases} larger cases (at 129, the honest-burst limit S4b' itself sets); v17 admits it in ${greens} of ${cases}.`);
