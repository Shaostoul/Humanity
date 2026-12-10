// orgrules16-appointment-s4b.mjs (v16 rules critic): does S4b' refuse the owner's appointment after a full crossing page,
// when the appointment must name P's `after` (P1 rule 5's v16 line) and the owner signed entries the crossing page P
// recorded? Real caps: MAX_ENTRIES 10,000, VOLUME_FILL 8,192, RESERVE 512, OWN_UNRECORDED_MAX 128 (S4b': an entry whose
// past holds more than 128 entries of its own signer that its `after` page does not hold is not admitted).
// A keeper outage: P-1 holds 8,000; the owner keeps using the app, each entry naming `after` P-1 (P1 rule 1), until
// S4b' stops him (the honest-burst freeze, section 9 (h)); the keeper comes back and writes the crossing page P (holding
// h), recording the owner's entries (up to RECORD_DAY 128 a day), and stops. The owner's app builds the appointment as
// v16 says: `after` P-1, exempt from rule 5, S4 applies. v16-appointment-after used 40 owner entries, never at the wall.
const MAX = 10000, OUM = 128;
for (const own of [40, 100, 128, 129]) {
  // S4b' on the owner's own entries as he signs them (each names after P-1): entry k's past holds k-1 of his
  const signed = Math.min(own, OUM + 1); // entry 130 would hold 129 > 128: refused, the app stops (freeze)
  const recordedOnP = Math.min(signed, 128); // P records up to RECORD_DAY of his entries
  // the appointment names after P-1; its past holds every owner entry since P-1 (own heads), none of which H(P-1) holds
  const unrecordedVsAfter = signed; const s4b = unrecordedVsAfter <= OUM;
  // the same appointment judged against P (which records `recordedOnP` of them): what P leaves unrecorded
  const vsP = signed - recordedOnP; const s4bVsP = vsP <= OUM;
  const past = 8000 + signed + 1; const s4 = past < MAX;
  console.log(`owner signed ${String(own).padStart(3)} entries since P-1 (admitted ${signed}${own > signed ? ', then frozen by S4b\'' : ''}); P recorded ${recordedOnP}: appointment (after P-1) past ${past}, S4 ${s4 ? 'ok' : 'REFUSED'}, S4b' counts ${unrecordedVsAfter} unrecorded -> ${s4b ? 'admitted' : 'REFUSED (the app waits; no keeper, no appointment: the group stops)'}; judged against P instead: ${vsP} -> ${s4bVsP ? 'admitted' : 'refused'}`);
}
