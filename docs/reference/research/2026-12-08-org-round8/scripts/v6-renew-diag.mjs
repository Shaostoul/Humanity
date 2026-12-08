// Why pairs die under v6's resend-until-used when both open about every 10 or 14 days: for each dead run,
// the longest gap between opens of A and of M before the death day. A death with both longest gaps well
// under 90 days is the rows-missing-each-other effect, not an absence longer than a pass lasts.
process.env.NO_MAIN = '1';
const { sim } = await import('./v6-renew.mjs');
let seed = 12345; const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
const maxGap = (o, upTo) => { let last = 0, g = 0; for (let d = 1; d <= upTo; d++) if (o[d]) { g = Math.max(g, d - last); last = d; } return Math.max(g, upTo - last); };
for (const k of [10, 14]) {
  const gaps = [];
  for (let run = 0; run < 400; run++) {
    const oa = Array.from({ length: 731 }, () => rnd() < 1 / k), om = Array.from({ length: 731 }, () => rnd() < 1 / k);
    const r = sim((d) => oa[d], (d) => om[d]);
    if (r.bothDead !== null) gaps.push(Math.max(maxGap(oa, r.bothDead), maxGap(om, r.bothDead)));
  }
  gaps.sort((a, b) => a - b);
  console.log(`both about every ${k} days: ${gaps.length} dead; the longer of the two longest gaps before death: min ${gaps[0]}, median ${gaps[gaps.length >> 1]}, max ${gaps[gaps.length - 1]} days; dead with every gap under 60 days: ${gaps.filter((g) => g < 60).length}`);
}
