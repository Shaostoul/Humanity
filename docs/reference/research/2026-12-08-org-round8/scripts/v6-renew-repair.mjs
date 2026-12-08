// Two candidate repairs for v6's dead pairs, on the same model as v6-renew.mjs (copied with one change):
//  PASS_TTL=30: a door note that carries a pass waits 30 days (dm_mailbox_ttl_days), not 7.
//  EVERY=1: every door note carries the sender's newest pass for the recipient, and an active member's app
//  sends one ordinary note on each open (so the pass rides ordinary traffic too).
const PASS_TTL = Number(process.env.PASS_TTL || 7), EVERY = process.env.EVERY === '1';
function sim(openA, openM, days = 730) {
  const other = (x) => (x === 'A' ? 'M' : 'A');
  const held = { A: 180, M: 180 }, minted = { A: 180, M: 180 }, confirmed = { A: 180, M: 180 };
  const box = { A: [], M: [] }, last = { A: -99, M: -99 };
  let aCannot = 0, bothDead = null;
  for (let d = 1; d <= days; d++) {
    for (const x of ['A', 'M']) box[x] = box[x].filter((r) => d - r.at < (r.pass ? PASS_TTL : 7));
    for (const x of ['A', 'M']) {
      if (!(x === 'A' ? openA(d) : openM(d))) continue;
      const y = other(x);
      for (const r of box[x].splice(0)) { if (r.pass) held[x] = Math.max(held[x], r.pass); confirmed[x] = Math.max(confirmed[x], r.used); }
      const canSend = d <= held[x];
      let sent = false;
      if (minted[x] - d < 90) minted[x] = d + 180;
      if (canSend && confirmed[x] < minted[x] && d - last[x] >= 7) { box[y].push({ at: d, pass: minted[x], used: held[x] }); last[x] = d; sent = true; }
      if (canSend && EVERY && !sent) box[y].push({ at: d, pass: minted[x], used: held[x] });
    }
    const aOk = d <= held.A, mOk = d <= held.M;
    if (!aOk) aCannot++;
    if (!aOk && !mOk && bothDead === null) bothDead = d;
  }
  return { aCannot, bothDead };
}
let seed = 12345; const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
console.log(`repair: PASS_TTL=${PASS_TTL} EVERY=${EVERY ? 1 : 0}`);
for (const [ka, km] of [[10, 10], [14, 14], [30, 1], [21, 21], [30, 30]]) {
  let cannot = 0, dead = 0;
  for (let run = 0; run < 400; run++) {
    const oa = Array.from({ length: 731 }, () => rnd() < 1 / ka), om = Array.from({ length: 731 }, () => rnd() < 1 / km);
    const r = sim((d) => oa[d], (d) => om[d]); cannot += r.aCannot; if (r.bothDead !== null) dead++;
  }
  console.log(`  A about every ${String(ka).padStart(2)}, M about every ${String(km).padStart(2)}: ${(100 * cannot / 400 / 730).toFixed(1).padStart(5)}% of days; dead ${String(dead).padStart(3)} of 400`);
}
