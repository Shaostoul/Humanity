// v5 D1/D4 renewal against D7's 7-day door-row expiry, for one pair A and M, day by day.
// Rules as v5 words them: a pass lasts 180 days; each app renews ITS pass for the other "when under
// ORG_PASS_DAYS / 2 remain, inside the next note it sends that member (or a note of its own)": here at
// once, as a note of its own, the first day its app is open with under 90 days left on the newest pass
// it minted (best case for v5). The renewal is a door row in the other's mailbox for 7 days. A renewal
// can only be SENT through a pass the sender holds from the other that the relay still accepts.
// Nothing in v5 resends a renewal (the weekly resend is for a newcomer's first pass only).
// MODE=fix: the issuer resends its newest pass each week while the other's notes still arrive through
// an older serial (D2 returns the serial checked), or while nothing arrives.
const mode = process.env.MODE || 'v5';
function sim(openA, openM, days = 730) {
  // held[x] = until of the newest pass x holds from the other (x may send to the other while day <= until)
  const held = { A: 180, M: 180 }, minted = { A: 180, M: 180 }; // minted[x] = until of x's newest pass for the other
  const box = { A: [], M: [] }; // rows waiting in x's mailbox: {at, until}
  let lastResend = { A: -99, M: -99 };
  let aCannot = 0, mCannot = 0, bothDead = null, firstCut = null;
  const other = (x) => (x === 'A' ? 'M' : 'A');
  for (let d = 1; d <= days; d++) {
    for (const x of ['A', 'M']) box[x] = box[x].filter((r) => d - r.at < 7);
    for (const x of ['A', 'M']) {
      const open = x === 'A' ? openA(d) : openM(d);
      if (!open) continue;
      for (const r of box[x].splice(0)) held[x] = Math.max(held[x], r.until); // take renewals waiting
      const y = other(x);
      const canSend = d <= held[x];
      if (minted[x] - d < 90) { // renew
        minted[x] = d + 180;
        if (canSend) { box[y].push({ at: d, until: minted[x] }); lastResend[x] = d; }
      } else if (mode === 'fix' && canSend && held[y] < minted[x] && d - lastResend[x] >= 7) {
        box[y].push({ at: d, until: minted[x] }); lastResend[x] = d; // the other still uses an older serial
      }
    }
    const aOk = d <= held.A, mOk = d <= held.M;
    if (!aOk) { aCannot++; if (firstCut === null) firstCut = d; }
    if (!mOk) mCannot++;
    if (!aOk && !mOk && bothDead === null) bothDead = d;
  }
  return { aCannot, mCannot, bothDead, firstCut };
}
console.log(`MODE=${mode}`);
// The trace: A away days 88-100 and 178-190 (two 12-day absences), M opens every day.
{
  const away = (d) => (d >= 88 && d <= 100) || (d >= 178 && d <= 190);
  const r = sim((d) => !away(d), () => true);
  console.log(`trace: A away days 88-100 and 178-190, M daily: A cannot send to M on ${r.aCannot} of 730 days (first day ${r.firstCut}); M cannot send to A on ${r.mCannot}; both directions dead from day ${r.bothDead ?? 'never'}`);
}
// Members who open the app every k days (a fixed phase), against a member who opens daily, and two
// members who both open every k days (phases differ). Over 2 years, worst phase reported.
for (const k of [2, 5, 8, 10, 14]) {
  let worstA = 0, worstBoth = 0, deadCount = 0, n = 0;
  for (let pa = 0; pa < k; pa++) {
    const r = sim((d) => (d + pa) % k === 0, () => true);
    worstA = Math.max(worstA, r.aCannot);
    for (let pm = 0; pm < k; pm++) {
      const s = sim((d) => (d + pa) % k === 0, (d) => (d + pm) % k === 0);
      worstBoth = Math.max(worstBoth, Math.max(s.aCannot, s.mCannot));
      if (s.bothDead !== null) deadCount++;
      n++;
    }
  }
  console.log(`opens every ${String(k).padStart(2)} days: vs a daily member, worst days A cannot send ${String(worstA).padStart(3)}/730; two such members: worst ${String(worstBoth).padStart(3)}/730, both directions dead in ${deadCount} of ${n} phase pairs`);
}
