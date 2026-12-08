// v5 D4 introduction against D7's 7-day door-row expiry. Models ONE newcomer N, its introducer I and
// one member M, hour by hour, with the passes each holds. Rules exactly as v5 D4 words them:
//  - the acceptance carries N's pass for I; I holds N's pass from t=0.
//  - I (online) sends N the member list; N mints a pass for M and sends it to I; I "puts it into
//    that member's note" ONCE (a door row in M's mailbox, expiring after 7 days).
//  - M mints its pass for N once N is a current member in M's state (M learns of N on return at the
//    latest, by asking: best case for v5), and sends it through N's pass "as soon as it holds that
//    pass", again every 7 days until a door note from N arrives through it.
//  - nothing in v5 resends N's pass to M.
// MODE=fix adds one rule: I (or N via any member) resends N's pass to M every 7 days until M's pass
// has reached N.
const H = 24, TTL = 7 * H, END = 200 * H;
const mode = process.env.MODE || 'v5';
function run(mOffFrom, mOffTo) {
  const mailM = [], mailN = [];          // door rows: {at, kind}
  let mHoldsN = false, nHoldsM = false;  // M holds N's pass (M may send to N); N holds M's pass
  let mKnowsN = false, mLastSend = -1e9, iLastFwd = -1e9, firstConnected = null;
  const online = (who, t) => who !== 'M' || t < mOffFrom || t >= mOffTo;
  for (let t = 0; t <= END; t++) {
    // I: introduction at t=0 (I and N online): list -> N, N's passes -> I, I forwards once (t=0).
    if (t === 0) { mailM.push({ at: t, kind: 'npass' }); mailM.push({ at: t, kind: 'accept' }); iLastFwd = t; }
    if (mode === 'fix' && !nHoldsM && t - iLastFwd >= TTL) { mailM.push({ at: t, kind: 'npass' }); iLastFwd = t; }
    // expiry
    for (const box of [mailM, mailN]) for (let i = box.length - 1; i >= 0; i--) if (t - box[i].at >= TTL) box.splice(i, 1);
    if (online('M', t)) {
      for (const r of mailM.splice(0)) { if (r.kind === 'npass') mHoldsN = true; if (r.kind === 'accept') mKnowsN = true; }
      if (!mKnowsN) mKnowsN = true; // on return M catches up by asking: best case for v5
      if (mKnowsN && mHoldsN && !nHoldsM && t - mLastSend >= TTL) { mailN.push({ at: t, kind: 'mpass' }); mLastSend = t; }
    }
    // N is online throughout; it takes M's pass at once and its next note to M uses it.
    for (const r of mailN.splice(0)) if (r.kind === 'mpass') nHoldsM = true;
    if (mHoldsN && nHoldsM && firstConnected === null) firstConnected = t;
  }
  return { mHoldsN, nHoldsM, firstConnected };
}
console.log(`MODE=${mode}: member M offline from 1 hour before the introduction for D days; 200 days simulated`);
for (const d of [0, 3, 6, 6.9, 7.1, 8, 14, 30]) {
  const r = run(-1, Math.round(d * H));
  const c = r.firstConnected === null ? 'NEVER (neither can send to the other through the door)' : `connected at hour ${r.firstConnected} (day ${(r.firstConnected / H).toFixed(1)})`;
  console.log(`  M away ${String(d).padStart(4)} days: M holds N's pass ${r.mHoldsN ? 'yes' : 'NO '}; N holds M's pass ${r.nHoldsM ? 'yes' : 'NO '}; ${c}`);
}
