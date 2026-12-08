// The same renewal model as v5-renew.mjs (imported by copy below), with RANDOM opening days: each app
// opens on a given day with probability 1/k (a member who looks in "about every k days"), 400 seeded
// runs of two years each. Reports the mean share of days A cannot send to M, and how many runs end
// with BOTH directions dead (only a reintroduction through some other channel recovers that).
import { readFileSync } from 'node:fs';
const src = readFileSync(new URL('./v5-renew.mjs', import.meta.url), 'utf8');
const simSrc = src.slice(src.indexOf('function sim'), src.indexOf('console.log(`MODE'));
const mode = process.env.MODE || 'v5';
const sim = new Function('mode', simSrc + '; return sim;')(mode);
let seed = 12345; const rnd = () => ((seed = (seed * 1103515245 + 12345) % 2147483648) / 2147483648);
console.log(`MODE=${mode}, random opening days, 400 runs x 730 days`);
for (const [ka, km] of [[3, 1], [7, 1], [10, 1], [14, 1], [7, 7], [10, 10], [14, 14], [30, 1]]) {
  let cannot = 0, dead = 0;
  for (let run = 0; run < 400; run++) {
    const oa = Array.from({ length: 731 }, () => rnd() < 1 / ka), om = Array.from({ length: 731 }, () => rnd() < 1 / km);
    const r = sim((d) => oa[d], (d) => om[d]);
    cannot += r.aCannot; if (r.bothDead !== null) dead++;
  }
  console.log(`  A about every ${String(ka).padStart(2)} days, M about every ${String(km).padStart(2)}: A cannot send to M on ${(100 * cannot / 400 / 730).toFixed(1).padStart(5)}% of days; both directions dead in ${String(dead).padStart(3)} of 400 runs`);
}
