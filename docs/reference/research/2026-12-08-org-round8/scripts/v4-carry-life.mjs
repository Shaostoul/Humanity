// v4-CL: v4's book-mode carry rule (P1 rule 8) and page rule (P1 rule 10) against section 6's life table
// (case a: "64 + 12 + 0 + 32 = 108 a day, about 87 days"). Modelled exactly as worded:
//  - rule 8: at most one automatic carry per CARRY_GAP (12 h), signed when the organisation page is opened,
//    only if this phone holds an unconfirmed closing page whose base includes this person and which they do
//    not yet support, OR a confirmation not yet within an own anchor. An ordinary entry does the same.
//  - rule 10: the clerk (always on) writes a page when something unrecorded waits, at most every hour.
//  - B5: closing page P confirmed within the first clerk page whose past holds support from more than half
//    of base(P) (63 members: 32). B6: Final on a member's phone once an own entry follows that page.
//  - support: any entry signed after P reached the phone (after = side top, whose chain holds P).
// Day: everyone in one time zone, awake 08:00-22:00. Each member makes one ordinary change a day at a random
// waking minute and opens the organisation page OPENS more times a day at random waking minutes. A question
// closes every day at 18:00; its closing page is the clerk's first page after it. Seeds 1..20, 60 days each.
const N = 63, MAJ = 32, DAYS = 60, MIN = 1 / 60, GAP = 12;
function rng(seed) { let s = seed >>> 0; return () => { s = (s * 1664525 + 1013904223) >>> 0; return s / 2 ** 32; }; }
function run(seed, OPENS) {
  const r = rng(seed);
  const wake = (d) => d * 24 + 8 + r() * 14;
  // events: [time, member, kind] kind 'change' | 'open'
  const ev = [];
  for (let d = 0; d < DAYS; d++) for (let m = 0; m < N; m++) { ev.push([wake(d), m, 'change']); for (let o = 0; o < OPENS; o++) ev.push([wake(d), m, 'open']); }
  ev.sort((a, b) => a[0] - b[0]);
  const lastEntry = new Array(N).fill(-1); const lastCarry = new Array(N).fill(-1e9);
  const entries = []; // [time, member] member entries not yet recorded
  let pages = 0, carries = 0, changes = 0; let lastPage = -1e9;
  const closing = []; // {t, confirmedAt, supporters:Set, finalFor:Set}
  let ei = 0;
  for (let h = 0; h < DAYS * 24; h++) {
    // member events in this hour
    while (ei < ev.length && ev[ei][0] < h + 1) {
      const [t, m, kind] = ev[ei++];
      const sign = () => { lastEntry[m] = t; entries.push([t, m]); for (const c of closing) { if (t > c.t + MIN) c.supporters.add(m); if (c.confirmedAt != null && t > c.confirmedAt + MIN) c.finalFor.add(m); } };
      if (kind === 'change') { changes++; sign(); continue; }
      const needSupport = closing.some((c) => c.t + MIN < t && !c.supporters.has(m));
      const needAnchor = closing.some((c) => c.confirmedAt != null && c.confirmedAt + MIN < t && !c.finalFor.has(m));
      if ((needSupport || needAnchor) && t - lastCarry[m] >= GAP) { lastCarry[m] = t; carries++; for (const c of closing) { if (c.t + MIN < t && !c.supporters.has(m)) { c.why = c.why || new Map(); c.why.set(m, (c.why.get(m) || 0) + 1); } else if (c.confirmedAt != null && c.confirmedAt + MIN < t && !c.finalFor.has(m)) { c.why = c.why || new Map(); c.why.set(m, (c.why.get(m) || 0) + 1); } } sign(); }
    }
    // the clerk's page at the end of the hour, if something unrecorded waits
    const t = h + 1;
    const day = Math.floor(h / 24), hod = h % 24;
    const closeDue = hod >= 18 && !closing.some((c) => Math.floor(c.t / 24) === day);
    if ((entries.length || closeDue) && t - lastPage >= 1) {
      pages++; lastPage = t;
      // what this page records: entries so far; confirmation of earlier closing pages
      for (const c of closing) if (c.confirmedAt == null) { const rec = new Set(entries.filter(([te, m]) => te > c.t + MIN).map(([, m]) => m)); for (const m of c.supporters) if (lastEntry[m] <= t) rec.add(m); if (c.recorded) for (const m of c.recorded) rec.add(m); c.recorded = rec; if (rec.size >= MAJ) c.confirmedAt = t; }
      entries.length = 0;
      if (closeDue) closing.push({ t, confirmedAt: null, supporters: new Set(), finalFor: new Set(), recorded: new Set() });
    }
  }
  const steady = closing.slice(5, DAYS - 3); const twice = steady.map((c) => c.why ? [...c.why.values()].filter((n) => n >= 2).length : 0);
  const finalShare = steady.map((c) => c.finalFor.size / N);
  const confLag = steady.filter((c) => c.confirmedAt != null).map((c) => c.confirmedAt - c.t);
  return { perDay: (changes + pages + carries) / DAYS, changes: changes / DAYS, pages: pages / DAYS, carries: carries / DAYS,
    finalShare: finalShare.reduce((a, b) => a + b, 0) / finalShare.length, twice: twice.reduce((a, b) => a + b, 0) / twice.length, confLag: confLag.reduce((a, b) => a + b, 0) / Math.max(1, confLag.length) };
}
console.log('case (a) as section 6 states it: 64 members, one change each a day, a result each day; usable life 9,488 - 128 joins');
for (const OPENS of [0, 1, 2, 3]) {
  const rs = []; for (let s = 1; s <= 20; s++) rs.push(run(s, OPENS));
  const avg = (k) => rs.reduce((a, x) => a + x[k], 0) / rs.length;
  const perDay = avg('perDay') + 1; // + the clerk's own change
  console.log(`  ${OPENS} extra page opens a day: changes ${avg('changes').toFixed(0)}, pages ${avg('pages').toFixed(1)}, carries ${avg('carries').toFixed(1)} -> ${perDay.toFixed(0)} entries a day, life ${((9488 - 128) / perDay).toFixed(0)} days | closing page confirmed after ${avg('confLag').toFixed(1)} h | Final on ${(100 * avg('finalShare')).toFixed(0)}% of phones | members carrying TWICE for one closing page: ${avg('twice').toFixed(1)}`);
}
console.log('section 6 case (a): 108 a day (12 pages, 32 carries), about 87 days');
