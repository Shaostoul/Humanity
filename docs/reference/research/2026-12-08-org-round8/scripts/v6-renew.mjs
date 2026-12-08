// v6 D4 "resend until used" for one pair A and M, day by day, exactly as v6 words it:
//  - a renewal keeps the serial with a later `until` (relay day + 180), minted when under 90 days remain;
//  - every pass an app gives is sent again every 7 days (on a day its app is open, 7 or more days after the
//    last send) until a door note from its grantee arrives through that serial with that `until` or a later
//    one; a door note can only be SENT through a pass the sender holds that the relay still accepts;
//  - a door row lives 7 days in the recipient's mailbox.
// ACTIVE=1: each app, on each open, also sends the other one ordinary organisation note (an active member);
// ACTIVE=0: only pass notes travel (a member with nothing to say). Any door note from y to x tells x the
// `until` y used (D2), which is what confirms x's pass.
const active = process.env.ACTIVE === '1';
export function sim(openA, openM, days = 730) {
  const other = (x) => (x === 'A' ? 'M' : 'A');
  const held = { A: 180, M: 180 }, minted = { A: 180, M: 180 }, confirmed = { A: 180, M: 180 };
  const box = { A: [], M: [] }, last = { A: -99, M: -99 };
  let aCannot = 0, mCannot = 0, bothDead = null;
  for (let d = 1; d <= days; d++) {
    for (const x of ['A', 'M']) box[x] = box[x].filter((r) => d - r.at < 7);
    for (const x of ['A', 'M']) {
      if (!(x === 'A' ? openA(d) : openM(d))) continue;
      const y = other(x);
      for (const r of box[x].splice(0)) {
        if (r.pass) held[x] = Math.max(held[x], r.pass);       // y's pass for x, renewed
        confirmed[x] = Math.max(confirmed[x], r.used);           // the until y used through x's serial
      }
      const canSend = d <= held[x];
      let sent = false;
      if (minted[x] - d < 90) minted[x] = d + 180;                 // renewal, same serial
      if (canSend && confirmed[x] < minted[x] && d - last[x] >= 7) { // resend until used
        box[y].push({ at: d, pass: minted[x], used: held[x] }); last[x] = d; sent = true;
      }
      if (canSend && active && !sent) box[y].push({ at: d, pass: 0, used: held[x] });
    }
    const aOk = d <= held.A, mOk = d <= held.M;
    if (!aOk) aCannot++;
    if (!mOk) mCannot++;
    if (!aOk && !mOk && bothDead === null) bothDead = d;
  }
  return { aCannot, mCannot, bothDead };
}
if (!process.env.NO_MAIN) {
  let seed = 12345; const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
  console.log(`v6 rule, ACTIVE=${active ? 1 : 0}, random opening days, 400 runs x 730 days`);
  for (const [ka, km] of [[7, 1], [14, 1], [30, 1], [7, 7], [10, 10], [14, 14], [30, 30], [60, 1]]) {
    let cannot = 0, dead = 0;
    for (let run = 0; run < 400; run++) {
      const oa = Array.from({ length: 731 }, () => rnd() < 1 / ka), om = Array.from({ length: 731 }, () => rnd() < 1 / km);
      const r = sim((d) => oa[d], (d) => om[d]);
      cannot += r.aCannot; if (r.bothDead !== null) dead++;
    }
    console.log(`  A about every ${String(ka).padStart(2)} days, M about every ${String(km).padStart(2)}: A cannot send to M on ${(100 * cannot / 400 / 730).toFixed(1).padStart(5)}% of days; both directions dead in ${String(dead).padStart(3)} of 400 runs`);
  }
  const away = (d) => (d >= 88 && d <= 100) || (d >= 178 && d <= 190);
  const t = sim((d) => !away(d), () => true);
  console.log(`  v5 trace (A away days 88-100 and 178-190, M daily): A cannot send on ${t.aCannot} days; both dead ${t.bothDead ?? 'never'}`);
}
